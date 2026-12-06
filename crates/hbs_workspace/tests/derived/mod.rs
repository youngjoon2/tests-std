//! Part 3 of contract 27 (`hbs_workspace.md` 27.30 to 27.33, the case list of 27.36 and the
//! readings of 27.40), package S2-G11: the registry and bench layers of the analysis, the
//! derived plan, the files read beside a document, the packs a document uses, the completion
//! with the context's profile, and the registry supply's new value when only its problems
//! changed.
//!
//! - `layers`: the registry and bench layers of a `.hbt` document against the error corpus and
//!   the example project, each reason a layer does not run, the plan only when all three ran,
//!   and a context change that makes the bench layer stale and then current again.
//! - `toml`: the registry layer of the TOML kinds: the decoder's findings with the name the
//!   command line gives, a document that is no tree, the bench layer that no TOML kind has.
//! - `beside`: the files read beside a document with their digests, read again only when the
//!   input generation changes, those open with unsaved edits, and their `Saved`.
//! - `packs`: the notes of the packs a document's `uses` and `call` lines use.
//! - `complete`: the cases of contract 25's table with the profile `ecu_a`, and the item that
//!   inserts the missing `uses` line in the same history step.
//! - `problems`: a build whose registry problems changed publishes a new value.
//! - `unicode`: a document whose path is not Unicode and that imports binds by neither layer,
//!   with the reason (package S2-RF-G, `hbs_workspace.md` 27.42 item 2).
//! - `multi_profile`: the regression project of the generality review held to what `hbs check`
//!   says of it (package FX-GEN-W, `hbs_workspace.md` 27.40.1).
//! - `fx_gen_w2`: the input put together by the command line's function over the same project: the
//!   saved run inputs, the completion and the form of the farther layers, the chain's findings
//!   on a profile document, a listed profile's reason in both languages, the structural editor
//!   (package FX-GEN-W2).
//! - `fx_ui3`: the finding of a profile document whose chain cannot be resolved, with its cause
//!   (package FX-UI3).
//! - `fu_lim`: a profile chain's file or a procedure file over its input limit, the limit said
//!   in the window's language (package FU-LIM).
//! - `slot_n1`, `slot_g`: the slot forms in the authoring list, `slot` and `then` (package
//!   SLOT-N1) and the end read `expect … at end` (package SLOT-G).

mod beside;
mod complete;
mod fu_lim;
mod fx_ask2;
mod fx_gen_w2;
mod fx_ui3;
mod layers;
mod multi_profile;
mod packs;
mod problems;
mod slot_g;
mod slot_n1;
mod toml;
mod unicode;

use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_schema::Diagnostic;
use hbs_text::{ByteRange, Patch, Revision, TextDocument};
use hbs_workspace::{CheckLayer, DocumentAnalysis, DocumentId, EditMerge, Finding};

use crate::support::Services;

/// Opens the file at `path` as a document and lets the read and what follows end.
pub(crate) fn open(services: &Services, path: &Path, cx: &mut TestAppContext) -> DocumentId {
    let asked = services
        .documents
        .update(cx, |documents, cx| documents.open(path, cx));
    assert!(asked.is_ok(), "{asked:?}");
    cx.run_until_parked();
    let found = services.documents.read_with(cx, |documents, _| {
        documents.ids().into_iter().find(|id| {
            documents
                .snapshot(*id)
                .is_some_and(|snapshot| *snapshot.path == *path)
        })
    });
    match found {
        Some(id) => id,
        None => panic!("{} did not open", path.display()),
    }
}

/// Opens the folder `root` in the project service and lets the scan and the registry build end.
pub(crate) fn open_folder(services: &Services, root: &Path, cx: &mut TestAppContext) {
    let opened = services
        .project
        .update(cx, |project, cx| project.open_folder(root, cx));
    assert_eq!(opened, Ok(()));
    cx.run_until_parked();
}

/// Sets the context's DUT profile to `dut` (no bench, no target) without letting anything run.
fn choose_profile(services: &Services, dut: Option<&Path>, cx: &mut TestAppContext) {
    services.context.update(cx, |context, cx| {
        context.set(dut.map(Arc::from), None, None, cx);
    });
}

