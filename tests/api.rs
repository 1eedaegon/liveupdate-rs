//! What keeps code written against this version compiling against the next: enums that may gain a
//! variant, structs that may gain a member, and constructors and setters for what a caller builds.
//!
//! `unreachable_patterns` is denied for the whole file: a `_` arm after every variant of an enum
//! then compiles only when the enum may gain a variant.
#![deny(unreachable_patterns)]

use liveupdate::{
    ActionTarget, ActivityEvent, ActivityRecord, ActivityState, AndroidPresentation, BigTextStyle,
    Capabilities, DriverRecord, EndPolicy, Error, ErrorCode, EventBatch, EventKind, Fallback,
    IconSource, Metric, MetricStyle, MetricValue, NextCheck, NotificationAction, Observation,
    Placement, PresentationCapabilities, PresentationStyle, ProgressPoint, ProgressSegment,
    ProgressStyle, PromotionState, PublicVersion, SamsungNowBar, SemanticStyle, Snapshot,
    StartOutcome, StartReport, StartRequest, TargetKind, Template, Timer, TimerStyle, Visibility,
    push::Payload,
};
use serde_json::json;

// LU-COMPAT-4
#[test]
fn every_public_enum_may_gain_a_variant() {
    fn error_code(value: ErrorCode) -> u8 {
        match value {
            ErrorCode::InvalidInput
            | ErrorCode::Conflict
            | ErrorCode::NotFound
            | ErrorCode::StaleRevision
            | ErrorCode::PermissionDenied
            | ErrorCode::UnsupportedFeature
            | ErrorCode::SystemLimit
            | ErrorCode::NativeError => 1,
            _ => 0,
        }
    }
    fn event_kind(value: &EventKind) -> u8 {
        match value {
            EventKind::Action { .. }
            | EventKind::Dismissed
            | EventKind::Opened { .. }
            | EventKind::Handled { .. }
            | EventKind::Pushed { .. }
            | EventKind::Unknown => 1,
            _ => 0,
        }
    }
    fn activity_state(value: ActivityState) -> u8 {
        match value {
            ActivityState::Unknown
            | ActivityState::Scheduled
            | ActivityState::Active
            | ActivityState::Stale
            | ActivityState::Ended
            | ActivityState::Dismissed => 1,
            _ => 0,
        }
    }
    fn start_outcome(value: StartOutcome) -> u8 {
        match value {
            StartOutcome::Posted | StartOutcome::Gone => 1,
            _ => 0,
        }
    }
    fn fallback(value: Fallback) -> u8 {
        match value {
            Fallback::None | Fallback::Notification => 1,
            _ => 0,
        }
    }
    fn visibility(value: Visibility) -> u8 {
        match value {
            Visibility::Unknown | Visibility::Public | Visibility::Private | Visibility::Secret => {
                1
            }
            _ => 0,
        }
    }
    fn promotion_state(value: PromotionState) -> u8 {
        match value {
            PromotionState::Promoted
            | PromotionState::NotPromoted
            | PromotionState::NotApplicable
            | PromotionState::Unknown => 1,
            _ => 0,
        }
    }
    fn semantic_style(value: SemanticStyle) -> u8 {
        match value {
            SemanticStyle::Unspecified
            | SemanticStyle::Info
            | SemanticStyle::Safe
            | SemanticStyle::Caution
            | SemanticStyle::Danger => 1,
            _ => 0,
        }
    }
    fn icon_source(value: &IconSource) -> u8 {
        match value {
            IconSource::Resource(_) | IconSource::AppFile(_) => 1,
            _ => 0,
        }
    }
    fn metric_value(value: &MetricValue) -> u8 {
        match value {
            MetricValue::Integer { .. }
            | MetricValue::Decimal { .. }
            | MetricValue::Text(_)
            | MetricValue::Stopwatch { .. }
            | MetricValue::Countdown { .. } => 1,
            _ => 0,
        }
    }
    fn presentation_style(value: &PresentationStyle) -> u8 {
        match value {
            PresentationStyle::Standard
            | PresentationStyle::BigText(_)
            | PresentationStyle::Progress(_)
            | PresentationStyle::Timer(_)
            | PresentationStyle::Metric(_) => 1,
            _ => 0,
        }
    }
    fn template(value: Template) -> u8 {
        match value {
            Template::Standard
            | Template::BigText
            | Template::Progress
            | Template::Timer
            | Template::Metric => 1,
            _ => 0,
        }
    }
    fn placement(value: Placement) -> u8 {
        match value {
            Placement::Tagged | Placement::Foreground => 1,
            _ => 0,
        }
    }
    fn end_policy(value: EndPolicy) -> u8 {
        match value {
            EndPolicy::Immediate | EndPolicy::Default | EndPolicy::After { .. } => 1,
            _ => 0,
        }
    }
    fn target_kind(value: TargetKind) -> u8 {
        match value {
            TargetKind::Service | TargetKind::ForegroundService | TargetKind::Broadcast => 1,
            _ => 0,
        }
    }
    fn next_check(value: NextCheck) -> u8 {
        match value {
            NextCheck::Now | NextCheck::Soon | NextCheck::At(_) | NextCheck::Never => 1,
            _ => 0,
        }
    }
    fn payload(value: &Payload) -> u8 {
        match value {
            Payload::Start(_) | Payload::Update { .. } | Payload::End { .. } => 1,
            _ => 0,
        }
    }

    assert_eq!(error_code(ErrorCode::Conflict), 1);
    assert_eq!(event_kind(&EventKind::Unknown), 1);
    assert_eq!(activity_state(ActivityState::Active), 1);
    assert_eq!(start_outcome(StartOutcome::Gone), 1);
    assert_eq!(fallback(Fallback::None), 1);
    assert_eq!(visibility(Visibility::Secret), 1);
    assert_eq!(promotion_state(PromotionState::Unknown), 1);
    assert_eq!(semantic_style(SemanticStyle::Danger), 1);
    assert_eq!(icon_source(&IconSource::Resource("icon".into())), 1);
    assert_eq!(metric_value(&MetricValue::Text("text".into())), 1);
    assert_eq!(presentation_style(&PresentationStyle::Standard), 1);
    assert_eq!(template(Template::Metric), 1);
    assert_eq!(placement(Placement::Foreground), 1);
    assert_eq!(end_policy(EndPolicy::after(1)), 1);
    assert_eq!(next_check(NextCheck::At(1)), 1);
    assert_eq!(target_kind(TargetKind::ForegroundService), 1);
    assert_eq!(payload(&Payload::end("ride", EndPolicy::Immediate)), 1);
}

