use crate::autocompleters::file::is_path_start;
use crate::autocompleters::SearchCollector;
use crate::i18n::{tr, Msg};
use crate::suggestion::Suggestion;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CopyTextAlgorithm {
    CapitalCase,
    LowerCase,
    UpperCase,
    LowerCamelCase,
    UpperCamelCase,
    LowerUnderscores,
    UpperUnderscores,
    CString,
}

impl CopyTextAlgorithm {
    pub const ALL: &'static [CopyTextAlgorithm] = &[
        CopyTextAlgorithm::CapitalCase,
        CopyTextAlgorithm::LowerCase,
        CopyTextAlgorithm::UpperCase,
        CopyTextAlgorithm::LowerCamelCase,
        CopyTextAlgorithm::UpperCamelCase,
        CopyTextAlgorithm::LowerUnderscores,
        CopyTextAlgorithm::UpperUnderscores,
        CopyTextAlgorithm::CString,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CopyTextAlgorithm::CapitalCase => tr(Msg::TextCapitalCase),
            CopyTextAlgorithm::LowerCase => tr(Msg::TextLowerCase),
            CopyTextAlgorithm::UpperCase => tr(Msg::TextUpperCase),
            CopyTextAlgorithm::LowerCamelCase => tr(Msg::TextLowerCamelCase),
            CopyTextAlgorithm::UpperCamelCase => tr(Msg::TextUpperCamelCase),
            CopyTextAlgorithm::LowerUnderscores => tr(Msg::TextLowerUnderscores),
            CopyTextAlgorithm::UpperUnderscores => tr(Msg::TextUpperUnderscores),
            CopyTextAlgorithm::CString => tr(Msg::TextCString),
        }
    }

    pub fn transform(self, text: &str) -> String {
        match self {
            CopyTextAlgorithm::CapitalCase => {
                let mut chars = text.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => {
                        let mut out = first.to_uppercase().to_string();
                        out.push_str(&chars.as_str().to_lowercase());
                        out
                    }
                }
            }
            CopyTextAlgorithm::LowerCase => text.to_lowercase(),
            CopyTextAlgorithm::UpperCase => text.to_uppercase(),
            CopyTextAlgorithm::LowerCamelCase => camel_case(text, false),
            CopyTextAlgorithm::UpperCamelCase => camel_case(text, true),
            CopyTextAlgorithm::LowerUnderscores => underscores(text).to_lowercase(),
            CopyTextAlgorithm::UpperUnderscores => underscores(text).to_uppercase(),
            CopyTextAlgorithm::CString => {
                let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
                format!("\"{escaped}\"")
            }
        }
    }
}

fn separate_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    for ch in text.trim().chars() {
        if ch.is_alphabetic() {
            current.push(ch);
        } else {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
            if ch.is_alphanumeric() || ch == '_' || ch == '$' {
                words.push(ch.to_string());
            }
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

fn underscores(text: &str) -> String {
    separate_words(text).join("_")
}

fn camel_case(text: &str, capital_first: bool) -> String {
    let mut out = String::new();
    for (idx, word) in separate_words(text).into_iter().enumerate() {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            if capital_first || idx > 0 {
                out.push_str(&first.to_uppercase().to_string());
            } else {
                out.push_str(&first.to_lowercase().to_string());
            }
            out.push_str(&chars.as_str().to_lowercase());
        }
    }
    out
}

pub fn autocomplete(collector: &mut SearchCollector, text: &str) {
    let trimmed = text.trim();
    if trimmed.chars().count() < 4
        || separate_words(trimmed).len() < 2
        || collector.contains_any()
    {
        return;
    }

    if !trimmed.chars().any(char::is_alphabetic) {
        return;
    }

    if is_path_start(trimmed) {
        return;
    }

    for &algo in CopyTextAlgorithm::ALL {
        let transformed = algo.transform(trimmed);
        if transformed != trimmed {
            collector.publish(Suggestion::copy_text(
                algo,
                trimmed.to_string(),
                transformed,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_copy_text_algorithms() {
        assert_eq!(
            CopyTextAlgorithm::CapitalCase.transform("hello WORLD"),
            "Hello world"
        );
        assert_eq!(
            CopyTextAlgorithm::LowerCamelCase.transform("Hello World test"),
            "helloWorldTest"
        );
        assert_eq!(
            CopyTextAlgorithm::UpperCamelCase.transform("hello world"),
            "HelloWorld"
        );
        assert_eq!(
            CopyTextAlgorithm::LowerUnderscores.transform("Hello World"),
            "hello_world"
        );
        assert_eq!(
            CopyTextAlgorithm::UpperUnderscores.transform("Hello World"),
            "HELLO_WORLD"
        );
        assert_eq!(
            CopyTextAlgorithm::CString.transform(r#"a\b "c""#),
            r#""a\\b \"c\"""#
        );
    }
}
