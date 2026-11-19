//! Compileable fake input for the proposed live-run model surface; no hardware data.
use hbs_plan::SlotKey;
// The including consumer imports these public hbs_project::run types.
use super::{BreakpointInput, DebugStart};

pub const CSV: &[u8] = b"TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,,,\n1,2,Fake,,,\n2,1,Fake,,,\n2,2,Fake,,,\n3,1,Fake,,,\n";

pub fn options() -> DebugStart {
    DebugStart {
        pause_on_entry: true,
        breakpoints: vec![
            BreakpointInput::Slot(SlotKey { tc: 2, sequence: 1 }),
            BreakpointInput::Slot(SlotKey { tc: 9, sequence: 9 }),
        ],
    }
}