// LU-COMPAT-4
#[test]
fn no_public_enum_of_the_crate_is_closed() {
    let sources = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut enums = 0;
    let mut named = 0;
    let mut newtype = 0;
    for entry in std::fs::read_dir(sources).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = source.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            if !line.starts_with("pub enum ") {
                continue;
            }
            enums += 1;
            // The attributes and the documentation stand directly above the enum.
            let open = lines[..index]
                .iter()
                .rev()
                .take_while(|above| {
                    above.starts_with('#')
                        || above.starts_with("///")
                        || above.starts_with(')')
                        || above.starts_with("    ")
                })
                .any(|above| above.trim() == "#[non_exhaustive]");
            assert!(open, "{}: {line} is not #[non_exhaustive]", path.display());

            // Each variant with named fields, up to the enum's closing brace, has the attribute
            // too, and a variant with a single unnamed field has not.
            let body: Vec<&str> = lines[index + 1..]
                .iter()
                .copied()
                .take_while(|variant| !variant.starts_with('}'))
                .collect();
            for (at, variant) in body.iter().enumerate() {
                let Some(name) = variant.strip_prefix("    ").and_then(|rest| {
                    let name = rest.split(['(', ' ']).next()?;
                    (name.starts_with(char::is_uppercase)
                        && (rest.ends_with('{') || rest.contains('(')))
                    .then_some(name)
                }) else {
                    continue;
                };
                let open = body[..at]
                    .iter()
                    .rev()
                    .take_while(|above| above.starts_with("    #") || above.starts_with("    ///"))
                    .any(|above| above.trim() == "#[non_exhaustive]");
                if variant.ends_with('{') {
                    named += 1;
                    assert!(
                        open,
                        "{}: {line} {name} is not #[non_exhaustive]",
                        path.display()
                    );
                } else {
                    // A single unnamed field: no comma between the parentheses.
                    assert!(
                        !variant.contains(", "),
                        "{line} {name} has more than one field"
                    );
                    newtype += 1;
                    assert!(
                        !open,
                        "{}: {line} {name} is #[non_exhaustive]",
                        path.display()
                    );
                }
            }
        }
    }
    // The seventeen that `every_public_enum_may_gain_a_variant` matches, their eleven variants with
    // named fields that `a_variant_with_fields_is_built_with_its_constructor_and_matched_with_a_rest`
    // builds, and nine newtype variants.
    assert_eq!(enums, 17);
    assert_eq!(named, 11);
    assert_eq!(newtype, 9);
}

