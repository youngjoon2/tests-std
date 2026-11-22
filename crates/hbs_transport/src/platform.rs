//! The platform boundary. S3-N5a supplies every operation here.

use crate::{
    Channel, ChannelSettings, ControlLines, TransportError, TransportErrorKind, validate_open,
};
use hbs_bench::TransportAddress;
use std::time::Instant;

pub fn open(
    address: TransportAddress,
    settings: ChannelSettings,
    _deadline: Instant,
) -> Result<Box<dyn Channel>, TransportError> {
    validate_open(address, settings)?;
    SystemChannel::open()
}

struct SystemChannel;

impl SystemChannel {
    fn open() -> Result<Box<dyn Channel>, TransportError> {
        Err(stage("open"))
    }
}

fn stage(operation: &'static str) -> TransportError {
    TransportError::new(TransportErrorKind::NotInThisStage, operation)
}

impl Channel for SystemChannel {
    fn write_all(&mut self, _: &[u8], _: Instant) -> Result<(), TransportError> {
        Err(stage("write"))
    }
    fn read(&mut self, _: &mut [u8], _: Instant) -> Result<usize, TransportError> {
        Err(stage("read"))
    }
    fn read_available(&mut self, _: &mut [u8], _: Instant) -> Result<usize, TransportError> {
        Err(stage("read available"))
    }
    fn purge(&mut self, _: Instant) -> Result<(), TransportError> {
        Err(stage("purge"))
    }
    fn close(&mut self) -> Result<(), TransportError> {
        Err(stage("close"))
    }
    fn control_lines(&mut self, _: Instant) -> Result<ControlLines, TransportError> {
        Err(stage("control lines"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_unopened_platform_operation_is_a_stage_boundary() {
        // Mutation: any platform method silently succeeds or invents modem inputs.
        let mut channel = SystemChannel;
        let at = Instant::now();
        let mut bytes = [0; 2];
        assert_eq!(
            channel.write_all(&[1], at).unwrap_err().kind,
            TransportErrorKind::NotInThisStage
        );
        assert_eq!(
            channel.read(&mut bytes, at).unwrap_err().kind,
            TransportErrorKind::NotInThisStage
        );
        assert_eq!(
            channel.read_available(&mut bytes, at).unwrap_err().kind,
            TransportErrorKind::NotInThisStage
        );
        assert_eq!(
            channel.purge(at).unwrap_err().kind,
            TransportErrorKind::NotInThisStage
        );
        assert_eq!(
            channel.close().unwrap_err().kind,
            TransportErrorKind::NotInThisStage
        );
        assert_eq!(
            channel.control_lines(at).unwrap_err().kind,
            TransportErrorKind::NotInThisStage
        );
        assert_eq!(bytes, [0; 2]);
    }
}
