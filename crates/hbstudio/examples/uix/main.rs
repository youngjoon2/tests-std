//! Capture the assembled Studio window. capture.ps1 prepares all disk inputs beneath target/uix.
//!
//! No scene opens the engine: what a scene shows of a run or a bench is hand-made
//! (`tests/uix/simulation.rs`), and the engine's place is a file that is not there
//! ([`scene_inputs`]).
mod pack_selection;
#[cfg(windows)]
mod placement;
mod scenes;
mod selection;
#[path = "../../tests/uix/simulation.rs"]
mod simulation;

use gpui::{AnyWindowHandle, App, AsyncApp, Entity};
use hbs_workspace::{
    AppFolders, NavTarget, PackPlaceInputs, ProjectState, RegistryState, SettingKey, SettingState,
    SettingValue, SettingsFile, StoreRoot, Stored, Target,
};
use hbstudio::{AppInputs, Assembly};
use scenes::Scene;
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, String>;

/// The recent folder the welcome scene lists: an example path of no PC (J96 10).
const WELCOME_RECENT: &str = r"C:\EXAMPLE\bench-demo";

struct Capture {
    scene: Scene,
    zoom: i32,
    project: PathBuf,
    output: PathBuf,
    inputs: AppInputs,
}

/// The inputs of a scene over its own folder `state` beneath `target/uix`: every place the app
/// reads or writes, and the PC store it reads, is in it.
///
/// The engine's place is a file there that nothing makes. `hbs.exe` takes its PC store and its
/// user packs from the Windows known folder, the owner's, whatever the app was given: a scene
/// that started it would read and write the owner's store. A scene that asks for the engine
/// shows that its file is missing instead (package UXR-T2).
fn scene_inputs(state: &Path, packs: PathBuf) -> Result<AppInputs> {
    let local = state.join("local");
    let engine = state.join("no-engine").join("hbs.exe");
    let packs = PackPlaceInputs::new(packs.into())
        .with_user(local.join("packs").into())
        .with_trust_root(StoreRoot::new(local.join("station")));
    Ok(AppInputs::new(Ok(AppFolders {
        local: local.into(),
        roaming: state.join("roaming").into(),
    }))
    .with_pack_places(packs)
    .with_engine(hbstudio::EnginePlace::new(engine).ok_or("Relative engine path")?))
}

impl Capture {
    fn prepare(args: &[String]) -> Result<Self> {
        let [batch, scene, lang, theme, zoom @ ..] = args else {
            return Err(
                "Use capture.ps1 or pass batch, scene, language, theme and optional zoom".into(),
            );
        };
        let zoom = match zoom {
            [] => 0,
            [value] if value == "0" => 0,
            [value] if value == "4" || value == "+4" => 4,
            [value] if value == "-2" => -2,
            _ => return Err("Capture zoom must be 0, +4 or -2".into()),
        };
        if batch.is_empty() || batch.len() > 12 || !batch.bytes().all(|c| c.is_ascii_digit()) {
            return Err("Invalid capture batch".into());
        }
        if !matches!(lang.as_str(), "en" | "ko") || !matches!(theme.as_str(), "dark" | "light") {
            return Err("Unknown language or theme".into());
        }
        let scene = Scene::parse(scene)?;
        if !scene.zooms(theme).contains(&zoom) {
            return Err(format!(
                "No {} capture at {lang}, {theme}, zoom {zoom:+}",
                scene.name()
            ));
        }
        let target = std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join("target");
        let root = target.join("uix");
        let workspace = root.join("workspace");
        let batch = root.join("sessions").join(batch);
        let project = workspace.join(match scene {
            Scene::CsvTable => "csv-demo",
            Scene::Problems => "problems-demo",
            Scene::Results => "results/bench-demo",
            Scene::ResultsWalk => "results-walk/bench-demo",
            _ => "bench-demo",
        });
        if !project.join("tests/boot.hbt").is_file()
            || !workspace.join("packs/std/pack.toml").is_file()
        {
            return Err("Missing capture.ps1 fixture copies".into());
        }
        let name = scene.capture_name(lang, theme, zoom);
        let state = batch.join(&name);
        // Never reuse persisted settings, recent folders or a ledger from a previous scene.
        fs::create_dir(&state).map_err(|e| format!("Create fresh scene: {e}"))?;
        let packs = workspace.join(if scene == Scene::CsvTable {
            "csv-packs"
        } else {
            "packs"
        });
        let inputs = scene_inputs(&state, packs)?;
        let AppFolders { local, roaming } = inputs
            .folders()
            .clone()
            .map_err(|e| format!("Scene folders: {e:?}"))?;
        fs::create_dir_all(local.join("packs")).map_err(|e| e.to_string())?;
        fs::create_dir(&roaming).map_err(|e| e.to_string())?;
        fs::write(
            roaming.join("settings.toml"),
            format!("language = '{lang}'\ntheme_mode = '{theme}'\n"),
        )
        .map_err(|e| e.to_string())?;
        if scene == Scene::Welcome {
            // A documentation path, not this tree's: the capture shows no path of the PC that
            // made it (J96 10). The welcome page lists a recent folder without reading it.
            let state = hbs_workspace::UiState {
                conversation_choices: Default::default(),
                layout: None,
                layout_rejected: None,
                recent_folders: vec![Path::new(WELCOME_RECENT).into()],
                session: None,
                expansions: Vec::new(),
                columns: Default::default(),
                breakpoints: Vec::new(),
            };
            let text = hbs_workspace::ui_state_to_text(&state)
                .map_err(|e| format!("Welcome scene state: {e:?}"))?;
            fs::write(local.join("ui-state.json"), text).map_err(|e| e.to_string())?;
        }
        Ok(Self {
            scene,
            zoom,
            project,
            output: root.join("shots").join(format!("{name}.png")),
            inputs,
        })
    }

