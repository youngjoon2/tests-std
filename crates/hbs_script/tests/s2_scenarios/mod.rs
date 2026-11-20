//! The scenario texts of contract 29 and the test and command files of the demo project of
//! contract 30 (S2-C plan 1.2, 1.3 and 7.1 row g; `docs/interfaces/hbs_record.md` 16 and
//! `docs/interfaces/demo-pack.md`): their bytes, the digest file of the four scenario texts,
//! the hand-built scripts, and the forms each file must hold for the scenario it serves.
//!
//! The hand-built scripts were written from the grammar, not from the parser. Since the parser
//! of the whole grammar is merged (S2-N4a, S2-N4b), S2-C3 row j1 holds
//! `parse(&document_<id>()) == script_<id>()` for the seven files (row g's request 2, S2-C
//! decisions 23). That the SHA-256 of each file is its listed digest is `hbs_files`' test, and
//! the digests of the demo files are lines of `demo.txt`, which this crate does not see.

use hbs_schema::Digest;
use hbs_script::fixtures::{
    TEXT_DEMO_FAN, TEXT_DEMO_FAN_LIMIT, TEXT_DEMO_SPIN_UP, TEXT_DIGESTS_SCENARIOS, TEXT_PAIR_A,
    TEXT_PAIR_B, TEXT_STREAM_FAULTS, TEXT_SUITE, digest_pair_a, digest_pair_b,
    digest_stream_faults, digest_suite, document_demo_fan, document_demo_fan_limit,
    document_demo_spin_up, document_pair_a, document_pair_b, document_stream_faults,
    document_suite, script_demo_fan, script_demo_fan_limit, script_demo_spin_up, script_pair_a,
    script_pair_b, script_stream_faults, script_suite,
};
use hbs_script::{
    CompareOp, ConditionTest, Node, NodeKind, OnFail, Operand, ParamType, Script, WatchMode, parse,
};
use hbs_text::TextDocument;

use crate::support::{line_number, lines, lines_with_a_node, nodes, written};

/// Each file: id, text, path from the root of the repository, byte length and line count
/// (counted with `wc -lc` after the files were written).
const FILES: [(&str, &str, &str, usize, usize); 7] = [
    (
        "suite",
        TEXT_SUITE,
        "fixtures/s2/example/tests/suite.hbt",
        1487,
        53,
    ),
    (
        "stream_faults",
        TEXT_STREAM_FAULTS,
        "fixtures/s2/example/tests/stream_faults.hbt",
        1086,
        44,
    ),
    (
        "pair_a",
        TEXT_PAIR_A,
        "fixtures/s2/example/tests/pair_a.hbt",
        250,
        13,
    ),
    (
        "pair_b",
        TEXT_PAIR_B,
        "fixtures/s2/example/tests/pair_b.hbt",
        448,
        18,
    ),
    (
        "demo_fan",
        TEXT_DEMO_FAN,
        "fixtures/s2/demo/tests/fan.hbt",
        617,
        26,
    ),
    (
        "demo_fan_limit",
        TEXT_DEMO_FAN_LIMIT,
        "fixtures/s2/demo/tests/fan_limit.hbt",
        184,
        5,
    ),
    (
        "demo_spin_up",
        TEXT_DEMO_SPIN_UP,
        "fixtures/s2/demo/.hbstudio/packs/demo/commands/fan.hbt",
        178,
        6,
    ),
];

fn all() -> Vec<(&'static str, TextDocument, Script)> {
    vec![
        ("suite", document_suite(), script_suite()),
        (
            "stream_faults",
            document_stream_faults(),
            script_stream_faults(),
        ),
        ("pair_a", document_pair_a(), script_pair_a()),
        ("pair_b", document_pair_b(), script_pair_b()),
        ("demo_fan", document_demo_fan(), script_demo_fan()),
        (
            "demo_fan_limit",
            document_demo_fan_limit(),
            script_demo_fan_limit(),
        ),
        (
            "demo_spin_up",
            document_demo_spin_up(),
            script_demo_spin_up(),
        ),
    ]
}

