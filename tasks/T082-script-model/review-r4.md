# T082 r4 리뷰
- task: T082-script-model | round: 4 | reviewed_commit: 7e4552b6d1272ed1ca0b5a3497bce86bbb5e681a
- main_at_review: 79e035fb322b40702e3c06ffa5a37279d593b79a | merge_tree: 5f8cf0e45c8dbf84b3182a86e823b4f9a489fb62 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 가벼운(fix-r4). 보고를 보고 스스로 시작했다(02:00, START 보냄).

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 02:01:35에 여유 commit 12.3 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**: main 79e035f에 `merge --no-ff --no-edit 7e4552b`. 충돌은 없다. 시험 병합 커밋은 `e66846e`, 트리는 `5f8cf0e4`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 79e035f`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 23개 승인
     - 통과한 시험 1030개
     - 02:01:37~02:05:57, 최소 여유 commit 9.3 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **r4의 diff**(`git diff c9dce63 7e4552b`): 3개 파일(+162/−3)
   - `src\authoring\tests\selection_tests.rs`(새 시험 둘)
   - `src\authoring\tests.rs`(모듈 한 줄)
   - `src\selection.rs`: `#[cfg(test)]`인 일회성 대기 지점 둘(`pause_navigation`, `pause_presence`). T075의 `pause_next`와 같은 꼴이다.
   - 제품 빌드의 동작과 공개 표면은 바뀌지 않았다. `authoring\service.rs`는 r3와 같다.

## r3 결함의 처리

**F1 [주요] 계획이 없어질 때 공유 선택의 진행 중 위치 조회·선택 검사를 멈추는 것을 시험이 보지 않는다** → **고쳐짐.**

- `plan_error_cancels_pending_navigation_without_selecting_from_the_old_plan`
  - 유효 계획 위에서 navigate를 멈춘 채로, 원천 편집으로 계획을 `Err`로 만든다.
  - 그다음 대기를 풀고 다음을 단정한다.
    - 공유 선택이 이전 그대로다.
    - navigation은 pending이 아니고 결과가 없다.
    - `current_stamp`가 옛 계획 stamp 그대로다.
  - 고친 뒤의 새 navigate는 새 stamp로 `Current`이고 그 행을 고른다.
- `plan_error_cancels_pending_presence_without_publishing_old_structure`
  - 선택 검사(presence)를 멈춘 채 계획을 `Err`로 만든다.
  - 옛 구조의 결과가 게시되지 않고, 선택이 `Checking` 그대로임을 단정한다.
  - 고친 뒤에는 새 stamp로 `Present`다.
- 변이 A2(`suspend_document` 호출을 뺌)를 이 병합 트리에서 다시 돌렸다(`cargo test -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`, 02:06:01~02:06:23. 시작 전 여유 commit 12.1 GiB, 다른 빌드 0개).
  - 결과는 잡힘: 위 시험 둘(exit 101).
  - 되돌린 뒤 worktree는 깨끗하다. 실패 시험이 남긴 시험 폴더는 지웠고, 남은 프로세스는 0개다.

## 결함

없음.

## 관찰

r3 리뷰의 관찰 1(F4의 화면이 형식 snapshot의 plan 상태를 먼저 봐야 함)은 그대로 F4로 넘어간다.
