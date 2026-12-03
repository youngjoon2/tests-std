//! The hand values of the contract 25 widening (description document 18.8): form values of
//! command lines, the projections of two test files, and a plan whose loop runs a million
//! times. They are the one hand reference of this widening that crosses a crate: G row a1
//! copies the form values and projections into `hbs_workspace`'s fixtures by hand (S3-CG plan
//! 4.3 item 1), and S3-N7 holds the debug model against the big loop (RS-9).
//!
//! Each value names its row of the case tables of the description document (18.3, 18.4,
//! 18.8). Nothing here calls `form`, `project`, `build`, a parser or a decoder: line ids and
//! ranges come from the test files by line number and text (`hbs_script::fixtures::line_id`
//! and `token`), step references cite the digests of `hbs_script::fixtures`, and the two texts
//! written here are documents built by `hbs_text::fixtures::document_lf`.

use hbs_bench::{BoundSource, EffectiveLimit};
use hbs_schema::fixtures::{amps, millis, name, seconds, type_id, type_name, unit, volts};
use hbs_schema::{Digest, Dimension, Nanos, ScopeSeg, SkipReason, Spanned, Unit, Value, ValueType};
use hbs_script::fixtures::{
    digest_s3_cycle, digest_suite, document_boot, document_s2_flash, document_s3_cycle,
    document_suite, line_id, token,
};
use hbs_text::fixtures::document_lf;
use hbs_text::{ByteRange, TextDocument};

use crate::fixtures::parts::{
    File, body, inside, lit, ms, s, set_12_2, setup, supply_role, teardown,
};
use crate::fixtures::shapes::{Scope, node, plain, plan_of, tagged, test_with};
use crate::{
    CallOrigin, Count, FieldLimit, Form, FormAnswer, FormCommand, FormField, Lane, Length,
    LengthUnknown, MarkMode, Plan, PlanNodeKind, PlanValue, Projected, ProjectedAction,
    ProjectedCall, ProjectedKind, ProjectedMark, ProjectedStart, ProjectedWindow, Projection,
    RunnablePlan, SlotId, TestProjection, WindowAnchor, WrittenArgument,
};

/// `fixtures/s2/checks/unresolved_fail.hbt`: the line of an unknown verb (18.3, F9).
const TEXT_UNRESOLVED_FAIL: &str =
    include_str!("../../../../fixtures/s2/checks/unresolved_fail.hbt");
/// `fixtures/s2/checks/arg_unknown_fail.hbt`: an argument no parameter declares (F4).
const TEXT_ARG_UNKNOWN_FAIL: &str =
    include_str!("../../../../fixtures/s2/checks/arg_unknown_fail.hbt");
/// `fixtures/s2/checks/limit_unbound_fail.hbt`: a role no rail feeds (F3).
const TEXT_LIMIT_UNBOUND_FAIL: &str =
    include_str!("../../../../fixtures/s2/checks/limit_unbound_fail.hbt");

/// The test file of the vendor action form (F10), written here: no file of `fixtures\` has a
/// vendor action line, and the plain std registry does not declare it (18.3, rule 6).
pub const TEXT_FORM_VENDOR: &str = "uses relay ign\n\ntest Vendor action\n  ign.acme.blink\n";

/// The document of [`TEXT_FORM_VENDOR`].
pub fn document_form_vendor() -> TextDocument {
    document_lf(TEXT_FORM_VENDOR)
}

/// The test file of [`plan_many_cycles`], written here (18.8, C1): one `repeat` with the
/// highest count [`MAX_REPEAT`](crate::MAX_REPEAT).
pub const TEXT_MANY_CYCLES: &str = "uses supply main\n\ntest Many cycles\n  main.set voltage=12V limit=2A\n  repeat 1000000\n    main.on\n    wait 1 ms\n    main.off\n";

/// The document of [`TEXT_MANY_CYCLES`].
pub fn document_many_cycles() -> TextDocument {
    document_lf(TEXT_MANY_CYCLES)
}

/// The SHA-256 of the bytes of [`TEXT_MANY_CYCLES`], computed by hand outside the product
/// (`hbs_plan` computes no digest).
pub fn digest_many_cycles() -> Digest {
    let text = "sha256:8ccb54c647b6475d73a80bc590d7a8454aa0e4ff621bb7faed0f3663a3d2c0da";
    match Digest::new(text) {
        Some(digest) => digest,
        None => panic!("digest_many_cycles: `{text}` is not a digest"),
    }
}

