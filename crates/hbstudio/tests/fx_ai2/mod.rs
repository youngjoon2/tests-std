//! Package FX-AI2 (the owner's answer of 2026-11-26 on the rest of FR-UXB-6): the next request
//! of a conversation works on the copy the earlier turn left. The review is of the document and
//! that copy, so the changes of several turns meet in one review; a rejected change goes out of
//! the copy too; a document the person changed between turns makes the copy `낡음`, which the
//! conversation says before the next request goes; a new conversation makes its copies from
//! the documents.
//!
//! Driven through the conversation panel's events and two scripted stand-in agents, as
//! `fx_ai::attach` and `stage6` drive one turn: `fixtures/s9/ai_turns/turns.script` (five
//! requests, the third of which the agent refuses) and `fixtures/s6/scenario/review.script` (one
//! request). While the agent waits on its permission request, the test reads the bytes the
//! request gave the agent's copy and writes the agent's edit into it.

use crate::support::{AppHarness, ScratchApp};
use gpui::{Entity, TestAppContext};
use hbs_assist::{Agent, Assist, AssistEvent, Language, Phase};
use hbs_view_conversation::{
    AttachmentChoice, CarriedCopy, ConversationAction as Chat, ConversationPanel,
};
use hbs_workspace::{NavTarget, Target};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

const BEFORE: &[u8] = include_bytes!("../../../../fixtures/s6/scenario/before.hbt");
/// The first turn's edit: step `Delay` waits 2 ms.
const ELIGIBLE: &[u8] = include_bytes!("../../../../fixtures/s6/scenario/eligible.hbt");
const TURNS: &[u8] = include_bytes!("../../../../fixtures/s9/ai_turns/turns.script");
const ONE_TURN: &[u8] = include_bytes!("../../../../fixtures/s6/scenario/review.script");
/// The second turn's edit on top of the first's: step `Power` waits 4 ms.
const BOTH: &[u8] = b"uses supply main\n\ntest Review\n  step Delay\n    wait 2 ms\n  step Power\n    main.set voltage=12V limit=1A\n    wait 4 ms\n  teardown\n    main.off\n";
/// What is left of the two edits once the first one is rejected.
const POWER_ONLY: &[u8] = b"uses supply main\n\ntest Review\n  step Delay\n    wait 1 ms\n  step Power\n    main.set voltage=12V limit=1A\n    wait 4 ms\n  teardown\n    main.off\n";
/// The document once the person changed it between turns: step `Delay` waits 7 ms.
const EDITED: &[u8] = b"uses supply main\n\ntest Review\n  step Delay\n    wait 7 ms\n  step Power\n    main.set voltage=12V limit=1A\n    wait 1 ms\n  teardown\n    main.off\n";
/// The fifth turn's edit of the copy made again from the edited document.
const FIFTH: &[u8] = b"uses supply main\n\ntest Review\n  step Delay\n    wait 7 ms\n  step Power\n    main.set voltage=12V limit=1A\n    wait 6 ms\n  teardown\n    main.off\n";