/// The corpus rules of `hbs_script.md` 27.1: LF, no byte order mark, no tab, one final line
/// feed, no trailing space, indentation in units of two spaces; the lengths as counted.
#[test]
fn every_file_is_lf_text_without_byte_order_mark_with_one_final_line_feed() {
    for (id, text, _, length, count) in FILES {
        assert!(!text.starts_with('\u{feff}'), "{id}: byte order mark");
        assert!(!text.contains('\r'), "{id}: carriage return");
        assert!(!text.contains('\t'), "{id}: tab");
        assert!(text.ends_with('\n') && !text.ends_with("\n\n"), "{id}");
        assert_eq!(text.len(), length, "{id}");
        assert_eq!(lines(text).len(), count, "{id}");
        for (line, number) in lines(text).into_iter().zip(1..) {
            assert!(!line.ends_with(' '), "{id} line {number}: trailing space");
            let indentation = line.len() - line.trim_start_matches(' ').len();
            assert_eq!(indentation % 2, 0, "{id} line {number}");
        }
    }
}

/// `scenarios.txt`: the version line, then one line per scenario text in the order of
/// [`FILES`]: `sha256:<64 hex>`, two spaces, the path from the root of the repository.
#[test]
fn the_scenario_digest_file_lists_the_four_texts_with_the_digest_fixtures() {
    assert!(TEXT_DIGESTS_SCENARIOS.ends_with('\n') && !TEXT_DIGESTS_SCENARIOS.contains('\r'));
    let listed = lines(TEXT_DIGESTS_SCENARIOS);
    assert_eq!(listed[0], "hbs-digests 1");
    let fixtures: [Digest; 4] = [
        digest_suite(),
        digest_stream_faults(),
        digest_pair_a(),
        digest_pair_b(),
    ];
    assert_eq!(listed.len(), 1 + fixtures.len());
    for (line, ((id, _, path, _, _), fixture)) in listed[1..].iter().zip(FILES.iter().zip(fixtures))
    {
        assert_eq!(*line, format!("{}  {path}", fixture.as_str()), "{id}");
    }
}

/// The builder's `finish` already refuses a script that leaves a line out; this holds it for
/// the seven files once more, with no diagnostic and the unit of two spaces, and every node
/// range is its line without indentation and trailing comment.
#[test]
fn every_script_names_every_node_line_once_and_ranges_its_code() {
    for (id, document, script) in all() {
        let named: Vec<usize> = nodes(&script)
            .into_iter()
            .map(|node| line_number(&document, node))
            .collect();
        assert_eq!(named, lines_with_a_node(&document), "{id}");
        assert!(script.diagnostics.is_empty(), "{id}");
        assert_eq!(script.indent_unit, Some(2), "{id}");
        for node in nodes(&script) {
            let line = document.line(node.line).unwrap();
            let content = written(&document, line.content);
            let indentation = content.len() - content.trim_start_matches(' ').len();
            assert_eq!(node.range.start, line.content.start + indentation, "{id}");
            let rest = &content[node.range.end - line.content.start..];
            assert!(
                rest.is_empty() || rest.trim_start_matches(' ').starts_with('#'),
                "{id}: `{rest}`"
            );
        }
    }
}

/// S2-C3 row j1 (row g's request 2): the parser of the whole grammar gives each of the seven
/// files its hand-built script, diagnostics and indentation unit included. A node of a script
/// fixture with another kind, value, range or line, a dropped or extra node, or a parser that
/// reads one of these forms differently fails here.
#[test]
fn the_parser_gives_every_file_its_hand_built_script() {
    for (id, document, script) in all() {
        assert_eq!(parse(&document), script, "{id}");
    }
}

/// The code of a node as written.
fn code<'d>(document: &'d TextDocument, node: &Node) -> &'d str {
    written(document, node.range)
}

