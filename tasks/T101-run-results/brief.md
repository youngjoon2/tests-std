# T101 실행 결과 모델 1차: 실행마다 결과를 읽는 차례대로, 사용자가 고른 RESULT와 행 잇기 (`hbs_project`)
- task: T101-run-results | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T101-run-results | base: main@67b7a6cdb15fb47323363d6ae36e28eee211c01f | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준은 T099(hilbench 검사 서비스, 같은 `hbs_project`)를 병합한 main이다. T092(RESULT 해석기)와 T098(행 잇기)은 main 6a9c9be에 있다.

이 초안은 main 6a9c9be의 코드와 접점 문서(접점 2 문서 1~3·9·18절, 접점 7 문서 10·11·15·16절)로 대조했다. 대조한 것은 세 가지다.
- 기대는 표면이 공개되어 있고 그 뜻대로 쓸 수 있는지
- 의존(dev 의존과 시험이 쓰는 것 포함)
- 바뀌는 동작을 기대하는 기존 시험이 수정 가능 경로 밖에 있는지

`RunRecord`·`RunSnapshot`·`ResultState`를 쓰는 곳은 `hbs_project` 밖에 없다(`reviewer.md` 2절).

## 문제

1. **결과를 읽는 차례대로 보일 모델이 없다**(RUN-3, RUN-4)
   - 문서 05 §5는 job/status → SUMMARY → RESULT → TIMING → TRACE/snapshots/BLF 순으로 읽으라고 한다(L68~L72).
   - 조각은 있다
     - 실행 기록: job 상태, 취소 기록, 결과 요약
     - RESULT 해석기(T092)
     - 행 잇기(T098)
   - 그러나 한 실행의 결과를 그 차례로 묶고, 완전하지 않은 이유를 모아 보이는 곳이 없다. 그래서 결과 화면(M6)을 만들 수 없다.
2. **RESULT를 받는 길이 없다**
   - RESULT를 주는 도구는 가정하지 않았다(HC-216). 결과 폴더와 파일 경로를 어디서 얻는지도 미정이다(HC-122·177).
   - 받는 길은 **사용자가 결과 폴더에서 RESULT 파일을 고르는 것**으로 정했다(보드의 후속 후보, 매니저 결정).
3. **지금 표면**(main 6a9c9be와 대조했다)
   - **실행 기록**: `RunRecord`(`run/mod.rs`)
     - id, source(`RunSource`: 실행 당시 바이트), input(`MockRun`), start, job, status(`JobStatus`), observation, snapshot(`JobSnapshot`: 종료 코드 원문·error 원문·진행)
     - cancel_attempted·cancel_outcome
     - result(`ResultState::{BeforeSummary, Requested, PreviousAttempt, Unavailable, Received(SummaryOutcome)}`), summary_evidence, disagreement(`SummaryDisagreement`), debug
     - `RunSnapshot.records: Vec<RunRecord>`(Arc가 아니다)
   - **결과 요약**(접점 7 문서 11절)
     - `SummaryOutcome::{Summary, NotFound, Envelope, Failed}`
     - `ResultSummary { observed_job, facts: SummaryFacts, limitations, unavailable }`
     - `SummaryFacts`: `reported_passed()`, `executed_tc_count()`, test_cases·command_results·warnings·files 원문
     - `SummaryLimitation`과 `UnavailableContent`(ResultRows, Timing, Trace, Snapshots, Blf, BatchSummary가 늘 `NoRetrievalToolAssumed`)
   - **파일 읽기**: `observe_file(&Path) -> Result<DiskSnapshot, FileError>`. 해석 없이 정확한 바이트를 읽는다(`DiskState::File { contents: FileContents { bytes: Arc<[u8]>, .. } }`). 기존 크기 한도(`MAX_FILE_BYTES` 16 MiB, `TooLarge`)이고, 비 UTF-8도 바이트 그대로다. `detect_change`는 바이트를 견준다.
   - **RESULT 해석**: `ResultFile::parse(bytes, ResultHeader)`, limitations(`InputCorrespondenceUnknown`, `ReportingCompletenessUnknown`과 조건부 이유), 형태 오류(접점 7 문서 15·16.3절)
   - **행 잇기**(T098, 접점 2 문서 18절)
     - `rowlink::link_results(&BackgroundExecutor, ResultLinkRequest { result_bytes: Arc<[u8]>, run: Arc<RunRecord>, availability: Option<SourceLocatorAvailability>, current: Option<Arc<Document>> }) -> Task<Result<ResultLinks, InvalidContractId>>`
     - 결과에는 file(T092 전체), parts와 같은 길이의 links, route와 그 한계, association_notice, contracts가 있다.
     - availability가 None이면 `Lookup(CapabilitiesNotProvided)`다.
   - **P4 판정의 실행 파일**: capabilities는 그 응답을 낸 실행 파일의 것이어야 하고, 동일성은 호출자의 책임이다(접점 7 16.1절, 접점 2 16.1절의 같은 PathBuf 규칙). 실행 모델은 지금 연결의 실행 파일만 가진다. `RunRecord`에는 그 실행의 실행 파일이 없다.

