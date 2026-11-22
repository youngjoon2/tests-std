//! Stage 3's safety gate on what a type declares (`hbs_catalog.md` 26): the rule of safe verbs
//! (26.1) on the case table `fixtures::safe_verb_cases` that `hbs_engine`'s tests read too, the
//! rule of the release verb (26.2) case by case, and the two keys `released_by` and `span`
//! (26.2, 26.3) in the decoder.

use hbs_catalog::fixtures::{SafeVerbCase, safe_verb_cases};
use hbs_catalog::{
    DeviceType, EffectDecl, ReleaseCause, ReleaseFault, SafeDecl, SafeVerbFault, Verb, WriteSpan,
    decode_type, release_faults, safe_verb_faults,
};
use hbs_schema::fixtures::{name, type_id};
use hbs_schema::{EffectClass, Layer, Severity, UnitTable};
use hbs_text::ByteRange;

use crate::support::{covered, tree_of};

/// The range of the `verb` value of the safe state a fault is about: of the fixed state, or of
/// the position. Found by its text, as the case writes it.
fn verb_range(case: &SafeVerbCase, fault: &SafeVerbFault) -> ByteRange {
    let head = match &fault.position {
        Some(word) => format!("[safe.position.{}]\nverb = ", word.as_str()),
        None => "safe = { verb = ".to_owned(),
    };
    let at = case
        .text
        .find(&head)
        .unwrap_or_else(|| panic!("{}: no `{head}`", case.name))
        + head.len();
    ByteRange {
        start: at,
        end: at + fault.verb.as_str().len() + 2,
    }
}

/// Each case's hand-built type gives the case's faults, and its text decodes to that type
/// when there is none, or gives one `safe-verb-invalid` on the `verb` value of each faulty
/// safe state, in order, and no type. Catches: the rule not held by the decoder, held on the
/// fixed state or the first position only, a parameter with a default let through, the class
/// read from `otherwise` instead of `toward_safe`, a finding on another range, and a hand type
/// that drifted from its text.
#[test]
fn each_case_of_the_safe_verb_rule_decodes_with_one_finding_per_fault() {
    let cases = safe_verb_cases();
    assert_eq!(cases.len(), 13);
    for case in &cases {
        assert_eq!(
            safe_verb_faults(&case.kind.safe, &case.kind.verbs),
            case.faults,
            "{}",
            case.name
        );
        let decoded = decode_type(&tree_of("case", &case.text), &UnitTable::product());
        if case.faults.is_empty() {
            assert_eq!(decoded.diagnostics, [], "{}\n{}", case.name, case.text);
            assert_eq!(decoded.value.as_ref(), Some(&case.kind), "{}", case.name);
            continue;
        }
        assert_eq!(decoded.value, None, "{}", case.name);
        let found: Vec<(&str, Layer, Severity, ByteRange)> = decoded
            .diagnostics
            .iter()
            .map(|diagnostic| {
                (
                    diagnostic.kind.0,
                    diagnostic.layer,
                    diagnostic.severity,
                    diagnostic.range,
                )
            })
            .collect();
        let expected: Vec<(&str, Layer, Severity, ByteRange)> = case
            .faults
            .iter()
            .map(|fault| {
                (
                    "safe-verb-invalid",
                    Layer::Binding,
                    Severity::Error,
                    verb_range(case, fault),
                )
            })
            .collect();
        assert_eq!(found, expected, "{}\n{}", case.name, case.text);
        for (diagnostic, fault) in decoded.diagnostics.iter().zip(&case.faults) {
            assert_eq!(
                covered(&case.text, diagnostic.range),
                format!("\"{}\"", fault.verb.as_str())
            );
        }
    }
}

/// The table covers each side of the rule: a case that keeps it and one that breaks it, by its
/// class and by a parameter, a fixed state and positions. Catches: a table that lost the case
/// that would catch a change of the rule.
#[test]
fn the_case_table_holds_both_sides_of_each_part_of_the_rule() {
    let cases = safe_verb_cases();
    let faults: Vec<&SafeVerbFault> = cases.iter().flat_map(|case| &case.faults).collect();
    assert!(
        faults
            .iter()
            .any(|fault| fault.effect.is_some() && fault.params.is_empty())
    );
    assert!(
        faults
            .iter()
            .any(|fault| fault.effect.is_none() && !fault.params.is_empty())
    );
    assert!(
        faults
            .iter()
            .any(|fault| fault.effect.is_some() && !fault.params.is_empty())
    );
    assert!(faults.iter().any(|fault| fault.position.is_none()));
    assert!(faults.iter().any(|fault| fault.position.is_some()));
    let keeps = |kind: &DeviceType| {
        cases.iter().any(|case| {
            case.faults.is_empty()
                && std::mem::discriminant(&case.kind.safe) == std::mem::discriminant(&kind.safe)
        })
    };
    for case in &cases {
        assert!(keeps(&case.kind), "{}", case.name);
    }
    // A parameter with a default breaks the rule as a required one does (S2-C decisions 49,
    // item 4: the engine fills in no default).
    assert!(cases.iter().any(|case| {
        case.kind
            .verbs
            .iter()
            .any(|verb| verb.params.iter().any(|param| !param.required))
            && !case.faults.is_empty()
    }));
}

