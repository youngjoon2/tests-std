use futures::StreamExt;
use futures::channel::mpsc::UnboundedReceiver;
use gpui::Entity;
use gpui::{AppContext, TestAppContext};
use hbs_runs::RunResults;
use hbs_runs::{EntryState, HistoryState, Runs, RunsEvent};
use std::fs;
use std::{path::Path, sync::Arc};
#[cfg(feature = "fixtures")]
mod fx_meas2;
#[cfg(feature = "fixtures")]
mod fx_res;
#[cfg(feature = "fixtures")]
mod fx_ui2e;
#[cfg(feature = "fixtures")]
mod fx_ui3;
mod started_by;

async fn open_result(
    service: &Entity<Runs>,
    path: &Path,
    events: &mut UnboundedReceiver<RunsEvent>,
    cx: &mut TestAppContext,
) -> Result<Arc<RunResults>, hbs_runs::ResultsError> {
    service
        .update(cx, |s, cx| s.open_record(path, cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    loop {
        if let RunsEvent::Opened { folder, results } = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
        {
            assert_eq!(folder.as_ref(), path);
            return results;
        }
    }
}

async fn open(
    service: &Entity<Runs>,
    path: &Path,
    events: &mut UnboundedReceiver<RunsEvent>,
    cx: &mut TestAppContext,
) -> Arc<RunResults> {
    open_result(service, path, events, cx)
        .await
        .unwrap_or_else(|error| panic!("{error:?}"))
}

#[cfg(feature = "fixtures")]
#[gpui::test]
async fn original_results_and_file_scopes_survive_reopening(cx: &mut TestAppContext) {
    let scratch = hbs_testkit::scratch_dir("runs-open-all");
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let file = scratch.join("run.jsonl");
    for (name, expected) in hbs_runs::fixtures::REFERENCE_RESULTS {
        let (group, stem) = name
            .split_once('/')
            .unwrap_or_else(|| panic!("invalid reference group"));
        let dir = match group {
            "s1" => "fixtures/s1/runs",
            "s2" => "fixtures/s2/runs",
            "demo" => "fixtures/s2/demo/runs",
            other => panic!("{other}"),
        };
        fs::copy(repo.join(dir).join(format!("{stem}.run.jsonl")), &file)
            .unwrap_or_else(|error| panic!("{error:?}"));
        let first = open(&service, &scratch, &mut events, cx).await;
        if stem == "s3_cycle" {
            use hbs_runs::debug::{DebugCommand, RecordedLimit, RecordedPlace};
            use std::collections::HashSet;
            let mut walk = first.recorded_walk().unwrap();
            let group = walk.points().iter().position(|p| p.number == 11).unwrap();
            assert!(walk.select(group));
            assert_eq!(walk.current().unwrap().place, RecordedPlace::ScopeStart);
            let mut over = walk.clone();
            let mut again = walk.clone();
            assert_eq!(
                walk.advance(DebugCommand::Pause, &HashSet::new()),
                Err(RecordedLimit::NothingRunning)
            );
            let inner = walk.advance(DebugCommand::StepIn, &HashSet::new()).unwrap();
            assert_eq!((inner.number, inner.step.as_ref().unwrap().line), (12, 8));
            let mut bp = inner.step.clone().unwrap();
            bp.path
                .retain(|p| !matches!(p, hbs_schema::ScopeSeg::Iter(_)));
            let stops = HashSet::from([bp]);
            assert_eq!(
                again
                    .advance(DebugCommand::Continue, &stops)
                    .unwrap()
                    .number,
                12
            );
            assert!(
                again
                    .advance(DebugCommand::Continue, &stops)
                    .unwrap()
                    .step
                    .as_ref()
                    .unwrap()
                    .path
                    .contains(&hbs_schema::ScopeSeg::Iter(2))
            );
            assert_eq!(
                walk.advance(DebugCommand::StepOut, &HashSet::new())
                    .unwrap()
                    .number,
                19
            );
            assert_eq!(
                over.advance(DebugCommand::StepOver, &HashSet::new())
                    .unwrap()
                    .number,
                19
            );
            assert_eq!(
                walk.advance(DebugCommand::Stop, &HashSet::new())
                    .unwrap()
                    .place,
                RecordedPlace::End
            );
            assert_eq!(
                walk.advance(DebugCommand::StepIn, &stops),
                Err(RecordedLimit::End)
            );
        }
        assert_eq!(first.result(), &expected(), "{name}");
        assert_eq!(first, open(&service, &scratch, &mut events, cx).await);
        for end in first.end_states() {
            assert!(
                first
                    .result()
                    .end_states
                    .iter()
                    .any(|e| e.role == end.channel.role
                        && e.channel == end.channel.channel
                        && e.state == end.channel.state)
            );
            assert_eq!(end.source, first.header().target);
        }
    }
    fs::write(file, hbs_runs::fixtures::INCOMPLETE_RECORD)
        .unwrap_or_else(|error| panic!("{error:?}"));
    let incomplete = open(&service, &scratch, &mut events, cx).await;
    assert!(!incomplete.result().complete);
    let mut walk = incomplete.recorded_walk().unwrap();
    assert_eq!(
        walk.advance(
            hbs_runs::debug::DebugCommand::Stop,
            &std::collections::HashSet::new()
        ),
        Err(hbs_runs::debug::RecordedLimit::Incomplete)
    );
    assert!(
        !walk
            .points()
            .iter()
            .any(|p| matches!(p.position, hbs_runs::debug::RecordedPosition::End))
    );

    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}

#[cfg(feature = "fixtures")]
#[gpui::test]
async fn malformed_and_mismatched_attachment_rows_keep_original_bytes(cx: &mut TestAppContext) {
    let scratch = hbs_testkit::scratch_dir("runs-attach-original");
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    fs::write(
        scratch.join("run.jsonl"),
        hbs_record::fixtures::TEXT_RUN_S3_CYCLE,
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    fs::create_dir(scratch.join("attachments")).unwrap_or_else(|error| panic!("{error:?}"));
    let mut bytes = hbs_runs::fixtures::MISMATCH_ATTACHMENT.as_bytes().to_vec();
    bytes.extend_from_slice(b"\xff\r\n");
    bytes.resize(bytes.len() + hbs_record::MAX_RECORD_LINE_BYTES, b'A');
    fs::write(scratch.join("attachments/trace.jsonl"), &bytes)
        .unwrap_or_else(|error| panic!("{error:?}"));
    let original = open(&service, &scratch, &mut events, cx).await;
    let attachment = &original.attachments()[0];
    assert_eq!(attachment.record_line, 58);
    assert_eq!(attachment.path.as_deref(), Some("attachments/trace.jsonl"));
    assert_eq!(attachment.lines.len(), 8);
    assert_eq!(
        attachment.lines[7]
            .event
            .as_ref()
            .err()
            .unwrap_or_else(|| panic!("attachment should report missing LF"))
            .text(hbs_schema::language::Language::Korean),
        "8행 · 끝 LF 없음 · 4194304바이트"
    );
    assert_eq!(
        attachment
            .lines
            .iter()
            .flat_map(|l| l.raw.iter().copied())
            .collect::<Vec<_>>(),
        bytes
    );
    let first = attachment.lines[0]
        .event
        .as_ref()
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(first.n, 7);
    assert_eq!(first.source, hbs_schema::Source::Bench);
    assert!(attachment.lines[6].event.is_err());
    assert!(
        attachment.issues.len() >= 4,
        "count, first number, source and invalid UTF-8"
    );
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}

#[gpui::test]
async fn history_keeps_read_errors_targets_and_the_stage_that_refused_each_run(
    cx: &mut TestAppContext,
) {
    let scratch = hbs_testkit::scratch_dir("runs-history");
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    let names = [
        "20260102T000000Z-00000002",
        "20260101T000000Z-00000001",
        "20260103T000000Z-00000003",
        "20260104T000000Z-00000004",
    ];
    for (index, name) in names.iter().enumerate() {
        let folder = scratch.join(name);
        fs::create_dir(&folder).unwrap_or_else(|error| panic!("{error:?}"));
        if index == 1 {
            fs::write(
                folder.join("run.jsonl"),
                include_bytes!("../../../../fixtures/s1/runs/pass.run.jsonl"),
            )
            .unwrap();
        } else if index == 2 {
            let mut hand = include_str!("../../../../fixtures/s3/runs/variants.lines").lines();
            assert_eq!(hand.next(), Some("hbs-lines 1 record"));
            fs::write(
                folder.join("run.jsonl"),
                format!("{}\n", hand.next().unwrap()),
            )
            .unwrap();
        } else if index == 3 {
            fs::write(
                folder.join("run.jsonl"),
                include_bytes!("../../../../fixtures/s1/runs/limit_static.run.jsonl"),
            )
            .unwrap();
        }
    }
    service
        .update(cx, |s, cx| s.read_history(&scratch, cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(matches!(
        service.read_with(cx, |s, _| s.snapshot()).history,
        HistoryState::Reading
    ));
    let entries = loop {
        if let RunsEvent::Changed(snapshot) = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
        {
            match &snapshot.history {
                HistoryState::Ready(entries) => break entries.clone(),
                HistoryState::Failed { out, detail } => {
                    panic!("could not read history {}: {detail:?}", out.display())
                }
                _ => {}
            }
        }
    };
    assert_eq!(entries.len(), 4);
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.refusal)
            .collect::<Vec<_>>(),
        [None, None, None, Some(hbs_record::RefusalStage::Preflight)]
    );
    use hbs_schema::Source::{Bench, Simulated};
    assert_eq!(
        entries
            .iter()
            .map(|e| (e.target, e.source))
            .collect::<Vec<_>>(),
        [
            (Some(Simulated), Some(Simulated)),
            (None, None),
            (Some(Bench), Some(Bench)),
            (Some(Simulated), Some(Simulated))
        ]
    );
    assert_eq!(entries[0].folder.as_ref(), scratch.join(names[1]));
    assert_eq!(entries[1].folder.as_ref(), scratch.join(names[0]));
    assert_eq!(entries[2].folder.as_ref(), scratch.join(names[2]));
    assert!(
        matches!(&entries[1].state,EntryState::Unreadable(error) if error.message_in(hbs_schema::language::Language::Korean).contains(names[0]))
    );
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}

#[gpui::test]
async fn original_end_reason_and_verified_input_survive_a_damaged_input_store(
    cx: &mut TestAppContext,
) {
    let scratch = hbs_testkit::scratch_dir("runs-proof");
    let folder = scratch.join("20260101T000000Z-example");
    let inputs = scratch.join("inputs");
    fs::create_dir(&folder).unwrap_or_else(|error| panic!("{error:?}"));
    fs::create_dir(&inputs).unwrap_or_else(|error| panic!("{error:?}"));
    const SHA: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let hand_end = include_str!("unknown-channel.lines")
        .strip_prefix("hbs-lines 1 record\n")
        .unwrap_or_else(|| panic!("unknown-channel fixture version"));
    let pass = include_str!("../../../../fixtures/s1/runs/pass.run.jsonl");
    let mut source = String::new();
    for (index, line) in pass.split_inclusive('\n').enumerate() {
        if index == 30 {
            source.push_str(hand_end);
        } else {
            source.push_str(&line.replace(
                "c47131d30694374a6d38dc6961e8ca7c109812a98edfc9d8ffea00d8eed8a53e",
                SHA,
            ));
        }
    }
    fs::write(folder.join("run.jsonl"), source).unwrap_or_else(|error| panic!("{error:?}"));
    let input = inputs.join(SHA);
    fs::write(&input, b"abc").unwrap_or_else(|error| panic!("{error:?}"));
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    let result = open(&service, &folder, &mut events, cx).await;
    let end = &result.end_states()[0];
    assert_eq!(
        (end.number, end.source),
        (30, hbs_schema::Source::Simulated)
    );
    assert_eq!(
        (end.channel.role.as_str(), end.channel.channel.as_str()),
        ("main", "1")
    );
    assert_eq!(end.channel.state, hbs_record::EndState::Unknown);
    let reason = end
        .channel
        .reason
        .as_ref()
        .unwrap_or_else(|| panic!("missing recorded channel reason"));
    assert_eq!(
        (reason.kind.as_str(), reason.text.as_deref()),
        ("example_unknown", Some("unreadable example"))
    );
    let digest = hbs_schema::Digest::new(&format!("sha256:{SHA}"))
        .unwrap_or_else(|| panic!("invalid hand digest"));
    assert_eq!(
        result
            .input_text(&digest)
            .unwrap_or_else(|error| panic!("stored text read failed: {error:?}"))
            .unwrap_or_else(|| panic!("expected recorded text"))
            .as_bytes(),
        b"abc"
    );
    fs::write(input, b"altered").unwrap_or_else(|error| panic!("{error:?}"));
    let damaged = open(&service, &folder, &mut events, cx).await;
    assert!(damaged.input_text(&digest).is_err());
    assert_eq!(
        result
            .input_text(&digest)
            .unwrap_or_else(|error| panic!("stored text read failed: {error:?}"))
            .unwrap_or_else(|| panic!("expected recorded text"))
            .as_bytes(),
        b"abc"
    );
    fs::remove_dir_all(scratch).unwrap_or_else(|error| panic!("{error:?}"));
}

#[gpui::test]
async fn file_setup_keeps_its_own_lines_and_called_group_apart_from_teardown(
    cx: &mut TestAppContext,
) {
    let scratch = hbs_testkit::scratch_dir("runs-file-scope");
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    let header = include_str!("../../../../fixtures/s1/runs/pass.run.jsonl")
        .lines()
        .next()
        .unwrap_or_else(|| panic!("hand header absent"));
    fs::write(
        scratch.join("run.jsonl"),
        format!(
            "{header}\n{}",
            include_str!("file-scopes.lines")
                .strip_prefix("hbs-cases 1 file-scopes\n")
                .unwrap_or_else(|| panic!("file-scope reference version"))
        ),
    )
    .unwrap_or_else(|e| panic!("write file scopes: {e}"));
    let result = open(&service, &scratch, &mut events, cx).await;
    use hbs_runs::debug::RecordedPosition;
    use hbs_schema::{ClockName, Nanos, Source};
    let mut walk = result.recorded_walk().unwrap();
    let second = result.recorded_walk().unwrap();
    assert!(std::ptr::eq(walk.points(), second.points()));
    assert_eq!(
        (walk.source, walk.clock),
        (Source::Simulated, ClockName::Virtual)
    );
    assert_eq!(
        walk.points().iter().map(|p| p.number).collect::<Vec<_>>(),
        (1..=10).collect::<Vec<_>>()
    );
    assert!(walk.select(3));
    let verdict = walk.current().unwrap();
    assert_eq!(
        (
            verdict.step.as_ref().unwrap().line,
            verdict.time,
            verdict.clock
        ),
        (5, Some(Nanos(0)), Some(ClockName::Virtual))
    );
    let RecordedPosition::Frames(stack) = &verdict.position else {
        panic!("verdict has no frames")
    };
    assert_eq!(stack.len(), 1);
    assert_eq!(stack[0].title, "prepare");
    assert_eq!(
        stack[0].kind,
        hbs_runs::Known::Known(hbs_runs::FrameKind::Group)
    );
    let RecordedPosition::Frames(leave) = &walk.points()[4].position else {
        panic!("missing leave frame")
    };
    assert!(Arc::ptr_eq(stack, leave));
    assert!(
        matches!(&walk.points()[5].position,RecordedPosition::Frames(frames) if frames.is_empty())
    );
    assert!(walk.select(9));
    assert!(!walk.select(10));
    assert_eq!(walk.current().unwrap().position, RecordedPosition::End);
    assert_eq!(walk.current().unwrap().time, None);
    assert_eq!(second.current().unwrap().number, 1);
    assert_eq!(result.result().files.len(), 1);
    assert!(result.result().tests.is_empty());
    let file = &result.result().files[0];
    let setup = file
        .setup
        .as_ref()
        .unwrap_or_else(|| panic!("setup absent"));
    let teardown = file
        .teardown
        .as_ref()
        .unwrap_or_else(|| panic!("teardown absent"));
    assert_eq!((setup.lines.len(), setup.lines[0].step.line), (1, 3));
    assert_eq!(setup.children.len(), 1);
    assert_eq!(setup.children[0].scope, hbs_record::ScopeKind::Call);
    assert_eq!(setup.children[0].title.as_deref(), Some("prepare"));
    assert_eq!(setup.children[0].lines[0].step.line, 5);
    assert_eq!((teardown.lines.len(), teardown.lines[0].step.line), (1, 7));
    assert_eq!(
        result
            .verdicts()
            .iter()
            .map(|v| v.number)
            .collect::<Vec<_>>(),
        [2, 4, 8]
    );
    fs::write(
        scratch.join("run.jsonl"),
        include_bytes!("../../../../fixtures/s1/runs/limit_static.run.jsonl"),
    )
    .unwrap_or_else(|e| panic!("write preflight refusal: {e}"));
    let refused = open(&service, &scratch, &mut events, cx).await;
    let reason = refused
        .refusal()
        .unwrap_or_else(|| panic!("original refusal absent"));
    assert_eq!(reason.stage, hbs_record::RefusalStage::Preflight);
    assert_eq!(reason.diagnostics.len(), 1);
    assert!(refused.verdicts().is_empty());
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("remove file scopes: {e}"));
}

/// Judgment D-11: a record whose last line was cut without its LF opens as an incomplete
/// record. Its whole lines are folded (their verdicts are there) and the torn line's file,
/// number and bytes are kept, undecoded; a torn line as long as a record line may be is kept
/// whole and its Debug stays bounded. A torn first line leaves no header and is still the
/// error, and a whole line over the limit is still `LineTooLong`. Before the fix, opening it
/// was `MissingLf` and no line of the record could be shown.
#[cfg(feature = "fixtures")]
#[gpui::test]
async fn a_torn_last_line_opens_as_an_incomplete_record_with_its_whole_lines_and_the_torn_line(
    cx: &mut TestAppContext,
) {
    let dir = hbs_testkit::scratch_dir("run-torn-source");
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    let path = dir.join("run.jsonl");
    // The hand record of a passing run up to its first verdict (event 13, its 14th line), then
    // the start of its 15th line, as it was being written when the writer stopped.
    let pass = include_str!("../../../../fixtures/s1/runs/pass.run.jsonl");
    let whole: String = pass.split_inclusive('\n').take(14).collect();
    let next = pass
        .split_inclusive('\n')
        .nth(14)
        .unwrap_or_else(|| panic!("the hand record is shorter than 15 lines"));
    let torn = &next.as_bytes()[..30];
    let mut bytes = whole.into_bytes();
    bytes.extend_from_slice(torn);
    fs::write(&path, &bytes).unwrap_or_else(|e| panic!("{e}"));
    let opened = open(&service, &dir, &mut events, cx).await;
    assert!(!opened.result().complete, "a torn record has no tail");
    assert_eq!(
        opened
            .verdicts()
            .iter()
            .map(|v| v.number)
            .collect::<Vec<_>>(),
        [13],
        "the whole lines before the torn one are folded"
    );
    let line = opened
        .torn_line()
        .unwrap_or_else(|| panic!("the torn line was not kept"));
    assert_eq!(line.path.as_ref(), path.as_path());
    assert_eq!(line.number, 15);
    assert_eq!(line.raw.as_ref(), torn);
    // A torn line as long as a record line may be: kept whole, its Debug bounded.
    let prefix = hbs_runs::fixtures::INCOMPLETE_RECORD.as_bytes();
    assert!(prefix.ends_with(b"\n"));
    let number = prefix.iter().filter(|b| **b == b'\n').count() as u64 + 1;
    let raw = vec![0xff; hbs_record::MAX_RECORD_LINE_BYTES];
    let mut bytes = prefix.to_vec();
    bytes.extend_from_slice(&raw);
    fs::write(&path, &bytes).unwrap_or_else(|e| panic!("{e}"));
    let opened = open(&service, &dir, &mut events, cx).await;
    let line = opened
        .torn_line()
        .unwrap_or_else(|| panic!("the long torn line was not kept"));
    assert_eq!((line.number, line.raw.as_ref()), (number, raw.as_slice()));
    let debug = format!("{line:?}");
    assert!(debug.len() < 1024, "{} bytes of Debug", debug.len());
    assert!(debug.contains(&format!("bytes: {}", raw.len())), "{debug}");
    // The same bytes with their LF: a whole line over the limit, still refused.
    bytes.push(b'\n');
    fs::write(&path, &bytes).unwrap_or_else(|e| panic!("{e}"));
    let oversized = open_result(&service, &dir, &mut events, cx)
        .await
        .err()
        .unwrap_or_else(|| panic!("bad record was accepted"));
    assert_eq!(
        oversized,
        hbs_runs::ResultsError::LineTooLong {
            path: path.clone().into(),
            number,
            limit: 4 * 1024 * 1024
        }
    );
    // A torn first line: no header to fold, still the error with its bytes and number.
    let header = &pass.as_bytes()[..13];
    fs::write(&path, header).unwrap_or_else(|e| panic!("{e}"));
    let error = open_result(&service, &dir, &mut events, cx)
        .await
        .err()
        .unwrap_or_else(|| panic!("a record without a header was accepted"));
    assert_eq!(
        error,
        hbs_runs::ResultsError::MissingLf {
            path: path.clone().into(),
            number: 1,
            raw: Arc::from(header),
        }
    );
    assert_eq!(
        error.message_in(hbs_schema::language::Language::Korean),
        format!(
            "쓸 수 없음({} · 1행 · 끝 LF 없음 · 13바이트)",
            path.display()
        )
    );
    fs::remove_dir_all(dir).unwrap_or_else(|e| panic!("{e}"));
}

/// Judgment D-12: a folder of the record folder whose name is not a run folder's is one
/// unreadable entry with its reason, after the runs, and the other runs stay listed and
/// deletable; the odd folder itself is not offered for deletion. Before the fix the whole
/// history was `Failed` with `InvalidName` (and so was deleting a run, which listed again).
#[gpui::test]
async fn a_misnamed_folder_is_one_unreadable_entry_and_the_other_runs_stay_listed_and_deletable(
    cx: &mut TestAppContext,
) {
    use hbs_record::{EventBody, fixtures::events_pass};
    let root = hbs_testkit::scratch_dir("runs-misnamed");
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    let mut runs = Vec::new();
    for (started, run) in [
        ("20260101T000000Z", "00000001"),
        ("20260102T000000Z", "00000002"),
    ] {
        let mut writer =
            hbs_run_store::create_run(&root, started, run, hbs_schema::Source::Simulated).unwrap();
        let EventBody::Header(mut header) = events_pass().remove(0).body else {
            panic!("hand header")
        };
        header.started_utc = started.into();
        header.run = run.into();
        writer.append(&EventBody::Header(header)).unwrap();
        writer.append(&EventBody::Tail).unwrap();
        runs.push(writer.folder().to_owned());
    }
    // A backup copy and an old folder a person left there.
    let names = ["20260101T000000Z-00000001 - copy", "old"];
    let odd = names.map(|name| root.join(name));
    for folder in &odd {
        fs::create_dir(folder).unwrap();
    }
    service
        .update(cx, |s, cx| s.read_history(&root, cx))
        .unwrap();
    let entries = history_ready(&mut events).await;
    assert_eq!(
        entries
            .iter()
            .map(|e| e.folder.to_path_buf())
            .collect::<Vec<_>>(),
        [
            runs[0].clone(),
            runs[1].clone(),
            odd[0].clone(),
            odd[1].clone()
        ]
    );
    for entry in &entries[..2] {
        assert!(
            matches!(entry.state, EntryState::Recorded { complete: true, .. }),
            "{entry:?}"
        );
        assert!(entry.started_utc.is_some());
    }
    for (entry, name) in entries[2..].iter().zip(names) {
        let EntryState::Unreadable(error) = &entry.state else {
            panic!("{entry:?}")
        };
        assert_eq!(entry.started_utc, None);
        assert_eq!(
            error.message_in(hbs_schema::language::Language::Korean),
            format!(
                "쓸 수 없음({}: 실행 기록 이름 오류 · {name})",
                entry.folder.display()
            )
        );
        assert_eq!(
            error.message_in(hbs_schema::language::Language::English),
            format!(
                "Unavailable ({}: Invalid run record name · {name})",
                entry.folder.display()
            )
        );
    }
    // A run beside the odd folders is still deleted; the odd folder is refused, not deleted.
    let selected = service
        .update(cx, |s, cx| s.select_removal(&runs[0], cx))
        .unwrap()
        .await
        .unwrap_or_else(|e| panic!("{e:?}"));
    service
        .update(cx, |s, cx| s.confirm_removal(selected, cx))
        .unwrap();
    loop {
        if let RunsEvent::RemovalFinished { folder, result } = events.next().await.unwrap() {
            assert_eq!(folder.as_ref(), runs[0]);
            result.unwrap();
            break;
        }
    }
    assert!(!runs[0].exists());
    let entries = history_ready(&mut events).await;
    assert_eq!(entries.len(), 3);
    let refused = service
        .update(cx, |s, cx| s.select_removal(&odd[1], cx))
        .err()
        .unwrap_or_else(|| panic!("an odd folder was offered for deletion"));
    assert_eq!(
        refused.message_in(hbs_schema::language::Language::Korean),
        "쓸 수 없음(실행 기록으로 나열되지 않은 폴더)"
    );
    assert!(odd.iter().all(|f| f.is_dir()));
    fs::remove_dir_all(root).unwrap();
}

#[gpui::test]
async fn removal_requires_the_current_history_confirmation_and_keeps_the_neighbor(
    cx: &mut TestAppContext,
) {
    use hbs_record::{EventBody, fixtures::events_pass};
    let root = hbs_testkit::scratch_dir("selected-removal");
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    let other = cx.new(Runs::new);
    let mut hand = include_str!("../../../../fixtures/s5/control/history-removal.cases").lines();
    assert_eq!(hand.next(), Some("hbs-cases 1 history-removal"));
    let mut folders = Vec::new();
    for label in ["selected", "neighbor"] {
        let row: Vec<_> = hand.next().unwrap().split_whitespace().collect();
        assert_eq!(row.len(), 3);
        assert_eq!(row[0], label);
        let mut writer =
            hbs_run_store::create_run(&root, row[1], row[2], hbs_schema::Source::Simulated)
                .unwrap();
        let EventBody::Header(mut header) = events_pass().remove(0).body else {
            panic!("hand header")
        };
        header.started_utc = row[1].into();
        header.run = row[2].into();
        writer.append(&EventBody::Header(header)).unwrap();
        writer.append(&EventBody::Tail).unwrap();
        folders.push(writer.folder().to_owned());
    }
    let refresh = |service: &Entity<Runs>, cx: &mut TestAppContext| {
        service
            .update(cx, |s, cx| s.read_history(&root, cx))
            .unwrap()
    };
    async fn ready(events: &mut UnboundedReceiver<RunsEvent>) {
        while let Some(e) = events.next().await {
            if matches!(&e,RunsEvent::Changed(s) if matches!(s.history,HistoryState::Ready(_))) {
                return;
            }
        }
        panic!("closed before history ready");
    }
    refresh(&service, cx);
    ready(&mut events).await;
    let prepare = |cx: &mut TestAppContext| {
        service
            .update(cx, |s, cx| s.select_removal(&folders[0], cx))
            .unwrap()
    };
    let bytes = fs::read(folders[1].join("run.jsonl")).unwrap();
    assert_eq!(hand.next(), Some("cancel both-present"));
    drop(prepare(cx).await.unwrap());
    assert!(folders.iter().all(|p| p.is_dir()));
    assert_eq!(hand.next(), Some("history-reloaded old-confirm-refused"));
    let old = prepare(cx).await.unwrap();
    refresh(&service, cx);
    ready(&mut events).await;
    assert!(
        service
            .update(cx, |s, cx| s.confirm_removal(old, cx))
            .is_err()
    );
    assert_eq!(hand.next(), Some("other-model confirm-refused"));
    let wrong = prepare(cx).await.unwrap();
    assert!(
        other
            .update(cx, |s, cx| s.confirm_removal(wrong, cx))
            .is_err()
    );
    assert_eq!(
        hand.next(),
        Some("confirm selected-absent neighbor-byte-exact")
    );
    assert!(hand.next().is_none());
    let confirmed = prepare(cx).await.unwrap();
    assert_eq!(confirmed.folder(), folders[0]);
    // Resume a genuine partial cleanup with a reader still holding its last member.
    let quarantine = root.join(".hbs-removed");
    fs::create_dir(&quarantine).unwrap();
    let moved = quarantine.join(folders[0].file_name().unwrap());
    fs::rename(&folders[0], &moved).unwrap();
    let held = {
        use std::os::windows::fs::OpenOptionsExt;
        fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(moved.join("run.jsonl"))
            .unwrap()
    };
    service
        .update(cx, |s, cx| s.confirm_removal(confirmed, cx))
        .unwrap();
    loop {
        if let RunsEvent::RemovalFinished { folder, result } = events.next().await.unwrap() {
            assert_eq!(folder.as_ref(), folders[0]);
            assert!(
                result
                    .unwrap_err()
                    .message_in(hbs_schema::language::Language::Korean)
                    .contains("정리 중단")
            );
            break;
        }
    }
    ready(&mut events).await;
    let current = service.read_with(cx, |s, _| s.snapshot());
    assert!(
        matches!(&current.history,HistoryState::Ready(entries) if entries.iter().any(|e| e.folder.as_ref()==folders[0] && matches!(e.state,EntryState::Unreadable(_))))
    );
    drop(held);
    let confirmed = prepare(cx).await.unwrap();
    service
        .update(cx, |s, cx| s.confirm_removal(confirmed, cx))
        .unwrap();
    loop {
        if let RunsEvent::RemovalFinished { folder, result } = events.next().await.unwrap() {
            assert_eq!(folder.as_ref(), folders[0]);
            result.unwrap();
            break;
        }
    }
    assert!(!folders[0].exists());
    assert_eq!(fs::read(folders[1].join("run.jsonl")).unwrap(), bytes);
    ready(&mut events).await;
    fs::remove_dir_all(root).unwrap();
}

/// The refused call of a record keeps its line number, its call and the guard's rules
/// (FR-GAP-7): the results show the cause, not only the verdict.
#[gpui::test]
async fn a_refused_call_of_the_record_keeps_its_line_and_rules(cx: &mut TestAppContext) {
    let scratch = hbs_testkit::scratch_dir("runs-problems");
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    fs::write(
        scratch.join("run.jsonl"),
        include_bytes!("../../../../fixtures/s1/runs/foreign_setpoint.run.jsonl"),
    )
    .unwrap();
    let results = open(&service, &scratch, &mut events, cx).await;
    let refused = results
        .problems()
        .iter()
        .find_map(|p| match p {
            hbs_runs::RecordedProblem::Refused {
                number, refusal, ..
            } => Some((*number, refusal.clone())),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the refused call was dropped: {:?}", results.problems()));
    assert_eq!(refused.0, 4);
    let hbs_record::RefusalError::LimitRefused(rules) = refused.1 else {
        panic!("{:?}", refused.1)
    };
    assert_eq!(
        rules.iter().map(|r| r.rule()).collect::<Vec<_>>(),
        [
            hbs_record::LimitRule::AboveMax,
            hbs_record::LimitRule::AboveMax
        ]
    );
    assert_eq!(results.problems()[0].step().line, 4);
    fs::remove_dir_all(scratch).unwrap();
}

/// A project that never ran has no record folder: its history is empty, not an error
/// (FR-FNB-8). Each read record keeps its header for the history row (FR-UXB-9).
#[gpui::test]
async fn a_missing_record_folder_is_an_empty_history_and_rows_keep_their_header(
    cx: &mut TestAppContext,
) {
    let scratch = hbs_testkit::scratch_dir("runs-history-fx");
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    let never_ran = scratch.join(".hbstudio").join("runs");
    service
        .update(cx, |s, cx| s.read_history(&never_ran, cx))
        .unwrap();
    assert!(history_ready(&mut events).await.is_empty());
    let folder = scratch.join("records").join("20260101T000000Z-00000001");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("run.jsonl"),
        include_bytes!("../../../../fixtures/s1/runs/foreign_setpoint.run.jsonl"),
    )
    .unwrap();
    service
        .update(cx, |s, cx| s.read_history(&scratch.join("records"), cx))
        .unwrap();
    let entries = history_ready(&mut events).await;
    assert_eq!(entries.len(), 1);
    let header = entries[0]
        .header
        .as_ref()
        .unwrap_or_else(|| panic!("the history row lost its header"));
    assert_eq!(header.dut.name.as_str(), "board_a_foreign");
    assert!(header.selection.is_empty());
    fs::remove_dir_all(scratch).unwrap();
}
async fn history_ready(events: &mut UnboundedReceiver<RunsEvent>) -> Arc<[hbs_runs::RunEntry]> {
    loop {
        if let RunsEvent::Changed(snapshot) = events
            .next()
            .await
            .unwrap_or_else(|| panic!("model event stream closed"))
        {
            match &snapshot.history {
                HistoryState::Ready(entries) => break entries.clone(),
                HistoryState::Failed { out, detail } => {
                    panic!("history of {} failed: {detail:?}", out.display())
                }
                _ => {}
            }
        }
    }
}

/// Package AIC-F: `Runs::read_record` reads and folds a record as `open_record` does and answers
/// its caller only: the results of the same folder are equal, and the read emits no event (no
/// `RunsEvent::Opened` a view that waits for an opened record would take). Catches a read that
/// folds otherwise, and one that also emits `Opened`.
#[gpui::test]
async fn a_record_read_for_its_caller_is_the_opened_one_and_emits_nothing(cx: &mut TestAppContext) {
    let scratch = hbs_testkit::scratch_dir("runs-read-record");
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::copy(
        repo.join("fixtures/s1/runs/fail_current.run.jsonl"),
        scratch.join("run.jsonl"),
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    let read = service.update(cx, |s, cx| s.read_record(&scratch, cx));
    let read = read.await;
    cx.run_until_parked();
    assert!(
        futures::FutureExt::now_or_never(events.next()).is_none(),
        "no event for a read"
    );
    let opened = open_result(&service, &scratch, &mut events, cx).await;
    match (read, opened) {
        (Ok(read), Ok(opened)) => {
            assert_eq!(read.header(), opened.header());
            assert_eq!(read.result(), opened.result());
        }
        (read, opened) => panic!("{:?} {:?}", read.err(), opened.err()),
    }
    let _ = fs::remove_dir_all(&scratch);
}
