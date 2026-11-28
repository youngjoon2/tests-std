# AIC-TGL 보고
- rev: 18 | package: AIC-TGL | status: done
- branch: pkg/AIC-TGL | commit: a44b3fd05df76d8e1cb98297ef3f146572d1d4a4 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

커밋은 셋이다:
- 7ccd5e94: 본문.
- ebb9d0d5: clippy 지적. 타입 별칭 `Choice`를 두고, 시험의 닫힘을 함수로 바꿨다.
- a44b3fd0: 설정 11 줄의 영어를 `lang.label`의 글자로 두었다. 조립의 한 언어 검사가 영어 짝을 글자로 읽기 때문이다.

**키트(`hbs_ui`)**
- 새 부품 `Toggle`(`src/toggle.rs`, `RenderOnce`)과 `toggle_selector(on, label)`.
  - 표면: `Toggle::new(id, label, on, focus, appearance)`, `.disabled(bool)`, `.on_toggle(Fn(bool, &mut Window, &mut App))`.
  - 상태는 주인의 것이다. 토글은 받은 `on`을 그린다. 누르기·`Enter`·`Space`에 다른 상태 `!on`을 인자로 콜백을 부른다.
  - 모양: 스위치와 그 오른쪽의 이름.
    - 꺼짐: 손잡이가 바탕의 앞끝에 있고 속이 빈 고리다.
    - 켜짐: 손잡이가 뒤끝에 있고 속이 찬 동그라미다.
    - 상태를 색만이 아니라 자리와 채움으로 말한다.
  - 꺼진 토글은 꺼진 토큰으로 그린다. Tab 차례에 남지만 아무도 부르지 않는다.
- 트리: `TreeSource`에 기본 구현이 있는 함수 `fn toggle(&self, _index: usize) -> Option<bool> { None }`를 더했다.
  - `Some(on)`이면 그 행의 이름 뒤에 같은 스위치를 그린다.
  - 스위치를 누르면 그 행의 `Activated`다. 고르지 않고, 트리에 포커스를 준다.
  - 걸린 행에는 스위치가 없다.
- 지금 부품의 서명과 동작은 바꾸지 않았다.

**설정 창(`hbs_view_settings`)**
- 설정 11의 컨트롤이 키트의 `Toggle`이다. 이름은 항목의 이름이다. 누르면 하는 일(`toggle`), 꺼질 때와 그 이유 줄, Tab 자리는 그대로다.
- 값을 모르면(`Hidden`) 지금처럼 이름만 든 꺼진 `Button`을 그린다.
- `FieldFrame::Toggle`의 `text`는 표시 문자 없는 항목의 이름이다.
- 켜진 동안의 줄:
  - 한국어: `AI 조작 · 승인 없이 진행(설정 11)`. 전에는 `승인 없이 진행`이었다.
  - 영어: `AI operations · Proceeding without approval (setting 11)`. 전에는 `Proceeded without approval`이었다.
  - 아이콘은 그대로 `Warning`이다.
- 쓰지 않게 된 `toggle_text_in`, `SETTINGS_TOGGLE_ON`, `SETTINGS_TOGGLE_OFF`를 지웠다. 조립은 이것들을 쓰지 않는다.

**벤치 뷰(`hbs_view_bench`)**
- 장비별 승인:
  - 고를 수 있는 예외 행(`needed == Some(true)`이고 결정이 있는 동안)이 트리 행의 토글이다.
  - 세부의 글은 `승인` / `승인 안 함`(`Approved` / `Not approved`)이다.
  - 활성화하면 지금처럼 그 예외 하나가 뒤집힌다.
- 워치독 예외:
  - `Toggle::new("permit-no-watchdog", "워치독 없는 무인 실행 허용", …)`이다.
  - 같은 포커스 handle을 쓰고, 누르면 지금처럼 뒤집는다.

**문서**
- `hbs_ui.md`:
  - 표면 표와 키보드 표에 토글 행을 더했다.
  - 46.18에 `TreeSource::toggle`과 「AIC-TGL · 행의 토글」을 더했다.
  - 끝에 「꾸러미 AIC-TGL: 토글」 절을 새로 썼다. 모양은 [출발점]으로 적었다.
