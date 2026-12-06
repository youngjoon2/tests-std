//! The two tests of S2-CG plan G-3 for every fixed table and string of `hbstudio`: the copy
//! test (the product constant equals the hand-written fixture) and the evidence test (the
//! fixture's value stands in the document that is its source), and the properties of the
//! explorer rows fixture (`hbstudio.md` 49.16).
//!
//! The documents are read with `include_str!`. A value marked [출발점] has no source but this
//! contract: its evidence is the row of `hbstudio.md` 49.14 that states it. The part-2 command
//! table of contract row c2 is in `part2`.

mod part2;
mod part3;
mod part4;

use crate::support::korean::changed_on_disk_message;
use hbs_view_explorer::ExplorerRowKind;
use hbs_workspace::{EntryKind, fixtures::snapshot_small};
use hbstudio::fixtures::english::{
    expected_changed_on_disk_english, expected_english_titles, expected_menu_english,
};
use hbstudio::fixtures::part1::{
    expected_changed_on_disk, expected_commands, expected_explorer_after_open, expected_menu,
    expected_status_items, expected_status_words,
};
use hbstudio::{
    CHANGED_ON_DISK_CANCEL, CHANGED_ON_DISK_CHOICES, CHANGED_ON_DISK_DETAIL,
    CHANGED_ON_DISK_OVERWRITE, CHANGED_ON_DISK_RELOAD, CHANGED_ON_DISK_TITLE, COMMANDS, MENU,
    NOTICES_MAX, STATUS_ITEMS, STATUS_SAVE_FAILED, STATUS_SAVING, STATUS_SETTINGS_CHANGED_ON_DISK,
    STATUS_SETTINGS_FILE_ERROR, STATUS_SETTINGS_INVALID, STATUS_SETTINGS_NOT_STORED,
    STATUS_UNSAVED, UNAVAILABLE_NO_FOLDER, UNAVAILABLE_NO_SETTINGS_FILE,
    UNAVAILABLE_NO_SETTINGS_FOLDER, UNAVAILABLE_PENDING, UNKNOWN_VALUE, changed_on_disk_prompt,
};

use crate::support::{code_spans, section, spec_table};

const UX: &str = include_str!("../../../../docs/spec/ux.md");
const SHELL: &str = include_str!("../../../../docs/interfaces/hbs_shell.md");
const SOURCE: &str = include_str!("../../../../docs/interfaces/hbs_view_source.md");
const CONTRACT: &str = include_str!("../../../../docs/interfaces/hbstudio.md");

/// The heading of `hbstudio.md` 49.14, the table of every string of the assembly.
const CONTRACT_STRINGS: &str = "## 49.14 문구";
/// The heading of `ux.md` 1, the screen layout.
const UX_1: &str = "## 1. 화면 배치";
/// The heading of `ux.md` 3, the state words.
const UX_3: &str = "## 3. 상태 낱말";
/// The heading of `ux.md` 4.7, the open limit and the save.
const UX_4_7: &str = "### 4.7 문서를 여는 한도와 저장 [요구]";
/// The heading of `ux.md` 11, the settings screen.
const UX_11: &str = "## 11. 설정 화면";

/// Review BB3-FN F5 = BB3-UI F3, F11 (judgment J96 11): the reasons an AI operation's card gives
/// that package BB3-FIX-OP made or moved are `ux.md` 3's fixed words in both languages, each
/// written there as its pair (`` `한국어` / `English` ``); the product's words are each the hand
/// words of the assembly's own tests. Catches a card's reason that is in no document.
#[test]
fn the_operations_reasons_are_ux_3s_words() {
    let words = section(UX, UX_3);
    for (korean, english) in [
        ("열린 프로젝트가 바뀜", "The open project changed"),
        ("경로에 상위 폴더가 없음", "The path has no parent folder"),
        ("경로에 NUL 글자가 있음", "The path holds a NUL character"),
        ("시스템의 글 없음", "No system text"),
        ("대상이 이미 있음 {경로}", "Target already exists {path}"),
        ("파일이 이미 있음 {경로}", "File already exists {path}"),
        ("고른 기록 없음", "No record selected"),
    ] {
        let pair = format!("`{korean}` / `{english}`");
        assert!(words.contains(&pair), "{pair} is not in ux.md 3");
    }
}

