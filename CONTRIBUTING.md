# Contributing

Issues and pull requests are welcome: a bug, a device that shows an activity in its own way, a missing
platform behavior, a fix in the docs. For a change of the public API or of the JSON schema, open an issue
first, so the design is agreed before the code.

## Setting up

The reproducible shell pins Rust, JDK 21, Gradle, `cargo-ndk` and `cargo-deny`, and turns on the repository's git hooks:

```sh
nix develop          # or `direnv allow` once
./scripts/check-android-env.sh
```

Without Nix, install the toolchain that `rust-toolchain.toml` names, JDK 21, Gradle, `cargo-ndk`, `cargo-deny`, Android SDK 37
and NDK 30.0.16248370, then turn the hooks on once:

```sh
git config core.hooksPath .githooks
```

The hooks run `cargo fmt` on a commit's Rust code and refuse a push that CI's format check would refuse.

## Before a pull request

```sh
cargo test --locked --all-targets
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo ndk -t arm64-v8a -t x86_64 check --locked --features android --all-targets
gradle :android:testDebugUnitTest :android:lintDebug :android:assembleRelease --no-daemon
sh tools/spec-coverage.sh
cargo deny --locked check advisories sources   # with a change of a dependency
```

CI runs these on a pull request, and as the change needs: the MSRV, coverage, the mutants of the changed lines,
and the instrumentation tests on an Android emulator. A pull request from a fork runs with read-only permissions
and no secrets. A first contribution waits for a maintainer to approve its run. [docs/testing.md](docs/testing.md) describes every check
and how to run the emulator suite.

## How a change is made

1. **The spec first.** [docs/spec.md](docs/spec.md) lists each requirement under an id (`LU-MIRROR-3`), and the
   test that proves it. A change of behavior changes or adds its row. A feature has its design under
   `docs/design/<feature>/`.
2. **The test first, seen failing.** Write the test of the row, run it, and see it fail for the reason you expect.
3. **Then the code**, until the test passes. `tools/spec-coverage.sh` checks that every row names a test that
   exists, and that the test names its row: `// LU-MIRROR-3` above it.
4. **The README** says what an application sees. A claim about a device says which device, which version and
   when it was seen.

Behavior that only a device shows, such as One UI's or a watch's, is measured on that device. Say in the pull
request what you ran it on. A maintainer can run it on the devices that docs/testing.md names.

## Commits

Commit subjects follow [Conventional Commits](https://www.conventionalcommits.org/). The type decides the next
release:

| Type | Release |
| --- | --- |
| `feat` | Minor |
| `fix`, `perf`, `refactor`, `docs`, `revert` | Patch |
| `test`, `ci`, `chore`, `build`, `style` | None |

A breaking change is agreed in an issue first, and a maintainer marks it. Once a merge to `main` passes CI, a
commit of a releasing type releases the crate and the AAR together (docs/testing.md, "CI").

## License

Unless you say otherwise, a contribution you submit is dual-licensed under [MIT](LICENSE-MIT) and
[Apache-2.0](LICENSE-APACHE), as the project is, without any additional terms or conditions.

## Conduct and security

Everyone who takes part follows the [code of conduct](CODE_OF_CONDUCT.md). A vulnerability is reported privately,
as [SECURITY.md](SECURITY.md) says, not in an issue.
