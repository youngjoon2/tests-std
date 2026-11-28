//! Read a stored record and the exact content-addressed inputs required to locate test IDs.
use hbs_record::started_by::{AgentApproval, AgentName, StartedBy, StartedByRecord};
use hbs_record::{ExportError, ExportSource, RecordLines};
use hbs_run_store::{StoreError, TornLine, fold_run_to_torn, read_input};
use hbs_schema::language::{Language, StatusWord};
use std::{
    io::{self, Write},
    path::Path,
};

/// What `hbs export` writes (`--format`): a report of export version 2 (`junit`, `csv`), or the
/// line report of the record's judging and measurement lines (`csv-lines`, FX-MEAS, GEN-R-17).
/// The record crate's kind (FX-MEAS2): the results screen exports the same kinds.
pub use hbs_record::ExportKind;

fn explain(error: ExportError) -> String {
    if crate::presentation::is_english() {
        return error.to_string();
    }
    match error {
        ExportError::SourceMismatch => "기록의 원천이 일치하지 않음".into(),
        ExportError::InputUnavailable { digest, detail } => {
            format!("입력 {} · {detail}", digest.as_str())
        }
        ExportError::DigestMismatch { expected, actual } => format!(
            "입력 해시 불일치 · 기대 {} · 읽음 {}",
            expected.as_str(),
            actual.as_str()
        ),
        ExportError::MissingTest { digest, line } => {
            format!("{}의 {line}행에 테스트 없음", digest.as_str())
        }
        ExportError::AmbiguousId { digest, line } => {
            format!("{}의 {line}행에 테스트 ID가 여러 개임", digest.as_str())
        }
        ExportError::InvalidXmlCharacter(c) => format!("XML 1.0 · U+{:04X}", u32::from(c)),
    }
}

/// A store message as the cause of an export line: the line already starts with the program
/// name (`hbs export · <folder> · <cause>`, FR-FNB-23), so the message's own `hbs: ` goes.
fn cause(error: &StoreError, record: &Path) -> String {
    let message = crate::text::store(error, record);
    match message.strip_prefix("hbs: ") {
        Some(rest) => rest.to_owned(),
        None => message,
    }
}

/// Why an exported run is incomplete, for the caller to say beside the bytes (judgment D-11,
/// BB-X-2): the bytes of every format stay what they are, and the line report has no run row
/// that could say it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Incomplete {
    /// The last line ends without its LF ([`torn_note`]).
    Torn(TornLine),
    /// Every line is whole, and the last one, `last` (counted from 1), is not the tail line
    /// ([`no_tail_note`]).
    NoTail { last: u64 },
}

/// What an export says beside its bytes (AIC-CLI), for the caller to show on stderr
/// ([`Exported::notes`]): who started the run, when the record's header says an AI operation
/// did (contract 59, 8), and why the exported run is incomplete. The bytes and the exit code do
/// not depend on either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exported {
    /// The header's `started_by` as read; `None` for a record without the member, which says
    /// nothing of who started the run (neither a person nor the command line).
    pub started_by: Option<StartedByRecord>,
    /// Why the exported run is incomplete; `None` for a complete record.
    pub incomplete: Option<Incomplete>,
}

impl Exported {
    /// The notes for stderr, one line each, in the order of the record (AIC-CLI): who started
    /// the run, from its header ([`started_by_note`]), then where the record ends without its
    /// tail ([`torn_note`], [`no_tail_note`]). None for a complete record without the member.
    pub fn notes(&self, folder: &Path) -> Vec<String> {
        let started = self
            .started_by
            .as_ref()
            .map(|by| started_by_note(folder, by));
        let incomplete = self.incomplete.as_ref().map(|incomplete| match incomplete {
            Incomplete::Torn(torn) => torn_note(folder, torn),
            Incomplete::NoTail { last } => no_tail_note(folder, *last),
        });
        started.into_iter().chain(incomplete).collect()
    }
}

