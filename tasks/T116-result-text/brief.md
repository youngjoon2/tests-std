# T116 M6 결과 단계의 사람 문구와 결과 요청(M6-2a, 모델만): 다섯 단계·이유·RESULT 줄·요청 오류, 실행 조작에서 RESULT 고르기·다시 읽기·다시 잇기 (`hbs_project`)
- task: T116-result-text | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T116-result-text | base: main@298fc41090bcfd9f28e0ca3d4b52f8105cd19e23 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체
- 매니저(08:4x): 기준 main 298fc41은 초안이 대조한 판과 같다. 같은 때 T115(dev-b, 새 `hbs_view_run`)가 실행 조작 서비스의 기존 공개 enum과 struct를 빠짐없이 가르고 직접 만든다. 그래서 결정 9의 "더하기만"은 새 메서드와 새 타입으로만 한다는 뜻이다(기존 enum에 갈래, 기존 struct에 필드를 더하지 않는다). 리뷰 중인 T113이 먼저 병합되면 이 작업은 rebase 없이 시험 병합된다(겹치는 파일 없음).

**나눔.** 결과 단계(M6-2)는 둘로 나눈다. 이 문서는 첫째다.
- **M6-2a(이 작업, 모델만)**
  - 결과 단계에 화면이 보일 사람 문구를 `hbs_project`에 더한다.
  - 실행 조작 서비스에 RESULT 고르기·다시 읽기·다시 잇기 길을 더한다(결정 9).
- **M6-2b(T115 뒤, 따로)**: 결과 단계 화면이다.
  - 문서 05 §5 순서의 다섯 단계
  - RESULT 고르기·다시 읽기·다시 잇기
  - 실패에서 실행 당시 행과 증거로 이동
  - 이 작업이 더한 문구와 결과 요청 길만 쓴다. 그래서 뷰만으로 된다.

기준은 main 298fc41(T114 병합)이다. 이 초안은 그 코드로 대조했다(`reviewer.md` 2절).
- **표면**: 결과 모듈 안의 IO 유래 타입은 모두 공개 enum·struct다. `hbs_project`가 `match`로 갈라 문구를 만들 수 있다(문제 3).
  - 그 타입들은 다른 크레이트의 것이라 `hbs_project`에서 Display를 붙일 수 없다(고아 규칙).
  - 파일 오류 문구는 T114가 둔 `crate::connection::file_error_text`(pub(crate))를 그대로 부를 수 있다.
  - 결과 요청 셋은 `RunService`에 공개되어 있다(문제 5). 실행 조작 서비스는 그 엔터티를 비공개 필드로 갖고, 프로젝트가 열리면 연결과 상관없이 얻는다.
- **의존**: 매니페스트와 lock을 바꾸지 않는다. 소비자 시험은 지금 `results_consumer.rs`처럼 기존 dev 의존(gpui `test-support`, `futures` `executor`)으로 돈다.
- **경로 밖 시험**
  - `ResultRequestError`의 Display 문자열을 단정하는 시험이 없다(grep).
  - 실행 조작의 소비자 시험은 `tests\run_control_consumer.rs` 하나이고 기록 문구와 요청 수를 단정한다. 결정 6이 그 문구를, 결정 9가 그 규칙을 바꾸지 않게 묶는다. 이 작업은 그 파일에 시험을 더하기만 한다.
  - `hbs_view_problems`는 `rowlink`의 행 잇기를 자기 문구로 보인다. 이 작업은 그것을 바꾸지 않는다.
- **겹침**: 아래 작업들과 코드 파일·문서 절이 겹치지 않는다.
  - T113 r2: `conversation`의 types·launch, 17절, members·lock
  - T115: 새 `hbs_view_run`, members·lock. 실행 조작의 공개 표면과 `fixtures\run_control.rs`를 쓴다.
  - 진행 중인 T115는 `Action`을 빠짐없이 가르고 `ControlSnapshot`을 직접 만든다(dev-b worktree를 읽기만 해서 확인). 그래서 이 작업은 실행 조작의 기존 공개 enum에 갈래를, 기존 공개 struct에 필드를 더하지 않는다(결정 9). 기록 문구도 그대로다(결정 6).
  - fixture는 더하기만이다. 그 fixture는 자기 `use`를 스스로 갖는 꼴이라 더한 함수가 T115의 포함을 깨지 않는다.

## 문제

