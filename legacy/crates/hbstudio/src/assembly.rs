//! Composition only: services, factories and window lifetimes.
use crate::{Started, close, connect_title, settings_window};
use gpui::{App, AppContext, Entity, Global, Window, WindowHandle};
use hbs_project::{
    connection::ConnectionService,
    conversation::{ConversationService, launch::LaunchService},
    knowledge::KnowledgeSupply,
    run_control::RunControlService,
    settings::SettingsService,
    workspace::Workspace,
};
use hbs_shell::{Panel, PreparedLayout, Region, RegistrationError, Registry, Shell, StatusItem};
use hbs_ui::UiAppearance;
use hbs_view_settings::{SettingsAppearance, SettingsPanel, SettingsStatus};
use std::path::PathBuf;

pub(super) struct ConversationAssembly {
    pub service: Entity<ConversationService>,
    pub launch: Entity<LaunchService>,
    pub knowledge_executable: PathBuf,
}

pub(super) struct RunAssembly {
    pub connection: Entity<ConnectionService>,
    pub control: Entity<RunControlService>,
}

pub(super) struct Studio {
    pub settings: Entity<SettingsService>,
    pub main: Option<WindowHandle<Shell>>,
    pub settings_window: Option<WindowHandle<SettingsPanel>>,
    // Retain these even when all consuming panels are hidden.
    pub(super) _knowledge: Entity<KnowledgeSupply>,
    pub(super) _connection: Entity<ConnectionService>,
    pub(super) _run_control: Entity<RunControlService>,
    pub(super) _launch: Entity<LaunchService>,
    _appearance_link: Option<Entity<SettingsAppearance>>,
    #[cfg(test)]
    pub views: Views,
}
impl Global for Studio {}

#[cfg(test)]
#[derive(Default)]
pub(super) struct Views {
    pub appearance: Option<Entity<UiAppearance>>,
    pub source: Option<Entity<hbs_view_source::SourceView>>,
    pub explorer: Option<Entity<hbs_view_explorer::ExplorerView>>,
    pub diagram: Option<Entity<hbs_view_diagram::DiagramPanel>>,
    pub slot: Option<Entity<hbs_view_slot::SlotPanel>>,
    pub command: Option<Entity<hbs_view_command::CommandPanel>>,
    pub problems: Option<Entity<hbs_view_problems::ProblemsPanel>>,
    pub run: Option<Entity<hbs_view_run::RunPanel>>,
    pub settings: Option<Entity<SettingsStatus>>,
    pub knowledge: Option<Entity<hbs_view_knowledge::KnowledgeStatus>>,
    pub connection: Option<Entity<hbs_view_connection::ConnectionStatusView>>,
    pub conversation: Option<Entity<hbs_view_conversation::ConversationPanel>>,
}