/// Writes the export of the record in `folder` to `out`: a report of export version 2, or the
/// line report (the lines gathered as the record is folded line by line), both made by
/// `hbs_record::export_report`, as the results screen's are (FX-MEAS2). The paths in a cause are spelled as the caller gave `folder`; the inputs are read from
/// the parent of its absolute form. A record whose last line was cut without its LF (judgment
/// D-11) is exported up to its whole lines as an incomplete run; a record of whole lines without
/// its tail line is exported as the incomplete run it is (BB-X-2). The answer names either, and
/// who the header says started the run (AIC-CLI), for the caller to show; a failed export
/// answers only its cause.
pub fn export_record(
    folder: &Path,
    format: impl Into<ExportKind>,
    out: &mut dyn Write,
) -> io::Result<Exported> {
    let kind = format.into();
    let record = folder.join("run.jsonl");
    let absolute = std::path::absolute(folder)?;
    let mut lines = RecordLines::new();
    let mut whole: u64 = 0;
    let run = fold_run_to_torn(&absolute, |event| {
        whole += 1;
        if kind == ExportKind::Lines {
            lines.push(event);
        }
    })
    .map_err(|error| io::Error::other(cause(&error, &record)))?;
    let load = |digest: &hbs_schema::Digest| {
        let inputs = absolute
            .parent()
            .ok_or_else(|| ExportError::InputUnavailable {
                digest: digest.clone(),
                detail: crate::presentation::label(
                    "Run folder has no parent",
                    "실행 폴더의 상위 폴더 없음",
                )
                .into(),
            })?;
        let bytes = read_input(inputs, digest).map_err(|error| match error {
            StoreError::DigestMismatch { expected, actual } => {
                ExportError::DigestMismatch { expected, actual }
            }
            other => ExportError::InputUnavailable {
                digest: digest.clone(),
                detail: cause(&other, &record),
            },
        })?;
        let document = hbs_text::TextDocument::parse(&bytes).map_err(
            |hbs_text::TextError::InvalidUtf8 { valid_up_to, .. }| ExportError::InputUnavailable {
                digest: digest.clone(),
                detail: crate::console_format!(
                    "Invalid UTF-8 at byte {valid_up_to}",
                    "{valid_up_to} 바이트에서 올바르지 않은 UTF-8"
                ),
            },
        )?;
        Ok(ExportSource {
            digest: digest.clone(),
            document,
        })
    };
    let contents = hbs_record::export_report(&run.header, &run.result, &lines, kind, load)
        .map_err(|error| io::Error::other(explain(error)))?;
    out.write_all(contents.as_bytes())?;
    out.flush()?;
    let incomplete = match run.torn {
        Some(torn) => Some(Incomplete::Torn(torn)),
        None if !run.result.complete => Some(Incomplete::NoTail { last: whole }),
        None => None,
    };
    Ok(Exported {
        started_by: run.header.started_by,
        incomplete,
    })
}

/// The note after an export whose record's header says an AI operation started the run
/// (contract 59, 8; AIC-CLI): the head of the other export notes, then the words of the results
/// view's row (ux 3, 「시작 · AI 에이전트」), in the selected language.
pub fn started_by_note(folder: &Path, by: &StartedByRecord) -> String {
    started_by_note_in(crate::presentation::language(), folder, by)
}

fn started_by_note_in(lang: Language, folder: &Path, by: &StartedByRecord) -> String {
    format!(
        "hbs export · {} · {}",
        folder.display(),
        started_by_words(lang, by)
    )
}

/// Who started the run in the words of the results view's row, from the same vocabulary
/// (`StatusWord`): `Started · AI agent · <name> · <approval>` / `시작 · AI 에이전트 · <이름> ·
/// <승인>`, the approval in the words of the AI operation approval axis. A member this version
/// does not read is `Started · Value unknown to this version <its text>` (FB-2), the member's
/// text as the record holds it.
fn started_by_words(lang: Language, by: &StartedByRecord) -> String {
    let started = StatusWord::StartedByAnAiAgent.text(lang);
    match by {
        StartedByRecord::Read(StartedBy::Agent { agent, approval }) => {
            let name = match agent {
                AgentName::Claude => "Claude",
                AgentName::Codex => "Codex",
                AgentName::Copilot => "Copilot",
            };
            let approval = match approval {
                AgentApproval::Asked => StatusWord::Allowed,
                AgentApproval::KindAllowed => StatusWord::AlwaysAllowedInThisConversation,
                AgentApproval::WithoutApproval => StatusWord::ProceededWithoutApproval,
            };
            format!("{started} · {name} · {}", approval.text(lang))
        }
        StartedByRecord::Unrecognized(text) => {
            // The row's first word (`Started` / `시작`), before the agent the record does not
            // say in a form this version reads; the results view cuts it the same way.
            let head = started.split_once(" · ").map_or(started, |(head, _)| head);
            format!(
                "{head} · {} {text}",
                StatusWord::ValueUnknownToThisVersion.text(lang)
            )
        }
    }
}

