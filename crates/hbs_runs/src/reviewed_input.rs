//! Saved input and source lines shown before the user's next run (contract 36).
//!
//! The accepted changes outlive the session that accepted them: with
//! [`Runs::keep_reviews_in`](crate::Runs::keep_reviews_in) the ledger is read from a file in the
//! app's local folder when the model starts and written again after every change, so the first
//! run of a later session still shows the lines. A record that cannot be read is not taken as
//! "nothing accepted": the next run shows the review with the reason (fail closed).
use crate::{RunInputFile, RunRequest};
use hbs_schema::{Digest, language::LocalizedText};
use std::{io::Read, num::NonZeroU32, path::Path, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunImpact {
    Energize,
    IncreasedSetpoint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewedLine {
    /// The saved file this line is in and its bytes when the line was accepted: the accepted
    /// document itself for a test or group change, or the test whose plan an accepted DUT
    /// profile change raised (the action that now gets the higher setpoint).
    pub file: RunInputFile,
    pub line: NonZeroU32,
    pub text: Arc<str>,
    pub impact: RunImpact,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewedRunInput {
    /// The accepted document after the change, as saved: the run that uses these bytes is the
    /// run the lines are confirmed for.
    pub file: RunInputFile,
    pub lines: Arc<[ReviewedLine]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputMatch {
    NotSelected,
    SameBytes,
    Changed,
}

impl ReviewedRunInput {
    /// An approval for one saved revision cannot be spent on later bytes or a
    /// different file. Imported groups and every profile ancestor are inputs. A listed line in
    /// another input of the run (the test of a DUT profile change) whose bytes changed since
    /// makes the match `Changed` too: its line number and text are of the older bytes.
    pub fn match_request(&self, request: &RunRequest) -> InputMatch {
        let files = || {
            std::iter::once(&request.file)
                .chain(request.inputs.iter())
                .chain(request.profile_chain.iter())
        };
        let mut result = InputMatch::NotSelected;
        for file in files().filter(|file| file.path == self.file.path) {
            if file.digest != self.file.digest {
                return InputMatch::Changed;
            }
            result = InputMatch::SameBytes;
        }
        if result == InputMatch::SameBytes
            && self.lines.iter().any(|line| {
                files().any(|file| file.path == line.file.path && file.digest != line.file.digest)
            })
        {
            return InputMatch::Changed;
        }
        result
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunReview {
    generation: Arc<()>,
    request: Arc<RunRequest>,
    debug: bool,
    pub entries: Arc<[(ReviewedRunInput, InputMatch)]>,
    /// Why the changes accepted in an earlier session are not known: their record is still
    /// being read, or could not be read. The review is shown then even without entries.
    pub record: Option<LocalizedText>,
}

/// The first line of the record file: its kind and version.
const RECORD_HEAD: &str = "hbstudio reviewed run inputs 1";
/// The largest record file read. A file this large holds many thousands of accepted lines; a
/// larger one is not a record this version wrote and is shown as unreadable.
pub const RECORD_BYTES_MAX: u64 = 4 * 1024 * 1024;
/// The name of the record file in the app's local folder.
pub const RECORD_FILE: &str = "reviewed-run-inputs.txt";

struct Store {
    path: Arc<Path>,
    /// The first read has not answered: nothing is written before it, so a write cannot
    /// replace changes of an earlier session that are not read yet.
    reading: bool,
    writing: bool,
    /// A change happened while reading or writing: write once more after it.
    dirty: bool,
}

#[derive(Default)]
pub(crate) struct ReviewLedger {
    pending: Vec<ReviewedRunInput>,
    displayed: Option<RunReview>,
    approved: bool,
    unknown: Option<LocalizedText>,
    store: Option<Store>,
}
impl ReviewLedger {
    fn note(&mut self, change: ReviewedRunInput) -> bool {
        if change.lines.is_empty() || self.pending.contains(&change) {
            return false;
        }
        self.pending.push(change);
        self.dismiss();
        true
    }
    fn dismiss(&mut self) {
        self.displayed = None;
        self.approved = false;
    }
    fn prompt(&mut self, request: &RunRequest, debug: bool) -> Option<RunReview> {
        if let Some(review) = &self.displayed
            && review.request.as_ref() == request
            && review.debug == debug
        {
            return (!self.approved).then(|| review.clone());
        }
        self.dismiss();
        let entries: Vec<_> = self
            .pending
            .iter()
            .filter_map(|change| {
                let state = change.match_request(request);
                (state != InputMatch::NotSelected).then(|| (change.clone(), state))
            })
            .collect();
        if entries.is_empty() && self.unknown.is_none() {
            return None;
        }
        let review = RunReview {
            generation: Arc::new(()),
            request: Arc::new(request.clone()),
            debug,
            entries: entries.into(),
            record: self.unknown.clone(),
        };
        self.displayed = Some(review.clone());
        Some(review)
    }
    fn confirm(&mut self, shown: &RunReview) -> bool {
        if self.approved
            || !self
                .displayed
                .as_ref()
                .is_some_and(|current| Arc::ptr_eq(&current.generation, &shown.generation))
        {
            return false;
        }
        self.approved = true;
        true
    }
    /// Whether the ledger changed: the confirmed entries are spent.
    pub(crate) fn dispatched(&mut self, request: &RunRequest, debug: bool) -> bool {
        let mut changed = false;
        if self.approved
            && let Some(shown) = self
                .displayed
                .as_ref()
                .filter(|shown| shown.request.as_ref() == request && shown.debug == debug)
        {
            let before = self.pending.len();
            let unknown_seen = shown.record.is_some();
            self.pending
                .retain(|item| item.match_request(request) == InputMatch::NotSelected);
            changed = before != self.pending.len();
            // The person ran with the earlier record unknown and saw that it was.
            if unknown_seen && self.unknown.take().is_some() {
                changed = true;
            }
        }
        self.dismiss();
        changed
    }
    /// The first read answered. Changes noted meanwhile stay; the read ones come first.
    fn loaded(&mut self, read: Result<Record, LocalizedText>) {
        let path = self
            .store
            .as_ref()
            .map_or_else(String::new, |s| s.path.display().to_string());
        if let Some(store) = &mut self.store {
            store.reading = false;
        }
        match read {
            Ok(record) => {
                let mut pending = record.entries;
                for change in self.pending.drain(..) {
                    if !pending.contains(&change) {
                        pending.push(change);
                    }
                }
                self.pending = pending;
                self.unknown = record.unknown;
            }
            Err(reason) => {
                self.unknown = Some(LocalizedText::render(|lang| {
                    hbs_schema::human_format!(
                        lang,
                        "Record of accepted changes unreadable · {path} · {}",
                        "수락한 변경 기록을 읽지 못함 · {path} · {}",
                        reason.text(lang)
                    )
                }));
            }
        }
        self.dismiss();
    }
    fn encode(&self) -> Result<Vec<u8>, LocalizedText> {
        let mut out = String::from(RECORD_HEAD);
        out.push('\n');
        if let Some(unknown) = &self.unknown {
            out.push_str(&format!(
                "unknown\t{}\t{}\n",
                escape(&unknown.english),
                escape(&unknown.korean)
            ));
        }
        let path = |path: &Path| {
            path.to_str().map(escape).ok_or_else(|| {
                hbs_schema::human_text!(
                    "Path is not Unicode · {}",
                    "유니코드가 아닌 경로 · {}",
                    path.display()
                )
            })
        };
        for change in &self.pending {
            out.push_str(&format!(
                "input\t{}\t{}\n",
                change.file.digest.hex(),
                path(&change.file.path)?
            ));
            for line in change.lines.iter() {
                out.push_str(&format!(
                    "line\t{}\t{}\t{}\t{}\t{}\n",
                    line.line,
                    match line.impact {
                        RunImpact::Energize => "energize",
                        RunImpact::IncreasedSetpoint => "setpoint",
                    },
                    line.file.digest.hex(),
                    path(&line.file.path)?,
                    escape(&line.text)
                ));
            }
        }
        Ok(out.into_bytes())
    }
}

/// What a record file holds.
#[derive(Debug, Default, PartialEq, Eq)]
struct Record {
    entries: Vec<ReviewedRunInput>,
    unknown: Option<LocalizedText>,
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out
}
fn unescape(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match chars.next()? {
            '\\' => '\\',
            't' => '\t',
            'n' => '\n',
            'r' => '\r',
            _ => return None,
        });
    }
    Some(out)
}
fn decode(bytes: &[u8]) -> Result<Record, LocalizedText> {
    let text = std::str::from_utf8(bytes).map_err(|e| {
        hbs_schema::human_text!(
            "Invalid UTF-8 at byte {}",
            "{}바이트에서 잘못된 UTF-8",
            e.valid_up_to()
        )
    })?;
    let Some(body) = text
        .strip_prefix(RECORD_HEAD)
        .and_then(|t| t.strip_prefix('\n'))
    else {
        return Err(hbs_schema::human_text!(
            "Not a record of accepted changes of this version",
            "이 버전의 수락한 변경 기록이 아님"
        ));
    };
    let mut record = Record::default();
    for (index, line) in body.split_terminator('\n').enumerate() {
        let number = index + 2;
        let bad = || hbs_schema::human_text!("Line {number} unreadable", "{number}행을 읽지 못함");
        let fields: Vec<_> = line.split('\t').collect();
        let file = |hex: &str, path: &str| -> Result<RunInputFile, LocalizedText> {
            Ok(RunInputFile {
                path: Path::new(&unescape(path).ok_or_else(bad)?).into(),
                digest: Digest::new(&format!("sha256:{hex}")).ok_or_else(bad)?,
            })
        };
        match fields.as_slice() {
            ["unknown", english, korean] if record.unknown.is_none() => {
                record.unknown = Some(LocalizedText {
                    english: unescape(english).ok_or_else(bad)?,
                    korean: unescape(korean).ok_or_else(bad)?,
                });
            }
            ["input", hex, path] => record.entries.push(ReviewedRunInput {
                file: file(hex, path)?,
                lines: Arc::from([]),
            }),
            ["line", n, impact, hex, path, text] => {
                let line = ReviewedLine {
                    file: file(hex, path)?,
                    line: n.parse().map_err(|_| bad())?,
                    text: unescape(text).ok_or_else(bad)?.into(),
                    impact: match *impact {
                        "energize" => RunImpact::Energize,
                        "setpoint" => RunImpact::IncreasedSetpoint,
                        _ => return Err(bad()),
                    },
                };
                let entry = record.entries.last_mut().ok_or_else(bad)?;
                let mut lines = entry.lines.to_vec();
                lines.push(line);
                entry.lines = lines.into();
            }
            _ => return Err(bad()),
        }
    }
    if record.entries.iter().any(|e| e.lines.is_empty()) {
        return Err(hbs_schema::human_text!(
            "An accepted input without lines",
            "줄이 없는 수락한 입력"
        ));
    }
    Ok(record)
}
/// Reads the record: no file is an empty record.
fn read_record(path: &Path) -> Result<Record, LocalizedText> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Record::default());
        }
        Err(error) => return Err(system_text(&error)),
    };
    let mut bytes = Vec::new();
    file.take(RECORD_BYTES_MAX + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| system_text(&e))?;
    if bytes.len() as u64 > RECORD_BYTES_MAX {
        return Err(hbs_schema::human_text!(
            "Larger than {RECORD_BYTES_MAX} bytes",
            "{RECORD_BYTES_MAX}바이트보다 큼"
        ));
    }
    decode(&bytes)
}
/// Writes the record beside itself and moves it into place, so a reader never sees half a
/// record.
fn write_record(path: &Path, bytes: &[u8]) -> Result<(), LocalizedText> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".new");
    let temporary = std::path::PathBuf::from(temporary);
    let written = (|| {
        use std::io::Write;
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temporary, path)
    })();
    written.map_err(|error| system_text(&error))
}
/// The system's text of a failed read or write after the OS raw marker (`ux.md` 1 and 13.1); a
/// failure without an operating system error code is not the system's, and no standard-library
/// English stands in for it: its place is `No system text`.
fn system_text(error: &std::io::Error) -> LocalizedText {
    match error.raw_os_error() {
        Some(_) => LocalizedText::raw_marked(
            hbs_schema::language::RawSource::Os,
            error.to_string().trim(),
        ),
        None => hbs_schema::human_text!("No system text", "시스템의 글 없음"),
    }
}
fn not_saved(path: &Path, cause: &LocalizedText) -> LocalizedText {
    LocalizedText::render(|lang| {
        hbs_schema::human_format!(
            lang,
            "Record of accepted changes not saved · {} · {} · the next session may not show these lines",
            "수락한 변경 기록을 저장하지 못함 · {} · {} · 다음 세션에서 이 줄들을 보이지 못할 수 있음",
            path.display(),
            cause.text(lang)
        )
    })
}

