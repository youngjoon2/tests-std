# S2-C3 행 i1, i2의 단위 보고 (닫는 에이전트 앞에서 멈춘 실행)

주도 세션이 워크플로 기록에서 옮겼다. 두 단위는 커밋하지 않았고 변경은 `D:\hbstudio-wt
3`의 작업 트리에 있다.

---

# 단위 i2 보고 (S2-C3 행 i2, 계약 29e)

## 만든 파일과 고친 파일 (worktree D:\hbstudio-wt\n3, 커밋하지 않음)
- D:\hbstudio-wt\n3\docs\interfaces\hbs_sim.md (17~27절만. +205/-8)
  - 17절: 상태와 근거 표에 계약 29e의 줄을 더했다.
  - 새 소절: 18.1 2단계의 인자(OD-47 (a): `dut` 사슬은 잎이 먼저이고 `PROFILE_CHAIN_MAX`개까지, `type`은 역할이 쓰는 타입마다, 팩 단위는 타입 파일 안, 타입 집합 다이제스트로 악수), 19.1 시작(`decode_dut_layer`와 `resolve_profile`, 단위 표), 20.1 구독이 있는 세션의 서빙(`device.credit`만 받는 칸이 `Normal`, V4의 기다림과 모아 둔 요청, 결정성), 21.2 묶음 B의 메서드와 스트림(구독 `u<k>`, 세계 사건을 꺼내고 B5로 버림, 항목과 메시지, `seq`, `through_ns`, 메서드 표, 넓힌 `device.open`/`invoke`/`safe`/`close`, `sim.advance`의 V3 걸음과 상한), 21.3 이 계약 행의 답.
  - 22~25절: 계약 29e의 줄을 더했다. 26.1절: S2-N15가 닫을 것과 넘김 목록. 27절: "없는 것" 표를 고치고 H20~H35와 Q1~Q4를 더했다.
- D:\hbstudio-wt\n3\crates\hbs_simhost\src\session.rs: `of_bundle_b`를 없앴다. `handle`이 `Option<&RawValue>`를 받고 `read`가 params 없음을 거절한다. 묶음 B의 답은 이제 `handle` 한 곳에만 있다. 전에는 `answer`의 거르개와, 거기에 가려 닿지 않는 `handle`의 갈래, 두 곳에 있었다. 답은 그대로다(`unsupported`, params를 읽지 않음). `open`에 21.2절과 21.3절을 가리키는 주석을 달았다.
- D:\hbstudio-wt\n3\crates\hbs_simhost\src\text.rs
  - `quantity`의 와일드카드를 없앴다. `TemperatureScales`, `ToleranceBelowZero`, `RatioOfTemperature`에 각자의 글을 주었다.
  - 낡은 주석 셋을 고쳤다: "its stage stub", `ValueFault::NotInThisStage`, `WireError::NotInThisStage`. S2-N10이 고치는 `SimError::NotInThisStage` 갈래의 줄은 건드리지 않았다.
  - 단위 시험 하나를 더했다: `each_quantity_error_contract_14_widened_adds_says_its_own_cause`.
- D:\hbstudio-wt\n3\crates\hbs_simhost\src\args.rs: 모듈 주석 석 줄(18.1절, W-2 (a)).
- D:\hbstudio-wt\n3\crates\hbs_simhost\tests\premises\mod.rs: 두 시험(`only_sim_faults_holds_error_replies_and_they_answer_the_requests_of_the_table`, `every_error_answer_has_the_kind_of_section_22_for_its_request_and_no_detail`)을 고쳤다.
  - 전에는 묶음 A를 `Method::ALL[..8]`로, 묶음 B 다섯을 따로 적은 목록으로 갈랐다. 이제 손으로 쓴 목록 하나 `BUNDLE_A`와 `of_bundle_a`로 가른다.
  - 기대하는 답은 그대로다. 근거: 결정 23절(S2-C2 행 e2의 요청 4)과 hbs_sim.md 21.3절.

