# Changelog

## Unreleased

## 1.1.3 - 2026-12-19

- test: a host on compileSdk 36 builds with the AAR, whose metadata asks for 36 (LU-AAR-4) (`6d0f521`)
- fix: the AAR asks a host to compile against API 36, not the 37 that the Android Gradle plugin 9 wrote by default (`e5b730d`)
- fix: R8 in a host on API 36 leaves the AAR's references to the API 37 metric style as they are (`7753c56`)
- test: the consumer application built at compileSdk 36 with R8 shows a metric style in Android's MetricStyle on API 37 (`ee39747`)
- docs: the compileSdk fix's task list is done (`606f343`)

## 1.1.2 - 2026-12-19

- ci: bump the actions group with 2 updates (`c475748`)
- test: a service's post that Android sheds after a burst is posted again (LU-FGS-11) (`2c22cbc`)
- fix: a service's post that Android sheds after a burst is posted again 1.2 s later, up to three times (`335a7d1`)
- fix: the look after a service's post never puts back older content or a service that left the foreground, and a failing list ends it (`4f9891f`)
- test: the shed tests take ids of their own, which no earlier test's service still holds (`c8b50b9`)
- docs: the shed fix's task list is done (`10be819`)

## 1.1.1 - 2026-12-10

- chore(deps): bump the gradle group with 2 updates (`4fd9a40`)
- chore(deps): serde_json 1.0.157 and serde 1.0.230 in both lock files, past RUSTSEC-2026-0649, -0650 and -0659 and the yanked serde 1.0.229 (`6390104`)
- ci: bump taiki-e/install-action (`32e4cb7`)
- fix: the crate asks for serde_json 1.0.157, past three RustSec advisories, since it parses the JSON a push brings (`a3b32e4`)

## 1.1.0 - 2026-12-05

- feat: a layer's pushed replace is an event, and pushReplace says the AAR stores it (`56db79a`)
- test: the style tests post a progress Android accepts, and a paced update waits out Android's rate (`10c73b9`)

## 1.0.4 - 2026-12-01

- docs: Galaxy Wearable holds a quiet update only while the phone is in use, and the watch's card shows it (`9fc24ae`)

## 1.0.3 - 2026-12-01

- test: avd.sh's start is checked against an emulator that boots, one that never does, and an adb that never answers (`7f854f2`)
- test: avd.sh bounds each adb call and its boot wait by the clock, so an adb that never answers fails the start in time (`bd41d37`)
- test: avd.sh bounds every adb call, tries each setting three times and says which it could not set (`7c9dde4`)
- test: a watch run grants the application's notifications again when Galaxy Wearable blocked them after the install (`65d0756`)
- docs: on a Galaxy Watch, the phone's Galaxy Wearable decides a watch app's notifications (`f77df41`)

## 1.0.2 - 2026-12-01

- docs: the dependency audit PRD checks the crates against RustSec every day and what a pull request adds (`ddf7c51`)
- test: the CI checks ask for a daily, read-only audit of both lock files and a review of a pull request's dependencies (`b0646ea`)
- ci: audit both lock files against RustSec with cargo-deny every day, and review what a pull request adds (`99b8b1c`)
- docs: CONTRIBUTING, SECURITY and testing name the dependency audit (`42cab41`)
- test: the audit checks read the steps, the review job and deny.toml's values, not any line that names them (`5d347a3`)
- ci: each audit step names deny.toml, and unmaintained and unsound crates fail wherever they are in the graph (`665a796`)
- ci: the audit installs cargo-deny 0.22.1, the latest that the pinned install-action knows (`920c603`)
- ci: the audit steps leave deny.toml to cargo-deny's default, the root, which 0.19 and 0.22 both read (`61cf25b`)

## 1.0.1 - 2026-12-01

- chore(deps): bump uuid (`60e16f8`)
- ci: bump the actions group with 2 updates (`8ab66aa`)
- ci: the setup-java pin's comment names the tag it points to, v6.3.0 (`55f98b6`)
- docs: the Android toolchain PRD raises the plugin, Kotlin, Gradle and the NDK without asking more of a host (`2ef412b`)
- test: the AAR's classes carry Kotlin metadata 2.2, and the README's standard library is of that API version (`e16c074`)
- build: the Android Gradle plugin 9.5.3, Kotlin 2.4.21 at language version 2.2, Gradle 9.9.3 and NDK 30.0.16248370 (`1aa06fb`)
- test: the environment check's test runs on its fixture alone, not on a runner's own NDK (`9bb1c29`)
- docs: the toolchain PRD says which standard library the test application runs the AAR on (`dbad192`)