- `hbs_view_settings.md`: 49.2, 49.4, 49.5, 「설정 11」.
- `hbs_view_bench.md`: 「AIC-TGL · 장비별 승인과 워치독 예외는 키트의 토글이다」.
- `ux.md`:
  - 3절: 둘째 표 행의 "쓰는 곳"에 설정 창을 더했고, 547행 설정 창의 아이콘 행을 고쳤다.
  - 11절: 키트의 토글과 두 언어의 낱말을 적었다.

## 수용 기준별 근거

1. **키트의 토글**
   - `hbs_ui` `tests/toggle/mod.rs`:
     - `the_state_is_the_knobs_place_and_fill_and_the_name_stays`: 그린 손잡이 자리(앞·뒤 절반), 채움(`text.accent` quad), 선택자, 두 상태의 `text:{이름}`.
     - `focus_and_the_keys_and_a_press_ask_for_the_other_state`: Tab이 닿는다. `Space`·`Enter`·누르기가 차례로 `[true, false, true]`를 청한다. `ctrl-space`, `alt-enter`는 흘려보낸다.
     - `a_disabled_toggle_keeps_its_place_and_state_and_asks_nothing`: Tab 자리를 지킨다. 누르기·키가 아무것도 청하지 않는다. 켜짐 모양을 지킨다. 바탕은 `element.disabled`, 테두리는 `border.disabled`다.
   - `tests/tree/switches.rs`:
     - 행 스위치의 상태, `None` 행과 걸린 행의 스위치 없음, 이름 → 스위치 → 세부의 자리.
     - 스위치 누르기가 `Activated` 하나이고 선택은 그대로다. 고른 잎의 `Enter`가 `Activated`다.
2. **설정 11의 쓰기**
   - 지금 시험이 같은 관찰로 통과한다: `the_toggle_writes_only_its_key_and_reset_removes_it`, `writes::every_write_case_…`(사례 다섯), `files`, `search`, `unusable`.
   - 같은 시험에 스위치를 실제로 누르는 차례를 더했다. 꺼짐 → `true`, 켜짐 → `false`이고 파일 바이트가 키보드로 쓴 것과 같다.
3. **켜진 동안의 줄**
   - `approval::setting_11_is_the_last_agent_item_with_its_state_and_lines`: 줄과 `Icon::Warning`, 그린 `status:triangle-alert.svg:AI 조작 · 승인 없이 진행(설정 11)`, 그린 토글의 상태.
   - `setting_11_speaks_the_language_of_the_window`: 영어 줄과 그 상태 라벨, `toggle:on:Proceed with AI operations without approval`.
   - `surface::text::the_words_of_setting_11_are_those_of_ux_3_and_11`: `ux.md` 3 둘째 표의 그 행 두 칸이 상수와 영어 사본과 같다. 그 행이 설정 창을 든다. `ux.md` 11에 두 언어 낱말이 있다.
   - `hbs_schema`의 시험이 같은 행을 `StatusWord::AiOperationsProceedingWithoutApproval`와 견준다.
4. **벤치 뷰의 두 표시**
   - 새 시험 `approval::tests::the_device_approvals_and_the_watchdog_exception_are_the_kits_toggles`:
     - 세부의 글과 그린 스위치의 상태를 본다.
     - 스위치를 누르면 그 예외만 뒤집힌다. 다시 누르면 풀리고, 아무 요청도 보내지 않는다.
     - 워치독 토글은 누를 때마다 뒤집히고 그 상태로 그려진다.
   - 지금 시험이 그대로 통과한다: `keyboard_reaches_device_exception_then_expiry_and_both_form_actions`(Tab 차례, 키로 승인, `space`로 워치독, `without_watchdog: Some(true)`), `independent_device_choices…`, `permit_requires_an_expiry…`, `ctrl_c_copies…`, `live`.
5. **핵심 gate PASS**(아래 출력). 새 시험이 잡는 변이는 아래 표다. "확인"은 변이를 실제로 넣어 그 시험이 실패한 것을 보고 되돌렸다는 뜻이다.

