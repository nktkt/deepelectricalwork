//! deepelectricalwork — TUI assistant for Japanese electrical work.

mod app;
mod cache;
mod calc;
mod checklist;
mod config;
mod deepseek;
mod egov;
mod fields;
mod i18n;
mod laws;
mod markdown;
mod outline;
mod prompt;
mod reference;
mod search;
mod time;
mod ui;

use anyhow::{Context, Result};
use app::{App, Overlay, OverlayChoice, Pane, Screen, ScrollPos, SourceKind, MODELS};
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture, Event, EventStream, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use deepseek::{DeepSeek, Msg, StreamEv};
use futures::StreamExt;
use i18n::Lang;
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::{self, Stdout};
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<()> {
    load_env();
    let api_key = std::env::var("DEEPSEEK_API_KEY")
        .context("DEEPSEEK_API_KEY not set (put it in .env or ~/.config/deepelectricalwork/.env)")?;

    let model = config::load_model().unwrap_or_else(|| {
        std::env::var("DEEPSEEK_MODEL").unwrap_or_else(|_| "deepseek-v4-flash".into())
    });
    let lang_pref = config::load_lang().map(|s| Lang::from_str(&s));
    let lang = lang_pref.unwrap_or(Lang::Ja);

    let ds = DeepSeek::new(api_key, model.clone())?;
    let egov = egov::EgovClient::new()?;

    let mut app = App::new(lang, model);
    if lang_pref.is_none() {
        // First run — banner then language select.
        app.screen = Screen::Banner;
    } else {
        app.screen = Screen::Banner;
    }

    let mut term = setup_terminal()?;
    let result = run(&mut term, &mut app, ds, egov, lang_pref.is_none()).await;
    teardown_terminal(&mut term)?;
    result
}

fn load_env() {
    let _ = dotenvy::dotenv();
    if let Some(home) = std::env::var_os("HOME") {
        let p = std::path::Path::new(&home).join(".config/deepelectricalwork/.env");
        let _ = dotenvy::from_path(&p);
    }
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    Ok(Terminal::new(CrosstermBackend::new(stdout))?)
}

