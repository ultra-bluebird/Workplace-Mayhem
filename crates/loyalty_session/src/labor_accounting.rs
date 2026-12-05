//! Labor-minute accounting over time slices, without double counting.
//!
//! Rule: one role-minute serves one duty. Customer-service coverage is a
//! requirement on a slice, not a task, and it consumes role-minutes
//! exclusively (assumption). Protected minutes and other unavailable minutes
//! are never capacity. Unknown inputs stay unknown and never default to zero.
//! Tasks enter only through the safety gate. Output is a simulation: a
//! feasible-time estimate, not a legal staffing conclusion, and a shortfall is
//! a signal for people to review, never an optimization target.

use crate::break_protection::Evidence;
use crate::safety_gate::{AllocatableTask, Duty};
use std::fmt;

pub const MAX_SLICES: usize = 1440;
pub const MAX_TASKS: usize = 10_000;
pub const MAX_SLICE_MINUTES: u32 = 1440;
pub const MAX_ROLES: u32 = 1000;
pub const MAX_TASK_MINUTES: u32 = 1_000_000;

pub const LIMITATIONS: [&str; 3] = [
    "Simulation only; not a measurement of any worker.",
    "A positive gap or shortfall is not evidence of unlawful understaffing and does not set a staffing requirement.",
    "Service coverage is assumed to consume a role exclusively during a slice; any overlap needs a documented factor.",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum AccountingError {
    NoSlices,
    TooManySlices,
    TooManyTasks,
    ZeroSliceMinutes,
    SliceOutOfRange,
    SourceMismatch,
    TooLarge,
}

impl fmt::Display for AccountingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            AccountingError::NoSlices => "no time slices supplied",
            AccountingError::TooManySlices => "too many time slices",
            AccountingError::TooManyTasks => "too many tasks",
            AccountingError::ZeroSliceMinutes => "a slice has zero minutes",
            AccountingError::SliceOutOfRange => "a task refers to a slice that does not exist",
            AccountingError::SourceMismatch => "a value and its evidence source disagree",
            AccountingError::TooLarge => "an input exceeds the supported size",
        };
        write!(f, "{s}")
    }
}

impl std::error::Error for AccountingError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SliceInput {
    pub minutes: u32,
    pub roles_present: Option<u32>,
    pub roles_source: Evidence,
    pub protected_minutes: Option<u32>,
    pub protected_source: Evidence,
    pub other_unavailable_minutes: u32,
    pub service_roles_required: Option<u32>,
    pub service_source: Evidence,
}

/// Fields are private: the only constructor takes an `AllocatableTask`,
/// so a gated task cannot be turned into demand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDemand {
    duty: Duty,
    minutes: u32,
    slice: Option<usize>,
    source: Evidence,
    hazard_status_unknown: bool,
}

