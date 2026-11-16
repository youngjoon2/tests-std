// Fixed fabricated inputs and bounded properties require successful operations.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use hbs_agent::{
    ApplyError, Attachment, AttachmentId, Collection, DocumentResult, EntryKind, Freshness,
    INVALID_UTF8_EXCERPT_BYTES, MAX_EXTRA_ENTRIES, MAX_RESULT_BYTES, Proposal, WORKSPACE_MARKER,
    Workspace, WorkspaceErrorKind, fixtures,
};
use hbs_doc::{ChangePart, DiffApplyError, Document, Edit, Editor, Span};

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);
const SENTINEL: &[u8] = b"outside fixture stays byte exact\r\n";

struct Sandbox {
    root: PathBuf,
    workspace: PathBuf,
    outside: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/t033-tests");
        fs::create_dir_all(&parent).unwrap();
        let parent = parent.canonicalize().unwrap();
        let root = parent.join(format!(
            "contract-{}-{} 한글 😀",
            std::process::id(),
            NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
        ));
        assert!(root.starts_with(&parent));
        fs::create_dir(&root).unwrap();
        let workspace = root.join("작업 공간 😀");
        let outside = root.join("outside");
        fs::create_dir(&workspace).unwrap();
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("sentinel.bin"), SENTINEL).unwrap();
        Self {
            root,
            workspace,
            outside,
        }
    }

    fn assert_outside_unchanged(&self) {
        // T033 acceptance 10: every operation leaves the sibling's bytes intact.
        assert_eq!(
            fs::read(self.outside.join("sentinel.bin")).unwrap(),
            SENTINEL
        );
        assert_eq!(fs::read_dir(&self.outside).unwrap().count(), 1);
    }

    fn assert_workspace_empty(&self) {
        // T033 acceptance 2: validation failures write neither marker nor copies.
        assert_eq!(fs::read_dir(&self.workspace).unwrap().count(), 0);
        self.assert_outside_unchanged();
    }

    fn reset_workspace(&self) {
        Workspace::cleanup(&self.workspace).unwrap();
        assert!(!self.workspace.exists());
        self.assert_outside_unchanged();
        fs::create_dir(&self.workspace).unwrap();
    }

    fn finish(self) {
        if self.workspace.exists() {
            if self.workspace.join(WORKSPACE_MARKER).exists() {
                Workspace::cleanup(&self.workspace).unwrap();
            } else {
                // Unowned test roots must be empty; never recursively remove them.
                fs::remove_dir(&self.workspace).unwrap();
            }
        }
        self.assert_outside_unchanged();
        fs::remove_file(self.outside.join("sentinel.bin")).unwrap();
        fs::remove_dir(&self.outside).unwrap();
        fs::remove_dir(&self.root).unwrap();
        assert!(!self.root.exists());
    }
}

fn editor(bytes: &[u8]) -> Editor {
    Editor::new(Document::parse(bytes).unwrap())
}

fn attachment(id: u64, name: &str, editor: &Editor) -> Attachment {
    Attachment {
        id: AttachmentId(id),
        name: name.to_owned(),
        document: editor.snapshot(),
        revision: editor.revision(),
    }
}

fn proposal(collection: &Collection, index: usize) -> &Proposal {
    match &collection.documents[index].result {
        DocumentResult::Proposal(proposal) => proposal,
        result => panic!("expected a proposal, got {result:?}"),
    }
}

fn change_whole_document(editor: &mut Editor, text: &str) {
    editor
        .apply(&[Edit::Replace {
            span: Span {
                start: 0,
                end: editor.document().as_bytes().len(),
            },
            text: text.to_owned(),
        }])
        .unwrap();
}

