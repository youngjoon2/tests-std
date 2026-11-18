# T114 hilbench 연결 화면(C2): 상태 표시줄의 연결 항목, 실행 파일 조립, 검사 패널의 사람이 읽는 사유 (`hbs_view_connection`, `hbstudio`)
- task: T114-connect-ui | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T114-connect-ui | base: main@dd2cafe199ef5dae66f55a3f9dc7988a8a4094c2 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체
- 매니저(20:2x): 기준 main dd2cafe에는 T107과 T108(10f031a 그대로)이 있다. 초안이 대조한 뒤 main에 들어온 T109·T110·T111은 이 작업의 경로를 바꾸지 않았다(매니저 확인). 같은 때 T113(dev-a)이 워크스페이스 members와 lock에 다른 새 패키지를 더한다. 나중에 병합하는 쪽이 rebase로 맞춘다(사용자 결정 13:2x).

기준 main에는 T107(C1 연결 모델, main 98efd49)과 T108(조립 3차)이 모두 있어야 한다. T108이 없으면 시작하지 말고 보고한다.

이 초안은 main 98efd49(T107)와 T108 브랜치(10f031a)로 대조했다(`reviewer.md` 2절). T108의 표면은 병합 때 바뀔 수 있어 매니저가 다시 대조한다.
- **표면**: 기대는 표면을 코드로 확인했다(문제 4). 화면이 IO 계층의 꼴에 묶이지 않게 하는 데 모델에 더하기가 필요하다(결정 3).
- **의존**: 새 뷰 패키지와 `hbstudio`의 시험에 dev 의존 `futures`가 필요하다. T107의 소비자 fixture가 `futures`의 channel·BoxFuture를 쓴다(승인된 의존성 변경).
- **경로 밖 시험**: 없다. 바뀌는 시험은 모두 수정 가능 경로 안이고, 뜻을 일부러 바꾸는 시험은 셋이다(문제 3).
- **겹침**
  - T109(AI-1a, dev-a)는 `hbs_agent`, `hbs_project\src\conversation\**`와 접점 2 문서 17절을 고친다. 이 작업은 `hbs_project\src\connection.rs`·`inspection.rs`와 21절·19절이다. 같은 파일은 접점 2 문서뿐이고 절이 다르다.
  - AI-1b·M2-C2(dev-b의 앞 차례)와는 경로가 겹치지 않는다.

근거: 조율 폴더 `notes\drafts\hilbench-connect-plan.md` 2·3절, 결정 기록 55(D1~D3)

## 문제

1. **연결 모델(T107)이 있지만 앱에서 쓰이지 않는다**
   - `ConnectionService`(접점 2 문서 21절)는 다음을 한다.
     - 프로젝트마다 실행 서비스를 상태 폴더와 함께 연다.
     - 명시적 `connect`·`disconnect`를 받는다.
     - 지식을 검사·디버그에 넘긴다.
     - 대역 표시와 "다시 연결하면 적용"을 게시한다.
   - 실행 파일은 그것을 만들지 않고, 연결 상태를 보이는 화면도 없다. `ux.md` 1절은 상태 표시줄 오른쪽에 "대역 표시, hilbench 연결 상태"를 둔다.
   - 그래서 검사 패널의 hilbench 목록은 늘 "사용 불가(실행 서비스가 열리지 않음)"이다(T108).
2. **화면이 IO 계층의 꼴에 묶일 위험**(T107 리뷰 관찰)
   - `hbs_project::run`과 `run::backend`가 `hbs_rpc`·`hbs_hilbench`의 타입을 다시 내보낸다(21.6절). 연결 스냅샷은 다음을 담는다.
     - `DisconnectReason`(`Transport(EndReason)`, `StreamEnded{last_fault}`, `DriverDropped`)
     - `ConnectionSnapshot`(MCP 사건 16개)
     - `StoreError`, `RunError`, `RunServiceError`, `hbs_hilbench::Contract`
   - `DisconnectReason`·`EndReason`·`StoreError`·`ConnectionState`에는 Display가 없다. `InspectionUnavailable`의 Display는 연결·도구 갈래에서 `검사 사용 불가: {self:?}`(Debug)다.
   - 검사 패널(T104)은 이 타입을 Debug로 찍는다(`presentation.rs`).
     - `사용 불가(연결): {:?}`(snapshot.state)
     - `사용 불가(도구·경로): {:?}`(error.reason)
     - `요청 경로: {:?} · 작업공간: {:?}`
     - `연결 관찰: {snapshot:?}`
   - 화면이 이 갈래를 직접 가르거나 Debug로 보이면 IO 계층의 모양이 바뀔 때마다 화면이 바뀐다. 사람은 Rust 구조체 글자를 읽게 된다.
