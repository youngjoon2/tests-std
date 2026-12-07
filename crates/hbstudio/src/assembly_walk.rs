//! The open record walk follows in the source (contract change UXR-C4, package UXR-W3K,
//! `ux.md` 7.2 「따라온다」): at each step the record's line is compared with the document now;
//! a line that is `같음` or `옮겨짐` is shown in the source, its tab active and the focus where it
//! was, with the running position's mark and the words `기록 · {n}줄`; a line that is `사라짐`,
//! or a document that cannot be compared, moves nothing and the walk's position line says it.
//! No line is made up: a line the comparison does not link is never shown.
use super::Assembly;
use super::register::{Fixed, WindowParts};
use gpui::{App, AppContext, Context};
use hbs_schema::language::{Language, LocalizedText, StatusWord};
use hbs_shell::{Availability, OneLine};
use hbs_text::{LineId, LineLink, Revision, TextDocument, compare_lines};
use hbs_ui::UiPhrase;
use hbs_view_results::{WalkLine, WalkTarget};
use hbs_workspace::{DocumentId, NavTarget, OpenRequest, SelectionSnapshot, ViewTag};
use std::collections::HashMap;

/// `결과: 여기서 기록 걷기` (contract change UXR-C4, `ux.md` 7.2 「판정 행에서 연다」): opens the
/// record walk at the line of the results' selected row. Its policy is `자유` (`hbs_keymap.md`
/// 12.6): it only reads the record.
pub(super) const WALK_FROM_HERE: &str = "hbstudio.results.walk_from_here";

/// The command of this file, registered after those of package UXR-FIN2.
pub(super) const COMMANDS: [(&str, UiPhrase); 1] = [(
    WALK_FROM_HERE,
    UiPhrase::new(
        "Results: Walk the record from here",
        "결과: 여기서 기록 걷기",
    ),
)];

/// Whether the command can run now, with the reason the results view gives; `None` for another
/// id.
pub(super) fn availability(
    id: &str,
    fixed: &Fixed,
    parts: &WindowParts,
    cx: &App,
) -> Option<Availability> {
    if id != WALK_FROM_HERE {
        return None;
    }
    let why = match parts.results.borrow().as_ref() {
        Some(view) => view.read(cx).walk_from_reason(),
        None => Some(UiPhrase::new("no record selected", "고른 기록 없음")),
    };
    Some(match why {
        None => Availability::Available,
        Some(why) => Availability::Unavailable(
            OneLine::bilingual(why.english, why.korean).unwrap_or_else(|| fixed.pending.clone()),
        ),
    })
}

/// What the assembly holds of the open record walk's following.
#[derive(Default)]
pub(super) struct WalkFollow {
    /// The walk's number of moves the source follows now ([`WalkTarget::moves`]).
    followed: Option<u64>,
    /// The documents opened for a step, with the step's line.
    opening: HashMap<OpenRequest, Pending>,
    /// The shared selection's tag of the walk's reveals.
    tag: Option<ViewTag>,
}

/// A step's line waiting for its document.
pub(super) struct Pending {
    moves: u64,
    line: WalkLine,
}

/// The record's line in the document now.
enum Link {
    /// `같음` (`moved` false) or `옮겨짐`: the line of the document, 1-based number.
    Linked {
        line: LineId,
        number: usize,
        moved: bool,
    },
    /// `사라짐`.
    Gone,
    /// The line cannot be compared: why, in both languages.
    Unavailable(LocalizedText),
}

/// A text in both languages, `make` in each window language.
fn both(make: impl Fn(hbs_ui::UiLanguage) -> String) -> LocalizedText {
    LocalizedText::render(|language| {
        make(match language {
            Language::English => hbs_ui::UiLanguage::English,
            Language::Korean => hbs_ui::UiLanguage::Korean,
        })
    })
}

