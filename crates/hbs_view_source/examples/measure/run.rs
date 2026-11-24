//! One document measured in a `SourceView` on gpui's test platform: no native window, no
//! real platform (`gpui_platform`, S2-CG decisions 13), no OS input. The documents service
//! opens the file from a scratch folder under the worktree's `target\testkit\` (TS-12).
//!
//! The test platform draws a window whose entities notified when the update that notified
//! ends, so one update that sends one event holds the event, the effects it caused and every
//! frame they asked for. The root view notes the time each frame starts (its `render` runs
//! first in every frame); a frame ends where the next one starts or where the update ends.

use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AppContext, Context, Entity, FocusHandle, Focusable, InputEvent, Keystroke, Modifiers, Pixels,
    ScrollDelta, ScrollEvent, ScrollSource, SharedString, Size, TestAppContext, TextRun,
    TouchPhase, VisualTestContext, Window, black, font, point, prelude::*, px, size,
};
use hbs_testkit::scratch_dir;
use hbs_text::ByteRange;
use hbs_ui::metrics::FONT_FAMILY;
use hbs_ui::{UiAppearance, focus_handle, focus_scope, install_text_input_keymap};
use hbs_view_source::{SourceServices, SourceView, SourceViewFrame};
use hbs_workspace::{DocumentEvent, DocumentId, Documents, NavTarget, Navigator};

use crate::documents::MeasureDocument;
use crate::report::{DocumentReport, Layout, Stats};

/// The window: a full HD screen at 100 % scale with the editor filling it, so a frame
/// shows as many rows as an editor is likely to.
pub const WINDOW: Size<Pixels> = size(px(1920.), px(1080.));

/// Rows one wheel event scrolls: a notch of the Windows default wheel setting (three lines).
pub const SCROLL_ROWS: usize = 3;

/// How many samples each measure takes.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// Events sent before the measured ones, not counted.
    pub warmup: usize,
    /// Typed characters measured.
    pub typed: usize,
    /// Wheel events measured.
    pub wheel_events: usize,
}

/// What the typing writes, in turn.
const TYPED: &str = "abcdefghijklmnopqrstuvwxyz";

/// The root view: the kit's focus scope around the source view, as the shell has it, and the
/// clock of frame starts.
struct Host {
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    part: Entity<SourceView>,
    frames: Rc<RefCell<Vec<Instant>>>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.frames.borrow_mut().push(Instant::now());
        let style = self.appearance.read(cx).snapshot();
        focus_scope("measure", &self.focus, style)
            .size_full()
            .child(self.part.clone())
    }
}

/// The open window with the document's view.
struct Session {
    cx: VisualTestContext,
    part: Entity<SourceView>,
    frames: Rc<RefCell<Vec<Instant>>>,
}

impl Session {
    fn frame(&mut self) -> SourceViewFrame {
        let part = self.part.clone();
        self.cx.update(|_, cx| part.read(cx).frame(cx))
    }

    /// Runs pending work, draws one frame and runs the work it queued. Not measured.
    fn draw(&mut self) {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }

    /// Sends `event` in one update and returns when it started, when it ended and the start
    /// of every frame drawn in it.
    fn send(&mut self, event: impl FnOnce(&mut Window, &mut gpui::App)) -> Sent {
        self.frames.borrow_mut().clear();
        let started = Instant::now();
        self.cx.update(event);
        let ended = Instant::now();
        let frames = self.frames.borrow_mut().drain(..).collect();
        // Pending work that is not part of the event (none is expected) does not reach the
        // next sample.
        self.cx.run_until_parked();
        Sent {
            started,
            ended,
            frames,
        }
    }
}

/// One sent event and the frames drawn for it.
struct Sent {
    started: Instant,
    ended: Instant,
    frames: Vec<Instant>,
}

impl Sent {
    /// When the first frame ended: where the second one started, or where the update ended.
    fn first_frame_end(&self) -> Instant {
        self.frames.get(1).copied().unwrap_or(self.ended)
    }

    /// The length of every frame drawn.
    fn frame_lengths(&self) -> impl Iterator<Item = Duration> + '_ {
        self.frames.iter().enumerate().map(|(index, start)| {
            let end = self.frames.get(index + 1).copied().unwrap_or(self.ended);
            end.duration_since(*start)
        })
    }
}

