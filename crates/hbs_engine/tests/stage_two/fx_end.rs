//! FX-END (FR judgment 96 on the FX-ENG4 request 2): the `let` lines of a code command's output
//! and of a copied name, through the walk. Since FX-ENG3 a simulated session runs a `host_only`
//! code command, so `let s = call …` reaches the walk's `let` of the command's output; FX-ENG4
//! tested the line only from the function that makes it.

use hbs_record::{EventBody, LetEvent, LetSource};
use hbs_schema::fixtures::name;
use hbs_schema::{Origin, Verdict};

use super::fx_eng3::{code_registry, run_code_of};

/// The command's output named, copied to another name, and the copy judged.
const LETS: &str = "uses alpha.fan fan\n\ntest Lets\n  let s = call acme.speed fan=fan\n  let w = $s\n  expect $w in 1100 rpm .. 1300 rpm\n";

/// The `host_only` command `acme.speed@1` gives `value`, the speed its callback read (1200 rpm,
/// measured). `let s = call …` leaves its `let` line with the source `command` (the command's id
/// and the output's name), the value and the origin the command gave, and the command's
/// interval on the run's clock; `let w = $s` leaves its line with the source `from` (`s`), the
/// same value and origin, and no interval of its own. The copy passes its check, and the record
/// folds. Catches: a walk that writes no `let` line for a command's output or for a copy (the
/// value would be in no line, as before FX-ENG4), another source, a value or an origin other
/// than the command's.
#[test]
fn a_command_output_and_its_copy_leave_their_let_lines_through_the_walk() {
    let ran = run_code_of(&code_registry(true), LETS);
    assert!(ran.end.is_ok(), "{:?}", ran.end);
    let lets: Vec<&LetEvent> = ran
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Let(binding) => Some(binding),
            _ => None,
        })
        .collect();
    let [output, copy] = lets.as_slice() else {
        panic!("two let lines: {:#?}", ran.lines);
    };
    assert_eq!(output.name, name("s"));
    assert_eq!(
        output.source,
        LetSource::Command {
            command: "acme.speed@1".to_owned(),
            output: name("value"),
        }
    );
    assert_eq!(output.origin, Some(Origin::Measured));
    assert_eq!(output.step.line, 4);
    assert!(output.evidence.is_some() && output.clock.is_some());
    let value = ran
        .lines
        .iter()
        .find_map(|line| match line {
            EventBody::CommandValue(value) if value.label == "value" => Some(&value.value),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no command value: {:#?}", ran.lines));
    assert_eq!(&output.value, value);
    assert_eq!(copy.name, name("w"));
    assert_eq!(copy.source, LetSource::From(name("s")));
    assert_eq!((&copy.value, copy.origin), (&output.value, output.origin));
    assert_eq!((copy.evidence, copy.clock), (None, None));
    assert_eq!(copy.step.line, 5);
    let result = crate::lines::folded(&ran.lines);
    let [test] = result.tests.as_slice() else {
        panic!("{:#?}", result.tests);
    };
    assert_eq!(test.verdict, Verdict::Pass);
}
