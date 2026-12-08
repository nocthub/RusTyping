//! Settings page: caret, behaviour, live stats, font size, themes, data.

use crate::config::{CaretStyle, Config};
use crate::theme::Theme;
use crate::theme::ThemeLibrary;
use crate::ui::widgets::{pill, text_width, ui_font};
use egui::{Pos2, Rect, Sense, Ui, Vec2};

fn group_label(ui: &mut Ui, y: &mut f32, text: &str, theme: &Theme, left: f32) {
    ui.painter().text(
        Pos2::new(left, *y),
        egui::Align2::LEFT_TOP,
        text,
        ui_font(13.0),
        theme.sub,
    );
    *y += 24.0;
}

fn pill_row(
    ui: &mut Ui,
    y: &mut f32,
    left: f32,
    label: &str,
    options: &[&str],
    selected: usize,
    on_select: &mut dyn FnMut(usize),
    theme: &Theme,
    width: f32,
) {
    let font = ui_font(14.0);
    let h = 28.0;
    let mut x = left;
    // row label
    ui.painter().text(
        Pos2::new(x, *y + h / 2.0),
        egui::Align2::LEFT_CENTER,
        label,
        font.clone(),
        theme.sub,
    );
    x += 240.0;
    for (i, opt) in options.iter().enumerate() {
        let w = text_width(ui, opt, &font) + 30.0;
        let rect = Rect::from_min_size(Pos2::new(x, *y), Vec2::new(w, h));
        if pill(ui, rect, &format!("{label}-{opt}"), opt, i == selected, theme, 14.0).clicked() {
            on_select(i);
        }
        x += w + 8.0;
        if x > left + width - 120.0 && i + 1 < options.len() {
            // wrap to the next line
            x = left + 240.0;
            *y += h + 8.0;
        }
    }
    *y += h + 12.0;
}

#[derive(Debug)]
pub enum Event {
    Theme(String),
    Reset,
    ClearHistory,
}

