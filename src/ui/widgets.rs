//! Shared chrome: nav bar, config pills, icons, small helpers.

use crate::theme::{mix, Theme};
use egui::{
    Align2, Color32, FontFamily, FontId, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2,
};

pub fn ui_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn mono_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn text_width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    ui.ctx()
        .fonts(|f| f.layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE).size().x)
}

/// A monkeytype-style config-bar button: centered label, colored when active.
pub fn config_button(
    ui: &mut Ui,
    rect: Rect,
    id: &str,
    label: &str,
    active: bool,
    disabled: bool,
    theme: &Theme,
    font_size: f32,
) -> egui::Response {
    let sense = if disabled {
        Sense::hover()
    } else {
        Sense::click()
    };
    let resp = ui.interact(rect, ui.id().with(id), sense);
    let color = if disabled {
        crate::theme::alpha(theme.sub, 0.33)
    } else if active {
        theme.main
    } else if resp.hovered() {
        theme.text
    } else {
        theme.sub
    };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        ui_font(font_size),
        color,
    );
    resp
}

/// Monkeytype's `<kbd>` keycap: sub-colored box with bg-colored text.
pub fn keycap(ui: &Ui, rect: Rect, label: &str, theme: &Theme, font_size: f32) {
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(4), theme.sub);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        mono_font(font_size),
        theme.bg,
    );
}

/// Segmented on/off style option button (used on the settings page).
pub fn pill(
    ui: &mut Ui,
    rect: Rect,
    id: &str,
    label: &str,
    active: bool,
    theme: &Theme,
    font_size: f32,
) -> egui::Response {
    let resp = ui.interact(rect, ui.id().with(id), Sense::click());
    let painter = ui.painter();
    let (bg, fg) = if active {
        (theme.main, theme.bg)
    } else if resp.hovered() {
        (mix(theme.sub_alt, theme.text, 0.12), theme.text)
    } else {
        (theme.sub_alt, theme.sub)
    };
    painter.rect_filled(rect, rect.height() / 2.0, bg);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        ui_font(font_size),
        fg,
    );
    resp
}

#[derive(Clone, Copy)]
pub enum Icon {
    Keyboard,
    Chart,
    Gear,
    ChevronRight,
    Sync,
    Palette,
}

