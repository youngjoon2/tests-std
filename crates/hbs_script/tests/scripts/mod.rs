//! The hand-built scripts of the corpus files: each names every line of its document, its
//! nesting is the indentation of the file, its ranges hold the tokens as written, and its
//! numbers are the numbers of the text. The offsets of `pass.hbt` and of the token `20V` of
//! `limit_static.hbt` are counted by hand, because the fixtures of the later contracts cite
//! them.

use hbs_schema::fixtures::{decimal, name};
use hbs_schema::{Name, Spanned};
use hbs_script::fixtures::{
    document_comments_and_blanks, document_fail_current, document_fail_teardown,
    document_foreign_setpoint, document_hangul_title, document_limit_static,
    document_no_final_newline, document_no_verdict, document_nothing, document_pass,
    document_peer_faults, document_primary_value, script_comments_and_blanks, script_fail_current,
    script_fail_teardown, script_foreign_setpoint, script_hangul_title, script_limit_static,
    script_no_final_newline, script_no_verdict, script_nothing, script_pass, script_peer_faults,
    script_primary_value,
};
use hbs_script::{
    Action, Argument, CompareOp, Condition, ConditionTest, Judge, Node, NodeKind, Operand, Script,
    ValueExpr,
};
use hbs_text::{Position, TextDocument};

use crate::support::{
    line_number, lines_with_a_node, nodes, range, spell, tokens, unheld, values, written,
};

fn all() -> Vec<(&'static str, TextDocument, Script)> {
    vec![
        ("pass", document_pass(), script_pass()),
        (
            "fail_current",
            document_fail_current(),
            script_fail_current(),
        ),
        (
            "fail_teardown",
            document_fail_teardown(),
            script_fail_teardown(),
        ),
        (
            "limit_static",
            document_limit_static(),
            script_limit_static(),
        ),
        (
            "foreign_setpoint",
            document_foreign_setpoint(),
            script_foreign_setpoint(),
        ),
        ("nothing", document_nothing(), script_nothing()),
        ("no_verdict", document_no_verdict(), script_no_verdict()),
        ("peer_faults", document_peer_faults(), script_peer_faults()),
        (
            "no_final_newline",
            document_no_final_newline(),
            script_no_final_newline(),
        ),
        (
            "hangul_title",
            document_hangul_title(),
            script_hangul_title(),
        ),
        (
            "comments_and_blanks",
            document_comments_and_blanks(),
            script_comments_and_blanks(),
        ),
        (
            "primary_value",
            document_primary_value(),
            script_primary_value(),
        ),
    ]
}

fn label(kind: &NodeKind) -> &'static str {
    match kind {
        NodeKind::Version(_) => "version",
        NodeKind::Uses(_) => "uses",
        NodeKind::Test(_) => "test",
        NodeKind::About(_) => "about",
        NodeKind::Setup => "setup",
        NodeKind::Teardown => "teardown",
        NodeKind::Action(_) => "action",
        NodeKind::Within(_) => "within",
        NodeKind::Expect(_) => "expect",
        NodeKind::Always(_) => "always",
        NodeKind::Wait(_) => "wait",
        NodeKind::Unsupported(_) => "unsupported",
        NodeKind::Broken => "broken",
        NodeKind::Uninterpreted => "uninterpreted",
        other => panic!("a kind this test does not know: {other:?}"),
    }
}

