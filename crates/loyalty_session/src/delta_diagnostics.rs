//! Diagnostic taxonomy for a negative raw deferral difference.
//!
//! A negative difference is a signal about inputs or model design. It does
//! not show that added coverage is harmful or beneficial, and the module
//! never assigns fault to a person.

use crate::staffing_influence::DemandBand;

/// Minimum tasks due per coverage level before a difference is treated as
/// stable. Assumption, not a legal or statistical standard.
pub const SMALL_SAMPLE_DEFAULT: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cause {
    NonComparableBand,
    TaskCategoryMismatch,
    HazardGateActive,
    QueueRuleArtifact,
    SmallSample,
    UnknownStatusOverlap,
    IntervalIncludesZero,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    NotNegative,
    NegativeNeedsReview,
}

#[derive(Debug, Clone)]
pub struct DiagnosticInput<'a> {
    pub band_one: DemandBand,
    pub band_two: DemandBand,
    pub category_one: &'a str,
    pub category_two: &'a str,
    pub hazard_gate_one: bool,
    pub hazard_gate_two: bool,
    pub same_queue_rules: bool,
    pub tasks_due_one: u32,
    pub tasks_due_two: u32,
    pub unknown_one: u32,
    pub unknown_two: u32,
    pub raw_difference: f64,
    pub raw_interval: (f64, f64),
    pub small_sample_threshold: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnosis {
    pub status: Status,
    pub causes: Vec<Cause>,
    pub undetermined: bool,
    pub human_review_required: bool,
}

pub const INTERPRETATION_LIMIT: &str =
    "A negative raw difference is a model or input signal; it does not show that added coverage is harmful.";

pub fn diagnose(input: &DiagnosticInput) -> Diagnosis {
    let finite = input.raw_difference.is_finite()
        && input.raw_interval.0.is_finite()
        && input.raw_interval.1.is_finite();
    if !finite {
        return Diagnosis {
            status: Status::NegativeNeedsReview,
            causes: Vec::new(),
            undetermined: true,
            human_review_required: true,
        };
    }
    if input.raw_difference >= 0.0 {
        return Diagnosis {
            status: Status::NotNegative,
            causes: Vec::new(),
            undetermined: false,
            human_review_required: false,
        };
    }

    let mut causes = Vec::new();
    if input.band_one != input.band_two
        || input.band_one == DemandBand::Unknown
        || input.band_two == DemandBand::Unknown
    {
        causes.push(Cause::NonComparableBand);
    }
    if input.category_one != input.category_two {
        causes.push(Cause::TaskCategoryMismatch);
    }
    if input.hazard_gate_one || input.hazard_gate_two {
        causes.push(Cause::HazardGateActive);
    }
    if !input.same_queue_rules {
        causes.push(Cause::QueueRuleArtifact);
    }
    if input.tasks_due_one < input.small_sample_threshold
        || input.tasks_due_two < input.small_sample_threshold
    {
        causes.push(Cause::SmallSample);
    }
    if input.raw_interval.1 >= 0.0 {
        if input.unknown_one as u64 + input.unknown_two as u64 > 0 {
            causes.push(Cause::UnknownStatusOverlap);
        }
        causes.push(Cause::IntervalIncludesZero);
    }
    causes.sort();
    causes.dedup();
    let undetermined = causes.is_empty();
    Diagnosis {
        status: Status::NegativeNeedsReview,
        causes,
        undetermined,
        human_review_required: true,
    }
}

/// Synthetic fixtures with known causes. Not real workplace data.
pub fn synthetic_fixtures() -> Vec<(DiagnosticInput<'static>, Vec<Cause>)> {
    fn base() -> DiagnosticInput<'static> {
        DiagnosticInput {
            band_one: DemandBand::High,
            band_two: DemandBand::High,
            category_one: "stocking",
            category_two: "stocking",
            hazard_gate_one: false,
            hazard_gate_two: false,
            same_queue_rules: true,
            tasks_due_one: 50,
            tasks_due_two: 50,
            unknown_one: 0,
            unknown_two: 0,
            raw_difference: -0.2,
            raw_interval: (-0.3, -0.1),
            small_sample_threshold: SMALL_SAMPLE_DEFAULT,
        }
    }
    vec![
        (DiagnosticInput { band_two: DemandBand::Low, ..base() }, vec![Cause::NonComparableBand]),
        (DiagnosticInput { category_two: "cleaning", ..base() }, vec![Cause::TaskCategoryMismatch]),
        (DiagnosticInput { hazard_gate_one: true, ..base() }, vec![Cause::HazardGateActive]),
        (DiagnosticInput { same_queue_rules: false, ..base() }, vec![Cause::QueueRuleArtifact]),
        (DiagnosticInput { tasks_due_one: 4, ..base() }, vec![Cause::SmallSample]),
        (
            DiagnosticInput { raw_difference: -0.1, raw_interval: (-0.2, 0.05), unknown_one: 3, ..base() },
            vec![Cause::UnknownStatusOverlap, Cause::IntervalIncludesZero],
        ),
        (
            DiagnosticInput { raw_difference: -0.1, raw_interval: (-0.2, 0.05), ..base() },
            vec![Cause::IntervalIncludesZero],
        ),
        (
            DiagnosticInput { band_two: DemandBand::Low, hazard_gate_two: true, ..base() },
            vec![Cause::NonComparableBand, Cause::HazardGateActive],
        ),
        (base(), Vec::new()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixtures_return_their_known_causes() {
        for (input, expected) in synthetic_fixtures() {
            let d = diagnose(&input);
            assert_eq!(d.causes, expected);
            assert_eq!(d.status, Status::NegativeNeedsReview);
            assert!(d.human_review_required);
            assert_eq!(d.undetermined, expected.is_empty());
        }
    }

    #[test]
    fn non_negative_difference_needs_no_review() {
        let (mut input, _) = synthetic_fixtures().remove(0);
        input.raw_difference = 0.2;
        let d = diagnose(&input);
        assert_eq!(d.status, Status::NotNegative);
        assert!(d.causes.is_empty() && !d.human_review_required);
    }

    #[test]
    fn non_finite_input_is_undetermined_and_reviewed() {
        let (mut input, _) = synthetic_fixtures().remove(0);
        input.raw_difference = f64::NAN;
        let d = diagnose(&input);
        assert!(d.undetermined && d.human_review_required);
    }

    #[test]
    fn unknown_band_is_not_comparable() {
        let (mut input, _) = synthetic_fixtures().remove(8);
        input.band_one = DemandBand::Unknown;
        input.band_two = DemandBand::Unknown;
        assert_eq!(diagnose(&input).causes, vec![Cause::NonComparableBand]);
    }

    #[test]
    fn interpretation_limit_does_not_assign_harm_or_benefit() {
        assert!(INTERPRETATION_LIMIT.contains("does not show"));
    }
}
