//! Packet boundaries, independent hand examples, and field-level failure reasons.
use hbs_transport::hid::{ReportError, ReportLayout};

fn bytes(text: &str) -> Vec<u8> {
    if text == "-" {
        return vec![];
    }
    let (pairs, tail) = text.as_bytes().as_chunks::<2>();
    assert!(tail.is_empty());
    pairs
        .iter()
        .map(|pair| {
            match std::str::from_utf8(pair)
                .ok()
                .and_then(|s| u8::from_str_radix(s, 16).ok())
            {
                Some(v) => v,
                None => panic!("invalid hand-written byte"),
            }
        })
        .collect()
}
#[test]
fn hand_reports_keep_ids_and_nuls_and_refuse_short_long_or_wrong_id_reports() {
    let mut lines = include_str!("../../../../fixtures/s4/transport/hid.cases").lines();
    assert_eq!(lines.next(), Some("hbs-hid-cases 2"));
    let mut counts = [0; 4];
    for line in lines {
        let fields: Vec<_> = line.split_whitespace().collect();
        let [id, length, packet, kind, detail] = fields.as_slice() else {
            panic!("invalid report case")
        };
        let layout = ReportLayout {
            id: id.parse().unwrap(),
            length: length.parse().unwrap(),
        };
        let raw = bytes(packet);
        match *kind {
            "ok" => {
                counts[0] += 1;
                let expected = bytes(detail);
                assert_eq!(layout.payload(&raw).unwrap(), expected);
                assert_eq!(layout.output(&expected).unwrap(), raw);
            }
            "id" => {
                counts[1] += 1;
                assert_eq!(
                    layout.payload(&raw),
                    Err(ReportError::Id {
                        expected: layout.id,
                        actual: detail.parse().unwrap()
                    })
                );
            }
            "short" | "long" => {
                counts[if *kind == "short" { 2 } else { 3 }] += 1;
                assert_eq!(
                    layout.payload(&raw),
                    Err(ReportError::Length {
                        expected: usize::from(layout.length.get()),
                        actual: detail.parse().unwrap()
                    })
                );
                assert!(layout.output(&raw[1..]).is_err());
            }
            _ => panic!("unknown report case"),
        }
    }
    assert_eq!(counts, [3, 1, 1, 1]);
}
