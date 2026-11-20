//! What a run drives and how the engine is configured for it.

use hbs_schema::{ClockName, Source};

/// What a run drives.
///
/// Stage 1 can express a simulated run only. `Bench` is added by the commit that passes the
/// stage-3 safety gate (HB-22), so a downstream `match` keeps a wildcard arm:
///
/// ```compile_fail,E0004
/// fn label(target: hbs_engine::RunTarget) -> &'static str {
///     match target {
///         hbs_engine::RunTarget::Simulated => "simulated",
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunTarget {
    /// The twins of `hbs-sim.exe`, on the virtual clock.
    Simulated,
}

impl RunTarget {
    /// The source label of everything the run produces. This is the one place a target becomes
    /// a [`Source`]: the record header, the record store and every line take the label from it.
    pub fn source(&self) -> Source {
        match self {
            RunTarget::Simulated => Source::Simulated,
        }
    }

    /// The clock of the engine in a run on this target, which every time of the record names.
    /// In a simulated run the engine clock is the virtual clock (plan 3.12, rule 5). This is the
    /// one place a target becomes a [`ClockName`].
    pub fn clock(&self) -> ClockName {
        match self {
            RunTarget::Simulated => ClockName::Virtual,
        }
    }
}

/// How an engine is set up for one run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunConfig {
    pub target: RunTarget,
    /// The `deadline_ms` the engine puts on every call. The host owns the value
    /// (`hbs_cli::CALL_DEADLINE_MS`); the engine only carries it.
    pub call_deadline_ms: u64,
}
