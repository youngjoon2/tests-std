//! Package UXR-W3N (contract change UXR-C4, ADR 0072 decision 3, `ux.md` 8.2 and 11): the
//! review's [원문 줄로 가기] and the question of [모두 거절], the way to the conversation's
//! waiting card, the closed conversations of this run, and the agent paths' [찾아보기…]. The
//! three commands only move the focus or show what was drawn; none answers a card, discards a
//! proposal or starts anything (`hbs_keymap.md` 12.8: `자유`).
use super::Assembly;
use super::register::{Fixed, WindowParts};
use crate::NoticeLevel;
use gpui::{App, Context, Entity, Window};
use hbs_assist::AttachmentId;
use hbs_shell::{Availability, OneLine};
use hbs_ui::UiPhrase;
use hbs_workspace::{NavTarget, SettingKey};

/// `검토: 원문 줄로 가기`: the chosen fragment's file at the line it first changes.
pub(super) const GO_TO_SOURCE: &str = "hbstudio.review.go_to_source";
/// `대화: 기다리는 카드로 가기`: the focus to the refusing button of the card that waited longest.
pub(super) const GO_TO_WAITING_CARD: &str = "hbstudio.conversation.go_to_waiting_card";
/// `대화: 닫은 대화 열기`: the list of the conversations closed in this run.
pub(super) const OPEN_CLOSED: &str = "hbstudio.conversation.open_closed";

/// The commands of this file, registered after those of package UXR-W3M.
pub(super) const COMMANDS: [(&str, UiPhrase); 3] = [
    (
        GO_TO_SOURCE,
        UiPhrase::new("Review: Go to source line", "검토: 원문 줄로 가기"),
    ),
    (
        GO_TO_WAITING_CARD,
        hbs_view_conversation::GO_TO_WAITING_CARD,
    ),
    (OPEN_CLOSED, hbs_view_conversation::OPEN_CLOSED_CONVERSATION),
];

/// The id of the review's question of [모두 거절] in the shell's prompt layer starts with this.
const REJECT_ALL_PROMPT: &str = "hbstudio.review.reject_all.";

fn reason(why: UiPhrase, fixed: &Fixed) -> Availability {
    Availability::Unavailable(
        OneLine::bilingual(why.english, why.korean).unwrap_or_else(|| fixed.pending.clone()),
    )
}

/// Whether a command of this file can run now, with the reason its panel gives; `None` for
/// another id.
pub(super) fn availability(
    id: &str,
    models: &super::Models,
    fixed: &Fixed,
    parts: &WindowParts,
    cx: &App,
) -> Option<Availability> {
    let why = match id {
        GO_TO_SOURCE => match parts.review.borrow().as_ref() {
            Some(panel) => panel.read(cx).source_refusal(cx),
            None => Some(UiPhrase::new(
                "choose a review fragment",
                "검토 조각을 고르세요",
            )),
        },
        GO_TO_WAITING_CARD => {
            let waiting = parts
                .conversation
                .borrow()
                .as_ref()
                .map_or(0, |panel| panel.read(cx).waiting_cards());
            (waiting == 0).then_some(hbs_view_conversation::NO_WAITING_CARD)
        }
        OPEN_CLOSED => models
            .assist
            .read(cx)
            .closed_conversations()
            .conversations
            .is_empty()
            .then_some(hbs_view_conversation::NO_CLOSED_CONVERSATION),
        _ => return None,
    };
    Some(why.map_or(Availability::Available, |why| reason(why, fixed)))
}

impl Assembly {
    /// Runs a command of this file (the shell asked its availability right before); `false` for
    /// another id.
    pub(super) fn w3n_command(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match id {
            GO_TO_SOURCE => {
                if let Some(panel) = self.review_panel() {
                    panel.update(cx, |panel, cx| panel.go_to_source(cx));
                }
            }
            GO_TO_WAITING_CARD => {
                self.show_assist(super::assist::CONVERSATION, window, cx);
                let went = self.conversation_panel().is_some_and(|panel| {
                    panel.update(cx, |panel, cx| panel.focus_waiting_card(window, cx))
                });
                if !went {
                    self.refused_w3n(
                        GO_TO_WAITING_CARD,
                        hbs_view_conversation::NO_WAITING_CARD,
                        cx,
                    );
                }
            }
            OPEN_CLOSED => {
                self.show_assist(super::assist::CONVERSATION, window, cx);
                let opened = self.conversation_panel().is_some_and(|panel| {
                    panel.update(cx, |panel, cx| panel.open_closed_list(window, cx))
                });
                if !opened {
                    self.refused_w3n(
                        OPEN_CLOSED,
                        hbs_view_conversation::NO_CLOSED_CONVERSATION,
                        cx,
                    );
                }
            }
            _ => return false,
        }
        true
    }

