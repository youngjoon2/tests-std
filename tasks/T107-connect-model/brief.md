# T107 hilbench 연결 모델 1차(C1): 실행 서비스 열기, 명시적 연결, 연결 스냅샷 (`hbs_project`)
- task: T107-connect-model | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T107-connect-model | base: main@0884b7d0f422fa45690323aa03d9fbdbe748be6f | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준 main에는 T104(검사 패널 1차)와 T105(슬롯 편집 1부. `hbs_project`의 catalog 읽기와 접점 2 문서 한 줄)가 있어야 한다. 둘 중 하나라도 없으면 시작하지 말고 보고한다.

이 초안은 main c99e3d5와 각 브랜치(T104 1f9aaa5, T105 r2 e7da67d)로 대조했다(`reviewer.md` 2절).
- **표면**: 기대는 표면을 코드로 확인했다(문제 3).
  - 실행 모델의 backend는 `pub(super)`라 `hbs_project` 밖의 시험이 연결을 흉내 낼 공개 길이 없다. 이 작업이 그 길을 만든다(결정 8).
- **의존**: 매니페스트와 lock은 그대로다. `hbs_project`의 dev 의존(gpui `test-support`, `futures` `executor`)으로 충분하다.
- **경로 밖 시험**
  - 조립 3차의 시험은 "실행 서비스가 열리지 않는다(`Project::run()`이 None)"를 단정한다.
  - 그래서 이 작업은 `Project`·`Workspace`가 스스로 실행 서비스를 열게 바꾸지 않는다(결정 2). 연결 모델이 만들어진 앱에서만 연다. 그 모델을 실행 파일에 잇는 것은 C2다.
- **겹침**: T105는 기준에 들어 있다. 진행 중인 다른 작업(T106, 조립 3차, M2-C2)은 `hbs_project`를 고치지 않는다.

근거 문서: 조율 폴더 `notes\drafts\hilbench-connect-plan.md`, 결정 기록 55(D1 상태 폴더, D2 명시적 연결, D3 대역 표시)

## 문제

1. **앱에서 hilbench 세션을 만들 길이 없다**
   - hilbench 검사·실행·디버그는 `RunModel`의 연결된 MCP 세션을 쓴다(접점 2 문서 9.1·16.1·19.2절).
   - 세션은 `connect`로만 생기고, `connect`는 실행 기록 저장소가 준비돼 있어야 한다(`storage_ready`).
   - 저장소는 호출자가 주는 상태 폴더에 있다(9.3절). 지금 앱에서는 아무도 다음을 하지 않는다.
     - 실행 서비스를 열기
     - `connect`를 부르기
     - 지식을 검사 서비스와 디버그에 넘기기
     - 연결 상태를 게시하기
2. **MCP 세션에는 대역 표시가 없다**
   - 대역은 CLI capabilities의 `hbstudio_surrogate`로만 자기를 밝힌다. MCP의 `serverInfo`는 자리표시다(대역 README "대역 표시", "메서드와 초기화").
   - 같은 실행 파일의 capabilities와 묶는 것은 모델 계층의 일이다(접점 7 §6).
   - 요구사항: "대역은 쓰이는 동안 화면에 항상 표시된다"(`requirements.md` P-3).
