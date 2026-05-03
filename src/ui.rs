//! TUI rendering — banner, language select, main 3-column layout, overlays.

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::app::{App, CalcField, CalcState, Overlay, Pane, Screen, MODELS};
use crate::cache;
use crate::calc;
use crate::i18n::Lang;
use crate::laws::{LAWS, TOPICS};
use crate::markdown;

const ACCENT: Color = Color::Rgb(0x2B, 0x67, 0xD8);
const ACCENT_LIGHT: Color = Color::Rgb(0x6B, 0xA7, 0xFF);

pub fn draw(f: &mut Frame, app: &App, lang_idx: usize) {
    match app.screen {
        Screen::Banner => draw_banner(f, app),
        Screen::LangSelect => draw_lang_select(f, app, lang_idx),
        Screen::Main => {
            draw_main(f, app);
            match app.overlay {
                Overlay::ModelSelect => draw_model_overlay(f, app),
                Overlay::History => draw_history_overlay(f, app),
                Overlay::Help => draw_help_overlay(f, app),
                Overlay::Reference => draw_reference_overlay(f, app),
                Overlay::Calc => draw_calc_overlay(f, app),
                Overlay::Diff => draw_diff_overlay(f, app),
                Overlay::Search => draw_search_overlay(f, app),
                Overlay::Checklist => draw_checklist_overlay(f, app),
                Overlay::Fields => draw_fields_overlay(f, app),
                Overlay::Outline => draw_outline_overlay(f, app),
                Overlay::None => {}
            }
        }
    }
}

// ── Banner ────────────────────────────────────────────────────────────────
fn draw_banner(f: &mut Frame, app: &App) {
    let area = f.area();
    let lines: Vec<Line> = vec![
        Line::from(""),
        Line::from(""),
        Line::from(Span::styled(
            "  ⚡  d e e p e l e c t r i c a l w o r k  ⚡",
            Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  ╭─────────────────────────────────────────╮",
            Style::default().fg(ACCENT),
        )),
        Line::from(Span::styled(
            "  │   Japan electrical-work TUI assistant    │",
            Style::default().fg(ACCENT),
        )),
        Line::from(Span::styled(
            "  │     e-Gov 法令API   ×   DeepSeek         │",
            Style::default().fg(ACCENT),
        )),
        Line::from(Span::styled(
            "  ╰─────────────────────────────────────────╯",
            Style::default().fg(ACCENT),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!("  {}", app.t().banner_tag()),
            Style::default().fg(Color::Gray),
        )),
        Line::from(""),
        Line::from(""),
        Line::from(Span::styled(
            format!("    {}", app.t().press_to_continue()),
            Style::default().fg(Color::DarkGray).add_modifier(Modifier::SLOW_BLINK),
        )),
    ];
    let p = Paragraph::new(lines).alignment(Alignment::Left);
    let centered = center_rect(area, 60, 18);
    f.render_widget(Clear, centered);
    f.render_widget(p, centered);
}

// ── Language select ───────────────────────────────────────────────────────
fn draw_lang_select(f: &mut Frame, app: &App, lang_idx: usize) {
    let area = f.area();
    let centered = center_rect(area, 44, 8);
    f.render_widget(Clear, centered);

    let items: Vec<ListItem> = [Lang::Ja, Lang::En]
        .iter()
        .map(|l| ListItem::new(Line::from(l.label())))
        .collect();
    let mut state = ListState::default();
    state.select(Some(lang_idx));

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT_LIGHT))
        .title(format!(" {} ", app.t().lang_select_title()));
    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().bg(ACCENT).fg(Color::White))
        .highlight_symbol("▶ ");
    f.render_stateful_widget(list, centered, &mut state);
}

// ── Main ──────────────────────────────────────────────────────────────────
fn draw_main(f: &mut Frame, app: &App) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(f.area());

    let total = outer[0].width;
    let (lw, tw) = if total < 100 {
        (16u16, 24u16)
    } else if total < 140 {
        (18u16, 32u16)
    } else {
        (20u16, 38u16)
    };

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(lw),
            Constraint::Length(tw),
            Constraint::Min(40),
        ])
        .split(outer[0]);

    draw_law_list(f, cols[0], app);
    draw_topic_list(f, cols[1], app);
    draw_right_column(f, cols[2], app);
    draw_status(f, outer[1], app);
}

fn pane_block(title: &str, focused: bool) -> Block<'_> {
    let style = if focused {
        Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    Block::default()
        .borders(Borders::ALL)
        .border_style(style)
        .title(format!(" {title} "))
}

fn list_area_with_filter(area: Rect, app: &App, this_pane: Pane) -> (Option<Rect>, Rect) {
    let show_filter = app.focus == this_pane && (app.filter_active || !app.filter_query.is_empty());
    if show_filter {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(1)])
            .split(area);
        (Some(rows[0]), rows[1])
    } else {
        (None, area)
    }
}

