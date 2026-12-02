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
        revoke: None,
        expected_digest: None,
    };
    let first: c::PackReport = client.ok(c::Method::ManagePack, &inspect);
    assert_eq!(first.place, Known::Known(c::ReportPlace::Project));
    assert_eq!(first.pin.id, "demo");
    assert_eq!(first.state, Known::Known(c::ReportState::Enabled));
    let inspected = first.inspection.as_ref().unwrap();
    assert_eq!(inspected.license, "MIT");
    assert!(inspected.commands.is_empty() && !inspected.sandbox);
    assert!(inspected.transports.iter().any(|v| v.transport == "tcp"));
    assert!(
        inspected
            .verification
            .iter()
            .any(|v| v.capability == "base"
                && v.level == Known::Known(c::VerificationLevel::Declared))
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
    assert_eq!(active.state, Known::Known(c::ReportState::Development));
    let mut updated = before.clone();
    updated.extend_from_slice(b"\n# EXAMPLE edit\n");
    fs::write(&file, &updated).unwrap();
    let changed: c::PackReport = client.ok(c::Method::ManagePack, &inspect);
    assert_ne!(changed.pin, first.pin);
    assert_eq!(changed.state, Known::Known(c::ReportState::Development));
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
    a.revoke = changed.grant;
    a.expected = Some(changed.pin);
    let revoked: c::PackReport = client.ok(c::Method::ManagePack, &a);
    assert_eq!(revoked.state, Known::Known(c::ReportState::Changed));
    assert_eq!(fs::read(&file).unwrap(), updated);
    // The ordinary content grant survived removal of the path-specific development grant.
    let ordinary = revoked.grant.unwrap();
    assert!(!ordinary.development);
    fs::remove_file(&file).unwrap();
    let damaged: c::PackReport = client.ok(c::Method::ManagePack, &inspect);
    assert!(damaged.inspection.is_none());
    assert_eq!(damaged.grant, Some(ordinary.clone()));
    a.expected = Some(damaged.pin);
    a.revoke = Some(ordinary);
    let revoked: c::PackReport = client.ok(c::Method::ManagePack, &a);
    assert!(revoked.grant.is_none() && revoked.inspection.is_none());
    client.refused(c::Method::ManagePack, &a);
    fs::write(file, updated).unwrap();
    let recovered: c::PackReport = client.ok(c::Method::ManagePack, &inspect);
    assert_eq!(recovered.state, Known::Known(c::ReportState::NotEnabled));
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
}

#[test]
fn resident_pack_inspection_matches_all_reviewed_member_bytes_before_granting_anything() {
    if support::supervised(
        "bench_run::interactive::packs::resident_pack_inspection_matches_all_reviewed_member_bytes_before_granting_anything",
    ) {
        return;
    }
    let folder = support::case_folder();
    let case = Case::new(&folder);
    let pack = case.folder.join("source");
    fs::create_dir(&pack).unwrap();
    fs::write(
        pack.join("pack.toml"),
        include_bytes!("../../../../../fixtures/s5/control/inspect-pack.toml"),
    )
    .unwrap();
    fs::write(pack.join("entry.py"), b"# example\n").unwrap();
    hbs_files::executable_pack::Files::for_install(&pack).unwrap();
    let request = c::PackAction {
        operation: Known::Known(c::PackOperation::Inspect),
        folder: pack.to_str().unwrap().into(),
        project: None,
        interpreter: Some("C:/example/runtime.exe".into()),
        expected: None,
        confirmation: None,
        revoke: None,
        expected_digest: None,
    };
    let mut client = Client::open(&case.folder);
    let message = client.call(c::Method::ManagePack, &request);
    let expected = include_str!("../../../../../fixtures/s5/control/pack-management.transcript")
        .lines()
        .nth(2)
        .unwrap()
        .strip_prefix("< ")
        .unwrap();
    let path = |p: &Path| p.to_str().unwrap().replace('\\', "\\\\");
    let expected = expected
        .replace(
            "C:/example/packs/example/entry.py",
            &path(&pack.join("entry.py")),
        )
        .replace("C:/example/packs/example", &path(&pack));
    assert_eq!(message.raw(), format!("{expected}\n"));
    let unspecified: c::PackReport = client.ok(
        c::Method::ManagePack,
        &c::PackAction {
            interpreter: None,
            ..request
        },
    );
    let command = &unspecified.inspection.as_ref().unwrap().commands[0];
    assert!(command.program.is_none());
    assert_eq!(command.args.last().unwrap(), "one argument");
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
}