정해진 것(다시 정하지 않는다)
- **판정을 만들지 않는다.** job 상태 passed, 종료 코드 0, `run.passed: true`, 이유 목록이 빈 것은 PASS가 아니다(HC-112·113, 접점 7 문서 11.5절).
- **실측 없는 시간은 "미확인"이다**(문서 05 §7 L98, FB-5).
- **보고 누락과 부분 증거를 완전한 증거로 보이지 않는다**(문서 05 §7 L97, HC-121).
- **이 결과는 MCP mock의 결과다.** 실장비 결과가 아니다(RUN-4, 문서 05 §4).
- **RESULT 파일과 실행의 연결은 사용자의 주장이다.** Studio가 확인하지 않는다(HC-122·177).

## 목표

1. 실행 하나의 결과가 문서 05 §5의 차례대로 단계별 상태로 보인다.
2. 준비 실패·TC 실패·취소·미실행에 닿는 사실이 출처와 함께 따로 보인다. 하나의 판정으로 합치지 않는다.
3. 사용자가 고른 RESULT 파일이 읽히고, T098로 실행 당시 행에 이어진다.
4. 완전하다고 볼 수 없는 이유가 모든 출처에서 모여 보인다. 화면이 프로세스 없이 이 상태를 시험할 수 있다.

## 매니저 결정

1. **자리와 계산**
   - `hbs_project` 안에서 실행마다의 결과 상태를 만든다. 입력은 실행 기록과 그 실행에 고른 RESULT다. 모양은 네가 정한다.
   - 파일 읽기·해석·행 잇기는 백그라운드다. 포그라운드는 준비된 값의 게시뿐이다(PF-1·PF-3).
   - 실행 기록이 바뀌면(조회·요약이 옴) 그 실행의 상태가 다시 만들어진다. 폴링하지 않는다(PF-4).
