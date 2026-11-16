# T044 r1 리뷰
- task: T044-plan-basis-test | round: 1 | reviewed_commit: 9440376284208acbb8aec28d0cbe9272c2de715b
- main_at_review: 5c9ebb96fda91ff4bc87a8b432eee857711272da | merge_tree: 52a6d99254154316206d8558023b4261d7504c2b
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

T035 리뷰(`tasks\T035-plan-conditional-wait\review-r1.md`)의 F1(변이 W13)과 관찰 1을 고치는 시험 보강이다.

## 수행한 검증

### 시험 병합과 gate

- review worktree가 깨끗한 것을 확인했다.
- **시험 병합**: 매니저가 정한 main 5c9ebb9에서 `switch --detach 5c9ebb9`, `merge --no-ff --no-edit 9440376`. 충돌은 없다.
- 커밋은 기준 af776ea 위의 하나다. 바뀐 경로는 둘이다: `crates/hbs_plan/tests/conditional_wait.rs`(+27 −30), 새 파일 `crates/hbs_plan/tests/observation_basis.rs`(166줄). 제품 소스, fixture, 매니페스트, lock은 바뀌지 않았다.
- **gate**: main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase 5c9ebb9…`로 돌렸다. PASS, `GATE_EXIT=0`이다(08:51:37~08:53:19). 바뀐 경로 2개가 허용됐고, 시험은 434개가 통과했다. 출력은 맨 아래에 있다.
- **실행 맥락**: PowerShell 도구에서 직접 돌렸다. SeBackupPrivilege와 SeRestorePrivilege는 Disabled다. 파일 IO 코드의 변경이 아니어서(순수 계층의 시험) 둘째 맥락은 돌리지 않았다.
- 남은 것: 프로세스와 폴더 없음.

### 구현을 읽기 전에 정한 기대(TS-5)

근거는 `docs\interfaces\hbs_plan.md` 3~6.1절과 8절, 가정 대장이다.
- **슬롯 관측의 근거**는 그 계산이 쓴 것만이다.
  - 3절: 목록마다 "처음 쓰인 순서이며 같은 항목의 중복을 제거한다".
  - 8절: hbs_doc의 판독 가정(HC-146·147·149·150·187)은 그 판독을 쓰면 남는다.
  - 4절: Action 순서에 Wait가 들면 HC-153.
  - 5절: Action 최댓값의 HC-151.
  - 6절: 명시 waitTime의 HC-189와 단일 Wait cycle의 `SingleWaitCycle`·HC-153.
  - `catalog_evidence`는 조회의 HC-188과 공급값의 근거다.
- 대기 성격이 공급되지 않으면 관측 계산은 그대로다(5절: "대기 성격 미제공 자체는 기존 관측 계산을 바꾸지 않는다"). 그래서 HC-213, HC-057·058·214, `CatalogWaitBehavior`·`ConditionalWaitCycle`·`WaitClassificationCompatibility`·`ConditionalWaitMaximum`은 관측 근거에 없어야 한다.
- **상한의 미확정 이유**: 6.1절의 표는 경우마다 이유 하나를 적는다. 슬롯 관측은 이유가 여럿일 수 있다(5절, 6.1의 조합표: "기존 분류 미확정과 `ConditionalWaitCycleUnspecified`").

### diff 읽기

- **`observation_basis.rs`(새 파일)**
  - 명령 지식은 가짜 이름 넷이다(Wait, Action, Expect, 분류 미제공). 이름 근거는 HC-159, 분류 근거는 HC-154이고, 대기 성격은 모두 `NotProvided`다.
  - 시험 셋: 직접 Wait 하나(`waitTime=50`, WindowTime 100 → 관측 100ms), Action 100·300 + Expect 1000(→ 300ms), 분류 미제공 하나(→ `ClassificationNotProvided` 하나로 미확정).
  - 각각 `rules`, `assumptions`, `catalog_evidence` 세 목록을 "길이가 같고, 기대 항목이 정확히 한 번씩"으로 비교한다. 더해진 항목, 빠진 항목, 중복이 모두 실패한다. 순서는 보지 않는다.
  - 먼저 모든 행의 `wait_behavior`가 `WaitBehaviorNotProvided` 하나뿐임을 단정한다(입력 확인).
- **`conditional_wait.rs`**
  - 지운 30줄은 모두 상한(`conditional_wait_maximum`)에 대한 `assert_reason`(이유가 "들어 있는지") 10곳이다.
  - 그 자리가 `assert_maximum_reason`이 됐다. 이 함수는 `Outcome::Undetermined(vec![Issue { row: Some(row.id), reason }])`와 같은지, 즉 이유 하나뿐이고 행까지 맞는지를 본다.
  - 슬롯 관측과 `wait_behavior`의 `assert_reason`은 그대로다. 다른 줄은 바뀌지 않았다.

### 기대 근거를 문서에서 따로 센 결과(물은 2)

| 기대 항목 | 문서의 근거 |
|---|---|
| HC-146·HC-147(CSV·헤더), HC-149(번호), HC-187(WindowTime), HC-150(Params) | 8절 "hbs_doc의 CSV·헤더·dash·번호·Params·시간 Reading을 그대로 사용한다"와 그 행의 HC 목록. HC-148(dash)과 HC-020(빈 WindowTime)은 입력에 없어서 기대에 없다(맞다) |
| HC-153, `SingleWaitCycle` | 4절 "Action 순서에는 Wait도 들어가며 이 경우 HC-153을 남긴다", 6절 "`SingleWaitCycle` 규칙과 HC-153도 근거에 남는다" |
| HC-189 | 6절 명시값의 표 |
| HC-151, `ActionMaximum` | 5절의 표와 "HC-151은 유효 Action 시간을 CSV WindowTime으로 읽는 가정" |
| `catalog_evidence`의 HC-188, HC-159, HC-154 | 8절 HC-188(조회 정책의 근거 전달), 3절(공급 근거를 보존). HC-159·HC-154는 시험이 넣은 입력이다. 분류 미제공 행에 HC-154가 없는 것도 입력에서 나온다 |
| HC-213과 조건 대기의 규칙·가정이 없음 | 5절 "대기 성격 미제공 자체는 기존 관측 계산을 바꾸지 않는다" |
| `FileRowOrder`, `CatalogClassification`, `WindowTimeInput`, `ExplicitDirectWait` | **문서에 이 이름이 없다**(F1). 단계 자체(4절 슬롯 묶기, 3절 분류 조회, 5절 WindowTime 입력의 표, 6절 명시 waitTime)는 문서에 있다. 그 단계에 붙는 `Rule` 갈래의 이름은 공개 열거형(`src/model.rs`)에서 왔다 |
| 문서 명시 행(HC-040·041·043·047·051~056)이 `assumptions`에 없음 | 문서가 정하지 않는다(F1). 3절은 `assumptions`가 "HC-020처럼 문서 명시 해석도 포함한다"고 한다. 지금 구현은 이 행들을 `Rule::reference()`의 문자열에만 둔다. 기대는 그 관례를 따른다 |

결론: 기대 항목마다 문서에 그 단계의 근거가 있다. 시험이 지키려는 핵심(공급이 없으면 HC-213과 조건 대기의 근거가 없음)은 문서에서 바로 나온다. 다만 위 두 줄은 문서만으로 정할 수 없고, 지금의 공개 열거형과 관례를 따른다. 보고서는 "문서로 정할 수 없는 항목"을 순서 하나로만 적었다(F1).

### 변이(한 번에 하나. `cargo test -p hbs_plan --no-fail-fast`. PowerShell 도구에서 띄운 맥락)

모두 `src/window.rs`의 행 순회에서 불일치 확인 바로 앞에 한 줄을 넣거나(W13, V1~V4), `src/row.rs`의 상한 계산 뒤에 이유 하나를 더했다(V5).

| 변이 | T044의 트리(시험 병합) | T044 없는 main 5c9ebb9 |
|---|---|---|
| W13 모든 행의 대기 성격 근거를 슬롯 관측에 합침 | 걸림(새 시험 셋) | (T035 리뷰에서 살아남음) |
| V1 모든 슬롯에 HC-213만 더함 | 걸림(새 시험 셋) | **살아남음** |
| V2 모든 슬롯에 `Rule::ConditionalWaitCycle`만 더함 | 걸림(새 시험 셋) | 돌리지 않음 |
| V3 모든 행의 상한 근거(`conditional_wait_maximum.basis`)를 합침 | 걸림(새 시험 셋) | 돌리지 않음 |
| V4 모든 슬롯에 HC-058만 더함 | 걸림(새 시험 셋) | 돌리지 않음 |
| V5 상한의 이유가 `ClassificationWaitMismatch`·`OtherWaitBehavior`·`DirectWaitHasNoConditionalMaximum`·`WaitBehaviorNotProvided`이면 `ConditionalWaitCycleUnspecified`를 하나 더 붙임 | 걸림(4개: `classification_combinations_…`, `direct_behavior_does_not_fill_…`, `names_params_and_other_…`, `shared_catalog_fixture_…`) | **살아남음** |

- 매번 원래 바이트로 되돌렸고, 끝의 `git status --porcelain`은 비어 있었다.

## 수용 기준 대조

| # | 판정 | 근거 |
|---|---|---|
| 1 | 충족 | 직접 Wait, Action+Expect, 분류 미제공의 세 슬롯. 세 목록 전체를 길이와 항목별 한 번으로 비교한다 |
| 2 | 충족 | W13에서 새 시험 셋이 실패한다(내가 다시 걸었다). 일부만 섞는 꼴(V1~V4)도 잡는다. 개발자의 보고에 실패 메시지와 되돌린 뒤의 status가 있다 |
| 3 | 충족 | 상한의 미확정 확인 10곳이 "그것 하나뿐"이 됐다(V5가 T044 전에는 살아남고 뒤에는 걸린다). 값·키 실패 표의 22개 입력은 원래부터 정확 비교다. 이유가 둘 이상인 상한의 경우는 문서에 없다 |
| 4 | 충족 | 제품 소스·매니페스트·lock의 diff 없음. gate PASS |

## 매니저가 물은 것

1. **W13과 다른 꼴.** W13을 다시 걸면 새 시험 셋이 모두 실패한다. 근거의 일부만 섞이는 꼴(HC-213만, `ConditionalWaitCycle`만, HC-058만, 상한의 근거 전체)도 모두 같은 셋에 걸린다(V1~V4). T044 없는 main에서는 V1이 살아남는다.
2. **기대 근거의 원천.** 기대 항목마다 문서에 그 단계의 근거가 있고, 구현의 출력을 그대로 옮긴 흔적(행 근거를 합쳐 기대를 만드는 것 등)은 없다(위 대조표). 다만 둘은 문서만으로 정할 수 없다(F1).
   - 규칙 넷의 이름(`FileRowOrder`, `CatalogClassification`, `WindowTimeInput`, `ExplicitDirectWait`)은 문서에 없고 공개 열거형에서 왔다.
   - 문서 명시 행(HC-041 등)이 `assumptions`에 없다는 것은 지금 구현의 관례다.
   - 보고서는 이 둘을 적지 않았다.
3. **순서를 고정하지 않은 것.** 받아들일 만하다. 3절은 "처음 쓰인 순서"를 보장하지만, 그 순서를 정하는 계산의 순회는 문서에 없다. 그래서 문서에서 순서를 셀 수 없다. 시험은 3절의 다른 절반(중복 제거)을 "정확히 한 번"으로 본다. 3절과 어긋나지 않는다. 순서 보장 자체는 여전히 시험이 고정하지 않는다(관찰 1).
4. **지운 30줄.** 단정을 약하게 하지 않았다. 30줄 모두 상한에 대한 `assert_reason` 10곳이고, 각 자리가 이유 하나와 행까지 맞추는 정확 비교가 됐다. 관찰 1의 설명("들어 있는지"에서 "그것 하나뿐인지")이 맞다. V5로 확인했다: T044 전에는 살아남고 뒤에는 시험 넷이 실패한다.
5. **슬롯의 이유를 그대로 둔 것.** 맞는 판단이다. 5절과 6.1절의 조합표가 슬롯 관측에 여러 이유를 정한다(분류 미제공 + 조건 대기면 `ClassificationNotProvided`와 `ConditionalWaitCycleUnspecified`). T035 리뷰의 탐침 P5에서는 Wait + 조건 대기 슬롯에 셋(cycle 미정, 불일치, Wait 합성 미정)이 나왔다. 지시서의 수용 기준 3도 상한만 말한다.

## 결함

F1 [경미] 보고서 "설계 결정과 이유" 4, 그리고 `crates/hbs_plan/tests/observation_basis.rs`의 기대 `rules`·`assumptions`.
- 어긴 요구: 지시서 "그 밖의 제약"의 "문서로 정할 수 없는 항목이 있으면 그 항목과 이유를 보고서에 적는다", TS-5.
- 실패 방식
  - 기대 `rules`의 넷(`FileRowOrder`, `CatalogClassification`, `WindowTimeInput`, `ExplicitDirectWait`)은 `docs\interfaces\hbs_plan.md`에 이름이 없다(검색 0건). 문서는 그 단계만 적는다.
  - 기대 `assumptions`는 문서 명시 행(HC-040·041·043·047·051~056)을 넣지 않는다. 3절은 `assumptions`에 "문서 명시 해석도 포함한다"고 해서, 넣을지 말지를 정하지 않는다. 지금 구현은 그 행들을 `Rule::reference()`의 문자열에만 둔다.
  - 그래서 이 두 부분의 기대는 문서가 아니라 지금의 공개 열거형과 구현의 관례를 따른다. 보고서는 "필요한 근거 항목 자체에 문서로 정할 수 없는 항목은 없다"고 적었다.
  - 결과: 근거를 옮기는 정당한 변경(예: 문서 명시 행을 `assumptions`에도 싣는 것)이 이 시험을 깨뜨린다. 그런데 문서에는 그 기대가 없다.
  - 시험의 목적(쓰지 않은 항목이 더해지면 실패)은 달성한다. 이 결함은 시험의 동작이 아니라 보고와 기대의 원천에 관한 것이다.

## 관찰(결함 아님)

1. **근거 목록의 순서는 여전히 시험되지 않는다.** 3절의 "처음 쓰인 순서"는 문서로 순서를 셀 수 없어서 고정할 방법이 없다. 순서를 문서의 약속으로 둘지, 표시용 정보로 낮출지는 접점 문서를 고치는 쪽의 일이다.
2. **입력 확인이 시험 안에 있다.** 세 시험 모두 먼저 모든 행의 대기 성격이 `WaitBehaviorNotProvided` 하나뿐임을 단정한다. 그래서 공급값이 실수로 들어간 입력에서 시험이 엉뚱하게 통과하는 일이 없다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- **근거 목록의 순서**: 문서가 순회를 정하지 않아 기대를 만들 수 없었다(`reviewer.md` 5절).
- **실제 hilbench의 대기 성격 공급**: 늘 미제공이다(HC-213, Q-54). 이 작업은 그 경우의 근거만 고정한다.

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. PowerShell 도구에서 직접 돌렸다(SeBackupPrivilege Disabled). 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T044-plan-basis-test\brief.md -ChangeBase 5c9ebb96fda91ff4bc87a8b432eee857711272da`이고, 시간은 08:51:37~08:53:19다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T044-plan-basis-test\brief.md; change-base=5c9ebb96fda91ff4bc87a8b432eee857711272da
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.81s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.80s
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.86s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.34s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.43s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.01s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.75s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.25s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.20s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.23s
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.11s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
[gate] START dependencies
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0 END 08:53:19
```

(시험이 0개인 크레이트의 줄, 명령 줄, 시험 하나하나의 줄은 뺐다.)