## 계획과 달라진 곳과 이유
1. **`ratings_to_wire`와 `World::opened`를 코드에서 부르지 않는다.**
   - 둘 다 이 가지에서 골격이다(S2-N12, S2-N10). 부르면 1단계의 모든 `device.open`이 `rejected`가 되어 W-1이 깨진다.
   - 그래서 규칙은 21.2절에 적었고, 코드는 1단계의 `[]`와 `{}`를 그대로 둔다.
   - 이 단계의 `World::new`는 그룹이나 정격이 있는 쌍둥이를 거부한다(4.6절). 그래서 서빙하는 모든 세계에서 그 둘은 계약이 주는 답과 같은 바이트다.
   - `channels`만 다르다: 이 단계는 채널 `1` 하나, 21.2절은 채널이 없는 타입에 `[]`다(Q3).
2. **묶음 B의 서비스 본문이 없다.**
   - 기대는 것이 모두 골격이다: 묶음 B의 `Body::decode`, `data_to_wire`, 계약 24의 세계.
   - 1단계 기준이 그 답을 고정한다: `sim_faults`와 `tests/session/`의 `device.subscribe`(params 없음, 배열, `{}`)는 `unsupported`다. 그래서 W-2 (a)대로 1단계 답을 남겼다.
   - `NotInThisStage` 표지는 두지 않았다(21.3절, H31). S2-N15의 수용이 그 자리를 덮는다.
3. **인자의 사슬은 문서에만 있다(18.1, 19.1절).**
   - 1단계 시험 `start::every_usage_error_…`의 사례 "two duts"가 둘째 `dut`을 사용 오류로 고정한다.
   - 이 가지의 `decode_dut_layer`와 `resolve_profile`은 골격이다.
   - 그래서 `args.rs`는 그대로이고 S2-N15가 바꾼다. 넘김 목록은 26.1절에 있다.
4. 계획 7.1절은 행 i2의 소유를 `hbs_simhost` (src)로 적었다. 지시와 띄운 글이 `tests/premises/` 둘을 주어서 그것만 고쳤다.

## 돌린 명령과 결과 (worktree 안, `.\ops\env.ps1`과 같은 호출, Rust 1.98.1 MSVC)
- `.\tools\cargo.ps1 fmt --all '--' --check`: 차이 없음(두 번). `.\tools\cargo.ps1 fmt --all`: 바꾼 것 없음.
- `.\tools\cargo.ps1 clippy -p hbs_simhost --all-targets --all-features --locked '--' -D warnings`: 통과.
- `.\tools\cargo.ps1 test -p hbs_simhost --all-features --locked`: 단위 시험 2, 통합 시험 29가 모두 통과했다. 1단계 대화록 여섯이 바이트로 같고, `premises` 넷이 통과했다.
- 변이 시험: `quantity`에 와일드카드 `other => format!("{other:?}")`를 되돌려 넣으면 새 시험이 실패했다(debug 꼴의 글). 되돌린 뒤 다시 통과했다.
- `.\tools\cargo.ps1 test -p hbs_cli --all-features --locked`: 컴파일 실패. 남의 경로다.
  - 자리: `crates/hbs_cli/src/text.rs:243`, `non-exhaustive patterns: &EngineError::NotInThisStage`.
  - 원인: 행 i1이 진행 중에 `hbs_engine`에 갈래를 더했다.

## 확인하지 못한 것
- 시뮬레이터를 띄우는 `hbs_cli`의 프로세스 시험(위의 컴파일 실패). 이 단위는 동작을 바꾸지 않았지만 돌려 보지는 못했다.
- 핵심 gate: 행을 닫는 에이전트가 돌린다.
- 21.2절의 동작: 본문이 S2-N15라 시험할 수 없다.
- 예로 적은 2단계 std `supply@1`의 열기 답 바이트(`"ratings":{"items":[{"kind":"voltage","max":{"value":"30","unit":"V"}},…]}`): 17.3절의 꼴에서 손으로 썼고, `ratings_to_wire` 본문(S2-N12)이 없어 대 보지 못했다.

## 주도 세션에 요청할 것
1. **Q1, 시뮬레이터의 단위 표.**
   - `with_units`는 선언한 팩의 id를 받는다. 그런데 인자(OD-47 (a))에도 타입 파일에도 팩 id가 없고, 타입 id의 이름공간은 팩 id가 아니다(`acme.relay8`).
   - 길은 셋이다: (a) 인자가 타입마다 팩을 싣는다, (b) 실행의 팩 단위 선언을 입력 하나로 준다, (c) 계약 14를 넓힌다.
   - `demo_fan`(`rig_a`가 `rpm`을 쓴다)의 실제 시뮬레이터 실행이 이 답을 기다린다.
