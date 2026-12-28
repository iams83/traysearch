/// Converts a clean subset of Markdown (headings, paragraphs, bullet lists,
/// horizontal rules, pipe tables, bold, italic, inline code) into RTF 1.5
/// suitable for Windows native RichEdit (`RICHEDIT50W`).
pub fn markdown_to_rtf(md: &str) -> String {
    let mut out = String::with_capacity(md.len() * 3);

    // RTF header:
    //   \f0 = Segoe UI (proportional UI font)
    //   \f1 = Consolas (monospace code font)
    // Color table:
    //   \cf1 = Dark text (#222222)
    //   \cf2 = Primary teal heading (#007A78)
    //   \cf3 = Secondary slate heading (#005E5C)
    //   \cf4 = Inline code ink (#1B4F72)
    //   \cf5 = Muted gray / border (#CCCCCC)
    //   \cf6 = Table header background (#E6F7F7)
    //   \cf7 = Subtle code highlight (#F0F4F8)
    //   \cf8 = Table zebra/white (#FFFFFF)
    out.push_str(
        r"{\rtf1\ansi\ansicpg1252\deff0\nouicompat{\fonttbl{\f0\fnil\fcharset0 Segoe UI;}{\f1\fmodern\fcharset0 Consolas;}}",
    );
    out.push_str(
        r"{\colortbl ;\red34\green34\blue34;\red0\green122\blue120;\red0\green94\blue92;\red27\green79\blue114;\red204\green204\blue204;\red230\green247\blue247;\red240\green244\blue248;\red255\green255\blue255;}",
    );
    out.push_str(r"\viewkind4\uc1\f0\fs20\cf1 ");

    let lines: Vec<&str> = md.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let trimmed = lines[i].trim();

        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        // Horizontal rule
        if is_hr(trimmed) {
            out.push_str(
                r"\pard\sb60\sa100\brdrb\brdrs\brdrw10\brdrcf5\fs4 \par",
            );
            i += 1;
            continue;
        }

        // Headings
        if let Some(rest) = trimmed.strip_prefix("# ") {
            out.push_str(r"\pard\sb40\sa120\b\f0\fs32\cf2 ");
            emit_inline(&mut out, rest.trim());
            out.push_str(r"\b0\cf1\fs20\par");
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            out.push_str(r"\pard\sb160\sa80\b\f0\fs25\cf2 ");
            emit_inline(&mut out, rest.trim());
            out.push_str(r"\b0\cf1\fs20\par");
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("### ") {
            out.push_str(r"\pard\sb120\sa60\b\f0\fs22\cf3 ");
            emit_inline(&mut out, rest.trim());
            out.push_str(r"\b0\cf1\fs20\par");
            i += 1;
            continue;
        }

        // Pipe table: header row + separator row + 0..N body rows
        if trimmed.starts_with('|')
            && i + 1 < lines.len()
            && is_table_separator(lines[i + 1].trim())
        {
            let header = parse_table_row(trimmed);
            i += 2; // skip header + separator
            let mut rows = Vec::new();
            while i < lines.len() && lines[i].trim().starts_with('|') {
                rows.push(parse_table_row(lines[i].trim()));
                i += 1;
            }
            emit_table(&mut out, &header, &rows);
            continue;
        }

        // Bullet list items
        if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            out.push_str(r"\pard\li360\fi-180\sb20\sa50\f0\fs20\cf1\u8226?  ");
            emit_inline(&mut out, rest.trim());
            out.push_str(r"\par");
            i += 1;
            continue;
        }

        // Regular paragraph (merge consecutive plain lines)
        let mut para = trimmed.to_string();
        i += 1;
        while i < lines.len() {
            let next = lines[i].trim();
            if next.is_empty()
                || is_hr(next)
                || next.starts_with('#')
                || next.starts_with("- ")
                || next.starts_with("* ")
                || next.starts_with('|')
            {
                break;
            }
            para.push(' ');
            para.push_str(next);
            i += 1;
        }

        out.push_str(r"\pard\sb40\sa90\f0\fs20\cf1 ");
        emit_inline(&mut out, &para);
        out.push_str(r"\par");
    }

    out.push('}');
    out
}

fn is_hr(line: &str) -> bool {
    line.len() >= 3 && (line.chars().all(|c| c == '-') || line.chars().all(|c| c == '*'))
}

fn is_table_separator(line: &str) -> bool {
    if !line.starts_with('|') {
        return false;
    }
    let cells = parse_table_row(line);
    !cells.is_empty()
        && cells.iter().all(|c| {
            let t = c.trim();
            !t.is_empty() && t.chars().all(|ch| ch == '-' || ch == ':')
        })
}

fn parse_table_row(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|').trim_end_matches('|');
    inner.split('|').map(|c| c.trim().to_string()).collect()
}

