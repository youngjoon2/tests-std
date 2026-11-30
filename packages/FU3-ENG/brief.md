# FU3-ENG 엔진의 끝 코드, 명령줄 쪽의 글, 부하에 민감한 시험 (구현 에이전트, n1)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\FU3\common.md`를 끝까지 읽는다. 원천, 하지 않는 것, 보고가 거기 있다. 이 꾸러미는 GUI를 띄우지 않는다.
- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/FU3-ENG`, base main `b93b2d44f4ee6336de3b501f5992fcabe14b56dd`.
- **범위.** `scope.txt`다. `hbs_cli`, `hbs_engine_client`, `hbs_link`, `hbs_driver_std`와 그 계약 문서, `conformance.md`.
- **별도 검토.** 엔진과 장비 안전에 닿는다. 그래서 다른 에이전트가 검토하고 그 `PASS` 뒤에 병합한다(`lead.md` 1절 3번).

## 문제와 목표

번호는 보고의 「변경 요약」에서 그대로 쓴다.

1. **E1 엔진 모드의 끝 코드(계약 변경, BB2 판정 2절, 주도 세션의 판정 J73).**
   - 지금: `hbs engine`은 제어 입력의 끝(`eof`)과 심장박동 만료(`heartbeat_expired`)로 끝나면 0이다(`hbs_cli.md`의 끝 코드 표, `crates/hbs_cli/src/engine_control.rs`). 계약은 이것을 「정하지 않았다」로 둔다. 그 사이 실행이 중단되어도 0이라, 끝 코드만 보는 쪽에는 실패가 정상 끝으로 보인다(정직성 6).
   - 판정 J73:
     - 제어 쪽이 세션을 닫는 정상 끝은 0이다. 진행 중인 실행이 없을 때의 제어 입력 끝(`eof`)이 여기에 든다. 앱은 세션을 끝낼 때 입력을 닫는다(`hbs_engine_client.md`).
     - 진행 중인 실행(시뮬레이션, 벤치, 연습, 디버그)이 제어 상실로 중단되면 끝 코드는 0이 아니다. 실행의 중단과 같은 코드(2)다. 벤치·연습의 끝 상태가 확인되지 않은 규칙(4, 다른 코드보다 먼저)은 그대로다.
     - 심장박동 만료는 실행이 없어도 0이 아니다(2). 제어 쪽이 닫지 않고 말이 끊긴 끝이기 때문이다.
     - `output_failed`, `protocol_fault`는 지금대로 2다.
   - 목표:
     - 계약(`hbs_cli.md`의 끝 코드 표와 엔진 절)에 J73을 적고 「바로잡음」 또는 「바뀜」으로 이력을 남긴다.
     - 코드와 시험이 그 표대로다.
     - 앱 쪽(`hbs_engine_client`)이 엔진의 끝 코드를 읽어 무엇을 하는지 확인한다. 새 코드 때문에 앱의 정상 닫기가 고장으로 보이면 안 된다.
     - "진행 중인 실행"의 경계가 코드에서 J73과 다르게 그어져 있으면(예: 열린 벤치 세션만 있는 때) 고치기 전에 보고에 적고, 안전 쪽으로 정한 까닭을 쓴다.
2. **E2 부하에 민감한 프로세스 시험(BOARD ⑦).**
   - main `9965fd4b`의 전체 gate에서 다른 gate와 겹쳐 돌 때 둘이 실패했다:
     - `bench_run::interactive::recovery::a_recovery_without_a_connection_confirms_by_readback_and_clears_only_that_channel`: `fan: Error response not_sent write: Timeout`
     - `gate::crash::ending_the_real_engine_keeps_its_simulator_alive_to_finish_the_saved_plan`: 대본(`hbs-sim.exe.journal`)에 맞는 complete 줄 없음
   - 목표: 사건(EOF, 종료, 거부, 대본에 찍힌 줄)으로 촉발되고, 부하에서 실시간 기한이 판정을 바꾸지 않는다(`AGENTS.md` 12절). 제품 기한(장비 안전의 기한)은 바꾸지 않는다. 시험이 기다리는 사건이 무엇인지 보고에 적는다.
   - 같은 꼴의 시험이 이 크레이트들에 더 있으면 이름을 적는다. 고칠 수 있으면 함께 고친다.
3. **E3 코드 명령의 메모리 적합성 이유(handover 3.4 「FU-ENG 남은 것 2」).**
   - `hbs pack test`의 `… failed · <이유>`에서 이유가 콘솔 언어와 상관없이 영어다.
   - 목표: 콘솔에 보이는 이유는 콘솔 언어다. 실행 호스트가 엔진과 기록에 보내는 글(`CallReply`의 `detail`)과 기록의 바이트는 바뀌지 않는다.
4. **E4 적합성 실패 글 안의 다른 크레이트 글(handover 3.4 「FU-ENG 남은 것 3」).**
   - `hbs_rpc` 오류의 `to_string()`, 전송 복호 오류의 `{:?}`가 그대로 든다.
   - 목표: 사람이 읽는 꼴이다(`Debug` 꼴이 아님). 호스트가 짓는 몫은 콘솔 언어이고, 장비나 운영체제의 원문은 원문 그대로 둔다(정직성 2).
5. **E5 `ProtocolFault::detail_in`의 글 중복(handover 3.4 「FU-LANG 남은 것 4」).**
   - `crates/hbs_engine_client/src/types.rs`의 `detail_in`이 `WireError`의 갈래마다 자기 두 언어 글을 짓는다. `WireError::message_in`과 글이 다르다.
   - 목표: 같은 고장의 글은 한 곳에서 짓는다. `hbs_wire`를 고쳐야 하면 고치지 말고 보고한다(범위 밖).
6. **E6 `hbs_driver_std`의 매니페스트 읽기 글(handover 3.4 「FU-LIM 요청 1」).**
   - `crates/hbs_driver_std/src/load.rs`의 `manifest read: {e:?}`는 넘은 한도에서 `Limit { .. }`의 `Debug` 꼴이 된다. 그 stderr는 세션이 일찍 끝나면 고장의 `detail`로 기록에 든다.
   - 목표: 넘은 한도와 그 밖의 읽기 실패가 사람이 읽는 글이다.

## 필독

- `D:\hbstudio-wt\n1\AGENTS.md` 전체(특히 2·3·12절).
- 설계 7장(종료 경로, 종료 코드), `docs/interfaces/hbs_cli.md`(엔진 절, 끝 코드 표, 제어 상실), `hbs_engine_client.md`, `hbs_wire.md` 25절(엔진 제어), `hbs_record.md`의 `ControlLoss`, `conformance.md`, `hbs_link.md`, `hbs_driver_std.md`.
- `docs/process/handover.md` 3.4절의 그 줄들.

## 수용 기준

1. 끝 코드가 J73의 다섯 경우마다 맞는지 보는 시험이 있다:
   - 실행 없는 `eof`
   - 실행 중 `eof`
   - 실행 없는 `heartbeat_expired`
   - 실행 중 `heartbeat_expired`
   - 확인되지 않은 벤치 끝의 4
2. `hbs_cli.md`의 표와 엔진 절이 J73과 같다. 앱의 정상 닫기가 고장으로 보이지 않는 것을 보는 시험이 있다.
3. E2의 두 시험이 실시간 기한 없이 사건으로 결정된다. 무엇을 기다리는지 보고에 적는다.
4. `hbs --lang ko pack test`의 코드 명령 메모리 적합성 실패에서 이유가 한국어다. 같은 실패의 실행 호스트 `detail` 바이트가 base와 같다. 두 쪽을 보는 시험이 있다.
5. 적합성 실패 글과 매니페스트 읽기 글에 `Debug` 꼴(`{ .. }`, 구조체 이름, 따옴표 친 필드)이 없다. 시험이 있다.
6. `WireError`의 고장 글을 짓는 곳이 하나다.
7. 핵심 gate PASS(기본 설정, 시험 환경을 바꾸지 않음).

## 추측 금지

- 끝 코드 표의 다른 줄(0, 1, 2, 3, 4의 뜻)은 바꾸지 않는다.
- 기록 판과 전송 필드는 바꾸지 않는다. 바꿔야 하면 멈추고 보고한다.

## 보고

공통의 「보고」대로. 마지막 줄은 `REPORT FU3-ENG <커밋> gate=PASS|FAIL`.
