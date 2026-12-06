//! Package UXR-FLOW: the notice list (review U11, G13), the next action of a reason (U3), the
//! waiting and time signals of the status bar (U4, U5), the taskbar flash (ADR 0070 A.3) and
//! the first steps of the welcome tab (U28, U29).

use gpui::{AppContext, Context, Entity, Subscription, Window};
use hbs_workspace::NavTarget;

use super::Assembly;
use super::finder::FinderKind;
use crate::NoticeLevel;
use crate::next_action::NextAction;
use crate::notice_list::{NOTICE_LIST_DIALOG, NoticeList, NoticeListEvent};

/// The flow parts' state.
#[derive(Default)]
pub(super) struct Flow {
    /// The notice list on the overlay layer, with its subscription.
    notice_list: Option<(Entity<NoticeList>, Subscription)>,
}

impl Assembly {
    /// Adds `notice` to the log as the app's own notices are added: for the tests of the notice
    /// list and of a next action.
    #[cfg(feature = "fixtures")]
    pub fn push_notice(&mut self, notice: crate::Notice, cx: &mut Context<Self>) {
        self.notices.push(notice);
        self.refresh_message(cx);
    }

    /// The notice list while it is shown (package UXR-FLOW).
    pub fn notice_list(&self) -> Option<Entity<NoticeList>> {
        self.flow.notice_list.as_ref().map(|(list, _)| list.clone())
    }

    /// Opens the notice list: every notice the log keeps is in it, so every one becomes seen and
    /// the message item empties (`ux.md` 1, 「알림 목록」). The message item's press and the
    /// command `보기: 알림 목록` open it; another overlay on screen refuses it with a notice.
    pub(super) fn open_notice_list(&mut self, cx: &mut Context<Self>) {
        let Some(handle) = self.main_window else {
            return;
        };
        let weak = cx.weak_entity();
        // Deferred: a command runs inside the main window's update.
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = weak.update(cx, |this, cx| this.open_notice_list_in(window, cx));
            });
        });
    }

    fn open_notice_list_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(shell), Some(look), Some(id)) = (
            self.shell.clone(),
            self.main_appearance.clone(),
            hbs_shell::DialogId::new(NOTICE_LIST_DIALOG),
        ) else {
            return;
        };
        let log = self.notices.clone();
        let list = cx.new(|cx| NoticeList::new(&log, look, cx));
        match shell.update(cx, |s, cx| s.open_dialog(id, list.clone(), window, cx)) {
            Ok(()) => {
                let events = cx.subscribe(&list, |this, list, event: &NoticeListEvent, cx| {
                    this.notice_list_event(&list, *event, cx)
                });
                self.flow.notice_list = Some((list, events));
                if self.notices.mark_all_seen() {
                    self.refresh_message(cx);
                }
            }
            Err(error) => self.error_notice(NoticeLevel::Warning, &error, cx),
        }
    }

    fn notice_list_event(
        &mut self,
        list: &Entity<NoticeList>,
        event: NoticeListEvent,
        cx: &mut Context<Self>,
    ) {
        let action = match event {
            NoticeListEvent::Close => None,
            NoticeListEvent::Act(index) => list
                .read(cx)
                .notices()
                .get(index)
                .and_then(|notice| notice.action().cloned()),
        };
        self.close_notice_list(cx);
        if let Some(action) = action {
            self.next_action(&action, cx);
        }
    }

    fn close_notice_list(&mut self, cx: &mut Context<Self>) {
        if self.flow.notice_list.take().is_none() {
            return;
        }
        if let Some(id) = hbs_shell::DialogId::new(NOTICE_LIST_DIALOG)
            && let Some(Err(error)) = self.in_main_window(cx, |shell, window, cx| {
                shell.update(cx, |s, cx| s.close_dialog(&id, window, cx))
            })
        {
            self.error_notice(NoticeLevel::Warning, &error, cx);
        }
    }

    /// Does `action`: opens the window, the setting or the file where the person fixes the
    /// reason. Nothing is picked, allowed or answered for the person (PRD-6, ADR 0045). A
    /// refusal on the way is a notice.
    pub fn next_action(&mut self, action: &NextAction, cx: &mut Context<Self>) {
        match action {
            NextAction::PickDutProfile => self.show_finder(FinderKind::Dut, cx),
            NextAction::Setting(key) => {
                self.open_settings_window(cx);
                let (Some(view), Some(handle)) = (self.settings_view.clone(), self.settings_window)
                else {
                    return;
                };
                let key = *key;
                // `Err` when the window is gone: nothing to show.
                let _ = handle.update(cx, |_, window, cx| {
                    view.update(cx, |view, cx| view.show_item(key, window, cx))
                });
            }
            NextAction::OpenFile(path) => self.open_document(path, NavTarget::Start, cx),
        }
    }
}