1. **결과 단계는 있지만 사람 문구가 없다**
   - T101의 `RunResult::stages()`(20.2절)는 다섯 단계의 원래 사실을 빌려 준다.
   - 화면은 IO 유래 타입을 가르거나 Debug로 보이면 안 된다(C2 결정 3, `AGENTS.md` 4절 규칙 4의 취지).
   - 그러면 지금 표면으로는 단계를 그릴 수 없다. 단계마다 IO 유래 값이 든다.
     - ① Job: `JobStatus`, `RawJson`(error), `Observation::NotFound`의 `JobRejection`, `CancelOutcome`
     - ② Summary: `ResultState`(안의 `Unavailable`, `SummaryOutcome`), `SummaryFacts`(`SummaryRun`, `RawJson`, `SummaryFile`), `SummaryDisagreement`의 `JobStatus`
     - ③ Result: `ResultFileState`
       - `ReadFailed(FileError)`, `LinkFailed(InvalidContractId)`
       - `Read(ResultLinks)` 안의 `ResultFile`: `ResultPart`, `ResultLineKind`, `ResultLineProblem`, `ResultShapeError`, `ResultLimitation`, `ResultEvidence`
       - `ResultLinks`의 나머지: `LinkRoute`(`SourceLocatorUnavailable`), `HashStatus`, 줄마다 `RowLink`(`Unlinked::ResultNonRow(ResultLineKind)`)
     - ④ Timing: `UnavailableContent`
     - ⑤ Evidence: `SummaryFile`, `UnavailableContent`
2. **이유와 요청 오류에 사람 문구가 없다**
   - 이유: `ResultReason`(열일곱 갈래)과 그 안의 값
     - `SummaryLimitation`(열 갈래), `UnavailableContent`, `SummaryDisagreement`, `FileError`, `InvalidContractId`, `ResultLimitation`(여덟), `ResultShapeError`, `ResultLineProblem`, `LinkRoute`
   - 갈래 enum: `ReasonSource`(일곱), `SummaryAbsence`(일곱), `ResultFileState`(넷), `JobClass`(넷)
   - `ResultRequestError`(여섯)의 Display는 Debug를 그대로 쓴다.
3. **지금 표면**(main 298fc41과 대조했다)
   - `crates\hbs_project\src\results.rs`: `RunResult`, `stages()`, `reasons`, `ReasonSource`, `SummaryAbsence`, `JobClass`, `ResultFileState`, `SelectedResult`, `prepare_result`, `ResultInput`
   - `src\run\results.rs`: `ResultRequestError`, 읽기·다시 읽기·다시 잇기의 begin/finish, `result_snapshots()`
     - 게시 때마다 기록마다 `RunResult::assemble`을 다시 부른다(백그라운드 모델).
     - `SelectedResult`와 `ResultLinks`는 Arc로 다시 쓴다(20.4절).
   - 이미 있는 문구
     - `MOCK_NOTICE`, `ASSOCIATION_NOTICE`, `LOCATOR_NOTICE`
     - `TimingStage::notice()` "미확인(받는 길 없음)"
     - `LinkRoute::limitation()`, `CurrentDocument::notice()`
     - `ResultLinks::association_notice()`·`integration_notice()`
     - `InvalidContractId`의 Display(`hbs_catalog`)
     - `connection.rs`의 `file_error_text`(T114)
   - 다시 내보낸 IO 유래 타입은 모두 `hbs_hilbench`(접점 7)의 공개 enum·struct다. `results`·`run` 모듈이 다시 내보낸다(`ResultLineKind`, `SummaryLimitation`, `JobStatus`, `CancelOutcome` 등). `RawJson`은 `as_str()`로 원문을 준다.
   - `run_control.rs`(T111)는 같은 사실의 문구를 비공개 함수로 따로 만든다.
     - `unavailable_text`
     - `record_view` 안의 시작·관찰·취소·요약·job 문구
     - 22.5절의 `RecordView` 문구가 그 결과다.
4. **모델이 가르는 원래 사실은 이미 맞다**
   - 단계 순서, 이유의 출처, 부재의 갈래, 원문 보존은 T101 리뷰를 거쳤다.
   - 이 작업은 그 사실을 사람이 읽을 글로 옮기는 일만 한다.
5. **실행 패널에서 RESULT를 요청할 길이 없다**
   - `RunService`(20.1절)
     - `select_result(id, absolute_path, current, cx)`, `reread_result(id, current, cx)`, `relink_result(id, current, cx)`
     - 각각 `Task<Result<(), ResultRequestError>>`다.
     - begin/finish만 실행 큐에 넣고, 파일 읽기와 행 잇기는 큐 밖의 백그라운드에서 한다. 늦은 완료·밀림·forget 뒤 응답은 모델이 가른다.
   - `RunControlService`(22절)
     - `RunService` 엔터티를 비공개 필드로 갖는다. 결과 요청 메서드가 없다.
     - 그 엔터티는 `ConnectionService::run()`과 현재 Project의 실행 서비스가 같을 때 얻는다. 연결 서비스는 프로젝트가 열리면 연결과 상관없이 실행 서비스를 연다(21절).
     - 보이는 문서는 `Workspace::visible()`의 `OpenDocument`이고, `snapshot()`의 `document`가 게시된 지금 내용이다.
   - 실행 패널(T115·M6-2b)은 실행 조작 서비스만 받는다. 그래서 지금은 뷰만으로 RESULT를 고를 수 없다.

