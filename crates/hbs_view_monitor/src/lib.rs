//! The monitor view consumes the station's last observation. No timers or equipment IO.
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, Render, SharedString, Window, div,
    prelude::*,
};
use hbs_station::monitor::MonitorSnapshot;
use hbs_ui::{UiAppearance, list::VirtualList};
use std::{cell::RefCell, rc::Rc, sync::Arc};

pub struct MonitorPanel {
    list: Entity<VirtualList>,
    rows: Rc<RefCell<Arc<[SharedString]>>>,
    snapshot: Arc<MonitorSnapshot>,
}
impl MonitorPanel {
    pub fn new(look: Entity<UiAppearance>, tab: isize, cx: &mut Context<Self>) -> Self {
        let rows = Rc::new(RefCell::new(Arc::<[SharedString]>::default()));
        let visible = rows.clone();
        let list = cx.new(|cx| {
            VirtualList::new(
                0,
                "표시할 관측 없음",
                look,
                tab,
                move |index, _, _, _| {
                    div()
                        .children(visible.borrow().get(index).cloned())
                        .into_any_element()
                },
                cx,
            )
        });
        Self {
            list,
            rows,
            snapshot: Arc::default(),
        }
    }
    pub fn set_snapshot(&mut self, snapshot: Arc<MonitorSnapshot>, cx: &mut Context<Self>) {
        if Arc::ptr_eq(&self.snapshot, &snapshot) {
            return;
        }
        let rows: Vec<SharedString> = snapshot
            .batches
            .iter()
            .flat_map(|b| b.readings.iter())
            .map(|reading| {
                format!(
                    "{}.{} · {} · {} · {}",
                    reading.role,
                    reading.reading,
                    match &reading.origin {
                        hbs_station::Known::Known(v) => v.as_str(),
                        hbs_station::Known::Unrecognized(raw) => raw.as_str(),
                    },
                    match &reading.source {
                        hbs_station::Known::Known(v) => v.as_str(),
                        hbs_station::Known::Unrecognized(raw) => raw.as_str(),
                    },
                    match &reading.clock {
                        hbs_station::Known::Known(v) => v.as_str(),
                        hbs_station::Known::Unrecognized(raw) => raw.as_str(),
                    }
                )
                .into()
            })
            .chain(
                snapshot
                    .batches
                    .iter()
                    .flat_map(|b| b.console.iter())
                    .map(|line| SharedString::from(line.to_string())),
            )
            .collect();
        let count = rows.len();
        *self.rows.borrow_mut() = rows.into();
        self.snapshot = snapshot;
        self.list.update(cx, |list, cx| list.set_count(count, cx));
        cx.notify();
    }
    pub fn snapshot(&self) -> &Arc<MonitorSnapshot> {
        &self.snapshot
    }
}
impl Focusable for MonitorPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.list.focus_handle(cx)
    }
}
impl Render for MonitorPanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.list.clone()
    }
}