fn emit_table(out: &mut String, header: &[String], rows: &[Vec<String>]) {
    let cols = header.len().max(1);
    // Total usable width ~11600 twips (~805px at 96 DPI)
    let col_widths: Vec<i32> = if cols == 3 {
        vec![3600, 2600, 5400]
    } else {
        let each = 11600 / cols as i32;
        vec![each; cols]
    };

    let mut right_edges = Vec::with_capacity(cols);
    let mut acc = 0;
    for w in &col_widths {
        acc += *w;
        right_edges.push(acc);
    }

    // Header row
    emit_table_row_rtf(out, header, &right_edges, true);
    // Body rows
    for row in rows {
        emit_table_row_rtf(out, row, &right_edges, false);
    }
    // Small spacer after table
    out.push_str(r"\pard\sb40\sa40\fs8 \par");
}

fn emit_table_row_rtf(out: &mut String, cells: &[String], right_edges: &[i32], is_header: bool) {
    out.push_str(r"\trowd\trgaph108\trleft0");
    for &edge in right_edges {
        if is_header {
            out.push_str(r"\clcbpat6");
        }
        out.push_str(
            r"\clbrdrt\brdrs\brdrw10\brdrcf5\clbrdrl\brdrs\brdrw10\brdrcf5\clbrdrb\brdrs\brdrw10\brdrcf5\clbrdrr\brdrs\brdrw10\brdrcf5",
        );
        out.push_str(&format!(r"\cellx{edge}"));
    }

    for col_idx in 0..right_edges.len() {
        let cell_text = cells.get(col_idx).map(String::as_str).unwrap_or("");
        if is_header {
            out.push_str(r"\pard\intbl\sb40\sa40\b\f0\fs19\cf3 ");
            emit_inline(out, cell_text);
            out.push_str(r"\b0\cf1\cell");
        } else {
            out.push_str(r"\pard\intbl\sb35\sa35\f0\fs19\cf1 ");
            emit_inline(out, cell_text);
            out.push_str(r"\cell");
        }
    }
    out.push_str(r"\row");
}

fn emit_inline(out: &mut String, text: &str) {
    let bytes = text.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        // Bold **...**
        if bytes[i..].starts_with(b"**") {
            if let Some(rel_end) = text[i + 2..].find("**") {
                out.push_str(r"{\b ");
                emit_inline(out, &text[i + 2..i + 2 + rel_end]);
                out.push('}');
                i = i + 2 + rel_end + 2;
                continue;
            }
        }

        // Inline code `...`
        if bytes[i] == b'`' {
            if let Some(rel_end) = text[i + 1..].find('`') {
                out.push_str(r"{\f1\fs18\cf4\highlight7 ");
                emit_escaped(out, &text[i + 1..i + 1 + rel_end]);
                out.push('}');
                i = i + 1 + rel_end + 1;
                continue;
            }
        }

        // Italic *...* (single asterisk, not followed by whitespace)
        if bytes[i] == b'*' && i + 1 < bytes.len() && bytes[i + 1] != b' ' {
            if let Some(rel_end) = text[i + 1..].find('*') {
                if rel_end > 0 {
                    out.push_str(r"{\i ");
                    emit_inline(out, &text[i + 1..i + 1 + rel_end]);
                    out.push('}');
                    i = i + 1 + rel_end + 1;
                    continue;
                }
            }
        }

        // Plain character
        let ch = text[i..].chars().next().unwrap();
        emit_char(out, ch);
        i += ch.len_utf8();
    }
}

fn emit_escaped(out: &mut String, text: &str) {
    for ch in text.chars() {
        emit_char(out, ch);
    }
}

fn emit_char(out: &mut String, ch: char) {
    match ch {
        '\\' => out.push_str(r"\\"),
        '{' => out.push_str(r"\{"),
        '}' => out.push_str(r"\}"),
        c if (c as u32) < 128 => out.push(c),
        c => {
            // RTF \uN? expects signed 16-bit UTF-16 code units
            let mut buf = [0u16; 2];
            for unit in c.encode_utf16(&mut buf) {
                out.push_str(&format!(r"\u{}?", *unit as i16));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_markdown_to_rtf_features() {
        let md = "# Título\n\nTexto **negrita**, *cursiva* y `código`.\n\n- Ítem 1\n\n| A | B |\n|---|---|\n| `1+1` | 2 |\n";
        let rtf = markdown_to_rtf(md);
        assert!(rtf.starts_with(r"{\rtf1"));
        assert!(rtf.ends_with('}'));
        assert!(rtf.contains(r"\u237?")); // 'í'
        assert!(rtf.contains(r"{\b negrita}"));
        assert!(rtf.contains(r"{\i cursiva}"));
        assert!(rtf.contains(r"\f1\fs18\cf4\highlight7 "));
        assert!(rtf.contains(r"\trowd"));
        assert!(rtf.contains(r"\row"));
    }
}