/// Catches a command id or title, or their order, changed in the product but not in the
/// fixture.
#[test]
fn the_commands_are_the_fixture() {
    assert_eq!(
        COMMANDS.map(|(id, title)| (id, title.korean)).to_vec(),
        expected_commands()
    );
    assert_eq!(
        expected_commands()[2].0,
        hbs_shell::FILE_FINDER,
        "Ctrl+P runs the file finder command"
    );
    assert_eq!(
        expected_commands()[4].0,
        hbs_shell::SETTINGS_OPEN,
        "Ctrl+, runs the settings command"
    );
}

/// Catches a moved or omitted row and a label wired to another command or submenu.
#[test]
fn menu_groups_and_their_rows_match_the_confirmed_design() {
    for ((title, entries), (heading, labels)) in MENU.into_iter().zip(expected_menu()) {
        assert_eq!(title.korean, heading);
        assert_eq!(
            entries
                .iter()
                .map(|(name, target)| (name.korean, *target))
                .collect::<Vec<_>>(),
            labels
        );
    }
}

/// Catches an English command title, menu label or changed-on-disk answer changed in the
/// product but not in the English fixture (S7-LANG2), or a command added to parts 1 to 4
/// without its English.
#[test]
fn the_english_words_are_the_fixture() {
    let product: Vec<(&str, &str)> = COMMANDS
        .into_iter()
        .chain(hbstudio::COMMANDS_PART2)
        .chain(hbstudio::COMMANDS_STAGE3)
        .chain(hbstudio::COMMANDS_STAGE4)
        .map(|(id, title)| (id, title.english))
        .collect();
    assert_eq!(product, expected_english_titles());
    assert_eq!(
        MENU.map(|(label, _)| label.english),
        expected_menu_english()
    );
    assert_eq!(
        CHANGED_ON_DISK_CHOICES.map(|[en, _]| en),
        expected_changed_on_disk_english()
    );
}

/// Catches a status item id or the order of the items changed in the product.
#[test]
fn the_status_items_are_the_fixture() {
    assert_eq!(STATUS_ITEMS, expected_status_items());
}

/// Catches a word of the question or an answer's index changed in the product.
#[test]
fn the_changed_on_disk_question_is_the_fixture() {
    let expected = expected_changed_on_disk();
    assert_eq!(CHANGED_ON_DISK_TITLE, expected.title);
    assert_eq!(CHANGED_ON_DISK_DETAIL, expected.detail);
    assert_eq!(CHANGED_ON_DISK_CHOICES.map(|[_, ko]| ko), expected.choices);
    assert_eq!(CHANGED_ON_DISK_RELOAD, expected.reload);
    assert_eq!(CHANGED_ON_DISK_OVERWRITE, expected.overwrite);
    assert_eq!(CHANGED_ON_DISK_CANCEL, expected.cancel);
    for (title, message) in &expected.messages {
        assert_eq!(changed_on_disk_message(title), *message);
        let spec = changed_on_disk_prompt(title).unwrap();
        assert_eq!(spec.title(), expected.title);
        assert_eq!(spec.message(), *message);
        assert_eq!(spec.detail(), Some(expected.detail));
        let choices: Vec<&str> = spec
            .choices()
            .iter()
            .map(|choice| choice.as_ref())
            .collect();
        assert_eq!(choices, expected.choices);
        assert_eq!(spec.initial(), expected.initial);
        assert_eq!(spec.cancel(), expected.cancel);
    }
}

/// Catches a fixed word or a bound changed in the product.
#[test]
fn the_status_words_are_the_fixture() {
    let words = expected_status_words();
    assert_eq!(STATUS_UNSAVED, words.unsaved);
    assert_eq!(STATUS_SAVING, words.saving);
    assert_eq!(STATUS_SAVE_FAILED, words.save_failed);
    assert_eq!(STATUS_SETTINGS_FILE_ERROR, words.settings_file_error);
    assert_eq!(STATUS_SETTINGS_INVALID, words.settings_invalid);
    assert_eq!(
        STATUS_SETTINGS_CHANGED_ON_DISK,
        words.settings_changed_on_disk
    );
    assert_eq!(STATUS_SETTINGS_NOT_STORED, words.settings_not_stored);
    assert_eq!(UNAVAILABLE_NO_FOLDER, words.no_folder);
    assert_eq!(UNAVAILABLE_NO_SETTINGS_FOLDER, words.no_settings_folder);
    assert_eq!(UNAVAILABLE_NO_SETTINGS_FILE, words.no_settings_file);
    assert_eq!(UNAVAILABLE_PENDING, words.pending);
    assert_eq!(UNKNOWN_VALUE, words.unknown_value);
    assert_eq!(NOTICES_MAX, words.notices_max);
}

