# T018 r1 보고
- Instruction-Rev: 8
- task: T018-doc-lookup-command-whitespace | round: 1 | status: done
- branch: task/T018-doc-lookup-command-whitespace | commit: 42b017df9c9b2f39b7edbd33e1a3832942074337 | gate: PASS

## 변경 요약

- HC-191에 따라 명령 셀과 참조 이름의 둘레 공백을 `SurroundingWhitespace`로 드러낸다. 명령 셀은 후보로 채택하거나 다른 이름으로 단정하지 않고 `Incomplete.unresolved`에 남긴다.
- `Row::command_name() -> Result<&str, LookupUncertainty>`를 추가했다. 행 찾기가 이 메서드를 직접 사용하므로 후속 실행 모델도 같은 이름 판독과 사유를 쓸 수 있다. 셀 읽기·원문·문서 진단은 변경하지 않는다.
- 번호와 이름이 기존 번호의 `value.trim() != value` 판별을 공유한다. `ROW_LOOKUP_ASSUMPTIONS`에 HC-191을 더하고 설명 문서 9절 및 접점 상태를 갱신했다.
- 공용 fixture `fixtures::COMMAND_NAMES`와 새 회귀 시험 6개를 추가했다. 지정된 기준 커밋 e22c30300a2275032da09b28b9f61931de6aa76c에서 작업 브랜치를 만들었다. 커밋 후 작업 트리는 깨끗하다.

## 수용 기준별 근거

새 시험은 `crates/hbs_doc/tests/command_name_contract.rs`에 있다. 기대값 옆에 문서 02 §1 L18, §5 L82/L84 및 HC-028/146/148/149/191 근거를 적었다.

| 기준 | 근거 |
|---|---|
| 1 | `padded_commands_block_complete_exact_and_slot_only_without_becoming_candidates`: 요청 슬롯의 공백 행은 후보가 아니라 Command/SurroundingWhitespace 사유를 가진 unresolved 행이다. `shared_row_reader_and_lookup_agree_on_names_and_distinct_reasons`는 빈 셀·dash·읽을 수 없는 셀과 사유가 다름을 확인한다. |
| 2 | 같은 시험이 `Fake `, CSV 인용된 `"Fake "`, ` Fake`, 앞·뒤 탭, 앞·뒤 U+00A0/U+3000, 공백만 있는 셀, `Other `를 각각 확인한다. 정상 행과 함께 있으면 observed Exact + 공백 행, 공백 행만 있으면 observed SlotOnly + 공백 행이다. 어느 경우도 완전한 Ok를 반환하지 않는다. |
| 3 | `padded_commands_do_not_block_progress_or_other_slots`: 이름 없는 조회는 공백 행을 포함한 정상 SlotOnly를 반환한다. |
| 4 | 같은 시험에서 TC/Sequence 중 읽힌 한 축이라도 다른 경우 제외한다. 다른 축이 dash여도 동일하며, 공백 행 때문에 알려진 슬롯의 Exact/SlotOnly가 불완전해지지 않는다. |
| 5 | `command_references_share_numeric_surrounding_whitespace_rules`: 참조 명령의 공백은 Command/SurroundingWhitespace의 UnresolvedReference다. Unicode White_Space 25글자의 앞·뒤 배치를 TC/Sequence/Command에 각각 주어 공통 판정을 확인한다. 기존 지정 단정 한 곳을 바꿨다(접점 절). |
| 6 | 기존 7개 시험 파일 77개가 모두 통과했다. 변경한 기존 기대값은 지정된 `" WaitTime"` 참조 한 곳뿐이다. 파일별 개수는 아래 표와 같다. |
| 7 | `command_reading_keeps_cell_values_diagnostics_and_byte_diff_apply_unchanged`: 같은 공백 입력의 decoded/input/원문 span, 빈 진단, 바이트 직렬화, 원문 차이 구간·텍스트·행 범위, 적용과 undo를 확인한다. 작업 전후 보존 근거는 아래에 적었다. |
| 8 | `lookup.rs`와 `lib.rs`의 코드 주석, `ROW_LOOKUP_ASSUMPTIONS`, 설명 문서에 HC-191을 명시했다. 새 시험이 내보내는 근거 목록의 HC-191도 확인한다. |
| 9 | 설명 문서 9.2에 번호와 같은 공백 정의·참조 거절·공개 판독, 9.3에 공백 행 관련성, 9.4에 hilbench 동등성 단정 및 trim 후 후보 재선택 금지를 적었다. 첫 상태 줄은 T012 확정과 T018 변경 제안을 구분한다. |
| 10 | hbs_doc 일반 의존은 0개다. manifest/lock은 변경하지 않았다. gate가 전체 통과했다. |
| 11 | `shared_row_reader_and_lookup_agree_on_names_and_distinct_reasons`: 같은 문서의 모든 fixture 행에 대해 Row 판독과 lookup의 후보/Command 사유가 일치한다. 읽힌 이름, 둘레 공백, Empty, DashIdentity, Unavailable을 구분한다. lookup은 공개 메서드를 직접 호출하며 참조도 동일한 내부 이름 판독 함수를 사용한다. |

기존 시험 파일과 gate에서 실행한 개수:

| 파일 (`crates/hbs_doc/tests/`) | 시험 수 | 기존 기대값 변경 |
|---|---:|---|
| read_contract.rs | 32 | 없음 |
| properties.rs | 5 | 없음 |
| edit_contract.rs | 16 | 없음 |
| edit_properties.rs | 6 | 없음 |
| diff_contract.rs | 9 | 없음 |
| diff_properties.rs | 2 | 없음 |
| lookup_contract.rs | 7 | 지정된 단정 한 곳 |
| 합계 | 77 | 한 곳 |

