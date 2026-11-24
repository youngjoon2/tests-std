use super::*;
use hbs_assist::acp::ConfigControl;
use hbs_ui::picker::{Picker, PickerEvent, PickerItem, match_label};

/// The picker IDs are local to this opening. Events are checked against the
/// exact option snapshot which supplied them before sending peer-owned values.
pub(super) struct Options {
    pub(super) picker: Entity<Picker>,
    pub(super) basis: Arc<[hbs_assist::acp::ConfigOption]>,
    map: Vec<(usize, usize)>,
}
impl ConversationPanel {
    pub(super) fn open_options(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let frame = self.frame(cx);
        let Some(basis) = frame.config.clone() else {
            return;
        };
        if !matches!(frame.phase, Phase::Ready(_)) {
            return;
        }
        let language = self.appearance.read(cx).snapshot().language;
        let view = self.appearance.clone();
        let picker = cx.new(|cx| {
            Picker::new(
                view,
                language.label("Session options", "세션 선택지"),
                language.label("No matching options", "일치하는 선택지 없음"),
                6,
                window,
                cx,
            )
        });
        cx.subscribe_in(
            &picker,
            window,
            |this: &mut Self, source, event, window, cx| {
                if !this.options.as_ref().is_some_and(|o| o.picker == *source) {
                    return;
                }
                match event {
                    PickerEvent::Confirmed { index, .. } => {
                        let Some(opened) = this.options.as_ref() else {
                            return;
                        };
                        let frame = this.frame(cx);
                        if !matches!(frame.phase, Phase::Ready(_))
                            || !frame
                                .config
                                .as_ref()
                                .is_some_and(|current| Arc::ptr_eq(current, &opened.basis))
                        {
                            return;
                        }
                        if let Some(&(opt, choice)) = opened.map.get(*index) {
                            let opt = &opened.basis[opt];
                            if let ConfigControl::Select { choices, .. } = &opt.control
                                && let Some(choice) = choices.get(choice)
                            {
                                cx.emit(ConversationAction::SetOption(
                                    opt.id.clone(),
                                    choice.value.clone(),
                                ));
                            }
                        }
                        this.options = None;
                        this.buttons[2].focus(window, cx);
                        cx.notify();
                    }
                    PickerEvent::QueryChanged(q) => this.filter_options(q, cx),
                    PickerEvent::Dismissed => {
                        this.options = None;
                        this.buttons[2].focus(window, cx);
                        cx.notify();
                    }
                    PickerEvent::Rejected(e) => cx.emit(ConversationAction::Rejected(
                        crate::ConversationRefusal::Input(*e),
                    )),
                    PickerEvent::RenderFailed(e) => {
                        cx.emit(ConversationAction::InputRefused(e.clone()))
                    }
                }
            },
        )
        .detach();
        self.options = Some(Options {
            picker: picker.clone(),
            basis,
            map: Vec::new(),
        });
        self.filter_options("", cx);
        picker.read(cx).focus_handle(cx).focus(window, cx);
        cx.notify();
    }
    fn filter_options(&mut self, q: &str, cx: &mut Context<Self>) {
        let Some(opened) = self.options.as_mut() else {
            return;
        };
        let mut items = Vec::new();
        let mut map = Vec::new();
        for (i, option) in opened.basis.iter().enumerate() {
            let ConfigControl::Select { choices, current } = &option.control else {
                continue;
            };
            for (j, choice) in choices.iter().enumerate() {
                let label = format!("{} · {}", option.name, choice.name);
                let Some(found) = match_label(q, &label) else {
                    continue;
                };
                let mut item = PickerItem::new(format!("{i}/{j}"), label);
                item.matches = found.ranges;
                item.detail = choice
                    .description
                    .clone()
                    .or_else(|| choice.group.clone())
                    .map(Into::into);
                if *current == choice.value {
                    item.hint = Some("✓".into());
                }
                items.push(item);
                map.push((i, j));
            }
        }
        match opened.picker.update(cx, |p, cx| p.set_items(q, items, cx)) {
            Ok(true) => opened.map = map,
            Ok(false) => {}
            Err(e) => {
                opened.map.clear();
                cx.emit(ConversationAction::Rejected(
                    crate::ConversationRefusal::Picker(e),
                ));
            }
        }
    }
}
