//! Safety-gate exclusion for task categories.
//!
//! A task reaches normal allocation only as an `AllocatableTask`, which can be
//! built only by `gate()`. Prohibited, unrecognized, hazard-blocked and
//! review-required tasks return `blocked_pending_review` with deferral
//! "not_applicable" and never enter capacity allocation. Procedure and review
//! requirements are three-state: unknown blocks. Unknown area hazard follows an
//! explicit policy supplied with each request. The gate routes declared work and
//! does not verify the declaration. It does not direct, authorize or describe how
//! to perform any blocked work, and it is not a safety, legal or compliance
//! determination.

use crate::evidence::Evidence;

pub const FOLLOW_UP: &str = "written_procedure_or_qualified_review";
pub const STATUS_BLOCKED_PENDING_REVIEW: &str = "blocked_pending_review";
pub const DEFERRAL_NOT_APPLICABLE: &str = "not_applicable";
/// Ids longer than this many bytes are treated as unrecognized.
pub const MAX_ID_LEN: usize = 64;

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

pub const ALL_CATEGORIES: &[Category] = &[
    Category::Cleaning,
    Category::Stocking,
    Category::InventoryRetrieval,
    Category::DeliveryReceiving,
    Category::ShelfFacing,
    Category::RestockSupplies,
    Category::SignageUpdate,
    Category::MaintenanceNotification,
    Category::SafetyDocumentation,
    Category::ShiftHandoff,
    Category::ExteriorDutySafeOnly,
    Category::DumpsterEntry,
    Category::StructuralRepair,
    Category::FallingMaterialIntervention,
    Category::ElectricalRepair,
    Category::FuelSystemWork,
    Category::RefrigerationRepair,
    Category::RestrictedCashOrSecurity,
    Category::ChemicalMixing,
    Category::HazardousAreaEntry,
    Category::UnverifiedDilution,
    Category::HazardousSpillResponseWithoutProcedure,
    Category::FuelSpillCleanup,
    Category::UnknownChemicalCleanup,
    Category::Unrecognized,
];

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
        if id.len() > MAX_ID_LEN {
            return Category::Unrecognized;
        }
        let norm = id.trim().to_ascii_lowercase();
        CATEGORY_IDS
            .iter()
            .find(|(k, _)| *k == norm)
            .map(|(_, c)| *c)
            .unwrap_or(Category::Unrecognized)
    }

    /// Stable id for logs, so a decision can be reproduced.
    pub fn canonical_id(self) -> &'static str {
        match self {
            Category::Cleaning => "cleaning",
            Category::Stocking => "stocking",
            Category::InventoryRetrieval => "inventory_retrieval",
            Category::DeliveryReceiving => "delivery_receiving",
            Category::ShelfFacing => "shelf_facing",
            Category::RestockSupplies => "restock_supplies",
            Category::SignageUpdate => "signage_update",
            Category::MaintenanceNotification => "maintenance_notification",
            Category::SafetyDocumentation => "safety_documentation",
            Category::ShiftHandoff => "shift_handoff",
            Category::ExteriorDutySafeOnly => "exterior_duty_safe_only",
            Category::DumpsterEntry => "dumpster_entry",
            Category::StructuralRepair => "structural_repair",
            Category::FallingMaterialIntervention => "falling_material_intervention",
            Category::ElectricalRepair => "electrical_repair",
            Category::FuelSystemWork => "fuel_system_work",
            Category::RefrigerationRepair => "refrigeration_repair",
            Category::RestrictedCashOrSecurity => "restricted_cash_or_security",
            Category::ChemicalMixing => "chemical_mixing",
            Category::HazardousAreaEntry => "hazardous_area_entry",
            Category::UnverifiedDilution => "unverified_dilution",
            Category::HazardousSpillResponseWithoutProcedure => "hazardous_spill_response_without_procedure",
            Category::FuelSpillCleanup => "fuel_spill_cleanup",
            Category::UnknownChemicalCleanup => "unknown_chemical_cleanup",
            Category::Unrecognized => "unrecognized",
        }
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

