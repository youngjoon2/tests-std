//! The hand-built scripts of the five files of contract 22 and the builder methods that make
//! them (description document, sections 18 and 27). Nothing here parses a script: the
//! module `scripts_read` holds `parse(&document_<id>()) == script_<id>()`.

use hbs_schema::fixtures::{decimal, name};
use hbs_schema::{Spanned, TypeName};
use hbs_script::fixtures::{
    ScriptBuilder, bare, bytes, call_source, compare, condition_of, contains, document_boot,
    document_power, document_s1_boot, document_s2_flash, document_s3_cycle, dut, in_range, integer,
    matches, number, occurs, quantity, raw, reading, reference, reference_source, script_boot,
    script_power, script_s1_boot, script_s2_flash, script_s3_cycle, text, toleranced, word,
};
use hbs_script::{
    Argument, CompareOp, Condition, ConditionTest, Judge, Node, NodeKind, OnFail, Operand,
    ParamType, Radix, Reference, Script, ValueExpr, WatchMode,
};
use hbs_text::TextDocument;
use hbs_text::fixtures::document_lf;

use crate::support::{line_number, lines_with_a_node, nodes, range, written};

fn all() -> Vec<(&'static str, TextDocument, Script)> {
    vec![
        ("s1_boot", document_s1_boot(), script_s1_boot()),
        ("s2_flash", document_s2_flash(), script_s2_flash()),
        ("s3_cycle", document_s3_cycle(), script_s3_cycle()),
        ("boot", document_boot(), script_boot()),
        ("power", document_power(), script_power()),
    ]
}

/// The builder's `finish` already refuses a script that leaves a line out; this holds it for
/// the five files once more, with no diagnostic and the unit of two spaces.
#[test]
fn every_script_names_every_node_line_once_and_in_line_order() {
    for (id, document, script) in all() {
        let named: Vec<usize> = nodes(&script)
            .into_iter()
            .map(|node| line_number(&document, node))
            .collect();
        assert_eq!(named, lines_with_a_node(&document), "{id}");
        assert!(script.diagnostics.is_empty(), "{id}");
        assert_eq!(script.indent_unit, Some(2), "{id}");
    }
}

/// Every node range starts at the first token of its line and ends at its last token: no
/// indentation, no trailing comment, no line ending.
#[test]
fn every_node_range_is_its_line_without_indentation_and_comment() {
    for (id, document, script) in all() {
        for node in nodes(&script) {
            let line = document.line(node.line).unwrap();
            let content = written(&document, line.content);
            let code = written(&document, node.range);
            let indentation = content.len() - content.trim_start_matches(' ').len();
            assert_eq!(
                node.range.start,
                line.content.start + indentation,
                "{id}: {code}"
            );
            let rest = &content[node.range.end - line.content.start..];
            assert!(
                rest.is_empty() || rest.trim_start_matches(' ').starts_with('#'),
                "{id}: `{rest}` after `{code}`"
            );
        }
    }
}

fn kind_at<'s>(script: &'s Script, document: &TextDocument, line: usize) -> &'s NodeKind {
    let node = nodes(script)
        .into_iter()
        .find(|node| line_number(document, node) == line)
        .unwrap_or_else(|| panic!("no node on line {line}"));
    &node.kind
}

/// S1, line 18: `expect main.current in 0.1 A .. 0.5 A for 200 ms`. The hold is the value
/// after `for`; the condition ends with the range.
#[test]
fn the_hold_of_s1_is_the_value_after_for() {
    let document = document_s1_boot();
    let script = script_s1_boot();
    let NodeKind::Expect(Judge {
        condition, hold, ..
    }) = kind_at(&script, &document, 18)
    else {
        panic!("line 18 is not an expect line");
    };
    assert_eq!(
        written(&document, condition.range),
        "main.current in 0.1 A .. 0.5 A"
    );
    let hold = hold.as_ref().unwrap();
    assert_eq!(written(&document, hold.range), "200 ms");
    let ValueExpr::Quantity { number, unit } = &hold.value else {
        panic!("the hold is not a quantity");
    };
    assert_eq!((*number, unit.value.as_str()), (decimal(200, 0), "ms"));
    // Line 17: `contains $dut.var.boot_banner`.
    let NodeKind::Expect(Judge {
        condition,
        hold: None,
        at_end: None,
    }) = kind_at(&script, &document, 17)
    else {
        panic!("line 17 is not an expect line without a hold");
    };
    let ConditionTest::Contains(value) = &condition.test else {
        panic!("line 17 does not contain");
    };
    assert_eq!(written(&document, value.range), "$dut.var.boot_banner");
    assert_eq!(
        value.value,
        ValueExpr::Reference(Reference::Dut {
            path: vec![name("var"), name("boot_banner")]
        })
    );
}

