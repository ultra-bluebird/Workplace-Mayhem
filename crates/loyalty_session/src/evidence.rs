//! Shared evidence labels and an input-quality tally.
//!
//! One label set is used across modules. An unknown label is never treated as
//! measured, assumed or safe. The tally reports input completeness and the
//! measured, assumed and unknown shares of the inputs behind a result. It
//! describes input quality only, not anyone's credibility or performance.

use crate::break_protection::Evidence as LegacyEvidence;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Evidence {
    FieldMeasured,
    FieldReported,
    DocumentSupported,
    PhotoSupported,
    EngineeringDefault,
    ScenarioAssumption,
    LabelUnverified,
    Simulation,
    Unknown,
}

pub const ALL_EVIDENCE: [Evidence; 9] = [
    Evidence::FieldMeasured,
    Evidence::FieldReported,
    Evidence::DocumentSupported,
    Evidence::PhotoSupported,
    Evidence::EngineeringDefault,
    Evidence::ScenarioAssumption,
    Evidence::LabelUnverified,
    Evidence::Simulation,
    Evidence::Unknown,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EvidenceKind {
    Measured,
    ReportedOrSupported,
    Assumed,
    Unverified,
    Unknown,
}

impl Evidence {
    pub fn as_str(self) -> &'static str {
        match self {
            Evidence::FieldMeasured => "field_measured",
            Evidence::FieldReported => "field_reported",
            Evidence::DocumentSupported => "document_supported",
            Evidence::PhotoSupported => "photo_supported",
            Evidence::EngineeringDefault => "engineering_default",
            Evidence::ScenarioAssumption => "scenario_assumption",
            Evidence::LabelUnverified => "label_unverified",
            Evidence::Simulation => "simulation",
            Evidence::Unknown => "unknown",
        }
    }

    /// Exact lowercase match only.
    pub fn parse(s: &str) -> Option<Evidence> {
        ALL_EVIDENCE.iter().copied().find(|e| e.as_str() == s)
    }

    pub fn kind(self) -> EvidenceKind {
        match self {
            Evidence::FieldMeasured => EvidenceKind::Measured,
            Evidence::FieldReported | Evidence::DocumentSupported | Evidence::PhotoSupported => {
                EvidenceKind::ReportedOrSupported
            }
            Evidence::EngineeringDefault | Evidence::ScenarioAssumption | Evidence::Simulation => {
                EvidenceKind::Assumed
            }
            Evidence::LabelUnverified => EvidenceKind::Unverified,
            Evidence::Unknown => EvidenceKind::Unknown,
        }
    }

    pub fn is_unknown(self) -> bool {
        self == Evidence::Unknown
    }
}

impl From<LegacyEvidence> for Evidence {
    fn from(e: LegacyEvidence) -> Self {
        match e {
            LegacyEvidence::FieldReported => Evidence::FieldReported,
            LegacyEvidence::DocumentSupported => Evidence::DocumentSupported,
            LegacyEvidence::ScenarioAssumption => Evidence::ScenarioAssumption,
            LegacyEvidence::Unknown => Evidence::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EvidenceTally {
    pub measured: usize,
    pub reported_or_supported: usize,
    pub assumed: usize,
    pub unverified: usize,
    pub unknown: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EvidenceFractions {
    pub input_completeness: Option<f64>,
    pub measured: Option<f64>,
    pub reported_or_supported: Option<f64>,
    pub assumed: Option<f64>,
    pub unverified: Option<f64>,
    pub unknown: Option<f64>,
}

impl EvidenceTally {
    pub fn add(&mut self, e: Evidence) {
        match e.kind() {
            EvidenceKind::Measured => self.measured += 1,
            EvidenceKind::ReportedOrSupported => self.reported_or_supported += 1,
            EvidenceKind::Assumed => self.assumed += 1,
            EvidenceKind::Unverified => self.unverified += 1,
            EvidenceKind::Unknown => self.unknown += 1,
        }
    }

    pub fn total(&self) -> usize {
        self.measured + self.reported_or_supported + self.assumed + self.unverified + self.unknown
    }

    /// All fractions are None when nothing was tallied (unknown, not zero).
    pub fn fractions(&self) -> EvidenceFractions {
        let total = self.total();
        if total == 0 {
            return EvidenceFractions {
                input_completeness: None,
                measured: None,
                reported_or_supported: None,
                assumed: None,
                unverified: None,
                unknown: None,
            };
        }
        let t = total as f64;
        EvidenceFractions {
            input_completeness: Some((total - self.unknown) as f64 / t),
            measured: Some(self.measured as f64 / t),
            reported_or_supported: Some(self.reported_or_supported as f64 / t),
            assumed: Some(self.assumed as f64 / t),
            unverified: Some(self.unverified as f64 / t),
            unknown: Some(self.unknown as f64 / t),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_round_trip_and_are_unique() {
        for e in ALL_EVIDENCE {
            assert_eq!(Evidence::parse(e.as_str()), Some(e));
        }
        for (i, a) in ALL_EVIDENCE.iter().enumerate() {
            for b in ALL_EVIDENCE.iter().skip(i + 1) {
                assert_ne!(a.as_str(), b.as_str());
            }
        }
        assert_eq!(Evidence::parse("FIELD_MEASURED"), None);
        assert_eq!(Evidence::parse(""), None);
    }

    #[test]
    fn kinds_never_blur_unknown_with_other_labels() {
        for e in ALL_EVIDENCE {
            assert_eq!(e.kind() == EvidenceKind::Unknown, e == Evidence::Unknown);
            assert_eq!(e.is_unknown(), e == Evidence::Unknown);
        }
        assert_eq!(Evidence::FieldMeasured.kind(), EvidenceKind::Measured);
        assert_eq!(Evidence::PhotoSupported.kind(), EvidenceKind::ReportedOrSupported);
        assert_eq!(Evidence::EngineeringDefault.kind(), EvidenceKind::Assumed);
        assert_eq!(Evidence::Simulation.kind(), EvidenceKind::Assumed);
        assert_eq!(Evidence::LabelUnverified.kind(), EvidenceKind::Unverified);
    }

    #[test]
    fn legacy_labels_convert_without_loss() {
        assert_eq!(Evidence::from(LegacyEvidence::FieldReported), Evidence::FieldReported);
        assert_eq!(Evidence::from(LegacyEvidence::DocumentSupported), Evidence::DocumentSupported);
        assert_eq!(Evidence::from(LegacyEvidence::ScenarioAssumption), Evidence::ScenarioAssumption);
        assert_eq!(Evidence::from(LegacyEvidence::Unknown), Evidence::Unknown);
    }

    #[test]
    fn empty_tally_is_unknown_not_zero() {
        let f = EvidenceTally::default().fractions();
        assert!(f.input_completeness.is_none() && f.unknown.is_none() && f.measured.is_none());
    }

    #[test]
    fn tally_fractions_add_up() {
        let mut t = EvidenceTally::default();
        for e in [
            Evidence::FieldMeasured,
            Evidence::FieldReported,
            Evidence::ScenarioAssumption,
            Evidence::Unknown,
        ] {
            t.add(e);
        }
        assert_eq!(t.total(), 4);
        let f = t.fractions();
        assert_eq!(f.input_completeness, Some(0.75));
        assert_eq!(f.measured, Some(0.25));
        assert_eq!(f.unknown, Some(0.25));
        let sum = f.measured.unwrap()
            + f.reported_or_supported.unwrap()
            + f.assumed.unwrap()
            + f.unverified.unwrap()
            + f.unknown.unwrap();
        assert!((sum - 1.0).abs() < 1e-12);
    }
}
