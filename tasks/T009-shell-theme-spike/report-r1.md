# T009 r1 보고
- Instruction-Rev: 6
- task: T009-shell-theme-spike | round: 1 | status: done
- branch: task/T009-shell-theme-spike | commit: e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8 | gate: PASS

## 변경 요약

지정 기준 `2c5d32eb4a8becd8111332e6464b71b891648bd6`에서 독립 스파이크를 만들었다.
변경은 `spikes/shell/**`뿐이다. main 병합용 제품 구현이나 공개 접점 제안은 아니다.

- 앱 제목 표시줄, native 창 버튼 영역, 떠 있는 메뉴, 좌·우·하단 dock과 분할 막대,
  중앙·하단 탭, 상태 표시줄을 구현했다. 내용은 가짜 이름의 자리 표시다.
- One Dark/Light 토큰, system/light/dark 즉시 전환, 14/16/18 DIP 크기 조작,
  Lucide 원본 SVG, 키보드 포커스와 활성화를 연결했다.
- 순수 시험 8개와 실제 GPUI TestPlatform 사건/그리기 시험 14개, 총 22개가 통과했다.
- 추가 제약 1을 적용했다. 프로그램과 도구 모두 다른 프로세스의 창을 읽지 않았다.
  자기 창의 상태·paint 기록만 남기고 실제 조작/외관은 `shell-checklist.md`로 넘긴다.

## 수용 기준별 근거

자동 검증의 PASS는 기준 1·2와 창 없는 시험이 요구된 4·5·7·8·10·12의 결과다.
사용자 확인이 필요한 native 동작과 외관을 자동 검증으로 대체하지 않는다.

