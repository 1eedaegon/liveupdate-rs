# Android toolchain PRD

## Problem

The AAR and the test application build with the Android Gradle plugin 8.11.0, Kotlin 2.2.10,
Gradle 8.14.4 and NDK 27.3.13750724. Each has a newer stable release (2026-12-01): the plugin 9.5.3,
which needs Gradle 9.6.0 or later, Kotlin 2.4.21, Gradle 9.9.3, NDK 30.0.16248370 (31 is in the beta
channel). Dependabot's pull request #48 raised the plugin and Kotlin alone and failed, since the
plugin refused Gradle 8.14.4. The libraries are at their latest already: `androidx.wear:wear-ongoing`
1.1.0, `androidx.test.ext:junit` 1.3.0, `androidx.test:runner` 1.7.0, `org.json:json` 20260814,
`junit:junit` 4.13.2.

## Goal

Build with the latest stable of each, without asking more of a host than 1.0.0 does.

## What a host must not notice

A Kotlin compiler reads the metadata of a class compiled by its own version or the next one. The AAR's
classes compiled by Kotlin 2.4 carry metadata 2.4.0, which a host on Kotlin 2.2 cannot read: its build
fails on the AAR's public classes, `LiveUpdatePush` among them, which a host's messaging service calls.
And the README tells a host to add the standard library the AAR was compiled against. Raising either
would ask more of a host in a minor or patch release than 1.0.0 did, which the semver promise of 1.0
does not allow.

So the AAR is compiled with Kotlin 2.4.21 at language and API version 2.2: its metadata is 2.2.0, as
now, and it calls no part of the standard library newer than 2.2. The README's
`kotlin-stdlib:2.2.10` stays.

## Required capabilities

- The root build and the test application's build name the plugin 9.5.3. The plugin compiles Kotlin
  itself from 9.0 on, so the modules no longer apply `org.jetbrains.kotlin.android`; the root names
  that plugin's version 2.4.21, `apply false`, to choose the Kotlin compiler.
- The library's Kotlin compiles at language and API version 2.2.
- CI, `publish.yml`, the CI script's checks, the environment check, the Nix shell and CONTRIBUTING
  name Gradle 9.9.3 and NDK 30.0.16248370.
- The Kotlin coverage report reads the classes where the plugin's own Kotlin compilation puts them.

## Verification

- A JVM test reads the `kotlin.Metadata` of the AAR's public class and finds version 2.2.
- The docs test checks that the README's standard library is of the AAR's API version.
- The unit tests, lint, the coverage report, the AAR build; the instrumentation tests on the
  emulator in CI; the test application built from this checkout and run on the S23.

The test application builds as a host on the plugin 9.5 does, and that plugin adds the standard
library of its own Kotlin, 2.4.21, above the README's 2.2.10. It runs the AAR on 2.4.21, then; that the
AAR asks for no more than 2.2 is the metadata test's and the API version's to show.

## Out of scope

`targetSdk` 37 for the test package and the test application: a change of the platform's rules,
not of the toolchain. NDK 31 until it leaves the beta channel.
