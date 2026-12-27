use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

use crate::store;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClickKind {
    Single,
    Double,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RepeatMode {
    Forever,
    Count,
    Time,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PositionMode {
    Cursor,
    Fixed,
}

/// Everything the user can configure. Shared 1:1 with the frontend (camelCase JSON).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub interval_ms: f64,
    /// Only used by the UI to remember which unit the user prefers ("ms" | "s" | "cps").
    pub interval_unit: String,
    /// Random variation of the interval, in percent (0 = perfectly steady).
    pub jitter_pct: u32,
    pub button: MouseButton,
    pub click_kind: ClickKind,
    pub repeat_mode: RepeatMode,
    pub repeat_count: u64,
    /// How long to click for when `repeat_mode` is `Time`.
    pub duration_secs: f64,
    /// UI-only: preferred unit for the duration ("s" | "min" | "h").
    pub duration_unit: String,
    pub position_mode: PositionMode,
    pub fixed_x: i32,
    pub fixed_y: i32,
    pub hotkey: String,
    /// The theme picked by hand; the seasons take over while `follow_seasons` is on.
    pub theme: String,
    pub follow_seasons: bool,
    pub special_days: bool,
    /// False for people updating from before there were seasons: Glorp asks them once.
    pub seasons_asked: bool,
    /// The last season Glorp showed arriving, like "2026-winter".
    pub season_seen: String,
    /// Christmas: the day the last present was opened, and what was in each one so far ("hug" once he has it all).
    pub gift_day: String,
    pub gifts: Vec<String>,
    pub autostart: bool,
    pub start_minimized: bool,
    /// Look for new versions by himself.
    pub auto_update: bool,
    /// The version he was the last time he was started.
    pub version_seen: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            interval_ms: 100.0,
            interval_unit: "ms".into(),
            jitter_pct: 0,
            button: MouseButton::Left,
            click_kind: ClickKind::Single,
            repeat_mode: RepeatMode::Forever,
            repeat_count: 100,
            duration_secs: 60.0,
            duration_unit: "min".into(),
            position_mode: PositionMode::Cursor,
            fixed_x: 0,
            fixed_y: 0,
            hotkey: "F6".into(),
            theme: "glorp".into(),
            follow_seasons: true,
            special_days: true,
            seasons_asked: true,
            season_seen: String::new(),
            gift_day: String::new(),
            gifts: Vec::new(),
            autostart: false,
            start_minimized: false,
            auto_update: true,
            version_seen: String::new(),
        }
    }
}

impl Settings {
    /// Clamp values into ranges the engine can handle.
    pub fn sanitized(mut self) -> Self {
        if !self.interval_ms.is_finite() {
            self.interval_ms = 100.0;
        }
        self.interval_ms = self.interval_ms.clamp(1.0, 24.0 * 3600.0 * 1000.0);
        self.jitter_pct = self.jitter_pct.min(90);
        self.repeat_count = self.repeat_count.max(1);
        if !self.duration_secs.is_finite() {
            self.duration_secs = 60.0;
        }
        self.duration_secs = self.duration_secs.clamp(1.0, 7.0 * 24.0 * 3600.0);
        self
    }
}

/// Reads saved settings. Files from before 0.3.0 know nothing about seasons: those people
/// already picked a look, so nothing changes until Glorp has asked them.
fn parse(json: &str) -> Option<Settings> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    let knows_seasons = value.get("seasonsAsked").is_some();
    let mut settings: Settings = serde_json::from_value(value).ok()?;
    if !knows_seasons {
        settings.follow_seasons = false;
        settings.special_days = false;
        settings.seasons_asked = false;
    }
    Some(settings)
}

fn settings_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("settings.json"))
}

/// `None` for someone new.
pub fn load(app: &AppHandle) -> Option<Settings> {
    settings_path(app).and_then(|p| store::load(&p, parse)).map(Settings::sanitized)
}

pub fn save(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let path = settings_path(app).ok_or("no config directory")?;
    store::save(&path, || serde_json::to_string_pretty(settings).map_err(|e| e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updating_keeps_the_look_until_asked() {
        let old = parse(r#"{"theme":"glorp-night","hotkey":"F8","intervalMs":25.0}"#).unwrap();
        assert_eq!((old.theme.as_str(), old.hotkey.as_str(), old.interval_ms), ("glorp-night", "F8", 25.0));
        assert!(!old.follow_seasons && !old.special_days && !old.seasons_asked);
    }

    #[test]
    fn choices_about_seasons_survive_a_restart() {
        let mine = Settings { special_days: false, season_seen: "2026-winter".into(), gifts: vec!["star".into()], ..Default::default() };
        let back = parse(&serde_json::to_string(&mine).unwrap()).unwrap();
        assert!(back.follow_seasons && !back.special_days && back.seasons_asked);
        assert_eq!(back.season_seen, "2026-winter");
        assert_eq!(back.gifts, ["star"]);
    }

    #[test]
    fn new_people_get_the_seasons() {
        let new = Settings::default();
        assert!(new.follow_seasons && new.special_days && new.seasons_asked);
    }
}
