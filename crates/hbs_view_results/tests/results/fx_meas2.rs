//! FX-MEAS2 (judgment 99, GEN-R-17 screen; FX-MEAS request 1): the results view's export of the
//! selected record's line report, the line CSV of `hbs export --format csv-lines`, to a file the
//! person chooses, with hand records of version 3 opened from run folders on disk; and the
//! report of version 2 of a test that failed in a pack's group file (FX-MEAS request 6).
use super::*;
use hbs_view_results::RecordAction;
use std::path::PathBuf;

/// `root\<name>` holding `record`, and in `root\inputs` the copy `bytes` named by `hex`.
fn run_folder(root: &Path, name: &str, record: &str, hex: &str, bytes: &[u8]) -> PathBuf {
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    let copies = root.join("inputs");
    fs::create_dir_all(&copies).unwrap_or_else(|e| panic!("{e}"));
    fs::write(copies.join(hex), bytes).unwrap_or_else(|e| panic!("{e}"));
    folder
}

/// Opens the record of `folder` as choosing it in the history does, and waits for its rows.
fn open_record(
    v: &mut VisualTestContext,
    services: &hbs_view_results::ResultsServices,
    folder: &Path,
) {
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.open_record(folder, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(v);
    draw(v);
}

fn reason(
    v: &mut VisualTestContext,
    view: &gpui::Entity<ResultsView>,
    action: RecordAction,
    lang: hbs_ui::UiLanguage,
) -> Option<&'static str> {
    v.update(|_, cx| view.read(cx).action_reason(action).map(|r| r.text(lang)))
}

fn message(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> String {
    v.update(|_, cx| view.read(cx).frame().message.map(|m| m.to_string()))
        .unwrap_or_default()
}

/// Acceptance 1 (the screen): with the record `rails` (version 3) chosen, [줄 단위 CSV로
/// 내보내기] is drawn, off with `고른 기록 없음` before a record is chosen and with `기록을 내보내는
/// 중` while its export is under way; it opens the system path window beside the run folders,
/// and the chosen file holds the hand line report of `hbs export --format csv-lines` for that
/// record, the same bytes in an English and a Korean window, said in the window's words.
/// Catches: a screen without the line export (before FX-MEAS2), bytes made otherwise than
/// `hbs export` makes them (the CSV of version 2, the screen's language), a file written
/// elsewhere.
#[gpui::test]
fn the_selected_record_is_exported_as_the_line_csv_of_hbs_export(cx: &mut TestAppContext) {
    use hbs_ui::UiLanguage::{English, Korean};
    let root = hbs_testkit::scratch_dir("results-line-export");
    let name = "20260101T000000Z-00000001";
    let folder = run_folder(
        &root,
        name,
        fixtures::RAILS_RECORD,
        fixtures::RAILS_INPUT_NAME,
        fixtures::RAILS_INPUT,
    );
    let out = root.join("내보낸 기록");
    fs::create_dir_all(&out).unwrap_or_else(|e| panic!("{e}"));
    for (lang, button, said) in [
        (
            Korean,
            "text:줄 단위 CSV로 내보내기",
            "내보냄 · 줄 단위 CSV · ",
        ),
        (English, "text:Export line CSV", "Exported · line CSV · "),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        assert_eq!(
            reason(&mut v, &view, RecordAction::ExportLines, Korean),
            Some("고른 기록 없음")
        );
        open_record(&mut v, &services, &folder);
        let trigger = v
            .debug_bounds(lang.label("text:Export", "text:내보내기"))
            .unwrap();
        v.simulate_click(trigger.center(), gpui::Modifiers::none());
        draw(&mut v);
        let popup = v.debug_bounds("menu-popup").unwrap();
        assert!(popup.size.height > gpui::px(0.), "{button}");
        assert_eq!(reason(&mut v, &view, RecordAction::ExportLines, lang), None);
        v.simulate_keystrokes("end enter");
        draw(&mut v);
        assert!(v.did_prompt_for_new_path());
        assert_eq!(
            reason(&mut v, &view, RecordAction::ExportLines, Korean),
            Some("기록을 내보내는 중")
        );
        let target = out.join(format!("{lang:?}.csv"));
        let chosen = target.clone();
        let offered = root.clone();
        v.simulate_new_path_selection(move |directory| {
            assert_eq!(directory, offered.as_path());
            Some(chosen)
        });
        draw(&mut v);
        assert_eq!(
            fs::read(&target).unwrap_or_default(),
            fixtures::rails_lines().into_bytes(),
            "{lang:?}"
        );
        assert_eq!(
            message(&mut v, &view),
            format!("{said}{}", target.display())
        );
        assert_eq!(reason(&mut v, &view, RecordAction::ExportLines, lang), None);
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// FX-MEAS request 6 on the screen: the hand record `group_fail`, whose failed test decided in a
/// pack's group file, exports its CSV of version 2 with an empty `expected` instead of failing.
/// Catches: the screen's `내보내기 실패 · 입력 sha256:65e3… · 기록의 입력에 없음` for that record
/// (before FX-MEAS2).
#[gpui::test]
fn a_test_that_failed_in_a_packs_group_file_is_exported_as_csv(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-group-file");
    let folder = run_folder(
        &root,
        "20260101T000000Z-00000001",
        hbs_record::fixtures::TEXT_RUN_GROUP_FAIL,
        hbs_record::fixtures::GROUP_FAIL_TEST_HEX,
        hbs_record::fixtures::TEXT_GROUP_FAIL_TEST.as_bytes(),
    );
    let (mut v, view, services) = crate::support::open(cx);
    open_record(&mut v, &services, &folder);
    v.update(|_, cx| view.update(cx, |r, cx| r.perform(RecordAction::ExportCsv, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    let target = root.join("group_fail.csv");
    let chosen = target.clone();
    v.simulate_new_path_selection(move |_| Some(chosen));
    draw(&mut v);
    assert_eq!(
        fs::read(&target).unwrap_or_default(),
        hbs_record::fixtures::export_v3_of_v2(hbs_record::fixtures::GROUP_FAIL_CSV).into_bytes()
    );
    assert_eq!(
        message(&mut v, &view),
        format!("내보냄 · CSV · {}", target.display())
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
