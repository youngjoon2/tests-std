//! FX-D26 (judgment D-26) at the bench host's calls, through the real owner, the standard
//! driver and a loopback byte peer: whether an opened role is bound by the software only, and
//! whether the device's protection is read back, follow what the role's type declares
//! (`protects`), never a group's name. The pack is the hand-made `fixtures/s7/d26/` (a type
//! `example.psu@1` whose group `guard` declares `protects = "hardware"` and whose group
//! `protection` declares nothing), copied into the project and admitted as `protected` admits
//! its pack.
use super::*;

/// The files of a bench whose device `psu` the driver of `example.guarded` opens with the one
/// group `group` (the driver's `groups` of `fixtures/s7/d26/pack.toml` replaced) and the
/// descriptor `fixtures/s7/d26/<group>.driver.toml`, which writes the members of that group
/// only.
fn guarded(case: &Case, port: u16, group: &str) -> c::BenchFiles {
    let project = case.project.join("hbstudio.toml");
    fs::write(
        &project,
        fs::read_to_string(&project)
            .unwrap()
            .replace("[pack]", "[pack]\n\"example.guarded\" = \"=0.1.0\""),
    )
    .unwrap();
    let source = support::in_repository("fixtures/s7/d26");
    let pack = case.project.join(".hbstudio/packs/example.guarded");
    fs::create_dir_all(pack.join("types")).unwrap();
    fs::copy(
        source.join("types/psu.type.toml"),
        pack.join("types/psu.type.toml"),
    )
    .unwrap();
    // The peer answers the identity read, the protection's read back and the close in full: the
    // reply deadline is raised from 1 s to 30 s, so that the call deadline (5 s, the product's)
    // bounds each exchange and the peer's bytes decide (package LOAD-6).
    let descriptor = fs::read_to_string(source.join(format!("{group}.driver.toml"))).unwrap();
    let fast = "reply_timeout = \"1 s\"";
    assert_eq!(descriptor.matches(fast).count(), 1, "{descriptor}");
    fs::write(
        pack.join("psu.driver.toml"),
        descriptor.replace(fast, "reply_timeout = \"30 s\""),
    )
    .unwrap();
    let manifest = fs::read_to_string(source.join("pack.toml")).unwrap();
    assert_eq!(manifest.matches("groups = [\"guard\"]").count(), 1);
    fs::write(
        pack.join("pack.toml"),
        manifest.replace("groups = [\"guard\"]", &format!("groups = [\"{group}\"]")),
    )
    .unwrap();
    let found = hbs_files::FoundPack {
        folder: pack.clone(),
        manifest: hbs_files::read_input(&pack.join("pack.toml"), None).unwrap(),
    };
    let checked =
        hbs_files::load_pack_test(case.install.packs(), &found, &type_name("example.guarded"));
    assert!(
        checked
            .drivers
            .iter()
            .any(|d| d.driver.id == type_name("example.guarded")),
        "{:?}",
        checked.parts.packs.last().unwrap().problems
    );
    let mut diagnostics = Vec::new();
    assert_eq!(
        hbs_cli::pack_enable(
            &hbs_cli::PackEnableRequest {
                folder: pack,
                interpreter: None
            },
            &case.install,
            &case.root,
            &mut &b"example.guarded\n"[..],
            &mut Vec::new(),
            &mut diagnostics
        ),
        Ok(hbs_cli::PackEnableCode::Enabled),
        "{}",
        String::from_utf8_lossy(&diagnostics)
    );
    fs::copy(
        source.join("rig.dut.toml"),
        case.project.join("duts/rig_a.dut.toml"),
    )
    .unwrap();
    let bench = case.project.join("guarded.bench.toml");
    fs::write(&bench, format!("schema=1\nname='guarded'\n[device.psu]\ndriver='example.guarded'\naddress='tcp:127.0.0.1:{port}'\nexpect={{serial='EXAMPLE0001'}}\n[wiring]\nmain='psu.ep1.1'\n")).unwrap();
    inputs(case, bench)
}

/// What the connection observes of the device whose driver provides the one group `group`: the paths of its
/// software-only bounds and the protection read back. The device is closed with its safe
/// verb (`OFF`, `OUT?`).
fn observed(group: &str) -> (Vec<String>, Option<c::EvidenceValue>) {
    let root = support::case_folder().join(group);
    fs::create_dir(&root).unwrap();
    let case = Case::new(&root);
    case.driver();
    let peer = case.peer("guarded.bytes", &[(9, b"OFF\n")]);
    let files = guarded(&case, peer.port(), group);
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let evidence = &open.devices[0].evidence;
    let software_only = evidence
        .iter()
        .filter(|e| e.kind == Known::Known(c::EvidenceKind::SoftwareOnly))
        .map(|e| e.subject.path.clone().unwrap_or_default())
        .collect();
    let readback = evidence
        .iter()
        .find(|e| e.kind == Known::Known(c::EvidenceKind::ProtectionReadback))
        .and_then(|e| e.observed.clone());
    let close: c::BenchObservation = client.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: open.session,
        },
    );
    assert!(close.closed, "{close:?}");
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    (software_only, readback)
}

/// A group of another name that declares `protects = "hardware"` (`guard`) protects the
/// hardware: no software-only bound for the rail the role feeds. Its `setpoint` verb `cap` is
/// confirmed by `guard_state`, which the descriptor does not declare, so the protection is not
/// read back. Mutations caught: the observation's bound chosen by the name `protection` (a
/// `rail.vbat` software-only bound would stand), the read-back verbs filtered by the names
/// `protection`/`watchdog` (no verb, read back true).
#[test]
fn a_declared_hardware_group_of_another_name_is_the_device_protection() {
    if support::supervised(
        "bench_run::interactive::declared_groups::a_declared_hardware_group_of_another_name_is_the_device_protection",
    ) {
        return;
    }
    let (software_only, readback) = observed("guard");
    assert!(software_only.is_empty(), "{software_only:?}");
    assert_eq!(readback, Some(c::EvidenceValue::Bool(false)));
}

/// A group named `protection` that declares nothing is an ordinary group: the role feeding the
/// rail is bound by the software only (`rail.vbat`), and its `trim` is no protection to read
/// back (its confirming `trim_state` has no template, and it is not asked for). Mutations
/// caught: the observation's bound chosen by the name `protection` (no software-only bound
/// would stand), the read-back verbs filtered by the names `protection`/`watchdog` (`trim`
/// would be one, without its reading: read back false).
#[test]
fn an_ordinary_group_named_protection_leaves_the_software_only_bound() {
    if support::supervised(
        "bench_run::interactive::declared_groups::an_ordinary_group_named_protection_leaves_the_software_only_bound",
    ) {
        return;
    }
    let (software_only, readback) = observed("protection");
    assert_eq!(software_only, ["rail.vbat"]);
    assert_eq!(readback, Some(c::EvidenceValue::Bool(true)));
}
