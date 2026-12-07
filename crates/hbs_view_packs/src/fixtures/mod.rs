//! Test entry points use the same inputs and actions as the rendered controls.
use super::*;
pub fn report(panel: &PacksPanel) -> Option<Arc<PackReport>> {
    panel.report.clone()
}
pub fn choose(
    panel: &mut PacksPanel,
    folder: &str,
    interpreter: &str,
    w: &mut Window,
    cx: &mut Context<PacksPanel>,
) {
    let c = panel
        .controls
        .as_ref()
        .unwrap_or_else(|| panic!("pack panel controls not attached"));
    c.folder
        .update(cx, |e, cx| e.set_value(folder, w, cx))
        .unwrap_or_else(|error| panic!("fixture input: {error:?}"));
    c.interpreter
        .update(cx, |e, cx| e.set_value(interpreter, w, cx))
        .unwrap_or_else(|error| panic!("fixture input: {error:?}"));
}
pub fn identity(panel: &mut PacksPanel, id: &str, w: &mut Window, cx: &mut Context<PacksPanel>) {
    panel
        .controls
        .as_ref()
        .unwrap_or_else(|| panic!("pack panel controls not attached"))
        .id
        .update(cx, |e, cx| e.set_value(id, w, cx))
        .unwrap_or_else(|error| panic!("fixture input: {error:?}"));
}
pub fn activate(panel: &mut PacksPanel, op: Op, cx: &mut Context<PacksPanel>) {
    panel.request(op, cx);
}
/// Chooses the list's row of the pack `id`, as a click does.
pub fn select(panel: &mut PacksPanel, id: &str, cx: &mut Context<PacksPanel>) {
    let index = panel
        .rows
        .borrow()
        .iter()
        .position(|row| row.pack.is_some() && row.label.starts_with(id))
        .unwrap_or_else(|| panic!("no row of {id}"));
    panel
        .list
        .update(cx, |list, cx| list.select(index, cx))
        .unwrap_or_else(|error| panic!("fixture row: {error:?}"));
}
/// [Inspect folder] at the head of the details.
pub fn inspect_chosen(panel: &mut PacksPanel, cx: &mut Context<PacksPanel>) {
    panel.inspect_chosen(cx);
}
/// The message line the panel shows (an answer, a refusal with its reason, a wait), in the
/// panel's language now.
pub fn message(panel: &PacksPanel, cx: &App) -> Option<SharedString> {
    let lang = panel.look.read(cx).snapshot().language;
    panel
        .message_in(lang)
        .map(|text| SharedString::from(text.to_owned()))
}
/// The lines of the detail list, in its order.
pub fn details(panel: &PacksPanel) -> Vec<SharedString> {
    panel
        .detail
        .borrow()
        .iter()
        .map(|line| line.text.clone())
        .collect()
}
/// The labels of the rows the pack list shows, in its order (package AIC-F fix round 2: a test
/// holds an AI operation's `list_packs` against them).
pub fn rows(panel: &PacksPanel) -> Vec<SharedString> {
    panel
        .rows
        .borrow()
        .iter()
        .map(|item| item.label.clone())
        .collect()
}
/// The user pack place the assembly gave the panel (package PKG-HINT-G: an app test holds it to
/// the inputs' place).
pub fn user_pack_place(panel: &PacksPanel) -> Option<Arc<Path>> {
    panel.user_packs.clone()
}
/// Whether the field of the pack id to allow has the keyboard focus.
pub fn identity_focused(panel: &PacksPanel, w: &Window, cx: &App) -> bool {
    panel
        .controls
        .as_ref()
        .is_some_and(|c| c.id.focus_handle(cx).is_focused(w))
}
