//! Android rich-presentation schema, validation and compatibility tests.

use liveupdate::{
    AndroidPresentation, BigTextStyle, ErrorCode, Fallback, IconSource, MAX_ACTIONS, MAX_METRICS,
    MAX_PROGRESS_ELEMENTS, MAX_TIMESTAMP, Metric, MetricStyle, MetricValue, NotificationAction,
    PresentationStyle, ProgressPoint, ProgressSegment, ProgressStyle, SamsungNowBar, SemanticStyle,
    Snapshot, StartRequest, Template, Timer, TimerStyle, Visibility,
};
use serde_json::{Value, json};

fn legacy_snapshot() -> Snapshot {
    Snapshot::new(0, "Delivery", "Preparing").with_progress(0.25)
}

fn presentation(style: PresentationStyle) -> AndroidPresentation {
    AndroidPresentation::new(style)
        .with_short_critical_text("25%".to_owned())
        .with_large_icon(IconSource::Resource("delivery_large".into()))
        .with_actions(vec![
            NotificationAction::new("cancel", "Cancel")
                .with_icon(IconSource::Resource("cancel_action".into())),
        ])
        .with_samsung_now_bar(
            SamsungNowBar::default()
                .with_primary("Order".to_owned())
                .with_secondary("Preparing".to_owned()),
        )
}

fn v2_snapshot(style: PresentationStyle) -> Snapshot {
    legacy_snapshot()
        .with_progress(None)
        .with_timer(None)
        .with_presentation(presentation(style))
}

fn v2_start(template: Template, style: PresentationStyle) -> StartRequest {
    StartRequest::new(
        "delivery:42",
        Fallback::Notification,
        Visibility::Private,
        v2_snapshot(style),
    )
    .with_schema_version(2)
    .with_template(template)
}

fn valid_progress() -> ProgressStyle {
    ProgressStyle::new(
        60,
        vec![
            ProgressSegment::new(50)
                .with_id(1)
                .with_color(0xff00ff00)
                .with_semantic_style(SemanticStyle::Safe),
            ProgressSegment::new(50)
                .with_id(2)
                .with_semantic_style(SemanticStyle::Caution),
        ],
    )
    .with_points(vec![
        ProgressPoint::new(50)
            .with_id(10)
            .with_color(0xffff0000)
            .with_semantic_style(SemanticStyle::Danger),
    ])
    .with_start_icon(IconSource::Resource("shop".into()))
    .with_end_icon(IconSource::Resource("home".into()))
    .with_tracker_icon(IconSource::AppFile("liveupdate/truck.png".into()))
}

fn exact_numeric_progress() -> ProgressStyle {
    let maximum = i32::MAX as u32;
    ProgressStyle::new(maximum, vec![ProgressSegment::new(maximum)])
        .with_points(vec![ProgressPoint::new(maximum)])
        .with_styled_by_progress(false)
}

fn progress_with_points(count: usize) -> ProgressStyle {
    exact_numeric_progress()
        .with_progress(count as u32)
        .with_segments(vec![ProgressSegment::new(count as u32)])
        .with_points(
            (1..=count)
                .map(|position| ProgressPoint::new(position as u32))
                .collect::<Vec<_>>(),
        )
}

fn progress_with_segments(count: usize) -> ProgressStyle {
    exact_numeric_progress()
        .with_progress(count as u32)
        .with_segments(vec![ProgressSegment::new(1); count])
        .with_points(Vec::new())
}

fn metric(value: MetricValue) -> Metric {
    Metric::new("Metric", value)
}

fn timer_presentation(started_at: u64, ends_at: u64) -> AndroidPresentation {
    presentation(PresentationStyle::Timer(TimerStyle::new(
        Timer::new(started_at, ends_at),
        true,
    )))
}

fn chronometer(started_at: u64, ends_at: u64, counts_down: bool) -> TimerStyle {
    TimerStyle::new(Timer::new(started_at, ends_at), counts_down)
}

fn assert_invalid(result: liveupdate::Result<()>) {
    assert_eq!(result.unwrap_err().code, ErrorCode::InvalidInput);
}

