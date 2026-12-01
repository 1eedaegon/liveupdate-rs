#!/bin/sh
# Checks .github/workflows/ci.yml (or the workflow file given as the first argument) and tests/ci/cache.sh:
#   - which changed paths start which job: every source the emulator reaches starts it, docs start only the
#     spec job, and the workflows and CI scripts start everything;
#   - the emulator record's inputs: the files it hashes are the ones the suite reads, and the cache keys
#     are exact (no restore-keys) and name the API, the image and the AVD script;
#   - the `if:` of the steps that look for, run, record and upload the emulator suite's pass, so a skipped
#     or failed suite never leaves a record;
#   - each job's own `if:`, and that no suite's failure is swallowed (`|| true`, `continue-on-error`);
#   - publish.yml publishes to crates.io only with `publish` and CRATES_IO_PUBLISH, after the guard and
#     the AAR, from the `crates-io` environment;
#   - no workflow runs on pull_request_target, only the release workflows may write contents, and every
#     action is pinned to a commit SHA;
#   - auto-release.yml runs only after trusted main CI or by hand, keeps major manual, verifies the main
#     tip, and after GITHUB_TOKEN writes dispatches CI, waits for that run, tags and dispatches publish;
#   - audit.yml checks both lock files against RustSec (deny.toml) on every pull request, push to main and
#     day, reviews what a pull request adds, and writes nothing.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
workflow=${1:-$root/.github/workflows/ci.yml}
work=$(mktemp -d "${TMPDIR:-/tmp}/liveupdate-ci.XXXXXX")
trap 'rm -rf "$work"' EXIT HUP INT TERM

# The record: none without the suite's summary, and one with the inputs and the summary otherwise.
(
  cd "$root"
  export RUNNER_TEMP="$work" GITHUB_OUTPUT="$work/output" TOOLCHAIN=1.96.0 NDK=30.0.16248370 CARGO_NDK=4.1.2 \
    ANDROID_API=37.0 JAVA=21 GRADLE=9.9.3
  sh tests/ci/cache.sh keys 2>/dev/null
  sh tests/ci/cache.sh record "$work/missing.txt" >/dev/null
  printf 'tests 31\n' >"$work/summary.txt"
  sh tests/ci/cache.sh record "$work/summary.txt" >/dev/null
  sh tests/ci/cache.sh files >"$work/files"
)
exec python3 -I - "$root" "$workflow" "$work" <<'PYTHON'
import pathlib, re, sys, tomllib

root, workflow, work = map(pathlib.Path, sys.argv[1:])
text = workflow.read_text()
failures = []

def fail(message):
    failures.append(message)

# The change filters.
patterns = dict(re.findall(r"^ *area (\w+) '([^']*)'$", text, re.M))
everything = re.search(r"if grep -qE '([^']*)' <<< \"\$files\"; then all ", text).group(1)

def starts(area, *paths):
    for path in paths:
        if not (re.search(patterns[area], path) or re.search(everything, path)):
            fail(f"{area} does not run for {path}")

def skips(area, *paths):
    for path in paths:
        if re.search(patterns[area], path) or re.search(everything, path):
            fail(f"{area} runs for {path}")

