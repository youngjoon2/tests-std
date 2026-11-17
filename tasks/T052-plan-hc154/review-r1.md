# T052 r1 리뷰
- task: T052-plan-hc154 | round: 1 | reviewed_commit: 07969be3d4a131df1a62ad63e7b02ebaa721b8ea
- main_at_review: d9a11143013e6e683b0fd412a148f39586260e1b | merge_tree: ba8d5d3f19e5ebf1103bf992e7c206066a68e7b8
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`). 지시서에는 reviewer-hbstudio-2로 적혀 있으나 매니저가 옮겼다.

## 수행한 검증

### 시험 병합과 gate

- main d9a1114에 detached로 서서 07969be를 `--no-ff`로 시험 병합했다. 충돌은 없고 트리는 ba8d5d3f19e5ebf1103bf992e7c206066a68e7b8다.
- main의 gate 사본으로 PowerShell 도구에서 직접 돌렸다(11:48:56~11:50:32, PASS).
  - 시험 결과 줄 69개 모두 ok, 합계 506 passed, FAILED 0. 새 시험 `classification_basis` 5개 포함.
  - `hbs_debug`를 포함한 다른 모듈의 시험도 모두 통과했다.
- 판정 직전에 main이 d9a1114 그대로인 것을 확인했다.
- 바뀐 경로는 6개다.
  - 제품 소스는 `crates/hbs_plan/src/row.rs`의 한 줄(`classify`에 `basis.assume("HC-154")`)이다.
  - 시험 넷(`basis_contract.rs`, `observation_basis.rs`, `support/basis.rs`, 새 `classification_basis.rs`)과 `docs/interfaces/hbs_plan.md`다.
  - 매니페스트와 lock은 바뀌지 않았다.

### 구현을 읽기 전에 문서에서 센 기대(TS-5)

접점 6 문서 3절·3.1절의 `CatalogClassification` 행·3.2절에서, HC-154가 한 번 들어야 하는 사실과 들면 안 되는 사실을 먼저 적었다.
- **HC-154가 한 번 든다**(분류 규칙을 적용하거나 그 근거를 전달받음. 분류가 미확정이어도 같다)
  - 행 `classification`, 직접 대기, 조건 대기 상한(`conditional_wait_maximum`)
  - 슬롯의 `action_order`와 `observation`
  - 관계(이벤트, 지속 자원·context 연결, 순서 미확정 그룹, `unknown_roles`)
  - 증거 `representation`·`CannotCheck`·`judgment`
  - Studio 검사, 편집 영향의 `change`
- **들면 안 된다**: 실행 순서(`plan.order`), 행 `window`(WindowTime), 증거 종류 `kind`. 3.2절이 "분류·WindowTime·Params를 실행 순서의 근거로 끌어오지 않는다", "증거 종류 `kind`는 이름 조회·공급 종류의 근거다"라고 적는다.
- 3.2절 첫 줄은 "분류 사실은 `CatalogClassification`과 HC-154를 함께 전달한다"다. 그래서 분류 사실 한 곳에 HC-154를 더하면 전달받는 사실에 함께 실리는 것이 문서의 설계다. 제품의 한 줄 변경이 이것과 맞는다.

### 질문 1: 사실마다 HC-154가 한 번, 쓰지 않는 사실에는 없음

새 시험 `crates/hbs_plan/tests/classification_basis.rs`의 도우미 `assert_classification_assumption(basis, n)`은 두 개수를 함께 센다. 하나는 `assumptions` 안의 HC-154이고, 다른 하나는 `rules` 안의 `CatalogClassification`이다. 둘 다 정확히 `n`(1 또는 0)이어야 한다. 그래서 빠짐, 섞임, 중복을 모두 잡는다.

| 시험 | 덮는 사실(기대 개수) |
|---|---|
| `unknown_classification_and_lookup_failures_keep_the_assumption_in_dependent_facts` | 분류 미확정 다섯 갈래(catalog 없음, 명령 없음, 분류 미제공, Other, 모호). `classification`·상한·`action_order`·`observation`·`CannotCheck`·`unknown_roles`·검사 셋(1), 실행 순서·`window`·`kind`(0) |
| `conditional_maximum_retains_classification_basis_even_when_the_class_is_unknown` | 조건 대기 상한(1), 분류가 Wait와 부딪치는 경우와 모르는 경우 |
| `relation_events_links_groups_and_studio_checks_each_retain_classification_basis` | 관계 이벤트 넷, 자원 연결, context 연결 둘, 순서 미확정 그룹, 검사 둘(1) |
| `independent_facts_exclude_classification_even_when_the_supplier_has_known_values` | 분류가 알려진 경우의 실행 순서·`window`·`kind`(0)와 표현·판정(1) |
| `every_edit_impact_retains_the_classification_basis_of_its_compared_facts` | 편집 영향의 각 갈래의 `change`(1) |

- 직접 대기는 기존 `basis_contract.rs::direct_wait_basis_tracks_only_the_selected_time_source`가 완전한 집합으로 본다.
- 표의 기대는 문서의 경계(3.2절)에서 고른 개수이고, 출력에 있는 규칙에서 고르지 않는다(도우미의 주석과 같다).
- 기대가 문서에서 센 것과 같다.

### 질문 2: 3.3절과 시험의 T052 허용

- 문서 3.3절("알려진 어긋남 — T052")은 통째로 지워졌다. `hbs_plan.md`와 `crates/hbs_plan` 안에 `3.3`·`T052`라는 글자가 더 없다. 3절·3.1절·3.2절의 계약 문장은 바뀌지 않았다.
- 시험 도우미 `support/basis.rs`의 `assert_basis_with_t052_gap`가 `assert_basis`로 바뀌었다. 허용 분기도 지워졌다. 그 분기는 기대에 HC-154를 적어 두고 제품에 없으면 기대에서 빼 주던 것이다. 이제 `assumptions`를 기대 목록과 그대로 대조한다.
- T045의 시험 여덟(`basis_contract.rs` 다섯, `observation_basis.rs` 셋)은 diff로 보면 호출 이름, 시험 이름의 `_with_t052_gap` 접미사, 주석만 바뀌었다. 기대 목록(`Basis { rules, assumptions, catalog_evidence }`)은 한 글자도 바뀌지 않았다.
  - T045가 이미 HC-154를 기대에 적어 두었으므로, 이제 완전한 약속을 그대로 검사한다.
  - 보고서의 "기존 시험의 기대 변경 확인" 표와 같다.

### 질문 3: 변이

변이를 하나씩 걸고 `cargo test --locked -j 4 --no-fail-fast -p hbs_plan -p hbs_debug`를 돌렸다. PowerShell 직접 실행이고, 끝마다 원래 바이트로 되돌렸다. 끝난 뒤 `git status --porcelain`은 비어 있다.

| # | 변이 | 결과 |
|---|---|---|
| P1 | 분류 사실에서 HC-154를 뺌(`row.rs::classify`의 새 줄 삭제). 보고서의 "누락" | 잡힘(13개): 새 시험 다섯 전부와 T045의 시험 여덟 전부 |
| P2 | 실행 순서에 HC-154를 더함(`calculate.rs`). 보고서의 "혼입" | 잡힘(3개): `execution_and_action_order_have_separate_exact_bases`와 새 시험 둘 |
| P3 | 행 `window`에 HC-154를 더함(`row.rs::window_time`) | 잡힘(2개): 새 시험 둘 |
| P4 | 증거 종류 `kind`에만 HC-154를 더함(`evidence.rs`). **T045 r2 리뷰 관찰 1의 변이** | 잡힘(2개): `independent_facts_exclude_classification_even_when_the_supplier_has_known_values`와 `unknown_classification_and_lookup_failures_keep_the_assumption_in_dependent_facts` |

- T045 r2 관찰 1(`kind`에만 HC-154를 더하는 변이가 통과)은 이제 새 시험이 잡는다(P4).
- 다른 모듈: gate 전체에서 `hbs_debug`를 포함한 모든 시험이 통과했다. 이 변경이 다른 모듈의 시험에 영향을 주지 않는다.
  - 변이 P1~P4에서도 `hbs_debug`의 시험은 하나도 실패하지 않았다. `hbs_debug`의 시험이 HC-154의 있고 없음을 보지 않는다는 뜻이다(관찰 1).

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 분류 사실마다 HC-154 한 번, 미확정 포함 | 확인됨 | 질문 1의 표, P1 |
| 2 분류를 쓰지 않는 사실에는 없음 | 확인됨 | 실행 순서·`window`·`kind`의 0 단정, P2~P4 |
| 3 3.3절과 T052 허용이 없음, 완전한 약속 | 확인됨 | 질문 2 |
| 4 두 변이에서 실패 | 확인됨 | 보고서의 둘과 리뷰어의 P1·P2(같은 자리), 더해 P3·P4 |
| 5 기대를 바꾼 기존 시험의 목록 | 확인됨 | 보고서의 표 여덟. diff로 기대 목록 불변 확인 |
| 6 제품 소스는 `hbs_plan/src`만, 매니페스트·lock 불변, gate | 확인됨 | 한 줄, gate PASS |

## 결함

없음.

## 이전 결함의 상태

없음(1회차). T045 r1 F1(HC-154 누락)이 이 작업으로 해소됐다. T045 r2 관찰 1도 새 시험이 잡는다(P4).

## 지시서의 문제

없음.

## 관찰(결함 아님)

1. **`hbs_debug`의 시험은 근거 목록의 HC-154를 보지 않는다.** P1~P4 모두에서 `hbs_debug`의 시험이 통과했다. `hbs_debug`가 `hbs_plan`의 근거를 그대로 옮긴다면, 옮긴 근거가 같은지를 보는 시험이 그 모듈에 있는지는 이 작업의 범위 밖이다. 디버그 화면이 근거를 그리게 될 때 참고한다.

## 확인하지 못한 것과 이유

- 실제 hilbench가 필요한 것: 없음. HC-154는 가정 대장의 "가정" 그대로이고, 이 작업은 상태를 바꾸지 않는다.
- 화면에서 근거를 그리는 것: 아직 화면이 없다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`), PowerShell 도구에서 직접, 11:48:56~11:50:32, 시험 병합 트리 ba8d5d3f. 시험 줄은 줄였다(시험 결과 줄 69개 모두 ok, 합계 506 passed, FAILED 0).

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
> git merge-base --is-ancestor 24a91c933a45c0d0bda9f70a9f7bd192c13d132e HEAD
> git merge-base --is-ancestor d9a11143013e6e683b0fd412a148f39586260e1b HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T052-plan-hc154\brief.md; change-base=d9a11143013e6e683b0fd412a148f39586260e1b
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review\target
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 9 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review\Cargo.toml --metadata-path D:\hbstudio-wt\review\target\gate-dependencies-ec82ee12e7a7484eb18c987abd7fb7e7.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
