use crate::autocompleters::SearchCollector;
use crate::suggestion::Suggestion;
use std::fs;
use std::path::{Path, PathBuf};
use windows::Win32::Storage::FileSystem::GetLogicalDrives;

pub fn list_drive_roots() -> Vec<PathBuf> {
    let mask = unsafe { GetLogicalDrives() };
    let mut roots = Vec::new();
    for bit in 0..26u32 {
        if (mask & (1 << bit)) != 0 {
            let letter = (b'A' + bit as u8) as char;
            roots.push(PathBuf::from(format!("{letter}:\\")));
        }
    }
    roots
}

pub fn simplify_key_name(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    for ch in key.to_lowercase().chars() {
        match ch {
            'á' | 'à' | 'â' => out.push('a'),
            'é' | 'è' | 'ê' => out.push('e'),
            'í' | 'ì' | 'î' => out.push('i'),
            'ó' | 'ò' | 'ô' => out.push('o'),
            'ú' | 'ù' | 'û' => out.push('u'),
            _ => out.push(ch),
        }
    }
    out.trim_end_matches(['/', '\\']).to_string()
}

pub fn solve_env_vars(input: &str) -> String {
    let mut text = input.to_string();
    let mut search_from = 0;
    while let Some(rel_first) = text[search_from..].find('%') {
        let first = search_from + rel_first;
        let Some(rel_second) = text[first + 1..].find('%') else {
            break;
        };
        let second = first + 1 + rel_second;
        let var_name = &text[first + 1..second];
        if let Some(val) = lookup_env_case_insensitive(var_name) {
            text.replace_range(first..=second, &val);
            search_from = first + val.len();
        } else {
            search_from = second + 1;
        }
    }
    text
}

fn lookup_env_case_insensitive(name: &str) -> Option<String> {
    if let Ok(v) = std::env::var(name) {
        return Some(v);
    }
    for (k, v) in std::env::vars() {
        if k.eq_ignore_ascii_case(name) {
            return Some(v);
        }
    }
    None
}

pub fn get_file_from_text(text: &str) -> PathBuf {
    let mut s = solve_env_vars(text);
    if s.len() == 2 && s.as_bytes()[0].is_ascii_alphabetic() && s.as_bytes()[1] == b':' {
        s.push('\\');
    }
    let path = PathBuf::from(&s);
    // Use fs::canonicalize without \\?\ prefix if it exists
    let resolved = if let Ok(canon) = fs::canonicalize(&path) {
        strip_verbatim_prefix(canon)
    } else {
        path
    };
    if resolved.is_dir() {
        let mut str_path = resolved.to_string_lossy().into_owned();
        if !str_path.ends_with('\\') {
            str_path.push('\\');
        }
        PathBuf::from(str_path)
    } else {
        resolved
    }
}

fn strip_verbatim_prefix(path: PathBuf) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        PathBuf::from(stripped)
    } else {
        path
    }
}

fn prepare_initial_text(raw: &str) -> Option<String> {
    let mut text = raw;
    if let Some(rest) = text.strip_prefix('"') {
        text = rest.strip_suffix('"').unwrap_or(rest);
    }
    if let Some(rest) = text.strip_prefix("file:///") {
        text = rest;
    }

    let normalized = text.replace('\\', "/");
    // SMB/UNC paths (\\server\...) are intentionally excluded
    if normalized.starts_with("//") {
        return None;
    }
    if normalized.is_empty() || normalized == "/" {
        return None;
    }

    // Collapse multiple slashes into single backslash
    let mut collapsed = String::with_capacity(normalized.len());
    let mut prev_slash = false;
    for ch in normalized.chars() {
        if ch == '/' {
            if !prev_slash {
                collapsed.push('\\');
            }
            prev_slash = true;
        } else {
            collapsed.push(ch);
            prev_slash = false;
        }
    }

    let trimmed = collapsed.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

pub fn is_path_start(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    if bytes[0] == b'%' || text.starts_with(r"\\") {
        return true;
    }
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let drive = PathBuf::from(format!("{}:\\", (bytes[0] as char).to_ascii_uppercase()));
        return list_drive_roots()
            .iter()
            .any(|r| r.to_string_lossy().eq_ignore_ascii_case(&drive.to_string_lossy()));
    }
    false
}

pub fn validate(text: &str) -> Option<Suggestion> {
    let prepared = prepare_initial_text(text)?;
    let trimmed = prepared.trim_end();
    if trimmed.is_empty() {
        return None;
    }
    let file = get_file_from_text(trimmed);
    if file.exists() {
        Some(Suggestion::file(
            file.to_string_lossy().into_owned(),
            file,
            true,
        ))
    } else {
        None
    }
}

