//! Break-protection constraint for aggregate capacity models.
//!
//! Protected minutes (meals, restroom, water, rest, relief) are never counted
//! as labor capacity, and no output may reduce them. Records hold aggregate
//! role counts and minutes only: no names, identifiers or schedules. A
//! step-away without a recorded relief arrangement is a reported, unverified
//! condition, not a finding about staffing, policy or any person.

use serde_json::{json, Value};

pub const TIMEZONE: &str = "America/Phoenix";
/// Engineering default (not a legal threshold): below this role count an
/// aggregate may identify individuals, so it stays internal-only.
pub const INTERNAL_ONLY_BELOW_ROLE_COUNT: u32 = 5;
pub const MAX_PERIOD_LABEL_LEN: usize = 64;

/// Sorted. The record schema may contain exactly these keys.
pub const ALLOWED_KEYS: [&str; 11] = [
    "period_label",
    "protected_minutes",
    "protected_source",
    "relief_arrangement",
    "relief_source",
    "role_count",
    "sharing_class",
    "step_away_events",
    "timezone",
    "uncovered_step_away_events",
    "window_minutes",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evidence {
    FieldReported,
    DocumentSupported,
    ScenarioAssumption,
    Unknown,
}

impl Evidence {
    pub fn as_str(self) -> &'static str {
        match self {
            Evidence::FieldReported => "field_reported",
            Evidence::DocumentSupported => "document_supported",
            Evidence::ScenarioAssumption => "scenario_assumption",
            Evidence::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReliefStatus {
    Recorded,
    NotRecorded,
    Unknown,
}

impl ReliefStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            ReliefStatus::Recorded => "recorded",
            ReliefStatus::NotRecorded => "not_recorded",
            ReliefStatus::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sharing {
    InternalOnly,
    ReviewRequired,
}

impl Sharing {
    pub fn as_str(self) -> &'static str {
        match self {
            Sharing::InternalOnly => "internal_only",
            Sharing::ReviewRequired => "review_required",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReliefRecord {
    /// Non-identifying period text, for example "date and time window".
    pub period_label: String,
    pub window_minutes: u32,
    pub role_count: u32,
    pub protected_minutes: Option<u32>,
    pub protected_source: Evidence,
    pub relief: ReliefStatus,
    pub relief_source: Evidence,
    pub step_away_events: Option<u32>,
    pub uncovered_step_away_events: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordError {
    EmptyPeriodLabel,
    PeriodLabelTooLong,
    ZeroWindow,
    ZeroRoleCount,
    UncoveredWithoutEvents,
    UncoveredExceedsEvents,
    ReliefEvidenceMismatch,
    ProtectedSourceMismatch,
}

pub fn validate_record(r: &ReliefRecord) -> Result<(), RecordError> {
    if r.period_label.trim().is_empty() {
        return Err(RecordError::EmptyPeriodLabel);
    }
    if r.period_label.len() > MAX_PERIOD_LABEL_LEN {
        return Err(RecordError::PeriodLabelTooLong);
    }
    if r.window_minutes == 0 {
        return Err(RecordError::ZeroWindow);
    }
    if r.role_count == 0 {
        return Err(RecordError::ZeroRoleCount);
    }
    match (r.step_away_events, r.uncovered_step_away_events) {
        (None, Some(_)) => return Err(RecordError::UncoveredWithoutEvents),
        (Some(e), Some(u)) if u > e => return Err(RecordError::UncoveredExceedsEvents),
        _ => {}
    }
    match r.relief {
        ReliefStatus::Recorded if r.relief_source == Evidence::Unknown => {
            return Err(RecordError::ReliefEvidenceMismatch)
        }
        ReliefStatus::Unknown if r.relief_source != Evidence::Unknown => {
            return Err(RecordError::ReliefEvidenceMismatch)
        }
        _ => {}
    }
    match (r.protected_minutes, r.protected_source) {
        (Some(_), Evidence::Unknown) | (None, Evidence::FieldReported)
        | (None, Evidence::DocumentSupported) | (None, Evidence::ScenarioAssumption) => {
            return Err(RecordError::ProtectedSourceMismatch)
        }
        _ => {}
    }
    Ok(())
}

/// Never returns a shareable class: sharing needs separate human review.
pub fn sharing_class(r: &ReliefRecord) -> Sharing {
    if r.role_count < INTERNAL_ONLY_BELOW_ROLE_COUNT {
        Sharing::InternalOnly
    } else {
        Sharing::ReviewRequired
    }
}

pub fn status_note(r: &ReliefRecord) -> &'static str {
    match r.relief_source {
        Evidence::FieldReported => "reported, not independently verified",
        Evidence::DocumentSupported => "document-supported; currency not verified",
        Evidence::ScenarioAssumption => "scenario assumption, not an observation",
        Evidence::Unknown => "unknown",
    }
}

pub fn to_json(r: &ReliefRecord) -> Result<Value, RecordError> {
    validate_record(r)?;
    Ok(json!({
        "period_label": r.period_label,
        "timezone": TIMEZONE,
        "window_minutes": r.window_minutes,
        "role_count": r.role_count,
        "protected_minutes": r.protected_minutes,
        "protected_source": r.protected_source.as_str(),
        "relief_arrangement": r.relief.as_str(),
        "relief_source": r.relief_source.as_str(),
        "step_away_events": r.step_away_events,
        "uncovered_step_away_events": r.uncovered_step_away_events,
        "sharing_class": sharing_class(r).as_str(),
    }))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapacityError {
    Overcommitted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capacity {
    pub gross_minutes: u64,
    pub protected_minutes: Option<u32>,
    pub unavailable_minutes: u32,
    /// None when protected minutes are unknown. Never defaults to gross or zero.
    pub available_minutes: Option<u64>,
}

/// gross = window x roles; available = gross - protected - other unavailable.
/// `unavailable_minutes` must not repeat protected minutes.
pub fn net_capacity(
    window_minutes: u32,
    role_count: u32,
    protected: Option<u32>,
    unavailable_minutes: u32,
) -> Result<Capacity, CapacityError> {
    let gross = window_minutes as u64 * role_count as u64;
    let available = match protected {
        Some(p) => {
            let held = p as u64 + unavailable_minutes as u64;
            if held > gross {
                return Err(CapacityError::Overcommitted);
            }
            Some(gross - held)
        }
        None => None,
    };
    Ok(Capacity {
        gross_minutes: gross,
        protected_minutes: protected,
        unavailable_minutes,
        available_minutes: available,
    })
}

pub fn capacity_for(r: &ReliefRecord, unavailable_minutes: u32) -> Result<Capacity, CapacityError> {
    net_capacity(r.window_minutes, r.role_count, r.protected_minutes, unavailable_minutes)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapacityOutput {
    pub gross_minutes: u64,
    pub protected_requested: u32,
    pub protected_reserved: u32,
    pub available_for_tasks: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Violation {
    ProtectedReduced,
    ProtectedCountedAsCapacity,
}

pub fn output_from(c: &Capacity) -> Option<CapacityOutput> {
    match (c.protected_minutes, c.available_minutes) {
        (Some(p), Some(a)) => Some(CapacityOutput {
            gross_minutes: c.gross_minutes,
            protected_requested: p,
            protected_reserved: p,
            available_for_tasks: a,
        }),
        _ => None,
    }
}

/// Rejects any capacity output that reduces protected minutes or counts them as capacity.
pub fn validate_output(o: &CapacityOutput) -> Result<(), Violation> {
    if o.protected_reserved < o.protected_requested {
        return Err(Violation::ProtectedReduced);
    }
    if o.available_for_tasks.saturating_add(o.protected_reserved as u64) > o.gross_minutes {
        return Err(Violation::ProtectedCountedAsCapacity);
    }
    Ok(())
}

/// A scenario may not shorten protected minutes below the baseline; it may extend them.
pub fn check_scenario(baseline_protected: u32, scenario_protected: u32) -> Result<(), Violation> {
    if scenario_protected < baseline_protected {
        Err(Violation::ProtectedReduced)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record() -> ReliefRecord {
        ReliefRecord {
            period_label: "2026-10-07 evening window".to_string(),
            window_minutes: 180,
            role_count: 2,
            protected_minutes: Some(30),
            protected_source: Evidence::ScenarioAssumption,
            relief: ReliefStatus::NotRecorded,
            relief_source: Evidence::FieldReported,
            step_away_events: Some(3),
            uncovered_step_away_events: Some(1),
        }
    }

    #[test]
    fn json_schema_has_exactly_the_allowed_keys() {
        let v = to_json(&record()).unwrap();
        let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        keys.sort();
        let mut allowed = ALLOWED_KEYS.to_vec();
        allowed.sort();
        assert_eq!(keys, allowed);
        assert_eq!(v["timezone"], "America/Phoenix");
        assert_eq!(v["relief_arrangement"], "not_recorded");
    }

    #[test]
    fn unknown_values_stay_null_not_zero() {
        let mut r = record();
        r.protected_minutes = None;
        r.protected_source = Evidence::Unknown;
        r.step_away_events = None;
        r.uncovered_step_away_events = None;
        let v = to_json(&r).unwrap();
        assert!(v["protected_minutes"].is_null() && v["step_away_events"].is_null());
    }

    #[test]
    fn record_validation_rules() {
        let mut r = record();
        r.period_label = "  ".into();
        assert_eq!(validate_record(&r), Err(RecordError::EmptyPeriodLabel));
        let mut r = record();
        r.period_label = "x".repeat(65);
        assert_eq!(validate_record(&r), Err(RecordError::PeriodLabelTooLong));
        let mut r = record();
        r.window_minutes = 0;
        assert_eq!(validate_record(&r), Err(RecordError::ZeroWindow));
        let mut r = record();
        r.role_count = 0;
        assert_eq!(validate_record(&r), Err(RecordError::ZeroRoleCount));
        let mut r = record();
        r.step_away_events = None;
        assert_eq!(validate_record(&r), Err(RecordError::UncoveredWithoutEvents));
        let mut r = record();
        r.uncovered_step_away_events = Some(9);
        assert_eq!(validate_record(&r), Err(RecordError::UncoveredExceedsEvents));
        let mut r = record();
        r.relief = ReliefStatus::Recorded;
        r.relief_source = Evidence::Unknown;
        assert_eq!(validate_record(&r), Err(RecordError::ReliefEvidenceMismatch));
        let mut r = record();
        r.relief = ReliefStatus::Unknown;
        assert_eq!(validate_record(&r), Err(RecordError::ReliefEvidenceMismatch));
        let mut r = record();
        r.protected_source = Evidence::Unknown;
        assert_eq!(validate_record(&r), Err(RecordError::ProtectedSourceMismatch));
    }

    #[test]
    fn small_role_counts_stay_internal_only() {
        let mut r = record();
        assert_eq!(sharing_class(&r), Sharing::InternalOnly);
        r.role_count = 5;
        assert_eq!(sharing_class(&r), Sharing::ReviewRequired);
        assert_eq!(status_note(&record()), "reported, not independently verified");
    }

    #[test]
    fn protected_minutes_are_removed_from_capacity() {
        let c = capacity_for(&record(), 0).unwrap();
        assert_eq!(c.gross_minutes, 360);
        assert_eq!(c.available_minutes, Some(330));
        let with_other = capacity_for(&record(), 20).unwrap();
        assert_eq!(with_other.available_minutes, Some(310));
    }

    #[test]
    fn unknown_protected_minutes_give_unknown_capacity() {
        let c = net_capacity(180, 2, None, 0).unwrap();
        assert_eq!(c.available_minutes, None);
        assert_eq!(output_from(&c), None);
    }

    #[test]
    fn overcommitted_window_is_an_error_not_a_clamp() {
        assert_eq!(net_capacity(10, 1, Some(8), 5), Err(CapacityError::Overcommitted));
    }

    #[test]
    fn output_schema_rejects_reduced_or_counted_protected_minutes() {
        let good = output_from(&capacity_for(&record(), 0).unwrap()).unwrap();
        assert_eq!(validate_output(&good), Ok(()));
        let reduced = CapacityOutput { protected_reserved: 10, ..good };
        assert_eq!(validate_output(&reduced), Err(Violation::ProtectedReduced));
        let counted = CapacityOutput { available_for_tasks: 360, ..good };
        assert_eq!(validate_output(&counted), Err(Violation::ProtectedCountedAsCapacity));
    }

    #[test]
    fn scenarios_cannot_shorten_protected_minutes() {
        assert_eq!(check_scenario(30, 20), Err(Violation::ProtectedReduced));
        assert_eq!(check_scenario(30, 30), Ok(()));
        assert_eq!(check_scenario(30, 45), Ok(()));
    }
}
