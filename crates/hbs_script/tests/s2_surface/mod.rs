//! The surface contract 22 adds (description document, sections 16 to 26): the traits of the
//! new types, the spellings of `Keyword` and `CompareOp`, the bound `MAX_DEPTH`, the stage
//! stubs and where they stand, and the outline of the hand-built scripts.

use std::fmt::Debug;

use hbs_schema::fixtures::name;
use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity, TypeName};
use hbs_script::fixtures::{
    document_boot, document_power, document_s1_boot, document_s3_cycle, script_boot, script_pass,
    script_power, script_s1_boot, script_s3_cycle,
};
use hbs_script::{
    Block, Call, ChildPlace, CompareOp, EditOp, EditPlan, EditRefusal, FixRefusal, FormatRefusal,
    Judge, Keyword, MAX_DEPTH, OnFail, OutlineItem, OutlineKind, Param, ParamType, Radix,
    Reference, Start, Token, TokenClass, WatchMode, block_of, edit, format, outline, quick_fix,
    tokens,
};
use hbs_text::TextDocument;

use crate::support::{line_number, nodes, range};

fn value<T: Clone + Debug + PartialEq + Eq>() {}
fn copied<T: Copy>() {}
fn shared_between_threads<T: Send + Sync>() {}

#[test]
fn every_new_type_is_a_comparable_value() {
    value::<Judge>();
    value::<Call>();
    value::<Start>();
    value::<Param>();
    value::<ParamType>();
    value::<Reference>();
    value::<EditOp>();
    value::<EditPlan>();
    value::<OutlineItem>();
}

#[test]
fn the_plain_enumerations_and_small_values_are_copied() {
    copied::<OnFail>();
    copied::<WatchMode>();
    copied::<Radix>();
    copied::<ChildPlace>();
    copied::<EditRefusal>();
    copied::<FixRefusal>();
    copied::<FormatRefusal>();
    copied::<Block>();
    copied::<Token>();
    copied::<TokenClass>();
    copied::<OutlineKind>();
}

#[test]
fn the_results_can_be_handed_to_another_thread() {
    shared_between_threads::<EditPlan>();
    shared_between_threads::<Vec<Token>>();
    shared_between_threads::<Vec<OutlineItem>>();
}

/// Section 17.10: the bound of the depth, and why it is that number.
#[test]
fn the_depth_bound_is_sixteen() {
    assert_eq!(MAX_DEPTH, 16);
}

/// The spelling of each head keyword, written by hand from design 6.2.
#[test]
fn every_keyword_is_spelled_as_design_6_2_writes_it() {
    let spelled = [
        (Keyword::Hbt, "hbt"),
        (Keyword::Uses, "uses"),
        (Keyword::Import, "import"),
        (Keyword::Group, "group"),
        (Keyword::Param, "param"),
        (Keyword::Test, "test"),
        (Keyword::About, "about"),
        (Keyword::Id, "id"),
        (Keyword::Tags, "tags"),
        (Keyword::Duts, "duts"),
        (Keyword::Needs, "needs"),
        (Keyword::On, "on"),
        (Keyword::Watch, "watch"),
        (Keyword::Setup, "setup"),
        (Keyword::Teardown, "teardown"),
        (Keyword::Step, "step"),
        (Keyword::Within, "within"),
        (Keyword::Expect, "expect"),
        (Keyword::Always, "always"),
        (Keyword::Never, "never"),
        (Keyword::Wait, "wait"),
        (Keyword::Let, "let"),
        (Keyword::Call, "call"),
        (Keyword::Start, "start"),
        (Keyword::Stop, "stop"),
        (Keyword::Attach, "attach"),
        (Keyword::Repeat, "repeat"),
        (Keyword::For, "for"),
        (Keyword::In, "in"),
    ];
    for (keyword, word) in spelled {
        assert_eq!(keyword.as_str(), word, "{keyword:?}");
    }
}

