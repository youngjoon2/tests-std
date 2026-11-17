# T090 live 디버그의 모델 연결(M7 D6): 실행 서비스에 디버그 실행, 제어, 관측 (`hbs_project`, 접점 2에 더하기)
- task: T090-debug-model | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T090-debug-model | base: main@826a5f788f689d53fc915352876d7f3101b80340 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준 main에는 다음이 있어야 한다(모두 main 826a5f7에 있다. 이 초안은 그 코드와 접점 문서로 다시 대조했다).
- T087: P1 mock 디버그 클라이언트(접점 7 문서 13절)
- T088(M7 D2): `hbs_debug`의 live 방식(접점 8 문서 10절)
- T086: 형식 문서의 실행(접점 2 문서 15.11절)

나눔의 배경은 조율 폴더 `notes\drafts\M7-debug-split.md`의 D6다.

## 문제

1. **실행 패널이 쓸 디버그 표면이 모델에 없다**(DBG-2).
   - 클라이언트(T087)에는 사용 가능 판정, 디버그 시작, 제어, 조회의 디버그 상태, 이벤트가 있다.
   - 세션(T088)에는 live 위치·조작 가능 여부·한 번만의 규칙·breakpoint 해소가 있다.
   - 둘을 실행 서비스·실행 복사본·명령 지식과 잇는 곳이 없다.
2. **지금 표면**(main 826a5f7의 코드와 접점 2 문서 9·10.6·13·15.11절, 접점 7 문서 13절, 접점 8 문서 10절과 대조했다)
   - **실행**
     - `RunModel`: `connect(executable)`, `start_availability`, `start(disk, document, stamp, MockRun, now)`, `start_authoring`(T086), `query_due(now)`·`poll_job(now)`(`QUERY_INTERVAL` 1초, T053 결정 6), `request_cancel`, `reconnect`, `records`, `observer`
     - `RunService`(10.6절): 백그라운드에서 모델을 소유한다. `execute(operation)`로 조작을 한 번 큐에 넣는다. EventDriver를 계속 구동한다. 스냅샷을 게시한다.
     - 기록은 Studio JSON 판 2다(T086).
   - **명령 지식 공급**(13절): `LoadedKnowledge { source: KnowledgeSource { executable, root, .. }, snapshot, .. }`. 그 `snapshot.capabilities()`가 CLI capabilities다.
   - **T087**
     - `DebugAvailability::assess(&Capabilities, &ToolList)`, `Session::debug_availability(&Capabilities)`
       - "capabilities는 호출자가 **같은 실행 대상**에서 CLI로 받은 것이어야 한다. 자동 조회·캐시·버전 추측은 없다."
     - `start_debug_mock(&Capabilities, MockRun, DebugOptions)`
     - `debug_control(&Capabilities, JobId, DebugControl)`
     - `debug_events(&Capabilities, JobId, DebugEventsRequest)`
     - `JobSnapshot.debug: Option<Box<DebugSnapshot>>`, `StartedJob::debug()`
     - 제어 결과 `DebugControlOutcome::{Accepted, Rejected(DebugRejection), Unknown}`, 이벤트 `DebugEventsOutcome`과 `DebugEvent { seq, t_ms, kind, fields(원문), source_line(원문), raw }`
     - 번호는 `DebugNumber`(음 아닌 JSON 정수 토큰)다.
     - 각 호출은 한 번만 큐에 넣는다. 타이머·폴링·재연결·상태 적용 판단은 클라이언트에 없다.
   - **T088**(접점 8 문서 10절)
     - 생성: `Session::start_live(Arc<Plan>, job_id: String, &SlotBreakpoints) -> Result<Session<Live>, LiveError>`
       - 계획은 실행 CSV의 불변 계획이다.
       - breakpoint는 **시작 요청에 실제로 보낸** 집합이다.
       - 디버그 시작이 성공한 뒤에 만든다. 시작 응답의 상태는 생성 직후 `observe_snapshot`으로 넣는다.
     - 입력 타입은 모두 `hbs_debug` 소유다: `Number`(선행 0 없는 10진 토큰, 상한 없음, 순서 있음), `ObservedSlot`, `LiveSnapshot`, `LiveEvent`(slot은 호출자가 두 필드를 유효한 정수 토큰으로 확인했을 때만), `TerminalObservation`, `ControlOutcome::{Accepted, Rejected, Unknown}`
     - 관측: `observe_snapshot(job_id, ..)`, `observe_events(job_id, Vec<LiveEvent>)`, `observe_terminal(job_id, ..)`, `observe_control(job_id, RequestId, ControlOutcome)`
       - 오류면 상태는 그대로다.
       - 이벤트 묶음은 이음을 검사하고 원자적으로 받는다. terminal 뒤에 남은 이벤트도 받는다.
       - 제어 결과는 마지막에 발급한 요청의 것이어야 한다. 아니면 `UnmatchedControlResult`이고, 같은 결과를 두 번 넣으면 `DuplicateControlResult`다.
     - 조작
       - `availability(Operation)`
       - `execute(Operation)`의 성공은 `Requested(ControlRequest { id, job_id, control })`이다. 이동 성공이 아니다.
       - `replace_breakpoints(&SlotBreakpoints) -> Result<ControlRequest, Unavailable>`, `breakpoint_availability`
       - stop은 늘 `CancelThroughModel`이다.
     - 읽기
       - `position() -> LivePosition`
       - `breakpoint_resolutions()`, `breakpoints()`, `received_breakpoints()`, `breakpoint_difference()`
       - `events()`와 `dropped_events()`. 상한은 `LIVE_EVENT_LIMIT=1024`다.
       - `after_seq()`(마지막으로 받은 이벤트 순번. 그대로 보낸다)
       - `snapshot()`, `terminal()`, `last_control()`
   - `hbs_project`의 일반 의존에 `hbs_debug`가 없다. gate는 모델 계층이 순수 계층(`hbs_debug` 포함)에 의존하는 것을 허용한다.

