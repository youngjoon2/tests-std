//! Hand-built analyses of one small test (contract 27 row b; S2-CG plan 4.5, the row of
//! `analysis.rs`): the values a view draws and the workspace tests read, made without the
//! analysis service. Nothing here calls a parser: every range is found by line number and
//! token text with `hbs_script::fixtures::token`.
//!
//! The text is [`ANALYSIS_TEXT`], the document is `snapshot_lf(ANALYSIS_TEXT)`. Its two
//! findings are of the text layer: `window-not-attached` on line 5 (a warning with a fix: the
//! window and its line one unit deeper) and `empty-block` on line 7 (an error without a fix).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use hbs_catalog::{Generation, PackState};
use hbs_files::{ChainError, FileKind, InputError};
use hbs_schema::fixtures::{digest, type_name};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, Severity};
use hbs_script::TokenClass as Class;
use hbs_script::fixtures::{line_id, token};
use hbs_text::{ByteRange, Patch, TextDocument};

use super::snapshot::snapshot_lf;
use crate::{
    AnalysisInput, AnalysisKey, CheckLayer, DocumentAnalysis, DocumentSnapshot, Finding, FixState,
    IoFailure, LayerReason, LayerState, OutlineEntry, OutlineKind, PackNote, ProfileProblem,
    ProjectFileFault, ProjectFileProblem, SourceToken, TestKey, TokenClass,
};

/// The name the builders report in a panic.
const FIXTURE: &str = "hbs_workspace::fixtures::analysis_example";

/// The analysed test: one role, a test with an `id`, a command, a window in the block place
/// right after it, and an empty titled step. LF, no final newline missing.
pub const ANALYSIS_TEXT: &str = "uses supply main\ntest 전원 켜기\n  id power_on\n  main.on\n  within 1 s\n    expect main.output == on\n  step 끝\n";

/// The folder of the files the hand-built bench layer read. No test opens it.
const INPUT_FOLDER: &str = r"C:\hbs-fixture\프로젝트 폴더\duts";

/// The project file the hand-built `ProjectFile` reason could not read. No test opens it.
const PROJECT_FILE: &str = r"C:\hbs-fixture\프로젝트 폴더\hbstudio.toml";

/// The analyses of [`ANALYSIS_TEXT`], one per variant a view must draw (S2-CG plan 4.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnalysisExample {
    /// The document the analyses are of: `snapshot_lf(ANALYSIS_TEXT)`; every key names its id
    /// and revision, every outline entry its line ids.
    pub snapshot: Arc<DocumentSnapshot>,
    /// All three layers `Done`, against the registry of generation 1; the two findings of the
    /// text layer, no finding of the other two; nothing read beside the document, no pack
    /// note. It holds no parse and no plan (`script` and `plan` are `None`): no hand-made
    /// value of either fits this text, and no view reads them in stage 2.
    pub done: Arc<DocumentAnalysis>,
    /// The registry and bench layers unavailable, one analysis per reason, in this order:
    /// `RegistryLoading` (both, bound against no registry), `ProjectFile` (both, bound against
    /// no registry: the project file could not be read, with the system's words),
    /// `NoDutProfile` (bench), `DutProfileNotLoaded` (bench: the context's profile could not be
    /// read). The text layer is `Done` in each, with its findings. (A profile a `duts` line
    /// names that cannot be used is no reason since package FX-GEN-W, judgment D-21: the bench
    /// layer runs and the plan says it on the name.)
    pub unavailable: Vec<Arc<DocumentAnalysis>>,
    /// [`AnalysisExample::done`] with the pack note of the std pack, whose state in stage 2 is
    /// `ProductUnverified`.
    pub pack_note: Arc<DocumentAnalysis>,
    /// [`AnalysisExample::done`] with the two files of a profile chain read beside the
    /// document (`ecu_b.dut.toml` and the `ecu_a.dut.toml` it extends), with stand-in digests.
    /// Which of them are open with unsaved edits is `Analysis::unsaved_inputs`, not a field of
    /// the analysis.
    pub with_inputs: Arc<DocumentAnalysis>,
}

