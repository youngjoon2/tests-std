use super::Result;
use gpui::{AnyWindowHandle, App, Entity, Window};
use hbs_shell::{Shell, ShellOverlay};
use hbstudio::Assembly;
use std::path::Path;

const RESULTS_FOLDER: &str = "20260101T000000Z-00000001";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Welcome,
    Menu,
    Project,
    Author,
    CsvTable,
    CsvRefused,
    DutForm,
    Steps,
    Diagram,
    RunSettings,
    Debug,
    Results,
    Bench,
    Wizard,
    Monitor,
    Conversation,
    Packs,
    Settings,
    Palette,
}
impl Scene {
    pub const ALL: [Self; 19] = [
        Self::Welcome,
        Self::Menu,
        Self::Project,
        Self::Author,
        Self::CsvTable,
        Self::CsvRefused,
        Self::DutForm,
        Self::Steps,
        Self::Diagram,
        Self::RunSettings,
        Self::Debug,
        Self::Results,
        Self::Bench,
        Self::Wizard,
        Self::Monitor,
        Self::Conversation,
        Self::Packs,
        Self::Settings,
        Self::Palette,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Welcome => "uc01-welcome",
            Self::Menu => "uc02-menu",
            Self::Project => "uc03-project",
            Self::Author => "uc04-source",
            Self::CsvTable => "uc04-csv-table",
            Self::CsvRefused => "uc04-csv-refused",
            Self::DutForm => "uc09-dut-form",
            Self::Steps => "uc05-steps",
            Self::Diagram => "uc05-diagram",
            Self::RunSettings => "uc06-run-settings",
            Self::Debug => "uc07-debug",
            Self::Results => "uc08-results",
            Self::Bench => "uc09-bench",
            Self::Wizard => "uc09-setup",
            Self::Monitor => "uc10-monitor",
            Self::Conversation => "uc11-review",
            Self::Packs => "uc12-packs",
            Self::Settings => "uc13-settings",
            Self::Palette => "uc14-palette",
        }
    }
    pub fn parse(name: &str) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|scene| scene.name() == name)
            .ok_or_else(|| format!("Unknown scene: {name}"))
    }

    pub fn arrange(self, shell: &Entity<Shell>, w: &mut Window, cx: &mut App) -> Result<()> {
        // Arrange the existing docks through the same sizing API as their splitters so the
        // subject of each detailed scene fits in the captured frame.
        shell
            .update(cx, |s, cx| {
                use hbs_shell::{PreferredSize, Region};
                match self {
                    Self::Debug | Self::Results | Self::Monitor => {
                        for side in [Region::Left, Region::Right, Region::Auxiliary] {
                            s.set_open(side, false, w, cx);
                        }
                        let height = if self == Self::Debug { 28. } else { 34. };
                        s.set_preferred(Region::Bottom, PreferredSize::HeightRem(height), w, cx)
                    }
                    // Leave room for both the selected source line and its command preview.
                    Self::Author => {
                        s.set_preferred(Region::Right, PreferredSize::WidthRem(29.), w, cx)
                    }
                    Self::Conversation => {
                        for side in [Region::Left, Region::Bottom, Region::Auxiliary] {
                            s.set_open(side, false, w, cx);
                        }
                        s.set_preferred(Region::Right, PreferredSize::WidthRem(29.), w, cx)
                    }
                    Self::Steps
                    | Self::Diagram
                    | Self::Packs
                    | Self::CsvTable
                    | Self::CsvRefused
                    | Self::DutForm => {
                        for side in [
                            Region::Left,
                            Region::Bottom,
                            Region::Right,
                            Region::Auxiliary,
                        ] {
                            s.set_open(side, false, w, cx);
                        }
                        Ok(())
                    }
                    _ => Ok(()),
                }
            })
            .map_err(|e| format!("Sizing the scene: {e}"))
    }

    pub fn show(
        self,
        app: &Entity<Assembly>,
        shell: &Entity<Shell>,
        project: &Path,
        w: &mut Window,
        cx: &mut App,
    ) -> Result<()> {
        let panel = |id, w: &mut Window, cx: &mut App| {
            shell
                .update(cx, |s, cx| s.activate_panel(id, false, w, cx))
                .map_err(|e| format!("Panel {id}: {e:?}"))
        };
        let command = |id, w: &mut Window, cx: &mut App| {
            shell
                .update(cx, |s, cx| s.run_command(id, w, cx))
                .map_err(|e| format!("Command {id}: {e:?}"))
        };
        match self {
            Self::Welcome => Ok(()),
            Self::Menu => {
                shell.read(cx).menu().update(cx, |m, cx| m.toggle(w, cx));
                Ok(())
            }
            Self::Project => panel("hbstudio.panel.explorer", w, cx),
            Self::Author => {
                let a = app.read(cx);
                let tab = shell.read(cx).active_tab().ok_or("Missing document tab")?;
                let source = a.source_view(&tab).ok_or("Missing source view")?;
                let docs = a.models().documents().read(cx);
                let doc = docs
                    .ids()
                    .first()
                    .and_then(|id| docs.snapshot(*id))
                    .ok_or("Missing boot document")?;
                let at = doc
                    .text
                    .as_str()
                    .find("expect uart.line")
                    .ok_or("Missing boot assertion")?;
                let target = hbs_workspace::NavTarget::Range {
                    range: hbs_text::ByteRange { start: at, end: at },
                    revision: Some(doc.revision),
                };
                source
                    .update(cx, |v, cx| v.reveal(&target, w, cx))
                    .map_err(|e| format!("Reveal assertion: {e:?}"))?;
                panel(hbstudio::PANEL_COMMAND, w, cx)?;
                panel(hbstudio::PANEL_PROBLEMS, w, cx)
            }
            Self::CsvTable | Self::CsvRefused | Self::DutForm => {
                let id = self.document_subview().ok_or("Missing scene subview")?;
                let id = hbs_shell::SubviewId::new(id).ok_or("Empty scene subview")?;
                let tab = shell.read(cx).active_tab().ok_or("Missing document")?;
                shell
                    .update(cx, |shell, cx| shell.set_subview(&tab, &id, w, cx))
                    .map_err(|e| format!("Selecting scene subview: {e:?}"))
            }
            Self::Steps => command(hbstudio::COMMAND_VIEW_STEPS, w, cx),
            Self::Diagram => command(hbstudio::COMMAND_VIEW_DIAGRAM, w, cx),
            Self::RunSettings => command(hbs_shell::RUN_START, w, cx),
            Self::Debug | Self::Monitor => panel(
                if self == Self::Debug {
                    hbstudio::PANEL_RUN
                } else {
                    "hbstudio.panel.monitor"
                },
                w,
                cx,
            ),
            Self::Results => {
                panel(hbstudio::PANEL_RESULTS, w, cx)?;
                let runs = app
                    .read(cx)
                    .models()
                    .runs()
                    .cloned()
                    .ok_or("Runs missing")?;
                runs.update(cx, |r, cx| {
                    r.open_record(&project.join(".hbstudio/runs").join(RESULTS_FOLDER), cx)
                })
                .map_err(|e| format!("Opening record: {e:?}"))
            }
            Self::Bench => panel("hbstudio.panel.bench", w, cx),
            Self::Wizard => command(hbstudio::COMMAND_BENCH_SETUP, w, cx),
            Self::Conversation => {
                super::simulation::conversation(app, project, cx)?;
                panel("hbstudio.panel.review", w, cx)?;
                panel("hbstudio.panel.conversation", w, cx)
            }
            Self::Packs => command("hbstudio.panel.packs", w, cx),
            Self::Settings => command(hbs_shell::SETTINGS_OPEN, w, cx),
            Self::Palette => {
                shell
                    .update(cx, |s, cx| s.toggle_palette(w, cx))
                    .map_err(|e| format!("Opening palette: {e:?}"))?;
                let picker = shell.read(cx).palette().ok_or("Missing palette")?;
                let lang = app
                    .read(cx)
                    .models()
                    .settings()
                    .read(cx)
                    .snapshot()
                    .language();
                picker
                    .read(cx)
                    .input()
                    .update(cx, |i, cx| i.set_value(lang.label("Run", "실행"), w, cx))
                    .map_err(|e| format!("Palette search: {e:?}"))
            }
        }
    }

    fn document_subview(self) -> Option<&'static str> {
        match self {
            Self::CsvTable | Self::CsvRefused => Some("hbstudio.view.test-format"),
            Self::DutForm => Some("hbstudio.view.form"),
            _ => None,
        }
    }

    pub fn ready(self, app: &Assembly, cx: &App) -> Option<AnyWindowHandle> {
        if self == Self::Settings {
            return app.settings_window();
        }
        let shell = app.shell()?;
        let shell = shell.read(cx);
        let panel = |id: &str| {
            shell
                .state()
                .regions
                .iter()
                .any(|r| r.open && r.active_panel.as_deref() == Some(id))
        };
        let subview = |id: &str| {
            shell
                .active_tab()
                .and_then(|tab| shell.subview(&tab))
                .is_some_and(|s| s.as_str() == id)
        };
        let ready = match self {
            Self::Welcome => app.welcome_view().is_some(),
            Self::Menu => shell.menu().read(cx).is_open(),
            Self::Project => panel("hbstudio.panel.explorer"),
            Self::Author => {
                subview(hbstudio::SUBVIEW_SOURCE)
                    && panel(hbstudio::PANEL_COMMAND)
                    && panel(hbstudio::PANEL_PROBLEMS)
            }
            Self::CsvTable | Self::CsvRefused => {
                let tab = shell.active_tab()?;
                let view = shell
                    .subview_body_for_test(&tab)?
                    .downcast::<hbs_view_source::TestFormatView>()
                    .ok()?;
                let (table, cells) = view.read(cx).csv_frame(cx)?;
                let columns = if self == Self::CsvTable { 7 } else { 4 };
                subview(self.document_subview()?)
                    && table.columns.len() == columns
                    && table.selected == Some(0)
                    && !cells.is_empty()
            }
            Self::DutForm => subview(self.document_subview()?),
            Self::Steps => subview(hbstudio::SUBVIEW_STEPS),
            Self::Diagram => subview(hbstudio::SUBVIEW_DIAGRAM),
            Self::RunSettings => app.run_settings()?.read(cx).frame().files.is_some(),
            Self::Debug => {
                panel(hbstudio::PANEL_RUN) && app.run_panel()?.read(cx).frame().debug.is_some()
            }
            Self::Results => {
                let frame = app.results_view()?.read(cx).frame();
                let hbs_runs::HistoryState::Ready(entries) = frame.history? else {
                    return None;
                };
                let [entry] = entries.as_ref() else {
                    return None;
                };
                let header = entry.header.as_ref()?;
                let shown = frame.shown?;
                panel(hbstudio::PANEL_RESULTS)
                    && matches!(
                        entry.state,
                        hbs_runs::EntryState::Recorded { complete: true, .. }
                    )
                    && entry.folder == shown.folder
                    && entry.started_utc.as_deref() == Some(header.started_utc.as_str())
                    && format!("{}-{}", header.started_utc, header.run) == RESULTS_FOLDER
                    && frame.history_rows.iter().any(|row| {
                        row.label
                            .as_ref()
                            .is_some_and(|text| text.contains(header.started_utc.as_str()))
                    })
                    && frame.visible_rows.iter().any(|row| {
                        row.label
                            .as_ref()
                            .is_some_and(|text| text.contains("Rail and measurements"))
                    })
                    && shown.rows.iter().any(|row| {
                        row.verdict == hbs_schema::Verdict::Fail
                            && row.title.as_ref() == "expect main.current in 1 A .. 2 A"
                            && !row.evidence.is_empty()
                    })
            }
            Self::Bench => panel("hbstudio.panel.bench"),
            Self::Wizard => {
                matches!(shell.overlay(), Some(ShellOverlay::Dialog { id }) if id.as_str() == "hbstudio.setup")
            }
            Self::Monitor => {
                panel("hbstudio.panel.monitor") && !app.monitor_panel()?.read(cx).rows().is_empty()
            }
            Self::Conversation => {
                panel("hbstudio.panel.conversation")
                    && panel("hbstudio.panel.review")
                    && app.review_panel()?.read(cx).row_changes(0, cx).is_some()
            }
            Self::Packs => panel("hbstudio.panel.packs"),
            Self::Settings => unreachable!(),
            Self::Palette => shell.palette().is_some(),
        };
        ready.then(|| app.main_window()).flatten()
    }
}
