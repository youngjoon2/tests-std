//! The form of the hand references of contract 59 (`fixtures/s10/control/`,
//! `docs/interfaces/hbs_control_mcp.md` 9). These references are the contract's norm; the bytes
//! the server and the app write are tested against them by the implementation packages M, A and
//! P of the AIC-C plan. Here: the files are what the contract says they are, so a hand slip
//! (a line that is not a JSON-RPC message, a reply to no request, a tool list that is not the
//! table, a tool result whose text is not the app's result, a card line that says another thing
//! than the answer) fails before anyone builds on it.
//!
//! The server's bytes against these references are in `server` (package M), the app's end of
//! the channel against a guest in `host`.

mod host;
mod server;
mod support;

use hbs_record::started_by::{AgentApproval, AgentName, StartedBy};
use hbs_rpc::{Id, Message, MessageKind};
use hbs_wire::knowledge::mcp::names;
use hbs_wire::operate::{
    Approval, METHOD_HELLO, METHOD_REQUEST, METHOD_WITHDRAW, OPERATIONS, OutcomeKind, PIPE_HEX_LEN,
    PIPE_PREFIX, Refusal, SECRET_HEX_LEN, TICKET_VERSION, TOOL_COUNT,
};
use serde_json::{Map, Value};

// One literal path per reference, so the gate sees which files this test reads.
const OPERATE: [(&str, &str); 18] = [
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
        "bench-armed",
        include_str!("../../../fixtures/s10/control/bench-armed.operate"),
    ),
    (
        "without-approval",
        include_str!("../../../fixtures/s10/control/without-approval.operate"),
    ),
    (
        "kind-allowed",
        include_str!("../../../fixtures/s10/control/kind-allowed.operate"),
    ),
    (
        "turn-cancel",
        include_str!("../../../fixtures/s10/control/turn-cancel.operate"),
    ),
    (
        "withdrawn",
        include_str!("../../../fixtures/s10/control/withdrawn.operate"),
    ),
    (
        "busy",
        include_str!("../../../fixtures/s10/control/busy.operate"),
    ),
    (
        "channel-closed",
        include_str!("../../../fixtures/s10/control/channel-closed.operate"),
    ),
    (
        "new-project",
        include_str!("../../../fixtures/s10/control/new-project.operate"),
    ),
    (
        "import-proposal",
        include_str!("../../../fixtures/s10/control/import-proposal.operate"),
    ),
    (
        "ticket-refused",
        include_str!("../../../fixtures/s10/control/ticket-refused.operate"),
    ),
    (
        "ticket-unavailable",
        include_str!("../../../fixtures/s10/control/ticket-unavailable.operate"),
    ),
    (
        "protocol-unsupported",
        include_str!("../../../fixtures/s10/control/protocol-unsupported.operate"),
    ),
    (
        "hello-required",
        include_str!("../../../fixtures/s10/control/hello-required.operate"),
    ),
];
const TICKET: &str = include_str!("../../../fixtures/s10/control/ticket.json");
const AGENT_START: &str = include_str!("../../../fixtures/s10/control/agent-start.transcript");
const AGENT_STARTED: &str = include_str!("../../../fixtures/s10/control/agent-started.run.jsonl");
const ANSWERED: &str = include_str!("../../../fixtures/s9/operator/answered.run.jsonl");

/// The MCP notification by which the agent cancels one of its requests.
const CANCELLED: &str = "notifications/cancelled";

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

fn params(message: &Message) -> Value {
    json(message.field(names::PARAMS).map_or("null", |raw| raw.get()))
}

/// The JSON-RPC id a notification names in its params (`requestId`, `request`).
fn named_id(value: &Value) -> Id {
    match value {
        Value::String(text) => Id::String(text.clone()),
        Value::Number(number) => Id::Number(number.to_string()),
        other => panic!("not an id: {other}"),
    }
}

