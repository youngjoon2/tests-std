//! FX-CLI5 (FR judgment 96 on the FX-CLI3 request 4 and the FX-GEN2 request 2): the refusal of
//! a controlled run whose saved profile chain is not the one it read says its cause in one
//! language, the console's on stderr and each word in its own language on the wire (acceptance
//! 2), held against the real `hbs.exe engine` with `--lang en` and `--lang ko`. And (the
//! FX-SIMCMD request 2, acceptance 3) one code command host for every run.

use crate::support;
use futures::{StreamExt, executor::block_on};
use hbs_rpc::{
    Connection, DevicePolicy, Event, Intake, LaunchSpec, Message, MessageKind, Termination,
    wait_until,
};
use hbs_wire::{control as c, device::Body};
use std::path::{Path, PathBuf};
use std::{ffi::OsString, fs, time::Duration};

/// The hand control transcript of a start of the stage-1 project's `limit_static` on `board_a`
/// (`fixtures/s3/control/c_refused.transcript`): its handshake and its start's digests.
const REFUSED: &str = include_str!("../../../../fixtures/s3/control/c_refused.transcript");
const LIMIT: Duration = Duration::from_secs(30);

/// The params of the first request `method` of the transcript.
fn params(method: c::Method) -> Message {
    REFUSED
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .map(|line| Message::parse(line.as_bytes()).unwrap())
        .find(|message| {
            matches!(&message.kind, MessageKind::Request { method: got, .. } if got == method.as_str())
        })
        .unwrap_or_else(|| panic!("the transcript has no {}", method.as_str()))
}

fn call(connection: &mut Connection, method: c::Method, params: &hbs_rpc::RawValue) -> Message {
    let mut pending = connection.request(method.as_str(), Some(params)).unwrap();
    wait_until(&mut pending, LIMIT).unwrap().unwrap()
}

fn hangul(text: &str) -> bool {
    text.chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c))
}