#[test]
fn prepare_copies_current_unsaved_bytes_and_unicode_names_exactly() {
    let sandbox = Sandbox::new();
    let original = "\u{feff}# old\r\n# keep\n# final without newline";
    let mut first = editor(original.as_bytes());
    let current = "\u{feff}# unsaved 한글 😀\r\n# keep\n# final without newline";
    change_whole_document(&mut first, current);
    let second = editor(b"# second\n");
    let workspace = Workspace::prepare(
        &sandbox.workspace,
        vec![
            attachment(1, "한글 공백 😀.csv", &first),
            attachment(2, "second.csv", &second),
        ],
    )
    .unwrap();

    // T033 acceptance 1 / I1 / WU-4: unsaved snapshot, BOM, mixed endings and EOF survive.
    assert_eq!(workspace.root(), sandbox.workspace);
    assert_eq!(
        fs::read(sandbox.workspace.join("한글 공백 😀.csv")).unwrap(),
        current.as_bytes()
    );
    assert_eq!(
        fs::read(sandbox.workspace.join("second.csv")).unwrap(),
        b"# second\n"
    );
    let collected = workspace.collect().unwrap();
    assert_eq!(collected.documents.len(), 2);
    assert_eq!(collected.documents[0].id, AttachmentId(1));
    assert_eq!(collected.documents[0].base_revision, first.revision());
    assert!(
        collected
            .documents
            .iter()
            .all(|d| matches!(d.result, DocumentResult::Unchanged))
    );
    assert!(collected.extras.entries.is_empty());
    assert!(collected.extras.errors.is_empty());
    sandbox.assert_outside_unchanged();
    sandbox.finish();
}

#[test]
fn invalid_roots_are_rejected_before_writing() {
    let sandbox = Sandbox::new();
    let source = editor(fixtures::BASE);
    let relative = Path::new("relative-workspace");
    let error = Workspace::prepare(relative, vec![attachment(1, "fake.csv", &source)]).unwrap_err();
    assert_eq!(error.kind, WorkspaceErrorKind::InvalidRoot); // T033 acceptance 2.
    sandbox.assert_workspace_empty();

    let absent = sandbox.root.join("does-not-exist");
    let error = Workspace::prepare(&absent, vec![attachment(1, "fake.csv", &source)]).unwrap_err();
    assert!(matches!(error.kind, WorkspaceErrorKind::Io(_)));
    assert!(!absent.exists());
    sandbox.assert_workspace_empty();

    let not_directory = sandbox.root.join("not-a-directory");
    fs::write(&not_directory, b"untouched").unwrap();
    let error =
        Workspace::prepare(&not_directory, vec![attachment(1, "fake.csv", &source)]).unwrap_err();
    assert_eq!(error.kind, WorkspaceErrorKind::NotDirectory);
    assert_eq!(fs::read(&not_directory).unwrap(), b"untouched");
    fs::remove_file(not_directory).unwrap();

    let existing = sandbox.workspace.join("existing.bin");
    fs::write(&existing, b"untouched").unwrap();
    let error = Workspace::prepare(&sandbox.workspace, vec![attachment(1, "fake.csv", &source)])
        .unwrap_err();
    assert_eq!(error.kind, WorkspaceErrorKind::NotEmpty);
    assert_eq!(fs::read(&existing).unwrap(), b"untouched");
    assert_eq!(fs::read_dir(&sandbox.workspace).unwrap().count(), 1);
    fs::remove_file(existing).unwrap();
    sandbox.finish();
}

#[test]
fn invalid_and_duplicate_names_and_document_ids_write_nothing() {
    let sandbox = Sandbox::new();
    let source = editor(fixtures::BASE);
    // T033 acceptance 2: validate the whole input before even the first valid copy is written.
    for name in [
        "",
        ".",
        "..",
        "../escape.csv",
        "child/file.csv",
        "child\\file.csv",
        "C:drive.csv",
        "C:\\escape.csv",
        "\\\\server\\share\\file.csv",
        "file.csv:stream",
        "NUL",
        "CON.txt",
        "COM1.csv",
        "LPT9",
        "COM¹.csv",
        "LPT².txt",
        "bad?.csv",
        "bad*.csv",
        "bad\0.csv",
        "bad\n.csv",
        "trailing.",
        "trailing ",
    ] {
        let error = Workspace::prepare(
            &sandbox.workspace,
            vec![
                attachment(1, "valid.csv", &source),
                attachment(2, name, &source),
            ],
        )
        .unwrap_err();
        assert_eq!(error.kind, WorkspaceErrorKind::InvalidName, "{name:?}");
        sandbox.assert_workspace_empty();
    }
    for (first, second) in [("Case.csv", "case.CSV"), ("Ä.csv", "ä.csv")] {
        let error = Workspace::prepare(
            &sandbox.workspace,
            vec![
                attachment(1, first, &source),
                attachment(2, second, &source),
            ],
        )
        .unwrap_err();
        assert_eq!(error.kind, WorkspaceErrorKind::DuplicateName);
        sandbox.assert_workspace_empty();
    }
    let error = Workspace::prepare(
        &sandbox.workspace,
        vec![attachment(1, WORKSPACE_MARKER, &source)],
    )
    .unwrap_err();
    assert_eq!(error.kind, WorkspaceErrorKind::DuplicateName);
    sandbox.assert_workspace_empty();
    let error = Workspace::prepare(
        &sandbox.workspace,
        vec![
            attachment(7, "one.csv", &source),
            attachment(7, "two.csv", &source),
        ],
    )
    .unwrap_err();
    assert_eq!(
        error.kind,
        WorkspaceErrorKind::DuplicateDocument(AttachmentId(7))
    );
    sandbox.assert_workspace_empty();
    sandbox.finish();
}

