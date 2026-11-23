use hbs_plan::fixtures as plan;
use hbs_workspace::fixtures::{projection as copied, snapshot_lf};

#[test]
fn every_form_copy_equals_its_contract25_hand_reference() {
    let cases = [
        (copied::form_suite_set(), plan::form_suite_set()),
        (
            copied::form_suite_set_without_profile(),
            plan::form_suite_set_without_profile(),
        ),
        (copied::form_unbound_set(), plan::form_unbound_set()),
        (
            copied::form_unknown_argument(),
            plan::form_unknown_argument(),
        ),
        (copied::form_flash_load(), plan::form_flash_load()),
        (copied::form_boot_reset(), plan::form_boot_reset()),
        (copied::form_cycle_call(), plan::form_cycle_call()),
        (copied::form_cycle_start(), plan::form_cycle_start()),
        (copied::form_unresolved_verb(), plan::form_unresolved_verb()),
        (copied::form_vendor_action(), plan::form_vendor_action()),
    ];
    for (index, (copied, expected)) in cases.into_iter().enumerate() {
        assert_eq!(copied, expected, "F{}", index + 1);
    }
    assert_eq!(copied::TEXT_FORM_VENDOR, plan::TEXT_FORM_VENDOR);
    assert_eq!(copied::document_form_vendor(), plan::document_form_vendor());
}

#[test]
fn both_projection_copies_equal_every_field_of_the_hand_reference() {
    assert_eq!(copied::projection_suite(), plan::projection_suite());
    assert_eq!(copied::projection_s3_cycle(), plan::projection_s3_cycle());
}

#[test]
fn wrapper_keeps_the_supplied_document_key_and_payload() {
    let document = snapshot_lf(copied::TEXT_FORM_VENDOR);
    let analysis = copied::projected_analysis(&document, copied::projection_suite());
    assert_eq!(analysis.key.document, document.id);
    assert_eq!(analysis.key.revision, document.revision);
    assert_eq!(
        analysis.projection.as_deref(),
        Some(&plan::projection_suite())
    );
    let line = document.text.lines()[3].id;
    let request = copied::form_request(17);
    assert_ne!(request, copied::form_request(18));
    let reply = copied::form_reply(request, analysis.key, line, copied::form_vendor_action());
    assert_eq!(reply.request, request);
    assert_eq!(reply.key, analysis.key);
    assert_eq!(reply.line, line);
    assert_eq!(reply.value, Ok(plan::form_vendor_action()));
    assert_eq!(*reply.units, hbs_schema::UnitTable::product());
    assert!(reply.help.is_none());
}