2. **단계와 차례**(문서 05 §5 L68~L73)
   - ① **job**: status 원문과 갈래(active, terminal, 모름), 종료 코드 원문(뜻을 붙이지 않는다. HC-220, HC-111 적용 안 함), error 원문, 취소 시도와 결과
     - 연결 끊김을 job의 끝이나 취소로 보이지 않는다(접점 2 문서 9.6절의 가정 금지).
   - ② **SUMMARY**: `ResultState` 그대로(요약 전, 요청 중, 이전 시도, 사용 불가와 이유, 받음)
     - 받았으면 HC-224의 사실: run.passed 원문, 실행 TC 수 또는 "제공 안 됨", command_results(TC 수와 섞지 않음, HC-120), reporting_complete, warnings, files.*.exists
     - `SummaryDisagreement`가 있으면 그대로다.
   - ③ **RESULT**: 고르지 않음, 읽는 중, 읽음(T092 파일과 T098 행 잇기), 읽기 실패(`FileError`의 원인)
     - 고른 파일에는 늘 "사용자가 이 실행의 결과로 고름(연결 미검증)"이 붙는다.
   - ④ **TIMING**: 늘 "미확인(받는 길 없음)"이다(HC-216, 문서 05 §7 L98). 시간 값을 보이지 않는다. RESULT의 WindowTime은 시간이 아니다(T092).
   - ⑤ **증거**(TRACE, snapshots, BLF): files.*.exists의 있음·없음·모름만이다. 내용은 얻을 수 없다(HC-216).
   - 앞 단계가 끝나지 않아도 뒤 단계를 막지 않는다. 대신 각 단계에 앞 단계의 사실(job이 terminal이 아님, 요약 없음 등)이 함께 있다.
   - 결과마다 "MCP mock 결과(실장비 결과 아님)"가 있다(RUN-4). 실행 입력(`MockRun`)의 원문을 함께 둔다.
3. **네 구분은 사실로만**(RUN-3, HC-108, HC-141)
   - 판정 갈래("준비 실패", "TC 실패" 등)를 만들지 않는다. 다음 사실을 출처와 함께 따로 둔다.
   - **취소**: job 상태의 원문(cancelled 등)과 취소 시도·결과 기록
   - **미실행**
     - SUMMARY의 실행 TC 0("실행된 TC 없음"), job이 아직 terminal이 아님, RESULT의 NoRows. 각각 출처다.
     - RESULT Details의 `Executed=No`를 미실행으로 읽지 않는다(HC-126).
   - **TC 실패**: SUMMARY의 run.passed 원문, job 상태 원문, RESULT 행의 Result·ReasonCode·Details 원문. 값 집합이 미정이므로 해석하지 않는다(HC-225).
   - **준비 실패**: SUMMARY에서 그 키는 미정이다(HC-224). data 원문과 job error 원문만 있다. 키를 짐작해 꺼내지 않는다.
4. **완전하다고 볼 수 없는 이유**
   - 모든 출처의 이유를 출처를 붙여 모은다.
     - `SummaryLimitation` 전부, `UnavailableContent` 전부
     - RESULT의 limitations와 형태 오류
     - 연결 미검증, 요약 없음·불명
     - 행 잇기 경로의 한계(`route.limitation()`)
   - RESULT를 골랐으면 `ResultRows`의 "도구로 얻을 수 없음"은 그대로 두고, "사용자가 고른 파일"을 따로 적는다. 둘을 서로 지우지 않는다.
   - 목록은 비지 않는다. 순서는 판정 순서가 아니다.
5. **RESULT 파일 고르기**
   - 입력은 호출자(화면)가 준 절대 경로 하나와 그 실행의 `RunId`다.
   - **Studio는 경로를 짐작하거나 찾지 않는다.** 결과 폴더, stem, SUMMARY의 files 키, 실행 당시 경로로 RESULT 경로를 만들지 않는다. 화면의 파일 대화상자가 처음 여는 폴더도 그것으로 정하지 않는다(HC-122·177, FB-4).
   - 읽기는 `observe_file` 한 번이다. 비 UTF-8도 그대로 T092에 넘긴다. 다른 파일 읽기 코드를 새로 쓰지 않는다.
   - 읽은 바이트와 관찰(`DiskSnapshot`)을 그 실행에 보관한다. 실행마다 고른 파일은 하나이고, 다시 고르면 바뀐다.
   - 파일이 바뀌어도 저절로 다시 읽지 않는다. 사용자의 "다시 읽기"로만 다시 읽는다.
   - 메모리에만 둔다. 앱을 다시 열면 없다. 그 실행의 기록을 지우면(`forget`) 함께 놓는다.
