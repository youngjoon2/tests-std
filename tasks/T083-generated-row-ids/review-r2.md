# T083 r2 리뷰
- task: T083-generated-row-ids | round: 2 | reviewed_commit: 383b440c5e82d31bdd12dd891000d27cba198a79
- main_at_review: 72c8e87bf73e8817619dcf188aa204f973195e9d | merge_tree: b5897a23553ba3eb76c6c1ada0965137250acbc3 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 가벼운(fix-r2). r1은 PASS였고, 이 회차는 매니저가 고친 뜻(결정 기록 39)을 본다. 보고를 보고 스스로 시작했다(00:24, START 보냄).

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 00:24:58에 여유 commit 11.5 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 72c8e87이다. 기준 8fb6657 뒤에 T084가 병합된 main이다.
   - `merge --no-ff --no-edit 383b440`. 충돌은 없다. 시험 병합 커밋은 `a713e40`, 트리는 `b5897a23`이다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 72c8e87`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 6개 승인
     - 통과한 시험 992개
     - 00:25:00~00:31:12, 최소 여유 commit 8.2 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **r2의 diff**(`git diff 18a04f3 383b440`): 4개 파일(+134/−41)
   - `src\generated.rs`
   - `tests\generated_{contract,properties}.rs`
   - `docs\interfaces\hbs_doc.md` §10

## fix-r2의 결정

- **결정 1: 재등장하면 옛 ID 복원**
  - 활성 키 표가 `source_ids`(이 수명에서 처음 발급한 키↔RowId)로 바뀌었다. 키가 사라지거나 비데이터 줄이 되어도 짝을 지우지 않는다.
  - `prepare`는 이미 짝이 있는 키에 그 ID를 다시 준다.
- **결정 2: 다른 키에 주지 않음**
  - 새 ID는 단조 발급기에서만 나온다. 새 짝은 `new_ids`에만 쌓이고, 재생성이 성공한 뒤에만 `source_ids`에 더해진다.
  - 그래서 한 ID는 처음 받은 키 하나에만 붙는다. 대응 없는 후보는 늘 새 ID이고 기억되지 않는다.
- **원자성**
  - `prepare`는 상태를 바꾸지 않는다. 실패하면 문서·짝·발급 상태가 그대로다.
  - 과거 키 표를 매번 복제하지 않는다.
- **결정 4**: §10.2·10.3이 새 뜻으로 바뀌었다(최초 짝, 하나에 하나, 원천 undo 뒤 재생성의 복원). 보장하지 않는 것(다른 생성 수명·독립 파싱·저장 후 재열기와의 비교)은 그대로다. §10.4는 보조 메모리가 이 수명에서 ID를 받은 서로 다른 키 수에 비례하고, 자동으로 줄이지 않는다고 적는다.

## 변이 시험(고친 규칙마다 하나)

`cargo test -p hbs_doc -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(00:31:16~00:32:36. 시작 전 같은 확인을 다시 했다: 여유 commit 11.4 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| R1 | 성공한 재생성 때 짝 표를 이번 새 짝으로 바꿈(사라진 키를 잊음) | 잡힘: 시험 넷 이상(`replacing_a_deleted_key_with_identical_bytes_cannot_take_its_id`, `returning_mapping_or_row_classification_restores_the_keys_first_i…` 포함) |
| R2 | 발급기가 나아가지 않음(새 키가 같은 ID를 받음) | 잡힘: 시험 넷 이상(`deleted_keys_restore_their_first_ids_without_lending_them_to_new_keys` 포함) |

## 결함

없음.

## 관찰

1. 짝 표는 한 생성 수명 동안 줄지 않는다. 형식 편집기(T081)는 줄을 넣을 때마다 새 LineId를 주므로, 오래 열어 둔 문서에서는 지금 줄 수보다 커질 수 있다(§10.4에 적혀 있다). 수명 관리는 T082의 모델이 정한다.
2. T082 결정 3과의 어긋남(r1 리뷰 관찰 1)은 이 회차로 풀렸다. 형식 줄 ID가 같으면 원천 undo·redo 뒤에도 같은 RowId다.