/// The rule looks at the verbs it is given only: a safe state whose verb is not among them has
/// no fault (the decoder has that verb's finding, principle 3). Catches: a fault made up for a
/// verb that is not there.
#[test]
fn a_safe_state_whose_verb_is_not_given_has_no_fault() {
    let cases = safe_verb_cases();
    let broken = cases
        .iter()
        .find(|case| !case.faults.is_empty())
        .unwrap_or_else(|| panic!("no case breaks the rule"));
    assert_eq!(safe_verb_faults(&broken.kind.safe, &[]), []);
    assert_eq!(safe_verb_faults(&SafeDecl::None, &broken.kind.verbs), []);
}

/// A safe verb whose own table has a finding is not held against the rule (principle 3): the
/// file has that finding only. Catches: the rule run on a verb that did not decode.
#[test]
fn a_safe_verb_with_a_finding_is_not_held_against_the_rule() {
    let cases = safe_verb_cases();
    let case = cases
        .iter()
        .find(|case| case.name == "a fixed safe state whose verb is stimulate")
        .unwrap_or_else(|| panic!("no such case"));
    let text = case
        .text
        .replacen("effect = \"stimulate\"", "effect = \"stimulates\"", 1);
    let decoded = decode_type(&tree_of("case", &text), &UnitTable::product());
    let kinds: Vec<&str> = decoded
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.kind.0)
        .collect();
    assert_eq!(kinds, ["effect-unknown"]);
}

/// A base verb of one class, in a group or not, without parameters.
fn plain(group: Option<&str>, verb_name: &str, effect: EffectDecl) -> Verb {
    Verb {
        group: group.map(name),
        effect,
        ..hbs_catalog::fixtures::verb(
            name(verb_name),
            EffectClass::Observe,
            Vec::new(),
            Vec::new(),
        )
    }
}

/// A type of these verbs and no safe state.
fn probe(verbs: Vec<Verb>) -> DeviceType {
    DeviceType {
        safe: SafeDecl::None,
        verbs,
        twin: None,
        ..hbs_catalog::fixtures::supply_v1()
    }
}

fn always(effect: EffectClass) -> EffectDecl {
    EffectDecl::Always(effect)
}

fn releasing(mut verb: Verb, release: &str) -> Verb {
    verb.released_by = Some(name(release));
    verb
}

fn fault(verb: &str, cause: ReleaseCause) -> ReleaseFault {
    ReleaseFault {
        verb: name(verb),
        cause,
    }
}

