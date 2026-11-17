# T094 r1 보고
- Instruction-Rev: 13
- task: T094-row-id-contract | round: 1 | status: done
- branch: task/T094-row-id-contract | commit: 1cae489f5f665c1504ccad3814edec4e7c32ddd3 | gate: PASS

## 변경 요약

- HC-236에 따른 `SourceLocatorAvailability`와 네 곳의 사용 가능/불가 이유를 추가했다. capability 원문과 모르는 attached 글자를 보존한다.
- 검사·진행·이벤트·SUMMARY를 기존 해석기로 읽되, 알린 곳의 P4 값만 엄격히 검사하여 `SourceLocatorRead`에 타입이 있는 값·전체 Message·제안 근거를 제공한다. 숫자 크기를 축소하거나 해시를 계산하지 않는다.
- RESULT 해석기 하나에 `ResultHeader` 입력을 추가했다. 열 번째 SourceLine 값/미제공/행 문제를 구분하며 잘못된 SourceLine이 기존 아홉 값의 읽기를 막지 않는다.
- 독립적으로 손으로 작성한 대역 시나리오 15개, 실제 대역 실행 파일 계약 시험, RESULT 바이트 fixture, 접점 7의 16절과 관련 참조 문장을 추가했다.
- 지정된 기준 e63c6b7930bbf4fcc03f53b99d04f471b9c4b9a6에서 브랜치를 만들었다. 커밋한 20개 파일 모두 허용 범위이며 작업 트리는 깨끗하다.

## 수용 기준별 근거

| 기준 | 근거 |
|---|---|
| 1 | gate paths: 20 changed paths authorized. 매니페스트·lock 변경 없음. 기존 시험 전체 통과. 기존 RESULT 시험은 기대 헤더 Original 인자만 더했고 기대값을 바꾸지 않았다. 기존 대역 분기는 P4 시나리오일 때만 값을 추가하며, 기존 CLI 결정성·응답 기대값·MCP transcript·P1 계약 시험도 통과했다. |
| 2 | `capability_failure_reasons_and_unknown_names_are_distinct`, 대역 `capability_injections_disable_all_places_with_separate_reasons`. 없음/객체 아님/필수 누락/중복/타입/미지원 schema를 구별하고 네 곳을 각각 판정한다. |
| 3 | `unadvertised_places_keep_legacy_outcomes_and_exact_opaque_bytes`, 대역 `partial_advertisement_keeps_unadvertised_opaque_keys_and_legacy_results`. 동명 키의 객체·null·중복 내부 키·숫자 표기를 해석하지 않고 기존 outcome과 원문을 동일하게 보존한다. |
| 4 | `source_lines_preserve_big_tokens_and_do_not_replace_existing_locations`, `invalid_source_lines_fail_whole_responses_with_paths_and_proposal_evidence`, `hashes_are_strict_in_every_advertised_place_and_preserve_json_escapes`. u64 초과 정수, 0/음수/소수/지수/문자열/null, 해시 길이 63/65·대문자·비16진·타입 오류 및 정확한 필드 경로를 검사한다. |
| 5 | 위 시험 및 `absent_values_duplicates_and_tool_error_precedence_remain_explicit`, `result_header_is_explicit_and_bad_source_cells_keep_all_nine_values`, `result_decimal_grammar_and_source_spans_are_lossless`. line과 source_line 분리, 슬롯 참조 보존, 미제공, 오류 전체 범위, 9/10열 상호 거절, 행 문제와 아홉 셀 보존을 단정한다. |
| 6 | 새 읽기 결과의 contracts, RESULT evidence와 InvalidSourceLine evidence에서 HC-181·236 및 해당 HC-237~240이 ProposedUnverified인지 단정한다. capability 없음의 기존 근거 목록은 그대로다. Confirmed 상태는 없다. |
| 7 | `locator_contract.rs`: 정상 4개 시나리오, capability 주입 5개와 기존 normal, 부분 지원, 값 주입 5개를 실제 대역 실행 파일로 확인했다. 고정 값과 의미는 대역 README P4 표에 있다. gate 의존 경계·대역 분리 검사 통과. |
| 8 | 접점 문서 16절에 새 타입·입력·결과·근거·한계를 명시하고 9.4·10.3·13.4·15절에서 참조한다. |
| 9 | 최종 gate PASS. 아래 시험 수·시간 및 원문 출력 참조. |

