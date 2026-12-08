#![cfg(test)]
#![cfg(feature = "fixtures")]
mod rsp;
use super::Run;
use crate::{FieldDeclaration, ReadingDeclaration, conformance::*};
use hbs_schema::{Digest, Name, Origin, TypeId, UnitTable, ValueType};
use hbs_testkit::{Limits, Role};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

const DRIVER: &str = include_str!("../../../../fixtures/s3/conformance/replay-driver.transcript");
const TWIN: &str = include_str!("../../../../fixtures/s3/conformance/replay-twin.transcript");
fn case(key: &str) -> &'static str {
    let mut lines = include_str!("../../../../fixtures/s3/conformance/replay.cases").lines();
    assert_eq!(lines.next(), Some("hbs-conformance-replay-cases 1"));
    lines
        .find_map(|line| {
            line.split_once('|')
                .filter(|(name, _)| *name == key)
                .map(|(_, value)| value)
        })
        .unwrap()
}
fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}
/// The worker of a process test of the runner runs while no other supervised test of this binary
/// runs (`hbs_testkit::supervise_alone`, package FU3-CONF): the runner waits for the launch and
/// each answer of the replayed driver and twin up to the product's `LIMIT` (5 s,
/// `connection.rs`), which the load of other process tests must not pass.
fn supervised(test: &str) -> bool {
    hbs_testkit::supervise_alone(
        test,
        Limits {
            case: Duration::from_secs(60),
            reap: Duration::from_secs(10),
        },
    ) == Role::Supervisor
}
fn program(folder: &Path, filename: &str, text: &str) -> PathBuf {
    let current = std::env::current_exe().unwrap();
    let source = current
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("hbs-peer.exe");
    assert!(
        source.is_file(),
        "build hbs_testkit before the process tests"
    );
    let program = folder.join(filename);
    fs::copy(source, &program).unwrap();
    fs::write(
        hbs_testkit::peer::script_path(&program),
        text.replace("@VERSION@", env!("CARGO_PKG_VERSION")),
    )
    .unwrap();
    program
}
fn request(folder: &Path, driver: &str, twin: &str) -> ConformanceRequest {
    let manifest = hbs_bench::fixtures::manifest_relay8();
    let mut descriptor = hbs_bench::fixtures::descriptor_relay8();
    descriptor.channels.as_mut().unwrap().count.value = 1;
    let empty = ReadingDeclaration {
        fields: Vec::new(),
        origin: Origin::Acknowledged,
        aggregate: false,
    };
    let kind = TypeCase {
        id: TypeId::parse("relay@1").unwrap(),
        per_channel: true,
        groups: vec![name("readback")],
        verbs: ["close", "open"]
            .into_iter()
            .map(|text| Verb {
                name: name(text),
                group: None,
                params: Vec::new(),
                output: empty.clone(),
                confirmed_by: Some(name("state")),
            })
            .collect(),
        readings: vec![Reading {
            name: name("state"),
            group: Some(name("readback")),
            params: Vec::new(),
            event: false,
            output: ReadingDeclaration {
                fields: vec![FieldDeclaration {
                    name: name("state"),
                    value_type: ValueType::Enum(vec![name("open"), name("closed")]),
                }],
                origin: Origin::Acknowledged,
                aggregate: false,
            },
        }],
        streams: Vec::new(),
        safe: vec![SafePosition {
            position: Some(name("open")),
            verb: Some(name("open")),
        }],
        twin_roles: vec![name("relay_role")],
    };
    let digest = Digest::new(&format!("sha256:{}", "0".repeat(64))).unwrap();
    let key = ConformanceKey {
        pack: manifest.id,
        version: manifest.version,
        pack_digest: digest.clone(),
        driver: manifest.drivers[0].id.clone(),
    };
    let vectors = required_vectors(std::slice::from_ref(&kind), &key.driver).unwrap();
    ConformanceRequest {
        executable: program(folder, "driver.exe", driver),
        pack_dir: folder.to_path_buf(),
        program: super::super::DriverProgram::Descriptor("relay.driver.toml".into()),
        key,
        peer: TestPeer::Descriptor(Box::new(descriptor)),
        vectors,
        declarations: Declarations {
            types: vec![kind],
            settings: Vec::new(),
            target: Vec::new(),
            units: UnitTable::product(),
            twin: TwinSource {
                executable: program(folder, "twin.exe", twin),
                registry_digest: digest.clone(),
                inputs: vec![
                    TwinInput {
                        kind: TwinInputKind::Type,
                        digest: digest.clone(),
                        path: folder.join("type.toml"),
                    },
                    TwinInput {
                        kind: TwinInputKind::Dut,
                        digest,
                        path: folder.join("dut.toml"),
                    },
                ],
            },
        },
    }
}
/// The byte descriptor of a request of these tests.
fn descriptor_of(request: &mut ConformanceRequest) -> &mut hbs_bench::descriptor::Descriptor {
    match &mut request.peer {
        TestPeer::Descriptor(descriptor) => descriptor,
        TestPeer::Rsp(_) => panic!("a descriptor request"),
    }
}
fn journal(program: &Path, script: &str) {
    let bytes = fs::read_to_string(hbs_testkit::peer::journal_path(program)).unwrap();
    let actual = bytes
        .lines()
        .filter(|line| !line.starts_with("# arg "))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let expected = script
        .replace("@VERSION@", env!("CARGO_PKG_VERSION"))
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    assert_eq!(actual, expected);
}

