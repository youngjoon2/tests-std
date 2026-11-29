//! Folder and documents (`hbstudio.md` 49.4, 49.16 "폴더와 문서"): the explorer's rows after
//! `open_folder`, a file row's `enter`, one tab per document whatever the spelling of its
//! path, and a file that does not open.

use gpui::{Focusable, TestAppContext};
use hbs_workspace::{LINE_MAX_BYTES, NavTarget};
use hbstudio::{NoticeLevel, fixtures::part1::expected_explorer_after_open};

use super::{
    active_title, document_at, explorer, launch, notices, open, open_project, shell, tabs, titles,
    type_query, view_focused, view_frame,
};
use crate::support::{AppHarness, ScratchApp};

/// Catches an explorer that is not given the project, a file row whose `enter` opens no tab,
/// a tab with another title or tooltip than the file's, a view that shows other text, does
/// not paint the first rows or does not get focus, and a recent folder that is not kept.
#[gpui::test]
fn enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-enter");
    // Enter on a script with tests expands it. A script without indexed tests is a
    // file leaf in this same default tree, so Enter opens the document itself.
    let script = scratch.project_path("tests/notes.hbt");
    scratch.write(&script, b"# Bench notes\n\n# Check the supply\n");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let mut main = h.main_window();
    main.draw();
    let rows = explorer(&h).rows;
    let tree = h.read(|assembly, cx| assembly.explorer().unwrap().focus_handle(cx));
    main.focus(&tree);
    let path = std::path::Path::new("tests").join("notes.hbt");
    let index = rows
        .iter()
        .position(|row| row.label.as_ref() == path.to_str().unwrap())
        .unwrap();
    let mut other = rows.to_vec();
    let leaf = other.remove(index);
    assert_eq!(leaf.depth, 1);
    assert_eq!(
        leaf.kind,
        hbs_view_explorer::ExplorerRowKind::File { expanded: None }
    );
    assert_eq!(leaf.note.as_deref(), Some("0"));
    let mut expected = expected_explorer_after_open(hbs_ui::UiLanguage::English);
    // This project also contains the zero-test notes file.
    expected[0].note = Some("3".into());
    assert_eq!(other, expected);
    main.key("home");
    for _ in 0..index {
        main.key("down");
    }
    main.key("enter");
    main.draw();
    assert_eq!(titles(&h), [("notes.hbt".to_owned(), false)]);
    assert_eq!(active_title(&h).as_deref(), Some("notes.hbt"));
    let id = document_at(&h, &script).unwrap();
    let frame = view_frame(&h, id);
    assert_eq!(
        frame.text().unwrap().as_bytes(),
        scratch.read(&script).unwrap().as_slice()
    );
    let numbers: Vec<usize> = frame.editor().rows.iter().map(|row| row.number).collect();
    assert_eq!(numbers, [1, 2, 3, 4]);
    assert!(view_focused(&mut h, &mut main, id));
    let info = tabs(&h).remove(0);
    assert_eq!(info.title, "notes.hbt");
    drop(main);
    drop(h);
    scratch.finish();
}

