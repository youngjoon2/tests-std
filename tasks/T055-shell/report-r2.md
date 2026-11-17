# T055 r2 보고
- Instruction-Rev: 10
- task: T055-shell | round: 2 | status: done
- branch: task/T055-shell | commit: ffab4b3b65677b143b9dc82ec1af5e29be51e8c0 | gate: PASS

## 변경 요약

`hbs_shell`을 만들고 `hbstudio`에 조립했다. 앱이 그리는 제목 표시줄, 다섯 고정 영역,
키트 분할 막대와 탭, 수평 스크롤 상태 표시줄, 등록 메뉴, 고정 키맵을 제공한다.
제품에는 패널을 등록하지 않아 각 열린 영역에 `패널 없음`이 보이고 메뉴에는 `종료`만 있다.
패널·상태 항목·메뉴 항목은 조립부가 등록한다. 셸은 그 내용의 의미를 모른다.

v2의 허용대로 키트에 `FocusRegion`을 더했다. r1의 두 실패 시험은 요구를 유지하면서
새 접점으로 통과한다. 기존 창 단위 포커스 API는 그대로이며 셸에 Tab 처리기를 만들지 않았다.
창 배치 상태는 판이 있는 값, 준비 함수, 바뀜 알림까지 제공한다. 파일 IO는 없다.

r1 중간 커밋 `5291dd1942c99dd2c19df0ca8a213341476e1798` 위에서 이어 갔고 다시 쓰지 않았다.
최종 gate는 format·clippy·전체 시험·의존·라이선스·경로 검사를 통과했다.
실제 앱 실행, 데스크톱 입력 합성, 화면·창 목록 읽기는 하지 않았다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 아래 `cargo tree` 원문. 일반 직접 의존은 gpui, hbs_ui. gate 구조 검사 통과 |
| 2 | `rg`로 셸 소스 전체와 접점 4 문서에서 지정한 도메인 낱말을 검색해 일치 0개. 공개 표면은 불투명 view와 등록 콜백 |
| 3 | `Region::ALL`, `Layout`; `tabs_registration_notifications_and_state_roundtrip`의 서로 다른 다섯 영역 등록. 이동 API 없음 |
| 4 | `compression_hides_right_before_left_and_preserves_preferences`, `separators_drag_preferences_and_reopen_without_losing_them`, `region_keys_recover_hidden_focus_and_reveal_status_items`. 열린 값과 선호 rem은 임시 숨김 때 유지, 닫힘은 확대해도 유지 |
| 5 | `layout_covers_sizes_fonts_and_all_open_combinations`: UI 12/16/24 × 폭 400/640/800/1000/1280 × 높이 320/600/800 × 32개 열림 조합 = 1,440개. 겹침·양수 크기·영역 최소·범위 안 배치 또는 너무 작음 단정. GPUI paint 경계도 세 글꼴에서 계산 결과와 비교 |
| 6 | `separators_drag_preferences_and_reopen_without_losing_them`: 네 막대 모두 가짜 down/move/up 두 단계 이동으로 선호 크기 변화와 계속되는 끌기 확인. close/reopen 보존 |
| 7 | `tabs_registration_notifications_and_state_roundtrip`: 중앙 12개·하단 2개, 실제 클릭·End 키로 탭 변경, ID와 알림, 새 셸의 왕복 상태·활성 view 단정. 첫 탭도 ID로 내줌 |
| 8 | `painted_geometry_title_activation_and_native_hit_areas`: canvas가 기록한 끌기·세 버튼 경계 비중첩. 가짜 활성/비활성 전환의 토큰과 painted quad 확인. `set_title`의 두 선택적 이름, 최초 빈 값 |
| 9 | `region_keys_recover_hidden_focus_and_reveal_status_items`: 영역 버튼 다섯을 Tab으로 찾아 Enter로 닫음. 가로 스크롤 offset과 보이는 경계, 별도 등록 상태 항목의 포커스·노출, 포커스 유지한 채 창 축소 후 노출 단정. 문구는 열림/닫힘/공간 부족, 아이콘 병용 |
| 10 | `reserved_keys_menu_and_empty_state_are_real_events`: 키트 메뉴 Tab/Shift+Tab/Escape와 복귀, 선택 콜백 1회. 영역 이동은 메뉴를 닫고 이동. 조립부의 종료 등록, 접점 문서의 전체 구성 제안 |
| 11 | `fixed_keymap_cannot_bind_reserved_keys` 및 예약 키 다섯의 GPUI 키 사건 시험. KEYMAP 한 곳, F10 메뉴 동작 없음 |
| 12 | `crates/hbstudio/tests/region_focus.rs` 3개: 양 방향 경계 순환, 동적 제거·빈 영역·다시 추가. 셸 시험: 탭 넘김 부품을 포함한 순환, 영역 이동, 숨김 복귀, 닫힌 중앙으로 복원할 때 시작 포커스, 포커스 quad |
| 13 | `restore_roundtrip_rejects_bad_values_and_recovers_offscreen_placement`, 탭 왕복 및 오류 표시 시험. 최대화 옵션의 원래 bounds, 창 축소 후 내주는 width, 알림 값 확인. 모르는 판·잘못된 수·최소/상한 위반 원인과 원래 값 보존. 실제 최대화와 스냅은 사용자 점검 |
| 14 | `Panel::new`의 불투명 생성 함수와 등록 한 줄. 가짜 패널 fixture는 셸의 시험 파일 안에만 있음. 다른 패널 조회 통로 없음 |
| 15 | `hbstudio::initialize`는 기본 system/16/15로 모양 객체를 만들고 셸 조립. T049의 마지막 창/다른 창 남음 두 시험 통과 |
| 16 | `docs/interfaces/hbs_shell.md`: 공개 표면, 순서, rem 치수와 축소 정책, 판 1 상태, 접점 4.4 대조, 호출자가 가정하면 안 되는 것 |
| 17 | 아래 사용자 확인 필요 점검표 |
| 18 | 아래 gate 전체 시간·시험 수·시간, 출처·라이선스 |
| 19 | 최종 gate PASS, 모든 변경은 v2 허용 경로. 커밋 뒤 작업 트리 깨끗함 |

