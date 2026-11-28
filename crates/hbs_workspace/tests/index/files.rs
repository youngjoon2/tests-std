//! What the index of a scan names for each file (`hbs_workspace.md` 27.16 items 1 to 6): the
//! invented project; tests, ids and tags from their lines; tags that are not known; a `test`
//! line without a type; a file with a syntax error; files that cannot be read under the open
//! rules; the oddities of TS-3 inside tests. Every snapshot a scan placed has no `NotIndexed`.

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_workspace::fixtures::{
    DOC_ODDITIES, NOT_UTF8, NOT_UTF8_ERROR, OVER_LIMIT_ERROR, doc_over_limit,
};
use hbs_workspace::{FileIndex, FileKind, IoFailure, OpenError, ScanLimits, Tags, TestEntry};

use super::{all_indexed, by_id, by_title, entry_of, known, tests_of};
use crate::documents2::lock_file;
use crate::project::{project, scan};
use crate::support::{Scratch, write_project};

/// Writes `files` (one name each, in the scratch root), scans the root, and checks that each
/// file's index is its expected tests.
fn indexed(prefix: &str, files: &[(&str, Vec<u8>, Vec<TestEntry>)], cx: &mut TestAppContext) {
    let scratch = Scratch::new(prefix);
    for (name, bytes, _) in files {
        scratch.write(&[name], bytes);
    }
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let snapshot = scan(&project, &events, scratch.root(), cx);
    all_indexed(&snapshot);
    for (name, _, expected) in files {
        let entry = entry_of(&snapshot, &[name]);
        assert_eq!(snapshot.kind(entry), Some(FileKind::Test), "{name}");
        assert_eq!(tests_of(&snapshot, entry), *expected, "{name}");
    }
    scratch.finish();
}

/// The scan of `PROJECT_FILES`: `power cycle.hbt` is the test with `id power_cycle`, its title
/// and the tags `smoke` and `power`; `boot.hbt` the test named by its title, without tags. The
/// other entries are no tests, and nothing is unsaved.
#[gpui::test]
fn the_invented_project_is_indexed(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-index-project");
    write_project(&scratch);
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let snapshot = scan(&project, &events, scratch.root(), cx);
    all_indexed(&snapshot);
    let power = entry_of(&snapshot, &["tests", "전원 시험", "power cycle.hbt"]);
    let boot = entry_of(&snapshot, &["tests", "boot.hbt"]);
    assert_eq!(
        tests_of(&snapshot, power),
        [by_id(
            "power_cycle",
            "전원 껐다 켜기",
            known(&["smoke", "power"])
        )]
    );
    assert_eq!(
        tests_of(&snapshot, boot),
        [by_title("전원 켜기", known(&[]))]
    );
    for entry in 0..snapshot.entries().len() as u32 {
        if entry != power && entry != boot {
            assert_eq!(snapshot.index(entry), Some(&FileIndex::NotATest), "{entry}");
        }
    }
    assert!(snapshot.unsaved().is_empty());
    scratch.finish();
}

/// Tests in line order; the first `id` line names a test; `tags` lines joined in line order as
/// written, repeats kept; a broken `tags` line or another line that cannot be typed makes the
/// tags not known; a `test` line without a type (no title, or below another test) is not a
/// test, and the other tests of the file stay; a syntax error elsewhere is not a read failure;
/// a file without a test has an empty list.
#[gpui::test]
fn the_tests_of_a_file_are_named_from_its_lines(cx: &mut TestAppContext) {
    let text = |text: &str| text.as_bytes().to_vec();
    let files = [
        (
            "둘.hbt",
            text("test 첫째\n  tags a\ntest 둘째\n  id second\n"),
            vec![
                by_title("첫째", known(&["a"])),
                by_id("second", "둘째", known(&[])),
            ],
        ),
        (
            "태그 둘.hbt",
            text("test 태그\n  tags smoke power\n  tags smoke slow\n"),
            vec![by_title(
                "태그",
                known(&["smoke", "power", "smoke", "slow"]),
            )],
        ),
        (
            "아이디 둘.hbt",
            text("test 아이디\n  id first\n  id second\n"),
            vec![by_id("first", "아이디", known(&[]))],
        ),
        (
            "깨진 태그.hbt",
            text("test 깨진 태그\n  tags\n"),
            vec![by_title("깨진 태그", Tags::Unknown)],
        ),
        (
            "깨진 줄.hbt",
            text("test 깨진 줄\n  tags smoke\n  frobnicate now\n"),
            vec![by_title("깨진 줄", Tags::Unknown)],
        ),
        (
            "타입 없는 시험.hbt",
            text("test 앞\n  tags a\ntest\ntest 뒤\n"),
            vec![by_title("앞", known(&["a"])), by_title("뒤", known(&[]))],
        ),
        (
            "안쪽 시험.hbt",
            text("test 바깥\n  tags a\n  test 안\n"),
            vec![by_title("바깥", Tags::Unknown)],
        ),
        (
            "구문 오류.hbt",
            text("uses\ntest 문법\n  tags a\n"),
            vec![by_title("문법", known(&["a"]))],
        ),
        ("시험 없음.hbt", text("uses supply main\n"), vec![]),
    ];
    indexed("ws2b-index-lines", &files, cx);
}