/// The analyses of [`ANALYSIS_TEXT`].
pub fn analysis_example() -> AnalysisExample {
    let snapshot = snapshot_lf(ANALYSIS_TEXT);
    let done = Arc::new(done(&snapshot));
    let with = |layers: [LayerState; 3], registry: Option<Generation>| {
        let mut analysis = (*done).clone();
        analysis.layers = layers;
        analysis.key.registry = registry;
        Arc::new(analysis)
    };
    let unreadable = |file: &str| {
        let path: PathBuf = [INPUT_FOLDER, file].iter().collect();
        ProfileProblem::Chain(ChainError::Input(InputError::Read {
            path,
            detail: "지정된 파일을 찾을 수 없습니다. (os error 2)".to_owned(),
        }))
    };
    let project_file = || {
        LayerState::Unavailable(LayerReason::ProjectFile(ProjectFileFault::File {
            path: Arc::from(Path::new(PROJECT_FILE)),
            problem: ProjectFileProblem::Unreadable(IoFailure {
                kind: std::io::ErrorKind::PermissionDenied,
                os_code: Some(5),
                message: "액세스가 거부되었습니다. (os error 5)".to_owned(),
            }),
        }))
    };
    let unavailable = vec![
        with(
            [
                LayerState::Done,
                LayerState::Unavailable(LayerReason::RegistryLoading),
                LayerState::Unavailable(LayerReason::RegistryLoading),
            ],
            None,
        ),
        with([LayerState::Done, project_file(), project_file()], None),
        with(
            [
                LayerState::Done,
                LayerState::Done,
                LayerState::Unavailable(LayerReason::NoDutProfile),
            ],
            Some(Generation(1)),
        ),
        with(
            [
                LayerState::Done,
                LayerState::Done,
                LayerState::Unavailable(LayerReason::DutProfileNotLoaded(unreadable(
                    "ecu_a.dut.toml",
                ))),
            ],
            Some(Generation(1)),
        ),
    ];
    let mut pack_note = (*done).clone();
    pack_note.pack_notes = Arc::from([PackNote {
        pack: type_name("std"),
        state: PackState::ProductUnverified,
    }]);
    let mut with_inputs = (*done).clone();
    with_inputs.inputs = Arc::from([
        AnalysisInput {
            path: input_path("ecu_b.dut.toml"),
            digest: digest('b'),
        },
        AnalysisInput {
            path: input_path("ecu_a.dut.toml"),
            digest: digest('a'),
        },
    ]);
    AnalysisExample {
        snapshot: Arc::clone(&snapshot),
        done,
        unavailable,
        pack_note: Arc::new(pack_note),
        with_inputs: Arc::new(with_inputs),
    }
}

fn input_path(file: &str) -> Arc<Path> {
    let path: PathBuf = [INPUT_FOLDER, file].iter().collect();
    Arc::from(path)
}

/// The analysis with all three layers done.
fn done(snapshot: &DocumentSnapshot) -> DocumentAnalysis {
    let document: &TextDocument = &snapshot.text;
    DocumentAnalysis {
        key: AnalysisKey {
            document: snapshot.id,
            revision: snapshot.revision,
            registry: Some(Generation(1)),
            inputs: 0,
            context: 0,
        },
        kind: FileKind::Test,
        script: None,
        not_toml: None,
        tokens: tokens(document).into(),
        outline: outline(document).into(),
        indent_unit: Some(2),
        findings: findings(document).into(),
        layers: [LayerState::Done, LayerState::Done, LayerState::Done],
        inputs: Arc::from([]),
        pack_notes: Arc::from([]),
        unconverted: Arc::from([]),
        plan: None,
        projection: None,
        projection_error: None,
        profile: None,
    }
}

