# T012 r1 보고
- Instruction-Rev: 7
- task: T012-doc-diff-lookup | round: 1 | status: done
- branch: task/T012-doc-diff-lookup | commit: 7892b6b87b2baf0bf7d33012346ac011e81cdcbe | gate: PASS

## 변경 요약

- `Document::diff`로 물리 행 단위 추가·삭제·변경, 양쪽 물리 행/바이트 범위·원문·슬롯 소속을 제공한다. 줄바꿈·공백·인용·끝 줄바꿈을 그대로 비교하며 맨 앞 BOM은 독립 변경이다.
- `Editor::apply_diff`는 선택한 구간을 기존 원문 치환 엔진에서 한꺼번에 처리한다. 한 번 파싱하고 한 이력 단계로 공개하여 undo 한 번으로 복원한다. 기준 바이트 불일치·범위 밖 선택·중복 선택은 typed error로 거절한다.
- `Document::lookup`은 TC/Sequence/선택적 명령 이름을 받아 정확/모호/슬롯까지/없음을 반환한다. 읽지 못한 관련 행과 참조는 별도 typed error로 드러내며 후보·사유를 빠뜨리지 않는다.
- 기존 읽기·편집 공개 항목의 서명은 유지했다. 내부 숫자 읽기 함수를 추출해 문서 셀과 외부 참조가 동일한 HC-149 규칙을 사용한다. 기존 이력 공개 로직도 공유한다.
- 공용 비교 fixture 두 개, 계약 테스트 16개와 속성 테스트 그룹 2개, release 측정 예제, 접점 설명을 추가했다. 기존 테스트 파일은 수정하지 않았다. 최종 작업 트리는 깨끗하다.

## 수용 기준별 근거

