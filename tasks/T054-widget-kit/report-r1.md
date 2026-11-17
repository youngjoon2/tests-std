# T054 r1 보고
- Instruction-Rev: 10
- task: T054-widget-kit | round: 1 | status: done
- branch: task/T054-widget-kit | commit: d731068793135ceba09ab7a50943dd0fa7a2275f | gate: PASS

## 변경 요약

지정 기준 `9e22b2fa153b2bc16cc60adb830f0865f64409f7`에서 새 브랜치를 만들었다.
`hbs_ui`와 접점 3 설명 문서, 사용자용 gallery example을 추가했다. 제품 조립 파일은
고치지 않았다. 커밋 경로 36개는 모두 지시서의 허용 범위다.

- One Dark/Light 전체 제공 토큰 105종, null·누락·Dark 전용을 구분하는 optional 토큰.
- 검증된 두 글꼴 크기와 rem 치수, upstream Lucide SVG 13개.
- 버튼·아이콘 버튼, 포커스·탭 순서·복귀, 원문 툴팁, 한글 음절을 보존하는 말줄임.
- 고정 높이 가상 목록, 마우스·키보드 분할 막대, 탭 페이지, 떠 있는 가상 메뉴.
- 새 시험 29개(라이브러리 28 + example의 창 없는 조합 시험 1). 최종 gate 전체 537개 통과.
- release 견본을 빌드했다. 실제 창을 띄우거나 화면·창 목록을 읽거나 입력을 합성하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 아래 cargo tree 원문. normal은 gpui 하나, dev는 gpui/test-support와 gpui_platform. gate 구조·라이선스 PASS |
| 2 | `docs/interfaces/hbs_ui.md`와 공개 타입·함수는 일반 부품 어휘다. 설명 문서에서 지시서의 금지 도메인 낱말 검색 0건 |
| 3 | `theme::tests::every_color_matches_the_independent_ux_table_in_both_themes`가 `ux.md` 9절의 독립 표를 읽어 105종 × 두 테마를 대조. `missing_values_remain_absent_and_dark_only_values_stay_dark_only`, `explicit_modes_ignore_os_and_system_tracks_all_appearances`. 실제 OS 알림 변경은 아래 사용자 확인 |
| 4 | `metrics::tests::*`, `actual_bounds_scale_at_12_16_24_while_border_stays_one_dip`, `hit_area_scales_at_font_bounds_while_visible_line_stays_one_dip`. 12/16/24에서 버튼·여백·아이콘·분할 표적의 실제 bounds와 1 DIP 선. `content_font_extremes_fit_independently_of_ui_row_scale`은 UI12/내용24와 UI24/내용12. 범위 밖 FontSize는 요청값을 가진 오류 |
| 5 | `icons::tests::all_lucide_bytes_match_the_pinned_upstream_release`의 원본 byte length/FNV-1a, T009 upstream 감사 SHA-256 재대조. `Icon::draw`는 Token만 받음. `StatusLabel`의 private 필드와 필수 Icon, 빈 문구 거부 시험 |
| 6 | `one_and_fifty_thousand_rows_construct_only_viewport_plus_measurements`: count 1/50,000, 처음·가운데·끝에서 240 DIP viewport의 생성 수 ≤ 실제 paint 행 수+4 및 ≤12. `keyboard_movement_and_pointer_selection_reveal_real_rows`, `empty_and_removed_rows_have_no_invented_selection`, `appearance_changes_keep_distant_selection_inside_the_new_viewport` |
| 7 | `buttons_and_icon_buttons_activate_by_pointer_enter_space_but_disabled_do_not`, `tab_order_shift_tab_focus_border_and_hidden_subtree_recovery`. 실제 GPUI 가짜 포인터·키 사건과 focus quad 색 대조 |
| 8 | `tooltip_keeps_full_mixed_name_and_repaints_when_theme_changes`는 실제 열린 툴팁이 받은 전체 문구와 두 테마 quad를 확인. `actual_elision_preserves_complete_korean_syllables_and_token_text_style`은 폭 6개에서 실제 paint 문자열·색·글꼴·경계를 기록. `every_byte_cut_preserves_nfc_nfd_and_common_combining_sequences`는 NFC/NFD 한글 경계를 모든 바이트 절단점에서 확인 |
| 9 | `dragging_and_keys_resize_both_regions_and_respect_minima`: 두 영역에 변경 사건을 적용한 실제 bounds, 포인터 move/up, 양 끝 최소값, 방향키·Home·End. 표적 rem/선 1 DIP 별도 시험. 비유한·음수·최소값 위반은 명시 오류 |
| 10 | `tabs_page_click_keys_and_shrinking_keep_selection_visible`, `hiding_overflow_controls_returns_their_focus_to_the_strip`, `tabs_empty_replacement_and_bad_index_are_explicit`. 128개 이름 중 보이는 페이지만 구성. 닫기 기능은 이번 표면에 없음 |
| 11 | `menu_dismissal_restores_focus_and_paints_above_a_later_sibling`: 나중 형제 요소와 겹쳐 그리기 순서·click 차단, Escape·바깥 클릭·버튼 오른쪽 끝 재클릭 및 포커스 복귀. `menu_navigation_skips_disabled_rows_and_keeps_distant_active_row_visible`는 128개 중 생성 ≤11. 작은 창의 마지막 행 노출·열린 버튼 위치 이동 보정 회귀도 통과 |
| 12 | `docs/interfaces/hbs_ui.md`: 표면, 전체 토큰 묶음, 요소 대응, 치수, 글꼴·아이콘 출처, 키 규칙, 보장 대조·가정 금지·IME U1b 경계. 컴파일되는 전체 조합 fixture는 `examples/gallery.rs` |
| 13 | 아래 사용자 점검표. release example 빌드만 수행 |
| 14 | 아래 회차별 gate 시간. 최종 라이브러리 28개 0.05초, example 1개 0.07초, 전체 537개. Cargo가 출력한 시험 실행 시간 합계 77.01초; 병렬 시험을 포함하는 벽시계 구간들의 합이며 CPU 시간이나 UI 성능 측정값이 아님 |
| 15 | 아래 출처와 `crates/hbs_ui/NOTICE.md`, 파일 머리 주석 및 자산 라이선스 전문 |
| 16 | 최종 gate PASS, `git diff --cached --check` PASS, 허용된 36개 경로만 커밋 |

