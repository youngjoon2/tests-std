//! Completion (27.33): the hand table of contract 25 (`completion_cases()`, the cases without a
//! profile) through the service, the packs of the items, the refusals, one answer per request
//! whatever runs or waits, and the imports read from their saved bytes.

use std::path::Path;
use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_catalog::{Generation, PackState};
use hbs_plan::fixtures::{CaseProfile, CaseRegistry, completion_cases};
use hbs_schema::fixtures::type_name;
use hbs_text::Revision;
use hbs_workspace::fixtures::ANALYSIS_TEXT;
use hbs_workspace::{
    Analysis, AnalysisError, AnalysisEvent, CandidateKind, CompletionItem, CompletionList,
    CompletionRequest, DocumentId, Documents, EditMerge, ItemPack, LayerReason, PackNote,
    PackPlaceInputs, Project, ProjectFileFault, ProjectFileProblem, Registries, ScanLimits,
    WorkspaceContext,
};

use super::{open, revision, type_at_end};
use crate::support::{Recorder, Scratch, Services, demo_project, product_place};

/// The completion lists the events carried, in order.
fn lists(events: Vec<AnalysisEvent>) -> Vec<Arc<CompletionList>> {
    events
        .into_iter()
        .filter_map(|event| match event {
            AnalysisEvent::Completions(list) => Some(list),
            _ => None,
        })
        .collect()
}

/// Asks for the completion at `offset` of the current revision of `id` and answers the one
/// list that comes for the request.
fn completion_at(
    services: &Services,
    id: DocumentId,
    offset: usize,
    cx: &mut TestAppContext,
) -> Arc<CompletionList> {
    let base = revision(services, id, cx);
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    let asked = services
        .analysis
        .update(cx, |analysis, cx| analysis.complete(id, base, offset, cx));
    let Ok(request) = asked else {
        panic!("the request is taken: {asked:?}");
    };
    cx.run_until_parked();
    let mut answers = lists(events.take());
    assert_eq!(answers.len(), 1, "one answer per request");
    let list = answers.remove(0);
    assert_eq!(list.request, request);
    assert_eq!(
        (list.document, list.revision, list.offset),
        (id, base, offset)
    );
    list
}

/// The test file `text` written into `folder` as `name` and opened.
fn opened_text(
    services: &Services,
    folder: &Path,
    name: &str,
    text: &str,
    cx: &mut TestAppContext,
) -> DocumentId {
    let path = folder.join(name);
    if let Err(error) = std::fs::write(&path, text) {
        panic!("writing {} failed: {error}", path.display());
    }
    open(services, &path, cx)
}

/// An item as the table states a candidate: label, kind, help and patches.
fn stated(item: &CompletionItem) -> (String, CandidateKind, Option<String>, Vec<hbs_text::Patch>) {
    (
        item.label.to_string(),
        item.kind,
        item.help.as_deref().map(str::to_owned),
        item.patches.to_vec(),
    )
}

/// Every case of the table without a profile, through the service: the registry the case names
/// is the one the folder builds (the product place alone for `std_registry()`, the demo project
/// for `registry_demo()`); the items are the table's candidates in its order with its patches,
/// and `left_out` is the table's `omitted`.
#[gpui::test]
fn the_completion_is_the_table_of_contract_25(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-table");
    let packs = product_place(&scratch);
    let demo = demo_project(&scratch);
    let cases: Vec<_> = completion_cases()
        .into_iter()
        .filter(|case| case.profile == CaseProfile::None)
        .collect();
    assert!(cases.len() >= 7);
    for registry in [CaseRegistry::Std, CaseRegistry::Demo] {
        let services = Services::new(&packs, cx);
        cx.run_until_parked();
        let folder = match registry {
            CaseRegistry::Std => {
                let folder = scratch.root().join("std cases");
                if let Err(error) = std::fs::create_dir(&folder) {
                    panic!("creating {} failed: {error}", folder.display());
                }
                folder
            }
            CaseRegistry::Demo => {
                let opened = services
                    .project
                    .update(cx, |project, cx| project.open_folder(&demo, cx));
                assert_eq!(opened, Ok(()));
                cx.run_until_parked();
                demo.join("tests")
            }
        };
        let generation = match registry {
            CaseRegistry::Std => Generation(1),
            CaseRegistry::Demo => Generation(2),
        };
        for case in cases.iter().filter(|case| case.registry == registry) {
            assert!(case.imports.is_empty(), "{}", case.name);
            let id = opened_text(
                &services,
                &folder,
                &format!("{}.hbt", case.name),
                &case.text,
                cx,
            );
            let list = completion_at(&services, id, case.offset, cx);
            assert_eq!(list.registry, Some(generation), "{}", case.name);
            let items: Vec<_> = list.items.iter().map(stated).collect();
            let expected: Vec<_> = case
                .expected
                .candidates
                .iter()
                .map(|candidate| {
                    (
                        candidate.label.clone(),
                        candidate.kind,
                        candidate.help.clone(),
                        candidate.patches.clone(),
                    )
                })
                .collect();
            assert_eq!(items, expected, "{}", case.name);
            assert_eq!(list.left_out, case.expected.omitted, "{}", case.name);
        }
    }
    scratch.finish();
}

