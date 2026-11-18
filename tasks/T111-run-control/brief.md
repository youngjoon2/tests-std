# T111 M6 실행 조작 모델 1차: 연결 위에서 mock 실행 시작·관찰·취소·보관 job 다시 관찰 (`hbs_project`)
- task: T111-run-control | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T111-run-control | base: main@fc25a8b324852e1f91744b0085a3bb3c4a64295c | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체
- 매니저(19:2x): 기준 main fc25a8b는 초안이 대조한 98efd49에 T108(조립 3차)을 더한 것이다. T108은 `hbs_project`와 접점 2 문서를 바꾸지 않았다(매니저 확인).

**고른 이유**
- C2(연결 화면) 다음의 화면은 실행 패널(M6)이다. 그런데 시작·조회 간격·취소·보관 job 다시 관찰을 화면 조작에 잇는 정책이 "실행 패널의 책임"으로 남아 있다(접점 2 문서 10.6절). 한 번만 보내기(I7)와 결과 불명 규칙, 조회 타이머를 뷰가 아니라 시험할 수 있는 모델에 둔다.
- 시험이 빌드한 exe를 복사하는 꼴의 정리(T090·T093·T097 리뷰 후속)는 `hbs_agent`와 `hbs_project`의 대화 시험을 고쳐야 해서 T109와 겹친다. T109 뒤로 미룬다.
- 리뷰 깊이 "전체"는 실행 요청의 한 번만 보내기와 결과 불명을 다루기 때문이다.

기준은 main 98efd49(T107 C1 연결 모델 병합)다. 이 초안은 그 코드로 대조했다(`reviewer.md` 2절).
- **표면**: 기대는 표면과 빈 곳을 코드로 확인했다(문제 2·3).
- **의존**: 매니페스트와 lock은 그대로다. `hbs_project`의 일반 의존(gpui, `hbs_hilbench`, `hbs_rpc`, `futures`)과 dev 의존(gpui `test-support`, `futures` `executor`)으로 충분하다. 견본은 두지 않는다.
- **경로 밖 시험**: 기존 표면은 더하기만 한다. 뷰와 실행 파일은 아직 실행 조작을 쓰지 않는다. 경로 안의 실행 시험(`src\run\tests*`)과 연결 시험은 그 밖의 제약에 적었다.
- **겹침**
  - T109(`hbs_agent`, `src\conversation\**`, 접점 2 문서 17절)와 겹치지 않는다.
  - C2(`src\connection.rs`, `src\inspection.rs`, `tests\connection_consumer.rs`, 19·21절, `hbs_view_problems`, `hbstudio`, 새 연결 뷰)와 겹치지 않는다. 이 작업은 `connection.rs`와 `fixtures\connection.rs`를 고치지 않는다.
  - M2-C2(`hbs_view_slot`)와 겹치지 않는다.
  - 같은 파일은 접점 2 문서뿐이고 절이 다르다(이 작업은 새 22절과 10.6절의 한 줄).

## 문제

1. **실행을 화면 조작에 잇는 모델이 없다**
   - 실행 모델(T053)과 실행 서비스(T061)는 낱개 조작을 준다(접점 2 문서 9·10.6절).
     - `start_availability`, `start(disk, document, stamp, MockRun, now)`, `query_due(now)`, `poll_job(now)`
     - `request_cancel`·`finish_cancel`, `stop_observing`, `forget`, `reconnect`
   - 실행 서비스 `execute(op)`는 조작을 차례로 처리한다. 한 조작이 끝나지 않으면 뒤의 조작도 기다린다.
   - 그 위의 정책을 실행 패널이 맡기로 했다(10.6절 "시작·취소·조회 간격·재연결을 화면 조작에 연결하는 정책은 실행 패널의 책임이다"): 언제 조회하고 언제 멈추는가, 취소를 한 번만 보내는가, 시각을 어디서 얻는가.
   - 이것을 뷰에 두면 타이머·한 번만 보내기·결과 불명 규칙이 창 없는 모델 시험 밖에 놓인다.
2. **보관 job 다시 관찰이 연결 모델을 건너뛴다**
   - `RunModel::reconnect(executable, id, now)`는 안에서 `connect`를 부른 뒤 보관 JobId를 한 번 조회한다.
   - T107 뒤에는 명시적 연결의 주인이 `ConnectionService`다(21절). 그것이 세션의 실행 파일과 대역 표시의 묶음, 진행 중 동작을 기록한다.
   - 실행 조작이 `reconnect`를 부르면 그 기록을 건너뛰어 다음이 어긋날 수 있다.
     - 연결 항목의 실행 파일·대역 표시
     - "다시 연결하면 적용"
     - 진행 중 동작 거절
   - **지금 연결된 세션에서 보관 JobId를 한 번 조회하는 표면이 없다.**
