//! Keeps Glorp up to date: looks on GitHub for a newer version now and then, and brings it in when
//! he's told to. An update has to be signed with our key, or it's refused.

use serde::Serialize;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::AppState;

/// Not right at the start: the PC is busy enough then, and maybe not online yet.
const FIRST_LOOK: Duration = Duration::from_secs(25);
const LOOK_EVERY: Duration = Duration::from_secs(12 * 3600);
/// After a look that didn't work out, like without internet.
const LOOK_AGAIN: Duration = Duration::from_secs(30 * 60);
const PATIENCE: Duration = Duration::from_secs(20);
/// The ufo needs this long to beam him up.
const BEAM_UP: Duration = Duration::from_millis(2600);

#[derive(Default)]
pub struct Updates {
    found: Mutex<Option<Update>>,
    installing: AtomicBool,
}

impl Updates {
    /// The newer version that's waiting.
    pub fn waiting(&self) -> Option<String> {
        self.found.lock().unwrap().as_ref().map(|u| u.version.clone())
    }
}

/// Looks by himself, for as long as he's allowed to.
pub fn keep_looking(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(FIRST_LOOK);
        loop {
            let may = app.state::<AppState>().settings.lock().unwrap().auto_update;
            let worked = !may || tauri::async_runtime::block_on(look(&app)).is_ok();
            thread::sleep(if may && worked { LOOK_EVERY } else { LOOK_AGAIN });
        }
    });
}

async fn look(app: &AppHandle) -> Result<Option<String>, String> {
    let updates = app.state::<Updates>();
    if updates.installing.load(Ordering::Relaxed) {
        return Ok(updates.waiting());
    }
    let updater = app.updater_builder().timeout(PATIENCE).build().map_err(|e| e.to_string())?;
    let found = updater.check().await.map_err(|e| e.to_string())?;
    let version = found.as_ref().map(|u| u.version.clone());
    let news = version != updates.waiting();
    *updates.found.lock().unwrap() = found;
    if news {
        let _ = app.emit("update-found", version.clone());
    }
    Ok(version)
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<String>, String> {
    look(&app).await
}

#[derive(Clone, Serialize)]
struct Progress {
    percent: u32,
}

/// Fetches the new version and lets its installer take over; that one also starts him again.
/// So this only ever comes back if something went wrong.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    let updates = app.state::<Updates>();
    if app.state::<AppState>().clicker.is_running() {
        return Err("he's still clicking".into());
    }
    let Some(update) = updates.found.lock().unwrap().clone() else {
        return Err("there's nothing new".into());
    };
    if updates.installing.swap(true, Ordering::Relaxed) {
        return Ok(());
    }
    let result = bring_in(&app, update).await;
    updates.installing.store(false, Ordering::Relaxed);
    result
}

async fn bring_in(app: &AppHandle, update: Update) -> Result<(), String> {
    let since = Instant::now();
    let (mut got, mut told) = (0u64, 0);
    let bytes = update
        .download(
            |chunk, all| {
                got += chunk as u64;
                let percent = all.filter(|a| *a > 0).map_or(0, |a| (got * 100 / a).min(100) as u32);
                if percent > told {
                    told = percent;
                    let _ = app.emit("update-progress", Progress { percent });
                }
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        thread::sleep(BEAM_UP.saturating_sub(since.elapsed()));
        // Started by the hotkey in the meantime? Clicking goes first.
        if app.state::<AppState>().clicker.is_running() {
            return Err("he's still clicking".into());
        }
        update.install(bytes).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