// LU-V2-COMPAT-1
#[test]
fn schema_one_keeps_its_exact_wire_shape() {
    let raw = json!({
        "activityKey": "delivery:42",
        "schemaVersion": 1,
        "template": "progress",
        "fallback": "notification",
        "visibility": "private",
        "snapshot": {
            "revision": 0,
            "title": "Delivery",
            "status": "Preparing",
            "progress": 0.25
        }
    });
    let request: StartRequest = serde_json::from_value(raw.clone()).unwrap();
    request.validate().unwrap();
    assert_eq!(serde_json::to_value(request).unwrap(), raw);
}

// LU-V2-MODEL-1, LU-V2-COMPAT-1
#[test]
fn schema_versions_cannot_mix_legacy_and_rich_presentations() {
    let legacy = StartRequest::new(
        "delivery:42",
        Fallback::Notification,
        Visibility::Private,
        legacy_snapshot(),
    )
    .with_schema_version(1)
    .with_template(Template::Progress);
    legacy.validate().unwrap();

    let mut rich_under_v1 = v2_start(
        Template::Progress,
        PresentationStyle::Progress(valid_progress()),
    );
    rich_under_v1.schema_version = 1;
    assert_invalid(rich_under_v1.validate());

    let mut legacy_under_v2 = legacy.clone();
    legacy_under_v2.schema_version = 2;
    assert_invalid(legacy_under_v2.validate());

    let mut mixed = v2_start(
        Template::Progress,
        PresentationStyle::Progress(valid_progress()),
    );
    mixed.snapshot.progress = Some(0.5);
    assert_invalid(mixed.validate());
}

// LU-V2-MODEL-2
#[test]
fn every_system_style_has_a_stable_tagged_shape_and_template() {
    let styles = [
        (
            Template::Standard,
            PresentationStyle::Standard,
            json!({ "kind": "standard" }),
        ),
        (
            Template::BigText,
            PresentationStyle::BigText(
                BigTextStyle::new("A longer explanation").with_summary("Summary".to_owned()),
            ),
            json!({
                "kind": "bigText",
                "value": { "text": "A longer explanation", "summary": "Summary" }
            }),
        ),
        (
            Template::Progress,
            PresentationStyle::Progress(valid_progress()),
            serde_json::to_value(PresentationStyle::Progress(valid_progress())).unwrap(),
        ),
        (
            Template::Timer,
            PresentationStyle::Timer(TimerStyle::new(Timer::new(1_000, 2_000), false)),
            json!({
                "kind": "timer",
                "value": {
                    "timer": { "startedAt": 1000, "endsAt": 2000 },
                    "countsDown": false
                }
            }),
        ),
        (
            Template::Metric,
            PresentationStyle::Metric(
                MetricStyle::new(vec![
                    Metric::new(
                        "Steps",
                        MetricValue::Integer {
                            value: 1_979,
                            unit: None,
                        },
                    )
                    .with_semantic_style(SemanticStyle::Info),
                ])
                .with_critical_metric(0),
            ),
            json!({
                "kind": "metric",
                "value": {
                    "metrics": [{
                        "label": "Steps",
                        "value": { "kind": "integer", "value": { "value": 1979 } },
                        "semanticStyle": "info"
                    }],
                    "criticalMetric": 0
                }
            }),
        ),
    ];

    for (template, style, style_json) in styles {
        assert_eq!(serde_json::to_value(&style).unwrap(), style_json);
        let request = v2_start(template, style);
        request.validate().unwrap();
        assert_eq!(request.snapshot.template().unwrap(), template);
    }
}

// LU-V2-PROGRESS-1
#[test]
fn rich_progress_accepts_the_complete_shape_and_rejects_each_structural_boundary() {
    let style = valid_progress();
    style.validate().unwrap();

    let mut invalid = style.clone();
    invalid.progress = 101;
    assert_invalid(invalid.validate());

    let mut invalid = style.clone();
    invalid.segments[0].length = 0;
    assert_invalid(invalid.validate());

    let mut invalid = style.clone();
    invalid.points[0].position = 101;
    assert_invalid(invalid.validate());

    let mut invalid = style.clone();
    invalid.points.push(ProgressPoint::new(50).with_id(11));
    assert_invalid(invalid.validate());

    let mut invalid = style.clone();
    invalid.segments[1].id = Some(1);
    assert_invalid(invalid.validate());

    let mut invalid = style.clone();
    invalid.segments = (0..=MAX_PROGRESS_ELEMENTS)
        .map(|_| ProgressSegment::new(1))
        .collect();
    assert_invalid(invalid.validate());

    let mut indeterminate = style;
    indeterminate.indeterminate = true;
    indeterminate.progress = 0;
    indeterminate.points.clear();
    indeterminate.validate().unwrap();
}

