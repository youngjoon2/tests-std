//! The stage-2 reference records of contract 29 that package S2-C3 row j1 wrote
//! (`docs/interfaces/hbs_record.md` 16.5), in their typed form, line for line.
//!
//! - The simulator scenarios `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `pair` of the
//!   example project (profile `ecu_a`), the replay-peer scenario `stream_faults`, and the demo
//!   scenario `demo_fan` (contract 30, profile `rig_a`).
//! - `s3_cycle.trace.jsonl`, the attachment of the capture `trace` of `s3_cycle`.
//! - The run input digests the headers cite, with their hashed texts in `hbs_record.md` 16.5.
//!
//! The bytes (`fixtures/s2/runs/`, `fixtures/s2/demo/runs/`) and this typed form were written
//! from one hand-made timeline per scenario (`hbs_record.md` 16.5). Nothing here calls `fold`,
//! `exit_code` or a codec, and nothing reads the embedded records; the one embedded file this
//! module reads is `stream_faults_raw.lines`, the item texts the host could not read, kept as
//! data because they hold wire member names (design 11, rule 5).

use hbs_bench::fixtures::{
    digest_dut_ecu_a, digest_dut_ecu_b, digest_dut_rig_a, digest_sim_ecu_a, digest_sim_rig_a,
};
use hbs_catalog::fixtures::{
    digest_demo_fan_type, digest_demo_pack, digest_demo_registry, digest_example_registry,
    digest_std_can, digest_std_console, digest_std_debugger, digest_std_pack, digest_std_relay,
    digest_std_supply,
};
use hbs_schema::ScopeSeg::{Call, File, Iter, Setup, Step, Teardown, Test};
use hbs_schema::fixtures::{decimal, name, type_id, type_name};
use hbs_schema::{
    ClockName, Digest, InconclusiveReason, NotEvaluatedReason, Origin, SkipReason, Source,
    UnitDecl, Verdict,
};
use hbs_script::fixtures::{
    digest_demo_fan, digest_demo_spin_up, digest_pair_a, digest_pair_b, digest_s1_boot,
    digest_s2_flash, digest_s3_cycle, digest_stream_faults, digest_suite,
};

use crate::fixtures::REFERENCE_RECORD;
use crate::fixtures::build::numbered;
use crate::fixtures::build_b::{
    Judge, MS, act, adr, detail, end_state, enter, event, hex, int, item, leave, let_line, mark,
    port_lost, pth, q, read, release, resource, round, rpm, safe, safe_plan, safe_plan_nothing, st,
    subscribe, tx, verdict, wait_for, wait_met, wd, yes,
};
use crate::{
    DutRef, EndState, Event, EventBody, Flow, Header, ImageRef, InputKind, InputRef, LineOutcome,
    Mode, PackItem, PackRef, PackUnit, ReadCause, ResourceOp, RoleRef, RunSelection, ScopeKind,
    StreamItemLine, Tool, VerdictNote,
};

/// `fixtures/s2/runs/s1_boot.run.jsonl`.
pub const TEXT_RUN_S1_BOOT: &str = include_str!("../../../../fixtures/s2/runs/s1_boot.run.jsonl");
/// `fixtures/s2/runs/s2_flash.run.jsonl`.
pub const TEXT_RUN_S2_FLASH: &str = include_str!("../../../../fixtures/s2/runs/s2_flash.run.jsonl");
/// `fixtures/s2/runs/s3_cycle.run.jsonl`.
pub const TEXT_RUN_S3_CYCLE: &str = include_str!("../../../../fixtures/s2/runs/s3_cycle.run.jsonl");
/// `fixtures/s2/runs/suite.run.jsonl`.
pub const TEXT_RUN_SUITE: &str = include_str!("../../../../fixtures/s2/runs/suite.run.jsonl");
/// `fixtures/s2/runs/stream_faults.run.jsonl`.
pub const TEXT_RUN_STREAM_FAULTS: &str =
    include_str!("../../../../fixtures/s2/runs/stream_faults.run.jsonl");
/// `fixtures/s2/runs/pair.run.jsonl`.
pub const TEXT_RUN_PAIR: &str = include_str!("../../../../fixtures/s2/runs/pair.run.jsonl");
/// `fixtures/s2/demo/runs/demo_fan.run.jsonl`.
pub const TEXT_RUN_DEMO_FAN: &str =
    include_str!("../../../../fixtures/s2/demo/runs/demo_fan.run.jsonl");
/// `fixtures/s2/runs/s3_cycle.trace.jsonl`: the attachment `attachments/trace.jsonl` of
/// `s3_cycle`.
pub const TEXT_TRACE_S3_CYCLE: &str =
    include_str!("../../../../fixtures/s2/runs/s3_cycle.trace.jsonl");
/// `fixtures/s2/runs/stream_faults_raw.lines`: after the version line `hbs-lines 1 raw item`,
/// the JSON texts of the three items of `stream_faults` that the host could not read against
/// the declaration of `bus.frame`, in the order of their message. The record holds each as the
/// `raw` text of its item.
pub const TEXT_RAW_ITEMS_STREAM_FAULTS: &str =
    include_str!("../../../../fixtures/s2/runs/stream_faults_raw.lines");

fn known(fixture: &str, text: &str) -> Digest {
    match Digest::new(text) {
        Some(digest) => digest,
        None => panic!("hbs_record::fixtures::{fixture}: `{text}` is not a digest"),
    }
}

/// The pack digest of the project pack `acme.relay8` 0.1.0 as `fixtures/s2/digests/registry.txt`
/// lists it. `hbs_record` does not see `hbs_files`, whose fixtures hold it.
pub fn digest_pack_acme_relay8() -> Digest {
    known(
        "digest_pack_acme_relay8",
        "sha256:fb83c270307ec430c5da10dc8524d5acae4818cc004d8c4bf8d6e6c522563e05",
    )
}

/// The digest of `fixtures/s2/example/build/ecu_a/app.elf` as `fixtures/s2/digests/example.txt`
/// lists it: the image `app` of `ecu_a` that the header names (`images`).
pub fn digest_image_ecu_a() -> Digest {
    known(
        "digest_image_ecu_a",
        "sha256:aa3fc0bce1e1f8411e9e9a187f179e272e38b49d417eef0f13d48bb9c7ea180f",
    )
}

/// The run input digest of `s1_boot`: lines `test`, `dut`, `sim`, `registry`
/// (`hbs_record.md` 16.5).
pub fn run_input_digest_s1_boot() -> Digest {
    known(
        "run_input_digest_s1_boot",
        "sha256:1bfc09da25479a04bdbdb88da72502417e5bca36bdcf94a59e5f64a983005e6d",
    )
}

/// The run input digest of `s2_flash`: lines `test`, `dut`, `sim`, `registry`.
pub fn run_input_digest_s2_flash() -> Digest {
    known(
        "run_input_digest_s2_flash",
        "sha256:15035a1a1ff9237789179b4af01b14ad71043192a1d5ac89a6b37332b3d827d8",
    )
}

/// The run input digest of `s3_cycle`: lines `test`, `dut`, `sim`, `listed_dut` `ecu_b`,
/// `listed_dut` `ecu_a` (the chain of the listed profile `ecu_b`, leaf first), `registry`.
pub fn run_input_digest_s3_cycle() -> Digest {
    known(
        "run_input_digest_s3_cycle",
        "sha256:ff7bb7bdc77da92932644edacb3ba80769de38ed9c021ff6a52c288c3c5a02ea",
    )
}

/// The run input digest of `suite`: the lines of `s3_cycle`'s form over `suite.hbt`.
pub fn run_input_digest_suite() -> Digest {
    known(
        "run_input_digest_suite",
        "sha256:68353726198d2f857356694c47fa13848480acd8fdf7f584fe2a26915fd131e5",
    )
}

/// The run input digest of `stream_faults`: lines `test`, `dut`, `sim`, `registry`.
pub fn run_input_digest_stream_faults() -> Digest {
    known(
        "run_input_digest_stream_faults",
        "sha256:1b0a85636425d7b7048b47694bae56cb5d63a5a46c126b09c840ad7fee2fd081",
    )
}

/// The run input digest of `pair`: lines `test` `pair_a`, `test` `pair_b`, `dut`, `sim`,
/// `registry`.
pub fn run_input_digest_pair() -> Digest {
    known(
        "run_input_digest_pair",
        "sha256:c072be4bac4c2469efa8f165c9618cef1a069c880e23e95cfed00887a1c17d6a",
    )
}

/// The run input digest of `demo_fan`: lines `test`, `dut`, `sim`, `registry` of the demo
/// project.
pub fn run_input_digest_demo_fan() -> Digest {
    known(
        "run_input_digest_demo_fan",
        "sha256:b2054f0a091ecc5774869f10ffb3f407f9be903a0fa7ea1b182e87b05ef38ebc",
    )
}

/// The text a reference record holds at a masked header place.
fn masked() -> String {
    "*".to_owned()
}

fn input(kind: InputKind, digest: Digest) -> InputRef {
    InputRef {
        kind,
        path: masked(),
        input: digest,
    }
}

fn role(role: &str, type_text: &str) -> RoleRef {
    RoleRef {
        verification: Vec::new(),

        role: name(role),
        type_id: type_id(type_text, 1),
        source: Source::Simulated,
        driver: None,
    }
}

fn pack(id: &str, version: &str, digest: Digest, state: &str) -> PackItem {
    PackItem::Pack(PackRef {
        id: type_name(id),
        version: version.to_owned(),
        digest,
        state: state.to_owned(),
    })
}

