# T088 live 디버그 세션(M7 D2): 계획 재생과 같은 세션 모델에 live 방식 (`hbs_debug`, 접점 8 바꾸기)
- task: T088-debug-live | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T088-debug-live | base: main@ac510cf6b58291b7ff0364f3efb69ba510e1534a | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준 main에는 T087(P1 mock 디버그 클라이언트, 접점 7 문서 13절)이 있어야 한다. 이 초안은 T087 브랜치 `ec56490`의 접점 문서와 대조했다. 나눔의 배경은 조율 폴더 `notes\drafts\M7-debug-split.md`의 D2다. 모델 계층의 연결(D6)은 같은 폴더의 `M7-D6-brief.md`다.

## 문제

1. **디버그 세션은 계획 재생만 안다**(DBG-1·DBG-2, ADR 0001).
   - `hbs_debug`(T019)의 `Session`은 방식 `PlanReplay`, 출처 `Plan`, 진행 단위 `Command`뿐이다.
   - live 제어의 정지 위치, 정지 순번, 조작 가능 여부, breakpoint를 같은 세션 모델로 다룰 곳이 없다(접점 8 문서 8절 "다음 방식이 들어오는 자리").
2. **live는 계획 재생과 다르다**(P1 2절·12절)
   - 정지는 슬롯 경계(슬롯 시작 전)뿐이다. 명령 단위로 서지 않는다.
   - 위치는 hilbench가 준 상태와 이벤트에서 온다. 계획에서 만들지 않는다.
   - 제어는 요청이고, 위치는 다음 관측에서 바뀐다.
   - 같은 정지에 두 번 진행하지 않게 정지 순번을 함께 보낸다.
3. **지금 표면**(main의 코드와 T087 브랜치의 접점 문서와 대조했다)
   - **`hbs_debug`**(접점 8)
     - `Session::start(Arc<Plan>, Revision, &Breakpoints)`, `mode`, `progress_unit`, `state`, `position`, `availability(Operation)`, `execute(Operation)`
     - `Breakpoints`(행 ID 집합), `breakpoint_resolutions`(행 → 위치. 거친 해소 `CoarseReason`)
     - `Unavailable`
     - `Source::Plan`, `Mode::PlanReplay`, `ProgressUnit::Command`, `Location::{SlotBoundary, Command, SlotEnd, PlanEnd}`
     - 일반 의존은 `hbs_plan`·`hbs_doc`·`hbs_catalog`뿐이다(gate의 순수 계층 행). **`hbs_hilbench`에 의존할 수 없다**(`AGENTS.md` 4절 규칙 1).
     - 지금 `hbs_debug`를 쓰는 패키지는 없다.
   - **T087 클라이언트**(접점 7 문서 13절, 브랜치 `ec56490`)
     - 조회의 `DebugSnapshot`: schema, state(Running/Paused/Other), pause_seq, reason, next_slot, paused_ms, max_pause_ms, pending_stop, breakpoints(tc·sequence·verified), last_event_seq, 원문
     - 제어 `DebugControl::{Continue(pause_seq), Step(pause_seq, Slot/Tc), Pause, SetBreakpoints(목록)}`
     - 제어 결과 `DebugControlOutcome::{Accepted, Rejected(StalePause/NotPaused/NotEnabled/UnsupportedMode/Other), Unknown}`
     - 이벤트 `DebugEvent`: seq, t_ms, kind(알려진 enum/Other), fields 원문, source_line 원문
     - 번호는 `DebugNumber`(기계 정수로 줄이지 않는 10진 토큰)다.
   - **계획**(`hbs_plan`): `SlotKey { tc: u64, sequence: u64 }`, `known_slots`, `order.gaps`

정해진 것(다시 정하지 않는다)
- **하나의 세션 모델, 방식 셋**(계획 5.4, ADR 0001). 이 작업은 셋째(live)다. 관찰(D1, M6)은 이 작업에 없다.
- **live 정지는 슬롯 경계뿐이다**(P1 2절 원칙 1). 명령 위치를 만들지 않는다. 이벤트는 관찰이다.
- **출처를 섞지 않는다**(`AGENTS.md` 2절 4, DBG-3). live 위치는 계획 위치가 아니다.
- **흉내 내지 않는다**(P1 12절). 계획 재생으로 live 정지를 대신하지 않는다.
- **순수 계층이다**(`AGENTS.md` 4절 규칙 1). 파일·프로세스·네트워크·시계가 없다.