색 리터럴 확인 명령(종료 1, 일치 0건):

```text
rg -n 'rgb\(|rgba\(|hsla\(|Hsla\s*\{|black\(|white\(|\.opacity\(|\.alpha|0x[0-9a-fA-F]{6,8}\b' crates/hbs_ui -g '*.rs' -g '!theme.rs'
```

## 설계 결정과 이유

1. **값과 상태를 분리했다.** `UiAppearance`는 창별 모드·두 글꼴 크기·현재 OS 밝기를
   갖는다. `UiStyle`은 한 번 그릴 때 쓰는 불변 값 묶음이다. appearance 변경은 관찰
   알림과 앱 창 갱신으로 전파한다. 열려 있는 툴팁도 같은 모양 객체를 관찰한다.
   system은 `observe_window_appearance`를 구독하고 폴링하지 않는다.
2. **토큰은 문서 표 전체를 제공한다.** T009의 43종 부분집합에서 이번에는 문서가
   제공한 105종 모두로 넓혔다. 양쪽 값을 필수로 받는 enum/match이며 fallback 조회가
   없다. null·없음은 `OptionalToken`의 `Option`으로 유지한다. Light에 없는 Dark 전용
   값도 다른 값으로 메우지 않는다.
3. **치수는 자체 선택이다.** 2rem 높이, 1rem 아이콘, 0.5rem 여백·분할 표적,
   0.25rem 간격·반경은 T009의 원칙과 이번 부품의 필요로 정했다. 다른 앱의 실측
   치수라고 쓰지 않았다. UI와 내용 크기는 별도 FontSize이며 줄 상자를 1em으로
   명시해 교차 극값에서도 고정 행에 들어간다. 실제 글리프 가독성은 사용자 확인이다.
