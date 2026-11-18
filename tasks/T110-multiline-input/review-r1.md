# T110 r1 리뷰
- task: T110-multiline-input | round: 1 | reviewed_commit: 623ee6f3a79d61d4b3bdd365934f4f1dfc947c9a
- main_at_review: 2b7f74d8edcf3cc6a9f962a36efcf65b4283d8e8 | merge_tree: a9a5abd3fe65bc5f7a4c9cbb9392b759aaefd520 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 매니저가 reviewer-hbstudio-3에게서 옮겨 맡겼다(결정 기록 53의 선례). REVIEW-REQUEST로 시작했다(19:36, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 19:36:45에 여유 commit 11.1 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드는 1개였다(규칙의 한도 안).
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 2b7f74d다(T109 병합 뒤). 매니저가 지정한 main이다.
   - `merge-tree`로 먼저 확인했다. `merge --no-ff --no-edit 623ee6f`. 충돌은 없다. 시험 병합 커밋은 `7f41cff`, 트리는 `a9a5abd3`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 2b7f74d`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 22개
     - Paths 11개 승인
     - 통과한 시험 1438개
     - 19:36:46~19:49:37, 최소 여유 commit 6.1 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
   - 이 작업의 시험은 GPUI 시험 플랫폼 안의 부품 시험이다. 파일과 프로세스를 쓰지 않는다. 두 번째 실행 맥락은 해당이 없다.
4. **바뀐 경로**: 11개(+3328/−72)
   - `hbs_ui`: 새 `src\text_area.rs`·`src\text_area_layout.rs`·`src\text_area_tests.rs`·`src\input_focus.rs`, `src\{input_buffer,input_keymap,text_input,lib}.rs`, `examples\gallery.rs`, `NOTICE.md`
   - 접점 3 문서
   - 매니페스트와 lock은 바뀌지 않았다. 다른 패키지는 바뀌지 않았다(결정 1).

## 지시서의 결정(골라 본 것)

- **결정 2: 한 줄 입력은 그대로**
  - `InputBuffer::prepare`는 상한이 없는(한 줄) 버퍼에 지금처럼 `single_line`(줄바꿈 거절)을 먼저 적용한다. 여러 줄 버퍼만 줄바꿈을 받는다.
  - `text_input.rs`의 바뀐 부분은 포커스·조합 확정을 새 `input_focus.rs`로 함께 쓰게 옮긴 것이다. `text_input`의 시험은 그대로 통과한다(변이 T4가 그 시험에 잡힘).
- **결정 3: 키**
  - Enter(Ctrl·Shift 없음)는 `Submitted(지금 값)`만, Escape는 `Cancelled`만 내고 값을 바꾸지 않는다. Shift+Enter는 줄바꿈을 넣는다.
  - 조합 중의 Enter·Shift+Enter는 native로 넘긴다(시험 `preedit_enter_and_shift_enter_keep_native_route_without_sending_or_newline`).
- **결정 4: 줄바꿈과 상한**
  - CRLF와 홀로 있는 CR을 LF로 바꾸고, 다른 글자는 그대로다.
  - 상한은 64 KiB(`TEXT_AREA_MAX_BYTES`)다. 바꾼 뒤의 길이로 먼저 견주어, 넘으면 할당 없이 전체를 `TooLarge`로 거절한다.
- **결정 5**: 최소 4줄, 최대 12줄(`TEXT_AREA_MIN_LINES`·`MAX_LINES`, 12는 [출발점])이다.
- **결정 6: 키 보호**
  - 새 문맥 `HbsTextArea`에 여러 줄 전용 키 다섯(Shift+Enter, Ctrl+Home/End와 Shift 조합)의 `NoAction`을 둔다.
  - 등록은 기존 `install_text_input_keymap` 안에서 더하기만 한다. 기존 바인딩은 바뀌지 않았고, 실행 파일이 새 함수를 부르지 않는다.

## 변이 시험

`cargo test -p hbs_ui -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(`cpus=14,15`, 19:55:14~19:56:45. 시작 전 같은 확인을 다시 했다: 여유 commit 12.0 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스와 시험 폴더는 0개다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| T1 | Shift+Enter도 보내기로 | 잡힘: `enter_submits_shift_enter_inserts_and_escape_preserves_value` 등 셋 |
| T2 | CR을 LF로 바꾸지 않음 | 잡힘: `multiline_normalizes_only_line_endings_and_checks_result_size` 등 셋 |
| T3 | 붙여넣기 전 크기 검사를 뺌 | 잡힘: 같은 시험, `paste_normalizes_only_line_endings_and_rejects_whole_oversized_values` |
| T4 | 한 줄 버퍼의 줄바꿈 거절을 뺌 | 잡힘: `text_input::tests::handler_utf16_errors_preserve_value_preedit_selection_and_emit_reasons` 등 |

## 결함

없음.

## 관찰

1. 실제 Windows IME, 한글 글꼴, 높은 DPI, 휠과 막대의 느낌은 사용자 확인 필요다. 보고서의 점검표에 있다.