    /// A command of this file that found nothing to do: a notice under its title.
    fn refused_w3n(&mut self, id: &str, why: UiPhrase, cx: &mut Context<Self>) {
        let Some((_, title)) = COMMANDS.iter().find(|(command, _)| *command == id) else {
            return;
        };
        let title = *title;
        self.translated_notice(
            NoticeLevel::Warning,
            move |lang| {
                crate::text::command_failed_text(
                    title.text(lang),
                    &hbs_assist::unavailable(crate::text::model_language(lang), why.text(lang)),
                )
            },
            cx,
        );
    }

    /// The status bar's signal of the conversation's waiting card was pressed (`ux.md` 8.2): the
    /// same way as `대화: 기다리는 카드로 가기`. `false` when no card waits on its buttons (a wait
    /// answered in its own window): the caller shows the panel.
    pub(super) fn signal_to_waiting_card(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(panel) = self.conversation_panel() else {
            return false;
        };
        if panel.read(cx).waiting_cards() == 0 {
            return false;
        }
        let went = self.in_main_window(cx, |shell, window, cx| {
            let shown = shell.update(cx, |s, cx| {
                s.activate_panel(super::assist::CONVERSATION, true, window, cx)
            });
            shown.map(|()| panel.update(cx, |panel, cx| panel.focus_waiting_card(window, cx)))
        });
        match went {
            Some(Ok(went)) => went,
            Some(Err(error)) => {
                self.error_notice(NoticeLevel::Warning, &error, cx);
                true
            }
            None => false,
        }
    }

