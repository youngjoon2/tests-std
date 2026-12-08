//! The stage-2 reference records of contract 29 that package S2-C3 row j1 wrote, and the
//! record variants of part B (`docs/interfaces/hbs_record.md` 16.5).
//!
//! - `demo_fan_limit` (contract 30, `fixtures/s2/demo/runs/demo_fan_limit.run.jsonl`): the
//!   plan of `fan_limit.hbt` with `rig_a` holds one error, so the run is refused before
//!   anything is started. Its header is the first one with the pack list, a pack unit, and a
//!   pack unit in a refusing diagnostic.
//! - `fixtures/s2/runs/variants.lines`: one line for every line kind, member and spelling of
//!   record part B (contract 29c), and the values with `as`. [`line_variants_b`] is its typed
//!   form, read with the product unit table: a line stands alone and has no header, so a pack
//!   unit in it is a quantity kept as written ([`UnknownUnit`]).
//!
//! The other records of row j1 (`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`,
//! `pair`, `demo_fan`) are in `records_b.rs` with their results in `results_b.rs`: the second
//! run of row j1 wrote them after row j0 answered the questions the first run stopped on
//! (`hbs_record.md` 16.5).
//!
//! Like the stage-1 fixtures, nothing here calls `fold`, `exit_code` or a codec, and nothing
//! reads the embedded files: each form was written by hand.

use hbs_bench::fixtures::{digest_dut_rig_a, digest_sim_rig_a};
use hbs_catalog::fixtures::{
    digest_demo_fan_type, digest_demo_pack, digest_demo_registry, digest_std_pack,
    digest_std_supply,
};
use hbs_schema::fixtures::{amps, decimal, digest, name, step, type_id, type_name, volts};
use hbs_schema::{
    ClockName, Detail, Digest, Dimension, InconclusiveReason, Layer, Name, Nanos, Origin, Quantity,
    ScopeSeg, Severity, SkipReason, Source, StepRef, TimeInterval, TimeSpan, Unit, UnitDecl, Value,
    Verdict,
};
use hbs_script::fixtures::digest_demo_fan_limit;
use hbs_text::{ByteRange, Position};

use crate::fixtures::REFERENCE_RECORD;
use crate::fixtures::build::numbered;
use crate::{
    ActionEvent, ActionOutcome, DutRef, Enter, Event, EventBody, ExitCode, Flow, Header, ImageRef,
    InputKind, InputRef, IterInfo, Leave, LetEvent, LetSource, LimitRefusal, LineLimitNote,
    LineOutcome, LineQuantity, LineThrough, LineValue, MarkEvent, Mode, PackItem, PackPlace,
    PackRef, PackUnit, PreconditionCause, ReadCause, ReadEvent, ReadValue, RefusalError,
    RefusalStage, Refused, RefusedAbout, RefusedDiagnostic, ResourceEvent, ResourceOp,
    ResourceOutcome, RoleRef, RunResult, RunSelection, ScopeKind, StreamEvent, StreamItemLine,
    StreamRef, SubscribeEvent, Tool, UnknownUnit, VerdictEvent, VerdictNote, WaitEvent,
};

/// `fixtures/s2/demo/runs/demo_fan_limit.run.jsonl`.
pub const TEXT_RUN_DEMO_FAN_LIMIT: &str =
    include_str!("../../../../fixtures/s2/demo/runs/demo_fan_limit.run.jsonl");

/// `fixtures/s2/runs/variants.lines`: after the version line `hbs-lines 1 record`, one line
/// for every line kind, member and spelling of record part B. The typed form is
/// [`line_variants_b`].
pub const TEXT_VARIANTS_B: &str = include_str!("../../../../fixtures/s2/runs/variants.lines");

/// The run input digest of `demo_fan_limit`: the SHA-256 of the lines `test`, `dut`, `sim` and
/// `registry` (`hbs_files.md` 29.3) over the digests of `fan_limit.hbt`, `rig_a.dut.toml`,
/// `rig_a.sim.toml` and the registry content digest of the demo project. The hashed text is
/// written out in `hbs_record.md` 16.5; row j3 lists it in `fixtures/s2/digests/runs.txt`.
pub fn run_input_digest_demo_fan_limit() -> Digest {
    let text = "sha256:3053828d8d6a2028f142887a505ac69fb76fe7b7c1c6275f3a48330a066206a8";
    match Digest::new(text) {
        Some(digest) => digest,
        None => panic!("hbs_record::fixtures::run_input_digest_demo_fan_limit: `{text}`"),
    }
}

/// The text a reference record holds at a masked header place.
const MASKED: &str = "*";

fn masked() -> String {
    MASKED.to_owned()
}

fn masked_input(kind: InputKind, input: Digest) -> InputRef {
    InputRef {
        kind,
        path: masked(),
        input,
    }
}

