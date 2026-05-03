//! Extract drill-down anchors (headings + article references) from a streamed
//! Markdown answer. Used by the Content pane's outline overlay.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnchorKind {
    Heading2,
    Heading3,
    ArticleRef, // e.g. "電気事業法 第39条" / "第58条" / "第17条の2"
}

#[derive(Clone, Debug)]
pub struct Anchor {
    pub kind: AnchorKind,
    pub text: String, // displayed label
}

pub fn extract(answer: &str) -> Vec<Anchor> {
    let mut out: Vec<Anchor> = Vec::new();
    let mut seen = std::collections::HashSet::<String>::new();

    for raw in answer.split('\n') {
        let line = raw.trim_end_matches('\r').trim_end();

        if let Some(rest) = line.strip_prefix("## ").or_else(|| line.strip_prefix("##\u{3000}")) {
            push_unique(&mut out, &mut seen, AnchorKind::Heading2, strip_inline(rest));
            continue;
        }
        if let Some(rest) = line.strip_prefix("### ").or_else(|| line.strip_prefix("###\u{3000}")) {
            push_unique(&mut out, &mut seen, AnchorKind::Heading3, strip_inline(rest));
            continue;
        }
        if line.starts_with("# ") {
            // Top heading rarely useful as anchor; skip.
            continue;
        }
        // Article references in any non-heading line.
        for r in scan_article_refs(line) {
            push_unique(&mut out, &mut seen, AnchorKind::ArticleRef, r);
        }
    }

    out
}

fn push_unique(
    out: &mut Vec<Anchor>,
    seen: &mut std::collections::HashSet<String>,
    kind: AnchorKind,
    text: String,
) {
    let key = format!("{:?}|{}", kind, text);
    if seen.insert(key) {
        out.push(Anchor { kind, text });
    }
}

fn strip_inline(s: &str) -> String {
    // Drop ** ** wrappers (header text often bolded). Keep the inner text.
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '*' && chars.peek() == Some(&'*') { chars.next(); continue; }
        if c == '*' { continue; }
        out.push(c);
    }
    out.trim().to_string()
}

/// Find every "第N条" reference (with optional "のM" suffix) in a line.
/// Accepts ASCII digits, full-width digits, and the common 漢数字 set.
fn scan_article_refs(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '第' { i += 1; continue; }

        // Look for digits (ASCII / 全角 / 漢数字) right after 第.
        let mut j = i + 1;
        while j < chars.len() && is_num_char(chars[j]) { j += 1; }
        // Must be followed by 条 to count.
        if j >= chars.len() || chars[j] != '条' || j == i + 1 {
            i += 1;
            continue;
        }
        let mut end = j + 1; // include 条

        // Optional "のM" suffix.
        if end + 1 < chars.len() && chars[end] == 'の' {
            let mut k = end + 1;
            while k < chars.len() && is_num_char(chars[k]) { k += 1; }
            if k > end + 1 { end = k; }
        }

        // Optional 項 / 号 trailing — keep them so the user sees the precise location.
        while end < chars.len() && (chars[end] == '項' || chars[end] == '号' || is_num_char(chars[end]) || chars[end] == '第') {
            end += 1;
        }

        let text: String = chars[i..end].iter().collect();
        out.push(text);
        i = end;
    }
    out
}

fn is_num_char(c: char) -> bool {
    c.is_ascii_digit()
        || matches!(c, '０'..='９')
        || matches!(c,
            '一' | '二' | '三' | '四' | '五' | '六' | '七' | '八' | '九' |
            '十' | '百' | '千' | '〇' | '零'
        )
}
