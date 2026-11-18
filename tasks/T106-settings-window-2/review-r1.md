# T106 r1 리뷰
- task: T106-settings-window-2 | round: 1 | reviewed_commit: db8da1ce00aa61e1b3be9e5b8d97e4f31e08cb8e
- main_at_review: 5f68119e160167d50606018b4df054680e258ca5 | merge_tree: f4444b5b2f168601bc22543f139dfe89b0f4cd63
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 전체(`brief.md`). 지시서 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 시작 때 여유 commit 11.9 GiB, 다른 cargo 빌드 없음 |
| 1~2 | main = `5f68119…`(지시서의 기준 c99e3d5 뒤에 T102가 들어감). detached |
| 3 | `git merge --no-ff --no-edit db8da1c…` 충돌 없음 |
| 4 | merge_tree `f4444b5b2f168601bc22543f139dfe89b0f4cd63` |
| 5 | main의 gate 사본(`-j 2`)을 `-Tree D:\hbstudio-wt\review-3 -Brief …\T106-settings-window-2\brief.md -ChangeBase 5f68119…`로 돌렸다. PASS, 342초. PowerShell 도구에서 직접 돌렸다. `env.ps1` 출력에 `cpus=14,15`. `test result: ok` 131번(통과 합계 1,304), 대소문자를 가린 `FAILED` 0번. hbs_view_settings 16, hbstudio 31개 |
| 6 | `git diff 5f68119...db8da1c`를 처음부터 끝까지 읽었다. 바뀐 경로 8개: `crates/hbs_view_settings/{examples/settings.rs, src/lib.rs, src/panel.rs, src/presentation.rs, src/tests.rs, src/window_tests.rs}`, `crates/hbstudio/src/assembly_tests.rs`, `docs/interfaces/hbs_project_settings.md`. 모두 수정 가능 경로 안이다 |
| 7 | 변이 열넷(아래) |

