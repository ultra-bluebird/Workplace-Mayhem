//! Shortfall model on a compact per-slice plan.
//!
//! Covers partial service overlap (permille share of covered service time that
//! tasks can also use), the exact timing identity, nested coarsening, and
//! relief-block coverage. Output is a simulation, not a measurement of anyone.
//! A shortfall is a signal for people to review. It is not a legal staffing
//! conclusion and not an optimization target. Unknown overlap is reported as a
//! band of bounds, never as an imputed value.
//!
//! Protected minutes stay with their own slice: a plan never nets one slice's
//! overcommit against another slice's surplus.

use crate::labor_accounting::Accounting;
use std::fmt;

pub const PERMILLE_MAX: u32 = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlicePlan {
    /// Role-minutes present after protected and other unavailable minutes.
    pub capacity: u64,
    /// Service coverage role-minutes required.
    pub service: u64,
    /// Task minutes fixed to this slice.
    pub fixed: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ModelError {
    NoSlices,
    InvalidOverlap,
    BandReversed,
    ZeroGroup,
    UnknownInput,
    TooLarge,
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            ModelError::NoSlices => "no slices supplied",
            ModelError::InvalidOverlap => "overlap must be between 0 and 1000 permille",
            ModelError::BandReversed => "band lower bound exceeds upper bound",
            ModelError::ZeroGroup => "group size must be at least 1",
            ModelError::UnknownInput => "a required input is unknown",
            ModelError::TooLarge => "a value exceeds the supported size",
        };
        write!(f, "{s}")
    }
}

impl std::error::Error for ModelError {}

fn u64_of(x: u128) -> Result<u64, ModelError> {
    u64::try_from(x).map_err(|_| ModelError::TooLarge)
}

fn check_overlap(theta: u32) -> Result<(), ModelError> {
    if theta > PERMILLE_MAX {
        Err(ModelError::InvalidOverlap)
    } else {
        Ok(())
    }
}

/// Plans from an accounting result. Any unknown slice input makes the whole conversion unknown.
pub fn plans_from(acc: &Accounting) -> Result<(Vec<SlicePlan>, u64), ModelError> {
    let mut plans = Vec::with_capacity(acc.slices.len());
    for s in &acc.slices {
        match (s.capacity_minutes, s.service_minutes) {
            (Some(c), Some(sv)) => plans.push(SlicePlan {
                capacity: c,
                service: sv,
                fixed: s.fixed_task_minutes,
            }),
            _ => return Err(ModelError::UnknownInput),
        }
    }
    if plans.is_empty() {
        return Err(ModelError::NoSlices);
    }
    Ok((plans, acc.flexible_demand_minutes))
}

/// Role-minutes that can serve a task and service coverage at the same time (floored).
pub fn overlap_bonus(p: &SlicePlan, theta_permille: u32) -> u64 {
    let covered = p.capacity.min(p.service);
    (theta_permille as u128 * covered as u128 / PERMILLE_MAX as u128) as u64
}

/// Minutes available to tasks: capacity beyond service, plus the overlap bonus.
pub fn task_capacity(p: &SlicePlan, theta_permille: u32) -> u64 {
    p.capacity.saturating_sub(p.service) + overlap_bonus(p, theta_permille)
}

