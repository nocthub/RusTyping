//! App shell: navigation, the test page chrome, screen routing and input capture.

use crate::config::{Config, Mode, QuoteLength};
use crate::engine::{Phase, Test, TestResult, TestSpec};
use crate::theme::{Theme, ThemeLibrary};
use crate::ui::{history, results, settings, typing, widgets};
use crate::storage;
use eframe::egui;
use egui::{Pos2, Rect, Vec2};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Test,
    Results,
    History,
    Settings,
}

struct Autotype {
    chars: Vec<char>,
    idx: usize,
    next: Instant,
}

/// Debug/QA: `MT_SHOT=/tmp/a.png@60,/tmp/b.png@300` captures the given
/// frames (as egui passes) and writes PNGs, then exits.
struct Shot {
    path: String,
    at: u64,
}

fn parse_shots() -> Vec<Shot> {
    std::env::var("MT_SHOT")
        .ok()
        .map(|spec| {
            spec.split(',')
                .filter_map(|item| {
                    let mut it = item.rsplitn(2, '@');
                    let at: u64 = it.next()?.parse().ok()?;
                    let path = it.next()?.to_string();
                    Some(Shot { path, at })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub struct App {
    cfg: Config,
    themes: ThemeLibrary,
    theme: Theme,
    applied_style: String,
    screen: Screen,
    test: Test,
    caret: typing::CaretAnim,
    last_result: Option<TestResult>,
    history: Vec<TestResult>,
    autotype: Option<Autotype>,
    custom_editor: Option<String>,
    shots: Vec<Shot>,
    shot_total: usize,
    shot_saved: usize,
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "lexend".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/LexendDeca.ttf"
        ))),
    );
    fonts.font_data.insert(
        "robotomono".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/RobotoMono.ttf"
        ))),
    );
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        family.insert(0, "lexend".into());
    }
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        family.insert(0, "robotomono".into());
    }
    ctx.set_fonts(fonts);
}

