use super::*;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
struct Peer {
    input: Vec<u8>,
    written: usize,
    journal: Arc<Mutex<Vec<Vec<u8>>>>,
}
impl Packets for Peer {
    fn write(&mut self, packet: &[u8], _: Instant) -> Result<usize, TransportError> {
        self.journal
            .lock()
            .map_err(|_| TransportError::new(TransportErrorKind::Poisoned, "test journal"))?
            .push(packet.to_vec());
        Ok(self.written)
    }
    fn read(
        &mut self,
        packet: &mut [u8],
        _: Instant,
        available: bool,
    ) -> Result<Option<usize>, TransportError> {
        if available && self.input.is_empty() {
            return Ok(None);
        }
        let input = std::mem::take(&mut self.input);
        packet[..input.len()].copy_from_slice(&input);
        Ok(Some(input.len()))
    }
    fn purge(&mut self, _: Instant) -> Result<(), TransportError> {
        self.input.clear();
        Ok(())
    }
}
#[test]
fn one_failed_packet_is_never_split_or_resent_and_invalid_input_keeps_original_bytes() {
    let limit = Instant::now() + Duration::from_secs(20);
    let layout = ReportLayout {
        id: 7,
        length: std::num::NonZeroU16::new(3).unwrap(),
    };
    let calls = Arc::new(Mutex::new(Vec::new()));
    let peer = Peer {
        input: vec![3, 0, 255],
        written: 2,
        journal: calls.clone(),
    };
    let mut reports = Reports::new(peer, layout, layout);
    let e = reports.write_all(&[9, 8], limit).unwrap_err();
    assert_eq!(e.transferred, 1);
    assert!(e.header_sent);
    assert_eq!(
        e.kind,
        TransportErrorKind::Report(ReportError::Length {
            expected: 3,
            actual: 2
        })
    );
    let mut buf = [42, 42];
    let e = reports.read(&mut buf, limit).unwrap_err();
    assert_eq!(
        e.kind,
        TransportErrorKind::InvalidReport {
            fault: ReportError::Id {
                expected: 7,
                actual: 3
            },
            bytes: vec![3, 0, 255]
        }
    );
    assert_eq!(buf, [42; 2]);
    assert_eq!(reports.read_available(&mut buf, limit), Ok(0));
    assert_eq!(
        reports.write_all(&[5, 8], Instant::now()).unwrap_err().kind,
        TransportErrorKind::Timeout
    );
    reports.close().unwrap();
    assert_eq!(
        reports.write_all(&[5, 8], limit).unwrap_err().kind,
        TransportErrorKind::Closed
    );
    assert_eq!(*calls.lock().unwrap(), [vec![7, 9, 8]]);
}

#[test]
fn byte_reads_share_one_validated_report_and_id_only_progress_is_visible() {
    let deadline = Instant::now() + Duration::from_secs(5);
    let input = ReportLayout {
        id: 0,
        length: NonZeroU16::new(4).unwrap(),
    };
    let output = ReportLayout {
        id: 9,
        length: NonZeroU16::new(3).unwrap(),
    };
    let calls = Arc::new(Mutex::new(Vec::new()));
    let peer = Peer {
        input: vec![0, 0, 42, 255],
        written: 1,
        journal: calls.clone(),
    };
    let mut channel = Reports::new(peer, input, output);
    let mut byte = [7];
    assert_eq!(channel.read(&mut [], deadline), Ok(0));
    assert_eq!(channel.read(&mut byte, deadline), Ok(1));
    assert_eq!(byte, [0]);
    let mut tail = [0; 3];
    assert_eq!(channel.read_available(&mut tail, deadline), Ok(2));
    assert_eq!(tail, [42, 255, 0]);
    assert_eq!(channel.read_available(&mut tail, deadline), Ok(0));
    let error = channel.write_all(&[3, 5], deadline).unwrap_err();
    assert!(error.header_sent);
    assert_eq!(error.transferred, 0);
    assert_eq!(*calls.lock().unwrap(), [vec![9, 3, 5]]);
}

#[test]
fn tunnel_preserves_each_malformed_packet_and_both_directional_layouts() {
    let deadline = Instant::now() + Duration::from_secs(5);
    let input = ReportLayout {
        id: 2,
        length: NonZeroU16::new(4).unwrap(),
    };
    let output = ReportLayout {
        id: 3,
        length: NonZeroU16::new(2).unwrap(),
    };
    let (mut channel, peer) = pair(input, output);
    assert_eq!(channel.report_layouts(), Some((input, output)));
    assert_eq!(channel.read_report(deadline, true), Ok(None));
    for raw in [&[2, 17][..], &[2, 18], &[2, 0, 1, 2, 3], &[0, 3, 4, 5], &[]] {
        peer.input(raw, deadline).unwrap();
    }
    for raw in [&[2, 17][..], &[2, 18], &[2, 0, 1, 2, 3], &[0, 3, 4, 5], &[]] {
        let fault = if raw.len() == 4 {
            ReportError::Id {
                expected: 2,
                actual: 0,
            }
        } else {
            ReportError::Length {
                expected: 4,
                actual: raw.len(),
            }
        };
        assert_eq!(
            channel.read_report(deadline, false).unwrap_err().kind,
            TransportErrorKind::InvalidReport {
                fault,
                bytes: raw.to_vec()
            }
        );
    }
    peer.input(&[2, 0, 17, 0], deadline).unwrap();
    assert_eq!(
        channel.read_report(deadline, false),
        Ok(Some(vec![2, 0, 17, 0]))
    );
    channel.write_all(&[255], deadline).unwrap();
    assert_eq!(peer.output(deadline).unwrap(), [3, 255]);
    channel.close().unwrap();
    assert_eq!(
        peer.output(deadline).unwrap_err().kind,
        TransportErrorKind::Closed
    );
}

#[test]
fn an_id_only_report_stays_available_when_a_blocking_byte_read_cannot_produce_data() {
    let layout = ReportLayout {
        id: 7,
        length: NonZeroU16::new(1).unwrap(),
    };
    let (mut channel, peer) = pair(layout, layout);
    let deadline = Instant::now() + Duration::from_secs(10);
    peer.input(&[7], deadline).unwrap();
    assert_eq!(
        channel.read(&mut [1], deadline).unwrap_err().kind,
        TransportErrorKind::Unsupported
    );
    assert_eq!(channel.read_report(deadline, false), Ok(Some(vec![7])));
}
