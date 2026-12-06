//! The static checks of S2-N9b where the cases of `fixtures/s2/checks/` do not reach
//! (description document, 3.5 and 4.13): the effective period of every observer that has one,
//! the forms of `needs-hold`, `order-on-word` and `window-too-short`, the checks in line order
//! over the file scope and the tests (handles, state pairs, settings, groups), the safe order
//! of a run of several files, and a plan without a profile: a role whose safe state the
//! profile chooses is in the plan as not known and its state pair is not looked at.

use hbs_bench::DutProfile;
use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::std_registry;
use hbs_catalog::{DeviceType, Registry};
use hbs_plan::fixtures::dut_check_order;
use hbs_plan::{
    ObserveMode, ObservedSource, Observer, Plan, PlanInput, PlanNodeKind, RoleSafe, WindowEntry,
    build, render,
};
use hbs_schema::fixtures::{name, type_id};
use hbs_schema::{DiagnosticData, Nanos, UnitTable};

use super::support::{Declarations, at, binding_of, every_node, plan_nodes, written};

const MS: u64 = 1_000_000;

/// The plan of `text` with the std pack and `ecu_a`.
fn ecu_a(text: &str) -> (super::support::FileOf, Plan) {
    let file = written(text, 'a');
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    (file, plan)
}

/// `(line, mode, effective period)` of every observer of the plan's windows and `watch` lines,
/// in plan order, the `watch` lines first in each test.
fn periods(plan: &Plan) -> Vec<(u32, ObserveMode, Option<Nanos>)> {
    let period = |observer: &Observer| match &observer.observation.source {
        ObservedSource::Reading(reading) => reading.effective_period,
        _ => None,
    };
    let mut found = Vec::new();
    for test in plan.tests() {
        for watch in &test.watches {
            found.push((watch.step.line, watch.mode, period(watch)));
        }
    }
    for node in plan_nodes(plan) {
        let windows = match &node.kind {
            PlanNodeKind::Invoke(invoke) => invoke.windows.clone(),
            PlanNodeKind::Call(call) => call.windows.clone(),
            PlanNodeKind::Start(start) => start.windows.clone(),
            PlanNodeKind::Window(window) => vec![window.clone()],
            _ => Vec::new(),
        };
        for window in &windows {
            for entry in &window.entries {
                if let WindowEntry::Observer(observer) = entry {
                    found.push((observer.step.line, observer.mode, period(observer)));
                }
            }
        }
    }
    found
}

/// Section 3.5: a polled level observer is sampled beside the polled level observers of its
/// role in the windows of its line and in the test's `watch` lines; a `wait until` beside the
/// `watch` lines; a `watch` beside the other `watch` lines and the most one line holds. An
/// event, a window's `let` and a read outside a window have none.
/// Catches: a count over every window of the test, a count of every role, the `watch` lines
/// left out, an event counted, a `wait until` without the estimate.
#[test]
fn every_sampled_level_has_its_effective_period() {
    let (file, plan) = ecu_a(
        "uses supply main\nuses console uart\ntest T\n  watch always main.output == on\n  main.set voltage=12V limit=2A\n  main.on\n    within 1 s\n      expect main.voltage in 11 V .. 13 V for 200 ms\n      expect uart.line contains \"OK\"\n      let level = main.current\n    within 2 s\n      expect main.current < 1 A for 200 ms\n  wait until main.output == on timeout 1 s\n  expect main.voltage > 1 V\n  teardown\n    main.off\n",
    );
    assert!(binding_of(&plan, &file.document).is_empty());
    let ms = |count: u64| Some(Nanos(count * 100 * MS));
    assert_eq!(
        periods(&plan),
        [
            // The watch: one watch of `main` and the two of line 6's windows.
            (4, ObserveMode::Always, ms(3)),
            // Line 6's windows: two observers of `main` and the watch.
            (8, ObserveMode::Expect, ms(3)),
            (9, ObserveMode::Expect, None),
            (12, ObserveMode::Expect, ms(3)),
        ]
    );
    let body = &plan.tests()[0].body;
    let PlanNodeKind::WaitUntil { observation, .. } = &body[2].kind else {
        panic!("line 13 is the wait until");
    };
    let ObservedSource::Reading(reading) = &observation.source else {
        panic!("the wait until reads main.output");
    };
    assert_eq!(reading.effective_period, ms(2));
    let PlanNodeKind::Check(observation) = &body[3].kind else {
        panic!("line 14 is a check");
    };
    let ObservedSource::Reading(reading) = &observation.source else {
        panic!("the check reads main.voltage");
    };
    assert_eq!(reading.effective_period, None);
}

