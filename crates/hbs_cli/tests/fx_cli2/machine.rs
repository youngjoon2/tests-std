//! The words of the PC store host (`src/machine.rs`) in both languages (FX-CLI request 4): a
//! host refusal carries its English and its Korean words, and the console and the control reply
//! each take their own. Through the public functions with a store under the case folder; no
//! process, no device. The slips these catch: a Korean text under `english` (the one language of
//! before), and a Rust `Debug` form of an address problem instead of its words.

use hbs_cli::{CliError, DeviceEvidence, persist_journal, session_evidence};
use hbs_machine_store::{fixtures as f, read::StoreRoot, write as m};
use hbs_schema::{Name, TypeId};

fn name(value: &str) -> Name {
    Name::new(value).unwrap()
}

/// The English and the Korean words of a host refusal.
fn words(error: CliError) -> (String, String) {
    match error {
        CliError::MachineHost { detail, .. } => (detail.english, detail.korean),
        other => panic!("not a host refusal: {other:?}"),
    }
}

fn root(label: &str) -> StoreRoot {
    StoreRoot::new(hbs_testkit::scratch_dir(label).join("machine")).unwrap()
}

/// A session device without evidence: the conformance keys of the session are missing.
#[test]
fn missing_conformance_keys_are_said_in_both_languages() {
    let root = root("fx-cli2-evidence");
    let mut session = hbs_engine::SessionDescription {
        bench: name("example_bench"),
        profile: name("example_profile"),
        fingerprint: f::permit().binding.safety_digest,
        test_bundle: None,
        connections: Vec::new(),
        devices: vec![hbs_engine::SessionDevice {
            name: name("supply"),
            connection: name("c"),
            roles: Vec::new(),
            expected: Vec::new(),
            reported: hbs_bench::ReportedIdentity::NoQuery,
            declared_groups: Vec::new(),
            pack_state: hbs_catalog::PackState::Enabled,
            verification: Vec::new(),
            health_declared: false,
            protection_readback: false,
        }],
    };
    let sources: Vec<DeviceEvidence> = Vec::new();
    let error = session_evidence(&root, &mut session, &sources, None).unwrap_err();
    assert_eq!(
        words(error),
        (
            "A device's conformance key is missing or given twice".to_owned(),
            "장비별 적합성 키가 빠졌거나 중복됨".to_owned()
        )
    );
}

/// A bench of one device whose address is a host name (refused by the address rules of this
/// version), decoded from hand-written bytes.
fn bench() -> hbs_bench::Bench {
    let tree = hbs_files::parse_toml(
        b"schema = 1\nname = \"example_bench\"\n\n[device.supply]\ndriver = \"std.supply\"\naddress = \"tcp:localhost:5025\"\n",
    )
    .unwrap();
    hbs_bench::decode_bench(&tree, None).value.unwrap()
}

fn channel(device: &str) -> hbs_engine::SessionChannel {
    hbs_engine::SessionChannel {
        device: name(device),
        endpoint: name("out"),
        role: name("main"),
        channel: "1".to_owned(),
    }
}

/// A journal entry for a device the bench does not have, and an energize plan for a device whose
/// address cannot be a lock key: each refusal in both languages, the address problem in words.
/// Before the fix the first was Korean only and the second was `장비 주소: HostName`.
#[test]
fn a_journal_entry_the_bench_cannot_hold_is_said_in_both_languages() {
    let root = root("fx-cli2-journal");
    let store = m::MachineStore::open_writer(root).unwrap();
    let bench = bench();
    let missing = persist_journal(
        &store,
        &f::owner(),
        &bench,
        &name("example_profile"),
        &[],
        channel("missing"),
        hbs_engine::JournalChange::Settle(hbs_engine::JournalSettlement::Commanded),
    )
    .unwrap_err();
    assert_eq!(
        words(missing),
        (
            "No device of the journal entry in the bench: missing".to_owned(),
            "기록부 장비 없음: missing".to_owned()
        )
    );
    let address = persist_journal(
        &store,
        &f::owner(),
        &bench,
        &name("example_profile"),
        &[],
        channel("supply"),
        hbs_engine::JournalChange::Intend(hbs_engine::JournalIntent::Energize(
            hbs_engine::JournalPlan {
                type_id: TypeId::parse("supply@1").unwrap(),
                position: None,
                revision: 1,
                entries: Vec::new(),
            },
        )),
    )
    .unwrap_err();
    assert_eq!(
        words(address),
        (
            "Device address: Host names are unavailable".to_owned(),
            "장비 주소: 호스트 이름을 사용할 수 없음".to_owned()
        )
    );
    assert!(store.survivors().unwrap().is_empty());
}
