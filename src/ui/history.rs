//! History / statistics page.

use crate::engine::TestResult;
use crate::theme::{mix, Theme};
use crate::ui::chart::{chart, Series};
use crate::ui::widgets::ui_font;
use egui::{Align2, Color32, Pos2, Rect, Vec2};

fn fmt_date(ts: u64) -> String {
    // simple UTC formatting without extra dependencies (Howard Hinnant's algorithm)
    let (y, mo, d, h, mi) = {
        let secs = ts as i64;
        let days = secs.div_euclid(86400);
        let rem = secs.rem_euclid(86400);
        let z = days + 719468;
        let era = if z >= 0 { z } else { z - 146096 }.div_euclid(146097);
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let mut y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = mp + if mp < 10 { 3 } else { -9 };
        if m <= 2 {
            y += 1;
        }
        (y, m, d, rem / 3600, (rem % 3600) / 60)
    };
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}")
}

pub struct Stats {
    pub tests: usize,
    pub avg_wpm: f64,
    pub best_wpm: f64,
    pub avg_acc: f64,
}

pub fn stats_of(results: &[TestResult]) -> Stats {
    if results.is_empty() {
        return Stats {
            tests: 0,
            avg_wpm: 0.0,
            best_wpm: 0.0,
            avg_acc: 0.0,
        };
    }
    let n = results.len() as f64;
    Stats {
        tests: results.len(),
        avg_wpm: results.iter().map(|r| r.wpm).sum::<f64>() / n,
        best_wpm: results.iter().map(|r| r.wpm).fold(0.0, f64::max),
        avg_acc: results.iter().map(|r| r.acc).sum::<f64>() / n,
    }
}

pub fn draw(ui: &mut egui::Ui, rect: Rect, results: &[TestResult], theme: &Theme) {
    let painter = ui.painter().clone();
    let cx = rect.center().x;

    let s = stats_of(results);
    let segs: [(&str, String); 4] = [
        ("tests", s.tests.to_string()),
        ("average wpm", format!("{}", s.avg_wpm.round() as i64)),
        ("best wpm", format!("{}", s.best_wpm.round() as i64)),
        ("average acc", format!("{:.1}%", s.avg_acc)),
    ];
    let seg_w = 170.0;
    let total = seg_w * segs.len() as f32;
    let mut x = cx - total / 2.0 + seg_w / 2.0;
    let mut y = rect.top() + 30.0;
    for (label, value) in segs.iter() {
        painter.text(
            Pos2::new(x, y),
            Align2::CENTER_CENTER,
            value.clone(),
            ui_font(34.0),
            theme.text,
        );
        painter.text(
            Pos2::new(x, y + 30.0),
            Align2::CENTER_CENTER,
            *label,
            ui_font(14.0),
            theme.sub,
        );
        x += seg_w;
    }
    y += 70.0;

    // wpm over the last tests
    let recent: Vec<&TestResult> = results.iter().rev().take(50).rev().collect();
    if recent.len() >= 2 {
        let chart_w = (rect.width() - 180.0).clamp(320.0, 900.0);
        let chart_rect = Rect::from_min_size(
            Pos2::new(cx - chart_w / 2.0, y + 8.0),
            Vec2::new(chart_w, 220.0),
        );
        let n = recent.len() as f32;
        let wpm_pts: Vec<(f32, f32)> = recent
            .iter()
            .enumerate()
            .map(|(i, r)| (i as f32 + 1.0, r.wpm as f32))
            .collect();
        let acc_pts: Vec<(f32, f32)> = recent
            .iter()
            .enumerate()
            .map(|(i, r)| (i as f32 + 1.0, r.acc as f32))
            .collect();
        let y_max = recent
            .iter()
            .map(|r| r.wpm as f32)
            .fold(10.0f32, f32::max)
            .ceil()
            .max(10.0);
        chart(
            ui,
            chart_rect,
            &[
                Series {
                    points: &acc_pts,
                    color: mix(theme.sub, theme.bg, 0.4),
                    width: 2.0,
                    dashed: true,
                },
                Series {
                    points: &wpm_pts,
                    color: theme.main,
                    width: 2.5,
                    dashed: false,
                },
            ],
            n,
            y_max,
            theme,
            "test",
            "",
        );
        painter.text(
            Pos2::new(cx, chart_rect.bottom() + 26.0),
            Align2::CENTER_TOP,
            "wpm per test",
            ui_font(13.0),
            theme.main,
        );
        y = chart_rect.bottom() + 54.0;
    } else {
        painter.text(
            Pos2::new(cx, y + 40.0),
            Align2::CENTER_CENTER,
            "finish a couple of tests to see your graph",
            ui_font(15.0),
            theme.sub,
        );
        y += 90.0;
    }

    // list
    let list_top = y + 6.0;
    let list_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 24.0, list_top),
        Vec2::new(rect.width() - 48.0, (rect.bottom() - 14.0 - list_top).max(80.0)),
    );
    if results.is_empty() {
        painter.text(
            list_rect.center(),
            Align2::CENTER_CENTER,
            "no tests yet — press a key on the test page to start",
            ui_font(15.0),
            theme.sub,
        );
        return;
    }

    let gap = list_rect.top() - ui.cursor().top();
    if gap > 0.0 {
        ui.add_space(gap);
    }
    egui::ScrollArea::vertical()
        .id_salt("history-list")
        .max_width(list_rect.width())
        .max_height(list_rect.height())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let x = list_rect.left();
            let width = list_rect.width();
            for r in results.iter().rev() {
                let row = Rect::from_min_size(
                    Pos2::new(x, ui.cursor().top()),
                    Vec2::new(width, 34.0),
                );
                ui.painter().rect_filled(
                    Rect::from_min_size(row.left_bottom() - Vec2::new(0.0, 1.0), Vec2::new(width, 1.0)),
                    0.0,
                    mix(theme.sub, theme.bg, 0.8),
                );
                let base = row.left_center() + Vec2::new(14.0, 0.0);
                ui.painter().text(
                    base,
                    Align2::LEFT_CENTER,
                    format!("{} wpm", r.wpm.round() as i64),
                    ui_font(17.0),
                    theme.text,
                );
                ui.painter().text(
                    base + Vec2::new(110.0, 0.0),
                    Align2::LEFT_CENTER,
                    format!("{:.1}%", r.acc),
                    ui_font(15.0),
                    theme.sub,
                );
                ui.painter().text(
                    base + Vec2::new(190.0, 0.0),
                    Align2::LEFT_CENTER,
                    format!(
                        "{} {}",
                        r.mode,
                        if r.mode_value.is_empty() {
                            String::new()
                        } else {
                            format!(" {}", r.mode_value)
                        }
                    ),
                    ui_font(14.0),
                    theme.sub,
                );
                let lang = if r.language == "english" {
                    "english".to_string()
                } else {
                    r.language.replace('_', " ")
                };
                ui.painter().text(
                    base + Vec2::new(320.0, 0.0),
                    Align2::LEFT_CENTER,
                    lang,
                    ui_font(14.0),
                    theme.sub,
                );
                ui.painter().text(
                    row.right_center() - Vec2::new(14.0, 0.0),
                    Align2::RIGHT_CENTER,
                    fmt_date(r.timestamp),
                    ui_font(13.0),
                    theme.sub,
                );
                ui.allocate_rect(row, egui::Sense::hover());
            }
            let _ = Color32::WHITE;
        });
}