// LU-COMPAT-4
#[test]
fn a_variant_with_fields_is_built_with_its_constructor_and_matched_with_a_rest() {
    let kinds = [
        EventKind::action("track"),
        EventKind::opened(Some("track".into())),
        EventKind::opened(None),
        EventKind::handled("record"),
        EventKind::pushed("end", "ride:1", None, Some(ErrorCode::NotFound)),
    ];
    let read: Vec<String> = kinds
        .iter()
        .map(|kind| match kind {
            EventKind::Action { action_id, .. } => format!("action {action_id}"),
            EventKind::Opened { action_id, .. } => format!("opened {action_id:?}"),
            EventKind::Handled { action_id, .. } => format!("handled {action_id}"),
            EventKind::Pushed {
                command,
                activity_key,
                revision,
                code,
                ..
            } => format!("pushed {command} {activity_key} {revision:?} {code:?}"),
            _ => "other".into(),
        })
        .collect();
    assert_eq!(
        read,
        [
            "action track",
            "opened Some(\"track\")",
            "opened None",
            "handled record",
            "pushed end ride:1 None Some(NotFound)",
        ]
    );
    assert!(matches!(
        EventKind::pushed("update", "ride:1", Some(3), None),
        EventKind::Pushed {
            revision: Some(3),
            code: None,
            ..
        }
    ));

    assert!(matches!(
        EndPolicy::after(5),
        EndPolicy::After { at: 5, .. }
    ));
    // A newtype variant is built and matched as it is, without a constructor.
    assert!(matches!(NextCheck::At(6), NextCheck::At(6)));

    let icons = [
        IconSource::Resource("ic_order".into()),
        IconSource::AppFile("icons/order.png".into()),
    ];
    assert!(matches!(&icons[0], IconSource::Resource(name) if name == "ic_order"));
    assert!(matches!(&icons[1], IconSource::AppFile(path) if path == "icons/order.png"));

    let values = [
        MetricValue::integer(3, None),
        MetricValue::integer(4, Some("km".into())),
        MetricValue::decimal(1.5, Some("kg".into())),
        MetricValue::Text("Text".into()),
        MetricValue::stopwatch(7),
        MetricValue::countdown(8),
    ];
    let read: Vec<String> = values
        .iter()
        .map(|value| match value {
            MetricValue::Integer { value, unit, .. } => format!("integer {value} {unit:?}"),
            MetricValue::Decimal { value, unit, .. } => format!("decimal {value} {unit:?}"),
            MetricValue::Text(text) => format!("text {text}"),
            MetricValue::Stopwatch { started_at, .. } => format!("stopwatch {started_at}"),
            MetricValue::Countdown { ends_at, .. } => format!("countdown {ends_at}"),
            _ => "other".into(),
        })
        .collect();
    assert_eq!(
        read,
        [
            "integer 3 None",
            "integer 4 Some(\"km\")",
            "decimal 1.5 Some(\"kg\")",
            "text Text",
            "stopwatch 7",
            "countdown 8",
        ]
    );

    let big_text = BigTextStyle::new("Text");
    let progress = ProgressStyle::new(1, vec![ProgressSegment::new(2)]);
    let timer = TimerStyle::new(Timer::new(1, 2), true);
    let metric = MetricStyle::new(vec![Metric::new("Label", MetricValue::Text("1".into()))]);
    assert!(matches!(
        PresentationStyle::BigText(big_text.clone()),
        PresentationStyle::BigText(style) if style == big_text
    ));
    assert!(matches!(
        PresentationStyle::Progress(progress.clone()),
        PresentationStyle::Progress(style) if style == progress
    ));
    assert!(matches!(
        PresentationStyle::Timer(timer.clone()),
        PresentationStyle::Timer(style) if style == timer
    ));
    assert!(matches!(
        PresentationStyle::Metric(metric.clone()),
        PresentationStyle::Metric(style) if style == metric
    ));

    let request = StartRequest::new(
        "ride:1",
        Fallback::Notification,
        Visibility::Private,
        Snapshot::new(1, "Ride", "On the way").with_progress(0.5),
    );
    assert!(matches!(
        Payload::start(request.clone()),
        Payload::Start(start) if start == request
    ));
    assert!(matches!(
        Payload::update("ride:1", request.snapshot.clone()),
        Payload::Update { activity_key, snapshot, .. }
            if activity_key == "ride:1" && snapshot == request.snapshot
    ));
    assert!(matches!(
        Payload::end("ride:1", EndPolicy::after(9)),
        Payload::End { activity_key, policy: EndPolicy::After { at: 9, .. }, .. }
            if activity_key == "ride:1"
    ));
}

// LU-COMPAT-7
#[test]
fn no_public_struct_of_the_crate_is_closed() {
    let sources = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut structs = 0;
    for entry in std::fs::read_dir(sources).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = source.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            let Some(name) = line
                .strip_prefix("pub struct ")
                .and_then(|rest| rest.strip_suffix(" {"))
            else {
                continue;
            };
            // The public members, up to the struct's closing brace.
            let members: Vec<&str> = lines[index + 1..]
                .iter()
                .take_while(|member| !member.starts_with('}'))
                .filter_map(|member| member.strip_prefix("    pub "))
                .filter_map(|member| member.split(':').next())
                .collect();
            if members.is_empty() {
                continue;
            }
            structs += 1;
            let closed = !lines[..index]
                .iter()
                .rev()
                .take_while(|above| above.starts_with('#') || above.starts_with("///"))
                .any(|above| above.trim() == "#[non_exhaustive]");
            assert!(
                !closed,
                "{}: {name} is not #[non_exhaustive]",
                path.display()
            );

            // Its setters, one for each member, are listed in one place in the same file.
            let start = lines
                .iter()
                .position(|setters| *setters == format!("setters! {{ {name} =>"))
                .unwrap_or_else(|| panic!("{}: {name} has no setters", path.display()));
            let setters: Vec<&str> = lines[start + 1..]
                .iter()
                .take_while(|setter| !setter.starts_with('}'))
                .map(|setter| setter.trim())
                .filter(|setter| !setter.starts_with("///"))
                .collect();
            assert_eq!(setters.len(), members.len(), "{name}: {setters:?}");
            for member in members {
                assert!(
                    setters
                        .iter()
                        .any(|setter| setter.starts_with(&format!("with_{member}({member}: "))),
                    "{name}::{member} has no setter"
                );
            }
        }
    }
    assert_eq!(structs, 24);
}

