//! What a run drives and how the engine is configured for it.

use hbs_schema::{ClockName, Source};

/// What a run drives.
///
/// Downstream matches keep a wildcard for future targets:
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
    /// Bench equipment controlled by a guarded arming session.
    Bench,
}

impl RunTarget {
    /// The source label of everything the run produces. This is the one place a target becomes
    /// a [`Source`]: the record header, the record store and every line take the label from it.
    pub fn source(&self) -> Source {
        match self {
            RunTarget::Simulated => Source::Simulated,
            RunTarget::Bench => Source::Bench,
        }
    }

    /// The clock of the engine in a run on this target, which every time of the record names.
    /// In a simulated run the engine clock is the virtual clock (plan 3.12, rule 5). This is the
    /// one place a target becomes a [`ClockName`].
    pub fn clock(&self) -> ClockName {
        match self {
            RunTarget::Simulated => ClockName::Virtual,
            RunTarget::Bench => ClockName::Engine,
        }
    }
}

/// How an engine is set up for one run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunConfig {
    pub target: RunTarget,
    pub session: SessionShape,
    /// The `deadline_ms` the engine puts on every call. The host owns the value
    /// (`hbs_cli::CALL_DEADLINE_MS`); the engine only carries it.
    pub call_deadline_ms: u64,
}

/// The session's safety machinery, distinct from the origin of its values.
/// A bench target always requires arming, independently of the rehearsal shape.
///
/// ```compile_fail,E0451
/// let shape = hbs_engine::SessionShape { arming: true };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionShape {
    arming: bool,
}

impl SessionShape {
    pub const SIMULATOR: Self = Self { arming: false };

    #[cfg(feature = "fixtures")]
    pub(crate) const REHEARSAL: Self = Self { arming: true };

    /// Whether this session needs the arming state machine. This grants no permission.
    pub fn requires_arming(self) -> bool {
        self.arming
    }
}

impl RunConfig {
    pub fn requires_arming(self) -> bool {
        self.target == RunTarget::Bench || self.session.requires_arming()
    }

    /// The single mapping from a session and target to its engine clock.
    pub fn clock(self) -> ClockName {
        if self.requires_arming() {
            ClockName::Engine
        } else {
            self.target.clock()
        }
    }
}
