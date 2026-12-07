//! Independent hand bytes, injected liveness and real file transactions under target/.

mod concurrency;
mod malformed;
mod properties;
mod words;

use std::fs;
use std::path::PathBuf;

use hbs_catalog::{PackPlace, PackState};
use hbs_machine_store::fixtures;
use hbs_machine_store::format::FileKind;
use hbs_machine_store::read::{PackCandidate, StoreError, StoreRoot, TrustReader, pack_states};
use hbs_machine_store::write::*;
use hbs_schema::fixtures::{digest, name};

const HAND: [(FileKind, &[u8]); 5] = [
    (
        FileKind::Trust,
        include_bytes!("../../../../fixtures/s3/store/trust.json"),
    ),
    (
        FileKind::Conformance,
        include_bytes!("../../../../fixtures/s3/store/conformance.json"),
    ),
    (
        FileKind::Permits,
        include_bytes!("../../../../fixtures/s3/store/permits.json"),
    ),
    (
        FileKind::Locks,
        include_bytes!("../../../../fixtures/s3/store/locks.json"),
    ),
    (
        FileKind::Energize,
        include_bytes!("../../../../fixtures/s3/store/energize.json"),
    ),
];

fn scratch() -> (PathBuf, StoreRoot) {
    let folder = hbs_testkit::scratch_dir("machine-store");
    let root = match StoreRoot::new(folder.join("저장 자리")) {
        Ok(root) => root,
        Err(error) => panic!("root: {error:?}"),
    };
    (folder, root)
}

fn writer(root: &StoreRoot) -> MachineStore {
    match MachineStore::open_writer(root.clone()) {
        Ok(store) => store,
        Err(error) => panic!("writer: {error:?}"),
    }
}

fn put_hand(root: &StoreRoot) {
    if let Err(error) = fs::create_dir_all(root.as_path()) {
        panic!("directory: {error}");
    }
    for (kind, bytes) in HAND {
        if let Err(error) = fs::write(root.as_path().join(kind.filename()), bytes) {
            panic!("hand bytes: {error}");
        }
    }
}

fn other_owner() -> Owner {
    let mut owner = fixtures::owner();
    owner.session = "EXAMPLE_SECOND_SESSION".to_owned();
    owner.engine.created += 10;
    owner.adapters[0].process.created += 10;
    owner
}

fn observations(engine: ProcessLife, adapter: ProcessLife) -> Vec<ProcessObservation> {
    let owner = fixtures::owner();
    vec![
        ProcessObservation {
            process: owner.engine,
            life: engine,
        },
        ProcessObservation {
            process: owner.adapters[0].process,
            life: adapter,
        },
    ]
}

/// Catches a missing file becoming an IO error, or a read silently creating the machine root.
#[test]
fn absent_files_are_empty_values_without_creating_the_root() {
    let (folder, root) = scratch();
    let reader = TrustReader::open(root.clone()).unwrap();
    assert!(reader.read_trust().unwrap().entries.is_empty());
    let store = writer(&root);
    assert_eq!(store.read_permit(&name("absent")).unwrap(), None);
    assert_eq!(
        store
            .read_conformance(&fixtures::conformance().key)
            .unwrap(),
        None
    );
    assert!(store.device_locks().unwrap().is_empty());
    assert!(store.survivors().unwrap().is_empty());
    assert!(!root.as_path().exists());
    fs::remove_dir_all(folder).unwrap();
}

