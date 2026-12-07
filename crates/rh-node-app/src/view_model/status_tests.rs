use chrono::{Duration, TimeZone, Utc};

use super::*;

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 20, 12, 0, 0).unwrap()
}

fn view(state: NodeState) -> StatusView {
    status_view(&state, true, &UpdateStatus::Idle, now())
}

#[test]
fn online_private_is_live_with_the_private_reason() {
    let online = view(NodeState::OnlinePrivate);

    assert_eq!(online.title, s::STATE_ONLINE);
    assert_eq!(online.reason, s::REASON_ONLINE_PRIVATE);
    assert!(online.live && online.switch_on && online.switch_enabled);
    assert_eq!(online.motion, Motion::Pulse);
}

#[test]
fn every_state_names_a_title_and_a_reason() {
    let states = [
        NodeState::SignedOut,
        NodeState::Connecting,
        NodeState::OnlinePrivate,
        NodeState::Paused {
            reason: PauseReason::Battery,
        },
        NodeState::GatewayUnreachable {
            attempt: 1,
            retry_at: now(),
        },
        NodeState::AccessRevoked,
        NodeState::UpdateRequired,
        NodeState::Replaced,
    ];

    for state in states {
        let view = view(state.clone());

        assert!(!view.title.is_empty() && !view.reason.is_empty(), "{state:?}");
        assert!(!view.tray.is_empty(), "{state:?}");
    }
}

#[test]
fn each_pause_reason_has_its_own_text_and_only_manual_offers_resume() {
    let reasons = [
        PauseReason::Manual {
            until: now() + Duration::minutes(48),
        },
        PauseReason::Battery,
        PauseReason::Metered,
        PauseReason::Schedule,
        PauseReason::DailyLimit,
        PauseReason::MonthlyLimit,
    ];
    let views: Vec<_> = reasons
        .iter()
        .map(|reason| view(NodeState::Paused { reason: *reason }))
        .collect();

    assert!(
        views
            .iter()
            .all(|view| view.title == s::STATE_PAUSED && !view.live && view.switch_on)
    );
    assert_eq!(views[0].action, Some(StatusAction::ResumeNow));
    assert!(views[0].reason.starts_with("You paused the node. It resumes at "));
    assert!(views[1..].iter().all(|view| view.action.is_none()));

    let mut texts: Vec<_> = views.iter().map(|view| view.reason.clone()).collect();

    texts.dedup();
    assert_eq!(texts.len(), reasons.len());
}

#[test]
fn unreachable_counts_down_to_the_next_attempt_and_keeps_the_switch_on() {
    let retry_at = now() + Duration::seconds(12);
    let view = view(NodeState::GatewayUnreachable { attempt: 3, retry_at });

    assert_eq!(view.title, s::STATE_UNREACHABLE);
    assert_eq!(view.reason, s::reason_unreachable(12, 3));
    assert!(view.switch_on);
    assert_eq!(view.action, Some(StatusAction::RetryNow));
    assert_eq!(view.tray, s::TRAY_RECONNECTING);
}

#[test]
fn revoked_locks_the_switch_and_asks_to_sign_in_again() {
    let view = view(NodeState::AccessRevoked);

    assert!(!view.switch_enabled && !view.switch_on);
    assert_eq!(view.action, Some(StatusAction::SignInAgain));
}

#[test]
fn the_switch_position_wins_except_for_states_that_need_the_owner() {
    let off = status_view(&NodeState::OnlinePrivate, false, &UpdateStatus::Idle, now());

    assert_eq!(off.title, s::STATE_OFF);
    assert!(!off.switch_on && off.switch_enabled && !off.live);

    let revoked = status_view(&NodeState::AccessRevoked, false, &UpdateStatus::Idle, now());

    assert_eq!(revoked.title, s::STATE_REVOKED);
}

#[test]
fn update_required_mentions_the_version_being_installed() {
    let installing = UpdateStatus::Installing {
        version: "1.4.2".into(),
    };
    let view = status_view(&NodeState::UpdateRequired, true, &installing, now());

    assert_eq!(view.reason, s::reason_update_installing("1.4.2"));
    assert!(!view.switch_enabled);
}

#[test]
fn update_banner_offers_restart_only_when_ready() {
    assert_eq!(update_banner(&UpdateStatus::Idle, false), None);

    let downloading = update_banner(
        &UpdateStatus::Downloading {
            version: "1.4.2".into(),
            percent: Some(64),
        },
        false,
    )
    .unwrap();

    assert_eq!(downloading.progress, Some(0.64));
    assert!(!downloading.restart);
    assert!(
        update_banner(
            &UpdateStatus::Ready {
                version: "1.4.2".into()
            },
            false,
        )
        .unwrap()
        .restart
    );
}

#[test]
fn failed_update_is_reported_quietly_with_its_reason() {
    let failed = UpdateStatus::Failed {
        reason: "signature mismatch".into(),
    };

    assert!(
        update_banner(&failed, false).is_none(),
        "background check failures stay silent"
    );

    let banner = update_banner(&failed, true).unwrap();

    assert!(banner.failed && !banner.restart);
    assert!(banner.text.contains("retrying later") && banner.text.contains("signature mismatch"));
}

#[test]
fn a_blocked_install_is_always_shown_with_its_own_reason() {
    let move_app = update_banner(&UpdateStatus::Blocked(InstallBlock::MoveToApplications), false).unwrap();
    let read_only = update_banner(&UpdateStatus::Blocked(InstallBlock::BundleNotWritable), false).unwrap();

    assert!(move_app.text.contains("Applications folder") && !move_app.download);
    assert!(read_only.text.contains("not writable") && read_only.download);
    assert!(move_app.failed && read_only.failed && !move_app.restart && !read_only.restart);
}
