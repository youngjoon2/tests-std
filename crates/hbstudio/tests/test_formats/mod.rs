use crate::{
    scenario,
    support::{AppHarness, ScratchApp},
};
use gpui::TestAppContext;
use hbs_workspace::{DocumentId, EditFailure, NavTarget, SaveError};
use std::{fs, path::Path};
const CSV: &str = include_str!("../../../../fixtures/s7/csv/wait.csv");
/// `wait.hbt` under the slot rules (ADR 0067): the conversion of `wait.csv` writes
/// `on fail continue` (`fixtures/s13/slot/csv/restated/`).
const HBT: &str = include_str!("../../../../fixtures/s13/slot/csv/restated/wait.hbt");

fn command(h: &mut AppHarness, id: &str) {
    let shell = scenario::shell(h);
    h.main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command(id, w, cx)))
        .unwrap();
    h.settle();
}
fn subview(h: &AppHarness, doc: DocumentId) -> String {
    h.read(|a, cx| {
        a.shell()
            .unwrap()
            .read(cx)
            .subview(&a.tab_of(doc).unwrap())
            .unwrap()
            .as_str()
            .to_owned()
    })
}
fn format_view(h: &AppHarness, doc: DocumentId) -> gpui::Entity<hbs_view_source::TestFormatView> {
    h.read(|a, cx| {
        let tab = a.tab_of(doc).unwrap();
        a.shell()
            .unwrap()
            .read(cx)
            .subview_body_for_test(&tab)
            .unwrap()
            .downcast::<hbs_view_source::TestFormatView>()
            .ok()
            .unwrap()
    })
}
fn painted(h: &mut AppHarness, doc: DocumentId) -> Vec<(String, Option<String>)> {
    let mut window = h.main_window();
    window.draw();
    window.draw();
    let body = format_view(h, doc);
    h.cx.read(|cx| {
        body.read(cx)
            .painted_lines(cx)
            .into_iter()
            .map(|r| {
                (
                    r.label.unwrap().to_string(),
                    r.detail.map(|d| d.to_string()),
                )
            })
            .collect()
    })
}
fn text_rows(lines: Vec<(String, Option<String>)>) -> Vec<String> {
    lines
        .into_iter()
        .enumerate()
        .map(|(i, (n, v))| {
            assert_eq!(n, (i + 1).to_string());
            v.unwrap()
        })
        .collect()
}
fn destination(h: &mut AppHarness, path: &Path) {
    assert!(h.cx.did_prompt_for_new_path());
    h.cx.simulate_new_path_selection(|_| Some(path.to_path_buf()));
    h.settle();
}
fn import(h: &mut AppHarness, source: &Path, dest: &Path) {
    command(h, "hbstudio.test.import");
    h.cx.simulate_path_prompt_response(|opt| {
        assert!(opt.files && !opt.directories && !opt.multiple);
        Some(vec![source.to_owned()])
    });
    h.settle();
    // A CSV asks whether to import the whole file or a draft (package CSVD-G): the whole file.
    if source.extension().is_some_and(|e| e == "csv") {
        h.main_window().draw();
        for key in ["right", "enter"] {
            scenario::press(h, key);
            h.settle();
        }
    }
    destination(h, dest);
}
fn export(h: &mut AppHarness, to_csv: bool, dest: &Path) {
    command(h, "hbstudio.test.export");
    confirm_export(h, to_csv, dest);
}
fn confirm_export(h: &mut AppHarness, to_csv: bool, dest: &Path) {
    h.main_window().draw();
    for key in if to_csv {
        &["right", "right", "enter"][..]
    } else {
        &["right", "enter"][..]
    } {
        scenario::press(h, key);
        h.settle()
    }
    destination(h, dest);
}
#[gpui::test]
fn formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("test-formats");
    let inputs = crate::support::engine::install(&scratch);
    scratch.write(&scratch.settings_file(), b"language = 'en'\n");
    let src = scratch.project_path("document.csv");
    scratch.write(&src, CSV.as_bytes());
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();
    let doc = scenario::open(&mut h, &scratch, "document.csv", NavTarget::Start);
    let docs = h.read(|a, _| a.models().documents().clone());
    assert_eq!(subview(&h, doc), hbstudio::SUBVIEW_SOURCE);
    assert_eq!(
        text_rows(painted(&mut h, doc)),
        CSV.lines()
            .map(|l| format!("{l}  ⟨LF⟩"))
            .collect::<Vec<_>>()
    );
    scenario::press(&mut h, "ctrl-alt-v");
    h.settle();
    assert_eq!(subview(&h, doc), "hbstudio.view.test-format");
    assert_eq!(
        text_rows(painted(&mut h, doc)),
        HBT.lines().collect::<Vec<_>>()
    );
    command(&mut h, "hbstudio.test.switch-format");
    assert_eq!(subview(&h, doc), hbstudio::SUBVIEW_SOURCE);
    assert_eq!(
        docs.update(&mut h.cx, |d, cx| d.undo(doc, cx)).unwrap_err(),
        EditFailure::ReadOnlyCsv
    );
    assert_eq!(
        docs.update(&mut h.cx, |d, cx| d.save(doc, cx)).unwrap_err(),
        SaveError::ReadOnlyCsv
    );
    let native = scratch.project_path("imported.hbt");
    import(&mut h, &src, &native);
    assert_eq!(fs::read(&native).unwrap(), HBT.as_bytes());
    let out = scratch.root().join("export.csv");
    export(&mut h, true, &out);
    assert_eq!(fs::read(&out).unwrap(), CSV.as_bytes());
    let imported = docs.read_with(&h.cx, |d, _| {
        d.ids()
            .into_iter()
            .find(|id| d.snapshot(*id).is_some_and(|s| s.path.as_ref() == native))
            .unwrap()
    });
    let rev = docs.read_with(&h.cx, |d, _| d.snapshot(imported).unwrap().revision);
    let pos = HBT.find("12 ms").unwrap();
    docs.update(&mut h.cx, |d, cx| {
        d.edit(
            imported,
            rev,
            &[hbs_text::Patch {
                range: hbs_text::ByteRange {
                    start: pos,
                    end: pos + 2,
                },
                text: "18".into(),
            }],
            hbs_workspace::EditMerge::NewStep,
            cx,
        )
    })
    .unwrap();
    h.settle();
    command(&mut h, "hbstudio.test.switch-format");
    let mut window = h.main_window();
    window.draw();
    assert!(window.cx.debug_bounds("format-badge-Read-only").is_some());
    crate::lang::assert_painted(
        &mut window,
        &[
            "CSV form of imported.hbt",
            "2 rows · 2 slots · edit in .hbt",
            "Export as CSV…",
        ],
        &[],
    );
    let view = format_view(&h, imported);
    let (frame, rows) = h.cx.read(|cx| view.read(cx).csv_frame(cx)).unwrap();
    assert_eq!(frame.columns.len(), 8);
    let cells: Vec<Vec<&str>> = rows
        .iter()
        .map(|row| row.iter().map(|cell| cell.as_str()).collect())
        .collect();
    assert_eq!(
        cells,
        [
            ["2", "1", "1", "Wait", "waitTime=18", "0", "대기", "line 5"],
            ["3", "1", "2", "Wait", "waitTime=7", "0", "", "line 7"],
        ]
    );
    scenario::press(&mut h, "ctrl-s");
    h.settle();
    assert_eq!(fs::read(&native).unwrap(), HBT.as_bytes());
    let edited = scratch.root().join("edited.csv");
    let mut window = h.main_window();
    window.draw();
    let button = window.cx.debug_bounds("format-export-csv-label").unwrap();
    window
        .cx
        .simulate_click(button.center(), gpui::Modifiers::none());
    drop(window);
    h.settle();
    confirm_export(&mut h, true, &edited);
    assert_eq!(
        fs::read(&edited).unwrap(),
        CSV.replace("waitTime=12", "waitTime=18").as_bytes()
    );
    assert_eq!(fs::read(&native).unwrap(), HBT.as_bytes());
    assert!(docs.read_with(&h.cx, |d, _| d.snapshot(imported).unwrap().dirty));
    let restored = docs
        .update(&mut h.cx, |d, cx| d.undo(imported, cx))
        .unwrap();
    assert_eq!(restored.text.as_bytes(), HBT.as_bytes());
    assert!(!restored.dirty);
    let copy = scratch.project_path("copy.hbt");
    let original = b"\xef\xbb\xbftest Literal\r\n  wait 3 ms\r\n";
    scratch.write(&native, original);
    import(&mut h, &native, &copy);
    assert_eq!(fs::read(&copy).unwrap(), original);
    let refused = scratch.root().join("refused.csv");
    export(&mut h, true, &refused);
    assert!(!refused.exists());
    let same = scratch.root().join("same.hbt");
    export(&mut h, false, &same);
    assert_eq!(fs::read(&same).unwrap(), original);
    scratch.write(&same, b"owned");
    export(&mut h, false, &same);
    assert_eq!(fs::read(&same).unwrap(), b"owned");
    command(&mut h, "hbstudio.test.import");
    h.cx.simulate_path_prompt_response(|_| None);
    h.settle();
    assert!(!h.cx.did_prompt_for_new_path());
    assert!(h.read(|a, cx| {
        a.models()
            .runs()
            .unwrap()
            .read(cx)
            .snapshot()
            .current
            .is_none()
    }));
    let invalid = scratch.root().join("outside.csv");
    let input = include_str!("../../../../fixtures/s7/csv/refusal.csv");
    scratch.write(&invalid, input.as_bytes());
    let declined = scratch.project_path("declined.hbt");
    import(&mut h, &invalid, &declined);
    assert!(!declined.exists());
    let settings = h.read(|a, _| a.models().settings().clone());
    for (language, word) in [
        (hbs_workspace::Language::English, "Cannot convert"),
        (hbs_workspace::Language::Korean, "변환할 수 없음"),
    ] {
        h.cx.update(|cx| {
            settings.update(cx, |s, cx| {
                s.set(
                    hbs_workspace::SettingKey::Language,
                    hbs_workspace::SettingValue::Language(language),
                    cx,
                )
                .unwrap()
            })
        });
        h.settle();
        let reason = h.read(|a, _| {
            a.notices()
                .notices()
                .filter(|(n, _)| n.text.contains("UnknownExample"))
                .last()
                .unwrap()
                .0
                .text
                .clone()
        });
        assert!(reason.contains(word), "{reason}");
        for raw in input.lines().skip(1) {
            assert!(reason.contains(raw), "{reason}");
        }
    }
    assert_eq!(fs::read(invalid).unwrap(), input.as_bytes());
    scratch.write(&scratch.project_path("bad.csv"), input.as_bytes());
    let bad = scenario::open(&mut h, &scratch, "bad.csv", NavTarget::Start);
    command(&mut h, "hbstudio.test.switch-format");
    for (language, leading) in [
        (
            hbs_workspace::Language::English,
            "2 · Cannot convert (Unresolved: UnknownExample)",
        ),
        (
            hbs_workspace::Language::Korean,
            "2 · 변환할 수 없음(풀리지 않음: UnknownExample)",
        ),
    ] {
        settings
            .update(&mut h.cx, |s, cx| {
                s.set(
                    hbs_workspace::SettingKey::Language,
                    hbs_workspace::SettingValue::Language(language),
                    cx,
                )
            })
            .unwrap();
        h.settle();
        let rows = painted(&mut h, bad);
        assert_eq!(rows.len(), 3, "{rows:?}");
        assert_eq!(
            rows[0].0,
            format!("{leading} · {}", input.lines().nth(1).unwrap())
        );
        for ((label, detail), raw) in rows.iter().zip(input.lines().skip(1)) {
            assert!(label.ends_with(raw));
            assert!(detail.is_none());
        }
    }
    let bytes = scratch.root().join("unreadable.hbt");
    let unchanged = scratch.project_path("unreadable-copy.hbt");
    scratch.write(&bytes, b"test X\n#\xff");
    import(&mut h, &bytes, &unchanged);
    assert_eq!(fs::read(&unchanged).unwrap(), b"test X\n#\xff");
    assert_eq!(fs::read(src).unwrap(), CSV.as_bytes());
    drop(h);
    scratch.finish();
}

