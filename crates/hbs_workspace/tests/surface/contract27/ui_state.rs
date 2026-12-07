//! The text form of the UI state, which row a wrote (`hbs_workspace.md` 27.8): the constants,
//! the hand-written texts beside this file and what each decodes to.
//!
//! Every text that holds a `version` member is a data file beside this one: `version` is a
//! name of `tools/policy/wire-keys.txt`, so no Rust string literal outside `hbs_wire` may hold
//! it as a JSON key (S2-CG decisions 8).

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::EventEmitter;
use hbs_workspace::{
    BREAKPOINT_FOLDERS_MAX, BREAKPOINT_TEXT_MAX, COLUMN_WIDTH_MAX, ColumnWidths, DocumentPlace,
    EXPANDED_ROWS_MAX, EXPANSION_FOLDERS_MAX, FOLDER_BREAKPOINTS_MAX, FileBreakpoints,
    FolderBreakpoints, KeptBreakpoint, RECENT_FOLDERS_MAX, SESSION_TABS_MAX, SessionState,
    TreeExpansion, UI_STATE_FILE, UI_STATE_MAX_BYTES, UI_STATE_VERSION, UiState, UiStateEvent,
    UiStateFault, UiStateLoad, UiStateSaveFailure, UiStateStore, UiStateTextError,
    ui_state_from_text, ui_state_to_text,
};

use super::{shared_between_threads, value};

const V3: &str = include_str!("ui_state/v3.json");
const V3_REORDERED: &str = include_str!("ui_state/v3_reordered.json");
const V3_MINIMAL: &str = include_str!("ui_state/v3_minimal.json");
const VERSIONS: &str = include_str!("ui_state/versions.jsonl");
const MALFORMED: &str = include_str!("ui_state/malformed.jsonl");
const BOUNDS: &str = include_str!("ui_state/bounds.json");
const BREAKPOINT_BOUNDS: &str = include_str!("ui_state/breakpoint_bounds.jsonl");
const TOO_MANY_FOLDERS: &str = include_str!("ui_state/too_many_folders.json");
const TOO_MANY_OPEN: &str = include_str!("ui_state/too_many_open.json");

fn emits<T: EventEmitter<E>, E: 'static>() {}

fn path(text: &str) -> Arc<Path> {
    Arc::from(PathBuf::from(text))
}

