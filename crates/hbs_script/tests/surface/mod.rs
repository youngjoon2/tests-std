//! The traits the contract lists for each type. This module fails to compile when a listed
//! trait is taken away. The keyword list is held against design 6.2.

use std::fmt::Debug;

use hbs_schema::Spanned;
use hbs_schema::fixtures::{decimal, name};
use hbs_script::{
    Action, Argument, CompareOp, Condition, ConditionTest, Keyword, Node, NodeKind, Operand,
    Script, ScriptKind, UnsupportedKind, Uses, ValueExpr, Within,
};

use crate::support::range;

fn value<T: Clone + Debug + PartialEq + Eq>() {}
fn copied<T: Copy>() {}
fn shared_between_threads<T: Send + Sync>() {}

#[test]
fn every_type_is_a_comparable_value() {
    value::<Script>();
    value::<Node>();
    value::<NodeKind>();
    value::<UnsupportedKind>();
    value::<Keyword>();
    value::<Uses>();
    value::<Action>();
    value::<Argument>();
    value::<ValueExpr>();
    value::<Within>();
    value::<Condition>();
    value::<Operand>();
    value::<ConditionTest>();
    value::<CompareOp>();
    value::<ScriptKind>();
}

#[test]
fn the_three_plain_enumerations_are_copied() {
    copied::<Keyword>();
    copied::<CompareOp>();
    copied::<ScriptKind>();
}

#[test]
fn a_script_can_be_handed_to_another_thread() {
    shared_between_threads::<Script>();
    shared_between_threads::<Condition>();
}

/// The word design 6.2 lists for each head keyword. The match has no wildcard arm, so a
/// keyword added to the enumeration stops the compilation here.
fn design_word(keyword: Keyword) -> &'static str {
    match keyword {
        Keyword::Hbt => "hbt",
        Keyword::Uses => "uses",
        Keyword::Import => "import",
        Keyword::Group => "group",
        Keyword::Param => "param",
        Keyword::Test => "test",
        Keyword::About => "about",
        Keyword::Id => "id",
        Keyword::Tags => "tags",
        Keyword::Duts => "duts",
        Keyword::Needs => "needs",
        Keyword::On => "on",
        Keyword::Watch => "watch",
        Keyword::Setup => "setup",
        Keyword::Teardown => "teardown",
        Keyword::Step => "step",
        Keyword::Within => "within",
        Keyword::Expect => "expect",
        Keyword::Always => "always",
        Keyword::Never => "never",
        Keyword::Wait => "wait",
        Keyword::Let => "let",
        Keyword::Call => "call",
        Keyword::Start => "start",
        Keyword::Stop => "stop",
        Keyword::Attach => "attach",
        Keyword::Repeat => "repeat",
        Keyword::For => "for",
        Keyword::In => "in",
    }
}

#[test]
fn the_keywords_are_the_head_keywords_of_the_design_in_its_order() {
    // Design 6.2, the list of the keywords that start a line, word for word.
    let design = "hbt uses import group param test about id tags duts needs on watch setup \
                  teardown step within expect always never wait let call start stop attach \
                  repeat for in";
    let declared = [
        Keyword::Hbt,
        Keyword::Uses,
        Keyword::Import,
        Keyword::Group,
        Keyword::Param,
        Keyword::Test,
        Keyword::About,
        Keyword::Id,
        Keyword::Tags,
        Keyword::Duts,
        Keyword::Needs,
        Keyword::On,
        Keyword::Watch,
        Keyword::Setup,
        Keyword::Teardown,
        Keyword::Step,
        Keyword::Within,
        Keyword::Expect,
        Keyword::Always,
        Keyword::Never,
        Keyword::Wait,
        Keyword::Let,
        Keyword::Call,
        Keyword::Start,
        Keyword::Stop,
        Keyword::Attach,
        Keyword::Repeat,
        Keyword::For,
        Keyword::In,
    ];
    let words: Vec<&str> = declared
        .iter()
        .map(|keyword| design_word(*keyword))
        .collect();
    assert_eq!(words, design.split_whitespace().collect::<Vec<_>>());
    assert_eq!(declared.len(), 29);
}

#[test]
fn a_value_is_equal_only_to_the_same_form_with_the_same_content() {
    let unit = |start: usize| Spanned {
        value: "V".to_owned(),
        range: range(start, start + 1),
    };
    // A number and a quantity of the same number are two values.
    assert_ne!(
        ValueExpr::Number(decimal(12, 0)),
        ValueExpr::Quantity {
            number: decimal(12, 0),
            unit: unit(2)
        }
    );
    // The number is equal by spelling: 12 and 12.0 are two values.
    assert_ne!(
        ValueExpr::Number(decimal(12, 0)),
        ValueExpr::Number(decimal(120, 1))
    );
    // The unit carries where it stands.
    assert_ne!(
        ValueExpr::Quantity {
            number: decimal(12, 0),
            unit: unit(2)
        },
        ValueExpr::Quantity {
            number: decimal(12, 0),
            unit: unit(3)
        }
    );
    assert_ne!(ValueExpr::Word(name("on")), ValueExpr::Unsupported);
}

#[test]
fn the_three_kinds_of_a_line_that_is_not_typed_are_told_apart() {
    assert_ne!(NodeKind::Broken, NodeKind::Uninterpreted);
    assert_ne!(
        NodeKind::Unsupported(UnsupportedKind::Form),
        NodeKind::Broken
    );
    assert_ne!(
        NodeKind::Unsupported(UnsupportedKind::Keyword(Keyword::Step)),
        NodeKind::Unsupported(UnsupportedKind::Keyword(Keyword::Repeat))
    );
    assert_ne!(
        NodeKind::Unsupported(UnsupportedKind::Form),
        NodeKind::Unsupported(UnsupportedKind::ArgumentLine)
    );
    assert_ne!(
        NodeKind::Unsupported(UnsupportedKind::VendorAction),
        NodeKind::Unsupported(UnsupportedKind::Form)
    );
}