pub(super) fn initialize_workspace(
    cx: &mut App,
    workspace: Entity<Workspace>,
    settings: Entity<SettingsService>,
    knowledge: Entity<KnowledgeSupply>,
    run: RunAssembly,
    conversation: ConversationAssembly,
    mut quit: impl FnMut(&mut App) + 'static,
) -> Result<Started, String> {
    hbs_shell::install_keymap(cx);
    hbs_view_source::install_keymap(cx);
    hbs_view_explorer::install_keymap(cx);
    hbs_view_slot::install_keymap(cx);
    hbs_view_diagram::install_diagram_keymap(cx);
    settings_window::install_keymap(cx);
    hbs_view_settings::install_keymap(cx);
    hbs_view_conversation::install_keymap(cx);
    // No app/view bindings may be registered after IME protection.
    hbs_ui::install_text_input_keymap(cx)?;
    let prepared = PreparedLayout::for_app(None, cx).map_err(|e| e.to_string())?;
    let close = cx.new(|_| {
        close::CloseGuard::new(
            workspace.clone(),
            conversation.service.clone(),
            run.control.clone(),
            run.connection.clone(),
        )
    });
    let close_handle = close.clone();
    cx.set_global(Studio {
        settings: settings.clone(),
        main: None,
        settings_window: None,
        _knowledge: knowledge.clone(),
        _connection: run.connection.clone(),
        _run_control: run.control.clone(),
        _launch: conversation.launch.clone(),
        _appearance_link: None,
        #[cfg(test)]
        views: Views::default(),
    });
    let main = cx
        .open_window(prepared.window_options(), move |window, cx| {
            window.set_window_title("hbstudio");
            close.update(cx, |guard, cx| guard.attach(window, cx));
            let native_close = close.clone();
            window.on_window_should_close(cx, move |window, cx| {
                native_close.update(cx, |guard, cx| guard.request(window, cx))
            });
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let link =
                cx.new(|cx| SettingsAppearance::new(settings.clone(), appearance.clone(), cx));
            cx.global_mut::<Studio>()._appearance_link = Some(link);
            #[cfg(test)]
            {
                cx.global_mut::<Studio>().views.appearance = Some(appearance.clone());
            }
            // Factories capture the window's actual appearance. Registration names
            // are static program constants; a duplicate is a programming error.
            let registry = match registry(
                workspace.clone(),
                settings,
                knowledge,
                run,
                conversation,
                appearance.clone(),
                close,
            ) {
                Ok(registry) => registry,
                Err(error) => panic!("invalid static hbstudio registrations: {error}"),
            };
            let shell = cx.new(|cx| Shell::new(registry, appearance, prepared, window, cx));
            let title_shell = shell.downgrade();
            connect_title(&workspace, cx, move |folder, file, cx| {
                let _ = title_shell.update(cx, |shell, cx| shell.set_title(folder, file, cx));
            })
            .detach();
            shell
        })
        .map_err(|e| format!("failed to open the main window: {e:#}"))?;
    cx.global_mut::<Studio>().main = Some(main);
    cx.on_window_closed(move |cx, id| {
        let studio = cx.global_mut::<Studio>();
        if studio
            .settings_window
            .is_some_and(|window| window.window_id() == id)
        {
            studio.settings_window = None;
        }
        if id == main.window_id() {
            studio.main = None;
            // A main-window close has already passed CloseGuard. The settings
            // draft is not a document and gets no second confirmation.
            if let Some(settings) = studio.settings_window.take() {
                cx.defer(move |cx| {
                    // It may have been closed independently before this defer.
                    let _ = settings.update(cx, |_, window, _| window.remove_window());
                });
            }
        }
        if cx.windows().is_empty() {
            quit(cx);
        }
    })
    .detach();
    Ok((main, close_handle))
}