## 설계 결정과 이유

1. 배치는 고정 크기 배열의 순수 계산이다. 열림과 선호 크기를 입력으로 받고 실제 경계와
   Open/Closed/SpaceLimited를 따로 내준다. render에서 배치를 다시 계산하지 않는다.
   좌우 여분 비례 축소 → 우측 열 숨김 → 좌측 숨김, 높이는 하단·보조 숨김 순서다.
   중앙 최소도 못 담으면 제목·상태 줄을 남기고 `창이 너무 작음`을 보인다.
2. 등록된 view는 한 번 만들고 보이는 활성 view만 붙인다. 중앙·하단은 한 패널이어도 탭,
   나머지는 두 개 이상일 때 탭이다. 상태 행은 작은 고정 장식 영역으로 상한 16개를 두고
   초과를 오류로 거절한다. 많은 내용은 패널의 가상 목록 책임이다. 탭·메뉴는 키트의
   페이지·가상 목록을 쓰고 셸 render 비용은 패널 전체 수와 무관하다.
3. `FocusRegion`은 독립적인 형제 순번, 자식 tab group, 앞뒤 경계 stop으로 현재 프레임의
   보이는 자식을 순환한다. 자식 handle 목록을 복제하지 않는다. 빈 영역은 자체에 머물고
   공간을 차지하지 않는 canvas 테두리로 포커스를 드러낸다. 메뉴가 소비한 키는 그대로다.
4. 영역 이동 키는 Ctrl+Alt+Left/Right, 메뉴는 Ctrl+Alt+M으로 제안했다. 예약 키를 쓰지 않는다.
   숨는 영역의 포커스는 보이는 중앙, 없으면 상태 줄로 보낸다. 처음 복원할 때도 동일하다.
   상태 줄은 포커스 알림으로 해당 항목을 드러내며, 창·글꼴 변경으로 이미 포커스가 있는
   항목이 가려지면 그려진 경계로 확인해 필요한 다음 프레임만 요청한다. 타이머·폴링 없음.
5. 분할 막대는 실제 압축 폭이 아니라 선호 rem 좌표로 작동한다. 끄는 막대의 좌표계는
   끌기 도중 유지한다. 따라서 연속 이동이 취소되지 않으며, 압축 상태의 화면 이동량은
   포인터 delta와 다를 수 있다. 선호 크기의 65,536rem 상한은 f32 정밀도 계약으로 문서화했다.
