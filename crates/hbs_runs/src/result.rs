use hbs_record::{EndStateEvent, Event, Header, Refused, RunResult, VerdictEvent};
use hbs_schema::{Digest, Source};
use hbs_text::TextDocument;
use std::{
    borrow::Cow,
    collections::HashMap,
    fmt,
    path::{Component, Path},
    sync::Arc,
};

/// The first record version whose header writes an input under the project root as its path
/// from that root, its names joined by `/` (`hbs_cli.md` 7.5, GEN-R-18). An earlier record keeps
/// the path as the run received it.
const PATHS_FROM_THE_ROOT_SINCE: u32 = 2;

#[derive(Clone, PartialEq, Eq)]
pub enum ResultsError {
    NoRecord,
    MissingLf {
        path: Arc<Path>,
        number: u64,
        raw: Arc<[u8]>,
    },
    LineTooLong {
        path: Arc<Path>,
        number: u64,
        limit: usize,
    },
    Read {
        path: Arc<Path>,
        detail: hbs_schema::language::LocalizedText,
    },
}
impl ResultsError {
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        self.message_with_paths(lang, |path| path.display().to_string())
    }

    /// Formats structured file locations before composing the diagnostic.
    pub fn message_with_paths(
        &self,
        lang: hbs_schema::language::Language,
        show: impl Fn(&Path) -> String,
    ) -> String {
        match self {
            Self::NoRecord => lang
                .label(
                    "Unavailable (no known run record)",
                    "쓸 수 없음(알려진 실행 기록 없음)",
                )
                .into(),
            Self::MissingLf { path, number, raw } => hbs_schema::human_format!(
                lang,
                "Unavailable ({} · line {number} · missing final LF · {})",
                "쓸 수 없음({} · {number}행 · 끝 LF 없음 · {})",
                show(path),
                hbs_schema::byte_size(lang, raw.len() as u64)
            ),
            Self::LineTooLong {
                path,
                number,
                limit,
            } => hbs_schema::human_format!(
                lang,
                "Unavailable ({} · line {number} exceeds {limit} bytes)",
                "쓸 수 없음({} · {number}행 · 기록 줄 {limit}바이트 초과)",
                show(path)
            ),
            Self::Read { path, detail } => hbs_schema::human_format!(
                lang,
                "Unavailable ({}: {})",
                "쓸 수 없음({}: {})",
                show(path),
                detail.text(lang)
            ),
        }
    }
}
// Debug is bounded: the record line's bytes are counted, not written. The exact bytes are
// available through MissingLf::raw. There is no Display: the words are in the language the
// screen passes to `message_in` (S7-LANG4).
impl fmt::Debug for ResultsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRecord => f.write_str("NoRecord"),
            Self::MissingLf { path, number, raw } => f
                .debug_struct("MissingLf")
                .field("path", path)
                .field("number", number)
                .field("bytes", &raw.len())
                .finish(),
            Self::LineTooLong {
                path,
                number,
                limit,
            } => f
                .debug_struct("LineTooLong")
                .field("path", path)
                .field("number", number)
                .field("limit", limit)
                .finish(),
            Self::Read { path, detail } => f
                .debug_struct("Read")
                .field("path", path)
                .field("detail", detail)
                .finish(),
        }
    }
}
/// The last line of a record that ends without its LF (judgment D-11): it was being written when
/// the writer stopped. The record is folded up to the whole lines before it and is incomplete;
/// this keeps the file, the line's 1-based number and its bytes as read, undecoded.
#[derive(Clone, PartialEq, Eq)]
pub struct TornRecordLine {
    pub path: Arc<Path>,
    pub number: u64,
    pub raw: Arc<[u8]>,
}
// Debug is bounded like `ResultsError`'s: the torn line can be as long as a record line may be,
// so its bytes are counted, not written. They are in `raw`.
impl fmt::Debug for TornRecordLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TornRecordLine")
            .field("path", &self.path)
            .field("number", &self.number)
            .field("bytes", &self.raw.len())
            .finish()
    }
}
/// The host-stamped source and complete original judgement, including absent evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedVerdict {
    pub number: u64,
    pub source: Source,
    pub judgement: VerdictEvent,
    /// The person's answer a judging line of mode `ask` was judged by (FX-ASK2, record version
    /// 4): the answer of the `ask` line of the same step right before it. `None` for every other
    /// line. A screen shows it with the origin `사람의 답` (ux 3): the verdict line itself holds
    /// no value and no origin.
    pub answer: Option<hbs_record::OperatorAnswer>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredText {
    pub digest: Digest,
    pub text: Result<Arc<TextDocument>, ResultsError>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentLine {
    pub raw: Arc<[u8]>,
    pub event: Result<Event, hbs_schema::language::LocalizedText>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentView {
    pub path: Option<Arc<str>>,
    pub source: Source,
    pub declaration: hbs_record::ResourceEvent,
    pub record_line: u64,
    pub lines: Arc<[AttachmentLine]>,
    pub issues: Arc<[hbs_schema::language::LocalizedText]>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedEndState {
    pub number: u64,
    pub source: Source,
    pub channel: EndStateEvent,
}
/// Why a node of the run ended without its work: a node error, or a call the guard refused
/// (FR-GAP-7). The record line's number and source and the original event stay as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordedProblem {
    NodeError {
        number: u64,
        source: Source,
        event: hbs_record::NodeErrorEvent,
    },
    Refused {
        number: u64,
        source: Source,
        action: hbs_record::ActionEvent,
        refusal: hbs_record::RefusalError,
    },
}
impl RecordedProblem {
    pub fn number(&self) -> u64 {
        match self {
            Self::NodeError { number, .. } | Self::Refused { number, .. } => *number,
        }
    }
    pub fn step(&self) -> &hbs_schema::StepRef {
        match self {
            Self::NodeError { event, .. } => &event.step,
            Self::Refused { action, .. } => &action.step,
        }
    }
}
/// A `let` line of the record (FR-FNA-25, FX-UI2e): the value a `let` got and what it took it
/// from (`LetEvent::source`: a reading, a code command's output, a copied name), with the record
/// line's number and source as written. It gives no verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedLet {
    pub number: u64,
    pub source: Source,
    pub event: hbs_record::LetEvent,
}
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct RecordedDetails {
    pub refusal: Option<Arc<Refused>>,
    pub verdicts: Arc<[RecordedVerdict]>,
    pub end_states: Arc<[RecordedEndState]>,
    /// The node errors and refused calls, in record order.
    pub problems: Arc<[RecordedProblem]>,
}
/// Data from the record. Construction performs neither decoding nor IO.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunResults {
    header: Arc<Header>,
    result: Arc<RunResult>,
    details: RecordedDetails,
    attachments: Arc<[AttachmentView]>,
    inputs: Arc<[StoredText]>,
    first_input: Arc<HashMap<Digest, usize>>,
    pub(crate) control_loss: Option<hbs_record::ControlLoss>,
    pub(crate) manual_intervention: bool,
    pub(crate) manual: Arc<[(u64, Source, hbs_record::ManualEvent)]>,
    pub(crate) walk: Option<crate::debug::RecordedWalk>,
    pub(crate) torn: Option<TornRecordLine>,
    /// See [`RunResults::project_root`].
    pub(crate) project: Option<Arc<Path>>,
    /// See [`RunResults::lets`].
    pub(crate) lets: Arc<[RecordedLet]>,
    /// See [`RunResults::record_lines`].
    pub(crate) lines: Option<Arc<hbs_record::RecordLines>>,
}
impl RunResults {
    pub fn new(
        header: Arc<Header>,
        result: Arc<RunResult>,
        details: RecordedDetails,
        attachments: Arc<[AttachmentView]>,
        inputs: Arc<[StoredText]>,
    ) -> Self {
        let mut first_input = HashMap::new();
        for (index, input) in inputs.iter().enumerate() {
            first_input.entry(input.digest.clone()).or_insert(index);
        }
        let manual_intervention = header
            .flags
            .iter()
            .any(|f| f == hbs_record::RunFlag::ManualIntervention.as_str());
        Self {
            control_loss: None,
            manual_intervention,
            manual: Arc::from([]),
            header,
            result,
            details,
            attachments,
            inputs,
            first_input: Arc::new(first_input),
            walk: None,
            torn: None,
            project: None,
            lets: Arc::from([]),
            lines: None,
        }
    }
    /// The record's judging and measurement lines with the test or file scope each stands in,
    /// gathered as the record was read (FX-MEAS2): what its line report reads
    /// (`hbs_record::export_lines`). `None` for a record built here without a read.
    pub fn record_lines(&self) -> Option<&hbs_record::RecordLines> {
        self.lines.as_deref()
    }
    /// The record's `let` lines in record order (FX-UI2e): what each `let` took its value from.
    /// A record built here without a read has none.
    pub fn lets(&self) -> &[RecordedLet] {
        &self.lets
    }
    /// The `let` line numbered `number`, when there is one: a search, never a scan.
    pub fn let_line(&self, number: u64) -> Option<&RecordedLet> {
        let at = self
            .lets
            .binary_search_by_key(&number, |line| line.number)
            .ok()?;
        self.lets.get(at)
    }
    /// The project the record's header paths are written from (FX-MRG2, GEN-R-18): the folder
    /// P when the record was read from `P\.hbstudio\runs\<run>`, the run folder place of the
    /// project P, and P then held the project file `hbstudio.toml`. `None` when the record's
    /// folder does not say so; a record built here without a read has none.
    pub fn project_root(&self) -> Option<&Path> {
        self.project.as_deref()
    }
    /// The file of the recorded input `digest` on this PC (FX-MRG2): the path the header writes
    /// for it, when every header entry of that digest writes the same one (the digest cannot
    /// tell two paths of identical bytes apart); otherwise `None`.
    ///
    /// The header says what each path is when it has the `path_kind` member (record version 3,
    /// FX-CLI5; FX-UI3): `from_root` is the path from the project root
    /// ([`RunResults::project_root`]), that root and those names when the root is known;
    /// `as_received` is the text the run was given, as written, even when it has the form of a
    /// path from the root. Every entry of the digest must then say the same.
    ///
    /// Without the member (every record of version 1 or 2, and one of version 3 before the
    /// member) the rule of FX-MRG2 stays: in a record of version 2 or later a path of plain names
    /// joined by `/` is from the project root, with a root that root and those names, without
    /// one as written. Any other path (absolute, written with `\`, `.` or `..`, or of a version
    /// 1 record, which keeps the path the run received) is as written, so a relative one names
    /// no file here.
    pub fn input_path(&self, digest: &Digest) -> Option<Cow<'_, Path>> {
        let mut inputs = self
            .header
            .inputs
            .iter()
            .enumerate()
            .filter(|(_, i)| &i.input == digest);
        let (at, first) = inputs.next()?;
        let kind = self.header.path_kind(at);
        if !inputs.all(|(index, i)| i.path == first.path && self.header.path_kind(index) == kind) {
            return None;
        }
        let from_root = match kind {
            Some(hbs_record::PathKind::FromRoot) => names_from_the_root(&first.path),
            Some(hbs_record::PathKind::AsReceived) => None,
            None => (self.header.record >= PATHS_FROM_THE_ROOT_SINCE)
                .then(|| names_from_the_root(&first.path))
                .flatten(),
        };
        Some(match (self.project.as_deref(), from_root) {
            (Some(root), Some(names)) => {
                Cow::Owned(names.fold(root.to_path_buf(), |path, name| path.join(name)))
            }
            _ => Cow::Borrowed(Path::new(&first.path)),
        })
    }
    /// The run suite of a suite run (record version 5, ADR 0058): its name, the digest of its
    /// file and its stop policy, from the header. `None`: the run is no suite run.
    pub fn suite(&self) -> Option<&hbs_record::version5::SuiteHeader> {
        self.header.suite.as_ref()
    }
    /// The entries of a suite run, in entry order (ADR 0058, `hbs_runs.md` "P2-C"): the digest of
    /// each entry's test file, as the header lists its test inputs (the engine writes them in the
    /// order of the start, the entries' order), each once. Empty for a run that is no suite run.
    /// The results of an entry are the tests and the file scope of its digest.
    pub fn suite_entries(&self) -> Vec<&Digest> {
        if self.header.suite.is_none() {
            return Vec::new();
        }
        let mut entries: Vec<&Digest> = Vec::new();
        for input in self
            .header
            .inputs
            .iter()
            .filter(|input| input.kind == hbs_record::InputKind::Test)
        {
            if !entries.contains(&&input.input) {
                entries.push(&input.input);
            }
        }
        entries
    }
    /// The record's last line when it ended without its LF (judgment D-11). The result holds
    /// the whole lines before it, and has no tail, so it is incomplete.
    pub fn torn_line(&self) -> Option<&TornRecordLine> {
        self.torn.as_ref()
    }
    /// A flagged idle record or an accepted changing request in an authored run.
    pub fn manual_events(&self) -> &[(u64, Source, hbs_record::ManualEvent)] {
        &self.manual
    }
    pub fn manual_intervention(&self) -> bool {
        self.manual_intervention
    }
    pub fn header(&self) -> &Header {
        &self.header
    }
    /// Who started the run, from the record's header as read (contract 59, 8): the member
    /// `started_by`, or `None` when the header holds none (no AI operation of this app started
    /// the run; which start it was, the record does not say).
    pub fn started_by(&self) -> Option<&hbs_record::started_by::StartedByRecord> {
        self.header.started_by.as_ref()
    }
    pub fn result(&self) -> &RunResult {
        &self.result
    }
    pub fn refusal(&self) -> Option<&Refused> {
        self.details.refusal.as_deref()
    }
    pub fn verdicts(&self) -> &[RecordedVerdict] {
        &self.details.verdicts
    }
    pub fn end_states(&self) -> &[RecordedEndState] {
        &self.details.end_states
    }
    pub fn problems(&self) -> &[RecordedProblem] {
        &self.details.problems
    }
    /// A new cursor sharing the already-read record's positions.
    pub fn recorded_walk(&self) -> Option<crate::debug::RecordedWalk> {
        self.walk.clone()
    }
    pub fn attachments(&self) -> &[AttachmentView] {
        &self.attachments
    }
    pub fn inputs(&self) -> &[StoredText] {
        &self.inputs
    }
    pub fn input_text(&self, digest: &Digest) -> Result<Option<Arc<TextDocument>>, ResultsError> {
        self.first_input
            .get(digest)
            .map(|&index| self.inputs[index].text.clone())
            .transpose()
    }
}

/// The names of `written` when it has the form of a header path from the project root: one or
/// more names joined by `/`, each one plain path component (no `\`, `.`, `..`, drive or root).
fn names_from_the_root(written: &str) -> Option<std::str::Split<'_, char>> {
    let plain = |name: &str| {
        let mut parts = Path::new(name).components();
        matches!(
            (parts.next(), parts.next()),
            (Some(Component::Normal(part)), None) if part.to_str() == Some(name)
        )
    };
    written.split('/').all(plain).then(|| written.split('/'))
}
