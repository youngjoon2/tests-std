# T016 r1 리뷰
- task: T016-catalog-roles | round: 1 | reviewed_commit: 79e371266d13c21835ea1ab7a257f887c8c48036
- main_at_review: bc81e2dfe2aef6ed2cb925d85100a6cfed5602b8 | merge_tree: 51b27385295c6c95e6dfd8290c5e8e018b42fe3e | conflict: 없음
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. 지시서는 매니저가 썼다)

## 수행한 검증

1. **문서에서 먼저 확인한 갈래.** 코드를 읽기 전에 확인했다.
   - **지속 자원의 시작과 끝**
     - 문서 03 §2 L32(그림의 "지속 자원 Start ─── 다음 슬롯으로")
     - L37 "주기 송신은 start/stop 사이 자원 띠로 표시한다."
     - L38 "context·지속 자원은 TC 경계를 넘어 유지될 수 있다."
     - §5 L68 "미확정 start/stop 연결은 후보로 표시", L69 "동일 key 재시작/종료"
   - **context를 정함과 참조함**
     - 문서 02 §3 L52 `SetContextValue,key=counter;value=3,…,저장`, L53 `ExpectContextValue,contextVar=counter;…,확인`
     - L60 "정의 전 참조 등 build 검사는 정적 검사와 구분한다."
     - "정의"와 "참조"라는 낱말이 문서에 있다.
   - **증거 종류 셋**
     - 문서 03 §4 L55(수신 구간), L57(끝 부근 상태 확보), L59(저장 출력·덤프 검사)
     - 같은 셋이 §2 L36 "수신은 구간, 상태 확보는 지점, 저장 결과 검사는 데이터 연결"에도 있다.
     - 문서에 그 밖의 갈래는 없다. L60 "native T32 배열 읽기 등 예외는 명령 카드대로"는 갈래가 아니라 카드별 예외다.
2. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `bc81e2dfe2aef6ed2cb925d85100a6cfed5602b8`(매니저가 알린 값과 같다).
   - 기준 확인: `merge-base --is-ancestor bc81e2d 79e3712` → 참.
   - 2~4단계: `switch --detach bc81e2d` → `merge --no-ff --no-edit 79e3712` 충돌 없음. 시험 병합 커밋은 `3d1f34c4eb3627224d4fb42d99fda1fdf9cb4a6a`, `HEAD^{tree}`는 `51b27385295c6c95e6dfd8290c5e8e018b42fe3e`이다.
   - 5단계: 여유 commit 14 GiB를 확인했다. 같은 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 실행하고, 이어서 main의 `tools\gate.ps1 -Tree $wt -Brief …\T016-catalog-roles\brief.md -ChangeBase bc81e2d…`를 돌렸다 → PASS. 통과한 시험은 모두 131개다(아래 "gate 출력").
   - 6단계: `git diff --stat bc81e2d...79e3712` → 5개 파일이다. `crates/hbs_catalog/{src/lib.rs, src/model.rs, fixtures/roles.rs, tests/roles.rs}`와 `docs/interfaces/hbs_catalog.md`다.
     - `Cargo.toml`과 `Cargo.lock`은 바뀌지 않았다.
     - `git diff --quiet bc81e2d 79e3712 --` 아래 파일들 → 차이 없음:
       - `tests/contract.rs`, `tests/evidence.rs`, `tests/properties.rs`
       - `fixtures/catalog.rs`
       - `src/search.rs`, `src/knowledge.rs`
       - `crates/hbs_plan`
3. **코드 읽기** (`src/model.rs`, `src/lib.rs`의 diff 전체)
   - 더한 것
     - `enum CommandRole { ResourceStart, ResourceStop, ContextDefinition, ContextReference, Other(String) }`
     - `enum EvidenceKind { ReceptionWindow, StateCapture, StoredResult, Other(String) }`
     - `Command`의 새 필드 둘: `roles: Knowledge<Vec<CommandRole>>`, `evidence_kind: Knowledge<EvidenceKind>`
     - `Command::new`가 두 필드를 `Knowledge::NotProvided`로 둔다.
   - 그 밖에 바뀐 코드가 없다. 조회·검색·근거 ID 구현(`search.rs`, `knowledge.rs`)은 그대로다. 새 항목을 채우거나 고치는 코드가 이 모듈 어디에도 없다.
   - 미검증 값은 기존 `Knowledge::Provided { evidence: Evidence::Unverified(UnverifiedBasis) }`를 그대로 쓴다. 그래서 "근거 ID가 하나 이상"이라는 보장이 타입으로 새 항목에도 걸린다(`UnverifiedBasis::new(first, rest)`).
   - 갈래마다 doc 주석에 문서 절과 줄이 있다. 수행한 검증 1의 줄과 맞는다.
