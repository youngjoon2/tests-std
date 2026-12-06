//! The properties of the hand-built analyses of contract 27 row b (`hbs_workspace.md` 27.36):
//! the text's bytes, and each value of the text layer against what contract 22's merged
//! functions give for the same document (`hbs_script::parse`, `tokens`, `outline`,
//! `quick_fix`). The functions are another crate's, not the code under test here: they check
//! the hand-written values, they do not make them. Then each variant against its description.

use std::path::Path;

use hbs_catalog::{Generation, PackState};
use hbs_files::kind_of;
use hbs_schema::fixtures::type_name;
use hbs_script::{FixRefusal, NodeKind, OutlineKind as ScriptOutline, parse, quick_fix};
use hbs_text::TextDocument;
use hbs_workspace::fixtures::{ANALYSIS_TEXT, analysis_example, snapshot_lf};
use hbs_workspace::{
    CheckLayer, DocumentAnalysis, FileKind, FixState, LayerReason, LayerState, OutlineKind,
    PackNote, ProfileProblem, ProjectFileFault, ProjectFileProblem, SourceToken, TestKey,
    TokenClass,
};

#[test]
fn the_text_is_lf_without_a_byte_order_mark_and_holds_hangul() {
    assert!(!ANALYSIS_TEXT.starts_with('\u{feff}'));
    assert!(!ANALYSIS_TEXT.contains('\r'));
    assert!(ANALYSIS_TEXT.ends_with('\n'));
    assert_eq!(ANALYSIS_TEXT.lines().count(), 7);
    assert!(
        ANALYSIS_TEXT
            .chars()
            .any(|c| ('\u{ac00}'..='\u{d7a3}').contains(&c))
    );
}

#[test]
fn the_analyses_are_of_the_snapshot_of_the_text() {
    let example = analysis_example();
    assert_eq!(example.snapshot, snapshot_lf(ANALYSIS_TEXT));
    assert_eq!(kind_of(&example.snapshot.path), FileKind::Test);
    for analysis in every(&example) {
        assert_eq!(analysis.key.document, example.snapshot.id);
        assert_eq!(analysis.key.revision, example.snapshot.revision);
        assert_eq!(analysis.kind, FileKind::Test);
        assert_eq!(analysis.script, None);
        assert_eq!(analysis.not_toml, None);
        assert_eq!(analysis.plan, None);
        assert_eq!(analysis.layers[CheckLayer::Text.index()], LayerState::Done);
        // The text layer is the same in every variant.
        assert_eq!(analysis.tokens, example.done.tokens);
        assert_eq!(analysis.outline, example.done.outline);
        assert_eq!(analysis.findings, example.done.findings);
        assert_eq!(analysis.indent_unit, example.done.indent_unit);
    }
}

fn every(example: &hbs_workspace::fixtures::AnalysisExample) -> Vec<&DocumentAnalysis> {
    let mut all = vec![
        example.done.as_ref(),
        example.pack_note.as_ref(),
        example.with_inputs.as_ref(),
    ];
    all.extend(example.unavailable.iter().map(AsRef::as_ref));
    all
}

/// The tokens are those of `hbs_script::tokens`, each wrapped as a script class.
#[test]
fn the_tokens_are_those_of_contract_22() {
    let example = analysis_example();
    let document: &TextDocument = &example.snapshot.text;
    let script = parse(document);
    let given: Vec<SourceToken> = hbs_script::tokens(document, &script)
        .into_iter()
        .map(|token| SourceToken {
            range: token.range,
            class: TokenClass::Script(token.class),
        })
        .collect();
    assert_eq!(*example.done.tokens, *given);
}

/// The two findings are the diagnostics of the parse (the message aside, which `==` does not
/// compare), the fix of the first is the one of `quick_fix`, and the second has none.
#[test]
fn the_findings_are_the_parse_s_with_the_quick_fix_s_answer() {
    let example = analysis_example();
    let document: &TextDocument = &example.snapshot.text;
    let script = parse(document);
    let diagnostics: Vec<_> = example
        .done
        .findings
        .iter()
        .map(|finding| finding.diagnostic.clone())
        .collect();
    assert_eq!(diagnostics, script.diagnostics);
    assert_eq!(
        diagnostics
            .iter()
            .map(|diagnostic| diagnostic.kind.0)
            .collect::<Vec<_>>(),
        ["window-not-attached", "empty-block"]
    );
    for finding in example.done.findings.iter() {
        assert_eq!(finding.layer, CheckLayer::Text);
        assert!(
            !finding
                .diagnostic
                .message_in(hbs_schema::language::Language::English)
                .is_empty()
        );
        let answer = quick_fix(document, &script, &finding.diagnostic);
        match (&finding.fix, answer) {
            (FixState::Fix(patches), Ok(given)) => assert_eq!(**patches, *given),
            (FixState::NoFix, Err(FixRefusal::NoFix)) => {}
            (fix, answer) => panic!("{fix:?} against {answer:?}"),
        }
    }
    assert_eq!(example.done.indent_unit, script.indent_unit);
    assert_eq!(script.indent_unit, Some(2));
}