/// Line number, depth and kind of every node, parents before children.
fn outline(document: &TextDocument, script: &Script) -> Vec<(usize, usize, &'static str)> {
    fn walk(
        document: &TextDocument,
        nodes: &[Node],
        depth: usize,
        into: &mut Vec<(usize, usize, &'static str)>,
    ) {
        for node in nodes {
            into.push((line_number(document, node), depth, label(&node.kind)));
            walk(document, &node.children, depth + 1, into);
        }
    }
    let mut all = Vec::new();
    walk(document, &script.nodes, 0, &mut all);
    all
}

#[test]
fn every_script_names_every_line_of_its_document_once_and_in_line_order() {
    for (id, document, script) in all() {
        let built: Vec<usize> = nodes(&script)
            .into_iter()
            .map(|node| line_number(&document, node))
            .collect();
        assert_eq!(built, lines_with_a_node(&document), "{id}");
    }
}

#[test]
fn no_script_of_a_file_inside_the_subset_has_a_diagnostic() {
    for (id, _, script) in all() {
        assert!(script.diagnostics.is_empty(), "{id}");
    }
}

#[test]
fn the_unit_is_two_spaces_where_a_line_is_indented() {
    for (id, _, script) in all() {
        let expected = if id == "nothing" { None } else { Some(2) };
        assert_eq!(script.indent_unit, expected, "{id}");
    }
}

/// The nesting was declared by hand; the indentation is in the file. In these files every
/// level is two spaces.
#[test]
fn the_depth_of_a_node_is_the_indentation_of_its_line() {
    for (id, document, script) in all() {
        for ((number, depth, _), node) in
            outline(&document, &script).into_iter().zip(nodes(&script))
        {
            let line = &document.lines()[number - 1];
            assert_eq!(
                node.range.start - line.content.start,
                2 * depth,
                "{id}:{number}"
            );
            let indentation = written(&document, range(line.content.start, node.range.start));
            assert!(
                indentation.bytes().all(|byte| byte == b' '),
                "{id}:{number}"
            );
        }
    }
}

/// `Node::range`: the line without indentation, trailing comment and line ending. What is
/// left of the line after it is nothing, or spaces and a comment.
#[test]
fn a_node_range_ends_with_the_last_token_of_its_line() {
    for (id, document, script) in all() {
        for node in nodes(&script) {
            let number = line_number(&document, node);
            let line = &document.lines()[number - 1];
            assert!(node.range.start < node.range.end, "{id}:{number}");
            assert!(node.range.end <= line.content.end, "{id}:{number}");
            let text = written(&document, node.range);
            assert_eq!(text.trim_matches(' '), text, "{id}:{number}");
            let after = written(&document, range(node.range.end, line.content.end));
            let comment = after.trim_start_matches(' ');
            assert!(
                after.is_empty() || (comment.starts_with('#') && comment.len() < after.len()),
                "{id}:{number}: `{after}`"
            );
        }
    }
}

#[test]
fn token_ranges_lie_in_their_node_in_order_and_hold_no_space_at_their_ends() {
    for (id, document, script) in all() {
        for node in nodes(&script) {
            let number = line_number(&document, node);
            let mut end_of_previous = node.range.start;
            for token in tokens(node) {
                assert!(token.start >= end_of_previous, "{id}:{number}: {token:?}");
                assert!(token.start < token.end, "{id}:{number}: {token:?}");
                assert!(token.end <= node.range.end, "{id}:{number}: {token:?}");
                let text = written(&document, token);
                assert_eq!(text.trim_matches(' '), text, "{id}:{number}");
                end_of_previous = token.end;
            }
        }
    }
}

/// A fixture gives a number as mantissa and scale. The text gives its spelling.
#[test]
fn the_numbers_units_and_words_are_those_of_the_text() {
    for (id, document, script) in all() {
        for node in nodes(&script) {
            let number = line_number(&document, node);
            for value in values(node) {
                let text = written(&document, value.range);
                match &value.value {
                    ValueExpr::Number(decimal) => {
                        assert_eq!(text, spell(decimal.mantissa(), decimal.scale()));
                    }
                    ValueExpr::Quantity {
                        number: decimal,
                        unit,
                    } => {
                        assert_eq!(written(&document, unit.range), unit.value);
                        assert_eq!(unit.range.end, value.range.end, "{id}:{number}");
                        let before_unit =
                            written(&document, range(value.range.start, unit.range.start));
                        let spelled = spell(decimal.mantissa(), decimal.scale());
                        assert!(
                            before_unit == spelled || before_unit == format!("{spelled} "),
                            "{id}:{number}: `{text}` is not {spelled} with a unit"
                        );
                    }
                    ValueExpr::Word(word) => assert_eq!(text, word.as_str(), "{id}:{number}"),
                    other => panic!("{id}:{number}: a value the fixtures do not build: {other:?}"),
                }
            }
        }
    }
}

#[test]
fn names_are_the_names_written_in_the_text() {
    fn check(document: &TextDocument, name: &Spanned<Name>) {
        assert_eq!(written(document, name.range), name.value.as_str());
    }
    for (_, document, script) in all() {
        for node in nodes(&script) {
            match &node.kind {
                NodeKind::Uses(uses) => {
                    assert_eq!(
                        written(&document, uses.type_name.range),
                        uses.type_name.value.as_str()
                    );
                    check(&document, &uses.role);
                    uses.needs.iter().for_each(|group| check(&document, group));
                }
                NodeKind::Action(action) => {
                    check(&document, &action.role);
                    check(&document, &action.verb);
                    for argument in &action.args {
                        check(&document, &argument.name);
                    }
                }
                NodeKind::Expect(judge) | NodeKind::Always(judge) => match &judge.condition.left {
                    Operand::Reading {
                        role,
                        reading,
                        field,
                        ..
                    } => {
                        check(&document, role);
                        check(&document, reading);
                        field.iter().for_each(|field| check(&document, field));
                    }
                    Operand::Bare(name) => check(&document, name),
                    other => panic!("an operand the fixtures do not build: {other:?}"),
                },
                NodeKind::Test(text) | NodeKind::About(text) => {
                    assert_eq!(written(&document, text.range), text.value);
                }
                _ => {}
            }
        }
    }
}

// The outlines below are written by hand from the corpus files: line, depth, kind.

#[test]
fn the_outline_of_pass_and_of_fail_current() {
    let expected = [
        (1, 0, "uses"),
        (3, 0, "test"),
        (4, 1, "about"),
        (5, 1, "setup"),
        (6, 2, "action"),
        (7, 1, "action"),
        (8, 2, "within"),
        (9, 3, "expect"),
        (10, 3, "always"),
        (11, 1, "wait"),
        (12, 1, "expect"),
        (13, 1, "teardown"),
        (14, 2, "action"),
    ];
    assert_eq!(outline(&document_pass(), &script_pass()), expected);
    assert_eq!(
        outline(&document_fail_current(), &script_fail_current()),
        expected
    );
}

#[test]
fn the_outline_of_fail_teardown() {
    let expected = [
        (1, 0, "uses"),
        (3, 0, "test"),
        (4, 1, "setup"),
        (5, 2, "action"),
        (6, 1, "action"),
        (7, 2, "within"),
        (8, 3, "always"),
        (9, 1, "teardown"),
        (10, 2, "action"),
        (12, 0, "test"),
        (13, 1, "about"),
        (14, 1, "setup"),
        (15, 2, "action"),
        (16, 1, "action"),
        (17, 2, "within"),
        (18, 3, "expect"),
        (19, 3, "always"),
        (20, 1, "wait"),
        (21, 1, "expect"),
        (22, 1, "teardown"),
        (23, 2, "action"),
    ];
    assert_eq!(
        outline(&document_fail_teardown(), &script_fail_teardown()),
        expected
    );
}

#[test]
fn the_outlines_of_the_short_scenario_files() {
    assert_eq!(
        outline(&document_limit_static(), &script_limit_static()),
        [
            (1, 0, "uses"),
            (3, 0, "test"),
            (4, 1, "setup"),
            (5, 2, "action")
        ]
    );
    assert_eq!(
        outline(&document_foreign_setpoint(), &script_foreign_setpoint()),
        [
            (1, 0, "uses"),
            (3, 0, "test"),
            (4, 1, "action"),
            (5, 1, "teardown"),
            (6, 2, "expect"),
            (7, 2, "action"),
        ]
    );
    assert_eq!(
        outline(&document_nothing(), &script_nothing()),
        [(1, 0, "uses")]
    );
    assert_eq!(
        outline(&document_no_verdict(), &script_no_verdict()),
        [
            (1, 0, "uses"),
            (3, 0, "test"),
            (4, 1, "setup"),
            (5, 2, "action"),
            (6, 1, "action"),
            (7, 1, "wait"),
            (8, 1, "teardown"),
            (9, 2, "action"),
        ]
    );
}

#[test]
fn the_outline_of_peer_faults() {
    let expected = [
        (1, 0, "uses"),
        (3, 0, "test"),
        (4, 1, "setup"),
        (5, 2, "action"),
        (6, 1, "action"),
        (8, 0, "test"),
        (9, 1, "action"),
        (11, 0, "test"),
        (12, 1, "action"),
        (14, 0, "test"),
        (15, 1, "action"),
        (17, 0, "test"),
        (18, 1, "action"),
        (20, 0, "test"),
        (21, 1, "action"),
        (23, 0, "test"),
        (24, 1, "action"),
        (26, 0, "test"),
        (27, 1, "expect"),
        (29, 0, "test"),
        (30, 1, "expect"),
        (32, 0, "test"),
        (33, 1, "expect"),
    ];
    assert_eq!(
        outline(&document_peer_faults(), &script_peer_faults()),
        expected
    );
}

#[test]
fn the_outlines_of_the_lf_byte_cases_and_of_primary_value() {
    assert_eq!(
        outline(&document_no_final_newline(), &script_no_final_newline()),
        [
            (1, 0, "uses"),
            (3, 0, "test"),
            (4, 1, "action"),
            (5, 1, "wait"),
            (6, 1, "teardown"),
            (7, 2, "action"),
        ]
    );
    assert_eq!(
        outline(&document_hangul_title(), &script_hangul_title()),
        [
            (1, 0, "uses"),
            (3, 0, "test"),
            (4, 1, "about"),
            (5, 1, "action"),
            (6, 1, "expect"),
            (7, 1, "teardown"),
            (8, 2, "action"),
        ]
    );
    assert_eq!(
        outline(
            &document_comments_and_blanks(),
            &script_comments_and_blanks()
        ),
        [
            (2, 0, "uses"),
            (5, 0, "test"),
            (6, 1, "about"),
            (9, 1, "action"),
            (11, 2, "within"),
            (13, 3, "expect"),
            (15, 1, "teardown"),
            (16, 2, "action"),
        ]
    );
    assert_eq!(
        outline(&document_primary_value(), &script_primary_value()),
        [
            (1, 0, "uses"),
            (3, 0, "test"),
            (4, 1, "action"),
            (5, 1, "action"),
            (6, 1, "action"),
        ]
    );
}

/// Every token of `pass.hbt`, line by line, written by hand.
#[test]
fn the_tokens_of_pass() {
    let expected: [(usize, &[&str]); 13] = [
        (1, &["supply", "main"]),
        (3, &["Power on draws nominal current"]),
        (4, &["전원을 넣으면 1초 안에 소비 전류가 범위에 들어온다"]),
        (5, &[]),
        (6, &["main", "set", "voltage", "12V", "limit", "2A"]),
        (7, &["main", "on"]),
        (8, &["1 s"]),
        (9, &["main", "current", "0.1 A", "0.5 A"]),
        (10, &["main", "voltage", "11 V", "13 V"]),
        (11, &["100 ms"]),
        (12, &["main", "output", "==", "on"]),
        (13, &[]),
        (14, &["main", "off"]),
    ];
    let document = document_pass();
    let script = script_pass();
    let built: Vec<(usize, Vec<&str>)> = nodes(&script)
        .into_iter()
        .map(|node| {
            let texts = tokens(node)
                .into_iter()
                .map(|token| written(&document, token))
                .collect();
            (line_number(&document, node), texts)
        })
        .collect();
    let expected: Vec<(usize, Vec<&str>)> = expected
        .iter()
        .map(|(number, texts)| (*number, texts.to_vec()))
        .collect();
    assert_eq!(built, expected);
}

/// Byte offsets of `pass.hbt`, counted by hand. Line 1 is 17 bytes with its line feed, line 2
/// is 1, line 3 is 36, line 4 is 80 (2 + `about ` 6 + 21 syllables of 3 bytes + `1` + 7
/// spaces + 1), line 5 is 8. So line 6 starts at byte 142.
#[test]
fn the_action_of_line_six_of_pass_byte_by_byte() {
    let document = document_pass();
    let script = script_pass();
    let spanned = |text: &str, start: usize, end: usize| Spanned {
        value: name(text),
        range: range(start, end),
    };
    let quantity = |mantissa: i128, unit: &str, start: usize, end: usize| Spanned {
        value: ValueExpr::Quantity {
            number: decimal(mantissa, 0),
            unit: Spanned {
                value: unit.to_owned(),
                range: range(end - 1, end),
            },
        },
        range: range(start, end),
    };
    // `    main.set voltage=12V limit=2A`: four spaces from 142, `main` 146..150, `set`
    // 151..154, `voltage` 155..162, `12V` 163..166, `limit` 167..172, `2A` 173..175.
    let expected = Node {
        line: document.lines()[5].id,
        range: range(146, 175),
        kind: NodeKind::Action(Action {
            role: spanned("main", 146, 150),
            vendor: None,
            verb: spanned("set", 151, 154),
            primary: None,
            args: vec![
                Argument {
                    name: spanned("voltage", 155, 162),
                    value: quantity(12, "V", 163, 166),
                },
                Argument {
                    name: spanned("limit", 167, 172),
                    value: quantity(2, "A", 173, 175),
                },
            ],
        }),
        children: Vec::new(),
    };
    let setup = &script.nodes[1].children[1];
    assert_eq!(setup.kind, NodeKind::Setup);
    assert_eq!(setup.range, range(136, 141));
    assert_eq!(setup.children, [expected]);
}

/// Line 9 of `pass.hbt` starts at byte 201 (line 6 is 34 bytes, line 7 is 10, line 8 is 15)
/// and line 12 at byte 301 (line 9 is 44, line 10 is 42, line 11 is 14).
#[test]
fn the_conditions_of_pass_byte_by_byte() {
    let script = script_pass();
    let test = &script.nodes[1];
    let amps = |mantissa: i128, start: usize| Spanned {
        value: ValueExpr::Quantity {
            number: decimal(mantissa, 1),
            unit: Spanned {
                value: "A".to_owned(),
                range: range(start + 4, start + 5),
            },
        },
        range: range(start, start + 5),
    };
    // `      expect main.current in 0.1 A .. 0.5 A`: `expect` 207..213, `main` 214..218,
    // `current` 219..226, `in` 227..229, `0.1 A` 230..235, `..` 236..238, `0.5 A` 239..244.
    let window = &test.children[2].children[0];
    assert_eq!(window.range, range(190, 200));
    let expect = &window.children[0];
    assert_eq!(expect.range, range(207, 244));
    assert_eq!(
        expect.kind,
        NodeKind::Expect(unheld(Condition {
            range: range(214, 244),
            left: Operand::Reading {
                role: Spanned {
                    value: name("main"),
                    range: range(214, 218),
                },
                reading: Spanned {
                    value: name("current"),
                    range: range(219, 226),
                },
                field: None,
                args: Vec::new(),
            },
            test: ConditionTest::InRange {
                low: amps(1, 230),
                high: amps(5, 239),
            },
        }))
    );
    // `  expect main.output == on`: `expect` 303..309, `main` 310..314, `output` 315..321,
    // `==` 322..324, `on` 325..327.
    let check = &test.children[4];
    assert_eq!(check.range, range(303, 327));
    assert_eq!(
        check.kind,
        NodeKind::Expect(unheld(Condition {
            range: range(310, 327),
            left: Operand::Reading {
                role: Spanned {
                    value: name("main"),
                    range: range(310, 314),
                },
                reading: Spanned {
                    value: name("output"),
                    range: range(315, 321),
                },
                field: None,
                args: Vec::new(),
            },
            test: ConditionTest::Compare {
                op: Spanned {
                    value: CompareOp::Eq,
                    range: range(322, 324),
                },
                value: Spanned {
                    value: ValueExpr::Word(name("on")),
                    range: range(325, 327),
                },
            },
        }))
    );
}

#[test]
fn the_title_and_the_description_of_pass_run_to_the_end_of_their_lines() {
    let script = script_pass();
    let test = &script.nodes[1];
    // Line 3 is bytes 18..53: `test ` and 30 bytes of title.
    assert_eq!(test.range, range(18, 53));
    let NodeKind::Test(title) = &test.kind else {
        panic!("line 3 is not a test: {test:?}");
    };
    assert_eq!(title.range, range(23, 53));
    assert_eq!(title.value, "Power on draws nominal current");
    // Line 4 is bytes 54..133: two spaces, `about `, and 71 bytes of text.
    let about = &test.children[0];
    assert_eq!(about.range, range(56, 133));
    let NodeKind::About(text) = &about.kind else {
        panic!("line 4 is not a description: {about:?}");
    };
    assert_eq!(text.range, range(62, 133));
}

/// The plan reports `limit-exceeded` on this token, and the record of `limit_static` cites
/// its line, column and range. Line 3 of the file is 48 bytes with its line feed and line 4
/// is 8, so line 5 starts at byte 74: four spaces, `main.set` 78..86, `voltage` 87..94,
/// `20V` 95..98.
#[test]
fn the_token_of_limit_static_that_exceeds_the_rail() {
    let document = document_limit_static();
    let script = script_limit_static();
    let action = &script.nodes[1].children[0].children[0];
    let NodeKind::Action(action) = &action.kind else {
        panic!("line 5 is not an action: {action:?}");
    };
    let voltage = &action.args[0];
    assert_eq!(voltage.name.value, name("voltage"));
    assert_eq!(voltage.value.range, range(95, 98));
    assert_eq!(written(&document, voltage.value.range), "20V");
    assert_eq!(
        document.position(95),
        Some(Position {
            line: 5,
            column: 22
        })
    );
    assert_eq!(
        voltage.value.value,
        ValueExpr::Quantity {
            number: decimal(20, 0),
            unit: Spanned {
                value: "V".to_owned(),
                range: range(97, 98),
            },
        }
    );
}

#[test]
fn a_trailing_comment_is_outside_the_node_and_a_mark_in_a_title_is_inside() {
    let document = document_comments_and_blanks();
    let script = script_comments_and_blanks();
    let text_of_line = |number: usize| {
        let node = nodes(&script)
            .into_iter()
            .find(|node| line_number(&document, node) == number)
            .unwrap();
        written(&document, node.range)
    };
    assert_eq!(text_of_line(2), "uses supply main");
    assert_eq!(text_of_line(9), "main.on");
    assert_eq!(text_of_line(11), "within 1 s");
    assert_eq!(text_of_line(13), "expect main.current < 0.5 A");
    assert_eq!(
        text_of_line(5),
        "test Comments and blank lines # in a title the mark is a letter"
    );
    assert_eq!(text_of_line(6), "about first line # also a letter here");
}

#[test]
fn the_last_node_of_no_final_newline_ends_at_the_end_of_the_document() {
    let document = document_no_final_newline();
    let script = script_no_final_newline();
    let all = nodes(&script);
    let last = all.last().unwrap();
    assert_eq!(last.range, range(80, 88));
    assert_eq!(last.range.end, document.as_bytes().len());
}

/// Line 3 of `hangul_title.hbt` is bytes 18..59: `test ` and 36 bytes of title (eleven
/// syllables and three spaces). Its line feed is byte 59, so line 4 starts at 60.
#[test]
fn the_ranges_after_a_hangul_title_are_byte_ranges() {
    let script = script_hangul_title();
    let test = &script.nodes[1];
    let NodeKind::Test(title) = &test.kind else {
        panic!("line 3 is not a test: {test:?}");
    };
    assert_eq!(title.range, range(23, 59));
    // Line 4 is 53 bytes with its line feed and line 5 is 10, so line 6 starts at byte 123:
    // `  expect main.output != off` has `main` at 132..136, `output` at 137..143, `!=` at
    // 144..146 and `off` at 147..150.
    let NodeKind::Expect(Judge { condition, .. }) = &test.children[2].kind else {
        panic!("line 6 is not an expect line: {:?}", test.children[2]);
    };
    let ConditionTest::Compare { op, value } = &condition.test else {
        panic!("line 6 does not compare: {condition:?}");
    };
    assert_eq!(condition.range, range(132, 150));
    assert_eq!(op.value, CompareOp::Ne);
    assert_eq!(op.range, range(144, 146));
    assert_eq!(value.range, range(147, 150));
}

#[test]
fn the_unnamed_leading_values_of_primary_value() {
    let document = document_primary_value();
    let script = script_primary_value();
    let actions: Vec<&Action> = script.nodes[1]
        .children
        .iter()
        .map(|node| match &node.kind {
            NodeKind::Action(action) => action,
            other => panic!("not an action: {other:?}"),
        })
        .collect();
    let primary = |index: usize| actions[index].primary.as_ref().unwrap();
    // Line 4, `  main.set 12V limit=2A`, starts at byte 45: `12V` is 56..59.
    assert_eq!(primary(0).range, range(56, 59));
    // Line 5, `  main.set 12 V limit = 2 A`, starts at byte 69: `12 V` is 80..84, and the
    // value of the named argument is `2 A`, after ` = `.
    assert_eq!(primary(1).range, range(80, 84));
    assert_eq!(written(&document, actions[1].args[0].value.range), "2 A");
    assert_eq!(actions[1].args[0].value.range, range(93, 96));
    // The two spellings are the same number and unit, at other places.
    let number_of = |value: &ValueExpr| match value {
        ValueExpr::Quantity { number, unit } => (*number, unit.value.clone()),
        other => panic!("not a quantity: {other:?}"),
    };
    assert_eq!(number_of(&primary(0).value), number_of(&primary(1).value));
    // Line 6, `  main.on fast`: a word.
    assert_eq!(primary(2).value, ValueExpr::Word(name("fast")));
    assert!(actions[2].args.is_empty());
}
