//! Who started a run, when the control side said so (contract 59, section 8; ADR 0045): the
//! value of the optional `run.start` member `requested_by` and of the optional header member
//! `started_by` (record version 4, by the growing rule: a member is added, nothing changes).
//! The app gives it only for a run an AI operation started; a person's start and the command
//! line carry no member, and a record without it was not started by an AI operation of this app.
//!
//! The types and their spellings are real. The header member itself (`Header::started_by`)
//! is added by package R of the AIC-C plan: adding a field now would break the struct
//! expressions of `Header` in crates outside this contract package (`hbs_record.md`,
//! 「시작한 쪽」).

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
}

/// The header member as read: a value this version reads, or the member's JSON text kept as
/// it was when a spelling is unknown to this version (FB-2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartedByRecord {
    Read(StartedBy),
    Unrecognized(String),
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
}
