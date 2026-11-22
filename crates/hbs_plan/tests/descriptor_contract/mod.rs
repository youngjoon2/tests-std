use hbs_catalog::{VendorSet, fixtures::std_relay_v1};
use hbs_schema::{
    DiagnosticData, Layer, Severity, UnitTable,
    fixtures::{name, type_name},
};

#[test]
fn descriptor_validation_and_vendor_binding_are_explicit_stage_errors() {
    // Mutation: absent validation is passed as successful or vendor calls become runnable.
    let descriptor = hbs_bench::fixtures::descriptor_relay8();
    let relay = std_relay_v1();
    let result = hbs_plan::validate_descriptor(
        &descriptor,
        std::slice::from_ref(&relay),
        &[],
        &type_name("acme.relay8"),
        &type_name("acme.relay8"),
    );
    assert!(result.value.is_none());
    assert_eq!(result.diagnostics.len(), 1);
    let diagnostic = &result.diagnostics[0];
    assert_eq!(diagnostic.kind.0, "not-in-this-stage");
    assert_eq!(diagnostic.severity, Severity::Error);
    assert_eq!(diagnostic.layer, Layer::Binding);
    assert_eq!(diagnostic.range, descriptor.range);
    assert_eq!(diagnostic.data, DiagnosticData::None);
    let vendors = VendorSet {
        actions: Vec::new(),
        conflicts: Vec::new(),
    };
    assert_eq!(
        hbs_plan::bind_vendor_call(&vendors, &relay.id, &name("acme"), &name("pulse"), &[]),
        Err(hbs_plan::VendorBindingError::NotInThisStage)
    );
    // The old registry remains usable and unchanged by the separate vendor boundary.
    assert!(hbs_catalog::Registry::new(vec![relay], UnitTable::product()).is_ok());
}
