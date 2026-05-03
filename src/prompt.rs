//! System / user prompt construction for the electrical-work assistant.

use crate::i18n::Lang;
use crate::laws::{LawEntry, Topic};

pub fn system_prompt(lang: Lang) -> String {
    let base = "あなたは日本の電気工事を補助する技術アシスタントです。\
     回答は次の方針で行ってください:\n\
     1. 法的根拠（電気事業法・電気工事士法・電気工事業法・電気用品安全法・電技省令／電技解釈）が\
        ある場合は条文番号を必ず示す。\n\
     2. 実務手順は箇条書きで、初心者でも追える粒度で書く。\n\
     3. 安全に関わる事項（感電・短絡・PSE非適合・無資格作業）は明確に警告する。\n\
     4. 数値（許容電流・絶縁抵抗値・接地抵抗値・離隔距離など）は単位を必ず付ける。\n\
     5. 推測で答えない。根拠が不確かな場合は「要確認」と明示し、参照すべき条文や規格名（JIS, 内線規程など）を示す。\n\
     6. 応答は Markdown。見出し（##）と箇条書きを活用する。\n\
     7. **Markdown テーブル（| ... | 形式）は絶対に使わない**。比較やリストは必ず\
        箇条書き（`-` または `*`）か `### 小見出し` で表現する。\n\
     なお、本ツールの回答は学習・参考用であり、最終的な施工判断は有資格者が行う必要があることを忘れない。";
    format!("{base}\n\n{}", lang.output_directive())
}

pub fn law_brief_prompt(law: &LawEntry, excerpt: &str) -> String {
    format!(
        "次の法令について、電気工事の現場で役立つ要点を解説してください。\n\n\
         # 法令\n{}（{}）\n\n\
         # 概要メモ\n{}\n\n\
         # 抽出した条文（先頭から一部）\n```\n{}\n```\n\n\
         以下の構成で出力してください:\n\
         ## 適用範囲\n\
         ## 工事従事者が押さえるべき条文（条番号付き）\n\
         ## 違反時のリスク\n\
         ## 関連する省令・告示・規程\n",
        law.short, law.full, law.summary, excerpt
    )
}

pub fn topic_prompt(topic: &Topic) -> String {
    format!(
        "「{}」（カテゴリ: {}）について、電気工事士が現場で使える形で解説してください。\n\n\
         概要メモ: {}\n\n\
         以下の構成で出力してください:\n\
         ## 要点\n\
         ## 法的根拠 / 規程\n\
         ## 数値基準（あれば）\n\
         ## 実務手順\n\
         ## よくある失敗・安全上の注意\n",
        topic.title, topic.category, topic.brief
    )
}
