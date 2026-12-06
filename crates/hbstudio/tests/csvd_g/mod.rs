//! Package CSVD-G: the CSV draft import in the app (ADR 0056), through the assembly. The import
//! asks whether to take the whole CSV or a draft; the draft is written as a new `.hbt` and said
//! with its counts; its tab says how many lines did not convert; the problems panel and the
//! steps view show each such line with its original and its reason; its run is unavailable;
//! `편집기: 이 줄 다시 변환` and the quick fix convert a line again once the pack's map names its
//! command, and leave the text as it is with the reasons while it does not. No engine runs.

use std::fs;
use std::path::Path;

use gpui::TestAppContext;
use hbs_workspace::{DocumentId, EditMerge};

use crate::scenario::{
    caret_at, document_at, focus_view, line_id, line_start, menu_labels, notices, press, run_title,
    text,
};
use crate::support::{AppHarness, ScratchApp};

const WAIT_CSV: &str = include_str!("../../../../fixtures/s7/csv/wait.csv");
/// `wait.hbt` under the slot rules (ADR 0067), as `fixtures/s13/slot/csv/restated/` writes it.
const WAIT_HBT: &str = include_str!("../../../../fixtures/s13/slot/csv/restated/wait.hbt");
const PACK: &[u8] = include_bytes!("../../examples/uix/csv-pack.toml");
const PULSE_TYPE: &[u8] = include_bytes!("../../../../fixtures/s7/csv/pulse.type.toml");

/// The pack's map before: `Send` only.
const MAP_SEND: &str = "version = 1\n\n[[command]]\nnames = [\"Send\"]\nkind = \"action\"\ntype = \"example.pulse@1\"\nmember = \"write\"\nrole = \"fixed:input\"\nparams = {}\n";
/// The pack's map after: `Ping` too.
const MAP_PING: &str = "version = 1\n\n[[command]]\nnames = [\"Send\"]\nkind = \"action\"\ntype = \"example.pulse@1\"\nmember = \"write\"\nrole = \"fixed:input\"\nparams = {}\n\n[[command]]\nnames = [\"Ping\"]\nkind = \"action\"\ntype = \"example.pulse@1\"\nmember = \"write\"\nrole = \"fixed:input\"\nparams = {}\n";

/// The old CSV: a wait the std pack's map converts, and two rows no pack names.
const OLD_CSV: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Wait,waitTime=5,0,\n1,2,Ping,,0,핑\n1,3,Mystery,a=1,0,\n";
/// Its draft, by hand.
const OLD_DRAFT: &str = "test 1\n  on fail continue\n  step 1\n    wait 5 ms\n  step 2\n    unconverted unresolved '1,2,Ping,,0,핑'\n  step 3\n    unconverted unresolved '1,3,Mystery,a=1,0,'\n";
/// The draft once `Ping` converted again: the slot's line and the `uses` line its role needs.
const PING_CONVERTED: &str = "uses example.pulse input\ntest 1\n  on fail continue\n  step 1\n    wait 5 ms\n  step 2\n    # 핑\n    input.write\n  step 3\n    unconverted unresolved '1,3,Mystery,a=1,0,'\n";

/// The example project, the product place with the std pack and the pack `example` whose map is
/// `map`, the window in English, the folder open.
fn start(cx: &TestAppContext, scratch: &ScratchApp, map: &str) -> AppHarness {
    scratch.write(&scratch.settings_file(), b"language = 'en'\n");
    for (from, to) in [
        (
            hbs_workspace::fixtures::example_project(),
            scratch.project_root(),
        ),
        (
            hbs_workspace::fixtures::product_place(),
            scratch.product_place(),
        ),
    ] {
        crate::support::engine::copy_folder(&from, to).unwrap();
    }
    write_pack(scratch, map);
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    h
}

fn write_pack(scratch: &ScratchApp, map: &str) {
    let pack = scratch.product_place().join("example");
    for (file, bytes) in [
        ("pack.toml", PACK),
        ("pulse.type.toml", PULSE_TYPE),
        ("csv-map.toml", map.as_bytes()),
    ] {
        scratch.write(&pack.join(file), bytes);
    }
}