/// Bytes as text, so that a failure shows the lines.
fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}
/// The bytes of the file `path`, as text.
fn read(path: &Path) -> String {
    text(&fs::read(path).unwrap())
}
fn send(h: &mut AppHarness, p: &Entity<ConversationPanel>, e: Chat) {
    p.update(&mut h.cx, |_, cx| cx.emit(e));
    h.settle();
}
fn attached(h: &AppHarness, p: &Entity<ConversationPanel>) -> Vec<AttachmentChoice> {
    p.read_with(&h.cx, |p, _| p.attached().to_vec())
}
/// The bodies, in `lang`, of the conversation rows whose English caption is `caption`.
fn bodies(h: &AppHarness, model: &Entity<Assist>, caption: &str, lang: Language) -> Vec<String> {
    model.read_with(&h.cx, |m, _| {
        m.conversation()
            .rows
            .iter()
            .filter(|r| r.caption.english == caption)
            .map(|r| r.body_in(lang).to_string())
            .collect()
    })
}
fn count(h: &AppHarness, model: &Entity<Assist>, caption: &str) -> usize {
    bodies(h, model, caption, Language::English).len()
}
/// The edit folder of the one conversation the app has open.
fn edits(root: &Path) -> PathBuf {
    let session = fs::read_dir(root).unwrap().next().unwrap().unwrap().path();
    session.join("edits")
}
/// Starts a conversation with `agent` and waits until it is ready.
async fn converse(
    h: &mut AppHarness,
    panel: &Entity<ConversationPanel>,
    model: &Entity<Assist>,
    agent: Agent,
) {
    send(h, panel, Chat::Choose(agent));
    let ticket = model.read_with(&h.cx, |m, _| match &m.conversation().phase {
        Phase::Confirm { ticket, .. } => ticket.clone(),
        other => panic!("{other:?}"),
    });
    send(h, panel, Chat::Confirm(ticket));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| match &m.conversation().phase {
            Phase::Ready(_) => true,
            Phase::Unavailable(e) => panic!("{}", e.text(Language::English)),
            _ => false,
        })
        .await;
}
/// Attaches the whole open document `name`.
async fn attach(h: &mut AppHarness, panel: &Entity<ConversationPanel>, name: &str) {
    send(h, panel, Chat::ChooseAttachments);
    panel
        .condition::<Chat>(&h.cx, |p, _| p.offered_attachments().is_some())
        .await;
    let id = panel.read_with(&h.cx, |p, _| {
        p.offered_attachments()
            .unwrap()
            .iter()
            .find(|c| c.name == name && c.step.is_none() && c.unopened.is_none())
            .unwrap_or_else(|| panic!("{name} is not offered whole"))
            .id
    });
    send(h, panel, Chat::ToggleAttachment(id));
    assert_eq!(attached(h, panel).len(), 1);
}
/// The captions of the rows that hold a request back.
const HELD: [&str; 2] = ["Copy · Stale", "Unreviewed proposals remain"];
fn held(m: &Assist) -> usize {
    m.conversation()
        .rows
        .iter()
        .filter(|r| HELD.contains(&r.caption.english))
        .count()
}
/// Sends `text` and waits for the agent's permission request: the agent works on its copy now.
/// A request held back with a word instead fails here, with that word.
async fn request(
    h: &mut AppHarness,
    panel: &Entity<ConversationPanel>,
    model: &Entity<Assist>,
    text: &str,
) {
    let before = model.read_with(&h.cx, |m, _| held(m));
    send(h, panel, Chat::Submit(text.to_owned().into()));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| match &m.conversation().phase {
            Phase::Unavailable(e) => panic!("{}", e.text(Language::English)),
            _ => !m.conversation().permissions.is_empty() || held(m) > before,
        })
        .await;
    model.read_with(&h.cx, |m, _| {
        let said = m
            .conversation()
            .rows
            .iter()
            .filter(|r| HELD.contains(&r.caption.english))
            .skip(before)
            .map(|r| format!("{} · {}", r.caption.english, r.body))
            .collect::<Vec<_>>();
        assert!(said.is_empty(), "{text:?} was not sent: {said:?}");
    });
}
/// Allows the agent's edit and waits for the end of its turn.
async fn allow(h: &mut AppHarness, panel: &Entity<ConversationPanel>, model: &Entity<Assist>) {
    let finished = count(h, model, "Turn finished");
    let token = model.read_with(&h.cx, |m, _| m.conversation().permissions[0].token);
    send(h, panel, Chat::Select(token, "once".into()));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| match &m.conversation().phase {
            Phase::Unavailable(e) => panic!("{}", e.text(Language::English)),
            Phase::Ready(_) => {
                m.conversation()
                    .rows
                    .iter()
                    .filter(|r| r.caption.english == "Turn finished")
                    .count()
                    > finished
            }
            _ => false,
        })
        .await;
    h.settle();
}
/// The review's one file: its base and the copy it compares, and the number of its rows.
#[track_caller]
fn reviewed(h: &AppHarness, model: &Entity<Assist>) -> (String, String, usize) {
    let review = model.read_with(&h.cx, |m, _| m.review());
    assert_eq!(review.files.len(), 1, "{:?}", review.files);
    let doc = review.files[0].comparison.as_ref().unwrap();
    (
        text(doc.base().base.as_bytes()),
        text(doc.base().target.as_bytes()),
        review.rows.iter().filter(|r| r.unit.is_some()).count(),
    )
}
/// What `reviewed` answers for a review of `base` and `copy` with `rows` rows.
fn review_of(base: &[u8], copy: &[u8], rows: usize) -> (String, String, usize) {
    (text(base), text(copy), rows)
}

