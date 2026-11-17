# T068 r1 보고
- Instruction-Rev: 10
- task: T068-kit-combobox | round: 1 | status: done
- branch: task/T068-kit-combobox | commit: ba2a20f1d3898be7e4eeefe361a459666b7911aa | gate: PASS

## 변경 요약

- 일반 `ComboBox`와 후보·사건·오류·그리기 관측 표면을 추가했다. 입력은 기존 `TextInput` 하나가 맡고, 후보는 호출자가 공급한다.
- 키보드 강조와 포커스를 분리했다. 입력창에 포커스를 유지하며 조합·이전 대기 키를 native 경로로 통과시킨다.
- 확정 값에 묶인 후보, 잘못된 범위의 원자적 거절, 비활성 건너뛰기, 가상 목록·겹쳐 그리기·rem 치수를 구현했다.
- 키트 견본에 일반 한글·영문 과일 200개와 호출자 검색 함수를 추가했다. 접점 문서는 기존 절을 유지하고 T068 절만 덧붙였다.

## 수용 기준별 근거

새 시험은 `crates/hbs_ui/src/combobox_tests.rs`다. 아래 이름에서 공통 모듈 접두부 `combobox::tests::`는 생략했다.

| 기준 | 근거 |
|---|---|
| 1 경계 | 일반 의존 gpui 하나 유지. 매니페스트·lock·다른 패키지 변경 없음. 새 표면은 일반 입력·후보 이름만 사용 |
| 2 기존 계약 | Menu·VirtualList·키 보호 목록 변경 없음. TextInput의 기존 공개 서명 변경 없음. 기존 시험 기대값 유지, 견본의 숨김 포커스 순회에 새 부품만 추가 |
| 3 조합 | `composition_guard_keeps_native_route_highlight_and_events_unchanged`; 입력 handler로 한글 조합을 만들고 여섯 키의 native 전파·값·조합·강조·사건 불변 및 확정 후 첫 Up 확인. 아래 변이 확인 |
| 4 이전 대기 | `pending_handoff_ignores_keys_even_after_native_result_clears_composition`, `pending_handoff_without_native_result_commits_once_and_closes` |
| 5 키 동작 | `arrows_skip_disabled_rows_stop_at_edges_and_selection_keeps_input_value`, `pages_move_a_visible_page_and_skip_a_disabled_destination`, `first_escape_only_dismisses_then_cancel_is_forwarded_and_tab_traverses`, `editing_keys_still_edit_unicode_without_moving_candidate_highlight` |
| 6 입력 포커스 | 키보드·마우스 시험의 `assert_input_focus`: ComboBox와 TextInput handle 동일성·focused 단정 |
| 7 자동 선택 없음 | `opening_never_highlights_or_substitutes_even_one_equal_candidate` |
| 8 늦은 후보 | `late_batches_never_appear_as_current_and_empty_is_distinct_from_searching`; A→B→A와 큐 지연은 `returning_to_an_earlier_value_needs_a_fresh_batch_and_queued_changes_keep_latest_batch` |
| 9 후보 내용·범위 | `painted_rows_include_detail_reason_and_non_color_match_decoration`, `invalid_mixed_unicode_ranges_are_atomic_and_explain_the_cause` |
| 10 마우스 | `hover_does_not_move_keyboard_highlight_and_click_retains_input_focus`, `popup_paints_after_later_sibling_and_occludes_inside_and_outside_clicks`; 묶음 교체 중 클릭은 `replacing_batch_between_pointer_press_and_release_never_picks_the_new_row` |
| 11 선택 사건·값 | 선택 사건의 index/id, 원래 입력값, 닫힘을 키보드·마우스 시험에서 함께 단정 |
| 12 비용·행 노출 | `one_and_fifty_thousand_candidates_build_only_visible_rows_and_reveal_the_last`: 1/50,000 후보에서 프레임당 생성 ≤10, 실제 그린 행+측정 상수 이내, 마지막 행 전체 노출 |
| 13 겹침·위로 열림·폭 | overlay 시험의 painted_quads 순서·아래 형제 클릭 계수 0, geometry 시험의 위쪽 경계·입력 폭 이상 단정 |
| 14 크기 | `geometry_scales_with_fonts_uses_both_themes_and_opens_above_when_needed`: Light/Dark, 12/16/24에서 실제 행·label 경계·viewport로 3.5/0.5/21rem 확인 |
| 15 접점 | `docs/interfaces/hbs_ui.md` T068 절: 표면·사용 순서·키 표·조합·늦은 후보·비용·4.3 대조·금지 가정 |
| 16 사용자 점검 | 아래 10분 점검표. 실행 파일은 빌드만 했고 띄우지 않음 |
| 17 시험 수·시간·출처 | 아래 gate 및 출처 절 |
| 18 gate·수정 범위 | gate PASS, 변경 경로는 허용된 7개 파일만 |

