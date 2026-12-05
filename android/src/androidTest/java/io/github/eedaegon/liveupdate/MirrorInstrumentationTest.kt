package io.github.eedaegon.liveupdate

import android.app.Notification
import android.app.NotificationManager
import android.os.Build
import android.service.notification.StatusBarNotification
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.eedaegon.liveupdate.Device.context
import io.github.eedaegon.liveupdate.Device.manager
import io.github.eedaegon.liveupdate.Device.v2Record
import io.github.eedaegon.liveupdate.Device.v2Snapshot
import org.json.JSONArray
import org.json.JSONObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/** A second notification of an activity, not ongoing, which a paired watch's bridge takes. */
@RunWith(AndroidJUnit4::class)
class MirrorInstrumentationTest {
    private val adapter = AndroidAdapter(context)

    @Before
    fun prepare() = Device.prepare()

    @After
    fun clear() {
        // Whatever the probe service still shows under the foreground id goes with the service.
        ForegroundProbeService.stop(
            LiveUpdateForeground.NOTIFICATION_ID,
            Notification.Builder(context, Device.CHANNEL_ID).setSmallIcon(R.drawable.liveupdate_status).build(),
        )
        Device.clear()
    }

    private fun record(id: String, mirrored: Boolean, revision: Long = 0, alert: Boolean = false) = v2Record(
        id,
        "standard",
        v2Snapshot(JSONObject().put("kind", "standard"), revision).apply {
            val presentation = getJSONObject("presentation")
            if (mirrored) presentation.put("watchMirror", true)
            if (alert) presentation.put("alert", true)
        },
    )

    private fun ended(record: JSONObject, dismissAt: Long): JSONObject = JSONObject(record.toString())
        .put("state", "ended").put("awaitingObservation", false).put("dismissAt", dismissAt)

    private fun mirror(id: String): StatusBarNotification? =
        manager.activeNotifications.firstOrNull { it.tag == MIRROR_TAG + id && it.id == Device.NOTIFICATION_ID }

    /**
     * Waits before an update: a mirrored activity is two posts a revision, and three at its start with the summary
     * of the mirror's group, which pull Android's average toward the five a second above which it drops updates.
     */
    private fun paceMirrorUpdate() = Thread.sleep(2_000)

    private fun summary(id: String): StatusBarNotification? =
        manager.activeNotifications.firstOrNull { it.tag == SUMMARY_TAG + id && it.id == Device.NOTIFICATION_ID }

    private fun waitForMirror(id: String, revision: Long = 0): Notification {
        Device.waitUntil("the mirror of $id at revision $revision") {
            mirror(id)?.notification?.extras?.getString(Notification.EXTRA_TEXT) != null &&
                mirror(id)?.notification?.extras?.getLong(MIRROR_REVISION, -1) == revision
        }
        return checkNotNull(mirror(id)).notification
    }

    // LU-MIRROR-3
    @Test
    fun aMirrorIsPostedBesideTheActivityAndTheActivityStaysOnThePhone() {
        assertTrue(adapter.capabilities().getJSONObject("presentation").getBoolean("watchMirror"))
        adapter.post(record("ride", mirrored = true))
        val own = Device.waitForShown("ride")
        val mirror = waitForMirror("ride")
        // The activity's own notification is the phone's: a watch that bridges a Live Update shows one card.
        assertTrue(own.flags and Notification.FLAG_LOCAL_ONLY != 0)
        assertTrue(own.flags and Notification.FLAG_ONGOING_EVENT != 0)
        assertEquals(0, mirror.flags and Notification.FLAG_ONGOING_EVENT)
        assertEquals(0, mirror.flags and Notification.FLAG_LOCAL_ONLY)
        assertFalse(mirror.extras.getBoolean(Notification.EXTRA_REQUEST_PROMOTED_ONGOING))
        // The bridge carries the extras to the watch: the receipt stays on the phone.
        assertNull(mirror.extras.getString(RECORD_EXTRA))
        assertEquals(own.extras.getString(Notification.EXTRA_TITLE), mirror.extras.getString(Notification.EXTRA_TITLE))
        assertEquals(own.extras.getString(Notification.EXTRA_TEXT), mirror.extras.getString(Notification.EXTRA_TEXT))
        assertEquals(MIRROR_CHANNEL, mirror.channelId)
        val channel = checkNotNull(manager.getNotificationChannel(MIRROR_CHANNEL))
        assertEquals(NotificationManager.IMPORTANCE_MIN, channel.importance)
        assertEquals("Test rides on a watch", channel.name)
        // The lifecycle sees the activity once.
        assertEquals(1, Device.observed().length())
        assertEquals(setOf("ride"), adapter.listed())

        adapter.post(record("plain", mirrored = false))
        val plain = Device.waitForShown("plain")
        assertEquals(0, plain.flags and Notification.FLAG_LOCAL_ONLY)
        assertNull(mirror("plain"))
    }

