# T104 문제 목록 패널 1차: Studio 검사와 hilbench 검사를 출처별로, 행으로 가기 (`hbs_view_problems`, 하단 영역)
- task: T104-problems-panel | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T104-problems-panel | base: main@da18c8306f1921b5d9c7b828869a9469d21e46df | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준은 main da18c83이다. T098(행 잇기)과 T099(hilbench 검사 서비스)가 있다. T103(조립 2차)과 T100(명령 설명 패널)에는 기대지 않는다.

이 초안은 그 main의 코드와 접점 문서(접점 2 문서 10.4·10.5·11·18·19절)로 대조했다. 대조한 것은 넷이다.
- 기대는 표면이 공개되어 있고 그 뜻대로(비용, 송신 여부, 결과) 쓸 수 있는지
- 의존(dev 의존과 견본·시험이 쓰는 크레이트 포함)을 같은 꼴의 기존 매니페스트(`hbs_view_diagram`, `hbs_view_slot`, `hbs_view_settings`, `hbs_view_knowledge`)와
- 보호 경로
- 바뀌는 동작을 기대하는 기존 시험(새 패키지 하나라 없다)(`reviewer.md` 2절)

나눔: 실행 파일 등록은 이 작업에 없다(조립 작업). 이 작업은 조립이 한 줄로 등록할 생성 함수와, 가짜 자료로 띄우는 견본 실행 파일(T100의 꼴)까지 한다.

## 문제

1. **검사 결과를 볼 화면이 없다**(LINT-1~3, AC-2.5, AC-4.3)
   - `ux.md` 2절의 패널 표에 "검사 | 하단 | 문제 목록. 출처(Studio 검사 / hilbench 검사), 기준 revision, 위치 이동"이 있다.
   - 모델에는 Studio 검사(파생 계산)와 hilbench 검사 서비스(T099), 행 잇기(T098)가 있다. 그러나 그것을 보이고 행으로 보내는 패널이 없다.
2. **지금 표면**(main da18c83과 대조했다)
   - **보이는 문서**: `Workspace::project()`, `Workspace::visible() -> Option<&Entity<OpenDocument>>`. 형식(`.hbtc`) 문서는 `Workspace`에 보이는 문서로 없다.
   - **문서**: `OpenDocument::snapshot()`(stamp와 문서), `OpenDocument::derived() -> &Entity<DerivedModel>`, `OpenDocument::submit(DocumentCommand::Save) -> Operation`(receipt)
   - **Studio 검사**(접점 2 10.4절, `hbs_plan`)
     - `DerivedModel::last_applied() -> Option<&DerivedResult>`, `last_freshness()`, `is_updating()`, `input_stamp()`
     - 결과의 `Analysis.checks: Vec<StudioCheck { source: Studio, kind, target: CheckTarget::{Row(RowId), ResourceConnection, ContextConnection, UnknownRoles}, fact: Fact<CheckMatch> }>`와 `CheckSummary`
   - **hilbench 검사 서비스**(T099, 접점 2 19절)
     - `Project::run() -> Option<&Entity<RunService>>`, `RunService::inspections(cx)`(늘 같은 엔터티)
     - `InspectionService`의 `track(InspectionDocument::Csv(..)) -> DocumentId`, `untrack`, `state(&id) -> Option<&InspectionState>`, `request(&id, cx)`, `refresh(&id, cx)`, `set_knowledge`, `with_backend`
     - `InspectionState`: `phase()`(Idle / InProgress / Result / Unknown), requested·in_progress, freshness, 마지막 결과(`RevisionBound<InspectionResult>`), `current_links(&stamp)`
     - `InspectionAvailability`(Checking / Available / Unavailable)와 `InspectionUnavailable::{Connection, Client, Source(RunError), InProgress, NotTracked, ServiceClosed}`
     - `InspectionResult`: source(관찰한 path·bytes), links(original 응답, P4를 적용한 outcome), `limitation()`, `input_notice()`, 행 잇기 경로
     - 화면이 IO 크레이트에 직접 의존하지 않도록 결과·거절·P4 타입을 모델이 다시 내보낸다(19.5절).
   - **행 잇기**(T098, 18절)
     - 연결 갈래: 행 찾기(정확, 모호와 후보, 슬롯까지, 없음, 읽지 못함), P4의 줄 번호, P4 실패의 이유, 경로의 한계(`route.limitation()`)
     - `source.row(id)`는 물리 줄 번호·원문·`current_row`를 준다. 지금 문서와 바이트가 같을 때만 SameBytes이고 지금 문서의 행이 있다. 다르면 DifferentBytes다.
   - **공유 선택**: `Project::selection()` → `SelectionModel::select(stamp, Arc<Document>, SelectionTarget, cx)`(10.5절)
   - **소비자 fixture**: `crates\hbs_project\fixtures\inspection.rs`(T099의 손작성 응답, `Injected`·`Replies`). 이 파일은 `futures`의 `channel::oneshot`과 `future::BoxFuture`를 쓴다.
   - **키트와 셸**: `VirtualList`(고정 높이, `set_scrollbar`), `Button`, `TruncatedLabel`, `StatusLabel`, `FocusRegion`, 셸 `Region::Bottom`, `Panel::new<V: Render>`의 `(window, cx)` 생성 함수

