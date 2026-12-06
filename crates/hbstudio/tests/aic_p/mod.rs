//! Package AIC-P (contract 59; `plan.md` AIC-P): the AI operations go the person's way. Each
//! test opens the app windowless, a conversation of the agent Claude whose operation channel is
//! the app's real pipe, and the real operation server `hbs_control_mcp.exe` on that pipe, the
//! test playing the agent on the server's stdin and stdout (the MCP lines of the hand references
//! in `fixtures/s10/control/`). No agent program runs: the conversation's turn is the model's
//! (`Assist::begin_prompt`). The engine is the installed one or the replay peer with a hand
//! transcript; nothing opens a device. The lines a test writes itself (a reference's line
//! renumbered, a call of a scratch path) are hand lines of `lines.txt`, and the replay scripts are
//! the hand `*.script` files of this folder.
//!
//! - `look`: `look.operate` (ACC-7.9), the facts of the screen's snapshots.
//! - `paths`: `unavailable.operate` and 4.4 (ACC-7.15): the command's reason, the paths into the
//!   conversation folders (a link too), a folder never opened, paths outside the project, an
//!   export over a file.
//! - `runs`: `allowed-simulation.operate`, `without-approval.operate` (ACC-7.10, 7.12): the run
//!   panel's start with who started it, get_run's started_by, the first stop, a person's start
//!   meanwhile, the pre-run confirmation of an accepted energizing line.
//! - `cards`: `refused.operate`, `kind-allowed.operate`, `turn-cancel.operate`,
//!   `withdrawn.operate`, `channel-closed.operate` (ACC-7.10, 7.13): the person's answers through
//!   the conversation panel, the allowed list, the turn, the agent's cancel, the close.
//! - `bench`: `bench-arming.operate`, `bench-armed.operate` (ACC-7.11, 7.13): the arming dialog
//!   and the bench run confirmation, every time, and the turn's cancel closing it.
//! - `same`: criterion 8, the operations' reasons and screens are the commands'; ACC-7.16's
//!   discovery count.
//! - `wizard`: `new-project.operate` (ACC-7.16): the wizard opened at its first step.

pub(crate) mod bench;
mod cards;
mod look;
mod paths;
pub(crate) mod runs;
mod same;
mod wizard;

use crate::support::{AppHarness, ScratchApp};
use gpui::{Entity, TestAppContext};
use hbs_assist::operate::{CardState, Channel, ChannelState, Link, Outcome};
use hbs_assist::{Agent, AgentInputs, Assist, AssistEvent, CodexPaths};
use hbs_testkit::{Limits, Started};
use hbs_workspace::{NavTarget, Target};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const LIMITS: Limits = Limits {
    case: Duration::from_secs(90),
    reap: Duration::from_secs(20),
};

/// The test that welcome.hbt is: one test that only waits.
pub const WELCOME: &[u8] = b"test Power on\n  step Wait\n    wait 1 ms\n";

/// A hand reference of `fixtures/s10/control/`.
pub fn reference(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/s10/control")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The lines of `text` that start with `prefix` (`a> `, `a< `, `p< `), without it.
pub fn lines<'a>(text: &'a str, prefix: &str) -> Vec<&'a str> {
    text.lines()
        .filter_map(|line| line.strip_prefix(prefix))
        .collect()
}

/// The agent's tool calls of a reference, in order: its `a> ` lines after the handshake (the
/// two of every reference but `look.operate`).
pub fn tool_calls(text: &str) -> Vec<&str> {
    lines(text, "a> ").into_iter().skip(2).collect()
}

/// The server's answers to the agent's tool calls of a reference, in order: its `a< ` lines
/// after the handshake's answer.
pub fn tool_results(text: &str) -> Vec<&str> {
    lines(text, "a< ").into_iter().skip(1).collect()
}

/// The hand line `name` of `lines.txt`, its `@KEY@` values put in from `values` (each one
/// escaped as a JSON string's content).
pub fn hand(name: &str, values: &[(&str, &str)]) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/aic_p/lines.txt");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut line = text
        .lines()
        .skip(1)
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
        .unwrap_or_else(|| panic!("no hand line {name}"))
        .to_owned();
    for (key, value) in values {
        line = line.replace(&format!("@{key}@"), &value.replace('\\', "\\\\"));
    }
    assert!(!line.contains('@'), "a value left out of {name}: {line}");
    line
}

