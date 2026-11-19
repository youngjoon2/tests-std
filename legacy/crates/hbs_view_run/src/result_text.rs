//! Small stage projections and borrowed, virtual RESULT rows. No file access.
use gpui::SharedString;
use hbs_doc::{IndexedRowLookup, RowId};
use hbs_project::{
    results::{PartText, ResultFileState, RunResult, TextStage},
    rowlink::{ResultLinks, RowLink},
    selection::SelectionTarget,
};
use std::{ops::Range, sync::Arc};

pub const STAGES: [&str; 5] = ["Job", "Summary", "Result", "Timing", "Evidence"];

#[derive(Clone, Default)]
pub struct Fact {
    pub name: SharedString,
    pub value: SharedString,
}
impl Fact {
    pub fn new(name: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
        }
    }
}

pub struct Prepared {
    pub result: Arc<RunResult>,
    pub before: Vec<Fact>,
    pub after: Vec<Fact>,
    pub parts: Range<usize>,
    pub stages: [usize; 5],
}
impl Prepared {
    pub fn new(result: Arc<RunResult>) -> Self {
        let mut before = Vec::new();
        let mut after = Vec::new();
        let mut stages = [0; 5];
        let part_count = result
            .text
            .result
            .as_ref()
            .and_then(|s| s.file.as_ref())
            .map_or(0, |f| f.parts.len());
        for (index, stage) in result.text.stages().into_iter().enumerate() {
            let rows = if index <= 2 { &mut before } else { &mut after };
            stages[index] = rows.len();
            rows.push(Fact::new(STAGES[index], ""));
            match stage {
                TextStage::Job(j) => {
                    rows.extend([
                        Fact::new("job", j.class_text),
                        Fact::new("status", &j.status),
                        Fact::new("terminal", j.terminal_observed),
                        Fact::new("exit code 원문", &j.exit_code),
                        Fact::new("error 원문", &j.error),
                        Fact::new("관찰", &j.observation),
                        Fact::new("취소", &j.cancel),
                        Fact::new("취소 arguments 원문", &j.cancel_evidence.arguments),
                        Fact::new("취소 response 원문", &j.cancel_evidence.response),
                        Fact::new("취소 detail 원문", &j.cancel_evidence.detail),
                    ]);
                    for (name, evidence) in [
                        ("시작 응답 원문", &result.run.start_evidence),
                        ("job 응답 원문", &result.run.query_evidence),
                    ] {
                        rows.push(Fact::new(
                            name,
                            evidence.response.as_deref().unwrap_or("제공 안 됨"),
                        ));
                    }
                }
                TextStage::Summary(s) => {
                    rows.extend([
                        Fact::new("요약", &s.status),
                        Fact::new("run.passed", s.passed),
                        Fact::new("실행 TC 수", &s.executed_tc_count),
                        Fact::new(s.command_results_notice, &s.command_results),
                        Fact::new("reporting_complete", s.reporting_complete),
                        Fact::new("warnings 수", &s.warnings_count),
                        Fact::new("run 원문", &s.run_raw),
                        Fact::new("data 원문", &s.data),
                        Fact::new("arguments 원문", &s.evidence.arguments),
                        Fact::new("response 원문", &s.evidence.response),
                        Fact::new("detail 원문", &s.evidence.detail),
                    ]);
                    if let Some(value) = &s.disagreement {
                        rows.push(Fact::new("어긋남", value));
                    }
                    rows.extend(s.warnings.iter().map(|s| Fact::new("warning 원문", s)));
                    rows.extend(s.test_cases.iter().map(|s| Fact::new("test_case 원문", s)));
                    rows.push(Fact::new("SUMMARY files", s.files_notice));
                    for file in s.files.iter() {
                        rows.push(Fact::new(&file.name, file.existence));
                        rows.push(Fact::new("파일 원문", &file.raw));
                    }
                }
                TextStage::Result(selected) => {
                    rows.push(Fact::new("파일 상태", &result.text.result_status));
                    if let Some(selected) = selected {
                        rows.push(Fact::new("고른 경로", &selected.path));
                        rows.push(Fact::new("연관", selected.association_notice));
                        if let Some(file) = &selected.file {
                            rows.extend([
                                Fact::new("인코딩", file.encoding),
                                Fact::new("연결 경로", &file.route),
                                Fact::new("연결 한계", file.route_limitation),
                                Fact::new("해시", &file.hash),
                                Fact::new("로컬 해시", &file.local_hash),
                                Fact::new("요청 당시 문서", file.current),
                            ]);
                            rows.extend(file.limitations.iter().map(|s| Fact::new("한계", *s)));
                            rows.extend(
                                file.shape_errors.iter().map(|s| Fact::new("형태 오류", s)),
                            );
                            for contract in file.contracts.iter().chain(&file.link_contracts) {
                                rows.push(Fact::new(&contract.id, contract.status));
                            }
                        }
                    }
                }
                TextStage::Timing(t) => rows.extend([
                    Fact::new("실측", t.notice),
                    Fact::new("TIMING", &t.unavailable),
                ]),
                TextStage::Evidence(e) => {
                    rows.push(Fact::new("SUMMARY files", e.files_notice));
                    for file in e.files.iter() {
                        rows.push(Fact::new(&file.name, file.existence));
                        rows.push(Fact::new("파일 원문", &file.raw));
                    }
                    for (name, text) in ["TRACE", "snapshots", "BLF"]
                        .into_iter()
                        .zip(&e.unavailable)
                    {
                        rows.push(Fact::new(name, text));
                    }
                }
            }
        }
        let parts = before.len()..before.len() + part_count;
        stages[3] += parts.end;
        stages[4] += parts.end;
        Self {
            result,
            before,
            after,
            parts,
            stages,
        }
    }
    pub fn count(&self) -> usize {
        self.parts.end + self.after.len()
    }
    pub fn part(&self, index: usize) -> Option<&PartText> {
        self.result
            .text
            .result
            .as_ref()?
            .file
            .as_ref()?
            .parts
            .get(index)
    }
    pub fn links(&self) -> Option<&Arc<ResultLinks>> {
        match &self.result.selected.as_ref()?.state {
            ResultFileState::Read(links) => Some(links),
            _ => None,
        }
    }
    pub fn link(&self, index: usize) -> Option<&RowLink> {
        self.links()?.links.get(index)?.as_ref()
    }
    pub fn fact(&self, index: usize) -> Fact {
        if index < self.parts.start {
            return self.before[index].clone();
        }
        if index >= self.parts.end {
            return self.after[index - self.parts.end].clone();
        }
        let part = index - self.parts.start;
        match self.part(part) {
            Some(PartText::Line(line)) => Fact::new(
                link_name(self.link(part)).unwrap_or(line.kind_text),
                &line.raw,
            ),
            Some(PartText::Bom { description, .. }) => Fact::new("BOM", *description),
            Some(PartText::Undecoded { description, .. }) => Fact::new("바이트", description),
            None => Fact::default(),
        }
    }
    pub fn details(&self, index: usize) -> Vec<Fact> {
        let Some(part) = self.part(index) else {
            return vec![];
        };
        match part {
            PartText::Line(line) => {
                let mut rows = vec![
                    Fact::new("RESULT 물리 줄", line.number.to_string()),
                    Fact::new("종류", line.kind_text),
                    Fact::new("원문", &line.raw),
                    Fact::new("행 찾기", link_name(self.link(index)).unwrap_or(&line.link)),
                    Fact::new("SourceLine 원문", &line.source_line),
                ];
                // The four lookup labels use UX vocabulary. P4/uncertainty and
                // non-links retain the model's complete explanation.
                if !matches!(self.link(index), Some(RowLink::Lookup(Ok(_)))) {
                    rows.push(Fact::new("연결 설명", &line.link));
                }
                rows.extend(line.problems.iter().map(|s| Fact::new("문제", s)));
                for (i, cell) in line.cells.iter().enumerate() {
                    rows.push(Fact::new(
                        format!("칸 {} · {}", i + 1, cell.interpretation),
                        &cell.raw,
                    ));
                }
                rows
            }
            PartText::Bom { span, description } => vec![
                Fact::new("BOM", *description),
                Fact::new("바이트 범위", format!("{}..{}", span.start, span.end)),
            ],
            PartText::Undecoded { span, description } => vec![
                Fact::new("바이트", description),
                Fact::new("바이트 범위", format!("{}..{}", span.start, span.end)),
            ],
        }
    }
}