#[test]
fn collection_distinguishes_unchanged_proposal_encoding_missing_large_and_directory() {
    let sandbox = Sandbox::new();
    let source = editor(fixtures::BASE);
    let names = [
        "same.csv",
        "changed.csv",
        "invalid.csv",
        "missing.csv",
        "large.csv",
        "directory.csv",
        "empty.csv",
    ];
    let workspace = Workspace::prepare(
        &sandbox.workspace,
        names
            .iter()
            .enumerate()
            .map(|(id, name)| attachment(id as u64, name, &source))
            .collect(),
    )
    .unwrap();
    fs::write(sandbox.workspace.join(names[1]), fixtures::TARGET).unwrap();
    let invalid = vec![0xff; INVALID_UTF8_EXCERPT_BYTES + 7];
    fs::write(sandbox.workspace.join(names[2]), &invalid).unwrap();
    fs::remove_file(sandbox.workspace.join(names[3])).unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(sandbox.workspace.join(names[4]))
        .unwrap()
        .set_len(MAX_RESULT_BYTES + 1)
        .unwrap();
    fs::remove_file(sandbox.workspace.join(names[5])).unwrap();
    fs::create_dir(sandbox.workspace.join(names[5])).unwrap();
    fs::write(sandbox.workspace.join(names[6]), b"").unwrap();

    let collected = workspace.collect().unwrap();
    // T033 acceptance 3: incomparable results never become ordinary deletion proposals.
    assert!(matches!(
        collected.documents[0].result,
        DocumentResult::Unchanged
    ));
    assert_eq!(
        proposal(&collected, 1).diff().target_source().as_bytes(),
        fixtures::TARGET
    );
    match &collected.documents[2].result {
        DocumentResult::InvalidUtf8 { size, excerpt } => {
            assert_eq!(*size, invalid.len() as u64);
            assert_eq!(excerpt, &invalid[..INVALID_UTF8_EXCERPT_BYTES]);
        }
        other => panic!("expected encoding evidence, got {other:?}"),
    }
    assert!(matches!(
        collected.documents[3].result,
        DocumentResult::Missing
    ));
    assert!(
        matches!(collected.documents[4].result, DocumentResult::TooLarge { size, limit }
        if size == MAX_RESULT_BYTES + 1 && limit == MAX_RESULT_BYTES)
    );
    assert!(
        matches!(&collected.documents[5].result, DocumentResult::Unreadable(error)
        if error.kind == WorkspaceErrorKind::NotFile)
    );
    assert_eq!(proposal(&collected, 6).diff().target_source(), "");
    // T033 acceptance 5: collection neither rewrites nor deletes its inputs.
    assert_eq!(
        format!("{collected:?}"),
        format!("{:?}", workspace.collect().unwrap())
    );
    assert_eq!(
        fs::read(sandbox.workspace.join(names[1])).unwrap(),
        fixtures::TARGET
    );
    assert_eq!(fs::read(sandbox.workspace.join(names[2])).unwrap(), invalid);
    assert_eq!(
        fs::metadata(sandbox.workspace.join(names[4]))
            .unwrap()
            .len(),
        MAX_RESULT_BYTES + 1
    );
    sandbox.finish();
}

