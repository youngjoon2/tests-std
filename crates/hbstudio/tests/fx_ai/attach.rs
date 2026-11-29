//! FR-GAP-18 (UC-6.2 flow 1, judgment 96 wave 3 decisions 2 and 3): a step picked in the
//! source or the steps view goes to the agent as a step range copy, a file of the open folder
//! that no tab has open goes as a copy read from disk, and a file over the limits of an open
//! document is refused with the reason. Driven through the conversation panel's events and the
//! scripted stand-in agent (`fixtures/s6/scenario/review.script`), as stage 6 drives a whole
//! file.

use crate::support::{AppHarness, ScratchApp};
use gpui::{Entity, TestAppContext};
use hbs_assist::{Agent, AssistEvent, Language, Phase};
use hbs_view_conversation::{AttachmentChoice, ConversationAction as Chat, ConversationPanel};
use hbs_view_review::ReviewAction;
use hbs_workspace::{NavTarget, SelectionSnapshot, Target};
use std::{fs, path::Path, sync::Arc, time::Duration};

const BEFORE: &[u8] = include_bytes!("../../../../fixtures/s6/scenario/before.hbt");
/// A test of the project that no tab opens.
const OTHER: &[u8] = b"uses supply main\n\ntest Other\n  step Wait\n    wait 1 ms\n";

fn digest(bytes: &[u8]) -> hbs_schema::Digest {
    hbs_assist::proposal::digest(&hbs_text::TextDocument::parse(bytes).unwrap())
}
fn send(h: &mut AppHarness, p: &Entity<ConversationPanel>, e: Chat) {
    p.update(&mut h.cx, |_, cx| cx.emit(e));
    h.settle();
}
fn attached(h: &AppHarness, p: &Entity<ConversationPanel>) -> Vec<AttachmentChoice> {
    p.read_with(&h.cx, |p, _| p.attached().to_vec())
}
/// The body of the last conversation row whose English caption is `caption`, in `lang`.
fn last_row(
    h: &AppHarness,
    model: &Entity<hbs_assist::Assist>,
    caption: &str,
    lang: Language,
) -> Option<String> {
    model.read_with(&h.cx, |m, _| {
        m.conversation()
            .rows
            .iter()
            .rev()
            .find(|r| r.caption.english == caption)
            .map(|r| r.body_in(lang).to_string())
    })
}

/// The limits an unopened file is read under are those of a document a tab opens. Catches a
/// second, other limit for attachments.
#[test]
fn an_unopened_file_has_the_limits_of_an_open_document() {
    let limits = hbs_assist::unopened::ATTACHMENT_LIMITS;
    assert_eq!(limits.bytes, hbs_workspace::DOCUMENT_MAX_BYTES);
    assert_eq!(
        limits.line.map(|l| l as u64),
        Some(hbs_workspace::LINE_MAX_BYTES)
    );
}

