//! Package KEY-G2: the writes of the key file's model (`hbs_workspace.md` 「키 파일의 모델
//! Keymap」 7; `ux.md` 11 「키보드 범주」): the bytes each edit writes against hand-written
//! expectations, the refusals at the call, a file changed on disk, a row the patches cannot
//! remove, and the rows the key editor previews against the rows the write leaves.

use std::path::PathBuf;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_files::PatchError;
use hbs_keymap::{KeyContext, KeySequence, RowKind, RowReason, RowRef};
use hbs_workspace::{
    KeymapEdit, KeymapFile, KeymapWriteError, RowId, Stored, WriteRefusal, edited_rows,
    keymap_from_bytes,
};

use super::{Model, catalog, folders, id, model};

/// A row as its array, place, key, action and context read.
type RowWords = (
    RowKind,
    usize,
    Option<String>,
    Option<String>,
    Option<String>,
);

fn keys(text: &str) -> KeySequence {
    match KeySequence::parse(text) {
        Ok(keys) => keys,
        Err(error) => panic!("{text}: {error:?}"),
    }
}

fn bind(text: &str, action: &str, context: Option<KeyContext>) -> KeymapEdit {
    KeymapEdit::Bind {
        keys: keys(text),
        action: id(action),
        context,
    }
}

/// The row of `bytes` at `index` of the array `kind`, named by its place and content; a place
/// the bytes do not hold is named with no content.
fn row_in(bytes: &str, kind: RowKind, index: usize) -> RowId {
    let user = match keymap_from_bytes(bytes.as_bytes()) {
        Ok(user) => user,
        Err(error) => panic!("{error:?}"),
    };
    match user
        .rows
        .iter()
        .find(|row| row.kind == kind && row.index == index)
    {
        Some(row) => RowId::of(row),
        None => RowId {
            row: RowRef { kind, index },
            key: None,
            action: None,
            context: None,
        },
    }
}

/// The row of [`HAND`] at `index` of the array `kind`.
fn row(kind: RowKind, index: usize) -> RowId {
    row_in(HAND, kind, index)
}

/// A key file with comments, both arrays and a context, as a person writes it.
const HAND: &str = "# my keys\nversion = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n\n# second\n[[bind]]\nkey = \"ctrl-k ctrl-p\"\naction = \"shell.problems.show\"\ncontext = \"Shell\"\n\n[[unbind]]\nkey = \"f4\"\naction = \"shell.run.start\"\n";

/// A scratch app folder whose key file holds `bytes` (none when `None`), and the model over it
/// after its first read.
fn read_model(
    cx: &mut TestAppContext,
    name: &str,
    bytes: Option<&[u8]>,
) -> (PathBuf, PathBuf, Model) {
    let (root, app) = folders(name);
    let file = app.roaming.join(hbs_keymap::KEYMAP_FILE);
    if let Some(bytes) = bytes
        && let Err(error) = std::fs::write(&file, bytes)
    {
        panic!("writing {} failed: {error}", file.display());
    }
    let m = model(cx, Ok(app));
    cx.run_until_parked();
    (root, file, m)
}

fn write(
    cx: &mut TestAppContext,
    m: &Model,
    edits: Vec<KeymapEdit>,
) -> Result<(), KeymapWriteError> {
    let answer = cx.update(|cx| m.keymap.update(cx, |keymap, cx| keymap.write(edits, cx)));
    cx.run_until_parked();
    answer
}