/// Design 6.9 and 4.12: `needs-hold` is an `expect` without `for` in a window that holds a
/// polled level against a range or an order, on the line's node range; its words name a hold
/// of two effective periods. An `always`, a held `expect`, an equality, an event and a check
/// outside a window get none.
/// Catches: the warning on `always`, on a held line, on `==`, on an event or outside a window;
/// a hold in the words that is not two effective periods.
#[test]
fn needs_hold_is_an_expect_without_for_on_a_level_by_range_or_order_in_a_window() {
    let (file, plan) = ecu_a(
        "uses supply main\nuses console uart\ntest T\n  main.set voltage=12V limit=2A\n  main.on\n    within 1 s\n      expect main.voltage in 11 V .. 13 V\n      expect main.current > 0.1 A\n      always main.voltage in 11 V .. 13 V\n      expect main.voltage in 11 V .. 13 V for 200 ms\n      expect main.output == on\n  uart.send_line text=\"x\"\n    within 1 s\n      expect uart.line contains \"OK\"\n  expect main.voltage in 11 V .. 13 V\n  teardown\n    main.off\n",
    );
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(7, "expect main.voltage in 11 V .. 13 V", "needs-hold"),
            at(8, "expect main.current > 0.1 A", "needs-hold"),
            at(9, "always", "window-from-send"),
        ]
    );
    // Five polled observers of `main` in line 5's window: 500 ms each, a hold of 1 s.
    let words: Vec<&str> = plan
        .diagnostics()
        .iter()
        .filter(|found| found.kind.0 == "needs-hold")
        .map(|found| found.message_in(hbs_schema::language::Language::Korean))
        .collect();
    assert_eq!(
        words,
        [
            "`main.voltage` 읽기는 레벨이다. 범위를 한 번 스치기만 해도 통과한다. `expect … for 1 s` 또는 `always`를 써라.",
            "`main.current` 읽기는 레벨이다. 범위를 한 번 스치기만 해도 통과한다. `expect … for 1 s` 또는 `always`를 써라.",
        ]
    );
}

/// 4.13.1: an order or a range on an enumeration, a text or a `bool` is `order-on-word` on the
/// operator or on `in`, wherever the condition stands (a check, a window, a slot of a word),
/// and the line has no node. An equality and an order on a number bind.
/// Catches: the check only on `<` or only on a reading, a range on the wrong token, a node
/// kept for such a line.
#[test]
fn an_order_or_a_range_on_a_word_a_text_or_a_bool_is_order_on_word() {
    let (file, plan) = ecu_a(
        "uses supply main\nuses console uart\ntest T\n  expect main.output >= on\n  expect main.output in off .. on\n  let state = main.output\n  expect $state < tripped\n  uart.send_line text=\"x\"\n    within 1 s\n      expect uart.line > \"A\"\n  expect main.output != off\n  expect main.voltage <= 13 V\n",
    );
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(4, ">=", "order-on-word"),
            at(5, "in", "order-on-word"),
            at(7, "<", "order-on-word"),
            at(10, ">", "order-on-word"),
        ]
    );
    let lines: Vec<u32> = plan.tests()[0]
        .body
        .iter()
        .map(|node| node.step.line)
        .collect();
    assert_eq!(lines, [6, 8, 11, 12]);
    let PlanNodeKind::Invoke(send) = &plan.tests()[0].body[1].kind else {
        panic!("line 8 is the send");
    };
    assert!(send.windows[0].entries.is_empty());
}

/// The std pack with `supply@1`'s `on` declaring a typical latency of 200 ms.
fn registry_with_typical() -> Registry {
    let types: Vec<DeviceType> = std_registry()
        .types()
        .iter()
        .cloned()
        .map(|mut kind| {
            if kind.id == type_id("supply", 1)
                && let Some(on) = kind.verbs.iter_mut().find(|verb| verb.name == name("on"))
            {
                on.typical = Some(Nanos(200 * MS));
            }
            kind
        })
        .collect();
    match Registry::new(types, UnitTable::product()) {
        Ok(registry) => registry,
        Err(error) => panic!("the std types: {error:?}"),
    }
}