pub fn task_capacities(plans: &[SlicePlan], theta_permille: u32) -> Result<Vec<u64>, ModelError> {
    if plans.is_empty() {
        return Err(ModelError::NoSlices);
    }
    check_overlap(theta_permille)?;
    Ok(plans.iter().map(|p| task_capacity(p, theta_permille)).collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Breakdown {
    pub theta_permille: u32,
    pub conflict: u64,
    pub deficit: u64,
    pub leftover: u64,
    pub flexible_deficit: u64,
    pub shortfall: u64,
    /// G = D - (sum of capacity + overlap bonus). Positive is a gap; negative is modeled slack.
    pub gap: i64,
    /// max(0, leftover - flexible demand): surplus that flexible work cannot absorb.
    pub stranded_surplus: u64,
    pub overlap_bonus: u64,
}

/// shortfall = conflict + fixed deficit + max(0, flexible - leftover) = gap + stranded_surplus.
pub fn evaluate(plans: &[SlicePlan], flexible: u64, theta_permille: u32) -> Result<Breakdown, ModelError> {
    if plans.is_empty() {
        return Err(ModelError::NoSlices);
    }
    check_overlap(theta_permille)?;
    let (mut conflict, mut deficit, mut leftover) = (0u128, 0u128, 0u128);
    let (mut cap_sum, mut demand_sum, mut bonus_sum) = (0u128, 0u128, 0u128);
    for p in plans {
        let bonus = overlap_bonus(p, theta_permille) as u128;
        let task_cap = task_capacity(p, theta_permille);
        conflict += p.service.saturating_sub(p.capacity) as u128;
        deficit += p.fixed.saturating_sub(task_cap) as u128;
        leftover += task_cap.saturating_sub(p.fixed) as u128;
        cap_sum += p.capacity as u128 + bonus;
        demand_sum += p.service as u128 + p.fixed as u128;
        bonus_sum += bonus;
    }
    let flex = flexible as u128;
    let flex_def = flex.saturating_sub(leftover);
    let stranded = leftover.saturating_sub(flex);
    let gap = (demand_sum + flex) as i128 - cap_sum as i128;
    Ok(Breakdown {
        theta_permille,
        conflict: u64_of(conflict)?,
        deficit: u64_of(deficit)?,
        leftover: u64_of(leftover)?,
        flexible_deficit: u64_of(flex_def)?,
        shortfall: u64_of(conflict + deficit + flex_def)?,
        gap: i64::try_from(gap).map_err(|_| ModelError::TooLarge)?,
        stranded_surplus: u64_of(stranded)?,
        overlap_bonus: u64_of(bonus_sum)?,
    })
}

/// Shortfall is non-increasing in overlap, so the low-overlap end gives the larger shortfall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Band {
    pub at_low_overlap: Breakdown,
    pub at_high_overlap: Breakdown,
}

pub fn shortfall_band(
    plans: &[SlicePlan],
    flexible: u64,
    low_permille: u32,
    high_permille: u32,
) -> Result<Band, ModelError> {
    if low_permille > high_permille {
        return Err(ModelError::BandReversed);
    }
    Ok(Band {
        at_low_overlap: evaluate(plans, flexible, low_permille)?,
        at_high_overlap: evaluate(plans, flexible, high_permille)?,
    })
}

/// Bounds for an undocumented overlap: 0 (exclusive coverage) to 1000 (full overlap).
/// These are bounds, not an estimate.
pub fn unknown_overlap_band(plans: &[SlicePlan], flexible: u64) -> Result<Band, ModelError> {
    shortfall_band(plans, flexible, 0, PERMILLE_MAX)
}

/// Merges consecutive groups of slices by summing. Fixed tasks widen to the merged slice.
pub fn coarsen(plans: &[SlicePlan], group: usize) -> Result<Vec<SlicePlan>, ModelError> {
    if group == 0 {
        return Err(ModelError::ZeroGroup);
    }
    plans
        .chunks(group)
        .map(|chunk| {
            let mut m = SlicePlan { capacity: 0, service: 0, fixed: 0 };
            for p in chunk {
                m.capacity = m.capacity.checked_add(p.capacity).ok_or(ModelError::TooLarge)?;
                m.service = m.service.checked_add(p.service).ok_or(ModelError::TooLarge)?;
                m.fixed = m.fixed.checked_add(p.fixed).ok_or(ModelError::TooLarge)?;
            }
            Ok(m)
        })
        .collect()
}

/// Shortfall at each grouping size. Group sizes that divide each other are nested,
/// and shortfall is then non-increasing as slices coarsen.
pub fn shortfall_by_grouping(
    plans: &[SlicePlan],
    flexible: u64,
    theta_permille: u32,
    groups: &[usize],
) -> Result<Vec<(usize, u64)>, ModelError> {
    groups
        .iter()
        .map(|g| {
            let merged = coarsen(plans, *g)?;
            Ok((*g, evaluate(&merged, flexible, theta_permille)?.shortfall))
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RolePresence {
    pub roles_present: u32,
    pub service_roles_required: u32,
}

/// Slices where `concurrent` simultaneous step-aways would leave service uncovered:
/// roles_present - concurrent < service_roles_required.
pub fn uncovered_stepaway_slices(block: &[RolePresence], concurrent: u32) -> Vec<usize> {
    block
        .iter()
        .enumerate()
        .filter(|(_, p)| p.roles_present.saturating_sub(concurrent) < p.service_roles_required)
        .map(|(i, _)| i)
        .collect()
}

/// Fewest extra roles per slice so no step-away leaves service uncovered:
/// max over the block of (required + concurrent - present), floored at 0.
pub fn min_extra_roles(block: &[RolePresence], concurrent: u32) -> u32 {
    block
        .iter()
        .map(|p| {
            p.service_roles_required
                .saturating_add(concurrent)
                .saturating_sub(p.roles_present)
        })
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence::Evidence;
    use crate::labor_accounting::{account, SliceInput, TaskDemand};
    use crate::safety_gate::{gate, GateOutcome, HazardStatus, Requirement, TaskRequest, UnknownHazardPolicy};

    fn plan(c: u64, s: u64, f: u64) -> SlicePlan {
        SlicePlan { capacity: c, service: s, fixed: f }
    }

    fn slice(minutes: u32, roles: Option<u32>, protected: Option<u32>, service: Option<u32>) -> SliceInput {
        let src = |o: Option<u32>| if o.is_some() { Evidence::ScenarioAssumption } else { Evidence::Unknown };
        SliceInput {
            minutes,
            roles_present: roles,
            roles_source: src(roles),
            protected_minutes: protected,
            protected_source: src(protected),
            other_unavailable_minutes: 0,
            service_roles_required: service,
            service_source: src(service),
        }
    }

    fn task(id: &str, minutes: u32, slice: Option<usize>) -> TaskDemand {
        let req = TaskRequest {
            category_id: id,
            minutes,
            source: Evidence::ScenarioAssumption,
            area_hazard: HazardStatus::Clear,
            unknown_hazard: UnknownHazardPolicy::FlagOnly,
            written_procedure: Requirement::NotRequired,
            qualified_review: Requirement::NotRequired,
        };
        match gate(&req) {
            GateOutcome::Allocatable(t) => TaskDemand::from_allocatable(&t, slice),
            _ => panic!("test task must be allocatable"),
        }
    }

    #[test]
    fn partial_overlap_is_correct_when_capacity_is_below_service() {
        let plans = [plan(10, 20, 0)];
        let exclusive = evaluate(&plans, 5, 0).unwrap();
        assert_eq!(exclusive.conflict, 10);
        assert_eq!(exclusive.flexible_deficit, 5);
        assert_eq!(exclusive.shortfall, 15);

        let half = evaluate(&plans, 5, 500).unwrap();
        assert_eq!(half.overlap_bonus, 5);
        assert_eq!(half.leftover, 5);
        assert_eq!(half.flexible_deficit, 0);
        assert_eq!(half.shortfall, 10);

        let full = evaluate(&plans, 10, 1000).unwrap();
        assert_eq!(full.overlap_bonus, 10);
        assert_eq!(full.shortfall, 10);
    }

    #[test]
    fn overlap_bonus_is_floored_and_bounded() {
        assert_eq!(overlap_bonus(&plan(3, 5, 0), 500), 1);
        assert_eq!(overlap_bonus(&plan(3, 5, 0), 0), 0);
        assert_eq!(overlap_bonus(&plan(3, 5, 0), 1000), 3);
        assert_eq!(overlap_bonus(&plan(u64::MAX, u64::MAX, 0), 1000), u64::MAX);
        assert_eq!(task_capacity(&plan(10, 4, 0), 500), 6 + 2);
    }

    #[test]
    fn invalid_overlap_and_empty_input_are_rejected() {
        assert_eq!(evaluate(&[plan(1, 1, 1)], 0, 1001), Err(ModelError::InvalidOverlap));
        assert_eq!(evaluate(&[], 0, 0), Err(ModelError::NoSlices));
        assert_eq!(task_capacities(&[], 0), Err(ModelError::NoSlices));
        assert_eq!(task_capacities(&[plan(1, 1, 1)], 1001), Err(ModelError::InvalidOverlap));
    }

    #[test]
    fn identity_overlap_monotonicity_and_coarsening_hold_on_a_grid() {
        let mut opts = Vec::new();
        for c in [0u64, 6, 10] {
            for s in [0u64, 6, 12] {
                for f in [0u64, 4, 12] {
                    opts.push(plan(c, s, f));
                }
            }
        }
        for a in &opts {
            for b in &opts {
                for c in &opts {
                    let plans = [*a, *b, *c];
                    for flex in [0u64, 7, 25] {
                        let mut previous: Option<u64> = None;
                        for theta in [0u32, 300, 1000] {
                            let r = evaluate(&plans, flex, theta).unwrap();
                            assert_eq!(r.shortfall as i128, r.gap as i128 + r.stranded_surplus as i128);
                            if let Some(p) = previous {
                                assert!(r.shortfall <= p, "shortfall rose as overlap rose");
                            }
                            previous = Some(r.shortfall);
                            let curve = shortfall_by_grouping(&plans, flex, theta, &[1, 2, 4]).unwrap();
                            assert_eq!(curve[0].1, r.shortfall);
                            assert!(curve[1].1 <= curve[0].1);
                            assert!(curve[2].1 <= curve[1].1);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn unknown_overlap_gives_bounds_in_the_right_order() {
        let plans = [plan(10, 20, 0), plan(10, 5, 3)];
        let band = unknown_overlap_band(&plans, 6).unwrap();
        assert_eq!(band.at_low_overlap.theta_permille, 0);
        assert_eq!(band.at_high_overlap.theta_permille, 1000);
        assert!(band.at_low_overlap.shortfall >= band.at_high_overlap.shortfall);
        assert_eq!(shortfall_band(&plans, 6, 600, 200), Err(ModelError::BandReversed));
        assert!(shortfall_band(&plans, 6, 200, 600).is_ok());
    }

    #[test]
    fn exclusive_model_matches_the_accounting_module() {
        for roles0 in [0u32, 1, 2] {
            for roles1 in [0u32, 1, 2] {
                for service0 in [0u32, 1, 2] {
                    for fixed0 in [0u32, 8, 20] {
                        for fixed1 in [0u32, 8, 20] {
                            for flex in [0u32, 9, 30] {
                                let slices = [
                                    slice(10, Some(roles0), Some(0), Some(service0)),
                                    slice(10, Some(roles1), Some(0), Some(0)),
                                ];
                                let mut tasks = Vec::new();
                                if fixed0 > 0 {
                                    tasks.push(task("cleaning", fixed0, Some(0)));
                                }
                                if fixed1 > 0 {
                                    tasks.push(task("signage_update", fixed1, Some(1)));
                                }
                                if flex > 0 {
                                    tasks.push(task("stocking", flex, None));
                                }
                                let acc = account(&slices, &tasks).unwrap();
                                let (plans, f) = plans_from(&acc).unwrap();
                                let r = evaluate(&plans, f, 0).unwrap();
                                assert_eq!(Some(r.shortfall), acc.shortfall_minutes);
                                assert_eq!(Some(r.gap), acc.gap_minutes);
                                assert_eq!(Some(r.conflict), acc.coverage_conflict_minutes);
                                assert_eq!(Some(r.flexible_deficit), acc.flexible_deficit_minutes);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn unknown_inputs_block_the_conversion() {
        let acc = account(&[slice(10, Some(2), None, Some(0))], &[task("cleaning", 5, None)]).unwrap();
        assert_eq!(plans_from(&acc), Err(ModelError::UnknownInput));
    }

    #[test]
    fn coarsening_sums_groups_and_guards_overflow() {
        let plans = [plan(1, 2, 3), plan(4, 5, 6), plan(7, 8, 9)];
        assert_eq!(coarsen(&plans, 2).unwrap(), vec![plan(5, 7, 9), plan(7, 8, 9)]);
        assert_eq!(coarsen(&plans, 3).unwrap(), vec![plan(12, 15, 18)]);
        assert_eq!(coarsen(&plans, 1).unwrap(), plans.to_vec());
        assert_eq!(coarsen(&plans, 0), Err(ModelError::ZeroGroup));
        let big = [plan(u64::MAX, 0, 0), plan(1, 0, 0)];
        assert_eq!(coarsen(&big, 2), Err(ModelError::TooLarge));
    }

    #[test]
    fn coarsening_hides_a_timing_shortfall() {
        let plans = [plan(10, 0, 15), plan(10, 0, 0)];
        let fine = evaluate(&plans, 0, 0).unwrap();
        assert_eq!(fine.shortfall, 5);
        assert_eq!(fine.gap, -5);
        let coarse = evaluate(&coarsen(&plans, 2).unwrap(), 0, 0).unwrap();
        assert_eq!(coarse.shortfall, 0);
    }

    #[test]
    fn relief_block_coverage() {
        let block = [
            RolePresence { roles_present: 2, service_roles_required: 1 },
            RolePresence { roles_present: 1, service_roles_required: 1 },
            RolePresence { roles_present: 3, service_roles_required: 1 },
        ];
        assert_eq!(uncovered_stepaway_slices(&block, 0), Vec::<usize>::new());
        assert_eq!(uncovered_stepaway_slices(&block, 1), vec![1]);
        assert_eq!(min_extra_roles(&block, 1), 1);
        assert_eq!(uncovered_stepaway_slices(&block, 2), vec![0, 1]);
        assert_eq!(min_extra_roles(&block, 2), 2);
        assert_eq!(min_extra_roles(&[], 3), 0);
    }

    #[test]
    fn extra_roles_are_exactly_the_minimum() {
        for r in 0..4u32 {
            for k in 0..4u32 {
                for m in 0..3u32 {
                    let block = [RolePresence { roles_present: r, service_roles_required: k }];
                    let extra = min_extra_roles(&block, m);
                    let covered = [RolePresence { roles_present: r + extra, service_roles_required: k }];
                    assert!(uncovered_stepaway_slices(&covered, m).is_empty());
                    if extra > 0 {
                        let short = [RolePresence { roles_present: r + extra - 1, service_roles_required: k }];
                        assert!(!uncovered_stepaway_slices(&short, m).is_empty());
                    }
                }
            }
        }
    }
}