## 1.0.0 - 2026-11-30

- docs: every public struct may gain a member, and has a setter for each (`388cfe2`)
- test: every public struct is non_exhaustive, and has a setter that sets each member (`5778921`)
- feat: a with_ setter for every member of a public struct, and constructors for the two receipts (`50d59fd`)
- test: the tests, the native test library and the consumer build their values with constructors and setters (`ba7369b`)
- docs: the README and the examples build with setters, and say what 1.0 promises (`fd16a3d`)
- feat: every public struct with public members is non_exhaustive (`96b3b3b`)
- docs: a variant with fields may gain one too, and an optional member's setter sets Some (`c39ccb1`)
- test: a variant with fields has a constructor and the attribute, and an optional member's setter takes the value (`08bc3de`)
- feat: an optional member's setter takes the value and sets Some of it (`fe46ed9`)
- feat: a constructor on its enum for each variant with fields (`a5666d3`)
- test: the tests build a variant with its constructor and match it with a rest, and pass a setter the value (`8c5d67e`)
- docs: the README and the examples build variants with their constructors, and a variant may gain a field (`90d5034`)
- feat: every variant with fields is non_exhaustive (`e4c60d5`)
- docs: a newtype variant stays open, and only a variant with named fields may gain one (`9d0c285`)
- test: a newtype variant is built and matched as it is, and has no non_exhaustive (`87df44b`)
- feat: a newtype variant is open again: built and matched as it is (`04d8e97`)
- test: the tests build and match a newtype variant as it is (`a11d8e2`)
- docs: the README builds a newtype variant as it is, and only a variant with named fields gains one (`f3661d1`)
- refactor: a newtype variant has no constructor of its own (`506763e`)
- test: the consumer's icon resource takes its name as a String (`cc06da3`)
- test: the mutant exclusions follow their code to its new lines (`67234cc`)

## 0.12.3 - 2026-11-30

- ci: the Rust job formats the consumer application's library (`0455b5b`)
- chore: git hooks format a commit and check a push, and the dev shell turns them on (`9568cdf`)
- chore: a contribution guide, a code of conduct, a security policy and templates for issues and pull requests (`d1132e0`)
- style: the consumer application's library as rustfmt formats it (`05165c3`)
- chore: the pre-push hook checks the pushed commit, not the working tree (`31c0e33`)
- docs: a mirrored activity's last content is its own alone, which a watch shows as one card (`73aa501`)
- test: the end of a mirrored activity leaves its own last content alone, not local-only (`ac07113`)
- fix: an end removes the mirror, and the activity's own last content is no longer local-only (`66644c9`)

## 0.12.2 - 2026-11-29

- docs: a revision of the mirror that alerts vibrates a watch once (`473c656`)
- test: a revision of the mirror that alerts reaches the watch once, beside its group's summary (`d548fa1`)
- fix: the mirror's group has a summary, so Android does not post the mirror again for a watch to alert twice (`890cde6`)

## 0.12.1 - 2026-11-27

- test: the consumer's check runs on a watch that freezes an application in the background (`437d90d`)
- docs: the consumer's check on a watch, and what the watch decides of it (`db40445`)

## 0.12.0 - 2026-11-26

- test: a layer's member goes to the layer's entry alone and answers in the crate's shape (`2fd1767`)
- feat: a data message's member for a layer above liveupdate goes to the layer's own native entry (`23131e7`)
- docs: a push for a layer above liveupdate (`ae76f3c`)
- test: a layer's answer whose key or revision the crate would refuse is stored as nothing (`861e148`)
- fix: the event store checks a pushed key and revision as the crate does (`6d0784a`)

## 0.11.0 - 2026-11-26

