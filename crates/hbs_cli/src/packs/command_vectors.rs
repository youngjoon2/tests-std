//! The hand computation vectors of a code command pack (ADR 0059 4, package CALC-N2): the file a
//! manifest lists as `command_vectors` read as its cases (the shape is `hbs_catalog.md`, "손 계산
//! 벡터 (`command_vectors`)"), the arguments of a case typed against its command's declaration,
//! and a command's result held against the case (`conformance.md`, "손 계산 벡터"). The cases
//! run on the pack's connection in `command_test.rs`, the one file of the pack test that starts
//! a pack's process.
//!
//! The expected values are a person's: the file is never written from a command's answers.

use hbs_catalog::{CommandDef, Registry};
use hbs_schema::{Name, TreeKind, TreeTable, TreeValue, Value, ValueType, language::LocalizedText};
use hbs_wire::{
    Known, RawJson,
    command::{CommandOutput, Finished},
    device::{ArgValue, Outcome, ValueKind, arg_from_wire, value_to_wire},
};

/// The version of the file's shape (its member `schema`).
const SCHEMA: i128 = 1;

/// The most cases one file may hold: a code constant, as every bound of the pack test.
pub(super) const CASES_MAX: usize = 4096;

/// One case of the file, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Case {
    /// The command's id, `<name>@<major>`, as written.
    pub(super) command: String,
    /// The arguments in the wire spelling (`hbs_wire.md` 4.1), in the order written.
    pub(super) args: Vec<(String, ArgValue)>,
    pub(super) expected: Expected,
}

/// What a case expects of the command's result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Expected {
    /// `done`, with exactly these outputs, each spelled so.
    Outputs(Vec<(String, Spelling)>),
    /// `failed`, no output, and this word as the result's `detail`.
    Failed(String),
}

/// The spelling of one value (not its bytes): the JSON text of `value` (a string, or a truth
/// value), the unit symbol, the word of `as`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Spelling {
    value: String,
    unit: Option<String>,
    kind: Option<String>,
}

impl Spelling {
    /// As a person reads it: `12 V`, `10 as int`, `true as bool`, `dec`.
    fn shown(&self) -> String {
        let mut text = self.value.clone();
        if let Some(unit) = &self.unit {
            text.push(' ');
            text.push_str(unit);
        }
        if let Some(kind) = &self.kind {
            text.push_str(" as ");
            text.push_str(kind);
        }
        text
    }
}

/// The words of a file that does not have the shape, in both languages.
macro_rules! shape {
    ($english:literal, $korean:literal $(, $arg:expr)* $(,)?) => {
        hbs_schema::human_text!($english, $korean $(, $arg)*)
    };
}

/// The cases of a hand computation vector file, or why the file does not have the shape: a
/// member that is not of the shape is refused, never skipped.
pub(super) fn decode(bytes: &[u8]) -> Result<Vec<Case>, LocalizedText> {
    let tree = hbs_files::parse_toml(bytes).map_err(|error| match error {
        hbs_files::TomlError::Syntax { detail, .. } => {
            hbs_schema::human_text!(
                |lang| "invalid TOML: {}",
                "TOML이 아니다: {}",
                crate::presentation::raw_in(lang, crate::presentation::Raw::Parser, &detail)
            )
        }
        hbs_files::TomlError::InvalidUtf8 { valid_up_to } => shape!(
            "invalid UTF-8 (from byte {})",
            "UTF-8이 아니다(바이트 {}부터)",
            valid_up_to
        ),
    })?;
    only(&tree.root, &["schema", "case"], "")?;
    match tree.root.get("schema").map(|entry| &entry.value.kind) {
        Some(TreeKind::Integer(SCHEMA)) => {}
        _ => {
            return Err(shape!(
                "schema must be the integer {}",
                "schema는 정수 {}여야 한다",
                SCHEMA
            ));
        }
    }
    let Some(entry) = tree.root.get("case") else {
        return Err(shape!("no [[case]]", "[[case]]가 없다"));
    };
    let TreeKind::Array(items) = &entry.value.kind else {
        return Err(shape!(
            "case must be an array of tables ([[case]])",
            "case는 표의 배열([[case]])이어야 한다"
        ));
    };
    if items.len() > CASES_MAX {
        return Err(shape!(
            "more than {} cases",
            "사례가 {}개를 넘는다",
            CASES_MAX
        ));
    }
    items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let number = index + 1;
            case(item).map_err(|why| {
                LocalizedText::render(|lang| {
                    hbs_schema::human_format!(
                        lang,
                        "case {}: {}",
                        "사례 {}: {}",
                        number,
                        why.text(lang)
                    )
                })
            })
        })
        .collect()
}