fn spec_from(cfg: &Config) -> TestSpec {
    TestSpec {
        mode: cfg.mode,
        time_limit: cfg.time,
        words_count: cfg.words,
        language: cfg.language.clone(),
        punctuation: cfg.punctuation,
        numbers: cfg.numbers,
        quote_length: cfg.quote_length,
        custom_text: cfg.custom_text.clone(),
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);

        let mut cfg: Config = storage::load("config.json").unwrap_or_default();

        // debug helpers: force a setup from the environment (used for screenshots/tests)
        if let Ok(v) = std::env::var("MT_MODE") {
            cfg.mode = match v.as_str() {
                "words" => Mode::Words,
                "quote" => Mode::Quote,
                "zen" => Mode::Zen,
                "custom" => Mode::Custom,
                _ => Mode::Time,
            };
        }
        if let Ok(v) = std::env::var("MT_TIME") {
            cfg.time = v.parse().unwrap_or(30);
        }
        if let Ok(v) = std::env::var("MT_WORDS") {
            cfg.words = v.parse().unwrap_or(50);
        }

        let autotype = std::env::var("MT_AUTOTYPE").ok().map(|s| Autotype {
            chars: s.chars().collect(),
            idx: 0,
            next: Instant::now() + Duration::from_millis(400),
        });
        let shots = parse_shots();
        let shot_total = shots.len();

        let custom_editor = std::env::var("MT_CUSTOM_EDITOR")
            .ok()
            .map(|_| cfg.custom_text.clone());

        let history: Vec<TestResult> = storage::load("history.json").unwrap_or_default();
        let themes = ThemeLibrary::load();
        let theme = themes.get(&cfg.theme);
        let now = Instant::now();
        let test = Test::new(spec_from(&cfg));
        let screen = match std::env::var("MT_SCREEN").as_deref() {
            Ok("history") => Screen::History,
            Ok("settings") => Screen::Settings,
            _ => Screen::Test,
        };

        cc.egui_ctx.set_visuals(theme.visuals());

        Self {
            cfg,
            applied_style: theme.name.clone(),
            themes,
            theme,
            screen,
            test,
            caret: typing::CaretAnim::new(now),
            last_result: None,
            history,
            autotype,
            custom_editor,
            shots,
            shot_total,
            shot_saved: 0,
        }
    }

    fn save_cfg(&self) {
        storage::save("config.json", &self.cfg);
    }

    fn save_history(&self) {
        storage::save("history.json", &self.history);
    }

    fn restart(&mut self, now: Instant) {
        self.test = Test::new(spec_from(&self.cfg));
        self.caret.reset(now);
    }

    fn repeat(&mut self, now: Instant) {
        self.test = Test::repeat_of(&self.test);
        self.caret.reset(now);
    }

    // ------------------------------------------------------------------
    // input
    // ------------------------------------------------------------------
    fn handle_input(&mut self, ctx: &egui::Context, now: Instant) {
        ctx.input_mut(|i| {
            let events = std::mem::take(&mut i.events);
            for e in events {
                match e {
                    egui::Event::Text(s) => {
                        for c in s.chars() {
                            self.test.input(c, now);
                        }
                        self.caret.mark_input(now);
                    }
                    egui::Event::Key {
                        key: egui::Key::Backspace,
                        pressed: true,
                        modifiers,
                        ..
                    } => {
                        self.test.backspace(modifiers.command, now);
                        self.caret.mark_input(now);
                    }
                    egui::Event::Key {
                        key: egui::Key::Tab,
                        pressed: true,
                        ..
                    } if self.cfg.quick_restart => {
                        self.restart(now);
                    }
                    egui::Event::Key {
                        key: egui::Key::Escape,
                        pressed: true,
                        ..
                    } => {
                        if self.test.phase == Phase::Running {
                            self.test.finish(now);
                        }
                    }
                    egui::Event::Key { .. } | egui::Event::Paste(_) => {
                        // swallow keys while the test page owns the keyboard
                    }
                    other => i.events.push(other),
                }
            }
        });
    }

    fn handle_autotype(&mut self, now: Instant) {
        if self.screen != Screen::Test || self.custom_editor.is_some() {
            return;
        }
        let Some(mut at) = self.autotype.take() else {
            return;
        };
        let mut pressed: Option<char> = None;
        let mut stop = false;
        if now >= at.next {
            if at.idx < at.chars.len() {
                pressed = Some(at.chars[at.idx]);
                at.idx += 1;
                at.next = now + Duration::from_millis(45);
            } else if self.test.phase == Phase::Running {
                stop = true;
            }
        }
        self.autotype = Some(at);
        if let Some(c) = pressed {
            self.test.input(c, now);
            self.caret.mark_input(now);
        }
        if stop {
            self.test.finish(now);
        }
    }

    // ------------------------------------------------------------------
    // screens
    // ------------------------------------------------------------------
    fn draw_config_bar(&self, ui: &mut egui::Ui, rect: Rect) -> Option<String> {
        let theme = &self.theme;
        let cfg = &self.cfg;
        let font_size = 13.0;

        #[derive(Clone)]
        struct Item {
            id: String,
            label: String,
            w: f32,
            active: bool,
            disabled: bool,
        }

        let width_of = |ui: &egui::Ui, label: &str| -> f32 {
            widgets::text_width(ui, label, &widgets::ui_font(font_size)) + 22.0
        };
        let btn = |id: &str, label: &str, active: bool| -> Item {
            Item {
                id: id.into(),
                label: label.into(),
                w: width_of(ui, label),
                active,
                disabled: false,
            }
        };

        let mut groups: Vec<Vec<Item>> = Vec::new();

        // punctuation / numbers (disabled in quote mode, hidden in zen)
        if cfg.mode != Mode::Zen {
            let disabled = cfg.mode == Mode::Quote;
            let mut items = vec![
                btn("punctuation", "punctuation", cfg.punctuation),
                btn("numbers", "numbers", cfg.numbers),
            ];
            for item in &mut items {
                item.disabled = disabled;
            }
            groups.push(items);
        }

        // mode
        let mut modes = Vec::new();
        for mode in [Mode::Time, Mode::Words, Mode::Quote, Mode::Zen, Mode::Custom] {
            modes.push(btn(
                &format!("mode-{}", mode.label()),
                mode.label(),
                cfg.mode == mode,
            ));
        }
        groups.push(modes);

        // mode options
        let mut opts: Vec<Item> = Vec::new();
        match cfg.mode {
            Mode::Time => {
                for v in Config::time_options() {
                    opts.push(btn(&format!("time-{v}"), &v.to_string(), cfg.time == v));
                }
            }
            Mode::Words => {
                for v in Config::word_options() {
                    opts.push(btn(&format!("words-{v}"), &v.to_string(), cfg.words == v));
                }
            }
            Mode::Quote => {
                for l in [
                    QuoteLength::All,
                    QuoteLength::Short,
                    QuoteLength::Medium,
                    QuoteLength::Long,
                    QuoteLength::Thicc,
                ] {
                    opts.push(btn(
                        &format!("quote-{}", l.label()),
                        l.label(),
                        cfg.quote_length == l,
                    ));
                }
            }
            Mode::Zen => {}
            Mode::Custom => {
                opts.push(btn("custom-change", "change", false));
            }
        }
        if !opts.is_empty() {
            groups.push(opts);
        }

        let card_gap = 12.0;
        let card_pad = 5.0;
        let card_h = 36.0;
        let card_w = |g: &[Item]| -> f32 {
            g.iter().map(|i| i.w).sum::<f32>() + card_pad * 2.0
        };
        let total: f32 = groups.iter().map(|g| card_w(g) + card_gap).sum::<f32>() - card_gap;
        let mut x = rect.center().x - total / 2.0;
        let cy = rect.center().y;
        let mut clicked: Option<String> = None;

        for group in &groups {
            let w = card_w(group);
            let card = Rect::from_center_size(Pos2::new(x + w / 2.0, cy), Vec2::new(w, card_h));
            ui.painter()
                .rect_filled(card, egui::CornerRadius::same(8), theme.sub_alt);
            let mut bx = card.left() + card_pad;
            for item in group {
                let r = Rect::from_center_size(
                    Pos2::new(bx + item.w / 2.0, cy),
                    Vec2::new(item.w, card_h - 6.0),
                );
                if widgets::config_button(
                    ui,
                    r,
                    &item.id,
                    &item.label,
                    item.active,
                    item.disabled,
                    theme,
                    font_size,
                )
                .clicked()
                {
                    clicked = Some(item.id.clone());
                }
                bx += item.w;
            }
            x += w + card_gap;
        }
        clicked
    }

    fn on_config_click(&mut self, id: &str, _now: Instant) -> bool {
        match id {
            "mode-time" => self.cfg.mode = Mode::Time,
            "mode-words" => self.cfg.mode = Mode::Words,
            "mode-quote" => self.cfg.mode = Mode::Quote,
            "mode-zen" => self.cfg.mode = Mode::Zen,
            "mode-custom" => self.cfg.mode = Mode::Custom,
            "custom-change" => {
                self.custom_editor = Some(self.cfg.custom_text.clone());
                return false;
            }
            "punctuation" => self.cfg.punctuation = !self.cfg.punctuation,
            "numbers" => self.cfg.numbers = !self.cfg.numbers,
            "language" => {
                let langs = Config::languages();
                let idx = langs
                    .iter()
                    .position(|(id, _)| *id == self.cfg.language)
                    .unwrap_or(0);
                self.cfg.language = langs[(idx + 1) % langs.len()].0.to_string();
            }
            other => {
                if let Some(v) = other.strip_prefix("time-") {
                    if let Ok(n) = v.parse::<u32>() {
                        self.cfg.time = n;
                    }
                } else if let Some(v) = other.strip_prefix("words-") {
                    if let Ok(n) = v.parse::<u32>() {
                        self.cfg.words = n;
                    }
                } else if let Some(v) = other.strip_prefix("quote-") {
                    self.cfg.quote_length = match v {
                        "all" => QuoteLength::All,
                        "short" => QuoteLength::Short,
                        "medium" => QuoteLength::Medium,
                        "long" => QuoteLength::Long,
                        "thicc" => QuoteLength::Thicc,
                        _ => QuoteLength::Medium,
                    };
                } else {
                    return false;
                }
            }
        }
        true
    }

    fn draw_test(&mut self, ui: &mut egui::Ui, body: Rect, now: Instant) {
        // config bar
        let bar = Rect::from_min_size(
            Pos2::new(body.left(), body.top() + 14.0),
            Vec2::new(body.width(), 36.0),
        );
        if let Some(id) = self.draw_config_bar(ui, bar) {
            if self.on_config_click(&id, now) {
                self.save_cfg();
                self.restart(now);
            }
            return;
        }

        let m = typing::metrics(ui, &self.cfg);
        let font_size = self.cfg.font_size;
        let block_h = m.block_height();
        // monkeytype: content column max-width 1024px (at this window size), 2rem gutters
        let width = (body.width() - 64.0).min(1024.0).max(200.0);
        let left = body.center().x - width / 2.0;

        let test_top = bar.bottom();
        let words_top = test_top + (body.bottom() - test_top - block_h) / 2.0;
        let words_rect = Rect::from_min_size(
            Pos2::new(left, words_top),
            Vec2::new(width, block_h),
        );

        // mini timer sits just above the first word line, same size as the words
        let stats_h = font_size;
        let stats_rect = Rect::from_min_size(
            Pos2::new(left + font_size * 0.25, words_top - 8.0 - stats_h),
            Vec2::new(width, stats_h),
        );

        typing::draw_stats_row(ui, stats_rect, &self.test, &self.cfg, &self.theme, now);
        typing::draw(ui, words_rect, &self.test, &self.cfg, &self.theme, &mut self.caret, now);

        // keytips (monkeytype footer): two centered rows with keycaps
        if self.cfg.show_key_tips {
            let mut y = body.bottom() - 84.0;
            for (key, action) in [("tab", "restart test"), ("esc", "stop test")] {
                let key_font = widgets::mono_font(11.0);
                let key_w = widgets::text_width(ui, key, &key_font) + 10.0;
                let text_font = widgets::ui_font(12.0);
                let text = format!("- {action}");
                let text_w = widgets::text_width(ui, &text, &text_font);
                let total = key_w + 6.0 + text_w;
                let x = body.center().x - total / 2.0;
                let key_rect = Rect::from_min_size(
                    Pos2::new(x, y),
                    Vec2::new(key_w, 18.0),
                );
                widgets::keycap(ui, key_rect, key, &self.theme, 11.0);
                ui.painter().text(
                    Pos2::new(x + key_w + 6.0, y + 9.0),
                    egui::Align2::LEFT_CENTER,
                    text,
                    text_font,
                    self.theme.sub,
                );
                y += 24.0;
            }
        }
    }

    fn draw_results(&mut self, ui: &mut egui::Ui, body: Rect) {
        let Some(result) = self.last_result.as_ref() else {
            self.screen = Screen::Test;
            return;
        };
        let actions = results::draw(ui, body, result, &self.theme);
        if actions.restart {
            let now = Instant::now();
            self.restart(now);
            self.screen = Screen::Test;
        } else if actions.repeat {
            let now = Instant::now();
            self.repeat(now);
            self.screen = Screen::Test;
        }
    }
}

