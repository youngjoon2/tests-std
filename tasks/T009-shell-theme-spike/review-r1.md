# T009 r1 리뷰
- task: T009-shell-theme-spike | round: 1 | reviewed_commit: e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8
- main_at_review: 1ddb997 이후(병합하지 않는 스파이크라 시험 병합 안 함. 기준 main 2c5d32e는 이 커밋의 조상) | merge_tree: 해당 없음 | conflict: 해당 없음
- gate_on_merge: 해당 없음(독립 워크스페이스. 지시서 "보고" 절의 명령으로 검증) | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. 지시서와 추가 제약은 매니저가 썼다)

## 수행한 검증

1. **준비와 범위**
   - `D:\hbstudio-wt\review-2`의 `status --porcelain` → 비어 있음.
   - `merge-base --is-ancestor 2c5d32e e4b07fa` → 참.
   - `switch --detach e4b07fa`.
   - `git diff --stat 2c5d32e e4b07fa` → 30개 파일, 전부 `spikes/shell/` 아래. 매니페스트, lock, `.cargo/config.toml`은 지시서가 허용한 경로다.
2. **지시서의 검증 명령.** review-2에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc`) 뒤 `spikes\shell`에서 실행했다. 메모리를 아끼려고 rustc 병렬 수를 `-j 4`로 줄였다. 명령마다 시작 전 여유 commit을 읽었다(8 GiB 기준).

   | 명령 | 시작 전 여유 commit | 결과 |
   |---|---|---|
   | `cargo build --locked -j 4` | 13.6 GiB | exit 0, 34.08s |
   | `cargo build --locked --release -j 4` | 12.2 GiB | exit 0, 3m 23s. T007과 gpui feature가 달라 gpui를 다시 빌드했다 |
   | `cargo test --locked -j 4` | 13.6 GiB | `test result: ok. 22 passed; 0 failed; 0 ignored`, exit 0 |

3. **PE 서브시스템.** 리뷰어가 빌드한 release exe의 헤더를 읽었다(실행하지 않음): `magic=0x20b subsystem=2`(Windows GUI). `main.rs:5`에 `windows_subsystem = "windows"`가 있다.
4. **다른 창 읽기, 입력 합성, worktree 밖 쓰기**(추가 제약 1, `AGENTS.md` 3절. 소스 전체 검색)
   - `extern|unsafe|#[link|windows::|HWND|EnumWindows|GetWindow|FindWindow|SendInput|keybd_event|mouse_event|PostMessage|SendMessage|SetForegroundWindow|SetWindowPos|ShowWindow|Command::new|env::var|APPDATA|temp_dir|Registry|[patch|rustflags` → 소스에 해당 없음(`GPUI-NOTES.md`의 gpui 설명 문장 하나뿐).
   - **Win32 호출과 `unsafe`가 하나도 없다.** 창은 gpui API로만 다룬다. `shell.rs`가 부르는 `window.*`는 `appearance`, `focus`, `focus_next/prev`, `is_window_active`, `is_maximized`, `on_next_frame`, `paint_quad`, `set_rem_size`, `viewport_size`, `visibility`다. 모두 자기 창의 것이다. 관찰자는 `observe_window_appearance`, `observe_window_bounds`, `observe_window_visibility`(자기 창)다. 기록에는 `occlusion=not_observed`로 남는다.
   - **쓰기.** `trace.rs:28-32`가 컴파일 시점의 `CARGO_MANIFEST_DIR/../../target/t009-shell/run-<시각>-<PID>.tsv`에 쓰는 진단 기록 하나뿐이다.
   - **키.** 처리하는 키는 Tab/Shift-Tab, Enter/Space, Escape뿐이다. Alt·Ctrl·Win·Fn 조합은 건드리지 않고 넘긴다(`shell.rs:837-890`). F5/F6/F9/F10/F11에 묶인 것은 없다.
5. **토큰 값.**
   - `src/theme.rs`의 `color(0x…), // <토큰>, L<줄>` 86개를 스크립트로 로컬 고정 커밋의 `assets/themes/one/one.json`과 대조했다. 값, 키 이름, 그 키가 있는 줄 번호(테마별 범위 안)를 모두 비교했다 → 불일치 0. 참고서 2.2절 표는 같은 파일에서 검증된 값이다(참고서 6.2절).
   - `theme.rs` 머리 주석에 MIT 전문과 "Copyright (c) 2014 GitHub Inc."가 있다. `assets/LICENSE-ONE-MIT`는 Zed 고정 커밋의 `assets/themes/one/LICENSE`와 바이트까지 같다.
