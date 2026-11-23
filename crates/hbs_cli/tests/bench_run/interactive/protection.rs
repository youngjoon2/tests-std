use super::*;

pub(super) fn protected(case: &Case, port: u16) -> c::BenchFiles {
    let project = case.project.join("hbstudio.toml");
    fs::write(
        &project,
        fs::read_to_string(&project)
            .unwrap()
            .replace("[pack]", "[pack]\n\"example.protected\" = \"=0.1.0\""),
    )
    .unwrap();
    let parent = support::in_repository("fixtures/s4/protected_supply");
    let pack = case.project.join(".hbstudio/packs/example.protected");
    fs::create_dir(&pack).unwrap();
    for f in ["pack.toml", "supply.driver.toml"] {
        fs::copy(parent.join(f), pack.join(f)).unwrap();
    }
    let found = hbs_files::FoundPack {
        folder: pack.clone(),
        manifest: hbs_files::read_input(&pack.join("pack.toml"), None).unwrap(),
    };
    let checked = hbs_files::load_pack_test(
        case.install.packs(),
        &found,
        &type_name("example.protected"),
    );
    assert!(
        checked
            .drivers
            .iter()
            .any(|d| d.driver.id == type_name("example.protected")),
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
            &mut &b"example.protected\n"[..],
            &mut Vec::new(),
            &mut diagnostics
        ),
        Ok(hbs_cli::PackEnableCode::Enabled),
        "{}",
        String::from_utf8_lossy(&diagnostics)
    );
    fs::copy(
        parent.join("rig.dut.toml"),
        case.project.join("duts/rig_a.dut.toml"),
    )
    .unwrap();
    let bench = case.project.join("protected.bench.toml");
    fs::write(&bench, format!("schema=1\nname='protected'\n[device.psu]\ndriver='example.protected'\naddress='tcp:127.0.0.1:{port}'\nexpect={{serial='EXAMPLE0001'}}\n[wiring]\nmain='psu.ep1.1'\n")).unwrap();
    inputs(case, bench)
}

#[test]
fn arming_queries_health_and_writes_then_reads_each_protection_and_watchdog() {
    if support::supervised(
        "bench_run::interactive::protection::arming_queries_health_and_writes_then_reads_each_protection_and_watchdog",
    ) {
        return;
    }
    // Every byte of these device requests is independently declared here. Reading the
    // initial value, tightening it, and checking what was accepted are distinct events.
    for healthy in [false, true] {
        let root = support::case_folder().join(if healthy { "healthy" } else { "unhealthy" });
        fs::create_dir(&root).unwrap();
        let case = Case::new(&root);
        case.driver();
        let mut steps: Vec<(&str, &[u8])> =
            vec![("HEALTH?\n", if healthy { b"READY\n" } else { b"FAULT\n" })];
        if healthy {
            steps.extend([
                ("PROT?\n", b"30 5\n".as_slice()),
                ("OVP 16\nPROT?\n", b"16 5\n"),
                ("PROT?\n", b"16 5\n"),
                ("OCP 3\nPROT?\n", b"16 3\n"),
                ("WATCH?\n", b"disarmed 0\n"),
                ("ARM 2\nWATCH?\n", b"armed 2\n"),
            ]);
        }
        steps.push((
            if healthy {
                "KICK\nOFF\nOUT?\n"
            } else {
                "OFF\nOUT?\n"
            },
            b"OFF\n",
        ));
        let exchanges: Vec<_> = steps
            .iter()
            .map(|(send, reply)| (send.len(), *reply))
            .collect();
        let peer = case.peer("protection.bytes", &exchanges);
        let files = protected(&case, peer.port());
        let mut client = Client::open(&case.folder);
        let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
        let mut approval = approve(&open);
        approval.unverified_safety = vec!["psu".into()];
        let result: c::BenchObservation = client.ok(c::Method::Arm, &approval);
        if healthy {
            assert_eq!(
                result.state,
                Known::Known(c::BenchPhase::Armed),
                "{result:?}"
            );
        } else {
            assert_eq!(result.state, Known::Known(c::BenchPhase::Disarmed));
            assert!(
                result
                    .detail
                    .as_deref()
                    .is_some_and(|s| s.contains("health_unconfirmed"))
            );
        }
        let done: c::BenchObservation = client.ok(
            c::Method::CloseBench,
            &c::BenchConnection {
                session: open.session,
            },
        );
        assert!(done.closed, "{done:?}");
        let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
        assert_eq!(client.child.finish().exit_code, Some(0));
        peer.finish();
        let device = fs::read_to_string(root.join("protection.bytes")).unwrap();
        let (_, bytes) = device.split_once('\n').unwrap();
        assert_eq!(
            bytes,
            format!(
                "ID?\n{}",
                steps.iter().map(|(send, _)| *send).collect::<String>()
            )
        );
        let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
        assert!(store.device_locks().unwrap().is_empty() && store.survivors().unwrap().is_empty());
    }
}
