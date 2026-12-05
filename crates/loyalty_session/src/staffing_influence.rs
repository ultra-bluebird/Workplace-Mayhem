//! Staffing-influence coefficient: scenario comparison of task-deferral
//! probability under one versus two aggregate role-coverage levels.
//!
//! Describes task-system pressure only. It never measures a worker and never
//! states a legal staffing requirement. Demand-pressure defaults are
//! engineering defaults / scenario assumptions, not facts about the site.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemandBand {
    VeryLow,
    Low,
    Moderate,
    High,
    VeryHigh,
    Unknown,
}

impl DemandBand {
    pub fn index(self) -> Option<usize> {
        match self {
            DemandBand::VeryLow => Some(0),
            DemandBand::Low => Some(1),
            DemandBand::Moderate => Some(2),
            DemandBand::High => Some(3),
            DemandBand::VeryHigh => Some(4),
            DemandBand::Unknown => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressureSource {
    EngineeringDefault,
    ScenarioAssumption,
    FieldMeasured,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    ObservedRate,
    ScenarioQueue,
}

impl Method {
    pub fn label(self) -> &'static str {
        match self {
            Method::ObservedRate => "field_records",
            Method::ScenarioQueue => "simulation",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SicError {
    InvalidEpsilon,
    InvalidPressure,
    EmptySeries,
    ZeroReferenceDemand,
    InvalidSample,
    InvalidRecord,
    InvalidProbability,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PressureMap {
    values: [f64; 5],
    source: PressureSource,
}

impl PressureMap {
    pub fn engineering_default() -> Self {
        Self { values: [0.25, 0.5, 1.0, 1.5, 2.0], source: PressureSource::EngineeringDefault }
    }

    pub fn custom(values: [f64; 5], source: PressureSource) -> Result<Self, SicError> {
        if values.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return Err(SicError::InvalidPressure);
        }
        Ok(Self { values, source })
    }

    /// Series order: very_low, low, moderate, high, very_high.
    /// P_b = mean demand in band b / mean demand in the moderate band.
    pub fn from_series(series: [&[f64]; 5]) -> Result<Self, SicError> {
        let mut means = [0.0_f64; 5];
        for (i, s) in series.iter().enumerate() {
            if s.is_empty() {
                return Err(SicError::EmptySeries);
            }
            if s.iter().any(|v| !v.is_finite() || *v < 0.0) {
                return Err(SicError::InvalidSample);
            }
            means[i] = s.iter().sum::<f64>() / s.len() as f64;
        }
        let reference = means[2];
        if reference <= 0.0 {
            return Err(SicError::ZeroReferenceDemand);
        }
        let mut values = [0.0_f64; 5];
        for i in 0..5 {
            values[i] = means[i] / reference;
        }
        Ok(Self { values, source: PressureSource::FieldMeasured })
    }

    pub fn get(&self, band: DemandBand) -> Option<f64> {
        band.index().map(|i| self.values[i])
    }

    pub fn source(&self) -> PressureSource {
        self.source
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Estimate {
    pub point: f64,
    pub lower: f64,
    pub upper: f64,
}

impl Estimate {
    pub fn exact(p: f64) -> Result<Self, SicError> {
        if !p.is_finite() || !(0.0..=1.0).contains(&p) {
            return Err(SicError::InvalidProbability);
        }
        Ok(Self { point: p, lower: p, upper: p })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoverageRecord {
    pub tasks_due: u32,
    pub tasks_deferred: u32,
    pub tasks_unknown: u32,
}

/// Ok(None) means unknown (zero tasks due). Unknown statuses are never counted
/// as completed: they widen the upper bound.
pub fn deferral_estimate(rec: &CoverageRecord) -> Result<Option<Estimate>, SicError> {
    if rec.tasks_due == 0 {
        return Ok(None);
    }
    let known = rec.tasks_deferred as u64 + rec.tasks_unknown as u64;
    if known > rec.tasks_due as u64 {
        return Err(SicError::InvalidRecord);
    }
    let due = rec.tasks_due as f64;
    Ok(Some(Estimate {
        point: rec.tasks_deferred as f64 / due,
        lower: rec.tasks_deferred as f64 / due,
        upper: known as f64 / due,
    }))
}

pub fn normalize(delta: f64, pressure: f64, epsilon: f64) -> Result<f64, SicError> {
    if !(epsilon.is_finite() && epsilon > 0.0) {
        return Err(SicError::InvalidEpsilon);
    }
    if !pressure.is_finite() || pressure < 0.0 {
        return Err(SicError::InvalidPressure);
    }
    Ok(delta / pressure.max(epsilon))
}

#[derive(Debug, Clone, PartialEq)]
pub struct SicResult {
    pub method: Method,
    pub label: &'static str,
    pub d1: Estimate,
    pub d2: Estimate,
    pub raw_difference: f64,
    pub raw_interval: (f64, f64),
    pub pressure: Option<f64>,
    pub pressure_source: PressureSource,
    pub normalized: Option<f64>,
    pub normalized_interval: Option<(f64, f64)>,
    pub negative_requires_review: bool,
}

pub fn compare_estimates(
    d1: Estimate,
    d2: Estimate,
    band: DemandBand,
    map: &PressureMap,
    epsilon: f64,
    method: Method,
) -> Result<SicResult, SicError> {
    if !(epsilon.is_finite() && epsilon > 0.0) {
        return Err(SicError::InvalidEpsilon);
    }
    let raw = d1.point - d2.point;
    let lo = d1.lower - d2.upper;
    let hi = d1.upper - d2.lower;
    let pressure = map.get(band);
    let (normalized, normalized_interval) = match pressure {
        Some(p) => (
            Some(normalize(raw, p, epsilon)?),
            Some((normalize(lo, p, epsilon)?, normalize(hi, p, epsilon)?)),
        ),
        None => (None, None),
    };
    Ok(SicResult {
        method,
        label: method.label(),
        d1,
        d2,
        raw_difference: raw,
        raw_interval: (lo, hi),
        pressure,
        pressure_source: map.source(),
        normalized,
        normalized_interval,
        negative_requires_review: raw < 0.0,
    })
}

/// Method A. Ok(None) means a coverage level has no tasks due, so the result is unknown.
pub fn compare_records(
    one: &CoverageRecord,
    two: &CoverageRecord,
    band: DemandBand,
    map: &PressureMap,
    epsilon: f64,
) -> Result<Option<SicResult>, SicError> {
    match (deferral_estimate(one)?, deferral_estimate(two)?) {
        (Some(a), Some(b)) => {
            compare_estimates(a, b, band, map, epsilon, Method::ObservedRate).map(Some)
        }
        _ => Ok(None),
    }
}

/// Method B. Inputs are scenario-queue outputs and are labeled `simulation`.
pub fn compare_probabilities(
    d1: f64,
    d2: f64,
    band: DemandBand,
    map: &PressureMap,
    epsilon: f64,
) -> Result<SicResult, SicError> {
    compare_estimates(Estimate::exact(d1)?, Estimate::exact(d2)?, band, map, epsilon, Method::ScenarioQueue)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sensitivity {
    pub min: f64,
    pub max: f64,
    pub relative_spread: Option<f64>,
}

pub fn scaled_pressures(base: f64, factors: &[f64]) -> Vec<f64> {
    factors.iter().map(|f| base * f).collect()
}

/// Sweeps N over candidate pressures. Ok(None) when no candidate is supplied.
pub fn sweep_pressures(
    delta: f64,
    pressures: &[f64],
    epsilon: f64,
    base_pressure: f64,
) -> Result<Option<Sensitivity>, SicError> {
    let base = normalize(delta, base_pressure, epsilon)?;
    if pressures.is_empty() {
        return Ok(None);
    }
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for p in pressures {
        let n = normalize(delta, *p, epsilon)?;
        min = min.min(n);
        max = max.max(n);
    }
    let relative_spread = if base != 0.0 { Some((max - min) / base.abs()) } else { None };
    Ok(Some(Sensitivity { min, max, relative_spread }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn default_map_and_unknown_band() {
        let m = PressureMap::engineering_default();
        assert_eq!(m.get(DemandBand::High), Some(1.5));
        assert_eq!(m.get(DemandBand::Unknown), None);
        assert_eq!(m.source(), PressureSource::EngineeringDefault);
    }

    #[test]
    fn zero_denominator_is_unknown_not_zero() {
        let r = CoverageRecord { tasks_due: 0, tasks_deferred: 0, tasks_unknown: 0 };
        assert_eq!(deferral_estimate(&r), Ok(None));
    }

    #[test]
    fn inconsistent_record_is_rejected() {
        let r = CoverageRecord { tasks_due: 3, tasks_deferred: 2, tasks_unknown: 2 };
        assert_eq!(deferral_estimate(&r), Err(SicError::InvalidRecord));
    }

    #[test]
    fn observed_method_normalizes_by_pressure() {
        let one = CoverageRecord { tasks_due: 10, tasks_deferred: 4, tasks_unknown: 0 };
        let two = CoverageRecord { tasks_due: 10, tasks_deferred: 1, tasks_unknown: 0 };
        let m = PressureMap::engineering_default();
        let r = compare_records(&one, &two, DemandBand::High, &m, 1e-6).unwrap().unwrap();
        assert!(close(r.raw_difference, 0.3));
        assert!(close(r.normalized.unwrap(), 0.2));
        assert_eq!(r.label, "field_records");
        assert!(!r.negative_requires_review);
    }

    #[test]
    fn unknown_statuses_widen_the_interval() {
        let one = CoverageRecord { tasks_due: 10, tasks_deferred: 4, tasks_unknown: 2 };
        let two = CoverageRecord { tasks_due: 10, tasks_deferred: 1, tasks_unknown: 1 };
        let m = PressureMap::engineering_default();
        let r = compare_records(&one, &two, DemandBand::Moderate, &m, 1e-6).unwrap().unwrap();
        assert!(close(r.raw_interval.0, 0.2));
        assert!(close(r.raw_interval.1, 0.5));
    }

    #[test]
    fn scenario_method_is_labeled_simulation() {
        let m = PressureMap::engineering_default();
        let r = compare_probabilities(0.4, 0.1, DemandBand::High, &m, 1e-6).unwrap();
        assert_eq!(r.label, "simulation");
        assert!(close(r.normalized.unwrap(), 0.2));
    }

    #[test]
    fn unknown_band_gives_no_normalized_value() {
        let m = PressureMap::engineering_default();
        let r = compare_probabilities(0.4, 0.1, DemandBand::Unknown, &m, 1e-6).unwrap();
        assert!(r.normalized.is_none() && r.normalized_interval.is_none());
    }

    #[test]
    fn negative_difference_is_flagged_for_review() {
        let m = PressureMap::engineering_default();
        let r = compare_probabilities(0.1, 0.3, DemandBand::Moderate, &m, 1e-6).unwrap();
        assert!(r.negative_requires_review);
    }

    #[test]
    fn epsilon_guard_and_zero_pressure() {
        let m = PressureMap::engineering_default();
        assert_eq!(compare_probabilities(0.4, 0.1, DemandBand::High, &m, 0.0), Err(SicError::InvalidEpsilon));
        let z = PressureMap::custom([0.0; 5], PressureSource::ScenarioAssumption).unwrap();
        let r = compare_probabilities(0.4, 0.1, DemandBand::High, &z, 0.01).unwrap();
        assert!(close(r.normalized.unwrap(), 30.0));
    }

    #[test]
    fn pressure_from_documented_series() {
        let vl = [2.5];
        let lo = [5.0];
        let md = [10.0, 10.0];
        let hi = [15.0];
        let vh = [20.0];
        let m = PressureMap::from_series([&vl, &lo, &md, &hi, &vh]).unwrap();
        assert!(close(m.get(DemandBand::VeryLow).unwrap(), 0.25));
        assert!(close(m.get(DemandBand::VeryHigh).unwrap(), 2.0));
        assert_eq!(m.source(), PressureSource::FieldMeasured);
        let empty: [f64; 0] = [];
        assert_eq!(PressureMap::from_series([&empty, &lo, &md, &hi, &vh]), Err(SicError::EmptySeries));
    }

    #[test]
    fn sensitivity_sweep_reports_spread() {
        let ps = scaled_pressures(1.5, &[0.5, 1.0, 1.5]);
        let s = sweep_pressures(0.3, &ps, 1e-6, 1.5).unwrap().unwrap();
        assert!(close(s.max, 0.4));
        assert!((s.min - 0.3 / 2.25).abs() < 1e-9);
        assert!((s.relative_spread.unwrap() - 4.0 / 3.0).abs() < 1e-9);
        assert_eq!(sweep_pressures(0.3, &[], 1e-6, 1.5).unwrap(), None);
    }
}
