//! Small, local preference store.
//!
//! The persisted values are theme, accent, scan-folder remembering, the last
//! folder, and the mock sweep-engine switches. The config is a JSON file in the
//! platform config directory, written atomically.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const ACCENTS: [u32; 5] = [0xE85D3F, 0x0EA5E9, 0x10B981, 0x8B5CF6, 0xF59E0B];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub dark: bool,
    pub accent: u32,
    pub remember_scan_folder: bool,
    pub last_scan_folder: Option<PathBuf>,
    pub prefer_cli: bool,
    pub fallback_direct: bool,
    pub use_trash: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            dark: true,
            accent: 0xE85D3F,
            remember_scan_folder: true,
            last_scan_folder: None,
            prefer_cli: true,
            fallback_direct: true,
            use_trash: false,
        }
    }
}

impl Prefs {
    pub fn load() -> Self {
        load_from(&config_path()).unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        save_to(&config_path(), self)
    }

    /// The folder to show on launch. A saved folder is only used while
    /// `remember_scan_folder` is on and the directory still exists.
    pub fn resolved_scan_folder(&self) -> PathBuf {
        if self.remember_scan_folder
            && let Some(path) = &self.last_scan_folder
            && path.is_dir()
        {
            return path.clone();
        }
        default_scan_folder()
    }
}

fn config_path() -> PathBuf {
    dirs::config_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("sweep_box")
        .join("settings.json")
}

fn load_from(path: &Path) -> Option<Prefs> {
    let contents = fs::read_to_string(path).ok()?;
    serde_json::from_str(&contents).ok()
}

fn save_to(path: &Path, prefs: &Prefs) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("could not create {}: {error}", parent.display()))?;
    }

    let json = serde_json::to_vec_pretty(prefs).map_err(|error| error.to_string())?;
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, json)
        .map_err(|error| format!("could not write {}: {error}", temp.display()))?;
    fs::rename(&temp, path)
        .map_err(|error| format!("could not replace {}: {error}", path.display()))
}

/// Default to the common macOS developer folder when it exists, otherwise the
/// user's home directory.
pub fn default_scan_folder() -> PathBuf {
    let Some(home) = dirs::home_dir() else {
        return PathBuf::from(".");
    };
    let developer = home.join("Developer");
    if developer.is_dir() { developer } else { home }
}

/// Render a path with the home directory shortened to `~`.
pub fn display_path(path: &Path) -> String {
    let Some(home) = dirs::home_dir() else {
        return path.display().to_string();
    };

    match path.strip_prefix(&home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("sweep_box_prefs_{stamp}.json"))
    }

    #[test]
    fn prefs_round_trip() {
        let path = temp_path();
        let prefs = Prefs {
            dark: false,
            accent: 0x0EA5E9,
            remember_scan_folder: false,
            last_scan_folder: Some(PathBuf::from("/tmp/sweep-example")),
            prefer_cli: false,
            fallback_direct: false,
            use_trash: true,
        };

        save_to(&path, &prefs).expect("save prefs");
        let loaded = load_from(&path).expect("load prefs");

        assert!(!loaded.dark);
        assert_eq!(loaded.accent, 0x0EA5E9);
        assert!(!loaded.remember_scan_folder);
        assert_eq!(
            loaded.last_scan_folder,
            Some(PathBuf::from("/tmp/sweep-example"))
        );
        assert!(!loaded.prefer_cli);
        assert!(!loaded.fallback_direct);
        assert!(loaded.use_trash);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn legacy_prefs_get_new_defaults() {
        let json = r#"{
            "dark": false,
            "accent": 7826495,
            "remember_scan_folder": true,
            "last_scan_folder": "/tmp/sweep"
        }"#;
        let loaded: Prefs = serde_json::from_str(json).expect("legacy prefs");
        assert!(!loaded.dark);
        assert!(loaded.prefer_cli);
        assert!(loaded.fallback_direct);
        assert!(!loaded.use_trash);
    }

    #[test]
    fn remembering_off_ignores_saved_folder() {
        let prefs = Prefs {
            remember_scan_folder: false,
            last_scan_folder: Some(PathBuf::from("/definitely/not/a/real/folder")),
            ..Prefs::default()
        };
        assert_eq!(prefs.resolved_scan_folder(), default_scan_folder());
    }
}
