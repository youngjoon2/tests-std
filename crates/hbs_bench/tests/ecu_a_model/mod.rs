//! The simulation model of the example project (contract 24, `hbs_bench.md` 5.1 and 5.3): the
//! file against design 14 (after its two comment lines it is the design's block, byte for
//! byte), its bytes, the model fixture against the text (every condition, delay and effect, and
//! every range), the profile that names the file, and the digest file against the digest
//! fixture. That the digest is the SHA-256 of the bytes is `hbs_files`' test.
//!
//! What the decoder gives for the file is the test of `decode_files` (5.2). The fixture is also
//! held against the text itself here, so a decoder that agreed with a wrong fixture would not
//! pass.

use hbs_bench::fixtures::{
    TEXT_DIGESTS_MODEL, TEXT_DUT_ECU_A, TEXT_SIM_ECU_A, digest_sim_ecu_a, dut_ecu_a, sim_ecu_a,
};
use hbs_bench::{Rule, RuleEffect};
use hbs_schema::{Name, Spanned};
use hbs_script::{CompareOp, Condition, ConditionTest, Operand, ValueExpr};
use hbs_text::ByteRange;

use crate::support::{at, spell};

/// Design 14, embedded: the model is its fifth TOML block (`tests/example` lists the blocks).
const DESIGN_14: &str = include_str!("../../../../docs/design/14-example.md");

fn design_block(n: usize) -> String {
    let mut blocks = DESIGN_14.split("```toml\n").skip(1);
    let Some(block) = blocks.nth(n) else {
        panic!("design 14 has no TOML block {n}");
    };
    let Some((text, _)) = block.split_once("```") else {
        panic!("TOML block {n} of design 14 is not closed");
    };
    text.to_owned()
}

/// Two comment lines, then the block of design 14 byte for byte: the version field
/// `schema = 1`, an empty line, and the rules; the first rule is the one the design's first test
/// relies on, and every later rule follows an empty line, with or without a comment line.
#[test]
fn after_its_two_comment_lines_the_file_is_the_model_of_design_14_byte_for_byte() {
    let model = design_block(4);
    let mut comments = TEXT_SIM_ECU_A.splitn(3, '\n');
    let (Some(first_comment), Some(second_comment), Some(body)) =
        (comments.next(), comments.next(), comments.next())
    else {
        panic!("the file has no two comment lines");
    };
    assert!(first_comment.starts_with("# ") && second_comment.starts_with("# "));
    assert_eq!(
        body, model,
        "the file after its comment lines is not the design's block"
    );
    let Some(first) = TEXT_SIM_ECU_A.find("[[rule]]") else {
        panic!("no rule");
    };
    let (head, rest) = TEXT_SIM_ECU_A.split_at(first);
    let head_lines: Vec<&str> = head.lines().collect();
    assert_eq!(head_lines.len(), 4, "{head}");
    assert_eq!(head_lines[2], "schema = 1");
    assert_eq!(head_lines[3], "");
    assert!(rest.starts_with("[[rule]]\nwhen  = [\"main.output == on\""));
    for block in rest.split("\n\n").skip(1) {
        let mut lines = block.lines();
        let Some(mut first_line) = lines.next() else {
            panic!("an empty block");
        };
        if first_line.starts_with("# ") {
            first_line = lines.next().unwrap_or("");
        }
        assert_eq!(first_line, "[[rule]]", "{block}");
    }
}

/// LF only, no byte order mark, one line feed at the end, no tab, no space at a line end; ASCII
/// outside the comment lines.
#[test]
fn the_file_is_lf_text_with_ascii_rules() {
    let bytes = TEXT_SIM_ECU_A.as_bytes();
    assert!(!bytes.starts_with(b"\xEF\xBB\xBF"));
    assert!(!bytes.contains(&b'\r'));
    assert!(!bytes.contains(&b'\t'));
    assert!(bytes.ends_with(b"\n") && !bytes.ends_with(b"\n\n"));
    for line in TEXT_SIM_ECU_A.lines() {
        assert!(!line.ends_with(' '), "{line:?}");
        if !line.starts_with("# ") {
            assert!(line.is_ascii(), "{line:?}");
        }
    }
    assert_eq!(TEXT_SIM_ECU_A.lines().count(), 50);
    assert_eq!(bytes.len(), 2123);
}