/// The state of `ui_state/v3.json`, written by hand: version 3 (package UXR-W3M) with the
/// carets and scrolls of both open documents, the expansions of two folders (one with no row),
/// one column width, and the kept breakpoints of two files of one folder (one turned off, one
/// line text with quotes and a backslash, a path with a space and Korean).
fn state_v3() -> UiState {
    let project = r"C:\hbs-fixture\프로젝트 폴더";
    let cycle = r"C:\hbs-fixture\프로젝트 폴더\tests\전원 시험\power cycle.hbt";
    UiState {
        conversation_choices: Default::default(),
        layout: Some(r#"레이아웃 "글" \ 그대로"#.to_owned()),
        layout_rejected: None,
        recent_folders: vec![path(project), path(r"C:\hbs-fixture\다른 폴더")],
        session: Some(SessionState {
            folder: path(project),
            open: vec![
                path(r"C:\hbs-fixture\프로젝트 폴더\tests\boot.hbt"),
                path(cycle),
            ],
            active: Some(path(cycle)),
            choices: Vec::new(),
            places: vec![
                DocumentPlace {
                    path: path(r"C:\hbs-fixture\프로젝트 폴더\tests\boot.hbt"),
                    line: 12,
                    column: 5,
                    top_line: 3,
                },
                DocumentPlace {
                    path: path(cycle),
                    line: 1,
                    column: 1,
                    top_line: 1,
                },
            ],
        }),
        expansions: vec![
            TreeExpansion {
                folder: path(project),
                rows: vec![
                    "folder:tests".to_owned(),
                    "file:tests/boot.hbt".to_owned(),
                    "section:tests".to_owned(),
                ],
            },
            TreeExpansion {
                folder: path(r"C:\hbs-fixture\다른 폴더"),
                rows: Vec::new(),
            },
        ],
        columns: ColumnWidths {
            results_history: Some(360),
            run_summary: None,
        },
        breakpoints: vec![FolderBreakpoints {
            folder: path(project),
            files: vec![
                FileBreakpoints {
                    path: path(r"tests\boot.hbt"),
                    breakpoints: vec![
                        kept(7, "    psu.out on", true),
                        kept(12, r#"  expect "끝" \ 그대로"#, false),
                    ],
                },
                FileBreakpoints {
                    path: path(r"tests\전원 시험\power cycle.hbt"),
                    breakpoints: vec![kept(3, "call 전원", true)],
                },
            ],
        }],
    }
}

fn kept(line: u32, text: &str, on: bool) -> KeptBreakpoint {
    KeptBreakpoint {
        line,
        text: Arc::from(text),
        on,
    }
}

/// The state of `ui_state/v3_minimal.json`.
fn state_minimal() -> UiState {
    UiState {
        conversation_choices: Default::default(),
        layout: None,
        layout_rejected: Some("거절된 배치 글".to_owned()),
        recent_folders: Vec::new(),
        session: None,
        expansions: Vec::new(),
        columns: Default::default(),
        breakpoints: Vec::new(),
    }
}

#[test]
fn the_ui_state_types_are_comparable_values() {
    value::<SessionState>();
    value::<UiState>();
    value::<UiStateFault>();
    value::<UiStateTextError>();
    value::<UiStateLoad>();
    value::<UiStateSaveFailure>();
    value::<UiStateEvent>();
    shared_between_threads::<UiState>();
    emits::<UiStateStore, UiStateEvent>();
}

/// S2-CG plan 4.2 and OD-16, [ours] where marked: written here by hand.
#[test]
fn the_ui_state_constants() {
    assert_eq!(UI_STATE_FILE, "ui-state.json");
    assert_eq!(UI_STATE_MAX_BYTES, 1_048_576);
    assert_eq!(RECENT_FOLDERS_MAX, 10);
    assert_eq!(SESSION_TABS_MAX, 64);
    // Package UXR-WORK: the bounds of its new members; package UXR-W3M: version 3 and the
    // bounds of the kept breakpoints.
    assert_eq!(UI_STATE_VERSION, 3);
    assert_eq!(BREAKPOINT_FOLDERS_MAX, 4);
    assert_eq!(FOLDER_BREAKPOINTS_MAX, 128);
    assert_eq!(BREAKPOINT_TEXT_MAX, 256);
    assert_eq!(EXPANSION_FOLDERS_MAX, RECENT_FOLDERS_MAX);
    assert_eq!(EXPANDED_ROWS_MAX, 512);
    assert_eq!(COLUMN_WIDTH_MAX, 65_536);
}

/// The text is one line in the member order of 27.8, with an absent value as `null`, strings
/// escaped and non-ASCII text as it is: exactly the hand-written files.
#[test]
fn the_text_of_a_state_is_the_hand_written_text() {
    assert_eq!(ui_state_to_text(&state_v3()).as_deref(), Ok(V3));
    assert_eq!(
        ui_state_to_text(&state_minimal()).as_deref(),
        Ok(V3_MINIMAL)
    );
}

/// Reading takes the members in any order, with white space and CRLF line breaks.
#[test]
fn the_hand_written_texts_read_as_their_states() {
    assert_eq!(ui_state_from_text(V3.as_bytes()), Ok(state_v3()));
    assert_eq!(ui_state_from_text(V3_REORDERED.as_bytes()), Ok(state_v3()));
    assert!(V3_REORDERED.contains("\r\n"));
    assert_eq!(
        ui_state_from_text(V3_MINIMAL.as_bytes()),
        Ok(state_minimal())
    );
}

#[test]
fn a_state_reads_back_from_its_text() {
    let mut states = vec![state_v3(), state_minimal()];
    let mut both = state_v3();
    both.layout_rejected = Some("줄\n바꿈 \t탭 \u{3000} \\ \"끝\"".to_owned());
    both.session = Some(SessionState {
        folder: path(r"C:\hbs-fixture\p"),
        open: Vec::new(),
        active: None,
        choices: Vec::new(),
        places: Vec::new(),
    });
    states.push(both);
    for state in states {
        let text = ui_state_to_text(&state).unwrap();
        assert!(!text.contains('\n'), "{text}");
        assert_eq!(ui_state_from_text(text.as_bytes()), Ok(state));
    }
}

/// A `version` that is not the number 3 is `Version` with its JSON text, whatever the rest:
/// version 1, the shape before package UXR-WORK, and version 2, the shape before package
/// UXR-W3M, too.
#[test]
fn another_version_is_refused_with_its_text() {
    let found: Vec<UiStateFault> = VERSIONS
        .lines()
        .map(|line| ui_state_from_text(line.as_bytes()).unwrap_err())
        .collect();
    let version = |text: &str| UiStateFault::Version {
        found: Arc::from(text),
    };
    assert_eq!(
        found,
        [
            version("1"),
            version("2"),
            version("\"3\""),
            version("3.0"),
            version("null"),
            version("0")
        ]
    );
}

/// Not JSON, not an object, a missing member at each level (a missing `version` too), a
/// member of the wrong type, a recent folder twice (also by another spelling of one path),
/// text after the object, bytes that are not UTF-8: each is `Malformed`.
#[test]
fn a_text_of_another_shape_is_malformed() {
    let lines: Vec<&str> = MALFORMED.lines().collect();
    // Package UXR-WORK added five: a place's line of 0, a place listed twice, a column width of
    // 0, a folder's expansion listed twice, `columns` missing. Package UXR-W3M added the last
    // ten: `breakpoints` missing, a breakpoint folder listed twice, a file of one folder listed
    // twice, a line of 0, a path with a drive, with `..`, with `\`, a line text with a line
    // break, `on` that is no boolean, an unknown member of a breakpoint.
    assert_eq!(lines.len(), 29);
    for line in lines {
        assert!(
            matches!(
                ui_state_from_text(line.as_bytes()),
                Err(UiStateFault::Malformed { line: 1, .. })
            ),
            "{line}"
        );
    }
    assert!(matches!(
        ui_state_from_text(b"{\xff}"),
        Err(UiStateFault::Malformed { .. })
    ));
}

/// Ten recent folders and sixty-four tabs are taken; one more of either is `Malformed`.
#[test]
fn the_recent_folders_and_the_tabs_are_bounded() {
    let bounded = ui_state_from_text(BOUNDS.as_bytes()).unwrap();
    assert_eq!(bounded.recent_folders.len(), RECENT_FOLDERS_MAX);
    assert_eq!(bounded.session.unwrap().open.len(), SESSION_TABS_MAX);
    for text in [TOO_MANY_FOLDERS, TOO_MANY_OPEN] {
        assert!(matches!(
            ui_state_from_text(text.as_bytes()),
            Err(UiStateFault::Malformed { line: 1, .. })
        ));
    }
}

/// The writer keeps no bound: a state over a bound has a text, and that text is refused when
/// read (`hbs_workspace.md` 27.8, the caller's duty).
#[test]
fn a_state_over_a_bound_is_written_and_refused_when_read() {
    let mut over = state_minimal();
    over.recent_folders = (0..=RECENT_FOLDERS_MAX)
        .map(|n| path(&format!(r"C:\hbs-fixture\folder {n}")))
        .collect();
    let text = ui_state_to_text(&over).unwrap();
    assert!(matches!(
        ui_state_from_text(text.as_bytes()),
        Err(UiStateFault::Malformed { .. })
    ));
}

/// A text of `UI_STATE_MAX_BYTES` bytes is read; one byte more is `TooLarge` before any
/// decoding.
#[test]
fn a_text_over_the_size_bound_is_too_large() {
    let mut at_limit = V3_MINIMAL.as_bytes().to_vec();
    at_limit.resize(UI_STATE_MAX_BYTES, b' ');
    assert_eq!(ui_state_from_text(&at_limit), Ok(state_minimal()));
    at_limit.push(b' ');
    assert_eq!(
        ui_state_from_text(&at_limit),
        Err(UiStateFault::TooLarge {
            size: 1_048_577,
            limit: 1_048_576
        })
    );
}

/// A path that is not Unicode text has no JSON string: the first such path is named.
#[test]
fn a_path_that_is_not_unicode_has_no_text() {
    let odd: Arc<Path> = Arc::from(Path::new(&OsString::from_wide(&[
        u16::from(b'C'),
        u16::from(b':'),
        u16::from(b'\\'),
        0xDC00,
    ])));
    let mut state = state_v3();
    state.recent_folders.push(Arc::clone(&odd));
    assert_eq!(
        ui_state_to_text(&state),
        Err(UiStateTextError::PathNotUnicode(odd))
    );
}

type StoreNew = fn(
    Result<hbs_workspace::AppFolders, hbs_workspace::FolderError>,
    &mut gpui::Context<UiStateStore>,
) -> UiStateStore;

#[test]
fn the_store_calls_have_their_listed_signatures() {
    let _: StoreNew = UiStateStore::new;
    let _: fn(&mut UiStateStore, &mut gpui::Context<UiStateStore>) = UiStateStore::load;
    let _: fn(&mut UiStateStore, UiState, &mut gpui::Context<UiStateStore>) = UiStateStore::save;
    let _: fn(&UiStateStore) -> bool = UiStateStore::idle;
}

/// Package UXR-W3M: four breakpoint folders, 128 breakpoints in a folder (over two files) and a
/// line text of 256 bytes are taken; a fifth folder, a 129th breakpoint or a 257th byte is
/// `Malformed`. The texts are the lines of `ui_state/breakpoint_bounds.jsonl`, taken and refused
/// in turn.
#[test]
fn the_kept_breakpoints_are_bounded() {
    let lines: Vec<&str> = BREAKPOINT_BOUNDS.lines().collect();
    assert_eq!(lines.len(), 6);
    for pair in lines.chunks(2) {
        let taken = ui_state_from_text(pair[0].as_bytes());
        assert!(taken.is_ok(), "{taken:?}");
        assert!(matches!(
            ui_state_from_text(pair[1].as_bytes()),
            Err(UiStateFault::Malformed { line: 1, .. })
        ));
    }
    let counted = |line: &str| match ui_state_from_text(line.as_bytes()) {
        Ok(state) => (
            state.breakpoints.len(),
            state.breakpoints[0]
                .files
                .iter()
                .map(|file| file.breakpoints.len())
                .sum::<usize>(),
        ),
        Err(fault) => panic!("{fault:?}"),
    };
    assert_eq!(counted(lines[0]).0, BREAKPOINT_FOLDERS_MAX);
    assert_eq!(counted(lines[2]).1, FOLDER_BREAKPOINTS_MAX);
    match ui_state_from_text(lines[4].as_bytes()) {
        Ok(state) => assert_eq!(
            state.breakpoints[0].files[0].breakpoints[0].text.len(),
            BREAKPOINT_TEXT_MAX
        ),
        Err(fault) => panic!("{fault:?}"),
    }
}