| 기준 | 테스트 또는 관찰 근거 |
|---|---|
| 1 | `diff_contract::separate_insert_delete_modify_and_keep_equal_lines_out`: 종류, 양쪽 물리 범위, 원문, 변경 밖 동일 행 보존. `diff_properties::duplicate_line_lcs_is_maximal_and_each_subset_is_local`은 작은 독립 LCS 표와 비교한다. 근거: interfaces.md 4.1, 문서 02 §5 L82. |
| 2 | `arbitrary_small_documents_all_none_subset_and_reparse`: 고정 seed 256회, 임의 작은 두 UTF-8 문서에서 전체 적용=대상, 빈 선택=기준. 근거: interfaces.md 4.1, TS-2. |
| 3 | 같은 속성 테스트와 `duplicate_line_lcs_is_maximal_and_each_subset_is_local`에서 임의 부분 집합을 독립 원문 조각 연결로 검증. 선택하지 않은 행 ID도 확인한다. 선택 순서 무관, 맞닿은 변경의 한 구간 정책은 설명 문서 8.2절과 `adjacent_changes_are_one_indivisible_hunk_with_both_slots`. |
| 4 | `byte_only_differences_bom_and_eof_are_visible_and_independent`: LF/CRLF/CR, 공백, 인용, BOM, 끝 줄바꿈 차이와 BOM 독립 선택. 근거: I1, 문서 02 §5 L82. |
| 5 | `adjacent_changes_are_one_indivisible_hunk_with_both_slots`, `non_slot_and_unresolved_lines_remain_diffable`, `shared_proposal_fixture_has_two_independent_changes_and_ambiguous_lookup`: 비인접 동일 슬롯, 양쪽 슬롯 변경, 헤더/주석/빈 행/번호 미확정/미확정 구역의 슬롯 없음. 근거: HC-149. |
| 6 | `duplicate_ties_and_moves_have_deterministic_raw_line_policy`: 앞 공통 행 우선, 뒤 공통 행 우선, 최소 대상 분할점, 이동의 삭제+추가 표현을 고정. 속성 테스트는 반복 행에서도 전체/부분 적용과 최대 LCS 길이를 확인한다. 설명 문서 8.2절. 근거: 문서 02 §5 L84, HC-028. |
| 7 | `non_slot_and_unresolved_lines_remain_diffable`, `shared_fixtures_roundtrip_diff_and_one_undo`, 임의 UTF-8 속성 테스트. 원문 치환이므로 깨진 행·미확정 구역·모르는 헤더도 적용 가능. 근거: T006 원문 Replace 계약, I1. |
| 8 | `selected_changes_publish_once_preserve_ids_and_share_form_history`: 첫 영향 행 ID 승계, 나머지 새 ID, 미선택 ID 유지, undo/redo 및 폼 이력 공유. 속성 테스트와 `support::assert_reparsed`가 행/슬롯/헤더/셀/Params/진단을 독립 재파싱과 비교한다. 근거: AI-4, overview 7장 2번, hbs_doc 6.4절. |
| 9 | `rejected_selection_or_changed_base_does_not_touch_history`: 빈 선택을 포함한 BaseMismatch, UnknownChange, DuplicateChange에서 스냅샷 동일성·revision·undo/redo 불변 확인. 바이트가 같은 독립 파싱 기준본은 허용. 근거: T012 기준 9, I3. |
| 10 | `lookup_contract::doc02_example_exact_command_and_progress_slot_only`, `all_duplicate_candidates_even_separated_and_different_other_cells`: 번호만 주면 슬롯 전체 또는 없음. 근거: 문서 04 L80, 문서 03 L85. |
| 11 | 위 두 테스트: 유일/모호/이름 불일치의 슬롯까지/슬롯 부재의 없음, 모든 후보 반환. T012 매니저 결정과 HC-028. |
| 12 | `doc02_example_exact_command_and_progress_slot_only`는 문서 02 §1 L9~L11 fixture의 ExpectCanRx를 두 번째 행으로 기대한다. `all_duplicate_candidates_even_separated_and_different_other_cells`는 비인접 반복 명령 두 후보를 모두 기대한다. 근거: 문서 02 §5 L84, 문서 05 §6, HC-149. |
| 13 | `ascii_only_names_and_literal_aliases_without_normalization`: ASCII 대소문자, 비ASCII 차이, Unicode 비정규화, Wait/WaitTime 양방향 비확장. 코드/상수/설명 문서에 HC-188 근거 노출. |
| 14 | `uncertain_identities_block_exact_absence_and_slot_completeness`, `unreadable_command_blocks_command_lookup_but_not_slot_lookup`, `unresolved_regions_and_unknown_headers_are_explicit_and_comments_are_not_candidates`: 번호/명령 누락·dash·미정 값, 열린 인용 뒤의 주석/빈 행 모양까지 typed Incomplete에 포함. 읽힌 반대 번호가 불일치하는 경우만 제외. 설명 문서 9.3절. |
| 15 | `reference_and_document_numbers_share_all_reading_rules`: 빈 값/dash/0/앞자리 0/부호/공백/소수/문자/비ASCII 숫자/overflow의 양쪽 사유 일치, 정상 양의 번호·u64 최대·인용 해제 값 일치. 같은 내부 함수 사용. 근거: HC-149. |
| 16 | `docs/interfaces/hbs_doc.md` 보장 표, 8절 비교/적용, 9절 조회, 7절 fixture 갱신. 선택·반복·모호성·alias·미확정·번호·거절·호출자 금지 가정을 모두 명시했다. |
| 17 | 최종 gate PASS. hbs_doc 일반 의존 0개, 매니페스트/lock 불변. hbs_doc 통합 테스트 77개 및 doctest 2개 통과(기존 61개+새 18개). workspace 전체는 93개 통과, 실패/ignore 없음. |
| 18 | 아래 release 측정. 데이터 1만 행 두 문서(헤더 별도), 변경 구간 3개. 메모리 계측과 점수 벡터 수명 검토를 함께 기록했다. |

### release 측정

명령: `. .\ops\env.ps1` 뒤 `cargo run --release --locked -p hbs_doc --example measure_diff`.

- Rust 1.98.1 MSVC, release 최적화. FakeCommand/key=fake/가짜 설명만 쓰고 파일·장비·네트워크를 사용하지 않았다.
- 각 기준/대상은 데이터 5천 또는 1만 행, 헤더 1행 별도, CRLF. 0부터 센 데이터 인덱스 n/10, n/2, 9n/10의 Description을 변경했다. 비교 결과는 각각 3구간이다.
- 워밍업 1회 후 5회. 입력 파싱과 기준 Document 복제는 측정 밖, 비교 결과 생성과 전체 선택 적용은 각각 측정. 적용에는 원문 생성, 파싱, 구조/ID 대응과 이력 공개가 포함된다. 각 사례의 편집기/이력은 버린다.
- 측정용 System allocator 래퍼의 원자적 할당 계측 비용이 시간에 포함된다. live 요청 바이트의 추가 최고치이며 OS working set/allocator 내부 임시 메모리/스택은 재지 않는다. 사용자 프로세스나 창 상태를 읽지 않았다.

