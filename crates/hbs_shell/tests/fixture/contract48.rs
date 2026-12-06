//! One test per property of the fixtures of contract 48, `close_window`, `contract48`,
//! `layout_text` and the two new rows of `keys` (S2-CGa row 2; S2-CG plan 6.4), checked with
//! small rules written here, never with the code under test; the copy tests of the fixed
//! strings and bounds; and their evidence in `ux.md` and the reference (plan G-3).

use super::{REFERENCE, UX, section};
use crate::support::{code_spans, spec_table};
use hbs_shell::{
    CLOSE_WINDOW_CANCEL, CLOSE_WINDOW_CHOICES, CLOSE_WINDOW_NAMES_MAX, CLOSE_WINDOW_TITLE,
    FILE_FINDER, FINDER_FOREGROUND_MAX, FINDER_MORE, FINDER_RESULTS_MAX, LAYOUT_TEXT_EXCERPT_MAX,
    LayoutState, PreferredSize, Region, SETTINGS_OPEN, ShellAction, close_window_message_in,
    finder_more_reason,
    fixtures::{
        Evidence, expected_close_window, expected_contract48_strings, expected_keymap,
        layout_text_v2,
    },
};
use hbs_ui::{UiLanguage, UiPhrase};

/// The paragraph "창을 닫을 때" of `ux.md` 2.1.1, up to the next bold paragraph title.
fn close_paragraph() -> &'static str {
    let tabs = section(UX, "#### 2.1.1 문서 탭과 가운데 영역 (1단계)");
    let start = tabs
        .find("**창을 닫을 때**")
        .expect("the paragraph 창을 닫을 때");
    let rest = &tabs[start..];
    let end = rest.find("**새 문서와 경로 창**").unwrap_or(rest.len());
    &rest[..end]
}

/// The paragraph "파일 찾기" of `ux.md` 2.1.2, to the end of that section.
fn finder_paragraph() -> &'static str {
    let palette = section(UX, "#### 2.1.2 명령 팔레트 (1단계)");
    let start = palette
        .find("**파일 찾기**")
        .expect("the paragraph 파일 찾기");
    &palette[start..]
}

/// `n` with a comma between groups of three digits, as `ux.md` writes counts (`2,000`).
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

// --- the two new key rows ---------------------------------------------------------------

#[test]
fn the_keymap_ends_with_the_file_finder_and_the_settings_keys() {
    let rows = expected_keymap();
    assert_eq!(rows.len(), 12);
    let last: Vec<_> = rows[10..]
        .iter()
        .map(|(key, action, _)| (*key, *action))
        .collect();
    assert_eq!(
        last,
        [
            ("ctrl-p", ShellAction::ToggleFileFinder),
            ("ctrl-,", ShellAction::OpenSettings)
        ]
    );
    // The ten rows of contracts 4 and 46 keep their places and actions.
    let first: Vec<_> = rows[..10].iter().map(|(_, action, _)| *action).collect();
    assert!(!first.contains(&ShellAction::ToggleFileFinder));
    assert!(!first.contains(&ShellAction::OpenSettings));
}

#[test]
fn every_key_with_key_table_evidence_is_that_row_of_its_reference_table() {
    let mut seen = 0;
    for (key, _, evidence) in expected_keymap() {
        let Evidence::ZedKeyTable {
            section,
            heading,
            does,
            source,
        } = evidence
        else {
            continue;
        };
        seen += 1;
        assert!(
            heading.starts_with(&format!("### {section} ")),
            "{key}: {heading} is not section {section}"
        );
        let table = spec_table(REFERENCE, heading).unwrap();
        assert_eq!(table.header, ["키", "동작", "출처"], "{key}: {heading}");
        // The key cell is the key alone; a key the table gives inside the settings window is
        // written "창 안 `key`" and is another row.
        let rows: Vec<_> = table
            .rows
            .iter()
            .filter(|row| row[0] == format!("`{key}`"))
            .collect();
        assert_eq!(rows.len(), 1, "{key}: one row of {heading} gives the key");
        assert_eq!(rows[0][1], does, "{key}");
        assert_eq!(code_spans(&rows[0][2]), [source], "{key}");
    }
    assert_eq!(seen, 1, "ctrl-, follows the key table of reference 3.2");
}

#[test]
fn the_zed_keys_not_taken_are_rows_of_reference_9_9_and_not_in_the_keymap() {
    // S2-CG plan 6.3 item 12 and `ux.md` 2.1.1: save as, save all, save without format,
    // close window, quit, the second file finder key, open files, open, new file.
    let not_taken = [
        ("workspace::SaveAs", "ctrl-shift-s"),
        ("workspace::SaveAll", "ctrl-k s"),
        ("workspace::SaveWithoutFormat", "ctrl-k ctrl-shift-s"),
        ("workspace::CloseWindow", "ctrl-shift-w"),
        ("zed::Quit", "ctrl-q"),
        ("file_finder::Toggle", "ctrl-e"),
        ("workspace::OpenFiles", "ctrl-o"),
        ("workspace::Open", "ctrl-k ctrl-o"),
        ("workspace::NewFile", "ctrl-n"),
    ];
    let table = spec_table(REFERENCE, "### 9.9 Windows 기본 키").unwrap();
    let column = |name: &str| table.header.iter().position(|cell| cell == name).unwrap();
    let (action_at, key_at) = (column("동작"), column("키"));
    let keys: Vec<_> = expected_keymap()
        .into_iter()
        .map(|(key, _, _)| key)
        .collect();
    for (action, key) in not_taken {
        assert!(
            table.rows.iter().any(|row| {
                code_spans(&row[action_at]).first() == Some(&action)
                    && code_spans(&row[key_at]).contains(&key)
            }),
            "{key}: no row of 9.9 binds it to {action}"
        );
        assert!(!keys.contains(&key), "{key} is not taken (ux.md 2.1.1)");
    }
}