/// The header of a run of the example project with `ecu_a` (`hbs_cli.md` 20.8): the test
/// files, the profile, the model, the chain of the listed profile `ecu_b` when a `duts` line
/// names it, and one type file per role of the profile in its order (`main`, `ign`, `probe`,
/// `uart`, `bus`); the plan's roles; the selected packs `acme.relay8` and `std` and the user
/// place that stage 2 does not read; no pack unit; the selection as written; the hash of the
/// image `app`.
fn example_header(
    tests: Vec<Digest>,
    listed: bool,
    input_digest: Digest,
    roles: &[(&str, &str)],
    selection: RunSelection,
) -> EventBody {
    let mut inputs: Vec<InputRef> = tests
        .into_iter()
        .map(|test| input(InputKind::Test, test))
        .collect();
    inputs.push(input(InputKind::Dut, digest_dut_ecu_a()));
    inputs.push(input(InputKind::Sim, digest_sim_ecu_a()));
    if listed {
        inputs.push(input(InputKind::ListedDut, digest_dut_ecu_b()));
        inputs.push(input(InputKind::ListedDut, digest_dut_ecu_a()));
    }
    for digest in [
        digest_std_supply(),
        digest_std_relay(),
        digest_std_debugger(),
        digest_std_console(),
        digest_std_can(),
    ] {
        inputs.push(input(InputKind::Type, digest));
    }
    EventBody::Header(Header {
        arming: None,
        bench: None,
        started_by: None,

        record: REFERENCE_RECORD,
        protocol: 1,
        tool: Tool {
            name: "hbs".to_owned(),
            version: masked(),
        },
        run: masked(),
        started_utc: masked(),
        target: Source::Simulated,
        clock: ClockName::Virtual,
        checked: vec!["test".to_owned(), "plan".to_owned(), "engine".to_owned()],
        dut: DutRef {
            name: name("ecu_a"),
            input: digest_dut_ecu_a(),
        },
        sim_model: Some(digest_sim_ecu_a()),
        registry: digest_example_registry(),
        input_digest,
        inputs,
        path_kinds: Vec::new(),
        roles: roles
            .iter()
            .map(|(role_name, type_text)| role(role_name, type_text))
            .collect(),
        flags: Vec::new(),
        packs: vec![
            pack(
                "acme.relay8",
                "0.1.0",
                digest_pack_acme_relay8(),
                "not_enabled",
            ),
            pack("std", "0.3.0", digest_std_pack(), "product"),
        ],
        units: Vec::new(),
        selection,
        images: vec![ImageRef {
            name: name("app"),
            input: digest_image_ecu_a(),
        }],
        suite: None,
        secrets: None,
    })
}

/// The header of `demo_fan` (`demo-pack.md` 3.7): the demo project with `rig_a`, as the header
/// of `demo_fan_limit` with the test file `fan.hbt` and the plan's two roles.
fn demo_header() -> EventBody {
    EventBody::Header(Header {
        arming: None,
        bench: None,
        started_by: None,

        record: REFERENCE_RECORD,
        protocol: 1,
        tool: Tool {
            name: "hbs".to_owned(),
            version: masked(),
        },
        run: masked(),
        started_utc: masked(),
        target: Source::Simulated,
        clock: ClockName::Virtual,
        checked: vec!["test".to_owned(), "plan".to_owned(), "engine".to_owned()],
        dut: DutRef {
            name: name("rig_a"),
            input: digest_dut_rig_a(),
        },
        sim_model: Some(digest_sim_rig_a()),
        registry: digest_demo_registry(),
        input_digest: run_input_digest_demo_fan(),
        inputs: vec![
            input(InputKind::Test, digest_demo_fan()),
            input(InputKind::Dut, digest_dut_rig_a()),
            input(InputKind::Sim, digest_sim_rig_a()),
            input(InputKind::Type, digest_demo_fan_type()),
            input(InputKind::Type, digest_std_supply()),
        ],
        path_kinds: Vec::new(),
        roles: vec![role("main", "supply"), role("cooler", "demo.fan")],
        flags: Vec::new(),
        packs: vec![
            pack("demo", "0.1.0", digest_demo_pack(), "not_enabled"),
            pack("std", "0.3.0", digest_std_pack(), "product"),
        ],
        units: vec![PackUnit {
            pack: type_name("demo"),
            unit: UnitDecl {
                symbol: "rpm".to_owned(),
                dimension: "demo.rotation".to_owned(),
                factor: decimal(1, 0),
            },
        }],
        selection: RunSelection::default(),
        images: Vec::new(),
        suite: None,
        secrets: None,
    })
}

/// The item text at `index` (from 0) of `stream_faults_raw.lines`.
fn raw_item(index: usize) -> String {
    match TEXT_RAW_ITEMS_STREAM_FAULTS.lines().nth(index + 1) {
        Some(text) => text.to_owned(),
        None => panic!("hbs_record::fixtures: stream_faults_raw.lines has no item {index}"),
    }
}