추가한 `command_name_contract.rs`는 6개다. hbs_doc 통합 시험 합계 83개 및 기존 문서 시험 2개가 통과했다. gate의 다른 모듈 시험도 통과했다.

기준 7의 작업 전후 근거: 기준 커밋과 비교했을 때 `src/csv.rs`, `src/diff.rs`, `src/edit.rs`, `src/model.rs`, `src/params.rs`는 변경이 없다. 읽기 진입점이 있는 `src/lib.rs`는 기존 번호 공백 식을 그대로 함수로 옮겨 호출하는 변경만 있다. 따라서 같은 입력의 셀 값과 진단 생성, 행 비교·적용 경로는 그대로다. 새 시험은 공백 셀이 계속 `Input::Value(decoded)`이고 진단이 비어 있으며, 공백을 제거한 대상과 비교하면 하나의 Modify(물리 행 2..3)가 정확한 양쪽 원문을 보존함을 확인한다. 기존 읽기/비교/편집 및 속성 시험도 기대값 변경 없이 통과했다. 기준 커밋에서 별도의 사전 실행을 했다는 주장은 아니며, 이 소스 동등성 및 회귀 시험을 근거로 한다.

## 설계 결정과 이유

- 둘레 공백 판별은 내부 `has_surrounding_whitespace` 하나로 모았다. 기존 번호 판독 식과 같아 번호 동작을 바꾸지 않으며, 참조와 문서 명령 이름이 서로 다른 정의를 쓰지 않는다.
- 새 enum을 만들지 않고 기존 `LookupUncertainty`를 반환한다. Empty, DashIdentity, CSV 읽기 사유, Unavailable, SurroundingWhitespace를 호출자가 문자열 분기 없이 구분할 수 있다.
- 이름 판독은 CSV 해석 뒤의 전체 값을 빌려 주는 추가 조회다. 명령 지원 여부·역할·alias·실행 의미를 추론하지 않고 원문을 바꾸지 않는다.
- 읽힌 번호가 다른 행을 먼저 제외하는 기존 순서와 command=None의 경로를 유지했다. 이로써 필요한 슬롯의 관련 불확실성만 행 찾기에 영향을 준다.
- 읽지 못한 번호와 공백 명령이 함께 있는 경우 observed NotFound만으로 부재를 단정하지 않는 시험도 추가했다(`unreadable_slot_and_unrelated_padded_name_cannot_prove_absence`).

## gate 출력

`. .\ops\env.ps1` 확인 후 지시된 gate를 한 번 실행했다. 종료 코드 0. 실패 단계 없음. 마지막 출력 그대로:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-aa9224f4df7c4951a4eecffd1c9bd495.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

접점 1의 T018 변경 제안이다. 기존 Cell 읽기 표면은 유지하고 `Row::command_name() -> Result<&str, LookupUncertainty>`를 추가했다. 후속 소비자가 쓸 fixture는 `crates/hbs_doc/fixtures/command-names.csv`이며 공개 상수 `fixtures::COMMAND_NAMES`와 `fixtures::ALL`에서 제공한다. 설명은 `docs/interfaces/hbs_doc.md` 2·7·9절에 있다.

| 입력 | 변경 전 | 변경 후 |
|---|---|---|
| 같은 슬롯의 Fake + Fake 공백 행, 참조 Fake | 공백 행을 다른 이름으로 제외한 Ok(Exact) | Err(Incomplete), observed는 첫 행 Exact, 공백 행은 Command/SurroundingWhitespace |
| 공백 명령 행만 있는 슬롯, 참조 Fake | Ok(SlotOnly) | Err(Incomplete), observed는 그 행을 포함한 SlotOnly, 공백 행 사유 별도 |
| 명령 참조 자체에 둘레 공백 | 글자 그대로 비교하여 보통 SlotOnly | Err(UnresolvedReference), Command/SurroundingWhitespace |

기존 시험 기대값 수정은 `lookup_contract.rs::ascii_only_names_and_literal_aliases_without_normalization`의 마지막 `Some(" WaitTime")` 단정 하나다. 전에는 `Ok(RowLookup::SlotOnly { .. })`였고, 지금은 `Err(LookupError::UnresolvedReference { problems: [LookupProblem { column: Command, reason: Unresolved(SurroundingWhitespace) }] })`다.

## 지시서와 다른 점, 남은 것

없음. 허용된 7개 경로만 변경했다. hbs_plan/hbs_catalog와 가정 대장은 변경하지 않았다. 실제 hilbench 실행·연동 검증은 하지 않았고, 이번 순수 모듈 변경에 데스크톱 입력이나 창 확인은 필요하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. hbs_doc 일반 의존 0개 유지, Cargo.toml/Cargo.lock 변경 없음. 외부 코드 반입 없음.

## "연동 미검증"으로 둔 가정

- HC-191: 둘레 공백이 있는 명령 셀/참조를 이름으로 견주지 않고 읽지 못함으로 둔다. hilbench가 공백을 지우는지, 그 공백 범위가 무엇인지는 미정이다.
- 기존 HC-146/147/149/188 근거를 유지한다. 새 가정 등록 요청은 없다.

## 매니저에게 요청

없음. 후속 실행 모델 작업은 확정 후 `Row::command_name()`으로 동일 판독을 사용할 수 있다.

## 사용자 지시

> [dev-b] T018 r1: D:\hbstudio-wt\coord\tasks\T018-doc-lookup-command-whitespace\brief.md를 읽고 수행
