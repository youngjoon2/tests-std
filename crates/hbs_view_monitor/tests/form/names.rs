//! The names of the manual form's pickers and the effect classes beside them (FR-UXB-18), read
//! from hand-made observations and the demo registry.
use super::*;
use hbs_catalog::fixtures::demo_snapshot;
use hbs_station::{
    BenchChannel, BenchDevice, BenchEvidence, BenchPhase, DeviceIdentity, DevicePhase,
    EvidenceAbsence, EvidenceSource, EvidenceSubject,
};
use std::sync::Arc;

const KO: UiLanguage = UiLanguage::Korean;
const EN: UiLanguage = UiLanguage::English;

fn evidence(kind: EvidenceKind, role: &str, requested: Option<&str>) -> BenchEvidence {
    BenchEvidence {
        kind: Known::Known(kind),
        source: Known::Known(EvidenceSource::Profile),
        subject: EvidenceSubject {
            role: Some(role.into()),
            ..Default::default()
        },
        unavailable: None,
        requested: requested.map(|t| EvidenceValue::Text(t.into())),
        observed: None,
        origin: None,
        clock: None,
        detail: None,
    }
}

fn device(name: &str, driver: Option<&str>) -> BenchDevice {
    BenchDevice {
        device: name.into(),
        connection: name.into(),
        state: Known::Known(DevicePhase::Disconnected),
        identity: Known::Known(DeviceIdentity::Undeclared),
        unreadable_protection: None,
        unverified_safety: None,
        evidence: driver
            .map(|d| BenchEvidence {
                subject: EvidenceSubject::default(),
                source: Known::Known(EvidenceSource::BenchFile),
                ..evidence(EvidenceKind::Driver, "", Some(d))
            })
            .into_iter()
            .collect(),
    }
}

fn channel(device: &str, endpoint: &str, channel: &str, role: Option<&str>) -> BenchChannel {
    BenchChannel {
        device: device.into(),
        endpoint: endpoint.into(),
        channel: channel.into(),
        role: role.map(Into::into),
        outcome: None,
        detail: None,
    }
}

fn observation(
    evidence: Vec<BenchEvidence>,
    devices: Vec<BenchDevice>,
    channels: Vec<BenchChannel>,
) -> BenchObservation {
    BenchObservation {
        session: 8,
        revision: Some(3),
        idle_time: None,
        closed: false,
        state: Known::Known(BenchPhase::Armed),
        fingerprint: None,
        devices,
        channels,
        permit: None,
        evidence,
        detail: None,
    }
}

fn names_of(offers: &[Offer]) -> Vec<&str> {
    offers.iter().map(|o| o.name.as_ref()).collect()
}

fn details_of(offers: &[Offer]) -> Vec<Option<&str>> {
    offers.iter().map(|o| o.detail.as_deref()).collect()
}

fn ty(name: &str) -> DeviceType {
    let reg = demo_snapshot();
    let id = TypeId::parse(name).unwrap();
    reg.registry.type_by_id(&id).unwrap().clone()
}

fn verb<'a>(ty: &'a DeviceType, name: &str) -> &'a Verb {
    ty.verb(&Name::new(name).unwrap()).unwrap()
}

fn word(w: &str) -> Option<Name> {
    Some(Name::new(w).unwrap())
}

/// Catches a safe word read from another role's evidence, an absent declaration taken for "names
/// none", and a value that could not be had taken for one the role names.
#[test]
fn the_safe_word_is_the_roles_own_evidence_and_absent_evidence_is_not_known() {
    let mut missing = evidence(EvidenceKind::SafePosition, "k3", None);
    missing.unavailable = Some(Known::Known(EvidenceAbsence::FileUnreadable));
    let obs = observation(
        vec![
            evidence(EvidenceKind::SafePosition, "k1", Some("open")),
            evidence(EvidenceKind::SafePosition, "k2", None),
            missing,
            evidence(EvidenceKind::SafePosition, "k4", Some("not a name")),
        ],
        vec![],
        vec![],
    );
    assert_eq!(safe_word(&obs, "k1"), Some(word("open")));
    assert_eq!(safe_word(&obs, "k2"), Some(None));
    assert_eq!(safe_word(&obs, "k3"), None);
    assert_eq!(safe_word(&obs, "k4"), None);
    assert_eq!(safe_word(&obs, "k5"), None);
}

