//! FX-MRG2 (GEN-R-18): the project of a record folder, and the file a header path names on this
//! PC. A record of version 2 writes an input under the project root as its names from that root;
//! the read gives the root from the folder the record is in, and nothing else.
use super::*;
use hbs_record::{InputKind, InputRef};
use hbs_schema::UnitTable;
use std::{ffi::OsStr, fs};

/// SHA-256 of b"abc".
fn abc() -> Digest {
    Digest::new("sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        .unwrap_or_else(|| panic!("a hand digest"))
}
/// A hand digest made of the hex digit `c`.
fn hand_digest(c: char) -> Digest {
    Digest::new(&format!("sha256:{}", c.to_string().repeat(64)))
        .unwrap_or_else(|| panic!("a hand digest of {c}"))
}
fn pair_header() -> (hbs_record::Event, hbs_record::Header) {
    let first = hbs_record::fixtures::events_pair().remove(0);
    let EventBody::Header(header) = first.body.clone() else {
        panic!("pair header")
    };
    (first, header)
}
/// The record folder `folder` with a header of record version 2 alone, naming the input
/// [`abc`] at `written`, and the copy of that input in the store of the folder's place.
fn write_record(folder: &Path, written: &str) {
    fs::create_dir_all(folder).unwrap_or_else(|e| panic!("{e}"));
    let store = folder
        .parent()
        .unwrap_or_else(|| panic!("a record folder has a place"))
        .join("inputs");
    fs::create_dir_all(&store).unwrap_or_else(|e| panic!("{e}"));
    fs::write(store.join(abc().hex()), b"abc").unwrap_or_else(|e| panic!("{e}"));
    let (mut first, mut header) = pair_header();
    header.record = 2;
    header.inputs = vec![InputRef {
        kind: InputKind::Test,
        path: written.into(),
        input: abc(),
    }];
    first.body = EventBody::Header(header);
    let line = hbs_wire::record::encode_line(&first, &UnitTable::product())
        .unwrap_or_else(|e| panic!("{e:?}"));
    fs::write(folder.join("run.jsonl"), format!("{line}\n")).unwrap_or_else(|e| panic!("{e}"));
}

/// The read gives the project from the run folder place it read the record from, only when that
/// folder holds the project file, and a path from the root is then the file under it, in this
/// PC's separators. Catches the read that leaves the root unknown (the header path stays
/// `tests/first.hbt`, which names no file: the results row was `문서가 열려 있지 않음`), one that
/// takes a folder named `hbstudio.toml` or no project file for a project, and one that takes the
/// folder three above the record without looking at the names of the place.
#[test]
fn a_record_read_from_the_run_folder_place_of_a_project_has_that_project_as_its_root() {
    let root = hbs_testkit::scratch_dir("result-record-project");
    let project = root.join("project");
    let folder = project
        .join(".hbstudio")
        .join("runs")
        .join("20260101T000000Z-00000001");
    write_record(&folder, "tests/first.hbt");
    let marker = project.join("hbstudio.toml");
    fs::write(&marker, "schema = 1\n").unwrap_or_else(|e| panic!("{e}"));

    let found = record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(found.project_root(), Some(project.as_path()));
    let file = found
        .input_path(&abc())
        .unwrap_or_else(|| panic!("the record settles its input path"));
    assert_eq!(
        file.as_os_str(),
        project.join("tests").join("first.hbt").as_os_str()
    );
    assert_eq!(
        found
            .input_text(&abc())
            .unwrap_or_else(|e| panic!("{e:?}"))
            .unwrap_or_else(|| panic!("the input copy was read"))
            .as_bytes(),
        b"abc"
    );

    // A folder of that name is not the project file, and no project file is no project.
    fs::remove_file(&marker).unwrap_or_else(|e| panic!("{e}"));
    fs::create_dir(&marker).unwrap_or_else(|e| panic!("{e}"));
    let as_folder = record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    fs::remove_dir(&marker).unwrap_or_else(|e| panic!("{e}"));
    let absent = record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    for found in [as_folder, absent] {
        assert_eq!(found.project_root(), None);
        assert_eq!(
            found.input_path(&abc()).as_deref(),
            Some(Path::new("tests/first.hbt"))
        );
    }

    // The project file three folders above a record that is not in `.hbstudio\runs` makes no
    // project of the record.
    fs::write(&marker, "schema = 1\n").unwrap_or_else(|e| panic!("{e}"));
    for place in [
        project.join("records").join("runs"),
        project.join(".hbstudio").join("records"),
    ] {
        let other = place.join("20260101T000000Z-00000002");
        write_record(&other, "tests/first.hbt");
        let found = record(&other).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(found.project_root(), None, "{}", other.display());
        assert_eq!(
            found.input_path(&abc()).as_deref(),
            Some(Path::new("tests/first.hbt"))
        );
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// The header paths of one record, each with its own digest, as `input_path` gives them with a
/// project root, without one and in a version 1 record. Catches a resolution that reads every
/// relative path as from the root (a version 1 path, one with `\`, `.`, `..` or an empty name),
/// one that ignores the root, one that drops an absolute path, and one that settles a digest
/// the header writes at two paths.
#[test]
fn only_a_version_2_path_of_plain_names_is_from_the_root_and_any_other_stays_as_written() {
    let root = Path::new(r"C:\example\project");
    let absolute = r"C:\example\project\tests\absolute.hbt";
    let written = [
        (
            "tests/first.hbt",
            Some(root.join("tests").join("first.hbt")),
        ),
        ("first.hbt", Some(root.join("first.hbt"))),
        (
            "tests/x y/세 번째.hbt",
            Some(root.join("tests").join("x y").join("세 번째.hbt")),
        ),
        (absolute, None),
        (r"tests\first.hbt", None),
        ("../outside.hbt", None),
        ("./tests/first.hbt", None),
        ("tests/./first.hbt", None),
        ("tests//first.hbt", None),
        ("tests/", None),
        ("C:first.hbt", None),
        ("/tests/first.hbt", None),
    ];
    let (_, mut header) = pair_header();
    header.inputs = written
        .iter()
        .zip("0123456789ab".chars())
        .map(|((path, _), c)| InputRef {
            kind: InputKind::Test,
            path: (*path).into(),
            input: hand_digest(c),
        })
        .collect();
    let twice = hand_digest('f');
    for path in ["tests/one.hbt", "tests/two.hbt"] {
        header.inputs.push(InputRef {
            kind: InputKind::Import,
            path: path.into(),
            input: twice.clone(),
        });
    }
    let results = |version: u32, project: Option<&Path>| {
        let mut header = header.clone();
        header.record = version;
        let mut results = RunResults::new(
            Arc::new(header),
            Arc::new(hbs_record::fixtures::result_pair()),
            RecordedDetails::default(),
            Arc::from([]),
            Arc::from([]),
        );
        results.project = project.map(Arc::from);
        results
    };
    let in_project = results(2, Some(root));
    for ((path, from_root), c) in written.iter().zip("0123456789ab".chars()) {
        let expected = from_root
            .clone()
            .unwrap_or_else(|| Path::new(path).to_path_buf());
        assert_eq!(
            in_project
                .input_path(&hand_digest(c))
                .as_deref()
                .map(Path::as_os_str),
            Some(expected.as_os_str()),
            "{path}"
        );
        for other in [results(2, None), results(1, Some(root))] {
            assert_eq!(
                other
                    .input_path(&hand_digest(c))
                    .as_deref()
                    .map(Path::as_os_str),
                Some(OsStr::new(path)),
                "{path}, version {}, root {:?}",
                other.header().record,
                other.project_root()
            );
        }
    }
    assert_eq!(in_project.input_path(&twice), None);
    assert_eq!(in_project.input_path(&hand_digest('e')), None);
}

/// FX-UI3 (the reading side of FX-MRG2 request 1; FX-CLI5 writes it): a header of record version
/// 3 says on each input what its path is. `from_root` is under the project root, `as_received` is
/// the text the run was given even when it has the form of a path from the root, and an input
/// without the member keeps the rule of FX-MRG2. Two entries of one digest that say different
/// kinds settle no file. Catches a reading that ignores the member (`as_received`
/// `tests/second.hbt` joined to the root: a record and a document of another file put side by
/// side), one that takes a received absolute path for one from the root, one that drops the
/// rule of the records without the member, and one that settles a digest of two kinds.
#[test]
fn a_version_3_path_is_what_its_kind_says_and_one_without_a_kind_keeps_the_rule_before() {
    use hbs_record::PathKind::{AsReceived, FromRoot};
    let root = Path::new(r"C:\example\project");
    let absolute = r"C:\example\other\received.hbt";
    let cases = [
        (
            "tests/first.hbt",
            Some(FromRoot),
            root.join("tests").join("first.hbt"),
        ),
        (
            "tests/second.hbt",
            Some(AsReceived),
            Path::new("tests/second.hbt").to_path_buf(),
        ),
        (
            absolute,
            Some(AsReceived),
            Path::new(absolute).to_path_buf(),
        ),
        (
            "tests/third.hbt",
            None,
            root.join("tests").join("third.hbt"),
        ),
    ];
    let (_, mut header) = pair_header();
    header.record = 3;
    header.inputs = cases
        .iter()
        .zip("0123".chars())
        .map(|((path, _, _), c)| InputRef {
            kind: InputKind::Test,
            path: (*path).into(),
            input: hand_digest(c),
        })
        .collect();
    header.path_kinds = cases.iter().map(|(_, kind, _)| *kind).collect();
    let twice = hand_digest('f');
    for kind in [FromRoot, AsReceived] {
        header.inputs.push(InputRef {
            kind: InputKind::Import,
            path: "tests/lib.hbt".into(),
            input: twice.clone(),
        });
        header.path_kinds.push(Some(kind));
    }
    let results = |project: Option<&Path>| {
        let mut results = RunResults::new(
            Arc::new(header.clone()),
            Arc::new(hbs_record::fixtures::result_pair()),
            RecordedDetails::default(),
            Arc::from([]),
            Arc::from([]),
        );
        results.project = project.map(Arc::from);
        results
    };
    let in_project = results(Some(root));
    for ((path, kind, expected), c) in cases.iter().zip("0123".chars()) {
        assert_eq!(
            in_project
                .input_path(&hand_digest(c))
                .as_deref()
                .map(Path::as_os_str),
            Some(expected.as_os_str()),
            "{path} {kind:?}"
        );
    }
    assert_eq!(in_project.input_path(&twice), None);
    // Without a known root a path from the root names no file here: it stays as written.
    let alone = results(None);
    for ((path, _, _), c) in cases.iter().zip("0123".chars()) {
        assert_eq!(
            alone
                .input_path(&hand_digest(c))
                .as_deref()
                .map(Path::as_os_str),
            Some(OsStr::new(path)),
            "{path}"
        );
    }
}
