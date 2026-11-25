use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::error::AppError;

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

pub const DEFAULT_FONT_FAMILY: &str = "Monospace";
pub const DEFAULT_FONT_SIZE: u32 = 13;
pub const DEFAULT_SCROLLBACK_LINES: i64 = 10000;
pub const DEFAULT_TERMINAL_TYPE: &str = "xterm-256color";
pub const DEFAULT_TERMINAL_COLOR_SCHEME: &str = "BreezeModified";
pub const DEFAULT_APP_FONT_FAMILY: &str = "Sans";
pub const DEFAULT_APP_FONT_SIZE: u32 = 14;
pub const DEFAULT_BUTTON_FONT_SIZE: u32 = 13;
pub const DEFAULT_CONNECTION_NAME_FONT_SIZE: u32 = 16;
pub const DEFAULT_CONNECTION_SUBTITLE_FONT_SIZE: u32 = 10;
pub const DEFAULT_KEEPALIVE_INTERVAL_SECS: u32 = 30;
pub const DEFAULT_KEEPALIVE_MAX: u32 = 3;
pub const DEFAULT_CONNECTION_TIMEOUT_SECS: u32 = 0; // 0 = no inactivity timeout
pub const DEFAULT_BELL_MODE: u32 = 3; // 0=System, 1=Notify, 2=Visual, 3=None
pub const DEFAULT_CURSOR_SHAPE: u32 = 0; // 0=Block, 1=Underline, 2=IBeam
pub const DEFAULT_CURSOR_BLINK: bool = true;

fn default_keepalive_interval_secs() -> u32 { DEFAULT_KEEPALIVE_INTERVAL_SECS }
fn default_keepalive_max() -> u32 { DEFAULT_KEEPALIVE_MAX }
fn default_connection_timeout_secs() -> u32 { DEFAULT_CONNECTION_TIMEOUT_SECS }
fn default_bell_mode() -> u32 { DEFAULT_BELL_MODE }
fn default_cursor_shape() -> u32 { DEFAULT_CURSOR_SHAPE }
fn default_cursor_blink() -> bool { DEFAULT_CURSOR_BLINK }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub font_family: String,
    pub font_size: u32,
    pub scrollback_lines: i64,
    pub default_terminal_type: String,
    pub terminal_color_scheme: String,
    pub app_font_family: String,
    pub app_font_size: u32,
    pub button_font_size: u32,
    pub connection_name_font_size: u32,
    pub connection_subtitle_font_size: u32,

    // ── SSH behavior ──
    #[serde(default = "default_keepalive_interval_secs")]
    pub keepalive_interval_secs: u32,
    #[serde(default = "default_keepalive_max")]
    pub keepalive_max: u32,
    #[serde(default = "default_connection_timeout_secs")]
    pub connection_timeout_secs: u32,

    // ── Terminal appearance ──
    #[serde(default = "default_bell_mode")]
    pub bell_mode: u32,
    #[serde(default = "default_cursor_shape")]
    pub cursor_shape: u32,
    #[serde(default = "default_cursor_blink")]
    pub cursor_blink: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_family: DEFAULT_FONT_FAMILY.into(),
            font_size: DEFAULT_FONT_SIZE,
            scrollback_lines: DEFAULT_SCROLLBACK_LINES,
            default_terminal_type: DEFAULT_TERMINAL_TYPE.into(),
            terminal_color_scheme: DEFAULT_TERMINAL_COLOR_SCHEME.into(),
            app_font_family: DEFAULT_APP_FONT_FAMILY.into(),
            app_font_size: DEFAULT_APP_FONT_SIZE,
            button_font_size: DEFAULT_BUTTON_FONT_SIZE,
            connection_name_font_size: DEFAULT_CONNECTION_NAME_FONT_SIZE,
            connection_subtitle_font_size: DEFAULT_CONNECTION_SUBTITLE_FONT_SIZE,
            keepalive_interval_secs: DEFAULT_KEEPALIVE_INTERVAL_SECS,
            keepalive_max: DEFAULT_KEEPALIVE_MAX,
            connection_timeout_secs: DEFAULT_CONNECTION_TIMEOUT_SECS,
            bell_mode: DEFAULT_BELL_MODE,
            cursor_shape: DEFAULT_CURSOR_SHAPE,
            cursor_blink: DEFAULT_CURSOR_BLINK,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let path = settings_path();
        if path.exists() {
            match std::fs::read_to_string(&path) {
                Ok(data) => serde_json::from_str(&data).unwrap_or_default(),
                Err(_) => Self::default(),
            }
        } else {
            Self::default()
        }
    }

    pub fn save(&self) -> Result<(), AppError> {
        let path = settings_path();
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(path, data)?;
        Ok(())
    }
}