6. **색이 토큰에서만 나오는가.**
   - `theme.rs` 밖 `.rs`(시험 포함)에서 `rgb(`/`rgba(`/`hsla(`/`Hsla {`/`black()`/`white()`/6~8자리 hex 리터럴 → 0건.
   - 투명도·섞기 같은 파생 조작(`.opacity(`/`.alpha`/`fade`/`blend`/`Hsla::`/`shadow`) → 0건.
   - SVG의 `currentColor`는 `svg().text_color(토큰)`으로 칠한다(`icons.rs:44`).
7. **Lucide 원본 대조.** upstream `https://raw.githubusercontent.com/lucide-icons/lucide/0.577.0/` 에서 `icons/<name>.svg` 13개와 `LICENSE`를 리뷰어가 직접 받아 `spikes/shell/assets/lucide/`의 14개 파일과 `cmp`로 비교했다 → 전부 같음.
   - LICENSE에는 ISC와 Feather 유래분 MIT(Cole Bemis)가 함께 있다.
   - 받은 비교본은 review-2의 `target` 아래에 뒀다가 지웠다.
   - `icons.rs`는 `include_bytes!`로 원본을 넣는다. Zed `assets/icons`를 가리키는 곳은 없다.
8. **GPL Zed 크레이트에서 옮긴 흔적.** `ui`·`title_bar`·`platform_title_bar`·`theme_settings`·`workspace` 계열의 이름과 관용구를 검색했다: `h_flex|v_flex|ButtonLike|IconButton|IconName|Tooltip::text|PlatformTitleBar|TitleBar|ThemeSettings|ActiveTheme|cx.theme()|Color::Muted|DynamicSpacing|PopoverMenu|ContextMenu|TabBar|StatusBar|Workspace|crates/ui|crates/theme|crates/title_bar`. 걸린 것은 `layout.rs`의 자체 `enum Dock`뿐이다. 출처 표시(LC-3)는 다음에 있다.
   - 파일 머리: `main.rs`, `shell.rs`, `icons.rs`, `shell_tests.rs`, `theme.rs`, `layout.rs`
   - README 표
   - `assets/LICENSE-GPUI-APACHE`(Zed 고정 커밋 루트의 `LICENSE-APACHE`와 바이트까지 같다)
9. **gpui 근거 대조**(로컬 고정 커밋, Apache-2.0)
   - `gpui_windows/src/events.rs:971-988`: Drag/Close/Max/Min → HTCAPTION/HTCLOSE/HTMAXBUTTON/HTMINBUTTON.
   - `directx_renderer.rs:354-357`: 불투명 창이면 장면 전에 흰색으로 지운다.

   보고서의 해당 설명과 맞는다.
10. **lock.** `task/T004-ime-input:spikes/ime/Cargo.lock`과의 차이는 루트 패키지 이름 한 줄뿐이다. 보고서의 "package 637개 동일, 추가 0"과 같다.
11. **변이 시험.** review-2에서 `src/*.rs`를 하나씩 틀리게 바꿨다. 매번 `cargo test --locked -j 4`를 돌리고 `git checkout`으로 되돌렸다. 스파이크 크레이트만 다시 컴파일하는 변이이고, 항목 수에 비례해 메모리를 쓰는 것은 없다. 변이마다 시작 전 여유 commit은 13.5~13.8 GiB였다.

    | 변이 | 바꾼 것 | 결과 |
    |---|---|---|
    | system_ignores_os | system 모드가 OS 밝기를 무시(`theme.rs:45`) | 잡힘: `mode_and_os_appearance_cover_all_six_combinations`(system os_dark=true), `gpui_theme_controls_repaint_…`(paint generation: root) |
    | dock_token_swap | 하단 dock 바탕을 `panel` → `editor` | 잡힘: `gpui_theme_controls_repaint_…`(token mapping: bottom) |
    | inactive_title_token | 비활성 제목 바탕을 `title_bar.inactive_background` → `title_bar.background` | 잡힘: 같은 시험(token mapping: title) |
    | forget_size_on_toggle | dock을 닫았다 열면 선호 크기를 초기값으로 | 잡힘: `drag_changes_geometry_…_remembers_size`, `gpui_dock_buttons_expand_center_and_restore_dragged_sizes`(restored Left) |
    | f10_opens_menu | F10에 메뉴 열기를 묶음 | 잡힘: `gpui_reserved_debugger_keys_do_not_change_shell_state` |
    | focus_order(보이는 컨트롤) | `Center(0)`의 tab_index를 맨 뒤로 | 잡힘: `gpui_tab_focus_has_declared_order_…`(left: Center(1), right: Center(0)) |
    | no_min_clamp | `drag_to`의 최소·최대 clamp 제거(`layout.rs:376`) | 통과. **동등 변이**: `layout()`이 배치를 계산할 때 다시 최소로 제한한다(`layout.rs:239, 244, 269`). 보이는 동작이 같다 |
    | menu_inline | 메뉴를 `deferred(...).priority(1)` 대신 보통 `div`로 | 통과. **동등 변이**: 메뉴는 루트의 마지막 자식이라(`shell.rs:984`) 이 구조에서는 떠 있는 층이 아니어도 dock 위에 그려진다 |
    | focus_order(첫 시도) | 순번 2(`MenuItem(1)`)의 tab_index를 맨 뒤로 | 통과. 메뉴가 닫혀 있으면 그려지지 않는 컨트롤이라 효과가 없었다. 보이는 컨트롤로 다시 해서 위 행에서 잡혔다 |

    끝난 뒤 `git status --porcelain`은 비어 있다.