/// The words of the walk's place in a document's views (`ux.md` 7.2): the position word `기록`
/// with the line, and `옮겨짐` when the line moved.
pub(super) fn record_words(number: usize, moved: bool) -> LocalizedText {
    LocalizedText::render(|lang| {
        let record = StatusWord::Record.text(lang);
        let words =
            hbs_schema::human_format!(lang, "{record} · line {number}", "{record} · {number}줄");
        if moved {
            format!("{words} · {}", StatusWord::Moved.text(lang))
        } else {
            words
        }
    })
}

/// The record's line `line` (1-based) of `recorded` in `current`, by the line comparison of
/// `hbs_text` (the same links as the results' rows).
fn link(recorded: &TextDocument, current: &TextDocument, line: u32) -> Link {
    let Some(index) = usize::try_from(line)
        .ok()
        .and_then(|line| line.checked_sub(1))
        .filter(|&index| index < recorded.lines().len())
    else {
        return Link::Unavailable(both(|lang| {
            hbs_schema::language::unavailable(
                crate::text::model_language(lang),
                lang.label("the record has no such line", "기록에 해당 줄이 없음"),
            )
        }));
    };
    let links = match compare_lines(recorded, current) {
        Ok(links) => links,
        Err(hbs_text::CompareError::OverLimit {
            old_lines,
            new_lines,
        }) => {
            return Link::Unavailable(both(|lang| {
                let limit = hbs_schema::language::unavailable(
                    crate::text::model_language(lang),
                    lang.label("comparison limit", "비교 한도"),
                );
                format!("{limit} · {old_lines} × {new_lines}")
            }));
        }
    };
    match links.get(index) {
        Some(LineLink::Same(id) | LineLink::Moved(id)) => match current.line(*id) {
            Some(found) => Link::Linked {
                line: *id,
                number: found.number,
                moved: matches!(links[index], LineLink::Moved(_)),
            },
            None => Link::Gone,
        },
        Some(LineLink::Gone) | None => Link::Gone,
    }
}

impl Assembly {
    /// Runs `결과: 여기서 기록 걷기` (the shell asked its availability right before); `false` for
    /// another id. A refusal is a notice under the command's title. The focus stays where it is.
    pub(super) fn walk_command(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        if id != WALK_FROM_HERE {
            return false;
        }
        let done = self
            .results_view()
            .map(|view| view.update(cx, |view, cx| view.walk_from_selected(cx)));
        if let Some(Err(error)) = done {
            let title = COMMANDS[0].1;
            self.translated_notice(
                crate::NoticeLevel::Warning,
                |lang| crate::text::command_failed_text(title.text(lang), &error.text_in(lang)),
                cx,
            );
        }
        true
    }

    /// Follows the open record walk where it stands now (`ux.md` 7.2): called whenever the
    /// results view changed. A place already followed asks nothing again; a closed walk takes
    /// its mark away.
    pub(super) fn follow_walk(&mut self, cx: &mut Context<Self>) {
        let target = self
            .results_view()
            .and_then(|view| view.read(cx).walk_target());
        // A document asked for an older place still answers: its answer is taken here and
        // dropped (`walk_opened`), never shown as a plain opening would be.
        let Some(WalkTarget { moves, line }) = target else {
            self.runtime.walk.followed = None;
            self.mark_record(None, cx);
            return;
        };
        if self.runtime.walk.followed == Some(moves) {
            return;
        }
        self.runtime.walk.followed = Some(moves);
        match line {
            // The record's start or end: no line, no mark.
            None => self.mark_record(None, cx),
            Some(Err(reason)) => {
                self.mark_record(None, cx);
                self.walk_link(moves, Some(reason), cx);
            }
            Some(Ok(line)) => {
                let open = self
                    .models
                    .documents
                    .update(cx, |documents, cx| documents.open(&line.path, cx));
                match open {
                    Ok(request) => {
                        self.runtime
                            .walk
                            .opening
                            .insert(request, Pending { moves, line });
                    }
                    Err(error) => {
                        let path = line.path.clone();
                        self.mark_record(None, cx);
                        let words =
                            both(|lang| crate::text::open_failed_text_in(lang, &path, &error));
                        self.walk_link(moves, Some(words), cx);
                    }
                }
            }
        }
    }

