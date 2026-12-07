//! Package FX-BRK (FR-GAP-23, FR-UXB-30): the breakpoint list of the run panel, over the real
//! `Documents` of the harness. The harness has no packs, so no plan resolves the breakpoints and
//! every row is `중단점 확인 대기`, as the gutter shows it then. The list's other states, the
//! gutter beside it and a debug run are the assembly's tests (`hbstudio`, `tests/fx_brk`).
use super::*;
use gpui::{Entity, Focusable, Subscription};
use hbs_ui::UiLanguage;
use hbs_view_run::{
    BreakpointAction, BreakpointList, BreakpointListEvent, BreakpointPrompt, RunPanel,
};
use hbs_workspace::{Breakpoint, BreakpointTarget};

/// The panel, its services, the appearance and the folder of the harness, with the documents
/// `selected.hbt`, `other.hbt` and the group file `commands/power.hbt` open.
struct Bench {
    v: VisualTestContext,
    panel: Entity<RunPanel>,
    s: RunServices,
    look: Entity<hbs_ui::UiAppearance>,
    folder: PathBuf,
    docs: [DocumentId; 3],
}

const OTHER: &[u8] = b"test Other\n  wait 1 ms\n      wait 2 ms\n";
const GROUP: &[u8] = b"group power_up\n  wait 3 ms\n";