| 기준 | 확인 수준 | 근거 |
|---|---|---|
| 1 | 창 없는 시험으로 확인 | 지정된 `cargo build --locked`, `cargo build --locked --release`, `cargo test --locked` 성공. 아래 출력 참조 |
| 2 | 실행 파일 검사로 확인 / 사용자 확인 필요 | release PE Subsystem=2(Windows GUI). `windows_subsystem="windows"`. 탐색기에서 콘솔이 안 보이는 실제 관찰은 점검표 1 |
| 3 | 프로그램 기록·소스 / 사용자 확인 필요 | titlebar transparent + Drag/Min/Max/Close. 앱 메뉴 3개 항목과 활성/비활성 토큰. `gpui_menu_overlays_dock_and_repeated_button_click_closes_it`에서 메뉴 quad가 dock 뒤에 제출되고 재클릭으로 닫힘 확인. native 동작별 근거는 아래 표 |
| 4 | 창 없는 시험으로 확인 | `layout::tests::*` 6개, 960개 배치 조합. `gpui_painted_regions_partition_the_viewport`, `gpui_splitter_mouse_events_resize_all_three_docks_and_stop_at_minima`, `gpui_dock_buttons_expand_center_and_restore_dragged_sizes`, `gpui_small_viewport_hides_docks_then_restores_preferences`. 실제 세 막대의 mouse down/move/up을 가상 창에 전달 |
| 5 | 창 없는 시험으로 확인 / 사용자 확인 필요 | `gpui_tab_clicks_and_page_buttons_reach_overflowed_korean_tabs`: 중앙·하단 선택과 8번째 탭 접근, 표시 탭 bounds가 막대 안에 있음 확인. 한글 말줄임표·툴팁 가독성은 사용자 확인 |
| 6 | 창 없는 시험·소스 / 사용자 확인 필요 | 세 dock 버튼에 Lucide+열림/닫힘/공간 부족 문구와 툴팁. 상태 견본 4개는 서로 다른 아이콘+문구 및 각 foreground/background/border. 요청 모드→실제 테마 표시. 외관은 점검표 3·5·6 |
| 7 | 창 없는 시험으로 확인 | `five_tokens_match_reference_table_in_both_themes`가 두 테마의 필수 5개 값을 참고서 2.2에서 옮긴 기대값과 대조. 구체 필드 43개씩, 총 86개 값의 원본 토큰/줄 대조 불일치 0. 테마 밖 색 생성·리터럴 검색 결과 0 |
| 8 | 창 없는 시험·프로그램 기록 / 사용자 확인 필요 | `mode_and_os_appearance_cover_all_six_combinations`, `gpui_theme_controls_repaint_open_menu_and_all_regions_in_one_draw`. OS 밝기 bool 주입+키보드로 모드 변경 뒤 실제 painted_quads 검사. OS observer 구독은 구현했으며 이번 실행에서 Light 초기 알림 수신. Windows 설정 변경은 수행하지 않음 |
| 9 | 원본 byte·소스 확인 / 사용자 확인 필요 | Lucide 0.577.0 SVG 13개와 LICENSE를 archive entry SHA-256과 대조, 불일치 0. `svg().data().text_color()` 사용. 아이콘 1rem, theme icon 토큰. 실제 선명도는 사용자 확인 |
| 10 | 창 없는 시험으로 확인 / 사용자 확인 필요 | `font_controls_scale_chrome_minima_and_preferences_but_not_line`, `gpui_scale_controls_change_real_tab_bar_and_title_geometry`: 14/16/18에서 실제 탭·제목 높이 확인. Malgun Gothic 시스템 파일 존재 확인. 실제 한글 가독성은 사용자 확인 |
| 11 | 설계·소스·시험으로 정리 | 아래 “M1 셸과 위젯 키트를 위한 결론”, 브랜치의 README/LAYOUT/GPUI-NOTES |
| 12 | 창 없는 시험으로 확인 / 사용자 확인 필요 | `gpui_tab_focus_has_declared_order_and_keyboard_activation`, `gpui_keyboard_focus_paints_the_focused_border_token`, `gpui_tab_focus_recovers_when_resize_hides_the_focused_tab`. 보이는 컨트롤 순서와 실제 border.focused quad 확인. 예약 F키 무동작·Alt+Space 비소비 시험도 통과 |
| 13 | 프로그램 기록으로 확인 | `target/t009-shell/run-1794844203095-72472.tsv`. startup/theme/first_paint/os_appearance/activation/window_bounds/after_first_draw 기록. 사용자 조작이 없으므로 실제 theme 변경·drag_end 표본은 없음. 종료 전 최종 드래그 크기 계산은 `gpui_drag_end_records_final_geometry_before_another_paint`로 확인 |
| 14 | 파일 제공 / 사용자 확인 필요 | 같은 폴더 `shell-checklist.md`. 필수 260초, 항목별 예상 시간·결과 칸, 가리지 않은 상태 확인, 선택 OS 모드·다중 배율 항목 포함 |
| 15 | 재현 자료 제공 | 아래 명령, exe·TSV 위치, `spikes/shell/README.md` |
| 16 | 자기 PID 검사로 확인 | 실제 실행은 PID 72472 한 번. 해당 PID의 실행 경로만 확인 후 강제 종료. 최종 `Owned PID 72472 remaining=0`. 정상 X 종료는 사용자 확인으로 남김 |

### native 제목 표시줄의 동작별 근거와 확인 방법

