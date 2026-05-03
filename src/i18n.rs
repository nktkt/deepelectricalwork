//! Two-language UI strings (Japanese / English) and the language tag passed to DeepSeek.

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Lang { Ja, En }

impl Lang {
    pub fn from_str(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "en" | "english" => Lang::En,
            _ => Lang::Ja,
        }
    }
    pub fn code(self) -> &'static str {
        match self { Lang::Ja => "ja", Lang::En => "en" }
    }
    pub fn label(self) -> &'static str {
        match self { Lang::Ja => "日本語 (Japanese)", Lang::En => "English" }
    }
    pub fn output_directive(self) -> &'static str {
        match self {
            Lang::Ja => "出力は必ず日本語で行ってください。",
            Lang::En => "Always write your answer in English.",
        }
    }
}

pub struct T {
    pub lang: Lang,
}

macro_rules! t {
    ($self:expr, $ja:expr, $en:expr) => {
        match $self.lang { Lang::Ja => $ja, Lang::En => $en }
    };
}

#[allow(dead_code)] // some labels reserved for future use
impl T {
    pub fn new(lang: Lang) -> Self { Self { lang } }
    pub fn pane_laws(&self) -> &'static str { t!(self, "法令", "Laws") }
    pub fn pane_topics(&self) -> &'static str { t!(self, "トピック", "Topics") }
    pub fn pane_explain(&self) -> &'static str { t!(self, "解説", "Explanation") }
    pub fn pane_question(&self) -> &'static str { t!(self, "質問", "Question") }
    pub fn pane_history(&self) -> &'static str { t!(self, "履歴", "History") }
    pub fn pane_model(&self) -> &'static str { t!(self, "モデル", "Model") }
    pub fn pane_lang(&self) -> &'static str { t!(self, "言語", "Language") }
    pub fn streaming(&self) -> &'static str { t!(self, "生成中…", "streaming…") }
    pub fn empty_hint(&self) -> &'static str {
        t!(self,
            "左の一覧から法令またはトピックを選び、Enter で解説を生成します。",
            "Pick a law or topic from the left and press Enter to generate an explanation.")
    }
    pub fn keys_short(&self) -> &'static str {
        t!(self,
            "Tab パネル / ↑↓ 選択 / Enter 解説 / f 質問 / m モデル / l 言語 / H 履歴 / q 終了",
            "Tab pane / ↑↓ select / Enter explain / f question / m model / l language / H history / q quit")
    }
    pub fn question_placeholder(&self) -> &'static str {
        t!(self,
            "追質問を入力（Enterで送信、Tabでパネル切替、Escで解除）",
            "Type a follow-up (Enter to send, Tab to switch pane, Esc to defocus)")
    }
    pub fn lang_select_title(&self) -> &'static str {
        t!(self, "言語を選択 (↑↓ Enter)", "Select language (↑↓ Enter)")
    }
    pub fn model_select_title(&self) -> &'static str {
        t!(self, "モデルを選択 (↑↓ Enter, Esc で閉じる)", "Select model (↑↓ Enter, Esc to close)")
    }
    pub fn history_title(&self) -> &'static str {
        t!(self, "会話履歴 (↑↓ Enter で開く, Esc で閉じる)", "Conversation history (↑↓ Enter to open, Esc to close)")
    }
    pub fn history_empty(&self) -> &'static str {
        t!(self, "履歴はまだありません。", "No conversations yet.")
    }
    pub fn banner_tag(&self) -> &'static str {
        t!(self,
            "電気工事補助 — e-Gov 法令API × DeepSeek",
            "Japanese electrical-work assistant — e-Gov law API × DeepSeek")
    }
    pub fn press_to_continue(&self) -> &'static str {
        t!(self, "何かキーを押して続行…", "Press any key to continue…")
    }
}