pub fn link_name(link: Option<&RowLink>) -> Option<&'static str> {
    Some(match link? {
        RowLink::Lookup(Ok(IndexedRowLookup::Exact { .. })) => "정확",
        RowLink::Lookup(Ok(IndexedRowLookup::Ambiguous { .. })) => "모호(후보 목록)",
        RowLink::Lookup(Ok(IndexedRowLookup::SlotOnly { .. })) => "슬롯까지",
        RowLink::Lookup(Ok(IndexedRowLookup::NotFound)) => "없음",
        RowLink::Lookup(Err(_)) => "불완전(부분 관찰은 이동하지 않음)",
        RowLink::SourceLine { .. } => "정확(P4 줄 번호)",
        RowLink::Unlinked(_) => return None,
    })
}

#[derive(Clone, Default)]
pub enum Rows {
    #[default]
    None,
    One(RowId),
    Many {
        ids: Arc<[RowId]>,
        ambiguous: bool,
        target: Option<SelectionTarget>,
    },
}
impl Rows {
    pub fn new(link: Option<&RowLink>) -> Self {
        match link {
            Some(
                RowLink::Lookup(Ok(IndexedRowLookup::Exact { row, .. }))
                | RowLink::SourceLine { row, .. },
            ) => Self::One(*row),
            Some(RowLink::Lookup(Ok(IndexedRowLookup::Ambiguous { candidates, .. }))) => {
                Self::Many {
                    ids: candidates.clone(),
                    ambiguous: true,
                    target: None,
                }
            }
            Some(RowLink::Lookup(Ok(IndexedRowLookup::SlotOnly { slot, rows }))) => Self::Many {
                ids: rows.clone(),
                ambiguous: false,
                target: Some(SelectionTarget::Slot(*slot)),
            },
            _ => Self::None,
        }
    }
    pub fn len(&self) -> usize {
        match self {
            Self::None => 0,
            Self::One(_) => 1,
            Self::Many { ids, .. } => ids.len(),
        }
    }
    pub fn row(&self, index: usize) -> Option<RowId> {
        match self {
            Self::One(id) if index == 0 => Some(*id),
            Self::Many { ids, .. } => ids.get(index).copied(),
            _ => None,
        }
    }
}
