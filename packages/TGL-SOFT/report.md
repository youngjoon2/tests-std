# TGL-SOFT 보고
- rev: 19 | package: TGL-SOFT | status: done
- branch: pkg/TGL-SOFT | commit: e31f57ac57bc379ddc33154184810247f22459ad | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

커밋은 하나다(e31f57ac). 범위 파일만 고쳤다(23개, base ff9eff7e부터). 보호 경로는 `protected` 줄의 넷(새 ADR 0050, 설계 README, 설계 0장, 설계 10장)만 고쳤다.

**키트(`hbs_ui`)**
- `src/toggle.rs`
  - 비공개 상수 둘을 더했다: `TRACK_RADIUS_REM = 0.25`, `KNOB_RADIUS_REM = 0.125`. `pub`도 `pub(crate)`도 아니라서 이 파일 밖에서는 보이지 않는다.
  - `switch`(토글과 트리 행이 같이 쓰는 스위치)가 바탕을 `.rounded(px(metrics.rem_pixels(TRACK_RADIUS_REM)))`로, 손잡이를 `.rounded(px(metrics.rem_pixels(KNOB_RADIUS_REM)))`로 그린다. 상태와 상관없이 같다.
  - 크기, 간격, 테두리, 토큰, 자리, 채움은 그대로다. 토글 한 줄의 바깥 상자는 각진 채다.
  - 모듈 주석과 `switch`의 문서 주석을 새 규칙으로 고쳤다.
- `src/metrics.rs`: `UiMetrics`의 문서 주석. 치수에는 여전히 반경이 없다. 예외는 스위치이고, 그 두 반경은 `toggle.rs` 안의 비공개 값이다.
- `src/tabs.rs`: `dirty_dot` 주석의 "키트가 그리는 둥근 모양은 이것 하나"를 바로잡았다(스위치도 둥글다).
- `NOTICE.md`: 창 없는 시험 행의 `corners` 설명에 스위치 예외를 더했다.
- 견본 창 `examples/gallery/`에는 모서리를 말하는 글이 없어서 고치지 않았다.

**시험**
- `tests/toggle/mod.rs`
  - 판정 `Switch`를 더했다(`pub(crate)`, `corners`와 `tree`도 쓴다). 바탕과 손잡이의 자리는 선택자로 읽는다. 사각형(quad)이 그 자리(변마다 장치 픽셀 1 안)에 놓이고 그 부분의 반경을 가졌는지 본다.
  - `the_state_is_the_knobs_place_and_fill_and_the_name_stays`는 모서리 관찰만 "각짐"에서 "조금 둥긂"으로 바꿨다(`square_switch` → `rounded_switch`).
  - 새 시험 `the_switch_is_slightly_rounded_in_every_state_at_each_ui_font`.
- `tests/tree/switches.rs`: 새 시험 `a_rows_switch_has_the_toggles_rounded_corners`.
- `tests/corners/mod.rs`
  - `square()`가 스위치 목록을 받는다. 둥근 사각형은 저장 안 된 표시, 또는 받은 스위치의 부분(`Switch::has`)이어야 한다. 받은 스위치마다 조금 둥글게 그려졌는지(`Switch::rounded`)도 본다.
  - 토글 셋의 바탕과 손잡이는 `boxes`에서 스위치 목록으로 옮겼다. 다른 시험에는 빈 목록을 준다.
- `tests/hbs_ui.rs`: 모듈 목차 주석.
- `crates/hbstudio/tests/ui_corner/mod.rs`
  - 둥근 사각형을 저장 안 된 표시, 스위치의 바탕, 스위치의 손잡이, 그 밖으로 나눈다(`Rounded`).
  - 주 창 시험의 관찰은 그대로다.
  - 새 시험 `the_settings_window_rounds_only_the_switch_of_its_toggle`. 설정 창의 범주 Agents에서 둥근 사각형은 설정 11 토글의 바탕과 손잡이뿐이다.
- `crates/hbstudio/tests/hbstudio.rs`: 모듈 주석.

**문서**
- 새 `docs/adr/0050-rounded-toggle-switch.md`. 꼴은 0046과 0049를 따랐다.
  - 맥락: 소유자의 말 둘(말 그대로), 보인 안 셋과 권장, 고른 안.
  - 결정: 판단 1~3.
  - 근거.
  - 결과: 코드, 둥근 모서리를 그리는 자리, 시험, 문서, 소유자 확인.
  - 대체하는 기록: ADR 0046의 결정 1, 3, 4 가운데 스위치의 몫. ADR 0049의 「대체하는 기록」과의 관계도 적었다. 0046 파일은 고치지 않았다.