impl crate::Runs {
    pub fn note_reviewed(&mut self, change: ReviewedRunInput, cx: &mut gpui::Context<Self>) {
        if self.reviewed.note(change) {
            self.save_reviews(cx);
        }
        self.changed(cx);
    }
    pub fn run_review(&mut self, request: &RunRequest, debug: bool) -> Option<RunReview> {
        self.reviewed.prompt(request, debug)
    }
    pub fn confirm_review(&mut self, shown: &RunReview) -> bool {
        self.reviewed.confirm(shown)
    }
    pub fn cancel_review(&mut self) {
        self.reviewed.dismiss();
    }
    /// Keeps the accepted changes in `file` (in the app's local folder, [`RECORD_FILE`]): reads
    /// it off the foreground now and writes it after every change. Until the read answers, a
    /// run shows the review with "reading". A second call changes nothing: one model has one
    /// record.
    pub fn keep_reviews_in(&mut self, file: Arc<Path>, cx: &mut gpui::Context<Self>) {
        use gpui::AppContext;
        if self.reviewed.store.is_some() {
            return;
        }
        self.reviewed.store = Some(Store {
            path: file.clone(),
            reading: true,
            writing: false,
            dirty: false,
        });
        self.reviewed.unknown = Some(hbs_schema::human_text!(
            "Reading the record of accepted changes · {}",
            "수락한 변경 기록을 읽는 중 · {}",
            file.display()
        ));
        self.reviewed.dismiss();
        let work = cx.background_spawn(async move { read_record(&file) });
        cx.spawn(async move |this, cx| {
            let read = work.await;
            let _ = this.update(cx, |s, cx| {
                s.reviewed.loaded(read);
                if s.reviewed.store.as_ref().is_some_and(|store| store.dirty) {
                    s.save_reviews(cx);
                }
                s.changed(cx);
            });
        })
        .detach();
    }
    /// Writes the ledger when it has a record file. A failed write is announced: the next
    /// session would not show these lines.
    pub(crate) fn save_reviews(&mut self, cx: &mut gpui::Context<Self>) {
        use gpui::AppContext;
        let Some(store) = &mut self.reviewed.store else {
            return;
        };
        if store.reading || store.writing {
            store.dirty = true;
            return;
        }
        store.dirty = false;
        let path = store.path.clone();
        let bytes = match self.reviewed.encode() {
            Ok(bytes) => bytes,
            Err(cause) => {
                cx.emit(crate::RunsEvent::ReviewRecordFailed {
                    detail: not_saved(&path, &cause),
                });
                return;
            }
        };
        if let Some(store) = &mut self.reviewed.store {
            store.writing = true;
        }
        let work = cx.background_spawn(async move {
            write_record(&path, &bytes).map_err(|e| not_saved(&path, &e))
        });
        cx.spawn(async move |this, cx| {
            let written = work.await;
            let _ = this.update(cx, |s, cx| {
                if let Some(store) = &mut s.reviewed.store {
                    store.writing = false;
                }
                if let Err(detail) = written {
                    cx.emit(crate::RunsEvent::ReviewRecordFailed { detail });
                }
                if s.reviewed.store.as_ref().is_some_and(|store| store.dirty) {
                    s.save_reviews(cx);
                }
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RunScope, RunTarget};
    use hbs_schema::Digest;
    use std::path::Path;

    fn file(path: &str, digit: char) -> RunInputFile {
        RunInputFile {
            path: Path::new(path).into(),
            digest: Digest::new(&format!("sha256:{}", digit.to_string().repeat(64))).unwrap(),
        }
    }
    fn change(file: RunInputFile) -> ReviewedRunInput {
        ReviewedRunInput {
            lines: Arc::from([ReviewedLine {
                file: file.clone(),
                line: NonZeroU32::new(4).unwrap(),
                text: "    supply.enable".into(),
                impact: RunImpact::Energize,
            }]),
            file,
        }
    }
    #[test]
    fn a_prompt_cannot_be_replayed_after_cancellation_different_inputs_or_a_different_mode() {
        let script = file("example.hbt", 'a');
        let ancestor = file("parent.dut.toml", 'b');
        let group = file("shared.hbg", 'c');
        let mut ledger = ReviewLedger::default();
        ledger.note(change(ancestor.clone()));
        ledger.note(change(group.clone()));
        let mut request = RunRequest {
            file: script,
            inputs: Arc::from([group.clone()]),
            profile_chain: Arc::from([ancestor.clone()]),
            scope: RunScope::File,
            target: RunTarget::Simulated,
            input_digest: group.digest.clone(),
            out: Path::new("example/records").into(),
        };
        let old = ledger.prompt(&request, false).unwrap();
        assert_eq!(old.entries.len(), 2);
        assert!(old.entries.iter().all(|(_, m)| *m == InputMatch::SameBytes));
        ledger.dismiss();
        assert!(!ledger.confirm(&old));
        let second = ledger.prompt(&request, false).unwrap();
        assert!(!ledger.confirm(&old));
        assert!(ledger.confirm(&second));
        assert!(!ledger.confirm(&second));
        assert!(ledger.prompt(&request, false).is_none());
        let debug = ledger.prompt(&request, true).unwrap();
        assert!(!ledger.confirm(&second));
        request.profile_chain = Arc::from([]);
        request.inputs = Arc::from([file("shared.hbg", 'd')]);
        let changed = ledger.prompt(&request, true).unwrap();
        assert!(!ledger.confirm(&debug));
        assert_eq!(&*changed.entries, &[(change(group), InputMatch::Changed)]);
        assert!(ledger.confirm(&changed));
        assert!(ledger.dispatched(&request, true));
        assert!(ledger.prompt(&request, true).is_none());
        assert!(!ledger.confirm(&changed));
        request.profile_chain = Arc::from([ancestor]);
        assert_eq!(ledger.prompt(&request, true).unwrap().entries.len(), 1);
    }
    #[test]
    fn a_profile_change_is_reviewed_with_the_test_line_and_changes_when_that_test_does() {
        // The accepted document is the profile; the listed line is the test's (FR-ALL-04).
        let script = file("example.hbt", 'a');
        let profile = file("ecu.dut.toml", 'b');
        let reviewed = ReviewedRunInput {
            file: profile.clone(),
            lines: Arc::from([ReviewedLine {
                file: script.clone(),
                line: NonZeroU32::new(3).unwrap(),
                text: "  main.set dut.rail".into(),
                impact: RunImpact::IncreasedSetpoint,
            }]),
        };
        let mut request = RunRequest {
            file: script,
            inputs: Arc::from([]),
            profile_chain: Arc::from([profile]),
            scope: RunScope::File,
            target: RunTarget::Simulated,
            input_digest: file("x", 'f').digest,
            out: Path::new("example/records").into(),
        };
        assert_eq!(reviewed.match_request(&request), InputMatch::SameBytes);
        request.file = file("example.hbt", 'e');
        assert_eq!(reviewed.match_request(&request), InputMatch::Changed);
        request.profile_chain = Arc::from([file("other.dut.toml", 'b')]);
        assert_eq!(reviewed.match_request(&request), InputMatch::NotSelected);
    }
    #[test]
    fn an_unknown_earlier_record_is_reviewed_once_and_then_spent() {
        let request = RunRequest {
            file: file("example.hbt", 'a'),
            inputs: Arc::from([]),
            profile_chain: Arc::from([]),
            scope: RunScope::File,
            target: RunTarget::Simulated,
            input_digest: file("x", 'f').digest,
            out: Path::new("example/records").into(),
        };
        let mut ledger = ReviewLedger {
            unknown: Some("unreadable".into()),
            ..Default::default()
        };
        let shown = ledger.prompt(&request, false).unwrap();
        assert!(shown.entries.is_empty());
        assert_eq!(shown.record, Some("unreadable".into()));
        ledger.dispatched(&request, false);
        assert!(ledger.prompt(&request, false).is_some(), "not confirmed");
        let shown = ledger.prompt(&request, false).unwrap();
        assert!(ledger.confirm(&shown));
        assert!(ledger.dispatched(&request, false));
        assert!(ledger.prompt(&request, false).is_none());
    }
    #[test]
    fn the_record_keeps_every_field_and_refuses_what_this_version_did_not_write() {
        let mut ledger = ReviewLedger::default();
        let mut tricky = change(file("C:\\a b\\x.hbt", 'a'));
        Arc::make_mut(&mut tricky.lines)[0].text = "  say \"a\\tb\"\tc\r".into();
        ledger.note(tricky.clone());
        ledger.note(change(file("p.dut.toml", 'b')));
        ledger.unknown = Some(LocalizedText {
            english: "why\tnot".into(),
            korean: "왜\\".into(),
        });
        let bytes = ledger.encode().unwrap();
        let read = decode(&bytes).unwrap();
        assert_eq!(read.entries, ledger.pending);
        assert_eq!(read.unknown, ledger.unknown);
        // Hand-written records: the head, then the lines this version writes.
        let hand = format!(
            "{RECORD_HEAD}\ninput\t{a}\tx.hbt\nline\t2\tenergize\t{a}\tx.hbt\t  main.on\n",
            a = "a".repeat(64)
        );
        let read = decode(hand.as_bytes()).unwrap();
        assert_eq!(read.entries.len(), 1);
        assert_eq!(&*read.entries[0].lines[0].text, "  main.on");
        for bad in [
            "hbstudio reviewed run inputs 2\n".to_owned(),
            format!(
                "{RECORD_HEAD}\nline\t2\tenergize\t{}\tx\tt\n",
                "a".repeat(64)
            ),
            format!("{RECORD_HEAD}\ninput\t{}\tx.hbt\n", "a".repeat(64)),
            format!("{RECORD_HEAD}\ninput\tzz\tx.hbt\n"),
            format!(
                "{RECORD_HEAD}\ninput\t{a}\tx\nline\t0\tenergize\t{a}\tx\tt\n",
                a = "a".repeat(64)
            ),
            format!(
                "{RECORD_HEAD}\ninput\t{a}\tx\nline\t2\twarm\t{a}\tx\tt\n",
                a = "a".repeat(64)
            ),
            format!("{RECORD_HEAD}\nsomething\n"),
            format!("{RECORD_HEAD}\ninput\t{}\tbad\\q\n", "a".repeat(64)),
        ] {
            assert!(decode(bad.as_bytes()).is_err(), "{bad:?}");
        }
    }
}
