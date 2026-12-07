use crate::support::{EventLog, Scratch, Services, example_project, product_place};
use gpui::TestAppContext;
use hbs_text::{ByteRange, Patch};
use hbs_workspace::{
    DocumentEvent, DocumentId, EditMerge, RunInputsReason as Reason, RunInputsState as State,
};
use std::{path::Path, sync::Arc};

fn open(s: &Services, p: &Path, cx: &mut TestAppContext) -> DocumentId {
    let events = EventLog::new(&s.documents, cx);
    s.documents
        .update(cx, |d, cx| d.open(p, cx))
        .unwrap_or_else(|e| panic!("open {p:?}: {e:?}"));
    cx.run_until_parked();
    events
        .take()
        .into_iter()
        .find_map(|e| match e {
            DocumentEvent::Opened { id, .. } => Some(id),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing opened document {p:?}"))
}
fn append(s: &Services, id: DocumentId, text: &str, cx: &mut TestAppContext) {
    let before = s.documents.read_with(cx, |d, _| {
        d.snapshot(id)
            .unwrap_or_else(|| panic!("missing document {id:?}"))
    });
    let end = before.text.as_bytes().len();
    s.documents
        .update(cx, |d, cx| {
            d.edit(
                id,
                before.revision,
                &[Patch {
                    range: ByteRange { start: end, end },
                    text: text.into(),
                }],
                EditMerge::NewStep,
                cx,
            )
        })
        .unwrap_or_else(|e| panic!("edit: {e:?}"));
}
fn state(s: &Services, id: DocumentId, cx: &mut TestAppContext) -> State {
    s.analysis.read_with(cx, |a, _| a.run_inputs(id))
}

/// FR-UXA-33: catches a save that writes a test the line limit of `open` and of the run inputs
/// refuses. The save is refused with the line and its length, the file keeps its bytes, the
/// document stays unsaved, and the run inputs are not those of a saved test (an import beyond
/// the limit is `unread_imports_and_the_closure_limit_name_the_failed_input`).
#[gpui::test]
fn a_test_beyond_the_line_limit_is_not_saved_and_is_no_saved_input(cx: &mut TestAppContext) {
    let scratch = Scratch::new("run-input-edited-limit");
    let project = example_project(&scratch);
    let services = Services::new(&product_place(&scratch), cx);
    let original = b"test Example\n  wait 1 ms\n";
    let test = scratch.write(&["example", "tests", "limit.hbt"], original);
    services
        .project
        .update(cx, |p, cx| p.open_folder(&project, cx))
        .unwrap_or_else(|error| panic!("opening the project: {error:?}"));
    services.context.update(cx, |c, cx| {
        c.set(
            Some(Arc::from(project.join("duts/ecu_a.dut.toml"))),
            None,
            None,
            cx,
        )
    });
    let id = open(&services, &test, cx);
    assert!(matches!(state(&services, id, cx), State::Ready(_)));
    let comment = format!("#{}\n", "x".repeat(hbs_files::TEXT_INPUT_LINE_MAX));
    append(&services, id, &comment, cx);
    let refused = services.documents.update(cx, |d, cx| d.save(id, cx));
    assert_eq!(
        refused,
        Err(hbs_workspace::SaveError::LineTooLong {
            line: 3,
            bytes: hbs_files::TEXT_INPUT_LINE_MAX as u64 + 1,
            limit: hbs_files::TEXT_INPUT_LINE_MAX as u64,
        })
    );
    cx.run_until_parked();
    let bytes = std::fs::read(&test).unwrap_or_else(|error| panic!("saved bytes: {error}"));
    assert_eq!(bytes, original);
    let snapshot = services.documents.read_with(cx, |d, _| d.snapshot(id));
    assert!(snapshot.is_some_and(|snapshot| snapshot.dirty && snapshot.saving.is_none()));
    assert!(!matches!(state(&services, id, cx), State::Ready(_)));
    scratch.finish();
}

#[gpui::test]
fn unread_imports_and_the_closure_limit_name_the_failed_input(cx: &mut TestAppContext) {
    use std::fmt::Write as _;

    let scratch = Scratch::new("run-input-import-errors");
    let project = example_project(&scratch);
    let write = |name: &str, bytes: &[u8]| scratch.write(&["example", "tests", name], bytes);
    let nested = write(
        "nested.hbt",
        b"import 'inner.hbt'\ntest Example\n  wait 1 ms\n",
    );
    write("inner.hbt", b"import 'absent.hbt'\n");
    let unreadable = write(
        "unreadable.hbt",
        b"import 'oversized.hbt'\ntest Example\n  wait 1 ms\n",
    );
    let oversized = vec![b'x'; hbs_files::TEXT_INPUT_LINE_MAX + 1];
    write("oversized.hbt", &oversized);
    let Err(limit_error) =
        hbs_files::check_input_limits(&oversized, hbs_files::InputClass::Import.limits())
    else {
        panic!("fixture fits the import limit");
    };
    let mut many = String::new();
    for number in 1..=hbs_plan::MAX_CLOSURE_FILES {
        let name = format!("part{number}.hbt");
        write(&name, b"# example\n");
        writeln!(&mut many, "import '{name}'").unwrap_or_else(|error| panic!("{error}"));
    }
    many.push_str("test Example\n  wait 1 ms\n");
    let capped = write("capped.hbt", many.as_bytes());
    let ordinary = write(
        "diagnostic.hbt",
        b"uses supply main\ntest Example\n  main.no_such_action\n",
    );
    let services = Services::new(&product_place(&scratch), cx);
    services
        .project
        .update(cx, |p, cx| p.open_folder(&project, cx))
        .unwrap_or_else(|error| panic!("opening the project: {error:?}"));
    services.context.update(cx, |c, cx| {
        c.set(
            Some(Arc::from(project.join("duts/ecu_a.dut.toml"))),
            None,
            None,
            cx,
        )
    });
    for (test, parent, dependency, reason) in [
        (
            nested,
            "inner.hbt",
            "absent.hbt".to_owned(),
            "파일을 찾을 수 없음".to_owned(),
        ),
        (
            unreadable,
            "unreadable.hbt",
            "oversized.hbt".to_owned(),
            limit_error.to_string(),
        ),
        // The reader's detail of the cut is English in both languages (FR-FNA-28): the message
        // puts it after its own words as the reader's text.
        (
            capped,
            "capped.hbt",
            format!("part{}.hbt", hbs_plan::MAX_CLOSURE_FILES),
            format!(
                "the import closure holds at most {} files",
                hbs_plan::MAX_CLOSURE_FILES
            ),
        ),
    ] {
        let id = open(&services, &test, cx);
        let observed = state(&services, id, cx);
        assert!(
            matches!(&observed, State::Unavailable(Reason::Input(problem))
            if {
                let korean = problem.message_in(hbs_schema::language::Language::Korean);
                korean.contains(parent) && korean.contains(&dependency) && korean.contains(&reason)
            }),
            "{observed:?}"
        );
    }
    let id = open(&services, &ordinary, cx);
    assert!(services.analysis.read_with(cx, |analysis, _| {
        analysis
            .snapshot(id)
            .is_some_and(|snapshot| !snapshot.findings.is_empty())
    }));
    assert!(matches!(state(&services, id, cx), State::Ready(_)));
    scratch.finish();
}

#[gpui::test]
fn saved_key_uses_the_shared_import_reference_and_dirty_inputs_block_it(cx: &mut TestAppContext) {
    let scratch = Scratch::new("run-input-reference");
    let project = example_project(&scratch);
    let s = Services::new(&crate::support::frozen_product_place(&scratch), cx);
    let test = scratch.write(
        &["example", "tests", "shared.hbt"],
        b"import 'commands.hbt'\ntest Shared\n  wait 1 ms\n",
    );
    let imports = scratch.write(
        &["example", "tests", "commands.hbt"],
        b"group pause\n  wait 1 ms\n",
    );
    s.project
        .update(cx, |p, cx| p.open_folder(&project.join("tests"), cx))
        .unwrap();
    let id = open(&s, &test, cx);
    assert_eq!(state(&s, id, cx), State::Unavailable(Reason::NoDutProfile));
    let dut = project.join("duts/ecu_a.dut.toml");
    s.context.update(cx, |c, cx| {
        c.set(Some(Arc::from(dut.as_path())), None, None, cx)
    });
    assert_eq!(state(&s, id, cx), State::Unavailable(Reason::Stale));
    cx.run_until_parked();
    let State::Ready(first) = state(&s, id, cx) else {
        panic!("{:?}", state(&s, id, cx))
    };
    let reference = include_str!("../../../../fixtures/s3/digests/run-import.txt");
    assert_eq!(reference.lines().next(), Some("hbs-digests 2"));
    assert_eq!(
        first.digest.as_str(),
        reference
            .lines()
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap(),
        "files: {:?}, registry: {:?}",
        first.files,
        s.registries.read_with(cx, |r, _| match r.state().as_ref() {
            hbs_workspace::RegistryState::Ready(ready) => Some(ready.snapshot().content.clone()),
            _ => None,
        })
    );
    assert_eq!(first.out.as_ref(), project.join(".hbstudio/runs"));
    assert_eq!(first.profile_chain[0].path.as_ref(), dut);
    assert_eq!(
        first
            .files
            .iter()
            .map(|f| f.path.file_name().unwrap().to_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "shared.hbt",
            "ecu_a.dut.toml",
            "ecu_a.sim.toml",
            "commands.hbt"
        ]
    );
    assert!(!first.out.exists());
    let open_path = imports.parent().unwrap().join("../tests/commands.hbt");
    let command = open(&s, &open_path, cx);
    append(&s, command, "# changed\n", cx);
    cx.run_until_parked();
    assert_eq!(
        state(&s, id, cx),
        State::Unavailable(Reason::Unsaved(Arc::from([Arc::from(open_path.as_path())])))
    );
    s.documents.update(cx, |d, cx| d.save(command, cx)).unwrap();
    cx.run_until_parked();
    let State::Ready(after) = state(&s, id, cx) else {
        panic!("saved analysis unavailable")
    };
    assert_ne!(first.key, after.key);
    assert_ne!(first.digest, after.digest);
    let model = project.join("duts/ecu_a.sim.toml");
    let model_id = open(&s, &model, cx);
    append(&s, model_id, "# edited model\n", cx);
    cx.run_until_parked();
    assert_eq!(
        state(&s, id, cx),
        State::Unavailable(Reason::Unsaved(Arc::from([Arc::from(model.as_path())])))
    );
    assert_eq!(
        state(&s, model_id, cx),
        State::Unavailable(Reason::NotATest)
    );
    scratch.finish();
}
#[gpui::test]
fn no_project_file_uses_the_open_folder_and_keeps_the_test_revision(cx: &mut TestAppContext) {
    let scratch = Scratch::new("run-input-no-project");
    let source = example_project(&scratch);
    let test = scratch.write(&["isolated", "only.hbt"], b"test Test\n  wait 1 ms\n");
    let root = test.parent().unwrap();
    let s = Services::new(&product_place(&scratch), cx);
    s.project
        .update(cx, |p, cx| p.open_folder(root, cx))
        .unwrap();
    s.context.update(cx, |c, cx| {
        c.set(
            Some(Arc::from(source.join("duts/ecu_a.dut.toml"))),
            None,
            None,
            cx,
        )
    });
    let id = open(&s, &test, cx);
    let State::Ready(first) = state(&s, id, cx) else {
        panic!("{:?}", state(&s, id, cx))
    };
    assert_eq!(first.out.as_ref(), root.join(".hbstudio/runs"));
    append(&s, id, "# dirty\n", cx);
    cx.run_until_parked();
    assert_eq!(
        state(&s, id, cx),
        State::Unavailable(Reason::Unsaved(Arc::from([Arc::from(test.as_path())])))
    );
    let held = first.digest.clone();
    s.documents.update(cx, |d, cx| d.save(id, cx)).unwrap();
    cx.run_until_parked();
    let State::Ready(next) = state(&s, id, cx) else {
        panic!("saved test unavailable")
    };
    assert_eq!(first.digest, held);
    assert_ne!(first.key.revision, next.key.revision);
    assert_ne!(first.digest, next.digest);
    scratch.finish();
}

mod breakpoints;
mod fx_brk;
mod uxr_w3m;
