//! The replay peer's byte grammar. Parsing never acquires a resource or reads stdin.

use hbs_testkit::peer;

#[derive(Clone, Copy)]
pub(crate) enum End {
    Exit(u8),
    Hold,
    Stall,
    Linger,
    Cut(u8),
}

pub(crate) enum Grip {
    File(String),
    Port,
}

#[derive(Default)]
pub(crate) struct Request {
    pub(crate) replies: Vec<Vec<u8>>,
    pub(crate) before_reply: Option<String>,
    pub(crate) after_reply: Option<String>,
    pub(crate) late: bool,
    pub(crate) fragment: bool,
}

/// A head `! capture <name> <open> <close>`: the bytes between `open` and the next `close` of
/// the first received line that holds `open` stand for `name` in reply lines.
pub(crate) struct Capture {
    pub(crate) name: Vec<u8>,
    pub(crate) open: Vec<u8>,
    pub(crate) close: Vec<u8>,
}

#[derive(Default)]
pub(crate) struct Script {
    pub(crate) requests: Vec<Request>,
    pub(crate) end: Option<End>,
    pub(crate) aside: Vec<Vec<u8>>,
    pub(crate) grip: Option<Grip>,
    pub(crate) captures: Vec<Capture>,
    /// A head `! ready`: journal `# ready` just before serving.
    pub(crate) ready: bool,
}

impl Script {
    pub(crate) fn parse(bytes: &[u8]) -> Result<Self, String> {
        let mut lines: Vec<_> = bytes.split(|&byte| byte == b'\n').collect();
        if bytes.last() == Some(&b'\n') {
            lines.pop();
        }
        let format = lines.first().copied().unwrap_or_default();
        if format != peer::SCRIPT_FORMAT.as_bytes()
            && !format
                .strip_prefix(peer::SCRIPT_FORMAT.as_bytes())
                .is_some_and(|rest| rest.starts_with(b" "))
        {
            return Err(format!(
                "line 1: the format line must be `{}`, alone or followed by a space and text",
                peer::SCRIPT_FORMAT
            ));
        }
        let mut script = Self::default();
        for (index, line) in lines.into_iter().enumerate().skip(1) {
            if script.end.is_some() {
                return Err(format!(
                    "line {}: nothing may follow the directive on line {index}",
                    index + 1
                ));
            }
            script
                .line(line)
                .map_err(|reason| format!("line {}: {reason}", index + 1))?;
        }
        Ok(script)
    }