/// Catches a command title that no merged document names: each title is a code span in the
/// document of the command's behaviour.
#[test]
fn every_command_title_stands_in_its_document() {
    let sources = [
        ("프로젝트: 폴더 열기", UX, "ux.md 2.1.1"),
        ("프로젝트: 새로 고침", UX, "ux.md 2.1.3"),
        ("파일: 파일 찾기", UX, "ux.md 2.1.2"),
        ("파일: 새 문서", UX, "ux.md 2.1.1"),
        ("설정: 설정 열기", SHELL, "hbs_shell.md 48.10"),
        ("설정: 설정 파일 열기", SHELL, "hbs_shell.md 48.18"),
        ("편집기: 찾기", SOURCE, "hbs_view_source.md 3.6"),
        ("편집기: 바꾸기", SOURCE, "hbs_view_source.md 3.6"),
        ("창: 닫기", UX, "ux.md 2.1.1"),
    ];
    let titles: Vec<&str> = expected_commands()
        .iter()
        .map(|(_, title)| *title)
        .collect();
    let sourced: Vec<&str> = sources.iter().map(|(title, _, _)| *title).collect();
    assert_eq!(titles, sourced);
    for (title, document, name) in sources {
        assert!(
            code_spans(document).contains(&title),
            "{title} is not a code span of {name}"
        );
    }
}

#[test]
fn edit_and_file_reuse_their_commands_and_run_offers_export_choices() {
    use hbstudio::MenuTarget::{Command, Exports, Recent};
    assert_eq!(MENU[0].1[5].1, Recent);
    assert_eq!(MENU[0].1[6].1, Command(hbs_shell::COMMAND_TAB_SAVE));
    assert_eq!(MENU[0].1[9].1, Command(hbs_shell::SETTINGS_OPEN));
    assert_eq!(MENU[1].1[5].1, Command(hbstudio::COMMAND_EDITOR_FIND));
    assert_eq!(MENU[3].1.last().unwrap().1, Exports);
}

/// Catches status items in another order than `ux.md` 1 gives: document, settings, message.
#[test]
fn the_status_items_are_in_the_order_of_ux_1() {
    let ux = section(UX, UX_1);
    assert!(ux.contains("왼쪽 패널 아이콘과 진단 수 뒤에 가변 빈칸을 둔다"));
    // Package UXR-FLOW put the signals item after the three.
    assert!(ux.contains("그 오른쪽에 문서·설정·메시지·신호 항목, 줄과 열"));
    let names = ["document", "settings", "message"];
    for (id, name) in expected_status_items().iter().zip(names) {
        assert_eq!(*id, format!("hbstudio.status.{name}"));
    }
}

/// Catches a question whose words are not the table of `ux.md` 4.7.
#[test]
fn the_changed_on_disk_question_is_the_table_of_ux_4_7() {
    let table = spec_table(section(UX, UX_4_7), &["자리", "문구"]).unwrap();
    let cell = |place: &str| -> Vec<&str> {
        let row = table
            .rows
            .iter()
            .find(|row| row[0] == place)
            .unwrap_or_else(|| panic!("no row {place}"));
        code_spans(&row[1])
    };
    let expected = expected_changed_on_disk();
    assert_eq!(cell("제목"), [expected.title]);
    assert_eq!(
        cell("글"),
        ["'{title}'이(가) 다른 프로그램에서 바뀌었습니다."]
    );
    assert_eq!(cell("덧붙임"), [expected.detail]);
    assert_eq!(cell("단추(이 순서)"), expected.choices);
    assert!(section(UX, UX_4_7).contains("뜰 때의 포커스와 `Escape`는 `취소`다."));
    assert_eq!(expected.choices[expected.cancel], "취소");
    assert_eq!(expected.choices[expected.initial], "취소");
}

/// Catches a word with a source in `ux.md` that is no longer that word there.
#[test]
fn the_words_with_a_source_stand_in_ux_md() {
    let words = expected_status_words();
    let document_row = spec_table(section(UX, UX_3), &["축", "라벨", "English", "근거"])
        .unwrap()
        .rows
        .into_iter()
        .find(|row| row[0] == "문서")
        .expect("the document row of ux.md 3");
    assert_eq!(
        document_row[1],
        format!("{} / {}", words.unsaved, words.saving)
    );
    assert!(section(UX, UX_1).contains(&format!("`{}: {{원인}}`", words.save_failed)));
    assert!(section(UX, UX_11).contains(words.settings_file_error));
    assert!(section(UX, UX_11).contains(words.no_settings_folder));
    assert!(UX.contains(&format!("`쓸 수 없음({})`", words.no_folder)));
    assert!(section(UX, UX_3).contains(&format!("`{}`", words.pending)));
    assert!(section(UX, UX_3).contains(&format!("| {} |", words.unknown_value)));
}