/// Sets the context's DUT profile to `dut` and lets what follows end.
pub(crate) fn set_profile(services: &Services, dut: Option<&Path>, cx: &mut TestAppContext) {
    choose_profile(services, dut, cx);
    cx.run_until_parked();
}

/// The published analysis of `id`; there must be one.
pub(crate) fn published(
    services: &Services,
    id: DocumentId,
    cx: &mut TestAppContext,
) -> Arc<DocumentAnalysis> {
    let analysis = services
        .analysis
        .read_with(cx, |analysis, _| analysis.snapshot(id));
    match analysis {
        Some(analysis) => analysis,
        None => panic!("the document has a published analysis"),
    }
}

/// The text of the open document `id`.
pub(crate) fn text_of(
    services: &Services,
    id: DocumentId,
    cx: &mut TestAppContext,
) -> Arc<TextDocument> {
    let snapshot = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id));
    match snapshot {
        Some(snapshot) => Arc::clone(&snapshot.text),
        None => panic!("the document is open"),
    }
}

/// The current revision of the open document `id`.
fn revision(services: &Services, id: DocumentId, cx: &mut TestAppContext) -> Revision {
    let snapshot = services
        .documents
        .read_with(cx, |documents, _| documents.snapshot(id));
    match snapshot {
        Some(snapshot) => snapshot.revision,
        None => panic!("the document is open"),
    }
}

/// Types `text` at the end of document `id` as one edit, without letting anything run, and
/// answers the new revision.
fn type_at_end(
    services: &Services,
    id: DocumentId,
    text: &str,
    cx: &mut TestAppContext,
) -> Revision {
    let base = revision(services, id, cx);
    let end = text_of(services, id, cx).as_bytes().len();
    let patch = Patch {
        range: ByteRange { start: end, end },
        text: text.to_owned(),
    };
    let edited = services.documents.update(cx, |documents, cx| {
        documents.edit(id, base, &[patch], EditMerge::NewStep, cx)
    });
    match edited {
        Ok(snapshot) => snapshot.revision,
        Err(error) => panic!("the edit is taken: {error:?}"),
    }
}

/// Saves document `id` and lets the write and what follows end.
fn save(services: &Services, id: DocumentId, cx: &mut TestAppContext) {
    let saved = services
        .documents
        .update(cx, |documents, cx| documents.save(id, cx));
    assert!(saved.is_ok(), "{saved:?}");
    cx.run_until_parked();
}

/// The findings of `layer`, as their diagnostics.
fn of_layer(analysis: &DocumentAnalysis, layer: CheckLayer) -> Vec<Diagnostic> {
    analysis
        .findings
        .iter()
        .filter(|finding| finding.layer == layer)
        .map(|finding| finding.diagnostic.clone())
        .collect()
}

/// A finding as a test reads it: its layer, its kind and the text it covers.
fn shown<'t>(finding: &Finding, text: &'t TextDocument) -> (CheckLayer, &'static str, &'t str) {
    let range = finding.diagnostic.range;
    (
        finding.layer,
        finding.diagnostic.kind.0,
        &text.as_str()[range.start..range.end],
    )
}

/// Reads the file at `path`; the test made it.
fn bytes_of(path: &Path) -> Vec<u8> {
    match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("reading {} failed: {error}", path.display()),
    }
}

/// Writes `bytes` to the file at `path` over what it holds, without the documents service.
fn overwrite(path: &Path, bytes: &[u8]) {
    if let Err(error) = std::fs::write(path, bytes) {
        panic!("writing {} failed: {error}", path.display());
    }
}