#[cfg(windows)]
#[test]
fn unreadable_result_retains_io_error_kind_code_and_message() {
    use std::os::windows::fs::OpenOptionsExt;

    let sandbox = Sandbox::new();
    let source = editor(fixtures::BASE);
    let workspace = Workspace::prepare(
        &sandbox.workspace,
        vec![attachment(1, "locked.csv", &source)],
    )
    .unwrap();
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(sandbox.workspace.join("locked.csv"))
        .unwrap();
    let collected = workspace.collect().unwrap();
    // T033 acceptance 3 / ER-1: preserve the operating-system cause instead of inventing content.
    match &collected.documents[0].result {
        DocumentResult::Unreadable(error) => match &error.kind {
            WorkspaceErrorKind::Io(cause) => {
                assert_eq!(cause.raw_os_error, Some(32)); // ERROR_SHARING_VIOLATION
                assert!(!cause.message.is_empty());
                assert_ne!(cause.kind, std::io::ErrorKind::NotFound);
            }
            other => panic!("expected an IO cause, got {other:?}"),
        },
        other => panic!("expected unreadable, got {other:?}"),
    }
    drop(lock);
    assert_eq!(
        fs::read(sandbox.workspace.join("locked.csv")).unwrap(),
        fixtures::BASE
    );
    sandbox.finish();
}

#[test]
fn extra_entries_have_relative_paths_kinds_sizes_and_never_become_proposals() {
    let sandbox = Sandbox::new();
    let source = editor(fixtures::BASE);
    let workspace = Workspace::prepare(
        &sandbox.workspace,
        vec![attachment(1, "attached.csv", &source)],
    )
    .unwrap();
    fs::create_dir(sandbox.workspace.join("extra directory")).unwrap();
    fs::write(
        sandbox.workspace.join("extra directory/nested.bin"),
        [0xff, 0xfe],
    )
    .unwrap();
    fs::write(sandbox.workspace.join("new.csv"), fixtures::TARGET).unwrap();
    let collected = workspace.collect().unwrap();
    // T033 acceptance 4: new files are inventory only, including non-UTF8 content.
    assert_eq!(collected.documents.len(), 1);
    assert!(matches!(
        collected.documents[0].result,
        DocumentResult::Unchanged
    ));
    assert!(collected.extras.errors.is_empty());
    assert!(!collected.extras.truncated);
    assert_eq!(collected.extras.entries.len(), 3);
    for (path, kind, size) in [
        ("extra directory", EntryKind::Directory, None),
        ("extra directory/nested.bin", EntryKind::File, Some(2)),
        (
            "new.csv",
            EntryKind::File,
            Some(fixtures::TARGET.len() as u64),
        ),
    ] {
        let entry = collected
            .extras
            .entries
            .iter()
            .find(|entry| entry.relative_path == Path::new(path))
            .unwrap();
        assert_eq!(entry.kind, kind);
        assert_eq!(entry.size, size);
        assert!(!entry.relative_path.is_absolute());
    }
    assert_eq!(collected.extras, workspace.collect().unwrap().extras);
    assert_eq!(
        fs::read(sandbox.workspace.join("extra directory/nested.bin")).unwrap(),
        [0xff, 0xfe]
    );
    sandbox.finish();
}

#[test]
fn extra_entry_budget_reports_truncation_deterministically() {
    let sandbox = Sandbox::new();
    let workspace = Workspace::prepare(&sandbox.workspace, Vec::new()).unwrap();
    for index in (0..MAX_EXTRA_ENTRIES + 3).rev() {
        fs::write(sandbox.workspace.join(format!("extra-{index:04}.bin")), b"").unwrap();
    }
    // T033 acceptance 4 / ST-3: bounded display must say it omitted entries.
    let first = workspace.collect().unwrap();
    assert!(first.extras.truncated);
    assert_eq!(first.extras.entries.len(), MAX_EXTRA_ENTRIES);
    assert!(first.extras.errors.is_empty());
    assert_eq!(first.extras, workspace.collect().unwrap().extras);
    assert!(
        first
            .extras
            .entries
            .windows(2)
            .all(|pair| pair[0].relative_path < pair[1].relative_path)
    );
    assert_eq!(
        fs::read_dir(&sandbox.workspace).unwrap().count(),
        MAX_EXTRA_ENTRIES + 4
    );
    sandbox.finish();
}

