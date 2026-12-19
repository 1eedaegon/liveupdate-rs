# Technical design

- `Held` carries `last: Notification`. `attachHeld` and `update` set it with each `show`.
- `SHED_CHECK_MS = 1_200` and `SHED_CHECKS = 3`. A `Handler` on `Looper.getMainLooper()` runs
  `postDelayed(SHED_CHECK_MS)`.
- `shownAgainIfShed(notification, checks)` runs under `lock`. It compares the held activity's `last` to
  the notification by identity, reads `NotificationManager.activeNotifications`, and compares the
  `snapshot.revision` of `RECORD_EXTRA`.

## Test

`ExtensionsInstrumentationTest.aServicesPostThatAndroidShedsIsPostedAgain` (LU-FGS-11):

1. Post an activity with the placement.
2. Update a notification of the test package 20 times at once, under another tag. Android's average of
   the time between posts then falls far below 0.2 s.
3. Attach a service. Android drops that attach. The test waits for the notification to be the service's.
4. Do the same burst again, then post revision 1, which goes through the service. Android drops it. The test
   waits for revision 1, as the service's.

Before the change both waits time out, since nothing posts again; after it they pass in about 1.2 s.
