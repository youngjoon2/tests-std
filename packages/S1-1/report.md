# S1-1 보고
- rev: 14 | package: S1-1 | status: done
- branch: pkg/S1-1 | commit: 05d3c0a2385241bdf8689e0ab3faebead52a0f53 | gate: PASS

## 변경 요약
- `crates/hbs_text/src/document.rs`
  - `TextDocument::parse` 본문을 썼다.
  - `TextError::NotInThisStage`를 지웠다.
  - `LineId::from_raw`와 `TextDocument::from_parts`의 `expect(dead_code)`를 뗐다. 이제 `parse`가 둘을 쓴다.
  - 크레이트 안쪽 도우미 셋을 더했다: `LineId::raw`, `byte_order_mark`, `shape_line`. `shape_line`은 줄 하나의 범위, 내용, 줄바꿈을 만들고 `parse`와 편집 결과가 함께 쓴다.
- `crates/hbs_text/src/buffer.rs`
  - `apply`, `apply_merged`, `undo`, `redo` 본문을 썼다.
  - `EditError::NotInThisStage`를 지웠다.
  - 이력은 양쪽 모두 `VecDeque<Arc<TextDocument>>`이고, 다음 id 계수기는 `Option<u64>`다.
  - Exhausted 단위 시험 3개를 더했다.
- `crates/hbs_text/src/lib.rs`: 크레이트 문서의 "골격" 문구를 고쳤다.
- 시험(`crates/hbs_text/tests/`)
  - `parse/`, `edit/`, `history/`, `support/`를 새로 썼다.
  - `buffer/`와 `document/`의 `NotInThisStage` 시험을 동작 시험으로 바꿨다.
  - 단위 12, 통합 69, 문서 2개가 모두 통과한다.
- 공개 표면(시그니처, 파생 trait, 오류 갈래)은 `NotInThisStage` 두 갈래만 빠지고 그대로다. 의존성 변경은 없다.

## 수용 기준별 근거
1. 계약 9절의 항목. 속성 시험은 모두 `failure_persistence: None`으로 돈다.
   - **UTF-8 왕복(4.1)**
     - `parse::any_bytes_parse_exactly_when_they_are_utf8`: 임의 바이트를 쓰고, 오류 필드는 std `from_utf8`와 비교한다.
     - `parse::any_text_round_trips_with_the_lines_of_section_3`: 줄 표를 시험 쪽 바이트 훑기 `support::expected_shape`와 비교한다.
   - **편집 국소성(4.2)과 줄 id(4.3)**
     - `edit::one_patch_is_local_and_gives_the_ids_of_the_rules`: 앞뒤 바이트, 새 바이트를 해석한 줄, BOM을 본다. id는 4.3 규칙을 시험 쪽에서 따로 적은 `expected_kept`와 비교한다.
     - `edit::several_patches_are_single_patches_from_the_back`: 4.3 8번을 본다. 여러 패치를 한 번에 부른 결과가 뒤쪽부터 한 패치씩 부른 결과와 같고, 한 걸음이다.
     - `edit::undo_and_redo_restore_every_snapshot_and_new_ids_are_never_reused`: 4.3 6, 7번을 본다.
   - **이력 상한(4.4)과 undo·redo 뒤의 확인(6~9번)**
     - 모형 속성 시험 둘: `history::long_sequences_of_edits_merges_undos_and_redos_follow_the_history_rules`(작은 글로 150~450번 호출, 걸음 상한을 넘김)와 `history::sequences_of_large_texts_follow_the_byte_limit`(0~65 MiB, 64 MiB 경계 포함).
     - 두 시험 모두 4.4와 4.7을 그대로 적은 모형과 매 호출 뒤에 비교한다.
     - 예시 시험: 4.4 8번의 30/5/50 MiB 예, 다시 하기의 가장 먼 걸음부터 버리기, 정확히 `HISTORY_BYTES`는 저장하고 +1은 저장하지 않기, 상한을 넘는 스냅샷에서 undo하기, 200걸음과 201걸음.
   - **합치는 편집(4.7)**
     - 속성 시험 `history::one_undo_takes_back_every_change_merged_into_a_step`과 위의 모형 시험.
     - 예시 시험이 1, 3, 5, 6, 7, 8번을 다룬다.
   - **바이트 사례(바이트 리터럴)**: BOM, CRLF, 섞인 줄바꿈, 끝 줄바꿈 없음, 한글, 기본 평면 밖 문자, 맨 앞이 아닌 U+FEFF, 홀로 있는 CR, 3절 표 8행, UTF-8이 아닌 세 경우.
   - **fixture와 해석의 일치**: `Ok(document_lf(t)) == parse(t)`를 예시와 속성 시험 둘로 확인한다.
   - **4.3 사례 표 13행**: `edit::the_ids_of_the_contract_table`.
