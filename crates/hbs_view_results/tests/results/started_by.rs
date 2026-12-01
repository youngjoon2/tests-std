//! Contract 59, 8 (ADR 0045; package AIC-R): who started a run, in the results view and the
//! history, in the words of ux 3 (`시작 · AI 에이전트 · <이름> · <승인>`), and the export judgment
//! given one record. The hand record `fixtures/s10/control/agent-started.run.jsonl` (an AI
//! operation started it) and its source `fixtures/s9/operator/answered.run.jsonl` (no member) are
//! put in run folders and opened from disk.
use super::fx_ui2e::{all_rows, has, open_record, record_folder};
use super::*;
use hbs_record::started_by::{AgentApproval, AgentName, StartedBy, StartedByRecord};
use hbs_ui::icons::Icon;
use hbs_view_results::RecordAction;

const AGENT: &str = include_str!("../../../../fixtures/s10/control/agent-started.run.jsonl");
const ANSWERED: &str = include_str!("../../../../fixtures/s9/operator/answered.run.jsonl");
/// The masked members of the hand headers as a run writes them, by hand: the folder's run and
/// time, and a kind of path the reader takes.
const READABLE: &str = include_str!("../../../../fixtures/s9/operator/readable.cases");
/// The test file of both records and the name of its copy in the record folders' `inputs`.
const TEST: &[u8] = include_bytes!("../../../../fixtures/s9/operator/project/tests/answered.hbt");
const TEST_COPY: &str = "77ca94c01223050bc15055bb0a9d59796b48c8ffe00c5c97ef30e4fc0ba17fb7";
const LANGUAGES: [hbs_ui::UiLanguage; 2] =
    [hbs_ui::UiLanguage::Korean, hbs_ui::UiLanguage::English];

/// `record` with its masked members written as `READABLE` gives them, its run `run`.
fn readable(record: &str, run: &str) -> String {
    let mut lines = READABLE.lines();
    assert_eq!(lines.next(), Some("hbs-readable-header 1"));
    lines
        .fold(record.to_owned(), |record, case| {
            let (masked, written) = case
                .split_once('\t')
                .unwrap_or_else(|| panic!("a case of two members: {case}"));
            assert!(record.contains(masked), "{masked}");
            record.replace(masked, written)
        })
        .replacen("\"00000001\"", &format!("\"{run}\""), 1)
}

/// The run folder `<root>\20260101T000000Z-<run>` of `record`, with the copy of its test file.
fn run_folder(root: &Path, run: &str, record: &str) -> std::path::PathBuf {
    fs::create_dir_all(root.join("inputs")).unwrap_or_else(|e| panic!("{e}"));
    fs::write(root.join("inputs").join(TEST_COPY), TEST).unwrap_or_else(|e| panic!("{e}"));
    record_folder(root, run, &readable(record, run))
}

/// The started-by row of ux 3 in `lang`, and its first words.
fn words(lang: hbs_ui::UiLanguage, name: &str, approval: (&str, &str)) -> (String, &'static str) {
    match lang {
        hbs_ui::UiLanguage::Korean => (
            format!("시작 · AI 에이전트 · {name} · {}", approval.1),
            "시작 · ",
        ),
        _ => (
            format!("Started · AI agent · {name} · {}", approval.0),
            "Started · ",
        ),
    }
}