fn draw_filter_input(f: &mut Frame, area: Rect, app: &App) {
    let title = if app.filter_active { " /検索（Enter確定 Esc解除）" } else { " /検索（適用中）" };
    let style = if app.filter_active {
        Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    let block = Block::default().borders(Borders::ALL).border_style(style).title(title);
    let p = Paragraph::new(Span::raw(app.filter_query.as_str())).block(block);
    f.render_widget(p, area);
    if app.filter_active {
        let cursor_x = area.x + 1 + app.filter_query.width() as u16;
        f.set_cursor_position((cursor_x.min(area.x + area.width - 2), area.y + 1));
    }
}

fn draw_law_list(f: &mut Frame, area: Rect, app: &App) {
    let (filter_area, list_area) = list_area_with_filter(area, app, Pane::LawList);
    if let Some(fa) = filter_area { draw_filter_input(f, fa, app); }

    let inner_w = list_area.width.saturating_sub(2 + 2) as usize;
    let visible = app.filtered_law_indices();
    let items: Vec<ListItem> = visible
        .iter()
        .map(|&i| {
            let txt = truncate_to_width(LAWS[i].short, inner_w);
            ListItem::new(Line::from(Span::raw(txt)))
        })
        .collect();
    let mut state = ListState::default();
    state.select(visible.iter().position(|&i| i == app.law_idx));

    let title = if app.filter_query.is_empty() {
        app.t().pane_laws().to_string()
    } else {
        format!("{} ({}/{})", app.t().pane_laws(), visible.len(), LAWS.len())
    };
    let list = List::new(items)
        .block(pane_block(&title, app.focus == Pane::LawList))
        .highlight_style(Style::default().bg(ACCENT).fg(Color::White))
        .highlight_symbol("▶ ");
    f.render_stateful_widget(list, list_area, &mut state);
}

fn draw_topic_list(f: &mut Frame, area: Rect, app: &App) {
    let (filter_area, list_area) = list_area_with_filter(area, app, Pane::TopicList);
    if let Some(fa) = filter_area { draw_filter_input(f, fa, app); }

    let inner_w = list_area.width.saturating_sub(2 + 2) as usize;
    let visible = app.filtered_topic_indices();
    let items: Vec<ListItem> = visible
        .iter()
        .map(|&i| {
            let t = &TOPICS[i];
            let prefix = format!("[{}] ", t.category);
            let prefix_w = prefix.width();
            let avail = inner_w.saturating_sub(prefix_w);
            if t.title.width() <= avail {
                ListItem::new(Line::from(vec![
                    Span::styled(prefix, Style::default().fg(Color::DarkGray)),
                    Span::raw(t.title),
                ]))
            } else {
                let (head, tail) = split_by_width(t.title, avail);
                let tail_indent = " ".repeat(prefix_w);
                let tail_text = truncate_to_width(&tail, inner_w.saturating_sub(prefix_w));
                ListItem::new(vec![
                    Line::from(vec![
                        Span::styled(prefix, Style::default().fg(Color::DarkGray)),
                        Span::raw(head),
                    ]),
                    Line::from(vec![
                        Span::raw(tail_indent),
                        Span::raw(tail_text),
                    ]),
                ])
            }
        })
        .collect();
    let mut state = ListState::default();
    state.select(visible.iter().position(|&i| i == app.topic_idx));

    let title = if app.filter_query.is_empty() {
        app.t().pane_topics().to_string()
    } else {
        format!("{} ({}/{})", app.t().pane_topics(), visible.len(), TOPICS.len())
    };
    let list = List::new(items)
        .block(pane_block(&title, app.focus == Pane::TopicList))
        .highlight_style(Style::default().bg(ACCENT).fg(Color::White))
        .highlight_symbol("▶ ");
    f.render_stateful_widget(list, list_area, &mut state);
}

fn draw_right_column(f: &mut Frame, area: Rect, app: &App) {
    let q_height = if app.focus == Pane::Question { 6u16 } else { 3u16 };
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(q_height)])
        .split(area);
    draw_content(f, rows[0], app);
    draw_question(f, rows[1], app);
}