#[gpui::test]
fn review_binding_attributes_an_existing_unresolved_line_only_to_its_own_step(
    cx: &mut TestAppContext,
) {
    use crate::support::{Scratch, Services, product_place};
    let scratch = Scratch::new("review-binding-delta");
    let services = Services::new(&product_place(&scratch), cx);
    cx.run_until_parked();
    let bytes =
        b"hbt 1\ntest Example\n  step broken\n    wait\n    wait 1 s\n  step clear\n    wait 1 s\n";
    let path = scratch.write(&["example.hbt"], bytes);
    open(&services, &path, cx);
    let context = services
        .analysis
        .read_with(cx, |a, cx| a.review_context(cx))
        .unwrap();
    let base = hbs_text::TextDocument::parse(bytes).unwrap();
    let clear = hbs_text::TextDocument::parse(
        b"hbt 1\ntest Example\n  step broken\n    wait\n    wait 1 s\n  step clear\n    wait 2 s\n",
    )
    .unwrap();
    let accepted = context.compare(&path, &base, &path, &base, &clear).unwrap();
    assert!(!accepted.unknown_before.is_empty());
    assert!(accepted.unknown_after.is_empty(), "{accepted:?}");
    let broken = hbs_text::TextDocument::parse(
        b"hbt 1\ntest Example\n  step broken\n    wait\n    wait 2 s\n  step clear\n    wait 1 s\n",
    )
    .unwrap();
    assert!(
        !context
            .compare(&path, &base, &path, &base, &broken)
            .unwrap()
            .unknown_after
            .is_empty()
    );
}

#[gpui::test]
fn structural_authoring_checks_selected_dut_limits_group_ranges_and_reading_types(
    cx: &mut TestAppContext,
) {
    use crate::support::{Scratch, Services, example_project, product_place};
    use hbs_script::WritePlace;
    use hbs_workspace::{AuthorOp, Language};
    let scratch = Scratch::new("author-profile-limits");
    let example = example_project(&scratch);
    let services = Services::new(&product_place(&scratch), cx);
    cx.run_until_parked();
    open_folder(&services, &example, cx);
    set_profile(&services, Some(&example.join("duts/ecu_a.dut.toml")), cx);
    let path = example.join("tests/reviewed.hbt");
    let bytes=b"uses supply main\ngroup bounded\n  param level voltage in 1 V .. 15 V\n  wait 1 ms\ntest Example\n  step Apply\n    wait 1 ms\n";
    std::fs::write(&path, bytes).unwrap();
    let id = open(&services, &path, cx);
    let text = text_of(&services, id, cx);
    let place = WritePlace::Inside(text.lines()[5].id);
    let source = services
        .analysis
        .read_with(cx, |a, _| a.author_source(id))
        .unwrap();
    let rows = source.choices(place).unwrap();
    let prepare = |name: &str, values: &[&str]| {
        let row = rows
            .iter()
            .find(|r| r.label == name)
            .unwrap_or_else(|| panic!("missing {name}"));
        source.prepare(
            AuthorOp::Insert(place),
            Some(row),
            &values.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        )
    };
    for (name, values, phrase) in [
        ("main.set", vec!["17 V", "2 A"], ("DUT limit", "DUT 한계")),
        (
            "call bounded",
            vec!["16 V"],
            ("declared range", "선언 범위"),
        ),
    ] {
        let refusal = prepare(name, &values).unwrap_err();
        assert!(
            refusal.text(Language::English).contains(phrase.0),
            "{refusal:?}"
        );
        assert!(
            refusal.text(Language::Korean).contains(phrase.1),
            "{refusal:?}"
        );
        assert_eq!(text_of(&services, id, cx).as_bytes(), bytes);
    }
    for (name, values, written) in [
        (
            "main.set",
            vec!["12 V", "2 A"],
            "main.set voltage=12 V limit=2 A",
        ),
        ("call bounded", vec!["12 V"], "call bounded level=12 V"),
        (
            "wait until main.voltage",
            vec![">", "1 V", "2 s"],
            "wait until main.voltage > 1 V timeout 2 s",
        ),
        (
            "expect main.voltage",
            vec!["<", "13 V"],
            "expect main.voltage < 13 V",
        ),
    ] {
        let preview = prepare(name, &values).unwrap_or_else(|reason| panic!("{name}: {reason:?}"));
        assert!(
            preview.patches.iter().any(|p| p.text.contains(written)),
            "{name}: {preview:?}"
        );
    }
    let misplaced = source.choices(WritePlace::Root).unwrap();
    let why = misplaced
        .iter()
        .find(|r| r.label == "main.set")
        .unwrap()
        .disabled
        .as_ref()
        .unwrap();
    assert!(why.text(Language::Korean).contains("위치"));
    let fresh = example.join("tests/from_profile.hbt");
    let original = b"test T\n  step S\n    wait 1 ms\n";
    std::fs::write(&fresh, original).unwrap();
    let document = open(&services, &fresh, cx);
    let initial = text_of(&services, document, cx);
    let place = WritePlace::Inside(initial.lines()[1].id);
    let author = services
        .analysis
        .read_with(cx, |a, _| a.author_source(document))
        .unwrap();
    let insert = author.choices(place).unwrap();
    let row = insert.iter().find(|r| r.label == "main.set").unwrap();
    let change = author
        .prepare(
            AuthorOp::Insert(place),
            Some(row),
            &["5 V".into(), "2 A".into()],
        )
        .unwrap();
    assert_eq!(change.patches.len(), 2);
    // The preview names its places by line and column (FR-UXA-55: before FX-UI1b they were
    // byte ranges such as `[0..0]`): the `uses` line at 1:1 and the new action at the end of
    // the text, line 4 column 1.
    let preview = author.preview(&change).unwrap().english;
    let places: Vec<&str> = preview
        .lines()
        .filter(|line| line.starts_with('['))
        .collect();
    assert_eq!(places, ["[1:1]", "[4:1]"], "{preview}");
    let mut buffer = hbs_text::TextBuffer::new((*initial).clone());
    buffer.apply(&change.patches).unwrap();
    assert_eq!(
        buffer.snapshot().as_bytes(),
        b"uses supply main\ntest T\n  step S\n    wait 1 ms\n    main.set voltage=5 V limit=2 A\n"
    );
    buffer.undo().unwrap();
    assert_eq!(buffer.snapshot().as_bytes(), original);
    scratch.finish();
}

