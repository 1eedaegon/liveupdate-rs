# Security policy

## Supported versions

The latest released version of the crate `liveupdate` and of its AAR receives security fixes. A fix is released
as a new version of both.

## Dependencies

The crate's dependencies are checked against the RustSec advisory database ([deny.toml](deny.toml)) on every
pull request, on every push to main and every day, and a pull request's new dependencies against GitHub's
advisories ([audit.yml](.github/workflows/audit.yml)). Dependabot opens a pull request for an advisory of a
dependency in use. The AAR brings no dependency of its own.

## Reporting a vulnerability

Report it privately through GitHub:
[Security → Report a vulnerability](https://github.com/1eedaegon/liveupdate-rs/security/advisories/new).
Do not open a public issue for it.

Say what an attacker can do, on which version, and how to reproduce it. A receiver, an intent or a payload that
another application can reach is in scope, as is a way to read or change another activity's record.

You will get an answer within a week. Once a fix is released, the advisory is published with credit to you,
unless you ask otherwise.