4. **release 라이브러리.** `cargo build --locked --release -p hbs_catalog --lib`를 실행했다. `libhbs_catalog-a50cac10ac35a32d.rlib`(239,278 B)를 UTF-8로 읽어 아래 문자열을 검색했고, 모두 0건이다.
   - 새 fixture의 명령·alias 이름 여섯 개(`FakeSemantic…T016`)
   - Other 원문의 "가짜 역할"
   - 기존 fixture의 `FAKE-RUNNER-T008`
   - 문서 예시의 명령 이름 `SetContextValue`, `ExpectCanRx`, `SendCanMsgOnce`

   `fixtures/roles.rs`는 `#![cfg(test)]`이고 `src`의 모듈 트리에 없다. `cargo tree --locked -p hbs_catalog -e normal`의 출력은 `hbs_catalog v0.1.0 (…)` 한 줄이다.
5. **변이 시험.** 시험 병합 트리에서 하나씩 바꿨다. 매번 `cargo test --locked -p hbs_catalog --no-fail-fast`를 돌리고 `git checkout`으로 되돌렸다. 변이마다 여유 commit을 확인했고 13.9~14.1 GiB였다. 이 크레이트만 빌드했다.

   | 변이 | 바꾼 것 | 결과 |
   |---|---|---|
   | roles_default_empty | 역할 미제공의 기본값을 알려진 빈 목록으로 | 잡힘: roles 3개 |
   | evidence_default_other | 증거 종류 미제공의 기본값을 알려진 `Other("")`로 | 잡힘: roles 3개 |
   | infer_from_text | `Catalog::new`가 이름·`role` 문자열에 `Start`/`Reception`이 있으면 역할·증거를 채움 | 잡힘: `suggestive_text_and_classification_never_populate_semantics` |
   | normalize_roles(연속 중복만 제거) | `dedup()` | 살아남음. 결과가 같은 변이다. 시험의 중복은 떨어져 있다(1번째와 4번째) |
   | normalize_roles(모든 중복 제거) | 처음 나온 것만 남김 | 잡힘: `multiple_roles_keep_order_duplicates_…` |
   | trim_other | `EvidenceKind::Other` 원문의 앞뒤 공백 제거 | 잡힘: roles 2개 |

   끝난 뒤 `git status --porcelain`은 비어 있다.

## 수용 기준 대조

| # | 결과 | 근거 |
|---|---|---|
| 1 | 확인됨 | 네 갈래가 구분된다. `roles_and_evidence_preserve_each_status_in_name_alias_lookup_and_search`가 Known, NotProvided, Unverified를 증거 종류의 세 상태와 엮는다. 이름 정확 조회, alias 정확 조회, 검색에서 값·상태·HC ID가 넣은 그대로다 |
| 2 | 확인됨 | 문서 03 §4의 세 갈래와 `Other`. 같은 시험 |
| 3 | 확인됨 | `uninterpreted_role_and_evidence_text_remains_byte_exact`가 빈 문자열, 공백, CRLF, NUL, 한글, BMP 밖 문자, 결합 문자를 바이트로 비교한다. Known/Unverified 상태와 `Other`는 서로 독립이다. 변이 trim_other를 잡는다 |
| 4 | 확인됨 | 이름, alias, 허용 키, lifecycle 세 문자열, effect, KB에 시작·끝·context·증거를 떠올리게 하는 글자(영어와 한글)를 넣고 Expect 분류도 줘도 새 두 항목은 `NotProvided`다. 변이 infer_from_text를 잡는다. 코드에 그런 길이 없다(수행한 검증 3) |
| 5 | 확인됨 | 기존 시험 세 파일과 기존 fixture가 바뀌지 않았다(diff 없음). gate에서 contract 11, evidence 5, properties 2, compile-fail doctest 1이 통과한다. 공개 표면의 변화는 보고서 "접점" 절에 전과 후로 있다. `Command`를 struct literal로 만드는 외부 호출자는 새 필드를 넣어야 한다. 저장소 안에는 그런 호출자가 없다 |
| 6 | 확인됨 | `crates/hbs_plan` diff 없음. gate에서 계약 24와 속성 2가 통과한다 |
| 7 | 확인됨 | 설명 문서 2절 표(새 항목), 2.1절(갈래별 근거, 복수 역할 판단, 미제공과 빈 목록), 2.2절(쓰는 법), 4절 표(공급자가 지킬 것), 5절(새 행 후보, 호출자가 가정하면 안 되는 것). 지시서의 두 예("제공 안 됨을 자원이 아님으로 읽는다", "`role` 문자열을 스스로 해석한다")가 모두 금지로 적혀 있다 |
| 8 | 확인됨 | `fixtures/roles.rs`의 가짜 명령 다섯 개에 Known, NotProvided, Unverified(근거 여러 개), Other(한글·BMP 밖 문자), 네 역할, 세 증거 종류가 있다. `shared_semantic_fixture_covers_all_states_and_documented_kinds`. release 확인은 수행한 검증 4 |
| 9 | 확인됨 | gate PASS, `cargo tree` 한 줄 |

