//! Documents and their tabs (`hbstudio.md` 49.4, 49.5, 49.6 item 1): one tab and one source
//! view per document, the dirty mark, saves and what follows them, the changed-on-disk
//! question, closing a tab.

use std::path::Path;
use std::sync::Arc;

use gpui::prelude::*;

use gpui::{AppContext, Context, Entity, SharedString, Subscription};
use hbs_shell::{DocumentTab, PromptEvent, TabError, TabEvent, TabId};
use hbs_view_source::{SourceNotice, SourceView, SourceViewEvent};
use hbs_workspace::{
    CloseError, DiskVersion, DocumentEvent, DocumentId, NavTarget, OpenError, OpenRequest,
    SaveError, SaveMode,
};

use super::{Assembly, name_of};
use crate::notices::NoticeLevel;
use crate::text::{
    CHANGED_ON_DISK_OVERWRITE, CHANGED_ON_DISK_RELOAD, changed_on_disk_prompt,
    closed_save_failed_text_in, create_failed_text_in, open_failed_text_in, reload_failed_text_in,
    reload_refused_text_in, save_error_text_in, tab_refused_text_in,
};

/// Named subviews offered by the two file formats in contract 49.31.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TabViews {
    Script,
    Csv,
    Toml,
}
impl TabViews {
    fn of(path: &Path) -> Option<Self> {
        match path.extension().and_then(|value| value.to_str()) {
            Some("csv") => Some(Self::Csv),
            Some("hbt") => Some(Self::Script),
            Some("toml") => Some(Self::Toml),
            _ => None,
        }
    }
}

/// The project-relative path is rebuilt on project changes. Its leaf inherits the source
/// toolbar's foreground so that a following test or step can be the current breadcrumb.
struct DocumentBreadcrumb {
    parts: Vec<SharedString>,
    tooltip: SharedString,
    appearance: Entity<hbs_ui::UiAppearance>,
}

impl DocumentBreadcrumb {
    fn new(
        project: Entity<hbs_workspace::Project>,
        path: Arc<Path>,
        appearance: Entity<hbs_ui::UiAppearance>,
        cx: &mut gpui::App,
    ) -> Entity<Self> {
        let parts = move |project: &hbs_workspace::Project| -> Vec<SharedString> {
            let state = project.state();
            let relative = super::folder_root(&state).and_then(|root| path.strip_prefix(root).ok());
            match relative {
                Some(relative) => relative
                    .components()
                    .map(|part| SharedString::from(part.as_os_str().to_string_lossy().into_owned()))
                    .collect(),
                None => vec![super::name_of(&path)],
            }
        };
        cx.new(|cx| {
            let initial = parts(project.read(cx));
            cx.subscribe(
                &project,
                move |trail: &mut Self, project, _: &hbs_workspace::ProjectEvent, cx| {
                    let next = parts(project.read(cx));
                    if trail.parts != next {
                        trail.tooltip = next.join(" › ").into();
                        trail.parts = next;
                        cx.notify();
                    }
                },
            )
            .detach();
            Self {
                tooltip: initial.join(" › ").into(),
                parts: initial,
                appearance,
            }
        })
    }
}

impl gpui::Render for DocumentBreadcrumb {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let text_style = window.text_style();
        let font_size = text_style.font_size.to_pixels(window.rem_size());
        let mut row = gpui::div()
            .id("document-breadcrumb")
            .debug_selector(|| "document-breadcrumb".into())
            .flex()
            .items_center()
            .gap(gpui::px(style.metrics.space()))
            .min_w_0()
            .overflow_hidden();
        for (index, part) in self.parts.iter().enumerate() {
            if index != 0 {
                row = row.child(style.breadcrumb_separator());
            }
            let label = part.clone();
            // Reserve a readable start in the actual toolbar font at every zoom level.
            let mut chars = part.chars();
            let mut prefix: String = chars.by_ref().take(1).collect();
            if chars.next().is_some() {
                prefix.push('…');
            }
            let run = gpui::TextRun {
                len: prefix.len(),
                font: text_style.font(),
                ..Default::default()
            };
            let minimum = window
                .text_system()
                .shape_line(prefix.into(), font_size, &[run], None)
                .width
                .ceil();
            row = row.child(
                hbs_ui::painted_text(part.clone())
                    .debug_selector(move || format!("document-crumb-{index}:{label}"))
                    .min_w(minimum)
                    .text_ellipsis()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .when(index + 1 < self.parts.len(), |label| {
                        label.text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                    }),
            );
        }
        let text = self.tooltip.clone();
        let appearance = self.appearance.clone();
        row.tooltip(move |_, cx| {
            cx.new(|cx| hbs_ui::Tooltip::new(text.clone(), appearance.clone(), cx))
                .into()
        })
    }
}

/// One document's tab: the shell's id, the view it holds, and the subscription to the view's
/// notices (dropped with the tab).
pub(super) struct OpenTab {
    pub(super) tab: TabId,
    pub(super) view: Entity<SourceView>,
    pub(super) steps: Option<Entity<hbs_view_steps::StepsView>>,
    pub(super) diagram: Option<Entity<hbs_view_diagram::DiagramView>>,
    /// The tab was activated once: its opening's activation came (FR-UXA-13).
    pub(super) shown: bool,
    _notices: Vec<Subscription>,
}

/// Why a document was asked to open.
pub(super) enum Purpose {
    /// A navigation request, the explorer's or the file finder's, or `open_document`.
    Navigate,
    /// A document of the session being restored, by the path the session named.
    Session(Arc<Path>),
    /// `설정: 설정 파일 열기` (49.5 item 6).
    SettingsFile,
    /// `키: 키 파일 열기` (contract change KEY-C, `hbstudio.md` KEY-C 4).
    KeymapFile,
    /// `탭: 닫은 탭 다시 열기` (package UXR-WORK): the caret where the tab had it.
    Reopen(Option<hbs_view_source::ViewPlace>),
}