/// S2, lines 16 and 19: the arguments of a reading, a text, a number and two integers written
/// in hex.
#[test]
fn the_readings_with_arguments_of_s2() {
    let document = document_s2_flash();
    let script = script_s2_flash();
    let NodeKind::WaitUntil { condition, timeout } = kind_at(&script, &document, 16) else {
        panic!("line 16 is not `wait until`");
    };
    let Operand::Reading { args, .. } = &condition.left else {
        panic!("line 16 does not read");
    };
    assert_eq!(written(&document, args[0].value.range), "\"boot_state\"");
    assert_eq!(
        args[0].value.value,
        ValueExpr::Text("boot_state".to_owned())
    );
    assert_eq!(written(&document, timeout.range), "5 s");
    let NodeKind::Expect(Judge { condition, .. }) = kind_at(&script, &document, 19) else {
        panic!("line 19 is not an expect line");
    };
    let Operand::Reading { args, .. } = &condition.left else {
        panic!("line 19 does not read");
    };
    assert_eq!(
        args[0].value.value,
        ValueExpr::Integer {
            value: 0x2000_0000,
            radix: Radix::Hex
        }
    );
    let ConditionTest::Compare { value, .. } = &condition.test else {
        panic!("line 19 does not compare");
    };
    assert_eq!(written(&document, value.range), "0xCAFE0001");
    assert_eq!(
        value.value,
        ValueExpr::Integer {
            value: 0xCAFE_0001,
            radix: Radix::Hex
        }
    );
}

/// S3: the values of `for each` with their commas outside the ranges, the group parameters,
/// the `call` line, the frame that only occurs, and the handle of `start`.
#[test]
fn the_loop_group_call_and_handle_of_s3() {
    let document = document_s3_cycle();
    let script = script_s3_cycle();
    let NodeKind::ForEach { variable, values } = kind_at(&script, &document, 22) else {
        panic!("line 22 is not `for each`");
    };
    assert_eq!(variable.value, name("off_time"));
    let written_values: Vec<&str> = values
        .iter()
        .map(|value| written(&document, value.range))
        .collect();
    assert_eq!(written_values, ["100 ms", "1 s", "5 s"]);
    let NodeKind::Param(param) = kind_at(&script, &document, 7) else {
        panic!("line 7 is not a parameter");
    };
    assert_eq!(param.type_word.value, ParamType::Word(name("duration")));
    let (low, high) = param.range.as_ref().unwrap();
    assert_eq!(
        (
            written(&document, low.range),
            written(&document, high.range)
        ),
        ("10 ms", "60 s")
    );
    let NodeKind::Call(call) = kind_at(&script, &document, 24) else {
        panic!("line 24 is not `call`");
    };
    assert_eq!(call.name.value, TypeName::new("power_cycle").unwrap());
    assert_eq!(call.args[0].value.value, ValueExpr::Word(name("main")));
    assert_eq!(
        call.args[1].value.value,
        ValueExpr::Reference(Reference::Name {
            name: name("off_time"),
            field: None
        })
    );
    let NodeKind::Expect(Judge { condition, .. }) = kind_at(&script, &document, 26) else {
        panic!("line 26 is not an expect line");
    };
    assert_eq!(condition.test, ConditionTest::Occurs);
    assert_eq!(written(&document, condition.range), "bus.frame id=0x123");
    let NodeKind::Start(start) = kind_at(&script, &document, 20) else {
        panic!("line 20 is not `start`");
    };
    assert_eq!(
        (
            start.role.value.clone(),
            start.member.value.clone(),
            start.handle.value.clone()
        ),
        (name("bus"), name("log"), name("trace"))
    );
    assert!(
        matches!(kind_at(&script, &document, 29), NodeKind::Stop(handle) if handle.value == name("trace"))
    );
    assert!(
        matches!(kind_at(&script, &document, 30), NodeKind::Attach(handle) if handle.value == name("trace"))
    );
}