fn draw_content(f: &mut Frame, area: Rect, app: &App) {
    let title = if app.current_title.is_empty() {
        app.t().pane_explain().to_string()
    } else if app.streaming {
        format!("{}: {}（{}）", app.t().pane_explain(), app.current_title, app.t().streaming())
    } else {
        format!("{}: {}", app.t().pane_explain(), app.current_title)
    };

    let lines: Vec<Line> = if app.answer.is_empty() {
        if app.thinking {
            vec![
                Line::from(""),
                Line::from(""),
                Line::from(Span::styled(
                    format!("    {} モデルが思考中です…", spinner_char(app.think_tick)),
                    Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(Span::styled(
                    "    （reasoning モデルは最初の応答までやや時間がかかります）",
                    Style::default().fg(Color::DarkGray),
                )),
            ]
        } else if app.streaming {
            vec![
                Line::from(""),
                Line::from(Span::styled(
                    format!("    {} 応答を待機中…", spinner_char(app.think_tick)),
                    Style::default().fg(Color::Yellow),
                )),
            ]
        } else {
            vec![
                Line::from(app.t().empty_hint()),
                Line::from(""),
                Line::from(app.t().keys_short()),
            ]
        }
    } else {
        markdown::render(&app.answer)
    };

    let p = Paragraph::new(lines)
        .block(pane_block(&title, app.focus == Pane::Content))
        .wrap(Wrap { trim: false })
        .scroll((app.answer_scroll, 0));
    f.render_widget(p, area);
}

fn draw_question(f: &mut Frame, area: Rect, app: &App) {
    let body: Line = if app.question.is_empty() && app.focus != Pane::Question {
        Span::styled(app.t().question_placeholder(), Style::default().fg(Color::DarkGray)).into()
    } else {
        Line::from(app.question.as_str())
    };

    let p = Paragraph::new(body)
        .block(pane_block(app.t().pane_question(), app.focus == Pane::Question))
        .wrap(Wrap { trim: false });
    f.render_widget(p, area);

    if app.focus == Pane::Question {
        let inner_x = area.x + 1;
        let inner_y = area.y + 1;
        let cursor_col = inner_x + app.question.width() as u16;
        f.set_cursor_position((cursor_col.min(area.x + area.width - 2), inner_y));
    }
}

fn draw_status(f: &mut Frame, area: Rect, app: &App) {
    let mut spans = vec![
        Span::styled(" deepelectricalwork ", Style::default().bg(ACCENT).fg(Color::White)),
        Span::raw(" "),
        Span::styled(format!("[{}]", app.model), Style::default().fg(Color::Gray)),
        Span::raw(" "),
        Span::styled(format!("[{}]", app.lang.code()), Style::default().fg(Color::Gray)),
    ];
    if let Some(fi) = app.current_field {
        if let Some(field) = crate::fields::FIELDS.get(fi) {
            spans.push(Span::raw(" "));
            spans.push(Span::styled(
                format!("[分野:{}]", field.name),
                Style::default().fg(Color::White).bg(Color::Rgb(0x2B, 0x67, 0xD8)).add_modifier(Modifier::BOLD),
            ));
        }
    }
    if app.last_diff.is_some() {
        spans.push(Span::raw(" "));
        spans.push(Span::styled(
            "[✱ diff]",
            Style::default().fg(Color::Black).bg(Color::Yellow).add_modifier(Modifier::BOLD),
        ));
    }
    spans.push(Span::raw(" "));
    spans.push(Span::raw(app.status.as_str()));

    if app.thinking {
        spans.push(Span::raw("  "));
        spans.push(Span::styled(
            format!("{} thinking…", spinner_char(app.think_tick)),
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD | Modifier::SLOW_BLINK),
        ));
    } else if app.streaming {
        spans.push(Span::raw("  "));
        spans.push(Span::styled(
            format!("{} streaming", spinner_char(app.think_tick)),
            Style::default().fg(Color::Yellow),
        ));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

const SPINNER: &[char] = &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

fn spinner_char(tick: u8) -> char {
    SPINNER[(tick as usize) % SPINNER.len()]
}

// ── Overlays ──────────────────────────────────────────────────────────────
fn draw_model_overlay(f: &mut Frame, app: &App) {
    let area = center_rect(f.area(), 50, (MODELS.len() as u16).saturating_add(4).max(6));
    f.render_widget(Clear, area);
    let items: Vec<ListItem> = MODELS.iter().map(|m| ListItem::new(*m)).collect();
    let mut state = ListState::default();
    state.select(Some(app.overlay_idx));
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT_LIGHT))
        .title(format!(" {} ", app.t().model_select_title()));
    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().bg(ACCENT).fg(Color::White))
        .highlight_symbol("▶ ");
    f.render_stateful_widget(list, area, &mut state);
}

fn draw_history_overlay(f: &mut Frame, app: &App) {
    let height = ((app.saved.len() as u16) + 4).clamp(8, 24);
    let area = center_rect(f.area(), 70, height);
    f.render_widget(Clear, area);

    if app.saved.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(ACCENT_LIGHT))
            .title(format!(" {} ", app.t().history_title()));
        let p = Paragraph::new(app.t().history_empty()).block(block);
        f.render_widget(p, area);
        return;
    }

    let items: Vec<ListItem> = app
        .saved
        .iter()
        .map(|c| {
            let stamp = crate::time::fmt_unix(c.created_at);
            let inner_w = (area.width as usize).saturating_sub(4 + stamp.width() + 2);
            let title = truncate_to_width(&c.title, inner_w);
            ListItem::new(Line::from(vec![
                Span::styled(stamp, Style::default().fg(Color::DarkGray)),
                Span::raw("  "),
                Span::raw(title),
            ]))
        })
        .collect();
    let mut state = ListState::default();
    state.select(Some(app.overlay_idx));
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT_LIGHT))
        .title(format!(" {} ", app.t().history_title()));
    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().bg(ACCENT).fg(Color::White))
        .highlight_symbol("▶ ");
    f.render_stateful_widget(list, area, &mut state);
}