impl TaskDemand {
    /// `slice = Some(i)` fixes the task to slice i. `None` lets it use leftover capacity anywhere.
    pub fn from_allocatable(t: &AllocatableTask, slice: Option<usize>) -> Self {
        Self {
            duty: t.duty(),
            minutes: t.minutes(),
            slice,
            source: t.source(),
            hazard_status_unknown: t.hazard_status_unknown(),
        }
    }
    pub fn duty(&self) -> Duty {
        self.duty
    }
    pub fn minutes(&self) -> u32 {
        self.minutes
    }
    pub fn slice(&self) -> Option<usize> {
        self.slice
    }
    pub fn source(&self) -> Evidence {
        self.source
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SliceResult {
    pub index: usize,
    pub gross_minutes: Option<u64>,
    pub capacity_minutes: Option<u64>,
    /// Protected plus unavailable minutes beyond gross. A review signal, not an input to optimization.
    pub protected_overcommit_minutes: Option<u64>,
    pub service_minutes: Option<u64>,
    pub fixed_task_minutes: u64,
    pub coverage_conflict_minutes: Option<u64>,
    pub task_deficit_minutes: Option<u64>,
    pub leftover_minutes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accounting {
    pub label: &'static str,
    pub slices: Vec<SliceResult>,
    /// Cleaning, stocking, signage, other.
    pub demand_by_duty: [u64; 4],
    pub task_demand_minutes: u64,
    pub flexible_demand_minutes: u64,
    pub service_minutes: Option<u64>,
    pub demand_total_minutes: Option<u64>,
    pub available_total_minutes: Option<u64>,
    /// G = D - A. Positive is a gap, negative is a surplus.
    pub gap_minutes: Option<i64>,
    pub flexible_capacity_minutes: Option<u64>,
    pub flexible_deficit_minutes: Option<u64>,
    pub coverage_conflict_minutes: Option<u64>,
    /// Timing-adjusted shortfall; always at least max(G, 0).
    pub shortfall_minutes: Option<u64>,
    pub unknown_input_count: usize,
    pub assumption_count: usize,
    pub hazard_unknown_task_count: usize,
}

fn source_matches(has_value: bool, src: Evidence) -> bool {
    has_value != (src == Evidence::Unknown)
}

fn validate_slice(s: &SliceInput) -> Result<(), AccountingError> {
    if s.minutes == 0 {
        return Err(AccountingError::ZeroSliceMinutes);
    }
    if s.minutes > MAX_SLICE_MINUTES
        || s.roles_present.is_some_and(|r| r > MAX_ROLES)
        || s.service_roles_required.is_some_and(|r| r > MAX_ROLES)
    {
        return Err(AccountingError::TooLarge);
    }
    if !source_matches(s.roles_present.is_some(), s.roles_source)
        || !source_matches(s.protected_minutes.is_some(), s.protected_source)
        || !source_matches(s.service_roles_required.is_some(), s.service_source)
    {
        return Err(AccountingError::SourceMismatch);
    }
    Ok(())
}

pub fn account(slices: &[SliceInput], tasks: &[TaskDemand]) -> Result<Accounting, AccountingError> {
    if slices.is_empty() {
        return Err(AccountingError::NoSlices);
    }
    if slices.len() > MAX_SLICES {
        return Err(AccountingError::TooManySlices);
    }
    if tasks.len() > MAX_TASKS {
        return Err(AccountingError::TooManyTasks);
    }
    for s in slices {
        validate_slice(s)?;
    }

    let mut fixed_by_slice = vec![0u64; slices.len()];
    let mut flexible = 0u64;
    let mut demand_by_duty = [0u64; 4];
    for t in tasks {
        if t.minutes > MAX_TASK_MINUTES {
            return Err(AccountingError::TooLarge);
        }
        demand_by_duty[t.duty.index()] += t.minutes as u64;
        match t.slice {
            Some(i) => {
                if i >= slices.len() {
                    return Err(AccountingError::SliceOutOfRange);
                }
                fixed_by_slice[i] += t.minutes as u64;
            }
            None => flexible += t.minutes as u64,
        }
    }
    let fixed_total: u64 = fixed_by_slice.iter().sum();

    let mut complete = true;
    let (mut sum_cap, mut sum_service, mut sum_conflict, mut sum_deficit, mut sum_leftover) =
        (0u64, 0u64, 0u64, 0u64, 0u64);
    let mut results = Vec::with_capacity(slices.len());

    for (i, s) in slices.iter().enumerate() {
        let l = s.minutes as u64;
        let gross = s.roles_present.map(|r| r as u64 * l);
        let held = s.protected_minutes.map(|p| p as u64 + s.other_unavailable_minutes as u64);
        let (cap, overcommit) = match (gross, held) {
            (Some(g), Some(h)) => (Some(g.saturating_sub(h)), Some(h.saturating_sub(g))),
            _ => (None, None),
        };
        let service = s.service_roles_required.map(|r| r as u64 * l);
        let fixed = fixed_by_slice[i];

        let (conflict, deficit, leftover) = match (cap, service) {
            (Some(c), Some(sv)) => {
                let residual = c.saturating_sub(sv);
                let conflict = sv.saturating_sub(c);
                let deficit = fixed.saturating_sub(residual);
                let leftover = residual.saturating_sub(fixed);
                sum_cap += c;
                sum_service += sv;
                sum_conflict += conflict;
                sum_deficit += deficit;
                sum_leftover += leftover;
                (Some(conflict), Some(deficit), Some(leftover))
            }
            _ => {
                complete = false;
                (None, None, None)
            }
        };

        results.push(SliceResult {
            index: i,
            gross_minutes: gross,
            capacity_minutes: cap,
            protected_overcommit_minutes: overcommit,
            service_minutes: service,
            fixed_task_minutes: fixed,
            coverage_conflict_minutes: conflict,
            task_deficit_minutes: deficit,
            leftover_minutes: leftover,
        });
    }

    let mut unknown_input_count = 0usize;
    let mut assumption_count = 0usize;
    let mut tally = |e: Evidence| match e {
        Evidence::Unknown => unknown_input_count += 1,
        Evidence::ScenarioAssumption => assumption_count += 1,
        _ => {}
    };
    for s in slices {
        tally(s.roles_source);
        tally(s.protected_source);
        tally(s.service_source);
    }
    for t in tasks {
        tally(t.source);
    }

    let task_demand_minutes = fixed_total + flexible;
    let (service_total, demand_total, available_total, gap, flex_cap, flex_def, conflict_total, shortfall) =
        if complete {
            let demand = sum_service + task_demand_minutes;
            let flex_deficit = flexible.saturating_sub(sum_leftover);
            (
                Some(sum_service),
                Some(demand),
                Some(sum_cap),
                Some(demand as i64 - sum_cap as i64),
                Some(sum_leftover),
                Some(flex_deficit),
                Some(sum_conflict),
                Some(sum_conflict + sum_deficit + flex_deficit),
            )
        } else {
            (None, None, None, None, None, None, None, None)
        };

    Ok(Accounting {
        label: "simulation",
        slices: results,
        demand_by_duty,
        task_demand_minutes,
        flexible_demand_minutes: flexible,
        service_minutes: service_total,
        demand_total_minutes: demand_total,
        available_total_minutes: available_total,
        gap_minutes: gap,
        flexible_capacity_minutes: flex_cap,
        flexible_deficit_minutes: flex_def,
        coverage_conflict_minutes: conflict_total,
        shortfall_minutes: shortfall,
        unknown_input_count,
        assumption_count,
        hazard_unknown_task_count: tasks.iter().filter(|t| t.hazard_status_unknown).count(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safety_gate::{gate, GateOutcome, HazardStatus, TaskRequest};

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
            written_procedure_required: false,
            qualified_review_required: false,
        };
        match gate(&req) {
            GateOutcome::Allocatable(t) => TaskDemand::from_allocatable(&t, slice),
            _ => panic!("test task must be allocatable"),
        }
    }

    #[test]
    fn two_staff_for_ten_minutes_supply_twenty_labor_minutes() {
        let a = account(&[slice(10, Some(2), Some(0), Some(0))], &[task("cleaning", 20, None)]).unwrap();
        assert_eq!(a.available_total_minutes, Some(20));
        assert_eq!(a.gap_minutes, Some(0));
        assert_eq!(a.shortfall_minutes, Some(0));
        assert_eq!(a.label, "simulation");
    }

    #[test]
    fn one_staff_cannot_supply_twenty_labor_minutes_in_ten() {
        let a = account(&[slice(10, Some(1), Some(0), Some(0))], &[task("cleaning", 20, None)]).unwrap();
        assert_eq!(a.available_total_minutes, Some(10));
        assert_eq!(a.gap_minutes, Some(10));
        assert_eq!(a.shortfall_minutes, Some(10));
    }

    #[test]
    fn service_coverage_is_not_double_counted_as_task_time() {
        let a = account(&[slice(10, Some(1), Some(0), Some(1))], &[task("cleaning", 5, None)]).unwrap();
        assert_eq!(a.service_minutes, Some(10));
        assert_eq!(a.flexible_capacity_minutes, Some(0));
        assert_eq!(a.flexible_deficit_minutes, Some(5));
        assert_eq!(a.demand_total_minutes, Some(15));
        assert_eq!(a.gap_minutes, Some(5));
        assert_eq!(a.shortfall_minutes, Some(5));
    }

    #[test]
    fn coverage_conflict_is_reported_when_service_exceeds_roles() {
        let a = account(&[slice(10, Some(1), Some(0), Some(2))], &[]).unwrap();
        assert_eq!(a.coverage_conflict_minutes, Some(10));
        assert_eq!(a.gap_minutes, Some(10));
        let b = account(&[slice(10, Some(1), Some(0), Some(2))], &[task("stocking", 5, None)]).unwrap();
        assert_eq!(b.shortfall_minutes, Some(15));
        assert_eq!(b.gap_minutes, Some(15));
    }

    #[test]
    fn timing_makes_shortfall_larger_than_the_aggregate_gap() {
        let slices = [slice(10, Some(1), Some(0), Some(0)), slice(10, Some(1), Some(0), Some(0))];
        let a = account(&slices, &[task("cleaning", 15, Some(0))]).unwrap();
        assert_eq!(a.gap_minutes, Some(-5));
        assert_eq!(a.shortfall_minutes, Some(5));
        assert_eq!(a.slices[0].task_deficit_minutes, Some(5));
        assert_eq!(a.slices[1].leftover_minutes, Some(10));
        assert_eq!(a.demand_by_duty, [15, 0, 0, 0]);
    }

    #[test]
    fn protected_minutes_never_count_as_capacity() {
        let s = [slice(10, Some(2), Some(4), Some(0))];
        let fits = account(&s, &[task("stocking", 16, None)]).unwrap();
        assert_eq!(fits.available_total_minutes, Some(16));
        assert_eq!(fits.shortfall_minutes, Some(0));
        let over = account(&s, &[task("stocking", 17, None)]).unwrap();
        assert_eq!(over.gap_minutes, Some(1));
        assert_eq!(over.shortfall_minutes, Some(1));
    }

    #[test]
    fn overcommitted_protected_time_is_reported_not_rejected() {
        let a = account(&[slice(10, Some(2), Some(30), Some(0))], &[task("stocking", 5, None)]).unwrap();
        assert_eq!(a.slices[0].capacity_minutes, Some(0));
        assert_eq!(a.slices[0].protected_overcommit_minutes, Some(10));
        assert_eq!(a.shortfall_minutes, Some(5));
    }

    #[test]
    fn unknown_inputs_stay_unknown() {
        let a = account(&[slice(10, Some(2), None, Some(0))], &[task("cleaning", 5, None)]).unwrap();
        assert_eq!(a.demand_total_minutes, None);
        assert_eq!(a.available_total_minutes, None);
        assert_eq!(a.gap_minutes, None);
        assert_eq!(a.shortfall_minutes, None);
        assert_eq!(a.task_demand_minutes, 5);
        assert_eq!(a.unknown_input_count, 1);
        let b = account(&[slice(10, None, Some(0), Some(0))], &[]).unwrap();
        assert_eq!(b.gap_minutes, None);
        let c = account(&[slice(10, Some(1), Some(0), None)], &[]).unwrap();
        assert_eq!(c.service_minutes, None);
    }

    #[test]
    fn input_validation() {
        assert_eq!(account(&[], &[]), Err(AccountingError::NoSlices));
        assert_eq!(account(&[slice(0, Some(1), Some(0), Some(0))], &[]), Err(AccountingError::ZeroSliceMinutes));
        assert_eq!(account(&[slice(1441, Some(1), Some(0), Some(0))], &[]), Err(AccountingError::TooLarge));
        assert_eq!(account(&[slice(10, Some(1001), Some(0), Some(0))], &[]), Err(AccountingError::TooLarge));
        assert_eq!(
            account(&[slice(10, Some(1), Some(0), Some(0))], &[task("cleaning", 5, Some(3))]),
            Err(AccountingError::SliceOutOfRange)
        );
        let mut bad = slice(10, Some(1), Some(0), Some(0));
        bad.protected_source = Evidence::Unknown;
        assert_eq!(account(&[bad], &[]), Err(AccountingError::SourceMismatch));
        let mut bad2 = slice(10, Some(1), None, Some(0));
        bad2.protected_source = Evidence::FieldReported;
        assert_eq!(account(&[bad2], &[]), Err(AccountingError::SourceMismatch));
        let many = vec![slice(1, Some(1), Some(0), Some(0)); MAX_SLICES + 1];
        assert_eq!(account(&many, &[]), Err(AccountingError::TooManySlices));
        assert_eq!(
            account(&[slice(10, Some(1), Some(0), Some(0))], &[task("cleaning", MAX_TASK_MINUTES + 1, None)]),
            Err(AccountingError::TooLarge)
        );
    }

    #[test]
    fn counts_assumptions_and_unknown_hazard_tasks() {
        let req = TaskRequest {
            category_id: "stocking",
            minutes: 5,
            source: Evidence::FieldReported,
            area_hazard: HazardStatus::Unknown,
            written_procedure_required: false,
            qualified_review_required: false,
        };
        let t = match gate(&req) {
            GateOutcome::Allocatable(t) => TaskDemand::from_allocatable(&t, None),
            _ => panic!("expected allocatable"),
        };
        let a = account(&[slice(10, Some(1), Some(0), Some(0))], &[t]).unwrap();
        assert_eq!(a.assumption_count, 3);
        assert_eq!(a.hazard_unknown_task_count, 1);
        assert_eq!(a.unknown_input_count, 0);
    }

    #[test]
    fn shortfall_never_falls_below_the_gap_on_an_exhaustive_grid() {
        for roles0 in [0u32, 1, 2] {
            for roles1 in [0u32, 1, 2] {
                for fixed0 in [0u32, 8, 20] {
                    for fixed1 in [0u32, 8, 20] {
                        for flex in [0u32, 9, 30] {
                            for service0 in [0u32, 1] {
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
                                let a = account(&slices, &tasks).unwrap();
                                let d = a.demand_total_minutes.unwrap() as i64;
                                let av = a.available_total_minutes.unwrap() as i64;
                                let g = a.gap_minutes.unwrap();
                                let sf = a.shortfall_minutes.unwrap() as i64;
                                assert_eq!(g, d - av);
                                assert!(sf >= g.max(0));
                                if sf == 0 {
                                    assert!(a.slices.iter().all(|s| {
                                        s.coverage_conflict_minutes == Some(0) && s.task_deficit_minutes == Some(0)
                                    }));
                                    assert_eq!(a.flexible_deficit_minutes, Some(0));
                                }
                                assert_eq!(a.demand_by_duty.iter().sum::<u64>(), a.task_demand_minutes);
                            }
                        }
                    }
                }
            }
        }
    }
}