- docs: the design of a watch mirror, from the bridge measured on a Galaxy Watch4 (`0b2d355`)
- docs: a mirror alerts the phone and the watch together, measured (`61a0c7f`)
- test: a mirror to a paired watch, its capability, and its contradiction with local_only (`0ead535`)
- feat: AndroidPresentation::watch_mirror, refused where the adapter does not post a mirror (`1539fc6`)
- test: a mirror beside the activity, its alert, its going and a person's no, on a device (`ad1ff00`)
- feat: the AAR posts a mirror for a paired watch beside a mirrored activity (`96e6d1e`)
- test: the consumer application mirrors a ride to a paired watch (`4eb25f6`)
- docs: a phone's activity on a paired watch through its mirror (`e4d7822`)
- fix: a mirror goes when its activity's notification goes another way, and a person's no lets the activity reach the watch (`a6ea447`)
- test: a held activity and a scheduled start bring their mirror, and the spec's note on two clients is about two processes now (`0c9971b`)
- test: the consumer's push check may run while the device dozes, and its mirror check captures the shade (`974b01c`)
- test: the consumer says so when Galaxy Wearable blocks its watch application (`390b384`)

## 0.10.0 - 2026-11-26

- docs: the design of activities from a push (`837911f`)
- docs: a dependency's JNI function is exported from the host's library, measured (`f8bbad5`)
- test: a push's payload, its run by the activity's key, one lock per process, and its event (`947c2bf`)
- feat: activities from a push, run through the lifecycle by the activity's key (`c5940d3`)
- test: a push handed over as a messaging service does, and the outcome the native entry answers (`5924d51`)
- feat: LiveUpdatePush hands a data message to the lifecycle through the crate's native entry (`f74c156`)
- test: the consumer application takes a start, an update and an end by data message, each in a process the message started (`3eaf289`)
- docs: activities from a push, with the server's example (`13fb1ff`)
- fix: the event store reads a push that named no activity, with its empty id (`2d9c1ca`)
- test: the consumer's push check reads the log from its time, quoted for the device (`e7c4dad`)
- fix: a start delivered again after its end begins nothing (`bed7608`)
- docs: what a push stores and what it only logs, and what the capability says (`dc5d534`)
- test: a pushed event's key and revision bounds, and a late start while another key is live (`9d55cf2`)
- test: the push's device test writes the Rust coverage after the push ran (`a82531e`)
- test: the consumer asks am kill again until the process is in the background (`4e3ffd1`)
- test: the consumer's push check runs before the recorder's, under its own key, and reads the log from epoch seconds (`02a9a36`)

## 0.9.1 - 2026-11-26

- docs: a phone's activity on a paired watch, as Galaxy Wearable's bridge treats it (`e797352`)

## 0.9.0 - 2026-11-26

- feat: an activity kept off a paired watch, the settings of promotion, and channels named by the application (`a7361bb`)
- test: the consumer application names its channels and asks for the settings of promotion (`f12e532`)
- docs: the settings, the channels' names, and what is not offered, with CallStyle's evidence (`ecaa9d4`)
- ci: a pull request reads the commit subjects alone, also while a release waits for its tag (`92cada1`)

## 0.8.3 - 2026-11-26

- docs: what the crate is, said where people search for it (`e4b0f6b`)

## 0.8.2 - 2026-11-20

- ci: the emulator job runs an application built as a host builds one, and taps the recorder (`804b27f`)
- perf: read passes the stored receipts on as they are, counted without parsing them (`be816f3`)
- ci: the consumer's run checks the recorder wherever the build has one (`c8ce021`)
- docs: main's suite at 0.8.1 on an Android 8 and an API 36 emulator (`5f51177`)

## 0.8.1 - 2026-11-20

- ci: a pull request finds a moved mutant exclusion and a refused commit subject (`b226de8`)
- perf: a target's tap reads the stored receipts once (`fd1e475`)
- test: a service whose activity another service took shows its own, and each keeps its own (`156c84a`)
- test: the consumer's recorder has a button that asks for the unlock, and the script taps buttons (`704aeee`)
- docs: what the published 0.8.0 did on a locked Android 8, and after an update of the app (`9320915`)
- docs: a language written from the right shows the card as the forced layout did (`a9c507f`)

## 0.8.0 - 2026-11-20