정해진 것(다시 정하지 않는다)
- **두 출처를 섞지 않는다**(LINT-1, 문서 02 §6). 한 목록으로 합치지 않고, 같은 행의 두 진단을 하나로 합치지 않는다.
- **상태 문구는 `ux.md` 3절의 고정 어휘다**: Studio 검사, hilbench 검사(제한된 정적 검사라고 함께), 낡음(기준 revision), 사용 불가(이유), 결과 불명, 연동 미검증, 미확정.
- **위치 찾기는 정확 / 모호(후보 목록) / 슬롯까지 / 없음으로 보이고 첫 후보를 고르지 않는다**(`ux.md` 2절, 계획 4장, FB-8).
- **검사와 저장은 두 명시적 동작이다.** "저장 후 검사"는 저장 성공을 확인한 뒤 검사를 요청한다. 검사가 스스로 저장하지 않는다(I9, 19.1절).
- **뷰는 다른 뷰와 IO 계층을 모른다**(R4). hilbench 검사 결과는 `hbs_project`의 표면으로만 읽는다.

## 목표

1. 새 패키지 `hbs_view_problems`가 하단 영역의 "검사" 패널이다. 보이는 문서의 Studio 검사와 hilbench 검사를 출처별로 보인다.
2. 각 출처의 기준 revision과 낡음, hilbench 검사의 사용 불가 이유·진행·결과 불명·잘림·제한된 검사 표시가 보인다.
3. 행 잇기 결과를 그대로 보이고, 고르면 공유 선택으로 위치를 보낸다.
4. 조립이 한 줄로 등록할 생성 함수와, 가짜 자료로 띄우는 견본 실행 파일이 있다.

## 매니저 결정

1. **나눔**
   - 이 작업은 뷰 하나와 견본이다.
   - `hbs_project`, `hbs_ui`, `hbs_shell`, `hbstudio`, 다른 뷰는 바꾸지 않는다. 모자라면 멈추고 보고한다.
   - 등록과, 검사 서비스에 지식을 잇는 일(`set_knowledge`)은 조립의 일이다. 생성 함수의 문서 주석과 보고서에 그 순서를 적는다.
2. **생성 함수**
   - `Workspace`와 모양 객체를 받는다. 스스로 모양 객체·실행 서비스·지식 공급·설정을 만들지 않는다(T077 `hbs_view_slot::create`의 꼴). 셸의 `(window, cx)` 생성 함수 안에서 그대로 부를 수 있다.
   - 검사 서비스는 보이는 문서의 프로젝트의 `Project::run()`에서 얻는다. 실행 서비스가 없으면 hilbench 검사 칸은 "사용 불가(실행 서비스가 열리지 않음)"다. 실행 서비스를 열지 않는다.