// ---- form values (18.3) ----

/// The units of the product table with these symbols, in the order given.
fn units(symbols: &[&str]) -> Vec<Unit> {
    symbols.iter().map(|symbol| unit(symbol)).collect()
}

fn voltage_units() -> Vec<Unit> {
    units(&["uV", "mV", "V", "kV"])
}

fn current_units() -> Vec<Unit> {
    units(&["uA", "mA", "A"])
}

/// The argument `name_text=value` of line `line`, the first place it stands.
fn named(
    fixture: &str,
    document: &TextDocument,
    line: usize,
    name_text: &str,
    value: &str,
) -> WrittenArgument {
    let whole = token(fixture, document, line, &format!("{name_text}={value}"), 1);
    let name_end = whole.start + name_text.len();
    WrittenArgument {
        name: Some(Spanned {
            value: name(name_text),
            range: ByteRange {
                start: whole.start,
                end: name_end,
            },
        }),
        value: Spanned {
            value: value.to_owned(),
            range: ByteRange {
                start: name_end + 1,
                end: whole.end,
            },
        },
    }
}

/// A field of a required parameter without a default, a range or a primary place.
fn required(
    field: &str,
    value_type: ValueType,
    units: Vec<Unit>,
    limit: Option<FieldLimit>,
    written: Option<WrittenArgument>,
) -> FormField {
    FormField {
        name: name(field),
        value_type,
        units,
        required: true,
        primary: false,
        default: None,
        range: None,
        limit,
        written,
    }
}

/// The binding of `ecu_a`'s `main` for `voltage`, as an effective limit without a rating:
/// `rail.vbat`, 6 V to 16 V.
fn vbat_voltage() -> FieldLimit {
    FieldLimit::Bound(Box::new(EffectiveLimit {
        kind: name("voltage"),
        min: Some(volts(6, 0)),
        max: volts(16, 0),
        max_from: BoundSource::Limit,
        origin: "rail.vbat.max".to_owned(),
        min_origin: Some("rail.vbat.min".to_owned()),
        min_from: Some(BoundSource::Limit),
        rating_min: None,
    }))
}

/// The binding of `ecu_a`'s `main` for `current`: `rail.vbat.max_current`, 3 A, no minimum.
fn vbat_current() -> FieldLimit {
    FieldLimit::Bound(Box::new(EffectiveLimit {
        kind: name("current"),
        min: None,
        max: amps(3, 0),
        max_from: BoundSource::Limit,
        origin: "rail.vbat.max_current".to_owned(),
        min_origin: None,
        min_from: None,
        rating_min: None,
    }))
}

fn action(role: &str, type_name: &str, verb: &str) -> FormCommand {
    FormCommand::Action {
        role: name(role),
        type_id: type_id(type_name, 1),
        verb: name(verb),
        vendor: None,
    }
}

/// The form of `main.set` of `supply@1` (`voltage` and `limit`, both bound to a limit kind)
/// with the given limits and written arguments.
fn set_form(
    line: hbs_text::LineId,
    limits: [FieldLimit; 2],
    written: [WrittenArgument; 2],
    extra: Vec<WrittenArgument>,
) -> FormAnswer {
    let [voltage_limit, current_limit] = limits;
    let [voltage, limit] = written;
    FormAnswer::Resolved(Form {
        line,
        command: action("main", "supply", "set"),
        vendor_specific: false,
        vendor_sources: Vec::new(),
        fields: vec![
            required(
                "voltage",
                ValueType::Quantity(Dimension::Voltage),
                voltage_units(),
                Some(voltage_limit),
                Some(voltage),
            ),
            required(
                "limit",
                ValueType::Quantity(Dimension::Current),
                current_units(),
                Some(current_limit),
                Some(limit),
            ),
        ],
        extra,
    })
}

/// F1: `suite.hbt` line 7, `main.set voltage=$dut.rail.vbat.nominal limit=2A`, with
/// `std_registry()` and `ecu_a`: two required quantity fields, each narrowed by its binding.
pub fn form_suite_set() -> FormAnswer {
    let document = document_suite();
    let fixture = "form_suite_set";
    set_form(
        line_id(fixture, &document, 7),
        [vbat_voltage(), vbat_current()],
        [
            named(fixture, &document, 7, "voltage", "$dut.rail.vbat.nominal"),
            named(fixture, &document, 7, "limit", "2A"),
        ],
        Vec::new(),
    )
}

