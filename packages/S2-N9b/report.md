# S2-N9b 보고
- rev: 14 | package: S2-N9b | status: blocked
- branch: pkg/S2-N9b | commit: 6b75b2b3bed746bb136d6a871217e076f6c4c01e | gate: FAIL

## 변경 요약

### 본문

- 커밋: `6b75b2b3bed746bb136d6a871217e076f6c4c01e` (`S2-N9b: 물결 3b, hbs_plan 2부 (정적 검사, 사전 점검, 결합의 나머지, 골격 없앰)`). 바탕은 `1220610`.
  - 바뀐 경로는 40개이고 모두 범위 파일의 `path` 줄 안이다.
  - fixture와 기준 파일(`src/fixtures/**`, `fixtures/`)은 고치지 않았다.
  - 작업 트리는 깨끗하다.
- **막힌 까닭: gate FAIL [tests].** 계약대로 낸 진단 셋이 범위 밖의 하류 시험 10개가 박아 둔 답을 바꾼다. 그 파일은 이 꾸러미가 고칠 수 없다(요청 1, 2).
  - gate의 나머지 단계(toolchain, paths, format, layers, scans, dependencies, clippy)는 통과했다.
  - `hbs_plan`은 164 + 단위 10, `hbs_script`는 291 + 2가 모두 통과한다.
  - `hbs_engine`은 93 통과, 1 실패다. `hbs_cli`는 87 통과, 9 실패다.
  - `hbs_cli` `tests/scenarios/{real,peer}.rs`(9개): 1단계 시나리오의 stderr에 짝(`hbs_plan.md` 4.13.4절)의 경고 `needs-hold`, `energize-unset`이 선다.
    - 꾸러미 S2-C 계획 OD-20 (b)와 Step 0 2절이 이것을 예고했다: "S2-N9b cannot change `hbs_cli` tests … re-issued by a small contract-change package of the lead that is merged together with S2-N9b".
  - `hbs_engine` `tests/guard/mod.rs`의 `effect_refused_names_the_effect_class`(1개): `board_a`(허용 없음)로 짓는 `unguarded` 동작 `main.erase`가 이제 `unguarded-not-allowed`(오류, 4.13.1절)라서 계획이 돌지 않는다.

**한 일**

1. **정적 검사(4.13절).**
   - 새 모듈 둘:
     - `src/sequence.rs`: 줄의 차례로 본 상태 `LineWalk`(앞선 설정, 상태 쌍, 핸들)와 그 주인 `Owner::{File, Test, Group}`.
     - `src/message.rs`: 진단 글의 꼴.
   - 고친 모듈: `action.rs`, `observe.rs`, `bind.rs`, `head.rs`, `expand.rs`, `build.rs`, `roles.rs`, `value.rs`, `kind.rs`.
   - 실효 주기(3.5절): 창의 관측자, `watch`, `wait until`.
   - 등급과 값:
     - `needs-hold`: 창 안의 `expect`, `for` 없음, 폴링 레벨, 범위나 순서.
     - `order-on-word`: 연산자나 `in`에 서고, 그 줄은 노드가 없다.
     - `window-too-short`: 전형 지연과 실효 주기에 대어 본다. 길이는 `T - D`이고 반복 값마다 보며 창마다 하나다.
   - 차례의 검사:
     - `energize-unset`: 풀린 설정 줄도 앞선 설정으로 센다.
     - `left-held`: 테스트, 파일, 그룹의 핸들.
     - `stop-without-start`: 멈춘 핸들의 `stop`도 이것이다.
     - `start-duplicate`: 그 줄은 노드가 없다.
     - 파일 `teardown`은 테스트들 뒤에 묶는다(실행의 차례).
   - 그 밖: `unguarded-not-allowed`, `stimulus-unconfirmed`(경고), `safe-order-unknown`/`-incomplete`(데이터 `SafeOrder`).
   - `vendor-action`은 서지 않는다. 벤더 동작은 S2-N9a대로 `unresolved`다(OD-44 (c)).