fn teardown_terminal(term: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(term.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    term.show_cursor()?;
    Ok(())
}

async fn run(
    term: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut App,
    mut ds: DeepSeek,
    egov: egov::EgovClient,
    needs_lang_select: bool,
) -> Result<()> {
    let mut events = EventStream::new();
    let (stream_tx, mut stream_rx) = mpsc::channel::<StreamEv>(64);
    let (diff_tx, mut diff_rx) = mpsc::channel::<cache::LawDiff>(8);
    let mut lang_idx: usize = match app.lang { Lang::Ja => 0, Lang::En => 1 };
    let mut after_banner_screen = if needs_lang_select { Screen::LangSelect } else { Screen::Main };

    loop {
        term.draw(|f| ui::draw(f, app, lang_idx))?;

        tokio::select! {
            maybe_ev = events.next() => {
                match maybe_ev {
                    Some(Ok(Event::Key(k))) if k.kind == KeyEventKind::Press => {
                        if k.modifiers.contains(KeyModifiers::CONTROL) && matches!(k.code, KeyCode::Char('c')) {
                            app.should_quit = true;
                        } else {
                            match app.screen {
                                Screen::Banner => {
                                    app.screen = after_banner_screen;
                                }
                                Screen::LangSelect => {
                                    handle_lang_select(app, k.code, &mut lang_idx);
                                    if app.screen == Screen::Main {
                                        after_banner_screen = Screen::Main;
                                    }
                                }
                                Screen::Main => {
                                    handle_main_key(app, k.code, k.modifiers, &ds, &egov, &stream_tx, &diff_tx).await;
                                    if ds.model != app.model {
                                        ds = DeepSeek::new(
                                            std::env::var("DEEPSEEK_API_KEY").unwrap_or_default(),
                                            app.model.clone(),
                                        )?;
                                    }
                                }
                            }
                        }
                    }
                    Some(Err(e)) => app.set_error(&format!("input: {e}")),
                    None => break,
                    _ => {}
                }
            }
            Some(ev) = stream_rx.recv() => {
                match ev {
                    StreamEv::Token(t) => app.append_token(&t),
                    StreamEv::Thinking => app.mark_thinking(),
                    StreamEv::Done => app.finish_stream(),
                    StreamEv::Error(e) => app.set_error(&e),
                }
            }
            Some(d) = diff_rx.recv() => {
                app.status = format!(
                    "✱ 法令更新検出: {} (追加 {} / 削除 {} / 変更 {})  — D で詳細",
                    d.law_title, d.added.len(), d.removed.len(), d.modified.len()
                );
                app.last_diff = Some(d);
            }
        }

        if app.should_quit { break; }
    }
    Ok(())
}

fn handle_lang_select(app: &mut App, code: KeyCode, lang_idx: &mut usize) {
    match code {
        KeyCode::Up => *lang_idx = lang_idx.saturating_sub(1),
        KeyCode::Down => *lang_idx = (*lang_idx + 1).min(1),
        KeyCode::Enter => {
            let lang = if *lang_idx == 0 { Lang::Ja } else { Lang::En };
            app.lang = lang;
            config::save_lang(lang.code());
            app.screen = Screen::Main;
        }
        _ => {}
    }
}

async fn handle_main_key(
    app: &mut App,
    code: KeyCode,
    mods: KeyModifiers,
    ds: &DeepSeek,
    egov: &egov::EgovClient,
    tx: &mpsc::Sender<StreamEv>,
    diff_tx: &mpsc::Sender<cache::LawDiff>,
) {
    // Overlay first.
    if app.overlay != Overlay::None {
        match app.overlay {
            Overlay::Calc => { handle_calc_key(app, code); return; }
            Overlay::Search => { handle_search_key(app, code); return; }
            Overlay::Checklist => { handle_checklist_key(app, code, ds, tx); return; }
            Overlay::Fields => { handle_fields_key(app, code); return; }
            _ => {}
        }
        match code {
            KeyCode::Esc => app.close_overlay(),
            KeyCode::Up => app.move_overlay(-1),
            KeyCode::Down => app.move_overlay(1),
            KeyCode::PageUp => app.move_overlay(-10),
            KeyCode::PageDown => app.move_overlay(10),
            KeyCode::Enter => match app.confirm_overlay() {
                Some(OverlayChoice::Model(m)) => {
                    app.model = m.clone();
                    app.status = format!("モデル切替: {m}");
                }
                Some(OverlayChoice::Conversation(c)) => app.load_conversation(c),
                Some(OverlayChoice::SearchHit(h)) => app.load_search_hit(h),
                Some(OverlayChoice::Field(idx)) => app.select_field(idx),
                Some(OverlayChoice::OutlineAnchor(a)) => {
                    drill_down_anchor(app, a, ds, tx).await;
                }
                None => {}
            },
            _ => {}
        }
        return;
    }

    // Filter input mode.
    if app.filter_active {
        match code {
            KeyCode::Esc => app.exit_filter(true),
            KeyCode::Enter => app.exit_filter(false), // keep filter, defocus input
            KeyCode::Backspace => app.filter_backspace(),
            KeyCode::Char(c) => app.filter_input(c),
            _ => {}
        }
        return;
    }

    if app.focus == Pane::Question {
        // Ctrl+V → paste from clipboard.
        if mods.contains(KeyModifiers::CONTROL) && matches!(code, KeyCode::Char('v')) {
            match paste_clipboard() {
                Ok(s) => { app.question.push_str(&s); }
                Err(e) => app.set_error(&format!("クリップボード読み込み失敗: {e}")),
            }
            return;
        }
        match code {
            KeyCode::Esc => app.focus = Pane::Content,
            KeyCode::Tab => app.cycle_focus(),
            KeyCode::Backspace => { app.question.pop(); }
            KeyCode::Char(c) if !mods.contains(KeyModifiers::CONTROL) => {
                app.question.push(c);
            }
            KeyCode::Enter => {
                if !app.question.trim().is_empty() && !app.streaming && !app.history.is_empty() {
                    submit_followup(app, ds, tx.clone()).await;
                }
            }
            _ => {}
        }
        return;
    }

    match code {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Char('m') => app.open_model_select(),
        KeyCode::Char('l') => {
            app.lang = match app.lang { Lang::Ja => Lang::En, Lang::En => Lang::Ja };
            config::save_lang(app.lang.code());
            app.status = format!("言語: {}", app.lang.label());
        }
        KeyCode::Char('H') => app.open_history(),
        KeyCode::Char('?') => app.open_help(),
        KeyCode::Char('r') => app.open_reference(),
        KeyCode::Char('x') => app.open_calc(),
        KeyCode::Char('D') => app.open_diff(),
        KeyCode::Char('S') => { app.open_search(); app.run_search(); }
        KeyCode::Char('K') => app.open_checklist(),
        KeyCode::Char('F') => app.open_fields(),
        KeyCode::Char('C') => app.clear_field(),
        KeyCode::Char('o') => app.open_outline(),
        KeyCode::Char('/') => app.enter_filter(),
        KeyCode::Char('c') => app.clear_current_chat(),
        KeyCode::Char('Y') => {
            match export_markdown(app) {
                Ok(p) => app.status = format!("エクスポート: {}", p.display()),
                Err(e) => app.set_error(&format!("エクスポート失敗: {e}")),
            }
        }
        KeyCode::Tab => app.cycle_focus(),
        KeyCode::Up => app.move_selection(-1),
        KeyCode::Down => app.move_selection(1),
        KeyCode::PageUp => app.move_selection(-25),
        KeyCode::PageDown => app.move_selection(25),
        KeyCode::Home => app.scroll_to(ScrollPos::Top),
        KeyCode::End => app.scroll_to(ScrollPos::Bottom),
        KeyCode::Char('f') => app.focus = Pane::Question,
        KeyCode::Enter => {
            match app.focus {
                Pane::LawList => start_law_explanation(
                    app, ds.clone(), egov.clone(), tx.clone(), diff_tx.clone()
                ),
                Pane::TopicList => start_topic_explanation(app, ds, tx.clone()),
                _ => {}
            }
        }
        _ => {}
    }
}

fn paste_clipboard() -> Result<String> {
    let mut cb = arboard::Clipboard::new()?;
    Ok(cb.get_text()?)
}

async fn drill_down_anchor(
    app: &mut App,
    anchor: outline::Anchor,
    ds: &DeepSeek,
    tx: &mpsc::Sender<StreamEv>,
) {
    use outline::AnchorKind;
    match anchor.kind {
        AnchorKind::Heading2 | AnchorKind::Heading3 => {
            // Auto follow-up: ask DeepSeek to elaborate on this section.
            if app.streaming { return; }
            let q = format!(
                "前回の解説の「{}」セクションについて、現場で使う具体例（数値・手順・典型ケース）を交えて\
                 もっと詳しく説明してください。引き続き条文番号と単位は明示してください。",
                anchor.text
            );
            // Push as a follow-up via the existing chat history.
            let mut msgs = vec![Msg::system(prompt::system_prompt(app.lang))];
            msgs.extend(app.history.iter().cloned());
            msgs.push(Msg::user(q.clone()));
            app.history.push(Msg::user(q));
            app.answer.push_str("\n\n---\n");
            app.streaming = true;
            app.thinking = true;
            app.status = format!("「{}」を深掘り中…", anchor.text);
            ds.spawn_stream(msgs, tx.clone());
        }
        AnchorKind::ArticleRef => {
            // Try to find this article in the local cache.
            let q = anchor.text.clone();
            let hits = search::search(&q, 5);
            if let Some(top) = hits.into_iter().next() {
                app.load_search_hit(top);
            } else {
                // No cache hit — ask DeepSeek to explain the reference instead.
                if app.streaming { return; }
                let user_q = format!(
                    "「{}」の趣旨と現場での留意点を、条文番号を引きつつ具体的に説明してください。\
                     キャッシュに該当条文がないため、一般的な解釈で構いません。",
                    anchor.text
                );
                let mut msgs = vec![Msg::system(prompt::system_prompt(app.lang))];
                msgs.extend(app.history.iter().cloned());
                msgs.push(Msg::user(user_q.clone()));
                app.history.push(Msg::user(user_q));
                app.answer.push_str("\n\n---\n");
                app.streaming = true;
                app.thinking = true;
                app.status = format!("{} を解説中…", anchor.text);
                ds.spawn_stream(msgs, tx.clone());
            }
        }
    }
}

fn handle_fields_key(app: &mut App, code: KeyCode) {
    if app.fields.focus_input {
        match code {
            KeyCode::Esc => app.close_overlay(),
            KeyCode::Backspace => {
                app.fields.query.pop();
                app.run_field_search();
            }
            KeyCode::Char(c) => {
                app.fields.query.push(c);
                app.run_field_search();
            }
            KeyCode::Down | KeyCode::Tab => {
                if !app.fields.hits.is_empty() { app.fields.focus_input = false; }
            }
            KeyCode::Enter => {
                if let Some(OverlayChoice::Field(idx)) = app.confirm_overlay() {
                    app.select_field(idx);
                }
            }
            _ => {}
        }
    } else {
        match code {
            KeyCode::Esc => app.close_overlay(),
            KeyCode::Tab => app.fields.focus_input = true,
            KeyCode::Up => {
                if app.overlay_idx == 0 { app.fields.focus_input = true; }
                else { app.move_overlay(-1); }
            }
            KeyCode::Down => app.move_overlay(1),
            KeyCode::PageUp => app.move_overlay(-10),
            KeyCode::PageDown => app.move_overlay(10),
            KeyCode::Enter => {
                if let Some(OverlayChoice::Field(idx)) = app.confirm_overlay() {
                    app.select_field(idx);
                }
            }
            _ => {}
        }
    }
}

fn handle_search_key(app: &mut App, code: KeyCode) {
    if app.search.focus_input {
        match code {
            KeyCode::Esc => app.close_overlay(),
            KeyCode::Backspace => { app.search.query.pop(); }
            KeyCode::Char(c) => app.search.query.push(c),
            KeyCode::Enter => {
                app.run_search();
                if !app.search.results.is_empty() {
                    app.search.focus_input = false;
                }
            }
            KeyCode::Down | KeyCode::Tab => {
                if !app.search.results.is_empty() { app.search.focus_input = false; }
            }
            _ => {}
        }
    } else {
        match code {
            KeyCode::Esc => app.close_overlay(),
            KeyCode::Tab => app.search.focus_input = true,
            KeyCode::Up => {
                if app.overlay_idx == 0 { app.search.focus_input = true; }
                else { app.move_overlay(-1); }
            }
            KeyCode::Down => app.move_overlay(1),
            KeyCode::PageUp => app.move_overlay(-10),
            KeyCode::PageDown => app.move_overlay(10),
            KeyCode::Enter => {
                if let Some(OverlayChoice::SearchHit(h)) = app.confirm_overlay() {
                    app.load_search_hit(h);
                }
            }
            _ => {}
        }
    }
}

fn handle_checklist_key(
    app: &mut App,
    code: KeyCode,
    ds: &DeepSeek,
    tx: &mpsc::Sender<StreamEv>,
) {
    if app.checklist.editing_note {
        match code {
            KeyCode::Esc => app.checklist.editing_note = false,
            KeyCode::Backspace => { app.checklist.state.note.pop(); }
            KeyCode::Char(c) => app.checklist.state.note.push(c),
            KeyCode::Enter => app.checklist.state.note.push('\n'),
            _ => {}
        }
        return;
    }
    match code {
        KeyCode::Esc => {
            // Save before closing.
            let _ = checklist::save(app.checklist.template, &app.checklist.state);
            app.close_overlay();
        }
        KeyCode::Up => app.checklist.move_item(-1),
        KeyCode::Down => app.checklist.move_item(1),
        KeyCode::Char(' ') => app.checklist.toggle(),
        KeyCode::Tab => {
            let next = app.checklist.template.next();
            app.checklist.switch_template(next);
        }
        KeyCode::Char('n') => app.checklist.editing_note = true,
        KeyCode::Char('R') => {
            let prompt_text = checklist::review_prompt(app.checklist.template, &app.checklist.state);
            let title = format!("検査レビュー: {}", app.checklist.template.label());
            app.close_overlay();
            app.persist_current();
            app.current_title = title;
            app.source_kind = None;
            app.answer.clear();
            app.history.clear();
            app.streaming = true;
            app.thinking = true;
            app.status = "DeepSeek が検査チェックリストをレビュー中…".into();
            let sys = prompt::system_prompt(app.lang);
            let msgs = vec![Msg::system(sys), Msg::user(prompt_text)];
            ds.spawn_stream(msgs, tx.clone());
        }
        _ => {}
    }
}

fn handle_calc_key(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Esc => app.close_overlay(),
        KeyCode::Tab | KeyCode::Down => app.calc.next_field(),
        KeyCode::BackTab | KeyCode::Up => app.calc.prev_field(),
        KeyCode::Enter | KeyCode::Char(' ') => app.calc.cycle_choice(),
        KeyCode::Backspace => {
            if let Some(buf) = app.calc.input_field_mut() { buf.pop(); }
        }
        KeyCode::Char(c) if c.is_ascii_digit() || c == '.' => {
            if let Some(buf) = app.calc.input_field_mut() { buf.push(c); }
        }
        _ => {}
    }
}

