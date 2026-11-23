//! A tunnel notification carries exactly one HID report. Keep the boundary even on
//! malformed input, so a short or long input cannot become a valid neighbouring packet.
use super::{Packets, ReportError, ReportLayout, Reports};
use crate::{Channel, TransportError, TransportErrorKind, check_deadline, check_size};
use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TryRecvError, TrySendError},
    time::Instant,
};

const PACKETS: usize = 16;
struct Endpoint {
    incoming: Receiver<Vec<u8>>,
    outgoing: SyncSender<Vec<u8>>,
}
pub struct ReportPeer(Endpoint);

pub fn pair(input: ReportLayout, output: ReportLayout) -> (Box<dyn Channel>, ReportPeer) {
    let (tx, peer_rx) = mpsc::sync_channel(PACKETS);
    let (peer_tx, rx) = mpsc::sync_channel(PACKETS);
    (
        Box::new(Reports::new(
            Endpoint {
                incoming: rx,
                outgoing: tx,
            },
            input,
            output,
        )),
        ReportPeer(Endpoint {
            incoming: peer_rx,
            outgoing: peer_tx,
        }),
    )
}
impl Endpoint {
    fn send(&self, bytes: &[u8], deadline: Instant) -> Result<(), TransportError> {
        check_deadline(deadline, "memory HID write")?;
        check_size(bytes.len(), "memory HID write")?;
        self.outgoing.try_send(bytes.to_vec()).map_err(|err| {
            TransportError::new(
                match err {
                    TrySendError::Full(_) => TransportErrorKind::Limit { limit: PACKETS },
                    TrySendError::Disconnected(_) => TransportErrorKind::Closed,
                },
                "memory HID write",
            )
        })
    }
    fn next(&self, deadline: Instant, available: bool) -> Result<Option<Vec<u8>>, TransportError> {
        check_deadline(deadline, "memory HID read")?;
        if available {
            return match self.incoming.try_recv() {
                Ok(bytes) => Ok(Some(bytes)),
                Err(TryRecvError::Empty) => Ok(None),
                Err(TryRecvError::Disconnected) => Err(TransportError::new(
                    TransportErrorKind::Closed,
                    "memory HID read",
                )),
            };
        }
        self.incoming
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map(Some)
            .map_err(|err| {
                TransportError::new(
                    match err {
                        RecvTimeoutError::Timeout => TransportErrorKind::Timeout,
                        RecvTimeoutError::Disconnected => TransportErrorKind::Closed,
                    },
                    "memory HID read",
                )
            })
    }
}
impl ReportPeer {
    pub fn input(&self, bytes: &[u8], deadline: Instant) -> Result<(), TransportError> {
        self.0.send(bytes, deadline)
    }
    pub fn output(&self, deadline: Instant) -> Result<Vec<u8>, TransportError> {
        self.0
            .next(deadline, false)?
            .ok_or_else(|| TransportError::new(TransportErrorKind::Closed, "memory HID output"))
    }
}
impl Packets for Endpoint {
    fn write(&mut self, packet: &[u8], deadline: Instant) -> Result<usize, TransportError> {
        self.send(packet, deadline)?;
        Ok(packet.len())
    }
    fn read(
        &mut self,
        buffer: &mut [u8],
        deadline: Instant,
        available: bool,
    ) -> Result<Option<usize>, TransportError> {
        let Some(bytes) = self.next(deadline, available)? else {
            return Ok(None);
        };
        if bytes.len() > buffer.len() {
            return Err(TransportError::new(
                TransportErrorKind::InvalidReport {
                    fault: ReportError::Length {
                        expected: buffer.len(),
                        actual: bytes.len(),
                    },
                    bytes,
                },
                "memory HID read",
            ));
        }
        buffer[..bytes.len()].copy_from_slice(&bytes);
        Ok(Some(bytes.len()))
    }
    fn purge(&mut self, deadline: Instant) -> Result<(), TransportError> {
        while self.next(deadline, true)?.is_some() {}
        Ok(())
    }
}