    // LU-MIRROR-4
    @Test
    fun aRevisionThatAlertsAlertsThroughTheMirrorAlone() {
        adapter.post(record("ride", mirrored = true))
        waitForMirror("ride")
        paceMirrorUpdate()
        adapter.post(record("ride", mirrored = true, revision = 1, alert = true))
        val own = Device.waitForShown("ride", revision = 1)
        val mirror = waitForMirror("ride", revision = 1)
        assertEquals(Device.CHANNEL_ID, own.channelId)
        assertEquals(ALERT_CHANNEL, mirror.channelId)
        paceMirrorUpdate()
        adapter.post(record("ride", mirrored = true, revision = 2))
        assertEquals(MIRROR_CHANNEL, waitForMirror("ride", revision = 2).channelId)
    }

    // LU-MIRROR-8
    @Test
    fun aRevisionThatAlertsReachesTheWatchOnce() {
        adapter.post(record("ride", mirrored = true))
        val mirror = waitForMirror("ride")
        // A quiet revision stays quiet, whatever a person makes of the mirror's channel.
        assertTrue(mirror.flags and Notification.FLAG_ONLY_ALERT_ONCE != 0)
        // A child without a summary is grouped again by Android, a post that a bridge sends as a second alert.
        Device.waitUntil("the mirror's group has a summary") { summary("ride") != null }
        val first = checkNotNull(summary("ride"))
        assertTrue(first.postTime <= checkNotNull(mirror("ride")).postTime)
        val group = first.notification
        assertTrue(group.flags and Notification.FLAG_GROUP_SUMMARY != 0)
        assertTrue(group.flags and Notification.FLAG_LOCAL_ONLY != 0)
        assertEquals(0, group.flags and Notification.FLAG_ONGOING_EVENT)
        assertEquals(mirror.group, group.group)
        assertEquals(MIRROR_CHANNEL, group.channelId)
        assertEquals(Notification.GROUP_ALERT_CHILDREN, group.groupAlertBehavior)

        paceMirrorUpdate()
        adapter.post(record("ride", mirrored = true, revision = 1, alert = true))
        // Android does not alert an alert-once update, and a bridge mutes it on the watch too.
        assertEquals(0, waitForMirror("ride", revision = 1).flags and Notification.FLAG_ONLY_ALERT_ONCE)
        // A revision that alerts posts the summary again, before the mirror: a listing may lag behind a cancel.
        assertTrue(checkNotNull(summary("ride")).postTime > first.postTime)
        // Past the delay after which Android groups a lone child again.
        Thread.sleep(5_000)
        assertNull(mirror("ride")?.overrideGroupKey)
        assertEquals(1L, checkNotNull(mirror("ride")).notification.extras.getLong(MIRROR_REVISION, -1))

        adapter.cancel("ride")
        Device.waitUntil("the summary goes with the mirror") { mirror("ride") == null && summary("ride") == null }
    }

    // LU-MIRROR-5
    @Test
    fun aMirrorGoesWithItsActivity() {
        adapter.post(record("ride", mirrored = true))
        waitForMirror("ride")
        // An update without it takes it away, and one with it brings it back.
        paceMirrorUpdate()
        adapter.post(record("ride", mirrored = false, revision = 1))
        Device.waitForShown("ride", revision = 1)
        Device.waitUntil("the mirror is gone") { mirror("ride") == null && summary("ride") == null }
        paceMirrorUpdate()
        val live = record("ride", mirrored = true, revision = 2)
        adapter.post(live)
        waitForMirror("ride", revision = 2)

        // The last content is the activity's own alone, no longer local-only: a bridge that ignores local-only would
        // show a mirror's last content beside it.
        paceMirrorUpdate()
        adapter.post(ended(live, System.currentTimeMillis() + 60_000))
        Device.waitUntil("the last content is the activity's own, and the mirror is gone") {
            Device.shown("ride")?.notification?.let {
                it.flags and (Notification.FLAG_ONGOING_EVENT or Notification.FLAG_LOCAL_ONLY) == 0 && it.timeoutAfter > 0
            } == true && mirror("ride") == null && summary("ride") == null
        }
        adapter.post(ended(live, System.currentTimeMillis() - 1))
        Device.waitForGone("ride")

        adapter.post(record("other", mirrored = true))
        waitForMirror("other")
        adapter.cancel("other")
        Device.waitUntil("a cancel takes the mirror") { mirror("other") == null && summary("other") == null }
    }

