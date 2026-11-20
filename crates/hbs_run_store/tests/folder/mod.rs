//! `create_run` (`hbs_run_store.md` 3): the layout of `out`, the exclusive run folder, the
//! form of the folder name, and the folders that cannot be created.

use crate::support::{
    FOLDER, INPUTS, RECORD, RUN, STARTED, bytes, created, folder, names, out_in, remove, scratch,
    write,
};
use hbs_record::fixtures::events_nothing;
use hbs_run_store::{StoreError, create_run, read_run};
use hbs_schema::Source;

/// The slip it catches: a run folder named otherwise than `<started_utc>-<run>`, a record that
/// is not empty, an `attachments\` folder (not in stage 1), `inputs\` inside the run folder,
/// or an `out` whose missing parents are not created.
#[test]
fn a_new_run_is_an_empty_record_in_its_folder_beside_the_shared_inputs() {
    let scratch = scratch("store-layout");
    let out = out_in(&scratch);
    let store = created(&out, RUN, Source::Simulated);
    let run_folder = out.join(FOLDER);
    assert_eq!(store.folder(), run_folder.as_path());
    assert_eq!(store.run(), RUN);
    assert_eq!(names(&out), [FOLDER, INPUTS]);
    assert_eq!(names(&run_folder), [RECORD]);
    assert_eq!(bytes(&run_folder.join(RECORD)), b"");
    assert_eq!(names(&out.join(INPUTS)), Vec::<String>::new());
    let read = read_run(store.folder());
    assert_eq!(read.map(|record| record.events.len()), Ok(0));
    drop(store);
    remove(&scratch);
}

/// The slip it catches: a run that shares the input folder of an earlier run by clearing or
/// replacing it, or that cannot start because `inputs\` is already there.
#[test]
fn runs_in_one_out_share_the_input_folder_as_it_is() {
    let scratch = scratch("store-shared");
    let out = out_in(&scratch);
    let first = created(&out, RUN, Source::Simulated);
    write(&out.join(INPUTS).join("sentinel"), b"an earlier input");
    let second = created(&out, "0000abce", Source::Bench);
    assert_eq!(names(&out), [FOLDER, "20261120T093000Z-0000abce", INPUTS]);
    assert_eq!(names(&out.join(INPUTS)), ["sentinel"]);
    assert_eq!(
        bytes(&out.join(INPUTS).join("sentinel")),
        b"an earlier input"
    );
    drop((first, second));
    remove(&scratch);
}

/// The slip it catches: a store that opens, empties or writes into a run folder that is
/// already there (AR-7), instead of answering `Exists` and leaving it alone.
#[test]
fn an_existing_run_folder_is_exists_and_stays_as_it_was() {
    let scratch = scratch("store-exists");
    let out = out_in(&scratch);
    let planted = out.join(FOLDER);
    folder(&planted);
    write(&planted.join("sentinel"), b"another run's file");
    for source in [Source::Simulated, Source::Bench] {
        assert_eq!(
            create_run(&out, STARTED, RUN, source).err(),
            Some(StoreError::Exists {
                path: planted.clone()
            })
        );
    }
    assert_eq!(names(&planted), ["sentinel"]);
    assert_eq!(bytes(&planted.join("sentinel")), b"another run's file");

    // A run this store wrote is not opened again either.
    let id = "0000abce";
    let mut store = created(&out, id, Source::Simulated);
    let events = events_nothing();
    for event in &events {
        assert!(store.append(&event.body).is_ok());
    }
    let record = store.folder().join(RECORD);
    let written = bytes(&record);
    drop(store);
    assert_eq!(
        create_run(&out, STARTED, id, Source::Simulated).err(),
        Some(StoreError::Exists {
            path: out.join(format!("{STARTED}-{id}"))
        })
    );
    assert_eq!(bytes(&record), written);
    remove(&scratch);
}

/// The slip it catches: a folder name that is not checked (or checked too loosely: upper-case
/// hex, other digits than ASCII, a separator or `..` that points outside `out`), a check that
/// creates `out` before it refuses, or one that reads the calendar (the form alone is checked).
#[test]
fn a_run_folder_name_of_another_form_is_invalid_name_and_creates_nothing() {
    let scratch = scratch("store-name");
    let out = out_in(&scratch);
    let refused: [(&str, &str); 18] = [
        ("", ""),
        ("", RUN),
        (STARTED, ""),
        ("20261120T09300Z", RUN),
        ("20261120T0930000Z", RUN),
        ("20261120t093000Z", RUN),
        ("20261120T093000z", RUN),
        ("20261120 093000Z", RUN),
        ("2026-1120T093000Z", RUN),
        ("2026112xT093000Z", RUN),
        ("２0261120T093000Z", RUN),
        ("٢٠٢٦1120T093000Z", RUN),
        (STARTED, "0000ABCD"),
        (STARTED, "0000abc"),
        (STARTED, "0000abcde"),
        (STARTED, "0000abcg"),
        (STARTED, "..\\0000a"),
        (STARTED, "00/0abcd"),
    ];
    for (started_utc, run) in refused {
        for source in [Source::Simulated, Source::Bench] {
            assert_eq!(
                create_run(&out, started_utc, run, source).err(),
                Some(StoreError::InvalidName {
                    name: format!("{started_utc}-{run}")
                }),
                "{started_utc:?} {run:?}"
            );
        }
    }
    assert!(!scratch.join("기록 폴더").exists());

    // Only the form: month 99 and second 99 make a folder name.
    let store = match create_run(&out, "20269999T999999Z", "0123cdef", Source::Simulated) {
        Ok(store) => store,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(store.folder(), out.join("20269999T999999Z-0123cdef"));
    drop(store);
    remove(&scratch);
}

/// The slip it catches: a folder that could not be created reported as another error, with
/// another path, or not at all (a run that seems to start without its folder).
#[test]
fn a_folder_that_cannot_be_created_is_create_with_its_path() {
    let scratch = scratch("store-create");

    // `out` is a file.
    let out = scratch.join("파일 out");
    write(&out, b"a file, not a folder");
    match create_run(&out, STARTED, RUN, Source::Simulated) {
        Err(StoreError::Create { path, detail }) => {
            assert_eq!(path, out);
            assert!(!detail.is_empty());
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(bytes(&out), b"a file, not a folder");

    // `out\inputs` is a file: nothing of the run is created.
    let out = out_in(&scratch);
    folder(&out);
    write(&out.join(INPUTS), b"a file, not a folder");
    match create_run(&out, STARTED, RUN, Source::Simulated) {
        Err(StoreError::Create { path, detail }) => {
            assert_eq!(path, out.join(INPUTS));
            assert!(!detail.is_empty());
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(names(&out), [INPUTS]);
    remove(&scratch);
}