시험 집계(최종 gate 출력 기준): 전체 122개 결과 블록, 1,161 passed / 0 failed / 0 ignored.
각 시험 바이너리·doctest가 출력한 실행 시간의 합은 179.19초이며 병렬 실행의 벽시계 시간이 아니다.
테스트 빌드 출력은 1분 44초, Clippy 출력은 16.45초다. 최종 gate 전체 벽시계 시간은 350.7558949초다.

| 시험 | 수 | 출력된 시간 |
|---|---:|---:|
| 새 `hbs_hilbench/tests/source_locator.rs` | 8 | 0.00초(출력 정밀도) |
| 새 `hbs_hilbench_double/tests/locator_contract.rs` | 6 | 2.88초 |
| 기존 `hbs_hilbench/tests/result_read.rs` | 11 | 0.13초 |

대역의 6개에는 P4 계약 시험 4개와 공용 감독·디렉터리 보조 시험 2개가 포함된다.
gate는 총 세 번 실행했다. 앞 두 번의 Clippy 실패를 수정하고 세 번째에서 모든 단계를 통과했다.

## 설계 결정과 이유

1. 기존 이벤트 타입을 모델 계층에서도 직접 구성하므로, 이번 범위에서 소비자 코드를 바꾸지 않도록 P4 값을 별도 `SourceLocatorRead<T>`로 제공했다. 기존 decode와 새 읽기는 동일한 carrier/envelope/domain 해석기를 사용한다. 별도 파서나 응답 키에 의한 자동 기능 활성화는 없다.
2. 사용 가능 판정 객체가 새 읽기의 입력이다. 같은 실행 파일의 CLI capabilities와 MCP 응답을 전달할 책임은 DebugAvailability처럼 호출자에게 명시했다. 실제 세션에서 받은 Message를 새 읽기에 넘길 수 있으며, P4 소비자는 바깥 읽기 결과의 outcome/contracts를 사용한다. transport 실패는 기존 응답 기록에 그대로 남는다.
3. source_lines는 검사 errors/이벤트 events와 동일한 길이·순서, 진행은 원소 하나, 요약은 빈 배열이다. 문자열 검사 오류와 미제공은 None이다. 이 위치 관계를 문서와 시험으로 고정했다. 행 식별이나 슬롯 보완은 수행하지 않는다.
4. 숫자는 검증된 양의 십진 토큰을 소유하며 해시는 인용을 푼 값과 원래 JSON 토큰을 함께 보관한다. 형태 오류에서는 부분 source 값을 내보내지 않고 전체 Message를 남긴다.
5. RESULT는 기존 CSV 읽기 하나에 기대 열 목록을 입력으로 준다. SourceLine 자체만 잘못되면 행 역할과 기존 아홉 값은 유지하고 원문 span 및 제안 근거가 있는 행 문제를 더한다. 기존 CSV 문법·인코딩·복구 정책은 유지한다.
6. P4 근거를 실제 가정과 구별하려고 `ContractStatus::ProposedUnverified`를 추가했다. 새 값과 오류의 바깥 근거 목록을 사용하며, 기존 capability 없는 결과의 근거는 바꾸지 않았다. 새 해시 오류 종류는 기존 probe의 오류 이름 변환에도 명시했다.

## gate 출력

실행 명령:
```text
.\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T094-row-id-contract\brief.md
```

최종 마지막 요약부(원문):
```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-130aa70a82ae42369e2e4692301f1fed.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 20 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

첫 번째 실패 부분(원문, 새 ShapeProblem의 기존 probe match 누락을 수정):
```text
error[E0004]: non-exhaustive patterns: `&error::ShapeProblem::ExpectedSha256` not covered
   --> crates\hbs_hilbench\src\probe\mod.rs:464:11
    |
