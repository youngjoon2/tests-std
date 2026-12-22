//! Package LB-N: the bench read as its two layers, the lines and errors of the command line, what
//! the engine was told against what it reads, and what the layers change of a fingerprint and a
//! lock key. Scratch folders with Hangul and spaces; nothing is opened.

use super::*;
use hbs_files::bench_layers::LocalExpect;
use hbs_schema::language::Language::{English, Korean};
use hbs_wire::control::{ErrorKind, InputFile as Pin};
use std::fs;
use std::path::PathBuf;

const SHARED: &str = include_str!("../../../../../fixtures/s11/bench_layers/desk3.bench.toml");
const LOCAL: &str = include_str!("../../../../../fixtures/s11/bench_layers/desk3.bench.local.toml");
const DRIVER: &str =
    include_str!("../../../../../fixtures/s11/bench_layers/refused/driver/desk3.bench.local.toml");

/// A scratch folder with `desk3.bench.toml` and, when given, its local layer.
fn bench(prefix: &str, local: Option<&str>) -> (PathBuf, PathBuf) {
    let folder = hbs_testkit::scratch_dir(prefix).join("벤치 폴더");
    fs::create_dir_all(&folder).unwrap();
    let shared = folder.join("desk3.bench.toml");
    fs::write(&shared, SHARED).unwrap();
    if let Some(local) = local {
        fs::write(folder.join("desk3.bench.local.toml"), local).unwrap();
    }
    (folder, shared)
}

fn console(path: &Path) -> (Result<LoadedBench, CliError>, String) {
    let mut err = Vec::new();
    let loaded = load(path, None, &LocalExpect::Unchecked, Said::Console(&mut err));
    (loaded, String::from_utf8(err).unwrap())
}

fn pin(path: &Path) -> Pin {
    Pin {
        path: path.to_str().unwrap().into(),
        sha256: hbs_files::digest(&fs::read(path).unwrap()).hex().into(),
    }
}

/// The first line's bytes in both languages (the contract's table). Catches another word, a
/// path written otherwise than `Path::display`, and "none" said as a path.
#[test]
fn the_first_line_names_the_local_layer_or_none_in_both_languages() {
    let path = Path::new("C:\\EXAMPLE\\벤치 폴더\\desk3.bench.local.toml");
    assert_eq!(
        first_line_in(Korean, Some(path)),
        "hbs: 벤치 로컬 층: C:\\EXAMPLE\\벤치 폴더\\desk3.bench.local.toml"
    );
    assert_eq!(
        first_line_in(English, Some(path)),
        "hbs: bench local layer: C:\\EXAMPLE\\벤치 폴더\\desk3.bench.local.toml"
    );
    assert_eq!(first_line_in(Korean, None), "hbs: 벤치 로컬 층: 없음");
    assert_eq!(first_line_in(English, None), "hbs: bench local layer: none");
}

/// The three error lines of the contract's table in both languages. Catches a reason given with
/// a second `hbs:` and path, and a count of other findings than errors.
#[test]
fn the_errors_of_the_bench_layers_are_the_contract_lines() {
    let path = PathBuf::from("C:\\EXAMPLE\\desk3.bench.local.toml");
    let unreadable = crate::BenchLayerFault::Unreadable {
        path: path.clone(),
        error: InputError::Read {
            path: path.clone(),
            detail: "EXAMPLE denied".into(),
        },
    };
    assert_eq!(
        crate::text::bench_layer_in(Korean, &unreadable),
        "hbs: 벤치 로컬 층 C:\\EXAMPLE\\desk3.bench.local.toml: 쓸 수 없음(파일을 읽지 못했다: 운영체제 원문: EXAMPLE denied)"
    );
    assert_eq!(
        crate::text::bench_layer_in(English, &unreadable),
        "hbs: bench local layer C:\\EXAMPLE\\desk3.bench.local.toml: unavailable (could not read file: OS raw text: EXAMPLE denied)"
    );
    let problems = crate::BenchLayerFault::Problems {
        path: path.clone(),
        count: 2,
        found: LocalizedText::render(|_| String::new()),
    };
    assert_eq!(
        crate::text::bench_layer_in(Korean, &problems),
        "hbs: 벤치 로컬 층 C:\\EXAMPLE\\desk3.bench.local.toml: 쓸 수 없음(문제 2개)"
    );
    assert_eq!(
        crate::text::bench_layer_in(English, &problems),
        "hbs: bench local layer C:\\EXAMPLE\\desk3.bench.local.toml: unavailable (2 problems)"
    );
    let name = crate::BenchLayerFault::NotBenchName {
        path: PathBuf::from("benches\\desk.toml"),
    };
    assert_eq!(
        crate::text::bench_layer_in(Korean, &name),
        "hbs: benches\\desk.toml: 벤치 파일의 이름이 아니다(<이름>.bench.toml)"
    );
    assert_eq!(
        crate::text::bench_layer_in(English, &name),
        "hbs: benches\\desk.toml: not a bench file name (<name>.bench.toml)"
    );
}

