use super::*;
use gpui::TestAppContext;
use hbs_runs::ResultsError;
use hbs_workspace::Navigator;

struct Host(Entity<ResultsView>);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

fn history(folder: &str) -> HistoryState {
    let folder: Arc<Path> = Path::new(folder).into();
    HistoryState::Ready(Arc::from([RunEntry {
        started_utc: "20260101T000000Z".into(),
        target: None,
        refusal: None,
        source: None,
        state: EntryState::Unreadable(ResultsError::Read {
            path: folder.clone(),
            detail: "기록을 읽지 못함".into(),
        }),
        folder,
    }]))
}

#[gpui::test]
fn clicking_the_visible_history_row_while_its_replacement_is_being_built_opens_its_folder(
    cx: &mut TestAppContext,
) {
    let a = "C:/example/history-a";
    let b = "C:/example/history-b";
    let (host, visual) = cx.add_window_view(|w, cx| {
        let services = ResultsServices::new(
            cx.new(Runs::new),
            cx.new(Documents::new),
            cx.new(Navigator::new),
        );
        let appearance = cx.new(|cx| UiAppearance::defaults(w, cx));
        Host(create_results(services, appearance, 0, w, cx))
    });
    let view = visual.update(|_, cx| host.read(cx).0.clone());
    visual.update(|_, cx| view.update(cx, |v, cx| v.set_history(history(a), cx)));
    visual.run_until_parked();
    let old = visual.update(|w, cx| {
        view.update(cx, |v, cx| {
            let old = TreeEvent::Selected {
                id: v.history_rows.row(0).unwrap().id,
            };
            let tree = v.history.clone();
            v.set_history(history(b), cx);
            // The replacement's foreground installation cannot run inside this update.
            v.history_event(&tree, &old, w, cx);
            assert_eq!(v.wanted.as_deref(), Some(Path::new(a)));
            old
        })
    });
    visual.run_until_parked();
    visual.update(|w, cx| {
        view.update(cx, |v, cx| {
            let tree = v.history.clone();
            v.history_event(&tree, &old, w, cx);
            assert_eq!(v.wanted.as_deref(), Some(Path::new(a)));
            let current = TreeEvent::Selected {
                id: v.history_rows.row(0).unwrap().id,
            };
            v.history_event(&tree, &current, w, cx);
            assert_eq!(v.wanted.as_deref(), Some(Path::new(b)));
        });
    });
}
