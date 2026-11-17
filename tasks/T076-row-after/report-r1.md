# T076 r1 보고
- Instruction-Rev: 12
- task: T076-row-after | round: 1 | status: blocked
- branch: task/T076-row-after | commit: 0741b960eca476e2f29caab3cd96a50103de5102 | gate: FAIL

## 변경 요약

접점 1에 `RowPosition::After(RowId)`를 추가했다. InsertRow·DuplicateRow·MoveRow가 대상 행의 줄바꿈까지 포함한 물리 행 끝 바로 뒤를 지정할 수 있다. 뒤따르던 주석·빈 줄은 새 행 아래에 그대로 남는다. 기존 Before/End의 뜻, 공개 함수·편집 서명, separator 정책은 바꾸지 않았다.

구현·문서·공용 fixture와 시험은 커밋했다. `hbs_doc` 전체 시험은 94 passed, 실패·무시 0이다. **전체 gate는 실행하지 못했다.** 지시서의 `-j 2` 제한과 gate의 고정 `-j 4`가 충돌하며, `tools/gate.ps1`은 허용된 수정 경로가 아니다. gate의 실제 실패를 관찰했다는 뜻이 아니라, gate 통과를 주장할 수 없어 머리와 마지막 보고 표기를 FAIL로 두었다. 이 충돌을 해소해야 수용 기준 6을 완료할 수 있다.

## 수용 기준별 근거

| 기준 | 상태와 근거 |
|---|---|
| 1 | 구현됨. `src/edit.rs`의 공개 `RowPosition::After`와 공통 위치 해석에 추가했다. 공개 표면만 사용하는 `t075_fixture_inserts_immediately_after_slot_before_comments`가 실제 InsertRow 호출을 수행한다. |
| 2 | 통과. 같은 시험이 T075 B1의 정확한 BOM·CRLF/LF·끝 줄바꿈 없는 입력과 새 행→주석→빈 줄→다음 행의 결과 전체 바이트를 단정한다. |
| 3 | 통과. `after_preserves_bom_comments_and_every_original_ending_with_explicit_separator`의 80개 조합: BOM 유무, 헤더 LF/CRLF, 대상 행 LF/CRLF/CR/끝 줄바꿈 없음, EOF/주석·빈 줄/후속 데이터 행, 지정 separator LF/CRLF. 삽입 밖 접두·접미 바이트와 기존 ID, 새 ID, undo/redo를 확인한다. |
| 4 | 통과. `after_insertion_preserves_arbitrary_tail_bytes_and_undo`가 임의 UTF-8 꼬리(깨진 CSV 포함) 앞 확정 행 뒤 삽입을 512회 수행하며 삽입 밖 바이트·ID·undo/redo를 확인한다. 기존 `generated_row_operations_preserve_all_other_bytes_ids_and_reparse`에도 After를 추가해 최대 8행의 BOM·혼합 줄바꿈·EOF 문서를 독립 원문 조각 모델과 대조한다(512회). |
| 5 | 작성됨. `docs/interfaces/hbs_doc.md` 6.2절에 위치·separator·EOF 경계 추가·주석/빈 줄 소속 비보장·자기 After 이동·enum 확장 주의, 6.5절에 거절, 7절에 공용 fixture와 시험을 적었다. |
| 6 | 미완료. 아래 B1 때문에 전체 gate 미실행. 부분 시험 통과를 gate PASS로 대체하지 않았다. |

추가 회귀 시험:

- `duplicate_and_move_after_use_existing_bytes_separator_and_identity_rules`: 복제/양방향 이동, 주석·빈 줄, 기존 CRLF 보존, 끝 줄바꿈 없는 행의 중간 복제·이동과 EOF 자기 복제, ID·undo/redo.
- `move_after_self_is_a_noop_including_unterminated_eof`: 자기 뒤 이동은 경계 검사 후 revision·이력 불변.
- `after_missing_row_and_invalid_separators_are_atomic_rejections`: 사라진 ID는 MissingRow, None/CR separator는 InvalidSeparator, 상태 불변.
- 기존 `row_forms_reject_unresolved_sources_and_destinations_without_changing_history`에 After 원본/목적지를 추가했다. 열린 인용 시작·이후 물리 줄, 미종결 EOF, 자기 위치와 복합 편집의 원자적 거절·undo/redo 유지를 확인한다.

## 설계 결정과 이유

기존 위치 enum에 한 variant를 더하고 공통 `position`에서 기존 `row_span`의 `end`를 사용한다. 물리 오프셋만으로 인용 경계를 확정하지 않도록 Before와 같은 경계 검사를 공유한다. 삽입·복제·이동 각각에 별도 경로를 만들지 않았다.

끝 줄바꿈 없는 EOF 뒤에 넣을 때는 기존 `boundary_prefix`가 삽입 문자열 맨 앞에 호출자가 지정한 separator를 붙인다. InsertRow 자체는 지정 separator로 끝난다. 기존 행 바이트는 그대로이며 추가한 경계와 새 행 모두 한 번의 undo로 제거된다. 복제·이동도 기존 원본 줄바꿈 보존 규칙을 그대로 따른다. 다수결·환경 설정·fallback을 추가하지 않았다.

After는 행/슬롯/TC의 마지막 행을 찾거나 주석 소속을 결정하는 API가 아니다. 그 판단은 호출자에게 남는다. 기존 함수 서명과 Before/End의 뜻은 유지되지만 enum을 exhaustive match하는 소비자는 After 분기가 필요하다. 다른 모듈 및 T075 적용은 변경하지 않았다.

### B1. gate의 병렬 수와 지시서가 충돌한다