/// F2: the same line without a profile (OD-70 (a)): the limits are not looked up.
pub fn form_suite_set_without_profile() -> FormAnswer {
    let document = document_suite();
    let fixture = "form_suite_set_without_profile";
    set_form(
        line_id(fixture, &document, 7),
        [
            FieldLimit::NoProfile {
                kind: name("voltage"),
            },
            FieldLimit::NoProfile {
                kind: name("current"),
            },
        ],
        [
            named(fixture, &document, 7, "voltage", "$dut.rail.vbat.nominal"),
            named(fixture, &document, 7, "limit", "2A"),
        ],
        Vec::new(),
    )
}

/// F3: `checks/limit_unbound_fail.hbt` line 5, `aux.set voltage=12V limit=2A`, with
/// `check_roles`: the role `aux` has no binding of either kind (`limit-unbound`).
pub fn form_unbound_set() -> FormAnswer {
    let document = document_lf(TEXT_LIMIT_UNBOUND_FAIL);
    let fixture = "form_unbound_set";
    let FormAnswer::Resolved(mut form) = set_form(
        line_id(fixture, &document, 5),
        [
            FieldLimit::Unbound {
                kind: name("voltage"),
            },
            FieldLimit::Unbound {
                kind: name("current"),
            },
        ],
        [
            named(fixture, &document, 5, "voltage", "12V"),
            named(fixture, &document, 5, "limit", "2A"),
        ],
        Vec::new(),
    ) else {
        panic!("{fixture}: set_form gives a resolved form");
    };
    form.command = action("aux", "supply", "set");
    FormAnswer::Resolved(form)
}

/// F4: `checks/arg_unknown_fail.hbt` line 5, `main.set voltage=12V limit=2A slew=1V`, with
/// `ecu_a`: the argument `slew` fills no field and stays as written.
pub fn form_unknown_argument() -> FormAnswer {
    let document = document_lf(TEXT_ARG_UNKNOWN_FAIL);
    let fixture = "form_unknown_argument";
    set_form(
        line_id(fixture, &document, 5),
        [vbat_voltage(), vbat_current()],
        [
            named(fixture, &document, 5, "voltage", "12V"),
            named(fixture, &document, 5, "limit", "2A"),
        ],
        vec![named(fixture, &document, 5, "slew", "1V")],
    )
}

/// F5: `s2_flash.hbt` line 14, `probe.load image=$dut.image.app`, with `ecu_a`: the image is
/// written; `verify` is not, and its declared default `true` is what the plan sends.
pub fn form_flash_load() -> FormAnswer {
    let document = document_s2_flash();
    let fixture = "form_flash_load";
    FormAnswer::Resolved(Form {
        line: line_id(fixture, &document, 14),
        command: action("probe", "debugger", "load"),
        vendor_specific: false,
        vendor_sources: Vec::new(),
        fields: vec![
            required(
                "image",
                ValueType::Image,
                Vec::new(),
                None,
                Some(named(fixture, &document, 14, "image", "$dut.image.app")),
            ),
            FormField {
                name: name("verify"),
                value_type: ValueType::Bool,
                units: Vec::new(),
                required: false,
                primary: false,
                default: Some(Value::Bool(true)),
                range: None,
                limit: None,
                written: None,
            },
        ],
        extra: Vec::new(),
    })
}

/// F6: `boot.hbt` line 22, `probe.reset mode=halt`: an enumeration.
pub fn form_boot_reset() -> FormAnswer {
    let document = document_boot();
    let fixture = "form_boot_reset";
    FormAnswer::Resolved(Form {
        line: line_id(fixture, &document, 22),
        command: action("probe", "debugger", "reset"),
        vendor_specific: false,
        vendor_sources: Vec::new(),
        fields: vec![required(
            "mode",
            ValueType::Enum(vec![name("halt"), name("run")]),
            Vec::new(),
            None,
            Some(named(fixture, &document, 22, "mode", "halt")),
        )],
        extra: Vec::new(),
    })
}

