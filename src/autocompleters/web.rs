use crate::autocompleters::SearchCollector;
use crate::suggestion::Suggestion;

pub const ALL_DOMAIN_SUFFIXES: &[&str] = &[
    ".com", ".org", ".net", ".int", ".edu", ".gov", ".mil", ".es",
];

pub const DOMAIN_SUFFIXES_FOR_AUTOCOMPLETION: &[&str] = &[".com", ".org", ".net"];

pub fn validate(text: &str) -> Option<Suggestion> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) {
        return None;
    }

    let lower = trimmed.to_lowercase();
    let url = if lower.starts_with("http://") || lower.starts_with("https://") {
        trimmed.to_string()
    } else if lower.starts_with("www.") && lower.len() > 8 {
        format!("https://{trimmed}")
    } else if ALL_DOMAIN_SUFFIXES.iter().any(|s| lower.ends_with(s)) && trimmed.len() > 4 {
        format!("https://{trimmed}")
    } else {
        return None;
    };

    if !is_valid_url_basic(&url) {
        return None;
    }

    Some(Suggestion::web(url.clone(), url))
}

pub fn autocomplete(collector: &mut SearchCollector, text: &str) {
    let trimmed = text.trim();
    if let Some(suggestion) = validate(trimmed) {
        let base_url = suggestion.display_string.clone();
        collector.publish(suggestion);
        for suffix in DOMAIN_SUFFIXES_FOR_AUTOCOMPLETION {
            if let Some(dot_suggestion) = dot_com_ize(trimmed, &base_url, suffix) {
                collector.publish(dot_suggestion);
            }
        }
    }
}

pub fn dot_com_ize(display_string: &str, url_str: &str, domain_suffix: &str) -> Option<Suggestion> {
    let domain = url_str
        .strip_prefix("http://")
        .or_else(|| url_str.strip_prefix("https://"))
        .unwrap_or(url_str);

    if domain.eq_ignore_ascii_case("www.") || !matches_domain_pattern(domain) {
        return None;
    }

    if domain.ends_with('.') {
        let suffix_no_dot = &domain_suffix[1..];
        let display = format!("{domain}{suffix_no_dot}");
        let url = format!("{url_str}{suffix_no_dot}");
        return Some(Suggestion::web(display, url));
    }

    let lower_display = display_string.to_lowercase();
    for other in ALL_DOMAIN_SUFFIXES {
        if *other != domain_suffix && lower_display.ends_with(other) {
            return None;
        }
    }

    let suffix_len = domain_suffix.len();
    for i in (0..=suffix_len).rev() {
        if let Some(last_dot) = display_string.rfind('.') {
            if last_dot + 2 == display_string.len() && i < 2 {
                continue;
            }
            if last_dot + 3 == display_string.len() && i < 3 {
                continue;
            }
        }
        let tail = &domain_suffix[i..];
        let candidate_display = format!("{display_string}{tail}");
        if candidate_display.to_lowercase().ends_with(domain_suffix) {
            let candidate_url = format!("{url_str}{tail}");
            if is_valid_url_basic(&candidate_url) {
                return Some(Suggestion::web(candidate_display, candidate_url));
            }
        }
    }

    None
}

fn matches_domain_pattern(domain: &str) -> bool {
    // Equivalent to Java regex: [\w\d]+(\.[\w\d]+)+\.?
    let trimmed = domain.strip_suffix('.').unwrap_or(domain);
    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() < 2 {
        return false;
    }
    parts.iter().all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    })
}

fn is_valid_url_basic(url: &str) -> bool {
    if url.chars().any(char::is_whitespace) {
        return false;
    }
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"));
    matches!(rest, Some(r) if !r.is_empty() && !r.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_web_validate() {
        assert!(validate("https://example.com").is_some());
        assert!(validate("www.google.com").is_some());
        assert!(validate("github.com").is_some());
        assert!(validate("not a url").is_none());
        assert!(validate("hello").is_none());
    }

    #[test]
    fn test_dot_com_ize() {
        let s = dot_com_ize("www.example", "https://www.example", ".com").unwrap();
        assert_eq!(s.display_string, "www.example.com");
    }
}
