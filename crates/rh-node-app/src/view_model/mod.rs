//! Pure mapping from core state to display text. No GPUI here, so it is unit-tested directly.

pub mod activity;
pub mod format;
pub mod limits;
pub mod status;

use crate::strings as s;

/// Two letters for an avatar, from an e-mail (possibly masked) or a name.
pub fn initials(text: &str) -> String {
    text.split(['@', ' ', '.', '-', '_'])
        .filter_map(|part| part.chars().find(|c| c.is_alphanumeric()))
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

/// The label of an account with access: the masked e-mail when the server gave one. An invitation that has not
/// been accepted may have no e-mail yet.
pub fn access_label(email_masked: Option<&str>, user_id: u64, pending: bool) -> String {
    match email_masked.filter(|email| !email.is_empty()) {
        Some(email) => email.to_owned(),
        None if pending => s::ACCESS_PENDING_INVITATION.to_owned(),
        None => s::access_account(user_id),
    }
}

/// A word with a dot between letters ("example.com"). Our own website is the one allowed exception.
#[cfg(test)]
pub(crate) fn looks_like_host(text: &str) -> bool {
    const OWN_SITE: &str = "runharvester.com";

    text.replace(OWN_SITE, "")
        .split(|c: char| c.is_whitespace() || c == '"')
        .any(|word| {
            let chars: Vec<char> = word.chars().collect();

            chars
                .windows(3)
                .any(|w| w[0].is_ascii_alphabetic() && w[1] == '.' && w[2].is_ascii_alphabetic())
        })
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use rh_node_core::{NodeState, PauseReason};

    use super::*;
    use crate::update_status::UpdateStatus;

    #[test]
    fn initials_come_from_masked_emails_and_names() {
        assert_eq!(initials("al***@example.com"), "AE");
        assert_eq!(initials("Sam's team"), "ST");
        assert_eq!(initials(""), "");
    }

    #[test]
    fn access_label_falls_back_to_the_account_id() {
        assert_eq!(access_label(Some("s***@mail.test"), 7, false), "s***@mail.test");
        assert_eq!(access_label(None, 7, false), "Account 7");
        assert_eq!(access_label(None, 0, true), "Pending invitation");
    }

    #[test]
    fn host_detector_catches_domains() {
        assert!(looks_like_host("bank.example opened"));
        assert!(!looks_like_host("1.8 GB · 4.2 Mbit/s on runharvester.com"));
    }

    /// Status texts never mention a destination either.
    #[test]
    fn status_views_never_contain_hosts() {
        let now = Utc::now();
        let states = [
            NodeState::SignedOut,
            NodeState::Connecting,
            NodeState::OnlinePrivate,
            NodeState::Paused {
                reason: PauseReason::Manual { until: now },
            },
            NodeState::GatewayUnreachable {
                attempt: 2,
                retry_at: now,
            },
            NodeState::AccessRevoked,
            NodeState::UpdateRequired,
            NodeState::Replaced,
        ];

        for state in states {
            let view = status::status_view(&state, true, &UpdateStatus::Idle, now);

            assert!(!looks_like_host(&format!("{view:?}")), "{view:?}");
        }
    }
}