/// The explorer reads the profile already chosen when its panel opens, then moves the
/// badge when the workspace picker chooses another file.
#[gpui::test]
fn the_explorer_marks_the_initial_dut_and_follows_the_workspace_picker(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("studio-explorer-dut-context");
    let first = scratch.project_path("alpha.dut.toml");
    let second = scratch.project_path("beta.dut.toml");
    scratch.write(&first, b"schema=1\nname='alpha'\n");
    scratch.write(&second, b"schema=1\nname='beta'\n");

    std::fs::create_dir_all(scratch.product_place()).unwrap();
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    assert!(h.read(|assembly, _| assembly.explorer()).is_none());
    h.update(|assembly, cx| {
        assembly.models().context().update(cx, |context, cx| {
            context.set(Some(first.as_path().into()), None, None, cx);
        });
    });
    h.settle();
    h.update(|assembly, cx| assembly.open_folder(scratch.project_root(), cx))
        .unwrap();
    h.settle();

    let mut main = h.main_window();
    let tree = h.read(|assembly, cx| assembly.explorer().unwrap().focus_handle(cx));
    main.focus(&tree);
    main.key("end");
    main.key("right");
    let profile_badges = |h: &AppHarness| {
        explorer(h)
            .tree
            .unwrap()
            .rows
            .into_iter()
            .filter(|row| row.depth == 1)
            .map(|row| {
                (
                    row.label.unwrap().to_string(),
                    row.detail.as_deref() == Some("Selected"),
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        profile_badges(&h),
        [
            ("alpha.dut.toml".to_owned(), true),
            ("beta.dut.toml".to_owned(), false)
        ]
    );

    let shell = shell(&h);
    main.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            shell.run_command(hbstudio::COMMAND_PICK_DUT, window, cx)
        })
    })
    .unwrap();
    main.draw();
    let picker = main.update(|_, cx| shell.read(cx).finder().unwrap());
    type_query(&mut main, &picker, "beta.dut.toml");
    main.key("enter");
    assert_eq!(
        profile_badges(&h),
        [
            ("alpha.dut.toml".to_owned(), false),
            ("beta.dut.toml".to_owned(), true)
        ]
    );
    drop(main);
    drop(h);
    scratch.finish();
}

/// Catches a tab chosen by the path's spelling: the same file asked for by another spelling
/// opens a second tab, or the first one is not made active.
#[gpui::test]
fn the_same_file_by_another_spelling_activates_its_tab_and_opens_no_second_one(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("hbstudio-start-spelling");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let readme = open(&mut h, &scratch.project_path("README.md"));
    open(&mut h, &scratch.project_path("tests/boot.hbt"));
    assert_eq!(active_title(&h).as_deref(), Some("boot.hbt"));

    let other = scratch
        .project_root()
        .join("tests")
        .join("..")
        .join("README.md");
    h.update(|assembly, cx| assembly.open_document(&other, NavTarget::Start, cx));
    h.settle();
    assert_eq!(
        titles(&h),
        [
            ("README.md".to_owned(), false),
            ("boot.hbt".to_owned(), false)
        ]
    );
    assert_eq!(active_title(&h).as_deref(), Some("README.md"));
    assert_eq!(
        h.read(|assembly, _| assembly.tab_of(readme)),
        Some(tabs(&h)[0].id.clone())
    );
    drop(h);
    scratch.finish();
}

/// Catches a file that does not open becoming a tab, or its failure not being a notice with
/// the path and the cause, among them the line-length bound (GD-21).
#[gpui::test]
fn a_file_that_does_not_open_is_a_notice_and_opens_no_tab(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("hbstudio-start-not-open");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = launch(cx, &scratch);
    open_project(&mut h, &scratch);
    let missing = scratch.project_path("없는 파일.hbt");
    h.update(|assembly, cx| assembly.open_document(&missing, NavTarget::Start, cx));
    h.settle();
    let long = scratch.project_path("drafts/long.hbt");
    let mut bytes = vec![b'a'; usize::try_from(LINE_MAX_BYTES).unwrap() + 1];
    bytes.push(b'\n');
    scratch.write(&long, &bytes);
    h.update(|assembly, cx| assembly.open_document(&long, NavTarget::Start, cx));
    h.settle();
    assert!(tabs(&h).is_empty());
    let notices = notices(&h);
    assert_eq!(notices.len(), 2, "{notices:?}");
    assert_eq!(notices[0].0, NoticeLevel::Error);
    assert!(
        notices[0]
            .1
            .starts_with(&format!("열지 못함: {}: ", missing.display())),
        "{notices:?}"
    );
    assert_eq!(
        notices[1],
        (
            NoticeLevel::Error,
            format!(
                "열지 못함: {}: 줄이 너무 긺: 1줄 {}바이트, 한도 {}바이트",
                long.display(),
                LINE_MAX_BYTES + 1,
                LINE_MAX_BYTES
            )
        )
    );
    drop(h);
    scratch.finish();
}
