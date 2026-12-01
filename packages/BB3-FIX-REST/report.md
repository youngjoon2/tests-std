# BB3-FIX-REST 보고
- rev: 21 | package: BB3-FIX-REST | status: done
- branch: pkg/BB3-FIX-REST | commit: ac884ae5f4748266046c4d0b2426814d86fa2f1c | gate: PASS

> 주도 세션이 옮김: 에이전트의 마지막 메시지 본문이다. 에이전트는 `target\bb3fix\report.md`를 쓰지 못했다(파일 도구가 거절).

## 변경 요약

1. **UI-F1의 같은 꼴(`hbs_view_run`) 고침.** 넘치면 키트의 세로 막대가 보인다(`ux.md` 4절, J57). BB3-FIX-UI의 꼴을 따랐다.
   - **Output 탭**(`src/panel.rs`, `run-output`)
     - 구조: `relative` 틀, `track_scroll(output_scroll)`, 세로 막대. 탭이 그려지지 않는 프레임에서는 막대의 틀을 비운다.
     - 새 공개 함수: `RunPanel::output_scrollbar()`
     - 시험 `tests/run/fx_ui2d.rs`의 `output_taller_than_its_tab_shows_the_kit_bar`: 800 × 600에서는 막대가 없고, 높이 100에서는 막대가 트랙과 함께 탭 안에 있다. Inspect 탭에서는 없다.
   - **실행 전 확인의 줄 목록**(`src/review.rs`)
     - 구조: `Prompt`가 목록의 세로 막대를 쥔다. 상자 높이는 상수 `LIST_HEIGHT` 180 DIP이고, 선택자는 `reviewed-run-lines`다. 패널과 실행 설정 두 곳 모두에 막대가 있다.
     - 새 공개 함수: `RunPanel::review_scrollbar(cx)`
     - 시험 `tests/run/fx_ui2.rs`의 `accepted_lines_taller_than_their_box_show_the_kit_bar`: 줄이 30개면 막대가 있고, End 키 뒤에는 끝에 있다. 줄이 1개이거나 확인을 닫으면 막대가 없다.
   - **변이 확인.** 두 곳의 막대를 지운 트리에서 두 새 시험이 실패했다.
2. **UI-F6의 같은 꼴 고침.**
   - 재생 시계 행의 키를 `hbs_workspace::plan_words::POSITION.label_with(lang.labels())`로 짓는다. 선택자는 `run-plan-row:<키> · <시계>`다.
   - 시험: `crates/hbstudio/tests/fx_replay/mod.rs`의 `plan_row_drawn`. 한국어 시험 하나와 영어 시험 하나에서 부른다.
   - 한계: 글자가 전과 같다. 그래서 이 시험이 잡는 변이는 계획 낱말과 패널 키가 어긋나는 경우다.
3. **J102 메뉴 「보기 → 원문」 고침.**
   - `assembly_menu.rs`의 메뉴 이름을 `Source` / `원문`으로 바꿨다.
   - 가용성은 BB3-FIX-UI가 이미 J102대로 두었다: `.hbt`·TOML 탭에서 켜지고, `.csv` 탭에서 꺼진다.
   - 손 fixture `fixtures/part1.rs`의 메뉴 표를 고쳤다.
   - 새 시험 `tests/fx_ui1b/views.rs`의 `the_view_menu_s_source_has_the_palette_s_name_and_picks_the_tab_s_source`가 보는 것:
     - 이름이 두 언어에서 팔레트 제목과 맞는다.
     - `.hbt` 탭은 단계 보기에서 원문으로, DUT 탭은 폼에서 TOML 원문으로 간다.
     - `.csv` 탭에서는 두 언어의 이유와 함께 꺼진다.
4. **보호 경로의 주석.** `crates/hbstudio/Cargo.toml`의 `[[example]] uix_scenes` 주석을 「its 100 default and 76 zoomed captures」로 고쳤다. 주석 밖은 그대로다.

### 사람이 보는 글이 바뀐 곳
| 자리 | 전 | 뒤 |
|---|---|---|
| 메뉴 「보기」의 셋째 항목(영어) | `Source (.hbt)` | `Source` |
| 같은 항목(한국어) | `원문 (.hbt)` | `원문` |

모양만 바뀐 곳: Output 탭과 실행 전 확인 줄 목록은 넘치면 세로 막대가 보인다.

## 수용 기준별 근거
1. 1~3마다 고침과 창 없는 시험이 있다. 4는 주석만 고쳤다.
2. 바뀐 글은 위 표에 있다.
3. 핵심 gate PASS.

## 설계 결정과 이유
- **Output 탭의 막대.** 모니터 상세의 꼴을 따랐다. 가로 막대는 두지 않았다: 출력 줄은 잘림과 툴팁(`TruncatedLabel`)이다.
- **확인 줄 목록의 막대.** 패널과 실행 설정이 함께 쓰는 `Launch`의 `Prompt`가 막대를 쥔다. 줄은 감싸는 글이다.
- **재생 행의 선택자.** 실행 위치 행의 `run-position:`과 같은 꼴이다.
- **문서.** 셋을 고쳤다:
  - `hbs_view_run.md`: 「꾸러미 BB3-FIX-REST」 절
  - `hbstudio.md`: 49.31 표와 FX-UI1b 절의 2
  - `ux.md` 1절: View의 「원문」 이름과 탭마다의 동작

## gate 출력
```text
[gate] Selection: owners of changed files [hbs_view_run, hbstudio]; crate entries []; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2376 file(s) from 74 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 460 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **2의 시험 한계.** 위에 적었다.
- **실행 설정 쪽 확인 화면.** 막대는 같은 코드이고, 시험은 패널 쪽만 본다.
- **소유자 확인 필요.** 새 막대 둘의 모양, 메뉴의 새 이름과 팝업 폭.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- **`docs/manual/README.md`**
  - 309행과 5944행 근처의 메뉴 이름: `원문 (.hbt)` → `원문`, `Source (.hbt)` → `Source`
  - 693, 1246, 7037행 근처: 메뉴 「보기 → 원문」은 같은 명령이다. `.hbt` 탭에서는 `.hbt` 원문, TOML 탭에서는 TOML 원문을 고르고, `.csv` 탭에서는 꺼진다.
  - 넘치는 곳의 막대 목록에 Output 탭과 실행 전 확인 줄 목록을 더한다.
- **`docs/spec/functional-spec.md`.** 메뉴 이름과 탭마다의 동작, 막대의 자리 목록.
- **`docs/architecture/code-map/app.md`(`hbs_view_run`).**
  - `panel.rs`: `output_bar`, `RunPanel::output_scrollbar`, `RunPanel::review_scrollbar`, `run-plan-row:`
  - `review.rs`: `Prompt`의 막대, `LIST_HEIGHT` 180 DIP
  - 상한 목록에 `LIST_HEIGHT`를 더한다.
  - 시험: `plan_row_drawn`, `fx_ui1b/views.rs`의 새 시험
- **`docs/process/handover.md`.** 「`hbs_view_run`의 막대 없는 두 곳」은 닫힘이다.

## 리드에게 요청
없음.

REPORT BB3-FIX-REST ac884ae5f4748266046c4d0b2426814d86fa2f1c gate=PASS