    /// The document of an open request ended: a step's line waiting for it is compared, off the
    /// foreground. `false` when the request is no walk's.
    pub(super) fn walk_opened(
        &mut self,
        request: OpenRequest,
        id: DocumentId,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(pending) = self.runtime.walk.opening.remove(&request) else {
            return false;
        };
        if self.runtime.walk.followed != Some(pending.moves) {
            self.close_unshown(id, cx);
            return true;
        }
        let Some(doc) = self.models.documents.read(cx).snapshot(id) else {
            return true;
        };
        let revision = doc.revision;
        let line = pending.line;
        let moves = pending.moves;
        let work = cx.background_spawn(async move { link(&line.recorded, &doc.text, line.line) });
        cx.spawn(async move |this, cx| {
            let found = work.await;
            let _ = this.update(cx, |this, cx| {
                if this.runtime.walk.followed != Some(moves) {
                    return;
                }
                let same = this
                    .models
                    .documents
                    .read(cx)
                    .snapshot(id)
                    .is_some_and(|doc| doc.revision == revision);
                if !same {
                    // The document changed while the lines were compared: compare again.
                    this.runtime.walk.followed = None;
                    this.follow_walk(cx);
                    return;
                }
                this.show_walk_link(id, revision, moves, found, cx);
            });
        })
        .detach();
        true
    }

    /// The document of a step's line did not open: its words say why. `false` when the request
    /// is no walk's.
    pub(super) fn walk_open_failed(
        &mut self,
        request: OpenRequest,
        path: &std::path::Path,
        error: &hbs_workspace::OpenError,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(pending) = self.runtime.walk.opening.remove(&request) else {
            return false;
        };
        if self.runtime.walk.followed == Some(pending.moves) {
            self.mark_record(None, cx);
            let words = both(|lang| crate::text::open_failed_text_in(lang, path, error));
            self.walk_link(pending.moves, Some(words), cx);
        }
        true
    }

    /// Shows what the comparison found: a linked line in the source with the mark and the words,
    /// the focus where it was; else no mark and the position line's word.
    fn show_walk_link(
        &mut self,
        id: DocumentId,
        revision: Revision,
        moves: u64,
        found: Link,
        cx: &mut Context<Self>,
    ) {
        match found {
            Link::Linked {
                line,
                number,
                moved,
            } => {
                // The tab comes forward with its source; the focus stays where it was (`ux.md`
                // 7.2: "포커스는 옮기지 않는다"), unless it was in another document's tab, which
                // the step hides: then it stays in the tab that came forward (package UXR-W3M,
                // the judgment of UXR-W3K: a hidden editor never holds the focus, so no key
                // types into a document nobody sees).
                let (focused, hidden) = self.focus_before_show(id, cx);
                if let Err(error) = self.try_show_document(id, &NavTarget::Start, true, cx) {
                    self.error_notice(crate::NoticeLevel::Warning, &error, cx);
                }
                if let Some(focused) = focused.filter(|_| !hidden) {
                    self.in_main_window(cx, |_, window, cx| window.focus(&focused, cx));
                }
                let navigator = self.models.navigator.clone();
                let tag = *self
                    .runtime
                    .walk
                    .tag
                    .get_or_insert_with(|| navigator.update(cx, |n, _| n.new_tag()));
                navigator.update(cx, |n, cx| {
                    n.select(
                        SelectionSnapshot {
                            document: id,
                            line,
                            range: None,
                            revision,
                            by: tag,
                        },
                        cx,
                    )
                });
                self.mark_record(Some((id, line, record_words(number, moved))), cx);
                let word = moved
                    .then(|| LocalizedText::render(|lang| StatusWord::Moved.text(lang).to_owned()));
                self.walk_link(moves, word, cx);
            }
            Link::Gone => {
                self.mark_record(None, cx);
                self.close_unshown(id, cx);
                let gone = LocalizedText::render(|lang| StatusWord::Gone.text(lang).to_owned());
                self.walk_link(moves, Some(gone), cx);
            }
            Link::Unavailable(words) => {
                self.mark_record(None, cx);
                self.close_unshown(id, cx);
                self.walk_link(moves, Some(words), cx);
            }
        }
    }

