use crate::{Error, MAX_TIMESTAMP, Result, Template, Timer};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Maximum number of actions on one notification.
pub const MAX_ACTIONS: usize = 3;
/// Maximum number of metrics in Android's expanded metric style.
pub const MAX_METRICS: usize = 3;
/// Maximum number of progress segments or points.
pub const MAX_PROGRESS_ELEMENTS: usize = 32;

const MAX_BIG_TEXT: usize = 4_000;
const MAX_ACTION_ID: usize = 64;
const MAX_ACTION_TITLE: usize = 64;
const MAX_ICON_PATH: usize = 240;
const MAX_RESOURCE_NAME: usize = 120;
const MAX_METRIC_LABEL: usize = 10;
const MAX_METRIC_UNIT: usize = 8;
const MAX_METRIC_TEXT: usize = 64;
const MAX_CHIP_TEXT: usize = 7;
const MAX_SAMSUNG_PRIMARY: usize = 120;
const MAX_SAMSUNG_SECONDARY: usize = 240;
const MAX_URL: usize = 2_048;
const MAX_SUB_TEXT: usize = 64;
const MAX_COMPONENT: usize = 256;
const MAX_INTENT_ACTION: usize = 256;
/// Schemes a link may not have: none of them names a screen of the application.
const REFUSED_SCHEMES: [&str; 6] = [
    "intent",
    "content",
    "file",
    "javascript",
    "data",
    "android-app",
];

/// Android semantic color intent used by API 37 system styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum SemanticStyle {
    /// No semantic color intent.
    Unspecified,
    /// Informational content.
    Info,
    /// A safe or successful state.
    Safe,
    /// A state that needs caution.
    Caution,
    /// A dangerous or failed state.
    Danger,
}

/// An icon the Android adapter may resolve without external storage access.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "camelCase",
    deny_unknown_fields
)]
#[non_exhaustive]
pub enum IconSource {
    /// A drawable or mipmap resource name in the host application.
    #[non_exhaustive]
    Resource(String),
    /// A relative path below the host application's private files directory.
    #[non_exhaustive]
    AppFile(String),
}

impl IconSource {
    /// The drawable or mipmap resource `name` of the host application.
    #[must_use]
    pub fn resource(name: impl Into<String>) -> Self {
        Self::Resource(name.into())
    }

    /// The file at `path`, relative to the host application's private files directory.
    #[must_use]
    pub fn app_file(path: impl Into<String>) -> Self {
        Self::AppFile(path.into())
    }

    /// Checks that the resource name or app-private relative path is safe and bounded.
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Resource(name) if valid_resource_name(name) => Ok(()),
            Self::AppFile(path) if valid_app_file(path) => Ok(()),
            _ => Err(Error::invalid()),
        }
    }
}

/// One action button delivered back as an [`crate::ActivityEvent`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct NotificationAction {
    /// Stable caller-owned action identifier.
    pub id: String,
    /// System-rendered action label.
    pub title: String,
    /// Optional action icon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<IconSource>,
    /// Whether the person must unlock the device before the action is taken. Android asks from
    /// version 12 (API 31). On an older version nothing asks, and the AAR drops a tap of the
    /// action while the device is locked.
    #[serde(default, skip_serializing_if = "is_false")]
    pub authentication_required: bool,
    /// URL the action opens in the application, instead of queuing an event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_url: Option<String>,
    /// A component of the application that Android delivers the tap to, instead of queuing an
    /// event, where the adapter offers it (`PresentationCapabilities::action_targets`); never
    /// beside `open_url`. The component takes the tap with `LiveUpdateActions.take`, which records
    /// it as an [`crate::EventKind::Handled`] event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<ActionTarget>,
}

setters! { NotificationAction =>
    with_id(id: String),
    with_title(title: String),
    with_icon(icon: Option<IconSource>),
    with_authentication_required(authentication_required: bool),
    with_open_url(open_url: Option<String>),
    with_target(target: Option<ActionTarget>),
}