/// The tests of a script, with their titles.
fn tests<'s>(document: &TextDocument, script: &'s Script) -> Vec<(String, &'s Node)> {
    script
        .nodes
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Test(title) => Some((written(document, title.range).to_owned(), node)),
            _ => None,
        })
        .collect()
}

/// Every node below `node`, parents before children.
fn below(node: &Node) -> Vec<&Node> {
    fn collect<'n>(nodes: &'n [Node], into: &mut Vec<&'n Node>) {
        for node in nodes {
            into.push(node);
            collect(&node.children, into);
        }
    }
    let mut all = Vec::new();
    collect(&node.children, &mut all);
    all
}

fn file_scope(script: &Script) -> (bool, bool) {
    let has = |wanted: fn(&NodeKind) -> bool| script.nodes.iter().any(|node| wanted(&node.kind));
    (
        has(|kind| matches!(kind, NodeKind::Setup)),
        has(|kind| matches!(kind, NodeKind::Teardown)),
    )
}

/// S2-C plan 1.3, `suite`: file setup and teardown, three tests, `watch never` (with the
/// violation of 16.2 of the record document), `let` in and out of a window, `never`, `within
/// D .. T`, `full`, two windows on one action, a block window, `wait until` met and timed out,
/// `on fail continue`, `repeat`, a test skipped by `duts`, and a holding the engine releases:
/// the first test closes `ign` and nothing in it opens it again.
#[test]
fn the_suite_holds_every_form_the_plan_names() {
    let document = document_suite();
    let script = script_suite();
    assert_eq!(file_scope(&script), (true, true));
    let tests = tests(&document, &script);
    let titles: Vec<&str> = tests.iter().map(|(title, _)| title.as_str()).collect();
    assert_eq!(
        titles,
        ["Boot windows", "Ignition glitch", "Second profile only"]
    );
    let (_, boot) = &tests[0];
    // A `let` out of a window (a child of the test) and one in a window.
    assert!(
        boot.children
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Let { .. }))
    );
    let windows: Vec<&Node> = below(boot)
        .into_iter()
        .filter(|node| matches!(node.kind, NodeKind::Within(_)))
        .collect();
    assert!(windows.iter().any(|window| {
        window
            .children
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Let { .. }))
    }));
    // Two windows under `ign.close`; the second is delayed, `full`, and holds `never`.
    let close = boot
        .children
        .iter()
        .find(|node| code(&document, node) == "ign.close")
        .unwrap();
    assert_eq!(close.children.len(), 2);
    let NodeKind::Within(delayed) = &close.children[1].kind else {
        panic!("the second child of ign.close is no window");
    };
    assert!(delayed.delay.is_some() && delayed.full.is_some());
    assert!(
        close.children[1]
            .children
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Never(_)))
    );
    // A block window: a child of the test whose previous sibling is no action.
    let at = boot
        .children
        .iter()
        .position(|node| matches!(node.kind, NodeKind::Within(_)))
        .unwrap();
    assert!(matches!(
        boot.children[at - 1].kind,
        NodeKind::WaitUntil { .. }
    ));
    assert!(
        boot.children
            .iter()
            .any(|node| matches!(node.kind, NodeKind::Repeat(_)))
    );
    // The holding: `ign.close` and no `ign.open`, no teardown.
    let codes: Vec<&str> = below(boot)
        .into_iter()
        .map(|node| code(&document, node))
        .collect();
    assert!(!codes.contains(&"ign.open") && !codes.contains(&"teardown"));
    // The second test: `on fail continue`, `watch never`, a `wait until` that cannot be met,
    // then the step whose `ign.close` reboots the board.
    let (_, glitch) = &tests[1];
    let heads: Vec<&NodeKind> = glitch.children.iter().map(|node| &node.kind).collect();
    assert!(heads.iter().any(|kind| matches!(
        kind,
        NodeKind::OnFail(what) if what.value == OnFail::Continue
    )));
    assert!(heads.iter().any(|kind| matches!(
        kind,
        NodeKind::Watch { mode, .. } if mode.value == WatchMode::Never
    )));
    let waits_until = nodes(&script)
        .into_iter()
        .filter(|node| matches!(node.kind, NodeKind::WaitUntil { .. }))
        .count();
    assert_eq!(waits_until, 2);
    // The third test is for `ecu_b` only.
    let (_, skipped) = &tests[2];
    assert!(
        skipped
            .children
            .iter()
            .any(|node| code(&document, node) == "duts ecu_b")
    );
}