- `docs/spec/ux.md`
  - 9절 「간격과 모양」: 첫 [요구]의 상자 목록에서 "토글의 바탕과 손잡이"를 "토글 한 줄의 바깥 상자"로 바꿨다.
  - 스위치 예외를 둘째 [요구] 문단으로 새로 썼다. 값, rem, 한 자리, 다른 부품은 쓰지 않음, 크기·색·상태는 그대로.
  - 2.1절의 Zed와 다른 점 글머리에 예외 한 문장을 더했다.
- 설계
  - `docs/design/README.md`와 `00-conclusion-and-decisions.md`의 D5 행: 같은 문장을 더했다(예외와 ADR 0050 링크).
  - `docs/design/10-ui.md` 30행: 목록의 "토글"을 "토글 한 줄의 바깥 상자"로 바꾸고, 예외와 값과 링크를 더했다.
- `docs/interfaces/hbs_ui.md`
  - 치수 글(84행): 반경은 치수가 아니라 `toggle.rs`의 비공개 상수다.
  - 「꾸러미 AIC-TGL: 토글」: 바깥 상자는 각지고, 바탕과 손잡이의 반경과 짓는 법을 적었다. 시험 줄도 고쳤다.
  - 「꾸러미 UI-CORNER: 각진 모서리」
    - 머리에 「뒤에 바뀜(꾸러미 TGL-SOFT, ADR 0050)」 줄을 더했다.
    - 규칙과 각지게 된 상자에 스위치 예외를 적었다.
    - 둥근 채 남은 것 표의 저장 안 된 표시 행: "상자가 아닌 둥근 모양은 이것 하나, 둥근 상자는 스위치뿐"으로 바꿨다.
    - 시험 글: 설정 창을 더했다.
  - 새 절 「꾸러미 TGL-SOFT: 조금 둥근 토글 스위치」를 문서 끝에 따로 두었다. 담은 것: 규칙, 각진 채인 것, 한 곳, gpui가 그리는 것과 본 값, 시험, 소유자 확인, 소스. 「둥근 채 남은 것」은 "상자가 아닌 것"의 표라서 상자인 스위치를 거기 넣지 않았다.
  - 절 제목은 바꾸지 않았다.
- `docs/interfaces/hbstudio.md`: 시험 표의 `ui_corner` 행(513행). 「창의 바깥 모서리」 첫 문장(1209행)에 예외 한 마디를 더했다.
- `docs/spec/functional-spec.md` FS-UI-10: 머리 문장, 규칙과 한계(예외, 값, 한 자리), 검증(시험 둘, 실물은 소유자 확인).
- 코드 지도
  - `docs/architecture/code-map/app.md`: 422행 `metrics.rs`, 425행 `toggle.rs`, 482행 주의, 497행 시험 목록. git grep으로 더 찾은 1504행 `ui_corner`의 설명도 고쳤다.
  - `docs/architecture/code-map/README.md`: 237행. 더 찾은 283행(치수 글)과 284행(지킬 규칙에 ADR 0050)도 고쳤다.
- `docs/manual/README.md`: 토글 모양을 말하는 네 글(2979, 3009, 4291, 5116행)에 "스위치의 바탕과 손잡이는 모서리가 조금 둥급니다."를 더했다.
  - 2984행은 같은 절(무장)의 2979행 글이 덮어서 그대로 두었다.
  - 680, 682행의 동그라미는 저장 안 된 표시라서 그대로다.
- `docs/README.md`, `docs/README.ko.md` 61행: 0046을 0050으로 고쳤다.

## 수용 기준별 근거

**1. 네 상태의 반경을 UI 글자 크기 둘 이상에서 본다**
- `toggle::the_switch_is_slightly_rounded_in_every_state_at_each_ui_font`가 네 상태 × UI 글자 셋을 돈다.
  - 상태: 꺼짐, 켜짐, 쓸 수 없음·꺼짐, 쓸 수 없음·켜짐.
  - UI 글자: 12, 16, 24.
- 각 경우에 바탕 위의 사각형은 모두 네 모서리가 `0.25 × UI 글자 × 배율`이고, 손잡이 위의 사각형은 모두 `0.125 × UI 글자 × 배율`이다. 사각형이 하나라도 그 자리에 있어야 한다.
- 기대값은 시험의 손으로 쓴 상수 `0.25`, `0.125`이고, 키트의 상수를 읽지 않는다.
- 값이 2의 거듭제곱 분수라 f32에서 정확하다. 그래서 반경은 같음(`==`)으로 견준다.