/// Measures typing and scrolling in `document`.
pub fn measure(document: &MeasureDocument, plan: Plan) -> DocumentReport {
    let scratch = scratch_dir("measure");
    let path = scratch.join("measure.hbt");
    if let Err(error) = fs::write(&path, &document.bytes) {
        panic!("writing the document to the scratch folder failed: {error}");
    }
    let mut app = TestAppContext::single();
    let documents = app.new(Documents::new);
    let navigator = app.new(Navigator::new);
    let id = open(&mut app, &documents, &path);
    let mut session = show(&mut app, documents, navigator, id);
    let layout = layout(&mut session);
    let start = line_start(&mut session, document.line);
    reveal(&mut session, start);
    let (scrolling, wheel_events) = scroll(&mut session, document.line, &layout, plan);
    reveal(&mut session, start);
    let (typing, typing_more_frames) = typing(&mut session, plan);
    drop(session);
    app.quit();
    remove(&scratch);
    DocumentReport {
        name: document.name,
        bytes: document.bytes.len(),
        lines: document.line_count(),
        longest_line: document.longest_line(),
        line: document.line,
        layout,
        typing,
        typing_more_frames,
        typed_bytes: plan.warmup + plan.typed,
        scrolling,
        wheel_events,
        scroll_rows: SCROLL_ROWS,
    }
}

/// Opens `path` with the documents service and waits for its answer.
fn open(app: &mut TestAppContext, documents: &Entity<Documents>, path: &Path) -> DocumentId {
    let answers = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&answers);
    let subscription = app.update(|cx| {
        cx.subscribe(documents, move |_, event: &DocumentEvent, _| {
            sink.borrow_mut().push(event.clone())
        })
    });
    let request = match documents.update(app, |documents, cx| documents.open(path, cx)) {
        Ok(request) => request,
        Err(error) => panic!("the documents service refused to open the document: {error:?}"),
    };
    app.run_until_parked();
    drop(subscription);
    let answer = answers.take().into_iter().find_map(|event| match event {
        DocumentEvent::Opened { request: r, id } if r == request => Some(Ok(id)),
        DocumentEvent::OpenFailed {
            request: r, error, ..
        } if r == request => Some(Err(error)),
        _ => None,
    });
    match answer {
        Some(Ok(id)) => id,
        Some(Err(error)) => panic!("opening the document failed: {error:?}"),
        None => panic!("opening the document gave no answer"),
    }
}

/// Opens the window with the view of `id`, focuses the view and draws.
fn show(
    app: &mut TestAppContext,
    documents: Entity<Documents>,
    navigator: Entity<Navigator>,
    id: DocumentId,
) -> Session {
    // The caller duty of `hbs_ui.md` 46.13: the kit's key protection before the editor.
    if let Err(error) = app.update(install_text_input_keymap) {
        panic!("installing the kit's key protection failed: {error}");
    }
    let frames = Rc::new(RefCell::new(Vec::new()));
    let clock = Rc::clone(&frames);
    let services = SourceServices::new(documents, navigator);
    let window = app.open_window(WINDOW, move |window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let part = cx.new(|cx| SourceView::new(services, id, appearance.clone(), 0, window, cx));
        Host {
            appearance,
            focus: focus_handle(-1, cx),
            part,
            frames: clock,
        }
    });
    let host = match window.root(app) {
        Ok(host) => host,
        Err(error) => panic!("the window has no root: {error}"),
    };
    let mut cx = VisualTestContext::from_window(window.into(), app);
    let part = cx.update(|_, cx| host.read(cx).part.clone());
    // The test platform starts with no active window; focus needs an active one.
    cx.update(|window, _| window.activate_window());
    let mut session = Session { cx, part, frames };
    session.draw();
    let part = session.part.clone();
    session.cx.update(|window, cx| {
        let handle = part.read(cx).focus_handle(cx);
        window.focus(&handle, cx);
    });
    session.draw();
    session
}

/// The window and the text area of the last frame, in rows and space advances.
fn layout(session: &mut Session) -> Layout {
    let frame = session.frame();
    let editor = frame.editor();
    let Some(text) = editor.text else {
        panic!("the editor drew no text area");
    };
    let font_size = editor.font_size;
    let row_height = editor.row_height;
    // The space advance as the kit measures it (`hbs_ui.md` 46.12): one space shaped in the
    // content font.
    let space = session.cx.update(|window, _| {
        window
            .text_system()
            .shape_line(
                SharedString::from(" "),
                font_size,
                &[TextRun {
                    len: 1,
                    font: font(FONT_FAMILY),
                    color: black(),
                    ..Default::default()
                }],
                None,
            )
            .width()
    });
    if row_height <= px(0.) || space <= px(0.) {
        panic!("the editor laid out rows of {row_height:?} and spaces of {space:?}");
    }
    Layout {
        window_width: WINDOW.width,
        window_height: WINDOW.height,
        rows: (text.size.height / row_height).floor() as usize,
        columns: (text.size.width / space).floor() as usize,
        row_height,
        space,
    }
}

/// The byte offset of the start of line `line` in the service's text.
fn line_start(session: &mut Session, line: usize) -> usize {
    let frame = session.frame();
    let Some(text) = frame.text() else {
        panic!("the view shows no text");
    };
    match text.lines().get(line) {
        Some(found) => found.content.start,
        None => panic!("the document has no line {line}"),
    }
}