pub fn draw(
    ui: &mut Ui,
    rect: Rect,
    cfg: &mut Config,
    theme: &Theme,
    themes: &ThemeLibrary,
) -> Option<Event> {
    let left = rect.left() + 32.0;
    let width = rect.width() - 64.0;
    let mut event = None;

    let gap = rect.top() - ui.cursor().top();
    if gap > 0.0 {
        ui.add_space(gap);
    }
    egui::ScrollArea::vertical()
        .id_salt("settings-scroll")
        .max_width(rect.width())
        .max_height(rect.height())
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut y = ui.cursor().top() + 18.0;
            ui.allocate_space(Vec2::new(width, 0.0));

            // ---- caret -------------------------------------------------
            group_label(ui, &mut y, "CARET", theme, left);
            let style = cfg.caret_style;
            pill_row(
                ui,
                &mut y,
                left,
                "caret style",
                &["line", "block", "underline", "off"],
                match style {
                    CaretStyle::Line => 0,
                    CaretStyle::Block => 1,
                    CaretStyle::Underline => 2,
                    CaretStyle::Off => 3,
                },
                &mut |i| {
                    cfg.caret_style = match i {
                        0 => CaretStyle::Line,
                        1 => CaretStyle::Block,
                        2 => CaretStyle::Underline,
                        _ => CaretStyle::Off,
                    }
                },
                theme,
                width,
            );
            pill_row(
                ui,
                &mut y,
                left,
                "smooth caret",
                &["off", "on"],
                if cfg.smooth_caret { 1 } else { 0 },
                &mut |i| cfg.smooth_caret = i == 1,
                theme,
                width,
            );
            pill_row(
                ui,
                &mut y,
                left,
                "caret blink",
                &["on", "off"],
                if cfg.caret_blink { 0 } else { 1 },
                &mut |i| cfg.caret_blink = i == 0,
                theme,
                width,
            );

            // ---- behaviour --------------------------------------------
            group_label(ui, &mut y, "BEHAVIOUR", theme, left);
            pill_row(
                ui,
                &mut y,
                left,
                "quick restart",
                &["on", "off"],
                if cfg.quick_restart { 0 } else { 1 },
                &mut |i| cfg.quick_restart = i == 0,
                theme,
                width,
            );
            pill_row(
                ui,
                &mut y,
                left,
                "blind mode",
                &["off", "on"],
                if cfg.blind_mode { 1 } else { 0 },
                &mut |i| cfg.blind_mode = i == 1,
                theme,
                width,
            );
            pill_row(
                ui,
                &mut y,
                left,
                "smooth line scroll",
                &["off", "on"],
                if cfg.smooth_line_scroll { 1 } else { 0 },
                &mut |i| cfg.smooth_line_scroll = i == 1,
                theme,
                width,
            );
            pill_row(
                ui,
                &mut y,
                left,
                "key tips",
                &["off", "on"],
                if cfg.show_key_tips { 1 } else { 0 },
                &mut |i| cfg.show_key_tips = i == 1,
                theme,
                width,
            );

            // ---- live stats ---------------------------------------------
            group_label(ui, &mut y, "LIVE STATS", theme, left);
            pill_row(
                ui,
                &mut y,
                left,
                "show wpm",
                &["off", "on"],
                if cfg.show_live_speed { 1 } else { 0 },
                &mut |i| cfg.show_live_speed = i == 1,
                theme,
                width,
            );
            pill_row(
                ui,
                &mut y,
                left,
                "show accuracy",
                &["off", "on"],
                if cfg.show_live_acc { 1 } else { 0 },
                &mut |i| cfg.show_live_acc = i == 1,
                theme,
                width,
            );
            pill_row(
                ui,
                &mut y,
                left,
                "show burst",
                &["off", "on"],
                if cfg.show_live_burst { 1 } else { 0 },
                &mut |i| cfg.show_live_burst = i == 1,
                theme,
                width,
            );

            // ---- font size ------------------------------------------------
            group_label(ui, &mut y, "FONT SIZE", theme, left);
            let slider_rect =
                Rect::from_min_size(Pos2::new(left + 240.0, y), Vec2::new(320.0, 24.0));
            let mut value = cfg.font_size;
            let resp = ui.put(
                slider_rect,
                egui::Slider::new(&mut value, 20.0..=48.0)
                    .show_value(false)
                    .fixed_decimals(0),
            );
            if resp.changed() {
                cfg.font_size = value;
            }
            ui.painter().text(
                Pos2::new(left, y + 12.0),
                egui::Align2::LEFT_CENTER,
                "typing text size",
                ui_font(14.0),
                theme.sub,
            );
            ui.painter().text(
                Pos2::new(left + 580.0, y + 12.0),
                egui::Align2::LEFT_CENTER,
                format!("{}px", cfg.font_size.round() as i64),
                ui_font(14.0),
                theme.text,
            );
            y += 40.0;

            // ---- language -------------------------------------------------
            group_label(ui, &mut y, "LANGUAGE", theme, left);
            let langs = Config::languages();
            let labels: Vec<&str> = langs.iter().map(|(_, label)| *label).collect();
            let selected = langs
                .iter()
                .position(|(id, _)| *id == cfg.language)
                .unwrap_or(0);
            let mut chosen = selected;
            pill_row(
                ui,
                &mut y,
                left,
                "language",
                &labels,
                selected,
                &mut |i| chosen = i,
                theme,
                width,
            );
            if chosen != selected {
                cfg.language = langs[chosen].0.to_string();
            }

            // ---- themes ----------------------------------------------------
            group_label(ui, &mut y, "THEMES", theme, left);
            let chip_w = 158.0;
            let chip_h = 44.0;
            let cols = ((width / (chip_w + 10.0)) as usize).max(1);
            for (i, t) in themes.all().iter().enumerate() {
                let col = i % cols;
                let row = i / cols;
                let rect = Rect::from_min_size(
                    Pos2::new(
                        left + col as f32 * (chip_w + 10.0),
                        y + row as f32 * (chip_h + 10.0),
                    ),
                    Vec2::new(chip_w, chip_h),
                );
                let active = cfg.theme == t.name;
                let resp = ui.interact(rect, ui.id().with("theme").with(&t.name), Sense::click());
                let painter = ui.painter();
                painter.rect_filled(rect, egui::CornerRadius::same(6), t.bg);
                painter.rect_filled(
                    Rect::from_min_size(rect.min + Vec2::new(6.0, 7.0), Vec2::new(14.0, 14.0)),
                    egui::CornerRadius::same(3),
                    t.main,
                );
                painter.rect_filled(
                    Rect::from_min_size(rect.min + Vec2::new(6.0, 25.0), Vec2::new(14.0, 10.0)),
                    egui::CornerRadius::same(3),
                    t.sub,
                );
                painter.text(
                    Pos2::new(rect.left() + 28.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    t.name.replace('_', " "),
                    ui_font(13.0),
                    if resp.hovered() { t.text } else { t.sub },
                );
                if active {
                    painter.rect_stroke(rect, egui::CornerRadius::same(6), egui::Stroke::new(2.0_f32, theme.main), egui::StrokeKind::Inside);
                }
                if resp.clicked() && cfg.theme != t.name {
                    event = Some(Event::Theme(t.name.clone()));
                }
            }
            y += ((themes.all().len() + cols - 1) / cols) as f32 * (chip_h + 10.0) + 18.0;

            // ---- data -------------------------------------------------------
            group_label(ui, &mut y, "DATA", theme, left);
            let buttons = [
                ("reset settings", 160.0, 0),
                ("clear history", 150.0, 1),
            ];
            let mut x = left + 240.0;
            for (label, w, which) in buttons {
                let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, 30.0));
                if pill(ui, rect, label, label, false, theme, 14.0).clicked() {
                    event = Some(if which == 0 {
                        Event::Reset
                    } else {
                        Event::ClearHistory
                    });
                }
                x += w + 12.0;
            }
            y += 50.0;
            ui.allocate_space(Vec2::new(width, (y - ui.cursor().top()).max(0.0)));
        });
    event
}