**2. 상태는 손잡이의 자리와 채움으로 갈리고, AIC-TGL과 UI-CORNER의 시험이 같은 관찰로 통과한다**
- `the_state_is_the_knobs_place_and_fill_and_the_name_stays`의 `drawn`(자리, 채움, 선택자, 이름)은 그대로다. 바뀐 것은 모서리 판정 하나다(각짐 → 조금 둥긂).
- 새 시험도 각 경우에 `drawn`으로 자리와 채움을 본다: 켜짐은 뒤끝에서 채움, 꺼짐은 앞끝에서 테두리만, 쓸 수 없음은 `text.disabled`.
- AIC-TGL의 나머지 둘, `tree/switches.rs`의 원래 둘, UI-CORNER의 모서리 시험 여섯, 견본 창의 토글 시험 둘은 고치지 않고 통과한다(gate의 tests 단계).

**3. 트리 행의 스위치도 같은 반경(시험)**
- `tree::switches::a_rows_switch_has_the_toggles_rounded_corners`: 켜진 행(`tree-toggle-knob-0`)과 꺼진 행(`tree-toggle-knob-1`)의 스위치를 UI 글자 16과 12에서 `Switch::rounded`로 본다.

**4. 그 밖의 상자는 각지다. 예외는 스위치인지로 가려낸다**
- 키트의 `corners::square()`: 둥근 사각형이 받을 자격은 둘뿐이다.
  - 저장 안 된 표시의 모양(한 `padding`, `icon` 토큰, 변의 반).
  - `Switch::has`: 선택자로 읽은 그 프레임의 스위치의 바탕이나 손잡이 자리에 놓이고, 그 부분의 반경을 네 모서리에 가진 사각형.
- 반경이 작다는 것만으로는 통과하지 않는다. 확인: 단추에 손잡이와 같은 0.125 rem을 준 변이가 실패한다(아래 표 M6).
- 토글 한 줄의 포인터 상자와 포커스 상자는 각지다.
  - 포커스 상자: `the_controls_...`의 Tab 단계.
  - 포인터 상자: `a_hovered_toggle_...`.
  - 확인: 바깥 상자를 둥글게 한 변이 두 시험에서 실패한다(M4).
- 조립의 `ui_corner`
  - 주 창: 둥근 것은 저장 안 된 표시 하나다(그대로).
  - 설정 창: 둥근 사각형은 설정 11의 바탕(`toggle:off:Proceed with AI operations without approval`)과 손잡이(`settings-toggle-9-knob`) 위에 그 반경으로 놓인 것뿐이다. 그 밖은 없고, 저장 안 된 표시도 0이다.

**5. 반경이 한 자리에서 정해진다. 트리의 `.rs`에서 둥근 모서리를 그리는 자리**

확인 방법(커밋 e31f57ac):
- `git grep -n -E '\.rounded|rounded_(sm|md|lg|xl|full|none|t|b|l|r|tl|tr|bl|br)\b|corner_radii\(|Corners *\{|Corners::|border_radius|\.radius\(' -- '*.rs'`
  - 그리는 곳은 셋이다.
    - `crates/hbs_ui/src/toggle.rs:121`: 손잡이, `KNOB_RADIUS_REM`.
    - `crates/hbs_ui/src/toggle.rs:136`: 바탕, `TRACK_RADIUS_REM`.
    - `crates/hbs_ui/src/tabs.rs:497`: `dirty_dot`.
  - 나머지는 그리는 곳이 아니다.
    - 시험의 판정: `Switch::rounded` 메서드 이름, `Corners::default()` 비교.
    - `crates/hbstudio/src/app_window.rs`의 `enum Corners`(창 속성의 결과).
- `git grep -n -E '\bquad\(' -- '*.rs'`: `focus.rs:157`, `scrollbar.rs:265` 둘이고, 둘 다 반경이 `px(0.)`다.
- `git grep -n -E 'paint_image|set_client_corner_radii|WindowDecorations|img\(' -- '*.rs'`: 없음.
- `git grep -n RADIUS_REM -- '*.rs'`: 제품 코드에서는 `toggle.rs` 안에서만 정의되고 쓰인다. 시험 둘(`tests/toggle/mod.rs`, `hbstudio/tests/ui_corner/mod.rs`)은 같은 이름의 값을 손으로 따로 적었다.
- 뷰 크레이트, `hbs_shell`, 조립에는 둥근 모서리를 그리는 곳이 없다. 토글을 쓰는 뷰(`hbs_view_settings`, `hbs_view_bench`)는 키트의 `Toggle`과 트리만 부른다.

