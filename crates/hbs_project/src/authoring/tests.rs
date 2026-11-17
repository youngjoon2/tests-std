#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::{
    DiskState, FileErrorKind,
    selection::{Presence, SelectionTarget},
    service::{DocumentCommand, OpenedSource, Project},
};
use futures::FutureExt;
use gpui::{AppContext, Entity, TestAppContext};
use hbs_script::{Edit, Field, LineEnding, LinePosition, NewLine};
use std::{fs, future::Future, time::Instant};

const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";
const SOURCE: &str = "tc 1\n  slot 1 window 300\n    FakeA\n    FakeB\n";
mod model_tests;
mod slot_tests;
fn csv() -> String {
    format!("{HEADER}1,1,FakeA,,300,\n1,1,FakeB,,300,\n")
}

struct Tree {
    root: PathBuf,
}
impl Tree {
    fn new() -> Self {
        loop {
            // SAFETY: CoCreateGuid owns its output and needs no COM apartment.
            let id = unsafe { ::windows::Win32::System::Com::CoCreateGuid() }.unwrap();
            let root = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../target")
                .canonicalize()
                .unwrap()
                .join(format!("t082-authoring-{id:?}"));
            match fs::create_dir(&root) {
                Ok(()) => return Self { root },
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create fixture directory: {error}"),
            }
        }
    }
    fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }
    fn write(&self, name: &str, bytes: impl AsRef<[u8]>) {
        fs::write(self.path(name), bytes).unwrap();
    }
}
impl Drop for Tree {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.root).unwrap();
        }
    }
}

fn ready<T>(cx: &TestAppContext, future: impl Future<Output = T>) -> T {
    cx.run_until_parked();
    future
        .now_or_never()
        .expect("headless operation must complete without wall-clock waiting")
}

struct Fixture {
    cx: TestAppContext,
    project: Entity<Project>,
    document: Entity<OpenAuthoring>,
    tree: Tree,
}
impl Fixture {
    fn new(source: &str, csv: Option<&[u8]>) -> Self {
        let tree = Tree::new();
        tree.write("fake.hbtc", source);
        if let Some(csv) = csv {
            tree.write("fake.csv", csv);
        }
        let cx = TestAppContext::single();
        let project = cx.update(|cx| cx.new(|cx| Project::new(tree.root.clone(), cx)));
        let task =
            cx.update(|cx| project.update(cx, |p, cx| p.open_authoring("fake.hbtc".into(), cx)));
        let document = ready(&cx, task).unwrap();
        Self {
            cx,
            project,
            document,
            tree,
        }
    }
    fn snapshot(&self) -> AuthoringSnapshot {
        self.cx.read(|cx| self.document.read(cx).snapshot().clone())
    }
    fn send(&self, command: impl Into<AuthoringCommand>) -> AuthoringOperation {
        self.cx.read(|cx| self.document.read(cx).submit(command))
    }
    fn apply(&self, command: impl Into<AuthoringCommand>) -> Arc<AuthoringReceipt> {
        ready(&self.cx, self.send(command)).unwrap()
    }
    fn edit(&self, edits: Vec<Edit>) -> Arc<AuthoringReceipt> {
        self.apply(AuthoringCommand::Edit {
            base: Some(self.snapshot().stamp),
            edits,
        })
    }
    fn line(&self, number: usize) -> LineId {
        self.snapshot().source.line_id(number).unwrap()
    }
    fn plan(&self) -> Arc<GeneratedPlan> {
        self.snapshot().plan.unwrap()
    }
    fn preview(&self) -> Arc<GenerationPreview> {
        let receipt = self.apply(AuthoringCommand::PreviewGeneration {
            base: self.snapshot().stamp,
        });
        let AuthoringResult::GenerationPreview(Ok(preview)) = &receipt.result else {
            panic!("{receipt:?}")
        };
        preview.clone()
    }
    fn save(&self) -> Arc<SourceSaveResult> {
        let receipt = self.apply(DocumentCommand::Save);
        let AuthoringResult::Saved(result) = &receipt.result else {
            panic!("{receipt:?}")
        };
        result.clone()
    }
}

