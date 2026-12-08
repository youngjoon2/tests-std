//! The new line, members and labels of record version 7 (contract change P3-C2, ADR 0061 and
//! ADR 0062; `hbs_record.md`, "기록 판 7"): a session's operations on the `resource` line, the
//! `artifact` line, an aggregate's basis, the markers of secret and sensitive values and the
//! header's secrets.
//!
//! Package P3-N3R raised [`RECORD_VERSION`](crate::RECORD_VERSION) to [`VERSION`] with the members
//! and variants of existing types ([`ResourceEvent::session`](crate::ResourceEvent::session),
//! [`EventBody::Artifact`], the basis of the read and verdict lines, [`LineValue::Secret`],
//! [`Header::secrets`](crate::Header::secrets), [`Event::redacted`](crate::Event::redacted)) and the
//! fold rules (`fold.rs`); the bytes are `hbs_wire`'s.

use hbs_schema::{ClockName, Detail, Digest, Name, Nanos, StepRef, TimeSpan};

use crate::spelling::spellings;
use crate::{
    ActionOutcome, EndState, EventBody, LimitRefusal, LineValue, ManualOutcome, ReadValue,
    RefusalError, ResourceEvent, ResourceOp, ResourceOutcome, StreamItemLine,
};

/// The record version of this contract: the version this crate writes.
pub const VERSION: u32 = 7;

/// The inconclusive reason of an aggregate whose basis lost samples or does not cover its window
/// (ADR 0061 decision 8): `hbs_schema::InconclusiveReason`'s spelling, added with that label by
/// package P3-N2 (`표본 잃음` / `Samples lost`).
pub const SAMPLES_LOST: &str = "samples_lost";

/// A session's state as a record line writes it (ADR 0061 decision 2): the five words of
/// `hbs_catalog::session::SessionState`, held here because the record is read without a
/// registry. `Unknown` is the word for "not known"; nothing stands in for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SessionWord {
    Running,
    /// It ended by itself.
    Finished,
    Failed,
    Stopped,
    Unknown,
}

spellings!(SessionWord {
    Running => "running",
    Finished => "finished",
    Failed => "failed",
    Stopped => "stopped",
    Unknown => "unknown",
});

impl SessionWord {
    /// Every state, in the order of the spelling table.
    pub const ALL: [SessionWord; 5] = [
        SessionWord::Running,
        SessionWord::Finished,
        SessionWord::Failed,
        SessionWord::Stopped,
        SessionWord::Unknown,
    ];
}

/// What became of one declared artifact of one call (ADR 0061 decision 9). The host measured the
/// file itself; no outcome but `Saved` says the file is there as the adapter reported it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArtifactOutcome {
    /// Reported, there, within its bounds, and the host's size and digest are the reported ones.
    Saved,
    /// Declared, not reported, and no file is there (a twin never makes one).
    NotProduced,
    /// Reported, and no file is there.
    Missing,
    /// Reported, there, and the host's size or digest is not the reported one.
    Mismatch,
    /// There, and larger than its declaration's `max_bytes` or than what the run has left.
    TooLarge,
    /// There and not vouched for: not reported (the call ended otherwise, or its reply left it
    /// out), or the host could not read it to its end.
    Incomplete,
}

spellings!(ArtifactOutcome {
    Saved => "saved",
    NotProduced => "not_produced",
    Missing => "missing",
    Mismatch => "mismatch",
    TooLarge => "too_large",
    Incomplete => "incomplete",
});

impl ArtifactOutcome {
    /// Every outcome, in the order of the spelling table (the order of the fixed words of
    /// `ux.md`).
    pub const ALL: [ArtifactOutcome; 6] = [
        ArtifactOutcome::Saved,
        ArtifactOutcome::NotProduced,
        ArtifactOutcome::Missing,
        ArtifactOutcome::Mismatch,
        ArtifactOutcome::TooLarge,
        ArtifactOutcome::Incomplete,
    ];
}