impl NotificationAction {
    /// An action that queues an event, without an icon, a link, a target or authentication.
    #[must_use]
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: None,
            authentication_required: false,
            open_url: None,
            target: None,
        }
    }

    fn validate(&self) -> Result<()> {
        if !valid_identifier(&self.id, MAX_ACTION_ID)
            || !crate::model::valid_text(&self.title, MAX_ACTION_TITLE)
            || !valid_optional_url(self.open_url.as_deref())
            || (self.open_url.is_some() && self.target.is_some())
            || !self.target.as_ref().is_none_or(ActionTarget::valid)
        {
            return Err(Error::invalid());
        }
        validate_optional_icon(self.icon.as_ref())
    }
}

/// What kind of component of the application an action's target is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum TargetKind {
    /// A service, which runs already or which Android lets the application start.
    Service,
    /// A service that Android starts in the foreground: it must call `startForeground` within a
    /// few seconds.
    ForegroundService,
    /// A broadcast receiver.
    Broadcast,
}

/// A component of the application that Android delivers an action's tap to, by its class name in
/// any Java package; with an intent action, when one component tells its targets apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct ActionTarget {
    /// The kind of component.
    pub kind: TargetKind,
    /// The component's class name, two or more Java identifiers joined by dots.
    pub component: String,
    /// The intent's action, printable ASCII without spaces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
}

setters! { ActionTarget =>
    with_kind(kind: TargetKind),
    with_component(component: String),
    with_action(action: Option<String>),
}

impl ActionTarget {
    /// The component of `kind` named `component`, without an intent action.
    #[must_use]
    pub fn new(kind: TargetKind, component: impl Into<String>) -> Self {
        Self {
            kind,
            component: component.into(),
            action: None,
        }
    }

    fn valid(&self) -> bool {
        valid_component(&self.component) && self.action.as_deref().is_none_or(valid_intent_action)
    }
}

/// Two or more ASCII Java identifiers joined by dots, at most [`MAX_COMPONENT`] characters. Java
/// allows other letters too, but Rust and Java do not agree on which: the AAR checks the same.
fn valid_component(value: &str) -> bool {
    let mut segments = value.split('.');
    value.len() <= MAX_COMPONENT
        && value.contains('.')
        && segments.all(|segment| {
            let mut characters = segment.bytes();
            characters
                .next()
                .is_some_and(|first| first.is_ascii_alphabetic() || matches!(first, b'_' | b'$'))
                && characters.all(|character| {
                    character.is_ascii_alphanumeric() || matches!(character, b'_' | b'$')
                })
        })
}

/// Printable ASCII without spaces, at most [`MAX_INTENT_ACTION`] characters.
fn valid_intent_action(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_INTENT_ACTION
        && value.bytes().all(|byte| (0x21..=0x7e).contains(&byte))
}

/// Optional BigTextStyle details.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct BigTextStyle {
    /// Expanded notification text.
    pub text: String,
    /// Optional summary below the expanded text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

setters! { BigTextStyle =>
    with_text(text: String),
    with_summary(summary: Option<String>),
}

impl BigTextStyle {
    /// The expanded text, without a summary.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            summary: None,
        }
    }

    fn validate(&self) -> Result<()> {
        if !crate::model::valid_text(&self.text, MAX_BIG_TEXT)
            || !valid_optional_text(self.summary.as_deref(), 240)
        {
            return Err(Error::invalid());
        }
        Ok(())
    }
}

/// A colored part of a rich progress track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct ProgressSegment {
    /// Positive relative length.
    pub length: u32,
    /// Stable identity across updates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// Optional ARGB color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,
    /// Optional API 37 semantic styling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub semantic_style: Option<SemanticStyle>,
}

setters! { ProgressSegment =>
    with_length(length: u32),
    with_id(id: Option<u32>),
    with_color(color: Option<u32>),
    with_semantic_style(semantic_style: Option<SemanticStyle>),
}

impl ProgressSegment {
    /// A segment of `length`, without an id and in the system's color.
    #[must_use]
    pub fn new(length: u32) -> Self {
        Self {
            length,
            id: None,
            color: None,
            semantic_style: None,
        }
    }
}

/// A colored marker on a rich progress track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct ProgressPoint {
    /// Positive position in segment units.
    pub position: u32,
    /// Stable identity across updates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// Optional ARGB color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<u32>,
    /// Optional API 37 semantic styling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub semantic_style: Option<SemanticStyle>,
}

