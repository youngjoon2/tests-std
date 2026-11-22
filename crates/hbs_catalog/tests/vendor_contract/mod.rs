#[test]
fn vendor_admission_has_an_explicit_stage_result_and_leaves_the_registry_unchanged() {
    // Mutation: extensions are silently accepted or alter the ordinary catalogue.
    let registry =
        hbs_catalog::Registry::new(Vec::new(), hbs_schema::UnitTable::product()).unwrap();
    let before = registry.clone();
    assert_eq!(
        hbs_catalog::bind_vendor(&registry, &[]),
        Err(hbs_catalog::VendorError::NotInThisStage)
    );
    assert_eq!(registry, before);
}
