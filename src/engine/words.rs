//! Word lists, quote book and text generation (punctuation / numbers modes).

use crate::config::QuoteLength;
use rand::{Rng, RngExt};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
pub struct Quote {
    pub text: String,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub length: usize,
}

#[derive(Deserialize)]
struct WordFile {
    words: Vec<String>,
}

fn words_for(language: &str) -> &'static [String] {
    static ENGLISH: OnceLock<Vec<String>> = OnceLock::new();
    static ENGLISH_1K: OnceLock<Vec<String>> = OnceLock::new();
    static ENGLISH_5K: OnceLock<Vec<String>> = OnceLock::new();

    let (cell, raw) = match language {
        "english_1k" => (&ENGLISH_1K, include_str!("../../assets/words/english_1k.json")),
        "english_5k" => (&ENGLISH_5K, include_str!("../../assets/words/english_5k.json")),
        _ => (&ENGLISH, include_str!("../../assets/words/english.json")),
    };
    cell.get_or_init(|| {
        serde_json::from_str::<WordFile>(raw)
            .map(|f| f.words)
            .unwrap_or_else(|_| vec!["the".into(), "and".into(), "you".into()])
    })
}

pub fn quotes() -> &'static Vec<Quote> {
    static QUOTES: OnceLock<Vec<Quote>> = OnceLock::new();
    QUOTES.get_or_init(|| {
        #[derive(Deserialize)]
        struct QuoteFile {
            quotes: Vec<Quote>,
        }
        serde_json::from_str::<QuoteFile>(include_str!("../../assets/quotes/english.json"))
            .map(|f| f.quotes)
            .unwrap_or_default()
    })
}

pub fn pick_quote(length: QuoteLength, rng: &mut impl Rng) -> Quote {
    let all = quotes();
    if all.is_empty() {
        return Quote {
            text: "you type the words and they turn green".into(),
            source: None,
            length: 39,
        };
    }
    let candidates: Vec<&Quote> = all
        .iter()
        .filter(|q| match length {
            QuoteLength::All => true,
            QuoteLength::Short => q.length > 0 && q.length <= 100,
            QuoteLength::Medium => (101..=300).contains(&q.length),
            QuoteLength::Long => (301..=600).contains(&q.length),
            QuoteLength::Thicc => q.length > 600,
        })
        .collect();
    if candidates.is_empty() {
        return all[rng.random_range(0..all.len())].clone();
    }
    candidates[rng.random_range(0..candidates.len())].clone()
}

#[derive(Clone, Debug)]
pub struct GenConfig {
    pub language: String,
    pub punctuation: bool,
    pub numbers: bool,
}

fn number_word(rng: &mut impl Rng) -> String {
    if rng.random_bool(0.2) {
        rng.random_range(100..10000).to_string()
    } else {
        rng.random_range(1..100).to_string()
    }
}

fn punctuate(mut w: String, rng: &mut impl Rng) -> String {
    if rng.random_bool(0.15) {
        let mut chars = w.chars();
        if let Some(first) = chars.next() {
            w = first.to_uppercase().collect::<String>() + chars.as_str();
        }
    }
    let trailing = match rng.random_range(0..100) {
        0..=7 => Some('.'),
        8..=12 => Some(','),
        13..=15 => Some(';'),
        16..=17 => Some(':'),
        18..=21 => Some('!'),
        22..=25 => Some('?'),
        26..=28 => Some('-'),
        _ => None,
    };
    if let Some(c) = trailing {
        w.push(c);
    }
    match rng.random_range(0..100) {
        0..=2 => format!("\"{w}\""),
        3..=4 => format!("'{w}'"),
        5..=6 => format!("({w})"),
        _ => w,
    }
}

/// Generate `count` words for the current test configuration.
pub fn generate_words(gconf: &GenConfig, count: usize, rng: &mut impl Rng) -> Vec<String> {
    let list = words_for(&gconf.language);
    let mut out = Vec::with_capacity(count);
    let mut last: Option<String> = None;
    for _ in 0..count {
        let base = loop {
            let candidate = list[rng.random_range(0..list.len())].clone();
            if Some(&candidate) != last.as_ref() || list.len() == 1 {
                break candidate;
            }
            last = Some(candidate.clone());
        };
        last = Some(base.clone());

        let word = if gconf.numbers && rng.random_bool(0.15) {
            number_word(rng)
        } else if gconf.punctuation {
            punctuate(base, rng)
        } else {
            base
        };
        out.push(word);
    }
    out
}