/// Catches serializer and parser agreeing with each other on the wrong storage spelling.
#[test]
fn the_five_independent_hand_files_read_as_the_declared_values() {
    let (folder, root) = scratch();
    put_hand(&root);
    let store = writer(&root);
    assert_eq!(
        TrustReader::open(root.clone())
            .unwrap()
            .read_trust()
            .unwrap(),
        fixtures::trust_record()
    );
    let result = fixtures::conformance();
    assert_eq!(
        store.read_conformance(&result.key).unwrap(),
        Some(ConformanceRead {
            saved: result.clone(),
            effective: result.capabilities
        })
    );
    assert_eq!(
        store.read_permit(&fixtures::permit().id).unwrap(),
        Some(fixtures::permit())
    );
    assert_eq!(
        store.device_locks().unwrap(),
        vec![DeviceLock {
            key: fixtures::device_key(),
            owner: fixtures::owner()
        }]
    );
    assert_eq!(
        store.survivors().unwrap(),
        vec![Survivor {
            channel: fixtures::channel(),
            owner: fixtures::owner(),
            intent: IntentKind::Energize,
            recovery: Some(fixtures::recovery_plan()),
        }]
    );
    // Each public writer emits the same object as the independently written contract.
    store
        .enable_pack(fixtures::trust_record().entries.remove(0))
        .unwrap();
    store.record_conformance(fixtures::conformance()).unwrap();
    fixtures::write_permit(&root, &fixtures::permit()).unwrap();
    store
        .acquire_device(
            fixtures::device_key(),
            fixtures::owner(),
            &observations(ProcessLife::Gone, ProcessLife::Gone),
        )
        .unwrap();
    store
        .record_intent(
            fixtures::channel(),
            &fixtures::owner(),
            IntentKind::Energize,
            Some(fixtures::recovery_plan()),
        )
        .unwrap();
    for (kind, expected) in HAND {
        let written = fs::read(root.as_path().join(kind.filename())).unwrap();
        assert!(written.ends_with(b"\n"));
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&written).unwrap(),
            serde_json::from_slice::<serde_json::Value>(expected).unwrap()
        );
    }
    fs::remove_dir_all(folder).unwrap();
}

