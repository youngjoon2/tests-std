//! Contract 51: real value rules and explicit boundaries, without a real machine store.

use std::path::PathBuf;

use hbs_bench::{Address, AddressProblem};
use hbs_files::{AppFolderError, AppFolders, KnownFolder};
use hbs_machine_store::format::{FORMAT_REVISION, FileKind, VERSION_MEMBER};
use hbs_machine_store::read::{StoreDetail, StoreError, StoreRoot, product_root};
use hbs_machine_store::write::{ConformanceLevel, DeviceKey};
use hbs_schema::fixtures::name;

#[test]
fn product_root_uses_only_the_given_local_folder_and_preserves_unavailability() {
    let folders = AppFolders {
        roaming: PathBuf::from(r"C:\EXAMPLE\roaming\hbstudio"),
        local: PathBuf::from(r"C:\EXAMPLE\local\hbstudio"),
        user_packs: PathBuf::from(r"C:\EXAMPLE\local\hbstudio\packs"),
    };
    assert_eq!(
        product_root(Ok(&folders)).unwrap().as_path(),
        PathBuf::from(r"C:\EXAMPLE\local\hbstudio\station")
    );
    let unavailable = AppFolderError::Call {
        folder: KnownFolder::LocalAppData,
        code: -1,
        detail: "example failure".into(),
    };
    assert_eq!(
        product_root(Err(&unavailable)),
        Err(StoreError::AppFolders(unavailable.clone()))
    );
    let no_call = AppFolderError::NoCall {
        folder: KnownFolder::RoamingAppData,
    };
    assert_eq!(
        product_root(Err(&no_call)),
        Err(StoreError::AppFolders(no_call.clone()))
    );
    assert_eq!(
        StoreRoot::new(PathBuf::from("relative/store")),
        Err(StoreError::RootNotAbsolute {
            path: PathBuf::from("relative/store")
        })
    );
}

#[test]
fn file_kinds_and_the_revision_member_are_the_hand_written_contract_table() {
    assert_eq!(FORMAT_REVISION, 1);
    assert_eq!(VERSION_MEMBER, "store_revision");
    assert_eq!(
        FileKind::ALL.map(FileKind::filename),
        [
            "trust.json",
            "conformance.json",
            "permits.json",
            "locks.json",
            "energize.json"
        ]
    );
    assert_eq!(
        hbs_machine_store::fixtures::conformance().capabilities[0].level,
        ConformanceLevel::SelfSimulation
    );
}

#[test]
fn lock_keys_normalize_addresses_and_ignore_units_names_and_identity_clues() {
    let serial = |rest: &str| Address {
        transport: name("serial"),
        rest: rest.into(),
    };
    let tcp = |rest: &str| Address {
        transport: name("tcp"),
        rest: rest.into(),
    };
    let key = DeviceKey::for_address(&serial("COM12")).unwrap();
    assert_eq!(key.as_str(), "serial:COM12");
    assert_eq!(
        DeviceKey::for_address(&serial(r"\\.\com0012")).unwrap(),
        key
    );
    let key = DeviceKey::for_address(&tcp("192.0.2.1:001234")).unwrap();
    assert_eq!(key.as_str(), "tcp:192.0.2.1:1234");
    assert_ne!(DeviceKey::for_address(&tcp("192.0.2.2:1234")).unwrap(), key);
    assert_eq!(
        DeviceKey::for_address(&tcp("localhost:1234")),
        Err(AddressProblem::HostName)
    );
    assert_eq!(
        DeviceKey::for_address(&serial("usb=ffff:0001:EXAMPLE0001"))
            .unwrap()
            .as_str(),
        "serial:usb=FFFF:0001:EXAMPLE0001"
    );

    let mut first = hbs_bench::fixtures::bench_desk3().devices.remove(0);
    if let Some(address) = &mut first.address {
        address.value = tcp("192.0.2.1:1234");
    }
    first.unit = Some(1);
    first.expect = vec![(name("serial"), "EXAMPLE0001".into())];
    let mut second = first.clone();
    second.name = name("different");
    second.unit = Some(2);
    second.expect = vec![(name("serial"), "EXAMPLE0002".into())];
    assert_eq!(DeviceKey::for_device(&first), Some(Ok(key.clone())));
    assert_eq!(DeviceKey::for_device(&second), Some(Ok(key)));
    // ADR 0057 (package LB-N): a device neither bench layer gives an address has no key; no
    // other key stands in for it.
    let mut unaddressed = first;
    unaddressed.address = None;
    assert_eq!(DeviceKey::for_device(&unaddressed), None);
}

#[test]
fn fixture_writers_store_values_that_reopen_through_the_public_readers() {
    let scratch = hbs_testkit::scratch_dir("machine-store-contract");
    let root = StoreRoot::new(scratch.join("저장 자리")).unwrap();
    hbs_machine_store::fixtures::write_trust(&root, &hbs_machine_store::fixtures::trust_record())
        .unwrap();
    hbs_machine_store::fixtures::write_permit(&root, &hbs_machine_store::fixtures::permit())
        .unwrap();
    let reader = hbs_machine_store::read::TrustReader::open(root.clone()).unwrap();
    assert_eq!(
        reader.read_trust().unwrap(),
        hbs_machine_store::fixtures::trust_record()
    );
    let writer = hbs_machine_store::write::MachineStore::open_writer(root).unwrap();
    assert_eq!(
        writer
            .read_permit(&hbs_machine_store::fixtures::permit().id)
            .unwrap(),
        Some(hbs_machine_store::fixtures::permit())
    );
    std::fs::remove_dir_all(scratch).unwrap();
}

