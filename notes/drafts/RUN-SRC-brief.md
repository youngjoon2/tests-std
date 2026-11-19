# __TASK__ RUN-SRC 실행·검사 결과의 연결 출처(모델만): 증거마다 세션의 실행 파일과 대역 표시, 보관 판 4, 옛 기록은 출처 모름 (`hbs_project`)
- task: __TASK__-result-origin | assignee: __DEV__ | worktree: D:\hbstudio-wt\__DEV__
- branch: task/__TASK__-result-origin | base: main@__MAIN__ | Instruction-Rev: 13
- 리뷰: __REVIEWER__ | 리뷰 깊이: 전체

**배분 시점.** 담당 예정 dev-a의 T121(AI-2a)과 DBG-1a 뒤다. 이 초안은 main 32803c9(T120 병합)의 코드와 접점 문서로 대조했다(`reviewer.md` 2절). 앞의 두 작업이 병합되면 매니저가 기준 줄을 정한다.

**나눔.** 결과의 출처 싣기는 둘이다. 이 문서는 첫째다.
- **RUN-SRC(이 작업, 모델만)**: 출처를 증거에 싣고, 보관하고, 사람 문구로 준비한다.
- **RUN-SRC-b(뒤, 따로, 뷰만)**: 준비된 출처 문구를 화면에 보인다.
  - 실행 패널(`hbs_view_run`)의 기록과 결과 단계, 검사 패널(`hbs_view_problems`)의 hilbench 검사 결과
  - T119가 지금 `hbs_view_run`을 바꾸고 있고, 화면은 모델이 준비한 문구만 쓴다(C2 결정 3). 그래서 모델을 먼저 하고 뷰는 T119 병합 뒤에 둔다. 뷰 작업은 dev-b 큐가 길어 담당은 매니저가 그때 정한다.

대조한 것
- **표면**: 이 작업이 기대는 값은 모두 모델 안에 이미 있고 코드로 확인했다(문제 2). 새 IO·프로세스·조회가 필요 없다.
- **의존**: 매니페스트와 lock을 바꾸지 않는다.
- **경로 밖 시험**
  - 보관 판 번호(`"format"`가 3)를 단정하는 시험은 `src\run\tests.rs`와 `src\run\tests\debug_tests.rs`뿐이다(grep). 둘 다 수정 가능 경로 안이다.
  - `Evidence`·`RunRecord`·`InspectionResult`를 struct 글자로 만드는 곳은 `hbs_project` 안(`src`, `fixtures\results.rs`)뿐이다. 다른 크레이트에는 없다(main 32803c9에서 grep).
  - T119(`hbs_view_run`)가 먼저 병합된 뒤 그 시험이 이 struct를 글자로 만들면 경로 밖 시험이 깨진다. 그 경우 멈추고 보고한다(배분 때 매니저가 다시 확인한다).
- **겹침**
  - T121(`proposal_review`, 대화 대본), DBG-1a(`replay`, `service.rs`의 몇 줄)와 코드 파일이 겹치지 않는다.
  - 접점 문서는 같은 파일이다. 둘 다 문서 끝에 새 절을 더한다. 그래서 이 작업은 끝에 새 절을 두지 않고 기존 절 안의 줄과 소절만 고친다(결정 7).

## 문제

1. **결과의 출처가 남지 않는다**
   - `ux.md` 3절의 고정 문구: "대역 — 대역에서 온 모든 응답과 결과. 대역을 쓰는 동안 항상". `ux.md` 1절: 대역을 쓰는 동안 그 사실이 화면에 늘 보인다. `overview.md` I6: 대역은 명시적으로 지정할 때만 쓰이고 화면에 항상 표시된다.
   - 지금 대역 표시는 연결된 세션에만 있다(상태 표시줄의 연결 항목, 21.4절).
   - 실행 기록·보관 파일·검사 결과에는 어느 실행 파일, 어느 대역 세션에서 온 응답인지가 없다(21.2절: `RunSnapshot.executable`은 "저장 파일에 추가로 기록하지 않음").
   - 그래서 다음의 경우 결과가 대역에서 왔다는 사실이 사라진다.
     - 대역으로 실행한 뒤 끊고 다른 실행 파일로 다시 연결한다.
     - 앱을 다시 켠다(보관 기록이 관찰 멈춤으로 돌아온다).
     - 다시 연결한 세션에서 옛 job을 다시 관찰한다(조회는 새 세션이 하지만 시작은 옛 세션이 했다).
   - 검사 결과도 같다(보드 후속 후보 "검사 결과에 출처(대역) 싣기").
