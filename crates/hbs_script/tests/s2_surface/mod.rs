//! The surface contract 22 adds (description document, sections 16 to 26): the traits of the
//! new types, the spellings of `Keyword` and `CompareOp`, the bound `MAX_DEPTH`, that the
//! markers of the subset are gone, the outline of the hand-built scripts, and the token classes
//! (the submodule `tokens`). The submodules `edits`, `fixes` and `standard` hold the ownership
//! of comment lines and the structure edits (sections 22 and 23), the quick fixes (24) and the
//! standard form (25). That the stage stub is gone (section 16.2) is the stage-end gate's check
//! over every `.rs` file (`tools/README.md`), not a test here.

pub mod edits;
pub mod fixes;
pub mod standard;
pub mod tokens;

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
        // FX-ASK2: the person lines' keywords are head keywords as the others are.
        (Keyword::Ask, "ask"),
        (Keyword::Operator, "operator"),
    ];
    for (keyword, word) in spelled {
        assert_eq!(keyword.as_str(), word, "{keyword:?}");
    }
    // The planner's pair names the same two words.
    for (person, keyword) in [
        (hbs_script::PersonKeyword::Ask, Keyword::Ask),
        (hbs_script::PersonKeyword::Operator, Keyword::Operator),
    ] {
        assert_eq!(person.keyword(), keyword);
        assert_eq!(keyword.person(), Some(person));
        assert_eq!(person.as_str(), keyword.as_str());
    }
    assert_eq!(Keyword::In.person(), None);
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

/// The edit functions answer with their bodies (sections 22 to 25), here on a scenario with
/// its script: the block of the test is its line and its subtree, an edit is planned, a
/// finding without a fix and a finding of another document are told apart, and the scenario
/// is in the standard form already. The submodules `edits`, `fixes` and `standard` hold the
/// rules one by one.
#[test]
fn the_edit_functions_answer_with_their_bodies() {
    let document = document_s1_boot();
    let script = script_s1_boot();
    let test = &script.nodes[3];
    assert_eq!(line_number(&document, test), 6);
    let block = block_of(&document, &script, test.line).unwrap();
    assert_eq!(block.first, test.line);
    assert_eq!(block.last, document.lines()[21].id);
    let plan = edit(
        &document,
        &script,
        &EditOp::InsertUses {
            type_name: TypeName::new("supply").unwrap(),
            role: name("aux"),
        },
    )
    .unwrap();
    assert_eq!(plan.patches.len(), 1);
    assert_eq!(
        plan.patches[0].text,
        "uses supply aux
"
    );
    assert_eq!(format(&document, &script), Ok(Vec::new()));
    let foreign = Diagnostic {
        translation: None,
        severity: Severity::Warning,
        layer: Layer::Structure,
        kind: DiagnosticKind("window-not-attached"),
        range: range(0, 6),
        message: String::new(),
        data: DiagnosticData::None,
    };
    assert_eq!(
        quick_fix(&document, &script, &foreign),
        Err(FixRefusal::NotOfThisDocument)
    );
}

/// Section 16.3: the markers of the subset of contract 15 are gone from the crate, and so is
/// the finding they answered with. `Unsupported` stands in three of the four markers. The
/// fourth, the variant of `ScriptKind`, has the name of the gate's subset marker, which the
/// stage-end gate refuses in every `.rs` file of this crate (`tools/policy/names.json`), so it
/// is not written here and that gate looks for it.
/// Catches: `NodeKind::Unsupported`, `UnsupportedKind` or `ValueExpr::Unsupported` back in a
/// module, or the kind `not-supported-yet` spelled again.
#[test]
fn the_markers_of_the_subset_are_gone() {
    let sources = [
        include_str!("../../src/lib.rs"),
        include_str!("../../src/node.rs"),
        include_str!("../../src/condition.rs"),
        include_str!("../../src/form.rs"),
        include_str!("../../src/kind.rs"),
        include_str!("../../src/parse.rs"),
        include_str!("../../src/scan.rs"),
        include_str!("../../src/value.rs"),
        include_str!("../../src/view.rs"),
        include_str!("../../src/edit.rs"),
        include_str!("../../src/fix.rs"),
        include_str!("../../src/lines.rs"),
        include_str!("../../src/standard.rs"),
    ];
    for marker in ["Unsupported", "not-supported-yet"] {
        for source in sources {
            assert!(!source.contains(marker), "{marker}");
        }
    }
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
