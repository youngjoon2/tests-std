use hbs_record::{EndStateEvent, Event, Header, Refused, RunResult, VerdictEvent};
use hbs_schema::{Digest, Source};
use hbs_text::TextDocument;
use std::{fmt, path::Path, sync::Arc};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResultsError {
    NotInThisStage,
    NoRecord,
    Read { path: Arc<Path>, detail: Arc<str> },
}
impl fmt::Display for ResultsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInThisStage => write!(f, "쓸 수 없음(결과 읽기 본문이 이 단계에 없음)"),
            Self::NoRecord => write!(f, "쓸 수 없음(알려진 실행 기록 없음)"),
            Self::Read { path, detail } => write!(f, "쓸 수 없음({}: {detail})", path.display()),
        }
    }
}
/// The host-stamped source and complete original judgement, including absent evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedVerdict {
    pub number: u64,
    pub source: Source,
    pub judgement: VerdictEvent,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredText {
    pub digest: Digest,
    pub text: Result<Arc<TextDocument>, ResultsError>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentLine {
    pub raw: Arc<[u8]>,
    pub event: Result<Event, Arc<str>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentView {
    pub path: Option<Arc<str>>,
    pub source: Source,
    pub declaration: hbs_record::ResourceEvent,
    pub record_line: u64,
    pub lines: Arc<[AttachmentLine]>,
    pub issues: Arc<[Arc<str>]>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedEndState {
    pub number: u64,
    pub source: Source,
    pub channel: EndStateEvent,
}
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct RecordedDetails {
    pub refusal: Option<Arc<Refused>>,
    pub verdicts: Arc<[RecordedVerdict]>,
    pub end_states: Arc<[RecordedEndState]>,
}
/// Data from the record. Construction performs neither decoding nor IO.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunResults {
    header: Arc<Header>,
    result: Arc<RunResult>,
    details: RecordedDetails,
    attachments: Arc<[AttachmentView]>,
    inputs: Arc<[StoredText]>,
    trailing: Option<Arc<[u8]>>,
}
impl RunResults {
    pub fn new(
        header: Arc<Header>,
        result: Arc<RunResult>,
        details: RecordedDetails,
        attachments: Arc<[AttachmentView]>,
        inputs: Arc<[StoredText]>,
        trailing: Option<Arc<[u8]>>,
    ) -> Self {
        Self {
            header,
            result,
            details,
            attachments,
            inputs,
            trailing,
        }
    }
    pub fn header(&self) -> &Header {
        &self.header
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
    pub fn attachments(&self) -> &[AttachmentView] {
        &self.attachments
    }
    pub fn inputs(&self) -> &[StoredText] {
        &self.inputs
    }
    pub fn trailing(&self) -> Option<&[u8]> {
        self.trailing.as_deref()
    }
    pub fn input_text(&self, digest: &Digest) -> Result<Option<Arc<TextDocument>>, ResultsError> {
        self.inputs
            .iter()
            .find(|text| &text.digest == digest)
            .map(|text| text.text.clone())
            .transpose()
    }
}
