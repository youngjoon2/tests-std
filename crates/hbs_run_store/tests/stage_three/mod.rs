use crate::support::*;
use hbs_record::{EventBody, FoldError, RecordFold, fixtures, fold};
use hbs_run_store::{ListedRun, StoreError, fold_run, list_run_folders, read_input, read_run};
use hbs_schema::Source;
use std::fs;
use std::time::Duration;

mod references;

/// Catches dropping actual arming/identity/verification evidence during incremental storage.
#[test]
fn new_bench_metadata_and_state_facts_survive_storage_without_becoming_a_pass() {
    let root = scratch("bench-record-metadata");
    let variants = fixtures::line_variants_c();
    let EventBody::Header(header) = &variants[0].body else {
        panic!("bench header")
    };
    let mut store = created(&root, RUN, Source::Bench);
    store.append(&variants[0].body).unwrap();
    for event in &variants {
        if matches!(
            &event.body,
            EventBody::Arm(_)
                | EventBody::Pause(_)
                | EventBody::Connection(_)
                | EventBody::Ladder(_)
                | EventBody::ControlLost(hbs_record::ControlLostEvent { step: None, .. })
                | EventBody::JournalFailure(_)
        ) {
            store.append(&event.body).unwrap();
        }
    }
    store.append(&EventBody::Tail).unwrap();
    let folder = store.folder().to_path_buf();
    drop(store);
    let events = read_run(&folder).unwrap().events;
    let kinds = |body: &EventBody| {
        matches!(
            body,
            EventBody::Arm(_) | EventBody::Pause(_) | EventBody::Ladder(_)
        )
    };
    let actual: Vec<_> = events
        .iter()
        .map(|event| &event.body)
        .filter(|body| kinds(body))
        .collect();
    let hand: Vec<_> = variants
        .iter()
        .map(|event| &event.body)
        .filter(|body| kinds(body))
        .collect();
    assert_eq!(actual, hand);
    let result = fold_run(&folder).unwrap();
    assert_eq!(result.header, *header);
    assert_eq!(result.result, fold(&events).unwrap());
    assert!(result.result.tests.is_empty());
    assert!(result.result.complete);
    assert_eq!(
        hbs_record::exit_code(&result.result),
        hbs_record::ExitCode::Errored
    );
    remove(&root);
}

/// Source positions belong to real scopes. In particular the final file release follows
/// the closed setup of a file with no teardown.
#[test]
fn positioned_control_losses_round_trip_in_their_own_scopes() {
    use hbs_record::{Enter, Flow, ScopeKind};
    use hbs_schema::{ClockName, Nanos, ScopeSeg};
    let root = scratch("positioned-control-loss");
    let variants = fixtures::line_variants_c();
    for (index, file, closed, cleanup) in [
        (43, false, false, false),
        (44, false, false, false),
        (45, false, false, true),
        (46, true, false, false),
        (50, false, false, true),
        (51, true, true, true),
    ] {
        let body = &variants[index].body;
        let EventBody::ControlLost(loss) = body else {
            panic!("hand control loss")
        };
        let mut step = loss.step.clone().unwrap();
        if !file {
            step.path = vec![ScopeSeg::File, ScopeSeg::Test(1)];
            step.line = 3;
        }
        let scope = if file {
            ScopeKind::FileSetup
        } else {
            ScopeKind::Test
        };
        let mut store = created(&root.join(index.to_string()), RUN, Source::Bench);
        store.append(&variants[0].body).unwrap();
        store
            .append(&EventBody::Enter(Enter {
                scope,
                step: step.clone(),
                title: (!file).then(|| "Example".into()),
                at: Nanos(0),
                clock: ClockName::Engine,
                iter: None,
            }))
            .unwrap();
        if !closed {
            store.append(body).unwrap();
        }
        store
            .append(&EventBody::Leave(fixtures::leave(
                step,
                scope,
                Flow::RanToEnd,
                Nanos(9),
                ClockName::Engine,
            )))
            .unwrap();
        if closed {
            store.append(body).unwrap();
        }
        store.append(&EventBody::Tail).unwrap();
        let events = read_run(store.folder()).unwrap().events;
        assert!(events.iter().any(|event| &event.body == body));
        let result = fold_run(store.folder()).unwrap().result;
        assert_eq!(result.cleanup_failures.len(), usize::from(cleanup));
        if file {
            assert_eq!(result.files[0].cleanup_failed, cleanup);
            assert_eq!(result.files[0].setup_failed, !cleanup);
        } else {
            assert_eq!(result.tests[0].checks, 0);
            assert_eq!(result.tests[0].cleanup_failed, cleanup);
        }
    }
    remove(&root);
}

