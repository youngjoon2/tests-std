//! The app's end of the channel (`host::Channel`) against a guest the test plays on the pipe
//! (contract 59, 6.2 to 6.4, the references whose side holds A for the first message:
//! `ticket-refused`, `protocol-unsupported`, `hello-required`). The guest writes the references'
//! `p>` lines (the hand ticket's secret replaced by the channel's) and reads the channel's
//! `p<` lines as bytes.

use crate::support::{LIMITS, Peer, block_on, long_result, ready_now, try_make_pipe};
use hbs_control_mcp::host::{Channel, ChannelEnd, ChannelError, ChannelEvent};
use hbs_testkit::{Role, supervise};
use hbs_wire::operate::{
    ChannelFault, ChannelReply, METHOD_WITHDRAW, Operation, Outcome, RequestId, Ticket,
    decode_reply_line,
};
use std::ffi::c_void;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows::Win32::Foundation::{
    ERROR_PIPE_BUSY, ERROR_PIPE_LISTENING, HANDLE, HLOCAL, LocalFree,
};
use windows::Win32::Security::Authorization::{GetSecurityInfo, SE_KERNEL_OBJECT};
use windows::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL, ACL_SIZE_INFORMATION, AclSizeInformation, DACL_SECURITY_INFORMATION,
    EqualSid, GetAce, GetAclInformation, GetTokenInformation, PSECURITY_DESCRIPTOR, PSID,
    TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows::Win32::System::Pipes::{
    GetNamedPipeInfo, NAMED_PIPE_MODE, PIPE_REJECT_REMOTE_CLIENTS,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

const LOOK: &str = include_str!("../../../../fixtures/s10/control/look.operate");
const WITHDRAWN: &str = include_str!("../../../../fixtures/s10/control/withdrawn.operate");
const TICKET_REFUSED: &str =
    include_str!("../../../../fixtures/s10/control/ticket-refused.operate");
const PROTOCOL_UNSUPPORTED: &str =
    include_str!("../../../../fixtures/s10/control/protocol-unsupported.operate");
const HELLO_REQUIRED: &str =
    include_str!("../../../../fixtures/s10/control/hello-required.operate");
const TICKET: &[u8] = include_bytes!("../../../../fixtures/s10/control/ticket.json");

/// The reference's lines of one head (`p> `, `p< `), in order.
fn lines<'a>(text: &'a str, head: &str) -> Vec<&'a str> {
    text.split_terminator('\n')
        .filter_map(|line| line.strip_prefix(head))
        .collect()
}

/// A guest line of a reference, the hand ticket's secret replaced by the channel's.
fn with_secret(line: &str, ticket: &Ticket) -> String {
    let hand = Ticket::decode(TICKET).unwrap_or_else(|error| panic!("{error}"));
    line.replace(&hand.secret, &ticket.secret)
}

fn open() -> (Channel, Ticket) {
    Channel::open().unwrap_or_else(|error| panic!("{error}"))
}

fn guest(ticket: &Ticket) -> Peer {
    Peer::guest(&ticket.pipe).unwrap_or_else(|error| panic!("{}: {error}", ticket.pipe))
}

fn next(channel: &mut Channel) -> Result<ChannelEvent, ChannelError> {
    block_on(channel.next_event())
}

#[track_caller]
fn assert_read(peer: &mut Peer, expected: &str) {
    let got = peer
        .read_line()
        .unwrap_or_else(|| panic!("the pipe ended before {expected}"));
    assert_eq!(String::from_utf8_lossy(&got), expected);
}