4. **원문과 그릴 문자열을 나눴다.** 고정 GPUI의 기본 말줄임은 문자 경계이므로
   분해형 한글 초성·중성·종성을 자를 수 있다. 측정된 shaped line에서 접두사를
   고르고 안전한 한글 묶음 경계로 되돌려 말줄임표까지 다시 측정한다. 원문은 툴팁에
   그대로 남긴다. 흔한 결합 부호·variation selector·ZWJ도 보호하지만 Unicode 전체
   grapheme 규약 지원으로 넓혀 주장하지 않는다. 글리프 backend 오류는 원인을
   백그라운드에서 표준 오류로 기록하고 paint 안에서 IO하지 않는다.
5. **큰 데이터는 그릴 때 만들지 않는다.** 일반 목록은 개수와 생성 콜백만 저장한다.
   메뉴의 데이터·활성 인덱스는 교체 시점에 준비하고 실제 행은 uniform_list다.
   탭은 부모 폭의 페이지 범위만 만든다. 목록·메뉴의 선택은 글꼴 크기 변경 뒤에도
   새 행 높이에 맞춰 노출된다. 가변 높이 목록은 포함하지 않는다.
6. **상태가 필요한 부품은 entity다.** 목록·분할·탭·메뉴가 선택/크기 사건을 낸다.
   셸은 사건으로 내용과 두 영역 크기를 바꾼다. 키트에 패널 등록·고정 영역·창 배치
   저장을 넣지 않았다. 분할의 총 크기는 표적 폭을 뺀 두 영역의 합이고 rem 단위다.
7. **포커스는 실제 보이는 경로로 돌아간다.** 버튼은 명시적 tab_index를 사용한다.
   탭은 단일 roving focus, 숨긴 넘김 버튼은 막대로 복귀한다. 메뉴는 모든 닫기에서
   버튼으로 복귀한다. 호출자가 하위 트리를 숨길 때 쓸 helper도 제공한다.
8. **메뉴는 레이어 성질 자체를 시험한다.** 루트의 마지막 자식 여부로 통과하지 않도록
   뒤의 형제 요소가 팝업과 겹치는 fixture를 썼다. 작은 창에서는 팝업의 폭·높이를
   줄이고 활성 행을 다시 노출한다. 열린 버튼의 위치가 바뀌면 보정 프레임을 한 번
   예약하며 안정된 위치에서는 예약하지 않는다.

### 사용자 확인 필요 — 약 8분 30초

개발자는 아래 파일을 빌드만 했다. 화면 관찰·OS 밝기 변경·native 입력의 확인은
하지 않았다. PowerShell에서 사용자가 직접 여는 한 줄:

```powershell
& 'D:\hbstudio-wt\dev-b\target\release\examples\gallery.exe'
```

견본은 설정을 저장하지 않는다. 결과는 `정상 / 문제 / 미확인`과 관찰 내용을 적는다.
각 줄의 실제 시각 확인이 끝나기 전에는 해당 항목을 완료로 보지 않는다.

