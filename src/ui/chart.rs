//! Minimal line chart painter (grid, axes, multi-series lines) for result/history.

use crate::theme::{mix, Theme};
use crate::ui::widgets::ui_font;
use egui::{Align2, Color32, Pos2, Rect, Shape, Stroke, Ui};

pub struct Series<'a> {
    pub points: &'a [(f32, f32)],
    pub color: Color32,
    pub width: f32,
    pub dashed: bool,
}

/// Draw a chart inside `rect`.
/// `x_max` / `y_max` define the axis ranges, `unit_label` is the little
/// caption in the top-left corner (e.g. "wpm").
pub fn chart(
    ui: &mut Ui,
    rect: Rect,
    series: &[Series],
    x_max: f32,
    y_max: f32,
    theme: &Theme,
    unit_label: &str,
    _ignored: &str,
) {
    if rect.width() < 80.0 || rect.height() < 60.0 {
        return;
    }

    let pad_l = 38.0;
    let pad_t = 18.0;
    let pad_b = 22.0;
    let pad_r = 6.0;
    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + pad_l, rect.top() + pad_t),
        Pos2::new(rect.right() - pad_r, rect.bottom() - pad_b),
    );
    if plot.width() < 40.0 || plot.height() < 30.0 {
        return;
    }

    let base = ui.painter();
    let clipped = base.with_clip_rect(plot);
    let label_font = ui_font(11.0);
    let grid = Stroke::new(1.0_f32, mix(theme.sub, theme.bg, 0.86));
    let tick_color = mix(theme.sub, theme.bg, 0.18);

    // unit caption
    base.text(
        Pos2::new(plot.left(), rect.top()),
        Align2::LEFT_TOP,
        unit_label,
        label_font.clone(),
        theme.sub,
    );

    // horizontal grid + y ticks (chart.js-style "nice" steps)
    let step = {
        let mut chosen = 10.0f32;
        'outer: for mag in 0..6 {
            let base = 10f32.powi(mag);
            for m in [1.0f32, 2.0, 2.5, 5.0] {
                let cand = m * base;
                if y_max / cand <= 6.0 {
                    chosen = cand;
                    break 'outer;
                }
            }
        }
        chosen
    };
    let mut v = 0.0f32;
    while v <= y_max + 0.001 {
        let y = plot.bottom() - (v / y_max.max(1e-6)) * plot.height();
        clipped.line_segment(
            [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
            grid,
        );
        base.text(
            Pos2::new(plot.left() - 7.0, y),
            Align2::RIGHT_CENTER,
            format!("{v:.0}"),
            label_font.clone(),
            tick_color,
        );
        v += step;
    }

    // x ticks (whole seconds / test indexes, auto-skipped)
    let x_step = {
        let raw = (x_max / 7.0).max(1.0);
        if raw <= 1.0 {
            1.0
        } else if raw <= 2.0 {
            2.0
        } else if raw <= 5.0 {
            5.0
        } else {
            (raw / 10.0).ceil() * 10.0
        }
    };
    let mut t = 0.0f32;
    while t <= x_max + 0.001 {
        let x = plot.left() + (t / x_max.max(1e-6)).clamp(0.0, 1.0) * plot.width();
        base.text(
            Pos2::new(x, plot.bottom() + 7.0),
            Align2::CENTER_TOP,
            format!("{t:.0}"),
            label_font.clone(),
            tick_color,
        );
        t += x_step;
    }

    // series
    for s in series {
        if s.points.len() < 2 {
            continue;
        }
        let pts: Vec<Pos2> = s
            .points
            .iter()
            .map(|(x, y)| {
                Pos2::new(
                    plot.left() + (x / x_max.max(1e-6)).clamp(0.0, 1.0) * plot.width(),
                    plot.bottom()
                        - (y / y_max.max(1e-6)).clamp(0.0, 1.0) * plot.height(),
                )
            })
            .collect();
        let stroke = Stroke::new(s.width, s.color);
        if s.dashed {
            clipped.extend(Shape::dashed_line(&pts, stroke, 7.0, 5.0));
        } else {
            clipped.add(Shape::line(pts.clone(), stroke));
        }
        for p in &pts {
            clipped.circle_filled(*p, (s.width * 0.7).max(1.5), s.color);
        }
    }
}
