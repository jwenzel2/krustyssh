use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::error::AppError;
use crate::models::options::SessionOptions;

static PROJECT_DIRS: OnceLock<ProjectDirs> = OnceLock::new();

fn project_dirs() -> &'static ProjectDirs {
    PROJECT_DIRS.get_or_init(|| {
        ProjectDirs::from("com", "krustyssh", "krustyssh")
            .expect("Failed to determine project directories")
    })
}

pub fn config_dir() -> PathBuf {
    project_dirs().config_dir().to_path_buf()
}

pub fn data_dir() -> PathBuf {
    project_dirs().data_dir().to_path_buf()
}

pub fn profiles_path() -> PathBuf {
    config_dir().join("profiles.json")
}

pub fn settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

pub fn known_hosts_path() -> PathBuf {
    config_dir().join("known_hosts")
}

pub fn keys_index_path() -> PathBuf {
    data_dir().join("keys.json")
}

pub fn keys_dir() -> PathBuf {
    data_dir().join("keys")
}

fn ensure_directory(path: PathBuf) -> Result<(), AppError> {
    match std::fs::create_dir_all(&path) {
        Ok(()) => {}
        Err(_) if path.is_dir() => return Ok(()),
        Err(err) => {
            return Err(AppError::Config(format!(
                "Failed to create directory '{}': {}",
                path.display(),
                err
            )))
        }
    }

    if path.is_dir() {
        Ok(())
    } else {
        Err(AppError::Config(format!(
            "Expected directory at '{}', but found a file",
            path.display()
        )))
    }
}

pub fn ensure_directories() -> Result<(), AppError> {
    ensure_directory(config_dir())?;
    ensure_directory(data_dir())?;
    ensure_directory(keys_dir())?;
    Ok(())
}

pub const DEFAULT_APP_FONT_FAMILY: &str = "Sans";
pub const DEFAULT_APP_FONT_SIZE: u32 = 14;
pub const DEFAULT_BUTTON_FONT_SIZE: u32 = 13;
pub const DEFAULT_CONNECTION_NAME_FONT_SIZE: u32 = 16;
pub const DEFAULT_CONNECTION_SUBTITLE_FONT_SIZE: u32 = 10;

/// Application settings. Appearance of the app itself lives at the top
/// level; everything that shapes a session lives in `session` and can be
/// overridden per connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub app_font_family: String,
    pub app_font_size: u32,
    pub button_font_size: u32,
    pub connection_name_font_size: u32,
    pub connection_subtitle_font_size: u32,
    pub session: SessionOptions,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            app_font_family: DEFAULT_APP_FONT_FAMILY.into(),
            app_font_size: DEFAULT_APP_FONT_SIZE,
            button_font_size: DEFAULT_BUTTON_FONT_SIZE,
            connection_name_font_size: DEFAULT_CONNECTION_NAME_FONT_SIZE,
            connection_subtitle_font_size: DEFAULT_CONNECTION_SUBTITLE_FONT_SIZE,
            session: SessionOptions::default(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let path = settings_path();
        match std::fs::read_to_string(&path) {
            Ok(data) => Self::from_json(&data),
            Err(_) => Self::default(),
        }
    }

    /// Parse settings, migrating the pre-4.8 flat layout (terminal and
    /// connection keys at the top level) into `session`.
    pub fn from_json(data: &str) -> Self {
        let value: serde_json::Value = match serde_json::from_str(data) {
            Ok(v) => v,
            Err(_) => return Self::default(),
        };
        let mut settings: Settings = serde_json::from_value(value.clone()).unwrap_or_default();
        if value.get("session").is_none() {
            migrate_legacy(&value, &mut settings.session);
        }
        settings
    }

    pub fn save(&self) -> Result<(), AppError> {
        let path = settings_path();
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(path, data)?;
        Ok(())
    }
}

fn migrate_legacy(v: &serde_json::Value, s: &mut SessionOptions) {
    let str_of = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_string);
    let u32_of = |k: &str| v.get(k).and_then(|x| x.as_u64()).map(|n| n as u32);

    if let Some(x) = str_of("font_family") { s.terminal.font_family = x; }
    if let Some(x) = u32_of("font_size") { s.terminal.font_size = x; }
    if let Some(x) = v.get("scrollback_lines").and_then(|x| x.as_i64()) { s.terminal.scrollback_lines = x; }
    if let Some(x) = str_of("terminal_color_scheme") { s.terminal.color_scheme = x; }
    if let Some(x) = u32_of("cursor_shape") { s.terminal.cursor_shape = x; }
    if let Some(x) = v.get("cursor_blink").and_then(|x| x.as_bool()) { s.terminal.cursor_blink = x; }
    if let Some(x) = u32_of("bell_mode") { s.terminal.bell_mode = x; }
    if let Some(x) = str_of("default_terminal_type") { s.data.terminal_type = x; }
    if let Some(x) = u32_of("keepalive_interval_secs") { s.connection.keepalive_interval_secs = x; }
    if let Some(x) = u32_of("keepalive_max") { s.connection.keepalive_max = x; }
    if let Some(x) = u32_of("connection_timeout_secs") { s.connection.inactivity_timeout_secs = x; }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_flat_legacy_settings() {
        let legacy = r#"{
            "font_family": "Hack", "font_size": 15, "scrollback_lines": 500,
            "default_terminal_type": "vt220", "terminal_color_scheme": "Linux",
            "app_font_family": "Noto Sans", "app_font_size": 12,
            "button_font_size": 13, "connection_name_font_size": 16,
            "connection_subtitle_font_size": 10, "keepalive_interval_secs": 10,
            "keepalive_max": 5, "connection_timeout_secs": 600, "bell_mode": 2,
            "cursor_shape": 1, "cursor_blink": false
        }"#;
        let s = Settings::from_json(legacy);
        assert_eq!(s.app_font_family, "Noto Sans");
        assert_eq!(s.app_font_size, 12);
        assert_eq!(s.session.terminal.font_family, "Hack");
        assert_eq!(s.session.terminal.font_size, 15);
        assert_eq!(s.session.terminal.scrollback_lines, 500);
        assert_eq!(s.session.terminal.color_scheme, "Linux");
        assert_eq!(s.session.terminal.bell_mode, 2);
        assert_eq!(s.session.terminal.cursor_shape, 1);
        assert!(!s.session.terminal.cursor_blink);
        assert_eq!(s.session.data.terminal_type, "vt220");
        assert_eq!(s.session.connection.keepalive_interval_secs, 10);
        assert_eq!(s.session.connection.keepalive_max, 5);
        assert_eq!(s.session.connection.inactivity_timeout_secs, 600);
    }

    #[test]
    fn nested_settings_round_trip() {
        let mut s = Settings::default();
        s.session.terminal.opacity = 80;
        s.session.data.remote_command = "htop".into();
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(Settings::from_json(&json), s);
    }

    #[test]
    fn garbage_falls_back_to_defaults() {
        assert_eq!(Settings::from_json("not json"), Settings::default());
    }
}
