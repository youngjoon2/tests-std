# T013 r1 보고
- Instruction-Rev: 7
- task: T013-plan-core | round: 1 | status: done
- branch: task/T013-plan-core | commit: d0f556e6c8a63033aa45fe2076cbae9cfb5711fb | gate: PASS

## 변경 요약

`hbs_plan`에 `calculate(&Document, Option<&Catalog>) -> Plan`을 구현했다. 숫자 TC/Sequence 순서와 파일 순서 행, catalog 기반 분류, 네 공유 관측 규칙, Wait 직접 대기를 제공한다. 미확정은 이유와 원인 행을 가진 결과이며, 원문 입력 상태와 Studio 계산 근거, 공급 지식의 미검증 근거를 보존한다. 제품 코드에 명령 이름에 따른 분기나 내장 명령 목록은 없다.

접점 설명과 테스트 전용 가짜 문서/catalog fixture를 추가했다. 계약 테스트 24개, 작은 생성 입력 속성 테스트 2개가 통과했다. 전체 workspace gate가 통과했으며 커밋 후 작업 트리는 깨끗하다.

## 수용 기준별 근거

아래 함수는 별도 표시가 없으면 `crates/hbs_plan/tests/contract.rs`에 있다. 기대값 옆에 문서 절·줄, HC ID를 적었다.

| 기준 | 구현·시험 근거 |
|---|---|
| 1 | `numeric_execution_order_groups_nonadjacent_rows_in_file_order`: 2/10 TC와 2/10 Sequence를 숫자로 정렬하고 떨어진 동일 슬롯 행을 파일 순서로 묶는다. 문서 03 §1 L8~L9, HC-149. |
| 2 | `unknown_sequence_blocks_its_tc_but_keeps_other_tc_known`, `unknown_tc_and_unresolved_csv_regions_are_never_silently_dropped`: 빈 번호·dash·비숫자·열린 인용 구역을 gaps로 보존한다. scope와 전파 규칙은 접점 문서 4절. |
| 3 | `classification_distinguishes_missing_catalog_missing_command_and_missing_kind`, `ambiguous_other_and_unreadable_classifications_have_distinct_reasons`: 지식 미도착, 이름 없음, 복수 후보, 분류 미제공, Other 원문, 읽을 수 없는 명령 셀을 구분한다. |
| 4 | `supplier_name_alias_and_kind_evidence_survives_derivation`: 분류뿐 아니라 채택한 이름/alias 및 비교 정책 근거가 슬롯까지 전달된다. |
| 5 | `catalog_lookup_controls_alias_and_ascii_case_without_normalization`: alias·ASCII 비교는 Catalog 조회만 사용한다. 비ASCII 대소문자·공백을 별도로 정규화하지 않는다(HC-188). |
| 6 | `Observation`은 계획 ms·규칙·결정 행을, `Fact`는 근거 전체 행과 typed 미확정 이유를 준다. 네 기준 시험과 동률 시험이 검증한다. |
| 7 | `action_maximum_uses_the_winning_row_and_never_adds_windows`, `expect_only_uses_the_longest_window_including_every_tie`, `action_expect_zero_uses_five_even_if_expect_is_longer`, `action_only_zero_has_no_additional_shared_wait`, `context_document_example_requires_supplied_classification`: 문서 03 §1 L14~L20 및 문서 02 §3 L52~L57의 기준값을 확인한다. |
| 8 | 위 Action 기준 시험이 HC-151·HC-152를 확인한다. Action 최대 0 / Expect 1000도 계획 5ms다. 실제로 최소 5ms보다 늘어나는 조건은 모델에 입력·출력이 없으며, 계획값을 실제 소요로 확장하지 않는다. |
| 9 | `every_unreadable_window_or_classification_blocks_its_shared_window`, `legacy_timeout_blocks_all_windows_but_not_explicit_direct_wait`: 불명 행을 제외해 최댓값을 내지 않는다. legacy 모든 슬롯이 미확정이다. |
| 10 | `original_empty_dash_digits_and_unresolved_window_inputs_remain_distinct`: 원래 Reading을 보존하고 별도 계획 해석에 HC-020/148/187을 붙인다. |
| 11 | `wait_examples_keep_direct_wait_and_shared_cycle_separate`, `context_document_example_requires_supplied_classification`, `absent_wait_param_uses_csv_for_direct_wait_but_leaves_composition_unknown`: 50/100, 100/0, 문서 02 예시와 생략 선택을 확인한다(문서 03 §3 L43~L47). |
| 12 | `explicit_invalid_wait_never_falls_back_to_csv`: 빈 값·0·앞자리 0·음수·소수·단위·비ASCII 숫자·overflow·중복·대소문자 후보를 구분한다. 명시 값은 HC-189를 남긴다. |
| 13 | `mixed_wait_compositions_remain_unknown_but_position_is_preserved`, 생략 시험 및 Wait 예시 시험: 단일 explicit 양수 Wait만 cycle 기여를 계산한다. Action/Expect/Wait 혼합 및 생략의 합성은 미확정이다. 접점 문서 6절. |
| 14 | `wait_name_prefix_never_overrides_supplied_nonwait_classification`: Wait 접두사인 Action은 Action 그대로이며 조건 대기를 Other로 공급하면 미확정이다. |
| 15 | `empty_headerless_and_broken_inputs_remain_total_without_fabricating_cells`, `maximum_representable_times_are_not_summed_or_narrowed`; `tests/properties.rs`의 고정 seed 13013/13014, 독립 384회/256회 생성 입력. 결정성·행 보존·소속의 완전한 분할·원인 행 유효성·문서 규칙 oracle을 확인한다. |
| 16 | `input_identity_tracks_content_versions_and_unversioned_catalog_changes`: 정확한 원문과 catalog의 버전/레코드/근거를 소유한다. 편집 후 내용 및 같은 미제공 버전의 다른 레코드를 구분한다. |
| 17 | `Plan::source = StudioPlan`, 모든 시간은 `PlannedMillis`. 실측·live 위치·총소요 자리가 없다. Action zero 및 Wait 100/0 시험이 공유 대기와 직접 대기를 분리한다. |
| 18 | `docs/interfaces/hbs_plan.md`: 보장별 범위 대조, 공개 표면·사용법, 미확정 이유, 기준 2/9/13 정책, HC 가정, 호출자 금지 추론, fixture 사용법을 기록했다. |
| 19 | Cargo.toml/Cargo.lock 변경 없음. gate 의존 검사에서 R1·방향·라이선스/출처 PASS. |
| 20 | 아래 release 측정. 1만 행의 최초 계산과 한 셀 편집 뒤 재계산을 분리 측정했다. |

