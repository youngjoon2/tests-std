# T081 r2 보고
- Instruction-Rev: 12
- task: T081-script-import-edit | round: 2 | status: done
- branch: task/T081-script-import-edit | commit: 810fb9eeda38d0f6113d9e4c1ccc12f39e9408cd | gate: PASS
- base: dc082770e7e89074570cd29e8fac019c967c9309
- r1: 27623e31a18429b8b985ee45d037a61555b07a42 위에 이어서 커밋. rebase 없음.

## 변경 요약

CSV 가져오기와 형식 원천 편집 모델을 구현했다. r1의 B1은 fix-r2 결정대로 원인과 원래 CSV의 두 줄 번호를 가진 거절이다. 입력을 수정하거나 부분 결과를 내지 않는다.

- `import.rs`: CSV 읽기·구조/raw 분류·연속 블록·공통 창·원래 CSV 줄 대응표·raw 사유·출력 경계 거절.
- `edit.rs`: Editor, 불변 스냅샷, 원자적 묶음, undo/redo, Revision, 줄 ID, untouched 부모 변경 보고.
- `edit_source.rs`: UTF-8 치환, ID 연결, 줄 넣기·삭제·복제·이동과 명시적 줄바꿈 경계.
- `form.rs`와 `value.rs`: 기존 읽기 Cursor로 값 어휘 범위를 찾고 바뀐 값만 인용·치환.
- 공개 fixture·계약/속성 시험·release 측정 예제, 접점 문서 6·9절을 추가/갱신했다.
- 기존 Line·LineKind·해석·직렬화·생성·대응표·경로 규칙의 공개 서명과 동작은 유지했다. parse.rs는 내부 ID 초기화만 3줄 추가했다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | 변경은 crates/hbs_script/**와 docs/interfaces/hbs_script.md뿐이다. 매니페스트·lock·다른 모듈·gate는 그대로다. 기존 시험을 포함한 전체 gate PASS. |
| 2 | `header_rejections_return_causes_without_a_source`: 비 UTF-8 원래 오류, 헤더 없음, Timeout, 다른 이름·순서·수의 헤더를 구분. |
| 3 | `doc02_send_expect_has_exact_source_and_six_cells`: 문서 02 §1 L9~L11에서 손으로 계산한 원천, 300/0 행별 @, Params 공백·세미콜론, 여섯 셀·순서·대응표. |
| 4 | `doc02_context_uses_shared_window_and_separate_slot`: 문서 02 §3 L51~L54, slot 1 window 0 한 번과 별도 slot 2. |
| 5 | `comments_blanks_whitespace_bom_and_endings_keep_order`: 헤더 앞·행 사이·끝 주석/빈 줄, 주석 앞 공백 제거, 공백만인 raw. |
| 6 | `malformed_cells_and_all_ambiguous_quote_continuations_are_raw`, 위 byte fixture 및 `support::assert_import`: 열 수·인용·여러 물리 줄·빈 Command, CRLF/홑 CR/EOF raw 바이트와 이유. BOM도 원래 span 기준. r2의 충돌 입력은 명시적으로 거절한다. |
| 7 | `numbers_are_never_repaired_and_non_identity_diagnostics_do_not_force_raw`: TC와 Sequence 각각 x/-/빈 값/0/01/앞 공백/+1/범위 초과. Params·시간 의미 진단만으로 raw로 바꾸지 않음. |
| 8~9 | `blocks_follow_physical_order_and_raw_disables_shared_windows`: TC 2→1→2, 떨어진 같은 슬롯, 주석/빈 줄의 맥락 유지, raw가 든 블록의 행별 @, 공통 빈 창 window "". |
| 10 | 새 속성 시험 `mixed_csv_preserves_cells_raw_order_and_physical_line_count`, `arbitrary_utf8_csv_tail_is_lossless_when_raw_and_refusals_identify_the_join`: 성공 시 물리 줄 수·셀·순서·raw 바이트·주석/빈 줄·결정성, 거절 시 위치와 원인. |
| 11 | `rejection_rolls_back_source_ids_allocation_history_and_revision`: 앞 명령이 ID를 발급한 뒤 거절되어도 발급 상태까지 롤백. ID/revision 한도 단위 시험도 원자성을 검사. |
| 12 | `batch_history_restores_exact_bytes_ids_and_new_revisions`, `same_values_and_net_neutral_batches_preserve_quotes_revision_and_redo`, raw 편집 속성 시험: 바이트/ID의 정확한 undo/redo, 새 revision, r0/r1/... 표시, 무변경·redo 보존. |
| 13 | `moving_identical_lines_is_a_real_identity_change`, 이동/복제 행렬, `raw_split_merge_delete_and_bom_edits_have_defined_identity`, EOF 삽입·삭제 시험. 같은 텍스트도 ID 구분, 새 ID·삭제 후 미재사용·undo 복원. |
| 14 | `arbitrary_raw_edits_are_local_roundtrip_and_fully_undoable`: 임의 UTF-8 치환에서 prefix/suffix 동일성, 재파싱 일치, ID 유일성·역조회, 전체 undo/redo. |
| 15 | `values_are_decoded_without_changing_surrounding_bytes`, `omitted_fields_can_be_inserted_at_tight_delimiters`, `window_presence_empty_and_removal_follow_generated_precedence`, 임의 디코딩 값 속성 시험. 필요한 인용·특수 문자·CR/LF 거절·빈 Command 거절·창의 생략/빈 값/0 구분. |
| 16 | `inserting_each_kind_uses_its_indent_and_explicit_separator`, `before_after_and_end_moves_and_duplicates_preserve_terminators_and_ids`: 80개 이동/복제/위치/separator 조합, BOM·혼합 줄바꿈·EOF. 별도 EOF 삽입·경계 충돌 거절도 확인. |
| 17 | `untouched_parent_changes_use_ids_not_shifted_line_numbers`, `moved_or_edited_rows_are_not_reported_as_untouched_reparenting`: 새 slot 뒤 행, 부모 상실/회복, undo/redo, 줄 번호 이동만인 경우 제외, 직접 편집한 줄 제외. |
| 18 | r1의 `invalid_slot_heading_detaches_rows_until_a_valid_slot` 유지. 최종 코드에서 P3 변이 FAIL(exit 101) 재확인 후 원본 복원. |
| 19 | 아래 판정 위치·raw 사유·편집/거절·ID 범위·측정 조건과 값, 접점 절 설명. |
| 20 | 전체 gate PASS: 946개 시험, 215.931초. gate 로그 요약부는 아래 원문이다. |

## 설계 결정과 이유

### 가져오기와 r2 결정 1·2

입력은 반드시 hbs_doc로 읽는다. `import_csv`의 헤더 검사 뒤 `import.rs::classify`가 판정한다.

- Data, ColumnCount 없음, 여섯 Row::cell/decoded 확정, 셀 CR/LF 없음, 빈 Command 아님, tc/sequence가 Input::Value인 경우만 구조 행이다.
- 열 수 진단은 줄별 색인으로 조회하고 각 줄을 한 번 분류한다. 어휘가 깨져 의미 컬럼이 연결되지 않는 CsvQuotePlacement/UnclosedCsvQuote도 raw 사유에 남긴다.
- Params·WindowTime·Description의 의미 진단은 셀 글자를 바꾸지 않는다. dash, 빈 값, 0, false도 그대로다.
- raw 이유는 UnresolvedLine, ColumnCount, Cell(index/reason), UnavailableColumn, Identity(column/input), CellLineBreak, EmptyCommand다. reasons는 판정을 막은 단계의 사유이며 입력의 모든 진단 목록은 아니다. 미확정 셀을 빈 값이라고 보고하지 않는다.
- 같은 TC/Sequence를 전역으로 모으지 않는다. 구조 행 사이의 주석·빈 줄·raw는 현재 블록을 끝내지 않는다. 블록에 raw가 있으면 공통 창을 사용하지 않는다. 모두 빈 공통 창은 결정적으로 window ""를 쓴다.
- 결과는 원래 바이트 original, BOM 없는 LF 형식 source, 원래 물리 줄마다 csv_to_source(소비한 헤더만 None), raw 위치/이유다.

`check_boundaries`는 헤더를 뺀 실제 출력 순서에서 모든 이웃 쌍을 검사한다. 생성 규칙상 보통 행·주석·빈 줄은 LF로 끝나고, raw만 원래 끝을 가진다. 따라서 앞 출력에 끝 줄바꿈이 없거나, 홑 CR 뒤에 LF로 시작하는 출력이 붙으면 물리 줄 경계가 사라진다. 전자는 MissingTerminator, 후자는 CarriageReturnLineFeed다. 처음 충돌한 두 **원래 CSV 줄 번호**를 `ImportError::Boundary { previous_csv_line, next_csv_line, reason }`로 반환한다. 성공 원천/부분 결과를 만들기 전에 검사한다.

B1 `정규 헤더 + broken\r\r`는 2·3줄의 CarriageReturnLineFeed로 거절한다. `공백 raw\r + 헤더 + 빈 LF 줄`도 원래 1·3줄로 거절한다. 이 때문에 헤더를 건너뛴 경계도 놓치지 않는다. 반대로 raw CR 뒤 내용이나 CR로 보존되는 인용 연속 raw는 정상적으로 받아들인다. 생성 규칙·형식 표현을 바꾸거나 예외 raw 변환을 하지 않았다.

경계 검사를 제거하는 변이를 추가로 실행했다. 새 속성 시험은 26개 성공 뒤 아래 입력으로 축소해 실패했다.

```text
parts = ["\n"], bom = false, preamble = " \r", final_ending = true
RawSplitCrLf, source line 1
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.09s
```

이는 r1의 최소 B1만 하드코딩한 검사가 아님을 확인한다. 변이는 try/finally에서 정확한 원본 바이트로 복원했다.

### 편집과 줄 ID

모든 변경은 원문 바이트 치환으로 통일했다. 기존 Cursor로 이미 해석된 줄의 값 어휘 범위를 찾는다. 폼 값이 같으면 원래 인용을 보존하고, 바뀐 범위에만 인용·구분자를 쓴다. 별도 가변 셀 모델을 직렬화하지 않는다.

Editor는 Arc<Document>와 undo/redo 이력을 소유한다. 묶음은 로컬 문서·발급 상태에서 순서대로 적용하고 성공한 최종 상태만 공개한다. 실패·무변경은 원문·ID·revision·이력·발급 상태를 보존한다. 새 revision은 undo/redo에도 발급하고 Display만 rN이다. ID의 순서 비교·Revision 문자열 복원은 compile-fail 문서 시험으로 막는다.

ID는 **모든 물리 줄**(tc/slot/행/raw/Invalid/주석/빈 줄)에 둔다. F4가 주석/빈 줄 앞뒤도 안정적으로 가리킬 수 있게 한 선택이다. 기존 Line DTO에 필드를 추가하지 않고 Document의 내부 대응표와 `line_id / line_number / line` 조회를 더했다. 다른 줄과 자기 칸 편집은 ID를 유지하며 Move는 이동 ID를 명시적으로 목적지에 연결한다. Insert/Duplicate는 새 ID이고, 완전 삭제·버린 redo의 ID는 재사용하지 않는다.

Raw Replace는 온전한 줄을 위치 변환으로 연결하며 첫 영향받은 줄의 첫 조각은 기존 ID, 나머지는 새 ID다. 순수 삭제가 완전히 지운 ID를 다음 줄에 넘기지 않는다. 모든 줄 종류에 ID가 있으므로 주석/빈 줄로 바뀌어도 ID가 남는다. 독립적인 재파싱·다른 Editor 수명의 ID를 연결하는 계약은 없다.

편집 종류와 거절:
- Replace: 임의 UTF-8 범위. 범위 역전·초과·문자 중간은 InvalidRange.
- SetField(Number/Command/Params/Description), SetWindow(Some 값/None 제거): 잘못된 줄 종류/없는 ID, CR/LF, 빈 Command를 구분해 거절. Params는 전체 값이며 쌍 편집은 F3 몫이다.
- InsertLine(Tc/Slot/Row/Comment/Blank/Raw), DeleteLine, DuplicateLine, MoveLine: Before/After/End. 새 separator는 LF·CRLF만 받고 None/Cr을 거절한다.
- Comment는 #로 시작하는 한 줄, Raw는 비어 있지 않은 물리 CSV 줄 한 개다. InvalidComment/InvalidRaw로 거절한다.
- 구조 조작으로 CR+빈 LF 줄이 합쳐지거나 중간 BOM이 파일 BOM이 되면 BoundaryCollision이다. 이웃 바이트를 임의로 수리하지 않는다. 명시적 Replace는 계속 가능하다.
- ID·revision 한도 초과도 명시적 오류이며 원자적이다.

끝 줄바꿈 없는 줄을 중간으로 옮기면 뒤 경계를, EOF 뒤로 줄을 넣으면 앞 경계를 요청 separator로 만든다. 원래 내용 바이트와 기존 줄바꿈은 그대로이고 undo는 만든 경계도 없앤다. BOM은 명시적 Replace로만 바뀐다.

`EditOutcome.reparented`는 묶음 전후 남은 untouched 줄 중 부모 LineId가 바뀐 ID를 결과 파일 순서로 준다. 단순 줄 번호 이동과 부모 번호 글자 변경은 제외하고 부모 상실/회복은 포함한다. 직접 이동·편집한 ID 집합을 이력 단계에 보관해 undo/redo에서도 같은 의미로 보고한다. 이 결과로 편집을 자동 차단·수리하거나 실행 영향을 추정하지 않는다.

### 비용과 release 측정

가져오기와 편집의 보조 메모리는 입력/출력·유지한 스냅샷 크기에 비례한다. 부모 문자열을 행마다 복제하지 않는다. 새 편집은 재해석·ID 연결을 하고, undo/redo는 재해석 없이 스냅샷을 바꾸되 부모 변경 검출을 위해 순회한다. k개 묶음은 최대 k번의 해석이며 이력 메모리는 유지한 상태 크기의 합이다. 자동 이력 절단은 없다. F3가 PF-3에 따라 백그라운드로 실행하며 이 모듈은 실행기를 두지 않는다.

최종 소스 측정 명령: `cargo run -j 2 --release --locked --offline -p hbs_script --example measure_import_edit`.

조건: Windows/MSVC Rust 1.98.1 release, 워밍업 1회 뒤 7회. 10,000 CSV 데이터 행 220,051바이트, 형식 10,000줄 199,985바이트(머리말 2+행 9,998). 입력 준비·Editor 생성·요청 준비를 제외한다. 칸 쓰기 후 줄 넣기와 그 삽입의 undo를 차례로 재며, 가져오기 결과 해제는 가져오기 시간에서 제외한다. 시간 단정 시험은 없다.

```text
csv_rows=10000 csv_bytes=220051 script_lines=10000 script_bytes=199985 warmup=1 samples=7
import: min_ms=18.183 median_ms=19.100 max_ms=24.465
set_field: min_ms=3.468 median_ms=4.482 max_ms=5.871
insert_line: min_ms=3.820 median_ms=4.171 max_ms=4.801
undo_insert: min_ms=0.331 median_ms=0.410 max_ms=0.498
```

관찰값이며 시간 상한이나 화면 프레임 성능 보장이 아니다. 동일 조건을 접점 9.6절에도 기록했다. 최종 측정 로그는 자기 worktree의 target/t081-r2-measure.log다.

## gate 출력

명령: `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief <T081 brief.md>`. 같은 PowerShell에서 먼저 ops/env.ps1 성공을 확인했다. gate는 변경 없이 -j 4, 직접 cargo는 -j 2이며 동시에 실행하지 않았다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-76ba4238293b45fb9d42b629bd3f86b9.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

- hbs_script 단독 전체: 54개 통과(단위 2 + 통합 49 + 문서 3). cargo 호출 실측 8.205초, 컴파일 3.31초, 새 속성 그룹 0.84초·기존 속성 그룹 0.32초.
- 고정 seed 속성 시험은 새 4개 각 256회 + 기존 4개 각 256회다. 문자열/조각/편집 수 상한이 있고 persistence를 끈다. 큰 입력은 측정 예제에만 있다.
- scoped clippy(all-targets, warnings·unwrap/expect/dbg/todo deny) 통과.
- P3 변이: 요청된 slot 초기화 한 줄만 제거. 아래처럼 공개 부모 연결 단정이 실패했다. 실측 2.114초, exit 101. 원본 바이트로 복원했다.

```text
test invalid_slot_heading_detaches_rows_until_a_valid_slot ... FAILED
assertion `left == right` failed
  left: Row { command: "FakeB", params: "", window: None, description: "", tc_line: 1, slot_line: 2 }
 right: Invalid
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s
```

- 경계 검사 제거 변이: 속성 시험 FAIL(exit 101), 실측 4.626초. 복원 후 전체 gate 실행.
- 전체 gate: exit 0 / 215.931초. 108개 test result 요약에서 총 946개 통과, 각 시험 바이너리 실행 시간 표시 합계 166.54초. 전체 시간은 빌드·clippy·의존성 검사도 포함한다.
- 전체 로그와 경과 기록: 자기 worktree target/t081-gate-r2.log, target/t081-gate-r2-time.txt. 변이 로그도 target 아래다. 커밋하지 않는 생성물이다.

## 접점

접점 12에 더하는 제안:
- 가져오기: import_csv, ImportedCsv, ImportedRaw, ImportError, BoundaryJoin, RawReason.
- 편집: Editor, Edit, NewLine, Field, LinePosition, LineId, Revision, EditOutcome, EditError.
- Document에 same_content, line_id, line_number, line 조회를 추가했다.
- 공유 fixture: `hbs_script::fixtures::IMPORT_CSV`, `EDIT_HISTORY`. 공개 API만 쓰는 tests/import_contract.rs, edit_contract.rs의 작은 사례도 F3/F4에서 재사용할 수 있다.
- docs/interfaces/hbs_script.md의 6절을 구현·판정·경계 거절로 갱신하고 9절(편집 모델)을 추가했다. 1절의 추가 표면·범위와 8절의 fixture/시험 설명도 갱신했다. 2~5절·7절의 기존 의미는 바꾸지 않았다.

## 지시서와 다른 점, 남은 것

없음. r1 B1은 fix-r2의 정책으로 해결했다. 요청한 순수 모듈 범위의 구현·계약/속성 시험·측정·문서 작업을 완료했다. F3의 저장/파일 IO/첫 생성 차이 확인/슬롯 명령 연결/결과 위치 연결, F4 화면은 본래 범위 밖이므로 추가하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

매니페스트·lock·외부 의존성 변경 없음. 일반 의존은 기존 hbs_doc, dev 의존은 기존 proptest뿐이다. 외부 코드를 가져오지 않았다. 이 저장소 hbs_doc 편집 계약과 치환/ID 연결 방식을 본보기로 삼았고, 다른 모듈은 수정하지 않았다.

제품 코드에 파일·프로세스·네트워크·환경 변수 접근을 추가하지 않았다. 시험은 파일 IO·sleep·실제 hilbench·장비를 쓰지 않는다. 1만 행 측정은 메모리와 Instant·stdout만 사용하는 개발 예제다. 실제 AI 에이전트나 GUI 창을 띄우거나 화면을 읽지 않았다.

## "연동 미검증"으로 둔 가정

HC-146/147/148/149 등 기존 hbs_doc 읽기의 가정을 확정하지 않았다. 생성 결과는 기존 HC-146/INTEGRATION_STATUS를 유지한다. 보장은 확정 셀 글자·물리 줄 수·순서와 raw 바이트이며 hilbench에서 같은 실행 의미라는 증명이 아니다. slot window를 관측 창으로 해석하거나 명령 이름으로 시간·종류를 판단하지 않는다. 새로운 hilbench 가정 등록 제안은 없다.

## 매니저에게 요청

없음. 접점 12의 추가 표면에 대한 전체 리뷰를 요청한다.

## 사용자 지시

> [dev-a] T081 r1: D:\hbstudio-wt\coord\tasks\T081-script-import-edit\brief.md를 읽고 수행

> [dev-a] T081 r2: D:\hbstudio-wt\coord\tasks\T081-script-import-edit\fix-r2.md를 읽고 수행
