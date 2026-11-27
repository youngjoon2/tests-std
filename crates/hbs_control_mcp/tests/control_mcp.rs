//! The form of the hand references of contract 59 (`fixtures/s10/control/`,
//! `docs/interfaces/hbs_control_mcp.md` 9). These references are the contract's norm; the bytes
//! the server and the app write are tested against them by the implementation packages M and P
//! of the AIC-C plan. Here: the files are what the contract says they are, so a hand slip
//! (a line that is not a JSON-RPC message, a reply to no request, a tool list that is not the
//! table, a tool result whose text is not the app's result) fails before anyone builds on it.

use hbs_record::started_by::{AgentApproval, AgentName, StartedBy};
use hbs_rpc::{Id, Message, MessageKind};
use hbs_wire::knowledge::mcp::names;
use hbs_wire::operate::{
    OPERATIONS, PIPE_HEX_LEN, PIPE_PREFIX, SECRET_HEX_LEN, TICKET_VERSION, TOOL_COUNT,
};
use serde_json::{Map, Value};

const OPERATE: [(&str, &str); 8] = [
    (
        "look",
        include_str!("../../../fixtures/s10/control/look.operate"),
    ),
    (
        "allowed-simulation",
        include_str!("../../../fixtures/s10/control/allowed-simulation.operate"),
    ),
    (
        "refused",
        include_str!("../../../fixtures/s10/control/refused.operate"),
    ),
    (
        "unavailable",
        include_str!("../../../fixtures/s10/control/unavailable.operate"),
    ),
    (
        "bench-arming",
        include_str!("../../../fixtures/s10/control/bench-arming.operate"),
    ),
    (
        "without-approval",
        include_str!("../../../fixtures/s10/control/without-approval.operate"),
    ),
    (
        "turn-cancel",
        include_str!("../../../fixtures/s10/control/turn-cancel.operate"),
    ),
    (
        "ticket-refused",
        include_str!("../../../fixtures/s10/control/ticket-refused.operate"),
    ),
];
const TICKET: &str = include_str!("../../../fixtures/s10/control/ticket.json");
const AGENT_START: &str = include_str!("../../../fixtures/s10/control/agent-start.transcript");
const AGENT_STARTED: &str = include_str!("../../../fixtures/s10/control/agent-started.run.jsonl");
const ANSWERED: &str = include_str!("../../../fixtures/s9/operator/answered.run.jsonl");

/// One message line of an `hbs-operate 1` reference: its channel (`a` MCP, `p` the pipe), its
/// direction (`>` toward the app side, `<` back) and the message.
struct Line {
    number: usize,
    channel: char,
    toward_app: bool,
    message: Message,
}

/// The message lines of a reference, after checking the form of every line (9: the format
/// line, LF without CR, the five line heads).
fn lines(case: &str, text: &str) -> Vec<Line> {
    assert!(text.ends_with('\n'), "{case}: the last line ends with LF");
    assert!(!text.contains('\r'), "{case}: no CR");
    let mut all = text.split_terminator('\n');
    let head = all.next().unwrap_or_default();
    assert!(
        head.starts_with("hbs-operate 1 "),
        "{case}: format line {head}"
    );
    let mut messages = Vec::new();
    for (index, line) in all.enumerate() {
        let number = index + 2;
        if line.starts_with("! ") || line.starts_with("# ") {
            continue;
        }
        let (channel, toward_app) = match line.get(..3) {
            Some("a> ") => ('a', true),
            Some("a< ") => ('a', false),
            Some("p> ") => ('p', true),
            Some("p< ") => ('p', false),
            _ => panic!("{case}:{number}: unknown line head: {line}"),
        };
        let message = Message::parse(&line.as_bytes()[3..])
            .unwrap_or_else(|error| panic!("{case}:{number}: not a JSON-RPC message: {error:?}"));
        messages.push(Line {
            number,
            channel,
            toward_app,
            message,
        });
    }
    messages
}

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|error| panic!("not JSON: {error}: {text}"))
}