/// The unit `rpm` of the pack `demo`, as its type file declares it (dimension `demo.rotation`,
/// factor 1).
fn rpm(value: i128) -> Quantity {
    Quantity {
        value: decimal(value, 0),
        unit: Unit {
            symbol: "rpm".to_owned(),
            dimension: Dimension::Pack(type_name("demo.rotation")),
            factor: decimal(1, 0),
        },
    }
}

/// `demo_fan_limit` (exit 2): `cooler.set_speed speed=3500rpm` is above the limit
/// `limit.fan_speed.max` (3000 rpm) that `rig_a` binds to the pack's limit kind `speed`. The
/// plan holds that error (`plan_demo_fan_limit()` of `hbs_plan`), so the run writes the
/// header, the refusal and the tail; no simulator is started and no role is opened.
pub fn events_demo_fan_limit() -> Vec<Event> {
    let test = digest_demo_fan_limit();
    numbered(vec![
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
            input_digest: run_input_digest_demo_fan_limit(),
            // Test file, profile, model, then one type file per role of the profile in the
            // profile's order (`cooler`, `main`): `hbs_cli.md` 20.8.
            inputs: vec![
                masked_input(InputKind::Test, test.clone()),
                masked_input(InputKind::Dut, digest_dut_rig_a()),
                masked_input(InputKind::Sim, digest_sim_rig_a()),
                masked_input(InputKind::Type, digest_demo_fan_type()),
                masked_input(InputKind::Type, digest_std_supply()),
            ],
            path_kinds: Vec::new(),
            roles: vec![RoleRef {
                verification: Vec::new(),

                role: name("cooler"),
                type_id: type_id("demo.fan", 1),
                source: Source::Simulated,
                driver: None,
            }],
            flags: Vec::new(),
            packs: vec![
                PackItem::Pack(PackRef {
                    id: type_name("demo"),
                    version: "0.1.0".to_owned(),
                    digest: digest_demo_pack(),
                    state: "not_enabled".to_owned(),
                }),
                PackItem::Pack(PackRef {
                    id: type_name("std"),
                    version: "0.3.0".to_owned(),
                    digest: digest_std_pack(),
                    state: "product".to_owned(),
                }),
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
        }),
        EventBody::Refused(Refused {
            session: None,
            stage: RefusalStage::Preflight,
            diagnostics: vec![RefusedDiagnostic {
                input: test,
                position: Position {
                    line: 5,
                    column: 26,
                },
                range: ByteRange {
                    start: 176,
                    end: 183,
                },
                severity: Severity::Error,
                layer: Layer::Binding,
                kind: "limit-exceeded".to_owned(),
                exceeded: Some(LineLimitNote {
                    limit: "limit.fan_speed.max".to_owned(),
                    limit_kind: name("speed"),
                    bound: LineQuantity::Known(rpm(3000)),
                    got: LineQuantity::Known(rpm(3500)),
                    from: "arg:speed".to_owned(),
                }),
                about: None,
            }],
            preflight: Vec::new(),
        }),
        EventBody::Tail,
    ])
}

/// `demo_fan_limit`: refused; no test, no end state.
pub fn result_demo_fan_limit() -> RunResult {
    RunResult {
        rehearsal: false,
        control_lost: false,
        arm_refusal: None,
        complete: true,
        refused: true,
        faults: Vec::new(),
        source: Source::Simulated,
        tests: Vec::new(),
        end_states: Vec::new(),
        files: Vec::new(),
        cleanup_failures: Vec::new(),
        attachments: Vec::new(),
        stops: Vec::new(),
        not_run: Vec::new(),
        ends: Vec::new(),
        node_errors: Vec::new(),
        suite_setup_failed: false,
        suite_stop: None,
        suite_scope: None,
        session_ends: Vec::new(),
        session_warnings: Vec::new(),
        artifacts: Vec::new(),
        secrets: None,
    }
}

pub fn exit_demo_fan_limit() -> ExitCode {
    ExitCode::Errored
}

// ---------------------------------------------------------------------------------------
// `variants.lines` of part B
// ---------------------------------------------------------------------------------------

const MS: u64 = 1_000_000;
const S: u64 = 1_000_000_000;

/// The test file every step of the variants names: a digest that is no file's.
fn file() -> Digest {
    digest('5')
}

fn at(line: u32, path: &[ScopeSeg]) -> StepRef {
    step(&file(), line, path)
}

fn test_path(test: u32) -> Vec<ScopeSeg> {
    vec![ScopeSeg::File, ScopeSeg::Test(test)]
}

fn below(test: u32, last: ScopeSeg) -> Vec<ScopeSeg> {
    vec![ScopeSeg::File, ScopeSeg::Test(test), last]
}

