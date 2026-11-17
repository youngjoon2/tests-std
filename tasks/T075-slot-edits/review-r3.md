# T075 r3 리뷰
- task: T075-slot-edits | round: 3 | reviewed_commit: cc0fb83ec36918619c0a3a17a1b2d2f415d9da54
- main_at_review: 58e62db2c67c958b75040e181175f269b94e9142 | merge_tree: 2b067067f73553a0ac64a8c0667108e444a43e2f | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 가벼운(fix-r3). 보고를 보고 스스로 시작했다(23:04, START 보냄).

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 23:05:22에 여유 commit 10.1 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 58e62db다. 브랜치 기준 93c8341 뒤에 T078·T080·T081과 문서 커밋이 들어온 main이다.
   - `switch --detach 58e62db`, `merge --no-ff --no-edit cc0fb83`. 충돌은 없다. 시험 병합 커밋은 `975f1a1`, 트리는 `2b067067`이다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 58e62db`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 8개 승인
     - 통과한 시험 961개
     - 23:05:24~23:10:40, 최소 여유 commit 6.8 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **바뀐 것**: r3은 `crates\hbs_project\src\service\tests\slot_commands.rs` 한 파일에 35줄을 더했다(`git diff c29d767 cc0fb83`). 제품 코드와 문서는 r2 그대로다.

## r2 결함의 처리

**F1 [주요] 대신된 요청의 늦은 결과가 지금 미리보기로 게시되지 않는다는 것을 시험이 보지 않는다** → **고쳐짐.**

- `latest_request_wins_and_catalog_generation_invalidates_without_retargeting`이 마지막 요청의 계산을 따로 멈춘다(두 번째 `pause_next`). 그다음 앞 계산만 풀어 준다.
- `run_until_parked` 뒤 다음을 단정한다.
  - 두 번째 정지 훅이 소비되었다. 앞 계산의 완료 처리가 끝나 마지막 계산이 시작되었다는 뜻이다.
  - 지금 미리보기의 ID는 마지막 요청이고, stamp가 같고, freshness가 `Current`다.
  - 상태가 `Calculating`이다.
  - 그때 반영은 `NotReady`다. 원문·stamp·undo·redo가 그대로다.
- 두 요청의 stamp와 지식 세대가 같으므로, freshness 거절이 잘못된 게시를 가리지 않는다.
- 변이 S7(완료 처리의 `&& state.id == id`를 뺌)을 이 병합 트리에서 다시 돌렸다(`cargo test -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`, 23:10:43~23:11:00. 시작 전 여유 commit 13.5 GiB, 다른 빌드 0개). 결과는 잡힘: 위 시험 하나(exit 101). 되돌린 뒤 worktree는 깨끗하고, 남은 프로세스는 0개다.

## 결함

없음.

## 관찰

1. 이 병합 트리에서 `hbs_project`의 시험은 135개다(보고서는 134). main에 먼저 들어온 T078이 `hbs_project`에 시험 하나를 더했기 때문이다.
2. 보고서 96행의 지적은 맞다. 브랜치의 `tools\gate.ps1`은 기준 93c8341의 것이라 `-j 4`다. 리뷰는 main(T080 뒤)의 gate로 했다.
