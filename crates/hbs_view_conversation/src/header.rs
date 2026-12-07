//! Panel header menus use the same actions as the conversation commands.
use super::*;
use hbs_ui::menu::{Menu, MenuEntry, MenuSelected};

pub(super) struct Controls {
    provider: Entity<Menu>,
    more: Entity<Menu>,
    title: SharedString,
    _events: [gpui::Subscription; 2],
}

struct Header {
    panel: Entity<ConversationPanel>,
    _updates: gpui::Subscription,
}
impl Render for Header {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.panel.update(cx, |panel, cx| panel.tools(cx))
    }
}

fn entry(title: &str, reason: Option<SharedString>) -> MenuEntry {
    let item = MenuEntry::new(title.to_owned());
    if let Some(reason) = reason {
        item.clone().disabled(reason).unwrap_or(item)
    } else {
        item
    }
}

impl ConversationPanel {
    /// Current session actions for the host's More menu.
    pub fn more_entries(&self, cx: &gpui::App) -> Vec<MenuEntry> {
        self.header
            .as_ref()
            .map_or_else(Vec::new, |header| header.more.read(cx).entries().to_vec())
    }
    pub fn choose_more(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        match index {
            0 => self.open_options(window, cx),
            1 => cx.emit(ConversationAction::ChooseAttachments),
            2 => cx.emit(ConversationAction::Close),
            // The closed conversations of this run (ADR 0072).
            3 => {
                self.open_closed_list(window, cx);
            }
            _ => {}
        }
    }
    pub fn header_tools(&mut self, cx: &mut Context<Self>) -> gpui::AnyView {
        self.docked_header = true;
        let panel = cx.entity();
        cx.notify();
        cx.new(|cx| Header {
            _updates: cx.observe(&panel, |_, _, cx| cx.notify()),
            panel,
        })
        .into()
    }
    pub(super) fn refresh_header(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let frame = self.frame(cx);
        let lang = self.appearance.read(cx).snapshot().language;
        let active = match frame.phase {
            Phase::Ready(a) | Phase::Prompt(a) | Phase::Cancelling(a) | Phase::Opening(a) => {
                Some(a)
            }
            Phase::Confirm { ref preview, .. } => Some(preview.agent()),
            _ => None,
        };
        let title: SharedString = match active {
            Some(Agent::Claude) => "Claude",
            Some(Agent::Codex) => "Codex",
            Some(Agent::Copilot) => "Copilot",
            None => lang.label("Agent", "에이전트"),
        }
        .into();
        let can_choose = matches!(frame.phase, Phase::Closed | Phase::Unavailable(_));
        let choose_reason = (!can_choose).then(|| {
            lang.label(
                "Close the current conversation first",
                "현재 대화를 먼저 닫으세요",
            )
            .into()
        });
        let providers = Agent::ALL
            .into_iter()
            .zip(["Claude", "Codex", "Copilot"])
            .map(|(agent, label)| {
                let why = self
                    .model
                    .read(cx)
                    .unavailable_agent(agent)
                    .map(|r| r.unavailable(domain_language(lang)).into())
                    .or_else(|| choose_reason.clone());
                entry(label, why)
            })
            .collect();
        let ready = matches!(frame.phase, Phase::Ready(_));
        // A session that ended keeps its history; what sends is off with that reason (ADR 0072).
        let ended = matches!(frame.phase, Phase::Closed | Phase::Unavailable(_));
        let busy = (!ready).then(|| {
            if ended {
                unavailable(lang, word(lang, hbs_assist::StatusWord::AgentClosed)).into()
            } else {
                lang.label(
                    "No conversation ready for input",
                    "입력할 수 있는 대화 없음",
                )
                .into()
            }
        });
        let closed = self.model.read(cx).closed_conversations();
        let config=frame.config.as_deref().is_some_and(|opts|opts.iter().any(|o|matches!(&o.control,hbs_assist::acp::ConfigControl::Select{choices,..} if !choices.is_empty())));
        let options = vec![
            entry(
                lang.label("Session options", "세션 선택지"),
                busy.clone().or_else(|| {
                    (!config).then(|| {
                        lang.label(
                            "No session choices were advertised",
                            "제공된 세션 선택지가 없음",
                        )
                        .into()
                    })
                }),
            ),
            entry(lang.label("Attachments", "첨부"), busy),
            entry(
                lang.label("Close conversation", "대화 닫기"),
                matches!(frame.phase, Phase::Closed | Phase::Closing)
                    .then(|| lang.label("No open conversation", "열린 대화 없음").into()),
            ),
            entry(
                lang.label(OPEN_CLOSED_ITEM.english, OPEN_CLOSED_ITEM.korean),
                closed.conversations.is_empty().then(|| {
                    unavailable(
                        lang,
                        lang.label(
                            NO_CLOSED_CONVERSATION.english,
                            NO_CLOSED_CONVERSATION.korean,
                        ),
                    )
                    .into()
                }),
            ),
        ];
        if let Some(h) = &self.header
            && h.title == title
        {
            if h.provider.read(cx).entries() != providers {
                h.provider
                    .update(cx, |m, cx| m.set_entries(providers, window, cx));
            }
            if h.more.read(cx).entries() != options {
                h.more
                    .update(cx, |m, cx| m.set_entries(options, window, cx));
            }
            return;
        }
        let provider = cx.new(|cx| {
            Menu::new(title.clone(), providers, self.appearance.clone(), 0, cx)
                .with_fitted_trigger()
        });
        let more = cx.new(|cx| {
            Menu::new("더 보기", options, self.appearance.clone(), 2, cx)
                .with_english("More")
                .with_trigger_icon(hbs_ui::icons::Icon::More)
        });
        let events = [
            cx.subscribe(&provider, |v, _, e: &MenuSelected, cx| {
                if matches!(v.frame(cx).phase, Phase::Closed | Phase::Unavailable(_))
                    && let Some(agent) = Agent::ALL.get(e.index)
                {
                    cx.emit(ConversationAction::Choose(*agent));
                }
            }),
            cx.subscribe_in(&more, window, |v, _, e: &MenuSelected, w, cx| {
                v.choose_more(e.index, w, cx)
            }),
        ];
        self.header = Some(Controls {
            title,
            provider,
            more,
            _events: events,
        });
    }
    pub(super) fn tools(&self, cx: &Context<Self>) -> gpui::AnyElement {
        let Some(h) = &self.header else {
            return div().into_any_element();
        };
        let lang = self.appearance.read(cx).snapshot().language;
        let can_choose = matches!(self.frame(cx).phase, Phase::Closed | Phase::Unavailable(_));
        let provider = h.provider.clone();
        div()
            .flex()
            .items_center()
            .child(h.provider.clone())
            .child(
                Button::new(
                    "new-conversation",
                    lang.label("New conversation", "새 대화"),
                    &self.buttons[3],
                    self.appearance.clone(),
                )
                .icon_only(hbs_ui::icons::Icon::Add)
                .disabled_reason((!can_choose).then(|| {
                    lang.label(
                        "Close the current conversation first",
                        "현재 대화를 먼저 닫으세요",
                    )
                    .into()
                }))
                .on_activate(move |w, cx| provider.update(cx, |m, cx| m.toggle(w, cx))),
            )
            .when(!self.docked_header, |row| row.child(h.more.clone()))
            .into_any_element()
    }
}