정해진 것(20절. 다시 정하지 않는다)
- 종합 판정 타입은 없다. 이유 목록은 비지 않고, 비어도 PASS가 아니다(20.3절).
- 단계 순서는 문서 05 §5 L68~L72다. 앞 단계의 미완료는 뒤 단계를 막지 않는다.
- Timing은 늘 미확인이다. SUMMARY files의 이름을 TRACE 등으로 짐작하지 않는다(HC-216).
- 종료 코드에 bench 코드 뜻(HC-111)을 붙이지 않는다(HC-220).
- `Executed=No`를 미실행으로 바꾸지 않는다(HC-126).
- command_results로 TC 수를 채우지 않는다(HC-120).
- terminal 시작 응답과 terminal 조회 관측은 다르다.

## 목표

1. M6-2b가 IO 유래 타입을 가르거나 `{:?}`로 보이지 않고 다섯 단계, 이유, RESULT의 줄, 요청 오류를 그릴 수 있다.
   - 보일 모든 사실이 셋 가운데 하나로 닿는다: `hbs_project`가 정의한 갈래, 준비된 사람 문구, 원문 문자열.
2. 문구는 사실을 옮길 뿐 판정하지 않는다.
3. 기존 표면의 뜻은 그대로다(더하기만).

## 매니저 결정

1. **나눔**
   - 이 작업은 `hbs_project`의 결과 모듈, 그 시험·fixture, 접점 2 문서 20절이다.
   - 실행 조작 서비스에는 두 가지만 한다: 문구를 함께 쓰려고 옮기는 일(결정 6), 결과 요청 길 더하기(결정 9).
   - 뷰, 실행 파일, 다른 모듈은 바꾸지 않는다.
   - 결과 단계 화면은 M6-2b다. 모자라면 멈추고 보고한다.
2. **덮을 사실**
   - 아래 사실마다 결정 3의 길로 문구가 닿아야 한다.
   - 문구의 낱말은 네가 정한다. 결정 5의 규칙을 지킨다.
   - ① **Job**
     - job 상태 원문과 `JobClass` 넷: 제공 안 됨 / active / terminal / 이 버전이 모르는 값과 원문
     - terminal 조회의 관측 여부(시작 응답이 terminal이어도 조회 관측이 아니다)
     - 종료 코드의 원래 토큰(`-0`, 큰 정수 그대로) 또는 제공 안 됨
     - error 원문 또는 제공 안 됨
     - 관찰 넷: 관찰 멈춤 / 관찰 중 / 찾지 못함과 code·message / terminal 관측
     - 취소
       - 요청 안 함
       - 수락(terminal 조회로 끝을 확인)
       - 거절과 code·message
       - 시도했으나 결과 없음(다시 보내지 않음). 응답 대기인지 결과 불명인지는 실행 조작만 안다. 단계 문구는 둘 가운데 하나로 단정하지 않는다.
     - 취소 증거의 원문 셋(arguments, response, detail. 없으면 제공 안 됨)
   - ② **Summary**
     - 요약 상태
       - 요청 전 / 응답 대기 / 이전 시도(다시 보내지 않음)
       - 사용 불가와 이유
       - 받음(종합 판정 아님) / 찾지 못함과 code·message / 거절과 code·message / 결과 불명
     - `facts()`의 각 값(HC-224). 값과 부재를 구분한다.
       - `run.passed`: 참 / 거짓 / 제공 안 됨
       - 실행 TC 수: 0 / N / 제공 안 됨
       - command_results 원문(TC 수가 아님) / 제공 안 됨
       - reporting_complete: 참 / 거짓 / 제공 안 됨
       - warnings 수와 원문 / 제공 안 됨
       - files의 이름별 있음 / 없음 / 모름과 원문, 또는 제공 안 됨
       - data 원문
     - 어긋남: job 상태 원문과 `run.passed`
     - 요약 증거의 원문
   - ③ **Result**
     - 파일 상태
       - 고르지 않음 / 읽는 중 / 읽음
       - 읽기 실패: 경로·동작·이유. T114의 파일 오류 문구와 같은 말이다.
       - 내부 연결 오류: `InvalidContractId`
     - 고른 경로와 사용자 선택 안내
     - 읽었으면
       - 파일: 한계 여덟, 형태 오류(UTF-8 아님의 위치, 머리 없음, 머리의 칸별 차이와 그 줄의 문제), 인코딩 방침(UTF-8만 읽음. 제안이고 연동 미검증), 근거 계약 ID와 상태
       - 연결: 연결 경로와 그 한계, 경로를 못 쓴 이유(`LocatorUnavailable`, 그 안의 `SourceLocatorUnavailable` 여덟), 해시 상태 넷과 해시 부재 일곱, 지금 문서 상태
       - **부분마다**(`file.parts`와 같은 차례)
         - BOM
         - UTF-8로 읽지 못한 바이트(변환하지 않음. 바이트 수)
         - 줄
           - 물리 줄 번호
           - 줄 종류: 머리 / 데이터 / 역할 없음 / 깨짐 / 데이터 아님(빈 줄 / 주석 같은 줄 / 공백뿐)
           - 원문 줄과 칸 원문. 해석하지 못한 칸은 그 사실을 보인다.
           - 줄 문제: 열 수(기대·실제), CSV 문제(위치·이유), SourceLine 형식 오류
           - 행 잇기
             - 이은 행 / 모호와 후보 수 / 슬롯만과 행 수 / 찾지 못함 / 불완전
             - SourceLine으로 이음과 다른 열·없는 열
             - 잇지 못한 이유 열두 갈래
   - ④ **Timing**: 미확인(받는 길 없음)과 받는 길이 없다는 사실
   - ⑤ **Evidence**
     - SUMMARY files의 이름별 있음 / 없음 / 모름과 원문. 이름에 종류를 짐작해 붙이지 않는다.
     - TRACE·snapshots·BLF는 받는 길 없음이다.
   - **이유**
     - `ResultReason` 열일곱 갈래와 안의 값
     - `LineProblem`은 물리 줄 번호를 함께 보인다.
     - `ReasonSource` 일곱의 이름
   - **요청 오류**: `ResultRequestError` 여섯
     - 실행 없음 / 고르지 않음 / 읽은 바이트 없음 / 나중 요청에 밀림 / 다른 모델 / 서비스 닫힘