/// 4.13.1 and 4.13.7 item 6: a window is too short when one length it can have (`T`, or
/// `T - D`, and each listed value of a loop variable) is below the verb's typical latency or
/// an observer's effective period; equal is enough; once per window, on the `within` line.
/// Catches: `T` taken for the length of a delayed window, equal taken as too short, the
/// typical latency not compared, the listed values not looked at, two findings for a window.
#[test]
fn a_window_shorter_than_the_latency_or_the_sampling_is_window_too_short() {
    let file = written(
        "uses supply main\ntest T\n  main.set voltage=12V limit=2A\n  main.on\n    within 150 ms\n  main.off\n  main.on\n    within 200 ms\n  main.off\n  main.on\n    within 950 ms .. 1 s\n      expect main.output == on\n      expect main.voltage > 1 V for 0 s\n    within 900 ms .. 1 s\n      expect main.output == on\n  main.off\n  for each t in 100 ms, 1 s\n    main.on\n      within $t\n        expect main.output == on\n        expect main.voltage > 1 V for 0 s\n    main.off\n",
        'a',
    );
    let declarations = Declarations {
        registry: registry_with_typical(),
        run: dut_ecu_a(),
        listed: Vec::new(),
    };
    let plan = declarations.build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            // 150 ms below the typical 200 ms; 200 ms is enough.
            at(5, "within 150 ms", "window-too-short"),
            // 50 ms and 100 ms open, below the 300 ms of the line's three observers.
            at(11, "within 950 ms .. 1 s", "window-too-short"),
            at(14, "within 900 ms .. 1 s", "window-too-short"),
            // `100 ms` of the two values is below the typical 200 ms.
            at(19, "within $t", "window-too-short"),
        ]
    );
}

/// 4.13.1: handles in line order. A `stop` of a stopped handle is `stop-without-start`; an
/// `attach` takes a stopped one. A test starts from the state the file `setup` leaves, so a
/// handle the file `setup` starts is held in each test, and the file `teardown` sees it as the
/// file `setup` left it. A handle the file scope still holds at its end is `left-held` on its
/// name, once.
/// Catches: a second `stop` taken, `attach` refused after a stop, one test's stop seen by the
/// next or by the file `teardown`, the file scope's handle not reported or reported per test.
#[test]
fn handles_are_checked_in_line_order_over_the_file_scope_and_the_tests() {
    let (file, plan) = ecu_a(
        "uses console uart\nsetup\n  start uart.capture as log\n  start uart.capture as spare\nteardown\n  stop log\ntest One\n  stop spare\n  stop spare\n  attach spare\ntest Two\n  stop spare\n",
    );
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(4, "spare", "left-held"),
            at(9, "spare", "stop-without-start"),
        ]
    );
    let one: Vec<u32> = plan.tests()[0]
        .body
        .iter()
        .map(|node| node.step.line)
        .collect();
    assert_eq!(one, [8, 10]);
    assert_eq!(plan.tests()[1].body.len(), 1);
}

/// 4.13.1, the `left-held` row: a state pair a test takes and does not let go is `left-held`
/// on the taking line at the test's end; one the file `setup` takes is the file scope's (a
/// test that lets it go does not let it go for the file); a group must stop the handles it
/// starts, but the pairs it takes are its caller's. A group called twice says its findings
/// once.
/// Catches: a holding reported at every test end, a test's release counted for the file, a
/// group's pair reported at the group's end, a group handle not reported, reported twice.
#[test]
fn state_pairs_and_handles_are_left_held_at_the_end_of_their_scope() {
    let (file, plan) = ecu_a(
        "uses supply main\nuses relay ign\nuses console uart\nsetup\n  main.set voltage=12V limit=2A\n  main.on\ngroup cycle\n  param sw relay\n  param con console\n  sw.close\n  start con.capture as trace\ntest One\n  main.off\n  call cycle sw=ign con=uart\n  ign.open\ntest Two\n  call cycle sw=ign con=uart\n",
    );
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            // The file scope's `main.on`: test One's `main.off` is that test's.
            at(6, "main.on", "left-held"),
            // The group's `sw.close` is left held by test Two (test One lets it go).
            at(10, "sw.close", "left-held"),
            // The group's handle, once for both calls.
            at(11, "trace", "left-held"),
        ]
    );
}

