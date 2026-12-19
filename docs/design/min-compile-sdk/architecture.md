# Architecture

| Part | Change |
| --- | --- |
| `android/build.gradle.kts` | `defaultConfig.aarMetadata.minCompileSdk = 36`. The AAR itself still compiles against 37. |
| `android/consumer-rules.pro` | `-dontwarn` for the API 37 classes the AAR names, which a host's `android.jar` of 36 lacks. |
| `tests/android/consumer` | Compiles against 36, as the README's lowest host. |
| Crate, contract | None. |
