//! Local cache of fetched law text + article-level diff between snapshots.
//!
//! Japanese statutes (法令) are explicitly excluded from copyright (著作権法 第13条1号),
//! so we can keep a local snapshot freely for personal reference.

use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::egov::LawText;
use crate::time::now_unix;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CachedLaw {
    pub law_id: String,
    pub title: String,
    pub fetched_at: u64,
    pub articles: Vec<CachedArticle>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CachedArticle {
    pub number: String,
    pub caption: String,
    pub body: String,
}

impl CachedLaw {
    pub fn from_text(text: &LawText) -> Self {
        Self {
            law_id: text.law_id.clone(),
            title: text.title.clone(),
            fetched_at: now_unix(),
            articles: text
                .articles
                .iter()
                .map(|a| CachedArticle {
                    number: a.number.clone(),
                    caption: a.caption.clone(),
                    body: a.body.clone(),
                })
                .collect(),
        }
    }
}

pub fn cache_dir() -> Option<PathBuf> {
    let dir = crate::config::config_dir()?.join("cache");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir)
}

pub fn cache_path(law_id: &str) -> Option<PathBuf> {
    Some(cache_dir()?.join(format!("{law_id}.json")))
}

pub fn load(law_id: &str) -> Option<CachedLaw> {
    let p = cache_path(law_id)?;
    let s = std::fs::read_to_string(p).ok()?;
    serde_json::from_str(&s).ok()
}

pub fn save(law: &CachedLaw) -> bool {
    let Some(p) = cache_path(&law.law_id) else { return false };
    let Ok(s) = serde_json::to_string_pretty(law) else { return false };
    std::fs::write(p, s).is_ok()
}

#[derive(Debug, Clone)]
pub struct ModifiedArticle {
    pub number: String,
    pub caption: String,
    pub before: String,
    pub after: String,
}

#[derive(Debug, Clone)]
pub struct LawDiff {
    pub law_title: String,
    pub prev_fetched_at: u64,
    pub now_fetched_at: u64,
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub modified: Vec<ModifiedArticle>,
}

impl LawDiff {
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.modified.is_empty()
    }
    #[allow(dead_code)]
    pub fn total(&self) -> usize {
        self.added.len() + self.removed.len() + self.modified.len()
    }
}

pub fn diff(prev: &CachedLaw, now: &CachedLaw) -> LawDiff {
    let prev_map: HashMap<&str, &CachedArticle> =
        prev.articles.iter().map(|a| (a.number.as_str(), a)).collect();
    let now_map: HashMap<&str, &CachedArticle> =
        now.articles.iter().map(|a| (a.number.as_str(), a)).collect();

    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut modified = Vec::new();

    for now_a in &now.articles {
        match prev_map.get(now_a.number.as_str()) {
            None => added.push(now_a.number.clone()),
            Some(prev_a) => {
                if prev_a.body != now_a.body || prev_a.caption != now_a.caption {
                    modified.push(ModifiedArticle {
                        number: now_a.number.clone(),
                        caption: now_a.caption.clone(),
                        before: prev_a.body.clone(),
                        after: now_a.body.clone(),
                    });
                }
            }
        }
    }
    for prev_a in &prev.articles {
        if !now_map.contains_key(prev_a.number.as_str()) {
            removed.push(prev_a.number.clone());
        }
    }

    LawDiff {
        law_title: now.title.clone(),
        prev_fetched_at: prev.fetched_at,
        now_fetched_at: now.fetched_at,
        added,
        removed,
        modified,
    }
}

pub fn render_diff_md(d: &LawDiff) -> String {
    let mut out = String::new();
    out.push_str(&format!("# 法令差分: {}\n\n", d.law_title));
    out.push_str(&format!(
        "前回取得: {}  →  今回取得: {}\n\n",
        crate::time::fmt_unix(d.prev_fetched_at),
        crate::time::fmt_unix(d.now_fetched_at),
    ));
    if d.is_empty() {
        out.push_str("変更はありません。\n");
        return out;
    }
    if !d.added.is_empty() {
        out.push_str(&format!("## ➕ 追加された条文 ({})\n", d.added.len()));
        for n in &d.added { out.push_str(&format!("- {n}\n")); }
        out.push('\n');
    }
    if !d.removed.is_empty() {
        out.push_str(&format!("## ➖ 削除された条文 ({})\n", d.removed.len()));
        for n in &d.removed { out.push_str(&format!("- {n}\n")); }
        out.push('\n');
    }
    if !d.modified.is_empty() {
        out.push_str(&format!("## ✱ 変更された条文 ({})\n\n", d.modified.len()));
        for m in &d.modified {
            out.push_str(&format!("### {} {}\n\n", m.number, m.caption));
            out.push_str("**変更前:**\n```\n");
            out.push_str(&m.before);
            out.push_str("\n```\n\n**変更後:**\n```\n");
            out.push_str(&m.after);
            out.push_str("\n```\n\n");
        }
    }
    out
}

/// Run a fetch through the cache: returns the new snapshot and an optional diff
/// against the previously cached version. Always writes the new snapshot.
pub fn check_and_save(text: &LawText) -> (CachedLaw, Option<LawDiff>) {
    let new_snap = CachedLaw::from_text(text);
    let prev = load(&new_snap.law_id);
    save(&new_snap);
    let diff_opt = prev.and_then(|p| {
        let d = diff(&p, &new_snap);
        if d.is_empty() { None } else { Some(d) }
    });
    (new_snap, diff_opt)
}