#[test]
fn wrong_answers_are_made_from_the_held_reply_alone() {
    // Mutation (FX-CONF): the answer to another transaction keeps its number or breaks at
    // 0xFFFF, the exception keeps the reply's PDU, length or function code, or a fault is
    // made from anything but the held reply.
    let mut framing = hbs_bench::fixtures::descriptor_relay8().framing;
    framing.kind = hbs_bench::descriptor::FramingKind::ModbusTcp;
    framing.terminator = None;
    let bytes = |wire: &str| super::super::peer_frame::unhex(wire).unwrap();
    let mut lines = include_str!("../../../../fixtures/s9/conformance/peer.cases").lines();
    assert_eq!(lines.next(), Some("hbs-conformance-modbus-peer 1"));
    let mut seen = 0;
    for line in lines.filter(|line| line.starts_with("wrong|")) {
        let [_, fault, held, wrong] = line.split('|').collect::<Vec<_>>()[..] else {
            panic!("{line}")
        };
        assert_eq!(
            super::calls::wrong_answer(fault, bytes(held), &framing).unwrap(),
            bytes(wrong),
            "{line}"
        );
        seen += 1;
    }
    assert_eq!(seen, 5);
    let line = hbs_bench::fixtures::descriptor_relay8().framing;
    assert!(super::calls::wrong_answer("another_transaction", b"on\r\n".to_vec(), &line).is_err());
}

#[test]
fn replayed_driver_and_independent_twin_match_typed_values_safety_and_exact_journals() {
    if supervised(
        "conformance::runner::tests::replayed_driver_and_independent_twin_match_typed_values_safety_and_exact_journals",
    ) {
        return;
    }
    let folder = std::env::current_dir().unwrap();
    let mut request = request(&folder, DRIVER, TWIN);
    let args = ["-X", "utf8", "-u", "-B", "adapter.py"];
    request.program = DriverProgram::Executable(args.into_iter().map(Into::into).collect());
    ConformanceSession::open(request.clone()).unwrap();
    let mut undeclared = request.clone();
    let mut extra = undeclared.vectors[0].clone();
    extra.id = name("undeclared_group");
    extra.capability = Capability::Group(name("absent"));
    undeclared.vectors.push(extra);
    assert!(ConformanceSession::open(undeclared).is_err());
    let kind = &request.declarations.types[0];
    let vector = &request.vectors[0];
    let mut run = Run::new(&request, vector, kind, 0).unwrap();
    run.handshake(1).unwrap();
    run.open().unwrap();
    run.check_open().unwrap();
    run.invoke(hbs_engine::CallKind::Verb, &name("close"), &[], 0)
        .unwrap();
    run.invoke(hbs_engine::CallKind::Reading, &name("state"), &[], 0)
        .unwrap();
    run.compare_twin().unwrap();
    run.declared_plan(1, 0).unwrap();
    run.safe().unwrap();
    // The safety command retains its own bytes after independent confirmation reads.
    assert_eq!(run.last.as_ref().unwrap().sent, b"relay off 1\r\n");
    run.compare_twin().unwrap();
    run.close().unwrap();
    run.driver.cleanup().unwrap();
    assert!(run.twin.is_none(), "close must reap the independent twin");
    journal(&request.executable, DRIVER);
    let actual = fs::read_to_string(hbs_testkit::peer::journal_path(&request.executable)).unwrap();
    assert_eq!(
        actual
            .lines()
            .filter_map(|l| l.strip_prefix(hbs_testkit::peer::JOURNAL_ARG_PREFIX))
            .collect::<Vec<_>>(),
        args
    );
    journal(&request.declarations.twin.executable, TWIN);
}

