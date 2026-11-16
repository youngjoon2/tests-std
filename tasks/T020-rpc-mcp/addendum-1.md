# T020 r1 추가 1: main의 `hbs_rpc` 간헐 실패 (T014 병합 뒤에 발견)
- task: T020-rpc-mcp | round: 1 | 지시서에 더하는 추가 지시(매니저, 2026-11-17 03:3x)

지시서(`brief.md`)는 그대로다. 아래를 수용 기준 21로 더한다. 수용 기준 20(F5)과 같은 코드라서 이 작업에서 함께 다룬다.

## 결함

reviewer-hbstudio-2가 다른 작업(T015 r2)의 시험 병합 gate에서 관측했다. 그 작업은 `crates/hbs_plan`만 바꾼다.

- main d644b25의 `crates/hbs_rpc/tests/transport.rs`의 `malformed_input_is_visible_and_connection_continues`가 간헐적으로 실패한다.
- 실패 출력(원문):

  ```text
  thread 'malformed_input_is_visible_and_connection_continues' (30204) panicked at crates\hbs_rpc\tests\transport.rs:290:34:
  called `Result::unwrap()` on an `Err` value: Error { kind: OperatingSystem, operation: "query owned tree", detail: "missing process identifier", path: None, excerpt: [] }
  ```
- 같은 트리에서 그 시험 파일을 세 번, gate 전체를 한 번 다시 돌렸을 때는 모두 통과했다. 재현 조건은 확인되지 않았다(관측 1회).
- 오류를 내는 곳: `crates/hbs_rpc/src/windows.rs`의 트리 종료 순회(main의 103~109행). Job 조회가 "배정된 프로세스 수는 0이 아닌데 돌려준 PID는 0개"인 결과를 주면, 그것을 OS 오류("missing process identifier")로 돌려준다.
- 실패 방식: 강제로 끝내는 종류의 연결에서, 구성원이 끝나는 중인 순간에 정리가 조회하면 거짓 오류로 끝난다(리뷰어의 추정). 호출자는 정상 종료를 OS 오류로 받는다. 그리고 어느 작업의 gate든 가끔 실패한다.

## 기대 (수용 기준 21)

21. 강제로 끝내는 종류의 종료와 정리가, Job 조회가 위와 같은 결과를 주는 동안에도 거짓 오류를 내지 않는다.
    - 원인을 확인해 보고서에 적는다. 그 상태가 무엇이고 언제 끝나는지, 근거는 OS 문서의 문장이나 직접 관측한 것이다.
    - 이 계층의 규칙을 그대로 지킨다: 타임아웃이 없고 시간으로 판단하는 분기가 없다(`interfaces.md` 4.10). 완료가 전달이 보장되지 않는 알림에만 기대지 않는다(T014 r1의 F1). T014 지시서의 수용 기준 17과 18, 그 시험이 그대로 지켜진다.
    - 이 상태를 일부러 만들어 확인하는 시험을 둘 수 있으면 둔다. 둘 수 없으면 그 이유와, 대신 무엇으로 확인했는지 적는다(예: 관련 시험을 되풀이해 돌린 횟수와 결과). 되풀이 실행은 cargo 하나로, 한 번에 하나씩 한다.
    - 접점 설명 문서가 고친 동작과 같다.

## 범위와 보고

- 수정 가능 경로는 지시서와 같다(`crates/hbs_rpc/**`, `docs/interfaces/hbs_rpc.md`).
- 보고서의 수용 기준 표에 21을 더한다. "지시서와 다른 점, 남은 것"에 이 추가 지시를 받아 함께 했다고 적는다.
- 이 작업의 gate가 이 실패를 만나면, 고치기 전의 관측으로 횟수와 출력을 보고서에 적는다.
