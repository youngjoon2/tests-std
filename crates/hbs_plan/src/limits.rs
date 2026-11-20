//! The bounds of a plan (quality rules RS-5): each is a code constant with its reason. A file
//! that goes past one gets the finding the description document names (section 4.10), never a
//! plan that is cut silently.
//!
//! How deep group calls nest is `hbs_catalog::MAX_CALL_DEPTH`: the registry derives group
//! effects with the same bound, so one bound has one owner (contract 26).

/// The largest count a `repeat` takes (`repeat-limit` above it). A round is numbered by a
/// `u32` in a step reference (`iter:<i>`); a million rounds is far beyond a bench test (design
/// 6.8 counts `37/1000`) and keeps the number of judged lines of one run bounded.
pub const MAX_REPEAT: u32 = 1_000_000;

/// How deep `repeat` and `for each` nest (`repeat-limit` deeper). The line depth of a script is
/// bounded by `hbs_script::MAX_DEPTH` (16); eight nested loops leave the file, the test, a step
/// and an action with its window and judging line room above them.
pub const MAX_LOOP_DEPTH: usize = 8;

/// The most values one `for each` lists (`repeat-limit` above it). The static checks of a body
/// that reads the loop variable run once per value, so the bound bounds that work too.
pub const MAX_EACH_VALUES: usize = 1024;

/// The most nodes one plan holds after group expansion (`expansion-limit` above it). A group
/// called from many places is expanded at each call site; the bound keeps a file of nested
/// calls from making a plan whose size is not the size of its text.
pub const MAX_PLAN_NODES: usize = 65_536;