pub fn autocomplete(collector: &mut SearchCollector, text: &str) {
    if text.contains(';') {
        for chunk in text.split(';') {
            let solved = solve_env_vars(chunk.trim());
            if !solved.is_empty() {
                publish_path_suggestion(collector, &solved);
            }
            if collector.is_cancelled() {
                return;
            }
        }
        return;
    }

    let Some(text) = prepare_initial_text(text) else {
        return;
    };

    let percent_count = text.bytes().filter(|&b| b == b'%').count();

    if percent_count % 2 == 1 {
        if let Some(idx) = text.rfind('%') {
            let var_prefix = simplify_key_name(&text[idx + 1..]);
            let mut env_keys: Vec<String> = std::env::vars().map(|(k, _)| k).collect();
            env_keys.sort_by_key(|k| k.to_lowercase());
            for env_key in env_keys {
                if simplify_key_name(&env_key).starts_with(&var_prefix) {
                    let candidate = format!("{}%{}%", &text[..idx], env_key);
                    let solved = solve_env_vars(&candidate);
                    if Path::new(&solved).exists() {
                        publish_path_suggestion(collector, &candidate);
                    }
                }
                if collector.is_cancelled() {
                    return;
                }
            }
        }
    }

    let roots = list_drive_roots();

    if percent_count == 2 && text.starts_with('%') && text.ends_with('%') {
        let solved = solve_env_vars(&text);
        if solved.contains(';') {
            for part in solved.split(';') {
                if !part.trim().is_empty() {
                    publish_path_suggestion(collector, part.trim());
                }
                if collector.is_cancelled() {
                    return;
                }
            }
        } else {
            publish_path_suggestion(collector, &solved);
        }
    } else if text.len() == 1 && is_existing_drive(&roots, text.chars().next().unwrap()) {
        for root in &roots {
            publish_path_suggestion(collector, &root.to_string_lossy());
            if collector.is_cancelled() {
                return;
            }
        }
    } else if is_drive_root_spec(&text) && is_existing_drive(&roots, text.chars().next().unwrap()) {
        let letter = text.chars().next().unwrap().to_ascii_uppercase();
        if !text.ends_with('\\') {
            publish_path_suggestion(collector, &format!("{letter}:"));
        }
        if collector.is_cancelled() {
            return;
        }
        complete_file_path(collector, &format!("{letter}:\\"), "");
    } else if let Some(last_slash) = text.rfind('\\') {
        let mut folder = text[..last_slash].to_string();
        if is_drive_root_spec(&folder) {
            let letter = folder.chars().next().unwrap().to_ascii_uppercase();
            folder = format!("{letter}:\\");
        }
        let file_prefix = &text[last_slash + 1..];
        complete_file_path(collector, &folder, file_prefix);

        if collector.is_cancelled() {
            return;
        }
        let resolved_full = solve_env_vars(&text);
        if Path::new(&resolved_full).is_dir() {
            complete_file_path(collector, &text, "");
        }
    }
}

fn is_existing_drive(roots: &[PathBuf], ch: char) -> bool {
    if !ch.is_ascii_alphabetic() {
        return false;
    }
    let target = format!("{}:\\", ch.to_ascii_uppercase());
    roots
        .iter()
        .any(|r| r.to_string_lossy().eq_ignore_ascii_case(&target))
}

fn is_drive_root_spec(text: &str) -> bool {
    let b = text.as_bytes();
    (b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':')
        || (b.len() == 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/'))
}

fn complete_file_path(collector: &mut SearchCollector, folder: &str, raw_prefix: &str) {
    if collector.is_cancelled() {
        return;
    }
    if folder.trim_end() != folder {
        return;
    }

    let contains = raw_prefix.starts_with('*');
    let ends_with = contains && raw_prefix.ends_with('$');
    let exact = !contains && raw_prefix.ends_with('$');

    let mut pattern = raw_prefix;
    if contains {
        pattern = &pattern[1..];
    }
    if ends_with || exact {
        pattern = &pattern[..pattern.len().saturating_sub(1)];
    }
    let simplified_pattern = simplify_key_name(pattern);

    let resolved_folder = solve_env_vars(folder);
    let Ok(read_dir) = fs::read_dir(&resolved_folder) else {
        return;
    };

    let mut entries: Vec<String> = Vec::new();
    for entry in read_dir.flatten() {
        if collector.is_cancelled() {
            return;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let simplified_name = simplify_key_name(&name);
        let matched = if simplified_pattern.is_empty() {
            true
        } else if exact {
            simplified_name == simplified_pattern
        } else if ends_with {
            simplified_name.ends_with(&simplified_pattern)
        } else if contains {
            simplified_name.contains(&simplified_pattern)
        } else {
            simplified_name.starts_with(&simplified_pattern)
        };
        if matched {
            entries.push(name);
        }
    }

    entries.sort_by_key(|a| a.to_lowercase());

    for name in entries {
        if collector.is_cancelled() {
            return;
        }
        let file_path = if folder.ends_with('\\') {
            format!("{folder}{name}")
        } else {
            format!("{folder}\\{name}")
        };
        publish_path_suggestion(collector, &file_path);
    }
}

fn publish_path_suggestion(collector: &mut SearchCollector, raw_suggestion: &str) {
    if collector.is_cancelled() {
        return;
    }
    let file = get_file_from_text(raw_suggestion);
    let canonical_str = file.to_string_lossy();

    // Match filesystem casing where prefix matches case-insensitively
    let mut display = raw_suggestion.to_string();
    let canon_chars: Vec<char> = canonical_str.chars().collect();
    let mut disp_chars: Vec<char> = display.chars().collect();
    for i in 0..canon_chars.len().min(disp_chars.len()) {
        if canon_chars[i].to_lowercase().to_string() != disp_chars[i].to_lowercase().to_string() {
            break;
        }
        disp_chars[i] = canon_chars[i];
    }
    display = disp_chars.into_iter().collect();

    if file.is_dir() && !display.ends_with('\\') {
        display.push('\\');
    }

    let suggestion = Suggestion::file(display, file, true);
    collector.publish(suggestion);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simplify_key_name() {
        assert_eq!(simplify_key_name("Música/"), "musica");
        assert_eq!(simplify_key_name("Árbol\\"), "arbol");
    }

    #[test]
    fn test_prepare_initial_text() {
        assert_eq!(
            prepare_initial_text("\"C:/Windows//System32\""),
            Some(r"C:\Windows\System32".to_string())
        );
        assert_eq!(
            prepare_initial_text("file:///C:/temp"),
            Some(r"C:\temp".to_string())
        );
        assert_eq!(prepare_initial_text(r"\\server\share"), None);
    }
}