/// Catches a string of the assembly that the contract's table does not state, or states with
/// another text: every constant of 49.14 with its text.
#[test]
fn every_string_stands_in_the_table_of_hbstudio_md() {
    let table = spec_table(section(CONTRACT, CONTRACT_STRINGS), &["상수", "글"]).unwrap();
    let text_of = |constant: &str| -> String {
        let row = table
            .rows
            .iter()
            .find(|row| code_spans(&row[0]).contains(&constant))
            .unwrap_or_else(|| panic!("no row of {constant} in hbstudio.md 49.14"));
        row[1].clone()
    };
    let words = expected_status_words();
    let changed = expected_changed_on_disk();
    let rows = [
        ("STATUS_UNSAVED", words.unsaved.to_owned()),
        ("STATUS_SAVING", words.saving.to_owned()),
        ("STATUS_SAVE_FAILED", words.save_failed.to_owned()),
        (
            "STATUS_SETTINGS_FILE_ERROR",
            words.settings_file_error.to_owned(),
        ),
        ("STATUS_SETTINGS_INVALID", words.settings_invalid.to_owned()),
        (
            "STATUS_SETTINGS_CHANGED_ON_DISK",
            words.settings_changed_on_disk.to_owned(),
        ),
        (
            "STATUS_SETTINGS_NOT_STORED",
            words.settings_not_stored.to_owned(),
        ),
        ("UNAVAILABLE_NO_FOLDER", words.no_folder.to_owned()),
        (
            "UNAVAILABLE_NO_SETTINGS_FOLDER",
            words.no_settings_folder.to_owned(),
        ),
        (
            "UNAVAILABLE_NO_SETTINGS_FILE",
            words.no_settings_file.to_owned(),
        ),
        ("UNAVAILABLE_PENDING", words.pending.to_owned()),
        ("UNKNOWN_VALUE", words.unknown_value.to_owned()),
        ("CHANGED_ON_DISK_TITLE", changed.title.to_owned()),
        ("CHANGED_ON_DISK_DETAIL", changed.detail.to_owned()),
        ("NOTICES_MAX", words.notices_max.to_string()),
    ];
    for (constant, text) in rows {
        assert_eq!(
            code_spans(&text_of(constant)),
            [text.as_str()],
            "{constant}"
        );
    }
    let choices = text_of("CHANGED_ON_DISK_CHOICES");
    assert_eq!(
        code_spans(&choices),
        changed.choices,
        "CHANGED_ON_DISK_CHOICES"
    );
}

/// Checks the grouped fixture against the ordered scripts in the contract 27 scan.
#[test]
fn the_explorer_rows_group_the_scripts_of_the_contract_27_snapshot() {
    use hbs_view_explorer::Section;
    let snapshot = snapshot_small();
    let scripts: Vec<_> = snapshot
        .entries()
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.kind == EntryKind::File && e.path.extension().is_some_and(|ext| ext == "hbt")
        })
        .collect();
    for language in [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean] {
        let rows = expected_explorer_after_open(language);
        let sections: Vec<_> = rows
            .iter()
            .filter_map(|r| match r.kind {
                ExplorerRowKind::Section { section, expanded } => {
                    assert_eq!((r.entry, r.test, r.depth), (None, None, 0));
                    assert_eq!(r.icon, Some(hbs_ui::icons::Icon::Info));
                    Some((section, expanded, r.note.as_deref()))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            sections,
            [
                (Section::Tests, true, Some("2")),
                (Section::Commands, true, Some("0")),
                (Section::Profiles, true, Some("0")),
                (Section::Suites, true, Some("0"))
            ]
        );
        assert_eq!(rows.len(), sections.len() + scripts.len());
        for (row, (index, entry)) in rows[1..1 + scripts.len()].iter().zip(&scripts) {
            assert_eq!(row.entry, Some(u32::try_from(*index).unwrap()));
            assert_eq!(
                row.label.as_ref(),
                entry
                    .path
                    .to_str()
                    .unwrap()
                    .replace(std::path::MAIN_SEPARATOR, "/")
            );
            assert_eq!(
                (row.test, row.depth, row.note.as_deref()),
                (None, 1, Some("1"))
            );
            assert_eq!(
                row.kind,
                ExplorerRowKind::File {
                    expanded: Some(false)
                }
            );
            assert_eq!(row.icon, Some(hbs_ui::icons::Icon::File));
        }
    }
}