sources = ["src/android.rs", "src/client.rs", "src/client/tests.rs", "src/bridge.rs", "src/lib.rs",
           "Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]
starts("android", *sources, "android/src/main/java/io/github/eedaegon/liveupdate/AndroidAdapter.kt",
       "android/src/main/AndroidManifest.xml", "android/consumer-rules.pro", "android/build.gradle.kts",
       "android/native-test/src/lib.rs", "android/native-test/Cargo.lock",
       "android/src/androidTest/java/io/github/eedaegon/liveupdate/Device.kt",
       "android/src/test/java/io/github/eedaegon/liveupdate/LiveUpdateProtocolTest.kt",
       "build.gradle.kts", "settings.gradle.kts", "gradle.properties", "tests/android/run.sh",
       "tests/android/avd.sh", "tests/android/aar.sh", "tests/ci/cache.sh", ".github/workflows/ci.yml")
starts("rust", *sources, "tests/lifecycle.rs", "tests/common/mod.rs", "tests/docs.rs", "tests/android_env.sh",
       "scripts/check-android-env.sh", ".github/workflows/ci.yml", "android/native-test/src/lib.rs",
       "android/native-test/Cargo.toml", "examples/delivery.rs", ".cargo/mutants.toml")
# The consumer application's library, which the Rust job formats as the git hooks do.
starts("rust", "tests/android/consumer/rust/src/lib.rs", "tests/android/consumer/rust/Cargo.toml")
if "cargo fmt --manifest-path tests/android/consumer/rust/Cargo.toml -- --check" not in text:
    fail("the Rust job does not check the consumer application's format")
starts("android", "examples/delivery.rs")
starts("spec", "examples/delivery.rs")
starts("spec", "src/client.rs", "docs/spec.md", "docs/testing.md", "tools/spec-coverage.sh", "README.md",
       "CHANGELOG.md", "tests/ci/run.sh", "tests/release/run.sh", "tools/release.sh", "tests/lifecycle.rs",
       "android/src/androidTest/java/io/github/eedaegon/liveupdate/NativeRustInstrumentationTest.kt")
for area in ("rust", "android"):
    skips(area, "README.md", "CHANGELOG.md", "docs/spec.md", "docs/design/architecture.md", "tools/spec-coverage.sh",
          "LICENSE-MIT", ".github/FUNDING.yml", "CONTRIBUTING.md", "SECURITY.md", ".github/dependabot.yml",
          ".github/ISSUE_TEMPLATE/bug_report.yml", ".githooks/pre-commit")
skips("rust", "android/src/main/AndroidManifest.xml", "tests/android/run.sh")
skips("android", "tests/lifecycle.rs", "tests/docs.rs", "scripts/check-android-env.sh")

# The record's inputs: the files the emulator suite reads.
hashed = set((work / "files").read_text().split())
for path in ["src/android.rs", "src/client.rs", "Cargo.lock", "rust-toolchain.toml", "build.gradle.kts",
             "android/build.gradle.kts", "android/src/main/AndroidManifest.xml",
             "android/native-test/src/lib.rs", "android/native-test/Cargo.lock",
             "android/src/androidTest/java/io/github/eedaegon/liveupdate/NativeRustInstrumentationTest.kt",
             "tests/android/run.sh", "tests/android/avd.sh"]:
    if path not in hashed:
        fail(f"the emulator record does not hash {path}")
for path in hashed:
    if path.startswith(("docs/", "README", "CHANGELOG", "tools/", ".github/")):
        fail(f"the emulator record hashes {path}, which the suite does not read")
outputs = dict(line.split("=", 1) for line in (work / "output").read_text().splitlines())
if not re.fullmatch(r"android-sdk-v\d+-.*-platforms-android-37\.0-emulator", outputs.get("sdk", "")):
    fail(f"the SDK cache key is {outputs.get('sdk')}")
if not re.fullmatch(r"android-avd-v\d+-.*-android-37\.0-google_apis-(x86_64|arm64-v8a)-[0-9a-f]{40}", outputs.get("avd", "")):
    fail(f"the AVD cache key is {outputs.get('avd')}")
if not re.fullmatch(r"passed-emulator-[0-9a-f]{40}", outputs.get("emulator", "")):
    fail(f"the record name is {outputs.get('emulator')}")
if outputs.get("recorded") != "true" or "recorded=false" not in (work / "output").read_text():
    fail("cache.sh record must refuse a missing summary and accept a present one")
record = (work / "passed-emulator" / "passed.txt").read_text()
for line in ["suite emulator", "rust 1.96.0", "ndk 30.0.16248370", "java 21 temurin", "gradle 9.9.3",
             "android 37.0 google_apis", "tests 31"]:
    if line not in record:
        fail(f"the record lacks {line!r}")
if "restore-keys" in text:
    fail("a cache restores by prefix: every key must be exact")

# The steps of the emulator job.
job = text[text.index("\n  emulator:\n"):]
steps = {}
for block in re.split(r"\n      - ", job)[1:]:
    fields = {}
    # The first field sits on the step's own line, the others are indented under it.
    for line in ["        " + block.splitlines()[0], *block.splitlines()[1:]]:
        match = re.match(r"^        (name|id|if|uses|run): (.*)$", line)
        if match and match.group(1) not in fields:
            fields[match.group(1)] = match.group(2)
    steps[fields.get("id") or fields.get("name") or fields.get("uses", "")] = fields

def condition(step, expected):
    found = steps.get(step, {}).get("if")
    if found != expected:
        fail(f"the emulator step {step!r} runs if {found!r}, not {expected!r}")

condition("passed", "${{ !inputs.fresh && !inputs.retest }}")
condition("Emulator suite", "steps.passed.outputs.found != 'true'")
condition("record", "steps.passed.outputs.found != 'true'")
if "$RUNNER_TEMP/device-suite/passed.txt" not in steps.get("record", {}).get("run", ""):
    fail("the record step does not take the suite's summary")
uploads = [s for s in steps.values() if s.get("if") == "steps.record.outputs.recorded == 'true'"]
if len(uploads) != 1 or "upload-artifact" not in uploads[0].get("uses", ""):
    fail("exactly one upload must send the record, and only when it was written")
if "name: ${{ steps.keys.outputs.emulator }}" not in job or "if-no-files-found: error" not in job:
    fail("the record's artifact must be named by its key and fail without its file")
if re.search(r"continue-on-error", job):
    fail("an emulator step continues on error, so a failed suite could leave a record")
order = list(steps)
if order.index("passed") > order.index("Emulator suite") or order.index("Emulator suite") > order.index("record"):
    fail("the emulator job must look for a pass, run the suite, then record it")

# Each job's own condition, and no swallowed failures.
jobs = dict(re.findall(r"^  ([a-z-]+):\n(?:    (?!if:).*\n)*?    if: (.*)$", text, re.M))
expected_jobs = {
    "spec": "needs.changes.outputs.spec == 'true'",
    "rust": "needs.changes.outputs.rust == 'true'",
    "msrv": "needs.changes.outputs.rust == 'true'",
    "mutants": "needs.changes.outputs.rust == 'true' && github.event_name != 'push'",
    "android": "needs.changes.outputs.android == 'true'",
    "emulator": "needs.changes.outputs.android == 'true'",
}
for name, condition_ in expected_jobs.items():
    if jobs.get(name) != condition_:
        fail(f"the {name} job runs if {jobs.get(name)!r}, not {condition_!r}")
if "changes" in jobs:
    fail("the changes job must always run")
# An application built as a host builds one, run on the same emulator after the suite and before it stops.
consumer = steps.get("Consumer application", {})
consumer_block = next((b for b in re.split(r"\n      - ", job) if b.startswith("name: Consumer application")), "")
if consumer.get("if") != "steps.passed.outputs.found != 'true'" or "sh tests/android/consumer.sh run" not in consumer_block:
    fail("the emulator job must run tests/android/consumer.sh when it runs the suite")
elif not order.index("Emulator suite") < order.index("Consumer application") < order.index("Stop the emulator"):
    fail("the consumer application must run after the suite and before the emulator stops")

# A pull request's commit subjects are read as the release reads them, before a merge can stick a release.
changes_job = text[text.index("\n  changes:\n"):text.index("\n  spec:\n")]
if "bash tools/release.sh subjects" not in changes_job or "github.event_name == 'pull_request'" not in changes_job:
    fail("the changes job must run tools/release.sh subjects on a pull request")

# The mutants left out by their line are where the exclusions say, before any mutant runs.
mutants_job = text[text.index("\n  mutants:\n"):]
mutants_job = mutants_job[:mutants_job.index("\n  ", 1) if re.search(r"\n  [a-z-]+:\n", mutants_job[1:]) is None else re.search(r"\n  [a-z-]+:\n", mutants_job[1:]).start() + 1]
check = mutants_job.find("sh tools/mutant-exclusions.sh")
if check < 0 or check > mutants_job.find("cargo mutants --in-diff") or check > mutants_job.find("cargo mutants --output"):
    fail("the mutants job must run tools/mutant-exclusions.sh before any mutant")

for swallow in ("|| true", "|| :", "continue-on-error", "set +e"):
    if swallow in text:
        fail(f"ci.yml contains {swallow!r}, which can hide a failed suite")

# The release: crates.io only by hand, with `publish` checked and the repository variable set, after
# the AAR, from its environment, and the OIDC token only for that job.
release = (root / ".github/workflows/publish.yml").read_text()
publish = release[release.index("\n  crates-io:\n"):]
if "    needs: [validate, aar]\n" not in publish or "    environment: crates-io\n" not in publish:
    fail("publish.yml's crates-io job must need validate and aar and run in the crates-io environment")
aar_job = release[release.index("\n  aar:\n"):release.index("\n  crates-io:\n")]
if release.count("contents: write") != 1 or "contents: write" not in aar_job:
    fail("only publish.yml's aar job may write contents")
for required in ('gh release download "$TAG"', 'cmp "$aar"', 'cmp "$aar.sha256"'):
    if required not in aar_job:
        fail(f"publish.yml cannot safely reuse an existing release asset: missing {required!r}")
if "--clobber" in aar_job:
    fail("publish.yml may not overwrite an existing release asset")
if "    if: github.event_name == 'workflow_dispatch' && inputs.publish && vars.CRATES_IO_PUBLISH == 'true'\n" not in publish:
    fail("publish.yml publishes to crates.io without a manual run, `publish` and CRATES_IO_PUBLISH")
if release.count("id-token: write") != 1 or "id-token: write" not in publish:
    fail("publish.yml grants the OIDC token to a job other than crates-io")
if "rust-lang/crates-io-auth-action@" not in publish or "cargo publish --locked" not in publish:
    fail("publish.yml does not publish through Trusted Publishing")
if "no successful CI run on main for" not in release or "git merge-base --is-ancestor" not in release:
    fail("publish.yml does not require main's CI for the tag's commit")
# The coordinator starts publish.yml the moment the version commit's CI run ended, and GitHub lists a run as
# successful some time after: 0.4.4 asked once, 32 seconds after, and was told of none.
if not re.search(r"for attempt in [^\n]+; do\n\s+runs=\$\(gh api [^\n]*status=success", release):
    fail("publish.yml asks once for the CI run of the tag's commit, and does not wait for it to be listed")
if 'tools/release.sh notes "$VERSION" > "$RUNNER_TEMP/release-notes.md"' not in release:
    fail("publish.yml does not build release notes from the recorded commit subjects")
if '--notes-file "$RUNNER_TEMP/release-notes.md"' not in release:
    fail("publish.yml does not give the generated notes to the GitHub release")

# Automatic non-major releases: the write token is reachable only from main's completed CI or a manual
# dispatch. GITHUB_TOKEN writes do not recurse, and the CI run it dispatches does not bring the workflow
# back either: the run that prepares a version commit waits for that CI run and tags in the same run.
automatic = (root / ".github/workflows/auto-release.yml").read_text()
for required in (
    "workflow_run:", "workflows: [CI]", "types: [completed]", "branches: [main]",
    "workflow_dispatch:", "major:", "contents: write", "actions: write",
    "name: Configure the release actor",
    "github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/main'",
    "github.event.workflow_run.conclusion == 'success'", "github.event.workflow_run.event == 'push'",
    "github.event.workflow_run.event == 'workflow_dispatch'", "git rev-parse origin/main",
    "tools/release.sh plan", "tools/release.sh prepare", "git push origin HEAD:main",
    "gh workflow run ci.yml --ref main", "git tag -a", "git push origin \"$TAG\"",
    "id: prepare", "head_sha=$release_sha&event=workflow_dispatch",
    'gh run watch "$run_id" --repo "$GITHUB_REPOSITORY" --exit-status',
    "if: steps.plan.outputs.action == 'tag' || steps.prepare.outcome == 'success'",
    'gh workflow run publish.yml --ref main -f tag="$TAG" -f publish=true',
    'gh release view "$TAG" --repo "$GITHUB_REPOSITORY"',
    "cancel-in-progress: false",
):
    if required not in automatic:
        fail(f"auto-release.yml lacks {required!r}")
if "pull_request" in automatic:
    fail("auto-release.yml is reachable from a pull request")
automatic_publish = 'gh workflow run publish.yml --ref main -f tag="$TAG" -f publish=true'
recovery_without_publish = 'gh workflow run publish.yml --ref main -f tag="$TAG" -f publish=false'
if automatic.count(automatic_publish) != 1:
    fail("auto-release.yml must publish exactly once after creating a validated tag")
if automatic.index('gh run watch "$run_id"') > automatic.index("git tag -a"):
    fail("auto-release.yml must wait for the version commit's CI before it tags")
if automatic.count(recovery_without_publish) != 1:
    fail("auto-release.yml recovery must recreate release assets without republishing the crate")
if automatic.count("contents: write") != 1 or automatic.count("actions: write") != 1:
    fail("auto-release.yml's write permissions are not singular and explicit")
if "bash tests/release/run.sh" not in text:
    fail("ci.yml does not run the isolated release automation tests")

# Triggers, permissions and pinned actions.
if "contents: write" in text:
    fail("ci.yml grants contents: write")
if "pull_request_target" in text:
    fail("ci.yml runs on pull_request_target")
for path in (root / ".github/workflows").glob("*.yml"):
    if "pull_request_target" in path.read_text():
        fail(f"{path.name} runs on pull_request_target")
    for action in re.findall(r"uses: ([^\s#]+)", path.read_text()):
        if not re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", action):
            fail(f"{path.name} uses {action}, which is not pinned to a commit")

# The dependency audit: on every pull request, every push to main, every day and by hand; read-only; both
# lock files; and on a pull request the review of what it adds.
audit_path = root / ".github/workflows/audit.yml"
audit = audit_path.read_text() if audit_path.exists() else ""
for required in ("  pull_request:\n", "  push:\n    branches: [main]\n", "  schedule:\n    - cron: ",
                 "  workflow_dispatch:\n", "permissions:\n  contents: read\n"):
    if required not in audit:
        fail(f"audit.yml does not have {required!r}")
# Steps, not comments, run from the repository's root: cargo-deny reads deny.toml from the directory it runs
# in, for the instrumentation library's manifest too (0.19 and 0.22 take --config in different places).
for manifest in ("", " --manifest-path android/native-test/Cargo.toml"):
    command = f"      - run: cargo deny{manifest} --locked check advisories sources\n"
    if command not in audit:
        fail(f"audit.yml does not run {command.strip()!r}")
review = audit[audit.index("\n  review:\n"):] if "\n  review:\n" in audit else ""
for required in ("    if: github.event_name == 'pull_request'\n",
                 "      - uses: actions/dependency-review-action@", "          fail-on-severity: low\n"):
    if required not in review:
        fail(f"audit.yml's review job does not have {required!r}")
if re.search(r":\s*write\b", audit):
    fail("audit.yml may write")
deny_path = root / "deny.toml"
deny = tomllib.loads(deny_path.read_text()) if deny_path.exists() else {}
advisories, sources = deny.get("advisories", {}), deny.get("sources", {})
if [advisories.get(key) for key in ("yanked", "unmaintained", "unsound")] != ["deny", "all", "all"]:
    fail(f"deny.toml's advisories are {advisories}")
if [sources.get(key) for key in ("unknown-registry", "unknown-git")] != ["deny", "deny"]:
    fail(f"deny.toml's sources are {sources}")

if failures:
    print("\n".join("FAIL " + failure for failure in failures))
    sys.exit(f"{len(failures)} CI check(s) failed")
print("ci: the filters start the jobs they must, the record hashes what the suite reads, and only a full pass is recorded")
PYTHON
