# S1-10b 보고
- rev: 14 | package: S1-10b | status: done
- branch: pkg/S1-10b | commit: 966f40a448a18efcf8644f4b5069d1bb2d49a106 | gate: PASS

## 변경 요약

바뀐 경로는 넷이다(모두 범위 안).

- `crates/hbs_sim/src/run.rs`
  - 상수 `MAX_CHANGING_ROUNDS = 1024`를 더했다. 한 순간에 규칙의 상태를 바꾸는 차례의 최대 수다. 값과 이유는 상수의 주석에 있다(아래 설계 결정 2).
  - 고르기(`Setup::settle`)를 둘로 나눴다.
    - `round`: 한 차례의 계산. 원래 코드 그대로 옮겼다.
    - `Trail::step`: 차례가 낸 목록의 판정과 기억. 기억하는 것은 지금 목록 앞의 목록들이다. 상태를 바꾼 차례마다 하나씩 쌓이므로 많아야 1024개다.
  - 1024번 바꾼 뒤의 차례가 또 상태를 바꾸면 그 차례는 받지 않고 `Unsettled { at }`이다. 되풀이 판정(첫 차례 앞의 목록 포함)과 "바뀌지 않는 차례면 끝"은 그대로다.
  - 실패한 호출은 지금처럼 `Live`의 사본에서 일어나고 버려진다. 그래서 8절의 "그대로"도 그대로다.
  - 단위 시험 하나(`run::tests`)를 더했다.
- `crates/hbs_sim/src/error.rs`: `SimError::Unsettled`의 문서 주석에 상한의 경우를 더했다. 갈래와 시그니처는 그대로다.
- `crates/hbs_sim/tests/settling/mod.rs`(새 파일): 내려 세는 계수기 세계에서 `World::new`, 동작, `advance`마다 상한의 양쪽을 시험한다.
- `crates/hbs_sim/tests/hbs_sim.rs`: `mod settling;`과 머리 주석 한 구절을 더했다.

## 수용 기준별 근거

1. **상태를 되풀이하지 않는 세계에서 상한 안에 끝나고 `Unsettled { at }`이다. 세계는 그대로다.**
   - `settling::a_start_with_one_changing_round_more_cannot_be_settled`: `World::new`가 `Err(Unsettled { at: 0 })`다.
   - `settling::a_verb_with_one_changing_round_more_changes_nothing`: `on`이 `Err(Unsettled { at: 0 })`다. 세계는 호출 앞과 `==`로 같다. `go.output`은 `off`이고 셈은 1023 그대로다.
   - `settling::an_advance_with_one_changing_round_more_changes_nothing`: `advance(1 000 000 000)`이 `Err(Unsettled { at: 300 000 000 })`다. `now()`는 0이고 세계는 `==`로 그대로다. 그 뒤 `advance(299 999 999)`는 `Ok`다.
   - 세 세계 모두 셈이 한 차례에 하나씩 줄어 목록이 되풀이되지 않는다. 상한이 없으면 1025번째 차례 뒤 셈 0에서 정착한다. 아래 변이 확인에서 그대로 관찰했다.
2. **상한 바로 안에서 정착하는 세계는 정착한 답을 준다(양쪽).** 상태를 정확히 1024번 바꾸는 세계다.
   - `settling::a_start_with_as_many_changing_rounds_as_the_bound_is_settled`: `World::new`가 `Ok`이고 셈은 0이다.
   - `settling::a_verb_with_as_many_changing_rounds_as_the_bound_is_done`: `on`이 `Done`이다. 셈이 1023에서 0으로 간다.
   - `settling::an_advance_with_as_many_changing_rounds_as_the_bound_is_taken`: `advance(3p)`가 `Ok(3p)`이고 셈은 0이다.
3. **기존 시험이 고치지 않은 채 통과한다.**
   - 기준(`49f9e9c`)과의 차이에서 `tests/`의 기존 파일은 `hbs_sim.rs`(모듈 한 줄, 주석 한 구절)뿐이다. 13절의 표 시험(`start`, `scenarios`, `timing`, `answers`, `refusals`), `hand_built`, `properties`, `premises`, `surface`는 고치지 않았다.
   - 통합 시험 98개(기존 92개와 새 6개), 단위 시험 1개, doctest 2개가 통과한다.
   - 1단계의 세계는 상한에 닿을 수 없다: 규칙 다섯 이하의 모델은 닿지 않는다(설계 결정 2). 그래서 13.5의 22~24행과 속성 시험(규칙 셋 이하)의 답은 바뀌지 않는다.
4. **기억하는 상태의 수도 같은 상한으로 묶인다.**
   - 구조: `Trail::before`에는 상태를 바꾼 차례마다 목록이 하나 들어가고, 1024개면 더 받지 않는다.
   - 시험: `run::tests::a_trail_takes_as_many_changes_as_the_bound_and_keeps_no_more_lists`가 본다. 새 목록 1024개는 차례마다 받고, 기억한 수는 n이다. 1025번째는 `Unsettled`이고 그 뒤에도 기억한 수는 1024다. 지금 목록은 마지막으로 받은 목록이고, 같은 목록은 여전히 `Settled`다.
   - 이 수는 공개 표면으로 보이지 않는다. 그래서 크레이트 안의 단위 시험으로 했다.