| 데이터 행 | 비교 최소/중앙/최대 (ms) | 적용 최소/중앙/최대 (ms) | 비교 추가 live heap 최고치 | 비교 최대 단일 할당 | 적용 추가 live heap 최고치 |
|---|---|---|---|---|---|
| 5,000 | 30.2256 / 30.6843 / 32.0659 | 7.3827 / 7.5350 / 8.0416 | 518,714 B | 178,969 B | 11,889,704 B |
| 10,000 | 134.2927 / 139.6452 / 144.3153 | 15.2863 / 15.5314 / 18.7473 | 1,038,716 B | 358,970 B | 23,784,427 B |

메모리 검토: 비교는 대상 길이+1의 usize 점수 벡터 두 개만 동시에 보유하며 재귀 진입 전에 해제한다. 행 참조/일치 쌍/변경 메타데이터는 n+m에 비례하고 결과의 원문 소유는 양쪽 바이트 합에 비례한다. 재귀 깊이는 기준 행 수의 로그 수준이다. n*m 표나 전체 탐색 경로를 보관하지 않는다. 실제 비교 추가 live heap은 5천→1만에서 약 2.00배였다. 측정만으로 모든 입력의 상한을 증명한다고 보지 않으며, 벡터 할당·수명 검토와 함께 O(n+m+원문 바이트 수)를 확인했다. 최악 비교 시간은 O(n*m)회 문자열 비교로 남으며 PF-3에 따라 모델 계층의 백그라운드 준비 대상이다.

원래 출력:

```text
data_rows=5000 physical_lines=5001 base_bytes=178945 hunks=3 warmup=1 samples=5
diff_ns min=30225600 median=30684300 max=32065900
apply_ns min=7382700 median=7535000 max=8041600
diff_peak_extra_bytes=518714 diff_largest_allocation_bytes=178969 apply_peak_extra_bytes=11889704
data_rows=10000 physical_lines=10001 base_bytes=358946 hunks=3 warmup=1 samples=5
diff_ns min=134292700 median=139645200 max=144315300
apply_ns min=15286300 median=15531400 max=18747300
diff_peak_extra_bytes=1038716 diff_largest_allocation_bytes=358970 apply_peak_extra_bytes=23784427
```

## 설계 결정과 이유

1. 행 대응은 원문 LCS와 결정적 반복 규칙으로 정했다. 의미 정규화나 독립 Document 간 ID 대응을 하지 않아 I1을 지키면서 변경 밖 행을 경계로 유지한다. Hirschberg 방식으로 두 행 수의 곱에 비례하는 메모리를 피했다.
2. BOM은 물리 행과 독립된 변경이다. BOM만 바뀌었을 때 첫 행 전체가 변경처럼 보이지 않고, BOM/첫 행을 따로 선택할 수 있다.
3. 같은 행 경계 없이 맞닿은 변경은 한 구간이며 내부 부분 선택을 허용하지 않는다. 구간끼리는 겹치지 않는다. 선택 순서는 무관하고 중복은 오류다. UI의 슬롯 단위 묶음은 범위 밖이다.
4. 적용은 기존 `replace`와 이력 공개 경로를 재사용한다. 구간마다 재파싱하는 방식 없이 기준 좌표의 치환들을 한꺼번에 처리한다. ID는 기존 원문 편집 정책을 사용한다.
5. 네 가지 정상 조회 결과와 판정 불가능 오류를 분리했다. `Incomplete.observed`는 읽힌 부분만의 결과이며 완전한 Exact/NotFound로 표시하면 안 된다. 오류의 관련 행/문제 목록이 누락된 증거를 드러낸다.
6. 명령을 모르는 모듈이므로 alias를 확장하지 않는다. 명령 비교는 HC-188 ASCII 범위만 사용한다. 번호 읽기는 실제 문서 셀과 함수 하나를 공유하여 두 읽기 규칙의 차이를 방지했다.

## gate 출력

최종 실행: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T012-doc-diff-lookup\brief.md`.

마지막 요약부 원문:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-e9d6c47990104b538290e25e554e7c46.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 13 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

개발 중 최초 gate는 아래 타입 추론 오류로 clippy 단계에서 실패했다. 경계 클로저 인자의 타입을 usize로 명시한 뒤 gate가 통과했으며, 공용 fixture와 설명 문서를 완성한 최종 gate도 통과했다.

```text
error[E0282]: type annotations needed for `&_`
   --> crates\hbs_doc\src\diff.rs:194:42
    |
