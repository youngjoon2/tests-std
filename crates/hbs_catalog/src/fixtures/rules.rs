//! The cases of the rule of safe verbs (`hbs_catalog.md` 26.1, stage 3 gate item I3), one table
//! that both places holding the rule read: the type decoder (this crate's tests decode each
//! case's text) and `hbs_engine`'s `Engine::new` (its tests give each case's hand-built type to
//! an engine). A case is a small type `t@1`, written as a type file and built by hand as the
//! same type, the safe position word of the role a run gives it, and the faults the rule finds.
//!
//! The text and the value are written from one hand-made description of the case (its safe
//! form and its verbs); nothing here decodes, parses a condition or calls the rule. Every case
//! has the level reading `state` its safe states confirm with, a twin entry for each verb, and
//! a twin reading of `state`, so that a case breaks no rule but the one it is about.

use hbs_schema::fixtures::{name, seconds, type_id};
use hbs_schema::{Dimension, EffectClass, Name, Origin, Value, ValueType};

use super::std_pack::{
    is, level, literal_word, twin_reading, twin_verb, typed_field, var, verb, word_value, words,
};
use crate::{
    DeviceType, EffectDecl, Param, SafeDecl, SafePosition, SafeState, SafeVerbFault, Twin, TwinExpr,
};

/// One case of the rule of safe verbs.
#[derive(Clone, Debug)]
pub struct SafeVerbCase {
    /// What the case is, in a few words.
    pub name: &'static str,
    /// The type file.
    pub text: String,
    /// The type the decoder would give for the text if the rule were not held: the same
    /// declarations, built by hand.
    pub kind: DeviceType,
    /// The safe position word the role of a run gives the type (`safe = "<word>"` of the DUT
    /// profile); `None` for a role that writes none.
    pub position: Option<Name>,
    /// The faults the rule finds, in declared order. Empty for a type that keeps the rule.
    pub faults: Vec<SafeVerbFault>,
}

/// The words of `state`: every word a case's safe states confirm.
const STATE_WORDS: [&str; 6] = ["off", "on", "open", "closed", "halted", "disconnected"];

/// The effect of a verb as a case declares it.
#[derive(Clone, Copy)]
enum Effect {
    Always(EffectClass),
    BySide(EffectClass, EffectClass),
}

/// The parameter `ramp` (a duration) of a verb, required or with the default `1 s`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ramp {
    None,
    Required,
    Defaulted,
}

/// One verb of a case: its name, its effect, its parameter, its state pair, and the word of
/// `state` its twin entry sets.
struct VerbOf {
    name: &'static str,
    effect: Effect,
    ramp: Ramp,
    pair: Option<&'static str>,
    sets: &'static str,
}

