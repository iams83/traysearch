use crate::autocompleters::copy_text::CopyTextAlgorithm;
use crate::autocompleters::file::simplify_key_name;
use crate::autocompleters::web::{dot_com_ize, DOMAIN_SUFFIXES_FOR_AUTOCOMPLETION};
use crate::config::{detect_git_bash, Preferences};
use crate::i18n::{tr, tr1, Msg};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modifier {
    None,
    Control,
    Shift,
    Alt,
    ShiftAlt,
    ShiftControl,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum IconId {
    App,
    AppMini,
    Help,
    Lavanda,
    LavandaMini,
    Configuration,
    ConfigurationPressed,
    Shortcut,
    ShortcutPressed,
    NotFound,
    Clipboard,
    FileDetails,
    Edit,
    Media,
    Cmd,
    GitBash,
    Info,
    Calculator,
    Text,
    Browse,
    DefaultBrowser,
    EditApp,
    MediaApp,
    SystemFile(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SuggestionKind {
    File {
        path: PathBuf,
    },
    FileShortcut {
        path: PathBuf,
        #[serde(default)]
        aliases: Vec<String>,
    },
    Web {
        url: String,
    },
    WebShortcut {
        url: String,
        #[serde(default)]
        aliases: Vec<String>,
    },
    Calculator {
        computation: String,
    },
    CopyText {
        algorithm: CopyTextAlgorithm,
        original_text: String,
    },
    Help,
    Exit,
    NoSuggestion,
}

#[derive(Debug, Clone)]
pub struct Suggestion {
    pub display_string: String,
    pub hint: Option<String>,
    pub icon: IconId,
    /// Optional Win32 COLORREF (0x00BBGGRR)
    pub color: Option<u32>,
    /// Optional Win32 COLORREF (0x00BBGGRR)
    pub background: Option<u32>,
    pub can_be_saved_in_history: bool,
    pub can_be_used_for_tabs: bool,
    pub kind: SuggestionKind,
}

/// RGB helper producing Win32 COLORREF (0x00BBGGRR)
pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

pub const COLOR_ERROR_RED: u32 = rgb(178, 0, 0);
pub const COLOR_GRAY: u32 = rgb(128, 128, 128);
pub const COLOR_NO_SUGGESTION_BG: u32 = rgb(250, 250, 190);

#[derive(Debug, Clone)]
pub enum ContextAction {
    OpenFile(PathBuf),
    EditFile(PathBuf),
    OpenCmdHere(PathBuf),
    OpenGitBashHere(PathBuf),
    PlayMedia(PathBuf),
    OpenFileLocation(PathBuf),
    DisplayFileDetails(PathBuf),
    CopyText(String),
    CopyPathAsCString(PathBuf),
    AddFileShortcut { path: PathBuf, default_alias: String },
    AddFileShortcutAs { path: PathBuf, default_alias: String },
    RemoveFileShortcut(PathBuf),
    UpdateFileShortcutAlias { path: PathBuf, current_aliases: Vec<String> },
    BrowseUrl(String),
    AddWebShortcutAs(String),
    RemoveWebShortcut(String),
    UpdateWebShortcutAlias { url: String, current_aliases: Vec<String> },
    OpenHelp,
    ExitApp,
    AddToHistory,
    RemoveFromHistory,
}

#[derive(Debug, Clone)]
pub enum MenuEntry {
    Separator,
    Item {
        label: String,
        icon: Option<IconId>,
        bold: bool,
        action: ContextAction,
    },
}

impl Suggestion {
    pub fn file(display_string: String, path: PathBuf, can_be_saved_in_history: bool) -> Self {
        let exists = path.exists();
        let icon = if exists {
            IconId::SystemFile(path.clone())
        } else {
            IconId::NotFound
        };
        let color = if exists { None } else { Some(COLOR_ERROR_RED) };
        let hint = compute_file_hint(&display_string, &path);

        Self {
            display_string,
            hint,
            icon,
            color,
            background: None,
            can_be_saved_in_history,
            can_be_used_for_tabs: true,
            kind: SuggestionKind::File { path },
        }
    }

    pub fn file_shortcut(
        display_string: String,
        path: PathBuf,
        aliases: Vec<String>,
        can_be_saved_in_history: bool,
    ) -> Self {
        let exists = path.exists();
        let icon = if exists {
            IconId::SystemFile(path.clone())
        } else {
            IconId::NotFound
        };
        let color = if exists { None } else { Some(COLOR_ERROR_RED) };
        let hint = compute_file_hint(&display_string, &path);

        Self {
            display_string,
            hint,
            icon,
            color,
            background: None,
            can_be_saved_in_history,
            can_be_used_for_tabs: true,
            kind: SuggestionKind::FileShortcut { path, aliases },
        }
    }

    pub fn web(display_string: String, url: String) -> Self {
        Self {
            display_string,
            hint: Some(url.clone()),
            icon: IconId::DefaultBrowser,
            color: None,
            background: None,
            can_be_saved_in_history: true,
            can_be_used_for_tabs: false,
            kind: SuggestionKind::Web { url },
        }
    }

    pub fn web_shortcut(display_string: String, url: String, aliases: Vec<String>) -> Self {
        Self {
            display_string,
            hint: Some(url.clone()),
            icon: IconId::DefaultBrowser,
            color: None,
            background: None,
            can_be_saved_in_history: true,
            can_be_used_for_tabs: true,
            kind: SuggestionKind::WebShortcut { url, aliases },
        }
    }

    pub fn calculator(computation: String, value: String) -> Self {
        Self {
            display_string: value,
            hint: Some(format!("= {computation}")),
            icon: IconId::Calculator,
            color: None,
            background: None,
            can_be_saved_in_history: true,
            can_be_used_for_tabs: false,
            kind: SuggestionKind::Calculator { computation },
        }
    }

    pub fn copy_text(algorithm: CopyTextAlgorithm, original_text: String, transformed: String) -> Self {
        Self {
            display_string: transformed,
            hint: Some(format!("= {}", algorithm.label())),
            icon: IconId::Text,
            color: None,
            background: None,
            can_be_saved_in_history: true,
            can_be_used_for_tabs: false,
            kind: SuggestionKind::CopyText {
                algorithm,
                original_text,
            },
        }
    }

    pub fn help() -> Self {
        Self {
            display_string: "?".to_string(),
            hint: Some(format!("= {}", tr(Msg::ReferenceTitle))),
            icon: IconId::Help,
            color: None,
            background: None,
            can_be_saved_in_history: true,
            can_be_used_for_tabs: false,
            kind: SuggestionKind::Help,
        }
    }

    pub fn exit() -> Self {
        Self {
            display_string: "Exit".to_string(),
            hint: Some(format!("= {}", tr(Msg::ExitHint))),
            icon: IconId::AppMini,
            color: None,
            background: None,
            can_be_saved_in_history: false,
            can_be_used_for_tabs: false,
            kind: SuggestionKind::Exit,
        }
    }

    pub fn no_suggestion(display_string: String) -> Self {
        Self {
            display_string,
            hint: None,
            icon: IconId::Info,
            color: Some(COLOR_GRAY),
            background: Some(COLOR_NO_SUGGESTION_BG),
            can_be_saved_in_history: false,
            can_be_used_for_tabs: false,
            kind: SuggestionKind::NoSuggestion,
        }
    }

    pub fn semantic_eq(&self, other: &Suggestion) -> bool {
        match (&self.kind, &other.kind) {
            (
                SuggestionKind::File { path: p1 } | SuggestionKind::FileShortcut { path: p1, .. },
                SuggestionKind::File { path: p2 } | SuggestionKind::FileShortcut { path: p2, .. },
            ) => {
                let c1 = normalize_path_for_cmp(p1);
                let c2 = normalize_path_for_cmp(p2);
                simplify_key_name(&c1) == simplify_key_name(&c2)
                    && simplify_key_name(&self.display_string)
                        == simplify_key_name(&other.display_string)
            }
            (
                SuggestionKind::Web { url: u1 } | SuggestionKind::WebShortcut { url: u1, .. },
                SuggestionKind::Web { url: u2 } | SuggestionKind::WebShortcut { url: u2, .. },
            ) => u1.eq_ignore_ascii_case(u2),
            (
                SuggestionKind::Calculator { computation: c1 },
                SuggestionKind::Calculator { computation: c2 },
            ) => c1 == c2,
            (SuggestionKind::CopyText { .. }, SuggestionKind::CopyText { .. }) => {
                self.display_string == other.display_string
            }
            (SuggestionKind::Help, SuggestionKind::Help) => true,
            (SuggestionKind::Exit, SuggestionKind::Exit) => true,
            (SuggestionKind::NoSuggestion, SuggestionKind::NoSuggestion) => {
                self.display_string == other.display_string
            }
            _ => false,
        }
    }

    /// Double-Tab expansion (e.g. shortcut -> full path or full URL).
    pub fn expand(&self) -> Option<Suggestion> {
        match &self.kind {
            SuggestionKind::File { path } | SuggestionKind::FileShortcut { path, .. } => {
                let mut s = path.to_string_lossy().into_owned();
                if path.is_dir() && !s.ends_with('\\') {
                    s.push('\\');
                }
                Some(Suggestion::file(
                    s,
                    path.clone(),
                    self.can_be_saved_in_history,
                ))
            }
            SuggestionKind::WebShortcut { url, .. } => Some(Suggestion::web(url.clone(), url.clone())),
            _ => None,
        }
    }

    /// Completes trailing backslash on directory paths before saving/running.
    pub fn complete_suggestion(&self) -> Suggestion {
        match &self.kind {
            SuggestionKind::File { path } => {
                let p_str = normalize_path_for_cmp(path);
                let d_str = normalize_path_for_cmp(Path::new(&self.display_string));
                if p_str.eq_ignore_ascii_case(&d_str) || self.display_string.contains('%') {
                    let mut ds = self.display_string.clone();
                    if path.is_dir() && !ds.ends_with('\\') {
                        ds.push('\\');
                    }
                    return Suggestion::file(ds, path.clone(), self.can_be_saved_in_history);
                }
                self.clone()
            }
            _ => self.clone(),
        }
    }

    pub fn history_suggestion(&self, text: &str) -> Option<Suggestion> {
        let lower_text = text.to_lowercase();
        match &self.kind {
            SuggestionKind::File { path } | SuggestionKind::FileShortcut { path, .. } => {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if name.len() > text.len() && name.to_lowercase().starts_with(&lower_text) {
                        return Some(self.clone());
                    }
                }
                if self.display_string.len() > text.len()
                    && self.display_string.to_lowercase().starts_with(&lower_text)
                {
                    let rest = &self.display_string[text.len()..];
                    if let Some(rel_idx) = rest.get(1..).and_then(|r| r.find('\\')) {
                        let cut = text.len() + 1 + rel_idx + 1;
                        let prefix_path = &self.display_string[..cut];
                        let p = PathBuf::from(prefix_path);
                        let mut ds = prefix_path.to_string();
                        if p.is_dir() && !ds.ends_with('\\') {
                            ds.push('\\');
                        }
                        return Some(Suggestion::file(ds, p, self.can_be_saved_in_history));
                    }
                    return Some(self.clone());
                }
                None
            }
            _ => {
                if self.display_string.len() > text.len()
                    && self.display_string.to_lowercase().starts_with(&lower_text)
                {
                    Some(self.clone())
                } else {
                    None
                }
            }
        }
    }

    pub fn default_alias_name(path: &Path) -> String {
        path.file_stem()
            .or_else(|| path.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("shortcut")
            .to_string()
    }

    pub fn primary_action(&self, modifier: Modifier, prefs: &Preferences) -> Option<ContextAction> {
        match &self.kind {
            SuggestionKind::File { path } | SuggestionKind::FileShortcut { path, .. } => {
                match modifier {
                    Modifier::ShiftAlt => {
                        if detect_git_bash().is_some() {
                            Some(ContextAction::OpenGitBashHere(path.clone()))
                        } else {
                            None
                        }
                    }
                    Modifier::ShiftControl => {
                        if prefs.media_player_application.is_some()
                            && (prefs.is_media_file(path) || prefs.dir_contains_media_files(path))
                        {
                            Some(ContextAction::PlayMedia(path.clone()))
                        } else {
                            None
                        }
                    }
                    Modifier::Control => Some(ContextAction::OpenFileLocation(path.clone())),
                    Modifier::Shift => {
                        if path.is_dir() {
                            Some(ContextAction::OpenCmdHere(path.clone()))
                        } else {
                            Some(ContextAction::EditFile(path.clone()))
                        }
                    }
                    Modifier::Alt => Some(ContextAction::DisplayFileDetails(path.clone())),
                    Modifier::None => Some(ContextAction::OpenFile(path.clone())),
                }
            }
            SuggestionKind::Web { url } | SuggestionKind::WebShortcut { url, .. } => {
                match modifier {
                    Modifier::Control => {
                        if let Some(dot_com) = dot_com_ize(&self.display_string, url, ".com") {
                            if let SuggestionKind::Web { url: new_url } = dot_com.kind {
                                return Some(ContextAction::BrowseUrl(new_url));
                            }
                        }
                        Some(ContextAction::BrowseUrl(url.clone()))
                    }
                    Modifier::Shift => {
                        if let Some(dot_es) = dot_com_ize(&self.display_string, url, ".es") {
                            if let SuggestionKind::Web { url: new_url } = dot_es.kind {
                                return Some(ContextAction::BrowseUrl(new_url));
                            }
                        }
                        Some(ContextAction::BrowseUrl(url.clone()))
                    }
                    _ => Some(ContextAction::BrowseUrl(url.clone())),
                }
            }
            SuggestionKind::Calculator { .. } | SuggestionKind::CopyText { .. } => {
                Some(ContextAction::CopyText(self.display_string.clone()))
            }
            SuggestionKind::Help => Some(ContextAction::OpenHelp),
            SuggestionKind::Exit => Some(ContextAction::ExitApp),
            SuggestionKind::NoSuggestion => None,
        }
    }

    pub fn context_menu(&self, prefs: &Preferences, in_history: bool) -> Vec<MenuEntry> {
        let mut items = Vec::new();
        match &self.kind {
            SuggestionKind::File { path } | SuggestionKind::FileShortcut { path, .. } => {
                let is_shortcut = matches!(self.kind, SuggestionKind::FileShortcut { .. });
                let aliases = match &self.kind {
                    SuggestionKind::FileShortcut { aliases, .. } => aliases.clone(),
                    _ => Vec::new(),
                };

                items.push(MenuEntry::Item {
                    label: tr1(Msg::OpenFile, &self.display_string),
                    icon: Some(self.icon.clone()),
                    bold: true,
                    action: ContextAction::OpenFile(path.clone()),
                });

                if !path.is_dir() {
                    items.push(MenuEntry::Item {
                        label: tr1(Msg::EditFile, &self.display_string),
                        icon: Some(IconId::EditApp),
                        bold: false,
                        action: ContextAction::EditFile(path.clone()),
                    });
                    if prefs.media_player_application.is_some() && prefs.is_media_file(path) {
                        items.push(MenuEntry::Item {
                            label: tr1(Msg::PlayMediaFile, &self.display_string),
                            icon: Some(IconId::MediaApp),
                            bold: false,
                            action: ContextAction::PlayMedia(path.clone()),
                        });
                    }
                } else {
                    items.push(MenuEntry::Item {
                        label: tr1(Msg::OpenCmdHere, &self.display_string),
                        icon: Some(IconId::Cmd),
                        bold: false,
                        action: ContextAction::OpenCmdHere(path.clone()),
                    });
                    if detect_git_bash().is_some() {
                        items.push(MenuEntry::Item {
                            label: tr1(Msg::OpenGitBashHere, &self.display_string),
                            icon: Some(IconId::GitBash),
                            bold: false,
                            action: ContextAction::OpenGitBashHere(path.clone()),
                        });
                    }
                    if prefs.dir_contains_media_files(path) {
                        items.push(MenuEntry::Item {
                            label: tr1(Msg::PlayMediaFolder, &self.display_string),
                            icon: Some(IconId::MediaApp),
                            bold: false,
                            action: ContextAction::PlayMedia(path.clone()),
                        });
                    }
                }

                if let Some(parent) = path.parent() {
                    let parent_str = parent.to_string_lossy();
                    if !parent_str.is_empty() {
                        items.push(MenuEntry::Item {
                            label: tr1(Msg::OpenFileLocation, &parent_str),
                            icon: Some(IconId::SystemFile(parent.to_path_buf())),
                            bold: false,
                            action: ContextAction::OpenFileLocation(path.clone()),
                        });
                    }
                }

                items.push(MenuEntry::Item {
                    label: tr1(Msg::DisplayFileDetails, &self.display_string),
                    icon: Some(IconId::FileDetails),
                    bold: false,
                    action: ContextAction::DisplayFileDetails(path.clone()),
                });

                items.push(MenuEntry::Separator);

                items.push(MenuEntry::Item {
                    label: tr1(Msg::CopyPathToClipboard, &self.display_string),
                    icon: Some(IconId::Clipboard),
                    bold: false,
                    action: ContextAction::CopyText(path.to_string_lossy().into_owned()),
                });
                items.push(MenuEntry::Item {
                    label: tr1(Msg::CopyPathToClipboardAsCString, &self.display_string),
                    icon: Some(IconId::Clipboard),
                    bold: false,
                    action: ContextAction::CopyPathAsCString(path.clone()),
                });

                items.push(MenuEntry::Separator);

                if is_shortcut {
                    items.push(MenuEntry::Item {
                        label: tr1(Msg::RemoveShortcut, &self.display_string),
                        icon: Some(IconId::ShortcutPressed),
                        bold: false,
                        action: ContextAction::RemoveFileShortcut(path.clone()),
                    });
                    items.push(MenuEntry::Item {
                        label: tr1(Msg::UpdateShortcutAlias, &Self::default_alias_name(path)),
                        icon: Some(IconId::ShortcutPressed),
                        bold: false,
                        action: ContextAction::UpdateFileShortcutAlias {
                            path: path.clone(),
                            current_aliases: aliases,
                        },
                    });
                } else {
                    let default_alias = Self::default_alias_name(path);
                    items.push(MenuEntry::Item {
                        label: tr1(Msg::AddShortcut, &default_alias),
                        icon: Some(IconId::ShortcutPressed),
                        bold: false,
                        action: ContextAction::AddFileShortcut {
                            path: path.clone(),
                            default_alias: default_alias.clone(),
                        },
                    });
                    items.push(MenuEntry::Item {
                        label: tr1(Msg::AddShortcutAs, &default_alias),
                        icon: Some(IconId::ShortcutPressed),
                        bold: false,
                        action: ContextAction::AddFileShortcutAs {
                            path: path.clone(),
                            default_alias,
                        },
                    });
                }
            }
            SuggestionKind::Web { url } | SuggestionKind::WebShortcut { url, .. } => {
                let is_shortcut = matches!(self.kind, SuggestionKind::WebShortcut { .. });
                let aliases = match &self.kind {
                    SuggestionKind::WebShortcut { aliases, .. } => aliases.clone(),
                    _ => Vec::new(),
                };

                items.push(MenuEntry::Item {
                    label: tr1(Msg::BrowseUrl, &self.display_string),
                    icon: Some(IconId::Browse),
                    bold: true,
                    action: ContextAction::BrowseUrl(url.clone()),
                });

                for suffix in DOMAIN_SUFFIXES_FOR_AUTOCOMPLETION {
                    if let Some(dot) = dot_com_ize(&self.display_string, url, suffix) {
                        if let SuggestionKind::Web { url: dot_url } = dot.kind {
                            items.push(MenuEntry::Item {
                                label: tr1(Msg::BrowseUrl, &dot.display_string),
                                icon: Some(IconId::Browse),
                                bold: false,
                                action: ContextAction::BrowseUrl(dot_url),
                            });
                        }
                    }
                }

                items.push(MenuEntry::Item {
                    label: tr(Msg::CopyUrlToClipboard).to_string(),
                    icon: Some(IconId::Clipboard),
                    bold: false,
                    action: ContextAction::CopyText(url.clone()),
                });

                items.push(MenuEntry::Separator);

                if is_shortcut {
                    items.push(MenuEntry::Item {
                        label: tr1(Msg::RemoveShortcut, &self.display_string),
                        icon: Some(IconId::ShortcutPressed),
                        bold: false,
                        action: ContextAction::RemoveWebShortcut(url.clone()),
                    });
                    items.push(MenuEntry::Item {
                        label: tr(Msg::UpdateShortcutAlias).to_string(),
                        icon: Some(IconId::ShortcutPressed),
                        bold: false,
                        action: ContextAction::UpdateWebShortcutAlias {
                            url: url.clone(),
                            current_aliases: aliases,
                        },
                    });
                } else {
                    items.push(MenuEntry::Item {
                        label: tr(Msg::AddShortcutAs).to_string(),
                        icon: Some(IconId::ShortcutPressed),
                        bold: false,
                        action: ContextAction::AddWebShortcutAs(url.clone()),
                    });
                }
            }
            SuggestionKind::Calculator { .. } | SuggestionKind::CopyText { .. } => {
                items.push(MenuEntry::Item {
                    label: tr1(Msg::CopyResultToClipboard, &self.display_string),
                    icon: Some(self.icon.clone()),
                    bold: true,
                    action: ContextAction::CopyText(self.display_string.clone()),
                });
            }
            SuggestionKind::Help => {
                items.push(MenuEntry::Item {
                    label: tr(Msg::Reference).to_string(),
                    icon: Some(IconId::Help),
                    bold: true,
                    action: ContextAction::OpenHelp,
                });
            }
            SuggestionKind::Exit => {
                items.push(MenuEntry::Item {
                    label: tr(Msg::ExitTraySearch).to_string(),
                    icon: Some(IconId::AppMini),
                    bold: true,
                    action: ContextAction::ExitApp,
                });
            }
            SuggestionKind::NoSuggestion => {}
        }

        if self.can_be_saved_in_history && !items.is_empty() {
            items.push(MenuEntry::Separator);
            if in_history {
                items.push(MenuEntry::Item {
                    label: tr(Msg::RemoveFromHistory).to_string(),
                    icon: None,
                    bold: false,
                    action: ContextAction::RemoveFromHistory,
                });
            } else {
                items.push(MenuEntry::Item {
                    label: tr(Msg::AddToHistory).to_string(),
                    icon: None,
                    bold: false,
                    action: ContextAction::AddToHistory,
                });
            }
        }

        items
    }
}

fn compute_file_hint(display_string: &str, path: &Path) -> Option<String> {
    let p_norm = normalize_path_for_cmp(path);
    let d_norm = normalize_path_for_cmp(Path::new(display_string));
    if !p_norm.eq_ignore_ascii_case(&d_norm) || display_string.contains('%') {
        let mut s = path.to_string_lossy().into_owned();
        if path.is_dir() && !s.ends_with('\\') {
            s.push('\\');
        }
        Some(s)
    } else {
        None
    }
}

pub fn normalize_path_for_cmp(path: &Path) -> String {
    let s = path.to_string_lossy().replace('/', "\\");
    if s.len() > 3 && s.ends_with('\\') {
        s.trim_end_matches('\\').to_string()
    } else {
        s
    }
}