/// F7: `s3_cycle.hbt` line 24, `call power_cycle psu=main off_time=$off_time`: a group of the
/// test file, a role parameter and a duration with its declared range `10 ms .. 60 s`.
pub fn form_cycle_call() -> FormAnswer {
    let document = document_s3_cycle();
    let fixture = "form_cycle_call";
    FormAnswer::Resolved(Form {
        line: line_id(fixture, &document, 24),
        command: FormCommand::Call {
            name: type_name("power_cycle"),
            origin: CallOrigin::File { file: 0 },
        },
        vendor_specific: false,
        vendor_sources: Vec::new(),
        fields: vec![
            required(
                "psu",
                ValueType::Role(type_name("supply")),
                Vec::new(),
                None,
                Some(named(fixture, &document, 24, "psu", "main")),
            ),
            FormField {
                range: Some((
                    Value::Quantity(millis(10, 0)),
                    Value::Quantity(seconds(60, 0)),
                )),
                ..required(
                    "off_time",
                    ValueType::Quantity(Dimension::Duration),
                    units(&["ns", "us", "ms", "s", "min", "h"]),
                    None,
                    Some(named(fixture, &document, 24, "off_time", "$off_time")),
                )
            },
        ],
        extra: Vec::new(),
    })
}

/// F8: `s3_cycle.hbt` line 20, `start bus.log as trace`: a stream without parameters.
pub fn form_cycle_start() -> FormAnswer {
    let document = document_s3_cycle();
    FormAnswer::Resolved(Form {
        line: line_id("form_cycle_start", &document, 20),
        command: FormCommand::Start {
            role: name("bus"),
            type_id: type_id("can", 1),
            stream: name("log"),
        },
        vendor_specific: false,
        vendor_sources: Vec::new(),
        fields: Vec::new(),
        extra: Vec::new(),
    })
}

/// F9: `checks/unresolved_fail.hbt` line 5, `main.boost voltage=12V limit=2A`: `supply@1` has
/// no verb `boost`. The arguments as written, as text; no type is made.
pub fn form_unresolved_verb() -> FormAnswer {
    let document = document_lf(TEXT_UNRESOLVED_FAIL);
    let fixture = "form_unresolved_verb";
    FormAnswer::Unresolved {
        line: line_id(fixture, &document, 5),
        arguments: vec![
            named(fixture, &document, 5, "voltage", "12V"),
            named(fixture, &document, 5, "limit", "2A"),
        ],
    }
}

/// F10: a declared ign.acme.blink action with no parameters, supplied by acme.relay8.
/// The same line against a registry without that declaration remains unresolved.
pub fn form_vendor_action() -> FormAnswer {
    let document = document_form_vendor();
    FormAnswer::Resolved(Form {
        line: line_id("form_vendor_action", &document, 4),
        command: FormCommand::Action {
            role: name("ign"),
            type_id: type_id("relay", 1),
            verb: name("blink"),
            vendor: Some(name("acme")),
        },
        vendor_specific: true,
        vendor_sources: vec![(type_name("acme.relay8"), type_name("acme.relay8"))],
        fields: Vec::new(),
        extra: Vec::new(),
    })
}

// ---- projections (18.4) ----

fn known(nanos: u64) -> Length {
    Length::Known(Nanos(nanos))
}

const MS: u64 = 1_000_000;
const SECOND: u64 = 1_000_000_000;

fn part(file: &File, line: u32, path: &[ScopeSeg], text: &str, kind: ProjectedKind) -> Projected {
    Projected {
        step: file.step(line, path),
        source: file.source(line as usize, text),
        kind,
    }
}

fn mark(file: &File, line: u32, path: &[ScopeSeg], text: &str, mode: MarkMode) -> ProjectedMark {
    ProjectedMark {
        step: file.step(line, path),
        source: file.source(line as usize, text),
        mode,
    }
}

/// Where a window stands and what it is.
struct Shape {
    anchor: WindowAnchor,
    delay: Option<Length>,
    length: Length,
    full: bool,
}

fn window(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    text: &str,
    shape: Shape,
    marks: Vec<ProjectedMark>,
) -> ProjectedWindow {
    ProjectedWindow {
        step: file.step(line, path),
        source: file.source(line as usize, text),
        anchor: shape.anchor,
        delay: shape.delay,
        length: shape.length,
        full: shape.full,
        marks,
    }
}

/// An action without a vendor; its length is not known.
fn act(role: &str, verb: &str, windows: Vec<ProjectedWindow>) -> ProjectedKind {
    ProjectedKind::Action(ProjectedAction {
        role: name(role),
        vendor: None,
        verb: name(verb),
        length: Length::Unknown(LengthUnknown::Action),
        windows,
    })
}