// LU-V2-PROGRESS-1
#[test]
fn rich_progress_accepts_exact_limits_and_rejects_adjacent_values() {
    let exact_numeric_limit = exact_numeric_progress();
    exact_numeric_limit.validate().unwrap();

    let mut total_too_large = exact_numeric_limit.clone();
    total_too_large.progress = 0;
    total_too_large.points.clear();
    total_too_large.segments.push(ProgressSegment::new(1));
    assert_invalid(total_too_large.validate());

    progress_with_points(MAX_PROGRESS_ELEMENTS)
        .validate()
        .unwrap();
    assert_invalid(progress_with_points(MAX_PROGRESS_ELEMENTS + 1).validate());
    progress_with_segments(MAX_PROGRESS_ELEMENTS)
        .validate()
        .unwrap();
    assert_invalid(progress_with_segments(MAX_PROGRESS_ELEMENTS + 1).validate());

    let mut empty = exact_numeric_limit.clone();
    empty.progress = 0;
    empty.segments.clear();
    empty.points.clear();
    assert_invalid(empty.validate());
    let mut invalid_icon = exact_numeric_limit;
    invalid_icon.start_icon = Some(IconSource::AppFile(String::new()));
    assert_invalid(invalid_icon.validate());
}

// LU-V2-ACTION-1, LU-V2-ICON-1
#[test]
fn actions_and_icon_sources_are_closed_unique_and_bounded() {
    let mut model = presentation(PresentationStyle::Standard);
    model.validate().unwrap();

    for bad in ["", "-cancel", "cancel now", "취소", &"x".repeat(65)] {
        let mut invalid = model.clone();
        invalid.actions[0].id = bad.into();
        assert_invalid(invalid.validate());
    }

    let mut duplicate = model.clone();
    duplicate.actions.push(duplicate.actions[0].clone());
    assert_invalid(duplicate.validate());

    let action = model.actions[0].clone();
    model.actions = (0..=MAX_ACTIONS)
        .map(|index| action.clone().with_id(format!("action{index}")))
        .collect();
    assert_invalid(model.validate());

    for source in [
        IconSource::Resource("Bad-Resource".into()),
        IconSource::Resource("9starts_wrong".into()),
        IconSource::AppFile("/absolute.png".into()),
        IconSource::AppFile("../escape.png".into()),
        IconSource::AppFile("liveupdate/../../escape.png".into()),
        IconSource::AppFile("liveupdate\\escape.png".into()),
    ] {
        assert_invalid(source.validate());
    }
    IconSource::Resource("delivery_2".into())
        .validate()
        .unwrap();
    IconSource::AppFile("liveupdate/images/truck.png".into())
        .validate()
        .unwrap();
}

// LU-V2-ACTION-1, LU-V2-ICON-1
#[test]
fn action_icon_and_boolean_wire_boundaries_are_exact() {
    let mut model = presentation(PresentationStyle::Standard);
    let action = model.actions[0].clone();
    model.actions = (0..MAX_ACTIONS)
        .map(|index| action.clone().with_id(format!("action{index}")))
        .collect();
    model.validate().unwrap();

    IconSource::AppFile("a".repeat(240)).validate().unwrap();
    for path in [
        String::new(),
        "a".repeat(241),
        "/absolute.png".into(),
        "a\\b".into(),
    ] {
        assert_invalid(IconSource::AppFile(path).validate());
    }
    model.large_icon = Some(IconSource::AppFile(String::new()));
    assert_invalid(model.validate());

    let mut action = NotificationAction::new("confirm", "Confirm");
    let false_value = serde_json::to_value(&action).unwrap();
    assert!(false_value.get("authenticationRequired").is_none());
    action.authentication_required = true;
    assert_eq!(
        serde_json::to_value(action).unwrap()["authenticationRequired"],
        true
    );
}

