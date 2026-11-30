//! Android Live Updates from Rust: promoted ongoing notifications with the status bar chip,
//! `ProgressStyle` (Android 16), `MetricStyle` (Android 17), timers, actions, the lock screen,
//! Samsung's Now Bar and a Wear OS Ongoing Activity. Rust-first contracts and lifecycle
//! primitives, with a small Kotlin AAR for the framework.
//!
//! Android framework integration is provided by a narrow managed adapter because
//! notification framework types and components are Java/Kotlin APIs. The stable
//! contract and lifecycle remain in Rust.
//!
//! Platform selection belongs to callers that combine this Android core with
//! other backends, so the core does not expose a backend discriminator.
//!
//! A later minor version may add members to the structs, variants to the enums and fields to the
//! variants that have named fields. None of them breaks code that builds its values on the constructors
//! ([`StartRequest::new`], [`Snapshot::new`], [`AndroidPresentation::new`], those of the styles and
//! those of the variants, such as [`EndPolicy::after`]) and the `with_*` setters, matches the enums
//! with a `_` arm and a variant with named fields with `..`: the structs, the enums and those
//! variants are `#[non_exhaustive]`. A newtype variant, such as `PresentationStyle::Progress(style)`,
//! is built and matched as it is.
//!
//! ```compile_fail
//! use liveupdate::Backend;
//! ```

// A value that is not there is an error to answer, and no reason to end the host's process. Tests may
// unwrap: a test that panics has failed.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

/// `with_<member>` for each listed public member of a struct, so that code outside the crate builds
/// the struct, which is `#[non_exhaustive]`, on its constructor or its default. A setter takes what
/// converts into the member, and an integer as it is: `impl Into<u64>` takes no bare literal, since
/// every narrower integer converts into it too. An optional member's setter takes the same and sets
/// `Some` of it. Doc lines before an entry are added to its setter's documentation.
macro_rules! setters {
    ($type:ident => $($(#[doc = $doc:literal])* $setter:ident($member:ident: $($value:tt)+)),+ $(,)?) => {
        impl $type {
            $(setters!(@setter [$($doc)*] $setter $member $($value)+);)+
        }
    };
    (@setter $docs:tt $setter:ident $member:ident Option<u8>) => { setters!(@some $docs $setter $member: u8 => Some($member)); };
    (@setter $docs:tt $setter:ident $member:ident Option<u32>) => { setters!(@some $docs $setter $member: u32 => Some($member)); };
    (@setter $docs:tt $setter:ident $member:ident Option<u64>) => { setters!(@some $docs $setter $member: u64 => Some($member)); };
    (@setter $docs:tt $setter:ident $member:ident Option<$inner:ident>) => {
        setters!(@some $docs $setter $member: impl Into<$inner> => Some($member.into()));
    };
    (@setter $docs:tt $setter:ident $member:ident u8) => { setters!(@set $docs $setter $member: u8 => $member); };
    (@setter $docs:tt $setter:ident $member:ident u32) => { setters!(@set $docs $setter $member: u32 => $member); };
    (@setter $docs:tt $setter:ident $member:ident u64) => { setters!(@set $docs $setter $member: u64 => $member); };
    (@setter $docs:tt $setter:ident $member:ident $($value:tt)+) => {
        setters!(@set $docs $setter $member: impl Into<$($value)+> => $member.into());
    };
    (@some [$($doc:literal)*] $setter:ident $member:ident: $param:ty => $assign:expr) => {
        #[doc = concat!("Sets [`", stringify!($member), "`](Self::", stringify!($member), ") to `Some` of the value; assign `None` to the member to clear it.")]
        $(#[doc = $doc])*
        #[must_use]
        pub fn $setter(mut self, $member: $param) -> Self {
            self.$member = $assign;
            self
        }
    };
    (@set [$($doc:literal)*] $setter:ident $member:ident: $param:ty => $assign:expr) => {
        #[doc = concat!("Sets [`", stringify!($member), "`](Self::", stringify!($member), ") to the value.")]
        $(#[doc = $doc])*
        #[must_use]
        pub fn $setter(mut self, $member: $param) -> Self {
            self.$member = $assign;
            self
        }
    };
}

mod bridge;
mod client;
mod contract;
mod driver;
mod error;
mod event;
mod model;
mod presentation;
pub mod push;

#[cfg(all(feature = "android", target_os = "android"))]
mod android;

#[cfg(all(feature = "android", target_os = "android"))]
pub use android::{AndroidBridge, AndroidDriver};
pub use bridge::{Bridge, JsonDriver};
pub use client::LiveUpdate;
pub use contract::{Capabilities, Fallback, PresentationCapabilities, PromotionState, Visibility};
pub use driver::{Driver, DriverRecord, Observation, StartOutcome, StartReport};
pub use error::{Error, ErrorCode, Result};
pub use event::{ActivityEvent, EventBatch, EventKind, MAX_EVENTS};
pub use model::{
    ActivityRecord, ActivityState, EndPolicy, MAX_SAFE_INTEGER, MAX_TIMESTAMP, NextCheck,
    Placement, Snapshot, StartRequest, Template, Timer,
};
pub use presentation::{
    ActionTarget, AndroidPresentation, BigTextStyle, IconSource, MAX_ACTIONS, MAX_METRICS,
    MAX_PROGRESS_ELEMENTS, Metric, MetricStyle, MetricValue, NotificationAction, PresentationStyle,
    ProgressPoint, ProgressSegment, ProgressStyle, PublicVersion, SamsungNowBar, SemanticStyle,
    TargetKind, TimerStyle,
};

// LU-DOCS-1
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