/// Every token of [`ANALYSIS_TEXT`] by the classes of `hbs_script.md` 26.1, in text order.
fn tokens(document: &TextDocument) -> Vec<SourceToken> {
    let at = |line: usize, text: &str, occurrence: usize, class: Class| SourceToken {
        range: token(FIXTURE, document, line, text, occurrence),
        class: TokenClass::Script(class),
    };
    vec![
        at(1, "uses", 1, Class::Keyword),
        at(1, "supply", 1, Class::Type),
        at(1, "main", 1, Class::Role),
        at(2, "test", 1, Class::Keyword),
        at(2, "전원 켜기", 1, Class::Title),
        at(3, "id", 1, Class::Keyword),
        at(3, "power_on", 1, Class::Name),
        at(4, "main", 1, Class::Role),
        at(4, ".", 1, Class::Operator),
        at(4, "on", 1, Class::Member),
        at(5, "within", 1, Class::Keyword),
        at(5, "1", 1, Class::Number),
        at(5, "s", 1, Class::Unit),
        at(6, "expect", 1, Class::Keyword),
        at(6, "main", 1, Class::Role),
        at(6, ".", 1, Class::Operator),
        at(6, "output", 1, Class::Member),
        at(6, "==", 1, Class::Operator),
        at(6, "on", 1, Class::Word),
        at(7, "step", 1, Class::Keyword),
        at(7, "끝", 1, Class::Title),
    ]
}

/// The content range of line `line` of `document`.
fn content(document: &TextDocument, line: usize) -> ByteRange {
    let id = line_id(FIXTURE, document, line);
    match document.lines().iter().find(|found| found.id == id) {
        Some(found) => found.content,
        None => panic!("{FIXTURE}: line {line} has no content"),
    }
}

/// The test of line 2 and its titled step of line 7.
fn outline(document: &TextDocument) -> Vec<OutlineEntry> {
    vec![
        OutlineEntry {
            kind: OutlineKind::Script(hbs_script::OutlineKind::Test),
            title: Some(Arc::from("전원 켜기")),
            line: line_id(FIXTURE, document, 2),
            range: content(document, 2),
            depth: 0,
            test: Some(TestKey::Id(Arc::from("power_on"))),
        },
        OutlineEntry {
            kind: OutlineKind::Script(hbs_script::OutlineKind::Step),
            title: Some(Arc::from("끝")),
            line: line_id(FIXTURE, document, 7),
            range: content(document, 7),
            depth: 1,
            test: None,
        },
    ]
}

/// The two findings of the text layer (`hbs_script.md` 19.3, 20, 24).
fn findings(document: &TextDocument) -> Vec<Finding> {
    let window = token(FIXTURE, document, 5, "within 1 s", 1);
    let step = token(FIXTURE, document, 7, "step 끝", 1);
    // The fix of `window-not-attached`: one unit of spaces at the head of the window's line
    // and of the line under it.
    let unit_at = |line: usize| {
        let start = content(document, line).start;
        Patch {
            range: ByteRange { start, end: start },
            text: "  ".to_owned(),
        }
    };
    vec![
        Finding {
            diagnostic: Diagnostic::paired(
                Severity::Warning,
                Layer::Structure,
                DiagnosticKind("window-not-attached"),
                window,
                LocalizedText {
                    english: "This `within` opens after `main.on` on the line above ends. Lines that came in between are not counted. To count from `main.on`, indent it one level.".to_owned(),
                    korean: "이 `within`은 윗줄 `main.on`이 끝난 뒤에 열린다. 그 사이에 온 줄은 세지 않는다. `main.on`에서 세려면 한 단계 들여 써라.".to_owned(),
                },
                DiagnosticData::None,
            ),
            layer: CheckLayer::Text,
            fix: FixState::Fix(Arc::from([unit_at(5), unit_at(6)])),
        },
        Finding {
            diagnostic: Diagnostic::paired(
                Severity::Error,
                Layer::Structure,
                DiagnosticKind("empty-block"),
                step,
                LocalizedText {
                    english: "This `step` has no lines.".to_owned(),
                    korean: "이 `step`에 줄이 없다.".to_owned(),
                },
                DiagnosticData::None,
            ),
            layer: CheckLayer::Text,
            fix: FixState::NoFix,
        },
    ]
}