`blur_and_disabling_close_without_reopening_from_composition_commit`과 `deactivation_does_not_reopen_a_popup_when_preedit_is_committed`는 포커스 이탈·비활성화가 조합을 확정하며 내는 Changed 때문에 목록이 다시 열리지 않음을 추가로 검증한다.

## 설계 결정과 이유

### 키와 사건

Enter/Escape는 TextInput의 Confirmed/Cancelled를 구독해서 해석한다. ↑↓/PageUp/PageDown/Tab은 ComboBox를 감싼 요소의 키 리스너가 받는다. 앱 action이나 키 바인딩은 추가하지 않았다. T058 보호 목록·등록 순서는 그대로다.

리스너 맨 앞에서 TextInput의 crate 내부 `blocks_composite_keys()`를 읽는다. 조합뿐 아니라 `pending`도 확인하므로 native 확정 결과 뒤 조합 표식만 사라진 이전 대기 구간도 보호된다. 이때 키 전파를 끊지 않는다. Tab은 비조합일 때 목록만 닫고 기존 영역 순환으로 전파한다.

### 후보의 현재성·범위·선택

공급된 확정 문자열을 현재 값과 비교하여 다르면 `Ok(false)`로 채택하지 않는다. 채택한 후보는 입력 값의 내부 버전에 연결한다. 문자열이 A→B→A로 돌아와도 옛 후보가 부활하지 않으며 같은 update에서 최종 값과 그 후보를 함께 공급할 수 있다. 같은 문자열에 대한 비동기 요청끼리의 최신성은 호출자 책임이다.

범위는 label의 UTF-8 바이트 끝점이며 scalar 경계를 검사한다. 역전·범위 밖·경계 분리·겹침/역순·여러 줄·빈 비활성 이유는 후보 번호와 enum 오류 종류를 반환한다. 전체 검증 후에만 교체하므로 실패 시 기존 후보와 강조가 남는다.

처음 열림·묶음 교체에는 강조가 없다. Page는 현재 viewport의 완전한 행 수만큼 물리적인 행 번호를 이동한 뒤 그 방향의 비활성 행을 건너뛴다. 선택은 index/id만 보내며 입력값을 변경하지 않는다. 견본은 호출자로서 set_value를 적용하고 해당 Changed 뒤 close하여 선택 완료 상태를 유지한다.

클릭 상태는 후보 묶음의 식별에 묶었다. 눌렀다가 떼는 사이 묶음이 교체되면 새 번호의 다른 후보를 고르지 않는다.

### 그리기와 비용

Menu·VirtualList의 공개 표면은 건드리지 않고 동일한 gpui 원시 기능을 사용한다. `deferred`/`anchored`/`occlude`로 겹침·위쪽 배치·클릭 차단을 제공하고, popup에 포커스 handle을 두지 않는다. 후보 검증과 활성 인덱스는 공급 시점에 준비한다. render의 작업과 관측 자료는 보이는 행 수에 비례한다.