/// `role.verb` at `line`, written without arguments and windows.
fn bare(file: &File, line: u32, path: &[ScopeSeg], role: &str, verb: &str) -> Projected {
    part(
        file,
        line,
        path,
        &format!("{role}.{verb}"),
        act(role, verb, Vec::new()),
    )
}

fn test_part(
    file: &File,
    line: u32,
    k: u32,
    title: &str,
    skip: Option<SkipReason>,
    watches: Vec<ProjectedMark>,
    sections: [Vec<Projected>; 3],
) -> TestProjection {
    let [setup, body, teardown] = sections;
    TestProjection {
        test: (k - 1) as usize,
        step: file.step(line, &[ScopeSeg::File, ScopeSeg::Test(k)]),
        source: file.source(line as usize, &format!("test {title}")),
        title: title.to_owned(),
        skip,
        watches,
        setup,
        body,
        teardown,
    }
}

/// P1: the projection of `suite.hbt` (file 0 of `plan_suite()`, `ecu_a`): the file `setup`
/// and `teardown`; the first test's `let`, the action with two windows (one after the reply
/// with `expect` and `let`, one with a delay, `full`, a hold `for 200 ms` and `never`), the
/// `wait until`, the window at a block place with `always`, the check and the `repeat 3`; the
/// second test's `watch never`, two `step` cards, `wait 1 s` and its `teardown`; the third
/// test skipped for `ecu_a`.
pub fn projection_suite() -> Projection {
    let file = File::new("projection_suite", document_suite(), digest_suite());
    let file_up = [ScopeSeg::File, ScopeSeg::Setup];
    let file_down = [ScopeSeg::File, ScopeSeg::Teardown];
    let first = body(1);
    let second = body(2);
    let glitch_first = inside(&second, ScopeSeg::Step(1));
    let glitch_second = inside(&second, ScopeSeg::Step(2));
    let close = act(
        "ign",
        "close",
        vec![
            window(
                &file,
                18,
                &first,
                "within 3 s",
                Shape {
                    anchor: WindowAnchor::Action,
                    delay: None,
                    length: known(3 * SECOND),
                    full: false,
                },
                vec![
                    mark(
                        &file,
                        19,
                        &first,
                        "expect uart.line contains \"BOOT OK\"",
                        MarkMode::Expect { hold: None },
                    ),
                    mark(
                        &file,
                        20,
                        &first,
                        "let banner = uart.line",
                        MarkMode::Let { slot: SlotId(1) },
                    ),
                ],
            ),
            window(
                &file,
                21,
                &first,
                "within 200 ms .. 1 s full",
                Shape {
                    anchor: WindowAnchor::Action,
                    delay: Some(known(200 * MS)),
                    length: known(SECOND),
                    full: true,
                },
                vec![
                    mark(
                        &file,
                        22,
                        &first,
                        "expect main.current in 0.1 A .. 0.5 A for 200 ms",
                        MarkMode::Expect {
                            hold: Some(known(200 * MS)),
                        },
                    ),
                    mark(
                        &file,
                        23,
                        &first,
                        "never bus.frame id=0x7FF",
                        MarkMode::Never,
                    ),
                ],
            ),
        ],
    );
    let boot = test_part(
        &file,
        13,
        1,
        "Boot windows",
        None,
        Vec::new(),
        [
            Vec::new(),
            vec![
                part(
                    &file,
                    16,
                    &first,
                    "let idle = main.current",
                    ProjectedKind::Let { slot: SlotId(0) },
                ),
                part(&file, 17, &first, "ign.close", close),
                part(
                    &file,
                    24,
                    &first,
                    "wait until main.current > 0.1 A timeout 2 s",
                    ProjectedKind::WaitUntil {
                        length: Length::Unknown(LengthUnknown::Until),
                        timeout: known(2 * SECOND),
                    },
                ),
                part(
                    &file,
                    25,
                    &first,
                    "within 500 ms",
                    ProjectedKind::Window(window(
                        &file,
                        25,
                        &first,
                        "within 500 ms",
                        Shape {
                            anchor: WindowAnchor::Block,
                            delay: None,
                            length: known(500 * MS),
                            full: false,
                        },
                        vec![mark(
                            &file,
                            26,
                            &first,
                            "always main.voltage in 11 V .. 13 V",
                            MarkMode::Always,
                        )],
                    )),
                ),
                part(
                    &file,
                    27,
                    &first,
                    "expect main.current > $idle",
                    ProjectedKind::Check,
                ),
                part(
                    &file,
                    28,
                    &first,
                    "repeat 3",
                    ProjectedKind::Repeat {
                        count: Count::Known(3),
                        parts: vec![
                            part(
                                &file,
                                29,
                                &first,
                                "uart.send_line text=\"status\"",
                                act("uart", "send_line", Vec::new()),
                            ),
                            part(
                                &file,
                                30,
                                &first,
                                "expect uart.state == open",
                                ProjectedKind::Check,
                            ),
                        ],
                    },
                ),
            ],
            Vec::new(),
        ],
    );
    let glitch = test_part(
        &file,
        32,
        2,
        "Ignition glitch",
        None,
        vec![mark(
            &file,
            36,
            &second,
            "watch never uart.line contains \"BOOT OK\"",
            MarkMode::Never,
        )],
        [
            Vec::new(),
            vec![
                part(
                    &file,
                    38,
                    &glitch_first,
                    "step Current that never comes",
                    ProjectedKind::Step {
                        title: Some("Current that never comes".to_owned()),
                        slot: None,
                        parts: vec![part(
                            &file,
                            39,
                            &glitch_first,
                            "wait until main.current > 1 A timeout 500 ms",
                            ProjectedKind::WaitUntil {
                                length: Length::Unknown(LengthUnknown::Until),
                                timeout: known(500 * MS),
                            },
                        )],
                    },
                ),
                part(
                    &file,
                    41,
                    &glitch_second,
                    "step Glitch",
                    ProjectedKind::Step {
                        title: Some("Glitch".to_owned()),
                        slot: None,
                        parts: vec![
                            bare(&file, 42, &glitch_second, "ign", "close"),
                            part(
                                &file,
                                43,
                                &glitch_second,
                                "wait 1 s",
                                ProjectedKind::Wait {
                                    length: known(SECOND),
                                },
                            ),
                            part(
                                &file,
                                44,
                                &glitch_second,
                                "expect main.current < 0.1 A",
                                ProjectedKind::Check,
                            ),
                        ],
                    },
                ),
            ],
            vec![bare(&file, 47, &teardown(2), "ign", "open")],
        ],
    );
    let other_profile = test_part(
        &file,
        49,
        3,
        "Second profile only",
        Some(SkipReason::NotApplicable),
        Vec::new(),
        [Vec::new(), Vec::new(), Vec::new()],
    );
    Projection {
        file: 0,
        setup: vec![
            part(
                &file,
                7,
                &file_up,
                "main.set voltage=$dut.rail.vbat.nominal limit=2A",
                act("main", "set", Vec::new()),
            ),
            bare(&file, 8, &file_up, "main", "on"),
        ],
        teardown: vec![bare(&file, 11, &file_down, "main", "off")],
        tests: vec![boot, glitch, other_profile],
    }
}