    async fn capture(
        self,
        app: Entity<Assembly>,
        pack_lists: Option<pack_selection::PackLists>,
        cx: &mut AsyncApp,
    ) -> Result<()> {
        let project = self.project.as_path();
        let main = wait_for("main window and settings", cx, |cx| {
            let root = app.read(cx);
            matches!(
                root.models().settings().read(cx).snapshot().file,
                SettingsFile::Read
            )
            .then(|| root.main_window())
            .flatten()
        })
        .await?;
        #[cfg(windows)]
        placement::size_and_place(main, gpui::size(gpui::px(1400.), gpui::px(860.)), cx)?;
        if self.scene != Scene::Welcome {
            app.update(cx, |a, cx| a.open_folder(project, cx))
                .map_err(|e| format!("Opening fixture: {e:?}"))?;
            wait_for("project tree", cx, |cx| {
                let a = app.read(cx);
                let project = a.models().project().read(cx).state();
                let ready = matches!(&*project, ProjectState::Ready(_))
                    && a.explorer()?.read(cx).frame(cx).generation.is_some();
                ready.then_some(())
            })
            .await?;
            if matches!(self.scene, Scene::Project | Scene::Author | Scene::Folders) {
                let explorer = app
                    .read_with(cx, |a, _| a.explorer())
                    .ok_or("No explorer")?;
                if self.scene == Scene::Folders {
                    explorer.update(cx, |view, cx| view.show_folders(true, cx));
                    for folder in ["duts", "tests"] {
                        wait_for(folder, cx, |cx| {
                            explorer
                                .update(cx, |view, cx| view.expand_entry(Path::new(folder), cx))
                                .then_some(())
                        })
                        .await?;
                    }
                }
                wait_for("indexed boot.hbt", cx, |cx| {
                    explorer
                        .update(cx, |view, cx| {
                            view.expand_entry(Path::new("tests/boot.hbt"), cx)
                        })
                        .then_some(())
                })
                .await?;
                wait_for("indexed boot test", cx, |cx| {
                    explorer
                        .read(cx)
                        .frame(cx)
                        .rows
                        .iter()
                        .any(|row| row.label.as_ref() == "Boot banner and current")
                        .then_some(())
                })
                .await?;
            }
            let path = project.join(match self.scene {
                Scene::CsvTable => "tests/action-event.hbt",
                Scene::DutForm => "duts/ecu_a.dut.toml",
                Scene::Problems => "tests/diagnostic.hbt",
                _ => "tests/boot.hbt",
            });
            app.update(cx, |a, cx| {
                a.models().context().update(cx, |context, cx| {
                    context.set(
                        Some(project.join("duts/ecu_a.dut.toml").into()),
                        (self.scene == Scene::Bench)
                            .then(|| project.join("benches/desk3.bench.toml").into()),
                        Some(Target::Simulation),
                        cx,
                    )
                });
                a.open_document(&path, NavTarget::Start, cx);
            });
            wait_for("active document and current analysis", cx, |cx| {
                let a = app.read(cx);
                let tab = a.shell()?.read(cx).active_tab()?;
                a.source_view(&tab)?;
                let id = a
                    .models()
                    .documents()
                    .read(cx)
                    .ids()
                    .into_iter()
                    .find(|id| a.tab_of(*id).as_ref() == Some(&tab))?;
                if self.scene == Scene::DutForm {
                    return Some(());
                }
                let analysis = a.models().analysis()?.read(cx);
                let published = analysis.snapshot(id)?;
                let now = analysis.now(id)?;
                let registry = a.models().registries()?.read(cx).state();
                (matches!(&*registry, RegistryState::Ready(_))
                    && hbs_workspace::freshness(&published.key, &now)
                        .iter()
                        .all(|s| *s == hbs_workspace::Freshness::Current))
                .then_some(())
            })
            .await?;
        }
        let shell = app
            .read_with(cx, |a, _| a.shell())
            .ok_or("Missing main shell")?;
        apply_scene_zoom(self.zoom, main, &app, &shell, cx).await?;
        // The fresh shell supplies Project, Command and Run and debug at their normal sizes.
        // Paint it before the debugger asks the source view to reveal a line.
        main.update(cx, |_, w, cx| w.draw(cx).clear(cx))
            .map_err(|e| e.to_string())?;
        // Keep the saved boot assertion paused in the surrounding Run and debug panel.
        // The start dialog and palette need an idle run, and Bench shows its disconnected controls.
        if matches!(
            self.scene,
            Scene::Debug
                | Scene::Monitor
                | Scene::MonitorMenu
                | Scene::Project
                | Scene::Folders
                | Scene::Author
                | Scene::Steps
                | Scene::Diagram
                | Scene::Packs
                | Scene::Outline
                | Scene::Menu
                | Scene::ViewMenu
                | Scene::Conversation
                | Scene::Review
        ) {
            cx.update(|cx| simulation::halt(&app, project, cx))?;
            wait_for("debugger halt on the saved source line", cx, |cx| {
                let a = app.read(cx);
                let step = a.models().documents().read(cx).live_step()?;
                let tab = a.shell()?.read(cx).active_tab()?;
                let source = a.source_view(&tab)?.read(cx).frame(cx);
                let line = source
                    .text()?
                    .lines()
                    .get(usize::try_from(step.line).ok()?.checked_sub(1)?)?;
                if !((line.content.start..=line.content.end).contains(&source.selection().head)) {
                    return None;
                }
                a.run_panel()?.read(cx).frame().debug
            })
            .await?;
            // The halt moved the caret and asked the editor to scroll to its line; the editor
            // scrolls when it next paints. Paint now, so that the halt's scroll is always taken
            // before the scene's own reveal. Otherwise the window's own frame decides whether
            // the scene's reveal replaces it (package FU3-UI, BOARD 11: the first visible line
            // of uc03-project was 1 or 7 by the moment of the capture).
            main.update(cx, |_, w, cx| w.draw(cx).clear(cx))
                .map_err(|e| e.to_string())?;
        }
        main.update(cx, |_, w, cx| self.scene.show(&app, &shell, project, w, cx))
            .map_err(|e| e.to_string())??;
        if self.scene == Scene::Results {
            let results = wait_for("three saved history rows", cx, |cx| {
                main.update(cx, |_, w, cx| w.draw(cx).clear(cx)).ok()?;
                let view = app.read(cx).results_view()?;
                (view.read(cx).frame().history_rows.len() == 3).then_some(view)
            })
            .await?;
            let folder = project.join(".hbstudio/runs").join(scenes::RESULTS_FOLDER);
            results
                .update(cx, |view, cx| view.select_history_record(&folder, cx))
                .map_err(|e| format!("Selecting the rails history row: {e:?}"))?;
        }
        if self.scene == Scene::ResultsWalk {
            // The rails record, then two Step In of its walk (package UXR-W3K): the walk opens
            // and its line follows in the source.
            let folder = project.join(".hbstudio/runs").join(scenes::RESULTS_FOLDER);
            // The row is chosen once the history shows it: asked again until it does.
            let results = wait_for("the rails history row chosen", cx, |cx| {
                main.update(cx, |_, w, cx| w.draw(cx).clear(cx)).ok()?;
                let view = app.read(cx).results_view()?;
                view.update(cx, |view, cx| view.select_history_record(&folder, cx))
                    .ok()
                    .map(|_| view)
            })
            .await?;
            for step in 0..2 {
                wait_for("the rails record's rows", cx, |cx| {
                    main.update(cx, |_, w, cx| w.draw(cx).clear(cx)).ok()?;
                    let view = app.read(cx).results_view()?;
                    let view = view.read(cx);
                    (view.frame().shown.is_some()
                        && view
                            .action_reason(hbs_view_results::RecordAction::StepIn)
                            .is_none())
                    .then_some(())
                })
                .await?;
                results
                    .update(cx, |view, cx| {
                        view.perform(hbs_view_results::RecordAction::StepIn, cx)
                    })
                    .map_err(|e| format!("Step In {step} of the record walk: {e:?}"))?;
            }
        }
        let window = wait_for(self.scene.name(), cx, |cx| {
            main.update(cx, |_, w, cx| w.draw(cx).clear(cx)).ok()?;
            self.scene.ready(app.read(cx), cx)
        })
        .await?;
        let target_size = if self.scene == Scene::Settings {
            let size = gpui::size(gpui::px(820.), gpui::px(520.));
            #[cfg(windows)]
            placement::size_and_place(window, size, cx)?;
            wait_for("settings window at its capture size and zoom", cx, |cx| {
                let viewport = window
                    .update(cx, |_, window, cx| {
                        window.draw(cx).clear(cx);
                        window.viewport_size()
                    })
                    .ok()?;
                let view = app.read(cx).settings_view()?;
                let frame = view.read(cx).frame(cx);
                let metrics = frame.metrics?;
                (viewport == size
                    && !frame.items.is_empty()
                    && metrics.rem_pixels(1.) == (14 + self.zoom) as f32
                    && metrics.content_font_size() == (15 + self.zoom) as f32)
                    .then_some(())
            })
            .await?;
            size
        } else {
            gpui::size(gpui::px(1400.), gpui::px(860.))
        };
        if self.scene == Scene::Problems {
            let (problems, file, index, range) = cx
                .update(|cx| {
                    let problems = app.read(cx).problems_view()?;
                    let files = problems.read(cx).frame(cx).files?;
                    let file = files
                        .iter()
                        .find(|file| file.path.ends_with("tests/diagnostic.hbt"))?;
                    let index = file
                        .rows
                        .iter()
                        .position(|row| row.kind.as_ref() == "unresolved" && row.line == 5)?;
                    Some((problems, file.document, index, file.rows[index].range))
                })
                .ok_or("Missing diagnostic row")?;
            problems
                .update(cx, |view, cx| view.go_to(file, index, cx))
                .map_err(|e| format!("Opening the diagnostic: {e:?}"))?;
            wait_for("diagnostic selected in its source", cx, |cx| {
                let a = app.read(cx);
                let tab = a.shell()?.read(cx).active_tab()?;
                let selection = a.source_view(&tab)?.read(cx).frame(cx).selection();
                (selection.anchor == range.start && selection.head == range.end).then_some(())
            })
            .await?;
        }
        if self.scene == Scene::Steps {
            selection::steps(&app, window, cx).await?;
        }
        if self.scene == Scene::Diagram {
            selection::diagram(&app, window, cx).await?;
        }
        if let Some(lists) = pack_lists {
            lists.select(&app, window, project, cx).await?;
        }
        if self.scene == Scene::Review {
            let review = app
                .read_with(cx, |a, _| a.review_panel())
                .ok_or("Review missing")?;
            review
                .read_with(cx, |v, _| v.list().clone())
                .update(cx, |l, cx| l.select(0, cx))
                .map_err(|e| format!("Selecting review fragment: {e:?}"))?;
        }
        // The monitor's open header menu is a scene of its own, in the matrix and the gallery
        // like every other (J96 10).
        if self.scene == Scene::MonitorMenu {
            let menu = shell
                .read_with(cx, |s, _| {
                    s.active_panel_menu_for_test(hbs_shell::Region::Bottom)
                })
                .ok_or("Missing monitor header menu")?;
            window
                .update(cx, |_, w, cx| menu.update(cx, |m, cx| m.toggle(w, cx)))
                .map_err(|e| e.to_string())?;
            wait_for(
                "manual limit in the simulated monitor's open header menu",
                cx,
                |cx| {
                    let menu = menu.read(cx);
                    let limit = menu.entries().first()?;
                    (menu.is_open()
                        && !limit.is_enabled()
                        && limit.label_in(hbs_ui::UiLanguage::English).as_str()
                            == "Enter manual session limit")
                        .then_some(())
                },
            )
            .await?;
        }
        capture_window(window, target_size, &self.output, cx).await?;
        println!(
            "{}",
            self.output
                .file_name()
                .ok_or("Missing output name")?
                .display()
        );
        Ok(())
    }
}