/// KEY-C 7 and `hbs_files.md` 42 (「첫 쓰기」): with no key file, the first write makes it as
/// `version = 1` and the row, and the snapshot is that file's, its row applied; a default key
/// changed is one write of an `unbind` row and a `bind` row. The bytes are written by hand.
/// Catches a first write without the version, a write that leaves the snapshot on the old rows,
/// and a change of a default key that writes one row only.
#[gpui::test]
fn the_first_write_makes_the_file_with_its_version(cx: &mut TestAppContext) {
    let (root, file, m) = read_model(cx, "key-g2-first-write", None);
    assert_eq!(
        cx.read(|cx| m.keymap.read(cx).snapshot()).file,
        KeymapFile::Missing
    );
    write(cx, &m, vec![bind("ctrl-k ctrl-r", "shell.run.start", None)]).unwrap();
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n"
    );
    let shown = cx.read(|cx| m.keymap.read(cx).snapshot());
    assert_eq!(shown.file, KeymapFile::Read);
    assert_eq!(shown.stored, Stored::Yes);
    assert!(
        shown
            .table
            .bindings()
            .iter()
            .any(|b| b.keys == keys("ctrl-k ctrl-r"))
    );
    drop(m);
    std::fs::remove_dir_all(root).unwrap();

    let (root, file, m) = read_model(cx, "key-g2-first-default", None);
    write(
        cx,
        &m,
        vec![
            KeymapEdit::Unbind {
                keys: keys("f4"),
                action: id("shell.run.start"),
                context: Some(KeyContext::Shell),
            },
            bind("ctrl-k ctrl-r", "shell.run.start", Some(KeyContext::Shell)),
        ],
    )
    .unwrap();
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "version = 1\n\n[[unbind]]\nkey = \"f4\"\naction = \"shell.run.start\"\ncontext = \"Shell\"\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\ncontext = \"Shell\"\n"
    );
    let shown = cx.read(|cx| m.keymap.read(cx).snapshot());
    assert!(!shown.table.bindings().iter().any(|b| b.keys == keys("f4")));
    drop(m);
    std::fs::remove_dir_all(root).unwrap();
}

/// KEY-C 7: each edit changes only the bytes of its rows; comments, `version` and the other
/// rows stay (`ux.md` 11: 쓰기는 그 행의 바이트만 바꾸고 주석과 모르는 칸을 지킨다). A new key
/// keeps its row's place; [기본값으로] of an action removes its `bind` and `unbind` rows; [모두
/// 기본값으로] removes every row and keeps `version` and the comments. The expected bytes are
/// written by hand from `hbs_files.md` 42 and 42.1 (6). Catches a write that rewrites the file,
/// a reset that leaves a row of the action or takes another's, and a removal in the wrong order
/// (a row shifted under a later removal).
#[gpui::test]
fn each_edit_changes_only_the_bytes_of_its_rows(cx: &mut TestAppContext) {
    let cases: [(&str, Vec<KeymapEdit>, &str); 4] = [
        (
            "set-key",
            vec![KeymapEdit::SetRowKey {
                row: row(RowKind::Bind, 1),
                keys: keys("ctrl-k ctrl-m"),
            }],
            "# my keys\nversion = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n\n# second\n[[bind]]\nkey = \"ctrl-k ctrl-m\"\naction = \"shell.problems.show\"\ncontext = \"Shell\"\n\n[[unbind]]\nkey = \"f4\"\naction = \"shell.run.start\"\n",
        ),
        (
            "remove",
            vec![KeymapEdit::RemoveRow(row(RowKind::Bind, 0))],
            "# my keys\nversion = 1\n\n# second\n[[bind]]\nkey = \"ctrl-k ctrl-p\"\naction = \"shell.problems.show\"\ncontext = \"Shell\"\n\n[[unbind]]\nkey = \"f4\"\naction = \"shell.run.start\"\n",
        ),
        (
            "reset-action",
            vec![KeymapEdit::ResetAction(id("shell.run.start"))],
            "# my keys\nversion = 1\n\n# second\n[[bind]]\nkey = \"ctrl-k ctrl-p\"\naction = \"shell.problems.show\"\ncontext = \"Shell\"\n\n",
        ),
        (
            "reset-all",
            vec![KeymapEdit::ResetAll],
            "# my keys\nversion = 1\n\n# second\n\n",
        ),
    ];
    for (name, edits, want) in cases {
        let (root, file, m) = read_model(cx, &format!("key-g2-{name}"), Some(HAND.as_bytes()));
        write(cx, &m, edits).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), want, "{name}");
        let shown = cx.read(|cx| m.keymap.read(cx).snapshot());
        assert_eq!(shown.stored, Stored::Yes, "{name}");
        assert_eq!(
            shown.user.as_deref(),
            Some(&keymap_from_bytes(want.as_bytes()).unwrap()),
            "{name}: the snapshot is that of the bytes written"
        );
        drop(m);
        std::fs::remove_dir_all(root).unwrap();
    }
}