/// Catches collected events replacing the incremental path, wrong header units and lost EOF.
#[test]
fn frozen_records_and_torn_prefixes_fold_from_their_own_headers() {
    let root = scratch("incremental-records");
    for (index, (_, text)) in references::RECORDS.iter().enumerate() {
        let folder = root.join(index.to_string());
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join(RECORD), text).unwrap();
        let held = read_run(&folder).unwrap();
        let expected = fold(&held.events).unwrap();
        let streamed = fold_run(&folder).unwrap();
        assert_eq!(streamed.result, expected);
        let EventBody::Header(header) = &held.events[0].body else {
            panic!("header")
        };
        assert_eq!(streamed.header, *header);
        // Each next event is released before the following file line is decoded.
        let mut incremental = RecordFold::new(&held.events[0]).unwrap();
        for event in &held.events[1..] {
            incremental.push(event).unwrap();
        }
        assert_eq!(incremental.finish().unwrap(), expected);
        // Even a complete tail followed by torn bytes is not a completed file.
        let mut bytes = text.as_bytes().to_vec();
        bytes.extend_from_slice(b"\xfftorn");
        fs::write(folder.join(RECORD), bytes).unwrap();
        assert_eq!(
            fold_run(&folder),
            Err(StoreError::MissingLf {
                number: held.events.len() as u64 + 1,
                raw: b"\xfftorn".to_vec()
            })
        );
    }
    remove(&root);
}

/// Catches accepting a malformed complete line, skipping unknown fields or fabricating a header.
#[test]
fn streaming_read_reports_the_first_bad_line_without_partial_success() {
    let root = scratch("incremental-invalid");
    let path = root.join(RECORD);
    let header = fixtures::TEXT_RUN_PASS.lines().next().unwrap();
    let cases = include_str!("../../../../fixtures/s3/runs/storage-errors.lines");
    assert_eq!(cases.lines().next(), Some("hbs-lines 1 record"));
    let unordered = cases.lines().nth(2).unwrap();
    let unknown = cases.lines().nth(3).unwrap();
    for (bytes, expected) in [
        (
            Vec::new(),
            StoreError::Fold {
                error: FoldError::NoHeader,
            },
        ),
        (
            b"torn".to_vec(),
            StoreError::MissingLf {
                number: 1,
                raw: b"torn".to_vec(),
            },
        ),
        (
            format!("{header}\nnot json\n").into_bytes(),
            StoreError::Line {
                number: 2,
                error: hbs_wire::WireError::NotObject,
            },
        ),
        (
            format!("{header}\n{unordered}\n").into_bytes(),
            StoreError::Fold {
                error: FoldError::OutOfOrder { n: 7 },
            },
        ),
        (
            format!("{header}\n{unknown}\n").into_bytes(),
            StoreError::UnknownFields {
                number: 2,
                fields: vec!["extra".into()],
            },
        ),
    ] {
        fs::write(&path, bytes).unwrap();
        assert_eq!(fold_run(&root), Err(expected));
    }
    remove(&root);
}

