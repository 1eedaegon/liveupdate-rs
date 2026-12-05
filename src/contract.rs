use serde::{Deserialize, Serialize};

/// Notification and promoted-ongoing support observed on the device.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Capabilities {
    /// Whether the Android version can present the requested Live Update shape.
    pub supported: bool,
    /// Whether the application may currently post notifications.
    pub notifications_enabled: bool,
    /// Whether the application may request promoted ongoing notifications.
    pub promotion_enabled: bool,
    /// Fine-grained Android presentation support.
    #[serde(default)]
    pub presentation: PresentationCapabilities,
}

setters! { Capabilities =>
    with_supported(supported: bool),
    with_notifications_enabled(notifications_enabled: bool),
    with_promotion_enabled(promotion_enabled: bool),
    with_presentation(presentation: PresentationCapabilities),
}

impl Capabilities {
    /// Whether a regular notification may be posted, including as a fallback.
    #[must_use]
    pub fn can_post(&self) -> bool {
        self.notifications_enabled
    }

    /// Whether the application can request promoted ongoing presentation.
    #[must_use]
    pub fn can_promote(&self) -> bool {
        self.supported && self.can_post() && self.promotion_enabled
    }
}

/// Fine-grained Android system-presentation support. A member that a reply leaves out is false.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[non_exhaustive]
pub struct PresentationCapabilities {
    /// Standard notification style.
    pub standard: bool,
    /// Expanded BigTextStyle.
    pub big_text: bool,
    /// Up/down chronometer presentation.
    pub timer: bool,
    /// API 36 ProgressStyle.
    pub progress_style: bool,
    /// API 37 MetricStyle.
    pub metric_style: bool,
    /// Notification action buttons.
    pub actions: bool,
    /// Resource and app-private image sources.
    pub images: bool,
    /// Action and dismissal event draining.
    pub events: bool,
    /// Samsung API 37+ Now Bar extras.
    pub samsung_now_bar: bool,
    /// A header clock beside a style.
    pub chronometer: bool,
    /// URLs that the content tap and an action open in the application, and `opened` events.
    pub links: bool,
    /// Another system style in an update of a schema-version-2 activity.
    pub style_change: bool,
    /// `EndPolicy::After`: the last content stays until its time.
    pub delayed_end: bool,
    /// `Placement::Foreground`: a notification a foreground service of the host can hold.
    pub foreground_placement: bool,
    /// A revision that alerts again.
    pub alert: bool,
    /// A public version for the secure lock screen.
    pub public_version: bool,
    /// A small icon, an accent color and a sub text.
    pub branding: bool,
    /// `StartRequest::start_at`: a start that the adapter begins at its time, also while the
    /// application does not run.
    pub scheduled_start: bool,
    /// Whether the adapter may set an exact alarm for a scheduled start now. Without it Android
    /// chooses the moment, some minutes after the time.
    pub exact_start: bool,
    /// Whether a notification carries a watch's Ongoing Activity, its icon on the watch face: on
    /// a watch below Wear OS 7 whose application has `androidx.wear:wear-ongoing`.
    pub wear_ongoing_activity: bool,
    /// `NotificationAction::target`: a tap that Android delivers to a component of the
    /// application.
    pub action_targets: bool,
    /// `AndroidPresentation::local_only`: an activity that a paired device does not get.
    pub local_only: bool,
    /// `LiveUpdatePush.handle`: a data message from the app's server reaches the lifecycle
    /// ([`LiveUpdate::push`](crate::LiveUpdate::push)) while the app does not run.
    pub push: bool,
    /// `LiveUpdatePush.handle` hands a data message's member `liveupdate.layer` to a layer's own
    /// native entry ([`crate::push::LAYER_KEY`]).
    pub push_layer: bool,
    /// The AAR stores a layer's answer `replace` as a `pushed` event; one before it stores nothing
    /// for it, and a layer there answers `update`.
    pub push_replace: bool,
    /// `AndroidPresentation::watch_mirror`: a second notification, not ongoing, that a paired
    /// watch's bridge takes. A phone's.
    pub watch_mirror: bool,
}

setters! { PresentationCapabilities =>
    with_standard(standard: bool),
    with_big_text(big_text: bool),
    with_timer(timer: bool),
    with_progress_style(progress_style: bool),
    with_metric_style(metric_style: bool),
    with_actions(actions: bool),
    with_images(images: bool),
    with_events(events: bool),
    with_samsung_now_bar(samsung_now_bar: bool),
    with_chronometer(chronometer: bool),
    with_links(links: bool),
    with_style_change(style_change: bool),
    with_delayed_end(delayed_end: bool),
    with_foreground_placement(foreground_placement: bool),
    with_alert(alert: bool),
    with_public_version(public_version: bool),
    with_branding(branding: bool),
    with_scheduled_start(scheduled_start: bool),
    with_exact_start(exact_start: bool),
    with_wear_ongoing_activity(wear_ongoing_activity: bool),
    with_action_targets(action_targets: bool),
    with_local_only(local_only: bool),
    with_push(push: bool),
    with_push_layer(push_layer: bool),
    with_push_replace(push_replace: bool),
    with_watch_mirror(watch_mirror: bool),
}

/// What to do when the system cannot promote an ongoing notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum Fallback {
    /// Return an unsupported-feature error without posting a notification.
    None,
    /// Post a regular ongoing notification using the same system template.
    Notification,
}

/// How much notification content the system may reveal on a secure lock screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum Visibility {
    /// The adapter cannot prove what Android revealed to the user.
    Unknown,
    /// Reveal the full notification content.
    Public,
    /// Hide sensitive content until the device is unlocked.
    Private,
    /// Hide the notification entirely on a secure lock screen.
    Secret,
}

/// The promotion state observed after posting an ongoing notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum PromotionState {
    /// The system reports that the notification is promoted.
    Promoted,
    /// The system accepted the notification without promoting it.
    NotPromoted,
    /// Promotion does not apply to this Android version or request.
    NotApplicable,
    /// A newer platform returned a state this crate does not yet recognize.
    #[serde(other)]
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // LU-CAP-1
    #[test]
    fn posting_needs_notifications_and_promotion_needs_all_three() {
        for supported in [false, true] {
            for notifications_enabled in [false, true] {
                for promotion_enabled in [false, true] {
                    let capabilities = Capabilities {
                        supported,
                        notifications_enabled,
                        promotion_enabled,
                        presentation: PresentationCapabilities::default(),
                    };
                    assert_eq!(capabilities.can_post(), notifications_enabled);
                    assert_eq!(
                        capabilities.can_promote(),
                        supported && notifications_enabled && promotion_enabled
                    );
                }
            }
        }
    }

    // LU-CAP-5
    #[test]
    fn promotion_states_read_unknown_names_as_unknown() {
        for (name, state) in [
            ("promoted", PromotionState::Promoted),
            ("notPromoted", PromotionState::NotPromoted),
            ("notApplicable", PromotionState::NotApplicable),
            ("unknown", PromotionState::Unknown),
            ("demoted", PromotionState::Unknown),
        ] {
            assert_eq!(
                serde_json::from_value::<PromotionState>(json!(name)).unwrap(),
                state
            );
        }
        assert_eq!(
            serde_json::to_value(Visibility::Unknown).unwrap(),
            json!("unknown")
        );
        assert!(serde_json::from_value::<Visibility>(json!("hidden")).is_err());
        assert!(serde_json::from_value::<Fallback>(json!("silent")).is_err());
    }
}
