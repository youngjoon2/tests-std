# T032 r1 보고
- Instruction-Rev: 9
- task: T032-agent-acp | round: 1 | status: done
- branch: task/T032-agent-acp | commit: 68dac395abbd18294ffa346304760d699a1dc05a | gate: PASS

## 변경 요약

접점 10 위에 `hbs_agent::acp`를 구현하고 접점 9의 ACP 부분을 제안했다. 호출자 실행 줄과 작업공간으로 OwnedTree를 띄우고, initialize → session/new → 단일 진행 턴, 사건 스트림, 고정 권한 정책과 호출자 결정, 취소 및 트리 종료를 제공한다. 실제 에이전트는 실행하거나 탐색하지 않았다.

원문 Message와 RawValue를 보존하고, 키를 읽는 객체의 중복 검사는 접점 10의 object_fields만 사용한다. 프로세스·환경·파일 IO·네트워크 구현은 이 제품 모듈에 추가하지 않았다. 별도 시험 실행 파일 안에 가짜 에이전트와 자손 대본을 두었다.

변경은 허용된 13개 파일이다. Cargo.lock은 hbs_agent의 futures/serde_json 연결 두 줄만 바뀌었다. 기준 커밋 c6626237fe69034ef0be94d1be99ceb3410e123a에서 지정 브랜치를 만들었다.

## 수용 기준별 근거

기대값의 근거는 시험 주석에 ACP v1 발췌 절·URL, 결정 번호 또는 접점 4.9의 줄로 적었다. ACP 관련 최종 gate 결과는 단위 4개와 integration 16개(가짜 프로세스 진입점 2개 포함), 합계 20개 통과다.

| 기준 | 근거 |
|---|---|
| 1 실행 입력/환경/오류 | launch_errors_are_original_and_do_not_fallback: 상대 exe, cmd, bat, 없는 exe의 원래 ErrorKind/path. handshake 시험의 실제 CWD 기록과 Unicode/공백 작업공간. Client::launch가 OwnedTree 및 InheritAndOverride([]) 고정, 전달 argv는 대역 entry 선택에 쓰인다 |
| 2 initialize 한 번/판/원문/거절 | handshake_raw_fields_updates_and_all_stop_reasons, startup_mismatch_authentication_errors_and_duplicates_close_tree. protocolVersion=1, capabilities={}, clientInfo 상수의 정확한 wire 값, 미지 필드·긴 소수 보존, 판 2와 거절/중복 키의 종료·추가 전송 없음 |
| 3 new 순서/필수 sessionId/인증 | 같은 두 시험. 초기화 전 호출 거부, cwd와 빈 mcpServers, 세션 확장 보존, 누락 ID 실패와 -32000 구분, authenticate 전송 없음 |
| 4 프롬프트 종류/단일 턴 | unsupported_content_busy_turn_and_late_decisions_never_send. text/resource_link 송신, 나머지 종류/누락 필드 전송 전 거부, 진행 중 다음 턴 거부 |
| 5 업데이트 | handshake_raw_fields_updates_and_all_stop_reasons, malformed_updates_permissions_and_response_keep_raw_and_connection, all_fourteen_updates_are_known_future_variants_are_not_errors. 수신 순서·Known/Unknown·다른 ID·필수 누락. updates_after_session_response_do_not_depend_on_future_poll_order는 세션 응답 future를 아직 구동하지 않은 때의 정상 업데이트도 확인 |
| 6 턴 결과 | handshake의 5개 stopReason와 미래 값. response_loss_is_not_normal_stop_and_preserves_process_exit는 NoResponse(StdoutClosed) 및 실제 종료 코드 7, 정상 stop을 만들지 않음을 검증 |
| 7 권한 사건 | unsupported_content_busy_turn_and_late_decisions_never_send, fixed_policy_denies_execute_outside_and_relative_paths_once. 원문·kind/title/locations·옵션·AwaitingDecision/고정 거절 |
| 8 일회 결정/금지 옵션/늦은 결정 | fixed_policy_denies_execute_outside_and_relative_paths_once, missing_reject_once_cancels_for_policy_and_caller_denial, pending_wire_id_duplicates_and_reused_ids_do_not_confuse_decision_tokens. execute/외부/상대 경로 거절, allow_once/reject_once, always/미지/없는 옵션 거부, 재결정·턴 뒤 결정 전송 없음 |
| 9 취소 | cancellation_answers_all_pending_and_later_requests_but_keeps_process_alive. 취소 1회, 미결정 전부 cancelled, 취소 뒤 새 요청 cancelled와 업데이트 수신, 원래 prompt 응답까지 유지 |
| 10 트리 정리/다른 세션 격리 | close_reaps_descendant_and_does_not_touch_another_session. 취소 뒤 살아 있는 자손의 직접 PID 핸들, close 뒤 종료 신호, 별도로 띄운 세션의 후속 프롬프트 정상 완료 |
| 11 파일 요청 | unsupported_requests_reply_once_unknown_notifications_never_reply. read/write에 각각 -32601, 원문/쓰기 결과 사건, 대상 파일 생성 없음. 제품 소스에 파일 IO 없음 |
| 12 그 밖의 클라이언트 요청 | 같은 시험. terminal 다섯 메서드, elicitation/create, 미지 요청에 -32601 한 번 |
| 13 미지 알림 | 같은 시험. _future/notice의 내부 중복 원문 유지, 알림 답 없음 |
| 14 겹친 키 | every_interpreted_object_rejects_decoded_duplicate_keys, malformed_updates_permissions_and_response_keep_raw_and_connection, startup 실패 시험. result/params/update/toolCall/location/option 및 escape 키, rawInput/_meta/확장 내부 보존 |
| 15 외부 손상 입력 | small_malformed_bytes_and_field_permutations_do_not_panic. 256개 byte, 작은 비정상 byte열, 잘린 메시지, 필드별 누락/타입 순열. integration의 중복·잘못된 세션·종료 순서도 panic 없이 구분 |
| 16 실제 송신 횟수 | 모든 integration의 received.jsonl 대조. 초기화/new/각 prompt/cancel/권한·미지원 요청 답의 정확한 개수. pending_wire_id 시험은 진행 중 중복 ID와 완료 후 합법적인 ID 재사용을 구분 |
| 17 파일 IO/기록 없음 | src/acp 제품 파일 검색·검토. std::fs/std::env/std::process/Command/로그 쓰기 없음. 기록은 시험 대역만 target에 씀 |
| 18 접점 문서 | docs/interfaces/hbs_agent.md: 4.9 각 줄 대조, 표면·구동 책임·메시지 근거·정책·오류·가정 금지·SHOULD 설명 |
| 19 대역 재사용 | tests/acp_support/peer.rs, tests/acp_support/mod.rs, tests/acp.rs. 대본 문법과 다른 integration test의 사용법을 접점 문서에 기록. 별도 제품 bin/example/feature 없음 |
| 20 의존·gate | 일반 의존은 hbs_rpc, serde_json, futures뿐. hbs_hilbench 의존 없음. 최종 전체 gate PASS |

