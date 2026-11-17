//! Source panel: one physical line per virtual item, one shared document history.
// GPUI API references: zed-industries/zed e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/{app.rs,platform.rs,app/context.rs,window.rs}. Apache-2.0.
// Implementation and test scaffolding follow the existing hbs_ui contracts;
// see ../NOTICE.md and ../LICENSE-GPUI-APACHE.
mod lines;
mod render;
#[cfg(test)]
mod tests;
mod view;

use gpui::{App, AppContext, Entity, KeyBinding, PathPromptOptions, Window, actions};
use hbs_project::workspace::{Workspace, WorkspaceError};
pub use view::{DrawnLine, SourceView};

pub fn create(
    workspace: Entity<Workspace>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<SourceView> {
    // Until U7, both the shell and this panel use the kit's fixed defaults and
    // independent OS appearance observations. No settings or environment reads.
    let appearance = cx.new(|cx| hbs_ui::UiAppearance::defaults(window, cx));
    cx.new(|cx| SourceView::new(workspace, appearance, window, cx))
}

actions!(
    hbs_view_source,
    [
        EditLine,
        InsertAbove,
        InsertBelow,
        DeleteLine,
        MoveUp,
        MoveDown,
        Undo,
        Redo,
        Save,
        Reload
    ]
);

/// Install before the kit's final composition protection. These contexts are
/// absent while the source input is displayed (T064 v2 decision 8).
pub fn install_keymap(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("enter", EditLine, Some("SourceList")),
        KeyBinding::new("ctrl-enter", InsertBelow, Some("SourceCommands")),
        KeyBinding::new("ctrl-shift-enter", InsertAbove, Some("SourceCommands")),
        KeyBinding::new("ctrl-delete", DeleteLine, Some("SourceCommands")),
        KeyBinding::new("alt-up", MoveUp, Some("SourceCommands")),
        KeyBinding::new("alt-down", MoveDown, Some("SourceCommands")),
        KeyBinding::new("ctrl-z", Undo, Some("SourceCommands")),
        KeyBinding::new("ctrl-y", Redo, Some("SourceCommands")),
        KeyBinding::new("ctrl-s", Save, Some("SourceCommands")),
        KeyBinding::new("ctrl-shift-r", Reload, Some("SourceCommands")),
    ]);
}

/// App composition calls this from its menu. File IO stays in T061's service.
pub fn prompt_open(workspace: Entity<Workspace>, window: &mut Window, cx: &mut App) {
    let response = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some("파일 열기".into()),
    });
    window
        .spawn(cx, async move |cx| {
            let result = match response.await {
                Ok(Ok(None)) => return,
                Ok(Ok(Some(paths))) if paths.len() == 1 => Ok(paths[0].clone()),
                Ok(Ok(Some(_))) => Err(WorkspaceError::FilePicker(
                    "파일 하나를 골라야 합니다".into(),
                )),
                Ok(Err(error)) => Err(WorkspaceError::FilePicker(error.to_string())),
                Err(error) => Err(WorkspaceError::FilePicker(error.to_string())),
            };
            match result {
                Ok(path) => {
                    let task = workspace.update(cx, |workspace, cx| workspace.open_path(path, cx));
                    // Workspace publishes either the visible document or the cause.
                    let _ = task.await;
                }
                Err(error) => {
                    workspace.update(cx, |workspace, cx| workspace.report_open_error(error, cx));
                }
            }
        })
        .detach();
}
