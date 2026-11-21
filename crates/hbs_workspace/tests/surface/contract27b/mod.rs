//! The surface of contract 27 row b that works in the skeleton (`hbs_workspace.md` 27.29):
//! the listed traits of the value types, the constants, the table of `freshness` written here
//! by hand, `CheckLayer::index`, the constructors and accessors of the registry values, the
//! values passed on from `hbs_files` and `hbs_plan`, the events the two services emit and the
//! signatures of their calls. That a completion request has no public constructor is checked
//! by the `compile_fail` example on the type.

use std::fmt::Debug;
use std::hash::Hash;
use std::path::Path;
use std::sync::Arc;

use gpui::{Context, Entity, EventEmitter};
use hbs_catalog::fixtures::std_snapshot;
use hbs_catalog::{Generation, PackState};
use hbs_schema::fixtures::{digest, type_name};
use hbs_text::fixtures::document_lf;
use hbs_text::{ByteRange, Revision, TextBuffer};
use hbs_workspace::fixtures::snapshot_lf;
use hbs_workspace::{
    ANALYSES_RUNNING_MAX, Analysis, AnalysisError, AnalysisEvent, AnalysisInput, AnalysisKey,
    CHECK_LAYERS, COMPLETION_ITEMS_MAX, CandidateKind, ChainError, CheckLayer, CompletionItem,
    CompletionList, CompletionRequest, DocumentAnalysis, DocumentId, Documents, Excerpt,
    FileFindings, Finding, FixState, Freshness, InputError, ItemPack, LayerReason, LayerState, Now,
    OutlineEntry, OutlineKind, PackGroupFile, PackNote, PackPlaceInputs, ProcedureProblem,
    ProfileProblem, Project, ProjectFileProblem, ProjectFileState, Registries, RegistryEvent,
    RegistryReady, RegistryState, SourceToken, TokenClass, TomlError, TomlTokenClass,
    WorkspaceContext, freshness,
};

fn value<T: Clone + Debug + PartialEq + Eq>() {}
fn copied<T: Copy>() {}
fn hashed<T: Hash>() {}
fn shared_between_threads<T: Send + Sync>() {}
fn emits<T: EventEmitter<E>, E: 'static>() {}

#[test]
fn every_value_type_is_a_comparable_value() {
    value::<PackPlaceInputs>();
    value::<FileFindings>();
    value::<ProjectFileProblem>();
    value::<ProjectFileState>();
    value::<PackGroupFile>();
    value::<RegistryReady>();
    value::<RegistryState>();
    value::<RegistryEvent>();
    value::<AnalysisKey>();
    value::<Now>();
    value::<CheckLayer>();
    value::<ProfileProblem>();
    value::<ProcedureProblem>();
    value::<LayerReason>();
    value::<LayerState>();
    value::<Freshness>();
    value::<TomlTokenClass>();
    value::<TokenClass>();
    value::<SourceToken>();
    value::<OutlineKind>();
    value::<OutlineEntry>();
    value::<FixState>();
    value::<Finding>();
    value::<AnalysisInput>();
    value::<PackNote>();
    value::<DocumentAnalysis>();
    value::<AnalysisError>();
    value::<AnalysisEvent>();
    value::<CompletionRequest>();
    value::<ItemPack>();
    value::<CompletionItem>();
    value::<CompletionList>();
}

#[test]
fn keys_layers_classes_and_requests_are_copied_and_the_small_ones_hashed() {
    copied::<AnalysisKey>();
    copied::<Now>();
    copied::<CheckLayer>();
    copied::<Freshness>();
    copied::<TomlTokenClass>();
    copied::<TokenClass>();
    copied::<SourceToken>();
    copied::<OutlineKind>();
    copied::<CompletionRequest>();
    hashed::<AnalysisKey>();
    hashed::<Now>();
    hashed::<CheckLayer>();
    hashed::<Freshness>();
    hashed::<TomlTokenClass>();
    hashed::<CompletionRequest>();
}

/// A published value may be handed to the background executor (a view builds its decorations
/// there, S2-CG plan 2.2 step 5).
#[test]
fn published_values_can_be_handed_to_another_thread() {
    shared_between_threads::<DocumentAnalysis>();
    shared_between_threads::<CompletionList>();
    shared_between_threads::<RegistryState>();
}

#[test]
fn the_two_services_emit_their_events() {
    emits::<Registries, RegistryEvent>();
    emits::<Analysis, AnalysisEvent>();
}

/// The bounds, written here by hand: two analyses at a time ([출발점]); the completion bound
/// is contract 25's own, passed on (no second bound in this crate).
#[test]
fn the_bounds_are_two_analyses_and_the_completion_bound_of_contract_25() {
    assert_eq!(ANALYSES_RUNNING_MAX, 2);
    assert_eq!(COMPLETION_ITEMS_MAX, 200);
    assert_eq!(COMPLETION_ITEMS_MAX, hbs_plan::COMPLETION_ITEMS_MAX);
}