## 매니저가 물은 것

1. **문자열에서 만드는 길.** 없다. 새 항목에 값을 쓰는 코드는 `Command::new`의 `NotProvided` 두 줄뿐이다. 공급자가 주지 않으면 조회와 검색 결과에서도 `NotProvided`다(수용 기준 4).
2. **갈래와 근거.** 문서에 있는 것뿐이다. 근거 줄은 모두 그 뜻을 말한다(수행한 검증 1). 문서에 없는 갈래는 만들지 않았다. `Other`는 갈래가 아니라 원문을 담는 통로라고 설명 문서 2.1절이 밝혔다. 덜 들어맞는 근거가 하나 있지만 틀린 것은 아니다.
   - `StateCapture`의 근거에 L58("증거 확보와 최종 PASS/FAIL 계산은 다른 시점일 수 있다")이 함께 있다.
   - 이 문장은 상태 확보에만 해당하지 않고 증거 전반에 대한 말이다.
3. **목록 전체에 상태를 붙인 설계.** 세 상태를 위험한 쪽으로 섞지는 않는다.
   - 하나라도 미확인이면 목록 전체가 미검증이다. 그래서 확인된 역할이 미검증으로 보일 수는 있어도, 미확인 역할이 알려짐으로 보이는 일은 없다.
   - 빈 목록(`Known(vec![])`)과 `NotProvided`는 값으로 구분된다(`absent_roles_and_explicit_empty_roles_stay_distinct`, 변이 roles_default_empty).
   - 다만 설명 문서는 목록이 "완전한 역할 목록이라는 보장도 아니다"라고 하고, 빈 목록도 "공급 범위를 넘어 부재를 증명하지 않는다"고 한다. 그래서 호출자는 어떤 상태에서도 "이 명령은 자원을 끝내지 않는다"를 확정할 수 없다.
   - 이것은 문서 03 §5 L67~L68("모든 자원 key/의존성이 catalog에 정의된 것은 아니다", 미확정 연결은 후보)과 맞는다. T015 지시서에서 실행 모델이 이 점을 전제로 하게 하면 된다.
