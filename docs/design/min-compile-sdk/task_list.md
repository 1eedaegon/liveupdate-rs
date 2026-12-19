# Task list

- [x] Reported by the liveactivity session: rumia (compileSdk 36) fails at `checkDebugAarMetadata` on 1.1.2.
- [x] PRD, architecture, system design and technical design.
- [x] Spec row LU-AAR-4.
- [x] Tests, seen failing: the AAR's metadata on 1.1.2's AAR (37) and the README, locally.
- [x] `minCompileSdk = 36` and the README. CI on PR #64 without the consumer rule: the consumer at
  compileSdk 36 failed at `minifyReleaseWithR8`, "Missing class android.app.Notification$MetricStyle" and
  six more, all `Notification$Metric*`; the AAR check failed for the rule.
- [x] The consumer rule.
- [x] Review: nothing critical or high. Taken from it: nothing showed that R8 in a host on API 36 left the
  metric style working, so the consumer application now posts one on API 37 and finds Android's
  `MetricStyle` (`metric_check`); the spec's table names that check.
- [x] CI on PR #64: the AAR check, the docs, spec coverage, and on the API 37 emulator the consumer
  application at compileSdk 36 with R8: "metric: shown in Android's MetricStyle, then removed".
