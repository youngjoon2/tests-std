//! Package CALC-G (ADR 0059; `hbs_plan.md` 8 and 18.3, P2-C): the calc commands in the editor's
//! completion and the command panel's form. A `call` names the code commands after the groups;
//! the value of a `let` or an `expect` outside a window names the code commands of one output;
//! a call's arguments are completed as a member's, an argument that follows another (`like:a`)
//! by the dimension the followed argument's written value has, a `quantity` by any unit, a
//! `unit` by the table's units; a `let` of a call has its output's type. A `let` whose value is
//! a call's output has that call's form. The registry is the hand calc shape of the `calc`
//! scenarios. Each test names its slip.

use hbs_catalog::{CommandId, Registry};
use hbs_plan::{
    CallOrigin, CandidateKind, Completion, CompletionInput, FormAnswer, FormCommand, PlanInput,
    ProcedureLayers, complete, form,
};
use hbs_schema::ValueType;
use hbs_schema::fixtures::{name, type_name};

use super::calc::calc_registry;
use super::support::written;

/// The completion at the end of `text`, without a profile.
fn completion_at_end(text: &str, registry: &Registry) -> Completion {
    let file = written(text, 'c');
    complete(&CompletionInput {
        files: &[file.source()],
        file: 0,
        offset: text.len(),
        pack_groups: &[],
        registry,
        dut: None,
        layers: ProcedureLayers::default(),
    })
}

/// The labels of the candidates of `kind`.
fn labels(completion: &Completion, kind: CandidateKind) -> Vec<String> {
    completion
        .candidates
        .iter()
        .filter(|candidate| candidate.kind == kind)
        .map(|candidate| candidate.label.clone())
        .collect()
}

/// The units of the registry's table (the product's and the packs' units) whose symbol starts
/// with `typed`, in the table's order.
fn units_starting(registry: &Registry, typed: &str) -> Vec<String> {
    registry
        .units()
        .units()
        .iter()
        .filter(|unit| unit.symbol.starts_with(typed))
        .map(|unit| unit.symbol.clone())
        .collect()
}

/// After `call` the code commands follow the groups, each with its kind; in the value of a
/// `let` and of an `expect` only those of one output (`lab.split` has two: the binding gives no
/// one value of it, `call-output-unavailable`). In a window, after `wait until` and after
/// `watch` no command: a call's output has no sample instants (`source-not-sampled`). The
/// slips: code commands missing from a `call` (before CALC-G only groups), a command of two
/// outputs offered as a value, a call offered where the binding refuses it.
#[test]
fn a_call_names_the_code_commands_and_a_value_those_of_one_output() {
    let registry = calc_registry();
    let all = ["lab.diff", "lab.bits", "lab.capture", "lab.split"];
    let valued = ["lab.diff", "lab.bits", "lab.capture"];
    let call = completion_at_end("test T\n  call ", &registry);
    let mut commands = labels(&call, CandidateKind::Command);
    commands.sort();
    let mut expected: Vec<String> = all.map(str::to_owned).to_vec();
    expected.sort();
    assert_eq!(commands, expected);
    // The commands come after every group.
    let first = call
        .candidates
        .iter()
        .position(|candidate| candidate.kind == CandidateKind::Command);
    assert!(
        call.candidates
            .iter()
            .skip(first.unwrap_or(0))
            .all(|candidate| candidate.kind == CandidateKind::Command),
        "{call:#?}"
    );
    for text in ["test T\n  let x = call ", "test T\n  expect call "] {
        let mut commands = labels(&completion_at_end(text, &registry), CandidateKind::Command);
        commands.sort();
        let mut expected: Vec<String> = valued.map(str::to_owned).to_vec();
        expected.sort();
        assert_eq!(commands, expected, "{text}");
    }
    assert_eq!(
        labels(
            &completion_at_end("test T\n  let x = call lab.d", &registry),
            CandidateKind::Command
        ),
        ["lab.diff"]
    );
    for text in [
        "uses supply main\ntest T\n  main.on\n    within 1 s\n      let x = call ",
        "uses supply main\ntest T\n  main.on\n    within 1 s\n      expect call ",
        "test T\n  wait until call ",
        "test T\n  watch always call ",
        "test T\n  always call ",
    ] {
        assert_eq!(completion_at_end(text, &registry).candidates, [], "{text}");
    }
}

