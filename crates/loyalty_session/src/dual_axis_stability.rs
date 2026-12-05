//! Dual-axis stability reading: completion rate versus entropy.
//!
//! Low entropy is never read as success. A reading is a workflow indicator
//! only. It does not evaluate a worker, a team or management, and it does not
//! identify a cause. All thresholds are assumptions, not standards.

use crate::routine_entropy::{analyze, EntropyError, StatusCounts};

pub const COMPLETION_HIGH_DEFAULT: f64 = 0.70;
pub const ENTROPY_HIGH_ABOVE_DEFAULT: f64 = 0.40;
pub const UNKNOWN_REVIEW_DEFAULT: f64 = 0.20;
pub const BLOCKED_DOMINANT_DEFAULT: f64 = 0.50;

pub const INTERPRETATION_LIMIT: &str =
    "Workflow indicator only; not an evaluation of any worker, team, or manager, and not evidence of cause.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StabilityError {
    InvalidThreshold,
    CountOverflow,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thresholds {
    pub completion_high: f64,
    pub entropy_high_above: f64,
    pub unknown_review: f64,
    pub blocked_dominant: f64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            completion_high: COMPLETION_HIGH_DEFAULT,
            entropy_high_above: ENTROPY_HIGH_ABOVE_DEFAULT,
            unknown_review: UNKNOWN_REVIEW_DEFAULT,
            blocked_dominant: BLOCKED_DOMINANT_DEFAULT,
        }
    }
}

fn in_unit(x: f64) -> bool {
    x.is_finite() && x > 0.0 && x <= 1.0
}