fn span(start: u64, end: u64) -> Option<TimeSpan> {
    Some(TimeSpan {
        start: Nanos(start),
        end: Nanos(end),
    })
}

fn interval(earliest: Option<u64>, latest: u64) -> TimeInterval {
    TimeInterval {
        earliest: earliest.map(Nanos),
        latest: Nanos(latest),
    }
}

fn virt() -> Option<ClockName> {
    Some(ClockName::Virtual)
}

fn known(value: Value) -> LineValue {
    LineValue::Known(value)
}

fn text(value: &str) -> LineValue {
    known(Value::Text(value.to_owned()))
}

fn word(value: &str) -> LineValue {
    known(Value::Word(name(value)))
}

fn amp(mantissa: i128, scale: u8) -> LineValue {
    known(Value::Quantity(amps(mantissa, scale)))
}

/// A quantity in a unit the product table does not hold, kept as written.
fn written(value: i128, symbol: &str) -> UnknownUnit {
    UnknownUnit {
        value: decimal(value, 0),
        symbol: symbol.to_owned(),
    }
}

fn named<T>(entries: Vec<(&str, T)>) -> Vec<(Name, T)> {
    entries
        .into_iter()
        .map(|(key, value)| (name(key), value))
        .collect()
}

fn detail(kind: &str, text: Option<&str>) -> Option<Detail> {
    Some(Detail {
        kind: kind.to_owned(),
        text: text.map(str::to_owned),
    })
}

/// A header of a stage-2 run with the masked places as `*`, one role `main` of `supply@1`,
/// and the given profile, inputs, packs, units, selection and images.
fn variant_header(
    dut: &str,
    inputs: Vec<InputRef>,
    packs: Vec<PackItem>,
    units: Vec<PackUnit>,
    selection: RunSelection,
    images: Vec<ImageRef>,
) -> EventBody {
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
            name: name(dut),
            input: digest('1'),
        },
        sim_model: Some(digest('2')),
        registry: digest('3'),
        input_digest: digest('4'),
        inputs,
        path_kinds: Vec::new(),
        roles: vec![RoleRef {
            verification: Vec::new(),

            role: name("main"),
            type_id: type_id("supply", 1),
            source: Source::Simulated,
            driver: None,
        }],
        flags: Vec::new(),
        packs,
        units,
        selection,
        images,
        suite: None,
        secrets: None,
    })
}

fn acme_unit(symbol: &str, factor: i128) -> PackUnit {
    PackUnit {
        pack: type_name("acme"),
        unit: UnitDecl {
            symbol: symbol.to_owned(),
            dimension: "acme.rotation".to_owned(),
            factor: decimal(factor, 0),
        },
    }
}

fn scope_enter(
    step: StepRef,
    scope: ScopeKind,
    title: Option<&str>,
    at_ns: u64,
    iter: Option<IterInfo>,
) -> EventBody {
    EventBody::Enter(Enter {
        step,
        scope,
        title: title.map(str::to_owned),
        at: Nanos(at_ns),
        clock: ClockName::Virtual,
        iter,
    })
}

fn scope_leave(
    step: StepRef,
    scope: ScopeKind,
    flow: Flow,
    at_ns: u64,
    reason: Option<SkipReason>,
) -> EventBody {
    EventBody::Leave(Leave {
        step,
        scope,
        flow,
        at: Nanos(at_ns),
        clock: ClockName::Virtual,
        reason,
    })
}

/// An action of `role.verb` that ended `done` in the span `t`.
fn action_done(
    step: StepRef,
    role: &str,
    verb: &str,
    args: Vec<(&str, LineValue)>,
    t: Option<TimeSpan>,
) -> EventBody {
    EventBody::Action(issued(step, role, verb, args, t))
}

fn issued(
    step: StepRef,
    role: &str,
    verb: &str,
    args: Vec<(&str, LineValue)>,
    t: Option<TimeSpan>,
) -> ActionEvent {
    ActionEvent {
        step,
        role: name(role),
        verb: name(verb),
        args: named(args),
        t,
        clock: virt(),
        outcome: ActionOutcome::Issued(LineOutcome::Done),
        below_min: Vec::new(),
        detail: None,
        engine_release: false,
    }
}

/// A read that ended `done` with one value, read at the instant `at_ns`.
#[expect(
    clippy::too_many_arguments,
    reason = "one argument per member a variant line sets; a struct would only rename them"
)]
fn read_done(
    step: StepRef,
    role: &str,
    reading: &str,
    args: Vec<(&str, LineValue)>,
    cause: ReadCause,
    field: &str,
    value: LineValue,
    origin: Origin,
    at_ns: u64,
) -> EventBody {
    EventBody::Read(ReadEvent {
        step: Some(step),
        role: name(role),
        reading: name(reading),
        cause,
        t: span(at_ns, at_ns),
        clock: virt(),
        outcome: ActionOutcome::Issued(LineOutcome::Done),
        values: vec![ReadValue {
            field: name(field),
            value,
            origin,
            t: interval(Some(at_ns), at_ns),
            clock: ClockName::Virtual,
        }],
        detail: None,
        args: named(args),
        handle: None,
        basis: None,
    })
}