/// After the command the missing required arguments with their `NAME=` patch; after `a=` and a
/// number every unit (`quantity`); after `b=` and a number the units of the dimension `a` was
/// written with (`like:a`), and none while `a` is not written; after `unit=` the table's units.
/// The slips: no argument after a call (before CALC-G), a `like:a` argument offered the units
/// of every dimension or of none when `a` says it, units made up when `a` is not written.
#[test]
fn a_calls_arguments_and_their_units_follow_the_declaration() {
    let registry = calc_registry();
    let arguments = completion_at_end("test T\n  let x = call lab.diff a=12V ", &registry);
    assert_eq!(labels(&arguments, CandidateKind::Argument), ["b"]);
    assert_eq!(
        arguments.candidates[0].patches[0].text, "b=",
        "{arguments:#?}"
    );
    assert_eq!(
        labels(
            &completion_at_end("test T\n  call lab.diff ", &registry),
            CandidateKind::Argument
        ),
        ["a", "b"]
    );
    assert_eq!(
        labels(
            &completion_at_end("test T\n  call lab.diff a=1", &registry),
            CandidateKind::Unit
        ),
        units_starting(&registry, "")
    );
    assert_eq!(
        labels(
            &completion_at_end("test T\n  let x = call lab.diff a=12V b=1", &registry),
            CandidateKind::Unit
        ),
        ["uV", "mV", "V", "kV"]
    );
    assert_eq!(
        labels(
            &completion_at_end("test T\n  expect call lab.diff a=1A b=2m", &registry),
            CandidateKind::Unit
        ),
        ["mA"]
    );
    assert_eq!(
        completion_at_end("test T\n  call lab.diff b=1", &registry).candidates,
        []
    );
    assert_eq!(
        labels(
            &completion_at_end(
                "test T\n  let n = call lab.capture text=\"V=5\" unit=m",
                &registry
            ),
            CandidateKind::Unit
        ),
        units_starting(&registry, "m")
    );
}

/// The value an `expect` compares a call's output with: the units of the dimension the output
/// follows (`like = "a"` from `a`'s written value, `like_unit` from the `unit` argument). The
/// slips: no value after the test word of a call source, the output's dimension not followed.
#[test]
fn the_value_an_expect_compares_a_call_with_has_its_outputs_type() {
    let registry = calc_registry();
    assert_eq!(
        labels(
            &completion_at_end("test T\n  expect call lab.diff a=1V b=2V <= 3", &registry),
            CandidateKind::Unit
        ),
        ["uV", "mV", "V", "kV"]
    );
    assert_eq!(
        labels(
            &completion_at_end(
                "test T\n  expect call lab.capture text=\"I=5\" unit=mA <= 6",
                &registry
            ),
            CandidateKind::Unit
        ),
        ["uA", "mA", "A"]
    );
}

/// A `let` of a code command's call has its output's type: `$i` (a difference of currents) is
/// offered where a current or any quantity fits and `$v` (of voltages) is not offered where a
/// current fits; `$n` (an integer) fits no quantity. The slips: a `let` of a call never offered
/// (before CALC-G every call's `let` was left out), the followed dimension not read.
#[test]
fn a_let_of_a_call_has_its_outputs_type() {
    let registry = calc_registry();
    let lines = "test T\n  let v = call lab.diff a=12V b=1V\n  let i = call lab.diff a=1A b=2A\n  let n = call lab.bits value=255 mask=240\n";
    assert_eq!(
        labels(
            &completion_at_end(&format!("{lines}  call lab.diff a=$"), &registry),
            CandidateKind::Reference
        ),
        ["$v", "$i"]
    );
    assert_eq!(
        labels(
            &completion_at_end(
                &format!("{lines}  let j = call lab.diff a=$i b=$"),
                &registry
            ),
            CandidateKind::Reference
        ),
        ["$i"]
    );
    assert_eq!(
        labels(
            &completion_at_end(&format!("{lines}  call lab.bits value=$"), &registry),
            CandidateKind::Reference
        ),
        ["$n"]
    );
}

/// The form of a `let` whose value is a code command's call is that call's: its fields are the
/// command's parameters with the line's written values; a condition on a call keeps its keyword
/// form (`hbs_plan.md` 18.3.1). The slips: a `let` of a call with no form (before CALC-G
/// `NotACommand`), the call's arguments missing from it.
#[test]
fn the_form_of_a_let_of_a_call_is_the_calls() {
    let registry = calc_registry();
    let file = written(
        "test T\n  let dv = call lab.diff a=12V b=11900mV\n  expect call lab.bits value=255 mask=240 == 240\n",
        'd',
    );
    let files = [file.source()];
    let input = PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: None,
        listed: &[],
    };
    let line = |number: usize| file.document.lines()[number - 1].id;
    let Ok(FormAnswer::Resolved(call)) = form(&input, ProcedureLayers::default(), 0, line(2))
    else {
        panic!("the let of a call has no form");
    };
    assert_eq!(
        call.command,
        FormCommand::Call {
            name: type_name("lab.diff"),
            origin: CallOrigin::Code {
                id: CommandId {
                    name: type_name("lab.diff"),
                    major: Some(1),
                },
            },
        }
    );
    let fields: Vec<_> = call
        .fields
        .iter()
        .map(|field| {
            (
                field.name.as_str().to_owned(),
                field.value_type.clone(),
                field.written.as_ref().map(|w| w.value.value.clone()),
            )
        })
        .collect();
    assert_eq!(
        fields,
        [
            (
                "a".to_owned(),
                ValueType::AnyQuantity,
                Some("12V".to_owned())
            ),
            (
                "b".to_owned(),
                ValueType::Like(name("a")),
                Some("11900mV".to_owned())
            ),
        ]
    );
    assert_eq!(call.extra, []);
    let Ok(FormAnswer::Resolved(condition)) = form(&input, ProcedureLayers::default(), 0, line(3))
    else {
        panic!("the condition has no form");
    };
    assert_eq!(
        condition.command,
        FormCommand::Keyword {
            keyword: hbs_script::Keyword::Expect
        }
    );
}