/// `stream_faults`: one test under `on fail continue`, one step per fault of annex C 1 in the
/// order the replay peer gives them, each with one action and one window under it.
#[test]
fn the_stream_faults_test_has_one_step_per_fault() {
    let document = document_stream_faults();
    let script = script_stream_faults();
    let tests = tests(&document, &script);
    assert_eq!(tests.len(), 1);
    let (_, test) = &tests[0];
    assert!(
        test.children
            .iter()
            .any(|node| code(&document, node) == "on fail continue")
    );
    let steps: Vec<&Node> = test
        .children
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Step(_)))
        .collect();
    let titles: Vec<&str> = steps
        .iter()
        .map(|step| {
            let NodeKind::Step(Some(title)) = &step.kind else {
                panic!("a step without a title");
            };
            written(&document, title.range)
        })
        .collect();
    assert_eq!(
        titles,
        [
            "Item before the barrier",
            "Gap in the sequence",
            "Foreign clock and items not understood",
            "Subscribe refused",
            "Mark refused",
            "Matching item of a weak origin",
            "Event without credit",
        ]
    );
    for step in steps {
        assert_eq!(step.children.len(), 1);
        assert!(matches!(step.children[0].kind, NodeKind::Action(_)));
        assert_eq!(step.children[0].children.len(), 1);
        assert!(matches!(
            step.children[0].children[0].kind,
            NodeKind::Within(_)
        ));
    }
}

/// `pair`: two files, each with a file setup and teardown; the tag `pair` selects the test of
/// the first file and the first test of the second, and leaves out the other one.
#[test]
fn the_two_files_of_pair_have_file_scopes_and_one_test_the_tag_leaves_out() {
    let tagged = |document: &TextDocument, script: &Script| -> Vec<(String, String)> {
        tests(document, script)
            .into_iter()
            .map(|(title, test)| {
                let tags = test
                    .children
                    .iter()
                    .map(|node| code(document, node))
                    .find(|line| line.starts_with("tags "))
                    .unwrap_or_else(|| panic!("{title}: no tags line"));
                (title, tags.to_owned())
            })
            .collect()
    };
    let (a, b) = (script_pair_a(), script_pair_b());
    assert_eq!(file_scope(&a), (true, true));
    assert_eq!(file_scope(&b), (true, true));
    assert_eq!(
        tagged(&document_pair_a(), &a),
        [("Supply on".to_owned(), "tags pair".to_owned())]
    );
    assert_eq!(
        tagged(&document_pair_b(), &b),
        [
            ("Ignition still open".to_owned(), "tags pair".to_owned()),
            ("Console open".to_owned(), "tags manual".to_owned()),
        ]
    );
}

