//! Pack manager projection. A selection is tied to the digest shown to the user.
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, Render, SharedString, Window, div,
    prelude::*,
};
use hbs_catalog::{PackEntry, RegistrySnapshot};
use hbs_ui::{UiAppearance, list::VirtualList};
use std::{cell::RefCell, rc::Rc, sync::Arc};

pub struct PacksPanel {
    list: Entity<VirtualList>,
    rows: Rc<RefCell<Arc<[SharedString]>>>,
    registry: Option<Arc<RegistrySnapshot>>,
}
impl PacksPanel {
    pub fn new(look: Entity<UiAppearance>, tab: isize, cx: &mut Context<Self>) -> Self {
        let rows = Rc::new(RefCell::new(Arc::<[SharedString]>::default()));
        let visible = rows.clone();
        let list = cx.new(|cx| {
            VirtualList::new(
                0,
                "표시할 팩 없음",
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
            registry: None,
        }
    }
    pub fn set_registry(&mut self, registry: Arc<RegistrySnapshot>, cx: &mut Context<Self>) {
        if self
            .registry
            .as_ref()
            .is_some_and(|old| Arc::ptr_eq(old, &registry))
        {
            return;
        }
        let rows: Vec<SharedString> = registry
            .registry
            .packs()
            .iter()
            .map(|pack| {
                format!(
                    "{} {} · {} · {}",
                    pack.id.as_str(),
                    pack.version,
                    pack.state.as_str(),
                    pack.license
                )
                .into()
            })
            .collect();
        let count = rows.len();
        *self.rows.borrow_mut() = rows.into();
        self.registry = Some(registry);
        self.list.update(cx, |list, cx| list.set_count(count, cx));
        cx.notify();
    }
    pub fn selected(&self, cx: &App) -> Option<&PackEntry> {
        self.registry
            .as_ref()?
            .registry
            .packs()
            .get(self.list.read(cx).selected()?)
    }
}
impl Focusable for PacksPanel {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.list.focus_handle(cx)
    }
}
impl Render for PacksPanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.list.clone()
    }
}
