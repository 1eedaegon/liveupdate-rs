//! One delivery from start to end. `run_delivery` works with any `Driver`, so tests can pass a fake
//! one; on Android, `on_android` hands it the client of the companion AAR.

#![deny(clippy::unwrap_used, clippy::expect_used)]

use liveupdate::{
    AndroidPresentation, Driver, EndPolicy, Fallback, IconSource, LiveUpdate, NotificationAction,
    PresentationStyle, ProgressPoint, ProgressSegment, ProgressStyle, Result, SamsungNowBar,
    SemanticStyle, Snapshot, StartRequest, Visibility,
};

/// Each value is built on its constructor, which takes what is required, and its `with_` setters: a
/// member that a later version adds is then left as it is by default.
fn delivery_progress(progress: u32, icon: &IconSource) -> ProgressStyle {
    let segments = vec![
        ProgressSegment::new(25)
            .with_id(1)
            .with_color(0xff21_96f3)
            .with_semantic_style(SemanticStyle::Info),
        ProgressSegment::new(75)
            .with_id(2)
            .with_color(0xff4c_af50)
            .with_semantic_style(SemanticStyle::Safe),
    ];
    ProgressStyle::new(progress, segments)
        .with_points(vec![
            ProgressPoint::new(25)
                .with_id(10)
                .with_color(0xffff_a000)
                .with_semantic_style(SemanticStyle::Caution),
        ])
        .with_start_icon(icon.clone())
        .with_end_icon(icon.clone())
        .with_tracker_icon(icon.clone())
}

/// Schema-v2 content for Android's rich progress presentation.
fn delivery_snapshot(revision: u64, progress: u32, status: &str) -> Snapshot {
    let icon = IconSource::Resource("liveupdate_status".into());
    let style = PresentationStyle::Progress(delivery_progress(progress, &icon));
    Snapshot::new(revision, "Mochi's snack delivery", status).with_presentation(
        AndroidPresentation::new(style)
            .with_short_critical_text(format!("{progress}%"))
            .with_large_icon(icon.clone())
            .with_actions(vec![
                NotificationAction::new("track", "Track").with_icon(icon),
            ])
            .with_samsung_now_bar(
                SamsungNowBar::default()
                    .with_primary("Mochi delivery".to_owned())
                    .with_secondary(status.to_owned()),
            ),
    )
}

/// Starts, updates and ends one delivery.
pub fn run_delivery<D: Driver>(updates: &LiveUpdate<D>) -> Result<()> {
    if !updates.capabilities()?.can_post() {
        return Ok(()); // Ask for the notification permission first.
    }
    let activity = updates.start(StartRequest::new(
        "delivery:order-123",
        Fallback::Notification,
        Visibility::Private,
        delivery_snapshot(0, 10, "Preparing"),
    ))?;

    updates.update(&activity.id, delivery_snapshot(1, 65, "On the way"))?;

    updates.end(&activity.id, EndPolicy::Immediate)?;
    Ok(())
}

/// Call this once the Android runtime has initialized `ndk-context`, and keep the client in
/// application state.
#[cfg(target_os = "android")]
pub fn on_android() -> Result<()> {
    run_delivery(&LiveUpdate::android()?)
}
