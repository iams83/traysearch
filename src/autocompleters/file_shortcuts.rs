use crate::autocompleters::file::{get_file_from_text, simplify_key_name};
use crate::autocompleters::SearchCollector;
use crate::i18n::{tr, Msg};
use crate::suggestion::{normalize_path_for_cmp, Suggestion};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct FileShortcutEntry {
    pub path: PathBuf,
    pub display_value: String,
    pub aliases: Vec<String>,
    pub can_be_saved_in_history: bool,
}

impl FileShortcutEntry {
    pub fn to_suggestion(&self) -> Suggestion {
        Suggestion::file_shortcut(
            self.display_value.clone(),
            self.path.clone(),
            self.aliases.clone(),
            self.can_be_saved_in_history,
        )
    }
}

#[derive(Debug, Default)]
pub struct FileShortcutsStore {
    pub config_path: PathBuf,
    last_modified: Option<SystemTime>,
    entries: Vec<FileShortcutEntry>,
}

impl FileShortcutsStore {
    pub fn new(config_path: PathBuf) -> Self {
        let mut store = Self {
            config_path,
            last_modified: None,
            entries: Vec::new(),
        };
        store.reload_if_changed();
        store
    }

    pub fn reload_if_changed(&mut self) {
        if !self.config_path.exists() {
            return;
        }
        let mtime = fs::metadata(&self.config_path)
            .ok()
            .and_then(|m| m.modified().ok());
        if mtime.is_some() && mtime == self.last_modified {
            return;
        }
        self.last_modified = mtime;

        let Ok(content) = fs::read_to_string(&self.config_path) else {
            return;
        };

        self.entries.clear();
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some(tab_idx) = line.find('\t') else {
                continue;
            };
            let path_part = line[..tab_idx].trim();
            let keys_part = line[tab_idx + 1..].trim();
            if path_part.is_empty() || keys_part.is_empty() {
                continue;
            }

            let path = get_file_from_text(path_part);
            let first_raw = keys_part.split('|').next().unwrap_or("").trim();
            let can_be_saved = !first_raw.starts_with('*');
            let display_value = first_raw.trim_start_matches('*').trim().to_string();
            if display_value.is_empty() {
                continue;
            }

            let new_aliases: Vec<String> = keys_part
                .split('|')
                .map(|k| k.trim().trim_start_matches('*').trim().to_string())
                .filter(|k| !k.is_empty())
                .collect();

            if let Some(existing) = self.entries.iter_mut().find(|e| {
                normalize_path_for_cmp(&e.path).eq_ignore_ascii_case(&normalize_path_for_cmp(&path))
                    && simplify_key_name(&e.display_value) == simplify_key_name(&display_value)
            }) {
                for a in new_aliases {
                    if !existing.aliases.contains(&a) {
                        existing.aliases.push(a);
                    }
                }
            } else {
                self.entries.push(FileShortcutEntry {
                    path,
                    display_value,
                    aliases: new_aliases,
                    can_be_saved_in_history: can_be_saved,
                });
            }
        }
    }

    pub fn save(&mut self) {
        self.entries.sort_by(|a, b| {
            normalize_path_for_cmp(&a.path)
                .to_lowercase()
                .cmp(&normalize_path_for_cmp(&b.path).to_lowercase())
        });

        if let Some(parent) = self.config_path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        let mut out = String::new();
        for entry in &self.entries {
            let prefix = if entry.can_be_saved_in_history { "" } else { "*" };
            out.push_str(&format!(
                "{}\t{}{}\r\n",
                entry.path.to_string_lossy(),
                prefix,
                entry.aliases.join("|")
            ));
        }
        let _ = fs::write(&self.config_path, out);
        self.last_modified = fs::metadata(&self.config_path)
            .ok()
            .and_then(|m| m.modified().ok());
    }

    pub fn add_or_update(&mut self, path: PathBuf, raw_aliases: &[String]) {
        self.reload_if_changed();
        let cleaned: Vec<String> = raw_aliases
            .iter()
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty())
            .collect();
        if cleaned.is_empty() {
            return;
        }
        let can_be_saved = !cleaned[0].starts_with('*');
        let aliases: Vec<String> = cleaned
            .into_iter()
            .map(|a| a.trim_start_matches('*').trim().to_string())
            .filter(|a| !a.is_empty())
            .collect();
        if aliases.is_empty() {
            return;
        }
        let display_value = aliases[0].clone();
        let target_norm = normalize_path_for_cmp(&path);

        if let Some(existing) = self
            .entries
            .iter_mut()
            .find(|e| normalize_path_for_cmp(&e.path).eq_ignore_ascii_case(&target_norm))
        {
            existing.display_value = display_value;
            existing.aliases = aliases;
            existing.can_be_saved_in_history = can_be_saved;
        } else {
            self.entries.push(FileShortcutEntry {
                path,
                display_value,
                aliases,
                can_be_saved_in_history: can_be_saved,
            });
        }
        self.save();
    }

    pub fn remove_by_path(&mut self, path: &Path) {
        self.reload_if_changed();
        let target_norm = normalize_path_for_cmp(path);
        self.entries
            .retain(|e| !normalize_path_for_cmp(&e.path).eq_ignore_ascii_case(&target_norm));
        self.save();
    }

    pub fn validate(&mut self, text: &str) -> Option<Suggestion> {
        self.reload_if_changed();
        let trimmed = text.trim_end();
        if trimmed.is_empty() {
            return None;
        }
        let simplified = simplify_key_name(trimmed);
        for entry in &self.entries {
            for alias in &entry.aliases {
                if simplify_key_name(alias) == simplified {
                    return Some(entry.to_suggestion());
                }
            }
        }
        None
    }

    pub fn autocomplete(&mut self, collector: &mut SearchCollector, text: &str) {
        self.reload_if_changed();
        if text.is_empty() {
            return;
        }
        if text == "*" {
            if self.entries.is_empty() {
                collector.publish(Suggestion::no_suggestion(
                    tr(Msg::NoShortcutsSuggestion).to_string(),
                ));
            } else {
                for entry in &self.entries {
                    collector.publish(entry.to_suggestion());
                    if collector.is_cancelled() {
                        return;
                    }
                }
            }
            return;
        }

        let simplified = simplify_key_name(text);
        for entry in &self.entries {
            for alias in &entry.aliases {
                let sa = simplify_key_name(alias);
                if sa != simplified && sa.starts_with(&simplified) {
                    collector.publish(entry.to_suggestion());
                    break;
                }
                if collector.is_cancelled() {
                    return;
                }
            }
        }
    }
}