/// One `[[case]]`.
fn case(item: &TreeValue) -> Result<Case, LocalizedText> {
    let TreeKind::Table(table) = &item.kind else {
        return Err(shape!("not a table", "표가 아니다"));
    };
    only(table, &["command", "args", "outputs", "failed"], "")?;
    let command = match table.get("command").map(|entry| &entry.value.kind) {
        Some(TreeKind::Text(text)) => text.clone(),
        _ => return Err(shape!("command must be a text", "command는 글이어야 한다")),
    };
    let args = match table.get("args").map(|entry| &entry.value.kind) {
        Some(TreeKind::Table(args)) => args
            .entries
            .iter()
            .map(|entry| {
                let value = spelling(&entry.value, &entry.key)?;
                Ok((entry.key.clone(), argument(&value, &entry.key)?))
            })
            .collect::<Result<Vec<_>, LocalizedText>>()?,
        _ => return Err(shape!("args must be a table", "args는 표여야 한다")),
    };
    let expected = match (table.get("outputs"), table.get("failed")) {
        (Some(outputs), None) => match &outputs.value.kind {
            TreeKind::Table(outputs) => Expected::Outputs(
                outputs
                    .entries
                    .iter()
                    .map(|entry| Ok((entry.key.clone(), spelling(&entry.value, &entry.key)?)))
                    .collect::<Result<Vec<_>, LocalizedText>>()?,
            ),
            _ => return Err(shape!("outputs must be a table", "outputs는 표여야 한다")),
        },
        (None, Some(failed)) => match &failed.value.kind {
            TreeKind::Text(word) => Expected::Failed(word.clone()),
            _ => return Err(shape!("failed must be a text", "failed는 글이어야 한다")),
        },
        _ => {
            return Err(shape!(
                "exactly one of outputs and failed",
                "outputs와 failed 가운데 정확히 하나"
            ));
        }
    };
    Ok(Case {
        command,
        args,
        expected,
    })
}

/// One value of `args` or `outputs`: `{ value = "…", unit = "…" }`, `{ value = "…", as = "…" }`,
/// `{ value = true, as = "bool" }` or `{ value = "…" }` (a word).
fn spelling(item: &TreeValue, name: &str) -> Result<Spelling, LocalizedText> {
    let TreeKind::Table(table) = &item.kind else {
        return Err(shape!("{} must be a table", "{}: 표여야 한다", name));
    };
    only(table, &["value", "unit", "as"], name)?;
    let value = match table.get("value").map(|entry| &entry.value.kind) {
        Some(TreeKind::Text(text)) => json(Value::Text(text.clone()))?,
        Some(TreeKind::Bool(flag)) => json(Value::Bool(*flag))?,
        _ => {
            return Err(shape!(
                "{}: value must be a text or a truth value",
                "{}: value는 글이나 참거짓이어야 한다",
                name
            ));
        }
    };
    let text = |key: &str| match table.get(key).map(|entry| &entry.value.kind) {
        None => Ok(None),
        Some(TreeKind::Text(text)) => Ok(Some(text.clone())),
        Some(_) => Err(shape!(
            "{}: {} must be a text",
            "{}: {}: 글이어야 한다",
            name,
            key
        )),
    };
    let (unit, kind) = (text("unit")?, text("as")?);
    if unit.is_some() && kind.is_some() {
        return Err(shape!(
            "{}: unit and as together",
            "{}: unit과 as를 함께 썼다",
            name
        ));
    }
    if let Some(kind) = &kind
        && ValueKind::parse(kind).is_none()
    {
        return Err(shape!(
            "{}: as {} is no value kind",
            "{}: 값의 종류가 아닌 as {}",
            name,
            kind
        ));
    }
    Ok(Spelling { value, unit, kind })
}

/// The JSON text of a text or a truth value, as the wire writes it.
fn json(value: Value) -> Result<String, LocalizedText> {
    value_to_wire(&value)
        .map(|wire| wire.value.get().to_owned())
        .map_err(|error| shape!("{:?}", "{:?}", error))
}

