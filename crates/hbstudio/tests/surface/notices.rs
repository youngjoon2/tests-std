//! The notice log (`hbstudio.md` 49.8), by a table of steps.

use hbstudio::{NOTICES_MAX, Notice, NoticeLevel, NoticeLog, StatusKind, StatusLine};

/// One step on a log and what the log holds after it.
struct Step {
    /// `Some` pushes the notice; `None` activates the item.
    push: Option<Notice>,
    /// What `mark_shown_seen` answered, for an activation.
    marked: Option<bool>,
    unseen: usize,
    /// The text of the shown notice.
    shown: Option<&'static str>,
    /// The item's line: kind, text, tooltip.
    line: Option<(StatusKind, &'static str, &'static str)>,
}

fn push(level: NoticeLevel, text: &'static str) -> Option<Notice> {
    Some(Notice::new(level, text))
}

/// Catches a log that shows the oldest instead of the newest unseen notice, does not count
/// the others, marks the wrong notice seen, shows a seen notice, loses the full text of a
/// notice with a line break, or draws a warning with the error kind.
#[test]
fn the_log_shows_the_newest_unseen_notice_and_activation_shows_the_next() {
    let steps = [
        Step {
            push: None,
            marked: Some(false),
            unseen: 0,
            shown: None,
            line: None,
        },
        Step {
            push: push(NoticeLevel::Error, "열지 못함: a.hbt: 거부됨"),
            marked: None,
            unseen: 1,
            shown: Some("열지 못함: a.hbt: 거부됨"),
            line: Some((
                StatusKind::NoticeError,
                "열지 못함: a.hbt: 거부됨",
                "열지 못함: a.hbt: 거부됨",
            )),
        },
        Step {
            push: push(NoticeLevel::Warning, "받지 않음:\r\n줄바꿈"),
            marked: None,
            unseen: 2,
            shown: Some("받지 않음:\r\n줄바꿈"),
            line: Some((
                StatusKind::NoticeWarning,
                "받지 않음: 줄바꿈 외 1건",
                "받지 않음:\r\n줄바꿈",
            )),
        },
        Step {
            push: push(NoticeLevel::Error, "열지 못함: c.hbt: 없음"),
            marked: None,
            unseen: 3,
            shown: Some("열지 못함: c.hbt: 없음"),
            line: Some((
                StatusKind::NoticeError,
                "열지 못함: c.hbt: 없음 외 2건",
                "열지 못함: c.hbt: 없음",
            )),
        },
        Step {
            push: None,
            marked: Some(true),
            unseen: 2,
            shown: Some("받지 않음:\r\n줄바꿈"),
            line: Some((
                StatusKind::NoticeWarning,
                "받지 않음: 줄바꿈 외 1건",
                "받지 않음:\r\n줄바꿈",
            )),
        },
        Step {
            push: None,
            marked: Some(true),
            unseen: 1,
            shown: Some("열지 못함: a.hbt: 거부됨"),
            line: Some((
                StatusKind::NoticeError,
                "열지 못함: a.hbt: 거부됨",
                "열지 못함: a.hbt: 거부됨",
            )),
        },
        Step {
            push: push(NoticeLevel::Warning, "d"),
            marked: None,
            unseen: 2,
            shown: Some("d"),
            line: Some((StatusKind::NoticeWarning, "d 외 1건", "d")),
        },
        Step {
            push: None,
            marked: Some(true),
            unseen: 1,
            shown: Some("열지 못함: a.hbt: 거부됨"),
            line: Some((
                StatusKind::NoticeError,
                "열지 못함: a.hbt: 거부됨",
                "열지 못함: a.hbt: 거부됨",
            )),
        },
        Step {
            push: None,
            marked: Some(true),
            unseen: 0,
            shown: None,
            line: None,
        },
        Step {
            push: None,
            marked: Some(false),
            unseen: 0,
            shown: None,
            line: None,
        },
    ];
    let mut log = NoticeLog::new();
    for (index, step) in steps.into_iter().enumerate() {
        match step.push {
            Some(notice) => log.push(notice),
            None => assert_eq!(Some(log.mark_shown_seen()), step.marked, "step {index}"),
        }
        assert_eq!(log.unseen(), step.unseen, "step {index}");
        assert_eq!(
            log.shown().map(|notice| notice.text.as_ref()),
            step.shown,
            "step {index}"
        );
        let line = log
            .line()
            .map(|line| (line.kind, line.text.to_string(), line.tooltip.to_string()));
        let want = step
            .line
            .map(|(kind, text, tooltip)| (kind, text.to_owned(), tooltip.to_owned()));
        assert_eq!(line, want, "step {index}");
        assert_eq!(log.dropped(), 0, "step {index}");
    }
    assert_eq!(log.len(), 4);
    let seen: Vec<bool> = log.notices().map(|(_, seen)| seen).collect();
    assert_eq!(seen, [true, true, true, true]);
}

/// Catches a full log that refuses new notices, drops the newest, does not count what it
/// dropped, or does not say so on the line; and a log that keeps more than `NOTICES_MAX`.
#[test]
fn a_full_log_drops_the_oldest_notice_and_the_line_says_how_many_were_dropped() {
    let mut log = NoticeLog::new();
    assert!(log.is_empty());
    for n in 0..NOTICES_MAX {
        log.push(Notice::new(NoticeLevel::Error, format!("알림 {n}")));
    }
    assert_eq!(
        (log.len(), log.dropped(), log.unseen()),
        (NOTICES_MAX, 0, NOTICES_MAX)
    );
    assert!(log.mark_shown_seen());
    log.push(Notice::new(NoticeLevel::Warning, "새 알림"));
    log.push(Notice::new(NoticeLevel::Warning, "더 새 알림"));
    assert_eq!(log.len(), NOTICES_MAX);
    assert_eq!(log.dropped(), 2);
    let texts: Vec<&str> = log
        .notices()
        .map(|(notice, _)| notice.text.as_ref())
        .collect();
    assert_eq!(texts.first(), Some(&"알림 2"));
    assert_eq!(texts.last(), Some(&"더 새 알림"));
    assert_eq!(
        log.notices()
            .filter(|(notice, _)| notice.text.as_ref() == "알림 99")
            .map(|(_, seen)| seen)
            .collect::<Vec<_>>(),
        [true]
    );
    assert_eq!(log.unseen(), NOTICES_MAX - 1);
    assert_eq!(
        log.line(),
        Some(StatusLine::new(
            StatusKind::NoticeWarning,
            &format!("더 새 알림 외 {}건 · 버린 알림 2건", NOTICES_MAX - 2),
            "더 새 알림"
        ))
    );
}

/// Catches a level drawn with the other kind or icon.
#[test]
fn each_level_has_its_kind() {
    assert_eq!(NoticeLevel::Error.kind(), StatusKind::NoticeError);
    assert_eq!(NoticeLevel::Warning.kind(), StatusKind::NoticeWarning);
}