#[test]
fn bom_line_endings_and_final_newline_changes_remain_visible() {
    let sandbox = Sandbox::new();
    for (base, target, part) in [
        (
            "# first\n# second\n",
            "# first\r\n# second\r\n",
            ChangePart::Lines,
        ),
        ("\u{feff}# first\n", "# first\n", ChangePart::Bom),
        ("# first\n# last\n", "# first\n# last", ChangePart::Lines),
    ] {
        let mut source = editor(base.as_bytes());
        let workspace =
            Workspace::prepare(&sandbox.workspace, vec![attachment(1, "fake.csv", &source)])
                .unwrap();
        fs::write(sandbox.workspace.join("fake.csv"), target.as_bytes()).unwrap();
        let collected = workspace.collect().unwrap();
        let change = proposal(&collected, 0);
        // T033 acceptance 6 / I1: normalization damage is visible byte-level evidence.
        assert_eq!(change.diff().base_source(), base);
        assert_eq!(change.diff().target_source(), target);
        assert_eq!(change.diff().changes().len(), 1);
        assert_eq!(change.diff().changes()[0].part, part);
        change.apply(&mut source, &[0]).unwrap();
        assert_eq!(source.document().source(), target);
        source.undo().unwrap();
        assert_eq!(source.document().source(), base);
        sandbox.reset_workspace();
    }
    sandbox.finish();
}

#[test]
fn selected_hunks_apply_once_and_empty_selection_preserves_history() {
    let sandbox = Sandbox::new();
    let mut source = editor(fixtures::BASE);
    // Establish redo history before attachment; an empty selection must not clear it.
    change_whole_document(&mut source, "# temporary edit\n");
    source.undo().unwrap();
    let revision = source.revision();
    let workspace =
        Workspace::prepare(&sandbox.workspace, vec![attachment(9, "fake.csv", &source)]).unwrap();
    fs::write(sandbox.workspace.join("fake.csv"), fixtures::TARGET).unwrap();
    let collected = workspace.collect().unwrap();
    let change = proposal(&collected, 0);
    // T033 acceptance 7 / AI-4 / I3: one of three independent changes, revision-bound.
    assert_eq!(change.id(), AttachmentId(9));
    assert_eq!(change.base_revision(), revision);
    assert_eq!(change.freshness(revision), Freshness::Current);
    assert_eq!(change.diff().changes().len(), 3);
    let before_history = (source.can_undo(), source.can_redo());
    assert!(!change.apply(&mut source, &[]).unwrap().changed);
    assert_eq!(source.document().as_bytes(), fixtures::BASE);
    assert_eq!(source.revision(), revision);
    assert_eq!((source.can_undo(), source.can_redo()), before_history);
    change.apply(&mut source, &[1]).unwrap();
    assert_eq!(
        source.document().as_bytes(),
        b"# first\n# keep one\n# SECOND\n# keep two\n# third\n"
    );
    let accepted = source.snapshot();
    let accepted_revision = source.revision();
    let accepted_history = (source.can_undo(), source.can_redo());
    assert!(matches!(
        change.apply(&mut source, &[0, 2]),
        Err(ApplyError::Stale { .. })
    ));
    assert_eq!(source.revision(), accepted_revision);
    assert!(source.document().same_content(&accepted));
    assert_eq!((source.can_undo(), source.can_redo()), accepted_history);
    source.undo().unwrap();
    assert_eq!(source.document().as_bytes(), fixtures::BASE);
    sandbox.finish();
}

#[test]
fn all_selected_hunks_share_one_undo_and_apply_without_workspace_io() {
    let sandbox = Sandbox::new();
    let mut source = editor(fixtures::BASE);
    let workspace =
        Workspace::prepare(&sandbox.workspace, vec![attachment(1, "fake.csv", &source)]).unwrap();
    fs::write(sandbox.workspace.join("fake.csv"), fixtures::TARGET).unwrap();
    let collected = workspace.collect().unwrap();
    let change = proposal(&collected, 0);
    fs::write(
        sandbox.workspace.join("fake.csv"),
        b"# changed after collection\n",
    )
    .unwrap();
    Workspace::cleanup(&sandbox.workspace).unwrap();
    // T033 acceptance 8: frozen proposal works after both mutation and complete deletion.
    change.apply(&mut source, &[2, 0, 1]).unwrap();
    assert_eq!(source.document().as_bytes(), fixtures::TARGET);
    // T033 acceptance 7 / AI-4: all accepted hunks form one undo entry.
    source.undo().unwrap();
    assert_eq!(source.document().as_bytes(), fixtures::BASE);
    assert!(!source.can_undo());
    sandbox.assert_outside_unchanged();
    sandbox.finish();
}

