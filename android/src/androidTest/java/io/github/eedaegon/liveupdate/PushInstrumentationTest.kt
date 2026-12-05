package io.github.eedaegon.liveupdate

import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.eedaegon.liveupdate.Device.context
import io.github.eedaegon.liveupdate.Device.manager
import io.github.eedaegon.liveupdate.Device.v2Snapshot
import org.json.JSONObject
import org.junit.After
import org.junit.AfterClass
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File

/**
 * A data message from the app's server, handed to `LiveUpdatePush.handle` as a messaging service does. The test
 * process never sets up ndk-context: the push builds its own client from the context it is given, and loads the
 * library that the manifest's meta-data names.
 */
@RunWith(AndroidJUnit4::class)
class PushInstrumentationTest {
    @Before
    fun prepare() = Device.prepare()

    @After
    fun clear() = Device.clear()

    private fun standard(revision: Long, status: String) =
        v2Snapshot(JSONObject().put("kind", "standard"), revision).put("status", status)

    private fun member(command: String, body: JSONObject): Map<String, String> =
        mapOf(LiveUpdatePush.DATA_KEY to body.put("v", 1).put("command", command).toString())

    private fun start(key: String) = member(
        "start",
        JSONObject().put(
            "request",
            JSONObject()
                .put("activityKey", key)
                .put("schemaVersion", 2)
                .put("template", "standard")
                .put("fallback", "notification")
                .put("visibility", "public")
                .put("snapshot", standard(0, "Preparing")),
        ),
    )

    private fun update(key: String, revision: Long, status: String) =
        member("update", JSONObject().put("activityKey", key).put("snapshot", standard(revision, status)))

    private fun end(key: String) =
        member("end", JSONObject().put("activityKey", key).put("policy", JSONObject().put("kind", "immediate")))

    /** The one event that the last push stored. */
    private fun pushed(): JSONObject {
        val events = EventStore(context).drain().getJSONArray("events")
        assertEquals(events.toString(), 1, events.length())
        val event = events.getJSONObject(0)
        assertEquals("pushed", event.getJSONObject("kind").getString("kind"))
        return event
    }

    // LU-PUSH-8
    @Test
    fun aMessageThatIsNotTheLibrarysIsLeftAlone() {
        assertTrue(AndroidAdapter(context).capabilities().getJSONObject("presentation").getBoolean("push"))
        assertFalse(LiveUpdatePush.handle(context, mapOf("chat" to "Hello")))
        assertTrue(manager.activeNotifications.isEmpty())
        assertEquals(0, EventStore(context).size())
        // A member that is not a payload is the library's, and names nothing to store an event of.
        assertTrue(LiveUpdatePush.handle(context, mapOf(LiveUpdatePush.DATA_KEY to "{")))
        assertTrue(manager.activeNotifications.isEmpty())
        assertEquals(0, EventStore(context).size())
    }

    // LU-PUSH-8
    @Test
    fun aPushBeginsUpdatesAndEndsTheActivityOfItsKey() {
        assertTrue(LiveUpdatePush.handle(context, start("ride:1")))
        val started = pushed()
        val id = started.getString("activityId")
        assertEquals("start", started.getJSONObject("kind").getString("command"))
        assertEquals("ride:1", started.getJSONObject("kind").getString("activityKey"))
        assertFalse(started.getJSONObject("kind").has("code"))
        Device.waitForShown(id)

        Device.paceUpdate()
        assertTrue(LiveUpdatePush.handle(context, update("ride:1", 1, "Two minutes away")))
        val updated = pushed()
        assertEquals(id, updated.getString("activityId"))
        assertEquals(1, updated.getJSONObject("kind").getLong("revision"))
        val shown = Device.waitForShown(id, revision = 1)
        assertEquals("Two minutes away", shown.extras.getString(android.app.Notification.EXTRA_TEXT))

        // What the lifecycle makes of a stale push, and of a key without a live activity.
        assertTrue(LiveUpdatePush.handle(context, update("ride:1", 0, "Late")))
        assertEquals("STALE_REVISION", pushed().getJSONObject("kind").getString("code"))
        assertTrue(LiveUpdatePush.handle(context, update("ride:9", 2, "Nobody")))
        val unknown = pushed()
        assertEquals("", unknown.getString("activityId"))
        assertEquals("NOT_FOUND", unknown.getJSONObject("kind").getString("code"))

        assertTrue(LiveUpdatePush.handle(context, end("ride:1")))
        assertEquals(id, pushed().getString("activityId"))
        Device.waitForGone(id)
    }

