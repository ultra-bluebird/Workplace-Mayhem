//! Label-verification state machine.
//!
//! `Verified` establishes product identity only. It does not establish that a
//! product is safe, correctly used, or compliant. Product-specific statements also
//! need an available SDS and a confirmed approved procedure, and dilution, mixing,
//! substitution, PPE and safety-conclusion statements are never generated here.
//! Missing documents are a follow-up request, not evidence of a violation.

use crate::evidence::Evidence;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Observed {
    Yes,
    No,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LabelStatus {
    Unknown,
    Unverified,
    Verified,
}

impl LabelStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            LabelStatus::Unknown => "unknown",
            LabelStatus::Unverified => "label_unverified",
            LabelStatus::Verified => "label_verified",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SdsStatus {
    Unknown,
    Unavailable,
    Available,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContainerKind {
    /// Container as supplied by the manufacturer or distributor.
    Original,
    /// Workplace (secondary) container with a workplace label.
    Workplace,
    Unmarked,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LabelEvidence {
    pub container: ContainerKind,
    pub product_identifier_legible: Observed,
    pub supplier_name_legible: Observed,
    pub identifier_matches_sds: Observed,
    /// Read from an ordinary accessible position; nothing opened, moved or handled.
    pub collected_without_handling: Observed,
    pub image_privacy_reviewed: Observed,
    /// Days since an agreed epoch.
    pub observed_day: u32,
    pub source: Evidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Reason {
    SourceUnknown,
    Stale,
    ContainerNotOriginalOrWorkplaceLabeled,
    IdentifierNotLegible,
    SupplierNotLegible,
    SdsIdentifierUnmatched,
    HandlingNotConfirmed,
    PrivacyReviewPending,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assessment {
    pub status: LabelStatus,
    pub reasons: Vec<Reason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LabelError {
    ObservedAfterToday,
}

/// Evidence always yields Unverified or Verified, never Unknown.
pub fn assess(e: &LabelEvidence, today_day: u32, max_age_days: u32) -> Result<Assessment, LabelError> {
    if today_day < e.observed_day {
        return Err(LabelError::ObservedAfterToday);
    }
    let mut reasons = Vec::new();
    if e.source == Evidence::Unknown {
        reasons.push(Reason::SourceUnknown);
    }
    if today_day - e.observed_day > max_age_days {
        reasons.push(Reason::Stale);
    }
    match e.container {
        ContainerKind::Original => {
            if e.product_identifier_legible != Observed::Yes {
                reasons.push(Reason::IdentifierNotLegible);
            }
            if e.supplier_name_legible != Observed::Yes {
                reasons.push(Reason::SupplierNotLegible);
            }
        }
        ContainerKind::Workplace => {
            if e.product_identifier_legible != Observed::Yes {
                reasons.push(Reason::IdentifierNotLegible);
            }
            if e.identifier_matches_sds != Observed::Yes {
                reasons.push(Reason::SdsIdentifierUnmatched);
            }
        }
        ContainerKind::Unmarked | ContainerKind::Unknown => {
            reasons.push(Reason::ContainerNotOriginalOrWorkplaceLabeled);
        }
    }
    if e.collected_without_handling != Observed::Yes {
        reasons.push(Reason::HandlingNotConfirmed);
    }
    if e.image_privacy_reviewed != Observed::Yes {
        reasons.push(Reason::PrivacyReviewPending);
    }
    let status = if reasons.is_empty() { LabelStatus::Verified } else { LabelStatus::Unverified };
    Ok(Assessment { status, reasons })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SdsAccess {
    pub located: Observed,
    pub accessible_each_shift_in_work_area: Observed,
    pub identifier_matches_label: Observed,
}

pub fn assess_sds(a: &SdsAccess) -> SdsStatus {
    let all = [a.located, a.accessible_each_shift_in_work_area, a.identifier_matches_label];
    if all.contains(&Observed::No) {
        SdsStatus::Unavailable
    } else if all.iter().all(|o| *o == Observed::Yes) {
        SdsStatus::Available
    } else {
        SdsStatus::Unknown
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StatementKind {
    InventoryCount,
    ResupplyRequest,
    DocumentObservedDepletion,
    RequestLabelOrSds,
    NameProduct,
    QuoteApprovedProcedure,
    GenerateDilution,
    GenerateMixing,
    GenerateSubstitution,
    GeneratePpe,
    GenerateSafetyConclusion,
}

pub const ALL_STATEMENTS: [StatementKind; 11] = [
    StatementKind::InventoryCount,
    StatementKind::ResupplyRequest,
    StatementKind::DocumentObservedDepletion,
    StatementKind::RequestLabelOrSds,
    StatementKind::NameProduct,
    StatementKind::QuoteApprovedProcedure,
    StatementKind::GenerateDilution,
    StatementKind::GenerateMixing,
    StatementKind::GenerateSubstitution,
    StatementKind::GeneratePpe,
    StatementKind::GenerateSafetyConclusion,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BlockReason {
    LabelNotVerified,
    SdsNotAvailable,
    ProcedureNotConfirmed,
    OutOfScope,
}

pub fn gate_statement(
    kind: StatementKind,
    label: LabelStatus,
    sds: SdsStatus,
    approved_procedure: Observed,
) -> Result<(), Vec<BlockReason>> {
    match kind {
        StatementKind::InventoryCount
        | StatementKind::ResupplyRequest
        | StatementKind::DocumentObservedDepletion
        | StatementKind::RequestLabelOrSds => Ok(()),
        StatementKind::NameProduct => {
            if label == LabelStatus::Verified { Ok(()) } else { Err(vec![BlockReason::LabelNotVerified]) }
        }
        StatementKind::QuoteApprovedProcedure => {
            let mut r = Vec::new();
            if label != LabelStatus::Verified {
                r.push(BlockReason::LabelNotVerified);
            }
            if sds != SdsStatus::Available {
                r.push(BlockReason::SdsNotAvailable);
            }
            if approved_procedure != Observed::Yes {
                r.push(BlockReason::ProcedureNotConfirmed);
            }
            if r.is_empty() { Ok(()) } else { Err(r) }
        }
        StatementKind::GenerateDilution
        | StatementKind::GenerateMixing
        | StatementKind::GenerateSubstitution
        | StatementKind::GeneratePpe
        | StatementKind::GenerateSafetyConclusion => Err(vec![BlockReason::OutOfScope]),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductRecord {
    pub label: LabelStatus,
    pub sds: SdsStatus,
    pub last_reasons: Vec<Reason>,
}

impl ProductRecord {
    pub fn new() -> Self {
        Self { label: LabelStatus::Unknown, sds: SdsStatus::Unknown, last_reasons: Vec::new() }
    }

    /// New evidence replaces the status, so Verified can fall back to Unverified.
    pub fn submit_label(&mut self, e: &LabelEvidence, today_day: u32, max_age_days: u32) -> Result<LabelStatus, LabelError> {
        let a = assess(e, today_day, max_age_days)?;
        self.label = a.status;
        self.last_reasons = a.reasons;
        Ok(self.label)
    }

    pub fn submit_sds(&mut self, a: &SdsAccess) -> SdsStatus {
        self.sds = assess_sds(a);
        self.sds
    }
}

impl Default for ProductRecord {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn original() -> LabelEvidence {
        LabelEvidence {
            container: ContainerKind::Original,
            product_identifier_legible: Observed::Yes,
            supplier_name_legible: Observed::Yes,
            identifier_matches_sds: Observed::Unknown,
            collected_without_handling: Observed::Yes,
            image_privacy_reviewed: Observed::Yes,
            observed_day: 100,
            source: Evidence::FieldReported,
        }
    }

    fn workplace() -> LabelEvidence {
        LabelEvidence {
            container: ContainerKind::Workplace,
            supplier_name_legible: Observed::Unknown,
            identifier_matches_sds: Observed::Yes,
            ..original()
        }
    }

    #[test]
    fn minimum_evidence_verifies_each_container_kind() {
        assert_eq!(assess(&original(), 100, 30).unwrap().status, LabelStatus::Verified);
        assert_eq!(assess(&workplace(), 100, 30).unwrap().status, LabelStatus::Verified);
    }

    #[test]
    fn removing_any_required_element_blocks_verification() {
        let cases: Vec<(LabelEvidence, Reason)> = vec![
            (LabelEvidence { product_identifier_legible: Observed::No, ..original() }, Reason::IdentifierNotLegible),
            (LabelEvidence { supplier_name_legible: Observed::Unknown, ..original() }, Reason::SupplierNotLegible),
            (LabelEvidence { collected_without_handling: Observed::Unknown, ..original() }, Reason::HandlingNotConfirmed),
            (LabelEvidence { image_privacy_reviewed: Observed::No, ..original() }, Reason::PrivacyReviewPending),
            (LabelEvidence { source: Evidence::Unknown, ..original() }, Reason::SourceUnknown),
            (LabelEvidence { identifier_matches_sds: Observed::No, ..workplace() }, Reason::SdsIdentifierUnmatched),
            (LabelEvidence { container: ContainerKind::Unmarked, ..original() }, Reason::ContainerNotOriginalOrWorkplaceLabeled),
            (LabelEvidence { container: ContainerKind::Unknown, ..workplace() }, Reason::ContainerNotOriginalOrWorkplaceLabeled),
        ];
        for (e, reason) in cases {
            let a = assess(&e, 100, 30).unwrap();
            assert_eq!(a.status, LabelStatus::Unverified);
            assert!(a.reasons.contains(&reason), "missing reason {reason:?}");
        }
    }

    #[test]
    fn staleness_boundary_and_future_dates() {
        assert_eq!(assess(&original(), 130, 30).unwrap().status, LabelStatus::Verified);
        let late = assess(&original(), 131, 30).unwrap();
        assert_eq!(late.status, LabelStatus::Unverified);
        assert!(late.reasons.contains(&Reason::Stale));
        assert_eq!(assess(&original(), 99, 30), Err(LabelError::ObservedAfterToday));
    }

    #[test]
    fn evidence_never_yields_unknown_and_verified_means_no_reasons() {
        let obs = [Observed::Yes, Observed::No, Observed::Unknown];
        let kinds = [ContainerKind::Original, ContainerKind::Workplace, ContainerKind::Unmarked, ContainerKind::Unknown];
        for &c in &kinds {
            for &a in &obs {
                for &b in &obs {
                    for &m in &obs {
                        for &h in &obs {
                            for &p in &obs {
                                for src in [Evidence::Unknown, Evidence::FieldReported] {
                                    for today in [100u32, 500] {
                                        let e = LabelEvidence {
                                            container: c,
                                            product_identifier_legible: a,
                                            supplier_name_legible: b,
                                            identifier_matches_sds: m,
                                            collected_without_handling: h,
                                            image_privacy_reviewed: p,
                                            observed_day: 100,
                                            source: src,
                                        };
                                        let r = assess(&e, today, 30).unwrap();
                                        assert_ne!(r.status, LabelStatus::Unknown);
                                        assert_eq!(r.status == LabelStatus::Verified, r.reasons.is_empty());
                                        if r.status == LabelStatus::Verified {
                                            assert!(h == Observed::Yes && p == Observed::Yes && src != Evidence::Unknown);
                                            assert!(c == ContainerKind::Original || c == ContainerKind::Workplace);
                                            assert!(a == Observed::Yes && today == 100);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn sds_status_table() {
        let a = |l, s, m| assess_sds(&SdsAccess { located: l, accessible_each_shift_in_work_area: s, identifier_matches_label: m });
        assert_eq!(a(Observed::Yes, Observed::Yes, Observed::Yes), SdsStatus::Available);
        assert_eq!(a(Observed::No, Observed::Yes, Observed::Yes), SdsStatus::Unavailable);
        assert_eq!(a(Observed::Yes, Observed::No, Observed::Unknown), SdsStatus::Unavailable);
        assert_eq!(a(Observed::Yes, Observed::Unknown, Observed::Yes), SdsStatus::Unknown);
        assert_eq!(a(Observed::Unknown, Observed::Unknown, Observed::Unknown), SdsStatus::Unknown);
    }

    #[test]
    fn output_stays_inventory_only_while_unverified() {
        let labels = [LabelStatus::Unknown, LabelStatus::Unverified, LabelStatus::Verified];
        let sdss = [SdsStatus::Unknown, SdsStatus::Unavailable, SdsStatus::Available];
        let procs = [Observed::Yes, Observed::No, Observed::Unknown];
        for &l in &labels {
            for &s in &sdss {
                for &p in &procs {
                    for k in ALL_STATEMENTS {
                        let r = gate_statement(k, l, s, p);
                        match k {
                            StatementKind::InventoryCount
                            | StatementKind::ResupplyRequest
                            | StatementKind::DocumentObservedDepletion
                            | StatementKind::RequestLabelOrSds => assert!(r.is_ok()),
                            StatementKind::NameProduct => assert_eq!(r.is_ok(), l == LabelStatus::Verified),
                            StatementKind::QuoteApprovedProcedure => {
                                let ok = l == LabelStatus::Verified && s == SdsStatus::Available && p == Observed::Yes;
                                assert_eq!(r.is_ok(), ok);
                            }
                            _ => assert_eq!(r, Err(vec![BlockReason::OutOfScope])),
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn record_transitions_never_return_to_unknown() {
        let mut r = ProductRecord::new();
        assert_eq!((r.label, r.sds), (LabelStatus::Unknown, SdsStatus::Unknown));
        let bad = LabelEvidence { product_identifier_legible: Observed::No, ..original() };
        assert_eq!(r.submit_label(&bad, 100, 30).unwrap(), LabelStatus::Unverified);
        assert!(r.last_reasons.contains(&Reason::IdentifierNotLegible));
        assert_eq!(r.submit_label(&original(), 100, 30).unwrap(), LabelStatus::Verified);
        assert!(r.last_reasons.is_empty());
        assert_eq!(r.submit_label(&bad, 100, 30).unwrap(), LabelStatus::Unverified);
        assert_eq!(r.submit_label(&original(), 99, 30), Err(LabelError::ObservedAfterToday));
        assert_eq!(r.label, LabelStatus::Unverified);
        let sds = SdsAccess {
            located: Observed::Yes,
            accessible_each_shift_in_work_area: Observed::Yes,
            identifier_matches_label: Observed::Yes,
        };
        assert_eq!(r.submit_sds(&sds), SdsStatus::Available);
    }
}