12. **남은 프로세스와 시스템 상태**
    - `Get-Process -Name hbstudio-shell-spike` → 없음.
    - `%USERPROFILE%\.rustup\toolchains`에 T007 때(23:44) 생긴 것 말고 새 툴체인은 없다.
    - 커밋한 파일에서 사용자 이름·사용자 경로·관련 없는 이름 검색 → 0건.

실행 파일은 띄우지 않았다. 화면·창을 읽는 도구도 쓰지 않았다.

## 수용 기준 대조

| # | 결과 | 근거 |
|---|---|---|
| 1 | 확인됨 | 수행한 검증 2 |
| 2 | 확인됨(서브시스템). 탐색기 관찰은 사용자 확인 필요 | 수행한 검증 3. 점검표 1번 |
| 3 | 확인됨(소스). 실제 동작은 사용자 확인 필요 | `shell.rs:486-550`: 메뉴 버튼, 제목 글자 영역만 `WindowControlArea::Drag`, 형제로 Min/Max/Close. 바탕은 활성 `title_bar`, 비활성 `title_bar_inactive`. 메뉴는 `deferred(...).priority(1)` + `occlude`. 동작별 gpui 근거 표가 보고서와 `GPUI-NOTES.md`에 있다(수행한 검증 9로 일부 확인) |
| 4 | 확인됨 | 가상 창의 그려진 사각형과 배치의 일치, 겹침 없음, 넓이 합 = 1280×800(`gpui_painted_regions_partition_the_viewport`). 세 분할 막대를 시험용 마우스 사건으로 끌기, 최소 크기에서 멈춤, dock 닫기로 중앙 증가·다시 열면 끈 크기 복원, 작은 창에서 숨겼다 복원. 순수 기하 시험은 960개 조합이고, 기준 배치 `center = (232, 36, 752×532)`를 손으로 계산한 값과 대조한다. 창을 줄였을 때의 정책은 보고서 "치수와 창 축소 정책"에 있다 |
| 5 | 확인됨. 말줄임표·툴팁 가독성은 사용자 확인 필요 | 하단 탭 `["검사", "원문", "변경 비교", "결과"]`(`shell.rs:32`). 중앙은 슬롯 카드/다이어그램 + 긴 한글 이름 8개. 클릭 전환, 넘긴 뒤 8번째 탭 선택, 보이는 탭이 막대 안에 있음(`gpui_tab_clicks_and_page_buttons_…`) |
| 6 | 확인됨(소스). 외관은 사용자 확인 필요 | 견본 라벨 "오류/주의/성공/정보 견본", 각 `.background`·`.border`(`shell.rs:741-744`). 고정 어휘와 PASS·FAIL은 쓰지 않는다. 모드 → 테마 이름이 글자로 보인다 |
| 7 | 확인됨 | 수행한 검증 5·6. `five_tokens_match_reference_table_in_both_themes`가 참고서 표에서 옮긴 기대값으로 5개 토큰 × 2테마를 대조한다. 쓰는 토큰마다 필드가 있어 빠지면 컴파일이 안 된다 |
| 8 | 확인됨(모델 주입). OS 바뀜 반영은 사용자 확인 필요 | 여섯 조합(순수 시험) + gpui 시험이 모드 셋 × OS 밝기 둘에서, 메뉴를 연 채 같은 draw의 모든 영역 quad 색과 사각형을 확인한다. 변이 system_ignores_os·dock_token_swap을 잡는다. OS 알림은 `observe_window_appearance`로 구독한다. 시험에서 OS 바뀜을 흉내 낼 수 없다는 사실(TestWindow 접근이 pub(crate))이 보고서에 있다. 첫 프레임의 흰 화면은 gpui가 장면 전 흰색으로 지운다는 근거와 함께 사용자 확인으로 남겼다 |
| 9 | 확인됨. 또렷함은 사용자 확인 필요 | 수행한 검증 7. 크기 1rem(`icons.rs:44`, `metrics.font_size`), 색은 icon 토큰 |
| 10 | 확인됨 | 14/16/18에서 탭 막대·제목 높이가 바뀐다(`gpui_scale_controls_…`, `font_controls_scale_…`). 1 DIP 선은 그대로다. Malgun Gothic 선택 이유가 보고서에 있다 |
| 11 | 확인됨. F1 참고 | 보고서 "M1 셸과 위젯 키트를 위한 결론"과 치수 표, 두 배치 제안(AI 우측 보조, 실행·디버그 하단, 중앙 탭 전환) |
| 12 | 확인됨. 포커스 테두리가 보이는지는 사용자 확인 필요 | `gpui_tab_focus_has_declared_order_…`(20개 순서와 순환, Shift-Tab, Enter/Space, 메뉴 Escape), `gpui_keyboard_focus_paints_the_focused_border_token`, 예약 F키·Alt+Space 시험. 변이 focus_order·f10_opens_menu를 잡는다 |
| 13 | 확인됨(코드와 보고서의 기록 발췌) | 기록 항목: startup, theme, first_paint, os_appearance, activation, window_bounds(크기·최대화), drag_end, window_closed. 사용자 정보 없음. 실제 드래그 표본이 없다는 것을 밝혔다 |
| 14 | 확인됨 | `shell-checklist.md`: exe 경로, 항목별 예상 시간과 결과 칸(필수 260초), 지시서의 항목 전부와 선택 A·B, 기록 전달 방법 |
| 15 | 확인됨 | 보고서 "재현 명령"과 위치 |
| 16 | 확인됨(보고서의 PID 기록과 지금의 프로세스 조회) | 수행한 검증 12 |

