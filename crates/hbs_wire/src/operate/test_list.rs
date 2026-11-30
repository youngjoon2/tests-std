//! Measure each file and row once, with the same JSON writers as the final reply.
use super::*;

/// The prefix of the explorer's list that the two reply lines can carry. Each push returns
/// false on the first overflow. Keep that one item so the ordinary encoder marks the prefix.
pub struct TestListPage {
    files: Vec<TestFile>,
    channel: usize,
    mcp: usize,
}

impl TestListPage {
    pub fn new(card: u64) -> Result<Self, OperateError> {
        let empty = Outcome::Performed {
            card,
            approval: Approval::None,
            facts: raw(r#"{"files":[],"truncated":true}"#.into())?,
        };
        Ok(Self {
            files: Vec::new(),
            channel: encode_outcome(&widest_id(), &empty)?.len(),
            mcp: widest_mcp_reply(&empty)?,
        })
    }

    fn add(&mut self, json: String, comma: bool) -> Result<bool, OperateError> {
        let json = privacy::mask(json)?;
        self.channel += json.len() + usize::from(comma);
        self.mcp += json::escaped(&json).len() - 2 + usize::from(comma);
        Ok(self.channel <= crate::operate::CHANNEL_LINE_BYTES
            && self.mcp <= crate::operate::MCP_LINE_BYTES)
    }

    pub fn file(
        &mut self,
        path: Text,
        basis: Basis,
        unreadable: Option<Words>,
    ) -> Result<bool, OperateError> {
        let file = TestFile {
            path,
            basis,
            tests: match unreadable {
                Some(why) => TestFileTests::Unreadable(why),
                None => TestFileTests::Read(Vec::new()),
            },
        };
        let why = match &file.tests {
            TestFileTests::Unreadable(why) => Some(why),
            _ => None,
        };
        let json = json::object(|item| write_test_file(&file, &[], why, item))?;
        let fits = self.add(json, !self.files.is_empty())?;
        self.files.push(file);
        Ok(fits)
    }

    pub fn test(&mut self, test: TestEntry) -> Result<bool, OperateError> {
        let json = json::object(|item| write_test(&test, item))?;
        let Some(TestFile {
            tests: TestFileTests::Read(rows),
            ..
        }) = self.files.last_mut()
        else {
            return Err(unencodable("test without a readable file".into()));
        };
        let comma = !rows.is_empty();
        rows.push(test);
        self.add(json, comma)
    }

    pub fn finish(self) -> TestsFacts {
        TestsFacts { files: self.files }
    }
}
