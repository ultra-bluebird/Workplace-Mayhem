//! Cleaning-depletion curve: R_t = R_0 - sum(use) + sum(restock), with bounds.
//!
//! Tracks supply only. It never implies misuse, approves a use, or gives
//! dilution, mixing, PPE or safety guidance. Unknown quantities are not imputed:
//! the point value stays unknown and logical bounds are carried instead. An event
//! in a different or unknown unit is treated as an unknown quantity, and no unit
//! conversion is invented. A negative balance is an input-review signal only.

use crate::evidence::{Evidence, EvidenceFractions, EvidenceTally};
use crate::label_verification::{LabelStatus, Observed, SdsStatus};

pub const RESTRICTED_FOLLOW_UP: &str = "request_label_sds_and_approved_procedure";
pub const MAX_EVENTS: usize = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnitType {
    FlOz,
    Ml,
    Wipes,
    Pairs,
    Each,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quantity {
    Known(u64),
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EventKind {
    RoutineFloorCleaning,
    RoutineRestroomCleaning,
    RoutineSurfaceCleaning,
    SpillCleanup,
    LeakCleanup,
    FoodServiceAreaCleanup,
    SupplyRestock,
    MopHeadReplacement,
    GloveUse,
    AbsorbentMaterialUse,
    UnknownKind,
    ChemicalMixing,
    UnverifiedDilution,
    HazardousSpillResponseWithoutProcedure,
    FuelSpillCleanup,
    UnknownChemicalCleanup,
}

impl EventKind {
    pub fn is_restock(self) -> bool {
        self == EventKind::SupplyRestock
    }

    pub fn is_restricted(self) -> bool {
        match self {
            EventKind::ChemicalMixing
            | EventKind::UnverifiedDilution
            | EventKind::HazardousSpillResponseWithoutProcedure
            | EventKind::FuelSpillCleanup
            | EventKind::UnknownChemicalCleanup => true,
            EventKind::RoutineFloorCleaning
            | EventKind::RoutineRestroomCleaning
            | EventKind::RoutineSurfaceCleaning
            | EventKind::SpillCleanup
            | EventKind::LeakCleanup
            | EventKind::FoodServiceAreaCleanup
            | EventKind::SupplyRestock
            | EventKind::MopHeadReplacement
            | EventKind::GloveUse
            | EventKind::AbsorbentMaterialUse
            | EventKind::UnknownKind => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resource {
    pub unit: UnitType,
    pub initial: Quantity,
    pub initial_source: Evidence,
    pub label: LabelStatus,
    pub sds: SdsStatus,
    pub resupply_threshold: Option<u64>,
}

/// Events are supplied in recorded order. No times are invented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub id: u32,
    pub kind: EventKind,
    /// Units used, or units added for a restock.
    pub quantity: Quantity,
    pub unit: UnitType,
    /// Optional stated upper limit on an unknown use, in resource units.
    pub use_cap: Option<u64>,
    pub label_supported_task: Observed,
    pub source: Evidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CdcError {
    TooManyEvents,
    SourceMismatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EventStatus {
    Recorded,
    BlockedPendingReview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResupplySignal {
    NoThreshold,
    NotTriggered,
    Possible,
    Certain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnitConsistency {
    Consistent,
    Mismatch,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub id: u32,
    pub status: EventStatus,
    /// Some only when every event so far had a trusted quantity.
    pub point: Option<i128>,
    pub lower: i128,
    /// None means unbounded above.
    pub upper: Option<i128>,
    pub quantity_trusted: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Curve {
    pub steps: Vec<Step>,
    pub final_point: Option<i128>,
    pub final_lower: i128,
    pub final_upper: Option<i128>,
    pub total_measured_use: u128,
    pub total_replenished: u128,
    pub unknown_use_event_count: usize,
    pub unknown_replenishment_count: usize,
    pub unit_untrusted_event_count: usize,
    pub blocked_event_count: usize,
    pub label_unsupported_event_count: usize,
    /// True when the arithmetic was impossible at some step (upper bound below zero).
    pub needs_input_review: bool,
    pub first_inconsistent_event: Option<u32>,
    pub resupply: ResupplySignal,
    pub unit_consistency: UnitConsistency,
    pub label: LabelStatus,
    pub sds: SdsStatus,
    pub inventory_only: bool,
    pub data_completeness: Option<f64>,
    pub evidence: EvidenceTally,
    pub evidence_fractions: EvidenceFractions,
}

fn source_ok(q: Quantity, s: Evidence) -> bool {
    matches!(q, Quantity::Known(_)) != s.is_unknown()
}

pub fn build(resource: &Resource, events: &[Event]) -> Result<Curve, CdcError> {
    if events.len() > MAX_EVENTS {
        return Err(CdcError::TooManyEvents);
    }
    if !source_ok(resource.initial, resource.initial_source) || events.iter().any(|e| !source_ok(e.quantity, e.source)) {
        return Err(CdcError::SourceMismatch);
    }

    let (mut lo, mut hi, mut exact) = match resource.initial {
        Quantity::Known(q) => (q as i128, Some(q as i128), true),
        Quantity::Unknown => (0i128, None, false),
    };
    let mut tally = EvidenceTally::default();
    tally.add(resource.initial_source);

    let (mut total_use, mut total_rep) = (0u128, 0u128);
    let (mut unknown_use, mut unknown_rep, mut untrusted, mut blocked, mut unsupported) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut trusted_count = 0usize;
    let (mut any_inconsistent, mut first_bad) = (false, None);
    let mut steps = Vec::with_capacity(events.len());

    for e in events {
        tally.add(e.source);
        let unit_ok = resource.unit != UnitType::Unknown && e.unit == resource.unit;
        if !unit_ok {
            untrusted += 1;
        }
        let trusted = match e.quantity {
            Quantity::Known(q) if unit_ok => Some(q),
            _ => None,
        };
        if trusted.is_some() {
            trusted_count += 1;
        }
        if e.label_supported_task == Observed::No {
            unsupported += 1;
        }
        let status = if e.kind.is_restricted() {
            blocked += 1;
            EventStatus::BlockedPendingReview
        } else {
            EventStatus::Recorded
        };

        if e.kind.is_restock() {
            match trusted {
                Some(q) => {
                    lo += q as i128;
                    hi = hi.map(|h| h + q as i128);
                    total_rep += q as u128;
                }
                None => {
                    unknown_rep += 1;
                    hi = None;
                    exact = false;
                }
            }
        } else {
            match trusted {
                Some(q) => {
                    lo -= q as i128;
                    hi = hi.map(|h| h - q as i128);
                    total_use += q as u128;
                }
                None => {
                    unknown_use += 1;
                    exact = false;
                    lo = match e.use_cap {
                        Some(c) => lo - c as i128,
                        None => lo.min(0),
                    };
                }
            }
        }

        if hi.is_some_and(|h| h < 0) {
            any_inconsistent = true;
            if first_bad.is_none() {
                first_bad = Some(e.id);
            }
        }
        steps.push(Step {
            id: e.id,
            status,
            point: if exact { Some(lo) } else { None },
            lower: lo,
            upper: hi,
            quantity_trusted: trusted.is_some(),
        });
    }

    let resupply = match resource.resupply_threshold {
        None => ResupplySignal::NoThreshold,
        Some(t) => {
            if hi.is_some_and(|h| h <= t as i128) {
                ResupplySignal::Certain
            } else if lo <= t as i128 {
                ResupplySignal::Possible
            } else {
                ResupplySignal::NotTriggered
            }
        }
    };

    let any_mismatch = resource.unit != UnitType::Unknown
        && events.iter().any(|e| e.unit != UnitType::Unknown && e.unit != resource.unit);
    let any_unknown_unit = resource.unit == UnitType::Unknown || events.iter().any(|e| e.unit == UnitType::Unknown);
    let unit_consistency = if any_mismatch {
        UnitConsistency::Mismatch
    } else if any_unknown_unit {
        UnitConsistency::Unknown
    } else {
        UnitConsistency::Consistent
    };

    Ok(Curve {
        steps,
        final_point: if exact { Some(lo) } else { None },
        final_lower: lo,
        final_upper: hi,
        total_measured_use: total_use,
        total_replenished: total_rep,
        unknown_use_event_count: unknown_use,
        unknown_replenishment_count: unknown_rep,
        unit_untrusted_event_count: untrusted,
        blocked_event_count: blocked,
        label_unsupported_event_count: unsupported,
        needs_input_review: any_inconsistent,
        first_inconsistent_event: first_bad,
        resupply,
        unit_consistency,
        label: resource.label,
        sds: resource.sds,
        inventory_only: resource.label != LabelStatus::Verified,
        data_completeness: if events.is_empty() { None } else { Some(trusted_count as f64 / events.len() as f64) },
        evidence: tally,
        evidence_fractions: tally.fractions(),
    })
}

/// Simulation only. Needs a known point value and zero unknown events.
/// A zero-use window gives None (not applicable), never infinity.
pub fn projected_days(curve: &Curve, window_days: u32) -> Option<f64> {
    let point = curve.final_point?;
    if point < 0 || window_days == 0 || curve.total_measured_use == 0 {
        return None;
    }
    if curve.unknown_use_event_count > 0 || curve.unknown_replenishment_count > 0 {
        return None;
    }
    Some(point as f64 * window_days as f64 / curve.total_measured_use as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn res(initial: Quantity) -> Resource {
        Resource {
            unit: UnitType::FlOz,
            initial,
            initial_source: if matches!(initial, Quantity::Known(_)) { Evidence::FieldMeasured } else { Evidence::Unknown },
            label: LabelStatus::Unverified,
            sds: SdsStatus::Unknown,
            resupply_threshold: None,
        }
    }

    fn ev(id: u32, kind: EventKind, q: Quantity) -> Event {
        Event {
            id,
            kind,
            quantity: q,
            unit: UnitType::FlOz,
            use_cap: None,
            label_supported_task: Observed::Unknown,
            source: if matches!(q, Quantity::Known(_)) { Evidence::FieldMeasured } else { Evidence::Unknown },
        }
    }

    fn used(id: u32, q: u64) -> Event {
        ev(id, EventKind::RoutineFloorCleaning, Quantity::Known(q))
    }

    fn restock(id: u32, q: u64) -> Event {
        ev(id, EventKind::SupplyRestock, Quantity::Known(q))
    }

    #[test]
    fn known_events_give_an_exact_curve() {
        let c = build(&res(Quantity::Known(100)), &[used(1, 30), restock(2, 50), used(3, 20)]).unwrap();
        let points: Vec<_> = c.steps.iter().map(|s| s.point).collect();
        assert_eq!(points, vec![Some(70), Some(120), Some(100)]);
        assert_eq!((c.final_point, c.final_lower, c.final_upper), (Some(100), 100, Some(100)));
        assert_eq!((c.total_measured_use, c.total_replenished), (50, 50));
        assert_eq!(c.data_completeness, Some(1.0));
        assert!(!c.needs_input_review && c.inventory_only);
        assert_eq!(c.unit_consistency, UnitConsistency::Consistent);
    }

    #[test]
    fn unknown_use_carries_bounds_not_a_point() {
        let events = [ev(1, EventKind::SpillCleanup, Quantity::Unknown), restock(2, 10)];
        let c = build(&res(Quantity::Known(100)), &events).unwrap();
        assert_eq!(c.steps[0].point, None);
        assert_eq!((c.steps[0].lower, c.steps[0].upper), (0, Some(100)));
        assert_eq!((c.final_lower, c.final_upper, c.final_point), (10, Some(110), None));
        assert_eq!(c.unknown_use_event_count, 1);
        assert_eq!(c.data_completeness, Some(0.5));

        let capped = Event { use_cap: Some(40), ..events[0] };
        let c2 = build(&res(Quantity::Known(100)), &[capped]).unwrap();
        assert_eq!((c2.final_lower, c2.final_upper), (60, Some(100)));
    }

    #[test]
    fn unknown_restock_and_unknown_initial_are_unbounded_above() {
        let c = build(&res(Quantity::Known(50)), &[ev(1, EventKind::SupplyRestock, Quantity::Unknown)]).unwrap();
        assert_eq!((c.final_lower, c.final_upper, c.unknown_replenishment_count), (50, None, 1));
        let c2 = build(&res(Quantity::Unknown), &[used(1, 5)]).unwrap();
        assert_eq!((c2.final_lower, c2.final_upper, c2.final_point), (-5, None, None));
        assert!(!c2.needs_input_review);
    }

    #[test]
    fn units_that_differ_or_are_unknown_are_not_converted() {
        let wrong = Event { unit: UnitType::Ml, ..used(1, 10) };
        let c = build(&res(Quantity::Known(100)), &[wrong]).unwrap();
        assert_eq!((c.final_point, c.unit_untrusted_event_count, c.total_measured_use), (None, 1, 0));
        assert_eq!(c.unit_consistency, UnitConsistency::Mismatch);

        let mut r = res(Quantity::Known(100));
        r.unit = UnitType::Unknown;
        let c2 = build(&r, &[Event { unit: UnitType::Unknown, ..used(1, 10) }]).unwrap();
        assert_eq!((c2.final_point, c2.unit_consistency), (None, UnitConsistency::Unknown));
    }

    #[test]
    fn impossible_arithmetic_is_flagged_for_input_review_only() {
        let c = build(&res(Quantity::Known(10)), &[used(7, 30)]).unwrap();
        assert_eq!(c.final_point, Some(-20));
        assert!(c.needs_input_review);
        assert_eq!(c.first_inconsistent_event, Some(7));
    }

    #[test]
    fn restricted_events_are_blocked_but_inventory_arithmetic_still_applies() {
        let c = build(&res(Quantity::Known(100)), &[ev(1, EventKind::UnverifiedDilution, Quantity::Known(10))]).unwrap();
        assert_eq!(c.steps[0].status, EventStatus::BlockedPendingReview);
        assert_eq!((c.blocked_event_count, c.final_point), (1, Some(90)));
        assert_eq!(RESTRICTED_FOLLOW_UP, "request_label_sds_and_approved_procedure");
        assert!(!EventKind::GloveUse.is_restricted() && EventKind::ChemicalMixing.is_restricted());
        let unsupported = Event { label_supported_task: Observed::No, ..used(2, 1) };
        assert_eq!(build(&res(Quantity::Known(5)), &[unsupported]).unwrap().label_unsupported_event_count, 1);
    }

    #[test]
    fn source_labels_must_match_values() {
        let bad_initial = Resource { initial_source: Evidence::Unknown, ..res(Quantity::Known(5)) };
        assert_eq!(build(&bad_initial, &[]), Err(CdcError::SourceMismatch));
        let bad_event = Event { source: Evidence::FieldMeasured, ..ev(1, EventKind::GloveUse, Quantity::Unknown) };
        assert_eq!(build(&res(Quantity::Known(5)), &[bad_event]), Err(CdcError::SourceMismatch));
    }

    #[test]
    fn resupply_signal_uses_bounds_honestly() {
        let with = |t| Resource { resupply_threshold: Some(t), ..res(Quantity::Known(100)) };
        assert_eq!(build(&with(50), &[used(1, 60)]).unwrap().resupply, ResupplySignal::Certain);
        assert_eq!(build(&with(50), &[used(1, 10)]).unwrap().resupply, ResupplySignal::NotTriggered);
        let unknown = ev(1, EventKind::SpillCleanup, Quantity::Unknown);
        assert_eq!(build(&with(50), &[unknown]).unwrap().resupply, ResupplySignal::Possible);
        assert_eq!(build(&res(Quantity::Known(1)), &[]).unwrap().resupply, ResupplySignal::NoThreshold);
    }

    #[test]
    fn projection_needs_known_data_and_nonzero_use() {
        let c = build(&res(Quantity::Known(100)), &[used(1, 20)]).unwrap();
        assert_eq!(projected_days(&c, 10), Some(40.0));
        assert_eq!(projected_days(&c, 0), None);
        let none = build(&res(Quantity::Known(100)), &[]).unwrap();
        assert_eq!(projected_days(&none, 10), None);
        let unknown = build(&res(Quantity::Known(100)), &[used(1, 5), ev(2, EventKind::GloveUse, Quantity::Unknown)]).unwrap();
        assert_eq!(projected_days(&unknown, 10), None);
    }

    #[test]
    fn size_limit_and_evidence_tally() {
        let many = vec![used(0, 0); MAX_EVENTS + 1];
        assert_eq!(build(&res(Quantity::Known(1)), &many), Err(CdcError::TooManyEvents));
        let c = build(&res(Quantity::Known(100)), &[used(1, 1), ev(2, EventKind::GloveUse, Quantity::Unknown)]).unwrap();
        assert_eq!((c.evidence.measured, c.evidence.unknown), (2, 1));
        assert_eq!(c.evidence_fractions.input_completeness, Some(2.0 / 3.0));
    }
}