정해진 것(다시 정하지 않는다)
- **요청은 한 번이다**(`AGENTS.md` 3절, P1 10절). 시작·제어·취소를 다시 보내지 않는다. 응답을 잃으면 조회로 확인한다. hilbench 프로세스를 강제로 끝내지 않는다.
- **mock만이다**(M7, HC-169). hardware·Batch 디버그는 없다.
- **흉내 내지 않는다**(P1 12절). capability가 없을 때 관찰이나 계획 재생으로 live 제어를 대신하지 않는다. 이유와 함께 사용 불가다.
- **계획·live 위치·실측을 섞지 않는다**(`AGENTS.md` 2절 4).
- **실행 복사본으로 묶는다**(I9). 디버그 실행은 시작 때의 저장 바이트로 한다. 그 뒤의 편집은 실행에 들지 않는다.

## 목표

1. 실행 서비스가 디버그 실행의 사용 가능 여부와 그 이유를 늘 보인다.
2. CSV 문서와 형식 문서 모두에서 디버그 실행을 시작하고, 제어하고, 끝까지 관측한다.
3. 실행 패널(뒤의 UI)이 쓸 스냅샷이 있다: live 세션의 위치·조작·breakpoint·이벤트, 마지막 제어 결과
4. 프로세스 없는 시험과 대역 계약 시험으로 덮는다.

## 매니저 결정

1. **나눔**
   - 이 작업은 `hbs_project`의 실행 서비스와 그 시험, 접점 2 문서다.
   - 화면은 뒤다. `hbs_debug`, `hbs_hilbench`, 대역은 바꾸지 않는다. 모자라면 멈추고 보고한다.
2. **사용 가능 여부**
   - 다음이 모두일 때만 사용 가능이다. 아니면 그 이유다.
     - 지식이 불러와져 있다.
     - 그 지식의 실행 파일이 실행 서비스가 연결한 실행 파일과 같다(T087의 "같은 실행 대상").
     - 연결된 세션이 준비됐다.
     - T087의 판정이 지원이다.
   - 이유에는 T087의 상세 이유를 그대로 담는다. 지식 없음, 실행 파일이 다름, 연결 안 됨은 모델의 이유로 따로 둔다.
   - 다시 판정하는 때: 지식이 바뀔 때, 연결이 바뀔 때. capabilities를 따로 조회하거나 캐시하지 않는다.
   - 문서의 시작 조건(저장됨, 바깥 변경 없음, 형식이면 계획 Ok와 산출물 일치, 다른 실행의 차단)은 지금의 `start_availability`·`authoring_start_availability` 그대로다. 디버그만의 조건을 그 위에 더한다.
