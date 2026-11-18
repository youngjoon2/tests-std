# T115 M6 실행 패널 1차(M6-1): 시작·기록·취소·관찰 멈춤·해소·다시 관찰 (`hbs_view_run`)
- task: T115-run-panel | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T115-run-panel | base: main@298fc41090bcfd9f28e0ca3d4b52f8105cd19e23 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체
- 매니저(08:2x): 기준 main 298fc41은 초안이 대조한 dd2cafe에 T112(`hbs_view_slot`), CPU 묶음 풀기(`ops\env.ps1`), T114(C2: `hbs_view_connection`, `hbstudio`, `hbs_view_problems`, `hbs_project`의 connection·inspection에 사람 문구 더하기)를 더한 것이다. 실행 조작 서비스(22절)와 그 fixture는 바뀌지 않았다(매니저 확인). T113(dev-a, rebase 중)도 members와 lock에 새 패키지를 더한다. 나중에 병합하는 쪽이 rebase로 맞춘다.

**나눔.** 실행 패널은 둘로 나눈다. 이 문서는 첫째다.
- **M6-1(이 작업, 뷰만)**
  - 시작(사용 가능 여부, 확정 입력 셋)
  - 기록 목록, 진행 원문 값, 조작 대기 표시
  - 취소 한 번, 관찰 멈춤, 해소, 보관 job 다시 관찰
  - 기록마다 요약 단계의 문구와 "MCP mock 결과(실장비 결과 아님)"
- **M6-2(뒤, 모델 문구 더하기 포함)**: 결과 단계 화면
  - T101의 다섯 단계를 문서 05 §5 순서로
  - RESULT 파일 고르기·다시 읽기·다시 잇기
  - 실패에서 실행 당시 행과 증거로 이동
  - 결과 이유(`ResultReason` 등)에는 지금 사람 문구가 없어서(문제 3), M6-2가 모델에 더한 뒤 화면을 만든다.
- **조립 4차**: 실행 파일 등록, 실행 조작 서비스 만들기(대화 패널과 함께)

기준은 main dd2cafe(T111 병합)다. 이 초안은 그 코드로 대조했다(`reviewer.md` 2절).
- **표면**: 기대는 표면을 코드로 확인했다(문제 2). 화면이 쓸 갈래와 사람 문구가 모두 `run_control`에 준비되어 있다. 그래서 모델을 바꾸지 않는다.
- **의존**: 새 패키지의 일반 의존은 gpui·`hbs_ui`·`hbs_project`, dev 의존은 gpui `test-support`·`gpui_platform`(견본)·`futures`다. 공유 fixture가 `futures`를 쓴다(승인된 의존성 변경).
- **경로 밖 시험**: 새 패키지 하나라 경로 밖 시험이 단정하는 동작을 바꾸지 않는다.
- **겹침**
  - T113(새 `hbs_view_conversation`, `hbs_project` conversation, 17절), T114(새 `hbs_view_connection`, `hbstudio`, `hbs_view_problems`, `hbs_project` connection·inspection, 19·21절)와 코드 파일이 겹치지 않는다.
  - 셋 다 워크스페이스 `Cargo.toml` members와 `Cargo.lock`에 새 패키지를 더한다. 서로 다른 패키지 항목이라 함께 진행한다(사용자 결정 13:2x). 나중에 병합되는 쪽이 그 줄의 차례만 맞춘다.
  - 접점 문서는 고치지 않는다(생성 함수는 패키지 README와 보고서에 적는다).

## 문제

1. **실행 조작 모델은 있지만 화면이 없다**
   - T111의 `RunControlService`(접점 2 문서 22절)는 다음을 소유한다.
     - 지금 보이는 저장 CSV의 mock 실행 시작
     - 조회 예약, 취소 한 번, 관찰 멈춤, 해소, 현재 세션에서 보관 job 다시 관찰
   - 그 상태를 그릴 화면이 없다. 요구: RUN-1~5, `roadmap.md` M6, 문서 04 §3·§5·§6, 문서 05 §4