/// P2: the projection of `s3_cycle.hbt` (`plan_s3_cycle()`, `ecu_a`): the resource lane of
/// `start bus.log as trace` from the `setup` to `stop trace` in the `teardown`; the folded
/// `for each` with its three values, the `step` card in it, the folded `call` with the group's
/// lines (a `wait` whose length is the loop variable) and the window under the call.
pub fn projection_s3_cycle() -> Projection {
    let file = File::new(
        "projection_s3_cycle",
        document_s3_cycle(),
        digest_s3_cycle(),
    );
    let in_test = body(1);
    let first = inside(&in_test, ScopeSeg::Step(1));
    let called = inside(&first, ScopeSeg::Call(24));
    let up = setup(1);
    let down = teardown(1);
    // The roles of the group's lines are the caller's: `psu` is `main` (4.10 item 2).
    let cycle = ProjectedCall {
        name: type_name("power_cycle"),
        origin: CallOrigin::File { file: 0 },
        parts: vec![
            part(&file, 8, &called, "psu.off", act("main", "off", Vec::new())),
            part(
                &file,
                9,
                &called,
                "wait $off_time",
                ProjectedKind::Wait {
                    length: Length::Unknown(LengthUnknown::Slot(SlotId(1))),
                },
            ),
            part(&file, 10, &called, "psu.on", act("main", "on", Vec::new())),
        ],
        windows: vec![window(
            &file,
            25,
            &first,
            "within 500 ms",
            Shape {
                anchor: WindowAnchor::Call,
                delay: None,
                length: known(500 * MS),
                full: false,
            },
            vec![mark(
                &file,
                26,
                &first,
                "expect bus.frame id=0x123",
                MarkMode::Expect { hold: None },
            )],
        )],
    };
    let test = test_part(
        &file,
        12,
        1,
        "Power-cycle regression",
        None,
        Vec::new(),
        [
            vec![
                part(
                    &file,
                    18,
                    &up,
                    "main.set voltage=$dut.rail.vbat.nominal limit=2A",
                    act("main", "set", Vec::new()),
                ),
                bare(&file, 19, &up, "main", "on"),
                part(
                    &file,
                    20,
                    &up,
                    "start bus.log as trace",
                    ProjectedKind::Start(ProjectedStart {
                        role: name("bus"),
                        stream: name("log"),
                        slot: SlotId(0),
                        lane: Lane::Stopped(file.source(29, "stop trace")),
                        windows: Vec::new(),
                    }),
                ),
            ],
            vec![part(
                &file,
                22,
                &in_test,
                "for each off_time in 100 ms, 1 s, 5 s",
                ProjectedKind::ForEach {
                    slot: SlotId(1),
                    values: vec![lit(ms(100, 0)), lit(s(1, 0)), lit(s(5, 0))],
                    parts: vec![part(
                        &file,
                        23,
                        &first,
                        "step Power cycle and bus recovery",
                        ProjectedKind::Step {
                            title: Some("Power cycle and bus recovery".to_owned()),
                            slot: None,
                            parts: vec![part(
                                &file,
                                24,
                                &called,
                                "call power_cycle psu=main off_time=$off_time",
                                ProjectedKind::Call(cycle),
                            )],
                        },
                    )],
                },
            )],
            vec![
                part(
                    &file,
                    29,
                    &down,
                    "stop trace",
                    ProjectedKind::Stop { slot: SlotId(0) },
                ),
                part(
                    &file,
                    30,
                    &down,
                    "attach trace",
                    ProjectedKind::Attach { slot: SlotId(0) },
                ),
                bare(&file, 31, &down, "main", "off"),
            ],
        ],
    );
    Projection {
        file: 0,
        setup: Vec::new(),
        teardown: Vec::new(),
        tests: vec![test],
    }
}

