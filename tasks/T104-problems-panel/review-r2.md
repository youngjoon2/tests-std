# T104 r2 리뷰
- task: T104-problems-panel | round: 2 | reviewed_commit: 1f9aaa5038136935684eabdb655a0b446ea87a22
- main_at_review: 5f68119e160167d50606018b4df054680e258ca5 | merge_tree: 89ddcbee2b85b5f89be924b3157e8531e9dcfcbb | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 가벼운(fix-r2). 매니저가 보고가 왔다고 알려 시작했다(17:24, START 보냄). 보고는 17:16에 쓰였는데, 내 감시가 그 뒤에 시작돼 감시로는 잡히지 않았다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 17:25:32에 여유 commit 11.4 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드는 1개였다(규칙의 한도 안).
   - review worktree는 깨끗했다.
   - 보고의 커밋은 dev-a의 HEAD와 같고, 작업 트리는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 5f68119다(T102 병합 뒤). 매니저가 지정한 main이다.
   - `merge --no-ff --no-edit 1f9aaa5`. 충돌은 없다. 시험 병합 커밋은 `0db0a4f`, 트리는 `89ddcbee`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 5f68119`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 22개
     - Paths 12개 승인
     - 통과한 시험 1314개
     - 17:25:33~17:31:26, 최소 여유 commit 6.2 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **r2의 diff**(`git diff 6331018 1f9aaa5`): `crates\hbs_view_problems\src\tests.rs` 하나(+82)다. 제품 코드는 바뀌지 않았다.

## r1 결함의 처리

**F1 [주요] DifferentBytes일 때 "슬롯까지" 결과를 보내지 않는다는 것을 시험하지 않는다** → **고쳐짐.**

- 새 시험 `slot_only_different_bytes_preserves_selection_and_inspected_rows`
  - 슬롯까지인 오류와 정확한 오류를 함께 받는다.
  - 바이트가 같을 때는 슬롯 선택이 `Slot(1,1)`로 가는지 보고, 정확한 행을 골라 기준 선택을 만든다.
  - 그 뒤 설명만 고쳐 TC#·Sequence는 그대로인 편집을 한다. `current_links`가 준비되었고(대기가 아님) `DifferentBytes`인지를 먼저 단정한다.
  - 그 상태에서 다음을 본다.
    - 슬롯 오류의 동작이 `Action::None`이다.
    - 고르기 전후로 공유 선택이 기준 그대로다.
    - 후보 둘은 검사 당시 원문과 줄 번호로 보이고, 고를 수 없다.
    - 검사 요청은 한 번뿐이다.
- 변이(`cargo test -p hbs_view_problems -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`, 17:36:16~17:36:33. 시작 전 여유 commit 11.9 GiB, 다른 빌드 0개). `git checkout`으로 되돌렸고, 남은 프로세스는 0개다. 남은 `t104-problems-*` 폴더 하나는 지웠다.

  | 변이 | 바꾼 것 | 결과 |
  |---|---|---|
  | V6 | 슬롯까지인 결과의 선택에서 `SameBytes` 조건을 뺌 | 잡힘: `slot_only_different_bytes_preserves_selection_and_inspected_rows` |

## 결함

없음.
