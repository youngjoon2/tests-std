# T019 r1 알림 1: main의 알려진 간헐 실패 (네 작업의 결함이 아니다)
- task: T019-debug-replay | round: 1 | 매니저, 2026-11-17 03:3x

- 기준 main(d644b25)의 `crates/hbs_rpc/tests/transport.rs`의 `malformed_input_is_visible_and_connection_continues`가 간헐적으로 실패한다. 실패 출력은 `Error { kind: OperatingSystem, operation: "query owned tree", detail: "missing process identifier", … }`이다.
- T014에서 들어온 `hbs_rpc`의 결함이고, dev-a가 T020에서 고치고 있다. 네 작업(`crates/hbs_debug`)과 무관하다.
- gate가 **이 시험 하나가 이 오류로** 실패하면: `hbs_rpc`를 고치지 않는다. gate를 다시 돌려 통과를 확인하고 진행한다. 보고서의 "gate 출력"에 그 실패를 만난 횟수와 출력을 적는다.
- 다른 시험이 실패하거나 다른 오류면 평소대로 다룬다.