fn command(h: &mut AppHarness, id: &str) {
    let shell = crate::scenario::shell(h);
    h.main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command(id, w, cx)))
        .unwrap();
    h.settle();
}

/// `테스트 파일 가져오기` of `source`, the answer `keys` to the question how to import it (none
/// for a `.hbt`), and the new file `dest`.
fn import(h: &mut AppHarness, source: &Path, keys: &[&str], dest: &Path) {
    command(h, "hbstudio.test.import");
    h.cx.simulate_path_prompt_response(|_| Some(vec![source.to_owned()]));
    h.settle();
    h.main_window().draw();
    for key in keys {
        press(h, key);
        h.settle();
    }
    assert!(h.cx.did_prompt_for_new_path());
    h.cx.simulate_new_path_selection(|_| Some(dest.to_path_buf()));
    h.settle();
}

/// The mark the tab of `id` shows after its title.
fn mark(h: &AppHarness, id: DocumentId) -> Option<String> {
    let shell = crate::scenario::shell(h);
    h.read(|a, cx| {
        let tab = a.tab_of(id).unwrap();
        shell.read(cx).tab_mark(&tab).map(|mark| mark.to_string())
    })
}

/// The last notice's text.
fn last_notice(h: &AppHarness) -> String {
    notices(h)
        .last()
        .map(|(_, text)| text.clone())
        .unwrap_or_default()
}

/// AC 1 (strict bytes): a CSV the strict conversion converts imports as a draft with the bytes
/// of the strict import and no mark; the import of a `.hbt` asks nothing. The slips: a draft
/// with other bytes, a question for a `.hbt`, a summary without its counts, a mark on a file with
/// no `unconverted` line.
#[gpui::test]
fn a_csv_that_converts_imports_as_a_draft_with_the_strict_bytes(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("csvd-g-strict");
    let mut h = start(cx, &scratch, MAP_SEND);
    let source = scratch.root().join("wait.csv");
    scratch.write(&source, WAIT_CSV.as_bytes());
    let strict = scratch.project_path("tests/wait-strict.hbt");
    import(&mut h, &source, &["right", "enter"], &strict);
    let draft = scratch.project_path("tests/wait-draft.hbt");
    import(&mut h, &source, &["right", "right", "enter"], &draft);
    assert_eq!(fs::read(&strict).unwrap(), WAIT_HBT.as_bytes());
    assert_eq!(fs::read(&draft).unwrap(), WAIT_HBT.as_bytes());
    assert_eq!(
        last_notice(&h),
        format!(
            "Draft (0 unconverted lines) · {} · rows converted 2",
            draft.display()
        )
    );
    let id = document_at(&h, &draft);
    assert_eq!(mark(&h, id), None);
    // A CSV that names its time column `Timeout` is read as `WindowTime` (ADR 0066): the same
    // bytes, and the line `hbs convert` writes.
    let timeout = scratch.root().join("timeout.csv");
    scratch.write(
        &timeout,
        WAIT_CSV.replacen("WindowTime", "Timeout", 1).as_bytes(),
    );
    let read = scratch.project_path("tests/timeout.hbt");
    import(&mut h, &timeout, &["right", "enter"], &read);
    assert_eq!(fs::read(&read).unwrap(), WAIT_HBT.as_bytes());
    assert!(
        notices(&h).iter().any(|(_, text)| *text
            == format!("{} · header Timeout read as WindowTime", timeout.display())),
        "{:?}",
        notices(&h)
    );
    // A `.hbt` source asks nothing: the path window follows at once.
    let copy = scratch.project_path("tests/wait-copy.hbt");
    import(&mut h, &draft, &[], &copy);
    assert_eq!(fs::read(&copy).unwrap(), WAIT_HBT.as_bytes());
    // Cancel imports nothing and asks for no path.
    command(&mut h, "hbstudio.test.import");
    h.cx.simulate_path_prompt_response(|_| Some(vec![source.clone()]));
    h.settle();
    h.main_window().draw();
    press(&mut h, "escape");
    h.settle();
    assert!(!h.cx.did_prompt_for_new_path());
    drop(h);
    scratch.finish();
}