## 설계 결정과 이유

1. `Outcome::Determined`는 계산 가능한 계획값이며 hilbench 검증 상태가 아니다. `Basis`에서 Studio/문서 해석 HC 목록과 공급자의 `Evidence`를 분리했다. 불명 결과를 숫자 0으로 바꾸는 경로가 없다.
2. 소속이 불명인 행도 모두 `Plan::rows`와 `order.gaps`에 남긴다. TC만 읽히면 그 TC의 슬롯들, TC도 읽지 못하면 전체 슬롯의 소속·관측·Action 순서를 미확정으로 둔다. 원인 목록은 `UnplacedRows(scope)`에서 gaps로 간접 연결하여 슬롯 수×불명 행 수의 복제를 피했다.
3. Action이 있는 슬롯의 Expect WindowTime이 불명인 경우도 보수적으로 관측 구간을 미확정으로 둔다. 알려진 행만 계산하는 잘못된 확정값을 피하기 위한 기준 9 정책이다.
4. 단일 Wait + 명시 양수 waitTime에서 CSV cycle을 계산하는 구조는 HC-153과 매니저 결정 3에 따라 숫자에 일반화했다. 문서의 50/100·100/0 숫자만 특수 처리하지 않는다. 혼합, 생략 합성, 남은 창의 시간축 기준과 residual 대기, 총소요는 계산하지 않는다.
5. 입력 식별은 revision 대신 정확한 내용이다. 원문과 전체 catalog 레코드를 소유하여 버전 문자열이 같거나 미제공인 별도 입력도 구분한다. 문서 로컬 RowId를 다른 파싱 결과에 적용하는 것은 금지하며 모델 계층은 요청 revision을 별도로 연결해야 한다.
6. 의존성을 추가하지 않고 std 기반 고정 seed 생성 시험을 사용했다. 매 사례는 최대 24개 입력 조각 또는 23행, catalog 최대 7개이며 이력·스냅샷을 사례 간 누적하지 않는다.

### 1만 행 release 측정

실행 명령: `cargo run --release --locked -p hbs_plan --example measure_plan`.

가짜 Action/Expect 명령 두 개, 100 TC × 50 슬롯 × 2행 = 10,000행, 원문 292,451바이트. 최초 parse 및 sample별 Editor 복제/생성은 측정에서 제외했다. warmup 1회 후 11회, `Instant`와 `black_box`로 측정했다. 계획 결과 생성·할당·해제를 포함한다. 각 sample에 새 Editor를 만들어 5,001번째 데이터 행 WindowTime 100→300을 한 번 편집하고, 편집과 재계산을 별도로 측정했다. 사례마다 모두 해제하며 기록을 누적하지 않는다. 통과 임계값은 없다.

최종 코드 측정 출력:

