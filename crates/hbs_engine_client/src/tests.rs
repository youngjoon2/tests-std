//! Private construction here checks each surface without manufacturing a product session.

use super::*;
use futures::executor::block_on;

#[test]
fn every_pending_operation_reports_the_same_explicit_boundary() {
    let mut control = EngineControl { _private: () };
    let mut events = ControlEvents { _private: () };
    let peer = PeerInfo {
        name: "example-app".to_owned(),
        version: "0".to_owned(),
    };
    assert_eq!(
        block_on(control.handshake(peer)),
        Err(ClientError::NotInThisStage)
    );
    let request = StartRequest {
        tests: Vec::new(),
        profile_chain: Vec::new(),
        input_sha256: "pending".to_owned(),
        target: Known::Known(Target::Simulated),
        selection: Selection {
            tests: Vec::new(),
            tags: Vec::new(),
        },
        output_parent: "pending".to_owned(),
    };
    assert_eq!(
        block_on(control.start(request)),
        Err(ClientError::NotInThisStage)
    );
    assert_eq!(
        block_on(control.stop("00000001")),
        Err(ClientError::NotInThisStage)
    );
    assert_eq!(
        block_on(control.heartbeat()),
        Err(ClientError::NotInThisStage)
    );
    assert_eq!(
        block_on(control.shutdown()),
        Err(ClientError::NotInThisStage)
    );
    assert_eq!(
        block_on(events.next_event()),
        Err(ClientError::NotInThisStage)
    );
    control.close();
    control.close();
}

#[test]
fn waiting_for_a_reply_does_not_borrow_the_sender() {
    let mut control = EngineControl { _private: () };
    let stop = control.stop("00000001");
    let heartbeat = control.heartbeat();
    control.close();
    assert_eq!(block_on(stop), Err(ClientError::NotInThisStage));
    assert_eq!(block_on(heartbeat), Err(ClientError::NotInThisStage));
}