/// The argument of a spelling, in the wire's form.
fn argument(spelling: &Spelling, name: &str) -> Result<ArgValue, LocalizedText> {
    let value = hbs_rpc::RawValue::from_string(spelling.value.clone()).map_err(|error| {
        shape!(
            "{}: the value is not JSON: {}",
            "{}: 값이 JSON이 아니다: {}",
            name,
            error
        )
    })?;
    Ok(ArgValue {
        value: RawJson::new(value),
        unit: spelling.unit.clone(),
        kind: spelling
            .kind
            .as_deref()
            .and_then(ValueKind::parse)
            .map(Known::Known),
    })
}

/// Refuses a member of `table` other than `keys` (`at` names the table, empty for a case or the
/// root).
fn only(table: &TreeTable, keys: &[&str], at: &str) -> Result<(), LocalizedText> {
    match table
        .entries
        .iter()
        .find(|entry| !keys.contains(&entry.key.as_str()))
    {
        None => Ok(()),
        Some(entry) if at.is_empty() => {
            Err(shape!("unknown member {}", "모르는 멤버 {}", entry.key))
        }
        Some(entry) => Err(shape!(
            "{}: unknown member {}",
            "{}: 모르는 멤버 {}",
            at,
            entry.key
        )),
    }
}

/// The arguments of `case` as values of the types `def` declares, in the order written: a
/// `quantity` argument of the dimension of its unit in the registry's table, a `like:<a>`
/// argument of the dimension `a` got. Only what the case writes: no default is added (the case's
/// `command.run` carries its arguments as written).
pub(super) fn typed(
    def: &CommandDef,
    case: &Case,
    reg: &Registry,
) -> Result<Vec<(Name, Value)>, LocalizedText> {
    let units = reg.units();
    let mut typed: Vec<(Name, Value)> = Vec::new();
    let read = |name: &str, raw: &ArgValue, expected: &ValueType| {
        arg_from_wire(raw, expected, units).map_err(|fault| {
            LocalizedText::render(|lang| {
                hbs_schema::human_format!(
                    lang,
                    "argument {}: {}",
                    "인자 {}: {}",
                    name,
                    hbs_link::words::value_fault_in(&fault, lang)
                )
            })
        })
    };
    // The following parameters after the ones they follow.
    let mut ordered: Vec<&(String, ArgValue)> = case.args.iter().collect();
    ordered.sort_by_key(|(name, _)| {
        def.params
            .iter()
            .find(|param| param.name.as_str() == name)
            .is_some_and(|param| matches!(param.value_type, ValueType::Like(_)))
    });
    for (name, raw) in ordered {
        let Some(param) = def.params.iter().find(|param| param.name.as_str() == name) else {
            return Err(shape!(
                "argument {} is no parameter of {}",
                "인자 {}: {}의 매개변수가 아니다",
                name,
                case.command
            ));
        };
        let expected = match &param.value_type {
            ValueType::AnyQuantity => {
                let Some(symbol) = raw.unit.as_deref() else {
                    return Err(shape!(
                        "argument {}: a quantity without its unit",
                        "인자 {}: 단위가 없는 양",
                        name
                    ));
                };
                let unit = units.lookup(symbol).ok_or_else(|| {
                    shape!(
                        "argument {}: no unit {} in the unit table",
                        "인자 {}: 단위표에 없는 단위 {}",
                        name,
                        symbol
                    )
                })?;
                ValueType::Quantity(unit.dimension.clone())
            }
            ValueType::Like(target) => {
                let followed = typed.iter().find(|(typed, _)| typed == target);
                match followed {
                    Some((_, Value::Quantity(quantity))) => {
                        ValueType::Quantity(quantity.unit.dimension.clone())
                    }
                    _ => {
                        return Err(shape!(
                            "argument {}: the case gives {} no quantity to follow",
                            "인자 {}: 사례가 따를 양을 주지 않는다: {}",
                            name,
                            target.as_str()
                        ));
                    }
                }
            }
            other => other.clone(),
        };
        typed.push((param.name.clone(), read(name, raw, &expected)?));
    }
    // Back into the order written.
    let order = |name: &Name| {
        case.args
            .iter()
            .position(|(given, _)| given == name.as_str())
    };
    typed.sort_by_key(|(name, _)| order(name));
    Ok(typed)
}

