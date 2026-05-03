//! On-disk persistence: model preference, language preference, conversation history.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::deepseek::Msg;

pub fn config_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let p = PathBuf::from(home).join(".config/deepelectricalwork");
    let _ = std::fs::create_dir_all(&p);
    Some(p)
}

pub fn history_dir() -> Option<PathBuf> {
    let p = config_dir()?.join("history");
    let _ = std::fs::create_dir_all(&p);
    Some(p)
}

pub fn load_model() -> Option<String> {
    let p = config_dir()?.join("model.txt");
    std::fs::read_to_string(p).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub fn save_model(model: &str) {
    if let Some(d) = config_dir() {
        let _ = std::fs::write(d.join("model.txt"), model);
    }
}

pub fn load_lang() -> Option<String> {
    let p = config_dir()?.join("lang.txt");
    std::fs::read_to_string(p).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub fn save_lang(lang: &str) {
    if let Some(d) = config_dir() {
        let _ = std::fs::write(d.join("lang.txt"), lang);
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Conversation {
    pub id: String,
    pub title: String,
    pub created_at: u64,
    pub messages: Vec<StoredMsg>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StoredMsg {
    pub role: String,
    pub content: String,
}

impl From<&Msg> for StoredMsg {
    fn from(m: &Msg) -> Self {
        Self { role: m.role.clone(), content: m.content.clone() }
    }
}

pub fn save_conversation(title: &str, messages: &[Msg]) -> Option<String> {
    let dir = history_dir()?;
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let id = format!("{ts}");
    let conv = Conversation {
        id: id.clone(),
        title: title.to_string(),
        created_at: ts,
        messages: messages.iter().map(StoredMsg::from).collect(),
    };
    let path = dir.join(format!("{id}.json"));
    let body = serde_json::to_string_pretty(&conv).ok()?;
    std::fs::write(&path, body).ok()?;
    Some(id)
}

pub fn list_conversations() -> Vec<Conversation> {
    let Some(dir) = history_dir() else { return Vec::new() };
    let mut out: Vec<Conversation> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("json"))
        .filter_map(|e| std::fs::read_to_string(e.path()).ok())
        .filter_map(|s| serde_json::from_str::<Conversation>(&s).ok())
        .collect();
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    out
}
