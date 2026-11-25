//! FX-UI3 (FR judgment 96 on the FX-MON request 2): the monitor says beside a verb's declared
//! effect class the class the bench guard takes the manual call as (`hbs_view_monitor::
//! guard_effect`). That rule is the engine's, which neither the monitor nor this crate may
//! depend on (`layers.json`): the guard of a manual request is `guard::bench_effect(declared,
//! !ask.access.product_type)` (`hbs_engine/src/manual.rs`), whose rule raises a class that is not
//! a power class (`session::power_effect`) to `energize` for an untrusted type, and a type is
//! trusted when its pack is a product pack (`run.rs`). This test reads those lines of the engine's
//! source as they are in the repository, when it runs, and holds the monitor's function to what
//! they say for every class.

use std::path::{Path, PathBuf};

use hbs_schema::EffectClass;

fn engine_source(file: &str) -> String {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("hbs_engine")
        .join("src")
        .join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The text of the function that starts with `head` in `source`, up to its closing brace at the
/// start of a line, its white space made single spaces.
fn function(source: &str, head: &str) -> String {
    let start = source
        .find(head)
        .unwrap_or_else(|| panic!("{head} is not in the source"));
    let length = source[start..]
        .find("\n}\n")
        .unwrap_or_else(|| panic!("{head} has no end"));
    source[start..start + length + 2]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

const ALL: [EffectClass; 7] = [
    EffectClass::Observe,
    EffectClass::Setpoint,
    EffectClass::Stimulate,
    EffectClass::Energize,
    EffectClass::DeEnergize,
    EffectClass::Destructive,
    EffectClass::Unguarded,
];

/// Catches the monitor's rule and the engine's guard apart: a class the engine raises and the
/// monitor does not (or the reverse), the engine's untrusted flag for a manual request changed,
/// or its trust read from anything but the product pack. When the engine's lines change, this
/// test fails until the monitor follows.
#[test]
fn the_guard_class_is_the_engines_bench_effect() {
    let guard = engine_source("guard.rs");
    assert_eq!(
        function(&guard, "pub(crate) fn bench_effect("),
        "pub(crate) fn bench_effect(declared: EffectClass, untrusted: bool) -> EffectClass { \
         if untrusted && !crate::session::power_effect(declared) { EffectClass::Energize } \
         else { declared } }"
    );
    let session = engine_source("session.rs");
    let power = function(&session, "pub(crate) fn power_effect(");
    let raised_by_the_engine = |class: EffectClass| {
        !power.contains(&format!("EffectClass::{class:?} "))
            && !power.contains(&format!("EffectClass::{class:?})"))
    };
    assert!(
        power.starts_with(
            "pub(crate) fn power_effect(effect: EffectClass) -> bool { matches!( effect,"
        ),
        "{power}"
    );
    let manual = engine_source("manual.rs");
    assert!(
        manual.contains("guard::bench_effect(declared, !ask.access.product_type)"),
        "the manual request's guard"
    );
    let run = engine_source("run.rs");
    let trusted = run.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        trusted.contains(
            "product_type: self .registry .pack_of_type(&kind.id) .is_some_and(|pack| pack.state == hbs_catalog::PackState::Product)"
        ),
        "the trust of a type"
    );
    for class in ALL {
        let raised = raised_by_the_engine(class);
        assert_eq!(
            hbs_view_monitor::guard_effect(class, false),
            if raised { EffectClass::Energize } else { class },
            "{class:?} on a type of no product pack"
        );
        assert_eq!(
            hbs_view_monitor::guard_effect(class, true),
            class,
            "{class:?} on a type of a product pack"
        );
    }
    // The engine's power classes, read: the three the monitor keeps.
    let kept: Vec<EffectClass> = ALL
        .into_iter()
        .filter(|class| !raised_by_the_engine(*class))
        .collect();
    assert_eq!(
        kept,
        [
            EffectClass::Energize,
            EffectClass::Destructive,
            EffectClass::Unguarded
        ]
    );
}
