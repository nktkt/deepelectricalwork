//! Curated catalog of laws and topics relevant to Japanese electrical work.
//! Law IDs follow the e-Gov 法令API convention.

#[derive(Clone, Debug)]
pub struct LawEntry {
    pub id: &'static str,
    pub short: &'static str,
    pub full: &'static str,
    pub summary: &'static str,
}

pub const LAWS: &[LawEntry] = &[
    LawEntry {
        id: "339AC0000000170",
        short: "電気事業法",
        full: "電気事業法",
        summary: "電気事業の運営、電気工作物の保安、技術基準への適合義務などを定める基本法。",
    },
    LawEntry {
        id: "335AC1000000139",
        short: "電気工事士法",
        full: "電気工事士法",
        summary: "電気工事の作業に従事する者の資格・義務（第一種・第二種電気工事士、認定電気工事従事者など）を定める。",
    },
    LawEntry {
        id: "336AC0000000234",
        short: "電気用品安全法",
        full: "電気用品安全法",
        summary: "電気用品の製造・輸入・販売における安全確保（PSEマーク制度）を定める。",
    },
    LawEntry {
        id: "345AC0000000096",
        short: "電気工事業法",
        full: "電気工事業の業務の適正化に関する法律",
        summary: "電気工事業者の登録、主任電気工事士の選任、業務の適正化を定める。",
    },
    LawEntry {
        id: "412M50004000052",
        short: "電気設備技術基準",
        full: "電気設備に関する技術基準を定める省令",
        summary: "電気設備が満たすべき技術基準（保安原則）を定める省令。電技解釈と併読する。",
    },
];

#[derive(Clone, Debug)]
pub struct Topic {
    pub title: &'static str,
    pub category: &'static str,
    pub brief: &'static str,
}

pub const TOPICS: &[Topic] = &[
    // 資格・登録
    Topic { title: "第二種電気工事士の作業範囲", category: "資格", brief: "一般用電気工作物（600V以下、住宅・小規模店舗）の作業範囲。" },
    Topic { title: "第一種電気工事士の作業範囲", category: "資格", brief: "自家用電気工作物（最大電力500kW未満）を含む作業範囲。" },
    Topic { title: "認定電気工事従事者", category: "資格", brief: "簡易電気工事（自家用600V以下）に従事できる資格。" },
    Topic { title: "電気工事業の登録手続き", category: "事業者", brief: "登録 / 通知の区分、主任電気工事士の選任要件。" },

    // 施工技術
    Topic { title: "接地工事の種類（A/B/C/D種）", category: "施工", brief: "種別ごとの接地抵抗値・適用範囲・接地線太さ。" },
    Topic { title: "絶縁抵抗の基準値", category: "施工", brief: "対地電圧別の最低絶縁抵抗値（電技省令第58条）。" },
    Topic { title: "電線の許容電流", category: "施工", brief: "周囲温度・電流減少係数を考慮した許容電流の選定。" },
    Topic { title: "幹線の太さの決定", category: "施工", brief: "電動機・電熱器を含む需要率に基づく幹線サイズ算定。" },
    Topic { title: "分岐回路の保護", category: "施工", brief: "過電流遮断器の容量と分岐回路の電線太さ。" },
    Topic { title: "漏電遮断器の設置義務", category: "施工", brief: "対地電圧150V超の機械器具など、設置義務のあるケース。" },
    Topic { title: "金属管工事の施工方法", category: "施工", brief: "管端処理、ボンディング、防湿。" },
    Topic { title: "ケーブル工事の支持間隔", category: "施工", brief: "造営材沿い・垂直部の支持点間距離。" },
    Topic { title: "メタルラス張り壁の貫通", category: "施工", brief: "電線管とメタルラスを電気的に絶縁する処理。" },

    // 検査・試験
    Topic { title: "竣工検査の手順", category: "検査", brief: "目視 → 絶縁抵抗 → 接地抵抗 → 導通 → 通電試験。" },
    Topic { title: "絶縁抵抗計（メガー）の使い方", category: "検査", brief: "測定電圧・接続方法・安全注意。" },
    Topic { title: "接地抵抗計の使い方", category: "検査", brief: "三電極法・補助電極の配置。" },

    // 安全
    Topic { title: "活線作業時の保護具", category: "安全", brief: "絶縁手袋・絶縁衣・保護帽の使用基準。" },
    Topic { title: "感電時の応急処置", category: "安全", brief: "電源遮断 → 救出 → AED・心肺蘇生。" },

    // 電気用品安全法
    Topic { title: "PSEマーク（特定 / 特定以外）", category: "PSE", brief: "ひし形と丸形の違い、対象品目、表示義務。" },
];