/// Every reference holds only JSON-RPC 2.0 lines in order: requests and notifications go
/// toward the app side, every reply answers one earlier unanswered request of its own channel,
/// ids are not reused, and every request is answered, but for an MCP request the agent
/// cancelled, which is never answered (6.5). A withdrawal names a pipe request the app has not
/// answered yet. Catches a reply line with a mistyped id, a reply on the wrong channel, a
/// request sent twice, a request left without its answer, a reply to a cancelled request and a
/// withdrawal of nothing.
#[test]
fn every_operate_reference_is_json_rpc_in_order() {
    for (case, text) in OPERATE {
        let mut open: Vec<(char, Id)> = Vec::new();
        let mut seen: Vec<(char, Id)> = Vec::new();
        let mut cancelled: Vec<Id> = Vec::new();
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
                MessageKind::Notification { method } => {
                    assert!(line.toward_app, "{case}:{number}: a notification back");
                    let named = |member: &str| named_id(&params(&line.message)[member]);
                    if line.channel == 'a' && method == CANCELLED {
                        let key = ('a', named("requestId"));
                        let at = open.iter().position(|request| *request == key);
                        let at = at.unwrap_or_else(|| panic!("{case}:{number}: cancels nothing"));
                        cancelled.push(open.remove(at).1);
                    }
                    if line.channel == 'p' && method == METHOD_WITHDRAW {
                        let key = ('p', named("request"));
                        assert!(open.contains(&key), "{case}:{number}: withdraws nothing");
                    }
                }
                MessageKind::Response { id, .. } => {
                    assert!(!line.toward_app, "{case}:{number}: a reply toward the app");
                    assert!(
                        line.channel != 'a' || !cancelled.contains(id),
                        "{case}:{number}: a reply to a cancelled request"
                    );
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

/// The text and the members of a tool result, when the reply is a result with one text.
fn tool_text(case: &str, line: &Line) -> Option<(String, Value)> {
    let raw = line.message.field(names::RESULT)?;
    let result = json(raw.get());
    let content = result[names::CONTENT].as_array()?;
    assert_eq!(content.len(), 1, "{case}:{}", line.number);
    let shown = content[0][names::TEXT]
        .as_str()
        .unwrap_or_else(|| panic!("{case}:{}: no text", line.number));
    Some((shown.to_owned(), result))
}

/// A tool result's text is the app's result to the pipe request that tool call became, byte for
/// byte, and the result is an error exactly when the outcome is not `performed` (6.5). A tool
/// call that became no pipe request is answered only by the server's own `channel_closed`, with
/// its reason in both languages. Catches a reference whose MCP text says another card, outcome
/// or fact than the pipe, an `isError` that disagrees, and a server-made result that is not the
/// contract's.
#[test]
fn a_tool_results_text_is_the_apps_result_as_sent() {
    let mut compared = 0;
    let mut closed = 0;
    for (case, text) in OPERATE {
        let mut calling: Option<Id> = None;
        let mut paired: Vec<(Id, Id)> = Vec::new();
        let mut answered: Vec<(Id, String)> = Vec::new();
        for line in lines(case, text) {
            let number = line.number;
            match (&line.message.kind, line.channel, line.toward_app) {
                (MessageKind::Request { id, method }, 'a', true) if method == names::TOOLS_CALL => {
                    calling = Some(id.clone());
                }
                (MessageKind::Request { id, method }, 'p', true) if method == METHOD_REQUEST => {
                    if let Some(call) = calling.take() {
                        paired.push((call, id.clone()));
                    }
                }
                (MessageKind::Response { id, .. }, 'p', false) => {
                    if let Some(raw) = line.message.field(names::RESULT) {
                        answered.push((id.clone(), raw.get().to_owned()));
                    }
                }
                (MessageKind::Response { id, .. }, 'a', false) => {
                    let Some((shown, result)) = tool_text(case, &line) else {
                        continue;
                    };
                    let pipe = paired.iter().find(|(call, _)| call == id).map(|(_, p)| p);
                    let error = result["isError"].as_bool();
                    match pipe {
                        Some(pipe) => {
                            let sent = answered
                                .iter()
                                .find(|(request, _)| request == pipe)
                                .map(|(_, raw)| raw.as_str())
                                .unwrap_or_else(|| panic!("{case}:{number}: no app result"));
                            assert_eq!(shown, sent, "{case}:{number}");
                            let outcome = json(&shown)["outcome"].as_str().map(str::to_owned);
                            let performed = outcome.as_deref() == Some("performed");
                            assert_eq!(error, Some(!performed), "{case}:{number}");
                            compared += 1;
                        }
                        None => {
                            let made: Map<String, Value> = serde_json::from_str(&shown)
                                .unwrap_or_else(|e| panic!("{case}:{number}: {e}"));
                            let members: Vec<&str> = made.keys().map(String::as_str).collect();
                            assert_eq!(members, ["outcome", "reason"], "{case}:{number}");
                            let outcome = made["outcome"].as_str();
                            assert_eq!(outcome, Some(OutcomeKind::ChannelClosed.as_str()));
                            let reason = &made["reason"];
                            assert_eq!(
                                reason["en"].as_str(),
                                Some("The operation channel of this conversation is closed")
                            );
                            assert_eq!(reason["ko"].as_str(), Some("이 대화의 조작 통로가 닫힘"));
                            assert_eq!(error, Some(true), "{case}:{number}");
                            closed += 1;
                        }
                    }
                }
                _ => {}
            }
        }
    }
    assert_eq!(compared, 23, "the tool results of the references");
    assert_eq!(closed, 1, "the server's own results of the references");
}

/// The approval word of a card line and the spelling it stands for (`ux.md` 3, 「AI 조작의
/// 낱말」: the "AI 조작 승인" axis).
const APPROVALS: [(&str, Approval); 3] = [
    ("허용됨", Approval::Asked),
    ("늘 허용(이 대화)", Approval::KindAllowed),
    ("승인 없이 진행", Approval::WithoutApproval),
];
/// The reason word of `거부됨(…)` and the `by` it stands for.
const REFUSALS: [(&str, Refusal); 5] = [
    ("사람", Refusal::Person),
    ("턴 취소", Refusal::TurnCancelled),
    ("진행 중인 턴 없음", Refusal::NoTurn),
    ("앞 조작이 끝나지 않음", Refusal::Busy),
    ("대화 닫힘", Refusal::ConversationClosed),
];
/// The states a card passes through before its end (the "AI 조작" axis), and whether the state
/// carries the approval.
const PASSING: [(&str, bool); 7] = [
    ("가용성 확인 중", false),
    ("허용 기다림", false),
    ("수행 중", true),
    ("무장 확인 기다림", true),
    ("벤치 실행 확인 기다림", true),
    ("실행 전 확인 기다림", true),
    ("마법사 기다림", true),
];

/// The end a card line names: the outcome it stands for and the reason word inside `(…)`.
fn end_of(state: &str) -> Option<(OutcomeKind, Option<&str>)> {
    let inner = |head: &str| {
        state
            .strip_prefix(head)
            .and_then(|rest| rest.strip_prefix('('))
            .and_then(|rest| rest.strip_suffix(')'))
    };
    match state {
        "수행함" => Some((OutcomeKind::Performed, None)),
        "철회됨" => Some((OutcomeKind::Withdrawn, None)),
        _ => [
            ("수행하지 못함", OutcomeKind::CouldNotPerform),
            ("쓸 수 없음", OutcomeKind::Unavailable),
            ("거부됨", OutcomeKind::Refused),
        ]
        .into_iter()
        .find_map(|(head, kind)| inner(head).map(|reason| (kind, Some(reason)))),
    }
}

/// One card's line that ends it, waiting for the app's answer to say the same.
struct Ending {
    number: usize,
    card: u64,
    kind: OutcomeKind,
    reason: Option<String>,
    approval: Option<Approval>,
}

/// The answer after an ending card line says that card, that outcome, that reason (its Korean)
/// and that approval.
fn check_answer(case: &str, ending: &Ending, answer: &Value) {
    let at = format!("{case}:{}", ending.number);
    assert_eq!(answer["card"].as_u64(), Some(ending.card), "{at}");
    assert_eq!(
        answer["outcome"].as_str(),
        Some(ending.kind.as_str()),
        "{at}"
    );
    match ending.kind {
        OutcomeKind::Unavailable | OutcomeKind::CouldNotPerform => {
            let ko = answer["reason"]["ko"].as_str();
            assert_eq!(ko, ending.reason.as_deref(), "{at}");
        }
        OutcomeKind::Refused => {
            let by = REFUSALS
                .iter()
                .find(|(word, _)| Some(*word) == ending.reason.as_deref())
                .map(|(_, by)| by.as_str());
            assert!(by.is_some(), "{at}: not a refusal word");
            assert_eq!(answer["by"].as_str(), by, "{at}");
        }
        _ => {}
    }
    if matches!(
        ending.kind,
        OutcomeKind::Performed | OutcomeKind::CouldNotPerform
    ) {
        let approval = ending.approval.unwrap_or(Approval::None);
        assert_eq!(answer["approval"].as_str(), Some(approval.as_str()), "{at}");
    } else {
        assert!(
            ending.approval.is_none(),
            "{at}: an approval on {:?}",
            ending.kind
        );
    }
}

/// Every `! card` line reads one way (9, F2 of the AIC-C review): `! card <n> <state>` and, for
/// a state that carries it, ` · <approval>`; the states are the "AI 조작" axis, the approval
/// the "AI 조작 승인" axis. A card is numbered in the order it first shows, starts at
/// `가용성 확인 중` or ends at once (a refusal before any check), keeps its approval once it
/// has one, shows nothing after its end, and its end is followed by the app's answer for that
/// card saying the same outcome, reason and approval. Catches a card line with a word outside
/// the axes, an approval on a state that has none, a card that skips its check, a card line
/// after its end, and a card line that disagrees with the pipe.
#[test]
fn every_card_line_reads_one_way_and_says_what_the_app_answers() {
    let mut ended_cards = 0;
    for (case, text) in OPERATE {
        let mut cards: Vec<(u64, bool, Option<Approval>)> = Vec::new();
        let mut waiting: Option<Ending> = None;
        for (index, line) in text.split_terminator('\n').enumerate() {
            let number = index + 1;
            if let Some(answer) = line.strip_prefix("p< ") {
                let message = Message::parse(answer.as_bytes())
                    .unwrap_or_else(|e| panic!("{case}:{number}: {e:?}"));
                if let (Some(ending), Some(raw)) = (waiting.take(), message.field(names::RESULT)) {
                    check_answer(case, &ending, &json(raw.get()));
                    ended_cards += 1;
                }
                continue;
            }
            let Some(rest) = line.strip_prefix("! card ") else {
                continue;
            };
            assert!(
                waiting.is_none(),
                "{case}:{number}: a card line before the answer"
            );
            let (card, said) = rest
                .split_once(' ')
                .unwrap_or_else(|| panic!("{case}:{number}: {line}"));
            let card: u64 = card
                .parse()
                .unwrap_or_else(|_| panic!("{case}:{number}: card number {card}"));
            let (state, approval) = match said.split_once(" · ") {
                Some((state, word)) => {
                    let approval = APPROVALS.iter().find(|(w, _)| *w == word);
                    let approval = approval
                        .unwrap_or_else(|| panic!("{case}:{number}: approval {word}"))
                        .1;
                    (state, Some(approval))
                }
                None => (said, None),
            };
            let known = cards.iter().position(|(n, _, _)| *n == card);
            let at = match known {
                Some(at) => at,
                None => {
                    let next = u64::try_from(cards.len() + 1).ok();
                    assert_eq!(Some(card), next, "{case}:{number}: numbering");
                    cards.push((card, false, None));
                    let first_is_check = state == PASSING[0].0;
                    assert!(
                        first_is_check || end_of(state).is_some(),
                        "{case}:{number}: a card starts at {state}"
                    );
                    cards.len() - 1
                }
            };
            let (_, ended, kept) = &mut cards[at];
            assert!(!*ended, "{case}:{number}: a card line after the card's end");
            if kept.is_some() {
                assert_eq!(approval, *kept, "{case}:{number}: the approval changed");
            }
            if approval.is_some() {
                *kept = approval;
            }
            if let Some((_, carries)) = PASSING.iter().find(|(word, _)| *word == state) {
                assert!(
                    *carries || approval.is_none(),
                    "{case}:{number}: an approval on {state}"
                );
                continue;
            }
            let (kind, reason) =
                end_of(state).unwrap_or_else(|| panic!("{case}:{number}: state {state}"));
            *ended = true;
            waiting = Some(Ending {
                number,
                card,
                kind,
                reason: reason.map(str::to_owned),
                approval,
            });
        }
        assert!(
            waiting.is_none(),
            "{case}: a card's end without the app's answer"
        );
        assert!(
            cards.iter().all(|(_, ended, _)| *ended),
            "{case}: a card that never ends"
        );
    }
    assert_eq!(ended_cards, 27, "the cards of the references");
}

fn hex(text: &str, digits: usize) -> bool {
    text.len() == digits
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The ticket holds, in order, the version, the pipe name and the secret of their forms (6.2),
/// and every greeting of the references carries that secret but the one of `ticket-refused`.
/// Two references have no greeting: the server that never reached a pipe and the client that
/// asked first. Catches a ticket of another version, a pipe name outside the prefix, an
/// upper-case or short secret, a reference greeting with a secret the ticket does not hold, and
/// a reference that lost its greeting.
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
    let mut without = Vec::new();
    for (case, text) in OPERATE {
        let first = lines(case, text)
            .into_iter()
            .find(|line| line.channel == 'p' && line.toward_app);
        let greeting = first.filter(|line| {
            matches!(&line.message.kind, MessageKind::Request { method, .. } if method == METHOD_HELLO)
        });
        let Some(greeting) = greeting else {
            without.push(case);
            continue;
        };
        let params = params(&greeting.message);
        let sent = params["secret"].as_str().unwrap_or_default();
        assert!(hex(sent, SECRET_HEX_LEN), "{case}");
        assert_eq!(sent == secret, case != "ticket-refused", "{case}");
    }
    assert_eq!(without, ["ticket-unavailable", "hello-required"]);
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
