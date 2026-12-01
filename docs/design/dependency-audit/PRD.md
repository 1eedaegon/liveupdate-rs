# Dependency audit PRD

## Problem

Dependabot raises the versions of the crates, the Gradle dependencies and the actions every week. Nothing
looks at whether a version in use has an advisory: the repository's Dependabot alerts are off, and CI
never reads an advisory database. An advisory is published without a change here, so a check that runs
only on a change misses it.

What a host takes from this repository is the crate and its dependencies, compiled into the host's own
library, and the AAR, which brings no dependency (`wear-ongoing` is compile-only and the host adds the
Kotlin standard library). The crates are where an advisory reaches a host.

## Goal

A known advisory of a dependency in use, or of one that a pull request adds, fails a check, and one that
is published later fails within a day.

## Required capabilities

- `deny.toml` and `cargo deny check advisories sources` over both lock files, the crate's and the
  instrumentation library's (`android/native-test`): every RustSec advisory fails, a vulnerability, an
  unmaintained or unsound crate, and a yanked version; a crate from anywhere but crates.io fails.
- `.github/workflows/audit.yml` runs it on every pull request, on every push to main, every day on main,
  and by hand. It reads the repository and writes nothing.
- On a pull request it also runs GitHub's dependency review, which fails on a dependency that the pull
  request adds or raises with a known advisory of any severity, in any ecosystem that GitHub's dependency
  graph reads.
- Dependabot alerts and Dependabot security updates are on: a pull request for an advisory comes as soon
  as the advisory does, not with the weekly update.
- The Nix shell brings `cargo-deny`, and CONTRIBUTING names the check.
- `tests/ci/run.sh` checks the workflow: its triggers, its read-only permission, both lock files, and the
  dependency review on pull requests.

## Out of scope

The licenses and duplicate versions that `cargo deny` can check too. The Gradle dependencies have no lock
file for a scanner to read, and the AAR ships none of them; Dependabot's weekly update keeps them current.