6. 상태 복원은 창을 열기 전에 `PreparedLayout`으로 검증하고 `WindowOptions`와 셸에 함께 준다.
   원래 오류 값은 호출자에게 돌려주고 화면에도 복원 오류/기본 배치를 표시한다.
   화면에 완전히 들어가지 않는 창은 첫 사용 가능한 화면에 맞춰 가운데로 옮기며 요청값과
   적용값을 함께 알린다. 현재 화면에 native 최소도 들어가지 않으면 오류다.
7. 활성 탭은 등록 순번이 아닌 ID다. 초기 None은 첫 등록물을 고른 뒤 구체적인 ID로 내준다.
   사라진 ID는 보존하고 해당 영역은 `패널 없음`으로 둔다. 임의의 다른 패널로 바꾸지 않는다.
8. 제목의 메뉴·끌기·세 native 버튼은 형제이고, 버튼에 별도 클릭 동작을 겹치지 않았다.
   GPUI의 판정 영역을 쓴 것이며 Windows 스냅·여백·DPI를 가짜 플랫폼 결과로 보증하지 않는다.

## gate 출력

각 셸에서 자기 worktree의 `ops/env.ps1`을 먼저 실행해 Rust 1.98.1 MSVC를 확인했다.
cargo는 순차 실행했고 gate의 `-j 4`를 사용했다. r2의 명령은 다음과 같다.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T055-shell\brief-v2.md
```

| 호출 | 전체 벽시계 시간 | 결과와 조치 |
|---|---:|---|
| r1 첫 gate | 9.0959192초 | 새 시험의 borrow 오류로 실패. r1 보고서 원문 |
| r1 두 번째 gate | 122.7642477초 | 영역 순환 재현 두 시험 실패. r1 보고서 원문 |
| r2 1번째 gate | 4.5435275초 | clippy 실패: GPUI에 없는 focus_within 호출을 고침 |
| r2 2번째 gate | 4.7682319초 | clippy 실패: 선택적 문구의 children 사용과 Focusable trait import를 고침 |
| r2 3번째 gate | 112.5279723초 | tests 실패: 형제 영역의 같은 순번으로 순서가 섞임. 독립된 고유 순번으로 수정 |
| r2 4번째 gate | 4.8173539초 | clippy 실패: 시험 값의 field_reassign_with_default를 구조체 초기화로 수정 |
| r2 5번째 gate | 98.4948822초 | tests 실패: 상태 항목 자식과 토글 순서가 섞임. 등록 상태 항목을 독립 tab group으로 묶음 |
| r2 6번째 gate | 5.1535152초 | clippy 실패: paint probe 정리 뒤 남은 border 참조 제거 |
| r2 7번째 gate | 100.5143577초 | tests 실패: 가짜 창이 비활성이라 상태 버튼의 포커스 알림·스크롤이 없음 |
| r2 8번째 gate | 102.6915542초 | tests 실패: 직전 스크롤 실패의 실제 경계·offset을 추가로 기록해 원인 확인 |
| r2 9번째 gate | 106.9284416초 | PASS: 가짜 창 활성화, 첫 활성 ID와 등록 상태 항목의 노출까지 확인 |
| r2 10번째 gate | 101.9287394초 | PASS: 메뉴 열린 채 영역 이동 및 창 축소 후 현재 포커스 항목 노출 보완 뒤 최종 검증 |

최종 gate의 test result 요약 77개 합계는 **582 통과, 0 실패, 0 무시**다.
각 시험 요약의 시간 합계는 **80.96초**다(컴파일·의존 검사 제외).
전체 gate 벽시계 시간은 **101.9287394초**다. 과거 gate를 통과한 것으로 바꾸지 않았다.

| 시험 묶음 | 수 | 시험 출력 시간 |
|---|---:|---:|
| hbs_shell: 순수 4 + GPUI 7 | 11 | 0.25초 |
| 영역 포커스 회귀 | 3 | 0.02초 |
| 기존 hbs_ui | 28 | 0.05초 |
| 기존 gallery | 1 | 0.07초 |
| hbstudio 마지막 창 계약 | 2 | 0.02초 |

이번 범위의 새 시험은 셸 11개와 영역 포커스 3개다. 수천 항목이나 실제 GUI를 띄우는
시험을 추가하지 않았다. 로그와 시간 기록은 자기 worktree의 `target/t055-r2-gate-*`에 있다.
검증 후 `git diff --cached --check`도 통과했다.

최종 gate의 마지막 요약부(원문):

```text
Doc-tests hbs_ui

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 12 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-3c0e717b98d442f4845b62f90b9a925f.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 22 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

