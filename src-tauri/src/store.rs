//! Keeps his files safe: whatever happens while saving (a crash, a power cut), either the new or
//! the previous version is still there afterwards.

use serde::de::DeserializeOwned;
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

/// One at a time, or two savers would write into the same new file.
static SAVING: Mutex<()> = Mutex::new(());

fn beside(path: &Path, ending: &str) -> PathBuf {
    path.with_extension(ending)
}

/// The previous version, kept next to the file itself.
fn backup(path: &Path) -> PathBuf {
    beside(path, "backup.json")
}

/// Reads a file with `parse`, or else its backup. One that's there but can't be read is put aside
/// as `.broken.json`, so it's never written over.
pub fn load<T>(path: &Path, parse: impl Fn(&str) -> Option<T>) -> Option<T> {
    let read = |p: &Path| fs::read_to_string(p).ok().and_then(|text| parse(&text));
    if let Some(found) = read(path) {
        return Some(found);
    }
    if path.exists() {
        let _ = fs::rename(path, beside(path, "broken.json"));
    }
    read(&backup(path))
}

pub fn parse<T: DeserializeOwned>(text: &str) -> Option<T> {
    serde_json::from_str(text).ok()
}

/// Saves what `text` gives. That's asked for only once it's this one's turn, so the last to save
/// always saves the latest.
pub fn save(path: &Path, text: impl FnOnce() -> Result<String, String>) -> Result<(), String> {
    let _turn = SAVING.lock().unwrap();
    let text = text()?;
    write(path, &text).map_err(|e| e.to_string())
}

fn write(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let fresh = beside(path, "new.json");
    let mut file = File::create(&fresh)?;
    file.write_all(text.as_bytes())?;
    // Really on the disk, not just on its way there.
    file.sync_all()?;
    drop(file);
    if path.exists() {
        fs::rename(path, backup(path))?;
    }
    fs::rename(&fresh, path)
}

/// Also forgets the previous version.
pub fn save_for_good(path: &Path, text: &str) -> Result<(), String> {
    save(path, || Ok(text.to_owned()))?;
    let _ = fs::remove_file(backup(path));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("glorp-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.join("stats.json")
    }
    const NUMBER: fn(&str) -> Option<u32> = parse::<u32>;

    #[test]
    fn saves_and_loads() {
        let path = folder("plain");
        assert_eq!(load(&path, NUMBER), None);
        for n in ["1", "2"] {
            save(&path, || Ok(n.into())).unwrap();
        }
        assert_eq!(load(&path, NUMBER), Some(2));
        assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "1");
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    /// A power cut can leave a file empty, cut off, or full of zeros.
    #[test]
    fn a_broken_file_comes_back_from_the_backup() {
        for broken in ["", "{\"total", "\0\0\0\0"] {
            let path = folder("broken");
            save(&path, || Ok("41".into())).unwrap();
            save(&path, || Ok("42".into())).unwrap();
            fs::write(&path, broken).unwrap();
            assert_eq!(load(&path, NUMBER), Some(41));
            // Saving again must not put the broken one over the good backup.
            save(&path, || Ok("43".into())).unwrap();
            assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "41");
            assert_eq!(load(&path, NUMBER), Some(43));
            assert_eq!(fs::read_to_string(beside(&path, "broken.json")).unwrap(), broken);
            let _ = fs::remove_dir_all(path.parent().unwrap());
        }
    }

    /// Stopped right between putting the old one aside and the new one in place.
    #[test]
    fn a_missing_file_comes_back_from_the_backup() {
        let path = folder("missing");
        save(&path, || Ok("7".into())).unwrap();
        fs::rename(&path, backup(&path)).unwrap();
        assert_eq!(load(&path, NUMBER), Some(7));
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn starting_over_keeps_nothing() {
        let path = folder("reset");
        save(&path, || Ok("7".into())).unwrap();
        save_for_good(&path, "0").unwrap();
        assert_eq!(load(&path, NUMBER), Some(0));
        assert!(!backup(&path).exists());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