3. **문서 따르기**
   - 패널은 `Workspace`의 보이는 문서를 따른다. 프로젝트가 바뀌면 새 프로젝트의 것을 쓴다.
   - 보이는 CSV 문서를 검사 서비스에 `track`한다. 문서가 닫히면 `untrack`한다. 닫힌 문서의 등록을 남기지 않는다.
   - 형식 문서는 `Workspace`에 보이는 문서로 없으므로 1차의 대상이 아니다.
   - 문서가 없으면 "보일 문서 없음"이다.
4. **두 칸**
   - **Studio 검사** 칸
     - 라벨 "Studio 검사"(돋보기)와 "hilbench의 판단이 아님"이 있다.
     - `CheckMatch::Applies`와 판정할 수 없음(`Undetermined`과 그 이유)을 행마다 보인다. `DoesNotApply`는 수만 보인다(`CheckSummary`).
     - 기준 revision과 현재·낡음, 갱신 중을 보인다.
   - **hilbench 검사** 칸
     - 라벨 "hilbench 검사"(방패)와 "제한된 정적 검사"(`limitation()`)가 결과마다 있다(HC-086).
     - 사용 가능 여부와 이유(아래 5), 진행(`InProgress`), 결과, 결과 불명(`Unknown`)을 보인다.
     - 요청 당시 revision과 낡음(T070의 표시 글자. 다시 읽기 전 결과는 그 사실과 함께, 10.4절)을 보인다.
     - 잘림 셋(Truncated, NotTruncated, Unknown)은 그대로 보인다. NotTruncated도 완전함이 아니다.
     - `input_notice()`를 보인다.
     - 응답이 왔지만 검사 보고가 아닌 것(busy·모르는 code의 envelope, isError, 형태 오류, MCP 거절)은 각자의 갈래와 원문이다. 결과 불명으로 합치지 않는다.
     - 오류 목록은 순서와 중복 그대로다. 문자열 오류는 글자 그대로, 위치 오류는 원문과 연결 결과다.
     - "연동 미검증"이 있다.
   - 두 칸의 순서와 배치는 네가 정한다. 하나의 목록·하나의 수로 합치지 않는다.
5. **사용 불가의 이유와 "저장 후 검사"**
   - 각 `InspectionUnavailable` 갈래를 원래 이유로 보인다: 연결(연결 상태 그대로), 클라이언트(도구·경로 사유. 도구 목록 원문은 펼쳐 볼 수 있게), 원천(`RunError`), 진행 중, 등록 안 됨, 서비스 닫힘
   - 원천이 저장하지 않은 편집이면 "저장하지 않은 편집 있음: 저장 후 검사"와 "저장 후 검사" 단추를 보인다.
6. **검사 단추와 키**
   - 단추 둘을 둔다: "hilbench 검사"(`request` 한 번), "저장 후 검사"(아래)
   - 사용 불가면 단추는 이유와 함께 비활성이다(FB-3). 진행 중에는 다시 누를 수 없다.
   - **"저장 후 검사"**: `DocumentCommand::Save`를 제출하고 성공 receipt를 확인한 뒤에 `request`를 한 번 부른다. 저장이 실패하거나 충돌하면 검사를 요청하지 않고 그 이유를 보인다(19.1절).
   - **키 바인딩은 1차에 두지 않는다.** `ux.md`에 정해진 검사 키가 없고, 앱 바인딩은 조립의 일이다. 단추는 Tab으로 닿고 키트의 Enter·Space로 누른다.
