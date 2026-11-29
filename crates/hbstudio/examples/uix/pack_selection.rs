//! Select a pack through its rendered list and wait for the adjacent Details list.
use super::{Result, wait_for};
use gpui::{AnyWindowHandle, App, AsyncApp, Entity, Focusable, Subscription, WeakEntity};
use hbs_ui::list::VirtualList;
use hbstudio::Assembly;
use std::{cell::RefCell, path::Path, rc::Rc};

pub(super) struct PackLists {
    lists: Rc<RefCell<Vec<WeakEntity<VirtualList>>>>,
    _subscription: Subscription,
}

impl PackLists {
    pub(super) fn observe(cx: &App) -> Self {
        let lists = Rc::new(RefCell::new(Vec::new()));
        let created = lists.clone();
        let subscription = cx.observe_new(move |_: &mut VirtualList, _, cx| {
            created.borrow_mut().push(cx.weak_entity());
        });
        Self {
            lists,
            _subscription: subscription,
        }
    }

    pub(super) async fn select(
        self,
        app: &Entity<Assembly>,
        window: AnyWindowHandle,
        project: &Path,
        cx: &mut AsyncApp,
    ) -> Result<()> {
        let panel = app
            .read_with(cx, |a, _| a.packs_panel())
            .ok_or("Missing pack manager")?;
        let shell = app.read_with(cx, |a, _| a.shell()).ok_or("Missing shell")?;
        let (packs, details) = window
            .update(cx, |_, w, cx| {
                // The center region contains only the active panel. Use its rendered focus tree to
                // get the manager's two kit lists, independent of construction order or geometry.
                shell
                    .update(cx, |s, cx| {
                        s.activate_panel("hbstudio.panel.packs", true, w, cx)
                    })
                    .map_err(|e| format!("Focusing pack manager: {e:?}"))?;
                w.draw(cx).clear(cx);
                let center = w.focused(cx).ok_or("Missing pack manager region focus")?;
                let picker = panel.read(cx).focus_handle(cx);
                let mut children = self
                    .lists
                    .borrow()
                    .iter()
                    .filter_map(WeakEntity::upgrade)
                    .filter(|list| center.contains(&list.read(cx).focus_handle(cx), w))
                    .collect::<Vec<_>>();
                let index = children
                    .iter()
                    .position(|list| list.read(cx).focus_handle(cx) == picker)
                    .ok_or("Missing pack manager list")?;
                let packs = children.remove(index);
                let [details] = children.as_slice() else {
                    return Err("Expected one Details list in the active pack manager".to_owned());
                };
                if details.read(cx).count() != 0 {
                    return Err("Expected empty Details before choosing a pack".to_owned());
                }
                Ok((packs, details.clone()))
            })
            .map_err(|e| e.to_string())??;
        drop(self);
        let index = wait_for("standard pack row", cx, |cx| {
            let registry = app.read(cx).models().registries()?.read(cx).state();
            let hbs_workspace::RegistryState::Ready(ready) = registry.as_ref() else {
                return None;
            };
            // The manager lists each pack location in registry order, followed by diagnostics.
            let index = ready
                .snapshot()
                .registry
                .packs()
                .iter()
                .flat_map(|pack| pack.places.iter().map(move |_| pack.id.as_str()))
                .position(|id| id == "std")?;
            (index < packs.read(cx).count()).then_some(index)
        })
        .await?;
        packs
            .update(cx, |list, cx| list.select(index, cx))
            .map_err(|e| format!("Selecting the standard pack: {e:?}"))?;
        let folder = project
            .parent()
            .ok_or("Missing capture workspace")?
            .join("packs/std");
        wait_for("chosen standard pack and its painted Details", cx, |cx| {
            let pack = panel.read(cx).selected(cx)?;
            let registry = app.read(cx).models().registries()?.read(cx);
            (pack.id.as_str() == "std"
                && pack
                    .places
                    .iter()
                    .any(|place| registry.pack_folder(pack, *place).as_ref() == Some(&folder))
                && details.read(cx).count() > 0
                && !details.read(cx).frame().painted.is_empty())
            .then_some(())
        })
        .await
    }
}
