# T004 r2 리뷰
- task: T004-ime-input | round: 2 | reviewed_commit: 83c7f252988538014955ff788bc7954438a1b53b
- main_at_review: 해당 없음(병합하지 않는 스파이크) | merge_tree: 해당 없음: 병합하지 않는 스파이크
- gate_on_merge: 해당 없음(수정 전달 "보고" 절의 검증 명령은 PASS) | verdict: 판단 불가

판정을 "판단 불가"로 둔 이유: 이 회차의 대상인 F2는 해결됐다. 새 결함도 없다. 남은 것은 r1의 F1(화면·창 읽기 도구 사용)이 차단인지에 대한 사용자 판단뿐이다(보드 결정 대기 6번, 아직 열려 있음). 코드로 고칠 것은 없다. 사용자가 차단이 아니라고 판단하면, 이 회차의 기술 결과는 PASS 조건(차단 0, 주요 0)을 충족한다.

## 수행한 검증

수정 전달(`fix-r2.md`)에 따라 시험 병합과 gate는 하지 않았다. 실행 파일은 띄우지 않았다. 리뷰를 마친 뒤 `hbstudio-ime-spike.exe` 프로세스는 0개다.

### 커밋과 변경 범위

- review worktree의 상태가 깨끗한 것을 확인한 뒤 `git switch --detach 83c7f25`.
- 커밋은 하나이고 부모가 r1 보고 커밋 5d85ebd다(`git log --oneline -3`). rebase는 없다.
- `git diff --stat 5d85ebd 83c7f25`: `spikes/ime/src/input_tests.rs` 하나(+48 −11)다. 제품 동작 코드(`input.rs`, `buffer.rs`, `main.rs`, `trace.rs`)와 매니페스트, lock은 바뀌지 않았다. diff에 CR 바이트는 0개다.
- 출처 머리 주석과 NOTICE는 r1 그대로 남아 있다.

### 검증 명령 (review worktree `spikes\ime`, `D:\hbstudio\ops\env.ps1` 확인 뒤)

```text
> cargo build --locked
   Compiling hbstudio-ime-spike v0.1.0 (D:\hbstudio-wt\review\spikes\ime)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.90s      (exit 0)
> cargo test --locked
    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.42s
test input::tests::mouse_focus_transfer_without_native_result_commits_preedit ... ok
test input::tests::tab_focus_transfer_without_native_result_commits_preedit ... ok
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s   (exit 0)
```

(PowerShell 5.1이 cargo의 stderr 줄을 `NativeCommandError`로 감싼 출력이 섞였다. 종료 코드는 둘 다 0이다.)

### 새 시험 읽기

- 두 새 시험은 공통 helper `finish_handoff(…, deliver_native_result: false)`를 쓴다.
  - 실제 Tab 키 사건이나 B 입력창 mousedown으로 시작한다.
  - 입력을 받지 않는 paint를 거친다. 이때 이전 handler가 입력을 받지 않고, 조합(`marked_utf16 == Some(0..1)`)과 확정 값 `""`이 남아 있음을 단정한다.
  - RESULTSTR는 넣지 않는다. paint가 예약한 다음 프레임 callback(`simulate_next_frame`)만 돌린다.
- 그 직후, 추가 draw 전에 다음을 단정한다.
  - A: 표시 값과 확정 값이 `한`, 조합 없음, 커서 1..1, 화면 라벨 두 개, 이동 대기 상태 해제, 포커스 없음
  - B: 포커스 있음, 값 비어 있음, 조합 없음
- 추가 draw 전에 검사하는 이유가 주석에 있다. 다음 draw의 `on_blur` 쪽 로컬 확정이 결함을 가릴 수 있기 때문이다. 기존 두 시험(`deliver_native_result: true`)의 단정은 그대로 남아 있고, 넣기 전 상태의 단정이 더해졌다.
- 시험은 모델의 `unmark`나 `finish_focus`를 직접 부르지 않는다.

### TS-1: r1의 변이를 다시 넣기

`spikes/ime/src/input.rs:234`(`finish_focus` 안의 `self.buffer.unmark();`) 한 줄을 지우고 `cargo test --locked --no-fail-fast`를 돌렸다.

```text
test input::tests::tab_focus_transfer_without_native_result_commits_preedit ... FAILED
test input::tests::mouse_focus_transfer_without_native_result_commits_preedit ... FAILED
thread '…tab_focus_transfer_without_native_result_commits_preedit' panicked at src\input_tests.rs:127:13:
  left: ""
 right: "한"
thread '…mouse_focus_transfer_without_native_result_commits_preedit' panicked at src\input_tests.rs:127:13:
  left: ""
 right: "한"
test result: FAILED. 23 passed; 2 failed; …   (exit 101)
```

r1에서 살아남았던 변이가 이제 걸린다. 보고서의 변이 결과와 같다. 지운 줄은 `git checkout`으로 되돌렸고 worktree는 깨끗하다.

## 수용 기준 대조

이 회차의 범위는 F2 하나다(`fix-r2.md` "범위").

- 수용 기준 3(F2): 확인됨. 결과가 오지 않는 순서에서 Tab과 마우스 포커스 이동이 모두, 조합 중이던 음절을 이전 입력창의 확정 값으로 정확히 한 번 남긴다. 그것이 빠지면 시험이 실패한다.
- 그 밖의 기준은 r1 리뷰와 같다. 바뀐 코드가 없다.

## 결함

없음(이 회차에서 새로 찾은 것).

## 이전 결함의 상태

- F2 [경미]: 해결. 위 변이가 새 시험 2개에 걸린다.
- F1 [차단 여부는 사용자 판단 필요]: 사용자 판단 대기(보드 결정 대기 6번). 코드 결함이 아니다. 수정 전달은 이것을 고칠 대상에서 뺐다. 재발 방지 규칙이 `AGENTS.md` Instruction-Rev 6에 들어갔다.
  - 보고서에는 이 회차에 화면·창 조회, 스크린샷, 입력 합성을 하지 않았다고 적혀 있다.
  - 커밋은 시험 파일 하나뿐이다. dev-b worktree에도 이미지 파일(png, jpg, jpeg, bmp, webp)이 0개다. 리뷰 때 다시 셌다: `target\` 밖 전체와 `target\` 아래 3단계까지. 지금 그 worktree는 `task/T009-shell-theme-spike`에 있다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- 실제 창에서의 동작 전부: 한글 IME 조합, 포커스 이동의 실제 완료 결과, 후보 창, 정상 닫기. 입력 합성 금지에 따라 사용자가 확인한다(`ime-checklist.md`).
- 창 비활성 뒤 늦게 오는 결과의 중복 반례: 수정 전달이 보류했다. 이 회차의 시험으로 해결되었다고 보지 않는다.
- 실제 Windows에서 완료 요청의 결과가 오지 않는 순서가 생기는지. 새 시험은 그 순서를 가정한 TestPlatform 재현이다.
- 시험이 실행마다 `target\t004-ime-events\`에 기록 파일을 남긴다. 이번 리뷰에서 16개가 생겨 지웠다.

## gate 출력

해당 없음: 병합하지 않는 스파이크. 검증 명령 출력은 위 "검증 명령"에 있다.