#[test]
fn separate_opening_dispatches_extensions_and_keeps_initial_invalid_source_without_a_plan() {
    let f = Fixture::new("tc\n", None);
    let snapshot = f.snapshot();
    assert_eq!(snapshot.source.as_bytes(), b"tc\n");
    assert!(!snapshot.dirty);
    assert!(matches!(snapshot.plan, Err(ref e) if matches!(e.as_ref(), PlanError::Diagnostics(_))));
    assert!(snapshot.saved_plan.is_err());
    assert!(f.cx.read(|cx| f.document.read(cx).derived().is_none()));
    assert!(matches!(
        snapshot.artifact.state,
        ArtifactState::Unavailable(ArtifactUnavailable::Baseline(_))
    ));
    f.tree.write("mixed.HbTc", SOURCE);
    f.tree.write("other.csv", csv());
    f.tree.write("bad.hbtc", [0xff]);
    let task = f.cx.update(|cx| {
        f.project
            .update(cx, |p, cx| p.open_source("mixed.HbTc".into(), cx))
    });
    let OpenedSource::Authoring(authoring) = ready(&f.cx, task).unwrap() else {
        panic!()
    };
    assert_eq!(
        f.cx.read(|cx| authoring
            .read(cx)
            .snapshot()
            .plan
            .as_ref()
            .unwrap()
            .document
            .source()
            .to_owned()),
        csv()
    );
    let task = f.cx.update(|cx| {
        f.project
            .update(cx, |p, cx| p.open_source("other.csv".into(), cx))
    });
    assert!(matches!(ready(&f.cx, task).unwrap(), OpenedSource::Csv(_)));
    let task = f.cx.update(|cx| {
        f.project
            .update(cx, |p, cx| p.open_authoring("bad.hbtc".into(), cx))
    });
    assert!(matches!(
        ready(&f.cx, task),
        Err(AuthoringError::File(crate::FileError {
            kind: FileErrorKind::InvalidUtf8(_),
            ..
        }))
    ));
    // Repair a document that has never had a generated plan.
    f.edit(vec![Edit::Replace {
        range: 0..3,
        text: SOURCE.into(),
    }]);
    assert_eq!(f.plan().document.source(), csv());
    assert!(
        f.cx.read(|cx| f
            .document
            .read(cx)
            .derived()
            .unwrap()
            .read(cx)
            .last_freshness())
            == Some(Freshness::Current)
    );
}

#[test]
fn source_batch_history_and_quote_only_changes_invalidate_stamps_without_changing_csv() {
    let f = Fixture::new(SOURCE, Some(csv().as_bytes()));
    let before = f.snapshot();
    let ids: Vec<_> = f.plan().document.rows().iter().map(|r| r.id).collect();
    let receipt = f.edit(vec![
        Edit::SetWindow {
            line: f.line(2),
            value: Some("400".into()),
        },
        Edit::SetField {
            line: f.line(4),
            field: Field::Description,
            value: "fake description".into(),
        },
    ]);
    assert!(matches!(receipt.result, AuthoringResult::Edited(Ok(_))));
    assert_eq!(
        f.plan().document.source(),
        format!("{HEADER}1,1,FakeA,,400,\n1,1,FakeB,,400,fake description\n")
    );
    assert_eq!(
        f.plan()
            .document
            .rows()
            .iter()
            .map(|r| r.id)
            .collect::<Vec<_>>(),
        ids
    );
    f.apply(DocumentCommand::Undo);
    assert_eq!(f.snapshot().source.as_bytes(), SOURCE.as_bytes());
    assert!(!f.snapshot().dirty);
    assert!(!f.snapshot().can_undo);
    f.apply(DocumentCommand::Redo);
    assert!(f.snapshot().dirty);
    f.apply(DocumentCommand::Undo);
    let prior = f.snapshot();
    f.edit(vec![Edit::Replace {
        range: 3..4,
        text: "\"1\"".into(),
    }]);
    assert_eq!(f.plan().document.source(), csv());
    assert_eq!(prior.stamp.freshness(&f.snapshot().stamp), Freshness::Stale);
    assert_eq!(
        prior.plan.unwrap().stamp.freshness(&f.plan().stamp),
        Freshness::Stale
    );
    assert_eq!(
        f.plan().stamp.source_revision(),
        Some(f.snapshot().stamp.revision())
    );
    let source = f.snapshot().source;
    let rejected = f.apply(AuthoringCommand::Edit {
        base: Some(before.stamp),
        edits: vec![Edit::Replace {
            range: 0..0,
            text: "# stale\n".into(),
        }],
    });
    assert!(matches!(
        rejected.result,
        AuthoringResult::Edited(Err(AuthoringError::Stale { .. }))
    ));
    assert!(f.snapshot().source.same_content(&source));
}