/// Catches file-content reads during listing, nondeterministic ordering and unchecked input bytes.
#[test]
fn listing_is_sorted_metadata_and_input_reading_verifies_content() {
    let root = scratch("list-and-input");
    let first = created(&root, "00000002", Source::Simulated);
    let mut second = created(&root, "00000001", Source::Simulated);
    // No usable record is needed to list a run folder.
    let first_record = first.folder().join(RECORD);
    drop(first);
    fs::remove_file(first_record).unwrap();
    fs::write(second.folder().join("unrelated"), b"invalid").unwrap();
    let entries = runs(&root);
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.run.as_str())
            .collect::<Vec<_>>(),
        ["00000001", "00000002"]
    );
    let input = b"exact\r\n\xff";
    let digest = hbs_files::digest(input);
    let path = second.store_input(input, &digest).unwrap();
    assert_eq!(read_input(&root, &digest).unwrap(), input);
    fs::write(&path, b"changed").unwrap();
    assert_eq!(
        read_input(&root, &digest),
        Err(StoreError::DigestMismatch {
            expected: digest,
            actual: hbs_files::digest(b"changed"),
        })
    );
    // A folder that is no run is its own item after the runs; the runs stay as they were.
    fs::create_dir(root.join("invalid")).unwrap();
    assert_eq!(
        list_run_folders(&root).unwrap(),
        entries
            .into_iter()
            .map(ListedRun::Run)
            .chain([ListedRun::Unreadable {
                folder: root.join("invalid"),
                error: StoreError::InvalidName {
                    name: "invalid".into()
                },
            }])
            .collect::<Vec<_>>()
    );
    drop(second);
    remove(&root);
}

/// Catches direct writes to the final digest path exposing incomplete bytes to another process.
#[test]
fn two_processes_publish_the_same_input_once_without_false_exists() {
    const CASE: &str =
        "stage_three::two_processes_publish_the_same_input_once_without_false_exists";
    const CHILD: &str = "hbs input writer ";
    if let Some(id) = std::env::args().find_map(|arg| arg.strip_prefix(CHILD).map(str::to_owned)) {
        let root = std::env::current_dir().unwrap();
        let mut store = created(&root, &id, Source::Simulated);
        let bytes = vec![0x5a; 32 * 1024 * 1024];
        let digest = hbs_files::digest(&bytes);
        let path = store.store_input(&bytes, &digest).unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);
        return;
    }
    let limits = hbs_testkit::Limits {
        case: Duration::from_secs(30),
        reap: Duration::from_secs(10),
    };
    if hbs_testkit::supervise(CASE, limits) == hbs_testkit::Role::Supervisor {
        return;
    }
    let root = scratch("input-publication");
    let program = std::env::current_exe().unwrap();
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let threads: Vec<_> = ["00000001", "00000002"]
        .into_iter()
        .map(|id| {
            let root = root.clone();
            let program = program.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                hbs_testkit::run_bounded(
                    &program,
                    &[
                        "--exact".into(),
                        CASE.into(),
                        "--nocapture".into(),
                        "--skip".into(),
                        format!("{CHILD}{id}").into(),
                    ],
                    &root,
                    b"",
                    limits,
                )
            })
        })
        .collect();
    for thread in threads {
        let result = thread.join().unwrap();
        assert_eq!(result.exit_code, Some(0), "{result:?}");
    }
    let contents = vec![0x5a; 32 * 1024 * 1024];
    let digest = hbs_files::digest(&contents);
    assert_eq!(names(&root.join(INPUTS)), [digest.hex()]);
    assert_eq!(read_input(&root, &digest).unwrap(), contents);
    remove(&root);
}