/// Draw one of the hand-drawn icons inside a `size` box at `center`.
pub fn draw_icon(
    painter: &egui::Painter,
    center: Pos2,
    size: f32,
    icon: &Icon,
    color: Color32,
    bg: Color32,
) {
    let c = center;
    let s = size / 2.0;
    let stroke = Stroke::new(1.6_f32, color);

    match icon {
        Icon::Keyboard => {
            // solid keyboard glyph with punched-out keys and space bar
            let r = Rect::from_center_size(c, Vec2::new(s * 1.85, s * 1.2));
            painter.rect_filled(r, egui::CornerRadius::same(3), color);
            for row in 0..2 {
                let y = r.top() + r.height() * 0.32 + row as f32 * r.height() * 0.27;
                for col in 0..4 {
                    let x = r.left() + r.width() * 0.19 + col as f32 * r.width() * 0.21;
                    painter.circle_filled(Pos2::new(x, y), 1.25, bg);
                }
            }
            painter.rect_filled(
                Rect::from_center_size(
                    Pos2::new(c.x, r.bottom() - r.height() * 0.2),
                    Vec2::new(r.width() * 0.5, r.height() * 0.14),
                ),
                1.0,
                bg,
            );
        }
        Icon::Chart => {
            let heights = [0.55, 1.0, 0.35];
            let bar_w = s * 0.42;
            for (i, h) in heights.iter().enumerate() {
                let x = c.x - s + i as f32 * (bar_w + 3.0);
                let bar = Rect::from_min_size(
                    Pos2::new(x, c.y + s - s * 2.0 * h),
                    Vec2::new(bar_w, s * 2.0 * h),
                );
                painter.rect_filled(bar, 1.5, color);
            }
        }
        Icon::Gear => {
            painter.circle_stroke(c, s * 0.62, stroke);
            painter.circle_filled(c, s * 0.22, color);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                let dir = Vec2::new(a.cos(), a.sin());
                let p1 = c + dir * s * 0.72;
                let p2 = c + dir * s * 0.98;
                painter.line_segment([p1, p2], stroke);
            }
        }
        Icon::ChevronRight => {
            let pts = vec![
                c + Vec2::new(-s * 0.35, -s * 0.65),
                c + Vec2::new(s * 0.3, 0.0),
                c + Vec2::new(-s * 0.35, s * 0.65),
            ];
            painter.add(Shape::line(pts, Stroke::new(1.8_f32, color)));
        }
        Icon::Sync => {
            // two opposing arcs, each with an arrow head
            let radius = s * 0.66;
            for offset in [0.0f32, std::f32::consts::PI] {
                let start = offset - 0.35;
                let end = start + std::f32::consts::TAU * 0.4;
                let steps = 18;
                let pts: Vec<Pos2> = (0..=steps)
                    .map(|i| {
                        let a = start + (end - start) * i as f32 / steps as f32;
                        Pos2::new(c.x + a.cos() * radius, c.y + a.sin() * radius)
                    })
                    .collect();
                painter.add(Shape::line(pts, stroke));
                let tip = Pos2::new(c.x + end.cos() * radius, c.y + end.sin() * radius);
                let tangent = Vec2::new(-end.sin(), end.cos());
                let normal = Vec2::new(end.cos(), end.sin());
                let head = vec![
                    tip + tangent * 3.5,
                    tip - tangent * 1.0 + normal * 3.2,
                    tip - tangent * 1.0 - normal * 3.2,
                ];
                painter.add(Shape::convex_polygon(head, color, Stroke::NONE));
            }
        }
        Icon::Palette => {
            // painter's palette: a disc with a thumb hole and paint blobs
            painter.circle_filled(c, s * 0.82, color);
            painter.circle_filled(c + Vec2::new(s * 0.28, s * 0.3), s * 0.26, bg);
            for (dx, dy) in [(-0.36, -0.2), (0.0, -0.38), (0.36, -0.2)] {
                painter.circle_filled(
                    c + Vec2::new(s * dx, s * dy),
                    s * 0.16,
                    bg,
                );
            }
        }
    }
}

/// Hand-drawn nav icons (keeps the app free of icon-font dependencies).
pub fn icon_button(
    ui: &mut Ui,
    rect: Rect,
    id: &str,
    icon: Icon,
    active: bool,
    theme: &Theme,
) -> egui::Response {
    let resp = ui.interact(rect, ui.id().with(id), Sense::click());
    let color = if active {
        theme.main
    } else if resp.hovered() {
        theme.text
    } else {
        theme.sub
    };
    draw_icon(
        ui.painter(),
        rect.center(),
        rect.width().min(rect.height()),
        &icon,
        color,
        theme.bg,
    );
    resp
}

/// A wide text+icon button like monkeytype's result actions.
pub fn action_button(
    ui: &mut Ui,
    rect: Rect,
    id: &str,
    icon: Icon,
    label: &str,
    theme: &Theme,
    font_size: f32,
) -> egui::Response {
    let resp = ui.interact(rect, ui.id().with(id), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(6), theme.sub_alt);
    }
    let color = if resp.hovered() {
        theme.text
    } else {
        theme.sub
    };
    let icon_size = 18.0;
    let label_w = text_width(ui, label, &ui_font(font_size));
    let total = icon_size + 10.0 + label_w;
    let x = rect.center().x - total / 2.0;
    draw_icon(
        ui.painter(),
        Pos2::new(x + icon_size / 2.0, rect.center().y),
        icon_size,
        &icon,
        color,
        theme.bg,
    );
    ui.painter().text(
        Pos2::new(x + icon_size + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        ui_font(font_size),
        color,
    );
    resp
}