#[test]
fn current_plan_disappears_on_error_and_last_derived_result_remains_stale_until_repaired() {
    let f = Fixture::new(SOURCE, Some(csv().as_bytes()));
    let previous = f.plan();
    f.edit(vec![Edit::Replace {
        range: 0..4,
        text: "tc".into(),
    }]);
    let snapshot = f.snapshot();
    assert!(snapshot.plan.is_err());
    assert!(snapshot.saved_plan.is_ok());
    f.cx.read(|cx| {
        let model = f.document.read(cx).derived().unwrap().read(cx);
        assert!(!model.has_input());
        assert!(!model.is_updating());
        assert_eq!(model.last_freshness(), Some(Freshness::Stale));
        assert_eq!(model.last_applied().unwrap().stamp, previous.stamp);
    });
    assert!(matches!(
        f.apply(AuthoringCommand::PreviewGeneration {
            base: snapshot.stamp
        })
        .result,
        AuthoringResult::GenerationPreview(Err(AuthoringError::Plan(_)))
    ));
    f.apply(DocumentCommand::Undo);
    assert_eq!(
        f.plan().document.rows()[0].id,
        previous.document.rows()[0].id
    );
    f.cx.read(|cx| {
        let model = f.document.read(cx).derived().unwrap().read(cx);
        assert_eq!(model.last_freshness(), Some(Freshness::Current));
        assert_eq!(
            model.last_applied().unwrap().stamp,
            f.document.read(cx).snapshot().plan.as_ref().unwrap().stamp
        );
    });
}

#[test]
fn generated_identity_tracks_moves_insertions_deletion_undo_and_shared_selection() {
    let f = Fixture::new(SOURCE, None);
    let plan = f.plan();
    let selected = plan.document.rows()[1].id;
    f.cx.update(|cx| {
        f.project.read(cx).selection().clone().update(cx, |m, cx| {
            m.select(
                plan.stamp.clone(),
                plan.document.clone(),
                SelectionTarget::Row(selected),
                cx,
            )
        });
    });
    f.edit(vec![Edit::InsertLine {
        at: LinePosition::Before(f.line(3)),
        value: NewLine::Row {
            command: "FakeInserted".into(),
            params: String::new(),
            window: None,
            description: String::new(),
        },
        separator: LineEnding::Lf,
    }]);
    assert_eq!(f.plan().document.rows()[2].id, selected);
    let source_line = f.line(5);
    f.edit(vec![Edit::MoveLine {
        line: source_line,
        at: LinePosition::Before(f.line(3)),
        separator: LineEnding::Lf,
    }]);
    assert_eq!(f.plan().document.rows()[0].id, selected);
    let selection = || {
        f.cx.read(|cx| {
            f.project
                .read(cx)
                .selection()
                .read(cx)
                .selection()
                .unwrap()
                .clone()
        })
    };
    assert_eq!(selection().target, SelectionTarget::Row(selected));
    assert_eq!(selection().presence, Presence::Present);
    f.edit(vec![Edit::DeleteLine { line: source_line }]);
    assert_eq!(selection().presence, Presence::Missing);
    f.apply(DocumentCommand::Undo);
    assert_eq!(f.plan().document.rows()[0].id, selected);
    assert_eq!(selection().presence, Presence::Present);
    f.apply(DocumentCommand::Redo);
    assert_eq!(selection().presence, Presence::Missing);
}