2. `crates/hbs_text`에 `NotInThisStage`가 없다. 골격의 두 시험은 다음으로 바뀌었다:
   - `buffer::the_edit_calls_move_the_buffer_and_raise_the_revision`
   - `document::positions_of_a_parsed_document_with_a_byte_order_mark_and_crlf`
3. 핵심 gate가 PASS다. hbs_schema와 hbs_script 시험도 함께 돌았다.
4. `from_raw`와 `from_parts`의 시그니처를 지켰고 `expect(dead_code)`를 뗐다. `src/fixtures/`는 고치지 않았다.
5. 결정 6절과 7절 26을 지켰다.
   - 6절 1번: `x\ny`를 넣으면 B는 `yb` 줄에서 id를 지키고 `x`는 새 id를 받는다. 4.3 표의 행으로 시험한다.
   - 6절 3번과 7절 26: 바이트 셈은 저장된 되돌리기·다시 하기 스냅샷만 센다. 네 조작 뒤마다 확인한다. 버리는 순서는 되돌리기 쪽 가장 오래된 것, 그다음 다시 하기 쪽 가장 먼 것이다. 혼자 상한을 넘는 스냅샷은 저장하지 않는다.

변이 확인: 이어 붙는 줄의 규칙을 끄자 `edit::` 시험 4개가 실패했다. 되돌린 뒤 커밋했다.

## 설계 결정과 이유
- **줄 id 계산(`edited_lines`)**
  - 4.3 8번이 "뒤쪽 패치부터 하나씩"이라 그 순서로 계산한다.
  - 패치 앞의 줄은 원래 줄 표로 두고, 패치 뒤의 줄은 문서 끝에서 센 위치로 스택에 둔다. 앞쪽 패치를 적용해도 뒤 줄을 옮기지 않아도 된다.
  - 비용은 줄 수, 패치 정렬, 넣은 글 길이에 비례한다. 중간 글은 만들지 않는다.
  - 결과 `Line`은 최종 바이트에서 `shape_line`으로 만든다. `parse`와 같은 함수다.
  - 새 id는 맨 끝에 줄 순서대로 준다.
- **id 계수기**
  - `new`에서 받은 문서의 가장 큰 id + 1로 시작하고, 늘기만 한다.
  - 다 쓰면 새 id가 필요한 편집이 `Exhausted`를 돌려주고, 버퍼는 그대로다.
- **오류 순서**
  - 모든 범위를 먼저 확인해 `InvalidRange`를 내고, 그다음 겹침을 본다.
  - 겹침은 (시작, 끝)으로 안정 정렬한 뒤 지금까지 가장 멀리 닿은 범위와 비교한다. `first`의 시작은 `second`보다 뒤가 아니다.
  - 겹치는 쌍이 여럿일 때 어느 쌍을 내는지는 시험이 정하지 않는다(계약 5절).
- **삽입 순서**: 안정 정렬 덕분에 같은 위치의 삽입은 준 순서대로 놓이고, 같은 위치에서 시작하는 바꾸기보다 앞에 놓인다(4.2 8번).
- **이력**
  - 걸음마다 스냅샷을 하나 둔다. 되돌리기 쪽은 걸음 전, 다시 하기 쪽은 걸음 뒤의 스냅샷이다.
  - 합칠 걸음이 있는 `apply_merged`는 되돌리기 쪽을 건드리지 않는다.
  - 걸음 수는 새 걸음 뒤에만 확인하고, 바이트는 모든 조작 뒤에 확인한다.
  - 바이트 셈은 매번 다시 계산하고 상태로 들고 있지 않는다.