/// Both layers read, the first line before anything else, the local values and their layers;
/// without the local layer the shared values and the line "none". Catches a local layer looked
/// for elsewhere or skipped, and a bench used before the line is written.
///
/// The console language is this process's one choice, and the tests of this binary that choose
/// choose Korean (`korean_transcript`). Choosing it here first fixes the language of both the
/// line the bench read writes and the bytes it is held against (package LOAD-4N, J148: before,
/// the test read the choice again after the line was written, and a test choosing Korean in
/// between made the two differ).
#[test]
fn a_bench_is_read_as_its_two_layers_and_layered() {
    crate::presentation::korean_transcript();
    let (folder, shared) = bench("lb-n-cli-both", Some(LOCAL));
    let (loaded, said) = console(&shared);
    let loaded = loaded.unwrap_or_else(|e| panic!("{e:?}"));
    let local = folder.join("desk3.bench.local.toml");
    assert_eq!(said, format!("hbs: 벤치 로컬 층: {}\n", local.display()));
    assert_eq!(loaded.shared.bytes, SHARED.as_bytes());
    assert_eq!(
        loaded.local.as_ref().map(|file| file.bytes.as_slice()),
        Some(LOCAL.as_bytes())
    );
    let psu1 = &loaded.bench.devices[0];
    assert_eq!(
        psu1.address.as_ref().map(|a| a.value.rest.as_str()),
        Some("192.0.2.10:5555")
    );
    assert_eq!(
        loaded.layers[0].address,
        Some(hbs_schema::BenchLayer::Local)
    );
    assert_eq!(loaded.bench.devices[3].address, None);
    assert_eq!(loaded.layers[3].address, None);

    fs::remove_file(&local).unwrap();
    let (loaded, said) = console(&shared);
    let loaded = loaded.unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(said, "hbs: 벤치 로컬 층: 없음\n");
    assert_eq!(loaded.local, None);
    assert_eq!(loaded.bench.devices[0].address, None);
    assert_eq!(
        loaded.layers[0].expect,
        Some(hbs_schema::BenchLayer::Shared)
    );
    let _cleanup = fs::remove_dir_all(folder);
}

/// A local layer that cannot be read (a folder of its name) and one with findings stop the
/// bench: no bench, the findings said as diagnostic lines of the local file, then the error.
/// Catches the shared layer used alone when the local layer is unusable (honesty 7).
#[test]
fn an_unusable_local_layer_stops_the_bench() {
    let (folder, shared) = bench("lb-n-cli-unusable", None);
    let local = folder.join("desk3.bench.local.toml");
    fs::create_dir_all(&local).unwrap();
    let (loaded, said) = console(&shared);
    match loaded.map_err(|error| match error {
        CliError::BenchLayer(fault) => Ok(*fault),
        other => Err(other),
    }) {
        Err(Ok(crate::BenchLayerFault::Unreadable { path, .. })) => {
            assert_eq!(path, local)
        }
        Err(other) => panic!("{other:?}"),
        Ok(_) => panic!("a local layer that cannot be read is no layer to leave out"),
    }
    assert_eq!(said, "", "nothing is said before both layers were read");
    fs::remove_dir(&local).unwrap();

    fs::write(&local, DRIVER).unwrap();
    let (loaded, said) = console(&shared);
    match loaded.map_err(|error| match error {
        CliError::BenchLayer(fault) => Ok(*fault),
        other => Err(other),
    }) {
        Err(Ok(crate::BenchLayerFault::Problems { path, count, .. })) => {
            assert_eq!((path, count), (local.clone(), 1));
        }
        Err(other) => panic!("{other:?}"),
        Ok(_) => panic!("a refused local layer gives no bench"),
    }
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines.len(), 2, "{said}");
    assert!(
        lines[1].starts_with(&format!(
            "{}:5:1 error[local-key-not-allowed] ",
            local.display()
        )),
        "{said}"
    );
    let _cleanup = fs::remove_dir_all(folder);
}

