//! Inspection checklist templates + persistent state.
//!
//! Items are common-practice inspection points for Japanese electrical work
//! (条文ベースで一般的に行う項目)。判断は有資格者が行うため、本リストは漏れ防止の
//! ガイドとして使う想定。

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Template {
    GeneralCommissioning,  // 一般用電気工作物 竣工検査
    PrivateCommissioning,  // 自家用電気工作物 竣工検査
    AnnualInspection,      // 定期点検（年次）
}

impl Template {
    pub fn label(self) -> &'static str {
        match self {
            Template::GeneralCommissioning => "竣工検査（一般用電気工作物）",
            Template::PrivateCommissioning => "竣工検査（自家用電気工作物）",
            Template::AnnualInspection     => "定期点検（年次）",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Template::GeneralCommissioning => Template::PrivateCommissioning,
            Template::PrivateCommissioning => Template::AnnualInspection,
            Template::AnnualInspection     => Template::GeneralCommissioning,
        }
    }
    pub fn items(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Template::GeneralCommissioning => GENERAL,
            Template::PrivateCommissioning => PRIVATE,
            Template::AnnualInspection     => ANNUAL,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Template::GeneralCommissioning => "general",
            Template::PrivateCommissioning => "private",
            Template::AnnualInspection     => "annual",
        }
    }
}

const GENERAL: &[(&str, &str)] = &[
    ("外観目視", "造営材への固定、接続部のゆるみ、被覆損傷、配線方式の適合"),
    ("接続確認", "差込部・端子台のトルク、圧着端子のかしめ、コンセント極性"),
    ("絶縁抵抗測定", "対地電圧150V以下=0.1MΩ、150〜300V=0.2MΩ、300V超=0.4MΩ（電技 第58条）"),
    ("接地抵抗測定", "D種=100Ω以下、漏電遮断器併用で500Ω以下（電技解釈 第17条）"),
    ("導通試験", "全分岐回路で電線の断線・極性・短絡有無"),
    ("漏電遮断器試験", "テストボタン動作、定格感度電流(15/30mA)、動作時間（0.1秒以内）"),
    ("分電盤表示", "回路名称・定格電流・改修履歴の記載"),
    ("メタルラス壁の絶縁", "電線管がメタルラスと電気的に絶縁されていること"),
    ("通電試験", "全コンセント・照明・スイッチで動作確認"),
    ("電力会社連系申込", "供給開始通知 / 計器取付の確認"),
];

const PRIVATE: &[(&str, &str)] = &[
    ("保安規程の確認", "選任主任技術者・保安規程の届出済みか"),
    ("受電設備の外観", "キュービクル扉・PAS/UGS・避雷器の外観"),
    ("高圧絶縁抵抗測定", "1000Vメガで高圧母線・ケーブル（一般に >1000MΩ）"),
    ("接地抵抗測定", "A種=10Ω以下、B種=計算値以下、C/D種"),
    ("継電器試験", "OCR/OVR/UVR/DGR/SGRの動作値・動作時間（電力会社協議値）"),
    ("低圧絶縁抵抗測定", "電技 第58条 基準値"),
    ("インターロック確認", "断路器・遮断器の操作順序、機械的拘束"),
    ("非常用発電機試験", "起動・電圧確立時間、燃料・冷却"),
    ("接地端子箱", "端子の腐食・接続"),
    ("使用前自己確認", "電気事業法 第43〜45条の手続き完了"),
    ("竣工図書", "単線結線図・系統図・試験成績書一式"),
    ("通電試験", "受電・連系の手順書通り実施"),
];

const ANNUAL: &[(&str, &str)] = &[
    ("外観点検", "母線・ケーブル・絶縁体の劣化、変色、油漏れ"),
    ("絶縁抵抗測定", "前回値との比較、降下傾向の確認"),
    ("接地抵抗測定", "降雨等の条件補正含めて記録"),
    ("継電器動作確認", "定期試験（保安規程に従う）"),
    ("変圧器油試験", "絶縁油の絶縁破壊電圧 / 酸価（高圧変圧器）"),
    ("PAS/UGS開閉動作", "手動・自動の開閉確認"),
    ("非常用発電機運転", "無負荷/負荷運転の記録"),
    ("点検記録の保存", "電気事業法上の保存期間（一般3年）"),
];

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct State {
    pub checked: Vec<bool>,
    pub note: String,
}

pub fn load(template: Template) -> State {
    let Some(p) = state_path(template) else { return default_state(template) };
    let Ok(s) = std::fs::read_to_string(p) else { return default_state(template) };
    let mut st: State = serde_json::from_str(&s).unwrap_or_else(|_| default_state(template));
    if st.checked.len() != template.items().len() {
        st.checked.resize(template.items().len(), false);
    }
    st
}

pub fn save(template: Template, state: &State) -> bool {
    let Some(p) = state_path(template) else { return false };
    let Ok(s) = serde_json::to_string_pretty(state) else { return false };
    std::fs::write(p, s).is_ok()
}

fn default_state(template: Template) -> State {
    State { checked: vec![false; template.items().len()], note: String::new() }
}

fn state_path(template: Template) -> Option<PathBuf> {
    let dir = crate::config::config_dir()?.join("checklists");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir.join(format!("{}.json", template.key())))
}

/// Build a Markdown summary of the current checklist state for sending to DeepSeek.
pub fn render_for_review(template: Template, state: &State) -> String {
    let items = template.items();
    let mut out = String::new();
    out.push_str(&format!("# {} 状況\n\n", template.label()));
    out.push_str("## チェック済み\n");
    let mut any_done = false;
    for (i, (title, _)) in items.iter().enumerate() {
        if *state.checked.get(i).unwrap_or(&false) {
            out.push_str(&format!("- [x] {}\n", title));
            any_done = true;
        }
    }
    if !any_done { out.push_str("（なし）\n"); }
    out.push_str("\n## 未チェック\n");
    let mut any_undone = false;
    for (i, (title, desc)) in items.iter().enumerate() {
        if !*state.checked.get(i).unwrap_or(&false) {
            out.push_str(&format!("- [ ] {}（{}）\n", title, desc));
            any_undone = true;
        }
    }
    if !any_undone { out.push_str("（なし）\n"); }
    if !state.note.trim().is_empty() {
        out.push_str("\n## 現場メモ\n");
        out.push_str(&state.note);
        out.push('\n');
    }
    out
}

pub fn review_prompt(template: Template, state: &State) -> String {
    format!(
        "以下は{}の現状チェックリストです。\n\n{}\n\n\
         **依頼:**\n\
         1. **未チェック項目のうち、安全上または法令上 必ず実施すべきもの** を優先順位付きで指摘してください。\n\
         2. **チェック済みでも追加確認が必要な点**（記録方法・基準値の妥当性等）があれば挙げてください。\n\
         3. **次に取るべきアクション** を3つ以内の箇条書きで示してください。\n\
         4. 該当する条文がある場合は条文番号も付けてください。",
        template.label(),
        render_for_review(template, state),
    )
}
