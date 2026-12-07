//! Desktop-shell-only flags, kept next to the core `settings.json` so the core stays free of UI state.

use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};

const PREFS_FILE: &str = "desktop.json";

/// What the wide window's sidebar shows; remembered with `details_open`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    /// The compact column's content.
    #[default]
    Home,
    Activity,
    Access,
    Limits,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopPrefs {
    /// The big "Node online" switch survives restarts.
    pub node_enabled: bool,
    pub close_hint_shown: bool,
    pub onboarding_done: bool,
    /// The sidebar and sections around the main column; closed, the window is just the column.
    pub details_open: bool,
    /// Added with the sidebar: files written before it have no such field and open on Home.
    pub section: Section,
}

impl Default for DesktopPrefs {
    fn default() -> Self {
        Self {
            node_enabled: true,
            close_hint_shown: false,
            onboarding_done: false,
            details_open: false,
            section: Section::Home,
        }
    }
}

impl DesktopPrefs {
    pub fn load(data_dir: &Path) -> Self {
        match fs::read(data_dir.join(PREFS_FILE)) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|error| {
                tracing::warn!(%error, "desktop preferences are unreadable; using defaults");
                Self::default()
            }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self::default(),
            Err(error) => {
                tracing::warn!(%error, "could not read desktop preferences");
                Self::default()
            }
        }
    }

    pub fn save(&self, data_dir: &Path) {
        let result = serde_json::to_vec_pretty(self)
            .map_err(io::Error::other)
            .and_then(|bytes| {
                // Atomic: a power cut mid-save must not turn a switched-off node back on via the defaults.
                rh_node_core::settings::write_atomically(&data_dir.join(PREFS_FILE), &bytes).map_err(io::Error::other)
            });

        if let Err(error) = result {
            tracing::warn!(%error, "could not save desktop preferences");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_take_defaults() {
        let prefs: DesktopPrefs = serde_json::from_str(r#"{"close_hint_shown":true}"#).unwrap();

        assert!(prefs.node_enabled && prefs.close_hint_shown && !prefs.onboarding_done);
    }

    #[test]
    fn a_file_from_before_the_sidebar_still_reads_and_opens_on_home() {
        // Exactly what the previous release wrote.
        let old = r#"{"node_enabled":false,"close_hint_shown":true,"onboarding_done":true,"details_open":true}"#;
        let prefs: DesktopPrefs = serde_json::from_str(old).unwrap();

        assert!(!prefs.node_enabled && prefs.details_open && prefs.onboarding_done);
        assert_eq!(prefs.section, Section::Home);
    }

    #[test]
    fn the_chosen_section_survives_a_restart() {
        let dir = std::env::temp_dir().join(format!("rh-prefs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();

        let prefs = DesktopPrefs {
            details_open: true,
            section: Section::Limits,
            ..DesktopPrefs::default()
        };
        prefs.save(&dir);

        assert_eq!(DesktopPrefs::load(&dir), prefs);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