/// The safe form of a case.
enum SafeOf {
    /// `safe = { verb, confirm = "state == <word>" }`.
    Fixed {
        verb: &'static str,
        word: &'static str,
    },
    /// `[safe]` with the positions, each its word and what it sends (`None`: nothing).
    Positions {
        default: Option<&'static str>,
        positions: Vec<(&'static str, Option<(&'static str, &'static str)>)>,
    },
    /// `safe = "none"`.
    None,
}

/// A fault: the position (`None` for a fixed state), the verb, the class toward safe when it
/// is not `de_energize`, and whether the verb declares `ramp`.
fn fault(
    position: Option<&str>,
    verb_name: &str,
    effect: Option<EffectClass>,
    ramp: bool,
) -> SafeVerbFault {
    SafeVerbFault {
        position: position.map(name),
        verb: name(verb_name),
        effect,
        params: if ramp { vec![name("ramp")] } else { Vec::new() },
    }
}

fn plain(verb_name: &'static str, effect: EffectClass, sets: &'static str) -> VerbOf {
    VerbOf {
        name: verb_name,
        effect: Effect::Always(effect),
        ramp: Ramp::None,
        pair: None,
        sets,
    }
}

fn by_side(
    verb_name: &'static str,
    toward_safe: EffectClass,
    otherwise: EffectClass,
    sets: &'static str,
) -> VerbOf {
    VerbOf {
        effect: Effect::BySide(toward_safe, otherwise),
        ..plain(verb_name, toward_safe, sets)
    }
}

/// Every case of the rule of safe verbs, in a fixed order: the fixed safe state with a fitting
/// verb, a verb of another class (`stimulate`, `setpoint`), a required and a defaulted
/// parameter, both faults at once, and a class by safe side; the positions of a relay
/// (`{ toward_safe = "de_energize", otherwise = "energize" }`), the debugger's positions as
/// stage 2's std pack declares them (`stimulate`, F-4) and as the revision does
/// (`{ toward_safe = "de_energize", otherwise = "stimulate" }`), positions of which one breaks
/// the rule, positions that send nothing only, and `safe = "none"`.
pub fn safe_verb_cases() -> Vec<SafeVerbCase> {
    use EffectClass::{DeEnergize, Energize, Setpoint, Stimulate};
    let fixed = |verb_name| SafeOf::Fixed {
        verb: verb_name,
        word: "off",
    };
    let with_ramp = |verb_of: VerbOf, ramp| VerbOf { ramp, ..verb_of };
    let debugger = |default| SafeOf::Positions {
        default,
        positions: vec![
            ("leave", None),
            ("halt", Some(("halt", "halted"))),
            ("disconnect", Some(("disconnect", "disconnected"))),
        ],
    };
    vec![
        case(
            "a fixed safe state whose verb is de_energize",
            fixed("off"),
            vec![plain("off", DeEnergize, "off")],
            None,
            Vec::new(),
        ),
        case(
            "a fixed safe state whose verb is stimulate",
            fixed("off"),
            vec![plain("off", Stimulate, "off")],
            None,
            vec![fault(None, "off", Some(Stimulate), false)],
        ),
        case(
            "a fixed safe state whose verb is setpoint",
            fixed("off"),
            vec![plain("off", Setpoint, "off")],
            None,
            vec![fault(None, "off", Some(Setpoint), false)],
        ),
        case(
            "a de_energize safe verb with a required parameter",
            fixed("off"),
            vec![with_ramp(plain("off", DeEnergize, "off"), Ramp::Required)],
            None,
            vec![fault(None, "off", None, true)],
        ),
        case(
            "a de_energize safe verb with a parameter that has a default",
            fixed("off"),
            vec![with_ramp(plain("off", DeEnergize, "off"), Ramp::Defaulted)],
            None,
            vec![fault(None, "off", None, true)],
        ),
        case(
            "a stimulate safe verb with a parameter",
            fixed("off"),
            vec![with_ramp(plain("off", Stimulate, "off"), Ramp::Required)],
            None,
            vec![fault(None, "off", Some(Stimulate), true)],
        ),
        case(
            "a fixed safe state whose verb is de_energize toward safe only",
            fixed("off"),
            vec![by_side("off", DeEnergize, Stimulate, "off")],
            None,
            Vec::new(),
        ),
        case(
            "the positions of a relay",
            SafeOf::Positions {
                default: None,
                positions: vec![
                    ("open", Some(("open", "open"))),
                    ("closed", Some(("close", "closed"))),
                ],
            },
            vec![
                VerbOf {
                    pair: Some("contact"),
                    ..by_side("close", DeEnergize, Energize, "closed")
                },
                VerbOf {
                    pair: Some("contact"),
                    ..by_side("open", DeEnergize, Energize, "open")
                },
            ],
            Some("open"),
            Vec::new(),
        ),
        case(
            "the debugger's positions with stimulate verbs",
            debugger(Some("leave")),
            vec![
                plain("disconnect", Stimulate, "disconnected"),
                plain("halt", Stimulate, "halted"),
            ],
            Some("halt"),
            vec![
                fault(Some("halt"), "halt", Some(Stimulate), false),
                fault(Some("disconnect"), "disconnect", Some(Stimulate), false),
            ],
        ),
        case(
            "the debugger's positions with verbs de_energize toward safe",
            debugger(Some("leave")),
            vec![
                by_side("disconnect", DeEnergize, Stimulate, "disconnected"),
                by_side("halt", DeEnergize, Stimulate, "halted"),
            ],
            Some("halt"),
            Vec::new(),
        ),
        case(
            "positions of which one sends a stimulate verb, the role at the other",
            debugger(None),
            vec![
                plain("disconnect", Stimulate, "disconnected"),
                by_side("halt", DeEnergize, Stimulate, "halted"),
            ],
            Some("halt"),
            vec![fault(
                Some("disconnect"),
                "disconnect",
                Some(Stimulate),
                false,
            )],
        ),
        case(
            "positions that send nothing only",
            SafeOf::Positions {
                default: Some("leave"),
                positions: vec![("leave", None)],
            },
            vec![plain("go", Stimulate, "on")],
            Some("leave"),
            Vec::new(),
        ),
        case(
            "no safe state",
            SafeOf::None,
            vec![plain("go", Stimulate, "on")],
            None,
            Vec::new(),
        ),
    ]
}

/// One case: its text and its type from the same description.
fn case(
    what: &'static str,
    safe: SafeOf,
    verbs: Vec<VerbOf>,
    position: Option<&str>,
    faults: Vec<SafeVerbFault>,
) -> SafeVerbCase {
    SafeVerbCase {
        name: what,
        text: text_of(&safe, &verbs),
        kind: kind_of(&safe, &verbs),
        position: position.map(name),
        faults,
    }
}

/// The type file of a case.
fn text_of(safe: &SafeOf, verbs: &[VerbOf]) -> String {
    let mut text = String::from("type = \"t@1\"\nper_channel = false\n");
    match safe {
        SafeOf::Fixed {
            verb: verb_name,
            word,
        } => text.push_str(&format!(
            "safe = {{ verb = \"{verb_name}\", confirm = \"state == {word}\" }}\n"
        )),
        SafeOf::None => text.push_str("safe = \"none\"\n"),
        SafeOf::Positions { default, positions } => {
            text.push_str("\n[safe]\n");
            if let Some(default) = default {
                text.push_str(&format!("default = \"{default}\"\n"));
            }
            for (position_word, reach) in positions {
                text.push_str(&format!("[safe.position.{position_word}]\n"));
                if let Some((verb_name, word)) = reach {
                    text.push_str(&format!(
                        "verb = \"{verb_name}\"\nconfirm = \"state == {word}\"\n"
                    ));
                }
            }
        }
    }
    for verb_of in verbs {
        let effect = match verb_of.effect {
            Effect::Always(effect) => format!("\"{}\"", effect.as_str()),
            Effect::BySide(toward_safe, otherwise) => format!(
                "{{ toward_safe = \"{}\", otherwise = \"{}\" }}",
                toward_safe.as_str(),
                otherwise.as_str()
            ),
        };
        text.push_str(&format!("\n[verb.{}]\neffect = {effect}\n", verb_of.name));
        if let Some(pair) = verb_of.pair {
            text.push_str(&format!("pair = \"{pair}\"\n"));
        }
        match verb_of.ramp {
            Ramp::None => {}
            Ramp::Required => text.push_str(&format!(
                "[verb.{}.param.ramp]\ntype = \"duration\"\n",
                verb_of.name
            )),
            Ramp::Defaulted => text.push_str(&format!(
                "[verb.{}.param.ramp]\ntype = \"duration\"\ndefault = \"1 s\"\n",
                verb_of.name
            )),
        }
    }
    let state_words: Vec<String> = STATE_WORDS
        .iter()
        .map(|word| format!("\"{word}\""))
        .collect();
    text.push_str(&format!(
        "\n[reading.state]\nclass = \"level\"\nvalues = [{}]\norigin = \"measured\"\npoll_period = \"100 ms\"\n",
        state_words.join(", ")
    ));
    text.push_str("\n[twin]\nstate = { state = \"off\" }\n");
    for verb_of in verbs {
        text.push_str(&format!(
            "[twin.verb.{}]\nset = {{ state = \"{}\" }}\n",
            verb_of.name, verb_of.sets
        ));
    }
    text.push_str("[twin.reading.state]\nvalue = \"state\"\n");
    text
}

/// The type of a case, built by hand.
fn kind_of(safe: &SafeOf, verbs: &[VerbOf]) -> DeviceType {
    let safe = match safe {
        SafeOf::Fixed {
            verb: verb_name,
            word,
        } => SafeDecl::Fixed(SafeState {
            verb: name(verb_name),
            confirm: is(&format!("state == {word}"), "state", word),
        }),
        SafeOf::None => SafeDecl::None,
        SafeOf::Positions { default, positions } => SafeDecl::ByRole {
            positions: positions
                .iter()
                .map(|(position_word, reach)| SafePosition {
                    word: name(position_word),
                    reach: reach.map(|(verb_name, word)| SafeState {
                        verb: name(verb_name),
                        confirm: is(&format!("state == {word}"), "state", word),
                    }),
                })
                .collect(),
            default: default.map(name),
        },
    };
    let verbs_built = verbs
        .iter()
        .map(|verb_of| {
            let params = match verb_of.ramp {
                Ramp::None => Vec::new(),
                Ramp::Required | Ramp::Defaulted => vec![ramp(verb_of.ramp)],
            };
            let built = verb(None, verb_of.name, EffectClass::Observe, params);
            crate::Verb {
                effect: match verb_of.effect {
                    Effect::Always(effect) => EffectDecl::Always(effect),
                    Effect::BySide(toward_safe, otherwise) => EffectDecl::BySafeSide {
                        toward_safe,
                        otherwise,
                    },
                },
                pair: verb_of.pair.map(name),
                ..built
            }
        })
        .collect();
    DeviceType {
        id: type_id("t", 1),
        title: None,
        help: None,
        per_channel: false,
        safe,
        limit_kinds: Vec::new(),
        groups: Vec::new(),
        protections: Vec::new(),
        verbs: verbs_built,
        readings: vec![level(
            None,
            "state",
            Origin::Measured,
            vec![typed_field("state", words(&STATE_WORDS))],
        )],
        streams: Vec::new(),
        units: Vec::new(),
        twin: Some(Twin {
            state: vec![var("state", word_value("off"))],
            inputs: Vec::new(),
            tables: Vec::new(),
            groups: Vec::new(),
            streams: Vec::new(),
            rating: Vec::new(),
            verbs: verbs
                .iter()
                .map(|verb_of| twin_verb(verb_of.name, vec![("state", literal_word(verb_of.sets))]))
                .collect(),
            readings: vec![twin_reading(
                "state",
                vec![("state", TwinExpr::Var(name("state")))],
            )],
            rules: Vec::new(),
        }),
        resources: crate::session::ResourceDecls::none(),
    }
}

/// The parameter `ramp`: a duration, required or with the default `1 s`.
fn ramp(ramp: Ramp) -> Param {
    let default = (ramp == Ramp::Defaulted).then(|| Value::Quantity(seconds(1, 0)));
    Param {
        name: name("ramp"),
        value_type: ValueType::Quantity(Dimension::Duration),
        limit: None,
        required: default.is_none(),
        default,
        primary: false,
        range: None,
        filter: None,
        help: None,
    }
}
