use crate::state::PersistedData;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const APP_DIR: &str = "pomodoro-gpui";
const STATE_FILE: &str = "state.json";

/// Resolve the platform configuration directory for the app.
pub fn default_state_path() -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join(APP_DIR).join(STATE_FILE))
}

/// Load persisted state from the default platform location.
/// Falls back to defaults when the file is missing or unreadable.
pub fn load_persisted() -> PersistedData {
    let Some(path) = default_state_path() else {
        tracing::warn!("unable to resolve config directory; using default state");
        return PersistedData::default();
    };
    load_from_path(&path)
}

/// Load persisted state from an explicit path.
pub fn load_from_path(path: &Path) -> PersistedData {
    match fs::read_to_string(path) {
        Ok(contents) => match serde_json::from_str::<PersistedData>(&contents) {
            Ok(data) => data,
            Err(error) => {
                tracing::warn!(?path, %error, "failed to parse persisted state; using defaults");
                PersistedData::default()
            }
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => PersistedData::default(),
        Err(error) => {
            tracing::warn!(?path, %error, "failed to read persisted state; using defaults");
            PersistedData::default()
        }
    }
}

/// Persist state to the default platform location.
pub fn save_persisted(data: &PersistedData) -> io::Result<()> {
    let Some(path) = default_state_path() else {
        return Err(io::Error::other("unable to resolve config directory"));
    };
    save_to_path(&path, data)
}

/// Persist state atomically (write to a temporary file, then rename).
pub fn save_to_path(path: &Path, data: &PersistedData) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let payload = serde_json::to_string_pretty(data)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;

    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, payload)?;
    if let Err(error) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{PomodoroSettings, ThemePreference};

    #[test]
    fn save_and_load_round_trip() {
        let dir = std::env::temp_dir().join(format!(
            "pomodoro-gpui-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock after epoch")
                .as_nanos()
        ));
        let path = dir.join("state.json");

        let expected = PersistedData {
            settings: PomodoroSettings {
                focus_minutes: 30,
                short_break_minutes: 6,
                long_break_minutes: 20,
                sessions_before_long_break: 3,
                auto_start_breaks: true,
                auto_start_focus: false,
                notify_on_complete: true,
                theme: ThemePreference::Light,
            },
            completed_focus_sessions: 7,
            cycle_position: 2,
        };

        save_to_path(&path, &expected).expect("save state");
        let loaded = load_from_path(&path);
        assert_eq!(loaded, expected);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_or_corrupt_file_falls_back_to_default() {
        let missing = std::env::temp_dir().join("pomodoro-gpui-missing-does-not-exist.json");
        assert_eq!(load_from_path(&missing), PersistedData::default());

        let corrupt =
            std::env::temp_dir().join(format!("pomodoro-gpui-corrupt-{}.json", std::process::id()));
        fs::write(&corrupt, "{ not valid json").expect("write corrupt file");
        assert_eq!(load_from_path(&corrupt), PersistedData::default());
        let _ = fs::remove_file(&corrupt);
    }
}
