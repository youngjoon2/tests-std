mod native;
mod template;
use hbs_driver_gdb::{FrameError, decode_packet, encode_packet};
#[test]
fn framing_uses_the_transmitted_checksum_and_keeps_ack_separate() {
    let text = include_str!("../../../fixtures/s5/debugger/rsp.lines");
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines[0], "hbs-debugger-bytes 1 rsp");
    for ((index, payload), reply) in [(1, b"?".as_slice()), (4, b"m1000,4".as_slice())]
        .into_iter()
        .zip([b"S05".as_slice(), b"01020304".as_slice()])
    {
        assert_eq!(
            encode_packet(payload).unwrap(),
            lines[index].strip_prefix("> ").unwrap().as_bytes()
        );
        assert_eq!(
            decode_packet(lines[index + 1].strip_prefix("< +").unwrap().as_bytes()).unwrap(),
            reply
        );
        assert_eq!(lines[index + 2], "> +");
    }
    assert_eq!(
        encode_packet(b"#").unwrap(),
        [b'$', b'}', 3, b'#', b'8', b'0']
    );
    assert_eq!(decode_packet(b"$S05#00"), Err(FrameError::InvalidChecksum));
    assert_eq!(decode_packet(b"$}#7d"), Err(FrameError::Incomplete));
}
