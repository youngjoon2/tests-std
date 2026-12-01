//! The spelling table of the binding kinds and their severities, against the names and the
//! severities of the description document (section 6) written out here by hand.

use hbs_plan::PlanKind;
use hbs_schema::Severity;

/// Every kind of section 6 with its fixed name. `always-needs-window` and `empty-window` left
/// the binding with S2-N9a: their place rules are `hbs_script`'s (description document, 4.12;
/// S2-C decisions 29 item 4).
pub const KINDS: [(PlanKind, &str); 24] = [
    (PlanKind::RoleUndeclared, "role-undeclared"),
    (PlanKind::RoleTypeMismatch, "role-type-mismatch"),
    (PlanKind::RoleDuplicate, "role-duplicate"),
    (PlanKind::RoleUnknown, "role-unknown"),
    (PlanKind::Unresolved, "unresolved"),
    (PlanKind::TypeAmbiguous, "type-ambiguous"),
    (PlanKind::GroupMissing, "group-missing"),
    (PlanKind::PrimaryUndeclared, "primary-undeclared"),
    (PlanKind::ArgUnknown, "arg-unknown"),
    (PlanKind::ArgMissing, "arg-missing"),
    (PlanKind::ArgDuplicate, "arg-duplicate"),
    (PlanKind::UnitMissing, "unit-missing"),
    (PlanKind::UnitUnknown, "unit-unknown"),
    (PlanKind::DimensionMismatch, "dimension-mismatch"),
    (PlanKind::ValueType, "value-type"),
    (PlanKind::LimitExceeded, "limit-exceeded"),
    (PlanKind::LimitNegative, "limit-negative"),
    (PlanKind::LimitUnbound, "limit-unbound"),
    (PlanKind::FieldUnknown, "field-unknown"),
    (PlanKind::OperandNotAllowed, "operand-not-allowed"),
    (PlanKind::EqNeedsTolerance, "eq-needs-tolerance"),
    (PlanKind::WindowFromSend, "window-from-send"),
    (PlanKind::DurationNotWholeNs, "duration-not-whole-ns"),
    (PlanKind::CallOutputUnavailable, "call-output-unavailable"),
];

/// The severity of a kind, from the table of section 6: `unresolved` and `type-ambiguous`
/// are unresolved, `window-from-send` is a warning, every other kind an error.
pub fn severity(kind: PlanKind) -> Severity {
    match kind {
        PlanKind::Unresolved | PlanKind::TypeAmbiguous => Severity::Unresolved,
        PlanKind::WindowFromSend => Severity::Warning,
        _ => Severity::Error,
    }
}

#[test]
fn every_kind_has_its_fixed_name() {
    for (kind, name) in KINDS {
        assert_eq!(kind.as_str(), name, "{kind:?}");
        // Fixed names are lower-case words joined by hyphens.
        assert!(
            name.split('-')
                .all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase())),
            "{name}"
        );
    }
    let mut names: Vec<&str> = KINDS.iter().map(|(_, name)| *name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), KINDS.len(), "two kinds share a name");
}

/// Every kind of the crate (`PlanKind::ALL`) has a fixed name of lower-case words joined by
/// hyphens, and no two kinds share one: a diagnostic's `kind` names one kind. Catches a spelling
/// copied to a second kind of the declaration.
#[test]
fn every_kind_of_the_crate_has_its_own_fixed_name() {
    let mut names: Vec<&str> = PlanKind::ALL.iter().map(PlanKind::as_str).collect();
    for name in &names {
        assert!(
            name.split('-')
                .all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase())),
            "{name}"
        );
    }
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), PlanKind::ALL.len(), "two kinds share a name");
}

#[test]
fn the_subset_boundary_keeps_the_spelling_of_the_script_layer() {
    // One spelling for "valid HBT 1, not in this stage's subset" across the layers (plan C-7).
    assert_eq!(
        PlanKind::CallOutputUnavailable.as_str(),
        "call-output-unavailable"
    );
}