fn export_markdown(app: &App) -> Result<std::path::PathBuf> {
    if app.answer.is_empty() {
        return Err(anyhow::anyhow!("解説がありません"));
    }
    let home = std::env::var_os("HOME").context("HOME not set")?;
    let dir = std::path::Path::new(&home).join("Documents/deepelectricalwork");
    std::fs::create_dir_all(&dir)?;
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    let safe_title = app.current_title
        .chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_') { c } else { '_' })
        .collect::<String>();
    let filename = if safe_title.is_empty() {
        format!("{ts}.md")
    } else {
        format!("{ts}-{safe_title}.md")
    };
    let path = dir.join(filename);

    let mut out = String::new();
    if !app.current_title.is_empty() {
        out.push_str(&format!("# {}\n\n", app.current_title));
    }
    for m in &app.history {
        match m.role.as_str() {
            "user" => {
                out.push_str("## 質問\n\n");
                out.push_str(&m.content);
                out.push_str("\n\n");
            }
            "assistant" => {
                out.push_str("## 回答\n\n");
                out.push_str(&m.content);
                out.push_str("\n\n");
            }
            _ => {}
        }
    }
    if app.history.is_empty() {
        out.push_str(&app.answer);
    }
    std::fs::write(&path, out)?;
    Ok(path)
}