/// KEY-C 7 (`ADR 0065` 결정 1, 2): the write judges each edit first and refuses at once, with no
/// event and no byte written: the locked key at any place, a key for an action without keys, a
/// component key, an `unbind` that removes no default, a row that is not there, a new key on an
/// `unbind` row; and the state of the file: before the first read, a write while one runs, a
/// broken file. Catches a write path that reaches the locked key or a `no-key` action, and a
/// write over bytes the model does not know.
#[gpui::test]
fn a_write_is_judged_before_any_byte(cx: &mut TestAppContext) {
    let (root, file, m) = read_model(cx, "key-g2-judged", Some(HAND.as_bytes()));
    let events = m.events.borrow().len();
    let refused: [(KeymapEdit, KeymapWriteError); 7] = [
        (
            bind("ctrl-shift-f12", "shell.run.start", None),
            KeymapWriteError::Refused {
                edit: 0,
                reason: RowReason::LockedKey,
            },
        ),
        (
            bind(
                "ctrl-k ctrl-shift-f12",
                "shell.problems.show",
                Some(KeyContext::Shell),
            ),
            KeymapWriteError::Refused {
                edit: 0,
                reason: RowReason::LockedKey,
            },
        ),
        (
            bind("ctrl-k ctrl-x", "shell.safety.make_safe", None),
            KeymapWriteError::Refused {
                edit: 0,
                reason: RowReason::NoKeyPolicy,
            },
        ),
        (
            bind("ctrl-k enter", "shell.run.start", None),
            KeymapWriteError::Refused {
                edit: 0,
                reason: RowReason::ComponentKey,
            },
        ),
        (
            KeymapEdit::Unbind {
                keys: keys("f5"),
                action: id("shell.run.start"),
                context: None,
            },
            KeymapWriteError::Refused {
                edit: 0,
                reason: RowReason::NoDefaultToRemove,
            },
        ),
        (
            KeymapEdit::RemoveRow(row(RowKind::Bind, 7)),
            KeymapWriteError::RowChanged { edit: 0 },
        ),
        (
            KeymapEdit::SetRowKey {
                row: row(RowKind::Unbind, 0),
                keys: keys("f6"),
            },
            KeymapWriteError::NoSuchRow { edit: 0 },
        ),
    ];
    for (edit, want) in refused {
        assert_eq!(write(cx, &m, vec![edit.clone()]), Err(want), "{edit:?}");
    }
    assert_eq!(
        write(
            cx,
            &m,
            vec![
                KeymapEdit::ResetAll,
                bind("ctrl-shift-f12", "shell.run.start", None)
            ]
        ),
        Err(KeymapWriteError::Refused {
            edit: 1,
            reason: RowReason::LockedKey
        }),
        "one refused edit refuses the write"
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), HAND);
    assert_eq!(m.events.borrow().len(), events, "no event");

    // One write runs at a time.
    let first = cx.update(|cx| {
        m.keymap.update(cx, |keymap, cx| {
            let first = keymap.write(vec![KeymapEdit::ResetAll], cx);
            let second = keymap.write(vec![KeymapEdit::ResetAll], cx);
            (first, second, keymap.snapshot().stored.clone())
        })
    });
    assert_eq!(
        first,
        (Ok(()), Err(KeymapWriteError::Writing), Stored::Writing)
    );
    cx.run_until_parked();
    drop(m);
    std::fs::remove_dir_all(root).unwrap();

    let broken = b"version = 1\n[[bind]]\nkey = \"f6\n";
    let (root, file, m) = read_model(cx, "key-g2-broken", Some(broken));
    assert_eq!(
        write(cx, &m, vec![KeymapEdit::ResetAll]),
        Err(KeymapWriteError::FileNotUsable)
    );
    assert_eq!(std::fs::read(&file).unwrap(), broken.to_vec());
    drop(m);
    std::fs::remove_dir_all(root).unwrap();

    let (root, app) = folders("key-g2-not-read");
    let m = model(cx, Ok(app));
    assert_eq!(
        cx.update(|cx| m.keymap.update(cx, |keymap, cx| keymap
            .write(vec![KeymapEdit::ResetAll], cx))),
        Err(KeymapWriteError::NotRead),
        "a read runs"
    );
    cx.run_until_parked();
    drop(m);
    std::fs::remove_dir_all(root).unwrap();
}