fn draw_help_overlay(f: &mut Frame, app: &App) {
    let area = center_rect(f.area(), 78, 26);
    f.render_widget(Clear, area);

    let rows: Vec<(&str, &str)> = vec![
        ("Tab",          "パネル巡回 (法令 → トピック → 解説 → 質問)"),
        ("↑ ↓",          "リスト選択 / 解説スクロール (×3)"),
        ("PgUp / PgDn",  "高速スクロール (×25)"),
        ("Home / End",   "解説の先頭 / 末尾へ"),
        ("Enter",        "解説生成 / 質問送信"),
        ("/",            "現在の法令/トピック一覧をフィルタ"),
        ("f",            "質問パネルにフォーカス"),
        ("Esc",          "質問解除 / フィルタ解除 / オーバーレイを閉じる"),
        ("m",            "モデル選択"),
        ("l",            "言語トグル (日本語/English)"),
        ("H",            "会話履歴ブラウザ"),
        ("r",            "電気工事クイックリファレンス"),
        ("x",            "電気工事計算機（電圧降下・許容電流・接地）"),
        ("D",            "直前に取得した法令の改正差分"),
        ("S",            "法令横断検索（キャッシュ済み法令から条文単位で検索）"),
        ("K",            "検査チェックリスト（竣工/定期、Rで AI レビュー）"),
        ("F",            "分野ピッカー（やりたいことから分野を絞る）"),
        ("C",            "選択中の分野フィルタを解除"),
        ("o",            "解説アウトライン（見出し / 第N条 を選んで深掘り）"),
        ("Ctrl+V",       "質問パネルにクリップボード貼り付け"),
        ("?",            "このヘルプを表示"),
        ("Y",            "現在の解説を Markdown でエクスポート"),
        ("c",            "現在の解説と履歴をクリア"),
        ("q / Ctrl-C",   "終了"),
    ];

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));
    for (k, d) in rows {
        lines.push(Line::from(vec![
            Span::raw("  "),
            Span::styled(format!("{:<14}", k), Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD)),
            Span::raw(d.to_string()),
        ]));
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT_LIGHT))
        .title(" Help ");
    let p = Paragraph::new(lines)
        .block(block)
        .scroll((app.overlay_idx as u16, 0));
    f.render_widget(p, area);
}

fn draw_reference_overlay(f: &mut Frame, app: &App) {
    let body = crate::reference::render();
    let lines = markdown::render(&body);
    let area = center_rect(f.area(), 90, f.area().height.saturating_sub(4).max(20));
    f.render_widget(Clear, area);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT_LIGHT))
        .title(" 電気工事クイックリファレンス (↑↓ スクロール, Esc で閉じる) ");
    let p = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((app.overlay_idx as u16, 0));
    f.render_widget(p, area);
}