fn open_doc(v: &mut VisualTestContext, s: &RunServices, path: &Path) -> DocumentId {
    let before = v.update(|_, cx| s.documents().read(cx).ids());
    v.update(|_, cx| s.documents().update(cx, |d, cx| d.open(path, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    v.run_until_parked();
    v.update(|_, cx| s.documents().read(cx).ids())
        .into_iter()
        .find(|id| !before.contains(id))
        .unwrap_or_else(|| panic!("{path:?} did not open"))
}

fn bench(cx: &mut TestAppContext) -> Bench {
    let kept = Rc::new(RefCell::new(None));
    let sink = kept.clone();
    let (mut v, panel, s) = crate::support::open(cx, |_, s, a, w, c| {
        *sink.borrow_mut() = Some(a.clone());
        create_run_panel(s, a, 0, w, c)
    });
    let look = kept
        .borrow()
        .clone()
        .unwrap_or_else(|| panic!("no appearance"));
    let selected = v.update(|_, cx| s.documents().read(cx).ids()[0]);
    let folder = v
        .update(|_, cx| s.documents().read(cx).snapshot(selected))
        .and_then(|doc| doc.path.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| panic!("no folder"));
    fs::write(folder.join("other.hbt"), OTHER).unwrap_or_else(|e| panic!("{e}"));
    fs::create_dir_all(folder.join("commands")).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("commands").join("power.hbt"), GROUP).unwrap_or_else(|e| panic!("{e}"));
    let other = open_doc(&mut v, &s, &folder.join("other.hbt"));
    let group = open_doc(&mut v, &s, &folder.join("commands").join("power.hbt"));
    v.update(|_, cx| {
        panel.update(cx, |p, cx| {
            p.select_tab(hbs_view_run::PanelTab::Breakpoints, cx)
        })
    });
    draw(&mut v);
    Bench {
        v,
        panel,
        s,
        look,
        folder,
        docs: [selected, other, group],
    }
}

impl Bench {
    fn toggle(&mut self, id: DocumentId, row: usize) {
        let s = self.s.clone();
        self.v.update(|_, cx| {
            let revision = s.documents().read(cx).snapshot(id).map(|d| d.revision);
            s.documents()
                .update(cx, |d, cx| {
                    d.toggle_breakpoint(id, revision.unwrap(), row, cx)
                })
                .unwrap_or_else(|e| panic!("{e:?}"))
        });
        draw(&mut self.v);
    }
    fn list(&mut self) -> Entity<BreakpointList> {
        let panel = self.panel.clone();
        self.v.update(|_, cx| panel.read(cx).breakpoints())
    }
    /// `(place, text, state, file)` of every row.
    fn rows(&mut self) -> Vec<(String, String, Option<String>, Option<String>)> {
        let list = self.list();
        self.v.update(|_, cx| {
            list.read(cx)
                .rows()
                .iter()
                .map(|r| {
                    (
                        r.place.to_string(),
                        r.text.to_string(),
                        r.state.as_ref().map(|(t, _)| t.to_string()),
                        r.file.as_ref().map(|t| t.to_string()),
                    )
                })
                .collect()
        })
    }
    fn count(&mut self, id: DocumentId) -> usize {
        let s = self.s.clone();
        self.v.update(|_, cx| {
            s.documents()
                .read(cx)
                .breakpoints(id)
                .map_or(0, |set| set.entries().len())
        })
    }
    fn focus_list(&mut self) {
        let list = self.list();
        self.v.update(|w, cx| {
            let handle = list.read(cx).focus_handle(cx);
            w.focus(&handle, cx);
        });
        draw(&mut self.v);
    }
    fn selected(&mut self) -> Option<usize> {
        let list = self.list();
        self.v.update(|_, cx| list.read(cx).selected(cx))
    }
}

/// The events of the list, recorded.
fn record<E: Clone + 'static>(
    v: &mut VisualTestContext,
    list: &Entity<BreakpointList>,
) -> (Rc<RefCell<Vec<E>>>, Subscription)
where
    BreakpointList: gpui::EventEmitter<E>,
{
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    let keep =
        v.update(|_, cx| cx.subscribe(list, move |_, e: &E, _| sink.borrow_mut().push(e.clone())));
    (seen, keep)
}

const PENDING: &str = "중단점 확인 대기";

/// Acceptance 1 (FR-GAP-23, FR-UXB-30): breakpoints of two test files and a group file are in
/// one list, each with its file, line, text and state, in opening order and by line; the list
/// follows a breakpoint set and removed elsewhere (the gutter's F9 is `toggle_breakpoint`).
/// Catches a list that shows only the active document's breakpoints, that is not made again
/// when a set changes, or that leaves a row's state out.
#[gpui::test]
fn the_list_shows_every_open_documents_breakpoints_with_place_text_and_state(
    cx: &mut TestAppContext,
) {
    let mut b = bench(cx);
    b.v.update(|_, cx| {
        b.look.update(cx, |a, cx| {
            let font = hbs_ui::metrics::FontSize::new(14).unwrap();
            a.set_fonts(font, font, cx);
        })
    });
    draw(&mut b.v);
    let [selected, other, group] = b.docs;
    assert!(b.rows().is_empty());
    assert!(b.v.debug_bounds("text:중단점 · 0").is_some());
    b.toggle(group, 1);
    b.toggle(other, 2);
    b.toggle(other, 1);
    b.toggle(selected, 1);
    let state = || Some(PENDING.to_owned());
    assert_eq!(
        b.rows(),
        [
            (
                "selected.hbt · 2줄".into(),
                "wait 2 ms".into(),
                state(),
                None
            ),
            ("other.hbt · 2줄".into(), "wait 1 ms".into(), state(), None),
            ("other.hbt · 3줄".into(), "wait 2 ms".into(), state(), None),
            (
                "commands/power.hbt · 2줄".into(),
                "wait 3 ms".into(),
                state(),
                None
            ),
        ]
    );
    assert!(b.v.debug_bounds("text:중단점 · 4").is_some());
    assert!(
        b.v.debug_bounds("status:triangle-alert.svg:중단점 확인 대기")
            .is_some()
    );
    // F9 again on a line takes its row away.
    b.toggle(other, 2);
    assert_eq!(b.rows().len(), 3);
    // The words follow the window's language.
    let look = b.look.clone();
    b.v.update(|_, cx| look.update(cx, |a, cx| a.set_language(UiLanguage::English, cx)));
    draw(&mut b.v);
    assert_eq!(
        b.rows()[0],
        (
            "selected.hbt · line 2".into(),
            "wait 2 ms".into(),
            Some("Breakpoint awaiting confirmation".into()),
            None
        )
    );
    assert!(b.v.debug_bounds("text:Breakpoints · 3").is_some());
}

/// Acceptance 1, the keys (zed-reference §20.6): `backspace` and `delete` take the selected
/// breakpoint off its document's set and select the next row; `enter` asks the host to show
/// its line. Catches a key that removes from the list only (the document keeps the
/// breakpoint), removes another breakpoint, leaves no row selected, or goes nowhere.
#[gpui::test]
fn backspace_and_delete_remove_and_enter_goes_to_the_line(cx: &mut TestAppContext) {
    let mut b = bench(cx);
    let [selected, other, group] = b.docs;
    b.toggle(selected, 1);
    b.toggle(other, 1);
    b.toggle(other, 2);
    b.toggle(group, 1);
    let list = b.list();
    let (events, _keep) = record::<BreakpointListEvent>(&mut b.v, &list);
    b.focus_list();
    b.v.simulate_keystrokes("down down");
    assert_eq!(b.selected(), Some(1));
    b.v.simulate_keystrokes("backspace");
    draw(&mut b.v);
    assert_eq!(
        (b.count(selected), b.count(other), b.count(group)),
        (1, 1, 1)
    );
    assert_eq!(b.selected(), Some(1));
    assert_eq!(b.rows()[1].0, "other.hbt · 3줄");
    b.v.simulate_keystrokes("delete");
    draw(&mut b.v);
    assert_eq!(
        (b.count(selected), b.count(other), b.count(group)),
        (1, 0, 1)
    );
    assert_eq!(b.selected(), Some(1));
    assert_eq!(b.rows()[1].0, "commands/power.hbt · 2줄");
    b.v.simulate_keystrokes("enter");
    let line = b.v.update(|_, cx| {
        b.s.documents()
            .read(cx)
            .snapshot(group)
            .map(|d| d.text.lines()[1].id)
    });
    assert_eq!(
        events.borrow().as_slice(),
        [BreakpointListEvent::GoTo {
            document: group,
            line: line.unwrap_or_else(|| panic!("no group text")),
        }]
    );
}

/// Acceptance 1, remove all: the list asks first and removes nothing until the answer is
/// "remove all"; a set that changed after the question is not removed, and a notice says why.
/// Catches a remove-all without a question, one that acts on "cancel", and one that removes a
/// breakpoint the person did not see counted.
#[gpui::test]
fn remove_all_asks_first_and_removes_only_what_it_counted(cx: &mut TestAppContext) {
    let mut b = bench(cx);
    let [selected, other, group] = b.docs;
    b.toggle(selected, 1);
    b.toggle(group, 1);
    let list = b.list();
    let (prompts, _keep) = record::<BreakpointPrompt>(&mut b.v, &list);
    let (events, _keep_events) = record::<BreakpointListEvent>(&mut b.v, &list);
    let perform = |b: &mut Bench, action| {
        let list = list.clone();
        b.v.update(|_, cx| list.update(cx, |l, cx| l.perform(action, cx)))
    };
    let answer = |b: &mut Bench, id: &str, choice| {
        let list = list.clone();
        b.v.update(|_, cx| list.update(cx, |l, cx| l.answer_remove_all(id, choice, cx)))
    };
    perform(&mut b, BreakpointAction::RemoveAll).unwrap_or_else(|e| panic!("{e:?}"));
    let asked = prompts
        .borrow()
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("no question"));
    assert_eq!(asked.spec.message(), "중단점 2개를 모두 지울까요?");
    assert_eq!(
        asked.spec.detail(),
        Some("selected.hbt: 1; commands/power.hbt: 1")
    );
    assert_eq!((asked.spec.initial(), asked.spec.cancel()), (0, 0));
    // While the question is open the list's buttons and keys are off with that reason.
    assert_eq!(
        perform(&mut b, BreakpointAction::Remove).map_err(|e| e.text(UiLanguage::Korean)),
        Err("쓸 수 없음(중단점 모두 지우기 확인 중)".to_owned())
    );
    assert!(!answer(&mut b, "another.question", 1));
    assert!(answer(&mut b, &asked.id, 0));
    draw(&mut b.v);
    assert_eq!((b.count(selected), b.count(group)), (1, 1));
    // Asked again, and a counted file's breakpoints changed before the answer: nothing is
    // removed, and a notice says why.
    perform(&mut b, BreakpointAction::RemoveAll).unwrap_or_else(|e| panic!("{e:?}"));
    let asked = prompts
        .borrow()
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("no question"));
    b.toggle(selected, 0);
    assert!(answer(&mut b, &asked.id, 1));
    draw(&mut b.v);
    assert_eq!(
        (b.count(selected), b.count(other), b.count(group)),
        (2, 0, 1)
    );
    assert!(matches!(
        events.borrow().last(),
        Some(BreakpointListEvent::Notice(text))
            if text.korean == "물은 뒤에 중단점이 바뀌어 아무것도 지우지 않음"
    ));
    // Asked and answered "remove all": every breakpoint it counted is gone; one set in another
    // file after the question was not counted and stays.
    perform(&mut b, BreakpointAction::RemoveAll).unwrap_or_else(|e| panic!("{e:?}"));
    let asked = prompts
        .borrow()
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("no question"));
    assert_eq!(asked.spec.message(), "중단점 3개를 모두 지울까요?");
    b.toggle(other, 1);
    assert!(answer(&mut b, &asked.id, 1));
    draw(&mut b.v);
    assert_eq!(
        (b.count(selected), b.count(other), b.count(group)),
        (0, 1, 0)
    );
    perform(&mut b, BreakpointAction::RemoveAll).unwrap_or_else(|e| panic!("{e:?}"));
    let asked = prompts
        .borrow()
        .last()
        .cloned()
        .unwrap_or_else(|| panic!("no question"));
    assert!(answer(&mut b, &asked.id, 1));
    draw(&mut b.v);
    assert_eq!(
        (b.count(selected), b.count(other), b.count(group)),
        (0, 0, 0)
    );
    assert!(b.rows().is_empty());
    // Nothing to remove: off with its reason.
    let refused = perform(&mut b, BreakpointAction::RemoveAll);
    assert_eq!(
        refused.map_err(|e| e.text(UiLanguage::Korean)),
        Err("쓸 수 없음(중단점 없음)".to_owned())
    );
}