/// KEY-C 7 (`ux.md` 11: 디스크에서 바뀐 파일에는 쓰지 않고 배너에 `다시 읽기`): a file changed on disk
/// after the last read is not written; the snapshot says `changed_on_disk` and why the edit was
/// not stored, the next write is refused at once, and a read lets writes through again. Catches
/// a write over bytes the model did not read.
#[gpui::test]
fn a_file_changed_on_disk_is_not_written(cx: &mut TestAppContext) {
    let (root, file, m) = read_model(cx, "key-g2-disk", Some(HAND.as_bytes()));
    let theirs = "version = 1\n# changed elsewhere\n";
    std::fs::write(&file, theirs).unwrap();
    write(cx, &m, vec![KeymapEdit::ResetAll]).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), theirs);
    let shown = cx.read(|cx| m.keymap.read(cx).snapshot());
    assert!(shown.changed_on_disk);
    assert_eq!(shown.stored, Stored::No(WriteRefusal::ChangedOnDisk));
    assert_eq!(
        write(cx, &m, vec![bind("ctrl-k ctrl-r", "shell.run.start", None)]),
        Err(KeymapWriteError::ChangedOnDisk)
    );
    cx.update(|cx| m.keymap.update(cx, |keymap, cx| keymap.reload(cx)));
    cx.run_until_parked();
    let shown = cx.read(|cx| m.keymap.read(cx).snapshot());
    assert!(!shown.changed_on_disk);
    assert_eq!(shown.stored, Stored::Yes);
    write(cx, &m, vec![bind("ctrl-k ctrl-r", "shell.run.start", None)]).unwrap();
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "version = 1\n# changed elsewhere\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n"
    );
    drop(m);
    std::fs::remove_dir_all(root).unwrap();
}

/// Review KEY-N1 F3 (judgment J144): a row with a part under a later header is a row of the
/// table, and the row patch cannot remove it (`NotATable`, `hbs_files.md` 42.1 (1)). The write
/// ends with that reason and the file is as it was. Catches a removal that cuts the row's later
/// part loose, and a failure the snapshot does not tell.
#[gpui::test]
fn a_row_the_patch_cannot_remove_says_why(cx: &mut TestAppContext) {
    let bytes = "version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-r\"\naction = \"shell.run.start\"\n\n[bind.when]\nx = 1\n";
    let (root, file, m) = read_model(cx, "key-g2-not-a-table", Some(bytes.as_bytes()));
    let user = cx
        .read(|cx| m.keymap.read(cx).snapshot())
        .user
        .clone()
        .unwrap();
    assert_eq!(user.rows.len(), 1, "the row is a row of the file");
    write(
        cx,
        &m,
        vec![KeymapEdit::RemoveRow(row_in(bytes, RowKind::Bind, 0))],
    )
    .unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), bytes);
    assert_eq!(
        cx.read(|cx| m.keymap.read(cx).snapshot()).stored,
        Stored::No(WriteRefusal::Patch(PatchError::NotATable))
    );
    drop(m);
    std::fs::remove_dir_all(root).unwrap();
}