3. **지금 표면**(main c99e3d5와 대조했다)
   - **실행 서비스**
     - `Project::open_run(state_directory: Option<PathBuf>, cx) -> Task<Result<Entity<RunService>, ServiceError>>`(10.6절)
       - 프로젝트당 하나다. 열린 것이 있으면 같은 엔터티를 준다. 여는 중의 중복 호출은 `RunOpening`이다.
       - 열기만으로 연결·실행하지 않는다.
       - 실제 클라이언트로 연다. 시험용 backend를 받는 길은 없다.
     - `Project::run() -> Option<&Entity<RunService>>`
     - `RunService`
       - `execute(op, cx)`: `RunModel`을 받는 async 조작을 차례로 한 번씩 처리한다. 한 조작이 끝나지 않으면 뒤의 조작도 기다린다.
       - `connection() -> &ConnectionSnapshot`, `snapshot() -> &RunSnapshot`(`storage_error`, `debug_support` 포함)
       - `inspections(cx) -> Entity<InspectionService>`
     - `RunService::from_model(model, driver, cx)`: 공개다. 하지만 `RunModel`을 만드는 공개 길은 `RunModel::open`(실제 `Client`)뿐이고, `with_backend`와 `Backend` 트레이트는 `pub(super)`다.
   - **실행 모델**(`hbs_project::run`)
     - `connect(executable: Option<PathBuf>)`: 명시적 사용자 연결. 이전 세션을 닫고 회수한 뒤 같은 작업 폴더로 세션 하나를 준비한다.
     - `close()`: stdin 닫기와 회수를 기다린다. 강제 종료가 없고, 끝나지 않을 수 있다(`hbs_hilbench` session "This future may never finish").
     - `storage_error()`, `set_debug_knowledge(Option<Arc<LoadedKnowledge>>)`(16.1절: "조립부는 `LoadedKnowledge`가 바뀔 때 `execute` 안에서 … 호출한다")
     - `ConnectionState::{Dormant, Connected, Disconnected(DisconnectReason)}`. 이유는 `Transport(EndReason)`, `StreamEnded{last_fault}`, `DriverDropped`이고, 최근 사건 16개를 담는다.
   - **저장소**(9.3절, `run/store.rs`)
     - 절대 경로를 받는다. 기본값과 fallback이 없다. 없으면 그 자리만 만든다.
     - 작업 폴더 안과 그 아래는 거절한다.
     - 작업 폴더마다 `run-<hash>.json`과 공유 불가 `.lock`을 둔다. 같은 작업 폴더를 두 모델이 열면 뒤의 것은 임차 오류다.
     - 경로를 주지 않으면 "run-state directory was not supplied"다.
   - **검사 서비스**: `set_knowledge(Option<Arc<LoadedKnowledge>>, cx)`(19.1절 3). 세션의 실행 파일과 지식의 실행 파일이 다르면 `ExecutableMismatch`이고, 모델이 이미 가른다.
   - **지식 공급**: `KnowledgeSupply::snapshot().loaded: Option<Arc<LoadedKnowledge>>`. `LoadedKnowledge`에는 `source.executable`, `source.root`, `surrogate: Option<String>`(같은 실행 파일의 CLI capabilities에서 옴)이 있다. 설정과 `Workspace`를 관찰해 다시 조회한다.
   - **설정**
     - `SettingsService::snapshot().path(SettingKey::Hilbench) -> Option<&PathState>`
     - `PathState::{Checking, FilePresent{path, default_location}, Unavailable{path, reason}}`
   - **위치**
     - `SettingsLocations.local_app_data: Result<PathBuf, SettingsProblem>`. 시작 때 known folder API로 한 번 얻는다. 시험과 견본은 주입한다.
     - 같은 꼴의 앞선 예가 둘 있다.
       - `conversation::LaunchService::new(settings, &SettingsLocations, cx)`
       - 대화 폴더 `<LocalAppData>\hbstudio\conversations`(`conversation/backend.rs`의 `reserve`)
   - **프로세스**: hilbench 세션은 `Termination::Cooperative`다. 앱이 끝나도 kill-on-close Job이 없고 stdin만 닫힌다(접점 10 문서 "두 종료 정책").