/// Every reference holds only JSON-RPC 2.0 lines in order: requests and notifications go
/// toward the app side, every reply answers one earlier unanswered request of its own channel,
/// ids are not reused, and every request is answered. Catches a reply line with a mistyped id,
/// a reply on the wrong channel, a request sent twice and a request left without its answer.
#[test]
fn every_operate_reference_is_json_rpc_in_order() {
    for (case, text) in OPERATE {
        let mut open: Vec<(char, Id)> = Vec::new();
        let mut seen: Vec<(char, Id)> = Vec::new();
        for line in lines(case, text) {
            let number = line.number;
            match &line.message.kind {
                MessageKind::Request { id, .. } => {
                    assert!(
                        line.toward_app,
                        "{case}:{number}: a request toward the agent"
                    );
                    let key = (line.channel, id.clone());
                    assert!(!seen.contains(&key), "{case}:{number}: id used twice");
                    seen.push(key.clone());
                    open.push(key);
                }
                MessageKind::Notification { .. } => {
                    assert!(line.toward_app, "{case}:{number}: a notification back");
                }
                MessageKind::Response { id, .. } => {
                    assert!(!line.toward_app, "{case}:{number}: a reply toward the app");
                    let key = (line.channel, id.clone());
                    let at = open
                        .iter()
                        .position(|request| *request == key)
                        .unwrap_or_else(|| panic!("{case}:{number}: a reply to no open request"));
                    open.remove(at);
                }
            }
        }
        assert!(
            open.is_empty(),
            "{case}: requests left unanswered: {open:?}"
        );
    }
}