/// The spelling of each operator, written by hand from design 6.4.
#[test]
fn every_operator_is_spelled_as_design_6_4_writes_it() {
    let spelled = [
        (CompareOp::Eq, "=="),
        (CompareOp::Ne, "!="),
        (CompareOp::Lt, "<"),
        (CompareOp::Le, "<="),
        (CompareOp::Gt, ">"),
        (CompareOp::Ge, ">="),
    ];
    for (op, text) in spelled {
        assert_eq!(op.as_str(), text, "{op:?}");
    }
}

fn a_diagnostic() -> Diagnostic {
    Diagnostic {
        severity: Severity::Warning,
        layer: Layer::Structure,
        kind: DiagnosticKind("window-not-attached"),
        range: range(0, 6),
        message: String::new(),
        data: DiagnosticData::None,
    }
}

/// Plan C-1: the four functions with a refusal answer the stage stub for every input, here
/// a scenario with its script.
#[test]
fn the_edit_functions_answer_the_stage_stub() {
    let document = document_s1_boot();
    let script = script_s1_boot();
    let line = script.nodes[0].line;
    assert_eq!(
        block_of(&document, &script, line),
        Err(EditRefusal::NotInThisStage)
    );
    let ops = [
        EditOp::ReplaceToken {
            range: range(0, 4),
            text: "uses".to_owned(),
        },
        EditOp::AddArgument {
            line,
            name: name("x"),
            value: "1".to_owned(),
        },
        EditOp::InsertChild {
            parent: line,
            at: ChildPlace::Last,
            text: "main.on".to_owned(),
        },
        EditOp::InsertUses {
            type_name: TypeName::new("supply").unwrap(),
            role: name("aux"),
        },
        EditOp::RemoveBlock { node: line },
        EditOp::MoveBlock {
            node: line,
            parent: None,
            before: None,
        },
    ];
    for op in &ops {
        assert_eq!(
            edit(&document, &script, op),
            Err(EditRefusal::NotInThisStage),
            "{op:?}"
        );
    }
    assert_eq!(
        quick_fix(&document, &script, &a_diagnostic()),
        Err(FixRefusal::NotInThisStage)
    );
    assert_eq!(
        format(&document, &script),
        Err(FormatRefusal::NotInThisStage)
    );
}

/// `tokens` has no error channel, so its stub is in the value: one token of class
/// `NotInThisStage` over the range of each node line, in line order.
#[test]
fn tokens_answers_one_stub_token_per_node_line() {
    let document = document_s3_cycle();
    let script = script_s3_cycle();
    let found = tokens(&document, &script);
    let expected: Vec<Token> = nodes(&script)
        .into_iter()
        .map(|node| Token {
            range: node.range,
            class: TokenClass::NotInThisStage,
        })
        .collect();
    assert_eq!(found, expected);
    for pair in found.windows(2) {
        assert!(pair[0].range.end <= pair[1].range.start);
    }
}

/// `NotInThisStage` stands only in the module of the edit functions and in the token class
/// (section 26): the other source files of the crate do not name it.
#[test]
fn the_stage_stub_stands_only_where_the_document_says() {
    const MARKER: &str = "NotInThisStage";
    let without = [
        ("lib.rs", include_str!("../../src/lib.rs")),
        ("node.rs", include_str!("../../src/node.rs")),
        ("condition.rs", include_str!("../../src/condition.rs")),
        ("kind.rs", include_str!("../../src/kind.rs")),
        ("parse.rs", include_str!("../../src/parse.rs")),
        ("scan.rs", include_str!("../../src/scan.rs")),
        ("value.rs", include_str!("../../src/value.rs")),
        ("fixtures/mod.rs", include_str!("../../src/fixtures/mod.rs")),
        (
            "fixtures/builder.rs",
            include_str!("../../src/fixtures/builder.rs"),
        ),
        (
            "fixtures/corpus.rs",
            include_str!("../../src/fixtures/corpus.rs"),
        ),
        (
            "fixtures/stage2.rs",
            include_str!("../../src/fixtures/stage2.rs"),
        ),
    ];
    for (file, text) in without {
        assert!(!text.contains(MARKER), "{file}");
    }
    let edit_module = include_str!("../../src/edit.rs");
    let view_module = include_str!("../../src/view.rs");
    for refusal in [
        "EditRefusal::NotInThisStage",
        "FixRefusal::NotInThisStage",
        "FormatRefusal::NotInThisStage",
    ] {
        assert!(edit_module.contains(refusal), "{refusal}");
    }
    assert!(view_module.contains("TokenClass::NotInThisStage"));
}