#[gpui::test]
fn view_csv_selects_the_csv_subview_in_both_file_formats(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("view-csv");
    scratch.write(&scratch.project_path("tests/test.hbt"), HBT.as_bytes());
    scratch.write(&scratch.project_path("tests/test.csv"), CSV.as_bytes());
    let mut h = scenario::start_scenario(cx, &scratch, None);
    let (_, items) = hbstudio::MENU
        .iter()
        .find(|(title, _)| title.english == "View")
        .unwrap();
    let (_, hbstudio::MenuTarget::Command(show_csv)) = items
        .iter()
        .find(|(label, _)| label.english == "CSV")
        .unwrap()
    else {
        panic!("View CSV must dispatch a command")
    };
    for (file, expected, other) in [
        (
            "tests/test.hbt",
            "hbstudio.view.test-format",
            hbstudio::SUBVIEW_SOURCE,
        ),
        (
            "tests/test.csv",
            hbstudio::SUBVIEW_SOURCE,
            "hbstudio.view.test-format",
        ),
    ] {
        let doc = scenario::open(&mut h, &scratch, file, NavTarget::Start);
        for _ in 0..2 {
            command(&mut h, show_csv);
            assert_eq!(subview(&h, doc), expected, "{file}");
        }
        scenario::press(&mut h, "ctrl-alt-v");
        h.settle();
        assert_eq!(subview(&h, doc), other, "{file}");
        command(&mut h, show_csv);
        assert_eq!(subview(&h, doc), expected, "{file}");
    }
    drop(h);
    scratch.finish();
}
