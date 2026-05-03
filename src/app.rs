//! Application state for the deepelectricalwork TUI.

use crate::cache::LawDiff;
use crate::calc::{GroundClass, Phase};
use crate::checklist::{self, Template as ChkTpl};
use crate::config::{self, Conversation};
use crate::deepseek::Msg;
use crate::fields::{self, FieldHit};
use crate::outline::{self, Anchor};
use crate::i18n::{Lang, T};
use crate::laws::{LawEntry, Topic, LAWS, TOPICS};
use crate::search::{self, Hit};

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Screen {
    Banner,
    LangSelect,
    Main,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Overlay {
    None,
    ModelSelect,
    History,
    Help,
    Reference,
    Calc,
    Diff,
    Search,
    Checklist,
    Fields,
    Outline,
}

#[derive(Copy, Clone)]
pub enum ScrollPos { Top, Bottom }

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Pane {
    LawList,
    TopicList,
    Content,
    Question,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum SourceKind {
    Law,
    Topic,
}

pub const MODELS: &[&str] = &[
    "deepseek-v4-flash",
    "deepseek-v4-pro",
];

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum CalcField {
    Phase,
    Length,
    Current,
    Area,
    Supply,
    PowerFactor,
    AllowedDrop,
    LoadKw,
    TargetPf,
    TrKva,
    TrPctZ,
    GroundClass,
}

pub struct CalcState {
    pub phase: Phase,
    pub length: String,
    pub current: String,
    pub area: String,
    pub supply: String,
    pub power_factor: String, // cosφ for the current-side
    pub allowed_drop: String, // %
    pub load_kw: String,
    pub target_pf: String,
    pub tr_kva: String,
    pub tr_pct_z: String,
    pub ground: GroundClass,
    pub field: CalcField,
}

impl Default for CalcState {
    fn default() -> Self {
        Self {
            phase: Phase::Single2,
            length: "20".into(),
            current: "20".into(),
            area: "2.0".into(),
            supply: "100".into(),
            power_factor: "1.0".into(),
            allowed_drop: "2.0".into(),
            load_kw: "3.0".into(),
            target_pf: "0.95".into(),
            tr_kva: "75".into(),
            tr_pct_z: "4.0".into(),
            ground: GroundClass::D,
            field: CalcField::Phase,
        }
    }
}

impl CalcState {
    pub fn parse_f64(s: &str) -> Option<f64> {
        s.trim().parse().ok()
    }
    pub fn next_field(&mut self) {
        self.field = match self.field {
            CalcField::Phase => CalcField::Length,
            CalcField::Length => CalcField::Current,
            CalcField::Current => CalcField::Area,
            CalcField::Area => CalcField::Supply,
            CalcField::Supply => CalcField::PowerFactor,
            CalcField::PowerFactor => CalcField::AllowedDrop,
            CalcField::AllowedDrop => CalcField::LoadKw,
            CalcField::LoadKw => CalcField::TargetPf,
            CalcField::TargetPf => CalcField::TrKva,
            CalcField::TrKva => CalcField::TrPctZ,
            CalcField::TrPctZ => CalcField::GroundClass,
            CalcField::GroundClass => CalcField::Phase,
        };
    }
    pub fn prev_field(&mut self) {
        // 11 cycles backward by going forward 11 times.
        for _ in 0..11 { self.next_field(); }
    }
    pub fn input_field_mut(&mut self) -> Option<&mut String> {
        match self.field {
            CalcField::Length => Some(&mut self.length),
            CalcField::Current => Some(&mut self.current),
            CalcField::Area => Some(&mut self.area),
            CalcField::Supply => Some(&mut self.supply),
            CalcField::PowerFactor => Some(&mut self.power_factor),
            CalcField::AllowedDrop => Some(&mut self.allowed_drop),
            CalcField::LoadKw => Some(&mut self.load_kw),
            CalcField::TargetPf => Some(&mut self.target_pf),
            CalcField::TrKva => Some(&mut self.tr_kva),
            CalcField::TrPctZ => Some(&mut self.tr_pct_z),
            CalcField::Phase | CalcField::GroundClass => None,
        }
    }
    pub fn cycle_choice(&mut self) {
        match self.field {
            CalcField::Phase => self.phase = self.phase.next(),
            CalcField::GroundClass => self.ground = self.ground.next(),
            _ => {}
        }
    }
}

pub struct SearchState {
    pub query: String,
    pub results: Vec<Hit>,
    pub focus_input: bool, // true = typing query, false = navigating results
}

impl Default for SearchState {
    fn default() -> Self {
        Self { query: String::new(), results: Vec::new(), focus_input: true }
    }
}

pub struct FieldsState {
    pub query: String,
    pub hits: Vec<FieldHit>,
    pub focus_input: bool,
}

impl Default for FieldsState {
    fn default() -> Self {
        let hits = fields::search("");
        Self { query: String::new(), hits, focus_input: true }
    }
}

pub struct ChecklistState {
    pub template: ChkTpl,
    pub state: checklist::State,
    pub item_idx: usize,
    pub editing_note: bool,
}

impl ChecklistState {
    pub fn new() -> Self {
        let template = ChkTpl::GeneralCommissioning;
        let state = checklist::load(template);
        Self { template, state, item_idx: 0, editing_note: false }
    }
    pub fn switch_template(&mut self, t: ChkTpl) {
        // Persist current first.
        let _ = checklist::save(self.template, &self.state);
        self.template = t;
        self.state = checklist::load(t);
        self.item_idx = 0;
    }
    pub fn toggle(&mut self) {
        if let Some(slot) = self.state.checked.get_mut(self.item_idx) {
            *slot = !*slot;
            let _ = checklist::save(self.template, &self.state);
        }
    }
    pub fn move_item(&mut self, delta: i32) {
        let len = self.template.items().len();
        if len == 0 { return; }
        let max = (len - 1) as i32;
        self.item_idx = ((self.item_idx as i32 + delta).clamp(0, max)) as usize;
    }
}

pub struct App {
    pub screen: Screen,
    pub overlay: Overlay,
    pub focus: Pane,

    pub lang: Lang,
    pub model: String,

    pub law_idx: usize,
    pub topic_idx: usize,
    pub overlay_idx: usize,

    pub source_kind: Option<SourceKind>,
    pub current_title: String,
    pub status: String,

    pub answer: String,
    pub answer_scroll: u16,
    pub streaming: bool,
    pub thinking: bool,
    pub think_tick: u8,

    pub history: Vec<Msg>,
    pub saved: Vec<Conversation>,
    pub question: String,

    pub filter_active: bool,
    pub filter_query: String,

    pub calc: CalcState,
    pub last_diff: Option<LawDiff>,

    pub search: SearchState,
    pub checklist: ChecklistState,

    pub fields: FieldsState,
    pub current_field: Option<usize>,

    pub outline: Vec<Anchor>,

    pub should_quit: bool,
}

impl App {
    pub fn new(lang: Lang, model: String) -> Self {
        Self {
            screen: Screen::Banner,
            overlay: Overlay::None,
            focus: Pane::LawList,
            lang,
            model,
            law_idx: 0,
            topic_idx: 0,
            overlay_idx: 0,
            source_kind: None,
            current_title: String::new(),
            status: String::new(),
            answer: String::new(),
            answer_scroll: 0,
            streaming: false,
            thinking: false,
            think_tick: 0,
            history: Vec::new(),
            saved: Vec::new(),
            question: String::new(),
            filter_active: false,
            filter_query: String::new(),
            calc: CalcState::default(),
            last_diff: None,
            search: SearchState::default(),
            checklist: ChecklistState::new(),
            fields: FieldsState::default(),
            current_field: None,
            outline: Vec::new(),
            should_quit: false,
        }
    }

    pub fn t(&self) -> T { T::new(self.lang) }

    // ── Filtered indices for the active list pane ───────────────────────
    pub fn filtered_law_indices(&self) -> Vec<usize> {
        if self.filter_query.is_empty() {
            (0..LAWS.len()).collect()
        } else {
            let q = self.filter_query.to_lowercase();
            LAWS.iter().enumerate().filter_map(|(i, l)| {
                if l.short.to_lowercase().contains(&q)
                    || l.full.to_lowercase().contains(&q)
                    || l.summary.to_lowercase().contains(&q)
                { Some(i) } else { None }
            }).collect()
        }
    }
    pub fn filtered_topic_indices(&self) -> Vec<usize> {
        // Start from the field-restricted set if a field is selected.
        let base: Vec<usize> = match self.current_field {
            Some(fi) => fields::FIELDS
                .get(fi)
                .map(|f| f.topic_indices.iter().copied().filter(|i| *i < TOPICS.len()).collect())
                .unwrap_or_else(|| (0..TOPICS.len()).collect()),
            None => (0..TOPICS.len()).collect(),
        };
        if self.filter_query.is_empty() {
            base
        } else {
            let q = self.filter_query.to_lowercase();
            base.into_iter().filter(|&i| {
                let t = &TOPICS[i];
                t.title.to_lowercase().contains(&q)
                    || t.category.to_lowercase().contains(&q)
                    || t.brief.to_lowercase().contains(&q)
            }).collect()
        }
    }

    #[allow(dead_code)] pub fn law_count(&self) -> usize { LAWS.len() }
    #[allow(dead_code)] pub fn topic_count(&self) -> usize { TOPICS.len() }

    pub fn cur_law(&self) -> &'static LawEntry { &LAWS[self.law_idx] }
    pub fn cur_topic(&self) -> &'static Topic { &TOPICS[self.topic_idx] }

    pub fn cycle_focus(&mut self) {
        self.focus = match self.focus {
            Pane::LawList => Pane::TopicList,
            Pane::TopicList => Pane::Content,
            Pane::Content => Pane::Question,
            Pane::Question => Pane::LawList,
        };
    }

    pub fn move_selection(&mut self, delta: i32) {
        match self.focus {
            Pane::LawList => {
                let visible = self.filtered_law_indices();
                if visible.is_empty() { return; }
                let cur = visible.iter().position(|&i| i == self.law_idx).unwrap_or(0);
                let next = clamp_move(cur, delta, visible.len());
                self.law_idx = visible[next];
            }
            Pane::TopicList => {
                let visible = self.filtered_topic_indices();
                if visible.is_empty() { return; }
                let cur = visible.iter().position(|&i| i == self.topic_idx).unwrap_or(0);
                let next = clamp_move(cur, delta, visible.len());
                self.topic_idx = visible[next];
            }
            Pane::Content => {
                let scaled = delta.saturating_mul(3);
                if scaled > 0 { self.answer_scroll = self.answer_scroll.saturating_add(scaled as u16); }
                else { self.answer_scroll = self.answer_scroll.saturating_sub((-scaled) as u16); }
            }
            _ => {}
        }
    }

    pub fn scroll_to(&mut self, pos: ScrollPos) {
        if matches!(self.focus, Pane::Content) {
            self.answer_scroll = match pos {
                ScrollPos::Top => 0,
                ScrollPos::Bottom => u16::MAX,
            };
        }
    }

    pub fn clear_current_chat(&mut self) {
        if !self.history.is_empty() && !self.current_title.is_empty() {
            let _ = config::save_conversation(&self.current_title, &self.history);
        }
        self.answer.clear();
        self.history.clear();
        self.current_title.clear();
        self.source_kind = None;
        self.answer_scroll = 0;
        self.streaming = false;
        self.status = String::new();
    }

    // ── Filter ──────────────────────────────────────────────────────────
    pub fn enter_filter(&mut self) {
        if matches!(self.focus, Pane::LawList | Pane::TopicList) {
            self.filter_active = true;
        }
    }
    pub fn exit_filter(&mut self, clear: bool) {
        self.filter_active = false;
        if clear { self.filter_query.clear(); }
    }
    pub fn filter_input(&mut self, c: char) { self.filter_query.push(c); self.snap_to_filter(); }
    pub fn filter_backspace(&mut self) { self.filter_query.pop(); self.snap_to_filter(); }
    fn snap_to_filter(&mut self) {
        // Keep current selection inside the filtered set.
        match self.focus {
            Pane::LawList => {
                let v = self.filtered_law_indices();
                if !v.contains(&self.law_idx) {
                    if let Some(&first) = v.first() { self.law_idx = first; }
                }
            }
            Pane::TopicList => {
                let v = self.filtered_topic_indices();
                if !v.contains(&self.topic_idx) {
                    if let Some(&first) = v.first() { self.topic_idx = first; }
                }
            }
            _ => {}
        }
    }

    // ── Overlays ────────────────────────────────────────────────────────
    pub fn move_overlay(&mut self, delta: i32) {
        let len = match self.overlay {
            Overlay::ModelSelect => MODELS.len(),
            Overlay::History => self.saved.len().max(1),
            Overlay::Search => self.search.results.len().max(1),
            Overlay::Fields => self.fields.hits.len().max(1),
            Overlay::Outline => self.outline.len().max(1),
            Overlay::Help | Overlay::Reference | Overlay::Diff => {
                if delta > 0 { self.overlay_idx = self.overlay_idx.saturating_add(delta as usize); }
                else { self.overlay_idx = self.overlay_idx.saturating_sub((-delta) as usize); }
                return;
            }
            Overlay::Calc | Overlay::Checklist | Overlay::None => return,
        };
        self.overlay_idx = clamp_move(self.overlay_idx, delta, len);
    }

    pub fn open_help(&mut self) { self.overlay = Overlay::Help; self.overlay_idx = 0; }
    pub fn open_reference(&mut self) { self.overlay = Overlay::Reference; self.overlay_idx = 0; }
    pub fn open_calc(&mut self) { self.overlay = Overlay::Calc; }
    pub fn open_diff(&mut self) {
        if self.last_diff.is_some() {
            self.overlay = Overlay::Diff;
            self.overlay_idx = 0;
        } else {
            self.status = "差分情報がありません（一度法令を取得してください）".into();
        }
    }
    pub fn open_search(&mut self) {
        self.overlay = Overlay::Search;
        self.overlay_idx = 0;
        self.search.focus_input = true;
    }
    pub fn open_checklist(&mut self) {
        self.overlay = Overlay::Checklist;
    }
    pub fn open_fields(&mut self) {
        self.overlay = Overlay::Fields;
        self.overlay_idx = 0;
        self.fields.focus_input = true;
        self.run_field_search();
    }
    pub fn open_outline(&mut self) {
        self.outline = outline::extract(&self.answer);
        if self.outline.is_empty() {
            self.status = "解説に見出し / 条文参照がありません".into();
            return;
        }
        self.overlay = Overlay::Outline;
        self.overlay_idx = 0;
    }
    pub fn run_field_search(&mut self) {
        self.fields.hits = fields::search(&self.fields.query);
        if self.overlay_idx >= self.fields.hits.len() {
            self.overlay_idx = 0;
        }
    }
    pub fn select_field(&mut self, field_idx: usize) {
        if let Some(f) = fields::FIELDS.get(field_idx) {
            self.current_field = Some(field_idx);
            // Snap topic_idx to first relevant.
            if let Some(&first_topic) = f.topic_indices.first() {
                self.topic_idx = first_topic;
            }
            // Jump law cursor onto the first related law present in our static catalog.
            if let Some(first_law) = f.law_ids.first() {
                if let Some(li) = LAWS.iter().position(|l| &l.id == first_law) {
                    self.law_idx = li;
                }
            }
            self.status = format!("分野: {}", f.name);
        }
    }
    pub fn clear_field(&mut self) {
        if self.current_field.is_some() {
            self.current_field = None;
            self.status = "分野フィルタ解除".into();
        }
    }

    pub fn run_search(&mut self) {
        self.search.results = search::search(&self.search.query, 50);
        self.overlay_idx = 0;
        if self.search.results.is_empty() {
            let n = search::cache_count();
            self.status = if n == 0 {
                "キャッシュが空です。先に法令を取得してください。".into()
            } else {
                format!("ヒットなし（キャッシュ {} 法令から検索）", n)
            };
        } else {
            self.status = format!("ヒット {} 件", self.search.results.len());
        }
    }

    /// Push the selected search hit's article body into the answer pane.
    pub fn load_search_hit(&mut self, hit: Hit) {
        self.persist_current();
        self.current_title = format!("{} {}", hit.law_title, hit.article_number);
        self.source_kind = None;
        self.history.clear();
        self.answer = format!(
            "## {} {}\n\n{}\n\n_— キャッシュより_",
            hit.article_number,
            if hit.article_caption.is_empty() { "" } else { &hit.article_caption },
            hit.snippet,
        );
        self.answer_scroll = 0;
        self.streaming = false;
        self.status = format!("検索結果を表示: {}", self.current_title);
        // Move the LawList cursor onto the matching law if it's in our catalog.
        if let Some(idx) = LAWS.iter().position(|l| l.id == hit.law_id) {
            self.law_idx = idx;
        }
    }

    pub fn reset_for_new_topic(&mut self, title: String, kind: SourceKind) {
        self.persist_current();
        self.current_title = title;
        self.source_kind = Some(kind);
        self.answer.clear();
        self.answer_scroll = 0;
        self.history.clear();
        self.streaming = true;
        self.thinking = true;
        self.think_tick = 0;
    }

    pub fn append_token(&mut self, t: &str) {
        self.thinking = false;
        self.answer.push_str(t);
    }

    pub fn mark_thinking(&mut self) {
        self.thinking = true;
        self.think_tick = self.think_tick.wrapping_add(1);
    }

    pub fn finish_stream(&mut self) {
        self.streaming = false;
        self.thinking = false;
        if !self.answer.is_empty() {
            self.history.push(Msg::assistant(self.answer.clone()));
        }
    }

    pub fn set_error(&mut self, e: &str) {
        self.streaming = false;
        self.thinking = false;
        self.status = format!("⚠ {e}");
    }

    pub fn open_model_select(&mut self) {
        self.overlay = Overlay::ModelSelect;
        self.overlay_idx = MODELS.iter().position(|m| *m == self.model).unwrap_or(0);
    }

    pub fn open_history(&mut self) {
        self.saved = config::list_conversations();
        self.overlay = Overlay::History;
        self.overlay_idx = 0;
    }

    pub fn close_overlay(&mut self) {
        self.overlay = Overlay::None;
    }

    pub fn confirm_overlay(&mut self) -> Option<OverlayChoice> {
        match self.overlay {
            Overlay::ModelSelect => {
                let m = MODELS.get(self.overlay_idx)?.to_string();
                self.model = m.clone();
                config::save_model(&m);
                self.overlay = Overlay::None;
                Some(OverlayChoice::Model(m))
            }
            Overlay::History => {
                let conv = self.saved.get(self.overlay_idx)?.clone();
                self.overlay = Overlay::None;
                Some(OverlayChoice::Conversation(conv))
            }
            Overlay::Search => {
                let hit = self.search.results.get(self.overlay_idx)?.clone();
                self.overlay = Overlay::None;
                Some(OverlayChoice::SearchHit(hit))
            }
            Overlay::Fields => {
                let hit = self.fields.hits.get(self.overlay_idx)?.clone();
                self.overlay = Overlay::None;
                Some(OverlayChoice::Field(hit.idx))
            }
            Overlay::Outline => {
                let a = self.outline.get(self.overlay_idx)?.clone();
                self.overlay = Overlay::None;
                Some(OverlayChoice::OutlineAnchor(a))
            }
            _ => None,
        }
    }

    pub fn load_conversation(&mut self, conv: Conversation) {
        self.persist_current();
        self.current_title = conv.title.clone();
        self.history = conv.messages.iter().filter_map(|m| {
            match m.role.as_str() {
                "system" => None,
                "user" => Some(Msg::user(m.content.clone())),
                "assistant" => Some(Msg::assistant(m.content.clone())),
                _ => None,
            }
        }).collect();
        self.answer = self.history.iter()
            .rev()
            .find(|m| m.role == "assistant")
            .map(|m| m.content.clone())
            .unwrap_or_default();
        self.answer_scroll = 0;
        self.streaming = false;
        self.source_kind = None;
        self.status = format!("履歴を読み込み: {}", self.current_title);
    }

    pub fn persist_current(&self) {
        if !self.history.is_empty() && !self.current_title.is_empty() {
            let _ = config::save_conversation(&self.current_title, &self.history);
        }
    }
}

pub enum OverlayChoice {
    Model(String),
    Conversation(Conversation),
    SearchHit(Hit),
    Field(usize),
    OutlineAnchor(Anchor),
}

fn clamp_move(cur: usize, delta: i32, len: usize) -> usize {
    if len == 0 { return 0; }
    let max = (len - 1) as i32;
    ((cur as i32 + delta).clamp(0, max)) as usize
}