2. **계약 변경 `RoleSafe::NotKnown`(결정 35절의 3).**
   - 프로필 없는 계획에서 위치를 프로필이 골라야 하고 기본값이 없는 역할(`relay`)은 계획에 남는다. 타입은 그대로이고 안전 상태는 `NotKnown`, 위치는 없다.
   - `reach()`는 `None`이고, 계획 글은 ` safe unknown`이다.
   - 그 역할의 상태 쌍은 `left-held`에서 보지 않는다.
   - 하류에서 고친 곳은 없다. `hbs_engine` `fit.rs`는 `let … else`라서 그대로 컴파일된다. G 크레이트 등 저장소 어디에도 `RoleSafe`를 다 가리는 `match`가 없다(grep).
3. **진단의 글(결정 31절의 3).**
   - `boot.messages`의 결합 일곱 줄을 종류마다 한 꼴로 짓는다: `unresolved`의 타입, `unit-missing`, `needs-window`, `unit-unknown`, `needs-hold`, `path-needs-raw`, `dut-value-missing`.
   - 말뭉치에서 글자 그대로 같다(시험이 본다).
   - `hbs_script` `kind.rs`:
     - `tab-in-line`, `orphan-indent`는 기준과 같다.
     - `window-not-attached`는 윗줄 이름 자리를 "윗줄"로 둔 글이다(요청 3).
4. **사전 점검(6.2절).**
   - 시뮬레이션 대상: 쌍둥이와 그 항목, 엔진이 스스로 부르는 멤버, 사건을 읽는 모델 조건.
   - 두 대상 모두: 이미지.
   - 벤치: 연결, 드라이버, 그룹, 팩의 상태.
   - 선택.
   - `PreflightKind::NotInThisStage`를 없앴다.
5. **골격 없앰.**
   - 크레이트에 `NotInThisStage`가 없다.
   - `tests/skeleton`은 `src/`의 파일 28개 모두를 본다. `fixtures/checks.rs`도 넣었다(결정 35절의 2).
6. **문서.**
   - `hbs_plan.md` 앞부분: 상태 줄, 2절 표면, 2.1절의 엔진 답(결정 34절: `ContextMismatch`를 `NotInThisStage`로), 3절 `RoleSafe`, 3.5절.
   - 4절: 머리, 4.4절, 4.10절의 18·24, 4.12절의 같은 철자 문단(결정 35절의 5).
   - 4.13절: 머리와 4.13.4~4.13.7절. 4.13.7절의 열하나는 15절 74~84로 옮겼다(결정 31절의 4).
   - 뒷부분: 5절 문법, 6.2절, 6.3절, 9~11절, 12.1·12.2·13.3절(4.13.6절을 가리킨다), 새 13.5절, 15절의 85~94와 52의 주, 17절.
   - `demo-pack.md` 9절과 11절의 10: `demo_fan`은 `stimulus-unconfirmed` 경고 하나를 받는다.
7. **새 시험.** `tests/scenarios/binding/checks/`(10개), `tests/preflight/`(8개).

**넘어온 것을 닫은 자리**

| 넘김 | 닫은 자리 |
|---|---|
| 결정 29절의 5, 35절의 1: 정적 검사의 진단 | `tests/checks`(사례 35개, 말뭉치), `binding::scenarios`(시나리오 10개 통째), `binding::checks` |
| 결정 35절의 1: `hbs_engine/tests/compare` | 아래 표 |
| 결정 31절의 1: 사건을 읽는 모델 조건 | `CannotSimulate`(`역할.읽기`), 사례 `a_model_condition_that_reads_an_event_cannot_simulate`. 모델 파일의 범위는 싣지 못했다(요청 4) |
| 결정 31절의 3: 글 | `the_corpus_findings_say_the_words_of_boot_messages` |
| 결정 31절의 4, 35절의 5, 34절(185행, `demo-pack.md` 9·11절) | 위 6번 |
| 결정 35절의 2 | 위 5번 |
| 결정 35절의 3: "모름" | `without_a_profile_a_role_whose_position_the_profile_chooses_is_not_known` |
| S2-C3 수정 회차(17절): `SafeOrder`, `suite` 23행, 프로필 없는 `left-held`, `role-conflict`의 `File` | 검사 사례 `safe_order_*`, `the_safe_order_of_a_run_is_said_once`, `build == plan_suite()`(통째), 위 2번, `binding::runs`(그대로 통과) |