모든 소스 위치는 `https://github.com/zed-industries/zed`의
`e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0 gpui 계열이다.
완전한 표와 해석은 `spikes/shell/GPUI-NOTES.md`에 있다.

| 동작 | gpui가 주는 경로 | 이번 확인 / 남은 확인 |
|---|---|---|
| 끌어서 이동 | gpui `elements/div.rs:1304`, `window.rs:2253–2273`; gpui_windows `events.rs:971–988,1057–1102`: Drag→HTCAPTION, 미소비 NC 입력을 Windows에 전달 | 제목 글자 영역만 Drag로 지정. 실제 끌기는 사용자 확인 |
| 두 번 클릭 최대화·복원 | gpui_windows `events.rs:114–118,1057–1102,164–168`: NC doubleclick 전달 뒤 기본 처리 | 앱이 제목 클릭을 소비하지 않음. 실제 조작 사용자 확인 |
| 스냅 레이아웃 | gpui_windows `events.rs:982,1032–1055`: Max→HTMAXBUTTON | GPUI가 스냅 UI 자체를 그리는 것은 아님. Windows가 보여 주는지 사용자 확인 |
| 가장자리·모서리 resize | gpui_windows `window.rs:497–500`, `events.rs:992–1030`: WS_THICKFRAME, 위/위 모서리 hit test | 실제 네 변·모서리와 최대화 상태 사용자 확인 |
| 최대화 내용 잘림 | gpui_windows `events.rs:775–797,882–924`: NCCALCSIZE와 work-area/DPI 처리 | 앱은 viewport에 맞춰 기하를 계산하고 headless bounds 확인. 실제 모니터 clipping 사용자 확인 |
| 최소화·최대화·닫기 | gpui_windows `events.rs:1090–1101,1133–1167`: 같은 NC 버튼 down/up에서 ShowWindowAsync 또는 WM_CLOSE | native hit area만 붙이고 중복 click handler 없음. 실제 조작·정상 종료 사용자 확인 |
| Alt+Space | gpui_windows `window.rs:497`, `platform.rs:1205–1212`, `events.rs:164–168,425–448`: WS_SYSMENU와 미소비 system key 경로 | headless Alt+Space propagate=true/컨트롤 비활성화 확인. 실제 시스템 메뉴는 사용자 확인 |

## 설계 결정과 이유

### M1 셸과 위젯 키트를 위한 결론

| 구성 | 선택한 방식과 이유 | 근거 |
|---|---|---|
| 제목 표시줄 | 앱이 그리되 title Drag와 native Min/Max/Close hitbox는 형제 영역으로 분리. Windows 기본 동작에 맡김 | 위 native 표. 겹친 hitbox의 첫 일치 판정 때문에 전체 title parent를 Drag로 하지 않음 |
| dock·분할 | 순수 기하 계산을 GPUI absolute div에 적용. 원시 mouse 사건으로 선호 크기를 변경. 화면에 임시로 못 그리는 상태와 사용자가 닫은 상태를 분리 | layout.rs; 실제 painted bounds·세 막대 사건 시험 |
| 탭 | 중앙 슬롯 카드/다이어그램은 탭 전환. 긴 이름은 ellipsis+전체 이름 tooltip, 폭을 넘으면 좌우 버튼으로 묶음 이동. 하단은 검사/원문/변경 비교/결과 | gpui div `truncate`, `tooltip`; 실제 클릭/페이지 시험. 좁은 창에서 동시에 두 주요 내용을 줄이지 않기 위한 선택 |
| 상태 표시줄 | 좌·우·하단 토글, 견본 라벨, 모드→테마 이름을 한 줄로 둠. 좁으면 수평 스크롤, 키보드 이동 시 해당 버튼을 노출 | div overflow_x_scroll/ScrollHandle. 색 외의 문구 신호 유지 |
| 메뉴 | deferred priority 1 + occlude, 배경은 elevated_surface. 버튼 재클릭·외부 클릭·Escape로 닫음 | gpui `elements/deferred.rs:6–26,53–65`, `div.rs:762–780`; 실제 quad 순서/반복 클릭 시험 |
| 테마 | 한 Shell이 요청 모드·현재 OS 밝기를 갖고 매 render에서 하나의 Colors를 모든 영역에 전달. tooltip도 Shell 변경을 observe | gpui `app/context.rs:441–454`; 같은 draw의 전체 quad/메뉴 색 검사 |
| 아이콘 | upstream bytes를 include_bytes로 넣고 SVG data API 사용, 색은 명시한 토큰 | gpui `elements/svg.rs:52–62,161–173`. icon 파일 변형/추가 AssetSource 불필요 |
| 포커스 | FocusHandle tab_index/tab_stop, root의 Tab/Shift-Tab 처리. 숨겨지는 탭의 포커스를 root로 복구, 메뉴 Escape는 Menu로 복구 | gpui `examples/tab_stop.rs`, `window.rs:2654–2674`; 회귀 시험으로 실제 발견·해결 |

UI 키트에는 토큰·버튼·포커스·툴팁·rem 치수를, 셸에는 고정 영역 기하와 열린 상태·선호
크기·창 수명주기를 두는 방향이 적합하다. 제품 타입·등록 접점은 이 작업에서 제안하지 않았다.

배치 제안 두 가지:

1. AI 보조 패널은 우측 명령 설명 아래에 둔다. 참조할 내용과 가까우며 중앙 폭을 추가로
   차지하지 않는다. 실행·디버그는 하단에서 원문·검사·결과와 오가게 한다. 실행·디버그
   조작이나 내용은 이번에 구현하지 않았다.
2. 중앙 슬롯 카드와 다이어그램은 우선 탭으로 전환한다. 좁은 창의 최소 읽기 폭을 지킬
   수 있다. 동시 비교가 실제로 필요한지는 사용자 점검 후 별도 요구로 다룬다.

고정 GPUI를 수정하지 않고 구현·시험할 수 있었다. 포크가 반드시 필요한 결함을 이번
작업에서 입증하지 못했다. 실제 스냅·resize·DPI·첫 화면 flash는 사용자 확인 전 미확인이다.

### 치수와 창 축소 정책

모두 자체 선택이며 Zed의 실제 치수라고 주장하지 않는다. 공개된 rem 원칙과 4px grid를
기준 16 DIP에서 참고했다. 시스템 글꼴은 한글과 영문이 함께 나오는 이름을 한 패밀리로
시험하려고 Malgun Gothic을 선택했다. 글꼴 결정(S2)의 결론을 대신하지 않는다.

| 항목 | rem | 기본 16 DIP |
|---|---:|---:|
| 제목 / 탭 / 상태 표시줄 높이 | 2.25 / 2 / 2 | 36 / 32 / 32 |
| 분할 잡히는 폭 / 보이는 선 | 0.5 / 고정 1 DIP | 8 / 1 |
| 좌측 / 우측 선호 폭 | 14 / 18 | 224 / 288 |
| 하단 선호 높이 | 12 | 192 |
| 좌측 / 우측 최소 폭 | 10 / 12 | 160 / 192 |
| 중앙 최소 폭·높이 | 20 / 10 | 320 × 160 |
| 하단 최소 높이 | 7 | 112 |
| 버튼 좌우 여백 / 아이콘 간격 | 0.5 / 0.25 | 8 / 4 |
| 아이콘 / 창 버튼 폭 | 1 / 3 | 16 / 48 |

14/16/18 변경 시 글자, 높이, 간격, 아이콘, 분할 표적과 최소/선호 크기가 같이 변한다.
창의 viewport와 1 DIP 선·테두리는 그대로다. 초기 1280×800, native 최소 옵션 400×320.
실제 native 최소 크기 강제는 사용자 확인이고 그 이하의 가상 viewport에는 명시적 오류를 그린다.

축소 시 두 side의 최소 크기 이상 여분을 비례 압축한다. 그래도 못 맞추면 우측, 좌측
순서로 임시 숨기고 높이가 부족하면 하단을 숨긴다. 열린 상태와 선호 rem은 유지한다.
압축 상태에서 한쪽을 줄이면 다른 쪽이 기억한 선호 폭을 회복할 수 있으므로 pointer의
delta 전체가 중앙 증가가 되는 것은 아니다. 기본/충분한 폭에서는 끌기 delta 그대로다.
상세 수식과 960개 조합 검증은 `LAYOUT.md`, `layout.rs`에 있다.

Zed 공개 자료와 달리 정한 부분은 고정 panel 위치, 자체 버튼·상태 표시줄 배치와 치수,
간단한 탭 묶음 넘김, F10을 메뉴에 쓰지 않는 점이다. 공개 자료에 없는 Zed 모양과
같다고 쓰지 않는다. 사용자 설정·UI 상태 저장은 만들지 않았다.

### 요소와 토큰의 대응

| 요소 | One 토큰 |
|---|---|
| 창 / 제목 / 비활성 제목 / 상태 표시줄 | background / title_bar.background / title_bar.inactive_background / status_bar.background |
| 좌·우·하단 dock / 중앙 | panel.background / editor.background |
| 탭 막대 / 활성·비활성 탭 | tab_bar.background / tab.active_background / tab.inactive_background |
| 시험 조작줄 / 메뉴·툴팁 | toolbar.background / elevated_surface.background + border |
| 일반 버튼 / 선택 / 누름 | element.background / element.selected / element.active |
| 아이콘·dock 버튼 상태 | ghost_element.background / hover / active / selected |
| 분할 표적·native 버튼 hover | element.hover |
| 구분선 / 기본 테두리 / focus | border.variant / border.transparent / border.focused |
| 글자 | text / muted / disabled / accent |
| 아이콘 | icon / muted / disabled / accent |
| 견본 라벨 | error, warning, success, info 및 각각 background/border |

참고서 2.4의 대응을 유지했다. status 견본의 success는 실제 결과가 아니며 brief가 명시적으로
요구한 예외다. 두 테마에서 쓰는 모든 필드를 초기화해야 컴파일되며 fallback 토큰이 없다.
`rg`로 theme.rs 이외 Rust에서 `rgb/rgba/hsla/black/white/red/blue(...)`와 6~8자리
hex 리터럴을 검색해 0건이었다. SVG의 currentColor는 명시한 토큰으로 덧칠한다.

### 실제 실행과 기록의 해석

최종 release SHA-256:
`A21F4EEBA7CE97A784A4CD2A032B5CAA6EAD437F9174742E1C5FC5FADFAD6514`.
PE 검사: DOS header 0x3c에서 PE offset을 읽고 OptionalHeader+68의 16-bit Subsystem을
읽었다. 값 2. 탐색기 실행 외관을 읽은 것은 아니다.

실행 한 번(PID 72472)의 TSV에서:

```text
368.355 startup width=1280; height=800; maximized=false; active=true; visibility=Visible; occlusion=not_observed
368.363 theme system -> One Light
373.827 first_paint theme=One Light; actual_display=unobserved
380.147 os_appearance appearance=Light; mode=system; resolved=One Light
380.556 activation active=true
380.572 window_bounds width=1280; height=800; maximized=false; active=true; visibility=Visible; occlusion=not_observed
382.775 after_first_draw next-frame callback; not monitor presentation
```

위는 TSV의 주요 필드를 발췌한 것이다. 첫 root quad가 처음부터 One Light의 background를
사용한 것은 코드·paint 기록·headless quad로 확인했다. 373.827ms는 main 진입→root paint,
382.775ms는 첫 paint에서 예약한 다음 프레임 callback이다. 실제 표시 완료·scanout·흰
flash 부재를 입증하지 않는다. GPUI Windows renderer가 scene 전 white clear를 한다
(`directx_renderer.rs:349–363`). 화면에서 흰 flash가 보이는지는 사용자 확인이다.

OS 알림은 시작 시 Light 통지가 한 번 온 것이다. OS 설정을 바꿔 받은 표본이 아니다.
GPUI visibility=Visible은 다른 창에 가리지 않았다는 뜻으로 사용하지 않았다.
다른 창을 훑는 native.rs/FFI를 추가하지 않았다.

### 재현 명령

```powershell
Set-Location D:\hbstudio-wt\dev-b
. .\ops\env.ps1
Set-Location spikes\shell
cargo build --locked
cargo build --locked --release
cargo test --locked
..\..\target\release\hbstudio-shell-spike.exe
```

실행 파일: `D:\hbstudio-wt\dev-b\target\release\hbstudio-shell-spike.exe`.
기록 폴더: `D:\hbstudio-wt\dev-b\target\t009-shell\`.
최종 실행 기록: `run-1794844203095-72472.tsv`. settings/UI 복원 자료가 아니라 진단 기록이다.

## gate 출력

독립 워크스페이스라 brief의 세 cargo 명령을 사용했다. MSVC 환경 확인 후 최종 소스로 실행했다.
최종 출력 끝부분을 아래에 그대로 옮긴다.

```text
> cargo build --locked
   Compiling hbstudio-shell-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\shell)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.71s
