# Task list

- [x] The bridge measured on the S23 and the Galaxy Watch4 (PRD).
- [x] PRD, architecture, system and technical design.
- [x] Measure: a HIGH mirror kept quiet on the phone by its group (`setSilent`'s way) is muted on the watch too
  (2026-11-27). The mirror alerts both, and the activity's own notification stays quiet then.
- [x] Spec rows (LU-MIRROR-1 to 6), then tests first, seen failing: `tests/mirror.rs` did not compile without
  the member and the capability.
- [x] Crate and AAR.
- [x] On the S23: `MirrorInstrumentationTest` (4 of 4), and `consumer.sh run` with its mirror check.
- [x] The consumer application's mirror on the watch, worn (0.11.0).
- [x] Review, gates, pull request (0.11.0).
- [x] Measure, worn (2026-11-29): one revision that alerted vibrated the watch twice; Android grouped the lone
  mirror again and posted it again.
- [x] LU-MIRROR-8, then its test seen failing; the summary of the mirror's group, also on each revision that
  alerts, and swept with its mirror.
- [x] On the S23: `MirrorInstrumentationTest` (8 of 8); worn, the alerting revision vibrated the watch once,
  with one card.
- [x] A quiet revision on the watch's card (2026-12-02): Galaxy Wearable holds it only while the phone is in use
  (`USING_PHONE`) and sends it when the screen goes off, or at once with the screen off; the card showed
  it. No cancel and post again is needed.
- [x] The last content of a mirrored activity on the watch (2026-11-30, wrist detection off): Galaxy Wearable
  sent the activity's own local-only last content beside the mirror's, two items in one card. An end now
  removes the mirror, and the last content is the activity's own, not local-only (LU-MIRROR-5).
- [x] Measured: "Clear all" on the phone dismissed the activity's own promoted notification with the mirror;
  a swipe on the watch stopped the mirror alone, and the next update was neither mirrored nor local-only.