`hbs_engine/tests/compare`에서 바꾼 사례:

| 사례 | 바꾼 것 | 근거 |
|---|---|---|
| `integers_and_truth_values_are_judged_by_their_value` | 진리값의 순서 `< true`와 범위 `in false .. true` 두 테스트를 글에서 뺐다. 답 수와 `tests_of`의 두 줄도 줄였다. 쓰이지 않게 된 `incomparable`과 `use` 둘을 뺐다 | 그 두 줄은 이제 `order-on-word` 오류라서 계획이 돌지 않는다 |
| 새 사례 `an_order_or_a_range_on_a_truth_value_is_refused_by_the_planner` | 그 두 줄의 새 답을 본다 | 두 줄 모두 `order-on-word`(`<`와 `in`)이고, 노드가 없고, 계획이 돌지 않는다 |

**계획과 달라진 곳과 이유**

1. **하류 시험 10개가 깨진다(gate FAIL).** 계약 25가 1단계 입력에 내는 진단 셋이 원인이다. 경고 둘(`needs-hold`, `energize-unset`, 짝 4.13.4절)과 오류 하나(`unguarded-not-allowed`)다. 검사를 빼면 4.13.1절과 수용 기준 1·2를 어기므로 빼지 않았다.
2. **`window-not-attached`의 글은 기준과 다르다.**
   - 기준 글은 윗줄 이름(`ign.close`)을 넣는다.
   - 그 진단은 줄을 아는 `src/parse.rs`가 짓는다. 범위가 준 `src/kind.rs`의 `diagnostic(kind, range)`는 줄을 보지 못한다(요청 3).
3. **모델 조건의 거절에는 범위가 없다.**
   - `SimModel` 조건의 범위는 그 조건 글 안의 것이다. `Refusal::source`는 계획 파일의 자리다.
   - 그래서 `source: None`, 종류 `CannotSimulate`로 두었다(요청 4).
4. **`NotSupportedYet`은 낼 곳이 없다.**
   - 계획 IR에 코드 명령 노드가 없고, 그 줄은 결합 오류라서 `into_runnable`이 막는다.
   - 사례는 "사전 점검에 닿지 않음"으로 썼다(`a_plan_with_an_unresolved_line_or_a_code_command_does_not_reach_preflight`). 갈래는 표면이라 남겼다.
5. **글의 낱말**(15절의 90, 91). `boot.messages`의 일곱 줄 밖에서는 계약이 아니다.
   - 차원 낱말은 설계 6.3절의 표에서 가져온다.
   - 단위 이름은 SI 제품 단위의 이름이다. 대소문자만 다른 제품 단위가 하나일 때만 권한다.
   - 단위 없는 수에는 그 차원의 기준 단위(계수 1)를 붙인다.
   - `needs-hold`가 권하는 머무름은 실효 주기의 두 배다(`200 ms`).
6. **사전 점검에서 정한 읽기**(15절의 86~89).
   - 경로로 쓴 이미지, 그리고 사실을 주지 않은 이미지는 `ImageUnreadable`이다. 이미지 검사는 두 대상 모두에 선다.
   - 벤치에 없는 장비는 `RoleNotWired`, 선언 없는 드라이버는 `DriverTypeMismatch`다.
   - 켜진 팩은 `Product`와 `Enabled`다.
   - 선택은 이름(제목이나 `id`)과 태그가 함께 맞는 테스트다.
   - 멤버 검사는 계획의 모든 줄을 본다.
