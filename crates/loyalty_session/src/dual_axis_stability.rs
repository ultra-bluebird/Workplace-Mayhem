//! Dual-axis stability reading: completion versus variation among non-completed outcomes.
//!
//! Axis 1 is completion among known-status tasks. Axis 2 is the normalized
//! entropy of the non-completed statuses (deferred, blocked, interrupted),
//! which is independent of axis 1, so every cell of the grid is reachable.
//! Unknown is never entropy: it is reported as its own share. Low variation is
//! never read as success. A reading is a workflow indicator only. It does not
//! evaluate a worker, team or manager, and it does not identify a cause.
//! Thresholds are assumptions, not standards. Rate decisions use integer
//! cross-multiplication, not float division.

use crate::routine_entropy::{analyze, StatusCounts, SMALL_N_DEFAULT};
use std::fmt;

pub const COMPLETION_HIGH_PCT_DEFAULT: u32 = 70;
pub const VARIATION_HIGH_ABOVE_DEFAULT: f64 = 0.40;
pub const UNKNOWN_REVIEW_PCT_DEFAULT: u32 = 20;
pub const BLOCKED_DOMINANT_PCT_DEFAULT: u32 = 50;
/// Fewest non-completed tasks needed before variation is assessed (assumption).
pub const MIN_NONCOMPLETED_DEFAULT: u64 = 5;

pub const INTERPRETATION_LIMIT: &str =
    "Workflow indicator only; not an evaluation of any worker, team, or manager, and not evidence of cause.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StabilityError {
    InvalidThreshold,
    CountOverflow,
}

impl fmt::Display for StabilityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StabilityError::InvalidThreshold => write!(f, "invalid threshold configuration"),
            StabilityError::CountOverflow => write!(f, "status counts overflow"),
        }
    }
}

impl std::error::Error for StabilityError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thresholds {
    pub completion_high_pct: u32,
    pub variation_high_above: f64,
    pub unknown_review_pct: u32,
    pub blocked_dominant_pct: u32,
    pub min_noncompleted: u64,
    pub small_sample: u64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            completion_high_pct: COMPLETION_HIGH_PCT_DEFAULT,
            variation_high_above: VARIATION_HIGH_ABOVE_DEFAULT,
            unknown_review_pct: UNKNOWN_REVIEW_PCT_DEFAULT,
            blocked_dominant_pct: BLOCKED_DOMINANT_PCT_DEFAULT,
            min_noncompleted: MIN_NONCOMPLETED_DEFAULT,
            small_sample: SMALL_N_DEFAULT,
        }
    }
}

