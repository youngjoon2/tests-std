//! The arguments of the gate: those of tools\gate.ps1, with its checks and its messages.
//!
//!   -Mode core -Scope <scope.txt> [-Tree <path>]
//!   -Mode full [-StageEnd] [-Tree <path>]
//!
//! and `-Handoff <file>`, which tools\gate.ps1 adds when it runs this gate for the stages that
//! have moved here (gate.rs, handoff.rs).
//!
//! Parameter names are matched without letter case, as PowerShell matches them; a value follows
//! its name as the next argument or after a colon (`-Mode:core`). Unlike PowerShell this takes no
//! abbreviated name and no value without its name: each is an unknown argument.

use std::ffi::OsString;

/// What the gate checks: one package against its scope file, or the whole workspace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Core,
    Full,
}

/// What the arguments ask for: core mode with its scope file, or full mode with or without
/// `-StageEnd`.
#[derive(Debug, PartialEq, Eq)]
pub enum Run {
    Core { scope: String },
    Full { stage_end: bool },
}

impl Run {
    pub fn mode(&self) -> Mode {
        match self {
            Run::Core { .. } => Mode::Core,
            Run::Full { .. } => Mode::Full,
        }
    }
}

/// The arguments after their checks: the run, and the `-Tree` and `-Handoff` values as given.
#[derive(Debug, PartialEq, Eq)]
pub struct Arguments {
    pub run: Run,
    pub tree: Option<String>,
    pub handoff: Option<String>,
}

/// The parameters, as the messages write them.
const MODE: &str = "-Mode";
const SCOPE: &str = "-Scope";
const TREE: &str = "-Tree";
const STAGE_END: &str = "-StageEnd";
const HANDOFF: &str = "-Handoff";

/// The parameter an argument names (`-mode`, `-Mode:core`), with the value after a colon.
fn parameter(argument: &str) -> Option<(&'static str, Option<&str>)> {
    let rest = argument.strip_prefix('-')?;
    let (name, value) = match rest.split_once(':') {
        Some((name, value)) => (name, Some(value)),
        None => (rest, None),
    };
    [MODE, SCOPE, TREE, STAGE_END, HANDOFF]
        .into_iter()
        .find(|known| known[1..].eq_ignore_ascii_case(name))
        .map(|known| (known, value))
}

