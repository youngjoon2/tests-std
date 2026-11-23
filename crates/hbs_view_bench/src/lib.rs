//! The bench panel projects engine observations outside paint (contract 38).
mod rows;
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString,
    Window, div, prelude::*,
};
use hbs_station::{BenchObservation, BenchSnapshot, Station, StationEvent, status_text};
use hbs_ui::{
    UiAppearance,
    tree::{Tree, TreeEvent, TreeFrame},
};
use rows::Rows;
use std::{collections::HashSet, rc::Rc, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchAction {
    Setup,
    Discover,
    Connect,
    Arm,
    Keep,
    MakeSafe,
    IssuePermit,
}
pub struct BenchPanel {
    tree: Entity<Tree>,
    report: Option<Arc<BenchObservation>>,
    collapsed: Arc<HashSet<SharedString>>,
    projection: Rc<()>,
    status: SharedString,
}
impl EventEmitter<BenchAction> for BenchPanel {}
impl Focusable for BenchPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.tree.focus_handle(cx)
    }
}
impl BenchPanel {
    pub fn new(
        station: Entity<Station>,
        look: Entity<UiAppearance>,
        tab_index: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        let tree = cx.new(|cx| Tree::new("표시할 장비 없음", look, tab_index, cx));
        cx.subscribe(&tree, |panel, _, event: &TreeEvent, cx| {
            if let TreeEvent::ToggleRequested { id, expand } = event {
                let collapsed = Arc::make_mut(&mut panel.collapsed);
                if *expand {
                    collapsed.remove(id);
                } else {
                    collapsed.insert(id.clone());
                }
                panel.project(cx);
            }
        })
        .detach();
        let mut panel = Self {
            tree,
            report: None,
            collapsed: Arc::default(),
            projection: Rc::new(()),
            status: "".into(),
        };
        panel.refresh(&station.read(cx).snapshot().bench, cx);
        cx.subscribe(&station, |panel, _, event: &StationEvent, cx| {
            if let StationEvent::Changed(snapshot) = event {
                panel.refresh(&snapshot.bench, cx);
            }
        })
        .detach();
        panel
    }
    fn refresh(&mut self, snapshot: &BenchSnapshot, cx: &mut Context<Self>) {
        self.status = if snapshot.stale {
            "낡음 · 상태 알 수 없음".into()
        } else if let Some(r) = &snapshot.observation {
            if r.closed {
                "연결 안 됨".into()
            } else {
                status_text(&r.state).into_owned().into()
            }
        } else {
            "연결 안 됨".into()
        };
        let changed = match (&self.report, &snapshot.observation) {
            (Some(old), Some(new)) => !Arc::ptr_eq(old, new),
            (None, None) => false,
            _ => true,
        };
        if changed {
            self.report = snapshot.observation.clone();
            self.project(cx);
        }
        cx.notify();
    }
    fn project(&mut self, cx: &mut Context<Self>) {
        let stamp = Rc::new(());
        self.projection = stamp.clone();
        let report = self.report.clone();
        let collapsed = self.collapsed.clone();
        let work = cx.background_spawn(async move { Rows::prepare(report.as_deref(), &collapsed) });
        cx.spawn(async move |this, cx| {
            let rows = work.await;
            let _ = this.update(cx, |panel, cx| {
                if Rc::ptr_eq(&stamp, &panel.projection) {
                    panel
                        .tree
                        .update(cx, |tree, cx| tree.set_source(Rc::new(rows), cx));
                }
            });
        })
        .detach();
    }
    pub fn frame(&self, cx: &App) -> TreeFrame {
        self.tree.read(cx).frame()
    }
    pub fn status(&self) -> &str {
        &self.status
    }
}
impl Render for BenchPanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.status.clone())
            .child(div().flex_1().min_h_0().child(self.tree.clone()))
    }
}
