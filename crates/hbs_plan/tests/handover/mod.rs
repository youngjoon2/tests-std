//! The boundary handover of plan W-4, closed by S2-N9a: every node kind, value form and
//! condition form of contract 22 that the stage-1 binding refused with `call-output-unavailable` is
//! bound when the parser types it, and gives the findings of its binding (W-2 (a): the answer
//! this test pinned stays until the wave package implements the form). Only a code command (the
//! source `call …` of a condition, stage 5) stays `call-output-unavailable` (annex A 4.6 item 9). The
//! script here is built by hand the way the full parser types each line
//! (`hbs_script::fixtures::ScriptBuilder`); it holds no finding of the script, so a line the
//! script's place rules refuse (a `never` or a held `expect` outside a window) shows that the
//! binding adds nothing to it.

use hbs_bench::fixtures::dut_board_a;
use hbs_catalog::fixtures::registry_std;
use hbs_plan::{DutInput, PlanInput, PlanKind, SourceFile, build};
use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer};
use hbs_script::fixtures::{
    ScriptBuilder, Written, bytes, call_source, compare, contains, dut, in_range, integer, matches,
    number, occurs, quantity, raw, reading, reference, reference_source, text, token, toleranced,
    word,
};
use hbs_script::{CompareOp, Node, OnFail, Radix, Script, WatchMode};
use hbs_text::TextDocument;

use crate::kind::severity;
use crate::support::case_digest;

/// One line per later form, with the lines a refused line holds under it.
const FILE: &str = "\
uses supply main
import 'common.hbt'
group power_up
  main.on
test Case
  id case_1
  tags smoke
  duts board_a
  tags more
  on fail continue
  watch always main.output == on
  step Power
    main.on
  main.acme.ramp rate=1
  call power_up
  start main.voltage as trace
  stop trace
  attach trace
  repeat 3
    main.on
  for each level in 1, 2
    main.on
  let level = main.voltage
  wait until main.output == on timeout 1 s
  never main.output == off
  expect main.output == on for 1 s
  main.set voltage=12V limit=2A
    ramp=1V
    within 1 s
      never main.output == off
      watch never main.output == off
      expect main.output == on
  main.set voltage=0x0C limit=2A
  main.set voltage=\"12\" limit=2A
  main.set voltage='12' limit=2A
  main.set voltage=hex\"0C\" limit=2A
  main.set voltage=$level limit=2A
  main.set voltage=$dut.rail.vbat.nominal limit=2A
  main.set voltage=12V +- 1V limit=2A
  wait $level
  main.on
    within $level
      expect main.output == on
  expect main.voltage channel=1 > 0 V
  expect call power_up == on
  expect $level > 1 V
  expect main.output
  expect main.output contains \"on\"
  expect main.output matches \"o*\"
  expect main.voltage == 12 V +- 1 V
  expect main.voltage in $level .. 13 V
  expect main.output == \"on\"
";

/// The expected findings: line, the text of their range, and kind, in plan order.
const FOUND: &[(usize, &str, PlanKind)] = &[
    // The file names no file for the `import` line.
    (2, "'common.hbt'", PlanKind::ImportMissing),
    // The group `power_up` touches a role that is no role parameter (design 6.8); its call gets
    // `call-has-errors`.
    (4, "main", PlanKind::RoleUnknown),
    // A vendor action names nothing the registry declares (plan OD-44 (c)).
    // S2-N9b: a `main.on` that no setting of `main` comes before (the step, the loops) is
    // `energize-unset` (4.13.1); the `set` of line 27 counts though it keeps no node (4.13.7
    // item 2), so the `main.on` of line 41 has none.
    (13, "main.on", PlanKind::EnergizeUnset),
    (14, "acme.ramp", PlanKind::Unresolved),
    (15, "call power_up", PlanKind::CallHasErrors),
    // `supply@1` of stage 1 has no stream; the handle of a `start` that did not bind is no
    // handle.
    (16, "voltage", PlanKind::Unresolved),
    (17, "trace", PlanKind::StopWithoutStart),
    (18, "trace", PlanKind::StopWithoutStart),
    (20, "main.on", PlanKind::EnergizeUnset),
    (22, "main.on", PlanKind::EnergizeUnset),
    // An argument line names a parameter `set` does not declare: the line has no node, and its
    // window is not bound.
    (28, "ramp", PlanKind::ArgUnknown),
    (33, "0x0C", PlanKind::ValueType),
    (34, "\"12\"", PlanKind::ValueType),
    (35, "'12'", PlanKind::ValueType),
    (36, "hex\"0C\"", PlanKind::ValueType),
    (39, "12V +- 1V", PlanKind::ValueType),
    // `$level` is a voltage (`let level = main.voltage`), no duration.
    (40, "$level", PlanKind::RefType),
    (42, "$level", PlanKind::RefType),
    (44, "channel", PlanKind::ArgUnknown),
    (
        45,
        "expect call power_up == on",
        PlanKind::CallOutputUnavailable,
    ),
    (47, "main.output", PlanKind::OccursNeedsEvent),
    (48, "\"on\"", PlanKind::ValueType),
    (49, "\"o*\"", PlanKind::ValueType),
    (52, "\"on\"", PlanKind::ValueType),
];