/// The pack of each item (27.33 item 5) in the demo project: the demo pack's type, group and
/// unit carry the pack with its state `NotEnabled`, a std type the std pack with `Product` (the
/// product pack table's bytes, contract change S3-CS); a member is `NotNamed`; a keyword and a
/// role name no pack.
#[gpui::test]
fn each_item_carries_the_pack_of_its_declaration(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-packs");
    let packs = product_place(&scratch);
    let demo = demo_project(&scratch);
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let opened = services
        .project
        .update(cx, |project, cx| project.open_folder(&demo, cx));
    assert_eq!(opened, Ok(()));
    cx.run_until_parked();
    let folder = demo.join("tests");
    let demo_pack = ItemPack::Pack(PackNote {
        pack: type_name("demo"),
        state: PackState::NotEnabled,
    });
    let std_pack = ItemPack::Pack(PackNote {
        pack: type_name("std"),
        state: PackState::Product,
    });
    let pack_of = |list: &CompletionList, label: &str, kind: CandidateKind| match list
        .items
        .iter()
        .find(|item| &*item.label == label && item.kind == kind)
    {
        Some(item) => item.pack.clone(),
        None => panic!("no `{label}` among {:?}", list.items),
    };
    let text = "uses ";
    let id = opened_text(&services, &folder, "types.hbt", text, cx);
    let types = completion_at(&services, id, text.len(), cx);
    assert_eq!(pack_of(&types, "demo.fan", CandidateKind::Type), demo_pack);
    assert_eq!(pack_of(&types, "supply", CandidateKind::Type), std_pack);
    let text = "test T\n  call ";
    let id = opened_text(&services, &folder, "groups.hbt", text, cx);
    let groups = completion_at(&services, id, text.len(), cx);
    assert_eq!(
        pack_of(&groups, "demo.spin_up", CandidateKind::Group),
        demo_pack
    );
    let text = "uses demo.fan cooler\ntest T\n  cooler.set_speed speed=1200";
    let id = opened_text(&services, &folder, "units.hbt", text, cx);
    let units = completion_at(&services, id, text.len(), cx);
    assert_eq!(pack_of(&units, "rpm", CandidateKind::Unit), demo_pack);
    let text = "uses supply main\ntest T\n  main.";
    let id = opened_text(&services, &folder, "members.hbt", text, cx);
    let members = completion_at(&services, id, text.len(), cx);
    assert!(!members.items.is_empty());
    // A member names the pack of the type that declares it (FR-UXA-29: before FX-UI1b every
    // member was `NotNamed`, drawn `팩: 알 수 없음`).
    for item in members.items.iter() {
        assert_eq!((item.kind, &item.pack), (CandidateKind::Member, &std_pack));
    }
    let text = "uses demo.fan cooler
test T
  cooler.";
    let id = opened_text(&services, &folder, "fan_members.hbt", text, cx);
    let fan = completion_at(&services, id, text.len(), cx);
    assert_eq!(pack_of(&fan, "set_speed", CandidateKind::Member), demo_pack);
    let text = "uses supply main\ntest T\n  ";
    let id = opened_text(&services, &folder, "heads.hbt", text, cx);
    let heads = completion_at(&services, id, text.len(), cx);
    assert!(
        heads
            .items
            .iter()
            .any(|item| item.kind == CandidateKind::Keyword)
    );
    assert!(
        heads
            .items
            .iter()
            .any(|item| item.kind == CandidateKind::Role)
    );
    for item in heads.items.iter() {
        assert_eq!(item.pack, ItemPack::NoPack, "{}", item.label);
    }
    scratch.finish();
}