/// Puts the caret at `offset` and scrolls it into view.
fn reveal(session: &mut Session, offset: usize) {
    let part = session.part.clone();
    let target = NavTarget::Range {
        range: ByteRange {
            start: offset,
            end: offset,
        },
        revision: None,
    };
    let revealed = session
        .cx
        .update(|window, cx| part.update(cx, |view, cx| view.reveal(&target, window, cx)));
    if let Err(error) = revealed {
        panic!("revealing the measured line failed: {error:?}");
    }
    session.draw();
}

/// Scrolls `SCROLL_ROWS` rows per wheel event, down and up, so that `line` stays whole in the
/// text area; every frame each event draws is a sample.
fn scroll(session: &mut Session, line: usize, layout: &Layout, plan: Plan) -> (Stats, usize) {
    let row_height = layout.row_height;
    let Some(text) = session.frame().editor().text else {
        panic!("the editor drew no text area");
    };
    let over = text.center();
    // The scroll distance need not be a whole number of rows (a reveal keeps a margin to the
    // bottom edge), so the first row may show in part. The first whole row runs between
    // `lowest` (the line on the last whole row) and `highest` (the line on the second row).
    let lowest = (line + 2).saturating_sub(layout.rows);
    let highest = line.saturating_sub(1);
    if highest < lowest + 2 * SCROLL_ROWS {
        panic!(
            "{} rows cannot scroll by {SCROLL_ROWS} with line {line} in view",
            layout.rows
        );
    }
    let mut expected = session.frame().editor().scroll.y;
    let mut top = (expected / row_height).floor() as usize;
    let mut down = true;
    let step = row_height * SCROLL_ROWS as f32;
    let mut samples = Vec::with_capacity(plan.wheel_events * 2);
    for event in 0..plan.warmup + plan.wheel_events {
        if down && top + SCROLL_ROWS > highest {
            down = false;
        } else if !down && top < lowest + SCROLL_ROWS {
            down = true;
        }
        let delta = if down {
            top += SCROLL_ROWS;
            expected += step;
            point(px(0.), -step)
        } else {
            top -= SCROLL_ROWS;
            expected -= step;
            point(px(0.), step)
        };
        let sent = session.send(move |window, cx| {
            window.dispatch_event(
                ScrollEvent {
                    position: over,
                    delta: ScrollDelta::Pixels(delta),
                    modifiers: Modifiers::none(),
                    touch_phase: TouchPhase::Moved,
                    source: ScrollSource::default(),
                }
                .to_platform_input(),
                cx,
            );
        });
        let scrolled = session.frame().editor().scroll.y;
        if (scrolled - expected).abs() > px(0.5) || sent.frames.is_empty() {
            panic!(
                "wheel event {event} scrolled to {scrolled:?}, not {expected:?}, in {} frames",
                sent.frames.len()
            );
        }
        if event >= plan.warmup {
            samples.extend(sent.frame_lengths());
        }
    }
    (Stats::of(samples), plan.wheel_events)
}

/// Types one character per key event at the caret; the sample runs from just before the
/// event to the end of the first frame drawn in its update.
fn typing(session: &mut Session, plan: Plan) -> (Stats, usize) {
    let os = session.cx.update(|_, cx| cx.platform_info().os);
    let mut samples = Vec::with_capacity(plan.typed);
    let mut more_frames = 0;
    for (event, typed) in TYPED
        .chars()
        .cycle()
        .take(plan.warmup + plan.typed)
        .enumerate()
    {
        let keystroke = match Keystroke::parse_with_os(&typed.to_string(), os) {
            Ok(keystroke) => keystroke,
            Err(error) => panic!("{typed:?} is not a keystroke: {error}"),
        };
        let before = text_len(&session.frame());
        let sent = session.send(move |window, cx| {
            window.dispatch_keystroke(keystroke, cx);
        });
        let after = text_len(&session.frame());
        if after != before + typed.len_utf8() || sent.frames.is_empty() {
            panic!(
                "key event {event} ({typed:?}) left the shown text at {after} bytes after \
                 {before}, after {} frames",
                sent.frames.len()
            );
        }
        if event >= plan.warmup {
            samples.push(sent.first_frame_end().duration_since(sent.started));
            if sent.frames.len() > 1 {
                more_frames += 1;
            }
        }
    }
    (Stats::of(samples), more_frames)
}

fn text_len(frame: &SourceViewFrame) -> usize {
    match frame.text() {
        Some(text) => text.as_bytes().len(),
        None => panic!("the view shows no text"),
    }
}

/// Removes the scratch folder of a run that ended.
fn remove(scratch: &Path) {
    if let Err(error) = fs::remove_dir_all(scratch) {
        panic!("removing the scratch folder failed: {error}");
    }
}