3. **지금 표면**(main 98efd49와 대조했다)
   - `hbs_project::run`
     - `RunModel`: `records()`, `record(id)`, `storage_error()`, `connection()`, `observer()`, `connect`, `reconnect`, `start_availability`, `start`, `stop_observing`, `query_due`, `poll_job`, `request_cancel`, `finish_cancel`, `cancel`, `forget`, `close`
     - `RunRecord`: id, source, input(`MockRun`), start, start_evidence, job, status, observation, last_query, query_evidence, snapshot, snapshot_evidence, cancel_attempted, cancel_outcome 등
     - `QUERY_INTERVAL` = 1초(T053 결정 6, Q-58 미확정)
     - 다시 내보냄: `hbs_hilbench::{MockRun, JobId, JobState, JobStatus, StartOutcome, GetJobOutcome, CancelOutcome, ResultSummary, …}`
     - `MockRun { script, bench_config, elf_path, report }`: 줄 수 있는 입력은 사용자가 확정한 것뿐이고 기본값이 없다(HC-217).
   - `run::backend::{Backend, …}`: 공개다(T107). 메모리 상대를 넣을 수 있다. `Client`는 비공개다.
   - `run_service::RunService`
     - `open`·`open_with_backend`, `execute`, `snapshot`, `connection`, `inspections`
     - 결과: `result`·`select_result`·`reread_result`·`relink_result`(T101)
   - `connection::ConnectionService`(T107): `snapshot()`(status, executable, …), `run()`, `connect`·`disconnect`
   - `fixtures\connection.rs`의 `Peer`: 연결·준비·끊기·사건만 흉내 낸다. `start`는 가짜 응답이 있지만 `get`·`cancel`·`summary`는 `panic!`이다. 그래서 실행 조작 시험에는 job을 답하는 상대가 따로 필요하다.
   - 결과의 행 잇기(T098), 결과 단계(T101), live 디버그(T090)는 그대로 쓸 수 있다.

정해진 것(다시 정하지 않는다)
- 시작·취소는 한 번만 보낸다. 응답을 잃으면 결과 불명이고 다시 보내지 않는다(I7, HC-219·HC-222, 9.2·9.4절).
- 끊김은 job의 끝·취소·실패가 아니다(HC-097). 자동 재연결은 없다(9.5절, 결정 기록 55 D2).
- 조회는 관찰 중이고 terminal을 보지 않은 job에만 한다(PF-4, 9.5절). 간격은 `QUERY_INTERVAL`이다.
- mock 실행만 한다(`mode` mock, HC-169·HC-217). hardware·Batch·Flash·준비 인자는 없다.
- 사용자가 확정하지 않은 입력(bench_config, elf_path, report)을 기본값으로 채우지 않는다.

## 목표

1. 화면이 부를 실행 조작 서비스 하나가 다음을 준다. 프로세스는 띄우지 않는다.
   - 지금 보이는 저장된 CSV의 mock 실행 시작(사용 가능 여부와 이유 포함)
   - 진행 중 job의 조회 구동
   - 취소 한 번, 관찰 멈춤, 기록 해소
   - 연결된 세션에서 보관 job 다시 관찰
2. 실행 기록의 상태가 화면이 그대로 그릴 수 있는 꼴로 게시된다. IO 계층의 타입을 화면이 가르지 않아도 된다(C2 결정 3과 같은 원칙).
3. 모든 동작이 메모리 상대로 창 없이, sleep 없이 시험된다.

## 매니저 결정

1. **나눔**
   - 이 작업: `hbs_project`의 실행 조작 서비스(새 모듈), 실행 모델에 더하는 다시 관찰 표면 하나, 공유 fixture, 소비자 시험, 접점 2 문서의 새 절
   - 실행 패널 뷰, 실행 파일 조립, 다이어그램·슬롯의 live 위치 표시, 디버그 조작(M7)은 다른 작업이다.
   - `connection.rs`·`inspection.rs`(C2), 대화(T109), 다른 패키지는 바꾸지 않는다.
2. **실행 조작 서비스**
   - 생성: 같은 Workspace와 `ConnectionService`를 받는다. 실행 서비스는 `ConnectionService::run()`의 것을 쓴다. 따로 열지 않는다(`open_run`은 프로젝트당 하나).
   - 프로젝트가 바뀌면 이전 것을 놓는다. 연결 모델처럼 세대로 늦은 완료를 막는다(21.1절).