/// Catches, in order: a step candidate missing for the selected step or naming other lines; an
/// unopened file not offered, or an open one offered as unopened; an unopened chip without its
/// digest; an oversized file attached (cut or whole) or refused without the limit's words; a
/// step copy that holds the whole file or not the step's bytes under the first line with the
/// base digest; an unopened copy other than the file's bytes; a review of the step copy alone
/// instead of the whole document; an edit going elsewhere than the step; an unopened file's
/// fragment accepted with no document to take it, or not accepted once a tab opens it with the
/// same bytes; a step chip that stays current after its document changed; and a stale step range
/// sent.
#[gpui::test]
async fn a_step_range_and_an_unopened_file_go_to_the_agent_as_copies(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "fx_ai::attach::a_step_range_and_an_unopened_file_go_to_the_agent_as_copies",
        hbs_testkit::Limits {
            case: Duration::from_secs(90),
            reap: Duration::from_secs(15),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("fx-ai-attach");
    let inputs = crate::support::engine::install(&scratch);
    let binary = std::env::current_exe().unwrap();
    let built = binary.parent().and_then(Path::parent).unwrap();
    let agent = scratch.root().join("example-agent.exe");
    fs::copy(built.join("hbs-peer.exe"), &agent).unwrap();
    fs::copy(
        built.join("hbs_knowledge_mcp.exe"),
        scratch.root().join("install").join("hbs_knowledge_mcp.exe"),
    )
    .unwrap();
    let settings = format!("language = 'ko'\ncopilot_path = '{}'\n", agent.display());
    scratch.write(&scratch.settings_file(), settings.as_bytes());
    scratch.write(
        &hbs_testkit::peer::script_path(&agent),
        include_bytes!("../../../../fixtures/s6/scenario/review.script"),
    );
    let project = scratch.root().join("ai-project");
    let path = project.join("example.hbt");
    scratch.write(&path, BEFORE);
    let other = project.join("other.hbt");
    scratch.write(&other, OTHER);
    // One byte over the size limit of an open document (and of every attachment).
    let big = project.join("big.sim.toml");
    scratch.write(&big, &vec![b'#'; 2_097_153]);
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
    let (panel, review, model, docs) = h.read(|a, _| {
        (
            a.conversation_panel().unwrap(),
            a.review_panel().unwrap(),
            a.models().assist().clone(),
            a.models().documents().clone(),
        )
    });
    let id = crate::start::document_at(&h, &path).unwrap();
    // The person's caret is on line 5, `    wait 1 ms` of step `Delay` (the shared selection
    // the source and steps views set).
    let picked_at = h.cx.read(|cx| docs.read(cx).snapshot(id).unwrap());
    h.update(|a, cx| {
        a.models().navigator().clone().update(cx, |n, cx| {
            let by = n.new_tag();
            n.select(
                SelectionSnapshot {
                    document: id,
                    line: picked_at.text.lines()[4].id,
                    range: None,
                    revision: picked_at.revision,
                    by,
                },
                cx,
            )
        })
    });
    send(&mut h, &panel, Chat::Choose(Agent::Copilot));
    let ticket = model.read_with(&h.cx, |m, _| match &m.conversation().phase {
        Phase::Confirm { ticket, .. } => ticket.clone(),
        other => panic!("{other:?}"),
    });
    send(&mut h, &panel, Chat::Confirm(ticket));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| match &m.conversation().phase {
            Phase::Ready(_) => true,
            Phase::Unavailable(e) => panic!("{}", e.text(Language::English)),
            _ => false,
        })
        .await;

    // Show the panel before opening its attachment chooser. Preserve the selected step.
    let shell = crate::start::shell(&h);
    h.main_window().update(|window, cx| {
        shell
            .update(cx, |shell, cx| {
                shell.activate_panel(super::CONVERSATION, false, window, cx)
            })
            .unwrap();
    });
    // What can be attached: the selected step first, the open documents, the files no tab has
    // open (from the explorer's list).
    send(&mut h, &panel, Chat::ChooseAttachments);
    panel
        .condition::<Chat>(&h.cx, |p, _| p.offered_attachments().is_some())
        .await;
    let offered = panel.read_with(&h.cx, |p, _| p.offered_attachments().unwrap().to_vec());
    let step = &offered[0];
    assert_eq!(step.name.as_ref(), "example.hbt");
    let label = step
        .step
        .as_ref()
        .expect("the selected step is offered first");
    assert_eq!(
        (
            label.test.as_ref(),
            label.step.as_deref(),
            label.first,
            label.last
        ),
        ("Review", Some("Delay"), 4, 5)
    );
    assert_eq!(
        step.revision.as_deref(),
        Some(picked_at.revision.to_string().as_str())
    );
    assert!(!step.stale && step.unopened.is_none());
    let unopened = |name: &str| {
        offered
            .iter()
            .find(|c| c.name == name && c.unopened.is_some())
            .unwrap_or_else(|| panic!("{name} is not offered as unopened: {offered:?}"))
            .clone()
    };
    let other_offer = unopened("other.hbt");
    assert_eq!(other_offer.unopened.as_deref(), Some(""));
    let big_offer = unopened("big.sim.toml");
    for open in ["example.hbt", "ecu_a.dut.toml"] {
        assert!(
            offered
                .iter()
                .any(|c| c.name == open && c.unopened.is_none() && c.step.is_none()),
            "{open} is offered whole"
        );
        assert!(
            !offered
                .iter()
                .any(|c| c.name == open && c.unopened.is_some()),
            "{open} is open"
        );
    }

    // The step range's chip.
    send(&mut h, &panel, Chat::ToggleAttachment(step.id));
    let chips = attached(&h, &panel);
    assert_eq!(chips.len(), 1);
    assert_eq!(chips[0].step, step.step);
    let mut main = h.main_window();
    main.draw();
    assert!(crate::lang::painted(
        &mut main,
        "step 범위 · test Review · step Delay · 줄 4–5"
    ));
    assert!(crate::lang::painted(
        &mut main,
        &format!("기준 판 {}", picked_at.revision)
    ));
    drop(main);

    // The unopened file: read when it is taken, its chip with its digest.
    send(&mut h, &panel, Chat::ToggleAttachment(other_offer.id));
    panel
        .condition::<Chat>(&h.cx, |p, _| p.attached().len() == 2)
        .await;
    let chips = attached(&h, &panel);
    let read = digest(OTHER);
    assert_eq!(
        chips[1].revision.as_deref(),
        Some(format!("sha256:{}…", &read.hex()[..12]).as_str())
    );
    assert_eq!(chips[1].unopened.as_deref(), Some(""));

    // The oversized file is refused with the reason, and nothing is attached for it.
    let rows_before = model.read_with(&h.cx, |m, _| m.conversation().rows.len());
    send(&mut h, &panel, Chat::ToggleAttachment(big_offer.id));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            m.conversation()
                .rows
                .iter()
                .skip(rows_before)
                .any(|r| r.caption.english == "Conversation notice")
        })
        .await;
    assert_eq!(
        last_row(&h, &model, "Conversation notice", Language::Korean).as_deref(),
        Some(
            "첨부하지 않음 · big.sim.toml · 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트"
        )
    );
    assert_eq!(
        last_row(&h, &model, "Conversation notice", Language::English).as_deref(),
        Some(
            "Not attached · big.sim.toml · Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes"
        )
    );
    h.settle();
    assert_eq!(attached(&h, &panel).len(), 2);

    // The copies the agent gets.
    send(&mut h, &panel, Chat::Submit("review".into()));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| !m.conversation().permissions.is_empty())
        .await;
    let root = scratch.root().join("local").join("conversations");
    let session = fs::read_dir(&root).unwrap().next().unwrap().unwrap().path();
    let edits = session.join("edits");
    let header = format!(
        "# hbstudio: lines 4-5 of example.hbt (test Review, step Delay), base {}. The lines below this one take the place of those lines. Keep this line as it is.\n",
        digest(BEFORE).as_str()
    );
    let step_copy = edits.join("example.lines-4-5.hbt");
    assert_eq!(
        String::from_utf8(fs::read(&step_copy).unwrap()).unwrap(),
        format!("{header}  step Delay\n    wait 1 ms\n")
    );
    let other_copy = edits.join("other.hbt");
    assert_eq!(fs::read(&other_copy).unwrap(), OTHER);
    fs::write(
        &step_copy,
        format!("{header}  step Delay\n    wait 2 ms\n").as_bytes(),
    )
    .unwrap();
    let other_edited = b"uses supply main\n\ntest Other\n  step Wait\n    wait 3 ms\n";
    fs::write(&other_copy, other_edited).unwrap();
    let token = model.read_with(&h.cx, |m, _| m.conversation().permissions[0].token);
    send(&mut h, &panel, Chat::Select(token, "once".into()));
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            !m.review().rows.is_empty() || matches!(m.conversation().phase, Phase::Unavailable(_))
        })
        .await;
    h.settle();

    // The step copy is reviewed as the whole document, and the unopened file waits for a tab.
    let basis = model.read_with(&h.cx, |m, _| m.review());
    let row_of = |basis: &hbs_assist::ReviewSnapshot, copy: &str| {
        basis
            .rows
            .iter()
            .position(|r| r.unit.is_some() && basis.files[r.file].name.as_ref() == copy)
            .unwrap_or_else(|| panic!("no row of {copy}: {:?}", basis.rows))
    };
    let step_row = row_of(&basis, "example.lines-4-5.hbt");
    let step_file = &basis.files[basis.rows[step_row].file];
    let reviewed = step_file.comparison.as_ref().unwrap();
    assert_eq!(reviewed.base().base.as_bytes(), BEFORE);
    let after = String::from_utf8(BEFORE.to_vec()).unwrap().replacen(
        "    wait 1 ms\n",
        "    wait 2 ms\n",
        1,
    );
    assert_eq!(reviewed.base().target.as_bytes(), after.as_bytes());
    review.update(&mut h.cx, |_, cx| {
        cx.emit(ReviewAction::AcceptAll {
            basis: basis.clone(),
        })
    });
    model
        .condition::<AssistEvent>(&h.cx, |m, _| last_row_is_open_refusal(m))
        .await;
    assert_eq!(
        last_row(&h, &model, "Conversation notice", Language::Korean).as_deref(),
        Some("쓸 수 없음(파일을 열어야 수락할 수 있음) · other.hbt")
    );
    assert_eq!(
        docs.read_with(&h.cx, |d, _| d.snapshot(id).unwrap().text.clone())
            .as_bytes(),
        BEFORE
    );
    review.update(&mut h.cx, |_, cx| {
        cx.emit(ReviewAction::Accept {
            basis: basis.clone(),
            row: step_row,
            confirmed: false,
        })
    });
    model
        .condition::<AssistEvent>(&h.cx, |m, _| !Arc::ptr_eq(&m.review(), &basis))
        .await;
    h.settle();
    assert_eq!(
        docs.read_with(&h.cx, |d, _| d.snapshot(id).unwrap().text.clone())
            .as_bytes(),
        after.as_bytes()
    );
    assert_eq!(fs::read(&path).unwrap(), BEFORE);

    // The step's document changed: its chip is stale and says so.
    let chips = attached(&h, &panel);
    assert!(chips[0].stale && chips[0].step.is_some(), "{chips:?}");
    assert!(!chips[1].stale);
    let mut main = h.main_window();
    main.draw();
    let stale: &'static str = Box::leak(
        format!("status:{}:낡음", hbs_ui::icons::Icon::Refresh.file_name()).into_boxed_str(),
    );
    assert!(main.cx.debug_bounds(stale).is_some());
    drop(main);

    // A tab opens the unopened file with the bytes the copy was made of: its fragment is
    // accepted into that document.
    h.update(|a, cx| a.open_document(&other, NavTarget::Start, cx));
    h.settle();
    let other_id = crate::start::document_at(&h, &other).unwrap();
    let basis = model.read_with(&h.cx, |m, _| m.review());
    let other_row = row_of(&basis, "other.hbt");
    review.update(&mut h.cx, |_, cx| {
        cx.emit(ReviewAction::Accept {
            basis: basis.clone(),
            row: other_row,
            confirmed: false,
        })
    });
    model
        .condition::<AssistEvent>(&h.cx, |m, _| !Arc::ptr_eq(&m.review(), &basis))
        .await;
    h.settle();
    assert_eq!(
        docs.read_with(&h.cx, |d, _| d.snapshot(other_id).unwrap().text.clone())
            .as_bytes(),
        other_edited
    );
    assert_eq!(fs::read(&other).unwrap(), OTHER);
    assert!(!attached(&h, &panel)[1].stale);

    // The stale step range is not sent; it is named with the state word.
    assert!(
        model.read_with(&h.cx, |m, _| m
            .review()
            .rows
            .iter()
            .all(|r| r.unit.is_none())),
        "every proposed fragment was accepted"
    );
    let before = model.read_with(&h.cx, |m, _| m.conversation().rows.len());
    send(&mut h, &panel, Chat::Submit("again".into()));
    let rows = model.read_with(&h.cx, |m, _| m.conversation().rows.clone());
    let refused = rows
        .iter()
        .skip(before)
        .find(|r| r.caption.english == "Conversation notice")
        .expect("the stale range is refused");
    assert_eq!(
        refused.body_in(Language::Korean).as_ref(),
        "example.hbt · 낡음 · 다시 첨부하세요"
    );
    assert_eq!(
        refused.body_in(Language::English).as_ref(),
        "example.hbt · Stale · attach it again"
    );
    assert!(matches!(
        model.read_with(&h.cx, |m, _| m.conversation().phase.clone()),
        Phase::Ready(_)
    ));

    send(&mut h, &panel, Chat::Close);
    model
        .condition::<AssistEvent>(&h.cx, |m, _| match &m.conversation().phase {
            Phase::Closed => true,
            Phase::Unavailable(e) => panic!("{}", e.text(Language::English)),
            _ => false,
        })
        .await;
    assert_eq!(fs::read_dir(root).unwrap().count(), 0);
    drop(h);
    scratch.finish();
}

/// The last row is the refusal of an accept whose file no tab has open.
fn last_row_is_open_refusal(m: &hbs_assist::Assist) -> bool {
    m.conversation().rows.back().is_some_and(|r| {
        r.caption.english == "Conversation notice"
            && r.body_in(Language::English)
                .starts_with("Unavailable (open the file to accept)")
    })
}