#[test]
fn a_well_formed_wrong_byte_peer_state_fails_the_independent_twin_comparison() {
    if supervised(
        "conformance::runner::tests::a_well_formed_wrong_byte_peer_state_fails_the_independent_twin_comparison",
    ) {
        return;
    }
    // A worker of its own where no language is selected: the failure reads in English.
    let failure = wrong_state_failure();
    assert!(
        failure.contains("independent twin differs: expected") && !failure.contains("독립 쌍둥이"),
        "{failure}"
    );
    without_debug_form(&failure);
}

#[test]
fn the_failure_of_a_wrong_byte_peer_state_reads_in_korean_when_korean_is_selected() {
    // Mutation (FU-ENG): a step failure keeps its English words, or mixes both, when the host
    // selected Korean for the console.
    if supervised(
        "conformance::runner::tests::the_failure_of_a_wrong_byte_peer_state_reads_in_korean_when_korean_is_selected",
    ) {
        return;
    }
    assert_eq!(
        crate::text::select(hbs_schema::language::Language::Korean),
        Ok(())
    );
    let failure = wrong_state_failure();
    assert!(
        failure.contains("독립 쌍둥이와 다르다: 기대") && !failure.contains("independent twin"),
        "{failure}"
    );
    without_debug_form(&failure);
}

/// FU3-ENG E4: the values a failure compares read as `<name>=<wire spelling>`, not as their
/// `Debug` form. The slip: the readings shown as `[(Name("state"), Word(..))]` again.
fn without_debug_form(failure: &str) {
    for form in ["Name(", "Word(", "Quantity {", "[("] {
        assert!(!failure.contains(form), "{form}: {failure}");
    }
    assert!(failure.contains("state="), "{failure}");
}

/// The failure of the twin comparison after the byte peer and the replayed driver both hold
/// the wrong state, with the bytes of the reading it compared.
fn wrong_state_failure() -> String {
    let folder = std::env::current_dir().unwrap();
    let mut request = request(&folder, DRIVER, TWIN);
    descriptor_of(&mut request).sim.as_mut().unwrap().rules[0].set[0]
        .1
        .value = hbs_bench::descriptor::SettingAtom::Text("open".into());
    // The replayed driver's read is also wrong in the same direction. Only the independent
    // typed twin retains the hand-declared expected closed value.
    let driver = DRIVER.replacen(case("closed-value"), case("open-value"), 1);
    fs::write(
        hbs_testkit::peer::script_path(&request.executable),
        driver.replace("@VERSION@", env!("CARGO_PKG_VERSION")),
    )
    .unwrap();
    let mut run = Run::new(
        &request,
        &request.vectors[0],
        &request.declarations.types[0],
        0,
    )
    .unwrap();
    run.handshake(1).unwrap();
    run.open().unwrap();
    run.invoke(hbs_engine::CallKind::Verb, &name("close"), &[], 0)
        .unwrap();
    run.invoke(hbs_engine::CallKind::Reading, &name("state"), &[], 0)
        .unwrap();
    let failure = run
        .compare_twin()
        .unwrap_err()
        .text(crate::text::language())
        .to_owned();
    assert_eq!(
        run.failure_bytes(
            &VectorStep::ExpectTwin,
            run.driver.writes.len(),
            run.driver.reads.len()
        ),
        (b"relay read 1\r\n".to_vec(), b"off\r\n".to_vec())
    );
    run.driver.cleanup().unwrap();
    run.twin.as_mut().unwrap().cleanup().unwrap();
    failure
}

