//! The plan's part of package FX-ENG3 (FR judgment 96, 판단 3): the pattern of a derived
//! reading, checked by the function the engine reads the reading's items with
//! (`hbs_catalog::extract::NumberPattern::parse`). Each test names what it catches.

use super::support::{Declarations, at, binding_of, written};

/// FR-ALL-07 (판단 3): the `pattern` of `uart.number` is a text with `{}` exactly once, known
/// when the plan is made. A pattern without `{}` (the glob of the old tests, `V=*`), one with
/// two, and a `$name` (a value the run fills in) are `pattern-invalid` on the argument's value;
/// a written pattern and one of each value of a `for each` that holds one are taken, and the
/// derived reading's value is a quantity in the unit given. Catches: a pattern the engine would
/// read nothing with taken by the check (every line would then read as "no value"), a pattern
/// known only at run time taken (the engine has no answer for it before the run).
#[test]
fn a_pattern_holds_one_placeholder_and_is_known_when_the_plan_is_made() {
    let file = written(
        "uses console uart\n\
         test T\n  \
         uart.send_line text=\"hello\"\n    \
         within 1 s\n      \
         let w = uart.line\n  \
         uart.send_line text=\"adc?\"\n    \
         within 1 s\n      \
         expect uart.number pattern=\"V=*\" unit=V > 1 V\n      \
         expect uart.number pattern=\"V={} {}\" unit=V > 1 V\n      \
         expect uart.number pattern=$w unit=V > 1 V\n      \
         expect uart.number pattern=\"VBAT={} mV\" unit=mV in 3 V .. 3.6 V\n  \
         for each p in \"A={}\", \"B={}\"\n    \
         uart.send_line text=\"adc?\"\n      \
         within 1 s\n        \
         never uart.number pattern=$p unit=V > 20 V\n  \
         for each q in \"A={}\", \"B\"\n    \
         uart.send_line text=\"adc?\"\n      \
         within 1 s\n        \
         never uart.number pattern=$q unit=V > 20 V\n",
        '3',
    );
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    let found = binding_of(&plan, &file.document);
    let patterns: Vec<_> = found
        .iter()
        .filter(|(_, _, kind)| kind == "pattern-invalid")
        .cloned()
        .collect();
    assert_eq!(
        patterns,
        [
            at(8, "\"V=*\"", "pattern-invalid"),
            at(9, "\"V={} {}\"", "pattern-invalid"),
            at(10, "$w", "pattern-invalid"),
            at(19, "$q", "pattern-invalid"),
        ],
        "{found:?}"
    );
    let severities: Vec<_> = plan
        .diagnostics()
        .iter()
        .filter(|diagnostic| diagnostic.kind.0 == "pattern-invalid")
        .map(|diagnostic| diagnostic.severity)
        .collect();
    assert_eq!(severities, [hbs_schema::Severity::Error; 4]);
    assert!(plan.into_runnable().is_err());
}
