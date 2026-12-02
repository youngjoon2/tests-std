//! Contract change KEY-C, package KEY-G1: the key file's model `Keymap` (`hbs_workspace.md`
//! 「키 파일의 모델 Keymap」) and the bytes of a key file through `parse_toml` and
//! `decode_keymap` (judgment J140: the cases `hbs_keymap` cannot reach from bytes). Package
//! KEY-G2: the writes (`writes`).

mod writes;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AppContext, Entity, TestAppContext};
use hbs_keymap::{
    ActionDecl, ActionId, BindingSource, Catalog, DefaultDecl, KeyContext, KeyPolicy,
    KeymapFileError, RowOutcome,
};
use hbs_testkit::scratch_dir;
use hbs_workspace::{
    AppFolders, FolderError, Keymap, KeymapBytesError, KeymapEvent, KeymapFile, keymap_from_bytes,
};

/// The folder of the hand-written key files (`hbs_keymap.md` 13).
fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s12/keymap")
}

fn read(name: &str) -> Vec<u8> {
    let path = folder().join(name);
    match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("reading {} failed: {error}", path.display()),
    }
}

/// The lines of `keymap.cases` after its header, without comments.
fn case_lines() -> Vec<String> {
    let text = match String::from_utf8(read("keymap.cases")) {
        Ok(text) => text,
        Err(error) => panic!("keymap.cases is not UTF-8: {error}"),
    };
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("hbs-keymap-cases 1"));
    lines
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(str::to_owned)
        .collect()
}

/// What `keymap_from_bytes` answers, as the case file writes it: `syntax`, one of the
/// spellings of `hbs_keymap.md` 7.4, or the number of rows.
fn outcome(bytes: &[u8]) -> String {
    match keymap_from_bytes(bytes) {
        Ok(user) => format!("rows {}", user.rows.len()),
        Err(KeymapBytesError::Broken(_)) => "syntax".to_owned(),
        Err(KeymapBytesError::Refused(error)) => error.as_str().to_owned(),
    }
}

/// Judgment J140: every key file of `keymap.cases` read from its bytes through `parse_toml`
/// and `decode_keymap` gives what its case says: the file error of its `file|` line (`syntax`
/// for `syntax.keymap.toml` is the parser's), or rows, as many as its `row|` lines; the CRLF
/// copy of a `crlf|` file the same; each `literal|` text the error its line names. Catches a
/// reader that sends the parser's refusal to `decode_keymap`, takes a broken file for an empty
/// layer, or reads CRLF otherwise.
#[test]
fn every_case_file_decodes_from_its_bytes_as_its_case_says() {
    let lines = case_lines();
    let mut expected: Vec<(String, String)> = Vec::new();
    let mut checked_syntax = false;
    let mut literals = 0;
    for line in &lines {
        let fields: Vec<&str> = line.split('|').collect();
        match fields.as_slice() {
            ["case", file] => expected.push(((*file).to_owned(), "rows 0".to_owned())),
            ["file", error, _] => {
                let last = expected.last_mut().unwrap();
                last.1 = (*error).to_owned();
                checked_syntax |= *error == "syntax";
            }
            ["row", ..] => {
                let last = expected.last_mut().unwrap();
                let count: usize = last.1.strip_prefix("rows ").unwrap().parse().unwrap();
                last.1 = format!("rows {}", count + 1);
            }
            ["crlf", file, case] => {
                let crlf: Vec<u8> = String::from_utf8(read(file))
                    .unwrap()
                    .replace('\n', "\r\n")
                    .into_bytes();
                let want = expected.iter().find(|(name, _)| name == case).unwrap();
                assert_eq!(outcome(&crlf), want.1, "the CRLF copy of {file}");
            }
            ["literal", name, text, error] => {
                literals += 1;
                let bytes = text.replace("\\n", "\n");
                assert_eq!(outcome(bytes.as_bytes()), *error, "{name}");
            }
            _ => {}
        }
    }
    assert!(checked_syntax, "the syntax case is reached");
    assert!(literals > 0, "the literal lines are reached");
    for (file, want) in expected {
        assert_eq!(outcome(&read(&file)), want, "{file}");
    }
}

