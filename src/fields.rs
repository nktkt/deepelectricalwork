//! Pre-defined electrical-work fields/disciplines + a small search-aid scorer.
//!
//! The user picks a field from the `F` overlay; the picker also accepts free
//! text ("やりたいこと") and reorders fields by match score, so a user who
//! doesn't know the right category can still find it.

use crate::laws::TOPICS;

pub struct Field {
    pub name: &'static str,
    pub description: &'static str,
    pub aliases: &'static [&'static str],
    pub keywords: &'static [&'static str],
    pub law_ids: &'static [&'static str],
    pub topic_indices: &'static [usize],
}

pub const FIELDS: &[Field] = &[
    Field {
        name: "資格・登録",
        description: "電気工事士免状・電気工事業の登録・主任電気工事士などの人と事業者の制度",
        aliases: &["免状", "登録", "資格取得", "免許", "電気工事士"],
        keywords: &["第二種", "第一種", "認定", "特種", "主任", "申請", "更新"],
        law_ids: &["335AC1000000139", "345AC0000000096"],
        topic_indices: &[0, 1, 2, 3],
    },
    Field {
        name: "設計・計画",
        description: "負荷想定・幹線サイズ・分岐回路・電圧降下など、施工前の電気設備計画",
        aliases: &["設計", "計画", "見積", "図面"],
        keywords: &["負荷計算", "幹線", "電圧降下", "需要率", "分岐"],
        law_ids: &["412M50004000052"],
        topic_indices: &[6, 7, 8],
    },
    Field {
        name: "屋内配線工事",
        description: "住宅・小規模店舗のコンセント / スイッチ / 照明 / 配線方式の選定と施工",
        aliases: &["コンセント", "スイッチ", "照明", "配線", "増設", "リフォーム"],
        keywords: &["VVF", "PF管", "金属管", "ケーブル", "回路増設"],
        law_ids: &["335AC1000000139", "412M50004000052"],
        topic_indices: &[7, 8, 10, 11, 12],
    },
    Field {
        name: "電線・ケーブル",
        description: "電線種別の選定 / 許容電流 / 布設方法 / 周囲温度補正",
        aliases: &["電線", "ケーブル", "VVF", "VVR", "CV", "IV"],
        keywords: &["許容電流", "断面積", "減少係数", "布設", "支持間隔"],
        law_ids: &["412M50004000052"],
        topic_indices: &[6, 10, 11],
    },
    Field {
        name: "接地工事",
        description: "A種/B種/C種/D種接地の適用区分・抵抗値・接地線の太さ・接地極の選定",
        aliases: &["接地", "アース", "ground", "earthing"],
        keywords: &["A種", "B種", "C種", "D種", "接地抵抗", "接地極", "等電位"],
        law_ids: &["412M50004000052"],
        topic_indices: &[4, 15],
    },
    Field {
        name: "保護装置（遮断器・漏電）",
        description: "配線用遮断器（MCCB） / 漏電遮断器（ELCB） / ヒューズの選定・設置義務",
        aliases: &["遮断器", "ブレーカー", "漏電遮断器", "ELCB", "MCCB", "ヒューズ"],
        keywords: &["過電流", "漏電", "感度電流", "短絡", "投入容量", "1.25倍"],
        law_ids: &["412M50004000052"],
        topic_indices: &[8, 9],
    },
    Field {
        name: "高圧・自家用電気工作物",
        description: "キュービクル / PAS / 主任技術者 / 保安規程 / 受変電設備の運用",
        aliases: &["高圧", "自家用", "キュービクル", "受変電", "主任技術者"],
        keywords: &["保安規程", "PAS", "UGS", "OCR", "DGR", "高圧ケーブル", "継電器"],
        law_ids: &["339AC0000000170"],
        topic_indices: &[1, 13],
    },
    Field {
        name: "検査・試験",
        description: "竣工検査 / 絶縁抵抗測定 / 接地抵抗測定 / 漏電遮断器の動作試験",
        aliases: &["検査", "試験", "メガー", "測定", "計測"],
        keywords: &["絶縁抵抗", "接地抵抗", "通電試験", "メガー", "動作確認"],
        law_ids: &["339AC0000000170", "412M50004000052"],
        topic_indices: &[13, 14, 15],
    },
    Field {
        name: "保守・点検",
        description: "定期点検 / 年次点検 / 不具合対応 / 記録保存",
        aliases: &["点検", "保守", "メンテナンス", "定期"],
        keywords: &["年次", "月例", "目視", "劣化", "記録", "更新"],
        law_ids: &["339AC0000000170"],
        topic_indices: &[13, 14, 15],
    },
    Field {
        name: "電気用品安全（PSE）",
        description: "電気用品安全法に基づくPSEマーク / 特定電気用品 / 製造・輸入届出",
        aliases: &["PSE", "電気用品", "ひし形", "丸形"],
        keywords: &["特定電気用品", "適合性検査", "届出事業者", "技術基準適合"],
        law_ids: &["336AC0000000234"],
        topic_indices: &[18],
    },
    Field {
        name: "電力会社連系・申込",
        description: "供給申込 / 計器取付 / 系統連系 / 託送・接続料",
        aliases: &["連系", "申込", "電力会社", "供給開始"],
        keywords: &["接続申込", "計量器", "系統連系", "託送"],
        law_ids: &["339AC0000000170"],
        topic_indices: &[],
    },
    Field {
        name: "安全・緊急対応",
        description: "活線作業時の保護具 / 感電応急処置 / 火災対応 / 立入禁止措置",
        aliases: &["安全", "感電", "火災", "緊急", "応急処置", "保護具"],
        keywords: &["絶縁手袋", "AED", "心肺蘇生", "停電作業", "短絡"],
        law_ids: &["339AC0000000170"],
        topic_indices: &[16, 17],
    },
    Field {
        name: "再生可能エネルギー設備",
        description: "太陽光発電 / 蓄電池 / EV充電設備 / V2H の電気工事",
        aliases: &["太陽光", "蓄電池", "PV", "EV", "充電", "V2H"],
        keywords: &["パワコン", "DC", "系統連系", "アレイ", "FIT"],
        law_ids: &["339AC0000000170"],
        topic_indices: &[],
    },
];

#[derive(Clone, Debug)]
pub struct FieldHit {
    pub idx: usize,
    pub score: u32,
}

pub fn search(query: &str) -> Vec<FieldHit> {
    let q = query.trim().to_lowercase();
    let mut out: Vec<FieldHit> = Vec::with_capacity(FIELDS.len());
    for (idx, f) in FIELDS.iter().enumerate() {
        let score = if q.is_empty() {
            // Stable order when no query.
            (FIELDS.len() - idx) as u32
        } else {
            score_field(f, &q)
        };
        if q.is_empty() || score > 0 {
            out.push(FieldHit { idx, score });
        }
    }
    out.sort_by(|a, b| b.score.cmp(&a.score).then(a.idx.cmp(&b.idx)));
    out
}

fn score_field(f: &Field, q: &str) -> u32 {
    let mut s = 0u32;
    if f.name.to_lowercase().contains(q) { s += 8; }
    for a in f.aliases { if a.to_lowercase().contains(q) { s += 5; } }
    for k in f.keywords { if k.to_lowercase().contains(q) { s += 3; } }
    if f.description.to_lowercase().contains(q) { s += 2; }
    // Topic / law fall-through: if a topic title in this field matches.
    for &ti in f.topic_indices {
        if let Some(t) = TOPICS.get(ti) {
            if t.title.to_lowercase().contains(q) || t.brief.to_lowercase().contains(q) {
                s += 1;
            }
        }
    }
    s
}