추가 제약 1: 다른 프로세스의 창을 열거하거나 상태를 읽는 코드가 없다(수행한 검증 4). 보고서 "사용자 지시"에 받은 사실이 적혀 있다.

## 결함

F1 [경미] `report-r1.md:116-117`(그리고 같은 뜻의 README 문장). 어긴 요구: 수용 기준 11의 "참고서에 없는 Zed의 모양을 Zed와 같다고 쓰지 않는다"의 취지와 "추측 금지"의 "거기 없는 것은 우리가 정한 것으로 적는다".
   실패 방식:
   - **보고서의 문장.** "Zed 공개 자료와 **달리** 정한 부분은 고정 panel 위치, 자체 버튼·상태 표시줄 배치와 치수, 간단한 탭 묶음 넘김, F10을 메뉴에 쓰지 않는 점이다."
   - **참고서의 사실.**
     - 창 버튼의 모양, 상태 표시줄 안의 버튼 배치, 요소 치수는 공개 자료에 없다(참고서 2.8·2.7·6.1절, 지시서 "문제"의 미확인).
     - Zed의 탭 넘김 방식도 참고서에 없다.
   - **결과.** 이 넷은 Zed와 "같다"고도 "다르다"고도 말할 근거가 없는 우리 선택이다. Zed와 다르다는 근거가 있는 것은 패널 위치 고정(Zed는 dock을 옮길 수 있음, 참고서 2.8)과 F10(참고서 2.11)뿐이다.
   - **영향.** 보고서는 같은 절에서 치수를 "Zed의 실제 치수라고 주장하지 않는다"고도 적었다. 그래서 오해할 여지는 작다. 다만 M1 지시서가 이 문장을 "Zed와 다르게 한 것"의 목록으로 옮기면 사실이 아닌 비교가 퍼진다.

## 이전 결함의 상태

1회차라 없다.

## 지시서의 문제

