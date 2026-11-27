//! Contract 59 (6.1, 6.2): the conversation opened with the operation server. The agent is the
//! replay peer; its journal is what it received.
use super::{LIMITS, peer};
use futures::executor::block_on;
use hbs_agent::{
    WorkspaceErrorKind,
    acp::{Launch, LaunchConfirmation},
    conversation::{ControlFailure, Conversation, Open, OpenControl, OpenFailure, Step},
};
use hbs_testkit::{Role, supervise};
use hbs_wire::knowledge::Snapshot;
use std::{
    fs,
    path::{Path, PathBuf},
};

const SCRIPT: &str = include_str!("../data/operate-session.script");
const TICKET: &[u8] = include_bytes!("../../../../fixtures/s10/control/ticket.json");

/// A conversation folder of the session layout (`SessionPlaces`): `edits`, `knowledge`,
/// `control`, and the replay peer copied as the agent and as the two servers.
struct Folder {
    edits: PathBuf,
    snapshot: PathBuf,
    ticket: PathBuf,
    agent: PathBuf,
    knowledge: PathBuf,
    operate: PathBuf,
}

fn folder(home: &Path) -> Folder {
    let peer_source = std::env::current_exe()
        .unwrap()
        .parent()
        .and_then(Path::parent)
        .unwrap()
        .join("hbs-peer.exe");
    for name in ["edits", "knowledge", "control"] {
        fs::create_dir(home.join(name)).unwrap();
    }
    let folder = Folder {
        edits: home.join("edits"),
        snapshot: home.join("knowledge").join("snapshot.json"),
        ticket: home.join("control").join("ticket.json"),
        agent: home.join("example-agent.exe"),
        knowledge: home.join("hbs_knowledge_mcp.exe"),
        operate: home.join("hbs_control_mcp.exe"),
    };
    for exe in [&folder.agent, &folder.knowledge, &folder.operate] {
        fs::copy(&peer_source, exe).unwrap();
    }
    folder
}

fn open(folder: &Folder) -> Open {
    Open {
        launch: Launch {
            executable: folder.agent.clone(),
            args: vec![],
            workspace: folder.edits.clone(),
            environment: vec![],
            confirmation: Some(LaunchConfirmation::UserConfirmedMcpInheritance),
        },
        knowledge_executable: folder.knowledge.clone(),
        snapshot_path: folder.snapshot.clone(),
        snapshot: Snapshot::decode(include_bytes!(
            "../../../../fixtures/s6/knowledge/snapshot-v2.json"
        ))
        .unwrap(),
        meta: None,
    }
}

fn control(folder: &Folder) -> OpenControl {
    OpenControl {
        executable: folder.operate.clone(),
        ticket_path: folder.ticket.clone(),
        ticket: TICKET.to_vec(),
    }
}