/// An open request that waits for its answer.
pub(super) struct Opening {
    pub(super) target: NavTarget,
    pub(super) purpose: Purpose,
}

/// A changed-on-disk question on screen: its document, the version it showed, the path.
pub(super) struct Question {
    document: DocumentId,
    disk: DiskVersion,
    path: Arc<Path>,
}

/// Why a document was not shown in its tab: the shell's or the view's refusal, or a part of
/// the main window that is not there. Its notice is worded in either language (ADR 0037 A).
pub(super) enum ShowFailed {
    /// The shell refused to activate the tab or its source subview.
    Tab(TabError),
    /// The shell refused to open the tab for the document at `path`.
    Refused { path: Arc<Path>, error: TabError },
    /// The source view refused to reveal the target.
    View(hbs_view_source::SourceViewError),
    /// The main window, its shell or the source view is not there.
    NoWindow,
    /// The document or the main window's appearance is not there.
    NoDocument,
    /// No tab id could be made for the document.
    NoTabId,
}

impl crate::notices::NoticeError for ShowFailed {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            ShowFailed::Tab(error) => error.text_in(lang),
            ShowFailed::Refused { path, error } => tab_refused_text_in(lang, path, error),
            ShowFailed::View(error) => error.text_in(lang),
            ShowFailed::NoWindow => lang
                .label(
                    "The source window is unavailable",
                    "원문 창을 사용할 수 없음",
                )
                .to_owned(),
            ShowFailed::NoDocument => lang
                .label(
                    "The document or the source window is unavailable",
                    "문서 또는 원문 창을 사용할 수 없음",
                )
                .to_owned(),
            ShowFailed::NoTabId => lang
                .label(
                    "No document tab id can be made",
                    "문서 탭 식별자를 만들 수 없음",
                )
                .to_owned(),
        }
    }
}

impl Assembly {
    /// What the documents service reports (49.4, 49.5, 49.11).
    pub(super) fn document_event(&mut self, event: &DocumentEvent, cx: &mut Context<Self>) {
        match event {
            DocumentEvent::Opened { request, id } => self.opened(*request, *id, cx),
            DocumentEvent::OpenFailed {
                request,
                path,
                error,
            } => self.open_failed(*request, path, error, cx),
            DocumentEvent::Changed { id, .. } => {
                self.mark_dirty(*id, cx);
                self.walk_document_changed(*id, cx);
            }
            DocumentEvent::Reloaded { id } => {
                // Read again: the disk's mark is gone (package UXR-WORK).
                self.forget_disk_mark(*id, cx);
                self.mark_dirty(*id, cx);
                self.walk_document_changed(*id, cx);
            }
            DocumentEvent::Saved { id, .. } => {
                self.forget_disk_mark(*id, cx);
                self.saved(*id, cx)
            }
            DocumentEvent::SaveFailed { id, error, .. } => self.save_failed(*id, error, cx),
            DocumentEvent::Closed { id } => {
                if self.settings_document == Some(*id) {
                    self.settings_document = None;
                }
                if self.keymap_document == Some(*id) {
                    self.keymap_document = None;
                }
            }
            DocumentEvent::Created { id, .. } => self.show_document(*id, &NavTarget::Start, cx),
            DocumentEvent::CreateFailed { path, failure, .. } => self.translated_notice(
                NoticeLevel::Error,
                |lang| create_failed_text_in(lang, path, failure),
                cx,
            ),
            DocumentEvent::ReloadFailed { id, error } => {
                let path = self
                    .models
                    .documents
                    .read(cx)
                    .snapshot(*id)
                    .map(|snapshot| Arc::clone(&snapshot.path));
                // `Closed` is the last event of a document, so it is still open here.
                let path = path.unwrap_or_else(|| Arc::from(Path::new("")));
                self.translated_notice(
                    NoticeLevel::Error,
                    |lang| reload_failed_text_in(lang, &path, error),
                    cx,
                );
            }
        }
        self.refresh_document_status(cx);
        self.check_quit(cx);
    }

    /// An open request ended with the document `id` (49.4 item 2).
    fn opened(&mut self, request: OpenRequest, id: DocumentId, cx: &mut Context<Self>) {
        if let Some(place) = self.live_line.opening.remove(&request) {
            self.match_live_line(place, id, cx);
            return;
        }
        if let Some(line) = self.line_navigation.opening.remove(&request) {
            self.match_recorded_line(line, id, cx);
            return;
        }
        if self.walk_opened(request, id, cx) {
            return;
        }
        let opening = self.opens.remove(&request).unwrap_or(Opening {
            target: NavTarget::Start,
            purpose: Purpose::Navigate,
        });
        if matches!(opening.purpose, Purpose::SettingsFile) {
            self.settings_document = Some(id);
        }
        if matches!(opening.purpose, Purpose::KeymapFile) {
            self.keymap_document = Some(id);
        }
        self.show_document(id, &opening.target, cx);
        if let Purpose::Reopen(Some(place)) = opening.purpose {
            self.restore_view_place(id, place, cx);
        }
        if let Purpose::Session(path) = opening.purpose {
            self.restored(path, id, cx);
            self.restore_next(cx);
        }
    }