| 시험 | 잡는 변이 |
|---|---|
| ui `toggle::the_state_is_the_knobs_place_and_fill_and_the_name_stays` | 손잡이 자리가 상태를 따르지 않음(M1, 확인), 채움이 상태와 어긋남, 선택자의 상태 |
| ui `toggle::focus_and_the_keys_and_a_press_ask_for_the_other_state` | 키가 보이는 상태를 청함(M2, 확인), 수식 키 소비, Tab 미도달 |
| ui `toggle::a_disabled_toggle_keeps_its_place_and_state_and_asks_nothing` | 꺼진 토글의 누르기가 주인을 부름(M3, 확인), 켜진 테두리, Tab 자리 잃음 |
| ui `tree::switches::a_row_draws_the_switch_of_the_state_its_source_answers` | 행 손잡이 자리가 상태를 따르지 않음(M1, 확인), `None` 행이나 걸린 행에 스위치 |
| ui `tree::switches::a_press_on_the_switch_and_enter_activate_the_row` | 스위치 누르기가 `Activated`를 내지 않음(M4, 확인), 다른 행을 고름 |
| vs `approval::setting_11_is_the_last_agent_item…`(고침) | 그린 토글이 값과 다른 상태(M6, 확인), 줄의 낱말이나 아이콘 |
| vs `approval::setting_11_speaks_the_language_of_the_window`(고침) | 영어 줄이 카드 축의 `Proceeded without approval`(M5, 확인) |
| vs `approval::the_toggle_writes_only_its_key…`(더함) | 스위치 누르기가 뷰에 닿지 않거나 다른 값을 씀(M6에서도 실패) |
| vs `approval::the_toggle_is_off_while_the_file_cannot_be_used`(더함) | 값을 모를 때 토글을 꺼짐으로 그림(넣어 보지 않음) |
| vs `surface::text::the_words_of_setting_11_are_those_of_ux_3_and_11`(다시 씀) | 상수나 영어가 `ux.md` 3의 행과 다름(문서를 고치기 전에 실패한 것을 봄) |
| vs `settings::document::the_table_of_fixed_strings_is_the_constants`(고침) | 49.4 표와 상수의 어긋남(문서를 고치기 전에 실패한 것을 봄) |
| vb `approval::tests::the_device_approvals_and_the_watchdog_exception_are_the_kits_toggles` | 행 토글의 상태가 뒤집힘(M7, 확인), 워치독 토글이 늘 꺼짐으로 그려짐(M8, 확인) |

ui는 `hbs_ui`, vs는 `hbs_view_settings`, vb는 `hbs_view_bench`다.

## 설계 결정과 이유

1. **`RenderOnce`이고 상태는 주인의 것이다.** `Button`과 같은 꼴이다. 설정 창은 지금처럼 스냅샷에서 다른 상태를 쓰고, 워치독 예외는 지금처럼 뒤집는다. 그래서 누르면 하는 일이 그대로다.
2. **모양 [출발점]**
   - 바탕은 2rem × 1rem이고, 손잡이는 `icon_size - 2·space`(반 rem)다.
   - 모서리는 `radius`(0.25rem)다. 손잡이 지름이 그 두 배라 동그라미가 된다. `ux.md` 9의 "모서리 4px"를 지킨다.
   - 치수는 `UiMetrics`에서만 짓는다.
   - 토큰은 `ux.md` 9의 대응을 쓴다: 선택된 체크는 `border.selected`·`text.accent`, 컨트롤은 `element.*`.
   - 새 테마 값과 애니메이션은 없다.
3. **꺼진 토글은 `disabled`만 있다.** 지시가 "누를 수 없고 이유는 곁의 줄"이라 `Button::unavailable` 같은 갈래는 두지 않았다.
4. **트리 행의 토글은 `TreeSource`의 기본 구현 함수다.**
   - 승인 행을 트리 밖으로 옮기면 Tab 차례가 바뀐다.
   - 기본이 `None`이라 다른 원천 열넷과 그 그림·키·사건은 그대로다.
   - `TreeRowFrame`과 `TreeEvent`는 바꾸지 않았다. 스위치 누르기는 `Activated`이고, 그린 것은 선택자로 읽는다.
5. **값을 모르면 토글을 그리지 않는다.** 두 상태 가운데 하나로 그리면 모르는 값을 짐작하는 것이 된다(49.5, FB-5).
6. **줄의 낱말**
   - `hbs_view_settings`는 `hbs_schema`에 의존하지 않고, `Cargo.toml`은 범위 밖이다.
   - 그래서 한국어는 상수, 영어는 `lang.label`의 글자다. 조립의 한 언어 검사가 영어 짝을 글자로 요구하므로 영어 상수는 두지 않았다.
   - `ux.md` 3을 거쳐 `StatusWord`와 이어진다.