이번 회차의 앞선 실패 부분도 보존한다. 사용자 프로필의 cargo 캐시 접두어만
`<cargo git checkout>`으로 치환했다. 수정 이유는 시간 표에 적었다.
r1의 두 gate 원문은 이미 전달한 `report-r1.md`에 있다.

### r2 1번째 gate 실패 부분

```text
error[E0599]: no method named `focus_within` found for struct `gpui::Stateful<E>` in the current scope
  --> crates\hbs_ui\src\focus.rs:92:14
   |
83 | /         div()
84 | |             .id(id)
85 | |             .track_focus(&self.focus)
86 | |             .tab_group()
...  |
91 | |             .border_color(style.theme.color(Token::BorderTransparent))
92 | |             .focus_within(move |s| s.border_color(style.theme.color(Token::BorderFocused)))
   | |             -^^^^^^^^^^^^ method not found in `gpui::Stateful<gpui::Div>`
   | |_____________|
   |

For more information about this error, try `rustc --explain E0599`.
error: could not compile `hbs_ui` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_ui` (lib test) due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
```

### r2 2번째 gate 실패 부분

```text
error[E0277]: the trait bound `std::option::Option<gpui::SharedString>: gpui::IntoElement` is not satisfied
   --> crates\hbs_shell\src\shell.rs:522:24
    |
522 |                 .child(self.restore_message.clone())
    |                  ----- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `gpui::IntoElement` is not implemented for `std::op
tion::Option<gpui::SharedString>`
    |                  |
    |                  required by a bound introduced by this call
    |
    = help: the following other types implement trait `gpui::IntoElement`:
              &'static str
              gpui::Anchored
              gpui::AnimationElement<E>
              gpui::AnyElement
              gpui::AnyView
              gpui::Canvas<T>
              gpui::ContainerQuery
              gpui::Deferred
            and 20 others
note: required by a bound in `gpui::ParentElement::child`
   --> <cargo git checkout>\zed-a70e2ad075855582\e8bc16a\crates\gpui\src\element.rs:194:36
    |
194 |     fn child(mut self, child: impl IntoElement) -> Self
    |                                    ^^^^^^^^^^^ required by this bound in `ParentElement::child`

error[E0599]: no method named `focus_handle` found for struct `gpui::Entity<hbs_ui::split::Splitter>` in the current sc
ope
   --> crates\hbs_shell\src\shell.rs:393:47
    |
393 |                 let focus = self.splitters[i].focus_handle(cx);
    |                                               ^^^^^^^^^^^^ method not found in `gpui::Entity<hbs_ui::split::Split
ter>`
    |
   ::: <cargo git checkout>\zed-a70e2ad075855582\e8bc16a\crates\gpui\src\window.rs:715:8
    |
715 |     fn focus_handle(&self, cx: &App) -> FocusHandle;
    |        ------------ the method is available for `gpui::Entity<hbs_ui::split::Splitter>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `Focusable` which provides `focus_handle` is implemented but not in scope; perhaps you want to import it
    |
  3 + use gpui::Focusable;
    |

Some errors have detailed explanations: E0277, E0599.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `hbs_shell` (lib) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_shell` (lib test) due to 2 previous errors
[gate] FAIL [clippy]: cargo failed (exit 101)
```

### r2 3번째 gate 실패 부분

```text
failures:

---- tab_wraps_inside_the_current_region stdout ----

thread 'tab_wraps_inside_the_current_region' (77744) panicked at crates\hbstudio\tests\region_focus.rs:90:5:
assertion `left == right` failed: T055 #12: A2 -> A1; Tab must not enter region B
  left: Some(2)
 right: Some(0)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- shift_tab_wraps_inside_the_current_region stdout ----

thread 'shift_tab_wraps_inside_the_current_region' (52620) panicked at crates\hbstudio\tests\region_focus.rs:112:5:
assertion `left == right` failed: T055 #12: A1 -> A2; Shift+Tab must not enter region B
  left: None
 right: Some(1)


failures:
    shift_tab_wraps_inside_the_current_region
    tab_wraps_inside_the_current_region

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