| # | 할 일과 볼 것 | 시간 | 결과 |
|---|---|---:|---|
| 1 | 견본을 열어 한글·영문 이름과 아이콘 선이 보이는지, 콘솔 창이 함께 뜨는지 확인 | 20초 | 사용자 확인 필요 |
| 2 | light/dark를 바꿔 바탕·탭·버튼·상태 라벨의 색과 구분을 확인 | 35초 | 사용자 확인 필요 |
| 3 | system을 고른 뒤 Windows 앱 밝기를 직접 바꾼다. 테마 이름과 모든 영역이 재시작 없이 바뀌는지 보고 원래 OS 설정으로 복구 | 60초 | 사용자 확인 필요 |
| 4 | UI 14/16/18과 양 끝 12/24를 누른다. 높이·여백·아이콘이 함께 변하며 선이 과하게 굵어지지 않는지 확인 | 40초 | 사용자 확인 필요 |
| 5 | UI12/내용24, UI24/내용12를 고른다. 목록 한글의 상하 잘림·줄 간격·가독성을 본 뒤 UI16/내용15로 복귀 | 35초 | 사용자 확인 필요 |
| 6 | 긴 한글·분해형 한글·English 이름을 보고 폭을 줄인다. 음절이 갈라지지 않고 말줄임표가 보이는지, 포인터를 올리면 전체 문구 툴팁이 창 안에 나오는지 확인 | 40초 | 사용자 확인 필요 |
| 7 | Tab/Shift+Tab 이동과 보이는 포커스, Enter/Space 활성화를 확인. 비활성 버튼이 동작하지 않는지, 목록에 포커스를 둔 채 창을 좁혔다 키워도 키 이동이 이어지는지 확인 | 45초 | 사용자 확인 필요 |
| 8 | 목록의 처음/가운데/끝·위/아래·Home/End와 휠을 써서 선택이 보이는지 확인. 빈 목록 토글은 문구만 보이며 가짜 0번째 선택이 없는지 확인 | 35초 | 사용자 확인 필요 |
| 9 | 분할선을 끌고 방향키·Home/End로 조절한다. 두 영역이 바뀌고 최소 크기에서 멈추며 표적을 잡을 수 있는지 확인 | 35초 | 사용자 확인 필요 |
| 10 | 좌우 버튼으로 탭을 끝까지 넘기고 탭 선택·방향키를 사용한다. 작은 폭에서 긴 이름 툴팁과 포커스를 확인 | 35초 | 사용자 확인 필요 |
| 11 | 메뉴를 열어 뒤 영역 위에 보이는지, 뒤 요소가 눌리지 않는지 확인. Escape·바깥 클릭·버튼 재클릭 뒤 포커스 복귀, End로 마지막 항목 접근, 창 축소 후 항목 노출을 확인 | 55초 | 사용자 확인 필요 |
| 12 | 창을 정상 닫고 견본이 끝나는지 확인 | 15초 | 사용자 확인 필요 |

합계 510초. 실제 환경의 가림, DPI, 글꼴 대체 결과는 자동 시험이 입증하지 않는다.

## gate 출력

각 호출은 dev-b 루트에서 `. .\ops\env.ps1` 성공 뒤 지정된 gate 명령으로 했다.
동시에 cargo를 돌리지 않았고 gate와 release 빌드는 모두 `-j 4`다.

| 호출 | 초 | 결과 |
|---|---:|---|
| 이 작업의 첫 gate (1) | 2.167 | format FAIL: 최초 rustfmt 뒤 테마 match 줄의 재정렬 |
| 그다음 gate (2) | 2.117 | format FAIL: 분담 파일의 마지막 시험 편집이 fmt 뒤 도착. 이후 파일 편집을 모아 순차 검증 |
| 3 | 13.644 | clippy FAIL: 사건 타입 추론, refresh API 이름, 시험의 glob macro import |
| 4 | 4.904 | clippy FAIL: 시험 구독 타입 추론, rem 메서드 이름 경고 |
| 5 | 5.286 | clippy FAIL: expect 인자 호출, 시험 draw 반환값 미처리 |
| 6 | 117.681 | tests FAIL: 새 부품 시험 20/23 통과. 실제 경계 기록 3곳을 수정 |
| 7 | 4.674 | clippy FAIL: debug_selector에 closure 대신 문자열을 전달한 수정 오류 |
| 8 | 96.516 | PASS, 당시 533개. 이후 작은 창·글꼴 변경 회귀와 견본 시험을 추가 |
| 9 | 4.964 | clippy FAIL: 견본 시험의 불필요 import와 test module 위치 |
| 최종 10 | 97.992 | PASS, 537개. 새 시험 29개 포함 |

원본 로그는 worktree의 `target/t054-gate-1.log`~`target/t054-gate-10.log`다.
최종 출력의 마지막 요약부(그대로):