    // LU-PUSH-10
    @Test
    fun aLayersMemberGoesToTheLayersEntryAlone() {
        assertTrue(AndroidAdapter(context).capabilities().getJSONObject("presentation").getBoolean("pushLayer"))
        // The tests' library plays a layer whose entry answers what it was given.
        val layer = JSONObject().put("command", "update").put("activityKey", "layout:1").put("revision", 2).toString()
        assertTrue(LiveUpdatePush.handle(context, mapOf(LiveUpdatePush.LAYER_KEY to layer)))
        val event = pushed()
        assertEquals("layered", event.getString("activityId"))
        assertEquals("layout:1", event.getJSONObject("kind").getString("activityKey"))
        assertEquals(2, event.getJSONObject("kind").getLong("revision"))
        // Both members: the layer's alone, and liveupdate's member begins nothing.
        val both = start("ride:1") + (LiveUpdatePush.LAYER_KEY to layer)
        assertTrue(LiveUpdatePush.handle(context, both))
        assertEquals("layout:1", pushed().getJSONObject("kind").getString("activityKey"))
        assertTrue(manager.activeNotifications.isEmpty())
        // An answer without a command stores nothing, nor one whose key or revision the crate would refuse: the
        // crate would refuse the whole batch that it is drained in.
        assertTrue(LiveUpdatePush.handle(context, mapOf(LiveUpdatePush.LAYER_KEY to "{")))
        for (odd in listOf(
            JSONObject().put("command", "update").put("activityKey", ""),
            JSONObject().put("command", "update").put("activityKey", "-ride"),
            JSONObject().put("command", "update").put("activityKey", "r".repeat(129)),
            JSONObject().put("command", "update").put("activityKey", "layout:1").put("revision", 9_007_199_254_740_992L),
        )) {
            assertTrue(LiveUpdatePush.handle(context, mapOf(LiveUpdatePush.LAYER_KEY to odd.toString())))
        }
        assertEquals(0, EventStore(context).size())
    }

    // LU-PUSH-11
    @Test
    fun aLayersReplaceIsStoredAndReadBackByTheCrate() {
        assertTrue(AndroidAdapter(context).capabilities().getJSONObject("presentation").getBoolean("pushReplace"))
        // A layer that applied another layout as an update answers `replace`.
        val replace = JSONObject().put("command", "replace").put("activityKey", "layout:1").put("revision", 4)
        assertTrue(LiveUpdatePush.handle(context, mapOf(LiveUpdatePush.LAYER_KEY to replace.toString())))
        assertEquals(1, EventStore(context).size())
        NativeRust.initialize(context)
        try {
            val drained = JSONObject(NativeRust.run("events", ""))
            val events = drained.getJSONObject("ok").getJSONArray("events")
            assertEquals(drained.toString(), 1, events.length())
            val kind = events.getJSONObject(0).getJSONObject("kind")
            assertEquals("replace", kind.getString("command"))
            assertEquals("layout:1", kind.getString("activityKey"))
            assertEquals(4, kind.getLong("revision"))
        } finally {
            NativeRust.release()
        }
        // Any other command is still the crate's to refuse, and stores nothing.
        val odd = JSONObject().put("command", "carousel").put("activityKey", "layout:1")
        assertTrue(LiveUpdatePush.handle(context, mapOf(LiveUpdatePush.LAYER_KEY to odd.toString())))
        assertEquals(0, EventStore(context).size())
    }

    companion object {
        /**
         * The Rust coverage counters of this process, written again after the push ran: the push's native entry
         * runs here, and the counters are the process's whole count.
         */
        @JvmStatic
        @AfterClass
        fun writeCoverage() {
            val file = File(context.filesDir, "liveupdate.profraw")
            println("liveupdate: Rust coverage written=${NativeRust.writeCoverage(file.absolutePath)}")
        }
    }
}