/// The app with the project of these tests open (`example.hbt` and the DUT profile of the
/// simulation target in tabs) and two stand-in agents: Copilot answers with `turns.script`,
/// Claude with `review.script`.
struct Studio {
    scratch: ScratchApp,
    h: AppHarness,
    panel: Entity<ConversationPanel>,
    model: Entity<Assist>,
    docs: Entity<hbs_workspace::Documents>,
    /// The document of `example.hbt` and its path.
    id: hbs_workspace::DocumentId,
    path: PathBuf,
    /// The Copilot and the Claude stand-ins.
    agents: [PathBuf; 2],
    /// The folder of the conversations' copies.
    conversations: PathBuf,
}
fn studio(cx: &mut TestAppContext, name: &str) -> Studio {
    let scratch = ScratchApp::new(name);
    let inputs = crate::support::engine::install(&scratch);
    let binary = std::env::current_exe().unwrap();
    let built = binary.parent().and_then(Path::parent).unwrap();
    let agents = [
        scratch.root().join("example-agent.exe"),
        scratch.root().join("example-other-agent.exe"),
    ];
    for (agent, script) in agents.iter().zip([TURNS, ONE_TURN]) {
        fs::copy(built.join("hbs-peer.exe"), agent).unwrap();
        scratch.write(&hbs_testkit::peer::script_path(agent), script);
    }
    fs::copy(
        built.join("hbs_knowledge_mcp.exe"),
        scratch.root().join("install").join("hbs_knowledge_mcp.exe"),
    )
    .unwrap();
    let settings = format!(
        "language = 'ko'\ncopilot_path = '{}'\nclaude_path = '{}'\n",
        agents[0].display(),
        agents[1].display()
    );
    scratch.write(&scratch.settings_file(), settings.as_bytes());
    let project = scratch.root().join("ai-project");
    let path = project.join("example.hbt");
    scratch.write(&path, BEFORE);
    let dut = project.join("ecu_a.dut.toml");
    for name in ["ecu_a.dut.toml", "ecu_a.sim.toml"] {
        scratch.write(
            &project.join(name),
            &fs::read(scratch.project_path(&format!("duts/{name}"))).unwrap(),
        );
    }
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|s, cx| s.open_folder(&project, cx)).unwrap();
    h.settle();
    h.update(|a, cx| {
        a.models().context().update(cx, |c, cx| {
            c.set(
                Some(dut.as_path().into()),
                None,
                Some(Target::Simulation),
                cx,
            )
        });
        a.open_document(&dut, NavTarget::Start, cx);
        a.open_document(&path, NavTarget::Start, cx);
    });
    h.settle();
    let (panel, model, docs) = h.read(|a, _| {
        (
            a.conversation_panel().unwrap(),
            a.models().assist().clone(),
            a.models().documents().clone(),
        )
    });
    let id = crate::start::document_at(&h, &path).unwrap();
    let conversations = scratch.root().join("local").join("conversations");
    Studio {
        scratch,
        h,
        panel,
        model,
        docs,
        id,
        path,
        agents,
        conversations,
    }
}
/// Closes the conversation and waits until it is closed.
async fn close(h: &mut AppHarness, panel: &Entity<ConversationPanel>, model: &Entity<Assist>) {
    send(h, panel, Chat::Close);
    model
        .condition::<AssistEvent>(&h.cx, |m, _| match &m.conversation().phase {
            Phase::Closed => true,
            Phase::Unavailable(e) => panic!("{}", e.text(Language::English)),
            _ => false,
        })
        .await;
}

