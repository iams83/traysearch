pub mod calculator;
pub mod copy_text;
pub mod exit;
pub mod file;
pub mod file_shortcuts;
pub mod help;
pub mod web;
pub mod web_shortcuts;

use crate::autocompleters::calculator::CalculatorAutocompleter;
use crate::autocompleters::file_shortcuts::FileShortcutsStore;
use crate::autocompleters::web_shortcuts::WebShortcutsStore;
use crate::config::Preferences;
use crate::history::History;
use crate::i18n::{tr1, Msg};
use crate::suggestion::Suggestion;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

pub const MAX_SUGGESTIONS_COUNT: usize = 100;

pub struct SearchCollector<'a> {
    generation: u64,
    current_generation: &'a AtomicU64,
    current_suggestion: Option<&'a Suggestion>,
    results: Vec<Suggestion>,
    truncated: bool,
}

impl<'a> SearchCollector<'a> {
    pub fn new(
        generation: u64,
        current_generation: &'a AtomicU64,
        current_suggestion: Option<&'a Suggestion>,
    ) -> Self {
        Self {
            generation,
            current_generation,
            current_suggestion,
            results: Vec::new(),
            truncated: false,
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.current_generation.load(Ordering::Acquire) != self.generation || self.truncated
    }

    pub fn contains_any(&self) -> bool {
        self.current_suggestion.is_some() || !self.results.is_empty()
    }

    pub fn publish(&mut self, suggestion: Suggestion) {
        if self.is_cancelled() {
            return;
        }
        if let Some(cur) = self.current_suggestion {
            if cur.semantic_eq(&suggestion) {
                return;
            }
        }
        if self.results.iter().any(|s| s.semantic_eq(&suggestion)) {
            return;
        }

        if self.results.len() >= MAX_SUGGESTIONS_COUNT {
            self.results.push(Suggestion::no_suggestion(tr1(
                Msg::TooManySuggestions,
                &MAX_SUGGESTIONS_COUNT.to_string(),
            )));
            self.truncated = true;
            return;
        }

        self.results.push(suggestion);
    }

    pub fn into_results(self) -> Vec<Suggestion> {
        self.results
    }
}

pub struct AppCore {
    pub prefs: Mutex<Preferences>,
    pub history: Mutex<History>,
    pub file_shortcuts: Mutex<FileShortcutsStore>,
    pub web_shortcuts: Mutex<WebShortcutsStore>,
    pub calculator: Mutex<CalculatorAutocompleter>,
    pub search_gen: AtomicU64,
}

impl AppCore {
    pub fn new() -> Arc<Self> {
        let prefs = Preferences::load();
        let file_shortcuts = FileShortcutsStore::new(prefs.file_shortcuts_path.clone());
        let web_shortcuts = WebShortcutsStore::new(prefs.web_shortcuts_path.clone());
        let history = History::load();
        Arc::new(Self {
            prefs: Mutex::new(prefs),
            history: Mutex::new(history),
            file_shortcuts: Mutex::new(file_shortcuts),
            web_shortcuts: Mutex::new(web_shortcuts),
            calculator: Mutex::new(CalculatorAutocompleter::default()),
            search_gen: AtomicU64::new(0),
        })
    }

    /// Synchronous validation of current search bar text (exact match).
    pub fn validate(&self, text: &str) -> Option<Suggestion> {
        if text.is_empty() {
            return None;
        }
        if let Some(s) = self.file_shortcuts.lock().unwrap().validate(text) {
            return Some(s);
        }
        if let Some(s) = file::validate(text) {
            return Some(s);
        }
        if let Some(s) = self.calculator.lock().unwrap().validate(text) {
            return Some(s);
        }
        if let Some(s) = self.web_shortcuts.lock().unwrap().validate(text) {
            return Some(s);
        }
        if let Some(s) = web::validate(text) {
            return Some(s);
        }
        if let Some(s) = help::validate(text) {
            return Some(s);
        }
        if let Some(s) = exit::validate(text) {
            return Some(s);
        }
        None
    }