/// A verdict line with every optional member absent; the caller sets the ones it holds.
fn verdict(step: StepRef, mode: Mode, samples: u32, verdict: Verdict) -> VerdictEvent {
    VerdictEvent {
        unrun: None,
        step,
        mode,
        ordinal: None,
        window: None,
        evidence: None,
        clock: None,
        value: None,
        origin: None,
        computed_from: None,
        samples,
        gap: None,
        read_late: None,
        verdict,
        hold: None,
        through: None,
        notes: Vec::new(),
        basis: None,
    }
}

fn window(start: u64, end: u64) -> Option<TimeSpan> {
    span(start, end)
}

fn evidence(earliest: u64, latest: u64) -> Option<TimeInterval> {
    Some(interval(Some(earliest), latest))
}

fn resource(
    step: Option<StepRef>,
    op: ResourceOp,
    handle: &str,
    outcome: ResourceOutcome,
) -> ResourceEvent {
    ResourceEvent {
        step,
        op,
        handle: name(handle),
        reading: None,
        outcome,
        engine_release: false,
        path: None,
        items: None,
        detail: None,
        session: None,
    }
}

fn understood(
    at_ns: (Option<u64>, u64),
    origin: Origin,
    data: Vec<(&str, LineValue)>,
) -> StreamItemLine {
    StreamItemLine::Understood {
        t: interval(at_ns.0, at_ns.1),
        clock: ClockName::Virtual,
        origin,
        data: named(data),
    }
}

