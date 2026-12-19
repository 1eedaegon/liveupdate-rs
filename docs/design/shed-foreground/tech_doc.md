# Technical design

- `Held` carries `last: Notification`. `attachHeld` and `update` set it with each `show`.
- `SHED_CHECK_MS = 1_200` and `SHED_CHECKS = 3`. A `Handler` on `Looper.getMainLooper()` runs
  `postDelayed(SHED_CHECK_MS)`.
- `showAgainIfShed(notification, checks)` runs under `lock`. It compares the held activity's `last` to
  the notification by identity, reads `NotificationManager.activeNotifications`, and compares the
  `snapshot.revision` of `RECORD_EXTRA`. `leftTheForeground` asks `Service.getForegroundServiceType()`
  from API 29, for a service put in the foreground with a type. A failing binder call ends the looking.

## Test

`ExtensionsInstrumentationTest.aServicesPostThatAndroidShedsIsPostedAgain` (LU-FGS-11):

1. Post an activity with the placement.
2. Update a notification of the test package 20 times at once, under another tag. Android's average of
   the time between posts then falls far below 0.2 s.
3. Attach a service. Android drops that attach. The test waits for the notification to be the service's.
4. Do the same burst again, then post revision 1, which goes through the service. Android drops it. The test
   waits for revision 1, as the service's.

Before the change the first wait timed out in CI's emulator (API 37); after it both pass in about 1.2 s.

`aServiceThatDetachedBeforeTheLookIsNotPutBackInTheForeground`: the same burst and attach, then
`detach` at once; 4 s later the notification is still not the service's.
