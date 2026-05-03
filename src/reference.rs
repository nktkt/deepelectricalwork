//! Static quick-reference tables for the on-site electrical worker.
//! All numerical values are from Japanese electrical standards
//! (電技省令・電技解釈・内線規程) — facts, summarised in original wording.

pub struct Section {
    pub title: &'static str,
    pub rows: &'static [&'static [&'static str]],
}

pub const SECTIONS: &[Section] = &[
    Section {
        title: "絶縁抵抗の最小値（電技省令 第58条）",
        rows: &[
            &["対地電圧", "最小絶縁抵抗値"],
            &["150V以下", "0.1 MΩ"],
            &["150V超〜300V以下", "0.2 MΩ"],
            &["300V超", "0.4 MΩ"],
        ],
    },
    Section {
        title: "接地工事の種類と接地抵抗値（電技解釈 第17条）",
        rows: &[
            &["種別", "適用", "接地抵抗値"],
            &["A種", "高圧・特別高圧機器の鉄台等", "10 Ω以下"],
            &["B種", "変圧器の低圧側中性点", "150/Ig Ω以下（条件により25/50）"],
            &["C種", "300V超の低圧機器の鉄台等", "10 Ω以下（漏電遮断器併用で500以下）"],
            &["D種", "300V以下の低圧機器の鉄台等", "100 Ω以下（漏電遮断器併用で500以下）"],
        ],
    },
    Section {
        title: "600V CV ケーブル（3心）の許容電流（空中暗渠・周囲30℃ 目安）",
        rows: &[
            &["公称断面積", "許容電流"],
            &["2.0 mm²", "約 27 A"],
            &["3.5 mm²", "約 37 A"],
            &["5.5 mm²", "約 49 A"],
            &["8 mm²",   "約 61 A"],
            &["14 mm²",  "約 88 A"],
            &["22 mm²",  "約 115 A"],
            &["38 mm²",  "約 162 A"],
        ],
    },
    Section {
        title: "電気工事士の作業範囲",
        rows: &[
            &["資格", "範囲"],
            &["第二種電気工事士", "一般用電気工作物（住宅・小規模店舗、600V以下）"],
            &["第一種電気工事士", "一般用 + 自家用電気工作物（最大電力500kW未満）"],
            &["認定電気工事従事者", "自家用の簡易電気工事（600V以下、特別教育修了者）"],
            &["特種電気工事資格者", "ネオン工事 / 非常用予備発電装置工事"],
        ],
    },
    Section {
        title: "PSEマーク（電気用品安全法）",
        rows: &[
            &["区分", "対象例", "マーク"],
            &["特定電気用品", "電気温水器、配線用差込接続器、ヒューズ等（116品目）", "ひし形 PSE"],
            &["特定以外", "テレビ、洗濯機、扇風機、LED ランプ等", "丸形 PSE"],
        ],
    },
    Section {
        title: "漏電遮断器の設置義務（電技解釈 第36条 抜粋）",
        rows: &[
            &["条件", "対応"],
            &["対地電圧150V超の金属製外箱を持つ機械器具", "原則として漏電遮断器が必要"],
            &["水気のある場所で使用する機械器具", "対地電圧に関わらず漏電遮断器が必要"],
            &["二重絶縁構造", "漏電遮断器省略可"],
        ],
    },
    Section {
        title: "幹線・分岐回路の主な目安（内線規程）",
        rows: &[
            &["項目", "値"],
            &["コンセント分岐回路", "20 A 配線用遮断器 + 1.6 mm 以上"],
            &["20 A コンセント回路", "電線 2.0 mm 以上 推奨"],
            &["30 A 専用回路", "電線 2.6 mm 以上 / 30 A コンセント"],
            &["接地極付コンセント", "200V 機器・洗濯機・電子レンジ等"],
        ],
    },
];

pub fn render() -> String {
    let mut out = String::new();
    for s in SECTIONS {
        out.push_str("## ");
        out.push_str(s.title);
        out.push('\n');
        for row in s.rows {
            out.push_str("- ");
            for (i, cell) in row.iter().enumerate() {
                if i > 0 { out.push_str("  /  "); }
                out.push_str(cell);
            }
            out.push('\n');
        }
        out.push('\n');
    }
    out
}
