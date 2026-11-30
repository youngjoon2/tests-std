//! FX-SAFE (FR judgment 96, FR-GAP-12; `hbs_wire.md` 29.1, `hbs_cli.md` "연결 없이 안전 상태로"):
//! `bench.recover` makes the ledger's channels safe through the engine without a bench
//! connection, on `hbs safe --bench`'s own path. The real stdio owner, the standard driver and
//! the testkit's scripted loopback byte peer; the scratch machine store holds the ledger.
use super::*;

fn recovery(bench: &Path) -> c::BenchRecovery {
    c::BenchRecovery {
        bench: bench.to_str().unwrap().into(),
    }
}

/// The channel `survivor` records, as the engine's answer names it.
fn recorded(port: u16, outcome: c::ChannelOutcome, settled: bool) -> c::RecoveredChannel {
    c::RecoveredChannel {
        bench: "previous".into(),
        device: format!("original_{port}"),
        endpoint: "ep1".into(),
        channel: "ep1".into(),
        role: "cooler".into(),
        outcome: Some(Known::Known(outcome)),
        settled,
        detail: None,
        reason: None,
    }
}

/// Catches a recovery that needs a connection, one that takes another path than `hbs safe`
/// (other device bytes), an answer whose channel or ledger change is not the engine's (a
/// confirmed channel left in the ledger, or one cleared without the readback), and a missing
/// bench file read as nothing to do.
#[test]
fn a_recovery_without_a_connection_confirms_by_readback_and_clears_only_that_channel() {
    if support::supervised(
        "bench_run::interactive::recovery::a_recovery_without_a_connection_confirms_by_readback_and_clears_only_that_channel",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer's answers decide each exchange, not the demo pack's 200 ms bound under load
    // (FU3-ENG E2: main 9965fd4b's full gate, `fan: Error response not_sent write: Timeout`).
    case.patient_driver();
    let peer = case.peer("recover.bytes", &[(12, b"STOPPED\n")]);
    let (key, _) = survivor(&case, peer.port(), "demo.fan_ascii", "EXAMPLE0001");
    let bench = case.bench(peer.port());
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let mut client = Client::open(&case.folder);
    let missing = client.refused(
        c::Method::Recover,
        &recovery(&case.project.join("missing.bench.toml")),
    );
    assert_eq!(missing.data.kind, Known::Known(c::ErrorKind::Io));
    assert!(store.survivors().unwrap().iter().any(|s| s.channel == key));
    let report: c::RecoveryReport = client.ok(c::Method::Recover, &recovery(&bench));
    assert_eq!(
        report,
        c::RecoveryReport {
            all_confirmed: true,
            channels: vec![recorded(peer.port(), c::ChannelOutcome::Confirmed, true)],
            buses: vec![],
            faults: vec![],
        }
    );
    assert!(store.survivors().unwrap().iter().all(|s| s.channel != key));
    assert!(store.device_locks().unwrap().is_empty());
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    // The bytes of `hbs safe --bench` for the same ledger entry
    // (`standalone_safe_uses_only_surviving_addresses_and_preserves_every_refusal`).
    assert_eq!(
        fs::read_to_string(case.folder.join("recover.bytes"))
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?", "STOP", "STATE?"]
    );
}

/// The entry of the file's own bench `example` at `port`, as the answer names it when no
/// device of the file matched it: no end state, and why.
fn unmatched(port: u16) -> c::RecoveredChannel {
    c::RecoveredChannel {
        bench: "example".into(),
        outcome: None,
        reason: Some(Box::new(c::ErrorReason {
            english: "no device matches the stored address and unit".into(),
            korean: "저장한 주소와 unit에 해당하는 장비 없음".into(),
        })),
        ..recorded(port, c::ChannelOutcome::Unknown, false)
    }
}

/// FX-SAFE fix F1 and F6. Catches a bench file that matches none, or only some, of its bench's
/// ledger entries answered as all confirmed (exit 0), or with the unmatched entries left
/// unsaid: the console command writes a `안전 미확인` line with each entry and why and exits 4,
/// not the line "no entry matches" and exit 0; the engine's answer, made where those lines are
/// written, names each without an end state in the lines' order; the entry stays in the ledger.
#[test]
fn an_entry_of_the_bench_its_file_does_not_match_is_named_and_nothing_reads_as_confirmed() {
    if support::supervised(
        "bench_run::interactive::recovery::an_entry_of_the_bench_its_file_does_not_match_is_named_and_nothing_reads_as_confirmed",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.patient_driver();
    let peer = case.peer("partial-recover.bytes", &[(12, b"STOPPED\n")]);
    let bench = case.bench(peer.port());
    let (left, _) = survivor_of(&case, "example", 2, "demo.fan_ascii", "EXAMPLE0001");
    let said = safe_result(&case, bench.clone(), SafeCode::Unconfirmed);
    assert!(
        said.contains("original_2 ep1 ep1 · 안전 미확인 · 저장한 주소와 unit에 해당하는 장비 없음")
            && !said.contains("이 벤치에 주소가 일치하는 통전 기록부 항목 없음"),
        "{said}"
    );
    let mut client = Client::open(&case.folder);
    let report: c::RecoveryReport = client.ok(c::Method::Recover, &recovery(&bench));
    assert_eq!(
        report,
        c::RecoveryReport {
            all_confirmed: false,
            channels: vec![unmatched(2)],
            buses: vec![],
            faults: vec![],
        }
    );
    let (matched, _) = survivor_of(
        &case,
        "example",
        peer.port(),
        "demo.fan_ascii",
        "EXAMPLE0001",
    );
    let report: c::RecoveryReport = client.ok(c::Method::Recover, &recovery(&bench));
    assert_eq!(
        report,
        c::RecoveryReport {
            all_confirmed: false,
            channels: vec![
                unmatched(2),
                c::RecoveredChannel {
                    bench: "example".into(),
                    ..recorded(peer.port(), c::ChannelOutcome::Confirmed, true)
                },
            ],
            buses: vec![],
            faults: vec![],
        }
    );
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let survivors = store.survivors().unwrap();
    assert!(survivors.iter().any(|s| s.channel == left));
    assert!(survivors.iter().all(|s| s.channel != matched));
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    assert_eq!(
        fs::read_to_string(case.folder.join("partial-recover.bytes"))
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?", "STOP", "STATE?"]
    );
}

/// Catches a failed readback answered as confirmed or commanded, a ledger entry cleared after
/// it, and a recovery that closes the device and so erases the adapter's stored plan before
/// its EOF can send the second STOP (as `hbs safe` does not).
#[test]
fn a_failed_readback_is_failed_in_the_answer_and_leaves_the_ledger_entry() {
    if support::supervised(
        "bench_run::interactive::recovery::a_failed_readback_is_failed_in_the_answer_and_leaves_the_ledger_entry",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.patient_driver();
    let peer = case.peer("failed-recover.bytes", &[(12, b"RUNNING\n")]);
    let (key, _) = survivor(&case, peer.port(), "demo.fan_ascii", "EXAMPLE0001");
    let bench = case.bench(peer.port());
    let mut client = Client::open(&case.folder);
    let report: c::RecoveryReport = client.ok(c::Method::Recover, &recovery(&bench));
    assert_eq!(
        report,
        c::RecoveryReport {
            all_confirmed: false,
            channels: vec![recorded(peer.port(), c::ChannelOutcome::Failed, false)],
            buses: vec![],
            faults: vec![],
        }
    );
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(store.survivors().unwrap().iter().any(|s| s.channel == key));
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    assert_eq!(
        fs::read_to_string(case.folder.join("failed-recover.bytes"))
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?", "STOP", "STATE?", "STOP"]
    );
}

/// Catches a channel the engine could not reach answered with an end state, or without the
/// cause in both languages: the ledger entry's driver is not the bench file's.
#[test]
fn a_channel_the_engine_cannot_reach_has_no_end_state_and_its_cause_in_both_languages() {
    if support::supervised(
        "bench_run::interactive::recovery::a_channel_the_engine_cannot_reach_has_no_end_state_and_its_cause_in_both_languages",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    let (key, _) = survivor(&case, 2, "example.different", "EXAMPLE0001");
    let mut client = Client::open(&case.folder);
    let report: c::RecoveryReport = client.ok(c::Method::Recover, &recovery(&case.bench(2)));
    assert!(!report.all_confirmed);
    assert_eq!(report.channels.len(), 1, "{report:?}");
    let channel = &report.channels[0];
    assert_eq!(
        (channel.channel.as_str(), &channel.outcome, channel.settled),
        ("ep1", &None, false)
    );
    let reason = channel.reason.as_deref().unwrap();
    assert!(
        reason.english.contains("Driver mismatch") && reason.korean.contains("드라이버가 다름"),
        "{reason:?}"
    );
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(store.survivors().unwrap().iter().any(|s| s.channel == key));
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
}
