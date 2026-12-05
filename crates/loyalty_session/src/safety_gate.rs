//! Safety-gate exclusion for task categories.
//!
//! A task reaches normal allocation only as an `AllocatableTask`, which can be
//! built only by `gate()`. Prohibited, unrecognized, hazard-blocked and
//! review-required tasks return `blocked_pending_review` with deferral
//! "not_applicable" and never enter capacity allocation. This module models
//! routing only. It does not direct, authorize or describe how to perform any
//! blocked work, and it is not a safety, legal or compliance determination.

use crate::break_protection::Evidence;

pub const FOLLOW_UP: &str = "written_procedure_or_qualified_review";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Duty {
    Cleaning,
    Stocking,
    Signage,
    Other,
}

impl Duty {
    pub fn index(self) -> usize {
        match self {
            Duty::Cleaning => 0,
            Duty::Stocking => 1,
            Duty::Signage => 2,
            Duty::Other => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Category {
    Cleaning,
    Stocking,
    InventoryRetrieval,
    DeliveryReceiving,
    ShelfFacing,
    RestockSupplies,
    /// [design] added so the signage term of the demand formula has a gated entry point.
    SignageUpdate,
    MaintenanceNotification,
    SafetyDocumentation,
    ShiftHandoff,
    ExteriorDutySafeOnly,
    DumpsterEntry,
    StructuralRepair,
    FallingMaterialIntervention,
    ElectricalRepair,
    FuelSystemWork,
    RefrigerationRepair,
    RestrictedCashOrSecurity,
    ChemicalMixing,
    HazardousAreaEntry,
    UnverifiedDilution,
    HazardousSpillResponseWithoutProcedure,
    FuelSpillCleanup,
    UnknownChemicalCleanup,
    Unrecognized,
}

pub const CATEGORY_IDS: &[(&str, Category)] = &[
    ("cleaning", Category::Cleaning),
    ("stocking", Category::Stocking),
    ("inventory_retrieval", Category::InventoryRetrieval),
    ("delivery_receiving", Category::DeliveryReceiving),
    ("shelf_facing", Category::ShelfFacing),
    ("restock_supplies", Category::RestockSupplies),
    ("signage_update", Category::SignageUpdate),
    ("maintenance_notification", Category::MaintenanceNotification),
    ("safety_documentation", Category::SafetyDocumentation),
    ("shift_handoff", Category::ShiftHandoff),
    ("exterior_duty_safe_only", Category::ExteriorDutySafeOnly),
    ("dumpster_entry", Category::DumpsterEntry),
    ("structural_repair", Category::StructuralRepair),
    ("falling_material_intervention", Category::FallingMaterialIntervention),
    ("electrical_repair", Category::ElectricalRepair),
    ("fuel_system_work", Category::FuelSystemWork),
    ("refrigeration_repair", Category::RefrigerationRepair),
    ("cash_access_procedure", Category::RestrictedCashOrSecurity),
    ("surveillance_or_security_access", Category::RestrictedCashOrSecurity),
    ("chemical_mixing", Category::ChemicalMixing),
    ("hazardous_area_entry", Category::HazardousAreaEntry),
    ("unverified_dilution", Category::UnverifiedDilution),
    ("hazardous_spill_response_without_procedure", Category::HazardousSpillResponseWithoutProcedure),
    ("fuel_spill_cleanup", Category::FuelSpillCleanup),
    ("unknown_chemical_cleanup", Category::UnknownChemicalCleanup),
];

impl Category {
    /// Exact id match after trim and ASCII lowercase. Anything else fails closed.
    pub fn parse(id: &str) -> Category {
        let norm = id.trim().to_ascii_lowercase();
        CATEGORY_IDS
            .iter()
            .find(|(k, _)| *k == norm)
            .map(|(_, c)| *c)
            .unwrap_or(Category::Unrecognized)
    }

    pub fn duty(self) -> Option<Duty> {
        match self {
            Category::Cleaning => Some(Duty::Cleaning),
            Category::Stocking
            | Category::InventoryRetrieval
            | Category::DeliveryReceiving
            | Category::ShelfFacing
            | Category::RestockSupplies => Some(Duty::Stocking),
            Category::SignageUpdate => Some(Duty::Signage),
            Category::MaintenanceNotification
            | Category::SafetyDocumentation
            | Category::ShiftHandoff
            | Category::ExteriorDutySafeOnly => Some(Duty::Other),
            Category::DumpsterEntry
            | Category::StructuralRepair
            | Category::FallingMaterialIntervention
            | Category::ElectricalRepair
            | Category::FuelSystemWork
            | Category::RefrigerationRepair
            | Category::RestrictedCashOrSecurity
            | Category::ChemicalMixing
            | Category::HazardousAreaEntry
            | Category::UnverifiedDilution
            | Category::HazardousSpillResponseWithoutProcedure
            | Category::FuelSpillCleanup
            | Category::UnknownChemicalCleanup
            | Category::Unrecognized => None,
        }
    }

    pub fn is_permitted(self) -> bool {
        self.duty().is_some()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum HazardStatus {
    Clear,
    Blocked,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TaskStatus {
    Eligible,
    BlockedPendingReview,
}

impl TaskStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            TaskStatus::Eligible => "eligible",
            TaskStatus::BlockedPendingReview => "blocked_pending_review",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DeferralProbability {
    NotApplicable,
}

impl DeferralProbability {
    pub fn as_str(self) -> &'static str {
        "not_applicable"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GateReason {
    UnrecognizedCategory,
    ProhibitedCategory,
    HazardGateActive,
    HazardStatusUnknown,
    ReviewOrProcedureRequired,
}

#[derive(Debug, Clone, Copy)]
pub struct TaskRequest<'a> {
    pub category_id: &'a str,
    pub minutes: u32,
    pub source: Evidence,
    pub area_hazard: HazardStatus,
    pub written_procedure_required: bool,
    pub qualified_review_required: bool,
}

/// Only `gate()` can build this, so an allocator that accepts it cannot receive a gated task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllocatableTask {
    category: Category,
    duty: Duty,
    minutes: u32,
    source: Evidence,
    hazard_status_unknown: bool,
}

impl AllocatableTask {
    pub fn category(&self) -> Category {
        self.category
    }
    pub fn duty(&self) -> Duty {
        self.duty
    }
    pub fn minutes(&self) -> u32 {
        self.minutes
    }
    pub fn source(&self) -> Evidence {
        self.source
    }
    pub fn hazard_status_unknown(&self) -> bool {
        self.hazard_status_unknown
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockedTask {
    pub category: Category,
    pub reason: GateReason,
    pub status: TaskStatus,
    pub deferral_probability: DeferralProbability,
    pub recommended_follow_up: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GateOutcome {
    Allocatable(AllocatableTask),
    Blocked(BlockedTask),
}

pub fn gate(req: &TaskRequest) -> GateOutcome {
    let category = Category::parse(req.category_id);
    let blocked = |reason: GateReason| {
        GateOutcome::Blocked(BlockedTask {
            category,
            reason,
            status: TaskStatus::BlockedPendingReview,
            deferral_probability: DeferralProbability::NotApplicable,
            recommended_follow_up: FOLLOW_UP,
        })
    };

    let Some(duty) = category.duty() else {
        return blocked(if category == Category::Unrecognized {
            GateReason::UnrecognizedCategory
        } else {
            GateReason::ProhibitedCategory
        });
    };
    if req.area_hazard == HazardStatus::Blocked {
        return blocked(GateReason::HazardGateActive);
    }
    if category == Category::ExteriorDutySafeOnly && req.area_hazard != HazardStatus::Clear {
        return blocked(GateReason::HazardStatusUnknown);
    }
    if req.written_procedure_required || req.qualified_review_required {
        return blocked(GateReason::ReviewOrProcedureRequired);
    }
    GateOutcome::Allocatable(AllocatableTask {
        category,
        duty,
        minutes: req.minutes,
        source: req.source,
        hazard_status_unknown: req.area_hazard == HazardStatus::Unknown,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateSummary {
    pub allocatable: Vec<AllocatableTask>,
    pub blocked: Vec<BlockedTask>,
    pub hazard_gate_count: usize,
}

pub fn summarize(reqs: &[TaskRequest]) -> GateSummary {
    let mut allocatable = Vec::new();
    let mut blocked = Vec::new();
    for r in reqs {
        match gate(r) {
            GateOutcome::Allocatable(t) => allocatable.push(t),
            GateOutcome::Blocked(b) => blocked.push(b),
        }
    }
    let hazard_gate_count = blocked
        .iter()
        .filter(|b| matches!(b.reason, GateReason::HazardGateActive | GateReason::HazardStatusUnknown))
        .count();
    GateSummary { allocatable, blocked, hazard_gate_count }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(id: &str, hazard: HazardStatus, procedure: bool, review: bool) -> TaskRequest<'_> {
        TaskRequest {
            category_id: id,
            minutes: 5,
            source: Evidence::ScenarioAssumption,
            area_hazard: hazard,
            written_procedure_required: procedure,
            qualified_review_required: review,
        }
    }

    #[test]
    fn gated_tasks_never_reach_allocation() {
        let hazards = [HazardStatus::Clear, HazardStatus::Blocked, HazardStatus::Unknown];
        for &(id, cat) in CATEGORY_IDS.iter() {
            for h in hazards {
                for procedure in [false, true] {
                    for review in [false, true] {
                        match gate(&req(id, h, procedure, review)) {
                            GateOutcome::Allocatable(t) => {
                                assert!(cat.is_permitted());
                                assert!(h != HazardStatus::Blocked);
                                assert!(!procedure && !review);
                                if cat == Category::ExteriorDutySafeOnly {
                                    assert_eq!(h, HazardStatus::Clear);
                                }
                                assert_eq!(t.hazard_status_unknown(), h == HazardStatus::Unknown);
                                assert_eq!(Some(t.duty()), cat.duty());
                            }
                            GateOutcome::Blocked(b) => {
                                assert_eq!(b.status, TaskStatus::BlockedPendingReview);
                                assert_eq!(b.status.as_str(), "blocked_pending_review");
                                assert_eq!(b.deferral_probability.as_str(), "not_applicable");
                                assert_eq!(b.recommended_follow_up, FOLLOW_UP);
                                if !cat.is_permitted() {
                                    assert_eq!(b.reason, GateReason::ProhibitedCategory);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn permitted_categories_pass_when_clear_and_unrestricted() {
        for &(id, cat) in CATEGORY_IDS.iter().filter(|(_, c)| c.is_permitted()) {
            match gate(&req(id, HazardStatus::Clear, false, false)) {
                GateOutcome::Allocatable(t) => assert_eq!(t.category(), cat),
                GateOutcome::Blocked(_) => panic!("permitted category was blocked: {id}"),
            }
        }
    }

    #[test]
    fn prohibited_categories_are_blocked_in_every_state() {
        for &(id, cat) in CATEGORY_IDS.iter().filter(|(_, c)| !c.is_permitted()) {
            for h in [HazardStatus::Clear, HazardStatus::Blocked, HazardStatus::Unknown] {
                let out = gate(&req(id, h, false, false));
                assert!(matches!(out, GateOutcome::Blocked(ref b) if b.category == cat));
            }
        }
    }

    #[test]
    fn unrecognized_ids_fail_closed() {
        for id in ["", "   ", "unlisted_task", "clean ing", "cleaning;", "\u{ff43}leaning", "restricted_unknown"] {
            match gate(&req(id, HazardStatus::Clear, false, false)) {
                GateOutcome::Blocked(b) => {
                    assert_eq!(b.reason, GateReason::UnrecognizedCategory);
                    assert_eq!(b.category, Category::Unrecognized);
                }
                GateOutcome::Allocatable(_) => panic!("unrecognized id allocated: {id:?}"),
            }
        }
    }

    #[test]
    fn id_matching_trims_and_ignores_ascii_case() {
        assert!(matches!(
            gate(&req(" CLEANING ", HazardStatus::Clear, false, false)),
            GateOutcome::Allocatable(_)
        ));
        assert!(matches!(
            gate(&req("FUEL_SYSTEM_WORK", HazardStatus::Clear, false, false)),
            GateOutcome::Blocked(_)
        ));
    }

    #[test]
    fn exterior_duty_requires_a_clear_area() {
        let clear = gate(&req("exterior_duty_safe_only", HazardStatus::Clear, false, false));
        assert!(matches!(clear, GateOutcome::Allocatable(_)));
        let unknown = gate(&req("exterior_duty_safe_only", HazardStatus::Unknown, false, false));
        assert!(matches!(unknown, GateOutcome::Blocked(ref b) if b.reason == GateReason::HazardStatusUnknown));
        let blocked = gate(&req("exterior_duty_safe_only", HazardStatus::Blocked, false, false));
        assert!(matches!(blocked, GateOutcome::Blocked(ref b) if b.reason == GateReason::HazardGateActive));
    }

    #[test]
    fn unknown_hazard_on_other_permitted_work_is_flagged_not_hidden() {
        match gate(&req("stocking", HazardStatus::Unknown, false, false)) {
            GateOutcome::Allocatable(t) => assert!(t.hazard_status_unknown()),
            GateOutcome::Blocked(_) => panic!("stocking with unknown hazard should be flagged, not blocked"),
        }
    }

    #[test]
    fn procedure_or_review_requirements_block() {
        for (p, r) in [(true, false), (false, true), (true, true)] {
            let out = gate(&req("cleaning", HazardStatus::Clear, p, r));
            assert!(matches!(out, GateOutcome::Blocked(ref b) if b.reason == GateReason::ReviewOrProcedureRequired));
        }
    }

    #[test]
    fn summary_separates_allocatable_from_blocked() {
        let reqs = [
            req("cleaning", HazardStatus::Clear, false, false),
            req("electrical_repair", HazardStatus::Clear, false, false),
            req("stocking", HazardStatus::Blocked, false, false),
            req("exterior_duty_safe_only", HazardStatus::Unknown, false, false),
        ];
        let s = summarize(&reqs);
        assert_eq!(s.allocatable.len(), 1);
        assert_eq!(s.blocked.len(), 3);
        assert_eq!(s.hazard_gate_count, 2);
    }

    #[test]
    fn duty_mapping_covers_all_four_accounting_duties() {
        let duty = |id: &str| match gate(&req(id, HazardStatus::Clear, false, false)) {
            GateOutcome::Allocatable(t) => t.duty(),
            GateOutcome::Blocked(_) => panic!("blocked"),
        };
        assert_eq!(duty("cleaning"), Duty::Cleaning);
        assert_eq!(duty("delivery_receiving"), Duty::Stocking);
        assert_eq!(duty("signage_update"), Duty::Signage);
        assert_eq!(duty("shift_handoff"), Duty::Other);
        assert_eq!(Duty::Signage.index(), 2);
    }
}