/// A hand replay script of this folder.
pub fn script(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/aic_p")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A line with every digest (a run of 64 hex digits) written `*`: the bytes of the scratch
/// files are not the hand transcripts'.
pub fn without_digests(line: &str) -> String {
    let mut out = String::new();
    let mut run = String::new();
    for c in line.chars() {
        if c.is_ascii_hexdigit() {
            run.push(c);
            continue;
        }
        out.push_str(if run.len() == 64 { "*" } else { &run });
        run.clear();
        out.push(c);
    }
    out.push_str(if run.len() == 64 { "*" } else { &run });
    out
}

/// Whether `actual` is `expected` where every `"*"` of `expected` stands for one JSON string, or
/// for one escaped JSON string inside a tool result's text (`\"*\"`).
pub fn masked_eq(expected: &str, actual: &str) -> bool {
    fn strip<'a>(rest: &'a str, quote: &str) -> Option<&'a str> {
        let inside = rest.strip_prefix(quote)?;
        let mut escaped = false;
        let mut at = 0;
        let bytes = inside.as_bytes();
        while at < bytes.len() {
            if inside[at..].starts_with(quote) && !escaped {
                return Some(&inside[at + quote.len()..]);
            }
            escaped = !escaped && bytes[at] == b'\\' && quote == "\"";
            at += 1;
        }
        None
    }
    let (quote, mask) = if expected.contains("\\\"*\\\"") {
        ("\\\"", "\\\"*\\\"")
    } else {
        ("\"", "\"*\"")
    };
    let mut parts = expected.split(mask);
    let Some(first) = parts.next() else {
        return actual.is_empty();
    };
    let Some(mut rest) = actual.strip_prefix(first) else {
        return false;
    };
    for part in parts {
        let Some(after) = strip(rest, quote).and_then(|r| r.strip_prefix(part)) else {
            return false;
        };
        rest = after;
    }
    rest.is_empty()
}

/// The server's next line to the agent, without its line end.
async fn next_line(server: &mut Option<Started>) -> String {
    let line = crate::support::pipe::read(server, Started::read_line).await;
    let line = String::from_utf8(line).unwrap();
    line.trim_end_matches(['\n', '\r']).to_owned()
}

/// One app with its conversation's channel and the real operation server.
pub struct Operated {
    pub h: AppHarness,
    pub scratch: ScratchApp,
    pub model: Entity<Assist>,
    server: Option<Started>,
    pub project: PathBuf,
    /// The installed engine program (the replay peer when a script was given).
    pub engine: PathBuf,
}

/// The app over a scratch project `example` (welcome.hbt and the DUT profile `board`, the
/// simulation target), with settings `settings`, the engine replaced by the replay peer with
/// `script` when one is given, and the conversation's operation channel greeted by the server.
pub async fn operated(
    cx: &mut TestAppContext,
    name: &str,
    settings: &[u8],
    script: Option<&str>,
) -> Operated {
    operated_with(cx, name, settings, script, &[], None).await
}

/// [`operated`] with the files `extra` (a project path and its bytes) written into the project
/// before the app opens it, and the pack trust store `trust` (`trust.json` of the install's
/// trust root) when one is given.
pub async fn operated_with(
    cx: &mut TestAppContext,
    name: &str,
    settings: &[u8],
    script: Option<&str>,
    extra: &[(&str, &[u8])],
    trust: Option<&[u8]>,
) -> Operated {
    operated_as(
        cx,
        Setup {
            name,
            settings,
            script,
            extra,
            trust,
            open: true,
            packs: true,
        },
    )
    .await
}

/// What an [`Operated`] app is made of (package AIC-F): [`operated_with`]'s values, whether the
/// app opens the project (and chooses the DUT profile `board`, the simulation target and the tab
/// of welcome.hbt) or no folder, and whether the install has its pack places (without them the
/// app has no analysis, as an install without packs).
pub struct Setup<'a> {
    pub name: &'a str,
    pub settings: &'a [u8],
    pub script: Option<&'a str>,
    pub extra: &'a [(&'a str, &'a [u8])],
    pub trust: Option<&'a [u8]>,
    pub open: bool,
    pub packs: bool,
}

