/// Starting values to tune. They are not research results.
#[derive(Debug, Clone, PartialEq)]
pub struct Params {
    pub mastery_prior: f64,
    pub mastery_alpha: f64,

    pub strong_mastery: f64,
    pub strong_answers: usize,
    /// Recall below this is fading, and `expected_by` is when it gets there.
    pub strong_recall: f64,
    pub fading_mastery: f64,

    pub pace_min_recalls: usize,
    pub pace_min: f64,
    pub pace_max: f64,
    pub pace_sigma: f64,

    pub calibration_min: i32,
    pub overconfident_wrong: f64,
    pub underconfident_right: f64,

    /// First tries needed before shown fluency replaces the declared one.
    pub shown_min: usize,
    /// Only the latest first tries count, so that progress shows.
    pub shown_window: usize,
    /// Share of right answers from which fluency is some, working and fluent.
    pub shown_levels: [f64; 3],

    pub help_min: usize,
    pub help_right: f64,

    pub return_days: f64,
    pub return_recall: f64,
    pub weak_days: f64,

    pub dismiss_days: f64,
    pub minutes_lost: i32,
    pub minutes_never_settled: i32,
    pub minutes_weak: i32,
    pub minutes_faded: i32,

    pub nudge_min_uses: usize,
    pub nudge_taken: f64,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            mastery_prior: 0.3,
            mastery_alpha: 0.3,
            strong_mastery: 0.8,
            strong_answers: 3,
            strong_recall: 0.8,
            fading_mastery: 0.6,
            pace_min_recalls: 20,
            pace_min: 0.25,
            pace_max: 4.0,
            pace_sigma: 0.5,
            calibration_min: 5,
            overconfident_wrong: 0.4,
            underconfident_right: 0.75,
            shown_min: 6,
            shown_window: 12,
            shown_levels: [0.25, 0.5, 0.8],
            help_min: 3,
            help_right: 2.0 / 3.0,
            return_days: 30.0,
            return_recall: 0.6,
            weak_days: 14.0,
            dismiss_days: 30.0,
            minutes_lost: 5,
            minutes_never_settled: 4,
            minutes_weak: 3,
            minutes_faded: 2,
            nudge_min_uses: 5,
            nudge_taken: 0.2,
        }
    }
}
