//! The declarations this stage's engine does not honour (description document, section 16.2
//! item 3): a declared safe order, a member of a capability group, a verb of a state pair that
//! takes a holding, a "not known" word on a field a condition reads, `[identify]` with a
//! `destructive` call, and `allow_unguarded` naming a call. Each is `NotInThisStage` where a
//! run meets it, the same plan without it is taken, and each comes before the fit (item 4).

use hbs_bench::fixtures::dut_board_a;
use hbs_bench::{DutProfile, UnguardedRef};
use hbs_catalog::fixtures::{registry_std, supply_v1};
use hbs_catalog::{DeviceType, EffectDecl, Reading, Registry, Verb};
use hbs_engine::EngineError;
use hbs_plan::RunnablePlan;
use hbs_plan::fixtures::runnable_pass;
use hbs_schema::EffectClass;
use hbs_schema::fixtures::name;
use hbs_script::parse_condition;

use super::{answer, misfit, registry_of};
use crate::lines::runnable_of;

/// A plan whose lines neither call the safe verb `off` nor read the confirm reading `output`:
/// the end safing alone sends the one and reads the other.
const SET_ONLY: &str = "uses supply main\n\ntest Set only\n  main.set voltage=12V limit=2A\n";
/// A plan whose one line is the safe verb of `supply@1`.
const OFF_ONLY: &str = "uses supply main\n\ntest Off only\n  main.off\n";
/// A plan that reads `voltage` outside a window and nothing in a window.
const CHECK_ONLY: &str =
    "uses supply main\n\ntest Check only\n  expect main.voltage in 11 V .. 13 V\n";
/// A plan that reads one field of the two-field reading `setpoint`.
const FIELD_ONLY: &str =
    "uses supply main\n\ntest Field only\n  expect main.setpoint.voltage in 11 V .. 13 V\n";

const OK: Result<(), EngineError> = Ok(());
const LATER: Result<(), EngineError> = Err(EngineError::NotInThisStage);

/// The plan of `text`, built against `supply@1` of stage 1 and `board_a`.
fn plan(text: &str) -> RunnablePlan {
    runnable_of(text, &registry_std(), &dut_board_a())
}

/// `supply@1` of stage 1 with `change` made to it.
fn supply_with(change: impl FnOnce(&mut DeviceType)) -> Registry {
    let mut kind = supply_v1();
    change(&mut kind);
    registry_of(kind)
}

fn verb_mut<'k>(kind: &'k mut DeviceType, verb: &str) -> &'k mut Verb {
    match kind
        .verbs
        .iter_mut()
        .find(|candidate| candidate.name.as_str() == verb)
    {
        Some(found) => found,
        None => panic!("supply@1 has the verb {verb}"),
    }
}

fn reading_mut<'k>(kind: &'k mut DeviceType, reading: &str) -> &'k mut Reading {
    match kind
        .readings
        .iter_mut()
        .find(|candidate| candidate.name.as_str() == reading)
    {
        Some(found) => found,
        None => panic!("supply@1 has the reading {reading}"),
    }
}

/// `supply@1` of stage 1 with the verb or reading `member` in the capability group `extra`.
fn in_a_group(member: &str) -> Registry {
    supply_with(|kind| {
        let group = Some(name("extra"));
        if let Some(verb) = kind
            .verbs
            .iter_mut()
            .find(|candidate| candidate.name.as_str() == member)
        {
            verb.group = group;
        } else {
            reading_mut(kind, member).group = group;
        }
    })
}

/// `supply@1` of stage 1 whose verbs `verbs` are the state pair `output`.
fn paired(verbs: &[&str]) -> Registry {
    supply_with(|kind| {
        for verb in verbs {
            verb_mut(kind, verb).pair = Some(name("output"));
        }
    })
}

/// `supply@1` of stage 1 whose field `field` of the reading `reading` declares the "not known"
/// word `unknown`.
fn not_known(reading: &str, field: &str) -> Registry {
    supply_with(|kind| {
        let found = reading_mut(kind, reading);
        match found
            .fields
            .iter_mut()
            .find(|candidate| candidate.name.as_str() == field)
        {
            Some(found) => found.not_known = vec![name("unknown")],
            None => panic!("{reading} has the field {field}"),
        }
    })
}

/// `supply@1` of stage 1 whose `on` has the effect `effect`.
fn on_as(effect: EffectDecl) -> Registry {
    supply_with(|kind| verb_mut(kind, "on").effect = effect)
}

/// `dut` with one `[identify]` condition.
fn identified(mut dut: DutProfile) -> DutProfile {
    match parse_condition("main.output == off") {
        Ok(condition) => dut.identify = vec![condition],
        Err(error) => panic!("an identity condition: {error:?}"),
    }
    dut
}