2. **지금 표면**(main dd2cafe와 대조했다)
   - **생성**: `RunControlService::new(workspace, connection, cx)`. 조립부가 하나를 만들어 보관한다(22.1절). 패널은 이 엔터티를 받아 observe한다.
   - **읽기**: `snapshot() -> &Arc<ControlSnapshot>`
     - `ControlSnapshot`
       - `start: Availability`
       - `records: Vec<RecordView>`
       - `operations: Vec<ActionProgress { action, phase: Queued/Waiting/Applying, description }>`
       - `next_query_at`, `sampled_at`
       - `failure: Option<Rejection>`
       - `integration_notice`("연동 미검증"), `result_notice`("MCP mock 결과(실장비 결과 아님)")
     - `Availability = Result<(), Rejection>`. `Rejection { kind: UnavailableKind, description: String, original }`
       - `UnavailableKind`: Checking, NoDocument, AuthoringDocument, NotConnected, ConnectionBusy, Unsaved, ExternalChange, RetainedRun, StartTool, Storage, InProgress, MissingRun, NoJob, AlreadyCancelled, Terminal, AlreadyWatching, NotWatching, ServiceClosed, Other
     - `RecordView`(22.5절)
       - 상태와 문구 쌍
         - `start: StartDisplay` / `start_text`
         - `job_class: JobClass` / `job_status: Option<String>` / `job_text`
         - `observation: ObservationDisplay` / `observation_text`
         - `cancel: CancelDisplay` / `cancel_text`
         - `summary: SummaryDisplay` / `summary_text`
       - 조회: `last_query_at`·`last_query_elapsed`·`query_text`
       - `progress: ProgressValues { progress, phase, current_tc, current_sequence }`: 원문 문자열 또는 None
       - `actions: RecordActions { cancel, resume, stop, forget }`: 각 `Availability`
       - `result: Arc<RunResult>`(T101)
   - **동작**: `start(ConfirmedInputs, cx)`, `cancel(id)`, `stop_observing()`, `forget(id)`, `resume_observing(id)`, `refresh_availability()` → `Availability`
     - `Ok`는 큐에 넣었다는 뜻뿐이다(22.2절).
     - `ConfirmedInputs { bench_config: Option<PathBuf>, elf_path: Option<PathBuf>, report: Option<String> }`: 사용자 확정 값만 넣는다. None은 주지 않은 것이다.
     - script는 서비스가 지금 Workspace의 게시된 CSV 경로를 쓴다. 화면이 고르지 않는다.
   - **시각**: 경과 값은 게시 때의 값이다. 유휴 상태에서 시간을 갱신하는 타이머가 없다(22.5절).
   - **공유 fixture** `crates\hbs_project\fixtures\run_control.rs`
     - `Peer`의 reply/hold, `Harness`의 project/open/connect/ready/start/cancel/stop/forget/resume/advance/refresh/running
     - 손으로 쓴 MCP 응답 JSON이 공개 decode를 지난다.
     - `hbs_rpc`·`hbs_hilbench` 글자가 없다. `futures`(FutureExt, oneshot, BoxFuture)를 쓰고 `connection.rs` fixture를 `#[path]`로 넣는다.
     - `#![cfg(test)]`라 견본에서는 쓸 수 없다. 견본은 공개 `run::backend::Backend`로 메모리 상대를 직접 둔다(21.6절: trait가 쓰는 타입은 backend 모듈에서 다시 내보냄).
3. **결과 단계의 사람 문구가 없다**(M6-2로 넘기는 이유)
   - `RunResult::stages()`의 다섯 단계와 `ResultReason`(열일곱 갈래), `SummaryAbsence`, `ResultFileState`, `JobClass`에 Display나 준비된 문구가 없다(main에서 확인).
   - 그 안에 `FileError`, 요약 한계, 사용 불가 내용 같은 IO 유래 값이 있다. 이 작업은 뷰만이고 화면이 IO 유래 값을 Debug로 보이지 않으므로(C2 결정 3), 단계 화면은 M6-2로 넘긴다.
   - 이 작업은 기록의 `summary_text`와 `result_notice`만 보인다.