정해진 것(결정 기록 55. 다시 정하지 않는다)
- **D1**: 상태 폴더는 Local AppData 아래 `hbstudio\run-state\`이고 설정이 아니다. 작업 폴더별 하위 폴더는 두지 않는다(파일이 이미 작업 폴더별이다).
- **D2**: 연결은 명시적 동작이다. 자동 연결, 자동 재연결, 실패 뒤 재시도가 없다.
- **D3**: 대역 표시는 연결한 실행 파일과 같은 실행 파일의 capabilities로만 정한다. 묶을 수 없으면 "대역 여부 확인 안 됨"이다. "실제 hilbench"라고 쓰지 않는다.

## 목표

1. 앱이 프로젝트마다 실행 서비스를 상태 폴더와 함께 연다. 프로세스는 띄우지 않는다.
2. 화면이 명시적 연결·끊기를 부를 수 있다. 연결 전 조건과 실패가 원인과 원문으로 보인다.
3. 화면이 읽을 연결 스냅샷 하나가 있다. 상태, 실행 파일, 작업 폴더, 상태 폴더, 대역 표시, 연동 미검증, "다시 연결하면 적용"을 담는다.
4. 지식이 검사 서비스와 디버그에 이어진다.
5. 화면 작업(C2)이 프로세스 없이 모든 연결 상태를 만들어 시험할 수 있다.

## 매니저 결정

1. **나눔**
   - 이 작업: `hbs_project`의 연결 모델, 그 시험과 소비자 fixture, 접점 2 문서의 새 절
   - **C2**(화면·조립, dev-b): 상태 표시줄의 연결 항목, 실행 파일에 연결 모델을 만들어 잇기, 검사 패널의 연결 사유 문구
   - **M6·M7**: 실행 패널(시작·관찰·취소·보관 job의 `reconnect`·결과), 디버그 화면
   - `hbstudio`, 뷰, 키트, 셸, `hbs_hilbench`, `hbs_rpc`, 대역은 바꾸지 않는다. `quality-rules.md` ST-6의 파일 자리 문장은 매니저가 고친다.
2. **실행 서비스를 여는 곳**
   - 새 연결 모델이 `Workspace`를 따라 프로젝트가 생길 때 그 프로젝트의 `open_run(Some(상태 폴더))`를 부른다.
   - `Project`와 `Workspace`는 스스로 열지 않는다. 조립 3차의 시험과 지금 앱의 동작이 그대로다.
   - 프로젝트가 바뀌면 새 프로젝트의 것을 연다. 이전 프로젝트를 붙잡아 두지 않는다. 놓인 서비스는 지금처럼 협조적으로 닫힌다.
   - 여는 일은 백그라운드 IO뿐이다(PF-3). 시작이 hilbench를 기다리지 않는다(PF-5).
3. **상태 폴더(D1)**
   - `SettingsLocations.local_app_data`에서 `<그 경로>\hbstudio\run-state`를 만든다. 생성자가 위치를 받는 꼴은 `LaunchService::new`를 따르기를 권한다.
   - Local AppData를 얻지 못했으면 그 원인으로 사용 불가다.
   - 폴더를 만들거나 확인하는 것은 지금 저장소의 규칙 그대로다. 실패는 `storage_error`의 경로·이유·원문이다.
   - 다른 자리로 대신하지 않는다. 환경 변수를 읽지 않는다(ST-4, FB-4).
4. **연결 전 조건과 실패**
   - 연결 동작은 다음이 모두 참일 때만 `connect(Some(설정 1의 경로))`를 한 번 큐에 넣는다.
     - 프로젝트가 있다.
     - 실행 서비스가 열렸다.
     - 저장소 오류가 없다.
     - 설정 1이 `FilePresent`다.
     - 연결·끊기가 진행 중이 아니다.
   - 아니면 보내지 않는다. 각 이유를 구분해 게시한다.
     - 프로젝트 없음
     - 실행 기록을 여는 중
     - 저장소 오류(경로·이유·원문. 임차 오류 포함)
     - 설정 1 확인 중
     - 설정 1 사용 불가(설정의 이유 그대로)
     - 진행 중
   - `connect`의 실패는 `RunError` 원문 그대로 남긴다. 다시 보내지 않는다.
   - 사용자가 다시 누르는 것이 다음 시도다.
5. **연결 스냅샷**
   - 화면이 관찰할 엔터티 하나가 다음을 게시한다. 모양은 네가 정한다.
     - **상태**: 연결 안 됨 / 사용 불가(이유) / 연결 중 / 연결됨 / 끊는 중 / 끊김(이유)
     - **이번 세션의 실행 파일**, 작업 폴더(프로젝트 root), 상태 폴더 경로
     - **대역 표시**(결정 6)
     - **연동 미검증**과 근거 계약: 기존 계약 목록을 그대로 쓴다. 새 HC를 지어내지 않는다.
     - **"다시 연결하면 적용"**(결정 7)
     - **끊김의 이유**: `DisconnectReason` 원문과 최근 사건
   - 연결 상태는 `RunService::connection()`이 근원이다. 연결 모델이 따로 추정하지 않는다.
     - `Connected`를 본 뒤 `Disconnected`가 오면 끊김이다.
     - 연결 동작이 끝나기 전에는 연결 중이다.
   - 기능별 사용 가능 여부는 기존 판정이 낸다: 검사 19.2절, 디버그 16.1절, 시작 9.1절. 스냅샷이 "검사 가능" 같은 값을 따로 만들지 않는다.
6. **대역 표시(D3)**
   - 이번 세션의 실행 파일과 `LoadedKnowledge.source.executable`이 같은 지식만 쓴다. 경로 같음은 기존 `ExecutableMismatch`의 비교와 같은 기준이다.
     - 그런 지식의 `surrogate`가 `Some(시나리오)`면 "대역 <시나리오>"다.
     - `None`이면 대역 표시를 하지 않는다. 그렇다고 실제 hilbench로 확인됐다는 뜻은 아니다. 연동 미검증은 그대로다.
     - 세션 동안 그런 지식이 한 번도 없었으면 "대역 여부 확인 안 됨"이다.
   - 세션 중에 같은 실행 파일의 지식이 새로 오면 그것으로 바꾼다. 다른 실행 파일의 지식은 이 세션의 표시를 바꾸거나 지우지 않는다.
   - 연결을 위해 capabilities를 따로 조회할지는 네가 정한다. 조회한다면 지식 공급과 같은 실행 파일·작업 폴더 규칙이고, 그 실패를 원문으로 보인다.
7. **설정 1이 바뀔 때**
   - 연결된 동안 설정 1의 상태가 이번 세션의 실행 파일과 다르면 "다시 연결하면 적용"을 게시한다. 다른 경로가 됐거나 사용 불가가 된 경우다.
   - 세션은 그대로 둔다. 자동으로 다시 연결하지 않는다(ST-6 "다음 연결부터 적용되는 것은 그 사실을 화면에 적는다").
8. **끊기와 닫기**
   - 끊기 동작은 `close()`를 한 번 큐에 넣는다. 끝날 때까지 "끊는 중"이다.
   - 시간 한도나 강제 종료가 없다. 그동안 뒤의 조작(다시 연결 포함)은 실행 서비스의 큐에서 기다린다. 이 사실을 접점 문서에 적는다.
   - 끊김과 끊기는 job을 취소·실패·terminal로 바꾸지 않는다. 기록이 남는다(HC-097).
   - 프로젝트 교체와 앱 종료는 지금처럼 협조적 닫기다.
9. **지식 잇기**
   - 지식 공급이 게시할 때마다(None 포함), 그리고 실행 서비스가 새로 열렸을 때, 지금 값을 넘긴다.
     - 검사 서비스(`RunService::inspections(cx)`의 `set_knowledge`)
     - 디버그(`execute` 안의 `set_debug_knowledge`)
   - 연결 여부와 상관없다. 실행 파일이 다른 경우의 판정은 기존 모델이 한다.
10. **화면이 쓸 공개 길과 fixture**
    - C2의 뷰 시험이 프로세스 없이 결정 5의 모든 상태와 결정 6의 세 대역 표시를 만들 수 있는 공개 길을 둔다. 지식 공급의 `with_backend`, 검사 서비스의 `with_backend`와 같은 성격이다.
    - 실행 모델의 내부(`Backend`)를 그대로 공개할지, 연결 모델 쪽에 주입 길을 둘지는 네가 정한다.
    - 소비자 fixture를 `crates\hbs_project\fixtures\` 아래 파일 하나로 둔다(지식·검사 fixture와 같은 꼴, `#[path]`로 포함). 그 fixture를 공개 표면만으로 쓰는 시험을 `crates\hbs_project\tests\`에 둔다(`inspection_consumer.rs`의 꼴). 공개 길이 실제로 밖에서 쓰이는지 gate가 확인하게 하기 위해서다.