- test: an application built as a host builds one, from the published crate and AAR (`b820b16`)
- docs: an icon that only a presentation names is kept from resource shrinking (`ba02041`)
- feat: an action can deliver its tap to a service or a receiver of the application (`a97f5e8`)
- feat: a client built from a context, without ndk-context (`b0a33a3`)
- feat: a foreground service that attaches with a fallback is never without a notification (`79c1077`)
- test: the consumer application has a recorder that an action's target reaches (`d3b8535`)
- docs: a recorder's button that runs its own service, and the service's own Rust (`32e80bd`)
- test: the target tests pace their post, and the native test library is formatted (`c55365e`)
- test: the fallback test waits for the listener to hear the removal (`958bde8`)

## 0.7.1 - 2026-11-19

- fix: a watch's icon goes when an update turns the Ongoing Activity off, and with the end (`135ccd7`)
- fix: a progress style built by its constructor shows its progress (`bc3fc9b`)
- fix: the metric text below Android 17 rounds a decimal as Android 17 does (`2848906`)
- docs: what One UI and a watch show of the options (`e9e7e4e`)

## 0.7.0 - 2026-11-19

- feat: the AAR leaves alone what it does not know, and shows metrics before Android 17 (`e7c7d37`)
- feat: the crate reads what it knows of a later AAR's reply, and an event of an unknown kind (`959520c`)
- feat: every public enum may gain a variant, and what a caller builds has a constructor (`33b8095`)
- docs: which versions work together, and what each Android version shows (`d5fc373`)
- perf: a bridge call no longer copies its payload to measure it (`4507504`)
- test: the last commit ran on the Android 8 emulator (`603acb5`)

## 0.6.0 - 2026-11-19

- feat: a presentation can do without the watch's Ongoing Activity (`3c05ca4`)

## 0.5.1 - 2026-11-19

- docs: the README says how to use a watch, and names its library where an app installs (`675506e`)
- docs: the watch's caveat names the versions it is for (`c26dd0c`)
- docs: the watch's caveat says what older watches do (`cfaafd4`)

## 0.5.0 - 2026-11-18

- feat: a live activity on a watch carries an Ongoing Activity (`8181411`)
- test: the Ongoing Activity's last build ran on the watch (`91757df`)
- ci: the release waits for its CI run to be listed (`81ebc21`)

## 0.4.4 - 2026-11-18

- fix: an action that requires authentication is not taken from a locked device below Android 12 (`9069606`)

## 0.4.3 - 2026-11-18

- test: the Note10 ran the package that declares both exact-alarm permissions (`645baa5`)
- fix: large receipts make room in the store instead of failing every start (`8f1a2c8`)
- ci: the mutation tests may take 90 minutes (`a6a6884`)
- docs: an action asks for authentication from Android 12 (`859a27f`)

## 0.4.2 - 2026-11-16

- chore: Clippy denies unwrap and expect outside tests (`d4abdfa`)
- docs: Android 12 needs SCHEDULE_EXACT_ALARM beside USE_EXACT_ALARM (`bc096cd`)

## 0.4.1 - 2026-11-15

- fix: an inexact alarm stays beside the exact one of a scheduled start (`7009f68`)

## 0.4.0 - 2026-11-14

- feat: a start that begins at its time while the application does not run (`8ca4486`)

## 0.3.3 - 2026-11-14

- fix: a clock Android would ignore is refused (`20d63ab`)
- fix: a service attaches to an activity the lifecycle stored (`b535b51`)
- test: the probe service is known before its notification (`1ce3968`)

## 0.3.2 - 2026-11-13

- fix: a schema-2 progress is posted on Android 16 (`e483690`)

## 0.3.1 - 2026-11-13

- fix: a stopwatch or countdown metric is written in the names the adapter reads (`7632cb4`)

## 0.3.0 - 2026-11-13

- feat: each state of an activity answered once, and when to ask again (`43ffa2f`)
- refactor: take back the Android namespace io.github.eedaegon.liveupdate (`34d9d9a`)
- test: the excluded mutant of the default event drain is on its new line (`be250b0`)

## 0.2.1 - 2026-11-13

- ci: the release run waits for its version commit's CI and tags it (`091f3cc`)
- fix: a post the adapter refuses as invalid leaves no receipt (`14a7713`)

## 0.2.0 - 2026-11-12

