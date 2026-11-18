// GPUI application/window APIs: pinned Apache-2.0 sources in ../NOTICE.md.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod assembly;
#[cfg(test)]
mod assembly_tests;
mod close;
mod settings_window;
#[cfg(test)]
mod tests;

use assembly::initialize_workspace;
use gpui::{App, AppContext, Entity, SharedString, Subscription, Task, WindowHandle};
use hbs_project::{
    connection::ConnectionService,
    knowledge::KnowledgeSupply,
    settings::{SettingsCommand, SettingsLocations, SettingsService, known_folders},
    workspace::Workspace,
};
use hbs_shell::Shell;
use std::{cell::Cell, process::ExitCode, rc::Rc};

fn main() -> ExitCode {
    let failed = Rc::new(Cell::new(false));
    let startup_failed = failed.clone();
    // The platform constructor reports initialization failure through panic.
    gpui_platform::application().run(move |cx| {
        let locations = cx.background_executor().spawn(async { known_folders() });
        let workspace = cx.new(|_| Workspace::default());
        let startup = initialize(
            cx,
            locations,
            workspace,
            KnowledgeSupply::new,
            ConnectionService::new,
            |cx| cx.quit(),
        );
        cx.spawn(async move |cx| {
            if let Err(error) = startup.await {
                eprintln!("hbstudio: {error}");
                startup_failed.set(true);
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
    if failed.get() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

type Started = (WindowHandle<Shell>, Entity<close::CloseGuard>);

/// Locations are resolved on the background executor in production; tests pass
/// isolated target directories through the same startup and Reload sequence.
fn initialize(
    cx: &mut App,
    locations: impl std::future::Future<Output = SettingsLocations> + 'static,
    workspace: Entity<Workspace>,
    supply: impl FnOnce(
        Entity<SettingsService>,
        Entity<Workspace>,
        &mut gpui::Context<KnowledgeSupply>,
    ) -> KnowledgeSupply
    + 'static,
    connection: impl FnOnce(
        Entity<SettingsService>,
        Entity<Workspace>,
        Entity<KnowledgeSupply>,
        &SettingsLocations,
        &mut gpui::Context<ConnectionService>,
    ) -> ConnectionService
    + 'static,
    quit: impl FnMut(&mut App) + 'static,
) -> Task<Result<Started, String>> {
    cx.spawn(async move |cx| {
        let locations = locations.await;
        let (settings, reload) = cx.update(|cx| {
            let settings = cx.new(|cx| SettingsService::new(locations.clone(), cx));
            let reload = settings.read(cx).submit(SettingsCommand::Reload);
            (settings, reload)
        });
        // File/location errors are published snapshots, not startup failure.
        // Completion follows foreground publication, before any window exists.
        reload.await.map_err(|e| e.to_string())?;
        cx.update(|cx| {
            let knowledge = cx.new(|cx| supply(settings.clone(), workspace.clone(), cx));
            let connection = cx.new(|cx| {
                connection(
                    settings.clone(),
                    workspace.clone(),
                    knowledge.clone(),
                    &locations,
                    cx,
                )
            });
            initialize_workspace(cx, workspace, settings, knowledge, connection, quit)
        })
    })
}

/// Connect prepared model names to the shell setter, only on model changes.
fn connect_title(
    workspace: &Entity<Workspace>,
    cx: &mut App,
    mut set_title: impl FnMut(Option<SharedString>, Option<SharedString>, &mut App) + 'static,
) -> Subscription {
    cx.observe(workspace, move |workspace, cx| {
        let workspace = workspace.read(cx);
        let name = |path: &std::path::Path| -> SharedString {
            path.file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned()
                .into()
        };
        let folder = workspace.project().map(|p| name(p.read(cx).root()));
        let file = workspace
            .visible()
            .map(|d| name(d.read(cx).snapshot().disk.path()));
        set_title(folder, file, cx);
    })
}
