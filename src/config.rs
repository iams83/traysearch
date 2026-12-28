use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn default_media_extensions() -> Vec<String> {
    [
        ".aif", ".cda", ".mid", ".midi", ".mp3", ".mpa", ".ogg", ".wav", ".wma", ".3g2", ".3gp",
        ".avi", ".flv", ".h264", ".m4v", ".mkv", ".mov", ".mp4", ".mpg", ".mpeg", ".rm", ".swf",
        ".vob", ".wmv", ".flac", ".webm",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

pub fn appdata_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        PathBuf::from(appdata).join("TraySearch")
    } else if let Ok(profile) = std::env::var("USERPROFILE") {
        PathBuf::from(profile)
            .join("AppData")
            .join("Roaming")
            .join("TraySearch")
    } else {
        PathBuf::from("TraySearch")
    }
}

pub fn preferences_file_path() -> PathBuf {
    appdata_dir().join("Preferences.json")
}

pub fn default_file_shortcuts_path() -> PathBuf {
    appdata_dir().join("TraySearchShortcuts.txt")
}

pub fn default_web_shortcuts_path() -> PathBuf {
    appdata_dir().join("TraySearchURLs.txt")
}

pub fn history_file_path() -> PathBuf {
    appdata_dir().join("History.json")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RawPreferences {
    #[serde(rename = "SearchDialog.EnableAutofocus", default = "default_true")]
    enable_autofocus: bool,

    #[serde(
        rename = "FileSearch.FileShortcuts",
        skip_serializing_if = "Option::is_none"
    )]
    file_shortcuts: Option<String>,

    #[serde(
        rename = "FileSearch.WebShortcuts",
        skip_serializing_if = "Option::is_none"
    )]
    web_shortcuts: Option<String>,

    #[serde(
        rename = "FileSuggestion.EditApplication",
        skip_serializing_if = "Option::is_none"
    )]
    edit_application: Option<String>,

    #[serde(
        rename = "FileSuggestion.MediaPlayerApplication",
        skip_serializing_if = "Option::is_none"
    )]
    media_player_application: Option<String>,

    #[serde(
        rename = "FileSuggestion.MediaPlayerExtensions",
        skip_serializing_if = "Option::is_none"
    )]
    media_player_extensions: Option<Vec<String>>,

    /// Preserves any unknown preferences keys if present.
    #[serde(flatten)]
    extra: Map<String, Value>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone)]
pub struct Preferences {
    pub enable_autofocus: bool,
    pub file_shortcuts_path: PathBuf,
    pub web_shortcuts_path: PathBuf,
    pub edit_application: Option<PathBuf>,
    pub media_player_application: Option<PathBuf>,
    pub media_file_extensions: Vec<String>,
    extra: Map<String, Value>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            enable_autofocus: true,
            file_shortcuts_path: default_file_shortcuts_path(),
            web_shortcuts_path: default_web_shortcuts_path(),
            edit_application: detect_default_edit_application(),
            media_player_application: detect_default_media_player(),
            media_file_extensions: default_media_extensions(),
            extra: Map::new(),
        }
    }
}

impl Preferences {
    pub fn load() -> Self {
        let path = preferences_file_path();
        let Ok(content) = fs::read_to_string(&path) else {
            return Self::default();
        };

        let Ok(raw) = serde_json::from_str::<RawPreferences>(&content) else {
            return Self::default();
        };

        let file_shortcuts_path = raw
            .file_shortcuts
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(default_file_shortcuts_path);

        let web_shortcuts_path = raw
            .web_shortcuts
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(default_web_shortcuts_path);

        let edit_application = raw
            .edit_application
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .or_else(detect_default_edit_application);

        let media_player_application = raw
            .media_player_application
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .or_else(detect_default_media_player);

        let media_file_extensions = raw
            .media_player_extensions
            .filter(|v| !v.is_empty())
            .unwrap_or_else(default_media_extensions);

        Self {
            enable_autofocus: raw.enable_autofocus,
            file_shortcuts_path,
            web_shortcuts_path,
            edit_application,
            media_player_application,
            media_file_extensions,
            extra: raw.extra,
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = preferences_file_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }

        let raw = RawPreferences {
            enable_autofocus: self.enable_autofocus,
            file_shortcuts: self
                .file_shortcuts_path
                .exists()
                .then(|| self.file_shortcuts_path.to_string_lossy().into_owned()),
            web_shortcuts: self
                .web_shortcuts_path
                .exists()
                .then(|| self.web_shortcuts_path.to_string_lossy().into_owned()),
            edit_application: self
                .edit_application
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned()),
            media_player_application: self
                .media_player_application
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned()),
            media_player_extensions: None,
            extra: self.extra.clone(),
        };

        let json = serde_json::to_string_pretty(&raw).map_err(|e| e.to_string())?;
        fs::write(&path, json).map_err(|e| e.to_string())
    }

    pub fn is_media_file(&self, path: &Path) -> bool {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            return false;
        };
        let lower = name.to_lowercase();
        self.media_file_extensions
            .iter()
            .any(|ext| lower.ends_with(&ext.to_lowercase()))
    }

    pub fn dir_contains_media_files(&self, dir: &Path) -> bool {
        if self.media_player_application.is_none() || !dir.is_dir() {
            return false;
        }
        let Ok(entries) = fs::read_dir(dir) else {
            return false;
        };
        for entry in entries.flatten().take(256) {
            let p = entry.path();
            if p.is_file() && self.is_media_file(&p) {
                return true;
            }
        }
        false
    }
}

pub fn detect_git_bash() -> Option<PathBuf> {
    let candidates = [
        r"C:\Program Files\Git\git-bash.exe",
        r"C:\Program Files (x86)\Git\git-bash.exe",
    ];
    for c in candidates {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn detect_default_edit_application() -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from(r"C:\Program Files\Notepad++\notepad++.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Notepad++\notepad++.exe"),
        PathBuf::from(r"C:\Program Files\Microsoft VS Code\Code.exe"),
    ];
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(
            PathBuf::from(local)
                .join("Programs")
                .join("Microsoft VS Code")
                .join("Code.exe"),
        );
    }
    candidates.into_iter().find(|p| p.exists())
}

fn detect_default_media_player() -> Option<PathBuf> {
    let candidates = [
        r"C:\Program Files\VideoLAN\VLC\vlc.exe",
        r"C:\Program Files (x86)\VideoLAN\VLC\vlc.exe",
        r"C:\Program Files (x86)\Windows Media Player\wmplayer.exe",
        r"C:\Program Files\Windows Media Player\wmplayer.exe",
    ];
    candidates
        .iter()
        .map(PathBuf::from)
        .find(|p| p.exists())
}
