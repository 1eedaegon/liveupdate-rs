//! What the README and the other docs must say, and what they may no longer say. The README's Rust
//! code is examples/delivery.rs and examples/service.rs, which compile for the host and for Android,
//! and also compile as doctests (`ReadmeDoctests` in src/lib.rs).

use std::path::Path;

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// The text with its line breaks read as single spaces, as a reader sees a wrapped paragraph.
fn prose(path: &str) -> String {
    read(path).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The Rust code blocks of a Markdown file: fenced as `rust` or without a language, as rustdoc reads them.
fn rust_blocks(markdown: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    // `None` outside a block; `Some(None)` inside a block of another language.
    let mut current: Option<Option<String>> = None;
    for line in markdown.lines() {
        let fence = line.trim_start();
        match current.take() {
            None if fence.starts_with("```") => {
                let language = fence.trim_start_matches('`');
                current =
                    Some((language.is_empty() || language.starts_with("rust")).then(String::new));
            }
            None => {}
            Some(block) if fence.starts_with("```") => blocks.extend(block),
            Some(Some(mut block)) => {
                block.push_str(line);
                block.push('\n');
                current = Some(Some(block));
            }
            Some(None) => current = Some(None),
        }
    }
    blocks
}

// LU-DOCS-1
#[test]
fn the_readme_shows_the_compiled_example_whole() {
    // examples/delivery.rs and examples/service.rs compile for Android (`cargo ndk check
    // --all-targets --features android`) and for the host (`cargo clippy --all-targets
    // --all-features`); examples/push.rs, a server's, on every target.
    let example = read("examples/delivery.rs");
    let service = read("examples/service.rs");
    let push = read("examples/push.rs");
    assert!(example.contains("LiveUpdate::android()"));
    assert!(service.contains("LiveUpdate::android_from_raw"));
    assert!(push.contains("Payload::update("));
    assert_eq!(
        rust_blocks(&read("README.md")),
        [example, service, push],
        "the README's Rust code is not examples/delivery.rs, examples/service.rs and examples/push.rs verbatim"
    );
}

// LU-DOCS-1
#[test]
fn the_primary_example_uses_the_rich_schema() {
    let example = read("examples/delivery.rs");
    // `StartRequest::new` gives a snapshot with a presentation schema version 2.
    for required in [
        "StartRequest::new(",
        "Snapshot::new(",
        ".with_presentation(",
        "PresentationStyle::Progress(",
        "ProgressSegment::new(",
        "NotificationAction::new(",
    ] {
        assert!(
            example.contains(required),
            "the primary example does not demonstrate {required}"
        );
    }
    for legacy in [
        "schema_version: 1",
        "with_schema_version(1)",
        "with_progress(",
    ] {
        assert!(
            !example.contains(legacy),
            "the primary example still uses the legacy schema"
        );
    }
}

// LU-DOCS-2, LU-COMPAT-8, LU-AAR-4
#[test]
fn the_readme_installs_this_version_and_its_aar() {
    let readme = prose("README.md");
    let version = env!("CARGO_PKG_VERSION");
    for phrase in [
        format!(r#"liveupdate = {{ version = "{version}", features = ["android"] }}"#),
        format!("liveupdate-android-{version}.aar"),
        "https://github.com/1eedaegon/liveupdate-rs/releases".into(),
        // What a watch app adds is in the install snippet, at the top.
        r#"implementation("androidx.wear:wear-ongoing:1.1.0") // a watch app only"#.into(),
    ] {
        assert!(
            readme.contains(&phrase),
            "README.md does not say {phrase:?}"
        );
    }
    assert!(prose("CHANGELOG.md").contains(&format!("## {version}")));
    // The AAR's classes need a Kotlin standard library of the API version they were compiled at, or a newer one.
    let gradle = read("android/build.gradle.kts");
    let api = gradle
        .lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("apiVersion = KotlinVersion.KOTLIN_")
        })
        .expect("android/build.gradle.kts names the Kotlin API version")
        .replace('_', ".");
    let stdlib = format!(r#"implementation("org.jetbrains.kotlin:kotlin-stdlib:{api}."#);
    assert!(
        readme.contains(&stdlib),
        "README.md does not say {stdlib:?}"
    );
    // The compileSdk that the AAR's metadata asks of a host, which the README names and the consumer
    // application builds with (tests/android/aar.sh checks the metadata itself).
    let asked = gradle
        .lines()
        .find_map(|line| line.trim().strip_prefix("minCompileSdk = "))
        .expect("android/build.gradle.kts names the AAR's minCompileSdk");
    let compile_sdk = format!("compileSdk = {asked}");
    assert!(
        readme.contains(&compile_sdk),
        "README.md does not say {compile_sdk:?}"
    );
    let consumer = read("tests/android/consumer/app/build.gradle.kts");
    let default = format!(r#"gradleProperty("consumer.compileSdk").orNull?.toInt() ?: {asked}"#);
    assert!(
        consumer.contains(&default),
        "the consumer application does not compile against {asked} by default"
    );
}

// LU-DOCS-2
#[test]
fn the_docs_state_what_an_app_must_know() {
    let readme = prose("README.md");
    for phrase in [
        "request the runtime notification permission on Android 13",
        "one retained client per process",
        "`EndPolicy::After` keeps the last content until its time",
        "cannot be more than 14 days old",
        "For Wear OS 3 to 6 (seen on 5): older watches ignore it, and Wear OS 7 shows Live Updates itself",
        "Galaxy Wearable did not bridge it to a Galaxy Watch4 on Wear OS 6",
        "Build your Rust library for `armeabi-v7a` too",
        "A start or an update stores them in at most 1,000,000 bytes",
        "A scheduled start is on the minute only with the exact-alarm permission",
        "Android 12 does not know `USE_EXACT_ALARM`",
        "`SCHEDULE_EXACT_ALARM` with `android:maxSdkVersion=\"32\"`",
        "Visibility is reported as `Unknown`",
        "A Galaxy S23 (`SM-S911N`) on Android 17 / One UI 9 has passed",
        "`LiveUpdate::events()`",
        "Before that, `LiveUpdate::android()` returns `NATIVE_ERROR`, as long as the build unwinds on panic",
        "docs/spec.md",
    ] {
        assert!(readme.contains(phrase), "README.md does not say {phrase:?}");
    }
    // Each feature, with the name a caller writes.
    for feature in [
        "`PresentationStyle::Standard`",
        "`PresentationStyle::BigText(",
        "`PresentationStyle::Progress(",
        "`PresentationStyle::Timer(",
        "`PresentationStyle::Metric(",
        "`.with_short_critical_text(",
        "`.with_large_icon(",
        "`NotificationAction::new(",
        "with_authentication_required(true)",
        "with_open_url(",
        "`.with_chronometer(",
        "`.with_alert(true)`",
        "`.with_public_version(",
        "`.with_small_icon(",
        "`.with_accent_color(",
        "`.with_sub_text(",
        "`.with_samsung_now_bar(",
        "`.with_placement(Placement::Foreground)`",
        "`end(id, EndPolicy::after(at))`",
        "LiveUpdateEvents.opened(this, intent)",
        "LiveUpdateForeground.attach(this, ",
        "`state_changes()`",
        "`next_check()`",
        "`.with_start_at(time)`",
        "io.github.eedaegon.liveupdate.LiveUpdateStartReceiver",
        "`NextCheck::Soon`",
        "`AndroidPresentation::new(style)`",
        "androidx.wear:wear-ongoing",
        "`capabilities()?.presentation.wear_ongoing_activity`",
        "`.with_wear_ongoing_activity(false)`",
        "`StartRequest::new(",
        "`Snapshot::new(",
        "`EventKind::Unknown`",
        "a `_` arm",
        "| Later | Up to 0.6.0 |",
        "| `MetricStyle` | API 37 |",
        "`.with_styled_by_progress(false)`",
        "without `samsung_now_bar`",
        "the first metric",
        "the icon on the watch face",
        "tools:keep",
        "tests/android/consumer.sh",
    ] {
        assert!(
            readme.contains(feature),
            "README.md does not show {feature:?}"
        );
    }
    let testing = prose("docs/testing.md");
    for phrase in ["tests/android/run.sh", "EXPECTED_SDK", "spec-coverage.sh"] {
        assert!(
            testing.contains(phrase),
            "docs/testing.md does not say {phrase:?}"
        );
    }
}

// LU-DOCS-2
#[test]
fn no_doc_says_what_is_no_longer_true() {
    for file in ["README.md", "docs/testing.md"] {
        let text = prose(file);
        for stale in [
            "docs/implementation",
            "while the first crate release is being prepared",
            "Galaxy S23 is currently a fallback compatibility target",
            "git = \"https://github.com/1eedaegon/liveupdate-rs\"",
            "connectedDebugAndroidTest",
            "That package was not run on the Note10",
            // The README says how to use a watch, and docs/testing.md what was run on one.
            "the instrumentation tests pass but for those",
        ] {
            assert!(!text.contains(stale), "{file} still says {stale:?}");
        }
    }
    assert!(
        !Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("docs/implementation")
            .exists()
    );
}

// LU-ERR-5
#[test]
fn clippy_denies_unwrap_and_expect_outside_tests() {
    let denied = "deny(clippy::unwrap_used, clippy::expect_used)";
    // The library: everywhere but in its tests.
    assert!(
        read("src/lib.rs").contains(&format!("#![cfg_attr(not(test), {denied})]")),
        "src/lib.rs does not deny them"
    );
    // An example is an application's code, and has no tests.
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut seen = 0;
    for entry in std::fs::read_dir(examples).unwrap() {
        let path = entry.unwrap().path();
        let example = std::fs::read_to_string(&path).unwrap();
        assert!(
            example.contains(&format!("#![{denied}]")),
            "{} does not deny them",
            path.display()
        );
        seen += 1;
    }
    assert!(seen > 0);
    // The attributes refuse nothing by themselves: CI runs Clippy over both, for the host and for Android.
    let ci = read(".github/workflows/ci.yml");
    for lint in [
        "cargo clippy --locked --all-targets --all-features -- -D warnings",
        "cargo ndk -t arm64-v8a -t x86_64 clippy --locked --features android --all-targets -- -D warnings",
    ] {
        assert!(ci.contains(lint), "CI does not run {lint:?}");
    }
}