#[test]
fn the_three_layers_are_text_registry_bench_in_this_order() {
    assert_eq!(
        CHECK_LAYERS,
        [CheckLayer::Text, CheckLayer::Registry, CheckLayer::Bench]
    );
    for (at, layer) in CHECK_LAYERS.into_iter().enumerate() {
        assert_eq!(layer.index(), at);
    }
}

/// A key of document 1 at a revision, registry generation 3, input generation 5 and context
/// generation 7, and the `Now` that equals it.
fn key_and_now() -> (AnalysisKey, Now) {
    let snapshot = snapshot_lf("uses supply main\n");
    let revision = snapshot.revision;
    let key = AnalysisKey {
        document: snapshot.id,
        revision,
        registry: Some(Generation(3)),
        inputs: 5,
        context: 7,
    };
    let now = Now {
        revision,
        registry: Some(Generation(3)),
        inputs: 5,
        context: 7,
    };
    (key, now)
}

/// A revision other than the one of `key_and_now`.
fn other_revision() -> Revision {
    let mut buffer = TextBuffer::new(document_lf("uses supply main\n"));
    let applied = buffer.apply(&[hbs_text::Patch {
        range: ByteRange { start: 0, end: 0 },
        text: "#\n".to_owned(),
    }]);
    assert!(applied.is_ok());
    let revision = buffer.revision();
    assert_ne!(revision, key_and_now().0.revision);
    revision
}

/// S2-CG plan 4.3 item 19, as a table written by hand: which layers stay current when one
/// input changes (and when two do).
#[test]
fn freshness_follows_the_table_of_the_layers() {
    use Freshness::{Current as C, Stale as S};
    let (key, now) = key_and_now();
    let cases: [(&str, Now, [Freshness; 3]); 9] = [
        ("nothing changed", now, [C, C, C]),
        (
            "the revision",
            Now {
                revision: other_revision(),
                ..now
            },
            [S, S, S],
        ),
        (
            "the registry generation",
            Now {
                registry: Some(Generation(4)),
                ..now
            },
            [C, S, S],
        ),
        (
            "a registry where there was none",
            Now {
                registry: None,
                ..now
            },
            [C, S, S],
        ),
        ("the input generation", Now { inputs: 6, ..now }, [C, S, S]),
        (
            "the context generation",
            Now { context: 8, ..now },
            [C, C, S],
        ),
        (
            "the context and the inputs",
            Now {
                inputs: 6,
                context: 8,
                ..now
            },
            [C, S, S],
        ),
        (
            "the revision and the context",
            Now {
                revision: other_revision(),
                context: 8,
                ..now
            },
            [S, S, S],
        ),
        (
            "the registry and the context",
            Now {
                registry: Some(Generation(2)),
                context: 6,
                ..now
            },
            [C, S, S],
        ),
    ];
    for (name, now, expected) in cases {
        assert_eq!(freshness(&key, &now), expected, "{name}");
    }
    // The key of no registry is current against no registry.
    let unbound = AnalysisKey {
        registry: None,
        ..key
    };
    assert_eq!(
        freshness(
            &unbound,
            &Now {
                registry: None,
                ..now
            }
        ),
        [C, C, C]
    );
}

#[test]
fn the_registry_values_hold_what_they_are_made_of() {
    let product: Arc<Path> = Arc::from(Path::new(r"C:\hbs-fixture\설치\packs"));
    let places = PackPlaceInputs::new(Arc::clone(&product));
    assert_eq!(places.product, product);
    let snapshot = std_snapshot();
    let ready = RegistryReady::new(snapshot.clone(), ProjectFileState::NotFound, Arc::from([]));
    assert_eq!(ready.snapshot(), &snapshot);
    assert_eq!(ready.project_file(), &ProjectFileState::NotFound);
    assert!(ready.pack_groups().is_empty());
    assert_eq!(
        RegistryState::Ready(ready.clone()),
        RegistryState::Ready(ready)
    );
    // A pack and its state, as completion items and pack notes carry them.
    let note = PackNote {
        pack: type_name("std"),
        state: PackState::ProductUnverified,
    };
    assert_eq!(ItemPack::Pack(note.clone()), ItemPack::Pack(note));
    let input = AnalysisInput {
        path: Arc::from(Path::new(r"C:\hbs-fixture\a.dut.toml")),
        digest: digest('a'),
    };
    assert_eq!(input.clone(), input);
}

