# T034 r1 리뷰
- task: T034-catalog-wait | round: 1 | reviewed_commit: 32a89d707fc57ed9a7c830f6bfd62c8f8f3e640d
- main_at_review: c6626237fe69034ef0be94d1be99ceb3410e123a | merge_tree: a5cc8a0a9350eb15e14774c54c651a3e1c08fd56
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- review worktree가 깨끗한 것을 확인했다.
- 시험 병합은 main c662623(기준과 같다)에서 했다. 충돌은 없다.
- main 사본의 gate를 `-Tree D:\hbstudio-wt\review -ChangeBase c662623…`로 돌렸다. PASS, `GATE_EXIT=0`이다(06:24:14~06:26:50). 출력은 맨 아래에 있다.
  - 바뀐 경로는 5개이고 모두 `crates/hbs_catalog/**`와 `docs/interfaces/hbs_catalog.md` 안이다.
  - 시험 323개가 통과했다. 새 `tests/waits.rs`는 6개다.
- `crates/hbs_catalog/Cargo.toml`과 `Cargo.lock`은 바뀌지 않았다. 일반 의존은 여전히 0개다.
- 남은 프로세스는 0개였다.

### 구현을 읽기 전에 정한 기대(TS-5)

근거는 지시서의 결정 2~4, 문서 03 §3 L42~L51, HC-059·HC-213·HC-214다.
- 공급하지 않으면 "제공 안 됨"이다. 이름(`Wait`, `WaitTime`, `WaitFor…`), 분류, lifecycle, effect, 허용 키, KB 본문 어느 것으로도 채우지 않는다.
- 분류와 대기 성격은 서로를 고치지 않는다.
- 키 이름은 글자 그대로이고, 허용 키와 대조하지 않는다.
- 접점 5의 기존 소비자는 그대로 컴파일되고 통과한다.
- HC-214(값의 해석)는 이 통로가 하지 않는다.

### 소스 읽기

- `model.rs`
  - 새 공개 열거형 `WaitBehavior { Direct, Conditional { timeout_param: String }, Other(String) }`
  - `Command`에 공개 필드 `wait_behavior: Knowledge<WaitBehavior>`. `Command::new`가 `Knowledge::NotProvided`로 둔다.
  - 그 밖의 논리는 없다. 검색과 정확 조회는 `Command`를 그대로 돌려주므로 바뀌지 않았다.
- 제품 소스의 문자열 검색: `wait`·`timeout`이 든 문자열 리터럴은 주석 한 줄뿐이다. 명령 이름이 내장되지 않았다.
- 접점 5의 소비자
  - 저장소 전체에서 `hbs_catalog::Command`를 struct 리터럴로 만드는 곳은 없다(검색. `Command {` 꼴은 모두 `hbs_debug`의 `Location::Command`다).
  - `hbs_hilbench`의 공급 코드는 `Command::new` 뒤 기존 항목만 넣는다. 그래서 이 항목은 늘 `NotProvided`다(코드 읽기, 보고서와 같음).
  - `wait_behavior`를 쓰는 곳은 hbs_catalog 밖에 아직 없다.
- fixture `crates/hbs_catalog/fixtures/waits.rs`
  - `#![cfg(test)]`이고, `tests/waits.rs`가 `#[path]`로만 포함한다. 제품 모듈은 참조하지 않는다(검색).
  - 가짜 명령은 다섯이다.
    - `FakeDirectT034`: 분류 Wait, Direct
    - `FakeMissingT034`: 미제공
    - `FakeConditionalT034`: 분류 미제공, 키 `" 최대Timeout🧪 "`, HC-213·057·058 근거
    - `FakeOtherT034`: 원문 `"  가짜 대기🚀\r\n"`
    - `FakeConflictT034`: 분류 Wait, 허용 키 빈 목록, 키 `"FakeLimit"`

### 변이

| 변이 | 결과 |
|---|---|
| `Command::new`가 `wait_behavior`를 `Known(Direct)`로 둠 | 걸림(3개: `existing_fixtures_leave_wait_behavior_not_provided`, `suggestive_names_and_metadata_never_supply_wait_behavior`, `shared_wait_fixture_covers_states_variants_and_conflicting_inputs`) |

이 작업의 제품 논리는 이 기본값 하나뿐이다. 나머지는 값을 그대로 옮기는 데이터 필드다.

## 수용 기준 대조