// LU-COMPAT-7
#[test]
fn every_member_of_a_request_has_a_setter() {
    let timer = Timer::new(1, 2).with_started_at(3).with_ends_at(4);
    assert_eq!((timer.started_at, timer.ends_at), (3, 4));

    let icon = |name: &str| IconSource::Resource(name.into());
    let presentation = AndroidPresentation::new(PresentationStyle::Standard);
    let snapshot = Snapshot::new(1, "Title", "Status")
        .with_revision(2)
        .with_title("Other title")
        .with_status("Other status")
        .with_progress(0.5)
        .with_timer(Timer::new(5, 6))
        .with_stale_at(7)
        .with_presentation(presentation.clone());
    assert_eq!(snapshot.revision, 2);
    assert_eq!(snapshot.title, "Other title");
    assert_eq!(snapshot.status, "Other status");
    assert_eq!(snapshot.progress, Some(0.5));
    assert_eq!(snapshot.timer, Some(Timer::new(5, 6)));
    assert_eq!(snapshot.stale_at, Some(7));
    assert_eq!(snapshot.presentation, Some(presentation));

    let request = StartRequest::new(
        "delivery:1",
        Fallback::Notification,
        Visibility::Private,
        Snapshot::new(1, "Title", "Status"),
    )
    .with_activity_key("delivery:2")
    .with_schema_version(2)
    .with_template(Template::Metric)
    .with_fallback(Fallback::None)
    .with_visibility(Visibility::Secret)
    .with_snapshot(snapshot.clone())
    .with_placement(Placement::Foreground)
    .with_start_at(8);
    assert_eq!(request.activity_key, "delivery:2");
    assert_eq!(request.schema_version, 2);
    assert_eq!(request.template, Template::Metric);
    assert_eq!(request.fallback, Fallback::None);
    assert_eq!(request.visibility, Visibility::Secret);
    assert_eq!(request.snapshot, snapshot);
    assert_eq!(request.placement, Placement::Foreground);
    assert_eq!(request.start_at, Some(8));

    let target = ActionTarget::new(TargetKind::Service, "a.B")
        .with_kind(TargetKind::Broadcast)
        .with_component("c.D")
        .with_action("e.F");
    assert_eq!(target.kind, TargetKind::Broadcast);
    assert_eq!(target.component, "c.D");
    assert_eq!(target.action.as_deref(), Some("e.F"));

    let action = NotificationAction::new("track", "Track")
        .with_id("pay")
        .with_title("Pay")
        .with_icon(icon("pay"))
        .with_authentication_required(true)
        .with_open_url("myapp://pay")
        .with_target(target.clone());
    assert_eq!(action.id, "pay");
    assert_eq!(action.title, "Pay");
    assert_eq!(action.icon, Some(icon("pay")));
    assert!(action.authentication_required);
    assert_eq!(action.open_url.as_deref(), Some("myapp://pay"));
    assert_eq!(action.target, Some(target));

    let big_text = BigTextStyle::new("Text")
        .with_text("Other text")
        .with_summary("Summary");
    assert_eq!(big_text.text, "Other text");
    assert_eq!(big_text.summary.as_deref(), Some("Summary"));

    let segment = ProgressSegment::new(1)
        .with_length(2)
        .with_id(3)
        .with_color(0xff00_ff00)
        .with_semantic_style(SemanticStyle::Safe);
    assert_eq!(segment.length, 2);
    assert_eq!(segment.id, Some(3));
    assert_eq!(segment.color, Some(0xff00_ff00));
    assert_eq!(segment.semantic_style, Some(SemanticStyle::Safe));

    let point = ProgressPoint::new(1)
        .with_position(2)
        .with_id(3)
        .with_color(0xffff_0000)
        .with_semantic_style(SemanticStyle::Danger);
    assert_eq!(point.position, 2);
    assert_eq!(point.id, Some(3));
    assert_eq!(point.color, Some(0xffff_0000));
    assert_eq!(point.semantic_style, Some(SemanticStyle::Danger));

    let progress = ProgressStyle::new(1, vec![ProgressSegment::new(10)])
        .with_progress(2)
        .with_indeterminate(true)
        .with_styled_by_progress(false)
        .with_segments([segment.clone()])
        .with_points(vec![point.clone()])
        .with_start_icon(icon("start"))
        .with_end_icon(icon("end"))
        .with_tracker_icon(icon("tracker"));
    assert_eq!(progress.progress, 2);
    assert!(progress.indeterminate);
    assert!(!progress.styled_by_progress);
    assert_eq!(progress.segments, [segment]);
    assert_eq!(progress.points, [point]);
    assert_eq!(progress.start_icon, Some(icon("start")));
    assert_eq!(progress.end_icon, Some(icon("end")));
    assert_eq!(progress.tracker_icon, Some(icon("tracker")));

    let timer_style = TimerStyle::new(Timer::new(1, 2), false)
        .with_timer(Timer::new(3, 4))
        .with_counts_down(true);
    assert_eq!(timer_style.timer, Timer::new(3, 4));
    assert!(timer_style.counts_down);

    let metric = Metric::new("Label", MetricValue::Text("1".into()))
        .with_label("Other label")
        .with_value(MetricValue::Text("2".into()))
        .with_semantic_style(SemanticStyle::Info);
    assert_eq!(metric.label, "Other label");
    assert_eq!(metric.value, MetricValue::Text("2".into()));
    assert_eq!(metric.semantic_style, Some(SemanticStyle::Info));

    let metrics = MetricStyle::new(Vec::new())
        .with_metrics([metric.clone()])
        .with_critical_metric(0);
    assert_eq!(metrics.metrics, [metric]);
    assert_eq!(metrics.critical_metric, Some(0));

    let now_bar = SamsungNowBar::default()
        .with_primary("Primary")
        .with_secondary("Secondary");
    assert_eq!(now_bar.primary.as_deref(), Some("Primary"));
    assert_eq!(now_bar.secondary.as_deref(), Some("Secondary"));

    let public_version = PublicVersion::new("Title", "Status")
        .with_title("Other title")
        .with_status("Other status");
    assert_eq!(public_version.title, "Other title");
    assert_eq!(public_version.status, "Other status");

    let style = PresentationStyle::BigText(big_text);
    let presentation = AndroidPresentation::new(PresentationStyle::Standard)
        .with_style(style.clone())
        .with_short_critical_text("60%")
        .with_large_icon(icon("large"))
        .with_actions([action.clone()])
        .with_samsung_now_bar(now_bar.clone())
        .with_chronometer(timer_style.clone())
        .with_open_url("myapp://open")
        .with_alert(true)
        .with_public_version(public_version.clone())
        .with_small_icon(icon("small"))
        .with_accent_color(0xff21_96f3)
        .with_sub_text("Sub")
        .with_wear_ongoing_activity(false)
        .with_local_only(true)
        .with_watch_mirror(true);
    assert_eq!(presentation.style, style);
    assert_eq!(presentation.short_critical_text.as_deref(), Some("60%"));
    assert_eq!(presentation.large_icon, Some(icon("large")));
    assert_eq!(presentation.actions, [action]);
    assert_eq!(presentation.samsung_now_bar, Some(now_bar));
    assert_eq!(presentation.chronometer, Some(timer_style));
    assert_eq!(presentation.open_url.as_deref(), Some("myapp://open"));
    assert!(presentation.alert);
    assert_eq!(presentation.public_version, Some(public_version));
    assert_eq!(presentation.small_icon, Some(icon("small")));
    assert_eq!(presentation.accent_color, Some(0xff21_96f3));
    assert_eq!(presentation.sub_text.as_deref(), Some("Sub"));
    assert!(!presentation.wear_ongoing_activity);
    assert!(presentation.local_only);
    assert!(presentation.watch_mirror);
}