- ci: publish validated tags to crates.io (`b1b504a`)
- refactor: name the Android namespace io.github.gon.liveupdate (`d94caf3`)
- feat: links, a delayed end, a foreground placement and more for schema 2 (`2d9b636`)

## 0.1.3 - 2026-11-10

- docs: use rich schema in the primary example (0.1.3)
- ci: automate conventional non-major releases
- fix: configure automatic tag identity

## 0.1.2 - 2026-11-10

- Added `LiveUpdateEvents.setListener` to the AAR: the action and dismiss receivers call the app's one listener once
  each event is stored, so the app drains `LiveUpdate::events()` at once instead of polling. A listener that throws is
  logged and the event stays queued.

## 0.1.1 - 2026-11-10

- Breaking pre-1.0 cleanup: removed the redundant `Backend` enum and `ActivityRecord.backend` field.
  This crate is an Android core; cross-platform adapters add their own backend discriminator at
  their public boundary.

## 0.1.0 - 2026-11-09

- Added schema v2 Android presentations for Standard, BigText, ProgressStyle, Timer and MetricStyle,
  with strict validation and lower-API fallbacks while retaining schema v1 JSON compatibility.
- Added safe resource/app-private icons, immutable notification actions, a bounded durable
  action/dismissal event queue, `LiveUpdate::events()`, detailed presentation capabilities and an
  explicit Samsung Now Bar mapping.
- Added Rust contract/integration tests and API 37 instrumentation coverage, including a connected
  Galaxy S23 run through Rust, JNI and the Android framework.

## 0.1.0-alpha.2

Fixes found while writing the specification and its tests:

- Ending an activity while 128 tombstones were kept evicted the record it had just ended, so a second
  `end` answered `NOT_FOUND`. The oldest tombstone now goes first.
- A cancelled notification that Android still listed (its cancel is asynchronous) made the 32nd live
  activity fail with `NATIVE_ERROR`. Observations are now bounded at 160, as the adapter bounds them.
- A driver that panicked left the client's lock poisoned, and every later call answered
  `NATIVE_ERROR`. The client now takes the lock over.
- `LiveUpdate::android()` panicked when `ndk-context` was not initialized yet, and that panic made
  every later call fail. It now returns `NATIVE_ERROR`, and works once the host has initialized
  `ndk-context`.

Tests, CI and docs:

- `docs/spec.md`: every requirement with an ID and the tests that prove it, checked by
  `tools/spec-coverage.sh`.
- Unit tests in the modules, more integration tests, Kotlin unit tests, and instrumentation tests for
  every adapter and JNI path, run with Kotlin and Rust coverage on an API 37 emulator by
  `tests/android/run.sh`.
- CI runs only what a change reaches, caches the toolchains, the SDK packages and the system image,
  and reuses a pull request's emulator pass on main. CI's emulator ran API 36 until now: `android
  emulator create` picks its own system image. It now runs the API 37 image it installs.
- A release workflow for `v*` tags: main's CI must have passed for the tag's commit; the AAR is
  attached to the GitHub release; crates.io Trusted Publishing runs only when asked for.
- The README installs the crate from crates.io and the AAR from the GitHub release, and its Rust code
  compiles as a doctest.
- The planning documents moved from `docs/implementation` to `docs/design`.
- The README's code is `examples/delivery.rs`, which CI compiles for Android. The README now says to add
  `kotlin-stdlib`: a file dependency on the AAR does not bring it, and an app without Kotlin fails with
  `NoClassDefFoundError` at the first call.
- Mutation tests: every mutant of the host code fails a test (`cargo mutants`, `.cargo/mutants.toml`).
  Pull requests test the mutants of the lines they change.
- `update` no longer checks for a record that is `unknown` without awaiting a post: the lifecycle
  never stores one.
- Publishing to crates.io waits for the AAR job and runs in the `crates-io` environment.

## 0.1.0-alpha.1

The first alpha on crates.io: the Rust lifecycle (`start`, `update`, `end`, `list`, `capabilities`)
with idempotent keys, ordered revisions, durable receipts and reconciliation with Android's active
notifications; the JSON bridge and its JNI transport; and the Android AAR with the progress and
countdown templates and promoted ongoing notifications on API 36 and newer.
