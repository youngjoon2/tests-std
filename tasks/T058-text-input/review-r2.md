# T058 r2 리뷰
- task: T058-text-input | round: 2 | reviewed_commit: 871a951cfaeb674fdb010dfbceabd0487103419b
- main_at_review: 5915b736ff95625beff24b3cf4f3724166d99652 | merge_tree: dc2493244972500dd82eca51a99a92d8422c5039 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 지시서: `brief-v2.md`. 이 작업의 첫 리뷰다.

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다.
   - `switch --detach 5915b73`, `merge --no-ff --no-edit 871a951`. 충돌은 없다. 시험 병합 커밋은 `1382214`, 트리는 `dc249324`다.
   - main의 gate 사본으로 돌렸다. 지시서는 `brief-v2.md`, `-ChangeBase`는 5915b73이다. 같은 PowerShell 호출 안에서 `env.ps1`이 `hbstudio env OK`를 냈다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 13개
     - Paths 13개 승인
     - 통과한 시험 719개
     - 15:42:35~15:45:15(160초), 최소 여유 commit 7.7 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
2. **바뀐 경로**: 13개(+2401 −39)
   - `hbs_ui`: 새 `text_input.rs`·`input_buffer.rs`·`input_keymap.rs`·`text_input_tests.rs`, `focus.rs`, `lib.rs`, `NOTICE.md`, 견본
   - `hbs_shell`: `keymap.rs`(주석 한 줄), `shell_tests.rs`(등록 순서)
   - `hbstudio`: `main.rs`
   - 접점 3·4 문서
   - 매니페스트와 lock은 그대로다.

## 물은 것

1. **입력창과 영역 포커스가 함께 도는가: 돈다.**
   - `FocusRegion`과 `focus_scope`의 Tab 처리 본문을 `after_composition`으로 감쌌다. 조합 중이면 입력창이 이전을 맡아, 다음 프레임에 로컬 확정을 한 뒤 같은 경계 순환을 실행한다.
   - 조합 중이 아니면 바로 실행한다. 두 함수의 공개 서명은 그대로다.
   - `text_input_tests.rs::region_tab_and_shift_tab_cycle_with_input_handoff`의 fixture는 `focus_scope` 안의 `FocusRegion` 하나에 입력창 셋을 둔다.
     - 끝에서 Tab하면 처음으로 되감는다.
     - 처음에서 조합 중 Shift+Tab하면 "한"이 그 입력창에 한 번 확정된 뒤 끝으로 되감는다.
   - 변이 T1(조합 중에도 바로 이동)과 T5(이전 때 로컬 확정 없음)에서 이 시험이 실패했다.
   - 형제 영역 둘 사이의 경계는 T055의 `crates/hbstudio/tests/region_focus.rs`가 지킨다(입력창이 아닌 부품). 입력창이 든 두 영역의 경계 시험은 없다(관찰 1).
2. **의무를 어긴 등록의 한계가 시험과 문서에 있는가: 있다.**
   - 시험
     - `context_free_registration_is_rejected_before_installing_protection`: 문맥 없는 바인딩이 있으면 보호 등록이 오류이고, 아무 바인딩도 더하지 않는다.
     - `violating_late_contextual_registration_breaks_protection`, `violating_late_context_free_registration_breaks_protection`: 보호 뒤에 등록한 바인딩은 조합 중 Enter에서 실제 action을 부른다.
     - 위반이 보호를 깬다는 것을 보이는 시험이고, 보호를 약속하는 시험이 아니다.
   - 문서
     - 접점 3 문서 "키와 호출자의 등록 의무": 문맥, 마지막 등록, 뷰 생성자·render 안 등록 금지, 재호출로 늦은 등록을 고치지 않음, 우선순위의 근거(K2), "임의의 전역 바인딩까지 보호한다고 약속하지 않는다"
     - 접점 4 문서: 등록 의무 한 줄
   - 실제 순서: `hbstudio::initialize`가 `install_keymap` 다음에 `install_text_input_keymap`을 부른다. `startup_protects_shell_bindings_only_while_input_is_composing`이 셸 키 셋을 조합 문맥에서만 막는다는 것을 단정한다(변이 T4).

## 지시서의 요구(요점)

- **결정 2(T054·T055 표면)**
  - 기존 공개 항목의 서명은 그대로다.
  - `lib.rs`는 `TextInput` 등 새 항목과 키맵 상수·함수의 재내보내기를 더했다.
  - `focus.rs`의 변경은 위 1의 내부 이전 경로뿐이다.
