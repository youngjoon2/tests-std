//! The report: the fields `quality-rules.md` 1 asks of a measurement (build, window size,
//! sample count, median, p95, p99, maximum, whether load was controlled), the sentence that
//! the test platform's text system is not the Windows one (S2-CG plan 10.2), and the samples'
//! statistics.

use std::time::Duration;

use gpui::Pixels;

use crate::build_info::PROFILE_READING;

/// The head line of the report.
pub const TITLE: &str = "측정 예: 원문 뷰의 타자와 넘기기 (hbs_view_source, 창 없음, 꾸러미 S2-GM)";

/// The text-system sentence (S2-CG plan 10.2, decisions 13: measured on the test platform's
/// text system, OD-25 (a)).
pub const TEXT_SYSTEM: &str = "글자 체계: gpui 시험 플랫폼의 것이다. Windows의 글자 체계가 \
    아니다. 실제 글꼴로 글자 모양을 잡지 않고 글리프를 그리지 않으므로 글자 모양 잡기와 \
    그리기의 비용은 Windows의 창과 다르다";

/// What the times are (`quality-rules.md` 1: CPU-side time in the own process).
pub const CLOCK: &str = "잰 시간: 이 프로세스 안의 CPU 쪽 벽시계 시간(std::time::Instant)이다. \
    GPU의 실행과 화면에 보인 시각은 재지 않는다";

/// Median and percentiles of one set of samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    pub samples: usize,
    pub median: Duration,
    pub p95: Duration,
    pub p99: Duration,
    pub max: Duration,
}

impl Stats {
    /// The statistics of `samples` by nearest rank: the value at rank `ceil(p / 100 * n)` of
    /// the sorted samples.
    pub fn of(mut samples: Vec<Duration>) -> Stats {
        samples.sort_unstable();
        let Some(max) = samples.last().copied() else {
            panic!("a measurement without samples has no statistics");
        };
        let rank = |percent: usize| samples[(percent * samples.len()).div_ceil(100) - 1];
        Stats {
            samples: samples.len(),
            median: rank(50),
            p95: rank(95),
            p99: rank(99),
            max,
        }
    }
}

/// The size of the window and of the text area the editor laid out in it.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub window_width: Pixels,
    pub window_height: Pixels,
    /// Whole rows of the text area.
    pub rows: usize,
    /// Whole space advances of the text area's width.
    pub columns: usize,
    pub row_height: Pixels,
    pub space: Pixels,
}

/// One document's numbers.
pub struct DocumentReport {
    pub name: &'static str,
    pub bytes: usize,
    pub lines: usize,
    pub longest_line: usize,
    /// The measured line, 0-based.
    pub line: usize,
    pub layout: Layout,
    pub typing: Stats,
    /// Typing samples after whose first frame the widget asked for one more frame (it had
    /// laid out a wider row, `hbs_ui.md` 46.12); that frame is not in the sample.
    pub typing_more_frames: usize,
    /// How many bytes the typing added to the document.
    pub typed_bytes: usize,
    pub scrolling: Stats,
    pub wheel_events: usize,
    pub scroll_rows: usize,
}

/// The whole report.
pub struct Report {
    pub profile: &'static str,
    pub commit: Result<String, String>,
    pub processors: Result<usize, String>,
    pub warmup: usize,
    pub documents: Vec<DocumentReport>,
}

impl Report {
    /// The report as printed, one field per line.
    pub fn render(&self) -> String {
        let commit = match &self.commit {
            Ok(commit) => format!(
                "빌드 커밋: {commit} (돌릴 때 이 worktree의 HEAD다. 커밋하지 않은 변경이 \
                 있었는지는 보지 않는다)"
            ),
            Err(reason) => format!("빌드 커밋: 알 수 없음({reason})"),
        };
        let processors = match &self.processors {
            Ok(count) => format!("논리 프로세서 {count}개"),
            Err(reason) => format!("논리 프로세서 수 알 수 없음({reason})"),
        };
        let mut lines = vec![
            TITLE.to_owned(),
            format!("빌드 프로필: {}. {PROFILE_READING}", self.profile),
            commit,
            TEXT_SYSTEM.to_owned(),
            CLOCK.to_owned(),
            format!(
                "부하 통제: 이 예는 하지 않는다(다른 프로세스를 멈추거나 보지 않는다). \
                 {processors}. 함께 돌던 일(다른 빌드, 시험)은 돌린 사람이 보고에 적는다"
            ),
            format!(
                "통계: 표본을 정렬해 가장 가까운 순위로 중앙값, p95, p99를 고른다. 측정마다 \
                 앞의 준비 {}회는 표본에 넣지 않는다",
                self.warmup
            ),
        ];
        for (index, document) in self.documents.iter().enumerate() {
            lines.push(String::new());
            lines.extend(document.lines(index + 1));
        }
        let mut text = lines.join("\n");
        text.push('\n');
        text
    }
}

impl DocumentReport {
    fn lines(&self, number: usize) -> [String; 6] {
        let layout = &self.layout;
        [
            format!(
                "[문서 {number}] {}: {}줄, {}바이트, 가장 긴 줄 {}바이트, 재는 줄 {}번째",
                self.name,
                self.lines,
                self.bytes,
                self.longest_line,
                self.line + 1
            ),
            format!(
                "  창 크기: {}×{} 논리 픽셀, 배치한 글 영역 {}행 × {}칸 (행 높이 {:.2} px, \
                 빈칸 폭 {:.2} px)",
                f32::from(layout.window_width),
                f32::from(layout.window_height),
                layout.rows,
                layout.columns,
                f32::from(layout.row_height),
                f32::from(layout.space)
            ),
            format!("  타자 한 글자: {}", stats(&self.typing)),
            format!(
                "    (키 사건 하나부터 그 글자가 든 첫 프레임의 끝까지. 재는 줄의 머리에서 a부터 \
                 z까지 차례로 친다. 문서는 친 글자만큼 커져 끝에서 {}바이트 더 크다. 위젯이 \
                 다음 프레임을 더 청한 표본 {}개: 그 프레임은 이 시간에 들지 않는다)",
                self.typed_bytes, self.typing_more_frames
            ),
            format!("  넘기기 한 프레임: {}", stats(&self.scrolling)),
            format!(
                "    (프레임 하나의 시작부터 끝까지. 바퀴 사건 {}번, 한 번에 {}행. 재는 줄이 \
                 보이는 채로 오르내린다. 사건 하나가 그린 프레임은 모두 표본이다)",
                self.wheel_events, self.scroll_rows
            ),
        ]
    }
}

fn stats(stats: &Stats) -> String {
    format!(
        "표본 {}, 중앙값 {}, p95 {}, p99 {}, 최댓값 {}",
        stats.samples,
        millis(stats.median),
        millis(stats.p95),
        millis(stats.p99),
        millis(stats.max)
    )
}

fn millis(duration: Duration) -> String {
    format!("{:.3} ms", duration.as_secs_f64() * 1000.)
}