fn start_law_explanation(
    app: &mut App,
    ds: DeepSeek,
    egov: egov::EgovClient,
    tx: mpsc::Sender<StreamEv>,
    diff_tx: mpsc::Sender<cache::LawDiff>,
) {
    if app.streaming { return; }
    let law = app.cur_law().clone();
    let lang = app.lang;
    app.reset_for_new_topic(law.short.to_string(), SourceKind::Law);
    app.status = format!("e-Gov 取得中: {}", law.short);
    app.last_diff = None;

    let sys = prompt::system_prompt(lang);
    tokio::spawn(async move {
        let text = match egov.fetch_law(law.id).await {
            Ok(t) => t,
            Err(e) => {
                let _ = tx.send(StreamEv::Error(format!("法令取得失敗: {e}"))).await;
                return;
            }
        };
        // Cache + diff against previous snapshot.
        let (_snap, diff_opt) = cache::check_and_save(&text);
        if let Some(d) = diff_opt {
            let _ = diff_tx.send(d).await;
        }
        let excerpt = text.excerpt(8000);
        let user_msg = prompt::law_brief_prompt(&law, &excerpt);
        let msgs = vec![Msg::system(sys), Msg::user(user_msg)];
        ds.spawn_stream(msgs, tx);
    });
}

fn start_topic_explanation(app: &mut App, ds: &DeepSeek, tx: mpsc::Sender<StreamEv>) {
    if app.streaming { return; }
    let topic = app.cur_topic().clone();
    app.reset_for_new_topic(topic.title.to_string(), SourceKind::Topic);
    app.status = format!("解説生成中: {}", topic.title);

    let sys = prompt::system_prompt(app.lang);
    let user_msg = prompt::topic_prompt(&topic);
    let msgs = vec![Msg::system(sys), Msg::user(user_msg)];
    ds.spawn_stream(msgs, tx);
}

async fn submit_followup(app: &mut App, ds: &DeepSeek, tx: mpsc::Sender<StreamEv>) {
    let q = std::mem::take(&mut app.question);
    let mut msgs = vec![Msg::system(prompt::system_prompt(app.lang))];
    msgs.extend(app.history.iter().cloned());
    msgs.push(Msg::user(q.clone()));

    app.history.push(Msg::user(q));
    app.answer.push_str("\n\n---\n");
    app.streaming = true;
    app.status = "追質問の回答を生成中…".into();
    ds.spawn_stream(msgs, tx);
}

// Silence unused-warnings on MODELS — referenced via app.rs but keep symbol exported.
#[allow(dead_code)]
fn _models_ref() -> &'static [&'static str] { MODELS }
