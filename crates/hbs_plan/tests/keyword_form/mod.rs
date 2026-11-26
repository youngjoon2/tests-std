//! Package FX-AUTH (FR-UXA-54; `hbs_plan.md` 18.3.1): the form of a keyword line. Each field
//! is one value the line writes, typed by the grammar (a duration of the engine, the `repeat`
//! count, a title) or by the reading it is compared with; and its range is exactly that value,
//! so that replacing it leaves every other byte of the line, its comment included, as it was
//! (the property below; proptest, `failure_persistence: None`).

use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::std_registry;
use hbs_plan::{DutInput, Form, FormAnswer, FormCommand, PlanInput, SourceFile, form};
use hbs_schema::fixtures::digest;
use hbs_schema::{Dimension, Value, ValueType};
use hbs_script::{EditOp, Keyword};
use hbs_text::{ByteRange, TextDocument};
use proptest::prelude::*;

/// The answer of `form` for the line `line` (from 1) of `text`, with the std registry and the
/// DUT profile `ecu_a`.
fn answer(text: &str, line: usize) -> FormAnswer {
    let document = match TextDocument::parse(text.as_bytes()) {
        Ok(document) => document,
        Err(error) => panic!("{error:?}"),
    };
    let script = hbs_script::parse(&document);
    let digest = digest('e');
    let registry = std_registry();
    let profile = dut_ecu_a();
    let files = [SourceFile::new(&document, &script, &digest)];
    let input = PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    };
    match form(
        &input,
        hbs_plan::ProcedureLayers::default(),
        0,
        document.lines()[line - 1].id,
    ) {
        Ok(answer) => answer,
        Err(error) => panic!("{error:?}"),
    }
}

fn keyword_form(text: &str, line: usize) -> Form {
    match answer(text, line) {
        FormAnswer::Resolved(form) => form,
        other => panic!("line {line}: {other:?}"),
    }
}

/// (name, written text, type) of a field.
type FieldShape = (String, String, ValueType);

/// (name, written text) of a value without a type.
type ExtraShape = (String, String);

/// The value a field writes; every field of a keyword form writes one.
fn written(field: &hbs_plan::FormField) -> String {
    match &field.written {
        Some(written) => written.value.value.clone(),
        None => panic!("{field:?} writes nothing"),
    }
}

/// The shapes of the fields, then of the values without a type.
fn shape(form: &Form) -> (Vec<FieldShape>, Vec<ExtraShape>) {
    let fields = form
        .fields
        .iter()
        .map(|field| {
            (
                field.name.as_str().to_owned(),
                written(field),
                field.value_type.clone(),
            )
        })
        .collect();
    let extra = form
        .extra
        .iter()
        .map(|argument| match &argument.name {
            Some(name) => (name.value.as_str().to_owned(), argument.value.value.clone()),
            None => panic!("{argument:?} has no name"),
        })
        .collect();
    (fields, extra)
}

const TEXT: &str = "uses supply main
test Boot check
  main.on
  within 100 ms .. 1 s  # window
    expect main.voltage <= 5 V for 10 ms
  wait 2 s
  wait until main.voltage in 1 V .. 2 V timeout 3 s
  repeat 3
    step Ramp up
      main.off
  expect main.output == on
  expect $level == 3
";

fn duration() -> ValueType {
    ValueType::Quantity(Dimension::Duration)
}

fn owned(rows: &[(&str, &str, ValueType)]) -> Vec<FieldShape> {
    rows.iter()
        .map(|(name, text, value_type)| {
            ((*name).to_owned(), (*text).to_owned(), value_type.clone())
        })
        .collect()
}