2. **지금 표면**(main 32803c9와 대조했다)
   - **대역 표시를 정하는 규칙**(21.4절, `connection.rs`의 `refresh`)
     - 연결 서비스는 세션 실행 파일(`snapshot.executable`)과 지식 공급의 불러온 지식(`LoadedKnowledge.source.executable`)이 PathBuf로 같을 때만 그 지식의 `surrogate`를 쓴다. 있으면 `Declared(시나리오)`, 없으면 `NotDeclared`, 같은 지식이 없으면 `Unchecked`다.
     - 새 연결 시도와 프로젝트 세대에서 Unchecked로 돌아간다.
     - `LoadedKnowledge.surrogate`는 CLI capabilities의 `hbstudio_surrogate` 객체에서 온다. Studio가 정한 대역의 계약이고 hilbench의 사실이 아니다(`hbs_hilbench` `wire.rs`, 가정 목록 머리말).
     - 대역 표시가 없다는 것은 실제 hilbench로 확인됐다는 뜻이 아니다(21.4절, 가정 목록 머리말).
   - **같은 꼴의 비교가 이미 셋**: 연결의 대역 표시, 검사의 `InspectionLocatorSupport::assess(knowledge, executable)`, 실행 모델의 `debug_support()`. 셋 다 "지식의 실행 파일 = 세션 실행 파일"을 따로 비교한다.
   - **실행 모델이 이미 가진 값**
     - 세션 실행 파일: `RunModel::connect(executable)`이 `self.executable`에 둔다(`RunSnapshot.executable`).
     - 지식: 연결 서비스가 지식이 게시될 때마다 실행 큐의 `set_debug_knowledge(Option<Arc<LoadedKnowledge>>)`로 넘긴다(21.1절 6). 그 안에 `source.executable`과 `surrogate`가 있다.
     - 증거: `Evidence { arguments, response, detail }`가 시작·마지막 조회·마지막 성공 관측(`snapshot_evidence`)·취소·요약에 있다.
   - **검사 서비스가 이미 가진 값**: `set_knowledge`로 받은 지식과, 요청 때 연결된 실행 파일(위의 `assess`에 넘기는 값). 결과는 `RevisionBound<InspectionResult>`이고 메모리에만 있다(19.4절).
   - **보관 형식**(`run\codec.rs`): 지금 **판 3**을 쓰고 1~3을 읽는다. 판마다 선택 키를 더하는 꼴이다(판 2 authoring, 판 3 debug_start). 모르는 판·추가 키·null·자료형 오류를 거절한다(9.3절, 판 2는 15.11절, 판 3은 16.5절).
   - **결과 문구**(20.6절): `RunResult.text: Arc<RunResultText>`가 게시 작업의 백그라운드에서 준비된다. `JobText`·`SummaryText`에 `evidence: EvidenceText`가 있다.
   - **RESULT 파일**: 사용자가 고른 파일이다. 세션의 응답이 아니다. "사용자가 이 실행의 결과로 고름(연결 미검증)"이 이미 붙는다.

정해진 것(다시 정하지 않는다)
- 대역 표시는 capabilities의 대역 계약으로만 정한다. 실행 파일 이름, MCP serverInfo, 응답 모양으로 추론하지 않는다(21.4절).
- 대역 표시가 없다는 것은 "실제 hilbench 확인"이 아니다.
- 없는 값은 없다고 보인다. 기본값·0·"정상"으로 채우지 않는다(`AGENTS.md` 2절 5, FB-5).

## 목표

1. hilbench 세션이 낸 증거마다(실행 기록의 응답·오류, 검사 결과) 그 세션의 실행 파일과 대역 표시가 함께 있다.
2. 앱을 다시 켜도 보관 기록의 출처가 그대로다. 출처를 모르는 옛 보관 기록은 "출처 모름"으로 보인다.
3. 화면(RUN-SRC-b)이 IO 유래 값을 가르지 않고 출처를 사람 문구로 보일 수 있다.

## 매니저 결정

1. **나눔**
   - 이 작업: `hbs_project`의 실행 모델·보관·결과 문구·실행 조작 기록·검사 결과·연결의 대역 판정 공유, 그 시험·fixture, 접점 문서의 해당 줄
   - 뷰, 실행 파일, `hbs_hilbench`, 대역(`hbs_hilbench_double`)은 바꾸지 않는다. 모자라면 멈추고 보고한다.
