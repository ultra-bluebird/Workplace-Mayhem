//! Labor-minute accounting over time slices, without double counting.
//!
//! Rule: one role-minute serves one duty. Customer-service coverage is a
//! requirement on a slice, not a task, and it consumes role-minutes exclusively
//! (assumption). Protected minutes and other unavailable minutes are never
//! capacity. Unknown inputs stay unknown and never default to zero. Tasks enter
//! only through the safety gate. Output is a simulation: a feasible-time estimate,
//! not a legal staffing conclusion. A shortfall is a signal for people to review,
//! never an optimization target.

use crate::evidence::{Evidence, EvidenceFractions, EvidenceTally};
use crate::safety_gate::{AllocatableTask, Duty};
use std::fmt;

pub const MAX_SLICES: usize = 1440;
pub const MAX_TASKS: usize = 10_000;
pub const MAX_SLICE_MINUTES: u32 = 1440;
pub const MAX_ROLES: u32 = 1000;
pub const MAX_TASK_MINUTES: u32 = 1_000_000;

pub const LIMITATIONS: [&str; 5] = [
    "Simulation only; not a measurement of any worker.",
    "A positive gap or shortfall is not evidence of unlawful understaffing and does not set a staffing requirement.",
    "Service coverage is assumed to consume a role exclusively during a slice; any overlap needs a documented factor.",
    "Flexible tasks are treated as divisible across slices, so the shortfall is a lower bound on true infeasibility.",
    "A negative gap is modeled slack: it omits interruptions, unplanned customer tasks and walkarounds, and is not an input to staffing reduction.",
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

#[derive(Debug, Clone, PartialEq)]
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
    /// G = D - A. Positive is a gap. Negative is modeled slack, not idle time.
    pub gap_minutes: Option<i64>,
    pub flexible_capacity_minutes: Option<u64>,
    pub flexible_deficit_minutes: Option<u64>,
    pub coverage_conflict_minutes: Option<u64>,
    /// Timing-adjusted shortfall; always at least max(G, 0). A lower bound, since flexible tasks are treated as divisible.
    pub shortfall_minutes: Option<u64>,
    pub evidence: EvidenceTally,
    pub evidence_fractions: EvidenceFractions,
    pub hazard_unknown_task_count: usize,
    /// Minutes of tasks admitted under a flag-only unknown-hazard policy, for with/without comparison.
    pub hazard_unknown_task_minutes: u64,
}

