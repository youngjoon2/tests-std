//! Fix the order in which the two independent pipe readers deliver their data.
//! Eight normal frames and nine diagnostic records are the eight-channel relay EOF case.
use super::*;
use futures::{StreamExt, executor::block_on};
use std::io;

struct DiagnosticLines(VecDeque<Vec<u8>>);
impl Read for DiagnosticLines {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let Some(line) = self.0.pop_front() else {
            return Ok(0);
        };
        assert!(line.len() <= out.len());
        out[..line.len()].copy_from_slice(&line);
        Ok(line.len())
    }
}

#[test]
fn delayed_eof_consumer_keeps_all_eight_frames_and_nine_diagnostic_lines_in_both_pipe_orders() {
    let mut lines: Vec<Vec<u8>> = (1..=8)
        .map(|index| format!("fixture channel {index} commanded\n").into_bytes())
        .collect();
    lines.push(b"fixture end\n".to_vec());
    let frames: Vec<_> = (1..=8)
        .map(|index| format!(r#"{{"jsonrpc":"2.0","method":"fixture.frame","params":[{index}]}}"#))
        .collect();
    for capture in [false, true] {
        for diagnostics_first in [false, true] {
            let (send, mut receive) = queue::channel(0);
            let core = Core::new(
                send,
                Weak::new(),
                Some(DevicePolicy {
                    classify: |_| Intake::Normal,
                    reserve: 0,
                }),
            );
            let (sender, bytes) = oneshot::channel();
            let mut pipe = Some((
                DiagnosticLines(lines.clone().into()),
                capture.then_some(sender),
            ));
            for diagnostic in [diagnostics_first, !diagnostics_first] {
                if diagnostic {
                    let (read, destination) = pipe.take().expect("one stderr reader");
                    drain_stderr(&core, read, destination);
                } else {
                    for frame in &frames {
                        if !core.dispatch(Message::parse(frame.as_bytes()).unwrap()) {
                            break;
                        }
                    }
                }
            }
            core.end(EndReason::StdoutClosed);
            core.finish();
            let mut seen = Vec::new();
            let mut diagnostics = Vec::new();
            let mut dropped = 0;
            let mut terminal = None;
            while let Some(event) = block_on(receive.next()) {
                match event {
                    Event::Message(message) => seen.push(message.raw().to_owned()),
                    Event::Stderr(raw) => diagnostics.extend(raw),
                    Event::StderrDropped(loss) => {
                        assert!(!loss.overflowed);
                        dropped += loss.bytes;
                    }
                    Event::Ended(why) => terminal = Some(why),
                    Event::Fault(error) if error.kind == ErrorKind::QueueFull => {
                        terminal = Some(EndReason::Fault(error))
                    }
                    event => panic!("unexpected evidence {event:?}"),
                }
            }
            if capture {
                assert_eq!(seen, frames);
                assert_eq!(terminal, Some(EndReason::StdoutClosed));
                assert_eq!(block_on(bytes).unwrap().unwrap(), lines.concat());
                assert_eq!((diagnostics, dropped), (Vec::new(), 0));
            } else if diagnostics_first {
                assert_eq!(diagnostics, lines.concat());
                assert_eq!(seen, &frames[..7]);
                assert_eq!(dropped, 0);
                assert!(
                    matches!(terminal,Some(EndReason::Fault(ref error)) if error.kind==ErrorKind::QueueFull && error.excerpt==frames[7].as_bytes())
                );
            } else {
                assert_eq!(seen, frames);
                assert_eq!(terminal, Some(EndReason::StdoutClosed));
                assert_eq!(diagnostics, lines[..7].concat());
                assert_eq!(dropped, lines[7..].concat().len() as u64);
            }
        }
    }
}
