use super::*;
use std::fs::OpenOptions;
use std::os::windows::fs::OpenOptionsExt;
use std::sync::{Arc, Barrier};
use std::time::Duration;

/// Catches replacing a file outside the exclusive transaction, hidden retries and lost updates.
#[test]
fn concurrent_writers_report_contention_and_keep_every_successful_update() {
    let (folder, root) = scratch();
    let store = writer(&root);
    store
        .enable_pack(fixtures::trust_record().entries.remove(0))
        .unwrap();
    let guard = OpenOptions::new()
        .read(true)
        .write(true)
        .open(root.as_path().join("trust.json.write-lock"))
        .unwrap();
    guard.try_lock().unwrap();
    assert!(matches!(
        store.disable_pack(
            &fixtures::trust_record().entries[0].pack,
            fixtures::trust_record().entries[0].version,
            PackPlace::Project
        ),
        Err(StoreError::WriteBusy { .. })
    ));
    drop(guard);
    let barrier = Arc::new(Barrier::new(16));
    let threads: Vec<_> = (1..=16)
        .map(|index| {
            let root = root.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                let store = writer(&root);
                let mut entry = fixtures::trust_record().entries.remove(0);
                entry.version.patch = index;
                barrier.wait();
                (index, store.enable_pack(entry))
            })
        })
        .collect();
    let mut succeeded = vec![0];
    for thread in threads {
        let (index, result) = thread.join().unwrap();
        match result {
            Ok(()) => succeeded.push(index),
            Err(StoreError::WriteBusy { .. }) => {}
            other => panic!("unexpected writer result: {other:?}"),
        }
    }
    assert!(succeeded.len() >= 2);
    let mut saved: Vec<_> = TrustReader::open(root.clone())
        .unwrap()
        .read_trust()
        .unwrap()
        .entries
        .into_iter()
        .map(|entry| entry.version.patch)
        .collect();
    saved.sort_unstable();
    succeeded.sort_unstable();
    assert_eq!(saved, succeeded);
    fs::remove_dir_all(folder).unwrap();
}

/// Catches losing a common save failure or replacing the old bytes when Windows denies replacement.
#[test]
fn failed_atomic_replacement_keeps_the_previous_bytes_and_reports_its_step() {
    let (folder, root) = scratch();
    let store = writer(&root);
    let entry = fixtures::trust_record().entries.remove(0);
    store.enable_pack(entry.clone()).unwrap();
    let path = root.as_path().join(FileKind::Trust.filename());
    let previous = fs::read(&path).unwrap();
    // FILE_SHARE_READ: reads work, but replacing/deleting this file is refused until close.
    let held = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&path)
        .unwrap();
    let mut changed = entry;
    changed.digest = digest('c');
    let result = store.enable_pack(changed.clone());
    assert!(
        matches!(result, Err(StoreError::Save { ref failure, .. }) if matches!(failure.as_ref(), hbs_files::SaveFailure::Step { step: hbs_files::SaveStep::Replace, .. })),
        "{result:?}"
    );
    assert_eq!(fs::read(&path).unwrap(), previous);
    drop(held);
    store.enable_pack(changed.clone()).unwrap();
    assert_eq!(
        TrustReader::open(root.clone())
            .unwrap()
            .read_trust()
            .unwrap()
            .entries,
        [changed]
    );
    fs::remove_dir_all(folder).unwrap();
}