/// The engine reads the layers at their own place and holds them against what the client read:
/// absence, place and digest. Catches a local layer used that the client did not see, one
/// missing that it saw, another file pointed at, and a mismatch said in other words than the
/// contract's spelling.
#[test]
fn what_the_engine_was_told_must_be_what_it_reads() {
    let (folder, shared) = bench("lb-n-cli-engine", Some(LOCAL));
    let local = folder.join("desk3.bench.local.toml");
    let shared_pin = pin(&shared);
    let shared_digest = Digest::new(&format!("sha256:{}", shared_pin.sha256)).unwrap();
    let engine = |told: Option<&Pin>| {
        let expect = client_saw(&shared, told)?;
        load(&shared, Some(&shared_digest), &expect, Said::Quiet)
    };
    let mismatch = |result: Result<LoadedBench, CliError>| match result {
        Err(error) => assert_eq!(
            super::super::service::control_error(&error),
            (
                ErrorKind::InvalidRequest,
                Some(hbs_wire::control::BENCH_LOCAL_MISMATCH.into())
            )
        ),
        Ok(_) => panic!("a local layer other than the client's"),
    };
    assert!(engine(Some(&pin(&local))).is_ok());
    mismatch(engine(None));
    mismatch(engine(Some(&Pin {
        sha256: "0".repeat(64),
        ..pin(&local)
    })));
    let elsewhere = folder.join("other.bench.local.toml");
    fs::write(&elsewhere, LOCAL).unwrap();
    mismatch(engine(Some(&pin(&elsewhere))));
    fs::remove_file(&local).unwrap();
    mismatch(engine(Some(&pin(&elsewhere))));
    assert!(engine(None).is_ok());
    let shared_changed = load(
        &shared,
        Some(&hbs_files::digest(b"other")),
        &LocalExpect::Absent,
        Said::Quiet,
    );
    match shared_changed {
        Err(error) => assert_eq!(
            super::super::service::control_error(&error),
            (ErrorKind::InvalidRequest, Some("digest_mismatch".into()))
        ),
        Ok(_) => panic!("a shared layer of other bytes"),
    }
    let _cleanup = fs::remove_dir_all(folder);
}

/// A local layer that cannot be read is refused as the read of a file is: the system's words as
/// the detail. Catches the reason lost in the engine's answer.
#[test]
fn an_unreadable_local_layer_is_answered_as_a_file_read() {
    let error = CliError::from(crate::BenchLayerFault::Unreadable {
        path: PathBuf::from("EXAMPLE.bench.local.toml"),
        error: InputError::Read {
            path: PathBuf::from("EXAMPLE.bench.local.toml"),
            detail: "EXAMPLE denied".into(),
        },
    });
    assert_eq!(
        super::super::service::control_error(&error),
        (ErrorKind::Io, Some("EXAMPLE denied".into()))
    );
}

/// The engine's read of a refused local layer (no console) is the host's refusal whose reason
/// names the findings after the line that counts them. Catches findings the app never sees.
#[test]
fn the_engines_refusal_of_a_local_layer_names_its_findings() {
    let (folder, shared) = bench("lb-n-cli-engine-findings", Some(DRIVER));
    let error = match load(&shared, None, &LocalExpect::Unchecked, Said::Quiet) {
        Err(error) => error,
        Ok(_) => panic!("a refused local layer gives no bench"),
    };
    assert_eq!(
        super::super::service::control_error(&error),
        (
            ErrorKind::InvalidRequest,
            Some("bench_request_refused".into())
        )
    );
    let Some(reason) = super::super::service::control_reason(&error) else {
        panic!("a reason in both languages");
    };
    for text in [&reason.english, &reason.korean] {
        assert!(text.contains("local-key-not-allowed"), "{text}");
    }
    assert!(
        reason.korean.starts_with("hbs: 벤치 로컬 층 "),
        "{}",
        reason.korean
    );
    let _cleanup = fs::remove_dir_all(folder);
}