fn save_shot(path: &str, image: &egui::ColorImage) {
    let [w, h] = image.size;
    let mut buf = Vec::with_capacity(w * h * 4);
    for px in &image.pixels {
        buf.extend_from_slice(&px.to_srgba_unmultiplied());
    }
    match image::save_buffer(path, &buf, w as u32, h as u32, image::ColorType::Rgba8) {
        Ok(()) => eprintln!("monkeytype-rs: screenshot saved to {path}"),
        Err(err) => eprintln!("monkeytype-rs: failed to save screenshot {path}: {err}"),
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();

        // debug/QA screenshot hook (see parse_shots)
        if self.shot_total > 0 {
            // keep the pass counter moving even when the current screen is idle
            ctx.request_repaint_after(Duration::from_millis(16));

            let pass = ctx.cumulative_pass_nr();
            if let Some(i) = self.shots.iter().position(|s| s.at <= pass) {
                let path = self.shots.remove(i).path;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                    egui::UserData::new(path),
                ));
            }
        }
        if self.shot_total > 0 {
            ctx.input_mut(|i| {
                let events = std::mem::take(&mut i.events);
                for e in events {
                    match e {
                        egui::Event::Screenshot { user_data, image, .. } => {
                            if let Some(path) =
                                user_data.data.as_ref().and_then(|d| d.downcast_ref::<String>())
                            {
                                save_shot(path, &image);
                                self.shot_saved += 1;
                            }
                            if self.shot_saved >= self.shot_total {
                                self.save_cfg();
                                self.save_history();
                                std::process::exit(0);
                            }
                        }
                        other => i.events.push(other),
                    }
                }
            });
        }

        if self.applied_style != self.theme.name {
            ctx.set_visuals(self.theme.visuals());
            self.applied_style = self.theme.name.clone();
        }

        if self.screen == Screen::Test && self.custom_editor.is_none() {
            self.handle_input(ctx, now);
        }
        self.handle_autotype(now);
        self.test.tick(now);

        if self.test.phase == Phase::Finished && self.screen == Screen::Test {
            let result = TestResult::from_test(&self.test, now);
            self.history.push(result.clone());
            if self.history.len() > 500 {
                let excess = self.history.len() - 500;
                self.history.drain(0..excess);
            }
            self.last_result = Some(result);
            self.save_history();
            self.screen = Screen::Results;
            self.caret.reset(now);
        }

        // keep animating the caret / timer
        if self.screen == Screen::Test && self.test.phase != Phase::Finished {
            ctx.request_repaint_after(Duration::from_millis(16));
        }

        let mut nav_target: Option<Screen> = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(self.theme.bg))
            .show(ctx, |ui| {
                let full = ui.available_rect_before_wrap();
                let body = widgets::nav_bar(
                    ui,
                    full,
                    self.screen,
                    &self.theme,
                    &mut |s| nav_target = Some(s),
                );
                match self.screen {
                    Screen::Test => self.draw_test(ui, body, now),
                    Screen::Results => self.draw_results(ui, body),
                    Screen::History => {
                        let rect = Rect::from_min_size(
                            Pos2::new(body.left() + 20.0, body.top() + 8.0),
                            Vec2::new(body.width() - 40.0, body.height() - 14.0),
                        );
                        history::draw(ui, rect, &self.history, &self.theme);
                    }
                    Screen::Settings => {
                        let rect = Rect::from_min_size(
                            Pos2::new(body.left() + 8.0, body.top() + 4.0),
                            Vec2::new(body.width() - 16.0, body.height() - 10.0),
                        );
                        let event = settings::draw(
                            ui,
                            rect,
                            &mut self.cfg,
                            &self.theme,
                            &self.themes,
                        );
                        match event {
                            Some(settings::Event::Theme(name)) => {
                                self.theme = self.themes.get(&name);
                                self.cfg.theme = name;
                                ctx.set_visuals(self.theme.visuals());
                                self.applied_style = self.theme.name.clone();
                                self.save_cfg();
                            }
                            Some(settings::Event::Reset) => {
                                self.cfg = Config::default();
                                self.theme = self.themes.get(&self.cfg.theme);
                                ctx.set_visuals(self.theme.visuals());
                                self.applied_style = self.theme.name.clone();
                                self.save_cfg();
                                let now = Instant::now();
                                self.restart(now);
                                self.screen = Screen::Test;
                            }
                            Some(settings::Event::ClearHistory) => {
                                self.history.clear();
                                self.last_result = None;
                                storage::clear("history.json");
                            }
                            None => {}
                        }
                    }
                }
                if matches!(self.screen, Screen::Test | Screen::Results)
                    && widgets::footer(ui, body, &self.theme)
                {
                    nav_target = Some(Screen::Settings);
                }
            });

        if let Some(mut text) = self.custom_editor.take() {
            let mut open = true;
            let mut apply = false;
            let mut cancel = false;
            egui::Window::new("custom text")
                .collapsible(false)
                .resizable(true)
                .open(&mut open)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .default_width(560.0)
                .show(ctx, |ui| {
                    ui.add_space(4.0);
                    let resp = ui.add(
                        egui::TextEdit::multiline(&mut text)
                            .desired_rows(10)
                            .desired_width(f32::INFINITY)
                            .hint_text("type or paste your custom text here..."),
                    );
                    resp.request_focus();
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("apply").clicked() {
                            apply = true;
                        }
                        if ui.button("cancel").clicked() {
                            cancel = true;
                        }
                    });
                });
            if apply {
                self.cfg.custom_text = text;
                self.save_cfg();
                self.restart(Instant::now());
            } else if !cancel && open {
                self.custom_editor = Some(text);
            }
        }

        if let Some(target) = nav_target {
            if target != self.screen {
                if target == Screen::Test && self.test.phase == Phase::Finished {
                    self.restart(Instant::now());
                }
                self.screen = target;
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_cfg();
        self.save_history();
    }
}