#[test]
fn clean_eof_without_saved_safety_bytes_is_a_failure() {
    if supervised("conformance::runner::tests::clean_eof_without_saved_safety_bytes_is_a_failure") {
        return;
    }
    let folder = std::env::current_dir().unwrap();
    let driver = include_str!("../../../../fixtures/s3/conformance/replay-eof-empty.transcript");
    let twin = TWIN.lines().take(5).collect::<Vec<_>>().join("\n") + "\n! hold\n";
    let request = request(&folder, driver, &twin);
    let mut run = Run::new(
        &request,
        &request.vectors[0],
        &request.declarations.types[0],
        0,
    )
    .unwrap();
    run.handshake(1).unwrap();
    run.open().unwrap();
    assert!(
        run.eof_case(false, false)
            .unwrap_err()
            .english
            .contains("saved safe bytes/order differ")
    );
    run.driver.cleanup().unwrap();
    run.twin.as_mut().unwrap().cleanup().unwrap();
    journal(&request.executable, driver);
    journal(&request.declarations.twin.executable, &twin);
}

#[test]
fn driver_clock_is_checked_before_an_independent_value_can_be_compared() {
    if supervised(
        "conformance::runner::tests::driver_clock_is_checked_before_an_independent_value_can_be_compared",
    ) {
        return;
    }
    let folder = std::env::current_dir().unwrap();
    let driver = DRIVER.replacen(case("adapter-clock"), case("device-clock"), 1);
    let request = request(&folder, &driver, TWIN);
    let mut run = Run::new(
        &request,
        &request.vectors[0],
        &request.declarations.types[0],
        0,
    )
    .unwrap();
    run.handshake(1).unwrap();
    run.open().unwrap();
    run.invoke(hbs_engine::CallKind::Verb, &name("close"), &[], 0)
        .unwrap();
    assert!(
        run.invoke(hbs_engine::CallKind::Reading, &name("state"), &[], 0)
            .unwrap_err()
            .english
            .contains("origin, clock or interval")
    );
    run.driver.cleanup().unwrap();
    run.twin.as_mut().unwrap().cleanup().unwrap();
}

// FX-CONF F1: the two Modbus TCP wrong answers of the runner against replayed drivers that
// keep and that break the rules of contract 35, 32.5.1 (fixtures/s9/conformance/tcp-*).
const TCP_TWIN: &str = include_str!("../../../../fixtures/s9/conformance/tcp-twin.transcript");
const TCP_ANOTHER: &str =
    include_str!("../../../../fixtures/s9/conformance/tcp-another.transcript");
const TCP_ANOTHER_KEPT: &str =
    include_str!("../../../../fixtures/s9/conformance/tcp-another-kept.transcript");
const TCP_EXCEPTION: &str =
    include_str!("../../../../fixtures/s9/conformance/tcp-exception.transcript");
const TCP_EXCEPTION_UNKNOWN: &str =
    include_str!("../../../../fixtures/s9/conformance/tcp-exception-unknown.transcript");
const TCP_EXCEPTION_LOST: &str =
    include_str!("../../../../fixtures/s9/conformance/tcp-exception-lost.transcript");

/// The relay request over Modbus TCP: the byte peer's one [sim] rule answers the state query
/// `01 00 00 00 01` with `01 01 00`.
fn tcp_request(folder: &Path, driver: &str, twin: &str) -> ConformanceRequest {
    use hbs_bench::{
        descriptor::{FramingKind, SimRule},
        template::{TemplateContext, parse_template},
    };
    let mut request = request(folder, driver, twin);
    let range = descriptor_of(&mut request).range;
    let template = |text: &str, context| {
        parse_template(text, range, context, &UnitTable::product())
            .value
            .unwrap()
    };
    let descriptor = descriptor_of(&mut request);
    descriptor.framing.kind = FramingKind::ModbusTcp;
    descriptor.framing.terminator = None;
    descriptor.sim.as_mut().unwrap().rules = vec![SimRule {
        request: template("01 00 00 00 01", TemplateContext::SimRequest),
        set: Vec::new(),
        captures: Vec::new(),
        reply: Some(template("01 01 00", TemplateContext::SimReply)),
        reply_cases: None,
        map: Vec::new(),
    }];
    request
}