    /// An open request ended without a document: a notice, and no tab (49.4 item 3).
    fn open_failed(
        &mut self,
        request: OpenRequest,
        path: &Path,
        error: &OpenError,
        cx: &mut Context<Self>,
    ) {
        if let Some(place) = self.live_line.opening.remove(&request) {
            if self.live_line.current(&place) {
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| open_failed_text_in(lang, path, error),
                    cx,
                );
            }
            return;
        }
        if let Some(line) = self.line_navigation.opening.remove(&request) {
            self.answer_line(
                line.number,
                Err(super::nav_line::open_failed(path, error)),
                cx,
            );
            return;
        }
        if self.walk_open_failed(request, path, error, cx) {
            return;
        }
        let opening = self.opens.remove(&request);
        self.translated_notice(
            NoticeLevel::Error,
            |lang| open_failed_text_in(lang, path, error),
            cx,
        );
        if let Some(Opening {
            purpose: Purpose::Session(_),
            ..
        }) = opening
        {
            self.restore_next(cx);
        }
    }

    /// Shows the document `id` and reveals `target` (49.4 item 2): its tab is made active, or
    /// a view and its tab are made (title the file name, tooltip the whole path). Before the
    /// main window the document waits for it.
    pub(super) fn show_document(
        &mut self,
        id: DocumentId,
        target: &NavTarget,
        cx: &mut Context<Self>,
    ) {
        if self.shell.is_none() {
            self.early.push((id, target.clone()));
            return;
        }
        if let Err(error) = self.try_show_document(id, target, false, cx) {
            self.error_notice(NoticeLevel::Error, &error, cx);
        }
    }

    pub(super) fn try_show_document(
        &mut self,
        id: DocumentId,
        target: &NavTarget,
        source: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), ShowFailed> {
        // Shown again: a close that waited for its save no longer applies.
        self.close_after_save.remove(&id);
        if let Some(open) = self.tabs.get(&id) {
            let (tab, view) = (open.tab.clone(), open.view.clone());
            let source_id = self.fixed.view_ids[0].clone();
            // A place in the text is shown in the source (a problem's or an outline row's,
            // FR-UXA-16); the start of a document already open is no place: its tab comes
            // forward with the caret where it was (FR-UXA-47).
            let place = !matches!(target, NavTarget::Start);
            let shown = self.in_main_window(cx, |shell, window, cx| {
                shell
                    .update(cx, |shell, cx| shell.activate_tab(&tab, window, cx))
                    .map_err(ShowFailed::Tab)?;
                if (source || place)
                    && shell
                        .read(cx)
                        .subview(&tab)
                        .is_some_and(|current| current != source_id)
                {
                    shell
                        .update(cx, |s, cx| s.set_subview(&tab, &source_id, window, cx))
                        .map_err(ShowFailed::Tab)?;
                }
                if !place {
                    return Ok(());
                }
                view.update(cx, |view, cx| view.reveal(target, window, cx))
                    .map_err(ShowFailed::View)
            });
            self.refresh_title(cx);
            return shown.ok_or(ShowFailed::NoWindow)?;
        }
        let (Some(snapshot), Some(appearance)) = (
            self.models.documents.read(cx).snapshot(id),
            self.main_appearance.clone(),
        ) else {
            return Err(ShowFailed::NoDocument);
        };
        let Some(tab) = TabId::new(format!("hbstudio.document.{id:?}")) else {
            return Err(ShowFailed::NoTabId);
        };
        // The run's one set of services, with the analysis when there is one (49.23 item 1).
        let services = self.services.clone();
        let Some(view) = self.in_main_window(cx, |_, window, cx| {
            cx.new(|cx| SourceView::new(services, id, appearance.clone(), 0, window, cx))
        }) else {
            return Err(ShowFailed::NoWindow);
        };
        // Subscribed before the tab opens and the view reveals, so that a notice of the
        // reveal reaches the log (a subscription is active from the next effect on).
        let notices = cx.subscribe(&view, |this, _, event: &SourceViewEvent, cx| {
            this.source_notice(event, cx)
        });
        let title = name_of(&snapshot.path);
        let tooltip: SharedString = snapshot.path.display().to_string().into();
        let dirty = snapshot.dirty;
        let analysis = self.models.analysis().cloned();
        let documents = self.models.documents.clone();
        let navigator = self.models.navigator.clone();
        let kind =
            TabViews::of(&snapshot.path).filter(|k| *k != TabViews::Toml || analysis.is_some());
        let registries = self.models.registries().cloned();
        let fixed = self.fixed.clone();
        let form_kind = snapshot
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| {
                if n.ends_with(".dut.toml") {
                    Some(true)
                } else if n.ends_with(".bench.toml") {
                    Some(false)
                } else {
                    None
                }
            });
        let form_services = self
            .models
            .registries()
            .map(|regs| (regs.clone(), self.models.station.clone()));
        let source_preferred = source || !matches!(target, NavTarget::Start);
        let default_form = form_kind.is_some() && form_services.is_some() && !source_preferred;
        let project = self.models.project.clone();
        let document_path = snapshot.path.clone();
        let mut form_events = Vec::new();
        let self_weak = cx.weak_entity();
        let opened = self.in_main_window(cx, |shell, window, cx| {
            let mut dut_form = None;
            let (document_tab, steps, diagram) = if let Some(kind) = kind {
                use hbs_workspace::scenario_file::Format;
                let format = match kind {
                    TabViews::Script => Some(Format::Hbt),
                    TabViews::Csv => Some(Format::Csv),
                    TabViews::Toml => None,
                };
                let source = if kind == TabViews::Csv {
                    let raw = cx.new(|cx| {
                        hbs_view_source::TestFormatView::new(
                            id,
                            Format::Csv,
                            true,
                            documents.clone(),
                            registries.clone(),
                            appearance.clone(),
                            cx,
                        )
                    });
                    hbs_shell::Subview::new(
                        fixed.view_ids[0].clone(),
                        fixed.csv_label.clone(),
                        raw,
                        cx,
                    )
                } else {
                    let label = if kind == TabViews::Script {
                        fixed.hbt_label.clone()
                    } else {
                        fixed.view_labels[0].clone()
                    };
                    hbs_shell::Subview::new(fixed.view_ids[0].clone(), label, view.clone(), cx)
                };
                let mut rest = Vec::new();
                if let Some(format) = format {
                    let derived = cx.new(|cx| {
                        hbs_view_source::TestFormatView::new(
                            id,
                            format,
                            false,
                            documents.clone(),
                            registries.clone(),
                            appearance.clone(),
                            cx,
                        )
                    });
                    if format == Format::Hbt {
                        let shell = shell.downgrade();
                        derived.update(cx, |view, cx| {
                            view.bind_csv_export(
                                move |window, cx| {
                                    let _ = shell.update(cx, |s, cx| {
                                        s.run_command(super::test_file::EXPORT, window, cx)
                                    });
                                },
                                cx,
                            )
                        });
                    }
                    // A refusal row of the converted view leads to its line of the source
                    // (FR-UXA-57).
                    let weak = self_weak.clone();
                    form_events.push(cx.subscribe(
                        &derived,
                        move |_, event: &hbs_view_source::TestFormatEvent, cx| {
                            let hbs_view_source::TestFormatEvent::GoToLine(number) = *event;
                            let _ = weak.update(cx, |a, cx| a.go_to_source_line(id, number, cx));
                        },
                    ));
                    let label = if format == Format::Hbt {
                        fixed.csv_label.clone()
                    } else {
                        fixed.hbt_label.clone()
                    };
                    rest.push(hbs_shell::Subview::new(
                        fixed.format_id.clone(),
                        label,
                        derived,
                        cx,
                    ));
                }
                if let Some(is_dut) = form_kind
                    && let Some((registries, station)) = form_services
                {
                    let weak = self_weak.clone();
                    if is_dut {
                        let services = hbs_view_dut::DutServices {
                            documents: documents.clone(),
                            registries,
                            station,
                        };
                        let form = cx.new(|cx| {
                            hbs_view_dut::DutView::new(
                                services,
                                id,
                                appearance.clone(),
                                0,
                                window,
                                cx,
                            )
                        });
                        dut_form = Some(form.clone());
                        form_events.push(cx.subscribe(
                            &form,
                            move |_, _: &hbs_view_dut::DutEvent, cx| {
                                let _ = weak.update(cx, |a, cx| {
                                    let _ = a.try_show_document(id, &NavTarget::Start, true, cx);
                                });
                            },
                        ));
                        rest.push(hbs_shell::Subview::new(
                            fixed.form_id.clone(),
                            fixed.form_label.clone(),
                            form,
                            cx,
                        ));
                    } else {
                        let services = hbs_view_bench::BenchEditorServices {
                            documents: documents.clone(),
                            registries,
                            station,
                        };
                        let form = cx.new(|cx| {
                            hbs_view_bench::BenchEditor::new(
                                services,
                                id,
                                appearance.clone(),
                                0,
                                window,
                                cx,
                            )
                        });
                        form_events.push(cx.subscribe(
                            &form,
                            move |_, event: &hbs_view_bench::BenchEditorEvent, cx| {
                                let _ = weak.update(cx, |a, cx| match event {
                                    hbs_view_bench::BenchEditorEvent::OpenFile(_) => {
                                        let _ =
                                            a.try_show_document(id, &NavTarget::Start, true, cx);
                                    }
                                    hbs_view_bench::BenchEditorEvent::AddDevice(id) => {
                                        a.page_add_device(*id, cx)
                                    }
                                    hbs_view_bench::BenchEditorEvent::Choose(choice) => {
                                        a.page_choose(*choice, cx)
                                    }
                                    // The 「이 PC」 section wrote the bench's local layer
                                    // (ADR 0057): the bench panel reads its values again.
                                    hbs_view_bench::BenchEditorEvent::LocalLayerWritten => {
                                        if let Some(panel) = a.bench_panel() {
                                            panel.update(cx, |p, cx| p.local_layer_written(cx));
                                        }
                                    }
                                });
                            },
                        ));
                        rest.push(hbs_shell::Subview::new(
                            fixed.form_id.clone(),
                            fixed.form_label.clone(),
                            form,
                            cx,
                        ));
                    }
                }
                let (steps, diagram) =
                    if let Some(analysis) = analysis.filter(|_| kind == TabViews::Script) {
                        let service = hbs_view_steps::StepsServices::new(
                            documents.clone(),
                            navigator.clone(),
                            analysis.clone(),
                        );
                        let steps = hbs_view_steps::create_steps(
                            id,
                            service,
                            appearance.clone(),
                            0,
                            window,
                            cx,
                        );
                        let service =
                            hbs_view_diagram::DiagramServices::new(documents, navigator, analysis);
                        let diagram = hbs_view_diagram::create_diagram(
                            id,
                            service,
                            appearance.clone(),
                            0,
                            window,
                            cx,
                        );
                        rest.push(hbs_shell::Subview::new(
                            fixed.view_ids[1].clone(),
                            fixed.view_labels[1].clone(),
                            steps.clone(),
                            cx,
                        ));
                        rest.push(hbs_shell::Subview::new(
                            fixed.view_ids[2].clone(),
                            fixed.view_labels[2].clone(),
                            diagram.clone(),
                            cx,
                        ));
                        (Some(steps), Some(diagram))
                    } else {
                        (None, None)
                    };
                (
                    DocumentTab::with_subviews(tab.clone(), title, source, rest),
                    steps,
                    diagram,
                )
            } else {
                (
                    DocumentTab::new(tab.clone(), title, view.clone(), cx),
                    None,
                    None,
                )
            };
            let document_tab = if matches!(kind, Some(TabViews::Script | TabViews::Csv))
                || (kind == Some(TabViews::Toml) && form_kind.is_some())
            {
                let path = DocumentBreadcrumb::new(project, document_path, appearance.clone(), cx);
                if kind == Some(TabViews::Script) {
                    let tools = view.update(cx, |source, cx| source.editor_toolbar(path, cx));
                    document_tab.editor_toolbar(tools, hbs_shell::RUN_START)
                } else if let Some(form) = dut_form {
                    let tools = form.update(cx, |view, cx| view.editor_toolbar(path.into(), cx));
                    document_tab.editor_toolbar(tools, None)
                } else {
                    document_tab.editor_toolbar(path, None)
                }
            } else {
                document_tab
            };
            shell.update(cx, |shell, cx| {
                shell.open_tab(document_tab.tooltip(tooltip).dirty(dirty), window, cx)
            })?;
            if default_form {
                shell.update(cx, |shell, cx| {
                    shell.set_subview(&tab, &fixed.form_id, window, cx)
                })?;
            }
            Ok::<_, TabError>((
                view.update(cx, |view, cx| view.reveal(target, window, cx)),
                steps,
                diagram,
            ))
        });
        let result = match opened {
            Some(Ok((revealed, steps, diagram))) => {
                self.parts.documents.borrow_mut().insert(
                    tab.clone(),
                    super::register::DocumentViews {
                        source: view.clone(),
                        kind,
                    },
                );
                // A name like `TC.CSV` opens as a plain document: say why it is no test
                // file (FR-UXA-48).
                if let Some(found) =
                    hbs_workspace::scenario_file::letter_case_suffix(&snapshot.path)
                {
                    let path = snapshot.path.clone();
                    self.translated_notice(
                        NoticeLevel::Warning,
                        |lang| {
                            format!(
                                "{}: {}",
                                path.display(),
                                hbs_workspace::scenario_file::FileError::LetterCase {
                                    found: found.clone()
                                }
                                .message(crate::text::model_language(lang))
                            )
                        },
                        cx,
                    );
                }
                let mut subscriptions = vec![
                    notices,
                    cx.observe(&view, move |assembly, _, cx| {
                        if assembly.active_document(cx) == Some(id) {
                            assembly.refresh_document_indicators(cx);
                        }
                    }),
                    cx.subscribe(
                        &view,
                        move |this, _, e: &hbs_view_source::AuthorLine, cx| {
                            this.schedule_author(id, e.0, cx)
                        },
                    ),
                    // The run markers of the `test` lines (package UXR-TEST).
                    cx.subscribe(
                        &view,
                        move |this, _, e: &hbs_view_source::RunMarkerAction, cx| {
                            this.marker_action(id, e, cx)
                        },
                    ),
                    // The quick fix `선언된 이름에서 고르기…` (package UXR-FIN).
                    cx.subscribe(
                        &view,
                        move |this, _, e: &hbs_view_source::ChooseDeclaredName, cx| {
                            this.choose_declared(id, e, cx)
                        },
                    ),
                ];
                subscriptions.extend(form_events);
                if let Some(view) = &steps {
                    subscriptions.push(cx.subscribe(
                        view,
                        move |this, _, e: &hbs_view_steps::AuthorCard, cx| {
                            this.schedule_author(id, e.0, cx)
                        },
                    ));
                    subscriptions.push(cx.subscribe(view, |this, _, event, cx| {
                        let hbs_view_steps::StepsEvent::Notice(msg) = event;
                        this.translated_notice(
                            NoticeLevel::Warning,
                            |lang| lang.select(msg.english.clone(), msg.korean.clone()),
                            cx,
                        );
                    }));
                    // A [Go to line] of a move's report shows that line in the source subview
                    // (FX-UI2e, FX-LANE request 3). The line is the shared selection already,
                    // which the source follows with its caret at the line's start (49.31 item
                    // 6): the tab comes forward with its source subview, no other place is set.
                    subscriptions.push(cx.subscribe(
                        view,
                        move |this, _, _: &hbs_view_steps::GoToLine, cx| {
                            if let Err(error) =
                                this.try_show_document(id, &NavTarget::Start, true, cx)
                            {
                                this.error_notice(NoticeLevel::Warning, &error, cx);
                            }
                        },
                    ));
                }
                self.tabs.insert(
                    id,
                    OpenTab {
                        tab,
                        view,
                        steps,
                        diagram,
                        shown: false,
                        _notices: subscriptions,
                    },
                );
                self.mark_draft(id, cx);
                // The run markers' judgment, a value given now and each time something it
                // reads changes (package UXR-W3K).
                self.give_row_judgments(cx);
                revealed.map_err(ShowFailed::View)
            }
            Some(Err(error)) => {
                // No tab: the document would be open where nobody sees it.
                self.close_document(id, cx);
                Err(ShowFailed::Refused {
                    path: snapshot.path.clone(),
                    error,
                })
            }
            None => Err(ShowFailed::NoWindow),
        };
        self.refresh_title(cx);
        result
    }

    /// Shows the source of `id` at its 1-based line `number` (a refusal row of a converted
    /// view, FR-UXA-57); a line the text no longer has is a notice.
    pub(super) fn go_to_source_line(
        &mut self,
        id: DocumentId,
        number: usize,
        cx: &mut Context<Self>,
    ) {
        let line = self
            .models
            .documents
            .read(cx)
            .snapshot(id)
            .and_then(|snapshot| {
                snapshot
                    .text
                    .lines()
                    .get(number.checked_sub(1)?)
                    .map(|line| line.id)
            });
        let Some(line) = line else {
            self.error_notice(
                NoticeLevel::Warning,
                &ShowFailed::View(hbs_view_source::SourceViewError::UnknownDocument),
                cx,
            );
            return;
        };
        if let Err(error) = self.try_show_document(id, &NavTarget::Line(line), true, cx) {
            self.error_notice(NoticeLevel::Warning, &error, cx);
        }
    }

    /// The view's notice, with its text (49.4 item 7, 49.23 item 2). A refusal the user can
    /// act on is a warning: a refused input, a completion that cannot be shown now, a fix of a
    /// stale analysis. The rest are failures, a refused fix among them (an internal mismatch,
    /// ER-4).
    fn source_notice(&mut self, event: &SourceViewEvent, cx: &mut Context<Self>) {
        let SourceViewEvent::Notice(notice) = event;
        let level = match notice {
            SourceNotice::Rejected(_)
            | SourceNotice::CompletionUnavailable(_)
            | SourceNotice::FixStale => NoticeLevel::Warning,
            _ => NoticeLevel::Error,
        };
        self.translated_notice(level, |lang| notice.text(lang), cx);
    }

    /// The tab of `id` shows the draft mark of its document (ADR 0056, package CSVD-G):
    /// `초안(변환 안 된 줄 <n>)` / `Draft (<n> unconverted lines)` after the title while the
    /// published analysis of the document holds `n` `unconverted` lines, no mark once it holds
    /// none (`hbs_shell::Shell::set_tab_mark`).
    pub(super) fn mark_draft(&mut self, id: DocumentId, cx: &mut gpui::App) {
        let (Some(tab), Some(shell)) = (self.tab_of(id), self.shell.clone()) else {
            return;
        };
        let lines = self
            .models
            .analysis()
            .and_then(|analysis| analysis.read(cx).snapshot(id))
            .map_or(0, |analysis| analysis.unconverted.len());
        let language = crate::text::model_language(self.parts.look().language);
        let mark = (lines > 0).then(|| hbs_workspace::draft_label(lines, language).into());
        if let Err(error) = shell.update(cx, |shell, cx| shell.set_tab_mark(&tab, mark, cx)) {
            self.error_notice(NoticeLevel::Error, &error, cx);
        }
    }

    /// Every tab's draft mark again, in the window's language (a language change).
    pub(super) fn refresh_draft_marks(&mut self, cx: &mut gpui::App) {
        let ids: Vec<DocumentId> = self.tabs.keys().copied().collect();
        for id in ids {
            self.mark_draft(id, cx);
        }
    }

    /// The tab of `id` shows the document's dirty flag (49.4 item 5).
    fn mark_dirty(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        let (Some(tab), Some(shell)) = (self.tab_of(id), self.shell.clone()) else {
            return;
        };
        let Some(snapshot) = self.models.documents.read(cx).snapshot(id) else {
            return;
        };
        let marked = shell.update(cx, |shell, cx| {
            shell.set_tab_dirty(&tab, snapshot.dirty, cx)
        });
        if let Err(error) = marked {
            self.error_notice(NoticeLevel::Error, &error, cx);
        }
    }

    /// What the shell reports about a document tab (49.4, 49.5, 49.6 item 1).
    pub(super) fn tab_event(&mut self, event: &TabEvent, cx: &mut Context<Self>) {
        match event {
            TabEvent::Opened { .. } => {}
            TabEvent::Activated { id } => {
                self.refresh_document_status(cx);
                self.refresh_title(cx);
                // The visible document is the one the shared selection names (FR-UXA-4).
                if let Some(view) = self.source_view(id) {
                    view.update(cx, |view, cx| view.share_selection(cx));
                }
                // A CSV test has no edit to lose: coming back to its tab reads the file again,
                // so its views show the bytes an import reads now (FR-UXA-13). The activation
                // of its opening comes right after the read.
                let again =
                    self.tabs.iter_mut().find(|(_, open)| open.tab == *id).map(
                        |(document, open)| (*document, std::mem::replace(&mut open.shown, true)),
                    );
                if let Some((document, true)) = again {
                    self.reload_csv(document, cx);
                }
            }
            TabEvent::SaveRequested { id, then_close } => self.save_requested(id, *then_close, cx),
            TabEvent::Closed { id } => self.tab_closed(id, cx),
            // Subviews share the document and dirty flag. The shell owns their focus and redraw.
            TabEvent::SubviewChanged { .. } => self.refresh_document_indicators(cx),
        }
    }

    /// Reads the CSV test `id` again from its file (`Documents::reload`): a CSV test is
    /// read-only, so there is no edit to lose, and its views show what is on disk now
    /// (FR-UXA-13). A document of another kind, and one that is saving, is left as it is.
    pub(super) fn reload_csv(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        let Some(path) = self
            .models
            .documents
            .read(cx)
            .snapshot(id)
            .filter(|snapshot| {
                hbs_workspace::kind_of(&snapshot.path) == hbs_workspace::FileKind::TestCsv
                    && snapshot.saving.is_none()
            })
            .map(|snapshot| snapshot.path.clone())
        else {
            return;
        };
        if let Err(error) = self
            .models
            .documents
            .update(cx, |documents, cx| documents.reload(id, cx))
        {
            self.translated_notice(
                NoticeLevel::Error,
                |lang| reload_refused_text_in(lang, &path, &error),
                cx,
            );
        }
    }

    /// `SaveRequested`: the document's save (49.5 item 1). A save refused at once is a failed
    /// save first and a notice (49.5 item 3).
    pub(super) fn save_requested(&mut self, tab: &TabId, then_close: bool, cx: &mut Context<Self>) {
        self.save_selected_tab(tab, then_close, None, cx)
    }

    pub(super) fn save_selected_tab(
        &mut self,
        tab: &TabId,
        then_close: bool,
        selected: Option<Arc<hbs_workspace::HeldPath>>,
        cx: &mut Context<Self>,
    ) {
        if !then_close
            && self
                .shell
                .as_ref()
                .and_then(|shell| shell.read(cx).subview(tab))
                .as_ref()
                == Some(&self.fixed.format_id)
        {
            self.report(tab, false, cx);
            self.translated_notice(
                NoticeLevel::Warning,
                |l| l.label("Read-only", "읽기 전용"),
                cx,
            );
            return;
        }
        let Some(id) = self.document_of(tab) else {
            self.report(tab, false, cx);
            return;
        };
        if let Some(view) = self.source_view(tab) {
            let committed = self.in_main_window(cx, |_, window, cx| {
                view.update(cx, |view, cx| view.commit_composition(window, cx))
            });
            match committed {
                Some(Ok(())) => {}
                Some(Err(error)) => {
                    self.report(tab, false, cx);
                    self.error_notice(NoticeLevel::Error, &error, cx);
                    return;
                }
                None => {
                    self.report(tab, false, cx);
                    return;
                }
            }
        }
        let saving = self.models.documents.update(cx, |documents, cx| {
            documents.save_selected(id, hbs_workspace::SaveMode::IfUnchanged, selected, cx)
        });
        match saving {
            Ok(_) => {
                if then_close {
                    self.then_close.insert(id);
                }
                // A save that starts emits nothing; the snapshot says `saving` from here on.
                self.refresh_document_status(cx);
            }
            Err(error) => {
                self.report(tab, false, cx);
                self.translated_notice(
                    NoticeLevel::Error,
                    |lang| save_error_text_in(lang, &error),
                    cx,
                );
            }
        }
    }

    /// Tells the shell that a requested save of `tab` wrote (`saved`) or did not (48.6
    /// item 6). The shell refuses only a tab it does not hold.
    fn report(&mut self, tab: &TabId, saved: bool, cx: &mut Context<Self>) {
        let Some(shell) = self.shell.clone() else {
            return;
        };
        let reported = shell.update(cx, |shell, cx| {
            if saved {
                shell.report_saved(tab, cx)
            } else {
                shell.report_save_failed(tab, cx)
            }
        });
        if let Err(error) = reported {
            self.error_notice(NoticeLevel::Error, &error, cx);
        }
    }

    /// `Saved` (49.5 item 2): the dirty mark first (the shell reads it when it counts the
    /// report for a pending close), the report, the close a `then_close` waits for, a close
    /// that waited for the save, and the settings read after the settings file was saved.
    fn saved(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        self.mark_dirty(id, cx);
        if let Some(tab) = self.tab_of(id) {
            self.report(&tab, true, cx);
            if self.then_close.remove(&id) {
                let closed = self.in_main_window(cx, |shell, window, cx| {
                    shell.update(cx, |shell, cx| shell.request_close_tab(&tab, window, cx))
                });
                if let Some(Err(error)) = closed {
                    self.error_notice(NoticeLevel::Warning, &error, cx);
                }
            }
        }
        self.then_close.remove(&id);
        if self.settings_document == Some(id) {
            self.models
                .settings
                .update(cx, |settings, cx| settings.reload(cx));
        }
        // The key file saved as a document is read again (`hbs_keymap.md` 7.1).
        if self.keymap_document == Some(id) {
            self.keymap_document_saved(cx);
        }
        if self.close_after_save.remove(&id) {
            self.close_document(id, cx);
        }
    }

    /// `SaveFailed` (49.5 items 3 and 4): first the failed save for the shell; the cause stays
    /// in the snapshot for the document item. Only then, for a file changed on disk whose tab
    /// is open, the question. A document whose tab was closed while it was written has no item
    /// to show the cause and no tab to ask in: its failure is a notice with its path, and then
    /// it closes (49.5 item 7; package S2-RF-G).
    fn save_failed(&mut self, id: DocumentId, error: &SaveError, cx: &mut Context<Self>) {
        let tab = self.tab_of(id);
        if let Some(tab) = &tab {
            self.report(tab, false, cx);
        }
        self.mark_dirty(id, cx);
        self.then_close.remove(&id);
        if self.close_after_save.remove(&id) {
            // `Closed` is the last event of a document, so it is still open here and its path is
            // known; were it not, the cause is shown without one.
            let snapshot = self.models.documents.read(cx).snapshot(id);
            self.translated_notice(
                NoticeLevel::Error,
                |lang| match &snapshot {
                    Some(snapshot) => closed_save_failed_text_in(lang, &snapshot.path, error),
                    None => save_error_text_in(lang, error),
                },
                cx,
            );
            self.close_document(id, cx);
            return;
        }
        if let (SaveError::ChangedOnDisk { disk }, Some(tab)) = (error, tab) {
            self.ask_changed_on_disk(id, &tab, disk.clone(), error, cx);
        }
    }

    /// The changed-on-disk question for the tab `tab` (49.5 item 4). A question that cannot
    /// be shown now (another layer is up) leaves the failure as a notice; the next save asks
    /// again (49.19 reading 1).
    fn ask_changed_on_disk(
        &mut self,
        id: DocumentId,
        tab: &TabId,
        disk: DiskVersion,
        error: &SaveError,
        cx: &mut Context<Self>,
    ) {
        self.ask_disk_question_or(id, tab, disk, Some(error), cx);
    }

    /// The changed-on-disk question of `파일: 디스크에서 다시 읽기` (package UXR-WORK): the
    /// same question and answers as after a refused save; a question that cannot be shown now
    /// is the shell's refusal as a notice.
    pub(super) fn ask_disk_question(
        &mut self,
        id: DocumentId,
        tab: &TabId,
        disk: DiskVersion,
        cx: &mut Context<Self>,
    ) {
        self.ask_disk_question_or(id, tab, disk, None, cx);
    }

    fn ask_disk_question_or(
        &mut self,
        id: DocumentId,
        tab: &TabId,
        disk: DiskVersion,
        error: Option<&SaveError>,
        cx: &mut Context<Self>,
    ) {
        let Some(shell) = self.shell.clone() else {
            return;
        };
        let title = shell
            .read(cx)
            .tabs()
            .iter()
            .find(|info| info.id == *tab)
            .map(|info| info.title.clone());
        let (Some(title), Some(snapshot)) = (title, self.models.documents.read(cx).snapshot(id))
        else {
            return;
        };
        let Ok(spec) = changed_on_disk_prompt(&title) else {
            if let Some(error) = error {
                self.translated_notice(
                    NoticeLevel::Error,
                    |lang| save_error_text_in(lang, error),
                    cx,
                );
            }
            return;
        };
        let prompt: SharedString = format!("hbstudio.changed_on_disk.{}", self.next_prompt).into();
        self.next_prompt += 1;
        let asked = self.in_main_window(cx, |shell, window, cx| {
            shell.update(cx, |shell, cx| {
                shell.open_prompt(prompt.clone(), spec, window, cx)
            })
        });
        match asked {
            Some(Ok(())) => {
                self.prompts.insert(
                    prompt,
                    Question {
                        document: id,
                        disk,
                        path: Arc::clone(&snapshot.path),
                    },
                );
            }
            Some(Err(refused)) => self.translated_notice(
                NoticeLevel::Error,
                |lang| match error {
                    Some(error) => save_error_text_in(lang, error),
                    None => crate::text::command_failed_text(
                        super::commands::command_title_in(super::work::FILE_RELOAD, lang),
                        &refused.text_in(lang),
                    ),
                },
                cx,
            ),
            None => {}
        }
    }

    /// The answer to a changed-on-disk question (49.5 item 4). No answer closes the window:
    /// a pending close ended before the question (49.5 item 5).
    pub(super) fn prompt_event(&mut self, event: &PromptEvent, cx: &mut Context<Self>) {
        let PromptEvent::Answered { id, choice } = event;
        if let Some(view) = self.results_view()
            && view.update(cx, |v, cx| v.removal_answer(id, *choice, cx))
        {
            return;
        }
        if let Some(p) = self.packs_panel()
            && p.update(cx, |p, cx| p.answer_prompt(id, *choice, cx))
        {
            // A wizard that waited behind the pack manager's allow flow comes back.
            self.after_pack_confirmation(cx);
            return;
        }
        if self.setup_answer(id, *choice, cx) {
            return;
        }
        if self.permits_answer(id, *choice, cx) {
            return;
        }
        if self.bench_answer(id, *choice, cx) {
            return;
        }
        // The key list's second answer opens the key editor (`hbstudio.md` KEY-C 5).
        if id.as_ref() == super::menu::KEYS {
            if *choice == super::menu_help::OPEN_KEY_EDITOR {
                self.keymap_command(super::keys::KEYMAP_OPEN, cx);
            }
            return;
        }
        let Some(question) = self.prompts.remove(id) else {
            return;
        };
        let document = question.document;
        match *choice {
            CHANGED_ON_DISK_RELOAD => {
                let reloading = self
                    .models
                    .documents
                    .update(cx, |documents, cx| documents.reload(document, cx));
                if let Err(error) = reloading {
                    self.translated_notice(
                        NoticeLevel::Error,
                        |lang| reload_refused_text_in(lang, &question.path, &error),
                        cx,
                    );
                }
            }
            CHANGED_ON_DISK_OVERWRITE => {
                let mode = SaveMode::Overwrite {
                    seen: question.disk,
                };
                let saving = self
                    .models
                    .documents
                    .update(cx, |documents, cx| documents.save_with(document, mode, cx));
                match saving {
                    Ok(_) => self.refresh_document_status(cx),
                    Err(error) => self.translated_notice(
                        NoticeLevel::Error,
                        |lang| save_error_text_in(lang, &error),
                        cx,
                    ),
                }
            }
            // `CHANGED_ON_DISK_CANCEL` (also `escape`): nothing; the document stays dirty.
            _ => {}
        }
    }

    /// `Closed` (49.6 item 1): out of the map, the view let go, then the document closed; a
    /// document that is being written closes when its save ends.
    fn tab_closed(&mut self, tab: &TabId, cx: &mut Context<Self>) {
        let Some(id) = self.document_of(tab) else {
            return;
        };
        // For `탭: 닫은 탭 다시 열기`, before the view is let go (package UXR-WORK).
        self.keep_closed_tab(tab, cx);
        self.disk_marks.remove(&id);
        self.tabs.remove(&id);
        self.parts.documents.borrow_mut().remove(tab);
        self.then_close.remove(&id);
        self.prompts.retain(|_, question| question.document != id);
        self.close_document(id, cx);
        self.refresh_document_status(cx);
        self.refresh_title(cx);
    }

    /// Closes the document `id`, or, while it is being written, when that write ends.
    pub(super) fn close_document(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        let closing = self
            .models
            .documents
            .update(cx, |documents, cx| documents.close(id, cx));
        match closing {
            Ok(()) => {}
            Err(CloseError::Saving) => {
                self.close_after_save.insert(id);
            }
            // Not open any more: nothing is left to close.
            Err(_) => {}
        }
    }
}