/// `edited_rows` (what the key editor previews) gives the rows the write leaves: for each edit
/// of the hand file, the rows of the bytes written have the same arrays, places, keys, actions
/// and contexts. Catches a preview that puts a new row or a new key elsewhere than the write.
#[gpui::test]
fn the_previewed_rows_are_the_rows_written(cx: &mut TestAppContext) {
    let edits: [Vec<KeymapEdit>; 5] = [
        vec![bind("ctrl-k ctrl-t", "shell.problems.show", None)],
        vec![KeymapEdit::SetRowKey {
            row: row(RowKind::Bind, 0),
            keys: keys("ctrl-k ctrl-y"),
        }],
        vec![KeymapEdit::RemoveRow(row(RowKind::Bind, 0))],
        vec![
            KeymapEdit::Unbind {
                keys: keys("f4"),
                action: id("shell.run.start"),
                context: Some(KeyContext::Shell),
            },
            bind("ctrl-k ctrl-u", "shell.run.start", Some(KeyContext::Shell)),
        ],
        vec![KeymapEdit::ResetAction(id("shell.problems.show"))],
    ];
    let words = |user: &hbs_keymap::UserKeymap| -> Vec<RowWords> {
        let text =
            |field: &Option<hbs_keymap::RawField>| field.as_ref().and_then(|f| f.text.clone());
        user.rows
            .iter()
            .map(|row| {
                (
                    row.kind,
                    row.index,
                    text(&row.key),
                    text(&row.action),
                    text(&row.context),
                )
            })
            .collect()
    };
    for (n, edits) in edits.into_iter().enumerate() {
        let (root, file, m) = read_model(cx, &format!("key-g2-preview-{n}"), Some(HAND.as_bytes()));
        let before = keymap_from_bytes(HAND.as_bytes()).unwrap();
        let preview = edited_rows(Some(&before), &edits).unwrap();
        write(cx, &m, edits).unwrap();
        let after = keymap_from_bytes(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(words(&preview), words(&after), "edit {n}");
        let catalog = Arc::new(catalog());
        assert_eq!(
            hbs_keymap::effective(&catalog, Some(&preview)).bindings(),
            hbs_keymap::effective(&catalog, Some(&after)).bindings(),
            "edit {n}"
        );
        drop(m);
        std::fs::remove_dir_all(root).unwrap();
    }
}

/// Judgment J159 F2: a row is named by its place and its content. After the file was read again
/// with another row at that place, a removal and a new key of the row chosen before are refused
/// (`RowChanged`) and nothing is written; the row named as it is now is written. Catches a write
/// by place alone that changes another action's row.
#[gpui::test]
fn a_row_named_before_the_file_changed_is_not_written(cx: &mut TestAppContext) {
    let (root, file, m) = read_model(cx, "key-g2-row-changed", Some(HAND.as_bytes()));
    let before = row(RowKind::Bind, 0);
    let theirs =
        "version = 1\n\n[[bind]]\nkey = \"ctrl-k ctrl-q\"\naction = \"shell.problems.show\"\n";
    std::fs::write(&file, theirs).unwrap();
    cx.update(|cx| m.keymap.update(cx, |keymap, cx| keymap.reload(cx)));
    cx.run_until_parked();
    assert_eq!(
        write(cx, &m, vec![KeymapEdit::RemoveRow(before.clone())]),
        Err(KeymapWriteError::RowChanged { edit: 0 })
    );
    assert_eq!(
        write(
            cx,
            &m,
            vec![KeymapEdit::SetRowKey {
                row: before,
                keys: keys("ctrl-k ctrl-m"),
            }]
        ),
        Err(KeymapWriteError::RowChanged { edit: 0 })
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), theirs);
    write(
        cx,
        &m,
        vec![KeymapEdit::RemoveRow(row_in(theirs, RowKind::Bind, 0))],
    )
    .unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "version = 1\n\n");
    drop(m);
    std::fs::remove_dir_all(root).unwrap();
}