3. **화면이 쓰는 길**(C2 결정 3과 같은 원칙)
   - 화면은 `hbs_project`와 순수 계층(`hbs_doc`)이 정의한 enum만 가른다. 보이는 글은 준비된 문구와 원문 문자열이다.
   - 다시 내보낸 IO 유래 타입(문제 1·2의 이름들)을 화면이 `match`로 가르거나 `{:?}`로 보이지 않아도 되게 한다.
     - RESULT의 부분·줄 종류처럼 화면이 갈라 그려야 하는 것은 `hbs_project` 정의의 갈래로 닿는다.
     - 행 잇기의 `RowLink`·`Unlinked`는 `hbs_project`의 enum이라 화면이 갈라도 된다. 그 안의 IO 유래 값(`Unlinked::ResultNonRow`의 `ResultLineKind`)은 문구로 닿는다.
     - 순수 계층의 `RowId`, `IndexedRowLookup` 등은 화면이 써도 된다(이동에 쓴다).
   - 꼴은 네가 정한다: Display 구현, 준비된 문구 구조, 설명 함수. 다른 크레이트의 타입에는 `hbs_project` 안에서 Display를 붙일 수 없다.
4. **준비 시점과 비용**(PF-1·PF-3, 20.4·20.5절)
   - 화면이 쓸 문구는 결과를 게시할 때 백그라운드에서 준비된다. 화면은 빌리기만 한다. render에서 문구를 만들지 않아도 된다.
   - RESULT 부분·줄의 문구
     - 읽기·잇기 때 한 번 준비한다.
     - job·요약 갱신으로 결과를 다시 준비할 때 RESULT 크기에 비례하는 일을 다시 하지 않는다(20.4절의 Arc 다시 쓰기).
   - 비용은 RESULT 크기와 이유 수에 선형이다. 포그라운드에 새 일이 없다.
5. **문구 규칙**
   - 고정 어휘(`ux.md` 3절)를 쓴다: 제공 안 됨, 미확인, 결과 불명, 이 버전이 모르는 값(원문과 함께), 연동 미검증, MCP mock 결과(실장비 결과 아님).
   - 원문 값은 그대로다. 다듬기, 숫자 고쳐 쓰기, `-0`·큰 정수 바꾸기, 따옴표 벗기기를 하지 않는다. 경로는 글자 그대로다(Debug 따옴표 없이).
   - 판정하지 않는다.
     - PASS·FAIL·성공·완료를 모델의 결론으로 쓰지 않는다.
     - job 상태와 `run.passed`는 hilbench가 준 원문으로만 보인다.
     - 준비 실패·TC 실패·취소·미실행(RUN-3)의 넷을 문구가 결론짓지 않는다. 그 사실의 출처(20.2절)를 옮길 뿐이다.
   - 없음과 제공 안 됨, 거짓과 부재, 0과 부재를 서로 다른 글로 보인다(FB-5).
6. **같은 사실은 같은 말**
   - job 상태, 관찰, 취소, 요약 상태, 사용 불가 이유처럼 실행 조작의 기록(22.5절)과 같은 사실은 같은 문구다.
   - 그 문구를 한 곳에 두려고 `run_control.rs`의 문구 함수를 옮겨도 된다.
     - `RecordView`의 모든 문구는 바이트까지 그대로다. `tests\run_control_consumer.rs`와 진행 중인 T115가 기댄다.
     - 큐 대기처럼 실행 조작만 아는 사실의 문구는 거기 남는다.
     - 취소를 시도했고 결과가 없는 경우는 예외다(결정 2 ①). 기록은 대기와 결과 불명을 가르지만 단계는 가를 수 없다.
   - 파일 오류는 T114의 문구를 그대로 쓴다.