3. **시작**
   - 대상은 지금 보이는 CSV 문서의 게시 스냅샷(디스크 스냅샷·문서·stamp)이다.
   - 사용 가능 여부는 다음을 함께 본다. 이유는 갈래로 구분해 게시한다.
     - 기존 `start_availability`의 판정(저장 안 됨·바깥 변경·보관 기록의 차단·세션 없음·시작 도구 없음)
     - 연결 서비스의 상태
     - 형식 문서와 보이는 문서 없음은 사용 불가 이유다(형식 실행 15.11절은 범위 밖).
   - 사용자의 시작 동작마다 `start`를 한 번 큐에 넣는다. 선택 입력(bench_config, elf_path, report)은 호출자가 확정해 준 것만 싣는다.
   - 진행 중에 다시 누르면 거절이다. 결과(시작됨/시작되지 않음(busy 등)/결과 불명/사용 불가)는 기록에서 관찰한다(9.2절).
   - 저장을 대신하지 않는다. 저장 후 실행이 필요하면 그 이유를 보인다.
4. **조회 구동**
   - 관찰 중이고 terminal을 보지 않은 기록이 있고 세션이 연결되어 있을 때만 `query_due(now)`가 참일 때 `poll_job(now)`를 한 번 큐에 넣는다. terminal 뒤 요약은 기존 `poll_job`이 한 번 시도한다.
   - 조건이 거짓이면 타이머·예약이 하나도 남지 않는다(PF-4): 유휴, terminal, 찾지 못함, 관찰 멈춤, 끊김, 연결 안 됨
   - 끊기면 조회를 멈추고 job 상태를 바꾸지 않는다.
   - 시각은 단조 시각이다. 시험에서 시각을 주입하거나 gpui 시험 실행기의 가짜 시각을 쓸 수 있게 한다. 실제 sleep·시계 의존이 시험에 없다.
   - 조회가 응답하지 않으면 뒤의 조작도 큐에서 기다린다(10.6절). 시간 한도·강제 종료를 만들지 않는다. "조회 응답을 기다리는 중"이 보이게 한다.
5. **취소**
   - 사용자의 취소 동작마다 그 기록에 `request_cancel`을 한 번만 넣는다(`cancel_attempted`면 거절).
   - 응답 적용은 `finish_cancel`로 한다. 취소 요청 수락은 취소됨이 아니다. 끝은 조회의 terminal로만 본다(HC-222).
   - 조회와 취소 응답 대기를 함께 구동할 수 있는 기존 갈래 표면(9.1절)을 쓴다. 조회가 응답을 기다리는 동안 취소가 큐에서 기다리는 것은 그 사실로 보인다.
6. **관찰 멈춤과 해소**: `stop_observing`·`forget`을 사용자의 동작으로 잇는다. 원격 취소를 보내지 않는다(9.2절).
7. **보관 job 다시 관찰**(문제 2)
   - `RunModel`에 "지금 연결된 세션에서 보관한 JobId를 한 번 조회하고 관찰을 다시 시작하는" 표면 하나를 더한다(더하기만). 세션이 없으면 원인 있는 거절이다. 연결하지 않는다.
   - 실행 조작은 이 표면을 쓰고 `reconnect`를 부르지 않는다. 연결은 늘 `ConnectionService::connect`다.
   - 기존 `reconnect`는 지우거나 뜻을 바꾸지 않는다. 접점 문서에 "C1 뒤의 앱은 다시 관찰 표면을 쓴다"고 적는다.
   - 앱을 다시 켠 뒤의 보관 기록은 Stopped다. 다시 관찰은 사용자 동작이다.
8. **게시**
   - 화면이 관찰할 스냅샷 하나에 다음을 둔다.
     - 기록마다 시작 상태, job 원문 상태, 관찰 상태
     - 마지막 조회 시각(단조 시각에서 경과), 취소 상태, 결과 단계(T101)
     - 진행의 원문 값(HC-221의 `progress`, `phase`, `current_tc`, `current_sequence`. 완료나 위치로 해석하지 않는다)
     - 지금 할 수 있는 동작과 그 이유
   - 갈래는 `hbs_project`가 정의한 타입이다. `hbs_hilbench`·`hbs_rpc` 유래 값은 사람용 문구로 함께 준다(C2 결정 3과 같은 원칙). 원래 값은 그대로 둔다.
   - 문구 준비는 포그라운드 render 밖이다(PF-1).