- 매니페스트·lock·`hbstudio`의 제품 코드·`hbs_project`·`hbs_ui`는 바뀌지 않았다.
- 파일 IO: 뷰에 새 파일 IO가 없다. 읽기·쓰기는 기존 설정 서비스다. 시험 폴더는 `target\` 아래다. 그래서 백업 권한 맥락의 재실행은 하지 않았다.

### 구현을 읽기 전에 정한 기대값(지시서, ADR 0015 결정 5, `ux.md` 11절, 설정 접점 문서에서)

| 입력·상태 | 기대 | 근거 |
|---|---|---|
| `hbstudio`의 시험 | 컨트롤을 찾는 방법만 바뀌고 단정은 그대로 | 결정 1, 수용 기준 1 |
| `SettingsPanel::new`, 창의 뿌리, `Focusable`, `SettingsAppearance`, `SettingsStatus` | 서명과 뜻이 그대로. 창에 들어오면 패널 영역, Tab 하나로 안의 컨트롤 | 결정 2, 수용 기준 2 |
| 새 키 등록 함수 | 하나. 문맥이 있고 `install_text_input_keymap` 앞에서 불릴 수 있다. 예약 F키·셸 키 없음 | 결정 2·5 |
| 짜임 | 위 검색 칸과 경고 배너(깨진 파일, 잘못된 값, 자리를 모름, 저장 실패. 지금 머리 문구의 뜻 그대로), 왼쪽 "모양"·"연동"과 파일·모르는 설정의 자리, 오른쪽 항목(이름, 설명, 컨트롤, 상태, 기본값으로) | 결정 3, `ux.md` 11절 |
| 검색 "FONT"와 "font", 한글 | 이름·설명에 든 항목만, 범주와 상관없이. ASCII 대소문자만 무시, 한글은 그대로. 지우면 범주 보기, 없으면 그 문구 | 결정 3, 수용 기준 3 |
| 테마 | 고르기. 고르면 `Set(Theme, ..)`, 바로 반영·저장 | 결정 4, ST-6 |
| 글꼴 숫자 칸 18 / 30 / "abc" | 18 / 모델의 거절 이유, 파일 그대로, 잘라 맞추지 않음 / 같음. stepper는 `StepFont` 한 걸음 | 결정 4, 수용 기준 4 |
| 경로 여섯 | 지금의 도움말, 경로 상태, Codex 세 칸 판정 그대로. 실행해 보지 않은 경로를 확인됨처럼 보이지 않음 | 결정 4·6 |
| 기본값으로, 모르는 설정 | 항목마다 `Set(key, None)` / 보존되고 보인다. 수천 개에서 만드는 행이 보이는 범위에 비례 | 결정 4·7, 수용 기준 4·6 |
| Escape / Ctrl+W / Ctrl+F | 확정하지 않은 입력이 있으면 그 취소, 열린 고르기면 그것만 닫기, 그 밖이면 창 닫기 / 창 닫기 / 검색 칸 | 결정 5, 수용 기준 5 |
| 조합 중 Escape·Enter, 설정 창 안 Ctrl+, | 키트의 규칙 / 무반응 | 결정 5 |
| render | IO·해석·정렬 없음. 검색 걸러내기는 render 밖 | PF-1·PF-3, 결정 7 |

구현과 시험은 위와 맞는다. 다른 점은 "결함"에 적는다.

### 읽은 것

- 표면: `lib.rs`에서 패널을 `panel.rs`로 옮겼다. `SettingsAppearance`, `SettingsStatus`, `SettingsPanel::new`의 서명과 본문의 뜻은 그대로다. `pub use panel::{SettingsPanel, install_keymap}`. `Focusable`은 패널 영역의 핸들 그대로다. `presentation.rs`는 `use gpui::App` 한 줄만 더했다(문구 표는 그대로).
- 키: `install_keymap`이 `HbsSettings` 문맥에 Escape(`DismissSettings`), Ctrl+W(`CloseSettings`), Ctrl+F(`SearchSettings`)를 묶는다. 생성자와 render는 등록하지 않는다. 견본은 `install_text_input_keymap` 앞에서 부른다. 실행 파일은 아직 부르지 않는다(조립 3차, 보고서의 요청).
- Escape의 차례
  - 글 칸(경로·글꼴)은 키트의 `Cancelled` 사건을 받는다. 확정한 값과 다르면 그 값으로 되돌리고 창은 남는다. 같으면 창을 닫는다.
  - 검색 칸은 검색어가 있으면 비우고, 없으면 창을 닫는다.
  - 그 밖은 `DismissSettings`: 테마 메뉴가 열려 있으면 그것만 닫고, 아니면 창을 닫는다.
  - 창 닫기는 `closing`을 세우고 모든 `dirty`를 지운 뒤 `window.remove_window()`다. 늦게 오는 blur가 확정하지 않은 입력을 저장하지 않는다.
- 짜임
  - 위에 견본 배너(실행 파일은 "설정"), 검색 칸, `ToolbarBackground` 바탕의 경고 자리. 경고 자리에는 `Presentation::status`의 요약을 그린다(설정 상태 항목과 같은 문구).
  - 왼쪽 범주 "모양", "연동", "파일과 모르는 설정"이다.
  - 오른쪽 항목마다 이름, 도움말(적용 시점·범위·기본값), 상태, 지금 원문 값, 컨트롤, "기본값으로"가 있다.
  - 파일 범주에는 경로, 파일 상태, 저장 상태, "파일 다시 읽기", 모르는 설정의 가상 목록(막대)이 있다.
- 검색: 아홉 항목의 "이름 + 도움말"을 미리 ASCII 소문자로 만들어 두고, 질의를 ASCII 소문자로 바꿔 부분 문자열로 견준다. 한글은 바꾸지 않는다. 입력 사건에서 걸러내며 render에서 하지 않는다. 값과 모르는 설정은 대상이 아니라고 화면과 문서에 적었다.
- 컨트롤
  - 테마는 키트 `Menu`(system, light, dark)이고, 고르면 `Set(Theme, Some(..))`다.
  - 글꼴은 숫자 칸과 −/+ 단추다. 단추는 `StepFont(key, ±1)`이고 범위 끝이면 꺼지며 그 까닭을 단추 글자로 보인다.
  - 숫자 칸은 i32로 읽히면 `Font(n)`이고, 아니면 원문을 `Path`로 보내 모델의 "항목과 값의 종류가 다름"이 그대로 보인다(관찰 1).
  - 경로 여섯은 기존 `TextInput`과 기존 경로 상태, Codex 판정이다.
  - 파일이 깨졌거나 읽는 중이면 편집 칸과 메뉴를 숨기고 단추를 끄며 그 까닭을 보인다.
- 비용: 모르는 설정은 키트 `VirtualList`라 보이는 행만 만든다. 항목은 아홉 이하다. `Presentation`은 서비스 관찰에서 준비한다.
- `hbstudio` 시험: `settings_keyboard_edits_update_both_windows_through_one_service`는 Tab 다섯과 Enter로 메뉴를 열고 Down·Enter로 light를 고른다(그 사이 그리기 한 번). 다음은 Tab 넷과 Enter로 UI +1이다. `closing_settings_discards_unconfirmed_path_input`은 Tab 셋과 Enter로 "연동"을 고르고 Tab 둘로 첫 경로 칸에 간다. 두 시험의 단정은 한 줄도 바뀌지 않았다.
- 접점 문서: 뷰 문장(키 바인딩 있음, 조립 3차, 짜임, 검색 규칙, 숫자 칸의 전달 방식, 키 표, 견본)을 바꿨다. 모델 부분은 그대로다.

### 변이 (review-3에서 하나씩 적용하고 `cargo test --locked -j 2 -p hbs_view_settings --lib`를 돌린 뒤 되돌렸다)

변이 전마다 여유 commit이 8 GiB 이상이고 다른 cargo 빌드가 하나 이하인지 확인했다(결정 기록 37).

| # | 변이 | 결과 |
|---|---|---|
| S1 | 메뉴가 열려 있어도 Escape가 창을 닫는다 (결정 5) | 잡힘: `window_escape_menu_and_search_follow_precedence` |
| S2 | 확정하지 않은 입력에서도 Escape가 창을 닫는다 (결정 5) | 잡힘: 넷(`clean_input_escape_and_ctrl_w_discard_drafts_without_blur_save`, `numeric_fields_submit_exact_values_and_model_rejections_without_writing` 등) |
| S3 | Ctrl+W를 다른 키에 묶는다 | 잡힘: `clean_input_escape_and_ctrl_w_discard_drafts_without_blur_save` |
| S4 | Ctrl+F를 다른 키에 묶는다 | 잡힘: `categories_search_names_descriptions_case_and_empty_results_are_rendered`, `window_escape_menu_and_search_follow_precedence` |
| S5 | 검색이 ASCII 대소문자를 가린다 (결정 3) | 잡힘: `categories_search_…` |
| S6 | 검색이 고른 범주 안에서만 찾는다 (결정 3) | 잡힘: `categories_search_…` |
| S7 | 맞는 항목이 없을 때의 문구 "일치하는 설정 없음"을 빈 글자로 | **살아남음**(16개 통과). F2 |
| S8 | 숫자 칸이 12~24로 잘라 맞춘다 (결정 4) | 잡힘: `numeric_fields_…` |
| S9 | 숫자가 아닌 글자를 16으로 바꿔 보낸다 (결정 4) | 잡힘: `numeric_fields_…` |
| S10 | 기본값으로 단추가 `Reload`를 보낸다 (결정 4) | 잡힘: 넷(`every_setting_reset_preserves_unknown_bytes` 등) |
| S11 | stepper가 두 걸음 간다 (결정 4) | 잡힘: 셋(`font_boundaries_invalid_steps_tab_cycle_and_unknown_virtualization` 등) |
| S12 | 테마 메뉴의 선택이 아무 명령도 보내지 않는다 (결정 4) | 잡힘: 셋(`panel_loading_defaults_read_values_and_keyboard_theme_save` 등) |
| S13 | 경고 자리에 요약을 그리지 않는다(빈 자리만) (결정 3) | **살아남음**(16개 통과). F1 |
| S14 | 창을 닫을 때 `closing`을 세우지 않는다 | 살아남음. 관찰 2 |

잡힌 것은 모두 컴파일되었고 시험의 단정에서 실패했다. 소스를 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | 바뀐 경로 8개, gate 경로 검사. `assembly_tests.rs`의 diff는 키 순서와 그리기 한 번뿐이고 단정은 그대로(읽어서 확인) |
| 2 | 확인됨 | 표면을 읽어서 확인. T103의 설정 창 시험(열기·앞으로 가져오기의 Reload, 포커스와 Tab 진입, 두 창 한 서비스, 닫을 때 입력 버림, Ctrl+, 무반응, `PanelBackground`, 두 창 수명)이 시험 병합 트리에서 통과 |
| 3 | 확인됨(시험 공백 둘) | 범주와 검색: `categories_search_names_descriptions_case_and_empty_results_are_rendered`. S5·S6. 배너: `warning_banner_keeps_errors_visible_outside_their_category`는 준비한 요약 글자와 경고 자리가 있는지만 본다. 그 자리에 요약이 그려지는지는 보지 않는다(F1, S13). 빈 결과의 문구도 보지 않는다(F2, S7) |
| 4 | 확인됨 | `numeric_fields_submit_exact_values_and_model_rejections_without_writing`(18, 30과 abc의 모델 이유, 파일 그대로, 한 걸음, 기본값으로), `every_setting_reset_preserves_unknown_bytes`, 기존 경로 시험. S8~S12 |
| 5 | 확인됨 | `window_escape_menu_and_search_follow_precedence`, `clean_input_escape_and_ctrl_w_discard_drafts_without_blur_save`, `composing_enter_escape_and_app_shortcuts_remain_owned_by_the_kit`. 바인딩 문맥(코드). S1~S4 |
| 6 | 확인됨 | `font_boundaries_invalid_steps_tab_cycle_and_unknown_virtualization`(모르는 설정 4,000개에서 만든 행 0보다 많고 40보다 적음). 검색은 사건 처리에서 |
| 7 | 확인됨 | 견본이 새 키 함수를 부르고 패널 영역에 포커스를 준다. `test = true`의 컴파일과 시험이 gate 안에서 통과 |
| 8 | 확인됨 | 보고서의 10분 점검표. 실행 파일의 새 키는 조립 3차 뒤라고 적었다 |
| 9 | 확인됨 | 접점 문서의 뷰 문장이 코드와 맞는다. 보고서에 짜임·키 표·문구 표와 근거·바꾼 시험·시험 수와 시간·gate 시간이 있다 |

## 결함

차단·주요 없음.

F1 [경미] `crates/hbs_view_settings/src/window_tests.rs`의 `warning_banner_keeps_errors_visible_outside_their_category`. 어긴 요구: 수용 기준 3("깨진 파일, 잘못된 값, 자리를 모름, 저장 실패가 배너에 원문·이유와 함께 보인다"), TS-1.
   실패 방식: 경고 배너가 비어 그려져도 시험이 모두 통과한다.
   - 변이 S13: `panel.rs` render의 경고 자리(`settings-warning`)에서 `self.summary`를 그리는 줄을 빈 `div()`로 바꿨다. 그러면 깨진 파일, 잘못된 값, 위치 오류, 저장 실패가 배너에 보이지 않는다(파일 범주에는 파일 상태가 남는다). 그래도 설정 시험 16개가 통과한다.
   - 시험이 보는 것은 준비한 `panel.summary.text`와 `settings-warning` 자리의 존재다. 그 자리에 요약이 그려지는지는 보지 않는다.
   - 지금 코드는 요약을 그린다(읽어서 확인).

F2 [경미] 같은 파일의 `categories_search_names_descriptions_case_and_empty_results_are_rendered`. 어긴 요구: 수용 기준 3("없으면 그 문구다"), TS-1.
   실패 방식: 맞는 항목이 없을 때의 문구가 빠져도 시험이 통과한다.
   - 변이 S7: "일치하는 설정 없음"을 빈 글자로 바꿨다. 그러면 검색 결과 자리가 아무 말 없이 빈다. 시험은 `settings-no-results` 자리가 있는지만 본다.
   - 지금 코드는 그 문구를 그린다(읽어서 확인).

## 이전 결함의 상태

첫 회차라 없음.

## 지시서의 문제

없음.

관찰(결함 아님)
1. 숫자 칸에 "abc"처럼 정수가 아닌 글자를 확정하면, 뷰가 그 원문을 `SettingValue::Path`로 숫자 키에 보내 모델이 "항목과 값의 종류가 다름"으로 거절한다. 모델은 직렬화 전에 거절해 파일과 적용된 글꼴이 그대로다(`document.rs` 140줄, 시험이 파일 바이트를 본다). 지시서의 "모델의 거절 이유를 그대로 보인다"에 맞고 접점 문서에도 적었다. 다만 사용자가 읽는 문구가 "숫자가 아님"이 아니라 값의 종류 이야기라 낯설 수 있다. 사용자 점검표 2번에서 함께 보면 좋다.
2. 변이 S14(닫을 때 `closing`을 세우지 않음)가 살아남았다. `close()`가 모든 `dirty`를 지우므로 늦은 blur의 확정은 그것만으로 막힌다. `closing`이 따로 막는 것은 조합 중에 눌러 미뤄 둔 단추 명령(`after_blur`)과 닫힌 뒤의 요청뿐이다. 두 번째 방어선이라 결함으로 세지 않는다.
3. 설정 창의 새 키(Escape, Ctrl+W, Ctrl+F)는 실행 파일이 `install_keymap`을 부르기 전(조립 3차)에는 실행 파일에서 듣지 않는다. 견본에서만 듣는다. 지시서의 나눔대로이고 보고서와 접점 문서가 적었다.
4. 바뀐 항목(파일에 값이 있는 항목) 표시는 따로 두지 않았다. 기존 "설정 값"·"비었음 · 기본값 사용"과 저장 상태로 가른다는 제안이다. Zed의 모양을 확인된 사실처럼 쓰지 않았다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 창: 짜임의 모양, 메뉴 팝업, 한글 IME 조합, 높은 DPI, 말줄임과 툴팁, 키보드 흐름 | 시험 플랫폼만 썼다. 견본과 실행 파일을 띄우지 않았다(지시서). 보고서의 10분 점검표가 사용자 확인 필요로 넘긴다 |
| 실행 파일에서의 새 키 | 조립 3차 전에는 연결되지 않는다 |
| Zed 설정 창과의 세부 일치 | 참고서가 미확인으로 적은 부분(기본값 되돌리기의 자리, 바뀐 항목 표시, 검색 규칙)은 견주지 않았다 |
| 성능 목표 | 재지 않았다. 만든 행 수가 보이는 범위에 비례한다는 시험만 봤다 |

## gate 출력

시험 병합 트리(main 5f68119 위)에서 main의 gate 사본을 돌렸다. 로그는 review worktree의 `target\t106r1-gate.log`다. 머리, 이 작업의 패키지 시험, 끝부분이다.

```text
[gate] START inputs
> git merge-base --is-ancestor c99e3d56d5db274b2c2f9d9492c7a4a30787f65d HEAD
> git merge-base --is-ancestor 5f68119e160167d50606018b4df054680e258ca5 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T106-settings-window-2\brief.md; change-base=5f68119e160167d50606018b4df054680e258ca5
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-3
...
Running unittests src\lib.rs (target\debug\deps\hbs_view_settings-a8dc8f9145ced3d9.exe)
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.25s
Running unittests src\main.rs (target\debug\deps\hbstudio-469f7f908ab095d7.exe)
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.14s
...
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 21 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-33efbbf04afe46ad8c6f6383bcb6f7f1.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 8 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cpus=14,15`, `gate_exit=0 seconds=342`.