7. **정적 검사에서 정한 읽기**(15절의 85, 92~94).
   - `watch`의 실효 주기에는 한 줄이 가장 많이 여는 관측자를 센다.
   - 테스트마다 파일 `setup`의 상태에서 시작하고, 파일 `teardown`도 그 상태에서 본다.
   - 같은 쌍을 두 번 잡으면 처음 줄이 잡은 것이다.
   - `safe-order-unknown`은 실행의 첫 파일에 한 번만 선다.
8. **S2-N9a 시험의 채움 줄.**
   - `closure`, `duts`, `expansion`, `runs`, `values`의 `main.on`/`psu.on`을 `main.off`/`psu.off`로 바꿨다. 그 줄은 이제 `energize-unset`과 `left-held`도 받는데, 그 시험들의 주제가 아니다.
   - 예외는 `two_calls_of_one_group_in_one_test_give_distinct_step_references`다. 줄을 그대로 두고 새 답(두 경고, 두 번 펼쳐도 한 번씩)을 견준다.
9. **옛 1단계 fixture 다섯은 지우지 않았다.** 이제 `build`의 답이 아니다. 하지만 엔진 시험이 입력으로 쓰고, `src/fixtures/**`는 범위 밖이다(요청 5).

## 수용 기준별 근거

1. **4.6의 3** — `tests/checks::every_case_binds_to_its_findings`.
   - 사례 35개 모두: 통과 파일은 진단이 없고 계획이 돈다.
   - 실패 파일은 `.diag`와 같다(종류, 범위, 심각도, 층, 데이터, 차례).
   - 계획이 도는지는 그 사례 종류의 심각도와 맞는다.
2. **말뭉치** — `every_corpus_file_binds_to_its_diag`, `the_corpus_findings_say_the_words_of_boot_messages`.
   - `.diag`가 같다.
   - 열 줄의 글이 `boot.messages`와 같다. `window-not-attached` 한 줄만 다르다.
3. **4.6의 7** — `tests/preflight`.
   - 이미지 갈래: 파일 없음, 읽지 못함, 사실 없음, 경로로 씀, 다이제스트 다름, 영역 밖.
   - 벤치 넷(연결, 드라이버, 그룹, 팩), 주석, `CannotSimulate` 넷이 각각 사례를 가진다.
   - 풀리지 않은 줄이나 코드 명령의 계획은 사전 점검에 닿지 않는다.
   - 모르는 것은 거절이다.
4. **4.6의 9** — `tests/skeleton::the_stage_stub_stands_in_no_source_file`, `tests/checks::not_supported_yet_is_a_code_command_s_alone`.
5. **하류**
   - `hbs_script`는 통과한다.
   - `hbs_engine`은 1개가 실패하고, `hbs_cli`는 9개가 실패한다. 둘 다 범위 밖이다.
   - gate는 `hbs_cli`에서 멈춘다. 그래서 `hbs_engine`, `hbs_plan`, `hbs_script`는 따로 돌렸다.

**변이 시험.** 새 시험마다 문서 주석의 "Catches:"에 잡는 변이를 적었다. 그 가운데 다섯은 실제로 넣어 보았고, 모두 시험이 잡았으며, 되돌렸다.

| 넣은 변이 | 잡은 시험 |
|---|---|
| 테스트마다 파일 `setup`의 상태로 돌아가지 않음 | `handles_…`, `energize_unset_…` |
| `watch`를 세지 않음 | `every_sampled_level_…` |
| `NotKnown`을 "안전 동작 없음"으로 봄 | `without_a_profile_…` |
| 멈춘 핸들의 `stop`을 받음 | `handles_…` |
| 사실 없는 이미지를 넘김 | `every_image_…` |

