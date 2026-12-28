use crate::autocompleters::SearchCollector;
use crate::suggestion::Suggestion;

pub fn validate(text: &str) -> Option<Suggestion> {
    if text.trim() == "?" {
        Some(Suggestion::help())
    } else {
        None
    }
}

pub fn autocomplete(collector: &mut SearchCollector, text: &str) {
    if text.trim() == "?" {
        collector.publish(Suggestion::help());
    }
}