    /// [원문 줄로 가기] of the review (`hbs_view_review.md` 「원문 줄로 가기」): the attachment's
    /// file opens (or its tab comes forward) at the line, as a jump: the place left goes to the
    /// location history. A line the text no longer has is said, never a nearer one. The review
    /// stays open.
    pub(super) fn review_source(&mut self, file: AttachmentId, line: u32, cx: &mut Context<Self>) {
        let Some(path) = self.attachment_path(file, cx) else {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Unavailable (the source file is no longer attached)",
                        "쓸 수 없음(원문 파일이 더는 붙어 있지 않음)",
                    )
                },
                cx,
            );
            return;
        };
        // The place left: the active document's caret; from a tab that is no document (the
        // review), the caret of the document it goes to, when a tab has it open.
        if self.active_document(cx).is_some() {
            self.remember_place(cx);
        } else {
            let documents = self.models.documents.read(cx);
            let open = documents.ids().into_iter().find(|id| {
                documents
                    .snapshot(*id)
                    .is_some_and(|d| d.path.as_ref() == path.as_path())
            });
            if let Some(id) = open {
                self.remember_place_in(id, cx);
            }
        }
        self.open_document(
            &path,
            NavTarget::Position {
                line,
                column: None,
                expect: None,
            },
            cx,
        );
    }

    /// Shows the review's question of [모두 거절] in the shell; its answer goes back to the panel.
    /// A question the shell cannot show is answered "cancel" with a notice: nothing is discarded.
    pub(super) fn ask_reject_all(
        &mut self,
        panel: Entity<hbs_view_review::ReviewPanel>,
        prompt: &hbs_view_review::ReviewPrompt,
        cx: &mut Context<Self>,
    ) {
        let Some(shell) = self.shell.clone() else {
            panel.update(cx, |p, cx| p.answer_reject_all(&prompt.id, 0, cx));
            return;
        };
        if self.assist.review_answers.is_none() {
            let answers = panel.clone();
            self.assist.review_answers = Some(cx.subscribe(
                &shell,
                move |_, _, event: &hbs_shell::PromptEvent, cx| {
                    let hbs_shell::PromptEvent::Answered { id, choice } = event;
                    if id.starts_with(REJECT_ALL_PROMPT) {
                        answers.update(cx, |p, cx| p.answer_reject_all(id, *choice, cx));
                    }
                },
            ));
        }
        let asked = self.in_main_window(cx, |shell, window, cx| {
            shell.update(cx, |s, cx| {
                s.open_prompt(prompt.id.clone(), prompt.spec.clone(), window, cx)
            })
        });
        if !matches!(asked, Some(Ok(()))) {
            panel.update(cx, |p, cx| p.answer_reject_all(&prompt.id, 0, cx));
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Unavailable (could not open the question to reject all proposals)",
                        "쓸 수 없음(제안 모두 거절 확인 창을 열 수 없음)",
                    )
                },
                cx,
            );
        }
    }

    /// [찾아보기…] of an agent path in the settings window (contract change UXR-C4, `ux.md` 11):
    /// the system's open window for one file, after the make-safe key's warning while a bench is
    /// connected, as every path window of the app.
    pub(super) fn browse_agent_path(&mut self, key: SettingKey, cx: &mut Context<Self>) {
        if !self.before_path(super::bench::PathPurpose::AgentPath(key), cx) {
            self.agent_path_window(key, cx);
        }
    }

    /// The system's open window for the agent path `key`: the chosen file's path goes into the
    /// settings window's field and is written as typed; a window closed without a choice changes
    /// nothing. The app does not look the path up, run it, or read PATH.
    pub(super) fn agent_path_window(&mut self, key: SettingKey, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(hbs_ui::path_window::open_one(
            self.parts.look().language,
            hbs_ui::path_window::PathChoice::File,
        ));
        cx.spawn(async move |this, cx| {
            let chosen = match answer.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next().map(Ok),
                Ok(Ok(None)) => None,
                Ok(Err(_)) => Some(Err(UiPhrase::new(
                    "the system path window failed",
                    "시스템 경로 창이 실패함",
                ))),
                Err(_) => Some(Err(UiPhrase::new(
                    "the system path window gave no answer",
                    "시스템 경로 창이 답하지 않음",
                ))),
            };
            // `Err` only when the assembly is gone: nothing is left to take the path.
            let _ = this.update(cx, |this, cx| match chosen {
                None => {}
                Some(Ok(path)) => this.agent_path_chosen(key, &path, cx),
                Some(Err(why)) => this.translated_notice(
                    NoticeLevel::Warning,
                    move |lang| {
                        hbs_assist::unavailable(crate::text::model_language(lang), why.text(lang))
                    },
                    cx,
                ),
            });
        })
        .detach();
    }

    /// The path the window chose for `key`: into the settings window's field, written as typed.
    /// A path that is not Unicode text cannot be written in the settings file: a notice says so
    /// and nothing is written.
    fn agent_path_chosen(
        &mut self,
        key: SettingKey,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) {
        let Some(text) = path.to_str().map(str::to_owned) else {
            let shown = path.display().to_string();
            self.translated_notice(
                NoticeLevel::Warning,
                move |lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "Not stored: the chosen path is not Unicode text: {shown}",
                        "저장하지 못함: 고른 경로가 유니코드 글이 아님: {shown}"
                    )
                },
                cx,
            );
            return;
        };
        let (Some(handle), Some(view)) = (self.settings_window, self.settings_view.clone()) else {
            // The settings window closed meanwhile: written as its field would write it.
            let written = self.models.settings.update(cx, |s, cx| {
                s.set(
                    key,
                    hbs_workspace::SettingValue::Path(std::sync::Arc::from(text.as_str())),
                    cx,
                )
            });
            if let Err(error) = written {
                let refusal = hbs_view_settings::field_refusal(&error);
                self.translated_notice(
                    NoticeLevel::Warning,
                    move |lang| hbs_view_settings::refused_text_in(lang, &refusal),
                    cx,
                );
            }
            return;
        };
        let _ = handle.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| view.browsed(key, &text, window, cx))
        });
    }

    /// The path of the attachment `id` the review's file is of: its open document's, or the
    /// unopened file's.
    fn attachment_path(&self, id: AttachmentId, cx: &App) -> Option<std::path::PathBuf> {
        self.assist_target_path(id, cx)
    }
}