/// The typed form of `fixtures/s2/runs/variants.lines`, line for line (the version line is
/// not a line of it). Each line stands alone: it is not a record, `n` is its place from 0, and
/// the digests are visibly no file's. A unit no product unit names (`rpm`) is kept as written,
/// because a line read alone is read with the product unit table.
pub fn line_variants_b() -> Vec<Event> {
    let all_inputs = vec![
        masked_input(InputKind::Test, file()),
        masked_input(InputKind::Dut, digest('1')),
        masked_input(InputKind::Dut, digest('6')),
        masked_input(InputKind::Sim, digest('2')),
        masked_input(InputKind::Import, digest('7')),
        masked_input(InputKind::Procedure, digest('8')),
        masked_input(InputKind::ListedDut, digest('6')),
        masked_input(InputKind::Type, digest('9')),
    ];
    let two_tests = vec![
        masked_input(InputKind::Test, file()),
        masked_input(InputKind::Test, digest('d')),
        masked_input(InputKind::Dut, digest('1')),
        masked_input(InputKind::Sim, digest('2')),
        masked_input(InputKind::Type, digest('9')),
    ];
    numbered(vec![
        // 0: a header with every member of part B: chain, import, procedure, listed profile,
        // a pack, the three places not read, two pack units, a selection, two images.
        variant_header(
            "ecu_b",
            all_inputs,
            vec![
                PackItem::Pack(PackRef {
                    id: type_name("acme"),
                    version: "1.2.0".to_owned(),
                    digest: digest('a'),
                    state: "not_enabled".to_owned(),
                }),
                PackItem::NotRead {
                    place: PackPlace::Product,
                },
                PackItem::NotRead {
                    place: PackPlace::User,
                },
                PackItem::NotRead {
                    place: PackPlace::Project,
                },
            ],
            vec![acme_unit("rpm", 1), acme_unit("krpm", 1000)],
            RunSelection {
                tests: vec!["Boot windows".to_owned()],
                tags: vec![name("pair"), name("nightly")],
            },
            vec![
                ImageRef {
                    name: name("app"),
                    input: digest('b'),
                },
                ImageRef {
                    name: name("boot"),
                    input: digest('c'),
                },
            ],
        ),
        // 1: two test files, no unit, a selection of tests only (`tags` is `[]`), no image.
        variant_header(
            "ecu_a",
            two_tests,
            vec![PackItem::NotRead {
                place: PackPlace::User,
            }],
            Vec::new(),
            RunSelection {
                tests: vec!["Supply on".to_owned(), "Ignition still open".to_owned()],
                tags: Vec::new(),
            },
            Vec::new(),
        ),
        // 2-5: the file scopes.
        scope_enter(
            at(4, &[ScopeSeg::File, ScopeSeg::Setup]),
            ScopeKind::FileSetup,
            None,
            0,
            None,
        ),
        scope_leave(
            at(4, &[ScopeSeg::File, ScopeSeg::Setup]),
            ScopeKind::FileSetup,
            Flow::RanToEnd,
            0,
            None,
        ),
        scope_enter(
            at(8, &[ScopeSeg::File, ScopeSeg::Teardown]),
            ScopeKind::FileTeardown,
            None,
            5 * S,
            None,
        ),
        scope_leave(
            at(8, &[ScopeSeg::File, ScopeSeg::Teardown]),
            ScopeKind::FileTeardown,
            Flow::RanToEnd,
            5 * S,
            None,
        ),
        // 6-13: a titled and an untitled step, a call, two iterations.
        scope_enter(
            at(20, &below(2, ScopeSeg::Step(1))),
            ScopeKind::Step,
            Some("Glitch"),
            S,
            None,
        ),
        scope_enter(
            at(24, &below(2, ScopeSeg::Step(2))),
            ScopeKind::Step,
            None,
            2 * S,
            None,
        ),
        scope_leave(
            at(20, &below(2, ScopeSeg::Step(1))),
            ScopeKind::Step,
            Flow::StoppedOnFail,
            1500 * MS,
            None,
        ),
        scope_enter(
            at(13, &below(1, ScopeSeg::Call(13))),
            ScopeKind::Call,
            Some("acme.spin_up"),
            0,
            None,
        ),
        scope_leave(
            at(13, &below(1, ScopeSeg::Call(13))),
            ScopeKind::Call,
            Flow::RanToEnd,
            0,
            None,
        ),
        scope_enter(
            at(30, &below(1, ScopeSeg::Iter(1))),
            ScopeKind::Iteration,
            None,
            3 * S,
            Some(IterInfo {
                index: 1,
                count: Some(3),
                vars: Vec::new(),
            }),
        ),
        scope_enter(
            at(34, &below(1, ScopeSeg::Iter(2))),
            ScopeKind::Iteration,
            None,
            4 * S,
            Some(IterInfo {
                index: 2,
                count: None,
                vars: named(vec![
                    ("fan", known(Value::Role(name("cooler")))),
                    ("id", known(Value::Int(291))),
                ]),
            }),
        ),
        scope_leave(
            at(34, &below(1, ScopeSeg::Iter(2))),
            ScopeKind::Iteration,
            Flow::RanToEnd,
            4 * S,
            None,
        ),
        // 14-17: the new flows of a test.
        scope_leave(
            at(18, &test_path(2)),
            ScopeKind::Test,
            Flow::StoppedOnWatch,
            1300 * MS,
            None,
        ),
        scope_leave(
            at(45, &test_path(3)),
            ScopeKind::Test,
            Flow::Skipped,
            0,
            Some(SkipReason::NotApplicable),
        ),
        scope_leave(
            at(45, &test_path(3)),
            ScopeKind::Test,
            Flow::Skipped,
            0,
            Some(SkipReason::FeatureMissing),
        ),
        scope_leave(
            at(11, &test_path(1)),
            ScopeKind::Test,
            Flow::FileSetupFailed,
            0,
            None,
        ),
        // 18: a release by the engine.
        EventBody::Action(ActionEvent {
            engine_release: true,
            ..issued(
                at(11, &test_path(1)),
                "ign",
                "open",
                Vec::new(),
                span(3 * S, 3 * S),
            )
        }),
        // 19-23: arguments with `as` (text, int and bytes, bool, path) and a pack unit.
        action_done(
            at(16, &test_path(1)),
            "uart",
            "send_line",
            vec![("text", text("status"))],
            span(0, 0),
        ),
        action_done(
            at(21, &test_path(1)),
            "bus",
            "send",
            vec![
                ("id", known(Value::Int(256))),
                ("data", known(Value::Bytes(vec![0x01, 0x02]))),
            ],
            span(0, 0),
        ),
        action_done(
            at(22, &test_path(1)),
            "uart",
            "set_dtr",
            vec![("level", known(Value::Bool(true)))],
            span(0, 0),
        ),
        action_done(
            at(23, &test_path(1)),
            "probe",
            "load",
            vec![(
                "image",
                known(Value::Path("build/ecu_a/app.elf".to_owned())),
            )],
            span(0, 0),
        ),
        action_done(
            at(26, &test_path(1)),
            "cooler",
            "set_speed",
            vec![("speed", LineValue::UnknownUnit(written(1200, "rpm")))],
            span(0, 0),
        ),
        // 24: a limit refusal whose bound and value are in a unit the product table does not
        // hold.
        EventBody::Action(ActionEvent {
            step: at(27, &test_path(1)),
            role: name("cooler"),
            verb: name("set_speed"),
            args: named(vec![(
                "speed",
                LineValue::UnknownUnit(written(3500, "rpm")),
            )]),
            t: None,
            clock: None,
            outcome: ActionOutcome::Refused(RefusalError::LimitRefused(vec![
                LimitRefusal::AboveMax(LineLimitNote {
                    limit: "limit.fan_speed.max".to_owned(),
                    limit_kind: name("speed"),
                    bound: LineQuantity::UnknownUnit(written(3000, "rpm")),
                    got: LineQuantity::UnknownUnit(written(3500, "rpm")),
                    from: "arg:speed".to_owned(),
                }),
            ])),
            below_min: Vec::new(),
            detail: None,
            engine_release: false,
        }),
        // 25-28: the read causes `watch`, `let`, `wait_until`, and reading arguments.
        read_done(
            at(19, &test_path(2)),
            "uart",
            "state",
            Vec::new(),
            ReadCause::Watch,
            "state",
            word("open"),
            Origin::SetpointReadback,
            1200 * MS,
        ),
        read_done(
            at(12, &test_path(1)),
            "main",
            "current",
            Vec::new(),
            ReadCause::Let,
            "current",
            amp(0, 0),
            Origin::Measured,
            0,
        ),
        read_done(
            at(17, &test_path(1)),
            "main",
            "current",
            Vec::new(),
            ReadCause::WaitUntil,
            "current",
            amp(25, 2),
            Origin::Measured,
            2 * S,
        ),
        read_done(
            at(28, &test_path(1)),
            "probe",
            "read32",
            vec![("addr", known(Value::Address(0x1FFF_0000)))],
            ReadCause::Line,
            "value",
            known(Value::Int(0xEC0A_0001)),
            Origin::Measured,
            0,
        ),
        // 29: a `wait until` that was met.
        EventBody::Wait(WaitEvent {
            step: at(17, &test_path(1)),
            t: TimeSpan {
                start: Nanos(2 * S),
                end: Nanos(2 * S),
            },
            clock: ClockName::Virtual,
            late: None,
            until_met: true,
        }),
        // 30-36: the new modes, `hold`, `through`, `notes`, a text value.
        EventBody::Verdict(VerdictEvent {
            window: window(0, 500 * MS),
            clock: virt(),
            through: Some(Nanos(500 * MS)),
            notes: vec![VerdictNote::StimulusUnconfirmed],
            ..verdict(
                at(38, &below(1, ScopeSeg::Step(6))),
                Mode::Never,
                0,
                Verdict::Pass,
            )
        }),
        EventBody::Verdict(VerdictEvent {
            window: window(200 * MS, S),
            hold: Some(200 * MS),
            evidence: evidence(300 * MS, 500 * MS),
            clock: virt(),
            value: Some(amp(25, 2)),
            origin: Some(Origin::Measured),
            computed_from: None,
            gap: Some(100 * MS),
            read_late: None,
            ..verdict(at(15, &test_path(1)), Mode::Expect, 4, Verdict::Pass)
        }),
        EventBody::Verdict(VerdictEvent {
            window: window(0, 3 * S),
            evidence: evidence(300 * MS, 300 * MS),
            clock: virt(),
            value: Some(text("BOOT OK")),
            origin: Some(Origin::Measured),
            computed_from: None,
            through: Some(Nanos(300 * MS)),
            ..verdict(at(14, &test_path(1)), Mode::Expect, 1, Verdict::Pass)
        }),
        EventBody::Verdict(VerdictEvent {
            window: window(0, S),
            evidence: evidence(0, S),
            clock: virt(),
            value: Some(word("open")),
            origin: Some(Origin::SetpointReadback),
            computed_from: None,
            gap: Some(100 * MS),
            read_late: None,
            ..verdict(at(19, &test_path(2)), Mode::WatchAlways, 11, Verdict::Pass)
        }),
        EventBody::Verdict(VerdictEvent {
            window: window(0, 300 * MS),
            evidence: evidence(300 * MS, 300 * MS),
            clock: virt(),
            value: Some(text("BOOT OK")),
            origin: Some(Origin::Measured),
            computed_from: None,
            through: Some(Nanos(300 * MS)),
            ..verdict(at(19, &test_path(2)), Mode::WatchNever, 1, Verdict::Fail)
        }),
        EventBody::Verdict(VerdictEvent {
            window: window(0, 3 * S),
            clock: virt(),
            through: Some(Nanos(2 * S)),
            ..verdict(
                at(14, &test_path(1)),
                Mode::Let,
                0,
                Verdict::Inconclusive(InconclusiveReason::ObservationGap),
            )
        }),
        EventBody::Verdict(VerdictEvent {
            window: window(0, 500 * MS),
            evidence: evidence(0, 500 * MS),
            clock: virt(),
            value: Some(amp(0, 0)),
            origin: Some(Origin::Measured),
            computed_from: None,
            gap: Some(100 * MS),
            read_late: None,
            ..verdict(
                at(22, &below(2, ScopeSeg::Step(1))),
                Mode::WaitUntil,
                6,
                Verdict::Fail,
            )
        }),
        // 37-39: subscriptions: done, refused by the adapter, not sent.
        EventBody::Subscribe(SubscribeEvent {
            stream: StreamRef(1),
            role: name("uart"),
            reading: name("line"),
            t: span(0, 0),
            clock: virt(),
            outcome: LineOutcome::Done,
            detail: None,
        }),
        EventBody::Subscribe(SubscribeEvent {
            stream: StreamRef(2),
            role: name("main"),
            reading: name("trip"),
            t: span(0, 0),
            clock: virt(),
            outcome: LineOutcome::AdapterRejected,
            detail: detail("rejected", Some("stream refused")),
        }),
        EventBody::Subscribe(SubscribeEvent {
            stream: StreamRef(9),
            role: name("bus"),
            reading: name("frame"),
            t: None,
            clock: None,
            outcome: LineOutcome::NotSent,
            detail: detail("stdout_closed", None),
        }),
        // 40-41: barriers: answered with `mark_seq` 0, and an answer that did not come.
        EventBody::Mark(MarkEvent {
            stream: StreamRef(1),
            step: at(14, &test_path(1)),
            mark_seq: Some(0),
            t: span(0, 0),
            clock: virt(),
            outcome: LineOutcome::Done,
            detail: None,
        }),
        EventBody::Mark(MarkEvent {
            stream: StreamRef(1),
            step: at(33, &below(1, ScopeSeg::Step(5))),
            mark_seq: None,
            t: span(0, 5 * S),
            clock: virt(),
            outcome: LineOutcome::Unknown,
            detail: detail("deadline", None),
        }),
        // 42-44: stream messages: two items (one with an unknown earlier bound and a weak
        // origin), a raw item with a watermark on another clock, and a watermark alone.
        EventBody::Stream(StreamEvent {
            unknown_fields: Vec::new(),

            stream: StreamRef(1),
            seq: 1,
            at: Nanos(300 * MS),
            clock: ClockName::Virtual,
            items: vec![
                understood(
                    (Some(300 * MS), 300 * MS),
                    Origin::Measured,
                    vec![("text", text("BOOT OK"))],
                ),
                understood(
                    (None, 300 * MS),
                    Origin::CommandedUnconfirmed,
                    vec![("text", text("QUIET"))],
                ),
            ],
            through: None,
        }),
        EventBody::Stream(StreamEvent {
            unknown_fields: Vec::new(),

            stream: StreamRef(2),
            seq: 3,
            at: Nanos(400 * MS),
            clock: ClockName::Virtual,
            items: vec![
                StreamItemLine::Raw("42".to_owned()),
                understood(
                    (Some(400 * MS), 400 * MS),
                    Origin::Measured,
                    vec![
                        ("id", known(Value::Int(291))),
                        ("data", known(Value::Bytes(vec![0x01, 0x02]))),
                    ],
                ),
            ],
            through: Some(LineThrough::Understood {
                ns: Nanos(1000),
                clock: ClockName::Adapter,
            }),
        }),
        EventBody::Stream(StreamEvent {
            unknown_fields: Vec::new(),

            stream: StreamRef(1),
            seq: 2,
            at: Nanos(500 * MS),
            clock: ClockName::Virtual,
            items: Vec::new(),
            through: Some(LineThrough::Understood {
                ns: Nanos(500 * MS),
                clock: ClockName::Virtual,
            }),
        }),
        // 45-47: `let` with an evidence, with an unknown earlier bound, without an evidence.
        EventBody::Let(LetEvent {
            step: at(12, &test_path(1)),
            name: name("idle"),
            source: LetSource::Reading {
                role: name("main"),
                reading: name("current"),
            },
            value: amp(0, 0),
            origin: Some(Origin::Measured),
            computed_from: None,
            evidence: evidence(0, 0),
            clock: virt(),
        }),
        EventBody::Let(LetEvent {
            step: at(14, &test_path(1)),
            name: name("banner"),
            source: LetSource::Reading {
                role: name("uart"),
                reading: name("line"),
            },
            value: text("BOOT OK"),
            origin: Some(Origin::Measured),
            computed_from: None,
            evidence: Some(interval(None, 300 * MS)),
            clock: virt(),
        }),
        EventBody::Let(LetEvent {
            step: at(29, &test_path(1)),
            name: name("limit"),
            source: LetSource::Reading {
                role: name("main"),
                reading: name("setpoint"),
            },
            value: amp(2, 0),
            origin: Some(Origin::SetpointReadback),
            computed_from: None,
            evidence: None,
            clock: None,
        }),
        // 48-53: resources: start, stop, attach, a stop of a handle not started, a start that
        // failed, a stop by the engine.
        EventBody::Resource(ResourceEvent {
            reading: Some((name("bus"), name("frame"))),
            ..resource(
                Some(at(40, &test_path(1))),
                ResourceOp::Start,
                "trace",
                ResourceOutcome::Done,
            )
        }),
        EventBody::Resource(ResourceEvent {
            items: Some(12),
            ..resource(
                Some(at(43, &test_path(1))),
                ResourceOp::Stop,
                "trace",
                ResourceOutcome::Done,
            )
        }),
        EventBody::Resource(ResourceEvent {
            path: Some("attachments/trace.jsonl".to_owned()),
            items: Some(12),
            ..resource(
                Some(at(44, &test_path(1))),
                ResourceOp::Attach,
                "trace",
                ResourceOutcome::Done,
            )
        }),
        EventBody::Resource(resource(
            Some(at(46, &test_path(1))),
            ResourceOp::Stop,
            "log",
            ResourceOutcome::NotStarted,
        )),
        EventBody::Resource(ResourceEvent {
            reading: Some((name("uart"), name("line"))),
            detail: detail("failed", Some("capture refused")),
            ..resource(
                Some(at(41, &test_path(1))),
                ResourceOp::Start,
                "log",
                ResourceOutcome::Failed,
            )
        }),
        EventBody::Resource(ResourceEvent {
            engine_release: true,
            items: Some(3),
            ..resource(None, ResourceOp::Stop, "trace", ResourceOutcome::Done)
        }),
        // 54: a watermark the host did not hand to the engine (its clock is a spelling this
        // version does not know), recorded and not used (package S2-C3 fix round, C10).
        EventBody::Stream(StreamEvent {
            unknown_fields: Vec::new(),

            stream: StreamRef(2),
            seq: 4,
            at: Nanos(600 * MS),
            clock: ClockName::Virtual,
            items: Vec::new(),
            through: Some(LineThrough::Raw {
                ns: Nanos(600 * MS),
                clock: "monotonic".to_owned(),
            }),
        }),
        // 55: a precondition the guard could not verify because it refused the read (package
        // S2-C3 fix round, F8).
        EventBody::Action(ActionEvent {
            step: at(9, &test_path(1)),
            role: name("main"),
            verb: name("on"),
            args: Vec::new(),
            t: None,
            clock: None,
            outcome: ActionOutcome::Refused(RefusalError::PreconditionUnverified {
                reading: name("setpoint"),
                cause: PreconditionCause::ReadRefused,
            }),
            below_min: Vec::new(),
            detail: None,
            engine_release: false,
        }),
        // 56: refusing diagnostics with the data besides a limit note (package S2-C3 fix round,
        // C3): a limit found against a listed profile, a name of the profile's `safe_order`
        // that is no role of it, a role an earlier file bound otherwise.
        EventBody::Refused(Refused {
            session: None,
            stage: RefusalStage::Preflight,
            diagnostics: vec![
                RefusedDiagnostic {
                    input: file(),
                    position: Position {
                        line: 12,
                        column: 18,
                    },
                    range: ByteRange {
                        start: 240,
                        end: 243,
                    },
                    severity: Severity::Error,
                    layer: Layer::Binding,
                    kind: "limit-exceeded".to_owned(),
                    exceeded: Some(LineLimitNote {
                        limit: "rail.vbat.max".to_owned(),
                        limit_kind: name("voltage"),
                        bound: LineQuantity::Known(volts(16, 0)),
                        got: LineQuantity::Known(volts(20, 0)),
                        from: "arg:voltage".to_owned(),
                    }),
                    about: Some(RefusedAbout::Profile(name("ecu_c"))),
                },
                RefusedDiagnostic {
                    input: file(),
                    position: Position { line: 1, column: 1 },
                    range: ByteRange { start: 0, end: 0 },
                    severity: Severity::Error,
                    layer: Layer::Binding,
                    kind: "safe-order-unknown".to_owned(),
                    exceeded: None,
                    about: Some(RefusedAbout::SafeOrder {
                        profile: name("ecu_b"),
                        name: name("fan"),
                    }),
                },
                RefusedDiagnostic {
                    input: file(),
                    position: Position { line: 3, column: 6 },
                    range: ByteRange { start: 30, end: 34 },
                    severity: Severity::Error,
                    layer: Layer::Binding,
                    kind: "role-conflict".to_owned(),
                    exceeded: None,
                    about: Some(RefusedAbout::File(digest('d'))),
                },
            ],
            preflight: Vec::new(),
        }),
    ])
}