setters! { ProgressPoint =>
    with_position(position: u32),
    with_id(id: Option<u32>),
    with_color(color: Option<u32>),
    with_semantic_style(semantic_style: Option<SemanticStyle>),
}

impl ProgressPoint {
    /// A point at `position`, without an id and in the system's color.
    #[must_use]
    pub fn new(position: u32) -> Self {
        Self {
            position,
            id: None,
            color: None,
            semantic_style: None,
        }
    }
}

/// Android's rich progress system style.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct ProgressStyle {
    /// Current progress in the same units as the segments.
    pub progress: u32,
    /// Whether progress is not currently known.
    #[serde(default, skip_serializing_if = "is_false")]
    pub indeterminate: bool,
    /// Whether Android shows what is ahead of the progress fainter. Without it every segment is
    /// shown in full, and only a tracker icon shows where the progress is.
    #[serde(default, skip_serializing_if = "is_false")]
    pub styled_by_progress: bool,
    /// Background track segments.
    pub segments: Vec<ProgressSegment>,
    /// Markers placed on the track.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<ProgressPoint>,
    /// Optional icon at the beginning of the track.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_icon: Option<IconSource>,
    /// Optional icon at the end of the track.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_icon: Option<IconSource>,
    /// Optional icon tracking current progress.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracker_icon: Option<IconSource>,
}

setters! { ProgressStyle =>
    with_progress(progress: u32),
    with_indeterminate(indeterminate: bool),
    with_styled_by_progress(styled_by_progress: bool),
    with_segments(segments: Vec<ProgressSegment>),
    with_points(points: Vec<ProgressPoint>),
    with_start_icon(start_icon: Option<IconSource>),
    with_end_icon(end_icon: Option<IconSource>),
    with_tracker_icon(tracker_icon: Option<IconSource>),
}

impl ProgressStyle {
    /// A track of `segments` at `progress`, styled by its progress as Android's own default is,
    /// without points and icons, to build on.
    #[must_use]
    pub fn new(progress: u32, segments: Vec<ProgressSegment>) -> Self {
        Self {
            progress,
            indeterminate: false,
            styled_by_progress: true,
            segments,
            points: Vec::new(),
            start_icon: None,
            end_icon: None,
            tracker_icon: None,
        }
    }

    /// Validates bounds and relationships required by Android ProgressStyle.
    pub fn validate(&self) -> Result<()> {
        let maximum = self.validate_segments()?;
        self.validate_points(maximum)?;
        if self.progress as u64 > maximum {
            return Err(Error::invalid());
        }
        for icon in [
            self.start_icon.as_ref(),
            self.end_icon.as_ref(),
            self.tracker_icon.as_ref(),
        ] {
            validate_optional_icon(icon)?;
        }
        Ok(())
    }

    fn validate_segments(&self) -> Result<u64> {
        if self.segments.is_empty() || self.segments.len() > MAX_PROGRESS_ELEMENTS {
            return Err(Error::invalid());
        }
        let mut ids = BTreeSet::new();
        let mut maximum = 0_u64;
        for segment in &self.segments {
            if segment.length == 0 || !insert_optional_id(&mut ids, segment.id) {
                return Err(Error::invalid());
            }
            maximum = maximum
                .checked_add(u64::from(segment.length))
                .ok_or_else(Error::invalid)?;
        }
        if maximum > i32::MAX as u64 {
            return Err(Error::invalid());
        }
        Ok(maximum)
    }

    fn validate_points(&self, maximum: u64) -> Result<()> {
        if self.points.len() > MAX_PROGRESS_ELEMENTS {
            return Err(Error::invalid());
        }
        let mut ids = BTreeSet::new();
        let mut previous = 0;
        for point in &self.points {
            let position = u64::from(point.position);
            if position == 0
                || position > maximum
                || position <= previous
                || !insert_optional_id(&mut ids, point.id)
            {
                return Err(Error::invalid());
            }
            previous = position;
        }
        Ok(())
    }
}

/// Chronometer details for a timer presentation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct TimerStyle {
    /// Timer interval.
    pub timer: Timer,
    /// Count down to the end; otherwise count up from the start.
    pub counts_down: bool,
}

setters! { TimerStyle =>
    with_timer(timer: Timer),
    with_counts_down(counts_down: bool),
}