3. **바뀌는 기존 시험**(수정 가능 경로 안. 뜻을 일부러 바꾸는 것은 이 셋뿐이다)
   - T108 `crates\hbstudio\src\assembly_panel_tests.rs`의 `registered_problems_paints_studio_revision_and_unavailable_hilbench_without_run`
     - `Project::run()`이 None이고 "사용 불가(실행 서비스가 열리지 않음)"임을 단정한다.
     - 이 작업 뒤에는 연결 서비스가 실행 서비스를 연다(21.1절 5, 결정 기록 55). 단정을 새 동작(실행 서비스 열림, 연결 사유의 사람 문구)으로 바꾼다.
   - `crates\hbs_view_problems\src\tests.rs`의 `"사용 불가(연결): Dormant"`, `"사용 불가(도구·경로): ToolAbsent"`: Debug 글자를 단정한다. 결정 4로 바꾼다.
   - 그 밖의 시험(T103·T108의 `assembly_tests`, tab-bar 찾기, 상태 항목 읽기, 닫기 시험)은 뜻을 바꾸지 않는다(그 밖의 제약).
4. **지금 표면**(main 98efd49, T108 10f031a)
   - **연결 모델**(`hbs_project::connection`, 21절)
     - 생성: `ConnectionService::new(settings, workspace, knowledge, &SettingsLocations, cx)`, `with_backend(…, BackendFactory, cx)`
     - 읽기: `snapshot() -> &ConnectionViewSnapshot`, `run()`
     - 동작: `connect(cx)`, `disconnect(cx)` → `Result<(), ConnectionUnavailable>`
     - 스냅샷 필드
       - `status: ConnectionStatus`(NotConnected/Unavailable/Connecting/Connected/Disconnecting/Disconnected)
       - `connect_unavailable`, `executable`, `workspace`, `state_directory`
       - `surrogate: SurrogateStatus`(Unchecked/NotDeclared/Declared)
       - `integration_notice`, `contracts`, `applies_on_reconnect`, `connection`
       - `failure: Option<Arc<ConnectionFailure>>`(원래 오류의 Display를 담은 `description`)
     - 지식을 검사·디버그에 넘기는 일은 연결 서비스가 한다. C2가 같은 전달을 중복 구현하지 않는다(21.1절 6).
     - 소비자 fixture `crates\hbs_project\fixtures\connection.rs`
       - `Harness`, `Peer`(hold_prepare/hold_close, 오류 주입, event/end/stream_end), `knowledge(bool)`
       - IO 크레이트를 직접 쓰지 않는다. `futures`(channel, BoxFuture, FutureExt)와 `fixtures\knowledge.rs`를 쓴다.
       - 공개 표면만 쓰는 시험 `tests\connection_consumer.rs`
   - **실행 파일**(T108 브랜치)
     - `initialize(cx, locations 미래값, workspace, 지식 공급 factory, quit)`이 설정 서비스·지식 공급·창을 만든다. `SettingsLocations`는 `SettingsService::new`에 넘겨진다.
     - `Studio`가 `_knowledge`를 보관한다.
     - `registry`가 등록하는 것
       - 패널: 탐색·원문·슬롯·다이어그램·명령 설명(Right)·검사(Bottom)
       - 상태 항목: `settings`, `knowledge`
     - 시험 빌드의 `Studio.views`가 각 뷰를 보관한다.
     - 시험의 가짜 자리: `local_app_data = <tree>\FAKE-local`이고 프로젝트 root는 `<tree>`다. 그래서 상태 폴더 `<tree>\FAKE-local\hbstudio\run-state`가 작업 폴더 안이 되어, 저장소가 만들기 전에 거절한다(9.3절).
   - **검사 패널**: `create(workspace, appearance, window, cx)`. 실행 서비스가 열려 있으면 `run.inspections(cx)`를 쓴다(T104).
   - **지식 상태 항목**: `hbs_view_knowledge::KnowledgeStatus`(상태 표시줄 항목, 다시 불러오기 단추)

