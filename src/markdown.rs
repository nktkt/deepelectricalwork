//! Tiny Markdown → ratatui Lines converter.
//!
//! Recognises:
//!   `# ` `## ` `### ` headings (styled)
//!   `- ` `* ` bullets (rendered with `•`)
//!   `**bold**` and `*italic*` inline
//!   ```fenced code``` (rendered as dim block)
//!   `|...|` table rows (preserved verbatim, no inline parse)
//!   horizontal rule `---`

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

const ACCENT: Color = Color::Rgb(0x6B, 0xA7, 0xFF);

#[derive(Copy, Clone, PartialEq, Eq)]
enum TableState { None, Header, Body }

fn split_table_cells(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let inner = trimmed.trim_start_matches('|').trim_end_matches('|');
    inner.split('|').map(|c| c.trim().to_string()).collect()
}

fn is_separator_cell(cell: &str) -> bool {
    !cell.is_empty() && cell.chars().all(|c| matches!(c, '-' | ':' | ' '))
}

fn render_table_row(cells: &[String], is_header: bool) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let bullet_color = if is_header { Color::Yellow } else { ACCENT };
    let bullet_glyph = if is_header { "▌ " } else { "  • " };
    spans.push(Span::styled(bullet_glyph.to_string(), Style::default().fg(bullet_color)));

    for (i, cell) in cells.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(
                "  ／  ".to_string(),
                Style::default().fg(Color::DarkGray),
            ));
        }
        let base = if is_header {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        for s in inline(cell) {
            // Re-style each inline span with the table-cell base style
            // (preserves bold/italic toggles by combining modifiers).
            let mut combined = base;
            combined = combined
                .add_modifier(s.style.add_modifier)
                .fg(s.style.fg.unwrap_or(base.fg.unwrap_or(Color::Reset)));
            spans.push(Span::styled(s.content.into_owned(), combined));
        }
    }
    Line::from(spans)
}

pub fn render(src: &str) -> Vec<Line<'static>> {
    let mut out: Vec<Line<'static>> = Vec::new();
    let mut in_code = false;
    let mut table_state: TableState = TableState::None;

    for raw in src.split('\n') {
        let line = raw.trim_end_matches('\r');

        // Fenced code block toggle
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            table_state = TableState::None;
            out.push(Line::from(Span::styled(
                line.to_string(),
                Style::default().fg(Color::DarkGray),
            )));
            continue;
        }
        if in_code {
            out.push(Line::from(Span::styled(
                line.to_string(),
                Style::default().fg(Color::Gray),
            )));
            continue;
        }

        // Horizontal rule
        if line.trim() == "---" || line.trim() == "***" {
            out.push(Line::from(Span::styled(
                "─".repeat(40),
                Style::default().fg(Color::DarkGray),
            )));
            continue;
        }

        // Headings
        if let Some(rest) = line.strip_prefix("### ") {
            out.push(Line::from(Span::styled(
                rest.to_string(),
                Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
            )));
            continue;
        }
        if let Some(rest) = line.strip_prefix("## ") {
            out.push(Line::from(Span::styled(
                format!("▌ {rest}"),
                Style::default()
                    .fg(Color::White)
                    .bg(ACCENT)
                    .add_modifier(Modifier::BOLD),
            )));
            continue;
        }
        if let Some(rest) = line.strip_prefix("# ") {
            out.push(Line::from(Span::styled(
                format!("══ {rest}"),
                Style::default()
                    .fg(ACCENT)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            )));
            continue;
        }

        // Table row — convert to bullet form. Markdown tables wrap badly in a TUI,
        // so we strip the pipes and render each row as a styled bullet.
        if line.trim_start().starts_with('|') {
            let cells: Vec<String> = split_table_cells(line);
            // Separator row (e.g. |---|---|---|): suppress entirely.
            if cells.iter().all(|c| is_separator_cell(c)) {
                table_state = TableState::Body;
                continue;
            }
            let is_header = matches!(table_state, TableState::None);
            if is_header { table_state = TableState::Header; }
            out.push(render_table_row(&cells, is_header));
            continue;
        } else if !line.trim().is_empty() {
            table_state = TableState::None;
        }

        // Bullet
        if let Some(rest) = bullet_body(line) {
            let mut spans = vec![
                Span::styled("  • ", Style::default().fg(ACCENT)),
            ];
            spans.extend(inline(rest));
            out.push(Line::from(spans));
            continue;
        }
        if let Some((indent, rest)) = nested_bullet(line) {
            let mut spans = vec![
                Span::raw(" ".repeat(indent + 2)),
                Span::styled("◦ ", Style::default().fg(Color::Gray)),
            ];
            spans.extend(inline(rest));
            out.push(Line::from(spans));
            continue;
        }

        // Plain paragraph with inline bold/italic
        let spans = inline(line);
        if spans.is_empty() {
            out.push(Line::from(""));
        } else {
            out.push(Line::from(spans));
        }
    }
    out
}