/// `demo_fan` (contract 30): a std role beside a pack role whose type is a qualified name, the
/// pack group called twice by its qualified name with a window under each call, and a
/// teardown that stops the fan in each test.
#[test]
fn the_demo_test_calls_the_pack_group_on_a_pack_role() {
    let document = document_demo_fan();
    let script = script_demo_fan();
    let uses: Vec<&str> = script
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Uses(_)))
        .map(|node| code(&document, node))
        .collect();
    assert_eq!(uses, ["uses supply main", "uses demo.fan cooler"]);
    assert_eq!(file_scope(&script), (true, true));
    for (title, test) in tests(&document, &script) {
        let call = test
            .children
            .iter()
            .find(|node| matches!(node.kind, NodeKind::Call(_)))
            .unwrap_or_else(|| panic!("{title}: no call"));
        let NodeKind::Call(called) = &call.kind else {
            unreachable!()
        };
        assert_eq!(called.name.value.as_str(), "demo.spin_up", "{title}");
        assert!(matches!(call.children[0].kind, NodeKind::Within(_)));
        let teardown = test
            .children
            .iter()
            .find(|node| matches!(node.kind, NodeKind::Teardown))
            .unwrap_or_else(|| panic!("{title}: no teardown"));
        let stops: Vec<&str> = teardown
            .children
            .iter()
            .map(|node| code(&document, node))
            .collect();
        assert_eq!(stops, ["cooler.stop"], "{title}");
    }
    // `demo_fan_limit`: one action, nothing else under the test but its `about`.
    let document = document_demo_fan_limit();
    let script = script_demo_fan_limit();
    let (_, test) = &tests(&document, &script)[0];
    let lines: Vec<&str> = test
        .children
        .iter()
        .map(|node| code(&document, node))
        .collect();
    assert_eq!(lines[1], "cooler.set_speed speed=3500rpm");
    assert_eq!(lines.len(), 2);
}

/// `demo_fan` passes the static check without the warning `needs-hold` (design 6.9, S2-C
/// annex A 1.2: an `expect` in a window that compares a level by a range or an order without
/// `for`). This crate does not see the registry, so the levels of `demo.fan` are named here as
/// `demo-pack.md` 3.3 declares them (`speed`, `state`; `alarm` is an event). The range check of
/// the first test is such a line, so the rule is not held vacuously.
#[test]
fn every_window_expect_of_the_demo_that_compares_a_level_by_range_or_order_holds() {
    let levels = ["speed", "state"];
    let document = document_demo_fan();
    let script = script_demo_fan();
    let mut held: Vec<&str> = Vec::new();
    for window in nodes(&script)
        .into_iter()
        .filter(|node| matches!(node.kind, NodeKind::Within(_)))
    {
        for line in &window.children {
            let NodeKind::Expect(judge) = &line.kind else {
                continue;
            };
            let Operand::Reading { role, reading, .. } = &judge.condition.left else {
                continue;
            };
            let on_a_level =
                role.value.as_str() == "cooler" && levels.contains(&reading.value.as_str());
            let by_range_or_order = match &judge.condition.test {
                ConditionTest::InRange { .. } => true,
                ConditionTest::Compare { op, .. } => {
                    !matches!(op.value, CompareOp::Eq | CompareOp::Ne)
                }
                _ => false,
            };
            if on_a_level && by_range_or_order {
                assert!(
                    judge.hold.is_some(),
                    "`{}` has no `for`",
                    code(&document, line)
                );
                held.push(code(&document, line));
            }
        }
    }
    assert_eq!(
        held,
        ["expect cooler.speed in 1100 rpm .. 1300 rpm for 200 ms"]
    );
}

/// The pack's command file: one group `spin_up` whose two parameters are typed with qualified
/// names (the pack type and the pack dimension), the second with a range and a default.
#[test]
fn the_pack_group_types_its_parameters_with_qualified_names() {
    let script = script_demo_spin_up();
    assert_eq!(script.nodes.len(), 1);
    let params: Vec<(&str, &str, bool, bool)> = script.nodes[0]
        .children
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Param(param) => {
                let ParamType::TypeName(type_name) = &param.type_word.value else {
                    panic!("{:?} is not typed with a qualified name", param.name);
                };
                Some((
                    param.name.value.as_str(),
                    type_name.as_str(),
                    param.range.is_some(),
                    param.default.is_some(),
                ))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        params,
        [
            ("fan", "demo.fan", false, false),
            ("speed", "demo.rotation", true, true),
        ]
    );
}