/// Why a procedure file could not be used is a value of its own (27.29; 27.40 reading 4,
/// package S2-CG decisions 32 item 3): it carries the passed-on `InputError` and `Excerpt`, it
/// is not the chain's error for the same failure, and two values are equal only when every
/// field is. Catches a hand-written comparison that leaves a field out, and a variant that
/// borrows another's value.
#[test]
fn a_procedure_problem_is_its_own_comparable_value() {
    let path: Arc<Path> = Arc::from(Path::new(r"C:\hbs-fixture\리그\절차.hbt"));
    let read = InputError::Read {
        path: path.to_path_buf(),
        detail: "지정된 파일을 찾을 수 없습니다. (os error 2)".to_owned(),
    };
    let input = ProcedureProblem::Input(read.clone());
    assert_eq!(input.clone(), input);
    assert_ne!(
        input,
        ProcedureProblem::Input(InputError::PathForm {
            text: "../절차.hbt".to_owned(),
        })
    );
    assert_ne!(
        ProfileProblem::Procedures(input.clone()),
        ProfileProblem::Chain(ChainError::Input(read))
    );
    let bytes = b"group a\n\xff\n";
    let excerpt: Option<Box<Excerpt>> =
        hbs_workspace::excerpt(bytes, ByteRange { start: 8, end: 8 }).map(Box::new);
    assert!(excerpt.is_some());
    let not_text =
        |path: &Arc<Path>, valid_up_to, excerpt: &Option<Box<Excerpt>>| ProcedureProblem::NotText {
            path: Arc::clone(path),
            valid_up_to,
            excerpt: excerpt.clone(),
        };
    let other: Arc<Path> = Arc::from(Path::new(r"C:\hbs-fixture\리그\다른.hbt"));
    let at_8 = not_text(&path, 8, &excerpt);
    assert_eq!(at_8.clone(), at_8);
    assert_eq!(not_text(&path, 8, &excerpt), at_8);
    assert_ne!(not_text(&path, 9, &excerpt), at_8, "valid_up_to");
    assert_ne!(not_text(&other, 8, &excerpt), at_8, "path");
    assert_ne!(not_text(&path, 8, &None), at_8, "excerpt");
    assert_ne!(at_8, input);
    // `Debug` names the variant and its values (an unknown variant is shown with it, FB-2).
    let written = format!("{at_8:?}");
    assert!(written.starts_with("NotText"), "{written}");
    assert!(written.contains("valid_up_to: 8"), "{written}");
}

/// The values passed on are the ones of their crates: a view names them through this crate.
#[test]
fn the_passed_on_values_are_those_of_their_crates() {
    let text = b"a = 1\nb = \"x\"\n";
    let at = ByteRange { start: 6, end: 7 };
    let ours: Option<Excerpt> = hbs_workspace::excerpt(text, at);
    assert_eq!(ours, hbs_files::excerpt(text, at));
    assert_eq!(
        ours.map(|excerpt| (excerpt.line, excerpt.column)),
        Some((2, 1))
    );
    let refused: TomlError = hbs_files::TomlError::InvalidUtf8 { valid_up_to: 0 };
    assert_eq!(refused, TomlError::InvalidUtf8 { valid_up_to: 0 });
    let kind: CandidateKind = hbs_plan::CandidateKind::Keyword;
    assert_eq!(kind, CandidateKind::Keyword);
}

/// `Registries::new` as a function pointer.
type NewRegistries =
    fn(PackPlaceInputs, Entity<Project>, Entity<Documents>, &mut Context<Registries>) -> Registries;

/// `Analysis::new` as a function pointer.
type NewAnalysis = fn(
    Entity<Documents>,
    Entity<Project>,
    Entity<Registries>,
    Entity<WorkspaceContext>,
    &mut Context<Analysis>,
) -> Analysis;

/// The answer of `Analysis::complete`.
type Asked = Result<CompletionRequest, AnalysisError>;

/// `Analysis::complete` as a function pointer.
type Complete = fn(&mut Analysis, DocumentId, Revision, usize, &mut Context<Analysis>) -> Asked;

/// The calls of the two services with the argument and result types the contract lists.
#[test]
fn the_calls_have_their_listed_signatures() {
    let _: NewRegistries = Registries::new;
    let _: fn(&Registries) -> Arc<RegistryState> = Registries::state;
    let _: fn(&mut Registries, &mut Context<Registries>) = Registries::reload;
    let _: NewAnalysis = Analysis::new;
    let _: fn(&Analysis, DocumentId) -> Option<Arc<DocumentAnalysis>> = Analysis::snapshot;
    let _: fn(&Analysis, DocumentId) -> Option<Now> = Analysis::now;
    let _: fn(&Analysis, DocumentId) -> Arc<[Arc<Path>]> = Analysis::unsaved_inputs;
    let _: Complete = Analysis::complete;
    let _: fn(&AnalysisKey, &Now) -> [Freshness; 3] = freshness;
    let _: fn(Arc<Path>) -> PackPlaceInputs = PackPlaceInputs::new;
    // A layer that ran and one that did not, as values.
    assert_ne!(
        LayerState::Done,
        LayerState::Unavailable(LayerReason::NotThisKind)
    );
    assert_ne!(FixState::NoFix, FixState::NoFixFunction);
}