impl Thresholds {
    pub fn validate(&self) -> Result<(), StabilityError> {
        if in_unit(self.completion_high)
            && in_unit(self.entropy_high_above)
            && in_unit(self.unknown_review)
            && in_unit(self.blocked_dominant)
        {
            Ok(())
        } else {
            Err(StabilityError::InvalidThreshold)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    High,
    Low,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quadrant {
    HighCompletionLowEntropy,
    LowCompletionLowEntropy,
    LowCompletionHighEntropy,
    HighCompletionHighEntropy,
}

pub fn describe(q: Quadrant) -> &'static str {
    match q {
        Quadrant::HighCompletionLowEntropy => "Routine outcomes are consistently completed.",
        Quadrant::LowCompletionLowEntropy => "Routine outcomes are consistently not completed or blocked.",
        Quadrant::LowCompletionHighEntropy => "Outcomes vary substantially across records and completion is low.",
        Quadrant::HighCompletionHighEntropy => "Completion is frequent but conditions or interruptions vary.",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    ZeroTasks,
    UnknownStatusShare,
    SmallSample,
    BlockedDominant,
    LowCompletionLowVariation,
    LowCompletionHighVariation,
    HighCompletionHighVariation,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub counts: StatusCounts,
    pub total: u64,
    pub completion_rate: Option<f64>,
    pub noncompletion_rate: Option<f64>,
    pub unknown_rate: Option<f64>,
    pub normalized_entropy: Option<f64>,
    pub completion_level: Level,
    pub entropy_level: Level,
    pub quadrant: Option<Quadrant>,
    pub review_required: bool,
    pub reasons: Vec<Reason>,
}

fn classify(counts: &StatusCounts, t: &Thresholds) -> Result<Reading, StabilityError> {
    let e = match analyze(counts) {
        Ok(e) => e,
        Err(EntropyError::ZeroTasks) => {
            return Ok(Reading {
                counts: *counts,
                total: 0,
                completion_rate: None,
                noncompletion_rate: None,
                unknown_rate: None,
                normalized_entropy: None,
                completion_level: Level::Unknown,
                entropy_level: Level::Unknown,
                quadrant: None,
                review_required: true,
                reasons: vec![Reason::ZeroTasks],
            });
        }
        Err(_) => return Err(StabilityError::CountOverflow),
    };

    let blocked_rate = e.probabilities[2];
    let unknown_heavy = e.unknown_rate >= t.unknown_review;
    let completion_level = if unknown_heavy {
        Level::Unknown
    } else if e.completion_rate >= t.completion_high {
        Level::High
    } else {
        Level::Low
    };
    let entropy_level = if e.normalized > t.entropy_high_above { Level::High } else { Level::Low };

    let quadrant = match (completion_level, entropy_level) {
        (Level::High, Level::Low) => Some(Quadrant::HighCompletionLowEntropy),
        (Level::Low, Level::Low) => Some(Quadrant::LowCompletionLowEntropy),
        (Level::Low, Level::High) => Some(Quadrant::LowCompletionHighEntropy),
        (Level::High, Level::High) => Some(Quadrant::HighCompletionHighEntropy),
        _ => None,
    };

    let mut reasons = Vec::new();
    if unknown_heavy {
        reasons.push(Reason::UnknownStatusShare);
    }
    match quadrant {
        Some(Quadrant::LowCompletionLowEntropy) => reasons.push(Reason::LowCompletionLowVariation),
        Some(Quadrant::LowCompletionHighEntropy) => reasons.push(Reason::LowCompletionHighVariation),
        Some(Quadrant::HighCompletionHighEntropy) => reasons.push(Reason::HighCompletionHighVariation),
        _ => {}
    }
    if blocked_rate >= t.blocked_dominant {
        reasons.push(Reason::BlockedDominant);
    }
    if e.small_n_warning {
        reasons.push(Reason::SmallSample);
    }

    Ok(Reading {
        counts: *counts,
        total: e.total,
        completion_rate: Some(e.completion_rate),
        noncompletion_rate: Some(e.noncompletion_rate),
        unknown_rate: Some(e.unknown_rate),
        normalized_entropy: Some(e.normalized),
        completion_level,
        entropy_level,
        quadrant,
        review_required: !reasons.is_empty(),
        reasons,
    })
}

pub fn read(counts: &StatusCounts) -> Result<Reading, StabilityError> {
    classify(counts, &Thresholds::default())
}

pub fn read_with(counts: &StatusCounts, t: &Thresholds) -> Result<Reading, StabilityError> {
    t.validate()?;
    classify(counts, t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(a: [u64; 5]) -> StatusCounts {
        StatusCounts { completed: a[0], deferred: a[1], blocked: a[2], interrupted: a[3], unknown: a[4] }
    }

    #[test]
    fn high_completion_low_entropy_needs_no_review() {
        let r = read(&c([90, 10, 0, 0, 0])).unwrap();
        assert_eq!(r.quadrant, Some(Quadrant::HighCompletionLowEntropy));
        assert!(!r.review_required && r.reasons.is_empty());
    }

    #[test]
    fn low_entropy_is_not_read_as_success() {
        let blocked = read(&c([0, 0, 100, 0, 0])).unwrap();
        assert_eq!(blocked.quadrant, Some(Quadrant::LowCompletionLowEntropy));
        assert!(blocked.review_required);
        assert!(blocked.reasons.contains(&Reason::LowCompletionLowVariation));
        assert!(blocked.reasons.contains(&Reason::BlockedDominant));

        let deferred = read(&c([0, 100, 0, 0, 0])).unwrap();
        assert_eq!(deferred.reasons, vec![Reason::LowCompletionLowVariation]);
        assert!(deferred.review_required);
    }

    #[test]
    fn low_completion_high_entropy_is_reviewed() {
        let r = read(&c([20, 25, 25, 30, 0])).unwrap();
        assert_eq!(r.quadrant, Some(Quadrant::LowCompletionHighEntropy));
        assert!(r.reasons.contains(&Reason::LowCompletionHighVariation));
        assert!(r.review_required);
    }

    #[test]
    fn high_completion_high_entropy_is_reviewed() {
        let r = read(&c([72, 10, 9, 9, 0])).unwrap();
        assert_eq!(r.quadrant, Some(Quadrant::HighCompletionHighEntropy));
        assert!(r.reasons.contains(&Reason::HighCompletionHighVariation));
        assert!(r.review_required);
    }

    #[test]
    fn completion_threshold_is_inclusive() {
        let r = read(&c([70, 10, 10, 10, 0])).unwrap();
        assert_eq!(r.completion_level, Level::High);
    }

    #[test]
    fn unknown_row_overrides_the_grid() {
        let r = read(&c([50, 0, 0, 0, 50])).unwrap();
        assert_eq!(r.completion_level, Level::Unknown);
        assert_eq!(r.quadrant, None);
        assert!(r.reasons.contains(&Reason::UnknownStatusShare) && r.review_required);

        let edge = read(&c([80, 0, 0, 0, 20])).unwrap();
        assert_eq!(edge.completion_level, Level::Unknown);
        let below = read(&c([90, 5, 0, 0, 5])).unwrap();
        assert_ne!(below.completion_level, Level::Unknown);
    }

    #[test]
    fn zero_tasks_is_unknown_and_reviewed() {
        let r = read(&c([0; 5])).unwrap();
        assert_eq!(r.reasons, vec![Reason::ZeroTasks]);
        assert!(r.review_required && r.completion_rate.is_none() && r.normalized_entropy.is_none());
        assert_eq!(r.total, 0);
    }

    #[test]
    fn small_sample_forces_review() {
        let r = read(&c([9, 1, 0, 0, 0])).unwrap();
        assert!(r.reasons.contains(&Reason::SmallSample) && r.review_required);
    }

    #[test]
    fn overflow_and_threshold_errors() {
        assert_eq!(read(&c([u64::MAX, 1, 0, 0, 0])), Err(StabilityError::CountOverflow));
        let bad = Thresholds { completion_high: 0.0, ..Thresholds::default() };
        assert_eq!(read_with(&c([90, 10, 0, 0, 0]), &bad), Err(StabilityError::InvalidThreshold));
        let nan = Thresholds { unknown_review: f64::NAN, ..Thresholds::default() };
        assert_eq!(nan.validate(), Err(StabilityError::InvalidThreshold));
    }

    #[test]
    fn raw_counts_always_travel_with_the_reading() {
        let counts = c([72, 10, 9, 9, 0]);
        assert_eq!(read(&counts).unwrap().counts, counts);
        assert!(INTERPRETATION_LIMIT.contains("not an evaluation"));
    }
}
