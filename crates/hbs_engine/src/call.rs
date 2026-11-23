//! The content of one device call: what the guard let through, as plain data for encoding.

use hbs_schema::{EffectClass, Name, StepRef, Value};

/// The identity of one call inside one run.
///
/// The first call of a run is `CallSerial(1)`; every later call takes the next number. A call
/// the guard refused takes none. The text form `c<n>` is the `call` member of the request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CallSerial(pub u64);

impl CallSerial {
    /// The text form: `c` followed by the number in decimal, without sign and without a
    /// leading zero (`c1`, `c12`).
    pub fn as_text(&self) -> String {
        format!("c{}", self.0)
    }
}

/// What a call asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallKind {
    /// A verb of the role's type.
    Verb,
    /// A level reading of the role's type. It travels as a call whose member is the reading's
    /// name.
    Reading,
}

/// Why the engine makes a call. It names the reason, not a permission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallCause {
    /// A guarded request at an idle or halted bench.
    Manual,
    /// A guarded protection write or read during arming (contract 32a).
    Arming,
    /// An action line, or the one read of an `expect` outside a window.
    Line,
    /// A sample of a judging line in a window.
    Window,
    /// The read of a `requires_fresh` reading before a verb.
    Precondition,
    /// The read that confirms the safe state at the end of the run.
    SafeConfirm,
}

/// The content of one checked call.
///
/// Plain data. Holding one is no permission to send anything: the only entry of the host's link
/// for a device call takes a [`CheckedCall`](crate::CheckedCall), and only the guard makes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallParts {
    pub serial: CallSerial,
    pub role: Name,
    /// The verb or the reading.
    pub member: Name,
    pub kind: CallKind,
    /// The arguments in the order the line wrote them. Empty for a reading.
    pub args: Vec<(Name, Value)>,
    /// The verb's effect class as the type declares it. `Observe` for a reading.
    pub effect: EffectClass,
    pub cause: CallCause,
    /// The step of the line that asked for the call. `None` for [`CallCause::SafeConfirm`].
    pub step: Option<StepRef>,
}
