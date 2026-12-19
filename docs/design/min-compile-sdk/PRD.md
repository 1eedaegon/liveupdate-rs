# Host compileSdk PRD

## Problem

From 1.0.1 the AAR's `META-INF/com/android/build/gradle/aar-metadata.properties` says `minCompileSdk=37`.
The Android Gradle plugin 9, which builds the AAR from 1.0.1, writes the library's own `compileSdk` there
unless the library names a value. No decision was made, and the README asks a host for no compileSdk.

A host that compiles against API 36 stopped building on 1.0.1 and later, at `checkDebugAarMetadata`:
"Dependency 'liveupdate-android-1.1.2.aar' requires libraries and applications that depend on it to compile
against version 37 or later of the Android APIs." Reported on 2026-12-20 by the liveactivity session for
rumia, a Dioxus CLI 0.7.10 project (compileSdk 36, AGP 8.7.0), which built with 0.12.3.

The consumer test builds with compileSdk 37, so CI never saw it.

## Goal

A host that compiles against API 36 builds with the AAR, debug and release with R8, and runs it.

## Required capabilities

- The AAR's metadata asks for compileSdk 36.
- The AAR's consumer rules let R8 in a host on API 36 leave the API 37 classes that the AAR names behind
  `SDK_INT` checks (`Notification.MetricStyle`, `Notification.Metric` and its kinds) as they are.
- The README says that a host compiles against API 36 or later.
- The consumer test builds with compileSdk 36.

## Non-goals

- A compileSdk below 36. The AAR names API 36 classes (`Notification.ProgressStyle`); 36 is what the
  consumer test proves.
