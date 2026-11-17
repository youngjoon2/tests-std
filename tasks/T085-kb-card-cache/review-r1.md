# T085 r1 리뷰
- task: T085-kb-card-cache | round: 1 | reviewed_commit: 29080e8479e574efd3bae16b59a0b29ecda6bf3a
- main_at_review: bb939e11f62a2dff082be0e66c18fb477638aba2 | merge_tree: 7cc60adf45ea95499d838a07342249deadf43550 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 가벼운. 보고를 보고 스스로 시작했다(00:40, START 보냄).

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 00:41:59에 여유 commit 10.5 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 bb939e1이다. 기준 72c8e87 뒤에 T083이 병합된 main이다.
   - `merge --no-ff --no-edit 29080e8`. 충돌은 없다. 시험 병합 커밋은 `73d8ed2`, 트리는 `7cc60adf`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase bb939e1`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 4개 승인
     - 통과한 시험 998개
     - 00:42:03~00:48:42, 최소 여유 commit 6.4 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **바뀐 것**: 4개 파일(+307/−39)
   - `hbs_project`: `src\knowledge.rs`(주석 한 줄), `src\knowledge\cards.rs`, `src\knowledge\cards_tests.rs`
   - `docs\interfaces\hbs_project.md` 13.6절
   - 매니페스트와 lock은 바뀌지 않았다.

## 지시서의 목표와 제약

- **밀어내기(목표 1, 기준 1)**
  - 캐시는 완료한 결과(성공과 실패) 여덟 건을 LRU 순서로 둔다. 캐시 적중(alias로 고른 경우 포함)과 조회 완료가 최근 사용이다.
  - 새 조회를 실제로 시작할 때 가득 찼으면 가장 오래된 한 건을 밀어낸다. `CacheLimit` 거절은 없어졌다.
- **진행 중 조회와 밀어내기(기준 3)**: 진행 중 조회는 캐시 밖의 한 자리라서 밀려나지 않는다. 대기 요청을 바꾸는 것만으로는 밀어내지 않는다. 완료한 결과는 선택을 벗어났어도 같은 지식이면 최근 항목으로 들어간다(13.6절에 적혀 있다).
- **다시 시도(목표 2, 기준 2)**
  - `retry_card`는 지금 선택이 낡지 않은 `Failed`이고 공급이 `Loaded`일 때만 받는다(true). 그 밖은 false이고 조회가 없다.
  - 받은 재시도는 T084의 실행 자리와 마지막 대기 한 자리 규칙을 그대로 따른다.
  - 캐시의 실패는 재시도 조회가 실제로 시작될 때만 뺀다. 그래서 대기 중인 재시도가 다른 선택으로 대신되면 실패가 그대로 남고, 다시 골라도 저절로 재시도하지 않는다.
- **자동으로 다시 묻지 않음**: 폴링, 시간 경과 뒤 재시도, 실패의 반복이 없다. 성공한 카드(부분 카드 포함)는 재시도의 대상이 아니다. 낡음 규칙은 T084 그대로다.
- **기준 5**: 접점 2 문서 13.6절이 위 규칙을 적는다. `CacheLimit`가 표에서 빠졌다.

## 변이 시험(고친 규칙마다)

`cargo test -p hbs_project -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(00:48:46~00:50:07. 시작 전 같은 확인을 다시 했다: 여유 commit 8.5 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| L1 | 가득 찼을 때 가장 새 항목을 밀어냄 | 잡힘: `full_cache_evicts_least_recently_used_and_alias_hit_refreshes_use`, `eviction_keeps_active_query_and_caches_completion_before_latest_waiter` |
| L2 | 캐시 적중이 최근 사용을 갱신하지 않음 | 잡힘: 같은 시험 둘 |
| L3 | 재시도가 조회를 대기에 넣지 않음 | 잡힘: 시험 셋(`failed_card_retries_once_per_explicit_request_and_replaces_cached_failure` 포함) |
| L4 | 실패를 캐시에 넣지 않음(다시 고르면 저절로 다시 조회) | 잡힘: 시험 넷 |

## 결함

없음.

## 관찰

없음. M2-D는 `retry_card`의 false(받지 않음)를 화면에서 구별해 보여야 한다. 13.6절에 그 경우들이 있다.
