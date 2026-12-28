use crate::autocompleters::SearchCollector;
use crate::suggestion::Suggestion;

pub fn validate(text: &str) -> Option<Suggestion> {
    if text.trim().eq_ignore_ascii_case("exit") {
        Some(Suggestion::exit())
    } else {
        None
    }
}

pub fn autocomplete(collector: &mut SearchCollector, text: &str) {
    if text.trim().eq_ignore_ascii_case("exit") {
        collector.publish(Suggestion::exit());
    }
}
