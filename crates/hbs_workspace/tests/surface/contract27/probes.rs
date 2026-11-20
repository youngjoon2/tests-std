//! The probes of S2-CG plan 9 that contract 27 row a answers (`hbs_workspace.md` 27.12):
//! checks 2, 6, 9 and 10. Check 5 has no test means (27.12). They run on every build, so a
//! machine where an answer does not hold fails here.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use gpui::{AppContext, Context, EventEmitter, TestAppContext};
use hbs_files::{TomlError, parse_toml};
use hbs_schema::TreeKind;
use hbs_text::ByteRange;
use hbs_workspace::fixtures::{SETTINGS_DUPLICATE_KEY, SETTINGS_SYNTAX_ERROR};
use hbs_workspace::{UiStateFault, ui_state_from_text};

use crate::support::{Recorder, Scratch, write_project};

/// The relative paths under a folder (segments joined with `/`) and whether each is a folder,
/// sorted; or the kind of the first error.
type Walk = Result<Vec<(String, bool)>, ErrorKind>;

/// Lists every entry under `root` without following links, the way a scan walks: iteratively,
/// with `read_dir` and the entry's own file type.
fn walk(root: &Path) -> Walk {
    let mut found = Vec::new();
    let mut pending = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
        let entries = fs::read_dir(root.join(&relative)).map_err(|error| error.kind())?;
        for entry in entries {
            let entry = entry.map_err(|error| error.kind())?;
            let kind = entry.file_type().map_err(|error| error.kind())?;
            let path = relative.join(entry.file_name());
            let text: Vec<String> = path
                .iter()
                .map(|segment| segment.to_string_lossy().into_owned())
                .collect();
            found.push((text.join("/"), kind.is_dir()));
            if kind.is_dir() && !kind.is_symlink() {
                pending.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// A small entity that walks a folder the way the project service will: the walk on the
/// background executor, the result applied and emitted on the foreground.
struct WalkProbe {
    walked: Option<Walk>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Walked(Walk);

impl EventEmitter<Walked> for WalkProbe {}

impl WalkProbe {
    fn start(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        let walking = cx.background_spawn(async move { walk(&root) });
        cx.spawn(async move |this, cx| {
            let walked = walking.await;
            let applied = this.update(cx, |probe, cx| {
                probe.walked = Some(walked.clone());
                cx.emit(Walked(walked));
            });
            if let Err(error) = applied {
                panic!("the probe was released before its walk ended: {error}");
            }
        })
        .detach();
    }
}

/// Check 2: the test platform runs a `std::fs` folder walk given to the background executor,
/// and the foreground task that applies its result, when the test parks the executor. Before
/// that nothing of the walk is observable.
#[gpui::test]
fn probe_check_2_a_background_folder_walk_is_applied_when_the_test_parks(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws27-probe-walk");
    write_project(&scratch);
    let probe = cx.new(|_| WalkProbe { walked: None });
    let seen = Recorder::<Walked>::new(&probe, cx);

    let root = scratch.root().to_path_buf();
    probe.update(cx, |probe, cx| probe.start(root, cx));
    assert_eq!(probe.read_with(cx, |probe, _| probe.walked.clone()), None);
    assert!(seen.take().is_empty());

    cx.run_until_parked();
    let folder = |path: &str| (path.to_owned(), true);
    let file = |path: &str| (path.to_owned(), false);
    let expected: Walk = Ok(vec![
        folder(".hbstudio"),
        folder(".hbstudio/packs"),
        file(".hbstudio/packs/README.md"),
        file("README.md"),
        folder("drafts"),
        folder("target"),
        file("target/build.log"),
        folder("tests"),
        file("tests/boot.hbt"),
        folder("tests/runs"),
        file("tests/runs/run-0001.log"),
        folder("tests/전원 시험"),
        file("tests/전원 시험/power cycle.hbt"),
    ]);
    assert_eq!(
        probe.read_with(cx, |probe, _| probe.walked.clone()),
        Some(expected.clone())
    );
    assert_eq!(seen.take(), [Walked(expected)]);
    scratch.finish();
}

/// `ERROR_PRIVILEGE_NOT_HELD`: the account may not create symbolic links.
const PRIVILEGE_NOT_HELD: i32 = 1314;

/// Check 6: a test can make a link entry with `std` alone only as a directory symbolic link,
/// which needs the symbolic-link privilege or Windows developer mode; a junction needs a
/// Win32 call (`std`'s `junction_point` is not stable in the pinned toolchain). Both outcomes
/// of the one `std` call are asserted, so the test holds on every machine, and the line it
/// prints says which one this machine gave. When the link is made, `read_dir` reports it as a
/// symbolic link that a walk does not enter.
#[test]
fn probe_check_6_a_link_entry_needs_the_symbolic_link_privilege() {
    let scratch = Scratch::new("ws27-probe-link");
    let inside = scratch.write(&["folder", "a.hbt"], b"");
    let folder = inside.parent().unwrap().to_path_buf();
    let link = folder.with_file_name("link");
    match std::os::windows::fs::symlink_dir(&folder, &link) {
        Ok(()) => {
            assert!(
                fs::symlink_metadata(&link)
                    .unwrap()
                    .file_type()
                    .is_symlink()
            );
            let root = folder.parent().unwrap();
            let entry = fs::read_dir(root)
                .unwrap()
                .map(Result::unwrap)
                .find(|entry| entry.file_name() == "link")
                .unwrap();
            assert!(entry.file_type().unwrap().is_symlink());
            // A directory symbolic link is not a folder to `FileType::is_dir`, so the walk
            // lists it and does not enter it.
            assert_eq!(
                walk(root),
                Ok(vec![
                    ("folder".to_owned(), true),
                    ("folder/a.hbt".to_owned(), false),
                    ("link".to_owned(), false),
                ])
            );
            println!("probe check 6: this machine made a directory symbolic link");
        }
        Err(error) => {
            assert_eq!(error.raw_os_error(), Some(PRIVILEGE_NOT_HELD), "{error}");
            assert!(!link.exists());
            println!("probe check 6: this machine refused the symbolic link (privilege not held)");
        }
    }
    scratch.finish();
}

/// The line of a `Malformed` fault.
fn malformed_line(text: &str) -> usize {
    match ui_state_from_text(text.as_bytes()) {
        Err(UiStateFault::Malformed { line, .. }) => line,
        other => panic!("not malformed: {other:?}\n{text}"),
    }
}

/// Check 9: `serde_json` into derived structs with `deny_unknown_fields` refuses a repeated
/// member and an unknown member, at the top and inside `session`, and says the line of that
/// member. A repeated `version` is refused by the first pass, which skips unknown members.
#[test]
fn probe_check_9_repeated_and_unknown_members_are_refused_at_every_level() {
    let cases = [
        (include_str!("ui_state/repeated_top.json"), 5),
        (include_str!("ui_state/repeated_version.json"), 4),
        (include_str!("ui_state/repeated_session.json"), 9),
        (include_str!("ui_state/unknown_top.json"), 7),
        (include_str!("ui_state/unknown_session.json"), 9),
    ];
    for (text, line) in cases {
        assert_eq!(malformed_line(text), line, "{text}");
    }
}

/// Check 10: the stage-1 `parse_toml` tree gives each root key with the range of the key and
/// of its value and the value's kind, counts a byte order mark and CRLF in the ranges, keeps a
/// key under a table out of the root, and refuses a key written twice and a broken text.
#[test]
fn probe_check_10_the_stage_1_toml_tree_gives_root_keys_with_ranges_and_refuses_duplicates() {
    let range = |start, end| ByteRange { start, end };
    let tree = parse_toml(b"theme_mode = \"dark\"\nui_font_size = 18\n").unwrap();
    let mode = tree.root.get("theme_mode").unwrap();
    assert_eq!(mode.key_range, range(0, 10));
    assert_eq!(mode.value.range, range(13, 19));
    assert_eq!(mode.value.kind, TreeKind::Text("dark".to_owned()));
    let size = tree.root.get("ui_font_size").unwrap();
    assert_eq!(size.key_range, range(20, 32));
    assert_eq!(size.value.range, range(35, 37));
    assert_eq!(size.value.kind, TreeKind::Integer(18));

    let bom = parse_toml("\u{feff}ui_font_size = 18\r\ntheme_mode = 'x'\r\n".as_bytes()).unwrap();
    let size = bom.root.get("ui_font_size").unwrap();
    assert_eq!(
        (size.key_range, size.value.range),
        (range(3, 15), range(18, 20))
    );
    let mode = bom.root.get("theme_mode").unwrap();
    assert_eq!(
        (mode.key_range, mode.value.range),
        (range(22, 32), range(35, 38))
    );

    let table = parse_toml(b"[ui]\nui_font_size = 18\n").unwrap();
    assert!(table.root.get("ui_font_size").is_none());
    assert!(matches!(
        table.root.get("ui").unwrap().value.kind,
        TreeKind::Table(_)
    ));

    for broken in [SETTINGS_DUPLICATE_KEY, SETTINGS_SYNTAX_ERROR] {
        assert!(matches!(parse_toml(broken), Err(TomlError::Syntax { .. })));
    }
    assert!(matches!(
        parse_toml(b"a = 1\n\xff"),
        Err(TomlError::InvalidUtf8 { valid_up_to: 6 })
    ));
}