7. **지운 표면.** `toggle_text_in`과 `SETTINGS_TOGGLE_*`는 쓰는 곳이 없다(AGENTS 10절).
8. **출처.** `src/toggle.rs`는 직접 썼다. gpui 원시 기능(Apache-2.0)의 쓰임이 `button.rs`와 같아 소스 머리에 같은 출처 줄을 적었다. GPL Zed 크레이트는 열지 않았다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_ui, hbs_view_bench, hbs_view_settings]; crate entries [hbstudio]; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/interfaces/hbs_view_settings.md, docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/interfaces/hbs_ui.md, docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 4 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2214 file(s) from 71 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 468 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋한 트리(a44b3fd0, 작업 트리 깨끗)에서 돌았다. 앞의 두 번은 clippy와 조립의 한 언어 검사에서 실패했고, 위 두 커밋으로 고쳤다. 전체 로그는 `D:\hbstudio-wt\g1\target\aic-tgl-gate3.log`에 있다.

## 계약과 다른 점, 남은 것

- **`TreeSource`에 기본 구현이 있는 함수 하나를 더했다.** 판단 3의 "더하기"로 읽었다(요청 3).
- **범위 밖이라 하지 않은 것:**
  - `crates/hbs_ui/NOTICE.md`에 `src/toggle.rs` 줄이 없다.
  - 견본 창(`examples/gallery`)에 토글 쪽이 없다.
  - 조립의 시험이 줄을 `StatusWord`와 직접 견주지는 않는다.
- **소유자 확인 필요:**
  - 스위치의 크기와 비율, 두 테마의 색. 꺼짐 바탕 `element.background`가 `panel.background`와 거의 같아 테두리만 보일 수 있다.
  - 꺼진 토글과, 값을 모를 때 이름만 든 단추.
  - 근거 트리 행에서 스위치의 자리.
  - 긴 줄 `AI 조작 · 승인 없이 진행(설정 11)`이 좁은 창에서 잘리는 모양.
- `NotInThisStage`는 이 범위에 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **설명서(`docs/manual/README.md`, 판단 4로 고치지 않음)를 뒤의 문서 꾸러미가 옮겨 달라.**
   - 2977·2982행: 「☐ 승인 안 함」/「☑ 승인」을 행의 토글과 세부 「승인 안 함」/「승인」으로. 토글을 한 번 눌러도 바뀐다.
   - 3007행: **[☐ 워치독 없는 무인 실행 허용]**을 토글 **[워치독 없는 무인 실행 허용]**으로.
   - 4289·5104행:
     - 설정 11 토글의 이름은 「AI 조작을 승인 없이 진행」이다.
     - 손잡이가 오른쪽에 차 있으면 켜짐, 왼쪽에 빈 고리면 꺼짐이다.
     - 값을 모르면 스위치 없이 이름만 든 꺼진 단추다.
   - 4291·5124행: 항목 아래 줄은 「AI 조작 · 승인 없이 진행(설정 11)」(경고 아이콘)이다.
   - 대조표 6536·6537·6549·6747·6748행: 표시 문자를 빼고, 설정 11 토글의 글은 이름 하나로, 줄은 「AI 조작 · 승인 없이 진행(설정 11)」 / `AI operations · Proceeding without approval (setting 11)`로.
2. **`crates/hbs_ui/NOTICE.md`의 GPUI 표 `src/button.rs` 행에 `src/toggle.rs`를 더해 달라.** gpui 경로는 같다: `crates/gpui/examples/tab_stop.rs`, `crates/gpui/src/elements/div.rs`.
3. **`TreeSource::toggle`(기본 구현 함수)을 판단 3 안의 더하기로 받을지 정해 달라.** 받지 않으면 승인을 트리 밖 토글로 그려야 하고, 그러면 Tab 차례가 바뀐다.
4. **위 "소유자 확인 필요" 넷을 소유자 확인표에 올려 달라.**
5. (선택) 조립의 시험이 설정 창의 줄을 `StatusWord`와 직접 견주게 할지 정해 달라.

REPORT AIC-TGL a44b3fd05df76d8e1cb98297ef3f146572d1d4a4 gate=PASS