#[test]
fn identical_raw_moves_and_reload_have_distinct_identity_lifetimes() {
    let f = Fixture::new("raw \" \\n\"\nraw \" \\n\"\n", None);
    let before = f.plan();
    let old_editor = f.snapshot().stamp.editor_id().clone();
    f.edit(vec![Edit::MoveLine {
        line: f.line(1),
        at: LinePosition::After(f.line(2)),
        separator: LineEnding::Lf,
    }]);
    assert!(f.plan().document.same_content(&before.document));
    assert_eq!(f.plan().document.rows()[0].id, before.document.rows()[1].id);
    f.apply(DocumentCommand::Undo);
    assert_eq!(f.plan().document.rows()[0].id, before.document.rows()[0].id);
    f.apply(DocumentCommand::Redo);
    assert_eq!(f.plan().document.rows()[0].id, before.document.rows()[1].id);
    f.apply(DocumentCommand::Reload);
    assert_ne!(f.snapshot().stamp.editor_id(), &old_editor);
    assert!(!f.snapshot().can_undo);
    assert_eq!(before.stamp.freshness(&f.plan().stamp), Freshness::Stale);
}

#[test]
fn artifact_observations_and_save_preserve_nonmatching_outputs() {
    for variant in ["matching", "changed", "newline", "missing", "directory"] {
        let f = Fixture::new(SOURCE, None);
        match variant {
            "matching" => f.tree.write("fake.csv", csv()),
            "changed" => f.tree.write("fake.csv", b"# external edit\n"),
            "newline" => f.tree.write("fake.csv", csv().replace('\n', "\r\n")),
            "directory" => fs::create_dir(f.tree.path("fake.csv")).unwrap(),
            _ => {}
        }
        f.apply(DocumentCommand::DetectChange);
        match (variant, &f.snapshot().artifact.state) {
            ("matching", ArtifactState::Matches)
            | ("changed" | "newline", ArtifactState::Differs(_))
            | ("missing", ArtifactState::Missing)
            | ("directory", ArtifactState::Unavailable(ArtifactUnavailable::Csv(_))) => {}
            other => panic!("{other:?}"),
        }
        let old_csv = fs::read(f.tree.path("fake.csv")).ok();
        f.edit(vec![Edit::SetWindow {
            line: f.line(2),
            value: Some("400".into()),
        }]);
        let result = f.save();
        assert!(result.source.is_ok());
        assert!(!f.snapshot().dirty);
        assert_eq!(
            fs::read(f.tree.path("fake.hbtc")).unwrap(),
            SOURCE.replace("300", "400").as_bytes()
        );
        if variant == "matching" {
            assert!(matches!(result.csv, CsvSave::Written(Ok(_))));
            assert_eq!(
                fs::read(f.tree.path("fake.csv")).unwrap(),
                csv().replace("300", "400").as_bytes()
            );
            assert!(matches!(
                f.snapshot().artifact.state,
                ArtifactState::Matches
            ));
        } else {
            assert!(matches!(result.csv, CsvSave::Skipped(CsvSkip::Artifact(_))));
            assert_eq!(fs::read(f.tree.path("fake.csv")).ok(), old_csv);
        }
    }
}

