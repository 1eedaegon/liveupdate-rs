# Watch mirror PRD

## Problem

A phone's activity does not reach a paired watch. Android's bridging leaves ongoing notifications
out, and Live Updates are ongoing. The bridging guide says that Live Updates may still be bridged,
depending on the Wear OS version and the maker. On 2026-11-26 Galaxy Wearable did not bridge them to
a Galaxy Watch4 Classic on Wear OS 6, paired with the S23. Its bridge logged
`NotificationChecker.checkIgnoreCase - onGoing`, then `Discarding notification`. That happened with the
application allowed for the watch, the watch worn, and the phone's screen either on or off.

The library serves a watch application already: its activity is an Ongoing Activity on the watch
face. A phone application has nothing on the watch. The owner asked for both.

## What the bridge does, measured

On 2026-11-26 a throwaway application posted plain notifications on the S23 while the Galaxy Watch4
Classic was worn. It is in no commit.

- A notification that is not ongoing reaches the watch at importance MIN and at LOW, without
  vibrating. At DEFAULT and at HIGH it reaches the watch and vibrates it.
- The bridge ignores `FLAG_ONLY_ALERT_ONCE`: every update of a HIGH notification vibrated the watch again.
- An update with the same tag and id replaces the watch's card in place.
- A cancel on the phone removes the card from the watch. A dismissal on the watch cancels the
  notification on the phone, which sends its delete intent.
- The card shows the large icon (cropped round) or the application's icon, with an application badge.
  It shows the title, the time, the text, and the color as a tint. It shows no progress bar. Its
  content intent and its actions are carried, and a tap on the watch runs them on the phone.
- While the watch is off the wrist, the bridge queues a notification (`NOT_WEARING_WATCH`) and sends it
  once the watch is worn.
- A notification in an explicit group is bridged. A promoted notification in an explicit group stays
  promoted.

On 2026-11-29 the consumer application's mirror was posted on the S23 with the Watch4 worn:

- A mirror that was a group's only child, without a summary, vibrated the watch twice for one revision
  that alerted. About three seconds after the post, Android 16 grouped it again
  (`GroupHelper.onNotificationPostedWithDelay`) and posted it again, and the bridge sent that post too.
  With a summary of its own group, posted before it, the revision vibrated the watch once.
- The bridge does not honor `FLAG_LOCAL_ONLY`: it sent the local-only summary (`mute:true`). The watch
  showed the summary and the mirror as one card.
- A quiet update of a mirror already on the watch (importance MIN, no alert) was held:
  `pending:ALERT_MUTE`, with or without `FLAG_ONLY_ALERT_ONCE`, and a revision that alerts is sent and
  vibrates. What held it was the phone in use, not the update (2026-12-02): with the S23's screen on and
  unlocked the bridge keeps what does not alert (`pending maintain why USING_PHONE`) and flushes it when the
  screen goes off; with the screen off it sent a quiet update to 60% at once (`send:SEND`, `mute:true`), and
  the watch's card showed 60%.

## Goal

A phone application can show its activity on a paired watch through the bridge that the watch already
has, and needs no watch application to do it.

## Required capabilities

- `AndroidPresentation::watch_mirror: bool` (JSON `watchMirror`, left out when false). With it, the AAR
  posts a second notification beside the activity's own: the mirror. The mirror is not ongoing and
  not promoted, and it carries the same content.
- A capability, `watchMirror`, is true on a phone with an AAR that has the mirror. It is false on a watch,
  and from an earlier AAR. The lifecycle refuses a request that asks for the mirror where the capability
  is false (`UNSUPPORTED_FEATURE`), as it refuses an action target.
- `local_only` and `watch_mirror` together are contradictory: `INVALID_INPUT`.
- The activity's own notification is local-only while it is mirrored. A watch whose bridge takes Live
  Updates then shows one card, not two.
- Revisions:
  - An ordinary revision updates the mirror quietly: importance MIN on the phone, and no vibration on the
    watch.
  - A revision with `alert: true` goes to the mirror through the alerting channel, and the watch vibrates.
    The activity's own notification does not alert then: the mirror alerts the phone. The bridge mutes a
    notification that the phone keeps quiet by its group, so a mirror cannot vibrate the watch alone.
- The end:
  - An end removes the mirror. The last content is the activity's own alone and not local-only, which every
    bridge takes: Galaxy Wearable ignores local-only, and showed a mirror's last content beside the
    activity's own, two items in one card (2026-11-30).
  - An update that turns the mirror off removes it.
- A person who dismisses the mirror, on the watch or on the phone, has said no. That activity is not
  mirrored again.
- The mirror's channel is named by string resources that an application overrides, as the other channels
  are.

## The cost

The phone lists the mirror as a second notification. At importance MIN, One UI shows it in the silent
section, collapsed to one line (seen on the S23). It is opt-in for that reason.

## Out of scope

- A progress bar on the watch: the card has none. The status text says what the bar says.
- Mirroring on a watch, for the watch's phone.
- An event for the mirror's dismissal: the activity goes on, on the phone.

## Success criteria

- Rust: the member's JSON, its refusal without the capability, and the contradiction with `local_only`.
- Device tests:
  - The mirror is posted under its own tag, on its own channel, and is not ongoing.
  - The activity's own notification is local-only while mirrored.
  - An alerting revision goes on the alerting channel, and an update without the member removes the mirror.
  - The end removes the mirror, and the last content is the activity's own, not local-only.
  - A dismissal stops the mirror.
  - The lifecycle's observation ignores the mirror.
- On the S23 with the Galaxy Watch4 worn: the consumer application's mirror is on the watch, it is
  updated in place, it vibrates only for an alerting revision, and it goes when the activity ends.
- Tests are written and seen failing first.