없음. 추가 제약 1은 r1 도중에 왔다. 개발자는 처음부터 다른 창을 읽는 코드를 넣지 않았다고 밝혔다. 코드에도 그런 흔적이 없다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 창: 끌기·두 번 클릭·스냅 레이아웃·가장자리 크기 조절·최대화 잘림·최소화/최대화/닫기·Alt+Space 시스템 메뉴, 글자·아이콘의 또렷함, 포커스 테두리의 보임, 첫 화면 흰 화면, 탐색기 실행 때 콘솔 | 실행 파일을 띄우지 않고 화면을 읽지 않는다. 점검표로 사용자가 확인한다 |
| system 모드가 실제 OS 밝기 바뀜을 따라가는지 | OS 설정을 바꾸지 않는다. 시험은 모델에 밝기를 주입했고, 실제 알림 경로는 시작 때의 알림 한 번만 기록됐다(보고서) |
| 창 없는 시험이 활성 창 제목 토큰을 확인하는지 | 변이 inactive_title_token이 잡힌 것으로 보아, 시험의 가상 창은 비활성 상태로 그려진다. 활성일 때의 `title_bar.background` 쪽은 시험이 지나가지 않는 것으로 보인다. 지시서는 이것을 창 없는 시험으로 요구하지 않았다(수용 기준 3) |
| 메뉴가 떠 있는 층이어서 얻는 성질(부모 영역에 잘리지 않음, 나중 형제 위에 그려짐)을 시험이 잡는지 | 변이 menu_inline이 통과했다. 이 구조에서는 메뉴가 루트의 마지막 자식이라 동작이 같다. 구조가 바뀌면 그 차이를 잡는 시험은 없다 |
| 개발자가 GPL 크레이트 소스를 열지 않았는지 | 기록으로만 판단할 수 있다. 옮긴 흔적(이름·관용구)은 찾지 못했다(수행한 검증 8) |
| gpui 자체가 실행 중에 worktree 밖에 쓰는 것이 있는지 | exe를 실행하지 않았다. 스파이크 코드가 쓰는 곳은 `target\t009-shell` 아래뿐이다 |

## gate 출력

main의 gate는 독립 워크스페이스를 검사하지 않는다(`AGENTS.md` 5절). 지시서 "보고" 절의 명령 출력(review-2, e4b07fa). 리뷰어의 기록 파일 `target\t009-review-build.log`에서 옮겼다. 컴파일 줄은 줄였다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
== cargo build --locked -j 4 | free_commit_GiB=13.6
   Compiling hbstudio-shell-spike v0.1.0 (D:\hbstudio-wt\review-2\spikes\shell)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 34.08s
exit=0
== cargo build --locked --release -j 4 | free_commit_GiB=12.2
   Compiling hbstudio-shell-spike v0.1.0 (D:\hbstudio-wt\review-2\spikes\shell)
    Finished `release` profile [optimized] target(s) in 3m 23s
exit=0
== cargo test --locked -j 4 | free_commit_GiB=13.6
    Finished `test` profile [unoptimized + debuginfo] target(s) in 27.07s
running 22 tests
test layout::tests::fixed_reference_partition_and_each_closed_dock_grows_center ... ok
test layout::tests::font_controls_scale_chrome_minima_and_preferences_but_not_line ... ok
test layout::tests::invalid_dimensions_are_explicit_and_hidden_dock_drag_does_nothing ... ok
test layout::tests::drag_changes_geometry_clamps_both_ends_and_remembers_size ... ok
test layout::tests::shrinking_hides_right_then_left_and_bottom_without_losing_preferences ... ok
test theme::tests::five_tokens_match_reference_table_in_both_themes ... ok
test theme::tests::mode_and_os_appearance_cover_all_six_combinations ... ok
test layout::tests::all_visibility_scales_and_viewports_partition_without_overlap ... ok
test shell_tests::gpui_painted_regions_partition_the_viewport ... ok
test shell_tests::gpui_alt_space_propagates_without_activating_focused_button ... ok
test shell_tests::gpui_keyboard_focus_paints_the_focused_border_token ... ok
test shell_tests::gpui_drag_end_records_final_geometry_before_another_paint ... ok
test shell_tests::gpui_reserved_debugger_keys_do_not_change_shell_state ... ok
test shell_tests::gpui_small_viewport_hides_docks_then_restores_preferences ... ok
test shell_tests::gpui_tab_focus_recovers_when_resize_hides_the_focused_tab ... ok
test shell_tests::gpui_menu_overlays_dock_and_repeated_button_click_closes_it ... ok
test shell_tests::gpui_scale_controls_change_real_tab_bar_and_title_geometry ... ok
test shell_tests::gpui_tab_clicks_and_page_buttons_reach_overflowed_korean_tabs ... ok
test shell_tests::gpui_theme_controls_repaint_open_menu_and_all_regions_in_one_draw ... ok
test shell_tests::gpui_splitter_mouse_events_resize_all_three_docks_and_stop_at_minima ... ok
test shell_tests::gpui_dock_buttons_expand_center_and_restore_dragged_sizes ... ok
test shell_tests::gpui_tab_focus_has_declared_order_and_keyboard_activation ... ok
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
exit=0
== done
```