fn draw_calc_overlay(f: &mut Frame, app: &App) {
    // Use almost the entire screen.
    let total = f.area();
    let w = total.width.saturating_sub(4);
    let h = total.height.saturating_sub(2);
    let area = Rect {
        x: total.x + 2,
        y: total.y + 1,
        width: w,
        height: h,
    };
    f.render_widget(Clear, area);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD))
        .title(" ⚡ 電気工事計算機  ─  Tab/Shift-Tab フィールド移動 / Enter,Space 選択肢切替 / 数字 入力 / Esc 閉じる ");
    f.render_widget(block, area);

    let inner = Rect {
        x: area.x + 2,
        y: area.y + 1,
        width: area.width.saturating_sub(4),
        height: area.height.saturating_sub(2),
    };

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner);

    let s = &app.calc;
    let area_mm2 = CalcState::parse_f64(&s.area).unwrap_or(0.0);
    let length_m = CalcState::parse_f64(&s.length).unwrap_or(0.0);
    let current_a = CalcState::parse_f64(&s.current).unwrap_or(0.0);
    let supply_v = CalcState::parse_f64(&s.supply).unwrap_or(0.0);
    let cos_phi = CalcState::parse_f64(&s.power_factor).unwrap_or(1.0);
    let allowed_pct = CalcState::parse_f64(&s.allowed_drop).unwrap_or(0.0);
    let load_kw = CalcState::parse_f64(&s.load_kw).unwrap_or(0.0);
    let target_pf = CalcState::parse_f64(&s.target_pf).unwrap_or(0.95);
    let tr_kva = CalcState::parse_f64(&s.tr_kva).unwrap_or(0.0);
    let tr_pct_z = CalcState::parse_f64(&s.tr_pct_z).unwrap_or(0.0);

    let drop = calc::voltage_drop(s.phase, length_m, current_a, area_mm2).unwrap_or(0.0);
    let drop_pct = calc::drop_percent(drop, supply_v).unwrap_or(0.0);
    let min_area = calc::min_area_for_drop(s.phase, length_m, current_a, supply_v, allowed_pct).unwrap_or(0.0);
    let std_area = calc::next_standard_area(min_area);
    let load_i = calc::current_from_kw(s.phase, load_kw, supply_v, cos_phi).unwrap_or(0.0);
    let kvar = calc::pf_correction_kvar(load_kw, cos_phi, target_pf).unwrap_or(0.0);
    let breaker = calc::recommend_breaker(current_a);
    let amp = calc::ampacity_cv(area_mm2);
    let g_max = s.ground.max_ohm();
    let isc = calc::short_circuit_current_three_phase(tr_kva, tr_pct_z, supply_v).unwrap_or(0.0);

    // ── Left column ─────────────────────────────────────────────
    let mut left: Vec<Line> = Vec::new();

    push_section(&mut left, "▌ 電圧降下計算（内線規程 簡易式）");
    left.push(field_line("方式", s.phase.label(), s.field == CalcField::Phase));
    left.push(field_line("こう長 L [m]", &s.length, s.field == CalcField::Length));
    left.push(field_line("負荷電流 I [A]", &s.current, s.field == CalcField::Current));
    left.push(field_line("断面積 A [mm²]", &s.area, s.field == CalcField::Area));
    left.push(field_line("供給電圧 V [V]", &s.supply, s.field == CalcField::Supply));
    left.push(field_line("力率 cosφ", &s.power_factor, s.field == CalcField::PowerFactor));
    left.push(result_line(format!(
        "電圧降下 ΔV = {:.2} V  ({:.2} % / 上限{:.1}%)",
        drop, drop_pct, allowed_pct.max(0.0)
    )));
    let drop_judge = if allowed_pct > 0.0 && drop_pct > allowed_pct {
        ("⚠ 許容%を超過、電線サイズアップ必要", Color::Red)
    } else if allowed_pct > 0.0 && drop_pct > 0.0 {
        ("✓ 許容%以内", Color::Green)
    } else {
        ("（許容%未入力）", Color::DarkGray)
    };
    left.push(Line::from(vec![
        Span::raw("    "),
        Span::styled(drop_judge.0.to_string(), Style::default().fg(drop_judge.1).add_modifier(Modifier::BOLD)),
    ]));

    push_section(&mut left, "▌ 電線サイズ逆算（許容ΔV%から最小断面積）");
    left.push(field_line("許容電圧降下 [%]", &s.allowed_drop, s.field == CalcField::AllowedDrop));
    left.push(result_line(format!(
        "最小必要断面積 ≒ {:.2} mm²    →  推奨 {} mm² 以上",
        min_area,
        std_area.map(|a| format!("{:.1}", a)).unwrap_or_else(|| "表外".into()),
    )));

    push_section(&mut left, "▌ 負荷電流計算（kW → A）");
    left.push(field_line("負荷 P [kW]", &s.load_kw, s.field == CalcField::LoadKw));
    left.push(result_line(format!(
        "必要電流 I = {:.2} A  ({} {}V cosφ={:.2})",
        load_i, s.phase.label(), supply_v as i64, cos_phi
    )));

    push_section(&mut left, "▌ 力率改善コンデンサ容量");
    left.push(field_line("目標力率 cosφ'", &s.target_pf, s.field == CalcField::TargetPf));
    left.push(result_line(format!(
        "必要 Q ≒ {:.2} kvar   ({:.2} → {:.2} に改善)",
        kvar, cos_phi, target_pf,
    )));

    let p_left = Paragraph::new(left).wrap(Wrap { trim: false });
    f.render_widget(p_left, cols[0]);

    // ── Right column ────────────────────────────────────────────
    let mut right: Vec<Line> = Vec::new();

    push_section(&mut right, "▌ 推奨配線用遮断器（連続負荷 1.25倍ルール）");
    right.push(result_line(match breaker {
        Some(b) => format!("負荷電流 {:.1} A → {:.0} A 配線用遮断器", current_a, b),
        None => format!("負荷電流 {:.1} A は表外（→ 個別検討）", current_a),
    }));
    right.push(Line::from(Span::styled(
        "    （標準: 15/20/30/40/50/60/75/100/125/150…A）",
        Style::default().fg(Color::DarkGray),
    )));

    push_section(&mut right, "▌ 許容電流（600V CV 3心 周囲30℃ 空中暗渠）");
    right.push(result_line(match amp {
        Some(a) => format!("{:.1} mm² の許容電流 ≒ {:.0} A", area_mm2, a),
        None => format!("{:.2} mm² は表外（電技解釈別表参照）", area_mm2),
    }));
    right.push(Line::from(Span::styled(
        "    早見: 1.25/19・2.0/27・3.5/37・5.5/49・8/61・14/88・22/115・38/162 A",
        Style::default().fg(Color::DarkGray),
    )));

    push_section(&mut right, "▌ 短絡電流概算（三相 変圧器二次側）");
    right.push(field_line("変圧器容量 [kVA]", &s.tr_kva, s.field == CalcField::TrKva));
    right.push(field_line("%インピーダンス", &s.tr_pct_z, s.field == CalcField::TrPctZ));
    right.push(result_line(format!(
        "Is = (100/%Z)·In ≒ {:.0} A   (二次側 {:.0} V 想定)",
        isc, supply_v,
    )));
    right.push(Line::from(Span::styled(
        "    遮断容量 (kA) は In × (100/%Z) ÷ 1000",
        Style::default().fg(Color::DarkGray),
    )));

    push_section(&mut right, "▌ 接地工事（電技解釈 第17条）");
    right.push(field_line("接地種別", s.ground.label(), s.field == CalcField::GroundClass));
    right.push(result_line(match g_max {
        Some(o) => format!("最大接地抵抗 {:.0} Ω以下", o),
        None => "条件依存（高圧側1線地絡電流から計算）".into(),
    }));
    right.push(Line::from(vec![
        Span::raw("    "),
        Span::styled(s.ground.note(), Style::default().fg(Color::DarkGray)),
    ]));

    push_section(&mut right, "▌ 絶縁抵抗の最低値（電技省令 第58条）");
    right.push(Line::from(Span::raw("    対地電圧 150V以下 ………… 0.1 MΩ")));
    right.push(Line::from(Span::raw("    対地電圧 150V〜300V …… 0.2 MΩ")));
    right.push(Line::from(Span::raw("    対地電圧 300V超 ………… 0.4 MΩ")));

    push_section(&mut right, "▌ 単位 / 公式メモ");
    right.push(Line::from(Span::raw("    単2: ΔV = 35.6·L·I /(1000·A)")));
    right.push(Line::from(Span::raw("    単3: ΔV = 17.8·L·I /(1000·A)  (中性線基準)")));
    right.push(Line::from(Span::raw("    三3: ΔV = 30.8·L·I /(1000·A)")));
    right.push(Line::from(Span::raw("    Q = P·(tanφ_old − tanφ_new)  [kvar]")));

    let p_right = Paragraph::new(right).wrap(Wrap { trim: false });
    f.render_widget(p_right, cols[1]);
}