/// `read_permits` (FR-GAP-1, `hbs permit list`): the permits of the hand file in its order; no
/// file is no permit and nothing is made; a file of an unknown revision is its error, not an
/// empty list; the other four files are not read, so a broken lock file does not refuse the
/// listing; the bytes of the file stay as they were. Slips it catches: a listing that opens the
/// writer (and fails on another kind's fault), one that creates the root, and a read failure
/// turned into no permit.
#[test]
fn the_permits_are_read_from_their_file_alone_and_nothing_is_written() {
    let (folder, root) = scratch();
    assert_eq!(read_permits(&root).unwrap(), Vec::new());
    assert!(!root.as_path().exists());
    put_hand(&root);
    let locks = root.as_path().join(FileKind::Locks.filename());
    fs::write(&locks, b"{").unwrap();
    let permits = root.as_path().join(FileKind::Permits.filename());
    let before = fs::read(&permits).unwrap();
    assert_eq!(read_permits(&root).unwrap(), vec![fixtures::permit()]);
    assert_eq!(fs::read(&permits).unwrap(), before);
    assert!(matches!(
        MachineStore::open_writer(root.clone()),
        Err(StoreError::Malformed { .. })
    ));
    fs::write(&permits, br#"{"store_revision":2,"grants":[]}"#).unwrap();
    assert!(matches!(
        read_permits(&root),
        Err(StoreError::VersionUnknown { found, .. }) if found == "2"
    ));
    fs::remove_dir_all(folder).unwrap();
}

/// `revoke_permit` (package UXR-W3I, ADR 0072 decision 1): of three permits (the hand one, an
/// expired one, a third) the expired middle one is revoked; the answer and the file hold the
/// other two in their order with every value as it was, `read_permit` no longer finds it, and
/// the other four hand files keep their bytes. An id the file does not hold is `None` and writes
/// nothing: the permit file's bytes stay, and with no store folder none is made. Slips it
/// catches: removing every permit or the wrong one, pruning the expired ones as issuing does,
/// a save of the other files, and an unknown id written or answered as revoked.
#[test]
fn revoking_a_permit_removes_that_one_and_writes_nothing_else() {
    let (folder, root) = scratch();
    assert_eq!(revoke_permit(&root, &name("example_permit")).unwrap(), None);
    assert!(!root.as_path().exists());
    put_hand(&root);
    let mut expired = fixtures::permit();
    expired.id = name("expired_permit");
    expired.expires_utc = -1;
    let mut third = fixtures::permit();
    third.id = name("third_permit");
    third.without_watchdog = true;
    fixtures::write_permit(&root, &expired).unwrap();
    fixtures::write_permit(&root, &third).unwrap();
    let others: Vec<(FileKind, Vec<u8>)> = HAND
        .iter()
        .filter(|(kind, _)| *kind != FileKind::Permits)
        .map(|(kind, _)| {
            (
                *kind,
                fs::read(root.as_path().join(kind.filename())).unwrap(),
            )
        })
        .collect();
    let permits = root.as_path().join(FileKind::Permits.filename());
    let before = fs::read(&permits).unwrap();
    assert_eq!(revoke_permit(&root, &name("absent_permit")).unwrap(), None);
    assert_eq!(fs::read(&permits).unwrap(), before);
    let left = vec![fixtures::permit(), third.clone()];
    assert_eq!(
        revoke_permit(&root, &name("expired_permit")).unwrap(),
        Some(left.clone())
    );
    assert_eq!(read_permits(&root).unwrap(), left);
    let store = writer(&root);
    assert_eq!(store.read_permit(&name("expired_permit")).unwrap(), None);
    assert_eq!(
        store.read_permit(&name("third_permit")).unwrap(),
        Some(third)
    );
    for (kind, bytes) in others {
        assert_eq!(
            fs::read(root.as_path().join(kind.filename())).unwrap(),
            bytes,
            "{kind:?}"
        );
    }
    assert_eq!(revoke_permit(&root, &name("expired_permit")).unwrap(), None);
    fs::remove_dir_all(folder).unwrap();
}

/// Catches trusting only the manifest or pack id, and a disable removing another version/place.
#[test]
fn trust_is_bound_to_all_listed_bytes_version_and_place() {
    let (folder, root) = scratch();
    let store = writer(&root);
    let mut entry = fixtures::trust_record().entries.remove(0);
    let first = hbs_files::pack_digest(&[
        ("pack.toml".into(), hbs_files::digest(b"manifest")),
        ("driver.txt".into(), hbs_files::digest(b"before")),
    ]);
    let changed = hbs_files::pack_digest(&[
        ("pack.toml".into(), hbs_files::digest(b"manifest")),
        ("driver.txt".into(), hbs_files::digest(b"after")),
    ]);
    entry.digest = first.clone();
    store.enable_pack(entry.clone()).unwrap();
    let candidate = PackCandidate {
        pack: entry.pack.clone(),
        version: entry.version,
        place: entry.place,
        digest: first,
    };
    let mut newer = candidate.clone();
    newer.version.patch += 1;
    let mut elsewhere = candidate.clone();
    elsewhere.place = PackPlace::User;
    let mut edited = candidate.clone();
    edited.digest = changed;
    let record = TrustReader::open(root.clone())
        .unwrap()
        .read_trust()
        .unwrap();
    assert_eq!(
        pack_states(&record, &[candidate, edited, newer, elsewhere])
            .unwrap()
            .iter()
            .map(|entry| entry.state)
            .collect::<Vec<_>>(),
        [
            PackState::Enabled,
            PackState::Changed,
            PackState::NotEnabled,
            PackState::NotEnabled
        ]
    );
    let mut second = entry.clone();
    second.place = PackPlace::User;
    store.enable_pack(second.clone()).unwrap();
    store
        .disable_pack(&entry.pack, entry.version, entry.place)
        .unwrap();
    assert_eq!(
        TrustReader::open(root.clone())
            .unwrap()
            .read_trust()
            .unwrap()
            .entries,
        [second]
    );
    let mut duplicate = record.clone();
    duplicate.entries.extend(record.entries);
    assert!(matches!(
        pack_states(&duplicate, &[]),
        Err(StoreError::Malformed { .. })
    ));
    fs::remove_dir_all(folder).unwrap();
}

/// Catches deleting saved evidence on digest change or elevating it for another driver's bytes.
#[test]
fn conformance_keeps_saved_evidence_and_downgrades_only_effective_levels() {
    let (folder, root) = scratch();
    let store = writer(&root);
    let saved = fixtures::conformance();
    store.record_conformance(saved.clone()).unwrap();
    let mut current = saved.key.clone();
    current.pack_digest = digest('c');
    let read = store.read_conformance(&current).unwrap().unwrap();
    assert_eq!(read.saved, saved);
    assert_eq!(
        read.effective,
        vec![CapabilityLevel {
            capability: name("output"),
            level: ConformanceLevel::Declared
        }]
    );
    current.version.patch += 1;
    assert_eq!(store.read_conformance(&current).unwrap(), None);
    let mut replaced = saved.clone();
    replaced.key.pack_digest = digest('d');
    store.record_conformance(replaced.clone()).unwrap();
    assert_eq!(
        store
            .read_conformance(&replaced.key)
            .unwrap()
            .unwrap()
            .saved,
        replaced
    );
    fs::remove_dir_all(folder).unwrap();
}

/// Catches freeing ownership when only the engine died, accepting reused PIDs or stale observations.
#[test]
fn only_exact_gone_observations_for_engine_and_every_adapter_allow_replacement() {
    let (folder, root) = scratch();
    let store = writer(&root);
    let first = store
        .acquire_device(fixtures::device_key(), fixtures::owner(), &[])
        .unwrap();
    let path = root.as_path().join(FileKind::Locks.filename());
    let original = fs::read(&path).unwrap();
    for lives in [
        observations(ProcessLife::Alive, ProcessLife::Gone),
        observations(ProcessLife::Gone, ProcessLife::Alive),
        observations(ProcessLife::Alive, ProcessLife::Alive),
    ] {
        assert_eq!(
            store.acquire_device(fixtures::device_key(), other_owner(), &lives),
            Err(LockError::Busy {
                owner: fixtures::owner()
            })
        );
    }
    let gone = observations(ProcessLife::Gone, ProcessLife::Gone);
    let mut reused = gone.clone();
    reused[0].process.created += 1;
    let mut repeated = gone.clone();
    repeated.push(gone[0].clone());
    let mut conflicting = gone.clone();
    conflicting.push(ProcessObservation {
        process: gone[0].process,
        life: ProcessLife::Alive,
    });
    for lives in [
        Vec::new(),
        vec![gone[0].clone()],
        reused,
        repeated,
        conflicting,
        observations(
            ProcessLife::Gone,
            ProcessLife::Unknown {
                detail: "fixture observation failed".into(),
            },
        ),
    ] {
        assert_eq!(
            store.acquire_device(fixtures::device_key(), other_owner(), &lives),
            Err(LockError::LifeUnknown {
                owner: fixtures::owner(),
                observations: lives
            })
        );
    }
    assert_eq!(fs::read(&path).unwrap(), original);
    let second = store
        .acquire_device(fixtures::device_key(), other_owner(), &gone)
        .unwrap();
    assert_eq!(
        store.release_device(&first),
        Err(LockError::OwnerChanged {
            current: Some(other_owner())
        })
    );
    assert_eq!(
        store.acquire_device(fixtures::device_key(), fixtures::owner(), &gone),
        Err(LockError::LifeUnknown {
            owner: other_owner(),
            observations: gone
        })
    );
    store.release_device(&second).unwrap();
    assert!(store.device_locks().unwrap().is_empty());
    fs::remove_dir_all(folder).unwrap();
}

/// FR-FNB-10: an engine whose earlier session could not confirm its adapter's end keeps that
/// lock; once the adapter is gone the same engine (same PID and creation stamp) connects again
/// with a new session. Before the fix the live engine itself made the lock busy with its own
/// earlier session's name. A live adapter, an unknown adapter life and another engine still
/// keep the lock.
#[test]
fn the_same_engine_takes_back_its_lock_once_the_recorded_adapters_are_gone() {
    let (folder, root) = scratch();
    let store = writer(&root);
    store
        .acquire_device(fixtures::device_key(), fixtures::owner(), &[])
        .unwrap();
    let mut again = fixtures::owner();
    again.session = "EXAMPLE_LATER_SESSION".to_owned();
    again.adapters[0].process.created += 20;
    assert_eq!(
        store.acquire_device(
            fixtures::device_key(),
            again.clone(),
            &observations(ProcessLife::Alive, ProcessLife::Alive)
        ),
        Err(LockError::Busy {
            owner: fixtures::owner()
        })
    );
    let unknown = observations(
        ProcessLife::Alive,
        ProcessLife::Unknown {
            detail: "fixture observation failed".into(),
        },
    );
    assert_eq!(
        store.acquire_device(fixtures::device_key(), again.clone(), &unknown),
        Err(LockError::LifeUnknown {
            owner: fixtures::owner(),
            observations: unknown
        })
    );
    let adapter_gone = observations(ProcessLife::Alive, ProcessLife::Gone);
    assert_eq!(
        store.acquire_device(fixtures::device_key(), other_owner(), &adapter_gone),
        Err(LockError::Busy {
            owner: fixtures::owner()
        })
    );
    let taken = store
        .acquire_device(fixtures::device_key(), again.clone(), &adapter_gone)
        .unwrap();
    assert_eq!(taken.owner, again);
    assert_eq!(store.device_locks().unwrap(), std::slice::from_ref(&taken));
    store.release_device(&taken).unwrap();
    // A lock of the same engine without a recorded adapter cannot show its session ended.
    let mut bare = fixtures::owner();
    bare.adapters.clear();
    store
        .acquire_device(fixtures::device_key(), bare.clone(), &[])
        .unwrap();
    let engine_alive = vec![ProcessObservation {
        process: bare.engine,
        life: ProcessLife::Alive,
    }];
    assert_eq!(
        store.acquire_device(fixtures::device_key(), again, &engine_alive),
        Err(LockError::Busy { owner: bare })
    );
    fs::remove_dir_all(folder).unwrap();
}

/// Catches power settlement clearing an interrupted image, or another owner erasing either intent.
#[test]
fn image_and_energize_intentions_survive_reopen_and_have_independent_settlement() {
    let (folder, root) = scratch();
    let store = writer(&root);
    for intent in [IntentKind::Energize, IntentKind::ImageChange] {
        let plan = (intent == IntentKind::Energize).then(fixtures::recovery_plan);
        store
            .record_intent(
                fixtures::channel(),
                &fixtures::owner(),
                intent,
                plan.clone(),
            )
            .unwrap();
        store
            .record_intent(
                fixtures::channel(),
                &fixtures::owner(),
                intent,
                plan.clone(),
            )
            .unwrap();
        assert!(matches!(
            store.record_intent(fixtures::channel(), &other_owner(), intent, plan),
            Err(StoreError::Conflict { .. })
        ));
    }
    drop(store);
    let store = writer(&root);
    assert_eq!(store.survivors().unwrap().len(), 2);
    assert_eq!(
        hbs_machine_store::read::energize_channels(&root).unwrap(),
        [fixtures::channel()]
    );
    assert!(matches!(
        store.settle_channel(&fixtures::channel(), &other_owner(), Settled::Confirmed),
        Err(StoreError::Conflict { .. })
    ));
    assert!(matches!(
        store.finish_image(&fixtures::channel(), &other_owner()),
        Err(StoreError::Conflict { .. })
    ));
    store
        .settle_channel(&fixtures::channel(), &fixtures::owner(), Settled::Commanded)
        .unwrap();
    assert_eq!(
        store.survivors().unwrap(),
        [Survivor {
            channel: fixtures::channel(),
            owner: fixtures::owner(),
            intent: IntentKind::ImageChange,
            recovery: None,
        }]
    );
    assert!(
        hbs_machine_store::read::energize_channels(&root)
            .unwrap()
            .is_empty()
    );
    store
        .finish_image(&fixtures::channel(), &fixtures::owner())
        .unwrap();
    assert!(store.survivors().unwrap().is_empty());
    store
        .settle_channel(&fixtures::channel(), &fixtures::owner(), Settled::Confirmed)
        .unwrap();
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn incomplete_energize_records_are_format_errors_and_cannot_be_overwritten() {
    let (folder, root) = scratch();
    put_hand(&root);
    let file = root.as_path().join(FileKind::Energize.filename());
    let store = writer(&root);
    let valid = include_str!("../../../../fixtures/s3/store/energize.json");
    let missing_plan = include_str!("../../../../fixtures/s3/store/energize-before-recovery.json");
    let missing_target = valid.replace(
        r#""open_target_values":[{"setting_name":"bus","setting_value":"3"}],"#,
        "",
    );
    assert_ne!(missing_target, valid);
    for broken in [missing_plan, missing_target.as_str()] {
        fs::write(&file, broken).unwrap();
        assert!(matches!(
            store.survivors(),
            Err(StoreError::Malformed { .. })
        ));
        assert!(matches!(
            store.record_intent(
                fixtures::channel(),
                &fixtures::owner(),
                IntentKind::Energize,
                Some(fixtures::recovery_plan())
            ),
            Err(StoreError::Malformed { .. })
        ));
        assert_eq!(fs::read(&file).unwrap(), broken.as_bytes());
    }
    fs::write(&file, valid).unwrap();
    let record = |plan| {
        store.record_intent(
            fixtures::channel(),
            &fixtures::owner(),
            IntentKind::Energize,
            plan,
        )
    };
    let before = fs::read(&file).unwrap();
    let plan = fixtures::recovery_plan();
    assert!(record(None).is_err());
    assert_eq!(fs::read(&file).unwrap(), before);
    record(Some(plan.clone())).unwrap();
    let before = fs::read(&file).unwrap();
    let mut changed = plan.clone();
    changed.open_target.clear();
    let mut changed_order = plan.clone();
    changed_order.actions[0].order += 1;
    for conflict in [changed, changed_order.clone()] {
        assert!(record(Some(conflict)).is_err());
        assert_eq!(fs::read(&file).unwrap(), before);
    }
    changed_order.revision += 1;
    record(Some(changed_order.clone())).unwrap();
    assert!(record(Some(plan)).is_err());
    assert_eq!(
        store.survivors().unwrap()[0].recovery.as_ref(),
        Some(&changed_order)
    );
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn development_only_projects_its_exact_project_path_after_payload_edits() {
    use hbs_catalog::{PackPlace, PackState};
    use hbs_machine_store::{
        fixtures,
        read::{PackCandidate, pack_states_in_project},
    };
    let mut record = fixtures::trust_record();
    let entry = &mut record.entries[0];
    let folder = std::path::Path::new("C:/example/project/packs");
    entry.development_folder = Some(folder.join(entry.pack.as_str()));
    let candidate = PackCandidate {
        pack: entry.pack.clone(),
        version: entry.version,
        place: PackPlace::Project,
        digest: hbs_schema::fixtures::digest('b'),
    };
    let states = |place| {
        pack_states_in_project(&record, std::slice::from_ref(&candidate), place).unwrap()[0].state
    };
    assert_eq!(states(Some(folder)), PackState::Development);
    assert_eq!(states(None), PackState::NotEnabled);
    assert_eq!(
        states(Some(std::path::Path::new("C:/example/other/packs"))),
        PackState::NotEnabled
    );
}

#[test]
fn development_spelling_is_optional_in_existing_records_and_cannot_escape_the_project() {
    let (temp, root) = scratch();
    put_hand(&root);
    let file = root.as_path().join(FileKind::Trust.filename());
    let hand = include_str!("../../../../fixtures/s5/store/development.json");
    fs::write(&file, hand).unwrap();
    let read = TrustReader::open(root.clone())
        .unwrap()
        .read_trust()
        .unwrap();
    assert_eq!(
        read.entries[0].development_folder.as_deref(),
        Some(std::path::Path::new(
            "C:/example/project/packs/example.device"
        ))
    );
    writer(&root).enable_pack(read.entries[0].clone()).unwrap();
    let saved = TrustReader::open(root.clone())
        .unwrap()
        .read_trust()
        .unwrap();
    assert_eq!(read, saved);
    for bad in [
        hand.replace("\"project\",", "\"user\","),
        hand.replace("C:/example/project/", "relative/"),
        hand.replace("packs/example.device", "packs/../example.device"),
    ] {
        fs::write(&file, bad.as_bytes()).unwrap();
        assert!(TrustReader::open(root.clone()).is_err());
        assert_eq!(fs::read(&file).unwrap(), bad.as_bytes());
    }
    fs::remove_dir_all(temp).unwrap();
}

/// Package UXR-W3O: a grant keeps the digest of each listed file by its path, and a grant written
/// before that member (or without it) reads as having none and is saved without one. Catches the
/// member dropped on a save, digests made up for a grant that has none (an empty list would read
/// as "no file then"), a repeated path or a value that is no digest taken, and the revision
/// raised (an old record would no longer read).
#[test]
fn a_grant_keeps_its_file_digests_and_one_without_them_stays_without() {
    let (temp, root) = scratch();
    put_hand(&root);
    let file = root.as_path().join(FileKind::Trust.filename());
    let hand = include_str!("../../../../fixtures/s16/store/trust-files.json");
    fs::write(&file, hand).unwrap();
    let trust = || {
        TrustReader::open(root.clone())
            .unwrap()
            .read_trust()
            .unwrap()
    };
    let read = trust();
    let files = read.entries[0].listed_files.as_ref().unwrap();
    assert_eq!(
        files
            .iter()
            .map(|(path, digest)| (path.as_str(), digest.as_str()))
            .collect::<Vec<_>>(),
        [
            (
                "driver/device.py",
                hbs_schema::fixtures::digest('b').as_str()
            ),
            ("pack.toml", hbs_schema::fixtures::digest('c').as_str()),
        ]
    );
    assert_eq!(read.entries[1].listed_files, None);
    // Each entry saved again: the same values, and the old one still without the member.
    for entry in &read.entries {
        writer(&root).enable_pack(entry.clone()).unwrap();
    }
    assert_eq!(trust(), read);
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(
        saved,
        serde_json::from_str::<serde_json::Value>(hand).unwrap()
    );
    let twice = hand.replace("\"driver/device.py\"", "\"pack.toml\"");
    let no_digest = hand.replace(&"b".repeat(64), "b");
    for bad in [&twice, &no_digest] {
        assert_ne!(bad, hand);
        fs::write(&file, bad).unwrap();
        assert!(TrustReader::open(root.clone()).is_err(), "{bad}");
        assert_eq!(fs::read(&file).unwrap(), bad.as_bytes());
    }
    fs::remove_dir_all(temp).unwrap();
}

#[test]
fn two_development_folders_and_the_ordinary_content_grant_can_be_revoked_independently() {
    use hbs_machine_store::read::pack_states_in_project;
    let (temp, root) = scratch();
    let store = writer(&root);
    let ordinary = fixtures::trust_record().entries.remove(0);
    let a = temp.join("a/packs");
    let b = temp.join("b/packs");
    let grant = |p: &std::path::Path| {
        let mut e = ordinary.clone();
        e.development_folder = Some(p.join(e.pack.as_str()));
        e
    };
    let first = grant(&a);
    let second = grant(&b);
    for entry in [&ordinary, &first, &second] {
        store.enable_pack(entry.clone()).unwrap();
    }
    let state = |p: &std::path::Path| {
        let read = TrustReader::open(root.clone())
            .unwrap()
            .read_trust()
            .unwrap();
        pack_states_in_project(
            &read,
            &[PackCandidate {
                pack: ordinary.pack.clone(),
                version: ordinary.version,
                place: ordinary.place,
                digest: ordinary.digest.clone(),
            }],
            Some(p),
        )
        .unwrap()[0]
            .state
    };
    assert_eq!(state(&a), PackState::Development);
    assert_eq!(state(&b), PackState::Development);
    store.disable_current_pack(&first).unwrap();
    assert_eq!(state(&a), PackState::Enabled);
    store
        .disable_pack(&ordinary.pack, ordinary.version, ordinary.place)
        .unwrap();
    assert_eq!(state(&a), PackState::NotEnabled);
    assert_eq!(state(&b), PackState::Development);
    assert!(store.disable_current_pack(&first).is_err());
    store.disable_current_pack(&second).unwrap();
    assert_eq!(state(&b), PackState::NotEnabled);
    fs::remove_dir_all(temp).unwrap();
}

/// `hbs pack disable <id>` (package PKX, ADR 0060): one write takes away every grant of the pack
/// (ordinary grants of two versions, a development grant) in the order recorded and keeps every
/// grant of another pack; with none left the answer is empty and the file is not written.
/// Catches a grant of the pack left behind, another pack's grant taken, and a write without a
/// change.
#[test]
fn disabling_a_pack_everywhere_takes_each_of_its_grants_and_nothing_else() {
    let (temp, root) = scratch();
    let store = writer(&root);
    let ordinary = fixtures::trust_record().entries.remove(0);
    let mut newer = ordinary.clone();
    newer.version.minor += 1;
    let mut development = ordinary.clone();
    development.development_folder = Some(
        temp.join("project/.hbstudio/packs")
            .join(ordinary.pack.as_str()),
    );
    let mut other = ordinary.clone();
    other.pack = hbs_schema::fixtures::type_name("other");
    for entry in [&ordinary, &other, &newer, &development] {
        store.enable_pack(entry.clone()).unwrap();
    }
    let removed = store.disable_pack_everywhere(&ordinary.pack).unwrap();
    assert_eq!(removed, [ordinary.clone(), newer, development]);
    let left = TrustReader::open(root.clone())
        .unwrap()
        .read_trust()
        .unwrap()
        .entries;
    assert_eq!(left, [other]);
    let file = root.as_path().join(FileKind::Trust.filename());
    let before = fs::metadata(&file).unwrap().modified().unwrap();
    let bytes = fs::read(&file).unwrap();
    assert!(
        store
            .disable_pack_everywhere(&ordinary.pack)
            .unwrap()
            .is_empty()
    );
    assert_eq!(fs::read(&file).unwrap(), bytes);
    assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), before);
    fs::remove_dir_all(temp).unwrap();
}

#[test]
fn a_hand_bus_open_pins_every_member_omits_the_empty_array_and_rejects_duplicate_units() {
    use serde_json::{Value, json};
    let (_folder, root) = scratch();
    let store = writer(&root);
    let path = root.as_path().join(FileKind::Energize.filename());
    fs::create_dir_all(root.as_path()).unwrap();
    let hand = include_str!("../../../../fixtures/s5/control/bus-open.json");
    let object: Value = serde_json::from_str(hand).unwrap();
    let intent = BusOpenIntent {
        address: fixtures::device_key(),
        unit: Some(7),
        device: name("fan"),
        bench: name("example"),
        driver: hbs_schema::fixtures::type_name("example.fan"),
        pack_digest: digest('a'),
        type_pack_digest: digest('b'),
        open_digest: digest('c'),
        owner: fixtures::owner(),
        expected: vec![(name("serial"), "EXAMPLE0001".into())],
        open_target: vec![(name("bus"), "3".into())],
        roles: vec![(name("aux"), Some(name("off"))), (name("probe"), None)],
    };
    fs::write(&path, hand).unwrap();
    assert_eq!(
        store.bus_opens().unwrap().as_slice(),
        std::slice::from_ref(&intent)
    );
    store.settle_bus_open(&intent).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).unwrap(),
        json!({"store_revision":1,"intentions":[]})
    );
    store.intend_bus_open(intent).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).unwrap(),
        object
    );
    for duplicate in [true, false] {
        let mut bad = object.clone();
        if duplicate {
            let other = bad["bus_opens"][0].clone();
            bad["bus_opens"].as_array_mut().unwrap().push(other);
        } else {
            bad["bus_opens"][0]["open_digest"] = json!("invalid");
        }
        fs::write(&path, serde_json::to_vec(&bad).unwrap()).unwrap();
        assert!(matches!(
            store.bus_opens(),
            Err(StoreError::Malformed { .. })
        ));
    }
}