/// Acceptance 3 (FX-BRK judgment 3): a breakpoint of a deleted file stays in the list with that
/// fact, and one of a file outside the open folder says so; a lost breakpoint is shown with its
/// state word and cannot be gone to. Catches a list that drops such rows or shows them as any
/// other.
#[gpui::test]
fn deleted_outside_and_lost_breakpoints_stay_with_their_fact(cx: &mut TestAppContext) {
    let mut b = bench(cx);
    let [selected, other, _] = b.docs;
    b.toggle(other, 1);
    fs::remove_file(b.folder.join("other.hbt")).unwrap_or_else(|e| panic!("{e}"));
    // The app learns of a deleted file when the folder is read again.
    let s = b.s.clone();
    b.v.update(|_, cx| s.project().update(cx, |p, cx| p.rescan(cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut b.v);
    assert_eq!(
        b.rows(),
        [(
            "other.hbt · 2줄".into(),
            "wait 1 ms".into(),
            Some(PENDING.into()),
            Some("디스크에 파일 없음".into())
        )]
    );
    assert!(
        b.v.debug_bounds("status:triangle-alert.svg:디스크에 파일 없음")
            .is_some()
    );
    // A file outside the open folder.
    let elsewhere = hbs_testkit::scratch_dir("run-view-elsewhere").join("outside.hbt");
    fs::write(&elsewhere, b"test Outside\n  wait 5 ms\n").unwrap_or_else(|e| panic!("{e}"));
    let outside = open_doc(&mut b.v, &b.s.clone(), &elsewhere);
    b.toggle(outside, 1);
    let rows = b.rows();
    assert_eq!(rows[1].0, format!("{} · 2줄", elsewhere.display()));
    assert_eq!(rows[1].3.as_deref(), Some("프로젝트 폴더 밖의 파일"));
    // A breakpoint whose line a reload could not find again.
    b.toggle(selected, 1);
    fs::write(b.folder.join("selected.hbt"), b"test First\n  wait 9 ms\n")
        .unwrap_or_else(|e| panic!("{e}"));
    b.v.update(|_, cx| s.documents().update(cx, |d, cx| d.reload(selected, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut b.v);
    let list = b.list();
    let lost = b.v.update(|_, cx| {
        list.read(cx)
            .rows()
            .iter()
            .position(|r| r.document() == Some(selected))
            .unwrap_or_else(|| panic!("the lost breakpoint is not listed"))
    });
    let row = b.v.update(|_, cx| list.read(cx).rows()[lost].clone());
    assert!(matches!(
        row.home,
        hbs_view_run::BreakpointHome::Set {
            entry: Breakpoint::Lost(_),
            ..
        }
    ));
    assert_eq!(row.target, BreakpointTarget::Lost);
    // Its own mark, not the one of a breakpoint turned off (package UXR-T1).
    assert_eq!(row.mark, hbs_ui::debug_display::GutterMark::Unresolved);
    assert_eq!(row.place.as_ref(), "selected.hbt");
    assert_eq!(
        row.state.as_ref().map(|(t, _)| t.as_ref()),
        Some("중단점 위치 잃음")
    );
    b.v.update(|_, cx| list.update(cx, |l, cx| l.list().update(cx, |v, cx| v.select(lost, cx))))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let refused =
        b.v.update(|_, cx| list.update(cx, |l, cx| l.perform(BreakpointAction::GoTo, cx)));
    assert_eq!(
        refused.map_err(|e| e.text(UiLanguage::Korean)),
        Err("쓸 수 없음(중단점 위치 잃음)".to_owned())
    );
    // The person removes it.
    b.v.update(|_, cx| list.update(cx, |l, cx| l.perform(BreakpointAction::Remove, cx)))
        .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut b.v);
    assert_eq!(b.count(selected), 0);
}

/// Package UXR-W3M (ACC-7.47; `ux.md` 7.1 「중단점 목록」, 7.2): `space` in the list turns the
/// selected breakpoint off in its place and on again: the document's set holds it `Off`, the row
/// keeps its place and says `중단점 꺼 둠` with the empty mark; F9 on its line then takes it away.
/// Catches a `space` that removes the breakpoint, moves it to the end, turns another one, or a
/// row that does not say it is off.
#[gpui::test]
fn space_turns_the_selected_breakpoint_off_and_on_in_its_place(cx: &mut TestAppContext) {
    let mut b = bench(cx);
    let [_, other, _] = b.docs;
    b.toggle(other, 1);
    b.toggle(other, 2);
    let lines = b.v.update(|_, cx| {
        let text =
            b.s.documents()
                .read(cx)
                .snapshot(other)
                .map(|d| d.text.clone());
        let text = text.unwrap_or_else(|| panic!("no text"));
        (text.lines()[1].id, text.lines()[2].id)
    });
    let entries = |b: &mut Bench| {
        let s = b.s.clone();
        b.v.update(|_, cx| {
            s.documents()
                .read(cx)
                .breakpoints(other)
                .map(|set| set.entries().to_vec())
                .unwrap_or_default()
        })
    };
    b.focus_list();
    b.v.simulate_keystrokes("down");
    assert_eq!(b.selected(), Some(0));
    b.v.simulate_keystrokes("space");
    draw(&mut b.v);
    assert_eq!(
        entries(&mut b),
        [Breakpoint::Off(lines.0), Breakpoint::Set(lines.1)]
    );
    let off = Some("중단점 꺼 둠".to_owned());
    assert_eq!(
        b.rows(),
        [
            (
                "other.hbt · 2줄".into(),
                "wait 1 ms".into(),
                off.clone(),
                None
            ),
            (
                "other.hbt · 3줄".into(),
                "wait 2 ms".into(),
                Some(PENDING.to_owned()),
                None
            ),
        ]
    );
    let list = b.list();
    let (mark, target) = b.v.update(|_, cx| {
        let rows = list.read(cx).rows();
        (rows[0].mark, rows[0].target.clone())
    });
    assert_eq!(
        (mark, target),
        (
            hbs_ui::debug_display::GutterMark::Off,
            BreakpointTarget::Off
        )
    );
    assert!(b.v.debug_bounds("status:info.svg:중단점 꺼 둠").is_some());
    // On again, in its place.
    b.v.simulate_keystrokes("space");
    draw(&mut b.v);
    assert_eq!(
        entries(&mut b),
        [Breakpoint::Set(lines.0), Breakpoint::Set(lines.1)]
    );
    // Off again, then F9 on its line takes it away (it does not turn it on).
    b.v.simulate_keystrokes("space");
    draw(&mut b.v);
    b.toggle(other, 1);
    assert_eq!(entries(&mut b), [Breakpoint::Set(lines.1)]);
}

/// Package UXR-W3M (`ux.md` 7.1, 7.2): the kept breakpoints of a file that is not open are in
/// the list after the open documents', read against the file on disk by the strict rule: one
/// whose kept line holds its text stands there, one whose line holds other text is `중단점 위치
/// 잃음` with its kept line and text (not moved to another line). `space` turns the standing one
/// off by its place; a lost one is refused with that word; `enter` asks to open the file at the
/// kept line. Catches a list of open documents only, a kept breakpoint placed on a similar line,
/// a `space` that changes the wrong kept breakpoint, and an `enter` to a lost one.
#[gpui::test]
fn a_closed_files_kept_breakpoints_are_listed_and_turned_off(cx: &mut TestAppContext) {
    let mut b = bench(cx);
    let closed = b.folder.join("closed.hbt");
    fs::write(&closed, b"test Closed\n  wait 1 ms\n  wait 2 ms\n")
        .unwrap_or_else(|e| panic!("{e}"));
    let root: Arc<Path> = Arc::from(fs::canonicalize(&b.folder).unwrap_or_else(|e| panic!("{e}")));
    let file: Arc<Path> = Arc::from(root.join("closed.hbt"));
    let kept = |line, text: &str, on| hbs_workspace::KeptBreakpoint {
        line,
        text: Arc::from(text),
        on,
    };
    let s = b.s.clone();
    b.v.update(|_, cx| {
        s.documents().update(cx, |d, cx| {
            d.keep_breakpoints_of(
                Some(root.clone()),
                vec![hbs_workspace::KeptFile {
                    file: file.clone(),
                    breakpoints: Arc::from([
                        kept(2, "  wait 1 ms", true),
                        kept(3, "  wait 9 ms", true),
                    ]),
                }],
                cx,
            )
        })
    });
    draw(&mut b.v);
    let rows = b.rows();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows[0].0.ends_with("closed.hbt · 2줄"), "{rows:?}");
    assert_eq!(
        (rows[0].1.as_str(), rows[0].2.as_deref()),
        ("wait 1 ms", None)
    );
    assert!(rows[1].0.ends_with("closed.hbt · 3줄"), "{rows:?}");
    assert_eq!(
        (rows[1].1.as_str(), rows[1].2.as_deref()),
        ("wait 9 ms", Some("중단점 위치 잃음"))
    );
    let list = b.list();
    let (events, _keep) = record::<BreakpointListEvent>(&mut b.v, &list);
    b.focus_list();
    b.v.simulate_keystrokes("down space");
    draw(&mut b.v);
    let now = b.v.update(|_, cx| s.documents().read(cx).kept_files());
    assert_eq!(
        *now[0].breakpoints,
        [kept(2, "  wait 1 ms", false), kept(3, "  wait 9 ms", true)]
    );
    assert_eq!(b.rows()[0].2.as_deref(), Some("중단점 꺼 둠"));
    b.v.simulate_keystrokes("enter");
    assert_eq!(
        events.borrow().last(),
        Some(&BreakpointListEvent::GoToFile {
            file: file.clone(),
            line: 2,
            text: Arc::from("  wait 1 ms"),
        })
    );
    b.v.simulate_keystrokes("down");
    let refused =
        b.v.update(|_, cx| list.update(cx, |l, cx| l.perform(BreakpointAction::Toggle, cx)));
    assert_eq!(
        refused.map_err(|e| e.text(UiLanguage::Korean)),
        Err("쓸 수 없음(중단점 위치 잃음)".to_owned())
    );
}
