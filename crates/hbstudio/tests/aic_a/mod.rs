//! Package AIC-A (fix round 1, A2; contract 59, 4.4 (b)): a new file an AI operation proposes
//! goes through the change review as the review's rows do. The test plays the operation server
//! on the conversation's real pipe (`fixtures/s10/control/import-proposal.operate`) and the
//! operation's own assembly (`import_test` is package AIC-P's): it makes the cards perform and
//! gives the converted files to `Assist::propose_new_file`. The analysis is the review's own,
//! made by the assembly over the open project (the std pack, the DUT profile `ecu_a`).

use crate::scenario::run_title;
use crate::support::{AppHarness, ScratchApp};
use gpui::{Entity, TestAppContext};
use hbs_assist::{
    Agent, AgentInputs, Assist, AssistEvent, CodexPaths, Language,
    operate::{CardAnswer, CardState, Channel, ChannelState, Link, NewFileProposal},
};
use hbs_runs::reviewed_input::RunImpact;
use hbs_text::TextDocument;
use hbs_view_review::ReviewAction;
use hbs_workspace::Target;
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
    sync::Arc,
    time::Duration,
};

const REFERENCE: &str = include_str!("../../../../fixtures/s10/control/import-proposal.operate");
const REFERENCE_SECRET: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
/// A converted test that energizes the supply: a new energizing line.
const RISKY: &[u8] = b"uses supply main\n\ntest Old supply\n  step Power\n    main.set voltage=12V limit=1A\n    main.on\n  teardown\n    main.off\n";
/// A converted test that only waits.
const QUIET: &[u8] = b"test Quiet\n  step Wait\n    wait 1 ms\n";

/// The pipe's client in the operation server's place.
pub(crate) struct Server {
    reader: Option<BufReader<fs::File>>,
    writer: fs::File,
}
impl Server {
    fn send(&mut self, line: &str) {
        self.writer.write_all(line.as_bytes()).unwrap();
        self.writer.write_all(b"\n").unwrap();
    }
    async fn read(&mut self) -> String {
        crate::support::pipe::read(&mut self.reader, |reader| {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            line.trim_end_matches('\n').to_owned()
        })
        .await
    }
}

/// The reference's `p>` lines.
fn sent() -> Vec<&'static str> {
    REFERENCE
        .lines()
        .filter_map(|line| line.strip_prefix("p> "))
        .collect()
}

fn text(bytes: &[u8]) -> Arc<TextDocument> {
    Arc::new(TextDocument::parse(bytes).unwrap())
}

/// The conversation's notices, as the person reads them.
pub(crate) fn notices(h: &AppHarness, model: &Entity<Assist>) -> Vec<String> {
    model.read_with(&h.cx, |m, _| {
        m.conversation()
            .rows
            .iter()
            .filter(|row| row.caption.english == "Conversation notice")
            .map(|row| row.body_in(Language::Korean).to_string())
            .collect()
    })
}

/// The source the imports of these tests name, `legacy/old.csv` (contract 59, 3.2): there, and a
/// CSV by its name, so the assembly's check takes it (an argument whose file is not there is not
/// available before any approval, review BB3-FN F5), but not UTF-8, so the assembly's own
/// conversion does not perform.
pub(crate) const UNREADABLE_SOURCE: (&str, &[u8]) = ("legacy/old.csv", b"\xff\xfe EXAMPLE\n");

