# S3-CLN 정리 목록 (주도 세션의 판정, 2026-11-23)

목록 에이전트가 main b9fdab0을 읽기만 하고 낸 후보(코드 22, 파일 4, 그리고 "후보가 아닌 것")를 주도 세션이 판정했다. 받아들인 것만 한다. 고치는 방법은 이 세션이 정한다. 동작(제품의 출력, 기록, 종료 코드, 화면의 글)은 바뀌지 않는다. 다만 C절의 둘은 계약과 제품이 어긋난 것이라 계약대로 고친다.

후보의 위치는 b9fdab0 기준이다. 지금 트리에서 다시 확인하고, 사실이 아니면 하지 않고 보고한다.

## A. 지운다

| # | 무엇 | 위치(b9fdab0) | 근거 |
|---|---|---|---|
| A1 | `MenuEntry::is_enabled()` | `crates/hbs_ui/src/menu.rs:49` | 저장소 전체에서 정의 한 줄뿐. 계약은 타입만 적는다 |
| A7 | 쓰지 않는 일반 의존 | `hbs_driver_std`의 `futures`, `hbs_engine_client`의 `hbs_schema`, `hbs_link`의 `hbs_plan`(과 `hbs_plan/fixtures` 기능 전달), `hbs_simhost`의 `hbs_script`, `hbs_station`의 `hbs_schema`(과 `fixtures` 기능의 `hbs_schema/fixtures`), `hbs_transport`의 `hbs_schema` | 그 크레이트의 어떤 `.rs`에도 이름이 없다. 지운 뒤 빌드와 시험이 그대로 지나야 한다 |
| A9 | 쓰지 않는 dev 의존 | `hbs_view_diagram`과 `hbs_view_problems`의 `hbs_testkit`, `hbstudio`의 `hbs_plan`(fixtures) | 같다 |
| A10 | 물려받는 크레이트가 없는 `[workspace.dependencies]` 항목 | 뿌리 `Cargo.toml`의 `hbs_simhost`, `hbs_cli`, `hbs_driver_std`, `hbstudio` | 어느 매니페스트도 `workspace = true`로 쓰지 않는다. `hbs_debug`는 5단계가 쓰므로 남긴다 |

## B. 옮기거나 하나로 모은다

| # | 무엇 | 위치(b9fdab0) | 받아들인 이유 |
|---|---|---|---|
| A2, A3, A4 | 제품이 쓰지 않고 시험만 읽는 낱말 상수와 표: `hbs_view_run`의 `OUTCOME_UNKNOWN`, `hbs_view_diagram`의 `PLAN_POSITION`, `PLAN_CLOCK`, `PlanInterval::position()`, `clock()`, `hbs_view_results`의 `RESULT_NOTICES` | `hbs_view_run/src/lib.rs:11`, `hbs_view_diagram/src/timeline.rs:3-4, 63-69`, `hbs_view_results/src/lib.rs:13` | 시험이 상수만 보므로 화면의 낱말이 바뀌어도 잡지 못한다. 낱말의 원천을 하나로 하고(제품이 그 원천을 쓰거나 상수를 없앤다), 시험은 화면에 실제로 그려지는 낱말을 단언한다. `hbs_view_diagram.md`가 계약으로 적은 표면은 계약대로 둔다 |
| A8 | 시험에서만 쓰는 일반 의존을 dev 의존으로 | `hbs_engine`의 `hbs_text`, `hbs_runs`의 `hbs_wire`와 `futures`, `hbs_simhost`의 `hbs_text` | 제품 의존 그래프를 실제와 맞춘다 |
| A12 | 문서 오류 낱말의 두 벌 | `hbs_view_run/src/words.rs:4-64` ↔ `hbstudio/src/text.rs:75-312` | 같은 상태 문구가 두 곳에 있으면 갈라진다(ux 3절 고정 어휘). 계층 규칙(AGENTS 5절) 안에서 한 자리로 모은다 |
| A13 | `DerivedState`의 낱말과 아이콘 세 벌 | `hbs_view_command/src/state.rs:22, 30`, `hbs_view_steps/src/state.rs:33, 41`, `hbs_view_diagram/src/state.rs:37`과 그 머리 | 같다 |
| A14 | `Value`를 글로 바꾸는 함수 두 벌 | `hbs_view_command/src/display.rs:12` ↔ `hbs_view_steps/src/rows.rs:601` | 값의 표기가 화면마다 갈라지지 않게 한 자리로 |
| A15 | `hbt_value`(비공개) 두 벌 | `hbs_catalog/src/forms.rs:761` ↔ `hbs_sim/src/setup.rs:971` | `hbs_sim`은 이미 `hbs_catalog`에 의존한다. 규칙 6(쌍둥이는 기술 파일 해석에 닿지 않음)을 어기지 않는 경우에만 모은다. 어기면 하지 않고 보고한다 |

## C. 계약과 제품이 어긋난 것(확인하고 계약대로)