4. **"그 밖"과 근거 ID.** `Other(String)`의 원문은 바이트 그대로다(수용 기준 3). 미검증의 근거 ID가 하나 이상이라는 보장은 기존 `UnverifiedBasis` 타입이 그대로 건다.
5. **기존 항목과 `hbs_plan`.** 수용 기준 5, 6.
6. **fixture와 명령 이름.** 수행한 검증 4.
7. **설명 문서.** 수용 기준 7.
8. **가정 대장에 올릴 행(HC-190 후보).** 내용은 문서와 맞는다. 문서는 그런 데이터가 지금 있다고 말하지 않는다. 그래서 "가정"이 맞고, 틀렸을 때의 영향(제공 안 됨이나 Other로 남는다)도 질문 목록 Q-04의 대안("미확정으로 표시하고 KB 카드 본문을 함께 보여 준다")과 맞는다. 등록할 때 맞춰야 할 것이 둘 있다.
   - **가정 대장 14.4절 "가정하지 않는 것"에 같은 내용이 있다.** "명령의 증거 종류(수신 구간, 상태 확보, 저장 결과 검사)를 기계적으로 읽는 방법(Q-04, 제안 P2)"이다. 14.4절 머리말은 "여기에 기대는 코드가 필요해지면 먼저 위 표에 행을 만든다"이다. HC-190을 표에 넣으면 이 항목을 빼거나 HC-190으로 옮겼다고 적어야 두 절이 모순되지 않는다.
     - 제안의 "catalog 또는 KB에서"의 KB 쪽도 걸린다. 같은 14.4절의 "KB 본문의 내부 구조(…)(Q-05)"와 닿는다. HC-154도 같은 문구를 쓰므로 선례는 있다.
   - **문서 01 §5 L65와 문서 03 L99를 함께 적는 편이 문서와 맞다.**
     - L65는 "기계 판독 가능한 시간/evidence 계획과 resolved 자원 조회도 추가 계약이다"이다. L99는 "추가 시간 metadata API가 이미 있다고 가정하지 않는다"이다.
     - 제안은 L60~L65를 "관련"으로만 적었다. 그러나 이 두 문장은 그런 데이터가 지금 계약에 없을 수 있다는 쪽의 근거다. 미정이나 "틀렸을 때 영향"에 그렇게 적어야 지금 상태가 "제공 안 됨"일 가능성이 드러난다.

## 결함

없음.

## 이전 결함의 상태

없음(첫 회차).

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 hilbench catalog나 KB에서 역할과 증거 종류를 읽을 수 있는지 | 이 PC에 설치본이 없다. 문서에도 필드가 없다(HC-159, Q-04, Q-27). 이 작업은 받는 통로만 만든다 |
| 새 항목을 쓰는 쪽(`hbs_plan`)의 동작 | 범위 밖이다. T015에서 본다 |
| 연속된 같은 역할의 보존 | 시험의 중복은 떨어져 있다(수행한 검증 5). 이 모듈에는 목록을 고치는 코드가 없어서 결함으로 올리지 않았다 |

## gate 출력

main bc81e2d의 `tools\gate.ps1`을 review-2의 시험 병합 트리(3d1f34c)에 돌린 출력이다. 리뷰어가 호출한 결과는 `target\t016-gate.log`에 저장했다. 아래는 그 원문에서 입력 단계, 새 `roles` 시험 전체, `hbs_plan` 시험의 결과 줄, `hbs_catalog` doctest, 의존·경로 단계를 옮긴 것이다. 나머지 시험도 모두 `ok`이고 실패와 ignore는 없다. 통과한 시험은 모두 131개다. 시작 전 여유 commit은 14 GiB였고 exit 0이다.

```text
[gate] START inputs
> git merge-base --is-ancestor bc81e2dfe2aef6ed2cb925d85100a6cfed5602b8 HEAD
> git merge-base --is-ancestor bc81e2dfe2aef6ed2cb925d85100a6cfed5602b8 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T016-catalog-roles\brief.md; change-base=bc81e2dfe2aef6ed2cb925d85100a6cfed5602b8
…
     Running tests\contract.rs (target\debug\deps\contract-b41212476718b0b3.exe)
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\evidence.rs (target\debug\deps\evidence-dc1792ce3120c352.exe)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-6a9a5e3029b57313.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
     Running tests\roles.rs (target\debug\deps\roles-c435d9a1320fa900.exe)
running 7 tests
test absent_roles_and_explicit_empty_roles_stay_distinct ... ok
test multiple_roles_keep_order_duplicates_and_do_not_imply_complete_knowledge ... ok
test suggestive_text_and_classification_never_populate_semantics ... ok
test shared_semantic_fixture_covers_all_states_and_documented_kinds ... ok
test supplied_semantics_do_not_replace_raw_metadata_or_classification ... ok
test uninterpreted_role_and_evidence_text_remains_byte_exact ... ok
test roles_and_evidence_preserve_each_status_in_name_alias_lookup_and_search ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
…
     Running tests\contract.rs (target\debug\deps\contract-b8d99e64a934fbd2.exe)
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\properties.rs (target\debug\deps\properties-b781335e81b63078.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
…
   Doc-tests hbs_catalog
running 1 test
test crates\hbs_catalog\src\lib.rs - (line 7) - compile fail ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s
…
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-0ec92fd1af8b4d60bc7d9f71bf14386a.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