impl Thresholds {
    pub fn validate(&self) -> Result<(), StabilityError> {
        let pct_ok = |p: u32| (1..=100).contains(&p);
        let ok = pct_ok(self.completion_high_pct)
            && pct_ok(self.unknown_review_pct)
            && pct_ok(self.blocked_dominant_pct)
            && self.variation_high_above.is_finite()
            && self.variation_high_above > 0.0
            && self.variation_high_above < 1.0
            && self.min_noncompleted >= 1
            && self.small_sample >= 1;
        if ok { Ok(()) } else { Err(StabilityError::InvalidThreshold) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Level {
    High,
    Low,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Quadrant {
    HighCompletionLowVariation,
    LowCompletionLowVariation,
    LowCompletionHighVariation,
    HighCompletionHighVariation,
}

pub fn describe(q: Quadrant) -> &'static str {
    match q {
        Quadrant::HighCompletionLowVariation => {
            "Tasks are mostly completed, and any non-completed outcomes are concentrated in one status."
        }
        Quadrant::LowCompletionLowVariation => {
            "Tasks are mostly not completed, and the non-completed outcomes are concentrated in one status."
        }
        Quadrant::LowCompletionHighVariation => {
            "Tasks are mostly not completed, and non-completed outcomes vary across statuses."
        }
        Quadrant::HighCompletionHighVariation => {
            "Tasks are mostly completed, but non-completed outcomes vary across statuses."
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Reason {
    ZeroTasks,
    UnknownStatusShare,
    SmallSample,
    BlockedDominant,
    LowCompletionLowVariation,
    LowCompletionHighVariation,
    HighCompletionHighVariation,
    VariationNotAssessed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub counts: StatusCounts,
    pub total: u64,
    pub known_total: u64,
    pub noncompleted_total: u64,
    pub unknown_share: Option<f64>,
    pub completion_rate_known: Option<f64>,
    pub variation_normalized: Option<f64>,
    /// False when no task was non-completed, so variation does not apply.
    pub variation_defined: bool,
    /// Reference only. Includes unknown, so it mixes outcome variation with data quality.
    pub five_status_entropy: Option<f64>,
    pub completion_level: Level,
    pub variation_level: Level,
    pub quadrant: Option<Quadrant>,
    pub review_required: bool,
    pub reasons: Vec<Reason>,
}

fn binary_entropy(c: f64) -> f64 {
    if c == 0.0 || c == 1.0 {
        0.0
    } else {
        -c * c.log2() - (1.0 - c) * (1.0 - c).log2()
    }
}

/// Largest normalized five-status entropy attainable at completion rate `c`,
/// assuming four non-completed statuses: [h(c) + 2(1 - c)] / log2(5).
/// Documents why the earlier completion-by-entropy grid was not orthogonal.
pub fn max_normalized_entropy_at_completion(c: f64) -> Option<f64> {
    if !c.is_finite() || !(0.0..=1.0).contains(&c) {
        return None;
    }
    Some(((binary_entropy(c) + 2.0 * (1.0 - c)) / 5f64.log2()).clamp(0.0, 1.0))
}

fn variation_normalized(nc: [u64; 3]) -> Option<f64> {
    let n: u128 = nc.iter().map(|x| *x as u128).sum();
    if n == 0 {
        return None;
    }
    let bits: f64 = nc
        .iter()
        .filter(|x| **x > 0)
        .map(|x| {
            let p = *x as f64 / n as f64;
            -p * p.log2()
        })
        .sum();
    Some((bits / 3f64.log2()).clamp(0.0, 1.0))
}

/// Integer test of num/den >= pct/100, exact for any u64 inputs.
fn ratio_at_least(num: u64, den: u64, pct: u32) -> bool {
    den > 0 && (num as u128) * 100 >= (pct as u128) * (den as u128)
}

fn classify(counts: &StatusCounts, t: &Thresholds) -> Result<Reading, StabilityError> {
    let total = counts.total().map_err(|_| StabilityError::CountOverflow)?;
    if total == 0 {
        return Ok(Reading {
            counts: *counts,
            total: 0,
            known_total: 0,
            noncompleted_total: 0,
            unknown_share: None,
            completion_rate_known: None,
            variation_normalized: None,
            variation_defined: false,
            five_status_entropy: None,
            completion_level: Level::Unknown,
            variation_level: Level::Unknown,
            quadrant: None,
            review_required: true,
            reasons: vec![Reason::ZeroTasks],
        });
    }

    let known = total - counts.unknown;
    let nc = [counts.deferred, counts.blocked, counts.interrupted];
    let nc_total = counts.deferred + counts.blocked + counts.interrupted;

    let unknown_heavy = ratio_at_least(counts.unknown, total, t.unknown_review_pct);
    let completion_level = if unknown_heavy || known == 0 {
        Level::Unknown
    } else if ratio_at_least(counts.completed, known, t.completion_high_pct) {
        Level::High
    } else {
        Level::Low
    };

    let variation_value = variation_normalized(nc);
    let (variation_level, variation_defined) = if nc_total == 0 {
        (Level::Low, false)
    } else if nc_total < t.min_noncompleted {
        (Level::Unknown, true)
    } else if variation_value.is_some_and(|v| v > t.variation_high_above) {
        (Level::High, true)
    } else {
        (Level::Low, true)
    };

    let quadrant = match (completion_level, variation_level) {
        (Level::High, Level::Low) => Some(Quadrant::HighCompletionLowVariation),
        (Level::Low, Level::Low) => Some(Quadrant::LowCompletionLowVariation),
        (Level::Low, Level::High) => Some(Quadrant::LowCompletionHighVariation),
        (Level::High, Level::High) => Some(Quadrant::HighCompletionHighVariation),
        _ => None,
    };

    let mut reasons = Vec::new();
    if unknown_heavy {
        reasons.push(Reason::UnknownStatusShare);
    }
    match quadrant {
        Some(Quadrant::LowCompletionLowVariation) => reasons.push(Reason::LowCompletionLowVariation),
        Some(Quadrant::LowCompletionHighVariation) => reasons.push(Reason::LowCompletionHighVariation),
        Some(Quadrant::HighCompletionHighVariation) => reasons.push(Reason::HighCompletionHighVariation),
        _ => {}
    }
    if completion_level == Level::Low && variation_level == Level::Unknown {
        reasons.push(Reason::VariationNotAssessed);
    }
    if ratio_at_least(counts.blocked, total, t.blocked_dominant_pct) {
        reasons.push(Reason::BlockedDominant);
    }
    if total < t.small_sample {
        reasons.push(Reason::SmallSample);
    }

    Ok(Reading {
        counts: *counts,
        total,
        known_total: known,
        noncompleted_total: nc_total,
        unknown_share: Some(counts.unknown as f64 / total as f64),
        completion_rate_known: if known > 0 { Some(counts.completed as f64 / known as f64) } else { None },
        variation_normalized: variation_value,
        variation_defined,
        five_status_entropy: analyze(counts).ok().map(|e| e.normalized),
        completion_level,
        variation_level,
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

    fn cnt(a: [u64; 5]) -> StatusCounts {
        StatusCounts { completed: a[0], deferred: a[1], blocked: a[2], interrupted: a[3], unknown: a[4] }
    }

    #[test]
    fn old_grid_was_not_orthogonal() {
        let at = |c: f64| max_normalized_entropy_at_completion(c).unwrap();
        assert!((at(0.90) - 0.288).abs() < 0.002);
        assert!(at(0.85) < 0.40);
        assert!(at(0.84) > 0.40);
        assert_eq!(at(1.0), 0.0);
        assert_eq!(max_normalized_entropy_at_completion(f64::NAN), None);
        assert_eq!(max_normalized_entropy_at_completion(1.1), None);
        assert_eq!(max_normalized_entropy_at_completion(-0.1), None);
    }

    #[test]
    fn every_cell_is_reachable_at_ninety_percent_completion() {
        let low = read(&cnt([90, 10, 0, 0, 0])).unwrap();
        assert_eq!(low.quadrant, Some(Quadrant::HighCompletionLowVariation));
        assert!(!low.review_required && low.reasons.is_empty());

        let high = read(&cnt([90, 4, 3, 3, 0])).unwrap();
        assert_eq!(high.quadrant, Some(Quadrant::HighCompletionHighVariation));
        assert!(high.review_required);
        assert!(high.reasons.contains(&Reason::HighCompletionHighVariation));
    }

    #[test]
    fn low_variation_is_not_read_as_success() {
        let blocked = read(&cnt([0, 0, 100, 0, 0])).unwrap();
        assert_eq!(blocked.quadrant, Some(Quadrant::LowCompletionLowVariation));
        assert!(blocked.review_required);
        assert!(blocked.reasons.contains(&Reason::LowCompletionLowVariation));
        assert!(blocked.reasons.contains(&Reason::BlockedDominant));

        let deferred = read(&cnt([0, 100, 0, 0, 0])).unwrap();
        assert_eq!(deferred.reasons, vec![Reason::LowCompletionLowVariation]);
    }

    #[test]
    fn low_completion_high_variation_is_reviewed() {
        let r = read(&cnt([20, 30, 25, 25, 0])).unwrap();
        assert_eq!(r.quadrant, Some(Quadrant::LowCompletionHighVariation));
        assert!(r.reasons.contains(&Reason::LowCompletionHighVariation) && r.review_required);
    }

    #[test]
    fn completion_boundary_is_exact_with_integers() {
        assert_eq!(read(&cnt([70, 10, 10, 10, 0])).unwrap().completion_level, Level::High);
        assert_eq!(read(&cnt([69, 11, 10, 10, 0])).unwrap().completion_level, Level::Low);
    }

    #[test]
    fn unknown_boundary_is_exact_and_excluded_from_variation() {
        assert_eq!(read(&cnt([80, 0, 0, 0, 20])).unwrap().completion_level, Level::Unknown);
        let below = read(&cnt([81, 0, 0, 0, 19])).unwrap();
        assert_eq!(below.completion_level, Level::High);
        assert_eq!(below.quadrant, Some(Quadrant::HighCompletionLowVariation));
        assert!(!below.variation_defined && below.variation_normalized.is_none());

        let a = read(&cnt([20, 30, 25, 25, 0])).unwrap();
        let b = read(&cnt([20, 30, 25, 25, 50])).unwrap();
        assert_eq!(a.variation_normalized, b.variation_normalized);
        assert_eq!(b.completion_level, Level::Unknown);
        assert_eq!(b.quadrant, None);
        assert!(b.reasons.contains(&Reason::UnknownStatusShare) && b.review_required);
        assert!(b.unknown_share.unwrap() > 0.3);
    }

    #[test]
    fn few_noncompleted_tasks_are_not_assessed() {
        let high = read(&cnt([96, 2, 1, 1, 0])).unwrap();
        assert_eq!(high.variation_level, Level::Unknown);
        assert_eq!(high.quadrant, None);
        assert!(!high.review_required);

        let low = read(&cnt([1, 3, 1, 0, 0])).unwrap();
        assert!(low.reasons.contains(&Reason::VariationNotAssessed));
        assert!(low.reasons.contains(&Reason::SmallSample));
        assert!(low.review_required);
    }

    #[test]
    fn zero_tasks_is_unknown_and_reviewed() {
        let r = read(&cnt([0; 5])).unwrap();
        assert_eq!(r.reasons, vec![Reason::ZeroTasks]);
        assert!(r.review_required && r.completion_rate_known.is_none() && r.five_status_entropy.is_none());
        assert_eq!(r.total, 0);
    }

    #[test]
    fn threshold_relationships_are_validated() {
        let d = Thresholds::default();
        assert_eq!(d.validate(), Ok(()));
        let bad = [
            Thresholds { variation_high_above: 1.0, ..d },
            Thresholds { variation_high_above: 0.0, ..d },
            Thresholds { variation_high_above: f64::NAN, ..d },
            Thresholds { completion_high_pct: 0, ..d },
            Thresholds { completion_high_pct: 101, ..d },
            Thresholds { unknown_review_pct: 0, ..d },
            Thresholds { blocked_dominant_pct: 101, ..d },
            Thresholds { min_noncompleted: 0, ..d },
            Thresholds { small_sample: 0, ..d },
        ];
        for t in bad {
            assert_eq!(read_with(&cnt([90, 10, 0, 0, 0]), &t), Err(StabilityError::InvalidThreshold));
        }
    }

    #[test]
    fn large_counts_do_not_overflow_the_ratio_math() {
        let big = StatusCounts {
            completed: u64::MAX / 2,
            deferred: u64::MAX / 4,
            blocked: 0,
            interrupted: 0,
            unknown: 0,
        };
        let r = read(&big).unwrap();
        assert_eq!(r.completion_level, Level::Low);
        assert_eq!(r.quadrant, Some(Quadrant::LowCompletionLowVariation));
        assert_eq!(read(&cnt([u64::MAX, 1, 0, 0, 0])), Err(StabilityError::CountOverflow));
    }

    #[test]
    fn invariants_hold_on_a_small_exhaustive_grid() {
        for p0 in 0..=4u64 {
            for p1 in 0..=4u64 {
                for p2 in 0..=4u64 {
                    for p3 in 0..=4u64 {
                        for p4 in 0..=4u64 {
                            let counts = cnt([p0, p1, p2, p3, p4]);
                            let r = read(&counts).unwrap();
                            assert_eq!(r.review_required, !r.reasons.is_empty());
                            assert_eq!(r.counts, counts);
                            assert_eq!(r.total, p0 + p1 + p2 + p3 + p4);
                            assert_eq!(r.known_total + counts.unknown, r.total);
                            for v in [r.variation_normalized, r.completion_rate_known, r.unknown_share]
                                .into_iter()
                                .flatten()
                            {
                                assert!((0.0..=1.0).contains(&v));
                            }
                            if r.quadrant.is_some() {
                                assert!(r.completion_level != Level::Unknown);
                                assert!(r.variation_level != Level::Unknown);
                            }
                            if r.total > 0 {
                                assert!(!r.reasons.contains(&Reason::ZeroTasks));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn describe_and_limit_text_are_present() {
        assert!(describe(Quadrant::LowCompletionLowVariation).contains("not completed"));
        assert!(INTERPRETATION_LIMIT.contains("not an evaluation"));
    }
}
