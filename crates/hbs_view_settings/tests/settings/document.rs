//! The evidence tests of the tables of `hbs_view_settings.md` (S2-CG decisions 13): the
//! document is read with `include_str!` and each table is compared with the crate's
//! constants, so the document and the code cannot part.

use crate::support::korean::{
    broken_text, fault_text, no_folder_text, path_reason_text, refusal_text,
};
use crate::support::{code_spans, spec_table};
use hbs_ui::icons::Icon;
use hbs_view_settings::{
    BannerKind, ItemLineKind, SETTINGS_CATEGORIES, SETTINGS_CHANGED_ON_DISK,
    SETTINGS_DRAWN_WITH_DEFAULT, SETTINGS_FILE_ERROR, SETTINGS_ITEMS, SETTINGS_NEXT_AGENT,
    SETTINGS_NO_MATCH, SETTINGS_OPEN_FILE, SETTINGS_PENDING, SETTINGS_RELOAD, SETTINGS_RESET,
    SETTINGS_SEARCH_KEYMAP, SETTINGS_SEARCH_PLACEHOLDER, SETTINGS_SIZE_LARGEST,
    SETTINGS_SIZE_SMALLEST, SETTINGS_STEP_DOWN, SETTINGS_STEP_UP, SETTINGS_TOGGLE_OFF,
    SETTINGS_TOGGLE_ON, SETTINGS_TREATED_AS_OFF, SETTINGS_UNKNOWN_HEADING,
    SETTINGS_WITHOUT_APPROVAL, SETTINGS_WRITING,
};
use hbs_workspace::{FolderError, PatchError, PathReason, SettingFault, WriteRefusal};

const DOCUMENT: &str = include_str!("../../../../docs/interfaces/hbs_view_settings.md");

/// The line under which the table of the items stands.
const ITEMS_TABLE: &str = "항목의 이름과 설명(`SETTINGS_ITEMS`):";
/// The line under which the table of the icons stands.
const ICONS_TABLE: &str =
    "아이콘 [출발점](`ux.md` 3: 상태 라벨은 아이콘과 낱말. 키트의 아이콘 스물에서 골랐다, OD-24):";
/// The line under which the table of the text functions stands.
const FUNCTIONS_TABLE: &str =
    "문구 함수(모두 [출발점]의 글이다. 따옴표 안의 낱말만 `ux.md`의 것이다):";

/// Catches a fixed string whose text differs from the document's table, and a constant of
/// the crate the table leaves out.
#[test]
fn the_table_of_fixed_strings_is_the_constants() {
    let constants = [
        ("SETTINGS_RESET", SETTINGS_RESET),
        ("SETTINGS_OPEN_FILE", SETTINGS_OPEN_FILE),
        ("SETTINGS_RELOAD", SETTINGS_RELOAD),
        ("SETTINGS_CHANGED_ON_DISK", SETTINGS_CHANGED_ON_DISK),
        ("SETTINGS_UNKNOWN_HEADING", SETTINGS_UNKNOWN_HEADING),
        ("SETTINGS_NEXT_AGENT", SETTINGS_NEXT_AGENT),
        ("SETTINGS_PENDING", SETTINGS_PENDING),
        ("SETTINGS_WRITING", SETTINGS_WRITING),
        ("SETTINGS_FILE_ERROR", SETTINGS_FILE_ERROR),
        ("SETTINGS_DRAWN_WITH_DEFAULT", SETTINGS_DRAWN_WITH_DEFAULT),
        ("SETTINGS_SEARCH_PLACEHOLDER", SETTINGS_SEARCH_PLACEHOLDER),
        ("SETTINGS_NO_MATCH", SETTINGS_NO_MATCH),
        ("SETTINGS_STEP_DOWN", SETTINGS_STEP_DOWN),
        ("SETTINGS_STEP_UP", SETTINGS_STEP_UP),
        ("SETTINGS_SIZE_SMALLEST", SETTINGS_SIZE_SMALLEST),
        ("SETTINGS_SIZE_LARGEST", SETTINGS_SIZE_LARGEST),
        ("SETTINGS_TREATED_AS_OFF", SETTINGS_TREATED_AS_OFF),
        ("SETTINGS_WITHOUT_APPROVAL", SETTINGS_WITHOUT_APPROVAL),
        ("SETTINGS_TOGGLE_ON", SETTINGS_TOGGLE_ON),
        ("SETTINGS_TOGGLE_OFF", SETTINGS_TOGGLE_OFF),
    ];
    let table = spec_table(DOCUMENT, "## 49.4 문구, 아이콘").unwrap();
    assert_eq!(table.header[..2], ["상수", "글"]);
    let mut named = Vec::new();
    for row in &table.rows {
        let names = code_spans(&row[0]);
        let texts = code_spans(&row[1]);
        assert_eq!(names.len(), texts.len(), "{row:?}");
        for (name, text) in names.into_iter().zip(texts) {
            let Some((_, value)) = constants.iter().find(|(constant, _)| *constant == name) else {
                panic!("the table names {name}, which the crate does not have");
            };
            assert_eq!(*value, text, "{name}");
            named.push(name);
        }
    }
    let all: Vec<&str> = constants.iter().map(|(name, _)| *name).collect();
    assert_eq!(named, all);
}

