//! The measurement example (S2-CG plan 10.2, package S2-GM; OD-25): typing and scrolling
//! in large documents, measured without a window. S2-GM writes it in this folder; the
//! `[[example]]` entry in the crate manifest is the contract's.
//!
//! What it measures, in a `SourceView` over the real documents service on gpui's test
//! platform: one typed character (from the key event to the end of the first frame that shows
//! it, `quality-rules.md` 1 R2) and one frame of scrolling (R1), in a 10 000-line document and
//! in two documents of `DOCUMENT_MAX_BYTES`, the second with one line of exactly
//! `LINE_MAX_BYTES`: the worst case the editor opens (GD-15, GD-21, ADR 0029; S2-CG decisions
//! 22). It prints the fields `quality-rules.md` 1 asks of a report. The numbers are not an
//! acceptance (OD-25 (a)): the lead decided GD-15 and GD-21 from its first runs (decisions 19
//! and 20), whose third document had a 1 MiB line that is now over the line-length limit.
//!
//! Run it with `.\tools\cargo.ps1 run -p hbs_view_source --example measure` (add `--release`
//! for the optimized build the targets name). Its windowless test (`test = true`) runs the
//! same measurement and checks that every field is printed; it asserts no time.

mod build_info;
mod documents;
mod report;
mod run;
#[cfg(test)]
mod tests;

use crate::report::Report;
use crate::run::Plan;

/// The samples of each measure.
const PLAN: Plan = Plan {
    warmup: 10,
    typed: 200,
    wheel_events: 200,
};

/// Builds the documents, measures each and puts the report together.
fn measure() -> Report {
    let documents = documents::documents()
        .iter()
        .map(|document| run::measure(document, PLAN))
        .collect();
    Report {
        profile: build_info::profile(),
        commit: build_info::commit(),
        processors: std::thread::available_parallelism()
            .map(usize::from)
            .map_err(|error| error.to_string()),
        warmup: PLAN.warmup,
        documents,
    }
}

fn main() {
    print!("{}", measure().render());
}