/// What the adapter (or the code command's pack) reported of a file it wrote: kept beside the
/// host's measure whenever there was a report and the outcome is not [`ArtifactOutcome::Saved`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactReport {
    pub bytes: u64,
    pub digest: Digest,
}

/// The line `artifact`: one declared artifact of one call, after the line of that call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactEvent {
    /// The line whose call declared it. `None` when no line's call ended the session: the engine
    /// released it at a scope's end, or the safing stopped it.
    pub step: Option<StepRef>,
    /// The session's handle, for an artifact of a session.
    pub handle: Option<Name>,
    /// The name of the call's folder under `artifacts/`: the call serial (`c7`) of a device call
    /// or of a session's start, `cmd<n>` of a code command's run.
    pub call: String,
    pub name: Name,
    /// The declaration's media type, as declared.
    pub media: String,
    /// `artifacts/<call>/<name>`, relative to the run folder, with `/`.
    pub path: String,
    /// The size the host measured. `None` when there was no file to measure.
    pub bytes: Option<u64>,
    /// The digest the host measured. `None` when it did not read the file to its end within the
    /// bounds.
    pub digest: Option<Digest>,
    /// What was reported, when there was a report and the outcome is not [`ArtifactOutcome::Saved`]
    /// (`missing`, `mismatch`, `too_large`, `incomplete`).
    pub reported: Option<ArtifactReport>,
    pub outcome: ArtifactOutcome,
    pub detail: Option<Detail>,
}

/// What an aggregate reading's value stands on (ADR 0061 decision 8): the items counted, the items
/// lost, and the span covered, on the clock the adapter named. The engine judges with it; it is
/// no time of the engine's clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Basis {
    pub samples: u64,
    pub lost: u64,
    pub from: Nanos,
    pub to: Nanos,
    pub clock: ClockName,
}

/// One element of the `safe` line's `sessions`: the answer of `device.safe` to one session entry of
/// the stored plan, in the plan's order. `commanded` is `None` when the answer did not say; `state`
/// is `Unknown` then. `reason` is the answer's reason as received (kind and detail), as for a
/// channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeSessionLine {
    pub session_id: String,
    pub commanded: Option<bool>,
    pub state: SessionWord,
    pub reason: Option<Detail>,
}

/// What a `resource` line says of a session (ADR 0061): which members stand with which op is
/// `hbs_record.md`, "기록 판 7".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionPart {
    /// The role and the declared session, of a `start` only.
    pub session: Option<(Name, Name)>,
    /// The engine's name of the session (`r<n>`). `None` for a start the guard refused, which got
    /// none, and for a call of a handle that was never started.
    pub session_id: Option<String>,
    /// The arguments of a `start` or an `update`, in the order the line wrote them.
    pub args: Vec<(Name, LineValue)>,
    /// [send instant, reply instant] of the call on the engine clock. `None` when no request was
    /// written.
    pub t: Option<TimeSpan>,
    /// The instant the engine learned the end, of an `ended` only. Never beside `t`.
    pub at: Option<Nanos>,
    /// Present exactly when `t` or `at` is.
    pub clock: Option<ClockName>,
    /// Present exactly when the outcome is [`ResourceOutcome::Refused`].
    pub refusal: Option<RefusalError>,
    /// The session's state as the engine knows it after the call. `None` when the line says none
    /// (a call that was refused or not sent).
    pub state: Option<SessionWord>,
    /// The fields the reply gave, as a read line's values. Empty when the call is not `done`.
    pub values: Vec<ReadValue>,
}

/// A session that ended `failed` or `unknown` without being asked to (a `resource` line `ended`):
/// a warning of the test or file it happened in. It changes no verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionEndWarning {
    /// The number of the `ended` line.
    pub n: u64,
    pub session_id: String,
    pub handle: Name,
    /// [`SessionWord::Failed`] or [`SessionWord::Unknown`].
    pub state: SessionWord,
    pub detail: Option<Detail>,
}

/// One row of a run's session ends (the fold, `hbs_record.md` "기록 판 7"): a session the run
/// started that did not end on a stop the run answered and saw done. No session end is
/// `Confirmed`: the engine has no read of its own that confirms a session stopped (HB-17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionEndRow {
    pub session_id: String,
    pub handle: Name,
    pub end: EndState,
}