정해진 것(결정 기록 55와 21절. 다시 정하지 않는다)
- 상태 폴더는 `<Local AppData>\hbstudio\run-state`이고 설정이 아니다.
- 연결은 명시적 동작이다. 자동 연결·자동 재연결·재시도가 없다.
- 대역 표시는 같은 실행 파일의 capabilities로만 정한다. 못 묶으면 "대역 여부 확인 안 됨"이다. "실제 hilbench"라고 쓰지 않는다.
- 끊기는 협조적이다. 시간 한도·강제 종료가 없다. 끊김·끊기는 job을 취소·실패로 바꾸지 않는다(HC-097).

## 목표

1. 상태 표시줄의 hilbench 연결 항목이 상태·이유·대역 표시·"다시 연결하면 적용"·연동 미검증을 보이고, 연결·끊기를 할 수 있다.
2. 실행 파일이 연결 서비스를 만들어, 프로젝트를 열면 실행 서비스가 열리고 검사 패널의 hilbench 목록이 연결에 따라 동작한다.
3. 화면은 IO 계층의 타입을 가르거나 Debug로 보이지 않고, 모델이 준 사람의 문구를 보인다.
4. T104·T100이 넘긴 대역 점검을 사용자 점검표로 할 수 있다.

## 매니저 결정

1. **나눔**
   - 이 작업
     - 새 뷰 패키지 하나(이름 예: `hbs_view_connection`)
     - 실행 파일 조립
     - 검사 패널의 사유 문구
     - 모델의 문구 더하기(결정 3)
     - 그 시험과 접점 문서
   - 실행 시작·관찰·취소·보관 job 재조회·결과(M6), 디버그 화면(M7)은 다른 작업이다.
   - 키트·셸과 다른 뷰는 바꾸지 않는다.
2. **연결 항목 뷰**(상태 표시줄 오른쪽, `ux.md` 1절)
   - 지식 상태 항목과 따로 둔다. CLI 지식 조회와 MCP 세션은 다른 상태다(`AGENTS.md` 2절 4).
   - **보이는 것**
     - 상태: 연결 안 됨 / 사용 불가(이유) / 연결 중 / 연결됨 / 끊는 중 / 끊김(이유)
     - 대역: "대역 <시나리오>" / 표시 없음(NotDeclared) / "대역 여부 확인 안 됨"(Unchecked)
     - "연동 미검증"
     - `applies_on_reconnect`면 "다시 연결하면 적용"
   - **자세히**(툴팁이나 펼침. 꼴은 네가 정한다)
     - 실행 파일, 작업 폴더, 상태 폴더
     - `connect_unavailable`의 이유
     - `failure`의 원래 문구
     - 끊김 이유와 최근 사건
     - 근거 계약 ID
   - **동작**
     - 상태에 맞는 "연결"·"다시 연결"·"끊기" 단추. 사용 불가면 비활성과 그 이유다.
     - 단추를 누를 때만 `connect`·`disconnect`를 부른다. render·관찰 callback에서 부르지 않는다(21.1절 4).
     - 거절(`Err`)은 그 이유를 바로 보인다.
   - 키보드: 지식 상태 항목처럼 Tab과 Enter·Space로 닿는다. 앱 단축키를 새로 두지 않는다.
   - 모든 문구는 고정 어휘(`ux.md` 3절)를 지킨다. 화면이 상태를 추정하지 않는다. 근원은 스냅샷이다.