/// 26.2 case by case on hand-built types: an unpaired `energize` verb with a fitting release
/// verb keeps the rule; without one, or with one of another group, of another class, with a
/// parameter or not there, it breaks it; a verb of a pair or a verb that is never `energize`
/// may not declare one; a class by safe side with an `energize` side is `energize`, and a
/// release by safe side must be `de_energize` on both sides. Catches: each condition of the
/// rule left out, the class read from one side only, and a fault on a verb that keeps it.
#[test]
fn the_release_rule_holds_each_condition() {
    use EffectClass::{DeEnergize, Energize, Stimulate};
    let off = plain(Some("power"), "off", always(DeEnergize));
    let on = plain(Some("power"), "on", always(Energize));
    let fits = probe(vec![releasing(on.clone(), "off"), off.clone()]);
    assert_eq!(release_faults(&fits), []);

    let undeclared = probe(vec![on.clone(), off.clone()]);
    assert_eq!(
        release_faults(&undeclared),
        [fault("on", ReleaseCause::Undeclared)]
    );
    let unfit = |release: Verb| {
        let kind = probe(vec![releasing(on.clone(), "off"), release]);
        release_faults(&kind)
    };
    let unfit_fault = [fault(
        "on",
        ReleaseCause::Unfit {
            release: name("off"),
        },
    )];
    assert_eq!(unfit(plain(None, "off", always(DeEnergize))), unfit_fault);
    assert_eq!(
        unfit(plain(Some("power"), "off", always(Stimulate))),
        unfit_fault
    );
    let mut with_param = off.clone();
    with_param.params = vec![hbs_catalog::fixtures::param(
        name("ramp"),
        hbs_schema::ValueType::Int,
        true,
    )];
    assert_eq!(unfit(with_param), unfit_fault);
    assert_eq!(
        unfit(plain(
            Some("power"),
            "off",
            EffectDecl::BySafeSide {
                toward_safe: DeEnergize,
                otherwise: Stimulate
            }
        )),
        unfit_fault
    );
    assert_eq!(
        unfit(plain(
            Some("power"),
            "off",
            EffectDecl::BySafeSide {
                toward_safe: DeEnergize,
                otherwise: DeEnergize
            }
        )),
        []
    );
    let missing = probe(vec![releasing(on.clone(), "nothing")]);
    assert_eq!(
        release_faults(&missing),
        [fault(
            "on",
            ReleaseCause::Unfit {
                release: name("nothing")
            }
        )]
    );

    let mut paired = releasing(on.clone(), "off");
    paired.pair = Some(name("output"));
    assert_eq!(
        release_faults(&probe(vec![paired, off.clone()])),
        [fault(
            "on",
            ReleaseCause::NotTaken {
                release: name("off")
            }
        )]
    );
    let kick = releasing(plain(Some("power"), "kick", always(Stimulate)), "off");
    assert_eq!(
        release_faults(&probe(vec![kick, off.clone()])),
        [fault(
            "kick",
            ReleaseCause::NotTaken {
                release: name("off")
            }
        )]
    );
    let by_side = plain(
        Some("power"),
        "close",
        EffectDecl::BySafeSide {
            toward_safe: DeEnergize,
            otherwise: Energize,
        },
    );
    assert_eq!(
        release_faults(&probe(vec![by_side.clone(), off.clone()])),
        [fault("close", ReleaseCause::Undeclared)]
    );
    assert_eq!(
        release_faults(&probe(vec![releasing(by_side, "off"), off])),
        []
    );
}

/// The faults come in the order of the type's verbs, one per verb that breaks the rule.
/// Catches: a stop at the first fault.
#[test]
fn every_verb_that_breaks_the_release_rule_has_its_fault_in_order() {
    use EffectClass::{DeEnergize, Energize};
    let kind = probe(vec![
        plain(None, "a", always(Energize)),
        plain(None, "off", always(DeEnergize)),
        plain(None, "b", always(Energize)),
    ]);
    assert_eq!(
        release_faults(&kind),
        [
            fault("a", ReleaseCause::Undeclared),
            fault("b", ReleaseCause::Undeclared)
        ]
    );
}

/// A small type file with `released_by` and `span` where `edit` puts them.
const KEYS: &str = r#"type = "acme.probe@1"
per_channel = false
safe = "none"

[verb.write]
effect = "destructive"
[verb.write.param.addr]
type = "address"
span = 4
[verb.write.param.value]
type = "int"
[verb.poke]
effect = "stimulate"
[verb.poke.param.addr]
type = "address"

[group.power.verb.on]
effect = "energize"
released_by = "off"
[group.power.verb.off]
effect = "de_energize"

[reading.peek]
class = "level"
type = "int"
origin = "measured"
poll_period = "1 s"
[reading.peek.param.at]
type = "address"

[stream.trace]
[stream.trace.param.from]
type = "address"

[twin]
"#;

fn keys_with(edits: &[(&str, &str)]) -> String {
    let mut text = KEYS.to_owned();
    for (from, to) in edits {
        assert_eq!(
            text.matches(from).count(),
            1,
            "`{from}` is not in the file once"
        );
        text = text.replacen(from, to, 1);
    }
    text
}

/// Kind and covered text of each finding of `text`.
fn findings(text: &str) -> Vec<(&'static str, String)> {
    let decoded = decode_type(&tree_of("keys", text), &UnitTable::product());
    assert_eq!(decoded.value.is_some(), decoded.diagnostics.is_empty());
    decoded
        .diagnostics
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.kind.0,
                covered(text, diagnostic.range).to_owned(),
            )
        })
        .collect()
}

fn decoded_keys(text: &str) -> DeviceType {
    let decoded = decode_type(&tree_of("keys", text), &UnitTable::product());
    match decoded.value {
        Some(kind) => kind,
        None => panic!("{:?}\n{text}", decoded.diagnostics),
    }
}