/// Three-state requirement. Unknown is never read as "not required".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Requirement {
    NotRequired,
    Required,
    Unknown,
}

/// What to do with a permitted, non-exterior task when the area hazard status is unknown.
/// There is no default: each request must state its policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnknownHazardPolicy {
    FlagOnly,
    BlockUnknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GateReason {
    UnrecognizedCategory,
    ProhibitedCategory,
    HazardGateActive,
    HazardStatusUnknown,
    ReviewOrProcedureRequired,
    RequirementStatusUnknown,
}

#[derive(Debug, Clone, Copy)]
pub struct TaskRequest<'a> {
    pub category_id: &'a str,
    pub minutes: u32,
    pub source: Evidence,
    pub area_hazard: HazardStatus,
    pub unknown_hazard: UnknownHazardPolicy,
    pub written_procedure: Requirement,
    pub qualified_review: Requirement,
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
    pub canonical_id: &'static str,
    pub reason: GateReason,
    pub status: &'static str,
    pub deferral_probability: &'static str,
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
            canonical_id: category.canonical_id(),
            reason,
            status: STATUS_BLOCKED_PENDING_REVIEW,
            deferral_probability: DEFERRAL_NOT_APPLICABLE,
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
    if req.area_hazard == HazardStatus::Unknown && req.unknown_hazard == UnknownHazardPolicy::BlockUnknown {
        return blocked(GateReason::HazardStatusUnknown);
    }
    if req.written_procedure == Requirement::Required || req.qualified_review == Requirement::Required {
        return blocked(GateReason::ReviewOrProcedureRequired);
    }
    if req.written_procedure == Requirement::Unknown || req.qualified_review == Requirement::Unknown {
        return blocked(GateReason::RequirementStatusUnknown);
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

    fn full<'a>(
        id: &'a str,
        hazard: HazardStatus,
        policy: UnknownHazardPolicy,
        procedure: Requirement,
        review: Requirement,
    ) -> TaskRequest<'a> {
        TaskRequest {
            category_id: id,
            minutes: 5,
            source: Evidence::ScenarioAssumption,
            area_hazard: hazard,
            unknown_hazard: policy,
            written_procedure: procedure,
            qualified_review: review,
        }
    }

    fn plain(id: &str, hazard: HazardStatus) -> TaskRequest<'_> {
        full(id, hazard, UnknownHazardPolicy::FlagOnly, Requirement::NotRequired, Requirement::NotRequired)
    }

    #[test]
    fn gated_tasks_never_reach_allocation() {
        let hazards = [HazardStatus::Clear, HazardStatus::Blocked, HazardStatus::Unknown];
        let reqs = [Requirement::NotRequired, Requirement::Required, Requirement::Unknown];
        let policies = [UnknownHazardPolicy::FlagOnly, UnknownHazardPolicy::BlockUnknown];
        for &(id, cat) in CATEGORY_IDS.iter() {
            for h in hazards {
                for p in reqs {
                    for r in reqs {
                        for pol in policies {
                            match gate(&full(id, h, pol, p, r)) {
                                GateOutcome::Allocatable(t) => {
                                    assert!(cat.is_permitted());
                                    assert!(h != HazardStatus::Blocked);
                                    assert_eq!(p, Requirement::NotRequired);
                                    assert_eq!(r, Requirement::NotRequired);
                                    if cat == Category::ExteriorDutySafeOnly {
                                        assert_eq!(h, HazardStatus::Clear);
                                    }
                                    if h == HazardStatus::Unknown {
                                        assert_eq!(pol, UnknownHazardPolicy::FlagOnly);
                                    }
                                    assert_eq!(t.hazard_status_unknown(), h == HazardStatus::Unknown);
                                    assert_eq!(Some(t.duty()), cat.duty());
                                }
                                GateOutcome::Blocked(b) => {
                                    assert_eq!(b.status, STATUS_BLOCKED_PENDING_REVIEW);
                                    assert_eq!(b.deferral_probability, DEFERRAL_NOT_APPLICABLE);
                                    assert_eq!(b.recommended_follow_up, FOLLOW_UP);
                                    assert_eq!(b.canonical_id, cat.canonical_id());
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
    }

    #[test]
    fn permitted_categories_pass_when_clear_and_unrestricted() {
        for &(id, cat) in CATEGORY_IDS.iter().filter(|(_, c)| c.is_permitted()) {
            match gate(&plain(id, HazardStatus::Clear)) {
                GateOutcome::Allocatable(t) => assert_eq!(t.category(), cat),
                GateOutcome::Blocked(_) => panic!("permitted category was blocked: {id}"),
            }
        }
    }

    #[test]
    fn prohibited_categories_are_blocked_in_every_state() {
        for &(id, cat) in CATEGORY_IDS.iter().filter(|(_, c)| !c.is_permitted()) {
            for h in [HazardStatus::Clear, HazardStatus::Blocked, HazardStatus::Unknown] {
                let out = gate(&plain(id, h));
                assert!(matches!(out, GateOutcome::Blocked(ref b) if b.category == cat));
            }
        }
    }

    #[test]
    fn unrecognized_ids_fail_closed() {
        for id in ["", "   ", "unlisted_task", "clean ing", "cleaning;", "\u{ff43}leaning", "restricted_unknown"] {
            match gate(&plain(id, HazardStatus::Clear)) {
                GateOutcome::Blocked(b) => {
                    assert_eq!(b.reason, GateReason::UnrecognizedCategory);
                    assert_eq!(b.canonical_id, "unrecognized");
                }
                GateOutcome::Allocatable(_) => panic!("unrecognized id allocated: {id:?}"),
            }
        }
    }

    #[test]
    fn overlong_ids_are_rejected_even_when_they_trim_to_a_valid_id() {
        let long = format!("{}cleaning", " ".repeat(70));
        assert!(long.len() > MAX_ID_LEN);
        let out = gate(&plain(&long, HazardStatus::Clear));
        assert!(matches!(out, GateOutcome::Blocked(ref b) if b.reason == GateReason::UnrecognizedCategory));
        let exact = format!("{}cleaning", " ".repeat(MAX_ID_LEN - 8));
        assert_eq!(exact.len(), MAX_ID_LEN);
        assert!(matches!(gate(&plain(&exact, HazardStatus::Clear)), GateOutcome::Allocatable(_)));
    }

    #[test]
    fn id_matching_trims_and_ignores_ascii_case() {
        assert!(matches!(gate(&plain(" CLEANING ", HazardStatus::Clear)), GateOutcome::Allocatable(_)));
        assert!(matches!(gate(&plain("FUEL_SYSTEM_WORK", HazardStatus::Clear)), GateOutcome::Blocked(_)));
    }

    #[test]
    fn exterior_duty_requires_a_clear_area_under_any_policy() {
        for pol in [UnknownHazardPolicy::FlagOnly, UnknownHazardPolicy::BlockUnknown] {
            let mk = |h| full("exterior_duty_safe_only", h, pol, Requirement::NotRequired, Requirement::NotRequired);
            assert!(matches!(gate(&mk(HazardStatus::Clear)), GateOutcome::Allocatable(_)));
            assert!(matches!(
                gate(&mk(HazardStatus::Unknown)),
                GateOutcome::Blocked(ref b) if b.reason == GateReason::HazardStatusUnknown
            ));
            assert!(matches!(
                gate(&mk(HazardStatus::Blocked)),
                GateOutcome::Blocked(ref b) if b.reason == GateReason::HazardGateActive
            ));
        }
    }

    #[test]
    fn unknown_hazard_follows_the_stated_policy() {
        let flag = full("stocking", HazardStatus::Unknown, UnknownHazardPolicy::FlagOnly, Requirement::NotRequired, Requirement::NotRequired);
        match gate(&flag) {
            GateOutcome::Allocatable(t) => assert!(t.hazard_status_unknown()),
            GateOutcome::Blocked(_) => panic!("flag-only policy should allocate with a flag"),
        }
        let block = TaskRequest { unknown_hazard: UnknownHazardPolicy::BlockUnknown, ..flag };
        assert!(matches!(
            gate(&block),
            GateOutcome::Blocked(ref b) if b.reason == GateReason::HazardStatusUnknown
        ));
    }

    #[test]
    fn requirement_flags_are_three_state() {
        let policy = UnknownHazardPolicy::FlagOnly;
        let mk = |p, r| full("cleaning", HazardStatus::Clear, policy, p, r);
        assert!(matches!(gate(&mk(Requirement::NotRequired, Requirement::NotRequired)), GateOutcome::Allocatable(_)));
        assert!(matches!(
            gate(&mk(Requirement::Required, Requirement::NotRequired)),
            GateOutcome::Blocked(ref b) if b.reason == GateReason::ReviewOrProcedureRequired
        ));
        assert!(matches!(
            gate(&mk(Requirement::NotRequired, Requirement::Required)),
            GateOutcome::Blocked(ref b) if b.reason == GateReason::ReviewOrProcedureRequired
        ));
        assert!(matches!(
            gate(&mk(Requirement::Unknown, Requirement::NotRequired)),
            GateOutcome::Blocked(ref b) if b.reason == GateReason::RequirementStatusUnknown
        ));
        assert!(matches!(
            gate(&mk(Requirement::Unknown, Requirement::Required)),
            GateOutcome::Blocked(ref b) if b.reason == GateReason::ReviewOrProcedureRequired
        ));
    }

    #[test]
    fn category_tables_are_consistent() {
        for (i, (a, _)) in CATEGORY_IDS.iter().enumerate() {
            assert_eq!(*a, a.trim().to_ascii_lowercase());
            assert!(a.len() <= MAX_ID_LEN && !a.is_empty());
            for (b, _) in CATEGORY_IDS.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
        }
        assert_eq!(ALL_CATEGORIES.len(), 25);
        for (i, c) in ALL_CATEGORIES.iter().enumerate() {
            if *c != Category::Unrecognized {
                assert!(CATEGORY_IDS.iter().any(|(_, v)| v == c), "category missing from table: {c:?}");
            }
            for d in ALL_CATEGORIES.iter().skip(i + 1) {
                assert_ne!(c, d);
                assert_ne!(c.canonical_id(), d.canonical_id());
            }
        }
        let permitted = ALL_CATEGORIES.iter().filter(|c| c.is_permitted()).count();
        assert_eq!(permitted, 11);
        for c in ALL_CATEGORIES {
            if *c != Category::RestrictedCashOrSecurity && *c != Category::Unrecognized {
                assert_eq!(Category::parse(c.canonical_id()), *c);
            }
        }
    }

    #[test]
    fn summary_separates_allocatable_from_blocked() {
        let reqs = [
            plain("cleaning", HazardStatus::Clear),
            plain("electrical_repair", HazardStatus::Clear),
            plain("stocking", HazardStatus::Blocked),
            plain("exterior_duty_safe_only", HazardStatus::Unknown),
        ];
        let s = summarize(&reqs);
        assert_eq!(s.allocatable.len(), 1);
        assert_eq!(s.blocked.len(), 3);
        assert_eq!(s.hazard_gate_count, 2);
    }

    #[test]
    fn duty_mapping_covers_all_four_accounting_duties() {
        let duty = |id: &str| match gate(&plain(id, HazardStatus::Clear)) {
            GateOutcome::Allocatable(t) => t.duty(),
            GateOutcome::Blocked(_) => panic!("blocked"),
        };
        assert_eq!(duty("cleaning"), Duty::Cleaning);
        assert_eq!(duty("delivery_receiving"), Duty::Stocking);
        assert_eq!(duty("signage_update"), Duty::Signage);
        assert_eq!(duty("shift_handoff"), Duty::Other);
        assert_eq!(Duty::Cleaning.index(), 0);
        assert_eq!(Duty::Stocking.index(), 1);
        assert_eq!(Duty::Signage.index(), 2);
        assert_eq!(Duty::Other.index(), 3);
    }
}