/// Catches an effect by safe side placed without the role's safe word (a guessed side), a fixed
/// class that a missing safe word hides, and the side of the safe verb swapped.
#[test]
fn an_effect_by_safe_side_is_known_only_with_the_roles_safe_word() {
    let relay = ty("relay@1");
    let toward_open = word("open");
    assert_eq!(
        effect(&relay, verb(&relay, "open"), Some(&toward_open)),
        Some(EffectClass::DeEnergize)
    );
    assert_eq!(
        effect(&relay, verb(&relay, "close"), Some(&toward_open)),
        Some(EffectClass::Energize)
    );
    // The observation does not say: not known, never the safe side.
    assert_eq!(effect(&relay, verb(&relay, "open"), None), None);
    // The role names none and the type has no default: the type cannot place the side.
    assert_eq!(effect(&relay, verb(&relay, "open"), Some(&None)), None);
    assert_eq!(
        effect(&relay, verb(&relay, "pulse"), None),
        Some(EffectClass::Energize)
    );
    let fan = ty("demo.fan@1");
    assert_eq!(
        effect(&fan, verb(&fan, "set_speed"), None),
        Some(EffectClass::Setpoint)
    );
}

/// Catches an effect class shown in words of its own instead of the design's spelling, an
/// unknown class shown as nothing or as a class, one language for both, and a dangerous or
/// unknown class drawn as plain information.
#[test]
fn the_effect_class_is_its_spelling_and_unknown_is_the_fixed_word() {
    let product = |class| Effect::of_verb(class, true);
    assert_eq!(
        effect_label(KO, product(Some(EffectClass::Energize))),
        "효과 등급 · energize"
    );
    assert_eq!(
        effect_label(EN, product(Some(EffectClass::DeEnergize))),
        "Effect class · de_energize"
    );
    assert_eq!(effect_label(KO, product(None)), "효과 등급 · 알 수 없음");
    assert_eq!(effect_label(EN, product(None)), "Effect class · Unknown");
    for (class, warns) in [
        (None, true),
        (Some(EffectClass::Energize), true),
        (Some(EffectClass::Destructive), true),
        (Some(EffectClass::Unguarded), true),
        (Some(EffectClass::Observe), false),
        (Some(EffectClass::Setpoint), false),
        (Some(EffectClass::Stimulate), false),
        (Some(EffectClass::DeEnergize), false),
    ] {
        assert_eq!(effect_warns(product(class)), warns, "{class:?}");
    }
}

/// Catches a role made up or dropped: the roles are those the observation gives a type, in its
/// order and once each, with that type, then the other roles its channels name.
#[test]
fn the_roles_are_the_observed_ones_with_their_types() {
    let obs = observation(
        vec![
            evidence(EvidenceKind::RoleType, "cooler", Some("demo.fan")),
            evidence(EvidenceKind::SafePosition, "cooler", None),
            evidence(EvidenceKind::RoleType, "k1", Some("relay")),
            evidence(EvidenceKind::RoleType, "cooler", Some("demo.fan")),
        ],
        vec![],
        vec![
            channel("sw", "ch", "1", Some("k1")),
            channel("sw", "ch", "2", Some("aux")),
            channel("sw", "ch", "3", None),
        ],
    );
    let found = roles(KO, &obs);
    assert_eq!(names_of(&found), ["cooler", "k1", "aux"]);
    assert_eq!(
        details_of(&found),
        [Some("타입 demo.fan"), Some("타입 relay"), None]
    );
    assert_eq!(roles(EN, &obs)[0].detail.as_deref(), Some("Type demo.fan"));
}