정해진 것(22절, 결정 기록 55. 다시 정하지 않는다)
- 시작·취소는 사용자 동작마다 한 번이다. 응답 유실은 결과 불명이고 다시 보내지 않는다(I7).
- 취소 수락(`CancelDisplay::Accepted`)은 취소됨이 아니다. 끝은 terminal 조회로만 본다(HC-222).
- 끊김은 job의 끝이 아니다(HC-097). 자동 연결·자동 재연결·자동 재시작이 없다.
- `ok:true`·Started·`passed`·빈 이유를 TC PASS로 쓰지 않는다. `progress=100`과 `reporting`은 완료가 아니다(문서 04 §5).
- 선택 입력의 None을 예시값·빈 문자열·0으로 채우지 않는다(HC-217).
- 결과는 "MCP mock 결과(실장비 결과 아님)"다(RUN-4, 문서 05 §4).

## 목표

1. 사용자가 보이는 저장 CSV를 mock으로 실행하고, 진행 원문과 상태를 보고, 한 번 취소하고, 관찰을 멈추거나 기록을 해소하고, 앱을 다시 켠 뒤 보관 job을 다시 관찰할 수 있다.
2. 할 수 없는 동작은 이유와 함께 비활성이다.
3. 화면은 모델이 정의한 갈래와 준비된 문구만 쓰고, 상태를 추정하거나 값을 고치지 않는다.

## 매니저 결정

1. **나눔**
   - 이 작업: 새 뷰 패키지 `hbs_view_run`(이름을 바꾸면 경로 줄도 함께 바꿔 보고), 그 시험·견본·README
   - 모델(`hbs_project`), 실행 파일, 다른 뷰, 키트, 셸은 바꾸지 않는다.
   - 결과 단계 화면(M6-2)과 조립 4차는 다른 작업이다. 모자라면 멈추고 보고한다.
2. **생성 함수**
   - 조립이 한 줄로 쓸 공개 생성 함수를 둔다: 그 창의 Workspace, `Entity<RunControlService>`, 모양 객체를 받는다.
   - 뷰가 실행 조작 서비스·연결 서비스를 만들지 않는다. 생성자·render에서 키를 등록하지 않는다.
   - 앱 단축키는 두지 않는다. 패널 안의 Tab·Enter·Space로 모두 닿는다. 디버거 예약 키(F5·F6·F9·F10·F11)와 셸 키를 쓰지 않는다.
3. **문구의 출처**(C2 결정 3과 같은 원칙)
   - 갈래 가르기는 `run_control`의 enum만이다: `UnavailableKind`, `StartDisplay`, `ObservationDisplay`, `CancelDisplay`, `SummaryDisplay`, `JobClass`, `Action`, `ActionPhase`.
   - 보이는 글은 준비된 문구(`*_text`, `Rejection.description`, `ActionProgress.description`, 두 notice)와 진행 원문 값이다.
   - `Rejection.original`(RunError), `RecordView.result`의 안쪽, IO 유래 타입을 가르거나 `{:?}`로 보이지 않는다.
4. **시작 자리**
   - 실행 대상: 지금 보이는 문서의 경로를 읽기 전용으로 보인다. 화면이 대상을 고르지 않는다.
   - 사용 가능 여부: `snapshot().start`가 확인 중·가능·사용 불가(description)다. 사용 불가 중 연결이 이유(NotConnected·ConnectionBusy)면 "상태 표시줄의 hilbench 항목에서 연결" 안내를 둔다. 연결 뷰를 참조하지 않고 글 안내만 둔다.
   - **확정 입력 셋**(bench_config, elf_path, report)
     - 처음에는 모두 비어 있다(미리 채우지 않음).
     - 각 칸은 Enter로 확정해야 그 값이 쓰인다. 확정한 값과 쓰는 중인 글을 구분해 보인다.
     - 확정을 지우면 None이다.
     - 경로 칸에 OS 경로 고르기 대화상자를 둘지는 네가 정한다. 둔다면 고른 경로도 확정 값으로만 쓰인다. 화면은 파일이 있는지 읽지 않는다(IO 없음).
     - 빈 글을 확정하면 None과 Some("") 가운데 무엇으로 할지 정해 적는다. report는 문자열이고 경로 둘은 경로다.
   - "실행"은 그때의 확정 값으로 `start(ConfirmedInputs)`를 한 번 부른다. 즉시 거절은 description을 바로 보인다. 진행 중에는 InProgress 이유로 비활성이다.
   - "조건 다시 확인"은 `refresh_availability`다(바깥 변경은 저절로 감지되지 않는다, 22.2절).
   - 저장을 대신하지 않는다. Unsaved면 그 이유뿐이다.