// LU-COMPAT-7
#[test]
fn every_member_of_what_a_driver_answers_has_a_setter() {
    // Every flag that a default leaves false, set: the JSON then has all of them true.
    let presentation = PresentationCapabilities::default()
        .with_standard(true)
        .with_big_text(true)
        .with_timer(true)
        .with_progress_style(true)
        .with_metric_style(true)
        .with_actions(true)
        .with_images(true)
        .with_events(true)
        .with_samsung_now_bar(true)
        .with_chronometer(true)
        .with_links(true)
        .with_style_change(true)
        .with_delayed_end(true)
        .with_foreground_placement(true)
        .with_alert(true)
        .with_public_version(true)
        .with_branding(true)
        .with_scheduled_start(true)
        .with_exact_start(true)
        .with_wear_ongoing_activity(true)
        .with_action_targets(true)
        .with_local_only(true)
        .with_push(true)
        .with_push_layer(true)
        .with_push_replace(true)
        .with_watch_mirror(true);
    let flags = serde_json::to_value(presentation).unwrap();
    let flags = flags.as_object().unwrap();
    assert_eq!(flags.len(), 26);
    assert!(flags.values().all(|flag| *flag == json!(true)), "{flags:?}");

    let capabilities = Capabilities::default()
        .with_supported(true)
        .with_notifications_enabled(true)
        .with_promotion_enabled(true)
        .with_presentation(presentation);
    assert!(capabilities.supported);
    assert!(capabilities.notifications_enabled);
    assert!(capabilities.promotion_enabled);
    assert_eq!(capabilities.presentation, presentation);

    let snapshot = Snapshot::new(1, "Title", "Status").with_progress(0.5);
    let other = Snapshot::new(2, "Other title", "Other status").with_progress(0.75);
    let origin = StartRequest::new(
        "delivery:1",
        Fallback::Notification,
        Visibility::Private,
        snapshot.clone(),
    );
    let other_origin = origin.clone().with_activity_key("delivery:2");
    let record = DriverRecord::new(
        "activity-id",
        origin,
        ActivityState::Unknown,
        false,
        PromotionState::Unknown,
    )
    .with_id("other-id")
    .with_origin(other_origin.clone())
    .with_snapshot(other.clone())
    .with_state(ActivityState::Ended)
    .with_promotion_requested(true)
    .with_promotion_state(PromotionState::Promoted)
    .with_awaiting_observation(true)
    .with_post_failed(true)
    .with_dismiss_at(9)
    .with_reported_state(ActivityState::Active);
    assert_eq!(record.id, "other-id");
    assert_eq!(record.origin, other_origin);
    assert_eq!(record.snapshot, other);
    assert_eq!(record.state, ActivityState::Ended);
    assert!(record.promotion_requested);
    assert_eq!(record.promotion_state, PromotionState::Promoted);
    assert!(record.awaiting_observation);
    assert!(record.post_failed);
    assert_eq!(record.dismiss_at, Some(9));
    assert_eq!(record.reported_state, Some(ActivityState::Active));

    let report = StartReport::new("activity-id", StartOutcome::Posted)
        .with_id("other-id")
        .with_outcome(StartOutcome::Gone);
    assert_eq!(report.id, "other-id");
    assert_eq!(report.outcome, StartOutcome::Gone);

    let observation = Observation::new(
        "activity-id",
        snapshot.clone(),
        ActivityState::Active,
        false,
        PromotionState::Unknown,
    )
    .with_id("other-id")
    .with_snapshot(other.clone())
    .with_state(ActivityState::Stale)
    .with_promotion_requested(true)
    .with_promotion_state(PromotionState::NotPromoted);
    assert_eq!(observation.id, "other-id");
    assert_eq!(observation.snapshot, other);
    assert_eq!(observation.state, ActivityState::Stale);
    assert!(observation.promotion_requested);
    assert_eq!(observation.promotion_state, PromotionState::NotPromoted);

    let error = Error::new(ErrorCode::Conflict, "Message")
        .with_code(ErrorCode::NotFound)
        .with_message("Other message");
    assert_eq!(error.code, ErrorCode::NotFound);
    assert_eq!(error.message, "Other message");

    let event = ActivityEvent::new(1, "activity-id", 2, EventKind::Dismissed)
        .with_sequence(3)
        .with_activity_id("other-id")
        .with_occurred_at(4)
        .with_kind(EventKind::Unknown);
    assert_eq!(event.sequence, 3);
    assert_eq!(event.activity_id, "other-id");
    assert_eq!(event.occurred_at, 4);
    assert_eq!(event.kind, EventKind::Unknown);

    let batch = EventBatch::default()
        .with_events([event.clone()])
        .with_dropped(5);
    assert_eq!(batch.events, [event]);
    assert_eq!(batch.dropped, 5);

    let receipt = ActivityRecord::new(
        "activity-id",
        "delivery:1",
        snapshot,
        ActivityState::Unknown,
        false,
        PromotionState::Unknown,
    )
    .with_id("other-id")
    .with_activity_key("delivery:2")
    .with_schema_version(2)
    .with_template(Template::Timer)
    .with_snapshot(other.clone())
    .with_state(ActivityState::Dismissed)
    .with_visibility(Visibility::Public)
    .with_degraded_features(vec![String::from("nativeLiveActivity")])
    .with_promotion_requested(true)
    .with_promotion_state(PromotionState::NotPromoted)
    .with_start_at(10);
    assert_eq!(receipt.id, "other-id");
    assert_eq!(receipt.activity_key, "delivery:2");
    assert_eq!(receipt.schema_version, 2);
    assert_eq!(receipt.template, Template::Timer);
    assert_eq!(receipt.snapshot, other);
    assert_eq!(receipt.state, ActivityState::Dismissed);
    assert_eq!(receipt.visibility, Visibility::Public);
    assert_eq!(receipt.degraded_features, ["nativeLiveActivity"]);
    assert!(receipt.promotion_requested);
    assert_eq!(receipt.promotion_state, PromotionState::NotPromoted);
    assert_eq!(receipt.start_at, Some(10));
}