error: test failed, to rerun pass `-p hbstudio --test region_focus`
[gate] FAIL [tests]: cargo failed (exit 101)
```

### r2 4번째 gate 실패 부분

```text
error: field assignment outside of initializer for an instance created with Default::default()
   --> crates\hbs_shell\src\shell_tests.rs:339:5
    |
339 |     bad.version = 10;
    |     ^^^^^^^^^^^^^^^^^
    |
note: consider initializing the variable with `state::LayoutState { version: 10, ..Default::default() }` and removing r
elevant reassignments
   --> crates\hbs_shell\src\shell_tests.rs:338:5
    |
338 |     let mut bad = LayoutState::default();
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#field_reassign
_with_default
    = note: `-D clippy::field-reassign-with-default` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::field_reassign_with_default)]`

error: could not compile `hbs_shell` (lib test) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

### r2 5번째 gate 실패 부분

```text
failures:

---- shell::tests::region_keys_recover_hidden_focus_and_reveal_status_items stdout ----

thread 'shell::tests::region_keys_recover_hidden_focus_and_reveal_status_items' (54064) panicked at crates\hbs_shell\src\shell_tests.rs:275:9:
assertion failed: s.toggles[4].is_focused(w)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    shell::tests::region_keys_recover_hidden_focus_and_reveal_status_items

test result: FAILED. 9 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s

error: test failed, to rerun pass `-p hbs_shell --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

### r2 6번째 gate 실패 부분

```text
error[E0425]: cannot find value `border` in this scope
   --> crates\hbs_shell\src\shell.rs:713:38
    |
