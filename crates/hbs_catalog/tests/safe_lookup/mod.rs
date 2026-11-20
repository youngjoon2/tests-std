//! `DeviceType::safe_for`, `DeviceType::effect_of` and `DeviceType::stream` (contract 24,
//! `hbs_catalog.md` 16.2): the tables of the document for the std types and the hand-made
//! cases they do not cover.

use hbs_catalog::fixtures::{
    std_can_v1, std_console_v1, std_debugger_v1, std_raw_v1, std_relay_v1, std_supply_v1,
};
use hbs_catalog::{DeviceType, EffectDecl, SafeDecl, SafeLookup, SafePosition};
use hbs_schema::EffectClass;
use hbs_schema::fixtures::name;

fn reached_verb(lookup: SafeLookup<'_>) -> Option<String> {
    match lookup {
        SafeLookup::Reach(state) => Some(state.verb.as_str().to_owned()),
        _ => None,
    }
}

/// The relay's positions: each word reaches its verb; no word and no default is
/// `WordMissing`; a word of no position is `WordUnknown`.
#[test]
fn a_relay_role_reaches_the_verb_of_the_position_it_names() {
    let relay = std_relay_v1();
    let open = name("open");
    let closed = name("closed");
    assert_eq!(
        reached_verb(relay.safe_for(Some(&open))).as_deref(),
        Some("open")
    );
    assert_eq!(
        reached_verb(relay.safe_for(Some(&closed))).as_deref(),
        Some("close")
    );
    assert_eq!(relay.safe_for(None), SafeLookup::WordMissing);
    assert_eq!(
        relay.safe_for(Some(&name("leave"))),
        SafeLookup::WordUnknown
    );
}

/// The debugger: no word is the default `leave`, which sends nothing; `halt` and `disconnect`
/// reach their verbs.
#[test]
fn a_debugger_role_without_a_word_is_left_as_it_is() {
    let debugger = std_debugger_v1();
    assert_eq!(debugger.safe_for(None), SafeLookup::Nothing);
    assert_eq!(debugger.safe_for(Some(&name("leave"))), SafeLookup::Nothing);
    assert_eq!(
        reached_verb(debugger.safe_for(Some(&name("halt")))).as_deref(),
        Some("halt")
    );
    assert_eq!(
        reached_verb(debugger.safe_for(Some(&name("disconnect")))).as_deref(),
        Some("disconnect")
    );
    assert_eq!(
        debugger.safe_for(Some(&name("open"))),
        SafeLookup::WordUnknown
    );
}

/// A fixed safe state is reached without a word; a word names no position of such a type.
/// `safe = "none"` is `NoneDeclared` without a word.
#[test]
fn a_fixed_safe_state_takes_no_word_and_none_is_declared() {
    for (kind, verb) in [
        (std_supply_v1(), "off"),
        (std_console_v1(), "close"),
        (std_can_v1(), "bus_off"),
    ] {
        assert_eq!(reached_verb(kind.safe_for(None)).as_deref(), Some(verb));
        assert_eq!(kind.safe_for(Some(&name("open"))), SafeLookup::WordUnknown);
    }
    let raw = std_raw_v1();
    assert_eq!(raw.safe_for(None), SafeLookup::NoneDeclared);
    assert_eq!(raw.safe_for(Some(&name("open"))), SafeLookup::WordUnknown);
}

/// Annex B D-3.2: `toward_safe` when the verb is the verb of the role's position, `otherwise`
/// for every other role. Fixed effects do not depend on the word.
#[test]
fn the_relay_effect_is_chosen_by_the_role_s_position() {
    let relay = std_relay_v1();
    let close = name("close");
    let open = name("open");
    let at_open = name("open");
    let at_closed = name("closed");
    assert_eq!(
        relay.effect_of(&close, Some(&at_open)),
        Some(EffectClass::Energize)
    );
    assert_eq!(
        relay.effect_of(&open, Some(&at_open)),
        Some(EffectClass::DeEnergize)
    );
    assert_eq!(
        relay.effect_of(&close, Some(&at_closed)),
        Some(EffectClass::DeEnergize)
    );
    assert_eq!(
        relay.effect_of(&open, Some(&at_closed)),
        Some(EffectClass::Energize)
    );
    // The side is not known: no position named and none by default, or an unknown word.
    assert_eq!(relay.effect_of(&close, None), None);
    assert_eq!(relay.effect_of(&close, Some(&name("half"))), None);
    // A fixed effect is the same for every role.
    let pulse = name("pulse");
    for word in [None, Some(&at_open), Some(&at_closed)] {
        assert_eq!(relay.effect_of(&pulse, word), Some(EffectClass::Energize));
    }
    assert_eq!(relay.effect_of(&name("toggle"), Some(&at_open)), None);
    let supply = std_supply_v1();
    assert_eq!(
        supply.effect_of(&name("on"), None),
        Some(EffectClass::Energize)
    );
    assert_eq!(
        supply.effect_of(&name("off"), None),
        Some(EffectClass::DeEnergize)
    );
}

/// A hand-made type: an effect by safe side on a type whose fixed safe verb is another verb is
/// `otherwise`; on the safe verb `toward_safe`; on a position that sends nothing `otherwise`;
/// on `safe = "none"` not known.
#[test]
fn an_effect_by_side_follows_the_safe_verb_whatever_the_safe_declaration() {
    let by_side = EffectDecl::BySafeSide {
        toward_safe: EffectClass::DeEnergize,
        otherwise: EffectClass::Stimulate,
    };
    let mut kind: DeviceType = std_supply_v1();
    for verb in &mut kind.verbs {
        if verb.name == name("off") || verb.name == name("kick") {
            verb.effect = by_side;
        }
    }
    assert_eq!(
        kind.effect_of(&name("off"), None),
        Some(EffectClass::DeEnergize)
    );
    assert_eq!(
        kind.effect_of(&name("kick"), None),
        Some(EffectClass::Stimulate)
    );
    let mut leaving = kind.clone();
    leaving.safe = SafeDecl::ByRole {
        positions: vec![SafePosition {
            word: name("leave"),
            reach: None,
        }],
        default: Some(name("leave")),
    };
    assert_eq!(
        leaving.effect_of(&name("off"), None),
        Some(EffectClass::Stimulate)
    );
    let mut without = kind;
    without.safe = SafeDecl::None;
    assert_eq!(without.effect_of(&name("off"), None), None);
}

/// `stream` finds a stream by its exact name in the stream list only.
#[test]
fn a_stream_is_found_by_its_name_in_its_own_list() {
    let console = std_console_v1();
    let capture = console
        .stream(&name("capture"))
        .unwrap_or_else(|| panic!("console has capture"));
    assert_eq!(capture.records, Some(name("line")));
    assert_eq!(console.stream(&name("line")), None);
    assert_eq!(console.stream(&name("send")), None);
    let supply = std_supply_v1();
    let telemetry = supply.stream(&name("telemetry"));
    assert_eq!(
        telemetry.map(|stream| stream.group.clone()),
        Some(Some(name("telemetry")))
    );
    assert_eq!(std_raw_v1().stream(&name("telemetry")), None);
}