464 |     match problem {
    |           ^^^^^^^ pattern `&error::ShapeProblem::ExpectedSha256` not covered
    |
note: `error::ShapeProblem` defined here
   --> crates\hbs_hilbench\src\error.rs:35:10
    |
 35 | pub enum ShapeProblem {
    |          ^^^^^^^^^^^^
...
 45 |     ExpectedSha256,
    |     -------------- not covered
    = note: the matched value is of type `&error::ShapeProblem`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pat
tern as shown
    |
481 ~         DuplicateKey { .. } => "DuplicateKey",
482 ~         &error::ShapeProblem::ExpectedSha256 => todo!(),
    |

For more information about this error, try `rustc --explain E0004`.
error: could not compile `hbs_hilbench` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

두 번째 실패 부분(원문, 중첩 if를 조건 체인으로 정리):
```text
error: this `if` statement can be collapsed
   --> crates\hbs_hilbench\src\wire.rs:206:9
    |
206 | /         if kind == ResultLineKind::Row && header == ResultHeader::SourceLocator {
207 | |             if let Some(cell) = cells.get(9) {
208 | |                 if let Some(value) = &cell.decoded {
209 | |                     if positive_decimal(value) {
...   |
220 | |         }
    | |_________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#collapsible_if
    = note: `-D clippy::collapsible-if` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::collapsible_if)]`
help: collapse nested if block
    |
206 ~         if kind == ResultLineKind::Row && header == ResultHeader::SourceLocator
207 ~             && let Some(cell) = cells.get(9) {
208 |                 if let Some(value) = &cell.decoded {
...
218 |                 }
219 ~             }
    |

error: this `if` statement can be collapsed
   --> crates\hbs_hilbench\src\wire.rs:207:13
    |
207 | /             if let Some(cell) = cells.get(9) {
208 | |                 if let Some(value) = &cell.decoded {
209 | |                     if positive_decimal(value) {
210 | |                         source_line = Some(SourceLine(value.clone()));
...   |
219 | |             }
    | |_____________^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#collapsible_if
help: collapse nested if block
    |
207 ~             if let Some(cell) = cells.get(9)
208 ~                 && let Some(value) = &cell.decoded {
209 |                     if positive_decimal(value) {
...
217 |                     }
218 ~                 }
    |

error: could not compile `hbs_hilbench` (lib) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `hbs_hilbench` (lib test) due to 2 previous errors
[gate] FAIL [clippy]: cargo failed (exit 101)
```

## 접점

- 추가 제안: `SourceLocatorPlace`, `SourceLocatorUnavailable`, `SourceLocatorAvailability`, `SourceLine`, `ScriptSha256`, `SourceLocatorData`, `SourceLocatorRead<T>`, `ContractStatus::ProposedUnverified`, `ShapeProblem::ExpectedSha256`.
- 변경 제안: `ResultFile::parse(bytes, ResultHeader)`, `ResultLine.source_line`, `ResultLineProblem::InvalidSourceLine`. 기존 확정 소비자는 수정하지 않았으며 현재 RESULT 시험 호출부만 Original을 명시한다.
- 설명: `docs/interfaces/hbs_hilbench.md` 16절.
- 상대 트랙용 바이트: `crates/hbs_hilbench/fixtures/result-locator.csv`; 원문·타입·오류 기대값: `crates/hbs_hilbench/tests/source_locator.rs`.
- 실행 가능한 가짜 응답: 대역 README P4 시나리오 및 `src/locator.rs`; 공개 클라이언트 사용 예: 대역 `tests/locator_contract.rs`.

## 지시서와 다른 점, 남은 것

범위 이탈 없음. 모델의 해시 비교·행 연결·낡음 표시, UI, 실제 hilbench 확인은 이번 범위 밖이다.
기존 P1 디버그 job의 SUMMARY 미지원은 유지한다. 새 P4 결과 요약 계약은 정식 job SUMMARY 시나리오로 확인했다.
RESULT 획득 도구, SHA-256 계산, 설정 변수·fallback·의존성은 추가하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·매니페스트·lock 변경 없음. 외부 코드 반입 없음. 기존 저장소의 계약 시험 방식과
공용 bounded/directory 보조 모듈을 재사용했다. 대역의 응답은 HC 행/P4에서 독립적으로 작성했다.

## "연동 미검증"으로 둔 가정

HC-181·236~240 전부 P4 제안이며 실제 hilbench 수용·동작 확인이 아니다. 기존 HC-166·197·211·220·221·224·225·235의 미검증 경계도 유지했다.
가짜 해시 a 64글자는 어떤 실제 바이트의 해시도 아니다. 여러 줄 셀, Batch/include 파일 식별,
FUNC 변환 입력, 진행의 슬롯 경계·terminal 의미는 P4의 열린 질문 그대로다. 새 가정 행 추가 요청은 없다.

## 매니저에게 요청

접점 7의 P4 읽기 표면과 RESULT 헤더 입력 변경을 리뷰·병합해 확정해 주기 바란다.
후속 모델 작업은 같은 실행 파일의 capabilities를 전달하고 새 읽기의 outcome/contracts를 사용해야 한다.
줄 번호는 보관한 바이트와 해시를 비교한 뒤에만 행 연결에 사용한다. 차단 질문은 없다.

## 사용자 지시

> [dev-a] T094 r1: D:\hbstudio-wt\coord\tasks\T094-row-id-contract\brief.md를 읽고 수행
