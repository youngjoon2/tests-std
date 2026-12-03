//! The new line, members and labels of record version 7 (contract change P3-C2, ADR 0061 and
//! ADR 0062; `hbs_record.md`, "기록 판 7"): a session's operations on the `resource` line, the
//! `artifact` line, an aggregate's basis, the markers of secret and sensitive values and the
//! header's secrets.
//!
//! The types and spellings here are real; nothing in this crate writes or folds them yet.
//! Package P3-N3 raises [`RECORD_VERSION`](crate::RECORD_VERSION) to [`VERSION`] with the members
//! and variants of existing types the description document lists (the session part of
//! [`ResourceEvent`](crate::ResourceEvent), `EventBody::Artifact`, the basis of the read and
//! verdict lines, `LineValue::Secret`, `Header::secrets`, the line member `redacted`), the fold
//! rules and the spellings this module holds as constants until they move into their labels; the
//! bytes are `hbs_wire`'s.

use hbs_schema::{ClockName, Detail, Digest, Name, Nanos, StepRef};

use crate::EndState;

use crate::spelling::spellings;

/// The record version of this contract: the version package P3-N3 writes.
pub const VERSION: u32 = 7;

/// The spellings version 7 adds to [`ResourceOp`](crate::ResourceOp): a session's update, and the
/// end of a session the engine learned from the adapter (it ended by itself, failed, or its
/// state became unknown).
pub const OP_UPDATE: &str = "update";
pub const OP_ENDED: &str = "ended";

/// The spellings version 7 adds to [`ResourceOutcome`](crate::ResourceOutcome): the outcomes of a
/// session's guarded call, those of the action line (`done` and `failed` are there already).
pub const RESOURCE_OUTCOMES_ADDED: [&str; 5] = [
    "device_rejected",
    "adapter_rejected",
    "unknown",
    "not_sent",
    "refused",
];

/// The spelling version 7 adds to [`InputKind`](crate::InputKind): a table file a session's
/// `table` argument names (ADR 0061 decision 7).
pub const INPUT_TABLE: &str = "table";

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

    /// The spellings version 7 adds to the labels of earlier versions are not spellings of those
    /// labels yet: this contract writes them, package P3-N3 moves them in. Catches a label that
    /// already reads a version-7 word before the version is raised.
    #[test]
    fn the_added_spellings_are_not_read_by_the_earlier_labels() {
        use crate::{InputKind, ResourceOp, ResourceOutcome};
        assert_eq!(ResourceOp::parse(OP_UPDATE), None);
        assert_eq!(ResourceOp::parse(OP_ENDED), None);
        for spelling in RESOURCE_OUTCOMES_ADDED {
            assert_eq!(ResourceOutcome::parse(spelling), None, "{spelling}");
        }
        assert_eq!(InputKind::parse(INPUT_TABLE), None);
    }

    /// The end row the rule of `hbs_record.md` ("기록 판 7", the session ends) gives a session's
    /// facts: `None` for no row, else the end state's spelling.
    fn session_end(facts: &[Vec<&str>]) -> Option<&'static str> {
        let start = facts.first().unwrap_or_else(|| panic!("no start"));
        assert_eq!(start[0], "start");
        if !matches!(start[1], "done" | "unknown") {
            return None;
        }
        let last = facts.last().unwrap_or(start);
        let state = SessionWord::parse(last[last.len() - 1]);
        let (kind, state) = match last[0] {
            "safe" => ("safe", SessionWord::parse(last[2])),
            other => (other, state),
        };
        let ended = matches!(
            state,
            Some(SessionWord::Stopped | SessionWord::Finished | SessionWord::Failed)
        );
        Some(match (kind, state) {
            ("stop", _) if ended && last[1] == "done" => return None,
            ("ended" | "safe", _) if ended => "commanded",
            ("stop" | "safe", Some(SessionWord::Running)) => "failed",
            _ => "unknown",
        })
    }

    /// Every hand case of a run's session ends keeps the rule: a session ends without a row only on
    /// a stop the run saw done, any other end the adapter reported is `commanded` (never
    /// `confirmed`), a session still running after a stop or a safe is `failed`, and every other
    /// last fact is `unknown`. All four answers have a case. Catches a hand case written against
    /// another rule, which package P3-N3's fold would then follow.
    #[test]
    fn the_session_end_cases_keep_the_rule() {
        let cases = include_str!("../../../fixtures/s15/record7/session-ends.cases");
        let mut lines = cases.lines();
        assert_eq!(lines.next(), Some("hbs-session-ends 1"));
        let mut seen: Vec<&str> = Vec::new();
        for line in lines.filter(|line| !line.starts_with('#')) {
            let cells: Vec<&str> = line.split('|').collect();
            let [kind, name, facts, end] = cells.as_slice() else {
                panic!("not four cells: {line}");
            };
            assert_eq!(*kind, "case");
            let facts: Vec<Vec<&str>> = facts.split(';').map(|f| f.split(':').collect()).collect();
            let expected = session_end(&facts).unwrap_or("none");
            assert_eq!(*end, expected, "{name}");
            seen.push(end);
        }
        for end in ["none", "commanded", "failed", "unknown"] {
            assert!(seen.contains(&end), "no case of {end}");
        }
        assert!(!seen.contains(&EndState::Confirmed.as_str()));
    }
}