// LU-V2-METRIC-1
#[test]
fn metrics_are_finite_labeled_and_have_a_valid_critical_index() {
    let values = vec![
        MetricValue::Integer {
            value: -12,
            unit: Some("km".into()),
        },
        MetricValue::Decimal {
            value: 12.5,
            unit: Some("km".into()),
        },
        MetricValue::Text("Ready".into()),
        MetricValue::Stopwatch { started_at: 1_000 },
        MetricValue::Countdown { ends_at: 2_000 },
    ];
    for value in values {
        Metric::new("Distance", value).validate().unwrap();
    }

    assert_invalid(
        Metric::new(
            "Distance",
            MetricValue::Decimal {
                value: f64::NAN,
                unit: None,
            },
        )
        .validate(),
    );

    let metric = Metric::new(
        "Steps",
        MetricValue::Integer {
            value: 42,
            unit: None,
        },
    );
    for count in [0, MAX_METRICS + 1] {
        let style = MetricStyle::new(vec![metric.clone(); count]);
        assert_invalid(style.validate());
    }
    assert_invalid(
        MetricStyle::new(vec![metric])
            .with_critical_metric(1)
            .validate(),
    );
}

// LU-V2-METRIC-3
#[test]
fn a_stopwatch_and_a_countdown_metric_are_written_in_the_adapters_names_and_the_earlier_names_are_read()
 {
    let cases = [
        (
            MetricValue::Stopwatch { started_at: 1_000 },
            json!({ "kind": "stopwatch", "value": { "startedAt": 1000 } }),
            json!({ "kind": "stopwatch", "value": { "started_at": 1000 } }),
        ),
        (
            MetricValue::Countdown { ends_at: 2_000 },
            json!({ "kind": "countdown", "value": { "endsAt": 2000 } }),
            json!({ "kind": "countdown", "value": { "ends_at": 2000 } }),
        ),
    ];
    for (value, wire, earlier) in cases {
        assert_eq!(serde_json::to_value(&value).unwrap(), wire);
        assert_eq!(
            serde_json::from_value::<MetricValue>(wire.clone()).unwrap(),
            value
        );
        // What versions up to 0.3.0 wrote is read, and written in the contract's names.
        let read: MetricValue = serde_json::from_value(earlier).unwrap();
        assert_eq!(read, value);
        assert_eq!(serde_json::to_value(&read).unwrap(), wire);
    }

    for refused in [
        json!({ "kind": "stopwatch", "value": { "startedAt": 1, "started_at": 1 } }),
        json!({ "kind": "countdown", "value": { "endsAt": 2, "ends_at": 2 } }),
        json!({ "kind": "stopwatch", "value": { "startedAt": 1, "x": 0 } }),
        json!({ "kind": "stopwatch", "value": { "endsAt": 1 } }),
        json!({ "kind": "countdown", "value": { "startedAt": 2 } }),
        json!({ "kind": "countdown", "value": {} }),
    ] {
        assert!(
            serde_json::from_value::<MetricValue>(refused.clone()).is_err(),
            "{refused}"
        );
    }
}

// LU-V2-METRIC-1, LU-V2-VALID-1
#[test]
fn timer_metric_and_vendor_values_enforce_exact_bounds() {
    timer_presentation(MAX_TIMESTAMP - 1, MAX_TIMESTAMP)
        .validate()
        .unwrap();
    assert_invalid(timer_presentation(0, MAX_TIMESTAMP + 1).validate());
    assert_invalid(timer_presentation(1_000, 1_000).validate());

    for value in [
        MetricValue::Text(String::new()),
        MetricValue::Stopwatch {
            started_at: MAX_TIMESTAMP + 1,
        },
        MetricValue::Countdown {
            ends_at: MAX_TIMESTAMP + 1,
        },
        MetricValue::Decimal {
            value: f64::from(f32::MAX) * 2.0,
            unit: None,
        },
        MetricValue::Integer {
            value: 1,
            unit: Some(String::new()),
        },
    ] {
        assert_invalid(metric(value).validate());
    }
    let valid_metric = metric(MetricValue::Text("x".repeat(64)));
    MetricStyle::new(vec![valid_metric; MAX_METRICS])
        .with_critical_metric((MAX_METRICS - 1) as u8)
        .validate()
        .unwrap();

    let mut vendor = presentation(PresentationStyle::Standard);
    vendor.samsung_now_bar = Some(
        SamsungNowBar::default()
            .with_primary(String::new())
            .with_secondary("Preparing".to_owned()),
    );
    assert_invalid(vendor.validate());
    vendor.samsung_now_bar = Some(
        SamsungNowBar::default()
            .with_primary("Order".to_owned())
            .with_secondary(String::new()),
    );
    assert_invalid(vendor.validate());
}

