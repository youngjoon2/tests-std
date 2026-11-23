use hbs_wire::command::Method;
use hbs_wire::device::Direction;
use serde_json::Value;

const DIALOGUE: &str = include_str!("../../../../fixtures/s5/control/command.transcript");

#[test]
fn opposite_request_ids_can_overlap_and_every_callback_names_its_enclosing_command() {
    let mut lines = DIALOGUE.lines();
    assert_eq!(lines.next(), Some("hbs-transcript 1 bundle D"));
    let frames: Vec<_> = lines
        .map(|line| {
            let (way, json) = line.split_once(' ').unwrap();
            (way, serde_json::from_str::<Value>(json).unwrap())
        })
        .collect();
    assert_eq!(frames.len(), 10);
    for (i, expected) in [
        (0, Method::Run),
        (1, Method::Invoke),
        (3, Method::Wait),
        (5, Method::Record),
        (8, Method::Invoke),
    ] {
        let (way, frame) = &frames[i];
        assert_eq!(
            Method::parse(frame["method"].as_str().unwrap()),
            Some(expected)
        );
        assert_eq!(
            expected.direction(),
            if *way == ">" {
                Direction::HostToAdapter
            } else {
                Direction::AdapterToHost
            }
        );
        if i > 0 {
            assert_eq!(frame["params"]["parent"], frames[0].1["id"]);
            assert_eq!(frame["id"], frames[i + 1].1["id"]);
        }
    }
    assert_eq!(frames[0].1["id"], frames[1].1["id"]);
    assert_eq!(frames[0].1["id"], frames[7].1["id"]);
    assert_eq!(frames[0].1["params"]["roles"]["fan"], "cooler");
    assert_eq!(
        frames[2].1["result"]["values"]["speed"],
        frames[7].1["result"]["outputs"]["speed"]
    );
    assert_eq!(frames[9].1["error"]["data"]["kind"], "rejected");
}