    // LU-MIRROR-5
    @Test
    fun aMirrorWhoseActivityWentAnotherWayGoesToo() {
        // A swipe of the activity's notification sends its delete intent: the mirror goes with it.
        adapter.post(record("swiped", mirrored = true))
        val own = Device.waitForShown("swiped")
        waitForMirror("swiped")
        manager.cancel(Device.TAG_PREFIX + "swiped", Device.NOTIFICATION_ID)
        checkNotNull(own.deleteIntent).send()
        Device.waitUntil("the mirror of a dismissed activity is gone") { mirror("swiped") == null && summary("swiped") == null }

        // A notification that went without a word, as a stopped service's does: the next observation finds the
        // mirror alone, once Android had the time to list the activity.
        val prompt = AndroidAdapter(context, listingGrace = 0)
        prompt.post(record("stopped", mirrored = true))
        Device.waitForShown("stopped")
        waitForMirror("stopped")
        manager.cancel(Device.TAG_PREFIX + "stopped", Device.NOTIFICATION_ID)
        Device.waitForGone("stopped")
        prompt.observe()
        Device.waitUntil("an observation takes the mirror left alone") { mirror("stopped") == null && summary("stopped") == null }

        // A mirror that went without a word leaves its summary alone, beside an activity that Android still lists.
        prompt.post(record("lone", mirrored = true))
        waitForMirror("lone")
        Device.waitUntil("the mirror's group has a summary") { summary("lone") != null }
        manager.cancel(MIRROR_TAG + "lone", Device.NOTIFICATION_ID)
        Device.waitUntil("the mirror is gone") { mirror("lone") == null }
        prompt.observe()
        Device.waitUntil("an observation takes the summary left alone") { summary("lone") == null }
        Device.waitForShown("lone")
        prompt.cancel("lone")
    }

    // LU-MIRROR-7
    @Test
    fun aHeldActivityIsMirroredAndItsServicesNotificationStaysOnThePhone() {
        val held = record("held", mirrored = true).apply { getJSONObject("origin").put("placement", "foreground") }
        adapter.write(JSONArray().put(JSONObject(held.toString()).put("reportedState", "unknown")))
        adapter.post(held)
        waitForMirror("held")
        ForegroundProbeService.attach(context)
        Device.waitUntil("the service holds the activity, local-only") {
            manager.activeNotifications.firstOrNull { it.tag == null && it.id == LiveUpdateForeground.NOTIFICATION_ID }
                ?.notification?.let { it.flags and Notification.FLAG_LOCAL_ONLY != 0 } == true
        }
        paceMirrorUpdate()
        adapter.post(JSONObject(held.toString()).put("snapshot", record("held", mirrored = true, revision = 1).getJSONObject("snapshot")))
        waitForMirror("held", revision = 1)
        adapter.cancel("held")
        Device.waitUntil("the mirror goes with the held activity") { mirror("held") == null }
    }