fn registry(
    workspace: Entity<Workspace>,
    settings: Entity<SettingsService>,
    knowledge: Entity<KnowledgeSupply>,
    run: RunAssembly,
    conversation: ConversationAssembly,
    appearance: Entity<UiAppearance>,
    close: Entity<close::CloseGuard>,
) -> Result<Registry, RegistrationError> {
    let mut registry = Registry::default();
    let folder_workspace = workspace.clone();
    registry.add_menu("폴더 열기…", move |window, cx| {
        let workspace = folder_workspace.clone();
        window.defer(cx, move |window, cx| {
            if let Some(Some(shell)) = window.root::<Shell>() {
                shell.update(cx, |shell, cx| {
                    shell.set_open(Region::Left, true, window, cx)
                });
            }
            hbs_view_explorer::prompt_open(workspace, window, cx);
        });
    })?;
    let menu_workspace = workspace.clone();
    registry.add_menu("파일 열기…", move |window, cx| {
        hbs_view_source::prompt_open(menu_workspace.clone(), window, cx)
    })?;
    registry.add_panel(Panel::new("explorer", "탐색", Region::Left, {
        let workspace = workspace.clone();
        let appearance = appearance.clone();
        move |window, cx| {
            let view = hbs_view_explorer::create(workspace, appearance, window, cx);
            #[cfg(test)]
            {
                cx.global_mut::<Studio>().views.explorer = Some(view.clone());
            }
            view
        }
    }))?;
    registry.add_panel(Panel::new("source", "원문", Region::Center, {
        let workspace = workspace.clone();
        let appearance = appearance.clone();
        let close = close.clone();
        move |window, cx| {
            let view = hbs_view_source::create(workspace, appearance, window, cx);
            close.update(cx, |guard, _| guard.set_source(view.clone()));
            #[cfg(test)]
            {
                cx.global_mut::<Studio>().views.source = Some(view.clone());
            }
            view
        }
    }))?;
    registry.add_panel(Panel::new("slot", "슬롯", Region::Center, {
        let workspace = workspace.clone();
        let appearance = appearance.clone();
        let close = close.clone();
        move |window, cx| {
            let view = hbs_view_slot::create(workspace, appearance, window, cx);
            close.update(cx, |guard, _| guard.set_slot(view.clone()));
            #[cfg(test)]
            {
                cx.global_mut::<Studio>().views.slot = Some(view.clone());
            }
            view
        }
    }))?;
    registry.add_panel(Panel::new("diagram", "다이어그램", Region::Center, {
        let workspace = workspace.clone();
        let appearance = appearance.clone();
        move |window, cx| {
            let view = hbs_view_diagram::create(workspace, appearance, window, cx);
            #[cfg(test)]
            {
                cx.global_mut::<Studio>().views.diagram = Some(view.clone());
            }
            view
        }
    }))?;
    registry.add_panel(Panel::new("command", "명령 설명", Region::Right, {
        let workspace = workspace.clone();
        let knowledge = knowledge.clone();
        let appearance = appearance.clone();
        move |window, cx| {
            let view = hbs_view_command::create(workspace, knowledge, appearance, window, cx);
            #[cfg(test)]
            {
                cx.global_mut::<Studio>().views.command = Some(view.clone());
            }
            view
        }
    }))?;
    registry.add_panel(Panel::new("problems", "검사", Region::Bottom, {
        let workspace = workspace.clone();
        let appearance = appearance.clone();
        move |window, cx| {
            let view = hbs_view_problems::create(workspace, appearance, window, cx);
            #[cfg(test)]
            {
                cx.global_mut::<Studio>().views.problems = Some(view.clone());
            }
            view
        }
    }))?;
    registry.add_panel(Panel::new("run", "실행", Region::Bottom, {
        let workspace = workspace.clone();
        let appearance = appearance.clone();
        move |window, cx| {
            let view = hbs_view_run::create(workspace, run.control, appearance, window, cx);
            #[cfg(test)]
            {
                cx.global_mut::<Studio>().views.run = Some(view.clone());
            }
            view
        }
    }))?;
    registry.add_panel(Panel::new("conversation", "AI 대화", Region::Auxiliary, {
        let appearance = appearance.clone();
        move |window, cx| {
            let view = hbs_view_conversation::create(
                workspace,
                conversation.service,
                conversation.launch,
                conversation.knowledge_executable,
                appearance,
                window,
                cx,
            );
            #[cfg(test)]
            {
                cx.global_mut::<Studio>().views.conversation = Some(view.clone());
            }
            view
        }
    }))?;
    registry.add_status(StatusItem::new("settings", {
        let appearance = appearance.clone();
        move |_, cx| {
            let view = cx.new(|cx| SettingsStatus::new(settings, appearance, cx));
            #[cfg(test)]
            {
                cx.global_mut::<Studio>().views.settings = Some(view.clone());
            }
            view
        }
    }))?;
    registry.add_status(StatusItem::new("knowledge", {
        let appearance = appearance.clone();
        move |_, cx| {
            let view =
                cx.new(|cx| hbs_view_knowledge::KnowledgeStatus::new(knowledge, appearance, cx));
            #[cfg(test)]
            {
                cx.global_mut::<Studio>().views.knowledge = Some(view.clone());
            }
            view
        }
    }))?;
    registry.add_status(StatusItem::new("connection", move |_, cx| {
        let view = cx.new(|cx| {
            hbs_view_connection::ConnectionStatusView::new(run.connection, appearance, cx)
        });
        #[cfg(test)]
        {
            cx.global_mut::<Studio>().views.connection = Some(view.clone());
        }
        view
    }))?;
    registry.add_menu("종료", move |window: &mut Window, cx| {
        if close.update(cx, |guard, cx| guard.request(window, cx)) {
            window.remove_window();
        }
    })?;
    Ok(registry)
}