fn source_matches(has_value: bool, src: Evidence) -> bool {
    has_value != src.is_unknown()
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

#[derive(Default)]
struct Sums {
    cap: u64,
    service: u64,
    conflict: u64,
    deficit: u64,
    leftover: u64,
}

/// Returns the slice result and whether every input it needs was known.
fn slice_result(index: usize, s: &SliceInput, fixed: u64, sums: &mut Sums) -> (SliceResult, bool) {
    let l = s.minutes as u64;
    let gross = s.roles_present.map(|r| r as u64 * l);
    let held = s.protected_minutes.map(|p| p as u64 + s.other_unavailable_minutes as u64);
    let (cap, overcommit) = match (gross, held) {
        (Some(g), Some(h)) => (Some(g.saturating_sub(h)), Some(h.saturating_sub(g))),
        _ => (None, None),
    };
    let service = s.service_roles_required.map(|r| r as u64 * l);

    let (conflict, deficit, leftover, known) = match (cap, service) {
        (Some(c), Some(sv)) => {
            let residual = c.saturating_sub(sv);
            let conflict = sv.saturating_sub(c);
            let deficit = fixed.saturating_sub(residual);
            let leftover = residual.saturating_sub(fixed);
            sums.cap += c;
            sums.service += sv;
            sums.conflict += conflict;
            sums.deficit += deficit;
            sums.leftover += leftover;
            (Some(conflict), Some(deficit), Some(leftover), true)
        }
        _ => (None, None, None, false),
    };

    (
        SliceResult {
            index,
            gross_minutes: gross,
            capacity_minutes: cap,
            protected_overcommit_minutes: overcommit,
            service_minutes: service,
            fixed_task_minutes: fixed,
            coverage_conflict_minutes: conflict,
            task_deficit_minutes: deficit,
            leftover_minutes: leftover,
        },
        known,
    )
}

#[derive(Default)]
struct Totals {
    service: Option<u64>,
    demand: Option<u64>,
    available: Option<u64>,
    gap: Option<i64>,
    flex_cap: Option<u64>,
    flex_def: Option<u64>,
    conflict: Option<u64>,
    shortfall: Option<u64>,
}

fn totals(complete: bool, sums: &Sums, flexible: u64, task_demand: u64) -> Result<Totals, AccountingError> {
    if !complete {
        return Ok(Totals::default());
    }
    let demand = sums.service + task_demand;
    let flex_def = flexible.saturating_sub(sums.leftover);
    let demand_i = i64::try_from(demand).map_err(|_| AccountingError::TooLarge)?;
    let cap_i = i64::try_from(sums.cap).map_err(|_| AccountingError::TooLarge)?;
    Ok(Totals {
        service: Some(sums.service),
        demand: Some(demand),
        available: Some(sums.cap),
        gap: Some(demand_i - cap_i),
        flex_cap: Some(sums.leftover),
        flex_def: Some(flex_def),
        conflict: Some(sums.conflict),
        shortfall: Some(sums.conflict + sums.deficit + flex_def),
    })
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

    let mut sums = Sums::default();
    let mut complete = true;
    let mut results = Vec::with_capacity(slices.len());
    for (i, s) in slices.iter().enumerate() {
        let (r, known) = slice_result(i, s, fixed_by_slice[i], &mut sums);
        complete &= known;
        results.push(r);
    }

    let mut evidence = EvidenceTally::default();
    for s in slices {
        evidence.add(s.roles_source);
        evidence.add(s.protected_source);
        evidence.add(s.service_source);
    }
    for t in tasks {
        evidence.add(t.source);
    }

    let task_demand_minutes = fixed_total + flexible;
    let t = totals(complete, &sums, flexible, task_demand_minutes)?;

    Ok(Accounting {
        label: "simulation",
        slices: results,
        demand_by_duty,
        task_demand_minutes,
        flexible_demand_minutes: flexible,
        service_minutes: t.service,
        demand_total_minutes: t.demand,
        available_total_minutes: t.available,
        gap_minutes: t.gap,
        flexible_capacity_minutes: t.flex_cap,
        flexible_deficit_minutes: t.flex_def,
        coverage_conflict_minutes: t.conflict,
        shortfall_minutes: t.shortfall,
        evidence,
        evidence_fractions: evidence.fractions(),
        hazard_unknown_task_count: tasks.iter().filter(|x| x.hazard_status_unknown).count(),
        hazard_unknown_task_minutes: tasks
            .iter()
            .filter(|x| x.hazard_status_unknown)
            .map(|x| x.minutes as u64)
            .sum(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safety_gate::{gate, GateOutcome, HazardStatus, Requirement, TaskRequest, UnknownHazardPolicy};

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

    fn task_with(id: &str, minutes: u32, slice: Option<usize>, source: Evidence, hazard: HazardStatus) -> TaskDemand {
        let req = TaskRequest {
            category_id: id,
            minutes,
            source,
            area_hazard: hazard,
            unknown_hazard: UnknownHazardPolicy::FlagOnly,
            written_procedure: Requirement::NotRequired,
            qualified_review: Requirement::NotRequired,
        };
        match gate(&req) {
            GateOutcome::Allocatable(t) => TaskDemand::from_allocatable(&t, slice),
            _ => panic!("test task must be allocatable"),
        }
    }

    fn task(id: &str, minutes: u32, slice: Option<usize>) -> TaskDemand {
        task_with(id, minutes, slice, Evidence::ScenarioAssumption, HazardStatus::Clear)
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
    fn per_duty_demand_is_attributed_to_the_right_duty() {
        let slices = [slice(60, Some(4), Some(0), Some(0))];
        let tasks = [
            task("cleaning", 1, None),
            task("stocking", 2, None),
            task("signage_update", 4, None),
            task("shift_handoff", 8, None),
        ];
        let a = account(&slices, &tasks).unwrap();
        assert_eq!(a.demand_by_duty, [1, 2, 4, 8]);
        assert_eq!(a.task_demand_minutes, 15);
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
        assert_eq!(a.evidence.unknown, 1);
        let b = account(&[slice(10, None, Some(0), Some(0))], &[]).unwrap();
        assert_eq!(b.gap_minutes, None);
        let c = account(&[slice(10, Some(1), Some(0), None)], &[]).unwrap();
        assert_eq!(c.service_minutes, None);
    }

    #[test]
    fn evidence_tally_and_hazard_flag_minutes_are_reported() {
        let t = task_with("stocking", 5, None, Evidence::FieldReported, HazardStatus::Unknown);
        let a = account(&[slice(10, Some(1), Some(0), Some(0))], &[t]).unwrap();
        assert_eq!(a.evidence.assumed, 3);
        assert_eq!(a.evidence.reported_or_supported, 1);
        assert_eq!(a.evidence.unknown, 0);
        assert_eq!(a.evidence_fractions.input_completeness, Some(1.0));
        assert_eq!(a.evidence_fractions.assumed, Some(0.75));
        assert_eq!(a.hazard_unknown_task_count, 1);
        assert_eq!(a.hazard_unknown_task_minutes, 5);
    }

    #[test]
    fn limitations_state_the_lower_bound_and_modeled_slack() {
        assert!(LIMITATIONS.iter().any(|l| l.contains("lower bound")));
        assert!(LIMITATIONS.iter().any(|l| l.contains("modeled slack")));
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
        assert_eq!(
            account(&[slice(10, Some(1), Some(0), Some(0))], &[task("cleaning", MAX_TASK_MINUTES + 1, None)]),
            Err(AccountingError::TooLarge)
        );
    }

    #[test]
    fn limits_are_inclusive_at_the_boundary() {
        assert!(account(&[slice(MAX_SLICE_MINUTES, Some(MAX_ROLES), Some(0), Some(MAX_ROLES))], &[]).is_ok());
        let slices = vec![slice(1, Some(1), Some(0), Some(0)); MAX_SLICES];
        assert!(account(&slices, &[]).is_ok());
        let too_many_slices = vec![slice(1, Some(1), Some(0), Some(0)); MAX_SLICES + 1];
        assert_eq!(account(&too_many_slices, &[]), Err(AccountingError::TooManySlices));

        let one = [slice(10, Some(1), Some(0), Some(0))];
        let at_limit: Vec<TaskDemand> = (0..MAX_TASKS).map(|_| task("stocking", 1, None)).collect();
        assert!(account(&one, &at_limit).is_ok());
        let over_limit: Vec<TaskDemand> = (0..=MAX_TASKS).map(|_| task("stocking", 1, None)).collect();
        assert_eq!(account(&one, &over_limit), Err(AccountingError::TooManyTasks));
    }

    #[test]
    fn all_maximum_inputs_do_not_overflow() {
        let slices = vec![slice(MAX_SLICE_MINUTES, Some(MAX_ROLES), Some(0), Some(MAX_ROLES)); MAX_SLICES];
        let tasks: Vec<TaskDemand> = (0..MAX_TASKS).map(|_| task("stocking", MAX_TASK_MINUTES, None)).collect();
        let a = account(&slices, &tasks).unwrap();
        let cap = MAX_ROLES as u64 * MAX_SLICE_MINUTES as u64 * MAX_SLICES as u64;
        let flexible = MAX_TASKS as u64 * MAX_TASK_MINUTES as u64;
        assert_eq!(a.available_total_minutes, Some(cap));
        assert_eq!(a.demand_total_minutes, Some(cap + flexible));
        assert_eq!(a.gap_minutes, Some(flexible as i64));
        assert_eq!(a.shortfall_minutes, Some(flexible));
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
