//! The typing test engine: input handling, timing, live stats and final results.

pub mod words;

use crate::config::{Mode, QuoteLength};
use rand::rngs::ThreadRng;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use words::GenConfig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Running,
    Finished,
}

#[derive(Clone, Debug)]
pub struct Word {
    pub text: String,
    pub typed: String,
}

impl Word {
    fn new(text: String) -> Self {
        Self {
            text,
            typed: String::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sample {
    pub t: f32,
    pub wpm: f32,
    pub raw: f32,
    pub acc: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CharStats {
    pub correct: usize,
    pub incorrect: usize,
    pub extra: usize,
    pub missed: usize,
}

impl CharStats {
    pub fn typed_total(&self) -> usize {
        self.correct + self.incorrect + self.extra
    }
}

#[derive(Clone, Debug)]
pub struct TestSpec {
    pub mode: Mode,
    pub time_limit: u32,
    pub words_count: u32,
    pub language: String,
    pub punctuation: bool,
    pub numbers: bool,
    pub quote_length: QuoteLength,
    pub custom_text: String,
}

impl TestSpec {
    fn gen_config(&self) -> GenConfig {
        GenConfig {
            language: self.language.clone(),
            punctuation: self.punctuation,
            numbers: self.numbers,
        }
    }

}

pub struct Test {
    pub spec: TestSpec,
    pub words: Vec<Word>,
    pub active: usize,
    pub phase: Phase,
    pub started: Option<Instant>,
    pub finished: Option<Instant>,
    pub samples: Vec<Sample>,
    pub quote_source: Option<String>,
    last_sample_secs: i64,
    char_times: VecDeque<Instant>,
    rng: ThreadRng,
}

pub struct LiveStats {
    pub wpm: f64,
    pub raw: f64,
    pub acc: f64,
    pub burst: f64,
}

impl Test {
    /// A fresh run over the same word list (monkeytype's "repeat test").
    pub fn repeat_of(test: &Test) -> Self {
        let mut next = Self::new(test.spec.clone());
        next.words = test
            .words
            .iter()
            .map(|w| Word::new(w.text.clone()))
            .collect();
        next.quote_source = test.quote_source.clone();
        next
    }

    pub fn new(spec: TestSpec) -> Self {
        let rng = rand::rng();
        let mut test = Self {
            words: Vec::new(),
            active: 0,
            phase: Phase::Idle,
            started: None,
            finished: None,
            samples: Vec::new(),
            quote_source: None,
            last_sample_secs: -1,
            char_times: VecDeque::new(),
            rng,
            spec,
        };

        if test.spec.mode == Mode::Quote {
            let quote = words::pick_quote(test.spec.quote_length, &mut test.rng);
            test.quote_source = quote.source.clone();
            test.words = quote
                .text
                .replace('\n', " ")
                .split_whitespace()
                .map(|w| Word::new(w.to_string()))
                .collect();
            if test.words.is_empty() {
                test.words.push(Word::new("quote".into()));
            }
        } else if test.spec.mode == Mode::Custom {
            let text = test.spec.custom_text.trim();
            if text.is_empty() {
                test.push_words(25);
            } else {
                test.words = text
                    .replace('\n', " ")
                    .split_whitespace()
                    .map(|w| Word::new(w.to_string()))
                    .collect();
            }
        } else {
            let initial = match test.spec.mode {
                Mode::Words => test.spec.words_count as usize,
                _ => 80,
            };
            test.push_words(initial);
        }
        test
    }

    fn push_words(&mut self, count: usize) {
        let gconf = self.spec.gen_config();
        for w in words::generate_words(&gconf, count, &mut self.rng) {
            self.words.push(Word::new(w));
        }
    }

    fn ensure_more(&mut self) {
        if matches!(self.spec.mode, Mode::Time | Mode::Zen)
            && self.words.len() - self.active.min(self.words.len()) < 60
        {
            self.push_words(60);
        }
    }

    pub fn elapsed(&self, now: Instant) -> f64 {
        match self.started {
            Some(start) => {
                let end = self.finished.unwrap_or(now);
                end.duration_since(start).as_secs_f64()
            }
            None => 0.0,
        }
    }

    /// Big timer text shown above the words (monkeytype's `getTimerText`).
    pub fn timer_text(&self, now: Instant) -> String {
        match self.spec.mode {
            Mode::Time => {
                let limit = self.spec.time_limit as f64;
                let remaining = (limit - self.elapsed(now)).max(0.0).ceil() as u32;
                if remaining >= 60 {
                    format!("{}:{:02}", remaining / 60, remaining % 60)
                } else {
                    remaining.to_string()
                }
            }
            Mode::Zen => self.active.to_string(),
            _ => {
                let total = if matches!(self.spec.mode, Mode::Quote | Mode::Custom) {
                    self.words.len()
                } else {
                    self.spec.words_count as usize
                };
                format!("{}/{}", self.active.min(total), total)
            }
        }
    }

    /// Characters typed in the last 3 seconds, expressed as wpm ("burst").
    pub fn burst(&self, now: Instant) -> f64 {
        let window = Duration::from_secs(3);
        let cutoff = now.checked_sub(window);
        let count = match cutoff {
            Some(c) => self.char_times.iter().filter(|t| **t >= c).count(),
            None => self.char_times.len(),
        };
        let secs = self.elapsed(now).min(3.0).max(0.5);
        count as f64 / 5.0 / (secs / 60.0)
    }

    pub fn input(&mut self, c: char, now: Instant) {
        if self.phase == Phase::Finished || c.is_control() {
            return;
        }
        if self.phase == Phase::Idle {
            self.phase = Phase::Running;
            self.started = Some(now);
            // the first chart point belongs to second 1, not to second 0
            // (a 0-second sample would produce an enormous wpm spike)
            self.last_sample_secs = 0;
        }
        self.ensure_more();
        self.char_times.push_back(now);

        if c == ' ' {
            let current = &self.words[self.active];
            if current.typed.is_empty() {
                return;
            }
            if self.active + 1 < self.words.len() {
                self.active += 1;
            } else {
                // pressed space past the final word
                self.finish(now);
            }
            return;
        }

        let at_last_word = self.active + 1 == self.words.len();
        let word = &mut self.words[self.active];
        word.typed.push(c);
        let complete = word.typed.chars().count() >= word.text.chars().count();
        if at_last_word
            && complete
            && matches!(self.spec.mode, Mode::Words | Mode::Quote | Mode::Custom)
        {
            self.finish(now);
        }
    }

    pub fn backspace(&mut self, whole_word: bool, now: Instant) {
        if self.phase == Phase::Finished {
            return;
        }
        let _ = now;
        if whole_word {
            self.words[self.active].typed.clear();
            return;
        }
        if self.words[self.active].typed.is_empty() {
            if self.active > 0 {
                // upstream clears the word we are leaving, then re-activates
                // the previous one with its already typed content
                self.words[self.active].typed.clear();
                self.active -= 1;
            }
        } else {
            self.words[self.active].typed.pop();
        }
    }

    pub fn tick(&mut self, now: Instant) {
        if self.phase != Phase::Running {
            return;
        }
        while let Some(front) = self.char_times.front() {
            if now.duration_since(*front) > Duration::from_secs(5) {
                self.char_times.pop_front();
            } else {
                break;
            }
        }

        let elapsed = self.elapsed(now);
        let secs = elapsed.floor() as i64;
        while self.last_sample_secs < secs {
            self.last_sample_secs += 1;
            let live = self.live_stats(now);
            self.samples.push(Sample {
                t: self.last_sample_secs as f32,
                wpm: live.wpm as f32,
                raw: live.raw as f32,
                acc: live.acc as f32,
            });
        }

        if self.spec.mode == Mode::Time && elapsed >= self.spec.time_limit as f64 {
            self.finish(now);
        }
    }

    pub fn finish(&mut self, now: Instant) {
        if self.phase == Phase::Finished {
            return;
        }
        self.phase = Phase::Finished;
        self.finished = Some(now);
        let elapsed = self.elapsed(now);
        if self.samples.last().map(|s| s.t) != Some(elapsed as f32) {
            let live = self.live_stats(now);
            self.samples.push(Sample {
                t: elapsed as f32,
                wpm: live.wpm as f32,
                raw: live.raw as f32,
                acc: live.acc as f32,
            });
        }
    }

    /// Char-by-char comparison of what was typed against the prompt.
    pub fn char_stats(&self) -> CharStats {
        let mut stats = CharStats::default();
        for (i, word) in self.words.iter().enumerate().take(self.active + 1) {
            if i > self.active {
                break;
            }
            let committed = i < self.active;
            let target: String = if committed {
                format!("{} ", word.text)
            } else {
                word.text.clone()
            };
            let typed: String = if committed {
                format!("{} ", word.typed)
            } else {
                word.typed.clone()
            };

            let target: Vec<char> = target.chars().collect();
            let typed: Vec<char> = typed.chars().collect();
            for (idx, t) in target.iter().enumerate() {
                match typed.get(idx) {
                    Some(p) if p == t => stats.correct += 1,
                    Some(_) => stats.incorrect += 1,
                    None => {
                        // only committed words (or words already left behind)
                        // contribute missed characters
                        if committed {
                            stats.missed += 1;
                        }
                    }
                }
            }
            for p in typed.iter().skip(target.len()) {
                let _ = p;
                stats.extra += 1;
            }
        }
        stats
    }

    pub fn live_stats(&self, now: Instant) -> LiveStats {
        let stats = self.char_stats();
        let mins = (self.elapsed(now) / 60.0).max(0.0001);
        let typed = stats.typed_total();
        LiveStats {
            wpm: stats.correct as f64 / 5.0 / mins,
            raw: typed as f64 / 5.0 / mins,
            acc: if typed == 0 {
                100.0
            } else {
                stats.correct as f64 / typed as f64 * 100.0
            },
            burst: self.burst(now),
        }
    }

    pub fn consistency(&self) -> f64 {
        let values: Vec<f64> = self.samples.iter().map(|s| s.raw as f64).collect();
        if values.len() < 2 {
            return 100.0;
        }
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        if mean <= 0.0 {
            return 100.0;
        }
        let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64;
        let cv = var.sqrt() / mean;
        (100.0 - cv * 100.0).clamp(0.0, 100.0)
    }

    /// Words with mistakes (used on the result screen).
    pub fn incorrect_words(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (i, word) in self.words.iter().enumerate().take(self.active + 1) {
            let committed = i < self.active;
            if !committed {
                break;
            }
            if word.typed != word.text {
                out.push(word.text.clone());
            }
        }
        out
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TestResult {
    pub wpm: f64,
    pub raw: f64,
    pub acc: f64,
    pub consistency: f64,
    pub correct: usize,
    pub incorrect: usize,
    pub extra: usize,
    pub missed: usize,
    pub seconds: f64,
    pub mode: String,
    pub mode_value: String,
    pub language: String,
    pub punctuation: bool,
    pub numbers: bool,
    pub quote_source: Option<String>,
    pub timestamp: u64,
    pub samples: Vec<Sample>,
    pub incorrect_words: Vec<String>,
}

impl TestResult {
    pub fn from_test(test: &Test, now: Instant) -> Self {
        let stats = test.char_stats();
        let seconds = test.elapsed(now);
        let mins = (seconds / 60.0).max(0.0001);
        let typed = stats.typed_total();
        let mode_value = match test.spec.mode {
            Mode::Time => test.spec.time_limit.to_string(),
            Mode::Words => test.spec.words_count.to_string(),
            Mode::Quote => test.spec.quote_length.label().to_string(),
            Mode::Zen | Mode::Custom => String::new(),
        };
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        Self {
            wpm: stats.correct as f64 / 5.0 / mins,
            raw: typed as f64 / 5.0 / mins,
            acc: if typed == 0 {
                100.0
            } else {
                stats.correct as f64 / typed as f64 * 100.0
            },
            consistency: test.consistency(),
            correct: stats.correct,
            incorrect: stats.incorrect,
            extra: stats.extra,
            missed: stats.missed,
            seconds,
            mode: test.spec.mode.label().to_string(),
            mode_value,
            language: test.spec.language.clone(),
            punctuation: test.spec.punctuation,
            numbers: test.spec.numbers,
            quote_source: test.quote_source.clone(),
            timestamp,
            samples: test.samples.clone(),
            incorrect_words: test.incorrect_words(),
        }
    }

}

