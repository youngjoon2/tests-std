//! Who started a run, when the control side said so (contract 59, section 8; ADR 0045): the
//! value of the optional `run.start` member `requested_by` and of the optional header member
//! `started_by` (record version 4, by the growing rule: a member is added, nothing changes).
//! The app gives it only for a run an AI operation started; a person's start and the command
//! line carry no member, and a record without it was not started by an AI operation of this app.
//!
//! The header member is [`Header::started_by`](crate::Header::started_by) (package AIC-R): a
//! header of version 4 may hold it, one of version 1 to 3 holds it in no place
//! (`hbs_record.md`, 「시작한 쪽」).
//!
//! The words a person reads of it are made here, once (package FU-GB): the results view's row
//! and its history detail, the run panel's row (the assembly gives it), and the note of
//! `hbs export` all say [`StartedByRecord::text_in`] or [`StartedBy::text_in`], and choose their
//! icon by [`StartedByRecord::warns`] or [`StartedBy::warns`].

use hbs_schema::language::{Language, StatusWord};

/// Who started the run. The engine copies what the app said and does not check it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartedBy {
    /// An AI operation started it (`{"by":"agent","agent":…,"approval":…}`).
    Agent {
        agent: AgentName,
        approval: AgentApproval,
    },
}

impl StartedBy {
    /// The spelling of `by`.
    pub fn by(self) -> &'static str {
        match self {
            StartedBy::Agent { .. } => "agent",
        }
    }

    /// The words of the row that says who started the run (contract 59, 8; ux 3 「시작 · AI
    /// 에이전트」) in `lang`: `Started · AI agent · <name> · <approval>` / `시작 · AI 에이전트 ·
    /// <이름> · <승인>`, the name the agent's ([`AgentName::display_name`]) and the approval in the
    /// words of the AI operation approval axis ([`AgentApproval::word`]).
    pub fn text_in(self, lang: Language) -> String {
        match self {
            StartedBy::Agent { agent, approval } => format!(
                "{} · {} · {}",
                StatusWord::StartedByAnAiAgent.text(lang),
                agent.display_name(),
                approval.word().text(lang)
            ),
        }
    }

    /// The row warns: the operation proceeded without approval (setting 11). The other
    /// approvals are information.
    pub fn warns(self) -> bool {
        match self {
            StartedBy::Agent { approval, .. } => approval == AgentApproval::WithoutApproval,
        }
    }
}

/// The header member as read: a value this version reads, or the member's JSON text kept as
/// it was when a spelling is unknown to this version (FB-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartedByRecord {
    Read(StartedBy),
    Unrecognized(String),
}

impl StartedByRecord {
    /// The words of the row in `lang`: [`StartedBy::text_in`] of a member this version reads. A
    /// member it does not read is `Started · Value unknown to this version <its text>` / `시작 ·
    /// 이 버전이 모르는 값 <원문>` (FB-2), the member's text as the record holds it: the row's first
    /// word (`StartedByAnAiAgent`'s before its ` · `), not the agent the record does not say in a
    /// form this version reads.
    pub fn text_in(&self, lang: Language) -> String {
        match self {
            StartedByRecord::Read(by) => by.text_in(lang),
            StartedByRecord::Unrecognized(text) => {
                let started = StatusWord::StartedByAnAiAgent.text(lang);
                let head = started.split_once(" · ").map_or(started, |(head, _)| head);
                format!(
                    "{head} · {} {text}",
                    StatusWord::ValueUnknownToThisVersion.text(lang)
                )
            }
        }
    }

    /// The row warns for a member this version reads that says the operation proceeded without
    /// approval ([`StartedBy::warns`]). A member it does not read says no approval, so it does
    /// not warn.
    pub fn warns(&self) -> bool {
        match self {
            StartedByRecord::Read(by) => by.warns(),
            StartedByRecord::Unrecognized(_) => false,
        }
    }
}

/// The agent of the conversation whose operation started the run (`agent`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentName {
    Claude,
    Codex,
    Copilot,
}

impl AgentName {
    /// The three agents (ADR 0022, 3), in the order of the app's agent choice.
    pub const ALL: [AgentName; 3] = [AgentName::Claude, AgentName::Codex, AgentName::Copilot];

    /// The spelling of `agent`.
    pub fn as_str(self) -> &'static str {
        match self {
            AgentName::Claude => "claude",
            AgentName::Codex => "codex",
            AgentName::Copilot => "copilot",
        }
    }

    /// The agent of a spelling; `None` for a spelling this version does not know.
    pub fn parse(text: &str) -> Option<AgentName> {
        AgentName::ALL
            .into_iter()
            .find(|agent| agent.as_str() == text)
    }

    /// The agent's name as a person reads it, the same in both languages: `Claude`, `Codex`,
    /// `Copilot` (ux 3 「시작 · AI 에이전트」; not the record's spelling).
    pub fn display_name(self) -> &'static str {
        match self {
            AgentName::Claude => "Claude",
            AgentName::Codex => "Codex",
            AgentName::Copilot => "Copilot",
        }
    }
}

/// How the person let the operation start the run (`approval`; contract 59, 6.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentApproval {
    /// The person pressed [허용] on the operation's card.
    Asked,
    /// The person allowed that operation for the conversation.
    KindAllowed,
    /// Setting 11 was on: no card waited.
    WithoutApproval,
}