7. **행으로 보내기**
   - **Studio 검사의 Row 대상**: 고르면 지금 문서의 stamp로 그 행을 고른다. 결과의 Editor가 지금 문서의 것과 다르면(다시 읽기 뒤) 보내지 않고 그 사실을 보인다. 행 ID는 Editor 안에서만 같다.
   - **hilbench 검사의 위치 오류**: 지금 문서의 stamp로 `current_links(&stamp)`를 읽는다.
     - SameBytes이고 정확(행 찾기의 정확, P4의 줄 번호)이면 고를 때 그 지금 행을 고른다.
     - 모호면 후보 전부를 파일 순서로 줄 번호·원문과 함께 보인다. 사용자가 후보 하나를 고를 때만 그 지금 행을 고른다. 첫 후보를 저절로 고르지 않는다.
     - 슬롯까지면 그 슬롯을 고른다.
     - 없음, 읽지 못함, 위치 없음, P4 실패면 보내지 않고 이유를 보인다.
     - **DifferentBytes면 "지금 문서와 다름: 검사 당시 행만"이다.** 검사 당시 줄 번호와 원문을 보이고 보내지 않는다. 지금 문서에서 TC#·Sequence로 다시 찾지 않는다(숨은 다시 잇기, FB-4).
     - `current_links`가 None이면(연결 준비 중, 다른 stamp) "연결 준비 중"이다.
   - 경로의 한계(`route.limitation()`, 예: "hilbench가 같은 바이트를 읽었는지 확인할 수 없다(P4 없음)")를 결과마다 보인다.
8. **그리기와 비용**
   - 목록은 고정 높이 가상 목록이다. 큰 결과에서도 만드는 행이 보이는 범위에 비례한다(PF-2).
   - 문구 준비는 render 밖에서 한다(PF-1·PF-3). 결과를 다시 계산하거나 다시 잇지 않는다. 모델이 준 값을 보인다.