// --- the window-close confirmation -------------------------------------------------------

#[test]
fn the_close_window_strings_equal_their_hand_written_copies() {
    let copy = expected_close_window();
    let pair = |phrase: UiPhrase| [phrase.english, phrase.korean];
    assert_eq!(pair(CLOSE_WINDOW_TITLE), copy.title);
    assert_eq!(CLOSE_WINDOW_CHOICES.map(pair), copy.choices);
    for ((titles, korean), english) in copy.messages.iter().zip(&copy.english_messages) {
        assert_eq!(close_window_message_in(titles, UiLanguage::Korean), *korean);
        assert_eq!(
            close_window_message_in(titles, UiLanguage::English),
            *english
        );
    }
    assert_eq!(
        (CLOSE_WINDOW_CANCEL, CLOSE_WINDOW_CANCEL),
        (copy.initial, copy.cancel)
    );
    assert_eq!(CLOSE_WINDOW_NAMES_MAX, copy.names_max);
}

#[test]
fn the_close_window_confirmation_is_the_one_of_ux_2_1_1() {
    let copy = expected_close_window();
    let paragraph = close_paragraph();
    // ux.md is written in Korean: the Korean halves are its words.
    assert!(paragraph.contains(&format!("| 제목 | `{}` |", copy.title[1])));
    let choices = copy
        .choices
        .map(|[_, choice]| format!("`{choice}`"))
        .join(" / ");
    assert!(paragraph.contains(&format!("| 단추(이 순서) | {choices} |")));
    assert!(paragraph.contains("나머지는 `외 {n}개`다"));
    let cancel = copy.choices[copy.cancel][1];
    assert!(paragraph.contains(&format!("뜰 때의 포커스와 `Escape`는 `{cancel}`다")));
    assert_eq!(copy.names_max, 8);
    assert!(paragraph.contains("글에 드는 제목은 여덟 개까지다"));
}

#[test]
fn the_close_window_messages_name_the_titles_in_order_and_count_the_rest() {
    let copy = expected_close_window();
    assert_eq!(copy.choices[copy.cancel], ["Cancel", "취소"]);
    assert_eq!(copy.initial, copy.cancel);
    let counts: Vec<_> = copy
        .messages
        .iter()
        .map(|(titles, _)| titles.len())
        .collect();
    assert_eq!(counts, [1, copy.names_max, copy.names_max + 3]);
    for (titles, message) in &copy.messages {
        assert!(message.ends_with("의 변경 내용을 저장할까요?"), "{message}");
        let mut at = 0;
        for (index, title) in titles.iter().enumerate() {
            let quoted = format!("'{title}'");
            if index < copy.names_max {
                let found = message[at..]
                    .find(&quoted)
                    .unwrap_or_else(|| panic!("{message}: {quoted} after byte {at}"));
                at += found + quoted.len();
            } else {
                assert!(!message.contains(&quoted), "{message}: {quoted}");
            }
        }
        let rest = titles.len().saturating_sub(copy.names_max);
        if rest > 0 {
            assert!(message.contains(&format!(" 외 {rest}개의 ")), "{message}");
        } else {
            assert!(!message.contains(" 외 "), "{message}");
        }
    }
}

// --- the strings and bounds of the finder, the keys and the layout text -----------------

#[test]
fn the_contract_48_strings_equal_their_hand_written_copies() {
    let copy = expected_contract48_strings();
    assert_eq!(FILE_FINDER, copy.file_finder);
    assert_eq!(SETTINGS_OPEN, copy.settings_open);
    assert_eq!([FINDER_MORE.english, FINDER_MORE.korean], copy.finder_more);
    for (more, [english, korean]) in copy.finder_more_reasons {
        assert_eq!(finder_more_reason(UiLanguage::English, more), english);
        assert_eq!(finder_more_reason(UiLanguage::Korean, more), korean);
    }
    assert_eq!(FINDER_RESULTS_MAX, copy.finder_results_max);
    assert_eq!(FINDER_FOREGROUND_MAX, copy.finder_foreground_max);
    assert_eq!(LAYOUT_TEXT_EXCERPT_MAX, copy.layout_text_excerpt_max);
}

