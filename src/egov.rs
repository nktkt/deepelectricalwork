//! Minimal client for the e-Gov 法令API v2.
//!
//! Endpoint reference (公開仕様):
//!   GET https://laws.e-gov.go.jp/api/2/law_data/{law_id}?law_full_text_format=xml
//!
//! Returns the law's XML body. We do a light extraction of article text rather
//! than a full structural parse — for an explanation tool that's enough.

use anyhow::{anyhow, Context, Result};
use std::time::Duration;

const BASE: &str = "https://laws.e-gov.go.jp/api/2";

#[derive(Clone)]
pub struct EgovClient {
    http: reqwest::Client,
}

#[derive(Debug, Clone)]
#[allow(dead_code)] // law_id / title surfaced for future UI use
pub struct LawText {
    pub law_id: String,
    pub title: String,
    pub articles: Vec<Article>,
}

#[derive(Debug, Clone)]
pub struct Article {
    pub number: String, // e.g. "第一条"
    pub caption: String, // 見出し（任意）
    pub body: String,   // 平文
}

impl EgovClient {
    pub fn new() -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent("deepelectricalwork/0.1 (+https://example.invalid)")
            .timeout(Duration::from_secs(60))
            .build()?;
        Ok(Self { http })
    }

    pub async fn fetch_law(&self, law_id: &str) -> Result<LawText> {
        let url = format!("{BASE}/law_data/{law_id}?law_full_text_format=xml");
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .with_context(|| format!("e-Gov request failed for {law_id}"))?;
        if !resp.status().is_success() {
            return Err(anyhow!("e-Gov HTTP {} for {law_id}", resp.status()));
        }
        let body = resp.text().await.context("read e-Gov body")?;
        Ok(parse_law_xml(law_id, &body))
    }
}

/// Tiny streaming-style XML extractor — pulls out the <LawTitle> and the
/// articles. We accept text only inside <ArticleTitle>, <ArticleCaption>,
/// and the various sentence elements of <Article>.
fn parse_law_xml(law_id: &str, xml: &str) -> LawText {
    use quick_xml::events::Event;
    use quick_xml::Reader;

    let mut r = Reader::from_str(xml);
    r.config_mut().trim_text(true);

    let mut title = String::new();
    let mut articles: Vec<Article> = Vec::new();

    let mut depth_in_article = 0u32;
    let mut depth_in_title = 0u32;
    let mut depth_in_caption = 0u32;
    let mut depth_in_article_title = 0u32;

    let mut cur_caption = String::new();
    let mut cur_number = String::new();
    let mut cur_body = String::new();

    let mut buf = Vec::new();
    loop {
        match r.read_event_into(&mut buf) {
            Err(_) => break,
            Ok(Event::Eof) => break,
            Ok(Event::Start(e)) => {
                match e.name().as_ref() {
                    b"LawTitle" => depth_in_title += 1,
                    b"Article" => {
                        depth_in_article += 1;
                        cur_caption.clear();
                        cur_number.clear();
                        cur_body.clear();
                    }
                    b"ArticleCaption" => depth_in_caption += 1,
                    b"ArticleTitle" => depth_in_article_title += 1,
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                match e.name().as_ref() {
                    b"LawTitle" => depth_in_title = depth_in_title.saturating_sub(1),
                    b"Article" => {
                        depth_in_article = depth_in_article.saturating_sub(1);
                        if depth_in_article == 0 && !cur_number.is_empty() {
                            articles.push(Article {
                                number: std::mem::take(&mut cur_number),
                                caption: std::mem::take(&mut cur_caption),
                                body: std::mem::take(&mut cur_body).trim().to_string(),
                            });
                        }
                    }
                    b"ArticleCaption" => depth_in_caption = depth_in_caption.saturating_sub(1),
                    b"ArticleTitle" => depth_in_article_title = depth_in_article_title.saturating_sub(1),
                    b"Sentence" | b"Paragraph" | b"Item" | b"Subitem1" | b"Subitem2" => {
                        if depth_in_article > 0 && depth_in_caption == 0 && depth_in_article_title == 0 {
                            cur_body.push('\n');
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(t)) => {
                let s = t.unescape().unwrap_or_default().into_owned();
                if depth_in_title > 0 {
                    title.push_str(&s);
                } else if depth_in_article_title > 0 {
                    cur_number.push_str(&s);
                } else if depth_in_caption > 0 {
                    cur_caption.push_str(&s);
                } else if depth_in_article > 0 {
                    if !cur_body.is_empty() && !cur_body.ends_with('\n') {
                        cur_body.push(' ');
                    }
                    cur_body.push_str(&s);
                }
            }
            _ => {}
        }
        buf.clear();
    }

    LawText {
        law_id: law_id.to_string(),
        title: if title.is_empty() { law_id.to_string() } else { title },
        articles,
    }
}

impl LawText {
    pub fn excerpt(&self, max_chars: usize) -> String {
        let mut out = String::new();
        for a in &self.articles {
            if !a.caption.is_empty() {
                out.push_str(&a.caption);
                out.push('\n');
            }
            out.push_str(&a.number);
            out.push('\n');
            out.push_str(&a.body);
            out.push_str("\n\n");
            if out.chars().count() > max_chars {
                out.push_str("…（以下省略）\n");
                break;
            }
        }
        out
    }
}