// LU-COMPAT-5
#[test]
fn a_constructor_takes_what_is_required_and_sets_nothing_else() {
    let timer = Timer::new(1, 2);
    assert_eq!((timer.started_at, timer.ends_at), (1, 2));

    let snapshot = Snapshot::new(3, "Title", "Status");
    assert_eq!(snapshot.revision, 3);
    assert_eq!(snapshot.title, "Title");
    assert_eq!(snapshot.status, "Status");
    assert_eq!(snapshot.progress, None);
    assert_eq!(snapshot.timer, None);
    assert_eq!(snapshot.stale_at, None);
    assert_eq!(snapshot.presentation, None);

    let big_text = BigTextStyle::new("Text");
    assert_eq!(big_text.text, "Text");
    assert_eq!(big_text.summary, None);

    let segment = ProgressSegment::new(4);
    assert_eq!(segment.length, 4);
    assert_eq!(
        (segment.id, segment.color, segment.semantic_style),
        (None, None, None)
    );
    let point = ProgressPoint::new(5);
    assert_eq!(point.position, 5);
    assert_eq!(
        (point.id, point.color, point.semantic_style),
        (None, None, None)
    );

    let progress = ProgressStyle::new(6, vec![ProgressSegment::new(7)]);
    assert_eq!(progress.progress, 6);
    assert!(!progress.indeterminate);
    assert!(progress.styled_by_progress);
    assert_eq!(progress.segments, [ProgressSegment::new(7)]);
    assert!(progress.points.is_empty());
    assert_eq!(
        (
            progress.start_icon,
            progress.end_icon,
            progress.tracker_icon
        ),
        (None, None, None)
    );

    for counts_down in [false, true] {
        let style = TimerStyle::new(Timer::new(1, 2), counts_down);
        assert_eq!(style.timer, Timer::new(1, 2));
        assert_eq!(style.counts_down, counts_down);
    }

    let value = MetricValue::Text("42".into());
    let metric = Metric::new("Label", value.clone());
    assert_eq!(metric.label, "Label");
    assert_eq!(metric.value, value);
    assert_eq!(metric.semantic_style, None);
    let metrics = MetricStyle::new(vec![metric.clone()]);
    assert_eq!(metrics.metrics, [metric]);
    assert_eq!(metrics.critical_metric, None);

    let target = ActionTarget::new(TargetKind::Broadcast, "a.B");
    assert_eq!(target.kind, TargetKind::Broadcast);
    assert_eq!(target.component, "a.B");
    assert_eq!(target.action, None);

    let public_version = PublicVersion::new("Title", "Status");
    assert_eq!(public_version.title, "Title");
    assert_eq!(public_version.status, "Status");

    let now_bar = SamsungNowBar::default();
    assert_eq!((now_bar.primary, now_bar.secondary), (None, None));

    let capabilities = Capabilities::default();
    assert!(!capabilities.supported);
    assert!(!capabilities.notifications_enabled);
    assert!(!capabilities.promotion_enabled);
    assert_eq!(
        capabilities.presentation,
        PresentationCapabilities::default()
    );
    let flags = serde_json::to_value(PresentationCapabilities::default()).unwrap();
    assert!(
        flags
            .as_object()
            .unwrap()
            .values()
            .all(|flag| *flag == json!(false))
    );

    let error = Error::new(ErrorCode::Conflict, "Message");
    assert_eq!(error.code, ErrorCode::Conflict);
    assert_eq!(error.message, "Message");

    let batch = EventBatch::default();
    assert!(batch.events.is_empty());
    assert_eq!(batch.dropped, 0);
}

