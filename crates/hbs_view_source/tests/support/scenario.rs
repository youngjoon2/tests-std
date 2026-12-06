//! The means of the part-2 tests (contract row c2; `hbs_view_source.md` 9.11): the files of
//! the editor scenario written to a scratch folder, the six workspace services of part 2 over
//! them, and one window that holds the outline panel and, once a document opened, its source
//! view.
//!
//! The window's root opens a document as the assembly does (`hbstudio.md` 49.4): it asks the
//! documents service, and on that request's `Opened` it builds the source view and reveals the
//! target in the same update, before any background work (an analysis among it) can run. What
//! the view held right then is kept ([`ScenarioHarness::frame_at_open`]): that is how a test
//! sees a reveal that waits for the first analysis.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AppContext, Context, Entity, FocusHandle, Focusable, Subscription, TestAppContext, Window, div,
    prelude::*, px,
};
use hbs_ui::{UiAppearance, focus_handle, focus_scope};
use hbs_view_source::fixtures::scenario::{scenario_product_files, scenario_project_files};
use hbs_view_source::{
    OutlineFrame, OutlineView, SourceNotice, SourceServices, SourceView, SourceViewError,
    SourceViewEvent, SourceViewFrame,
};
use hbs_workspace::{
    Analysis, DocumentAnalysis, DocumentEvent, DocumentId, DocumentSnapshot, Documents, NavTarget,
    Navigator, OpenRequest, PackPlaceInputs, Project, Registries, RegistryState, ScanLimits,
    WorkspaceContext,
};

use super::{Harness, Scratch, read_file};

/// The width of the outline panel in the scenario window.
const OUTLINE_WIDTH: f32 = 240.;

/// The six services of part 2, made in the order the assembly makes them (`hbstudio.md`
/// 49.20): documents, project, context, navigator, registries over the scratch product place,
/// analysis.
#[derive(Clone)]
pub struct ScenarioServices {
    pub documents: Entity<Documents>,
    pub project: Entity<Project>,
    pub context: Entity<WorkspaceContext>,
    pub navigator: Entity<Navigator>,
    pub registries: Entity<Registries>,
    pub analysis: Entity<Analysis>,
}

impl ScenarioServices {
    /// The services the views take: documents, navigator and analysis.
    pub fn source_services(&self) -> SourceServices {
        SourceServices::new(self.documents.clone(), self.navigator.clone())
            .with_analysis(self.analysis.clone())
    }
}

/// What the root kept of the document it opened.
struct Opened {
    id: DocumentId,
    view: Entity<SourceView>,
    /// The view's facts as the status bar's document group shows them, under the view (package
    /// UXR-RUN2: the check state, the packs and the breakpoints' note left the tool bar).
    facts: gpui::AnyView,
    /// The view's frame right after it was built and the target revealed.
    frame_at_open: SourceViewFrame,
    /// What `reveal` answered then.
    reveal: Result<(), SourceViewError>,
}

/// The window's root: the outline panel at the left and the source view of the opened
/// document (none until one opened).
pub struct ScenarioRoot {
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    services: SourceServices,
    outline: Entity<OutlineView>,
    /// The open request it waits for, with the target to reveal.
    waiting: Option<(OpenRequest, NavTarget)>,
    opened: Option<Opened>,
    /// The view's notices from its first moment on, oldest first.
    notices: Rc<RefCell<Vec<SourceNotice>>>,
    _subscriptions: Vec<Subscription>,
}

impl Render for ScenarioRoot {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let mut row = div().size_full().flex().flex_row().child(
            div()
                .w(px(OUTLINE_WIDTH))
                .h_full()
                .child(self.outline.clone()),
        );
        if let Some(opened) = &self.opened {
            row = row.child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(div().flex_1().min_h_0().child(opened.view.clone()))
                    .child(div().flex().child(opened.facts.clone())),
            );
        }
        focus_scope("scenario", &self.focus, style)
            .size_full()
            .child(row)
    }
}

impl ScenarioRoot {
    fn new(
        services: &ScenarioServices,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let source = services.source_services();
        // The outline panel takes tab index 1, the view 0 (the order of the shell's regions).
        let outline =
            cx.new(|cx| OutlineView::new(source.clone(), appearance.clone(), 1, window, cx));
        let subscriptions =
            vec![cx.subscribe_in(&services.documents, window, Self::document_event)];
        ScenarioRoot {
            appearance,
            focus: focus_handle(-1, cx),
            services: source,
            outline,
            waiting: None,
            opened: None,
            notices: Rc::default(),
            _subscriptions: subscriptions,
        }
    }