추가: pending_permission_bound_denies_overflow_and_cancels_the_rest로 8개 권한 상한과 초과 거절, 나머지 취소를 검증했다. 경로의 구성요소/.. /동일 접두사 다른 디렉터리/ADS/device 표기 거절은 lexical_scope_is_component_based_and_fails_closed에 있다.

## 설계 결정과 이유

- acp 하위에 상태·수명(mod.rs), 사건(events.rs), wire 읽기(wire.rs), 정책(policy.rs), 공개 데이터(types.rs)를 나눴다. 제품 모듈에는 실행기와 파일 IO를 넣지 않았다.
- 프롬프트 응답과 쓰기 완료는 Shared future로 관측하되 Client만 프로세스를 소유한다. 독립적인 operation future 덕분에 턴 대기 중에도 decide/cancel을 호출할 수 있다. 응답 future 소비가 늦어도 끝난 턴의 권한 결정은 보내지 않는다.
- 세션 생성 응답 직후 오는 업데이트는 이벤트 소비 순서와 독립적으로 유효한 세션 ID에 연결한다. 다른 세션으로 잘못 분류하지 않도록 명시적 순서 시험을 두었다.
- wire ID와 결정 토큰을 분리했다. 진행 중 wire ID 중복에는 추가 답이 없고, 답이 쓰인 뒤 ID 재사용에는 새 토큰을 준다. 이전 토큰으로 새 요청을 허용할 수 없다.
- 고정 정책이 거절한 요청은 호출자에게 허용 선택권을 주지 않는다. reject_once가 없으면 v1 cancelled의 뜻대로 전체 턴을 취소한다. 항상·미지 선택지는 고를 수 없다.
- 권한 위치 검사는 IO 없는 보수적인 구성요소 검사다. 실제 파일 resolve·symlink/junction·샌드박스 보장을 하지 않는다. 원문을 보존하며 이 한계를 문서에 명시했다.
- 미결정 권한 8개, 진행 중 역방향 요청/쓰기 16개로 메모리를 제한한다. 한도는 ST-3 코드 상수이며 설정이 아니다. 제한은 명시적 거절/RequestLimit이고 오래된 요청을 지워 정상처럼 계속하지 않는다.
- 초기화·세션 열기 실패와 응답 유실은 자기 트리 정리 결과를 원래 오류와 함께 반환한다. 성공한 턴은 프로세스를 끝내지 않는다. close 성공은 접점 10의 회수 완료이고, Drop은 완료를 기다리는 표면이 아니다.