impl TimerStyle {
    /// A clock that counts down to the end of `timer`, or up from its start.
    #[must_use]
    pub fn new(timer: Timer, counts_down: bool) -> Self {
        Self { timer, counts_down }
    }

    fn validate(&self) -> Result<()> {
        if self.timer.ends_at > MAX_TIMESTAMP || self.timer.ends_at <= self.timer.started_at {
            return Err(Error::invalid());
        }
        Ok(())
    }
}

/// A value Android can render in MetricStyle on API 37 and later.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "camelCase",
    deny_unknown_fields
)]
#[non_exhaustive]
pub enum MetricValue {
    /// Integer value with an optional short unit.
    #[non_exhaustive]
    Integer {
        /// Value shown by Android.
        value: i32,
        /// Optional unit.
        #[serde(skip_serializing_if = "Option::is_none")]
        unit: Option<String>,
    },
    /// Decimal value with an optional short unit.
    #[non_exhaustive]
    Decimal {
        /// Finite value representable as an Android float.
        value: f64,
        /// Optional unit.
        #[serde(skip_serializing_if = "Option::is_none")]
        unit: Option<String>,
    },
    /// Fixed short text.
    #[non_exhaustive]
    Text(String),
    /// Running stopwatch from a Unix timestamp in milliseconds.
    #[non_exhaustive]
    Stopwatch {
        /// Stopwatch start. Versions up to 0.3.0 wrote `started_at`, which the adapter refused:
        /// it is still read.
        #[serde(rename = "startedAt", alias = "started_at")]
        started_at: u64,
    },
    /// Running countdown to a Unix timestamp in milliseconds.
    #[non_exhaustive]
    Countdown {
        /// Countdown end. Versions up to 0.3.0 wrote `ends_at`, which the adapter refused: it is
        /// still read.
        #[serde(rename = "endsAt", alias = "ends_at")]
        ends_at: u64,
    },
}

impl MetricValue {
    /// An integer `value`, with a short `unit` or none.
    #[must_use]
    pub fn integer(value: i32, unit: Option<String>) -> Self {
        Self::Integer { value, unit }
    }

    /// A decimal `value`, with a short `unit` or none.
    #[must_use]
    pub fn decimal(value: f64, unit: Option<String>) -> Self {
        Self::Decimal { value, unit }
    }

    /// A fixed short `text`.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(text.into())
    }

    /// A stopwatch that runs from `started_at`, in Unix milliseconds.
    #[must_use]
    pub fn stopwatch(started_at: u64) -> Self {
        Self::Stopwatch { started_at }
    }

    /// A countdown that runs to `ends_at`, in Unix milliseconds.
    #[must_use]
    pub fn countdown(ends_at: u64) -> Self {
        Self::Countdown { ends_at }
    }

    fn validate(&self) -> Result<()> {
        match self {
            Self::Integer { unit, .. } => validate_unit(unit.as_deref()),
            Self::Decimal { value, unit } => {
                if !value.is_finite() || !(*value as f32).is_finite() {
                    return Err(Error::invalid());
                }
                validate_unit(unit.as_deref())
            }
            Self::Text(text) if crate::model::valid_text(text, MAX_METRIC_TEXT) => Ok(()),
            Self::Stopwatch { started_at } if *started_at <= MAX_TIMESTAMP => Ok(()),
            Self::Countdown { ends_at } if *ends_at <= MAX_TIMESTAMP => Ok(()),
            _ => Err(Error::invalid()),
        }
    }
}

/// One labeled metric.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct Metric {
    /// Short metric label.
    pub label: String,
    /// Typed metric value.
    pub value: MetricValue,
    /// Optional semantic styling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub semantic_style: Option<SemanticStyle>,
}

setters! { Metric =>
    with_label(label: String),
    with_value(value: MetricValue),
    with_semantic_style(semantic_style: Option<SemanticStyle>),
}

impl Metric {
    /// A labeled value without semantic styling.
    #[must_use]
    pub fn new(label: impl Into<String>, value: MetricValue) -> Self {
        Self {
            label: label.into(),
            value,
            semantic_style: None,
        }
    }