/// Catches an item whose key, category, control, name or description differs from the
/// document's table, and items out of the table's order.
#[test]
fn the_table_of_items_is_settings_items() {
    let table = spec_table(DOCUMENT, ITEMS_TABLE).unwrap();
    assert_eq!(table.header.len(), 5);
    let mut keys = Vec::new();
    for row in &table.rows {
        let row_keys = code_spans(&row[0]);
        let labels: Vec<&str> = row[3].split(", ").collect();
        assert_eq!(row_keys.len(), labels.len(), "{row:?}");
        for (key, label) in row_keys.into_iter().zip(labels) {
            let Some(item) = SETTINGS_ITEMS
                .iter()
                .find(|item| format!("{:?}", item.key) == key)
            else {
                panic!("the table names {key}, which no item has");
            };
            let category = SETTINGS_CATEGORIES
                .iter()
                .find(|(category, _)| *category == item.category)
                .map(|(_, word)| word.korean);
            assert_eq!(category, Some(row[1].as_str()), "{key}");
            assert_eq!(
                code_spans(&row[2]),
                [format!("{:?}", item.control)],
                "{key}"
            );
            assert_eq!(item.label, label, "{key}");
            assert_eq!(item.note, row[4], "{key}");
            keys.push(item.key);
        }
    }
    let order: Vec<_> = SETTINGS_ITEMS.iter().map(|item| item.key).collect();
    assert_eq!(keys, order);
}

/// Catches a banner or a line kind whose icon differs from the document's table, and a kind
/// the table leaves out.
#[test]
fn the_table_of_icons_is_the_icons_of_the_kinds() {
    let banners = [
        BannerKind::NotRead,
        BannerKind::FileNotUsable,
        BannerKind::ChangedOnDisk,
        BannerKind::InvalidValues,
    ];
    let lines = [
        ItemLineKind::Invalid,
        ItemLineKind::DrawnWithDefault,
        ItemLineKind::TreatedAsOff,
        ItemLineKind::WithoutApproval,
        ItemLineKind::Refused,
        ItemLineKind::Writing,
        ItemLineKind::NotStored,
        ItemLineKind::PathChecking,
        ItemLineKind::PathUnavailable,
        ItemLineKind::NextAgent,
    ];
    let icon_name = |icon: Icon| format!("Icon::{icon:?}");
    let table = spec_table(DOCUMENT, ICONS_TABLE).unwrap();
    let mut seen = 0;
    for row in &table.rows {
        let [icon] = code_spans(&row[1])[..] else {
            panic!("{row:?}");
        };
        for kind in code_spans(&row[0]) {
            let drawn = if row[0].starts_with("배너") {
                banners
                    .iter()
                    .find(|banner| format!("{banner:?}") == kind)
                    .map(|banner| icon_name(banner.icon()))
            } else {
                assert!(row[0].starts_with("줄"), "{row:?}");
                lines
                    .iter()
                    .find(|line| format!("{line:?}") == kind)
                    .map(|line| icon_name(line.icon()))
            };
            assert_eq!(drawn.as_deref(), Some(icon), "{kind}");
            seen += 1;
        }
    }
    assert_eq!(seen, banners.len() + lines.len());
}

/// Catches a key or an action that differs from the document's key table.
#[test]
fn the_key_table_is_the_keymap() {
    let table = spec_table(DOCUMENT, "## 49.9 키").unwrap();
    let mut previous: Option<String> = None;
    let mut rows = Vec::new();
    for row in &table.rows {
        let [key] = code_spans(&row[0])[..] else {
            panic!("{row:?}");
        };
        let action = if row[1] == "같다" {
            previous.clone().unwrap()
        } else {
            code_spans(&row[1])[0].to_owned()
        };
        previous = Some(action.clone());
        rows.push((key.to_owned(), action));
    }
    let keymap: Vec<(String, String)> = SETTINGS_SEARCH_KEYMAP
        .iter()
        .map(|(key, action)| ((*key).to_owned(), format!("{action:?}")))
        .collect();
    assert_eq!(rows, keymap);
}

/// Catches a text function whose fixed words differ from the document's table: every fixed
/// answer of these functions is a code span of its row.
#[test]
fn the_table_of_text_functions_holds_their_fixed_words() {
    let table = spec_table(DOCUMENT, FUNCTIONS_TABLE).unwrap();
    let row = |name: &str| -> Vec<String> {
        let row = table
            .rows
            .iter()
            .find(|row| code_spans(&row[0]).first() == Some(&name))
            .unwrap_or_else(|| panic!("no row {name}"));
        code_spans(&row[1]).into_iter().map(str::to_owned).collect()
    };
    let words = |name: &str, answers: Vec<String>| {
        let spans = row(name);
        for answer in answers {
            assert!(
                spans.contains(&answer),
                "{name}: {answer} is not in {spans:?}"
            );
        }
    };
    words(
        "fault_text_in",
        [
            SettingFault::WrongType,
            SettingFault::UnknownWord,
            SettingFault::NotAbsolutePath,
        ]
        .iter()
        .map(fault_text)
        .collect(),
    );
    words(
        "path_reason_text_in",
        [
            PathReason::Empty,
            PathReason::Missing,
            PathReason::NotAFile,
            PathReason::SettingError,
        ]
        .iter()
        .map(path_reason_text)
        .collect(),
    );
    words(
        "refusal_text_in",
        [
            WriteRefusal::ChangedOnDisk,
            WriteRefusal::Patch(PatchError::NotAScalar),
            WriteRefusal::Patch(PatchError::NotATable),
        ]
        .iter()
        .map(refusal_text)
        .collect(),
    );
    words(
        "no_folder_text_in(lang, e)",
        vec![no_folder_text(&FolderError::NoCall)],
    );
    words("broken_text_in(lang, p)", vec![broken_text(None)]);
}