/// `released_by` and `span` decode to what the file declares (26.2, 26.3): the release verb's
/// name, and one width per `address` parameter of a `destructive` verb that writes one; an
/// address parameter without `span` has no width (none is filled in). Catches: a key read
/// into another member, a width filled in where none is written.
#[test]
fn the_release_verb_and_the_write_width_decode_as_written() {
    let kind = decoded_keys(KEYS);
    let verb = |verb_name: &str| {
        kind.verb(&name(verb_name))
            .unwrap_or_else(|| panic!("no {verb_name}"))
    };
    assert_eq!(
        verb("write").spans,
        [WriteSpan {
            param: name("addr"),
            bytes: 4
        }]
    );
    assert_eq!(verb("write").released_by, None);
    assert_eq!(verb("on").released_by, Some(name("off")));
    assert_eq!(verb("on").spans, []);
    assert_eq!(verb("poke").spans, []);
    let without = decoded_keys(&keys_with(&[("span = 4\n", "")]));
    assert_eq!(
        without.verb(&name("write")).map(|verb| verb.spans.clone()),
        Some(Vec::new())
    );
    assert_eq!(kind.id, type_id("acme.probe", 1));
}

/// `released_by` names a verb of the type (`member-unknown`), as a name (`name-invalid`) and a
/// string (`value-type`). Whether that verb may release is the registry's rule: a verb of
/// another group or class decodes. Catches: the reference not checked, or the registry's rule
/// held in the decoder.
#[test]
fn released_by_names_a_verb_of_the_type() {
    assert_eq!(
        findings(&keys_with(&[(
            "released_by = \"off\"",
            "released_by = \"nothing\""
        )])),
        [("member-unknown", "\"nothing\"".to_owned())]
    );
    assert_eq!(
        findings(&keys_with(&[("released_by = \"off\"", "released_by = 1")])),
        [("value-type", "1".to_owned())]
    );
    assert_eq!(
        findings(&keys_with(&[(
            "released_by = \"off\"",
            "released_by = \"poke\""
        )])),
        []
    );
    assert_eq!(
        findings(&keys_with(&[(
            "[group.power.verb.on]\neffect = \"energize\"\nreleased_by = \"off\"\n",
            "[group.power.verb.on]\neffect = \"energize\"\n",
        )])),
        []
    );
}

/// `span` (26.3): one or more as an integer (`value-type` otherwise); taken on an `address`
/// parameter of a verb that may be `destructive` only (`key-unknown` on another type, on a
/// verb of another class, on a reading or a stream); not held against a verb whose effect, or a
/// parameter whose type, has its finding. Catches: a zero or negative width taken, a width on a
/// parameter the guard does not read, a finding that follows another.
#[test]
fn span_is_a_width_of_an_address_parameter_of_a_destructive_verb() {
    assert_eq!(
        findings(&keys_with(&[("span = 4", "span = 0")])),
        [("value-type", "0".to_owned())]
    );
    assert_eq!(
        findings(&keys_with(&[("span = 4", "span = -2")])),
        [("value-type", "-2".to_owned())]
    );
    assert_eq!(
        findings(&keys_with(&[("span = 4", "span = \"4\"")])),
        [("value-type", "\"4\"".to_owned())]
    );
    assert_eq!(
        findings(&keys_with(&[(
            "[verb.write.param.value]\ntype = \"int\"\n",
            "[verb.write.param.value]\ntype = \"int\"\nspan = 4\n",
        )])),
        [("key-unknown", "span".to_owned())]
    );
    assert_eq!(
        findings(&keys_with(&[(
            "[verb.poke.param.addr]\ntype = \"address\"\n",
            "[verb.poke.param.addr]\ntype = \"address\"\nspan = 1\n",
        )])),
        [("key-unknown", "span".to_owned())]
    );
    assert_eq!(
        findings(&keys_with(&[(
            "[reading.peek.param.at]\ntype = \"address\"\n",
            "[reading.peek.param.at]\ntype = \"address\"\nspan = 1\n",
        )])),
        [("key-unknown", "span".to_owned())]
    );
    assert_eq!(
        findings(&keys_with(&[(
            "[stream.trace.param.from]\ntype = \"address\"\n",
            "[stream.trace.param.from]\ntype = \"address\"\nspan = 1\n",
        )])),
        [("key-unknown", "span".to_owned())]
    );
    assert_eq!(
        findings(&keys_with(&[(
            "effect = \"destructive\"",
            "effect = \"destroy\""
        )])),
        [("effect-unknown", "\"destroy\"".to_owned())]
    );
    assert_eq!(
        findings(&keys_with(&[(
            "[verb.write.param.addr]\ntype = \"address\"",
            "[verb.write.param.addr]\ntype = \"place\""
        )])),
        [("value-type", "\"place\"".to_owned())]
    );
}