    // LU-V2-MODEL-3, LU-MIRROR-7
    @Test
    fun aHeldAndMirroredActivityTakesAnotherStyleInTheServiceAndTheMirror() {
        // The progress style is of API 36.
        assertTrue(Build.VERSION.SDK_INT >= 36)
        fun styled(style: JSONObject, revision: Long) = v2Snapshot(style, revision).apply {
            getJSONObject("presentation").put("watchMirror", true)
        }
        val progress = Device.progressStyle(25)
        val held = v2Record("held", "progress", styled(progress, 0))
            .apply { getJSONObject("origin").put("placement", "foreground") }
        adapter.write(JSONArray().put(JSONObject(held.toString()).put("reportedState", "unknown")))
        adapter.post(held)
        assertEquals(Device.PROGRESS_STYLE, Device.styleOf(waitForMirror("held")))
        // The service's notification is an update of the one the activity has under the foreground id.
        paceMirrorUpdate()
        ForegroundProbeService.attach(context)
        Device.waitUntil("the service holds the activity") { serviceHolds()?.let(Device::styleOf) == Device.PROGRESS_STYLE }

        val big = JSONObject().put("kind", "bigText").put("value", JSONObject().put("text", "Left at the door"))
        paceMirrorUpdate()
        adapter.post(JSONObject(held.toString()).put("snapshot", styled(big, 1)))
        Device.waitUntil("the service shows the other style") { serviceHolds()?.let(Device::styleOf) == Device.BIG_TEXT_STYLE }
        assertEquals(Device.BIG_TEXT_STYLE, Device.styleOf(waitForMirror("held", revision = 1)))
        // The summary carries no style: the group stays one card.
        assertNull(Device.styleOf(checkNotNull(summary("held")).notification))
    }

    /** The notification of the activity that the probe service holds under the foreground id. */
    private fun serviceHolds(): Notification? = manager.activeNotifications
        .firstOrNull { it.tag == null && it.id == LiveUpdateForeground.NOTIFICATION_ID && it.isOngoing }
        ?.notification?.takeIf { it.flags and Notification.FLAG_FOREGROUND_SERVICE != 0 }

    // LU-MIRROR-7
    @Test
    fun aScheduledStartBringsItsMirrorAtItsTime() {
        val startAt = System.currentTimeMillis() + 5_000
        val later = record("later", mirrored = true)
            .put("state", "scheduled").put("awaitingObservation", false)
            .apply { getJSONObject("origin").put("startAt", startAt) }
        Device.dispatch("write", JSONObject().put("records", JSONArray().put(JSONObject(later.toString()).put("reportedState", "unknown"))))
        Device.dispatch("schedule", JSONObject().put("record", later))
        assertNull(mirror("later"))
        Device.waitForShown("later")
        assertTrue(System.currentTimeMillis() >= startAt)
        waitForMirror("later")
    }

    // LU-MIRROR-6
    @Test
    fun aPersonsDismissalOfTheMirrorStopsIt() {
        // The lifecycle stores the receipt before it posts: a dismissal is kept for a stored activity alone.
        adapter.write(JSONArray().put(record("ride", mirrored = true)))
        adapter.post(record("ride", mirrored = true))
        val mirror = waitForMirror("ride")
        // As a swipe on the watch does, through the bridge: the phone's mirror is cancelled, and its intent sent.
        manager.cancel(MIRROR_TAG + "ride", Device.NOTIFICATION_ID)
        checkNotNull(mirror.deleteIntent).send()
        Device.waitUntil("the dismissal is kept, and the summary gone") {
            summary("ride") == null &&
                context.getSharedPreferences(Device.PREFERENCES, 0).getStringSet(DISMISSED_MIRRORS, null)?.contains("ride") == true
        }
        paceMirrorUpdate()
        adapter.post(record("ride", mirrored = true, revision = 1))
        val own = Device.waitForShown("ride", revision = 1)
        Thread.sleep(1_000)
        assertNull(mirror("ride"))
        // Not mirrored any more, the activity is no longer the phone's alone.
        assertEquals(0, own.flags and Notification.FLAG_LOCAL_ONLY)
        // Not an event of the activity: the person did not dismiss the activity.
        assertEquals(0, EventStore(context).size())
        // The activity's end forgets it.
        adapter.cancel("ride")
        assertFalse(
            context.getSharedPreferences(Device.PREFERENCES, 0).getStringSet(DISMISSED_MIRRORS, emptySet())!!.contains("ride"),
        )
    }

    private companion object {
        const val MIRROR_TAG = "liveupdate-rs-watch:"
        const val MIRROR_CHANNEL = "liveupdate-rs.watch.v1"
        const val ALERT_CHANNEL = "liveupdate-rs.alerts.v1"
        const val MIRROR_REVISION = "io.github.1eedaegon.liveupdate.mirrorRevision"
        const val DISMISSED_MIRRORS = "mirrorsDismissed"
        const val SUMMARY_TAG = "liveupdate-rs-watch-group:"
    }
}