713 |             let rect = Rect::from(if border {
    |                                      ^^^^^^ not found in this scope

For more information about this error, try `rustc --explain E0425`.
error: could not compile `hbs_shell` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_shell` (lib test) due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
```

### r2 7번째 gate 실패 부분

```text
failures:

---- shell::tests::region_keys_recover_hidden_focus_and_reveal_status_items stdout ----

thread 'shell::tests::region_keys_recover_hidden_focus_and_reveal_status_items' (79140) panicked at crates\hbs_shell\src\shell_tests.rs:276:9:
assertion failed: s.status_scroll.offset().x < px(0.)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    shell::tests::region_keys_recover_hidden_focus_and_reveal_status_items

test result: FAILED. 9 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s

error: test failed, to rerun pass `-p hbs_shell --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

### r2 8번째 gate 실패 부분

```text
failures:

---- shell::tests::region_keys_recover_hidden_focus_and_reveal_status_items stdout ----

thread 'shell::tests::region_keys_recover_hidden_focus_and_reveal_status_items' (50324) panicked at crates\hbs_shell\src\shell_tests.rs:276:9:
offset Point { x: 0px, y: 0px }; max Point { x: 287px, y: 0px }; viewport Bounds { origin: Point { x: 0px, y: 288px }, size: Size { 400px × 32px } }; item Some(Bounds { origin: Point { x: 507.5px, y: 288px }, size: Size { 134px × 32px } })
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    shell::tests::region_keys_recover_hidden_focus_and_reveal_status_items

test result: FAILED. 10 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s

error: test failed, to rerun pass `-p hbs_shell --lib`
[gate] FAIL [tests]: cargo failed (exit 101)
```

## 접점

- 접점 3 추가: `hbs_ui::FocusRegion`, `docs/interfaces/hbs_ui.md`의 T055 추가 절.
  기존 T054 표면은 삭제·변경하지 않았다. 상대 담당자가 쓸 동적 두 영역 fixture는
  `crates/hbstudio/tests/region_focus.rs`다.
- 접점 4 첫 제안: `crates/hbs_shell/src/lib.rs`의 컴파일되는 표면과
  `docs/interfaces/hbs_shell.md`. 등록·탭·상태·키보드 통합 fixture는
  `crates/hbs_shell/src/shell_tests.rs`, 순수 상태·배치 fixture는 `src/tests.rs`다.
- 상태 파일 작업은 `LayoutState`, `PreparedLayout`, `LayoutChanged`를 사용하면 된다.
  직렬화 형식, 파일 위치, 저장 타이밍·오류 정책은 이번에 정하지 않았다.

## 지시서와 다른 점, 남은 것

v2 머리말의 r2/report-r2 지정과 v2의 허용 경로를 따랐다. 끝의 보고 절에는 r1 명령이
남아 있지만 이번 gate는 v2를 입력으로 썼다. 그 밖의 범위 차이는 없다.
실제 창 조작·외관은 아래 점검만 남아 있고, 자동 시험을 사용자 관찰로 간주하지 않는다.
이번 회차에 실제 앱이나 release 빌드를 띄우지 않았다. 제품용 자리표시 뷰 모듈은 없다.

### 사용자 확인 필요 점검표

자기 worktree에서 사용자가 직접 실행할 명령:

```powershell
& .\target\debug\hbstudio.exe
```

gate가 만든 debug 바이너리다. release의 콘솔 억제 속성은 T049 그대로이나 이번에
release 산출물을 새로 만들거나 관찰하지 않았다. 현재 앱의 모양 입력은 system/16/15로
고정이다. UI12/24 실화면 점검은 해당 값을 전달하는 후속 조립/설정 작업에서 수행해야
하며 이번에는 창 없는 계산·그리기 시험으로 확인했다. OS 설정을 자동으로 바꾸지 않았다.

| 확인할 것 | 상태 |
|---|---|
| 제목 끌기, 두 번 클릭 최대화·복원 | 사용자 확인 필요 |
| 끌기 스냅 및 최대화 버튼의 스냅 레이아웃 | 사용자 확인 필요 |
| 네 변·모서리 크기 조절, 최대화 뒤 가장자리·내용 잘림 | 사용자 확인 필요 |
| 최소화·최대화·닫기 버튼, 마지막 창 닫기 종료 | 사용자 확인 필요 |
| Alt+Space 시스템 메뉴 | 사용자 확인 필요 |
| 좁은 창에서 임시 숨김→확대 복원, 직접 닫은 영역 유지 | 사용자 확인 필요 |
| UI16의 외관·가독성, UI12/24 외관(위 조건) | 사용자 확인 필요 |
| 좁은 상태 줄의 수평 스크롤, Tab으로 찾아간 버튼과 영역 테두리 | 사용자 확인 필요 |
| 메뉴 열기·Escape·종료, 창 비활성 제목색 | 사용자 확인 필요 |
| 첫 화면 깜빡임 | 사용자 확인 필요 |
| 높은 DPI, 서로 다른 배율 화면 사이 이동 | 사용자 확인 필요 |

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

승인된 새 워크스페이스 패키지 `hbs_shell`, 일반 gpui/hbs_ui 및 dev gpui test-support,
`hbstudio`의 hbs_shell/hbs_ui 연결만 있다. 새 외부 패키지·버전 변경은 없다.

```text
hbs_shell v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_shell)
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
└── hbs_ui v0.1.0 (D:\hbstudio-wt\dev-a\crates\hbs_ui)
```

- GPUI 출처: <https://github.com/zed-industries/zed>,
  `e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0.
  공개 창·포커스·스크롤·paint·시험 API를 참고했다. 구체 파일은
  `crates/hbs_shell/NOTICE.md`, 키트와 앱의 NOTICE 및 머리 주석에 적었다.
  Apache 전문은 shell의 `LICENSE-GPUI-APACHE`와 기존 키트·앱의 라이선스 파일에 보존했다.
- T009의 배치 정책·치수와 native 판정 설계는 보고서에서 가져왔다.
  브랜치 `task/T009-shell-theme-spike`, 커밋 `e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8`.
  이번 셸에 스파이크 소스를 복사하지 않았다. 계산·등록·상태·시험 구현은 직접 작성했다.
- 색·Lucide 아이콘·위젯은 기존 hbs_ui를 사용하며 해당 NOTICE가 적용된다.
  새 테마·아이콘·글꼴 자산은 없다. GPL 크레이트의 소스를 열거나 옮기지 않았다.

## "연동 미검증"으로 둔 가정

없음. 외부 도구·장비의 의미나 계약을 추가하지 않았다.

## 매니저에게 요청

새 의존성·범위 확대 요청은 없다. 접점 4와 접점 3의 추가 표면을 리뷰해 확정해 달라.
실제 Windows 조작은 위 점검표의 사용자 확인이 필요하다.

## 사용자 지시

> [dev-a] T055 r2: D:\hbstudio-wt\coord\tasks\T055-shell\brief-v2.md를 읽고 수행

> [dev-a] T055 r2: D:\hbstudio-wt\coord\tasks\T055-shell\note-r2-report-path.md를 읽고 보고서만 고친다
