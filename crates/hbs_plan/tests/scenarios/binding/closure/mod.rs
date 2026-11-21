//! The import closure (description document, section 7) with a scripted reader: files read
//! once each in the order of their import lines, a cycle as files that point at each other, the
//! bound `MAX_CLOSURE_FILES` and where it cut, and every answer of the reader as its import
//! target; and the plan of a closure with the findings of its import lines.

use std::cell::RefCell;

use hbs_plan::{ImportSource, ImportTarget, MAX_CLOSURE_FILES, RootFile, close_imports};
use hbs_schema::fixtures::digest;

use super::support::{Declarations, FileOf, at, binding_of, named, written};

/// A reader that answers from a table of `(path as written, answer)` and logs every call.
struct Scripted {
    table: Vec<(&'static str, ImportSource)>,
    calls: RefCell<Vec<(String, String)>>,
}

impl Scripted {
    fn new(table: Vec<(&'static str, ImportSource)>) -> Scripted {
        Scripted {
            table,
            calls: RefCell::new(Vec::new()),
        }
    }

    fn read(&self, importing: &str, written: &str) -> ImportSource {
        self.calls
            .borrow_mut()
            .push((importing.to_owned(), written.to_owned()));
        self.table
            .iter()
            .find(|(path, _)| *path == written)
            .map_or(ImportSource::Missing, |(_, answer)| answer.clone())
    }
}

fn file_source(path: &str, text: &str, mark: char) -> ImportSource {
    ImportSource::File {
        path: path.to_owned(),
        bytes: text.as_bytes().to_vec(),
        digest: digest(mark),
    }
}

fn root(file: &FileOf) -> RootFile<'_> {
    RootFile {
        path: "tests/root.hbt",
        document: &file.document,
        script: &file.script,
        digest: &file.digest,
    }
}

#[test]
fn files_that_import_each_other_point_at_each_other_and_are_read_once() {
    let first = written(
        "import 'a.hbt'\nimport 'b.hbt'\nuses supply main\ntest T\n  call ping psu=main\n",
        'e',
    );
    let reader = Scripted::new(vec![
        (
            "a.hbt",
            file_source(
                "tests/a.hbt",
                "import 'b.hbt'\nimport 'root.hbt'\ngroup ping\n  param psu supply\n  psu.off\n",
                'a',
            ),
        ),
        (
            "b.hbt",
            file_source(
                "tests/b.hbt",
                "group pong\n  param psu supply\n  psu.off\n",
                'b',
            ),
        ),
        ("root.hbt", file_source("tests/root.hbt", "", 'e')),
    ]);
    let mut read = |importing: &str, path: &str| reader.read(importing, path);
    let closure = close_imports(root(&first), &mut read);
    assert_eq!(
        closure.paths(),
        ["tests/root.hbt", "tests/a.hbt", "tests/b.hbt"]
    );
    let imports: Vec<Vec<ImportTarget>> = closure
        .files()
        .iter()
        .map(|file| {
            file.imports
                .iter()
                .map(|(_, target)| target.clone())
                .collect()
        })
        .collect();
    assert_eq!(
        imports,
        [
            vec![ImportTarget::File(1), ImportTarget::File(2)],
            vec![ImportTarget::File(2), ImportTarget::File(0)],
            Vec::new(),
        ]
    );
    // The reader is asked once per import line, with the importing file's path.
    assert_eq!(
        reader.calls.borrow().as_slice(),
        [
            ("tests/root.hbt".to_owned(), "a.hbt".to_owned()),
            ("tests/root.hbt".to_owned(), "b.hbt".to_owned()),
            ("tests/a.hbt".to_owned(), "b.hbt".to_owned()),
            ("tests/a.hbt".to_owned(), "root.hbt".to_owned()),
        ]
    );
    assert_eq!(closure.limit(), None);
    // The plan of the closure: the cycle on its two lines, the group of the import expanded.
    let files = closure.files();
    let plan = Declarations::ecu_a().build(&files, &[]);
    assert_eq!(
        binding_of(&plan, &first.document),
        [at(1, "'a.hbt'", "import-cycle")]
    );
    let foreign: Vec<_> = plan.foreign_diagnostics().to_vec();
    assert_eq!(foreign.len(), 1);
    assert_eq!(foreign[0].0, 1);
    assert_eq!(
        named(files[1].document, &[foreign[0].1.clone()]),
        [at(2, "'root.hbt'", "import-cycle")]
    );
    // Equal saved files give equal closures (CHK-5).
    let again = Scripted::new(reader.table.clone());
    let mut read_again = |importing: &str, path: &str| again.read(importing, path);
    let second = close_imports(root(&first), &mut read_again);
    assert_eq!(second.paths(), closure.paths());
    let digests: Vec<_> = second
        .files()
        .iter()
        .map(|file| file.digest.clone())
        .collect();
    let first_digests: Vec<_> = files.iter().map(|file| file.digest.clone()).collect();
    assert_eq!(digests, first_digests);
}

#[test]
fn every_answer_of_the_reader_is_its_import_target() {
    let first = written(
        "import 'gone.hbt'\nimport 'Case.hbt'\nimport 'bytes.hbt'\nimport 'C:/x.hbt'\nimport 'locked.hbt'\nimport 'binary.hbt'\nuses supply main\ntest T\n  main.off\n",
        'e',
    );
    let reader = Scripted::new(vec![
        (
            "Case.hbt",
            ImportSource::CaseMismatch {
                on_disk: "case.hbt".to_owned(),
            },
        ),
        ("bytes.hbt", ImportSource::NotText),
        (
            "C:/x.hbt",
            ImportSource::PathForm {
                text: "C:/x.hbt".to_owned(),
            },
        ),
        (
            "locked.hbt",
            ImportSource::Unreadable {
                detail: "denied".to_owned(),
            },
        ),
        (
            "binary.hbt",
            ImportSource::File {
                path: "tests/binary.hbt".to_owned(),
                bytes: vec![0xFF, 0xFE],
                digest: digest('7'),
            },
        ),
    ]);
    let mut read = |importing: &str, path: &str| reader.read(importing, path);
    let closure = close_imports(root(&first), &mut read);
    let targets: Vec<ImportTarget> = closure.files()[0]
        .imports
        .iter()
        .map(|(_, target)| target.clone())
        .collect();
    assert_eq!(
        targets,
        [
            ImportTarget::Missing,
            ImportTarget::CaseMismatch {
                on_disk: "case.hbt".to_owned()
            },
            ImportTarget::NotText,
            ImportTarget::PathForm {
                text: "C:/x.hbt".to_owned()
            },
            ImportTarget::Unreadable {
                detail: "denied".to_owned()
            },
            // Bytes that are not UTF-8.
            ImportTarget::NotText,
        ]
    );
    assert_eq!(closure.files().len(), 1);
    let plan = Declarations::ecu_a().build(&closure.files(), &[]);
    assert_eq!(
        binding_of(&plan, &first.document),
        [
            at(1, "'gone.hbt'", "import-missing"),
            at(2, "'Case.hbt'", "import-case"),
            at(3, "'bytes.hbt'", "import-missing"),
            at(4, "'C:/x.hbt'", "import-path"),
            at(5, "'locked.hbt'", "import-unreadable"),
            at(6, "'binary.hbt'", "import-missing"),
        ]
    );
}

#[test]
fn a_closure_holds_at_most_max_closure_files_and_says_where_it_was_cut() {
    // Each file imports the next: `f1.hbt`, `f2.hbt`, … without end.
    let first = written(
        "import 'f1.hbt'\nuses supply main\ntest T\n  main.on\n",
        'e',
    );
    let calls = RefCell::new(0usize);
    let mut read = |_: &str, path: &str| {
        *calls.borrow_mut() += 1;
        let next: usize = path
            .trim_start_matches('f')
            .trim_end_matches(".hbt")
            .parse()
            .unwrap_or_else(|error| panic!("{path}: {error}"));
        let text = format!("import 'f{}.hbt'\n", next + 1);
        ImportSource::File {
            path: format!("tests/{path}"),
            bytes: text.into_bytes(),
            digest: digest('f'),
        }
    };
    let closure = close_imports(root(&first), &mut read);
    assert_eq!(MAX_CLOSURE_FILES, 64);
    let files = closure.files();
    assert_eq!(files.len(), MAX_CLOSURE_FILES);
    let Some(limit) = closure.limit() else {
        panic!("the closure was cut");
    };
    assert_eq!(
        (limit.limit, limit.file),
        (MAX_CLOSURE_FILES, MAX_CLOSURE_FILES - 1)
    );
    let last = &files[MAX_CLOSURE_FILES - 1];
    assert_eq!(last.imports.len(), 1);
    assert_eq!(last.imports[0].0, limit.line);
    // The cut line is said, never dropped; the file it names is not taken.
    assert!(matches!(last.imports[0].1, ImportTarget::Unreadable { .. }));
    assert_eq!(*calls.borrow(), MAX_CLOSURE_FILES);
}
