//! Adapted from the repository's T099 consumer fixture. The original is cfg(test)
//! only; this specimen keeps its handwritten fake payloads and removes panicking
//! test helpers. No external code or real session is used.
use futures::future::BoxFuture;
use hbs_project::{inspection::*, knowledge::LoadedKnowledge};
use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

pub const CSV: &[u8] = b"TC#,Sequence,Command,Params,WindowTime,Description\n# fake\n\n1,1,Fake,,,first\n1,1,Fake,,,second\n2,1,Other,,,third\n";
const MIXED: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"errors\":[\"fake text\",{\"tc\":1,\"sequence\":1,\"command\":\"Fake\",\"message\":\"repeat\"},{\"line\":6,\"message\":\"missing coordinates\"},{\"tc\":2,\"sequence\":1,\"command\":\"Other\"},\"fake text\"],\"command_samples\":{\"opaque\":[null,1e-999]},\"truncated\":true}}"}],"opaque":"kept"}}"#;
const NOT_TRUNCATED: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"errors\":[],\"truncated\":false}}"}]}}"#;
const UNKNOWN: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":true,\"data\":{\"errors\":[]}}"}]}}"#;
const BUSY: &[u8] = br#"{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"{\"schema_version\":1,\"ok\":false,\"error\":{\"code\":\"busy\",\"message\":\"fake busy\"}}"}]}}"#;
pub const NAMES: [&str; 6] = [
    "가짜: 모호·정확·위치 없음·잘림",
    "가짜: 잘림 없음",
    "가짜: 잘림 미확정",
    "가짜: 결과 불명",
    "가짜: busy",
    "가짜: 오류 1만 개",
];
pub struct Backend {
    pub scenario: Arc<AtomicUsize>,
    metadata: RawJson,
}
impl InspectionBackend for Backend {
    fn availability(
        &self,
        target: InspectionTarget,
    ) -> BoxFuture<'static, Result<(), InspectionUnavailable>> {
        Box::pin(async move {
            target.capture()?;
            Ok(())
        })
    }
    fn request(
        &self,
        target: InspectionTarget,
        _: Option<Arc<LoadedKnowledge>>,
    ) -> BoxFuture<'static, Result<PendingInspection, InspectionUnavailable>> {
        let scenario = self.scenario.load(Ordering::Relaxed);
        let metadata = self.metadata.clone();
        Box::pin(async move {
            let source = target.capture()?;
            let path = source.value.path.clone();
            let sent_path = path
                .to_str()
                .ok_or_else(|| {
                    InspectionUnavailable::Source(Box::new(
                        hbs_project::run::RunError::NonUnicodePath(path.clone()),
                    ))
                })?
                .replace('\\', "/");
            let record = InspectRecord {
                path: path.clone(),
                sent_path,
                workspace: path.with_file_name(""),
                protocol_version: "fake-protocol".into(),
                tool: metadata,
            };
            let response: InspectPending = Box::pin(async move {
                if scenario == 3 {
                    return record.finish(Err(InspectionMcpError::NoResponse(
                        InspectionTransportEnd::StdoutClosed,
                    )));
                }
                let long;
                let bytes = match scenario {
                    1 => NOT_TRUNCATED,
                    2 => UNKNOWN,
                    4 => BUSY,
                    5 => {
                        long = format!(
                            r#"{{"jsonrpc":"2.0","id":7,"result":{{"content":[{{"type":"text","text":"{{\"schema_version\":1,\"ok\":true,\"data\":{{\"errors\":[{}],\"truncated\":false}}}}"}}]}}}}"#,
                            std::iter::repeat_n(r#"\"fake repeated error\""#, 10_000)
                                .collect::<Vec<_>>()
                                .join(",")
                        );
                        long.as_bytes()
                    }
                    _ => MIXED,
                };
                record
                    .finish(InspectionMessage::parse(bytes).map_err(InspectionMcpError::Transport))
            });
            Ok(PendingInspection {
                source,
                support: InspectionLocatorSupport::KnowledgeAbsent,
                response,
            })
        })
    }
}
pub fn prepare() -> Result<(PathBuf, Backend), Box<dyn std::error::Error>> {
    let executable = std::env::current_exe()?;
    let parent = executable
        .parent()
        .ok_or("specimen executable has no parent")?;
    let mut serial = 0u64;
    let root = loop {
        let path = parent.join(format!("fake-problems-{}-{serial}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => break path,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => serial += 1,
            Err(error) => return Err(error.into()),
        }
    };
    let mut source = CSV.to_vec();
    source.extend_from_slice(
        b"3,1,FakeWait,waitTime=0,0,fake invalid wait\n3,2,FakeWait,waitTime=5,0,fake valid wait\n",
    );
    fs::write(root.join("fake.csv"), source)?;
    let InspectOutcome::Inspection(report) = Inspection::decode(&InspectionMessage::parse(MIXED)?)
    else {
        return Err("fake fixture is not an inspection".into());
    };
    let metadata = report
        .command_samples
        .ok_or("fake fixture has no metadata")?;
    Ok((
        root,
        Backend {
            scenario: Arc::new(AtomicUsize::new(0)),
            metadata,
        },
    ))
}

#[cfg(test)]
#[allow(dead_code)] // The shared fixture also covers unrelated authoring/transport cases.
#[path = "../../../hbs_project/fixtures/inspection.rs"]
mod fixture;

#[test]
fn specimen_payloads_remain_the_t099_handwritten_fixture() {
    assert_eq!(CSV, fixture::CSV);
    assert_eq!(MIXED, fixture::MIXED);
    assert_eq!(NOT_TRUNCATED, fixture::NOT_TRUNCATED);
    assert_eq!(UNKNOWN, fixture::UNKNOWN_TRUNCATION);
    assert_eq!(BUSY, fixture::BUSY);
}
