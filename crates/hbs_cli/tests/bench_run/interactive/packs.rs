use super::*;
#[test]
fn project_development_admission_crosses_resident_control_and_never_applies_a_stale_pin() {
    if support::supervised(
        "bench_run::interactive::packs::project_development_admission_crosses_resident_control_and_never_applies_a_stale_pin",
    ) {
        return;
    }
    let folder = support::case_folder();
    let case = Case::new(&folder);
    let pack = hbs_files::project_pack_place(&case.project).join("demo");
    let file = pack.join("fan.driver.toml");
    let before = fs::read(&file).unwrap();
    let mut client = Client::open(&case.folder);
    let inspect = c::PackAction {
        operation: Known::Known(c::PackOperation::Inspect),
        folder: pack.to_str().unwrap().into(),
        project: Some(case.project.to_str().unwrap().into()),
        interpreter: None,
        expected: None,
        confirmation: None,
    };
    let first: c::PackReport = client.ok(c::Method::ManagePack, &inspect);
    assert_eq!(first.place, "project");
    assert_eq!(first.pin.id, "demo");
    assert_eq!(first.state, "enabled");
    assert_eq!(first.license, "MIT");
    assert!(first.argv.is_empty() && !first.sandbox);
    assert!(first.transports.iter().any(|v| v.contains("tcp")));
    assert!(
        first
            .verification
            .iter()
            .any(|v| v.contains("base") && v.contains("선언됨"))
    );
    let mut a = c::PackAction {
        operation: Known::Known(c::PackOperation::Develop),
        expected: Some(first.pin.clone()),
        confirmation: Some("other".into()),
        ..inspect.clone()
    };
    client.refused(c::Method::ManagePack, &a);
    a.confirmation = Some("demo".into());
    let active: c::PackReport = client.ok(c::Method::ManagePack, &a);
    assert_eq!(active.state, "development");
    let mut updated = before.clone();
    updated.extend_from_slice(b"\n# EXAMPLE edit\n");
    fs::write(&file, &updated).unwrap();
    let changed: c::PackReport = client.ok(c::Method::ManagePack, &inspect);
    assert_ne!(changed.pin, first.pin);
    assert_eq!(changed.state, "development");
    a.operation = Known::Known(c::PackOperation::Disable);
    client.refused(c::Method::ManagePack, &a);
    let trust = hbs_machine_store::read::TrustReader::open(case.root.clone())
        .unwrap()
        .read_trust()
        .unwrap();
    assert!(
        trust
            .entries
            .iter()
            .any(|e| e.development_folder.as_ref() == Some(&pack))
    );
    a.expected = Some(changed.pin);
    let revoked: c::PackReport = client.ok(c::Method::ManagePack, &a);
    assert_eq!(revoked.state, "not_enabled");
    assert_eq!(fs::read(file).unwrap(), updated);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
}