/// A drawn byte string: a key file of rows made of whole lines, sometimes with a broken piece
/// (a quote left open, bytes that are not UTF-8, a row array written inline or as a table, a
/// stray byte).
fn drawn_bytes(seed: &mut u64) -> Vec<u8> {
    let fields: [&[u8]; 9] = [
        b"key = \"ctrl-k ctrl-s\"\n",
        b"key = \"f4\"\n",
        b"key = \"ctrl-shift-f12\"\n",
        b"action = \"shell.run.start\"\n",
        b"action = \"shell.no_such\"\n",
        b"context = \"Shell\"\n",
        b"context = 5\n",
        b"when = 1\n",
        b"# note\r\n",
    ];
    let broken: [&[u8]; 8] = [
        b"key = \"",
        b"\xff\xfe",
        b"bind = []\n",
        b"[bind]\n",
        "한 = 1\n".as_bytes(),
        b"version = \"1\"\n",
        b"version = 1\n",
        b"]]",
    ];
    let mut next = || {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed
    };
    let mut bytes = Vec::new();
    if next() % 10 < 8 {
        bytes.extend_from_slice(b"version = 1\n");
    }
    for _ in 0..next() % 8 {
        bytes.extend_from_slice(if next() % 3 == 0 {
            b"\n[[unbind]]\n"
        } else {
            b"\n[[bind]]\n"
        });
        for _ in 0..next() % 4 {
            bytes.extend_from_slice(fields[(next() % fields.len() as u64) as usize]);
        }
        if next() % 20 == 0 {
            bytes.extend_from_slice(broken[(next() % broken.len() as u64) as usize]);
        }
        if next() % 40 == 0 {
            bytes.push((next() % 256) as u8);
        }
    }
    bytes
}
/// Judgment J140 (`hbs_keymap.md` 14, KEY-N1 item 5 from bytes): over 4000 drawn byte strings
/// (a fixed seed) `parse_toml` and `decode_keymap` answer without a panic, the effective table
/// over a decoded layer has one outcome per row, and the bytes given are not changed. Catches a
/// slice at a range the parser gave that the text does not hold, and a decoder that assumes a
/// valid file.
#[test]
fn any_bytes_decode_without_a_panic() {
    let catalog = catalog();
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut decoded = 0;
    for round in 0..4000 {
        let bytes = drawn_bytes(&mut seed);
        let kept = bytes.clone();
        if let Ok(user) = keymap_from_bytes(&bytes) {
            decoded += 1;
            let table = hbs_keymap::effective(&catalog, Some(&user));
            assert_eq!(table.rows().len(), user.rows.len(), "round {round}");
        }
        assert_eq!(bytes, kept, "round {round}");
    }
    assert!(decoded > 1000, "the drawn bytes reach the rows: {decoded}");
    assert!(
        decoded < 4000,
        "the drawn bytes reach the refusals too: {decoded}"
    );
}

fn id(text: &str) -> ActionId {
    match ActionId::new(text) {
        Some(id) => id,
        None => panic!("{text} is no action id"),
    }
}

/// A small catalog: the locked action and two free commands, `shell.run.start` with `f4`.
fn catalog() -> Catalog {
    let action = |text: &str, contexts: Vec<KeyContext>, policy, passes| ActionDecl {
        id: id(text),
        contexts,
        policy,
        passes_composition: passes,
        shows_key_of: None,
    };
    let built = Catalog::new(
        vec![
            action(
                "shell.safety.make_safe",
                vec![KeyContext::Shell, KeyContext::Settings],
                KeyPolicy::NoKey,
                true,
            ),
            action(
                "shell.run.start",
                vec![KeyContext::Shell],
                KeyPolicy::Free,
                false,
            ),
            action(
                "shell.problems.show",
                vec![KeyContext::Shell],
                KeyPolicy::Free,
                false,
            ),
        ],
        vec![DefaultDecl {
            keys: "f4".into(),
            action: id("shell.run.start"),
            context: KeyContext::Shell,
            fixed: false,
        }],
    );
    match built {
        Ok(catalog) => catalog,
        Err(error) => panic!("the test catalog is refused: {error:?}"),
    }
}

/// A model over scratch app folders, with the events it emits recorded.
struct Model {
    keymap: Entity<Keymap>,
    events: Rc<RefCell<Vec<KeymapEvent>>>,
    _subscription: gpui::Subscription,
}

fn model(cx: &mut TestAppContext, folders: Result<AppFolders, FolderError>) -> Model {
    let catalog = Arc::new(catalog());
    let keymap = cx.new(|cx| {
        let mut keymap = Keymap::new(folders, catalog);
        keymap.reload(cx);
        keymap
    });
    let events = Rc::new(RefCell::new(Vec::new()));
    let sink = events.clone();
    let subscription = cx.update(|cx| {
        cx.subscribe(&keymap, move |_, event: &KeymapEvent, _| {
            sink.borrow_mut().push(event.clone())
        })
    });
    Model {
        keymap,
        events,
        _subscription: subscription,
    }
}

fn folders(name: &str) -> (PathBuf, AppFolders) {
    let root = scratch_dir(name);
    let roaming = root.join("roaming");
    let local = root.join("local");
    for folder in [&roaming, &local] {
        if let Err(error) = std::fs::create_dir(folder) {
            panic!("creating {} failed: {error}", folder.display());
        }
    }
    (
        root,
        AppFolders {
            roaming: Arc::from(roaming.as_path()),
            local: Arc::from(local.as_path()),
        },
    )
}