/// A greeted guest reaches the app (6.3, 6.4): the channel answers the greeting with the
/// reference's bytes and gives `Connected` with the guest's version, a request as its typed
/// operation, the app's reply as the reference's bytes, a withdrawal, and `Closed` when the guest
/// closes; after that the events and the replies say `Ended(Closed)`. Catches a channel that
/// answers the greeting in another form, reorders or drops events, writes a reply other than
/// the codec's line, or goes on after the guest has gone.
#[test]
fn a_greeted_guest_reaches_the_app_and_reads_its_answers() {
    if supervise(
        "host::a_greeted_guest_reaches_the_app_and_reads_its_answers",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let (mut channel, ticket) = open();
    let mut peer = guest(&ticket);
    let sent = lines(LOOK, "p> ");
    let answered = lines(LOOK, "p< ");
    peer.write_line(with_secret(sent[0], &ticket).as_bytes());
    assert_read(&mut peer, answered[0]);
    assert_eq!(
        next(&mut channel),
        Ok(ChannelEvent::Connected {
            server_version: "*".to_owned()
        })
    );
    peer.write_line(sent[1].as_bytes());
    let op2 = RequestId("op:2".to_owned());
    assert_eq!(
        next(&mut channel),
        Ok(ChannelEvent::Request {
            id: op2.clone(),
            operation: Operation::GetState
        })
    );
    let Ok(ChannelReply::Answered { id, outcome }) = decode_reply_line(answered[1].as_bytes())
    else {
        panic!("look: the answer is not an answer");
    };
    channel
        .reply(&id, &outcome)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_read(&mut peer, answered[1]);
    let withdraw = lines(WITHDRAWN, "p> ")
        .into_iter()
        .find(|line| line.contains(METHOD_WITHDRAW))
        .unwrap_or_else(|| panic!("withdrawn: no withdrawal"));
    peer.write_line(withdraw.as_bytes());
    assert_eq!(
        next(&mut channel),
        Ok(ChannelEvent::Withdrawn { id: op2.clone() })
    );
    drop(peer);
    assert_eq!(
        next(&mut channel),
        Ok(ChannelEvent::Ended(ChannelEnd::Closed))
    );
    assert_eq!(
        next(&mut channel),
        Err(ChannelError::Ended(ChannelEnd::Closed))
    );
    assert_eq!(
        channel.reply(&op2, &outcome),
        Err(ChannelError::Ended(ChannelEnd::Closed))
    );
    channel.close().unwrap_or_else(|error| panic!("{error}"));
}

/// Plays a reference whose first message the channel refuses: the guest reads the reference's
/// error line, then the end of the pipe; the channel ends with `end`; and the pipe is not
/// offered again (a new guest does not connect).
fn refused(reference: &str, end: ChannelEnd) {
    let (mut channel, ticket) = open();
    let mut peer = guest(&ticket);
    let sent = lines(reference, "p> ");
    let answered = lines(reference, "p< ");
    peer.write_line(with_secret(sent[0], &ticket).as_bytes());
    assert_read(&mut peer, answered[0]);
    assert_eq!(
        peer.read_line(),
        None,
        "the pipe stays open after the refusal"
    );
    assert_eq!(next(&mut channel), Ok(ChannelEvent::Ended(end.clone())));
    assert_eq!(next(&mut channel), Err(ChannelError::Ended(end)));
    assert!(
        Peer::guest(&ticket.pipe).is_err(),
        "a new guest connected after the refusal"
    );
    channel.close().unwrap_or_else(|error| panic!("{error}"));
}

/// A greeting whose secret is not the ticket's gets -32030 and the pipe is closed
/// (`ticket-refused.operate`). Catches a channel that takes any secret, answers in another
/// form, or keeps the pipe for another try.
#[test]
fn a_wrong_secret_is_refused_and_the_pipe_closed() {
    if supervise(
        "host::a_wrong_secret_is_refused_and_the_pipe_closed",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    refused(TICKET_REFUSED, ChannelEnd::TicketRefused);
}

/// A request before the greeting gets -32032 with its id and the pipe is closed
/// (`hello-required.operate`). Catches a channel that passes a request on before the greeting.
#[test]
fn a_request_before_the_greeting_is_refused() {
    if supervise("host::a_request_before_the_greeting_is_refused", LIMITS) == Role::Supervisor {
        return;
    }
    refused(
        HELLO_REQUIRED,
        ChannelEnd::Protocol(ChannelFault::HelloRequired.message().to_owned()),
    );
}

/// A greeting with the right secret and protocol 2 gets -32031 with the protocols this app
/// speaks and the pipe is closed (`protocol-unsupported.operate`). Catches a channel that
/// checks the protocol before the secret's refusal would apply, or takes another protocol.
#[test]
fn another_protocol_is_refused_with_the_protocols_spoken() {
    if supervise(
        "host::another_protocol_is_refused_with_the_protocols_spoken",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    refused(
        PROTOCOL_UNSUPPORTED,
        ChannelEnd::Protocol(ChannelFault::protocol_unsupported().message().to_owned()),
    );
}

/// A first line the codec does not read is not a greeting: -32032 without an id, and the pipe
/// is closed. Catches a channel that waits for a readable line or answers with an id it made up.
#[test]
fn an_unreadable_first_line_is_not_a_greeting() {
    if supervise("host::an_unreadable_first_line_is_not_a_greeting", LIMITS) == Role::Supervisor {
        return;
    }
    let (mut channel, ticket) = open();
    let mut peer = guest(&ticket);
    peer.write_line(b"not json");
    let refusal = lines(HELLO_REQUIRED, "p< ")[0].replace("\"op:1\"", "null");
    assert_read(&mut peer, &refusal);
    assert_eq!(peer.read_line(), None);
    assert_eq!(
        next(&mut channel),
        Ok(ChannelEvent::Ended(ChannelEnd::Protocol(
            ChannelFault::HelloRequired.message().to_owned()
        )))
    );
    channel.close().unwrap_or_else(|error| panic!("{error}"));
}

/// After the greeting a line that is not one of the contract's messages ends the channel with
/// that line's excerpt and closes the pipe (6.4; the skeleton's `ChannelEnd::Protocol`).
/// Catches a channel that drops such a line and goes on, or answers it with an error the
/// contract does not write.
#[test]
fn a_line_outside_the_contract_after_the_greeting_ends_the_channel() {
    if supervise(
        "host::a_line_outside_the_contract_after_the_greeting_ends_the_channel",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    // A second greeting, and a line that is no JSON.
    for stray in [lines(LOOK, "p> ")[0].to_owned(), "not json".to_owned()] {
        let (mut channel, ticket) = open();
        let mut peer = guest(&ticket);
        peer.write_line(with_secret(lines(LOOK, "p> ")[0], &ticket).as_bytes());
        assert_read(&mut peer, lines(LOOK, "p< ")[0]);
        assert!(matches!(
            next(&mut channel),
            Ok(ChannelEvent::Connected { .. })
        ));
        peer.write_line(stray.as_bytes());
        assert_eq!(peer.read_line(), None, "the pipe stays open after {stray}");
        assert_eq!(
            next(&mut channel),
            Ok(ChannelEvent::Ended(ChannelEnd::Protocol(stray.clone())))
        );
        channel.close().unwrap_or_else(|error| panic!("{error}"));
    }
}

/// The pipe has one instance: while a guest is connected a second one does not connect
/// (`ERROR_PIPE_BUSY`), and another pipe of the name is not made. Catches more than one
/// instance and a name another program could share.
#[test]
fn a_second_client_does_not_connect() {
    if supervise("host::a_second_client_does_not_connect", LIMITS) == Role::Supervisor {
        return;
    }
    let (channel, ticket) = open();
    let first = guest(&ticket);
    let second = Peer::guest(&ticket.pipe);
    let code = second.err().and_then(|error| error.raw_os_error());
    assert_eq!(code, i32::try_from(ERROR_PIPE_BUSY.0).ok());
    let made = try_make_pipe(&ticket.pipe, 1, false);
    assert!(
        made.is_err(),
        "a second pipe of the channel's name was made"
    );
    drop(first);
    channel.close().unwrap_or_else(|error| panic!("{error}"));
}

/// This process's user SID, in a buffer that holds its TOKEN_USER.
fn this_user() -> Vec<u64> {
    let mut token = HANDLE::default();
    // SAFETY: the process pseudo handle; `token` receives a new handle.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }
        .unwrap_or_else(|error| panic!("{error}"));
    // SAFETY: the handle was just returned and nothing else owns it.
    let token = unsafe { OwnedHandle::from_raw_handle(token.0) };
    let token = HANDLE(token.as_raw_handle());
    let mut buffer = vec![0_u64; 128];
    let mut length = 0_u32;
    // SAFETY: the buffer holds 1024 writable bytes aligned for TOKEN_USER.
    unsafe {
        GetTokenInformation(
            token,
            TokenUser,
            Some(buffer.as_mut_ptr().cast::<c_void>()),
            1024,
            &mut length,
        )
    }
    .unwrap_or_else(|error| panic!("{error}"));
    buffer
}

/// The pipe admits this user only (6.3): its DACL, read through a guest's handle, holds one
/// entry, an allowed entry for this process's user SID; the pipe has one instance, is a byte
/// pipe and refuses remote clients (`GetNamedPipeInfo` reports the flag). Catches a pipe made
/// with the default descriptor (which also admits others), an entry for another SID, a second
/// entry, more than one instance, message mode, and a pipe without PIPE_REJECT_REMOTE_CLIENTS.
#[test]
fn the_pipe_admits_this_user_only() {
    if supervise("host::the_pipe_admits_this_user_only", LIMITS) == Role::Supervisor {
        return;
    }
    let (channel, ticket) = open();
    let peer = guest(&ticket);
    let mut dacl: *mut ACL = std::ptr::null_mut();
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: a live pipe handle opened for reading (READ_CONTROL); the outputs are written by
    // the call and the descriptor is freed below.
    let status = unsafe {
        GetSecurityInfo(
            peer.handle(),
            SE_KERNEL_OBJECT,
            DACL_SECURITY_INFORMATION,
            None,
            None,
            Some(&mut dacl),
            None,
            Some(&mut descriptor),
        )
    };
    assert_eq!(status.0, 0, "GetSecurityInfo");
    assert!(
        !dacl.is_null(),
        "the pipe has no DACL: everyone may open it"
    );
    let mut size = ACL_SIZE_INFORMATION::default();
    // SAFETY: the DACL is live while the descriptor is.
    unsafe {
        GetAclInformation(
            dacl,
            (&raw mut size).cast::<c_void>(),
            std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        )
    }
    .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(size.AceCount, 1, "the entries of the pipe's DACL");
    let mut entry: *mut c_void = std::ptr::null_mut();
    // SAFETY: entry 0 exists (one entry).
    unsafe { GetAce(dacl, 0, &mut entry) }.unwrap_or_else(|error| panic!("{error}"));
    let allowed = entry.cast::<ACCESS_ALLOWED_ACE>();
    // SAFETY: the entry is an ACE in the live DACL; its header says its type.
    let kind = unsafe { (*allowed).Header.AceType };
    assert_eq!(kind, 0, "an allowed entry (ACCESS_ALLOWED_ACE_TYPE)");
    // SAFETY: an allowed entry's SID starts at SidStart.
    let sid = PSID(unsafe { (&raw mut (*allowed).SidStart).cast::<c_void>() });
    let user = this_user();
    // SAFETY: the buffer holds the TOKEN_USER this process's token gave.
    let user_sid = unsafe { (*user.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    // SAFETY: both SIDs are valid while their buffers live.
    let same = unsafe { EqualSid(sid, user_sid) };
    assert!(same.is_ok(), "the entry is not this process's user");
    // SAFETY: the descriptor was allocated by GetSecurityInfo for this call.
    unsafe { LocalFree(Some(HLOCAL(descriptor.0))) };
    let mut instances = 0_u32;
    let mut flags = NAMED_PIPE_MODE(0);
    // SAFETY: a live pipe handle; only the flags and the instance count are written.
    unsafe {
        GetNamedPipeInfo(
            peer.handle(),
            Some(&mut flags),
            None,
            None,
            Some(&mut instances),
        )
    }
    .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(instances, 1, "the pipe's instances");
    // The client's end of a byte pipe that refuses clients from other computers.
    assert_eq!(
        flags, PIPE_REJECT_REMOTE_CLIENTS,
        "the pipe's flags {:#x}",
        flags.0
    );
    drop(peer);
    channel.close().unwrap_or_else(|error| panic!("{error}"));
}

/// `close` closes the pipe (the guest reads its end) and ends a future taken before it with
/// `Closed`. Catches a close that leaves the pipe or the reader running, or a waiting future
/// that is never woken.
#[test]
fn close_ends_the_pipe_and_a_waiting_future() {
    if supervise("host::close_ends_the_pipe_and_a_waiting_future", LIMITS) == Role::Supervisor {
        return;
    }
    let (mut channel, ticket) = open();
    let mut peer = guest(&ticket);
    peer.write_line(with_secret(lines(LOOK, "p> ")[0], &ticket).as_bytes());
    assert_read(&mut peer, lines(LOOK, "p< ")[0]);
    assert!(matches!(
        next(&mut channel),
        Ok(ChannelEvent::Connected { .. })
    ));
    let mut waiting = channel.next_event();
    assert!(
        ready_now(&mut waiting).is_none(),
        "an event without a message"
    );
    channel.close().unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(peer.read_line(), None, "the pipe stays open after close");
    assert_eq!(
        block_on(waiting),
        Ok(ChannelEvent::Ended(ChannelEnd::Closed))
    );
}

/// A guest that greets and leaves before it reads the answer ends the channel as at the pipe's
/// end, not with the system's text (review F2 of AIC-M). The order is made by events: an answer
/// longer than the pipe's buffer is being written first (the app replies before the greeting
/// here only to hold the pipe's writer), and the guest takes one byte of it, so its write has
/// begun and waits for the guest to read the rest. The guest then greets and closes its end. The
/// channel's answer to the greeting waits for that write, so it is written after the guest has
/// gone. The close cuts the long write (`ERROR_BROKEN_PIPE`) and the answer's write meets the
/// closed end (`ERROR_NO_DATA`): the long reply is `Ended(Closed)`, and the channel's only event
/// is `Ended(Closed)`. Catches a channel that ends with `Io` when the guest has gone, or a reply
/// that says `Io` when its write is cut by the other end's close.
#[test]
fn a_guest_gone_before_the_greetings_answer_ends_the_channel_closed() {
    if supervise(
        "host::a_guest_gone_before_the_greetings_answer_ends_the_channel_closed",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let (mut channel, ticket) = open();
    let mut peer = guest(&ticket);
    let long = long_result();
    let replied = std::thread::scope(|scope| {
        let writing = scope.spawn(|| channel.reply(&RequestId("op:2".to_owned()), &long));
        assert!(peer.take_byte().is_some(), "the long answer is not written");
        peer.write_line(with_secret(lines(LOOK, "p> ")[0], &ticket).as_bytes());
        drop(peer);
        writing.join()
    });
    assert_eq!(
        replied.ok(),
        Some(Err(ChannelError::Ended(ChannelEnd::Closed)))
    );
    assert_eq!(
        next(&mut channel),
        Ok(ChannelEvent::Ended(ChannelEnd::Closed))
    );
    assert_eq!(
        next(&mut channel),
        Err(ChannelError::Ended(ChannelEnd::Closed))
    );
    channel.close().unwrap_or_else(|error| panic!("{error}"));
}

/// A write that fails for another cause than the pipe's end stays the system's failure (review
/// F2 of AIC-M): before any guest has joined, the pipe only listens, and a reply's write fails
/// with `ERROR_PIPE_LISTENING`. The reply is `Io` with the system's text of that code. Catches a
/// channel that says `Ended(Closed)` for every failed write.
#[test]
fn a_reply_before_any_guest_is_the_systems_failure() {
    if supervise(
        "host::a_reply_before_any_guest_is_the_systems_failure",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let (channel, _ticket) = open();
    let answer = Outcome::Withdrawn { card: 1 };
    let replied = channel.reply(&RequestId("op:2".to_owned()), &answer);
    let code = format!("(os error {})", ERROR_PIPE_LISTENING.0);
    assert!(
        matches!(&replied, Err(ChannelError::Io(text)) if text.ends_with(&code)),
        "{replied:?}"
    );
    channel.close().unwrap_or_else(|error| panic!("{error}"));
}

/// A channel whose guest has greeted (the reference's greeting with the channel's secret) and
/// read the answer, and its `Connected` event taken.
fn greeted() -> (Channel, Peer) {
    let (mut channel, ticket) = open();
    let mut peer = guest(&ticket);
    peer.write_line(with_secret(lines(LOOK, "p> ")[0], &ticket).as_bytes());
    assert_read(&mut peer, lines(LOOK, "p< ")[0]);
    assert!(matches!(
        next(&mut channel),
        Ok(ChannelEvent::Connected { .. })
    ));
    (channel, peer)
}

/// The reference's answer to the look (`look.operate`, `op:2`).
fn look_answer() -> (RequestId, Outcome) {
    match decode_reply_line(lines(LOOK, "p< ")[1].as_bytes()) {
        Ok(ChannelReply::Answered { id, outcome }) => (id, outcome),
        other => panic!("look: the answer is not an answer: {other:?}"),
    }
}

/// AC 1 and 2 (contract 59, 10: the close that does not take the channel). The guest has greeted
/// and reads no more. A reply longer than the pipe's buffer begins: the guest sees bytes wait
/// (a read of no bytes, which takes none), so the reply's write has begun, and it cannot end
/// while the guest does not read. A closer closes the channel from this thread while the reply
/// is in it: the reply returns `Ended(Closed)` and the events end with `Ended(Closed)`. The
/// guest's end stays open until then, so the reply was ended by the app's close and not by the
/// pipe's end; the guest then reads the pipe's end (the closer closed it, before the owner's
/// `close`) without a whole line. Catches a close that waits for the reply (the case's limit
/// ends the test), a reply that only the pipe's end ends, a reply that says `Io` for the close,
/// events that go on after it, and a cut line that reads as a whole one.
#[test]
fn a_closer_ends_a_reply_the_guest_does_not_read() {
    if supervise(
        "host::a_closer_ends_a_reply_the_guest_does_not_read",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let (mut channel, mut peer) = greeted();
    let closer = channel.closer();
    let long = long_result();
    let replied = std::thread::scope(|scope| {
        let writing = scope.spawn(|| channel.reply(&RequestId("op:2".to_owned()), &long));
        assert!(peer.await_bytes(), "the long answer is not written");
        closer.close().unwrap_or_else(|error| panic!("{error}"));
        writing.join()
    });
    assert_eq!(
        replied.ok(),
        Some(Err(ChannelError::Ended(ChannelEnd::Closed)))
    );
    assert_eq!(
        next(&mut channel),
        Ok(ChannelEvent::Ended(ChannelEnd::Closed))
    );
    assert_eq!(
        next(&mut channel),
        Err(ChannelError::Ended(ChannelEnd::Closed))
    );
    let rest = peer.read_rest();
    assert!(
        !rest.contains(&b'\n'),
        "a whole line after the close ({} bytes)",
        rest.len()
    );
    drop(peer);
    channel.close().unwrap_or_else(|error| panic!("{error}"));
}

/// AC 3: after a closer's close a reply and an answer that does not wait write no line and are
/// `Ended(Closed)`; the events end with one `Ended(Closed)`; a second close (another copy of the
/// closer), the channel's `close` and a closer after that are the first close and give no error;
/// the guest reads the pipe's end without a line before the owner's `close`. A channel no guest
/// has joined is closed by a closer the same way, and dropping it after the close is closing it
/// once. The closer goes to other threads (`Send`, `Sync`). Catches a second `Ended`, a close
/// that fails the second time or after `close`, and a pipe the closer leaves open (the guest's
/// read would not end before the owner's `close`). That nothing is written after the close even
/// while the pipe is still open is the source test
/// `host::tests::a_channel_whose_events_ended_writes_nothing_while_its_pipe_is_open`: here the
/// reader may close the pipe before the reply comes.
#[test]
fn a_closed_channel_writes_no_reply_and_closes_once() {
    if supervise(
        "host::a_closed_channel_writes_no_reply_and_closes_once",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    fn goes_to_threads<T: Send + Sync + 'static>(_: &T) {}
    let (mut channel, mut peer) = greeted();
    let closer = channel.closer();
    goes_to_threads(&closer);
    closer.close().unwrap_or_else(|error| panic!("{error}"));
    closer
        .clone()
        .close()
        .unwrap_or_else(|error| panic!("{error}"));
    let (id, outcome) = look_answer();
    assert_eq!(
        channel.reply(&id, &outcome),
        Err(ChannelError::Ended(ChannelEnd::Closed))
    );
    assert_eq!(
        channel.reply_without_waiting(&id, &outcome),
        Err(ChannelError::Ended(ChannelEnd::Closed))
    );
    assert_eq!(
        next(&mut channel),
        Ok(ChannelEvent::Ended(ChannelEnd::Closed))
    );
    assert_eq!(
        next(&mut channel),
        Err(ChannelError::Ended(ChannelEnd::Closed))
    );
    assert_eq!(peer.read_line(), None, "a line after the close");
    channel.close().unwrap_or_else(|error| panic!("{error}"));
    closer.close().unwrap_or_else(|error| panic!("{error}"));

    let (mut channel, _ticket) = open();
    let closer = channel.closer();
    closer.close().unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        next(&mut channel),
        Ok(ChannelEvent::Ended(ChannelEnd::Closed))
    );
    drop(channel);
    closer.close().unwrap_or_else(|error| panic!("{error}"));
}

/// An answer that does not wait (contract 59, 10: the app's last answer before its close) is
/// written whole when the pipe takes it at once: the guest, which reads nothing yet, finds it
/// later, and the channel goes on. One longer than the pipe's buffer is not waited for: it
/// returns `Ended(Closed)` while the guest still reads nothing, the channel's events end with
/// `Ended(Closed)`, and the guest reads the first answer, no other whole line, and the pipe's
/// end. Catches an answer that waits for the server (the case's limit ends the test), one that
/// is not written though the pipe has room, and a channel that goes on after a cut line.
#[test]
fn an_answer_that_does_not_wait_is_written_only_when_the_pipe_takes_it() {
    if supervise(
        "host::an_answer_that_does_not_wait_is_written_only_when_the_pipe_takes_it",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let (mut channel, mut peer) = greeted();
    let (id, outcome) = look_answer();
    channel
        .reply_without_waiting(&id, &outcome)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        channel.reply_without_waiting(&RequestId("op:3".to_owned()), &long_result()),
        Err(ChannelError::Ended(ChannelEnd::Closed))
    );
    assert_eq!(
        next(&mut channel),
        Ok(ChannelEvent::Ended(ChannelEnd::Closed))
    );
    assert_read(&mut peer, lines(LOOK, "p< ")[1]);
    let rest = peer.read_rest();
    assert!(
        !rest.contains(&b'\n'),
        "a whole line after the first answer ({} bytes)",
        rest.len()
    );
    drop(peer);
    channel.close().unwrap_or_else(|error| panic!("{error}"));
}

/// An outcome the codec does not write is refused and nothing goes on the pipe; the channel
/// goes on. Catches a reply that writes a card 0 or ends the channel for the caller's mistake.
#[test]
fn an_unwritable_outcome_is_refused_and_the_channel_goes_on() {
    if supervise(
        "host::an_unwritable_outcome_is_refused_and_the_channel_goes_on",
        LIMITS,
    ) == Role::Supervisor
    {
        return;
    }
    let (mut channel, ticket) = open();
    let mut peer = guest(&ticket);
    peer.write_line(with_secret(lines(LOOK, "p> ")[0], &ticket).as_bytes());
    assert_read(&mut peer, lines(LOOK, "p< ")[0]);
    assert!(matches!(
        next(&mut channel),
        Ok(ChannelEvent::Connected { .. })
    ));
    let op2 = RequestId("op:2".to_owned());
    let zero = Outcome::Withdrawn { card: 0 };
    assert!(matches!(
        channel.reply(&op2, &zero),
        Err(ChannelError::Unwritable(_))
    ));
    assert_eq!(peer.waiting(), 0, "bytes of a refused reply");
    let answer = lines(WITHDRAWN, "p< ")
        .into_iter()
        .find(|line| line.contains("withdrawn"))
        .unwrap_or_else(|| panic!("withdrawn: no answer"));
    let Ok(ChannelReply::Answered { id, outcome }) = decode_reply_line(answer.as_bytes()) else {
        panic!("withdrawn: not an answer");
    };
    channel
        .reply(&id, &outcome)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_read(&mut peer, answer);
    drop(peer);
    channel.close().unwrap_or_else(|error| panic!("{error}"));
}
