//! The arithmetic: the app's mastery update (`engine.rs`) and FSRS stability (`fsrs.rs`).
//! The numbers, including the rounding at each step, are the same as there.

use super::Params;
use crate::proto::Confidence;

const MIN_STABILITY: f64 = 0.1;
const MAX_STABILITY: f64 = 36500.0;
const FACTOR: f64 = 19.0 / 81.0;
const W: [f64; 19] = [
    0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192, 1.01925,
    1.9395, 0.11, 0.29605, 2.2698, 0.2315, 2.9898, 0.51655, 0.6621,
];
const AGAIN: u8 = 1;
const HARD: u8 = 2;
const GOOD: u8 = 3;
const EASY: u8 = 4;

pub fn round4(x: f64) -> f64 {
    (x * 10_000.0).round() / 10_000.0
}

pub fn update_mastery(params: &Params, before: f64, correct: bool, confidence: Confidence) -> f64 {
    let base = params.mastery_alpha;
    let alpha = match (correct, confidence) {
        (false, Confidence::High) => round4(f64::min(f64::max(base, 0.6), base * 1.6)),
        (false, Confidence::Low) => round4(base * 0.85),
        (true, Confidence::High) => round4(f64::min(f64::max(base, 0.55), base * 1.35)),
        (true, Confidence::Low) => round4(base * 0.55),
        _ => base,
    };
    let target = if correct { 1.0 } else { 0.0 };
    round4((before + alpha * (target - before)).clamp(0.0, 1.0))
}

/// Chance of remembering after `days`, for a memory of this stability.
pub fn recall(days: f64, stability: f64) -> f64 {
    (1.0 + FACTOR * days.max(0.0) / stability).powf(-0.5)
}

/// The days after which [`recall`] has dropped to `target`.
pub fn days_until(target: f64, stability: f64) -> f64 {
    (target.powi(-2) - 1.0) / FACTOR * stability
}

#[derive(Debug, Clone, Copy)]
pub struct Card {
    pub stability: f64,
    difficulty: f64,
}

fn rating(correct: bool, confidence: Confidence) -> u8 {
    match (correct, confidence) {
        (false, _) => AGAIN,
        (true, Confidence::Low) => HARD,
        (true, Confidence::High) => EASY,
        _ => GOOD,
    }
}

fn init_difficulty(rating: u8) -> f64 {
    (W[4] - (W[5] * f64::from(rating - 1)).exp() + 1.0).clamp(1.0, 10.0)
}

fn next_difficulty(d: f64, rating: u8) -> f64 {
    let delta = -W[6] * (f64::from(rating) - 3.0);
    let next = d + ((10.0 - d) * delta) / 9.0;
    (W[7] * init_difficulty(EASY) + (1.0 - W[7]) * next).clamp(1.0, 10.0)
}

fn short_term(stability: f64, rating: u8) -> f64 {
    let mut inc = (W[17] * (f64::from(rating) - 3.0 + W[18])).exp();
    if rating >= GOOD {
        inc = inc.max(1.0);
    }
    stability * inc
}

fn remembered(d: f64, stability: f64, r: f64, rating: u8) -> f64 {
    let hard = if rating == HARD { W[15] } else { 1.0 };
    let easy = if rating == EASY { W[16] } else { 1.0 };
    let inc = W[8].exp()
        * (11.0 - d)
        * stability.powf(-W[9])
        * (((1.0 - r) * W[10]).exp() - 1.0)
        * hard
        * easy;
    stability * (inc + 1.0)
}

fn forgotten(d: f64, stability: f64, r: f64) -> f64 {
    let min = stability / (W[17] * W[18]).exp();
    let next =
        W[11] * d.powf(-W[12]) * ((stability + 1.0).powf(W[13]) - 1.0) * ((1.0 - r) * W[14]).exp();
    next.min(stability).min(min)
}

fn card(stability: f64, difficulty: f64) -> Card {
    Card {
        stability: round4(stability.clamp(MIN_STABILITY, MAX_STABILITY)),
        difficulty: round4(difficulty),
    }
}

pub fn first_card(correct: bool, confidence: Confidence) -> Card {
    let rating = rating(correct, confidence);
    card(W[usize::from(rating - 1)], init_difficulty(rating))
}

/// One review, `days` after the card was last seen.
pub fn review(before: Card, days: f64, correct: bool, confidence: Confidence) -> Card {
    let rating = rating(correct, confidence);
    let (d, s) = (before.difficulty, before.stability);
    let stability = if days < 1.0 {
        short_term(s, rating)
    } else if rating == AGAIN {
        forgotten(d, s, recall(days, s))
    } else {
        remembered(d, s, recall(days, s), rating)
    };
    card(stability, next_difficulty(d, rating))
}

/// One spaced recall, as pace is fitted to it.
#[derive(Debug, Clone, Copy)]
pub struct Observation {
    pub days: f64,
    pub stability: f64,
    pub correct: bool,
}

/// The multiplier on stability that best explains the recalls, with a log-normal prior
/// around 1. Searched on a fixed grid, so that every host finds the same one.
pub fn fit_pace(params: &Params, seen: &[Observation]) -> f64 {
    const STEPS: i32 = 800;
    let score = |pace: f64| {
        let prior = -(pace.ln() / params.pace_sigma).powi(2) / 2.0;
        seen.iter().fold(prior, |sum, o| {
            // One surprise minutes after midnight must not outweigh everything else.
            let p = recall(o.days, o.stability * pace).clamp(0.01, 0.99);
            sum + if o.correct { p } else { 1.0 - p }.ln()
        })
    };
    let ratio = params.pace_max / params.pace_min;
    let mut best = (1.0, score(1.0));
    for i in 0..=STEPS {
        let pace = params.pace_min * ratio.powf(f64::from(i) / f64::from(STEPS));
        let value = score(pace);
        if value > best.1 {
            best = (pace, value);
        }
    }
    round4(best.0)
}