/// Holds the command's result against the case: the outcome, the outputs by name and spelling
/// (the canonical number, the unit symbol, `as`), or the failure's word. The declaration's own
/// check (origin, no time, the call's types) is `values::finished_on`, done before.
pub(super) fn check(expected: &Expected, done: &Finished) -> Result<(), LocalizedText> {
    let answered = || {
        let outcome = match &done.outcome {
            Known::Known(outcome) => outcome.as_str().to_owned(),
            Known::Unrecognized(raw) => raw.clone(),
        };
        match &done.detail {
            Some(detail) => format!("{outcome} · {detail}"),
            None => outcome,
        }
    };
    match expected {
        Expected::Failed(word) => {
            if done.outcome == Known::Known(Outcome::Failed)
                && done.outputs.is_empty()
                && done.detail.as_deref() == Some(word.as_str())
            {
                return Ok(());
            }
            Err(shape!(
                "expected failed · {}, the command answered {}",
                "기대: failed · {}, 명령의 답: {}",
                word,
                answered()
            ))
        }
        Expected::Outputs(outputs) => {
            if done.outcome != Known::Known(Outcome::Done) {
                return Err(shape!(
                    "expected done, the command answered {}",
                    "기대: done, 명령의 답: {}",
                    answered()
                ));
            }
            let names = |list: &mut dyn Iterator<Item = &String>| {
                let mut names: Vec<String> = list.cloned().collect();
                names.sort();
                names
            };
            let wanted = names(&mut outputs.iter().map(|(name, _)| name));
            let given = names(&mut done.outputs.iter().map(|(name, _)| name));
            if wanted != given {
                return Err(shape!(
                    "expected the outputs {}, the command answered {}",
                    "기대한 출력: {}, 명령의 답: {}",
                    wanted.join(", "),
                    given.join(", ")
                ));
            }
            for (name, want) in outputs {
                let Some((_, got)) = done.outputs.iter().find(|(given, _)| given == name) else {
                    continue;
                };
                let CommandOutput::Computed(got) = got else {
                    return Err(shape!(
                        "output {}: not a computed value",
                        "출력 {}: 계산 값이 아니다",
                        name
                    ));
                };
                let got = Spelling {
                    value: got.value.get().to_owned(),
                    unit: got.unit.clone(),
                    kind: got.kind.as_ref().map(|kind| match kind {
                        Known::Known(kind) => kind.as_str().to_owned(),
                        Known::Unrecognized(raw) => raw.clone(),
                    }),
                };
                if &got != want {
                    return Err(shape!(
                        "output {}: expected {}, the command answered {}",
                        "출력 {}: 기대 {}, 명령의 답: {}",
                        name,
                        want.shown(),
                        got.shown()
                    ));
                }
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    //! The file's shape and the check of a result, by hand. Each case names the slip it catches.
    use super::*;
    use hbs_wire::command::ComputedValue;

    fn computed(value: &str, unit: Option<&str>, kind: Option<ValueKind>) -> CommandOutput {
        CommandOutput::Computed(ComputedValue {
            value: RawJson::new(hbs_rpc::RawValue::from_string(value.to_owned()).unwrap()),
            unit: unit.map(str::to_owned),
            kind: kind.map(Known::Known),
        })
    }

    fn finished(
        outcome: Outcome,
        outputs: Vec<(&str, CommandOutput)>,
        detail: Option<&str>,
    ) -> Finished {
        Finished {
            outcome: Known::Known(outcome),
            outputs: outputs
                .into_iter()
                .map(|(name, output)| (name.to_owned(), output))
                .collect(),
            detail: detail.map(str::to_owned),
            artifacts: None,
        }
    }

    /// The hand vectors of the calc pack read as 31 cases, the first and the last as written.
    /// Slips: a case dropped, the order changed, a bool read as a text, the word argument given
    /// an `as`.
    #[test]
    fn the_calc_vectors_read_as_their_cases() {
        let cases = decode(include_bytes!(
            "../../../../fixtures/s11/calc/calc.vectors.toml"
        ))
        .unwrap();
        assert_eq!(cases.len(), 31);
        assert_eq!(cases[0].command, "calc.diff@1");
        assert_eq!(
            cases[0]
                .args
                .iter()
                .map(|(name, arg)| (name.as_str(), arg.value.get(), arg.unit.as_deref()))
                .collect::<Vec<_>>(),
            [("a", "\"12000\"", Some("mV")), ("b", "\"11.9\"", Some("V"))]
        );
        assert_eq!(
            cases[0].expected,
            Expected::Outputs(vec![(
                "value".to_owned(),
                Spelling {
                    value: "\"100\"".to_owned(),
                    unit: Some("mV".to_owned()),
                    kind: None
                }
            )])
        );
        assert_eq!(
            cases[3].expected,
            Expected::Failed("inexact_unit".to_owned())
        );
        let truth = &cases[20];
        assert_eq!(truth.command, "calc.matches@1");
        assert_eq!(
            truth.expected,
            Expected::Outputs(vec![(
                "value".to_owned(),
                Spelling {
                    value: "true".to_owned(),
                    unit: None,
                    kind: Some("bool".to_owned())
                }
            )])
        );
        let last = &cases[30];
        assert_eq!(last.command, "calc.capture_int@1");
        assert_eq!(last.args[2].0, "base");
        assert_eq!(
            (last.args[2].1.value.get(), &last.args[2].1.kind),
            ("\"hex\"", &None)
        );
    }

    /// A file not of the shape is refused with the reason, never read in part: another schema,
    /// an unknown member, both outputs and failed, neither, unit and as together, an unknown
    /// `as`. Slips: an unknown member skipped (a misspelled `failed` would make a case expect
    /// nothing), a case without an expectation taken as passing.
    #[test]
    fn a_file_not_of_the_shape_is_refused() {
        let head = "schema = 1\n\n[[case]]\ncommand = \"calc.sum@1\"\nargs = { a = { value = \"1\", unit = \"V\" } }\n";
        for (text, reason) in [
            ("schema = 2\n".to_owned(), "schema must be the integer 1"),
            (
                format!("{head}outputs = {{}}\nfail = \"x\"\n"),
                "case 1: unknown member fail",
            ),
            (
                format!("{head}outputs = {{}}\nfailed = \"overflow\"\n"),
                "case 1: exactly one of outputs and failed",
            ),
            (head.to_owned(), "case 1: exactly one of outputs and failed"),
            (
                format!(
                    "{head}outputs = {{ value = {{ value = \"1\", unit = \"V\", as = \"int\" }} }}\n"
                ),
                "case 1: value: unit and as together",
            ),
            (
                format!("{head}outputs = {{ value = {{ value = \"1\", as = \"float\" }} }}\n"),
                "case 1: value: as float is no value kind",
            ),
            ("schema = 1\nextra = 1\n".to_owned(), "unknown member extra"),
        ] {
            let refused = decode(text.as_bytes()).unwrap_err();
            assert_eq!(refused.english, reason, "{text}");
        }
    }

    /// A result against its case: the spelling must be the same (`0.10` is not `0.1`), the unit
    /// and `as` too, the outputs exactly those expected, a failure its word with no output.
    /// Slips: a numeric comparison (0.10 = 0.1), the unit ignored, an extra output accepted, a
    /// failure accepted with another word or as done.
    #[test]
    fn a_result_is_held_against_its_case_by_spelling() {
        let expected = Expected::Outputs(vec![(
            "value".to_owned(),
            Spelling {
                value: "\"0.1\"".to_owned(),
                unit: Some("V".to_owned()),
                kind: None,
            },
        )]);
        let done = |value: &str, unit: &str| {
            finished(
                Outcome::Done,
                vec![("value", computed(value, Some(unit), None))],
                None,
            )
        };
        assert_eq!(check(&expected, &done("\"0.1\"", "V")), Ok(()));
        assert_eq!(
            check(&expected, &done("\"0.10\"", "V"))
                .unwrap_err()
                .english,
            "output value: expected \"0.1\" V, the command answered \"0.10\" V"
        );
        assert!(check(&expected, &done("\"100\"", "mV")).is_err());
        let two = finished(
            Outcome::Done,
            vec![
                ("value", computed("\"0.1\"", Some("V"), None)),
                ("extra", computed("\"1\"", Some("V"), None)),
            ],
            None,
        );
        assert_eq!(
            check(&expected, &two).unwrap_err().english,
            "expected the outputs value, the command answered extra, value"
        );
        let failure = Expected::Failed("division_by_zero".to_owned());
        assert_eq!(
            check(
                &failure,
                &finished(Outcome::Failed, Vec::new(), Some("division_by_zero"))
            ),
            Ok(())
        );
        assert_eq!(
            check(
                &failure,
                &finished(Outcome::Failed, Vec::new(), Some("overflow"))
            )
            .unwrap_err()
            .english,
            "expected failed · division_by_zero, the command answered failed · overflow"
        );
        assert_eq!(
            check(&failure, &done("\"0\"", "%")).unwrap_err().english,
            "expected failed · division_by_zero, the command answered done"
        );
        assert_eq!(
            check(
                &expected,
                &finished(Outcome::Failed, Vec::new(), Some("overflow"))
            )
            .unwrap_err()
            .english,
            "expected done, the command answered failed · overflow"
        );
    }
}