#[test]
fn stale_and_diff_rejections_leave_document_revision_and_history_unchanged() {
    let sandbox = Sandbox::new();
    let mut source = editor(fixtures::BASE);
    let workspace =
        Workspace::prepare(&sandbox.workspace, vec![attachment(1, "fake.csv", &source)]).unwrap();
    fs::write(sandbox.workspace.join("fake.csv"), fixtures::TARGET).unwrap();
    let collected = workspace.collect().unwrap();
    let change = proposal(&collected, 0);
    // T033 acceptance 7: the document layer's typed rejection is not swallowed.
    for (selected, error) in [
        (vec![0, 0], DiffApplyError::DuplicateChange(0)),
        (vec![99], DiffApplyError::UnknownChange(99)),
    ] {
        assert_eq!(
            change.apply(&mut source, &selected),
            Err(ApplyError::Diff(error))
        );
        assert_eq!(source.document().as_bytes(), fixtures::BASE);
        assert_eq!(source.revision(), change.base_revision());
        assert!(!source.can_undo());
        assert!(!source.can_redo());
    }
    let mut different = editor(b"# different same-revision editor\n");
    assert_eq!(different.revision(), change.base_revision());
    for selected in [vec![], vec![0]] {
        assert_eq!(
            change.apply(&mut different, &selected),
            Err(ApplyError::Diff(DiffApplyError::BaseMismatch))
        );
        assert_eq!(
            different.document().as_bytes(),
            b"# different same-revision editor\n"
        );
        assert_eq!(different.revision(), change.base_revision());
        assert!(!different.can_undo());
        assert!(!different.can_redo());
    }
    change_whole_document(&mut source, "# user's unsaved change\n");
    let current = source.snapshot();
    let revision = source.revision();
    let history = (source.can_undo(), source.can_redo());
    // T033 acceptance 7 / I3: stale is rejected even for no selected changes.
    for selected in [vec![], vec![1]] {
        assert_eq!(change.freshness(source.revision()), Freshness::Stale);
        assert!(matches!(
            change.apply(&mut source, &selected),
            Err(ApplyError::Stale { .. })
        ));
        assert!(source.document().same_content(&current));
        assert_eq!(source.revision(), revision);
        assert_eq!((source.can_undo(), source.can_redo()), history);
    }
    source.undo().unwrap();
    assert_eq!(source.document().as_bytes(), fixtures::BASE);
    assert_eq!(change.freshness(source.revision()), Freshness::Stale);
    sandbox.finish();
}

fn next(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed
}

#[test]
fn small_arbitrary_bytes_are_deterministic_and_never_repaired() {
    let sandbox = Sandbox::new();
    let mut seed = 0x5330_3342_u64;
    for case in 0..64 {
        let mut source = editor(fixtures::BASE);
        let name = format!("가짜 {case} 😀.csv");
        let workspace =
            Workspace::prepare(&sandbox.workspace, vec![attachment(1, &name, &source)]).unwrap();
        let length = (next(&mut seed) % 49) as usize;
        let bytes: Vec<u8> = (0..length).map(|_| (next(&mut seed) >> 32) as u8).collect();
        fs::write(sandbox.workspace.join(&name), &bytes).unwrap();
        let first = workspace.collect().unwrap();
        let second = workspace.collect().unwrap();
        // T033 acceptance 11 / ER-5: small external bytes have stable outcomes, without panic.
        assert_eq!(format!("{first:?}"), format!("{second:?}"));
        assert_eq!(fs::read(sandbox.workspace.join(&name)).unwrap(), bytes);
        match std::str::from_utf8(&bytes) {
            Ok(_) if bytes == fixtures::BASE => assert!(matches!(
                first.documents[0].result,
                DocumentResult::Unchanged
            )),
            Ok(text) => {
                let change = proposal(&first, 0);
                assert_eq!(change.diff().target_source(), text);
                let all: Vec<usize> = (0..change.diff().changes().len()).collect();
                change.apply(&mut source, &all).unwrap();
                assert_eq!(source.document().as_bytes(), bytes);
                source.undo().unwrap();
                assert_eq!(source.document().as_bytes(), fixtures::BASE);
            }
            Err(_) => match &first.documents[0].result {
                DocumentResult::InvalidUtf8 { size, excerpt } => {
                    assert_eq!(*size, bytes.len() as u64);
                    assert_eq!(excerpt, &bytes);
                }
                other => panic!("expected invalid UTF-8, got {other:?}"),
            },
        }
        sandbox.reset_workspace();
    }
    sandbox.finish();
}

