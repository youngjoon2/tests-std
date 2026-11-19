//! The two bodies of the skeleton answer with the stage stub and make nothing up. The
//! implementation package replaces these tests when it writes the decoder and the check of
//! `Registry::new`.

use hbs_catalog::fixtures::{supply_v1, tree_supply_v1};
use hbs_catalog::{CatalogKind, Registry, RegistryError, decode_type};
use hbs_schema::{DiagnosticData, DiagnosticKind, Severity, UnitTable};

#[test]
fn decode_type_answers_with_one_error_of_the_stage_kind_and_no_type() {
    let decoded = decode_type(&tree_supply_v1(), &UnitTable::product());
    // No type: a run that loads this file stops. It is not taken for an empty type.
    assert_eq!(decoded.value, None);
    assert_eq!(decoded.diagnostics.len(), 1);
    let stub = &decoded.diagnostics[0];
    assert_eq!(
        stub.kind,
        DiagnosticKind(CatalogKind::NotInThisStage.as_str())
    );
    assert_eq!(stub.severity, Severity::Error);
    assert_eq!(stub.data, DiagnosticData::None);
}

#[test]
fn registry_new_answers_with_the_stage_error_and_no_registry() {
    assert_eq!(
        Registry::new(vec![supply_v1()], UnitTable::product()),
        Err(RegistryError::NotInThisStage)
    );
    assert_eq!(
        Registry::new(Vec::new(), UnitTable::product()),
        Err(RegistryError::NotInThisStage)
    );
}
