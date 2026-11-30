# System design

## The member

`AndroidPresentation { watch_mirror: true, .. }` is `"watchMirror": true` in JSON, and is left out when
false. The lifecycle refuses it:
- with `UNSUPPORTED_FEATURE` where the capability `watchMirror` is false: a watch, or an AAR before the
  mirror;
- with `INVALID_INPUT` beside `local_only: true`.

The check is the same for a start, an update and a scheduled start.

## The adapter, at each post of an activity

1. The activity's own notification is built as before. With `watchMirror` it is also local-only, until its
   last content.
2. Then the mirror, under the tag `liveupdate-rs-watch:` + id and the notification id 1:
   - **Removed at the end**, before the last content is posted or removed. The last content is the
     activity's own alone and not local-only, which any bridge takes, Galaxy Wearable's too.
   - **Removed** when the presentation has no `watchMirror`, when the adapter does not offer it, or when
     the person dismissed it.
   - **Posted** otherwise.
3. A cancel of the activity cancels its mirror and forgets its dismissal.

## The mirror's notification

The renderer builds it from the same record, with the activity's content: title, status, style,
icons, color, actions and content intent. It differs from the activity's notification in these ways:

- It is not ongoing, carries no request for promotion and no Ongoing Activity, and is not local-only.
- It has no record extra: the bridge carries the extras to the watch.
- Its delete intent is the mirror's (`liveupdate://mirror/<id>`).
- It is in the group `liveupdate-rs-watch:<id>`, so that Android does not bundle it with the activity.
  The group has a summary under the tag `liveupdate-rs-watch-group:<id>`, on the mirror's channel,
  local-only and alerting by its children. The adapter posts it before the mirror when Android does not
  list it, and on every revision that alerts, since a listing may still show a summary whose cancel is on
  its way. A quiet revision posts none: Android drops an application's updates above about five a
  second. Without a summary Android groups the lone child again after a delay and posts it again, and
  the bridge sends that post as a second alert. Every removal of the mirror removes
  the summary too. An observation removes a summary with the mirror it sweeps, and one whose mirror is gone.
- A revision that alerts is not alert-once: Android does not alert an alert-once update, and the bridge
  mutes it on the watch. A quiet revision is, so it stays quiet if a person raises the mirror's channel.
- Its channel is the mirror's, `liveupdate-rs.watch.v1`, at importance MIN: quiet on the phone and on
  the watch.
- A revision that alerts goes on the alerting channel at HIGH, so the watch vibrates. The mirror alerts
  the phone too, so the activity's own notification does not alert while it is mirrored. The phone and
  the watch then alert once each. The other way does not exist. On 2026-11-27 a HIGH notification that
  was a group child with `GROUP_ALERT_SUMMARY` (what `NotificationCompat.setSilent` does) was quiet on the
  phone, and the bridge muted it on the watch as well: `suppressAlertingDueToGrouping-suppressed`, `alert
  set to 0`. A mirror that is quiet on the phone is quiet on the watch.

## The person's no

The mirror's delete intent reaches `LiveUpdateDismissReceiver` with the action
`io.github.eedaegon.liveupdate.MIRROR_DISMISSED`. The adapter adds the id to a set in its preferences,
under one lock. It keeps only ids whose receipts are stored: an id is added only when its receipt is
stored, and every change drops the ids whose receipts went. While the person's no stands, the activity
is not mirrored, so its own notification is no longer local-only either. A "Clear all" in the phone's
silent section dismisses the mirror too, and counts as a no. Android sends no
delete intent for a cancel by the application. A dismissal that the bridge echoes back after the
application's own cancel reaches no notification, so it changes nothing.
