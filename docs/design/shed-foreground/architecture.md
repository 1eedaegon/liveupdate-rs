# Architecture

| Part | Change |
| --- | --- |
| `LiveUpdateForeground` | The held activity keeps the notification it last showed. After each `show`, a check on the main looper, 1.2 s later, posts it again where Android's list shows it under the service's id without `FLAG_FOREGROUND_SERVICE` or at an older revision. |
| Crate, contract | None. |

The check runs on the main looper, where a service runs its lifecycle. It holds no reference to the
service; it reads the held activity under the library's lock, as `update` and `release` do.
