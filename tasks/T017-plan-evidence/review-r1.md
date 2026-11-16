# T017 r1 리뷰
- task: T017-plan-evidence | round: 1 | reviewed_commit: 0d9e7241b5ea286fff246fd7718fc910efdd7bad
- main_at_review: 27068b11b83f2e147654e1816712d76097314a93 | merge_tree: 2f838211ca74a8dc15defa49edf485a41a447d55
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- 여유 commit 메모리는 12.4~14.2 GiB였다. 빌드와 시험 전마다 확인했다.
- 시험 병합:
  - review worktree가 깨끗한 것을 확인한 뒤 `switch --detach 27068b1`, `merge --no-ff --no-edit 0d9e724`을 했다. 충돌은 없다.
  - 병합 결과 트리는 `2f838211ca74a8dc15defa49edf485a41a447d55`다.
  - 커밋은 하나이고 부모는 지시서 base 162c13d다.
- 기준 뒤에 main에는 `hbs_plan`을 쓰는 T019(`hbs_debug`)가 들어왔다.
  - T017은 `Rule`과 `Reason`에 갈래를 더했다. 병합 트리에서 `hbs_debug`가 컴파일되고 그 시험이 통과한다(gate).
- `diff --stat`: 16개 경로이고 모두 `crates/hbs_plan/**`와 `docs/interfaces/hbs_plan.md` 안이다. `Cargo.toml`과 `Cargo.lock`은 그대로다.
- main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase 27068b1…`로 돌렸고 PASS다(04:33:27~04:34:45). 출력은 맨 아래에 있다.
  - `hbs_rpc`의 예전 간헐 실패는 나오지 않았다.
- gate, 탐침, 변이 실행 뒤마다 실행 파일 경로가 `D:\hbstudio-wt\review\target\` 아래인 프로세스는 0개였다.
- 보고서의 Instruction-Rev 8은 배분 시점의 값이다. Rev 9의 변경(계층 규칙 3과 대역 예외)은 이 작업과 겹치지 않는다.

### 구현을 읽기 전에 문서에서 정한 기대(TS-5)

| 입력 | 기대 | 근거 |
|---|---|---|
| Action 100/300 + Expect 1000, Expect가 수신 | 0~300ms(계획), 1000 아님 | 문서 03 §1 L19~L20, §2 L27~L31, §4 L55, HC-205 |
| 같은 Expect가 상태 확보 | 300ms 창의 끝 부근. 폭(ms)을 만들지 않음 | §4 L57, HC-206 |
| 같은 Expect가 저장 결과 | 구간 없음, 연결의 다른 끝은 정할 수 없음. 관측 창에 기대지 않음 | §4 L59, §2 L36 |
| Expect만 있는 슬롯(700, 200) | 수신 0~700 | §1 L15(HC-044) + HC-205 |
| Action+Expect, cycle 0 | 수신 0~5 | §1 L16(HC-045, HC-152) + HC-205 |
| 관측 창 미확정, 미배치 Expect | 수신·상태는 미확정. 저장 결과는 그대로 | 지시서 기준 1 |
| 판정 시점 | 늘 "정할 수 없음". 증거와 다른 사실 | §4 L58, HC-063, Q-52 |
| Expect가 아닌 행에 증거 종류 | "검사할 수 없음(불일치)", 버리지 않음 | 결정 3 |
| Wait의 `waitTime=100` / 빈 값 / `0` / `00` / `""` | 해당 안 함 / 해당 / 해당 / 해당 / 해당 | §3 L48, HC-189, 결정 2 |
| `-1`, `1.5`, `WaitTime=0`, 중복, 범위 초과 | 검사할 수 없음 | 결정 2, Q-43 |
| waitTime 키가 없는 행 | 이 검사의 대상이 아님(분류와 관계없음) | §3 L48의 "명시한", 기준 7 셋째 줄 |
| `Fake `(둘레 공백) | `CommandMissing`이 아니라 둘레 공백 이유, HC-191 | 기준 12 |

### 소스 읽기

- **`evidence.rs`(증거).**
  - 행마다 명령 지식의 증거 종류를 T018의 이름 판독(`supplied_command`)으로 찾는다.
  - 분류가 Expect인 행만 표현을 만든다.
    - 수신: `ReceptionWindow { slot, start: 0, end: 관측 duration }`
    - 상태: `NearObservationEnd { observation_end }`. 숫자는 창의 경계이고 폭은 없다.
    - 저장: `StoredResult { producer: Unspecified }`. 관측 창을 보지 않는다.
    - `Other(raw)`: `OtherEvidenceKind(raw)`
  - 수신과 상태는 슬롯이 없으면 `EvidenceRowUnplaced`, 관측이 미확정이면 `SlotObservationIncomplete`다.
  - 판정 시점은 `Fact<()>`이고 늘 `JudgmentTimeUnspecified`다. 숫자를 담을 수 없는 타입이라 증거 시각으로 바꿀 수 없다.
  - 알려진 Action·Wait에 종류가 공급되면 `CannotCheck(ClassificationEvidenceMismatch)`, 분류 미확정이면 `CannotCheck(분류 이유)`다.
  - 이름, 접두사, Params, lifecycle, KB에서 종류를 끌어내는 코드가 없다.
- **`checks.rs`(Studio 검사).** 모든 항목의 출처는 `CheckSource::Studio`다.
  - **waitTime**:
    - Wait 행에서 키가 없으면 대상이 아니다.
    - 직접 대기가 확정이면 해당하지 않음이다.
    - `EmptyWaitTime`·`NonPositiveWaitTime`이면 해당함이다.
    - 그 밖의 미확정은 원래 이유를 가진 "검사할 수 없음"이다.
    - 분류 미확정 행은 키와 관계없이 "검사할 수 없음"이다(F1).
  - **자원**: 상태가 확정일 때만 `StopWithoutStart` 또는 `overlaps_previous`가 해당함이다.
  - **context**: 참조가 있는 연결만 대상이고, `ReferenceWithoutDefinition`이 해당함이다.
  - **`unknown_roles`**: 항목마다 두 검사의 "검사할 수 없음"을 낸다.
  - 후보 연결의 확실성을 바꾸지 않는다(HC-069).
- **`row.rs`의 통합.**
  - 분류, 역할, 증거의 명령 조회가 하나(`supplied_command`)다. 이름은 `Row::command_name()`으로 읽는다.
  - 둘레 공백이면 `DocumentInput(SurroundingWhitespace)`와 HC-191을 남긴다. 빈 셀·`-`·의미 컬럼 없음·셀 미확정의 이유는 예전과 같다.
  - 예전 분류 코드는 유일한 일치에서 `matched.matching_evidence`를 근거에 넣었고, 합친 코드에는 그 줄이 없다.
    - `hbs_catalog`의 `CommandMatch.matching_evidence`는 `Catalog::matching_evidence()`를 그대로 넣는다(`search.rs:196`). 합친 코드는 그것을 이미 넣는다. 그래서 근거는 바뀌지 않는다.
- **`analysis.rs`.**
  - `calculate_analysis`가 한 입력 쌍으로 Plan, Relations, 증거, 검사를 한 번씩 계산하고, 입력은 `plan.inputs`에 한 번 둔다.
  - `check_summary`와 `has_unchecked`가 "검사할 수 없음"을 함께 센다.
- **접점 문서**: 13·14·15절과 1·7·8절이 위 동작과 같다. 다만 14절의 분류 미확정 문장은 F1이다. "호출자가 가정하면 안 되는 것"에 지시서의 네 예가 모두 있다.

### 탐침(review worktree의 임시 integration test. 돌린 뒤 지움)

| 입력 | 결과 | 기대와 |
|---|---|---|
| 모르는 명령 행 하나, waitTime 키 없음 | ExplicitWaitTime 항목 하나가 `Undetermined(CommandMissing)`. 요약 `cannot_check: 1` | **다름 → F1** |
| 모르는 명령, `waitTime=0` | `Undetermined(CommandMissing)` | 같음(Wait인지 모름) |
| Wait(분류 미검증 HC-154), `waitTime=0` | `Applies`. 근거에 HC-056·HC-189와 공급 근거 3개 | 같음 |
| `WaitTime=0` / `waitTime=0;waitTime=5` / `"waitTime="""""` / 범위 초과 | `ParamKeyCase` / `AmbiguousWaitTime` / `Applies` / `WaitTimeOverflow` | 같음 |
| Expect만 있는 슬롯(700, 200), 수신 | 두 행 모두 0~700 | 같음 |
| Action 0 + Expect 900, 수신 | 0~5 | 같음 |
| 관측 미확정(WindowTime `abc`): 수신 / 저장 | `SlotObservationIncomplete` / `StoredResult` | 같음 |
| TC 미배치 Expect: 수신 / 저장 | `EvidenceRowUnplaced` / `StoredResult` | 같음 |

### 변이(한 번에 하나, `cargo test -p hbs_plan --no-fail-fast`)

| 변이 | 결과 |
|---|---|
| E1 수신 구간의 끝을 Expect 자신의 1000으로 | 걸림(3개) |
| E2 저장 결과도 관측 미확정이면 미확정으로 | 걸림(`uncertain_observation_and_placement_block_only_dependent_shapes`) |
| E3 판정 시점을 확정으로 | 걸림(7개) |
| E4 Action·Wait에 공급된 증거 종류를 버림 | 걸림(`supplied_other_raw_text_and_non_expect_mismatch_are_not_discarded`) |
| E5 `Other`를 알려진 갈래로 바꿈 | 걸림(같은 시험) |
| C1 0을 해당함에서 뺌 | 걸림(`explicit_wait_conditions_…`) |
| C2 키 없는 Wait도 대상에 넣음 | 걸림(같은 시험) |
| C3 "검사할 수 없음"을 "해당하지 않음"으로 바꿈 | 걸림(4개) |
| C4 재시작(겹침)을 해당함에서 뺌 | 걸림(`supplied_graph_conditions_…`) |
| C5 정의만 있는 연결도 참조 검사 대상으로 | 걸림(3개) |
| C6 `unknown_roles`의 검사 불가 항목을 뺌 | 걸림(`unknown_roles_block_graph_claims_…`) |
| C7 분류 미확정 행의 waitTime 항목을 뺌 | 걸림(같은 시험) |
| R1 둘레 공백을 예전처럼 `CommandMissing`으로 | 걸림(2개, 지정된 `contract.rs` 단정 포함) |
| R2 HC-191 근거를 뺌 | 걸림(`classification_and_roles_use_the_document_name_reader_without_trimming`) |
| F1 T015 r2의 first_of_many_stops | 걸림(`earlier_start_does_not_choose_first_of_multiple_unordered_stops`) |

16개 모두 걸렸다. 변이마다 원래 바이트로 되돌렸고 worktree는 깨끗하다.

## 수용 기준 대조

1. 확인됨. 넷 가운데 하나로 나온다. 근거 행, 규칙, 공급 종류와 근거, 가정이 있다. 미확정 이유가 구분된다.
2. 확인됨. E3이 걸렸다.
3. 확인됨. 기준 테스트 넷이 문서의 숫자로 고정돼 있다. E1이 걸렸다.
4. 확인됨. E4·E5가 걸렸다.
5. 확인됨. 수신과 상태의 근거에 HC-205·HC-206이 있다. 문서 8절에도 있다.
6. 부분 확인. 세 결과와 출처, 문서 전체의 "검사할 수 없음" 집계가 있다. 다만 waitTime에서 판단할 수 있는 행까지 "검사할 수 없음"으로 센다(F1).
7. 부분 확인. Wait 행의 규칙은 결정 2와 같다(C1·C2 걸림). 분류 미확정 행은 F1이다.
8. 확인됨. 상태가 확정일 때만 판정하고 미확정 이유를 잇는다. C3·C4·C6이 걸렸다.
9. 확인됨. 출처는 `Studio` 하나다. hilbench 검사의 이름이나 갈래가 없다.
10. 확인됨. 문서 02 §3의 `waitTime=100`이 해당하지 않음이다. 빈 값·0은 해당, `-1`·`1.5`는 검사 불가다. 역할이 모두 공급된 경우의 셋이 해당이고, 역할 미제공 행 하나로 셋 모두 검사 불가다.
11. 확인됨. F1 변이가 걸렸다.
12. 확인됨. R1·R2가 걸렸다. 인용·비인용, 앞뒤 ASCII 공백, 탭, U+00A0, U+3000을 시험한다.
13. 확인됨. 기존 기대값의 변경은 `tests/contract.rs`의 ` FakeAlias` 단정 한 줄뿐이다(diff로 확인). 이 한 곳은 기준 13이 미리 허용한 예외다. 다른 이유의 보존 시험이 따로 있다.
14. 확인됨. 고정 seed 384개의 작은 임의 입력과, 숫자 조합 96개의 독립 oracle이 있다.
15. 확인됨. F1의 문장만 빼면 동작과 같다.
16. 확인됨. 매니페스트는 그대로다. gate R1 PASS.
17. 확인됨. release, 1만 행, 중앙값 89.8ms. 측정 범위가 `calculate_analysis` 전체(Plan과 Relations 포함)라는 것이 보고서와 문서에 있다. 증거와 검사만의 시간은 따로 재지 않았다. 통과 기준은 아니다.

## 결함

F1 [경미] 위치: 아래 두 곳이다. 어긴 요구는 수용 기준 6·7과 지시서 "그 밖의 제약"이다. 그 제약의 문장은 "'없음'과 '판단할 수 없음'을 섞지 않는다. 검사할 수 있는 입력에서 해당하는 것이 없을 때만 '해당하지 않음'이다. 근거 사실이 미확정이면 '검사할 수 없음(이유)'이다"이다.
- `crates/hbs_plan/src/checks.rs:55-61`: 분류 미확정 행이면 waitTime 키가 있든 없든 ExplicitWaitTime 항목을 "검사할 수 없음"으로 낸다.
- `docs/interfaces/hbs_plan.md` 14절(387행 부근): "분류를 모르는 행은 Wait 여부도 검사할 수 없어 분류 사유를 가진 검사 불가 항목을 낸다"

실패 방식:
- 문서 03 §3 L48("명시한 waitTime이 빈 값/비수치/0 이하면 build 오류")은 명시한 값만 말한다. 접점 문서도 바로 앞 문장에서 "waitTime 키가 없는 Wait는 대상 목록에 넣지 않는다"고 한다.
- 그러면 waitTime 키가 없는 행은 Wait이든 아니든 이 조건에 해당할 수 없다. 분류를 몰라도 판단할 수 있다.
- 그런데 지금은 그런 행마다 "검사할 수 없음(분류 이유)"이 하나씩 생긴다.
  - 재현(탐침): 문서 `1,1,FakeUnknown,,0,x` + `1,1,FakeAction,,0,y`, 명령 지식 `fixtures/relations.rs::snapshot()`
  - 결과: `check_summary(ExplicitWaitTime)`가 `{applies: 0, does_not_apply: 0, cannot_check: 1}`이다. 그 항목의 이유는 `CommandMissing`이다.
  - 그 문서에는 waitTime이 하나도 없다.
- 화면의 waitTime 검사 줄은 "검사할 수 없음 N"을 보이게 된다. 그 수는 모르는 명령 행의 수와 같다. 사용자는 waitTime이 없는 문서에서도 waitTime을 검사하지 못했다고 읽게 된다.
- 반대로 "해당함"을 숨기지는 않으므로 경미로 둔다. 키가 있는 분류 미확정 행(`FakeUnknown,waitTime=0`)의 "검사할 수 없음"은 맞다.

기대: waitTime 검사의 "검사할 수 없음"이 명시한 waitTime 키가 있는데 판단할 수 없는 행에만 생긴다. 접점 문서의 문장도 같은 범위를 말한다.

## 이전 결함의 상태

1회차.
- T015 r2 리뷰의 F1(넘어온 것 1): **해결.** 변이 first_of_many_stops가 이제 걸린다.
- T018에서 넘어온 둘레 공백의 이유(넘어온 것 2): **해결.**

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- **실제 hilbench가 내는 것**: 증거 종류, 역할, 분류의 실제 공급, 그리고 실제 build·lint 출력(Q-17, Q-27). 이 PC에 없고 범위 밖이다. HC-190·HC-205·HC-206은 연동 미검증이다.
- **실제 프레임과 실측**: 범위 밖이다. 계획값만 확인했다.
- **조건 대기**: 결정 1로 범위 밖이다.
- **증거와 검사만의 계산 시간**: 재지 않았다. 보고서의 수치는 전체 분석의 시간이다.
- **판단을 매니저에게 넘기는 관찰(결함으로 세지 않음)**:
  - `check_summary`와 `has_unchecked`는 세 Studio 검사만 센다. 증거의 `CannotCheck`(분류 불일치·분류 미확정)는 세지 않는다. 접점 문서가 "UI는 증거의 CannotCheck도 해당 행에 표시해야 한다"고 적었다. 문제 목록 화면의 지시서에 옮길 요구다.
  - 분류 미확정 행은 증거 쪽에서도 늘 `CannotCheck`다. 그 행이 Expect일 수 있으므로 맞는 판단이다. 하지만 모르는 명령이 많은 문서에서는 행마다 항목이 생긴다. 화면이 이것을 행 단위로 묶어 보일지는 화면 쪽 일이다.
  - `relation_order.rs`의 기존 시험 주석에 "文書 02 §3"(한자)이 있다. T017이 바꾼 줄이 아니다.

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T017-plan-evidence\brief.md -ChangeBase 27068b11b83f2e147654e1816712d76097314a93`이고, 시간은 04:33:27~04:34:45다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T017-plan-evidence\brief.md; change-base=27068b11b83f2e147654e1816712d76097314a93
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.91s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.30s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.42s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.93s
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.48s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.55s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
[gate] START dependencies
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 16 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

(시험이 0개인 크레이트의 줄과 명령 줄은 뺐다.)
