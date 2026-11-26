//! Package FX-ASK2 (fix round 1, item 3): the projection of the person lines. An `ask` and an
//! `operator` project with a length the plan does not know, named by its own word
//! (`LengthUnknown::Person`): never zero, never the device's action or a condition's wait.

use hbs_plan::{Length, LengthUnknown, Projected, ProjectedKind, project};

use super::support::{Declarations, binding_of, written};

/// The person parts under `parts`, in order: whether it is an `ask`, and its length.
fn people(parts: &[Projected], into: &mut Vec<(bool, Length)>) {
    for part in parts {
        match &part.kind {
            ProjectedKind::Ask { length } => into.push((true, *length)),
            ProjectedKind::Operator { length } => into.push((false, *length)),
            ProjectedKind::Step { parts, .. }
            | ProjectedKind::Repeat { parts, .. }
            | ProjectedKind::ForEach { parts, .. } => people(parts, into),
            ProjectedKind::Call(call) => people(&call.parts, into),
            _ => {}
        }
    }
}

/// Catches a person part projected without a length, with a length of zero or of another
/// reason, and a person line in a step, a loop or a group that the projection drops.
#[test]
fn a_person_line_projects_with_the_length_of_the_person_s_answer() {
    let text = "uses supply main\n\
group told\n  param psu supply\n  operator \"Connect the cable\"\n  psu.off\n\
test T\n  setup\n    operator \"Plug the cable\"\n  ask \"Is the LED green?\"\n  step Look\n    ask $dut.var.boot_banner\n  repeat 2\n    operator \"Press the button\"\n  call told psu=main\n  teardown\n    ask 'Is the LED off?'\n";
    let file = written(text, 'f');
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(binding_of(&plan, &file.document), []);
    let projection = match project(&plan, 0) {
        Ok(projection) => projection,
        Err(error) => panic!("{error:?}"),
    };
    let [test] = projection.tests.as_slice() else {
        panic!("one test: {projection:?}");
    };
    let person = Length::Unknown(LengthUnknown::Person);
    let mut setup = Vec::new();
    people(&test.setup, &mut setup);
    assert_eq!(setup, [(false, person)]);
    let mut body = Vec::new();
    people(&test.body, &mut body);
    assert_eq!(
        body,
        [
            (true, person),
            (true, person),
            (false, person),
            (false, person)
        ]
    );
    let mut teardown = Vec::new();
    people(&test.teardown, &mut teardown);
    assert_eq!(teardown, [(true, person)]);
}