규격 SHOULD: 결정 1 때문에 capability 지원 여부는 빈 객체(생략=미지원)로 나타낸다. 실제 파일을 사용하지 않는 이 계층은 사용 시점 resolve 권고를 수행하지 않는다. 비완료 tool_call 취소 표시, 전체 명령/경로 표시, 보이지 않는 문자 표시 같은 UI 권고는 화면 계층의 후속 작업이다. 알 수 없는 알림은 의미 해석·응답을 하지 않지만 4.9에 따라 원문 사건은 남긴다. 선택적인 $/cancel_request는 구현하지 않는다. 타임아웃과 재시도는 ST-3/I7대로 두지 않았다.

## gate 출력

최종 실행: 지시서가 정한 gate 명령. 로그는 이 worktree의 target/t032-gate.log다. 아래는 마지막 요약부 그대로다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-1d744bc229834ce4aa3ee2356301ca34.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

수정 전 실행의 실패 줄(수정 후 최종 gate에서 해소):
```text
error: cannot update the lock file D:\hbstudio-wt\dev-a\Cargo.lock because --locked was passed to prevent this
[gate] FAIL [clippy]: cargo failed (exit 101)
error: unused import: `Future`
error: the `Err`-variant returned from this function is very large
error: could not compile `hbs_agent` (lib) due to 21 previous errors
[gate] FAIL [clippy]: cargo failed (exit 101)
error: this loop could be written as a `while let` loop
error: could not compile `hbs_agent` (test "acp") due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
```

Lock은 cargo generate-lockfile --offline으로 갱신했고 연결 두 줄 이외의 변경이 없음을 확인했다. 큰 오류 값은 원래 오류와 정리 오류를 Box로 보관하도록 고쳤고, 미사용 import와 시험 루프 lint를 고쳤다. 테스트 실패/무시 처리로 통과시킨 사례는 없다.

## 접점

- 제안: 접점 9의 ACP 부분. docs/interfaces/hbs_agent.md와 crates/hbs_agent/src/acp/의 컴파일되는 표면.
- 쓰는 접점: 확정된 접점 10만. hbs_rpc 수정 없음.
- 재사용 대역: crates/hbs_agent/tests/acp_support/peer.rs.
- 대본/사용 예: crates/hbs_agent/tests/acp.rs, tests/acp_support/mod.rs. 대본은 손으로 만든 가짜 데이터다.
- T033과 겹치는 파일은 지시서대로 Cargo.toml, Cargo.lock의 hbs_agent 항목, lib.rs, 접점 문서다. 이번에는 ACP 절만 제안했으며 병합 순서에 따른 rebase 전달을 받으면 처리한다.

## 지시서와 다른 점, 남은 것

범위 이탈 없음. 실제 CLI·어댑터 실행/탐색, 사용자의 창 읽기·입력 합성, hilbench 실행/장비 조회는 하지 않았다. T033의 복사본·변경 제안과 화면·설정·조회 통로는 남은 후속 작업이다.

시험 후 가짜 에이전트 잔존 확인: 자기 시험 exe의 정확한 실행 파일 경로 target/debug/deps/acp-fcba747f9ac7d555.exe만 조건으로 Win32_Process의 ProcessId/ExecutablePath를 조회했다. 최종 조회 결과는 0개다. 창 속성은 읽지 않았다. 시험 자체도 루트/자손의 직접 핸들 종료 신호를 검증한다. 실제 에이전트 프로세스에는 접근하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 일반: serde_json =1.0.154(raw_value), futures =0.3.31(default-features=false, std/async-await), 기존 hbs_rpc.
- dev: 같은 futures에 executor만 추가.
- 직접 serde 및 그 밖의 새 의존 없음. 새 외부 package 0개. Cargo.lock은 hbs_agent 의존 이름 두 줄만 추가.
- 외부 소스 코드 도입 없음. 접점 10의 공개 API와 저장소 안의 MCP 시험 패턴을 참고해 작성했다.
- 프로토콜은 동봉 발췌, 프롬프트 필수 필드는 공식 https://agentclientprotocol.com/protocol/v1/content 문서로 확인했다. 외부 크레이트 라이선스·출처는 최종 gate가 확인했다.

## "연동 미검증"으로 둔 가정

실제 세 에이전트/어댑터의 실행 줄·왕복·자체 도구와 사용자 MCP 상속은 미검증이다. agentInfo나 가짜 시험 결과로 이를 확정하지 않았다. 별도 작업공간과 권한 거절이 에이전트의 OS 접근을 봉쇄한다는 가정은 두지 않았다. 새 hilbench 동작이나 가정 항목을 만들지 않았으며 assumed-contract.md에 새로 올릴 hilbench 가정 후보는 없다.

## 매니저에게 요청

없음. 접점 9 ACP 부분과 대역을 검토해 달라. T033 병합 순서에 따른 충돌은 지시서 결정 8의 수정 전달로 처리한다.

## 사용자 지시

> [dev-a] T032 r1: D:\hbstudio-wt\coord\tasks\T032-agent-acp\brief.md를 읽고 수행

