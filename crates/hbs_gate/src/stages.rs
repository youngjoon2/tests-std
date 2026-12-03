//! The stages of the gate, in the order they run (tools\README.md, "Gate stages"), which of them
//! run here, and the line that says which of them a run did not do.
//!
//! The stages move from tools\gate.ps1 to this program one package at a time (ADR 0069). At every
//! commit each stage has one implementation. A run of hbs-gate.exe that leaves out a stage of its
//! mode never ends with PASS: it ends with the INCOMPLETE line and a nonzero exit code. E-1 moved
//! inputs, toolchain, paths and format.

use crate::args::Mode;

/// A stage: its name, whether full mode runs it (core mode runs all), whether it runs here.
struct Stage {
    name: &'static str,
    in_full: bool,
    here: bool,
}

const fn stage(name: &'static str, in_full: bool, here: bool) -> Stage {
    Stage {
        name,
        in_full,
        here,
    }
}

/// The eleven stages of the gate, cheapest first.
const STAGES: [Stage; 11] = [
    stage("inputs", true, true),
    stage("toolchain", true, true),
    stage("paths", false, true),
    stage("format", true, true),
    stage("links", true, false),
    stage("vendor", true, false),
    stage("layers", true, false),
    stage("scans", true, false),
    stage("dependencies", true, false),
    stage("clippy", true, false),
    stage("tests", true, false),
];

/// The names of the stages that `mode` runs and this program does not, in order.
fn left_out(mode: Mode) -> Vec<&'static str> {
    STAGES
        .iter()
        .filter(|stage| (mode == Mode::Core || stage.in_full) && !stage.here)
        .map(|stage| stage.name)
        .collect()
}

/// The last line of a run that did every stage here: the stages of its mode left out.
pub fn incomplete_line(mode: Mode) -> String {
    format!(
        "[gate] INCOMPLETE (not run here: {})",
        left_out(mode).join(", ")
    )
}

/// The last line of a run that hands its values to tools\gate.ps1 (`-Handoff`): the stages of
/// its mode left out, which tools\gate.ps1 runs. No verdict.
pub fn handed_over_line(mode: Mode) -> String {
    format!(
        "[gate] HANDED OVER to tools\\gate.ps1 (not run here: {})",
        left_out(mode).join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_modes_leave_out_the_seven_stages_from_links_on() {
        let seven = "[gate] INCOMPLETE (not run here: links, vendor, layers, scans, dependencies, \
                     clippy, tests)";
        assert_eq!(incomplete_line(Mode::Core), seven);
        assert_eq!(incomplete_line(Mode::Full), seven);
    }

    #[test]
    fn the_stages_here_come_first_in_the_order_of_the_gate() {
        let here: Vec<&str> = STAGES
            .iter()
            .take_while(|stage| stage.here)
            .map(|stage| stage.name)
            .collect();
        assert_eq!(here, ["inputs", "toolchain", "paths", "format"]);
        assert!(STAGES.iter().skip(here.len()).all(|stage| !stage.here));
    }

    #[test]
    fn the_handed_over_line_names_the_stages_left_to_gate_ps1() {
        assert_eq!(
            handed_over_line(Mode::Full),
            "[gate] HANDED OVER to tools\\gate.ps1 (not run here: links, vendor, layers, scans, \
             dependencies, clippy, tests)"
        );
    }
}