    /// Validates the label and typed value.
    pub fn validate(&self) -> Result<()> {
        if !crate::model::valid_text(&self.label, MAX_METRIC_LABEL) {
            return Err(Error::invalid());
        }
        self.value.validate()
    }
}

/// Android's API 37 metric system style.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct MetricStyle {
    /// One to three metrics.
    pub metrics: Vec<Metric>,
    /// Optional zero-based critical metric used by compact surfaces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub critical_metric: Option<u8>,
}

setters! { MetricStyle =>
    with_metrics(metrics: Vec<Metric>),
    with_critical_metric(critical_metric: Option<u8>),
}

impl MetricStyle {
    /// The metrics, none of them critical.
    #[must_use]
    pub fn new(metrics: Vec<Metric>) -> Self {
        Self {
            metrics,
            critical_metric: None,
        }
    }

    /// Validates count, values, and the optional critical index.
    pub fn validate(&self) -> Result<()> {
        if self.metrics.is_empty()
            || self.metrics.len() > MAX_METRICS
            || self
                .critical_metric
                .is_some_and(|index| usize::from(index) >= self.metrics.len())
        {
            return Err(Error::invalid());
        }
        self.metrics.iter().try_for_each(Metric::validate)
    }
}

/// One Android system presentation style.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "camelCase",
    deny_unknown_fields
)]
#[non_exhaustive]
pub enum PresentationStyle {
    /// Android's standard notification template.
    Standard,
    /// Expanded long text.
    #[non_exhaustive]
    BigText(BigTextStyle),
    /// Rich progress track.
    #[non_exhaustive]
    Progress(ProgressStyle),
    /// Up or down chronometer.
    #[non_exhaustive]
    Timer(TimerStyle),
    /// Up to three live metrics.
    #[non_exhaustive]
    Metric(MetricStyle),
}

impl PresentationStyle {
    /// Expanded long text.
    #[must_use]
    pub fn big_text(style: BigTextStyle) -> Self {
        Self::BigText(style)
    }

    /// A rich progress track.
    #[must_use]
    pub fn progress(style: ProgressStyle) -> Self {
        Self::Progress(style)
    }

    /// An up or down chronometer.
    #[must_use]
    pub fn timer(style: TimerStyle) -> Self {
        Self::Timer(style)
    }

    /// Up to three live metrics.
    #[must_use]
    pub fn metric(style: MetricStyle) -> Self {
        Self::Metric(style)
    }

    fn validate(&self) -> Result<()> {
        match self {
            Self::Standard => Ok(()),
            Self::BigText(style) => style.validate(),
            Self::Progress(style) => style.validate(),
            Self::Timer(style) => style.validate(),
            Self::Metric(style) => style.validate(),
        }
    }

    pub(crate) fn template(&self) -> Template {
        match self {
            Self::Standard => Template::Standard,
            Self::BigText(_) => Template::BigText,
            Self::Progress(_) => Template::Progress,
            Self::Timer(_) => Template::Timer,
            Self::Metric(_) => Template::Metric,
        }
    }
}

/// Explicit Samsung Now Bar text mapping. `SamsungNowBar::default()` takes the title and the status.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct SamsungNowBar {
    /// Optional first line; title is used when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<String>,
    /// Optional second line; status is used when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary: Option<String>,
}

setters! { SamsungNowBar =>
    with_primary(primary: Option<String>),
    with_secondary(secondary: Option<String>),
}

impl SamsungNowBar {
    fn validate(&self) -> Result<()> {
        if !valid_optional_text(self.primary.as_deref(), MAX_SAMSUNG_PRIMARY)
            || !valid_optional_text(self.secondary.as_deref(), MAX_SAMSUNG_SECONDARY)
        {
            return Err(Error::invalid());
        }
        Ok(())
    }
}

/// What a secure lock screen shows instead of a private activity's content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct PublicVersion {
    /// Title, limited to 120 Unicode scalar values.
    pub title: String,
    /// Status, limited to 240 Unicode scalar values.
    pub status: String,
}

setters! { PublicVersion =>
    with_title(title: String),
    with_status(status: String),
}

impl PublicVersion {
    /// What a secure lock screen shows.
    #[must_use]
    pub fn new(title: impl Into<String>, status: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            status: status.into(),
        }
    }

    fn validate(&self) -> Result<()> {
        if !crate::model::valid_text(&self.title, 120)
            || !crate::model::valid_text(&self.status, 240)
        {
            return Err(Error::invalid());
        }
        Ok(())
    }
}