> cargo build --locked --release
   Compiling hbstudio-shell-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\shell)
    Finished `release` profile [optimized] target(s) in 5.14s
> cargo test --locked
   Compiling hbstudio-shell-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\shell)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 4.34s
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s
> cargo clippy --locked --all-targets -- -D warnings
    Checking hbstudio-shell-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\shell)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.48s
> cargo clippy --locked --bin hbstudio-shell-spike -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
    Checking hbstudio-shell-spike v0.1.0 (D:\hbstudio-wt\dev-b\spikes\shell)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.45s
> cargo fmt --check -- --config newline_style=Unix
(no output, exit 0)
> git diff --cached --check
(no output, exit 0)
PE subsystem=2
Owned PID 72472 remaining=0
Rust files with CR bytes=0
Base package count=637
Final package count=637
Lock changed only root name=True
```

작업 중 실패와 수정 기록:

- 첫 컴파일에서 존재하지 않는 `fill_quad` 이름, tab_index의 i32/isize 불일치를 수정했다.
- clippy의 중첩 if·range loop 지적을 수정했다. lint를 숨기는 allow를 추가하지 않았다.
- 추가 focus quad 시험에서 ScaledPixels를 f32로 바꾸는 오류는 동일 타입 비교로 수정했다.
- 숨긴 탭에 포커스가 남는 회귀 시험이 실제 실패했고, render에서 보이지 않게 된 포커스를
  root로 되돌리도록 수정한 뒤 전체 22개가 통과했다.
- 코드 검토에서 메뉴 outside-close/재클릭 충돌과 Alt+Space 소비를 고쳤고 회귀 시험을 추가했다.
- 마지막 move와 up 사이에 paint가 없는 경우의 종료 크기 기록을 고쳤고 해당 시험이 통과했다.
- Apache 고지의 첫 복사본은 Windows checkout의 symlink 대상 경로 문자열이었다. 최종
  커밋 전 저장소 루트의 10,768-byte LICENSE-APACHE 전문으로 교체했다.
- 종료 직후 PID 조회는 아직 1을 반환했고 후속 최종 조회에서 0을 확인했다. 중간 조회
  명령의 괄호 오타 한 번을 바로잡았다. 다른 프로세스를 조회/종료하지 않았다.

최종 코드 검증 후 변경은 라이선스 전문뿐이며 실행 소스/자산은 바뀌지 않았다.

## 접점

없음. 제품 접점 변경·제안, 다른 트랙의 모듈 수정 없음. 내부 스파이크 타입만 있다.

## 지시서와 다른 점, 남은 것

- 실제 native 이동·스냅·최소화·최대화·X 종료·Alt+Space·DPI·가독성은 사용자 확인 필요.
- OS appearance 변경 helper는 public이나 TestAppContext에서 해당 TestWindow를 얻는
  접점이 pub(crate)라 외부 스파이크에서 native observer 통합을 재현하지 못했다.
  모델 밝기 주입 시험과 실제 시작 알림 기록을 분리했다.
- 정상 X 종료를 도구의 강제 종료로 검증했다고 주장하지 않는다. 최종 PID만 정리했다.
- 실측된 표시 시각과 가림 판정은 없다. 추가 제약이 오기 전에도 다른 창 조회 코드를
  넣지 않았으므로 삭제할 관련 코드는 없었다.
- 입력 합성, screenshot, computer-use, 창 목록/제목/상태 읽기 도구, OS 설정 변경 없음.
  자기 PID의 실행 경로·존재 확인 외 다른 프로세스의 정보도 읽지 않았다.
- 툴체인 설치/갱신, 다른 앱 실행, 실제 AI 프로세스, hilbench 탐색/실행, 장비 접근 없음.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 직접 의존은 승인된 gpui/gpui_platform 두 개, 동일 전체 rev 고정. test-support는
  gpui dev-dependency에서만 사용했다. 새 외부 패키지는 없고 새 feature는 이것뿐이다.
- lock은 `task/T004-ime-input:spikes/ime/Cargo.lock`에서 시작했다. root 이름만
  hbstudio-shell-spike로 바뀌었다. package 637개 동일, 추가 해석 패키지 0.
- GPUI 참고/변형 출처는 `spikes/shell/README.md` 라이선스 표와 각 파일 머리에 있다.
  main은 hello_world/on_window_close_quit 예제, shell은 tab_stop/popover/canvas,
  tests는 app/test_context.rs·elements/div.rs·window.rs의 공개 API 패턴을 참고했다.
  저장소와 커밋은 위와 같고 모두 Apache-2.0. 전문 `assets/LICENSE-GPUI-APACHE` 포함.
- One 색은 고정 커밋 `assets/themes/one/one.json`을 다시 적었다. 모든 값에 토큰/원래
  줄 번호, theme.rs 머리와 README에 MIT 및 `Copyright (c) 2014 GitHub Inc.` 고지.
- Lucide 릴리스 **0.577.0**, 다운로드
  `https://github.com/lucide-icons/lucide/archive/refs/tags/0.577.0.zip`.
  원본 묶음은 `target/t009-shell/downloads/lucide-0.577.0.zip`.
  SVG별 URL은 `https://raw.githubusercontent.com/lucide-icons/lucide/0.577.0/icons/<name>.svg`.
  LICENSE URL은 `https://raw.githubusercontent.com/lucide-icons/lucide/0.577.0/LICENSE`.
  ISC와 Feather MIT(Cole Bemis)가 포함된 원문을 byte 그대로 커밋했다.

