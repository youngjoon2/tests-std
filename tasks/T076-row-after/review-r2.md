# T076 r2 리뷰
- task: T076-row-after | round: 2 | reviewed_commit: ccda8a90612cf462cc5ed9e63b35a68655354daa
- main_at_review: ba6351cc809b921c05d0010b41dc5afcdf865e8e | merge_tree: 42a33009593e882683ff5f67e2811e9ec7e6b0d2 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. r1은 막힘 보고(gate 병렬 수 지시 충돌)였고 리뷰하지 않았다. 이것이 이 작업의 첫 리뷰다. 보고를 보고 스스로 시작했다(21:24, START 보냄).

## 수행한 검증

1. **시작 전 확인**(매니저 규칙 20:5x)
   - 21:24:40에 여유 commit 10.4 GiB였다.
   - `review`·`review-3`에서 돌고 있는 cargo·rustc·시험 실행 파일은 0개였다.
   - 그때 돌던 cargo 둘(`cargo test --locked -j 2 -p hbstudio -p hbs_view_slot`)은 UI 트랙 개발자의 것이라 규칙 대상이 아니다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 ba6351c다. 지시서의 기준 935c6c9 뒤에 T074가 병합된 main이다.
   - `switch --detach ba6351c`, `merge --no-ff --no-edit ccda8a9`. 충돌은 없다. 시험 병합 커밋은 `9721a3e`, 트리는 `42a33009`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase ba6351c`).
   - 리뷰어 실행 조건(매니저 21:12 승인)에 따라 같은 프로세스 안의 `cargo` 함수가 clippy·test의 `-j` 값만 2로 바꿨다. 실제 인자는 기록에 남겼다. gate 파일과 다른 인자·단계는 바꾸지 않았다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 7개 승인
     - 통과한 시험 904개
     - 21:24:41~21:30:55, 최소 여유 commit 5.5 GiB(다른 세션의 빌드와 겹친 때)
   - 끝난 뒤 남은 프로세스는 0개다.
4. **바뀐 경로**: 7개(+331/−7)
   - `hbs_doc`: `src\edit.rs`, `src\fixtures.rs`, `fixtures\row-after.csv`, `tests\{edit_contract,edit_properties,row_after_contract}.rs`
   - `docs\interfaces\hbs_doc.md`
   - 매니페스트와 lock은 바뀌지 않았다.
   - r2 커밋 `ccda8a9`는 빈 커밋이다. 트리가 r1 `0741b96`과 같다(`899b75bf`).

## 지시서의 기준

| 기준 | 판단과 근거 |
|---|---|
| 1 공개 표면만으로 "X 바로 뒤" | 맞다. `RowPosition::After(RowId)`를 더했다. `InsertRow`·`DuplicateRow`·`MoveRow`가 같은 `position()`을 거친다. 공개 서명은 바뀌지 않고 enum에 변형 하나를 더했다. `hbs_doc` 밖에서 `RowPosition`을 망라 `match`하는 곳은 없다. |
| 2 B1 재현 | 맞다. `fixtures::ROW_AFTER`(`row-after.csv`)가 T075 report-r1 B1의 재현 입력이다. BOM, CRLF 헤더와 첫 행, LF 주석과 빈 줄, 끝 줄바꿈 없는 마지막 행을 바이트로 둔다. `t075_fixture_inserts_immediately_after_slot_before_comments`가 결과 바이트 전체를 단정한다. 새 행은 첫 데이터 행 바로 뒤, 주석 앞이다. |
| 3 경우마다 시험 | 맞다. `after_preserves_bom_comments_and_every_original_ending_with_explicit_separator`가 80개 조합을 돈다: 주석·빈 줄·뒤 행의 유무, EOF 줄바꿈의 유무, BOM, 원문 LF·CRLF·CR, 지정 separator LF·CRLF. |
| 4 속성 시험 | 맞다. 새 `after_insertion_preserves_arbitrary_tail_bytes_and_undo`가 임의 UTF-8 꼬리(열린 인용·주석·빈 줄 포함) 앞의 고정 앵커 뒤에 넣는다. 넣은 행 밖의 바이트, ID, undo·redo 복원을 본다. 기존 `generated_row_operations_…`도 `After`를 고른다. 오라클은 원문 조각을 잇는 방식이라 제품 알고리즘과 독립이다. |
| 5 설명 문서 | 맞다. 6.2·6.5·7절이 다음을 적는다. 위치의 뜻은 줄바꿈까지 포함한 물리 행 끝 바로 뒤다. 주석·빈 줄을 건너뛰지 않는다. 끝 줄바꿈 없는 EOF에서는 `separator + 새 행 바이트`이고 앞 행의 바이트는 그대로다. 줄바꿈은 기존 지정 separator 규칙을 따른다. 경계를 확인한 뒤 거절한다. 주석·빈 줄의 행·슬롯·TC 소속은 정하지 않는다. 슬롯의 마지막 행은 호출자가 고른다. 자기 `After` 이동은 무변경이다. |
| 6 gate | PASS(위). |

### 구현

- `position()`에 `After(id) => row_span(doc, id)?.end` 한 줄이 더해졌다.
  - `row_span`은 `Before`와 같은 경계 검사를 한다(`LineKind::Unresolved`나 셀을 풀 수 없으면 `UnresolvedRowBoundary`). 그 물리 행의 span 끝을 쓴다.
  - 끝 줄바꿈 없는 EOF의 처리는 기존 `boundary_prefix`(위치가 EOF이고 마지막 줄의 줄바꿈이 없음)가 맡는다. 앞 행의 바이트를 바꾸지 않고 넣는 바이트 앞에 separator를 붙인다.
  - 다수결 같은 새 규칙은 없다.
- `MoveRow`의 무변경 조건 `position == span.start || position == span.end`가 자기 `After`와 바로 앞 행의 `After`를 덮는다.
- 이동 대응(`moved`)의 위치 보정은 기존 식 그대로 `After`에도 맞는다.

## 변이 시험

`cargo test -p hbs_doc -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(21:31:11~21:33:24. 시작 전 같은 확인을 다시 했다: 여유 commit 10.7 GiB, 다른 리뷰 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다. proptest 회귀 파일은 남지 않았다(worktree 깨끗).

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| A1 | `After`가 행의 시작을 씀(곧 `Before`) | 잡힘: 시험 다섯 이상(속성 둘, B1 fixture, 복제·이동, 80개 조합) |
| A2 | `After`가 다음 데이터 행의 시작이나 EOF를 씀(B1이 말한 "다음 행 앞"의 잘못) | 잡힘: 속성 둘, 자기 이동, 복제·이동, B1 fixture |
| A3 | `MoveRow`의 무변경 조건에서 `position == span.end`를 뺌 | 잡힘: `move_after_self_is_a_noop_including_unterminated_eof`, `identical_rows_move_by_id_and_noop_moves_preserve_revision`, 속성 |
| A4 | `After`가 `row_span`의 경계 검사를 건너뜀(물리 줄 끝만 씀) | 잡힘: `row_forms_reject_unresolved_sources_and_destinations_without_changing_history` |

## 결함

없음.

## 관찰

1. `RowPosition`은 `#[non_exhaustive]`가 아니다. 변형을 더하면 이 enum을 망라 `match`하는 소비자는 고쳐야 한다. 지금은 `hbs_doc` 밖에 그런 곳이 없어 영향이 없다(지시서의 "더하기만"과 맞다). 접점 1을 다시 넓힐 때 참고할 일이다.
2. 새 속성 시험의 앵커는 늘 줄바꿈으로 끝나는 첫 데이터 행이다. 끝 줄바꿈 없는 EOF의 `After`는 계약 시험의 80개 조합과 B1 fixture가 맡는다. 기준 3·4를 함께 보면 빠진 경우는 없다.
3. 지시서의 기준 커밋은 935c6c9이고 리뷰는 그 뒤의 main ba6351c 위에서 했다. 그 사이의 T074는 `hbs_doc`을 바꾸지 않았다.