/// Reads the arguments (without the program's name) and checks them in the order of
/// tools\gate.ps1. The error is the reason of the line `[gate] FAIL [inputs]: <reason>`.
pub fn parse(raw: &[OsString]) -> Result<Arguments, String> {
    let mut texts = Vec::with_capacity(raw.len());
    for (index, argument) in raw.iter().enumerate() {
        match argument.to_str() {
            Some(text) => texts.push(text),
            None => {
                return Err(format!(
                    "argument {} is not valid Unicode text: '{}'",
                    index + 1,
                    argument.to_string_lossy()
                ));
            }
        }
    }
    let mut mode: Option<&str> = None;
    let mut scope: Option<&str> = None;
    let mut tree: Option<&str> = None;
    let mut handoff: Option<&str> = None;
    let mut stage_end = false;
    let mut at = 0;
    while at < texts.len() {
        let argument = texts[at];
        at += 1;
        let Some((name, inline)) = parameter(argument) else {
            return Err(format!(
                "unknown argument '{argument}': the gate takes -Mode, -Scope, -Tree and -StageEnd, \
                 and -Handoff from tools\\gate.ps1 (tools\\README.md, \"Commands\")"
            ));
        };
        if name == STAGE_END {
            if inline.is_some() {
                return Err(format!("{STAGE_END} takes no value; got '{argument}'"));
            }
            if stage_end {
                return Err(format!("{STAGE_END} is given more than once"));
            }
            stage_end = true;
            continue;
        }
        let value = match inline {
            Some(value) => value,
            None => match texts.get(at) {
                Some(next) if parameter(next).is_none() => {
                    at += 1;
                    *next
                }
                _ => return Err(format!("{name} has no value; give it as {name} <value>")),
            },
        };
        let slot = match name {
            MODE => &mut mode,
            SCOPE => &mut scope,
            TREE => &mut tree,
            _ => &mut handoff,
        };
        if slot.is_some() {
            return Err(format!("{name} is given more than once"));
        }
        *slot = Some(value);
    }

    let mode = match mode {
        Some("core") => Mode::Core,
        Some("full") => Mode::Full,
        other => {
            return Err(format!(
                "Supply -Mode core (with -Scope <scope.txt>) or -Mode full; got '{}'.",
                other.unwrap_or("")
            ));
        }
    };
    let scope = scope.filter(|text| !text.trim().is_empty());
    let run = match (mode, scope) {
        (Mode::Core, None) => {
            return Err(
                "Core mode needs -Scope <scope.txt>; the gate never guesses what a package may change."
                    .to_string(),
            );
        }
        (Mode::Full, Some(_)) => {
            return Err(
                "Full mode takes no -Scope; it checks the whole workspace and no path scope."
                    .to_string(),
            );
        }
        (Mode::Core, Some(_)) if stage_end => {
            return Err("-StageEnd is only valid with -Mode full.".to_string());
        }
        (Mode::Core, Some(scope)) => Run::Core {
            scope: scope.to_string(),
        },
        (Mode::Full, None) => Run::Full { stage_end },
    };
    Ok(Arguments {
        run,
        tree: tree.map(str::to_string),
        handoff: handoff.map(str::to_string),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(arguments: &[&str]) -> Result<Arguments, String> {
        let raw: Vec<OsString> = arguments.iter().map(OsString::from).collect();
        parse(&raw)
    }

    #[test]
    fn core_with_scope_and_tree() {
        assert_eq!(
            run(&["-Mode", "core", "-Scope", "s.txt", "-Tree", "x"]),
            Ok(Arguments {
                run: Run::Core {
                    scope: "s.txt".to_string()
                },
                tree: Some("x".to_string()),
                handoff: None,
            })
        );
    }

    #[test]
    fn names_in_any_letter_case_and_values_after_a_colon() {
        assert_eq!(
            run(&["-MODE:full", "-stageend", "-tree:C:\\x"]),
            Ok(Arguments {
                run: Run::Full { stage_end: true },
                tree: Some("C:\\x".to_string()),
                handoff: None,
            })
        );
    }

    #[test]
    fn the_mode_value_is_compared_with_letter_case() {
        assert_eq!(
            run(&["-Mode", "Core", "-Scope", "s.txt"]),
            Err(
                "Supply -Mode core (with -Scope <scope.txt>) or -Mode full; got 'Core'."
                    .to_string()
            )
        );
    }

    #[test]
    fn no_mode() {
        assert_eq!(
            run(&[]),
            Err("Supply -Mode core (with -Scope <scope.txt>) or -Mode full; got ''.".to_string())
        );
    }

    #[test]
    fn core_needs_a_scope_that_is_not_blank() {
        let expected = Err(
            "Core mode needs -Scope <scope.txt>; the gate never guesses what a package may change."
                .to_string(),
        );
        assert_eq!(run(&["-Mode", "core"]), expected);
        assert_eq!(run(&["-Mode", "core", "-Scope", "  "]), expected);
    }

    #[test]
    fn full_takes_no_scope_but_a_blank_one() {
        assert_eq!(
            run(&["-Mode", "full", "-Scope", "s.txt"]),
            Err(
                "Full mode takes no -Scope; it checks the whole workspace and no path scope."
                    .to_string()
            )
        );
        assert_eq!(
            run(&["-Mode", "full", "-Scope", " "]).map(|arguments| arguments.run),
            Ok(Run::Full { stage_end: false })
        );
    }

    #[test]
    fn stage_end_only_with_full() {
        assert_eq!(
            run(&["-Mode", "core", "-Scope", "s.txt", "-StageEnd"]),
            Err("-StageEnd is only valid with -Mode full.".to_string())
        );
    }

    #[test]
    fn a_value_is_missing_at_the_end_and_before_another_parameter() {
        assert_eq!(
            run(&["-Mode"]),
            Err("-Mode has no value; give it as -Mode <value>".to_string())
        );
        assert_eq!(
            run(&["-Mode", "core", "-Scope", "-Tree", "x"]),
            Err("-Scope has no value; give it as -Scope <value>".to_string())
        );
    }

    #[test]
    fn a_parameter_given_twice() {
        assert_eq!(
            run(&["-Mode", "core", "-mode", "full"]),
            Err("-Mode is given more than once".to_string())
        );
        assert_eq!(
            run(&["-Mode", "full", "-StageEnd", "-StageEnd"]),
            Err("-StageEnd is given more than once".to_string())
        );
    }

    #[test]
    fn stage_end_takes_no_value() {
        assert_eq!(
            run(&["-Mode", "full", "-StageEnd:true"]),
            Err("-StageEnd takes no value; got '-StageEnd:true'".to_string())
        );
    }

    #[test]
    fn unknown_abbreviated_and_positional_arguments() {
        for argument in ["-M", "core", "--Mode", "-Modes"] {
            assert_eq!(
                run(&[argument]),
                Err(format!(
                    "unknown argument '{argument}': the gate takes -Mode, -Scope, -Tree and \
                     -StageEnd, and -Handoff from tools\\gate.ps1 (tools\\README.md, \"Commands\")"
                ))
            );
        }
    }

    #[test]
    fn the_handoff_file_of_gate_ps1() {
        assert_eq!(
            run(&["-Mode", "full", "-handoff", "h.txt"]).map(|arguments| arguments.handoff),
            Ok(Some("h.txt".to_string()))
        );
        assert_eq!(
            run(&["-Mode", "full", "-Handoff"]),
            Err("-Handoff has no value; give it as -Handoff <value>".to_string())
        );
    }

    #[test]
    fn an_argument_that_is_not_unicode() {
        use std::os::windows::ffi::OsStringExt;
        let raw = vec![
            OsString::from("-Mode"),
            OsString::from_wide(&[0x0063, 0xD800]),
        ];
        assert_eq!(
            parse(&raw),
            Err("argument 2 is not valid Unicode text: 'c\u{FFFD}'".to_string())
        );
    }
}
