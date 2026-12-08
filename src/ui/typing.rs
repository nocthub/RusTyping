//! The typing area: word stream, per-character colors, smooth caret, line scrolling.

use crate::config::{CaretStyle, Config};
use crate::engine::{Phase, Test};
use crate::theme::{alpha, Theme};
use crate::ui::widgets::mono_font;
use egui::{Color32, FontId, Pos2, Rect, Ui, Vec2};
use std::time::Instant;

pub const VISIBLE_LINES: usize = 3;

#[derive(Clone)]
pub struct Metrics {
    pub font: FontId,
    pub char_w: f32,
    pub row_h: f32,
    pub line_h: f32,
}

impl Metrics {
    pub fn block_height(&self) -> f32 {
        self.line_h * VISIBLE_LINES as f32
    }
}

pub fn metrics(ui: &Ui, cfg: &Config) -> Metrics {
    let font = mono_font(cfg.font_size);
    let (char_w, row_h) = ui.ctx().fonts(|f| {
        let row = f.row_height(&font);
        let w = f
            .layout_no_wrap("0".to_string(), font.clone(), Color32::WHITE)
            .size()
            .x;
        (w, row)
    });
    Metrics {
        font,
        char_w,
        row_h,
        line_h: cfg.font_size * 1.5,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum CharState {
    Untyped,
    Correct,
    Wrong,
    Missed,
}

pub struct CaretAnim {
    pub x: Option<f32>,
    pub line: Option<usize>,
    pub last_input: Instant,
    blink_start: Instant,
    /// Flag to indicate cursor should animate fast (after space to new word)
    pub just_switched_word: bool,
}

impl CaretAnim {
    pub fn new(now: Instant) -> Self {
        Self {
            x: None,
            line: None,
            last_input: now,
            blink_start: now,
            just_switched_word: false,
        }
    }

    pub fn mark_input(&mut self, now: Instant) {
        self.last_input = now;
        self.blink_start = now;
    }

    pub fn reset(&mut self, now: Instant) {
        self.x = None;
        self.line = None;
        self.last_input = now;
        self.blink_start = now;
        self.just_switched_word = false;
    }
}

/// Live stats line drawn above the word stream (monkeytype's "mini" timer).
pub fn draw_stats_row(
    ui: &mut Ui,
    rect: Rect,
    test: &Test,
    cfg: &Config,
    theme: &Theme,
    now: Instant,
) {
    if test.phase == Phase::Idle {
        return;
    }
    let font = mono_font(cfg.font_size);
    let live = test.live_stats(now);
    let blind = cfg.blind_mode;

    let mut parts: Vec<(String, Color32)> = Vec::new();
    parts.push((test.timer_text(now), theme.main));
    if cfg.show_live_speed {
        let speed = if blind { live.raw } else { live.wpm };
        parts.push((speed.round().to_string(), theme.sub));
    }
    if cfg.show_live_acc {
        let acc = if blind { 100.0 } else { live.acc.floor() };
        parts.push((format!("{}%", acc as i64), theme.sub));
    }
    if cfg.show_live_burst {
        parts.push((live.burst.round().to_string(), theme.sub));
    }

    let painter = ui.painter();
    let char_w = ui.ctx().fonts(|f| {
        f.layout_no_wrap("0".to_string(), font.clone(), Color32::WHITE)
            .size()
            .x
    });
    let mut x = rect.left();
    let y = rect.top() + rect.height() / 2.0;
    for (text, color) in parts {
        let w = ui.ctx().fonts(|f| {
            f.layout_no_wrap(text.clone(), font.clone(), Color32::WHITE)
                .size()
                .x
        });
        painter.text(
            Pos2::new(x, y),
            egui::Align2::LEFT_CENTER,
            text,
            font.clone(),
            color,
        );
        x += w + char_w * 0.84;
    }
}

pub fn draw(
    ui: &mut Ui,
    rect: Rect,
    test: &Test,
    cfg: &Config,
    theme: &Theme,
    caret: &mut CaretAnim,
    now: Instant,
) {
    if test.words.is_empty() {
        return;
    }
    let m = metrics(ui, cfg);
    let active = test.active.min(test.words.len() - 1);

    // ---- line breaking --------------------------------------------------
    let widths: Vec<f32> = test
        .words
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let n = if i <= active {
                w.text.chars().count().max(w.typed.chars().count())
            } else {
                w.text.chars().count()
            };
            n as f32 * m.char_w
        })
        .collect();

    let mut word_line: Vec<usize> = vec![0; widths.len()];
    let mut word_x: Vec<f32> = vec![0.0; widths.len()];
    let mut line: usize = 0;
    let mut x = 0.0f32;
    for (i, w) in widths.iter().enumerate() {
        if x > 0.0 && x + *w > rect.width() {
            line += 1;
            x = 0.0;
        }
        word_line[i] = line;
        word_x[i] = x;
        x += *w + m.char_w;
    }

    let active_line = word_line[active];
    let scroll = active_line.saturating_sub(VISIBLE_LINES - 1);

    // ---- caret ----------------------------------------------------------
    let typed_len = test.words[active].typed.chars().count();
    let target_x = rect.left() + word_x[active] + typed_len as f32 * m.char_w;
    let show_caret = test.phase != Phase::Finished && cfg.caret_style != CaretStyle::Off;

    let line_changed = Some(active_line) != caret.line;

    if line_changed {
        // changing lines - check if we just pressed space (starting new word)
        caret.line = Some(active_line);
        // If the new word has 0 typed chars, we just pressed space
        caret.just_switched_word = typed_len == 0;
    }

    if caret.x.is_none() {
        caret.x = Some(target_x);
    } else {
        let current = caret.x.unwrap_or(target_x);
        if caret.just_switched_word && cfg.smooth_caret {
            // Fast animation to new position (40% per frame - nearly instant)
            let next = current + (target_x - current) * 0.4;
            caret.x = Some(next);
            if (next - target_x).abs() < 0.5 || (current - target_x).abs() < 0.5 {
                caret.x = Some(target_x);
                caret.just_switched_word = false;
            }
        } else if cfg.smooth_caret {
            // Normal smooth interpolation on same line
            let next = current + (target_x - current) * 0.05;
            // Snap when close enough
            if (next - target_x).abs() < 0.5 || (current - target_x).abs() < 0.5 {
                caret.x = Some(target_x);
            } else {
                caret.x = Some(next);
            }
        } else {
            caret.x = Some(target_x);
        }
    }

    let caret_x = caret.x.unwrap_or(target_x);

    let caret_top = (active_line >= scroll).then(|| {
        rect.top() + (active_line - scroll) as f32 * m.line_h + (m.line_h - m.row_h) / 2.0 + 2.0
    });

    let mut caret_alpha = 1.0f32;
    if cfg.caret_blink && show_caret {
        let idle = now.duration_since(caret.last_input).as_secs_f32();
        if idle > 1.0 {
            let t = (now.duration_since(caret.blink_start).as_secs_f32() - 1.0) % 1.1;
            caret_alpha = if t < 0.55 { 1.0 } else { 0.0 };
        }
    }

    let caret_h = m.row_h - 4.0;
    let caret_rect = caret_top.map(|top| match cfg.caret_style {
        CaretStyle::Block => {
            Rect::from_min_size(Pos2::new(caret_x, top), Vec2::new(m.char_w, caret_h))
        }
        CaretStyle::Underline => Rect::from_min_size(
            Pos2::new(caret_x, top + caret_h - 2.5),
            Vec2::new(m.char_w, 2.5),
        ),
        _ => Rect::from_min_size(Pos2::new(caret_x - 1.0, top), Vec2::new(2.0, caret_h)),
    });

    let clip = rect.expand2(Vec2::new(0.0, 6.0));
    let painter = ui.painter().with_clip_rect(clip);
    let text_top = |l: usize| {
        rect.top() + (l - scroll) as f32 * m.line_h + (m.line_h - m.row_h) / 2.0
    };

    // a block caret sits behind the letters
    if show_caret && cfg.caret_style == CaretStyle::Block {
        if let Some(r) = caret_rect {
            painter.rect_filled(r, egui::CornerRadius::same(2), alpha(theme.caret, caret_alpha));
        }
    }

    // ---- words ----------------------------------------------------------
    for (i, word) in test.words.iter().enumerate() {
        let l = word_line[i];
        if l < scroll || l >= scroll + VISIBLE_LINES {
            continue;
        }
        let top = text_top(l);
        let base_x = rect.left() + word_x[i];
        let committed = i < active;
        let typed: Vec<char> = word.typed.chars().collect();
        let text: Vec<char> = word.text.chars().collect();

        let mut col = 0usize;
        for (idx, target) in text.iter().enumerate() {
            let state = if idx < typed.len() {
                if typed[idx] == *target {
                    CharState::Correct
                } else {
                    CharState::Wrong
                }
            } else if committed {
                CharState::Missed
            } else {
                CharState::Untyped
            };
            let color = match state {
                CharState::Untyped => theme.sub,
                CharState::Correct => theme.text,
                CharState::Wrong => theme.error,
                // monkeytype draws skipped letters at 50% opacity
                CharState::Missed => alpha(theme.sub, 0.5),
            };
            paint_char(&painter, &m, base_x + col as f32 * m.char_w, top, *target, color);
            col += 1;
        }
        for c in typed.iter().skip(text.len()) {
            paint_char(
                &painter,
                &m,
                base_x + col as f32 * m.char_w,
                top,
                *c,
                theme.error_extra,
            );
            col += 1;
        }

        // monkeytype underlines committed words that differ from the target
        if committed && word.typed != word.text {
            let underline = Rect::from_min_size(
                Pos2::new(base_x, top + m.row_h - 1.0),
                Vec2::new(col as f32 * m.char_w, 2.0),
            );
            painter.rect_filled(underline, egui::CornerRadius::same(1), theme.error);
        }
    }

    // ---- caret on top ---------------------------------------------------
    if show_caret && cfg.caret_style != CaretStyle::Block {
        if let Some(r) = caret_rect {
            painter.rect_filled(r, egui::CornerRadius::same(2), alpha(theme.caret, caret_alpha));
        }
    }
}

fn paint_char(painter: &egui::Painter, m: &Metrics, x: f32, top: f32, c: char, color: Color32) {
    if c == ' ' {
        return;
    }
    painter.text(
        Pos2::new(x, top),
        egui::Align2::LEFT_TOP,
        c.to_string(),
        m.font.clone(),
        color,
    );
}