    /// Runs all 8 autocompleters + history matching for a given search generation.
    pub fn compute_suggestions(
        &self,
        text: &str,
        generation: u64,
        current_suggestion: Option<&Suggestion>,
    ) -> Vec<Suggestion> {
        let mut collector = SearchCollector::new(generation, &self.search_gen, current_suggestion);

        let history_snapshot: Vec<Suggestion> = self.history.lock().unwrap().items().to_vec();

        if text.is_empty() {
            for item in history_snapshot {
                collector.publish(item);
                if collector.is_cancelled() {
                    break;
                }
            }
            return collector.into_results();
        }

        // 1. Matching history entries
        for item in &history_snapshot {
            if collector.is_cancelled() {
                return collector.into_results();
            }
            if let Some(hs) = item.history_suggestion(text) {
                collector.publish(hs);
            }
        }

        // 2. File shortcuts
        if !collector.is_cancelled() {
            self.file_shortcuts
                .lock()
                .unwrap()
                .autocomplete(&mut collector, text);
        }

        // 3. Local files (without SMB)
        if !collector.is_cancelled() {
            file::autocomplete(&mut collector, text);
        }

        // 4. Calculator
        if !collector.is_cancelled() {
            self.calculator
                .lock()
                .unwrap()
                .autocomplete(&mut collector, text);
        }

        // 5. Web shortcuts
        if !collector.is_cancelled() {
            self.web_shortcuts
                .lock()
                .unwrap()
                .autocomplete(&mut collector, text);
        }

        // 6. Direct web URLs
        if !collector.is_cancelled() {
            web::autocomplete(&mut collector, text);
        }

        // 7. Copy text transformations (fallback when no other suggestions exist)
        if !collector.is_cancelled() {
            copy_text::autocomplete(&mut collector, text);
        }

        // 8. Help (?)
        if !collector.is_cancelled() {
            help::autocomplete(&mut collector, text);
        }

        // 9. Exit (exit)
        if !collector.is_cancelled() {
            exit::autocomplete(&mut collector, text);
        }

        collector.into_results()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suggestion::SuggestionKind;

    fn empty_core() -> Arc<AppCore> {
        Arc::new(AppCore {
            prefs: Mutex::new(Preferences::default()),
            history: Mutex::new(History::default()),
            file_shortcuts: Mutex::new(FileShortcutsStore::default()),
            web_shortcuts: Mutex::new(WebShortcutsStore::default()),
            calculator: Mutex::new(CalculatorAutocompleter::default()),
            search_gen: AtomicU64::new(0),
        })
    }

    #[test]
    fn test_all_enabled_autocompleters_integration() {
        let core = empty_core();

        // Help
        let h = core.validate("?").unwrap();
        assert!(matches!(h.kind, SuggestionKind::Help));

        // Exit
        let ex = core.validate("EXIT").unwrap();
        assert!(matches!(ex.kind, SuggestionKind::Exit));

        // Calculator
        let res = core.compute_suggestions("2**8 + 1", 0, None);
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].display_string, "257");

        // Direct web URL
        let w = core.validate("www.rust-lang.org").unwrap();
        assert!(matches!(w.kind, SuggestionKind::Web { .. }));

        // CopyText fallback (8 algorithms, no JiraKey)
        let txt = core.compute_suggestions("hello rust world", 0, None);
        assert_eq!(txt.len(), 7); // LowerCase equals input so skipped, 7 distinct transforms

        // Explicit prefixes (g, b, w) should NOT trigger web search anymore
        let g = core.compute_suggestions("g rust", 0, None);
        assert!(g
            .iter()
            .all(|s| matches!(s.kind, SuggestionKind::CopyText { .. })));

        // SMB paths should NOT produce file suggestions
        let smb = core.compute_suggestions(r"\\server\share", 0, None);
        assert!(smb.is_empty());
    }
}