3. **IO 계층의 꼴에 묶이지 않게(T107 리뷰 관찰)**
   - **화면이 가르는 것**: `hbs_project`가 정의한 enum뿐이다(`ConnectionStatus`, `ConnectionUnavailable`, `SurrogateStatus`, `ConnectionAction`, `InspectionAvailability`, `InspectionUnavailable`의 갈래).
   - **화면이 쓰지 않는 것**: 그 안에 든 `hbs_rpc`·`hbs_hilbench` 유래 타입(`DisconnectReason`, `EndReason`, `McpEvent`, `StoreError`, 도구 사용 불가 이유, `Contract` 등)을 `match`로 가르거나 `{:?}`로 보이는 일
   - **모델에 더하기**(이 작업이 한다)
     - 연결·검사 사유의 사람용 문구를 `hbs_project`에 둔다: 끊김 이유, 저장소 오류(경로·이유), 사용 불가 각 갈래, 최근 사건 한 줄씩, 계약 ID 목록
     - Display 구현, 스냅샷에 준비된 글, 설명 함수 가운데 무엇으로 할지는 네가 정한다. 바뀌는 사건 목록 같은 글은 포그라운드 render 밖에서 준비한다(PF-1).
     - 기존 공개 표면의 뜻은 바꾸지 않고 더하기만 한다. `ConnectionFailure.description`처럼 원래 오류의 문구는 고쳐 쓰지 않고 함께 둔다.
     - `InspectionUnavailable`의 Display가 연결·도구 갈래에서 Debug를 쓰는 것은 사람 문구로 바꾼다. 이 Display를 단정하는 시험이 경로 밖에 없음을 확인했다.
   - 모델 쪽 경로: `crates\hbs_project\src\connection.rs`, `src\inspection.rs`, 그 시험, 접점 2 문서 19절·21절의 문구 소절
4. **검사 패널의 사유 문구**(`hbs_view_problems`)
   - 사용 가능 여부 줄과 그 자세히(`availability`, `availability_details`)의 Debug를 결정 3의 사람 문구로 바꾼다. 갈래별 뜻(연결·도구·원천·진행 중·등록 안 됨·서비스 닫힘)은 그대로다.
   - 연결이 사유면 "상태 표시줄의 hilbench 항목에서 연결" 같은 안내를 둔다. 검사 패널은 연결 서비스나 연결 뷰를 참조하지 않는다(규칙 4. 글 안내만).
   - 요청 경로·작업공간·도구 목록 원문 펼치기는 그대로다. 경로는 글자 그대로(Debug 따옴표 없이) 보인다.
   - **범위 밖**: 검사 결과 쪽 Debug 문구는 이 작업이 아니다(보고서의 후속 후보로 적는다). 결과 불명·전송 오류·MCP 오류·형태 오류·행 잇기 실패·위치 지원 등 `presentation.rs`의 다른 `{:?}`다.
5. **실행 파일 조립**(21.1절)
   - `initialize`
     - 설정 서비스·Workspace·지식 공급을 만든 뒤 같은 엔터티와 `SettingsLocations`로 연결 서비스를 하나 만든다. `SettingsLocations`는 Clone이다. 시작 때 얻은 그 값을 쓰고 다시 찾지 않는다.
     - `Studio`가 연결 서비스를 보관한다(뷰가 숨어도 산다).
     - 시험이 `with_backend`를 넣을 수 있게 지식 공급 factory와 같은 꼴의 주입 길을 둔다. 제품은 `new`다.
   - **등록**: 상태 항목 하나(예: id `connection`)를 더한다. 패널과 메뉴는 더하지 않는다. 그래서 탭 막대 수와 메뉴의 첫 항목이 그대로다.
   - 창 닫기와 앱 종료는 지금처럼 협조적 해제다. 닫기 확인에 연결 상태를 더하지 않는다.
6. **비용과 시작**
   - 연결 서비스 생성과 실행 저장소 열기는 프로세스를 띄우지 않는다(PF-5, 21.5절).
   - 연결 항목의 render에 IO·정렬·사건 문구 만들기가 없다(PF-1).
