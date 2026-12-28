use crate::config::history_file_path;
use crate::suggestion::{Suggestion, SuggestionKind};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HistoryEntry {
    display_string: String,
    can_be_saved_in_history: bool,
    kind: SuggestionKind,
}

impl HistoryEntry {
    fn from_suggestion(s: &Suggestion) -> Option<Self> {
        if !s.can_be_saved_in_history {
            return None;
        }
        if matches!(s.kind, SuggestionKind::NoSuggestion | SuggestionKind::Exit) {
            return None;
        }
        Some(Self {
            display_string: s.display_string.clone(),
            can_be_saved_in_history: s.can_be_saved_in_history,
            kind: s.kind.clone(),
        })
    }

    fn into_suggestion(self) -> Option<Suggestion> {
        match self.kind {
            SuggestionKind::File { path } => Some(Suggestion::file(
                self.display_string,
                path,
                self.can_be_saved_in_history,
            )),
            SuggestionKind::FileShortcut { path, aliases } => Some(Suggestion::file_shortcut(
                self.display_string,
                path,
                aliases,
                self.can_be_saved_in_history,
            )),
            SuggestionKind::Web { url } => Some(Suggestion::web(self.display_string, url)),
            SuggestionKind::WebShortcut { url, aliases } => {
                Some(Suggestion::web_shortcut(self.display_string, url, aliases))
            }
            SuggestionKind::Calculator { computation } => {
                Some(Suggestion::calculator(computation, self.display_string))
            }
            SuggestionKind::CopyText {
                algorithm,
                original_text,
            } => Some(Suggestion::copy_text(
                algorithm,
                original_text,
                self.display_string,
            )),
            SuggestionKind::Help => Some(Suggestion::help()),
            SuggestionKind::Exit | SuggestionKind::NoSuggestion => None,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct History {
    items: Vec<Suggestion>,
}

impl History {
    pub fn load() -> Self {
        let path = history_file_path();
        let Ok(content) = fs::read_to_string(&path) else {
            return Self::default();
        };
        let Ok(entries) = serde_json::from_str::<Vec<HistoryEntry>>(&content) else {
            return Self::default();
        };
        let items = entries
            .into_iter()
            .filter_map(HistoryEntry::into_suggestion)
            .collect();
        Self { items }
    }

    pub fn save(&self) {
        let path = history_file_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let entries: Vec<HistoryEntry> = self
            .items
            .iter()
            .filter_map(HistoryEntry::from_suggestion)
            .collect();
        if let Ok(json) = serde_json::to_string_pretty(&entries) {
            let _ = fs::write(&path, json);
        }
    }

    pub fn add_first(&mut self, suggestion: Suggestion) {
        self.items.retain(|s| !s.semantic_eq(&suggestion));
        if suggestion.can_be_saved_in_history {
            self.items.insert(0, suggestion);
            // Keep history bounded to a reasonable size
            self.items.truncate(200);
        }
        self.save();
    }

    pub fn remove(&mut self, suggestion: &Suggestion) {
        self.items.retain(|s| !s.semantic_eq(suggestion));
        self.save();
    }

    pub fn contains(&self, suggestion: &Suggestion) -> bool {
        self.items.iter().any(|s| s.semantic_eq(suggestion))
    }

    pub fn clear(&mut self) {
        self.items.clear();
        let _ = fs::remove_file(history_file_path());
    }

    pub fn items(&self) -> &[Suggestion] {
        &self.items
    }
}