/// The app of `setup`, its conversation's operation channel greeted by the server.
pub async fn operated_as(cx: &mut TestAppContext, setup: Setup<'_>) -> Operated {
    operated_in(cx, setup, None).await
}

/// A project above the folder an [`Operated`] app opens (judgment J84): its project file and
/// files beside it (paths from the project's folder and their bytes).
pub struct Above<'a> {
    pub project_file: &'a [u8],
    pub files: &'a [(&'a str, &'a [u8])],
}

/// [`operated_as`] whose opened folder (`Operated::project`, with the files of `setup`) is the
/// folder `sub` of a project folder `example` that holds `above`'s project file and files.
pub async fn operated_below(
    cx: &mut TestAppContext,
    setup: Setup<'_>,
    above: Above<'_>,
) -> Operated {
    operated_in(cx, setup, Some(above)).await
}

async fn operated_in(
    cx: &mut TestAppContext,
    setup: Setup<'_>,
    above: Option<Above<'_>>,
) -> Operated {
    let Setup {
        name,
        settings,
        script,
        extra,
        trust,
        open,
        packs,
    } = setup;
    let scratch = ScratchApp::new(name);
    scratch.write(&scratch.settings_file(), settings);
    let mut inputs = crate::support::engine::operation_install(&scratch, script);
    let engine = inputs.engine().unwrap().path().to_owned();
    if !packs {
        inputs = scratch
            .inputs()
            .with_engine(inputs.engine().unwrap().clone());
    }
    let top = scratch.root().join("example");
    let project = match &above {
        Some(above) => {
            scratch.write(&top.join("hbstudio.toml"), above.project_file);
            for (relative, bytes) in above.files {
                let mut path = top.clone();
                path.extend(relative.split('/'));
                scratch.write(&path, bytes);
            }
            top.join("sub")
        }
        None => top,
    };
    scratch.write(&project.join("welcome.hbt"), WELCOME);
    let profile = hbs_workspace::fixtures::example_project().join("duts");
    let dut = fs::read_to_string(profile.join("ecu_a.dut.toml")).unwrap();
    let dut = dut
        .replace("name = \"ecu_a\"", "name = \"board\"")
        .replace("sim = \"ecu_a.sim.toml\"", "sim = \"board.sim.toml\"")
        .replace("[image]\napp = \"../build/ecu_a/app.elf\"\n", "");
    scratch.write(&project.join("board.dut.toml"), dut.as_bytes());
    scratch.write(
        &project.join("board.sim.toml"),
        &fs::read(profile.join("ecu_a.sim.toml")).unwrap(),
    );
    if let Some(trust) = trust {
        scratch.write(&scratch.root().join("station").join("trust.json"), trust);
    }
    for (relative, bytes) in extra {
        let mut path = project.clone();
        path.extend(relative.split('/'));
        scratch.write(&path, bytes);
    }
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    if open {
        h.update(|a, cx| a.open_folder(&project, cx)).unwrap();
        h.settle();
        let welcome = project.join("welcome.hbt");
        let board = project.join("board.dut.toml");
        h.update(|a, cx| {
            a.models().context().update(cx, |c, cx| {
                c.set(
                    Some(board.as_path().into()),
                    None,
                    Some(Target::Simulation),
                    cx,
                )
            });
            a.open_document(&welcome, NavTarget::Start, cx);
        });
        h.settle();
    }
    let model = h.read(|a, _| a.models().assist().clone());
    let root = Path::new(r"C:\EXAMPLE");
    let line = Agent::Claude
        .resolve(AgentInputs::<()> {
            claude: Ok(root.join("claude-adapter.exe")),
            copilot: Ok(root.join("copilot.exe")),
            codex: Ok(CodexPaths {
                node: root.join("node.exe"),
                entry: root.join("codex-acp.js"),
                cli: root.join("codex.exe"),
            }),
            local_app_data: Ok(root.join("local")),
        })
        .unwrap();
    let (channel, ticket) = Channel::open().unwrap();
    model.update(&mut h.cx, |m, cx| {
        let launched = m.ask_to_launch(line, cx).unwrap();
        m.accept_launch(&launched, cx).unwrap();
        assert!(m.opened(&launched, cx));
        m.attach_operations(&launched, Link::ready(channel), cx);
    });
    let ticket_path = scratch.root().join("ticket.json");
    fs::write(&ticket_path, ticket.encode().unwrap()).unwrap();
    let server_program =
        Path::new(env!("CARGO_BIN_EXE_hbstudio")).with_file_name("hbs_control_mcp.exe");
    let args = [OsString::from("--ticket"), ticket_path.into_os_string()];
    let mut server = Some(hbs_testkit::start_bounded(
        &server_program,
        &args,
        scratch.root(),
        b"",
        LIMITS,
    ));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            matches!(m.operations().channel, ChannelState::Open { .. })
        })
        .await;
    let look = reference("look.operate");
    let agent = lines(&look, "a> ");
    // The agent's order of MCP: `initialize`, its answer, then `notifications/initialized`. The
    // server answers `initialize` only once the app answered its greeting, and a notification
    // sent before that answer is not the handshake's.
    server
        .as_mut()
        .unwrap()
        .write(format!("{}\n", agent[0]).as_bytes());
    let answered = next_line(&mut server).await;
    assert!(
        masked_eq(lines(&look, "a< ")[0], &answered),
        "the handshake: {answered}"
    );
    server
        .as_mut()
        .unwrap()
        .write(format!("{}\n", agent[1]).as_bytes());
    model.update(&mut h.cx, |m, cx| {
        m.begin_prompt("operate".into(), cx).unwrap()
    });
    h.settle();
    Operated {
        h,
        scratch,
        model,
        server,
        project,
        engine,
    }
}