**고친 시험과 근거**

- `tests/scenarios`, `tests/support`: 짝 `plan_<id>_s2()`와 견준다(4.13.6절). `Scenario::built`를 더했다.
  - `a_profile_without_feeds_…`에 9행 `needs-hold`를 더했다.
  - `steps_number_…`은 `plan_pass_s2()`와 견준다.
- `tests/cases`: 사례 아홉에 `energize-unset`을 더했다. `tests/cases`는 4.10절의 24가 넘긴 시험이다.
- `tests/handover`: 13, 20, 22행에 같은 근거로 `energize-unset`을 더했다.
- `tests/properties`, `binding::properties`: 계약 25의 경고 셋과 노드가 남는 종류를 받아들인다.
- `binding::scenarios`: 통째로 견준다. 그래서 `support`의 `Bound`, `text_without_checks`, `CHECKS`를 뺐다.
- `binding::classes`: 낱말의 순서가 `order-on-word`이고, 창 안의 범위가 `needs-hold`다.
- `binding::closure`, `duts`, `expansion`, `runs`, `values`: 달라진 곳 8.
- `tests/checks`: 일부만 견주던 `STAGE_ONE`을 모든 사례의 대조로 바꿨다.
- `tests/skeleton`, `tests/selection`: 골격 시험을 빼고, `not-in-this-stage` 철자를 뺐다.

## 설계 결정과 이유

- **차례 검사는 결합하는 순간에 본다.**
  - 노드를 지울지가 줄의 차례에 달려 있어서다.
  - 파일 `teardown`을 테스트들 뒤에 묶는다. 그 결과 파일 `teardown`의 슬롯 번호만 테스트 뒤로 간다. 그런 슬롯을 가진 fixture는 없다.
  - 테스트마다 파일 `setup`의 상태를 복제해서 시작한다.