9. **견본 실행 파일**(`examples\`)
   - `InspectionService::with_backend`와 T099의 fixture로 가짜 검사 결과를 준다. Studio 검사는 실행 파일 옆 자기 폴더의 가짜 CSV를 열어 모델이 계산하게 한다.
   - 실제 사용자 폴더, 실제 hilbench, 실제 실행 서비스를 쓰지 않는다(T067·T100 견본의 꼴).
   - 창 제목과 패널 머리에 가짜 자료임을 보인다.
10. **담당과 리뷰.** 담당은 dev-a(코어·연동. `AGENTS.md` 4절의 "hbs_view_* | UI(일부 코어·연동)", T067에서 뷰를 만든 자리)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절, 4절 규칙 2·4, 8절, 9절
- 문서 02 §5·§6, 문서 04 §3, 문서 01 §2
- `docs\spec\requirements.md` LINT-1~3, AC-2.5, AC-4.3
- `docs\spec\ux.md` 2절(패널 표와 위치 찾기), 3절(상태와 출처 라벨), 9절(스타일)
- `docs\architecture\quality-rules.md` PF-1~PF-4, FB-3·FB-4·FB-8, TS-1·TS-5·TS-6·TS-12
- `docs\interfaces\hbs_project.md` 10.4·10.5·11·18·19절
- `docs\interfaces\hbs_ui.md`(목록·단추·라벨, T058 키 등록 의무), `docs\interfaces\hbs_shell.md`(패널 등록, 하단 영역)
- `docs\architecture\dependencies.md`의 `futures` 행

## 제약

### 수정 가능 경로
- crates/hbs_view_problems/**
- Cargo.toml
- Cargo.lock

### 이번에 허용하는 보호 경로
- Cargo.toml (워크스페이스 members에 "crates/hbs_view_problems" 한 줄. 자리는 "crates/hbs_view_diagram" 바로 뒤)
- Cargo.lock (새 패키지 hbs_view_problems의 항목. 새 외부 패키지는 없다)
- crates/hbs_view_problems/Cargo.toml (새 매니페스트)

### 접점
- 쓰는 접점: 모델 계층(접점 2: 보이는 문서, 문서 저장, 파생 계산, 공유 선택, 검사 서비스, 행 잇기), 위젯 키트(접점 3)
- 제안할 접점: 없다. 조립이 쓸 생성 함수와 순서는 보고서와 패키지의 문서 주석에 적는다

### 승인된 의존성 변경
- `hbs_view_problems`
  - **일반 의존**: gpui(워크스페이스), `hbs_ui`, `hbs_project`, `hbs_doc`·`hbs_plan`·`hbs_catalog` 가운데 쓰는 것. `hbs_view_diagram`·`hbs_view_slot`과 같은 꼴이고, gate의 뷰 행이 허용한다.
  - **dev 의존**
    - gpui의 `test-support` 기능
    - `gpui_platform`(워크스페이스. 견본의 실제 창. `hbs_view_settings`·`hbs_view_diagram`과 같다)
    - `futures` =0.3.34(`default-features = false`, `std`·`async-await`·`executor`). T099의 소비자 fixture가 `futures`를 쓴다. 판·기능은 `hbs_project`의 dev 의존과 같다.
    - 견본이나 시험이 셸을 쓰면 `hbs_shell`(`hbs_view_knowledge`와 같다)
- 새 외부 패키지는 없다(`futures`는 이미 lock에 있다). `hbstudio`의 매니페스트는 바꾸지 않는다.

### 범위 밖
- 실행 파일 등록과 검사 서비스에 지식 잇기(조립 작업)
- 형식 문서의 검사 표시(`Workspace`가 형식 문서를 보일 때)
- 결과 화면(실행 결과), 진행·디버그
- 앱 키 바인딩
- `hbs_project`, `hbs_ui`, `hbs_shell`, 다른 뷰의 변경

### 겹침
- **T103(조립 2차)**: `hbstudio`, 다이어그램·원문·탐색·설정 뷰, `hbs_ui`의 시험, 설정 접점 문서, lock의 `hbstudio` 항목을 고친다. 이 작업과 경로가 겹치지 않는다(lock은 다른 항목).
- **T100 r4(명령 설명 패널)**: `hbs_view_command`, members의 한 줄, lock의 새 항목을 고친다.
  - members의 줄 자리 충돌을 줄이려고 이 패키지는 "crates/hbs_view_diagram" 바로 뒤에 둔다. T100은 "crates/hbs_view_knowledge" 근처(T100 브랜치 d9f11ed에서 그 바로 뒤)에 둔다. 두 자리 사이에 바뀌지 않는 줄들이 남아 git이 따로 합친다.
  - lock의 `[[package]]`는 이름 차례라 `hbs_view_command`와 `hbs_view_problems` 사이에 다른 항목이 있다.
  - 그래도 lock이 부딪치면 손으로 합치지 않고 다시 생성한다(`dependencies.md` 2절).

### 그 밖의 제약
- **숨은 fallback이 없다**(FB-4). 지금 문서와 다른 바이트의 결과를 지금 문서에서 다시 찾지 않는다. 실행 서비스가 없을 때 다른 길로 검사하지 않는다.
- **없는 것은 없다고 보인다**(FB-5). 결과 없음을 "문제 없음"으로 보이지 않는다. 오류 0개도 완전함이나 PASS가 아니다.
- **창과 입력**: gate의 시험은 gpui 시험 플랫폼이다. 실제 창, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다(`AGENTS.md` 3절). 실행 파일을 띄우지 않는다.
- **시험**: 주입 backend와 T099의 fixture로 검사 결과를 준다. 열린 문서는 `target\` 아래 자기 폴더의 가짜 CSV로 연다(TS-12). 실제 hilbench를 쓰지 않는다(TS-6).
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 부품의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**: 일반 의존과 dev 의존이 승인 목록뿐이다. 보고서에 `cargo tree --locked -p hbs_view_problems -e normal --depth 1`과 dev 의존 목록을 붙인다. `hbstudio`와 다른 패키지가 바뀌지 않는다.
2. **두 칸**(결정 4)
   - Studio 검사와 hilbench 검사가 각자의 라벨과 함께 따로 있다. 하나의 목록·하나의 수로 합친 곳이 없다.
   - Studio 칸에 Applies와 판정 불가가 행마다, DoesNotApply가 수로 있다.
3. **hilbench 상태**(결정 4·5)
   - 연결 없음, 도구 사용 불가(목록 원문), 저장하지 않은 편집("저장 후 검사"), 바깥 변경, 진행 중, 서비스 닫힘이 각자의 문구다.
   - 진행 중, 결과, 결과 불명이 각자의 문구다.
   - busy envelope, isError, 형태 오류, MCP 거절이 결과 불명과 다른 문구와 원문이다.
4. **revision**: 결과에 요청 당시 revision이 있다. 편집 뒤 "낡음(기준 rN)", 다시 읽기 뒤 다시 읽기 전임이 보인다. Studio 칸도 낡음과 갱신 중이 보인다.
5. **잘림과 한계**: 잘림 셋이 각각 다른 문구다. 모든 hilbench 결과에 제한된 검사 표시와 `input_notice()`가 있다.
6. **행으로 보내기**(결정 7)
   - 정확 → 그 행이 공유 선택이 된다. 모호 → 후보 전부가 파일 순서로 보이고, 후보를 고를 때만 그 행이 선택된다. 슬롯까지 → 그 슬롯이 선택된다.
   - 없음, 읽지 못함, 위치 없음, P4 실패 → 선택이 바뀌지 않고 이유가 있다.
   - DifferentBytes → "지금 문서와 다름: 검사 당시 행만"이고 선택이 바뀌지 않는다.
   - Studio 검사의 Row → 선택된다. 다시 읽기 뒤의 결과 → 보내지 않고 그 사실이 있다.
7. **단추**(결정 6)
   - "hilbench 검사"는 누를 때 요청이 한 번이다(주입 backend의 요청 수). 진행 중에는 비활성이다.
   - "저장 후 검사"는 저장 성공 뒤에 요청이 한 번이다. 저장 실패면 요청이 없다.
8. **문서 따르기**(결정 3): 보이는 문서가 바뀌면 따라 바뀐다. 닫은 문서는 검사 서비스에서 untrack된다.
9. **비용**: 1만 개의 오류에서 만드는 행이 보이는 범위에 비례한다. 처음·가운데·끝에서 같다.
10. **키·포커스**: 앱 바인딩이 없다. Tab이 패널 안에서 돌고, 단추를 Enter·Space로 누른다.
11. **견본과 사용자 확인 필요 점검표**(10분, 견본 실행 파일)
    - 준비: 견본을 띄우는 명령 한 줄. 가짜 자료다.
    - 볼 것: 두 칸의 라벨, 낡음 문구, 잘림 셋, 결과 불명, 모호 후보 고르기와 선택, "지금 문서와 다름", "저장 후 검사", 긴 목록의 스크롤, 높은 DPI
    - 실행 파일과 대역으로 하는 점검은 이 패널을 등록하는 조립 작업의 점검표로 넘긴다.
12. 보고서에 문구 표와 근거, 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- hilbench 검사 결과를 실행 가능·build 성공·PASS로 쓰지 않는다(문서 04 §3).
- 오류가 없거나 NotTruncated이면 문제가 없다고 쓰지 않는다.
- 위치 객체의 `line`을 행 번호로 쓰지 않는다(HC-166).
- 검사 응답이 대역에서 왔는지를 짐작해 "대역"을 붙이지 않는다. 모델이 그 사실을 주지 않으면 보고서에 적는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T104-problems-panel\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T104-problems-panel\brief.md`
- 창의 마지막 줄: `REPORT T104 r1 <커밋> gate=PASS|FAIL`
