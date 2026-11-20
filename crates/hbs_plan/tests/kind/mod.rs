//! The spelling table of the binding kinds, against the names of the description document
//! (section 6) written out here by hand.

use hbs_plan::PlanKind;

const KINDS: [(PlanKind, &str); 27] = [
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
    (PlanKind::AlwaysNeedsWindow, "always-needs-window"),
    (PlanKind::EmptyWindow, "empty-window"),
    (PlanKind::DurationNotWholeNs, "duration-not-whole-ns"),
    (PlanKind::NotSupportedYet, "not-supported-yet"),
    (PlanKind::NotInThisStage, "not-in-this-stage"),
];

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

#[test]
fn the_subset_boundary_keeps_the_spelling_of_the_script_layer() {
    // One spelling for "valid HBT 1, not in this stage's subset" across the layers (plan C-7).
    assert_eq!(
        PlanKind::NotSupportedYet.as_str(),
        hbs_script::ScriptKind::NotSupportedYet.as_str()
    );
    assert_eq!(
        PlanKind::NotInThisStage.as_str(),
        hbs_script::ScriptKind::NotInThisStage.as_str()
    );
}
