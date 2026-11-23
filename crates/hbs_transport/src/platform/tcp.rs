//! IPv4 TCP with blocking, finite waits and explicitly nonblocking available reads.

use super::{Device, io_error, remaining};
use crate::{ControlLines, TransportError, TransportErrorKind, check_deadline};
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream};
use std::time::Instant;

pub(super) struct Tcp {
    stream: TcpStream,
    usable: bool,
}

impl Tcp {
    pub(super) fn open(ip: [u8; 4], port: u16, deadline: Instant) -> Result<Self, TransportError> {
        let address = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::from(ip), port));
        let stream = TcpStream::connect_timeout(&address, remaining(deadline, "open tcp")?)
            .map_err(|error| io_error(error, "open tcp", true))?;
        stream
            .set_nodelay(true)
            .map_err(|error| io_error(error, "set TCP_NODELAY", false))?;
        check_deadline(deadline, "open tcp")?;
        Ok(Self {
            stream,
            usable: true,
        })
    }

    fn check(&self) -> Result<(), TransportError> {
        if self.usable {
            Ok(())
        } else {
            Err(TransportError::new(
                TransportErrorKind::Closed,
                "tcp mode restore failed",
            ))
        }
    }

    fn available(&mut self, bytes: &mut [u8], deadline: Instant) -> Result<usize, TransportError> {
        self.stream
            .set_nonblocking(true)
            .map_err(|error| io_error(error, "read available", false))?;
        // No await or other owner can access this stream while its mode is changed.
        let result = check_deadline(deadline, "read available").and_then(|()| {
            match self.stream.read(bytes) {
                Ok(0) => Err(TransportError::new(
                    TransportErrorKind::Closed,
                    "read available",
                )),
                Ok(count) => Ok(count),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(0),
                Err(error) => Err(io_error(error, "read available", false)),
            }
        });
        if let Err(error) = self.stream.set_nonblocking(false) {
            // Never let a later blocking call unknowingly run in the wrong mode.
            self.usable = false;
            let count = match &result {
                Ok(count) => *count,
                Err(error) => error.transferred,
            };
            return Err(TransportError::new(
                TransportErrorKind::Io {
                    code: error.raw_os_error(),
                    detail: format!("TCP blocking mode restore: {error}; read result: {result:?}"),
                },
                "read available",
            )
            .after(count));
        }
        result
    }
}

impl Device for Tcp {
    fn write(&mut self, bytes: &[u8], deadline: Instant) -> Result<usize, TransportError> {
        self.check()?;
        self.stream
            .set_write_timeout(Some(remaining(deadline, "write")?))
            .map_err(|error| io_error(error, "write timeout", false))?;
        check_deadline(deadline, "write")?;
        self.stream
            .write(bytes)
            .map_err(|error| io_error(error, "write", false))
    }
    fn read(
        &mut self,
        bytes: &mut [u8],
        deadline: Instant,
        available: bool,
    ) -> Result<usize, TransportError> {
        self.check()?;
        if available {
            return self.available(bytes, deadline);
        }
        self.stream
            .set_read_timeout(Some(remaining(deadline, "read")?))
            .map_err(|error| io_error(error, "read timeout", false))?;
        check_deadline(deadline, "read")?;
        match self
            .stream
            .read(bytes)
            .map_err(|error| io_error(error, "read", false))?
        {
            0 => Err(TransportError::new(TransportErrorKind::Closed, "read")),
            count => Ok(count),
        }
    }
    fn purge(&mut self, deadline: Instant) -> Result<(), TransportError> {
        self.check()?;
        let mut bytes = [0; 4096];
        loop {
            check_deadline(deadline, "purge")?;
            if self.available(&mut bytes, deadline)? == 0 {
                return Ok(());
            }
            // Discard received bytes only; each continuation is bounded by deadline.
        }
    }
    fn control_lines(&mut self, _: Instant) -> Result<ControlLines, TransportError> {
        Err(TransportError::new(
            TransportErrorKind::Unsupported,
            "control lines",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_testkit::{Limits, Role, supervise};
    use std::net::TcpListener;
    use std::time::Duration;

    #[test]
    fn available_reads_and_purge_consume_only_received_bytes() {
        // Mutation: available reads block or lose bytes, purge leaves input or drops output.
        if supervise(
            "platform::tcp::tests::available_reads_and_purge_consume_only_received_bytes",
            Limits {
                case: Duration::from_secs(30),
                reap: Duration::from_secs(10),
            },
        ) == Role::Supervisor
        {
            return;
        }
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut channel = Tcp::open(
            [127, 0, 0, 1],
            listener.local_addr().unwrap().port(),
            deadline,
        )
        .unwrap();
        assert!(channel.stream.nodelay().unwrap());
        let (mut peer, _) = listener.accept().unwrap();
        peer.set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        channel
            .stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let mut byte = [0; 1];
        peer.write_all(b"a").unwrap();
        // A blocking peek is a readiness event; it neither consumes input nor polls a clock.
        assert_eq!(channel.stream.peek(&mut byte).unwrap(), 1);
        assert_eq!(channel.read(&mut byte, deadline, true).unwrap(), 1);
        assert_eq!(byte, [b'a']);
        assert_eq!(channel.read(&mut byte, deadline, true).unwrap(), 0);
        peer.write_all(b"b").unwrap();
        assert_eq!(channel.stream.peek(&mut byte).unwrap(), 1);
        assert_eq!(byte, [b'b']);
        assert_eq!(channel.write(b"c", deadline).unwrap(), 1);
        channel.purge(deadline).unwrap();
        assert_eq!(channel.read(&mut byte, deadline, true).unwrap(), 0);
        peer.read_exact(&mut byte).unwrap();
        assert_eq!(byte, [b'c']);
        // The available operation restored blocking mode: a later byte is still read normally.
        peer.write_all(b"d").unwrap();
        assert_eq!(channel.read(&mut byte, deadline, false).unwrap(), 1);
        assert_eq!(byte, [b'd']);
    }
}