2. **Q2, 정격의 거부를 가르기.**
   - 정격의 거부는 장비의 거부로 옮겨야 한다: `outcome` `rejected`, 기록의 낱말 `device_rejected`(5.5절의 2, 12절).
   - 그런데 세계는 인자의 거부와 같은 `TwinReply::Rejected`로 답한다.
   - `hbs_sim`이 갈래를 따로 줘야 한다(계약 24, S2-N10 안이나 그 전).
3. **Q3, 채널이 없는 타입(console, can, debugger, raw, demo.fan).**
   - 열기 답은 `channels: []`다.
   - 그런데 묶음 A의 안전 계획 항목과 `device.safe` 답의 `channel`은 필수 글이다.
   - 1단계 엔진과 호스트는 역할마다 채널이 정확히 하나라고 본다(`open_failed`).
   - 단계 시나리오 `s1_boot`의 `uart`가 여기에 닿는다. 행 i1(29d), i3(50)과 같은 답이 필요하다.
4. **Q4.** 구독을 `twin.streams`나 열기 답이 알린 그룹으로도 거르는가? H35는 부록 C대로 사건 읽기만 본다.
5. **확인 요청: H20~H35.** 특히 셋이다.
   - H29: 구독이 있는 `sim.advance`의 걸음 수에 상한을 두고, 넘으면 `rejected`이며 세계는 그대로다.
   - H32: `data_to_wire` 실패는 전송 실패(코드 1)다.
   - H28: 기다리는 동안 모아 두는 요청은 16개까지다.
6. **지시에 넣을 것**
   - S2-N15: 26.1절의 넘김 목록. `tests/session/`의 `device.subscribe` 고리, `tests/start/`의 "two duts", `tests/premises/`와 `tests/transcripts/`를 `a_<id>`로.
   - 행 j3(`a_sim_faults`): 21.2절 아래에서 `device.subscribe {}`의 답은 `rejected`이고, 그 `detail` 글은 계약이 아니다. 그러니 `unsupported`의 사례에는 묶음 A와 B 밖의 메서드(예: 묶음 C의 `device.kick`)를 쓰기를 권한다.
   - 행 j2: 실제 시뮬레이터 대화록은 21.2절을 따른다. 2단계 `supply@1`의 열기 답에는 `groups`와 `ratings`가 들고, 나눈 메시지는 마지막 것만 `through_ns`를 싣는다(H27).
   - 행 i1: `hbs_engine.md`의 스트림 포트 글은 hbs_sim.md 20.1절과 21.2절("세계의 사건", "항목과 메시지", `sim.advance`의 2~5)을 가리키면 된다.
   - 행 i3: 18.1절의 인자 꼴. `type` 수의 상한과 그 오류는 `hbs.exe`의 몫이다(H20).

UNIT i2 status=done

---

# 단위 i1 보고 (행 i1: 29d 엔진 경계)

이 단위의 범위는 끝냈다. 다만 한 군데가 막혀 있다. `EngineError::NotInThisStage`를 더하자 `hbs_cli/src/text.rs`의 `engine()`이 갈래를 빠짐없이 가리는 `match`라서 컴파일되지 않는다. 그 파일은 내 경로 밖이고, 내가 그 갈래를 더하려던 편집은 권한 판단에서 거부되었다. 그래서 `hbs_cli`는 지금 컴파일되지 않는다(요청 1). `hbs_engine`의 clippy와 시험은 통과한다. 커밋하지 않았다.

## 만든 파일과 바꾼 파일 (모두 `D:\hbstudio-wt\n3` 안)

**코드 (`crates/hbs_engine/src`)**
- `D:\hbstudio-wt\n3\crates\hbs_engine\src\engine.rs`: `EngineError::NotInThisStage`를 더했다.
- `D:\hbstudio-wt\n3\crates\hbs_engine\src\port.rs`:
  - `OpenedRole`에 `ratings: Vec<Rating>`와 `groups: Vec<Name>`를 더했다.
  - 새 타입 `StreamItem`, `ItemIn`, `StreamBatch`.
  - `Input`에 `Subscribed`, `Marked`, `Stream`, `Effect`에 `Subscribe`, `Mark`, `Capture`를 더했다. 스트림 이름은 `hbs_record::StreamRef`다(계획 2절의 13).
  - `#[expect(clippy::large_enum_variant)]`를 뺐다. `Capture`도 `EventBody`를 지니게 되어 그 lint가 더 나지 않는다.
