# T081 r2 리뷰
- task: T081-script-import-edit | round: 2 | reviewed_commit: 810fb9eeda38d0f6113d9e4c1ccc12f39e9408cd
- main_at_review: 4e642fdc028b326b096d6e054874dca3f93a0214 | merge_tree: 08539d05ae66938d30f3af085ced09686a700f12 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. r1은 막힘 보고(B1)였고 리뷰하지 않았다. 이것이 이 작업의 첫 리뷰다. 보고를 보고 스스로 시작했다(22:51, START 보냄).

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 22:52:28에 여유 commit 10.1 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 4e642fd다. 지시서의 기준 dc08277 뒤에 T080(gate의 `-j 2`)과 문서 커밋이 들어온 main이다.
   - `switch --detach 4e642fd`, `merge --no-ff --no-edit 810fb9e`. 충돌은 없다. 시험 병합 커밋은 `c383218`, 트리는 `08539d05`다.
3. **gate**
   - main의 `tools\gate.ps1`을 감싸지 않고 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 4e642fd`). T080 뒤로 gate가 clippy·test에 `-j 2`를 넘긴다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 15개 승인
     - 통과한 시험 946개
     - 22:52:29~22:58:46, 최소 여유 commit 3.2 GiB(다른 세션의 빌드와 겹친 때)
   - 끝난 뒤 남은 프로세스는 0개다.
4. **바뀐 경로**: 15개(+2944/−5)
   - `hbs_script`: `src\{edit,edit_source,form,import,fixtures,lib,parse,value}.rs`, `tests\{edit_contract,import_contract,import_edit_properties,import_prerequisites}.rs`, `tests\support\mod.rs`, `examples\measure_import_edit.rs`
   - `docs\interfaces\hbs_script.md`
   - 매니페스트와 lock은 바뀌지 않았다. 일반 의존은 `hbs_doc`, dev 의존은 기존 proptest뿐이다.

## fix-r2의 결정

- **결정 1: 경계를 지킬 수 없으면 거절**
  - `import.rs::check_boundaries`가 헤더를 뺀 출력 순서에서 모든 이웃 쌍을 본다. 부분 결과를 만들기 전에 `ImportError::Boundary { previous_csv_line, next_csv_line, reason }`를 돌려준다. 원래 CSV는 바뀌지 않는다.
  - 생성 규칙과 형식 표현은 바뀌지 않았다.
  - 헤더를 건너뛰는 것이 맞는지 생성 코드와 대조했다. `generate.rs`는 헤더를 늘 맨 앞에 쓰고 원천 줄을 차례로 쓴다. 그래서 생성 CSV에서 원래 헤더 앞의 줄과 뒤의 줄은 이웃이다. 원래 헤더를 사이에 둔 raw `\r`와 빈 줄도 합쳐지고, 검사가 그것을 잡는다.
- **결정 2: 같은 꼴을 빠짐없이 막기**
  - 검사가 보는 것은 앞 출력의 끝(raw는 원래 끝, 나머지는 LF)과 뒤 출력의 시작(빈 줄과 LF로 시작하는 raw)이다. B1의 최소 입력에만 맞춘 것이 아니다.
  - 속성 시험 `mixed_csv_preserves_cells_raw_order_and_physical_line_count`와 `arbitrary_utf8_csv_tail_is_lossless_when_raw_and_refusals_identify_the_join`(고정 seed `0x81_02`, 각 256회)은 다음을 단정한다.
    - 성공하면 `assert_import`(물리 줄 수, 셀, raw 바이트, 순서, 결정성)
    - 실패하면 `Boundary`만 허용한다. 앞 줄이 raw이고 단독 CR(또는 끝 없음)이며, 뒤 줄이 빈 줄이거나 LF로 시작한다.
  - 생성기는 CR·CRLF·LF 끝, 빈 줄, 공백 줄, 깨진 줄, 헤더 앞 `" \r"`를 섞는다.
- **결정 3**: 접점 12 문서 6.1절에 거절 사유 둘, `broken\r\r`의 예와 줄 번호, 헤더를 건너뛰는 경우가 있다. 6절과 9절에 가정하면 안 되는 것(원래 인용·BOM·구조 행 줄바꿈의 보존, 부모 변경 목록만으로 실행 영향을 앎)이 있다.

## 지시서의 기준(골라 본 것)

- **기준 6·7(raw와 번호)**: `classify`는 다음을 모두 만족하는 줄만 구조 행으로 둔다: Data, 열 수 진단 없음, 여섯 셀 확정, 셀 CR/LF 없음, 빈 Command 아님, TC·Sequence가 `Input::Value`. 그 밖은 raw이고 이유가 붙는다. Params·시간 의미 진단만으로는 raw가 되지 않는다.
- **기준 11~13(편집 모델)**
  - `Editor::apply`는 로컬 문서와 로컬 `next_id`로 차례로 적용하고, 오류면 아무것도 바꾸지 않고 돌아간다(원자성).
  - 무변경은 내용과 ID 대응이 모두 같을 때만이다.
  - 새 편집이 redo를 비운다.
  - revision은 apply·undo·redo마다 새 값이다.
- **기준 15**: 같은 값 쓰기는 원래 인용을 둔다.
- **기준 16**: 새 separator는 LF·CRLF만 받는다.
- **기준 17**: `reparented`는 직접 건드린 줄을 빼고, 부모 LineId가 바뀐 줄만 결과 순서로 준다.
- **기준 18**: 보고서에 T072 F1(P3 변이)의 실패 확인이 있다.

## 변이 시험

`cargo test -p hbs_script -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다(22:59:07~23:01:22. 시작 전 같은 확인을 다시 했다: 여유 commit 9.9 GiB, 다른 리뷰 빌드 0개, 다른 cargo 빌드 1개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| I1 | 단독 CR + LF 시작의 합쳐짐을 보지 않음 | 잡힘: 시험 넷(속성 둘, 헤더 건너뛰기 계약, B1 계약) |
| I2 | 헤더를 이웃 검사에서 건너뛰지 않음 | 잡힘: `every_generated_neighbor_boundary_is_checked_even_across_the_removed_header`, 혼합 속성 |
| I3 | TC·Sequence가 읽히지 않아도 구조 행으로 | 잡힘: `numbers_are_never_repaired_…`, 속성 둘 |
| E1 | 내용만 같으면 ID가 달라도 무변경 | 잡힘: `moving_identical_lines_is_a_real_identity_change` |
| E2 | 새 편집이 redo를 비우지 않음 | 잡힘: `rejection_rolls_back_source_ids_allocation_history_and_revision` |
| E3 | 직접 건드린 줄도 `reparented`에 넣음 | 잡힘: `moved_or_edited_rows_are_not_reported_as_untouched_reparenting` |
| E4 | 편집의 BoundaryCollision 검사를 뺌 | 잡힘: `source_boundary_collisions_and_bad_new_line_values_are_explicit` |
| E5 | 같은 값 쓰기도 다시 씀(인용이 바뀜) | 잡힘: `same_values_and_net_neutral_batches_preserve_quotes_revision_and_redo` |
| E6 | separator로 단독 CR(과 그 밖)을 받음 | 잡힘: `inserting_each_kind_uses_its_indent_and_explicit_separator` |

## 결함

없음.

## 관찰

1. 다시 생성한 CSV에서는 헤더가 늘 맨 앞이다. 원래 헤더 앞에 있던 주석·빈 줄·raw는 헤더 뒤로 간다. 물리 줄 수와 헤더 밖 줄들의 상대 순서는 같다. 이것은 T072의 생성 규칙이고, 기준 5의 "같은 상대 위치"를 헤더 밖 줄들 사이의 순서로 읽은 것이다. 첫 생성 차이를 보이는 F3/F4가 이 이동을 사용자에게 보여야 한다.
2. 보고서의 Instruction-Rev는 12다. 기준 dc08277 때의 판이다(main은 지금 13).
3. `hbs_script`는 순수 모듈이고 시험에 파일 IO가 없어, 두 번째 실행 맥락은 해당이 없다.