    /// On the awaited `Opened`: the view, then the reveal, in this one update.
    fn document_event(
        &mut self,
        _: &Entity<Documents>,
        event: &DocumentEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let DocumentEvent::Opened { request, id } = event else {
            return;
        };
        let Some((_, target)) = self.waiting.take_if(|(waiting, _)| waiting == request) else {
            return;
        };
        let services = self.services.clone();
        let appearance = self.appearance.clone();
        let id = *id;
        let view = cx.new(|cx| SourceView::new(services, id, appearance, 0, window, cx));
        let sink = Rc::clone(&self.notices);
        self._subscriptions
            .push(cx.subscribe(&view, move |_, _, event, _| {
                let SourceViewEvent::Notice(notice) = event;
                sink.borrow_mut().push(notice.clone());
            }));
        let reveal = view.update(cx, |view, cx| view.reveal(&target, window, cx));
        let frame_at_open = view.read(cx).frame(cx);
        let facts = view.update(cx, |view, cx| view.status_facts(cx));
        self.opened = Some(Opened {
            id,
            view,
            facts,
            frame_at_open,
            reveal,
        });
        cx.notify();
    }
}

/// The editor scenario's scratch folder, the six services over it and the window of
/// [`ScenarioRoot`]. One per test (the kit's key protection is installed once per
/// application).
pub struct ScenarioHarness {
    /// The window; its part is the root.
    pub ui: Harness<ScenarioRoot>,
    pub services: ScenarioServices,
    /// The project folder: `scenario_project_files()` under the scratch folder.
    pub project_root: PathBuf,
    /// The product pack place: `scenario_product_files()` under the scratch folder.
    pub product_place: PathBuf,
    scratch: Scratch,
}

impl ScenarioHarness {
    /// Writes the scenario's project folder (`project`) and product place (`packs`) into a new
    /// scratch folder (name prefix `prefix`), makes the six services, opens the window with
    /// the outline panel, opens the project folder and runs the pending work (the scan, the
    /// registry load). No document is open.
    pub fn new(cx: &mut TestAppContext, prefix: &str) -> ScenarioHarness {
        let scratch = Scratch::new(prefix);
        let project_root = scratch.root().join("project");
        let product_place = scratch.root().join("packs");
        for file in scenario_project_files() {
            let segments: Vec<&str> = ["project"]
                .into_iter()
                .chain(file.path.split('/'))
                .collect();
            scratch.write(&segments, file.bytes);
        }
        for file in scenario_product_files() {
            let segments: Vec<&str> = ["packs"].into_iter().chain(file.path.split('/')).collect();
            scratch.write(&segments, file.bytes);
        }
        let documents = cx.new(Documents::new);
        let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
        let context = cx.new(WorkspaceContext::new);
        let navigator = cx.new(Navigator::new);
        let places = PackPlaceInputs::new(Arc::from(product_place.as_path()));
        let registries =
            cx.new(|cx| Registries::new(places, project.clone(), documents.clone(), cx));
        let analysis = cx.new(|cx| {
            Analysis::new(
                documents.clone(),
                project.clone(),
                registries.clone(),
                context.clone(),
                cx,
            )
        });
        let services = ScenarioServices {
            documents,
            project,
            context,
            navigator,
            registries,
            analysis,
        };
        let root_services = services.clone();
        let mut ui = Harness::new(cx, move |appearance, window, cx| {
            cx.new(|cx| ScenarioRoot::new(&root_services, appearance, window, cx))
        });
        let project = services.project.clone();
        let opened = ui.cx.update(|_, cx| {
            project.update(cx, |project, cx| project.open_folder(&project_root, cx))
        });
        if let Err(error) = opened {
            panic!("opening the scenario's project folder was refused: {error:?}");
        }
        ui.draw();
        ScenarioHarness {
            ui,
            services,
            project_root,
            product_place,
            scratch,
        }
    }

    /// The absolute path of the project file at `relative` (`/` separators).
    pub fn path(&self, relative: &str) -> PathBuf {
        relative
            .split('/')
            .fold(self.project_root.clone(), |path, segment| {
                path.join(segment)
            })
    }

    /// Opens the project file at `relative` as the assembly does and reveals `target` in the
    /// update of its `Opened`, then runs the pending work and draws: by then the first
    /// analysis may have been published. What the view held at the reveal is
    /// [`ScenarioHarness::frame_at_open`]. Panics unless the document opened.
    pub fn open(&mut self, relative: &str, target: NavTarget) -> DocumentId {
        let path = self.path(relative);
        let documents = self.services.documents.clone();
        let root = self.ui.part.clone();
        let request = self.ui.cx.update(|_, cx| {
            let request = documents.update(cx, |documents, cx| documents.open(&path, cx));
            let Ok(request) = request else {
                panic!("opening {} was refused: {request:?}", path.display());
            };
            root.update(cx, |root, _| root.waiting = Some((request, target)));
            request
        });
        self.ui.draw();
        match self
            .ui
            .read(|root, _| root.opened.as_ref().map(|opened| opened.id))
        {
            Some(id) => id,
            None => panic!("{} ({request:?}) did not open", path.display()),
        }
    }

    /// The source view of the opened document.
    pub fn view(&mut self) -> Entity<SourceView> {
        match self
            .ui
            .read(|root, _| root.opened.as_ref().map(|opened| opened.view.clone()))
        {
            Some(view) => view,
            None => panic!("no document is open in the scenario window"),
        }
    }