/// The card `card` of an `import_test` to `target`: requested on the pipe, checked available by
/// the assembly (package AIC-P), then, once `meanwhile` ran, allowed by the person, and in the
/// same step the test's own proposal of `bytes` for it: the project's `legacy/old.csv` is
/// [`UNREADABLE_SOURCE`], so the assembly's own conversion does not perform and ends the card
/// (or its check right before it does, when `meanwhile` made the target there), and the test's
/// proposal stands (the review's path of a new file is what this test sees; the import's own is
/// `aic_p`'s).
pub(crate) async fn importing(
    h: &mut AppHarness,
    model: &Entity<Assist>,
    server: &mut Server,
    card: u64,
    target: &str,
    bytes: &[u8],
    meanwhile: impl FnOnce(),
) {
    let request = sent()[1]
        .replace("op:2", &format!("op:{}", card + 1))
        .replace("tests/old.hbt", target);
    server.send(&request);
    model
        .condition::<AssistEvent>(&h.cx, move |m, _| {
            m.operations()
                .cards
                .iter()
                .any(|c| c.number == card && matches!(c.state, CardState::AwaitingApproval))
        })
        .await;
    meanwhile();
    let proposal = NewFileProposal {
        card,
        target: target.into(),
        text: text(bytes),
        source: "legacy/old.csv".into(),
    };
    model.update(&mut h.cx, |m, cx| {
        m.answer_card(card, CardAnswer::Allow, cx).unwrap();
        m.propose_new_file(proposal, cx).unwrap();
    });
    model
        .condition::<AssistEvent>(&h.cx, move |m, _| {
            m.operations()
                .cards
                .iter()
                .any(|c| c.number == card && matches!(c.state, CardState::Ended(_)))
        })
        .await;
    // The answer goes out to the pipe (the model's background task writes it): read it so that
    // the next request is the server's next.
    h.settle();
    let ended = model.read_with(&h.cx, |m, _| {
        m.operations()
            .cards
            .iter()
            .find(|c| c.number == card)
            .map(|c| c.state.clone())
    });
    assert!(
        matches!(
            ended,
            Some(CardState::Ended(ref outcome))
                if matches!(
                    **outcome,
                    hbs_assist::operate::Outcome::CouldNotPerform { .. }
                        | hbs_assist::operate::Outcome::Unavailable { .. }
                )
        ),
        "{ended:?}"
    );
    let answered = server.read().await;
    assert!(!answered.is_empty(), "the card's answer on the pipe");
}

/// The conversation of `model` with its operation channel open and a turn begun; the test is
/// the operation server on the channel's real pipe (`import-proposal.operate`'s greeting).
pub(crate) async fn operating(h: &mut AppHarness, model: &Entity<Assist>) -> Server {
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
    let pipe = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&ticket.pipe)
        .unwrap();
    let mut server = Server {
        writer: pipe.try_clone().unwrap(),
        reader: Some(BufReader::new(pipe)),
    };
    server.send(&sent()[0].replace(REFERENCE_SECRET, &ticket.secret));
    let greeted = REFERENCE
        .lines()
        .find_map(|line| line.strip_prefix("p< "))
        .unwrap();
    assert_eq!(server.read().await, greeted);
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            matches!(m.operations().channel, ChannelState::Open { .. })
        })
        .await;
    model.update(&mut h.cx, |m, cx| {
        m.begin_prompt("import".into(), cx).unwrap()
    });
    server
}