/// AC 1 to 5 through the app: the draft's bytes and counts, the tab's mark that follows the
/// count and goes with the last line, the line with its original and reason in the problems
/// panel and the steps view, the run unavailable with the draft's words, converting again
/// refused with the reasons while the map does not name the command (the text as it was), then
/// the slot alone replaced after the map changed. The slips: a strict import where a draft was
/// chosen, a mark with a stale count or left after the last line, a line shown with its `.hbt`
/// spelling, a run that starts, a reconversion that changes the text on a refusal or changes
/// other lines.
#[gpui::test]
fn a_draft_is_marked_shown_refused_to_run_and_converted_again(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("csvd-g-draft");
    let mut h = start(cx, &scratch, MAP_SEND);
    let source = scratch.root().join("old.csv");
    scratch.write(&source, OLD_CSV.as_bytes());
    let dest = scratch.project_path("tests/old.hbt");
    import(&mut h, &source, &["right", "right", "enter"], &dest);
    assert_eq!(fs::read(&dest).unwrap(), OLD_DRAFT.as_bytes());
    assert_eq!(
        last_notice(&h),
        format!(
            "Draft (2 unconverted lines) · {} · rows converted 1 · Unresolved 2",
            dest.display()
        )
    );
    let id = document_at(&h, &dest);
    assert_eq!(mark(&h, id).as_deref(), Some("Draft (2 unconverted lines)"));

    // The problems panel: the line's finding with its original.
    let messages: Vec<String> = h.read(|a, cx| {
        let frame = a.problems_view().unwrap().read(cx).frame(cx);
        frame
            .files
            .iter()
            .flat_map(|files| files.iter())
            .flat_map(|file| file.rows.iter())
            .filter(|row| &*row.kind == "unconverted-line")
            .map(|row| row.message.to_string())
            .collect()
    });
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(messages[0].ends_with(" · 1,2,Ping,,0,핑"), "{messages:?}");
    assert!(
        messages[1].ends_with(" · 1,3,Mystery,a=1,0,"),
        "{messages:?}"
    );

    // The steps view: the line's row is its original with its reason.
    let source_text = text(&h, id);
    run_title(&mut h, "View: Steps");
    h.settle();
    let steps = h.read(|a, _| a.steps_view(&a.tab_of(id).unwrap()).unwrap());
    let mut main = h.main_window();
    main.update(|window, cx| {
        steps.update(cx, |v, cx| {
            v.select_line(line_id(&source_text, 6), window, cx)
        })
    })
    .unwrap();
    h.settle();
    let mut main = h.main_window();
    main.draw();
    let rows: Vec<(String, Option<String>)> = h.cx.read(|cx| {
        steps
            .read(cx)
            .frame(cx)
            .rows
            .iter()
            .map(|row| {
                (
                    row.label.as_deref().unwrap_or_default().to_owned(),
                    row.detail.as_ref().map(ToString::to_string),
                )
            })
            .collect()
    });
    assert!(
        rows.contains(&(
            "1,2,Ping,,0,핑".to_owned(),
            Some("Unconverted line (Unresolved)".to_owned())
        )),
        "{rows:?}"
    );
    run_title(&mut h, "View: Source text");
    h.settle();

    // Converting `Ping` again while no map names it: the reasons, the text as it was.
    focus_view(&mut h, id);
    caret_at(&mut h, id, line_start(&source_text, 6) + 4);
    command(&mut h, "hbstudio.editor.convert_line_again");
    assert_eq!(
        last_notice(&h),
        "Convert this line again: 6 · Cannot convert (Unresolved: Ping) · 1,2,Ping,,0,핑"
    );
    assert_eq!(text(&h, id).as_bytes(), OLD_DRAFT.as_bytes());
    // A line that is no `unconverted` line.
    caret_at(&mut h, id, line_start(&source_text, 4));
    command(&mut h, "hbstudio.editor.convert_line_again");
    assert_eq!(
        last_notice(&h),
        "Convert this line again: Unavailable (not an unconverted line)"
    );

    // The map names `Ping` now: the quick fix of its line converts that slot alone.
    write_pack(&scratch, MAP_PING);
    h.update(|a, cx| {
        a.models()
            .registries()
            .unwrap()
            .update(cx, |r, cx| r.reload(cx))
    });
    h.settle();
    caret_at(&mut h, id, line_start(&source_text, 6) + 4);
    command(&mut h, "hbstudio.editor.quick_fix");
    assert_eq!(menu_labels(&h, id), ["Convert this line again"]);
    press(&mut h, "enter");
    h.settle();
    assert_eq!(text(&h, id).as_bytes(), PING_CONVERTED.as_bytes());
    assert_eq!(mark(&h, id).as_deref(), Some("Draft (1 unconverted lines)"));
    // One undo step.
    press(&mut h, "ctrl-z");
    h.settle();
    assert_eq!(text(&h, id).as_bytes(), OLD_DRAFT.as_bytes());
    press(&mut h, "ctrl-y");
    h.settle();
    assert_eq!(text(&h, id).as_bytes(), PING_CONVERTED.as_bytes());

    // `Mystery` still does not convert: its reasons, the text as it was.
    let converted = text(&h, id);
    caret_at(&mut h, id, line_start(&converted, 10) + 4);
    command(&mut h, "hbstudio.editor.convert_line_again");
    assert_eq!(
        last_notice(&h),
        "Convert this line again: 10 · Cannot convert (Unresolved: Mystery) · 1,3,Mystery,a=1,0,"
    );
    assert_eq!(text(&h, id).as_bytes(), PING_CONVERTED.as_bytes());

    // The mark follows the window's language.
    let settings = h.read(|a, _| a.models().settings().clone());
    settings
        .update(&mut h.cx, |s, cx| {
            s.set(
                hbs_workspace::SettingKey::Language,
                hbs_workspace::SettingValue::Language(hbs_workspace::Language::Korean),
                cx,
            )
        })
        .unwrap();
    h.settle();
    assert_eq!(mark(&h, id).as_deref(), Some("초안(변환 안 된 줄 1)"));

    // AC 4: the draft runs on no target. The run inputs the run settings, a rerun, an AI
    // operation's start and the plan replay all read refuse it, with the draft's words (the
    // run settings' confirmation is `launch::confirm_state` of this reason; no engine runs
    // here, so the dialog itself is not opened).
    let profile = scratch.project_path("duts/ecu_a.dut.toml");
    h.update(|a, cx| {
        a.models().context().update(cx, |v, cx| {
            v.set(
                Some(profile.into()),
                None,
                Some(hbs_workspace::Target::Simulation),
                cx,
            )
        })
    });
    h.settle();
    let inputs = h.read(|a, cx| a.models().analysis().unwrap().read(cx).run_inputs(id));
    let hbs_workspace::RunInputsState::Unavailable(reason) = inputs else {
        panic!("a draft's run inputs are ready: {inputs:?}")
    };
    assert_eq!(
        reason,
        hbs_workspace::RunInputsReason::Draft {
            path: std::sync::Arc::from(dest.as_path()),
            lines: 1,
        }
    );
    assert_eq!(
        hbs_schema::language::unavailable(
            hbs_workspace::Language::Korean,
            &hbs_view_run::run_inputs_reason(hbs_ui::UiLanguage::Korean, &reason)
        ),
        format!("쓸 수 없음({} · 초안(변환 안 된 줄 1))", dest.display())
    );
    assert_eq!(
        hbs_view_run::run_inputs_reason(hbs_ui::UiLanguage::English, &reason),
        format!("{} · Draft (1 unconverted lines)", dest.display())
    );

    // The last line written in `.hbt`: no mark.
    let converted = text(&h, id);
    let line = converted.line(line_id(&converted, 10)).unwrap().content;
    let revision = crate::scenario::snapshot(&h, id).revision;
    h.read(|a, _| a.models().documents().clone())
        .update(&mut h.cx, |d, cx| {
            d.edit(
                id,
                revision,
                &[hbs_text::Patch {
                    range: line,
                    text: "    wait 1 ms".into(),
                }],
                EditMerge::NewStep,
                cx,
            )
        })
        .unwrap();
    h.settle();
    assert_eq!(mark(&h, id), None);
    drop(h);
    scratch.finish();
}