6. **행 잇기**
   - 읽은 RESULT는 T098의 `link_results`로 잇는다.
   - `current`는 그 문서가 지금 열려 있으면 그 스냅샷이다(T098의 SameBytes 규칙).
   - **availability는 넘기지 않는다(None).**
     - 실행 기록에 그 실행의 실행 파일이 없어, 지식의 capabilities가 같은 실행 파일의 것인지 알 수 없기 때문이다(접점 2 16.1절의 같은 PathBuf 규칙).
     - 그래서 행 찾기 길(`Lookup(CapabilitiesNotProvided)`)이다. 이 사실을 이유에 둔다.
     - P4 판정을 쓰려면 기록이 실행 파일을 보관해야 한다. 그것은 뒤의 작업이다.
   - 다시 잇는 때는 파일을 읽을 때와 사용자의 명시적 요청뿐이다. 문서 편집을 따라 저절로 다시 잇지 않는다.
7. **화면이 쓸 표면과 fixture**
   - 화면은 실행마다의 결과 상태를 읽고 관찰한다. RESULT 고르기와 다시 읽기를 요청한다.
   - 프로세스와 실제 파일 없이 이 상태를 만드는 주입 자리를 둔다. 손으로 쓴 실행 기록과 RESULT 바이트로 만든다. 제품 조립은 쓰지 않는다.
   - **손작성 가짜 fixture**
     - SUMMARY: passed 참·거짓, 실행 TC 0, reporting_complete 거짓·없음, files의 없음·모름, warnings, `SummaryDisagreement`
     - job: 취소, error terminal과 종료 코드, 모르는 상태, 요약 사용 불가
     - RESULT: 반복 명령의 모호, Broken 줄, 헤더만, 비 UTF-8, 읽기 실패(`TooLarge`·`Missing`)
8. **접점 문서**: `docs\interfaces\hbs_project.md`에 새 절로 단계와 상태, 네 구분의 사실, 이유의 모음, RESULT 고르기, 행 잇기의 경로, 주입 자리와 fixture, 호출자가 가정하면 안 되는 것을 적는다.
9. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절, 4절, 8절, 9절
- 문서 05 §3~§7, 문서 04 §5·§6
- `docs\spec\requirements.md` RUN-3·RUN-4, AC-1.7
- `docs\architecture\quality-rules.md` 3장(FB-1·FB-4·FB-5), PF-1~PF-4, TS-5·TS-6·TS-12
- `docs\contracts\assumed-contract.md` HC-108·111~128·141·174~177·216·220·223~225
- `docs\interfaces\hbs_hilbench.md` 10.3·11·15·16절
- `docs\interfaces\hbs_project.md` 1~3절(파일 읽기), 9절(실행 상태), 16.1절, 18절(행 잇기), T099의 절

## 제약