/// A refused request answers at once, changes nothing and emits nothing (27.33 item 1): a base
/// that is not the current revision, a closed document, a TOML document.
#[gpui::test]
fn a_request_is_refused_for_a_stale_base_a_closed_or_a_toml_document(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-refused");
    let packs = product_place(&scratch);
    let test = scratch.write(&["tests", "전원 시험.hbt"], ANALYSIS_TEXT.as_bytes());
    let toml = scratch.write(&["duts", "board.dut.toml"], b"name = \"a\"\n");
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &test, cx);
    let old = revision(&services, id, cx);
    let current = type_at_end(&services, id, "  wait 1 s\n", cx);
    cx.run_until_parked();
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    let refused = |services: &Services, id: DocumentId, base: Revision, cx: &mut TestAppContext| {
        services
            .analysis
            .update(cx, |analysis, cx| analysis.complete(id, base, 0, cx))
    };
    assert_eq!(
        refused(&services, id, old, cx),
        Err(AnalysisError::StaleBase { base: old, current })
    );
    let toml_id = open(&services, &toml, cx);
    let toml_revision = revision(&services, toml_id, cx);
    let _ = events.take();
    assert_eq!(
        refused(&services, toml_id, toml_revision, cx),
        Err(AnalysisError::Unavailable(LayerReason::NotThisKind))
    );
    let closed = services
        .documents
        .update(cx, |documents, cx| documents.close(id, cx));
    assert_eq!(closed, Ok(()));
    assert_eq!(
        refused(&services, id, current, cx),
        Err(AnalysisError::UnknownDocument)
    );
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::new());
    scratch.finish();
}

/// No registry yet (the first build runs) and a project file that cannot be used: completion
/// is unavailable with that reason.
#[gpui::test]
fn a_request_is_refused_without_a_registry_to_bind_against(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-no-registry");
    let packs = product_place(&scratch);
    let test = scratch.write(&["project", "a.hbt"], b"uses supply main\ntest T\n  ma");
    let project_file = scratch.write(&["project", "hbstudio.toml"], b"schema = \n");
    // The document is open before the registry supply exists, so the request comes while its
    // first build has not ended.
    let documents = cx.new(Documents::new);
    let asked = documents.update(cx, |documents, cx| documents.open(&test, cx));
    assert!(asked.is_ok());
    cx.run_until_parked();
    let Some(id) = documents.read_with(cx, |documents, _| documents.ids().first().copied()) else {
        panic!("the document opened");
    };
    let base = revision_of(&documents, id, cx);
    let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
    let context = cx.new(WorkspaceContext::new);
    let places = PackPlaceInputs::new(Arc::from(packs.as_path()));
    let registries = cx.new(|cx| Registries::new(places, project.clone(), documents.clone(), cx));
    let analysis = cx.new(|cx| {
        Analysis::new(
            documents.clone(),
            project.clone(),
            registries.clone(),
            context.clone(),
            cx,
        )
    });
    let asked = analysis.update(cx, |analysis, cx| analysis.complete(id, base, 0, cx));
    assert_eq!(
        asked,
        Err(AnalysisError::Unavailable(LayerReason::RegistryLoading))
    );
    cx.run_until_parked();
    let Some(folder) = project_file.parent() else {
        panic!("the project file has a folder");
    };
    let opened = project.update(cx, |project, cx| project.open_folder(folder, cx));
    assert_eq!(opened, Ok(()));
    cx.run_until_parked();
    let asked = analysis.update(cx, |analysis, cx| analysis.complete(id, base, 0, cx));
    // The reason carries the cause: the project file is no TOML (FX-GEN-W).
    assert!(
        matches!(
            &asked,
            Err(AnalysisError::Unavailable(LayerReason::ProjectFile(
                ProjectFileFault::File {
                    path,
                    problem: ProjectFileProblem::NotToml(_),
                }
            ))) if **path == *project_file
        ),
        "{asked:?}"
    );
    scratch.finish();
}

fn revision_of(
    documents: &gpui::Entity<Documents>,
    id: DocumentId,
    cx: &mut TestAppContext,
) -> Revision {
    match documents.read_with(cx, |documents, _| documents.snapshot(id)) {
        Some(snapshot) => snapshot.revision,
        None => panic!("the document is open"),
    }
}