지시서의 그 밖의 제약은 “cargo는 자기 worktree 안에서 한 번에 하나만, `-j 2`로 돌린다”이다. 현재 `tools/gate.ps1` 347행 clippy와 352행 test 호출은 모두 `'-j', '4'`를 직접 지정한다. gate에는 병렬 수 인자가 없고 수정 가능/보호 경로는 hbs_doc와 접점 문서뿐이다.

고정 인자를 우회하는 래퍼, gate 사본, 환경 변수, 범위 밖 도구 변경을 만들지 않았다. 사용자에게 지시 충돌을 설명하고 “tools/gate.ps1을 수정 범위에 추가하여 -j 2로 변경” 또는 “이번 gate 실행에 한해 -j 4 허용”을 질문했다. 이 보고 시점에는 답을 받지 않았으며 턴 안에서 답을 기다리지 않고 blocked로 보고한다.

## gate 출력

없음. B1 때문에 지시된 gate 명령을 시작하지 않았다. `[gate] FAIL`이나 `[gate] PASS` 출력을 생성·관찰하지 않았다. 전체 workspace의 format/clippy/tests/dependencies/paths 통과는 아직 미확인이다.

수행한 부분 검증:

~~~text
cargo fmt -p hbs_doc
cargo test --locked -p hbs_doc -j 2
git diff --check
~~~

각 명령 전에 자기 worktree에서 `. .\ops\env.ps1`을 실행해 Rust 1.98.1 MSVC를 확인했다. cargo는 순차 실행했다. 전체 hbs_doc 시험 94 passed, 실패·무시 0이며 원본 로그는 `target/T076-r1-hbs-doc.log`에 있다. gate 대신으로 주장하지 않는다.

마지막 시험 출력 그대로:

~~~text
     Running tests\row_after_contract.rs (target\debug\deps\row_after_contract-d9f5ccdf967d4802.exe)

running 5 tests
test move_after_self_is_a_noop_including_unterminated_eof ... ok
test after_missing_row_and_invalid_separators_are_atomic_rejections ... ok
test t075_fixture_inserts_immediately_after_slot_before_comments ... ok
test duplicate_and_move_after_use_existing_bytes_separator_and_identity_rules ... ok
test after_preserves_bom_comments_and_every_original_ending_with_explicit_separator ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

   Doc-tests hbs_doc

running 1 test
test crates\hbs_doc\src\lib.rs - (line 5) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

running 2 tests
test crates\hbs_doc\src\model.rs - model::RowId (line 173) - compile fail ... ok
test crates\hbs_doc\src\edit.rs - edit::Revision (line 20) - compile fail ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.56s

all doctests ran in 3.28s; merged doctests compilation took 2.24s
~~~

초기 집중 시험에서는 새 이동 시험의 기대 ID 순서를 잘못 적어 1개 실패했다. 두 번째 행을 첫 행 뒤 주석 앞에 옮기면 데이터 행의 순서는 유지되는데 반전으로 기대했던 오류다. 기대값을 고쳤으며 제품 구현은 바꾸지 않았다. 이후 새 계약 시험 5개와 전체 94개 모두 통과했다.

## 접점

접점 1 추가 제안: `RowPosition::After(RowId)`. 설명은 `docs/interfaces/hbs_doc.md` 6.2·6.5·7절, 컴파일되는 공개 표면은 `crates/hbs_doc/src/edit.rs`다. 기존 공개 편집 명령이 그대로 이 위치를 받는다.

공용 fixture는 `hbs_doc::fixtures::ROW_AFTER`이며 `ALL`에도 포함했다. 원본은 `crates/hbs_doc/fixtures/row-after.csv`(123 bytes, BOM, CRLF 2개, 단독 LF 2개, 끝 줄바꿈 없음)다. 모델/UI 시험에서 파일 IO 없이 사용할 수 있다. `tests/row_after_contract.rs`가 T075 입력과 공개 편집 사용 예를 제공한다. 리뷰·병합 전 제안 상태다.

## 지시서와 다른 점, 남은 것

수용 기준 1~5 구현·부분 검증을 마쳤고, 기준 6의 전체 gate만 B1로 남았다. gate 선행 완료 대신 AGENTS.md 7절의 차단 시 중간 커밋·보고 절차를 적용했다. 코드 변경은 허용된 7개 파일뿐이며 작업 트리는 깨끗하다. T075 서비스 적용은 이번 범위 밖이고 변경하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·매니페스트·Cargo.lock 변경 없음. 외부 코드 복사 없음. 기존 내부 편집 경로를 재사용하고 시험을 직접 작성했다. 가짜 재현 입력은 T075 보고서 B1 및 해당 작업의 재현 시험과 동일하다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. 기존 CSV 표기·혼합 줄바꿈·BOM의 연동 미검증 상태를 그대로 둔다. 이 변경은 Studio의 바이트 위치·편집 계약이며 hilbench 실행 가능·검사 통과·HW 결과를 주장하지 않는다. 실제 프로세스 실행, 장비 접근, 화면 읽기, 데스크톱 입력 합성은 하지 않았다.

## 매니저에게 요청

B1 해소를 위해 gate를 -j 2로 실행할 수 있도록 `tools/gate.ps1` 수정 범위/보호 경로를 승인하거나, 이번 gate에 한해 기존 -j 4 사용을 허용하는 지시가 필요하다. 지시를 받은 뒤 전체 gate를 수행하고 후속 회차에 보고하겠다. 다른 접점·의존성 요청은 없다.

## 사용자 지시

> [dev-a] T076 r1: D:\hbstudio-wt\coord\tasks\T076-row-after\brief.md를 읽고 수행