#[test]
fn hand_values_keep_trust_permits_evidence_and_process_identity_distinct() {
    use hbs_bench::{IdentityState, ReportedIdentity, Version};
    use hbs_catalog::PackPlace;
    use hbs_machine_store::fixtures;
    use hbs_schema::fixtures::digest;

    let record = fixtures::trust_record();
    assert_eq!(record.entries.len(), 1);
    let entry = &record.entries[0];
    assert_eq!(entry.pack.as_str(), "example.device");
    assert_eq!(
        entry.version,
        Version {
            major: 1,
            minor: 0,
            patch: 0
        }
    );
    assert_eq!(entry.place, PackPlace::Project);
    assert_eq!(entry.digest, digest('a'));
    assert_eq!(entry.interpreter, None);
    let result = fixtures::conformance();
    assert_eq!(result.key.pack, entry.pack);
    assert_eq!(result.key.version, entry.version);
    assert_eq!(result.key.pack_digest, entry.digest);
    assert_eq!(result.key.driver.as_str(), "example.driver");
    assert_eq!(result.capabilities.len(), 1);
    assert_eq!(result.capabilities[0].capability.as_str(), "output");
    assert_eq!(
        result.capabilities[0].level,
        ConformanceLevel::SelfSimulation
    );
    let permit = fixtures::permit();
    assert_eq!(permit.id.as_str(), "example_permit");
    assert_eq!(permit.binding.safety_digest, digest('b'));
    assert_eq!(permit.binding.bench.as_str(), "example_bench");
    assert_eq!(permit.binding.profile.as_str(), "example_profile");
    assert_eq!(permit.binding.test_bundle, None);
    assert_eq!(permit.binding.identities.len(), 1);
    let identity = &permit.binding.identities[0];
    assert_eq!(identity.device.as_str(), "supply");
    assert_eq!(identity.state, IdentityState::Matched);
    assert_eq!(
        identity.reported,
        ReportedIdentity::Fields(vec![("serial".into(), "EXAMPLE0001".into())])
    );
    assert_eq!(permit.expires_utc, 2_000_000_000);
    assert!(!permit.without_watchdog);
    let owner = fixtures::owner();
    assert_eq!(owner.session, "EXAMPLE_SESSION");
    assert_eq!((owner.engine.pid, owner.engine.created), (100, 1000));
    assert_eq!(owner.adapters.len(), 1);
    assert_eq!(
        (
            owner.adapters[0].process.pid,
            owner.adapters[0].process.created
        ),
        (101, 1001)
    );
    assert_eq!(owner.adapters[0].eof_finish_millis, Some(5000));
    assert_eq!(fixtures::device_key().as_str(), "tcp:192.0.2.1:1234");
    let channel = fixtures::channel();
    assert_eq!(
        (
            channel.bench.as_str(),
            channel.device.as_str(),
            channel.endpoint.as_str(),
            channel.channel.as_str(),
            channel.role.as_str()
        ),
        ("example_bench", "supply", "output", "1", "main")
    );
}

/// Catches a store error worded in one language whatever the reader asks for (S7-LANG4, the
/// pack manager's "Cannot read the grant · {reason}"): each error the store words itself is in
/// the language asked for, and the path and the store's own detail stay as written.
#[test]
fn store_errors_are_worded_in_the_language_asked_for() {
    use hbs_schema::language::Language::{English, Korean};
    let file = PathBuf::from(r"C:\EXAMPLE\local\hbstudio\station\trust.json");
    let cases = [
        (
            StoreError::RootNotAbsolute {
                path: PathBuf::from("relative/store"),
            },
            "Path is not absolute · relative/store",
            "절대 경로가 아님 · relative/store",
        ),
        (
            StoreError::AppFolders(AppFolderError::NoCall {
                folder: KnownFolder::LocalAppData,
            }),
            "No app folder lookup",
            "응용 프로그램 폴더 조회를 쓸 수 없음",
        ),
        (
            StoreError::AppFolders(AppFolderError::Call {
                folder: KnownFolder::LocalAppData,
                code: -1,
                detail: "example failure".into(),
            }),
            "App folder · -1 · OS raw text: example failure",
            "응용 프로그램 폴더 · -1 · 운영체제 원문: example failure",
        ),
        (
            StoreError::VersionUnknown {
                file: file.clone(),
                found: "9".into(),
                excerpt: None,
            },
            r"C:\EXAMPLE\local\hbstudio\station\trust.json · Value unknown to this version 9",
            r"C:\EXAMPLE\local\hbstudio\station\trust.json · 이 버전이 모르는 값 9",
        ),
        (
            StoreError::Conflict {
                file,
                detail: StoreDetail::new(hbs_schema::human_text!("EXAMPLE detail", "EXAMPLE 세부")),
            },
            r"C:\EXAMPLE\local\hbstudio\station\trust.json · EXAMPLE detail",
            r"C:\EXAMPLE\local\hbstudio\station\trust.json · EXAMPLE 세부",
        ),
    ];
    for (error, english, korean) in cases {
        assert_eq!(error.message_in(English), english, "{error:?}");
        assert_eq!(error.message_in(Korean), korean, "{error:?}");
    }
}
