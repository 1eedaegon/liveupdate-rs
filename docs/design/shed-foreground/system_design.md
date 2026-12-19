# System design

## Why 1.2 s and three times

Android keeps an average time between a package's posts: new = 0.8 × old + 0.2 × wait. It drops an update
while 1 / average is above 5. After a long burst the average is near 0, so one post after a wait of 1.2 s
brings it to at least 0.24 s, under the rate of 5. The device tests pace their updates by the same wait.
An application that keeps posting faster can keep the average down: the AAR stops after three posts, and
the activity's next post is shown through the service as before.

## The check

For the notification `n` that a service was last given for the held activity:

1. If the library no longer holds an activity, or holds one whose last notification is not `n`, stop:
   a newer post has its own check, and a release or a detach leaves the notification to Android.
2. Read Android's list for the notification under `NOTIFICATION_ID` without a tag. Without one, stop:
   a person who swiped away a service's notification (allowed from Android 14) keeps it removed.
3. If it carries a newer revision than `n`, stop. If it has `FLAG_FOREGROUND_SERVICE` and the revision
   of `n`, stop.
4. If Android says that the service left the foreground, stop: a service that called `stopForeground`
   itself rather than `detach`. `Service.getForegroundServiceType()` tells it from API 29, for a service
   put in the foreground with a type, as every service is from API 34. Before that, such a service may be
   put back in the foreground within 4 s; `detach`'s documentation says so.
5. Otherwise post `n` through the service again (`startForeground`) and, before the third time, check
   again 1.2 s later. `n` is the notification that Android dropped: the attach's never alerts, and a
   revision that alerts alerts when it is posted again, late.

The revision is read from the record in the notification's extras. A notification without one, as an
application's own under that id, is older than `n`.

A `startForeground` that throws, as for a service that Android already stopped, is logged and ends the
looking.