3. **시작**
   - 지금 시작과 같은 기록 순서(intent 저장 → 한 번 송신 → 결과)로 디버그 시작을 보낸다. 형식 문서는 T086의 경로(생성 CSV, 기록의 형식 바이트)를 그대로 쓴다.
   - `DebugOptions`의 `pause_on_entry`는 호출자가 정한다. breakpoint는 결정 5의 슬롯 키다.
   - 시작이 받아들여지면 live 세션을 만든다(`start_live`).
     - 계획은 **실행 복사본의 CSV 바이트**로 계산한다. 계산은 백그라운드다.
     - breakpoint는 시작 요청에 실제로 보낸 그 슬롯 키 집합이다.
     - 시작 응답에 `debug`가 있으면 바로 `observe_snapshot`으로 넣는다. 없으면 세션은 첫 조회까지 "관측 전"이다.
   - `Session<Live>`는 실행 서비스의 백그라운드 작업이 소유한다. 그렇게 옮길 수 없는 타입이면 우회하지 말고 멈추고 보고한다.
3-1. **T087 값에서 T088 값으로 옮기기**(한 곳)
   - 옮기는 코드는 `hbs_project` 안의 한 모듈이다.
   - **번호**: `DebugNumber`의 토큰을 `Number::from_token`으로 옮긴다. 실패하면 그 관측을 넣지 않고, 원인이 보이는 오류로 그 실행의 스냅샷에 남긴다. 버리거나 0으로 바꾸지 않는다.
   - **이벤트**: `fields`의 `tc`·`sequence`가 둘 다 유효한 정수 토큰일 때만 `LiveEvent.slot`을 채운다. 아니면 None이고 fields·raw는 그대로다.
   - **제어 결과**: 보낸 `ControlRequest`의 `RequestId`로 `observe_control`에 넣는다. 거절의 종류·code·message·원문은 그대로 옮긴다.
   - **terminal**: 조회의 status가 terminal이면 받은 status와 data 원문을 `observe_terminal`로 넣는다.
   - 실행 상태 파일에 디버그 실행이라는 표시가 필요한지는 네가 정한다.
     - 판을 바꾸면 이유를 적고, 판 1·2를 지금처럼 읽는다.
     - 바꾸지 않으면 다시 연 뒤에는 첫 조회의 `debug`로 디버그 실행임을 안다. 그 전에는 정식 실행처럼 보인다는 것을 문서에 적는다.
4. **관측의 시점**
   - 디버그 job이 활성(정지 중 포함)인 동안 지금의 조회 간격(1초, `query_due`)으로 `get_job`을 한다. 정지 중에도 job은 active다(HC-234).
   - **이벤트는 조건이 있을 때만 묻는다.**
     - 조회의 `last_event_seq`가 세션의 `after_seq()`보다 클 때만이다(`Number`의 순서). 빈 시간에 이벤트를 묻지 않는다(PF-4).
     - `after_seq`는 세션이 준 값을 그대로 보낸다. 1을 더하지 않는다.
   - `wait_ms`는 보내지 않는다. 대기형 조회는 열린 질문이다(P1 13절 6).
   - 조회 결과를 세션에 넣는다.
   - **terminal 뒤**: 상태 조회를 멈춘다. 그때 `last_event_seq`가 `after_seq()`보다 크면 이벤트를 한 번 더 읽는다. 세션은 terminal 뒤의 이벤트도 받는다.
   - **세션이 이벤트 묶음을 거절하면**(이음 오류) 그 실행의 이벤트 읽기를 멈추고 원인을 보인다. 다음 조회 때 같은 조건으로 다시 묻는 반복을 만들지 않는다. 상태 조회는 계속한다.
   - 시험은 시험 실행기의 시각으로 진행한다. sleep이 없다.
5. **breakpoint**
   - 호출자(화면)는 지금 문서의 행이나 슬롯을 준다.
   - 행은 **지금 문서의 계획**으로 그 행의 슬롯 키로 옮긴다. 행이 미배치면 옮기지 않고 그 이유를 보인다.
   - 새 슬롯 키 집합으로 세션의 `replace_breakpoints`를 불러 받은 요청을 `SetBreakpoints`로 한 번 보낸다. 세션이 불가라고 하면(`breakpoint_availability`) 보내지 않고 그 이유다.
   - 지금 문서가 실행 복사본과 다르면(편집·저장 뒤) 그 사실을 함께 보인다. 슬롯 키는 지금 계획의 것이고, 실행 스크립트에 없으면 hilbench가 `verified:false`로 답한다.
6. **제어**
   - 화면의 조작(continue, step over, step out, pause)은 세션의 `execute`가 낸 `ControlRequest`만, 그 `control`을 `DebugControl`로 옮겨 한 번 보낸다. 세션이 불가라고 하면 보내지 않고 그 이유다.
   - `ControlRequest`를 송신 큐나 재시도 자료로 다시 쓰지 않는다(접점 8 10.4절).
   - 결과(받아들여짐, 거절과 종류, 결과 불명)를 그 요청의 `RequestId`로 세션에 넣는다. 결과 불명이면 다시 보내지 않는다. 다음 조회가 상태를 알린다.
   - stop은 지금의 취소(`request_cancel`)다. 정지 중 취소도 같다(P1 10절).