async fn apply_scene_zoom(
    zoom: i32,
    main: AnyWindowHandle,
    app: &Entity<Assembly>,
    shell: &Entity<hbs_shell::Shell>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let command = if zoom > 0 {
        "shell.zoom.in"
    } else {
        "shell.zoom.out"
    };
    for step in 1..=zoom.unsigned_abs() {
        main.update(cx, |_, w, cx| {
            shell.update(cx, |s, cx| s.run_command(command, w, cx))
        })
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("Zoom command {command}: {e:?}"))?;
        let offset = zoom.signum() * step as i32;
        let ui = (14 + offset) as u32;
        let content = (15 + offset) as u32;
        wait_for(
            &format!("stored and painted zoom UI {ui}, content {content}"),
            cx,
            |cx| {
                main.update(cx, |_, w, cx| w.draw(cx).clear(cx)).ok()?;
                let snapshot = app.read(cx).models().settings().read(cx).snapshot();
                let saved = [
                    (SettingKey::UiFontSize, ui),
                    (SettingKey::ContentFontSize, content),
                ]
                .iter()
                .all(|(key, size)| {
                    let index = key.index();
                    snapshot.values[index] == SettingState::Set(SettingValue::Px(*size))
                        && snapshot.stored[index] == Stored::Yes
                });
                let metrics = shell.read(cx).frame().metrics?;
                (saved
                    && metrics.rem_pixels(1.) == ui as f32
                    && metrics.content_font_size() == content as f32)
                    .then_some(())
            },
        )
        .await?;
    }
    Ok(())
}