fn bullet_body(line: &str) -> Option<&str> {
    let t = line.trim_start();
    if line.len() - t.len() == 0 {
        if let Some(r) = t.strip_prefix("- ") { return Some(r); }
        if let Some(r) = t.strip_prefix("* ") { return Some(r); }
    }
    None
}

fn nested_bullet(line: &str) -> Option<(usize, &str)> {
    let t = line.trim_start();
    let indent = line.len() - t.len();
    if indent == 0 { return None; }
    if let Some(r) = t.strip_prefix("- ") { return Some((indent, r)); }
    if let Some(r) = t.strip_prefix("* ") { return Some((indent, r)); }
    None
}

/// Parse a single line for `**bold**` and `*italic*`.
fn inline(s: &str) -> Vec<Span<'static>> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut buf = String::new();
    while i < bytes.len() {
        // **bold**
        if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'*' {
            if let Some(end) = find_close(s, i + 2, "**") {
                flush(&mut buf, &mut spans, Style::default());
                let inner = &s[i + 2..end];
                spans.push(Span::styled(
                    inner.to_string(),
                    Style::default().add_modifier(Modifier::BOLD),
                ));
                i = end + 2;
                continue;
            }
        }
        // *italic*  (single)
        if bytes[i] == b'*' {
            if let Some(end) = find_close(s, i + 1, "*") {
                flush(&mut buf, &mut spans, Style::default());
                let inner = &s[i + 1..end];
                spans.push(Span::styled(
                    inner.to_string(),
                    Style::default().add_modifier(Modifier::ITALIC),
                ));
                i = end + 1;
                continue;
            }
        }
        // `code`
        if bytes[i] == b'`' {
            if let Some(end) = find_close(s, i + 1, "`") {
                flush(&mut buf, &mut spans, Style::default());
                let inner = &s[i + 1..end];
                spans.push(Span::styled(
                    inner.to_string(),
                    Style::default().fg(Color::Yellow),
                ));
                i = end + 1;
                continue;
            }
        }

        // accumulate one UTF-8 character
        let ch_len = utf8_char_len(bytes[i]);
        buf.push_str(&s[i..i + ch_len]);
        i += ch_len;
    }
    flush(&mut buf, &mut spans, Style::default());
    spans
}

fn find_close(s: &str, start: usize, marker: &str) -> Option<usize> {
    s[start..].find(marker).map(|p| p + start)
}

fn flush(buf: &mut String, spans: &mut Vec<Span<'static>>, style: Style) {
    if !buf.is_empty() {
        spans.push(Span::styled(std::mem::take(buf), style));
    }
}

fn utf8_char_len(b: u8) -> usize {
    if b < 0x80 { 1 }
    else if b < 0xC0 { 1 } // continuation; shouldn't happen at boundary
    else if b < 0xE0 { 2 }
    else if b < 0xF0 { 3 }
    else { 4 }
}