11. **접점 문서**
    - `docs\interfaces\hbs_project.md`에 새 절을 둔다.
      - 생성과 조립 순서: 무엇을 받고 언제 만드는지
      - 상태와 전이 표
      - 연결 전 조건과 이유 갈래
      - 대역 표시 규칙, "다시 연결하면 적용"
      - 큐에서 기다리는 끊기
      - 소비자 fixture와 시험 위치
      - 소비자가 가정하면 안 되는 것
    - 기존 절은 고치지 않는다. 바뀐 사실이 있으면 그 절에 한 줄 참조만 단다.
12. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절(정직성), 3절(hilbench 금지, 프로세스 강제 종료 금지, 설정·환경 변수 금지), 4절 규칙 3, 8절, 9절
- `docs\04_CLI_MCP_연동_핵심.md` §1·§5·§6
- `docs\spec\requirements.md` P-3, `docs\spec\ux.md` 1절(상태 표시줄 오른쪽: 대역 표시, hilbench 연결 상태)
- `docs\architecture\quality-rules.md` 2장(ST-4·ST-6), PF-3·PF-4·PF-5, FB-4, TS-1·TS-12
- `docs\interfaces\hbs_project.md` 9절 전부, 10.6절, 11절, 13절, 16.1절, 19.1·19.2절
- `docs\interfaces\hbs_rpc.md` "두 종료 정책", `docs\contracts\assumed-contract.md` HC-097·HC-168·HC-215~224
- `crates\hbs_hilbench_double\README.md` "대역 표시", "메서드와 초기화"
- 조율 폴더 `notes\drafts\hilbench-connect-plan.md`(조사와 제안 전부)
- `crates\hbs_project\src\run\`(mod.rs, store.rs, events.rs, backend.rs, debug.rs, inspection.rs), `run_service.rs`, `knowledge.rs`, `conversation\launch.rs`, `fixtures\knowledge.rs`, `fixtures\inspection.rs`, `tests\inspection_consumer.rs`

## 제약

### 수정 가능 경로
- crates/hbs_project/**
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (새 절 하나와 기존 절의 한 줄 참조. 기존 내용은 그대로)

### 접점
- 쓰는 접점: 접점 2(실행 서비스·실행 모델·저장소·검사 서비스·지식 공급·설정), 접점 7(대역 표시는 모델 계층의 일, §6), 접점 10(종료 정책)
- 제안할 접점: 접점 2의 연결 모델(새 절)과 소비자 fixture. C2가 쓴다

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.
- 대조한 것(main)
  - `hbs_project`의 일반 의존에 이미 gpui, `hbs_hilbench`, `hbs_rpc`, `futures`가 있다.
  - dev 의존에 gpui `test-support`와 `futures`(`executor`)가 있다.
  - 지식·검사의 소비자 fixture와 `tests\inspection_consumer.rs`가 이 의존만으로 돈다.
- 견본 실행 파일은 두지 않는다.

### 범위 밖
- 화면, 상태 표시줄 항목, 실행 파일 조립(C2)
- 실행 시작·관찰·취소·보관 job의 `reconnect`·결과 화면(M6), 디버그 화면(M7)
- 자동 연결, 자동 재연결, 시간 한도, 강제 종료(D2, `AGENTS.md` 3절)
- 새 설정, 상태 폴더의 다른 자리, hilbench state-dir 인자(접점 2 문서 9.5절 "state-dir 인자 추정은 없다")
- `hbs_hilbench`, `hbs_rpc`, 대역의 변경
- `quality-rules.md`의 문장(매니저)

### 그 밖의 제약
- **기존 표면의 뜻을 바꾸지 않는다.** 실행 모델·실행 서비스·저장소·검사·지식의 기존 공개 표면은 더하기만 한다. 기존 시험이 뜻을 바꾸지 않고 통과한다. 공개 길을 위해 내부를 공개로 바꾸면 그 이유를 보고서에 적는다.
- **프로세스**: 시험에서 hilbench, 대역 실행 파일, 실제 에이전트를 띄우지 않는다. 가짜 backend로 한다(TS-1).
- **사용자 정보**: 시험은 실제 Local AppData를 쓰지 않는다. `target\` 아래 자기 폴더를 주입하고 지운다(TS-12). 기록과 fixture에 실제 경로를 넣지 않는다.
- **폴링 없음**: 연결 상태는 기존 통지(`RunChanges`, 엔터티 관찰)로 따른다. 타이머를 만들지 않는다(PF-4).
- **빌드**: gate는 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 엔터티의 나눔, 타입, 시그니처, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**: 변경은 `crates/hbs_project/**`와 접점 2 문서의 새 절(과 한 줄 참조)뿐이다. 매니페스트·lock이 그대로다. `Project`·`Workspace`를 쓰는 기존 코드에서 `run()`이 스스로 열리지 않는다.
2. **열기**(결정 2·3)
   - 연결 모델이 있는 상태에서 프로젝트가 생기면 그 프로젝트의 실행 서비스가 `<주입한 Local AppData>\hbstudio\run-state`로 한 번 열린다. 프로세스는 뜨지 않는다.
   - 프로젝트를 바꾸면 새 프로젝트의 것이 열리고, 연결 모델이 이전 프로젝트를 붙잡지 않는다.
   - Local AppData 오류, 폴더를 만들 수 없음, 작업 폴더 안을 가리킴, 같은 작업 폴더의 두 번째 모델(임차)이 각각 원인과 함께 사용 불가다.
3. **연결 전 조건**(결정 4): 결정 4의 각 이유가 그 상황에서 게시되고, 그때 연결 요청이 백엔드에 가지 않는다(요청 수 0).
4. **연결과 실패**
   - 조건이 맞으면 가짜 backend에 연결이 정확히 한 번 간다. 실행 파일은 설정 1의 경로, 작업 폴더는 프로젝트 root다.
   - 실패하면 원문이 남고 재시도가 없다.
   - 연결 중 → 연결됨 → 끊김(이유) 전이가 실행 서비스의 연결 통지대로다.
5. **대역 표시**(결정 6)
   - 같은 실행 파일 + 선언 있음이면 "대역 <시나리오>"다.
   - 같은 실행 파일 + 선언 없음이면 표시가 없고 "실제" 같은 값이 없다.
   - 지식 없음이나 다른 실행 파일이면 "확인 안 됨"이다.
   - 세션 중 다른 실행 파일의 지식이 와도 표시가 바뀌지 않는다.
6. **설정 변경**(결정 7): 연결된 뒤 설정 1을 다른 가짜 경로로 바꾸면 "다시 연결하면 적용"이 게시되고, 연결 요청이 더 가지 않는다.
7. **끊기**(결정 8)
   - 끊기가 `close`를 한 번 보내고, 끝날 때까지 "끊는 중"이다.
   - 끝나지 않는 가짜 `close`에서도 강제 종료나 시간 한도가 없다. 그동안 뒤의 연결 요청은 큐에서 기다린다.
   - 끊김과 끊기 뒤 실행 기록이 그대로다.
8. **지식 잇기**(결정 9)
   - 지식이 Some → 다른 Some → None으로 바뀔 때마다 검사 서비스와 디버그가 같은 값을 받는다.
   - 실행 서비스가 늦게 열려도 연 때의 지금 값을 받는다.
   - 디버그의 `debug_support`가 그 값에 맞게 바뀐다.
9. **공개 길과 fixture**(결정 10)
   - `crates\hbs_project\tests\`의 소비자 시험이 공개 표면만으로 결정 5의 모든 상태와 결정 6의 세 대역 표시를 만든다.
   - 프로세스와 실제 위치를 쓰지 않는다.
10. **비용**
    - 포그라운드에 파일 IO가 없다(PF-3).
    - 유휴에 타이머·폴링이 없다(PF-4).
    - 연결 모델을 만들고 프로젝트를 여는 동안 프로세스가 하나도 뜨지 않는다(PF-5).
11. **문서와 보고**
    - 접점 2 문서의 새 절이 결정 11을 담는다.
    - 보고서에 적을 것
      - 설계 결정과 이유
      - 표면 표
      - C2가 할 조립 순서: 무엇을 만들고 무엇을 넘기는지, 지식 공급·설정 서비스와의 순서
      - 내부를 공개로 바꾼 것
      - 시험의 수와 시간, gate의 시간
    - gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 대역 표시가 없다고 실제 hilbench라고 쓰지 않는다. 연결됨이 hilbench 연동 확인이라고 쓰지 않는다(HC-168, HC-215~224는 미검증).
- 끊김을 job의 끝·취소·실패로 쓰지 않는다(HC-097).
- hilbench의 state-dir 위치나 한 작업 폴더의 서버 여럿에 대해 추정하지 않는다(HC-168).
- 시험의 가짜 backend 동작을 실제 hilbench의 동작처럼 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T107-connect-model\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T107-connect-model\brief.md`
- 창의 마지막 줄: `REPORT T107 r1 <커밋> gate=PASS|FAIL`
