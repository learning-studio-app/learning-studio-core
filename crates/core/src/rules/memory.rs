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

/// Steps of the pace grid between `pace_min` and `pace_max`, and of the first, coarse pass.
const STEPS: usize = 800;
const COARSE: usize = 32;

/// The log posterior of a pace, and what bounds how far it can rise between two paces.
struct Posterior<'a> {
    params: &'a Params,
    /// `FACTOR * days / stability` and the outcome of each recall.
    seen: Vec<(f64, bool)>,
    /// The log paces at which a recall's clamp makes a downward kink, sorted.
    kinks: Vec<f64>,
    /// No second derivative in the log pace is below minus this, kinks aside.
    bend: f64,
}

// One surprise minutes after midnight must not outweigh everything else.
const LEAST: f64 = 0.01;
const MOST: f64 = 0.99;

impl<'a> Posterior<'a> {
    fn new(params: &'a Params, observations: &[Observation]) -> Self {
        let seen: Vec<(f64, bool)> = observations
            .iter()
            .map(|o| (FACTOR * o.days.max(0.0) / o.stability, o.correct))
            .collect();
        let mut kinks: Vec<f64> = seen
            .iter()
            .map(|&(c, correct)| {
                // A right answer bends down where recall reaches the upper clamp, a wrong
                // one where it reaches the lower.
                let p: f64 = if correct { MOST } else { LEAST };
                (c / (p.powi(-2) - 1.0)).ln()
            })
            .collect();
        kinks.sort_by(f64::total_cmp);
        // The largest curvature of ln p is 1/8, and of ln(1 - p) under 0.22.
        let bend = seen.iter().fold(params.pace_sigma.powi(-2), |sum, o| {
            sum + if o.1 { 0.125 } else { 0.22 }
        });
        Posterior {
            params,
            seen,
            kinks,
            bend,
        }
    }

    fn score(&self, pace: f64) -> f64 {
        let prior = -(pace.ln() / self.params.pace_sigma).powi(2) / 2.0;
        self.seen.iter().fold(prior, |sum, &(c, correct)| {
            let p = (1.0 + c / pace).sqrt().recip().clamp(LEAST, MOST);
            sum + if correct { p } else { 1.0 - p }.ln()
        })
    }

    /// The most the score can be between two log paces, given it at both.
    fn ceiling(&self, (from, at_from): (f64, f64), (to, at_to): (f64, f64)) -> f64 {
        let width = to - from;
        let below = |x: f64| self.kinks.partition_point(|&k| k < x);
        // Each kink changes the slope by less than 0.01.
        let kinks = (below(to) - below(from)) as f64 * 0.01;
        at_from.max(at_to) + self.bend * width * width / 8.0 + kinks * width / 4.0
    }
}

fn pace_at(params: &Params, i: usize) -> f64 {
    let ratio = params.pace_max / params.pace_min;
    params.pace_min * ratio.powf(i as f64 / STEPS as f64)
}

/// The multiplier on stability that best explains the recalls, with a log-normal prior
/// around 1: the best point of a fixed grid, so that every host finds the same one.
///
/// The posterior can have several peaks, so rather than climbing one, stretches of the grid
/// are halved until their [`Posterior::ceiling`] shows they can't hold the best point.
pub fn fit_pace(params: &Params, seen: &[Observation]) -> f64 {
    let posterior = Posterior::new(params, seen);
    // A point is its index, log pace and score.
    let point = |i: usize| {
        let pace = pace_at(params, i);
        (i, pace.ln(), posterior.score(pace))
    };
    let coarse: Vec<_> = (0..=STEPS).step_by(COARSE).map(point).collect();

    // Ties go to 1, then to the lowest pace.
    let mut best = (1.0, posterior.score(1.0), 0);
    let mut take = |(i, _, score): (usize, f64, f64)| {
        if score > best.1 || score == best.1 && best.0 != 1.0 && i < best.2 {
            best = (pace_at(params, i), score, i);
        }
        best.1
    };
    let mut top = f64::NEG_INFINITY;
    for &p in &coarse {
        top = take(p);
    }
    let mut open: Vec<_> = coarse.windows(2).map(|w| (w[0], w[1])).collect();
    // The most promising stretch last, to be halved first.
    open.sort_by(|a, b| a.0.2.max(a.1.2).total_cmp(&b.0.2.max(b.1.2)));
    while let Some((from, to)) = open.pop() {
        // The margin covers rounding in the sums.
        let ceiling = posterior.ceiling((from.1, from.2), (to.1, to.2));
        if to.0 - from.0 < 2 || ceiling < top - 1e-6 {
            continue;
        }
        let middle = point((from.0 + to.0) / 2);
        top = take(middle);
        open.push((from, middle));
        open.push((middle, to));
    }
    round4(best.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the search must agree with: every point of the grid, one by one.
    fn full_grid(params: &Params, seen: &[Observation]) -> f64 {
        let posterior = Posterior::new(params, seen);
        let mut best = (1.0, posterior.score(1.0));
        for i in 0..=STEPS {
            let value = posterior.score(pace_at(params, i));
            if value > best.1 {
                best = (pace_at(params, i), value);
            }
        }
        round4(best.0)
    }

    #[test]
    fn the_search_finds_the_best_point_of_the_grid() {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        // Uniform in 0..1, from a fixed seed.
        let mut random = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1_u64 << 53) as f64
        };
        let params = Params::default();
        for history in 0..400 {
            let n = 1 + (random() * random() * 600.0) as usize;
            // Some histories hold two kinds of memory, which can give two peaks, and
            // some are all right or all wrong.
            let share = [random(), 0.0, 1.0][usize::from(history % 10 == 0) * (history % 3)];
            let apart = if history % 2 == 0 { 8.0 } else { 0.5 };
            let seen: Vec<Observation> = (0..n)
                .map(|_| {
                    let late = random() < 0.5;
                    let stability = 0.1 + random() * random() * 300.0;
                    let ratio = (random() * 2.0 - 1.0 + if late { apart } else { -apart }).exp();
                    let surprise = random() < share;
                    Observation {
                        days: stability * ratio,
                        stability,
                        correct: late == surprise,
                    }
                })
                .collect();
            let (found, best) = (fit_pace(&params, &seen), full_grid(&params, &seen));
            assert_eq!(found, best, "history {history}");
        }
    }
}