/// One wrong answer of the runner on a freshly opened Modbus TCP device of `driver`, in the
/// case folder's subfolder `label` (each replay peer writes its own journal): the verdict, the
/// notes and the bytes the runner put into the driver's tunnel.
fn tcp_fault(
    label: &str,
    driver: &str,
    fault: &str,
) -> (Result<(), LocalizedText>, Vec<String>, Vec<Vec<u8>>) {
    let folder = std::env::current_dir().unwrap().join(label);
    fs::create_dir_all(&folder).unwrap();
    let request = tcp_request(&folder, driver, TCP_TWIN);
    let kind = &request.declarations.types[0];
    let mut run = Run::new(&request, &request.vectors[0], kind, 0).unwrap();
    run.handshake(1).unwrap();
    run.open().unwrap();
    let reads = run.driver.reads.len();
    let verdict = run.fault(&kind.readings[0], fault);
    let notes = run
        .notes
        .iter()
        .map(|note| note.text.english.clone())
        .collect();
    let input = run.driver.reads[reads..].to_vec();
    run.driver.cleanup().unwrap();
    run.twin.as_mut().unwrap().cleanup().unwrap();
    (verdict, notes, input)
}

fn hex(wire: &str) -> Vec<u8> {
    super::super::peer_frame::unhex(wire).unwrap()
}

#[test]
fn the_answer_to_another_transaction_must_lose_the_association() {
    // Mutation: the runner leaves the case out or takes it as passed, does not renumber the
    // held answer, or lets a driver that keeps the association after it pass.
    if supervised(
        "conformance::runner::tests::the_answer_to_another_transaction_must_lose_the_association",
    ) {
        return;
    }
    let (verdict, notes, input) = tcp_fault("lost", TCP_ANOTHER, "another_transaction");
    assert_eq!(verdict, Ok(()));
    assert_eq!(input, [hex("00 02 00 00 00 04 01 01 01 00")]);
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("Modbus TCP answer to another transaction")),
        "{notes:?}"
    );
    let (verdict, notes, _) = tcp_fault("kept", TCP_ANOTHER_KEPT, "another_transaction");
    let kept = verdict.unwrap_err().english;
    // The failure carries the wrong driver's whole answer: its last scripted reply line.
    let answer = TCP_ANOTHER_KEPT
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix("< "))
        .unwrap();
    assert!(
        kept.contains(
            "an exchange after the answer to another transaction was not refused before its write"
        ) && kept.contains(answer),
        "{kept}"
    );
    assert!(!notes.iter().any(|note| note.starts_with("Modbus TCP")));
}

#[test]
fn an_exception_reply_must_be_the_devices_refusal_and_keep_the_association() {
    // Mutation: the runner leaves the case out or takes it as passed, builds another
    // exception, or lets a driver pass that answers the exception with outcome_unknown or
    // loses the association after it.
    if supervised(
        "conformance::runner::tests::an_exception_reply_must_be_the_devices_refusal_and_keep_the_association",
    ) {
        return;
    }
    let (verdict, notes, input) = tcp_fault("kept", TCP_EXCEPTION, "exception");
    assert_eq!(verdict, Ok(()));
    assert_eq!(
        input,
        [
            hex("00 01 00 00 00 03 01 81 04"),
            hex("00 02 00 00 00 04 01 01 01 00")
        ]
    );
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("Modbus TCP exception reply")),
        "{notes:?}"
    );
    let (verdict, _, _) = tcp_fault("unknown", TCP_EXCEPTION_UNKNOWN, "exception");
    let unknown = verdict.unwrap_err().english;
    assert!(
        unknown.contains("a Modbus TCP exception reply is not the device's refusal")
            && unknown.contains("outcome_unknown"),
        "{unknown}"
    );
    let (verdict, notes, _) = tcp_fault("lost", TCP_EXCEPTION_LOST, "exception");
    let lost = verdict.unwrap_err().english;
    assert!(
        lost.contains(
            "the exchange after a Modbus TCP exception reply did not read its own answer"
        ) && lost.contains("response association was lost"),
        "{lost}"
    );
    assert!(!notes.iter().any(|note| note.starts_with("Modbus TCP")));
}
