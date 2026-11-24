use super::*;
use hbs_schema::{ClockName, Nanos, ScopeSeg};

const HAND: &str = include_str!("../../../../fixtures/s5/control/debug-session.transcript");

fn body(line: &str) -> &str {
    match line
        .split_once("\"params\":")
        .and_then(|(_, params)| params.strip_suffix('}'))
    {
        Some(body) => body,
        None => panic!("transcript row has no params object: {line}"),
    }
}

#[test]
fn debug_start_step_inside_and_a_group_frame_use_the_hand_transcript() {
    let lines: Vec<_> = HAND.lines().collect();
    assert_eq!(lines.len(), 9);
    let start = DebugStart::decode(&raw(body(lines[1]))).unwrap().value;
    assert!(start.pause_on_failure);
    assert_eq!(start.start.tests[0].path, "*");
    assert_eq!(start.breakpoints[0].line, 7);
    check(start, body(lines[1]));
    for (line, state, token, last, line_no) in [
        (3, DebugState::AtBreakpoint, 3, FrameKind::Test, 7),
        (6, DebugState::Paused, 4, FrameKind::Group, 4),
    ] {
        let data = body(lines[line]);
        let observed = DebugChanged::decode(&raw(data)).unwrap().value;
        assert_eq!(observed.run, "*");
        assert_eq!(observed.state, Known::Known(state));
        assert_eq!(observed.token, token);
        assert_eq!(observed.target, Known::Known(Target::Simulated));
        assert_eq!(
            observed.at,
            Some((Known::Known(ClockName::Virtual), Nanos(0)))
        );
        assert_eq!(observed.frames.last().unwrap().kind, Known::Known(last));
        assert_eq!(observed.step.as_ref().unwrap().line, line_no);
        if state == DebugState::Paused {
            assert_eq!(
                observed.step.as_ref().unwrap().path,
                [ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Call(7)]
            );
        }
        check(observed, data);
    }
    for (i, op) in [(4, DebugOperation::StepIn), (7, DebugOperation::Continue)] {
        check(
            DebugControl {
                run: "*".into(),
                token: 3,
                operation: Known::Known(op),
                breakpoints: None,
            },
            body(lines[i]),
        );
    }
}

#[test]
fn invalid_debug_controls_and_unclocked_deadlines_are_not_admitted() {
    let lines: Vec<_> = HAND.lines().collect();
    let step_in = body(lines[4]);
    assert!(
        DebugControl::decode(&raw(&step_in.replace("step-in", "replace-breakpoints"))).is_err()
    );
    assert!(DebugControl::decode(&raw(&step_in.replace("3,", "3,\"breakpoints\":[],"))).is_err());
    let state = body(lines[6]);
    for invalid in [
        state.replace(",\"clock\":\"virtual\"", ""),
        state.replace("\"at_ns\":0,", ""),
        state.replace("\"at_ns\":0,\"clock\":\"virtual\"", "\"until_ns\":7"),
    ] {
        assert!(DebugChanged::decode(&raw(&invalid)).is_err());
    }
    let unknown =
        DebugChanged::decode(&raw(&state.replace("\"paused\"", "\"future pause\""))).unwrap();
    assert_eq!(
        unknown.value.state,
        Known::Unrecognized("future pause".into())
    );
    let start = DebugStart::decode(&raw(body(lines[1]))).unwrap().value;
    let mut repeated = start.clone();
    repeated.breakpoints.push(start.breakpoints[0].clone());
    assert!(repeated.encode().is_err());
    let many = DebugStart {
        breakpoints: vec![start.breakpoints[0].clone(); BREAKPOINTS_MAX + 1],
        ..start
    };
    assert!(many.encode().is_err());
}

#[test]
fn replacement_and_a_clocked_pause_deadline_use_the_declared_members() {
    let ctl = r#"{"run":"*","token":7,"operation":"replace-breakpoints","breakpoints":[]}"#;
    let update = DebugControl::decode(&raw(ctl)).unwrap().value;
    assert_eq!(
        update.operation,
        Known::Known(DebugOperation::ReplaceBreakpoints)
    );
    assert_eq!(update.breakpoints, Some(Vec::new()));
    check(update, ctl);
    let held = r#"{"run":"*","target":"bench","token":8,"state":"paused","frames":[],"at_ns":12,"clock":"engine","until_ns":99}"#;
    let state = DebugChanged::decode(&raw(held)).unwrap().value;
    assert_eq!(state.until, Some(Nanos(99)));
    check(state, held);
}
