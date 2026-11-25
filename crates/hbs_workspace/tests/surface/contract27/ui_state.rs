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
    RECENT_FOLDERS_MAX, SESSION_TABS_MAX, SessionState, UI_STATE_FILE, UI_STATE_MAX_BYTES,
    UI_STATE_VERSION, UiState, UiStateEvent, UiStateFault, UiStateLoad, UiStateSaveFailure,
    UiStateStore, UiStateTextError, ui_state_from_text, ui_state_to_text,
};

use super::{shared_between_threads, value};

const V1: &str = include_str!("ui_state/v1.json");
const V1_REORDERED: &str = include_str!("ui_state/v1_reordered.json");
const V1_MINIMAL: &str = include_str!("ui_state/v1_minimal.json");
const VERSIONS: &str = include_str!("ui_state/versions.jsonl");
const MALFORMED: &str = include_str!("ui_state/malformed.jsonl");
const BOUNDS: &str = include_str!("ui_state/bounds.json");
const TOO_MANY_FOLDERS: &str = include_str!("ui_state/too_many_folders.json");
const TOO_MANY_OPEN: &str = include_str!("ui_state/too_many_open.json");

fn emits<T: EventEmitter<E>, E: 'static>() {}

fn path(text: &str) -> Arc<Path> {
    Arc::from(PathBuf::from(text))
}

/// The state of `ui_state/v1.json`, written by hand.
fn state_v1() -> UiState {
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
        }),
    }
}

/// The state of `ui_state/v1_minimal.json`.
fn state_minimal() -> UiState {
    UiState {
        conversation_choices: Default::default(),
        layout: None,
        layout_rejected: Some("거절된 배치 글".to_owned()),
        recent_folders: Vec::new(),
        session: None,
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
    assert_eq!(UI_STATE_VERSION, 1);
    assert_eq!(RECENT_FOLDERS_MAX, 10);
    assert_eq!(SESSION_TABS_MAX, 64);
}

/// The text is one line in the member order of 27.8, with an absent value as `null`, strings
/// escaped and non-ASCII text as it is: exactly the hand-written files.
#[test]
fn the_text_of_a_state_is_the_hand_written_text() {
    assert_eq!(ui_state_to_text(&state_v1()).as_deref(), Ok(V1));
    assert_eq!(
        ui_state_to_text(&state_minimal()).as_deref(),
        Ok(V1_MINIMAL)
    );
}

/// Reading takes the members in any order, with white space and CRLF line breaks.
#[test]
fn the_hand_written_texts_read_as_their_states() {
    assert_eq!(ui_state_from_text(V1.as_bytes()), Ok(state_v1()));
    assert_eq!(ui_state_from_text(V1_REORDERED.as_bytes()), Ok(state_v1()));
    assert!(V1_REORDERED.contains("\r\n"));
    assert_eq!(
        ui_state_from_text(V1_MINIMAL.as_bytes()),
        Ok(state_minimal())
    );
}

#[test]
fn a_state_reads_back_from_its_text() {
    let mut states = vec![state_v1(), state_minimal()];
    let mut both = state_v1();
    both.layout_rejected = Some("줄\n바꿈 \t탭 \u{3000} \\ \"끝\"".to_owned());
    both.session = Some(SessionState {
        folder: path(r"C:\hbs-fixture\p"),
        open: Vec::new(),
        active: None,
        choices: Vec::new(),
    });
    states.push(both);
    for state in states {
        let text = ui_state_to_text(&state).unwrap();
        assert!(!text.contains('\n'), "{text}");
        assert_eq!(ui_state_from_text(text.as_bytes()), Ok(state));
    }
}

/// A `version` that is not the number 1 is `Version` with its JSON text, whatever the rest.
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
            version("2"),
            version("\"1\""),
            version("1.0"),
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
    assert_eq!(lines.len(), 14);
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
    let mut at_limit = V1_MINIMAL.as_bytes().to_vec();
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
    let mut state = state_v1();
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