| # | 무엇 | 근거 |
|---|---|---|
| C1 | `hbs_ui`의 `commit_composition`(`editor/mod.rs:1294`) | `hbs_ui.md` 1020, 1292행은 "이어 가야 하는 주인은 먼저 부른다"고 적는데 제품의 주인 가운데 부르는 곳이 없다. 조합 중인 한글이 포커스 이동, 저장, 탭 전환에서 어떻게 되는지 계약과 대조한다. 계약이 부르기를 요구하는 자리면 부르게 하고 그 동작을 시험한다. 요구하지 않는 자리면 그 판단을 보고한다 |
| C2 | `hbs_workspace`의 `UiStateStore::idle`(`ui_state.rs:218`) | `hbs_workspace.md` 627행은 "조립은 창을 닫기 전에 답을 기다린다"고 적는데 조립이 부르지 않는다. 창을 닫을 때 쓰는 중인 UI 상태가 잘리지 않는지 계약과 대조하고, 계약대로 고치고 시험한다 |
| B1~B4 | 계약이 손 기준으로 적었는데 아무 시험도 읽지 않는 fixture: `fixtures/s3/adapter/plan-validation.cases`, `rig-journal.cases`, `safety-round.cases`, `stream-barrier.cases` | `hbs_adapter.md` 27, 62, 72, 156행 등. 지우지 않는다. 계약이 적은 대로 시험이 그 파일을 읽고 단언하게 한다. 계약의 글과 파일이 맞지 않으면 그 차이를 보고한다 |

## D. 작은 손질

| # | 무엇 |
|---|---|
| A6의 일부 | `FontSize::new`(`hbs_ui/src/metrics.rs:37`)가 `MIN`/`MAX` 대신 리터럴 `12..=24`를 쓴다. 상수를 쓰게 한다. 탐침 getter 자체는 남긴다 |
| A11의 일부 | 뷰 다섯(command, diagram, steps, results, run)의 매니페스트 주석이 없는 `src/fixtures/`를 가리킨다. 주석만 맞춘다. 기능의 전달은 남긴다 |
| A21 | 낡은 단계 주석: `hbs_cli/src/stage_three.rs:1`("remains gated until S3-ON"), `hbs_catalog/src/registry.rs:62`, `parts.rs:33`, `fixtures/demo.rs:280`, `fixtures/registry.rs:139`("before S3-GW2"), `hbs_catalog/src/fixtures/registry.rs:663`("stage stub until S2-N6"), `hbs_debug/src/table.rs:2`, `hbs_ui/src/metrics.rs:6`. 지금 사실로 고치거나 지운다 |
| 문서 | 지운 것과 옮긴 것을 가리키는 계약 문서(`docs/interfaces/`)와 `fixtures/README.md`의 문장. `hbs_testkit.md` 17, 247행과 `hbs_testkit/src/supervisor.rs:4`의 `legacy\salvage\supervisor\`는 지워졌다: 태그 `pre-pivot`의 옛 대역 크레이트 시험이라고 쓴다(그 크레이트 이름은 이름 훑기 낱말이라 쓰지 않는다). `hbs_text.md` 295행의 `legacy\crates\hbs_doc`은 태그 `pre-pivot`의 `crates/hbs_doc`이다 |

## 하지 않는 것(판정)

- A5 `run_bench`: 콘솔 지킴이 없는 시험의 진입점이다. 남긴다.
- A6의 탐침 getter: 가상화 시험의 탐침이다. 남긴다.
- A16 `text_area`와 `text_input`의 같은 처리기, A17 `follow`: 구조 변경이고 IME 회귀 위험이 크다. 뒤로 미룬다(보고에 후보로 남긴다).
- A18, A19: 손 값 규칙으로 일부러 둔 사본이다. 남긴다.
- A20: 시험 도우미의 사본. gpui 하니스를 모을 자리가 없다(testkit에 gpui가 없다). 남긴다.
- A22: 비 Windows 갈래는 "쓸 수 없음" 오류만 내고 계약 10이 든다. 남긴다.
- 계약 표면인데 쓰이지 않거나 시험만 쓰는 것(`Shell::set_preferred`, `Menu::set_entries`, `inline_dotted` 등): 지우려면 계약 변경이다. 이번에는 하지 않는다. 다만 C1, C2처럼 계약이 제품의 호출을 요구하는 것이 더 보이면 같은 방식으로 다룬다.
- 뒤 단계가 쓸 것(`hbs_debug`, `hbs_rpc::mcp`, `hbs_transport`의 `read_until`, `Invalidation`의 두 변형), 시험 전용 실행 파일의 몸, `hbs_wire`의 가리기 함수, 같은 바이트의 기준 파일들: 남긴다.

## 보고

`report-CLN.md`(AGENTS 8절 형식). 항목마다 한 일, 근거(무엇이 쓰지 않는지, 빌드와 시험), 하지 않은 것과 이유. C절은 계약과 대조한 결과와 새 시험이 잡는 변이. 끝 줄 `REPORT S47-X <커밋> gate=PASS|FAIL stage=CLN`. 정리는 단계가 아니므로 단계 끝 커밋 없이 바로 4단계 계획으로 간다. 주도 세션은 이 몫을 4단계와 따로 main에 병합할 수 있다.