| SVG 파일 이름 | 쓰는 곳 |
|---|---|
| menu.svg | 앱 메뉴 |
| minus.svg / square.svg / x.svg | 최소화 / 최대화·복원 / 닫기 |
| panel-left.svg / panel-right.svg / panel-bottom.svg | 세 dock 토글 |
| circle-alert.svg / triangle-alert.svg / circle-check.svg / info.svg | 오류 / 주의 / 성공 / 정보 견본 |
| chevron-left.svg / chevron-right.svg | 탭 묶음 이전 / 다음 |

파일별 SHA-256은 `THEME-ASSETS.md`에 있다. 처음 후보로 받은 0.468.0은 LICENSE에
Feather 전문이 없어 target에만 남겼고 커밋 자산은 모두 0.577.0이다.
GPL 크레이트의 Rust 소스를 열지 않았고 Zed assets/icons를 사용하지 않았다.

## "연동 미검증"으로 둔 가정

hilbench와 무관하므로 assumed-contract 제안 없음. native UI 미확인 항목은 위와 같이
사용자 확인으로 표시했고 장비·명령 의미를 가정하지 않았다.

## 매니저에게 요청

1. `shell-checklist.md`로 실제 Windows 조작과 외관의 사용자 확인을 받아 달라.
2. AI 우측 보조/실행·디버그 하단, 중앙 탭 전환 제안을 M1 셸 설계에 반영할지 검토해 달라.
3. native 결과가 오기 전 스냅·첫 화면 flash·DPI에 대한 완료 판단을 유보한다.
   새 의존성·GPUI 포크·제품 접점 변경 승인은 요청하지 않는다.

## 사용자 지시

> [dev-b] T009 r1: D:\hbstudio-wt\coord\tasks\T009-shell-theme-spike\brief.md를 읽고 수행

> [dev-b] T009 추가 제약: D:\hbstudio-wt\coord\tasks\T009-shell-theme-spike\constraint-1.md를 읽고 지금 작업에 적용

### 매니저의 추가 제약

`constraint-1.md`를 작업 중 읽고 r1에 적용했다. 다른 프로세스의 창 열거·상태 읽기,
T007 native.rs의 가림 판정 재사용, 개발 중 다른 창 목록·제목 출력을 금지한다.
프로그램은 자기 창 상태만 기록하고 가리지 않은 상태의 관찰은 사용자 점검표에 둔다.
기존에 관련 코드를 넣지 않아 삭제한 것은 없다. Instruction-Rev는 기준 AGENTS의 6이며
추가 제약은 이 별도 파일로 준수했다.
