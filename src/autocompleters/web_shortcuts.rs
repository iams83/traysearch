use crate::autocompleters::file::simplify_key_name;
use crate::autocompleters::SearchCollector;
use crate::i18n::{tr, Msg};
use crate::suggestion::Suggestion;
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct WebShortcutEntry {
    pub url: String,
    pub display_value: String,
    pub aliases: Vec<String>,
}

impl WebShortcutEntry {
    pub fn to_suggestion(&self) -> Suggestion {
        Suggestion::web_shortcut(
            self.display_value.clone(),
            self.url.clone(),
            self.aliases.clone(),
        )
    }
}

#[derive(Debug, Default)]
pub struct WebShortcutsStore {
    pub config_path: PathBuf,
    last_modified: Option<SystemTime>,
    entries: Vec<WebShortcutEntry>,
}

impl WebShortcutsStore {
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
            let url = line[..tab_idx].trim().to_string();
            let keys_part = line[tab_idx + 1..].trim();
            if url.is_empty() || keys_part.is_empty() {
                continue;
            }

            let aliases: Vec<String> = keys_part
                .split('|')
                .map(|k| k.trim().to_string())
                .filter(|k| !k.is_empty())
                .collect();
            if aliases.is_empty() {
                continue;
            }
            let display_value = aliases[0].clone();

            if let Some(existing) = self
                .entries
                .iter_mut()
                .find(|e| e.url.eq_ignore_ascii_case(&url))
            {
                for a in aliases {
                    if !existing.aliases.contains(&a) {
                        existing.aliases.push(a);
                    }
                }
            } else {
                self.entries.push(WebShortcutEntry {
                    url,
                    display_value,
                    aliases,
                });
            }
        }
    }

    pub fn save(&mut self) {
        self.entries
            .sort_by(|a, b| a.url.to_lowercase().cmp(&b.url.to_lowercase()));

        if let Some(parent) = self.config_path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        let mut out = String::new();
        for entry in &self.entries {
            out.push_str(&format!("{}\t{}\r\n", entry.url, entry.aliases.join("|")));
        }
        let _ = fs::write(&self.config_path, out);
        self.last_modified = fs::metadata(&self.config_path)
            .ok()
            .and_then(|m| m.modified().ok());
    }

    pub fn add_or_update(&mut self, url: String, raw_aliases: &[String]) {
        self.reload_if_changed();
        let aliases: Vec<String> = raw_aliases
            .iter()
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty())
            .collect();
        if aliases.is_empty() {
            return;
        }
        let display_value = aliases[0].clone();

        if let Some(existing) = self
            .entries
            .iter_mut()
            .find(|e| e.url.eq_ignore_ascii_case(&url))
        {
            existing.display_value = display_value;
            existing.aliases = aliases;
        } else {
            self.entries.push(WebShortcutEntry {
                url,
                display_value,
                aliases,
            });
        }
        self.save();
    }

    pub fn remove_by_url(&mut self, url: &str) {
        self.reload_if_changed();
        self.entries.retain(|e| !e.url.eq_ignore_ascii_case(url));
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
            if self.entries.is_empty() && !collector.contains_any() {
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
