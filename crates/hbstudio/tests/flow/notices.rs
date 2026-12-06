//! The notice list made from a log (review U11, G13; `ux.md` 1 「알림 목록」): every notice kept,
//! newest first, a notice of several lines read line by line, the bound and the dropped count in
//! the head, the copy of a notice's whole text, and the next action offered.

use std::path::Path;
use std::sync::Arc;

use gpui::{AppContext, TestAppContext};
use hbs_ui::UiAppearance;
use hbstudio::{NOTICES_MAX, NextAction, Notice, NoticeLevel, NoticeList, NoticeLog};

/// Three notices, the middle one of three lines: six rows, newest first, the three lines of the
/// middle one under it in order; a log that went past its bound says the bound and the dropped
/// count in the head; a copy puts the whole text, every line, on the clipboard; the notice with
/// a next action offers it and only it. Catches a list that shows the unseen ones only, joins
/// the lines, hides the dropped count, copies one line, or offers an action a notice lacks.
#[gpui::test]
fn the_list_reads_every_kept_notice_line_by_line_and_copies_it_whole(cx: &mut TestAppContext) {
    let mut log = NoticeLog::new();
    log.push(Notice::new(NoticeLevel::Error, "첫 알림"));
    log.push(Notice::new(
        NoticeLevel::Warning,
        "가져오지 못한 줄 3개\n2줄: 열이 모자람\n5줄: 값이 숫자가 아님",
    ));
    let path: Arc<Path> = Arc::from(Path::new("C:/example/board.dut.toml"));
    log.push(
        Notice::new(NoticeLevel::Warning, "저장 안 됨 · board.dut.toml")
            .with_action(NextAction::OpenFile(path.clone())),
    );
    assert!(log.mark_shown_seen(), "a seen notice stays in the list");
    let (list, visual) = cx.add_window_view(|window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        NoticeList::new(&log, look, cx)
    });
    visual.run_until_parked();
    let rows: Vec<(usize, usize, String)> = visual.update(|_, cx| {
        list.read(cx)
            .rows()
            .iter()
            .map(|r| (r.notice, r.line, r.text.to_string()))
            .collect()
    });
    assert_eq!(
        rows,
        vec![
            (0, 0, "저장 안 됨 · board.dut.toml".to_owned()),
            (1, 0, "가져오지 못한 줄 3개".to_owned()),
            (1, 1, "2줄: 열이 모자람".to_owned()),
            (1, 2, "5줄: 값이 숫자가 아님".to_owned()),
            (2, 0, "첫 알림".to_owned()),
        ]
    );
    let head = visual.update(|_, cx| list.read(cx).head_in(hbs_ui::UiLanguage::Korean));
    assert_eq!(head, format!("알림 3건 · 기록 상한 {NOTICES_MAX}건"));
    visual.update(|_, cx| list.update(cx, |list, cx| list.copy(1, cx)));
    assert_eq!(
        visual
            .read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("가져오지 못한 줄 3개\n2줄: 열이 모자람\n5줄: 값이 숫자가 아님")
    );
    let actions: Vec<Option<NextAction>> = visual.update(|_, cx| {
        list.read(cx)
            .notices()
            .iter()
            .map(|n| n.action().cloned())
            .collect()
    });
    assert_eq!(actions, vec![Some(NextAction::OpenFile(path)), None, None]);
    // The button of the action and of each copy are drawn on the notice's first row.
    visual.update(|window, cx| window.draw(cx).clear(cx));
    assert!(visual.debug_bounds("notice-row-0").is_some());
    assert!(visual.debug_bounds("notice-list-head").is_some());

    // Past the bound: the head says what was dropped; the list holds the bound.
    let mut full = NoticeLog::new();
    for n in 0..NOTICES_MAX + 3 {
        full.push(Notice::new(NoticeLevel::Warning, format!("알림 {n}")));
    }
    let (list, visual) = cx.add_window_view(|window, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(window, cx));
        NoticeList::new(&full, look, cx)
    });
    visual.run_until_parked();
    let (rows, head, english) = visual.update(|_, cx| {
        let list = list.read(cx);
        (
            list.rows().len(),
            list.head_in(hbs_ui::UiLanguage::Korean),
            list.head_in(hbs_ui::UiLanguage::English),
        )
    });
    assert_eq!(rows, NOTICES_MAX);
    assert_eq!(
        head,
        format!("알림 {NOTICES_MAX}건 · 기록 상한 {NOTICES_MAX}건 · 버린 알림 3건")
    );
    assert_eq!(
        english,
        format!("Notices {NOTICES_MAX} · Kept up to {NOTICES_MAX} · 3 discarded notices")
    );
}