#[test]
fn saving_diagnostics_keeps_source_and_requires_explicit_csv_generation_after_repair() {
    let f = Fixture::new(SOURCE, Some(csv().as_bytes()));
    f.edit(vec![Edit::Replace {
        range: 0..4,
        text: "tc".into(),
    }]);
    let result = f.save();
    assert!(result.source.is_ok());
    assert!(matches!(result.csv, CsvSave::Skipped(CsvSkip::Plan(_))));
    assert!(matches!(
        result.artifact.state,
        ArtifactState::Unavailable(ArtifactUnavailable::Baseline(_))
    ));
    assert!(f.snapshot().saved_plan.is_err());
    assert_eq!(fs::read(f.tree.path("fake.csv")).unwrap(), csv().as_bytes());
    f.apply(DocumentCommand::Undo);
    let result = f.save();
    assert!(matches!(
        result.csv,
        CsvSave::Skipped(CsvSkip::Artifact(ArtifactState::Unavailable(_)))
    ));
    // The repaired source was saved, but this save never wrote CSV on the unavailable baseline.
    let preview = f.preview();
    assert!(matches!(
        f.apply(AuthoringCommand::Generate { preview }).result,
        AuthoringResult::Generated(Ok(_))
    ));
    assert!(matches!(
        f.snapshot().artifact.state,
        ArtifactState::Matches
    ));
}

#[allow(clippy::permissions_set_readonly_false)]
fn readonly(path: &Path, value: bool) {
    let mut permissions = fs::metadata(path).unwrap().permissions();
    permissions.set_readonly(value);
    fs::set_permissions(path, permissions).unwrap();
}

#[test]
fn source_conflict_stops_both_writes_and_csv_failure_reports_partial_success() {
    let f = Fixture::new(SOURCE, Some(csv().as_bytes()));
    f.edit(vec![Edit::SetWindow {
        line: f.line(2),
        value: Some("400".into()),
    }]);
    f.tree.write("fake.hbtc", "# external source\n");
    let result = f.save();
    assert!(matches!(result.source, Err(SaveError::Conflict { .. })));
    assert!(matches!(
        result.csv,
        CsvSave::Skipped(CsvSkip::SourceSaveFailed)
    ));
    assert!(f.snapshot().dirty);
    assert_eq!(fs::read(f.tree.path("fake.csv")).unwrap(), csv().as_bytes());
    assert_eq!(
        fs::read(f.tree.path("fake.hbtc")).unwrap(),
        b"# external source\n"
    );
    f.tree.write("fake.hbtc", SOURCE);
    readonly(&f.tree.path("fake.csv"), true);
    let result = f.save();
    readonly(&f.tree.path("fake.csv"), false);
    assert!(result.source.is_ok());
    assert!(
        matches!(result.csv, CsvSave::Written(Err(SaveError::Failed { ref cause, .. })) if cause.kind == FileErrorKind::ReadOnly)
    );
    assert!(!f.snapshot().dirty);
    assert!(matches!(result.artifact.state, ArtifactState::Differs(_)));
    assert_eq!(fs::read(f.tree.path("fake.csv")).unwrap(), csv().as_bytes());
}

#[test]
fn generation_preview_binds_source_and_disk_and_creates_only_missing_outputs() {
    let f = Fixture::new(SOURCE, Some(b"# manual\n"));
    let preview = f.preview();
    assert_eq!(preview.diff().before(), Some(b"# manual\n".as_slice()));
    assert_eq!(preview.diff().after(), csv().as_bytes());
    assert!(!preview.diff().changes().is_empty());
    f.edit(vec![Edit::SetWindow {
        line: f.line(2),
        value: Some("400".into()),
    }]);
    assert!(matches!(
        f.apply(AuthoringCommand::Generate { preview }).result,
        AuthoringResult::Rejected(AuthoringError::Stale { .. })
    ));
    let preview = f.preview();
    f.tree.write("fake.csv", b"# changed after preview\n");
    assert!(matches!(
        f.apply(AuthoringCommand::Generate { preview }).result,
        AuthoringResult::Generated(Err(SaveError::Conflict { .. }))
    ));
    let preview = f.preview();
    let expected = preview.diff().after().to_vec();
    assert!(matches!(
        f.apply(AuthoringCommand::Generate { preview }).result,
        AuthoringResult::Generated(Ok(_))
    ));
    assert_eq!(fs::read(f.tree.path("fake.csv")).unwrap(), expected);
    assert!(f.snapshot().dirty); // Explicit generation never saves the source implicitly.
    fs::remove_file(f.tree.path("fake.csv")).unwrap();
    let preview = f.preview();
    assert_eq!(preview.diff().before(), None);
    assert!(matches!(
        f.apply(AuthoringCommand::Generate { preview }).result,
        AuthoringResult::Generated(Ok(_))
    ));
    assert_eq!(fs::read(f.tree.path("fake.csv")).unwrap(), expected);
    f.tree.write("fake.csv", [0xff, b'\r', b'\n', 0xfe]);
    let preview = f.preview();
    assert_eq!(preview.diff().before().unwrap(), [0xff, b'\r', b'\n', 0xfe]);
    assert_eq!(preview.diff().changes()[0].before.lines, 1..3);
}