/// Acceptance 1–3 of the brief and its goals 2 and 5, in one conversation of five requests and a
/// second conversation. Catches, in order: a second request whose copy is made from the document
/// again (the first turn's change gone from the bytes the agent gets); a review of the second
/// turn's change alone (the first's not in it, or the copy compared with the copy sent instead
/// of with the document); no word of which turn's copy goes; a refused request that leaves the
/// review empty although its copies still carry the earlier changes; a rejected change still in
/// the next copy; a turn that left its copy as it was dropping what the copy carries from the
/// review; a request sent at once over a document the person changed between turns, or without
/// saying so, or sent again on the stale copy; and a new conversation that carries the earlier
/// conversation's copy.
#[gpui::test]
async fn the_next_request_works_on_the_copy_the_earlier_turn_left(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "fx_ai2::the_next_request_works_on_the_copy_the_earlier_turn_left",
        hbs_testkit::Limits {
            case: Duration::from_secs(120),
            reap: Duration::from_secs(15),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let Studio {
        scratch,
        mut h,
        panel,
        model,
        docs,
        id,
        path,
        agents: [first, _],
        conversations,
    } = studio(cx, "fx-ai2-turns");
    // Command is initially visible in the right dock. Show the conversation whose chips
    // the rest of this test drives and inspects.
    crate::scenario::run_title(&mut h, "대화: 열기");
    let opened =
        h.cx.read(|cx| docs.read(cx).snapshot(id).unwrap().revision.to_string());

    converse(&mut h, &panel, &model, Agent::Copilot).await;
    attach(&mut h, &panel, "example.hbt").await;
    assert_eq!(attached(&h, &panel)[0].carried, None);

    // Turn 1: the copy is the document.
    request(&mut h, &panel, &model, "turn one").await;
    let copy = edits(&conversations).join("example.hbt");
    assert_eq!(read(&copy), text(BEFORE));
    assert!(
        count(&h, &model, "Copies sent") == 0,
        "a fresh copy is not told"
    );
    fs::write(&copy, ELIGIBLE).unwrap();
    allow(&mut h, &panel, &model).await;
    assert_eq!(reviewed(&h, &model), review_of(BEFORE, ELIGIBLE, 1));
    assert_eq!(
        attached(&h, &panel)[0].carried,
        Some(CarriedCopy {
            turn: 1,
            stale: false
        })
    );
    let mut main = h.main_window();
    main.draw();
    assert!(crate::lang::painted(&mut main, "1턴의 사본"));
    drop(main);

    // Turn 2 (acceptance 1): the request gives the agent the copy the first turn left, and says
    // so; the review holds the changes of both turns (goal 2).
    request(&mut h, &panel, &model, "turn two").await;
    assert_eq!(read(&copy), text(ELIGIBLE));
    assert_eq!(
        bodies(&h, &model, "Copies sent", Language::Korean),
        [format!("example.hbt · 1턴의 사본 · 기준 판 {opened}")]
    );
    assert_eq!(
        bodies(&h, &model, "Copies sent", Language::English),
        [format!(
            "example.hbt · Copy of turn 1 · Base revision {opened}"
        )]
    );
    fs::write(&copy, BOTH).unwrap();
    allow(&mut h, &panel, &model).await;
    assert_eq!(reviewed(&h, &model), review_of(BEFORE, BOTH, 2));

    // Turn 3: the agent refuses the request. Its copy carried the two changes; the review of
    // them stands again.
    let failed = count(&h, &model, "Turn failed");
    send(&mut h, &panel, Chat::Submit("turn three".into()));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            m.conversation()
                .rows
                .iter()
                .filter(|r| r.caption.english == "Turn failed")
                .count()
                > failed
        })
        .await;
    h.settle();
    assert_eq!(read(&copy), text(BOTH));
    assert_eq!(reviewed(&h, &model), review_of(BEFORE, BOTH, 2));
    assert!(matches!(
        model.read_with(&h.cx, |m, _| m.conversation().phase.clone()),
        Phase::Ready(_)
    ));

    // The person rejects the first turn's change (acceptance 2): the next copy is without it.
    model.update(&mut h.cx, |m, cx| {
        let basis = m.review();
        let row = basis
            .rows
            .iter()
            .position(|r| r.after.contains("wait 2 ms"))
            .unwrap_or_else(|| panic!("no row of the first change: {:?}", basis.rows));
        assert!(m.reject_review(&basis, Some(row), cx));
    });
    h.settle();
    request(&mut h, &panel, &model, "turn four").await;
    assert_eq!(read(&copy), text(POWER_ONLY));
    assert_eq!(
        bodies(&h, &model, "Copies sent", Language::Korean)
            .last()
            .map(String::as_str),
        Some(format!("example.hbt · 2턴의 사본 · 기준 판 {opened}").as_str())
    );
    // The agent leaves the copy as it got it: what it carries is still proposed.
    allow(&mut h, &panel, &model).await;
    assert_eq!(reviewed(&h, &model), review_of(BEFORE, POWER_ONLY, 1));

    // The person changes the document between turns (acceptance 3): the copy is stale, the
    // chip and the conversation say so, and the first send sends nothing.
    let at = BEFORE.windows(9).position(|w| w == b"wait 1 ms").unwrap();
    let edited = docs
        .update(&mut h.cx, |d, cx| {
            let revision = d.snapshot(id).unwrap().revision;
            d.edit(
                id,
                revision,
                &[hbs_text::Patch {
                    range: hbs_text::ByteRange {
                        start: at + 5,
                        end: at + 6,
                    },
                    text: "7".into(),
                }],
                hbs_workspace::EditMerge::NewStep,
                cx,
            )
        })
        .unwrap();
    assert_eq!(text(edited.text.as_bytes()), text(EDITED));
    let now = edited.revision.to_string();
    h.settle();
    assert_eq!(
        attached(&h, &panel)[0].carried,
        Some(CarriedCopy {
            turn: 4,
            stale: true
        })
    );
    let mut main = h.main_window();
    main.draw();
    assert!(crate::lang::painted(&mut main, "4턴의 사본"));
    let stale: &'static str = Box::leak(
        format!("status:{}:낡음", hbs_ui::icons::Icon::Refresh.file_name()).into_boxed_str(),
    );
    assert!(main.cx.debug_bounds(stale).is_some());
    drop(main);
    let users = count(&h, &model, "You");
    send(&mut h, &panel, Chat::Submit("turn five".into()));
    assert_eq!(
        bodies(&h, &model, "Copy · Stale", Language::Korean),
        [format!(
            "example.hbt(기준 판 {opened}, 지금 판 {now}) · 턴 사이에 문서가 바뀌었다. 새 요청은 사본을 지금 문서에서 다시 만들고 검토하지 않은 제안 조각 1개를 버린다. 그렇게 보내려면 같은 요청을 한 번 더 보내세요."
        )]
    );
    assert_eq!(
        bodies(&h, &model, "Copy · Stale", Language::English),
        [format!(
            "example.hbt (base revision {opened}, now {now}) · The document changed between turns. A new request makes the copy again from the document and discards the proposed parts not yet reviewed (1). To send it so, send the same request again."
        )]
    );
    assert_eq!(count(&h, &model, "You"), users, "nothing was sent");
    model.read_with(&h.cx, |m, _| {
        assert!(matches!(m.conversation().phase, Phase::Ready(_)));
        assert!(m.conversation().permissions.is_empty());
        assert_eq!(m.review().rows.len(), 1, "the proposal is kept");
    });
    // Sent again, the copy is made again from the document as it is now.
    request(&mut h, &panel, &model, "turn five").await;
    assert_eq!(read(&copy), text(EDITED));
    assert_eq!(
        bodies(&h, &model, "Copies sent", Language::Korean)
            .last()
            .map(String::as_str),
        Some(format!("example.hbt · 지금 문서에서 다시 만든 사본 · 기준 판 {now}").as_str())
    );
    assert_eq!(
        bodies(&h, &model, "Copies sent", Language::English)
            .last()
            .map(String::as_str),
        Some(
            format!("example.hbt · Copy made again from the document · Base revision {now}")
                .as_str()
        )
    );
    fs::write(&copy, FIFTH).unwrap();
    allow(&mut h, &panel, &model).await;
    assert_eq!(reviewed(&h, &model), review_of(EDITED, FIFTH, 1));

    // The agent got exactly the requests of the script: none for the stale first send.
    let session = edits(&conversations).parent().unwrap().to_owned();
    close(&mut h, &panel, &model).await;
    let journal = fs::read_to_string(hbs_testkit::peer::journal_path(&first)).unwrap();
    let quoted = |p: &Path| format!("\"{}\"", p.to_str().unwrap().replace('\\', "\\\\"));
    let expected = String::from_utf8(TURNS.to_vec())
        .unwrap()
        .replace("%EDIT_DIR%", &quoted(&session.join("edits")))
        .replace(
            "%SNAPSHOT%",
            &quoted(&session.join("knowledge").join("snapshot.json")),
        )
        .replace(
            "%SERVER%",
            &quoted(&scratch.root().join("install").join("hbs_knowledge_mcp.exe")),
        );
    assert_eq!(
        journal
            .lines()
            .filter(|l| !l.starts_with('#'))
            .collect::<Vec<_>>(),
        expected
            .lines()
            .filter_map(|l| l.strip_prefix("> "))
            .collect::<Vec<_>>()
    );

    // A new conversation makes its copy from the document (goal 5), not from the copy the
    // earlier conversation left.
    converse(&mut h, &panel, &model, Agent::Claude).await;
    assert_eq!(model.read_with(&h.cx, |m, _| m.review().rows.len()), 0);
    attach(&mut h, &panel, "example.hbt").await;
    assert_eq!(attached(&h, &panel)[0].carried, None);
    request(&mut h, &panel, &model, "review").await;
    assert_eq!(
        read(&edits(&conversations).join("example.hbt")),
        text(EDITED)
    );
    allow(&mut h, &panel, &model).await;
    close(&mut h, &panel, &model).await;
    assert_eq!(fs::read_dir(&conversations).unwrap().count(), 0);
    // Nothing was written to the person's file.
    assert_eq!(read(&path), text(BEFORE));
    drop(h);
    scratch.finish();
}

