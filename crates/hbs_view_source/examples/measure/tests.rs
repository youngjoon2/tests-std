//! The windowless test of the example (S2-CG plan 10.2): the measurement runs as `main` runs
//! it and the report holds every field `quality-rules.md` 1 asks for, for both measures in
//! all three documents. No time is asserted and nothing sleeps. Run it with
//! `-- --nocapture` to see the numbers.

use std::time::Duration;

use crate::measure;
use crate::report::Stats;

/// The line of `text` that starts with `head`.
fn line<'a>(text: &'a str, head: &str) -> &'a str {
    match text.lines().find(|line| line.starts_with(head)) {
        Some(line) => line,
        None => panic!("the report has no line that starts with {head:?}:\n{text}"),
    }
}

/// The number written right after `label` in `line` (digits and one decimal point).
fn number_after(line: &str, label: &str) -> f64 {
    let Some((_, rest)) = line.split_once(label) else {
        panic!("{label:?} is not in {line:?}");
    };
    let digits: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    match digits.parse() {
        Ok(number) => number,
        Err(error) => panic!("{label:?} in {line:?} is followed by no number: {error}"),
    }
}

/// The sample count of a statistics line, and that each of the four values is a time in
/// milliseconds.
fn statistics(line: &str) -> f64 {
    for label in ["중앙값 ", "p95 ", "p99 ", "최댓값 "] {
        let Some((_, rest)) = line.split_once(label) else {
            panic!("{label:?} is not in {line:?}");
        };
        let value = number_after(line, label);
        let unit = rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        assert!(
            value >= 0. && unit.starts_with(" ms"),
            "{label:?} in {line:?}"
        );
    }
    number_after(line, "표본 ")
}

#[test]
fn the_report_prints_the_build_the_window_the_samples_the_statistics_and_the_load_field() {
    let text = measure().render();
    print!("{text}");
    assert_eq!(
        text.lines().next(),
        Some("측정 예: 원문 뷰의 타자와 넘기기 (hbs_view_source, 창 없음, 꾸러미 S2-GM)")
    );
    // The build: the profile of this test harness build, and HEAD's commit.
    let profile = if cfg!(debug_assertions) {
        "빌드 프로필: test (시험 하네스 빌드, debug_assertions 켜짐). "
    } else {
        "빌드 프로필: release (시험 하네스 빌드, debug_assertions 꺼짐). "
    };
    line(&text, profile);
    let commit = line(&text, "빌드 커밋: ");
    let name: String = commit["빌드 커밋: ".len()..]
        .chars()
        .take_while(char::is_ascii_hexdigit)
        .collect();
    assert!(
        (name.len() == 40 || name.len() == 64)
            && commit[("빌드 커밋: ".len() + name.len())..]
                .starts_with(" (돌릴 때 이 worktree의 HEAD다."),
        "{commit:?}"
    );
    assert!(
        line(&text, "글자 체계: ").contains("Windows의 글자 체계가 아니다"),
        "{text}"
    );
    assert!(line(&text, "잰 시간: ").contains("CPU 쪽 벽시계 시간"));
    let load = line(&text, "부하 통제: ");
    assert!(
        load.contains("이 예는 하지 않는다") && load.contains("돌린 사람이 보고에 적는다"),
        "{load:?}"
    );
    assert!(line(&text, "통계: ").contains("가장 가까운 순위"));
    // The documents, in order, each with its window size and both measures. The third has
    // the size of `DOCUMENT_MAX_BYTES` and its longest line the length of `LINE_MAX_BYTES`
    // (S2-CG decisions 22), written here by hand.
    let documents = [
        ("[문서 1] 1만 줄: ", 10_000., None, None),
        ("[문서 2] 한도 크기: ", 0., Some(2_097_152.), None),
        (
            "[문서 3] 한도 크기, 한도 길이의 줄 하나: ",
            0.,
            Some(2_097_152.),
            Some(65_536.),
        ),
    ];
    let mut rest = text.as_str();
    for (head, lines, bytes, longest) in documents {
        let Some(at) = rest.find(head) else {
            panic!("no block {head:?} after the previous one:\n{text}");
        };
        rest = &rest[at..];
        let block: Vec<&str> = rest.lines().take(6).collect();
        assert_eq!(block.len(), 6, "{rest}");
        if lines > 0. {
            assert_eq!(number_after(block[0], ": "), lines, "{}", block[0]);
        }
        if let Some(bytes) = bytes {
            assert_eq!(number_after(block[0], "줄, "), bytes, "{}", block[0]);
        }
        if let Some(longest) = longest {
            assert_eq!(
                number_after(block[0], "가장 긴 줄 "),
                longest,
                "{}",
                block[0]
            );
        }
        assert!(number_after(block[0], "재는 줄 ") >= 1., "{}", block[0]);
        let window = block[1];
        assert!(
            window.starts_with("  창 크기: 1920×1080 논리 픽셀, 배치한 글 영역 "),
            "{window:?}"
        );
        assert!(number_after(window, "글 영역 ") >= 1., "{window:?}");
        assert!(number_after(window, "× ") >= 1., "{window:?}");
        assert!(
            window.contains("행 × ") && window.contains("칸 ("),
            "{window:?}"
        );
        assert!(block[2].starts_with("  타자 한 글자: "), "{:?}", block[2]);
        assert_eq!(statistics(block[2]), 200., "{:?}", block[2]);
        assert!(
            block[3].starts_with("    (키 사건 하나부터"),
            "{:?}",
            block[3]
        );
        assert!(
            block[4].starts_with("  넘기기 한 프레임: "),
            "{:?}",
            block[4]
        );
        // Every frame an event drew is a sample, so there are at least as many as events.
        assert!(statistics(block[4]) >= 200., "{:?}", block[4]);
        assert!(block[5].starts_with("    (프레임 하나의"), "{:?}", block[5]);
        assert!(
            number_after(block[5], "바퀴 사건 ") == 200.,
            "{:?}",
            block[5]
        );
        rest = &rest[head.len()..];
    }
}

/// Nearest rank, worked by hand: of n samples the value at rank ceil(p / 100 * n).
#[test]
fn statistics_take_the_nearest_rank_of_the_sorted_samples() {
    let millis = |values: &[u64]| values.iter().map(|ms| Duration::from_millis(*ms)).collect();
    // 1 to 100 ms, given in reverse: ranks 50, 95, 99 and the largest.
    let hundred: Vec<u64> = (1..=100).rev().collect();
    assert_eq!(
        Stats::of(millis(&hundred)),
        Stats {
            samples: 100,
            median: Duration::from_millis(50),
            p95: Duration::from_millis(95),
            p99: Duration::from_millis(99),
            max: Duration::from_millis(100),
        }
    );
    // Ten samples: rank 5 for the median, rank 10 for both percentiles.
    assert_eq!(
        Stats::of(millis(&[7, 1, 9, 3, 5, 2, 8, 4, 10, 6])),
        Stats {
            samples: 10,
            median: Duration::from_millis(5),
            p95: Duration::from_millis(10),
            p99: Duration::from_millis(10),
            max: Duration::from_millis(10),
        }
    );
    // One sample is every statistic.
    let one = Duration::from_micros(1_234);
    assert_eq!(
        Stats::of(vec![one]),
        Stats {
            samples: 1,
            median: one,
            p95: one,
            p99: one,
            max: one,
        }
    );
}