fn push_section(buf: &mut Vec<Line<'static>>, title: &str) {
    buf.push(Line::from(""));
    buf.push(Line::from(Span::styled(
        title.to_string(),
        Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD),
    )));
}

fn result_line(text: String) -> Line<'static> {
    Line::from(vec![
        Span::raw("    → "),
        Span::styled(text, Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
    ])
}

fn field_line(label: &str, value: &str, focused: bool) -> Line<'static> {
    let label_style = if focused {
        Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };
    let value_style = if focused {
        Style::default().bg(ACCENT).fg(Color::White)
    } else {
        Style::default().fg(Color::White)
    };
    let mark = if focused { "▶ " } else { "  " };
    Line::from(vec![
        Span::raw(mark.to_string()),
        Span::styled(format!("{:<18}: ", label), label_style),
        Span::styled(format!(" {} ", value), value_style),
    ])
}

fn draw_diff_overlay(f: &mut Frame, app: &App) {
    let area = center_rect(f.area(), 90, f.area().height.saturating_sub(4).max(20));
    f.render_widget(Clear, area);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow))
        .title(" 法令差分 (↑↓ スクロール, Esc で閉じる) ");

    let lines: Vec<Line> = match &app.last_diff {
        Some(d) => markdown::render(&cache::render_diff_md(d)),
        None => vec![Line::from("差分情報がありません。")],
    };
    let p = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((app.overlay_idx as u16, 0));
    f.render_widget(p, area);
}

fn draw_outline_overlay(f: &mut Frame, app: &App) {
    let height = ((app.outline.len() as u16) + 4).clamp(10, 28);
    let area = center_rect(f.area(), 88, height);
    f.render_widget(Clear, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD))
        .title(format!(
            " 解説アウトライン ({} 件) — Enter で深掘り / Esc で閉じる ",
            app.outline.len()
        ));
    f.render_widget(block, area);

    let inner = Rect {
        x: area.x + 1,
        y: area.y + 1,
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(2),
    };

    use crate::outline::AnchorKind;
    let inner_w = inner.width.saturating_sub(2) as usize;
    let items: Vec<ListItem> = app.outline.iter().map(|a| {
        let (badge, badge_color, indent): (&str, Color, &str) = match a.kind {
            AnchorKind::Heading2   => ("§ ",  ACCENT_LIGHT, ""),
            AnchorKind::Heading3   => ("- ",  Color::Gray,  "  "),
            AnchorKind::ArticleRef => ("→ ",  Color::Yellow, ""),
        };
        let avail = inner_w.saturating_sub(badge.width() + indent.len());
        let txt = truncate_to_width(&a.text, avail);
        ListItem::new(Line::from(vec![
            Span::raw(indent.to_string()),
            Span::styled(badge.to_string(), Style::default().fg(badge_color).add_modifier(Modifier::BOLD)),
            Span::raw(txt),
        ]))
    }).collect();

    let mut state = ListState::default();
    state.select(Some(app.overlay_idx));
    let list = List::new(items)
        .highlight_style(Style::default().bg(ACCENT).fg(Color::White))
        .highlight_symbol("▶ ");
    f.render_stateful_widget(list, inner, &mut state);
}