/// Package FX-AI2 for a step range (FR-GAP-18): the next request's copy is the step as the
/// earlier turn left it, under the same first line, and the review is of the whole document
/// with the changes of both turns. Catches a step copy made again from the document, a copy
/// holding the whole document, a first line made anew, and a review of the second turn's change
/// alone. Two requests of `turns.script`.
#[gpui::test]
async fn a_step_range_carries_on_with_the_step_the_earlier_turn_left(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "fx_ai2::a_step_range_carries_on_with_the_step_the_earlier_turn_left",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(15),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let Studio {
        scratch,
        mut h,
        panel,
        model,
        docs,
        id,
        path,
        conversations,
        ..
    } = studio(cx, "fx-ai2-step");
    // The person's caret is on line 5, `    wait 1 ms` of step `Delay` (the shared selection).
    let picked = h.cx.read(|cx| docs.read(cx).snapshot(id).unwrap());
    h.update(|a, cx| {
        a.models().navigator().clone().update(cx, |n, cx| {
            let by = n.new_tag();
            n.select(
                hbs_workspace::SelectionSnapshot {
                    document: id,
                    line: picked.text.lines()[4].id,
                    range: None,
                    revision: picked.revision,
                    by,
                },
                cx,
            )
        })
    });
    converse(&mut h, &panel, &model, Agent::Copilot).await;
    send(&mut h, &panel, Chat::ChooseAttachments);
    panel
        .condition::<Chat>(&h.cx, |p, _| p.offered_attachments().is_some())
        .await;
    let step = panel.read_with(&h.cx, |p, _| p.offered_attachments().unwrap()[0].clone());
    assert!(step.step.is_some(), "{step:?}");
    send(&mut h, &panel, Chat::ToggleAttachment(step.id));

    request(&mut h, &panel, &model, "turn one").await;
    let copy = edits(&conversations).join("example.lines-4-5.hbt");
    let sent = read(&copy);
    let header = sent.split_inclusive('\n').next().unwrap().to_owned();
    assert!(
        header.starts_with("# hbstudio: lines 4-5 of example.hbt"),
        "{header}"
    );
    assert_eq!(sent, format!("{header}  step Delay\n    wait 1 ms\n"));
    fs::write(&copy, format!("{header}  step Delay\n    wait 2 ms\n")).unwrap();
    allow(&mut h, &panel, &model).await;
    assert_eq!(reviewed(&h, &model), review_of(BEFORE, ELIGIBLE, 1));

    request(&mut h, &panel, &model, "turn two").await;
    assert_eq!(
        read(&copy),
        format!("{header}  step Delay\n    wait 2 ms\n")
    );
    assert_eq!(
        bodies(&h, &model, "Copies sent", Language::English),
        [format!(
            "example.hbt · Copy of turn 1 · Base revision {}",
            picked.revision
        )]
    );
    fs::write(
        &copy,
        format!("{header}  step Delay\n    wait 2 ms\n    wait 3 ms\n"),
    )
    .unwrap();
    allow(&mut h, &panel, &model).await;
    let both = text(BEFORE).replacen("    wait 1 ms\n", "    wait 2 ms\n    wait 3 ms\n", 1);
    assert_eq!(reviewed(&h, &model), (text(BEFORE), both, 1));
    close(&mut h, &panel, &model).await;
    assert_eq!(fs::read_dir(&conversations).unwrap().count(), 0);
    assert_eq!(read(&path), text(BEFORE));
    drop(h);
    scratch.finish();
}