/// Catches a member the form cannot send offered (an event reading), a declared member left out,
/// and a member without the effect class its type declares for the role.
#[test]
fn the_members_are_the_declared_ones_with_their_effect_classes() {
    let fan = ty("demo.fan@1");
    let reads = members(KO, ManualKind::Read, &fan, None, false);
    assert_eq!(names_of(&reads), ["speed", "state"]);
    assert_eq!(
        details_of(&reads),
        [Some("효과 등급 · observe"), Some("효과 등급 · observe")]
    );
    let verbs = members(KO, ManualKind::Invoke, &fan, None, true);
    assert_eq!(names_of(&verbs), ["set_speed", "start", "stop"]);
    assert_eq!(
        details_of(&verbs),
        [
            Some("효과 등급 · setpoint"),
            Some("효과 등급 · energize"),
            Some("효과 등급 · de_energize"),
        ]
    );
    let relay = ty("relay@1");
    let closed = word("closed");
    assert_eq!(
        details_of(&members(
            EN,
            ManualKind::Invoke,
            &relay,
            Some(&closed),
            true
        )),
        [
            Some("Effect class · de_energize"),
            Some("Effect class · energize"),
            Some("Effect class · energize"),
        ]
    );
    assert_eq!(
        details_of(&members(KO, ManualKind::Invoke, &relay, None, true)),
        [
            Some("효과 등급 · 알 수 없음"),
            Some("효과 등급 · 알 수 없음"),
            Some("효과 등급 · energize"),
        ]
    );
}

/// Catches devices, endpoints or channels made up or dropped: they are what the preflight of the
/// bench files and the last opened bench showed, each once, narrowed by the device and endpoint
/// already named, with the device, endpoint and wired role beside them.
#[test]
fn devices_endpoints_and_channels_are_the_observed_ones() {
    let mut bench = BenchSnapshot::default();
    bench.preflight = Some(Arc::new(observation(
        vec![],
        vec![device("fan", Some("demo.fan_drv")), device("psu", None)],
        vec![],
    )));
    let mut last = observation(
        vec![],
        vec![device("fan", None), device("old", None)],
        vec![
            channel("fan", "ep1", "ep1", None),
            channel("psu", "out", "1", Some("main")),
            channel("psu", "out", "2", None),
            channel("psu", "aux", "1", None),
        ],
    );
    last.closed = true;
    bench.observation = Some(Arc::new(last));
    let devices = devices(KO, &bench);
    assert_eq!(names_of(&devices), ["fan", "psu", "old"]);
    assert_eq!(
        details_of(&devices),
        [Some("드라이버 demo.fan_drv"), None, None]
    );
    let all = endpoints(KO, &bench, "");
    assert_eq!(names_of(&all), ["ep1", "out", "aux"]);
    assert_eq!(
        details_of(&all),
        [Some("장비 fan"), Some("장비 psu"), Some("장비 psu")]
    );
    assert_eq!(names_of(&endpoints(EN, &bench, "psu")), ["out", "aux"]);
    assert_eq!(
        endpoints(EN, &bench, "psu")[0].detail.as_deref(),
        Some("Device psu")
    );
    let out = channels(KO, &bench, "psu", "out");
    assert_eq!(names_of(&out), ["1", "2"]);
    assert_eq!(
        details_of(&out),
        [Some("psu.out · 역할 main"), Some("psu.out")]
    );
    assert_eq!(names_of(&channels(KO, &bench, "psu", "")), ["1", "2", "1"]);
    assert_eq!(
        names_of(&channels(KO, &bench, "", "")),
        ["ep1", "1", "2", "1"]
    );
    assert_eq!(
        channels(EN, &bench, "psu", "out")[0].detail.as_deref(),
        Some("psu.out · Role main")
    );
}

/// Catches a type version or safe position made up or dropped: the types are the registry's, the
/// positions those the type declares, none for a type with one fixed safe state or for a text
/// that names no registered version.
#[test]
fn types_and_safe_positions_are_the_registrys() {
    let reg = demo_snapshot();
    let expected: Vec<String> = reg
        .registry
        .types()
        .iter()
        .map(|t| t.id.to_string())
        .collect();
    let types = types(&reg);
    assert_eq!(names_of(&types), expected);
    assert!(names_of(&types).contains(&"relay@1"));
    let relay = safe_positions(KO, &reg, "relay@1");
    assert_eq!(names_of(&relay), ["open", "closed"]);
    assert_eq!(details_of(&relay), [None, None]);
    let debugger = safe_positions(EN, &reg, "debugger@1");
    assert!(
        debugger
            .iter()
            .any(|o| o.detail.as_deref() == Some("Default"))
    );
    assert!(safe_positions(KO, &reg, "demo.fan@1").is_empty());
    assert!(safe_positions(KO, &reg, "relay").is_empty());
    assert!(safe_positions(KO, &reg, "relay@9").is_empty());
}