/// FR-VER-1, FR-FNB-25 (judgment D-12): beside two runs the output root holds a copied run
/// folder, a backup folder, a run name whose id is not hexadecimal and a plain file. The
/// listing keeps both runs in their order and gives each misnamed folder as its own
/// unreadable item with its name; the plain file is no run. Before the fix the first misnamed
/// folder made the whole listing `InvalidName` and no run was listed.
#[test]
fn a_misnamed_folder_is_one_unreadable_item_and_the_other_runs_stay_listed() {
    let root = scratch("list-misnamed");
    let first = created(&root, "00000002", Source::Simulated);
    let second = created(&root, "00000001", Source::Simulated);
    let names = [
        format!(
            "{} - copy",
            first.folder().file_name().unwrap().to_str().unwrap()
        ),
        "old".to_owned(),
        "20261125T013622Z-0000000G".to_owned(),
    ];
    for name in &names {
        fs::create_dir(root.join(name)).unwrap();
    }
    fs::write(root.join("notes.txt"), b"not a run").unwrap();
    let listed = list_run_folders(&root).unwrap();
    let runs: Vec<_> = listed
        .iter()
        .filter_map(|item| match item {
            ListedRun::Run(entry) => Some(entry.run.as_str()),
            ListedRun::Unreadable { .. } => None,
        })
        .collect();
    assert_eq!(runs, ["00000001", "00000002"]);
    let mut sorted = names.clone();
    sorted.sort();
    let unreadable: Vec<_> = listed
        .iter()
        .filter_map(|item| match item {
            ListedRun::Unreadable { folder, error } => Some((folder.clone(), error.clone())),
            ListedRun::Run(_) => None,
        })
        .collect();
    assert_eq!(
        unreadable,
        sorted
            .iter()
            .map(|name| (
                root.join(name),
                StoreError::InvalidName { name: name.clone() }
            ))
            .collect::<Vec<_>>()
    );
    assert_eq!(listed.len(), 5);
    drop((first, second));
    remove(&root);
}

/// FR-FNB-7, FR-VER-12 (judgment D-11): a record whose last line was cut while it was being
/// written (no LF) folds up to its whole lines as an incomplete run and keeps the torn line's
/// number and bytes. The strict fold still refuses it, a torn first line leaves nothing to fold,
/// and a bad whole line before the end is still its own error. Before the fix the whole record
/// was `MissingLf` and none of its whole lines could be shown or exported.
#[test]
fn a_torn_last_line_folds_the_whole_lines_as_an_incomplete_run() {
    use hbs_run_store::{TornLine, fold_run_to_torn};
    let root = scratch("torn-last-line");
    let path = root.join(RECORD);
    let text = fixtures::TEXT_RUN_PASS;
    let whole: Vec<&str> = text.lines().collect();
    assert!(whole.len() > 2 && whole.last().unwrap().contains("tail"));
    // Every line but the tail, then a cut line.
    let mut bytes = String::new();
    for line in &whole[..whole.len() - 1] {
        bytes.push_str(line);
        bytes.push('\n');
    }
    let mut cut = bytes.clone().into_bytes();
    cut.extend_from_slice(b"torn\xff9");
    fs::write(&path, &cut).unwrap();
    let held: Vec<_> = read_run(&root).err().into_iter().collect();
    assert_eq!(
        held,
        [StoreError::MissingLf {
            number: whole.len() as u64,
            raw: b"torn\xff9".to_vec()
        }]
    );
    let folded = fold_run_to_torn(&root, |_| {}).unwrap();
    assert_eq!(
        folded.torn,
        Some(TornLine {
            number: whole.len() as u64,
            raw: b"torn\xff9".to_vec()
        })
    );
    assert!(!folded.result.complete);
    fs::write(&path, bytes.as_bytes()).unwrap();
    let untorn = fold_run(&root).unwrap();
    assert_eq!(folded.result, untorn.result);
    assert_eq!(folded.header, untorn.header);
    fs::write(&path, &cut).unwrap();
    assert_eq!(
        fold_run(&root),
        Err(StoreError::MissingLf {
            number: whole.len() as u64,
            raw: b"torn\xff9".to_vec()
        })
    );
    fs::write(&path, b"torn\xff0").unwrap();
    assert_eq!(
        fold_run_to_torn(&root, |_| {}),
        Err(StoreError::MissingLf {
            number: 1,
            raw: b"torn\xff0".to_vec()
        })
    );
    fs::write(&path, format!("{}\nnot json\ntorn", whole[0])).unwrap();
    assert_eq!(
        fold_run_to_torn(&root, |_| {}),
        Err(StoreError::Line {
            number: 2,
            error: hbs_wire::WireError::NotObject,
        })
    );
    remove(&root);
}
