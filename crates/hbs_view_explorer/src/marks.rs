//! The last verdict of each test row and the actions of the test rows (package UXR-TEST;
//! contract change UXR-C2, ADR 0071 decisions 2 and 6; `ux.md` 2.1.3 「테스트 행의 마지막 판정」
//! and 「행의 동작과 문맥 메뉴」).
//!
//! The explorer does not read records: the assembly judges each test's last verdict in the
//! status bar's DUT profile and target, off the foreground, and gives the marks here. The
//! explorer only places them on its rows when it builds them, and reports the person's
//! actions on a row ([`RowAction`]) for the assembly to run.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use gpui::SharedString;
use hbs_ui::{UiLanguage, icons::Icon, theme::Token};
use hbs_workspace::TestKey;

/// What a test row shows at its end: the last verdict with its phase word and freshness,
/// `기록 없음`, or why it is not known. Both languages; the row shows the window's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestMark {
    pub icon: Icon,
    /// The colour of the icon and the words.
    pub token: Token,
    /// The words at the row's end, English then Korean.
    pub text: [SharedString; 2],
    /// The whole words, English then Korean.
    pub tooltip: [SharedString; 2],
    /// The record the verdict is of: `결과로 가기` selects it and that test. `None` when there
    /// is none to go to.
    pub record: Option<Arc<Path>>,
}

impl TestMark {
    pub(crate) fn in_language(&self, lang: UiLanguage) -> (SharedString, SharedString) {
        let i = usize::from(lang == UiLanguage::Korean);
        (self.text[i].clone(), self.tooltip[i].clone())
    }
}

/// The marks of a project's test rows, by the file's path from the project root and the test's
/// title (design 6.7), with the mark of every test they do not name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestMarks {
    pub tests: HashMap<(Arc<Path>, Arc<str>), TestMark>,
    /// The mark of a test `tests` does not name: `기록 없음`, `찾는 중`, or `쓸 수 없음(이유)`
    /// when the records or the choices cannot be read.
    pub otherwise: TestMark,
    /// For each test file, the record a test file row's `결과로 가기` selects: the newest record
    /// of its tests' marks.
    pub files: HashMap<Arc<Path>, Arc<Path>>,
    /// The reason `결과로 가기` is off for a row without a record: the fixed word `기록 없음`,
    /// English then Korean, as the assembly reads it from the vocabulary.
    pub no_record: [SharedString; 2],
}

impl TestMarks {
    /// The mark of the test titled `title` of the file at `path` from the project root.
    pub fn mark(&self, path: &Path, title: &str) -> &TestMark {
        // A borrowed key of a tuple of `Arc`s is not a `HashMap` key: the lookup builds one.
        self.tests
            .get(&(Arc::from(path), Arc::from(title)))
            .unwrap_or(&self.otherwise)
    }
}

/// An action of a test row or a test file row (`ux.md` 2.1.3): the row's buttons and its
/// context menu give the first two, the menu all three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowAction {
    /// `실행`: the direct start without debugging of the row's test or file.
    Run,
    /// `디버그`: the direct start of a debug run.
    Debug,
    /// `결과로 가기`: the row's last record in the results, with the test's row.
    GoToResults,
}

/// The test or test file a row action is of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowTarget {
    /// The test file's path: the project root joined with the entry's path.
    pub path: Arc<Path>,
    /// The test of a test row; `None` for a test file row (the whole file).
    pub test: Option<TestKey>,
    /// The test's title (design 6.7: the record names a test by it).
    pub title: Option<Arc<str>>,
    /// The record the row's `결과로 가기` selects; `None` when the row's mark has none.
    pub record: Option<Arc<Path>>,
}

/// Why the row's direct start cannot start now, given by the assembly with both languages
/// (`ux.md` 7 「직행 시작」: the row's buttons and menu items are off with the reason every entry
/// of the direct start gives). `None` while it can.
pub type StartReason = Option<[SharedString; 2]>;

/// The assembly's judgment of the rows' direct start ([`crate::ExplorerView::set_start_judge`]).
pub type StartJudge = std::rc::Rc<dyn Fn(&gpui::App) -> StartReason>;

pub(crate) fn pick(lang: UiLanguage, words: &[SharedString; 2]) -> SharedString {
    words[usize::from(lang == UiLanguage::Korean)].clone()
}