/// `hbs_workspace.md` KEY-C 3 to 6: before the first read ends the snapshot is `NotRead` with
/// the default table (the start does not wait for the file); a folder without the file reads as
/// `Missing` and creates nothing; a file with a row reads as `Read` with that row in the table;
/// a broken file is `Broken`, its table the default one, and its bytes stay as they were; each
/// read ends in one `Changed`. Catches a model that writes or creates the file, takes a broken
/// file for an empty layer, or shows a table of rows it did not apply.
#[gpui::test]
fn the_model_reads_the_file_as_it_is_and_never_writes(cx: &mut TestAppContext) {
    let (root, app) = folders("key-g1-keymap-model");
    let file = app.roaming.join(hbs_keymap::KEYMAP_FILE);
    let m = model(cx, Ok(app.clone()));
    let first = cx.read(|cx| m.keymap.read(cx).snapshot());
    assert_eq!(first.file, KeymapFile::NotRead);
    assert_eq!(first.user, None);
    assert_eq!(*first.table, hbs_keymap::effective(&catalog(), None));
    cx.run_until_parked();
    let missing = cx.read(|cx| m.keymap.read(cx).snapshot());
    assert_eq!(missing.file, KeymapFile::Missing);
    assert!(!file.exists(), "reading creates nothing");
    assert_eq!(m.events.borrow().len(), 1);

    let rows = b"version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n";
    std::fs::write(&file, rows).unwrap();
    cx.update(|cx| m.keymap.update(cx, |keymap, cx| keymap.reload(cx)));
    cx.run_until_parked();
    let read = cx.read(|cx| m.keymap.read(cx).snapshot());
    assert_eq!(read.file, KeymapFile::Read);
    assert_eq!(read.user.as_ref().map(|user| user.rows.len()), Some(1));
    assert!(matches!(read.table.rows(), [RowOutcome::Applied(_)]));
    assert!(read.table.bindings().iter().any(|binding| {
        binding.source == BindingSource::User && binding.keys.canonical() == "ctrl-k ctrl-r"
    }));

    let broken = b"version = 1\n\n[[bind]]\nkey = \"ctrl-k\naction = \"shell.run.start\"\n";
    std::fs::write(&file, broken).unwrap();
    cx.update(|cx| m.keymap.update(cx, |keymap, cx| keymap.reload(cx)));
    cx.run_until_parked();
    let shown = cx.read(|cx| m.keymap.read(cx).snapshot());
    assert!(
        matches!(shown.file, KeymapFile::Broken(_)),
        "{:?}",
        shown.file
    );
    assert!(shown.file.is_error());
    assert_eq!(shown.user, None);
    assert_eq!(*shown.table, hbs_keymap::effective(&catalog(), None));
    assert_eq!(std::fs::read(&file).unwrap(), broken.to_vec());
    assert_eq!(m.events.borrow().len(), 3);
    drop(m);
    std::fs::remove_dir_all(root).unwrap();
}

/// KEY-C 3: reloads called while a read runs merge into one more read after it; a file of
/// another version is `Refused` with its spelling; without folders nothing is read and nothing
/// is emitted. Catches a reload lost while a read runs, one read per call, and a read without
/// folders.
#[gpui::test]
fn reloads_merge_and_a_refused_file_says_why(cx: &mut TestAppContext) {
    let (root, app) = folders("key-g1-keymap-merge");
    let file = app.roaming.join(hbs_keymap::KEYMAP_FILE);
    std::fs::write(&file, b"version = 2\n").unwrap();
    let m = model(cx, Ok(app));
    cx.update(|cx| {
        m.keymap.update(cx, |keymap, cx| {
            keymap.reload(cx);
            keymap.reload(cx);
            keymap.reload(cx);
        })
    });
    cx.run_until_parked();
    assert_eq!(
        m.events.borrow().len(),
        2,
        "the first read and one merged read"
    );
    let shown = cx.read(|cx| m.keymap.read(cx).snapshot());
    match &shown.file {
        KeymapFile::Refused(error @ KeymapFileError::VersionUnknown { .. }) => {
            assert_eq!(error.as_str(), "version-unknown")
        }
        other => panic!("{other:?}"),
    }
    drop(m);
    std::fs::remove_dir_all(root).unwrap();

    let none = model(cx, Err(FolderError::NoCall));
    cx.run_until_parked();
    assert!(none.events.borrow().is_empty());
    let shown = cx.read(|cx| none.keymap.read(cx).snapshot());
    assert_eq!(shown.file, KeymapFile::NoFolder(FolderError::NoCall));
    assert!(cx.read(|cx| none.keymap.read(cx).path().is_err()));
}
