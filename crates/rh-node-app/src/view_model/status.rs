//! `NodeState` → what the left pane and the tray show. Every state has a title and a reason in text, never colour alone.

use chrono::{DateTime, Local, Utc};
use rh_node_core::{NodeState, PauseReason};
use rh_node_update::InstallBlock;

use crate::{strings as s, update_status::UpdateStatus};

const CLOCK_FORMAT: &str = "%H:%M";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Idle,
    Live,
    Warn,
    Err,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    Still,
    Pulse,
    Spin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusAction {
    ResumeNow,
    RetryNow,
    SignInAgain,
    TurnOn,
}

impl StatusAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::ResumeNow => s::ACTION_RESUME_NOW,
            Self::RetryNow => s::ACTION_RETRY_NOW,
            Self::SignInAgain => s::ACTION_SIGN_IN_AGAIN,
            Self::TurnOn => s::ACTION_TURN_ON,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusView {
    pub title: String,
    pub reason: String,
    pub tone: Tone,
    pub motion: Motion,
    /// The owner's intent shown by the big switch.
    pub switch_on: bool,
    pub switch_enabled: bool,
    /// Traffic can flow: the switch is filled and the activity counters are live.
    pub live: bool,
    pub action: Option<StatusAction>,
    pub tray: String,
}

impl StatusView {
    fn new(title: &str, reason: impl Into<String>, tone: Tone) -> Self {
        Self {
            title: title.to_owned(),
            reason: reason.into(),
            tone,
            motion: Motion::Still,
            switch_on: true,
            switch_enabled: true,
            live: false,
            action: None,
            tray: title.to_owned(),
        }
    }
}

/// `enabled` is the switch position kept by the app; terminal states win over it because the owner must act.
pub fn status_view(state: &NodeState, enabled: bool, update: &UpdateStatus, now: DateTime<Utc>) -> StatusView {
    match state {
        NodeState::SignedOut => StatusView {
            switch_on: false,
            switch_enabled: false,
            action: Some(StatusAction::SignInAgain),
            ..StatusView::new(s::STATE_SIGNED_OUT, s::REASON_SIGNED_OUT, Tone::Idle)
        },
        NodeState::AccessRevoked => StatusView {
            switch_on: false,
            switch_enabled: false,
            action: Some(StatusAction::SignInAgain),
            ..StatusView::new(s::STATE_REVOKED, s::REASON_REVOKED, Tone::Err)
        },
        NodeState::UpdateRequired => StatusView {
            switch_on: false,
            switch_enabled: false,
            motion: Motion::Spin,
            ..StatusView::new(s::STATE_UPDATE_REQUIRED, update_required_reason(update), Tone::Warn)
        },
        _ if !enabled => StatusView {
            switch_on: false,
            ..StatusView::new(s::STATE_OFF, s::REASON_OFF, Tone::Idle)
        },
        NodeState::Replaced => StatusView {
            switch_on: false,
            action: Some(StatusAction::TurnOn),
            ..StatusView::new(s::STATE_REPLACED, s::REASON_REPLACED, Tone::Idle)
        },
        NodeState::Connecting => StatusView {
            motion: Motion::Spin,
            ..StatusView::new(s::STATE_CONNECTING, s::REASON_CONNECTING, Tone::Warn)
        },
        NodeState::OnlinePrivate => StatusView {
            motion: Motion::Pulse,
            live: true,
            ..StatusView::new(s::STATE_ONLINE, s::REASON_ONLINE_PRIVATE, Tone::Live)
        },
        NodeState::Paused { reason } => StatusView {
            action: matches!(reason, PauseReason::Manual { .. }).then_some(StatusAction::ResumeNow),
            ..StatusView::new(s::STATE_PAUSED, pause_reason(reason), Tone::Idle)
        },
        NodeState::GatewayUnreachable { attempt, retry_at } => StatusView {
            motion: Motion::Spin,
            action: Some(StatusAction::RetryNow),
            tray: s::TRAY_RECONNECTING.to_owned(),
            ..StatusView::new(
                s::STATE_UNREACHABLE,
                s::reason_unreachable((*retry_at - now).num_seconds().max(0), *attempt),
                Tone::Err,
            )
        },
    }
}

fn pause_reason(reason: &PauseReason) -> String {
    match reason {
        PauseReason::Manual { until } => {
            s::reason_paused_manual(&until.with_timezone(&Local).format(CLOCK_FORMAT).to_string())
        }
        PauseReason::Battery => s::REASON_PAUSED_BATTERY.to_owned(),
        PauseReason::Metered => s::REASON_PAUSED_METERED.to_owned(),
        PauseReason::Schedule => s::REASON_PAUSED_SCHEDULE.to_owned(),
        PauseReason::DailyLimit => s::REASON_PAUSED_DAILY_LIMIT.to_owned(),
        PauseReason::MonthlyLimit => s::REASON_PAUSED_MONTHLY_LIMIT.to_owned(),
    }
}

fn update_required_reason(update: &UpdateStatus) -> String {
    match update {
        UpdateStatus::Downloading { version, .. }
        | UpdateStatus::Ready { version }
        | UpdateStatus::Installing { version } => s::reason_update_installing(version),
        UpdateStatus::Idle | UpdateStatus::Failed { .. } | UpdateStatus::Blocked(_) => {
            s::REASON_UPDATE_REQUIRED.to_owned()
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct UpdateBanner {
    pub text: String,
    /// 0..=1 while downloading with a known size.
    pub progress: Option<f32>,
    pub restart: bool,
    /// Offers the download page: the app cannot replace itself where it sits.
    pub download: bool,
    /// A failed attempt is shown quietly: the updater retries on its own.
    pub failed: bool,
}

/// A failed background check stays silent unless the gateway already refuses this version: then the owner must know.
pub fn update_banner(update: &UpdateStatus, update_required: bool) -> Option<UpdateBanner> {
    const PERCENT: f32 = 100.0;

    match update {
        UpdateStatus::Idle => None,
        UpdateStatus::Downloading { version, percent } => Some(UpdateBanner {
            text: s::update_downloading(version, *percent),
            progress: percent.map(|percent| f32::from(percent.min(100)) / PERCENT),
            restart: false,
            download: false,
            failed: false,
        }),
        UpdateStatus::Ready { version } => Some(UpdateBanner {
            text: s::update_ready(version),
            progress: None,
            restart: true,
            download: false,
            failed: false,
        }),
        UpdateStatus::Installing { version } => Some(UpdateBanner {
            text: s::update_installing(version),
            progress: None,
            restart: false,
            download: false,
            failed: false,
        }),
        UpdateStatus::Blocked(block) => Some(UpdateBanner {
            text: s::update_blocked(*block).to_owned(),
            progress: None,
            restart: false,
            download: *block == InstallBlock::BundleNotWritable,
            failed: true,
        }),
        UpdateStatus::Failed { .. } if !update_required => None,
        UpdateStatus::Failed { reason } => Some(UpdateBanner {
            text: s::update_failed(reason),
            progress: None,
            restart: false,
            download: false,
            failed: true,
        }),
    }
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