impl Operated {
    /// The agent sends `line` (one MCP request).
    pub fn send(&mut self, line: &str) {
        self.server
            .as_mut()
            .unwrap()
            .write(format!("{line}\n").as_bytes());
    }

    /// The state of the card `card`, once the model has one.
    pub fn card(&self, card: u64) -> Option<CardState> {
        self.model.read_with(&self.h.cx, |m, _| {
            m.operations()
                .cards
                .iter()
                .find(|c| c.number == card)
                .map(|c| c.state.clone())
        })
    }

    /// Waits until the card `card` holds a state `holds` takes.
    pub async fn until(&mut self, card: u64, holds: impl Fn(&CardState) -> bool + 'static) {
        self.model
            .condition::<AssistEvent>(&self.h.cx, move |m, _| {
                m.operations()
                    .cards
                    .iter()
                    .any(|c| c.number == card && holds(&c.state))
            })
            .await;
        self.h.settle();
    }

    /// Waits until the card `card` ended and gives its outcome and the server's answer to the
    /// agent (the tool result line).
    pub async fn ended(&mut self, card: u64) -> (Outcome, String) {
        self.until(card, |s| matches!(s, CardState::Ended(_))).await;
        let Some(CardState::Ended(outcome)) = self.card(card) else {
            panic!("card {card} did not end");
        };
        let answered = next_line(&mut self.server).await;
        ((*outcome).clone(), answered)
    }

    /// The person presses `answer` on card `card` in the conversation panel.
    pub fn answer(&mut self, card: u64, answer: hbs_assist::operate::CardAnswer) {
        let panel = self.h.read(|a, _| a.conversation_panel().unwrap());
        panel.update(&mut self.h.cx, |_, cx| {
            cx.emit(hbs_view_conversation::ConversationAction::AnswerOperation(
                card, answer,
            ))
        });
        self.h.settle();
    }

    /// The end of a test whose engine ran: the engine's copy may still be ending, so the
    /// scratch folder is left as the supervisor reaps the case's processes.
    pub fn leave(self) {
        let Operated { h, server, .. } = self;
        server.unwrap().finish();
        drop(h);
    }