/// The typed form of `s1_boot.run.jsonl`, line for line (`hbs_record.md` 16.5).
pub fn events_s1_boot() -> Vec<Event> {
    let f = digest_s1_boot();
    numbered(vec![
        example_header(
            vec![digest_s1_boot()],
            false,
            run_input_digest_s1_boot(),
            &[("main", "supply"), ("ign", "relay"), ("uart", "console")],
            RunSelection::default(),
        ),
        safe_plan("ign", "1", "open"),
        safe_plan("main", "1", "off"),
        safe_plan("uart", "twin", "close"),
        enter(
            st(&f, 6, &[File, Test(1)]),
            ScopeKind::Test,
            Some("Power-on boot check"),
            0,
            None,
        ),
        enter(
            st(&f, 10, &[File, Test(1), Step(1)]),
            ScopeKind::Step,
            Some("Apply power"),
            0,
            None,
        ),
        act(
            st(&f, 11, &[File, Test(1), Step(1)]),
            "main",
            "set",
            vec![("voltage", q(12, 0, "V")), ("limit", q(2, 0, "A"))],
            0,
        ),
        read(
            Some(st(&f, 12, &[File, Test(1), Step(1)])),
            "main",
            "setpoint",
            ReadCause::Precondition,
            vec![],
            0,
            vec![
                ("voltage", q(12, 0, "V"), Origin::SetpointReadback),
                ("limit", q(2, 0, "A"), Origin::SetpointReadback),
            ],
        ),
        act(
            st(&f, 12, &[File, Test(1), Step(1)]),
            "main",
            "on",
            vec![],
            0,
        ),
        leave(
            st(&f, 10, &[File, Test(1), Step(1)]),
            ScopeKind::Step,
            Flow::RanToEnd,
            0,
            None,
        ),
        enter(
            st(&f, 14, &[File, Test(1), Step(2)]),
            ScopeKind::Step,
            Some("Ignition on, DUT boots"),
            0,
            None,
        ),
        subscribe(1, "uart", "line", 0, LineOutcome::Done, None),
        mark(
            1,
            st(&f, 17, &[File, Test(1), Step(2)]),
            Some(0),
            0,
            LineOutcome::Done,
            None,
        ),
        act(
            st(&f, 15, &[File, Test(1), Step(2)]),
            "ign",
            "close",
            vec![],
            0,
        ),
        read(
            Some(st(&f, 18, &[File, Test(1), Step(2)])),
            "main",
            "current",
            ReadCause::Window,
            vec![],
            0,
            vec![("current", q(0, 0, "A"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 18, &[File, Test(1), Step(2)])),
            "main",
            "current",
            ReadCause::Window,
            vec![],
            100 * MS,
            vec![("current", q(0, 0, "A"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 18, &[File, Test(1), Step(2)])),
            "main",
            "current",
            ReadCause::Window,
            vec![],
            200 * MS,
            vec![("current", q(0, 0, "A"), Origin::Measured)],
        ),
        event(
            1,
            1,
            300 * MS,
            vec![item(
                300 * MS,
                Origin::Measured,
                vec![("text", tx("BOOT OK"))],
            )],
            Some((300 * MS, ClockName::Virtual)),
        ),
        verdict(
            st(&f, 17, &[File, Test(1), Step(2)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                window: Some((0, 3000 * MS)),
                evidence: Some((Some(300 * MS), 300 * MS)),
                value: Some(tx("BOOT OK")),
                origin: Some(Origin::Measured),
                samples: 1,
                through: Some(300 * MS),
                ..Judge::none()
            },
        ),
        read(
            Some(st(&f, 18, &[File, Test(1), Step(2)])),
            "main",
            "current",
            ReadCause::Window,
            vec![],
            300 * MS,
            vec![("current", q(25, 2, "A"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 18, &[File, Test(1), Step(2)])),
            "main",
            "current",
            ReadCause::Window,
            vec![],
            400 * MS,
            vec![("current", q(25, 2, "A"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 18, &[File, Test(1), Step(2)])),
            "main",
            "current",
            ReadCause::Window,
            vec![],
            500 * MS,
            vec![("current", q(25, 2, "A"), Origin::Measured)],
        ),
        verdict(
            st(&f, 18, &[File, Test(1), Step(2)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                window: Some((0, 3000 * MS)),
                hold: Some(200 * MS),
                evidence: Some((Some(300 * MS), 500 * MS)),
                value: Some(q(25, 2, "A")),
                origin: Some(Origin::Measured),
                samples: 6,
                gap: Some(100 * MS),
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 14, &[File, Test(1), Step(2)]),
            ScopeKind::Step,
            Flow::RanToEnd,
            500 * MS,
            None,
        ),
        act(
            st(&f, 21, &[File, Test(1), Teardown]),
            "ign",
            "open",
            vec![],
            500 * MS,
        ),
        act(
            st(&f, 22, &[File, Test(1), Teardown]),
            "main",
            "off",
            vec![],
            500 * MS,
        ),
        leave(
            st(&f, 6, &[File, Test(1)]),
            ScopeKind::Test,
            Flow::RanToEnd,
            500 * MS,
            None,
        ),
        safe("ign", "1", 500 * MS),
        read(
            None,
            "ign",
            "state",
            ReadCause::SafeConfirm,
            vec![],
            500 * MS,
            vec![("state", wd("open"), Origin::SetpointReadback)],
        ),
        end_state("ign", "1", EndState::Confirmed),
        safe("main", "1", 500 * MS),
        read(
            None,
            "main",
            "output",
            ReadCause::SafeConfirm,
            vec![],
            500 * MS,
            vec![("output", wd("off"), Origin::SetpointReadback)],
        ),
        end_state("main", "1", EndState::Confirmed),
        safe("uart", "twin", 500 * MS),
        read(
            None,
            "uart",
            "state",
            ReadCause::SafeConfirm,
            vec![],
            500 * MS,
            vec![("state", wd("closed"), Origin::SetpointReadback)],
        ),
        end_state("uart", "twin", EndState::Confirmed),
        EventBody::Tail,
    ])
}

/// The typed form of `s2_flash.run.jsonl`, line for line (`hbs_record.md` 16.5).
pub fn events_s2_flash() -> Vec<Event> {
    let f = digest_s2_flash();
    numbered(vec![
        example_header(
            vec![digest_s2_flash()],
            false,
            run_input_digest_s2_flash(),
            &[("main", "supply"), ("probe", "debugger")],
            RunSelection::default(),
        ),
        safe_plan("main", "1", "off"),
        safe_plan_nothing("probe", "leave"),
        enter(
            st(&f, 4, &[File, Test(1)]),
            ScopeKind::Test,
            Some("Flash and run"),
            0,
            None,
        ),
        act(
            st(&f, 9, &[File, Test(1), Setup]),
            "main",
            "set",
            vec![("voltage", q(12, 0, "V")), ("limit", q(2, 0, "A"))],
            0,
        ),
        read(
            Some(st(&f, 10, &[File, Test(1), Setup])),
            "main",
            "setpoint",
            ReadCause::Precondition,
            vec![],
            0,
            vec![
                ("voltage", q(12, 0, "V"), Origin::SetpointReadback),
                ("limit", q(2, 0, "A"), Origin::SetpointReadback),
            ],
        ),
        act(st(&f, 10, &[File, Test(1), Setup]), "main", "on", vec![], 0),
        act(
            st(&f, 11, &[File, Test(1), Setup]),
            "probe",
            "connect",
            vec![],
            0,
        ),
        enter(
            st(&f, 13, &[File, Test(1), Step(1)]),
            ScopeKind::Step,
            Some("Download and start"),
            0,
            None,
        ),
        read(
            Some(st(&f, 14, &[File, Test(1), Step(1)])),
            "probe",
            "read32",
            ReadCause::Identity,
            vec![("addr", adr(536805376)), ("mask", int(4294967295))],
            0,
            vec![("read32", int(3960078337), Origin::Measured)],
        ),
        act(
            st(&f, 14, &[File, Test(1), Step(1)]),
            "probe",
            "load",
            vec![
                ("image", pth("../build/ecu_a/app.elf")),
                ("verify", yes(true)),
            ],
            0,
        ),
        act(
            st(&f, 15, &[File, Test(1), Step(1)]),
            "probe",
            "go",
            vec![],
            0,
        ),
        read(
            Some(st(&f, 16, &[File, Test(1), Step(1)])),
            "probe",
            "var",
            ReadCause::WaitUntil,
            vec![("name", tx("boot_state"))],
            0,
            vec![("var", int(0), Origin::Measured)],
        ),
        read(
            Some(st(&f, 16, &[File, Test(1), Step(1)])),
            "probe",
            "var",
            ReadCause::WaitUntil,
            vec![("name", tx("boot_state"))],
            100 * MS,
            vec![("var", int(0), Origin::Measured)],
        ),
        read(
            Some(st(&f, 16, &[File, Test(1), Step(1)])),
            "probe",
            "var",
            ReadCause::WaitUntil,
            vec![("name", tx("boot_state"))],
            200 * MS,
            vec![("var", int(0), Origin::Measured)],
        ),
        read(
            Some(st(&f, 16, &[File, Test(1), Step(1)])),
            "probe",
            "var",
            ReadCause::WaitUntil,
            vec![("name", tx("boot_state"))],
            300 * MS,
            vec![("var", int(0), Origin::Measured)],
        ),
        read(
            Some(st(&f, 16, &[File, Test(1), Step(1)])),
            "probe",
            "var",
            ReadCause::WaitUntil,
            vec![("name", tx("boot_state"))],
            400 * MS,
            vec![("var", int(0), Origin::Measured)],
        ),
        read(
            Some(st(&f, 16, &[File, Test(1), Step(1)])),
            "probe",
            "var",
            ReadCause::WaitUntil,
            vec![("name", tx("boot_state"))],
            500 * MS,
            vec![("var", int(3), Origin::Measured)],
        ),
        wait_met(st(&f, 16, &[File, Test(1), Step(1)]), 0, 500 * MS),
        leave(
            st(&f, 13, &[File, Test(1), Step(1)]),
            ScopeKind::Step,
            Flow::RanToEnd,
            500 * MS,
            None,
        ),
        enter(
            st(&f, 18, &[File, Test(1), Step(2)]),
            ScopeKind::Step,
            Some("Check the marker"),
            500 * MS,
            None,
        ),
        read(
            Some(st(&f, 19, &[File, Test(1), Step(2)])),
            "probe",
            "read32",
            ReadCause::Line,
            vec![("addr", adr(536870912)), ("mask", int(4294967295))],
            500 * MS,
            vec![("read32", int(3405643777), Origin::Measured)],
        ),
        verdict(
            st(&f, 19, &[File, Test(1), Step(2)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                evidence: Some((Some(500 * MS), 500 * MS)),
                value: Some(int(3405643777)),
                origin: Some(Origin::Measured),
                samples: 1,
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 18, &[File, Test(1), Step(2)]),
            ScopeKind::Step,
            Flow::RanToEnd,
            500 * MS,
            None,
        ),
        act(
            st(&f, 22, &[File, Test(1), Teardown]),
            "probe",
            "halt",
            vec![],
            500 * MS,
        ),
        act(
            st(&f, 23, &[File, Test(1), Teardown]),
            "main",
            "off",
            vec![],
            500 * MS,
        ),
        leave(
            st(&f, 4, &[File, Test(1)]),
            ScopeKind::Test,
            Flow::RanToEnd,
            500 * MS,
            None,
        ),
        safe("main", "1", 500 * MS),
        read(
            None,
            "main",
            "output",
            ReadCause::SafeConfirm,
            vec![],
            500 * MS,
            vec![("output", wd("off"), Origin::SetpointReadback)],
        ),
        end_state("main", "1", EndState::Confirmed),
        EventBody::Tail,
    ])
}

/// The typed form of `s3_cycle.run.jsonl`, line for line (`hbs_record.md` 16.5).
pub fn events_s3_cycle() -> Vec<Event> {
    let f = digest_s3_cycle();
    numbered(vec![
        example_header(
            vec![digest_s3_cycle()],
            true,
            run_input_digest_s3_cycle(),
            &[("main", "supply"), ("bus", "can")],
            RunSelection::default(),
        ),
        safe_plan("main", "1", "off"),
        safe_plan("bus", "twin", "bus_off"),
        enter(
            st(&f, 12, &[File, Test(1)]),
            ScopeKind::Test,
            Some("Power-cycle regression"),
            0,
            None,
        ),
        act(
            st(&f, 18, &[File, Test(1), Setup]),
            "main",
            "set",
            vec![("voltage", q(12, 0, "V")), ("limit", q(2, 0, "A"))],
            0,
        ),
        read(
            Some(st(&f, 19, &[File, Test(1), Setup])),
            "main",
            "setpoint",
            ReadCause::Precondition,
            vec![],
            0,
            vec![
                ("voltage", q(12, 0, "V"), Origin::SetpointReadback),
                ("limit", q(2, 0, "A"), Origin::SetpointReadback),
            ],
        ),
        act(st(&f, 19, &[File, Test(1), Setup]), "main", "on", vec![], 0),
        subscribe(1, "bus", "log", 0, LineOutcome::Done, None),
        resource(
            st(&f, 20, &[File, Test(1), Setup]),
            ResourceOp::Start,
            "trace",
            Some(("bus", "log")),
            None,
            None,
        ),
        enter(
            st(&f, 22, &[File, Test(1), Iter(1)]),
            ScopeKind::Iteration,
            None,
            0,
            round(1, 3, vec![("off_time", q(100, 0, "ms"))]),
        ),
        enter(
            st(&f, 23, &[File, Test(1), Iter(1), Step(1)]),
            ScopeKind::Step,
            Some("Power cycle and bus recovery"),
            0,
            None,
        ),
        enter(
            st(&f, 24, &[File, Test(1), Iter(1), Step(1), Call(24)]),
            ScopeKind::Call,
            Some("power_cycle"),
            0,
            None,
        ),
        act(
            st(&f, 8, &[File, Test(1), Iter(1), Step(1), Call(24)]),
            "main",
            "off",
            vec![],
            0,
        ),
        wait_for(
            st(&f, 9, &[File, Test(1), Iter(1), Step(1), Call(24)]),
            0,
            100 * MS,
            0,
        ),
        read(
            Some(st(&f, 10, &[File, Test(1), Iter(1), Step(1), Call(24)])),
            "main",
            "setpoint",
            ReadCause::Precondition,
            vec![],
            100 * MS,
            vec![
                ("voltage", q(12, 0, "V"), Origin::SetpointReadback),
                ("limit", q(2, 0, "A"), Origin::SetpointReadback),
            ],
        ),
        event(
            1,
            1,
            100 * MS,
            vec![item(
                100 * MS,
                Origin::Measured,
                vec![("id", int(1792)), ("data", hex(&[0x01])), ("dlc", int(1))],
            )],
            Some((100 * MS, ClockName::Virtual)),
        ),
        act(
            st(&f, 10, &[File, Test(1), Iter(1), Step(1), Call(24)]),
            "main",
            "on",
            vec![],
            100 * MS,
        ),
        leave(
            st(&f, 24, &[File, Test(1), Iter(1), Step(1), Call(24)]),
            ScopeKind::Call,
            Flow::RanToEnd,
            100 * MS,
            None,
        ),
        subscribe(2, "bus", "frame", 100 * MS, LineOutcome::Done, None),
        mark(
            2,
            st(&f, 26, &[File, Test(1), Iter(1), Step(1)]),
            Some(0),
            100 * MS,
            LineOutcome::Done,
            None,
        ),
        event(
            1,
            2,
            200 * MS,
            vec![item(
                200 * MS,
                Origin::Measured,
                vec![
                    ("id", int(291)),
                    ("data", hex(&[0x01, 0x02])),
                    ("dlc", int(2)),
                ],
            )],
            Some((200 * MS, ClockName::Virtual)),
        ),
        event(
            2,
            1,
            200 * MS,
            vec![item(
                200 * MS,
                Origin::Measured,
                vec![
                    ("id", int(291)),
                    ("data", hex(&[0x01, 0x02])),
                    ("dlc", int(2)),
                ],
            )],
            Some((200 * MS, ClockName::Virtual)),
        ),
        verdict(
            st(&f, 26, &[File, Test(1), Iter(1), Step(1)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                window: Some((100 * MS, 600 * MS)),
                evidence: Some((Some(200 * MS), 200 * MS)),
                value: Some(hex(&[0x01, 0x02])),
                origin: Some(Origin::Measured),
                samples: 1,
                through: Some(200 * MS),
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 23, &[File, Test(1), Iter(1), Step(1)]),
            ScopeKind::Step,
            Flow::RanToEnd,
            200 * MS,
            None,
        ),
        leave(
            st(&f, 22, &[File, Test(1), Iter(1)]),
            ScopeKind::Iteration,
            Flow::RanToEnd,
            200 * MS,
            None,
        ),
        enter(
            st(&f, 22, &[File, Test(1), Iter(2)]),
            ScopeKind::Iteration,
            None,
            200 * MS,
            round(2, 3, vec![("off_time", q(1, 0, "s"))]),
        ),
        enter(
            st(&f, 23, &[File, Test(1), Iter(2), Step(1)]),
            ScopeKind::Step,
            Some("Power cycle and bus recovery"),
            200 * MS,
            None,
        ),
        enter(
            st(&f, 24, &[File, Test(1), Iter(2), Step(1), Call(24)]),
            ScopeKind::Call,
            Some("power_cycle"),
            200 * MS,
            None,
        ),
        act(
            st(&f, 8, &[File, Test(1), Iter(2), Step(1), Call(24)]),
            "main",
            "off",
            vec![],
            200 * MS,
        ),
        wait_for(
            st(&f, 9, &[File, Test(1), Iter(2), Step(1), Call(24)]),
            200 * MS,
            1200 * MS,
            0,
        ),
        read(
            Some(st(&f, 10, &[File, Test(1), Iter(2), Step(1), Call(24)])),
            "main",
            "setpoint",
            ReadCause::Precondition,
            vec![],
            1200 * MS,
            vec![
                ("voltage", q(12, 0, "V"), Origin::SetpointReadback),
                ("limit", q(2, 0, "A"), Origin::SetpointReadback),
            ],
        ),
        event(
            1,
            3,
            1200 * MS,
            vec![item(
                1200 * MS,
                Origin::Measured,
                vec![("id", int(1792)), ("data", hex(&[0x01])), ("dlc", int(1))],
            )],
            Some((1200 * MS, ClockName::Virtual)),
        ),
        event(
            2,
            2,
            1200 * MS,
            vec![item(
                1200 * MS,
                Origin::Measured,
                vec![("id", int(1792)), ("data", hex(&[0x01])), ("dlc", int(1))],
            )],
            Some((1200 * MS, ClockName::Virtual)),
        ),
        act(
            st(&f, 10, &[File, Test(1), Iter(2), Step(1), Call(24)]),
            "main",
            "on",
            vec![],
            1200 * MS,
        ),
        leave(
            st(&f, 24, &[File, Test(1), Iter(2), Step(1), Call(24)]),
            ScopeKind::Call,
            Flow::RanToEnd,
            1200 * MS,
            None,
        ),
        mark(
            2,
            st(&f, 26, &[File, Test(1), Iter(2), Step(1)]),
            Some(2),
            1200 * MS,
            LineOutcome::Done,
            None,
        ),
        event(
            1,
            4,
            1300 * MS,
            vec![item(
                1300 * MS,
                Origin::Measured,
                vec![
                    ("id", int(291)),
                    ("data", hex(&[0x01, 0x02])),
                    ("dlc", int(2)),
                ],
            )],
            Some((1300 * MS, ClockName::Virtual)),
        ),
        event(
            2,
            3,
            1300 * MS,
            vec![item(
                1300 * MS,
                Origin::Measured,
                vec![
                    ("id", int(291)),
                    ("data", hex(&[0x01, 0x02])),
                    ("dlc", int(2)),
                ],
            )],
            Some((1300 * MS, ClockName::Virtual)),
        ),
        verdict(
            st(&f, 26, &[File, Test(1), Iter(2), Step(1)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                window: Some((1200 * MS, 1700 * MS)),
                evidence: Some((Some(1300 * MS), 1300 * MS)),
                value: Some(hex(&[0x01, 0x02])),
                origin: Some(Origin::Measured),
                samples: 1,
                through: Some(1300 * MS),
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 23, &[File, Test(1), Iter(2), Step(1)]),
            ScopeKind::Step,
            Flow::RanToEnd,
            1300 * MS,
            None,
        ),
        leave(
            st(&f, 22, &[File, Test(1), Iter(2)]),
            ScopeKind::Iteration,
            Flow::RanToEnd,
            1300 * MS,
            None,
        ),
        enter(
            st(&f, 22, &[File, Test(1), Iter(3)]),
            ScopeKind::Iteration,
            None,
            1300 * MS,
            round(3, 3, vec![("off_time", q(5, 0, "s"))]),
        ),
        enter(
            st(&f, 23, &[File, Test(1), Iter(3), Step(1)]),
            ScopeKind::Step,
            Some("Power cycle and bus recovery"),
            1300 * MS,
            None,
        ),
        enter(
            st(&f, 24, &[File, Test(1), Iter(3), Step(1), Call(24)]),
            ScopeKind::Call,
            Some("power_cycle"),
            1300 * MS,
            None,
        ),
        act(
            st(&f, 8, &[File, Test(1), Iter(3), Step(1), Call(24)]),
            "main",
            "off",
            vec![],
            1300 * MS,
        ),
        wait_for(
            st(&f, 9, &[File, Test(1), Iter(3), Step(1), Call(24)]),
            1300 * MS,
            6300 * MS,
            0,
        ),
        read(
            Some(st(&f, 10, &[File, Test(1), Iter(3), Step(1), Call(24)])),
            "main",
            "setpoint",
            ReadCause::Precondition,
            vec![],
            6300 * MS,
            vec![
                ("voltage", q(12, 0, "V"), Origin::SetpointReadback),
                ("limit", q(2, 0, "A"), Origin::SetpointReadback),
            ],
        ),
        event(
            1,
            5,
            6300 * MS,
            vec![item(
                6300 * MS,
                Origin::Measured,
                vec![("id", int(1792)), ("data", hex(&[0x01])), ("dlc", int(1))],
            )],
            Some((6300 * MS, ClockName::Virtual)),
        ),
        event(
            2,
            4,
            6300 * MS,
            vec![item(
                6300 * MS,
                Origin::Measured,
                vec![("id", int(1792)), ("data", hex(&[0x01])), ("dlc", int(1))],
            )],
            Some((6300 * MS, ClockName::Virtual)),
        ),
        act(
            st(&f, 10, &[File, Test(1), Iter(3), Step(1), Call(24)]),
            "main",
            "on",
            vec![],
            6300 * MS,
        ),
        leave(
            st(&f, 24, &[File, Test(1), Iter(3), Step(1), Call(24)]),
            ScopeKind::Call,
            Flow::RanToEnd,
            6300 * MS,
            None,
        ),
        mark(
            2,
            st(&f, 26, &[File, Test(1), Iter(3), Step(1)]),
            Some(4),
            6300 * MS,
            LineOutcome::Done,
            None,
        ),
        event(
            1,
            6,
            6400 * MS,
            vec![item(
                6400 * MS,
                Origin::Measured,
                vec![
                    ("id", int(291)),
                    ("data", hex(&[0x01, 0x02])),
                    ("dlc", int(2)),
                ],
            )],
            Some((6400 * MS, ClockName::Virtual)),
        ),
        event(
            2,
            5,
            6400 * MS,
            vec![item(
                6400 * MS,
                Origin::Measured,
                vec![
                    ("id", int(291)),
                    ("data", hex(&[0x01, 0x02])),
                    ("dlc", int(2)),
                ],
            )],
            Some((6400 * MS, ClockName::Virtual)),
        ),
        verdict(
            st(&f, 26, &[File, Test(1), Iter(3), Step(1)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                window: Some((6300 * MS, 6800 * MS)),
                evidence: Some((Some(6400 * MS), 6400 * MS)),
                value: Some(hex(&[0x01, 0x02])),
                origin: Some(Origin::Measured),
                samples: 1,
                through: Some(6400 * MS),
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 23, &[File, Test(1), Iter(3), Step(1)]),
            ScopeKind::Step,
            Flow::RanToEnd,
            6400 * MS,
            None,
        ),
        leave(
            st(&f, 22, &[File, Test(1), Iter(3)]),
            ScopeKind::Iteration,
            Flow::RanToEnd,
            6400 * MS,
            None,
        ),
        resource(
            st(&f, 29, &[File, Test(1), Teardown]),
            ResourceOp::Stop,
            "trace",
            None,
            None,
            Some(6),
        ),
        resource(
            st(&f, 30, &[File, Test(1), Teardown]),
            ResourceOp::Attach,
            "trace",
            None,
            Some("attachments/trace.jsonl"),
            Some(6),
        ),
        act(
            st(&f, 31, &[File, Test(1), Teardown]),
            "main",
            "off",
            vec![],
            6400 * MS,
        ),
        leave(
            st(&f, 12, &[File, Test(1)]),
            ScopeKind::Test,
            Flow::RanToEnd,
            6400 * MS,
            None,
        ),
        safe("main", "1", 6400 * MS),
        read(
            None,
            "main",
            "output",
            ReadCause::SafeConfirm,
            vec![],
            6400 * MS,
            vec![("output", wd("off"), Origin::SetpointReadback)],
        ),
        end_state("main", "1", EndState::Confirmed),
        safe("bus", "twin", 6400 * MS),
        read(
            None,
            "bus",
            "state",
            ReadCause::SafeConfirm,
            vec![],
            6400 * MS,
            vec![("state", wd("off"), Origin::SetpointReadback)],
        ),
        end_state("bus", "twin", EndState::Confirmed),
        EventBody::Tail,
    ])
}

/// The typed form of `suite.run.jsonl`, line for line (`hbs_record.md` 16.5).
pub fn events_suite() -> Vec<Event> {
    let f = digest_suite();
    numbered(vec![
        example_header(
            vec![digest_suite()],
            true,
            run_input_digest_suite(),
            &[
                ("main", "supply"),
                ("ign", "relay"),
                ("uart", "console"),
                ("bus", "can"),
            ],
            RunSelection::default(),
        ),
        safe_plan("ign", "1", "open"),
        safe_plan("main", "1", "off"),
        safe_plan("uart", "twin", "close"),
        safe_plan("bus", "twin", "bus_off"),
        enter(
            st(&f, 7, &[File, Setup]),
            ScopeKind::FileSetup,
            None,
            0,
            None,
        ),
        act(
            st(&f, 7, &[File, Setup]),
            "main",
            "set",
            vec![("voltage", q(12, 0, "V")), ("limit", q(2, 0, "A"))],
            0,
        ),
        read(
            Some(st(&f, 8, &[File, Setup])),
            "main",
            "setpoint",
            ReadCause::Precondition,
            vec![],
            0,
            vec![
                ("voltage", q(12, 0, "V"), Origin::SetpointReadback),
                ("limit", q(2, 0, "A"), Origin::SetpointReadback),
            ],
        ),
        act(st(&f, 8, &[File, Setup]), "main", "on", vec![], 0),
        leave(
            st(&f, 7, &[File, Setup]),
            ScopeKind::FileSetup,
            Flow::RanToEnd,
            0,
            None,
        ),
        enter(
            st(&f, 13, &[File, Test(1)]),
            ScopeKind::Test,
            Some("Boot windows"),
            0,
            None,
        ),
        read(
            Some(st(&f, 16, &[File, Test(1)])),
            "main",
            "current",
            ReadCause::Let,
            vec![],
            0,
            vec![("current", q(0, 0, "A"), Origin::Measured)],
        ),
        let_line(
            st(&f, 16, &[File, Test(1)]),
            "idle",
            "main",
            "current",
            q(0, 0, "A"),
            Origin::Measured,
            0,
            0,
        ),
        subscribe(1, "uart", "line", 0, LineOutcome::Done, None),
        subscribe(2, "bus", "frame", 0, LineOutcome::Done, None),
        mark(
            1,
            st(&f, 19, &[File, Test(1)]),
            Some(0),
            0,
            LineOutcome::Done,
            None,
        ),
        mark(
            2,
            st(&f, 23, &[File, Test(1)]),
            Some(0),
            0,
            LineOutcome::Done,
            None,
        ),
        act(st(&f, 17, &[File, Test(1)]), "ign", "close", vec![], 0),
        event(
            2,
            1,
            100 * MS,
            vec![item(
                100 * MS,
                Origin::Measured,
                vec![
                    ("id", int(291)),
                    ("data", hex(&[0x01, 0x02])),
                    ("dlc", int(2)),
                ],
            )],
            Some((100 * MS, ClockName::Virtual)),
        ),
        read(
            Some(st(&f, 22, &[File, Test(1)])),
            "main",
            "current",
            ReadCause::Window,
            vec![],
            200 * MS,
            vec![("current", q(0, 0, "A"), Origin::Measured)],
        ),
        event(
            1,
            1,
            300 * MS,
            vec![item(
                300 * MS,
                Origin::Measured,
                vec![("text", tx("BOOT OK"))],
            )],
            Some((300 * MS, ClockName::Virtual)),
        ),
        verdict(
            st(&f, 19, &[File, Test(1)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                window: Some((0, 3000 * MS)),
                evidence: Some((Some(300 * MS), 300 * MS)),
                value: Some(tx("BOOT OK")),
                origin: Some(Origin::Measured),
                samples: 1,
                through: Some(300 * MS),
                ..Judge::none()
            },
        ),
        let_line(
            st(&f, 20, &[File, Test(1)]),
            "banner",
            "uart",
            "line",
            tx("BOOT OK"),
            Origin::Measured,
            300 * MS,
            300 * MS,
        ),
        read(
            Some(st(&f, 22, &[File, Test(1)])),
            "main",
            "current",
            ReadCause::Window,
            vec![],
            300 * MS,
            vec![("current", q(25, 2, "A"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 22, &[File, Test(1)])),
            "main",
            "current",
            ReadCause::Window,
            vec![],
            400 * MS,
            vec![("current", q(25, 2, "A"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 22, &[File, Test(1)])),
            "main",
            "current",
            ReadCause::Window,
            vec![],
            500 * MS,
            vec![("current", q(25, 2, "A"), Origin::Measured)],
        ),
        verdict(
            st(&f, 22, &[File, Test(1)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                window: Some((200 * MS, 1000 * MS)),
                hold: Some(200 * MS),
                evidence: Some((Some(300 * MS), 500 * MS)),
                value: Some(q(25, 2, "A")),
                origin: Some(Origin::Measured),
                samples: 4,
                gap: Some(100 * MS),
                ..Judge::none()
            },
        ),
        verdict(
            st(&f, 23, &[File, Test(1)]),
            Mode::Never,
            Verdict::Pass,
            Judge {
                window: Some((200 * MS, 1000 * MS)),
                through: Some(1000 * MS),
                // `ign.close` is confirmed by `state`, whose origin rests on `readback`, which
                // `ecu_a`'s `ign` does not need (S2-C decisions 39 item 1).
                notes: vec![VerdictNote::StimulusUnconfirmed],
                ..Judge::none()
            },
        ),
        read(
            Some(st(&f, 24, &[File, Test(1)])),
            "main",
            "current",
            ReadCause::WaitUntil,
            vec![],
            1000 * MS,
            vec![("current", q(25, 2, "A"), Origin::Measured)],
        ),
        wait_met(st(&f, 24, &[File, Test(1)]), 1000 * MS, 1000 * MS),
        read(
            Some(st(&f, 26, &[File, Test(1)])),
            "main",
            "voltage",
            ReadCause::Window,
            vec![],
            1000 * MS,
            vec![("voltage", q(12, 0, "V"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 26, &[File, Test(1)])),
            "main",
            "voltage",
            ReadCause::Window,
            vec![],
            1100 * MS,
            vec![("voltage", q(12, 0, "V"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 26, &[File, Test(1)])),
            "main",
            "voltage",
            ReadCause::Window,
            vec![],
            1200 * MS,
            vec![("voltage", q(12, 0, "V"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 26, &[File, Test(1)])),
            "main",
            "voltage",
            ReadCause::Window,
            vec![],
            1300 * MS,
            vec![("voltage", q(12, 0, "V"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 26, &[File, Test(1)])),
            "main",
            "voltage",
            ReadCause::Window,
            vec![],
            1400 * MS,
            vec![("voltage", q(12, 0, "V"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 26, &[File, Test(1)])),
            "main",
            "voltage",
            ReadCause::Window,
            vec![],
            1500 * MS,
            vec![("voltage", q(12, 0, "V"), Origin::Measured)],
        ),
        verdict(
            st(&f, 26, &[File, Test(1)]),
            Mode::Always,
            Verdict::Pass,
            Judge {
                window: Some((1000 * MS, 1500 * MS)),
                evidence: Some((Some(1000 * MS), 1500 * MS)),
                value: Some(q(12, 0, "V")),
                origin: Some(Origin::Measured),
                samples: 6,
                gap: Some(100 * MS),
                ..Judge::none()
            },
        ),
        read(
            Some(st(&f, 27, &[File, Test(1)])),
            "main",
            "current",
            ReadCause::Line,
            vec![],
            1500 * MS,
            vec![("current", q(25, 2, "A"), Origin::Measured)],
        ),
        verdict(
            st(&f, 27, &[File, Test(1)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                evidence: Some((Some(1500 * MS), 1500 * MS)),
                value: Some(q(25, 2, "A")),
                origin: Some(Origin::Measured),
                samples: 1,
                ..Judge::none()
            },
        ),
        enter(
            st(&f, 28, &[File, Test(1), Iter(1)]),
            ScopeKind::Iteration,
            None,
            1500 * MS,
            round(1, 3, vec![]),
        ),
        act(
            st(&f, 29, &[File, Test(1), Iter(1)]),
            "uart",
            "send_line",
            vec![("text", tx("status"))],
            1500 * MS,
        ),
        read(
            Some(st(&f, 30, &[File, Test(1), Iter(1)])),
            "uart",
            "state",
            ReadCause::Line,
            vec![],
            1500 * MS,
            vec![("state", wd("open"), Origin::SetpointReadback)],
        ),
        verdict(
            st(&f, 30, &[File, Test(1), Iter(1)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                evidence: Some((Some(1500 * MS), 1500 * MS)),
                value: Some(wd("open")),
                origin: Some(Origin::SetpointReadback),
                samples: 1,
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 28, &[File, Test(1), Iter(1)]),
            ScopeKind::Iteration,
            Flow::RanToEnd,
            1500 * MS,
            None,
        ),
        enter(
            st(&f, 28, &[File, Test(1), Iter(2)]),
            ScopeKind::Iteration,
            None,
            1500 * MS,
            round(2, 3, vec![]),
        ),
        act(
            st(&f, 29, &[File, Test(1), Iter(2)]),
            "uart",
            "send_line",
            vec![("text", tx("status"))],
            1500 * MS,
        ),
        read(
            Some(st(&f, 30, &[File, Test(1), Iter(2)])),
            "uart",
            "state",
            ReadCause::Line,
            vec![],
            1500 * MS,
            vec![("state", wd("open"), Origin::SetpointReadback)],
        ),
        verdict(
            st(&f, 30, &[File, Test(1), Iter(2)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                evidence: Some((Some(1500 * MS), 1500 * MS)),
                value: Some(wd("open")),
                origin: Some(Origin::SetpointReadback),
                samples: 1,
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 28, &[File, Test(1), Iter(2)]),
            ScopeKind::Iteration,
            Flow::RanToEnd,
            1500 * MS,
            None,
        ),
        enter(
            st(&f, 28, &[File, Test(1), Iter(3)]),
            ScopeKind::Iteration,
            None,
            1500 * MS,
            round(3, 3, vec![]),
        ),
        act(
            st(&f, 29, &[File, Test(1), Iter(3)]),
            "uart",
            "send_line",
            vec![("text", tx("status"))],
            1500 * MS,
        ),
        read(
            Some(st(&f, 30, &[File, Test(1), Iter(3)])),
            "uart",
            "state",
            ReadCause::Line,
            vec![],
            1500 * MS,
            vec![("state", wd("open"), Origin::SetpointReadback)],
        ),
        verdict(
            st(&f, 30, &[File, Test(1), Iter(3)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                evidence: Some((Some(1500 * MS), 1500 * MS)),
                value: Some(wd("open")),
                origin: Some(Origin::SetpointReadback),
                samples: 1,
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 28, &[File, Test(1), Iter(3)]),
            ScopeKind::Iteration,
            Flow::RanToEnd,
            1500 * MS,
            None,
        ),
        release(st(&f, 13, &[File, Test(1)]), "ign", "open", 1500 * MS),
        leave(
            st(&f, 13, &[File, Test(1)]),
            ScopeKind::Test,
            Flow::RanToEnd,
            1500 * MS,
            None,
        ),
        enter(
            st(&f, 32, &[File, Test(2)]),
            ScopeKind::Test,
            Some("Ignition glitch"),
            1500 * MS,
            None,
        ),
        mark(
            1,
            st(&f, 36, &[File, Test(2)]),
            Some(1),
            1500 * MS,
            LineOutcome::Done,
            None,
        ),
        enter(
            st(&f, 38, &[File, Test(2), Step(1)]),
            ScopeKind::Step,
            Some("Current that never comes"),
            1500 * MS,
            None,
        ),
        read(
            Some(st(&f, 39, &[File, Test(2), Step(1)])),
            "main",
            "current",
            ReadCause::WaitUntil,
            vec![],
            1500 * MS,
            vec![("current", q(0, 0, "A"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 39, &[File, Test(2), Step(1)])),
            "main",
            "current",
            ReadCause::WaitUntil,
            vec![],
            1600 * MS,
            vec![("current", q(0, 0, "A"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 39, &[File, Test(2), Step(1)])),
            "main",
            "current",
            ReadCause::WaitUntil,
            vec![],
            1700 * MS,
            vec![("current", q(0, 0, "A"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 39, &[File, Test(2), Step(1)])),
            "main",
            "current",
            ReadCause::WaitUntil,
            vec![],
            1800 * MS,
            vec![("current", q(0, 0, "A"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 39, &[File, Test(2), Step(1)])),
            "main",
            "current",
            ReadCause::WaitUntil,
            vec![],
            1900 * MS,
            vec![("current", q(0, 0, "A"), Origin::Measured)],
        ),
        read(
            Some(st(&f, 39, &[File, Test(2), Step(1)])),
            "main",
            "current",
            ReadCause::WaitUntil,
            vec![],
            2000 * MS,
            vec![("current", q(0, 0, "A"), Origin::Measured)],
        ),
        verdict(
            st(&f, 39, &[File, Test(2), Step(1)]),
            Mode::WaitUntil,
            Verdict::Fail,
            Judge {
                window: Some((1500 * MS, 2000 * MS)),
                evidence: Some((Some(1500 * MS), 2000 * MS)),
                value: Some(q(0, 0, "A")),
                origin: Some(Origin::Measured),
                samples: 6,
                gap: Some(100 * MS),
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 38, &[File, Test(2), Step(1)]),
            ScopeKind::Step,
            Flow::StoppedOnFail,
            2000 * MS,
            None,
        ),
        enter(
            st(&f, 41, &[File, Test(2), Step(2)]),
            ScopeKind::Step,
            Some("Glitch"),
            2000 * MS,
            None,
        ),
        act(
            st(&f, 42, &[File, Test(2), Step(2)]),
            "ign",
            "close",
            vec![],
            2000 * MS,
        ),
        event(
            1,
            2,
            2300 * MS,
            vec![item(
                2300 * MS,
                Origin::Measured,
                vec![("text", tx("BOOT OK"))],
            )],
            Some((2300 * MS, ClockName::Virtual)),
        ),
        verdict(
            st(&f, 36, &[File, Test(2)]),
            Mode::WatchNever,
            Verdict::Fail,
            Judge {
                window: Some((1500 * MS, 2300 * MS)),
                evidence: Some((Some(2300 * MS), 2300 * MS)),
                value: Some(tx("BOOT OK")),
                origin: Some(Origin::Measured),
                samples: 1,
                through: Some(2300 * MS),
                ..Judge::none()
            },
        ),
        verdict(
            st(&f, 44, &[File, Test(2), Step(2)]),
            Mode::Expect,
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
            Judge::none(),
        ),
        leave(
            st(&f, 41, &[File, Test(2), Step(2)]),
            ScopeKind::Step,
            Flow::StoppedOnWatch,
            2300 * MS,
            None,
        ),
        act(
            st(&f, 47, &[File, Test(2), Teardown]),
            "ign",
            "open",
            vec![],
            2300 * MS,
        ),
        leave(
            st(&f, 32, &[File, Test(2)]),
            ScopeKind::Test,
            Flow::StoppedOnWatch,
            2300 * MS,
            None,
        ),
        enter(
            st(&f, 49, &[File, Test(3)]),
            ScopeKind::Test,
            Some("Second profile only"),
            2300 * MS,
            None,
        ),
        leave(
            st(&f, 49, &[File, Test(3)]),
            ScopeKind::Test,
            Flow::Skipped,
            2300 * MS,
            Some(SkipReason::NotApplicable),
        ),
        enter(
            st(&f, 11, &[File, Teardown]),
            ScopeKind::FileTeardown,
            None,
            2300 * MS,
            None,
        ),
        act(
            st(&f, 11, &[File, Teardown]),
            "main",
            "off",
            vec![],
            2300 * MS,
        ),
        leave(
            st(&f, 11, &[File, Teardown]),
            ScopeKind::FileTeardown,
            Flow::RanToEnd,
            2300 * MS,
            None,
        ),
        safe("ign", "1", 2300 * MS),
        read(
            None,
            "ign",
            "state",
            ReadCause::SafeConfirm,
            vec![],
            2300 * MS,
            vec![("state", wd("open"), Origin::SetpointReadback)],
        ),
        end_state("ign", "1", EndState::Confirmed),
        safe("main", "1", 2300 * MS),
        read(
            None,
            "main",
            "output",
            ReadCause::SafeConfirm,
            vec![],
            2300 * MS,
            vec![("output", wd("off"), Origin::SetpointReadback)],
        ),
        end_state("main", "1", EndState::Confirmed),
        safe("uart", "twin", 2300 * MS),
        read(
            None,
            "uart",
            "state",
            ReadCause::SafeConfirm,
            vec![],
            2300 * MS,
            vec![("state", wd("closed"), Origin::SetpointReadback)],
        ),
        end_state("uart", "twin", EndState::Confirmed),
        safe("bus", "twin", 2300 * MS),
        read(
            None,
            "bus",
            "state",
            ReadCause::SafeConfirm,
            vec![],
            2300 * MS,
            vec![("state", wd("off"), Origin::SetpointReadback)],
        ),
        end_state("bus", "twin", EndState::Confirmed),
        EventBody::Tail,
    ])
}

/// The typed form of `stream_faults.run.jsonl`, line for line (`hbs_record.md` 16.5).
pub fn events_stream_faults() -> Vec<Event> {
    let f = digest_stream_faults();
    numbered(vec![
        example_header(
            vec![digest_stream_faults()],
            false,
            run_input_digest_stream_faults(),
            &[
                ("main", "supply"),
                ("ign", "relay"),
                ("uart", "console"),
                ("bus", "can"),
            ],
            RunSelection::default(),
        ),
        safe_plan("ign", "1", "open"),
        safe_plan("main", "1", "off"),
        safe_plan("uart", "twin", "close"),
        safe_plan("bus", "twin", "bus_off"),
        enter(
            st(&f, 6, &[File, Test(1)]),
            ScopeKind::Test,
            Some("Stream faults"),
            0,
            None,
        ),
        enter(
            st(&f, 10, &[File, Test(1), Step(1)]),
            ScopeKind::Step,
            Some("Item before the barrier"),
            0,
            None,
        ),
        subscribe(1, "uart", "line", 0, LineOutcome::Done, None),
        event(
            1,
            1,
            0,
            vec![item(0, Origin::Measured, vec![("text", tx("BOOT OK"))])],
            Some((0, ClockName::Virtual)),
        ),
        mark(
            1,
            st(&f, 13, &[File, Test(1), Step(1)]),
            Some(1),
            0,
            LineOutcome::Done,
            None,
        ),
        act(
            st(&f, 11, &[File, Test(1), Step(1)]),
            "ign",
            "close",
            vec![],
            0,
        ),
        verdict(
            st(&f, 13, &[File, Test(1), Step(1)]),
            Mode::Expect,
            Verdict::Fail,
            Judge {
                window: Some((0, 1000 * MS)),
                through: Some(1000 * MS),
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 10, &[File, Test(1), Step(1)]),
            ScopeKind::Step,
            Flow::StoppedOnFail,
            1000 * MS,
            None,
        ),
        enter(
            st(&f, 15, &[File, Test(1), Step(2)]),
            ScopeKind::Step,
            Some("Gap in the sequence"),
            1000 * MS,
            None,
        ),
        mark(
            1,
            st(&f, 18, &[File, Test(1), Step(2)]),
            Some(1),
            1000 * MS,
            LineOutcome::Done,
            None,
        ),
        event(
            1,
            3,
            1000 * MS,
            vec![item(
                1000 * MS,
                Origin::Measured,
                vec![("text", tx("status"))],
            )],
            Some((1000 * MS, ClockName::Virtual)),
        ),
        act(
            st(&f, 16, &[File, Test(1), Step(2)]),
            "uart",
            "send_line",
            vec![("text", tx("status"))],
            1000 * MS,
        ),
        verdict(
            st(&f, 18, &[File, Test(1), Step(2)]),
            Mode::Expect,
            Verdict::Inconclusive(InconclusiveReason::ObservationGap),
            Judge {
                window: Some((1000 * MS, 2000 * MS)),
                samples: 1,
                through: Some(2000 * MS),
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 15, &[File, Test(1), Step(2)]),
            ScopeKind::Step,
            Flow::RanToEnd,
            2000 * MS,
            None,
        ),
        enter(
            st(&f, 20, &[File, Test(1), Step(3)]),
            ScopeKind::Step,
            Some("Foreign clock and items not understood"),
            2000 * MS,
            None,
        ),
        subscribe(2, "bus", "frame", 2000 * MS, LineOutcome::Done, None),
        mark(
            2,
            st(&f, 23, &[File, Test(1), Step(3)]),
            Some(0),
            2000 * MS,
            LineOutcome::Done,
            None,
        ),
        event(
            2,
            1,
            2000 * MS,
            vec![
                StreamItemLine::Raw(raw_item(0)),
                StreamItemLine::Raw(raw_item(1)),
                StreamItemLine::Raw(raw_item(2)),
            ],
            Some((3000 * MS, ClockName::Adapter)),
        ),
        act(
            st(&f, 21, &[File, Test(1), Step(3)]),
            "bus",
            "send",
            vec![("id", int(256)), ("data", hex(&[0x01]))],
            2000 * MS,
        ),
        verdict(
            st(&f, 23, &[File, Test(1), Step(3)]),
            Mode::Expect,
            Verdict::Inconclusive(InconclusiveReason::ObservationGap),
            Judge {
                window: Some((2000 * MS, 3000 * MS)),
                through: Some(3000 * MS),
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 20, &[File, Test(1), Step(3)]),
            ScopeKind::Step,
            Flow::RanToEnd,
            3000 * MS,
            None,
        ),
        enter(
            st(&f, 25, &[File, Test(1), Step(4)]),
            ScopeKind::Step,
            Some("Subscribe refused"),
            3000 * MS,
            None,
        ),
        subscribe(
            3,
            "main",
            "trip",
            3000 * MS,
            LineOutcome::AdapterRejected,
            detail("rejected", Some("subscription refused")),
        ),
        act(
            st(&f, 26, &[File, Test(1), Step(4)]),
            "main",
            "set",
            vec![("voltage", q(12, 0, "V")), ("limit", q(2, 0, "A"))],
            3000 * MS,
        ),
        verdict(
            st(&f, 28, &[File, Test(1), Step(4)]),
            Mode::Never,
            Verdict::Inconclusive(InconclusiveReason::ObservationGap),
            Judge {
                window: Some((3000 * MS, 3500 * MS)),
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 25, &[File, Test(1), Step(4)]),
            ScopeKind::Step,
            Flow::RanToEnd,
            3000 * MS,
            None,
        ),
        enter(
            st(&f, 30, &[File, Test(1), Step(5)]),
            ScopeKind::Step,
            Some("Mark refused"),
            3000 * MS,
            None,
        ),
        mark(
            1,
            st(&f, 33, &[File, Test(1), Step(5)]),
            None,
            3000 * MS,
            LineOutcome::AdapterRejected,
            detail("rejected", Some("mark refused")),
        ),
        act(
            st(&f, 31, &[File, Test(1), Step(5)]),
            "uart",
            "send_line",
            vec![("text", tx("again"))],
            3000 * MS,
        ),
        verdict(
            st(&f, 33, &[File, Test(1), Step(5)]),
            Mode::Expect,
            Verdict::Inconclusive(InconclusiveReason::ObservationGap),
            Judge {
                window: Some((3000 * MS, 4000 * MS)),
                // `s1` lives on; its watermark is the 3 s that the `sim.advance` of the third
                // step answered (B16 (c), `hbs_engine.md` 16.13).
                through: Some(3000 * MS),
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 30, &[File, Test(1), Step(5)]),
            ScopeKind::Step,
            Flow::RanToEnd,
            3000 * MS,
            None,
        ),
        enter(
            st(&f, 35, &[File, Test(1), Step(6)]),
            ScopeKind::Step,
            Some("Matching item of a weak origin"),
            3000 * MS,
            None,
        ),
        mark(
            1,
            st(&f, 38, &[File, Test(1), Step(6)]),
            Some(3),
            3000 * MS,
            LineOutcome::Done,
            None,
        ),
        act(
            st(&f, 36, &[File, Test(1), Step(6)]),
            "uart",
            "send_line",
            vec![("text", tx("quiet"))],
            3000 * MS,
        ),
        event(
            1,
            4,
            3200 * MS,
            vec![item(
                3200 * MS,
                Origin::CommandedUnconfirmed,
                vec![("text", tx("QUIET"))],
            )],
            Some((3200 * MS, ClockName::Virtual)),
        ),
        // The weak item ends no `expect` (FR judgment D-3 on event lines, FX-ENG4): both lines
        // are judged at `je`, in line order; the `expect` without a strong match is
        // inconclusive (weak evidence) with the weak item's origin.
        verdict(
            st(&f, 38, &[File, Test(1), Step(6)]),
            Mode::Never,
            Verdict::Pass,
            Judge {
                window: Some((3000 * MS, 3500 * MS)),
                samples: 1,
                through: Some(3500 * MS),
                notes: vec![VerdictNote::StimulusUnconfirmed],
                ..Judge::none()
            },
        ),
        verdict(
            st(&f, 39, &[File, Test(1), Step(6)]),
            Mode::Expect,
            Verdict::Inconclusive(InconclusiveReason::WeakOrigin),
            Judge {
                window: Some((3000 * MS, 3500 * MS)),
                origin: Some(Origin::CommandedUnconfirmed),
                samples: 1,
                through: Some(3500 * MS),
                ..Judge::none()
            },
        ),
        leave(
            st(&f, 35, &[File, Test(1), Step(6)]),
            ScopeKind::Step,
            Flow::RanToEnd,
            3500 * MS,
            None,
        ),
        enter(
            st(&f, 41, &[File, Test(1), Step(7)]),
            ScopeKind::Step,
            Some("Unknown subscription"),
            3500 * MS,
            None,
        ),
        mark(
            1,
            st(&f, 44, &[File, Test(1), Step(7)]),
            Some(4),
            3500 * MS,
            LineOutcome::Done,
            None,
        ),
        act(
            st(&f, 42, &[File, Test(1), Step(7)]),
            "ign",
            "open",
            vec![],
            3500 * MS,
        ),
        port_lost(detail("subscription_unknown", Some("u3")), 3500 * MS),
        leave(
            st(&f, 41, &[File, Test(1), Step(7)]),
            ScopeKind::Step,
            Flow::PortLost,
            3500 * MS,
            None,
        ),
        leave(
            st(&f, 6, &[File, Test(1)]),
            ScopeKind::Test,
            Flow::PortLost,
            3500 * MS,
            None,
        ),
        end_state("main", "1", EndState::Unknown),
        end_state("ign", "1", EndState::Unknown),
        end_state("uart", "twin", EndState::Unknown),
        end_state("bus", "twin", EndState::Unknown),
        EventBody::Tail,
    ])
}

/// The typed form of `pair.run.jsonl`, line for line (`hbs_record.md` 16.5).
pub fn events_pair() -> Vec<Event> {
    let a = digest_pair_a();
    let b = digest_pair_b();
    numbered(vec![
        example_header(
            vec![digest_pair_a(), digest_pair_b()],
            false,
            run_input_digest_pair(),
            &[("main", "supply"), ("ign", "relay"), ("uart", "console")],
            RunSelection {
                tests: Vec::new(),
                tags: vec![name("pair")],
            },
        ),
        safe_plan("ign", "1", "open"),
        safe_plan("main", "1", "off"),
        enter(
            st(&a, 4, &[File, Setup]),
            ScopeKind::FileSetup,
            None,
            0,
            None,
        ),
        act(
            st(&a, 4, &[File, Setup]),
            "main",
            "set",
            vec![("voltage", q(12, 0, "V")), ("limit", q(2, 0, "A"))],
            0,
        ),
        read(
            Some(st(&a, 5, &[File, Setup])),
            "main",
            "setpoint",
            ReadCause::Precondition,
            vec![],
            0,
            vec![
                ("voltage", q(12, 0, "V"), Origin::SetpointReadback),
                ("limit", q(2, 0, "A"), Origin::SetpointReadback),
            ],
        ),
        act(st(&a, 5, &[File, Setup]), "main", "on", vec![], 0),
        leave(
            st(&a, 4, &[File, Setup]),
            ScopeKind::FileSetup,
            Flow::RanToEnd,
            0,
            None,
        ),
        enter(
            st(&a, 10, &[File, Test(1)]),
            ScopeKind::Test,
            Some("Supply on"),
            0,
            None,
        ),
        read(
            Some(st(&a, 13, &[File, Test(1)])),
            "main",
            "voltage",
            ReadCause::Line,
            vec![],
            0,
            vec![("voltage", q(12, 0, "V"), Origin::Measured)],
        ),
        verdict(
            st(&a, 13, &[File, Test(1)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                evidence: Some((Some(0), 0)),
                value: Some(q(12, 0, "V")),
                origin: Some(Origin::Measured),
                samples: 1,
                ..Judge::none()
            },
        ),
        leave(
            st(&a, 10, &[File, Test(1)]),
            ScopeKind::Test,
            Flow::RanToEnd,
            0,
            None,
        ),
        enter(
            st(&a, 8, &[File, Teardown]),
            ScopeKind::FileTeardown,
            None,
            0,
            None,
        ),
        act(st(&a, 8, &[File, Teardown]), "main", "off", vec![], 0),
        leave(
            st(&a, 8, &[File, Teardown]),
            ScopeKind::FileTeardown,
            Flow::RanToEnd,
            0,
            None,
        ),
        enter(
            st(&b, 5, &[File, Setup]),
            ScopeKind::FileSetup,
            None,
            0,
            None,
        ),
        act(st(&b, 5, &[File, Setup]), "ign", "close", vec![], 0),
        leave(
            st(&b, 5, &[File, Setup]),
            ScopeKind::FileSetup,
            Flow::RanToEnd,
            0,
            None,
        ),
        enter(
            st(&b, 10, &[File, Test(1)]),
            ScopeKind::Test,
            Some("Ignition still open"),
            0,
            None,
        ),
        read(
            Some(st(&b, 13, &[File, Test(1)])),
            "ign",
            "state",
            ReadCause::Line,
            vec![],
            0,
            vec![("state", wd("closed"), Origin::SetpointReadback)],
        ),
        verdict(
            st(&b, 13, &[File, Test(1)]),
            Mode::Expect,
            Verdict::Fail,
            Judge {
                evidence: Some((Some(0), 0)),
                value: Some(wd("closed")),
                origin: Some(Origin::SetpointReadback),
                samples: 1,
                ..Judge::none()
            },
        ),
        leave(
            st(&b, 10, &[File, Test(1)]),
            ScopeKind::Test,
            Flow::StoppedOnFail,
            0,
            None,
        ),
        enter(
            st(&b, 8, &[File, Teardown]),
            ScopeKind::FileTeardown,
            None,
            0,
            None,
        ),
        act(st(&b, 8, &[File, Teardown]), "ign", "open", vec![], 0),
        leave(
            st(&b, 8, &[File, Teardown]),
            ScopeKind::FileTeardown,
            Flow::RanToEnd,
            0,
            None,
        ),
        safe("ign", "1", 0),
        read(
            None,
            "ign",
            "state",
            ReadCause::SafeConfirm,
            vec![],
            0,
            vec![("state", wd("open"), Origin::SetpointReadback)],
        ),
        end_state("ign", "1", EndState::Confirmed),
        safe("main", "1", 0),
        read(
            None,
            "main",
            "output",
            ReadCause::SafeConfirm,
            vec![],
            0,
            vec![("output", wd("off"), Origin::SetpointReadback)],
        ),
        end_state("main", "1", EndState::Confirmed),
        EventBody::Tail,
    ])
}

/// The typed form of `demo_fan.run.jsonl`, line for line (`hbs_record.md` 16.5).
pub fn events_demo_fan() -> Vec<Event> {
    let f = digest_demo_fan();
    let g = digest_demo_spin_up();
    numbered(vec![
        demo_header(),
        safe_plan("cooler", "twin", "stop"),
        safe_plan("main", "1", "off"),
        enter(
            st(&f, 5, &[File, Setup]),
            ScopeKind::FileSetup,
            None,
            0,
            None,
        ),
        act(
            st(&f, 5, &[File, Setup]),
            "main",
            "set",
            vec![("voltage", q(12, 0, "V")), ("limit", q(1, 0, "A"))],
            0,
        ),
        read(
            Some(st(&f, 6, &[File, Setup])),
            "main",
            "setpoint",
            ReadCause::Precondition,
            vec![],
            0,
            vec![
                ("voltage", q(12, 0, "V"), Origin::SetpointReadback),
                ("limit", q(1, 0, "A"), Origin::SetpointReadback),
            ],
        ),
        act(st(&f, 6, &[File, Setup]), "main", "on", vec![], 0),
        leave(
            st(&f, 5, &[File, Setup]),
            ScopeKind::FileSetup,
            Flow::RanToEnd,
            0,
            None,
        ),
        enter(
            st(&f, 11, &[File, Test(1)]),
            ScopeKind::Test,
            Some("Spin up"),
            0,
            None,
        ),
        enter(
            st(&f, 13, &[File, Test(1), Call(13)]),
            ScopeKind::Call,
            Some("demo.spin_up"),
            0,
            None,
        ),
        act(
            st(&g, 5, &[File, Test(1), Call(13)]),
            "cooler",
            "set_speed",
            vec![("speed", rpm(1200))],
            0,
        ),
        act(
            st(&g, 6, &[File, Test(1), Call(13)]),
            "cooler",
            "start",
            vec![],
            0,
        ),
        leave(
            st(&f, 13, &[File, Test(1), Call(13)]),
            ScopeKind::Call,
            Flow::RanToEnd,
            0,
            None,
        ),
        subscribe(1, "cooler", "alarm", 0, LineOutcome::Done, None),
        mark(
            1,
            st(&f, 16, &[File, Test(1)]),
            Some(0),
            0,
            LineOutcome::Done,
            None,
        ),
        read(
            Some(st(&f, 15, &[File, Test(1)])),
            "cooler",
            "speed",
            ReadCause::Window,
            vec![],
            0,
            vec![("speed", rpm(1200), Origin::Measured)],
        ),
        read(
            Some(st(&f, 15, &[File, Test(1)])),
            "cooler",
            "speed",
            ReadCause::Window,
            vec![],
            100 * MS,
            vec![("speed", rpm(1200), Origin::Measured)],
        ),
        read(
            Some(st(&f, 15, &[File, Test(1)])),
            "cooler",
            "speed",
            ReadCause::Window,
            vec![],
            200 * MS,
            vec![("speed", rpm(1200), Origin::Measured)],
        ),
        verdict(
            st(&f, 15, &[File, Test(1)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                window: Some((0, 1000 * MS)),
                hold: Some(200 * MS),
                evidence: Some((Some(0), 200 * MS)),
                value: Some(rpm(1200)),
                origin: Some(Origin::Measured),
                samples: 3,
                gap: Some(100 * MS),
                ..Judge::none()
            },
        ),
        verdict(
            st(&f, 16, &[File, Test(1)]),
            Mode::Never,
            Verdict::Pass,
            Judge {
                window: Some((0, 1000 * MS)),
                through: Some(1000 * MS),
                notes: vec![VerdictNote::StimulusUnconfirmed],
                ..Judge::none()
            },
        ),
        act(
            st(&f, 18, &[File, Test(1), Teardown]),
            "cooler",
            "stop",
            vec![],
            1000 * MS,
        ),
        leave(
            st(&f, 11, &[File, Test(1)]),
            ScopeKind::Test,
            Flow::RanToEnd,
            1000 * MS,
            None,
        ),
        enter(
            st(&f, 20, &[File, Test(2)]),
            ScopeKind::Test,
            Some("Alarm above 2800 rpm"),
            1000 * MS,
            None,
        ),
        enter(
            st(&f, 22, &[File, Test(2), Call(22)]),
            ScopeKind::Call,
            Some("demo.spin_up"),
            1000 * MS,
            None,
        ),
        act(
            st(&g, 5, &[File, Test(2), Call(22)]),
            "cooler",
            "set_speed",
            vec![("speed", rpm(2900))],
            1000 * MS,
        ),
        act(
            st(&g, 6, &[File, Test(2), Call(22)]),
            "cooler",
            "start",
            vec![],
            1000 * MS,
        ),
        leave(
            st(&f, 22, &[File, Test(2), Call(22)]),
            ScopeKind::Call,
            Flow::RanToEnd,
            1000 * MS,
            None,
        ),
        mark(
            1,
            st(&f, 24, &[File, Test(2)]),
            Some(0),
            1000 * MS,
            LineOutcome::Done,
            None,
        ),
        event(
            1,
            1,
            1200 * MS,
            vec![item(
                1200 * MS,
                Origin::Measured,
                vec![("code", int(7)), ("text", tx("overspeed"))],
            )],
            Some((1200 * MS, ClockName::Virtual)),
        ),
        verdict(
            st(&f, 24, &[File, Test(2)]),
            Mode::Expect,
            Verdict::Pass,
            Judge {
                window: Some((1000 * MS, 2000 * MS)),
                evidence: Some((Some(1200 * MS), 1200 * MS)),
                value: Some(int(7)),
                origin: Some(Origin::Measured),
                samples: 1,
                through: Some(1200 * MS),
                ..Judge::none()
            },
        ),
        act(
            st(&f, 26, &[File, Test(2), Teardown]),
            "cooler",
            "stop",
            vec![],
            1200 * MS,
        ),
        leave(
            st(&f, 20, &[File, Test(2)]),
            ScopeKind::Test,
            Flow::RanToEnd,
            1200 * MS,
            None,
        ),
        enter(
            st(&f, 9, &[File, Teardown]),
            ScopeKind::FileTeardown,
            None,
            1200 * MS,
            None,
        ),
        act(
            st(&f, 9, &[File, Teardown]),
            "main",
            "off",
            vec![],
            1200 * MS,
        ),
        leave(
            st(&f, 9, &[File, Teardown]),
            ScopeKind::FileTeardown,
            Flow::RanToEnd,
            1200 * MS,
            None,
        ),
        safe("cooler", "twin", 1200 * MS),
        read(
            None,
            "cooler",
            "state",
            ReadCause::SafeConfirm,
            vec![],
            1200 * MS,
            vec![("state", wd("stopped"), Origin::SetpointReadback)],
        ),
        end_state("cooler", "twin", EndState::Confirmed),
        safe("main", "1", 1200 * MS),
        read(
            None,
            "main",
            "output",
            ReadCause::SafeConfirm,
            vec![],
            1200 * MS,
            vec![("output", wd("off"), Origin::SetpointReadback)],
        ),
        end_state("main", "1", EndState::Confirmed),
        EventBody::Tail,
    ])
}

/// The typed form of `s3_cycle.trace.jsonl`: the attachment of the handle `trace`, the
/// `event` lines of the stream `s1` (`bus.log`) numbered from 0 within the file.
pub fn trace_s3_cycle() -> Vec<Event> {
    numbered(vec![
        event(
            1,
            1,
            100 * MS,
            vec![item(
                100 * MS,
                Origin::Measured,
                vec![("id", int(1792)), ("data", hex(&[0x01])), ("dlc", int(1))],
            )],
            Some((100 * MS, ClockName::Virtual)),
        ),
        event(
            1,
            2,
            200 * MS,
            vec![item(
                200 * MS,
                Origin::Measured,
                vec![
                    ("id", int(291)),
                    ("data", hex(&[0x01, 0x02])),
                    ("dlc", int(2)),
                ],
            )],
            Some((200 * MS, ClockName::Virtual)),
        ),
        event(
            1,
            3,
            1200 * MS,
            vec![item(
                1200 * MS,
                Origin::Measured,
                vec![("id", int(1792)), ("data", hex(&[0x01])), ("dlc", int(1))],
            )],
            Some((1200 * MS, ClockName::Virtual)),
        ),
        event(
            1,
            4,
            1300 * MS,
            vec![item(
                1300 * MS,
                Origin::Measured,
                vec![
                    ("id", int(291)),
                    ("data", hex(&[0x01, 0x02])),
                    ("dlc", int(2)),
                ],
            )],
            Some((1300 * MS, ClockName::Virtual)),
        ),
        event(
            1,
            5,
            6300 * MS,
            vec![item(
                6300 * MS,
                Origin::Measured,
                vec![("id", int(1792)), ("data", hex(&[0x01])), ("dlc", int(1))],
            )],
            Some((6300 * MS, ClockName::Virtual)),
        ),
        event(
            1,
            6,
            6400 * MS,
            vec![item(
                6400 * MS,
                Origin::Measured,
                vec![
                    ("id", int(291)),
                    ("data", hex(&[0x01, 0x02])),
                    ("dlc", int(2)),
                ],
            )],
            Some((6400 * MS, ClockName::Virtual)),
        ),
    ])
}