#[test]
fn a_keyword_line_has_the_form_of_the_values_it_writes() {
    let volts = ValueType::Quantity(Dimension::Voltage);
    let cases: [(usize, Keyword, Vec<FieldShape>); 7] = [
        (
            2,
            Keyword::Test,
            owned(&[("title", "Boot check", ValueType::Text)]),
        ),
        (
            4,
            Keyword::Within,
            owned(&[
                ("delay", "100 ms", duration()),
                ("length", "1 s", duration()),
            ]),
        ),
        (
            5,
            Keyword::Expect,
            owned(&[
                ("value", "5 V", volts.clone()),
                ("hold", "10 ms", duration()),
            ]),
        ),
        (6, Keyword::Wait, owned(&[("duration", "2 s", duration())])),
        (
            7,
            Keyword::Wait,
            owned(&[
                ("low", "1 V", volts.clone()),
                ("high", "2 V", volts),
                ("timeout", "3 s", duration()),
            ]),
        ),
        (8, Keyword::Repeat, owned(&[("count", "3", ValueType::Int)])),
        (
            9,
            Keyword::Step,
            owned(&[("title", "Ramp up", ValueType::Text)]),
        ),
    ];
    for (line, keyword, fields) in cases {
        let form = keyword_form(TEXT, line);
        assert_eq!(
            form.command,
            FormCommand::Keyword { keyword },
            "line {line}"
        );
        assert_eq!(shape(&form), (fields, Vec::new()), "line {line}");
        assert!(!form.vendor_specific && form.vendor_sources.is_empty());
        for field in &form.fields {
            assert!(field.required && !field.primary, "line {line}");
            assert_eq!(
                (&field.default, &field.limit),
                (&None, &None),
                "line {line}"
            );
        }
    }
    // The units of a duration are the registry's units of time; the `repeat` count is held to
    // the planner's bound.
    let within = keyword_form(TEXT, 4);
    let symbols: Vec<&str> = within.fields[0]
        .units
        .iter()
        .map(|unit| unit.symbol.as_str())
        .collect();
    assert!(
        symbols.contains(&"ms") && symbols.contains(&"s"),
        "{symbols:?}"
    );
    assert_eq!(
        keyword_form(TEXT, 8).fields[0].range,
        Some((Value::Int(0), Value::Int(1_000_000)))
    );
    // A title runs to the end of the line: a `#` in it is part of the title (design 6.2).
    let hashed = keyword_form(
        "test Boot #2  # note
",
        1,
    );
    assert_eq!(
        shape(&hashed).0,
        owned(&[("title", "Boot #2  # note", ValueType::Text)])
    );
    // An enumeration reading types its compared word.
    let output = keyword_form(TEXT, 11);
    assert!(matches!(
        output.fields[0].value_type,
        ValueType::Enum(ref words) if words.iter().any(|w| w.as_str() == "tripped")
    ));
    // A `$` source has no declared type: the value is kept as written.
    let reference = keyword_form(TEXT, 12);
    assert_eq!(
        shape(&reference),
        (Vec::new(), vec![("value".to_owned(), "3".to_owned())])
    );
    // A line without a value to edit has no form.
    for line in [1, 3, 10] {
        assert!(
            !matches!(
                answer(TEXT, line),
                FormAnswer::Resolved(Form {
                    command: FormCommand::Keyword { .. },
                    ..
                })
            ),
            "line {line}"
        );
    }
    assert_eq!(answer(TEXT, 1), FormAnswer::NotACommand);
}

#[test]
fn a_toleranced_contains_and_matches_value_is_kept_as_written() {
    let text = "uses supply main\nuses console uart\ntest T\n  within 1 s\n    expect main.voltage == 5 V +- 0.1 V\n    expect uart.line contains \"READY\"\n    expect uart.line matches \"RE*\"\n";
    for (line, name, written) in [
        (5, "value", "5 V +- 0.1 V"),
        (6, "value", "\"READY\""),
        (7, "pattern", "\"RE*\""),
    ] {
        let form = keyword_form(text, line);
        assert_eq!(
            shape(&form),
            (Vec::new(), vec![(name.to_owned(), written.to_owned())]),
            "line {line}"
        );
    }
}

/// Package FX-ASK2: an `ask` line's form is its question and an `operator` line's its
/// instruction, one text field over the value token as written (quotes included, a `$` name
/// as written), required and with no range, default or limit; the structure edit replaces that
/// token and nothing else of the line.
#[test]
fn a_person_line_has_the_form_of_its_text() {
    let text = "uses supply main\ntest T\n  ask \"LED on?\"  # look\n  operator \"Press reset\"\n  for each said in \"Hello\", \"Bye\"\n    ask $said\n";
    for (line, keyword, name, written) in [
        (3, Keyword::Ask, "question", "\"LED on?\""),
        (4, Keyword::Operator, "instruction", "\"Press reset\""),
        (6, Keyword::Ask, "question", "$said"),
    ] {
        let form = keyword_form(text, line);
        assert_eq!(
            form.command,
            FormCommand::Keyword { keyword },
            "line {line}"
        );
        assert_eq!(
            shape(&form),
            (
                owned(&[(name, written, ValueType::Text)]),
                Vec::<ExtraShape>::new()
            ),
            "line {line}"
        );
        let field = &form.fields[0];
        assert!(field.required && !field.primary, "line {line}");
        assert_eq!(
            (&field.default, &field.range, &field.limit),
            (&None, &None, &None),
            "line {line}"
        );
        assert!(field.units.is_empty(), "line {line}");
    }
    // Replacing the question changes its token only: the keyword, the spaces and the comment
    // stay, and the line reads the new question in the same field.
    let document = TextDocument::parse(text.as_bytes()).expect("text");
    let script = hbs_script::parse(&document);
    assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
    let range = keyword_form(text, 3).fields[0]
        .written
        .as_ref()
        .expect("written")
        .value
        .range;
    let plan = hbs_script::edit(
        &document,
        &script,
        &EditOp::ReplaceToken {
            range,
            text: "\"Fan spinning?\"".to_owned(),
        },
    )
    .expect("the token of a person line is replaced");
    assert_eq!(plan.patches.len(), 1);
    assert_eq!(plan.patches[0].range, range);
    let mut edited = text.to_owned();
    edited.replace_range(range.start..range.end, "\"Fan spinning?\"");
    assert!(
        edited.contains("  ask \"Fan spinning?\"  # look\n"),
        "{edited}"
    );
    assert_eq!(
        shape(&keyword_form(&edited, 3)).0,
        owned(&[("question", "\"Fan spinning?\"", ValueType::Text)])
    );
}