#[gpui::test]
fn the_authoring_list_keeps_an_unpermitted_code_command_its_role_argument_and_bilingual_reason(
    cx: &mut TestAppContext,
) {
    use crate::support::{Scratch, Services, copy_folder, product_place};
    use hbs_script::WritePlace;
    use hbs_workspace::Language;
    let scratch = Scratch::new("author-declared-code");
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/s5/demo");
    let folder = copy_folder(&scratch, &fixture, "project");
    let services = Services::new(&product_place(&scratch), cx);
    cx.run_until_parked();
    open_folder(&services, &folder, cx);
    let path = folder.join("tests/author.hbt");
    let bytes = b"uses demo.fan cooler\ntest Example\n  wait 1 ms\n";
    std::fs::write(&path, bytes).unwrap();
    let id = open(&services, &path, cx);
    let text = text_of(&services, id, cx);
    let source = services
        .analysis
        .read_with(cx, |a, _| a.author_source(id))
        .unwrap();
    let choices = source
        .choices(WritePlace::Inside(text.lines()[1].id))
        .unwrap();
    let row = choices
        .iter()
        .find(|c| c.label == "call demo.spin_sample")
        .unwrap();
    assert!(
        row.fields
            .iter()
            .any(|f| f.name == "fan" && f.choices.iter().any(|s| s == "cooler"))
    );
    let why = row.disabled.as_ref().unwrap();
    assert_eq!(why.text(Language::English), "Not permitted · demo");
    assert_eq!(why.text(Language::Korean), "허용 안 됨 · demo");
    // A group of the same pack declares its steps and starts no pack process: it can be
    // chosen, as it can be written, and says the pack's state beside it (GEN-X-07: before
    // FX-UI1b it was disabled with the code command).
    let group = choices
        .iter()
        .find(|c| c.label == "call demo.spin_up")
        .unwrap_or_else(|| {
            panic!(
                "no spin_up among {:?}",
                choices.iter().map(|c| &c.label).collect::<Vec<_>>()
            )
        });
    assert!(group.disabled.is_none());
    assert_eq!(
        group.note.as_ref().map(|note| note.text(Language::Korean)),
        Some("허용 안 됨 · demo".to_owned())
    );
    assert_eq!(text_of(&services, id, cx).as_bytes(), bytes);
    scratch.finish();
}