/// Catches a search that sorts, keeps names that do not hold the text, misses a name in the
/// other letter case, or marks the wrong part.
#[test]
fn the_search_keeps_the_names_that_hold_the_text_in_order() {
    let offers = [
        Offer {
            name: "set_speed".into(),
            detail: Some("효과 등급 · setpoint".into()),
        },
        Offer {
            name: "start".into(),
            detail: None,
        },
        Offer {
            name: "Speed".into(),
            detail: None,
        },
    ];
    let all = candidates("", &offers);
    assert_eq!(
        all.iter().map(|c| c.label.as_ref()).collect::<Vec<_>>(),
        ["set_speed", "start", "Speed"]
    );
    assert!(all.iter().all(|c| c.matches.is_empty()));
    assert_eq!(all[0].id.as_ref(), "set_speed");
    assert_eq!(all[0].detail.as_deref(), Some("효과 등급 · setpoint"));
    let found = candidates(" SPE ", &offers);
    assert_eq!(
        found
            .iter()
            .map(|c| (c.label.as_ref(), c.matches.clone()))
            .collect::<Vec<_>>(),
        [
            ("set_speed", std::iter::once(4..7).collect::<Vec<_>>()),
            ("Speed", std::iter::once(0..3).collect()),
        ]
    );
    assert!(candidates("ghost", &offers).is_empty());
}

/// FX-UI3 (FR judgment 96 on the FX-MON request 2): on a bench the guard takes a verb of a type of
/// no product pack as `energize` unless its class already puts power on, cannot be undone or
/// cannot be checked; the form says the guard's class beside the declared one and warns by it.
/// A type of a product pack, a read and a class the guard keeps have no guard's class. The demo
/// registry's `demo.fan` is of the pack `demo` (not enabled), the std types of the product pack.
/// Catches the declared class alone for a verb the guard raises (`setpoint` shown as
/// information while the guard takes it as `energize`), a guard's class beside a type of a
/// product pack, and a raised class drawn as information.
#[test]
fn the_guards_class_stands_beside_a_class_it_raises() {
    use EffectClass::*;
    for class in [Observe, Setpoint, Stimulate, DeEnergize] {
        assert_eq!(guard_effect(class, false), Energize, "{class:?}");
        assert_eq!(guard_effect(class, true), class, "{class:?}");
    }
    for class in [Energize, Destructive, Unguarded] {
        assert_eq!(guard_effect(class, false), class, "{class:?}");
        assert_eq!(guard_effect(class, true), class, "{class:?}");
    }
    let registry = demo_snapshot();
    let fan = ty("demo.fan@1");
    let relay = ty("relay@1");
    assert!(!product_type(&registry, &fan));
    assert!(product_type(&registry, &relay));
    let raised = Effect::of_verb(Some(Setpoint), false);
    assert_eq!(
        effect_label(KO, raised),
        "효과 등급 · setpoint · 가드 energize"
    );
    assert_eq!(
        effect_label(EN, raised),
        "Effect class · setpoint · Guard energize"
    );
    assert!(effect_warns(raised));
    assert!(!effect_warns(Effect::of_verb(Some(Setpoint), true)));
    assert_eq!(
        effect_label(KO, Effect::of_verb(Some(Energize), false)),
        "효과 등급 · energize"
    );
    assert_eq!(
        effect_label(KO, Effect::of_verb(None, false)),
        "효과 등급 · 알 수 없음"
    );
    assert_eq!(effect_label(KO, Effect::read()), "효과 등급 · observe");
    assert_eq!(
        details_of(&members(KO, ManualKind::Invoke, &fan, None, false)),
        [
            Some("효과 등급 · setpoint · 가드 energize"),
            Some("효과 등급 · energize"),
            Some("효과 등급 · de_energize · 가드 energize"),
        ]
    );
    assert_eq!(
        details_of(&members(KO, ManualKind::Read, &fan, None, false)),
        [Some("효과 등급 · observe"), Some("효과 등급 · observe")]
    );
}