    /// The end of a test whose engine did not run: the agent closes the server's input and the
    /// server's tree ends (its folder is the scratch folder's), then the folder goes.
    pub fn finish(self) {
        let Operated {
            h, scratch, server, ..
        } = self;
        server.unwrap().finish();
        drop(h);
        scratch.finish();
    }
}

/// Clicks the button whose label carries the selector `<id>-label`, as the person
/// does, then lets the work it started end.
pub fn click(o: &mut Operated, id: &str) {
    let mut main = o.h.main_window();
    main.draw();
    let selector: &'static str = Box::leak(format!("{id}-label").into_boxed_str());
    let bounds = main
        .cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    main.cx
        .simulate_click(bounds.center(), gpui::Modifiers::none());
    main.draw();
    drop(main);
    o.h.settle();
}

/// The reason of an unavailable outcome, in Korean.
pub fn unavailable_ko(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Unavailable { reason, .. } => reason.ko.clone(),
        other => panic!("not unavailable: {other:?}"),
    }
}

/// The reason of an outcome that did not perform, in Korean.
pub fn could_not_ko(outcome: &Outcome) -> String {
    match outcome {
        Outcome::CouldNotPerform { reason, .. } => reason.ko.clone(),
        other => panic!("not could_not_perform: {other:?}"),
    }
}

/// The masked comparison takes one string for `"*"` and nothing else. Catches a mask that
/// takes a number, the rest of the line, or other text around it.
#[test]
fn a_mask_stands_for_one_string() {
    assert!(masked_eq(r#"{"v":"*","q":1}"#, r#"{"v":"0.1.0","q":1}"#));
    assert!(!masked_eq(r#"{"v":"*","q":1}"#, r#"{"v":"0.1.0","q":2}"#));
    assert!(!masked_eq(r#"{"v":"*"}"#, r#"{"v":1}"#));
    assert!(masked_eq(
        r#"{"w":"{\"v\":\"*\"}"}"#,
        r#"{"w":"{\"v\":\"x\"}"}"#
    ));
    assert!(!masked_eq(
        r#"{"w":"{\"v\":\"*\"}"}"#,
        r#"{"w":"{\"v\":\"x\"} "}"#
    ));
}

/// Only a run of exactly 64 hex digits is a digest. Catches a shorter or longer run masked,
/// and a digest at the line's end left.
#[test]
fn a_digest_is_a_run_of_64_hex_digits() {
    let digest = "0a".repeat(32);
    assert_eq!(
        without_digests(&format!("[\"{digest}\",\"ab12\"]")),
        "[\"*\",\"ab12\"]"
    );
    assert_eq!(without_digests(&format!("{digest}0")), format!("{digest}0"));
    assert_eq!(without_digests(&format!("x{digest}")), "x*");
}

/// The renumbered hand lines of `lines.txt` are their references' lines but for their numbers
/// (the MCP request id and the card). Catches a hand line that drifted from its reference.
#[test]
fn the_renumbered_lines_are_the_references() {
    let digitless =
        |line: &str| -> String { line.chars().filter(|c| !c.is_ascii_digit()).collect() };
    let proposal = reference("import-proposal.operate");
    let unavailable = reference("unavailable.operate");
    let kinds = reference("kind-allowed.operate");
    let armed = reference("bench-armed.operate");
    for (name, line) in [
        ("c-import-old", tool_calls(&proposal)[0]),
        ("r-import-old", tool_results(&proposal)[0]),
        ("c-start-old", tool_calls(&proposal)[1]),
        ("c-start-welcome", tool_calls(&unavailable)[0]),
        ("c-start-again", tool_calls(&unavailable)[0]),
        ("c-start-preparing", tool_calls(&unavailable)[0]),
        ("r-start-again", tool_results(&unavailable)[0]),
        ("c-save-3", tool_calls(&kinds)[0]),
        ("r-save-3", tool_results(&kinds)[0]),
        ("c-save-4", tool_calls(&kinds)[1]),
        ("r-save-4", tool_results(&kinds)[1]),
        ("c-save-5", tool_calls(&kinds)[2]),
        ("c-bench-run-4", tool_calls(&armed)[0]),
    ] {
        assert_eq!(digitless(&hand(name, &[])), digitless(line), "{name}");
    }
}