5. **기록 목록**
   - 가상 목록이다. 최근 기록이 위인지 아래인지는 네가 정해 적는다.
   - 기록마다 보이는 것
     - 시작·job·관찰·조회·취소·요약의 문구
     - job status 원문(`job_status`)
     - 마지막 조회의 경과(게시 때 값)
     - 진행 원문 값 넷: 각각 원문 그대로, None이면 "제공 안 됨". 숫자 토큰·앞자리 0을 고치지 않는다. 진행 막대나 백분율 그림을 그리지 않는다(완료로 읽히지 않게).
     - `result_notice`
   - **동작 단추**(취소·다시 관찰·관찰 멈춤·해소)
     - 기록의 `actions`대로 가능하면 활성, 아니면 비활성과 그 description이다.
     - 누르면 해당 메서드를 한 번 부른다.
     - 해소는 "기록에서 지움(원격 취소 아님)" 설명과 함께 둔다. 같은 클릭으로 바로 지울지 확인을 거칠지는 네가 정한다. 확인은 패널 안 단추로 하고 OS 대화상자를 쓰지 않는다.
   - **조작 대기**
     - `operations`의 description을 보인다(예: "조회 응답을 기다리는 중", "실행 큐에서 기다리는 중").
     - `next_query_at`이 있으면 "다음 조회 예약 있음", 없으면 예약 없음이다.
     - 남은 시간을 세는 타이머를 화면이 만들지 않는다(PF-4, 22.5절).
   - **마지막 오류**: `failure`의 description
