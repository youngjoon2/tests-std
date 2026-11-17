# T083 r1 리뷰
- task: T083-generated-row-ids | round: 1 | reviewed_commit: 18a04f30a2137da614145b24448605d497b52a04
- main_at_review: 8fb66577a2be3044b82d2908387734cd1f6b069c | merge_tree: 0a4e5db996e8f69e07ff117abecec95bba306770 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(23:39, START 보냄).

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 23:39:40에 여유 commit 12.3 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 8fb6657이다.
   - `merge --no-ff --no-edit 18a04f3`. 충돌은 없다. 시험 병합 커밋은 `deb09a4`, 트리는 `0a4e5db9`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 8fb6657`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 6개 승인
     - 통과한 시험 975개
     - 23:39:41~23:44:49, 최소 여유 commit 9.7 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **바뀐 경로**: 6개(+759, 삭제 0)
   - `hbs_doc`: `src\{generated,fixtures,lib}.rs`, `tests\generated_{contract,properties}.rs`
   - `docs\interfaces\hbs_doc.md`
   - 매니페스트와 lock은 바뀌지 않았다. `hbs_doc`은 `hbs_script`를 모른다(K는 호출자의 키).

## 지시서의 제약과 기준

- **더하기만**: `lib.rs`는 `mod generated`와 그 공개 둘만 더했다. 기존 Document·Editor·RowId의 코드와 시험 기대는 바뀌지 않았다(diff에 삭제 0).
- **행 ID는 불투명**: ID 값은 `prepare` 안의 단조 발급기(`next_id`)만 만든다. 키를 ID 값으로 바꾸는 길이 없다.
- **무손실**: `Document::parse`를 그대로 쓴다. 해석한 바이트가 입력이다.
- **ID 유일성과 미재사용**
  - 같은 키를 두 물리 줄에 붙인 입력은 `DuplicateSource`로 거절한다(비데이터 줄 포함).
  - 직전 성공 스냅샷의 활성 키만 ID를 이어받고, 나머지는 새로 발급한다. 그래서 한 문서 안에서 ID가 겹치지 않는다.
  - 사라지거나 후보에서 빠진 키는 활성 표에서 빠지고, 발급기는 단조이므로 그 ID는 다시 나오지 않는다.
- **원자성**: `regenerate`는 새 상태를 지역 값으로 다 만든 뒤 한 번 교체한다. 실패하면 스냅샷·활성 표·발급 상태가 그대로다.
- **ID 쓰기**
  - `assign_ids`(기존 비공개 함수)는 새로 해석한 문서의 연속 ID(`ids[id.0 - 1]`)를 바꿔 넣고, 행 색인과 슬롯 구조를 다시 만든다. `prepare`가 늘 새로 해석하므로 그 전제가 지켜진다.
  - 스냅샷을 `Editor::new`에 넣으면 그 Editor는 최대 ID 다음부터 발급하므로 겹치지 않는다.
- **미확정 경계**: 새 경로는 편집이 아니다. 기존 `Editor::MoveRow`의 `UnresolvedRowBoundary` 거절을 시험이 그대로 확인한다.
- **기준 5**: 접점 1 문서 §10에 소유권·표면, 모델이 `csv_to_source`로 키를 만드는 법, 유지·발급·소멸 규칙, 오류의 검사 순서가 있다. 보장하지 않는 것(한 수명 밖의 비교, undo·revision, `same_content`의 바이트 비교, CSV 편집 계약의 완화 없음, hilbench 의미 없음)도 있다.

## 변이 시험

`cargo test -p hbs_doc -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(23:45:10~23:48:05. 시작 전 같은 확인을 다시 했다: 여유 commit 12.1 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| G1 | 직전 ID를 이어받지 않음(늘 새 ID) | 잡힘: 시험 넷 이상 |
| G2 | 활성 키를 기록하지 않음 | 잡힘: 시험 넷 이상(`deleted_keys_and_reappearing_keys_never_reuse_retired_ids` 포함) |
| G3 | 중복 키를 받음 | 잡힘: `invalid_mapping_and_encoding_reject_atomically_with_specific_errors`, 속성 |
| G4 | 사라진 키를 다음 활성 표로 넘김(재등장 때 옛 ID) | 잡힘: `losing_mapping_or_row_classification_retires_identity`, `deleted_keys_…`, 속성, 단위 |
| G5 | 대응표 길이 검사를 뺌 | 잡힘: `invalid_mapping_…`, 속성 |

## 결함

없음.

## 관찰

1. **T082에 넘길 것: 지운 줄을 undo로 되살린 경우**
   - §10.2·10.3은 "원천 undo로 삭제된 키가 돌아와도 재생성하면 새 ID"라고 정한다. 이 작업의 기준 1("사라진 줄의 ID는 다시 나오지 않는다")을 그대로 따른 것이다.
   - 그런데 T082 지시서의 결정 3에는 두 문장이 함께 있다: "형식 줄 ID가 같은 … 행은 생성 CSV에서도 같은 RowId다 … undo·redo를 넘어서다"와 "지운 줄의 RowId는 다시 나오지 않는다". T081의 형식 편집기는 지운 줄을 undo로 되살리면 같은 형식 LineId를 돌려준다. 이 경우 두 문장이 서로 다른 답을 요구한다.
   - 이 경로로는 새 RowId가 된다. `GeneratedDocument`는 `Clone`이 아니라서 모델이 이력 단계마다 발급 상태를 보관해 되돌리는 길도 없다.
   - T082 r2를 보내기 전에 어느 쪽인지 정해 두어야 한다. 새 RowId를 받아들이면 공유 선택이 그 줄을 놓친다.
2. `hbs_doc`은 순수 모듈이고 새 시험에 파일 IO가 없어, 두 번째 실행 맥락은 해당이 없다.