/// What stands in a record for a value no record holds (ADR 0062 decision 5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SecretMarker {
    /// A secret of this PC's store, by its name: `{"secret":"<name>"}`. No digest of it.
    Stored(Name),
    /// The value of a sensitive reading (or a name bound to one): `{"sensitive":"<role>.<reading>"}`.
    Sensitive { role: Name, reading: Name },
}

impl SecretMarker {
    /// The marker in a text: `[secret:<name>]` or `[sensitive:<role>.<reading>]`.
    pub fn as_text(&self) -> String {
        match self {
            SecretMarker::Stored(name) => format!("[secret:{}]", name.as_str()),
            SecretMarker::Sensitive { role, reading } => {
                format!("[sensitive:{}.{}]", role.as_str(), reading.as_str())
            }
        }
    }
}

/// Whether the run read this PC's secret store (header member `secrets`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SecretStore {
    /// A bench run read the values of the names it calls from the store.
    Read,
    /// A simulation run: the store was not read (ADR 0062 decision 8).
    NotRead,
}

spellings!(SecretStore {
    Read => "read",
    NotRead => "not_read",
});

impl SecretStore {
    /// Both, in the order of the spelling table.
    pub const ALL: [SecretStore; 2] = [SecretStore::Read, SecretStore::NotRead];
}

/// The header member `secrets` of a run whose plan calls a secret: whether the store was read and
/// the names the plan calls, in the order the plan first calls them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretsHeader {
    pub store: SecretStore,
    pub names: Vec<Name>,
}

fn any_marker<'a>(mut values: impl Iterator<Item = &'a LineValue>) -> bool {
    values.any(|value| matches!(value, LineValue::Secret(_)))
}

fn named_marker(values: &[(Name, LineValue)]) -> bool {
    any_marker(values.iter().map(|(_, value)| value))
}

/// Whether a value the guard's refusal holds is a marker.
fn refusal_marker(refusal: &RefusalError) -> bool {
    match refusal {
        RefusalError::LimitRefused(entries) => {
            any_marker(entries.iter().filter_map(|entry| match entry {
                LimitRefusal::Incomparable { got, .. } => Some(got),
                _ => None,
            }))
        }
        RefusalError::SpanUnavailable { got, .. } => any_marker(std::iter::once(got.as_ref())),
        RefusalError::IdentityMismatch(note) => any_marker(note.expected.iter().chain([&note.got])),
        RefusalError::ArgUnfit(args) => any_marker(args.iter().map(|arg| &arg.got)),
        _ => false,
    }
}

fn outcome_marker(outcome: &ActionOutcome) -> bool {
    matches!(outcome, ActionOutcome::Refused(refusal) if refusal_marker(refusal))
}

/// Whether a `resource` line is one only version 7 has.
fn session_line(line: &ResourceEvent) -> bool {
    line.session.is_some()
        || matches!(line.op, ResourceOp::Update | ResourceOp::Ended)
        || matches!(
            line.outcome,
            ResourceOutcome::DeviceRejected
                | ResourceOutcome::AdapterRejected
                | ResourceOutcome::Unknown
                | ResourceOutcome::NotSent
                | ResourceOutcome::Refused
        )
}