// LU-V2-PROGRESS-3
#[test]
fn a_progress_style_from_its_constructor_is_styled_by_its_progress() {
    // As Android's own default: without it every segment is shown in full, and a bar without a
    // tracker icon does not show where its progress is.
    let style = ProgressStyle::new(40, vec![ProgressSegment::new(100)]);
    assert!(style.styled_by_progress);
    let written = serde_json::to_value(&style).unwrap();
    assert_eq!(
        written,
        json!({ "progress": 40, "styledByProgress": true, "segments": [{ "length": 100 }] })
    );
    assert_eq!(
        serde_json::from_value::<ProgressStyle>(written).unwrap(),
        style
    );

    // The member's JSON is what it was: left out when false, and false when left out, so a request and
    // a receipt of an earlier version read as before.
    let plain = style.with_styled_by_progress(false);
    let written = serde_json::to_value(&plain).unwrap();
    assert_eq!(
        written,
        json!({ "progress": 40, "segments": [{ "length": 100 }] })
    );
    assert_eq!(
        serde_json::from_value::<ProgressStyle>(written).unwrap(),
        plain
    );
}

// LU-COMPAT-5
#[test]
fn what_a_driver_answers_has_constructors_too() {
    let snapshot = Snapshot::new(8, "Title", "Status");
    let observation = Observation::new(
        "activity-id",
        snapshot.clone(),
        ActivityState::Stale,
        true,
        PromotionState::Promoted,
    );
    assert_eq!(observation.id, "activity-id");
    assert_eq!(observation.snapshot, snapshot);
    assert_eq!(observation.state, ActivityState::Stale);
    assert!(observation.promotion_requested);
    assert_eq!(observation.promotion_state, PromotionState::Promoted);

    let report = StartReport::new("activity-id", StartOutcome::Gone);
    assert_eq!(report.id, "activity-id");
    assert_eq!(report.outcome, StartOutcome::Gone);

    let event = ActivityEvent::new(9, "activity-id", 10, EventKind::Dismissed);
    assert_eq!(event.sequence, 9);
    assert_eq!(event.activity_id, "activity-id");
    assert_eq!(event.occurred_at, 10);
    assert_eq!(event.kind, EventKind::Dismissed);

    // A stored receipt takes its snapshot from its origin, and waits for nothing.
    let origin = StartRequest::new(
        "delivery:1",
        Fallback::Notification,
        Visibility::Private,
        Snapshot::new(1, "Title", "Status").with_progress(0.5),
    );
    let record = DriverRecord::new(
        "activity-id",
        origin.clone(),
        ActivityState::Active,
        true,
        PromotionState::Promoted,
    );
    assert_eq!(record.id, "activity-id");
    assert_eq!(record.snapshot, origin.snapshot);
    assert_eq!(record.origin, origin);
    assert_eq!(record.state, ActivityState::Active);
    assert!(record.promotion_requested);
    assert_eq!(record.promotion_state, PromotionState::Promoted);
    assert!(!record.awaiting_observation);
    assert!(!record.post_failed);
    assert_eq!(record.dismiss_at, None);
    assert_eq!(record.reported_state, None);

    // A public receipt, for a double of the lifecycle, takes its schema version and its template
    // from its snapshot, as a request does.
    let receipts = [
        (
            Snapshot::new(1, "Title", "Status").with_progress(0.5),
            1,
            Template::Progress,
        ),
        (
            Snapshot::new(1, "Title", "Status")
                .with_presentation(AndroidPresentation::new(PresentationStyle::Standard)),
            2,
            Template::Standard,
        ),
    ];
    for (snapshot, schema_version, template) in receipts {
        let record = ActivityRecord::new(
            "activity-id",
            "delivery:1",
            snapshot.clone(),
            ActivityState::Stale,
            false,
            PromotionState::NotApplicable,
        );
        assert_eq!(record.id, "activity-id");
        assert_eq!(record.activity_key, "delivery:1");
        assert_eq!(record.schema_version, schema_version);
        assert_eq!(record.template, template);
        assert_eq!(record.snapshot, snapshot);
        assert_eq!(record.state, ActivityState::Stale);
        assert_eq!(record.visibility, Visibility::Unknown);
        assert!(record.degraded_features.is_empty());
        assert!(!record.promotion_requested);
        assert_eq!(record.promotion_state, PromotionState::NotApplicable);
        assert_eq!(record.start_at, None);
    }
}

