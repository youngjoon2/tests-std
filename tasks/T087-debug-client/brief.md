# T087 live 디버그 클라이언트 1차(M7): P1 디버그 제어의 제안 계약을 클라이언트와 대역에 (`hbs_hilbench`, `hbs_hilbench_double`, 접점 7에 더하기)
- task: T087-debug-client | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T087-debug-client | base: main@5db22906246555e1136d02494b958362ab3563a2 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준 main에는 가정 행 HC-231~HC-235(조율 폴더 `notes\drafts\docs-m7\`의 문서 커밋)가 있어야 한다. 로드맵 M7, 결정 D1(ADR 0001), 제안 P1의 첫 코드 작업이다. 앞선 예는 P11의 제안 계약(T078)이다. 나눔의 배경은 조율 폴더 `notes\drafts\M7-debug-split.md`(D0~D6)이고, 이 작업은 그 D0의 행 위에서 D3·D4·D5를 한다.

## 문제

1. **실행 중 job을 슬롯 경계에서 멈췄다 이어 갈 수단이 없다**(DBG-2).
   - 지금 hilbench가 주는 것은 시작, 조회(슬롯 위치의 진행), 취소 요청뿐이다(문서 04 §3·§5, P1 1절).
   - 제안 P1이 디버그 제어 계약을 요청한다: capability, 시작 옵션 `debug`, 제어 도구 넷, 조회의 `debug` 객체, 순번 붙은 이벤트
   - 클라이언트와 대역이 그 제안 계약을 모른다.
2. **지금 표면**(main의 코드와 접점 7 문서 9~11절, 대역 README와 대조했다)
   - **capabilities**
     - `Capabilities { schema, features: BTreeMap<String, RawJson>, surrogate, evidence }`. `features`의 값은 원문이다(HC-197).
     - 이 응답은 CLI 조회다(명령 지식 공급 T074가 받는다).
   - **MCP 세션**(9·10절)
     - 기능별 도구: `Feature::{Inspect, Start, Get, Cancel, Summary}`. 도구 이름은 정확히 하나여야 하고, 보내는 키는 `inputSchema.properties`에 있어야 한다(`ArgumentAbsent` 등).
     - 표면: `Session::start_mock(MockRun)`, `get_job(JobId)`, `cancel_job(JobId)`, `result_summary`
     - 각 호출은 한 번만 큐에 넣는다. future를 버려도 다시 보내지 않는다.
     - 결과
       - `StartOutcome::{Started, NotStarted, Unknown}`
       - `GetJobOutcome::{Snapshot, NotFound, Envelope, Failed}`
       - `JobSnapshot`(status, exit code, `JobProgress`)
     - 프로세스 없는 시험 표면: `StartOutcome::decode`, `GetJobOutcome::decode`, `CancelOutcome::decode`
     - 사건 구동(McpEvents)을 응답 대기 중에도 계속해야 한다.
   - **진행**(10.3절): `JobProgress`(progress, phase, sequence, current_tc, current_sequence)는 슬롯 위치이고 명령 단위 사건이 아니다.
   - **계획 재생**(`hbs_debug`, T019): 순수 세션. 방식 `PlanReplay`, 출처 `Plan`. 이 작업은 바꾸지 않는다.
   - **대역**
     - MCP 서버(`mcp serve --workspace <dir>`), 실행 도구 넷의 job 응답
     - `job-*` 시나리오는 조회 횟수로 상태를 바꾼다. 대역은 시계를 읽지 않는다.
     - capabilities에 `hbstudio_surrogate`를 싣는다.
     - 응답은 가정 대장에서 만들고 클라이언트의 해석 코드를 쓰지 않는다(R6).

정해진 것(다시 정하지 않는다)
- **정지는 슬롯 경계에서만이다**(P1 2절 원칙 1). 명령 단위는 이벤트로 관찰만 한다.
- **흉내 내지 않는다**(P1 12절). 취소 후 재시작으로 정지인 척하기, 스크립트를 슬롯별로 쪼개 실행하기, 슬롯 위치에서 명령 위치를 추측하기가 없다.
- **요청은 한 번이다**(`AGENTS.md` 3절, P1 10절). 시작·취소·제어를 다시 보내지 않는다. 응답을 잃으면 조회로 확인한다. hilbench 프로세스를 강제로 끝내지 않는다.
- **제안 계약은 미검증이다.** capability가 있어도 대역으로만 확인한 동안은 "연동 미검증"이다(P1 12절).
- **mock만이다**(로드맵 M7 "대역", HC-169). hardware 디버그 실행은 이 작업에 없다.
- **계획·live 위치·실측을 섞지 않는다**(`AGENTS.md` 2절 4).

## 목표

1. 클라이언트가 `debug_control` capability와 도구 목록으로 live 제어의 사용 가능 여부와 그 이유를 정한다.
2. 디버그 실행을 시작하고, 제어 넷(continue, step, pause, breakpoint 교체)을 한 번씩 보내고, 조회의 `debug` 객체와 이벤트를 읽는다.
3. 대역에 P1의 제안 계약 시나리오가 생기고, 계약 시험이 끝에서 끝까지 덮는다.
4. 접점 7 문서와 대역 README에 이것을 적는다.

## 매니저 결정

1. **wire 키는 HC-231~HC-235의 글자다.** 키 이름, 값의 글자, 필수·선택, 형태 오류 규칙은 그 행이 정한 대로다. 행에 없는 것은 정하지 않고 멈춰 보고한다.
2. **나눔**
   - 이 작업: 클라이언트(`hbs_hilbench`)의 디버그 표면, 대역의 제안 계약 시나리오, 계약 시험, 접점 7 문서와 대역 README
   - 다음 작업들
     - D2: `hbs_debug`의 live 방식. 정지 위치·순번·조작 가능 여부·출처 live
     - D6: 모델 계층(`hbs_project`)의 연결. 세션·job·실행 복사본·화면, 조회의 시점
     - 화면(UI)
   - `hbs_debug`, `hbs_project`, `hbs_rpc`는 바꾸지 않는다. 모자라면 멈추고 보고한다.
3. **사용 가능 여부**(HC-231)
   - 클라이언트는 다음 둘을 함께 보고 사용 가능 또는 사용 불가와 이유를 준다.
     - CLI capabilities의 `debug_control`
     - MCP 세션의 도구 목록(제어 넷과 이벤트 도구가 정확히 하나씩. 시작 도구의 properties에 `debug`)
   - 둘이 어긋나면(capability는 있는데 도구가 없음 등) 사용 불가와 그 사실이다.
   - capability 값의 원문은 보존한다. 모르는 `schema`·없는 `slot_start`·`modes`에 `mock`이 없음은 각각 다른 이유다.
4. **시작**(HC-232)
   - 디버그 시작은 지금의 mock 시작과 같은 검증·한 번 송신·세 결과다. `debug` 객체만 더한다.
   - `pause_on_entry`와 `breakpoints`는 호출자가 준 값을 그대로 보낸다. breakpoint의 번호는 정수다.
   - 정식 시작(`start_mock`)의 동작과 arguments는 그대로다. `debug`를 보내지 않는다.
5. **제어와 그 결과**(HC-233)
   - 제어 넷은 각각 한 번만 큐에 넣는 호출이다. 결과는 셋으로 나눈다.
     - 받아들여짐: data의 status와 `debug` 객체(HC-234)
     - 거절: code와 message 원문. `stale_pause`, `not_paused`, `debug_not_enabled`, `debug_unsupported_mode`는 이름 있는 갈래이고, 그 밖은 원문 그대로다.
     - 결과 불명: 응답 없음, 형태 오류, 도구 실패. 다시 보내지 않는다.
   - 결과 불명이면 호출자가 조회로 확인한다. 그 판단(`state`, `pause_seq`)의 재료를 조회 결과가 준다. 판단 자체는 다음 작업(D2)이다.
   - 취소는 지금의 `cancel_job`이다. 새 도구를 만들지 않는다.
6. **조회의 `debug`**(HC-234)
   - `GetJobOutcome::Snapshot`에 선택적인 디버그 상태를 더한다. 정식 job에는 없다.
   - 모르는 `state`·`reason`·`pending_stop`은 원문으로 보존하고 정지·실행으로 읽지 않는다.
   - `paused_ms`·`max_pause_ms`는 받은 값 그대로다. 클라이언트가 시간을 재거나 남은 시간을 계산하지 않는다.
   - 정지 한도를 넘어 끝난 job은 받은 terminal status와 data 원문 그대로다. 사유를 지어내지 않는다(P1 13절 5).
7. **이벤트**(HC-235)
   - `after_seq`부터 한 번 조회하는 호출이다. `limit`·`wait_ms`는 호출자가 줄 때만 보낸다.
   - 결과: 이벤트 목록(seq, t_ms, kind, kind별 값, 원소 원문), `last_seq`, `more`
   - `seq`가 빠지거나 거꾸로면 그 응답 전체가 형태 오류다. 모르는 kind는 원문이다.
   - `source_line`은 원문으로 보존하고 행으로 잇지 않는다(P4 미수용, HC-181).
   - 반복 조회의 간격은 호출자의 일이다. 이 모듈에 타이머나 반복이 없다(PF-4).
8. **대역 시나리오**
   - 이름은 네가 정해 README에 적는다(예: `job-debug`와 주입 시나리오들).
   - **capabilities와 도구 목록**: 그 시나리오의 CLI capabilities에 `debug_control`을 싣는다(`pause_points:["slot_start"]`, `modes:["mock"]`, 고정 `max_pause_ms`). MCP 도구 목록에 제어 넷과 이벤트 도구를 더한다.
   - **가짜 슬롯 목록**: 대역은 스크립트를 읽지 않는다. README에 적은 고정 가짜 슬롯 목록(예: TC1·Seq1, TC1·Seq2, TC2·Seq1)으로 정지·`next_slot`·`verified`·이벤트를 만든다. 실행 순서는 TC# 오름차순 → Sequence 오름차순이다(문서 03 §1).
   - **상태 기계**: 요청의 차례로 진행한다. 진입 정지, breakpoint 정지, step(slot·tc), pause 예약, continue, breakpoint 교체를 다룬다.
     - 제어 하나마다 `pause_seq`와 이벤트 `seq`가 정해진 대로 는다.
     - `paused_ms`는 시나리오가 정한 고정 값이다(조회마다 정한 값). 시계를 읽지 않는다.
   - **주입 시나리오**(정상과 따로)
     - `stale_pause`(옛 순번), `not_paused`, `debug_not_enabled`(정식 job에 제어)
     - 응답 없음(결과 불명)
     - 정지 한도를 넘어 terminal(시나리오가 정한 status와 자리표시 사유)
     - 이벤트 `seq`의 빠짐(형태 오류)
     - capability는 있는데 제어 도구 하나가 없는 목록
   - 대역의 경계(R6)는 그대로다: 응답은 가정 대장의 행으로 만들고 클라이언트의 해석 코드나 타입으로 만들지 않는다. 프로세스를 띄우지 않고 네트워크를 쓰지 않는다.
9. **계약 시험**
   - 지금의 대역↔클라이언트 계약 시험의 방식이다(실제 대역 실행 파일을 띄움).
   - 시험할 것
     - 사용 가능 판정
     - 디버그 시작
     - 진입 정지
     - step(slot)
     - continue로 다음 breakpoint
     - pause 예약
     - breakpoint 교체
     - 이벤트를 `after_seq`로 이어 읽기
     - 주입 시나리오의 각 갈래
   - 응답 유실(결과 불명) 뒤에 같은 제어를 다시 보내지 않았다는 것을 대역 쪽 기록이나 응답 차례로 단정한다.
   - 정식 시작·조회·취소의 기존 시험은 그대로다.
10. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(hilbench 프로세스·재전송·`--mock` 금지), 4절 규칙 1·3·6, 9절
- `docs\adr\0001-debugger-plan-replay-and-debug-control.md`(디버거의 방식), `docs\contracts\proposals\P1-debug-control.md` 전부
- `docs\03_슬롯_시간_증거_표시.md` §1·§4·§5, `docs\04_CLI_MCP_연동_핵심.md` §1·§3·§5·§6
- `docs\contracts\assumed-contract.md` HC-096·HC-165·HC-169·HC-178·HC-181·HC-196·HC-197·HC-215~HC-222, HC-231~HC-235
- `docs\interfaces\hbs_hilbench.md` 6절(대역 표시), 9·10·11절
- `docs\interfaces\hbs_debug.md` 1절·8절(다음 방식이 들어오는 자리)
- `crates\hbs_hilbench_double\README.md`(MCP 서버와 job 시나리오)
- `docs\architecture\overview.md` 5장(대역의 의존 규칙)
- `docs\architecture\quality-rules.md`: PF-4, FB-1, TS-1·TS-5·TS-6·TS-7·TS-10
- 조율 폴더 `notes\drafts\M7-debug-split.md`

## 제약

### 수정 가능 경로
- crates/hbs_hilbench/**
- crates/hbs_hilbench_double/**
- docs/interfaces/hbs_hilbench.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_hilbench.md (P1 디버그 제어의 절을 더한다. 앞 작업이 쓴 절은 그대로)

### 접점
- 쓰는 접점: 프로세스·JSON-RPC 바닥(접점 10, 그대로)
- 제안할 접점: 접점 7에 디버그 제어의 사용 가능 판정, 디버그 시작, 제어 넷, 조회의 디버그 상태, 이벤트 조회(더하기)

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.

### 범위 밖
- `hbs_debug`의 live 방식(D2), 모델 계층의 연결(D6), 화면
- hardware·Batch의 디버그 실행
- 이벤트의 `source_line`을 행으로 잇기(P4)
- 결과 요약·TIMING의 디버그 표시(P1 9절)
- 가정 대장과 제안서의 고치기(매니저의 문서 커밋)

### 그 밖의 제약
- **실제 설치본의 동작이 바뀌지 않는다.** capability가 없으면 디버그 표면은 사용 불가이고, 정식 실행·조회·취소가 지금과 같다. 시험이 이것을 단정한다.
- **숨은 fallback이 없다**(FB-1)
  - 사용 불가를 다른 방식으로 바꾸지 않는다(예: 관찰로 대신하기).
  - 결과 불명을 받아들여짐이나 거절로 바꾸지 않는다.
  - 모르는 값을 기본값으로 채우지 않는다.
- **타이머·폴링이 없다**(PF-4). 정지 중 시간을 재지 않는다.
- **시험**: 실제 hilbench·네트워크·장비·sleep을 쓰지 않는다(TS-6). 대역의 응답 바이트와 기대값은 HC 행과 P1에서 손으로 정한다(TS-5).
- **fixture**: 가짜 명령·가짜 경로·자리표시 값만 쓴다(`AGENTS.md` 3절).
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 표면의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

경계

1. 변경은 수정 가능 경로뿐이다. 매니페스트·lock이 그대로다. 대역이 클라이언트의 해석 코드에 의존하지 않는다(gate의 구조 검사).
2. capability가 없는 대역(정상 시나리오)에서 디버그 표면은 사용 불가와 이유이고, 정식 시작·조회·취소의 기존 시험이 그대로 통과한다.

판정과 시작

3. 사용 가능 판정(결정 3): 다음이 각각 다른 이유의 사용 불가다.
   - capability 없음
   - 모르는 `schema`
   - `slot_start` 없음
   - `modes`에 `mock` 없음
   - 형태가 틀린 값
   - capability는 있는데 도구가 없음
   - 시작 도구에 `debug` 속성 없음
   - 모두 맞으면 사용 가능이다.
4. 디버그 시작은 `debug` 객체를 한 번 보내고, 시작 결과 셋으로 나뉜다. 정식 시작의 arguments에는 `debug`가 없다.

제어·조회·이벤트

5. 대역 시나리오에서 차례대로
   1. 진입 정지(`pause_seq` 1, reason `entry`)
   2. step(slot) 뒤 다음 슬롯 앞 정지(순번 2)
   3. continue 뒤 다음 breakpoint 정지
   4. pause 예약(`pending_stop`)
   5. breakpoint 교체(`verified` 포함)
   6. 끝까지
   - 각 단계의 조회 `debug`가 HC-234의 값이다.
6. 거절: `stale_pause`, `not_paused`, `debug_not_enabled`가 이름 있는 갈래이고, 모르는 code는 원문이다.
7. 결과 불명: 응답 없음이 결과 불명이고, 같은 제어가 다시 가지 않았다(대역 쪽으로 단정). 뒤의 조회로 상태를 읽을 수 있다.
8. 이벤트
   - `after_seq` 0부터 이어 읽으면 seq가 빠짐없이 이어진다.
   - 같은 `after_seq`의 재조회가 같은 결과다.
   - 모르는 kind는 원문이다.
   - seq가 빠진 응답은 형태 오류다.
   - `source_line`은 원문이다.
9. 정지 한도 초과의 terminal이 받은 status·원문 그대로이고, 사유를 지어내지 않는다.
10. 프로세스 없는 해석 시험: 새 결과 타입마다 손으로 쓴 응답 바이트로 갈래를 단정한다(지금의 `decode` 표면과 같은 방식).

보고

11. 접점 7 문서에 P1 절이 있다: 사용 가능 판정, 시작, 제어 넷과 결과, 조회의 디버그 상태, 이벤트, 미검증, 실제 설치본에서는 동작이 그대로라는 것, 가정하면 안 되는 것. 가정하면 안 되는 것에는 적어도 다음이 든다.
    - 대역의 정지·이벤트가 실제 hilbench의 동작이다
    - `paused_ms`가 지금 시각의 경과다
    - 이벤트 `t_ms`가 TIMING의 시계다
    - `source_line`이 원문 행이다
12. 대역 README에 시나리오 표(가짜 슬롯 목록, 상태 기계의 차례, 주입)가 있다.
13. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- hilbench가 P1을 받아들인다거나 같은 도구 이름을 쓴다고 쓰지 않는다(P1 13절 9).
- 경계 정지가 판정에 영향이 없다고 쓰지 않는다(P1 13절 1).
- 대역의 상태 기계가 실제 실행기의 정지 동작이라고 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T087-debug-client\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T087-debug-client\brief.md`
- 창의 마지막 줄: `REPORT T087 r1 <커밋> gate=PASS|FAIL`