fn outline_rows(
    document: &TextDocument,
    items: &[OutlineItem],
) -> Vec<(usize, OutlineKind, Option<String>, u32)> {
    let script_lines = |item: &OutlineItem| {
        document
            .line(item.line)
            .map(|line| line.number)
            .unwrap_or_else(|| panic!("{item:?} is not a line of the document"))
    };
    items
        .iter()
        .map(|item| {
            (
                script_lines(item),
                item.kind,
                item.title.clone(),
                item.depth,
            )
        })
        .collect()
}

fn titled(text: &str) -> Option<String> {
    Some(text.to_owned())
}

/// Section 26: the outline lists tests, steps, sections and groups in line order, with the
/// depth counted in outline entries; a `for each` between a test and its step adds none.
#[test]
fn the_outline_of_the_scenarios_and_the_example() {
    let document = document_s1_boot();
    assert_eq!(
        outline_rows(&document, &outline(&script_s1_boot())),
        [
            (6, OutlineKind::Test, titled("Power-on boot check"), 0),
            (10, OutlineKind::Step, titled("Apply power"), 1),
            (14, OutlineKind::Step, titled("Ignition on, DUT boots"), 1),
            (20, OutlineKind::Teardown, None, 1),
        ]
    );
    let document = document_s3_cycle();
    assert_eq!(
        outline_rows(&document, &outline(&script_s3_cycle())),
        [
            (4, OutlineKind::Group, titled("power_cycle"), 0),
            (12, OutlineKind::Test, titled("Power-cycle regression"), 0),
            (17, OutlineKind::Setup, None, 1),
            (
                23,
                OutlineKind::Step,
                titled("Power cycle and bus recovery"),
                1
            ),
            (28, OutlineKind::Teardown, None, 1),
        ]
    );
    let document = document_boot();
    assert_eq!(
        outline_rows(&document, &outline(&script_boot())),
        [
            (7, OutlineKind::Setup, None, 0),
            (12, OutlineKind::Teardown, None, 0),
            (17, OutlineKind::Test, titled("Boot banner and current"), 0),
            (21, OutlineKind::Step, titled("Start the target"), 1),
            (28, OutlineKind::Test, titled("Marker in RAM"), 0),
        ]
    );
    let document = document_power();
    assert_eq!(
        outline_rows(&document, &outline(&script_power())),
        [(1, OutlineKind::Group, titled("power_up"), 0)]
    );
}

/// A step without a title has none in the outline; the outline of a stage-1 script holds its
/// test and sections.
#[test]
fn the_outline_of_a_step_without_title_and_of_a_stage_one_script() {
    let script = script_pass();
    let document = hbs_script::fixtures::document_pass();
    let rows: Vec<(usize, OutlineKind, u32)> = outline(&script)
        .iter()
        .map(|item| {
            let node_line = nodes(&script)
                .into_iter()
                .find(|node| node.line == item.line)
                .map(|node| line_number(&document, node))
                .unwrap();
            (node_line, item.kind, item.depth)
        })
        .collect();
    assert_eq!(
        rows,
        [
            (3, OutlineKind::Test, 0),
            (5, OutlineKind::Setup, 1),
            (13, OutlineKind::Teardown, 1)
        ]
    );
    let document = hbs_text::fixtures::document_lf("test t\n  step\n    main.on\n");
    let b = hbs_script::fixtures::ScriptBuilder::new("untitled", &document);
    let test = b.test(
        1,
        "t",
        vec![b.step(
            2,
            None,
            vec![b.action(3, "main", "on", Vec::new(), Vec::new())],
        )],
    );
    let script = b.finish(vec![test], Some(2));
    let items = outline(&script);
    assert_eq!(items.len(), 2);
    assert_eq!(
        (items[1].kind, items[1].title.clone(), items[1].depth),
        (OutlineKind::Step, None, 1)
    );
}