9. **공유 fixture와 소비자 시험**
   - `crates\hbs_project\fixtures\` 아래 새 파일 하나에 job을 답하는 메모리 상대를 둔다. start·get·cancel·summary의 응답은 MCP 도구 응답 JSON 글로 받는다. 그 글이 제품의 해석(`StartOutcome`·`GetJobOutcome`·`CancelOutcome`·`SummaryOutcome`의 공개 decode, 모두 있다)을 지나게 한다. 해석값을 손으로 만들지 않는다.
   - 기존 `fixtures\connection.rs`의 `Harness`·`Peer`를 `#[path]`로 넣어 쓸 수 있다. 그 파일은 고치지 않는다(C2와 겹치지 않게).
   - 공개 표면만 쓰는 소비자 시험을 `crates\hbs_project\tests\` 아래 새 파일로 둔다. fixture와 그 시험에 `hbs_rpc`·`hbs_hilbench` 경로를 쓰지 않는다(뷰가 넣어 쓸 수 있게).
10. **접점 문서**
    - `docs\interfaces\hbs_project.md`에 새 22절을 둔다: 생성과 조립 순서, 동작과 거절, 조회 구동의 조건, 취소·다시 관찰, 게시, fixture, 소비자가 가정하면 안 되는 것
    - 10.6절의 "실행 패널의 책임" 문장 옆에 22절로 가는 한 줄 참조를 단다. 9.1절의 `reconnect` 줄 옆에 다시 관찰 표면으로 가는 한 줄 참조를 단다.
11. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(hilbench 금지, 실행 재전송 금지, `--mock` 금지, 강제 종료 금지), 4절 규칙 3, 8절, 9절
- `docs\04_CLI_MCP_연동_핵심.md` §3·§5·§6, `docs\05_HW_설정과_결과_핵심.md` §4~5
- `docs\interfaces\hbs_project.md` 9절 전부, 10.6·10.7절, 20절(결과 단계), 21절(연결 모델)
- `docs\contracts\assumed-contract.md` HC-097·HC-169·HC-215~224
- `docs\architecture\quality-rules.md` PF-1·PF-3·PF-4, FB-2·FB-4·FB-5, TS-1·TS-12
- 조율 폴더 `notes\drafts\hilbench-connect-plan.md`, `notes\drafts\C2-connect-ui-brief.md`(결정 3), `tasks\T107-connect-model\`의 마지막 보고서와 리뷰
- `crates\hbs_project\src\run\mod.rs`, `run\backend.rs`, `run_service.rs`, `connection.rs`, `fixtures\connection.rs`, `tests\connection_consumer.rs`, `src\run\tests.rs`

## 제약

### 수정 가능 경로
- crates/hbs_project/src/run_control.rs (새 모듈. 이름을 바꾸면 이 줄을 함께 바꿔 보고)
- crates/hbs_project/src/lib.rs (새 모듈의 pub mod 한 줄만)
- crates/hbs_project/src/run/mod.rs (다시 관찰 표면 하나 더하기만. 결정 7)
- crates/hbs_project/src/run/tests.rs (그 표면의 시험만)
- crates/hbs_project/fixtures/run_control.rs (새 공유 fixture)
- crates/hbs_project/tests/run_control_consumer.rs (새 소비자 시험)
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (새 22절과 9.1·10.6절의 한 줄 참조만. 다른 절, 특히 T109의 17절과 C2의 19·21절은 건드리지 않는다)

### 접점
- 쓰는 접점: 접점 2(실행 모델 9절, 실행 서비스 10.6절, 결과 20절, 연결 모델 21절), 접점 7(job 도구의 해석, `hbs_project`가 다시 내보낸 것만)
- 제안할 접점: 접점 2의 실행 조작 서비스(22절)와 실행 모델의 다시 관찰 표면. 실행 패널(M6 화면)이 쓴다

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.
- 대조한 것(main): `hbs_project`의 일반 의존과 dev 의존(gpui `test-support`, `futures` `executor`)으로 연결 모델의 소비자 시험이 돈다. 같은 길이다.

### 범위 밖
- 실행 패널 뷰, 실행 파일 조립, live 위치의 행 찾기·다이어그램 표시
- 디버그 조작(M7), 형식 원천 실행(15.11절), hardware·Batch·Flash·준비 인자
- 자동 연결·자동 재연결·자동 재시작·시간 한도·강제 종료
- `connection.rs`·`inspection.rs`·`fixtures\connection.rs`, 대화 모듈, 다른 패키지
- 시험이 빌드한 exe를 복사하는 꼴의 정리(T109 뒤의 후보)

### 그 밖의 제약
- **기존 표면의 뜻을 바꾸지 않는다.** 실행 모델·실행 서비스·결과·연결 모델의 기존 시험(`src\run\tests.rs`와 `tests\`, `tests\connection_consumer.rs`, `tests\inspection_consumer.rs`)이 뜻을 바꾸지 않고 통과한다. `reconnect`는 그대로다.
- **한 번만 보내기**: 시험이 시작·취소·조회의 요청 수를 센다. 결과 불명(응답 유실, 끊김)에서 다시 보내지 않음을 단정한다.
- **프로세스·시각**
  - 시험에서 hilbench, 대역 실행 파일, 실제 에이전트를 띄우지 않는다. 메모리 상대만 쓴다.
  - sleep을 쓰지 않는다. 시각은 주입하거나 gpui 시험 실행기의 가짜 시각을 쓴다(TS-1).
- **사용자 정보**: 상태 폴더는 `target\` 아래 주입한 폴더다(TS-12). 상태 폴더와 프로젝트 root를 따로 둔다(같으면 저장소가 거절한다, 9.3절).
- **빌드**: gate는 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 타입, 스냅샷의 꼴, 시각 주입의 길, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**: 변경은 수정 가능 경로뿐이고 매니페스트·lock이 그대로다. C2·T109의 파일과 절이 그대로다.
2. **시작**(결정 3)
   - 사용 불가의 각 갈래가 그 상황에서 게시되고 그때 시작 요청이 0회다: 저장 안 됨, 바깥 변경, 보관 기록의 차단, 연결 안 됨, 시작 도구 없음, 형식 문서, 보이는 문서 없음
   - 조건이 맞으면 시작 요청이 정확히 한 번이다. 선택 입력은 준 것만 실린다.
   - 시작됨·busy·결과 불명(응답 없이 끊김) 세 결과가 기록에 구분되어 보인다. 결과 불명 뒤 재전송이 없다.
3. **조회**(결정 4)
   - 시작 뒤 가짜 시각을 1초씩 진행하면 조회가 한 번씩 간다. active·모르는 status에서 이어지고 terminal에서 멈춘다. terminal 뒤 요약이 한 번이다.
   - 유휴·terminal·찾지 못함·관찰 멈춤·끊김에서는 시각을 얼마나 진행해도 조회가 0회이고 남은 예약이 없다.
   - 응답하지 않는 조회 동안 뒤의 동작이 기다리는 것이 보인다.
4. **취소**(결정 5)
   - 취소 동작이 한 번만 요청된다. 두 번째 동작은 거절이다.
   - 취소 수락 응답 뒤에도 terminal 조회 전에는 "취소됨"이 아니다. terminal `cancelled`를 조회하면 끝이다.
   - 취소 응답을 잃으면 결과 불명이고 재전송이 없다.
5. **다시 관찰**(결정 7)
   - 앱을 다시 연 것처럼 보관 기록을 복원하면 Stopped다. 연결 서비스로 연결한 뒤 다시 관찰하면 그 JobId로 조회가 한 번 가고 연결 요청은 추가로 없다(연결 서비스의 기록이 그대로).
   - 세션이 없으면 원인 있는 거절이다. 찾지 못함(`unknown_job`·`not_found`)은 기록에 남고 terminal로 바뀌지 않는다.
6. **게시**(결정 8): 각 상태에서 스냅샷의 갈래와 사람 문구가 기대와 같다. 진행의 원문 값이 그대로다. 소비자 시험과 fixture에 `hbs_rpc`·`hbs_hilbench` 글자가 없다(리뷰어가 grep으로 확인).
7. **기존**: 그 밖의 제약의 시험이 뜻을 바꾸지 않고 통과한다.
8. **문서와 보고**
   - 22절과 두 줄 참조가 결정 10을 담는다.
   - 보고서에 적을 것
     - 설계 결정과 이유, 표면 표
     - 실행 패널이 할 조립 순서
     - 다시 관찰 표면의 뜻과 `reconnect`와의 차이
     - 시험의 수와 시간, gate의 시간
   - gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- `ok:true`·시작됨을 TC PASS로, `passed` 상태나 빈 이유 목록을 PASS로 쓰지 않는다(9.6절, HC-112).
- 끊김을 job의 끝으로, 취소 수락을 취소됨으로 쓰지 않는다(HC-097, HC-222).
- `progress=100`이나 `reporting`을 완료로 쓰지 않는다(문서 04 §5).
- 1초 간격을 hilbench의 보장으로 쓰지 않는다(Q-58).
- 메모리 상대의 동작을 실제 hilbench의 동작처럼 쓰지 않는다. job 도구는 연동 미검증이다(HC-215~224).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T111-run-control\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T111-run-control\brief.md`
- 창의 마지막 줄: `REPORT T111 r1 <커밋> gate=PASS|FAIL`
