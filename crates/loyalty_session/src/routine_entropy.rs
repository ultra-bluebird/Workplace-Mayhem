//! Routine-completion entropy over five task statuses, with small-N checks.
//!
//! Entropy describes variation in recorded task status. It does not identify
//! a cause, assign responsibility, or evaluate a person. It is always paired
//! with raw counts and completion / noncompletion rates.

use std::cmp::Ordering;

/// Descriptive engineering default: below this, treat entropy as unstable.
pub const SMALL_N_DEFAULT: u64 = 20;
/// Cap on resampling work (tasks x draws) so a call stays bounded.
pub const MAX_BOOTSTRAP_WORK: u64 = 5_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntropyError {
    ZeroTasks,
    CountOverflow,
    ZeroDraws,
    TooLarge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusCounts {
    pub completed: u64,
    pub deferred: u64,
    pub blocked: u64,
    pub interrupted: u64,
    pub unknown: u64,
}

impl StatusCounts {
    pub fn as_array(&self) -> [u64; 5] {
        [self.completed, self.deferred, self.blocked, self.interrupted, self.unknown]
    }

    pub fn total(&self) -> Result<u64, EntropyError> {
        self.as_array()
            .iter()
            .try_fold(0u64, |acc, c| acc.checked_add(*c))
            .ok_or(EntropyError::CountOverflow)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    Concentrated,
    Limited,
    Moderate,
    High,
    VeryHigh,
}

/// Upper-inclusive descriptive bands (assumption): 0.20 / 0.40 / 0.60 / 0.80.
pub fn band_for(normalized: f64) -> Band {
    if normalized <= 0.20 {
        Band::Concentrated
    } else if normalized <= 0.40 {
        Band::Limited
    } else if normalized <= 0.60 {
        Band::Moderate
    } else if normalized <= 0.80 {
        Band::High
    } else {
        Band::VeryHigh
    }
}

fn h_max() -> f64 {
    5f64.log2()
}

fn plug_in_bits(c: &[u64; 5], n: u64) -> f64 {
    c.iter()
        .filter(|x| **x > 0)
        .map(|x| {
            let p = *x as f64 / n as f64;
            -p * p.log2()
        })
        .sum()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entropy {
    pub counts: StatusCounts,
    pub total: u64,
    pub probabilities: [f64; 5],
    pub shannon_bits: f64,
    pub miller_madow_bits: f64,
    pub normalized: f64,
    pub band: Band,
    pub completion_rate: f64,
    pub noncompletion_rate: f64,
    pub unknown_rate: f64,
    pub small_n_warning: bool,
}

/// Err(ZeroTasks) means unknown: a zero-task period never yields entropy 0.
pub fn analyze(counts: &StatusCounts) -> Result<Entropy, EntropyError> {
    let total = counts.total()?;
    if total == 0 {
        return Err(EntropyError::ZeroTasks);
    }
    let arr = counts.as_array();
    let n = total as f64;
    let mut probabilities = [0.0_f64; 5];
    for i in 0..5 {
        probabilities[i] = arr[i] as f64 / n;
    }
    let bits = plug_in_bits(&arr, total);
    let observed = arr.iter().filter(|c| **c > 0).count() as f64;
    let correction = (observed - 1.0) / (2.0 * n * std::f64::consts::LN_2);
    let miller_madow_bits = (bits + correction).min(h_max());
    let normalized = (bits / h_max()).clamp(0.0, 1.0);
    Ok(Entropy {
        counts: *counts,
        total,
        probabilities,
        shannon_bits: bits,
        miller_madow_bits,
        normalized,
        band: band_for(normalized),
        completion_rate: probabilities[0],
        noncompletion_rate: probabilities[1] + probabilities[2] + probabilities[3],
        unknown_rate: probabilities[4],
        small_n_warning: total < SMALL_N_DEFAULT,
    })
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

#[derive(Debug, Clone, PartialEq)]
pub struct BootstrapSummary {
    pub draws: u32,
    pub observed_band: Band,
    pub lower: f64,
    pub median: f64,
    pub upper: f64,
    pub band_agreement: f64,
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    let idx = ((sorted.len() - 1) as f64 * q).round() as usize;
    sorted[idx]
}

/// Deterministic multinomial bootstrap of normalized entropy (95% percentile
/// interval). `band_agreement` is the share of resamples landing in the
/// observed band, which shows whether the band is informative at this N.
/// Output is a simulation of sampling variation, not a measurement.
pub fn bootstrap(counts: &StatusCounts, draws: u32, seed: u64) -> Result<BootstrapSummary, EntropyError> {
    let base = analyze(counts)?;
    if draws == 0 {
        return Err(EntropyError::ZeroDraws);
    }
    if base.total.saturating_mul(draws as u64) > MAX_BOOTSTRAP_WORK {
        return Err(EntropyError::TooLarge);
    }
    let mut cum = [0.0_f64; 5];
    let mut acc = 0.0;
    for i in 0..5 {
        acc += base.probabilities[i];
        cum[i] = acc;
    }
    let mut rng = Rng::new(seed);
    let mut values = Vec::with_capacity(draws as usize);
    let mut same_band = 0u32;
    for _ in 0..draws {
        let mut c = [0u64; 5];
        for _ in 0..base.total {
            let u = rng.unit();
            let idx = cum.iter().position(|t| u < *t).unwrap_or(4);
            c[idx] += 1;
        }
        let h = (plug_in_bits(&c, base.total) / h_max()).clamp(0.0, 1.0);
        if band_for(h) == base.band {
            same_band += 1;
        }
        values.push(h);
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    Ok(BootstrapSummary {
        draws,
        observed_band: base.band,
        lower: percentile(&values, 0.025),
        median: percentile(&values, 0.5),
        upper: percentile(&values, 0.975),
        band_agreement: same_band as f64 / draws as f64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(a: [u64; 5]) -> StatusCounts {
        StatusCounts { completed: a[0], deferred: a[1], blocked: a[2], interrupted: a[3], unknown: a[4] }
    }

    #[test]
    fn zero_tasks_is_unknown_not_zero_entropy() {
        assert_eq!(analyze(&counts([0; 5])), Err(EntropyError::ZeroTasks));
    }

    #[test]
    fn overflow_is_reported() {
        assert_eq!(analyze(&counts([u64::MAX, 1, 0, 0, 0])), Err(EntropyError::CountOverflow));
    }

    #[test]
    fn uniform_counts_give_maximum_entropy() {
        let e = analyze(&counts([4; 5])).unwrap();
        assert!((e.normalized - 1.0).abs() < 1e-9);
        assert_eq!(e.band, Band::VeryHigh);
        assert!((e.completion_rate - 0.2).abs() < 1e-9);
    }

    #[test]
    fn all_blocked_is_low_entropy_but_not_success() {
        let e = analyze(&counts([0, 0, 10, 0, 0])).unwrap();
        assert_eq!(e.normalized, 0.0);
        assert_eq!(e.band, Band::Concentrated);
        assert_eq!(e.completion_rate, 0.0);
        assert!((e.noncompletion_rate - 1.0).abs() < 1e-9);
    }

    #[test]
    fn unknown_is_not_counted_as_completed() {
        let e = analyze(&counts([5, 0, 0, 0, 5])).unwrap();
        assert!((e.completion_rate - 0.5).abs() < 1e-9);
        assert!((e.unknown_rate - 0.5).abs() < 1e-9);
    }

    #[test]
    fn small_n_warning_and_bias_correction() {
        let small = analyze(&counts([3, 1, 1, 0, 0])).unwrap();
        assert!(small.small_n_warning);
        assert!(small.miller_madow_bits >= small.shannon_bits);
        assert!(small.miller_madow_bits <= 5f64.log2() + 1e-12);
        let large = analyze(&counts([40, 5, 3, 2, 0])).unwrap();
        assert!(!large.small_n_warning);
    }

    #[test]
    fn bootstrap_is_deterministic_for_a_seed() {
        let c = counts([6, 2, 1, 1, 0]);
        assert_eq!(bootstrap(&c, 200, 7).unwrap(), bootstrap(&c, 200, 7).unwrap());
    }

    #[test]
    fn bootstrap_interval_is_ordered_and_bounded() {
        let b = bootstrap(&counts([6, 2, 1, 1, 0]), 300, 11).unwrap();
        assert!(b.lower <= b.median && b.median <= b.upper);
        assert!((0.0..=1.0).contains(&b.lower) && (0.0..=1.0).contains(&b.upper));
        assert!((0.0..=1.0).contains(&b.band_agreement));
    }

    #[test]
    fn single_status_has_no_sampling_variation() {
        let b = bootstrap(&counts([0, 0, 10, 0, 0]), 50, 3).unwrap();
        assert_eq!((b.lower, b.upper), (0.0, 0.0));
        assert_eq!(b.band_agreement, 1.0);
    }

    #[test]
    fn bootstrap_guards() {
        let c = counts([6, 2, 1, 1, 0]);
        assert_eq!(bootstrap(&c, 0, 1), Err(EntropyError::ZeroDraws));
        assert_eq!(bootstrap(&c, u32::MAX, 1), Err(EntropyError::TooLarge));
        assert_eq!(bootstrap(&counts([0; 5]), 10, 1), Err(EntropyError::ZeroTasks));
    }
}