5. **핵심 gate PASS.** 아래 출력의 Selection 줄대로 `crate` 항목인 `hbs_engine`, `hbs_simhost`의 시험도 함께 돌았다. 커밋 뒤에 한 번 더 돌려 같은 PASS를 얻었다.

**변이 확인.** `run.rs`를 잠시 바꿔 `settling` 시험을 돌렸고, 그 뒤 원래대로 돌려놓았다.
- 상한 없음: "한 차례 더" 시험 셋이 실패한다. `Ok(Done)`과 `Ok`가 나왔다.
- 상한 1023: "상한만큼" 시험 셋이 실패한다.
- 상한 1025: "한 차례 더" 시험 셋이 실패한다.

**새 시험이 잡는 변이**(검토 9절용)
- "한 차례 더" 시험 셋: 상한이 없는 구현, 상한이 하나 큰 구현.
- 동작과 `advance`의 "한 차례 더" 시험: 실패한 호출이 반쯤 적용된 상태를 남기는 구현(`world == before`), 실패한 `advance`가 시계를 옮기는 구현.
- "상한만큼" 시험 셋: 상한이 하나 작은 구현, 바뀌지 않는 마지막 차례까지 세어 1024번 바꾼 세계를 거부하는 구현.
- 단위 시험: 거부할 때도 목록을 쌓는 구현, 상한보다 많이 기억하는 구현, 하나 어긋나게 센 상한.

## 설계 결정과 이유

1. **무엇을 세는가: 상태를 바꾸는 차례.** 평가하는 차례는 많아야 1025번이다.
   - 고르기는 아무것도 바꾸지 않는 차례가 와야 끝난다. 그래서 바꾸는 차례를 세야 "규칙이 n번 바뀐 뒤 정착"을 그대로 셀 수 있다.
   - 기억하는 목록은 바꾼 차례마다 하나다. 그래서 차례와 목록이 같은 수로 묶인다(수용 기준 4).
2. **값 1024와 근거**(상수의 주석과 같다)
   - 한 순간 안에서 상태 변수는 바뀌지 않는다. 입력은 살아 있는 규칙의 `draw`다. 그래서 차례의 흐름은 규칙 상태 목록만으로 정해진다.
   - 한 순간에 규칙 하나가 가질 수 있는 상태는 넷이다: 쉼, 그 시각 앞부터의 대기, 그 시각부터의 대기, 살아 있음.
   - 1단계 모델은 한 순간에 많아야 두 번 바꾼다. 보드 모델은 규칙이 하나라 많아야 한 번이다. 13.5의 24행은 두 번 바꾼 뒤 목록이 되풀이된다. 속성 시험의 세계는 규칙이 셋 이하다.
   - 규칙이 다섯 이하인 모델은 상한에 닿지 않는다. 서로 다른 목록이 4^5 = 1024개 이하라, 되풀이 전에 바꾸는 차례가 1023번 이하이기 때문이다. 그런 모델의 답은 S1-10과 같다.
   - 한 규칙의 바뀜이 다음 규칙을 성립시키는 사슬은 규칙마다 한 번 바꾼다. 그래서 규칙 수백 개의 사슬도 정착한다.
   - 비용: 상한에서 차례는 1025번이고, 기억하는 목록은 1024개다. 목록 하나는 규칙마다 상태 하나다.
3. **상한과 되풀이가 겹치면 답이 같다**(둘 다 `Unsettled { at }`). 그래서 두 판정의 순서에 뜻이 없다.
4. **기억의 모양.** 원래 코드는 지금 목록까지 기억했다. 새 코드는 지금 목록 앞의 목록만 기억하고, 지금 목록은 `live.phases`다.
   - 같은 목록이 다시 나왔는지의 판정은 원래와 같다.
   - 바꾼 차례마다 지금 목록을 기억으로 옮긴다(`mem::replace`). 원래 있던 `next.clone()` 하나가 없어졌다.
5. **평가는 고치지 않았다.** `round`는 원래 반복의 몸을 그대로 옮긴 것이다. 정착 규칙의 뜻은 범위 밖이다.
6. **시험 세계: 열 비트 내려 세기**(`tests/settling/mod.rs` 머리 주석에 자세히 적었다)
   - 역할은 31개이고 모두 `supply_v1()`이다.
     - `b0`~`b9`: 비트.
     - `l1`~`l9`: "아래에 켜진 비트가 있다".
     - `h0`~`h8`: "위에 켜진 비트가 있다".
     - `gate1`, `gate2`: 문.
     - `go`: 방아쇠.
   - 비트마다 규칙이 셋 이하다: 싣기(문이 닫힘), 지키기, 빌리기. 셋은 함께 성립하지 않는다.
   - 내려 세는 이유
     - 셈 0에서는 셈의 규칙이 하나도 성립하지 않는다. 그래서 0 다음 차례는 붙잡는 규칙 없이 아무것도 바꾸지 않는다.
     - 시작 값 1023은 `World::new`가 싣는다.
     - 문 g개를 두면 바꾸는 차례가 정확히 g + 1023번이다. 문 하나면 1024번(정착), 둘이면 1025번(`Unsettled`)이다.
   - 첫 문의 지연을 0으로 두면 동작에서, 300 ms로 두면 `advance`의 활성화 시각에서, `go`를 처음부터 켜면 `World::new`에서 같은 수가 나온다.
   - 디버그 빌드에서 여섯 시험이 0.3초 안에 끝난다.