```text
[gate] Architecture: 11 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 36 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

최종 새 시험 출력(그대로):

```text
running 28 tests
test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
running 1 test
test tests::gallery_keeps_list_bounded_at_font_extremes_and_recovers_hidden_focus ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
```

실패 부분의 오류 본문·FAIL 줄(원문 발췌; 사용자 캐시 절대 경로가 붙는 부가 note는 옮기지 않음):

```text
[gate] FAIL [format]: cargo failed (exit 1)
error[E0282]: type annotations needed for `&_`
error[E0599]: no method named `refresh` found for mutable reference `&mut gpui::Context<'_, appearance::UiAppearance>`
error: recursion limit reached while expanding `#[test]`
[gate] FAIL [clippy]: cargo failed (exit 101)
error: method `rem` can be confused for the standard trait method `std::ops::Rem::rem`
error: function call inside of `expect`
error: unused `gpui::ArenaClearNeeded` that must be used

---- split::tests::hit_area_scales_at_font_bounds_while_visible_line_stays_one_dip stdout ----
assertion `left == right` failed
  left: 4px
 right: 6px
---- list::tests::content_font_extremes_fit_independently_of_ui_row_scale stdout ----
assertion failed: text.bottom() <= frame.painted[0].1.bottom()
---- tests::actual_bounds_scale_at_12_16_24_while_border_stays_one_dip stdout ----
assertion `left == right` failed
  left: 0px (scaled)
 right: 2px (scaled)
test result: FAILED. 20 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
[gate] FAIL [tests]: cargo failed (exit 101)

error[E0277]: expected an `FnOnce()` closure, found `&str`
error: unused import: `AppContext`
error: items after a test module
[gate] FAIL [clippy]: cargo failed (exit 101)
```

세 경계 실패는 각각 border를 제외한 내부 canvas를 전체 hit 폭으로 읽은 것,
절대 canvas의 top/left를 지정하지 않아 텍스트 뒤 위치를 읽은 것, 버튼의 fill quad를
border quad로 읽은 것이었다. 실제 GPUI 요소 경계/포커스 border를 별도로 대조하도록
수정했다. 기대값이나 허용 오차를 느슨하게 바꾸지 않았다. 그 밖의 오류도 lint를
끄지 않고 타입·함수 이름·수명·형식을 바로잡았다.

release example 빌드:

```text
cargo build --locked -p hbs_ui --release --example gallery -j 4
    Finished `release` profile [optimized] target(s) in 1m 00s
T054 gallery-build seconds=60.4949914 exit=0
```

산출물은 `target/release/examples/gallery.exe`(12,090,368 bytes)다. 실행하지 않고
PE 헤더를 읽어 subsystem=2(Windows GUI)를 확인했다. SHA-256:
`4901D386D14539DDCD195A06EB531BE5D9D7B72793093711709FA89E7762A1A5`.

## 접점

접점 3의 첫 제안이다. 설명은 `docs/interfaces/hbs_ui.md`, 공개 표면은
`crates/hbs_ui/src/lib.rs`의 재내보내기와 공개 모듈에 있다. 상대 트랙이 사용할 전체
조합 fixture는 `crates/hbs_ui/examples/gallery.rs`다. 같은 파일의 시험은 실제 창 없이
UI/content 극값의 조합과 영역 숨김 후 포커스를 확인한다. `[[example]] test=true`로
기존 gate의 cargo test에 포함했다. 셸이나 다른 모듈의 접점을 바꾸지 않았다.

## 지시서와 다른 점, 남은 것

- 요청 범위의 변경 없음. T009 부분 토큰보다 전체 문서 표를 제공했고, 메뉴도 100개
  제한을 두지 않고 가상화했다. 탭 닫기는 선택 사항이므로 제공하지 않는다.
- 실제 OS appearance 변경 시험은 공개 시험 API만으로 만들지 못했다. 고정 gpui의
  `platform/test/window.rs`에는 `simulate_appearance_change`가 있으나 그 TestWindow를
  얻는 `app/test_context.rs:661`의 `test_window`가 `pub(crate)`다. 모델의 네 appearance
  값과 세 모드 해석, 실제 observer 구독은 구분해 확인했고 OS 변경은 사용자 점검표에 남겼다.
- 실제 Windows의 글자·아이콘·포커스·툴팁 위치·입력 느낌은 사용자 확인 필요다.
  시험 플랫폼의 기하·그리기 기록을 실제 화면과 같다고 주장하지 않는다.
- IME·가변 높이 목록·설정 파일·UI 상태 파일·제목 표시줄·패널 등록은 범위 밖이다.
- 실제 GUI example, 외부 AI 프로세스, 장비, hilbench를 탐색하거나 띄우지 않았다.
  원시 입력은 GPUI TestPlatform의 가짜 사건만 사용했다. 화면·창 목록·다른 창 상태
  도구는 사용하지 않았다. 툴체인을 설치하거나 변경하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

일반 의존 gpui, dev 의존 gpui/test-support·gpui_platform만 추가했다. 모두 기존
workspace 고정 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`을 따른다.
루트 Cargo.toml은 members 한 줄, Cargo.lock은 hbs_ui 항목 8줄만 바뀌었다.
새 외부 패키지·판·patch·rustflags·설정 변수는 없다.

