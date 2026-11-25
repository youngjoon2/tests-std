//! What the registry snapshot carries of each bench driver's descriptor besides its fields
//! (package FX-WIZ2, FR judgment 96 on the FX-WIZ request 2): the declared channels and the
//! identity fields its `identify` reply captures, read from the project folders of the fixtures.

use std::fs;
use std::path::Path;

use gpui::TestAppContext;
use hbs_schema::fixtures::type_name;

use super::{open_folder, ready};
use crate::support::{Scratch, Services, copy_folder, example_project, product_place};

/// The names of `fields`, in order.
fn names(fields: Option<&[hbs_schema::Name]>) -> Option<Vec<&str>> {
    fields.map(|fields| fields.iter().map(|f| f.as_str()).collect())
}

/// Catches a registry that drops the descriptor's channels or identity fields, makes one up for
/// a descriptor that declares none, reads them from another driver, or repeats a field the reply
/// captures twice. The example project's `acme.relay8` declares `channels = { first = 1, count =
/// 8 }` and `identify = "none"`; the multi-profile project's `lab.dmm_scpi` captures four fields
/// and no channels; with its reply rewritten to capture `maker` twice, the field is listed once.
#[gpui::test]
fn the_registry_carries_the_channels_and_identity_fields_each_descriptor_declares(
    cx: &mut TestAppContext,
) {
    let scratch = Scratch::new("registry-driver-declarations");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    let relay8 = ready(&services, cx);
    let id = type_name("acme.relay8");
    assert!(
        relay8.bench_drivers().iter().any(|d| d.driver == id),
        "{:?}",
        relay8.bench_drivers()
    );
    assert_eq!(relay8.bench_driver_channels(&id), Some(1..9));
    assert_eq!(names(relay8.bench_driver_identity(&id)), None);
    // No bench driver of that id: nothing is declared.
    let unknown = type_name("acme.relay9");
    assert_eq!(relay8.bench_driver_channels(&unknown), None);
    assert_eq!(relay8.bench_driver_identity(&unknown), None);

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s8/multi_profile");
    let multi = copy_folder(&scratch, &fixture, "multi");
    open_folder(&services, &multi, cx);
    let dmm = ready(&services, cx);
    let id = type_name("lab.dmm_scpi");
    assert_eq!(dmm.bench_driver_channels(&id), None);
    assert_eq!(
        names(dmm.bench_driver_identity(&id)),
        Some(vec!["maker", "model", "serial", "firmware"])
    );
    // The relay8 of the folder opened before is no driver of this registry.
    assert_eq!(dmm.bench_driver_channels(&type_name("acme.relay8")), None);

    let twice = copy_folder(&scratch, &fixture, "twice");
    let descriptor = twice.join(".hbstudio/packs/lab/dmm.driver.toml");
    let text = fs::read_to_string(&descriptor).unwrap();
    let written = "reply = \"{maker},{model},{serial},{firmware}\"";
    assert!(text.contains(written));
    fs::write(
        &descriptor,
        text.replace(written, "reply = \"{maker},{model},{serial},{maker}\""),
    )
    .unwrap();
    open_folder(&services, &twice, cx);
    let twice = ready(&services, cx);
    assert_eq!(
        names(twice.bench_driver_identity(&id)),
        Some(vec!["maker", "model", "serial"])
    );
    scratch.finish();
}