// LU-V2-VALID-1
#[test]
fn nested_models_reject_unknown_fields_and_enforce_text_limits() {
    let request = v2_start(
        Template::BigText,
        PresentationStyle::BigText(
            BigTextStyle::new("설명".repeat(1_000)).with_summary("요약".to_owned()),
        ),
    );
    request.validate().unwrap();

    let mut too_long = request.clone();
    let Some(AndroidPresentation {
        style: PresentationStyle::BigText(style),
        ..
    }) = too_long.snapshot.presentation.as_mut()
    else {
        unreachable!()
    };
    style.text = "x".repeat(4_001);
    assert_invalid(too_long.validate());

    let mut empty_chip = request.clone();
    empty_chip
        .snapshot
        .presentation
        .as_mut()
        .unwrap()
        .short_critical_text = Some(String::new());
    assert_invalid(empty_chip.validate());

    let mut chip = request;
    chip.snapshot
        .presentation
        .as_mut()
        .unwrap()
        .short_critical_text = Some("12345678".into());
    assert_invalid(chip.validate());

    let mut value =
        serde_json::to_value(v2_start(Template::Standard, PresentationStyle::Standard)).unwrap();
    value["snapshot"]["presentation"]["extra"] = Value::Bool(true);
    assert!(serde_json::from_value::<StartRequest>(value).is_err());
}

// LU-V2-COMPAT-2
#[test]
fn a_presentation_without_the_optional_members_keeps_its_wire_shape() {
    let bare = AndroidPresentation::new(PresentationStyle::Standard);
    bare.validate().unwrap();
    assert_eq!(
        serde_json::to_value(&bare).unwrap(),
        json!({ "style": { "kind": "standard" } })
    );
    assert_eq!(
        serde_json::from_value::<AndroidPresentation>(json!({ "style": { "kind": "standard" } }))
            .unwrap(),
        bare
    );
}

// LU-V2-CHRONO-1
#[test]
fn a_chronometer_runs_beside_every_style_but_the_timer() {
    for style in [
        PresentationStyle::Standard,
        PresentationStyle::BigText(BigTextStyle::new("A longer explanation")),
        PresentationStyle::Progress(valid_progress()),
        PresentationStyle::Metric(MetricStyle::new(vec![metric(MetricValue::Text(
            "42".into(),
        ))])),
    ] {
        let template = v2_start(Template::Standard, style.clone())
            .snapshot
            .template()
            .unwrap();
        let mut request = v2_start(template, style);
        request.snapshot.presentation.as_mut().unwrap().chronometer =
            Some(chronometer(1_000, 2_000, true));
        request.validate().unwrap();
        // The clock does not make the activity a timer.
        assert_eq!(request.snapshot.template().unwrap(), template);
    }

    let mut beside_the_timer = timer_presentation(1_000, 2_000);
    beside_the_timer.chronometer = Some(chronometer(1_000, 2_000, true));
    assert_invalid(beside_the_timer.validate());
}

// LU-V2-CHRONO-1
#[test]
fn a_chronometer_has_the_timers_bounds_and_wire_shape() {
    let mut counting_up = presentation(PresentationStyle::Standard);
    counting_up.chronometer = Some(chronometer(MAX_TIMESTAMP - 1, MAX_TIMESTAMP, false));
    counting_up.validate().unwrap();
    let wire = serde_json::to_value(&counting_up).unwrap();
    assert_eq!(
        wire["chronometer"],
        json!({
            "timer": { "startedAt": MAX_TIMESTAMP - 1, "endsAt": MAX_TIMESTAMP },
            "countsDown": false
        })
    );
    assert_eq!(
        serde_json::from_value::<AndroidPresentation>(wire.clone()).unwrap(),
        counting_up
    );

    for (started_at, ends_at) in [(0, MAX_TIMESTAMP + 1), (1_000, 1_000), (2_000, 1_000)] {
        let mut invalid = presentation(PresentationStyle::Standard);
        invalid.chronometer = Some(chronometer(started_at, ends_at, true));
        assert_invalid(invalid.validate());
    }

    let mut unknown_member = wire;
    unknown_member["chronometer"]["paused"] = Value::Bool(true);
    assert!(serde_json::from_value::<AndroidPresentation>(unknown_member).is_err());
}