#[test]
fn small_utf8_results_keep_broken_rows_and_round_trip_through_one_undo() {
    let sandbox = Sandbox::new();
    let mut seed = 0x5330_3355_u64;
    let fragments = [
        "# fake",
        "한글😀",
        "\"unclosed",
        "1,1,Fake,,0,",
        ",,",
        " ",
        "\u{feff}",
    ];
    let endings = ["\n", "\r\n", "\r", ""];
    for _ in 0..32 {
        let mut source = editor(fixtures::BASE);
        let workspace =
            Workspace::prepare(&sandbox.workspace, vec![attachment(1, "fake.csv", &source)])
                .unwrap();
        let mut text = String::new();
        for _ in 0..1 + next(&mut seed) % 6 {
            text.push_str(fragments[(next(&mut seed) as usize) % fragments.len()]);
            text.push_str(endings[(next(&mut seed) as usize) % endings.len()]);
        }
        fs::write(sandbox.workspace.join("fake.csv"), text.as_bytes()).unwrap();
        let first = workspace.collect().unwrap();
        let change = proposal(&first, 0);
        // T033 acceptance 6, 7 and 11 / I1: valid UTF-8 is not repaired for CSV validity.
        assert_eq!(change.diff().target_source(), text);
        assert_eq!(
            format!("{first:?}"),
            format!("{:?}", workspace.collect().unwrap())
        );
        let selected: Vec<usize> = (0..change.diff().changes().len()).collect();
        change.apply(&mut source, &selected).unwrap();
        assert_eq!(source.document().as_bytes(), text.as_bytes());
        assert_eq!(
            source.document().diagnostics(),
            Document::from_text(&text).diagnostics()
        );
        source.undo().unwrap();
        assert_eq!(source.document().as_bytes(), fixtures::BASE);
        assert!(!source.can_undo());
        sandbox.reset_workspace();
    }
    sandbox.finish();
}

#[test]
fn small_arbitrary_names_repeat_the_same_acceptance_or_rejection_without_writes_on_error() {
    let sandbox = Sandbox::new();
    let source = editor(fixtures::BASE);
    let mut seed = 0x5330_334e_u64;
    let alphabet = [
        'a', 'Z', '한', '😀', '.', ' ', ':', '/', '\\', '\0', '?', '\n',
    ];
    for _ in 0..48 {
        let length = (next(&mut seed) % 13) as usize;
        let name: String = (0..length)
            .map(|_| alphabet[(next(&mut seed) as usize) % alphabet.len()])
            .collect();
        let mut observations = Vec::new();
        for _ in 0..2 {
            // T033 acceptance 2 and 11 / ER-5: even unusual names have stable, bounded outcomes.
            match Workspace::prepare(&sandbox.workspace, vec![attachment(1, &name, &source)]) {
                Ok(workspace) => {
                    assert_eq!(
                        fs::read(sandbox.workspace.join(&name)).unwrap(),
                        fixtures::BASE
                    );
                    assert!(matches!(
                        workspace.collect().unwrap().documents[0].result,
                        DocumentResult::Unchanged
                    ));
                    observations.push(None);
                    sandbox.reset_workspace();
                }
                Err(error) => {
                    observations.push(Some(error));
                    sandbox.assert_workspace_empty();
                }
            }
        }
        assert_eq!(observations[0], observations[1], "{name:?}");
    }
    sandbox.finish();
}
