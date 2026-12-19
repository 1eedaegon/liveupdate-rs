# System design

The Android Gradle plugin of a host compares its `compileSdk` with each AAR's `minCompileSdk` before it
builds. The value is the lowest API whose `android.jar` the host needs for what the AAR asks of it at
build time:

- The host's Kotlin and Java compile only against the AAR's public classes, whose signatures name no class
  newer than API 26.
- R8 in a host's release build reads all of the AAR's code against the host's `android.jar`. A class it
  does not find there is an error. The AAR names the API 36 `Notification.ProgressStyle` and the API 37
  `Notification.MetricStyle` and `Notification.Metric`, each only where `Build.VERSION.SDK_INT` says that
  Android has it. Under 36 the first is missing too; at 36 only the API 37 classes are, and the consumer
  rules tell R8 not to warn of them. R8 keeps such a reference as it is, and Android resolves it where
  the check lets it run. A method of API 37 on a class of 36 (`setSemanticStyle`) is not an error.

So 36 holds, and the metadata says 36.