7. **더하기만**
   - 기존 공개 타입·갈래·필드·함수·상수와 그 뜻을 바꾸지 않는다. `stages()`는 길이 5의 빌림 그대로다.
   - 예외는 `ResultRequestError`의 Display 하나다. Debug 대신 사람 문구가 된다. 이를 단정하는 시험이 경로 밖에 없음을 확인했다.
8. **접점 문서**
   - 20절에 소절 하나를 더한다. 문구 표면, 갈래별 문구 표, 준비 시점, 화면이 가르지 않을 타입의 목록을 담는다.
   - 20.1절의 요청 오류 문단에 그 소절로의 참조 한 줄을 더한다.
   - 22절에 결과 요청의 소절 하나를 더한다. 22.2절 표와 22.6절에는 줄을 더하기만 한다.
   - 다른 절은 건드리지 않는다. 특히 17절(T113), 19·21절(T114)이다.
9. **실행 조작에서 RESULT 요청**(M6-2b의 길)
   - 실행 조작 서비스에 기록 하나의 RESULT 고르기(사용자가 준 절대 경로 하나), 다시 읽기, 다시 잇기를 더한다. 더하기만 한다.
   - **기존 표면을 쓴다**: `RunService`의 세 요청(20.1절)을 그대로 부른다. 읽기, 잇기, 늦은 완료, 밀림, forget 뒤 응답을 다시 구현하지 않는다. 상대 경로도 거르지 않고 넘긴다(모델이 InvalidPath 읽기 실패로 둔다).
   - **지금 문서(`current`)**
     - 보이는 문서의 경로가 그 실행의 소스 경로(`RunSource.path`)와 같을 때만, 요청 시점에 게시된 그 문서의 스냅샷(`document`)을 준다.
     - 다르거나, 보이는 문서가 없거나, 형식 문서면 None이다. 다른 열린 문서를 찾거나 `.hbtc` 원천을 대신 주지 않는다(20.1절).
   - **조건**: 연결, terminal, 요약을 조건으로 두지 않는다(20.1절). 실행 서비스가 열려 있고 기록이 있으면 고를 수 있다.
   - **사용 불가와 오류**: 갈래와 사람 문구로 둔다.
     - 기록마다 세 요청의 가능 여부와 이유를 게시한다. 예: 실행 서비스 열기 전, 기록 없음, 고른 파일 없음(다시 읽기·다시 잇기), 읽은 바이트 없음(다시 잇기)
     - 즉시 거절한 요청은 실행 서비스에 가지 않는다.
     - 요청의 나중 오류(`ResultRequestError`: 밀림, 실행 없음, 서비스 닫힘 등)도 갈래와 문구로 보인다. 문구는 결정 2의 요청 오류 문구와 같다.
     - 파일 오류는 결과 단계의 읽기 실패에 있다. 요청 오류로 옮기지 않는다.
   - **한 번만**
     - 사용자 동작 하나에 실행 서비스 요청 하나다. 실패해도 다시 보내지 않는다.
     - 문서 편집, job 갱신, 파일 변경, 시각으로 저절로 다시 읽거나 다시 잇지 않는다. 파일 감시·폴링이 없다(PF-4).
     - 경로를 결과 폴더·stem·SUMMARY files·실행 소스에서 만들거나 고치지 않는다(20.4절, HC-122·HC-177). 고르는 대화상자는 M6-2b가 둔다.
   - **기존 규칙 그대로**
     - 시작·취소·조회의 한 번만 보내기, 큐, 조회 예약, 사용 가능 조건(22.2·22.3절)을 바꾸지 않는다.
     - 결과 단계의 뜻(20절)을 바꾸지 않는다. 읽는 중은 결과의 파일 상태로 보인다.
     - 프로젝트 세대가 바뀌면 이전 요청의 늦은 완료를 새 프로젝트의 게시에 적용하지 않는다(22.1절).
   - **더하기만의 뜻**
     - 새 메서드와 새 타입으로 둔다.
     - 기존 공개 enum(`UnavailableKind`, `Action`, `ActionPhase`, `*Display`)에 갈래를 더하지 않는다.
     - 기존 공개 struct(`ControlSnapshot`, `RecordView`, `RecordActions`, `Rejection`, `ActionProgress`, `ConfirmedInputs`)에 필드를 더하지 않는다.
     - 진행 중인 T115가 그 갈래를 빠짐없이 가르고 스냅샷을 직접 만들기 때문이다. 어긋나면 병합 순서에 따라 컴파일이 깨진다.
   - 비용: 세 요청의 가능 여부와 문구는 게시 때 준비되어 빌려 읽힌다(PF-1, 22.5절과 같은 꼴). 파일 IO는 기존대로 백그라운드다.