/// `main.set voltage=<value> limit=2A`.
fn set_line(b: &ScriptBuilder<'_>, line: usize, voltage: Written) -> Node {
    b.action(
        line,
        "main",
        "set",
        vec![("voltage", voltage), ("limit", quantity("2A", 2, 0, "A"))],
        Vec::new(),
    )
}

/// The script of [`FILE`] as the full parser types it.
fn script(document: &TextDocument) -> Script {
    let b = ScriptBuilder::new("handover", document);
    let on = |line| b.action(line, "main", "on", Vec::new(), Vec::new());
    let output_on = || compare(CompareOp::Eq, word("on"));
    let output_off = || compare(CompareOp::Eq, word("off"));
    let output = || reading(&["main", "output"], Vec::new());
    let level = || reference("$level", "level", None);
    let body = vec![
        b.id(6, "case_1"),
        b.tags(7, &["smoke"]),
        b.duts(8, &["board_a"]),
        b.tags(9, &["more"]),
        b.on_fail(10, OnFail::Continue),
        b.watch(11, WatchMode::Always, output(), output_on()),
        b.step(12, Some("Power"), vec![on(13)]),
        b.action_vendor(
            14,
            "main",
            "acme",
            "ramp",
            vec![("rate", number("1", 1, 0))],
            Vec::new(),
        ),
        b.call(15, "power_up", None, Vec::new(), Vec::new()),
        b.start(16, "main", "voltage", Vec::new(), "trace", Vec::new()),
        b.stop(17, "trace"),
        b.attach(18, "trace"),
        b.repeat(19, number("3", 3, 0), vec![on(20)]),
        b.for_each(
            21,
            "level",
            vec![number("1", 1, 0), number("2", 2, 0)],
            vec![on(22)],
        ),
        b.let_line(23, "level", reading(&["main", "voltage"], Vec::new())),
        b.wait_until(24, output(), output_on(), quantity("1 s", 1, 0, "s")),
        b.never(25, output(), output_off(), None),
        b.expect_judge(26, output(), output_on(), Some(quantity("1 s", 1, 0, "s"))),
        b.action(
            27,
            "main",
            "set",
            vec![
                ("voltage", quantity("12V", 12, 0, "V")),
                ("limit", quantity("2A", 2, 0, "A")),
            ],
            vec![
                b.argument_line(28, vec![("ramp", quantity("1V", 1, 0, "V"))]),
                b.within(
                    29,
                    quantity("1 s", 1, 0, "s"),
                    vec![
                        b.never(30, output(), output_off(), None),
                        b.watch(31, WatchMode::Never, output(), output_off()),
                        b.expect_line(32, &["main", "output"], output_on()),
                    ],
                ),
            ],
        ),
        set_line(&b, 33, integer("0x0C", 12, Radix::Hex)),
        set_line(&b, 34, text("\"12\"", "12")),
        set_line(&b, 35, raw("'12'", "12")),
        set_line(&b, 36, bytes("hex\"0C\"", &[0x0c])),
        set_line(&b, 37, level()),
        set_line(
            &b,
            38,
            dut("$dut.rail.vbat.nominal", &["rail", "vbat", "nominal"]),
        ),
        set_line(
            &b,
            39,
            toleranced(quantity("12V", 12, 0, "V"), quantity("1V", 1, 0, "V")),
        ),
        b.wait(40, level()),
        b.action(
            41,
            "main",
            "on",
            Vec::new(),
            vec![b.within(
                42,
                level(),
                vec![b.expect_line(43, &["main", "output"], output_on())],
            )],
        ),
        b.expect_judge(
            44,
            reading(&["main", "voltage"], vec![("channel", number("1", 1, 0))]),
            compare(CompareOp::Gt, quantity("0 V", 0, 0, "V")),
            None,
        ),
        b.expect_judge(
            45,
            call_source("power_up", None, Vec::new()),
            output_on(),
            None,
        ),
        b.expect_judge(
            46,
            reference_source("$level", "level", None),
            compare(CompareOp::Gt, quantity("1 V", 1, 0, "V")),
            None,
        ),
        b.expect_judge(47, output(), occurs(), None),
        b.expect_judge(48, output(), contains(text("\"on\"", "on")), None),
        b.expect_judge(49, output(), matches(text("\"o*\"", "o*")), None),
        b.expect_judge(
            50,
            reading(&["main", "voltage"], Vec::new()),
            compare(
                CompareOp::Eq,
                toleranced(quantity("12 V", 12, 0, "V"), quantity("1 V", 1, 0, "V")),
            ),
            None,
        ),
        b.expect_judge(
            51,
            reading(&["main", "voltage"], Vec::new()),
            in_range(level(), quantity("13 V", 13, 0, "V")),
            None,
        ),
        b.expect_judge(
            52,
            output(),
            compare(CompareOp::Eq, text("\"on\"", "on")),
            None,
        ),
    ];
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.import(2, "'common.hbt'", "common.hbt"),
        b.group(3, "power_up", vec![on(4)]),
        b.test(5, "Case", body),
    ];
    b.finish(nodes, Some(2))
}