요구한 출력 그대로:

```text
> cargo tree --locked -p hbs_ui -e normal --depth 1
hbs_ui v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_ui)
└── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
> cargo tree --locked -p hbs_ui -e dev --depth 1
hbs_ui v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_ui)
[dev-dependencies]
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
└── gpui_platform v0.1.0 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
```

| 가져온 것 | 출처·조건·고지 |
|---|---|
| 버튼·포커스·툴팁·시험의 원시 API 패턴, Lucide 자산 | `task/T009-shell-theme-spike`, `e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8`, `spikes/shell/src/{shell,shell_tests,icons}.rs`, `spikes/shell/assets/lucide/`. 파일 머리와 NOTICE에 경로·원래 gpui 출처 명시 |
| uniform_list 선택의 근거 | `task/T007-list-spike`, `ede7cb10c0ab559571d22b44e057f4f38ef8c34c`의 결론. 구현 코드는 복사하지 않음 |
| gpui API/예제 변형 | `https://github.com/zed-industries/zed`, 위 고정 전체 커밋. `tab_stop`, `popover`, `hello_world`, `on_window_close_quit` 예제 및 `elements/{div,canvas,text,svg,anchored,uniform_list}`, `text_system/line`, `window`, `app/{context,test_context}`의 공개 API. 모두 Apache-2.0. 파일별 표 `crates/hbs_ui/NOTICE.md`, 전문 `assets/LICENSE-GPUI-APACHE` |
| One 색 값 | `ux.md` 9절에서 값만 옮김. 원출처 같은 고정 커밋 `assets/themes/one/one.json`, MIT `Copyright (c) 2014 GitHub Inc.`. 전문 `assets/LICENSE-ONE-MIT` |
| Lucide 13 SVG | upstream 0.577.0의 변경 없는 바이트. T009 감사 SHA-256와 일치, 파일 목록·원출처 URL·해시 `NOTICE.md`. ISC 및 Feather MIT(`Copyright (c) 2013-present Cole Bemis`, pinned 전문 표기는 2013-2026), `assets/lucide/LICENSE` |

GPL 크레이트의 소스나 Zed 아이콘 폴더를 열어 옮기지 않았다. 외부 다운로드는 새로
하지 않고 승인된 기존 자산 바이트와 cargo 캐시를 사용했다. 글꼴 파일은 번들하지 않았다.

## "연동 미검증"으로 둔 가정

없음. hilbench에 관한 접점이나 의미를 구현하지 않았다. OS/글꼴/실제 화면의 미확인은
위 사용자 점검으로 남겼다.

## 매니저에게 요청

접점 3과 위젯 키트 제안을 리뷰해 달라. 위 사용자 점검표로 실제 Windows 외관·동작을
확인받아 달라. 새 의존성 승인이나 다른 모듈의 접점 변경 요청은 없다.

## 사용자 지시

> [dev-b] T054 r1: D:\hbstudio-wt\coord\tasks\T054-widget-kit\brief.md를 읽고 수행
