# 코드 지도: 모델, UI, 조립

main `20eff48` 기준이다. 개수(파일, 줄, 시험)는 그 트리의 것이고 줄 수는 `wc -l`로 센다. 예외는 [`hbstudio`](#hbstudio) 절, [`hbs_view_settings`](#hbs_view_settings) 절의 설정 창을 여는 자리, 아래 표의 조립 행·합 행이다: main `b4e9237`의 코드로 맞췄다(꾸러미 WIN-CORNER가 main `076b1d2`에서 `app_window.rs`를 더했다. `20eff48`부터 `b4e9237`까지 코드가 바뀐 크레이트는 `hbstudio`뿐이다). 후속 정리 꾸러미(FU-GA `2dbda47`부터 FU-LIM `2461e1b`까지)가 바꾼 자리는 꾸러미 FU-DOC이 main `2461e1b`의 코드로 맞췄고, 그 자리마다 꾸러미와 main 커밋을 적었다. 화면 다듬기(UIX, main `6217106`)와 두 번째 블랙박스 검토의 고침(BB2-FIX, main `9965fd4`, `b93b2d4`)이 바꾼 자리는 그 꾸러미들이 맞췄다. 남은 후속의 정리(FU3-UI `0a89496`부터 FU3-LIC `7edf2ef`까지)가 바꾼 자리와 그 앞에서 낡은 이름은 꾸러미 FU3-DOC이 main `7edf2ef`의 코드로 맞췄다. 위 표와 크레이트 머리 표의 파일과 줄의 수는 다시 세지 않았다. 그 뒤의 병합(FU3-CONF `baf777ae`와 독립 리뷰 뒤의 고침 FU3-FIX-B `3495a78a`, FU3-FIX-C `c9fed135`, FU3-FIX-A `899fadf5`)이 바꾼 자리는 꾸러미 FU3-FIX-D가 main `899fadf5`의 코드로 맞췄고, 이때도 개수는 다시 세지 않았다. 세 번째 블랙박스 검토 뒤의 고침(BB3-FIX-OP `9b07295a`, BB3-FIX-UI `fddf8d78`, BB3-FIX-FN `5c68526e`, BB3-FIX-TOOL `70e1c3ed`, BB3-FIX-REST `6756685e`)이 바꾼 자리는 꾸러미 BB3-FIX-DOC가 main `6756685e`의 코드로 맞췄다. 개수는 이때도 다시 세지 않았다(그래서 `hbs_ui`의 새 파일 `clipboard.rs` 같은 것이 머리 표의 수에 없다). 뒤에 바뀜(꾸러미 CLEAN-1): 아래 표와 크레이트 머리 표의 `src` 파일과 줄의 수, `hbstudio`의 통합 시험 모듈 수는 main `b5cd2fa`의 트리로 다시 셌다(`src` 아래 `.rs` 파일 수와 그 `wc -l`의 합). 파일 표와 시험 칸의 목록은 앞의 기준 그대로다. UI/UX 리뷰(UXR)의 물결 2와 3이 더한 파일, 명령, 바뀐 판은 꾸러미 UXR-DOC2가 main `9531520`의 코드로 맞췄다(표의 파일과 줄의 수는 다시 세지 않았다).

gpui를 쓰는 크레이트 스물셋이 어떤 파일로 나뉘고 어디서 무엇을 하는지 적는다. 규범(설계, 계약, `ux.md`)은 되풀이하지 않고 절로 링크한다. 프로세스 사이의 흐름과 사람의 동작이 처음부터 끝까지 가는 길은 [runtime.md](../runtime.md)가 쓰고, 이 파일은 그 길의 코드가 어느 파일에 있는지를 쓴다.

| 지도 | 다루는 것 |
|---|---|
| [README.md](README.md) | 코드 지도의 색인 |
| [pure.md](pure.md) | 순수 계층 열 |
| [io.md](io.md) | IO 계층과 창 없는 실행 파일 |
| app.md(이 파일) | 모델 넷, UI 열여덟(키트, 셸, 뷰 열여섯), 조립 하나 |

| 계층 | 크레이트 | `src` 파일 | `src` 줄 |
|---|---|---|---|
| 모델 | [`hbs_workspace`](#hbs_workspace), [`hbs_station`](#hbs_station), [`hbs_runs`](#hbs_runs), [`hbs_assist`](#hbs_assist) | 100 | 39921 |
| UI: 키트와 셸 | [`hbs_ui`](#hbs_ui), [`hbs_shell`](#hbs_shell) | 98 | 48137 |
| UI: 뷰 열여섯 | [`hbs_view_source`](#hbs_view_source), [`hbs_view_steps`](#hbs_view_steps), [`hbs_view_diagram`](#hbs_view_diagram), [`hbs_view_explorer`](#hbs_view_explorer), [`hbs_view_command`](#hbs_view_command), [`hbs_view_problems`](#hbs_view_problems), [`hbs_view_settings`](#hbs_view_settings), [`hbs_view_bench`](#hbs_view_bench), [`hbs_view_dut`](#hbs_view_dut), [`hbs_view_packs`](#hbs_view_packs), [`hbs_view_monitor`](#hbs_view_monitor), [`hbs_view_run`](#hbs_view_run), [`hbs_view_results`](#hbs_view_results), [`hbs_view_conversation`](#hbs_view_conversation), [`hbs_view_review`](#hbs_view_review), [`hbs_view_welcome`](#hbs_view_welcome) | 116 | 63940 |
| 조립(실행 파일 `hbstudio.exe`) | [`hbstudio`](#hbstudio) | 51 | 25741 |
| 합 | 스물셋 | 365 | 177739 |

`tests/` 아래의 시험 코드는 이 표에 들지 않는다(크레이트마다 "시험" 칸에 적는다).

## 이 계층이 지키는 것

규범은 [overview.md](../overview.md) 2절·5절, [설계 11장](../../design/11-modules.md), [quality-rules.md](../quality-rules.md)의 PF·RS다. 코드에서 그것이 보이는 자리만 적는다.

| 지키는 것 | 규범 | 코드에서 |
|---|---|---|
| 모델 서비스는 gpui entity이고 불변 `Arc` 스냅샷을 내고 사건을 보낸다 | RS-1 | 모델 넷의 서비스(`Documents`, `Project`, `Station`, `Runs`, `Assist` 같은 것)는 `cx.new`로 만들어지고 `snapshot`으로 `Arc` 값을 준다. 조립은 `cx.subscribe`로 사건을 받는다(`crates/hbstudio/src/assembly.rs`의 `Assembly::new`) |
| 뷰는 스냅샷으로 그리고 render 안에서 계산하지 않는다 | PF-1, RS-2 | 뷰는 사건이 올 때 스냅샷에서 그릴 값을 미리 만들어 쥐고, `render`는 그것을 그린다. 시험은 창 없는 gpui 시험의 `frame` 기록으로 그린 값을 본다 |
| 1 ms를 넘는 일과 모든 IO는 백그라운드 executor로 간다. 늦게 온 결과는 입력이 바뀌었으면 쓰지 않는다 | PF-3 | `cx.background_spawn`으로 돌리고 `cx.spawn` 안에서 `this.update`로 돌아온다. 예: `crates/hbstudio/src/assembly_commands.rs`의 `format_document`와 `formatted`(판 `revision`을 들고 가고, 그새 문서가 바뀌었으면 `Documents::edit`이 `EditFailure::StaleBase`로 거부한다) |
| 100개를 넘을 수 있는 목록은 가상화하고 행 높이는 고정이다 | PF-2, RS-4 | 키트의 목록, 표, 트리, picker가 한다([키트의 부품](#키트의-부품)). 뷰는 행을 직접 늘어놓지 않고 키트에 행 수와 행 하나를 그리는 함수를 준다 |
| 뷰끼리 서로 모른다 | DR-2 | `tools/policy/layers.json`의 뷰 열여섯의 `deps`는 `hbs_ui`, `@model`, `@pure_data`뿐이다. 선택과 "위치로 이동"은 `hbs_workspace`의 `Navigator`가 나눠 준다. 뷰가 낸 사건을 다른 뷰나 모델로 옮기는 것은 조립이다 |
| 새 패널은 뷰 크레이트 하나와 등록 한 줄이다 | overview 3절 보충 | 등록 한 줄은 `crates/hbstudio/src/assembly_register.rs`의 `registry` 안에서 `Registry::add_panel`에 `Panel::localized`(패널 id, 영어 제목, 한국어 제목, `Region`의 영역, 뷰를 만드는 함수)를 넘기는 호출이다. 크레이트를 작업공간에 들이는 일(뿌리 `Cargo.toml`, `Cargo.lock`, `tools/policy/layers.json`)은 계약 꾸러미의 몫이다 |
| 화면 글은 두 언어다 | ADR 0037 A | 영어와 한국어 짝을 코드에 함께 둔다. 자리와 더하는 방법은 [테마, 치수, 아이콘, 글꼴, 화면 문구](#테마-치수-아이콘-글꼴-화면-문구) |
| GUI와 모델은 장비나 통신 코드를 링크하지 않는다 | HB-19, DR-3, DR-4 | 모델 크레이트는 엔진에 [`hbs_engine_client`](io.md#hbs_engine_client)로만 닿는다(`layers.json`의 `reach`). 조립 `hbstudio`의 `deps`는 `@pure_data`, `@model`, `@ui`뿐이라 IO 크레이트에 직접 닿지 않는다 |

시험은 모두 창 없는 gpui 시험이다(개발 의존 `gpui`의 `test-support`). 크레이트마다 통합 시험 실행 파일은 하나다(`layers.json`의 `integrationTests`). 대개 크레이트 이름의 파일(`crates/hbs_ui/tests/hbs_ui.rs` 같은 것)이 `tests/` 아래 폴더를 모듈로 묶는다. 예외와, `tests/` 아래 파일을 `src`가 `#[path]`로 단위 시험으로 들이는 크레이트는 그 절의 "시험" 칸에 적는다. 고친 뒤 돌릴 명령은 `.\tools\cargo.ps1 test -p <크레이트> --all-features`다. gate의 시험 단계도 `--all-features`로 돌고([tools/README.md](../../../tools/README.md)), 여러 크레이트의 시험이 `fixtures` 기능을 요구한다. 다른 크레이트의 실행 파일을 쓰는 시험은 그것이 빌드 폴더에 먼저 있어야 한다. gate는 `layers.json`의 `testBins`에 적힌 것을 먼저 짓는다. 화면을 띄우거나 읽지 않는다(AGENTS.md 4절). 눈으로 봐야 하는 확인은 [requirements.md](../../spec/requirements.md#4-수용-체크리스트) 4장의 항목마다 "소유자 확인 필요"로 남는다. 시뮬레이션과 재생 상대로 도는 시험은 실장비 검증이 아니다.

## 의존 그림

스물셋 사이의 직접 의존(`Cargo.toml`의 `[dependencies]`)이다. 개발 의존(`hbs_testkit` 같은 것)은 뺐다. 다른 계층은 상자 하나로 줄였다.

```mermaid
flowchart TD
  app[hbstudio]
  shell[hbs_shell]
  ui[hbs_ui]
  subgraph views[뷰 열여섯]
    source[hbs_view_source]
    steps[hbs_view_steps]
    diagram[hbs_view_diagram]
    explorer[hbs_view_explorer]
    command[hbs_view_command]
    problems[hbs_view_problems]
    settings[hbs_view_settings]
    bench[hbs_view_bench]
    dut[hbs_view_dut]
    packs[hbs_view_packs]
    monitor[hbs_view_monitor]
    run[hbs_view_run]
    results[hbs_view_results]
    conversation[hbs_view_conversation]
    review[hbs_view_review]
    welcome[hbs_view_welcome]
  end
  subgraph models[모델 넷]
    workspace[hbs_workspace]
    station[hbs_station]
    runs[hbs_runs]
    assist[hbs_assist]
  end
  io["IO 계층 io.md: hbs_wire, hbs_files, hbs_machine_store, hbs_engine_client, hbs_run_store, hbs_agent, hbs_control_mcp"]
  pure["순수 계층 pure.md: hbs_text, hbs_schema, hbs_script, hbs_catalog, hbs_bench, hbs_plan, hbs_record, hbs_debug"]
  app --> shell
  app --> ui
  app --> views
  app --> models
  shell --> ui
  views --> ui
  source --> workspace
  steps --> workspace
  diagram --> workspace
  explorer --> workspace
  command --> workspace
  problems --> workspace
  settings --> workspace
  bench --> workspace
  bench --> station
  dut --> workspace
  dut --> station
  packs --> workspace
  packs --> station
  monitor --> station
  run --> workspace
  run --> station
  run --> runs
  results --> workspace
  results --> runs
  conversation --> assist
  review --> assist
  workspace --> io
  station --> io
  runs --> io
  assist --> io
  models --> pure
  views --> pure
  app --> pure
```

- `hbs_ui`는 다른 `hbs_*`에 의존하지 않는다. `hbs_shell`은 `hbs_ui`만 쓴다. `hbs_view_welcome`은 `hbs_ui`만 쓴다.
- 모델에서 IO로 가는 간선: `hbs_workspace` → `hbs_wire`, `hbs_files`, `hbs_machine_store`. `hbs_station` → `hbs_engine_client`. `hbs_runs` → `hbs_engine_client`, `hbs_run_store`. `hbs_assist` → `hbs_wire`, `hbs_files`, `hbs_agent`, `hbs_control_mcp`.
- 크레이트마다의 정확한 목록은 그 절의 "의존" 칸이다.

## hbs_workspace

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_workspace` | 모델 | 없음 | [hbs_workspace.md](../../interfaces/hbs_workspace.md) | 문서, 판, 선택, 파일 IO, 파생 계획, 레지스트리 공급, 설정 | 파일 57개, 21965줄 |

앱의 작업공간 모델이다. gpui entity 열 개가 불변 `Arc` 스냅샷을 내고 바뀐 것을 사건으로 알린다. 뷰가 그리는 문서, 분석, 프로젝트, 설정, 선택은 모두 여기서 온다. 해석과 결합은 하지 않고 순수 크레이트의 함수를 배경 실행기에서 부른다([계약 27.31](../../interfaces/hbs_workspace.md#2731-분석-일정-키-발행-신선도-analysis)).

**의존.** 쓰는 것: `hbs_text`([pure.md](pure.md#hbs_text)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_script`([pure.md](pure.md#hbs_script)), `hbs_catalog`([pure.md](pure.md#hbs_catalog)), `hbs_bench`([pure.md](pure.md#hbs_bench)), `hbs_plan`([pure.md](pure.md#hbs_plan)), `hbs_debug`([pure.md](pure.md#hbs_debug)), `hbs_wire`([io.md](io.md#hbs_wire)), `hbs_files`([io.md](io.md#hbs_files)), `hbs_machine_store`([io.md](io.md#hbs_machine_store)), 외부 `gpui`, `serde`, `serde_json`. 시험만: `hbs_testkit`. 쓰는 쪽: `hbs_view_bench`, `hbs_view_command`, `hbs_view_diagram`, `hbs_view_dut`, `hbs_view_explorer`, `hbs_view_packs`, `hbs_view_problems`, `hbs_view_results`, `hbs_view_run`, `hbs_view_settings`, `hbs_view_source`, `hbs_view_steps`, `hbstudio`([#hbstudio](#hbstudio)).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 공개 표면을 다시 내보낸다. 뷰가 의존할 수 없는 `hbs_files`, `hbs_machine_store::read`의 값을 넘겨주고, `hbs_plan`, `hbs_script`, `hbs_debug`(뷰도 의존할 수 있는 `@pure_data`)의 몇 값도 함께 넘겨준다. AI 조작이 고른 파일과 글의 자리를 위해 `hbs_files`의 `HeldPath`(꾸러미 BB2-FIX-FN, main `9965fd4`)와 `HeldPathError`, `relative_in`(계약 59의 4.4절과 7절, 판정 J84·J85, 꾸러미 FU3-FIX-A, main `899fadf5`)을 다시 내보낸다. 작은 함수 셋을 직접 둔다 | `standard_form`, `new_test_skeleton`, `reach_error_text_in`, `NEW_TEST_TITLE`, `HeldPath`, `HeldPathError`, `relative_in` |
| `documents.rs` | entity `Documents`. 열린 문서마다 `hbs_text::TextBuffer`를 쥐고 열기, 편집, 줄 옮기기, 되돌리기, 저장, 만들기, 다시 읽기, 닫기를 한다. 안전 항목 잠금, 문서마다의 중단점 모음과 디버그 선택, 실행 중 줄도 쥔다. 파일 일은 배경 실행기 | `Documents`, `Documents::edit`, `Documents::save_with`, `Documents::set_safety_locked`, `DOCUMENT_MAX_BYTES`, `LINE_MAX_BYTES` |
| `snapshot.rs` | 문서 하나의 불변 스냅샷과 문서 서비스의 사건 | `DocumentSnapshot`, `DocumentEvent` |
| `change.rs` | 판 하나를 낸 변경의 값 | `DocumentChange`, `ChangeSpan`, `ChangeCause`, `EditMerge` |
| `span.rs` | 변경을 바꾸기 하나로 줄이는 계산. 단위 시험이 있다 | `edit_span`, `smallest_span` |
| `ids.rs` | 서비스가 주는 번호. 공개 생성자가 없다 | `DocumentId`, `OpenRequest`, `CreateRequest` |
| `errors.rs` | 호출이 실패한 까닭. `Display`가 없다 | `OpenError`, `EditFailure`, `SaveError`, `IoFailure`, `Leftover`, `CreateFailure` |
| `version.rs` | 저장이 본 디스크 판과 덮어쓰기 방식 | `DiskVersion`, `SaveMode` |
| `disk.rs` | 문서 서비스의 막는 파일 일: 경로 풀기, 여는 규칙의 읽기, 줄 길이 검사, 만들기 검사, 임시 파일과 바꾸기 걸음의 저장. 설정과 UI 상태의 쓰기도 쓴다 | `read_document`, `save_app_file`, `io_failure` |
| `project.rs` | entity `Project`. 연 폴더를 배경에서 한 번에 하나씩 훑고, 입력 세대를 올리고, 저장된 테스트 파일을 다시 색인한다. 프로젝트 DUT 프로필을 저장하면 부모의 변경이 자식의 상속 역할에 반영되도록 폴더를 다시 훑는다. 스냅샷은 파일 종류와 저장된 테스트·그룹·프로필 색인, 저장 안 된 항목 | `Project`, `ProjectState`, `ProjectSnapshot`, `ProjectEvent`, `ScanLimits`, `TestKey` |
| `scan.rs` | 폴더 걷기(막는다). 단위 시험이 있다 | `walk`, `entry_kind`, `listed` |
| `suite.rs` | 실행 묶음(ADR 0058, 꾸러미 SUITE-G): 묶음 파일의 복호(`hbs_bench::suite::decode_suite`)와 엔진과 같은 경로 풀기, 스캔이 두는 사실(`ProjectSnapshot::suite`), 실행을 시작할 때의 다시 읽기(묶음 파일, 범위 파일과 그 가져오기의 닫힘, 막는다), 엔진과 같은 줄의 묶음 실행 입력 다이제스트. 시험은 `tests/suites/` | `ProjectSuite`, `SuiteFacts`, `suite_facts`, `read_suite`, `SuiteRead`, `suite_run_digest` |
| `index.rs` | 저장된 테스트와 최상위 `group`의 이름·선언 `LineId`, 상속을 해석한 DUT 역할·시뮬레이션 모델 또는 해석 거부 사유를 색인한다. 정규화한 문서 파일을 스캔 항목에 대응시킨다. 단위 시험이 있다 | `index_file`, `index_profile`, `IndexTable`, `ScanFiles`, `ProjectSnapshot::groups`, `ProjectSnapshot::profile` |
| `context.rs` | entity `WorkspaceContext`. 고른 DUT 프로필, 벤치, 대상과 그 세대. 프로젝트 폴더마다 마지막 선택을 기억하고 되살린다 | `WorkspaceContext`, `ContextSnapshot`, `ContextEvent`, `Target`, `ProjectChoices`, `RestoreRequest` |
| `navigator.rs` | entity `Navigator`. 작업공간의 선택 하나, 위치로 가기 요청, 기록된 줄을 여는 요청과 그 답 | `Navigator`, `SelectionSnapshot`, `NavigatorEvent`, `NavLineEvent`, `NavTarget`, `ViewTag` |
| `declaration.rs` | 선언으로 가기(`ux.md` 4.9, 꾸러미 UXR-NAV): 캐럿의 이름이 선언된 자리를 배경에서 구한다. 답은 결합의 것(`hbs_plan::name_uses`)이고 짐작하지 않는다 | `Analysis::declaration`, `Declaration`, `DeclarationPlace`, `PlaceMissing` |
| `search.rs` | entity `ProjectSearch`(꾸러미 UXR-NAV): 「찾기」 패널의 결과 하나. 이름을 쓰는 곳이나 글자 그대로의 찾기를 배경에서 돌리고 건너뛴 파일과 그 까닭을 함께 싣는다 | `ProjectSearch`, `SearchQuery`, `SearchReport`, `SearchSnapshot`, `literal_matches` |
| `settings.rs` | entity `Settings`. 로밍 폴더의 `settings.toml`을 배경에서 읽고 범위 패치로 쓴다. 화면 확대는 UI·내용 크기 두 키를 한 번에 교체한다. 키는 `quality-rules.md` 2장의 2~12번 열 | `Settings`, `SettingsSnapshot`, `SettingsEvent`, `SettingKey`, `SETTING_KEYS`, `Language` |
| `ui_state.rs` | entity `UiStateStore`. 로컬 폴더의 `ui-state.json`을 한 번 읽고 하나씩 쓴다. 글의 꼴(JSON 판 3, `UI_STATE_VERSION`. 폴더마다 지닌 중단점이 들었다)도 여기다 | `UiStateStore`, `UiState`, `UiStateLoad`, `UiStateEvent`, `ui_state_to_text`, `ui_state_from_text` |
| `keymap.rs` | entity `Keymap`(계약 변경 KEY-C). 로밍 폴더의 `keymap.toml`을 배경에서 읽어(`parse_toml`, `decode_keymap`) 스냅샷과 지은 유효 표를 낸다. 키 편집기의 쓰기(KEY-G2): 편집을 판정하고(`check_candidate`, `unbind`는 그 행의 판정) 배경에서 파일을 견준 뒤 `hbs_files.md` 42절의 행 패치로 그 행의 바이트만 바꿔 한 번 저장한다. 쓰기 뒤의 행을 바이트 없이 짓는 `edited_rows`(녹화의 판정이 쓴다) | `Keymap`, `KeymapSnapshot`, `KeymapFile`, `KeymapEdit`, `KeymapWriteError`, `Keymap::write`, `edited_rows`, `keymap_from_bytes` |
| `folders.rs` | 앱 폴더 둘과 실행 파일 곁의 앱 자리(`hbs_files::app_places`를 넘겨준다). 단위 시험이 있다 | `AppFolders`, `AppPlaces`, `FolderError`, `app_places` |
| `registry.rs` | entity `Registries`. 팩 자리를 찾아 `hbs_files::load_registry_with_drivers`로 적재하고 `hbs_catalog::Registry::build`로 지어 세대와 함께 발행한다(배경, 한 번에 하나). 프로젝트 파일 상태, 그룹 명령 파일, 벤치 드라이버 스키마, 신뢰 기록 뿌리를 싣는다 | `Registries`, `RegistryState`, `RegistryReady`, `RegistryEvent`, `PackPlaceInputs`, `ProjectFileState` |
| `registry/drivers.rs` | 벤치 드라이버 기술 파일이 선언한 채널과 신원 항목을 옮긴다 | `Declared`, `RegistryReady::bench_driver_channels` |
| `analysis.rs` | entity `Analysis`. 열린 문서마다 분석을 배경에서 돌리고 키(판, 레지스트리, 입력, 문맥 세대)와 함께 발행한다. 완성, 폼 답, 구조 편집의 원천, 실행 입력, AI 검토의 문맥을 주고 `ProjectCheck`를 만든다. 층 이유의 글. `layer_reason_with_paths`는 같은 글에 이유가 말하는 자리를 부르는 쪽의 `show`가 고른 이름으로 싣는다(유니코드가 아닌 절차 파일의 경로도, 꾸러미 FU3-FIX-A, main `899fadf5`, 리뷰 A-F4) | `Analysis`, `DocumentAnalysis`, `AnalysisEvent`, `AnalysisKey`, `freshness`, `LayerReason`, `ReviewContext`, `layer_reason_text_in`, `layer_reason_with_paths` |
| `analysis/review_delta.rs` | 검토 비교에서 풀리지 않은 것이 어느 편집의 것인지 가리고 옛 범위를 되짚는다 | `attribute`, `old_range` |
| `schedule.rs` | 분석의 일정(순수 자료): 문서마다 돌기 하나와 기다림 하나, 전체 상한. 단위 시험이 있다 | `Schedule` |
| `text_layer.rs` | 분석의 텍스트 층: `.hbt`는 `hbs_script::parse`, TOML은 `hbs_files::parse_toml`의 토큰, 개요, 발견. 묶음 파일은 `Decoder::Suite`(꾸러미 SUITE-G) | `TextLayer`, `language`, `TOML_SYNTAX` |
| `derived.rs` | 레지스트리 층과 벤치 층, 파생 계획, 프로필 읽기, 팩 표시, TOML 문서의 발견. 결합은 `hbs_plan::assemble` 하나다 | `script_layers`, `read_bench`, `assembled`, `load_profile`, `PROFILE_CHAIN_UNRESOLVED` |
| `beside.rs` | 문서 옆에서 읽는 파일(import, 프로필 사슬, 절차 파일)을 입력 세대 하나 동안 쥐고 분석과 완성이 나눠 읽는다. 저장 안 된 열린 문서의 글로 바꿔 끼운다 | `Beside`, `Reader` |
| `completion.rs` | 계약 25의 후보(`hbs_plan::complete`)를 메뉴 항목으로 옮긴다(배경). 다시 정렬하거나 거르지 않는다. 코드 명령 후보(`Command`)와 팩 명령의 인자·낱말의 팩(꾸러미 CALC-G) | `CompletionList`, `CompletionItem`, `CompletionRequest`, `ItemPack` |
| `form.rs` | 줄 하나의 폼 답과 선언의 도움말, 발행한 분석이 쥔 입력, 파생 보기의 상태 낱말 | `FormAnswer`, `FormRequest`, `FormHelp`, `DerivedState`, `FormSources` |
| `form/author.rs` | 구조 편집의 칸, 고르기, 미리 보기, 패치 준비. 명령의 구문은 고른 선언에서만 온다. 레벨 읽기의 끝 읽기 행은 `slot` 줄 바로 아래에서만 켜진다(꾸러미 SLOT-G) | `AuthorSource`, `AuthorChoice`, `AuthorField`, `AuthorIssue`, `AuthorOp` |
| `project_check.rs` | entity `ProjectCheck`. 요청할 때만 프로젝트의 모든 테스트 파일을 열린 문서의 분석과 같은 함수로 검사한다(배경). 입력이 바뀌면 보고가 `낡음`이다 | `ProjectCheck`, `ProjectCheckSnapshot`, `ProjectCheckEvent`, `ProjectCheckReport`, `PROJECT_CHECK_FILES_MAX` |
| `run_inputs.rs` | 발행한 분석 하나의 저장한 실행 입력(테스트, 프로필 사슬, 닫힘의 경로와 다이제스트, 기록 폴더)과 내지 못한 까닭. 입력 하나를 쓸 수 없는 까닭 `RunInputsReason::Input`은 값 `InputProblem`(파일과 `InputCause`: `Limit`, `Input`, `Chain`, `Import`)이고 글은 `message_in`, 자리를 `show`가 고르는 `message_with_paths`가 짓는다(`{파일} · {까닭}`. 앞에는 미리 지은 글 `LocalizedText`였다. 꾸러미 FU3-FIX-A, main `899fadf5`). 단위 시험이 있다 | `RunInputs`, `RunInputsState`, `RunInputsReason`, `InputProblem`, `InputCause`, `run_folder` |
| `breakpoints.rs` | 소스 줄의 중단점. 저장 입력, 분석 판, 디버그 선택으로 엔진 위치를 풀고, 다시 읽은 뒤 줄 ID를 다시 붙이고, 실행 중 줄을 문서에 놓는다 | `resolve_source_breakpoints`, `SourceBreakpoints`, `RunBreakpoints`, `BreakpointBasis`, `live_source_row`, `BreakpointChange` |
| `breakpoints/list.rs` | 실행 패널의 중단점 목록과 gutter가 함께 그리는 답, 모두 지우기, 문서 파일의 자리 | `BreakpointRow::shown`, `Documents::shown_breakpoints`, `Documents::clear_breakpoints`, `Documents::file_on_disk` |
| `breakpoints/kept.rs` | 프로젝트가 지니는 중단점(꾸러미 UXR-W3M, ADR 0072): 문서가 닫혀도 줄 번호, 줄의 글, 켜고 끔을 지니고, 다시 열 때 그 줄의 글이 같을 때만 붙인다 | `KeptBreakpoint`, `KeptFile`, `KeptBreakpointsChanged`, `Documents::keep_breakpoints_of` |
| `run_texts.rs` | 실행이 돌린 글(꾸러미 UXR-T1): 실행 입력의 테스트와 그룹 파일의 글을 다이제스트로 쥔다. 시작 때의 바이트가 아니면 주지 않는다 | `RunTextSources::capture`, `RunTexts::line` |
| `unresolved_lines.rs` | 정적 계획이 풀지 못한 원문 줄(미해결 발견, 벤치 층이 없을 때의 `$dut.` 참조) | `unresolved_plan_lines` |
| `draft.rs` | CSV 초안의 앱 몫(꾸러미 CSVD-G, ADR 0056): 분석이 싣는 `unconverted` 줄(`DocumentAnalysis::unconverted`), 그 낱말, 다시 변환의 답(`Analysis::reconvert`)과 거부의 글 | `UnconvertedLine`, `ReconvertAnswer`, `reconvert_refusal_text`, `draft_label`, `unconverted_reason_label` |
| `display_words.rs` | 파생 보기의 공용 글: 건너뜀, 값, 구조 편집과 그 거절. 계획 구간의 글(위치, 시계, 기준점, 길이, 창)은 여기가 아니라 `hbs_plan::words` 한 곳이고, `lib.rs`가 `plan_words`로 다시 내보낸다(꾸러미 FU3-KIT, main `06c6379`: `plan_length_text_in`, `plan_interval_text_in`, `PlanAnchor`, `PLAN_POSITION`, `PLAN_CLOCK`은 없앴다) | `plan_skip_text_in`, `structural_edit_text_in`, `edit_failure_text_in`, `value_text_in`, `SAFETY_READ_ONLY` |
| `document_words.rs` | 문서 열기, 저장, 만들기, 분석 실패의 두 언어 글(공개 모듈). 시스템 원문과 남은 임시 파일을 그대로 싣는다. 원인 글 `system_text_in`은 운영체제의 글을 「운영체제 원문:」 표지 뒤에 싣고(꾸러미 UXR-FIN), 오류 코드가 없으면 `시스템의 글 없음` / `No system text`다. 표준 라이브러리·앱의 영어 글과 `ErrorKind`의 철자는 싣지 않는다(판정 J85). `save_cause_system_text_with_paths`, `step_cause_system_text_with_paths`는 같은 글에 남은 임시 파일을 `show`가 고른 이름으로 싣는다(AI 조작의 글, 꾸러미 FU3-FIX-A, main `899fadf5`). 단위 시험이 있다 | `system_text_in`, `save_cause_system_text_in`, `save_cause_system_text_with_paths`, `step_cause_system_text_with_paths`, `form_reasons_in`, `UNKNOWN_VALUE` |
| `bench_document.rs` | 벤치 문서의 폼. 고른 드라이버의 스키마로만 칸을 읽고 판에 묶인 패치를 짓는다. 저장하지 않는다. 단위 시험은 `crates/hbs_workspace/tests/bench_document/mod.rs`(`#[path]`) | `BenchForm`, `BenchForm::read`, `BenchField`, `BenchDriverFields` |
| `bench_setup.rs` | 벤치 설정 마법사가 쓸 파일(새 벤치, DUT 프로필, 로컬 층)의 계획을 짓고 엔진과 같은 해석기로 검사한다. 있는 벤치에 장비를 더하는 계획과 줄 비교도 여기다(꾸러미 UXR-W3H). 장비를 열지 않는다 | `BenchSetup`, `SetupTexts`, `SetupPlan`, `SetupFile`, `BenchAddition`, `existing_bench`, `line_diff` |
| `setup_write.rs` | entity `SetupWrite`. 확인한 계획(`SetupPlan`)의 파일들을 `Documents`로 만들거나 고치고 저장하며 파일마다 상태를 보인다 | `SetupWrite`, `SetupWriteEvent`, `SetupWrite::states_in` |
| `templates.rs` | 앱 폴더 `templates\`의 매니페스트를 읽어 타입마다 실린 드라이버 템플릿을 답한다(마법사의 드라이버 단계, 꾸러미 UXR-W3H) | `read_templates`, `TemplateShelf`, `ShippedTemplate` |
| `bench_pins.rs` | 저장된 벤치 파일, 그 곁의 로컬 층(ADR 0057, 꾸러미 LB-G: `hbs_files::bench_layers`로 읽고 있는데 못 읽으면 오류), 프로필 사슬의 경로와 다이제스트, 두 층을 합친 저장본의 선언과 장비 목록(막는다). `saved_bench_files`의 실패는 값 `BenchFilesError`(`Bench(BenchLayerError)`, `Chain`)이고 글은 `message_in`과 자리를 `show`가 고르는 `message_with_paths`다(앞에는 미리 지은 글. 꾸러미 FU3-FIX-A, main `899fadf5`) | `saved_bench_files`, `SavedBenchFiles`, `saved_bench_declaration`, `saved_bench_devices`, `BenchFilesError` |
| `bench_local.rs` | 벤치 쪽 「이 PC」 구역의 모델(ADR 0057, 꾸러미 LB-G): 곁의 로컬 층을 읽어 탭의 글에 합친 키 넷의 행, 한 키의 범위 패치와 엔진과 같은 복호·합침 확인, 읽은 바이트를 견주는 쓰기(없으면 만든다). 깨진 층은 원인만 쥐고 쓰지 않는다. 단위 시험은 `crates/hbs_workspace/tests/bench_local/mod.rs`(`#[path]`) | `LocalSection`, `LocalSection::read`, `LocalSection::edit`, `LocalSection::write`, `LocalRow`, `LocalKey`, `LocalLayerState` |
| `dut_document.rs` | DUT 프로필 문서의 잎을 저장된 부모와 엔진의 사슬 규칙으로 푼다 | `DutDocumentReader`, `DutDocumentReader::resolve` |
| `example.rs` | 앱에 묻은 예제를 고른 폴더 아래 새 폴더에 통째로 만든다. 단위 시험이 있다 | `create_welcome_example`, `ExampleProject` |
| `made.rs` | 만들기(예제, 새 프로젝트)가 쓰는 파일. 새로 만든 파일을 쥐고, 되돌릴 때 그 핸들로 곁의 이름으로 옮겨 지운다 | `Made`, `ASIDE_END`, `fill` |
| `new_project.rs` | 장비 없이 시뮬레이션으로 시작하는 새 프로젝트: 레지스트리가 선언한 타입과 파일 짓기, 그 검사. 단위 시험이 있다 | `NewProject`, `NewProject::compose`, `new_project_types`, `NewProjectFiles`, `NEW_PROJECT_TEST_FILE` |
| `new_project/place.rs` | 새 프로젝트의 폴더(없거나 빈 폴더만)와 쓰기(막는다). 단위 시험이 있다 | `create_new_project`, `new_project_place`, `CreatedProject` |
| `new_project/start_test.rs` | 시작 테스트: 고른 역할을 타입이 선언한 안전 상태로 보내고 그 조건을 확인한다 | `StartTest` |
| `scenario_file.rs` | 테스트 파일의 보기, 가져오기, 내보내기 IO(공개 모듈). 변환은 `hbs_plan::scenario_csv`이고, 뷰가 이름으로 쓰도록 `CsvTable`, `CsvRow`, `Format`, `Reason`, `Refusal`, `convert`를 다시 내보낸다(꾸러미 FU3-KIT). `FileError::message_with_paths`는 `message`와 같은 글에 읽은 파일과 남은 임시 파일을 `show`가 고른 이름으로 싣는다(꾸러미 FU3-FIX-A, main `899fadf5`) | `scenario_file::read`, `scenario_file::import`, `scenario_file::read_draft`, `scenario_file::draft_summary`, `scenario_file::publish`, `scenario_file::format_of`, `scenario_file::FileError`, `scenario_file::CsvTable` |
| `fixtures/` | 기능 `fixtures` 뒤의 손 fixture: `mod.rs`(레지스트리 발행 붙잡기), `analysis.rs`(손으로 지은 분석), `cases.rs`(편집 사례), `documents.rs`(바이트 문서와 파일 이름), `project.rs`(작은 프로젝트와 그 스냅샷), `projection.rs`(투영과 폼 답의 사본), `settings.rs`(설정 글과 스냅샷), `settings_write.rs`(설정 쓰기와 깨진 글의 발췌), `snapshot.rs`(서비스가 쥐지 않는 스냅샷) | `snapshot_lf`, `snapshot_small`, `analysis_example`, `settings_cases`, `set_cases`, `projection_suite`, `hold_registry` |

**입구.** 뷰는 아래 entity의 스냅샷을 그리고 사건을 구독한다. `ProjectCheck`와 `SetupWrite` 밖의 여덟은 `Assembly::start`(`crates/hbstudio/src/assembly.rs`)가 만든다. `Registries`와 `Analysis`는 팩 자리가 있을 때만 만들고, 그 `PackPlaceInputs`는 `crates/hbstudio/src/main.rs`가 `app_places`의 값으로 짓는다.

| entity | 스냅샷(읽는 곳) | 사건 | 쓰는 쪽 |
|---|---|---|---|
| `Documents` | `DocumentSnapshot`(`Documents::snapshot`) | `DocumentEvent`, `BreakpointChange`, `LiveLineChanged` | `hbs_view_source`, `hbs_view_steps`, `hbs_view_diagram`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_bench`, `hbs_view_dut`, `hbs_view_run`, `hbs_view_results`, `hbstudio` |
| `Project` | `ProjectState`, `Ready`이면 `ProjectSnapshot`(`Project::state`) | `ProjectEvent` | `hbs_view_explorer`, `hbs_view_run`, `hbstudio` |
| `WorkspaceContext` | `ContextSnapshot`(`WorkspaceContext::snapshot`) | `ContextEvent` | `hbs_view_run`, `hbs_view_bench`, `hbstudio` |
| `Navigator` | `SelectionSnapshot`(`Navigator::selection`) | `NavigatorEvent`, `NavLineEvent` | `hbs_view_source`, `hbs_view_steps`, `hbs_view_diagram`, `hbs_view_command`, `hbs_view_explorer`, `hbs_view_problems`, `hbs_view_results`, `hbs_view_run`, `hbstudio` |
| `Settings` | `SettingsSnapshot`(`Settings::snapshot`) | `SettingsEvent` | `hbs_view_settings`, `hbstudio` |
| `UiStateStore` | 없음. `UiStateStore::load`의 답이 `UiStateEvent::Loaded`의 `UiStateLoad`다 | `UiStateEvent` | `hbstudio` |
| `Registries` | `RegistryState`, `Ready`이면 `RegistryReady`(`Registries::state`) | `RegistryEvent` | `hbs_view_source`, `hbs_view_bench`, `hbs_view_dut`, `hbs_view_packs`, `hbstudio` |
| `Analysis` | `DocumentAnalysis`(`Analysis::snapshot`), `RunInputsState`(`Analysis::run_inputs`) | `AnalysisEvent`(`Updated`, `Stale`, `UnsavedInputs`, `Completions`, `Form`) | `hbs_view_source`, `hbs_view_steps`, `hbs_view_diagram`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_run`, `hbstudio` |
| `ProjectCheck` | `ProjectCheckSnapshot`(`ProjectCheck::snapshot`). `Analysis::new`가 만들고 `Analysis::project_check`가 준다 | `ProjectCheckEvent` | `hbs_view_problems`, `hbstudio` |
| `SetupWrite` | 없음. `SetupWrite::states_in`이 파일마다의 상태 글을 준다. `crates/hbs_view_bench/src/setup.rs`가 만든다 | `SetupWriteEvent` | `hbs_view_bench` |
| `ProjectSearch` | `SearchSnapshot`(`ProjectSearch::snapshot`) | `SearchEvent` | `hbs_view_explorer`(「찾기」 패널) |

- 요청과 답: 완성은 `Analysis::complete`(`hbs_view_source`)이고 답은 `AnalysisEvent::Completions`의 `CompletionList`다. 폼은 `Analysis::form`(`hbs_view_command`)이고 답은 `AnalysisEvent::Form`의 `FormAnswer`다. 구조 편집은 `Analysis::author_source`의 `AuthorSource`다(`hbs_view_command`, `hbstudio`). 신선도는 `freshness`가 `AnalysisKey`와 `Analysis::now`를 견준다([계약 27.31](../../interfaces/hbs_workspace.md#2731-분석-일정-키-발행-신선도-analysis), [27.33](../../interfaces/hbs_workspace.md#2733-완성-analysiscomplete), [27.43](../../interfaces/hbs_workspace.md#2743-표면과-책임)).
- 화면 글: `layer_reason_text_in`, `layer_reason_with_cause_in`, `document_words`, `crates/hbs_workspace/src/display_words.rs`의 함수들을 뷰가 그대로 쓴다. 이름이 `_with_paths`로 끝나는 짝(`layer_reason_with_paths`, `InputProblem::message_with_paths`, `BenchFilesError::message_with_paths`, `FileError::message_with_paths`, `document_words::save_cause_system_text_with_paths`)은 같은 글에 자리를 `show`가 고른 이름으로 싣는다. 화면은 경로 그대로이고, AI 조작의 글은 계약 59의 7절 「글의 자리」를 따른다([AI 조작의 길](#ai-조작의-길)). 계획 구간의 글은 `hbs_plan::words`이고, `hbs_plan`에 의존하지 않는 뷰(실행 뷰)는 다시 내보내기 `hbs_workspace::plan_words`로 닿는다.
- 벤치와 DUT 문서: `BenchForm::read`, `BenchSetup::compose`(`hbs_view_bench`), `DutDocumentReader`(`hbs_view_dut`, `hbs_view_run`).
- 막는 함수(부르는 쪽이 배경에서 돌린다): `create_welcome_example`, `standard_form`, `saved_bench_files`, `saved_bench_devices`, `RestoreRequest::check`(`hbstudio`), `create_new_project`(`hbs_view_dut`), `scenario_file::read`(`hbs_view_source`, `hbstudio`), `BreakpointRow::shown`, `Documents::file_on_disk`(`hbs_view_run`).
- AI 검토의 계획 비교는 `Analysis::review_context`의 `ReviewContext`다(`crates/hbstudio/src/assembly_assist_review.rs`).

**주의.**

- 상한(코드 상수): `ANALYSES_RUNNING_MAX` = 2(모든 문서를 합쳐 동시에 도는 분석), `PROJECT_CHECK_FILES_MAX` = 500, `PROJECT_CHOICES_MAX` = 16, `DOCUMENT_MAX_BYTES`(`hbs_files::TEXT_INPUT_BYTES_MAX`, 2 097 152), `LINE_MAX_BYTES`(65 536), `SETTINGS_MAX_BYTES`와 `UI_STATE_MAX_BYTES`(`1 << 20`), `RECENT_FOLDERS_MAX` = 10, `SESSION_TABS_MAX` = 64, `ScanLimits::PRODUCT`(항목 50 000, 깊이 64). 완성의 상한은 `hbs_plan`의 `COMPLETION_ITEMS_MAX`(200)를 넘겨준 것이다.
- gate: `tools/policy/layers.json`의 `tools/policy/layers.json`의 `deps`는 `@pure_data`, `hbs_wire`, `hbs_files`, `hbs_machine_store`이고 레이어는 `model`이다(`gpui_platform` 없음). `api` 규칙 `machine-store-app`이 `hbs_machine_store`를 `read`(시험은 `fixtures`)로만 좁힌다. 모든 크레이트의 `spawn`, `ffi`, `device`, `no-window-control`, `end-recorded-cli-only`도 걸린다. `hbs_engine_client`에 의존하지 않으므로 엔진에 닿지 않는다(`reach`).
- 스레드: 파일 IO와 해석은 `cx.background_spawn`이고 상태는 전경에서만 바뀐다([quality-rules.md](../quality-rules.md) PF-3). 늦게 온 결과는 세대나 키로 견주어 놓지 않는다(I3). 서비스는 `cx.notify`를 부르지 않고 사건만 낸다([계약 27.9](../../interfaces/hbs_workspace.md#279-보장-호출자의-의무-가정하면-안-되는-것)). 예외는 `SetupWrite`다: `SetupWriteEvent::Changed`와 함께 `cx.notify`를 부른다.
- 불변식([overview.md](../overview.md#4-불변식)): I1(편집은 건드린 바이트만 바꾸는 패치다), I2(`SelectionSnapshot`과 중단점은 `LineId`로 가리키고 `Documents::move_lines`도 줄 ID를 지킨다), I3(`AnalysisKey`의 네 수, `freshness`, `ProjectCheckSnapshot`의 `freshness`), I9(`Analysis::run_inputs`는 관련 문서가 모두 저장되었을 때만 `Ready`이고 숨은 저장이 없다).
- `crates/hbs_workspace/src/lib.rs`의 다시 내보내기는 뷰가 IO 크레이트 `hbs_files`, `hbs_machine_store`에 의존할 수 없어서 있다(`hbs_plan`은 `@pure_data`라 뷰도 의존할 수 있다). 지우면 뷰가 깨진다.
- 만드는 차례가 있다: `Registries::new`는 `Project`와 `Documents`를, `Analysis::new`는 `Documents`, `Project`, `Registries`, `WorkspaceContext`의 사건을 따른다.
- 기능 `fixtures`는 dev-dependencies만 켠다. `Registries`에 그 기능 뒤의 필드(`hold_publication`)가 있다. fixture 스냅샷의 문서 id는 raw 1이고 서비스는 2부터 준다(`FIRST_DOCUMENT`).
- `crates/hbs_workspace/src/example.rs`는 `templates/welcome/`의 파일을 `include_bytes!`로 묻는다. 설정 키는 `SETTING_KEYS`가 전부다([quality-rules.md](../quality-rules.md#2-설정-st)).

**시험.** 통합 시험 대상은 `crates/hbs_workspace/tests/hbs_workspace.rs` 하나이고 `crates/hbs_workspace/tests/` 아래 폴더마다 모듈 하나를 묶는다(`layers.json`의 `integrationTests`). 기능 `fixtures` 없이는 `compile_error!`다.

| 모듈 | 보는 것 |
|---|---|
| `support` | 시험의 수단: 임시 폴더 `Scratch`, 사건 기록기 `EventLog`와 `Recorder`, 서비스 묶음 `Services`, `hbs_files::fixtures` 폴더의 사본. `checks`가 그 수단을 시험한다 |
| `surface` | 계약 표면의 시그니처와 trait(`contract27`, `contract27a2`, `contract27b`). 자료 파일은 `crates/hbs_workspace/tests/surface/contract27/ui_state/`의 `.json`, `.jsonl` |
| `fixture` | `crates/hbs_workspace/src/fixtures/`의 손 값이 약속한 성질을 갖는지 작은 모형으로 본다 |
| `documents`, `documents2`, `lines` | 문서 서비스: 열기, 편집, 저장, 닫기(계약 45), 만들기, 덮어쓰기, 다시 읽기, 줄 옮기기, 줄 길이 한도. 한글과 공백 경로(`FILE_NAMES`) |
| `project`, `index` | 훑기의 나열, 차례, 한도, 상태, 입력 세대. 테스트 색인과 저장 안 된 항목 |
| `navigate` | 비었다. 이동의 시험은 `crates/hbs_workspace/tests/surface/contract27/context.rs`에 있다 |
| `settings`, `settings_write`, `ui_state`, `places`, `temporary` | 설정 읽기와 설정 11, 키 하나 쓰기의 바이트와 거절, UI 상태 저장소(자료 파일은 `crates/hbs_workspace/tests/ui_state/`의 셋), 앱 자리와 앱 폴더 만들기, 세 작성자의 임시 파일 이름 |
| `registry`, `trust`, `adopt`, `seam` | 레지스트리 공급, PC 저장소의 신뢰 기록과 사용자 팩, 계획에 닿은 팩 파일만 드는 것, 발행을 붙잡은 동안의 완성 세대 |
| `analysis`, `derived`, `projection` | 텍스트 층, 키, 일정, 빠른 수정, 완성. 레지스트리 층과 벤치 층, 파생 계획, 문서 옆 파일, 멀티 프로필. 발행한 투영과 폼 답을 `fixtures::projection`의 손 기준과 견준다 |
| `project_check` | 프로젝트 검사, 선언으로 뺀 파일, 시작 전 거절 |
| `run_inputs` | 저장한 실행 입력, 중단점 풀이와 목록(`fx_brk`) |
| `fx_auth`, `new_project`, `scenario_state` | 폴더마다의 선택 기억과 되살리기(자료 파일 `crates/hbs_workspace/tests/fx_auth/choices.json`), 새 테스트 골격, 새 프로젝트, 테스트 파일 변환 |

- 단위 시험: 모듈 표에 "단위 시험이 있다"고 적은 아홉 파일의 `#[cfg(test)]` 모듈, 그리고 `crates/hbs_workspace/src/bench_document.rs`가 `#[path]`로 부르는 `crates/hbs_workspace/tests/bench_document/mod.rs`와 `src/bench_local.rs`가 부르는 `crates/hbs_workspace/tests/bench_local/mod.rs`(통합 시험 대상이 아니다).
- fixture: `crates/hbs_workspace/src/fixtures/`, `hbs_files::fixtures`의 폴더(`product_place`는 저장소의 `packs/`, `example_project`, `demo_project`), 저장소의 `fixtures/s2/`, `fixtures/s3/`, `fixtures/s5/demo/`, `fixtures/s8/multi_profile/`, `fixtures/s9/new_project/`.
- 명령: `.\tools\cargo.ps1 test -p hbs_workspace --all-features`. 공개 표면을 바꿨으면 쓰는 쪽 열셋을 함께 돌린다. fixture를 바꿨으면 기능 `fixtures`로 그것을 쓰는 `hbs_view_command`, `hbs_view_diagram`, `hbs_view_dut`, `hbs_view_explorer`, `hbs_view_problems`, `hbs_view_results`, `hbs_view_run`, `hbs_view_settings`, `hbs_view_source`, `hbs_view_steps`, `hbstudio`를 돌린다.

## hbs_station

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_station` | 모델 | 없음 | [hbs_station.md](../../interfaces/hbs_station.md) | 엔진 세션, 장비, 무장, 모니터, 수동 조작 | 파일 10개, 3083줄 |

**의존.** 쓰는 것: `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_catalog`([pure.md](pure.md#hbs_catalog), 읽기의 능력을 찾는 `Registry::lookup`. 꾸러미 FU-RUN2, main `9b3e1bb`), `hbs_engine_client`([io.md](io.md#hbs_engine_client)), 외부 `gpui`, `futures`. 시험만: `hbs_testkit`, `hbs_catalog`의 `fixtures`(std 레지스트리). 쓰는 쪽: `hbs_view_bench`, `hbs_view_dut`, `hbs_view_monitor`, `hbs_view_packs`, `hbs_view_run`, `hbstudio`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 엔진 세션 모델의 뿌리. entity, 스냅샷, 사건, 세션 상태, 오류와 그 두 언어 글을 둔다. 엔진 클라이언트의 타입(팩 조작 타입, `ClientError`, `EngineEnd`)을 다시 내보낸다. 엔진을 쓸 수 없는 까닭의 글은 자리를 받아 짓는다: `EngineUnavailable::message_with_paths`, `StationError::reason_with_paths`, `StationError::message_with_paths`, `SessionEnd::message_with_paths`가 엔진의 파일과 띄우기 오류가 싣는 자리(`hbs_rpc`의 `Error::said_with_paths`)를 `show`가 고른 이름으로 싣고, `EngineUnavailable::path()`가 그 엔진의 파일을 준다. 꾸러미 FU3-FIX-A 2회차, main `899fadf5`, 판정 J89의 N2. 뒤에 바뀜(꾸러미 FU3-FIX-E, 판정 J91): 엔진 클라이언트의 `Places`도 다시 내보낸다. 글은 안의 `message_with`·`reason_with`가 `Places`로 짓는다: `message_in`, `reason_in`은 `Places::Written`(화면의 글, 앞과 같은 바이트), `*_with_paths`는 `Places::Shown(show)`이다. 띄우기 실패가 실은 클라이언트 오류는 `ClientError::detail_with`로 지어, 엔진의 오류 답 글이 지닌 자리도 `show`의 이름이다. 단위 시험이 있다 | `Station`, `StationSnapshot`, `StationEvent`, `SessionState`, `SessionEnd`, `EnginePlace`, `EngineUnavailable`, `EngineUnavailable::message_with_paths`, `EngineUnavailable::path`, `StationError`, `StationError::reason_with_paths`, `StationError::message_with_paths`, `SessionEnd::message_with_paths`, `Places` |
| `session.rs` | 세션의 수명(계약 36). 띄우기와 악수, 제어 사건 받기, 전경 심장박동, 정상 끝내기와 떠나기, OS 종료 관찰. 늦은 사건은 세대로 거른다 | `Station::start_session`, `Station::end_session`, `Station::abandon_session` |
| `bench.rs` | 벤치 세션(계약 37). 요청은 한 번에 하나이고 안전 요청만 앞 요청을 추월한다. 세대와 순번이 현재인 답만 게시하고, 잃은 답에는 낡음을 붙인다. 창 닫기 검토와 배선 바꿈 확인도 여기다. 벤치 고장의 글은 `BenchFault::description_in`(화면)과 `description_with(lang, places)`(AI 조작의 글: 엔진의 오류 답 글이 지닌 자리를 `Places`로. 꾸러미 FU3-FIX-E, 판정 J91)다 | `BenchSnapshot`, `BenchRequest`, `BenchOperation`, `BenchFault`, `BenchFault::description_with`, `IssuedPermit`, `Station::request_bench`, `Station::select_bench_files` |
| `recovery.rs` | 연결 없이 안전 상태로(FX-SAFE). 통전 기록부 읽기의 번호와 차례, `bench.recover` 한 번과 그 답. `bench.rs`의 자식 모듈이다(`#[path]`) | `LedgerReading`, `LedgerTicket`, `LedgerRecovery`, `RecoveryRequest`, `RecoveryAnswer`, `Station::begin_ledger_read`, `Station::note_ledger_read` |
| `permits.rs` | 이 PC의 무인 실행 허가 목록과 거두기(꾸러미 UXR-W3I). 엔진의 `permit.manage`로만 읽고, 시킬 때만 읽는다 | `PcPermits`, `PermitListing`, `PermitRequest`, `PermitFailure`, `Station::request_permits` |
| `monitor.rs` | 모니터 배치와 수동 조작. 벤치 연결의 모니터, 시뮬레이션 실행의 모니터와 보이는 세션, 수동 요청의 가용성, 멈춘 자리 | `monitor::MonitorSnapshot`, `monitor::RunMonitor`, `monitor::MonitorShown`, `monitor::MonitorOf`, `BenchSnapshot::manual_available` |
| `monitor/words.rs` | 관측에서 값·출처·원천의 표시 글을 각각 짓고 벤치 원천에 해당 능력의 검증 수준을 붙인다. 모니터 표는 세 조각을 쓰고 실행 패널은 같은 조각을 한 줄로 이어 쓴다. 벤치 패널도 이곳의 수준 낱말을 쓴다 | `monitor::ReadingText`, `monitor::reading_text_parts_in`, `monitor::reading_text_in`, `monitor::verification_level_in` |
| `monitor/verification.rs` | 벤치 값의 검증 수준을 찾는 곳 하나: 관찰의 `role_type` 증거 → `Registry::lookup` → 타입의 읽기마다 그룹(없으면 `base`) → 그 역할에 배선된 장비의 그 능력의 `verification` 증거. 모니터와 실행 패널, 벤치 패널(장비의 `base`)이 쓴다(꾸러미 FU-RUN2, main `9b3e1bb`) | `monitor::bench_readings`, `monitor::BenchReading`, `monitor::capability_verification`, `monitor::BASE_CAPABILITY` |
| `words.rs` | 계약 38의 상태 낱말(벤치, 장비, 신원, 채널의 네 축)과 아이콘의 심각도. 모르는 철자는 `이 버전이 모르는 값 <철자>`로 남긴다 | `StatusWord`, `status_text_in`, `Severity`, `phase_severity`, `channel_severity` |
| `fixtures/` | `fixtures` 기능의 시험 값. `mod.rs`(손 스냅샷 발행, 손 장벽 붙이기, 심장박동 멈추기), `bench.rs`(시험이 손으로 답하는 벤치 장벽) | `fixtures::publish`, `fixtures::attach_bench`, `BenchBarrier`, `BenchCall` |

**입구.**

- `Station`은 gpui entity다. 조립이 `crates/hbstudio/src/assembly.rs`에서 `Station::new`로 하나 만든다. 엔진 자리(`EnginePlace`)는 조립이 정한다.
- 스냅샷은 `StationSnapshot`(`Station::snapshot`, `Arc`)이다. `session`, `generation`, `bench`(`BenchSnapshot`), 실행 모니터 `run_monitor`, `monitor_shown`을 싣는다. 모니터 패널은 `StationSnapshot::monitor`, 실행 패널은 `StationSnapshot::monitor_of`로 찾는다.
- 사건은 `StationEvent`다. `Changed`(새 스냅샷), `SessionReady`(세대와 송신 손잡이 `Rc<RefCell<EngineControl>>`), `Control`(그 세대의 클라이언트 사건), `ClientError`.
- 세션은 `Station::start_session`으로 연다. 벤치 패널의 설정 마법사, 팩 관리자, 실행 패널, 조립이 부른다. 열린 엔진에 요청하는 쪽(`hbs_view_run`, `hbs_view_packs`)은 `Station::ready_control`로 손잡이를 받는다. 창이 떠날 때 조립이 `Station::abandon_session`을 부른다.
- 벤치는 `Station::request_bench`다. `hbs_view_bench`, `hbs_view_monitor`, 조립이 부른다. 통전 기록부의 읽기는 `Station::begin_ledger_read`, `Station::note_ledger_read`, `Station::note_ledger`로 준다(조립의 `crates/hbstudio/src/assembly_bench.rs`, 벤치 패널).
- 실행 모델로 가는 길은 `hbs_view_run`의 `Launch`(`crates/hbs_view_run/src/launch.rs`)다. `SessionReady`에 `Runs::start_with`를 부르고 `Control`을 `Runs::receive`로 넘긴다([#hbs_runs](#hbs_runs)).
- 화면 글은 `BenchSnapshot::status_in`, `BenchSnapshot::safety_request_unavailable_in`, `BenchSnapshot::make_safe_unavailable`, `StationError::message_in`, `status_text_in`에 화면 언어를 주어 얻는다. 모니터 값의 글은 `monitor::reading_text_in`, 검증 수준의 낱말은 `monitor::verification_level_in`이다.
- 벤치 값의 검증 수준은 `monitor::bench_readings(관찰, 레지스트리)`가 찾는다. 레지스트리는 조립이 모니터 패널(`MonitorPanel::set_inputs`)과 실행 패널(`RunPanel::set_registry`)에 같은 스냅숏으로 준다(`crates/hbstudio/src/assembly_stage5.rs`의 `registry_inputs`).

**주의.**

- 스레드를 만들지 않는다. 띄우기(파일 확인과 `launch`)와 제어 사건의 `next_event` 기다림은 배경 실행기(`background_spawn`)에서 하고, 상태는 전경에서만 바꾼다. 엔진 프로세스는 `hbs_engine_client`가 Cooperative로 띄운다. Station에는 강제 종료가 없다([I8](../overview.md#4-불변식)).
- 심장박동은 `Ready`인 세대의 전경 타이머에만 붙는다(`HEARTBEAT_INTERVAL_MS`, `hbs_engine_client`의 500 ms). 전경이 막히면 함께 멎는 것이 계약이다([전달과 시간](../../interfaces/hbs_station.md#전달과-시간)).
- 비동기 답은 모두 `generation`(벤치는 순번 `bench_serial`도)이 현재일 때만 게시한다. 새 답의 길을 더할 때 이 검사를 빠뜨리기 쉽다.
- 한 번만 보낸다([I7](../overview.md#4-불변식)). 잃은 벤치 답과 복구(`bench.recover`)를 다시 보내지 않는다.
- 안전은 읽은 관찰로만 확인한다([I15](../overview.md#4-불변식)). `BenchSnapshot::outgoing_wiring_confirmed`, `LedgerRecovery::confirmed`는 엔진의 관찰과 답으로만 참이다. 모델은 장비를 열지 않고 무장을 대신하지 않는다. AI 조작도 사람의 요청과 같은 표면을 지난다([AI 조작과 벤치](../../interfaces/hbs_station.md#ai-조작과-벤치-계약-59-adr-0045)).
- 상한: `crates/hbs_station/src/monitor.rs`의 `HISTORY_BATCHES`(128)는 모니터 하나가 지니는 배치 수다. 밀려난 수는 `MonitorSnapshot`의 `evicted`에 센다.
- 실행 id(`00000001`)와 벤치 연결 번호는 되풀이된다. 세션 이름(`MonitorSnapshot::session`)만으로 두 실행을 가르지 않는다: 실행 모니터는 `RunMonitor::generation`과 station이 매긴 번호 `MonitorSnapshot::opened`를 함께 본다. 엔진의 `run.finished`를 받은 실행 모니터는 `finished`이고, 같은 세션에서 그 id로 온 배치는 다음 실행의 새 모니터를 연다(꾸러미 MON-FIX, `StationSnapshot::run_finished`). 실행은 시작을 청할 때의 다음 번호(`StationSnapshot::next_run_monitor`)를 `RunView::monitor_from`으로 가지고, 그 실행의 모니터는 `RunMonitor::is_of`(엔진 세션, id, 번호 이상)로 찾는다. 다음 실행의 첫 배치 전에 station이 가진 끝난 실행의 모니터는 다음 실행의 것이 아니다(꾸러미 MON-FIX2).
- `BenchSnapshot`의 `idle_received`는 `std::time::Instant::now`로 찍는다. gpui 시험 실행기의 시계가 아니다.
- gate: `tools/policy/layers.json`의 `deps`는 `@pure_data`, `hbs_wire`, `hbs_engine_client`다. `reach` 규칙에 따라 `hbs_engine`에는 `hbs_engine_client`로만 닿고, `hbs_view_conversation`, `hbs_view_review`는 이 크레이트에 닿지 않는다.

**시험.**

- `crates/hbs_station/tests/hbs_station.rs` 하나가 `bench`, `probes`, `session`, `support`를 묶는다.
- `crates/hbs_station/tests/bench/`(`mod.rs`, `ledger_order.rs`, `recovery.rs`): 프로세스 없이 `fixtures::attach_bench`와 `BenchBarrier`로 본다. 늦은 답과 안전 요청의 추월, 수동 요청, 탐색의 질의, 기록부 읽기의 차례, 연결 없는 복구.
- `crates/hbs_station/tests/session/`: 재생 상대 프로세스로 엔진 파일 없음, 띄우기 실패의 두 언어 글, 끝내기, 심장박동, 떠나기를 본다.
- `crates/hbs_station/tests/probes/`: 절대 경로 자리, V-1(`hbs_testkit::supervise`의 한도 있는 감독기 안의 실제 재생), V-2(빌드 폴더의 `hbs.exe`, `hbs-sim.exe`, `hbs-peer.exe`와 저장소 `packs/`로 만든 스크래치 설치), 손 스냅샷의 발행.
- `crates/hbs_station/tests/support/mod.rs`: `fixtures/s3/control/`의 대화록과 대본 여덟(`SCRIPTS`), 실행 파일 찾기 `built`, 재생 상대 만들기 `replay`, 감독기 `supervised`.
- `crates/hbs_station/tests/bench/revisions.rs`와 `crates/hbs_station/tests/monitor/runs.rs`는 `tests/` 아래 있지만 `crates/hbs_station/src/bench.rs`, `crates/hbs_station/src/monitor.rs`가 `#[path]`로 넣는 단위 시험이다. 같은 꼴로 `crates/hbs_station/tests/monitor/words.rs`(값의 글과 수준의 낱말, 두 언어의 손 글)와 `crates/hbs_station/tests/monitor/verification.rs`(읽기마다 제 능력의 증거, 배선된 장비, 없는 타입과 두 주판)를 `src/monitor/words.rs`, `src/monitor/verification.rs`가 넣는다. 통합 시험에 들지 않는다. `crates/hbs_station/src/words.rs`의 단위 시험은 `fixtures/s4/bench/status-words.txt`와 견준다.
- 시험 실행 파일: `tools/policy/layers.json`의 `testBins.map`이 이 크레이트에 `hbs_cli`, `hbs_simhost`, `hbs_testkit`을 둔다(앞의 둘은 꾸러미 FU-TOOL, main `e7fef78`). core gate는 시험 전에 그 꾸러미들의 실행 파일과 예제를 짓는다: `crates/hbs_station/tests/probes/`의 스크래치 설치가 `hbs.exe`, `hbs-sim.exe`, `hbs-peer.exe`를 복사한다. 시험은 시험 실행 파일의 부모 폴더에서 `hbs-peer.exe`를 찾아 스크래치 폴더에 `hbs.exe`로 복사하고 곁에 대본을 쓴다. Station은 그 경로를 `EnginePlace`로 받아 실제 프로세스로 띄운다.
- 명령: `.\tools\cargo.ps1 test -p hbs_station --all-features`. gate처럼 `--all-features`로 돌린다. `crates/hbs_station/tests/bench/`가 `fixtures` 기능을 쓴다. 함께 돌릴 하류: `hbs_view_bench`, `hbs_view_dut`, `hbs_view_monitor`, `hbs_view_packs`, `hbs_view_run`, `hbstudio`.

## hbs_runs

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_runs` | 모델 | 없음 | [hbs_runs.md](../../interfaces/hbs_runs.md) | 실행 제어, 결과, 디버그 연결 | 파일 12개, 5886줄 |

**의존.** 쓰는 것: `hbs_debug`([pure.md](pure.md#hbs_debug)), `hbs_engine_client`([io.md](io.md#hbs_engine_client)), `hbs_run_store`([io.md](io.md#hbs_run_store)), `hbs_record`([pure.md](pure.md#hbs_record)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_text`([pure.md](pure.md#hbs_text)), 외부 `futures`, `gpui`. 시험만: `hbs_wire`([io.md](io.md#hbs_wire)), `hbs_testkit`. 쓰는 쪽: `hbs_view_results`, `hbs_view_run`, `hbstudio`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 실행 모델의 뿌리(계약 36·37). entity, 스냅샷, 사건, 요청과 선택, 실행 보기, 끝의 원인과 상태 낱말, 사람의 물음, 이력 항목. `RunOutcome::message_with_paths`와 `RunView::state_words_with_paths`는 `message_in`, `state_words`와 같은 글에 엔진 거부가 되돌려 준 입력의 경로를 `show`가 고른 이름으로 싣는다(꾸러미 FU3-FIX-A, main `899fadf5`). 뒤에 바뀜(꾸러미 FU3-FIX-E, 판정 J91): 엔진이 쓴 글(거부의 세부와 글, 한국어 `message`, 끝 원인과 제어 오류의 `detail_with`)의 자리도 그렇다. 안의 `message_with`·`state_words_with`가 `hbs_engine_client::Places`로 짓고, `message_in`·`state_words`는 `Places::Written`이다 | `Runs`, `RunsSnapshot`, `RunsEvent`, `RunRequest`, `RunChoices`, `RunView`, `RunOutcome`, `RunOutcome::message_with_paths`, `RunView::state_words_with_paths`, `EndCause`, `PersonWait`, `RunEntry`, `HistoryState`, `RunError` |
| `control.rs` | 엔진 제어. 시작(`run.start`, 디버그 시작. 실행 묶음은 `RunChoices::suite`의 `suite`와 그 다이제스트, 꾸러미 SUITE-G), 사건 받기, 첫 정지와 두 번째 정지, 디버그 조작, 사람의 답과 한계의 `timeout`, 끝난 실행의 기록 읽기, 여러 DUT 프로필의 차례 | `Runs::start_with`(첫 인자 `StartSession`: 세대와 station의 다음 실행 모니터 번호, 꾸러미 MON-FIX2), `Runs::receive`, `Runs::stop`, `Runs::request_debug_control`, `Runs::answer_person`, `Runs::begin_series` |
| `load.rs` | 기록 폴더를 배경에서 읽고 접는다. 이력 나열, 기록의 프로젝트 뿌리, 저장소 오류의 두 언어 글. 기록 폴더를 나열하지 못한 이력의 실패(`HistoryState::Failed { out, detail }`)는 `history_reason`이 짓고 그 `detail`은 `out` 자신의 경로를 다시 싣지 않는다: `out`을 읽지 못한 글은 시스템의 글 그대로, 그 아래 자리는 `out`에서의 이름이다. 보이는 쪽이 `out`을 곁에 말한다(결과 패널은 경로로 `쓸 수 없음({out}: {원인})`, AI 조작 `list_records`는 자리로. 꾸러미 FU3-FIX-A, main `899fadf5`). 저장소·정리 이유의 자리는 `record_member`가 그 글의 언어로 짓는다: 기록 폴더 아래 파일은 폴더에서의 이름, 폴더 자신이나 그 밖은 `record` / `기록`(검토 BB3-FN의 F14: 앞에는 두 언어 모두 영어 `record`였다. 꾸러미 BB3-FIX-OP). `RunResults::read_from`은 부르는 쪽의 배경 작업에서 기록 하나를 결과 보기를 바꾸지 않고 읽는다(조립의 AI 조작 `get_record`, `export_record`). 앞의 `Runs::read_record`는 제품에서 부르는 곳이 없어 지웠다(검토 BB3-UI의 F9, 꾸러미 BB3-FIX-OP). 비공개 `read_record`는 읽기 함수를 받는 접기의 몸이다. 단위 시험이 있다 | `Runs::read_history`, `Runs::open_record`, `RunResults::read_from`, `record_member` |
| `recorded.rs` | 기록이 지닌 테스트(꾸러미 UXR-TEST): 탐색의 마지막 판정과 「실패한 것만 다시 실행」이 쓴다. 파일은 `test` 줄의 다이제스트로, 테스트는 제목으로 잇는다 | `RecordedTest`, `RecordedOutcome`, `last_records`, `tests_of` |
| `result.rs` | 읽은 기록의 불변 값. 머리, 접기, 판정, 끝 상태, 문제, 첨부, 입력, `let`, 모은 줄, 입력 경로의 풀이, 실행 묶음과 그 항목(`suite`, `suite_entries`, 꾸러미 SUITE-G). 읽기 실패의 글 `ResultsError::message_with_paths`는 자리를 `show`가 고른 이름으로 싣는다 | `RunResults`, `ResultsError`, `ResultsError::message_with_paths`, `RecordedVerdict`, `RecordedProblem`, `TornRecordLine` |
| `debug.rs` | 기록 걷기와 디버그 조작의 가용성. 계약 54의 계획 재생 표면을 다시 내보낸다(뷰와 조립은 `hbs_debug`에 닿지 않는다) | `RecordedWalk`, `RecordedPoint`, `RecordedLimit`, `RunView::debug_action`, `DebugCommand`, `Replay` |
| `export.rs` | 기록 내보내기. `hbs export`와 같은 바이트를 짓고 배경에서 저장소로 쓴다. 실패의 글 `ExportFailure::message_with_paths`는 고른 파일, 기록 폴더, 입력 사본, 남은 임시 파일을 `show`가 고른 이름으로 싣는다(꾸러미 FU3-FIX-A, main `899fadf5`). 단위 시험이 있다 | `RunResults::export`, `RunResults::test_id`, `Runs::export_record`, `ExportFailure`, `ExportFailure::message_with_paths` |
| `removal.rs` | 이력의 기록 지우기. 고를 때 검사, 확인, 여럿 지우기, 중단된 정리의 이어 하기 | `Runs::select_removal`, `Runs::select_removals`, `Runs::confirm_removals`, `SelectedRemovals` |
| `reviewed_input.rs` | 수락한 통전·설정 증가 줄의 다음 실행 확인. 그 줄을 앱의 로컬 폴더 파일에 두어 세션을 넘긴다 | `ReviewedRunInput`, `RunReview`, `Runs::keep_reviews_in`, `Runs::run_review`, `RECORD_FILE` |
| `summary.rs` | 끝난 실행의 판정을 판정과 이유마다 센다 | `VerdictCount`, `verdict_counts_in` |
| `time_text.rs` | 나노초를 반올림 없이 가장 큰 단위의 글로 | `nanos_text`, `unit_for`, `number_in` |
| `words.rs` | 기록의 사실을 말하는 화면 낱말의 표 하나. 결과 보기와 실행 패널이 함께 쓴다. 계산 값의 출처와 근원(`origin_text_in`, `computed_input_text_in`, 꾸러미 CALC-G). 실행 묶음의 낱말(`suite_setup_failed_verdict_in`, `test_verdict_reason_in`, `suite_stop_text_in`, `suite_stopped_text_in`, 꾸러미 SUITE-G). 슬롯의 낱말(`slot_overrun_text_in`, `event_ordinal_text_in`, `end_read_late_text_in`, 꾸러미 SLOT-G). | `verdict_text_in`, `not_run_text_in`, `aborted_by_end_in`, `preflight_refusal_text_in`, `PREFLIGHT_SPELLINGS_WITHOUT_A_WORD`, `slot_overrun_text_in`, `event_ordinal_text_in`, `end_read_late_text_in` |
| `fixtures/` | `fixtures` 기능의 시험 값. `mod.rs`(손 스냅샷, 손 결과, 기록 상수, 이 스레드의 `read_record`)와 손 기록 `ends.run.jsonl`, `first-stop.run.jsonl`, `incomplete.run.jsonl`, `later-end.run.jsonl`, `mismatch.trace.jsonl`, `port-lost.run.jsonl`, `preflight-refused.run.jsonl`, `second-stop.run.jsonl`, `stopped.run.jsonl`. `slot_overran_results`는 손 통과 기록에 판 6의 슬롯 사실(넘김 둘, `ordinal`, `read_late`)을 더한다(꾸러미 SLOT-G). | `fixtures::running`, `fixtures::read_record`, `STOPPED_RECORD`, `ENDS_RECORD` |

**입구.**

- `Runs`는 gpui entity다. 조립이 `crates/hbstudio/src/assembly.rs`에서 `Runs::new`로 만든다.
- 스냅샷은 `RunsSnapshot`(`Runs::snapshot`, `Arc`)이다. 현재 실행 `current`(`RunView`), `last`, `last_choices`, `series`, `history`(`HistoryState`)를 싣는다.
- 사건은 `RunsEvent`다. `Changed`(새 스냅샷), `Opened`(연 기록), `ControlError`, `RemovalFinished`, `RemovalsFinished`, `ReviewRecordFailed`.
- 시작과 진행은 실행 패널이 몬다. `hbs_view_run`의 `Launch`가 Station의 `SessionReady` 손잡이로 `Runs::start_with`를 부르고, `StationEvent::Control`을 `Runs::receive`로 넘긴다([#hbs_station](#hbs_station)). `Runs::stop`, `Runs::request_debug_control`, `Runs::answer_person`, `Runs::begin_series`도 실행 패널이 부른다.
- 조립은 시작할 때 `Runs::keep_reviews_in`, `Runs::inspect_debug_halts`, `Runs::subscribe_run_monitors`를 한 번씩 부르고, 검토를 수락하면 `Runs::note_reviewed`를 부른다. 이력은 `Runs::read_history`로 읽는다.
- 결과는 `Runs::open_record`(결과 보기, 조립), `RunResults::read_from`(조립의 AI 조작 `get_record`·`export_record`가 배경 실행기에서 부른다. `RunsEvent::Opened`를 내지 않는다. 앞의 `Runs::read_record`는 꾸러미 BB3-FIX-OP가 지웠다), `Runs::export_record`, `Runs::select_removals`, `Runs::confirm_removals`(결과 보기)다. 읽은 값은 `RunResults`의 메서드로 본다.

**주의.**

- 스레드를 만들지 않는다. 기록 읽기와 접기(`crates/hbs_runs/src/load.rs`의 `record`), 이력 나열, 지우기, 내보내기 쓰기, 확인 기록 파일의 읽기와 쓰기는 `background_spawn`이고, 상태는 전경에서 바꾼다. 사람의 물음의 한계는 gpui 실행기의 시계(`now`, `timer`)로 잰다. 창 없는 시험은 그 시계를 손으로 돌린다([FX-ASK2](../../interfaces/hbs_runs.md#fx-ask2--사람의-물음과-답-adr-0043-gen-r-21)).
- 엔진에는 Station이 준 송신 손잡이(`Rc<RefCell<EngineControl>>`)로만 닿는다. 프로세스의 실제 종료는 Station이 본다.
- 한 번만 보낸다([I7](../overview.md#4-불변식)). 시작의 답을 잃으면 `EndCause::OutcomeUnknown`이고 다시 보내지 않는다. 첫 정지와 두 번째 정지는 각각 한 번이고, 답을 기다리는 동안(`RunView`의 `stop_pending`) 어떤 정지도 보내지 않는다([정지 요청, 실행의 끝과 그 원인](../../interfaces/hbs_runs.md#정지-요청-실행의-끝과-그-원인)).
- 시작 줄의 바이트는 손 대화록과 견준다. `RunChoices`의 기본, `Runs::subscribe_run_monitors`와 `Runs::inspect_debug_halts`를 부르지 않은 시작은 앞 바이트 그대로여야 한다.
- `crates/hbs_runs/src/load.rs`의 `PROJECT_FILE`(`hbstudio.toml`)과 `RUN_FOLDER_PLACE`(`.hbstudio`, `runs`)는 `hbs_files`의 값을 옮겨 적은 것이다. 이 크레이트는 `hbs_files`에 의존하지 않는다. 그쪽이 바뀌면 함께 바꾼다.
- 상한: `RECORD_BYTES_MAX`(4 MiB)는 확인 기록 파일을 읽는 한도다. 기록 줄의 한도는 저장소의 것이다(`ResultsError::LineTooLong`). `PREFLIGHT_SPELLINGS_WITHOUT_A_WORD`(스무 철자)는 손으로 적은 표이고 `hbstudio`의 시험이 `PreflightKind`와 견준다.
- gate: `tools/policy/layers.json`의 `deps`는 `@pure_data`, `hbs_wire`, `hbs_engine_client`, `hbs_run_store`다. `reach` 규칙은 `hbs_station`과 같다.

**시험.**

- `crates/hbs_runs/tests/hbs_runs.rs` 하나가 `fixture`, `results`, `reviewed_input`, `runs`, `support`, `surface`를 묶는다. `fixture`와 `reviewed_input`은 `fixtures` 기능일 때만 든다.
- `crates/hbs_runs/tests/runs/`: Station 없이 재생 상대에 `hbs_engine_client::launch`로 붙어 `Runs`를 몬다. 시작, 정지, 거부(`replay.rs`), 두 번째 정지(`second_stop.rs`), 사람의 물음(`person.rs`, `fx_ask3.rs`. `fx_ask3.rs`의 상대 일지 줄 기다림은 한도를 사례 한도 밖 `PAST_THE_CASE`에 두고 감독기가 끊는다, 꾸러미 FU3-UI), 멈춤의 들여다보기(`live.rs`), AI가 시작한 실행(`started_by.rs`), 거부의 글, 상태 낱말, 여러 프로필의 차례. 손 대본 `late-refusal.peer`, `refused-answer.peer`, `second-stop.peer`, `second-stop-run.peer`가 이 폴더에 있다. 보낸 줄은 재생 상대의 일지(`hbs_testkit::peer::journal_path`)를 대화록과 견준다.
- `crates/hbs_runs/tests/results/`: 손 기록을 스크래치 실행 폴더에 두고 디스크에서 연다. 접기와 이력, 찢긴 마지막 줄, 지우기, 내보내기(`fx_res.rs`, `fx_meas2.rs`), 끝과 `let`(`fx_ui2e.rs`, `fx_ui3.rs`), 시작한 쪽(`started_by.rs`). 자료 `file-scopes.lines`, `unknown-channel.lines`. 이 폴더의 `input_reads.rs`, `record_paths.rs`, `words.rs`는 `crates/hbs_runs/src/load.rs`, `crates/hbs_runs/src/words.rs`가 `#[path]`로 넣는 단위 시험이다.
- `crates/hbs_runs/tests/reviewed_input/`(세션을 넘는 확인 기록, 읽지 못한 기록과 쓰지 못한 기록), `crates/hbs_runs/tests/fixture/`(손 스냅샷이 서로 다른 값인지), `crates/hbs_runs/tests/surface/`(새 모델의 `NotRead`).
- `crates/hbs_runs/src/`의 단위 시험: `control.rs`(시작 줄의 바이트, `fixtures/s9/start/start.transcript`), `debug.rs`, `lib.rs`, `reviewed_input.rs`, `time_text.rs`. 꾸러미 FU3-FIX-A(main `899fadf5`)가 `export.rs`의 `export_failures_and_run_ends_name_their_files_by_the_callers_words`와 `load.rs`의 `a_record_folder_that_cannot_be_listed_is_not_named_in_its_reason`을 더했다. 꾸러미 BB3-FIX-OP가 `load.rs`의 `history_failure::a_record_folders_reason_names_it_in_the_words_language`(`record` / `기록`)를 더했다.
- fixture: `crates/hbs_runs/src/fixtures/`와 저장소 `fixtures/`의 손 기록과 대화록(`s1`, `s2`, `s3`, `s5`, `s7`, `s9`, `s10`). `crates/hbs_runs/tests/support/mod.rs`의 `SCRIPTS`가 `fixtures/s3/control/`의 여덟을 든다.
- 시험 실행 파일: `testBins.map`이 이 크레이트에 `hbs_testkit`을 둔다. 방식은 `hbs_station`과 같다(`crates/hbs_runs/tests/support/mod.rs`의 `built`, `replay`: `hbs-peer.exe`를 스크래치의 `hbs.exe`로 복사). `crates/hbs_runs/tests/runs/replay.rs`는 `hbs_testkit::supervise`의 감독기 안에서 돈다.
- 명령: `.\tools\cargo.ps1 test -p hbs_runs --all-features`. 기능 없이 돌리면 `fixtures`를 쓰는 무리가 빠진다. 함께 돌릴 하류: `hbs_view_results`, `hbs_view_run`, `hbstudio`.

## hbs_assist

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_assist` | 모델 | 없음 | [hbs_assist.md](../../interfaces/hbs_assist.md) | 대화, 제안 검토 | 파일 21개, 8987줄 |

**의존.** 쓰는 것: `hbs_wire`([io.md](io.md#hbs_wire)), `hbs_text`([pure.md](pure.md#hbs_text)), `hbs_script`([pure.md](pure.md#hbs_script)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_plan`([pure.md](pure.md#hbs_plan)), `hbs_files`([io.md](io.md#hbs_files)), `hbs_bench`([pure.md](pure.md#hbs_bench)), `hbs_agent`([io.md](io.md#hbs_agent)), `hbs_control_mcp`([io.md](io.md#hbs_control_mcp)), 외부 `futures`, `gpui`. 시험만: `hbs_testkit`(한도 있는 감독기, 꾸러미 FU-GA, main `2dbda47`). 쓰는 쪽: `hbs_view_conversation`, `hbs_view_review`, `hbstudio`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 두 패널이 함께 쓰는 대화·검토 모델의 뿌리(계약 42). entity, 대화와 검토의 스냅샷, 사건, 대화 단계, 띄우기 확인의 표. `hbs_agent`의 띄우기 줄과 `acp`를 다시 내보낸다 | `Assist`, `ConversationSnapshot`, `ReviewSnapshot`, `AssistEvent`, `Phase`, `LaunchTicket`, `Assist::ask_to_launch`, `Assist::accept_launch` |
| `session.rs` | 열기, 턴, 취소, 권한 결정, 닫기의 상태 전이. 열기나 턴은 그 주인만 끝낸다 | `Turn`, `PermissionCard`, `Assist::begin_prompt`, `Assist::observe_turn`, `Assist::finish_turn`, `Assist::request_cancel`, `Assist::decide` |
| `display.rs` | ACP 표시 사건을 기록 행으로 쌓는다. 행 수와 바이트에 한도가 있다. 통신의 사건(끝 사유, 고장, 버린 수)은 `hbs_rpc`의 `said`가 짓는 글로 「연결 종료」, 「통신 오류」, 「에이전트 표준 오류」 행에 놓는다(꾸러미 FU3-KIT, main `06c6379`. `acp`가 다시 내보낸 `hbs_rpc`의 타입이라 직접 의존은 없다) | `ConversationRow`, `Caption`, `MAX_ROWS`, `TRANSPORT_MESSAGE` |
| `host_message.rs` | 호스트가 쓰는 두 언어의 글. 통신의 고장은 `Error::said`의 원문을 싣는다. 실패한 파일 걸음의 원인 `io_cause_in`(비공개)은 운영체제의 오류 코드가 있을 때만 그 글이고, 없으면 `시스템의 글 없음` / `No system text`다(판정 J85·J106, 꾸러미 BB3-FIX-TAIL). `detail_in`은 언어마다 다른 원문을 머리말 뒤에 잇는다 | `HostMessage`, `HostMessage::transport` |
| `peer.rs` | 사람이 확인한 대화 하나의 배경 일. 대화 폴더, 에이전트 열기(조작 서버와 함께), 턴 몰기, 사본 회수, 오류의 낱말. 통신에 진 요청은 까닭을 싣는다: `에이전트 통신 실패 · <Error::said>`, `에이전트 응답 없음 · <EndReason::said>`(꾸러미 FU3-KIT). 작업 폴더의 오류는 `workspace_label`과 `workspace_raw`가 짓는다(`작업 폴더 입출력 오류 · {경로} · {원인}`, 원인은 `io_cause_in`). 읽지 못한 사본은 검토 거부 `ReviewRefusal::Workspace`로 그 오류 값을 넘긴다(꾸러미 BB3-FIX-TAIL) | `Peer`, `Peer::start_with_control`, `PeerCommand`, `PeerEvent`, `PeerEvents`, `collected_proposal`, `acp_message` |
| `review.rs` | 바뀐 범위를 양쪽 문서의 의미 단위(테스트 헤더, setup, teardown, 그룹, step, TOML의 키와 테이블)로 묶는다 | `Fragment`, `script_fragments` |
| `review/layout.rs` | 파서가 정한 줄의 소속. 묶기와 부분 적용의 검사에 쓴다 | `Layout` |
| `review_state.rs` | 검토의 불변 판. 파일, 행, 줄 비교, 변경 요약, 남은 제안, 새 파일 행, 거부의 글, 검토의 거절과 턴의 끝 | `ReviewFile`, `ReviewRow`, `RowChanges`, `ReviewSummary`, `NewFileRow`, `ReviewSnapshot::prepare`, `ReviewSnapshot::changes`, `Assist::reject_review` |
| `proposal.rs` | 검토 하나를 일꾼에서 준비한다. 조각, 계획의 영향, 고른 조각을 적용한 대상 문서, 새 파일의 분석 | `ReviewedDocument`, `ReviewedDocument::prepare`, `ReviewedDocument::select`, `ReviewRefusal`, `Assessment`, `assess_new_file` |
| `proposal/tests.rs` | `proposal.rs`의 단위 시험. 가린 프로필 사본, 변경 요약, 다음 요청의 사본 | 없음 |
| `bench_attachment.rs` | 고른 벤치 장비 하나의 사본. `driver`만 싣고 되돌릴 때 원본 바이트에 맞춘다 | `BenchAttachment`, `bench_attachment::hidden_fields` |
| `profile_attachment.rs` | DUT 프로필에서 고칠 수 있는 값만의 사본과 되돌려 놓기 | `ProfileAttachment`, `profile_attachment::hidden_fields` |
| `step_attachment.rs` | step 범위의 사본(첫 줄 하나와 step의 바이트)과 문서 전체 제안으로 되돌리기 | `StepRange`, `step_attachment::step_at`, `StepAttachment`, `StepAttachment::whole`, `StepAttachment::continued` |
| `step_attachment/tests.rs` | `step_attachment.rs`의 단위 시험 | 없음 |
| `unopened.rs` | 탭이 열지 않은 파일을 탭 문서의 한도 아래에서 읽는다(`hbs_files`). 넘으면 자르지 않고 거부한다. 읽지 못하면 `파일을 읽지 못함 · {원인}`이고 원인은 `io_cause_in`이다(꾸러미 BB3-FIX-TAIL). 단위 시험이 있다 | `read_unopened`, `UnopenedFile`, `ATTACHMENT_LIMITS` |
| `closed.rs` | 이번에 앱을 띄운 뒤 닫은 대화의 읽기 전용 사본(꾸러미 UXR-W3N, ADR 0072). 메모리에만 있다 | `ClosedConversations`, `ClosedConversation`, `CLOSED_CONVERSATIONS_KEPT` |
| `operate.rs` | AI 조작(계약 59)의 표면. 카드, 카드 상태, 사람의 답, 기다림, 새 파일 제안, 통로 상태, 스냅샷, 사건, 오류. `hbs_wire::operate`의 동작·결과·사실 타입과 `Channel`을 다시 내보낸다 | `OperateSnapshot`, `OperationCard`, `CardState`, `CardAnswer`, `OperateEvent`, `OperateError`, `ChannelState`, `Operation`, `Outcome`, `performed` |
| `operate/cards.rs` | 카드의 차례. 받기, 승인, 기다림, 끝, 철회, 턴과 통로와 대화의 끝, 카드 한도 | `Assist::attach_operations`, `Assist::card_available`, `Assist::answer_card`, `Assist::finish_operation`, `Assist::revoke_allowed`, `CARDS_MAX` |
| `operate/link.rs` | 통로가 모델에 오는 `Link`와 채널을 모는 배경 일 `drive`, 답을 쓰는 채널의 스레드 | `Link`, `Link::ready`, `drive`, `DELIVERIES` |
| `operate/link/tests.rs` | `operate/link.rs`의 단위 시험. 실제 채널과 시험이 맡은 파이프 손님으로 배경 일과 닫기 | 없음 |
| `operate/new_file.rs` | `import_test`가 제안하는 새 파일의 검토 행. 제안, 분석, 낡음, 수락 뒤 지움 | `Assist::propose_new_file`, `Assist::assess_new_file`, `Assist::new_file_stale`, `Assist::accepted_new_file` |
| `operate/tests.rs` | `operate`의 단위 시험. `fixtures/s10/control/`의 손 기준 열넷(`look.operate` 같은 것)과 카드 규칙 | 없음 |

**입구.**

- `Assist`는 gpui entity다. 조립이 `crates/hbstudio/src/assembly.rs`에서 `Assist::new`로 하나 만들어 대화 패널(`hbs_view_conversation`)과 검토 패널(`hbs_view_review`)에 준다.
- 스냅샷은 셋이다. `ConversationSnapshot`(`Assist::conversation`), `ReviewSnapshot`(`Assist::review`), `operate::OperateSnapshot`(`Assist::operations`).
- 사건은 둘이다. `AssistEvent`(`ConversationChanged`, `ReviewChanged`, `NewFileProposed`)와 `operate::OperateEvent`(`Check`, `Perform`, `Ended`). `OperateEvent`는 조립의 `crates/hbstudio/src/assembly_operate.rs`가 받는다.
- 대화 열기: 패널이 `Assist::ask_to_launch`로 확인 창을 띄우고 사람의 확인이 `Assist::accept_launch`다. 그다음 조립(`crates/hbstudio/src/assembly_assist.rs`)이 `Peer::start_with_control`로 피어를 만든다. 돌려받은 future는 배경 실행기에서 돌리고, `PeerEvents`의 사건을 모델(`Assist::observe_turn` 같은 것)에 넣고, `operate::Link`를 `Assist::attach_operations`에 준다.
- 검토: 조립이 회수한 사본으로 `ReviewedDocument::prepare`와 `ReviewSnapshot::prepare`를 배경에서 부르고 `Assist::publish_review`로 발행한다.
- AI 조작: 조립이 `Check`에 가용성을 보고 `Assist::card_available`이나 `Assist::finish_operation`으로 답한다. `Perform`은 사람의 길로 수행하고 결과를 `Assist::finish_operation`으로 준다. 사람의 창은 `Assist::card_waits`, `Assist::card_resumes`다. 카드의 [허용]과 [거두기]는 대화 패널이 `Assist::answer_card`, `Assist::revoke_allowed`로 부른다. 승인과 차례의 원문은 [hbs_control_mcp.md 4절](../../interfaces/hbs_control_mcp.md#4-승인과-설정-11), [5절](../../interfaces/hbs_control_mcp.md#5-차례-턴-취소-끝), 모델의 몫은 [AI 조작](../../interfaces/hbs_assist.md#ai-조작-계약-59-adr-0045)이다.

**주의.**

- 모델은 엔진, 장비, 실행에 닿지 않는다. `hbs_engine_client`, `hbs_station`, `hbs_runs`에 의존하지 않고, 승인과 턴만 판단한다. 수행은 조립이 한다. 앱에서 `hbs_control_mcp`를 쓰는 것은 이 크레이트뿐이다([설계 11장](../../design/11-modules.md) 규칙 8).
- 배경 일과 스레드:
  - 피어의 `serve`(`crates/hbs_assist/src/peer.rs`)는 대화 하나의 future다. 조립이 `background_spawn`으로 돌린다. 에이전트 프로세스는 `hbs_agent`가 `hbs_rpc::connect`(`OwnedTree`)로 띄운다. 지식·조작 서버는 `hbs_agent`가 `session/new`의 `mcp_servers`에 실행 줄(`acp::StdioMcpServer`)을 적고 에이전트가 띄운다. 명령 줄은 8, 사건 줄은 16의 `mpsc`다.
  - 조작 통로: `Assist::attach_operations`가 링크를 기다리고, 채널을 받으면 `crates/hbs_assist/src/operate/link.rs`의 `drive`를 배경 실행기에서 돌린다. 답을 쓰는 것은 그 일이 만드는 OS 스레드 하나(`hbs_assist operation channel`)다. `Channel::reply`는 서버가 읽을 때까지 막힐 수 있어서 전경에서도 실행기의 스레드에서도 부르지 않는다. 사건은 `DELIVERIES`(16) 한도의 줄로 전경에 온다.
  - 닫기는 서버를 기다리지 않는다. 쓰이지 않은 답이 있으면 채널의 `Closer`로 닫고, 마지막 답은 `Channel::reply_without_waiting`으로 파이프가 곧바로 받을 때만 간다([hbs_control_mcp.md 10절](../../interfaces/hbs_control_mcp.md#10-골격과-크레이트)).
  - 검토 준비와 `ReviewSnapshot::copy_of`, `ReviewSnapshot::changes`는 문서 크기에 비례한다. 부르는 쪽이 그리기 밖, 배경에서 부른다.
- 상한: 기록 행 `MAX_ROWS`(256)와 `MAX_BYTES`(2 MiB), 카드 `CARDS_MAX`(`MAX_ROWS`와 같음. 끝나지 않은 카드는 빠지지 않는다), 닫은 대화 `CLOSED_CONVERSATIONS_KEPT`(8), 열지 않은 첨부 `ATTACHMENT_LIMITS`(`hbs_files`의 `TEXT_INPUT_BYTES_MAX`, `TEXT_INPUT_LINE_MAX`).
- 표의 규칙: `LaunchTicket`은 그 확인 창 하나의 것이고, 열기와 턴(`Turn`)은 주인만 끝낸다. 끝나지 않은 카드는 늘 하나까지다.
- 에이전트는 작업공간 밖의 사본만 고친다. 첨부 셋(벤치, 프로필, step)은 가린 사본이다. 이 모델은 원본 문서에 쓰지 않고, 새 파일 제안도 파일을 쓰지 않는다(수락의 쓰기는 조립).
- `OperateSnapshot`의 공개 필드 다섯이 전부다. 뷰의 시험이 스냅샷을 구조체 식으로 지으므로 필드를 더하면 그 시험이 깨진다.
- gate: `tools/policy/layers.json`의 `deps`는 `@pure_data`, `hbs_wire`, `hbs_files`, `hbs_agent`, `hbs_control_mcp`다. `reach` 규칙에 따라 이 크레이트를 쓰는 `hbs_view_conversation`, `hbs_view_review`는 `hbs_runs`, `hbs_station`, `hbs_engine_client`에 닿지 않는다.

**시험.**

- `crates/hbs_assist/tests/operate.rs`(통합 시험 하나): 실제 `hbs_control_mcp::host::Channel`과 시험이 맡은 파이프 손님으로 본다. 인사와 그 거부 셋, 조회 하나, `busy`, 서버가 읽지 않는 긴 답과 그 뒤의 닫기. 손 기준은 `fixtures/s10/control/`의 `.operate` 파일이다. 막히는 파이프 읽기를 쓰는 네 시험(`a_look_operation_goes_from_the_pipe_to_its_card_and_back`, `a_refused_first_message_ends_the_models_channel`, `a_second_request_while_one_waits_is_busy_on_the_pipe`, `a_long_answer_the_server_does_not_read_ends_with_the_close`)은 `hbs_testkit::supervise` 아래(사례 60 s)에서 사건을 기다린다(꾸러미 FU3-UI, main `0a89496`). 모델의 상태를 기다리는 `condition`은 gpui 시험 스케줄러의 멈춤 한도(15 s)에 묶인다.
- `crates/hbs_assist/src/`의 단위 시험: `operate/tests.rs`(손 기준 열넷의 카드 상태·승인·답, 턴과 통로와 대화의 끝, 새 파일 행), `operate/link/tests.rs`(배경 일과 채널의 스레드, 닫기, 실행기가 버린 일의 닫기, 채널 스레드의 패닉이 `Ended(Io(패닉의 글))`인 끝), `proposal/tests.rs`(`fixtures/s6/review/`), `step_attachment/tests.rs`. 그리고 `lib.rs`, `session.rs`(`fixtures/s6/acp/`의 손 요청), `display.rs`, `peer.rs`, `bench_attachment.rs`, `profile_attachment.rs`, `operate/new_file.rs` 안의 시험 모듈.
- 시험은 다른 크레이트의 실행 파일을 띄우지 않는다. 띄우는 것은 감독기다: `operate/link/tests.rs`의 `answers_taken_are_written_without_the_tasks_next_turn`은 시험 스레드를 막는 읽기를 쓰므로 `hbs_testkit::supervise`의 한도 있는 감독기(사례 60 s, 거두기 10 s) 안에서 돌고, 감독기가 같은 시험 실행 파일을 그 시험 하나의 작업자로 띄운다(꾸러미 FU-GA, main `2dbda47`). `tests/operate.rs`의 네 시험도 같다(위). 파이프는 `host::Channel`이 만든 로컬 이름 있는 파이프뿐이다.
- 명령: `.\tools\cargo.ps1 test -p hbs_assist --all-features`(이 크레이트에 `fixtures` 기능은 없다). 함께 돌릴 하류: `hbs_view_conversation`, `hbs_view_review`, `hbstudio`. 조립의 몫은 `crates/hbstudio/tests/aic_a/`, `crates/hbstudio/tests/aic_stale/`, `crates/hbstudio/tests/fx_ai/`, `crates/hbstudio/tests/fx_ai2/`가 본다.

## hbs_ui

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_ui` | UI | 없음(견본 예제 `gallery`) | [hbs_ui.md](../../interfaces/hbs_ui.md) | 위젯 키트와 테마. 추가: 문서 편집기 위젯(`editor::DocumentEditor`), picker(`Picker`), 표(`Table`), 트리(`Tree`), 토글(`Toggle`), 모달(`Modal`), 메뉴(`Menu`), 콤보 상자(`ComboBox`), 띠 그래프(`debug_display::StripChart`) | 파일 62개, 37766줄 |

**의존.** 쓰는 것: 외부 `gpui` 하나. 다른 `hbs_*`는 모른다. 시험만: 외부 `gpui_platform`(그리고 `gpui`의 `test-support` 기능). 쓰는 쪽: `hbs_shell`([#hbs_shell](#hbs_shell)), `hbs_view_bench`, `hbs_view_command`, `hbs_view_conversation`, `hbs_view_diagram`, `hbs_view_dut`, `hbs_view_explorer`, `hbs_view_monitor`, `hbs_view_packs`, `hbs_view_problems`, `hbs_view_results`, `hbs_view_review`, `hbs_view_run`, `hbs_view_settings`, `hbs_view_source`, `hbs_view_steps`, `hbs_view_welcome`, `hbstudio`([#hbstudio](#hbstudio)).

그 밖의 자료: `assets/lucide/`(Lucide 0.577.0 SVG 48개와 `LICENSE`), `assets/fonts/`(실은 글꼴 셋 `IBMPlexSansKR-Regular.ttf`, `IBMPlexSansKR-SemiBold.ttf`, `D2Coding.ttf`와 그 라이선스 `OFL-IBM.txt`, `OFL-D2Coding.txt`), `assets/LICENSE-ONE-MIT`(색 값의 출처), `assets/LICENSE-GPUI-APACHE`, 출처와 고지의 목록 `NOTICE.md`(그 아이콘 수는 `tests/surface/kit.rs`의 `every_icon_draws_its_own_bundled_file_and_the_notice_counts_them`이 본다: 아이콘마다 그리는 바이트가 그 이름의 묶인 파일이고 묶인 폴더에 남는 파일이 없다. 앞 이름은 `the_kit_notice_counts_the_icons_and_names_the_bundled_faces`, 꾸러미 FU3-KIT. 검토 BB3-UI의 F12로 꾸러미 BB3-FIX-UI가 바꿨다), 견본 창 `examples/gallery/`(쪽 `기본`과 부품마다 한 쪽. 키트의 `Toggle` 쪽 `toggle.rs`는 꾸러미 FU-GA가 더했다, main `2dbda47`). `NOTICE.md`와 그 라이선스 파일들은 앱 실행 폴더의 `notices\`에 트리의 경로 그대로 실린다(꾸러미 FU3-TOOL, [runtime.md](../runtime.md#63-소스-빌드에서-실행-폴더로) 6.3절).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 모듈을 선언하고 공개 표면을 다시 내보낸다. `fixtures`는 기능 `fixtures`일 때만 컴파일된다 | `UiAppearance`, `Button`, `TextInput`, `TextArea`, `Toggle`, `Tooltip` |
| `appearance.rs` | 창마다의 모양 entity, render 한 번에 쓰는 값 묶음, 창의 언어, 두 언어 문구와 `ui_format!` 매크로 | `UiAppearance`, `UiStyle`, `UiLanguage`, `UiPhrase` |
| `theme.rs` | One Dark·One Light의 색 토큰 표(색 리터럴은 여기에만 있다), 모드를 테마로 풀기, 값이 없는 토큰. 시험이 `ux.md` 9절과 참고서 2.2의 표를 읽어 대조한다 | `ThemeMode`, `Theme`, `Token`, `OptionalToken` |
| `metrics.rs` | 검증한 두 글꼴 크기와 거기서만 짓는 rem 치수, 글꼴 이름 상수, 키트 라벨의 줄 상자(`LABEL_LINE_HEIGHT` 1.4 em, 쌓은 두 줄의 `STACKED_LABEL_LINE_HEIGHT` 1.25 em), 단계 보기의 행(`slot_row_height` 1.9 rem, `lane_row_height` 2.4 rem), 트리의 표지(`row_icon_size` 0.85 rem, 구역 머리의 (i) `section_info_size` 0.8 rem과 `section_info_gap`). 모서리 반경은 없다(토글 스위치의 두 반경은 `toggle.rs`의 비공개 상수다). 줄 상자와 단계 행은 꾸러미 FU3-KIT, 트리의 표지는 FU3-UI가 더했다 | `FontSize`, `UiMetrics`, `FONT_FAMILY`, `CODE_FONT_FAMILY`, `LABEL_LINE_HEIGHT`, `STACKED_LABEL_LINE_HEIGHT` |
| `fonts.rs` | 키트의 `assets/fonts/`에 있는 TTF 셋을 `include_bytes!`로 싣고 gpui에 등록한다. 등록이 실패하면 네이티브 글 시스템의 진단을 돌려준다 | `install_fonts`, `FontInstallError` |
| `surface.rs` | 단추의 네 종류와 네 입체감, 떠 있는 면, 패널 탭과 안쪽, 구역과 이름·값 행, 코드 상자 같은 공용 면(ADR 0053). `UiStyle::section_line`은 키 칸 없이 줄을 가로지르는 구역 행이다(`section_row`의 틀. 결과 보기의 시작한 쪽 줄, 검토 BB3-UI의 F9, 꾸러미 BB3-FIX-UI) | `ButtonDepth`, `ButtonKind`, `UiStyle::section_line` |
| `clipboard.rs` | 키트가 아는 클립보드의 글(검토 BB3-UI의 F11, 꾸러미 BB3-FIX-UI). 붙여넣기 가용성은 클립보드를 읽지 않고 이 앎을 묻는다(`holds_text`). 키트와 뷰의 쓰기(`write_text`)와 사람의 붙여넣기(`paste_text`)가 앎을 고치고, 앱의 창이 다시 활성이 되면 편집기가 `forget`을 불러 다음 물음에서 한 번 읽는다. 한계: 창이 활성인 채 활성이 되지 않은 프로그램이 쓴 클립보드는 다음 활성이나 붙여넣기까지 모른다. 단위 시험 `the_kit_reads_the_clipboard_once_until_it_forgets` | `install`, `holds_text`, `write_text`, `paste_text`, `forget` |
| `action_row.rs` | 폭 전체의 동작·이동 행. 열은 주인이 주고, 가용성은 누를 때 주인이 보아 잠시 쓸 수 없는 동작도 거절의 이유를 보인다 | `action_row` |
| `icons.rs` | Lucide SVG 48개를 `include_bytes!`로 싣고 토큰 색과 아이콘 크기로 그린다. 시험이 바이트 길이와 FNV-1a 지문을 고정한다 | `Icon`, `Icon::draw` |
| `button.rs` | 글 단추와 아이콘 단추(고름, 꺼짐, 이유 있는 쓸 수 없음), 아이콘과 공백 아닌 글이 필수인 상태 표 | `Button`, `StatusLabel`, `StatusTone`, `DERIVED_STYLES` |
| `toggle.rs` | 켜짐·꺼짐 두 상태의 토글. 상태는 손잡이의 자리와 채움으로도 보인다. 트리의 행이 같은 스위치(`switch`)를 그린다. 스위치의 바탕과 손잡이는 모서리가 조금 둥글고, 그 반경(0.25 rem, 0.125 rem)은 이 파일의 비공개 상수 `TRACK_RADIUS_REM`, `KNOB_RADIUS_REM`이다([ADR 0050](../../adr/0050-rounded-toggle-switch.md)) | `Toggle`, `toggle_selector` |
| `tooltip.rs` | 툴팁 뷰(한 글 또는 두 언어)와, 끝을 줄여 그리고 전문을 툴팁에 두는 이름. `TruncatedLabel::stacked`는 두 줄을 쌓을 때의 1.25 em 줄 상자다(단계 보기의 역할 이름과 장치 낱말, 꾸러미 FU3-KIT). `TruncatedLabel::code_label`은 코드 글꼴을 라벨 크기(견본의 `--lbl`, 본문 크기)로 그린다. `code`는 내용 글꼴 크기다. 단계 보기 Timeline의 역할 이름이 쓴다(꾸러미 FU3-FIX-B, main `3495a78a`, 판정 J80의 2) | `Tooltip`, `TruncatedLabel`, `TruncatedLabel::stacked`, `TruncatedLabel::code_label` |
| `label_text.rs` | 한 줄을 재어 끝을 줄이는 요소. 한글 음절과 결합 부호를 쪼개지 않는다. 줄 상자는 `metrics::LABEL_LINE_HEIGHT`(1.4 em)이고 라벨은 그 상자로 가리므로, 글리프의 먹(위의 É, 아래의 g)이 상자 안에 든다(꾸러미 FU3-KIT, main `06c6379`. 앞에는 1 em이라 글자 아래가 잘렸다). 시험 `a_truncated_label_keeps_the_ink_of_its_glyphs_inside_its_box`가 실은 글꼴로 UI 14·18·12에서 먹을 잰다. 라벨의 크기와 글꼴은 역할 `LabelRole`이 정하고, `LabelRole::CodeLabel`은 코드 글꼴에 본문 크기다(`TruncatedLabel::code_label`, 꾸러미 FU3-FIX-B, main `3495a78a`). 크레이트 안에서만 쓴다 | `elided_text`, `LabelRole` |
| `text_frame.rs` | 그린 글의 디버그 선택자 `text:{text}`과, 프레임마다 칠한 글을 모으는 기록 | `painted_text`, `text_selector`, `TextFrame` |
| `focus.rs` | 창 내용의 Tab 순환과 포커스 테두리, 숨긴 하위 트리의 포커스 되돌리기, 부분 영역 안의 Tab 순환 | `focus_scope`, `focus_handle`, `restore_hidden_focus`, `FocusRegion` |
| `key_label.rs` | gpui의 키 글을 사람의 글로 바꾼다(`ctrl-shift-f5` → `Ctrl+Shift+F5`) | `key_label` |
| `count_words.rs` | 세는 영어 명사의 단수와 복수(`ux.md` 13.3) | `english_noun` |
| `path_window.rs` | 시스템 열기 창의 확인 단추 글(`ux.md` 13.2) | `PathChoice`, `open_one` |
| `source_check.rs` | 뷰와 셸이 자기 여백과 높이 값을 쓰지 않는지 보는 시험용 검사(꾸러미 UXR-VIS). 크레이트마다의 단위 시험이 부른다 | `check_crate`, `dimension_literals` |
| `input_buffer.rs` | 입력의 하나뿐인 핵: UTF-8 값, 앵커와 캐럿의 선택, 조합 덧씌움, 엄격한 UTF-16 변환. `TextInput`, `TextArea`, 편집기가 쓴다 | `InputError`, `InputBuffer`(크레이트 안) |
| `input_focus.rs` | 창마다 조합 중인 입력의 등록과, 조합이 끝난 뒤에 하는 포커스 넘김. 크레이트 안에서만 쓴다 | `register_input`, `after_composition` |
| `input_keymap.rs` | 입력 보호 키와 앱 키 바꾸기(계약 변경 KEY-C): `replace_key_bindings`가 모든 묶음을 지우고 부품의 보호(입력의 편집 키와 편집기 묶음마다의 `NoAction`), 앱 묶음, 조합 보호(앱 묶음의 키와 접두부의 `NoAction`)를 이 차례로 한 번에 등록한다. 거절하면 아무것도 바꾸지 않는다. `install_text_input_keymap`은 편집기의 기본 묶음을 더해 등록한다(KEY-G3) | `replace_key_bindings`, `KeymapReplaceError`, `install_text_input_keymap`(시험과 갤러리), `TEXT_INPUT_CONTEXT`, `TEXT_AREA_CONTEXT` |
| `text_input.rs` | 한 줄 입력 entity: IME 조합, 선택, 클립보드, 스크롤, 사건. 키트 안의 부품이 요소의 키 문맥에 이름을 더한다(찾기 막대의 칸, KEY-G3) | `TextInput`, `TextInputEvent`, `InputTextStyle`, `InputFrame` |
| `text_input_tests.rs` | `text_input.rs`의 창 없는 시험(`#[path]`로 붙인 `tests` 모듈) | |
| `text_area.rs` | 대화 초안용 여러 줄 입력. 4~12줄 높이, 64 KiB까지, 감기와 세로 스크롤 | `TextArea`, `TextAreaEvent`, `TEXT_AREA_MAX_BYTES` |
| `text_area_layout.rs` | `TextArea`의 줄 감기와 모양 캐시. 지금 있는 논리 줄만 남긴다. 크레이트 안에서만 쓴다 | `Layout`, `VisualRow` |
| `text_area_tests.rs` | `text_area.rs`의 창 없는 시험 | |
| `combobox.rs` | `TextInput`과 주인이 준 후보 목록. 포커스는 늘 입력에 있다. 후보를 검사하고 늦은 후보를 버린다 | `ComboBox`, `ComboBoxCandidate`, `ComboBoxEvent`, `COMBOBOX_SEARCHING` |
| `combobox_tests.rs` | `combobox.rs`의 창 없는 시험 | |
| `list.rs` | 고정 높이 가상 목록. 선택 하나, 고를 수 있는 스크롤 막대, 주인이 준 행 글의 Ctrl+C. `with_lane_rows`는 행 높이를 `UiMetrics::lane_row_height`(2.4 rem)로 둔다(단계 보기의 Timeline 역할, 꾸러미 FU3-KIT) | `VirtualList`, `VirtualList::with_lane_rows`, `ListSelection`, `ListIndexError`, `ListFrame` |
| `menu.rs` | 단추와 떠 있는 가상 목록(8행이 보인다). 꺼진 항목은 이유와 함께 보이고, 닫으면 포커스가 단추로 돌아온다. 행의 폭은 비공개 `MenuWidths`가 그 행의 낱말(이름, 오른쪽 칸의 이유나 키, 화살표)로 기억한다: 같은 언어와 크기에서는 낱말이 바뀐 행만 다시 재고, 언어나 크기가 바뀌면 모두 잰다. 기억은 지금 항목의 행만 둔다(검토 BB3-UI의 F5, 꾸러미 BB3-FIX-UI. 시험 `a_refresh_shapes_only_the_rows_whose_words_changed`) | `Menu`, `MenuEntry`, `MenuSelected`, `MENU_EMPTY` |
| `modal.rs` | 답이 셋까지인 상자와 그 밑을 가리는 겹침 층. 내용은 미리 검사한 값이다 | `Modal`, `ModalSpec`, `ModalChosen`, `overlay_layer` |
| `modal/frame.rs` | 대화 상자들이 함께 쓰는 틀(머리, 상태 줄, 아래의 왼쪽·오른쪽 단추 자리). 칸의 상태, 단추의 가용성, 취소는 부르는 쪽의 것이다 | `DialogFrame` |
| `picker.rs` | 검색 칸 아래의 가상 목록(12행). 거르기와 줄 세우기는 주인이 하고, 키트는 제목 맞추기를 준다 | `Picker`, `PickerItem`, `PickerEvent`, `PICKER_KEYMAP`, `match_label` |
| `scrollbar.rs` | 일반 영역·고정 높이 목록의 `ScrollHandle` 또는 구역 트리의 `ListState`를 공유하는 스크롤 막대. 배치 공간과 포커스가 없다. 넘치는 영역은 넘친 방향에 이 막대를 보인다(`ux.md` 4절, J57). 검토 BB3-UI의 F1로 꾸러미 BB3-FIX-UI가 고르기 목록(`Picker::scrollbar_frame`), 콤보 상자(`ComboBox::scrollbar_frame`), 편집기 메뉴(`DocumentEditor::menu_scrollbar_frame`)에도 막대를 켰다. 시험 `tests/picker/mod.rs`의 `a_list_longer_than_its_rows_shows_the_kit_bar`, `combobox_tests.rs`의 `more_candidates_than_the_rows_show_the_kit_bar`, `tests/completion/mod.rs`의 `a_menu_longer_than_its_rows_shows_the_kit_bar` | `Scrollbar`, `ScrollAxis`, `ScrollSource`, `ScrollbarFrame` |
| `scrollbar_tests.rs` | `scrollbar.rs`의 창 없는 시험. 기대 치수는 결정에서 따로 계산한다 | |
| `split.rs` | 두 영역 사이의 포커스 가능한 분할 막대와 검사한 rem 크기. 크기를 적용하는 것은 부모다 | `Splitter`, `SplitExtent`, `SplitChanged`, `SplitAxis` |
| `table.rs` | 머리 행이 고정된 가상 표. 보이는 행마다 칸 콜백과 기본 바탕 토큰을 조회한다. 행 전체의 선택·hover는 키트가 그린다 | `Table`, `Table::with_row_background`, `TableColumns`, `ColumnWidth`, `TableEvent` |
| `tabs.rs` | 넘기는 탭 막대. 보이는 쪽만 만들고, 저장 안 됨 점과 닫기 표시, 선택의 원인을 낸다. 탭을 지우는 것은 호스트다 | `TabBar`, `TabItem`, `TabSelected`, `TabCloseRequested`, `TAB_DIRTY_TOOLTIP` |
| `tree.rs` | 주인의 `TreeSource`에 그리는 행만 묻는 가상 트리. 구역이 있으면 첫 머리는 1.85rem이며 뒤따르는 머리 위에는 기본 6 DIP의 간격이 있다. 일반 행의 높이는 원천이 트리 하나에 하나로 답한다(`TreeSource::row_height`의 `TreeRowHeight`: `Tree` 1.6 rem, 단계 보기의 Rows는 `Slot` 1.9 rem, 꾸러미 FU3-KIT). 펼침표(흐린 색)와 행 아이콘은 0.85 rem으로 1 rem 칸 가운데에 그린다. 펼칠 행이 없는 평평한 목록은 `TreeSource::reserve_chevron_space`로 펼침 칸을 두지 않는다(결과 이력, 꾸러미 FU3-UI). 행 검사, 펼침 요청, 여러 행 표시, 행의 토글, 스크롤 막대, Ctrl+C | `Tree`, `TreeSource`, `TreeRow`, `TreeRowHeight`, `TreeEvent`, `row_text` |
| `tree/handoff_tests.rs` | `tree.rs`의 창 없는 시험 모듈(`#[cfg(test)] mod handoff_tests`): 코드 행의 설명·증거·위치가 제 글꼴과 색으로 칠해지는지, 남겨 둔 아이콘 칸이 아이콘을 지어내거나 트리를 훑지 않고 구역 이름을 맞추는지 | |
| `lane.rs` | 구간 여럿을 한 가로축에 놓는 축(비례 또는 로그)과 트랙·길이 칩 그리기. `LeadHatch`는 실제 축 원점 앞과 시간 창 앞에 각각 대각선 빗금을 그린다. 자리는 주인이 미리 계산한다 | `Axis`, `LaneShape`, `LaneStart`, `LeadHatch`, `lane_track`, `length_chip`, `TRACK` |
| `lane/tests.rs` | 축 규칙의 손 값, 그린 부분의 자리, 축척 이름의 시험 | |
| `debug_display.rs` | 편집기 여백 표시의 모양과 토큰, 끊김 있는 띠 그래프, 수동 조작 결과의 낱말 | `GutterMark`, `StripSeries`, `StripChart`, `STRIP_SAMPLES_MAX`, `manual_outcome_in` |
| `tests.rs` | 단추, 포커스 순환, 툴팁, 말줄임, 상태 표의 크레이트 안 시험 | |
| `editor/mod.rs` | 문서 편집기 entity와 값 타입, 두 키 표, 찾기 막대의 문구, 공개 메서드. 글을 갖지 않고 주인에게 편집을 청한다 | `DocumentEditor`, `EditorSource`, `EditorHost`, `EditorAction`, `EDITOR_KEYMAP`, `FIND_BAR_KEYMAP`, `EditorEvent` |
| `editor/text.rs` | `EditorSource`를 줄, 캐럿 자리, 글자, 낱말로 읽는다. 글 전체를 훑지 않는다 | `row_of`, `word_at` |
| `editor/rules.rs` | 편집 규칙(계약 46.7)을 바이트 편집으로 바꾸는 순수 함수: 붙여넣기, 지우기, 들여쓰기, 주석, 줄 옮기기 | `Plan`, `toggle_comment`, `move_lines` |
| `editor/layout.rs` | 한 행의 표시 글: 탭 멈춤, 제어 문자 그림, 행 오프셋과 x의 대응 | `RowLayout` |
| `editor/guides.rs` | 들여쓰기 안내선과 캐럿 블록의 선(`ux.md` 4.6, 꾸러미 UXR-NAV) | `GUIDE_SCAN_ROWS`, `active_block` |
| `editor/element.rs` | 찾기 막대, 여백, 보이는 행을 그린다. 모양 잡기와 프레임 기록은 prepaint에서 한다 | `render`, `View` |
| `editor/input.rs` | 편집기의 IME 입력 처리기. 범위는 캐럿 행 기준의 UTF-16이고 키트의 `InputBuffer`를 지난다 | `DocumentEditor`의 `EntityInputHandler` |
| `editor/decorations.rs` | 주인의 토큰 구간과 진단 표시를 검사하고 행마다 조각으로 나눈다. 순수해서 주인이 백그라운드에서 만든다 | `Decorations`, `TokenSpan`, `Mark`, `DECORATION_SPANS_MAX` |
| `editor/held.rs` | 들고 있는 장식과 그 뒤의 편집(`Shift`)을 기억해, 칠할 행의 구간만 옮긴다 | `Held`, `Shift` |
| `editor/completion.rs` | 캐럿 자리의 완성·빠른 수정 메뉴의 값과 키 표, 메뉴 없이 도는 언어 동작 키 넷 | `EditorMenu`, `MenuItem`, `COMPLETION_KEYMAP`, `LANGUAGE_KEYMAP`, `MENU_ITEMS_MAX` |
| `editor/menu_view.rs` | 그 메뉴를 창 위의 층에 그린다(8행, 옆의 도움말 상자) | `menu` |
| `editor/context_menu.rs` | 글의 문맥 메뉴: 여는 키와 클립보드 항목 넷(그 키 글자는 조립이 준 등록된 키) | `CONTEXT_MENU_KEYMAP`, `ContextItem`, `DocumentEditor::show_context_menu` |
| `editor/key_actions.rs` | 편집기 동작의 id·문맥·제목(`hbs_keymap.md` 12.1)과 기본 묶음 행, 편집기 동작의 gpui 동작 하나와 그 묶음 짓기(KEY-G3), 찾기 칸의 키 문맥, 조립이 주는 보이는 키 | `EDITOR_ACTIONS`, `RunEditorAction`, `editor_default_rows`, `editor_key_binding`, `editor_default_bindings`, `set_shown_editor_keys` |
| `editor/strip.rs` | 글 아래의 띠: 캐럿 아래 표시의 상태 표와 메시지 줄 | `strip` |
| `fixtures/` | 기능 `fixtures`의 손으로 만든 시험 값. `mod.rs`(`Evidence`), `cases.rs`(`editor_cases`, `utf16_reject_cases`), `completion.rs`(완성 키 표와 계약 28 문구의 사본), `keys.rs`(편집기·찾기 막대 키 표와 편집기 문구의 사본), `picker.rs`(고르기 키 표, 맞추기 사례), `rows.rs`(행, 열, 모달, 탭 값, `RowSource`, `expected_kit_strings`), `text.rs`(`PlainText`, `RecordingHost`) | `editor_cases`, `RowSource`, `RecordingHost` |

**입구.**

- `UiAppearance`와 `UiAppearance::snapshot`이 주는 `UiStyle`: 모든 부품과 뷰가 render에서 한 번 읽는다. 앱에서는 `hbstudio`가 창마다 하나 만든다(아래 「창마다의 모양」).
- 뷰가 가장 많이 쓰는 부품: `Button`, `StatusLabel`, `TextInput`, `VirtualList`, `Tree`와 `TreeSource`(아래 「키트의 부품」).
- `editor::DocumentEditor`와 `EditorSource`, `EditorHost`: `hbs_view_source`만 쓴다([계약 46](../../interfaces/hbs_ui.md#계약-46-추가-문서-편집기와-키트-부품), [계약 28](../../interfaces/hbs_ui.md#계약-28-추가-키트-몫-장식-완성-메뉴-진단-동작)).
- `TabBar`, `Splitter`, `Menu`, `Picker`, `Modal`과 `overlay_layer`, `FocusRegion`: 셸의 틀이 쓴다.
- `replace_key_bindings`: `hbstudio`의 적용 함수(`crates/hbstudio/src/assembly_keys.rs`)만 부른다. 넘기는 키는 유효 표의 `passes_composition` 동작의 키 하나짜리 묶음이다.
- `editor::editor_key_binding`, `editor::set_shown_editor_keys`: `hbstudio`의 적용 함수가 편집기 동작의 묶음을 짓고, 등록한 표의 보이는 키를 준다(KEY-G3).
- `UiLanguage::label`과 `ui_format!`: 모든 뷰의 화면 문구(아래 「화면 문구」).

**주의.**

- gate: `tools/policy/layers.json`에서 `hbs_ui`는 레이어 `ui`(gpui 전부)이고 `deps`가 `[]`다. `api`에서는 모든 크레이트에 걸리는 `spawn`, `ffi`, `device`, `no-window-control`, `end-recorded-cli-only`가 걸린다. `integrationTests`의 `max`가 1이라 `tests/hbs_ui.rs` 하나가 폴더를 모듈로 묶는다.
- 상한 상수(넘으면 오류이고 깎지 않는다): `TEXT_AREA_MAX_BYTES` = 64 KiB(`InputError::TooLarge`), `MODAL_CHOICES_MAX` = 3, `MENU_ITEMS_MAX` = 200, `FIND_MATCHES_MAX` = 10 000, `DECORATION_SPANS_MAX` = 2^20, `STRIP_SAMPLES_MAX` = 4096, `EDITOR_INDENT_MAX` = 8. `DECORATION_PENDING_EDITS_MAX` = 256은 기억하는 편집의 수이고, 넘으면 주인이 다시 줄 때까지 장식을 버린다. 보이는 크기의 상수: `TEXT_AREA_MIN_LINES` = 4, `TEXT_AREA_MAX_LINES` = 12, `PICKER_MAX_ROWS` = 12, `MARK_MESSAGE_LINES_MAX` = 4, 메뉴 8행(`menu.rs`의 `VISIBLE_MENU_ROWS`).
- 색 리터럴은 `theme.rs`에만 있다. 모서리는 토글의 스위치 말고 모두 각지다: `UiMetrics`에 반경이 없고, 둥근 모서리를 그리는 곳은 `toggle.rs`의 `switch`(바탕과 손잡이, [ADR 0050](../../adr/0050-rounded-toggle-switch.md), [계약의 그 절](../../interfaces/hbs_ui.md#꾸러미-tgl-soft-조금-둥근-토글-스위치))와 `tabs.rs`의 `dirty_dot`뿐이다([ADR 0046](../../adr/0046-square-corners.md), [계약의 그 절](../../interfaces/hbs_ui.md#꾸러미-ui-corner-각진-모서리)). `tests/corners/mod.rs`, `tests/toggle/mod.rs`, `tests/tree/switches.rs`와 `crates/hbstudio/tests/ui_corner/mod.rs`가 본다.
- 스레드: 키트는 스레드를 띄우지 않는다. 백그라운드 일은 `label_text.rs`가 글리프 칠하기 실패를 적는 것 하나다. `Decorations::new`와 `lane`의 `Axis`는 주인이 백그라운드에서 만들어 스냅샷에 둔다.
- 시험이 `docs/spec/ux.md`와 `docs/spec/zed-reference.md`를 `include_str!`로 읽는다(`theme.rs`의 시험, `tests/fixture/`, `tests/support/tests.rs`). 그 문서의 토큰 표나 키 표를 고치면 이 크레이트의 시험이 깨진다.
- 키트는 `hbs_schema`를 모른다. 키트의 낱말 가운데 `ux.md` 3절의 고정 어휘(`낡음`, `저장 안 됨`, `쓸 수 없음(이유)`의 틀)가 선언된 짝과 같은지는 `crates/hbstudio/tests/lang/commands.rs`가 본다.
- `src/fixtures/`는 `tests/`와 그 폴더만 부른다(`tools/README.md`의 "Fixture paths"). 제품 코드, 크레이트 안 시험, 견본은 부르지 않는다.

**시험.**

- 크레이트 안: `tests.rs`, `combobox_tests.rs`, `scrollbar_tests.rs`, `text_area_tests.rs`, `text_input_tests.rs`, `lane/tests.rs`, `tree/handoff_tests.rs`, 여러 파일의 `#[cfg(test)]` 모듈(`theme.rs`, `icons.rs`, `input_buffer.rs`, `key_label.rs`, `list.rs`, `menu.rs`, `split.rs`, `tabs.rs` 같은 것). 꾸러미 FU3의 치수 시험: `tree.rs`의 `row_glyphs_are_the_mocks_size_in_their_slot`, `the_section_mark_stands_apart_from_its_heading`, `a_flat_list_without_chevron_slots_starts_its_labels_at_the_padding`, `ordinary_rows_are_the_height_their_source_declares`, `label_text.rs`의 `a_truncated_label_keeps_the_ink_of_its_glyphs_inside_its_box`(실은 글꼴로 먹을 잰다).
- `tests/hbs_ui.rs`가 하나뿐인 통합 시험 실행 파일이다. 기능 `fixtures` 없이는 `compile_error!`다. 폴더마다 모듈이다.
  - `support/`: 공개 API만 쓰는 창 없는 harness(`Harness`)와 그 자체 시험.
  - `surface/`: 계약이 넘긴 기능마다 한 시험(`editor.rs`, `kit.rs`, `contract28.rs`).
  - `fixture/`: fixture의 성질 하나마다 한 시험, 키 표와 고정 문구의 사본·근거 시험(`editor.rs`, `kit.rs`, `contract28.rs`).
  - `editor/`: `cases.rs`(`editor_cases` 재생), `frame.rs`(프레임 기록), `keys.rs`(키 표), `ime.rs`(입력 핵과 조합), `find.rs`(찾기 답).
  - 부품마다: `picker/`, `table/`, `tree/`(`switches.rs`, `fx_res.rs`, `fx_ui1b.rs` 포함), `modal/`, `tabs/`, `toggle/`.
  - 계약 28: `decorations/`, `completion/`. 각진 모서리와 토글 스위치의 예외: `corners/`(스위치를 가려내는 판정 `Switch`는 `toggle/`에 있다).
- fixture: `src/fixtures/`. 견본 `examples/gallery/`도 시험 때 빌드된다(`Cargo.toml`의 `[[example]]`).
- 명령: `.\tools\cargo.ps1 test -p hbs_ui --all-features`. 함께 돌릴 하류: `hbs_shell`, 고친 부품을 쓰는 뷰(아래 표의 "쓰는 곳"), `hbstudio`(`crates/hbstudio/tests/ui_corner/`, `crates/hbstudio/tests/lang/`, `crates/hbstudio/tests/surface/`).

### 키트의 부품

`surface.rs`가 네 종류의 단추와 네 가지 입체감, 떠 있는 면, 구역과 이름·값 행을 그린다. `appearance.rs`의 창별 모양이 바뀌면 같은 부품을 쓰는 메뉴·단추·설정 창이 다시 그려진다. `metrics.rs`는 제목·본문·보조 글과 트리 행의 높이를 정한다.

쓰는 곳의 뷰 크레이트는 `hbs_view_` 접두어를 뺀 이름(source, steps)으로 쓴다. 쓰는 곳은 `crates/hbs_shell/src`, `crates/hbs_view_*/src`, `crates/hbstudio/src`의 제품 코드다(크레이트 안 시험만 쓰는 것은 따로 적는다).

| 부품 | 파일 | 하는 일(한 줄) | 쓰는 곳 |
|---|---|---|---|
| `Button` | `button.rs` | 글·아이콘 단추. 고름, 꺼짐(`disabled`), 누르기는 받되 이유를 보이는 `Button::unavailable` | bench, command, conversation, dut, monitor, packs, problems, results, review, run, settings, steps, welcome, hbs_shell |
| `StatusLabel`(`StatusTone`) | `button.rs` | 아이콘과 글을 함께 받는 상태 표. 비어 있는 글은 거부한다 | bench, command, diagram, monitor, problems, results, run, settings, source, steps, hbs_shell, hbstudio |
| `DERIVED_STYLES` | `button.rs` | 파생 보기의 찾는 중·현재·낡음·쓸 수 없음의 아이콘과 톤 | command, diagram, problems, review, steps |
| `Toggle` | `toggle.rs` | 켜짐·꺼짐 스위치와 이름. 상태는 주인의 것이고 콜백은 청한 상태를 받는다 | bench, settings, 견본 `examples/gallery/toggle.rs` |
| `Tooltip` | `tooltip.rs` | 툴팁 뷰. `Tooltip::localized`는 두 언어이고 열린 채 언어를 따른다 | settings, hbstudio(키트 안에서는 `Button`, `Toggle`, `TruncatedLabel`, `TabBar`가 만든다) |
| `TruncatedLabel` | `tooltip.rs` | 폭에 맞춰 끝을 줄인 이름과 전문 툴팁 | settings, steps, hbs_shell |
| `focus_scope` | `focus.rs` | 창 내용을 한 번 감싸 Tab 순환과 포커스 테두리를 준다 | command, conversation, diagram, problems, results, review, run, settings, steps, welcome, hbs_shell |
| `focus_handle` | `focus.rs` | Tab 순번이 있는 포커스 handle | bench, command, conversation, dut, monitor, packs, problems, results, review, run, settings, steps, welcome, hbs_shell, hbstudio |
| `restore_hidden_focus` | `focus.rs` | 숨기는 하위 트리에 포커스가 있을 때만 돌아갈 곳으로 옮긴다 | hbs_shell |
| `FocusRegion` | `focus.rs` | 부분 영역 안의 Tab 순환. 자식의 handle을 부모가 몰라도 된다 | run, hbs_shell |
| `painted_text`, `text_selector` | `text_frame.rs` | 그린 글에 `text:{text}` 디버그 선택자를 단다 | painted_text: bench, conversation, diagram, dut, monitor, packs, problems, review, run, source, steps, hbs_shell. text_selector: conversation(시험만: packs, review) |
| `TextFrame` | `text_frame.rs` | 칠할 면적이 있는 글을 프레임마다 모은다 | conversation, review |
| `TextInput` | `text_input.rs` | 한 줄 입력. IME 조합, UTF-16 범위, 선택, 클립보드, 사건 | bench, command, dut, explorer, monitor, packs, settings |
| `TextArea` | `text_area.rs` | 대화 초안의 여러 줄 입력(4~12줄, 64 KiB) | conversation |
| `ComboBox` | `combobox.rs` | 입력과 주인이 준 후보 목록. 포커스는 입력에 남는다 | bench, dut, monitor, settings |
| `VirtualList` | `list.rs` | 고정 높이 가상 목록, 선택 하나, 스크롤 막대와 Ctrl+C는 주인이 켠다 | command, diagram, monitor, packs, review, run, settings, steps |
| `Menu`(`MenuEntry`) | `menu.rs` | 단추와 떠 있는 가상 목록. 꺼진 항목은 이유와 함께 보인다 | bench, hbs_shell |
| `Picker` | `picker.rs` | 검색 칸 아래의 가상 목록. 주인이 거르고 줄 세운 항목을 보인다 | command, conversation, hbs_shell |
| `match_label` | `picker.rs` | 키트의 제목 맞추기(맞은 바이트 범위와 순위) | command, conversation, settings, hbs_shell |
| `Table`(`TableColumns`) | `table.rs` | 머리 행이 고정된 가상 표 | 없음(견본 `examples/gallery/table.rs`와 `tests/table/`만) |
| `Tree`(`TreeSource`, `TreeRow`) | `tree.rs` | 주인의 원천에서 그리는 행만 묻는 가상 트리. 펼침 상태는 주인의 것이다 | bench, diagram, dut, explorer, problems, results, run, source, steps |
| `TabBar`(`TabItem`) | `tabs.rs` | 넘기는 탭 막대, 저장 안 됨 점과 닫기 표시, 선택의 원인 | hbs_shell |
| `Splitter` | `split.rs` | 두 영역 사이의 분할 막대. 키와 끌기로 rem 크기를 낸다 | hbs_shell |
| `Scrollbar` | `scrollbar.rs` | 스크롤 handle 위에 겹쳐 그리는 막대 | 없음(키트 안의 `VirtualList`, `Tree`, `TextArea`, `DocumentEditor`가 쓴다) |
| `Modal`, `overlay_layer` | `modal.rs` | 답이 셋까지인 상자와 그 밑을 가리는 겹침 층 | Modal: hbstudio, hbs_shell. overlay_layer: hbs_shell |
| `ModalSpec` | `modal.rs` | 상자의 검사한 내용(제목, 메시지, 자세한 글, 답, 처음 답, 취소 답) | bench, results, run, hbs_shell, hbstudio |
| `LeadHatch`, `lane_track`, `length_chip` | `lane.rs` | 주인이 계산한 자리에 실제 창을 기준으로 빗금과 구간 막대, 길이 칩을 그린다 | steps |
| `lane::Axis` | `lane.rs` | 길이를 트랙의 자리로 바꾸는 축(비례 또는 로그) | diagram, steps |
| `editor::DocumentEditor` | `editor/mod.rs` | 글을 갖지 않는 문서 편집기와 찾기·바꾸기 막대 | source(hbstudio는 키 표 `EDITOR_KEYMAP`, `LANGUAGE_KEYMAP`만) |
| `editor::Decorations` | `editor/decorations.rs` | 주인의 토큰 색 구간과 진단 표시 | source |
| `editor::EditorMenu` | `editor/completion.rs` | 캐럿 자리의 완성·빠른 수정·문맥 메뉴의 항목 | source |
| `debug_display::StripChart` | `debug_display.rs` | 값 없음에서 끊기는 띠 그래프 | monitor |
| `debug_display::GutterMark` | `debug_display.rs` | 여백 표시 일곱의 모양(`●`, `◈`, `?`, `…`, `×`, `○` 꺼 둠, `▶`)과 토큰 | run, source |
| `Icon` | `icons.rs` | Lucide SVG 48개를 토큰 색으로 그린다 | bench, command, conversation, diagram, explorer, monitor, packs, problems, results, run, settings, source, steps, hbs_shell, hbstudio |
| `key_label` | `key_label.rs` | 키 글을 사람의 글로 | hbs_shell |
| `replace_key_bindings` | `input_keymap.rs` | 앱 키를 통째로 바꾸고 보호를 다시 만든다. 넘기는 키는 조합 중에도 앱 묶음이 돈다 | hbstudio(`install_text_input_keymap`은 시험과 갤러리만) |

### 테마, 치수, 아이콘, 글꼴, 화면 문구

- **테마**(`theme.rs`). `ThemeMode`(`System`, `Light`, `Dark`)를 `Theme::resolve`가 창의 `WindowAppearance`와 함께 `Theme`로 푼다(`Theme::name`은 `One Light`, `One Dark`). 색은 `tokens!` 매크로의 한 표(토큰, 이름, Dark 값, Light 값)에만 있고 `Theme::color`가 `Token`의 색을 준다. `Token::ALL`은 111개다. 원본에 값이 없거나 null인 토큰은 `OptionalToken`이고 `Theme::optional_color`가 `None`을 준다. 다른 색으로 대신하지 않는다. 값은 [`ux.md` 9절](../../spec/ux.md#9-스타일-기준)의 표와 같아야 하고 `theme.rs`의 시험이 그 표와 참고서 2.2의 표를 읽어 대조한다. 어느 요소에 어느 토큰을 쓰는지는 [계약](../../interfaces/hbs_ui.md#토큰-목록과-요소-대응)에 있다.
- **치수**(`metrics.rs`). `FontSize`는 12~24의 정수만 받는다(`FontSize::new`는 그 밖을 `FontSizeError`로 거부하고 깎지 않는다). 상수 `FontSize::MIN` = 12, `FontSize::MAX` = 24, `FontSize::UI_DEFAULT` = 14, `FontSize::CONTENT_DEFAULT` = 15. `UiMetrics`는 두 `FontSize`에서만 치수를 짓는다: 1rem = UI 글꼴 px(`UiMetrics::rem_pixels`), 제목 1rem·본문 0.875rem·보조 0.78rem, 단추·탭·목록 행 높이 2rem, 트리 행 높이 1.6rem(올림), 단계 보기의 슬롯 행 1.9rem(`slot_row_height`)과 레인 행 2.4rem(`lane_row_height`), 아이콘 1rem(트리 행의 표지는 0.85rem, `row_icon_size`), 라벨의 줄 상자 1.4em(`LABEL_LINE_HEIGHT`, 쌓은 두 줄 1.25em), 간격 0.25rem, 여백 0.5rem, 분할 표적과 한 걸음 0.5rem, 탭 최대 폭 10rem, 메뉴 폭 16rem, 툴팁 최대 24rem, 선은 1 DIP 고정(`UiMetrics::line`). 반경은 없다. 부품 하나만의 치수는 그 파일 머리의 사적 상수다(`combobox.rs`의 `ROW_REM`, `scrollbar.rs`의 `THICKNESS_REM`, `modal.rs`의 `MODAL_WIDTH_REM` 같은 것). 표는 [계약 「치수와 글자」](../../interfaces/hbs_ui.md#치수와-글자).
- **창마다의 모양**(`appearance.rs`). `UiAppearance`는 창마다 하나인 entity다. 언어, 모드, `UiMetrics`, OS 밝기를 갖고 OS 밝기의 바뀜은 `observe_window_appearance`로 받는다(타이머 없음). `UiAppearance::set_mode`, `UiAppearance::set_language`, `UiAppearance::set_fonts`가 알리고 창을 다시 그린다. 열린 툴팁과 상태 있는 부품도 이 entity를 관찰한다. 그리는 쪽은 render에서 `UiAppearance::snapshot`으로 `UiStyle`(`language`, `theme`, `metrics`의 Copy 값) 하나를 읽는다. 앱에서는 `hbstudio`가 주 창(`WindowParts::appearance`, `crates/hbstudio/src/assembly_register.rs`)과 설정 창(`Assembly::open_settings_window`, `crates/hbstudio/src/assembly_window.rs`)에 `UiAppearance::new`로 하나씩 만들고, 설정이 바뀌면 `Assembly::settings_event`가 둘 다에 세 setter를 부른다.
- **아이콘**(`icons.rs`, `assets/lucide/`). `Icon`의 변형 하나가 `assets/lucide/`의 SVG 파일 하나다. `Icon::file_name`이 파일 이름을, `Icon::bytes`가 `include_bytes!`로 실은 원본 바이트를 주고, `Icon::draw`가 바이트를 고치지 않고 `Theme::color`와 `UiMetrics::icon_size`로 그린다. 아이콘을 더할 때 코드가 요구하는 것: SVG를 Lucide 0.577.0에서 바이트 그대로 `assets/lucide/`에 두고, `Icon`에 변형을, `Icon::ALL`(길이가 `[Self; 48]`로 타입에 박혔다)과 `Icon::file_name`, `Icon::bytes`의 match에 줄을 더한다(match가 빠짐없어야 컴파일된다). 시험 `all_lucide_bytes_match_the_pinned_upstream_release`에 바이트 길이와 FNV-1a 지문을 손으로 적는다(그 표의 길이가 `Icon::ALL`과 같아야 한다). SHA-256과 출처 URL은 `NOTICE.md`의 표에 적는다. 계약의 [「아이콘 출처」](../../interfaces/hbs_ui.md#아이콘-출처)가 파일을 이름으로 적으므로 그 목록도 바뀌고, 시험 `every_icon_draws_its_own_bundled_file_and_the_notice_counts_them`(`tests/surface/kit.rs`)이 아이콘마다 그리는 바이트가 그 이름의 묶인 파일인지, 묶인 폴더에 남는 파일이 없는지, `NOTICE.md`의 아이콘 수가 `Icon::ALL`과 같은지 본다(꾸러미 BB3-FIX-UI가 앞 이름 `the_kit_notice_counts_the_icons_and_names_the_bundled_faces`를 바꿨다).
- **글꼴**(`metrics.rs`, `fonts.rs`). 화면에는 `FONT_FAMILY`(IBM Plex Sans KR), 편집기에는 `CODE_FONT_FAMILY`(D2Coding)를 쓴다. `install_fonts`가 키트의 `assets/fonts/`에 있는 세 TTF를 gpui에 등록한다. 배포처와 해시는 [키트 고지](../../../crates/hbs_ui/NOTICE.md)에 있다.
- **화면 문구**(`appearance.rs`). 창의 언어는 `UiLanguage`(`English`가 기본, `Korean`)이고 그리는 쪽은 `UiStyle`의 `language`로 고른다. 새 문구를 더할 때 코드가 실제로 하는 방식:
  - 한 번 쓰는 글: `UiLanguage::label`에 영어와 한국어 리터럴을 준다(예: `lang.label("Preflight is stale", "사전 점검이 낡음")`. 두 글 모두 비어 있지 않아야 한다). 뷰와 조립에서 가장 흔한 꼴이다.
  - 값이 끼는 글: `ui_format!`에 언어, 영어 리터럴, 한국어 리터럴, 인자를 준다(예: `ui_format!(language, "{more} more lines", "외 {more}줄")`). 두 리터럴은 `format!`으로 컴파일 때 검사되고, 사용자와 팩의 값은 언어를 고른 뒤 그대로 끼운다(번역하지 않는다).
  - 키트 부품의 고정 문구: 그 모듈의 `pub const`인 `UiPhrase`(`UiPhrase::new`. `TAB_DIRTY_TOOLTIP`, `MENU_EMPTY`, `FIND_NO_MATCH` 같은 것). 부품이 그릴 때 `UiPhrase::text`로 창의 언어를 골라서, 열린 부품도 언어의 바뀜을 따른다. 손으로 쓴 사본이 `src/fixtures/rows.rs`의 `expected_kit_strings`, `src/fixtures/keys.rs`의 `expected_editor_strings`, `src/fixtures/completion.rs`의 `expected_contract28_strings`에 있어 문구가 말없이 바뀌면 사본 시험(`tests/fixture/`)이 실패한다. `hbstudio`도 같은 꼴의 상수를 둔다(`assembly_register.rs`의 `FINDER_EMPTY` 같은 것).
  - 키트의 오류: `InputError::message_in`, `EditorError::message_in`, `TableError::message_in`, `TreeError::message_in`, `TabItemError::message_in`, `ModalError::text_in`, `PickerError::text_in`이 언어를 받는다. 기본 언어는 없다.
  - 그 밖: `UiLanguage::select`는 아무 타입의 두 값 가운데 하나를 고른다. `UiLanguage::labels`는 고르는 함수(`fn(&'static str, &'static str) -> &'static str`)를 주어, `UiLanguage`를 모르는 모델 쪽 함수(`StatusWord::label_with`, `hbs_engine_client`의 `BenchLabels`를 받는 `hbs_station` 함수)에 넘긴다. 모델과 순수 크레이트의 글을 고를 때 뷰는 `model_language`(뷰 여덟과 `crates/hbstudio/src/text.rs`에 하나씩)로 `UiLanguage`를 `Language`로 바꾼다.
  - 상태 낱말의 두 언어 짝은 키트 밖 `crates/hbs_schema/src/language.rs`에 있다: `Language`, `Phrase`(빈 글과 `{이름}` 인자의 짝을 const로 검사한다), `StatusWord`(`vocabulary!` 표), `LocalizedText`, `unavailable`. `hbs_workspace::Language`는 그 `Language`를 다시 내보낸 것이다(`crates/hbs_workspace/src/settings.rs`).
  - 설정에서 창으로: `crates/hbstudio/src/assembly_register.rs`의 `Look::of`가 `SettingsSnapshot::language`(`hbs_workspace::Language`)를 `UiLanguage`로 짝짓고, 창을 만들 때와 설정이 바뀔 때 `UiAppearance::set_language`로 넣는다.
  - 견본 창은 제품 화면이 아니라서 `PAGE_LANGUAGE`(한국어)를 이름 붙여 쓴다(`examples/gallery/main.rs`).
  - 규범: [계약 「7단계 · 두 언어의 고정 문구와 그린 글」](../../interfaces/hbs_ui.md#7단계--두-언어의-고정-문구와-그린-글-s7-lang2), [ADR 0037](../../adr/0037-ui-language-and-typing-free-authoring.md), 고정 어휘는 [`ux.md` 3절](../../spec/ux.md#3-상태-낱말).

## hbs_shell

`shell.rs`는 제목과 가운데 탭을 배치한다. `shell_status.rs`는 패널의 부제와 도구·더 보기 메뉴, 상태줄의 패널 아이콘, 편집기와 같은 심각도별 진단 수, 커서와 대상 선택을 그린다. `shell_subview.rs`가 문서 위치·보기 고르기·실행 단추를 한 줄에 놓는다. `shell_palette.rs`는 선택한 메뉴 그룹을 열고, `shell_panel.rs`는 등록된 패널의 영역을 열고 현재 패널을 바꾼다.

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_shell` | UI | 없음 | [hbs_shell.md](../../interfaces/hbs_shell.md) | 창, dock, 패널 등록, 키맵. 추가: 문서 탭, 명령 팔레트, 배치 저장 | 파일 36개, 10371줄 |

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), 외부 `gpui`, `serde`, `serde_json`(`serde`와 `serde_json`은 배치의 글에만 쓴다). 시험만: 없음(dev 의존은 `gpui`의 `test-support` 기능을 켤 뿐이다). 쓰는 쪽: `hbstudio`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 모듈을 선언하고 공개 표면을 다시 내보낸다. `fixtures`는 기능 `fixtures`에서만 컴파일된다 | |
| `registry.rs` | 창을 만들기 전의 등록. 패널(영역, 두 언어 제목, 옛 영역), 상태 항목(16개까지), 메뉴 항목, 명령을 받는다. 빈 이름, 겹친 id, 셸 명령 넷과 같은 id, 이미 묶인 셸 키에 둘째로 묶은 명령(`DuplicateKey`)은 거절한다 | `Registry`, `Panel`, `StatusItem`, `RegistrationError`, `Registry::add_panel`, `Registry::add_status`, `Registry::add_command`, `Registry::add_command_menu`, `Registry::add_translated_menu`, `Panel::localized`, `Panel::formerly_in` |
| `command.rs` | 팔레트 명령의 값. 실행은 미루고 가용성 검사는 동기로 돈다. 셸 명령 넷의 id와 제목, 셸이 id를 정해 키가 돌리는 명령의 id, 탭 전환기와 다른 탭 닫기의 id(`TAB_COMMANDS`), 작업대 명령의 id, 팔레트의 고정 문구, 셸의 거절 | `Command`, `Command::available_when`, `Command::key`, `Command::bound_to`, `CommandKey`, `CommandContext`, `Availability`, `OneLine`, `ShellError`, `SHELL_COMMANDS`, `SETTINGS_OPEN`, `RUN_START`, `PROBLEMS_SHOW` |
| `keymap.rs` | 기본 표의 선언과 묶음 짓기(계약 변경 KEY-C). gpui `actions!`의 셸 동작과 명령 키 `RunCommand { id }`, `KEYMAP` 18줄(잠긴 `ctrl-shift-f12`는 기본 표가 아니다), `ZOOM_KEYS`, `TEST_FORMAT_KEY`, `DEBUG_COMMANDS`, `RESERVED_KEYS`, 동작 id, `action_decls`, `default_decls`, `key_binding`, `context_predicate`, `active_contexts` | `ShellAction`, `RunCommand`, `MakeSafe`, `KEYMAP` |
| `key_table.rs`, `shell_keys.rs` | 등록된 키 표(`KeyTable`, 보이는 키를 받을 때 한 번 계산)와 상태 표시줄의 대기 표시(`KeyWait`: gpui의 대기 키와 키 입력을 보고 `continuations`로 이어질 묶음을 든다) | `KeyTable`, `KeyWait`, `Shell::set_key_table`, `Shell::shown_key`, `gpui_sequence` |
| `state.rs` | 판 2 배치 상태(`STATE_VERSION`. 패널이 옮겨 간 영역 `LayoutState::places`가 들었다, 꾸러미 UXR-WORK)의 값과 검증, 저장값을 보이는 화면 안에 맞추는 준비, 창 옵션(투명 제목줄, 최소 크기) | `Region`, `LayoutState`, `RegionState`, `PreferredSize`, `Rect`, `STATE_VERSION`, `PreparedLayout::prepare`, `PreparedLayout::for_app`, `PreparedLayout::window_options`, `StateError`, `RejectedState`, `NoUsableDisplay` |
| `layout.rs` | 창 크기, rem, 상태로 제목줄, 상태 표시줄, 다섯 영역, 구분선 넷의 사각형을 계산한다. 좁으면 오른쪽 열을 먼저, 다음에 왼쪽을 숨긴다(`Visibility::SpaceLimited`) | `Layout`, `Visibility` |
| `layout_text.rs` | `LayoutState`의 글 꼴. 쓰기는 멤버 차례가 고정된 한 줄 JSON이다. 읽기는 `version`을 먼저 보고 `deny_unknown_fields` 구조체로 푼다. 검증은 하지 않는다 | `layout_to_text`, `layout_from_text`, `LayoutTextError`, `LAYOUT_TEXT_EXCERPT_MAX` |
| `document_tab.rs` | 문서 탭의 값: 등록한 쪽이 고른 id, 제목, 툴팁 줄, 저장 안 됨 표시, 불투명한 보기 하나나 하위 보기들. 저장 안 된 변경 확인의 문구, 탭 사건과 거절 | `TabId`, `DocumentTab`, `DocumentTab::with_subviews`, `TabInfo`, `TabEvent`, `TabError`, `UNSAVED_CONFIRM_CHOICES`, `unsaved_confirm_message_in` |
| `subview.rs` | 문서 탭의 하위 보기 값과, 그린 하위 보기의 자리 기록 | `SubviewId`, `Subview`, `SubviewFrame` |
| `finder.rs` | 찾기 겹침 층의 값: 등록한 쪽의 항목, 상한, 마지막 줄 `더 있음` | `FinderSpec`, `FinderItem`, `FinderId`, `FinderEvent`, `FILE_FINDER`, `FINDER_RESULTS_MAX`, `FINDER_FOREGROUND_MAX`, `FINDER_MORE` |
| `window_close.rs` | 창 닫기의 값: 확인 문구와 메시지, 닫기 사건과 취소 이유, 벤치 세션을 안전하게 닫는 요청 | `WindowEvent`, `CloseCancel`, `BenchCloseRequest`, `CLOSE_WINDOW_CHOICES`, `CLOSE_WINDOW_NAMES_MAX`, `close_window_message_in` |
| `prompt.rs` | 등록한 쪽 물음의 답 사건 | `PromptEvent` |
| `dialog.rs` | 등록한 쪽 대화 상자의 id | `DialogId` |
| `notice.rs` | 셸이 거절하거나 그리지 못한 것의 알림. 셸은 그리지 않고 등록한 쪽이 보인다 | `ShellNotice` |
| `shell.rs` | `Shell` entity. 등록물로 영역, 띠, 구분선, 메뉴, 상태 표시줄을 만들고 배치를 다시 계산하고 그린다. 루트의 `on_action`(아래 "주의"의 키 표), 상태 표시줄의 [안전 상태로] 단추와 벤치 상태와 DUT·벤치·대상 단추, 그린 자리 기록, 겹침 층 그리기. 아래의 `shell_tabs.rs`부터 `shell_subview.rs`까지 여덟 파일을 path 속성(`#[path = "shell_tabs.rs"]` 같은 것)의 자식 모듈로 두어 private 필드를 함께 쓴다 | `Shell`, `Shell::new`, `Shell::state`, `Shell::frame`, `Shell::set_open`, `Shell::set_preferred`, `Shell::set_title`, `ShellFrame`, `ShellOverlay`, `LayoutChanged`, `ContextChoice`, `BenchStatusStyle`, `APP_NAME` |
| `shell_tabs.rs` | 가운데 띠의 문서 탭(열기, 활성, 제목, 저장 안 됨, 닫기 요청), 활성 기록, 활성 항목이 바뀐 뒤의 포커스, 겹침 층 열고 닫기, 저장 안 된 변경 확인 | `Shell::open_tab`, `Shell::activate_tab`, `Shell::set_tab_title`, `Shell::set_tab_dirty`, `Shell::request_close_tab`, `Shell::discard_tab`, `Shell::tabs`, `Shell::overlay` |
| `shell_palette.rs` | 명령 팔레트. 줄을 만들고 거른다(`palette_items`). 가용성을 묻고 미뤄 돌린다. 키가 등록한 쪽 명령을 돌리고(`command_key`), 탭 키를 처리하고(`shell_command`), 메뉴 항목을 이유와 함께 끄고(`sync_menu`), 줄에 키 글을 단다(`bound_hint`: 명령의 묶음을 먼저, 그다음 셸이 정한 id를 본다). 파일 안에 시험 모듈이 있다 | `Shell::toggle_palette`, `Shell::run_command`, `Shell::command_key` |
| `shell_finder.rs` | 찾기 겹침 층. 항목을 거르고 순위를 매기고 자른다(`finder_rows`). 항목이 `FINDER_FOREGROUND_MAX`를 넘으면 백그라운드에서 돈다. `ctrl-p`를 처리한다(`file_finder_key`). 파일 안에 시험 모듈이 있다 | `Shell::open_finder`, `Shell::set_finder_items`, `Shell::finder` |
| `shell_window.rs` | 창 닫기 흐름: should-close 콜백, 저장 확인, `모두 저장` 뒤의 걸린 닫기와 두 보고. 벤치 세션이 연결돼 있으면 안전·닫기를 먼저 묻는다. 상태 표시줄의 벤치·안전·선택 단추의 값을 받는다 | `Shell::request_close_window`, `Shell::report_saved`, `Shell::report_save_failed`, `Shell::set_connected_bench`, `Shell::finish_bench_close`, `Shell::review_bench_close`, `Shell::set_safety_offered`, `Shell::set_safety_unavailable`, `Shell::set_context_choices` |
| `shell_prompt.rs` | 등록한 쪽 물음을 키트 `Modal`로 겹침 층에 띄우고 답을 id와 함께 알린다 | `Shell::open_prompt`, `Shell::open_prompt_modal` |
| `shell_dialog.rs` | 등록한 쪽 대화 상자(여섯째 층). 불투명한 보기를 키트 `overlay_layer` 상자에 둔다. 셸은 스스로 닫지 않는다 | `Shell::open_dialog`, `Shell::close_dialog` |
| `shell_panel.rs` | 조립이 등록 패널을 id로 그 영역의 활성 패널로 하고 보인다 | `Shell::activate_panel` |
| `shell_subview.rs` | 문서 탭의 전환 띠, 하위 보기 고르기와 읽기 | `Shell::set_subview`, `Shell::subview`, `Shell::subview_body_for_test` |
| `shell_switcher.rs` | 탭 전환기(최근에 쓴 차례, 키트의 picker)와 다른 탭 닫기의 물음(꾸러미 UXR-FIN2) | `Shell::run_tab_command`, `tab_availability` |
| `shell_work.rs` | 작업대(꾸러미 UXR-WORK): 패널을 왼쪽·오른쪽·아래로 옮기기(배치 상태에 남는다)와 포커스가 있는 영역의 최대화(남지 않는다) | `Shell::run_workbench_command`, `Shell::move_panel`, `Shell::maximized_area`, `workbench_availability` |
| `tests.rs` | (시험) 배치 계산의 모든 열림 조합, 압축 순서, 상태 복원과 거절, 예약 키 | |
| `shell_tests.rs` | (시험) 창 없는 gpui의 셸: 그린 자리, 기록의 테마와 치수, 구분선 끌기, 영역 키, 안전 단추, 상태 표시줄의 Tab 차례, 옛 영역의 패널 | |
| `fixtures/` | 손으로 쓴 시험 값. 기능 `fixtures`에서만 있다: `mod.rs`, `close_window.rs`, `contract48.rs`, `contract55.rs`, `keys.rs`, `layout_text.rs`(`layout_text_v2.json`을 읽는다), `palette.rs`, `strings.rs` | `expected_keymap`, `expected_keymap_stage3`, `expected_keymap_stage4`, `layout_text_v2`, `palette_cases`, `expected_strings` |

**입구.** 부르는 쪽은 `hbstudio` 하나다. 셸 entity나 다른 패널을 찾는 통로는 없다([표면과 조립 순서](../../interfaces/hbs_shell.md#표면과-조립-순서)).

- 등록: `Registry::default`에 `Registry::add_panel`(`Panel::localized`), `Registry::add_status`, `Registry::add_command`(`Command::new`), `Registry::add_command_menu`. `crates/hbstudio/src/assembly_register.rs`의 `registry`가 모두 한다. 패널과 상태 항목의 생성 콜백은 `Shell::new` 안에서 한 번 돈다. 패널 본문을 만든 직후 머리 공장이 그 뷰의 부제·도구를 연결하고, 더 보기의 항목과 가용성은 메뉴를 열 때마다 갱신한다.
- 시작: 조립의 적용 함수가 기본 표와 잠긴 묶음을 등록한다(`crates/hbstudio/src/assembly_keys.rs`의 `start_keys`). 셸의 묶음은 `key_binding`이 짓는다. 저장된 글을 `layout_from_text`로 읽고 `PreparedLayout::for_app`, `PreparedLayout::window_options`로 창을 연 뒤 `Shell::new`(`crates/hbstudio/src/assembly_window.rs`의 `open_main_window`), 이어서 `Shell::set_key_table`로 등록된 표를 준다.
- 사건: `Shell`이 `EventEmitter`로 내는 것. `TabEvent`, `WindowEvent`, `PromptEvent`, `FinderEvent`, `ShellNotice`는 `open_main_window`가 구독한다. `LayoutChanged`는 `crates/hbstudio/src/assembly_stage5.rs`, `ContextChoice`와 `BenchCloseRequest`는 `crates/hbstudio/src/assembly_bench.rs`가 받는다.
- 도는 동안: 문서 탭은 `Shell::open_tab`, `Shell::set_tab_dirty`, `Shell::set_subview`. 명령은 `Shell::run_command`(AI 조작도 이 길이다, [AI 조작과 셸](../../interfaces/hbs_shell.md#ai-조작과-셸-계약-59-adr-0045)). 겹침 층은 `Shell::open_finder`, `Shell::open_prompt`, `Shell::open_dialog`. 패널은 `Shell::activate_panel`. 벤치와 상태 표시줄은 `Shell::set_connected_bench`, `Shell::set_bench_status`, `Shell::set_safety_unavailable`, `Shell::set_safety_offered`, `Shell::set_context_choices`, `Shell::set_context_restored`.
- 닫기와 끝: `Shell::report_saved`, `Shell::report_save_failed`, `Shell::finish_bench_close`, `Shell::review_bench_close`. 끝낼 때 `layout_to_text`(`Shell::state`의 값, `crates/hbstudio/src/assembly_quit.rs`).
- 관측: `Shell::frame`(`ShellFrame`), `Shell::overlay`, `Shell::palette`, `Shell::finder`, `Shell::confirmation`, `Shell::menu`. 시험이 그린 자리와 떠 있는 층을 본다.

**주의.**

키마다 셸이 하는 일(`crates/hbs_shell/src/shell.rs`의 `Render for Shell`에 단 `on_action`). 셸이 처리하는 키는 겹침 층이 떠 있으면 아무것도 하지 않는다. 예외는 둘이다: 팔레트 키는 떠 있는 팔레트를, `ctrl-p`는 떠 있는 `FILE_FINDER` 찾기를 닫는다. 규칙은 계약 [46.5](../../interfaces/hbs_shell.md#465-탭-키), [55.3](../../interfaces/hbs_shell.md#553-고정-키-넷과-예약-키), [4단계 안전 제어](../../interfaces/hbs_shell.md#4단계-안전-제어-4648-확장), [5단계 디버거 키](../../interfaces/hbs_shell.md#5단계-디버거-키), 키의 근거는 [`ux.md` 7.1](../../spec/ux.md#71-키-요구)이다.

| 키 | 동작 | 셸이 하는 일 |
|---|---|---|
| `ctrl-alt-right`, `ctrl-alt-left` | `NextRegion`, `PreviousRegion` | 스스로. 보이는 영역 사이로 포커스를 옮긴다(`move_region`) |
| `ctrl-alt-m` | `OpenMenu` | 스스로. 메뉴 항목의 가용성을 맞추고(`sync_menu`) 앱 메뉴를 열고 닫는다 |
| `ctrl-shift-p`, `f1` | `TogglePalette` | 스스로. `Shell::toggle_palette` |
| `ctrl-s` / `ctrl-w`, `ctrl-f4` / `ctrl-pagedown` / `ctrl-pageup` | `SaveTab`, `CloseTab`, `NextTab`, `PreviousTab` | 스스로. 셸 명령 넷(`shell_command`). 저장은 `TabEvent::SaveRequested`를 낼 뿐 저장하지 않는다 |
| `ctrl-p` | `ToggleFileFinder` | `file_finder_key`: `FILE_FINDER` 찾기가 떠 있으면 닫고, 층이 없으면 `command_key`로 `shell.finder.file`을 돌린다 |
| `ctrl-,` | `OpenSettings` | `command_key`: `SETTINGS_OPEN`(`shell.settings.open`) |
| `f4`, `shift-f5`, `ctrl-shift-f5` | `RunStart`, `RunStop`, `RunRerun` | `command_key`: `RUN_START`, `RUN_STOP`, `RUN_RERUN` |
| `ctrl-shift-m` | `ShowProblems` | `command_key`: `PROBLEMS_SHOW` |
| `ctrl-shift-r` | `OpenReview` | 명령 키: 조립이 `default_decls`에 넘긴 id(`hbstudio.panel.review`) |
| `ctrl-alt-v`(`TEST_FORMAT_KEY`) | `SwitchTestFormat` | 명령 키: 조립이 `default_decls`에 넘긴 id(`hbstudio.test.switch-format`) |
| `f5`, `f6`, `f9`, `f10`, `f11`, `shift-f11` | `DebugContinue`, `DebugPause`, `ToggleBreakpoint`, `DebugOver`, `DebugIn`, `DebugOut` | `command_key`: `DEBUG_COMMANDS`의 id(`shell.debug.continue`부터). `install_debug_keymap`이 묶는다 |
| `ctrl-shift-f12` | `MakeSafe` | 셸은 처리하지 않는다. 앱의 처리기가 받는다(`crates/hbstudio/src/assembly.rs`의 `cx.on_action`). 상태 표시줄의 [안전 상태로] 단추도 같은 동작을 보낸다 |

- `command_key`는 `Shell::run_command`와 같은 길이다. 등록된 키 길(`Registry::add_key_route`)이 있으면 그 길이 고른 명령을 돌린다: `f5`의 동작 `DEBUG_START_OR_CONTINUE`를 조립이 `디버그: 계속`이나 `디버그: 디버그 시작`으로 보낸다(꾸러미 UXR-RUN). 쓸 수 없는 명령이면 `ShellNotice::KeyRefused`를 내고 조립이 「{명령 제목}: 쓸 수 없음(이유)」로 알린다(꾸러미 UXR-C2. 팔레트는 그 명령을 같은 이유로 꺼서 보인다, I6). 등록되지 않은 id의 키는 아무것도 하지 않는다. 겹침 층이 떠 있으면 탭 전환기의 두 키만 받는다. `Shell::run_command`가 그 밖의 거절을 내면 `panic!`이다(일어나지 않는 불변식). 명령의 실행과 메뉴 콜백은 `window.defer`로 셸의 update가 끝난 뒤 돈다.
- 셸 소스에는 조립의 명령 id가 없다(꾸러미 FU-GB, main `af19d08`). `ctrl-shift-r`과 `TEST_FORMAT_KEY`가 돌리는 명령의 id는 조립이 `default_decls`에 넘긴다(계약 변경 KEY-C. 앞의 `CommandKey`와 `Command::bound_to`는 없다). 패널 머리의 더 보기에 등록 명령을 두는 것은 `PanelHeader::more_commands`이고, 셸이 팔레트와 같은 판단으로 켜고 끈다(꾸러미 UXR-RUN).
- 셸이 id를 정하고 조립이 그 id로 등록하는 명령: `SETTINGS_OPEN`, `FILE_FINDER`, `RUN_START`, `RUN_STOP`, `RUN_RERUN`, `PROBLEMS_SHOW`, `DEBUG_COMMANDS`. 셸 자신의 명령은 `SHELL_COMMANDS` 넷(`shell.tab.save`, `shell.tab.close`, `shell.tab.next`, `shell.tab.previous`)이고 팔레트는 등록한 명령 뒤에 둔다. `Registry::add_command`는 이 넷의 id를 `DuplicateId`로 거절한다.
- 셸이 아는 도메인 말: [안전 상태로] 단추, 벤치 상태 글, DUT·벤치·대상 단추(`ContextChoice`), 벤치 세션 세대(`Shell::set_connected_bench`의 `u64`), 창을 닫기 전의 벤치 물음(`ShellOverlay::BenchCloseConfirm`, `BenchCloseRequest`). 다른 크레이트의 도메인 타입은 쓰지 않는다. 규칙은 계약의 [4단계 안전 제어](../../interfaces/hbs_shell.md#4단계-안전-제어-4648-확장)다.
- 셸은 저장하지 않고, 창을 닫지 않고, 파일을 읽거나 쓰지 않는다. 저장은 `TabEvent::SaveRequested`를 받은 쪽이, 닫기는 `WindowEvent::CloseConfirmed`를 받은 쪽이, 배치의 글을 파일에 두는 것은 조립이 한다([48.6](../../interfaces/hbs_shell.md#486-창-닫기), [48.11](../../interfaces/hbs_shell.md#4811-배치의-글)).
- `KEYMAP`, `ZOOM_KEYS`, `TEST_FORMAT_KEY`, `DEBUG_COMMANDS`는 기본 표의 선언이다(계약 변경 KEY-C). 셸의 동작 id, `default_decls`, `key_binding`(`RunCommand`), `context_predicate`가 `crates/hbs_shell/src/keymap.rs`에, 등록된 표와 대기 표시가 `key_table.rs`와 `shell_keys.rs`에 있다. `crates/hbs_shell/src/fixtures/`의 손 사본(`expected_keymap_stage4` 등)이 `KEYMAP`과 맞지 않으면 시험이 실패한다. 근거 시험은 `docs/spec/ux.md`와 `docs/spec/zed-reference.md`를 `include_str!`로 읽으므로 `ux.md` 7.1절의 표를 고쳐도 이 크레이트의 시험이 깨질 수 있다.
- 상한: `FINDER_RESULTS_MAX` 200, `FINDER_FOREGROUND_MAX` 2 000, `CLOSE_WINDOW_NAMES_MAX` 8, `LAYOUT_TEXT_EXCERPT_MAX` 32, 상태 항목 16개(넘으면 `RegistrationError::StatusCapacity`), `NATIVE_MIN` 400×320, `INITIAL_SIZE` 1280×800, 선호 크기 65 536 rem(`MAX_PREFERRED_REM`). 영역의 최소는 `crates/hbs_shell/src/layout.rs`의 `CENTER_W` 20, `CENTER_H` 10, `SIDE_MIN` 10과 12, `LOWER_MIN` 7 rem이다([다섯 영역과 치수](../../interfaces/hbs_shell.md#다섯-영역과-치수)).
- 백그라운드 일은 하나다. 찾기의 항목이 `FINDER_FOREGROUND_MAX`를 넘으면 `run_in_background`가 `background_spawn`으로 거른다. 한 번에 하나만 돌고 새 질의는 기다리며, 층이 닫히면 task가 버려진다([48.4](../../interfaces/hbs_shell.md#484-찾기)).
- gate: `tools/policy/layers.json`의 `hbs_shell` 줄은 `layer`가 `ui`이고 `deps`는 `hbs_ui`뿐이다. `api` 규칙은 모든 크레이트에 걸리는 것(`spawn`, `ffi`, `device`, `no-window-control`, `end-recorded-cli-only`)뿐이고 이 크레이트만의 `api`, `reach` 규칙은 없다. 통합 시험 실행 파일은 `crates/hbs_shell/tests/hbs_shell.rs` 하나다.
- 시험 전용 표면: `Shell::subview_body_for_test`는 기능 `fixtures`에서만 있다. `hbstudio`의 시험이 dev 의존에서 그 기능을 켜고 쓴다.

**시험.**

- `crates/hbs_shell/tests/hbs_shell.rs`가 폴더를 모듈로 묶는다. 기능 `fixtures` 없이는 `compile_error!`다.
- `crates/hbs_shell/tests/support/`: 공개 표면 위의 창 없는 harness(셸 창 하나, 포커스되는 시험 보기, 사건 기록기, 명세 표 읽기)와 그 자체의 시험.
- `crates/hbs_shell/tests/surface/`: 계약 46, 48, 55가 동작으로 내는 함수마다 시험 하나(`contract48.rs`, `contract55.rs`의 탐침 포함). 자료는 `crates/hbs_shell/tests/surface/layout_text/`의 `reordered.json`, `other_versions.jsonl`.
- `crates/hbs_shell/tests/fixture/`: fixture의 성질, `KEYMAP`의 사본 시험과 `ux.md` 7.1절·참고서 표와의 근거 시험.
- `crates/hbs_shell/tests/tabs/`, `crates/hbs_shell/tests/palette/`: 문서 탭과 저장 안 된 변경 확인, 명령 팔레트(계약 46).
- `crates/hbs_shell/tests/finder/`, `crates/hbs_shell/tests/window/`, `crates/hbs_shell/tests/prompt/`: 찾기, 창 닫기, 등록한 쪽의 물음(계약 48, 사례는 [48.15](../../interfaces/hbs_shell.md#4815-fixture-시험-대상-사례-목록)).
- `crates/hbs_shell/tests/subviews/`, `crates/hbs_shell/tests/dialog/`, `crates/hbs_shell/tests/keys3/`, `crates/hbs_shell/tests/panels/`: 하위 보기, 대화 상자, 3단계의 키, 패널 보이기(계약 55, 사례는 [55.10](../../interfaces/hbs_shell.md#5510-fixture-시험-대상-사례-목록)).
- `crates/hbs_shell/tests/fx_ui1b/`: 팔레트 줄의 키, 쓸 수 없는 메뉴 항목, 안전 단추의 이유([꾸러미 FX-UI1b](../../interfaces/hbs_shell.md#꾸러미-fx-ui1b-물결-2)).
- `crates/hbs_shell/tests/key_c/`: 명령의 키가 팔레트처럼 그 명령을 돌림, 화면이 보이는 키가 등록한 키 표의 것, 기다리는 키의 상태 항목이 gpui의 기다림을 따름, 키 이름과 gpui 키 입력의 맞음(계약 변경 KEY-C의 셸 몫, 꾸러미 KEY-G1). 앞의 `tests/fu_gb/`(꾸러미 FU-GB, main `af19d08`)는 꾸러미 KEY-G1이 지우고 이 모듈로 바꿨다.
- `src` 안: `crates/hbs_shell/src/tests.rs`, `crates/hbs_shell/src/shell_tests.rs`, 그리고 `crates/hbs_shell/src/shell_palette.rs`와 `crates/hbs_shell/src/shell_finder.rs`의 `#[cfg(test)]` 모듈(줄의 차례, 일치 범위, 마지막 줄, 백그라운드 실행).
- fixture: `crates/hbs_shell/src/fixtures/`(`hbs_shell::fixtures`), `crates/hbs_shell/src/fixtures/layout_text_v1.json`.
- 고친 뒤: `.\tools\cargo.ps1 test -p hbs_shell --all-features`. 함께 돌릴 하류: `.\tools\cargo.ps1 test -p hbstudio --all-features`.

## hbs_view_source

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_source` | UI | 없음 | [hbs_view_source.md](../../interfaces/hbs_view_source.md) | 패널 하나에 하나. 이 크레이트는 원문 보기, 패널 `개요`, 읽기 전용 변환 보기를 낸다 | 파일 19개, 5885줄 |

**자리와 자료.**

- 자리: 뷰가 셋이다. `SourceView`는 문서 탭의 원문이다. `crates/hbstudio/src/assembly_tabs.rs`의 `try_show_document`가 문서마다 하나 만든다(탭 id `hbstudio.document.{id:?}` 꼴). `.hbt`와 분석 있는 `.toml`에서는 하위 보기 `source`(`SUBVIEW_SOURCE`)이고, 하위 보기가 없는 파일에서는 탭 자체다. `TestFormatView`는 같은 파일의 읽기 전용 보기다: `.hbt`의 하위 보기 `hbstudio.view.test-format`(이름 `CSV`, 변환), `.csv`의 `source`(이름 `CSV`, 원문 그대로)와 `hbstudio.view.test-format`(이름 `.hbt`, 변환). `OutlineView`는 패널 `개요`(`OUTLINE_TITLE`)다. `crates/hbstudio/src/assembly_register.rs`의 `registry`가 분석이 있을 때만 `OUTLINE_PANEL`(`hbstudio.panel.outline`)로 `Region::Left`에, 탐색 다음에 등록한다. 화면 기준은 [`ux.md` 2.1](../../spec/ux.md#21-대응표-요구)의 "테스트 편집기" 줄, [4절](../../spec/ux.md#4-테스트-편집기), [4.8](../../spec/ux.md#48-완성-진단-outline-2단계)이다.
- 스냅샷: 서비스 묶음은 `SourceServices`다(`Documents`, `Navigator`, 선택으로 `Analysis`). 조립은 실행마다 한 벌을 `crates/hbstudio/src/assembly.rs`에서 `SourceServices::new`와 `SourceServices::with_analysis`로 짓고 모든 원문 보기와 개요에 복제해 준다. 글은 `hbs_workspace::DocumentSnapshot`의 `Arc<TextDocument>`를 그대로 위젯 원본으로 준다(복사 없음). 장식, 띠, 완성, 개요는 `DocumentAnalysis`와 `Analysis::now`의 `Now`에서, 중단점 gutter는 `Documents::shown_breakpoints`에서, 캐럿 따라가기는 `Navigator`의 `SelectionSnapshot`에서 온다. 변환 보기는 `DocumentSnapshot`과 `Registries`의 `RegistryState::Ready`를 읽는다. 모델은 [#hbs_workspace](#hbs_workspace).
- 사건·동작: `SourceView`는 `SourceViewEvent::Notice(SourceNotice)`와 `AuthorLine`(문맥 메뉴의 구조 편집 줄)을 낸다. 동작은 `SourceView::perform`이 받는 키트의 `EditorAction`과 `SourceView::reveal`의 `NavTarget`이다. 조립은 `crates/hbstudio/src/assembly_tabs.rs`에서 두 사건을 구독한다(알림, `schedule_author`). `OutlineView`는 `OutlineEvent::Refused`만 내고 행의 활성은 `Navigator::go_to`로 간다. 조립은 `crates/hbstudio/src/assembly_window.rs`의 `open_main_window`에서 알림으로 받고, 이동 요청은 `crates/hbstudio/src/assembly.rs`의 `NavigatorEvent::Requested`에서 받는다. `TestFormatView`는 `TestFormatEvent::GoToLine`(줄 번호)을 내고 조립의 `go_to_source_line`이 원문의 그 줄로 간다.

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_workspace`([#hbs_workspace](#hbs_workspace)), `hbs_text`([pure.md](pure.md#hbs_text)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_script`([pure.md](pure.md#hbs_script)), `hbs_catalog`([pure.md](pure.md#hbs_catalog)), 선택 의존 `hbs_plan`([pure.md](pure.md#hbs_plan), 기능 `fixtures`만 켠다), 외부 `gpui`. 시험만: `hbs_testkit`. 쓰는 쪽: `hbstudio`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 공개 표면을 다시 내보내고 위젯에 주는 고정 옵션 셋을 둔다 | `SOURCE_INDENT_DEFAULT`, `SOURCE_COMMENT_PREFIX`, `SOURCE_DEFAULT_LINE_BREAK` |
| `services.rs` | 뷰가 쓰는 모델 엔티티의 묶음. 필드는 비공개다 | `SourceServices`, `SourceServices::with_analysis` |
| `view.rs` | 원문 보기의 엔티티와 기록. 위젯 사건, 문서 사건, 분석 사건, 공유 선택을 받아 위젯에 원본, 장식, 메뉴, 찾기 답을 준다. 편집기 도구 줄은 경로와 범위뿐이고, 진단 수와 층과 팩 같은 사실은 상태 표시줄의 문서 무리에 선다(꾸러미 UXR-RUN2, 시험 `tests/part2/strip.rs`의 `the_toolbar_is_the_path_and_scope_and_the_facts_are_the_groups`) | `SourceView`, `SourceViewFrame`, `AuthorLine`, `SourceView::reveal` |
| `gutter.rs` | `view.rs`의 하위 모듈(`#[path]`). 중단점 토글, gutter 표식과 메모, 계획 재생의 자리 | `SourceView::toggle_current_breakpoint`, `SourceView::set_plan_position`, `refresh_debug_gutter` |
| `marker.rs` | `test` 줄의 실행 표지와 그 문맥 메뉴(`ux.md` 4.8, 꾸러미 UXR-TEST). 뷰는 시작하지 않고 조립에 알린다 | `RunMarkerAction`, `MarkerJudgments`, `SourceView::set_marker_judgments` |
| `host.rs` | 위젯의 호스트. 위젯의 편집, 줄 옮기기, 되돌리기 요청을 `Documents`의 호출 하나로 바꾸고 답을 다음 원본으로 준다 | `DocumentHost`, `HeldCell`, `RefusalCell` |
| `source.rs` | 판 하나의 글을 위젯 원본(`EditorSource`)으로. 줄 표 위의 이분 탐색만 한다 | `DocumentText`, `NoText` |
| `find.rs` | 찾기의 맞춤 규칙. 스칼라 단위, 겹침 없음, BOM 제외, KMP로 글을 한 번 읽는다 | `matches`, `Matches` |
| `language.rs` | 분석에서 뷰가 쥐는 2부 상태와 순수 단계: 장식 짓기, 띠 배지, 캐럿의 줄, 테스트의 줄, 수정의 편집 | `Language`, `decorations_of`, `badge`, `line_at` |
| `notice.rs` | 뷰가 내는 알림과 오류, 그 두 언어의 글 | `SourceNotice`, `SourceViewError`, `SourceViewEvent`, `CompletionUnavailable` |
| `strip.rs` | 진단 띠의 항목과 그 차례와 글. gpui 호출 없음. 팩 항목의 글(`{팩}: {상태}`)은 `strip_rows_in`이 `pack_note_text_in` 한 곳으로 짓는다(꾸러미 FU3-FIX-B, main `3495a78a`) | `strip_items_in`, `pack_note_text_in`, `StripItem`, `StripKind`, `LAYER_NAMES` |
| `tables.rs` | 토큰 부류의 색, 심각도의 표시와 낱말, 빠른 수정의 제목, 완성과 수정의 메뉴 행, 문맥 메뉴의 구조 편집 항목 | `token_kind`, `finding_mark_in`, `SEVERITY_LABELS`, `QUICK_FIX_TITLES` |
| `outline.rs` | 패널 `개요`. 공유 선택이 가리키는 문서의 분석 개요를 키트 트리로 보이고, 캐럿의 행을 표시하고, 활성을 이동 요청으로 바꾼다 | `OutlineView`, `OutlineFrame`, `OutlineState`, `outline_rows_in` |
| `test_format.rs` | 읽기 전용 변환 보기. 원문 그대로 보기와 배경 변환을 맡는다. `.hbt`의 CSV 보기는 키트 표에 CSV 줄 번호, 원래 여섯 열과 대응 `.hbt` 줄을 표시한다. 배경 변환은 `Format::csv_table`(`hbs_workspace::scenario_file`의 다시 내보내기)의 행을 받는다. 거부 표의 행을 활성화하면 원문의 해당 줄로 간다. 거부 안내 문장은 띠의 오른쪽 끝에 놓인다(꾸러미 FU3-PLAN) | `TestFormatView`, `TestFormatEvent` |
| `csv_grid.rs` | 변환기의 행(`CsvTable`의 `CsvRow`: CSV 줄, 레코드, 인용 전의 셀 여섯, 원문 줄)과 거부(`Refusal`의 이유 `Reason::label`과 세부 `Refusal::detail_in`)를 가상 표의 여덟 셀, TC#/Sequence에 따른 띠, 상세로 그대로 옮긴다. 셀을 나누거나 CSV 인용을 풀거나 이유의 표를 따로 두지 않는다(꾸러미 FU3-PLAN, main `fd9a222`. 타입을 이름으로 받는 것은 FU3-KIT) | `Grid::converted`, `Grid::refusals`, `Grid::columns`, `Grid::min_width_rem` |
| `fixtures/` | 기능 `fixtures`의 손 값(`mod.rs`, `part1.rs`, `refused.rs`, `scenario.rs`, `widget.rs`): 1부 값의 사본과 근거 문장, 2단계 편집기 시나리오의 파일과 사례와 표 사본, 거절된 수정, 위젯을 시험에 내주는 자리 | `expected_part1_values`, `scenario_cases`, `wrong_document_fix`, `editor_of` |

**입구.**

- `SourceServices::new`와 `SourceServices::with_analysis`: 조립이 한 벌 짓는다(`crates/hbstudio/src/assembly.rs`).
- `SourceView::new`, `SourceView::reveal`: 탭을 만들고 목표를 드러낸다(`crates/hbstudio/src/assembly_tabs.rs`). `SourceView::perform`은 편집기 명령이 부른다(`crates/hbstudio/src/assembly_commands.rs`). `SourceView::share_selection`은 탭이 활성이 될 때, `SourceView::commit_composition`은 저장 앞에 부른다.
- `SourceView::set_plan_position`(`crates/hbstudio/src/assembly_live_line.rs`), `SourceView::toggle_current_breakpoint`(`crates/hbstudio/src/assembly_stage5.rs`).
- `SourceViewEvent`와 `SourceNotice::text`: 조립의 알림 기록. `SourceViewError::text_in`: `crates/hbstudio/src/notices.rs`.
- `OutlineView::new`, `OutlineEvent`, `OUTLINE_TITLE`: 패널 등록. `TestFormatView::new`, `TestFormatEvent`: 탭의 변환 하위 보기.

**주의.**

- gate의 `deps`는 `hbs_ui`, `@model`, `@pure_data`다. 뷰는 아무것도 등록하지 않고 셸 항목도 다른 뷰도 부르지 않는다. 다른 뷰와는 `Navigator`로만 닿는다.
- 호스트는 `SourceView`가 갱신되는 도중에 불린다. gpui는 다시 들어가는 갱신에서 멈추므로, 위젯이 쥔 판과 서비스의 거절은 뷰 엔티티가 아니라 공유 칸(`HeldCell`, `RefusalCell`)에 있고 호스트는 `Documents`만 갱신한다(`src/host.rs`의 머리 주석).
- 배경 실행기에 가는 일: 찾기와 모두 바꾸기(`matches`), 장식(`decorations_of`), gutter 표식(`refresh_debug_gutter`), 개요의 행과 표(`Shown::new`)와 앞 개요의 해제, 변환 보기의 변환. 늦은 답은 위젯의 세대, 짓기 번호(`builds`), 표(`gutter_work`)로 버린다(개요의 `finish`가 I3을 든다). 위젯이 쥔 판이 아닌 분석도 버린다(`take`).
- 상한: 찾기 답 하나는 키트의 `FIND_MATCHES_MAX`(10 000)까지다. 모두 바꾸기는 상한 없이 모든 맞춤을 편집 하나로 보낸다.
- `src/gutter.rs`는 `src/lib.rs`가 아니라 `src/view.rs`의 `#[path = "gutter.rs"]`로 들어온다. `SourceView`의 메서드가 두 파일에 나뉜다.
- `render`는 짓지 않는다: 띠의 항목과 배지는 사건에서 미리 짓는다. 변환 보기는 그려질 때 `cx.defer`로 변환을 시작해 보이지 않는 형식을 키마다 해석하지 않는다.
- `src/fixtures/`의 파일은 계약 행이 쓰고 물결 꾸러미가 고치지 않는다(`src/fixtures/mod.rs`). `src/fixtures/part1.rs`와 `src/fixtures/scenario.rs`의 표 사본은 손으로 쓴 값이라 상수를 바꾸면 사본 시험이 실패한다.
- 사건은 둘이다: `SourceViewEvent`와 문맥 메뉴의 `AuthorLine`. 중단점 쪽 표면은 `SourceNotice::Breakpoint`, `SourceView::toggle_current_breakpoint`, `SourceView::breakpoint_rows`다(`gutter.rs`).

**시험.** 통합 시험 실행 파일은 `tests/hbs_view_source.rs` 하나이고 기능 `fixtures` 없이는 `compile_error`다.

- `tests/support/`: 창 없는 시험 틀(`Harness`, `SourceHarness`, 진짜 `Documents`로 연 문서), `scenario.rs`의 `ScenarioHarness`(2부의 작업공간 서비스와 개요), `tests.rs`(틀 자체의 시험). 파일은 `hbs_testkit::scratch_dir` 아래에 쓴다.
- `tests/surface/`: 계약 행이 낸 함수와 값마다 하나(`tests/surface/mod.rs`는 1부, `tests/surface/part2.rs`는 2부). gutter와 캐럿의 중단점 시험도 여기 있다.
- `tests/fixture/`: 1부와 2부 값의 사본 시험과, 설계와 `ux.md`와 계약 문서를 `include_str!`로 읽는 근거 시험. 시나리오 fixture의 성질.
- `tests/part1/`: 바이트(LF, CRLF, 섞인 줄 끝, BOM, 끝 줄바꿈 없음, 한글), 편집의 길, 밖에서 온 변경, 찾기와 바꾸기, 알림, 드러내기.
- `tests/part2/`: 시나리오, 띠, 장식, 완성, 빠른 수정, 개요, 테스트로 가기, 캐럿의 줄, 넘어온 사례, 꾸러미 `fx_gen_w2`와 `fx_ui1b`. 모듈 `given`은 `hbs_workspace::fixtures::analysis_example`을 연 문서로 옮긴다. `csv_grid.rs`는 변환기의 행과 거부를 그린 표(`the_grid_draws_the_converter_s_rows_and_their_source_lines`, `the_painted_csv_view_is_the_converter_s_table_and_refusals`, `a_refusal_row_shows_the_converter_s_reason_and_detail`)를, `strip.rs`는 도구 줄의 자리(`the_toolbar_cuts_no_path_scope_or_pack_name_while_it_has_room`, `the_toolbar_is_the_path_and_scope_and_the_facts_are_the_groups`)와 문서 무리의 아이콘 크기(`a_zoomed_group_keeps_the_size_of_the_verified_pack_icon`)를 본다(꾸러미 FU3-PLAN, UXR-RUN2). fixture 기반의 표 시험은 `hbs_plan::fixtures`(`fixtures/csv.rs`)를 쓰므로 `tests/` 아래에 있다.
- `tests/highlight/`: 다른 뷰의 선택을 따라가기(계약 [12절](../../interfaces/hbs_view_source.md#12-3부의-공유-선택과-진단-띠)).
- `src/language.rs`와 `src/tables.rs`에 단위 시험이 있다(팩 배지, 두 언어의 표시 글).
- `examples/measure/`: 창 없이 큰 문서에서 타자와 스크롤을 재는 예제다. `test = true`라 시험에도 들고, 보고의 칸을 확인하며 시간을 단언하지 않는다. 숫자는 `.\tools\cargo.ps1 run -p hbs_view_source --example measure`로 본다.
- fixture: `src/fixtures/`, `hbs_workspace::fixtures`, `hbs_plan::fixtures::completion_cases`, `hbs_script::fixtures`, `hbs_catalog::fixtures`.
- 고친 뒤: `.\tools\cargo.ps1 test -p hbs_view_source --all-features`, 하류는 `.\tools\cargo.ps1 test -p hbstudio --all-features`(`crates/hbstudio/tests/`의 모듈 `scenario`, `stage3`, `test_formats`, `fx_auth`, `fx_brk`, `fx_replay`).

## hbs_view_steps

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_steps` | UI | 없음 | [hbs_view_steps.md](../../interfaces/hbs_view_steps.md) | 패널 하나에 하나. 이 크레이트는 단계 카드 보기다 | 파일 8개, 4715줄 |

**자리와 자료.**

- 자리: 문서 탭의 하위 보기 `단계`(`steps`, `SUBVIEW_STEPS`)다. `crates/hbstudio/src/assembly_tabs.rs`의 `try_show_document`가 모델에 분석이 있는 `.hbt`에만 `create_steps`로 만든다. 고르기는 명령 `hbstudio.editor.view_steps`다. 화면 기준은 [`ux.md` 2.1](../../spec/ux.md#21-대응표-요구)의 "타입 있는 인자 폼" 줄과 [5절](../../spec/ux.md#5-단계-카드와-인자-폼)이다.
- 스냅샷: 서비스 묶음은 `StepsServices`(`Documents`, `Navigator`, `Analysis`)다. 카드는 `DocumentAnalysis`의 `projection`(계획의 투영)과 `script`, 그 판의 `DocumentSnapshot`에서 배경으로 짓는다. 신선도는 `Analysis::now`의 `Now`로 정해 `DerivedState`로 보인다. 모델은 [#hbs_workspace](#hbs_workspace).
- 사건·동작: `StepsEvent::Notice`, `AuthorCard`(구조 편집 단추), `GoToLine`([n줄로 가기] 단추)을 낸다. 공개 동작은 `StepsView::select_line`, `StepsView::move_card`(`MoveDirection`), `StepsView::set_folded`, `StepsView::set_analysis`이고 실패는 `StepsError::Unavailable`이다. 조립은 `crates/hbstudio/src/assembly_tabs.rs`에서 셋을 구독한다: 알림, `schedule_author`, 원문 하위 보기로 돌리기. `crates/hbstudio/src/assembly_live_line.rs`가 `StepsView::set_plan_position`을 부르고, `crates/hbstudio/src/assembly_author.rs`가 `StepsView::frame`의 `card`를 읽는다.

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_workspace`([#hbs_workspace](#hbs_workspace)), `hbs_text`([pure.md](pure.md#hbs_text)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_script`([pure.md](pure.md#hbs_script)), `hbs_plan`([pure.md](pure.md#hbs_plan)), 외부 `gpui`. 시험만: `hbs_testkit`. 쓰는 쪽: `hbstudio`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 모듈 `view`의 공개 항목 전부와 레인 값 셋을 다시 내보낸다 | `create_steps`, `CardLanes`, `WindowLane`, `LaneDrawn` |
| `view.rs` | 뷰의 엔티티, 서비스, 기록, 사건. 분석을 받아 배경에서 카드를 짓고, 접기, 선택, 옮기기, 레인 칸, 계획 재생 자리를 다룬다. Details의 계획 줄과 읽기 줄(`detail_phrase`)은 칸보다 넓은 덩이가 말줄임표로 끝나도 그 줄의 온전한 글을 툴팁에 둔다. 툴팁은 늘 붙는다(판정 J87, 꾸러미 FU3-FIX-B, main `3495a78a`) | `StepsView`, `create_steps`, `StepsServices`, `StepsFrame`, `CardRecord` |
| `rows.rs` | 고정 높이 행을 배경에서 준비한다. 투영의 부분과 풀리지 않은 발견을 카드 행으로, 접기 색인과 트리 원천을 짓는다. 행의 계획 글은 `hbs_plan::words`의 덩이(`Words`)로 짓고(`words::interval`, 창은 `words::window`), 원천(`Source`, `SlotRows`)은 키트 트리에 Rows의 행 높이 `TreeRowHeight::Slot`(1.9 rem)을 답한다(꾸러미 FU3-PLAN, FU3-KIT) | `Built`, `Source`, `FoldKey`, `Row` |
| `slots.rs` | 분석 시점의 문서와 계획으로 슬롯의 원문 줄과 수, 미리보기, 역할별 동작·창·읽기 근거를 미리 모은다. 기한 있는 `wait until`만인 카드의 점선 상자와 역할 행의 표지 줄임은 [hbs_view_steps.md](../../interfaces/hbs_view_steps.md)의 「마무리」가 적는다. 레일은 이 파일의 카드만 그리므로(`local_cards`) 다른 파일의 카드에 닿지 않는다(검토 BB3-UI의 F10, 꾸러미 BB3-FIX-UI, 시험 `fx_lane.rs`의 `a_card_of_another_file_is_not_in_the_rail_and_takes_no_lane`). 슬롯 카드의 길이 칩(`slot_chip`)과 창 레인 없는 슬롯 카드의 미리보기(꾸러미 SLOT-G). | `build`, `Slot`, `RoleRow` |
| `cards.rs` | 고정 높이 슬롯 카드를 `uniform_list`의 가시 범위에 그리고, 레일의 접기·쪽 이동·선택을 처리한다. 카드 사이는 8 DIP(`CARD_GAP`)이고, 기다리는 카드는 그 한계의 점선 상자를 보인다(꾸러미 FU3-PLAN) | `StepsView::cards_view`, `StepsView::card_key` |
| `lanes.rs` | 카드마다 창 레인. 계획 값(앵커, 지연, 길이, 둘레의 반복)만으로 짓고, 모르는 길이는 레인 없이 `모름(이유)` 글로 둔다. 길이와 빗금의 글은 `hbs_plan::words`(`length`, `hatched`)다. step의 슬롯 레인(`SlotLane`: 명목 구간 [0, W], 칩, 시작의 낱말, 끝 읽기와 순서 기대의 줄)도 같은 축에 짓는다(꾸러미 SLOT-G). | `CardLanes`, `WindowLane`, `LaneDrawn`, `SlotLane`, `card_lanes`, `slot_words` |
| `move_card.rs` | 카드 옮기기의 계획. 구조 편집기의 `EditOp::MoveBlock`으로 패치를 받고, 옮긴 줄의 새 식별을 찾는다 | `plan`, `moved_line` |
| `state.rs` | 분석과 `Now`에서 `DerivedState`를 정한다(층의 이유, 투영 오류, 투영 없음) | `state` |

**입구.**

- `StepsServices::new`와 `create_steps`: 탭을 만들 때 조립이 부른다.
- `StepsEvent`, `AuthorCard`, `GoToLine`: 조립이 구독한다.
- `StepsView::set_plan_position`, `StepsView::frame`: 계획 재생과 구조 편집의 카드 줄.
- `DerivedState`(`hbs_workspace`의 것을 다시 내보낸다)와 `StepsFrame`: 시험과 조립이 읽는 기록.

**주의.**

- gate의 `deps`는 `hbs_ui`, `@model`, `@pure_data`다.
- 옮기기는 `hbs_script::edit`의 `MoveBlock`만 쓰고 `Documents::edit`(`EditMerge::NewStep`) 한 번으로 보낸다. 들여쓰기 규칙을 새로 만들지 않는다([계약 5절](../../interfaces/hbs_view_steps.md#5-이동과-키)). 텍스트 층이 현재가 아니면 옮기지 않고 알린다.
- 세대가 둘이다: 분석 교체(`generation`)와 접기 원천(`source_generation`). 늦은 배경 일은 버리고, 바뀐 큰 값은 배경에서 놓는다.
- 남의 선택은 판을 견주지 않고 그 `LineId`로 강조한다. 편집 뒤에도 같은 줄이다(I2, `src/view.rs`의 `follow_selection`).
- render는 카드를 훑지 않는다. 고른 카드의 글은 `Built`의 `card_lines` 색인으로 한 번 찾는다(BB-X-7).
- 상수: `LANE_ROWS`(5, 레인 칸이 한꺼번에 보이는 행), `CHIP_REM`(9, 길이 칩 칸의 너비). 둘 다 `src/view.rs`의 비공개 상수다.
- Timeline의 역할 목록은 키트 `VirtualList::with_lane_rows`(2.4 rem의 행)이고, 역할 이름과 장치 낱말을 쌓은 두 줄의 키트 라벨(`TruncatedLabel::stacked`, 1.25 em)로 그린다. FU3-PLAN이 둔 장치 낱말의 우회 상자(`DEVICE_LINE`)는 키트의 줄 상자가 고쳐져 FU3-KIT이 거뒀다. 역할 이름은 코드 글꼴을 라벨 크기로 그린다(`TruncatedLabel::code_label`, 견본 `.tl-lane .rn`의 `--lbl`. 앞에는 내용 글꼴 크기의 `code`였다. 꾸러미 FU3-FIX-B, main `3495a78a`, 판정 J80의 2).
- `src/state.rs`는 `crates/hbs_view_diagram/src/state.rs`와 같은 꼴의 함수를 따로 갖는다(투영 오류의 글만 다르다). 상태 규칙을 고치면 두 곳을 본다.
- 이 크레이트에는 fixture 모듈이 없다. 기능 `fixtures`는 하위 크레이트의 fixture를 켜기만 한다.

**시험.** 통합 시험 실행 파일은 `tests/hbs_view_steps.rs` 하나이고 기능 `fixtures` 없이는 `compile_error`다.

- `tests/support/`: 창 없는 시험 틀. `hbs_testkit::scratch_dir`에 문서를 쓰고 진짜 모델로 연다. `tests.rs`는 틀 자체의 시험이다.
- `tests/surface/`: 생성자가 문서와 서비스 손잡이를 지키는지, 기록의 복제가 싼지.
- `tests/steps/`: 계약 [6절](../../interfaces/hbs_view_steps.md#6-사례와-시험-자리)의 C1~C13. `tests/steps/mod.rs`(투영, 반복, 건너뜀)와 모듈 `moves`(손 기대 바이트, BOM과 CRLF 보존, 되돌리기 한 번), `selection`(신선도, 제 선택과 남의 선택), `fx_lane`(창 레인, 소속 바뀐 줄. 꾸러미 FU3-PLAN·FU3-KIT의 `the_details_of_a_window_under_an_action_say_where_its_end_counts_from`, `the_cards_of_the_rail_stand_eight_dip_apart`, `a_waiting_card_shows_the_dashed_box_of_its_limit`, `the_device_word_under_the_last_role_keeps_its_descenders`, `the_rows_of_a_slot_are_the_mock_s_row_height`), `fx_ui2e`(`GoToLine`), `fx_ui1b`, `fx_ask2`, `bb_fg`, `layer`(셋째 층이 돌지 않은 분석의 `StepsFrame::layer`가 창의 언어로 다시 지어지고, 앞 층이 돌지 않았거나 분석이 없으면 없음. 꾸러미 FU-GA, main `2dbda47`). 꾸러미 SLOT-G의 `slot_g.rs`(슬롯 칩, 슬롯 레인, 격자와 끝 읽기의 표식, `slot` 줄 행과 순서 기대의 자리).
- `src/rows.rs`와 `src/lanes.rs`에 단위 시험이 있다(창의 끝 T와 앵커와 모르는 길이의 행 글 `prepared_window_labels_keep_endpoint_anchor_and_unknown_reason`, 두 언어의 레인 글).
- fixture: `hbs_workspace::fixtures::projection`의 손 투영.
- 고친 뒤: `.\tools\cargo.ps1 test -p hbs_view_steps --all-features`, 하류는 `.\tools\cargo.ps1 test -p hbstudio --all-features`(`crates/hbstudio/tests/`의 모듈 `stage3`, `fx_lane`, `fx_ui2e`, `fx_replay`).

## hbs_view_diagram

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_diagram` | UI | 없음 | [hbs_view_diagram.md](../../interfaces/hbs_view_diagram.md) | 패널 하나에 하나. 이 크레이트는 한 테스트 문서의 정적 계획 다이어그램이다 | 파일 6개, 2841줄 |

**자리와 자료.**

- 자리: 문서 탭의 하위 보기 `다이어그램`(`diagram`, `SUBVIEW_DIAGRAM`)이다. `crates/hbstudio/src/assembly_tabs.rs`의 `try_show_document`가 모델에 분석이 있는 `.hbt`에만 `create_diagram`으로 만든다. 고르기는 명령 `hbstudio.editor.view_diagram`이다. 사슬과 타임라인이 같은 가상 목록의 한 행을 공유한다. 접힘과 선택은 같은 행을 따르고, 상세는 Selected에서 본다. 화면 기준은 [`ux.md` 2.1](../../spec/ux.md#21-대응표-요구)의 "다이어그램" 줄과 [6절](../../spec/ux.md#6-다이어그램과-타임라인)이다.
- 스냅샷: 서비스 묶음은 `DiagramServices`(`Documents`, `Navigator`, `Analysis`)다. 사슬과 표지는 `DocumentAnalysis`의 `projection`과 그 판의 `DocumentSnapshot`에서 배경으로 짓고, 신선도는 `Analysis::now`의 `Now`로 정한다. 모델은 [#hbs_workspace](#hbs_workspace).
- 사건·동작: 사건을 내지 않는다(`EventEmitter`가 없다). 다른 뷰와는 `Navigator::select`로 공유 선택을 내고 받기만 한다. 공개 동작은 `DiagramView::select_line`, `DiagramView::set_folded`, `DiagramView::set_analysis`이고 실패는 `DiagramError::Unavailable`이다. 조립은 `crates/hbstudio/src/assembly_live_line.rs`에서 `DiagramView::set_plan_position`을 부르고, `Assembly::diagram_view`로 뷰를 내준다.

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_workspace`([#hbs_workspace](#hbs_workspace)), `hbs_plan`([pure.md](pure.md#hbs_plan)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_text`([pure.md](pure.md#hbs_text)), 외부 `gpui`. 시험만: 없음. 쓰는 쪽: `hbstudio`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 모듈 `timeline`과 `view`의 공개 항목을 모두 다시 내보낸다 | `create_diagram`, `TIMELINE` |
| `view.rs` | 뷰의 엔티티, 서비스, 기록. 분석을 받아 배경에서 배치를 짓고, 가상 목록에 사슬·표지·시간 축을 함께 그리며, 선택과 접기와 계획 재생 자리를 다룬다. 칸보다 넓은 덩이가 말줄임표로 끝나도 온전한 글이 툴팁에 있다: Selected의 표지마다 그 표지의 글, 머리 띠는 축의 글(`axis_caption`). 툴팁은 늘 붙는다(판정 J87, 꾸러미 FU3-FIX-B, main `3495a78a`) | `DiagramView`, `create_diagram`, `DiagramServices`, `DiagramFrame`, `ChainRecord`, `MarkRecord` |
| `layout.rs` | 투영에서 사슬의 노드와 표지, 자원 레인의 끝, 타임라인의 축 하나를 짓고(`Layout`), 접힘에 맞춰 보이는 행을 고른다(`Visible`, 키트 트리의 원천). step의 `slot` 줄은 명목 막대(`SlotBar`)와 그 아래 줄의 행이다(꾸러미 SLOT-G). | `Layout::build`, `Visible::build` |
| `drawing.rs` | 짧은 표지와 상세 근거, 상대 축의 양 끝과 원점, 지령·응답 빗금과 조건 대기의 상한 점선 및 범례를 그린다. 표지와 축의 글은 `hbs_plan::words`의 덩이(`Words`)로 짓는다: 창은 `words::window`, 그 밖의 표지는 `words::interval`, 자원 레인의 머리는 `words::anchored`, 빗금은 `words::hatched`, 범례의 빗금 곁 글은 `words::command_to_response`, 조건 대기의 한계는 한 덩이 `최대 {길이} 대기`(꾸러미 FU3-PLAN, FU3-KIT). 슬롯의 명목 막대(테두리, 격자의 잇는 표식), 끝 읽기의 표식, 범례 `슬롯 (명목)`(꾸러미 SLOT-G). | `mark_element`, `mark_label`, `interval_words`, `axis_ruler`, `axis_words`, `axis_caption`, `legend` |
| `timeline.rs` | 표지 종류와 그 대상 낱말의 표, 계획 구간과 기준점. 구간의 위치·시계 낱말은 `hbs_plan::words`의 `POSITION`, `RELATIVE`다. 슬롯의 표지 `SlotBar`, `SlotMark`, 기준 `SlotStart`(꾸러미 SLOT-G). | `MarkKind`, `TIMELINE`, `SlotMark`, `PlanInterval`, `PlanInterval::position`, `PlanInterval::clock`, `PlanAnchor` |
| `state.rs` | 분석과 `Now`에서 `DerivedState`를 정한다 | `state` |

**입구.**

- `DiagramServices::new`와 `create_diagram`: 탭을 만들 때 조립이 부른다.
- `DiagramView::set_plan_position`, `DiagramView::frame`: 계획 재생의 자리와 시험이 읽는 기록.
- `TIMELINE`, `MarkKind`, `PlanInterval`: 표지와 구간의 낱말. 앞에 `hbs_workspace`에서 다시 내보내던 `PLAN_POSITION`, `PLAN_CLOCK`은 없어졌고, 위치와 시계의 낱말은 `hbs_plan::words`의 `POSITION`, `RELATIVE`다(꾸러미 FU3-KIT, main `06c6379`).

**주의.**

- gate의 `deps`는 `hbs_ui`, `@model`, `@pure_data`다.
- 3단계 다이어그램은 정적 계획만 그린다. 실행 중 위치, 측정, 기록을 겹치지 않고 실행 기록의 시각을 계획 길이로 바꾸지 않는다([계약 2절](../../interfaces/hbs_view_diagram.md#2-계획과-기준점), I5).
- 이 크레이트의 `PlanAnchor`는 크레이트 안의 타입이다. 기준점의 낱말은 `PlanAnchor::word`가 `hbs_schema`의 `StatusWord`로 주고, 창의 기준은 `hbs_plan::words::window_anchor`가 준다(`hbs_workspace::PlanAnchor`는 꾸러미 FU3-KIT가 없앴다).
- 축은 하나다. 알려진 길이만 놓고, 가장 긴 것이 가장 짧은 것의 50배를 넘으면 로그 축이다([계약 2.1](../../interfaces/hbs_view_diagram.md#21-축의-규칙-꾸러미-fx-lane-fr-uxa-14)). 트랙은 행의 사슬 칸(행 폭의 0.42) 뒤에 남는 폭이고, 자리는 키트 `hbs_ui::lane::TRACK`의 눈금으로 센다. 모르는 길이는 그리지 않고 0으로 채우지 않는다.
- 세대가 둘이다: 분석 교체(`generation`)와 접힘의 다시 놓기(`drawing_generation`). 늦은 배경 일과 앞 배치는 배경에서 놓는다. render는 배치를 짓지 않는다.
- `src/state.rs`는 `crates/hbs_view_steps/src/state.rs`와 같은 꼴이다(투영 오류의 글만 다르다).

**시험.** 통합 시험 실행 파일은 `tests/hbs_view_diagram.rs` 하나이고 기능 `fixtures` 없이는 `compile_error`다.

- `tests/support/`: 창 없는 시험 틀. 저장소의 `fixtures/s2/example`과 `packs`를 읽기만 하고 진짜 `Documents`, `Analysis`로 연다.
- `tests/surface/`: 받은 서비스와 문서를 지키는지(`tests/surface/mod.rs`), 표지마다 `ux.md` 6절의 손 사본(모듈 `tables`), 창 없는 창에서 캔버스가 양의 영역을 그리는지(모듈 `canvas`).
- `tests/diagram/`: 손 투영으로 눈금, 창, 지연, 유지, `always`와 `never`, 기준점, 펴기와 접기, 백만 회 반복, 겹치는 자원, 선택(`tests/diagram/mod.rs`. 고른 표지와 범례가 계획의 창 글을 그리는지 `selected_marks_and_the_legend_draw_the_plan_s_window_words`, 꾸러미 FU3-PLAN), 축 하나(모듈 `fx_lane`), 사람의 줄(모듈 `fx_ask2`). 꾸러미 SLOT-G의 `slot_g.rs`(슬롯의 명목 막대, 순서 기대와 끝 읽기의 자리).
- `src/drawing.rs`에 축 글의 두 언어 단위 시험이 있다. `tests/surface/tables.rs`는 위치·시계 낱말이 `ux.md` 3절과 같은지도 본다.
- fixture: `hbs_workspace::fixtures::projection`, `hbs_schema::fixtures`, `fixtures/s2/example`.
- 고친 뒤: `.\tools\cargo.ps1 test -p hbs_view_diagram --all-features`, 하류는 `.\tools\cargo.ps1 test -p hbstudio --all-features`(`crates/hbstudio/tests/`의 모듈 `stage3`, `fx_lane`, `fx_replay`, `lang`).

## hbs_view_explorer

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_explorer` | UI | 없음 | [hbs_view_explorer.md](../../interfaces/hbs_view_explorer.md) | 패널 하나에 하나. 이 크레이트는 패널 `탐색`이다 | 파일 5개, 2224줄 |

**자리와 자료.**

- 자리: dock 왼쪽의 등록 패널 `탐색`(`EXPLORER_TITLE`)이다. `crates/hbstudio/src/assembly_register.rs`의 `registry`가 `EXPLORER_PANEL`(`hbstudio.panel.explorer`)로 `Region::Left`에 등록하고 공장에서 `create_explorer`를 부른다. 보이기는 명령 `hbstudio.show.explorer`다. Tests는 선언별 구역과 파일을 키트 트리로 그린다. Folders에서 태그 거르기 칸과 폴더 트리를 보인다. 화면 기준은 [`ux.md` 2.1](../../spec/ux.md#21-대응표-요구)의 "탐색" 줄과 [2.1.3](../../spec/ux.md#213-탐색-2단계)이다.
- 스냅샷: 서비스 묶음은 `ExplorerServices`(공개 필드 `project`, `navigator`)다. 그리는 자료는 `hbs_workspace::Project`의 `ProjectState`와 그 안의 `ProjectSnapshot`(항목, 파일 종류, 테스트 색인, 저장 안 된 항목)이다. 만들 때 `Project::state`를 읽고 그 뒤로는 `ProjectEvent::Changed`를 따른다. 모델은 [#hbs_workspace](#hbs_workspace).
- 사건·동작: `ExplorerEvent::FilterRejected`와 `ExplorerEvent::RenderFailed`만 낸다. 조립은 `crates/hbstudio/src/assembly_window.rs`의 `open_main_window`에서 알림으로 받는다. 행의 활성은 사건이 아니라 `Navigator::go_to`에 주는 `NavRequest`다(파일과 링크는 `NavTarget::Start`, 테스트는 `NavTarget::Test`). 조립이 `crates/hbstudio/src/assembly.rs`의 `NavigatorEvent::Requested`에서 연다. 공개 설정자는 `ExplorerView::set_tag_filter`와 `ExplorerView::set_project_state`다.

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_workspace`([#hbs_workspace](#hbs_workspace)), 외부 `gpui`. 시험만: `hbs_testkit`. 쓰는 쪽: `hbstudio`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 공개 표면을 다시 내보낸다 | `create_explorer`, `visible_rows` |
| `view.rs` | 뷰의 엔티티, 서비스, 상태, 기록, 사건. 스냅샷, 펼침, 거르기가 바뀔 때 배경에서 행과 원천을 짓고, 끝난 것을 트리에 준다. 활성을 이동 요청으로 바꾼다. 폴더 보기의 뿌리 행도 키트 트리의 펼침표와 아이콘 크기를 쓴다(꾸러미 FU3-UI) | `ExplorerView`, `ExplorerServices`, `ExplorerFrame`, `ExplorerEvent`, `ExplorerState` |
| `rows.rs` | Tests의 네 구역(넷째는 실행 묶음: 이름과 항목 수, 읽지 못한 묶음은 경고. 꾸러미 SUITE-G)과 개수, 저장된 그룹·선언 줄, 프로필 오류와 Folders의 디렉터리 행. 벤치 파일 행 아래의 로컬 층 `이 PC` 행과 공용 층 없는 로컬 층의 `Warning` 행(꾸러미 LB-G). 스냅샷, 프로필 선택, 펼침 셋과 태그 필터에서 만든다 | `script_rows`, `visible_rows`, `ExplorerRow`, `ExplorerRowKind`, `ExpandedSet`, `TagFilter` |
| `source.rs` | 끝난 행 묶음 하나 위의 키트 트리 원천. 식별, 식별 표, 부모 표를 한 번에 짓고 답은 찾기만 한다 | `ExplorerSource` |
| `marks.rs` | 테스트 행의 마지막 판정과 행의 동작(`ux.md` 2.1.3, 꾸러미 UXR-TEST). 판정은 조립이 준 것을 놓기만 한다 | `TestMarks`, `TestMark`, `RowAction`, `RowTarget` |
| `search.rs` | 아래 영역의 「찾기」 패널(`ux.md` 4.9, 꾸러미 UXR-NAV): `hbs_workspace::ProjectSearch`의 결과 하나를 파일 행과 줄 행으로 보인다 | `SearchView`, `SearchServices`, `SearchViewEvent`, `SEARCH_LINE_LABEL_MAX` |
| `strings.rs` | 사용자가 보는 고정 문구와, 내용을 모르는 행의 메모를 짓는 함수 셋 | `EXPLORER_TITLE`, `EXPLORER_SCANNING`, `failure_note`, `issue_note`, `open_error_note` |

**입구.**

- `create_explorer`와 `ExplorerServices`: 조립의 패널 공장.
- `ExplorerView::expand_entry`는 장면 준비에서 태그 필터가 비었을 때, 현재 보이는 폴더나 펼칠 수 있는 파일을 프로젝트 상대 경로로 찾아 트리와 같은 비동기 펼침을 요청한다. 해당 행을 찾지 못하면 `false`를 돌려준다.
- `ExplorerEvent`: 조립이 알림으로 받는다.
- `EXPLORER_TITLE`, `EXPLORER_TRUNCATED`, `EXPLORER_UNREADABLE`: 조립의 등록과 고정 글(`crates/hbstudio/src/assembly_register.rs`). `open_error_note`, `EXPLORER_SCANNING`, `EXPLORER_TAGS_UNKNOWN`: 조작 통로의 보기 답(`crates/hbstudio/src/assembly_operate_look.rs`).

**주의.**

- gate의 `deps`는 `hbs_ui`, `@model`, `@pure_data`이지만 실제로는 `hbs_workspace`만 쓴다.
- 탐색은 아무것도 열지 않고, 폴더를 훑거나 파일을 읽지 않는다(`Project`의 일). 공유 선택을 놓지도 듣지도 않아 `Navigator::new_tag`를 받지 않는다.
- 행은 배경에서 짓고(`visible_rows`, `ExplorerSource::new`) 그 셋이 그대로일 때만 트리에 준다. 아니면 버리고 `dropped`를 센다(I3). 앞 원천과 앞 상태는 배경에서 놓는다. render는 짓지도 견주지도 않는다([계약 49.6](../../interfaces/hbs_view_explorer.md#496-행-원천과-비용)).
- 행의 식별은 스냅샷 세대, 항목 번호, 테스트 번호로 짓는다(`{generation}.{entry}.{test}`). 경로의 글로 짓지 않는다. 그래서 다시 훑으면 선택이 사라진다.
- 고정 문구의 손 사본은 `crates/hbs_view_explorer/tests/surface/strings.rs`에 있다. 상수를 바꾸면 그 사본과 계약의 문구 표가 함께 걸린다.
- `ExplorerView::set_project_state`는 시험이 손 상태를 주는 자리다. 조립은 부르지 않는다.
- `failure_note`, `issue_note`, `open_error_note`, `visible_rows`는 모두 첫 인자로 `hbs_ui::UiLanguage`를 받는다.

**시험.** 통합 시험 실행 파일은 `tests/hbs_view_explorer.rs` 하나다. 이 크레이트에는 기능 `fixtures`가 없다.

- `tests/support/`: 창 없는 시험 틀(`ExplorerHarness`: 진짜 `Documents`, `Project`, `Navigator`. `TreeHarness`: 키트 트리만 연 창), 계약 27의 만든 프로젝트를 쓰는 스크래치 폴더, 디스크 없이 짓는 넓은 스냅샷. `tests.rs`는 틀 자체의 시험이다.
- `tests/surface/`: 문구의 사본 시험과 근거 시험(모듈 `strings`), `ExpandedSet`과 `TagFilter`(모듈 `values`), 행 원천(모듈 `source`), 생성자와 설정자와 포커스(모듈 `view`).
- `tests/explorer/`: 계약 [49.12](../../interfaces/hbs_view_explorer.md#4912-fixture-시험-대상-사례-목록)의 사례 목록. 모듈 `rows`, `notes`, `states`, `activate`, `filter`, `cost`(항목 5만), `selection`, `unsaved`.
- fixture: `hbs_workspace::fixtures`의 `PROJECT_FILES`, `PROJECT_EMPTY_FOLDERS`, `PROJECT_ROOT`, `snapshot_small`.
- 고친 뒤: `.\tools\cargo.ps1 test -p hbs_view_explorer --all-features`, 하류는 `.\tools\cargo.ps1 test -p hbstudio --all-features`(`crates/hbstudio/tests/`의 모듈 `start`, `finder`, `stage3`).

## hbs_view_command

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_command` | UI | 없음 | [hbs_view_command.md](../../interfaces/hbs_view_command.md) | 패널 하나에 하나(UI 줄의 뷰). 이 크레이트는 오른쪽 `명령` 패널과 구조 편집 대화 상자 | 파일 8개, 3570줄 |

**자리와 자료.**

- 자리: dock 오른쪽의 등록 패널 `PANEL_COMMAND`(`hbstudio.panel.command`, `Region::Right`). `crates/hbstudio/src/assembly_register.rs`의 `registry`가 분석 모델이 있을 때만 등록한다. `COMMAND_SHOW_COMMAND`(`hbstudio.show.command`)가 앞으로 꺼낸다. 같은 크레이트의 `AuthorDialog`는 셸의 대화 상자 층이다: `crates/hbstudio/src/assembly_author.rs`의 `Assembly::open_author`가 명령 `hbstudio.scenario.author`로 `open_dialog`에 넘긴다. 화면 규칙은 [`ux.md` 2.1](../../spec/ux.md#21-대응표-요구)의 타입 있는 인자 폼 줄과 [5절](../../spec/ux.md#5-단계-카드와-인자-폼).
- 스냅샷: 서비스 묶음 `CommandServices`(`Documents`, `Navigator`, `Analysis`). 패널은 활성 탭이 아니라 `Navigator::selection`을 따른다. 그 문서의 `Analysis::snapshot`(`DocumentAnalysis`)과 `Analysis::now`(`Now`)로 신선도를 정하고, `Analysis::form`으로 `FormRequest`를 내고 `AnalysisEvent::Form`의 `FormAnswer`(안의 `hbs_plan` 폼 답과 `FormHelp`)를 받는다. 판은 `Documents::snapshot`과 견준다. 모델은 [#hbs_workspace](#hbs_workspace).
- 사건·동작: `CommandEvent::Notice` 하나를 낸다. 조립은 `crates/hbstudio/src/assembly_window.rs`의 `Assembly::open_main_window`에서 구독해 경고 알림으로 보인다. 원문 편집은 사건이 아니라 `Documents::edit`(`EditMerge::NewStep`) 한 번이다. `AuthorDialog`는 `AuthorClosed`를 내고 `Assembly::open_author`의 구독이 셸의 `close_dialog`로 닫는다.

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_workspace`([#hbs_workspace](#hbs_workspace)), `hbs_text`([pure.md](pure.md#hbs_text)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_script`([pure.md](pure.md#hbs_script)), `hbs_plan`([pure.md](pure.md#hbs_plan)), `hbs_catalog`([pure.md](pure.md#hbs_catalog)), `hbs_bench`([pure.md](pure.md#hbs_bench)), 외부 `gpui`. 시험만: `hbs_testkit`. 쓰는 쪽: `hbstudio`([#hbstudio](#hbstudio)).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 모듈을 묶고 `view`와 `author`의 공개 타입을 다시 내보낸다. 창의 언어를 모델의 언어로 바꾼다 | `AuthorDialog`, `AuthorClosed`, `model_language` |
| `view.rs` | 패널 엔티티. 서비스 묶음과 공개 기록 타입, 선택을 따라 폼을 묻고 맞는 답만 받는 길(요청·전체 키·줄), 문서와 분석 사건의 처리, render. 패널의 안쪽 여백은 위아래 12, 좌우 14 DIP다(꾸러미 FU3-UI, 시험 `tests/form/state.rs`의 `the_panel_keeps_the_mocks_padding`) | `CommandServices`, `create_command`, `CommandView`, `CommandFrame`, `CommandTarget`, `FieldRecord`, `FieldKind`, `FieldState`, `RangeNote`, `CommandEvent`, `CommandError` |
| `interaction.rs` | 칸의 입력과 적용. 바뀐 글을 차례로 쌓아 배경에서 미리보기를 짓고, 적용은 미리보기 패치로 `Documents::edit`을 한 번 부른다. 보이는 행에만 키트 `TextInput`을 만들고 그리지 않은 행의 입력은 걷는다 | `CommandView::set_field`, `CommandView::apply_field`, `Change`, `Mounted` |
| `editing.rs` | 한 칸의 값 검사와 미리보기 패치. 원문 값 하나인지, 선언 타입과 범위와 DUT 한계, 시간의 ns 정수배, 제목의 되읽기를 본 뒤 `hbs_script::edit`이 패치 하나를 내는지 본다. 문법은 다시 쓰지 않고 짧은 `.hbt` 글을 `hbs_script::parse`에 읽힌다. 따르는 칸(`quantity`, `like:<a>`)은 단위 표의 양 하나를 받는다(꾸러미 CALC-G) | `preview`, `check_value`, `out_of_range`, `title_reads_back` |
| `rows.rs` | 폼 답에서 칸 기록과 화면 행(도움말, 메타데이터, 키워드 줄, 입력, 미리보기, 발견)을 짓는다. 배경 실행기에서 불린다. 출력 구역과 코드 명령의 머리 종류(꾸러미 CALC-G) | `Row`, `fields`, `diagnose`, `build`, `keyword_field_label` |
| `display.rs` | 선언된 값의 표시 글(심각도, 값, 타입, 한계, 효과). 해석과 계산은 없다. 단위 시험 하나. 꾸러미 CALC-G가 출력의 글(`output`)과 따르는 칸(`follows`), 효과 없음의 글을 더했다 | `severity`, `value_type`, `limit`, `effects` |
| `state.rs` | 분석과 `Now`에서 패널의 파생 상태(`찾는 중`, `낡음`, `쓸 수 없음(이유)`, 현재)를 정한다 | `state` |
| `author.rs` | 구조 편집 대화 상자. 할 일 → 선언 → 칸 → 미리보기의 화면, 키트 `Picker`와 `TextInput`, 배경에서 고를 목록과 편집 계획을 짓고 `Documents::edit`으로 적용한다. 원문 뷰, 카드, 팔레트가 함께 쓴다 | `AuthorDialog`, `AuthorClosed`, `AuthorDialog::buttons` |

**입구.** `create_command`과 `CommandServices::new`(조립의 `registry`가 부른다). `CommandEvent`(조립이 구독한다). `AuthorDialog::new`과 `AuthorClosed`(`crates/hbstudio/src/assembly_author.rs`). 시험이 패널을 모는 표면은 `CommandView::expect_form`, `CommandView::set_form`, `CommandView::set_analysis`, `CommandView::set_field`, `CommandView::apply_field`, `CommandView::input`, `CommandView::frame`이다([계약 2절](../../interfaces/hbs_view_command.md#2-공개-표면)).

**주의.**

- render는 준비된 기록만 읽는다. 칸과 행은 `cx.background_spawn`에서 짓고 `generation`이 바뀌었으면 결과를 버린다. 옛 `Arc`도 배경에서 놓는다.
- 답은 요청, 분석 키 전체, 줄이 모두 맞고 낡지 않을 때만 받는다(`set_form`). 적용은 같은 조건에 미리보기가 준비돼 있어야 하고 조합 중이면 거절한다. 거절은 `CommandEvent::Notice` 한 번이다.
- 값의 검사는 `hbs_catalog::read_typed_value`, 원문 토큰과 패치는 `hbs_script`의 공개 표면을 쓴다. 뷰에 파서를 다시 쓰지 않는다([계약 4절](../../interfaces/hbs_view_command.md#4-칸과-편집)).
- 같은 줄의 새 폼(값을 적용한 뒤)은 입력 엔티티와 포커스를 남긴다(`invalidate_keeping`). 다른 줄이나 문서면 입력을 새로 만든다.
- 칸 입력의 tab 번호는 패널의 `tab_index`에 1과 칸 번호의 두 배를 더한 것이고, 그 적용 단추는 하나 뒤다(`row`).
- gate: `tools/policy/layers.json`에서 이 크레이트의 `deps`는 `hbs_ui`, `@model`, `@pure_data`이고, `api`는 모든 크레이트(`*`)의 `spawn`, `ffi`, `device`, `no-window-control`, `end-recorded-cli-only`가 걸린다.

**시험.** 통합 시험 하나 `crates/hbs_view_command/tests/hbs_view_command.rs`. `fixtures` 기능 없이는 `compile_error!`이다.

- `crates/hbs_view_command/tests/form/`: 계약 6절의 사례. `editing.rs`는 E1~E7(토큰 편집, 거절, DUT 한계, 0 아래 값, 발견, 키보드 적용, 언어), `values.rs`는 F1·F2·F7(손 폼, 원문·참조 토큰, 큰 스키마), `state.rs`는 F4·F5(답의 순서, 신선도, 실패, 선택), `ime.rs`는 F6(한글 조합).
- `crates/hbs_view_command/tests/support/`: 창 없는 하네스. `hbs_testkit::scratch_dir`의 실제 문서 바이트와 실제 `Documents`, `Navigator`, `Analysis`를 쓴다. `crates/hbs_view_command/tests/support/tests.rs`가 하네스를 본다.
- `crates/hbs_view_command/tests/surface/`: 생성이 서비스 손잡이를 지키고 `frame`이 싼 사본인지.
- 자료: `hbs_workspace::fixtures::projection`의 손 폼 답, `hbs_script::fixtures`의 글, `fixtures/s2/checks/`의 `.hbt`.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_view_command --all-features`. 하류는 `hbstudio`의 `crates/hbstudio/tests/fx_auth/value_form.rs`, `crates/hbstudio/tests/fx_ask2/value_form.rs`, `crates/hbstudio/tests/fx_ui1/author.rs`, `crates/hbstudio/tests/fx_ui1b/author.rs`(`.\tools\cargo.ps1 test -p hbstudio --all-features`).

## hbs_view_problems

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_problems` | UI | 없음 | [hbs_view_problems.md](../../interfaces/hbs_view_problems.md) | 패널 하나에 하나(UI 줄의 뷰). 이 크레이트는 아래 `문제` 패널 | 파일 7개, 2406줄 |

**자리와 자료.**

- 자리: dock 아래의 등록 패널 `PANEL_PROBLEMS`(`hbstudio.panel.problems`, `Region::Bottom`). `crates/hbstudio/src/assembly_register.rs`의 `registry`가 분석 모델이 있을 때만 등록한다. `hbs_shell::PROBLEMS_SHOW`와 `crates/hbstudio/src/assembly_problems.rs`의 `COMMAND_PROBLEMS_CHECK_PROJECT`(`hbstudio.problems.check_project`)가 앞으로 꺼낸다. 화면 규칙은 [`ux.md` 2.1](../../spec/ux.md#21-대응표-요구)의 문제 줄과 [4.8절](../../spec/ux.md#48-완성-진단-outline-2단계).
- 스냅샷: 서비스 묶음 `ProblemsServices`(`Documents`, `Navigator`, `Analysis`). 범위 `열린 문서`는 열린 문서마다 `Documents::snapshot`의 `DocumentSnapshot`, `Analysis::snapshot`의 `DocumentAnalysis`, `Analysis::now`, `Analysis::unsaved_inputs`에서 짓는다. 범위 `프로젝트`는 `Analysis::project_check`가 준 `ProjectCheck`의 `ProjectCheckSnapshot`(그 안의 `ProjectCheckReport`)에서 짓는다. 모델은 [#hbs_workspace](#hbs_workspace).
- 사건·동작: `EventEmitter`가 없다. 받는 사건은 `AnalysisEvent`(`Updated`, `UnsavedInputs`, `Stale`), `DocumentEvent`(`Opened`, `Changed`, `Closed`), `ProjectCheckEvent::Changed`, `NavLineEvent::Answered`, 두 나무의 `TreeEvent::Activated`다. 내는 동작은 `Navigator::go_to`(`NavTarget::Range`), `Navigator::request_line`, `ProjectCheck::check`다. 조립은 `Assembly::project_check_command`에서 `ProblemsView::check_project`를 부르고, 거절은 알림으로 보인다.

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_workspace`([#hbs_workspace](#hbs_workspace)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_text`([pure.md](pure.md#hbs_text)), 외부 `gpui`. 시험만: 없음. 쓰는 쪽: `hbstudio`([#hbstudio](#hbstudio)).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 모듈을 묶고 `labels`, `project_labels`, `view`를 다시 내보낸다 | |
| `labels.rs` | 범위 머리, 검사 층, 심각도의 고정 표(두 언어와 아이콘)와 그 이름 함수. `layer_reason_text_in`을 다시 내보낸다 | `OPEN_DOCUMENTS`, `LAYERS`, `SEVERITIES`, `layer_reason_text_in` |
| `project_labels.rs` | 프로젝트 범위의 글. 머리, 입력 세대, 뺀 파일의 줄, 읽은 글, 상한과 잘린 훑기, 읽지 못한 파일, 검사를 시작하지 않은 이유 | `project_header_in`, `project_generations_in`, `left_out_text_in`, `project_refusal_reason_in`, `project_refusal_text_in`, `PROJECT_NO_FOLDER`, `PROJECT_SCANNING` |
| `rows.rs` | 열린 문서 범위의 행. 문서마다 머리 하나, 층 요약 셋, 위치순 발견이고 키트 나무의 `TreeSource`다. 머리는 경로와 발견 수(전체 경로는 툴팁), 층 요약은 `{층} · {수}`(낡으면 ` · 낡음`, 전문 `{층}: 문제 n, … · {현재\|낡음}`은 툴팁), 발견은 흐린 칸 `{줄}:{칸}`과 `{메시지}`(낡으면 ` · 낡음`)다. 현재 층은 신선도 낱말과 아이콘을 생략하고, 발견 없는 낡은 층은 `Refresh` 아이콘이다(`layer_icon`). 발견을 글에 놓는 `place`, 발견 행의 글 `FindingRow`(`cells`, `tooltip`)는 프로젝트 행도 쓴다. 프로젝트 행의 층 요약 글은 `layer_row_text`다: `layer_text`의 전문에서 현재 층의 신선도 낱말을 뺀다(꾸러미 FU3-FIX-B, main `3495a78a`) | `Input`, `Rows`, `place`, `layer_records`, `layer_text`, `layer_row_text`, `layer_icon`, `FindingRow` |
| `filter.rs` | 패널의 거르개(꾸러미 UXR-FLOW): 보일 심각도와 글. 발견 행만 감추고 파일 머리와 층 요약은 남긴다 | `ProblemFilter`, `filter_line_in` |
| `project_rows.rs` | 프로젝트 범위의 행. 넘은 사실의 줄, 파일마다 경로 행, 읽은 파일의 층 요약 셋, 발견. 층 요약의 글은 `layer_row_text`(`{층}: 문제 n, …`)이고 현재 층에는 `· 현재`가 없다. 낡은 층만 ` · 낡음`이 붙는다. 열린 문서 범위와 같은 규칙이다(`ux.md` 3절, 판정 J81의 1, 꾸러미 FU3-FIX-B, main `3495a78a`. 앞에는 `layer_text`의 전문이라 `· 현재`까지 실었다). 파일마다 검사한 글을 쥔다 | `ProjectRows`, `ProjectRows::finding`, `ProjectRows::text` |
| `view.rs` | 패널 엔티티. 서비스 묶음과 공개 기록 타입, 두 범위와 그 나무, 배경 준비, 위치로 가기, 프로젝트 검사 부르기, render | `ProblemsServices`, `create_problems`, `ProblemsView`, `ProblemsFrame`, `ProjectFrame`, `FileGroupRecord`, `ProblemRecord`, `ProjectFileRecord`, `LayerRecord`, `ProblemsScope`, `ProblemsError` |
| `fixtures/` | `mod.rs` 하나. 이름과 달리 `#[cfg(test)]` 단위 시험이다: 판이 바뀐 글에서 옛 발견을 놓지 않는다, 그룹 머리와 툴팁이 저장된 입력의 이름을 한 번 지은 것으로 쓴다, 넘은 입력 한도의 글이 창의 언어다 | `outdated_findings_are_not_located_in_a_shorter_revision`, `group_header_and_tooltip_reuse_the_saved_input_names` |

**입구.** `create_problems`과 `ProblemsServices::new`(조립의 `registry`). `ProblemsView::check_project`(조립의 팔레트 명령). 공개 글 함수와 표는 조립도 쓴다: `LAYERS`, `project_refusal_text_in`, `not_read_text_in`, `over_limit_text_in`(`crates/hbstudio/src/assembly_operate_check.rs`), `PROJECT_NO_FOLDER`, `PROJECT_SCANNING`, `project_refusal_reason_in`(`crates/hbstudio/src/assembly_register.rs`). 시험이 모는 표면은 `ProblemsView::set_analysis`, `ProblemsView::go_to`, `ProblemsView::go_to_project`, `ProblemsView::set_scope`, `ProblemsView::frame`이다.

**주의.**

- 행은 배경에서 짓는다(`Rows::new`, `ProjectRows::new`). 범위마다 `generation`이 있어 늦은 결과는 버린다. 새 행이 올 때까지 보이던 행은 `낡음`과 함께 남는다(FR-UXA-49).
- 행의 자리 계산(`locate`)과 행 id를 발견으로 되읽는 `finding`이 짝이다. 열린 문서는 파일마다 머리 하나, 층 요약 셋, 발견 수만큼의 행이다(`4 + file.rows.len()`). 프로젝트는 넘은 사실의 줄들 뒤에 파일마다 경로 행 하나, 읽은 파일이면 층 요약 셋, 발견 수만큼의 행이다. 배치를 바꾸면 둘을 함께 고친다.
- `Input::group`은 `place`의 실패를 `?`로 올린다. 발견 하나의 자리를 읽지 못하면 그 준비 전체가 `쓸 수 없음(이유)`가 된다.
- 두 범위의 행은 섞지 않는다. 숨긴 범위의 기록 `painted`는 비었다. `Focusable`은 보이는 범위의 나무다.
- `crates/hbs_view_problems/tests/surface/tables.rs`가 `docs/spec/ux.md`, `docs/interfaces/hbs_view_source.md`, `docs/interfaces/hbs_view_problems.md`를 `include_str!`로 읽어 표와 견준다. 그 글을 바꾸면 이 시험이 깨진다.
- gate: `tools/policy/layers.json`에서 이 크레이트의 `deps`는 `hbs_ui`, `@model`, `@pure_data`이고, `api`는 모든 크레이트(`*`)에 걸리는 규칙만 걸린다.

**시험.** 통합 시험 하나 `crates/hbs_view_problems/tests/hbs_view_problems.rs`. `fixtures` 기능 없이는 `compile_error!`이다.

- `crates/hbs_view_problems/tests/problems/`: `mod.rs`는 열린 두 문서의 묶음과 Enter의 위치 요청, 문맥이 바뀐 뒤의 `낡음`과 새 키의 회복, 발견 10,000개에서 보이는 행만 짓기. `fx_prj.rs`는 프로젝트 범위(보고, 범위의 분리, 줄 요청과 거절). `fx_ui1b.rs`는 검사한 프로필, `저장된 내용 기준`, 여러 줄의 메시지. `fx_gen_w2.rs`는 행의 DUT 프로필. `fx_ui3.rs`는 뺀 파일의 줄과 거절의 이유(두 언어). `fu3.rs`는 낡은 분석의 층과 발견이 ` · 낡음`이고 현재 행에는 신선도 낱말이 없음(`rows_of_a_stale_analysis_say_stale_and_current_rows_say_no_freshness`, 꾸러미 FU3-UI).
- `crates/hbs_view_problems/tests/support/`: 창 없는 하네스. 예제 프로젝트 `fixtures/s2/example`과 팩 자리 `packs`를 실제 모델로 연다.
- `crates/hbs_view_problems/tests/surface/`: 서비스 손잡이(`mod.rs`), 고정 표와 계약 글의 대조(`tables.rs`).
- 자료: 위 예제 프로젝트, `hbs_workspace::fixtures::ANALYSIS_TEXT`, `hbs_workspace::fixtures::analysis_example`.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_view_problems --all-features`. 하류는 `hbstudio`의 `crates/hbstudio/tests/fx_prj/`, `crates/hbstudio/tests/lang/panels.rs`(`.\tools\cargo.ps1 test -p hbstudio --all-features`).

## hbs_view_settings

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_settings` | UI | 없음 | [hbs_view_settings.md](../../interfaces/hbs_view_settings.md) | 패널 하나에 하나(UI 줄의 뷰). 이 크레이트는 설정 창(둘째 창)의 내용 | 파일 7개, 3242줄 |

**자리와 자료.**

- 자리: 둘째 창. dock에 등록하지 않는다. `crates/hbstudio/src/assembly_window.rs`의 `Assembly::open_settings_window`가 창을 여는 한 곳 `app_window::open`(바깥 모서리를 각지게 묻는다, [ADR 0049](../../adr/0049-square-window-corners.md), [#hbstudio](#hbstudio))으로 창과 그 창의 `UiAppearance`를 만들고 `SettingsView::new`을 뿌리로 둔다. 셸의 명령 `SETTINGS_OPEN`(`shell.settings.open`, 키 `ctrl-,`)과 상태 표시줄의 설정 항목이 연다. 열린 창이 있으면 그 창을 활성으로 한다. 화면 규칙은 [`ux.md` 11절](../../spec/ux.md#11-설정-화면), 배치는 [계약 49.3](../../interfaces/hbs_view_settings.md#493-창과-배치).
- 스냅샷: 서비스 묶음 `SettingsServices`(`Settings` 하나). 마지막 `SettingsSnapshot`을 쥐고 `SettingsEvent::Changed`로 바꾼다. 실패한 쓰기의 둘째 원인은 `Settings::write_failure`에서 읽는다. 모델은 [#hbs_workspace](#hbs_workspace).
- 사건·동작: `SettingsViewEvent`(`MakeSafe`, `CloseRequested`, `OpenFileRequested`, `FieldRejected`, `RenderFailed`, 키 편집기의 `KeysWrite`, `KeyFileOpenRequested`, `KeysReloadRequested`)를 낸다. 조립은 `Assembly::open_settings_window`에서 구독해 `make_safe`, `close_settings_window`, `open_settings_file`, 알림, 키 파일의 쓰기(`write_keys`)·열기·다시 읽기로 잇는다. 키 편집기의 입력(`KeyEditorInput`: 등록된 표, 카탈로그, 제목, `Keymap`의 스냅샷, 마지막 거절)은 조립이 `set_keys`로 준다(`push_keys`, `crates/hbstudio/src/assembly_keys.rs`). gpui 동작은 `FocusSearch`, `Close`(키 문맥 `SETTINGS_CONTEXT`)다. 쓰기는 `Settings::set`, `Settings::reset`, 다시 읽기는 `Settings::reload`다. 조립이 밀어 넣는 것: `set_bench_status`(`publish_bench_status`, `crates/hbstudio/src/assembly_bench.rs`), `set_bench_status_style`과 `set_safety_unavailable`(`sync_bench_chrome`, `crates/hbstudio/src/assembly.rs`), `set_safety_drawn`(`sync_settings_safety`, `crates/hbstudio/src/assembly_bench.rs`).

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_workspace`([#hbs_workspace](#hbs_workspace)), `hbs_keymap`([pure.md](pure.md#hbs_keymap), KEY-G2), 외부 `gpui`. 시험만: `hbs_testkit`. 쓰는 쪽: `hbstudio`([#hbstudio](#hbstudio)).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 모듈 지도(머리 주석)와 공개 표면 다시 내보내기 | |
| `keys.rs` | 키 편집기의 모델(KEY-G2, 순수): 등록된 표와 키 파일에서 행 짓기, 거르기, 행의 명령이 쓰는 편집, 녹화의 판정(`edited_rows`로 쓴 뒤의 표), 키의 낱말 | `KeyEditorInput`, `key_rows`, `filtered`, `command_use`, `verdict`, `RecordTarget`, `reason_words`, `key_file_problem_in` |
| `view/keyboard.rs` | 범주 「키보드」의 그리기와 동작(KEY-G2): 행의 가상 목록, 단추, 배너, 녹화 창과 [모두 기본값으로]의 물음(설정 창의 대화 상자 층), 키 가로채기(`App::intercept_keystrokes`: 녹화와 키로 찾기의 동안 모든 키를 먼저 받고 `ctrl-shift-f12`만 잠긴 묶음으로 보낸다) | `SettingsView::set_keys`, `show_keys`, `press_key_button`, `select_key_row` |
| `items.rs` | 범주 셋(셋째 「키보드」는 항목이 없다), 컨트롤 종류, 항목 열(두 언어의 이름과 설명), AI 조작이 바꿀 수 있는 모양 설정 넷 | `SETTINGS_CATEGORIES`, `SETTINGS_ITEMS`, `settings_item`, `SettingsControl`, `AppearanceSetting`, `APPEARANCE_SETTINGS` |
| `keymap.rs` | 창의 키 셋(`ctrl-f`, `escape`, `ctrl-w`)의 기본 표 선언, 두 동작의 id, 묶음 짓기(계약 변경 KEY-C) | `SETTINGS_SEARCH_KEYMAP`, `SETTINGS_ACTIONS`, `SETTINGS_CONTEXT`, `key_binding` |
| `text.rs` | 고정 문구 상수 열여덟과 상태를 글로 짓는 함수. `fault_text_in`의 문서 주석이 설정 고장 갈래 여섯의 글을 모두 적는다(`UnknownLanguage`, `UnknownDepth` 포함, 꾸러미 FU3-UI). `unreadable_text_in`의 원인은 `hbs_workspace::document_words::io_text_in`이다(코드 없는 오류는 `시스템의 글 없음`, 판정 J85·J107, 꾸러미 BB3-FIX-TAIL). `path_reason_text_in`, `refusal_text_in`, `write_failure_text_in`은 아직 `IoFailure::message`를 그대로 싣는다(이어받기 안내 3.4절의 열린 줄) | `SETTINGS_RESET`, `FieldRefusal`, `unavailable_in`, `refused_text_in`, `not_stored_text_in`, `broken_text_in`, `no_folder_text_in`, `fault_text_in` |
| `frame.rs` | 마지막 render의 기록 타입(화면 읽기가 아니다)과 배너·줄 종류의 아이콘. 키 편집기의 기록(행은 `Arc`로 나눠 쓴다) | `SettingsFrame`, `ItemFrame`, `FieldFrame`, `BannerFrame`, `ItemLineKind`, `UnknownListFrame`, `KeyEditorFrame`, `RecorderFrame` |
| `prepare.rs` | 스냅샷과 컨트롤 상태에서 그릴 것(배너, 항목의 칸·꺼짐·단추·줄, 보일 항목)을 짓는 함수와 보낼 값의 검사. 단위 시험 둘 | `item_frame`, `banners`, `visible_items`, `field_change`, `toggle_change`, `SettingChange`, `appearance_change`, `field_refusal`, `controls_unavailable_in` |
| `view.rs` | 뷰 엔티티. 키트 위젯(검색 칸, 콤보 상자, 글 칸, 토글, 단추, 모르는 키의 가상 목록), 스냅샷 반영, 보내기와 거부, 사건, render. 단위 시험 하나 | `SettingsServices`, `SettingsView`, `SettingsViewEvent`, `SettingsView::set_safety_drawn` |

**입구.** `SettingsView::new`과 `SettingsViewEvent`(`Assembly::open_settings_window`). 창의 키는 `keymap.rs`의 선언(`SETTINGS_SEARCH_KEYMAP`, `SETTINGS_ACTIONS`)과 `key_binding`이고, 등록은 조립의 적용 함수가 유효 표로 한다(`crates/hbstudio/src/assembly_keys.rs`, 꾸러미 KEY-G1. 앞의 `install_keymap`은 없다). AI 조작 `set_setting`은 창의 칸과 같은 함수를 쓴다: `appearance_change`, `field_refusal`, `refused_text_in`, `SettingChange`, `AppearanceSetting`(`crates/hbstudio/src/assembly_operate_act.rs`), `controls_unavailable_in`(`crates/hbstudio/src/assembly_operate.rs`). 상태 표시줄의 설정 항목은 `SETTINGS_ITEMS`와 `no_folder_text_in`을 쓴다(`crates/hbstudio/src/status.rs`).

**주의.**

- render는 계산하지 않는다. `prepare`가 사건과 입력 때 `prepared`를 짓고 render는 그것을 그리며 `frame`에 옮겨 적는다(PF-1).
- 뷰는 설정 파일을 읽거나 쓰지 않고 모양을 스스로 바꾸지 않는다. 조립이 `SettingsEvent`로 모든 창에 적용한다.
- 상수(`view.rs`): `TAB_SEARCH` = 1, `TAB_CATEGORIES` = 2, `TAB_ITEMS` = 10, `TAB_PER_ITEM` = 5, `TAB_OPEN_FILE` = `TAB_ITEMS` + 항목 수(`SETTINGS_ITEMS`, 11) × `TAB_PER_ITEM` = 65, `TAB_RELOAD` = 66, `TAB_UNKNOWN` = 67, `UNKNOWN_ROWS_SHOWN` = 8, 왼쪽 범주 칸 `LEFT_COLUMN_WIDTH` = 220 DIP(앞의 `LEFT_COLUMN_REM` 14와 Tab 값은 화면 다듬기 UIX가 바꿨다).
- `fixed`는 이 크레이트의 고정 글(자리 문구, 모드 낱말)을 키트가 거절하면 panic한다. 키트는 줄바꿈이 든 글만 거절하므로 고정 글에 줄바꿈을 넣지 않는다.
- 뷰 자신의 `set_value`가 받은 키트의 `Rejected`는 `own_refusals`로 세어 알림으로 내지 않는다.
- 키는 `SETTINGS_SEARCH_KEYMAP`(기본 표의 선언), `SETTINGS_ACTIONS`(동작 id), `key_binding`(묶음 짓기)이다. 등록은 조립의 적용 함수가 한다(계약 변경 KEY-C, [49.9](../../interfaces/hbs_view_settings.md#499-키)).
- `fixtures` 기능이 없다. `crates/hbs_view_settings/tests/surface/`의 손 사본과 `crates/hbs_view_settings/tests/settings/document.rs`가 상수와 계약의 표를 견준다. 상수나 글을 바꾸면 그 시험이 깨지고, 계약의 표는 계약 변경 꾸러미가 바꾼다.
- gate: `tools/policy/layers.json`에서 이 크레이트의 `deps`는 `hbs_ui`, `@model`, `@pure_data`이고, `api`는 모든 크레이트(`*`)에 걸리는 규칙만 걸린다.

**시험.** 통합 시험 하나 `crates/hbs_view_settings/tests/hbs_view_settings.rs`. 사례 목록은 [계약 49.12](../../interfaces/hbs_view_settings.md#4912-시험-대상-사례-목록)다.

- `crates/hbs_view_settings/tests/settings/`: 사례 목록. `files.rs`(스냅샷마다의 기록), `unusable.rs`(쓸 수 없는 파일), `writes.rs`(컨트롤로 쓰기, `저장 중`, 실패와 둘째 원인, 거부, `-`와 `+`의 끝, 테마 기록), `disk.rs`(디스크에서 바뀐 파일과 `다시 읽기`), `search.rs`, `keys.rs`, `unknown.rs`, `cost.rs`, `kit.rs`(키트의 거절과 그리기 실패), `document.rs`(계약 표와 상수), `safety.rs`(`안전 상태로`), `approval.rs`(설정 11과 `set_setting`의 입력 검사).
- `crates/hbs_view_settings/tests/surface/`: 표와 키와 문구의 손 사본과 근거 시험(`items.rs`, `keys.rs`, `text.rs`), 생성자와 사건(`view.rs`).
- `crates/hbs_view_settings/tests/fonts/`: 마지막 기록의 `metrics`(49.18).
- `crates/hbs_view_settings/tests/support/`: 임시 앱 폴더 위의 설정 창 하네스, 사건 기록기, 명세 글의 절·표 읽기(`section`, `spec_table`). `crates/hbs_view_settings/tests/support/tests.rs`가 하네스를 본다.
- 자료: `hbs_workspace::fixtures`의 `settings_cases`, `broken_cases`, `set_cases`, `SETTINGS_INVALID_MODE`. 근거 시험은 `docs/spec/ux.md`, `docs/spec/zed-reference.md`, `docs/architecture/quality-rules.md`, `docs/interfaces/hbs_view_settings.md`를 `include_str!`로 읽는다.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_view_settings --all-features`. 하류는 `hbstudio`의 `crates/hbstudio/tests/start/settings.rs`, `crates/hbstudio/tests/fx_safe/settings.rs`(`.\tools\cargo.ps1 test -p hbstudio --all-features`).

## hbs_view_bench

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_bench` | UI | 없음 | [hbs_view_bench.md](../../interfaces/hbs_view_bench.md) | 뷰 크레이트(패널 하나에 하나): 벤치 패널과 그 둘레의 벤치 쪽, 벤치 설정 마법사, 무장·허가 대화상자, 연결 확인, AI 벤치 실행 확인 | 파일 9개, 7553줄 |

**자리와 자료.**

- 자리: 화면 여섯이 이 크레이트에 있다. 만드는 곳은 모두 `hbstudio`다([#hbstudio](#hbstudio)). [ux.md 2.1](../../spec/ux.md#21-대응표-요구)의 「벤치 설정 흐름」, 「벤치 쪽」, 「벤치 패널(왼쪽)」, 「무장 대화상자」 행이 이것이다.
  - `BenchPanel`: dock 왼쪽의 등록 패널 `hbstudio.panel.bench`(`Region::Left`, `crates/hbstudio/src/assembly_register.rs`).
  - `BenchEditor`(벤치 쪽): `.bench.toml` 문서 탭의 하위 보기 `설정 항목`(id `hbstudio.view.form`, `crates/hbstudio/src/assembly_tabs.rs`).
  - `BenchSetupWizard`: 셸 대화상자 `hbstudio.setup`(`Assembly::setup_at`, `crates/hbstudio/src/assembly_welcome.rs`). 패널의 [벤치 설정]과 환영 쪽의 `WelcomeAction::SetUpBench`가 연다.
  - `ApprovalDialog`(무장·무인 실행 허가): 셸 대화상자 `hbstudio.bench.approval`(`Assembly::approval`, `crates/hbstudio/src/assembly_bench.rs`).
  - `ConnectionReview`(연결 확인): 키트 모달의 내용으로, 프롬프트 `hbstudio.bench.connect`에 뜬다(`Assembly::connection_review`).
  - `BenchRunConfirmation`(AI가 무장된 벤치에서 시작하는 실행의 확인): 셸 대화상자 `hbstudio.bench.run-confirm`(`Assembly::ask_bench_run`, `crates/hbstudio/src/assembly_operate_run.rs`).
- 스냅샷: 모두 `Station::snapshot`의 `bench`(`BenchSnapshot`)를 읽고 `StationEvent::Changed`로 다시 짓는다([#hbs_station](#hbs_station)). 패널은 관찰(`BenchObservation`), 마지막 탐색(`discovery`, `candidates`), 통전 기록부(`ledger`), 연결 없는 복구(`recovery`), 허가(`permits`)를 그린다. 기록부는 패널이 `hbs_workspace::energize_channels`로 직접 읽어 Station에 준다. 벤치 쪽과 마법사는 서비스 묶음 `BenchEditorServices`(`Documents`, `Registries`, `Station`)를 받는다. 문서는 `Documents::snapshot`의 `DocumentSnapshot`이고 레지스트리는 `Registries::state`의 `RegistryReady`다([#hbs_workspace](#hbs_workspace)). 연결 확인은 `WorkspaceContext`의 세대도 본다.
- 사건·동작:
  - `BenchPanel`은 `BenchAction`(벤치 명령과 패널 조작)과 `LedgerSafe`(기록부 행의 활성화)를 낸다. `Assembly::register_bench_events`(`assembly_bench.rs`)가 받아 `Assembly::bench_action`과 `Assembly::make_ledger_safe`로 보낸다. 팔레트의 벤치 명령도 패널 entity에 `BenchAction`을 내서 같은 길로 간다(`crates/hbstudio/src/assembly_commands.rs`).
  - `BenchEditor`는 `BenchEditorEvent::OpenFile`(`assembly_tabs.rs`가 원문을 보인다), `BenchEditorEvent::LocalLayerWritten`(「이 PC」 구역이 로컬 층을 썼다: `assembly_tabs.rs`가 `BenchPanel::local_layer_written`으로 선언을 다시 읽힌다, 꾸러미 LB-G), `BenchEditorEvent::AddDevice`·`Choose`([장비 더하기…]와 그 곁의 고르기, 꾸러미 UXR-T2: `Assembly::page_add_device`, `page_choose`)와 `BenchPageAction`을 낸다. 조립은 `observe_new`로 모든 벤치 쪽을 구독하고 `Assembly::bench_page_action`이 받는다.
  - `BenchSetupWizard`는 `SetupWizardEvent`를 낸다. `assembly_w3h.rs`가 받는다. 저장(`Saved`)만으로는 아무것도 고르지 않고, 벤치로 고르기(`ChooseBench`)와 사전 점검(`Preflight`)은 끝 화면에서 사람이 누른다(꾸러미 UXR-W3H).
  - 안전에 닿는 동작은 이렇게 간다. 무장과 허가는 `ApprovalDialog::answer`가 `Station::request_bench`에 `BenchRequest::Arm`, `BenchRequest::IssuePermit`을 보낸다. `ApprovalClosed`를 받으면 조립이 대화상자를 닫는다. 연결은 프롬프트의 답을 `Assembly::bench_answer`가 `ConnectionReview::answer`로 넘기고, 이것이 `BenchRequest::Connect`를 보낸다. 안전 상태로는 패널이 `BenchAction::MakeSafe`만 내고 `Assembly::make_safe`가 `BenchRequest::MakeSafe` 또는 연결 없는 복구(`BenchRequest::Recover`)로 보낸다. AI 벤치 실행은 `BenchRunAnswer`를 `Assembly::bench_run_answered`가 받는다.

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_station`([#hbs_station](#hbs_station)), `hbs_workspace`([#hbs_workspace](#hbs_workspace)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_catalog`([pure.md](pure.md#hbs_catalog)), 외부 `gpui`. 시험만: `hbs_testkit`. 쓰는 쪽: `hbstudio`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 벤치 패널: 상태 줄, 허가 줄, 유휴 카운트다운, 상세 줄, 통전 기록부 줄과 [통전 기록부 다시 읽기], 탐색·연결·무장·안전 상태로와 머리 메뉴의 동작, 키트 트리. 동작의 가용성과 꺼진 이유를 한 곳에서 짓는다. 공개 표면을 다시 내보낸다. 위 몫의 여백은 10/12 DIP와 사이 10, 키 칸 84 DIP이고 장치 목록과 그 위 선은 패널 끝까지 간다(꾸러미 FU3-UI, 시험 `tests/panel/mod.rs`의 `the_bench_panel_keeps_the_mocks_padding_and_its_device_list_runs_to_the_edges`) | `BenchPanel`, `BenchAction`, `BenchAction::unavailable`, `ActionReason`, `LedgerSafe` |
| `rows.rs` | 패널 트리의 행(`TreeSource`): 접속점 → 장비 → 채널, 장비에 매이지 않은 채널, 저장본의 선언 행(두 층을 합친 값과 툴팁의 층 낱말, 주소 없는 장비의 `Warning`, 꾸러미 LB-G), 탐색과 찾은 주소, 연결 없는 복구의 답, `통전 가능성 남음` 행. 관찰의 장비 행 툴팁은 엔진 근거의 주소와 기대 신원과 그 출처다. 행 id는 이름에서 짓는다. AI 조작에 같은 행을 준다 | `Rows::prepare`, `Rows::add_declaration`, `observed_rows`, `ObservedRow`, `ObservedRowKind` |
| `found.rs` | 탐색과 신원의 글. 패널, 벤치 쪽, 마법사가 함께 쓴다. 보일 관찰을 고른다(열린 연결, 없으면 사전 점검, 없으면 마지막 관찰) | `Seen`, `shown`, `clue`, `issue` |
| `evidence.rs` | 관찰 근거 한 개의 글: 종류, 출처, 원천, 시계, 요청값과 관찰값, 쓸 수 없는 까닭. 접속점·장비·채널 행의 원천 글. 장비 행 툴팁의 값 줄(`value_lines`: 주소와 기대 신원과 그 층, `쓸 수 없음(주소 없음)`, 꾸러미 LB-G). 능력별 검증 행의 낱말과 벤치 드라이버 수준(장비의 `base` 증거)은 `hbs_station::monitor`의 `verification_level_in`과 `capability_verification`이다(꾸러미 FU-RUN2, main `9b3e1bb`) | `describe`, `provenance` |
| `ledger.rs` | 통전 기록부 읽기를 Station의 값으로 바꾸고, 연결 없는 복구의 답을 행과 알림의 글로 짓는다. 조립의 알림도 이것을 쓴다 | `reading`, `channel_names`, `recovery_state`, `recovery_lines` |
| `approval.rs` | 무장·허가 대화상자(근거 트리, 장비별 승인 토글, 만료 시간, 테스트 묶음, 워치독 예외)와 연결 확인. 허가 줄과 UTC 시각의 글 | `ApprovalDialog`, `ApprovalPurpose`, `ApprovalClosed`, `ConnectionReview`, `PERMIT_HOURS_MAX` |
| `editor.rs` | 벤치 쪽: 드라이버 설정 스키마의 항목 행, 값 편집(입력 또는 메뉴), [파일 열기]·[되돌리기]·[다시 하기]·[저장], 패널과 같은 [탐색]·[신원 확인]·[연결], 조립이 알린 대로 켜지는 [장비 더하기…]와 그 곁의 고르기 단추(꾸러미 UXR-T2), 「이 PC」 구역(로컬 층의 키 넷 행, 확정하면 곧 로컬 층 파일에 쓴다, 꾸러미 LB-G), 신원과 탐색의 행 | `BenchEditor`, `BenchEditor::select_local`, `BenchEditor::apply_local`, `BenchEditor::set_add_device`, `BenchEditorServices`, `BenchEditorEvent`, `BenchPageAction`, `AddDeviceRefusal`, `BenchPageChoice` |
| `setup.rs` | 벤치 설정 마법사: 다섯 단계(장비 타입, 드라이버, 역할과 한계, 이 PC 값, 쓸 파일), 새 벤치와 있는 벤치에 장비 더하기(`SetupMode`), 레지스트리와 탐색 답에서 고르는 콤보박스, 그 단계의 거부, 파일 쓰기(`SetupWrite`), 쓴 뒤의 다음 동작(꾸러미 UXR-W3H), 디버거 팩이 없을 때 드라이버 단계의 안내(`DEBUGGER_TYPE`, `DEBUGGER_TEMPLATES`, `missing_debugger_pack`, 꾸러미 ONB-2) | `BenchSetupWizard`, `SetupStep`, `SetupField`, `SetupWizardEvent` |
| `setup/driver.rs` | 드라이버 단계가 빌 때의 안내(`ux.md` 2.3): 이유, 실린 템플릿과 [프로젝트에 두기], 허용하지 않은 팩과 [허용…] | `DriverGuide` |
| `setup/files.rs` | 「쓸 파일」 단계의 미리 보기: 파일마다 경로, 종류, 새것인지, 글이나 줄 비교 | 내부 |
| `permit_list.rs` | 이 PC의 무인 실행 허가 목록 대화상자(꾸러미 UXR-W3I). 목록은 station의 것이고 [거두기]는 조립에 확인을 청할 뿐이다. 읽기를 청하지 못했으면 조립이 알린 까닭을 줄로 보인다(꾸러미 UXR-T2) | `PermitListDialog`, `PermitListEvent`, `PermitRead`, `permit_line_in` |
| `run_confirm.rs` | AI 벤치 실행 확인 창: 실행의 행과 [시작]·[취소] | `BenchRunConfirmation`, `BenchRunRequest`, `BenchRunSelection`, `BenchRunAnswer`, `BENCH_RUN_TITLE` |

**입구.**

- `BenchPanel::new`: `assembly_register.rs`의 패널 등록.
- `BenchAction::enabled`, `BenchAction::unavailable`: 패널, 벤치 쪽, 팔레트의 가용성(`assembly_register.rs`), AI 조작의 `Assembly::bench_reason`(`crates/hbstudio/src/assembly_operate.rs`), `BenchRunConfirmation::start_reason`이 같은 이유를 쓴다.
- `BenchEditor::new`(`assembly_tabs.rs`), `BenchSetupWizard`(`assembly_w3h.rs`), `PermitListDialog::new`(`assembly_w3i.rs`).
- `ApprovalDialog::open`, `ApprovalDialog::offer_test_bundle`(`Assembly::approval`), `ConnectionReview::spec`, `ConnectionReview::new`(`Assembly::connection_review`), `BenchRunConfirmation::new`(`Assembly::ask_bench_run`).
- `ledger`의 함수(조립의 기록부 읽기와 알림, `assembly_bench.rs`)와 `observed_rows`(AI 조작 `bench_preflight`의 문제, `assembly_operate_run.rs`).

**주의.**

- 꺼진 단추의 이유는 `BenchAction::unavailable` 하나에서 온다. `안전 상태로`의 이유는 Station의 판단 `BenchSnapshot::make_safe_unavailable`이다. 화면마다 이유를 따로 짓지 않는다.
- 이 크레이트가 직접 보내는 벤치 요청은 셋뿐이다: `ApprovalDialog::answer`(무장, 허가), `ConnectionReview::answer`(연결), 마법사의 [주소 탐색]이 보내는 `BenchRequest::Discover`(엔진 세션이 없으면 먼저 `Station::start_session`). 앞의 둘은 보낼 때 그 관찰이 지금의 것인지(`Arc::ptr_eq`) 다시 보고, 낡았으면 거절한다. 패널과 벤치 쪽의 단추는 사건만 낸다.
- 상한: `PERMIT_HOURS_MAX` = 24 × 366(허가 만료의 시간 수, `approval.rs`).
- 배경 일: 트리 행(`Rows::prepare`), 승인 행, 기록부 읽기, `BenchForm::read`와 `BenchForm::edit`, 마법사의 계획(`BenchSetup`, `BenchAddition`). 마지막에 요청한 것만 게시한다(`Rc<()>` 도장 `projection`, `epoch`, `draft`). render는 짓지 않는다.
- 유휴 카운트다운(`refresh_clock`)은 무장된 연결에 엔진 시계 표본이 있는 동안 1초 이하 간격의 타이머로 깬다. 화면 시계로 무장이나 안전 상태를 바꾸지 않는다. 허가 만료는 벽시계(`system_utc`)이고 시험은 `ApprovalDialog`의 `clock` 필드를 고정한다.
- 불변식: 모르는 값은 `이 버전이 모르는 값` 뒤에 원문(I4), 근거마다 출처·원천·시계(I5), `쓸 수 없음(이유)`(I6), 낡은 사전 점검과 관찰은 `낡음`(I3).
- gate: `layers.json`의 `deps`는 `hbs_ui`, `@model`, `@pure_data`다. 이 크레이트에만 걸린 `api`, `reach` 규칙은 없다.

**시험.**

- `tests/`의 폴더는 통합 시험 실행 파일이 아니다. `src`의 모듈이 `#[path]`로 단위 시험 모듈로 묶는다.
  - `tests/panel/`(`mod.rs`, `bb_fg.rs`, `fx_safe.rs`) ← `lib.rs`: 기록부 행과 읽기 실패, 그린 행의 원천, 벤치 쪽 값 편집과 [저장]만 디스크를 바꾸는 것, 유휴 카운트다운, 허가 줄, 상태 줄의 아이콘, 탐색 행과 꺼진 단추의 이유, 벤치 쪽의 단추(이 하나는 `fixtures` 기능). `bb_fg.rs`는 기록부 읽기의 차례, `fx_safe.rs`는 기록부 행의 안전 상태로와 엔진의 답.
  - `tests/approval/`(`mod.rs`, `live.rs`) ← `approval.rs`, `fixtures` 기능에서만: 장비별 승인, 허가의 만료·워치독 예외·낡은 검토의 거절, 토글, 키보드 차례, `utc_text`, 테스트 묶음 제안, Ctrl+C. `live.rs`는 `crates/hbs_cli/examples/approval_session.rs`의 실행 파일과 `hbs-driver-std.exe`를 scratch로 복사하고, 루프백 TCP 상대(`hbs_testkit::loopback_lines`)로 무장 근거를 그린다(`hbs_testkit::supervise` 감독). 그 둘은 `testBins.map`이 이 크레이트에 둔 `hbs_cli`(실행 파일과 예제)와 `hbs_driver_std`의 것이다(꾸러미 FU-TOOL, main `e7fef78`. core gate가 시험 전에 `--bins --examples`로 짓는다).
  - `tests/setup/mod.rs` ← `setup.rs`, `fixtures` 기능에서만: 단계, 고르는 칸과 키보드, 그 단계의 거부, 쓴 바이트(손 기준 `fixtures/s9/bench_wizard/`), 있는 벤치를 덮지 않는 것, 디버거 팩이 없을 때의 안내(두 언어)와 템플릿을 복사한 뒤 사라지는 것, 안내의 표와 `templates/`의 두 매니페스트.
  - `src` 안: `evidence.rs`(낱말의 축), `found.rs`(신원과 탐색의 줄), `rows.rs`(손 기준 `fixtures/s4/bench/channel-rows.txt`, 행 아이콘, `observed_rows`), `run_confirm.rs`.
- fixture: `fixtures/s3/store/energize.json`, `fixtures/s9/safe/energize.json`, `fixtures/s9/safe/recover.transcript`, `fixtures/s4/bench/settings.bench.toml`, `fixtures/s3/demo/`, `fixtures/s2/example/.hbstudio/packs/acme.relay8/`, `fixtures/s4/frozen-product/packs/std/`, `fixtures/s4/protected_supply/`. Station은 `hbs_station::fixtures`의 `BenchBarrier`, `attach_bench`.
- 명령: `.\tools\cargo.ps1 test -p hbs_view_bench --all-features`. 기능 없이는 `approval`과 `setup`의 시험이 컴파일되지 않는다(gate는 `--all-features`). 하류: `.\tools\cargo.ps1 test -p hbstudio --all-features`(`fx_wiz`, `fx_safe`, `bb_fg`, `aic_p`, `aic_f`, `fx_ui1b`, `fx_ui2d`, `stage4`, `surface`, `run`).

## hbs_view_dut

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_dut` | UI | 없음 | [hbs_view_dut.md](../../interfaces/hbs_view_dut.md) | 뷰 크레이트(패널 하나에 하나): DUT 프로필 쪽과 새 프로젝트 마법사 | 파일 4개, 2469줄 |

**자리와 자료.**

- 자리: `DutView`는 `.dut.toml` 문서 탭의 하위 보기 `설정 항목`(id `hbstudio.view.form`, `crates/hbstudio/src/assembly_tabs.rs`)이다. `NewProjectWizard`는 셸 대화상자 `hbstudio.new_project`(`Assembly::new_project_at`, `crates/hbstudio/src/assembly_welcome.rs`)다. 환영 쪽의 `WelcomeAction::NewProject`와 팔레트의 명령이 `Assembly::welcome_action`으로 시스템 폴더 창을 띄운 뒤 연다. AI 조작 `new_project`도 같은 함수로 연다(`crates/hbstudio/src/assembly_operate_act.rs`). [ux.md 2.1](../../spec/ux.md#21-대응표-요구)의 「DUT 프로필 쪽」, 「첫 실행」 행.
- 스냅샷: `DutView`는 서비스 묶음 `DutServices`(`Documents`, `Registries`, `Station`)를 받는다. 문서는 `Documents::snapshot`과 저장본 `Documents::saved_text`이고, 프로필은 배경에서 `DutDocumentReader::resolve`가 레지스트리의 단위 표로 푼다([#hbs_workspace](#hbs_workspace)). 고칠 수 있는지는 `BenchSnapshot::safety_editable`이다([#hbs_station](#hbs_station)). 마법사는 `Registries`만 받고 `hbs_workspace::new_project_types`의 선언에서 고른다.
- 사건·동작: `DutView`는 `DutEvent::OpenFile`을 낸다. `assembly_tabs.rs`의 구독이 `Assembly::try_show_document`로 원문을 보인다. 값의 편집은 `Documents::edit`(`EditMerge::NewStep`), 단추는 되돌리기, 다시 하기, `Documents::save`다. 마법사는 `NewProjectEvent`를 낸다. `Assembly::new_project_at`의 구독이 대화상자를 닫고 `Created`면 `Assembly::open_new_project`가 연다. AI 조작의 마법사는 `Assembly::wizard_answered`도 받는다. 마법사의 단추는 `NewProjectAct`(여덟, `NewProjectWizard::act`)다.

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_workspace`([#hbs_workspace](#hbs_workspace)), `hbs_station`([#hbs_station](#hbs_station)), `hbs_bench`([pure.md](pure.md#hbs_bench)), `hbs_text`([pure.md](pure.md#hbs_text)), `hbs_schema`([pure.md](pure.md#hbs_schema)), 외부 `gpui`. 시험만: 없음. 쓰는 쪽: `hbstudio`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | DUT 프로필 쪽: 프로필 행 트리, 값 입력, [파일 열기]·[되돌리기]·[다시 하기]·[저장]. 값 하나를 그 따옴표 안만 바꾸는 패치로 쓴다. 공개 표면을 다시 내보낸다 | `DutView`, `DutServices`, `DutEvent`, `registry_not_ready` |
| `fields.rs` | 푼 프로필을 행으로 펼친다: 레일과 한계(`limit_rows`), 역할(`role_rows`). 행마다 상속한 프로필 이름, 이 파일의 바이트 범위(`local_value`), 값의 종류(`FieldKind`) | `ProfileFields`, `ProfileFields::limits`, `ProfileField` |
| `comparison.rs` | 저장본과 편집본의 비교 행(`TreeSource`). 저장본을 풀지 못하면 `저장본 비교 불가`. 키 칸의 폭은 행을 짓는 배경 일에서 UI 글꼴로 잰 가장 긴 키이고 130 DIP 이상, 행의 45% 이하다(`Comparison::widest_key`, 꾸러미 FU3-UI) | `Comparison`, `Comparison::widest_key` |
| `new_project.rs` | 새 프로젝트 마법사: 다섯 단계, 선언에서 고르는 콤보박스, 그 단계의 거부, 마지막 [만들기]만 쓴다 | `NewProjectWizard`, `NewProjectStep`, `NewProjectField`, `NewProjectAct`, `NewProjectOffer`, `NewProjectEvent` |

**입구.**

- `DutView::new`와 `DutServices`: `assembly_tabs.rs`가 `.dut.toml` 탭을 만들 때.
- `NewProjectWizard::new`: `Assembly::new_project_at`. `NewProjectWizard::fill_names`: AI 조작 `new_project`(`assembly_operate_act.rs`).
- `NewProjectEvent`: 조립의 두 구독이 받는다.

**주의.**

- 편집은 이 파일이 가진 값(`local_value`가 있는 행)만 한다. 상속한 값과 읽기용 목록(`FieldKind::Display`: `needs`, `flash_regions`)은 고칠 수 없다. 수량은 같은 차원만, 이름은 `Name`과 `TypeName`의 꼴만 받는다. 따옴표, 역슬래시, 제어 문자를 담은 값과 따옴표로 싸이지 않은 원문 범위는 거부한다.
- 문서 판과 레지스트리 세대가 바뀌면 옛 행으로 쓰지 않는다.
- 숨은 저장이 없다(I9). [저장]만 `Documents::save`를 부른다. 마법사도 마지막 단계의 [만들기]만 `hbs_workspace::create_new_project`를 부르고, 앞 단계는 `hbs_workspace::new_project_place`와 `NewProject::compose`로 보기만 한다. 쓰는 동안 닫기와 Escape는 거절된다.
- 배경 일: 프로필 풀기와 비교 행, 마법사의 자리 확인·짓기·쓰기. 고르는 칸의 목록은 칸의 글이나 선택이 바뀔 때 짓고 render에서 짓지 않는다.
- `hbs_station`은 `DutView`만 쓴다. 마법사는 Station을 모른다.
- 기능 `fixtures`는 의존 크레이트의 `fixtures`를 켤 뿐이고, 이 크레이트에는 그 기능에 매인 코드가 없다.
- gate: `deps`는 `hbs_ui`, `@model`, `@pure_data`다. 따로 걸린 규칙은 없다.

**시험.**

- `tests/fields/limits.rs`는 `fields.rs`가 `#[path]`로 묶는 단위 시험이다(통합 시험 실행 파일 없음). 상속한 한계가 부모 이름을 갖고 잎 파일의 값만 편집 범위를 갖는 것(`fixtures/s4/bench/leaf.dut.toml`, `fixtures/s4/bench/parent.dut.toml`, `hbs_schema`의 `TreeBuilder`), 수량 실패의 두 언어 글을 본다.
- `DutView`와 `NewProjectWizard`의 동작 시험은 `hbstudio`에 있다: `fx_ui1b`(`fields`), `fx_newprj`, `aic_p`(`wizard`), `stage4`, `surface`.
- 명령: `.\tools\cargo.ps1 test -p hbs_view_dut --all-features`. 하류: `.\tools\cargo.ps1 test -p hbstudio --all-features`.

## hbs_view_packs

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_packs` | UI | 없음 | [hbs_view_packs.md](../../interfaces/hbs_view_packs.md) | 뷰 크레이트(패널 하나에 하나): 팩 관리자와 팩 확인 창의 글 | 파일 5개, 3474줄 |

**자리와 자료.**

- 자리: `PacksPanel`은 dock 가운데 띠의 등록 패널 `hbstudio.panel.packs`(`Region::Center`, `crates/hbstudio/src/assembly_register.rs`, 상수 `PACKS`는 `crates/hbstudio/src/assembly_stage5.rs`)다. 레지스트리가 있을 때만 등록한다. 팔레트의 같은 id 명령 `팩: 관리자 열기`가 `Shell::activate_panel`로 연다(`Assembly::stage5_command`). 팩 허용 대화상자는 조립이 `PackConfirmation`의 제목과 글로 짓는 셸 프롬프트다(`Shell::open_prompt`, `Assembly::stage5_events`, [#hbs_shell](#hbs_shell)). [ux.md 2.1](../../spec/ux.md#21-대응표-요구)의 「팩 관리자(가운데 탭)」, 「팩 허용 대화상자」 행.
- 스냅샷: `PacksPanel::bind`가 받는 `Registries`의 `RegistryState::Ready`(`RegistrySnapshot`, `RegistryReady::trust_problem`, `RegistryReady::project_file`, [#hbs_workspace](#hbs_workspace))와 `Station`의 세션 상태와 `Station::ready_control`([#hbs_station](#hbs_station))이다. 폴더 검사의 답은 `PackReport`다.
- 사건·동작: `PackConfirmation`을 낸다. `Assembly::stage5_events`가 프롬프트를 띄우고, 띄우지 못하면 `PacksPanel::resolve_confirmation`으로 거절한다. 답은 `PromptEvent::Answered` → `Assembly::prompt_event`(`crates/hbstudio/src/assembly_tabs.rs`) → `PacksPanel::answer_prompt`로 온다. 설치 대화상자에는 폴더 검사와 이 판 설치, 상세 머리에는 허용과 허용 해제, 더 보기에는 개발 중으로 지정과 새로 고침이 있다. [새로 고침]은 `Registries::reload`를 부른다. 요청은 `EngineControl::manage_pack`([io.md](io.md#hbs_engine_client))으로 엔진에 간다.

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_workspace`([#hbs_workspace](#hbs_workspace)), `hbs_station`([#hbs_station](#hbs_station)), `hbs_catalog`([pure.md](pure.md#hbs_catalog)), `hbs_schema`([pure.md](pure.md#hbs_schema)), 외부 `gpui`. 시험만: `hbs_testkit`. 쓰는 쪽: `hbstudio`(시험은 `fixtures` 기능으로).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 팩 관리자: 팩 목록과 상세 목록(키트의 가상 목록 둘), 레지스트리 사건, 고른 팩의 Pack·Drivers 구역, 능력별 검증이 있는 폴더 검사로 가는 안내, 상태 낱말과 아이콘, 허용 기록을 읽지 못한 줄 | `PacksPanel`, `PacksPanel::bind`, `entry_lines`, `state`(공개 이름 `pack_state_text_in`), `state_icon` |
| `manager.rs` | 설치 대화상자([팩 설치…])의 폴더 또는 zip·인터프리터 입력과 [찾아보기…]·[zip 찾아보기…](시스템 경로 창 `prompt_for_paths`, `browse`·`chosen`), 기대 다이제스트 칸(`stated_digest`, zip은 필수)과 일치의 줄과 뜻(`digest_match_line`, `digest_meaning`, ADR 0060), 검사·설치, 상세 머리의 허용할 팩 id와 허용·철회, 더 보기, 폴더 검사 답의 Pack·Drivers·Files 구역과 능력별 검증 수준, 확인 글과 그 한도, 요청 짓기와 보내기(`action`: 꺼진 단추의 이유. 고칠 수 있는 넷에는 `hbs_schema::next_step`의 다음 할 일, `hint_pack`, `user_folder`, `project_folder`, 꾸러미 PKG-HINT-G), 세션 사건 | `Controls`, `report_rows`, `confirmation_text`, `PackConfirmation`, `CONFIRM_FILES_MAX`, `CONFIRM_LINES_MAX` |
| `manager/tests.rs` | `manager.rs`의 단위 시험. 꺼진 [허용]·[허용 해제]가 저마다 자기 이유를 지니고 같은 이유는 줄 하나인지(`each_off_permission_button_says_its_own_reason`), 제목과 키 없는 상세 줄의 열(`the_title_and_the_key_less_detail_lines_keep_the_mocks_columns`, 꾸러미 FU3-UI), 꺼진 이유의 다음 할 일이 `hbs_schema/src/next_step/cases.txt`의 표와 같은지(`each_off_reason_a_person_can_fix_names_the_command_line_s_next_step`, `an_off_reason_with_nothing_to_do_next_has_no_step`, 꾸러미 PKG-HINT-G) | |
| `problems.rs` | 레지스트리 문제의 글(`레지스트리 · ` 뒤) | `label`(공개 이름 `registry_problem_text_in`) |
| `conformance.rs` | 고른 팩의 검사에서 이어지는 것, 허용 뒤 바뀐 파일, 적합성 시험의 단추와 결과(꾸러미 UXR-W3O). 결과에는 늘 `실장비 검증 아님`이 붙는다 | `PacksPanel::test_chosen`, `PacksPanel::conformance_reason` |
| `wizard.rs` | 벤치 설정 마법사의 드라이버 단계가 쓰는 몫(꾸러미 UXR-W3H): 실린 템플릿을 프로젝트에 두는 요청(`pack.manage` `template`)과 허용으로 들어가는 길 | `TemplateAnswer`, `AllowReady` |
| `fixtures/mod.rs` | `fixtures` 기능의 시험 진입점: 그린 단추와 같은 입력과 동작, 알림 줄, 목록 행의 글, 조립이 준 사용자 팩 자리. `hbstudio`의 시험이 쓴다 | `report`, `choose`, `activate`, `message`, `rows`, `user_pack_place` |

**입구.**

- `PacksPanel::new`, `PacksPanel::bind`, `PacksPanel::set_user_pack_place`(입력의 사용자 팩 자리, `Models::user_packs`, 꾸러미 PKG-HINT-G): `assembly_register.rs`의 패널 등록.
- `PackConfirmation`, `PackConfirmation::id`, `PacksPanel::answer_prompt`, `PacksPanel::resolve_confirmation`: 조립의 확인 창.
- `pack_state_text_in`, `registry_problem_fact_in`: AI 조작 `list_packs`(`crates/hbstudio/src/assembly_operate_look.rs`).

**주의.**

- 팩 파일 쓰기와 허용 기록은 엔진이 한다. 패널은 `PackAction`만 짓는다. 폴더 검사 말고는 확인 창에서 승인해야 보내고, 그때 같은 판(`revision`)이고 다시 지은 `PackAction`이 같아야 한다. 요청은 보인 판과 해시에 묶인다(`expected`).
- 허용과 개발 중 지정은 보인 팩 id를 친 것과 인터프리터 선언의 일치를 요구한다. 폴더는 절대 경로만 받는다. 기대 다이제스트 칸의 값은 모든 요청의 `expected_digest`로 가고, 목록에서 팩을 고르거나 설치한 폴더를 다시 검사할 때는 비운다. `.zip` 이름의 경로는 그 칸 없이 검사·설치가 꺼진다(패널은 키마다 파일 시스템을 보지 않는다).
- 엔진 세션이 없으면 폴더 검사만 `Station::start_session`으로 세션을 열고 `StationEvent::SessionReady`에 보낸다. 세션이 끝나면 쥔 것을 버린다. 바꾸는 요청이 성공하면 `Registries::reload`를 부른다.
- 상한: `CONFIRM_FILES_MAX` = 8, `CONFIRM_LINES_MAX` = 32(확인 글, `manager.rs`). 넘는 줄은 세고, 상세 목록에는 모두 있다.
- 행과 상세 줄은 배경에서 짓고, 언어가 바뀌면 다시 짓는다.
- 모르는 값은 `이 버전이 모르는 값` 뒤에 원문(I4). 허용된 상태(`PackState::Product`, `PackState::Enabled`)만 Info 아이콘이고 그 밖은 Warning이다.
- 기능 `fixtures`는 `src/fixtures/`만 켠다. gate: `deps`는 `hbs_ui`, `@model`, `@pure_data`이고 따로 걸린 규칙은 없다.

**시험.**

- `tests/` 폴더가 없다. `src/manager/tests.rs`(`manager.rs`의 `#[cfg(test)] mod tests`)가 본다: 허용 기록과 모르는 상태의 낱말, 허용에 검사한 폴더·정확한 id·지금의 확인이 필요한 것, 허용 기록 문제의 창 언어와 언어 바뀜, 단추마다의 이유, 파일이 많은 팩의 확인 글 한도와 `샌드박스 없음`의 자리, 고른 팩의 상세와 아이콘(Ctrl+C 포함), 꾸러미 PKX의 대화상자 단추·칸·보조 글, 찾아보기의 시스템 경로 창(시험 플랫폼의 `simulate_path_prompt_response`), 기대 다이제스트와 zip의 필수, 확인 글의 `다이제스트 일치`와 그 뜻.
- fixture: 시험 안에서 손으로 짓는 `PackReport`, `hbs_testkit::scratch_dir`의 빈 제품 자리.
- 명령: `.\tools\cargo.ps1 test -p hbs_view_packs --all-features`. 하류: `.\tools\cargo.ps1 test -p hbstudio --all-features`(`aic_f`, `fx_ui2c`, `fx_ui2d`, `run`, `surface`).

## hbs_view_monitor

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_monitor` | UI | 없음 | [hbs_view_monitor.md](../../interfaces/hbs_view_monitor.md) | 뷰 크레이트(패널 하나에 하나): 실시간 모니터와 수동 조작 | 파일 5개, 3014줄 |

**자리와 자료.**

- 자리: `MonitorPanel`은 dock 아래의 등록 패널 `hbstudio.panel.monitor`(`Region::Bottom`, `crates/hbstudio/src/assembly_register.rs`, 상수 `MONITOR`는 `crates/hbstudio/src/assembly_stage5.rs`)다. 팔레트의 같은 id 명령 `벤치: 모니터 열기`가 연다(`Assembly::stage5_command`). [ux.md 2.1](../../spec/ux.md#21-대응표-요구)의 「실시간 모니터와 수동 조작(아래)」 행.
- 스냅샷: `MonitorPanel::bind`가 받은 `Station`의 `StationSnapshot::monitor`(`ShownMonitor`: 벤치 연결이나 시뮬레이션 실행)와 그 `MonitorSnapshot`의 배치, 그리고 `BenchSnapshot`(지금의 관찰, 고른 파일, 정지 위치, 수동 결과의 목록 `manual_results`)이다([#hbs_station](#hbs_station)). 조립이 주는 것은 셋이다: `MonitorPanel::set_inputs`(`RegistrySnapshot`과 기록 폴더, `Assembly::registry_inputs`. 같은 레지스트리를 실행 패널의 `RunPanel::set_registry`에도 준다. 앞의 이름은 `monitor_inputs`였다, 꾸러미 FU-RUN2, main `9b3e1bb`), `MonitorPanel::set_run`(`RunFacts`, `Assembly::monitor_run`이 `hbs_runs`([#hbs_runs](#hbs_runs))의 `RunsEvent::Changed`에서 짓는다), `MonitorPanel::set_visible`(`Assembly::stage5_layout`).
- 사건·동작: 직접 선택의 [직접 선택 사전 점검·연결]이 `ScopeRequest`(`ManualBinding`)를 낸다. `Assembly::stage5_events`가 받아 `Assembly::inspect_with_scope`(사전 점검과 연결 확인)로 보낸다. [수동 요청]은 `Station::request_bench`에 `BenchRequest::Manual`을 보낸다. 보이는 동안 연결마다 한 번 `BenchRequest::Observe`를 보낸다. 폼의 [읽기]와 [동사]는 `ManualKind`를 고른다.

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_station`([#hbs_station](#hbs_station)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_catalog`([pure.md](pure.md#hbs_catalog)), 외부 `gpui`. 시험만: `hbs_testkit`. 쓰는 쪽: `hbstudio`.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 모니터 패널: 머리(누구의 값인지. 엔진이 닫은 벤치 연결은 `벤치 연결 <n> · 연결 안 됨`, 꾸러미 FU-RUN, main `db033b9`), 수동 폼, 관측 행의 가상 목록. 레벨 읽기를 정한다: 벤치는 `hbs_station::monitor::bench_readings`(관찰의 역할 타입 근거, 타입 선언, 그 능력의 검증 증거. 실행 패널과 같은 찾기 하나, 꾸러미 FU-RUN2, main `9b3e1bb`)의 답을 옮기고, 실행은 계획이 묶은 타입. 행이 누구의 값인지(`Whose`: 엔진 세션, 세션 이름, station의 실행 모니터 번호)가 바뀌면 머리가 바뀌는 갱신에서 행을 비운다(꾸러미 MON-FIX). 실행의 사실은 `RunFacts::monitor_from` 이상의 번호의 실행 모니터에만 쓰고, 남겨 둔 앞 실행의 사실은 그때 보이던 모니터의 번호에만 쓴다(꾸러미 MON-FIX2) | `MonitorPanel`, `RunFacts`, `MonitorHead`, `Whose`, `reading_levels`, `run_levels`, `head` |
| `series.rs` | 배치에서 고정 높이 행과 선택 상세를 짓는다. 역할.읽기.필드, 값·출처·원천 각각의 칸(`hbs_station::monitor::reading_text_parts_in`), 시계와 구간, 나이, 레벨 띠 순이다. 유실·읽기 실패·출처 바뀜·단위 바뀜에서 띠를 끊는다. 콘솔과 구독 문제는 독립된 행이다 | `rows`, `Row`, `Levels`, `ReadingInfo` |
| `results.rs` | 벤치 연결의 수동 결과 행(`ux.md` 7.2, 꾸러미 UXR-W3L): 새것부터, 요청과 결과 낱말과 기록의 자리, 끝난 읽기의 필드 | `ManualRow` |
| `form.rs` | 수동 조작 폼: 칸(글 칸이나 키트 콤보박스), 역할 요약, 효과 등급 줄, 요청 짓기와 가용성, 보내기, 그리기. 통신이 실을 수 없는 값의 줄 `<인자> · 보낼 수 없는 값(<고장의 글>)`은 고장의 글을 창의 언어로 받는다(`unsendable`, `WireError::message_in`, 꾸러미 FU-RUN2, main `9b3e1bb`). 표 아래의 줄(수동 줄 들)은 표의 글 열(머리 10 DIP과 칸 안쪽 0.25 rem)에서 시작한다(꾸러미 FU3-UI, 시험 `tests/form/controls.rs`의 `the_manual_row_starts_at_the_tables_text_column`) | `Controls`, `Field`, `MonitorPick`, `ManualFormFrame`, `SIMULATION_SESSION`, `ScopeRequest`, `draft` |
| `form/direct.rs` | 직접 선택: 벤치 파일의 장비, 끝점, 채널, 세션 역할, 타입@판, 안전 위치와 타입이 선언한 한계로 세션 바인딩을 짓는다 | `Direct` |
| `form/names.rs` | 고르는 칸의 이름(관찰과 레지스트리에서만)과 찾기, 효과 등급과 가드의 등급 | `roles`, `members`, `devices`, `channels`, `candidates`, `Effect`, `guard_effect` |

**입구.**

- `MonitorPanel::new`, `MonitorPanel::bind`: `assembly_register.rs`의 패널 등록.
- `MonitorPanel::set_visible`, `MonitorPanel::set_inputs`, `MonitorPanel::set_run`과 `RunFacts`: `assembly_stage5.rs`.
- `ScopeRequest`: `Assembly::stage5_events`가 받는다.
- `guard_effect`: `hbstudio`의 시험 `fx_ui3`이 엔진 규칙과 견준다. 시험이 읽는 것은 `MonitorPanel::rows`, `MonitorPanel::head`, `MonitorPanel::manual_form`, `MonitorPanel::picker`다.

**주의.**

- 보이지 않는 동안에는 아무것도 하지 않는다(`station_changed`가 곧바로 돌아간다). `Assembly::stage5_layout`이 아래 영역이 열리고 모니터가 활성 패널일 때만 켠다. 켜지면 연결마다 한 번 `BenchRequest::Observe`를 보낸다(`attempted`).
- 상한: 띠 하나의 표본은 `STRIP_SAMPLES_MAX`(4096, `crates/hbs_ui/src/debug_display.rs`)까지다. 넘으면 앞 표본을 버리고 행에 `일부 표본은 띠의 보관 범위 밖`을 붙인다.
- 띠는 타입이 레벨로 선언한 읽기만 그리고, 끊김은 `StripSample::Gap`이다. 세션이 바뀌면 행을 비워 두 세션의 값을 잇지 않는다.
- [수동 요청]의 단추는 그린 때의 `ManualRequest`를 쥐고, 누를 때 지금 폼의 것과 같은지 본다(`submit`). 가용성은 `BenchSnapshot::manual_available`이다. 가드, 한계, 확인은 엔진의 것이다(I12). 이 크레이트는 효과 등급을 보일 뿐이다.
- `guard_effect`는 엔진 가드의 규칙(`guard::bench_effect`)을 옮긴 것이다. 모니터는 엔진에 의존할 수 없어서 `hbstudio`의 `fx_ui3::monitor::the_guard_class_is_the_engines_bench_effect`가 둘을 맞춘다. 엔진 쪽을 고치면 이 함수도 고친다.
- 시뮬레이션 실행의 값(원천 `시뮬레이션`, I13)을 보이고 벤치가 연결되어 있지 않으면, 수동 컨트롤은 모두 `SIMULATION_SESSION`의 이유로 꺼진다.
- 배경 일: 행 짓기(`series::rows`)와 옛 행의 해제. 새 행이 준비되면 선택 인덱스의 계열 식별을 앞 행과 대조하고 달라졌으면 가상 목록의 선택을 비운다. 고르는 칸의 목록은 폼을 다시 지을 때 짓고 render에서 짓지 않는다.
- `hbs_testkit`은 dev 의존에 있지만 시험 코드가 부르지 않는다. gate: `deps`는 `hbs_ui`, `@model`, `@pure_data`이고 따로 걸린 규칙은 없다.

**시험.**

- `tests/`의 폴더는 `src`의 모듈이 `#[path]`로 묶는 단위 시험이다(통합 시험 실행 파일 없음).
  - `tests/form/controls.rs` ← `form.rs`: 친 동사가 지금의 판을 쓰고 옛 단추는 보내지 못하는 것, 벤치 상태 줄의 아이콘, 통신이 실을 수 없는 값의 글.
  - `tests/form/pickers.rs` ← `form.rs`: 창 없는 패널에서 칸마다의 목록, 효과 등급 줄과 경고, 목록 밖 이름의 거부, 키보드로 고르기, 직접 선택, 가드의 등급.
  - `tests/form/names.rs` ← `form/names.rs`: 이름과 효과 등급의 함수, `guard_effect`의 표.
  - `tests/levels/verification.rs` ← `lib.rs`: 읽기마다 묶인 장비와 능력의 검증 수준. 행의 레벨 여부와 증거가 `bench_readings`의 답 그대로인지.
  - `tests/session/mod.rs` ← `lib.rs`: 시뮬레이션 실행의 값과 머리, 꺼진 수동 컨트롤, 끝난 실행의 머리와 띠가 남는 것, 다른 실행의 사실, 벤치 연결의 머리, 닫힌 벤치 연결의 머리(`a_closed_bench_connections_head_says_it_is_disconnected`).
  - `series.rs` 안: 배치 유실의 끊김과 다른 시계의 나이, 행의 글이 실행 패널과 같은 `reading_text_in`의 글이고 제 능력의 수준인 것.
- fixture: `hbs_catalog::fixtures::demo_snapshot`, `hbs_catalog::fixtures::std_snapshot`, `hbs_station::fixtures::attach_bench`와 `BenchBarrier`, 시험 안에서 손으로 짓는 관찰과 배치.
- 명령: `.\tools\cargo.ps1 test -p hbs_view_monitor --all-features`. 하류: `.\tools\cargo.ps1 test -p hbstudio --all-features`(`fx_mon`, `fx_simmon`, `fx_ui3`, `surface`).

## hbs_view_run

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_run` | UI | 없음 | [hbs_view_run.md](../../interfaces/hbs_view_run.md) | 패널 하나에 하나: 실행·디버그 패널과 그 실행 설정 대화상자 | 파일 13개, 9666줄 |

**자리와 자료.**

- 자리: 셋이다. 실행·디버그 패널(`RunPanel`)은 dock 아래 영역의 패널 `hbstudio.panel.run`(`PANEL_RUN`, 제목 `실행·디버그`)이다. `crates/hbstudio/src/assembly_register.rs`의 `registry`가 `Region::Bottom`에 등록하고, 작업공간에 분석이 있을 때(`Models::analysis`)만 등록한다. 실행 설정(`RunSettingsView`)은 셸의 대화상자 `hbstudio.dialog.run_settings`(`RUN_SETTINGS_DIALOG`)다. `crates/hbstudio/src/assembly_run.rs`의 `Assembly::open_run_settings`가 패널의 `RunServices`를 복제해 연다. 중단점 목록(`BreakpointList`)은 실행 패널의 `PanelTab::Breakpoints` 안에 그리는 하위 엔티티다. 출력은 같은 패널의 `PanelTab::Output`이다. 화면 규칙은 [ux 2.1](../../spec/ux.md#21-대응표-요구)의 「실행·디버그 패널(아래)」 행, [ux 7](../../spec/ux.md#7-실행디버그와-키), [ux 7.1](../../spec/ux.md#71-키-요구)이다.
- 스냅샷: 서비스 묶음 `RunServices`가 `hbs_station::Station`, `hbs_runs::Runs`, `hbs_workspace`의 `Documents`, `Analysis`, `Navigator`, `WorkspaceContext`, `Project` 엔티티를 지닌다. 패널은 `hbs_runs::RunsSnapshot`(`current`의 `RunView`, `last`, `last_choices`, `series`)을 `RunsEvent::Changed`로 받아 `RunPanel::show`에서 `RunFrame`을 짓는다. `hbs_station::StationSnapshot`(엔진, 세션, 모니터)과 `hbs_workspace::ContextSnapshot`(DUT 프로필, 대상)도 읽는다. 설정 창의 틀은 `RunSettingsFrame`이다.
- 사건·동작: 패널은 `RunPanelEvent`(`Settings`, `Notice`), `RevealReview`, `ShowResults`, `ReplayChanged`, `OperationStep`을 낸다. 앞의 것은 `crates/hbstudio/src/assembly_window.rs`의 `Assembly::open_main_window`가 받는다(`Settings`는 `hbs_shell::RUN_START`를 돌린다). `RevealReview`, `ShowResults`, `ReplayChanged`와 목록의 `BreakpointListEvent::GoTo`, `BreakpointPrompt`는 `assembly_run.rs`의 `Assembly::register_run_events`가, `OperationStep`은 `assembly_operate.rs`의 `Assembly::operate_events`가 받아 `assembly_operate_run.rs`의 `Assembly::operate_launch`로 넘긴다. 설정 창은 `RunSettingsEvent::Close`와 `ImageFileWanted`를 내고 `Assembly::open_run_settings`가 받는다(답은 `RunSettingsView::set_image`). 동작 메서드: `RunPanel::stop`, `RunPanel::rerun`(`Assembly::run_command`), `BreakpointList::perform`(`Assembly::breakpoint_command`, 명령 id는 `crates/hbstudio/src/commands_brk.rs`의 `action_of`), `RunPanel::debug_command`, `RunPanel::replay_command`(`assembly_stage5.rs`의 `Assembly::stage5_command`), `RunPanel::start_replay`(`Assembly::open_plan_replay_of`), `RunPanel::start_reason`, `RunPanel::stop_reason`, `RunPanel::start_for_operation`(`assembly_operate_run.rs`).

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_station`([#hbs_station](#hbs_station)), `hbs_runs`([#hbs_runs](#hbs_runs)), `hbs_workspace`([#hbs_workspace](#hbs_workspace)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_text`([pure.md](pure.md#hbs_text)), 외부 `gpui`. 시험만: `hbs_testkit`. 쓰는 쪽: `hbstudio`([#hbstudio](#hbstudio)). 레지스트리는 `hbs_workspace::scenario_file::RegistrySnapshot`으로 받아 `hbs_catalog`에 의존하지 않는다.

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 공개 타입과 다시 내보내기. 서비스 묶음, 틀, 사건, AI 조작의 시작 꼴, 호스트가 주는 함수 타입. `OperationStart`는 검사한 파일의 핸들 `selected`와 열린 프로젝트의 뿌리 `project`(앱이 연 폴더, 판정 J84)를 지닌다. AI 조작의 글이 자리를 말하는 함수(계약 59의 7절, 꾸러미 FU3-FIX-A, main `899fadf5`): 크레이트 안의 `operation_place`(프로젝트 아래면 뿌리에서의 상대 경로, 그 밖은 `실행 입력` / `Run input`), `engine_place(lang, root, engine, path, other)`(프로젝트 아래면 상대 경로, 엔진의 파일은 `엔진 프로그램` / `Engine program`, 엔진을 띄우는 폴더 자신만 `엔진 폴더` / `Engine folder`, 그 밖은 부른 쪽이 준 역할 `other`. 대소문자나 `\\?\`가 다른 철자도 같은 자리다. 2회차. `other`는 판정 J96의 7, 꾸러미 BB3-FIX-OP: 앞에는 그 밖이 모두 `엔진 폴더`였다), 실행 쪽의 역할 `RUN_INPUT`(`실행 입력` / `Run input`. 벤치 요청은 조립이 `벤치 입력`을 준다), 정거장 거부의 엔진 파일 `station_engine`(2회차), 실행 입력 까닭의 `run_inputs_reason_with_paths`, 엔진이 쓴 글이 든 시작 실패를 조작에 알리는 `engine_words_placed`(자리는 `operation_place`, 꾸러미 FU3-FIX-E, 판정 J91). 단위 시험이 있다 | `RunServices`, `RunFrame`, `RunSettingsFrame`, `RunPanelEvent`, `OperationStep`, `OperationStart`, `StartedByWords`, `LoopRounds`, `run_inputs_reason`, `run_inputs_reason_with_paths`, `engine_place`, `station_engine`, `RUN_INPUT` |
| `panel.rs` | 실행 패널 엔티티. 모델 사건을 받아 `show`에서 틀, 위치 줄, 끝 사실, 차례 줄, 들여다보기, 사람의 줄을 짓고 그린다. 머리 도구와 실행 상태 칩, 검사·중단점·출력 탭, 시작·정지의 가용성. 여러 프로필 실행의 DUT 행도 Run 구역의 키 칸(58 DIP)을 쓴다(꾸러미 FU3-UI, 시험 `the_profile_rows_of_a_series_share_the_run_sections_key_column`). AI 조작에 주는 [시작]의 판단은 `RunStartBlock::answer_with_paths`, `clause_with_paths`가 엔진 원인의 자리를 `show`가 고른 이름으로 싣고, `RunStartBlock::engine()`이 그 엔진의 파일을 준다. `start_for_operation`은 그 판단의 거부를 `engine_place`의 자리로 말한다(꾸러미 FU3-FIX-A, main `899fadf5`). 출력 탭(`run-output`)은 `console.rs`의 `Console`이고, 넘치면 키트의 세로 막대를 보이고, 탭이 그려지지 않는 프레임에서는 그 틀을 비운다. 시험용 접근자 `RunPanel::output_scrollbar`, `RunPanel::review_scrollbar`(실행 전 확인의 줄 목록 막대). 재생 시계 행의 키는 `hbs_workspace::plan_words::POSITION`이고 선택자는 `run-plan-row:<키> · <시계>`다(검토 BB3-UI의 F1·F6과 같은 꼴, 꾸러미 BB3-FIX-REST) | `RunPanel`, `create_run_panel`, `RunPanel::start_reason`, `RunPanel::stop_reason`, `RunPanel::start_for_operation`, `RunStartBlock::answer_with_paths`, `RunStartBlock::engine`, `RunPanel::output_scrollbar`, `RunPanel::review_scrollbar`, `RevealReview`, `ShowResults` |
| `launch.rs` | 시작의 조정자. 입력 확인, 저장, 분석 대기, 실행 묶음의 다시 읽기와 그 다이제스트(`read_suite`, `with_suite`, 꾸러미 SUITE-G), 수락한 줄의 확인, 엔진 세션 열기(`Station::start_session`), `Runs::start_with`, 세션 사건 전달(`Runs::receive`), 여러 프로필의 차례(`Runs::begin_series`), 디버그 실행 중의 중단점 교체. 조작의 시작이 실패하면 같은 실패를 화면의 글(자리는 경로)과 조작에 알리는 글(자리는 `operation_place`)로 두 번 짓는다: `fail_placed`, `fail_with`, `operation_unavailable_placed`, 그 뿌리는 `operation_root`다. 시작을 기다리는 동안의 제어 통로 끝과 클라이언트 오류는 `fail_engine`이 짓는다: 화면은 엔진의 글을 쓴 그대로, 조작의 글은 그 자리를 `operation_place`로(꾸러미 FU3-FIX-E, 판정 J91). AI가 시작한 실행은 사람 대신 저장하지 않는다: 실행 입력의 문서에 저장 안 된 편집이 있으면 저장하지 않고 `OperationStep::Unavailable(저장 안 된 편집 {자리})`로 끝낸다(판정 J89의 N1, 2회차). 사람의 시작은 그대로 먼저 저장한다(EXE-8). 꾸러미 FU3-FIX-A, main `899fadf5` | `Launch`, `LaunchEvent`, `LaunchChoice` |
| `settings.rs` | 실행 설정 대화상자. 범위, 테스트 파일, 실행 묶음(고르면 항목의 행, 선언한 프로필. 꾸러미 SUITE-G), 이미지, 실제 속도, DUT 프로필, 대상, 디버그의 행을 키트 트리에 싣는다. 행과 이미지 이름(`hbs_workspace::DutDocumentReader`)은 배경에서 구한다. 일반 행의 선택과 적용을 나누고 하단 초점은 취소→실행 순이다 | `RunSettingsView`, `create_run_settings`, `RunSettingsView::confirm`, `RunSettingsFrame::confirm_label` |
| `review.rs` | 수락한 줄의 실행 전 확인 화면. 줄 커서와 키로 끝까지 읽는다. 줄 목록(`reviewed-run-lines`, 높이 `LIST_HEIGHT` 180 DIP의 `uniform_list`)은 넘치면 `Prompt`가 쥔 키트의 세로 막대를 보인다. 패널과 실행 설정이 같은 `Prompt`를 쓴다(꾸러미 BB3-FIX-REST) | `Prompt`, `surface` |
| `breakpoints.rs` | 중단점 목록. 열린 문서의 중단점과 프로젝트가 지닌 중단점에서 행을 배경에서 짓고, 켜고 끄기·지우기·줄로 가기·모두 지우기 물음 | `BreakpointList`, `BreakpointAction`, `BreakpointListRow`, `BreakpointPrompt`, `LINE_TEXT_CHARS_MAX` |
| `panel/inspect_table.rs` | 멈춘 시점의 읽기·값·출처·원천·시계 열의 폭을 재고 같은 관찰·언어·글꼴의 치수를 재사용한다. 읽지 못한 값·출처·시계와 호스트가 아는 원천을 구분한다 | `RunPanel`의 Inspect 표 |
| `debug_controls.rs` | 디버그 띠. 그린 실행과 관찰 토큰으로만 조작을 보낸다(`Runs::debug_control`). 벤치 멈춤의 남은 시간 | `DebugFrame`, `RunPanel::debug_command`, `RunPanel::refresh_clock` |
| `replay.rs` | 실행이 없을 때의 계획 재생. 재생을 배경에서 움직이고 바탕의 바뀜을 알린다. 위치와 시계의 낱말(`계획 재생 · 계획`, `계획 시간 · 상대 시계`)은 `hbs_workspace::plan_words`의 `POSITION`, `RELATIVE`다(꾸러미 FU3-KIT) | `ReplayStart`, `ReplayFrame`, `ReplayChanged`, `PLAN_REPLAY`, `RunPanel::start_replay`, `RunPanel::replay_command` |
| `person.rs` | 엔진이 묻는 사람의 줄과 그 답 단추, 답 없이 끝난 줄의 끝 | `PersonFrame`, `PersonEndFrame`, `RunPanel::answer_person` |
| `inspection.rs` | 멈춘 디버그 실행의 들여다보기 행: 잡은 자원, 타깃 상태, 관측자, 모니터의 역할 읽기. 값의 글은 `hbs_station::monitor::reading_text_in`이다(꾸러미 FU-RUN, main `db033b9`). 벤치 값의 검증 수준은 그 실행의 연결의 관찰과 조립이 준 레지스트리로 `hbs_station::monitor::bench_readings`가 찾는다(`bench_levels`, 꾸러미 FU-RUN2, main `9b3e1bb`). 시뮬레이션 실행의 모니터는 엔진 세션, id, `RunView::monitor_from`으로 찾는다(`monitor_of`, 꾸러미 MON-FIX2) | `INSPECTION_ROWS_MAX`, `lines` |
| `inspect_rows.rs` | Inspect 탭의 「멈춘 까닭」과 「이름」 표(꾸러미 UXR-W3J, UXR-T1): 고르기 하나, Enter와 두 번 누르기는 그 줄로, Ctrl+C는 복사 | `InspectRows`, `RowActivated` |
| `console.rs` | 출력 탭의 콘솔(꾸러미 UXR-W3L): 모니터가 지닌 모든 줄의 가상 목록. 밀려난 줄이 있으면 그 수가 먼저 선다 | `Console` |
| `end_facts.rs` | 끝난 실행의 기록 사실 줄과 판정 요약 줄. 넘긴 슬롯마다의 경고 줄(꾸러미 SLOT-G) | `END_FACTS_MAX`, `lines`, `summary` |
| `series.rs` | 여러 DUT 프로필 실행의 차례 줄 | `lines` |

**입구.** `create_run_panel`과 `RunServices::new`가 처음 읽을 곳이다(조립의 `registry`가 부른다). 시작 흐름은 `launch.rs`의 `Launch`다: 패널과 설정 창이 같은 하나를 쓴다. AI 조작은 `RunPanel::start_for_operation`, `RunPanel::start_reason`, `RunPanel::stop_reason`, `RunPanel::set_started_by_words`로 들어온다(`assembly_operate_run.rs`, `assembly_operate.rs`). 반복 회차의 전체는 조립이 `RunPanel::set_loop_rounds`로 준다(`assembly_run.rs`의 `loop_rounds`). 레지스트리는 조립이 `RunPanel::set_registry`로 준다(`assembly_stage5.rs`의 `registry_inputs`, 모니터와 같은 스냅숏. 꾸러미 FU-RUN2, main `9b3e1bb`).

**주의.**

- 상한: `LINE_TEXT_CHARS_MAX` 60, `END_FACTS_MAX` 8, `INSPECTION_ROWS_MAX` 8. 안의 것: `PROMPT_FILES_MAX` 8(`breakpoints.rs`, 모두 지우기 물음이 적는 파일 수), `PAGE_LINES` 4(`review.rs`), `LIST_HEIGHT` 180 DIP(`review.rs`, 실행 전 확인의 줄 목록 높이. 꾸러미 BB3-FIX-REST).
- gate: `layers.json`의 `deps`는 `hbs_ui`, `@model`, `@pure_data`다. 이 크레이트는 IO 크레이트에 닿지 않는다.
- `Launch`는 `RunServices` 하나에 하나다(`coordinator`를 `Rc`로 나눈다). 설정 창은 패널의 묶음을 복제해 받아야 같은 시작을 본다. `RunServices::new`를 새로 부르면 둘째 조정자가 생긴다.
- [시작]·[정지]의 판단은 `RunPanel::start_reason`, `RunPanel::stop_reason` 하나다. 단추, `shell.run.start`·`shell.run.stop`, AI 조작이 함께 부른다. 둘째 판단을 짓지 않는다.
- 배경 일: 설정의 행(`Computed`)과 이미지 이름 읽기, 중단점 행(`make_rows`), 재생의 움직임, 디버그 실행의 중단점 풀기. 타이머는 벤치 멈춤의 남은 시간(`refresh_clock`)과 사람의 줄의 남은 시간(`refresh_person`)뿐이고 그것이 있을 때만 돈다.
- 한 번만 보낸다(I7): 보낸 정지의 답을 기다리는 동안 [정지]는 꺼지고, 디버그 조작은 그린 토큰으로만 간다. 위치의 원천을 섞지 않는다(I5): 패널은 실행과 계획 재생만 지니고 기록 걷기는 `hbs_view_results`의 것이다.
- 중단점 목록과 단추의 키 순서는 `BREAKPOINTS_TAB`에서, 사람의 답은 `PERSON_TAB`에서 시작한다. 중단점 목록 열기 명령은 `RunPanel::select_tab(PanelTab::Breakpoints, …)` 뒤 목록으로 포커스를 옮긴다. 끝난 실행의 **더 보기 → 결과 보기**는 `RunPanel::show_results`가 `ShowResults`를 내고 조립이 그 실행의 기록과 결과 트리를 연다.
- 이 크레이트는 기록의 타입을 읽지 않는다: 시작한 쪽의 행 글은 호스트가 준다(`StartedByWords`).

**시험.** 통합 시험 하나 `tests/hbs_view_run.rs`가 세 폴더를 묶는다.

- `tests/surface/`: 두 생성자가 받은 모델을 지니고, 실행이 없으면 단계 낱말이 없다.
- `tests/run/`: 패널과 설정의 틀, 거부 이유, 정지, 끝 상태(`mod.rs`), 꾸러미별 무리(`fx_start.rs` 설정의 파일·프로필·이미지, `fx_brk.rs` 중단점 목록, `fx_live.rs` 들여다보기, `fx_ask2.rs`·`fx_ask3.rs` 사람의 줄, `fx_res.rs`·`fx_ui2d.rs`·`fx_ui2e.rs`·`fx_ui3.rs`·`fx_clean.rs` 끝난 실행의 줄, `fx_ui2.rs`·`fx_ui2b.rs` 실행 화면, `suite_g.rs` 실행 묶음의 설정과 패널, `aic_p.rs` 판단 함수, `second_stop.rs` 두 번째 정지, `fu_run2.rs` 벤치 값마다 제 능력의 검증 수준과 레지스트리·관찰이 없을 때, `op_failure.rs` 조작의 시작이 실패한 글의 자리). `fx_live`와 `fu_run2`는 `fixtures` 기능에서만 든다. 꾸러미 SLOT-G의 `slot_g.rs`(끝난 실행의 슬롯 시간 넘김 행).
  - `op_failure.rs`(검토 BB3-UI의 F4, 꾸러미 BB3-FIX-OP): 재생 엔진으로 조작의 시작을 실패시킨다. 엔진 파일 없음(`a_missing_engine_is_told_by_its_role_and_shown_by_its_path`), 엔진의 오류 답(`an_engines_error_is_told_with_its_places_and_shown_as_written`), 받을 수 없는 엔진 줄로 끝난 제어(`an_engines_line_the_control_ends_on_is_told_with_its_places`). 조작에 알린 글에 호스트 절대 경로가 없고 자리 이름이 있으며, 패널의 알림은 경로를 쓴 그대로인지 본다.
  - `uxr_w3l.rs`의 `every_kept_line_is_in_the_list_and_only_those_in_view_are_drawn`, `fx_ui2.rs`의 `accepted_lines_taller_than_their_box_show_the_kit_bar`(꾸러미 BB3-FIX-REST: 출력 탭과 실행 전 확인 줄 목록의 막대).
- 자료: `hbs_runs::fixtures`의 손 스냅숏과 손 기록, `fixtures/s1/runs/`, `fixtures/s3/control/c_digest.transcript`, `fixtures/s7/ends/`, `fixtures/s9/operator/`의 손 기준, 손 대본 `tests/run/second-stop.peer`, `debug-second-stop.peer`, `bench-person.peer`, `op-error.peer`, `op-ended.peer`(뒤의 둘은 `op_failure.rs`가 스크래치 경로를 넣어 쓴다).
- `tests/run/mod.rs`, `second_stop.rs`, `fx_ask3.rs`, `op_failure.rs`는 빌드 폴더의 `hbs-peer.exe`(`hbs_testkit`의 실행 파일)를 복사해 엔진으로 쓴다. `testBins.map`이 이 크레이트에 `hbs_testkit`을 둔다(꾸러미 FU-TOOL, main `e7fef78`).
- `src` 안의 단위 시험: `debug_controls.rs`와 `person.rs`의 `mod tests`, `settings.rs`의 `mod confirm_words`, `lib.rs`의 `mod operation_words`(조작의 글의 자리: `an_engines_locations_are_named_by_their_places_in_an_operations_words`, `a_run_input_is_named_from_the_open_project_or_by_its_role`, 꾸러미 FU3-FIX-A. 앞의 시험은 꾸러미 BB3-FIX-OP가 늘렸다: 엔진 폴더 자신만 `엔진 폴더`, 그 밖은 `other`, 다른 철자도 같은 자리).
- 고친 뒤: `.\tools\cargo.ps1 test -p hbs_view_run --all-features`(gate는 `--all-features`로 돌린다). 하류: `.\tools\cargo.ps1 test -p hbstudio --all-features`(`crates/hbstudio/tests/`의 `fx_brk/`, `fx_replay/`, `fx_start/`, `fx_live/`, `fx_ask2/`, `fx_ui2b/`, `aic_p/`, `run/`).

## hbs_view_results

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_results` | UI | 없음 | [hbs_view_results.md](../../interfaces/hbs_view_results.md) | 패널 하나에 하나: 결과와 실행 이력 | 파일 9개, 5054줄 |

**자리와 자료.**

- 자리: dock 아래 영역의 패널 `hbstudio.panel.results`(`PANEL_RESULTS`, 제목 `결과`)다. `crates/hbstudio/src/assembly_register.rs`의 `registry`가 `Region::Bottom`에 늘 등록한다. 왼쪽은 실행 이력 트리, 오른쪽은 고른 기록의 트리와 단추 줄이다. 화면 규칙은 [ux 2.1](../../spec/ux.md#21-대응표-요구)의 「결과와 실행 이력」 행과 [ux 7](../../spec/ux.md#7-실행디버그와-키)의 기록 걷기다.
- 스냅샷: 서비스 묶음 `ResultsServices`가 `hbs_runs::Runs`, `hbs_workspace::Documents`, `hbs_workspace::Navigator`를 지닌다. 이력은 `RunsSnapshot`의 `history`(`HistoryState`), 기록은 `RunsEvent::Opened`나 조립의 `ResultsView::show`로 오는 `hbs_runs::RunResults`다. 줄 연결은 열린 문서의 `hbs_workspace::DocumentSnapshot`과 견주고, 줄 이동의 답은 `NavLineEvent`로 받는다. 보기의 틀은 `ResultsFrame`과 `ShownRecord`다.
- 사건·동작: `ResultsEvent::Notice`와 `RemovalPrompt`를 낸다. `crates/hbstudio/src/assembly_window.rs`의 `Assembly::open_main_window`가 받는다: 물음은 셸의 물음 창에 열고, 답은 `assembly_tabs.rs`의 `Assembly::prompt_event`가 `ResultsView::removal_answer`로 돌려준다. 동작 enum은 `RecordAction`(열다섯, `RecordAction::ALL`)이고 `ResultsView::action_reason`과 `ResultsView::perform`이 받는다. 팔레트는 `assembly_commands.rs`의 `results_action_of`로 고르고, 디버그 키는 `assembly_stage5.rs`의 `Assembly::stage5_command`가 `ResultsView::record_command`로 보낸다. 끝난 실행의 기록은 `assembly_run.rs`의 `Assembly::runs_event`가 `ResultsView::show`나 `ResultsView::show_unavailable`로 준다. 조립은 `cx.observe`로 기록 걷기의 움직임을 보고 실행 패널의 계획 재생을 끝낸다(`Assembly::register_run_events`).

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_runs`([#hbs_runs](#hbs_runs)), `hbs_workspace`([#hbs_workspace](#hbs_workspace)), `hbs_record`([pure.md](pure.md#hbs_record)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_text`([pure.md](pure.md#hbs_text)), 외부 `gpui`. 시험만: `hbs_testkit`. 쓰는 쪽: `hbstudio`([#hbstudio](#hbstudio)).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 공개 타입: 서비스 묶음, 행과 기록의 틀, 줄 연결 상태, 오류, 사건, 동작, 물음. AI 조작이 쓰는 글 함수를 다시 내보낸다 | `ResultsServices`, `ShownRecord`, `ResultRowRecord`, `LinkState`, `ResultsFrame`, `RecordAction`, `RemovalPrompt`, `PathGuard`, `test_page_evidence`, `end_state_text_in` |
| `view.rs` | 결과 보기 엔티티. 이력과 기록의 두 키트 트리, 모델·문서·탐색 사건, 기록 읽기와 줄 비교를 배경에 맡기고, 행에서 줄로 가기(`Navigator::request_line`) | `ResultsView`, `create_results`, `ResultsView::show`, `ResultsView::go_to`, `ResultsView::go_to_cause`, `ResultsView::go_to_unrun` |
| `view/actions.rs` | 단추를 팔레트의 동작으로: 쓸 수 없는 이유와 수행. 내보내기 판단을 기록 하나로 나눈 함수 | `ResultsView::action_reason`, `ResultsView::export_reason`, `ResultsView::perform` |
| `view/export.rs` | 고른 기록을 JUnit XML, CSV, 줄 단위 CSV로 내보내기. 경고, 시스템 경로 창, 바꾸기 물음, 모델의 쓰기(`Runs::export_record`) | `ResultsView::set_path_guard` |
| `view/failures.rs` | 실패만 보기와 이전·다음 실패 | `toggle_failures_only`, `go_to_failure` |
| `view/playback.rs` | 기록 걷기. 보기마다 따로 걷고(배경), 위치 줄, 열린 문서의 중단점을 기록 줄에 맞추기, 원본 줄로 가기 | `ResultsView::record_command`, `ResultsView::follow_position`, `Walk` |
| `view/remove.rs` | 기록 하나와 표시한 여러 기록의 삭제 확인과 그 답(`Runs::select_removals`) | `ResultsView::ask_removal`, `ResultsView::removal_answer` |
| `record.rs` | 기록에서 트리 행을 짓고(`read`), 실행 당시 원문과 열린 문서를 줄 비교한다(`compare`). 증거 행의 글. 이력의 원천은 키트 트리에 펼침 칸을 두지 않는다고 답해(`reserve_chevron_space`가 `false`) 이력 행의 시각이 행의 여백에서 시작한다(꾸러미 FU3-UI, 시험 `a_history_row_starts_at_its_padding`). 계산 값의 근원 줄(`Item::inputs`: 툴팁과 상세, 꾸러미 CALC-G). 실행 묶음의 기록은 묶음 범위의 준비, 항목마다의 무리(머리 행과 그 아래 행), 묶음 중단 행, 묶음 범위의 정리로 짓는다(꾸러미 SUITE-G). 넘긴 슬롯의 테스트 행 표시와 넘김 행(`Builder::overruns`, 꾸러미 SLOT-G). | `Item`, `Items`, `read`, `compare`, `tests_evidence_in`, `test_page_evidence` |
| `words.rs` | 판정, 원천, 출처, 끝 상태, 시각, 문맥, 거부, 찢긴 줄의 글. 판정 낱말은 `hbs_runs`의 표를 부르고 아이콘만 정한다. 시작한 쪽의 행(`started_by`)도 글은 `hbs_record`의 `StartedByRecord::text_in`이 짓고 이 보기는 아이콘(`warns`면 Warning)만 정한다(꾸러미 FU-GB, main `af19d08`). 그 사실은 키 없는 한 줄 `HeaderFact::line`이고 상세는 키트의 `UiStyle::section_line`으로 줄을 가로질러 그린다: 지은 글을 다시 자르거나 빈 키로 채우지 않는다(검토 BB3-UI의 F9, 꾸러미 BB3-FIX-UI. 앞에는 `split_once(" · ")`로 키 칸 `시작`을 떼었다). 계산 값의 출처는 `hbs_runs::origin_text_in`, 근원 줄은 `inputs`(꾸러미 CALC-G). 판정 줄 근거의 `k번째 사건`과 끝 읽기의 늦음(꾸러미 SLOT-G). | `verdict`, `evidence`, `stage`, `end`, `TORN_SHOWN_BYTES`, `HeaderFact::line` |

**입구.** `create_results`와 `ResultsServices::new`(조립의 `registry`). 기록을 보이는 길은 `ResultsView::show`, 단추와 팔레트의 길은 `ResultsView::perform`이다. AI 조작은 `ResultsView::export_reason`(`assembly_operate_act.rs`), `test_page_evidence`, `end_state_text_in`(`assembly_operate_look.rs`)을 부른다.

**주의.**

- 상한: `TORN_SHOWN_BYTES` 96(`words.rs`, 찢긴 줄이 보이는 바이트), `NAMED_MAX` 8(`view/remove.rs`, 삭제 확인이 이름을 적는 기록 수).
- gate: `deps`는 `hbs_ui`, `@model`, `@pure_data`다.
- 배경 일: 이력 행(`set_history`), 기록 행(`record::read`), 줄 비교(`record::compare`), 걷기의 걸음. 바뀐 자료를 버리는 것도 배경에서 한다. render는 지은 행만 그리고, 트리는 키트의 가상 트리다. `ResultsFrame`의 `rows_built`, `visible_rows`는 마지막 paint의 값이다.
- 낱말은 `hbs_runs`의 표 하나다(`verdict_text_in` 같은 것). 이 보기에 판정 낱말의 사본을 두지 않는다. 실행 패널도 같은 표를 쓴다.
- 내보내기 바이트는 모델의 것이다(`hbs export`와 같다). 보기는 `hbs.exe`를 띄우지 않는다. 벤치가 연결된 동안 경로 창 앞의 경고는 조립이 준 `PathGuard`로 안다.
- 내보내기의 가용성은 `ResultsView::export_reason` 하나다: 단추와 AI 조작이 함께 부른다.
- 기록 걷기는 기록만 읽는다: 엔진과 장비에 아무것도 보내지 않는다. 위치의 낱말은 `기록`이다(I5).

**시험.** 통합 시험 하나 `tests/hbs_view_results.rs`가 세 폴더를 묶는다.

- `tests/surface/`: 보기가 받은 서비스 셋을 지닌다.
- `tests/results/`: 손 기록의 증거, 끝 상태, 미완, 거부 머리, 줄 연결과 번호 붙은 탐색 사건(`mod.rs`, 탐색 사건을 지켜보는 도우미 `Probe`는 `navigation.rs`), 실패와 끝의 낱말(`painted_failures.rs`), 꾸러미별 무리(`fx_res.rs` 실패만 보기·내보내기·뒤로 걷기·여러 기록 지우기, `fx_meas2.rs` 줄 단위 CSV, `bb_fg.rs` 끝나지 않은 기록의 내보내기, `fx_ui2.rs`·`fx_ui2b.rs`·`fx_ui2c.rs`·`fx_ui2d.rs`·`fx_ui2e.rs`·`fx_ui3.rs`·`fx_clean.rs` 문맥·원인·찢긴 기록·정지·끝의 행, `fx_mrg2.rs` 입력 경로, `fx_ask2.rs` 사람의 답, `started_by.rs` 시작한 쪽, `suite_g.rs` 실행 묶음의 항목별 무리). 꾸러미 SLOT-G의 `slot_g.rs`(테스트 행의 넘김 경고, 넘김 행, 근거의 `k번째 사건`·끝 읽기의 늦음).
- `tests/results/history_selection.rs`, `presentation.rs`, `words.rs`는 통합 시험에 들지 않는다. `src/view.rs`, `src/record.rs`, `src/words.rs`가 `#[path]`로 단위 시험 모듈로 싣는다. `src/view/export.rs`에 단위 시험 `mod offered`가 있다.
- 자료: `fixtures/s1/runs/`, `fixtures/s2/runs/`, `fixtures/s7/`, `fixtures/s9/operator/`, `fixtures/s10/control/agent-started.run.jsonl`의 손 기준, `hbs_runs::fixtures`와 `hbs_record::fixtures`의 손 기록. 기록은 실행 폴더에 두고 디스크에서 연다.
- 고친 뒤: `.\tools\cargo.ps1 test -p hbs_view_results --all-features`. 하류: `.\tools\cargo.ps1 test -p hbstudio --all-features`(`crates/hbstudio/tests/`의 `fx_res/`, `bb_fg/`, `aic_f/`, `run/`).

## hbs_view_conversation

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_conversation` | UI | 없음 | [hbs_view_conversation.md](../../interfaces/hbs_view_conversation.md) | 패널 하나에 하나: AI 대화와 AI 조작 카드 | 파일 8개, 5684줄 |

**자리와 자료.**

- 자리: dock 오른쪽 영역의 패널 `hbstudio.panel.conversation`(`CONVERSATION`, 제목 `대화`)이다. `crates/hbstudio/src/assembly_register.rs`의 `registry`가 `Region::Right`에 등록하고 `Panel::formerly_in`으로 옛 자리 `Region::Auxiliary`를 둔다: 그 자리를 저장한 배치는 거기서 연다. 화면 규칙은 [ux 1](../../spec/ux.md#1-화면-배치), [ux 2.1](../../spec/ux.md#21-대응표-요구)의 「AI 대화와 검토」 행, [ux 8](../../spec/ux.md#8-ai-대화와-검토), [ux 8.1](../../spec/ux.md#81-화면-요소)이다.
- 스냅샷: 서비스 묶음이 없고 `hbs_assist::Assist` 엔티티 하나를 받는다. 대화는 `hbs_assist::ConversationSnapshot`(`Assist::conversation`), 조작 카드는 `hbs_assist::operate::OperateSnapshot`(`Assist::operations`), 변경 요약 막대는 `hbs_assist::ReviewSnapshot`(`Assist::review`, 수는 `ReviewSnapshot::summary`)이다. 패널은 모델을 `cx.observe_in`으로 보고 바뀔 때마다 `ConversationPanel::show_operations`를 스스로 부른다.
- 사건·동작: `ConversationAction`(고르기, 첨부, 보내기, 취소, 권한 카드의 답, `AnswerOperation`, `RevokeAllowed` 같은 갈래)을 낸다. `crates/hbstudio/src/assembly_assist.rs`의 `Assembly::assist_events`가 받아 `Assembly::chat`으로 넘긴다(`AnswerOperation`은 `Assist::answer_card`, `RevokeAllowed`는 `Assist::revoke_allowed`). 팔레트의 첨부·닫기는 `assembly_commands.rs`의 `Assembly::conversation_command`가 패널 대신 같은 갈래를 낸다. 키 동작 `AllowOnce`, `RejectOnce`(선언 `CONVERSATION_KEYS`와 묶음 짓기 `key_binding`, 문맥 `HbsConversation`. 등록은 조립의 적용 함수, 꾸러미 KEY-G1)는 포커스가 있는 카드에 간다. 조립이 부르는 메서드: `ConversationPanel::attachment_choices`, `ConversationPanel::attachment_labels`, `ConversationPanel::sent`.

**의존.** 쓰는 것: `hbs_assist`([#hbs_assist](#hbs_assist)), `hbs_ui`([#hbs_ui](#hbs_ui)), 외부 `gpui`. 쓰는 쪽: `hbstudio`([#hbstudio](#hbstudio)).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 대화 패널 엔티티. 에이전트 고르기, 띄우기 전 확인, 입력란, 기록 행(메시지의 줄을 보이는 폭에서 감은 문단, 기록 안의 권한 카드, 조작 카드)을 모델이나 언어가 바뀔 때 짓고 가상 목록으로 그린다. 변경 요약 막대, 키, 고른 행의 복사. 권한 카드는 여백 위아래 8, 좌우 10 DIP이고 제목·대상·단추 사이가 8 DIP다(꾸러미 FU3-UI) | `ConversationPanel`, `ConversationAction`, `ConversationRefusal`, `CONVERSATION_KEYS`, `key_binding`, `HISTORY_ROWS_MIN`, `HISTORY_SELECTOR` |
| `header.rs` | 패널 머리의 도구와 더 보기 메뉴. 대화 명령과 같은 동작을 쓴다 | `ConversationPanel::header_tools`, `ConversationPanel::more_entries`, `ConversationPanel::choose_more` |
| `chip_strip.rs` | 첨부·글꼴·언어가 바뀔 때 칩의 글과 폭을 준비하고 가로 스크롤 범위에 드는 칩을 그린다. `prepare_chip_strip`은 배경에서 다시 재는 동안 앞의 칩을 그대로 두고, 남은 첨부가 없을 때만 띠를 바로 비운다(꾸러미 FU3-FIX-B, main `3495a78a`, 리뷰 B-F3). 뒤에 바뀜(검토 BB3-UI의 F8, 꾸러미 BB3-FIX-UI): 같은 언어와 크기에서 그려진 칩은 폭을 그대로 쓰고, 새 칩은 `CHIPS_MEASURED_AT_ONCE`(넷)까지 그 갱신에서 잰다. 그보다 많으면(많은 칩의 언어·크기 바꿈) 배경에서 재고, 그동안은 아직 붙은 칩만 남는다. 뗀 칩은 곧바로 사라진다. 시험 `tests.rs`의 `the_attachment_strip_is_the_attachments_in_the_frame_after_a_change` | `ChipStrip`, `CHIPS_MEASURED_AT_ONCE` |
| `chips.rs` | 첨부 칩과 첨부 고르기 목록: 파일, step 범위, 열지 않은 파일, 기준 판, 낡음, 가린 필드, 앞 턴의 사본 | `AttachmentChoice`, `StepLabel`, `CarriedCopy`, `ConversationPanel::attachment_choices` |
| `closed.rs` | 가장 오래 기다린 카드로 가기, 닫은 대화 고르기와 읽기 전용 보기, 새 대화가 버릴 제안의 글(꾸러미 UXR-W3N) | `closed_row_text`, `reading_text`, `discard_text` |
| `config.rs` | 에이전트가 준 세션 선택지(모델·모드)의 고르기 목록 | `Options`, `open_options` |
| `operations.rs` | AI 조작 카드의 줄: 머리, 등급, 인자, 상태와 승인의 낱말과 아이콘, 머리 아래 줄(통로, 설정 11, 늘 허용) | `card_lines`, `state_text`, `state_icon`, `head_lines`, `HeadLine` |
| `operations/tests.rs` | 조작 카드의 단위 시험: 손 기준 `fixtures/s10/control/`의 `.operate` 열여덟 파일의 카드 줄, 두 언어와 아이콘, 답 단추와 키, 빠진 수, 늘 허용 | `every_card_line_of_the_references_is_the_state_line_the_panel_draws` |
| `tests.rs` | 패널의 단위 시험: 한글 조합과 Enter, 긴 답의 기록, 권한 카드의 자리와 글과 간격(`a_permission_cards_lines_and_buttons_keep_the_mocks_spacing`, 꾸러미 FU3-UI), 변경 요약 막대, 칩, 기록 높이, 복사 | `a_long_answer_is_read_to_its_last_line_and_the_history_follows_the_newest_row`, `ready_panel` |

**입구.** `ConversationPanel::new`(조립의 `registry`)와 그것이 내는 `ConversationAction`이다. `Assembly::chat`이 갈래마다 모델을 부른다. 조작 카드의 글은 `operations.rs`에서 시작한다.

**주의.**

- gate `reach` 규칙 "conversation and review cannot reach run control": 이 크레이트는 `hbs_runs`, `hbs_station`, `hbs_engine_client`에 닿지 않는다. 직접 의존은 `hbs_assist`, `hbs_ui`뿐이다(`deps`는 `hbs_ui`, `@model`, `@pure_data`).
- 패널은 모델을 바꾸지 않는다: 사람의 답과 요청은 모두 `ConversationAction`으로 조립에 간다.
- 상한: `HISTORY_ROWS_MIN` 3(기록이 지키는 행 수), `HISTORY_PAGE_ROWS` 10(Page Up·Page Down). 기록 행은 글자 수로 자르지 않고 보이는 폭에서 감는다(앞의 `HISTORY_LINE_CHARS` 72는 화면 다듬기 UIX-B가 없앴다).
- 기록 행과 카드 줄은 대화, 권한 카드, 조작 스냅샷, 언어 가운데 하나가 바뀔 때 `update_history`에서 짓는다. 변경 요약의 수는 배경에서 센다. render는 지은 행을 그릴 뿐이다.
- 조작 카드의 사실(`Outcome::Performed`의 전송 값)은 그리지 않는다: 이 크레이트는 전송 필드 이름을 읽지 않는다.
- 키는 포커스가 있는 카드의 것이다. 권한 카드와 조작 카드가 함께 기다리고 포커스가 어디에도 없으면 아무것도 고르지 않는다.

**시험.** `tests/` 폴더가 없다. 시험은 `src/tests.rs`와 `src/operations/tests.rs`의 단위 시험, 그리고 `lib.rs`의 `mod refusal_words`다. 자료는 `fixtures/s6/acp/`의 손 ACP 메시지와 `fixtures/s10/control/`의 `.operate` 파일이다. 조작 카드의 상태는 손으로 지은 `OperateSnapshot`으로 그린다.

- 고친 뒤: `.\tools\cargo.ps1 test -p hbs_view_conversation --all-features`. 하류: `.\tools\cargo.ps1 test -p hbstudio --all-features`(`src/assembly_assist.rs`의 단위 시험, `crates/hbstudio/tests/`의 `stage6/`, `fx_ai/`, `fx_ai2/`, `aic_p/`).

## hbs_view_review

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_review` | UI | 없음 | [hbs_view_review.md](../../interfaces/hbs_view_review.md) | 패널 하나에 하나: 변경 검토 | 파일 2개, 1688줄 |

**자리와 자료.**

- 자리: 가운데 띠의 등록 패널 `hbstudio.panel.review`(`REVIEW`, 제목 `검토`)다. `crates/hbstudio/src/assembly_register.rs`의 `registry`가 `Region::Center`에 등록하고 `Panel::formerly_in`으로 옛 자리 `Region::Right`, `Region::Auxiliary`를 둔다. 대화 패널(기본 오른쪽 영역)과 함께 본다. 화면 규칙은 [ux 2.1](../../spec/ux.md#21-대응표-요구)의 「AI 대화와 검토」 행, [ux 8](../../spec/ux.md#8-ai-대화와-검토), [ux 8.1](../../spec/ux.md#81-화면-요소)의 수락·거절 키와 「새 파일의 제안」 행이다.
- 스냅샷: 서비스 묶음이 없고 `hbs_assist::Assist` 엔티티 하나를 받는다. 목록과 상세는 `hbs_assist::ReviewSnapshot`(`Assist::review`)의 행과 새 파일이고, `AssistEvent::ReviewChanged`에 다시 센다. 줄 비교는 `ReviewSnapshot::changes`, `ReviewSnapshot::new_file_changes`를 배경에서 부른다.
- 사건·동작: `ReviewAction`(`Accept`, `AcceptAll`)을 낸다. `crates/hbstudio/src/assembly_assist.rs`의 `Assembly::assist_events`가 받아 `assembly_assist_review.rs`의 `Assembly::review_action`으로 반영한다. 거절은 패널이 모델에 곧바로 한다(`Assist::reject_review`). 키 동작은 `AcceptCurrent`, `RejectCurrent`, `AcceptAll`, `RejectAll`, `CancelConfirmation`(선언 `REVIEW_KEYS`와 묶음 짓기 `key_binding`, 문맥 `HbsReview`: 기본 키 `alt-y`, `ctrl-alt-z`, `shift-alt-y`, `shift-alt-z`, `escape`. 등록은 조립의 적용 함수, 꾸러미 KEY-G1)이다.

**의존.** 쓰는 것: `hbs_assist`([#hbs_assist](#hbs_assist)), `hbs_ui`([#hbs_ui](#hbs_ui)), 외부 `gpui`. 시험만: `hbs_plan`([pure.md](pure.md#hbs_plan)), `hbs_text`([pure.md](pure.md#hbs_text)). 쓰는 쪽: `hbstudio`([#hbstudio](#hbstudio)).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 검토 패널 엔티티. 조각과 새 파일의 행을 키트의 가상 목록에, 고른 행의 상세(자리, `-`/`+` 줄, 표시)를 목록에 그린다. 조각 머리는 보조 크기·흐린 색으로 30 DIP 들이고, 비교 줄은 본문 색 글에 줄 바탕(`deleted.background`, `created.background`)이 상세 폭 끝까지 간다. 머리 줄 아래에 선이 있다(꾸러미 FU3-UI). 위험 조각의 개별 확인, 수락할 수 없는 이유, 키. 넘침(검토 BB3-UI의 F1, 꾸러미 BB3-FIX-UI): 바뀐 줄 목록은 `LineScroll`이 쥔 키트의 세로·가로 막대 둘을 보이고, 상세 자체도 세로 막대(`detail_bar`)를 보인다. 목록은 가장 넓은 줄의 폭으로 가로로 넘긴다: 그 줄은 비교를 배경에서 지을 때 `widest_line`이 코드 글꼴의 칸 수(한글·한자·전각 2, 탭 1)로 고른다. 조각을 바꾸면 첫 줄부터 보인다 | `ReviewPanel`, `ReviewAction`, `REVIEW_KEYS`, `key_binding`, `place_text`, `diff_text`, `new_file_text`, `new_file_source_text`, `LineScroll`, `widest_line` |
| `tests.rs` | 단위 시험: 위험 조각의 확인과 거절, 같은 파일 조각의 구별과 줄 비교, 많은 줄의 조각이 보이는 줄만 짓기, 새 파일의 행과 출처, 낡은 새 파일의 수락 이유, 조각 머리와 비교 줄의 폭(`the_fragment_head_is_secondary_and_its_lines_run_across_the_detail`, 꾸러미 FU3-UI), 넘치는 줄과 낮은 상세의 막대(`overflowing_fragment_lines_and_a_low_detail_show_the_kit_bars`, 꾸러미 BB3-FIX-UI) | `a_fragment_of_many_lines_draws_only_the_lines_in_view` |

**입구.** `ReviewPanel::new`(조립의 `registry`)와 `ReviewAction`이다. 수락의 반영은 조립(`Assembly::review_action`)이 한다. 목록 행의 글은 `place_text`와 `new_file_text`에서 시작한다.

**주의.**

- gate `reach` 규칙 "conversation and review cannot reach run control": 이 크레이트는 `hbs_runs`, `hbs_station`, `hbs_engine_client`에 닿지 않는다. 직접 의존은 `hbs_assist`, `hbs_ui`뿐이다(`deps`는 `hbs_ui`, `@model`, `@pure_data`).
- 바뀐 줄은 `gpui::uniform_list`로 보이는 줄만 짓는다. 상세는 남은 자리를 쓴다(앞의 높이 상한 `DETAIL_MAX` 240 px와 `DETAIL_LINES_MAX` 192 px는 화면 다듬기 UIX-B가 없앴다).
- 줄 비교는 검토가 바뀔 때 배경에서 한 번 짓고, 그 바탕(`ReviewSnapshot`)이 같을 때만 쓴다. render에서 비교하지 않는다.
- 수락은 그 바탕과 행 번호를 싣는다. 새 파일의 행 번호는 검토 행들의 번호 뒤에 이어진다. 위험 조각은 [이 변경 확인]을 거치고 첫 초점은 [취소]다.
- 낡은 행과 낡은 새 파일은 수락이 꺼진다(I3).

**시험.** `tests/` 폴더가 없다. 시험은 `src/tests.rs`의 단위 시험이다. 손으로 지은 `Proposal`과 `Assessment`(`hbs_plan`의 `Impact`)로 `ReviewSnapshot::prepare`의 검토를 짓고, 실제 `Assist` 모델의 턴 끝(`Assist::finish_reviewed_turn`)에 실어 패널을 그린다.

- 고친 뒤: `.\tools\cargo.ps1 test -p hbs_view_review --all-features`. 하류: `.\tools\cargo.ps1 test -p hbstudio --all-features`(`crates/hbstudio/tests/`의 `stage6/`, `aic_a/`, `aic_stale/`).

## hbs_view_welcome

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_view_welcome` | UI | 없음 | [hbs_view_welcome.md](../../interfaces/hbs_view_welcome.md) | 패널 하나에 하나(UI 줄의 뷰). 이 크레이트는 가운데의 `환영` 쪽 | 파일 1개, 455줄 |

**자리와 자료.**

- 자리: 가운데 띠의 등록 패널 `hbstudio.panel.welcome`(`Region::Center`). `crates/hbstudio/src/assembly_register.rs`의 `registry`가 `WelcomeView::new`으로 만든다. 화면 규칙은 [`ux.md` 2.1](../../spec/ux.md#21-대응표-요구)의 첫 실행 줄과 [계약 38.4](../../interfaces/hbs_view_welcome.md#384-시작-동작).
- 스냅샷: 모델을 읽지 않는다. `UiAppearance`로 그리고, 조립이 `Assembly::refresh_welcome`(`crates/hbstudio/src/assembly.rs`)에서 `set_recent`(최근 폴더의 이름과 경로)와 `set_unavailable`(벤치 연결이나 실행 중의 이유)로 준다.
- 사건·동작: `WelcomeAction`(`OpenExample`, `SetUpBench`, `OpenFolder`, `NewProject`)과 `WelcomeRecent`를 낸다. 조립은 `Assembly::open_main_window`(`crates/hbstudio/src/assembly_window.rs`)에서 구독해 `Assembly::welcome_action`(`crates/hbstudio/src/assembly_welcome.rs`)과 `Assembly::open_recent`(`crates/hbstudio/src/assembly_finder.rs`)로 잇는다. 팔레트도 `welcome_action`을 같은 길로 부른다(`crates/hbstudio/src/assembly_commands.rs`, `crates/hbstudio/src/assembly_bench.rs`).

**의존.** 쓰는 것: `hbs_ui`([#hbs_ui](#hbs_ui)), 외부 `gpui`. 시험만: 없음. 쓰는 쪽: `hbstudio`([#hbstudio](#hbstudio)).

**모듈.**

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 시작 동작 넷의 단추와 최근 폴더의 단추를 그리고, 누르면 사건을 한 번 낸다. 프로젝트나 경로를 풀지 않는다. 쪽이 창보다 높으면 키트의 세로 막대를 보인다(검토 BB3-UI의 F1, 꾸러미 BB3-FIX-UI) | `WelcomeView`, `WelcomeAction`, `WelcomeAction::ALL`, `WelcomeRecent`, `RECENT_HEADING`, `WelcomeView::set_unavailable`, `WelcomeView::set_recent` |

**입구.** `WelcomeView::new`(조립의 `registry`), `WelcomeAction`과 `WelcomeRecent`(조립의 구독), `WelcomeView::set_recent`과 `WelcomeView::set_unavailable`(`Assembly::refresh_welcome`).

**주의.**

- `set_unavailable`의 이유는 `OpenFolder` 밖의 단추를 꺼진 모양(`쓸 수 없음(이유)`)으로 그린다. 누르면 그래도 사건을 낸다. 이유를 말하는 것은 조립의 알림이다.
- `Focusable`은 첫 단추(예제 열기)다. 단추의 tab 번호는 `tab_index`부터 차례로, 최근 폴더는 그 뒤다.
- gate: `tools/policy/layers.json`에서 이 크레이트의 `deps`는 `hbs_ui`, `@model`, `@pure_data`이고, `api`는 모든 크레이트(`*`)에 걸리는 규칙만 걸린다.

**시험.** `tests/` 폴더가 없다. `lib.rs`의 `#[cfg(test)]` 모듈에 `a_page_taller_than_the_window_shows_the_kit_bar` 하나가 있다(꾸러미 BB3-FIX-UI. 앞에는 `#[cfg(test)]`도 없었다). 그 밖은 `hbstudio`의 시험이 본다: `crates/hbstudio/tests/fx_ui1b/welcome.rs`(쓸 수 없는 시작 동작), `crates/hbstudio/tests/fx_ui1b/palette.rs`, `crates/hbstudio/tests/fx_newprj/`(새 프로젝트), `crates/hbstudio/tests/lang/windows.rs`, `crates/hbstudio/tests/surface/one_language.rs`. 고친 뒤 `.\tools\cargo.ps1 test -p hbstudio --all-features`.

## hbstudio

`assembly_register.rs`는 탐색기를 만들 때 작업공간의 선택에 연결한다. `examples/uix/`의 `uix_scenes`는 fixture 사본과 격리한 설정으로 앱의 명령을 실행한다. 엔진은 띄우지 않는다: 장면의 엔진 자리는 없는 파일이고 `capture.ps1`은 엔진을 짓지 않는다(꾸러미 UXR-T2). `uix_scenes --list`가 25개 장면을 열거한다(모니터의 열린 머리 메뉴가 장면 `uc10-monitor-menu`로 나뉘었다. 판정 J96의 10, 꾸러미 BB3-FIX-UI. 앞에는 24개였고 그 메뉴의 그림 8장은 행렬 밖 `monitor-menu\`에 쓰여 장 수와 갤러리에 없었다). File·View 메뉴, Tests·Folders 탐색, Outline, Problems, Conversation·Review를 각각 실제 메뉴와 패널로 연다. `capture.ps1`은 주 창 1400×860, 설정 창 820×520에서 선택한 장면을 찍는다. 촬영 행렬은 `uix_scenes --list-variants`에서 읽는다(`Scene::zooms(theme)`). 180장은 보통 크기 104장(장면 스물여섯. 기록 걷기의 장면은 꾸러미 UXR-W3K), 확대 장면 열여덟의 +4를 두 언어·두 테마로 72장, 원문·벤치의 −2를 두 언어 One Dark로 4장이다(꾸러미 BB3-FIX-UI. 앞에는 168장이었다, 꾸러미 FU3-UI). 예제 시험 `capture_matrix_has_104_default_and_76_zoomed_files`가 그 수를 본다. `-Zoom 4,-2`는 이 확대·축소 76장을 고른다. 환영 장면의 최근 폴더는 어느 PC의 것도 아닌 예시 경로 `C:\EXAMPLE\bench-demo`다(`examples/uix/main.rs`의 `WELCOME_RECENT`. 앞에는 촬영 worktree의 절대 경로였다). 디버그 멈춤이 있는 장면은 멈춤을 기다린 뒤 창을 한 번 그려 멈춤의 스크롤이 늘 먼저 들게 하므로, 다시 찍어도 같은 그림이다(`examples/uix/main.rs`, 보드 ⑪). 장면은 실제 셸 명령이 바꾼 UI/내용 크기 18/19와 12/13이 설정과 창에 반영되어야 준비된다. 파일과 색인은 `target/uix/shots/`에 쓴다. [조립 계약](../../interfaces/hbstudio.md)의 「문서 도구 줄과 상태 표시줄」에 확대 조합이 있다. `-Zoom 0`은 보통 크기 장면을 찍는다. `capture.ps1`은 lock을 쥔 뒤 첫 장 전에 `target\uix\shots\`의 옛 그림을 지운다(그 폴더가 연결된 폴더나 다른 자리면 멈춘다). 그래서 색인과 갤러리는 그 호출이 찍은 그림뿐이다(판정 J96의 10, 꾸러미 BB3-FIX-UI. 앞에는 부분 재촬영도 옛 그림을 색인에 남겼다).

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbstudio` | 실행 파일 | `hbstudio.exe`(`crates/hbstudio/src/main.rs`). 시험은 라이브러리 `crates/hbstudio/src/lib.rs`를 돌린다 | [hbstudio.md](../../interfaces/hbstudio.md) | 조립만 | 파일 51개, 25741줄 |

**의존.** 쓰는 것: 순수 `hbs_text`([pure.md](pure.md#hbs_text)), `hbs_schema`([pure.md](pure.md#hbs_schema)), `hbs_plan`([pure.md](pure.md#hbs_plan)). 모델 `hbs_workspace`([#hbs_workspace](#hbs_workspace)), `hbs_station`([#hbs_station](#hbs_station)), `hbs_runs`([#hbs_runs](#hbs_runs)), `hbs_assist`([#hbs_assist](#hbs_assist)). UI `hbs_ui`([#hbs_ui](#hbs_ui)), `hbs_shell`([#hbs_shell](#hbs_shell))과 뷰 열여섯 `hbs_view_source`([#hbs_view_source](#hbs_view_source)), `hbs_view_steps`([#hbs_view_steps](#hbs_view_steps)), `hbs_view_diagram`([#hbs_view_diagram](#hbs_view_diagram)), `hbs_view_explorer`([#hbs_view_explorer](#hbs_view_explorer)), `hbs_view_command`([#hbs_view_command](#hbs_view_command)), `hbs_view_problems`([#hbs_view_problems](#hbs_view_problems)), `hbs_view_settings`([#hbs_view_settings](#hbs_view_settings)), `hbs_view_bench`([#hbs_view_bench](#hbs_view_bench)), `hbs_view_dut`([#hbs_view_dut](#hbs_view_dut)), `hbs_view_packs`([#hbs_view_packs](#hbs_view_packs)), `hbs_view_monitor`([#hbs_view_monitor](#hbs_view_monitor)), `hbs_view_run`([#hbs_view_run](#hbs_view_run)), `hbs_view_results`([#hbs_view_results](#hbs_view_results)), `hbs_view_conversation`([#hbs_view_conversation](#hbs_view_conversation)), `hbs_view_review`([#hbs_view_review](#hbs_view_review)), `hbs_view_welcome`([#hbs_view_welcome](#hbs_view_welcome)). 외부 `gpui`, `gpui_platform`. Windows 대상에서만 외부 `windows`(`=0.62.2`, 기능 `Win32_Foundation`, `Win32_Graphics_Dwm`)와 `raw-window-handle`(`=0.6.2`, gpui의 그래프가 이미 고정한 판): 창의 바깥 모서리를 묻는 `app_window.rs`가 쓴다([ADR 0049](../../adr/0049-square-window-corners.md), [의존성 대장](../dependencies.md) 1장). 시험만: `hbs_testkit`. 그 밖에 시험은 `gpui`의 `test-support`와 열두 크레이트의 `fixtures` 기능을 켠다(`hbs_workspace`, `hbs_shell`, `hbs_view_source`, `hbs_view_steps`, `hbs_view_command`, `hbs_view_problems`, `hbs_view_diagram`, `hbs_station`, `hbs_runs`, `hbs_view_run`, `hbs_view_results`, `hbs_view_packs`). 쓰는 쪽: 없음.

**모듈.** 모듈 `assembly`가 `#[path]`로 자식 열일곱을 들이고, 그 자식 `assist`, `commands`, `operate`도 `#[path]`로 자식을 들인다. 그래서 파일 이름과 모듈 이름이 다르다(파일 `crates/hbstudio/src/assembly_bench.rs`가 모듈 `bench`다). 트리: `lib` 아래 `app_window`(Windows 대상에서 줄 안의 자식 `corners`), `assembly`(자식 `assist`(그 자식 `review`), `author`, `bench`, `commands`(그 자식 `wave3`, `brk`, `prj`, `problems`, 줄 안의 `newprj`), `finder`, `live_line`, `nav_line`, `operate`(그 자식 `act`, `check`, `look`, `paths`, `run`), `quit`, `register`, `run`, `selection`, `stage5`, `tabs`, `test_file`, `welcome`, `window`), 그리고 `commands`, `commands_part2`, `commands_part3`, `commands_part4`, `inputs`, `items`, `notices`, `status`, `text`, `fixtures`.

| 파일 | 하는 일 | 대표 |
|---|---|---|
| `lib.rs` | 모듈을 선언하고 공개 표면을 다시 내보낸다: 조립과 그 사건, 1~4부와 물결 2의 명령 표, 상태 항목, 알림, 문구 함수, `hbs_station::EnginePlace`. `fixtures`는 `fixtures` 기능에서만 공개한다 | `Assembly`, `AppInputs`, `COMMANDS_WAVE2`, `EnginePlace` |
| `main.rs` | 실행 파일. 콘솔이 없다(`windows_subsystem = "windows"`). `std::env::current_exe`로 `hbs_workspace::app_places`를 얻어 앱 폴더, 팩 자리(제품, 사용자, 신뢰 뿌리), 엔진 자리를 `AppInputs`에 담고 `gpui_platform::application` 위에서 `Assembly::start`를 부른다. `start`의 `Err`와 `AssemblyEvent::WindowFailed`는 표준 오류에 영어로 쓰고 0이 아닌 끝 코드다. 조립 엔티티를 앱이 끝날 때까지 쥔다 | `main`, `EXECUTABLE_UNKNOWN` |
| `inputs.rs` | 실행 파일이 주는 것: 앱 폴더(또는 그 오류), 팩 자리, 엔진 자리. 대화의 자리를 짓는다: 엔진 곁의 `hbs_knowledge_mcp.exe`와 `hbs_control_mcp.exe`, local 폴더의 `conversations`. 명령줄과 환경 변수를 읽지 않는다 | `AppInputs`, `AppInputs::conversation_places`, `ConversationPlaces`, `ConversationPlaceError` |
| `app_window.rs` | 모듈 `app_window`. 제품 코드가 창을 여는 한 곳([ADR 0049](../../adr/0049-square-window-corners.md)). `open`이 gpui의 `App::open_window`를 부르고, root view를 짓기 전에(그래서 첫 그림 전에) Windows 대상에서 `corners::square`로 그 창의 DWM 속성 `DWMWA_WINDOW_CORNER_PREFERENCE`를 `DWMWCP_DONOTROUND`(둥글게 하지 않음)로 묻는다. 그 결과(`Corners`: `Asked`, `NoWin32Window`, `Refused`)는 보지 않고 창을 연다(ADR 0049 결정 4의 이름 붙은 예외: 알림도, 창을 열지 않을 까닭도 아니다). Win32 핸들이 없는 창(gpui의 시험 플랫폼)에는 묻지 않는다. 그 속성 밖의 창의 모양과 보이기·활성화는 건드리지 않는다. 주 창과 설정 창이 이것으로 열린다 | `open`, `corners::square`, `Corners` |
| `assembly.rs` | 모듈 `assembly`. 조립 엔티티와 모델 묶음. `Assembly::start`: 키맵 설치, 모델 엔티티(`Documents`, `Project`, `WorkspaceContext`, `Navigator`, `Settings`, `UiStateStore`, 팩 자리가 있으면 `Registries`와 `Analysis`, 그리고 `Assist`, `Station`, `Runs`), 등록, UI 상태 읽기, `hbs_shell::MakeSafe` 앱 동작. 모델 구독, 접근자, `open_folder`(다른 폴더면 그 밖의 DUT·벤치·대상 고름을 지움)와 `open_document`, 알림과 상태 항목의 줄, 제목, 환영 쪽의 최근 폴더, 벤치 상태 표시와 안전 단추(`sync_bench_chrome`), 벤치의 안전 칸을 고칠 수 없는 동안 DUT 프로필과 벤치 파일의 잠금(`sync_safety_lock`) | `Assembly`, `Models`, `StartError`, `AssemblyEvent`, `Assembly::start` |
| `assembly_assist.rs` | 모듈 `assist`. 대화 패널과 검토 패널의 조립. `ConversationAction`마다 처리한다: 에이전트 고르기와 실행 확인, 닫기, 첨부 후보와 토글(열지 않은 파일과 고른 step 범위 포함), 요청 보내기(앞 턴의 사본 위에서, 사본은 배경 실행기), 선택지, 턴 취소, 결정, 조작 카드의 답과 거두기. 에이전트 실행 입력은 설정의 경로에서, 대화의 서버는 `ConversationPlaces`에서 온다. 검토 패널의 사건을 `review`로 보낸다. 문서를 바꾸는 것은 검토의 수락뿐이다 | `CONVERSATION`, `REVIEW`, `Assembly::assist_events`, `Assembly::chat`, `Assembly::submit_chat`, `operate_refusal` |
| `assembly_assist_review.rs` | 모듈 `review`(`assist`의 자식). 검토의 수락: `ReviewAction`의 행 수락과 모두 수락, 문서에 반영(`apply_reviews`), 수락이 올린 줄을 다음 실행의 확인으로(`reviewed_lines`). AI 조작이 제안한 새 파일(계약 59 4.4 (b)): 배경 분석, 분석이 읽는 입력이 바뀌면 `낡음`, 수락 때 다시 분석하고 덮지 않고 쓴 뒤 탭으로 연다. 대상 자리의 판단은 `nothing_at`이다. 있으면 `파일이 이미 있음`이고, 운영체제가 "없음" 밖의 오류로 답하면 분석 없음(`ReviewRefusal::NoAnalysis`)이다. 그 까닭은 `operate::not_checked`가 경로 검사와 같은 `경로를 확인하지 못함 {대상}: {까닭}`으로 짓는다(판정 J85, 꾸러미 BB3-FIX-TAIL. 앞 판은 `ErrorKind`의 `Debug` 철자를 실었다). 턴의 끝(`finish_chat`). 가져오기 대상의 쥠을 놓는 `let_go_of_targets`(카드가 끝났고 그 제안의 행이 검토에 없으면. 검토 BB3-FN의 F4, 꾸러미 BB3-FIX-OP) | `Assembly::review_action`, `Assembly::review_new_file`, `Assembly::refresh_new_files`, `Assembly::let_go_of_targets`, `NewFileInputs` |
| `assembly_author.rs` | 모듈 `author`. `시나리오: 구조 편집`(`hbstudio.scenario.author`)의 구조 편집 대화 상자. 원문의 커서 줄이나 단계 보기의 고른 카드에서 연다. 문서의 분석이 아직이면 그 분석이 나올 때 연다 | `COMMAND`, `Assembly::open_author`, `Assembly::author_analysed`, `Assembly::author_dialog` |
| `assembly_bench.rs` | 모듈 `bench`. 벤치 패널의 동작과 벤치 요청: `BenchAction`(연결, 사전 점검, 무장·허가 대화 상자, 유지, 닫기, 설정, 탐색)과 벤치 쪽의 탐색·식별 확인·연결, 드라이버와 전송의 탐색 찾기, 빠진 DUT·벤치를 찾기로 물은 뒤 누름을 잇기, 연결 검토, 셸의 벤치 닫기 요청과 그 결과, 연결 중 경로 창 앞의 경고(`before_path`). 안전 상태로(`make_safe`: 상태 표시줄, 설정 창, 전용 키, 패널 단추). 통전 기록부에 남은 채널을 시작과 폴더 열기 때 알리고 연결 없이 안전 상태로 보낸다(FX-SAFE). AI 조작의 벤치 몫(`discover_for_operation`, `approval`). 점검의 파일을 준비하지 못한 까닭은 값 `InspectRead`(`Files`: `BenchFilesError`, `Station`: 정거장의 거부)이고, `inspection_failed_placed`가 알림에는 경로로, 기다리는 조작에는 자리로 말한다(꾸러미 FU3-FIX-A, main `899fadf5`) | `BenchRuntime`, `PathPurpose`, `Assembly::register_bench_events`, `Assembly::make_safe`, `Assembly::approval`, `Assembly::bench_answer`, `InspectRead` |
| `assembly_commands.rs` | 모듈 `commands`. 명령과 메뉴 항목이 하는 일. `Assembly::run_command_id`가 id로 나눈다: 시험 파일, 물결 2, 중단점, 프로젝트 검사, 구조 편집, 대화·검토, 5단계의 처리에 차례로 묻고 나머지는 직접 한다(폴더·새 문서·새 테스트의 시스템 경로 창, 새로 고침, 파일 찾기, 설정 창과 설정 파일, 하위 보기 고르기, DUT 고르기, 문제 보기, 편집기 명령, 창 닫기). 문서 정리는 배경 실행기에서 짓고 한 번의 되돌리기로 넣는다. 등록 차례(`command_titles`)를 정한다. 자식으로 모듈 `wave3`, `brk`, `prj`, `problems`와 줄 안 모듈 `newprj`(`프로젝트: 새 프로젝트`)를 들인다 | `command_titles`, `command_title_in`, `Assembly::run_command_id`, `Assembly::run_menu`, `bench_action_of`, `results_action_of` |
| `assembly_direct.rs` | 모듈 `direct`(꾸러미 UXR-RUN, `ux.md` 7 「직행 시작」): 디버그 시작, 디버그 없이 실행, 커서의 테스트, 계획 재생. 판단은 하나이고 키·팔레트·메뉴·패널 단추·탐색 행·실행 표지가 나눠 쓴다 | `Assembly::direct_command`, `DEBUG_START`, `PLAN_REPLAY` |
| `assembly_flow.rs` | 모듈 `flow`(꾸러미 UXR-FLOW): 알림 목록, 이유의 다음 동작, 상태 표시줄의 기다림과 시간 신호, 작업 표시줄의 깜박임, 앱 폴더의 설명서 | `Assembly::next_action`, `IDLE_LIMIT_WARNING`, `MANUAL_IN_APP_FOLDER` |
| `assembly_finder.rs` | 모듈 `finder`. 훑기 세대마다 배경 실행기에서 짓는 찾기 목록(파일, DUT 프로필, 벤치 파일)과 그 흐름: `ctrl-p`의 파일 찾기, DUT·벤치 고르기, 최근 폴더 찾기, 셸 `FinderEvent`의 답. 훑는 중이면 `찾는 중`이다. 고른 파일은 탐색의 행처럼 navigator로 간다 | `FileList`, `FinderKind`, `FinderState`, `Assembly::project_event`, `Assembly::finder_event` |
| `assembly_kept.rs` | 모듈 `kept`(꾸러미 UXR-W3M): 연 폴더의 중단점을 UI 상태와 문서 서비스 사이에서 옮긴다 | `Assembly::follow_breakpoint_folder`, `Assembly::kept_to_write` |
| `assembly_keys.rs` | 모듈 `keys`(계약 변경 KEY-C). 카탈로그(`key_catalog`), 명령의 키 정책 표(`COMMAND_KEY_POLICIES`), 적용 함수(`registration`, `apply_registration`, 사후 확인 `locked_key_check`, `Assembly::apply_keys`), 시작의 처음 적용(`start_keys`, `first_keys`: 실패는 `StartError::Keymap`), 등록하는 것과 그 차례(진 묶음은 빼고, 키의 수와 위 문맥 수로 안정 정렬, KEY-G3), 편집기의 보이는 키를 키트에 주기(`give_editor_keys`), 키 파일의 사건, 키 명령 셋, Help의 키 목록 행, 벤치 다시 실행 확인 | `KeyCatalog`, `KeyRegistration`, `KeysRefused`, `KeysApplied`, `key_file_problem_in` |
| `assembly_live_line.rs` | 모듈 `live_line`. 멈춘 실행의 위치를 입력 바이트가 같은 저장된 문서에서만 드러낸다. 실행 패널의 계획 재생 자리를 그 문서의 원문 여백, 단계 카드, 다이어그램에 `계획` 낱말로 표시한다(FX-REPLAY). 그 낱말은 `hbs_plan::words::POSITION`이다(꾸러미 FU3-KIT) | `LiveLine`, `Halt`, `plan_words`, `Assembly::track_live_line`, `Assembly::plan_replay_changed` |
| `assembly_marks.rs` | 모듈 `marks`(꾸러미 UXR-TEST): 탐색의 테스트 행마다 마지막 판정을 이력, 테스트 색인, 고른 프로필과 대상에서 배경에서 구한다 | `Assembly::refresh_test_marks`, `test_marks` |
| `assembly_nav.rs` | 모듈 `nav`(꾸러미 UXR-NAV, `ux.md` 4.9): 선언으로 가기, 쓰는 곳 찾기, 프로젝트에서 찾기, 줄과 테스트로 가기, 뒤로와 앞으로 | `Assembly::nav_command`, `LOCATION_HISTORY_MAX` |
| `assembly_nav_line.rs` | 모듈 `nav_line`. 기록에서 원문 줄로의 번호 이동(`NavLineEvent::Requested`). 기록된 판의 줄을 지금 판과 견주어(`compare_lines`) 찾고, 닿지 못한 이유를 navigator의 답으로 준다 | `LineNavigation`, `RecordedLine`, `Assembly::open_recorded_line`, `Assembly::answer_line` |
| `assembly_operate.rs` | 모듈 `operate`. AI 조작(계약 59)의 앱 쪽. `OperateEvent`의 `Check`, `Perform`, `Ended`를 받아 카드 하나를 쥔다. 사람의 명령과 같은 가용성(`operation_available`), 배경 실행기의 경로 검사, 인자가 요구하는 상태(`argument_state`, `run_file_state`)를 본 뒤 갈래로 보낸다(`perform`). 설정 11을 모델에 준다. 두 언어 `Words`를 짓는 도우미를 둔다. 실행 패널의 시작한 쪽 행(`started_by_row`)의 글과 아이콘은 `hbs_record`의 `StartedBy::text_in`과 `StartedBy::warns`로 짓는다(`started_by_words`. 결과 보기와 `hbs export`의 글과 같은 한 곳, 꾸러미 FU-GB, main `af19d08`). 정거장 거부의 글 `station_words`는 열린 프로젝트의 뿌리를 받아 자리를 `hbs_view_run::engine_place`로 말하고, 벤치 점검의 입력 파일은 `bench_input_place`(역할 `벤치 입력`)다. 엔진이 쓴 글의 자리에 쓰는 뿌리 셋(열린 프로젝트, PC 저장소, 설치의 엔진)은 `host_places`가 모은다(꾸러미 FU3-FIX-E, 판정 J91). `Held::names`는 검사가 준 작업공간의 이름이고 벤치 실행의 요청 파일도 그것이다(꾸러미 FU3-FIX-A, main `899fadf5`, 리뷰 A-F3). 검사가 끝나면 `checked`가 `paths::same_project`와 `argument_state`로 인자 자체의 이유를 승인 전에 말한다(아래 「AI 조작의 길」, 꾸러미 BB3-FIX-OP). 가져오기의 대상(`ProposalTarget`)을 확인 때 쥐고, 기능 `fixtures`의 `Assembly::held_import_targets`가 쥔 카드를 시험에 보인다. 자식으로 `act`, `check`, `look`, `paths`, `run`을 들인다 | `Held`, `Held::names`, `Wait`, `Assembly::operate_events`, `Assembly::begin_check`, `Assembly::perform`, `Assembly::finish_facts`, `station_words`, `bench_input_place`, `Assembly::host_places`, `Assembly::held_import_targets` |
| `assembly_operate_act.rs` | 모듈 `act`(`operate`의 자식). 바꾸는 조작(3.2): 폴더 열기, 새 프로젝트(마법사를 칸을 채워 연다), 예제 열기, 문서 열기와 저장, 새 테스트, 테스트 가져오기(쓰지 않고 새 파일 제안으로), 테스트·기록 내보내기(덮지 않는 쓰기), 설정 바꾸기, DUT·벤치·대상 고르기. 사람의 경로 창이나 고르기 대신 인자로 같은 모델 일을 한다. 실패의 글에서 인자로 고른 파일은 그 인자로, 그 밖의 자리는 `place_in`의 자리로 말한다: 테스트 파일 변환의 `file_error`(역할 `임시 파일`), 기록 내보내기의 `export_failure`(기록 폴더와 입력 사본은 `실행 기록`, 남은 임시 파일은 `임시 파일`. 꾸러미 FU3-FIX-A, main `899fadf5`). 꾸러미 BB3-FIX-OP: 내보내기의 성공 사실은 대상을 받은 인자 그대로 싣는다(`export_location`을 지웠다). 인자 자체의 이유를 승인 전에 보는 함수 `target_free`(대상이 확인 때 있으면 `대상이 이미 있음 {경로}`. 있는지는 검사가 연 `HeldPath::existing`이고 이 자리에서 파일 시스템에 묻지 않는다: 앞의 UI 스레드 `symlink_metadata`를 지웠다, 검토 BB3-UI의 F11), `export_test_target`(이름이 CSV인지, 그다음 `target_free`), `import_state`(원본의 이름과 있는지, 대상이 있는지). `open_example`의 실패 글은 `example_words`가 받은 폴더에서의 상대 꼴로 바꾼다(판정 J96의 6). `export_record_for`는 기록을 배경 실행기에서 `RunResults::read_from`으로 읽는다 | `Assembly::perform_change`, `Assembly::import_for`, `Assembly::export_record_for`, `setting_change`, `file_error`, `export_failure`, `target_free`, `export_test_target`, `import_state`, `example_words` |
| `assembly_operate_check.rs` | 모듈 `check`(`operate`의 자식). 검사의 조회(3.1): `get_diagnostics`(열린 문서의 지금 판 분석, 파일을 주지 않으면 프로젝트 검사의 보고)와 `get_plan`(분석의 파생 계획). 문서 크기에 비례하는 일은 배경 실행기에서 한다. 돌지 않은 층의 줄 `layer_line`은 열린 프로젝트의 뿌리를 받아 이유의 자리를 `hbs_workspace::layer_reason_with_paths`와 `place_in`(역할 `프로젝트 파일` 또는 `프로필 입력`)으로 말한다(꾸러미 FU3-FIX-A, main `899fadf5`) | `Assembly::perform_check`, `Assembly::check_project_for`, `plan_facts`, `layer_line` |
| `assembly_operate_look.rs` | 모듈 `look`(`operate`의 자식). 조회 조작의 사실(3.1): `get_state`, `get_run`, `list_records`, `get_record`, `list_tests`, `list_profiles`, `list_benches`, `list_packs`. 화면이 그리는 스냅샷에서 수행 때 한 번 짓는다. 테스트 목록과 기록 쪽은 배경에서 한도까지 읽고 인코딩한다. 자리를 말하는 글: 실행 상태 낱말 `run_state`(입력은 `실행 입력`. 뒤에 바뀜(꾸러미 FU3-FIX-E): `HostPlaces`를 받아 엔진이 쓴 글의 자리도 말한다: 그 실행의 기록 폴더 `실행 기록`, PC 저장소 `PC 저장소`, 엔진), 기록의 읽기 실패 `record_unread`(`실행 기록`), 이력의 실패 `history_failed`(`쓸 수 없음({자리}: {원인})`. 꾸러미 FU3-FIX-A, main `899fadf5`) | `Assembly::perform_look`, `Assembly::state_facts`, `Assembly::run_facts`, `record_facts`, `run_state`, `record_unread`, `history_failed` |
| `assembly_operate_paths.rs` | 모듈 `paths`(`operate`의 자식). 조작이 준 경로의 규칙(4.4): 프로젝트 경로는 프로젝트 안, 대화 폴더들의 뿌리에는 닿지 않음, `open_folder`는 최근 폴더만. OS가 푼 최종 경로(`std::fs::canonicalize`, 없는 경로는 가장 가까운 있는 조상)를 대소문자 없이 견준다. 원격·장치 경로는 풀지 않고 거부한다. 배경 실행기에서 연 핸들의 최종 위치를 확인한다. 조립은 이 위치로 열린 문서를 찾고 새 문서의 부모를 정한다. `HeldPath::open`이 거부한 까닭은 `held_refused`가 `경로를 확인하지 못함 {path}: {까닭}` / `Could not check the path {path}: {reason}`으로 짓는다(운영체제의 글이나 `HeldPathError::cause_in`의 두 언어, 판정 J85). 조작의 글이 자리를 말하는 한 곳도 여기다: `shown`, `place_in`(열린 프로젝트 아래면 `hbs_workspace::relative_in`의 상대 경로, 그 밖은 역할 이름)과 모듈 `role`의 역할 여덟 `RUN_RECORD`(`실행 기록`), `TEMPORARY_FILE`(`임시 파일`), `RUN_INPUT`(`실행 입력`), `PROJECT_FILE`(`프로젝트 파일`), `PROFILE_INPUT`(`프로필 입력`), `DUT_PROFILE`(`DUT 프로필`), `BENCH_INPUT`(`벤치 입력`), `PC_STORE`(`PC 저장소`). 꾸러미 FU3-FIX-A, main `899fadf5`. 엔진이 쓴 글의 자리는 `HostPlaces::place`다: 열린 프로젝트 아래면 상대 경로, 그 실행의 기록 폴더 아래면 `실행 기록`, PC 저장소 아래면 `PC 저장소`, 설치의 엔진이면 `hbs_view_run::engine_place`, 그 밖은 부르는 쪽의 역할(꾸러미 FU3-FIX-E, 판정 J91. 설치의 다른 파일도 그 역할이다, 판정 J96의 7). 꾸러미 BB3-FIX-OP가 더한 것: `same_project`(검사가 돈 프로젝트가 아직 열린 프로젝트인지, 아니면 `열린 프로젝트가 바뀜`), `Checked::folders`(절대 경로가 있는 폴더인지를 배경에서), 아직 없는 파일의 폴더가 없는 경로의 승인 전 거부(`경로에 상위 폴더가 없음`), `nul_refused`(`경로에 NUL 글자가 있음`, 시스템에 묻기 전), `system_text`(운영체제의 오류 코드가 없으면 `시스템의 글 없음`) | `PathKind`, `PathArg`, `PathRules`, `check`, `Checked`, `same_project`, `project_path`, `shown`, `place_in`, `role`, `HostPlaces`, `held_refused` |
| `assembly_operate_run.rs` | 모듈 `run`(`operate`의 자식). 실행·벤치·안전 쪽 조작(3.3~3.5): 시뮬레이션·벤치 실행 시작, 정지, 일시 정지와 디버그 조작, 중단점, 계획 재생, 벤치 탐색·연결·사전 점검·닫기, 안전 상태로. 카드가 기다리는 사람의 창(4.3: 무장 대화 상자, 벤치 실행 확인 `hbstudio.bench.run-confirm`, 수락한 검토 줄의 실행 전 확인, 마법사)과 기다림·이어감, 조작이 시작한 실행의 추적(`operate_runs`: 엔진의 거부는 `RunOutcome::message_with_paths`에 `HostPlaces::place`). 엔진이 쓴 글의 자리(꾸러미 FU3-FIX-E, 판정 J91): 벤치 고장 `bench_fault`(`BenchFault::description_with`, 그 밖 `벤치 입력`), 사전 점검의 문제 행 `preflight_problems`(채널 세부의 자리를 바꾼 관찰 `placed_observation`으로 행을 짓는다) | `Assembly::perform_run`, `Assembly::start_available`, `Assembly::card_waits`, `Assembly::ask_bench_run`, `debug_command`, `bench_fault`, `preflight_problems` |
| `assembly_problems.rs` | 모듈 `problems`(조립 쪽 `commands`의 자식). `문제: 프로젝트 검사`: 문제 패널을 포커스 없이 앞으로 내고 `ProblemsView::check_project`를 부른다. 거절은 패널의 줄과 같은 글의 알림이다 | `Assembly::project_check_command` |
| `assembly_quit.rs` | 모듈 `quit`. 셸이 확인한 창 닫기 뒤의 끝내는 차례: 쓰는 중인 저장을 기다리고, 그새 편집이 오면 멈추고, UI 상태를 쓰고 그 답을 기다린 뒤 문서와 창을 닫고 `AssemblyEvent::Quit`을 낸다. 기다림은 쓰기의 사건으로만 끝난다(타이머 없음) | `QuitStep`, `Assembly::window_event`, `Assembly::check_quit`, `Assembly::finish_quit` |
| `assembly_register.rs` | 모듈 `register`. 창까지 쥐는 고정 등록(`Registry`). 패널 열셋: 환영·검토·팩 관리자는 가운데, 프로젝트·개요·벤치는 왼쪽, 명령·대화는 오른쪽, 문제·실행·결과·모니터·찾기는 아래(등록한 기본 자리이고 사람이 옮길 수 있다). 개요·명령·문제·실행·팩 관리자는 팩 자리가 있을 때만이다. 상태 항목 셋, 명령 전부(`command_titles`의 차례)와 메뉴. 명령마다 가용성(`availability`, `folder_availability`)과 팔레트의 편집기 키(`editor_key`). `f5`의 키 길(`add_key_route`, 고르기는 `stage5::start_or_continue`). 공장이 만든 뷰를 `WindowParts`에 남긴다. 셸이 받는 한 줄 글은 시작에 한 번 검사한다(`Fixed`). 보기 명령의 이유(검토 BB3-UI의 F7과 판정 J96의 8, 꾸러미 BB3-FIX-UI): 문서 탭이 없으면 `보기: CSV`, `테스트 형식 전환`, `테스트 파일 내보내기`도 `열린 문서 탭 없음`이고, `.csv` 탭의 `보기: 원문`은 `이 탭에 해당 보기가 없음`이다(그 탭의 CSV 원문은 `보기: CSV`). 붙여넣기의 가용성은 편집기의 판단(`hbs_ui`의 `editor/context_menu.rs`)을 거쳐 키트가 아는 클립보드(`hbs_ui::clipboard::holds_text`)를 묻고, 메뉴·팔레트를 열 때마다 클립보드를 읽지 않는다(검토 BB3-UI의 F11) | `registry`, `availability`, `WindowParts`, `Fixed`, `Look`, `INTERACTION_COMMANDS` |
| `assembly_rerun_failed.rs` | 모듈 `rerun_failed`(꾸러미 UXR-TEST): 실패한 것만 다시 실행 | `Assembly::rerun_failed`, `RERUN_FAILED` |
| `assembly_headers.rs` | 실행·결과·대화의 더 보기 메뉴를 열 때 뷰의 현재 상태에서 항목 이름과 가용성을 읽고 각 뷰의 실제 동작에 연결한다. 셸이 패널 닫기를 덧붙인다 | `run`, `results`, `conversation` |
| `assembly_run.rs` | 모듈 `run`. 실행 쪽 조립(49.33): 실행 설정 대화 상자(`hbstudio.dialog.run_settings`)와 그 이미지 파일의 경로 창, 실행 명령 셋(시작은 실행 설정을 열고 정지·다시는 실행 패널이 한다), 중단점 목록의 명령과 줄로 가기·모두 지우기 물음. `RunsEvent`에 실행·결과 패널을 앞으로 내고, 끝난 실행의 기록을 결과 보기에 주고, 이력을 읽는다(`sync_history`). 수락 기록 파일, 반복 회차(`plan_loop_rounds`), 기록 걷기가 계획 재생을 끝냄 | `Runtime`, `Assembly::register_run_events`, `Assembly::open_run_settings`, `Assembly::run_command`, `Assembly::breakpoint_command` |
| `assembly_selection.rs` | 모듈 `selection`. DUT 프로필·벤치 파일·대상의 고름(사람의 결정): 상태 표시줄 세 단추의 글과 고를 수 없는 이유(`choice_reason`: 실행 중, 벤치 상태를 모름, 벤치 응답을 기다림), 고르기 찾기와 대상 물음, 안전 확인되지 않은 배선을 바꿀 때의 확인(`hbstudio.leave-wiring`), 물음의 답 | `WiringChange`, `choice_reason`, `Assembly::refresh_choices`, `Assembly::change_wiring`, `Assembly::selection_answer` |
| `assembly_stage5.rs` | 모듈 `stage5`. 5단계의 명령과 패널: 팩 관리자·모니터의 패널 id와 그 열기 명령, 결과의 줄 단위 CSV 내보내기(`hbstudio.results.export_lines`), 디버그 키(`hbs_shell::DEBUG_COMMANDS`)가 무엇을 걷는지(실행, 열린 기록 걷기, 열린 계획 재생. 걸을 것이 없으면 `f5`는 디버그 시작, `start_or_continue`) 고르기와 중단점 토글. 계획 재생은 엔진 없이 배경 실행기에서 짓는다. 모니터에 현재 시뮬레이션 실행의 역할과 상태, 시작의 실행 모니터 번호를 주고(FX-SIMMON, MON-FIX2: 계획 역할은 실행 모델의 `RunId`로 한 번 읽고, id 없는 시뮬레이션 실행에는 사실이 없음), 아래 영역에서 보일 때만 그리게 한다. 준비된 레지스트리의 스냅숏을 모니터(`MonitorPanel::set_inputs`)와 실행 패널(`RunPanel::set_registry`)에 같이 준다(`registry_inputs`, 앞의 이름 `monitor_inputs`. 꾸러미 FU-RUN2, main `9b3e1bb`). 팩 변경 확인 물음. `StageFailure::notice_text_with_paths`는 계획 재생의 실행 입력 까닭을 `hbs_view_run::run_inputs_reason_with_paths`로 지어 AI 조작 `replay_plan`의 글이 자리를 말한다(꾸러미 FU3-FIX-A, main `899fadf5`) | `PACKS`, `MONITOR`, `commands`, `availability`, `Assembly::stage5_command`, `Assembly::open_plan_replay_of`, `Assembly::monitor_run`, `Assembly::registry_inputs` |
| `assembly_tabs.rs` | 모듈 `tabs`. 문서와 탭: 문서 하나에 탭 하나와 원문 뷰. 하위 보기는 `.hbt`면 형식 보기·단계·다이어그램, `.csv`면 원본과 변환 보기, DUT 프로필·벤치 파일이면 설정 항목 폼(`DutView`, `BenchEditor`)이다. `SourceView::editor_toolbar`에 상대 경로를 넘기고 변환 표의 `TestFormatView::bind_csv_export`를 파일 메뉴 내보내기에 연결한다. 저장 안 됨 표시, 저장과 그 뒤, 디스크에서 바뀐 파일의 물음, 셸 물음의 답을 주인에게 나눔(`prompt_event`), 탭 닫기 | `TabViews`, `OpenTab`, `Assembly::document_event`, `Assembly::try_show_document`, `Assembly::save_requested`, `Assembly::prompt_event` |
| `assembly_test_file.rs` | 모듈 `test_file`. 테스트 파일의 명령 셋: `테스트 형식 전환`(원문과 형식 보기 사이의 하위 보기 바꿈), `테스트 파일 가져오기`(CSV는 전체와 초안을 묻는다, 꾸러미 CSVD-G), `테스트 파일 내보내기`(형식 물음 뒤). 변환과 디스크 쓰기는 창 갱신 밖(배경 실행기)에서 한다. 초안을 쓰면 그 수를 알린다 | `SWITCH`, `IMPORT`, `EXPORT`, `Assembly::test_file_command`, `Assembly::file_path`, `Assembly::format_answer` |
| `assembly_w3h.rs` | 모듈 `w3h`(꾸러미 UXR-W3H): 벤치 설정 마법사와 장비 더하기를 대화상자로 열고, 닫기 물음과 팩의 허용 동안 물러났다가 돌아온다. 장비 더하기가 꺼진 이유와 다음 동작을 한 곳에서 판단해 벤치 쪽마다 알린다(꾸러미 UXR-T2) | `Assembly::open_setup`, `Assembly::w3h_command` |
| `assembly_w3i.rs` | 모듈 `w3i`(꾸러미 UXR-W3I): 무인 실행 허가 목록과 거두기의 물음, 목록을 읽지 못한 까닭(꾸러미 UXR-T2) | `Assembly::w3i_command`, `Assembly::permit_list` |
| `assembly_w3n.rs` | 모듈 `w3n`(꾸러미 UXR-W3N): 검토의 원문 줄로 가기와 모두 거절의 물음, 기다리는 카드로 가기, 닫은 대화, 에이전트 경로의 찾아보기 | `Assembly::w3n_command`, `Assembly::ask_reject_all` |
| `assembly_w3o.rs` | 모듈 `w3o`(꾸러미 UXR-W3O): 고른 팩의 적합성 시험 명령과 팩 관리자에 주는 실행 상태 | `Assembly::w3o_command` |
| `assembly_walk.rs` | 모듈 `walk`(꾸러미 UXR-W3K, `ux.md` 7.2 「따라온다」): 기록 걷기의 걸음을 지금 문서의 같은 줄이나 옮겨진 줄에서 따라 보인다. 잇지 못한 줄은 보이지 않는다 | `Assembly::follow_walk`, `Assembly::walk_command` |
| `assembly_welcome.rs` | 모듈 `welcome`. 환영 쪽의 동작: 폴더 열기, 예제 만들기와 열기(`hbs_workspace::create_welcome_example`, 배경 실행기), 새 프로젝트 마법사(`NewProjectWizard`), 벤치 설정 마법사(`BenchSetupWizard`, 대화 상자 `hbstudio.setup`). 벤치가 연결됐거나 실행 중이면 작업공간을 바꾸지 않는다 | `Assembly::welcome_action`, `Assembly::open_example_project`, `Assembly::new_project_at`, `Assembly::setup_at`, `Assembly::welcome_view` |
| `assembly_window.rs` | 모듈 `window`. UI 상태 읽기의 답에 주 창을 연다(`Shell::new`. 창은 `app_window::open`을 거쳐 연다). 그때 셸·환영·탐색·개요·명령·상태 항목·실행·결과의 사건을 구독하고 벤치·실행·5단계·대화·조작·선택 기억의 구독을 모은다. 세션 복원, 설정 창(둘째 창, 역시 `app_window::open`)의 열기와 닫기, 설정 바뀜의 모양(테마, 글꼴, 언어)과 설정 항목, 상태 항목의 누름, 프로젝트 폴더마다 마지막 DUT·벤치·대상의 기억(49.10.1) | `Restore`, `Assembly::ui_state_event`, `Assembly::open_main_window`, `Assembly::open_settings_window`, `Assembly::remembered_choice_events` |
| `assembly_work.rs` | 모듈 `work`(꾸러미 UXR-WORK): 작업대 명령의 등록, 캐럿·스크롤·펼침·열 폭의 되살림, 닫은 탭 다시 열기, 창으로 돌아올 때 바깥에서 고친 파일의 확인, 디스크에서 다시 읽기 | `Assembly::work_command`, `Assembly::restore_workbench`, `Assembly::window_activated` |
| `commands.rs` | 처음 등록하는 팔레트 명령과 사용할 수 없는 이유 | `COMMANDS`, `COMMAND_OPEN_FOLDER`, `UNAVAILABLE_NO_FOLDER` |
| `assembly_menu.rs`, `assembly_menu_help.rs` | 제목 표시줄의 일곱 메뉴와 명령 연결, 하위 목록, 앱 안의 도움말. 보기 메뉴의 「원문」(`Source`)은 팔레트 명령 `보기: 원문`과 같은 이름이다(판정 J102, 꾸러미 BB3-FIX-REST. 앞에는 `원문 (.hbt)` / `Source (.hbt)`. 손 사본은 `fixtures/part1.rs`의 메뉴 표) | `MENU`, `MenuTarget` |
| `commands_brk.rs` | 모듈 `brk`(조립 쪽 `commands`의 자식). 중단점 목록의 명령 넷의 id와 제목, 각 명령이 보내는 목록 동작. 처리는 `Assembly::breakpoint_command`다 | `COMMANDS_BRK`, `action_of` |
| `commands_part2.rs` | 2부의 편집기 명령 넷(완성 보이기, 빠른 수정, 다음·이전 진단) | `COMMANDS_PART2`, `COMMAND_EDITOR_QUICK_FIX` |
| `commands_part3.rs` | 3부: 보기 셋, 문제 보기, DUT 고르기의 명령과 하위 보기 id, 명령·문제 패널 id | `COMMANDS_STAGE3`, `SUBVIEW_SOURCE`, `PANEL_COMMAND` |
| `commands_part4.rs` | 4부: 실행 명령 셋(`COMMANDS_STAGE4`), 실행·결과 패널과 실행 설정 대화 상자의 id, 물결 2의 명령 스물아홉(`COMMANDS_WAVE2`: 최근 폴더, 패널 보이기 여섯, 벤치·대상 고르기, 문서 정리, 새 테스트, 벤치 단추 아홉, 대화의 첨부·닫기, 결과 패널 단추 일곱) | `COMMANDS_STAGE4`, `COMMANDS_WAVE2`, `PANEL_RUN`, `RUN_SETTINGS_DIALOG` |
| `commands_prj.rs` | 모듈 `prj`(조립 쪽 `commands`의 자식). `문제: 프로젝트 검사` 하나의 id와 제목. 처리는 `Assembly::project_check_command`다 | `COMMAND_PROBLEMS_CHECK_PROJECT`, `COMMANDS_PRJ` |
| `commands_wave3.rs` | 모듈 `wave3`(조립 쪽 `commands`의 자식). FX-RES의 결과 패널 명령 일곱의 id와 제목(기록 처음으로, 한 걸음 뒤로, 실패만 보기, 이전·다음 실패, JUnit XML·CSV 내보내기) | `COMMANDS_WAVE3`, `COMMAND_RESULTS_EXPORT_JUNIT` |
| `items.rs` | 상태 항목 셋의 `Render` 엔티티. 조립이 준 줄을 키트의 `StatusLabel`과 `Tooltip`으로 그린다. 누르거나 `enter`·`space`면 `ItemActivated`를 낸다. render 안에서 계산하지 않는다 | `Item`, `StatusItemView`, `ItemActivated` |
| `notices.rs` | 메시지 항목의 알림 기록. 조립이 쥐는 유일한 규칙이다: 오래된 것부터 최대 `NOTICES_MAX`, 찬 기록은 가장 오래된 것을 버리고 그 수를 센다, 안 본 것을 차례로 보인다, 두 언어의 글은 창 언어를 따른다. 여러 크레이트의 오류를 알림 글로 옮기는 `NoticeError` | `NoticeLog`, `Notice`, `NoticeLevel`, `NOTICES_MAX`, `NoticeError` |
| `notice_list.rs` | 알림 목록 대화상자(꾸러미 UXR-FLOW): 지닌 알림을 새것부터, 복사와 다음 동작과 함께 보인다 | `NoticeList`, `NOTICE_LIST_DIALOG` |
| `next_action.rs` | 사람이 고칠 수 있는 이유의 다음 동작. 자리를 열 뿐 값을 고르거나 허용하지 않는다 | `NextAction` |
| `status.rs` | 상태 항목 셋의 id(`STATUS_ITEMS`), 낱말(`저장 안 됨`, `저장 중`, `저장하지 못함`, 설정의 문제 넷), 줄과 틀의 값, 문서 스냅샷과 설정 스냅샷을 줄로 옮기는 순수 함수 | `StatusFrame`, `StatusLine`, `StatusKind`, `document_status_in`, `settings_status_in` |
| `text.rs` | 디스크에서 바뀐 파일의 물음(제목, 덧붙임, 답 셋)과 실패의 낱말을 짓는 순수 함수. 작업공간의 실패 값은 `Display`가 없어서 여기서 글이 된다. 모르는 갈래는 `이 버전이 모르는 값`과 그 철자다. `hbs_workspace::document_words`의 값과 함수 몇을 다시 내보낸다. `save_error_text_with_paths`는 `save_error_text_in`과 같은 글에 남은 임시 파일을 `show`가 고른 이름으로 싣는다(AI 조작 `save_document`, 꾸러미 FU3-FIX-A, main `899fadf5`) | `changed_on_disk_prompt`, `open_failed_text_in`, `save_error_text_in`, `save_error_text_with_paths`, `command_failed_text`, `model_language` |
| `fixtures/` | `fixtures` 기능에서만 짓는 손 값(`crates/hbstudio/tests/`만 부른다). `mod.rs`, `part1.rs`(1부의 명령·메뉴·상태 항목·물음·낱말의 손 사본, 계약 27 프로젝트를 연 뒤 탐색의 행), `part2.rs`(2부 명령 넷), `part3.rs`(3부 명령·패널, 거절되는 빠른 수정을 내는 이음), `part4.rs`(4부 명령·패널과 실제 엔진 시나리오의 값), `english.rs`(1~4부 명령 제목, 메뉴, 물음 답의 영어) | `expected_commands`, `expected_english_titles`, `publish_refused_fix` |

**입구.** 이 크레이트를 쓰는 크레이트는 없다. 부르는 쪽은 `crates/hbstudio/src/main.rs`와 시험(`crates/hbstudio/tests/support/mod.rs`의 `AppHarness::start`)이다.

- `Assembly::start`: 시작 전부([49.3](../../interfaces/hbstudio.md#493-시작의-차례-계획-74의-1)). 돌아올 때 창은 아직 없다. 창은 UI 상태가 답한 뒤 `Assembly::open_main_window`에서 열린다.
- `AppInputs`(`AppInputs::new`, `AppInputs::with_pack_places`, `AppInputs::with_engine`): 실행 파일과 시험이 주는 것. 팩 자리가 없으면 분석, 레지스트리와 그에 기대는 패널이 없다.
- `AssemblyEvent`: `WindowFailed`는 실행 파일이 끝 코드로 받고, `Quit`은 시험이 끝을 보는 길이다.
- 접근자: `Assembly::models`, `Assembly::shell`, `Assembly::source_view`(탭으로만 찾는다), 패널 접근자(`Assembly::run_panel`, `Assembly::bench_panel`, `Assembly::conversation_panel` 같은 것), `Assembly::status`, `Assembly::notices`. 시험이 화면을 읽는 길이다.
- 공개 표(`COMMANDS`, `COMMANDS_PART2`, `COMMANDS_STAGE3`, `COMMANDS_STAGE4`, `COMMANDS_WAVE2`, `MENU`, `STATUS_ITEMS`)와 모듈 `text`의 문구 함수: 시험과 `crates/hbstudio/src/fixtures/`가 견준다.
- 크레이트 안에서 처음 열 곳: 무엇이 등록되는지는 `crates/hbstudio/src/assembly_register.rs`의 `registry`, 명령이 어디로 가는지는 `Assembly::run_command_id`, 창이 열릴 때 무엇을 구독하는지는 `Assembly::open_main_window`, AI 조작이 어디로 가는지는 `Assembly::perform`이다.

**주의.**

- gate: `tools/policy/layers.json`의 `hbstudio` 항목은 `layer: exe`, `gpui: all`, `deps`는 `@pure_data`, `@model`, `@ui`다. IO 크레이트에 직접 닿지 않는다: 엔진은 `hbs_station`과 `hbs_runs`, 에이전트와 조작 통로는 `hbs_assist`를 거친다. `api`의 `*` 규칙(`spawn`, `ffi`, `device`, `no-window-control`, `end-recorded-cli-only`)이 걸린다. 시험 코드가 직접 프로세스를 띄우는 길은 `hbs_testkit`뿐이다.
- `unsafe`는 하나다: `crates/hbstudio/src/app_window.rs`의 `corners::square` 안의 `DwmSetWindowAttribute` 호출([ADR 0049](../../adr/0049-square-window-corners.md)). 안전 근거는 그 자리의 `SAFETY` 주석이다. Windows가 아닌 대상에서는 `corners`가 컴파일되지 않는다. 새 창은 gpui의 `App::open_window`를 직접 부르지 않고 `app_window::open`으로 연다(시험 `win_corner`가 본다).
- 규칙을 두지 않는다. 판단은 모델·셸·뷰의 것이고 조립은 잇는다. 예외는 알림 기록(`NoticeLog`)이다. 파일은 `hbs_workspace`가 읽고 쓴다. 조립에 남은 디스크 접근은 새 파일 제안의 분석이 대상이 있는지 보는 `std::fs::symlink_metadata`(`assembly_assist_review.rs`의 `assess_new`)와, 배경 실행기에서 도는 AI 조작 경로 검사의 `std::fs::canonicalize`, `is_dir`(`assembly_operate_paths.rs`)다. `export_record`의 대상과 `open_folder`의 폴더는 UI 스레드에서 묻지 않고 그 검사의 결과를 쓴다(검토 BB3-UI의 F11, 꾸러미 BB3-FIX-OP).
- 상한: `NOTICES_MAX` = 100(알림 기록), `RECORD_PAGE` = 64와 `TEST_PAGE` = 32(조회 조작의 한 쪽). 최근 폴더(`RECENT_FOLDERS_MAX`)와 훑기(`ScanLimits::PRODUCT`)의 상한은 `hbs_workspace`의 것이다.
- 스레드를 쓰지 않는다. 길어질 수 있는 일(찾기 목록, 문서 정리, 형식 변환, 첨부 사본, 새 파일 분석, 계획 재생, 예제 만들기, 조작의 경로 검사와 진단)은 gpui 배경 실행기로 간다. 기다림은 사건으로 끝나고 끝내는 차례에 타이머가 없다.
- 패널 공장은 `Shell::new` 안에서 돌아 조립을 만지지 않는다. 만든 뷰를 `WindowParts`에 두고, 조립이 창이 열린 뒤 꺼내 구독한다(`Assembly::open_main_window`와 그것이 모으는 `register_bench_events`, `register_run_events`, `stage5_events`, `assist_events`, `operate_events`). 새 패널의 사건은 거기서 잇는다. 자리는 [ux.md 1절](../../spec/ux.md#1-화면-배치)이다.
- 명령 하나를 더하면 빠지기 쉬운 곳: 표(`crates/hbstudio/src/commands_part4.rs` 같은 표 파일, 또는 처리 모듈의 상수), 등록 차례(`command_titles`의 사슬), 처리(`Assembly::run_command_id`의 갈래), 가용성(`crates/hbstudio/src/assembly_register.rs`의 `availability`), AI 조작이면 같은 판단(`Assembly::operation_available`), 1~4부 표면이면 손 사본(`crates/hbstudio/src/fixtures/`)과 그 근거 시험(`crates/hbstudio/tests/fixture/`).
- 모듈 이름이 겹친다: `commands`는 둘(크레이트 뿌리의 표 `crates/hbstudio/src/commands.rs`, 조립 쪽의 처리 `crates/hbstudio/src/assembly_commands.rs`), `run`도 둘(`crates/hbstudio/src/assembly_run.rs`, `crates/hbstudio/src/assembly_operate_run.rs`)이다. 모듈 `wave3`, `brk`, `prj`의 표는 조립 쪽 `commands`가 들이고 `crates/hbstudio/src/lib.rs`가 다시 내보내지 않는다. 모듈 `problems`(`crates/hbstudio/src/assembly_problems.rs`)는 `assembly`가 아니라 조립 쪽 `commands`의 자식이다.
- 불변식([overview.md](../overview.md)): I3(새 파일 행과 계획 재생의 `낡음`), I6(돌 수 없는 명령과 조작은 `쓸 수 없음(이유)`, 사람의 명령과 AI 조작이 한 판단을 부름), I9(실행은 저장된 파일만: `run_file_state`).
- 한 앱에서 `Assembly::start`를 두 번 부르지 않는다(키 바인딩이 두 번 든다). 다시 시작은 둘째 앱이다([49.15](../../interfaces/hbstudio.md#4915-보장-호출자의-의무-가정하면-안-되는-것)).

**시험.** 통합 시험 실행 파일은 `crates/hbstudio/tests/hbstudio.rs` 하나이고 폴더 마흔넷을 `mod`로 묶는다(`tools/policy/layers.json`의 `integrationTests`에서 `max`가 1이다. `crates/hbstudio/tests/` 바로 아래에 `.rs`를 더 두면 둘째 실행 파일이 된다). `crates/hbstudio/tests/`에는 `.rs` 139개와 손 자료 20개가 있다. main `2461e1b`에서는 폴더 마흔여섯과 `.rs` 141개다: 꾸러미 FU-GB의 `fu_gb`(main `af19d08`)와 FU-RUN2의 `fu_run2`(main `9b3e1bb`)가 더해졌다. main `b5cd2fa`에서는 폴더 마흔아홉(모듈 마흔여덟과 모듈이 아닌 `measurements`), `.rs` 153개와 손 자료 24개다: 화면 다듬기 UIX의 `uix`와 꾸러미 KEY-G1의 `key_g1`이 더해졌다(꾸러미 CLEAN-1이 셌다). main `14f634d`에서는 폴더 예순여섯(모듈 예순다섯과 `measurements`), `.rs` 186개와 손 자료 28개다. 모듈 `inputs`, `register`, `stage5`, `assist`, `review`, `operate`, `look`, `paths`에는 `#[cfg(test)]` 단위 시험이 있고, `app_window`에는 Windows 대상의 단위 시험(`#[cfg(all(test, windows))]`: 묻는 속성과 값이 33과 1이고 값이 4바이트, Win32 핸들이 없는 창도 열리고 묻지 않음)이 있다. 통합 시험은 창 없이 gpui 시험 플랫폼에서 돈다. 기다림은 `settle`(`run_until_parked`)이나 모델 사건이고 sleep이 없다. 사례 목록은 [49.16](../../interfaces/hbstudio.md#4916-fixture-시험-대상-사례-목록)에 있다.

- 표면과 사본: `surface`(`AppInputs`, 시작의 값, 알림 기록, 상태 줄, 문구 함수, 한 언어 글의 탐지, 둘째 창 탐침), `fixture`(제품 상수와 손 사본, 손 사본과 문서의 근거), `support`(창 없는 틀: `ScratchApp`, `AppHarness`, `WindowDriver`, `Recorder`, 문서의 절과 표 읽기. 그 시험은 `crates/hbstudio/tests/support/tests.rs`). `ScratchApp::finish`는 지우지 못한 스크래치 폴더를 남기고, 그 폴더와 원인을 적은 줄 하나를 실제 stderr에 쓴다(`remove_or_leave`. 패닉하지 않고 다시 시도하지 않는다, 꾸러미 FU-GB, main `af19d08`).
- 시작·창·문서: `start`(시작, 폴더와 문서, 저장, 디스크에서 바뀐 파일, 창 닫기, 다시 시작, 상태 항목, 명령과 메뉴, 경로 창, 설정 창. 자료 `crates/hbstudio/tests/start/data/`의 UI 상태 파일 둘), `finder`, `scenario`(2부의 이은 시나리오, 기록에서 원문 줄로), `test_formats`(형식 전환, 가져오기와 내보내기), `ui_corner`(주 창의 네모 모서리, 설정 창에서 둥근 것은 설정 11 토글의 스위치뿐), `win_corner`(`crates/hbstudio/src/` 아래에서 gpui의 `open_window` 호출이 `app_window.rs`의 하나뿐. 실제 창의 바깥 모서리는 소유자 확인 J16이다).
- 작성 화면: `stage3`(3부의 팔레트, 하위 보기, 폼 편집), `fx_ui1`, `fx_ui1b`(작성 화면의 고침 물결), `fx_auth`(문맥 메뉴, 값 폼, 새 테스트의 뼈대, 폴더마다의 기억), `fx_lane`, `fx_ui2e`(단계 카드의 창 띠와 다이어그램의 축, 단계 보기에서 원문 줄로), `fx_prj`(프로젝트 검사), `fx_newprj`(새 프로젝트 마법사).
- 실행·디버그·결과: `run`(실제 엔진의 실행, 닫기, 정지, 상주 세션, 5단계 디버그. `crates/hbstudio/tests/run/events.rs`의 사건 기다림과 감독기), `fx_start`(실행 설정이 엔진까지), `fx_brk`, `fx_replay`, `fx_live`, `fx_simmon`, `fx_ask2`(사람의 물음), `fx_ui2b`(반복 회차), `fx_res`, `fx_meas`, `fx_ui2d`(결과 패널 단추의 팔레트와 내보내기).
- 벤치와 안전: `stage4`(DUT 폼, 두 창의 안전 키와 연결된 닫기, 상태 표시줄의 고르기와 배선 바꿈, 환영 예제), `fx_safe`(연결 없이 안전 상태로), `bb_fg`(기록부 읽기의 차례), `fx_wiz`(탐색과 벤치 쪽, 꺼진 이유 하나), `fx_mon`(모니터), `fx_ui2c`(엔진이 거절한 이유의 언어).
- 대화와 검토: `stage6`(대본 ACP 상대까지의 끝과 끝), `fx_ai`(자리, step 범위와 열지 않은 파일의 첨부), `fx_ai2`(앞 턴의 사본 위의 다음 요청).
- 여러 화면의 이음: `fx_ui2`(수락 줄의 기록, 다시 실행의 확인, 남은 통전, 빈 이력, DUT 프로필 제안의 검토), `fx_ui3`(검토의 자리, 팔레트의 이유, 모니터, 모르는 값).
- 후속 정리: `fu_gb`(검토 키 `ctrl-shift-r`이 조립이 묶은 `hbstudio.panel.review`를 돌림, 꾸러미 FU-GB), `fu_run2`(실행 패널이 모니터의 레지스트리를 받아 벤치 값마다 제 능력의 검증 수준을 보임, 꾸러미 FU-RUN2).
- 키: `key_g1`(카탈로그와 키 표의 손 사본, 적용 함수와 그 거절, 시작에서 읽는 키 파일, 잠긴 키의 네 경우, 벤치 다시 실행의 확인. 대본 `crates/hbstudio/tests/key_g1/bench-rerun.script`, 꾸러미 KEY-G1).
- UXR 물결: `flow`(알림 목록, 다음 동작, 상태 표시줄의 신호), `uxr_run`(직행 시작과 `f5`의 갈래), `uxr_test`(마지막 판정, 실행 표지, 실패한 것만 다시 실행), `uxr_nav`(선언과 쓰는 곳, 찾기, 뒤로와 앞으로), `uxr_work`(패널 옮기기와 최대화, 되살림, 바깥에서 고친 파일), `uxr_fin2`(탭 전환기), `uxr_w3h`(마법사와 장비 더하기), `uxr_w3i`(허가 목록), `uxr_w3k`(기록 걷기), `uxr_w3n`(대화와 검토), `uxr_w3o`(팩의 적합성 시험), `uxr_t1`(멈춘 까닭과 이름, 중단점 표지), `uxr_t2`(벤치 쪽의 장비 더하기와 다음 동작, 허가 목록을 읽지 못한 까닭, 검토를 연 뒤의 키. `revoke.rs`는 허가를 거두는 길이 물음의 답 하나뿐임을 모든 크레이트의 소스에서 본다).
- 장면: `uix`(장면 도구 `crates/hbstudio/examples/uix/`와 나눠 쓰는 관찰을 창 없는 플랫폼에서 봄: 멈춤과 모니터가 같은 실행, 확대한 모니터 띠, 결과 장면의 기록 고르기, 검토 장면. 자료는 그 예제 폴더의 `record-headers/`와 `conversation.jsonl`, 화면 다듬기 UIX).
- AI 조작: `aic_p`(조작이 사람의 길로 감), `aic_f`(사실이 화면의 값. `places.rs`는 글의 자리, 꾸러미 FU3-FIX-A), `aic_a`(새 파일 제안의 검토), `aic_stale`(새 파일 행의 `낡음`). 대본은 `crates/hbstudio/tests/aic_f/`와 `crates/hbstudio/tests/aic_p/`의 `*.script`와 `lines.txt`, 손 기준은 `fixtures/s10/control/`이다.
- 화면 언어: `lang`(명령, 찾기, 패널, 원문 탭, 창의 글을 영어와 한국어로 그려 읽는다).
- 측정: `crates/hbstudio/tests/measurements/`는 통합 시험의 모듈이 아니다. 예제 `crates/hbstudio/examples/studio_measure/main.rs`가 `#[path]`로 들이고, `Cargo.toml`의 `[[example]]`이 `test = true`라서 `cargo test`가 그 시험 `sample_reports_all_views_and_each_latency_boundary`도 돌린다.

다른 크레이트의 실행 파일(`tools/policy/layers.json`의 `testBins`에서 `map`의 `hbstudio` 줄): `hbs_cli`([io.md](io.md#hbs_cli))의 `hbs.exe`, `hbs_simhost`([io.md](io.md#hbs_simhost))의 `hbs-sim.exe`와 `hbs-sim-faults.exe`, `hbs_testkit`의 `hbs-peer.exe`, `hbs_knowledge_mcp`([io.md](io.md#hbs_knowledge_mcp))의 `hbs_knowledge_mcp.exe`, `hbs_control_mcp`([io.md](io.md#hbs_control_mcp))의 `hbs_control_mcp.exe`.

- 시험은 이것들을 `CARGO_BIN_EXE_hbstudio` 곁(빌드 폴더)에서 찾아 스크래치 설치(`target\testkit\` 아래)로 복사한다. `crates/hbstudio/tests/support/engine.rs`의 `install`은 제품 팩, 예제 프로젝트, `hbs.exe`, `hbs-sim.exe`를 복사만 하고 프로세스를 열지 않는다. `hbs-peer.exe`는 그것이 대신하는 프로그램의 이름으로 복사하고 곁에 손 대본을 둔다(`hbs_testkit::peer::script_path`, 받은 줄은 `journal_path`).
- 프로세스는 앱의 모델이 띄우고(엔진은 `hbs_station`이 `hbs_engine_client`로, 에이전트는 `hbs_assist`가 `hbs_agent`로. 지식·조작 서버는 에이전트가 띄운다), 시험이 직접 띄울 때는 `hbs_testkit::start_bounded`, `hbs_testkit::run_bounded`다. 프로세스가 도는 시험은 `hbs_testkit::supervise`로 소유한 Windows job 안의 일꾼 프로세스에서 다시 돈다(시험마다 `Limits`). 실장비, 실제 포트, 실제 에이전트는 없다.
- 프로세스 없이 벤치를 쥐는 시험은 station의 fixture 상대(`hbs_station::fixtures::publish`)를 쓴다.

자료: `crates/hbstudio/src/fixtures/`, 다른 크레이트의 `fixtures`(`hbs_workspace::fixtures`의 계약 27 프로젝트·예제·제품 팩 자리, `hbs_view_source::fixtures::scenario`, `hbs_station::fixtures`, `hbs_runs::fixtures`), 저장소 `fixtures/s1/`~`fixtures/s10/`의 손 파일, 시험 폴더 안의 손 파일(`aic_f`·`aic_p`의 대본과 `lines.txt`, `crates/hbstudio/tests/fx_simmon/brk-replace.peer`, `crates/hbstudio/tests/fx_ui2c/refusals.peer`, `crates/hbstudio/tests/run/stop.script`, `crates/hbstudio/tests/run/stop.run.jsonl`, `crates/hbstudio/tests/run/close-record.cases`).

고친 뒤 돌릴 명령: 먼저 시험이 쓰는 실행 파일을 짓고 `.\tools\cargo.ps1 build -p hbs_cli -p hbs_simhost -p hbs_testkit -p hbs_knowledge_mcp -p hbs_control_mcp --bins --all-features`, 그다음 `.\tools\cargo.ps1 test -p hbstudio --all-features`다. `crates/hbstudio/tests/hbstudio.rs`는 자기 `fixtures` 기능 없이는 `compile_error!`로 멈춘다. 핵심 gate는 이 둘을 같은 차례로 돌린다. 하류 크레이트는 없다. 거꾸로 모델, 셸, 뷰를 고치면 이 크레이트의 시험이 그 이음을 본다.

### 동작 색인

사람의 동작(팔레트, 메뉴, 키, 단추)이 조립의 어느 파일에서 처리되는지 적는다. 경로는 `crates/hbstudio/src/` 아래다(셸의 것은 `crates/hbs_shell/src/`). 명령의 뜻과 낱말은 [hbstudio.md](../../interfaces/hbstudio.md#4911-명령-메뉴-경로-창-계획-74의-10-11-12-od-20-od-26) 49.11과 [ux.md](../../spec/ux.md#212-명령-팔레트-1단계) 2.1.2절, 키는 [ux.md](../../spec/ux.md#71-키-요구) 7.1절이 규범이다.

**한 길.**

1. **등록.** `assembly_register.rs`가 조립의 명령 ID, 두 언어의 제목과 가용성을 셸의 `Registry`에 등록한다. `assembly_menu.rs`의 `MENU`는 그 ID로 일곱 메뉴에 행을 배치한다. 항목을 고르면 팔레트와 같은 `Shell::run_command`를 거친다. 최근 폴더와 결과 내보내기의 하위 목록은 해당 메뉴에서 만든다.
2. **가용성.** 조립의 모든 명령은 `assembly_register.rs`의 `availability` 한 함수가 판단한다. 갈래 함수는 `wave2_availability`, `list_availability`, `new_project_availability`, `folder_availability`(같은 파일)와 `assembly_stage5.rs`의 `availability`다. AI 조작도 이 함수를 부른다(`Assembly::command_availability`, `assembly_operate.rs`).
3. **실행.** 조립의 명령은 모두 `Assembly::run_command_id`(`assembly_commands.rs`)로 들어와 이 차례로 갈래를 찾는다: `menu_command`(`assembly_menu.rs`), `test_file_command`(`assembly_test_file.rs`), `wave2_command`(`assembly_commands.rs`), `nav_command`(`assembly_nav.rs`), `work_command`와 `own_work_command`(`assembly_work.rs`), `breakpoint_command`(`assembly_run.rs`), `project_check_command`(`assembly_problems.rs`), `keymap_command`(`assembly_keys.rs`), 구조 편집(`open_author`, `assembly_author.rs`), 대화와 검토(`show_assist`, `assembly_assist.rs`), `direct_command`(`assembly_direct.rs`), 실패한 것만 다시 실행(`assembly_rerun_failed.rs`), `walk_command`, `w3n_command`, `w3h_command`, `w3i_command`, `w3o_command`(같은 이름의 파일), `stage5_command`(`assembly_stage5.rs`), 그리고 남은 `match`.
4. **키.** 등록되는 것은 유효 표다: 조립의 적용 함수(`assembly_keys.rs`, 꾸러미 KEY-G1~G3)가 기본 표의 선언(셸의 `KEYMAP`·`DEBUG_COMMANDS`, 뷰와 키트의 선언)과 사용자 키 파일을 합쳐 한 번에 등록한다. 셸의 동작은 셸이 받아 자기 일을 하고, 명령의 키는 `RunCommand { id }`로 팔레트와 같은 길(`shell_palette.rs`의 `command_key`)을 지난다(아래 「키맵」). 편집기·찾기 막대·완성의 키도 유효 표에서 오고(`crates/hbs_ui/src/editor/key_actions.rs`의 `editor_key_binding`, KEY-G3), 팔레트의 행은 등록된 표의 키를 보인다.
5. **단추와 같은 길.** 패널 단추를 팔레트에서 부르는 명령은 그 패널의 동작을 그대로 보낸다: 벤치 명령은 벤치 패널에 `BenchAction`을 내게 하고(`bench_action_of`, 받는 곳은 `assembly_bench.rs`의 `bench_action`), 결과 명령은 `ResultsView::perform`을, 중단점 명령은 `BreakpointList::perform`을, 대화 명령은 대화 패널에 `ConversationAction`을 내게 한다(받는 곳은 `assembly_assist.rs`).

**셸 자신의 명령** (표 `crates/hbs_shell/src/command.rs`의 `SHELL_COMMANDS`, 셸이 등록하고 판단한다)

| 명령 id | 제목 | 키 | 처리 |
|---|---|---|---|
| `shell.tab.save` | `탭: 저장` · `Tab: Save` | `ctrl-s`, 메뉴 `저장` | 셸이 `TabEvent::SaveRequested`를 낸다 → `Assembly::tab_event` → `save_requested`(`assembly_tabs.rs`) |
| `shell.tab.close` | `탭: 닫기` · `Tab: Close` | `ctrl-w`, `ctrl-f4` | 셸이 닫는다(저장 안 됨이면 셸의 확인) → `TabEvent::Closed` → `tab_closed`(`assembly_tabs.rs`) |
| `shell.tab.next` | `탭: 다음 탭` · `Tab: Next tab` | `ctrl-pagedown` | 셸 |
| `shell.tab.previous` | `탭: 이전 탭` · `Tab: Previous tab` | `ctrl-pageup` | 셸 |

**`COMMANDS`** (표 `commands.rs`. 가용성은 `availability`의 끝 `match`)

| 명령 id | 제목 | 키 | 처리 |
|---|---|---|---|
| `hbstudio.project.open_folder` | `프로젝트: 폴더 열기` | 메뉴 `폴더 열기` | `choose_folder`(`assembly_commands.rs`): 벤치가 연결돼 있으면 먼저 묻고(`before_path`, `assembly_bench.rs`), 시스템 폴더 창 뒤 `Assembly::open_folder`(`assembly.rs`) |
| `hbstudio.project.rescan` | `프로젝트: 새로 고침` | | `rescan` → `Project::rescan` |
| `shell.finder.file` | `파일: 파일 찾기` | `ctrl-p` | `open_file_finder`(`assembly_finder.rs`) |
| `hbstudio.file.new_document` | `파일: 새 문서` | 메뉴 `새 문서` | `choose_new_document` → 시스템 새 경로 창 → `create_document` → `Documents::create` |
| `shell.settings.open` | `설정: 설정 열기` | `ctrl-,`, 메뉴 `설정` | `open_settings_window`(`assembly_window.rs`): 둘째 창 |
| `hbstudio.settings.open_file` | `설정: 설정 파일 열기` | | `open_settings_file`: `settings.toml`을 주 창의 문서 탭으로 연다 |
| `hbstudio.editor.find` | `편집기: 찾기` | `ctrl-f`(편집기) | `editor_action` → `SourceView::perform`(`EditorAction::OpenFind`) |
| `hbstudio.editor.replace` | `편집기: 바꾸기` | `ctrl-h`(편집기) | `editor_action` → `EditorAction::OpenReplace` |
| `hbstudio.window.close` | `창: 닫기` | 메뉴 `종료` | `close_window` → `Shell::request_close_window` → `WindowEvent` → `window_event`(`assembly_quit.rs`) |

**`COMMANDS_PART2`** (표 `commands_part2.rs`. 가용성은 `availability`의 편집기 갈래: 문서 탭이 있어야 한다)

| 명령 id | 제목 | 키 | 처리 |
|---|---|---|---|
| `hbstudio.editor.show_completions` | `편집기: 완성 보이기` | `ctrl-space`(편집기) | `editor_action` → `EditorAction::ShowCompletions` |
| `hbstudio.editor.quick_fix` | `편집기: 빠른 수정` | `ctrl-.`(편집기) | `editor_action` → `EditorAction::ShowQuickFixes` |
| `hbstudio.editor.next_diagnostic` | `편집기: 다음 진단` | `f8`(편집기) | `editor_action` → `EditorAction::NextDiagnostic` |
| `hbstudio.editor.previous_diagnostic` | `편집기: 이전 진단` | `shift-f8`(편집기) | `editor_action` → `EditorAction::PreviousDiagnostic` |

**`COMMANDS_STAGE3`** (표 `commands_part3.rs`. 분석이 없으면 `팩 자리를 받지 않음`)

| 명령 id | 제목 | 키 | 처리 |
|---|---|---|---|
| `hbstudio.editor.view_source` | `보기: 원문` | | `choose_subview` → `Shell::set_subview`(`SUBVIEW_SOURCE`) |
| `hbstudio.editor.view_steps` | `보기: 단계` | | 같음(`SUBVIEW_STEPS`) |
| `hbstudio.editor.view_diagram` | `보기: 다이어그램` | | 같음(`SUBVIEW_DIAGRAM`) |
| `shell.problems.show` | `문제: 문제 보기` | `ctrl-shift-m` | `run_command_id`의 `match` → `Shell::activate_panel`(`PANEL_PROBLEMS`) 뒤 문제 패널에 포커스 |
| `hbstudio.workspace.pick_dut` | `작업공간: DUT 프로필 고르기` | | `open_dut_finder`(`assembly_finder.rs`) |

**`COMMANDS_STAGE4`** (표 `commands_part4.rs`. 가용성은 `availability`의 `COMMANDS_STAGE4` 갈래: 엔진의 자리, 실행 패널의 `frame`의 `start`·`stop`·`rerun`)

| 명령 id | 제목 | 키 | 처리 |
|---|---|---|---|
| `shell.run.start` | `실행: 실행 시작` | `f4` | `run_command`(`assembly_run.rs`) → `open_run_settings`: 실행 설정 대화상자(`RUN_SETTINGS_DIALOG`) |
| `shell.run.stop` | `실행: 정지` | `shift-f5` | `run_command` → `RunPanel::stop` |
| `shell.run.rerun` | `실행: 마지막 실행 다시` | `ctrl-shift-f5` | `run_command` → `RunPanel::rerun` |

**`COMMANDS_WAVE2`** (표 `commands_part4.rs`. 가용성 `wave2_availability`(`assembly_register.rs`), 처리 `wave2_command`(`assembly_commands.rs`))

| 명령 id | 제목 | 처리 |
|---|---|---|
| `hbstudio.project.open_recent` | `프로젝트: 최근 폴더 열기` | `open_recent_finder`(`assembly_finder.rs`) |
| `hbstudio.show.explorer` | `탐색: 탐색 보기` | `show_panel` → `Shell::activate_panel`(`EXPLORER_PANEL`) |
| `hbstudio.show.outline` | `개요: 개요 보기` | 같음(`OUTLINE_PANEL`) |
| `hbstudio.show.command` | `명령: 명령 패널 보기` | 같음(`PANEL_COMMAND`) |
| `hbstudio.show.bench` | `벤치: 벤치 패널 보기` | 같음(`hbstudio.panel.bench`) |
| `hbstudio.show.run` | `실행: 실행·디버그 보기` | 같음(`PANEL_RUN`) |
| `hbstudio.show.results` | `결과: 결과 보기` | 같음(`PANEL_RESULTS`) |
| `hbstudio.workspace.pick_bench` | `작업공간: 벤치 파일 고르기` | `pick_context`(`ContextChoice::Bench`, `assembly_selection.rs`) |
| `hbstudio.workspace.pick_target` | `작업공간: 대상 고르기` | `pick_context`(`ContextChoice::Target`) |
| `hbstudio.editor.format_document` | `편집기: 문서 정리` | `format_document`: `hbs_workspace::standard_form`을 백그라운드에서, 결과를 되돌리기 한 걸음으로 |
| `hbstudio.editor.convert_line_again` | `편집기: 이 줄 다시 변환` | `convert_line_again`(`assembly_commands.rs`) → `SourceView::convert_line_again` → `Analysis::reconvert`를 백그라운드에서, 결과를 되돌리기 한 걸음으로, 거부는 뷰의 알림(꾸러미 CSVD-G) |
| `hbstudio.file.new_test` | `파일: 새 테스트` | `choose_new_test` → 시스템 새 경로 창 → `create_document`(`hbs_workspace::new_test_skeleton`) |
| `hbstudio.bench.setup` | `벤치: 벤치 설정` | `bench_action_of` → `BenchAction::Setup` → `bench_action`(`assembly_bench.rs`) |
| `hbstudio.bench.discover` | `벤치: 탐색` | 같음(`BenchAction::Discover`) |
| `hbstudio.bench.preflight` | `벤치: 사전 점검 시작` | 같음(`BenchAction::Preflight`) |
| `hbstudio.bench.connect` | `벤치: 연결` | 같음(`BenchAction::Connect`) |
| `hbstudio.bench.arm` | `벤치: 무장` | 같음(`BenchAction::Arm`) |
| `hbstudio.bench.keep` | `벤치: 무장 유지` | 같음(`BenchAction::Keep`) |
| `hbstudio.bench.safe` | `벤치: 안전 상태로` | 같음(`BenchAction::MakeSafe` → `make_safe`) |
| `hbstudio.bench.permit` | `벤치: 무인 실행 허가` | 같음(`BenchAction::IssuePermit`) |
| `hbstudio.bench.close` | `벤치: 연결 닫기` | 같음(`BenchAction::Close`) |
| `hbstudio.conversation.attach` | `대화: 첨부 고르기` | `conversation_command` → `ConversationAction::ChooseAttachments` → `assembly_assist.rs` |
| `hbstudio.conversation.close` | `대화: 세션 닫기` | `conversation_command` → `ConversationAction::Close` |
| `hbstudio.results.remove` | `결과: 선택한 기록 삭제` | `results_action_of` → `ResultsView::perform`(`RecordAction::Remove`) |
| `hbstudio.results.continue` | `결과: 기록 걷기 계속` | 같음(`RecordAction::Continue`) |
| `hbstudio.results.step_over` | `결과: 기록 걷기 Step Over` | 같음(`RecordAction::StepOver`) |
| `hbstudio.results.step_in` | `결과: 기록 걷기 Step In` | 같음(`RecordAction::StepIn`) |
| `hbstudio.results.step_out` | `결과: 기록 걷기 Step Out` | 같음(`RecordAction::StepOut`) |
| `hbstudio.results.end` | `결과: 기록 끝으로` | 같음(`RecordAction::End`) |
| `hbstudio.results.source_line` | `결과: 기록 위치의 원본 줄` | 같음(`RecordAction::SourceLine`) |

벤치 명령의 꺼진 이유는 벤치 패널의 단추와 같은 함수 `BenchAction::unavailable`이 준다(`wave2_availability`의 끝 갈래). 결과 명령의 이유는 `ResultsView::action_reason`이다.

**그 뒤의 표 셋** (`COMMANDS_PRJ`는 `commands_prj.rs`, `COMMANDS_NEWPRJ`는 `assembly_commands.rs` 안의 모듈 `newprj`, `COMMANDS_WAVE3`는 `commands_wave3.rs`)

| 명령 id | 제목 | 가용성 | 처리 |
|---|---|---|---|
| `hbstudio.problems.check_project` | `문제: 프로젝트 검사` | `list_availability`(프로젝트 검사의 `refusal`) | `project_check_command`(`assembly_problems.rs`) → 문제 패널을 앞으로, `ProblemsView::check_project` |
| `hbstudio.project.new_project` | `프로젝트: 새 프로젝트` | `new_project_availability` | `welcome_action`(`WelcomeAction::NewProject`, `assembly_welcome.rs`): 환영 쪽의 단추와 같은 길 |
| `hbstudio.results.start` | `결과: 기록 처음으로` | `wave2_availability`(`ResultsView::action_reason`) | `ResultsView::perform`(`RecordAction::Start`) |
| `hbstudio.results.step_back` | `결과: 기록 걷기 한 걸음 뒤로` | 같음 | `RecordAction::StepBack` |
| `hbstudio.results.failures_only` | `결과: 실패만 보기 켜고 끄기` | 같음 | `RecordAction::FailuresOnly` |
| `hbstudio.results.previous_failure` | `결과: 이전 실패` | 같음 | `RecordAction::PreviousFailure` |
| `hbstudio.results.next_failure` | `결과: 다음 실패` | 같음 | `RecordAction::NextFailure` |
| `hbstudio.results.export_junit` | `결과: 선택한 기록을 JUnit XML로 내보내기` | 같음 | `RecordAction::ExportJunit` |
| `hbstudio.results.export_csv` | `결과: 선택한 기록을 CSV로 내보내기` | 같음 | `RecordAction::ExportCsv` |

**5단계의 명령** (표 `assembly_stage5.rs`의 `commands`: 셋과 셸의 `DEBUG_COMMANDS` 여섯. 가용성 `assembly_stage5.rs`의 `availability`, 처리 `stage5_command`)

| 명령 id | 제목 | 키 | 처리 |
|---|---|---|---|
| `hbstudio.results.export_lines` | `결과: 선택한 기록을 줄 단위 CSV로 내보내기` | | `ResultsView::perform`(`RecordAction::ExportLines`) |
| `hbstudio.panel.packs` | `팩: 관리자 열기` | | `Shell::activate_panel`(`PACKS`) |
| `hbstudio.panel.monitor` | `벤치: 모니터 열기` | | `Shell::activate_panel`(`MONITOR`) |
| `shell.debug.continue` | `디버그: 계속` | `f5`(걸을 것이 없으면 `hbstudio.debug.start`) | `walker`가 고른 쪽: 실행(`RunPanel::debug_command`), 결과의 기록 걷기(`ResultsView::record_command`), 계획 재생(`RunPanel::replay_command`) |
| `shell.debug.pause` | `디버그: 일시 정지` | `f6` | 같은 갈래. 실행이 아니면 가용성이 끈다 |
| `shell.debug.breakpoint` | `디버그: 중단점 켜고 끄기` | `f9` | 원문 하위 보기의 테스트 탭에서 `SourceView::toggle_current_breakpoint` |
| `shell.debug.over` | `디버그: Step Over` | `f10` | `continue`와 같은 갈래 |
| `shell.debug.in` | `디버그: Step In` | `f11` | 같음 |
| `shell.debug.out` | `디버그: Step Out` | `shift-f11` | 같음 |

**`COMMANDS_BRK`** (표 `commands_brk.rs`. 가용성 `list_availability`의 중단점 갈래, 처리 `breakpoint_command`(`assembly_run.rs`))

| 명령 id | 제목 | 처리 |
|---|---|---|
| `hbstudio.breakpoints.show` | `중단점: 목록 보기` | `Shell::activate_panel`(`PANEL_RUN`) 뒤 중단점 목록에 포커스 |
| `hbstudio.breakpoints.go_to` | `중단점: 고른 중단점의 줄로 가기` | `BreakpointList::perform`(`BreakpointAction::GoTo`) |
| `hbstudio.breakpoints.remove` | `중단점: 고른 중단점 지우기` | 같음(`BreakpointAction::Remove`) |
| `hbstudio.breakpoints.remove_all` | `중단점: 모두 지우기` | 같음(`BreakpointAction::RemoveAll`) |

**`INTERACTION_COMMANDS`** (표 `assembly_register.rs`. 가용성은 `availability`의 앞 갈래들)

| 명령 id | 제목 | 키 | 처리 |
|---|---|---|---|
| `hbstudio.panel.conversation` | `대화: 열기` | | `show_assist`(`assembly_assist.rs`): 대화 패널을 보인다 |
| `hbstudio.panel.review` | `검토: 변경 열기` | `ctrl-shift-r` | `show_assist`: 검토 패널을 보인다 |
| `hbstudio.scenario.author` | `시나리오: 구조 편집` | | `open_author`(`assembly_author.rs`): 구조 편집 대화상자(`hbs_view_command::AuthorDialog`) |
| `hbstudio.test.switch-format` | `테스트 형식 전환` | `ctrl-alt-v` | `test_file_command`(`assembly_test_file.rs`): 원문과 변환한 형식 하위 보기를 바꾼다(`Shell::set_subview`) |
| `hbstudio.test.import` | `테스트 파일 가져오기` | | `test_file_command` → `begin_file_path`(`PathPurpose::Import`) |
| `hbstudio.test.export` | `테스트 파일 내보내기` | | `test_file_command` → 형식을 고르는 모달(`ModalSpec`, `.hbt` 또는 `CSV`) |

**UXR 물결의 명령** (표는 처리하는 파일마다 있다. 가용성은 `assembly_register.rs`의 `availability`가 그 파일의 판단을 부른다)

| 명령 id | 제목 | 기본 키 | 처리 |
|---|---|---|---|
| `hbstudio.debug.start`, `hbstudio.run.start_without_debugging` | `디버그: 디버그 시작`, `실행: 디버그 없이 실행` | `f5`(걸을 것이 없을 때), `ctrl-f5` | `direct_command`(`assembly_direct.rs`) |
| `hbstudio.run.test_at_cursor`, `hbstudio.debug.test_at_cursor`, `hbstudio.debug.plan_replay` | `실행: 커서의 테스트 실행`, `디버그: 커서의 테스트 디버그`, `디버그: 계획 재생` | | 같음 |
| `hbstudio.run.rerun_failed` | `실행: 실패한 것만 다시 실행` | | `rerun_failed`(`assembly_rerun_failed.rs`) |
| `hbstudio.results.walk_from_here` | `결과: 여기서 기록 걷기` | | `walk_command`(`assembly_walk.rs`) |
| `hbstudio.breakpoints.toggle` | `중단점: 고른 중단점 켜고 끄기` | | `breakpoint_command`(`assembly_run.rs`) |
| `hbstudio.editor.go_to_declaration`, `hbstudio.editor.find_references` | `편집기: 선언으로 가기`, `편집기: 쓰는 곳 찾기` | `f12`, `shift-alt-f12` | `nav_command`(`assembly_nav.rs`) |
| `hbstudio.project.find`, `hbstudio.editor.go_to_line`, `hbstudio.project.go_to_test` | `프로젝트: 프로젝트에서 찾기`, `편집기: 줄로 가기`, `프로젝트: 테스트로 가기` | `ctrl-shift-f`, `ctrl-g`, `ctrl-t` | 같음 |
| `hbstudio.view.back`, `hbstudio.view.forward`, `hbstudio.show.search` | `보기: 뒤로`, `보기: 앞으로`, `찾기: 찾기 보기` | `alt-left`, `alt-right`, 없음 | 같음. 찾기 보기는 `Shell::activate_panel` |
| `hbstudio.area.maximize`, `hbstudio.panel.move_left`, `hbstudio.panel.move_right`, `hbstudio.panel.move_bottom` | `보기: 영역 최대화 켜고 끄기`, `보기: 패널을 왼쪽으로 옮기기` 등 | `shift-escape`, 없음 | `work_command`(`assembly_work.rs`) → `Shell::run_workbench_command` |
| `shell.tab.switcher`, `shell.tab.switcher_back`, `shell.tab.close_others`, `hbstudio.tab.reopen_closed` | `탭: 탭 전환기`, `탭: 탭 전환기(거꾸로)`, `탭: 다른 탭 닫기`, `탭: 닫은 탭 다시 열기` | `ctrl-tab`, `ctrl-shift-tab`, `ctrl-shift-alt-t`, `ctrl-shift-t` | 앞의 셋은 `Shell::run_tab_command`, 끝은 `assembly_work.rs` |
| `hbstudio.file.reload` | `파일: 디스크에서 다시 읽기` | | `assembly_work.rs` |
| `hbstudio.view.notices`, `hbstudio.help.manual` | `보기: 알림 목록`, `도움말: 설명서` | | `assembly_flow.rs` |
| `hbstudio.bench.add_device`, `hbstudio.bench.permits` | `벤치: 장비 더하기…`, `벤치: 무인 실행 허가 목록` | | `w3h_command`, `w3i_command` |
| `hbstudio.packs.test` | `팩: 고른 팩의 적합성 시험` | | `w3o_command` |
| `hbstudio.conversation.go_to_waiting_card`, `hbstudio.conversation.open_closed`, `hbstudio.review.go_to_source` | `대화: 기다리는 카드로 가기`, `대화: 닫은 대화 열기`, `검토: 원문 줄로 가기` | | `w3n_command` |

등록된 명령의 전부와 그 차례는 `command_titles`(`assembly_commands.rs`)가 낸다. 명령마다의 키 정책은 [hbs_keymap.md](../../interfaces/hbs_keymap.md) 12절이다.

**키맵** (셸의 기본 표 선언 `KEYMAP`과 `DEBUG_COMMANDS`. 사용자 키 파일이 없을 때의 묶음이다. 문맥은 `Shell`이고 `MakeSafe`만 `Shell || HbsSettings`)

| 키 | 셸의 동작 | 하는 일 |
|---|---|---|
| `ctrl-alt-right`, `ctrl-alt-left` | `NextRegion`, `PreviousRegion` | 셸: 영역 사이의 포커스 순환 |
| `ctrl-alt-m` | `OpenMenu` | 셸: 앱 메뉴(`MENU`의 항목) |
| `ctrl-shift-p`, `f1` | `TogglePalette` | 셸: 명령 팔레트 |
| `ctrl-s` | `SaveTab` | `shell.tab.save` |
| `ctrl-w`, `ctrl-f4` | `CloseTab` | `shell.tab.close` |
| `ctrl-pagedown`, `ctrl-pageup` | `NextTab`, `PreviousTab` | `shell.tab.next`, `shell.tab.previous` |
| `ctrl-p` | `ToggleFileFinder` | `shell.finder.file`(보이면 닫는다) |
| `ctrl-,` | `OpenSettings` | `shell.settings.open` |
| `f4`, `shift-f5`, `ctrl-shift-f5` | `RunStart`, `RunStop`, `RunRerun` | `shell.run.start`, `shell.run.stop`, `shell.run.rerun` |
| `ctrl-shift-m` | `ShowProblems` | `shell.problems.show` |
| `ctrl-shift-r` | `OpenReview` | `hbstudio.panel.review`(조립이 `default_decls`에 그 id를 넘김) |
| `ctrl-shift-f12` | `MakeSafe` | 조립이 `Assembly::start`에서 `cx.on_action`으로 받아 `make_safe`(`assembly_bench.rs`). 상태 표시줄의 [안전 상태로] 단추도 같은 동작을 보낸다. 설정 창에서는 `SettingsViewEvent::MakeSafe`로 같은 `make_safe`(`assembly_window.rs`) |
| `ctrl-alt-v` | `SwitchTestFormat` | `hbstudio.test.switch-format`(조립이 `default_decls`에 그 id를 넘김) |
| `f5`, `f6`, `f9`, `f10`, `f11`, `shift-f11` | `DebugContinue`, `DebugPause`, `ToggleBreakpoint`, `DebugOver`, `DebugIn`, `DebugOut` | `shell.debug.continue` … `shell.debug.out` |

- 글자 칸이 삼키지 않는 키는 유효 표의 `passes_composition` 동작(안전 상태로, 탭 저장)의 키 하나짜리 묶음이다. 적용 함수가 `hbs_ui::replace_key_bindings`에 넘긴다(`assembly_keys.rs`).
- 뷰가 선언하는 키(팔레트 명령이 아니다): `hbs_view_review`의 `REVIEW_KEYS`(`alt-y`, `ctrl-alt-z`, `shift-alt-y`, `shift-alt-z`, `escape`), `hbs_view_conversation`의 `CONVERSATION_KEYS`(`shift-alt-a`, `shift-alt-x`), `hbs_view_settings`의 `SETTINGS_SEARCH_KEYMAP`. 셋 다 기본 표의 선언이고 묶음은 그 뷰의 `key_binding`이 짓는다. 등록은 조립의 적용 함수가 유효 표로 하고, 처리는 그 뷰 안이다(꾸러미 KEY-G1. 앞의 `install_keymap` 셋은 없다).

### AI 조작의 길

계약 59의 동작 서른다섯(`hbs_wire::operate`의 `OPERATIONS`, [hbs_control_mcp.md](../../interfaces/hbs_control_mcp.md#3-동작-표) 3절)이 조립에서 사람의 명령과 같은 길로 가는 자리다. 조립의 의무는 [hbstudio.md](../../interfaces/hbstudio.md#ai-조작의-조립-계약-59-adr-0045)의 「AI 조작의 조립」이다.

```text
에이전트 ── stdio MCP ── hbs_control_mcp.exe ── 이름 있는 파이프 ── hbs_assist::operate (통로, 카드, 승인)
  │ OperateEvent::Check / Perform / Ended
  ▼
assembly_operate.rs   operate_events → operate_event → begin_check
                      operation_available   사람의 명령과 같은 가용성(register::availability 또는 나눈 함수)
                      paths::check          4.4절의 경로, 백그라운드 (assembly_operate_paths.rs)
                      paths::same_project   검사가 돈 프로젝트가 아직 열린 프로젝트인지
                      argument_state        인자가 요구하는 상태(저장된 파일, 열린 문서, 고를 수 있는 이름)와
                                            인자 자체의 이유(없는 원본, 이름이 맞지 않는 파일, 이미 있는 대상). 승인 전
                      Check   → Assist::card_available
                      Perform → perform → perform_look | perform_check | perform_run | perform_change
  │ finish_facts → hbs_assist::operate::performed → Assist::finish_operation
  ▼
대화의 카드가 끝남(수행함 / 수행하지 못함(이유) / 거부됨(이유))
```

- 카드는 한 번에 하나다(`Held`, `Wait`). 모델이 카드를 끝내면(`OperateEvent::Ended`) `card_ended`가 그 카드만 연 창을 닫고 실행을 시작하지 않는다.
- 확인(`Check`)과 수행(`Perform`)은 같은 `begin_check`를 지난다: 승인 뒤 수행하기 바로 전에 가용성과 경로 검사를 다시 돌린다(계약 59의 4.1절). 그래서 검사가 다시 연 `HeldPath`가 최종 이름을 다시 묻고, 그 사이 이름이 바뀌었으면 `확인하는 동안 이름이 바뀜`으로 거부한다(판정 J101: 쥔 조상 폴더의 핸들은 이름 바꾸기를 막지 않는다).
- 인자 자체로 쓸 수 없는 조작은 승인을 묻기 전에 `unavailable`이다(검토 BB3-FN의 F5 = BB3-UI의 F3, 꾸러미 BB3-FIX-OP). `checked`가 검사 뒤 `paths::same_project`(그새 다른 프로젝트가 열렸으면 `열린 프로젝트가 바뀜`)와 `argument_state`를 본다. `argument_state`의 갈래: 없는 파일의 `open_document`와 `export_test`의 원본(그 문서가 열려 있지 않으면)은 `프로젝트에 없는 파일 {경로}`, `export_test`의 대상은 `act::export_test_target`(이름이 CSV가 아니면 변환의 파일 오류, 이미 있으면 `act::target_free`의 `대상이 이미 있음 {경로}`), `export_record`의 대상은 `act::target_free`, `import_test`는 `act::import_state`(이름으로 테스트 파일이 아닌 원본, 없는 원본, 이미 있는 대상 `파일이 이미 있음 {경로}`). 확인 뒤 생긴 대상은 쓰기가 덮지 않고 `수행하지 못함`으로 거부한다.
- 가져오기의 대상(`ProposalTarget`)은 확인 때부터 쥐고, 카드가 끝났고 그 제안의 행이 검토에 없으면 `let_go_of_targets`(`assembly_assist_review.rs`)가 놓는다. 대화 스냅샷이 바뀔 때(`AssistEvent::ConversationChanged`)와 검토가 바뀔 때(`ReviewChanged`, `forget_new_files`) 본다. 거부, 철회, 턴의 끝, 수행 실패 어느 끝이든 같다(검토 BB3-FN의 F4, 꾸러미 BB3-FIX-OP. 앞에는 `card_ended`가 일부만 지웠다). 쥔 카드는 기능 `fixtures`의 `Assembly::held_import_targets`로 시험이 본다: 쥔 조상 핸들이 폴더의 이름 바꾸기를 막지 않아 바깥에서는 그 쥠이 보이지 않는다.
- 설정 11의 값은 `give_setting_11`이 설정 스냅샷이 바뀔 때마다 `Assist::set_operations_without_approval`에 준다.
- 사람의 창을 기다리는 조작(무장, 벤치 실행 확인, 실행 전 확인, 마법사)은 조립의 `card_waits`와 `card_resumes`(`assembly_operate_run.rs`)로 `Assist::card_waits`와 `Assist::card_resumes`를 부르고, 답은 사람만 한다(`ask_arming`, `ask_bench_run`, `assembly_operate_act.rs`의 `open_wizard_for`).
- **글의 자리**([hbs_control_mcp.md](../../interfaces/hbs_control_mcp.md#7-돌려주는-사실의-꼴과-언어) 7절 「글의 자리」, 판정 J84, 꾸러미 FU3-FIX-A, main `899fadf5`). 조작이 짓는 모든 글(사실, 이유, 상태 낱말)이 같은 규칙을 따른다. 뿌리는 열린 프로젝트, 곧 앱이 연 폴더다(위에서 찾은 프로젝트 파일과 그 곁의 기록은 밖이다).
  - 그 아래의 자리는 뿌리에서의 상대 경로다(`hbs_workspace::relative_in`).
  - 그 밖의 자리는 역할 이름이다. 열이고 두 언어다: `assembly_operate_paths.rs`의 모듈 `role`에 여덟(`실행 기록`, `임시 파일`, `실행 입력`, `프로젝트 파일`, `프로필 입력`, `DUT 프로필`, `벤치 입력`, `PC 저장소`), `hbs_view_run`에 둘(`엔진 프로그램`, `엔진 폴더`: `engine_place`). `엔진 폴더`는 엔진을 띄우는 폴더 자신뿐이고, 그 밖의 자리(설치의 다른 파일)는 부르는 쪽이 준 역할이다: 실행 쪽 `실행 입력`(`hbs_view_run::RUN_INPUT`), 벤치 요청 `벤치 입력`(판정 J96의 7, 꾸러미 BB3-FIX-OP). 실행 패널이 조작의 시작에 알리는 글의 `실행 입력`은 `hbs_view_run`의 `operation_place`가 짓는다.
  - 조작이 받은 인자로 고른 파일은 그 인자로 말한다(`assembly_operate_act.rs`의 `file_error`, `export_failure`). 핸들의 최종 이름은 싣지 않는다. 내보내기 `export_test`·`export_record`의 성공 사실도 대상을 받은 인자 그대로 싣는다(검토 BB3-FN의 F3 = BB3-UI의 F2, 꾸러미 BB3-FIX-OP: 앞의 `export_location`과 영어 글 `export destination`은 지웠다).
  - `open_example`의 실패 글은 받은 폴더 아래에 앱이 만든 자리를 그 폴더에서의 상대 꼴로 말한다(`act::example_words`. 판정 J96의 6, 꾸러미 BB3-FIX-OP). 사람의 알림은 경로 그대로다.
  - 고르는 자리: `assembly_operate_paths.rs`의 `shown`, `place_in`. 다른 크레이트가 짓는 글은 이름이 `_with_paths`로 끝나는 짝이 자리의 이름을 부르는 쪽에게 묻는다(모델 `hbs_station`, `hbs_runs`, `hbs_workspace`, 뷰 `hbs_view_run`, 그리고 `hbs_rpc`의 `Error::said_with_paths`). 화면의 글은 같은 함수에 경로 그대로를 주므로 바뀌지 않았다.
  - 엔진이 쓴 글(꾸러미 FU3-FIX-E, 판정 J91): 엔진의 거부, 오류 답, 보낸 줄은 전송에 글로만 오므로 그 안의 절대 경로를 `hbs_engine_client`의 `engine_words_with_paths`가 찾고(`Places::Shown`), 조립의 `HostPlaces::place`가 이름을 준다. 길은 `operate_runs`와 `run_state`(실행의 끝), `bench_fault`(벤치 고장), `preflight_problems`(사전 점검), 정거장의 `SpawnFailed`(엔진을 쓸 수 없는 까닭), 실행 패널의 `fail_engine`(시작 대기 중의 통로 끝과 클라이언트 오류)이다. 사람의 화면은 `Places::Written`이라 엔진의 글 그대로다.
  - 경로 검사의 거부(판정 J85): `held_refused`가 `경로를 확인하지 못함 {path}: {까닭}` / `Could not check the path {path}: {reason}`으로 짓는다. 까닭은 시스템이 거부한 단계면 운영체제의 글이고, 확인이 찾은 사실이면 `HeldPathError::cause_in`의 두 언어 고정 글이다(`확인하는 동안 이름이 바뀜`, `경로에 상위 폴더가 없음`, `경로에 파일 이름이 없음`, `경로의 한 부분이 폴더가 아님`). 꾸러미 BB3-FIX-OP가 더한 것: 아직 없는 파일의 폴더가 없는 경로(`HeldPath::parent_exists`가 거짓)도 검사가 `경로에 상위 폴더가 없음`으로 승인 전에 거부한다(앞의 승인 뒤 `missing_parent`와 「상위 폴더 없음」은 지웠다). NUL 글자가 든 경로는 시스템에 묻기 전에 `nul_refused`가 `경로에 NUL 글자가 있음`으로 거부한다. 시스템이 준 오류가 아니면(운영체제의 오류 코드 없음) `system_text`가 `시스템의 글 없음` / `No system text`를 쓴다(검토 BB3-FN의 F11). 그 글을 짓는 `paths::not_checked`는 `operate::not_checked`로 조립의 다른 모듈에도 열려 있다: AI가 제안한 새 파일의 대상 자리를 확인하지 못한 행이 같은 글을 쓴다(`assembly_assist_review.rs`의 `nothing_at`, 꾸러미 BB3-FIX-TAIL). 절대 경로 인자가 있는 폴더인지는 검사가 배경에서 `Checked::folders`에 담는다(`open_folder`. 앞의 UI 스레드 `is_dir`, 검토 BB3-UI의 F11).
  - 시험: `crates/hbstudio/tests/aic_f/places.rs`(열린 폴더가 프로젝트의 하위 폴더 `sub`이고 프로젝트 파일과 기록은 그 위에 있는 앱: `the_records_above_the_open_folder_are_named_by_their_role`, `the_files_an_operation_names_are_named_by_their_arguments`, `an_operations_run_saves_no_unsaved_input_of_the_person`, 그리고 엔진이 쓴 글의 `an_engines_load_refusal_names_its_host_locations_by_their_places`, `an_engines_digest_refusal_names_the_file_by_its_project_path`: 재생 상대의 손 대본 `refused-load.script`, `refused-digest.script`가 시작 줄의 기록 폴더와 최종 이름을 옮겨 적는다), `crates/hbstudio/tests/aic_f/bench.rs`의 `a_refused_close_names_the_engines_host_locations_by_their_places`(대본 `close-refused-placed.script`). 그런 앱은 `crates/hbstudio/tests/aic_p/mod.rs`의 `operated_below`가 `Above`(위 프로젝트의 프로젝트 파일과 파일)로 짓는다. 단위 시험은 `assembly_operate_paths.rs`의 `a_refused_path_says_why_in_both_languages`, `a_location_of_the_engines_words_is_named_by_its_place`, `assembly_operate_run.rs`의 `a_preflights_problems_name_the_host_locations_of_the_engines_words_by_their_places`다. 꾸러미 BB3-FIX-OP가 더한 시험: `places.rs`의 `an_exports_target_is_named_by_the_argument_it_was_given`, `an_arguments_own_reason_is_said_before_any_approval`, `an_import_lets_go_of_its_target_however_its_card_ends`, `facts.rs`의 `an_export_is_the_records_and_never_over_a_file`, 단위 시험 `assembly_operate_paths.rs`의 `a_path_whose_folder_is_not_there_is_refused_by_the_check`, `paths_checked_in_another_project_are_refused`, `a_failure_names_the_argument_and_the_systems_text`(늘림), `assembly_operate_act.rs`의 `an_imports_and_an_exports_arguments_are_judged_before_the_approval`, `an_examples_failure_names_what_it_made_from_the_given_folder`, 그리고 문서 대조 `tests/fixture/mod.rs`의 `the_operations_reasons_are_ux_3s_words`(조작의 이유 글이 `ux.md` 3절의 낱말인지). `NameChanged`를 실제 폴더 이름 바꾸기나 수행 전의 다시 보기로 보는 시험은 없다(단위 시험은 이름 묻는 함수를 바꿔 끼운 `hbs_files`의 `a_name_that_changes_while_it_is_checked_is_said_so`, 글은 위 `a_refused_path_says_why_in_both_languages`).

| 동작 | 가용성(같은 함수) | 수행(파일 · 함수 → 사람의 길) |
|---|---|---|
| `get_state`, `get_run`, `get_record` | 없음 | `assembly_operate_look.rs` · `perform_look`: 화면이 그리는 스냅샷에서 사실을 짓는다 |
| `list_tests`, `list_profiles`, `list_benches`, `list_records` | `folder_availability` | `perform_look` |
| `list_packs` | `hbstudio.panel.packs`의 판단 | `perform_look` |
| `get_diagnostics`(파일 없음) | `hbstudio.problems.check_project`의 판단 | `assembly_operate_check.rs` · `perform_check`: 프로젝트 검사를 돌린 보고 |
| `get_diagnostics`(파일), `get_plan` | 분석이 있는지 | `perform_check`: 열린 문서의 지금 판의 분석과 그 계획 |
| `open_folder` | `hbstudio.project.open_folder`의 판단 | `assembly_operate_act.rs` · `perform_change` → `Assembly::open_folder` |
| `new_project` | `hbstudio.project.new_project`의 판단 | `perform_change` → `open_wizard_for` → `new_project_at`(`assembly_welcome.rs`) |
| `open_example` | `example_reason`(`assembly_welcome.rs`) | `perform_change` → `open_example_for` → `open_example_project` |
| `open_document` | `folder_availability`, 인자(없는 파일은 `프로젝트에 없는 파일`, `argument_state`) | `perform_change` → `open_document_request`(`assembly.rs`) |
| `new_test` | `new_test_reason`(`assembly_commands.rs`) | `perform_change` → `create_document` |
| `save_document` | 인자의 문서 상태(`argument_state`) | `perform_change` → `save_requested`(`assembly_tabs.rs`) |
| `import_test` | `hbstudio.test.import`의 판단, 인자(`act::import_state`) | `perform_change` → `import_for` → `Assist::propose_new_file`(쓰지 않고 검토로) |
| `export_test` | 인자(`.hbt`, 없는 원본, `act::export_test_target`) | `perform_change` → `export_test_for`(덮지 않는 쓰기) |
| `export_record` | 인자(기록이 있는지, `act::target_free`) | `perform_change` → `export_record_for` → `RunResults::read_from`(배경 실행기) → `ResultsView::export_reason` → `Runs::export_record` |
| `set_setting` | `setting_reason`(`hbs_view_settings::controls_unavailable_in`) | `perform_change` → `set_setting_for` |
| `choose_dut`, `choose_bench` | `hbstudio.workspace.pick_dut`, `pick_bench`의 판단 | `perform_change` → `choose_file_for` |
| `choose_target` | `hbstudio.workspace.pick_target`의 판단 | `perform_change` → `choose_target`(`assembly_selection.rs`) |
| `start_simulation` | `start_available`: `shell.run.start`의 판단과 `RunPanel::start_reason` | `assembly_operate_run.rs` · `perform_run` → `start_for` → `RunPanel::start_for_operation` |
| `start_bench_run` | 같음 | `perform_run` → `ask_arming` 또는 `ask_bench_run`(사람의 창) → `start_for` |
| `stop_run` | `stop_available`(`RunPanel::stop_reason`) | `perform_run` → `RunPanel::stop` |
| `pause_run`, `debug_control` | `shell.debug.pause`, `debug_command`가 고른 `shell.debug.*`의 판단 | `perform_run` → `stage5_command`(디버그 키와 같은 처리) |
| `set_breakpoint` | 그 문서를 활성 탭으로 친 `shell.debug.breakpoint`의 판단(`document_context`) | `perform_run` → `breakpoint_for` |
| `replay_plan` | 그 문서를 활성 탭으로 친 `hbstudio.debug.plan_replay`의 판단 | `perform_run` → `replay_for` → `open_plan_replay_of`(`assembly_stage5.rs`) |
| `bench_discover` | `bench_reason`(`BenchAction::unavailable`) | `perform_run` → `discover_for_operation`(`assembly_bench.rs`) |
| `bench_connect`, `bench_preflight`, `bench_close` | 같음 | `perform_run` → `operate_bench_action`(`assembly_bench.rs`) |
| `make_safe` | 같음(`BenchAction::MakeSafe`) | `perform_run` → `make_safe`(`assembly_bench.rs`) |

### 시작의 차례

`main`에서 창이 뜨기까지다. 규범은 [hbstudio.md](../../interfaces/hbstudio.md#493-시작의-차례-계획-74의-1) 49.3이다.

1. **`main`**(`main.rs`). `std::env::current_exe`로 실행 파일 자리를 얻고 `hbs_workspace::app_places`로 앱 폴더와 팩 자리를 받는다. `PackPlaceInputs`(제품 팩, 신뢰 기록의 뿌리, 사용자 팩)와 `EnginePlace::new`(엔진 `hbs.exe`의 자리)로 `AppInputs`를 짓는다. `gpui_platform::application`의 `run` 안에서 `Assembly::start`를 부르고 `AssemblyEvent::WindowFailed`를 구독한다. 실행 파일의 경로를 모를 때, `start`의 `Err`, `WindowFailed`만 표준 오류와 0이 아닌 끝 코드다.
2. **키 묶음**(`Assembly::start`, `assembly_keys.rs`의 `start_keys`). 카탈로그(셸, 명령의 정책 표 `COMMAND_KEY_POLICIES`, 설정 창, 검토, 대화, 키트 편집기의 선언)를 짓고 기본 표와 잠긴 묶음을 적용 함수로 등록한다. 카탈로그나 처음 적용이 실패하면 `StartError::Keymap`이다. 키 파일(`hbs_workspace::Keymap`)은 UI 상태를 읽기 시작한 뒤 읽고, 그 표를 적용 함수가 등록한다.
3. **모델.** `Documents`, `Project`(`ScanLimits::PRODUCT`), `WorkspaceContext`, `Navigator`, `Settings`, `UiStateStore`. 입력에 팩 자리가 있으면 `Registries`와 `Analysis`. 그리고 `hbs_assist::Assist`, `hbs_station::Station`(엔진 자리), `hbs_runs::Runs`. 이 모두가 `Models`다. 원문 뷰들이 함께 쓰는 `SourceServices`(분석이 있으면 `with_analysis`)를 짓는다.
4. **등록.** `Fixed::new`(셸이 받는 한 줄 글을 한 번 검사), `WindowParts::new`(설정 스냅샷의 `Look`), `register::registry`(패널, 상태 항목 셋, 명령, 메뉴)를 `Assembly::new`와 함께 짓는다. 등록은 창이 열릴 때까지 `Registry`로 쥔다. 셸이 거절하면 `StartError::Registration`이다.
5. **구독**(`Assembly::new`). `Documents`, `Project`, `Settings`, `UiStateStore`, `Runs`, `Navigator`(`NavigatorEvent::Requested` → `open_document`, `NavLineEvent` → `open_recorded_line`), `Station`(안전 잠금 `sync_safety_lock`, 벤치 표시 `sync_bench_chrome`), 창 닫힘(`on_window_closed`), `Analysis`의 사건을 받는다.
6. **UI 상태 읽기.** `UiStateStore::load`(백그라운드)를 부르고, 앱 전체에 `MakeSafe` 동작을 받는 `cx.on_action`을 건다. `start`는 여기서 돌아온다. 창은 아직 없다.
7. **주 창**(`assembly_window.rs`). 읽기가 `UiStateEvent::Loaded`로 답하면 `ui_state_loaded`가 대화 선택, 최근 폴더, 폴더마다의 마지막 선택을 되살리고 배치 글을 `layout_from_text`와 `PreparedLayout::for_app`으로 읽은 뒤 `open_main_window`를 부른다. 그 안에서 `cx.open_window`가 `Shell::new`(쥔 등록)를 짓고, 패널의 공장들이 이때 뷰를 만들어 `WindowParts`에 둔다. 창이 열리지 않으면 `AssemblyEvent::WindowFailed`를 내고 끝낸다.
8. **창의 구독.** 셸의 `TabEvent`(`assembly_tabs.rs`), `WindowEvent`(`assembly_quit.rs`), `PromptEvent`, `FinderEvent`, `ShellNotice`, 환영·탐색·개요·명령·상태 항목·실행·결과 뷰의 사건, 그리고 `register_bench_events`(`assembly_bench.rs`), `register_run_events`(`assembly_run.rs`), `stage5_events`(`assembly_stage5.rs`), `assist_events`(`assembly_assist.rs`), `operate_events`(`assembly_operate.rs`), `remembered_choice_events`(`assembly_window.rs`)를 건다. 그 뒤 모니터 입력, 5단계 배치, 상태 표시줄의 고르기와 항목, 제목, 환영 쪽, 벤치 표시를 맞추고 창 전에 열린 문서를 보인다.
9. **세션 복원.** UI 상태에 세션이 있으면 `restore_session`이 그 폴더를 열고 문서를 하나씩 연다(탭의 차례를 지킨다). 없으면 환영 쪽에 포커스를 둔다.

창은 UI 상태 파일 하나의 읽기만 기다린다. 훑기, 레지스트리, 설정 파일, 엔진을 기다리지 않고 프로세스를 띄우지 않는다(PF-5).
