// Small, process-free public contract examples for downstream callers.
// LN-3: test assertions may panic.
#![allow(clippy::unwrap_used)]
use hbs_rpc::*;

#[test]
fn termination_signal_is_an_independent_cloneable_send_future() {
    fn signal<T: Clone + Send + 'static + std::future::Future<Output = EndReason>>() {}
    signal::<TerminationSignal>();
}

#[test]
fn raw_message_is_the_lossless_extension_surface() {
    // AC10 / FB-2: preserve unknown fields, errors and exact JSON numbers.
    let text = r#"{ "jsonrpc": "2.0", "id": "fixture", "error": {"code":-184467440737095516160,"message":"fixture","data":0.123456789012345678901}, "future-field": [null,true] }"#;
    let message = Message::parse(text.as_bytes()).unwrap();
    assert_eq!(message.raw(), text);
    assert_eq!(message.field("future-field").unwrap().get(), "[null,true]");
    assert_eq!(
        message.field("error").unwrap().get(),
        r#"{"code":-184467440737095516160,"message":"fixture","data":0.123456789012345678901}"#
    );
    assert_eq!(
        message.kind,
        MessageKind::Response {
            id: Id::String("fixture".into()),
            is_error: true
        }
    );
}
