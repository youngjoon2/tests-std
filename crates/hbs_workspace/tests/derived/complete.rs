//! Completion with the context's DUT profile (27.33 item 3, package S2-G11): every case of
//! contract 25's table with the profile `ecu_a` through the service, the role of the profile
//! without a `uses` line whose item inserts that line in the same history step (S2-CG decisions
//! 29 item 2), and a profile that cannot be used, which gives the roles of the `uses` lines
//! only.

use std::path::Path;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_catalog::Generation;
use hbs_plan::fixtures::{CaseProfile, CaseRegistry, CompletionCase, completion_cases};
use hbs_script::NodeKind;
use hbs_text::{Patch, TextDocument};
use hbs_workspace::{
    AnalysisEvent, CandidateKind, CompletionItem, CompletionList, DocumentId, EditMerge,
};

use super::{bytes_of, open, open_folder, revision, set_profile, text_of};
use crate::support::{Recorder, Scratch, Services, demo_project, example_project, product_place};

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
    let mut answers: Vec<Arc<CompletionList>> = events
        .take()
        .into_iter()
        .filter_map(|event| match event {
            AnalysisEvent::Completions(list) => Some(list),
            _ => None,
        })
        .collect();
    assert_eq!(answers.len(), 1, "one answer per request");
    let list = answers.remove(0);
    assert_eq!(list.request, request);
    assert_eq!((list.revision, list.offset), (base, offset));
    list
}

/// An item as the table states a candidate: label, kind, help and patches.
fn stated(item: &CompletionItem) -> (String, CandidateKind, Option<String>, Vec<Patch>) {
    (
        item.label.to_string(),
        item.kind,
        item.help.as_deref().map(str::to_owned),
        item.patches.to_vec(),
    )
}

/// The case of the table named `name`.
fn case(name: &str) -> CompletionCase {
    match completion_cases()
        .into_iter()
        .find(|case| case.name == name)
    {
        Some(case) => case,
        None => panic!("the completion table has no case {name}"),
    }
}