행은 세 줄을 위한 3.5rem, 내용 높이 상한은 21rem, 좌우 0.5rem/상하 0.25rem, 테두리 1 DIP다. 일치는 search.match_background와 밑줄을 함께 사용한다. 다른 앱의 실측 치수라고 주장하지 않는다.

최초 시험 실행에서 팝업 외곽 관측에 테두리가 빠진 결함을 수정했다. 시험의 비활성 가상 창 때문에 blur가 전달되지 않던 부분은 가상 플랫폼 활성화로 보완했다. 색이 같은 입력 배경을 팝업으로 오인하지 않도록 실제 경계를 함께 비교하고, gpui가 별도로 제출하는 배경·테두리 primitive를 각각 확인한다. 보조 글자·이유의 실제 child 경계, painted_underlines, GhostHover paint까지 단정한다.

## gate 출력

검증 명령: `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T068-kit-combobox\brief.md` (같은 셸에서 env.ps1 선행).

- 최종 gate: `GATE_EXIT=0 ELAPSED_SECONDS=115.1955026`.
- 새 콤보박스 시험 19개. hbs_ui 전체 결과: `test result: ok. 67 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s`.
- 워크스페이스·통합·문서 시험 합계 750개 통과, 실패/ignore 없음. 각 시험 바이너리의 보고 시간 합계 88.13초(병렬로 도는 개별 시험의 시간 합계가 아님).
- 견본 빌드: `BUILD_EXIT=0 ELAPSED_SECONDS=9.8879014`. 실행하지 않았다.
- 앞선 clean gate도 통과: `GATE_EXIT=0 ELAPSED_SECONDS=116.7659033`. 이후 요청된 변이를 확인하고 원본 복원 뒤 최종 gate를 다시 통과시켰다.

최종 gate 마지막 출력 그대로:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 13 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-affa7cc55057416db5455abcc15cf2ed.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

구현 중 실패: 처음에는 구독 인자의 참조 서명, 시험 키 문자열 수명, 시험 Range lint를 고쳤다. 첫 시험 단계의 외곽 관측·가상 창 활성화·quad 식별 문제는 위 설계 결정 절대로 수정했다. 최종 결과에서 숨긴 실패나 ignore는 없다.


### 변이 확인

리스너 `ComboBox::key_down`의 `blocks_composite_keys()` 조기 반환만 제거하고 같은 gate를 돌렸다. 컴파일·clippy를 통과한 뒤 조합 불변 시험과 이전 대기 시험이 실패했다. native 전파가 차단되는 실패를 실제 키 dispatch가 검출했다. 시험 기대값은 변경하지 않았다.

변이 gate 시간: `GATE_EXIT=1 ELAPSED_SECONDS=99.5619242`. 변이는 finally에서 원래 바이트 그대로 복원했다. 이후 최종 gate PASS와 견본 재빌드로 산출물도 정상 구현으로 맞췄다.

실패 출력 그대로:

```text
---- combobox::tests::composition_guard_keeps_native_route_highlight_and_events_unchanged stdout ----

thread 'combobox::tests::composition_guard_keeps_native_route_highlight_and_events_unchanged' (28400) panicked at crates\hbs_ui\src\combobox_tests.rs:390:9:
native route must remain open for up
[gate] FAIL [tests]: cargo failed (exit 101)
```


## 접점

접점 3에 `hbs_ui::combobox`를 추가 제안한다. 컴파일 표면은 `src/combobox.rs`, 설명은 `docs/interfaces/hbs_ui.md` T068 절, 호출자 견본은 `examples/gallery.rs`, 창 없는 fixture는 `src/combobox_tests.rs`다. 기존 공개 서명을 변경하지 않았다.

## 지시서와 다른 점, 남은 것