/// `dut` whose `allow_unguarded` names `<role>.<vendor>.<verb>`.
fn allowing(mut dut: DutProfile, role: &str, vendor: Option<&str>, verb: &str) -> DutProfile {
    dut.allow_unguarded = vec![UnguardedRef {
        role: name(role),
        vendor: vendor.map(name),
        verb: name(verb),
    }];
    dut
}

/// A profile that declares a safe order: this engine safes in the stage-1 order only, so it
/// does not take the run. The same plan and profile without the order fit.
#[test]
fn a_declared_safe_order_is_not_in_this_stage() {
    assert_eq!(answer(runnable_pass(), registry_std(), dut_board_a()), OK);
    let mut ordered = dut_board_a();
    ordered.safe_order = Some(vec![name("main")]);
    assert_eq!(answer(runnable_pass(), registry_std(), ordered), LATER);
}

/// A member of a capability group that the run calls of a role (a verb of a line, the safe
/// verb, a reading of a window or a check, the confirm reading, a reading before a verb) is not
/// in this stage: this engine's guard has no group check. A group member the run does not call
/// changes nothing. `SET_ONLY` calls the safe verb and reads the confirm reading only in the end
/// safing. Catches: a check that leaves out the safe verb or the confirm reading, or that looks
/// at members the run does not call.
#[test]
fn a_member_of_a_capability_group_the_run_calls_is_not_in_this_stage() {
    for member in [
        "set", "on", "off", "current", "voltage", "output", "setpoint",
    ] {
        assert_eq!(
            answer(runnable_pass(), in_a_group(member), dut_board_a()),
            LATER,
            "{member} in a group"
        );
    }
    assert_eq!(answer(plan(SET_ONLY), registry_std(), dut_board_a()), OK);
    for member in ["off", "output"] {
        assert_eq!(
            answer(plan(SET_ONLY), in_a_group(member), dut_board_a()),
            LATER,
            "{member} in a group, met by the end safing only"
        );
    }
    for member in ["on", "current", "voltage", "setpoint"] {
        assert_eq!(
            answer(plan(SET_ONLY), in_a_group(member), dut_board_a()),
            OK,
            "{member} in a group, not called"
        );
    }
    let uncalled = supply_with(|kind| {
        let mut extra = verb_mut(kind, "off").clone();
        extra.name = name("extra_off");
        extra.group = Some(name("extra"));
        kind.verbs.push(extra);
    });
    assert_eq!(answer(runnable_pass(), uncalled, dut_board_a()), OK);
}

/// A line that calls a verb of a state pair other than the role's safe verb takes a holding
/// (section 16.10 H1), which this engine does not release at the end of the scope (H2): not in
/// this stage. A line that calls the safe verb of the pair takes none, and a pair verb no line
/// calls changes nothing. Catches: an engine that takes the pair and leaves the holding, a
/// check that counts the safe verb as a holder, a check of verbs no line calls.
#[test]
fn a_verb_of_a_state_pair_that_takes_a_holding_is_not_in_this_stage() {
    assert_eq!(
        answer(runnable_pass(), paired(&["on", "off"]), dut_board_a()),
        LATER
    );
    assert_eq!(
        answer(plan(OFF_ONLY), paired(&["on", "off"]), dut_board_a()),
        OK
    );
    assert_eq!(
        answer(plan(SET_ONLY), paired(&["on", "off"]), dut_board_a()),
        OK
    );
    assert_eq!(answer(runnable_pass(), paired(&["off"]), dut_board_a()), OK);
}

/// A field a condition of the run reads that declares a "not known" word: this engine would
/// compare that word as a plain word, where the stage-2 engine judges the line inconclusive
/// and the end state never failed (sections 16.5 L5 and 16.12). Each place is met alone: a
/// window line (`voltage` in `pass`), a check outside a window, the confirm reading of the end
/// safing (`SET_ONLY`), and one field of a two-field reading. A field no condition reads, and
/// a reading read only as a precondition (`setpoint` before `on`, held against limits and not
/// judged by a condition), change nothing. Catches: a check that leaves out one of the places,
/// one that looks at every field of the reading, one that looks at precondition readings.
#[test]
fn a_field_with_a_not_known_word_that_a_condition_reads_is_not_in_this_stage() {
    assert_eq!(
        answer(
            runnable_pass(),
            not_known("voltage", "voltage"),
            dut_board_a()
        ),
        LATER
    );
    assert_eq!(
        answer(
            plan(CHECK_ONLY),
            not_known("voltage", "voltage"),
            dut_board_a()
        ),
        LATER
    );
    assert_eq!(
        answer(plan(SET_ONLY), not_known("output", "output"), dut_board_a()),
        LATER
    );
    assert_eq!(
        answer(
            plan(SET_ONLY),
            not_known("voltage", "voltage"),
            dut_board_a()
        ),
        OK
    );
    assert_eq!(
        answer(
            plan(FIELD_ONLY),
            not_known("setpoint", "voltage"),
            dut_board_a()
        ),
        LATER
    );
    assert_eq!(
        answer(
            plan(FIELD_ONLY),
            not_known("setpoint", "limit"),
            dut_board_a()
        ),
        OK
    );
    for field in ["voltage", "limit"] {
        assert_eq!(
            answer(runnable_pass(), not_known("setpoint", field), dut_board_a()),
            OK,
            "setpoint.{field} read as a precondition only"
        );
    }
}