/// Every request is answered once, with the list of its base, whatever happens between: asked
/// with the analysis published, while it runs, while it waits, while it waits and the document
/// changes again, and while it waits and the document closes. The list of a base the document
/// left behind still comes, with that base.
#[gpui::test]
fn every_request_is_answered_once_for_its_base(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-answers");
    let packs = product_place(&scratch);
    let text = "uses supply main\ntest T\n  ma";
    let path = scratch.write(&["tests", "roles.hbt"], text.as_bytes());
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &path, cx);
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    let mut asked: Vec<(CompletionRequest, Revision, usize)> = Vec::new();
    let mut ask = |services: &Services, base: Revision, offset: usize, cx: &mut TestAppContext| {
        let request = services
            .analysis
            .update(cx, |analysis, cx| analysis.complete(id, base, offset, cx));
        let Ok(request) = request else {
            panic!("taken: {request:?}");
        };
        asked.push((request, base, offset));
    };
    // Published.
    let base = revision(&services, id, cx);
    ask(&services, base, text.len(), cx);
    // Running: the first edit starts at once.
    let running = type_at_end(&services, id, "i", cx);
    ask(&services, running, text.len() + 1, cx);
    // Waiting: the second edit waits for the first.
    let waiting = type_at_end(&services, id, "n", cx);
    ask(&services, waiting, text.len() + 2, cx);
    // Waiting, then replaced by a later revision before it runs.
    let replaced = type_at_end(&services, id, "\n", cx);
    ask(&services, replaced, text.len() + 2, cx);
    let _ = type_at_end(&services, id, "  ", cx);
    cx.run_until_parked();
    // Waiting, then the document closes.
    let left = type_at_end(&services, id, "m", cx);
    let _ = type_at_end(&services, id, "a", cx);
    let last = revision(&services, id, cx);
    ask(&services, last, text.len() + 6, cx);
    assert_ne!(left, last);
    let closed = services
        .documents
        .update(cx, |documents, cx| documents.close(id, cx));
    assert_eq!(closed, Ok(()));
    cx.run_until_parked();
    let mut answered: Vec<(CompletionRequest, Revision, usize)> = lists(events.take())
        .iter()
        .map(|list| (list.request, list.revision, list.offset))
        .collect();
    let order = |request: &CompletionRequest| asked.iter().position(|(other, ..)| other == request);
    answered.sort_by_key(|(request, ..)| order(request));
    assert_eq!(answered, asked);
    scratch.finish();
}

/// The list answers the base it was asked for even when the document changed before it came:
/// its items' patches are ranges of the base.
#[gpui::test]
fn the_list_of_a_changed_document_is_the_one_of_its_base(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-changed");
    let packs = product_place(&scratch);
    let text = "uses supply main\ntest T\n  ma";
    let path = scratch.write(&["tests", "roles.hbt"], text.as_bytes());
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &path, cx);
    let base = revision(&services, id, cx);
    let events = Recorder::<AnalysisEvent>::new(&services.analysis, cx);
    let asked = services.analysis.update(cx, |analysis, cx| {
        analysis.complete(id, base, text.len(), cx)
    });
    assert!(asked.is_ok());
    let edited = services.documents.update(cx, |documents, cx| {
        documents.edit(
            id,
            base,
            &[hbs_text::Patch {
                range: hbs_text::ByteRange { start: 0, end: 0 },
                text: "# 앞\n".to_owned(),
            }],
            EditMerge::NewStep,
            cx,
        )
    });
    assert!(edited.is_ok());
    cx.run_until_parked();
    let answers = lists(events.take());
    let [list] = answers.as_slice() else {
        panic!("one answer: {answers:?}");
    };
    assert_eq!(list.revision, base);
    let labels: Vec<(&str, usize, usize)> = list
        .items
        .iter()
        .flat_map(|item| {
            item.patches
                .iter()
                .map(move |patch| (&*item.label, patch.range.start, patch.range.end))
        })
        .collect();
    assert_eq!(labels, [("main", text.len() - 2, text.len())]);
    scratch.finish();
}

/// The groups a `call` names come from the file and from the files its imports reach, read
/// from their saved bytes (27.33 item 3, OD-34 (a)): an unsaved edit of the imported file
/// changes nothing; once it is saved, the next list has its new group.
#[gpui::test]
fn the_imports_are_read_from_their_saved_bytes(cx: &mut TestAppContext) {
    let scratch = Scratch::new("analysis-imports");
    let packs = product_place(&scratch);
    let lib = scratch.write(&["tests", "lib.hbt"], b"group settle\n  wait 1 s\n");
    let text = "import 'lib.hbt'\ngroup warm_up\n  wait 1 s\ntest T\n  call ";
    let path = scratch.write(&["tests", "main.hbt"], text.as_bytes());
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    let id = open(&services, &path, cx);
    let groups = |list: &CompletionList| -> Vec<(String, CandidateKind, ItemPack)> {
        list.items
            .iter()
            .map(|item| (item.label.to_string(), item.kind, item.pack.clone()))
            .collect()
    };
    let group = |label: &str| (label.to_owned(), CandidateKind::Group, ItemPack::NoPack);
    let list = completion_at(&services, id, text.len(), cx);
    assert_eq!(groups(&list), [group("warm_up"), group("settle")]);
    let lib_id = open(&services, &lib, cx);
    type_at_end(&services, lib_id, "group other\n  wait 1 s\n", cx);
    cx.run_until_parked();
    let list = completion_at(&services, id, text.len(), cx);
    assert_eq!(groups(&list), [group("warm_up"), group("settle")]);
    let saved = services
        .documents
        .update(cx, |documents, cx| documents.save(lib_id, cx));
    assert!(saved.is_ok());
    cx.run_until_parked();
    let list = completion_at(&services, id, text.len(), cx);
    assert_eq!(
        groups(&list),
        [group("warm_up"), group("settle"), group("other")]
    );
    scratch.finish();
}
