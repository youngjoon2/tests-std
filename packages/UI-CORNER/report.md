# UI-CORNER 보고
- rev: 18 | package: UI-CORNER | status: done
- branch: pkg/UI-CORNER | commit: 6731a3492d8604d5982f5409bcc7141774e4b1e1 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

커밋은 하나다(6731a349). 범위 파일만 고쳤다(23개, base ffaca1bd부터).

**키트(`hbs_ui`)**
- 상자를 둥글게 그리던 `.rounded(...)` 열일곱 자리를 지웠다.
  - `button.rs`: `Button`, `StatusLabel`
  - `combobox.rs`: 목록
  - `editor/element.rs`: 찾기 막대 단추(`bar_button`)
  - `editor/menu_view.rs`: 메뉴의 목록과 옆 도움말
  - `lane.rs`: 구간 막대(1 DIP 반경이었다)와 길이 칩
  - `menu.rs`: 목록
  - `modal.rs`: 답과 `overlay_layer`의 상자
  - `tabs.rs`: 닫기 표시
  - `toggle.rs`: 바깥 상자, 바탕, 손잡이
  - `tooltip.rs`
- `UiMetrics::radius`를 지웠다. 쓰는 곳이 없어졌다(AGENTS 10절).
  - `UiMetrics`의 문서 주석이 규칙의 한 자리다: 반경 치수가 없고, 어떤 부품도 상자를 둥글게 그리지 않는다. 둥근 모양은 저장 안 된 표시 하나다.
- 토글의 손잡이는 반 rem의 각진 네모다.
  - 꺼짐은 앞끝에서 속이 비고(테두리만), 켜짐은 뒤끝에서 속이 찼다.
  - 자리, 채움, 토큰, 치수는 그대로다.
- `tabs.rs`의 `dirty_dot`(저장 안 된 표시)는 둥근 채 두었다. 주석에 까닭(ADR 0046의 예외)을 적었다.

**조립(`hbstudio`)**
- `src/items.rs`: 상태 표시줄 항목의 포커스 테두리에서 반경을 지웠다.

**시험**
- 새 `crates/hbs_ui/tests/corners/mod.rs`(시험 여섯). 아래 「수용 기준별 근거」 1.
- `crates/hbs_ui/tests/toggle/mod.rs`: `square_switch`를 더했다. 두 상태에서 바탕과 손잡이의 사각형이 그려졌고 모서리가 0인지 본다.
- 새 `crates/hbstudio/tests/ui_corner/mod.rs`(시험 하나). 주 창 전체를 본다.
- 두 시험 목차(`tests/hbs_ui.rs`, `tests/hbstudio.rs`)에 모듈을 더했다.