/// Design 14: the `import` line holds the path without its quotes; the file scope has a
/// `setup` and a `teardown`; the default of `limit` is the quantity after `=`.
#[test]
fn the_import_file_scope_and_default_of_design_14() {
    let document = document_boot();
    let script = script_boot();
    let NodeKind::Import(path) = kind_at(&script, &document, 1) else {
        panic!("line 1 is not `import`");
    };
    assert_eq!(path.value, "../commands/power.hbt");
    assert_eq!(written(&document, path.range), "'../commands/power.hbt'");
    let file: Vec<&NodeKind> = script.nodes.iter().map(|node| &node.kind).collect();
    assert!(matches!(file[5], NodeKind::Setup) && matches!(file[6], NodeKind::Teardown));
    let document = document_power();
    let script = script_power();
    let NodeKind::Param(param) = kind_at(&script, &document, 5) else {
        panic!("line 5 is not a parameter");
    };
    let default = param.default.as_ref().unwrap();
    assert_eq!(written(&document, default.range), "2 A");
    assert!(param.range.is_none());
}

// Each new builder method on one line.

fn one_line(text: &str, build: impl FnOnce(&ScriptBuilder) -> Node) -> (TextDocument, Node) {
    let document = document_lf(text);
    let node = {
        let b = ScriptBuilder::new("one_line", &document);
        build(&b)
    };
    (document, node)
}

#[test]
fn the_head_lines_of_a_test() {
    let (_, node) = one_line("id boot_check\n", |b| b.id(1, "boot_check"));
    assert_eq!(node.kind, NodeKind::Id(spanned_name("boot_check", 3, 13)));
    assert_eq!(node.range, range(0, 13));
    let (_, node) = one_line("tags smoke  power\n", |b| b.tags(1, &["smoke", "power"]));
    assert_eq!(
        node.kind,
        NodeKind::Tags(vec![
            spanned_name("smoke", 5, 10),
            spanned_name("power", 12, 17)
        ])
    );
    let (_, node) = one_line("duts ecu_a\n", |b| b.duts(1, &["ecu_a"]));
    assert_eq!(
        node.kind,
        NodeKind::Duts(vec![spanned_name("ecu_a", 5, 10)])
    );
    let (_, node) = one_line("needs sleep_mode\n", |b| b.needs(1, &["sleep_mode"]));
    assert_eq!(
        node.kind,
        NodeKind::Needs(vec![spanned_name("sleep_mode", 6, 16)])
    );
    let (_, node) = one_line("on fail continue\n", |b| b.on_fail(1, OnFail::Continue));
    assert_eq!(
        node.kind,
        NodeKind::OnFail(Spanned {
            value: OnFail::Continue,
            range: range(8, 16)
        })
    );
    let (_, node) = one_line("watch never uart.line contains \"PANIC\"\n", |b| {
        b.watch(
            1,
            WatchMode::Never,
            reading(&["uart", "line"], Vec::new()),
            contains(text("\"PANIC\"", "PANIC")),
        )
    });
    let NodeKind::Watch { mode, condition } = node.kind else {
        panic!("not a watch line");
    };
    assert_eq!((mode.value, mode.range), (WatchMode::Never, range(6, 11)));
    assert_eq!(condition.range, range(12, 38));
}

#[test]
fn a_group_its_parameters_and_a_step() {
    let (_, node) = one_line("group soak\n", |b| b.group(1, "soak", Vec::new()));
    assert_eq!(node.kind, NodeKind::Group(spanned_name("soak", 6, 10)));
    let (_, node) = one_line("param mode (fast|slow) = slow\n", |b| {
        b.param(
            1,
            "mode",
            ParamType::Enumeration(vec![name("fast"), name("slow")]),
            None,
            Some(word("slow")),
            Vec::new(),
        )
    });
    let NodeKind::Param(param) = node.kind else {
        panic!("not a parameter");
    };
    assert_eq!(param.type_word.range, range(11, 22));
    assert_eq!(param.default.unwrap().range, range(25, 29));
    let (_, node) = one_line("param box acme.chamber\n", |b| {
        b.param(
            1,
            "box",
            ParamType::TypeName(TypeName::new("acme.chamber").unwrap()),
            None,
            None,
            Vec::new(),
        )
    });
    let NodeKind::Param(param) = node.kind else {
        panic!("not a parameter");
    };
    assert_eq!(param.type_word.range, range(10, 22));
    let (_, node) = one_line("step\n", |b| b.step(1, None, Vec::new()));
    assert_eq!((node.kind, node.range), (NodeKind::Step(None), range(0, 4)));
    let (_, node) = one_line("step A # title\n", |b| {
        b.step(1, Some("A # title"), Vec::new())
    });
    assert_eq!(node.range, range(0, 14));
}