/// A profile with `[identify]` and a line that calls a `destructive` verb: this engine refuses
/// the call `effect_refused` and reads no identity, where the stage-2 guard checks the identity
/// (section 16.11 items 1 and 7). Without `[identify]` both refuse the call alike, and without a
/// `destructive` call `[identify]` is never read. A verb whose effect depends on the role's
/// position counts with either class. Catches: an engine that takes `[identify]` and refuses,
/// a check that does not look at the effect, or only at a fixed one.
#[test]
fn identify_with_a_destructive_call_is_not_in_this_stage() {
    let destructive = || on_as(EffectDecl::Always(EffectClass::Destructive));
    assert_eq!(
        answer(runnable_pass(), destructive(), identified(dut_board_a())),
        LATER
    );
    assert_eq!(answer(runnable_pass(), destructive(), dut_board_a()), OK);
    assert_eq!(
        answer(runnable_pass(), registry_std(), identified(dut_board_a())),
        OK
    );
    assert_eq!(
        answer(plan(SET_ONLY), destructive(), identified(dut_board_a())),
        OK
    );
    let by_side = on_as(EffectDecl::BySafeSide {
        toward_safe: EffectClass::DeEnergize,
        otherwise: EffectClass::Destructive,
    });
    assert_eq!(
        answer(runnable_pass(), by_side, identified(dut_board_a())),
        LATER
    );
}

/// A profile whose `allow_unguarded` names an `unguarded` verb a line calls: this engine
/// refuses the call `effect_refused`, where the stage-2 guard lets it through (section 16.11
/// item 1). An entry of another verb, of another role or of a vendor verb, and an entry that
/// names a verb that is not `unguarded`, change nothing. Catches: an engine that takes the
/// allowance and refuses, an entry matched on the verb alone, the effect not looked at.
#[test]
fn allow_unguarded_naming_a_call_is_not_in_this_stage() {
    let unguarded = || on_as(EffectDecl::Always(EffectClass::Unguarded));
    let board = dut_board_a;
    assert_eq!(
        answer(
            runnable_pass(),
            unguarded(),
            allowing(board(), "main", None, "on")
        ),
        LATER
    );
    assert_eq!(answer(runnable_pass(), unguarded(), board()), OK);
    for (role, vendor, verb) in [
        ("main", None, "set"),
        ("aux", None, "on"),
        ("main", Some("acme"), "on"),
    ] {
        assert_eq!(
            answer(
                runnable_pass(),
                unguarded(),
                allowing(board(), role, vendor, verb)
            ),
            OK,
            "{role}.{vendor:?}.{verb}"
        );
    }
    assert_eq!(
        answer(
            runnable_pass(),
            registry_std(),
            allowing(board(), "main", None, "on")
        ),
        OK
    );
}

/// Every declaration of item 3 is `NotInThisStage` before the fit (item 4): given a profile
/// whose role does not fit (`ContextMismatch` without the declaration), the answer is still
/// `NotInThisStage`. Catches: the declaration check after the fit.
#[test]
fn the_declarations_come_before_the_fit() {
    let mismatch = Err(EngineError::ContextMismatch { role: name("main") });
    assert_eq!(answer(runnable_pass(), registry_std(), misfit()), mismatch);
    let mut ordered = misfit();
    ordered.safe_order = Some(vec![name("main")]);
    let cases: [(&str, Registry, DutProfile); 6] = [
        ("safe order", registry_std(), ordered),
        ("group", in_a_group("on"), misfit()),
        ("pair", paired(&["on", "off"]), misfit()),
        ("not known", not_known("output", "output"), misfit()),
        (
            "identify",
            on_as(EffectDecl::Always(EffectClass::Destructive)),
            identified(misfit()),
        ),
        (
            "allow_unguarded",
            on_as(EffectDecl::Always(EffectClass::Unguarded)),
            allowing(misfit(), "main", None, "on"),
        ),
    ];
    for (declaration, registry, dut) in cases {
        assert_eq!(
            answer(runnable_pass(), registry, dut),
            LATER,
            "{declaration}"
        );
    }
}