2. **출처의 뜻**
   - 출처는 그 증거를 낸 **연결 세션**의 것이다. 두 값으로 이룬다.
     - 실행 파일: 그 세션에 넘긴 경로 원문. 없으면 "실행 파일 제공 안 됨"이다.
     - 대역 표시: 21.4절의 세 값(확인 안 됨 / 대역 표시 없음 / 대역과 시나리오 원문)
   - 대역 표시는 그 증거를 기록할 때 그 세션에 대해 알려진 값이다. 뒤에 바꾸지 않는다. 다른 실행 파일로 다시 연결해도, 지식이 다시 불러와져도 이미 기록한 출처는 그대로다.
   - **판정 규칙은 하나다.** 연결 표시(21.4절)와 증거의 출처가 같은 함수에서 나온다. 이미 있는 셋째 비교(검사의 locator 판정, 디버그 판정)의 실행 파일 비교도 그 함수로 모을지는 네가 정한다. 대역 판정만은 반드시 하나다(`AGENTS.md` 8절).
3. **무엇에 싣나**
   - **실행 기록**: hilbench 세션의 응답·오류를 담는 증거마다 싣는다. 시작, 마지막 조회, 마지막 성공 관측, 취소, 요약이다.
     - 응답 없이 Studio 안에서 끝난 것(보내기 전 거절, intent만)에는 세션 출처를 지어내지 않는다.
     - 한 기록 안에서 증거마다 출처가 다를 수 있다. 예: 시작은 대역 세션, 다시 관찰한 조회는 다른 실행 파일의 세션
   - **검사 결과**: 요청 때의 세션 출처를 싣는다. 결과와 같은 수명이다(메모리).
   - **싣지 않는 것**: 사용자가 고른 RESULT 파일(세션의 응답이 아니다. 기존 연관 안내 그대로), 디버그 관측(`record.debug`)의 출처(M7 화면 작업 때 다룬다), 지식 공급의 CLI 조회(지식 상태 항목이 이미 대역을 보인다)
4. **보관(판 4)**
   - 상태 JSON을 **판 4**로 쓰고 1~4를 읽는다. 출처를 담는 선택 키의 이름과 자리는 네가 정한다. 판 4도 추가 키·null·자료형·중복을 지금처럼 거절한다.
   - 판 1~3에서 읽은 증거의 출처는 **모름**이다. 기본값으로 채우지 않는다.
   - 모름은 판 4로 다시 써도 모름으로 남는다. 옛 기록에 새로 붙는 증거(예: 다시 관찰한 조회)는 그때의 세션 출처를 가진다.
   - 출처는 기존 쓰기 때 함께 저장한다. 출처 때문에 쓰기를 더하지 않는다.
   - 이 판의 파일을 이전 앱이 열면 기존 규칙대로 "모르는 판"으로 사용 불가다. 이것을 접점 문서와 보고서에 적는다.
5. **문구**(C2 결정 3)
   - 화면이 출처를 보일 수 있도록 준비된 문구를 둔다. 실행 기록의 증거별(결과 단계의 Job·Summary와 시작), 검사 결과다. 자리와 꼴은 네가 정한다.
   - 뜻과 낱말
     - 대역: "대역 <시나리오 원문>"(`ux.md` 3절의 고정 문구)
     - 대역 표시 없음: "대역 표시 없음(실제 hilbench 확인 아님)"처럼 실제 확인이 아님을 함께 적는다. "설치본", "실제", "정상"만으로 쓰지 않는다.
     - 확인 안 됨: "대역 여부 확인 안 됨"
     - 모름: "출처 모름(이전 판 보관 기록)"처럼 모르는 까닭을 적는다.
     - 실행 파일 경로 원문. 없으면 "실행 파일 제공 안 됨"
   - 문구는 게시 작업의 백그라운드에서 준비한다(20.6절과 같은 꼴). render나 포그라운드에서 만들지 않는다.
6. **공개 표면은 더하기만 한다**
   - 새 필드·새 타입·새 메서드를 더한다. 기존 필드·갈래의 뜻은 바꾸지 않는다.
   - 기존 공개 enum에 갈래를 더하지 않는다(뷰가 가를 수 있다).
   - 기존 struct에 공개 필드를 더하면 크레이트 밖에서 그 struct를 글자로 만드는 곳이 없는지 확인한다(지금은 없다). 있으면 멈추고 보고한다.