#[test]
fn the_finder_strings_and_bounds_are_the_ones_of_ux_2_1_2() {
    let copy = expected_contract48_strings();
    let finder = finder_paragraph();
    assert!(finder.contains(&format!(
        "고르기 목록이 받는 줄은 {}개까지다",
        copy.finder_results_max
    )));
    assert!(finder.contains(&format!("마지막 줄 `{}`", copy.finder_more[1])));
    assert!(finder.contains(&format!(
        "목록이 {}개를 넘으면",
        grouped(copy.finder_foreground_max)
    )));
    assert!(copy.finder_foreground_max > copy.finder_results_max);
}

#[test]
fn the_command_ids_are_in_the_shell_namespace_and_not_shell_commands() {
    let copy = expected_contract48_strings();
    for id in [copy.file_finder, copy.settings_open] {
        assert!(id.starts_with("shell."), "{id}");
        assert!(
            !super::shell_ids().contains(&id),
            "{id} is registered by the assembly, not one of the shell's four"
        );
    }
    assert_ne!(copy.file_finder, copy.settings_open);
}

// --- the layout text ----------------------------------------------------------------------

const REGION_NAMES: [&str; 5] = ["left", "center", "right", "bottom", "auxiliary"];

/// The text of one `preferred` member, from the plain formatting of `f32`.
fn preferred_text(preferred: PreferredSize) -> String {
    match preferred {
        PreferredSize::Flexible => "\"flexible\"".to_owned(),
        PreferredSize::WidthRem(value) => format!("{{\"width_rem\":{value:?}}}"),
        PreferredSize::HeightRem(value) => format!("{{\"height_rem\":{value:?}}}"),
    }
}

#[test]
fn the_layout_text_is_one_line_with_each_member_once_per_place() {
    let fixture = layout_text_v2();
    let text = fixture.text;
    // One line without a line break at the end: the bytes of the data file (`hbs_shell.md` 48.11).
    assert!(!text.contains(['\r', '\n']));
    // The first member is the version, 2 (package UXR-WORK).
    let first = &text[1..text.find(',').unwrap()];
    let (name, value) = first.split_once(':').unwrap();
    assert!(text.starts_with('{'));
    assert_eq!((name, value), ("\"version\"", "2"));
    assert_eq!(text.matches('{').count(), text.matches('}').count());
    for (member, times) in [
        ("version", 1),
        ("normal_bounds", 1),
        ("maximized", 1),
        ("regions", 1),
        ("open", 5),
        ("preferred", 5),
        ("active_panel", 5),
        ("places", 1),
        ("panel", 2),
        ("region", 2),
    ]
    .into_iter()
    .chain(REGION_NAMES.map(|name| (name, 1)))
    {
        assert_eq!(
            text.matches(&format!("\"{member}\":")).count(),
            times,
            "{member}"
        );
    }
}

#[test]
fn the_layout_text_says_what_its_state_holds() {
    let fixture = layout_text_v2();
    let (text, state) = (fixture.text, &fixture.state);
    let bounds = state.normal_bounds;
    assert!(text.contains(&format!(
        "\"normal_bounds\":{{\"x\":{:?},\"y\":{:?},\"width\":{:?},\"height\":{:?}}}",
        bounds.x, bounds.y, bounds.width, bounds.height
    )));
    assert!(text.contains(&format!("\"maximized\":{}", state.maximized)));
    for (name, region) in REGION_NAMES.into_iter().zip(&state.regions) {
        let active = match &region.active_panel {
            Some(id) => format!("\"{id}\""),
            None => "null".to_owned(),
        };
        let member = format!(
            "\"{name}\":{{\"open\":{},\"preferred\":{},\"active_panel\":{active}}}",
            region.open,
            preferred_text(region.preferred)
        );
        assert!(text.contains(&member), "{member}");
    }
    // Text other than ASCII is written as it is.
    assert!(text.contains("\"개요\""));
    // The places in their order, each region in snake case (package UXR-WORK).
    let places: Vec<String> = state
        .places
        .iter()
        .map(|place| {
            // The member's name is a wire field name: a JSON key in a literal is refused
            // outside `hbs_wire` (`tools/policy/wire-keys.txt`), so it is put in as a value.
            format!(
                "{{\"panel\":\"{}\",\"{}\":\"{}\"}}",
                place.panel,
                "region",
                format!("{:?}", place.region).to_lowercase()
            )
        })
        .collect();
    assert!(text.ends_with(&format!(",\"places\":[{}]}}", places.join(","))));
}

#[test]
fn the_layout_state_is_valid_and_differs_from_the_default_in_every_region() {
    let state = layout_text_v2().state;
    assert_eq!(state.validate(), Ok(()));
    let default = LayoutState::default();
    assert_ne!(state.normal_bounds, default.normal_bounds);
    assert_ne!(state.maximized, default.maximized);
    assert_ne!(state.places, default.places);
    for region in Region::ALL {
        assert_ne!(
            state.regions[region.index()],
            default.regions[region.index()],
            "{region:?}"
        );
    }
    // A negative coordinate, a fraction, both open values and a missing active panel.
    assert!(state.normal_bounds.x < 0.);
    assert!(state.regions.iter().any(|region| !region.open));
    assert!(
        state
            .regions
            .iter()
            .any(|region| region.active_panel.is_none())
    );
}