/// Resolved Android presentation attached to a schema-v2 snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct AndroidPresentation {
    /// System style and its typed data.
    pub style: PresentationStyle,
    /// Optional text for the promoted status chip.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_critical_text: Option<String>,
    /// Optional large icon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub large_icon: Option<IconSource>,
    /// Up to three action buttons.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<NotificationAction>,
    /// Optional closed Samsung Now Bar mapping.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub samsung_now_bar: Option<SamsungNowBar>,
    /// Optional clock in the notification's header, beside any style but
    /// [`PresentationStyle::Timer`], which is that clock alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chronometer: Option<TimerStyle>,
    /// URL the content tap opens in the application; the launch activity when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_url: Option<String>,
    /// Whether this revision may alert again; every other one updates silently.
    #[serde(default, skip_serializing_if = "is_false")]
    pub alert: bool,
    /// What a secure lock screen shows of a private activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_version: Option<PublicVersion>,
    /// Small icon, a resource of the application; the AAR's own icon when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub small_icon: Option<IconSource>,
    /// Optional ARGB accent color of the icon and the header.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<u32>,
    /// Optional third text of the header.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_text: Option<String>,
    /// Whether the activity carries a watch's Ongoing Activity where the adapter offers one
    /// (`PresentationCapabilities::wear_ongoing_activity`). True unless a presentation says
    /// otherwise, and then left out of the JSON.
    #[serde(default = "carried", skip_serializing_if = "is_true")]
    pub wear_ongoing_activity: bool,
    /// Whether the activity stays on the device it is posted on, where the adapter offers it
    /// (`PresentationCapabilities::local_only`): a paired watch does not get the notification of a
    /// phone, nor a phone that of a watch. False unless a presentation says so, and then left out
    /// of the JSON.
    #[serde(default, skip_serializing_if = "is_false")]
    pub local_only: bool,
    /// Whether a second notification of the activity, the mirror, shows it on a paired watch, where
    /// the adapter offers it (`PresentationCapabilities::watch_mirror`). A watch's bridge leaves an
    /// ongoing notification out, and a Live Update is one: the mirror is not ongoing. The phone
    /// lists it too, quietly. False unless a presentation says so, and then left out of the JSON;
    /// not beside `local_only`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub watch_mirror: bool,
}

setters! { AndroidPresentation =>
    with_style(style: PresentationStyle),
    with_short_critical_text(short_critical_text: Option<String>),
    with_large_icon(large_icon: Option<IconSource>),
    with_actions(actions: Vec<NotificationAction>),
    with_samsung_now_bar(samsung_now_bar: Option<SamsungNowBar>),
    with_chronometer(chronometer: Option<TimerStyle>),
    with_open_url(open_url: Option<String>),
    with_alert(alert: bool),
    with_public_version(public_version: Option<PublicVersion>),
    with_small_icon(small_icon: Option<IconSource>),
    with_accent_color(accent_color: Option<u32>),
    with_sub_text(sub_text: Option<String>),
    with_wear_ongoing_activity(wear_ongoing_activity: bool),
    with_local_only(local_only: bool),
    with_watch_mirror(watch_mirror: bool),
}

impl AndroidPresentation {
    /// A presentation of `style` with none of the optional members, to build on with its setters:
    /// `AndroidPresentation::new(style).with_large_icon(icon)`. It
    /// carries a watch's Ongoing Activity, as every presentation that does not turn it off.
    #[must_use]
    pub fn new(style: PresentationStyle) -> Self {
        Self {
            style,
            short_critical_text: None,
            large_icon: None,
            actions: Vec::new(),
            samsung_now_bar: None,
            chronometer: None,
            open_url: None,
            alert: false,
            public_version: None,
            small_icon: None,
            accent_color: None,
            sub_text: None,
            wear_ongoing_activity: true,
            local_only: false,
            watch_mirror: false,
        }
    }

