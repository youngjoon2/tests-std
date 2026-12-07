#![cfg(test)]
mod modbus;
use super::{peer::Peer, peer_frame as frame, peer_text};
use hbs_bench::{
    descriptor::{Checksum, FramingKind},
    fixtures::{descriptor_demo_fan, descriptor_relay8},
    template::{TemplateContext, parse_template},
};
use hbs_schema::{UnitTable, language::Language};

/// The console language of a test of this binary that reads the peer's words: Korean, the one
/// other tests of the crate select (`why`, `session`). A worker of a supervised test has a
/// process of its own and reads them in English (`modbus`).
fn korean() {
    assert_eq!(crate::text::select(Language::Korean), Ok(()));
}

#[test]
fn channel_state_and_maps_follow_only_the_declared_whole_rules() {
    korean();
    let descriptor = descriptor_relay8();
    let mut peer = Peer::new(&descriptor, Default::default()).unwrap();
    assert_eq!(
        peer.receive(b"relay read 1\r\n").unwrap(),
        Some(b"off\r\n".to_vec())
    );
    assert_eq!(peer.receive(b"relay on 1\r\n").unwrap(), None);
    assert_eq!(
        peer.receive(b"relay read 1\r\n").unwrap(),
        Some(b"on\r\n".to_vec())
    );
    assert_eq!(
        peer.receive(b"relay read 2\r\n").unwrap(),
        Some(b"off\r\n".to_vec())
    );
    for wrong in [
        b"relay on 0\r\n".as_slice(),
        b"relay on 9\r\n",
        b"relay on 1 extra\r\n",
        b"relay on 1\n",
        b"relay on 1\r\nrelay on 2\r\n",
    ] {
        assert!(peer.receive(wrong).is_err(), "{wrong:?}");
    }
    let mut ambiguous = descriptor.clone();
    let table = ambiguous.sim.as_mut().unwrap();
    table.rules.push(table.rules[0].clone());
    assert!(
        Peer::new(&ambiguous, Default::default())
            .unwrap()
            .receive(b"relay on 1\r\n")
            .unwrap_err()
            .korean
            .contains("상대: 요청이 여러 규칙에 맞는다")
    );
    let mut unmapped = descriptor;
    unmapped.sim.as_mut().unwrap().rules[2].map.remove(1);
    assert!(
        Peer::new(&unmapped, Default::default())
            .unwrap()
            .receive(b"relay read 1\r\n")
            .unwrap_err()
            .korean
            .contains("상대: map에 그 낱말이 없다")
    );
}

#[test]
fn captures_and_reply_cases_are_explicit_atomic_and_preserve_the_token() {
    korean();
    let descriptor = descriptor_demo_fan();
    let mut peer = Peer::new(&descriptor, Default::default()).unwrap();
    assert_eq!(peer.receive(b"SPEED 1200\n").unwrap(), None);
    assert_eq!(peer.receive(b"SPEED?\n").unwrap(), Some(b"0\n".to_vec()));
    peer.receive(b"START\n").unwrap();
    assert_eq!(peer.receive(b"SPEED?\n").unwrap(), Some(b"1200\n".to_vec()));
    assert_eq!(
        peer.receive(b"STATE?\n").unwrap(),
        Some(b"RUNNING\n".to_vec())
    );
    assert_eq!(
        peer.receive(b"ALARM ON\n").unwrap(),
        Some(b"ALARM 7 overspeed\n".to_vec())
    );
    peer.receive(b"STOP\n").unwrap();
    assert_eq!(peer.receive(b"SPEED?\n").unwrap(), Some(b"0\n".to_vec()));
    let mut broken = descriptor.clone();
    let table = broken.sim.as_mut().unwrap();
    let mut capture = table.rules[1].captures[0].clone();
    capture.1.value = hbs_schema::Name::new("absent").unwrap();
    table.rules[2].captures.push(capture);
    let mut peer = Peer::new(&broken, Default::default()).unwrap();
    assert!(peer.receive(b"START\n").is_err());
    assert_eq!(
        peer.receive(b"STATE?\n").unwrap(),
        Some(b"STOPPED\n".to_vec())
    );
    let mut missing_branch = descriptor;
    let table = missing_branch.sim.as_mut().unwrap();
    table.rules[4]
        .reply_cases
        .as_mut()
        .unwrap()
        .cases
        .retain(|(name, _)| name.value != "stopped");
    assert!(
        Peer::new(&missing_branch, Default::default())
            .unwrap()
            .receive(b"SPEED?\n")
            .unwrap_err()
            .korean
            .contains("상대: 정확히 맞는 답 갈래가 없다")
    );
}

#[test]
fn independent_peer_framing_matches_hand_checksums_and_refuses_corruption() {
    let mut framing = descriptor_relay8().framing;
    framing.kind = FramingKind::ModbusRtu;
    framing.terminator = None;
    assert_eq!(
        frame::pack("05 00 00 ff 00", &framing, None).unwrap(),
        [1, 5, 0, 0, 255, 0, 140, 58]
    );
    assert_eq!(
        frame::unpack(&[1, 1, 0, 0, 0, 1, 253, 202], &framing).unwrap(),
        "0100000001"
    );
    for index in 0..8 {
        let mut bytes = [1, 5, 0, 0, 255, 0, 140, 58];
        bytes[index] ^= 1;
        assert!(frame::unpack(&bytes, &framing).is_err());
    }
    framing.kind = FramingKind::HexFrame;
    for (checksum, expected) in [
        (Checksum::Sum8, vec![170, 3, 0, 173]),
        (Checksum::Xor8, vec![170, 3, 0, 169]),
        (Checksum::Crc16Modbus, vec![1, 5, 0, 0, 255, 0, 140, 58]),
    ] {
        framing.checksum = Some(checksum);
        let text = if checksum == Checksum::Crc16Modbus {
            "01 05 00 00 ff 00"
        } else {
            "aa 03 00"
        };
        assert_eq!(frame::pack(text, &framing, None).unwrap(), expected);
        assert!(frame::unpack(&expected, &framing).is_ok());
    }
}

#[test]
fn request_captures_refuse_partial_ambiguous_and_inexact_decimal_forms() {
    korean();
    let range = descriptor_relay8().range;
    let template = |text| {
        parse_template(
            text,
            range,
            TemplateContext::SimRequest,
            &UnitTable::product(),
        )
        .value
        .unwrap()
    };
    let exact = template("V {value:dec(3,V)} END");
    assert_eq!(
        peer_text::capture(&exact, "V -12.500 END", false)
            .unwrap()
            .unwrap()[0]
            .1,
        "-12.500"
    );
    for bad in ["V 12.5 END", "V 12.5001 END", "V 12.500 END extra"] {
        assert!(peer_text::capture(&exact, bad, false).unwrap().is_none());
    }
    assert!(
        peer_text::capture(&template("{left}:{right}"), "a:b:c", false)
            .unwrap_err()
            .korean
            .contains("상대: 요청 전체를 둘 이상으로 읽을 수 있다")
    );
    assert!(
        peer_text::capture(&template("{same}:{same}"), "x:y", false)
            .unwrap()
            .is_none()
    );
    assert!(
        peer_text::capture(&template("{same}:{same}"), "x:x", false)
            .unwrap()
            .is_some()
    );
}