7. **스냅샷**
   - 실행 서비스의 스냅샷에 디버그 상태를 더한다:
     - 사용 가능 여부와 이유
     - 디버그 실행이면 세션에서 읽은 것: `position()`, 조작마다 `availability`와 이유, `breakpoint_resolutions()`·`received_breakpoints()`(`verified` 포함)·`breakpoint_difference()`, `events()`와 `dropped_events()`, `last_control()`
     - 옮기기 오류와 이벤트 읽기를 멈춘 원인(결정 3-1, 4)
     - 정지 경과와 한도(받은 값)
     - 마지막 제어 결과
     - 실행 복사본과 지금 문서의 같음 여부
   - 정지 경과를 시계로 늘리지 않는다. 조회 때 받은 값이다.
8. **재연결**
   - 지금의 `reconnect`(같은 workspace, 보관한 job ID로 조회)를 그대로 쓴다.
   - 같은 앱에서 다시 붙으면 live 세션은 그대로이고, 이벤트는 그 세션의 `after_seq()`부터 이어 읽는다.
   - 앱을 다시 열어 세션을 새로 만들면 이벤트를 처음(`after_seq` 0)부터 다시 읽는다(접점 8 10.6절). 세션의 상한(`LIVE_EVENT_LIMIT`)이 메모리를 막는다.
   - 연결이 끊겼다고 정지를 풀거나 job을 끝난 것으로 보지 않는다(P1 8절, 10절).
9. **접점 문서.** `docs\interfaces\hbs_project.md`에 "live 디버그" 절을 더한다. 적을 것: 사용 가능 여부와 이유, 시작, 관측의 시점, breakpoint의 행→슬롯, 제어와 한 번만, 스냅샷, 재연결, 비용, 호출자가 가정하면 안 되는 것
10. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(hilbench 프로세스·재전송·`--mock`), 4절 규칙 3, 8절, 9절
- `docs\contracts\proposals\P1-debug-control.md` 전부, `docs\adr\0001-debugger-plan-replay-and-debug-control.md`
- `docs\contracts\assumed-contract.md` HC-097·HC-168·HC-169·HC-231~HC-235
- `docs\interfaces\hbs_project.md` 9절, 10.6절, 13절, 15.11절
- `docs\interfaces\hbs_hilbench.md` 10절, 13절(T087)
- `docs\interfaces\hbs_debug.md` 10절(T088의 live 방식) 전부
- `docs\architecture\quality-rules.md`: PF-3·PF-4, FB-1, TS-1·TS-6·TS-12
- 조율 폴더 `notes\drafts\M7-debug-split.md`

## 제약