### 수정 가능 경로
- crates/hbs_project/**
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (새 절 하나. 실행 상태의 절에는 결과 모델을 가리키는 문장만)

### 접점
- 쓰는 접점: 실행 모델(접점 2 9절), 파일 읽기(접점 2 1~3절의 `observe_file`), 행 잇기(접점 2 18절), hilbench 클라이언트(접점 7: 결과 요약, RESULT 해석)
- 제안할 접점: 접점 2에 실행 결과 모델(더하기)

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.
- 대조한 것(main): `hbs_project`의 일반 의존에는 이미 hbs_hilbench·hbs_doc·sha2·gpui·futures가 있다. dev 의존에는 gpui `test-support`, futures `executor`, Windows 시험의 `windows`가 있다.
- 시험이 T092의 RESULT fixture를 쓰려면 `include_bytes!`의 경로로 읽는다. 의존을 더하지 않는다. T098의 `fixtures/rowlink.rs`도 그대로 쓸 수 있다.

### 범위 밖
- `hbs_hilbench`, `hbs_doc`의 변경. 모자라면 멈추고 보고한다
- 결과 화면, 파일 대화상자, 조립
- RESULT 고른 것의 영구 보관, 실행 기록에 실행 파일 보관과 P4 판정(뒤의 작업)
- TIMING·TRACE·BLF·BATCH_SUMMARY의 내용, Batch 결과
- 판정 갈래 만들기

### 그 밖의 제약
- **숨은 fallback이 없다**(FB-4). RESULT를 고르지 않았으면 "고르지 않음"이다. 다른 곳에서 찾지 않는다.
- **없는 것은 없다고 보인다**(FB-5). 제공 안 됨을 0·빈 목록·false로 바꾸지 않는다.
- **시험**
  - 실제 hilbench·네트워크·장비·sleep을 쓰지 않는다(TS-6).
  - 파일 읽기 시험은 자기 worktree의 `target\` 아래 가짜 파일이다(TS-12). 실제 사용자 폴더를 쓰지 않는다.
  - 기대값은 문서와 손작성 입력에서 정한다(TS-5).
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 타입과 함수의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 변경은 수정 가능 경로뿐이다. 매니페스트와 lock이 그대로다. 기존 시험(실행 서비스, T098, T099)이 뜻을 바꾸지 않고 통과한다.
2. **단계**(결정 2)
   - 단계 ①~⑤가 차례대로 있고, 각자 상태가 있다.
   - job이 terminal이 아닐 때, 요약이 없을 때, 요약이 사용 불가일 때 뒤 단계에 그 사실이 함께 있다.
   - 종료 코드는 원문이고 뜻이 붙지 않는다.
   - TIMING은 늘 미확인이고 시간 값이 없다.
   - 모든 결과에 "MCP mock 결과(실장비 결과 아님)"가 있다.
3. **네 구분**(결정 3)
   - 취소된 job, 실행 TC 0의 요약, run.passed 거짓, RESULT의 Fail 행이 각자의 출처와 원문으로 따로 있다.
   - PASS·FAIL·준비 실패·미실행 같은 갈래 값이 없다.
   - `Executed=No`가 미실행으로 바뀌지 않는다.
4. **이유**(결정 4)
   - 요약의 limitations, RESULT의 limitations, 늘 있는 획득 불가 이유, 연결 미검증, 행 잇기 경로의 한계가 출처와 함께 모인다.
   - 모든 갈래에서 목록이 비지 않는다.
5. **RESULT 고르기**(결정 5)
   - 준 경로의 바이트가 그대로 읽힌다(BOM·CRLF·비 UTF-8 포함).
   - 없는 파일, 폴더, 크기 초과는 각자의 `FileError` 원인이다.
   - 다시 고르면 바뀐다. 파일을 바꿔도 다시 읽기 전에는 앞의 바이트가 그대로다.
   - 기록을 지우면 고른 파일도 없다.
   - Studio가 경로를 만들거나 폴더를 훑는 코드가 없다. 리뷰어가 코드로 확인한다.
6. **행 잇기**(결정 6)
   - 반복 명령 RESULT가 모호와 후보로 이어진다.
   - 경로는 행 찾기이고, capabilities를 넘기지 않은 이유가 있다.
   - 열린 문서가 실행 당시 바이트와 같으면 지금 문서의 행이 있다.
7. **표면과 fixture**(결정 7): 프로세스와 실제 파일 없이 결과 상태를 만드는 시험이 있다. fixture 목록이 접점 문서에 있다.
8. 접점 문서(결정 8)가 있다.
9. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 이 결과를 실행 성공, 실장비 PASS, 준비 완료로 쓰지 않는다.
- 고른 RESULT가 그 실행의 것이라고 확인됐다고 쓰지 않는다.
- RESULT 행의 수·순서가 실행 TC나 입력 행과 대응한다고 쓰지 않는다(HC-175·225).
- files.*.exists가 참이면 증거가 완전하거나 얻을 수 있다고 쓰지 않는다.
- SUMMARY에서 준비 실패나 식별 정보의 키를 짐작하지 않는다(HC-224).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T101-run-results\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T101-run-results\brief.md`
- 창의 마지막 줄: `REPORT T101 r1 <커밋> gate=PASS|FAIL`