7. **담당과 리뷰.** 담당은 dev-b(UI)다. 리뷰는 reviewer-hbstudio-3이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(hilbench·대역 실행 금지, 창·입력 금지), 4절 규칙 2·3·4, 8절, 9절
- `docs\interfaces\hbs_project.md` 21절 전부, 19.2절(검사 사용 불가 갈래), 9.2·9.5절, 10.6절
- `docs\spec\ux.md` 1절(상태 표시줄), 3절(고정 어휘), `docs\spec\requirements.md` P-3
- `docs\architecture\quality-rules.md` PF-1·PF-5, FB-4, TS-1·TS-12
- 조율 폴더 `notes\drafts\hilbench-connect-plan.md`, `tasks\T107-connect-model\`의 마지막 보고서와 리뷰(관찰), `tasks\T104-problems-panel\`의 마지막 보고서, `tasks\T108-assembly-3\`의 마지막 보고서
- `crates\hbs_project\src\connection.rs`, `fixtures\connection.rs`, `tests\connection_consumer.rs`, `src\inspection.rs`
- `crates\hbs_view_problems\src\presentation.rs`, `src\tests.rs`, `crates\hbs_view_knowledge\`(상태 항목의 꼴)
- `crates\hbstudio\src\main.rs`, `assembly.rs`, `assembly_tests.rs`, `assembly_panel_tests.rs`, `tests.rs`
- `crates\hbs_hilbench_double\README.md`의 "지정과 호출", MCP 시나리오 표

## 제약

### 수정 가능 경로
- crates/hbs_view_connection/** (새 패키지. 이름을 바꾸면 이 줄과 아래 줄을 함께 바꿔 보고)
- crates/hbstudio/**
- crates/hbs_view_problems/src/presentation.rs (사용 가능 여부 줄과 그 자세히만. 결정 4)
- crates/hbs_view_problems/src/tests.rs (그 문구의 단정만)
- crates/hbs_project/src/connection.rs (사람용 문구 더하기만. 결정 3)
- crates/hbs_project/src/inspection.rs (InspectionUnavailable의 사람용 문구만. 결정 3)
- crates/hbs_project/tests/connection_consumer.rs (더한 문구의 시험만)
- Cargo.toml
- Cargo.lock
- docs/interfaces/hbs_project.md

### 이번에 허용하는 보호 경로
- crates/hbs_view_connection/Cargo.toml (새 패키지의 매니페스트)
- crates/hbstudio/Cargo.toml (일반 의존에 새 뷰 패키지, dev 의존에 futures)
- Cargo.toml (워크스페이스 members에 새 패키지 한 줄)
- Cargo.lock (새 패키지 항목과 hbstudio 항목의 의존 목록만. 새 외부 패키지는 없다)
- docs/interfaces/hbs_project.md (21절과 19.2절에 사람용 문구 소절·줄만. 다른 절, 특히 T109의 17절은 건드리지 않는다)

### 접점
- 쓰는 접점: 접점 2(연결 서비스 21절, 검사 서비스 19절), 위젯 키트(접점 3), 셸(접점 4: 상태 항목 등록)
- 제안할 접점: 접점 2의 사람용 문구(21절·19절에 더하기). 연결 항목 뷰의 생성 함수는 패키지 README와 보고서에 적는다

### 승인된 의존성 변경
- **새 패키지 `hbs_view_connection`**
  - 일반 의존: gpui, `hbs_ui`, `hbs_project`(경로 의존)
  - dev 의존: gpui `test-support`, `futures`(=0.3.34, 기본 기능 없이 `std`·`async-await`·`executor`)
  - 대조한 꼴은 main의 `hbs_view_problems` 매니페스트다(같은 dev 의존과 줄 꼴).
  - gate가 뷰에서 순수 계층·`hbs_project`·`hbs_ui`·`hbs_shell`로의 의존을 허용한다. IO 계층(`hbs_rpc`, `hbs_hilbench`)에는 의존하지 않는다.
- **`hbstudio`**
  - 일반 의존에 `hbs_view_connection`(지금 뷰 줄들과 같은 꼴)
  - dev 의존에 `futures`(같은 판·기능). T107 fixture를 `#[path]`로 넣는 시험 때문이다.
  - `dependencies.md` futures 행이 UI 패키지의 시험 dev 의존을 허용한다(결정 기록 54).
- 견본 실행 파일은 두지 않는다. 사용자 점검은 실행 파일과 대역으로 한다.
- 새 외부 패키지는 없다.