- `D:\hbstudio-wt\n3\crates\hbs_engine\src\lib.rs`: 새 타입을 내보낸다.
- `D:\hbstudio-wt\n3\crates\hbs_engine\src\fit.rs`:
  - 결정 29절의 1대로 `later`가 이제 `NotInThisStage`다. 역할을 대지 않는다.
  - 새 함수 `declarations_in_this_stage`: 프로필이 `safe_order`를 선언했거나, 실행이 부르는 멤버가 능력 그룹에 들면 `NotInThisStage`다.
  - 이 점검은 3절의 맞춤(`ContextMismatch`)보다 먼저 돈다.
- `D:\hbstudio-wt\n3\crates\hbs_engine\src\run.rs`:
  - 묶음 B의 세 입력은 `Finished` 전의 어느 때든(`Started` 전에도) `NotInThisStage`다.
  - `ratings`나 `groups`가 빈 목록이 아닌 `Started`도 `NotInThisStage`다. 4.4절의 규칙을 먼저 본다.

**시험 (`crates/hbs_engine/tests`)**
- `OpenedRole` 리터럴에 빈 `ratings`와 `groups`만 더했다. 기대는 그대로다:
  - `D:\hbstudio-wt\n3\crates\hbs_engine\tests\harness\mod.rs`
  - `D:\hbstudio-wt\n3\crates\hbs_engine\tests\inputs\mod.rs`
  - `D:\hbstudio-wt\n3\crates\hbs_engine\tests\surface\mod.rs`
- 새 모듈 `D:\hbstudio-wt\n3\crates\hbs_engine\tests\stage_two\mod.rs`. 등록은 `D:\hbstudio-wt\n3\crates\hbs_engine\tests\hbs_engine.rs`에 했다. 시험 일곱과 각 시험이 잡는 변이:
  1. 2단계 시나리오 아홉의 runnable 계획이 `NotInThisStage`다. 잡는 변이: 낮춤이 `ContextMismatch`로 답하는 것.
  2. 단계의 답이 맞춤보다 먼저다. 잡는 변이: 맞춤을 먼저 보는 것.
  3. `safe_order`. 잡는 변이: 선언된 차례를 무시하는 것.
  4. 그룹 멤버. 잡는 변이: 동작, 안전 동작, 읽기, 확인 읽기, 사전 조건 읽기 가운데 하나라도 그룹 점검 없이 통과시키는 것. 부르지 않는 멤버까지 보는 점검도 잡는다.
  5. 정격이나 그룹을 알린 `Started`. 잡는 변이: 그 둘을 무시하는 것, 거부한 `Started`가 엔진을 시작해 두는 것, 4.4절 규칙과의 차례가 바뀌는 것.
  6. 묶음 B의 입력. `pass`의 모든 걸음에 끼워 넣고 끼우지 않은 실행과 줄을 견준다. 잡는 변이: `UnexpectedInput`으로 답하는 것, 받은 입력이 상태를 바꾸는 것, `Finished` 뒤에 `AlreadyFinished`가 아닌 것.
  7. 새 타입의 필드와 파생.

**`hbs_cli`**
- `D:\hbstudio-wt\n3\crates\hbs_cli\src\session.rs`의 `OpenedRole` 리터럴에 빈 `ratings`와 `groups`를 더하고 주석을 달았다. 1단계 호스트는 열기 답의 두 멤버를 아직 읽지 않고, 1단계 시뮬레이터는 둘 다 비워 보낸다. S2-N16b가 `ratings_from_wire`와 `Endpoint::groups`로 짓는다.