/// Judgment J159 F4: a new key of a user row is judged as a `bind` row of its action and context
/// (the locked key at either place, a component key), and an `unbind` of the locked key is
/// refused as the locked key whatever its action. Catches a judgment that reads the row's place
/// and not its keys.
#[gpui::test]
fn a_new_key_and_an_unbind_of_the_locked_key_are_judged(cx: &mut TestAppContext) {
    let (root, file, m) = read_model(cx, "key-g2-judged-row", Some(HAND.as_bytes()));
    for (keys_text, reason) in [
        ("ctrl-shift-f12", RowReason::LockedKey),
        ("ctrl-k ctrl-shift-f12", RowReason::LockedKey),
        ("ctrl-k tab", RowReason::ComponentKey),
    ] {
        assert_eq!(
            write(
                cx,
                &m,
                vec![KeymapEdit::SetRowKey {
                    row: row(RowKind::Bind, 1),
                    keys: keys(keys_text),
                }]
            ),
            Err(KeymapWriteError::Refused { edit: 0, reason }),
            "{keys_text}"
        );
    }
    for (action, context) in [
        ("shell.safety.make_safe", None),
        ("shell.safety.make_safe", Some(KeyContext::Settings)),
        ("shell.run.start", Some(KeyContext::Shell)),
    ] {
        assert_eq!(
            write(
                cx,
                &m,
                vec![KeymapEdit::Unbind {
                    keys: keys("ctrl-shift-f12"),
                    action: id(action),
                    context,
                }]
            ),
            Err(KeymapWriteError::Refused {
                edit: 0,
                reason: RowReason::LockedKey
            }),
            "{action}"
        );
    }
    assert_eq!(std::fs::read_to_string(&file).unwrap(), HAND);
    drop(m);
    std::fs::remove_dir_all(root).unwrap();
}

/// Judgment J159 F3: a write whose file would be over the limits is refused before anything is
/// written: more rows than `KEYMAP_ROWS_MAX` at the call (`TooManyRows`), more bytes than
/// `KEYMAP_MAX_BYTES` on the background executor (`stored` says why). Catches a write that leaves
/// a file whose whole user layer is then not applied.
#[gpui::test]
fn a_write_over_the_limits_is_refused(cx: &mut TestAppContext) {
    let limit = hbs_keymap::KEYMAP_ROWS_MAX;
    let mut full = String::from("version = 1\n");
    for _ in 0..limit {
        full.push_str("\n[[bind]]\nkey = \"ctrl-k ctrl-x\"\naction = \"shell.problems.show\"\n");
    }
    let (root, file, m) = read_model(cx, "key-g2-too-many", Some(full.as_bytes()));
    assert_eq!(
        cx.read(|cx| m.keymap.read(cx).snapshot()).file,
        KeymapFile::Read
    );
    assert_eq!(
        write(cx, &m, vec![bind("ctrl-k ctrl-y", "shell.run.start", None)]),
        Err(KeymapWriteError::TooManyRows {
            count: limit + 1,
            limit
        })
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), full);
    drop(m);
    std::fs::remove_dir_all(root).unwrap();

    let max = hbs_keymap::KEYMAP_MAX_BYTES as usize;
    let mut large = String::from("version = 1\n# ");
    large.push_str(&"x".repeat(max - large.len() - 20));
    large.push('\n');
    let (root, file, m) = read_model(cx, "key-g2-too-large", Some(large.as_bytes()));
    write(cx, &m, vec![bind("ctrl-k ctrl-y", "shell.run.start", None)]).unwrap();
    let shown = cx.read(|cx| m.keymap.read(cx).snapshot());
    match &shown.stored {
        Stored::No(WriteRefusal::TooLarge { size, limit }) => {
            assert!(*size > *limit);
            assert_eq!(*limit, hbs_keymap::KEYMAP_MAX_BYTES);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(std::fs::read_to_string(&file).unwrap(), large);
    drop(m);
    std::fs::remove_dir_all(root).unwrap();
}