7. **`Trail`을 따로 둔 이유.** 차례의 판정과 기억을 규칙 평가와 떼어 두면, 기억의 크기를 크레이트 안에서 직접 시험할 수 있다.

## gate 출력

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n4 scope=D:\hbstudio-wt\coord\packages\S1-10b\scope.txt base=49f9e9cdb08e6d4da18f5336fd597aea0b1f95b8; 4 changed path(s)
[gate] policy from D:\hbstudio-wt\n4\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 4 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 167 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 624 files outside legacy/ (624 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 92 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_sim]; crate entries [hbs_engine, hbs_simhost]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 282 file(s) from 20 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

커밋 `966f40a` 뒤에 돌린 출력이다. 커밋 앞에 돌린 출력도 같은 PASS였다.

## 계약과 다른 점, 남은 것

- 공개 표면에 다른 점은 없다: 시그니처, 갈래, 파생 trait. 6.2의 1~4는 그대로이고 상한이 하나 더해졌다. 계약 문서에는 아직 상한이 없다(아래 요청 1).
- **지시의 전제가 글자 그대로는 맞지 않다.** 지시는 "같은 상태를 다시 만들지 않으므로 `advance`나 동작이 끝나지 않고 기억하는 상태 목록이 한없이 자란다"고 했다.
  - 실제로는 한 순간에 규칙 n개가 만들 수 있는 목록이 많아야 4^n개다. 그래서 S1-10의 반복도 언제나 끝났다.
  - 다만 그 수는 n에 지수다. 계수기처럼 도는 규칙이 비트 스물이면 백만 차례가 넘는다. 그래서 사실상 끝나지 않고, 기억하는 목록도 그만큼 자랐다. 상한이 필요하다는 결론은 같다.
  - "매 차례 양을 바꾸는 규칙"은 규칙 하나로는 만들 수 없다. 양은 규칙의 상태로 정해지기 때문이다. 여러 규칙이 계수기처럼 돌아야 하고, 시험의 세계가 그렇다.
- 변이 확인을 하는 동안 한 번, 이미 지어진 통합 시험 실행 파일(`target\debug\deps\hbs_sim-*.exe`)을 cargo 없이 직접 돌렸다. 빌드는 하지 않았다. 원래대로 돌려놓은 `run.rs`의 수정 시각이 옛 값이라 cargo가 다시 짓지 않은 것을 알아낸 일이다. 그 뒤 파일 시각을 새로 하고 토큰 스크립트로 다시 지어 모든 시험이 통과하는 것을 확인했다.
- `report.md` 쓰기가 막혔다. 그래서 이 보고를 마지막 메시지에 넣었다(brief의 지시대로).

## 의존성과 lock 변경

없음. `Cargo.toml`, `Cargo.lock`, `clippy.toml`을 고치지 않았다.

## 리드에게 요청

1. `docs/interfaces/hbs_sim.md`에 상한을 적어 달라. 제안하는 문장은 아래와 같다.
   - 6.2절 목록의 5: "한 시각에서 규칙의 상태를 바꾸는 차례는 많아야 1024번이다(크레이트의 상수). 1024번 바꾼 뒤의 차례가 또 상태를 바꾸면 이 시각은 고를 수 없다: `Unsettled { at: t }`. 3의 되풀이와 같은 답이다. 고르기가 기억하는 목록도 많아야 1024개다. 규칙이 다섯 이하인 모델은 이 상한에 닿지 않는다. 한 시각에 규칙 하나의 상태는 쉼, 그 시각 앞부터의 대기, 그 시각부터의 대기, 살아 있음 가운데 하나라 서로 다른 목록이 4^5 = 1024개 이하이기 때문이다."
   - 8절 표의 `Unsettled` 행: "시각 `at`에서 고를 수 없다(6.2절: 목록의 되풀이, 또는 차례의 상한)".
   - 값을 계약에 둘지는 정해 달라. 엔진의 시나리오나 호스트가 값에 기대지 않게 하려면, 10절(호출자가 가정하면 안 되는 것)에 "상한의 값"을 넣는 것도 방법이다.
2. 상한의 시험은 13절 표의 행이 아니라 `tests/settling/`이 맡는다. 표에 행으로 올릴지는 문서 꾸러미에서 정해 달라.
