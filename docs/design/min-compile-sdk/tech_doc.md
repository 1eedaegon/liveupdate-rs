# Technical design

- `android/build.gradle.kts`: `defaultConfig { aarMetadata { minCompileSdk = 36 } }`.
- `android/consumer-rules.pro`: `-dontwarn android.app.Notification$Metric*`, which names
  `Notification$MetricStyle`, `Notification$Metric` and its inner classes.
- `tests/android/consumer/app/build.gradle.kts`: `compileSdk` from the property `consumer.compileSdk`, 36
  by default; `tests/android/consumer.sh` passes `COMPILE_SDK` as it. A published AAR from 1.0.1 to 1.1.2
  asks for 37: `COMPILE_SDK=37` builds it.
- README, Install: a host compiles against API 36 or later.

## Test

- `tests/android/aar.sh::the_metadata_asks_a_host_for_compile_sdk_36` (LU-AAR-4): the AAR's
  `aar-metadata.properties` has `minCompileSdk=36`. Fails on 1.1.2's AAR (37).
- The consumer application (CI's emulator job) builds at compileSdk 36, debug checks and release with R8,
  and runs its checks. Fails on 1.1.2 at `checkReleaseAarMetadata`.
- `tests/android/consumer.sh::metric_check` (LU-AAR-4): from 1.0.0, on API 37, the consumer application
  built at compileSdk 36 with R8 starts a metric style, and Android shows it in its own `MetricStyle`.
- `tests/docs.rs::the_readme_installs_this_version_and_its_aar`: the README names `compileSdk = 36`, the
  value of the AAR's metadata.