## 목표

1. `Session`에 live 방식이 생긴다. 계획 재생과 같은 방식·가능 여부·출처·breakpoint 해소의 계약 위에 있다.
2. live 세션은 호출자가 주는 관측(디버그 상태, 이벤트, 제어 결과)으로 상태를 바꾸고, 보낼 제어 요청을 정한다. 스스로 IO를 하지 않는다.
3. 행 breakpoint가 슬롯 단위로만 해소된다는 사실이 해소 결과에 보인다.

## 매니저 결정

1. **나눔**
   - 이 작업은 `hbs_debug`만이다. 모델의 연결(시작, 조회 시점, 요청 보내기, 실행 복사본)은 D6다.
   - 화면은 뒤다.
2. **입력과 출력의 타입은 `hbs_debug`의 것이다.** 이 모듈은 `hbs_hilbench`를 모른다. 그래서:
   - **관측 입력**(호출자가 T087의 값에서 옮겨 준다)
     - 디버그 상태: state, 정지 순번, 정지 이유, 재개할 슬롯, 정지 경과와 한도, 예약된 정지, 받은 breakpoint와 그 맞음, 마지막 이벤트 순번
     - 이벤트 목록
     - job의 끝(terminal)과 그 원문
     - 제어 결과(받아들여짐, 거절과 그 종류, 결과 불명)
   - **출력**: 보낼 제어 요청(Continue, Step slot/tc, Pause, SetBreakpoints. 정지 순번 포함)
   - 모르는 state·reason·kind·거절 종류는 원문으로 받아 보존한다. 정지·실행으로 읽지 않는다.
   - **번호**
     - 정지 순번은 받은 10진 토큰 그대로 보관하고, 요청에 그대로 돌려준다. 산술을 하지 않는다.
     - 슬롯 번호는 계획의 `SlotKey`(u64)와 맞을 때만 계획 슬롯이다. u64를 넘거나 계획에 없으면 "실행 계획에 없는 슬롯(원문)"이다.
3. **세션의 묶임**
   - live 세션은 **실행에 쓴 CSV의 계획**(실행 복사본의 계획)과 job 하나에 묶인다. 그 계획은 호출자가 실행 복사본의 바이트로 만들어 준다.
   - 편집기의 revision으로 낡지 않는다. 실행은 그 복사본으로 계속된다.
   - 지금 문서와 실행 복사본이 다르다는 표시는 D6가 한다.
4. **위치**(출처 live)
   - 정지 중이면 재개할 슬롯의 슬롯 경계다. 그 슬롯이 실행 계획에 없으면 원문과 함께 "계획에 없는 슬롯"이다.
   - 실행 중이면 마지막 `slot_started`의 슬롯이고, 그 슬롯이 끝났으면 "슬롯 사이"다. 이벤트가 없으면 "실행 중, 위치 모름"이다. 명령 위치는 만들지 않는다.
   - 끝났으면 끝이다. 받은 terminal 원문을 보존한다.
   - 위치에는 그 근거(어느 관측의 어느 값인지)가 붙는다.
5. **조작과 가능 여부**(계획 재생의 조작 표에 live 열을 더한다)
   | 조작 | live에서 |
   |---|---|
   | continue | 정지 중일 때만. Continue(지금 정지 순번) |
   | step over | 정지 중일 때만. Step(slot) |
   | step out | 정지 중일 때만. Step(tc) |
   | step in | 늘 불가. 이유 "live 정지는 슬롯 경계뿐"(P1 2절) |
   | pause | 실행 중일 때만. 이미 예약됐으면 그 사실과 함께 불가 |
   | breakpoint 바꾸기 | 실행 중과 정지 중 모두. SetBreakpoints(전체 목록) |
   | stop | 세션 쪽 요청은 없다. 취소는 모델이 기존 취소로 한다(D6). 세션은 그 사실을 이유로 보인다 |
   - **같은 정지에 두 번 진행하지 않는다.**
     - continue·step 요청을 내보낸 뒤에는 그 정지 순번으로 다시 내보내지 않는다.
     - 결과가 받아들여짐이거나, 관측에서 정지 순번이 늘었거나 실행 중이 되면 다음 조작이 열린다.
   - **결과 불명**이면 "결과 불명: 상태 조회로 확인"이다. 다음 관측이 오기 전에는 진행 조작이 열리지 않는다. 다시 보내지 않는다(P1 10절).
   - **거절** `stale_pause`면 그 정지는 지난 것이다. 다음 관측을 기다린다.
   - 가능 여부 조회는 상태를 바꾸지 않는다. 불가능한 조작은 같은 이유를 돌려준다(지금 규칙).