- **판과 id의 바닥**: 버퍼를 바꾸기 전에 확인한다. 바이트가 그대로인 호출은 판을 쓰지 않으므로 `Ok(changed:false)`다.
- **큰 글 시험**: 수십 MiB를 쓰는 시험 6개는 정적 `Mutex`(`support::one_large_test_at_a_time`)로 한 번에 하나씩만 돈다.
- **원료와 출처**
  - `legacy/crates/hbs_doc`(같은 저장소의 피벗 전 코드)를 읽었다: `src/edit.rs`의 `replace`, `tests/properties.rs`, `tests/edit_properties.rs`의 시험 구성.
  - id 대응 알고리즘은 계약 6절의 차이 때문에 옮기지 않았다. 그대로 옮긴 코드도, 바깥에서 가져온 코드도 없다.

## gate 출력
```
test history::sequences_of_large_texts_follow_the_byte_limit ... ok

test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.65s

   Doc-tests hbs_schema

running 1 test
test crates\hbs_schema\src\decimal.rs - decimal::Decimal (line 12) - compile fail ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

   Doc-tests hbs_script

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_text

running 2 tests
test crates\hbs_text\src\document.rs - document::LineId (line 18) - compile fail ... ok
test crates\hbs_text\src\document.rs - document::LineId (line 26) - compile fail ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **계약과 다른 점**: 없음.
- **문서를 글자 그대로 읽은 곳 (요청 1)**
  - 같은 글로 바꾸는 패치가 줄바꿈을 넘고, 같은 호출의 다른 패치가 바이트를 바꾸면, 그 패치에도 4.3 3번을 그대로 적용한다.
  - 예: `a\nb\nc\n`에 `[0..4 → "a\nb\n", 4..5 → "x"]`이면 id는 A, 새 id, C다(`edit::a_patch_that_rewrites_the_same_lines_follows_the_rules_inside_a_changing_call`).
  - 같은 패치를 혼자 부르면 4.2 5번대로 아무것도 바뀌지 않는다. 그래서 이 경우만 "한 패치씩 부른 결과"와 다르고, 여러 패치 속성 시험은 그런 입력을 건너뛴다(`prop_assume`).
- **4.4 9번의 redo 경우**
  - "`redo`가 떠나는 스냅샷이 혼자 상한을 넘는" 경우는 이 표면에서 생길 수 없다. 저장된 스냅샷은 모두 상한 이하라서 지금 스냅샷이 상한을 넘으려면 직전 조작이 편집이어야 하고, 편집은 다시 하기를 비운다.
  - 그래서 그 경우의 예시 시험은 없다. 코드는 undo와 같은 `keep` 함수를 쓴다.
- **범위 밖에 남은 글**
  - `crates/hbs_script/tests/lossless/mod.rs`의 머리 주석이 아직 "`TextDocument::parse` is a stage stub"이라고 적혀 있다.
  - 같은 파일은 BOM+CRLF 파일과 섞인 줄바꿈 파일의 실제 바이트 위치를 다른 꾸러미가 확인한다고 적었다. 이 꾸러미에서는 하지 않았다.
  - `docs/interfaces/hbs_text.md` 2절의 골격 표와 `NotInThisStage` 언급은 결정 6절 7번대로 리드가 정리할 몫이다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. 위의 "같은 글로 바꾸는 패치" 읽기를 확정해 달라. 다르게 정하면 `edited_lines`에서 바이트가 같은 패치를 건너뛰는 한 줄과 예시 시험 하나만 바뀐다.
2. hbs_script lossless 주석 정리와, 두 바이트 사례 파일을 `parse`로 읽어 바이트 위치를 확인하는 일을 해당 꾸러미 지시에 넣어 달라.