/// The tool list of `look.operate` is the operation table of `hbs_wire::operate` in its order,
/// with its descriptions, and every input schema refuses members it does not name (6.5).
/// Catches a tool missing from the list or the table, two tools swapped, a description that
/// differs between the hand reference and the code, and a schema that takes any member.
#[test]
fn the_tools_listed_are_the_operation_table_in_its_order() {
    let all = lines("look", OPERATE[0].1);
    let asked = all
        .iter()
        .find_map(|line| match &line.message.kind {
            MessageKind::Request { id, method } if method == names::TOOLS_LIST => Some(id.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("look: no tool list request"));
    let reply = all
        .iter()
        .find(|line| matches!(&line.message.kind, MessageKind::Response { id, .. } if *id == asked))
        .unwrap_or_else(|| panic!("look: no tool list reply"));
    let result = json(
        reply
            .message
            .field(names::RESULT)
            .map_or("null", |raw| raw.get()),
    );
    let tools = result[names::TOOLS]
        .as_array()
        .unwrap_or_else(|| panic!("look: tools is not an array"));
    assert_eq!(tools.len(), TOOL_COUNT);
    assert_eq!(OPERATIONS.len(), TOOL_COUNT);
    for (tool, spec) in tools.iter().zip(OPERATIONS.iter()) {
        assert_eq!(tool[names::NAME].as_str(), Some(spec.name));
        let described = tool["description"].as_str();
        assert_eq!(described, Some(spec.description), "{}", spec.name);
        let schema = &tool["inputSchema"];
        assert_eq!(schema["type"].as_str(), Some("object"), "{}", spec.name);
        let closed = schema["additionalProperties"].as_bool();
        assert_eq!(closed, Some(false), "{}", spec.name);
        assert!(schema["properties"].is_object(), "{}", spec.name);
    }
}

/// A tool result's text is the app's result as the app sent it, byte for byte, and the result
/// is an error exactly when the outcome is not `performed` (6.5). Catches a reference whose MCP
/// text says another card, outcome or fact than the pipe, and an `isError` that disagrees.
#[test]
fn a_tool_results_text_is_the_apps_result_as_sent() {
    let mut compared = 0;
    for (case, text) in OPERATE {
        let mut last_app_result: Option<String> = None;
        for line in lines(case, text) {
            let number = line.number;
            match (line.channel, line.toward_app) {
                ('a', true) => last_app_result = None,
                ('p', false) => {
                    last_app_result = line
                        .message
                        .field(names::RESULT)
                        .map(|raw| raw.get().to_owned());
                }
                ('a', false) => {
                    let Some(raw) = line.message.field(names::RESULT) else {
                        continue;
                    };
                    let result = json(raw.get());
                    let Some(content) = result[names::CONTENT].as_array() else {
                        continue;
                    };
                    assert_eq!(content.len(), 1, "{case}:{number}");
                    let shown = content[0][names::TEXT]
                        .as_str()
                        .unwrap_or_else(|| panic!("{case}:{number}: no text"));
                    let sent = last_app_result
                        .take()
                        .unwrap_or_else(|| panic!("{case}:{number}: no app result"));
                    assert_eq!(shown, sent, "{case}:{number}");
                    let performed = json(shown)["outcome"].as_str() == Some("performed");
                    let error = result["isError"].as_bool();
                    assert_eq!(error, Some(!performed), "{case}:{number}");
                    compared += 1;
                }
                _ => {}
            }
        }
    }
    assert_eq!(compared, 10, "the tool results of the references");
}

fn hex(text: &str, digits: usize) -> bool {
    text.len() == digits
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The ticket holds, in order, the version, the pipe name and the secret of their forms (6.2),
/// and every greeting of the references but `ticket-refused` carries that secret. Catches a
/// ticket of another version, a pipe name outside the prefix, an upper-case or short secret, and
/// a reference greeting with a secret the ticket does not hold.
#[test]
fn the_ticket_is_a_version_a_pipe_name_and_a_secret() {
    let ticket: Map<String, Value> =
        serde_json::from_str(TICKET).unwrap_or_else(|error| panic!("ticket: {error}"));
    let values: Vec<&Value> = ticket.values().collect();
    assert_eq!(values.len(), 3);
    assert_eq!(values[0].as_u64(), Some(u64::from(TICKET_VERSION)));
    let pipe = values[1].as_str().unwrap_or_default();
    let random = pipe
        .strip_prefix(PIPE_PREFIX)
        .unwrap_or_else(|| panic!("pipe name {pipe}"));
    assert!(hex(random, PIPE_HEX_LEN), "{pipe}");
    let secret = values[2].as_str().unwrap_or_default();
    assert!(hex(secret, SECRET_HEX_LEN), "{secret}");
    for (case, text) in OPERATE {
        let greeting = lines(case, text)
            .into_iter()
            .find(|line| line.channel == 'p' && line.toward_app)
            .unwrap_or_else(|| panic!("{case}: no greeting"));
        let params = json(
            greeting
                .message
                .field(names::PARAMS)
                .map_or("null", |raw| raw.get()),
        );
        let sent = params["secret"].as_str().unwrap_or_default();
        assert!(hex(sent, SECRET_HEX_LEN), "{case}");
        assert_eq!(sent == secret, case != "ticket-refused", "{case}");
    }
}

/// The record of an AI-started run is the answered record of FX-ASK2 with one header member
/// more, the last member of the engine transcript's start carries the same value under its own
/// name, and that value is spelled as `hbs_record::started_by` reads it (8). Catches a body line
/// that drifted from its source, a header member changed besides the one added, and a start and
/// a record that say different things.
#[test]
fn the_agent_started_record_and_start_carry_one_started_by() {
    let source: Vec<&str> = ANSWERED.split_terminator('\n').collect();
    let record: Vec<&str> = AGENT_STARTED.split_terminator('\n').collect();
    assert_eq!(source.len(), record.len());
    assert_eq!(source[1..], record[1..]);
    let before: Map<String, Value> = serde_json::from_str(source[0]).unwrap_or_default();
    let after: Map<String, Value> = serde_json::from_str(record[0]).unwrap_or_default();
    assert_eq!(after.len(), before.len() + 1);
    for (key, value) in &before {
        assert_eq!(after.get(key), Some(value), "{key}");
    }
    let added: Vec<(&String, &Value)> = after
        .iter()
        .filter(|(key, _)| !before.contains_key(*key))
        .collect();
    assert_eq!(added.len(), 1);
    let (header_member, member) = added[0];
    let expected = StartedBy::Agent {
        agent: AgentName::Claude,
        approval: AgentApproval::Asked,
    };
    assert_eq!(member["by"].as_str(), Some(expected.by()));
    let agent = member["agent"].as_str().and_then(AgentName::parse);
    assert_eq!(agent, Some(AgentName::Claude));
    let approval = member["approval"].as_str().and_then(AgentApproval::parse);
    assert_eq!(approval, Some(AgentApproval::Asked));

    let mut transcript = AGENT_START.split_terminator('\n');
    let head = transcript.next().unwrap_or_default();
    assert!(head.starts_with("hbs-transcript 1 control"), "{head}");
    let start = transcript
        .filter_map(|line| line.strip_prefix("> "))
        .map(|line| Message::parse(line.as_bytes()).unwrap_or_else(|e| panic!("{e:?}: {line}")))
        .find(|message| {
            matches!(&message.kind, MessageKind::Request { method, .. }
                if method == hbs_wire::control::Method::Start.as_str())
        })
        .unwrap_or_else(|| panic!("no start"));
    let params: Map<String, Value> =
        serde_json::from_str(start.field(names::PARAMS).map_or("{}", |raw| raw.get()))
            .unwrap_or_default();
    let (start_member, last) = params
        .iter()
        .next_back()
        .unwrap_or_else(|| panic!("empty start"));
    assert_ne!(start_member, header_member, "two members, two names");
    assert_eq!(last, member);
}