// ---- the big loop (18.8, C1) ----

/// C1: the plan of [`TEXT_MANY_CYCLES`] with `std_registry()` and `ecu_a`: `main.set`, then a
/// `repeat` of [`MAX_REPEAT`](crate::MAX_REPEAT) cycles of `main.on`, `wait 1 ms`, `main.off`,
/// the body once (RS-9). No finding: the setting comes before the first `on`, and every `on`
/// is let go by an `off` in the same body. For S3-N7, whose debug model must not grow with
/// the count (S3-C decisions 15 item 5).
pub fn plan_many_cycles() -> Plan {
    let file = File::new(
        "plan_many_cycles",
        document_many_cycles(),
        digest_many_cycles(),
    );
    let path = body(1);
    let test = test_with(
        &file,
        3,
        1,
        "Many cycles",
        tagged(Vec::new()),
        [
            Vec::new(),
            vec![
                set_12_2(&file, 4, path.clone()),
                node(
                    &file,
                    5,
                    &path,
                    "repeat 1000000",
                    PlanNodeKind::Repeat {
                        count: PlanValue::Literal(Value::Int(1_000_000)),
                        nodes: vec![
                            plain(&file, 6, &path, "main", "on"),
                            node(
                                &file,
                                7,
                                &path,
                                "wait 1 ms",
                                PlanNodeKind::Wait {
                                    duration: lit(ms(1, 0)),
                                },
                            ),
                            plain(&file, 8, &path, "main", "off"),
                        ],
                    },
                ),
            ],
            Vec::new(),
        ],
    );
    plan_of(
        vec![file.digest()],
        "ecu_a",
        vec![supply_role("main")],
        Vec::new(),
        vec![Scope {
            file: 0,
            setup: Vec::new(),
            teardown: Vec::new(),
            tests: vec![test],
        }],
        Vec::new(),
    )
}

/// [`plan_many_cycles`] as a runnable plan, without asking `into_runnable`.
pub fn runnable_many_cycles() -> RunnablePlan {
    RunnablePlan::assemble(plan_many_cycles())
}
