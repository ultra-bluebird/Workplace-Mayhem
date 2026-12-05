//! Handoff-load estimate and weight-sensitivity sweep across scenarios.
//!
//! Compares scenarios only. It never ranks people, shifts or workers. Weights
//! are scenario assumptions, not a measure of performance, legal exposure or
//! hazard severity. Sweep output is a simulation.

use crate::routine_entropy::StatusCounts;
use std::cmp::Ordering;

pub const TIE_EPSILON: f64 = 1e-9;
/// Assumption: minimum pair/top agreement before an ordering is called stable.
pub const STABLE_AGREEMENT_DEFAULT: f64 = 0.90;
pub const MAX_WORK: u64 = 2_000_000;
pub const MAX_SCENARIOS: usize = 20;
pub const MAX_LABEL_LEN: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandoffError {
    InvalidWeight,
    InvalidRange,
    InvalidLabel,
    TooFewScenarios,
    TooManyScenarios,
    ZeroDraws,
    TooLarge,
    CountOverflow,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weights {
    pub deferred: f64,
    pub blocked: f64,
    pub interrupted: f64,
    pub unknown: f64,
}

impl Weights {
    /// Assumption: 1.0 / 1.5 / 1.0 / 1.25.
    pub fn default_assumption() -> Self {
        Self { deferred: 1.0, blocked: 1.5, interrupted: 1.0, unknown: 1.25 }
    }

    fn as_array(&self) -> [f64; 4] {
        [self.deferred, self.blocked, self.interrupted, self.unknown]
    }

    pub fn validate(&self) -> Result<(), HandoffError> {
        let a = self.as_array();
        if a.iter().any(|w| !w.is_finite() || *w < 0.0) || a.iter().all(|w| *w == 0.0) {
            return Err(HandoffError::InvalidWeight);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeightRange {
    pub low: Weights,
    pub high: Weights,
}

impl WeightRange {
    /// Assumption: roughly plus or minus 0.5 around the defaults.
    pub fn default_assumption() -> Self {
        Self {
            low: Weights { deferred: 0.5, blocked: 1.0, interrupted: 0.5, unknown: 0.75 },
            high: Weights { deferred: 1.5, blocked: 2.0, interrupted: 1.5, unknown: 1.75 },
        }
    }

    pub fn validate(&self) -> Result<(), HandoffError> {
        self.low.validate().map_err(|_| HandoffError::InvalidRange)?;
        self.high.validate().map_err(|_| HandoffError::InvalidRange)?;
        let (l, h) = (self.low.as_array(), self.high.as_array());
        if l.iter().zip(h.iter()).any(|(a, b)| a > b) {
            return Err(HandoffError::InvalidRange);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    pub label: String,
    pub deferred: u64,
    pub blocked: u64,
    pub interrupted: u64,
    pub unknown: u64,
    pub total_tasks: u64,
}

fn label_ok(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= MAX_LABEL_LEN
        && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == ' ')
}

impl Scenario {
    /// Use a scenario label such as "scenario_a", never a person's name.
    pub fn from_counts(label: &str, counts: &StatusCounts) -> Result<Self, HandoffError> {
        if !label_ok(label) {
            return Err(HandoffError::InvalidLabel);
        }
        let total = counts.total().map_err(|_| HandoffError::CountOverflow)?;
        Ok(Self {
            label: label.to_string(),
            deferred: counts.deferred,
            blocked: counts.blocked,
            interrupted: counts.interrupted,
            unknown: counts.unknown,
            total_tasks: total,
        })
    }

    pub fn load(&self, w: &Weights) -> f64 {
        w.deferred * self.deferred as f64
            + w.blocked * self.blocked as f64
            + w.interrupted * self.interrupted as f64
            + w.unknown * self.unknown as f64
    }

    /// None when no tasks were recorded (unknown, not zero).
    pub fn load_rate(&self, w: &Weights) -> Option<f64> {
        if self.total_tasks == 0 {
            None
        } else {
            Some(self.load(w) / self.total_tasks as f64)
        }
    }
}

/// Order that holds for every non-negative weight vector, if one exists.
pub fn invariant_order(a: &Scenario, b: &Scenario) -> Option<Ordering> {
    let ge = a.deferred >= b.deferred
        && a.blocked >= b.blocked
        && a.interrupted >= b.interrupted
        && a.unknown >= b.unknown;
    let le = a.deferred <= b.deferred
        && a.blocked <= b.blocked
        && a.interrupted <= b.interrupted
        && a.unknown <= b.unknown;
    match (ge, le) {
        (true, true) => Some(Ordering::Equal),
        (true, false) => Some(Ordering::Greater),
        (false, true) => Some(Ordering::Less),
        _ => None,
    }
}

fn cmp_load(a: f64, b: f64) -> Ordering {
    if (a - b).abs() <= TIE_EPSILON {
        Ordering::Equal
    } else {
        a.partial_cmp(&b).unwrap_or(Ordering::Equal)
    }
}

fn sign(o: Ordering) -> i32 {
    match o {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

fn unique_top(loads: &[f64]) -> Option<usize> {
    let mut best = 0;
    for i in 1..loads.len() {
        if loads[i] > loads[best] {
            best = i;
        }
    }
    let tied = loads
        .iter()
        .enumerate()
        .any(|(i, l)| i != best && (l - loads[best]).abs() <= TIE_EPSILON);
    if tied { None } else { Some(best) }
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn sample(range: &WeightRange, rng: &mut Rng) -> Weights {
    let mut pick = |lo: f64, hi: f64| lo + rng.unit() * (hi - lo);
    Weights {
        deferred: pick(range.low.deferred, range.high.deferred),
        blocked: pick(range.low.blocked, range.high.blocked),
        interrupted: pick(range.low.interrupted, range.high.interrupted),
        unknown: pick(range.low.unknown, range.high.unknown),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PairStability {
    pub a: usize,
    pub b: usize,
    pub baseline: Ordering,
    pub agreement: f64,
    pub invariant_order: Option<Ordering>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StabilityReport {
    pub label: &'static str,
    pub draws: u32,
    pub baseline_loads: Vec<f64>,
    pub baseline_order: Vec<usize>,
    pub pairs: Vec<PairStability>,
    pub baseline_ties: usize,
    pub top_agreement: Option<f64>,
    pub mean_kendall_tau: f64,
    pub weights_drive_conclusion: bool,
}

pub fn rank_stability(
    scenarios: &[Scenario],
    base: &Weights,
    range: &WeightRange,
    draws: u32,
    seed: u64,
) -> Result<StabilityReport, HandoffError> {
    base.validate()?;
    range.validate()?;
    let n = scenarios.len();
    if n < 2 {
        return Err(HandoffError::TooFewScenarios);
    }
    if n > MAX_SCENARIOS {
        return Err(HandoffError::TooManyScenarios);
    }
    if draws == 0 {
        return Err(HandoffError::ZeroDraws);
    }
    if (n as u64).saturating_mul(draws as u64) > MAX_WORK {
        return Err(HandoffError::TooLarge);
    }

    let baseline_loads: Vec<f64> = scenarios.iter().map(|s| s.load(base)).collect();
    let mut baseline_order: Vec<usize> = (0..n).collect();
    baseline_order.sort_by(|&x, &y| {
        baseline_loads[y].partial_cmp(&baseline_loads[x]).unwrap_or(Ordering::Equal)
    });

    let mut idx_pairs = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            idx_pairs.push((i, j));
        }
    }
    let base_cmp: Vec<Ordering> = idx_pairs
        .iter()
        .map(|&(i, j)| cmp_load(baseline_loads[i], baseline_loads[j]))
        .collect();
    let base_sign: Vec<i32> = base_cmp.iter().map(|o| sign(*o)).collect();
    let base_top = unique_top(&baseline_loads);

    let mut agree = vec![0u32; idx_pairs.len()];
    let mut tau_sum = 0.0;
    let mut top_same = 0u32;
    let mut rng = Rng::new(seed);

    for _ in 0..draws {
        let w = sample(range, &mut rng);
        let loads: Vec<f64> = scenarios.iter().map(|s| s.load(&w)).collect();
        let mut tau = 0.0;
        for (k, &(i, j)) in idx_pairs.iter().enumerate() {
            let s = sign(cmp_load(loads[i], loads[j]));
            if s == base_sign[k] {
                agree[k] += 1;
            }
            tau += (s * base_sign[k]) as f64;
        }
        tau_sum += tau / idx_pairs.len() as f64;
        if let Some(t) = base_top {
            if unique_top(&loads) == Some(t) {
                top_same += 1;
            }
        }
    }

    let d = draws as f64;
    let pairs: Vec<PairStability> = idx_pairs
        .iter()
        .enumerate()
        .map(|(k, &(i, j))| PairStability {
            a: i,
            b: j,
            baseline: base_cmp[k],
            agreement: agree[k] as f64 / d,
            invariant_order: invariant_order(&scenarios[i], &scenarios[j]),
        })
        .collect();
    let top_agreement = base_top.map(|_| top_same as f64 / d);
    let baseline_ties = base_sign.iter().filter(|s| **s == 0).count();
    let weights_drive_conclusion = pairs
        .iter()
        .any(|p| p.baseline != Ordering::Equal && p.agreement < STABLE_AGREEMENT_DEFAULT)
        || top_agreement.is_some_and(|a| a < STABLE_AGREEMENT_DEFAULT);

    Ok(StabilityReport {
        label: "simulation",
        draws,
        baseline_loads,
        baseline_order,
        pairs,
        baseline_ties,
        top_agreement,
        mean_kendall_tau: tau_sum / d,
        weights_drive_conclusion,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sc(label: &str, d: u64, b: u64, i: u64, u: u64) -> Scenario {
        let counts = StatusCounts { completed: 0, deferred: d, blocked: b, interrupted: i, unknown: u };
        Scenario::from_counts(label, &counts).unwrap()
    }

    #[test]
    fn default_load_matches_the_formula() {
        let s = sc("scenario_a", 2, 1, 1, 1);
        assert!((s.load(&Weights::default_assumption()) - 5.75).abs() < 1e-9);
        assert!((s.load_rate(&Weights::default_assumption()).unwrap() - 5.75 / 5.0).abs() < 1e-9);
    }

    #[test]
    fn zero_task_scenario_has_unknown_rate() {
        let s = sc("empty", 0, 0, 0, 0);
        assert_eq!(s.load_rate(&Weights::default_assumption()), None);
    }

    #[test]
    fn weight_and_range_validation() {
        let neg = Weights { deferred: -1.0, ..Weights::default_assumption() };
        assert_eq!(neg.validate(), Err(HandoffError::InvalidWeight));
        let nan = Weights { blocked: f64::NAN, ..Weights::default_assumption() };
        assert_eq!(nan.validate(), Err(HandoffError::InvalidWeight));
        let zero = Weights { deferred: 0.0, blocked: 0.0, interrupted: 0.0, unknown: 0.0 };
        assert_eq!(zero.validate(), Err(HandoffError::InvalidWeight));
        let r = WeightRange::default_assumption();
        let flipped = WeightRange { low: r.high, high: r.low };
        assert_eq!(flipped.validate(), Err(HandoffError::InvalidRange));
        assert_eq!(r.validate(), Ok(()));
    }

    #[test]
    fn labels_are_restricted() {
        let counts = StatusCounts { completed: 1, deferred: 0, blocked: 0, interrupted: 0, unknown: 0 };
        assert_eq!(Scenario::from_counts("", &counts), Err(HandoffError::InvalidLabel));
        assert_eq!(Scenario::from_counts("a/b", &counts), Err(HandoffError::InvalidLabel));
        assert_eq!(Scenario::from_counts(&"x".repeat(41), &counts), Err(HandoffError::InvalidLabel));
    }

    #[test]
    fn dominated_scenarios_keep_their_order_for_any_weights() {
        let s = vec![sc("a", 4, 3, 2, 1), sc("b", 2, 1, 1, 0), sc("c", 1, 0, 0, 0)];
        let r = rank_stability(&s, &Weights::default_assumption(), &WeightRange::default_assumption(), 500, 5).unwrap();
        assert_eq!(r.label, "simulation");
        assert!(r.pairs.iter().all(|p| p.agreement == 1.0 && p.invariant_order.is_some()));
        assert_eq!(r.top_agreement, Some(1.0));
        assert!((r.mean_kendall_tau - 1.0).abs() < 1e-9);
        assert!(!r.weights_drive_conclusion);
        assert_eq!(r.baseline_order, vec![0, 1, 2]);
    }

    #[test]
    fn crossing_scenarios_show_that_weights_drive_the_order() {
        let s = vec![sc("x", 10, 0, 0, 0), sc("y", 0, 8, 0, 0)];
        let r = rank_stability(&s, &Weights::default_assumption(), &WeightRange::default_assumption(), 2000, 9).unwrap();
        let p = &r.pairs[0];
        assert_eq!(p.invariant_order, None);
        assert!(p.agreement > 0.4 && p.agreement < 0.9);
        assert!(r.weights_drive_conclusion);
        assert!(r.top_agreement.unwrap() < 0.9);
    }

    #[test]
    fn identical_scenarios_are_a_baseline_tie_not_a_driven_order() {
        let s = vec![sc("a", 3, 1, 0, 0), sc("b", 3, 1, 0, 0)];
        let r = rank_stability(&s, &Weights::default_assumption(), &WeightRange::default_assumption(), 100, 2).unwrap();
        assert_eq!(r.baseline_ties, 1);
        assert_eq!(r.pairs[0].invariant_order, Some(Ordering::Equal));
        assert_eq!(r.top_agreement, None);
        assert!(!r.weights_drive_conclusion);
    }

    #[test]
    fn sweep_is_deterministic_for_a_seed() {
        let s = vec![sc("x", 10, 0, 0, 0), sc("y", 0, 8, 0, 0)];
        let (w, rg) = (Weights::default_assumption(), WeightRange::default_assumption());
        assert_eq!(rank_stability(&s, &w, &rg, 300, 4).unwrap(), rank_stability(&s, &w, &rg, 300, 4).unwrap());
    }

    #[test]
    fn input_guards() {
        let (w, rg) = (Weights::default_assumption(), WeightRange::default_assumption());
        let one = vec![sc("a", 1, 0, 0, 0)];
        assert_eq!(rank_stability(&one, &w, &rg, 10, 1), Err(HandoffError::TooFewScenarios));
        let two = vec![sc("a", 1, 0, 0, 0), sc("b", 0, 1, 0, 0)];
        assert_eq!(rank_stability(&two, &w, &rg, 0, 1), Err(HandoffError::ZeroDraws));
        assert_eq!(rank_stability(&two, &w, &rg, 1_500_000, 1), Err(HandoffError::TooLarge));
        let many: Vec<Scenario> = (0..21).map(|k| sc(&format!("s{k}"), k as u64, 0, 0, 0)).collect();
        assert_eq!(rank_stability(&many, &w, &rg, 10, 1), Err(HandoffError::TooManyScenarios));
    }
}