#[test]
fn actions_calls_starts_and_argument_lines() {
    let (_, node) = one_line("main.acme.ramp rate=1V\n", |b| {
        b.action_vendor(
            1,
            "main",
            "acme",
            "ramp",
            vec![("rate", quantity("1V", 1, 0, "V"))],
            Vec::new(),
        )
    });
    let NodeKind::Action(action) = node.kind else {
        panic!("not an action");
    };
    assert_eq!(action.vendor, Some(spanned_name("acme", 5, 9)));
    assert_eq!(action.verb, spanned_name("ramp", 10, 14));
    let (_, node) = one_line("call acme.adc_read 1 ch = 2\n", |b| {
        b.call(
            1,
            "acme.adc_read",
            Some(number("1", 1, 0)),
            vec![("ch", number("2", 2, 0))],
            Vec::new(),
        )
    });
    let NodeKind::Call(call) = node.kind else {
        panic!("not a call");
    };
    assert_eq!(call.name.range, range(5, 18));
    assert_eq!(call.primary.unwrap().range, range(19, 20));
    assert_eq!(call.args[0].value.range, range(26, 27));
    let (_, node) = one_line("start uart.capture as log\n", |b| {
        b.start(1, "uart", "capture", Vec::new(), "log", Vec::new())
    });
    let NodeKind::Start(start) = node.kind else {
        panic!("not a start");
    };
    assert_eq!(start.handle, spanned_name("log", 22, 25));
    let (_, node) = one_line("id=0x18FF50E5 data=hex\"01 02\"\n", |b| {
        b.argument_line(
            1,
            vec![
                ("id", integer("0x18FF50E5", 0x18FF_50E5, Radix::Hex)),
                ("data", bytes("hex\"01 02\"", &[1, 2])),
            ],
        )
    });
    let NodeKind::ArgumentLine(args) = node.kind else {
        panic!("not an argument line");
    };
    assert_eq!(
        args,
        vec![
            Argument {
                name: spanned_name("id", 0, 2),
                value: Spanned {
                    value: ValueExpr::Integer {
                        value: 0x18FF_50E5,
                        radix: Radix::Hex
                    },
                    range: range(3, 13)
                }
            },
            Argument {
                name: spanned_name("data", 14, 18),
                value: Spanned {
                    value: ValueExpr::Bytes(vec![1, 2]),
                    range: range(19, 29)
                }
            },
        ]
    );
}

#[test]
fn loops_handles_and_imports() {
    let (_, node) = one_line("repeat $dut.var.n\n", |b| {
        b.repeat(1, dut("$dut.var.n", &["var", "n"]), Vec::new())
    });
    let NodeKind::Repeat(count) = node.kind else {
        panic!("not a repeat");
    };
    assert_eq!(count.range, range(7, 17));
    let (_, node) = one_line("in 9 V,12 V , 16 V\n", |b| {
        b.in_line(
            1,
            vec![
                quantity("9 V", 9, 0, "V"),
                quantity("12 V", 12, 0, "V"),
                quantity("16 V", 16, 0, "V"),
            ],
        )
    });
    let NodeKind::In(values) = node.kind else {
        panic!("not an in line");
    };
    let ranges: Vec<_> = values.iter().map(|value| value.range).collect();
    assert_eq!(ranges, [range(3, 6), range(7, 11), range(14, 18)]);
    let (_, node) = one_line("for each v\n", |b| {
        b.for_each(1, "v", Vec::new(), Vec::new())
    });
    assert_eq!(
        node.kind,
        NodeKind::ForEach {
            variable: spanned_name("v", 9, 10),
            values: Vec::new()
        }
    );
    let (_, node) = one_line("stop log\n", |b| b.stop(1, "log"));
    assert_eq!(node.kind, NodeKind::Stop(spanned_name("log", 5, 8)));
    let (_, node) = one_line("attach log\n", |b| b.attach(1, "log"));
    assert_eq!(node.kind, NodeKind::Attach(spanned_name("log", 7, 10)));
    let (_, node) = one_line("import 'it''s.hbt'\n", |b| {
        b.import(1, "'it''s.hbt'", "it's.hbt")
    });
    assert_eq!(
        node.kind,
        NodeKind::Import(Spanned {
            value: "it's.hbt".to_owned(),
            range: range(7, 18)
        })
    );
}