6. **안내**: 패널 머리에 `integration_notice`(연동 미검증)와 "MCP mock 결과(실장비 결과 아님)"가 늘 보인다.
7. **비용**: render에 IO·정렬·문구 만들기가 없다(PF-1). 기록 목록은 보이는 범위에 비례한다(PF-2).
8. **견본**: `examples\` 아래 견본 하나를 둔다(T100·T104·T113 견본의 꼴).
   - 공개 `Backend`로 만든 메모리 상대와 손으로 쓴 MCP 응답 JSON(공개 decode 통과)으로 장면을 메뉴로 고른다
     - 연결 안 됨, 시작 가능
     - 시작됨→active→terminal, busy, 시작 결과 불명
     - 조회 응답 대기, 취소 수락→terminal cancelled, 취소 결과 불명
     - 찾지 못함, 관찰 멈춤, 해소
     - 보관 기록 복원 뒤 다시 관찰
     - 저장 안 됨, 형식 문서
   - 창 제목과 패널 머리에 "가짜 자료"를 보인다.
   - 실제 hilbench·대역 실행 파일·사용자 설정·실제 Local AppData를 쓰지 않는다. 자리는 견본 실행 파일 옆의 새 폴더다. 프로젝트 폴더와 상태 폴더를 따로 둔다(9.3절).
   - 시각은 견본의 단추로 앞으로 보낼지(가짜 시각) 실제 1초 조회를 쓸지 네가 정해 적는다. 실제 조회도 메모리 상대에만 간다.
9. **담당과 리뷰.** 담당은 dev-b다. 리뷰는 reviewer-hbstudio-3(담당의 짝)이고 깊이는 전체다(한 번만 보내기·결과 불명·PASS 금지의 정직성 규칙). 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(hilbench·`--mock`·재전송·강제 종료 금지, 창·입력 금지), 4절 규칙 4, 8절, 9절
- `docs\04_CLI_MCP_연동_핵심.md` §3·§5·§6, `docs\05_HW_설정과_결과_핵심.md` §4·§5
- `docs\spec\requirements.md` RUN-1~5, `docs\spec\ux.md` 2절(패널 표의 실행·디버그), 3절(고정 어휘), `docs\roadmap.md` M6
- `docs\architecture\quality-rules.md` PF-1·PF-2·PF-4, FB-2·FB-5, TS-1·TS-12
- `docs\interfaces\hbs_project.md` 22절 전부, 9.2절, 20절(결과 단계. M6-2의 배경), 21절(연결 상태)
- `docs\contracts\assumed-contract.md` HC-097·HC-169·HC-215~224
- 조율 폴더 `notes\drafts\M6-run-control-brief.md`, `notes\drafts\C2-connect-ui-brief.md`(결정 3), `tasks\T111-run-control\`의 마지막 보고서와 리뷰
- `crates\hbs_project\src\run_control.rs`, `fixtures\run_control.rs`, `tests\run_control_consumer.rs`, `src\run\backend.rs`
- `crates\hbs_view_problems\`(새 뷰 패키지·견본의 꼴)

## 제약

### 수정 가능 경로
- crates/hbs_view_run/**
- Cargo.toml
- Cargo.lock

### 이번에 허용하는 보호 경로
- crates/hbs_view_run/Cargo.toml (새 패키지의 매니페스트)
- Cargo.toml (워크스페이스 members에 새 패키지 한 줄)
- Cargo.lock (새 패키지 항목만. 새 외부 패키지는 없다)

### 접점
- 쓰는 접점: 접점 2(실행 조작 22절, 연결 상태 21절, 결과의 안내 20절), 위젯 키트(접점 3: 입력·단추·가상 목록·툴팁·키 등록 의무)
- 제안할 접점: 없다. 실행 패널의 생성 함수는 패키지 README와 보고서에 적는다. 조립 4차가 쓴다

### 승인된 의존성 변경
- **새 패키지 `hbs_view_run`**
  - 일반 의존: gpui, `hbs_ui`, `hbs_project`(경로 의존)
  - dev 의존: gpui `test-support`, `gpui_platform`(견본의 실제 창), `futures`(=0.3.34, 기본 기능 없이 `std`·`async-await`·`executor`)
  - `[[example]]` 하나(`test = true`)
  - 대조한 꼴은 main의 `hbs_view_problems` 매니페스트다(같은 dev 의존과 견본 줄).
  - gate가 뷰에서 순수 계층·`hbs_project`·`hbs_ui`·`hbs_shell`로의 의존을 허용한다. `hbs_rpc`·`hbs_hilbench`에는 의존하지 않는다.
- 공유 fixture `run_control.rs`가 `futures`(FutureExt, oneshot, BoxFuture)를 쓴다. `dependencies.md` futures 행이 UI 패키지의 시험·견본 dev 의존을 허용한다(결정 기록 54).
- 견본의 메모리 상대가 `futures`를 쓰면 같은 dev 의존이다. 새 외부 패키지는 없다. `hbstudio`의 매니페스트는 바꾸지 않는다(조립 4차).

### 범위 밖
- 결과 단계 화면, RESULT 고르기·다시 읽기·다시 잇기, 행·증거로 이동, 결과 이유의 모델 문구(M6-2)
- live 위치를 다이어그램·슬롯에 표시, 디버그 조작(M7), 형식 원천 실행, hardware·Batch·Flash·준비 인자
- 실행 파일 등록과 실행 조작 서비스 만들기(조립 4차), 연결 화면(T114)
- 모델의 변경, 앱 단축키
- 자동 연결·자동 재연결·자동 재시작·시간 한도·강제 종료

### 그 밖의 제약
- **기존 시험**: `hbs_project`의 실행·연결·실행 조작 시험(`tests\run_control_consumer.rs`, `tests\connection_consumer.rs`, `src\run\tests.rs`)이 그대로 통과한다(이 작업은 모델을 바꾸지 않는다).
- **프로세스**: 시험과 견본에서 hilbench, 대역 실행 파일, 실제 에이전트를 띄우지 않는다. 메모리 상대만 쓴다.
- **시각**: 시험은 sleep 없이 gpui 시험 실행기의 가짜 시각이나 fixture의 `advance`를 쓴다(TS-1).
- **창과 입력**: gate의 시험은 gpui 시험 플랫폼이다. 시험 플랫폼 안의 가짜 키·클릭·IME 사건은 허용한다. 실제 창, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다. 견본을 띄우지 않는다.
- **사용자 정보**: 시험은 실제 Local AppData를 쓰지 않는다. `target\` 아래 가짜 자리를 쓰고 지운다(TS-12). 프로젝트 폴더와 상태 폴더를 따로 둔다.
- **빌드**: gate는 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 부품의 모양과 배치, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**: 변경은 수정 가능 경로뿐이고, 매니페스트·lock은 승인된 변경뿐이다. 새 패키지 소스에 `hbs_rpc`·`hbs_hilbench` 글자와 `{:?}` 표시가 없다(리뷰어가 grep으로 확인).
2. **시작**(결정 4)
   - `UnavailableKind`의 시작 관련 갈래마다 "실행"이 비활성이고 description이 보인다: Checking, NoDocument, AuthoringDocument, NotConnected, ConnectionBusy, Unsaved, ExternalChange, RetainedRun, StartTool, Storage, InProgress
   - 연결 이유에는 연결 안내가 있다.
   - 가능하면 "실행"이 `start` 한 번이고 Peer의 start 기록 수가 1이다.
   - 확정하지 않은 입력은 실리지 않고, 확정한 값만 실린다. 처음 상태에서는 셋 다 None이다.
3. **기록**(결정 5)
   - fixture의 장면에서 기록마다 기대 문구가 보인다: 시작됨·busy·결과 불명, active·terminal, 찾지 못함, 관찰 멈춤, 취소 큐·응답 대기·수락·결과 불명, 요약의 각 단계
   - 진행 원문 넷이 그대로이거나 "제공 안 됨"이다. `1e2`·앞자리 0이 바뀌지 않는다. progress=100에서 완료로 보이지 않는다.
4. **동작**
   - 취소·다시 관찰·관찰 멈춤·해소가 각각 한 번 부르고, 불가면 비활성과 이유가 보인다.
   - 취소 두 번째는 비활성(AlreadyCancelled)이다.
   - 취소 수락 뒤 terminal 조회 전에는 "취소됨"이 아니다.
   - 다시 관찰은 연결된 뒤에만 활성이고 연결 요청을 보내지 않는다(연결 Peer의 연결 수가 그대로).
5. **조작 대기**
   - hold한 조회 동안 "조회 응답을 기다리는 중"이 보이고, 뒤의 취소는 대기로 보인다.
   - 다음 조회 예약 유무가 `next_query_at`과 같다.
   - 화면이 타이머를 만들지 않는다(유휴에서 가짜 시각을 진행해도 그리기·요청이 늘지 않는다).
6. **안내**: 연동 미검증과 MCP mock 결과 안내가 늘 보인다.
7. **비용**: 1만 개 기록(또는 fixture가 허용하는 큰 수)에서 만드는 행이 보이는 범위에 비례한다.
8. **키보드**: Tab·Enter·Space만으로 2~5의 흐름이 된다. 새 앱 바인딩이 없다.
9. **견본**: 컴파일되고 시험된다(`test = true`). 결정 8의 장면이 메뉴에 있다.
10. **견본 점검표**(사용자 확인 필요, 10분. 실행 파일 점검은 조립 4차 뒤)
    - 견본의 각 장면에서 시작·사용 불가 이유와 연결 안내를 본다.
    - 확정 입력 셋: 확정 전·후, 지우기, 한글 경로
    - 기록의 문구와 진행 원문(숫자 토큰), 취소 수락과 terminal cancelled의 차이, 결과 불명
    - 조회 대기 표시, 해소 확인, 다시 관찰
    - 높은 DPI와 좁은 패널, 긴 경로의 말줄임과 툴팁
11. **보고**: 보고서에 다음을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.
    - 화면 배치, 문구 표(근거: 22.2·22.5절), 확정 입력의 규칙(빈 글 확정)
    - 해소의 확인 방식, 기록 차례
    - 조립 4차가 할 일(생성 함수에 넘길 것), M6-2로 넘긴 것
    - 시험의 수와 시간, gate의 시간

## 추측 금지

- 시작됨·`ok:true`·`passed`·빈 이유를 TC PASS로 쓰지 않는다. 결과는 MCP mock 결과다.
- 취소 수락을 취소됨으로, 끊김을 job의 끝으로 쓰지 않는다.
- `progress`·`phase`를 완료나 위치로 해석하지 않는다. `current_tc`·`current_sequence`를 행으로 잇지 않는다(행 잇기는 이 표면에 없다, 22.6절).
- 메모리 상대의 동작을 실제 hilbench의 동작처럼 쓰지 않는다. job 도구는 연동 미검증이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T115-run-panel\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T115-run-panel\brief.md`
- 창의 마지막 줄: `REPORT T115 r1 <커밋> gate=PASS|FAIL`
