//! The per-window composition handoff shared by single- and multiline inputs.
//! Registry entries retain weak entities only; a resolved handoff keeps its
//! source alive until the request has been delivered.
use gpui::{App, Context, EntityId, FocusHandle, Global, WeakEntity, Window, WindowId};
use std::{collections::HashMap, rc::Rc};

pub(crate) type AfterComposition = Box<dyn FnOnce(&mut Window, &mut App)>;

pub(crate) trait CompositionInput: Sized + 'static {
    fn input_focus(&self) -> &FocusHandle;
    fn blocks_composite_keys(&self) -> bool;
    fn request_handoff(&mut self, action: AfterComposition, cx: &mut Context<Self>);
}

type ResolveInput = Rc<dyn Fn(&Window, &App) -> Option<ActiveInput>>;
struct RegisteredInput {
    entity_id: EntityId,
    resolve: ResolveInput,
}

#[derive(Default)]
struct ActiveInputs(HashMap<WindowId, RegisteredInput>);
impl Global for ActiveInputs {}

type RequestHandoff = Rc<dyn Fn(AfterComposition, &mut App)>;
#[derive(Clone)]
pub(crate) struct ActiveInput {
    blocks: Rc<dyn Fn(&App) -> bool>,
    request: RequestHandoff,
}

impl ActiveInput {
    pub(crate) fn blocks(&self, cx: &App) -> bool {
        (self.blocks)(cx)
    }

    pub(crate) fn request(&self, action: AfterComposition, cx: &mut App) {
        (self.request)(action, cx);
    }
}

pub(crate) fn register_input<T: CompositionInput>(
    window: &Window,
    input: WeakEntity<T>,
    cx: &mut App,
) {
    if !cx.has_global::<ActiveInputs>() {
        cx.set_global(ActiveInputs::default());
    }
    let entity_id = input.entity_id();
    if cx
        .global::<ActiveInputs>()
        .0
        .get(&window.window_handle().window_id())
        .is_some_and(|registered| registered.entity_id == entity_id)
    {
        return;
    }
    let resolve = Rc::new(move |window: &Window, cx: &App| {
        let input = input.upgrade()?;
        if !input.read(cx).input_focus().is_focused(window) {
            return None;
        }
        let reader = input.clone();
        Some(ActiveInput {
            blocks: Rc::new(move |cx| reader.read(cx).blocks_composite_keys()),
            request: Rc::new(move |action, cx| {
                input.update(cx, |input, cx| input.request_handoff(action, cx));
            }),
        })
    });
    cx.global_mut::<ActiveInputs>().0.insert(
        window.window_handle().window_id(),
        RegisteredInput { entity_id, resolve },
    );
}

pub(crate) fn remove_input(window_id: WindowId, entity_id: EntityId, cx: &mut App) {
    if let Some(active) = cx.try_global::<ActiveInputs>()
        && active
            .0
            .get(&window_id)
            .is_some_and(|input| input.entity_id == entity_id)
    {
        cx.global_mut::<ActiveInputs>().0.remove(&window_id);
    }
}

pub(crate) fn active_input(
    window: &Window,
    cx: &App,
    excluding: Option<EntityId>,
) -> Option<ActiveInput> {
    let input = cx
        .try_global::<ActiveInputs>()?
        .0
        .get(&window.window_handle().window_id())?;
    if Some(input.entity_id) == excluding {
        return None;
    }
    (input.resolve)(window, cx)
}

pub(crate) fn after_composition(
    window: &mut Window,
    cx: &mut App,
    action: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    if let Some(input) = active_input(window, cx, None)
        && input.blocks(cx)
    {
        input.request(Box::new(action), cx);
    } else {
        action(window, cx);
    }
}