#[test]
fn every_later_form_the_parser_types_is_bound_and_only_a_code_command_is_not_supported_yet() {
    let document = match TextDocument::parse(FILE.as_bytes()) {
        Ok(document) => document,
        Err(error) => panic!("the file is UTF-8: {error:?}"),
    };
    let script = script(&document);
    let file = case_digest();
    let registry = registry_std();
    let dut = dut_board_a();
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&document, &script, &file)],
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &dut,
            procedures: None,
        }),
        listed: &[],
    });
    let expected: Vec<Diagnostic> = FOUND
        .iter()
        .map(|(line, text, kind)| {
            Diagnostic::paired(
                // A kind of section 6 has the severity of its table; `energize-unset` its own.
                if *kind == PlanKind::EnergizeUnset {
                    kind.severity()
                } else {
                    severity(*kind)
                },
                Layer::Binding,
                DiagnosticKind(kind.as_str()),
                token("handover", &document, *line, text, 1),
                hbs_schema::language::LocalizedText {
                    english: String::new(),
                    korean: String::new(),
                },
                DiagnosticData::None,
            )
        })
        .collect();
    assert_eq!(plan.diagnostics(), expected.as_slice());
    // The lines of the body that bind: the step, the call, the loops, the `let`, the `wait
    // until`, the `set`s of a slot and of a `$dut` value, the `main.on` whose window did not
    // bind, and the checks of a slot, a tolerance and a range with a slot.
    let test = &plan.tests()[0];
    let lines: Vec<u32> = test.body.iter().map(|node| node.step.line).collect();
    assert_eq!(lines, [12, 15, 19, 21, 23, 24, 37, 38, 41, 46, 50, 51]);
    assert_eq!(test.watches.len(), 1);
    assert_eq!(test.id, Some(hbs_schema::fixtures::name("case_1")));
}

#[test]
fn every_found_form_has_a_line_of_its_own_in_the_file() {
    // Each expected range is found once on its line, so no finding stands for two forms.
    let document = match TextDocument::parse(FILE.as_bytes()) {
        Ok(document) => document,
        Err(error) => panic!("the file is UTF-8: {error:?}"),
    };
    for (line, text, _) in FOUND {
        let content = &document.lines()[line - 1].content;
        let Some(on_line) = document.text(*content) else {
            panic!("line {line} has no text");
        };
        assert_eq!(on_line.matches(text).count(), 1, "line {line}: {text}");
    }
}