    /// The focused handle of the main window before a step shows the document `id`, and whether
    /// it is in the views of another document's tab (its source, its steps, its diagram): that
    /// tab goes behind when `id`'s comes forward, so its editor must not get the focus back.
    fn focus_before_show(
        &self,
        id: DocumentId,
        cx: &mut Context<Self>,
    ) -> (Option<gpui::FocusHandle>, bool) {
        let others: Vec<gpui::FocusHandle> = self
            .tabs
            .iter()
            .filter(|(document, _)| **document != id)
            .flat_map(|(_, open)| {
                let mut handles = vec![gpui::Focusable::focus_handle(open.view.read(cx), cx)];
                if let Some(steps) = &open.steps {
                    handles.push(gpui::Focusable::focus_handle(steps.read(cx), cx));
                }
                if let Some(diagram) = &open.diagram {
                    handles.push(gpui::Focusable::focus_handle(diagram.read(cx), cx));
                }
                handles
            })
            .collect();
        self.in_main_window(cx, |_, window, cx| {
            let hidden = others
                .iter()
                .any(|handle| handle.contains_focused(window, cx));
            (window.focused(cx), hidden)
        })
        .unwrap_or((None, false))
    }

    /// A document the walk opened only to compare, and shows no line of, is closed again: no
    /// document stays open where nobody sees it. One with a tab stays as it is.
    fn close_unshown(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        if !self.tabs.contains_key(&id) {
            self.close_document(id, cx);
        }
    }

    /// Gives the results view the words of the walk's line for the place of `moves`.
    fn walk_link(&mut self, moves: u64, words: Option<LocalizedText>, cx: &mut Context<Self>) {
        if let Some(view) = self.results_view() {
            view.update(cx, |view, cx| view.set_walk_link(moves, words, cx));
        }
    }

    /// The marked document changed (an edit, a reload): the walk's line is compared again with
    /// the text now, without bringing anything forward, so that its words and its mark never
    /// name a line the document no longer links (`ux.md` 7.2, honesty rule 1).
    pub(super) fn walk_document_changed(&mut self, id: DocumentId, cx: &mut Context<Self>) {
        if self.live_line.record_marked() != Some(id) {
            return;
        }
        let Some(WalkTarget {
            moves,
            line: Some(Ok(line)),
        }) = self
            .results_view()
            .and_then(|view| view.read(cx).walk_target())
        else {
            return;
        };
        if self.runtime.walk.followed != Some(moves) {
            return;
        }
        let Some(doc) = self.models.documents.read(cx).snapshot(id) else {
            return;
        };
        let revision = doc.revision;
        let work = cx.background_spawn(async move { link(&line.recorded, &doc.text, line.line) });
        cx.spawn(async move |this, cx| {
            let found = work.await;
            let _ = this.update(cx, |this, cx| {
                let current = this
                    .models
                    .documents
                    .read(cx)
                    .snapshot(id)
                    .is_some_and(|doc| doc.revision == revision);
                if this.runtime.walk.followed != Some(moves) || !current {
                    return;
                }
                match found {
                    Link::Linked {
                        line,
                        number,
                        moved,
                    } => {
                        this.mark_record(Some((id, line, record_words(number, moved))), cx);
                        let word = moved.then(|| {
                            LocalizedText::render(|lang| StatusWord::Moved.text(lang).to_owned())
                        });
                        this.walk_link(moves, word, cx);
                    }
                    other => this.show_walk_link(id, revision, moves, other, cx),
                }
            });
        })
        .detach();
    }
}