// LU-COMPAT-5
#[test]
fn a_start_request_takes_its_schema_version_and_its_template_from_its_snapshot() {
    let legacy = [
        (
            Snapshot::new(0, "Title", "Status").with_progress(0.5),
            Template::Progress,
        ),
        (
            Snapshot::new(0, "Title", "Status").with_timer(Timer::new(1, 2)),
            Template::Timer,
        ),
    ];
    for (snapshot, template) in legacy {
        let request = StartRequest::new(
            "delivery:1",
            Fallback::Notification,
            Visibility::Private,
            snapshot.clone(),
        );
        assert_eq!(request.activity_key, "delivery:1");
        assert_eq!(request.schema_version, 1);
        assert_eq!(request.template, template);
        assert_eq!(request.fallback, Fallback::Notification);
        assert_eq!(request.visibility, Visibility::Private);
        assert_eq!(request.snapshot, snapshot);
        assert_eq!(request.placement, Placement::Tagged);
        assert_eq!(request.start_at, None);
        request.validate().unwrap();
    }

    let styles = [
        (PresentationStyle::Standard, Template::Standard),
        (
            PresentationStyle::BigText(BigTextStyle::new("Text")),
            Template::BigText,
        ),
        (
            PresentationStyle::Progress(ProgressStyle::new(1, vec![ProgressSegment::new(2)])),
            Template::Progress,
        ),
        (
            PresentationStyle::Timer(TimerStyle::new(Timer::new(1, 2), true)),
            Template::Timer,
        ),
        (
            PresentationStyle::Metric(MetricStyle::new(vec![Metric::new(
                "Label",
                MetricValue::Text("42".into()),
            )])),
            Template::Metric,
        ),
    ];
    for (style, template) in styles {
        let snapshot =
            Snapshot::new(0, "Title", "Status").with_presentation(AndroidPresentation::new(style));
        let request = StartRequest::new("delivery:1", Fallback::None, Visibility::Secret, snapshot);
        assert_eq!(request.schema_version, 2);
        assert_eq!(request.template, template);
        assert_eq!(request.fallback, Fallback::None);
        assert_eq!(request.visibility, Visibility::Secret);
        request.validate().unwrap();
    }

    // A snapshot that shows nothing, or two things, is no request, whatever the constructor made of it.
    let empty = Snapshot::new(0, "Title", "Status");
    let both = Snapshot::new(0, "Title", "Status")
        .with_progress(0.5)
        .with_presentation(AndroidPresentation::new(PresentationStyle::Standard));
    for snapshot in [empty, both] {
        let request = StartRequest::new(
            "delivery:1",
            Fallback::Notification,
            Visibility::Private,
            snapshot,
        );
        assert_eq!(
            request.validate().unwrap_err().code,
            ErrorCode::InvalidInput
        );
    }
}

// LU-COMPAT-5
#[test]
fn what_the_constructors_build_is_written_as_the_smallest_json() {
    let request = StartRequest::new(
        "delivery:1",
        Fallback::Notification,
        Visibility::Private,
        Snapshot::new(0, "Title", "Status").with_presentation(
            AndroidPresentation::new(PresentationStyle::Progress(
                ProgressStyle::new(1, vec![ProgressSegment::new(2)])
                    .with_points(vec![ProgressPoint::new(1)]),
            ))
            .with_samsung_now_bar(SamsungNowBar::default())
            .with_public_version(PublicVersion::new("Delivery", "On its way")),
        ),
    );
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({
            "activityKey": "delivery:1",
            "schemaVersion": 2,
            "template": "progress",
            "fallback": "notification",
            "visibility": "private",
            "snapshot": {
                "revision": 0,
                "title": "Title",
                "status": "Status",
                "presentation": {
                    "style": {
                        "kind": "progress",
                        "value": {
                            "progress": 1,
                            "styledByProgress": true,
                            "segments": [{ "length": 2 }],
                            "points": [{ "position": 1 }]
                        }
                    },
                    "samsungNowBar": {},
                    "publicVersion": { "title": "Delivery", "status": "On its way" }
                }
            }
        })
    );
    assert_eq!(
        serde_json::to_value(EventBatch::default()).unwrap(),
        json!({ "events": [], "dropped": 0 })
    );
}