    /// Validates the complete resolved Android presentation.
    pub fn validate(&self) -> Result<()> {
        self.style.validate()?;
        self.validate_chronometer()?;
        self.validate_actions()?;
        if !valid_optional_text(self.short_critical_text.as_deref(), MAX_CHIP_TEXT) {
            return Err(Error::invalid());
        }
        validate_optional_icon(self.large_icon.as_ref())?;
        if let Some(samsung) = &self.samsung_now_bar {
            samsung.validate()?;
        }
        self.validate_extensions()
    }

    fn validate_extensions(&self) -> Result<()> {
        if !valid_optional_url(self.open_url.as_deref())
            || !valid_optional_text(self.sub_text.as_deref(), MAX_SUB_TEXT)
            // A small icon is drawn from a resource: Android tints its shape.
            || matches!(self.small_icon, Some(IconSource::AppFile(_)))
            // One keeps the activity off a paired device, the other sends it there.
            || (self.local_only && self.watch_mirror)
        {
            return Err(Error::invalid());
        }
        validate_optional_icon(self.small_icon.as_ref())?;
        self.public_version
            .as_ref()
            .map_or(Ok(()), PublicVersion::validate)
    }

    fn validate_chronometer(&self) -> Result<()> {
        let Some(chronometer) = &self.chronometer else {
            return Ok(());
        };
        if matches!(self.style, PresentationStyle::Timer(_)) {
            return Err(Error::invalid());
        }
        chronometer.validate()
    }

    fn validate_actions(&self) -> Result<()> {
        if self.actions.len() > MAX_ACTIONS {
            return Err(Error::invalid());
        }
        let mut ids = BTreeSet::new();
        for action in &self.actions {
            action.validate()?;
            if !ids.insert(action.id.as_str()) {
                return Err(Error::invalid());
            }
        }
        Ok(())
    }

    pub(crate) fn template(&self) -> Template {
        self.style.template()
    }
}

fn validate_optional_icon(icon: Option<&IconSource>) -> Result<()> {
    icon.map_or(Ok(()), IconSource::validate)
}

fn validate_unit(unit: Option<&str>) -> Result<()> {
    if valid_optional_text(unit, MAX_METRIC_UNIT) {
        Ok(())
    } else {
        Err(Error::invalid())
    }
}

fn valid_optional_text(value: Option<&str>, maximum: usize) -> bool {
    value.is_none_or(|text| crate::model::valid_text(text, maximum))
}

fn valid_optional_url(value: Option<&str>) -> bool {
    value.is_none_or(valid_url)
}

/// An absolute URL of printable ASCII with a lowercase scheme that is not refused.
fn valid_url(value: &str) -> bool {
    let Some((scheme, rest)) = value.split_once(':') else {
        return false;
    };
    let mut characters = scheme.chars();
    let lowercase_scheme = characters
        .next()
        .is_some_and(|first| first.is_ascii_lowercase())
        && characters.all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || matches!(character, '+' | '.' | '-')
        });
    lowercase_scheme
        && !rest.is_empty()
        && value.len() <= MAX_URL
        && value.bytes().all(|byte| (0x21..=0x7e).contains(&byte))
        && !REFUSED_SCHEMES.contains(&scheme)
}

fn valid_identifier(value: &str, maximum: usize) -> bool {
    let mut characters = value.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    value.chars().count() <= maximum
        && first.is_ascii_alphanumeric()
        && characters.all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | ':' | '-')
        })
}

fn valid_resource_name(value: &str) -> bool {
    let mut characters = value.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    value.len() <= MAX_RESOURCE_NAME
        && first.is_ascii_lowercase()
        && characters.all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        })
}

fn valid_app_file(value: &str) -> bool {
    if value.is_empty()
        || value.len() > MAX_ICON_PATH
        || value.starts_with('/')
        || value.contains('\\')
    {
        return false;
    }
    value.split('/').all(|segment| {
        !segment.is_empty()
            && !matches!(segment, "." | "..")
            && segment.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
            })
    })
}

fn insert_optional_id(ids: &mut BTreeSet<u32>, id: Option<u32>) -> bool {
    id.is_none_or(|value| value <= i32::MAX as u32 && ids.insert(value))
}

fn is_false(value: &bool) -> bool {
    !value
}

fn is_true(value: &bool) -> bool {
    *value
}

/// What a presentation without the member says of the Ongoing Activity.
fn carried() -> bool {
    true
}