/// The text of one generated keyword line, the bytes of its value, and a replacement.
#[derive(Clone, Debug)]
struct Case {
    text: String,
    line: usize,
    replacement: String,
}

fn spaces() -> impl Strategy<Value = String> {
    (1usize..4).prop_map(|n| " ".repeat(n))
}

fn comment() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        ("[a-z가-힣 ]{0,8}", spaces()).prop_map(|(note, gap)| format!("{gap}# {note}")),
    ]
}

fn time() -> impl Strategy<Value = String> {
    (
        1u32..5000,
        prop_oneof![Just("ns"), Just("us"), Just("ms"), Just("s")],
    )
        .prop_map(|(n, unit)| format!("{n} {unit}"))
}

fn title() -> impl Strategy<Value = String> {
    "[A-Za-z0-9가-힣]{1,6}( [A-Za-z0-9가-힣]{1,6}){0,2}"
}

fn case() -> impl Strategy<Value = Case> {
    let header = "uses supply main\n";
    prop_oneof![
        // A title runs to the end of the line: no comment after it.
        (title(), title()).prop_map(move |(old, new)| Case {
            text: format!("{header}test {old}\n"),
            line: 2,
            replacement: new,
        }),
        (spaces(), time(), comment(), time()).prop_map(move |(gap, old, note, new)| Case {
            text: format!("{header}test T\n  wait{gap}{old}{note}\n"),
            line: 3,
            replacement: new,
        }),
        (time(), time(), comment(), time()).prop_map(move |(delay, length, note, new)| Case {
            text: format!(
                "{header}test T\n  within {delay} .. {length}{note}\n    expect main.voltage <= 5 V\n"
            ),
            line: 3,
            replacement: new,
        }),
        (0u32..1000, comment(), 0u32..1000).prop_map(move |(old, note, new)| Case {
            text: format!("{header}test T\n  repeat {old}{note}\n    main.on\n"),
            line: 3,
            replacement: new.to_string(),
        }),
        (1u32..30, comment(), time(), 1u32..30).prop_map(move |(volts, note, hold, new)| Case {
            text: format!(
                "{header}test T\n  within 1 s\n    expect main.voltage <= {volts} V for {hold}{note}\n"
            ),
            line: 4,
            replacement: format!("{new} V"),
        }),
        // Package FX-ASK2: the text of a person line is one quoted value token.
        (
            prop_oneof![Just("ask"), Just("operator")],
            title(),
            spaces(),
            comment(),
            title()
        )
            .prop_map(move |(keyword, old, gap, note, new)| Case {
                text: format!("{header}test T\n  {keyword}{gap}\"{old}\"{note}\n"),
                line: 3,
                replacement: format!("\"{new}\""),
            }),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 256, ..ProptestConfig::default() })]

    /// Replacing a field's value through the structure edit (`ReplaceToken`, what the command
    /// panel does) changes the bytes of that value only: the bytes before and after it, the
    /// keyword, the spaces and the comment, are as they were, and the line reads the new value
    /// in the same field.
    #[test]
    fn replacing_a_value_of_the_form_changes_only_its_bytes(case in case()) {
        let document = TextDocument::parse(case.text.as_bytes()).expect("text");
        let script = hbs_script::parse(&document);
        prop_assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
        let before = keyword_form(&case.text, case.line);
        for (index, field) in before.fields.iter().enumerate() {
            let range: ByteRange = field.written.as_ref().expect("written").value.range;
            let plan = hbs_script::edit(
                &document,
                &script,
                &EditOp::ReplaceToken { range, text: case.replacement.clone() },
            );
            let Ok(plan) = plan else {
                // A replacement the grammar does not take there is refused whole.
                continue;
            };
            prop_assert_eq!(plan.patches.len(), 1);
            prop_assert_eq!(plan.patches[0].range, range);
            let mut edited = case.text.clone();
            edited.replace_range(range.start..range.end, &case.replacement);
            prop_assert_eq!(&edited[..range.start], &case.text[..range.start]);
            prop_assert_eq!(
                &edited[range.start + case.replacement.len()..],
                &case.text[range.end..]
            );
            let after = keyword_form(&edited, case.line);
            prop_assert_eq!(after.fields.len(), before.fields.len());
            prop_assert_eq!(
                &after.fields[index].written.as_ref().expect("written").value.value,
                &case.replacement
            );
        }
    }
}