- **결정 7**: CR·LF가 든 붙여넣기와 입력기 확정은 값 전체를 그대로 두고 `Multiline`("줄바꿈은 넣을 수 없음")이다. 공백으로 바꾸지 않는다(변이 T6).
- **결정 10의 보호 방식**
  - 설치할 때 있던 문맥 있는 바인딩의 키와, 연속 키의 모든 접두부를 `HbsTextInput && composing` 문맥의 `NoAction`으로 덮는다.
  - 편집 키 24개는 입력창 문맥에서 `NoAction`이다. native 경로는 막지 않는다.
- **기준 2(UTF-16)**: surrogate 중간과 값 밖의 범위는 상태를 바꾸지 않고 거절한다(변이 T7).
- **기준 4**: 로컬 확정 제거 변이를 개발자가 보고했다. 리뷰에서도 다시 해 보았다(T5). Tab·마우스의 결과 없는 경우가 실패한다.
- **LC-3**: `text_input.rs`와 `input_keymap.rs`의 머리 주석, `NOTICE.md`에 gpui 고정 커밋의 파일과 T004 스파이크의 출처가 있다.

## 변이 시험

`cargo test -p hbs_ui -p hbs_shell -p hbstudio -j 4 --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(PowerShell 도구 직접, 15:45~15:52). T2b만 `-p hbs_ui -p hbstudio`로 돌렸다. 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| T1 | 조합 중에도 포커스를 바로 옮김 | 잡힘: `region_tab_and_shift_tab_cycle_with_input_handoff`, `tab_handoff_with_result`, `tab_handoff_without_result` |
| T2b | 기존 바인딩 키를 보호에 넣지 않음 | 잡힘: `composing_keys_keep_native_route_and_block_parent_actions_and_widget_events`, `hbstudio`의 `startup_protects_shell_bindings…` |
| T3 | 문맥 없는 바인딩을 받음 | 잡힘: `context_free_registration_is_rejected_before_installing_protection` |
| T4 | `hbstudio`에서 보호를 셸 키보다 먼저 등록 | 잡힘: `startup_protects_shell_bindings_only_while_input_is_composing` |
| T5 | 이전 때 로컬 확정을 하지 않음 | 잡힘: `mouse_handoff_without_result`, `tab_handoff_without_result`, 영역 시험 |
| T6 | 줄바꿈을 받음 | 잡힘: 버퍼 시험, handler 시험, 클립보드 시험 |
| T7 | surrogate를 나누는 범위를 받음 | 잡힘: 버퍼 시험, handler 시험 |

T2의 첫 꼴(insert 줄 제거)은 타입 추론이 깨져 컴파일되지 않았다. 그래서 `if false { … }`로 바꾼 T2b로 다시 돌렸다.

## 결함

없음.

## 관찰

1. **입력창이 든 형제 영역 둘의 경계 시험이 없다.**
   - 입력창 시험의 fixture는 영역 하나다. T055의 두 영역 시험은 버튼만 쓴다.
   - 조합 중에 마지막 입력창에서 Tab하면 이전이 다음 프레임에 일어난다. 그때도 형제 영역으로 나가지 않는지는 코드로만 보았다(같은 경계 처리를 감싼 것뿐이다).
   - 원문 뷰(T064)에서 패널 안 입력창과 셸 영역이 처음 함께 쓰인다. 그 작업의 시험에 넣으면 좋겠다.
2. **T064(원문 뷰)가 알아야 할 것**
   - 편집 키 24개에는 Ctrl+Z, Ctrl+Y, Ctrl+S가 없다. 그래서 뷰가 그 키를 뷰 문맥에 묶으면, 입력창에 포커스가 있고 조합 중이 아닐 때도 그 action이 불린다. 조합 중에는 막힌다.
   - T064 결정 1은 "줄 편집 중에는 문서 되돌리기가 동작하지 않는다"다. 그러려면 뷰가 그 바인딩의 문맥을 입력창 문맥 밖으로 한정해야 한다(예: `!HbsTextInput` 같은 술어).
   - 또 의무대로 뷰의 바인딩은 생성자나 render가 아니라 앱 초기화에서, `install_text_input_keymap`보다 먼저 등록해야 한다.
3. 실제 IME, 후보 창 위치, 한자·한/영 전환, 창 비활성화 반례는 사용자 점검표(15항목) 몫이다. 점검표의 실행 파일은 dev-a worktree의 debug 견본이다.
