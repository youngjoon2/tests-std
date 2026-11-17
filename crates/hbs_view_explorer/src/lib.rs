//! Explorer UI. IO and document ownership remain in hbs_project.
mod data;
mod navigation;
mod render;
#[cfg(test)]
mod tests;
mod view;

use gpui::{App, AppContext, Entity, KeyBinding, PathPromptOptions, Window, actions};
use hbs_project::workspace::Workspace;
pub use view::ExplorerView;

actions!(
    hbs_view_explorer,
    [
        OpenFolder,
        Refresh,
        Activate,
        Expand,
        Collapse,
        CloseDocument,
        Cancel
    ]
);

pub const KEYMAP: &[(&str, &str)] = &[
    ("ctrl-shift-o", "Explorer"),
    ("ctrl-r", "Explorer"),
    ("enter", "ExplorerList"),
    ("right", "ExplorerTree"),
    ("left", "ExplorerTree"),
    ("delete", "ExplorerDocuments"),
    ("escape", "ExplorerConfirmation"),
];

pub fn install_keymap(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-shift-o", OpenFolder, Some("Explorer")),
        KeyBinding::new("ctrl-r", Refresh, Some("Explorer")),
        KeyBinding::new("enter", Activate, Some("ExplorerList")),
        KeyBinding::new("right", Expand, Some("ExplorerTree")),
        KeyBinding::new("left", Collapse, Some("ExplorerTree")),
        KeyBinding::new("delete", CloseDocument, Some("ExplorerDocuments")),
        KeyBinding::new("escape", Cancel, Some("ExplorerConfirmation")),
    ]);
}

pub fn create(
    workspace: Entity<Workspace>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ExplorerView> {
    let appearance = cx.new(|cx| hbs_ui::UiAppearance::defaults(window, cx));
    cx.new(|cx| ExplorerView::new(workspace, appearance, window, cx))
}

/// Menu and panel share this picker and Workspace's read/confirm/replace flow.
pub fn prompt_open(workspace: Entity<Workspace>, window: &mut Window, cx: &mut App) {
    let response = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some("폴더 열기".into()),
    });
    window
        .spawn(cx, async move |cx| {
            let result = match response.await {
                Ok(Ok(None)) => return,
                Ok(Ok(Some(paths))) if paths.len() == 1 => Ok(paths[0].clone()),
                Ok(Ok(Some(_))) => Err("폴더 하나를 골라야 합니다".to_owned()),
                Ok(Err(error)) => Err(error.to_string()),
                Err(error) => Err(error.to_string()),
            };
            match result {
                Ok(path) => {
                    workspace
                        .update(cx, |w, cx| w.prepare_folder(path, cx))
                        .await;
                }
                Err(reason) => {
                    workspace.update(cx, |w, cx| w.report_folder_error(reason, cx));
                }
            }
        })
        .detach();
}