7. **접점 문서**: 아래 줄과 소절만 고친다. 문서 끝에 새 절을 두지 않는다.
   - 9.3절: 지금 쓰는 판 4, 출처 키, 판 1~3의 모름, 이전 앱의 사용 불가. 15.11·16.5절의 판 줄은 그 판의 기록으로 두고 고치지 않는다.
   - 21.2절의 `RunSnapshot.executable` 줄: "저장 파일에 추가로 기록하지 않음"을 지금의 사실로 고침
   - 21절 끝에 새 소절 하나(예: "21.7 결과의 연결 출처"): 출처의 뜻, 판정 규칙, 싣는 곳, 문구 표
   - 19.4절: 검사 결과의 출처 한두 줄
   - 20.6절: 결과 문구 표에 출처 줄
8. **담당과 리뷰.** 담당은 __DEV__(코어·연동)다. 리뷰는 __REVIEWER__이고 깊이는 전체다(보관 형식, 정직성 라벨). 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절, 6절(보호 경로), 8절, 9절
- `docs\spec\ux.md` 1절(대역 표시), 3절(고정 문구 "대역", 규칙). `docs\architecture\overview.md` I6
- `docs\architecture\quality-rules.md` FB-5, PF-1·PF-3, TS-1·TS-12
- `docs\interfaces\hbs_project.md` 9.3~9.4절, 15.11절(판 2), 16.5절(판 3), 19.4절, 20.6절, 21절 전부, 22.5절
- `docs\interfaces\hbs_hilbench.md`의 대역 표시(capabilities의 `hbstudio_surrogate`), `docs\contracts\assumed-contract.md` 머리말의 "대역 표시"
- `crates\hbs_project\src\connection.rs`(`refresh`의 대역 판정), `src\run\mod.rs`(`Evidence`, `connect`), `src\run\debug.rs`(`set_debug_knowledge`, `debug_support`), `src\run\codec.rs`, `src\inspection.rs`(`InspectionLocatorSupport::assess`, `InspectionResult`), `src\results\text.rs`
- `crates\hbs_project\fixtures\results.rs`·`run_control.rs`·`connection.rs`·`inspection.rs`

## 제약