/// Acceptance 3 of the fix round: in the order of `import-proposal.operate` the review gets a
/// new file row and no file is written; before its analysis it is not acceptable (never shown
/// risk-free); the real analysis makes an energizing file a row of its own confirmation, out of
/// "모두 수락", and a quiet file part of it; a target that is there already is refused with its
/// cause. The rows are drawn in the review (`새 파일 {경로}` and the source line). "모두 수락"
/// writes the quiet file and opens its tab; the risky one is refused without the person's
/// confirmation, refused again when a file was made at its place meanwhile (that file keeps its
/// bytes, and the row shows from then on that the file is there: package AIC-STALE), and, once a
/// scan saw the file go, written with the confirmation, its energizing line then listed for the
/// next run's confirmation. Rejecting a proposal writes nothing. Catches a proposal written
/// before the person accepts it, an unanalysed or risky proposal in "모두 수락", a write over a
/// file, a refused accept whose row still shows the analysis it no longer is, a written file
/// whose tab does not open, a raised line the next run does not confirm, and a rejected proposal
/// written.
#[gpui::test]
async fn a_new_file_goes_through_the_review_and_is_written_new_on_accept(cx: &mut TestAppContext) {
    if hbs_testkit::supervise(
        "aic_a::a_new_file_goes_through_the_review_and_is_written_new_on_accept",
        hbs_testkit::Limits {
            case: Duration::from_secs(65),
            reap: Duration::from_secs(15),
        },
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let scratch = ScratchApp::new("aic-a-new-file");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::operation_install(&scratch, None);
    let project = scratch.root().join("import-project");
    let existing = format!("{}.hbt", "EXAMPLE_WIDE_".repeat(8));
    scratch.write(&project.join(UNREADABLE_SOURCE.0), UNREADABLE_SOURCE.1);
    fs::create_dir_all(project.join("tests")).unwrap();
    let dut = project.join("ecu_a.dut.toml");
    let profiles = hbs_workspace::fixtures::example_project().join("duts");
    for name in ["ecu_a.dut.toml", "ecu_a.sim.toml"] {
        scratch.write(&project.join(name), &fs::read(profiles.join(name)).unwrap());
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
    });
    h.settle();
    let (review, model, docs, runs) = h.read(|a, _| {
        (
            a.review_panel().unwrap(),
            a.models().assist().clone(),
            a.models().documents().clone(),
            a.models().runs().unwrap().clone(),
        )
    });

    // The conversation and its channel; the test is the operation server.
    let mut server = operating(&mut h, &model).await;

    // Card 1 proposes the energizing file; before the analysis it is not acceptable.
    importing(
        &mut h,
        &model,
        &mut server,
        1,
        "tests/old.hbt",
        RISKY,
        || {},
    )
    .await;
    let old = project.join("tests").join("old.hbt");
    assert!(!old.exists(), "a proposal writes no file");
    model
        .condition::<AssistEvent>(&h.cx, |m, _| m.review().new_files[0].analysed)
        .await;
    let analysed = model.read_with(&h.cx, |m, _| m.review().new_files[0].clone());
    assert!(
        analysed.selectable && analysed.individual,
        "{:?}",
        analysed.notes
    );
    assert!(
        analysed
            .notes
            .iter()
            .any(|(note, _)| note.english == "More energizing actions"),
        "{:?}",
        analysed.notes
    );

    // Card 2 proposes a quiet file, card 3 a file made there after its check (a target there
    // at the check is not available, review BB3-FN F5).
    importing(
        &mut h,
        &model,
        &mut server,
        2,
        "tests/quiet.hbt",
        QUIET,
        || {},
    )
    .await;
    let there = project.join(&existing);
    importing(&mut h, &model, &mut server, 3, &existing, QUIET, || {
        fs::write(&there, QUIET).unwrap()
    })
    .await;
    model
        .condition::<AssistEvent>(&h.cx, |m, _| {
            m.review().new_files.iter().all(|f| f.analysed)
        })
        .await;
    let basis = model.read_with(&h.cx, |m, _| m.review());
    let quiet = &basis.new_files[1];
    assert!(quiet.selectable && !quiet.individual, "{:?}", quiet.notes);
    let there = &basis.new_files[2];
    assert!(!there.selectable);
    assert_eq!(there.notes[0].0.english, "File already exists");
    assert!(basis.bulk_available);

    // Drawn in the review: the rows, and the source line of the chosen one.
    run_title(&mut h, "검토: 변경 열기");
    h.settle();
    let mut window = h.main_window();
    window.draw();
    for row in ["새 파일 tests/old.hbt", "새 파일 tests/quiet.hbt"] {
        assert!(
            window
                .cx
                // The selector lives as long as the test's window asks for it.
                .debug_bounds(Box::leak(hbs_ui::text_selector(row).into_boxed_str()))
                .is_some(),
            "{row} is drawn"
        );
    }
    let finding = window
        .cx
        .debug_bounds("text:파일이 이미 있음")
        .expect("the third, unselected file discloses its own first finding");
    let name = window
        .cx
        .debug_bounds(Box::leak(
            hbs_ui::text_selector(&format!("새 파일 {existing}")).into_boxed_str(),
        ))
        .unwrap();
    let row = review.read_with(&window.cx, |p, cx| {
        p.list()
            .read(cx)
            .frame()
            .painted
            .into_iter()
            .find(|(index, _)| *index == basis.rows.len() + 2)
            .unwrap()
            .1
    });
    assert!(
        name.right() <= finding.left()
            && finding.right() <= row.right()
            && finding.top() >= row.top()
            && finding.bottom() <= row.bottom(),
        "a long path must leave the first finding fully visible: {name:?} {finding:?} {row:?}"
    );
    let entry = basis.rows.len() + 1;
    review.update(&mut window.cx, |p, cx| {
        p.list().update(cx, |l, cx| l.select(entry, cx).unwrap())
    });
    window.draw();
    let drawn = review.read_with(&window.cx, |p, _| p.painted_text());
    assert!(
        drawn
            .iter()
            .any(|s| s.as_ref() == "AI 조작 카드 2 · 가져오기 legacy/old.csv"),
        "{drawn:?}"
    );

    // "모두 수락": the quiet file only, written new with its tab.
    review.update(&mut h.cx, |_, cx| {
        cx.emit(ReviewAction::AcceptAll {
            basis: basis.clone(),
        })
    });
    model
        .condition::<AssistEvent>(&h.cx, |m, _| m.review().new_files.len() == 2)
        .await;
    h.settle();
    let quiet_path = project.join("tests").join("quiet.hbt");
    assert_eq!(fs::read(&quiet_path).unwrap(), QUIET);
    assert!(!old.exists(), "a risky proposal is not in 모두 수락");
    // The path of the open document of the project file `tests/<name>`, if a tab has it open.
    let open = |h: &AppHarness, name: &str| {
        let relative = Path::new("tests").join(name);
        h.cx.read(|cx| {
            let docs = docs.read(cx);
            docs.ids()
                .into_iter()
                .filter_map(|id| docs.snapshot(id))
                .find(|s| s.path.ends_with(&relative))
                .map(|s| s.path.clone())
        })
    };
    assert!(
        open(&h, "quiet.hbt").is_some(),
        "the written file opens in a tab"
    );

    // The risky file: not without the person's own confirmation; not over a file made
    // meanwhile; written with the confirmation.
    let accept = |h: &mut AppHarness, confirmed: bool| {
        let basis = model.read_with(&h.cx, |m, _| m.review());
        let row = basis.rows.len();
        assert_eq!(basis.new_files[0].target.as_ref(), "tests/old.hbt");
        review.update(&mut h.cx, |_, cx| {
            cx.emit(ReviewAction::Accept {
                basis,
                row,
                confirmed,
            })
        });
        h.settle();
    };
    let told = notices(&h, &model).len();
    accept(&mut h, false);
    assert!(!old.exists());
    assert_eq!(notices(&h, &model).len(), told + 1);
    fs::write(&old, b"EXAMPLE another program's file\n").unwrap();
    accept(&mut h, true);
    assert_eq!(fs::read(&old).unwrap(), b"EXAMPLE another program's file\n");
    assert_eq!(
        notices(&h, &model).last().map(String::as_str),
        Some("파일이 이미 있음 tests/old.hbt")
    );
    // The accept's analysis found the file: the row shows it from then on (package AIC-STALE).
    let row = model.read_with(&h.cx, |m, _| m.review().new_files[0].clone());
    assert!(!row.selectable && !row.stale, "{:?}", row.notes);
    assert_eq!(row.notes[0].0.english, "File already exists");
    // Once the app learns the file went (a scan), the row is analysed again and accepted.
    fs::remove_file(&old).unwrap();
    h.update(|a, cx| a.models().project().update(cx, |p, cx| p.rescan(cx)))
        .unwrap();
    h.settle();
    let row = model.read_with(&h.cx, |m, _| m.review().new_files[0].clone());
    assert!(
        row.selectable && row.individual && !row.stale,
        "{:?}",
        row.notes
    );
    accept(&mut h, true);
    model
        .condition::<AssistEvent>(&h.cx, |m, _| m.review().new_files.len() == 1)
        .await;
    h.settle();
    assert_eq!(fs::read(&old).unwrap(), RISKY);
    let opened = open(&h, "old.hbt").unwrap_or_else(|| panic!("the written file opens in a tab"));
    let written = text(RISKY);
    let profile = text(&fs::read(&dut).unwrap());
    let file = |at: &Path, text: &TextDocument| hbs_runs::RunInputFile {
        path: at.into(),
        digest: hbs_assist::proposal::digest(text),
    };
    let request = hbs_runs::RunRequest {
        target: hbs_runs::RunTarget::Simulated,
        file: file(&opened, &written),
        scope: hbs_runs::RunScope::File,
        profile_chain: Arc::from([file(&dut, &profile)]),
        inputs: Arc::from([file(&opened, &written), file(&dut, &profile)]),
        input_digest: hbs_assist::proposal::digest(&written),
        out: project.join("runs").into(),
    };
    let shown = runs
        .update(&mut h.cx, |r, _| r.run_review(&request, false))
        .unwrap_or_else(|| panic!("the next run skipped the accepted energizing line"));
    let lines: Vec<_> = shown
        .entries
        .iter()
        .flat_map(|(entry, _)| entry.lines.iter())
        .map(|l| (l.line.get(), l.text.as_ref(), l.impact))
        .collect();
    assert!(
        lines.contains(&(6, "    main.on", RunImpact::Energize)),
        "{lines:?}"
    );

    // Rejecting the last proposal writes nothing.
    let basis = model.read_with(&h.cx, |m, _| m.review());
    let row = basis.rows.len();
    assert!(model.update(&mut h.cx, |m, cx| m.reject_review(&basis, Some(row), cx)));
    h.settle();
    assert!(
        model
            .read_with(&h.cx, |m, _| m.review())
            .new_files
            .is_empty()
    );
    assert_eq!(fs::read(project.join(&existing)).unwrap(), QUIET);
    drop(server);
    drop(window);
    drop(h);
    scratch.finish();
}