/// AC 1: `session/new` names the knowledge server and then `hbstudio-operate` with its
/// executable, `["--ticket", <ticket path>]` and an empty `env` (the peer's journal); the ticket
/// is the file `control\ticket.json` of the conversation folder with the bytes given while the
/// conversation lasts, and the close that reaped the agent removed it with the copies and the
/// snapshot. Catches a missing or reordered second server, another argument or name, a ticket
/// written elsewhere or with other bytes, and a ticket left after a reaped close.
#[test]
fn the_operation_server_follows_the_knowledge_server_and_its_ticket_goes_with_the_close() {
    if supervise(
        "session::control::the_operation_server_follows_the_knowledge_server_and_its_ticket_goes_with_the_close",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let home = std::env::current_dir().unwrap();
    let folder = folder(&home);
    let text = |s: &Path| serde_json::to_string(s.to_str().unwrap()).unwrap();
    let script = SCRIPT
        .replace("%EDIT_DIR%", &text(&folder.edits))
        .replace("%SERVER%", &text(&folder.knowledge))
        .replace("%SNAPSHOT%", &text(&folder.snapshot))
        .replace("%OPERATE%", &text(&folder.operate))
        .replace("%TICKET%", &text(&folder.ticket));
    fs::write(peer::script_path(&folder.agent), &script).unwrap();
    block_on(async {
        let opening = Conversation::open_with_control(open(&folder), control(&folder))
            .await
            .unwrap();
        let conversation = opening.completion.await.unwrap();
        assert_eq!(conversation.session.id, "example");
        assert_eq!(fs::read(&folder.ticket).unwrap(), TICKET);
        let close = conversation.close().await;
        assert!(matches!(close.process, Step::Finished(Ok(_))));
        assert!(matches!(close.workspace, Step::Finished(Ok(()))));
        assert!(matches!(close.snapshot, Step::Finished(Ok(()))));
        assert!(
            matches!(close.ticket, Step::Finished(Ok(()))),
            "{:?}",
            close.ticket
        );
        assert_eq!(close.ticket_path.as_deref(), Some(folder.ticket.as_path()));
    });
    assert!(!folder.ticket.exists());
    assert!(!folder.snapshot.exists());
    assert!(!folder.edits.exists());
    let journal = fs::read_to_string(peer::journal_path(&folder.agent)).unwrap();
    let observed: Vec<serde_json::Value> = journal
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let expected: Vec<serde_json::Value> = script
        .lines()
        .filter_map(|l| l.strip_prefix("> "))
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(observed, expected);
    // The hand script names the operation server by this crate's name for it.
    assert!(SCRIPT.contains(&format!("\"{}\"", hbs_agent::OPERATE_SERVER_NAME)));
}

/// What an opening that failed before the agent started leaves: no journal (the agent never
/// ran), no copy marker, no snapshot, and the ticket as `ticket` says.
fn nothing_started(folder: &Folder) {
    assert!(!peer::journal_path(&folder.agent).exists());
    assert_eq!(fs::read_dir(&folder.edits).unwrap().count(), 0);
    assert!(!folder.snapshot.exists());
}

/// AC 2: an operation server that is no file, not an `.exe` or not an absolute path is
/// `ControlFailure::Executable`; a ticket that cannot be written (its folder is missing, it is
/// not beside the copies, a file is already there) is `ControlFailure::Ticket`, and a file that
/// was there keeps its bytes. In none of them the agent starts, the copies are prepared or the
/// snapshot is written. Catches an opening that starts the agent without the server, a check
/// that takes any path, and a ticket that overwrites.
#[test]
fn a_missing_server_or_an_unwritable_ticket_starts_no_agent() {
    let home = hbs_testkit::scratch_dir("agent-control");
    let folder = folder(&home);
    fs::write(peer::script_path(&folder.agent), "hbs-transcript 1\n").unwrap();
    let not_exe = home.join("hbs_control_mcp.txt");
    fs::write(&not_exe, b"not a program").unwrap();
    for (executable, kind) in [
        (home.join("absent.exe"), None),
        (not_exe.clone(), Some(WorkspaceErrorKind::InvalidRoot)),
        (
            PathBuf::from("hbs_control_mcp.exe"),
            Some(WorkspaceErrorKind::InvalidRoot),
        ),
    ] {
        let failed = block_on(Conversation::open_with_control(
            open(&folder),
            OpenControl {
                executable: executable.clone(),
                ..control(&folder)
            },
        ))
        .err()
        .unwrap();
        let OpenFailure::Control(ControlFailure::Executable(error)) = &failed.cause else {
            panic!("{:?}", failed.cause);
        };
        assert_eq!(error.path, executable);
        match kind {
            Some(kind) => assert_eq!(error.kind, kind),
            None => assert!(matches!(error.kind, WorkspaceErrorKind::Io(_))),
        }
        assert!(matches!(failed.cleanup.ticket, Step::NotNeeded));
        nothing_started(&folder);
        assert!(!folder.ticket.exists());
    }
    let elsewhere = folder.edits.join("ticket.json");
    let missing = home.join("absent").join("ticket.json");
    for (ticket_path, refused) in [
        (missing.clone(), false),
        (elsewhere.clone(), true),
        (folder.snapshot.clone(), true),
        (home.join("ticket.json"), true),
    ] {
        let failed = block_on(Conversation::open_with_control(
            open(&folder),
            OpenControl {
                ticket_path: ticket_path.clone(),
                ..control(&folder)
            },
        ))
        .err()
        .unwrap();
        let OpenFailure::Control(ControlFailure::Ticket(error)) = &failed.cause else {
            panic!("{:?}", failed.cause);
        };
        // The missing folder is named by the path that failed: the ticket's or its folder.
        assert!(ticket_path.starts_with(&error.path), "{error:?}");
        assert_eq!(
            error.kind == WorkspaceErrorKind::InvalidRoot,
            refused,
            "{error:?}"
        );
        nothing_started(&folder);
        assert!(!ticket_path.exists());
    }
    fs::write(&folder.ticket, b"another program's file").unwrap();
    let failed = block_on(Conversation::open_with_control(
        open(&folder),
        control(&folder),
    ))
    .err()
    .unwrap();
    assert!(
        matches!(
            &failed.cause,
            OpenFailure::Control(ControlFailure::Ticket(error)) if error.path == folder.ticket
        ),
        "{:?}",
        failed.cause
    );
    assert!(matches!(failed.cleanup.ticket, Step::NotNeeded));
    nothing_started(&folder);
    assert_eq!(fs::read(&folder.ticket).unwrap(), b"another program's file");
    fs::remove_dir_all(home).unwrap();
}