/// Shows `record` as the view shows a record it was given, in the window's language.
fn shown_in(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>, record: RunResults) {
    v.update(|w, cx| {
        view.update(cx, |r, cx| {
            r.show(Path::new("C:/example/run").into(), Arc::new(record), w, cx)
        })
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(v);
}

/// The icon of the drawn row `label`, the rows scrolled to their start.
fn icon_of(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>, label: &str) -> Icon {
    v.update(|w, cx| view.read(cx).detail_focus_handle(cx).focus(w, cx));
    v.simulate_keystrokes("end");
    draw(v);
    v.update(|_, cx| {
        view.read(cx)
            .frame()
            .detail_rows
            .iter()
            .find(|row| row.label.as_deref() == Some(label))
            .and_then(|row| row.icon)
    })
    .unwrap_or_else(|| panic!("no drawn row {label}"))
}

/// Acceptance 5 (package AIC-R): the record an AI operation started shows
/// `시작 · AI 에이전트 · Claude · 허용됨` (both languages, Info) right after the rows of its
/// header's context, and its history row ends with it; its source record, which has no member,
/// shows no such row and no part of its history row says who started it, neither a person nor
/// the command line. The two records show the same rows but that one and the first (their run
/// folders differ). The slips: the row missing, put in another place, worded otherwise or with
/// another icon, a row made up for a record without the member, a history row that drops it.
#[gpui::test]
fn the_record_of_a_run_an_ai_operation_started_says_so_and_its_source_says_nothing(
    cx: &mut TestAppContext,
) {
    let root = hbs_testkit::scratch_dir("results-started-by");
    let agent = run_folder(&root.join("agent"), "00000001", AGENT);
    let person = run_folder(&root.join("person"), "00000001", ANSWERED);
    let history = root.join("history");
    run_folder(&history, "00000001", AGENT);
    run_folder(&history, "00000002", ANSWERED);
    for lang in LANGUAGES {
        let (started, head) = words(lang, "Claude", ("Allowed", "허용됨"));
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &agent);
        let rows = all_rows(&mut v, &view);
        let at = rows
            .iter()
            .position(|row| *row == started)
            .unwrap_or_else(|| panic!("{lang:?} {started}: {rows:#?}"));
        assert_eq!(
            rows.iter().filter(|row| row.starts_with(head)).count(),
            1,
            "{lang:?}: {rows:#?}"
        );
        let pack = match lang {
            hbs_ui::UiLanguage::Korean => "팩 · std 0.7.1 · 제품 자리(확인됨)",
            _ => "Pack · std 0.7.1 · Product location (verified)",
        };
        assert_eq!(rows[at - 1], pack, "{lang:?}: {rows:#?}");
        assert_eq!(icon_of(&mut v, &view, &started), Icon::Info);

        // A view shows the record it was asked for: the source record in a view of its own.
        let (mut other, source_view, source_services) = crate::support::open_in(cx, lang);
        open_record(&mut other, &source_services, &person);
        let source = all_rows(&mut other, &source_view);
        assert!(
            source.iter().all(|row| !row.starts_with(head)),
            "{lang:?}: {source:#?}"
        );
        let mut without = rows.clone();
        without.remove(at);
        assert_eq!(
            without
                .iter()
                .filter(|s| !s.starts_with(lang.label("Folder · ", "폴더 · ")))
                .skip(1)
                .collect::<Vec<_>>(),
            source
                .iter()
                .filter(|s| !s.starts_with(lang.label("Folder · ", "폴더 · ")))
                .skip(1)
                .collect::<Vec<_>>(),
            "{lang:?}"
        );

        v.update(|_, cx| {
            services
                .runs()
                .update(cx, |r, cx| r.read_history(&history, cx))
        })
        .unwrap_or_else(|e| panic!("{e:?}"));
        draw(&mut v);
        draw(&mut v);
        let frame = v.update(|_, cx| view.read(cx).frame());
        let mut full = |run: &str| {
            frame
                .history_rows
                .iter()
                .filter_map(|row| v.update(|_, cx| view.read(cx).history_tooltip(row.index)))
                .find(|text| text.contains(&format!("-{run}")))
                .unwrap()
        };
        let (of_agent, of_person) = (full("00000001"), full("00000002"));
        assert!(of_agent.ends_with(&format!(" · {started}")), "{of_agent}");
        assert!(!of_person.contains(head), "{lang:?}: {of_person}");
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Every agent and approval in the words of ux 3's AI operation approval axis, both languages;
/// `승인 없이 진행` with the Warning icon, the others Info. A member this version does not read is
/// `시작 · 이 버전이 모르는 값 <원문>`, the member's text as the record holds it, drawn with the Info
/// icon (`hbs_view_results.md` 「AI 조작」) in both languages. The slips: an approval worded with
/// another word of the axis or a spelling, the agent's spelling for its name, the Warning icon
/// lost or put on every row, an unknown member dropped or shown as a known one, the unknown
/// member's row drawn with another icon.
#[gpui::test]
fn each_agent_and_approval_and_a_member_this_version_does_not_read_have_their_words(
    cx: &mut TestAppContext,
) {
    let base = fixtures::pass_results();
    let shown = |by: StartedByRecord| {
        let mut header = base.header().clone();
        header.started_by = Some(by);
        RunResults::new(
            Arc::new(header),
            Arc::new(base.result().clone()),
            RecordedDetails::default(),
            Arc::from([]),
            Arc::from([]),
        )
    };
    let approvals = [
        (AgentApproval::Asked, ("Allowed", "허용됨"), Icon::Info),
        (
            AgentApproval::KindAllowed,
            ("Always allowed (this conversation)", "늘 허용(이 대화)"),
            Icon::Info,
        ),
        (
            AgentApproval::WithoutApproval,
            ("Proceeded without approval", "승인 없이 진행"),
            Icon::Warning,
        ),
    ];
    for lang in LANGUAGES {
        let (mut v, view, _) = crate::support::open_in(cx, lang);
        for (agent, name) in [
            (AgentName::Claude, "Claude"),
            (AgentName::Codex, "Codex"),
            (AgentName::Copilot, "Copilot"),
        ] {
            for (approval, approval_words, icon) in approvals {
                let (started, _) = words(lang, name, approval_words);
                shown_in(
                    &mut v,
                    &view,
                    shown(StartedByRecord::Read(StartedBy::Agent { agent, approval })),
                );
                assert_eq!(icon_of(&mut v, &view, &started), icon, "{lang:?} {started}");
                // BB3-UI F9: the line is the record's words whole, drawn across the row, not
                // cut again at its first separator into a key and a value.
                let whole: &'static str =
                    Box::leak(hbs_ui::text_selector(&started).into_boxed_str());
                assert!(v.debug_bounds(whole).is_some(), "{lang:?} {started}");
            }
        }
        let text = "the member's text as the record holds it";
        shown_in(
            &mut v,
            &view,
            shown(StartedByRecord::Unrecognized(text.to_owned())),
        );
        let unknown = match lang {
            hbs_ui::UiLanguage::Korean => format!("시작 · 이 버전이 모르는 값 {text}"),
            _ => format!("Started · Value unknown to this version {text}"),
        };
        let rows = all_rows(&mut v, &view);
        assert!(has(&rows, &unknown), "{lang:?}: {rows:#?}");
        assert_eq!(
            icon_of(&mut v, &view, &unknown),
            Icon::Info,
            "{lang:?} {unknown}"
        );
        let whole: &'static str = Box::leak(hbs_ui::text_selector(&unknown).into_boxed_str());
        assert!(v.debug_bounds(whole).is_some(), "{lang:?} {unknown}");
    }
}

/// Acceptance 6 (package AIC-R): the export judgment given one record (`ResultsView::export_reason`)
/// gives the reasons of the three export buttons: `고른 기록 없음` without a record, none for a
/// record whether it is the selected one or not (a record that did not end is exported, and says
/// so, BB-FG), `기록을 내보내는 중` for any record while an export of the view is under way. The
/// slips: a second judgment that differs from the buttons', one bound to the selected record
/// (the given record's own reason ignored), a reason made up for a record that did not end.
#[gpui::test]
fn the_export_judgment_given_a_record_says_what_the_buttons_say(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-export-reason");
    let agent = run_folder(&root, "00000001", AGENT);
    let given = fixtures::pass_results();
    let mut result = given.result().clone();
    result.complete = false;
    let unended = RunResults::new(
        Arc::new(given.header().clone()),
        Arc::new(result),
        RecordedDetails::default(),
        Arc::from([]),
        Arc::from([]),
    );
    let (mut v, view, services) = crate::support::open(cx);
    let exports = [
        RecordAction::ExportJunit,
        RecordAction::ExportCsv,
        RecordAction::ExportLines,
    ];
    let reasons = |v: &mut VisualTestContext, record: Option<&RunResults>| {
        v.update(|_, cx| {
            let view = view.read(cx);
            (
                exports.map(|action| view.action_reason(action).map(|r| r.korean)),
                view.export_reason(record).map(|r| r.korean),
            )
        })
    };
    let none = Some("고른 기록 없음");
    assert_eq!(reasons(&mut v, None), ([none; 3], none));
    assert_eq!(reasons(&mut v, Some(&given)), ([none; 3], None));
    assert_eq!(reasons(&mut v, Some(&unended)), ([none; 3], None));

    open_record(&mut v, &services, &agent);
    assert_eq!(reasons(&mut v, Some(&given)), ([None; 3], None));
    assert_eq!(reasons(&mut v, Some(&unended)), ([None; 3], None));
    assert_eq!(reasons(&mut v, None).1, none);

    let done = v.update(|_, cx| view.update(cx, |r, cx| r.perform(RecordAction::ExportJunit, cx)));
    draw(&mut v);
    assert!(done.is_ok(), "{done:?}");
    assert!(v.did_prompt_for_new_path());
    let exporting = Some("기록을 내보내는 중");
    assert_eq!(reasons(&mut v, Some(&given)), ([exporting; 3], exporting));
    assert_eq!(reasons(&mut v, None).1, none);
    v.simulate_new_path_selection(|_| None);
    draw(&mut v);
    assert_eq!(reasons(&mut v, Some(&unended)), ([None; 3], None));
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
