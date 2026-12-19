# Shed foreground post PRD

## Problem

Android drops a package's notification update when the package posts faster than about five a second.
Its average of the time between posts takes a fifth of the newest wait, so after a burst an update
less than a second after the previous post is dropped ("Package enqueue rate is … Shedding" in logcat,
at most every 5 s). `startForeground` is an update of the notification under the service's id, and it is
dropped the same way.

Found on 2026-12-06 on the Galaxy S23 (Android 17), in the device tests of 1.1.0. Each test
posted the activity and its updates, and a service then attached to it at once. The notification stayed
the adapter's ordinary one, without `FLAG_FOREGROUND_SERVICE`; the log named its key,
`…|1280638977|null`, which is `LiveUpdateForeground.NOTIFICATION_ID` without a tag. The build before
1.1.0 failed the same two tests. The tests now wait 1.2 s before such an update.

An application has no wait to make. It starts the activity, updates it and starts its service as its
own work needs. What the library does then:

- **An attach that Android drops** leaves the notification not the service's: a person can swipe it away
  while the service runs, and Android does not show it as the service's.
- **An update through the service that Android drops** leaves older content in the shade. A service that
  detaches later has Android post that older content once more (LU-FGS-4).
- Either stays so until the next post of the activity, which may not come.

## Goal

A notification that a service holds shows the content last given to it, as the service's, even when
Android dropped that post.

## Required capabilities

- After each post through a service, the AAR looks at what Android shows under the service's id,
  1.2 s later. If it is not the service's, or carries an older revision, the AAR posts the same
  notification through the service again. It looks up to three times, 1.2 s apart.
- What a person removed is left removed. A newer post, a release or a detach stops the looking.

## Non-goals

- Ordinary updates of tagged activities. Android drops them as it drops any application's. The
  lifecycle's observation already tells what is shown.
- Pacing an application's own posts.
