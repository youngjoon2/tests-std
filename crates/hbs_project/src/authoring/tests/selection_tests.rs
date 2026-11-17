use super::*;
use crate::selection::OwnedReference;
use futures::channel::oneshot;
use hbs_doc::{RowLookup, SlotKey};

#[test]
fn plan_error_cancels_pending_navigation_without_selecting_from_the_old_plan() {
    let f = Fixture::new(SOURCE, None);
    let plan = f.plan();
    let selection = f.cx.read(|cx| f.project.read(cx).selection().clone());
    let first = plan.document.rows()[0].id;
    let second = plan.document.rows()[1].id;
    let reference = OwnedReference {
        tc: "1".into(),
        sequence: "1".into(),
        command: Some("FakeB".into()),
    };
    let (release, pause) = oneshot::channel();
    f.cx.update(|cx| {
        selection.update(cx, |model, cx| {
            model.select(
                plan.stamp.clone(),
                plan.document.clone(),
                SelectionTarget::Row(first),
                cx,
            );
            model.pause_navigation = Some(pause);
            model.navigate(
                plan.stamp.clone(),
                plan.document.clone(),
                reference.clone(),
                cx,
            );
        });
    });
    f.cx.run_until_parked();
    let before = f.cx.read(|cx| {
        let model = selection.read(cx);
        let navigation = model.navigation().unwrap();
        assert!(navigation.pending);
        assert!(navigation.result.is_none());
        assert_eq!(navigation.stamp, plan.stamp);
        let selected = model.selection().unwrap();
        assert_eq!(selected.target, SelectionTarget::Row(first));
        assert_eq!(selected.presence, Presence::Present);
        selected.clone()
    });

    f.edit(vec![Edit::Replace {
        range: 0..4,
        text: "tc".into(),
    }]);
    assert!(f.snapshot().plan.is_err());
    // Cancellation may already have dropped the receiver. Otherwise let all old
    // work finish after the invalid source publication, without wall-clock timing.
    let _ = release.send(());
    f.cx.run_until_parked();
    f.cx.read(|cx| {
        let model = selection.read(cx);
        assert_eq!(model.selection(), Some(&before));
        let navigation = model.navigation().unwrap();
        assert!(!navigation.pending);
        assert!(navigation.result.is_none());
        assert_eq!(navigation.stamp, plan.stamp);
        assert_eq!(navigation.current_stamp, plan.stamp);
    });

    f.apply(DocumentCommand::Undo);
    let repaired = f.plan();
    assert_eq!(plan.stamp.freshness(&repaired.stamp), Freshness::Stale);
    f.cx.update(|cx| {
        selection.update(cx, |model, cx| {
            model.navigate(
                repaired.stamp.clone(),
                repaired.document.clone(),
                reference,
                cx,
            );
        });
    });
    f.cx.run_until_parked();
    f.cx.read(|cx| {
        let model = selection.read(cx);
        let selected = model.selection().unwrap();
        assert_eq!(selected.target, SelectionTarget::Row(second));
        assert_eq!(selected.presence, Presence::Present);
        assert_eq!(selected.stamp, repaired.stamp);
        let navigation = model.navigation().unwrap();
        assert!(!navigation.pending);
        assert_eq!(navigation.freshness(), Freshness::Current);
        assert!(matches!(navigation.result.as_deref(), Some(Ok(RowLookup::Exact { row, .. })) if *row == second));
    });
}

#[test]
fn plan_error_cancels_pending_presence_without_publishing_old_structure() {
    for target in [
        SelectionTarget::TestCase(1),
        SelectionTarget::Slot(SlotKey { tc: 1, sequence: 1 }),
    ] {
        let f = Fixture::new(SOURCE, None);
        let plan = f.plan();
        let selection = f.cx.read(|cx| f.project.read(cx).selection().clone());
        let (release, pause) = oneshot::channel();
        f.cx.update(|cx| {
            selection.update(cx, |model, cx| {
                model.pause_presence = Some(pause);
                model.select(plan.stamp.clone(), plan.document.clone(), target, cx);
            });
        });
        f.cx.run_until_parked();
        let before =
            f.cx.read(|cx| selection.read(cx).selection().unwrap().clone());
        assert_eq!(before.presence, Presence::Checking);
        assert_eq!(before.stamp, plan.stamp);

        f.edit(vec![Edit::Replace {
            range: 0..4,
            text: "tc".into(),
        }]);
        assert!(f.snapshot().plan.is_err());
        // The old structure contains the target, so a missing suspension would
        // change Checking to Present when this pending calculation is released.
        let _ = release.send(());
        f.cx.run_until_parked();
        f.cx.read(|cx| {
            assert_eq!(selection.read(cx).selection(), Some(&before));
        });

        f.apply(DocumentCommand::Undo);
        let repaired = f.plan();
        assert_eq!(plan.stamp.freshness(&repaired.stamp), Freshness::Stale);
        f.cx.read(|cx| {
            let model = selection.read(cx);
            let selected = model.selection().unwrap();
            assert_eq!(selected.origin, before.origin);
            assert_eq!(selected.stamp, repaired.stamp);
            assert_eq!(selected.target, target);
            assert_eq!(selected.presence, Presence::Present);
        });
    }
}
