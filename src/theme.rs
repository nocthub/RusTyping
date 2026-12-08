//! Monkeytype themes, parsed from the upstream `frontend/src/ts/constants/themes.ts`
//! data (converted to JSON at `assets/themes/themes.json`).

use egui::Color32;

#[derive(Clone, Debug)]
pub struct Theme {
    pub name: String,
    pub bg: Color32,
    pub main: Color32,
    pub caret: Color32,
    pub sub: Color32,
    pub sub_alt: Color32,
    pub text: Color32,
    pub error: Color32,
    pub error_extra: Color32,
}

pub struct ThemeLibrary {
    themes: Vec<Theme>,
    default_index: usize,
}

fn hex_to_color(s: &str) -> Color32 {
    let s = s.trim().trim_start_matches('#');
    let parse = |hex: &str| u8::from_str_radix(hex, 16).unwrap_or(0);
    match s.len() {
        6 => Color32::from_rgb(parse(&s[0..2]), parse(&s[2..4]), parse(&s[4..6])),
        8 => Color32::from_rgba_premultiplied(
            parse(&s[0..2]),
            parse(&s[2..4]),
            parse(&s[4..6]),
            parse(&s[6..8]),
        ),
        3 => Color32::from_rgb(
            parse(&s[0..1]) * 17,
            parse(&s[1..2]) * 17,
            parse(&s[2..3]) * 17,
        ),
        _ => Color32::GRAY,
    }
}

impl ThemeLibrary {
    pub fn load() -> Self {
        let raw = include_str!("../assets/themes/themes.json");
        let value: serde_json::Value =
            serde_json::from_str(raw).expect("bundled themes.json is valid");
        let obj = value.as_object().expect("themes.json is an object");

        let mut themes: Vec<Theme> = obj
            .iter()
            .filter_map(|(name, v)| {
                let get = |k: &str| -> Option<Color32> {
                    v.get(k)?.as_str().map(hex_to_color)
                };
                Some(Theme {
                    name: name.clone(),
                    bg: get("bg")?,
                    main: get("main")?,
                    caret: get("caret")?,
                    sub: get("sub")?,
                    sub_alt: get("subAlt")?,
                    text: get("text")?,
                    error: get("error")?,
                    error_extra: get("errorExtra")?,
                })
            })
            .collect();
        // keep a stable, alphabetical order for the theme picker
        themes.sort_by(|a, b| a.name.cmp(&b.name));

        let default_index = themes
            .iter()
            .position(|t| t.name == "serika_dark")
            .unwrap_or(0);

        Self {
            themes,
            default_index,
        }
    }

    pub fn all(&self) -> &[Theme] {
        &self.themes
    }

    pub fn get(&self, name: &str) -> Theme {
        self.themes
            .iter()
            .find(|t| t.name == name)
            .cloned()
            .unwrap_or_else(|| self.themes[self.default_index].clone())
    }
}

impl Theme {
    /// egui visual styling derived from the theme colors.
    pub fn visuals(&self) -> egui::Visuals {
        let mut v = egui::Visuals::dark();
        v.panel_fill = self.bg;
        v.window_fill = self.sub_alt;
        v.extreme_bg_color = self.sub_alt;
        v.faint_bg_color = self.sub_alt;
        v.override_text_color = Some(self.text);
        v.selection.bg_fill = self.main.gamma_multiply(0.35);
        v.selection.stroke = egui::Stroke::new(1.0_f32, self.main);
        v.slider_trailing_fill = true;

        v.widgets.noninteractive.bg_fill = self.sub_alt;
        v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, self.sub);
        v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(6);
        v.widgets.inactive.bg_fill = self.sub_alt;
        v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, self.sub);
        v.widgets.inactive.corner_radius = egui::CornerRadius::same(6);
        v.widgets.hovered.bg_fill = mix(self.sub_alt, self.text, 0.12);
        v.widgets.hovered.fg_stroke = egui::Stroke::new(1.5_f32, self.text);
        v.widgets.hovered.corner_radius = egui::CornerRadius::same(6);
        v.widgets.active.bg_fill = self.main;
        v.widgets.active.fg_stroke = egui::Stroke::new(1.5_f32, self.bg);
        v.widgets.active.corner_radius = egui::CornerRadius::same(6);
        v
    }
}

/// Blend two colors (`t = 0` keeps `a`).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

/// Same color with a different alpha.
pub fn alpha(c: Color32, a: f32) -> Color32 {
    let a = (a * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}