### 수정 가능 경로
- crates/hbs_project/**
- Cargo.lock
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- crates/hbs_project/Cargo.toml (일반 의존에 `hbs_debug = { path = "../hbs_debug" }` 한 줄. 루트 `[workspace.dependencies]`에는 없으므로 경로로 둔다)
- Cargo.lock (hbs_project → hbs_debug 의존 연결. 새 외부 패키지는 없다)
- docs/interfaces/hbs_project.md ("live 디버그" 절을 더한다. 앞 작업이 쓴 절은 그대로)

### 접점
- 쓰는 접점: hilbench 클라이언트(접점 7: 13절), 디버그 백엔드(접점 8: live 방식), 명령 지식 공급(13절), 실행 계획(접점 6)
- 제안할 접점: 접점 2에 live 디버그(더하기)

### 승인된 의존성 변경
- `hbs_project`의 일반 의존에 `hbs_debug`(워크스페이스). 새 외부 패키지는 없다.

### 범위 밖
- 화면(실행 패널, 다이어그램 위의 live 표시)
- `hbs_debug`, `hbs_hilbench`, 대역의 변경
- 관찰 방식(D1), hardware·Batch 디버그, 결과 요약의 디버그 표시(P1 9절)
- 이벤트의 행 잇기(P4)

### 그 밖의 제약
- **포그라운드**(PF-3): 실행 복사본의 계획 계산, 조회·이벤트의 처리, 세션 갱신은 백그라운드다. 포그라운드는 게시와 상태 교체만 한다.
- **조회**(PF-4): 활성 job의 1초 조회와 결정 4의 이벤트 조건 밖에 반복이 없다. 끝난 job이나 연결 없는 때에는 묻지 않는다.
- **숨은 fallback이 없다**(FB-1)
  - 사용 불가를 다른 방식으로 대신하지 않는다.
  - 결과 불명을 성공이나 실패로 바꾸지 않는다.
  - 다른 실행 파일의 capabilities로 판정하지 않는다.
- **기존 동작**: 정식 실행의 시작·조회·취소·기록, 형식 실행, 기존 시험이 그대로다.
- **시험**: 프로세스 없는 시험은 지금 실행 시험의 test-only 상대를 쓴다. 대역 계약 시험은 T087의 디버그 시나리오를 쓴다(대역 실행 파일을 띄움). 실제 hilbench·네트워크·장비·sleep을 쓰지 않는다(TS-6). 상태 폴더와 문서는 `target\` 아래 자기 폴더다(TS-12).
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 표면의 모양과 내부 구조는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 변경은 수정 가능 경로뿐이다. `hbs_project`의 새 일반 의존은 `hbs_debug` 하나다. 기존 공개 서명이 그대로이고 기존 시험이 통과한다.
2. 사용 가능 여부(결정 2): 다음이 각각 다른 이유의 사용 불가다.
   - 지식 없음
   - 실행 파일이 다름
   - 연결 안 됨
   - T087의 사용 불가 이유(capability 없음, `mock` 없음, 도구 없음 등)
   - 문서의 시작 조건
   - 다른 실행의 차단
   - 모두 맞으면 사용 가능이다.
3. 시작: CSV 문서와 형식 문서에서 디버그 실행이 시작되고, live 세션이 실행 복사본의 계획에 묶인다. 시작 결과 셋(시작됨, 거절, 불명)이 각각 지금 기록 규칙대로 남는다.
4. 관측(결정 4)
   - 활성 동안 1초 간격 조회가 세션을 갱신한다.
   - 이벤트는 `last_event_seq`가 `after_seq()`보다 클 때만 조회되고, 보낸 `after_seq`가 세션의 값 그대로다.
   - terminal 뒤에는 상태 조회가 없고, 남은 이벤트를 한 번만 읽는다.
   - 세션이 이벤트 묶음을 거절하면 그 뒤 이벤트 조회가 없고 원인이 스냅샷에 있다.
   - 시험 실행기의 시각으로 확인한다.
4-1. 옮기기(결정 3-1)
   - 시작 응답의 `debug`가 생성 직후 세션에 들어간다.
   - 제어 결과가 그 요청의 `RequestId`로 들어간다.
   - 슬롯 필드가 정수 토큰이 아닌 이벤트는 slot 없이 원문으로 들어간다.
   - 옮길 수 없는 번호는 그 관측이 들어가지 않고 원인이 스냅샷에 있다(손으로 쓴 관측으로 시험).
5. 대역 계약 시험(T087의 시나리오)
   - 진입 정지 → step over → continue → 다음 breakpoint → pause 예약 → 끝까지가 스냅샷에 차례로 보인다.
   - 이벤트가 이어 붙는다.
6. breakpoint(결정 5)
   - 지금 문서의 Action 행이 그 슬롯 키로 옮겨져 한 번 보내진다.
   - 미배치 행은 보내지 않고 이유가 보인다.
   - 실행 복사본과 지금 문서가 다르면 그 사실이 보인다.
   - `verified:false`가 스냅샷에 보인다.
7. 제어(결정 6)
   - 세션이 불가라고 한 조작은 보내지 않는다.
   - 결과 불명 뒤에 같은 제어가 다시 가지 않는다.
   - stop은 기존 취소로 한 번 간다.
8. 재연결
   - 같은 앱에서 다시 붙은 뒤 보관한 job으로 조회하고, 이벤트를 세션의 `after_seq()`부터 이어 읽는다.
   - 실행 서비스를 다시 열어 세션을 새로 만든 경우는 이벤트를 처음부터 다시 읽는다.
   - 연결이 끊긴 동안 정지가 풀린 것으로 보이지 않는다.
9. 스냅샷(결정 7)의 항목이 모두 있다. 정지 경과는 받은 값이다.
10. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 대역 시험의 통과가 실제 hilbench 연동이라고 쓰지 않는다(P1 12절).
- 경계 정지가 판정에 영향이 없다고 쓰지 않는다(P1 13절 1).
- 1초 조회가 hilbench가 권하는 간격이라고 쓰지 않는다(Q-58).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T090-debug-model\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T090-debug-model\brief.md`
- 창의 마지막 줄: `REPORT T090 r1 <커밋> gate=PASS|FAIL`
