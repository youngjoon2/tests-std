use gpui::{Entity, Subscription, VisualTestContext};
use hbs_schema::language::LocalizedText;
use hbs_text::{LineId, TextDocument};
use hbs_workspace::{DocumentId, NavLineEvent, NavRequestId, Navigator, NavigatorEvent};
use std::{
    cell::{Cell, RefCell},
    path::Path,
    rc::Rc,
    sync::Arc,
};

#[derive(Clone)]
pub(super) struct Request {
    pub number: NavRequestId,
    pub path: Arc<Path>,
    pub recorded: Arc<TextDocument>,
    pub line: u32,
}

pub(super) struct Probe {
    navigator: Entity<Navigator>,
    pub requests: Rc<RefCell<Vec<Request>>>,
    pub ordinary: Rc<Cell<usize>>,
    _subscriptions: [Subscription; 2],
}

impl Probe {
    pub fn new(navigator: Entity<Navigator>, cx: &mut VisualTestContext) -> Self {
        let requests = Rc::new(RefCell::new(Vec::new()));
        let ordinary = Rc::new(Cell::new(0));
        let sink = requests.clone();
        let count = ordinary.clone();
        let subscriptions = cx.update(|_, cx| {
            [
                cx.subscribe(&navigator, move |_, e: &NavLineEvent, _| {
                    if let NavLineEvent::Requested {
                        number,
                        path,
                        recorded,
                        line,
                    } = e
                    {
                        sink.borrow_mut().push(Request {
                            number: *number,
                            path: path.clone(),
                            recorded: recorded.clone(),
                            line: *line,
                        });
                    }
                }),
                cx.subscribe(&navigator, move |_, e: &NavigatorEvent, _| {
                    if let NavigatorEvent::Requested(_) = e {
                        count.set(count.get() + 1);
                    }
                }),
            ]
        });
        Self {
            navigator,
            requests,
            ordinary,
            _subscriptions: subscriptions,
        }
    }

    pub fn answer(
        &self,
        number: NavRequestId,
        result: Result<(DocumentId, LineId), LocalizedText>,
        v: &mut VisualTestContext,
    ) {
        v.update(|_, cx| {
            self.navigator
                .update(cx, |n, cx| n.answer_line(number, result, cx))
        });
    }
}

/// A refused line answer, `english` and `korean`.
pub(super) fn refused(english: &str, korean: &str) -> LocalizedText {
    LocalizedText {
        english: english.to_owned(),
        korean: korean.to_owned(),
    }
}