mod import_tests;
mod lifecycle_tests;
mod selection_tests;

#[test]
fn byte_diff_ranges_reconstruct_all_small_byte_inputs_with_bom_and_mixed_endings() {
    let inputs: &[&[u8]] = &[
        b"",
        b"\xef\xbb\xbf",
        b"\xef\xbb\xbfA\r\nB\n",
        b"A\r\nB\n",
        b"A\rB",
        b"\r\n\n",
        b"\xff\r\n\xfe",
        b"last",
        b"same\nsame\n",
        b"X\nsame\n",
    ];
    for before in inputs {
        for after in inputs {
            let diff = ByteDiff::new(Some(Arc::from(*before)), Arc::from(*after));
            let mut reconstructed = before.to_vec();
            for change in diff.changes().iter().rev() {
                reconstructed.splice(
                    change.before.bytes.clone(),
                    after[change.after.bytes.clone()].iter().copied(),
                );
                if change.part == hbs_doc::ChangePart::Bom {
                    assert_eq!(change.before.lines, 1..1);
                    assert_eq!(change.after.lines, 1..1);
                }
            }
            assert_eq!(reconstructed, *after);
        }
    }
    let diff = ByteDiff::new(
        Some(Arc::from(b"\xef\xbb\xbf".as_slice())),
        Arc::from(b"".as_slice()),
    );
    assert_eq!(diff.changes().len(), 1);
    assert_eq!(diff.changes()[0].part, hbs_doc::ChangePart::Bom);
    assert_eq!(diff.changes()[0].before.bytes, 0..3);
    assert!(
        ByteDiff::new(None, Arc::from(b"".as_slice()))
            .before()
            .is_none()
    );
}

#[test]
fn authoring_fixture_keeps_bom_mixed_endings_raw_and_edit_locality_through_save() {
    let original = std::str::from_utf8(crate::fixtures::AUTHORING_SOURCE).unwrap();
    assert!(original.starts_with('\u{feff}'));
    assert!(original.contains("\r\n"));
    assert!(original.contains("300\n"));
    assert!(!original.ends_with('\n'));
    let f = Fixture::new(original, Some(crate::fixtures::AUTHORING_CSV));
    assert_eq!(
        f.snapshot().source.as_bytes(),
        crate::fixtures::AUTHORING_SOURCE
    );
    assert_eq!(f.plan().document.as_bytes(), crate::fixtures::AUTHORING_CSV);
    f.edit(vec![Edit::SetField {
        line: f.line(4),
        field: Field::Command,
        value: "FakeB".into(),
    }]);
    assert_eq!(
        f.snapshot().source.source(),
        original.replace("FakeA", "FakeB")
    );
    let saved = f.save();
    assert!(saved.source.is_ok());
    assert!(matches!(saved.csv, CsvSave::Written(Ok(_))));
    assert_eq!(
        fs::read(f.tree.path("fake.hbtc")).unwrap(),
        original.replace("FakeA", "FakeB").as_bytes()
    );
    assert_eq!(
        fs::read(f.tree.path("fake.csv")).unwrap(),
        std::str::from_utf8(crate::fixtures::AUTHORING_CSV)
            .unwrap()
            .replace("FakeA", "FakeB")
            .as_bytes()
    );
    f.apply(DocumentCommand::Undo);
    assert_eq!(
        f.snapshot().source.as_bytes(),
        crate::fixtures::AUTHORING_SOURCE
    );
    assert!(f.snapshot().dirty);
}