/// The rules of the text, in order: the lines of each `[[rule]]` block that are not comments,
/// with the byte offset of each line in the file.
fn rule_blocks() -> Vec<Vec<(usize, &'static str)>> {
    let mut blocks: Vec<Vec<(usize, &'static str)>> = Vec::new();
    let mut offset = 0;
    for line in TEXT_SIM_ECU_A.split_inclusive('\n') {
        let text = line.trim_end_matches('\n');
        if text == "[[rule]]" {
            blocks.push(Vec::new());
        } else if !text.is_empty()
            && !text.starts_with("# ")
            && let Some(block) = blocks.last_mut()
        {
            block.push((offset, text));
        }
        offset += line.len();
    }
    blocks
}

/// The quoted strings of a line, without their quotes, in order, with the byte range of each
/// (quotes included) in the file. A string is between two `"` or between two `'`.
fn strings(offset: usize, line: &str) -> Vec<(String, ByteRange)> {
    let mut found = Vec::new();
    let mut open: Option<(char, usize)> = None;
    for (at, character) in line.char_indices() {
        match open {
            None if character == '"' || character == '\'' => open = Some((character, at)),
            Some((quote, start)) if character == quote => {
                found.push((
                    line[start + 1..at].to_owned(),
                    ByteRange {
                        start: offset + start,
                        end: offset + at + 1,
                    },
                ));
                open = None;
            }
            _ => {}
        }
    }
    found
}

/// The line of a block that starts with `key`, padded to six characters and ` = `.
fn line_of<'a>(block: &[(usize, &'a str)], key: &str) -> Option<(usize, &'a str)> {
    let start = format!("{key:<6}= ");
    block
        .iter()
        .find(|(_, text)| text.starts_with(&start))
        .copied()
}

/// A condition of the fixture against its string: its ranges cover its own pieces of the
/// string, and the pieces are the role, the reading, `==` or `>=` and the value the fixture
/// holds.
fn condition_is(condition: &Condition, written: &str) {
    assert_eq!(
        condition.range,
        ByteRange {
            start: 0,
            end: written.len()
        }
    );
    let named = |name: &Spanned<Name>| assert_eq!(at(written, name.range), name.value.as_str());
    let Operand::Reading {
        role,
        reading,
        field,
        args,
    } = &condition.left
    else {
        panic!("not a reading: {written}");
    };
    named(role);
    named(reading);
    assert!(field.is_none() && args.is_empty(), "{written}");
    let ConditionTest::Compare { op, value } = &condition.test else {
        panic!("not a comparison: {written}");
    };
    let spelled = match op.value {
        CompareOp::Eq => "==",
        CompareOp::Ge => ">=",
        other => panic!("not in this model: {other:?}"),
    };
    assert_eq!(at(written, op.range), spelled);
    let value_text = at(written, value.range);
    match &value.value {
        ValueExpr::Word(word) => assert_eq!(value_text, word.as_str()),
        ValueExpr::Quantity { number, unit } => {
            assert_eq!(value_text, "9 V");
            assert_eq!((number.mantissa(), number.scale()), (9, 0));
            assert_eq!(unit.value, "V");
            assert_eq!(at(written, unit.range), "V");
        }
        other => panic!("not in this model: {other:?}"),
    }
    let expected = format!(
        "{}.{} {spelled} {value_text}",
        role.value.as_str(),
        reading.value.as_str()
    );
    assert_eq!(written, expected);
}

/// A text of an effect: the fixture's text is the string at its range, without the quotes,
/// and that string is the one the file writes after `key = ` on this line.
fn text_is(text: &Spanned<String>, line: (usize, &str), key: &str) {
    let (offset, written) = line;
    let found = strings(offset, written);
    let Some((value, range)) = found
        .iter()
        .find(|(_, range)| *range == text.range)
        .cloned()
    else {
        panic!("{:?} is not a string of `{written}`", text.range);
    };
    assert_eq!(value, text.value);
    let before = &TEXT_SIM_ECU_A[..range.start];
    assert!(before.ends_with(&format!("{key} = ")), "{key}: {before:?}");
}