/// A start whose saved chain names two files where the run reads one (`board_a` extends no
/// profile) is refused before its run folder: the reply's detail is the English cause whatever
/// `--lang` chose, its words are the English sentence with the English cause and the Korean one
/// with the Korean cause, and the engine's own line on stderr is the console's sentence with
/// the cause in the same language. Catches the cause written in the console's language inside
/// the words of the other language (before FX-CLI5, `--lang ko` put `기대 2개, 읽은 1개` in the
/// English words and `--lang en` the English cause in the Korean ones), a stderr line of mixed
/// languages, and a detail that follows `--lang`.
#[test]
fn a_profile_chain_refusal_says_its_cause_in_one_language() {
    if support::supervised("fx_cli5::a_profile_chain_refusal_says_its_cause_in_one_language") {
        return;
    }
    let english = "hbs: Profile chain: Unavailable (expected 2 files, read 1)";
    let korean = "hbs: 프로필 사슬: 쓸 수 없음(기대 2개, 읽은 1개)";
    for language in ["en", "ko"] {
        let case = support::case_folder().join(language);
        fs::create_dir_all(&case).unwrap();
        let executable = support::frozen_install(&case.join("install"), support::Simulator::Real);
        let project = case.join("project");
        support::copy_tree(&support::in_repository("fixtures/s1/project"), &project);
        let output = case.join("runs");
        let mut start = c::Start::decode(params(c::Method::Start).field("params").unwrap())
            .unwrap()
            .value;
        start.tests[0].path = "tests/limit_static.hbt".into();
        start.profile_chain[0].path = "duts/board_a.dut.toml".into();
        start.profile_chain.push(start.profile_chain[0].clone());
        start.output_parent = output.to_str().unwrap().into();

        let (mut connection, mut events) = block_on(hbs_rpc::connect_device(
            LaunchSpec {
                executable,
                args: [OsString::from("--lang"), language.into(), "engine".into()].into(),
                cwd: project,
                environment: support::environment(),
                termination: Termination::SafeOnEof,
            },
            DevicePolicy {
                classify: |_| Intake::Normal,
                reserve: 1,
            },
        ))
        .unwrap();
        let hello = call(
            &mut connection,
            c::Method::Initialize,
            params(c::Method::Initialize).field("params").unwrap(),
        );
        assert!(hello.field("result").is_some(), "{}", hello.raw());
        let answer = call(&mut connection, c::Method::Start, &start.encode().unwrap());
        let reply = c::StartReply::decode(answer.field("result").unwrap()).unwrap();
        assert!(reply.unknown_fields.is_empty());
        assert_eq!(
            reply.value,
            c::StartReply::NotStarted(c::NotStarted {
                target: hbs_wire::Known::Known(c::Target::Simulated),
                reason: c::RefusalData::Load {
                    path: None,
                    detail: "expected 2 files, read 1".into(),
                },
                message: korean.into(),
                words: Some(Box::new(c::ErrorReason {
                    english: english.into(),
                    korean: korean.into(),
                })),
            }),
            "{language}"
        );
        let done = call(
            &mut connection,
            c::Method::Shutdown,
            &c::Shutdown {}.encode().unwrap(),
        );
        assert!(done.field("result").is_some(), "{}", done.raw());
        connection.close_stdin();
        let mut stderr = Vec::new();
        loop {
            match wait_until(&mut events.next(), LIMIT).unwrap() {
                Some(Event::Stderr(bytes)) => stderr.extend(bytes),
                Some(Event::Ended(_)) | None => break,
                Some(other) => panic!("{other:?}"),
            }
        }
        assert!(matches!(
            connection.reap_within(LIMIT),
            hbs_rpc::Reaped::Exited(hbs_rpc::Exit { code: Some(0) })
        ));
        let stderr = String::from_utf8(stderr).unwrap();
        let line = match language {
            "ko" => "hbs: 프로필 사슬: 쓸 수 없음(기대 2개, 읽은 1개)",
            _ => "hbs: profile chain: Unavailable (expected 2 files, read 1)",
        };
        assert_eq!(
            stderr.lines().filter(|said| *said == line).count(),
            1,
            "{language}: {stderr}"
        );
        if language == "en" {
            assert!(!hangul(&stderr), "{stderr}");
        } else {
            assert!(!stderr.contains("expected 2 files"), "{stderr}");
        }
        assert!(!output.exists(), "{language}");
    }
}

/// The `.rs` files under `folder`, each with its path from `base` written with `/`.
fn sources(base: &Path, folder: &Path, out: &mut Vec<(String, String)>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            sources(base, &path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let name = path
                .strip_prefix(base)
                .unwrap()
                .components()
                .map(|part| part.as_os_str().to_str().unwrap())
                .collect::<Vec<_>>()
                .join("/");
            out.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
}

/// Acceptance 3 (FR judgment 96 on the FX-SIMCMD request 2): one host starts the program of a
/// code command for every run, a bench's and a simulation's (`src/packs/command/host.rs`); the
/// other file of this crate that opens a pack's process is the pack test (`hbs pack test`, its
/// conformance vectors in memory, no run) and the two that run a Python or CSV test
/// (`packs/program.rs` reads its syntax, `packs/program/host.rs` runs it; ADR 0076), which call
/// no code command. The tests that run code commands on each target go
/// through it (`bench_run::commands`, `fx_simcmd`). Catches a second host, the bench's
/// `bench/drive/commands.rs` or the simulation's `sim_commands.rs` of before, each with its own
/// program lookup, connection reuse, callback answers and evidence bound.
#[test]
fn one_host_starts_the_code_commands_of_every_run() {
    let base = support::in_repository("crates/hbs_cli/src");
    let mut files = Vec::new();
    sources(&base, &base, &mut files);
    assert!(files.len() > 50, "the sources were not read");
    let opening: Vec<&str> = files
        .iter()
        .filter(|(_, text)| text.contains("PackProcess::open("))
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(
        opening,
        [
            "packs/command/host.rs",
            "packs/command_test.rs",
            "packs/program/host.rs",
            "packs/program.rs",
        ]
    );
}