    /// The source view's record of its last frame.
    pub fn frame(&mut self) -> SourceViewFrame {
        let view = self.view();
        self.ui.cx.update(|_, cx| view.read(cx).frame(cx))
    }

    /// The view's frame right after it was built and the open's target revealed, before any
    /// pending work ran.
    pub fn frame_at_open(&mut self) -> SourceViewFrame {
        match self.ui.read(|root, _| {
            root.opened
                .as_ref()
                .map(|opened| opened.frame_at_open.clone())
        }) {
            Some(frame) => frame,
            None => panic!("no document is open in the scenario window"),
        }
    }

    /// What `reveal` answered at the open.
    pub fn reveal_at_open(&mut self) -> Result<(), SourceViewError> {
        match self
            .ui
            .read(|root, _| root.opened.as_ref().map(|opened| opened.reveal))
        {
            Some(answer) => answer,
            None => panic!("no document is open in the scenario window"),
        }
    }

    /// The view's notices since the last call (from the view's first moment on), oldest
    /// first.
    pub fn notices(&mut self) -> Vec<SourceNotice> {
        self.ui.read(|root, _| root.notices.take())
    }

    /// The outline panel.
    pub fn outline(&mut self) -> Entity<OutlineView> {
        self.ui.read(|root, _| root.outline.clone())
    }

    /// The outline panel's record.
    pub fn outline_frame(&mut self) -> OutlineFrame {
        let outline = self.outline();
        self.ui.cx.update(|_, cx| outline.read(cx).frame(cx))
    }

    /// Moves focus to the source view's text and draws.
    pub fn focus_view(&mut self) {
        let view = self.view();
        let handle = self.ui.cx.update(|_, cx| view.read(cx).focus_handle(cx));
        self.ui.focus(&handle);
    }

    /// Moves focus to the outline panel and draws.
    pub fn focus_outline(&mut self) {
        let outline = self.outline();
        let handle = self.ui.cx.update(|_, cx| outline.read(cx).focus_handle(cx));
        self.ui.focus(&handle);
    }

    /// The documents service's snapshot of `id`. Panics when it holds none.
    pub fn snapshot(&mut self, id: DocumentId) -> Arc<DocumentSnapshot> {
        let documents = self.services.documents.clone();
        match self.ui.cx.update(|_, cx| documents.read(cx).snapshot(id)) {
            Some(snapshot) => snapshot,
            None => panic!("the documents service does not hold {id:?}"),
        }
    }

    /// The analysis service's published analysis of `id`; `None`: not analysed yet.
    pub fn analysis(&mut self, id: DocumentId) -> Option<Arc<DocumentAnalysis>> {
        let analysis = self.services.analysis.clone();
        self.ui.cx.update(|_, cx| analysis.read(cx).snapshot(id))
    }

    /// The registry service's state.
    pub fn registry(&mut self) -> Arc<RegistryState> {
        let registries = self.services.registries.clone();
        self.ui.cx.update(|_, cx| registries.read(cx).state())
    }

    /// Saves `id`, runs the pending work and returns the bytes of its file. Panics unless the
    /// answer is `Saved` for the revision the save started with.
    pub fn save(&mut self, id: DocumentId) -> Vec<u8> {
        let documents = self.services.documents.clone();
        let recorder = self.ui.record::<Documents, DocumentEvent>(&documents);
        let started = self
            .ui
            .cx
            .update(|_, cx| documents.update(cx, |documents, cx| documents.save(id, cx)));
        let Ok(revision) = started else {
            panic!("the save of {id:?} was refused: {started:?}");
        };
        self.ui.park();
        let answer = recorder.take().into_iter().find(|event| {
            matches!(
                event,
                DocumentEvent::Saved { id: i, .. } | DocumentEvent::SaveFailed { id: i, .. }
                    if *i == id
            )
        });
        match answer {
            Some(DocumentEvent::Saved { revision: r, .. }) if r == revision => {}
            other => panic!("the save of {revision:?} ended with {other:?}"),
        }
        let path = self.snapshot(id).path.clone();
        read_file(&path)
    }

    /// The bytes of the project file at `relative` now.
    pub fn file_bytes(&self, relative: &str) -> Vec<u8> {
        read_file(&self.path(relative))
    }

    /// The scratch folder's root.
    pub fn root(&self) -> &Path {
        self.scratch.root()
    }

    /// Sets the window's language, runs the pending work and draws a frame.
    pub fn set_language(&mut self, language: hbs_ui::UiLanguage) {
        let appearance = self.ui.read(|root, _| root.appearance.clone());
        self.ui
            .cx
            .update(|_, cx| appearance.update(cx, |a, cx| a.set_language(language, cx)));
        self.ui.draw();
    }

    /// Removes the scratch folder. Call it last in a test that passed.
    pub fn finish(self) {
        self.scratch.finish();
    }
}