/// The safety fingerprint is made of the layered bench (`hbs_bench.md` 33.5): the local layer's
/// `expect` changes the identity note and so the text; its `address` alone leaves the text and
/// changes the lock key. The note and the key are made by the calls the opening makes
/// (`identity_of` of the layered device's clues, `DeviceKey::for_device` of the layered device).
/// Catches a fingerprint of the shared layer alone, an address in the fingerprint, and a lock
/// keyed by the shared layer's address.
#[test]
fn the_local_expect_changes_the_fingerprint_and_the_address_the_lock_key() {
    let reported = hbs_bench::ReportedIdentity::Fields(vec![
        ("model".into(), "DP832".into()),
        ("serial".into(), "EXAMPLE0101".into()),
    ]);
    let profile = hbs_bench::DutProfile {
        name: hbs_schema::Name::new("x").unwrap(),
        extends: None,
        sim: None,
        procedures: None,
        features: Vec::new(),
        safe_order: None,
        pause_limit: None,
        idle_limit: None,
        allow_unguarded: Vec::new(),
        command_sets: Vec::new(),
        identify: Vec::new(),
        rails: Vec::new(),
        limits: Vec::new(),
        roles: Vec::new(),
        images: Vec::new(),
        vars: Vec::new(),
        inherited: Vec::new(),
    };
    let made = |local: &str| {
        let (folder, shared) = bench("lb-n-cli-fingerprint", Some(local));
        let loaded = load(&shared, None, &LocalExpect::Unchecked, Said::Quiet)
            .unwrap_or_else(|e| panic!("{e:?}"));
        let _cleanup = fs::remove_dir_all(folder);
        let psu1 = loaded.bench.devices[0].clone();
        let identity = super::super::execute::identity_of(
            psu1.name.as_str(),
            &psu1.expect,
            &reported,
            loaded.layers.first(),
        );
        assert_eq!(
            identity.layer.and_then(|layer| layer.expect),
            Some(hbs_schema::BenchLayer::Local)
        );
        let note = hbs_bench::IdentityNote {
            device: psu1.name.clone(),
            state: identity.state.as_str().into(),
            reported: Some("DP832,EXAMPLE0101".into()),
        };
        let text = hbs_bench::safety_fingerprint_text(&profile, &[], &[note]).unwrap();
        let key = hbs_machine_store::write::DeviceKey::for_device(&psu1)
            .unwrap()
            .unwrap();
        (text, key)
    };
    let (first, first_key) = made(LOCAL);
    let (other_serial, serial_key) = made(&LOCAL.replace("EXAMPLE0101", "EXAMPLE0199"));
    assert_ne!(
        first, other_serial,
        "the local expect is in the fingerprint"
    );
    assert_eq!(first_key, serial_key);
    let (other_address, address_key) = made(&LOCAL.replace("192.0.2.10", "192.0.2.11"));
    assert_eq!(first, other_address, "an address is not in the fingerprint");
    assert_ne!(
        first_key, address_key,
        "the lock follows the layered address"
    );
    assert_eq!(address_key.as_str(), "tcp:192.0.2.11:5555");
}

/// Fix round 1, F3: every place that keys a device it opens or plans to open (the open request,
/// the driver host's locks, a bus-open intent, a recovery plan) takes the key from
/// `device_key`: a device without an address is refused with the contract's words, a written
/// address keeps its own problem, a good one is its normal form. Catches a default key, a key
/// of another device, and the refusal's words lost.
#[test]
fn a_device_without_an_address_has_no_key_to_open() {
    let (folder, shared) = bench("lb-n-cli-key", Some(LOCAL));
    let loaded = load(&shared, None, &LocalExpect::Unchecked, Said::Quiet)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let _cleanup = fs::remove_dir_all(folder);
    let con1 = &loaded.bench.devices[3];
    assert_eq!(con1.address, None);
    match super::super::connection::device_key(con1) {
        Err(CliError::MachineHost { detail, control }) => {
            assert_eq!(control, None);
            assert_eq!(detail.korean, "con1: 쓸 수 없음(주소 없음)");
            assert_eq!(detail.english, "con1: Unavailable (no address)");
        }
        other => panic!("a device without an address: {other:?}"),
    }
    let psu1 = &loaded.bench.devices[0];
    assert_eq!(
        super::super::connection::device_key(psu1)
            .unwrap_or_else(|e| panic!("{e:?}"))
            .map(|key| key.as_str().to_owned()),
        Ok("tcp:192.0.2.10:5555".to_owned())
    );
    let t32 = &loaded.bench.devices[2];
    assert_eq!(
        super::super::connection::device_key(t32)
            .unwrap_or_else(|e| panic!("{e:?}"))
            .map(|key| key.as_str().to_owned()),
        Err(hbs_bench::AddressProblem::HostName)
    );
}