```text
rows=10000 slots=5000 bytes=292451 samples=11 warmup=1; plan allocation/drop included; parse excluded
initial_plan_ns min=19057800 median=21557900 max=24621300
edit_only_ns min=6866200 median=7483400 max=8726600
recalculated_plan_ns min=16285200 median=21334600 max=25164400
```

계획 계산 중앙값 21.5579ms, 편집 7.4834ms, 편집 후 계획 재계산 21.3346ms다. PF-3의 1ms를 넘으므로 모델 계층은 백그라운드에서 계산하고 최신 입력 결과만 적용해야 한다. 파일 읽기와 화면 그리기를 포함한 측정은 아니다.

## gate 출력

첫 실행은 생성 시험의 타입 복잡도 Clippy 경고로 실패했다. 테스트의 oracle 멤버 타입에 별칭을 붙여 해결했으며 경고를 허용하지 않았다. 실패 부분:

```text
error: very complex type used. Consider factoring parts into `type` definitions
   --> crates\hbs_plan\tests\properties.rs:179:25
    |
179 |         let mut oracle: BTreeMap<(u64, u64), Vec<(usize, bool, u64)>> = BTreeMap::new();
    |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#type_complexit
y
    = note: `-D clippy::type-complexity` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::type_complexity)]`

error: could not compile `hbs_plan` (test "properties") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
[gate] FAIL [clippy]: cargo failed (exit 101)
```

최종 실행: `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T013-plan-core\brief.md`. 마지막 요약부:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-bbe9de7997484cf08428a58dcb4c788d.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

전체 실행 기록은 자기 worktree의 `target/t013-gate-r1.log`와 `target/t013-gate-r1-second.log`, 측정 기록은 `target/t013-measure-r1.log`에 있다. PowerShell의 native stderr 리다이렉션 래퍼는 cargo 상태 출력에도 NativeCommandError 표기를 붙였으나, 최종 gate 및 측정 프로세스 종료 코드는 각각 0이었다.

## 접점

- 제안 표면: `crates/hbs_plan/src/lib.rs`, `model.rs`의 공개 타입 및 `calculate`.
- 설명: `docs/interfaces/hbs_plan.md`.
- 타 트랙 fixture: `crates/hbs_plan/fixtures/plan.rs`의 `DOCUMENT`, `CONTEXT_DOCUMENT`, `snapshot()`. 모두 테스트 전용 가짜 입력이며 제품 fallback에 연결되지 않는다.
- 기존 `hbs_doc`·`hbs_catalog` 접점은 변경하지 않았다. 공개 접점 6의 첫 부분이며 리뷰·병합으로 확정하기 전에는 의존 작업을 시작하지 않는다.

## 지시서와 다른 점, 남은 것

수정 범위 이탈 없음. UI, 조건 대기 시간, 증거·판정 시점, 지속 자원, start/stop 후보, context 흐름, 편집 영향, Studio 검사, hilbench 실행·조회는 요청 범위 밖으로 남겼다. 실제 hilbench 또는 장비 검증은 하지 않았다. 다른 프로세스 창의 상태·화면을 읽거나 입력을 합성하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

일반 의존은 기존 `hbs_doc`·`hbs_catalog`뿐이다. Cargo.toml/Cargo.lock 및 그 밖의 보호 경로 변경 없음(허용된 새 접점 문서 제외). 외부 소스 복사·신규 크레이트·설정·환경 변수 읽기 없음. 새 코드는 이 작업에서 작성했다.

## "연동 미검증"으로 둔 가정

HC-151 유효 Action 시간, HC-152 cycle 0과 5ms, HC-153 Wait 순서/제한된 cycle 기여, HC-189 waitTime 숫자 표기를 사용해 값을 계산하고 근거를 결과에 남겼다. 문서 Reading의 HC-146~150/187 및 빈 WindowTime HC-020도 이어진다. catalog의 HC-154 분류와 이름/alias·HC-188 조회 근거를 공급된 그대로 보존한다. fixture의 공급값은 모두 미검증이다. 새 HC 후보를 추가로 가정하지 않았다.

## 매니저에게 요청

현재 작업의 차단 요청이나 의존성 요청은 없다. M4 분류 공급자 구현 시, `CommandKind::Wait`에는 문서 03 §3 L42~L48의 직접 대기 의미만 실어야 한다. 현재 catalog 표면으로 조건 대기와 일반 직접 대기를 구별할 추가 metadata는 없으므로, 조건 대기 또는 분류 근거가 없는 명령은 Other/NotProvided로 공급해야 한다. 이 한계를 접점 문서 6절에 적었으며 이번 작업에서 이름 기반 예외나 상대 접점 변경을 추가하지 않았다.

## 사용자 지시

> [dev-b] T013 r1: D:\hbstudio-wt\coord\tasks\T013-plan-core\brief.md를 읽고 수행