/// Package AIC-F: each test of the index has the 1-based number of its `test` line in the saved
/// bytes, in the order of the index's tests (`ProjectSnapshot::test_line`), past a test line
/// without a type and a blank line; a test past the last, and a file that is no test, have none.
/// Catches a 0-based line, the line of another test (an index taken from the parse's lines rather
/// than the tests'), and a line given for a test the index does not hold.
#[gpui::test]
fn each_test_of_the_index_has_its_line(cx: &mut TestAppContext) {
    let scratch = Scratch::new("aicf-index-lines");
    scratch.write(
        &["둘.hbt"],
        "test 첫째
  tags a

test
test 둘째
"
        .as_bytes(),
    );
    scratch.write(
        &["메모.txt"],
        b"test not a test
",
    );
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let snapshot = scan(&project, &events, scratch.root(), cx);
    all_indexed(&snapshot);
    let two = entry_of(&snapshot, &["둘.hbt"]);
    let line = |n: u32| std::num::NonZeroU32::new(n);
    assert_eq!(snapshot.test_line(two, 0), line(1));
    assert_eq!(snapshot.test_line(two, 1), line(5));
    assert_eq!(snapshot.test_line(two, 2), None);
    let note = entry_of(&snapshot, &["메모.txt"]);
    assert_eq!(snapshot.test_line(note, 0), None);
    scratch.finish();
}

/// A file the open rules refuse is `Unreadable` with that refusal, and the other files of the
/// scan are indexed all the same: bytes that are not UTF-8, a file over the size limit
/// (2 097 153 bytes), a line over the line limit, a file another handle holds.
#[gpui::test]
fn a_file_that_cannot_be_read_is_unreadable(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-index-unreadable");
    scratch.write(&["좋음.hbt"], "test 좋음\n".as_bytes());
    scratch.write(&["not utf8.hbt"], NOT_UTF8);
    scratch.write(&["too large.hbt"], &doc_over_limit());
    let long = ["test 긴 줄\n  # ".as_bytes(), &vec![b'a'; 65_533], b"\n"].concat();
    scratch.write(&["long line.hbt"], &long);
    let locked = scratch.write(&["locked.hbt"], "test 잠김\n".as_bytes());
    let held = lock_file(&locked);
    let (_documents, project, events) = project(ScanLimits::PRODUCT, cx);
    let snapshot = scan(&project, &events, scratch.root(), cx);
    drop(held);
    all_indexed(&snapshot);
    let index = |name: &str| snapshot.index(entry_of(&snapshot, &[name])).cloned();
    assert_eq!(
        index("좋음.hbt"),
        Some(FileIndex::Tests(Arc::from([by_title("좋음", known(&[]))])))
    );
    assert_eq!(
        index("not utf8.hbt"),
        Some(FileIndex::Unreadable(NOT_UTF8_ERROR))
    );
    assert_eq!(
        index("too large.hbt"),
        Some(FileIndex::Unreadable(OVER_LIMIT_ERROR))
    );
    assert_eq!(
        index("long line.hbt"),
        Some(FileIndex::Unreadable(OpenError::LineTooLong {
            line: 2,
            bytes: 65_537,
            limit: 65_536
        }))
    );
    assert!(
        matches!(
            index("locked.hbt"),
            Some(FileIndex::Unreadable(OpenError::Io(IoFailure {
                os_code: Some(_),
                ..
            })))
        ),
        "{:?}",
        index("locked.hbt")
    );
    scratch.finish();
}

/// The oddities of TS-3 inside tests (`DOC_ODDITIES` and its lines): a tab at the start of a
/// line under a test is a broken line, so the tags are not known; a full-width space and curly
/// quotes are letters of a title (the title keeps them) and break a line of code; merge
/// conflict marks at the start of a line end the test before them, and inside a test they are
/// broken lines of it; comments change nothing.
#[gpui::test]
fn the_oddities_of_ts3_inside_tests(cx: &mut TestAppContext) {
    let text = |text: &str| text.as_bytes().to_vec();
    let curly = "전각\u{3000}제목 \u{201c}따옴표\u{201d}";
    let files = [
        (
            "탭.hbt",
            text("test 탭\n  tags smoke\n\tmain.on\n"),
            vec![by_title("탭", Tags::Unknown)],
        ),
        (
            "전각과 따옴표.hbt",
            text(&format!(
                "test {curly}\n  about 전각\u{3000}공백과 \u{201c}둥근 따옴표\u{201d}, \u{2018}작은 따옴표\u{2019}\n  tags smoke\ntest 코드의 전각\n  tags smoke\n  main.set\u{3000}voltage=5V\ntest 코드의 따옴표\n  tags smoke\n  main.send \u{201c}on\u{201d}\n"
            )),
            vec![
                by_title(curly, known(&["smoke"])),
                by_title("코드의 전각", Tags::Unknown),
                by_title("코드의 따옴표", Tags::Unknown),
            ],
        ),
        (
            "충돌 표식.hbt",
            text(
                "test 앞\n  tags smoke\n<<<<<<< 내 쪽\n  main.on\n=======\n  main.off\n>>>>>>> 남의 쪽\ntest 뒤\n  tags power\n",
            ),
            vec![
                by_title("앞", known(&["smoke"])),
                by_title("뒤", known(&["power"])),
            ],
        ),
        (
            "안쪽 충돌.hbt",
            text(
                "test 안쪽 충돌\n  tags smoke\n  <<<<<<< 내 쪽\n  main.on\n  =======\n  main.off\n  >>>>>>> 남의 쪽\n",
            ),
            vec![by_title("안쪽 충돌", Tags::Unknown)],
        ),
        (
            "주석.hbt",
            text(
                "# 한글 제목의 주석\ntest 주석\n  # 주석 줄\n  tags smoke # 줄 끝 주석\n  main.on  # 문장 뒤의 주석\n",
            ),
            vec![by_title("주석", known(&["smoke"]))],
        ),
        (
            "이상한 줄.hbt",
            DOC_ODDITIES.to_vec(),
            vec![by_title("이상한 줄", Tags::Unknown)],
        ),
    ];
    indexed("ws2b-index-ts3", &files, cx);
}