### 범위 밖
- 실행 시작·관찰·취소·보관 job의 `reconnect`·결과 화면(M6), 디버그 화면(M7)
- 자동 연결·자동 재연결, 시간 한도, 강제 종료
- 검사 결과 쪽의 Debug 문구(결정 4의 범위 밖 목록), 검사 결과에 대역 출처 싣기(보드의 후속 후보)
- 연결 모델의 동작·조건·상태 전이의 변경(문구 더하기만)
- 키트·셸·다른 뷰, 새 설정, 새 앱 키

### 그 밖의 제약
- **기존 시험을 지킨다**
  - 문제 3의 셋 밖의 시험은 뜻을 바꾸지 않고 통과한다.
    - T103·T108의 `assembly_tests.rs`: 등록 패널 그리기, 가운데 탭 막대를 셸의 영역 사각형으로 찾기, `Studio.views`로 상태 항목 읽기, 설정 창 시험
    - `tests.rs`: 메뉴 첫 항목, 키 보호
    - `close\tests.rs`·`close\slot_tests.rs`: 닫기 확인과 파일 수 단정
    - `missing_hilbench_path_starts_and_paints_both_registered_panels_without_queries`: 지식 조회 0회, 프로세스 없음
  - 상태 항목을 더해도 상태 표시줄 높이 단정이 그대로다.
  - 기존 시험의 가짜 자리에서 상태 폴더가 작업 폴더 안이라 거절되는 것(문제 4)은 원인이 보이는 사용 불가일 뿐이다. 파일을 만들지 않으므로 파일 수 단정이 바뀌지 않는다. 새 시험은 상태 폴더와 프로젝트 root를 따로 둔다.