**6. ADR 0050과 판단 5의 문서**
- ADR 0050: 판단 4대로 썼다(「변경 요약」).
- 판단 5의 자리는 모두 고쳤다(「변경 요약」). git grep으로 더 찾아 고친 자리:
  - `docs/interfaces/hbstudio.md` 1209행.
  - `docs/architecture/code-map/app.md` 1504행.
  - `docs/architecture/code-map/README.md` 283행, 284행.
  - `crates/hbs_ui/src/tabs.rs` 주석.
  - `crates/hbstudio/tests/hbstudio.rs` 주석.
- 범위 밖에서 찾은 자리는 「리드에게 요청」 2, 3이다.
- 절 제목은 바꾸지 않았다. 새 절 「꾸러미 TGL-SOFT: 조금 둥근 토글 스위치」로 가는 링크(app.md 482행의 `#꾸러미-tgl-soft-조금-둥근-토글-스위치`)는 gate의 links 단계가 봤다: "2597 relative link(s) checked, 1676 with an anchor".

**7. 핵심 gate PASS, 시험마다 잡을 변이**

아래 출력이다. 변이는 소스에 실제로 넣고, 그 시험이 실패하는 것을 본 뒤 되돌렸다.
- 원본은 `target\tgl-soft-mut\`에 두고 스크립트(`mutate.ps1`)로 넣고 되돌렸다.
- 되돌린 뒤 두 파일의 해시가 원본과 같음을 확인했다.

| 변이 | 넣은 것 | 실패한 시험 |
|---|---|---|
| M1 바탕이 각짐 | `toggle.rs`에서 바탕의 `.rounded` 줄을 지움 | toggle `the_state_...`, toggle `the_switch_is_slightly_rounded_...`, tree `a_rows_switch_...`, corners `the_controls_...`, corners `a_hovered_toggle_...`, 조립 `the_settings_window_...`("0 and 4 quads") |
| M2 손잡이가 동그라미(알약의 손잡이) | `KNOB_RADIUS_REM = 0.25` | toggle 둘, tree `a_rows_switch_...`, corners 둘, 조립 `the_settings_window_...` |
| M3 바탕의 반경이 고정 4 px(rem을 따르지 않음) | `.rounded(px(4.))` | toggle `the_switch_is_slightly_rounded_...`(UI 12), tree `a_rows_switch_...`(UI 12). UI 16만 보는 시험은 통과(기대대로) |
| M4 토글 한 줄의 바깥 상자가 둥긂 | 바깥 상자에 `.rounded(0.25 rem)` | corners `the_controls_...`(Tab의 포커스 테두리 204×64), corners `a_hovered_toggle_...`(포인터 바탕) |
| M5 쓸 수 없는 토글의 손잡이만 각짐 | `.rounded(px(if inert { 0.0 } else { … }))` | toggle `the_switch_is_slightly_rounded_...`(UI 12, disabled), corners `the_controls_...`, corners `a_hovered_toggle_...`(꺼 둔 토글) |
| M6 단추를 손잡이와 같은 작은 반경으로 | `button.rs`의 `Button`에 `.rounded(0.125 rem)` | corners `the_controls_...`, `a_hovered_toggle_...`, `the_open_combo_box_and_menu_...`, 조립 `every_box_the_main_window_...`, 조립 `the_settings_window_...`. 반경이 작다는 것만으로는 통과하지 않는다 |

시험마다 잡는 변이:

| 시험 | 잡는 변이 |
|---|---|
| toggle `the_switch_is_slightly_rounded_in_every_state_at_each_ui_font`(새) | M1, M2, M3, M5. 상태 하나만 각지거나, 반경이 고정 px이거나, 둥글게 하면서 손잡이 자리·채움이 바뀌는 것 |
| toggle `the_state_is_the_knobs_place_and_fill_and_the_name_stays`(고침) | M1, M2. 그 전의 자리·채움·선택자 변이는 AIC-TGL대로 |
| tree `a_rows_switch_has_the_toggles_rounded_corners`(새) | M1, M2, M3. 트리가 키트의 반경과 다른 스위치를 그리는 것 |
| corners `the_controls_labels_input_and_lane_parts_paint_square_boxes`(고침) | M1, M2, M4, M5, M6. 스위치가 아닌 상자의 둥긂(작은 반경 포함), 토글 포커스 상자의 둥긂 |
| corners `a_hovered_toggle_and_its_tooltip_paint_square_boxes`(고침) | M1, M2, M4, M5, M6. 토글 포인터 상자의 둥긂 |
| corners의 나머지 넷(`&[]`만 더함) | M6(콤보·메뉴 시험). 그 전의 변이는 UI-CORNER대로 |
| 조립 `the_settings_window_rounds_only_the_switch_of_its_toggle`(새) | M1, M2, M6. 설정 창의 둥근 상자, 설정 11 스위치의 각짐이나 다른 반경 |
| 조립 `every_box_the_main_window_paints_is_square_but_the_dirty_marks`(분류만 고침) | M6. 그 전의 변이는 UI-CORNER대로 |

## 설계 결정과 이유

1. **반경은 `toggle.rs`의 비공개 상수로 두었다.** `UiMetrics`에 공개 치수로 두면 다른 부품이 그 값을 가져다 둥글게 그릴 수 있다(판단 3). 그래서 상수를 `switch`를 그리는 파일 안에 두고, 거기서 `metrics.rem_pixels`로 DIP로 바꾼다.
   - rem 대신 gpui의 `rems()`를 쓰지 않았다. 그 값은 창의 rem 크기를 따르고, 키트의 rem은 `UiMetrics`의 UI 글자다. 둘은 셸 밖의 창(키트 시험 창, 설정 창)에서 다를 수 있다.
2. **시험의 판정은 한 곳(`tests/toggle/mod.rs`의 `Switch`)에 두고 `corners`와 `tree`가 쓴다.**
   - 같은 판정을 세 벌 두지 않으려는 것이다.
   - 조립의 시험은 다른 시험 크레이트라서 작은 판정을 따로 손으로 적었다. 값도 손으로 다시 적었다.
3. **"스위치인지"는 선택자로 읽은 자리와 반경 둘로 가린다.**
   - 자리: 변마다 장치 픽셀 1 안. paint가 장치 픽셀에 맞추기 때문이다.
   - 반경: 그 부분의 값과 정확히 같아야 한다.
   - 하나만 맞으면 예외가 아니다(M4, M6).
4. **조립의 시험에 설정 창을 더했다.**
   - 주 창에는 토글이 그려지지 않는다. 그래서 주 창만으로는 예외의 길이 조립에서 한 번도 돌지 않는다.
   - 설정 창의 설정 11은 마지막 항목이다. 시험 플랫폼의 처음 창(1536×1080 DIP)에서는 보이는 곳 밖(y=1188)이라 paint가 그 사각형을 빼고, 처음 실행에서 "0 and 0 quads"로 실패했다.
   - 그래서 창을 1536×1600으로 키워 스크롤 없이 보이게 했다.
   - 손잡이의 선택자 `settings-toggle-9-knob`은 `hbs_view_settings`의 토글 id `("settings-toggle", index)`(`view.rs`)와 `SETTINGS_ITEMS`의 자리 9로 지은 것이다. 계약 문서에 적힌 선택자는 아니다(「리드에게 요청」 4).
5. **gpui가 테두리 있는 둥근 사각형을 그리는 방식(추측 금지의 둘째 줄)**
   - 고정한 gpui(`e8bc16a`, Apache-2.0)의 소스에서 읽은 것:
     - `Style::paint`는 반경을 상자의 짧은 변의 반으로 깎을 뿐이고(`clamp_radii_for_quad_size`) 테두리 폭과 견주지 않는다.
     - `Window::paint_quad`는 반경에 배율만 곱한다.
     - 테두리만인 사각형은 띠 넷으로 나누고, 띠마다 같은 자리와 반경을 싣는다.
   - 시험이 본 값(배율 2, UI 16, 설정 창, 탐침으로 찍은 뒤 지움):
     - 바탕: 64×32 장치 픽셀, 모서리 8. 사각형 다섯(채움 하나와 테두리 띠 넷).
     - 꺼진 손잡이: 16×16, 모서리 4. 사각형 넷(테두리 띠 넷).
   - 관찰은 흔들리지 않았고 값을 바꿔 맞추지 않았다.
   - M2(손잡이 반경 0.25 rem)에서는 테두리만인 손잡이가 띠로 나뉘지 않고 사각형 하나였다. 안쪽이 비지 않기 때문이다.
6. **새 절을 따로 두었다.** 「둥근 채 남은 것」은 ADR 0046 결정 2의 "상자가 아닌 것"의 표다. 스위치는 상자라서 그 표에 넣지 않았다. UI-CORNER 절에는 「뒤에 바뀜」 줄과 예외 한 마디만 더하고, 예외의 내용은 새 절 「꾸러미 TGL-SOFT: 조금 둥근 토글 스위치」에 모았다.
7. **ADR 0050의 출처 칸**은 0046처럼 "꾸러미 TGL-SOFT의 지시(`brief.md`)"로 적었다. 조율 폴더의 경로는 적지 않았다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_ui, hbstudio]; crate entries [hbstudio, hbs_view_settings, hbs_view_bench]; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/interfaces/hbs_ui.md, docs/spec/ux.md), hbstudio (docs/interfaces/hbstudio.md, docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 14 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2228 file(s) from 71 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 468 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

- gate는 커밋한 트리(e31f57ac, 작업 트리 깨끗)에서 한 번 돌았다.
- Paths 줄: `23 changed path(s) authorized`.
- Links 줄: `58 of 141 Markdown file(s) … 2597 relative link(s) checked, 1676 with an anchor`.
- 전체 로그는 `D:\hbstudio-wt\g1\target\tgl-soft-gate1.log`에 있다.

## 계약과 다른 점, 남은 것

- 키트의 공개 표면(`Toggle`, `toggle_selector`, 트리의 스위치 선택자)은 바꾸지 않았다. 지운 표면도 더한 표면도 없다.
- `hbs_view_settings`, `hbs_view_bench`의 코드는 고치지 않았다. 두 크레이트의 시험은 `crate` 줄로 함께 돌았다.
- 조립 시험의 `is_dirty_mark`는 UI-CORNER 때처럼 모양만 본다(색은 보지 않는다).
  - 그래서 M2의 동그란 손잡이(8×8, 반경 4)는 그 모양과 같아 "저장 안 된 표시"로 분류되었다.
  - 설정 창 시험은 저장 안 된 표시가 0이어야 해서 그 변이를 잡았다.
  - 저장 안 된 탭과 토글이 함께 그려지는 창이라면 이 분류만으로는 가려지지 않는다. 키트의 `corners`는 색(`icon` 토큰)까지 본다.
- **소유자 확인 필요**(화면을 보지 않았다):
  - 조금 둥근 스위치(UI 16에서 바탕 4 px, 손잡이 2 px)의 꺼짐(속 빈 손잡이)과 켜짐(속 찬 손잡이)이 One Dark와 One Light에서 잘 구분되는지.
  - 각진 화면 안에서 어색하지 않은지. 설정 창의 설정 11, 무장 대화상자의 장비별 승인 행, 무인 실행 허가의 토글에서 본다.
- 설명서의 그림(`docs/manual/images/`)은 범위 밖이라 그대로다.
- `NotInThisStage`는 이 범위에 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. `docs/adr/README.md`에 0050 색인 행을 더해 달라(지시대로 고치지 않았다). 0046 행의 상태 칸에 "토글의 스위치는 0050이 정함"을 붙일지도 정해 달라. 색인 규칙은 "대체 관계는 상태 칸에만"이다.
2. `docs/spec/zed-reference.md` 301행은 범위 밖이라 고치지 않았다: "모서리는 [요구]다: 상자의 모서리는 각지고 반경 치수가 없다(…ADR 0046)". 스위치 예외(ADR 0050)를 더할지 정해 달라.
3. `docs/process/handover.md`(범위 밖)의 3.1절 소유자 확인 목록 92행 "각진 모서리와 토글 손잡이의 구분(J15)"은 이제 조금 둥근 스위치의 구분이다. 위 「소유자 확인 필요」와 함께 목록을 맞춰 달라.
4. 조립의 `ui_corner` 설정 창 시험이 쓰는 손잡이 선택자 `settings-toggle-9-knob`은 `hbs_view_settings`의 토글 id에서 지은 것이고, 계약 문서에 없다. `hbs_view_settings.md`에 그 id(또는 선택자)를 적을지 정해 달라. 범위 밖이다. 지금은 id가 바뀌면 그 시험이 "was not painted"로 실패한다.
5. (선택) 조립 시험의 `is_dirty_mark`에 색 조건을 더할지 정해 달라(「계약과 다른 점」의 셋째 항목). 이 꾸러미의 시험 범위 안이지만, UI-CORNER가 정한 판정이라 바꾸지 않았다.

REPORT TGL-SOFT e31f57ac57bc379ddc33154184810247f22459ad gate=PASS