#[test]
fn judging_lines_let_and_wait_until() {
    let (_, node) = one_line("never main.output == tripped for 1 s\n", |b| {
        b.never(
            1,
            reading(&["main", "output"], Vec::new()),
            compare(CompareOp::Eq, word("tripped")),
            Some(quantity("1 s", 1, 0, "s")),
        )
    });
    let NodeKind::Never(judge) = node.kind else {
        panic!("not a never line");
    };
    assert_eq!(judge.condition.range, range(6, 28));
    assert_eq!(judge.hold.unwrap().range, range(33, 36));
    let (_, node) = one_line("always main.voltage in 11 V .. 13 V\n", |b| {
        b.always_judge(
            1,
            reading(&["main", "voltage"], Vec::new()),
            in_range(quantity("11 V", 11, 0, "V"), quantity("13 V", 13, 0, "V")),
            None,
        )
    });
    assert!(matches!(
        node.kind,
        NodeKind::Always(Judge { hold: None, .. })
    ));
    let (_, node) = one_line("let v = call acme.adc_read ch=2\n", |b| {
        b.let_line(
            1,
            "v",
            call_source("acme.adc_read", None, vec![("ch", number("2", 2, 0))]),
        )
    });
    let NodeKind::Let {
        name: let_name,
        source,
    } = node.kind
    else {
        panic!("not a let line");
    };
    assert_eq!(let_name, spanned_name("v", 4, 5));
    let Operand::Call(call) = source else {
        panic!("not a call source");
    };
    assert_eq!(call.name.range, range(13, 26));
    let (_, node) = one_line("wait until main.output == on timeout 1 s\n", |b| {
        b.wait_until(
            1,
            reading(&["main", "output"], Vec::new()),
            compare(CompareOp::Eq, word("on")),
            quantity("1 s", 1, 0, "s"),
        )
    });
    let NodeKind::WaitUntil { condition, timeout } = node.kind else {
        panic!("not wait until");
    };
    assert_eq!(
        (condition.range, timeout.range),
        (range(11, 28), range(37, 40))
    );
}

/// `condition_of`: the new left sides and tests, with ranges into the condition text.
#[test]
fn conditions_of_contract_22() {
    let reference_left = condition_of(
        "$v_fw == $v +- 100 mV",
        reference_source("$v_fw", "v_fw", None),
        compare(
            CompareOp::Eq,
            toleranced(reference("$v", "v", None), quantity("100 mV", 100, 0, "mV")),
        ),
    );
    assert_eq!(reference_left.range, range(0, 21));
    let Operand::Reference(left) = &reference_left.left else {
        panic!("not a reference");
    };
    assert_eq!(left.range, range(0, 5));
    let ConditionTest::Compare { value, .. } = &reference_left.test else {
        panic!("not a comparison");
    };
    let ValueExpr::Toleranced { center, tolerance } = &value.value else {
        panic!("not a tolerance");
    };
    assert_eq!(
        (value.range, center.range, tolerance.range),
        (range(9, 21), range(9, 11), range(15, 21))
    );
    let pattern = condition_of(
        "uart.line matches 'BOOT*'",
        reading(&["uart", "line"], Vec::new()),
        matches(raw("'BOOT*'", "BOOT*")),
    );
    assert_eq!(
        pattern.test,
        ConditionTest::Matches(Spanned {
            value: ValueExpr::Raw("BOOT*".to_owned()),
            range: range(18, 25)
        })
    );
    let alone = condition_of("frame", bare("frame"), occurs());
    assert_eq!(
        alone,
        Condition {
            range: range(0, 5),
            left: Operand::Bare(spanned_name("frame", 0, 5)),
            test: ConditionTest::Occurs,
        }
    );
}

fn spanned_name(text: &str, start: usize, end: usize) -> Spanned<hbs_schema::Name> {
    Spanned {
        value: name(text),
        range: range(start, end),
    }
}