/// Catches making device ownership process-local or relying on Drop to persist an intention.
#[test]
fn another_process_is_busy_and_an_abrupt_process_exit_leaves_intentions() {
    const CASE: &str = "storage::concurrency::another_process_is_busy_and_an_abrupt_process_exit_leaves_intentions";
    const CHILD: &str = "hbs store child ";
    if let Some(mode) = std::env::args().find_map(|arg| arg.strip_prefix(CHILD).map(str::to_owned))
    {
        let root = StoreRoot::new(std::env::current_dir().unwrap()).unwrap();
        let store = writer(&root);
        match mode.as_str() {
            "busy" => {
                assert_eq!(
                    store.acquire_device(
                        fixtures::device_key(),
                        other_owner(),
                        &observations(ProcessLife::Alive, ProcessLife::Alive)
                    ),
                    Err(LockError::Busy {
                        owner: fixtures::owner()
                    })
                );
                println!("EXAMPLE_OWNER_BUSY");
            }
            "crash" => {
                store
                    .record_intent(
                        fixtures::channel(),
                        &fixtures::owner(),
                        IntentKind::Energize,
                        Some(fixtures::recovery_plan()),
                    )
                    .unwrap();
                store
                    .record_intent(
                        fixtures::channel(),
                        &fixtures::owner(),
                        IntentKind::ImageChange,
                        None,
                    )
                    .unwrap();
                std::process::exit(17); // Deliberately bypass Drop after durable acknowledgment.
            }
            other => panic!("unknown child mode {other}"),
        }
        return;
    }
    let limits = hbs_testkit::Limits {
        case: Duration::from_secs(30),
        reap: Duration::from_secs(10),
    };
    if hbs_testkit::supervise(CASE, limits) == hbs_testkit::Role::Supervisor {
        return;
    }
    let (folder, root) = scratch();
    let store = writer(&root);
    store
        .acquire_device(fixtures::device_key(), fixtures::owner(), &[])
        .unwrap();
    let exe = std::env::current_exe().unwrap();
    let run = |mode: &str| {
        hbs_testkit::run_bounded(
            &exe,
            &[
                "--exact".into(),
                CASE.into(),
                "--nocapture".into(),
                "--skip".into(),
                format!("{CHILD}{mode}").into(),
            ],
            root.as_path(),
            b"",
            limits,
        )
    };
    let busy = run("busy");
    assert_eq!(busy.exit_code, Some(0));
    assert!(
        String::from_utf8(busy.stdout)
            .unwrap()
            .contains("EXAMPLE_OWNER_BUSY")
    );
    let crash = run("crash");
    assert_eq!(crash.exit_code, Some(17));
    let reopened = writer(&root);
    assert_eq!(
        reopened
            .survivors()
            .unwrap()
            .iter()
            .map(|entry| entry.intent)
            .collect::<Vec<_>>(),
        [IntentKind::Energize, IntentKind::ImageChange]
    );
    assert_eq!(
        reopened.device_locks().unwrap(),
        [DeviceLock {
            key: fixtures::device_key(),
            owner: fixtures::owner()
        }]
    );
    fs::remove_dir_all(folder).unwrap();
}

/// A time before every fixture permit expires.
const NOW: i64 = 1_900_000_000;

#[test]
fn competing_issuers_cannot_overwrite_the_first_permits_expiry_or_watchdog_approval() {
    let (folder, root) = scratch();
    let a = fixtures::permit();
    let mut b = a.clone();
    b.expires_utc += 100;
    b.without_watchdog = true;
    let gate = std::sync::Barrier::new(2);
    let (first, second) = std::thread::scope(|scope| {
        let other = scope.spawn(|| {
            gate.wait();
            writer(&root).issue_permit(b.clone(), NOW)
        });
        gate.wait();
        let one = writer(&root).issue_permit(a.clone(), NOW);
        (one, other.join().unwrap())
    });
    let expected = match (first, second) {
        (Ok(()), Err(StoreError::Conflict { .. } | StoreError::WriteBusy { .. })) => a,
        (Err(StoreError::Conflict { .. } | StoreError::WriteBusy { .. }), Ok(())) => b,
        other => panic!("expected exactly one new grant: {other:?}"),
    };
    let mut overwrite = expected.clone();
    overwrite.expires_utc += 200;
    assert!(matches!(
        writer(&root).issue_permit(overwrite, NOW),
        Err(StoreError::Conflict { .. })
    ));
    assert_eq!(
        writer(&root).read_permit(&expected.id).unwrap().as_ref(),
        Some(&expected)
    );
    fs::remove_dir_all(folder).unwrap();
}

/// FR-FNB-28: issuing a grant removes the grants that expired at the issuing time, never one
/// that is still valid; an expiry equal to the time is expired (the engine's rule). Before the
/// fix every grant stayed in the file until its byte bound refused new grants.
#[test]
fn issuing_a_permit_removes_the_expired_grants_and_keeps_the_valid_ones() {
    let (folder, root) = scratch();
    let store = writer(&root);
    let grant = |id: &str, expires_utc: i64| {
        let mut permit = fixtures::permit();
        permit.id = hbs_schema::Name::new(id).unwrap();
        permit.expires_utc = expires_utc;
        permit
    };
    store
        .issue_permit(grant("old_one", NOW - 1), NOW - 10)
        .unwrap();
    store.issue_permit(grant("at_now", NOW), NOW - 10).unwrap();
    store
        .issue_permit(grant("valid", NOW + 1), NOW - 10)
        .unwrap();
    store
        .issue_permit(grant("new_one", NOW + 100), NOW)
        .unwrap();
    for (id, kept) in [
        ("old_one", false),
        ("at_now", false),
        ("valid", true),
        ("new_one", true),
    ] {
        let id = hbs_schema::Name::new(id).unwrap();
        assert_eq!(store.read_permit(&id).unwrap().is_some(), kept, "{id:?}");
    }
    fs::remove_dir_all(folder).unwrap();
}
