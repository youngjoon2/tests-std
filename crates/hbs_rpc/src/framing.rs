use crate::{Error, ErrorKind};
use std::io::BufRead;

/// At most limit + one CR byte is retained. No read_until/read_line allocation
/// proportional to an untrusted line. CRLF and LF delimit the same payload.
/// `stream` names the pipe in errors ("stdout" of a child, "stdin" served).
pub(crate) fn line(
    read: &mut impl BufRead,
    limit: usize,
    stream: &str,
) -> Result<Option<Vec<u8>>, Error> {
    let mut bytes = Vec::new();
    loop {
        let chunk = read
            .fill_buf()
            .map_err(|e| Error::new(ErrorKind::Read, stream, e).bytes(&bytes))?;
        if chunk.is_empty() {
            return if bytes.is_empty() {
                Ok(None)
            } else {
                Err(Error::new(ErrorKind::UnterminatedLine, stream, "EOF before LF").bytes(&bytes))
            };
        }
        let newline = chunk.iter().position(|b| *b == b'\n');
        let count = newline.unwrap_or(chunk.len());
        let keep = count.min(limit + 1 - bytes.len());
        bytes.extend_from_slice(&chunk[..keep]);
        if count > keep || (bytes.len() > limit && bytes.last() != Some(&b'\r')) {
            return Err(Error::new(
                ErrorKind::LineLimit,
                stream,
                format!("line exceeds {limit} bytes"),
            )
            .bytes(&bytes));
        }
        read.consume(count + usize::from(newline.is_some()));
        if newline.is_some() {
            if bytes.last() == Some(&b'\r') {
                bytes.pop();
            }
            return Ok(Some(bytes));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_frames_and_endings() {
        // T014 AC12, ST-3: exercise the same reader with a tiny private limit.
        let mut read = std::io::BufReader::with_capacity(3, &b"1234\r\n1234\n12345\n"[..]);
        assert_eq!(
            line(&mut read, 4, "stdout").ok().flatten(),
            Some(b"1234".to_vec())
        );
        assert_eq!(
            line(&mut read, 4, "stdout").ok().flatten(),
            Some(b"1234".to_vec())
        );
        assert_eq!(
            line(&mut read, 4, "stdout").err().map(|e| e.kind),
            Some(ErrorKind::LineLimit)
        );
        assert_eq!(
            line(&mut &b"abc"[..], 4, "stdout").err().map(|e| e.kind),
            Some(ErrorKind::UnterminatedLine)
        );
    }
}