async fn wait_for<T>(
    state: &str,
    cx: &mut AsyncApp,
    check: impl Fn(&mut App) -> Option<T>,
) -> Result<T> {
    let started = Instant::now();
    loop {
        if let Some(value) = cx.update(|cx| check(cx)) {
            return Ok(value);
        }
        if started.elapsed() > Duration::from_secs(20) {
            return Err(format!("Timed out waiting for {state}"));
        }
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
}

async fn capture_window(
    handle: AnyWindowHandle,
    target_size: gpui::Size<gpui::Pixels>,
    output: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    // Selection, panel projections and scrolling can finish in different event-loop turns.
    // Sample only this owned window until the renderer returns an unchanged frame for 200 ms.
    let viewport = handle
        .update(cx, |_, window, _| window.viewport_size())
        .map_err(|e| e.to_string())?;
    if viewport != target_size {
        return Err(format!(
            "Capture requires a {target_size:?} viewport, got {viewport:?}"
        ));
    }
    let started = Instant::now();
    let mut changed = started;
    let mut previous = Vec::new();
    let image = loop {
        let image = handle
            .update(cx, |_, window, cx| {
                window.draw(cx).clear(cx);
                window.render_to_image()
            })
            .map_err(|e| e.to_string())?
            .map_err(|e| format!("Window capture failed: {e}"))?;
        if previous.as_slice() == image.as_raw() {
            if changed.elapsed() >= Duration::from_millis(200) {
                break image;
            }
        } else {
            previous = image.into_raw();
            changed = Instant::now();
        }
        if started.elapsed() > Duration::from_secs(20) {
            return Err("Window did not settle for capture".into());
        }
        cx.background_executor()
            .timer(Duration::from_millis(40))
            .await;
    };
    if image.width() == 0
        || image.height() == 0
        || image.pixels().all(|p| p == image.get_pixel(0, 0))
    {
        return Err("The window renderer returned an empty frame".into());
    }
    image.save(output).map_err(|e| format!("Writing PNG: {e}"))
}

fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.as_slice() == ["--list"] {
        for scene in Scene::ALL {
            println!("{}", scene.name());
        }
        return std::process::ExitCode::SUCCESS;
    }
    if args.as_slice() == ["--list-variants"] {
        println!("Scene,Language,Theme,Zoom,File");
        for scene in Scene::ALL {
            for lang in ["en", "ko"] {
                for theme in ["dark", "light"] {
                    for &zoom in scene.zooms(theme) {
                        let name = scene.capture_name(lang, theme, zoom);
                        println!("{},{lang},{theme},{zoom},{name}.png", scene.name());
                    }
                }
            }
        }
        return std::process::ExitCode::SUCCESS;
    }
    let capture = match Capture::prepare(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let outcome = Rc::new(RefCell::new(Err("Window closed before capture".into())));
    let write = outcome.clone();
    gpui_platform::application().run(move |cx| {
        cx.set_global(hbstudio::BackgroundScene);
        let pack_lists =
            (capture.scene == Scene::Packs).then(|| pack_selection::PackLists::observe(cx));
        match Assembly::start(capture.inputs.clone(), cx) {
            Ok(app) => {
                cx.subscribe(&app, {
                    let write = write.clone();
                    move |_, event, cx| {
                        if let hbstudio::AssemblyEvent::WindowFailed(e) = event {
                            *write.borrow_mut() = Err(e.message_in(hbs_ui::UiLanguage::English));
                            cx.quit();
                        }
                    }
                })
                .detach();
                cx.spawn(async move |cx| {
                    *write.borrow_mut() = capture.capture(app, pack_lists, cx).await;
                    cx.update(|cx| cx.quit());
                })
                .detach();
            }
            Err(e) => {
                *write.borrow_mut() = Err(e.message_in(hbs_ui::UiLanguage::English));
                cx.quit();
            }
        }
    });
    match &*outcome.borrow() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("uix_scenes: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Package UXR-T2: a scene reaches no place outside its own folder, and above all not the
    /// engine, whose PC store is the owner's. Catches the built `target/debug/hbs.exe` (or any
    /// file that is there) given as the scene's engine, and the app's folders or PC store given
    /// from elsewhere.
    #[test]
    fn a_scene_has_no_engine_to_start_and_its_places_are_its_own() {
        let state = hbs_testkit::scratch_dir("uix-scene-places");
        let inputs = scene_inputs(&state, state.join("packs"))
            .unwrap_or_else(|error| panic!("scene inputs: {error}"));
        let engine = inputs
            .engine()
            .unwrap_or_else(|| panic!("a scene names an engine place"));
        assert!(engine.path().starts_with(&state), "{engine:?}");
        assert!(!engine.path().exists(), "{engine:?}");
        let Ok(folders) = inputs.folders() else {
            panic!("no scene folders")
        };
        assert!(folders.local.starts_with(&state) && folders.roaming.starts_with(&state));
        let places = inputs
            .pack_places()
            .unwrap_or_else(|| panic!("a scene names its pack places"));
        assert!(
            places.user().is_some_and(|user| user.starts_with(&state)),
            "{places:?}"
        );
        assert!(
            matches!(places.trust_root(), Some(Ok(root)) if root.as_path().starts_with(&state)),
            "{places:?}"
        );
    }
}