10. **담당과 리뷰.** 담당은 dev-a다. 리뷰는 reviewer-hbstudio-3이고 깊이는 전체다(공개 표면 더하기, 판정 금지와 원문 보존의 정직성 규칙). 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 4절 규칙 4, 8절, 9절
- `docs\04_CLI_MCP_연동_핵심.md` §5, `docs\05_HW_설정과_결과_핵심.md` §4~§7
- `docs\spec\requirements.md` RUN-3·RUN-4, `docs\spec\ux.md` 3절(고정 어휘와 규칙)
- `docs\architecture\quality-rules.md` PF-1·PF-3·PF-4, FB-2·FB-3·FB-5·FB-7·FB-8, TS-1·TS-12
- `docs\interfaces\hbs_project.md` 20절 전부, 22절 전부, 18절(행 잇기), 21절(실행 서비스를 여는 때)
- `docs\contracts\assumed-contract.md` HC-111·HC-120·HC-122·HC-126·HC-177·HC-216·HC-220·HC-224·HC-225
- 조율 폴더 `notes\drafts\C2-connect-ui-brief.md`(결정 3), `tasks\T115-run-panel\brief.md`(문제 3), `tasks\T111-run-control\`의 마지막 보고서와 리뷰
- `crates\hbs_project\src\results.rs`, `src\run\results.rs`, `src\rowlink.rs`, `src\rowlink\results.rs`, `src\connection.rs`(`file_error_text`), `fixtures\results.rs`, `tests\results_consumer.rs`, `src\run\tests\results_tests.rs`
- `crates\hbs_project\src\run_control.rs`, `src\run_service.rs`(결과 요청 셋), `src\workspace.rs`(`visible`), `fixtures\run_control.rs`, `tests\run_control_consumer.rs`
- `crates\hbs_hilbench\src\summary.rs`, `src\result.rs`, `src\locator.rs`, `src\job.rs`(읽기만. 문구를 만들 갈래의 정의)

## 제약

### 수정 가능 경로
- crates/hbs_project/src/results.rs
- crates/hbs_project/src/results/** (결과 모듈을 나눈다면)
- crates/hbs_project/src/run/results.rs
- crates/hbs_project/src/run/tests/results_tests.rs
- crates/hbs_project/src/run_control.rs (결정 6의 문구 옮기기와 결정 9의 결과 요청 더하기)
- crates/hbs_project/src/run_control/** (실행 조작 모듈을 나눈다면)
- crates/hbs_project/fixtures/results.rs (더하기만)
- crates/hbs_project/tests/results_*.rs
- crates/hbs_project/fixtures/run_control.rs (더하기만)
- crates/hbs_project/tests/run_control_*.rs (결과 요청의 소비자 시험. 기존 시험 파일은 더하기만)
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (20절에 소절 하나와 20.1절의 참조 한 줄, 22절에 소절 하나와 22.2·22.6절의 줄 더하기만. 17·19·21절과 다른 절은 건드리지 않는다)

### 접점
- 쓰는 접점: 접점 2(결과 20절, 행 잇기 18절, 실행 조작 22절, 연결의 실행 서비스 21절, 파일 IO의 `FileError`), 접점 7(요약·RESULT·job의 해석. `hbs_project`가 다시 내보낸 것만)
- 제안할 접점: 접점 2의 결과 단계 사람 문구(20절의 새 소절)와 실행 조작의 결과 요청(22절의 새 소절). 결과 단계 화면(M6-2b)이 쓴다

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.
- 대조한 것(main): `hbs_project`의 일반 의존(`hbs_hilbench`, `hbs_catalog`, `hbs_doc`)과 dev 의존(gpui `test-support`, `futures` `executor`)으로 결과 소비자 시험이 지금 돈다. 같은 길이다.

### 범위 밖
- 결과 단계 화면, RESULT 고르기 대화상자, 행·증거로 이동하는 화면 동작(M6-2b)
- 실행 조작의 기존 동작(시작·취소·조회·관찰 멈춤·해소·다시 관찰)과 그 공개 타입의 변경
- `RunService`·`RunModel`의 결과 요청 표면 변경(그대로 부른다)
- `rowlink`의 표면과 `hbs_view_problems`의 행 잇기 문구. 같은 뜻의 문구를 둘이 함께 쓰는 정리는 후속 후보로 보고서에 적는다.
- 결과 사실의 계산 변경(이유의 종류·순서, 단계 내용, 행 잇기 규칙), 저장 형식, hilbench 요청
- TIMING·TRACE·BLF·BATCH_SUMMARY를 받는 길(HC-216)

### 그 밖의 제약
- **기존 시험**: 아래 시험이 뜻을 바꾸지 않고 통과한다.
  - 결과: `tests\results_consumer.rs`, `src\run\tests\results_tests.rs`
  - 행 잇기: `src\rowlink\tests.rs`
  - 실행 조작: `tests\run_control_consumer.rs`. 기록 문구와 요청 수를 단정한다. 기존 시험은 바꾸지 않고, 새 시험은 더하기만 한다.
  - 실행·연결·검사: `src\run\tests.rs`, `tests\connection_consumer.rs`, `tests\inspection_consumer.rs`
  - 기존 fixture의 상수와 함수는 그대로다.
- **소비자 시험의 경계**
  - 문구와 결과 요청을 확인하는 소비자 시험은 공개 표면과 공유 fixture만 쓴다.
  - fixture로 상태를 만드는 줄 밖에서는 결정 3의 길만 쓴다. IO 유래 타입을 가르지 않고 `{:?}`를 쓰지 않는다.
  - 소비자 시험과 fixture에 `hbs_rpc`·`hbs_hilbench` 글자가 없다.
- **프로세스·시각**: 시험에서 hilbench, 대역 실행 파일, 실제 에이전트, 네트워크를 쓰지 않는다. sleep을 쓰지 않는다(TS-1).
- **사용자 정보**: fixture의 값은 명백한 가짜다(`FAKE` 경로, 가짜 job id). 실제 경로·장비 값을 넣지 않는다.
- **파일**: 시험이 만드는 RESULT 파일은 fixture의 `target\` 아래 가짜 자리에 두고, 성공하면 지운다(TS-12). 실제 Local AppData를 쓰지 않는다.
- **빌드**: gate는 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 문구 표면의 꼴, 타입, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**
   - 변경은 수정 가능 경로뿐이다. 매니페스트·lock이 그대로다.
   - 접점 문서는 20절의 새 소절과 20.1절의 한 줄, 22절의 새 소절과 22.2·22.6절의 더한 줄만 바뀐다.
   - 실행 조작의 기존 공개 enum·struct(결정 9의 목록)는 갈래와 필드가 그대로다(리뷰어가 diff로 확인).
   - 소비자 시험과 fixture에 `hbs_rpc`·`hbs_hilbench` 글자가 없다(리뷰어가 grep으로 확인).
2. **덮음**
   - 결정 2의 사실마다 그 상태를 만든 fixture 장면에서 기대 문구를 단정한다.
   - 기존 fixture 장면: CANCELLED, ERROR, RUNNING, UNKNOWN, PASSED_ZERO, FAILED_MISSING, EMPTY, NOT_FOUND, REJECTED, INVALID, `summary_unavailable()`, RESULT, BROKEN, HEADER_ONLY, NON_UTF8, BOM_CRLF, `read_error`
   - 모자란 장면은 fixture에 더한다. 예: 취소 수락·거절·결과 없음, 관찰 찾지 못함, 줄 종류 다섯과 데이터 아님 셋, 열 수·CSV 문제, 모호한 행.
   - 갈래가 있는 enum(문제 2의 이름들과 결정 2의 갈래)은 모든 갈래의 문구가 비어 있지 않고 서로 다르다. 제품 경로로 만들 수 없는 갈래는 크레이트 안 시험에서 값을 직접 만들어 확인한다. 예: 결과 쪽의 `LinkRoute::SourceLocator`, `LocatorUnavailable::Reported`.
3. **원문과 판정 금지**
   - 종료 코드 `-0`과 `987654321012345678901234567890`, `1e-10`이 든 data, `Executed=No`, `FAKE_REASON`이 문구 안에서 바이트 그대로다.
   - PASSED_ZERO의 `run.passed` 참과 실행 TC 0이 각각 원문 사실로 보인다. 어떤 문구도 PASS·성공·완료를 결론으로 쓰지 않는다.
   - FAILED_MISSING·EMPTY의 부재가 "제공 안 됨"이다. 0·거짓·빈 글로 바뀌지 않는다.
   - UNKNOWN의 상태는 이 버전이 모르는 상태라는 글과 원문 `fake_future_state`다.
   - Timing은 미확인이다.
4. **같은 말**(결정 6)
   - 대기 중인 조작이 없는 기록에서 단계의 job·관찰·취소·요약 문구가 `RecordView`의 같은 사실 문구와 같다. 시도했으나 결과 없는 취소는 뺀다(결정 6).
   - `tests\run_control_consumer.rs`가 바꾸지 않고 통과한다.
   - 읽기 실패의 문구가 T114의 파일 오류 문구와 같다.
5. **요청 오류**: `ResultRequestError` 여섯 갈래의 Display가 사람 문구다. Debug 꼴(`MissingRun(RunId(1))` 등)이 아니다.
6. **준비 시점과 비용**(결정 4)
   - 문구는 게시된 결과에서 빌려 읽힌다.
   - 큰 RESULT(예: 데이터 줄 1만 줄)를 고른 뒤 job 조회 갱신을 여러 번 게시해도 RESULT 부분 문구를 다시 만들지 않는다. 갱신 전후에 그 문구가 같은 Arc임을 시험이 확인한다(꼴이 다르면 같은 수준의 관찰로).
7. **결과 요청**(결정 9). 공개 표면과 실행 조작 fixture만 쓰는 소비자 시험으로 확인한다.
   - **고르기**
     - `target\` 아래 가짜 RESULT 파일을 고르면 그 기록의 결과가 읽는 중을 거쳐 읽음이 된다.
     - RESULT 단계의 줄·행 잇기와 이유가 그 파일 바이트의 것이다(20절의 뜻 그대로). 사용자 선택 안내가 있다.
   - **연결 없이**: 연결이 없는 상태(끊은 뒤, 또는 보관 기록을 복원하고 연결하지 않은 때)와 terminal 전에도 고르고 읽을 수 있다. 그때 연결 요청이 늘지 않는다.
   - **한 번만**
     - 결과 요청이 시작·조회·취소·요약 요청 수(Peer 기록)를 늘리지 않는다.
     - 고른 뒤 파일을 바꾸면, 다시 읽기 전까지 결과의 바이트가 그대로다. 다시 읽기 한 번 뒤에 새 바이트다.
     - 파일을 지운 뒤 다시 잇기가 디스크를 읽지 않고 앞의 바이트로 이어진다.
     - 가짜 시각을 진행하고 job 조회를 게시해도 저절로 다시 읽거나 다시 잇지 않는다.
   - **지금 문서**
     - 그 실행의 소스 문서가 보이면 지금 문서 상태가 같은 바이트이고, 편집한 뒤 다시 잇기면 다른 바이트다.
     - 다른 문서가 보이거나 보이는 문서가 없으면 지금 문서 제공 안 됨이다.
   - **사용 불가**: 아래가 각각 갈래와 사람 문구로 거절되고, 결과의 선택이 바뀌지 않는다.
     - 고르기 전의 다시 읽기·다시 잇기
     - 읽기 실패 뒤의 다시 잇기(읽은 바이트 없음)
     - 해소한 기록
     - 실행 서비스 열기 전
   - **늦은 완료**
     - 두 번 고르면 앞 요청의 완료가 새 선택을 덮지 않고, 앞 요청은 밀림으로 보인다.
     - 고른 뒤 바로 해소하면 늦은 완료가 기록을 되살리지 않는다.
     - 프로젝트를 바꾸면 이전 요청의 완료가 새 프로젝트의 게시에 나타나지 않는다.
   - 읽기 실패(없는 파일, 상대 경로)는 결과 단계의 파일 상태와 T114 파일 오류 문구로 보이고, 요청 오류가 아니다.
8. **기존**
   - 그 밖의 제약의 시험이 뜻을 바꾸지 않고 통과한다.
   - `stages()`의 길이와 차례, 이유 목록의 내용과 차례가 그대로다.
   - 실행 조작의 시작·취소·조회 규칙이 그대로다: `tests\run_control_consumer.rs`의 기존 시험을 바꾸지 않고 통과한다.
9. **문서와 보고**
   - 20절의 새 소절이 결정 3·4·5·8을 담는다. 22절의 새 소절이 결정 9를 담는다.
   - 보고서에 적을 것
     - 문구 표면의 꼴과 이유
     - 갈래별 문구 표: 근거(문서 05 §4~§7, HC 번호, 22.5절)와 함께
     - M6-2b가 쓸 길: 단계·이유·부분·요청 오류마다 무엇을 빌리는지
     - `run_control.rs`에서 옮긴 문구 함수의 범위
     - 결과 요청의 표면 표: 메서드, 가능 여부와 오류의 갈래·문구, 지금 문서를 고르는 규칙
     - M6-2b가 할 일: 대화상자로 받은 절대 경로를 넘기는 자리, 세 단추의 가능 여부를 읽는 자리
     - 후속 후보: 검사 패널과 함께 쓸 행 잇기 문구
     - 시험의 수와 시간, gate의 시간
   - gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- `ok:true`·Started·`passed`·`run.passed` 참·빈 이유 목록·reporting_complete 참·files.exists 참을 PASS나 완전한 증거로 쓰지 않는다(20.3절, 문서 05 §4·§7).
- 종료 코드에 0=pass 같은 bench 뜻을 붙이지 않는다(HC-111·HC-220).
- `Executed=No`를 미실행으로, command_results를 TC 수로 쓰지 않는다(HC-126·HC-120).
- SUMMARY files의 이름을 TRACE·snapshots·BLF로 짐작하지 않는다(HC-216).
- 반복 명령의 모호를 첫 후보로 고르지 않는다(FB-8). 실행 당시 행과 지금 문서의 행을 섞지 않는다(18.3절).
- 사용자가 고른 RESULT를 그 실행의 결과로 확인된 것처럼 쓰지 않는다. 늘 "사용자가 이 실행의 결과로 고름(연결 미검증)"이다(20.3절).
- RESULT 경로를 결과 폴더·stem·SUMMARY files에서 짐작하지 않는다(HC-122·HC-177).
- 메모리 fixture의 응답을 실제 hilbench의 응답처럼 쓰지 않는다. 결과 도구와 RESULT 형식은 연동 미검증이다(HC-215~225).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T116-result-text\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T116-result-text\brief.md`
- 창의 마지막 줄: `REPORT T116 r1 <커밋> gate=PASS|FAIL`
