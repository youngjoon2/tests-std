//! The codecs of the AI operation channel (contract 59, `hbs_control_mcp.md` 6 and 7; package
//! AIC-W) held against the hand references of `fixtures/s10/control/`: the ticket, every pipe
//! line both ways, the MCP tool list, calls and results, the facts of the performed operations,
//! and the line bound. The references are the norm (TS-16): no byte here was written by the
//! codec under test.

mod bound;
mod channel;
mod facts;
mod ticket;
mod tools;

// One literal path per reference, so the gate sees which files these tests read.
pub(crate) const OPERATE: [(&str, &str); 18] = [
    (
        "look",
        include_str!("../../../../fixtures/s10/control/look.operate"),
    ),
    (
        "allowed-simulation",
        include_str!("../../../../fixtures/s10/control/allowed-simulation.operate"),
    ),
    (
        "refused",
        include_str!("../../../../fixtures/s10/control/refused.operate"),
    ),
    (
        "unavailable",
        include_str!("../../../../fixtures/s10/control/unavailable.operate"),
    ),
    (
        "bench-arming",
        include_str!("../../../../fixtures/s10/control/bench-arming.operate"),
    ),
    (
        "bench-armed",
        include_str!("../../../../fixtures/s10/control/bench-armed.operate"),
    ),
    (
        "without-approval",
        include_str!("../../../../fixtures/s10/control/without-approval.operate"),
    ),
    (
        "kind-allowed",
        include_str!("../../../../fixtures/s10/control/kind-allowed.operate"),
    ),
    (
        "turn-cancel",
        include_str!("../../../../fixtures/s10/control/turn-cancel.operate"),
    ),
    (
        "withdrawn",
        include_str!("../../../../fixtures/s10/control/withdrawn.operate"),
    ),
    (
        "busy",
        include_str!("../../../../fixtures/s10/control/busy.operate"),
    ),
    (
        "channel-closed",
        include_str!("../../../../fixtures/s10/control/channel-closed.operate"),
    ),
    (
        "new-project",
        include_str!("../../../../fixtures/s10/control/new-project.operate"),
    ),
    (
        "import-proposal",
        include_str!("../../../../fixtures/s10/control/import-proposal.operate"),
    ),
    (
        "ticket-refused",
        include_str!("../../../../fixtures/s10/control/ticket-refused.operate"),
    ),
    (
        "ticket-unavailable",
        include_str!("../../../../fixtures/s10/control/ticket-unavailable.operate"),
    ),
    (
        "protocol-unsupported",
        include_str!("../../../../fixtures/s10/control/protocol-unsupported.operate"),
    ),
    (
        "hello-required",
        include_str!("../../../../fixtures/s10/control/hello-required.operate"),
    ),
];

pub(crate) const TICKET: &[u8] = include_bytes!("../../../../fixtures/s10/control/ticket.json");

/// One message line of a reference: `a>`, `a<`, `p>` or `p<`, and the line after its head.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    pub(crate) case: &'static str,
    pub(crate) number: usize,
    pub(crate) head: &'static str,
    pub(crate) body: &'static str,
}

/// The message lines of every reference, in order. `!` and `#` lines are not messages.
pub(crate) fn all_lines() -> Vec<Line> {
    OPERATE
        .iter()
        .flat_map(|(case, _)| case_lines(case))
        .collect()
}

/// The message lines of one reference.
pub(crate) fn case_lines(case: &'static str) -> Vec<Line> {
    let text = OPERATE
        .iter()
        .find(|(name, _)| *name == case)
        .map(|(_, text)| *text)
        .unwrap_or_else(|| panic!("no reference {case}"));
    let mut lines = Vec::new();
    for (index, line) in text.split_terminator('\n').enumerate().skip(1) {
        if line.starts_with("! ") || line.starts_with("# ") {
            continue;
        }
        let head = &line[..2];
        assert!(
            matches!(head, "a>" | "a<" | "p>" | "p<") && line.as_bytes()[2] == b' ',
            "{case}:{}: {line}",
            index + 1
        );
        lines.push(Line {
            case,
            number: index + 1,
            head,
            body: &line[3..],
        });
    }
    lines
}

/// The lines of `head` (`p<`, …) of one reference.
pub(crate) fn heads(case: &'static str, head: &str) -> Vec<&'static str> {
    case_lines(case)
        .into_iter()
        .filter(|line| line.head == head)
        .map(|line| line.body)
        .collect()
}

/// The text of a JSON-RPC member of a hand reference line, as written (`result`, `params`):
/// what follows `,"<member>":` up to the line's closing brace.
pub(crate) fn member_text<'a>(body: &'a str, member: &str) -> &'a str {
    let key = format!(",\"{member}\":");
    let (_, rest) = body
        .split_once(&key)
        .unwrap_or_else(|| panic!("no member {member}: {body}"));
    rest.strip_suffix('}')
        .unwrap_or_else(|| panic!("no closing brace: {body}"))
}