**문서: `D:\hbstudio-wt\n3\docs\interfaces\hbs_engine.md`**
- 1~15절의 해당 줄을 고쳤다: 상태 줄, 2절의 표면과 표, 3절의 나중 꼴(이제 `NotInThisStage`, S1-11 F5를 닫는다), 4.4절, 8절의 7(이름 붙은 예외), 10절의 두 표, 15절의 29행.
- 새 16절(소절 22개):
  - 넓힌 표면.
  - 골격(`NotInThisStage`가 나는 자리 전부). 엔진이 계획을 1단계 모양으로 낮춘다는 것을 여기 적었다(결정 29절의 1).
  - 엔진 규칙: 구동 모델, E1~E10과 시뮬레이션 실행만의 이름 붙은 예외, L1~L5(모름 낱말), W, T, X, S(OD-66과 선택), H1~H5.
  - 안전 동작이 아닌 동작이 켠 것: 3단계 안전 관문의 항목으로 이름 붙였다(결정 25절 F2).
  - 2단계 가드: 차례와 일곱 걸음, 영역, 신원(OD-67 (a)), 값.
  - 끝 안전화: `safe_order`(OD-65 (a)), 아무것도 보내지 않는 역할(OD-64 (a)), 모름 낱말의 행.
  - 판정 줄 표의 더한 행, 쌍둥이 포트의 스트림 매핑(계획 1.4절).
  - 프로세스 없는 사례: 부록 C 3.4.4절과 계획 1.4절의 행, 더해 `rating_refused`.
  - 보장, 호출자가 가정하면 안 되는 것, 이 단계에 없는 것, 시험과 변이, 정해지지 않은 것, 하류 적응, 더 정한 것 15행.

`report.md`는 쓰지 않았다.

## 계획과 달라진 곳과 이유 (16.22절에 15행으로 적었다)

1. **`NotInThisStage`를 계획의 꼴 밖에도 둔다.**
   - 둔 자리: 선언(`safe_order`, 실행이 부르는 그룹 멤버), 정격이나 그룹을 알린 열기.
   - 이유: 1단계 엔진이 이것들을 받으면 정격, 그룹, 안전 차례 점검을 소리 없이 건너뛴다(장비 안전). 계획 W-2 (b)를 따랐다.
2. **계약 24의 꼴은 `ContextMismatch`로 남는다.**
   - 해당: `SafeDecl::ByRole`, `SafeDecl::None`, `EffectDecl::BySafeSide`.
   - 이유: 행 d2의 2부 시험 `tests/fitting/`의 `a_safe_state_or_an_effect_chosen_by_the_role_does_not_fit_yet`이 그 답을 고정했다. 수용 기준 2로 그 시험은 고칠 수 없다.
   - 결과: 기본 위치를 쓰는 그런 타입의 계획은 이 단계에 "내부 결함" 줄을 받는다.
3. **가드의 차례를 계획과 다르게 정했다.**
   - 정한 차례: 효과 등급과 대상(`allow_unguarded`, 그리고 `destructive`는 `[identify]`가 있어야 지난다), 그룹, 묶음, 실제 한계(묶음과 정격을 한 걸음으로), 영역, 사전 조건 읽기, 신원.
   - 계획은 6.1절의 넷(사전 조건 읽기 포함)을 먼저 두었다. 그러면 보내는 읽기가 그룹과 영역 점검 앞에 오고 한계를 두 번 본다.
   - 이유: 1단계 결정 15절의 15("선언만으로 거부되는 호출에는 읽기도 없다")와 1단계에서 `effect_refused`가 서던 자리를 지키려고 바꿨다.
4. **신원.**
   - 확인되면 실행 내내 확인으로 둔다. 확인 불가면 다음 `destructive` 호출이 다시 읽는다.
   - 불일치면 실행을 멈춘다. `teardown`과 남은 테스트는 돌지 않고 끝 안전화로 간다.
   - 조건은 `Engine::new`가 묶는다.
5. **끝 상태의 "모름" 행.** "쓸 수 없음" 행과 같게 지령됨(확인 불가) 또는 알 수 없음이고, 결코 실패가 아니다. 계획은 알 수 없음만 적었다.
6. **나머지.**
   - 저장하는 안전 계획의 차례가 `safe_order`를 따른다. 지연은 0이다.
   - `NoneDeclared`는 아무것도 보내지 않는 위치처럼 다룬다.
   - `intersect`의 `Err(Compare)`는 `incomparable`이다.
   - 영역은 주소 하나와 이미지 구간으로 본다. `write_reg`에는 영역 점검이 없다.

## 돌린 명령과 결과 (worktree 안, `.\ops\env.ps1`과 같은 호출)

- `.\tools\cargo.ps1 fmt --all`: OK.
  - `--all`이라 같은 worktree의 i2 파일(`hbs_simhost`)도 서식이 바뀌었을 수 있다. 서식만이다.
- `.\tools\cargo.ps1 clippy -p hbs_engine --all-targets --all-features --locked '--' -D warnings`
  - 처음: FAIL(채워지지 않은 `expect`).
  - 고친 뒤: PASS.