/// The note after an export whose record ends in a torn line (judgment D-11): the record file,
/// the line's number and its byte count; the export holds the whole lines before it.
pub fn torn_note(folder: &Path, torn: &TornLine) -> String {
    crate::console_format!(
        "hbs export · {} · {}:{}: incomplete record: the last line ends without its line feed ({} bytes, not exported); the whole lines before it are exported",
        "hbs export · {} · {}:{}: 기록 미완: 마지막 줄이 줄바꿈 없이 끝났다({}바이트, 내보내지 않음). 그 앞의 온전한 줄까지 내보냈다",
        folder.display(),
        folder.join("run.jsonl").display(),
        torn.number,
        torn.raw.len()
    )
}

/// The note after an export whose record has whole lines only but no tail line (BB-X-2): the
/// record file and its last line, in the form of [`torn_note`]; the export holds every line.
pub fn no_tail_note(folder: &Path, last: u64) -> String {
    crate::console_format!(
        "hbs export · {} · {}:{}: incomplete record: the record ends with this line, without its tail line; all its lines are exported",
        "hbs export · {} · {}:{}: 기록 미완: 기록이 꼬리 줄 없이 이 줄에서 끝났다. 모든 줄을 내보냈다",
        folder.display(),
        folder.join("run.jsonl").display(),
        last
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AIC-CLI, acceptance 1 and 3: the note of who started the run is the export head and the
    /// words of the results view's row, in each language, for each of the nine members this
    /// version reads and for a member it does not read (its text as the record holds it, here
    /// opaque; `tests/aic_cli` gives real member texts). The words are written here by hand from
    /// ux 3 (「시작 · AI 에이전트」 and the AI operation approval axis). Catches: an approval in another word (the axis of the card's state, a
    /// spelling), the agent's spelling for its name, a swapped agent or approval, another head
    /// or separator than the results view's row, a note in the other language, and a member
    /// this version does not read that is dropped, read as a known value or shown without its
    /// text.
    #[test]
    fn the_note_of_who_started_the_run_is_the_results_row_after_the_export_head() {
        let folder = Path::new("runs").join("실행 1");
        let head = format!("hbs export · {} · ", folder.display());
        let names = [
            (AgentName::Claude, "Claude"),
            (AgentName::Codex, "Codex"),
            (AgentName::Copilot, "Copilot"),
        ];
        let approvals = [
            (AgentApproval::Asked, "Allowed", "허용됨"),
            (
                AgentApproval::KindAllowed,
                "Always allowed (this conversation)",
                "늘 허용(이 대화)",
            ),
            (
                AgentApproval::WithoutApproval,
                "Proceeded without approval",
                "승인 없이 진행",
            ),
        ];
        for (agent, name) in names {
            for (approval, english, korean) in approvals {
                let by = StartedByRecord::Read(StartedBy::Agent { agent, approval });
                assert_eq!(
                    started_by_note_in(Language::English, &folder, &by),
                    format!("{head}Started · AI agent · {name} · {english}"),
                    "{by:?}"
                );
                assert_eq!(
                    started_by_note_in(Language::Korean, &folder, &by),
                    format!("{head}시작 · AI 에이전트 · {name} · {korean}"),
                    "{by:?}"
                );
            }
        }
        for text in ["{the member's text}", "{원문 · 그대로}"] {
            let by = StartedByRecord::Unrecognized(text.to_owned());
            assert_eq!(
                started_by_note_in(Language::English, &folder, &by),
                format!("{head}Started · Value unknown to this version {text}")
            );
            assert_eq!(
                started_by_note_in(Language::Korean, &folder, &by),
                format!("{head}시작 · 이 버전이 모르는 값 {text}")
            );
        }
    }
}
