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
//! A later minor version may add members to the structs and variants to the enums. Neither breaks
//! code that builds its values on the constructors ([`StartRequest::new`], [`Snapshot::new`],
//! [`AndroidPresentation::new`] and those of the styles) and the `with_*` setters, and matches the
//! enums with a `_` arm: the structs and the enums are `#[non_exhaustive]`.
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
/// every narrower integer converts into it too.
macro_rules! setters {
    ($type:ident => $($setter:ident($member:ident: $($value:tt)+)),+ $(,)?) => {
        impl $type {
            $(setters!(@setter $setter $member $($value)+);)+
        }
    };
    (@setter $setter:ident $member:ident u8) => { setters!(@exact $setter $member u8); };
    (@setter $setter:ident $member:ident u32) => { setters!(@exact $setter $member u32); };
    (@setter $setter:ident $member:ident u64) => { setters!(@exact $setter $member u64); };
    (@setter $setter:ident $member:ident $($value:tt)+) => {
        #[doc = concat!("Sets [`", stringify!($member), "`](Self::", stringify!($member), "), and returns the value.")]
        #[must_use]
        pub fn $setter(mut self, $member: impl Into<$($value)+>) -> Self {
            self.$member = $member.into();
            self
        }
    };
    (@exact $setter:ident $member:ident $value:ty) => {
        #[doc = concat!("Sets [`", stringify!($member), "`](Self::", stringify!($member), "), and returns the value.")]
        #[must_use]
        pub fn $setter(mut self, $member: $value) -> Self {
            self.$member = $member;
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