194 |             .map_or(doc.source().len(), |line| line.span.start)
    |                                          ^^^^  --------- type must be known at this point
    |
help: consider giving this closure parameter an explicit type, where the placeholder `_` is specified
    |
194 |             .map_or(doc.source().len(), |line: &_| line.span.start)
    |                                              ++++

For more information about this error, try `rustc --explain E0282`.
error: could not compile `hbs_doc` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_doc` (lib test) due to 1 previous error
[gate] FAIL [clippy]: cargo failed (exit 101)
```

로컬 실행 기록은 자기 worktree의 `target/t012-gate-final.log`, `target/t012-measure.log`에 있다. 소스/fixture 줄바꿈 검사, clippy 경고 0, 전체 테스트, 의존성/라이선스, 허용 경로 검사 모두 최종 gate에서 통과했다.

## 접점

- 추가 표면: `Document::diff`, `DocumentDiff`, `LineChange`, `ChangeKind`, `ChangePart`, `DiffRange`, `DiffLine`, `SlotKey`, `Editor::apply_diff`, `DiffApplyError`.
- 추가 조회 표면: `Document::lookup`, `ExternalReference`, `RowLookup`, `LookupError`, `UnresolvedLookupRow`, `LookupProblem`, `LookupUncertainty`, `ROW_LOOKUP_ASSUMPTIONS`.
- 설명: `docs/interfaces/hbs_doc.md` 8·9절. 읽기·편집 확정 범위와 T012 제안 상태를 구분했다.
- 공용 fixture: `fixtures::DIFF_BASE`, `fixtures::DIFF_TARGET`와 `crates/hbs_doc/fixtures/diff-{base,target}.csv`. 기존 `fixtures::ALL`에도 더했다.
- 기존 공개 항목 변경 없음. 기존 `Assumption`/`Uncertainty` enum에 새 variant도 더하지 않았다. lookup의 HC-188 근거는 새 상수로 공개한다.

## 지시서와 다른 점, 남은 것

없음. 수정은 허용된 `crates/hbs_doc/**`, `docs/interfaces/hbs_doc.md`에 한정했다. 실제 hilbench 응답/장비/프로세스, GUI, 외부 줄 번호, 원본 행 ID 제안, alias catalog, 3-way merge는 구현·실행하지 않았다. 필수 사용자 확인은 없다. 비교/조회 접점은 리뷰·병합 전 제안 상태다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

일반 의존 0개 유지. 새 일반/dev 의존 없음. 기존 proptest만 사용했다. Cargo.toml/Cargo.lock 변경 없음. 외부에서 가져온 코드 없음. LCS와 측정용 allocator 래퍼는 이 작업에서 직접 작성했으며 표준 라이브러리만 사용한다.

## "연동 미검증"으로 둔 가정

| 항목 | 적용과 상태 |
|---|---|
| HC-146/147 | 기존 CSV/헤더 해석에 따른 행 셀·슬롯 소속. 원문 비교/적용은 의미 정규화 없이 동작한다. 연동 미검증 유지. |
| HC-149 | 양의 표준 10진 번호 읽기와 비인접 슬롯 묶음. 참조도 같은 함수로 읽는다. 0/음수/앞자리 0/빈 값 등은 오류로 노출한다. 연동 미검증 유지. |
| HC-188 | 지시서의 매니저 결정에 따라 외부 참조 명령 이름에도 ASCII 대소문자 무시만 적용. 소스/공개 근거 상수/설명 문서에 명시했다. 연동 미검증 유지. |

새 hilbench 가정 제안 없음. 반복 행 대응, 구간 선택과 불완전 조회 처리 등은 Studio 정책으로 명시했다. HC-166 위치 객체/줄 번호, HC-175 결과 순서·수, HC-181 원본 행 ID를 확정하지 않았다.

## 매니저에게 요청

지시서에 정한 대로 HC-188 대장의 위치 칸에 `hbs_doc` 외부 참조 비교를 추가해 주기 바란다. 이번 수정 허용 경로 밖이므로 대장은 수정하지 않았다. 접점 등록부의 T012 상태 갱신은 리뷰·병합 이후 매니저가 진행하면 된다. 구현을 막는 질문이나 의존성 요청은 없다.

## 사용자 지시

> [dev-a] T012 r1: D:\hbstudio-wt\coord\tasks\T012-doc-diff-lookup\brief.md를 읽고 수행