- **그룹 줄의 `left-held`는 한 번만 낸다.** 이 경고는 `keep_once` 창 밖에서 난다. 그래서 보고한 (파일, 범위)를 기억해 둔다.
- **`needs-hold`의 글은 실효 주기가 정해진 뒤 채운다.** 경고는 줄을 묶을 때 내서 진단의 차례를 지킨다. 줄의 창이 다 묶이면 `Findings::reword`로 글을 고친다.
- **lint.** `allow`나 `expect`를 더하지 않았다. `Dimension`이 `#[non_exhaustive]`라서 와일드카드 갈래는 단위 표의 이름을 쓰고, 그것도 없으면 "이 버전이 모르는 값"을 쓴다.
- **타입 이름.** gate의 scans 단계가 옛 낱말 `Sequence`를 금지해서 이름을 `LineWalk`로 했다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-N9b\scope.txt base=1220610735b6286f0bab67338a9d940ef8da14bc; 40 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 40 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 311 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 597 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1412 files outside legacy/ (1410 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 132 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_engine, hbs_plan, hbs_script]; crate entries [hbs_script, hbs_engine, hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1148 file(s) from 25 dep-info file(s); none under legacy/, every .rs file scanned; 380 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
failures:
    scenarios::peer::fail_current
    scenarios::peer::fail_teardown
    scenarios::peer::foreign_setpoint
    scenarios::peer::pass
    scenarios::peer::sim_lost
    scenarios::real::fail_current
    scenarios::real::fail_teardown
    scenarios::real::foreign_setpoint
    scenarios::real::pass

test result: FAILED. 87 passed; 9 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.99s

[gate] FAIL [tests]: cargo test failed (exit 101)
```

- 전체 기록은 `D:\hbstudio-wt\n1\target\n9b\gate2.log`에 있다.
- 실패 원인은 셋이다: "a stderr line nobody expects: …:9:7 warning[needs-hold]"(pass, fail_current, sim_lost), "…:18:7 warning[needs-hold]"(fail_teardown), "…:4:3 warning[energize-unset]"(foreign_setpoint).
- 따로 돌린 결과(기록은 `D:\hbstudio-wt\n1\target\n9b\`):

| 크레이트 | 결과 | 기록 |
|---|---|---|
| `hbs_plan` | 164 + 10 통과 | `test4.log` |
| `hbs_script` | 291 + 2 통과 | `script1.log` |
| `hbs_engine` | 93 통과, `guard::effect_refused_names_the_effect_class` 1 실패 | `engine1.log` |

## 계약과 다른 점, 남은 것

- 달라진 곳은 위 1~9이고, 근거는 `hbs_plan.md` 15절의 74~94와 13.5절에 있다.
- 남은 것은 요청 1~5다.
- 확인하지 못한 것: G 크레이트(`hbs_view_source`, `hbstudio`)는 짓지 않았다.
  - 바뀐 표면은 `RoleSafe`에 갈래 하나를 더하고 `PreflightKind`에서 갈래 하나를 뺀 것뿐이다.
  - 그 둘을 쓰는 곳은 `hbs_engine` `fit.rs`의 `let … else`와 이 크레이트의 시험뿐이다(grep).

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **`hbs_cli` 1단계 시나리오 stderr의 짝 꾸러미(OD-20 (b)).** S2-N9b와 함께 병합해야 한다.
   - 고칠 곳: `crates/hbs_cli/tests/scenarios/real.rs`의 `expected_stderr`와 `hbs_cli.md` 10절.
   - `pass`, `fail_current`, `sim_lost`: `window(10)` 앞에 `(at(9, 7, "warning[needs-hold]"), "")`를 넣는다.
   - `fail_teardown`: `window(8)`과 `window(19)` 사이에 `(at(18, 7, "warning[needs-hold]"), "")`를 넣는다.
   - `foreign_setpoint`: `(at(4, 3, "warning[energize-unset]"), "")`를 넣는다.
   - 근거: `plan_<id>_s2()`가 바로 이 진단을 가진다.
2. **`hbs_engine` `tests/guard`의 `effect_refused_names_the_effect_class`.**
   - 계획을 짓는 프로필(`built`)만 `allow_unguarded = [main.erase]`인 `board_a`로 바꾸면 된다. 엔진 쪽 프로필은 그대로 둔다.
   - 범위 밖이라 고치지 않았다.
3. **`window-not-attached`의 글.**
   - 둘 중 하나를 정해 달라. `hbs_script` `src/parse.rs`(421행 근처)의 범위를 주어 윗줄 이름을 넣게 하거나, 글의 기준을 이름 없는 꼴로 바꾼다.
   - 정할 때까지 S2-N16a의 `boot.messages` 대조가 이 한 줄에서 다르다.
4. **모델 조건 거절의 자리(결정 31절의 1).**
   - 모델 파일의 범위를 실으려면 계약 변경 둘이 필요하다: `hbs_bench::Rule` 조건의 파일 범위, 그리고 `Refusal`의 계획 밖 자리.
   - 지금 꼴(`source: None`, `CannotSimulate`, `역할.읽기`)을 받을지 정해 달라.
5. **옛 1단계 fixture 다섯과 그 `runnable_…`의 물러남(12.2절).**
   - 이제 `build`의 답이 아니다. 엔진 시험은 그것을 입력으로 쓴다.
   - 물러나게 할지, 아니면 "1단계 결합의 답"으로 남기고 적을지 정해 달라.
6. **15절 85~94의 확인.** 특히 88(선택을 합칠지 겹칠지), 89(멤버 검사의 범위), 86(두 대상 모두의 이미지), 87(벤치의 셋), 90·91(낱말).
7. **S2-N16a 지시에 넣을 것.**
   - `hbs check`의 말뭉치 글은 `Diagnostic::message` 그대로면 `boot.messages`와 같다. 위 3의 한 줄만 예외다.
   - `.plan` 대조는 이제 통째로 같다.
