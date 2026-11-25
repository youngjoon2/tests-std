//! The start test of a new project: the chosen roles only, with what their types declare.
//!
//! For each role whose type declares a safe state the role reaches (a fixed `safe = { verb,
//! confirm }`, or the role's position, or the type's default position, that sends a verb), the
//! test sends that verb and then checks the state's `confirm` condition on the role: the verb and
//! the reading are the type's, the condition is the type's text with the role in front. Nothing
//! is read from a name's meaning. A role whose position sends nothing, or whose type has no safe
//! state, is not called and has no `uses` line.

use crate::new_project::{NEW_PROJECT_TEST_TITLE, NewProjectRole};
use hbs_catalog::{Registry, SafeLookup, SafeState};
use hbs_script::{Condition, ConditionTest, Operand, Radix, ValueExpr};

/// The start test's text and the number of its verdict lines.
pub(crate) struct StartTest {
    pub(crate) text: String,
    pub(crate) lines: usize,
}

/// The start test of `roles`, over the types `registry` declares.
pub(crate) fn compose(registry: &Registry, roles: &[NewProjectRole]) -> StartTest {
    let mut uses = String::new();
    let mut body = String::new();
    let mut lines = 0;
    for role in roles {
        let Some(kind) = registry.type_by_id(&role.kind) else {
            continue;
        };
        let SafeLookup::Reach(state) = kind.safe_for(role.safe.as_ref()) else {
            continue;
        };
        let Some(confirm) = confirm_text(role.name.as_str(), state) else {
            continue;
        };
        uses.push_str(&format!(
            "uses {} {}\n",
            role.kind.name.as_str(),
            role.name.as_str()
        ));
        body.push_str(&format!(
            "  {}.{}\n  expect {confirm}\n",
            role.name.as_str(),
            state.verb.as_str()
        ));
        lines += 1;
    }
    StartTest {
        text: format!("{uses}\ntest {NEW_PROJECT_TEST_TITLE}\n{body}"),
        lines,
    }
}

/// The safe state's condition read on the role: `<role>.<reading> <test>`. The catalog keeps a
/// `confirm` whose left side is a bare reading of the type and whose test is a comparison or a
/// range over plain values (`hbs_catalog`'s confirm form); another form is not written.
fn confirm_text(role: &str, state: &SafeState) -> Option<String> {
    let Condition { left, test, .. } = &state.confirm;
    let Operand::Bare(reading) = left else {
        return None;
    };
    let test = match test {
        ConditionTest::Compare { op, value } => {
            format!("{} {}", op.value.as_str(), value_text(&value.value)?)
        }
        ConditionTest::InRange { low, high } => format!(
            "in {} .. {}",
            value_text(&low.value)?,
            value_text(&high.value)?
        ),
        _ => return None,
    };
    Some(format!("{role}.{} {test}", reading.value.as_str()))
}

/// A plain value in the standard notation of design 6.3: a quantity spaced, an integer in its
/// base, a text quoted with its escapes, bytes as `hex"…"`.
fn value_text(value: &ValueExpr) -> Option<String> {
    Some(match value {
        ValueExpr::Number(number) => number.to_string(),
        ValueExpr::Quantity { number, unit } => format!("{number} {}", unit.value),
        ValueExpr::Word(word) => word.as_str().to_owned(),
        ValueExpr::Integer {
            value,
            radix: Radix::Hex,
        } => format!("0x{value:X}"),
        ValueExpr::Integer {
            value,
            radix: Radix::Binary,
        } => format!("0b{value:b}"),
        ValueExpr::Text(text) => {
            let mut written = String::from("\"");
            for character in text.chars() {
                match character {
                    '"' => written.push_str("\\\""),
                    '\\' => written.push_str("\\\\"),
                    '\n' => written.push_str("\\n"),
                    '\r' => written.push_str("\\r"),
                    '\t' => written.push_str("\\t"),
                    control if control < ' ' || control == '\u{7f}' => {
                        written.push_str(&format!("\\x{:02X}", u32::from(control)));
                    }
                    other => written.push(other),
                }
            }
            written.push('"');
            written
        }
        ValueExpr::Bytes(bytes) => format!(
            "hex\"{}\"",
            bytes
                .iter()
                .map(|b| format!("{b:02X}"))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        _ => return None,
    })
}