/// Writes the files `case` reaches beside its test file in `folder`: each file its `import`
/// lines name, as written, and opens the test file.
fn opened_case(
    services: &Services,
    folder: &Path,
    case: &CompletionCase,
    cx: &mut TestAppContext,
) -> DocumentId {
    let document = match TextDocument::parse(case.text.as_bytes()) {
        Ok(document) => document,
        Err(error) => panic!("{}: UTF-8: {error:?}", case.name),
    };
    let written: Vec<String> = hbs_script::parse(&document)
        .nodes
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Import(path) => Some(path.value.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(written.len(), case.imports.len(), "{}", case.name);
    for (written, text) in written.iter().zip(&case.imports) {
        let path = written
            .split('/')
            .fold(folder.to_path_buf(), |path, segment| path.join(segment));
        if let Err(error) = std::fs::write(&path, text) {
            panic!("writing {} failed: {error}", path.display());
        }
    }
    let path = folder.join(format!("{}.hbt", case.name));
    if let Err(error) = std::fs::write(&path, &case.text) {
        panic!("writing {} failed: {error}", path.display());
    }
    open(services, &path, cx)
}

/// Every case of the table with the profile `ecu_a`, through the service with `ecu_a` of the
/// example project in the context (a copy of it beside its procedure file for the case that
/// names one): the registry is the one the case names (the product place alone, or the demo
/// project); the items are the table's candidates in its order with its patches and helps, and
/// `left_out` is its `omitted`.
#[gpui::test]
fn the_completion_with_the_profile_is_the_table_of_contract_25(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-complete-table");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let demo = demo_project(&scratch);
    let plain = example.join("duts").join("ecu_a.dut.toml");
    let ecu_a = bytes_of(&plain);
    let Ok(ecu_a) = String::from_utf8(ecu_a) else {
        panic!("ecu_a is UTF-8");
    };
    let cases: Vec<CompletionCase> = completion_cases()
        .into_iter()
        .filter(|case| case.profile == CaseProfile::EcuA)
        .collect();
    assert!(cases.len() >= 12, "{}", cases.len());
    for registry in [CaseRegistry::Std, CaseRegistry::Demo] {
        let services = Services::new(&packs, cx);
        cx.run_until_parked();
        let (folder, generation) = match registry {
            CaseRegistry::Std => {
                let folder = scratch.root().join("std cases");
                if let Err(error) = std::fs::create_dir(&folder) {
                    panic!("creating {} failed: {error}", folder.display());
                }
                (folder, Generation(1))
            }
            CaseRegistry::Demo => {
                open_folder(&services, &demo, cx);
                (demo.join("tests"), Generation(2))
            }
        };
        for case in cases.iter().filter(|case| case.registry == registry) {
            let profile = match case.procedures {
                None => plain.clone(),
                Some(procedures) => {
                    let named = ecu_a.replacen(
                        "sim = \"ecu_a.sim.toml\"\n",
                        "sim = \"ecu_a.sim.toml\"\nprocedures = \"절차.hbt\"\n",
                        1,
                    );
                    assert_ne!(named, ecu_a);
                    scratch.write(&["절차가 있는 프로필", "절차.hbt"], procedures.as_bytes());
                    scratch.write(&["절차가 있는 프로필", "ecu_a.dut.toml"], named.as_bytes())
                }
            };
            set_profile(&services, Some(&profile), cx);
            let id = opened_case(&services, &folder, case, cx);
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

/// The role `ign` of the profile has no `uses` line: its item carries the patch that inserts
/// that line with the one that completes the word; applied as one edit they give the text with
/// both, and one undo takes both back (27.33 item 4).
#[gpui::test]
fn the_missing_uses_line_comes_with_the_role_in_one_step(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-complete-uses");
    let packs = product_place(&scratch);
    let example = example_project(&scratch);
    let case = case("a_role_without_uses");
    let folder = scratch.root().join("시험");
    if let Err(error) = std::fs::create_dir(&folder) {
        panic!("creating {} failed: {error}", folder.display());
    }
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    set_profile(
        &services,
        Some(&example.join("duts").join("ecu_a.dut.toml")),
        cx,
    );
    let id = opened_case(&services, &folder, &case, cx);
    let list = completion_at(&services, id, case.offset, cx);
    let Some(item) = list.items.iter().find(|item| &*item.label == "ign") else {
        panic!("no `ign` among {:?}", list.items);
    };
    assert_eq!(item.kind, CandidateKind::Role);
    assert_eq!(item.patches.len(), 2);
    let edited = services.documents.update(cx, |documents, cx| {
        documents.edit(id, list.revision, &item.patches, EditMerge::NewStep, cx)
    });
    let Ok(snapshot) = edited else {
        panic!("the item's patches apply: {edited:?}");
    };
    assert_eq!(
        snapshot.text.as_str(),
        "uses supply main\nuses relay ign\ntest Roles\n  ign"
    );
    let undone = services
        .documents
        .update(cx, |documents, cx| documents.undo(id, cx));
    assert!(undone.is_ok(), "{undone:?}");
    assert_eq!(text_of(&services, id, cx).as_str(), case.text);
    cx.run_until_parked();
    scratch.finish();
}

/// A context profile that cannot be used is no profile for the completion: the roles are those
/// of the `uses` lines, as the table's case without a profile says.
#[gpui::test]
fn a_profile_that_cannot_be_used_gives_the_roles_of_uses_lines(cx: &mut TestAppContext) {
    let scratch = Scratch::new("derived-complete-unusable");
    let packs = product_place(&scratch);
    let case = case("roles_without_a_profile");
    let folder = scratch.root().join("시험");
    if let Err(error) = std::fs::create_dir(&folder) {
        panic!("creating {} failed: {error}", folder.display());
    }
    let services = Services::new(&packs, cx);
    cx.run_until_parked();
    set_profile(&services, Some(&folder.join("missing.dut.toml")), cx);
    let id = opened_case(&services, &folder, &case, cx);
    let list = completion_at(&services, id, case.offset, cx);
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
    assert_eq!(items, expected);
    scratch.finish();
}