- **프로세스**: 시험에서 hilbench, 대역 실행 파일, 실제 에이전트를 띄우지 않는다. 연결은 T107의 `Peer`로 흉내 낸다.
- **창과 입력**: gate의 시험은 gpui 시험 플랫폼이다. 시험 플랫폼 안의 가짜 키·클릭은 허용한다. 실제 창, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다. 실행 파일을 띄우지 않는다.
- **사용자 정보**: 시험은 실제 Local AppData를 쓰지 않는다. `target\` 아래 가짜 폴더를 쓰고 지운다(TS-12).
- **빌드**: gate는 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 부품의 모양, 문구 함수의 꼴, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**: 변경은 수정 가능 경로뿐이고, 매니페스트·lock은 승인된 변경뿐이다. 새 뷰 패키지와 검사 패널의 소스에 `hbs_rpc`·`hbs_hilbench` 글자와 연결·사유 타입의 `{:?}`가 없다(리뷰어가 grep으로 확인).
2. **연결 항목**(결정 2): T107 `Peer`와 `Harness`로 만든 각 상태에서 항목의 글이 결정 2와 같다.
   - 상태 여섯
   - 대역 셋
   - 연동 미검증
   - 다시 연결하면 적용
   - 사용 불가 각 갈래의 이유
   - 동작 실패의 원래 문구
   - 끊김 이유(전송 끝, 스트림 끝, driver 해제)
3. **동작**
   - "연결"을 누르면 `connect`가 한 번이다.
   - 사용 불가면 단추가 비활성이고 요청 0회다.
   - 거절(`Err`)의 이유가 바로 보인다.
   - "끊기"는 `disconnect` 한 번이고, 끝나지 않는 가짜 close에서 "끊는 중"이 남는다.
   - 키보드(Tab, Enter·Space)만으로 같은 흐름이 된다.
4. **문구 더하기**(결정 3)
   - 더한 사람용 문구가 각 갈래에서 나온다. `hbs_project`의 시험으로 확인한다.
   - 기존 `failure.description`과 원래 오류가 그대로 남는다.
   - `InspectionUnavailable`의 Display가 어느 갈래에서도 Debug 글자를 보이지 않는다.
5. **조립**(결정 5)
   - 실행 파일 시작 뒤 프로젝트를 열면 실행 서비스가 열린다. 프로세스와 지식 조회 0회다.
   - 연결 서비스와 검사 패널이 같은 실행 서비스를 본다.
   - 연결 상태 항목이 등록되어 그려진다.
   - 연결한 뒤 검사 패널의 hilbench 사용 가능 여부가 연결 사유에서 벗어난다. `Peer`의 도구 목록대로다.
   - 문제 3의 T108 시험은 이 새 동작으로 단정이 바뀌어 통과한다.
6. **검사 패널**(결정 4): 사용 가능 여부 줄과 자세히가 사람 문구다. 갈래의 뜻이 그대로이고, 연결 사유에는 연결 안내가 있다. 문제 3의 `hbs_view_problems` 시험이 새 문구로 통과한다.
7. **기존**: 그 밖의 제약의 시험이 뜻을 바꾸지 않고 통과한다.
8. **사용자 확인 필요 점검표**(15분, 대역)
   - **준비**
     - 이 작업이 병합된 main의 release 실행 파일
     - 빈 시험 폴더에 대역 `hbs_hilbench_double.exe`와 이름을 바꾼 사본: `-classified`, `-mcp-init-error`, `-mcp-no-tools`, `-mcp-exit`(대역 README "지정과 호출")
     - 시험 CSV 하나: 사용자 점검표 `notes\drafts\usercheck-after-assembly-3.md`의 `card.csv`
   - **볼 것**
     1. 설정 1에 정상 대역을 넣고 폴더를 연다. 상태 표시줄의 hilbench 항목이 "연결 안 됨"이고 프로세스가 아직 없다(작업 관리자로 보지 않아도 된다. 항목의 글로 본다).
     2. "연결" → "연결 중" → "연결됨", "대역 normal", "연동 미검증". 자세히에 실행 파일·작업 폴더·상태 폴더(`<Local AppData>\hbstudio\run-state`)가 보인다.
     3. 아래 "검사"에서 "hilbench 검사": 대역의 고정 결과(가짜 메시지와 가짜 좌표, 대역 README의 정상 검사 결과)가 나온다(T104가 넘긴 점검). 그 좌표가 이 CSV에 없으면 행으로 이어지지 않음으로 보이고, 잘림 표시가 결과대로다.
     4. 연결된 채 설정 1을 `-classified` 사본으로 바꾼다. "다시 연결하면 적용"이 보이고 세션은 그대로다. "다시 연결" 뒤 "대역 classified"다.
     5. "끊기" → "끊는 중" → 끊김 또는 연결 안 됨. 검사 패널의 hilbench 사유가 사람 문구로 바뀐다.
     6. `-mcp-init-error` 사본으로 연결: 실패의 원래 문구가 보이고 다시 보내지 않는다.
     7. `-mcp-no-tools`로 연결: 검사 패널의 사유가 도구 없음의 사람 문구다.
     8. `-mcp-exit`로 연결한 뒤 검사: 끊김과 그 이유가 보이고, 검사 결과는 결과 불명이다. 실패나 PASS로 보이지 않는다.
     9. 같은 폴더로 실행 파일을 하나 더 띄워 연결: 두 번째는 상태 폴더 임차 오류로 사용 불가다(선택 항목).
     10. 높은 DPI와 좁은 창에서 상태 표시줄의 두 항목(지식·연결)이 겹치지 않는다.
   - **되돌리기**: 설정 1을 "기본값으로". 상태 폴더는 그대로 두어도 된다(앱이 쓰는 자리).
9. **보고**: 보고서에 다음을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.
   - 항목의 꼴과 문구 표(근거: 21절·19절·`ux.md` 3절), 더한 모델 문구의 표
   - 바꾼 시험 셋과 이유, 조립 순서
   - 검사 결과 쪽 Debug 문구의 후속 후보 목록
   - 시험의 수와 시간, gate의 시간

## 추측 금지

- 연결됨을 검사·실행 기능의 지원이나 job 성공으로 쓰지 않는다(21.6절).
- 대역 표시가 없다고 실제 hilbench라고 쓰지 않는다. NotDeclared는 "같은 실행 파일의 지식이 대역을 선언하지 않았다"는 뜻뿐이다.
- 끊김을 job의 끝·취소·실패로 쓰지 않는다(HC-097).
- hilbench의 state-dir 위치나 한 작업 폴더의 서버 여럿에 대해 추정하지 않는다(HC-168).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T114-connect-ui\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T114-connect-ui\brief.md`
- 창의 마지막 줄: `REPORT T114 r1 <커밋> gate=PASS|FAIL`
