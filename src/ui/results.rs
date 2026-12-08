//! The post-test results screen, laid out like current monkeytype:
//! main stats stacked next to the chart, secondary stats row beneath,
//! incorrect words, then the result action buttons.

use crate::engine::TestResult;
use crate::theme::{alpha, Theme};
use crate::ui::chart::{chart, Series};
use crate::ui::widgets::{action_button, text_width, ui_font, Icon};
use egui::{Align2, Color32, FontId, Pos2, Rect, Ui, Vec2};

pub struct Actions {
    pub restart: bool,
    pub repeat: bool,
}

fn tw(ui: &Ui, text: &str, font: &FontId) -> f32 {
    text_width(ui, text, font)
}

fn time_text(seconds: f64) -> String {
    if seconds > 61.0 {
        let rounded = seconds.round() as i64;
        format!("{}:{:02}", rounded / 60, rounded % 60)
    } else {
        format!("{}s", seconds.round() as i64)
    }
}

pub fn draw(ui: &mut Ui, rect: Rect, result: &TestResult, theme: &Theme) -> Actions {
    let mut actions = Actions {
        restart: false,
        repeat: false,
    };

    let content_w = (rect.width() - 64.0).clamp(280.0, 1536.0);
    let left = rect.center().x - content_w / 2.0;
    let right = left + content_w;
    let mut y = rect.top() + 24.0;
    let painter = ui.painter().clone();

    // ---- main stats + chart -------------------------------------------
    let label_font = ui_font(28.0);
    let big_font = ui_font(62.0);
    let wpm_text = format!("{}", result.wpm.round() as i64);
    let acc_text = format!("{}%", result.acc.floor() as i64);
    let col_w = tw(ui, &wpm_text, &big_font)
        .max(tw(ui, &acc_text, &big_font))
        .max(96.0);

    let value_top = y + 24.0;
    painter.text(
        Pos2::new(left, y),
        Align2::LEFT_TOP,
        "wpm",
        label_font.clone(),
        theme.sub,
    );
    painter.text(
        Pos2::new(left, value_top),
        Align2::LEFT_TOP,
        &wpm_text,
        big_font.clone(),
        theme.main,
    );
    let acc_label_y = value_top + 78.0;
    painter.text(
        Pos2::new(left, acc_label_y),
        Align2::LEFT_TOP,
        "acc",
        label_font.clone(),
        theme.sub,
    );
    painter.text(
        Pos2::new(left, acc_label_y + 24.0),
        Align2::LEFT_TOP,
        &acc_text,
        big_font.clone(),
        theme.main,
    );

    let chart_x = left + col_w + 28.0;
    let chart_w = (right - chart_x).max(160.0);
    let chart_rect = Rect::from_min_size(
        Pos2::new(chart_x, y),
        Vec2::new(chart_w, 200.0),
    );
    if result.samples.len() >= 2 {
        let x_max = result
            .samples
            .iter()
            .map(|s| s.t)
            .fold(1.0f32, f32::max)
            .max(1.0);
        let peak = result
            .samples
            .iter()
            .map(|s| s.wpm.max(s.raw))
            .fold(10.0f32, f32::max);
        let y_max = ((peak / 10.0).ceil() * 10.0).max(10.0);
        let wpm_pts: Vec<(f32, f32)> =
            result.samples.iter().map(|s| (s.t, s.wpm)).collect();
        let raw_pts: Vec<(f32, f32)> =
            result.samples.iter().map(|s| (s.t, s.raw)).collect();
        chart(
            ui,
            chart_rect,
            &[
                Series {
                    points: &raw_pts,
                    color: alpha(theme.main, 0.6),
                    width: 2.0,
                    dashed: true,
                },
                Series {
                    points: &wpm_pts,
                    color: theme.main,
                    width: 3.0,
                    dashed: false,
                },
            ],
            x_max,
            y_max,
            theme,
            "wpm",
            "",
        );
    } else {
        painter.text(
            chart_rect.center(),
            Align2::CENTER_CENTER,
            "not enough time for a chart",
            ui_font(14.0),
            theme.sub,
        );
    }
    y += 216.0;

    // ---- secondary stats ------------------------------------------------
    let mut type_lines: Vec<String> = Vec::new();
    if result.mode == "quote" && !result.mode_value.is_empty() {
        type_lines.push(format!("quote {}", result.mode_value));
    } else if result.mode_value.is_empty() {
        type_lines.push(result.mode.clone());
    } else {
        type_lines.push(format!("{} {}", result.mode, result.mode_value));
    }
    if result.mode != "custom" {
        type_lines.push(result.language.replace('_', " "));
    }
    if result.punctuation {
        type_lines.push("punctuation".to_string());
    }
    if result.numbers {
        type_lines.push("numbers".to_string());
    }

    let sec_label_font = ui_font(16.0);
    let sec_value_font = ui_font(32.0);
    let blocks: [(&str, Vec<String>, bool); 5] = [
        ("test type", type_lines.clone(), false),
        ("raw", vec![format!("{}", result.raw.round() as i64)], true),
        (
            "characters",
            vec![format!(
                "{}/{}/{}/{}",
                result.correct, result.incorrect, result.extra, result.missed
            )],
            true,
        ),
        (
            "consistency",
            vec![format!("{}%", result.consistency.round() as i64)],
            true,
        ),
        ("time", vec![time_text(result.seconds)], true),
    ];
    let widths: Vec<f32> = blocks
        .iter()
        .map(|(label, lines, big)| {
            let mut w = tw(ui, label, &sec_label_font);
            let font = if *big { &sec_value_font } else { &sec_label_font };
            for line in lines {
                w = w.max(tw(ui, line, font));
            }
            w
        })
        .collect();
    let sum: f32 = widths.iter().sum();
    let gaps = if blocks.len() > 1 {
        ((content_w - sum) / (blocks.len() - 1) as f32).clamp(20.0, 140.0)
    } else {
        0.0
    };
    let mut x = left;
    for ((label, lines, big), w) in blocks.iter().zip(widths.iter()) {
        painter.text(
            Pos2::new(x, y),
            Align2::LEFT_TOP,
            *label,
            sec_label_font.clone(),
            theme.sub,
        );
        let font = if *big { &sec_value_font } else { &sec_label_font };
        let mut vy = y + 22.0;
        for line in lines {
            painter.text(
                Pos2::new(x, vy),
                Align2::LEFT_TOP,
                line,
                font.clone(),
                theme.main,
            );
            vy += if *big { 40.0 } else { 20.0 };
        }
        x += w + gaps;
    }
    let row_h = 22.0 + (type_lines.len() as f32 * 20.0).max(40.0);
    y += row_h + 22.0;

    // ---- incorrect words -------------------------------------------------
    if !result.incorrect_words.is_empty() {
        painter.text(
            Pos2::new(left, y),
            Align2::LEFT_TOP,
            format!(
                "incorrect words ({} total)",
                result.incorrect_words.len()
            ),
            ui_font(15.0),
            theme.sub,
        );
        y += 24.0;
        let font = ui_font(17.0);
        let mut wx = left;
        for word in &result.incorrect_words {
            let ww = tw(ui, word, &font);
            if wx > left && wx + ww > right {
                wx = left;
                y += 24.0;
            }
            painter.text(
                Pos2::new(wx, y),
                Align2::LEFT_TOP,
                word,
                font.clone(),
                theme.error,
            );
            wx += ww + 10.0;
        }
        y += 32.0;
    }

    // ---- action buttons ---------------------------------------------------
    let buttons: [(Icon, &str, &str); 2] = [
        (Icon::ChevronRight, "Next test", "result-next"),
        (Icon::Sync, "Repeat test", "result-repeat"),
    ];
    let btn_font = ui_font(16.0);
    let btn_h = 46.0;
    let btn_pad = 26.0;
    let btn_gap = 16.0;
    let btn_widths: Vec<f32> = buttons
        .iter()
        .map(|(_, label, _)| 18.0 + 10.0 + tw(ui, label, &btn_font) + btn_pad * 2.0)
        .collect();
    let total: f32 = btn_widths.iter().sum::<f32>() + btn_gap;
    let mut bx = rect.center().x - total / 2.0;
    for ((icon, label, id), w) in buttons.iter().zip(btn_widths.iter()) {
        let r = Rect::from_min_size(Pos2::new(bx, y), Vec2::new(*w, btn_h));
        if action_button(ui, r, id, *icon, label, theme, 16.0).clicked() {
            match *id {
                "result-next" => actions.restart = true,
                _ => actions.repeat = true,
            }
        }
        bx += w + btn_gap;
    }

    let _ = Color32::WHITE;
    actions
}
