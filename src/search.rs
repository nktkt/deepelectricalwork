//! Cross-law full-text search over cached law snapshots.
//!
//! Reads every `~/.config/deepelectricalwork/cache/<law_id>.json` and returns
//! article-level hits matching a case-insensitive substring query.

use crate::cache::{self, CachedLaw};

#[derive(Clone, Debug)]
#[allow(dead_code)] // article_index reserved for future "jump-to-article" UX
pub struct Hit {
    pub law_id: String,
    pub law_title: String,
    pub article_index: usize,
    pub article_number: String,
    pub article_caption: String,
    pub snippet: String,
}

pub fn search(query: &str, max_hits: usize) -> Vec<Hit> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<Hit> = Vec::new();
    for law in load_all_cached() {
        for (i, art) in law.articles.iter().enumerate() {
            let body_l = art.body.to_lowercase();
            let cap_l = art.caption.to_lowercase();
            let num_l = art.number.to_lowercase();
            if body_l.contains(&q) || cap_l.contains(&q) || num_l.contains(&q) {
                hits.push(Hit {
                    law_id: law.law_id.clone(),
                    law_title: law.title.clone(),
                    article_index: i,
                    article_number: art.number.clone(),
                    article_caption: art.caption.clone(),
                    snippet: snippet_around(&art.body, &q, 60),
                });
                if hits.len() >= max_hits { return hits; }
            }
        }
    }
    hits
}

pub fn cache_count() -> usize {
    load_all_cached().len()
}

fn load_all_cached() -> Vec<CachedLaw> {
    let Some(dir) = cache::cache_dir() else { return Vec::new() };
    std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("json"))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .filter_map(|s| serde_json::from_str::<CachedLaw>(&s).ok())
        .collect()
}

fn snippet_around(body: &str, query_lower: &str, halfwidth_chars: usize) -> String {
    let body_l = body.to_lowercase();
    let Some(byte_pos) = body_l.find(query_lower) else {
        return body.chars().take(halfwidth_chars * 2).collect();
    };
    // Convert byte_pos to a char-based start so we can window around it cleanly.
    let char_pos = body[..byte_pos].chars().count();
    let start = char_pos.saturating_sub(halfwidth_chars);
    let end = (char_pos + query_lower.chars().count() + halfwidth_chars).min(body.chars().count());
    let snippet: String = body.chars().skip(start).take(end - start).collect();
    let prefix = if start > 0 { "…" } else { "" };
    let suffix = if end < body.chars().count() { "…" } else { "" };
    format!("{prefix}{snippet}{suffix}")
}
