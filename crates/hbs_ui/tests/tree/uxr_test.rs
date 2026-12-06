//! Package UXR-TEST (contract change UXR-C2, `ux.md` 2.1.3 「행의 동작과 문맥 메뉴」): a row's
//! status at its end, its buttons, and its context menu.
use super::*;
use hbs_ui::menu::MenuEntry;
use hbs_ui::theme::Token;
use hbs_ui::tree::{
    TreeMenuChosen, TreeMenuRequested, TreeRowButton, TreeRowButtonPressed, TreeRowStatus,
};

/// The valid rows with a status on the row `bench/power/limit` (index 5) and the buttons on it
/// and on `notes` (index 7).
struct Marked(RowSource);

impl TreeSource for Marked {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn row(&self, index: usize) -> Option<TreeRow> {
        self.0.row(index)
    }
    fn position(&self, id: &str) -> Option<usize> {
        self.0.position(id)
    }
    fn parent(&self, index: usize) -> Option<usize> {
        self.0.parent(index)
    }
    fn row_status(&self, index: usize) -> Option<TreeRowStatus> {
        (index == 5).then(|| TreeRowStatus {
            icon: Icon::Success,
            token: Token::Success,
            text: "통과 · 시뮬레이션 실행".into(),
            tooltip: None,
        })
    }
    fn row_buttons(&self, index: usize) -> bool {
        index == 5 || index == 7
    }
}

fn marked(f: &mut Fixture) {
    let given: Rc<dyn TreeSource> = Rc::new(Marked(RowSource::new(tree_rows_valid())));
    f.harness.update(|tree, _, cx| {
        tree.set_source(given, cx);
        tree.set_row_buttons(
            vec![
                TreeRowButton {
                    icon: Icon::Run,
                    label: "실행".into(),
                    unavailable: None,
                },
                TreeRowButton {
                    icon: Icon::StepInto,
                    label: "디버그".into(),
                    unavailable: Some("디버그: 쓸 수 없음(이유)".into()),
                },
            ],
            cx,
        );
        tree.allow_menu(cx);
    });
    f.harness.draw();
}

/// The status stands at the end of its row and is painted; the buttons show on the selected row
/// that carries them and on no other; pressing the available one sends its press, the off one
/// sends nothing. Catches a status not drawn, buttons on every row or on none, and an off
/// button that still runs.
#[gpui::test]
fn a_rows_status_is_painted_and_its_buttons_show_on_the_selected_row(cx: &mut TestAppContext) {
    let mut f = open(cx);
    marked(&mut f);
    let extras = f.harness.read(|tree, _| tree.row_extras());
    assert!(
        extras
            .iter()
            .any(|e| e.index == 5 && e.status.as_deref() == Some("통과 · 시뮬레이션 실행")),
        "{extras:?}"
    );
    assert!(extras.iter().all(|e| e.buttons.is_empty()), "{extras:?}");
    let pressed = f
        .harness
        .record::<Tree, TreeRowButtonPressed>(&f.harness.part.clone());
    f.at("bench/power/limit");
    let extras = f.harness.read(|tree, _| tree.row_extras());
    let row = extras.iter().find(|e| e.index == 5).unwrap();
    assert_eq!(row.buttons, [true, false]);
    let run = f.harness.bounds("tree-row-button-5-0").unwrap().center();
    f.harness.click(run, Modifiers::none());
    let debug = f.harness.bounds("tree-row-button-5-1").unwrap().center();
    f.harness.click(debug, Modifiers::none());
    assert_eq!(
        pressed.take(),
        [TreeRowButtonPressed {
            id: "bench/power/limit".into(),
            button: 0
        }]
    );
}

/// The right button on a row selects it and asks for its menu; the owner's entries open, an
/// off entry cannot be chosen and Enter on the active entry sends its choice; Shift+F10 asks for
/// the selected row's menu. Catches a right press that leaves the selection where it was, a menu
/// that opens without the owner's entries, an off entry that can be chosen, and the key that
/// asks nothing.
#[gpui::test]
fn the_right_button_and_shift_f10_ask_for_the_rows_menu(cx: &mut TestAppContext) {
    let mut f = open(cx);
    marked(&mut f);
    let tree = f.harness.part.clone();
    let asked = f.harness.record::<Tree, TreeMenuRequested>(&tree);
    let chosen = f.harness.record::<Tree, TreeMenuChosen>(&tree);
    let at = f.row_centre(7);
    f.harness.cx.simulate_event(MouseDownEvent {
        position: at,
        modifiers: Modifiers::none(),
        button: MouseButton::Right,
        click_count: 1,
        first_mouse: false,
    });
    f.harness.draw();
    assert_eq!(f.selected().as_deref(), Some("notes"));
    assert_eq!(asked.take(), [TreeMenuRequested { id: "notes".into() }]);
    let entries = vec![
        MenuEntry::new("꺼진 항목")
            .disabled("쓸 수 없음(이유)")
            .unwrap(),
        MenuEntry::new("열기"),
    ];
    f.harness
        .update(|tree, window, cx| tree.open_menu(entries, window, cx));
    f.harness.draw();
    assert!(f.harness.read(|tree, cx| tree.menu_open(cx)));
    f.harness.key("enter");
    assert_eq!(
        chosen.take(),
        [TreeMenuChosen {
            id: "notes".into(),
            index: 1
        }]
    );
    assert!(!f.harness.read(|tree, cx| tree.menu_open(cx)));
    f.at("bench/readme");
    let focus = f.harness.read(|tree, cx| tree.focus_handle(cx));
    f.harness.focus(&focus);
    f.harness.key("shift-f10");
    assert_eq!(
        asked.take(),
        [TreeMenuRequested {
            id: "bench/readme".into()
        }]
    );
}