6. **breakpoint는 슬롯 키다**
   - **왜 행이 아닌가.** 실행 계획은 실행 복사본의 바이트로 새로 읽은 문서이고, 그 RowId는 편집기의 RowId와 견줄 수 없다(접점 1 문서 6.4). P1의 breakpoint도 (TC#, Sequence)다(P1 4절).
   - live 세션은 호출자가 주는 **슬롯 키 집합**을 받는다. 행을 슬롯으로 옮기는 일은 호출자(D6)가 지금 문서의 계획으로 한다.
   - **해소**: 슬롯 키가 실행 계획의 알려진 슬롯이면 그 슬롯 경계다. 아니면 미해소이고 이유는 "실행 복사본에 없는 슬롯"이다.
   - **행 단위가 없다는 것을 숨기지 않는다.** 계획 재생의 행 해소와 달리 live는 늘 슬롯 경계에 선다. 그 사실을 해소 결과의 이유로 보인다.
   - 보낼 breakpoint 목록은 해소된 슬롯 키다. 미해소도 버리지 않고 보낸다(hilbench가 `verified:false`로 답한다). 순서·중복 규칙은 네가 정해 적는다.
   - 받은 breakpoint의 `verified`는 해소와 따로 보인다. `verified:false`는 "hilbench가 실행 스크립트에서 그 슬롯을 찾지 못함"이다.
   - 세션이 보낸 목록과 받은 목록이 다르면 그 차이를 보인다.
7. **이벤트 기록**
   - 받은 이벤트를 순번대로 이어 붙인다. 다음 조회의 `after_seq`는 세션이 알려 준다.
   - **응답 사이의 이음**
     - 앞 응답의 마지막 순번 다음부터가 아니면 받지 않는다. 원인이 보이는 오류다. 응답 안의 이음은 클라이언트가 이미 검사한다.
     - 같은 순번을 다시 받으면 무시하지 않고 오류다.
   - 메모리의 상한: 최근 N개를 두고, 앞에서 버린 수를 센다. N은 코드 상수이고 근거를 주석에 둔다(ST-3).
   - 이벤트를 판정이나 계획 위치로 바꾸지 않는다. `source_line`은 원문이고 행으로 잇지 않는다(P4).
8. **시간**
   - 정지 경과와 한도는 받은 값 그대로다. 세션이 시간을 재거나 남은 시간을 계산하지 않는다.
   - `t_ms`는 받은 값이고 TIMING과 같은 시계로 보지 않는다.
9. **표면의 변경**
   - 접점 8 문서 8절대로 `Mode`·`Source`·`ProgressUnit`·`Location`·결과 타입에 live 값을 더하는 것은 공개 표면의 변경이다. 지금 쓰는 패키지가 없으므로 이 작업에서 바꾼다.
   - 계획 재생의 동작과 그 시험은 그대로다.
   - 생성자를 나눌지(계획 재생과 live) 한 생성자에 방식을 줄지는 네가 정해 문서에 적는다.
10. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 4절 규칙 1, 8절, 9절
- `docs\adr\0001-debugger-plan-replay-and-debug-control.md`, `docs\contracts\proposals\P1-debug-control.md` 전부
- `docs\spec\requirements.md` DBG-1~DBG-3, AC-3.5
- `docs\spec\ux.md` 7절(디버거)
- `docs\contracts\assumed-contract.md` HC-073·HC-178·HC-181, HC-231~HC-235
- `docs\interfaces\hbs_debug.md` 전부
- `docs\interfaces\hbs_hilbench.md` 13절(T087)
- `docs\interfaces\hbs_plan.md` 2·4절(순서와 gap)
- `docs\architecture\quality-rules.md`: ST-3, FB-1, TS-1·TS-5·TS-6
- 조율 폴더 `notes\drafts\M7-debug-split.md`

## 제약

### 수정 가능 경로
- crates/hbs_debug/**
- docs/interfaces/hbs_debug.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_debug.md (live 방식의 절을 더하고 1·8절을 바뀐 사실에 맞게 고친다)

### 접점
- 쓰는 접점: 실행 계획(접점 6), 문서(접점 1: RowId)
- 제안할 접점: 접점 8에 live 방식(바꾸기. 지금 쓰는 패키지 없음)

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다. `hbs_hilbench`에 의존하지 않는다.

### 범위 밖
- 모델 계층의 연결과 조회 시점(D6), 화면
- 관찰 방식(D1, M6)
- 이벤트의 행 잇기(P4), 결과 요약의 디버그 표시
- hardware·Batch

### 그 밖의 제약
- **순수 계층**: 파일·프로세스·네트워크·시계·환경 변수가 없다.
- **숨은 보정이 없다**(FB-1)
  - 결과 불명을 성공이나 실패로 바꾸지 않는다.
  - 모르는 상태를 정지·실행으로 읽지 않는다.
  - 계획에 없는 슬롯을 가까운 슬롯으로 고치지 않는다.
- **시험**: 관측은 손으로 쓴 값이다. 기대값은 P1과 HC 행에서 손으로 정한다(TS-5). 계획 재생의 기존 시험이 그대로 통과한다.
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 표면의 모양과 내부 구조는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 변경은 `crates/hbs_debug/**`와 접점 8 문서뿐이다. 일반 의존이 그대로다(`hbs_hilbench` 없음). 계획 재생의 기존 시험이 통과한다.
2. 위치(결정 4): 다음이 각각 출처 live이고 근거와 함께 보인다. 명령 위치가 없다.
   - 진입 정지
   - breakpoint 정지
   - 계획에 없는 재개 슬롯
   - 실행 중 마지막 `slot_started`
   - 슬롯 사이
   - 위치 모름
   - 끝(terminal 원문)
3. 조작(결정 5)
   - 정지 중: continue·step over·step out이 정지 순번을 가진 요청이 된다.
   - 실행 중: pause가 요청이 된다.
   - step in은 늘 불가이고 이유가 보인다.
   - breakpoint 바꾸기는 두 상태 모두에서 된다.
4. 한 번만(결정 5)
   - continue를 내보낸 뒤 같은 정지 순번으로 다시 내보낼 수 없다.
   - 결과 불명 뒤에는 다음 관측 전에 진행 조작이 없다.
   - `stale_pause` 거절 뒤에 새 관측으로 다시 열린다.
5. breakpoint(결정 6)
   - 실행 계획에 있는 슬롯 키는 그 슬롯 경계로, 없는 키는 "실행 복사본에 없는 슬롯"으로 해소된다. live는 슬롯 경계에서만 선다는 이유가 붙는다.
   - 보낼 목록에 미해소 키도 든다.
   - 받은 `verified:false`와 보낸·받은 목록의 차이가 보인다.
6. 이벤트(결정 7)
   - 응답 사이가 이어지면 붙고, `after_seq`가 다음 값이다.
   - 건너뛰거나 겹친 응답은 오류다.
   - 상한을 넘으면 버린 수가 센다.
   - 모르는 kind와 `source_line`이 원문이다.
7. 시간·번호: 정지 경과와 한도, `t_ms`가 받은 값 그대로다. u64를 넘는 슬롯 번호가 "계획에 없는 슬롯"이고, 정지 순번 토큰이 요청에 그대로 돌아간다.
8. 접점 8 문서에 live 절이 있다: 입력과 출력의 타입, 묶임, 위치, 조작 표의 live 열, 한 번만의 규칙, breakpoint 해소, 이벤트 기록, 호출자가 가정하면 안 되는 것.
9. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- live 정지가 판정에 영향이 없다고 쓰지 않는다(P1 13절 1).
- 이벤트 순서가 실제 명령 실행 순서와 같다고 확인됐다고 쓰지 않는다. 받은 것은 제안 계약이다(HC-235).
- 대역의 상태 기계가 실제 실행기의 동작이라고 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T088-debug-live\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T088-debug-live\brief.md`
- 창의 마지막 줄: `REPORT T088 r1 <커밋> gate=PASS|FAIL`