### 수정 가능 경로
- crates/hbs_project/src/run/**
- crates/hbs_project/src/run_service.rs
- crates/hbs_project/src/connection.rs
- crates/hbs_project/src/inspection.rs
- crates/hbs_project/src/inspection/**
- crates/hbs_project/src/results.rs
- crates/hbs_project/src/results/**
- crates/hbs_project/src/run_control.rs
- crates/hbs_project/src/run_control/**
- crates/hbs_project/fixtures/results.rs
- crates/hbs_project/fixtures/run_control.rs
- crates/hbs_project/fixtures/connection.rs
- crates/hbs_project/fixtures/inspection.rs
- crates/hbs_project/tests/result_origin*.rs
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (결정 7의 줄과 소절만. 다른 절, 특히 T121·DBG-1a가 더한 절은 건드리지 않는다)

### 접점
- 쓰는 접점: 접점 2(실행 상태 9절, 검사 19절, 결과 20절, 연결 21절, 실행 조작 22절), 접점 7(대역 표시의 계약)
- 제안할 접점: 접점 2의 결과 출처(결정 7의 줄과 새 소절). RUN-SRC-b가 쓴다.

### 승인된 의존성 변경
- 없다. 매니페스트와 lock을 바꾸지 않는다.

### 범위 밖
- 화면 표시(RUN-SRC-b), 실행 파일
- 디버그 관측의 출처, RESULT 파일의 출처, 지식 공급의 CLI 조회 출처
- 대역 판정 규칙 자체의 변경(21.4절 그대로), capabilities를 더 조회하기
- 옛 보관 파일의 출처를 추정해 채우기, 보관 파일을 판 4로 미리 바꿔 쓰기(기존 쓰기 때만)
- hilbench가 자기 판·식별을 알리는 길(가정 목록에 없다)

### 그 밖의 제약
- **기존 시험**: `hbs_project`의 실행·연결·검사·결과·실행 조작 시험이 뜻을 바꾸지 않고 통과한다. 보관 판 번호를 단정하는 기존 시험(`src\run\tests.rs`, `src\run\tests\debug_tests.rs`)은 새 판으로 바꾸고, 판 3 파일을 읽는 확인을 남긴다. 그 밖의 단정은 약하게 하지 않는다.
- **fixture**: 기존 손으로 쓴 응답 바이트는 바꾸지 않는다. 구조체 글자에 새 필드를 채우는 줄과 새 장면만 더한다. 실행 파일 경로는 `target\` 아래 가짜 자리나 명백한 가짜 값이다.
- **보관 파일의 사용자 경로**: 실행 파일 경로는 사용자 PC의 상태 폴더(Local AppData)에만 저장된다. 시험·fixture·보고서에 실제 사용자 경로를 넣지 않는다(`AGENTS.md` 3절).
- **프로세스**: 시험은 기존 메모리 상대와 fixture만 쓴다. hilbench·대역 실행 파일을 띄우지 않는다.
- **빌드**: gate는 `tools\gate.ps1`을 그대로 돌린다(`-j 2`, T080). gate 밖의 cargo도 `-j 2`다. 자기 worktree의 cargo는 한 번에 하나다.
- 타입·필드 이름, 보관 키의 모양, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**
   - 변경은 수정 가능 경로뿐이다. 매니페스트·lock이 바뀌지 않는다.
   - 기존 공개 enum에 갈래가 늘지 않는다. 새 문구에 Debug 글자가 없다(리뷰어가 diff와 grep으로 확인).
2. **판정 규칙 하나**
   - 대역 판정이 한 함수다. 연결 표시와 증거 출처가 그것을 쓴다.
   - 같은 지식·실행 파일에서 둘이 같은 값인지 세 값 모두에서 보는 시험이 있다.
3. **실행 기록의 출처**. 메모리 상대와 fixture로 확인한다.
   - 대역을 선언한 지식과 같은 실행 파일로 연결해 시작하면, 시작 증거의 출처가 그 실행 파일과 "대역 <시나리오>"다.
   - 대역을 선언하지 않은 지식이면 "대역 표시 없음(…)"이고, 같은 실행 파일의 지식이 없으면 "대역 여부 확인 안 됨"이다.
   - 대역 세션에서 시작한 뒤 끊고 다른 실행 파일로 다시 연결해 다시 관찰하면, 시작 증거는 대역 출처 그대로이고 새 조회 증거는 새 세션의 출처다.
   - 기록한 뒤 지식이 바뀌어도 기록된 출처가 그대로다.
   - 보내기 전에 거절된 시작에는 세션 출처가 없다.
4. **보관**
   - 판 4로 쓰고, 다시 열면 증거별 출처가 같다.
   - 판 1·2·3 파일을 읽으면 증거의 출처가 "모름"이다. 그 기록을 판 4로 다시 써도 모름이다. 거기에 새 조회가 붙으면 그 조회만 새 출처다.
   - 판 4의 추가 키·null·자료형 오류를 거절한다.
   - 판 5 이상은 모르는 판으로 거절한다.
5. **검사 결과의 출처**: 대역 세션과 그렇지 않은 세션에서 낸 검사 결과가 각각 그 출처를 가진다. 연결을 바꾼 뒤에도 이전 결과의 출처가 그대로다.
6. **문구**
   - 네 갈래(대역, 표시 없음, 확인 안 됨, 모름)와 실행 파일 없음의 준비된 문구가 결정 5의 뜻이다.
   - "대역 표시 없음"의 문구가 실제 확인이 아님을 말한다.
   - 문구는 게시 작업에서 준비되고, 화면은 IO 유래 값을 가르지 않고 읽을 수 있다.
7. **기존**: 그 밖의 제약의 시험이 뜻을 바꾸지 않고 통과한다. 출처 때문에 상태 파일 쓰기 횟수가 늘지 않는다(기존 쓰기 지점의 수가 같다).
8. **문서와 보고**: gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다. 보고서에 다음을 적는다.
   - 출처의 공개 표면, 보관 키의 모양과 판 4의 읽기 규칙
   - 판정 함수의 자리와 그것을 쓰는 곳
   - 문구 표(근거 절)
   - RUN-SRC-b가 쓸 곳(실행 패널·검사 패널이 읽을 필드나 메서드)
   - 시험의 수와 시간, gate의 시간

## 추측 금지

- 실행 파일 이름·경로·serverInfo·응답 모양으로 대역 여부를 정하지 않는다.
- 대역 표시가 없다는 것을 실제 hilbench나 설치본의 확인으로 쓰지 않는다.
- 옛 보관 기록의 출처를 지금 연결이나 지금 지식으로 채우지 않는다.
- 같은 실행 파일 경로라도 다른 세션의 출처를 이어 붙이지 않는다. 출처는 증거를 낸 세션의 것이다.
- 출처가 대역이 아니라는 것을 결과의 신뢰나 PASS로 쓰지 않는다. 결과의 판정 규칙(20절)은 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\__TASK__-result-origin\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\__TASK__-result-origin\brief.md`
- 창의 마지막 줄: `REPORT __TASK__ r1 <커밋> gate=PASS|FAIL`