/// Each effect of a rule against its line: `draw`, `emit` and `put` in the order of their
/// lines.
fn effects_are(rule: &Rule, block: &[(usize, &str)]) {
    let effect_lines: Vec<(usize, &str)> = block
        .iter()
        .filter(|(_, text)| {
            text.starts_with("draw ") || text.starts_with("emit ") || text.starts_with("put ")
        })
        .copied()
        .collect();
    assert_eq!(rule.effects.len(), effect_lines.len());
    for (effect, line) in rule.effects.iter().zip(effect_lines) {
        let role_is = |role: &Name| {
            assert!(
                line.1
                    .contains(&format!("{{ role = \"{}\",", role.as_str())),
                "{line:?}"
            );
        };
        match effect {
            RuleEffect::Draw { role, input, value } => {
                assert!(line.1.starts_with("draw "));
                role_is(role);
                assert!(
                    line.1
                        .contains(&format!("{} = \"{}\" }}", input.as_str(), spell(value)))
                );
            }
            RuleEffect::Emit {
                role,
                reading,
                fields,
            } => {
                assert!(line.1.starts_with("emit "));
                role_is(role);
                for (field, text) in fields {
                    match field {
                        None => text_is(text, line, reading.as_str()),
                        Some(field) => {
                            assert!(line.1.contains(&format!("{} = {{ ", reading.as_str())));
                            text_is(text, line, field.as_str());
                        }
                    }
                }
            }
            RuleEffect::Put {
                role,
                table,
                key,
                value,
            } => {
                assert!(line.1.starts_with("put "));
                role_is(role);
                assert!(line.1.contains(&format!("table = \"{}\",", table.as_str())));
                text_is(key, line, "key");
                text_is(value, line, "value");
            }
            other => panic!("not in this model: {other:?}"),
        }
    }
}

/// The delay as the file writes it: a whole number of `ms` or `s`.
fn nanos_of(written: &str) -> u64 {
    let Some((number, unit)) = written.split_once(' ') else {
        panic!("not a delay: {written}");
    };
    let number: u64 = number
        .parse()
        .unwrap_or_else(|_| panic!("not a whole number: {written}"));
    match unit {
        "ms" => number * 1_000_000,
        "s" => number * 1_000_000_000,
        other => panic!("not a unit of this model: {other}"),
    }
}

/// The fixture says what the text says: eight rules in file order, no start state; each rule's
/// conditions are the strings of its `when` line, its delay is its `after`, its effects are its
/// `draw`, `emit` and `put` lines with every text at its range. A fixture rule out of order, a
/// range one off, or a text that is not the file's fails here.
#[test]
fn the_model_fixture_is_what_the_text_says() {
    let model = sim_ecu_a();
    assert!(model.initial.is_empty());
    let blocks = rule_blocks();
    assert_eq!(model.rules.len(), 8);
    assert_eq!(blocks.len(), 8);
    for (index, (rule, block)) in model.rules.iter().zip(&blocks).enumerate() {
        let Some((offset, when)) = line_of(block, "when") else {
            panic!("rule {index} has no `when`");
        };
        let written: Vec<String> = strings(offset, when)
            .into_iter()
            .map(|(text, _)| text)
            .collect();
        assert_eq!(rule.when.len(), written.len(), "rule {index}");
        for (condition, text) in rule.when.iter().zip(&written) {
            condition_is(condition, text);
        }
        let Some((offset, after)) = line_of(block, "after") else {
            panic!("rule {index} has no `after`");
        };
        let delay = strings(offset, after);
        assert_eq!(delay.len(), 1);
        assert_eq!(rule.after.0, nanos_of(&delay[0].0), "rule {index}");
        effects_are(rule, block);
    }
}

/// What the scenarios need from the model, as the fixture holds it (`hbs_bench.md` 5.3): the
/// design's rule and the rule without a debugger differ only in the debugger's state, and both
/// give the banner of `ecu_a`'s `[var]` and draw 250 mA. The identity value is the next test.
#[test]
fn the_rules_hold_what_the_scenarios_need() {
    let rules = sim_ecu_a().rules;
    for rule in &rules[..2] {
        let [
            RuleEffect::Emit {
                role,
                reading,
                fields,
            },
            RuleEffect::Draw { input, value, .. },
        ] = rule.effects.as_slice()
        else {
            panic!("not a banner and a draw: {:?}", rule.effects);
        };
        assert_eq!((role.as_str(), reading.as_str()), ("uart", "line"));
        assert_eq!(fields.len(), 1);
        assert_eq!(
            (&fields[0].0, fields[0].1.value.as_str()),
            (&None, "BOOT OK")
        );
        assert_eq!(
            (input.as_str(), spell(value).as_str()),
            ("current", "250 mA")
        );
    }
    assert_eq!(rules[0].when[..3], rules[1].when[..3]);
    assert_eq!(rules[0].after, rules[1].after);
    assert!(TEXT_SIM_ECU_A.contains("probe.state == running\"]"));
    assert!(TEXT_SIM_ECU_A.contains("probe.state == disconnected\"]"));

    let profile = dut_ecu_a();
    let banner = profile
        .vars
        .iter()
        .find(|var| var.name.as_str() == "boot_banner")
        .map(|var| &var.value);
    assert_eq!(
        banner,
        Some(&hbs_bench::VarValue::Text("BOOT OK".to_owned()))
    );
}

