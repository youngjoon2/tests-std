//! The stages of the gate, in the order they run (tools\README.md, "Gate stages"), and the line
//! that says which of them a run did not do.
//!
//! The stages move from tools\gate.ps1 to this program one package at a time (ADR 0069). At every
//! commit each stage has one implementation. A run of hbs-gate.exe that leaves out a stage of its
//! mode never ends with PASS: it ends with the INCOMPLETE line and a nonzero exit code. No stage
//! has moved yet, so every stage of the mode is in that line.

use crate::args::Mode;

/// The eleven stages of tools\gate.ps1, cheapest first, each with whether full mode runs it.
/// Core mode runs all eleven; full mode all but `paths`.
const STAGES: [(&str, bool); 11] = [
    ("inputs", true),
    ("toolchain", true),
    ("paths", false),
    ("format", true),
    ("links", true),
    ("vendor", true),
    ("layers", true),
    ("scans", true),
    ("dependencies", true),
    ("clippy", true),
    ("tests", true),
];

/// The names of the stages that `mode` runs, in order.
fn stages_of(mode: Mode) -> Vec<&'static str> {
    STAGES
        .iter()
        .filter(|(_, in_full)| mode == Mode::Core || *in_full)
        .map(|(name, _)| *name)
        .collect()
}

/// The last line of a run that did not do every stage of its mode: here, all of them.
pub fn incomplete_line(mode: Mode) -> String {
    format!(
        "[gate] INCOMPLETE (not run here: {})",
        stages_of(mode).join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_lists_the_eleven_stages_in_the_order_of_gate_ps1() {
        assert_eq!(
            incomplete_line(Mode::Core),
            "[gate] INCOMPLETE (not run here: inputs, toolchain, paths, format, links, vendor, \
             layers, scans, dependencies, clippy, tests)"
        );
    }

    #[test]
    fn full_leaves_out_paths_only() {
        assert_eq!(
            incomplete_line(Mode::Full),
            "[gate] INCOMPLETE (not run here: inputs, toolchain, format, links, vendor, layers, \
             scans, dependencies, clippy, tests)"
        );
    }
}