/// Judgment J131 (fix round 1, F2): a session's run or manual request reads the bench files its
/// connection pinned. Catches a local layer made, removed or changed since the connection, and a
/// changed shared layer, taken for the connection's.
#[test]
fn a_bench_changed_since_the_connection_is_not_the_connections() {
    let pin_of = |path: &str, digit: char| Pin {
        path: path.into(),
        sha256: digit.to_string().repeat(64),
    };
    let files = |bench: Pin, local: Option<Pin>| hbs_wire::control::BenchFiles {
        bench,
        bench_local: local,
        profile_chain: vec![pin_of("C:\\EXAMPLE\\board.dut.toml", '9')],
        manual: None,
    };
    let shared = pin_of("C:\\EXAMPLE\\desk3.bench.toml", '1');
    let local = pin_of("C:\\EXAMPLE\\desk3.bench.local.toml", '2');
    let connected = files(shared.clone(), Some(local.clone()));
    assert!(super::super::selection::same_bench(&connected, &connected.clone()).is_ok());
    for (now, what) in [
        (files(shared.clone(), None), "the local layer removed"),
        (
            files(
                shared.clone(),
                Some(pin_of("C:\\EXAMPLE\\desk3.bench.local.toml", '3')),
            ),
            "the local layer changed",
        ),
        (
            files(
                pin_of("C:\\EXAMPLE\\desk3.bench.toml", '4'),
                Some(local.clone()),
            ),
            "the shared layer changed",
        ),
    ] {
        match super::super::selection::same_bench(&connected, &now) {
            Err(error) => assert_eq!(
                super::super::service::control_error(&error),
                (ErrorKind::InvalidRequest, Some("inputs_changed".into())),
                "{what}"
            ),
            Ok(()) => panic!("{what}"),
        }
    }
    let without = files(shared.clone(), None);
    assert!(
        super::super::selection::same_bench(&without, &connected).is_err(),
        "a local layer made since the connection"
    );
}

/// Judgment J131 (fix round 1, F2 and F3): a session's run reads both layers against the pins of
/// its connection (`Destination::Session`). Catches the run's inputs read without the pins: a
/// local layer made, removed or changed, and a shared layer changed, since the connection.
#[test]
fn a_sessions_run_reads_the_layers_its_connection_pinned() {
    let (folder, shared) = bench("lb-n-cli-session", Some(LOCAL));
    let local = folder.join("desk3.bench.local.toml");
    let root = hbs_machine_store::read::StoreRoot::new(folder.join("machine"))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let pinned = hbs_wire::control::BenchFiles {
        bench: pin(&shared),
        bench_local: Some(pin(&local)),
        profile_chain: Vec::new(),
        manual: None,
    };
    let read = |files: &hbs_wire::control::BenchFiles| {
        crate::run::Destination::Session(files, &root).bench(&mut std::io::sink())
    };
    let refused =
        |result: Result<Option<LoadedBench>, CliError>, spelling: &str, what: &str| match result {
            Err(error) => assert_eq!(
                super::super::service::control_error(&error).1.as_deref(),
                Some(spelling),
                "{what}"
            ),
            Ok(_) => panic!("{what}"),
        };
    let loaded = read(&pinned)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .unwrap_or_else(|| panic!("a session run has a bench"));
    assert_eq!(
        loaded.local.map(|file| file.bytes),
        Some(LOCAL.as_bytes().to_vec())
    );

    fs::write(&local, LOCAL.replace("EXAMPLE0101", "EXAMPLE0199")).unwrap();
    refused(
        read(&pinned),
        hbs_wire::control::BENCH_LOCAL_MISMATCH,
        "a local layer changed",
    );
    fs::remove_file(&local).unwrap();
    refused(
        read(&pinned),
        hbs_wire::control::BENCH_LOCAL_MISMATCH,
        "a local layer removed",
    );
    let without = hbs_wire::control::BenchFiles {
        bench_local: None,
        ..pinned.clone()
    };
    assert!(read(&without).is_ok());
    fs::write(&local, LOCAL).unwrap();
    refused(
        read(&without),
        hbs_wire::control::BENCH_LOCAL_MISMATCH,
        "a local layer made",
    );
    fs::write(&shared, format!("{SHARED}# changed\n")).unwrap();
    refused(read(&pinned), "digest_mismatch", "the shared layer changed");
    let _cleanup = fs::remove_dir_all(folder);
}