/// 4.13.1 and 4.13.7 item 2: `energize-unset` in line order. A setting of the file `setup`
/// counts for every test; a setting line whose verb resolved counts though it keeps no node; a
/// test's setting is not another test's.
/// Catches: the file `setup` not seen by a test, an unbound setting not counted, one test's
/// setting seen by the next.
#[test]
fn energize_unset_looks_at_the_settings_before_the_line_in_its_order() {
    let (file, plan) = ecu_a(
        "uses supply main\nuses relay ign\nsetup\n  ign.close\nteardown\n  ign.open\ntest Set\n  main.set voltage=12V limit=2\n  main.on\n  main.off\ntest Unset\n  main.on\n  main.off\n",
    );
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(8, "2", "unit-missing"),
            at(12, "main.on", "energize-unset"),
        ]
    );
}

/// 4.13.1: `safe-order-unknown` is the run's: in a run of two files it stands once, on the
/// first file; `safe-order-incomplete` stands on the file that bound the role first.
/// Catches: the profile's names reported on every file of a run.
#[test]
fn the_safe_order_of_a_run_is_said_once() {
    let first = written("uses supply main\ntest A\n  main.off\n", 'a');
    let second = written("uses supply main\ntest B\n  main.off\n", 'b');
    let declarations = Declarations {
        registry: std_registry(),
        run: dut_check_order(),
        listed: Vec::new(),
    };
    let plan = declarations.build_run(&[&[first.source()], &[second.source()]]);
    let first_file: Vec<(&str, &DiagnosticData)> = plan
        .diagnostics()
        .iter()
        .map(|found| (found.kind.0, &found.data))
        .collect();
    assert_eq!(
        first_file,
        [(
            "safe-order-unknown",
            &DiagnosticData::SafeOrder {
                profile: name("check_order"),
                role: name("fan"),
            }
        )]
    );
    assert!(plan.foreign_diagnostics().is_empty());
}

/// Description document 4.10 item 18 (S2-C decisions 35 item 3): without a profile, a role
/// whose type chooses its position by the profile and has no default is in the plan with its
/// type and a safe state not known; the plan text says so. Its state pair is not looked at
/// (`left-held`, 4.13 the head), while `stimulus-unconfirmed` stands: no group is guaranteed.
/// Catches: the role left out, a made-up position or safe verb, a `left-held` on `ign.close`.
#[test]
fn without_a_profile_a_role_whose_position_the_profile_chooses_is_not_known() {
    let file = written(
        "uses relay ign\nuses console uart\ntest T\n  ign.close\n    within 0 s .. 1 s\n      never uart.line contains \"PANIC\"\n",
        'a',
    );
    let registry = std_registry();
    let plan = build(&PlanInput {
        files: &[file.source()],
        pack_groups: &[],
        registry: &registry,
        dut: None,
        listed: &[],
    });
    let ign = &plan.roles()[0];
    assert_eq!(
        (&ign.role, &ign.type_id, &ign.position, &ign.safe),
        (
            &name("ign"),
            &type_id("relay", 1),
            &None,
            &RoleSafe::NotKnown
        )
    );
    assert_eq!(ign.reach(), None);
    assert!(render(&plan).contains("\nrole ign relay@1 safe unknown\n"));
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(6, "never", "stimulus-unconfirmed")]
    );
    assert!(plan.into_runnable().is_err());
}

/// 4.13.1: an `unguarded` verb needs `<role>.<verb>` in the profile's `allow_unguarded`; the
/// line keeps its node and the plan does not run. Without a profile it is not looked at.
/// Catches: the allowance matched by the verb alone or by the role alone, a node dropped.
#[test]
fn an_unguarded_verb_needs_its_allowance_in_the_profile() {
    let text = "uses raw link\ntest T\n  link.send data=hex\"01\"\n  link.query data=hex\"02\"\n";
    let file = written(text, 'a');
    let mut profile: DutProfile = hbs_plan::fixtures::dut_check_roles();
    profile
        .allow_unguarded
        .retain(|allowed| allowed.verb == name("send"));
    let declarations = Declarations {
        registry: std_registry(),
        run: profile,
        listed: Vec::new(),
    };
    let plan = declarations.build(&[file.source()], &[]);
    // `link` is no role of the safe order of `check_roles`, and `raw@1` has no energizing verb.
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(4, "link.query", "unguarded-not-allowed")]
    );
    assert_eq!(every_node(&plan.tests()[0].body).len(), 2);
    let registry = std_registry();
    let without = build(&PlanInput {
        files: &[file.source()],
        pack_groups: &[],
        registry: &registry,
        dut: None,
        listed: &[],
    });
    assert!(binding_of(&without, &file.document).is_empty());
}