impl AgentApproval {
    /// The three approvals.
    pub const ALL: [AgentApproval; 3] = [
        AgentApproval::Asked,
        AgentApproval::KindAllowed,
        AgentApproval::WithoutApproval,
    ];

    /// The spelling of `approval`.
    pub fn as_str(self) -> &'static str {
        match self {
            AgentApproval::Asked => "asked",
            AgentApproval::KindAllowed => "kind_allowed",
            AgentApproval::WithoutApproval => "without_approval",
        }
    }

    /// The approval of a spelling; `None` for a spelling this version does not know.
    pub fn parse(text: &str) -> Option<AgentApproval> {
        AgentApproval::ALL
            .into_iter()
            .find(|approval| approval.as_str() == text)
    }

    /// The approval's word of ux 3's AI operation approval axis: `허용됨` / `Allowed`, `늘
    /// 허용(이 대화)` / `Always allowed (this conversation)`, `승인 없이 진행` / `Proceeded without
    /// approval`.
    pub fn word(self) -> StatusWord {
        match self {
            AgentApproval::Asked => StatusWord::Allowed,
            AgentApproval::KindAllowed => StatusWord::AlwaysAllowedInThisConversation,
            AgentApproval::WithoutApproval => StatusWord::ProceededWithoutApproval,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The spellings are the contract's (`hbs_control_mcp.md` 8) and each reads back as itself.
    /// Catches a renamed spelling and a parse that answers another value.
    #[test]
    fn the_spellings_are_the_contracts_and_read_back() {
        let agents: Vec<&str> = AgentName::ALL.iter().map(|a| a.as_str()).collect();
        assert_eq!(agents, ["claude", "codex", "copilot"]);
        let approvals: Vec<&str> = AgentApproval::ALL.iter().map(|a| a.as_str()).collect();
        assert_eq!(approvals, ["asked", "kind_allowed", "without_approval"]);
        for agent in AgentName::ALL {
            assert_eq!(AgentName::parse(agent.as_str()), Some(agent));
        }
        for approval in AgentApproval::ALL {
            assert_eq!(AgentApproval::parse(approval.as_str()), Some(approval));
        }
        assert_eq!(AgentName::parse("Claude"), None);
        assert_eq!(AgentApproval::parse("none"), None);
        let agent = StartedBy::Agent {
            agent: AgentName::Codex,
            approval: AgentApproval::WithoutApproval,
        };
        assert_eq!(agent.by(), "agent");
    }

    /// Package FU-GB: the one wording of who started the run, the words the results view, the
    /// run panel's row and `hbs export`'s note showed before it was made here, written by hand
    /// from ux 3 (「시작 · AI 에이전트」 and the AI operation approval axis), for each of the nine
    /// members this version reads and for a member it does not read, in both languages; and
    /// which of them warn. Catches: an approval in another word of the axis or its spelling, the
    /// agent's record spelling for its name, a swapped agent or approval, another separator, the
    /// other language's words, an unknown member dropped, read as a known value, shown without
    /// its text or with the agent's head, and the warning lost or put on another approval or on
    /// an unknown member.
    #[test]
    fn the_words_of_who_started_the_run_are_ux_3s_and_only_proceeding_without_approval_warns() {
        let names = [
            (AgentName::Claude, "Claude"),
            (AgentName::Codex, "Codex"),
            (AgentName::Copilot, "Copilot"),
        ];
        let approvals = [
            (AgentApproval::Asked, "Allowed", "허용됨", false),
            (
                AgentApproval::KindAllowed,
                "Always allowed (this conversation)",
                "늘 허용(이 대화)",
                false,
            ),
            (
                AgentApproval::WithoutApproval,
                "Proceeded without approval",
                "승인 없이 진행",
                true,
            ),
        ];
        for (agent, name) in names {
            for (approval, english, korean, warns) in approvals {
                let by = StartedBy::Agent { agent, approval };
                let english = format!("Started · AI agent · {name} · {english}");
                let korean = format!("시작 · AI 에이전트 · {name} · {korean}");
                assert_eq!(by.text_in(Language::English), english, "{by:?}");
                assert_eq!(by.text_in(Language::Korean), korean, "{by:?}");
                assert_eq!(by.warns(), warns, "{by:?}");
                let read = StartedByRecord::Read(by);
                assert_eq!(read.text_in(Language::English), english, "{by:?}");
                assert_eq!(read.text_in(Language::Korean), korean, "{by:?}");
                assert_eq!(read.warns(), warns, "{by:?}");
            }
        }
        // Opaque texts: a member's JSON text would hold wire keys, which a literal outside
        // `hbs_wire` may not (`tools/policy/wire-keys.txt`); `hbs_wire`'s tests read real ones.
        for text in ["{the member's text}", "{원문 · 그대로}"] {
            let by = StartedByRecord::Unrecognized(text.to_owned());
            assert_eq!(
                by.text_in(Language::English),
                format!("Started · Value unknown to this version {text}")
            );
            assert_eq!(
                by.text_in(Language::Korean),
                format!("시작 · 이 버전이 모르는 값 {text}")
            );
            assert!(!by.warns(), "{text}");
        }
    }
}