fn draw_fields_overlay(f: &mut Frame, app: &App) {
    let area = center_rect(f.area(), 96, f.area().height.saturating_sub(4).max(22));
    f.render_widget(Clear, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Length(2), Constraint::Min(5)])
        .split(area);

    // Search input
    let input_focused = app.fields.focus_input;
    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_style(if input_focused {
            Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        })
        .title(" 分野ピッカー — やりたいことを入力（例: コンセント / メガー / PSE / 太陽光） ");
    let p = Paragraph::new(Span::raw(app.fields.query.as_str())).block(input_block);
    f.render_widget(p, rows[0]);
    if input_focused {
        let cursor_x = rows[0].x + 1 + app.fields.query.width() as u16;
        f.set_cursor_position((cursor_x.min(rows[0].x + rows[0].width - 2), rows[0].y + 1));
    }

    // Help line
    let help_line = Line::from(vec![
        Span::styled("Tab/↓ で結果フォーカス  ", Style::default().fg(Color::DarkGray)),
        Span::styled("Enter で分野選択  ", Style::default().fg(Color::DarkGray)),
        Span::styled("Esc で閉じる  ", Style::default().fg(Color::DarkGray)),
        Span::styled("[Main 画面で C キー = 分野フィルタ解除]", Style::default().fg(Color::Yellow)),
    ]);
    f.render_widget(Paragraph::new(help_line), rows[1]);

    // Result list
    let results_focused = !app.fields.focus_input;
    let r_block = Block::default()
        .borders(Borders::ALL)
        .border_style(if results_focused {
            Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        })
        .title(format!(" 候補 ({}) ", app.fields.hits.len()));
    let inner_w = rows[2].width.saturating_sub(2 + 2) as usize;

    let items: Vec<ListItem> = app.fields.hits.iter().map(|h| {
        let field = &crate::fields::FIELDS[h.idx];
        let badge = if h.score > 0 && !app.fields.query.is_empty() {
            format!("[{:>3}] ", h.score)
        } else {
            "      ".to_string()
        };
        let head = format!("{}{}", badge, field.name);
        let head_w = head.width();
        let desc_w = inner_w.saturating_sub(head_w + 4);
        let desc = truncate_to_width(field.description, desc_w);
        ListItem::new(vec![
            Line::from(vec![
                Span::styled(badge, Style::default().fg(Color::DarkGray)),
                Span::styled(field.name, Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD)),
                Span::styled("    ", Style::default()),
                Span::styled(desc, Style::default().fg(Color::Gray)),
            ]),
            Line::from(vec![
                Span::raw("        "),
                Span::styled(
                    format!(
                        "別名: {}    キーワード: {}",
                        field.aliases.join("/"),
                        field.keywords.join("/")
                    ),
                    Style::default().fg(Color::DarkGray),
                ),
            ]),
        ])
    }).collect();

    let mut state = ListState::default();
    if !app.fields.hits.is_empty() && results_focused {
        state.select(Some(app.overlay_idx));
    }
    let list = List::new(items)
        .block(r_block)
        .highlight_style(Style::default().bg(ACCENT).fg(Color::White))
        .highlight_symbol("▶ ");
    f.render_stateful_widget(list, rows[2], &mut state);
}

fn draw_search_overlay(f: &mut Frame, app: &App) {
    let area = center_rect(f.area(), 100, f.area().height.saturating_sub(4).max(20));
    f.render_widget(Clear, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(3)])
        .split(area);

    // Query input.
    let input_focused = app.search.focus_input;
    let input_style = if input_focused {
        Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    let n_cache = crate::search::cache_count();
    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_style(input_style)
        .title(format!(
            " 法令横断検索 / Tab で結果へ / Esc で閉じる   キャッシュ {} 法令 ",
            n_cache
        ));
    let p = Paragraph::new(Span::raw(app.search.query.as_str())).block(input_block);
    f.render_widget(p, rows[0]);
    if input_focused {
        let cursor_x = rows[0].x + 1 + app.search.query.width() as u16;
        f.set_cursor_position((cursor_x.min(rows[0].x + rows[0].width - 2), rows[0].y + 1));
    }

    // Results list.
    let results_focused = !app.search.focus_input;
    let r_block = Block::default()
        .borders(Borders::ALL)
        .border_style(if results_focused {
            Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        })
        .title(format!(" 結果 ({}) ", app.search.results.len()));
    let inner_w = rows[1].width.saturating_sub(2 + 2) as usize;
    let items: Vec<ListItem> = app.search.results.iter().map(|h| {
        let head = format!("{} {}", h.law_title, h.article_number);
        let head_w = head.width();
        let snippet_w = inner_w.saturating_sub(head_w + 4);
        let snippet = truncate_to_width(&h.snippet, snippet_w);
        ListItem::new(Line::from(vec![
            Span::styled(head, Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD)),
            Span::styled("    ", Style::default()),
            Span::styled(snippet, Style::default().fg(Color::Gray)),
        ]))
    }).collect();
    let mut state = ListState::default();
    if !app.search.results.is_empty() && results_focused {
        state.select(Some(app.overlay_idx));
    }
    let list = List::new(items)
        .block(r_block)
        .highlight_style(Style::default().bg(ACCENT).fg(Color::White))
        .highlight_symbol("▶ ");
    f.render_stateful_widget(list, rows[1], &mut state);
}

