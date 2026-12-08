//! User configuration — mirrors monkeytype's default config where sensible.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Time,
    Words,
    Quote,
    Zen,
    Custom,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Mode::Time => "time",
            Mode::Words => "words",
            Mode::Quote => "quote",
            Mode::Zen => "zen",
            Mode::Custom => "custom",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaretStyle {
    Line,
    Block,
    Underline,
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuoteLength {
    All,
    Short,
    Medium,
    Long,
    Thicc,
}

impl QuoteLength {
    pub fn label(self) -> &'static str {
        match self {
            QuoteLength::All => "all",
            QuoteLength::Short => "short",
            QuoteLength::Medium => "medium",
            QuoteLength::Long => "long",
            QuoteLength::Thicc => "thicc",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub theme: String,
    pub mode: Mode,
    pub time: u32,
    pub words: u32,
    pub quote_length: QuoteLength,
    pub language: String,
    pub punctuation: bool,
    pub numbers: bool,
    pub custom_text: String,

    // behaviour
    pub blind_mode: bool,
    pub quick_restart: bool,
    pub caret_style: CaretStyle,
    pub smooth_caret: bool,
    pub caret_blink: bool,
    pub smooth_line_scroll: bool,
    pub show_key_tips: bool,
    pub font_size: f32,
    pub show_live_speed: bool,
    pub show_live_acc: bool,
    pub show_live_burst: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "serika_dark".to_string(),
            mode: Mode::Time,
            time: 30,
            words: 50,
            quote_length: QuoteLength::Medium,
            language: "english".to_string(),
            punctuation: false,
            numbers: false,
            custom_text: String::new(),

            blind_mode: false,
            quick_restart: true,
            caret_style: CaretStyle::Line,
            smooth_caret: true,
            caret_blink: true,
            smooth_line_scroll: false,
            show_key_tips: true,
            font_size: 32.0,
            show_live_speed: false,
            show_live_acc: false,
            show_live_burst: false,
        }
    }
}

impl Config {
    pub fn time_options() -> [u32; 4] {
        [15, 30, 60, 120]
    }
    pub fn word_options() -> [u32; 4] {
        [10, 25, 50, 100]
    }
    pub fn languages() -> &'static [(&'static str, &'static str)] {
        &[
            ("english", "english"),
            ("english_1k", "english 1k"),
            ("english_5k", "english 5k"),
        ]
    }
}