    fn line(&mut self, line: &[u8]) -> Result<(), &'static str> {
        if line.starts_with(b"> ") {
            self.requests.push(Request::default());
        } else if let Some(reply) = line.strip_prefix(b"< ") {
            let request = self
                .requests
                .last_mut()
                .ok_or("a reply line before the first request line")?;
            if request.late || request.fragment {
                return Err(
                    "a reply may not follow the reply timing directive in the same request",
                );
            }
            request.replies.push(reply.to_vec());
        } else if let Some(argument) = operand(line, "! event") {
            let (phase, name) = std::str::from_utf8(argument)
                .ok()
                .and_then(|s| s.split_once(' '))
                .ok_or("event requires a phase and a test signal")?;
            let request = self.requests.last_mut().ok_or("event requires a request")?;
            let slot = match phase {
                "before" => &mut request.before_reply,
                "after" => &mut request.after_reply,
                _ => return Err("event phase must be before or after"),
            };
            if name.is_empty()
                || name.split_whitespace().count() != 1
                || slot.replace(name.into()).is_some()
            {
                return Err("expected one named signal per reply phase");
            }
        } else if line == b"! fragment" {
            let req = self
                .requests
                .last_mut()
                .ok_or("fragment requires a reply")?;
            if req.late || req.fragment || req.replies.last().is_none_or(Vec::is_empty) {
                return Err("fragment requires a nonempty final reply");
            }
            req.fragment = true;
        } else if let Some(prefix) = operand(line, peer::DIRECTIVE_ASIDE) {
            self.head()?;
            if prefix.is_empty() {
                return Err("aside takes a nonempty byte prefix");
            }
            self.aside.push(prefix.to_vec());
        } else if let Some(operands) = operand(line, peer::DIRECTIVE_CAPTURE) {
            self.head()?;
            let parts: Vec<&[u8]> = operands.split(|&byte| byte == b' ').collect();
            let [name, open, close] = parts[..] else {
                return Err("capture takes a name, opening bytes and closing bytes");
            };
            if [name, open, close].iter().any(|part| part.is_empty()) {
                return Err("capture takes a name, opening bytes and closing bytes");
            }
            if self
                .captures
                .iter()
                .any(|c| contains(&c.name, name) || contains(name, &c.name))
            {
                return Err("a capture name may not hold or be held by another capture name");
            }
            self.captures.push(Capture {
                name: name.to_vec(),
                open: open.to_vec(),
                close: close.to_vec(),
            });
        } else if let Some(name) = operand(line, peer::DIRECTIVE_GRIP_FILE) {
            self.head()?;
            let name =
                std::str::from_utf8(name).map_err(|_| "grip file takes a UTF-8 file name")?;
            if name.is_empty() || matches!(name, "." | "..") || name.contains(['\\', '/', ':']) {
                return Err(
                    "grip file takes one nonempty file name, without path separators or colon",
                );
            }
            self.set_grip(Grip::File(name.to_owned()))?;
        } else if line == peer::DIRECTIVE_GRIP_PORT.as_bytes() {
            self.head()?;
            self.set_grip(Grip::Port)?;
        } else if line == peer::DIRECTIVE_READY.as_bytes() {
            self.head()?;
            if self.ready {
                return Err("only one ready directive is allowed");
            }
            self.ready = true;
        } else if line == peer::DIRECTIVE_LATE.as_bytes() {
            let request = self
                .requests
                .last_mut()
                .ok_or("late needs a request above it")?;
            if request.fragment || request.late {
                return Err("a request may have only one late directive");
            }
            request.late = true;
        } else if let Some(code) = operand(line, "! exit") {
            self.end = Some(End::Exit(
                exit_code(code).map_err(|_| "`! exit` takes a decimal code from 0 to 255")?,
            ));
        } else if let Some(code) = operand(line, peer::DIRECTIVE_CUT) {
            let code = exit_code(code)?;
            if !self
                .requests
                .last()
                .and_then(|request| request.replies.last())
                .is_some_and(|reply| !reply.is_empty())
            {
                return Err("cut needs a request with a nonempty last reply");
            }
            self.end = Some(End::Cut(code));
        } else if line == b"! hold" {
            self.end = Some(End::Hold);
        } else if line == peer::DIRECTIVE_STALL.as_bytes() {
            self.end = Some(End::Stall);
        } else if line == peer::DIRECTIVE_LINGER.as_bytes() {
            self.end = Some(End::Linger);
        } else {
            return Err("not a `> ` or `< ` line, `! exit <code>` or `! hold`");
        }
        Ok(())
    }

    fn head(&self) -> Result<(), &'static str> {
        if self.requests.is_empty() {
            Ok(())
        } else {
            Err("a head directive follows the first request")
        }
    }

    fn set_grip(&mut self, grip: Grip) -> Result<(), &'static str> {
        if self.grip.is_some() {
            return Err("only one grip directive is allowed");
        }
        self.grip = Some(grip);
        Ok(())
    }

    pub(crate) fn end_after(&self, answered: usize) -> Option<End> {
        (answered == self.requests.len())
            .then_some(self.end)
            .flatten()
    }
}

/// Whether `bytes` holds `part` anywhere.
pub(crate) fn contains(bytes: &[u8], part: &[u8]) -> bool {
    find(bytes, part).is_some()
}

/// The first place of `part` in `bytes`.
pub(crate) fn find(bytes: &[u8], part: &[u8]) -> Option<usize> {
    if part.is_empty() || part.len() > bytes.len() {
        return None;
    }
    bytes.windows(part.len()).position(|window| window == part)
}

fn operand<'a>(line: &'a [u8], directive: &str) -> Option<&'a [u8]> {
    line.strip_prefix(directive.as_bytes())?.strip_prefix(b" ")
}

fn exit_code(text: &[u8]) -> Result<u8, &'static str> {
    const ERROR: &str = "exit and cut take a decimal code from 0 to 255";
    if text.is_empty() || !text.iter().all(u8::is_ascii_digit) {
        return Err(ERROR);
    }
    std::str::from_utf8(text)
        .map_err(|_| ERROR)?
        .parse()
        .map_err(|_| ERROR)
}

#[cfg(test)]
mod timing_directives {
    use super::Script;
    #[test]
    fn fragment_requires_one_nonempty_final_reply_and_excludes_late() {
        for body in [
            "! fragment",
            "> next\n! fragment",
            "> next\n< \n! fragment",
            "> next\n< part\n! fragment\n! fragment",
            "> next\n< part\n! fragment\n< extra",
            "> next\n< part\n! late\n! fragment",
            "> next\n< part\n! fragment\n! late",
        ] {
            assert!(
                Script::parse(format!("hbs-transcript 1\n{body}\n! hold\n").as_bytes()).is_err(),
                "{body}"
            );
        }
        assert!(
            Script::parse(b"hbs-transcript 1\n> one\n< part\n! fragment\n> two\n< ial\n! hold\n")
                .is_ok()
        );
    }
}