**문서**
- 새 `docs/adr/0046-square-corners.md`.
- `docs/adr/README.md`
  - 색인에 0046 행을 더했다.
  - 0018 행의 상태 칸에 「상자의 모서리는 0046이 정함」을 붙였다. 규칙의 "대체 관계는 상태 칸에만"을 따랐다(설계 결정 5).
  - 5행, 44행, 71행의 `legacy\` 글을 사실대로 고쳤다. 옛 기록 0001~0015는 태그 `pre-pivot`의 `docs\adr\`에 있고, `legacy\`는 7단계에 지웠다(ACC-7.1). 이름 훑기에는 예외 폴더가 없다. 태그에 열다섯 파일이 있는 것을 `git ls-tree`로 확인했다.
- `docs/spec/ux.md`
  - 9절 「간격과 모양」: "모서리 4px"([출발점])를 지웠다. [요구] 문단(ADR 0046)을 새로 썼다: 상자의 목록, 반경 치수 없음, 키트 한 곳, 예외, 토글, D5에서 모서리만.
  - 2.1절: 표 아래 글머리에 Zed와 다른 점 한 줄을 더했다(설계 결정 6).
  - 3절 「라벨의 아이콘」: 변경 검토의 새 파일 행을 더했다. `낡음`은 `Refresh`와 `warning` 토큰이다. 코드는 `hbs_view_review/src/lib.rs`의 `stale_line`이고, `DERIVED_STYLES.2`의 아이콘과 `Token::Warning`을 쓴다.
  - 8.1절 「새 파일의 제안」의 표기 칸: "낡은 행을 수락하지 않는 것과 본 분석으로만 수락하는 것은 [요구] (꾸러미 AIC-STALE)".
- `docs/design/10-ui.md`: 화면 표 아래에 ADR 0046을 가리키는 한 줄을 더했다.
- `docs/interfaces/hbs_ui.md`
  - 치수 표의 "간격·반경"을 "간격"으로 바꾸고, 반경이 없다는 한 줄을 더했다.
  - 「꾸러미 AIC-TGL: 토글」의 모양 글을 맞췄다: `radius`를 지우고, 각진 바탕과 손잡이, 속이 빈 네모와 찬 네모, 시험 목록.
  - 끝에 「꾸러미 UI-CORNER: 각진 모서리」 절을 새로 썼다: 규칙, 각지게 된 상자, 남긴 것의 표, 시험.
- `docs/manual/README.md`
  - 토글 글 다섯 자리(2977, 2982, 3007, 4289, 5114행): 「속이 빈 고리」, 「속이 찬 동그라미」를 「속이 빈 네모(테두리만)」, 「속이 찬 네모」로 바꿨다.
  - 3599행의 템플릿 수를 고쳤다(「수용 기준별 근거」 4).
  - 678, 680행의 「채운 동그라미」는 저장 안 된 표시라서 그대로 두었다.

## 수용 기준별 근거

**1. 키트의 창 없는 시험이 그린 모서리가 0임을 본다**

`tests/corners/mod.rs`를 새로 썼다. 공통 판정은 `square()`다.
- 부품의 상자마다 그 bounds 위에 사각형(quad)이 그려졌는지 본다. 장치 픽셀 1 안이면 같다고 본다. 그래서 빈 프레임으로는 통과하지 못한다.
- 그 프레임의 모든 `painted_quads()`의 `corner_radii`가 `Corners::default()`인지 본다.
- 예외는 저장 안 된 표시의 모양뿐이고, 둥근 사각형이 몇 개인지 돌려준다. 그 모양은 한 `padding` 너비, `icon` 토큰 채움, 네 모서리가 변의 반인 것이다.

| 시험 | 보는 부품과 상태 |
|---|---|
| `the_controls_labels_input_and_lane_parts_paint_square_boxes` | 단추 셋(글, 아이콘만·고름, 쓸 수 없음), 상태 라벨, 토글 셋(꺼짐, 켜짐, 꺼 둔 켜짐)의 바탕과 손잡이, 입력란, 레인 구간 막대, 길이 칩. 그 뒤 `Tab`을 여섯 번 누르며 포커스 테두리(단추, 토글)마다 다시 본다 |
| `a_hovered_toggle_and_its_tooltip_paint_square_boxes` | 포인터가 위에 있는 토글의 바깥 상자, 1초 뒤의 툴팁 |
| `the_open_combo_box_and_menu_paint_square_popups` | 연 콤보 상자의 목록, 연 메뉴의 목록과 고른 트리거 단추 |
| `the_modal_box_and_its_answers_are_square` | `overlay_layer`의 상자, 답 둘, 포커스 테두리 |
| `the_tab_strip_is_square_but_its_dirty_marks` | 저장 안 된 탭 1의 닫기 표시(포인터 위). 둥근 사각형은 보이는 저장 안 된 표시 둘(탭 1, 다음 쪽 컨트롤)뿐이다. 탭 1의 표시는 frame이 적은 자리에서 둥글다 |
| `the_editor_menu_its_help_and_the_find_bar_buttons_are_square` | 완성 메뉴와 옆 도움말, 찾기 막대의 닫기 단추(포인터 위) |

**2. 토글의 시험**
- `toggle::the_state_is_the_knobs_place_and_fill_and_the_name_stays`
  - AIC-TGL의 관찰(손잡이 자리, `text.accent`의 채움, 선택자, 이름)은 그대로 통과한다.
  - 두 상태 모두에서 `square_switch`가 참이다. 바탕과 손잡이의 bounds에 사각형이 있고, 모두 모서리가 0이다.
- AIC-TGL의 다른 두 시험과 `tree/switches.rs`도 그대로 통과한다(gate의 tests 단계).

**3. 트리의 `.rs`에서 상자를 둥글게 그리는 곳은 판단 1의 예외뿐이다**

확인 방법(커밋 6731a349에서):
- `git grep -n -E '\.rounded|rounded_(sm|md|lg|xl|full|none|t|b|l|r|tl|tr|bl|br)\b|corner_radii\(|Corners *\{|Corners::|border_radius|\.radius\(' -- '*.rs'`
  - 그리는 곳은 `crates/hbs_ui/src/tabs.rs:496`(`dirty_dot`의 `.rounded(px(size / 2.))`) 하나다.
  - 나머지 세 줄은 시험의 판정이다(`corners/mod.rs`, `toggle/mod.rs`, `ui_corner/mod.rs`).
- `git grep -n -E '\bquad\(' -- '*.rs'`: `focus.rs:157`과 `scrollbar.rs:265`의 `paint_quad(quad(...))`이다. 둘 다 반경이 `px(0.)`다. 그 밖의 `paint_quad`는 `fill(...)`이고, gpui의 `fill`은 반경 0이다.
- `git grep -n -E 'paint_image|set_client_corner_radii|WindowDecorations|img\(' -- '*.rs'`: 없음.
- 뷰 크레이트(`hbs_view_*`)와 `hbs_shell`에는 모서리를 그리는 곳이 없었다.
  - 지시가 든 `crates/hbs_view_run/src/person.rs`의 "rounded"는 시간의 "rounded up"이다(73, 312, 316행). 모서리가 아니어서 고칠 것이 없었고, 범위를 넓힐 일도 없었다.
- 기계 검사: 조립의 시험 `hbstudio/tests/ui_corner`가 주 창을 그려 본다. 프로젝트를 열고 저장 안 된 문서를 둔 상태와, 그 위에 명령 팔레트를 연 상태다.
  - 모든 사각형이 각지다.
  - 둥근 것은 저장 안 된 탭의 표시 하나뿐이다.

남긴 둥근 것과 까닭(판단 1):

| 남긴 것 | 자리 | 까닭 |
|---|---|---|
| 탭 띠의 저장 안 된 표시(채운 동그라미) | `hbs_ui/src/tabs.rs`의 `dirty_dot`. 탭과 쪽 넘김 컨트롤 둘이 쓴다 | 뜻이 모양에 든 점 표시다(`ux.md` 2.1.1, 3: "키트가 그리는 채운 동그라미"). 상자가 아니다 |
| 편집기 여백의 중단점·실행 위치 표시 | `hbs_ui/src/debug_display.rs`의 `GutterMark::glyph`(`●`, `◈`, `○`, `…`, `×`, `▶`) | 글자다. 상자를 그리지 않는다(`painted_quads`에 나오지 않는다) |
| 아이콘의 획(Lucide 0.577.0, `square.svg`의 `rx` 같은 것) | `hbs_ui/assets/lucide/*.svg`, `Icon::draw` | 원본 SVG를 고치지 않고 칠한다(`hbs_ui.md` 「아이콘 출처」, `ux.md` 9 「아이콘」) |

판단이 서지 않아 각지게 한 것: 레인의 구간 막대(`lane_track`의 `bar`, 1 DIP 반경이었다)다. 상자 꼴의 막대로 보았다.

**4. 문서**
- 판단 3: ADR 0046(맥락에 소유자의 말 그대로, 결정 1~5, 근거, 결과에 "설명서 그림은 바뀌기 전의 화면", 대체 관계), 색인 행, `ux.md` 9절([요구]), 설계 10장 한 줄, `hbs_ui.md`(치수, 토글, 새 절), 설명서 토글 글 다섯 자리. 자리는 「변경 요약」에 있다.
- 판단 4: `ux.md` 3절 「라벨의 아이콘」의 변경 검토 행, 8.1절 표기 칸.
- 함께 하는 문서 맞춤
  - **ADR 색인의 `legacy\` 글.** 5행에 더해 같은 사실을 적은 44행과 71행도 고쳤다.
  - **설명서의 "템플릿 팩 여덟".** 아홉으로 고쳤다: "드라이버 템플릿 팩은 아홉입니다: 기술 파일 템플릿 여덟과 Python 참조 어댑터(코드 드라이버) `python_relay` 하나". 확인한 것:
    - `templates/` 아래 폴더는 열이다. `welcome`은 팩이 아니라 환영 쪽 예제다. `hbs_workspace/src/example.rs`가 네 파일을 `include_bytes!`로 싣는다.
    - 드라이버 템플릿 팩은 아홉이고, 아홉 `pack.toml` 모두 머리가 `# hbs-template 1 · 템플릿(미검증)`이다.
    - 기술 파일 템플릿 여덟은 셋이 같은 것을 말한다:
      - `fixtures/s4/transport/templates.digests` 판 3(팩 8, 파일 27).
      - `hbs_cli/tests/conformance_data/mod.rs`의 `exact_files_and_pack_digests_cover_the_whole_shipped_collection`. `TEMPLATES: [_; 8]`이고 `packs.len() == 8`이며, 템플릿마다 기술 파일 드라이버인지 본다. 코드 드라이버면 `panic!("template is a code driver")`다.
      - `docs/interfaces/conformance.md`(「기술 파일 템플릿 여덟 팩」).
    - `python_relay`는 코드 드라이버라서 그 다이제스트 묶음에 들지 않는다. 그래도 제품이 싣는 템플릿이다. 근거는 설계 4장("참조 어댑터 한 파일 … 이 파일은 제품이 템플릿으로 싣는다"), ADR 0020, 13장이다. 시험은 `hbs_cli/tests/pack_commands/external.rs`의 `the_two_file_python_template_binds_only_the_approved_interpreter_and_reports_a_failed_vector`다.
    - 설치·자리 코드: `hbs_cli/src/install.rs`의 `Install::beside`가 `hbs.exe` 옆 `templates`의 경로를 지을 뿐이다(`templates()`). 읽는 코드도, 설치 폴더에 템플릿을 복사하는 코드도 저장소에 없다. 그래서 "실린다"는 설계 4장과 저장소의 제품 데이터 자리 `templates/`에서 셌다.

**5. 핵심 gate PASS**

아래 출력이다. 새 시험이 잡는 변이는 아래 표다.
- 「확인」은 그 변이를 소스에 실제로 넣어(`.rounded(px(4.))`, 구간 막대는 `px(line)`, 저장 안 된 표시는 `.rounded`를 지움) 그 시험이 실패한 것을 보고 되돌렸다는 뜻이다.
- 실패 메시지가 그린 사각형의 자리와 크기를 찍어서, 그 사각형이 넣은 자리의 것인지 보았다.
- 원본은 `target\ui-corner-mut\`에 두었다가 되돌렸다.

| 시험 | 잡는 변이 |
|---|---|
| corners `the_controls_labels_input_and_lane_parts_paint_square_boxes` | 둥근 글 단추(확인), 상태 라벨(확인), 레인 구간 막대(확인), 길이 칩(확인), 토글 바깥 상자의 포커스 테두리(확인, `Tab` 단계). 토글의 바탕과 손잡이도 같은 판정에 든다 |
| corners `a_hovered_toggle_and_its_tooltip_paint_square_boxes` | 둥근 툴팁(확인), 포인터 위 토글의 바깥 상자(확인) |
| corners `the_open_combo_box_and_menu_paint_square_popups` | 둥근 콤보 상자 목록(확인), 메뉴 목록(확인), 메뉴의 트리거 단추(`Button`, 확인) |
| corners `the_modal_box_and_its_answers_are_square` | 둥근 모달 상자(확인), 둥근 답(확인) |
| corners `the_tab_strip_is_square_but_its_dirty_marks` | 둥근 닫기 표시(확인). 저장 안 된 표시가 각지게 된 것(확인: 둥근 수 0, 기대 2) |
| corners `the_editor_menu_its_help_and_the_find_bar_buttons_are_square` | 둥근 편집기 메뉴(확인), 옆 도움말(확인), 찾기 막대 단추(확인) |
| toggle `the_state_is_the_knobs_place_and_fill_and_the_name_stays`(고침) | 둥근 손잡이(확인), 둥근 바탕(확인). 그 전의 손잡이 자리·채움 변이는 AIC-TGL대로 |
| hbstudio `ui_corner::every_box_the_main_window_paints_is_square_but_the_dirty_marks` | 주 창에 둥근 상자를 그리는 셸·뷰·조립. 팔레트 밑의 둥근 `overlay_layer` 상자(확인). 저장 안 된 표시가 없어지거나 각지게 된 것(둥근 수 1이 아님) |

## 설계 결정과 이유

1. **"한 곳"은 반경 치수를 없애는 것으로 했다.** 0인 반경 함수를 남기면 부품마다 `.rounded(px(0))`을 부르는 쓸모없는 코드가 된다(AGENTS 10절). 그래서 `UiMetrics::radius`와 모든 `.rounded`를 지웠다. 규칙은 `UiMetrics`의 문서 주석, `hbs_ui.md`의 새 절, `ux.md` 9절에 둔다. 지키는 것은 키트와 조립의 시험이다.
2. **시험은 그린 사각형을 본다(`Window::painted_quads`, gpui `test-support`).**
   - 부품이 상자를 그리는 상태로 몰고(포인터 위, 포커스, 열기, 고르기), 그 상자가 실제로 그려졌는지 먼저 본다. 그래서 그리지 않은 프레임은 통과하지 못한다.
   - 그 다음 프레임 전체의 모서리를 본다. 저장 안 된 표시는 모양(크기, 토큰, 반경)으로 가려낸다. 탭 시험에서는 그 수와 자리도 본다. 예외가 넓어지거나 없어지면 잡힌다.
3. **조립의 시험을 하나 더했다(`hbstudio/tests/ui_corner`).** 수용 기준 3을 grep만이 아니라 그린 것으로도 보이려는 것이다. 이후 뷰가 둥근 상자를 직접 그리면 잡힌다.
   - 한계: 상태 표시줄 항목의 포커스 테두리는 키보드 포커스일 때만 그려진다. 시험에서 그 항목까지 `Tab`으로 가는 길이 확실하지 않아 그 상태는 이 시험이 보지 않는다. 그 자리는 `items.rs`에서 `.rounded` 한 줄을 지운 것이고 grep이 본다.
4. **토글 손잡이의 이름.** 변수 `dot`을 `knob_box`로 바꾸고 주석을 네모로 고쳤다. 모양 외에 바뀐 것은 없다.
5. **ADR 색인 0018의 상태 칸.** 색인 규칙("결정이 바뀌면 … 대체 관계는 이 색인의 상태 칸에만 반영한다")대로 「상자의 모서리는 0046이 정함」을 붙였다. 지시의 "색인에 한 줄을 더한다"보다 한 칸 더 고친 것이다. 받지 않으면 그 칸만 되돌리면 된다.
6. **`ux.md` 2.1절의 한 줄.** `ux.md` 0절은 "Zed와 이 문서가 다르면 … 다른 점은 2절에 적혀 있어야 한다. 적혀 있지 않은 차이는 결함이다"라고 한다. 그래서 9절의 [요구]에 더해 2.1절 표 아래 글머리에 한 줄을 두었다. 지시가 이름 붙이지 않은 자리다.
7. **ADR 0046의 출처 칸.** 조율 폴더의 절대 경로 대신 "꾸러미 UI-CORNER의 지시(`brief.md`)"로 적었다.
8. **템플릿 수의 글.** 설명서는 사용자 글이라 다이제스트 파일 이름을 적지 않았다. 아홉을 기술 파일 여덟과 코드 드라이버 하나로 나누어 적었다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_ui, hbstudio]; crate entries []; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/interfaces/hbs_ui.md, docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 6 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2178 file(s) from 70 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 446 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- gate는 커밋한 트리(6731a349, 작업 트리 깨끗)에서 한 번 돌았다.
- Paths 줄은 `23 changed path(s) authorized`다.
- 전체 로그는 `D:\hbstudio-wt\g1\target\ui-corner-gate1.log`에 있다.

## 계약과 다른 점, 남은 것

- **지운 표면:** `UiMetrics::radius`. 쓰던 곳은 키트 안과 `hbstudio/src/items.rs`뿐이었다. `hbs_ui.md`의 새 절에 적었다.
- **범위 밖이라 고치지 않은 것**(「리드에게 요청」 1~4).
  - `crates/hbs_ui/NOTICE.md`의 창 없는 시험 행에 `corners`가 없다.
  - `docs/spec/zed-reference.md` 301행에 아직 "[출발점]은 4px의 배수, 모서리 4px, 테두리 1px다"가 있다.
  - 설계 0장의 D5 행과 `docs/design/README.md`의 확정된 결정에는 모서리의 예외가 없다.
  - 설명서의 판 줄(3행, 81행)은 아직 main `f2c5b15`다.
- **소유자 확인 필요**(화면을 보지 않았다):
  - 각진 화면 전체의 모양(단추, 메뉴, 모달, 툴팁, 탭 닫기 표시, 상태 라벨, 레인).
  - 토글의 8 DIP 네모 손잡이가 꺼짐(속 빈 네모)과 켜짐(속 찬 네모)에서 잘 구분되는지. 두 테마에서 본다.
  - 저장 안 된 동그라미가 각진 화면 안에서 어색하지 않은지.
- **설명서의 그림**(`docs/manual/images/*.png`)은 바뀌기 전의 화면이라 둥근 모서리가 보인다. ADR 0046의 결과에 적었다.
- **확인하지 못한 것:** 실제 창의 바깥 모서리다. 앱은 창 장식을 그리지 않고 `set_client_corner_radii`도 쓰지 않는다. Windows 11은 보통 최상위 창의 바깥 모서리를 스스로 둥글게 그리는 것으로 알려져 있지만, 이 PC의 창에서 확인하지 않았다. 그 모서리는 앱이 그리는 상자가 아니어서 이 꾸러미는 손대지 않았다(「리드에게 요청」 6).
- `NotInThisStage`는 이 범위에 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. `crates/hbs_ui/NOTICE.md`의 창 없는 시험 행(`tests/{picker,table,tree,modal,tabs,toggle}/mod.rs`)에 `corners`를 더해 달라. `tests/corners/mod.rs`의 머리 주석이 `tests/toggle/mod.rs`와 같은 gpui 시험 무늬(Apache-2.0)를 적고 `../../NOTICE.md`를 가리킨다. 범위 밖이라 고치지 않았다.
2. `docs/spec/zed-reference.md` 301행의 "[출발점]은 4px의 배수, 모서리 4px, 테두리 1px다"를 ADR 0046에 맞춰 달라(예: 모서리는 각지다, `ux.md` 9절). 범위 밖이다.
3. 설계 0장(`00-conclusion-and-decisions.md`)의 D5 행과 `docs/design/README.md`의 확정된 결정에 ADR 0046을 적을지 정해 달라. 지금은 설계 10장에만 한 줄이 있다.
4. 설명서의 판 줄(3행, 81행, main `f2c5b15`)을 병합한 main의 해시로 바꿀지 정해 달라. 토글 글이 이제 병합 뒤의 모양을 적는다.
5. 설계 결정 5(ADR 색인 0018의 상태 칸)와 6(`ux.md` 2.1절의 한 줄)을 받을지 정해 달라. 지시의 글자보다 더 고친 자리다.
6. 실제 창의 바깥 모서리를 소유자에게 물어 달라. Windows 11이 그리는 것으로 보이고 확인하지 못했다. 각지게 하려면 운영체제 창 속성을 바꾸는 새 코드가 필요해 보이고, 지시와 설계에 없어 하지 않았다.
7. 위 「소유자 확인 필요」 셋과 설명서 그림 다시 찍기를 소유자 확인표에 올려 달라.
8. (선택) gate 정책(`tools/`, 보호 경로)에 "키트의 `dirty_dot` 밖에서 `.rounded(`와 반경 있는 `quad(`를 거부"하는 훑기를 둘지 정해 달라. 지금은 키트와 조립의 시험이 그린 것으로만 지킨다.

REPORT UI-CORNER 6731a3492d8604d5982f5409bcc7141774e4b1e1 gate=PASS