fn draw_checklist_overlay(f: &mut Frame, app: &App) {
    let area = center_rect(f.area(), 92, f.area().height.saturating_sub(4).max(22));
    f.render_widget(Clear, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(5),
        ])
        .split(area);

    // Header.
    let total = app.checklist.template.items().len();
    let done: usize = app.checklist.state.checked.iter().filter(|b| **b).count();
    let header = format!(
        " {}   ({} / {} 完了)   Tab テンプレ切替 / Space チェック / n メモ / R レビュー / Esc 閉 ",
        app.checklist.template.label(), done, total,
    );
    let h_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD))
        .title(" 検査チェックリスト ");
    f.render_widget(Paragraph::new(header).block(h_block), rows[0]);

    // Items.
    let items_data = app.checklist.template.items();
    let inner_w = rows[1].width.saturating_sub(2 + 2) as usize;
    let items: Vec<ListItem> = items_data.iter().enumerate().map(|(i, (title, desc))| {
        let mark = if app.checklist.state.checked.get(i).copied().unwrap_or(false) { "[x]" } else { "[ ]" };
        let head = format!("{} {}", mark, title);
        let mark_color = if mark == "[x]" { Color::Green } else { Color::Gray };
        let max_desc = inner_w.saturating_sub(head.width() + 4);
        let desc_t = truncate_to_width(desc, max_desc);
        ListItem::new(Line::from(vec![
            Span::styled(format!("{} ", mark), Style::default().fg(mark_color).add_modifier(Modifier::BOLD)),
            Span::raw(title.to_string()),
            Span::styled(format!("    — {}", desc_t), Style::default().fg(Color::DarkGray)),
        ]))
    }).collect();
    let mut state = ListState::default();
    state.select(Some(app.checklist.item_idx));
    let i_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(ACCENT));
    let list = List::new(items)
        .block(i_block)
        .highlight_style(Style::default().bg(ACCENT).fg(Color::White))
        .highlight_symbol("▶ ");
    f.render_stateful_widget(list, rows[1], &mut state);

    // Note pane.
    let note_focused = app.checklist.editing_note;
    let n_block = Block::default()
        .borders(Borders::ALL)
        .border_style(if note_focused {
            Style::default().fg(ACCENT_LIGHT).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        })
        .title(if note_focused { " 現場メモ (編集中, Esc で確定) " } else { " 現場メモ (n で編集) " });
    let body = if app.checklist.state.note.is_empty() && !note_focused {
        Span::styled("（メモなし）", Style::default().fg(Color::DarkGray)).into()
    } else {
        Line::from(app.checklist.state.note.as_str())
    };
    let p = Paragraph::new(body).block(n_block).wrap(Wrap { trim: false });
    f.render_widget(p, rows[2]);
    if note_focused {
        // Cursor at end of note.
        let last_line = app.checklist.state.note.split('\n').last().unwrap_or("");
        let cursor_x = rows[2].x + 1 + last_line.width() as u16;
        let cursor_y = rows[2].y + 1 + app.checklist.state.note.matches('\n').count() as u16;
        f.set_cursor_position((
            cursor_x.min(rows[2].x + rows[2].width - 2),
            cursor_y.min(rows[2].y + rows[2].height - 2),
        ));
    }
}

// ── helpers ───────────────────────────────────────────────────────────────
fn center_rect(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    let x = area.x + (area.width.saturating_sub(w)) / 2;
    let y = area.y + (area.height.saturating_sub(h)) / 2;
    Rect { x, y, width: w, height: h }
}

fn split_by_width(s: &str, max_width: usize) -> (String, String) {
    if max_width == 0 { return (String::new(), s.to_string()); }
    let mut head = String::new();
    let mut w = 0;
    let mut idx = 0;
    for (i, c) in s.char_indices() {
        let cw = c.width().unwrap_or(0);
        if w + cw > max_width { break; }
        head.push(c);
        w += cw;
        idx = i + c.len_utf8();
    }
    (head, s[idx..].to_string())
}

fn truncate_to_width(s: &str, max_width: usize) -> String {
    if max_width == 0 { return String::new(); }
    let total = s.width();
    if total <= max_width { return s.to_string(); }
    let mut out = String::new();
    let mut w = 0;
    let budget = max_width.saturating_sub(1);
    for c in s.chars() {
        let cw = c.width().unwrap_or(0);
        if w + cw > budget { break; }
        out.push(c);
        w += cw;
    }
    out.push('…');
    out
}