/// Footer indicator: theme name (clickable) and version, right aligned.
/// Returns true when the theme indicator was clicked.
pub fn footer(ui: &mut Ui, body: Rect, theme: &Theme) -> bool {
    let painter = ui.painter();
    let font = ui_font(12.0);
    let theme_label = theme.name.replace('_', " ");
    let palette = 14.0;
    let label_w = text_width(ui, &theme_label, &font);
    let version = concat!("v", env!("CARGO_PKG_VERSION"));
    let version_w = text_width(ui, version, &font);
    let right = body.right() - 32.0;
    let cy = body.bottom() - 15.0;
    let version_x = right - version_w;
    let theme_w = palette + 6.0 + label_w;
    let theme_x = version_x - 24.0 - theme_w;
    let theme_rect = Rect::from_min_size(
        Pos2::new(theme_x, cy - 10.0),
        Vec2::new(theme_w, 20.0),
    );
    let resp = ui.interact(theme_rect, ui.id().with("footer-theme"), Sense::click());
    let color = if resp.hovered() {
        theme.text
    } else {
        theme.sub
    };
    draw_icon(
        painter,
        Pos2::new(theme_x + palette / 2.0, cy),
        palette,
        &Icon::Palette,
        color,
        theme.bg,
    );
    painter.text(
        Pos2::new(theme_x + palette + 6.0, cy),
        Align2::LEFT_CENTER,
        &theme_label,
        font.clone(),
        color,
    );
    painter.text(
        Pos2::new(version_x, cy),
        Align2::LEFT_CENTER,
        version,
        font,
        theme.sub,
    );
    resp.clicked()
}

/// The monkeytype wordmark + a little monkey face. Returns the logo width.
pub fn logo(ui: &mut Ui, rect: Rect, theme: &Theme) -> f32 {
    let painter = ui.painter();
    let center = rect.center();
    let r = rect.height() * 0.34;

    // monkey face: head, ears, eyes, muzzle
    let face = Pos2::new(rect.left() + r + 1.0, center.y);
    painter.circle_filled(face, r, theme.main);
    painter.circle_filled(face - Vec2::new(r * 1.05, 0.0), r * 0.42, theme.main);
    painter.circle_filled(face + Vec2::new(r * 1.05, 0.0), r * 0.42, theme.main);
    let eye = r * 0.22;
    painter.circle_filled(face - Vec2::new(r * 0.38, -r * 0.15), eye, theme.bg);
    painter.circle_filled(face + Vec2::new(r * 0.38, -r * 0.15), eye, theme.bg);
    painter.rect_filled(
        Rect::from_center_size(face + Vec2::new(0.0, r * 0.55), Vec2::new(r * 1.1, r * 0.55)),
        r * 0.28,
        theme.bg,
    );

    let font = ui_font(19.0);
    painter.text(
        Pos2::new(face.x + r * 1.8, center.y),
        Align2::LEFT_CENTER,
        "monkeytype",
        font.clone(),
        theme.main,
    );
    let text_w = text_width(ui, "monkeytype", &font);
    r * 1.8 + text_w + 2.0
}

/// Draws the top navigation bar, returns the body rect below it.
pub fn nav_bar(
    ui: &mut Ui,
    full: Rect,
    active: crate::app::Screen,
    theme: &Theme,
    on_click: &mut dyn FnMut(crate::app::Screen),
) -> Rect {
    let h = 46.0;
    let nav = Rect::from_min_size(full.min, Vec2::new(full.width(), h));
    let logo_w = logo(
        ui,
        Rect::from_min_size(
            Pos2::new(nav.left() + 16.0, nav.top() + 6.0),
            Vec2::new(240.0, h - 12.0),
        ),
        theme,
    );

    let icon = 30.0;
    let gap = 4.0;
    let items = [
        (crate::app::Screen::Test, Icon::Keyboard, "nav-test"),
        (crate::app::Screen::History, Icon::Chart, "nav-history"),
        (crate::app::Screen::Settings, Icon::Gear, "nav-settings"),
    ];
    let mut x = nav.left() + 16.0 + logo_w + 10.0;
    for (screen, ic, id) in items {
        let rect = Rect::from_center_size(
            Pos2::new(x + icon / 2.0, nav.center().y),
            Vec2::new(icon, icon),
        );
        x += icon + gap;
        let resp = icon_button(ui, rect, id, ic, screen == active, theme);
        if resp.clicked() {
            on_click(screen);
        }
    }

    Rect::from_min_size(Pos2::new(full.left(), full.top() + h), Vec2::new(full.width(), full.height() - h))
}
