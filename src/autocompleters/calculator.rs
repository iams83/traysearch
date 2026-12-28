use crate::autocompleters::SearchCollector;
use crate::calc;
use crate::suggestion::Suggestion;
use std::collections::HashMap;

#[derive(Default)]
pub struct CalculatorAutocompleter {
    cache: HashMap<String, Suggestion>,
}

impl CalculatorAutocompleter {
    pub fn validate(&self, text: &str) -> Option<Suggestion> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return None;
        }
        if trimmed.parse::<f64>().is_ok() {
            return Some(Suggestion::calculator(
                trimmed.to_string(),
                trimmed.to_string(),
            ));
        }
        None
    }

    pub fn autocomplete(&mut self, collector: &mut SearchCollector, text: &str) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }

        if let Some(cached) = self.cache.get(trimmed) {
            collector.publish(cached.clone());
            return;
        }

        if let Ok(result) = calc::calculate(trimmed) {
            if !result.is_empty() {
                let suggestion = Suggestion::calculator(trimmed.to_string(), result);
                if self.cache.len() > 256 {
                    self.cache.clear();
                }
                self.cache.insert(trimmed.to_string(), suggestion.clone());
                collector.publish(suggestion);
            }
        }
    }
}