| # | 판정 | 근거 |
|---|---|---|
| 1 | 충족 | 미공급은 `NotProvided`다. 기존 fixture와 시험의 기대값은 바뀌지 않았다. hbs_hilbench의 공급 경로는 `Command::new`의 기본값을 쓴다(코드 읽기. 변이가 hbs_catalog 시험에서 걸린다) |
| 2 | 충족 | 세 갈래 × 확인됨·단일·복수(순서·중복) 미검증이 이름·alias 조회와 검색에서 같다 |
| 3 | 충족 | 빈 문자열, 대소문자, 공백, 한글, BMP 밖, 개행·제어·결합 문자의 키와 모르는 원문을 바이트로 비교한다. 허용 키의 네 상태에서도 보존한다 |
| 4 | 충족 | `WaitForCanSleep`·`Wait`·`WaitTime`·`WaitForFake`와 허용 키 `timeout`, lifecycle·effect·분류·KB 본문을 넣어도 미제공이다 |
| 5 | 충족 | 2.3절에 갈래별 뜻과 근거, 분류와의 독립, 원문 보존이 있다. 4·5절에 다음이 있다. HC-213·HC-214의 나눔, "NotProvided는 대기하지 않는다는 뜻이 아니다", "키가 있다고 행에 값이 있지 않다", 실제 연결에서는 늘 미제공 |
| 6 | 충족 | 의존 변경 없음. gate PASS |

## 매니저가 물은 것

1. **추론 금지.**
   - 제품 코드에 이름 문자열이 없고, 기본은 `NotProvided`다.
   - 시험이 뜻을 암시하는 이름·허용 키·lifecycle·effect·분류·KB 본문을 넣고 미제공을 확인한다.
   - 실제 공급 경로(`hbs_hilbench` 조회)는 이 항목을 만지지 않으므로 늘 미제공이다(코드 읽기).
2. **서로 고치지 않음.** `supplied_wait_behavior_and_classification_never_repair_each_other`가 분류 다섯 가지(미제공, Action, Expect, Wait, Other)와 대기 갈래의 조합을 보존함을 확인한다. 코드에는 둘을 잇는 곳이 없다.
3. **키의 원문.** 문자열을 그대로 옮기는 필드다. 허용 키와 대조하는 API도 코드도 없다(수용 기준 3의 시험).
4. **기존 소비자.**
   - 더한 표면은 공개 필드 하나와 열거형 하나다. struct 리터럴로 `Command`를 만드는 소비자가 없어서 깨지는 곳이 없다. 병합 트리의 gate에서 hbs_plan, hbs_hilbench, hbs_debug, 대역이 모두 통과했다.
   - 접점 문서는 HC-213(공급 가정, 4·5절의 표)과 HC-214(값의 해석, "T035에서 다룬다")를 나눠 적었다.
5. **fixture.** 제품에 들어가지 않는다. 다만 T035에는 부족한 점이 있다(관찰 1).

## 결함

없음.

## 관찰(결함 아님)

1. **T035가 쓰기에 부족한 점.** fixture의 조건 대기 둘은 모두 T035의 기본 경우(최대 대기를 계산하는 경우)에 바로 쓰기 어렵다.
   - `FakeConditionalT034`의 키 `" 최대Timeout🧪 "`는 둘레에 공백이 있다. CSV 행의 Params에 이 키를 쓰면 `hbs_doc`의 `Params::lookup`이 `Unresolved(SurroundingWhitespace)`를 낸다(T031 r1 리뷰의 탐침). 그래서 이 명령의 행에서는 값을 읽을 수 없다.
   - 평범한 키(`FakeLimit`)를 가진 조건 대기는 분류 Wait인 `FakeConflictT034`뿐이다. 이것은 어긋남의 경우다.
   - 그래서 "분류와 어긋나지 않고 키를 읽을 수 있는 조건 대기"는 T035가 따로 만들어야 한다. T035 지시서에 적을 사실이다.
   - 또 실제 연결에서는 분류도 늘 미제공이다(T022 결정 4). 분류 미제공과 조건 대기의 조합을 T035가 어떻게 다룰지는 T035의 결정이다. fixture의 `FakeConditionalT034`가 그 조합이다.
2. **hbs_hilbench 쪽의 시험.** hbs_hilbench에는 스냅샷의 `wait_behavior`가 `NotProvided`임을 단정하는 시험이 없다.
   - 지금은 `Command::new`의 기본값으로 보장되고, 그 기본값의 변이는 hbs_catalog 시험이 잡는다.
   - 나중에 hbs_hilbench가 이 항목을 채우게 되면 그 작업에서 시험이 필요하다. 이 작업의 수정 가능 경로는 hbs_catalog뿐이었다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- **실제 hilbench가 대기 성격을 주는지와 그 모양**(HC-213, Q-54): 문서에 없고 이 PC에 설치본이 없다.
- **T035에서의 쓰임**: 아직 없다.

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review -Brief D:\hbstudio-wt\coord\tasks\T034-catalog-wait\brief.md -ChangeBase c6626237fe69034ef0be94d1be99ceb3410e123a`이고, 시간은 06:24:14~06:26:50이다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T034-catalog-wait\brief.md; change-base=c6626237fe69034ef0be94d1be99ceb3410e123a
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.11s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.44s
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 50.53s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 19.11s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.94s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.05s
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.40s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
[gate] START dependencies
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 5 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```

(시험이 0개인 크레이트의 줄, 명령 줄, 시험 하나하나의 줄은 뺐다.)