- 요청 범위와 의존성 변경 없음. 실제 Windows 입력기·화면·창 목록·클립보드에 접근하지 않았다. 사용자 점검은 수행하지 않은 상태다.
- 심볼 검색 한 번의 범위를 gpui 폴더 대신 체크아웃 상위로 넓게 지정하여 허용 목록 밖 크레이트의 검색 결과 몇 줄도 반환됐다. 파일 본문을 이어서 열거나 그 코드를 가져오지 않았고, 이후 조회는 gpui의 정확한 경로로 한정했다.
- 실제 입력기의 순서는 시험 플랫폼과 동일하다고 주장하지 않는다. 기존 T058의 native 완료 통지 한계는 그대로다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성과 Cargo.lock 변경 없음. 추가 자산 없음. 기존 키트의 메뉴·목록·입력 시험 패턴과 gpui API를 사용했다. 원출처는 https://github.com/zed-industries/zed, commit `e8bc16acee5ae1937600d571d441c4b5d7b0d288`, Apache-2.0이다.

해당 경로는 `crates/gpui/examples/popover.rs`, `crates/gpui/src/elements/{anchored,uniform_list,canvas,text}.rs`, `crates/gpui/src/{window,style}.rs`, `crates/gpui/src/app/test_context.rs`다. 새 소스 머리와 `crates/hbs_ui/NOTICE.md` 양쪽에 기록했다. 후보 정책·검증·버전 연결·견본 검색은 이 작업에서 작성했다.

## "연동 미검증"으로 둔 가정

없음. 외부 연동과 무관한 일반 부품이다.

## 매니저에게 요청

사용자 확인 필요 점검표를 전달해 주세요. 접점·의존성 변경 요청이나 차단 사항은 없다.

### 사용자 확인 필요 — 10분 점검표

개발자가 띄우지 않은 견본이다. 사용자가 아래 한 줄로 실행한다.

```powershell
& 'D:\hbstudio-wt\dev-b\target\debug\examples\gallery.exe'
```

1. (1분) 오른쪽 견본 영역을 아래로 넘겨 **과일 콤보박스**를 찾는다. 입력을 비우고 ↓를 한 번 누른다. 200개 목록이 열리되 자동 강조되지 않고 입력창 포커스가 남는지 본다.
2. (2분) 한글 IME로 “사”를 조합하는 동안 ↑↓·Enter·Esc를 사용한다. 입력기의 동작 외에 목록의 강조·선택·닫힘이 생기지 않는지 본다. 조합 확정 뒤 방향키로 후보를 강조하고 Enter로 고른다. 선택 후 목록이 닫히며 견본 호출자가 값을 반영하는지 본다.
3. (1분) 후보에 없는 “없는 과일”을 입력하고 방향키 없이 Enter를 누른다. 원래 글자 그대로 확정되는지 본다. 열린 목록의 첫 Esc는 닫기, 다음 Esc는 취소 사건인지 본다.
4. (1분) 입력을 비워 목록을 열고 키보드로 한 행을 강조한다. 다른 행 hover가 키보드 강조를 바꾸지 않는지, 클릭이 해당 행을 고르는지, “선택 불가 견본” 행은 선택되지 않는지 본다. 바깥 클릭으로 닫히는지도 본다.
5. (1분) Tab/Shift+Tab으로 이동할 때 선택 없이 닫히는지 본다. 한글 조합 중 Tab을 눌러 조합이 한 번만 확정되고 다음 자리로 이동하는지도 본다.
6. (2분) 창 높이와 오른쪽 영역 스크롤을 조절하여 입력 아래 공간이 적게 만든다. 목록이 위로 열리는지 본다. 빈 입력에서 PageUp/PageDown·휠로 긴 목록을 넘기고 강조한 행이 보이는지 확인한다.
7. (2분) 위 도구줄에서 UI 12/16/24와 Light/Dark를 바꾸며 행 높이·여백·입력 폭 이상 목록 폭·보조 글자·비활성 이유·일치 밑줄을 확인한다. 실제 글리프 가독성과 IME 후보 창 위치는 이 점검에서만 확인된다.

## 사용자 지시

> [dev-b] T068 r1: D:\hbstudio-wt\coord\tasks\T068-kit-combobox\brief.md를 읽고 수행
