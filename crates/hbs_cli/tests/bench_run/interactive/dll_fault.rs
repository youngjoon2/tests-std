use super::*;
use hbs_machine_store::read::TrustEntry;
use hbs_record::{EventBody, LineOutcome, ManualOutcome};

#[test]
fn blocked_vendor_call_and_failed_reopen_leave_the_station_channel_unconfirmed() {
    if support::supervised(
        "bench_run::interactive::dll_fault::blocked_vendor_call_and_failed_reopen_leave_the_station_channel_unconfirmed",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    let pack = case.project.join(".hbstudio/packs/example.t32");
    fs::create_dir(&pack).unwrap();
    let dll = case.folder.join("standin.dll");
    fs::copy(
        std::env::current_exe()
            .unwrap()
            .with_file_name("hbs_testkit.dll"),
        &dll,
    )
    .unwrap();
    let fixture = support::in_repository("fixtures/s5/debugger/native-t32");
    let manifest = fs::read_to_string(fixture.join("pack.toml"))
        .unwrap()
        .replace(
            "@LIBRARY_DIGEST@",
            hbs_files::digest(&fs::read(&dll).unwrap()).as_str(),
        );
    fs::write(pack.join("pack.toml"), manifest).unwrap();
    fs::copy(fixture.join("target.toml"), pack.join("target.toml")).unwrap();
    fs::copy(
        support::built("hbs-driver-t32.exe"),
        pack.join("debugger.exe"),
    )
    .unwrap();
    let digest = hbs_files::executable_pack::Files::for_install(&pack)
        .unwrap()
        .digest;
    let mut trust = f::trust_demo_v2();
    trust.entries.push(TrustEntry {
        pack: type_name("example.t32"),
        version: hbs_bench::Version::parse("1.0.0").unwrap(),
        place: hbs_catalog::PackPlace::Project,
        digest,
        development_folder: None,
        listed_files: None,
        interpreter: None,
    });
    f::write_trust(&case.root, &trust).unwrap();
    let project = case.project.join("hbstudio.toml");
    fs::write(
        &project,
        fs::read_to_string(&project)
            .unwrap()
            .replace("[pack]", "[pack]\n'example.t32' = '=1.0.0'"),
    )
    .unwrap();
    let bench = case.project.join("example.bench.toml");
    fs::write(&bench,format!("schema=1\nname='example'\n[device.debug]\ndriver='example.t32'\naddress='tcp:127.0.0.1:32123'\n[device.debug.settings]\napi_library='{}'\n[wiring]\nprobe='debug'\n",dll.to_str().unwrap().replace(char::from(92),"/"))).unwrap();
    fs::write(
        case.project.join("duts/rig_a.dut.toml"),
        "schema=1\nname='rig_a'\n[role.probe]\ntype='debugger'\nsafe='halt'\n",
    )
    .unwrap();
    let journal = pack.join("trace32-test.events");
    let selected = pack.join("trace32-test.fault");
    fs::write(&journal, []).unwrap();
    let signal = hbs_testkit::TestSignal::new().unwrap();
    fs::write(&selected, format!("read_memory hold {}", signal.name())).unwrap();
    let mut client = Client::open(&case.folder);
    let opened: c::BenchObservation = client.ok(c::Method::Connect, &inputs(&case, bench));
    let root = case.folder.join("manual");
    fs::create_dir(&root).unwrap();
    let _manual = client.send(
        c::Method::Manual,
        &c::ManualRequest {
            session: opened.session,
            revision: opened.revision.unwrap(),
            at: c::ManualAt::Idle {
                output_parent: root.to_str().unwrap().into(),
            },
            target: c::ManualTarget::Role("probe".into()),
            kind: Known::Known(c::ManualKind::Read),
            member: "read8".into(),
            args: vec![(
                "addr".into(),
                hbs_wire::device::value_to_wire(&hbs_schema::Value::Address(4096)).unwrap(),
            )],
            values: None,
        },
    );
    client.journal_line(&journal, "read_memory 0x1000 0 1", |s| {
        s == "read_memory 0x1000 0 1"
    });
    // The original ABI call is still inside its event wait. A fresh safe-only
    // process must not turn that loss into confirmation when its own attach fails.
    fs::write(&selected, "attach return -19").unwrap();
    let safe = client.send(
        c::Method::MakeSafe,
        &c::BenchConnection {
            session: opened.session,
        },
    );
    let final_state = loop {
        let msg = client.read();
        if matches!(&msg.kind,MessageKind::Response{id:Id::Number(raw),..} if *raw==safe.to_string())
        {
            break c::BenchObservation::decode(
                msg.field("result")
                    .unwrap_or_else(|| panic!("{}", msg.raw())),
            )
            .unwrap()
            .value;
        }
    };
    assert_eq!(
        final_state.state,
        Known::Known(c::BenchPhase::SafeUnconfirmed),
        "{final_state:?}"
    );
    assert!(
        final_state
            .channels
            .iter()
            .any(|ch| ch.role.as_deref() == Some("probe")
                && ch.outcome == Some(Known::Known(c::ChannelOutcome::Unknown))),
        "{final_state:?}"
    );
    // The bench is still connected, its channel unconfirmed, when the input ends.
    assert_eq!(client.child.finish().exit_code, LOST_WHILE_HELD);
    let log = fs::read_to_string(journal).unwrap();
    assert_eq!(
        log.lines().filter(|s| s.starts_with("read_memory")).count(),
        1,
        "{log}"
    );
    assert!(!log.lines().any(|s| s == "halt" || s == "reset"), "{log}");
    let record = hbs_run_store::read_run(&support::run_folder(&root)).unwrap();
    assert!(record.events.iter().any(|e|matches!(&e.body,EventBody::Manual(m) if matches!(&m.outcome,ManualOutcome::Issued{outcome:LineOutcome::Unknown,detail:Some(_)}))),"{record:?}");
}