/// The outline is the one of `hbs_script::outline`, with each line's content range and the
/// test's key from its `id` line.
#[test]
fn the_outline_is_the_one_of_contract_22_with_ranges_and_the_test_key() {
    let example = analysis_example();
    let document: &TextDocument = &example.snapshot.text;
    let script = parse(document);
    let items = hbs_script::outline(&script);
    assert_eq!(items.len(), example.done.outline.len());
    for (entry, item) in example.done.outline.iter().zip(&items) {
        assert_eq!(entry.kind, OutlineKind::Script(item.kind));
        assert_eq!(entry.title.as_deref(), item.title.as_deref());
        assert_eq!(entry.line, item.line);
        assert_eq!(entry.depth, item.depth);
        let content = document
            .lines()
            .iter()
            .find(|line| line.id == item.line)
            .map(|line| line.content);
        assert_eq!(Some(entry.range), content);
    }
    let [test, step] = &*example.done.outline else {
        panic!("a test and its step");
    };
    assert_eq!(test.kind, OutlineKind::Script(ScriptOutline::Test));
    assert_eq!(step.kind, OutlineKind::Script(ScriptOutline::Step));
    assert!(test.range.start < step.range.start);
    // The test's `id` line names it (design 6.7); the step names no test.
    let id = script.nodes.iter().find_map(|node| match &node.kind {
        NodeKind::Test(_) => node.children.iter().find_map(|child| match &child.kind {
            NodeKind::Id(name) => Some(name.value.as_str().to_owned()),
            _ => None,
        }),
        _ => None,
    });
    assert_eq!(id.as_deref(), Some("power_on"));
    assert_eq!(test.test, Some(TestKey::Id("power_on".into())));
    assert_eq!(step.test, None);
}

#[test]
fn the_variants_are_the_ones_described() {
    let example = analysis_example();
    let done = &example.done;
    assert_eq!(
        done.layers,
        [LayerState::Done, LayerState::Done, LayerState::Done]
    );
    assert_eq!(done.key.registry, Some(Generation(1)));
    assert!(done.inputs.is_empty());
    assert!(done.pack_notes.is_empty());
    let reasons: Vec<(Option<&LayerReason>, Option<&LayerReason>)> = example
        .unavailable
        .iter()
        .map(|analysis| {
            let reason = |layer: CheckLayer| match &analysis.layers[layer.index()] {
                LayerState::Done => None,
                LayerState::Unavailable(reason) => Some(reason),
            };
            (reason(CheckLayer::Registry), reason(CheckLayer::Bench))
        })
        .collect();
    // Four since package FX-GEN-W: a profile a `duts` line names that cannot be used is no
    // reason of the bench layer (judgment D-21).
    let [loading, project, no_profile, profile] = reasons.as_slice() else {
        panic!("four unavailable variants");
    };
    assert_eq!(
        *loading,
        (
            Some(&LayerReason::RegistryLoading),
            Some(&LayerReason::RegistryLoading)
        )
    );
    // The project file's reason carries its cause (FX-GEN-W): a file the system did not let
    // be read.
    for reason in [project.0, project.1] {
        assert!(
            matches!(
                reason,
                Some(LayerReason::ProjectFile(ProjectFileFault::File {
                    path,
                    problem: ProjectFileProblem::Unreadable(failure),
                })) if path.ends_with("hbstudio.toml") && failure.os_code == Some(5)
            ),
            "{reason:?}"
        );
    }
    assert_eq!(*no_profile, (None, Some(&LayerReason::NoDutProfile)));
    assert!(matches!(
        profile,
        (
            None,
            Some(LayerReason::DutProfileNotLoaded(ProfileProblem::Chain(_)))
        )
    ));
    // Bound against no registry when the registry layer did not run for want of one.
    let registries: Vec<Option<Generation>> = example
        .unavailable
        .iter()
        .map(|analysis| analysis.key.registry)
        .collect();
    assert_eq!(
        registries,
        [None, None, Some(Generation(1)), Some(Generation(1))]
    );
    assert_eq!(
        *example.pack_note.pack_notes,
        [PackNote {
            pack: type_name("std"),
            state: PackState::ProductUnverified
        }]
    );
    let inputs: Vec<&Path> = example
        .with_inputs
        .inputs
        .iter()
        .map(|input| input.path.as_ref())
        .collect();
    assert_eq!(inputs.len(), 2);
    assert_ne!(inputs[0], inputs[1]);
    for path in inputs {
        assert!(path.is_absolute());
        assert!(path.starts_with(r"C:\hbs-fixture"));
        assert_eq!(kind_of(path), FileKind::DutProfile);
    }
    assert_ne!(
        example.with_inputs.inputs[0].digest,
        example.with_inputs.inputs[1].digest
    );
}