/// Whether a line after the header is, or holds, what only version 7 has: such a line has no
/// place in a record of version 1 to 6. The header's members are the fold's own check, and
/// [`Event::redacted`](crate::Event::redacted) stands beside the body.
pub(crate) fn only_here(body: &EventBody) -> bool {
    match body {
        EventBody::Artifact(_) => true,
        EventBody::Resource(line) => session_line(line),
        EventBody::Read(read) => {
            read.handle.is_some()
                || read.basis.is_some()
                || named_marker(&read.args)
                || any_marker(read.values.iter().map(|value| &value.value))
                || outcome_marker(&read.outcome)
        }
        EventBody::Verdict(verdict) => verdict.basis.is_some() || any_marker(verdict.value.iter()),
        EventBody::Safe(safe) => !safe.sessions.is_empty(),
        EventBody::Enter(enter) => enter.iter.as_ref().is_some_and(|i| named_marker(&i.vars)),
        EventBody::Action(action) => named_marker(&action.args) || outcome_marker(&action.outcome),
        EventBody::Let(line) => any_marker(std::iter::once(&line.value)),
        EventBody::CommandValue(line) => any_marker(std::iter::once(&line.value)),
        EventBody::NodeError(line) => any_marker(line.value.iter()),
        EventBody::Manual(line) => {
            named_marker(&line.args)
                || matches!(&line.outcome, ManualOutcome::Refused(refusal) if refusal_marker(refusal))
        }
        EventBody::Stream(line) => line.items.iter().any(
            |item| matches!(item, StreamItemLine::Understood { data, .. } if named_marker(data)),
        ),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each label reads back from its spelling and the spellings are the contract's. Catches a
    /// spelling typed otherwise than `hbs_record.md` ("기록 판 7"), a label that reads another's
    /// spelling, and an outcome left out of its table.
    #[test]
    fn the_spellings_of_version_7_are_the_contracts() {
        let states: Vec<&str> = SessionWord::ALL.iter().map(SessionWord::as_str).collect();
        assert_eq!(
            states,
            ["running", "finished", "failed", "stopped", "unknown"]
        );
        for state in SessionWord::ALL {
            assert_eq!(SessionWord::parse(state.as_str()), Some(state));
        }
        let outcomes: Vec<&str> = ArtifactOutcome::ALL
            .iter()
            .map(ArtifactOutcome::as_str)
            .collect();
        assert_eq!(
            outcomes,
            [
                "saved",
                "not_produced",
                "missing",
                "mismatch",
                "too_large",
                "incomplete"
            ]
        );
        for outcome in ArtifactOutcome::ALL {
            assert_eq!(ArtifactOutcome::parse(outcome.as_str()), Some(outcome));
        }
        let stores: Vec<&str> = SecretStore::ALL.iter().map(SecretStore::as_str).collect();
        assert_eq!(stores, ["read", "not_read"]);
        assert_eq!(SecretStore::parse("not_read"), Some(SecretStore::NotRead));
        assert_eq!(VERSION, 7);
    }

    /// The hand cases of the header's head are those of version 6 with this version's head after
    /// them. Catches a case file that drops an earlier head or names another version last.
    #[test]
    fn the_record_version_cases_end_with_version_7() {
        let six = include_str!("../../../fixtures/s13/slot/record6/record-version.cases");
        let seven = include_str!("../../../fixtures/s15/record7/record-version.cases");
        // The head of version 6 with its number turned into this version's.
        let six_head = six.lines().last().unwrap_or_default();
        let head = six_head.replace(":6,", &format!(":{VERSION},"));
        assert_ne!(head, six_head);
        assert_eq!(seven, format!("{six}{head}\n"));
    }

    /// The spellings version 7 adds to the labels of earlier versions read as the new variants and
    /// back. Catches a spelling typed otherwise than the contract's and a variant that reads as
    /// another's spelling.
    #[test]
    fn the_added_spellings_are_the_earlier_labels() {
        use crate::InputKind;
        assert_eq!(ResourceOp::parse("update"), Some(ResourceOp::Update));
        assert_eq!(ResourceOp::parse("ended"), Some(ResourceOp::Ended));
        for (spelling, outcome) in [
            ("device_rejected", ResourceOutcome::DeviceRejected),
            ("adapter_rejected", ResourceOutcome::AdapterRejected),
            ("unknown", ResourceOutcome::Unknown),
            ("not_sent", ResourceOutcome::NotSent),
            ("refused", ResourceOutcome::Refused),
        ] {
            assert_eq!(ResourceOutcome::parse(spelling), Some(outcome));
            assert_eq!(outcome.as_str(), spelling);
        }
        assert_eq!(InputKind::parse("table"), Some(InputKind::Table));
    }
}