- `.\tools\cargo.ps1 test -p hbs_engine --all-features --locked`: 83 passed(새 시험 7 포함), doctest 7 passed.
- `.\tools\cargo.ps1 clippy -p hbs_cli --all-targets --all-features --locked '--' -D warnings`: FAIL.
  - 오류는 하나뿐이다: `E0004 crates\hbs_cli\src\text.rs:243`, `NotInThisStage` 갈래가 없다.
  - `session.rs`에는 오류가 없다.

## 확인하지 못한 것

- `hbs_cli`의 컴파일, clippy, 시험(요청 1 때문에).
- 핵심 gate.
- 변이 주장은 코드를 읽어서 한 추론이다. 실제로 변이를 넣어 돌리지는 않았다.
- `hbs_sim.md` 17~27절(i2가 함께 쓰는 중)과 16.14절의 쌍둥이 포트 글이 같은지는 대조하지 않았다. 둘이 다르면 `hbs_sim.md`가 맞다고 적어 두었다.

## 주도 세션에 요청할 것

1. **[막힘] `hbs_cli/src/text.rs`의 `engine()`에 `EngineError::NotInThisStage` 갈래가 필요하다.**
   - 고칠 곳은 행 i3의 경로다. 행 i1+i2를 닫는 에이전트가 할지, 내 경로에 넣을지 정해 달라.
   - 제안하는 글(29c 단위가 쓴 단계 표지 글의 꼴): `hbs: 쓸 수 없음(이 단계에 없음): 이 단계가 돌리지 않는 실행`
   - 그 글을 고정하는 시험 하나도 함께 필요하다. `hbs_cli.md` 8.4절의 행은 i3의 몫이다.
2. **`hbs_plan.md` 185행이 낡았다.** 나중 꼴이 `ContextMismatch`라고 적혀 있지만 이제 `NotInThisStage`다. 그 문서의 주인 행에 넘겨 달라.
3. **기록 계약(`hbs_record.md`, 29c)에 다음이 없다.**
   - 2단계 가드 거부의 `error` 철자와 멤버: 그룹 없음, 영역 밖, 이미지 사실 없음, 신원 불일치와 두 값, 신원 확인 불가와 원인.
   - 거부된 읽기의 줄. `read` 줄에는 `refused`가 없다.
   - 신원 읽기의 `cause`.
   - 신원 불일치가 실행을 멈춘 것을 말하는 줄. 선택이 뺀 테스트도 기록에 줄이 없으므로, 이것이 없으면 둘을 가를 수 없다.
   - 아무것도 보내지 않는 역할의 `safe_plan` 줄이 지닐 위치(OD-64 (a)).
   - 신원 읽기 줄은 행 j1의 `s2_flash` 기록에 필요하다.
4. **채널이 없는 역할(`per_channel = false`).**
   - 묶음 A가 동결한 `SafePlanEntry::channel`, `SafeChannel::channel`, 그리고 `end_state.channel`은 모두 채널 하나를 요구한다.
   - 그런데 그런 끝점에는 채널이 없다: `uart`(console), `bus`(can), `cooler`(demo fan)는 안전 동작이 있는데 채널이 없다.
   - 선택지: (a) 시뮬레이션 열기가 채널 `1`을 알린다(계약 24/29e 변경). (b) 끝점 id를 채널로 쓴다.
   - 행 j1·j2의 `s1_boot`, `s3_cycle`, `demo_fan`과 S2-N14가 이것에 막힌다.
5. **선택이 엔진에 오는 길(계약 25).** `Preflight::selected`를 `RunnablePlan`에 싣는 길이 없다. 예를 들어 `with_images`와 같은 꼴이 필요하다.
6. **3단계 안전 관문의 항목.** "안전 동작이 아닌 동작이 켠 것(디버거의 대상 전원)을 내리는 규칙"을 설계 12장의 관문 목록에 더해 달라.
7. **확인해 달라.**
   - `hbs_engine.md` 16.22절의 15행. 특히 3(가드의 차례), 4(신원 불일치 때 `teardown` 없이 안전화), 9(모름 행의 지령됨(확인 불가) 칸).
   - 계약 24의 꼴을 `ContextMismatch`로 남긴 것. 바꾸려면 행 d2의 시험 하나를 넘김으로 허가해야 한다.

UNIT i1 status=blocked