/// A hexadecimal text with `0x`, as the model's `put` and the profile's check write one.
fn hex(text: &str) -> Option<i128> {
    i128::from_str_radix(text.strip_prefix("0x")?, 16).ok()
}

/// The identity premise of S2 (plan 1.2: "the memory value at the address `ecu_a`'s
/// `[identify]` reads"). The address and the value are taken from the profile: from the check
/// as `ecu_a.dut.toml` writes it and from the fixture `dut_ecu_a()` that spells it. Exactly
/// one rule of the model puts that value at that address of the memory table of the
/// identify's role (`read32` of the debugger type reads that table), with no condition and no
/// delay, so that the value is there before any check reads it.
#[test]
fn the_model_puts_the_identity_value_at_the_address_identify_reads() {
    let profile = dut_ecu_a();
    let [check] = profile.identify.as_slice() else {
        panic!("ecu_a has not one identity check: {:?}", profile.identify);
    };
    let Some((_, written)) = TEXT_DUT_ECU_A.split_once("check = ['") else {
        panic!("ecu_a.dut.toml has no check");
    };
    let Some((written, _)) = written.split_once("']") else {
        panic!("the check of ecu_a.dut.toml is not closed");
    };
    let Operand::Reading {
        role,
        reading,
        field: None,
        args,
    } = &check.left
    else {
        panic!(
            "the identity check does not read a reading: {:?}",
            check.left
        );
    };
    assert_eq!(at(written, role.range), role.value.as_str());
    assert_eq!(at(written, reading.range), "read32");
    let [arg] = args.as_slice() else {
        panic!("read32 has not one argument: {args:?}");
    };
    assert_eq!(at(written, arg.name.range), "addr");
    let ValueExpr::Integer { value: address, .. } = arg.value.value else {
        panic!("the address is not an integer: {:?}", arg.value);
    };
    assert_eq!(hex(at(written, arg.value.range)), Some(address));
    let ConditionTest::Compare { op, value } = &check.test else {
        panic!("the identity check is not a comparison: {:?}", check.test);
    };
    assert_eq!(op.value, CompareOp::Eq);
    let ValueExpr::Integer {
        value: identity, ..
    } = value.value
    else {
        panic!("the identity value is not an integer: {value:?}");
    };
    assert_eq!(hex(at(written, value.range)), Some(identity));

    let rules = sim_ecu_a().rules;
    let puts: Vec<(&Rule, &Spanned<String>)> = rules
        .iter()
        .flat_map(|rule| {
            rule.effects.iter().filter_map(move |effect| match effect {
                RuleEffect::Put {
                    role: put_role,
                    table,
                    key,
                    value,
                } if *put_role == role.value
                    && table.as_str() == "memory"
                    && hex(&key.value) == Some(address) =>
                {
                    Some((rule, value))
                }
                _ => None,
            })
        })
        .collect();
    let [(rule, put)] = puts.as_slice() else {
        panic!("not one rule puts at memory {address:#X} of {role:?}: {puts:?}");
    };
    assert!(rule.when.is_empty(), "{:?}", rule.when);
    assert_eq!(rule.after.0, 0);
    assert_eq!(hex(&put.value), Some(identity));
}

/// The profile `ecu_a` names this file as its model.
#[test]
fn the_profile_names_the_model() {
    let profile = dut_ecu_a();
    let Some(sim) = profile.sim.as_ref() else {
        panic!("ecu_a names no model");
    };
    assert_eq!(sim.value, "ecu_a.sim.toml");
}

/// The digest file lists the model with the value of the digest fixture.
#[test]
fn the_digest_file_holds_the_digest_fixture() {
    let expected = format!(
        "hbs-digests 1\n{}  fixtures/s2/example/duts/ecu_a.sim.toml\n",
        digest_sim_ecu_a().as_str()
    );
    assert_eq!(TEXT_DIGESTS_MODEL, expected);
}
