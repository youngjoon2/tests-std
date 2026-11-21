# S2-N15f 보고
- rev: 14 | package: S2-N15f | status: done
- branch: pkg/S2-N15f | commit: a5960b45002058178aa9d401dc4015d31701ab6c | gate: PASS

## 변경 요약

### 본문

- **커밋.** `a5960b45002058178aa9d401dc4015d31701ab6c`. base `adb6b5e` 위의 커밋 하나다. 작업 트리는 깨끗하다. 바뀐 경로 12개는 모두 scope의 path 줄 안이다.
- **한 일.**
  - `crates/hbs_simhost/src/session.rs`
    - `sim.advance`(결정 48절의 1).
      - 살아 있는 구독이 있든 없든 바뀜 시각마다 걸음으로 가고, 걸음마다 세계의 사건을 꺼낸다. 받는 구독이 없는 사건은 그 자리에서 버린다.
      - 이른 멈춤은 살아 있는 구독에 항목이 걸렸을 때뿐이다. 그래서 구독이 없으면 답은 `to_ns`다.
      - 시작할 때 세계를 복제해 둔다. 거부(걸음 상한, 세계의 `Err`, 답을 쓸 수 없음)하면 되돌리고 걸린 항목을 버린다.
      - 구독 없는 갈래(`World::advance` 하나)와 `advance_in_steps`를 하나로 합쳤다.
      - `MAX_ADVANCE_STEPS`(10 000)는 이제 모든 `sim.advance`에 걸린다. 그 값이 세계의 상한과 같아서, 구독 없는 세션은 1단계와 같은 진행을 거부한다(`detail`만 다르다). 이 까닭을 주석에 더했다.
    - `device.safe`(결정 48절의 3, F1).
      - 항목마다 `World::invoke` 다음에 사건을 꺼낸다.
      - `Ok(Done)`이 아닌 항목(`EventOverflow` 포함)은 `commanded` 거짓이다. 까닭은 stderr 한 줄로 남기고 다음 항목으로 간다(H49).
      - 세계 복제, 되돌리기, 요청 전체의 `rejected`를 없앴다.
    - `device.subscribe`(결정 48절의 4). 파생 사건 읽기(`Reading::derived`가 있다)는 `unsupported`이고 `detail`에 까닭을 적는다(H50). 이를 위해 갈래 `Refusal::UnsupportedBecause`를 더했다.
    - F5와 H51.
      - 세계를 바꾸고 그 바뀜을 지니는 요청의 답을 쓸 수 없으면 `Refusal::Broken`(전송 실패, 코드 1)이다. 해당 요청은 동작을 한 `device.invoke`와 항목을 부른 `device.safe`다(`encode_after_change`).
      - `sim.advance`는 되돌린 뒤 `rejected`로 답한다.
      - 값을 짓는 부분은 `out_values`로 뺐다.
    - `Reply`에 `notes`(stderr 줄)를 더했다.
  - `src/serve.rs`: `Reply::notes`를 메시지와 답보다 먼저 stderr에 쓴다.
  - `src/stream.rs`: 쓰지 않게 된 `any_live`를 없앴다. 그 단위 시험의 단언은 `last_seq`로 바꿨다. `discard_pending`의 주석에서 `device.safe`를 뺐다.
  - `src/main.rs`: 종료 코드 1의 주석에 H32와 H51을 더했다.
  - 시험 `tests/twins/`
    - "seven" 사례가 든 시험을 `the_host_takes_the_events_of_every_change_instant_so_time_passes_whoever_listens`로 바꿨다(결정 48절의 1).
      - 바뀜 시각마다 사건 일곱을 내는 구독 없는 `sim.advance`(69 993개)가 `to_ns`로 답받는다.
      - 사건을 받지 않는 살아 있는 구독(`main.trip`)이 있어도 그렇다.
    - 새 시험 셋.
      - `a_change_instant_whose_events_pass_the_bound_alone_is_refused_whoever_listens`: 혼자 상한을 넘는 바뀜 시각은 구독이 있든 없든 `rejected`이고, 그 앞 걸음(500 ms의 `draw`)까지 되돌린다.
      - `a_safe_entry_that_overflows_is_not_commanded_and_the_entries_before_it_stay_done`: 결정 48절의 3과 F1. stdout을 쓴 그대로 읽는다.
      - `a_reading_takes_the_arguments_its_parameters_declare`: 결정 48절의 2.
    - 도움으로 `flood_model`(사건 65 537개)과 `EcuRoles`(`hbs_sim`으로 지은 세계의 전제)를 더했다.
  - 시험 `tests/streams/`: 구독 거부 시험에 파생 사건 읽기 `uart.number`를 더했다. `unsupported`이고 `detail`이 비지 않는다.
  - 시험 `tests/bundle_b/`
    - 새 시험 `the_first_lines_of_s3_cycle_written_at_once_come_out_in_the_order_of_the_session`(F2): stdout을 쓴 그대로 읽어, `device.invoke`의 메시지가 그 답 앞에 오는지 본다.
    - 모듈 글과 결정성 시험의 글을, 재생이 실제로 잡는 것에 맞춰 고쳤다(F2).
  - 시험 `tests/start/`: `a_profile_chain_up_to_its_bound_is_resolved_leaf_first`에 층 셋의 사슬을 더했다(F3).
    - 가운데 층이 뿌리의 `dev`를 relay에서 supply로 바꾸고, 잎이 `extra`를 더한다.
    - 풀린 프로필을 `hbs_bench`로 먼저 보이고, 열기 답의 타입을 그것과 견준다.
  - 시험 `tests/support/sessions.rs`
    - `request_line`: `s3_cycle`의 같은 메서드 줄을 틀로 쓰고 `params`만 `hbs_wire`로 바꾼다. 봉투는 손으로 쓰지 않는다.
    - `written`: stdout의 줄을 읽는다.
  - 시험 `tests/session/`: S1-F3 시험의 글을 고쳤다. 거부는 이제 호스트의 걸음 상한이고, 되돌리는 것도 호스트다.
  - 시험 `tests/hbs_simhost.rs`: 모듈 목록의 글을 고쳤다.
  - `docs/interfaces/hbs_sim.md`
    - 17절: 상태 줄을 지금의 상태 하나로 고쳤다(F6). 머리의 확인 상태를 고쳤다(결정 48절의 5).
    - 21.1절의 3: 읽기의 인자를 그 읽기의 인자로 읽게 넓혔다(결정 48절의 2). 좁히던 줄은 뺐다.
    - 21.2절: 세계의 사건, `device.subscribe`, `device.safe`, `sim.advance`.
    - 21.3절, 22절(계약 29e 표와 그 아래 줄), 23절, 24절.
    - 25절: 보장 15와 16을 더했다.
    - 26절: 22절 갈래의 줄과 S1-F3 항목을 고쳤다(F4).
    - 26.1절: 행 r1의 `bundle_b` 글(F2)과 "닫지 못한 길"(F4, H33)을 고쳤다. "S2-N15f가 닫은 것"을 더했다.
    - 27절: 표의 묵은 줄(F6), 머리, H29, H30, H42, H43, H44, H46을 고쳤다. 새 읽기 H49~H51을 더했다.
- **결정 48절과 F1~F6마다 한 일.**
  - 48의 1: 고침. 위의 `sim.advance`. 21.2절의 두 단계 글과 "seven" 시험을 맞췄다.
  - 48의 2: 고침. 21.1절의 3을 계약의 꼴로 넓혔다. 본문은 S2-N15 행 r1 그대로다.
  - 48의 3: 고침. `device.safe`는 세계의 답 때문에 `rejected`로 답하지 않고, 한 안전화를 되돌리지 않는다.
  - 48의 4: 고침.
  - 48의 5: 고침. 17절과 27절의 머리다. H36~H41은 확인됨, H42·H43·H46은 결정 48절이 답함, H44·H45·H47·H48은 확인을 기다림으로 적었다.
  - F1: 고침. `twins::a_safe_entry_...`의 안전 항목은 구독한 사건 읽기(`probe.halted`)의 사건을 낸다. 그 메시지가 `device.safe`의 답 앞에 서는 것을 stdout에서 본다.
  - F2: 고침. 모듈 글을 잡는 것에 맞췄고, 순서를 보는 stdout 시험을 더했다(아래 "계획과 달라진 곳"의 4).
  - F3: 고침.
  - F4: 고침. H33을 닫지 못한 길로 적고 닿지 않는 까닭도 적었다.
  - F5: 고침. `sim.advance`는 되돌린 뒤 거부한다. `device.safe`와 동작의 `device.invoke`는 전송 실패다(H51). 이 길은 지금의 본문으로 닿지 않아 시험이 없다. 26.1절에 그렇게 적었다.
  - F6: 고침.
- **계획과 달라진 곳과 이유.**
  1. **"`commanded: false`와 그 까닭".** 묶음 A의 `device.safe` 답 원소에는 까닭을 실을 멤버가 없다. 그래서 까닭을 항목마다 stderr 한 줄로 썼고(H49), 24절의 stderr 목록을 넓혔다.
     - `hbs.exe`는 그 바이트를 그대로 옮긴다(`hbs_cli.md` 7.4절).
     - 1단계에서도 `commanded` 거짓이던 항목(쌍둥이에 항목이 없음 따위)에 이제 이 줄이 있다.
  2. **"`unsupported`와 그 까닭".** 까닭을 오류 객체의 `detail`에 적었다(H50).
     - 22절의 1단계 표는 `unsupported`에 `detail`이 없다고 적는다. 그래서 계약 29e 표에 이 경우의 줄 하나를 따로 더했다.
     - 엔진은 2단계에 파생 읽기를 읽지 않는다(결정 47절의 7). 그래서 기준 대화록과 엔진의 길에는 닿지 않는다.
  3. **F5를 동작의 `device.invoke`에도 적용했다.** 세계를 바꾼 뒤 답을 짓는 같은 꼴이라 같은 규칙(H51)으로 고쳤다.
  4. **F2는 재생 하네스를 고치지 않았다.** 결정적으로 잡을 길이 없어서다.
     - 재생은 메시지를 연결의 사건으로, 답을 그 요청의 future로 따로 받는다. `hbs_rpc`의 받는 차례는 한쪽으로만 보장한다. 그래서 "답을 먼저 씀"은 경주로만 보인다.
     - credit을 기다리는 동안 호스트는 stdout에 아무것도 쓰지 않는다. 그래서 시점을 잴 장벽이 없다.
     - 대신 순서는 stdout을 쓴 그대로 읽는 시험이 본다. `sim.advance`는 `streams`의 기존 시험 둘, `device.invoke`는 새 `bundle_b` 시험, `device.safe`는 새 `twins` 시험이다.
     - 변이 "답을 메시지보다 먼저 씀"과 "credit을 기다리지 않음"에서 재생 시험들은 통과했다. 고친 글이 맞는다는 뜻이다.
  5. **사건 65 537개의 모델(약 7.6 MB).** `device.safe`와 걸음 가운데의 `EventOverflow`에 닿으려면 바뀜 시각이나 호출 하나가 혼자 상한을 넘어야 한다.
     - 디버그 빌드에서 그 세계를 짓는 데 약 3 s가 든다.
     - 크레이트 시험 전체는 약 12 s였다.
  6. **절차.** `cargo fmt -p hbs_simhost`를 `tools\cargo.ps1`를 거치지 않고 직접 한 번 돌렸다. 컴파일하지 않는 하위 명령이라 빌드 자리는 쓰지 않는다.
- **주도 세션에 넘길 요청.**
  1. H49, H50, H51을 확인해 달라. H49와 H50은 결정의 "with its reason"을 어디에 싣는지 정한 읽기다.
  2. H44, H45, H47, H48은 여전히 확인을 기다린다.
  3. 지령되지 않은 안전 항목의 stderr 줄은 `hbs.exe`의 stderr로 그대로 간다. 그 줄을 기록에 남길지는 엔진 계약의 몫이다. `hbs_cli` 시험에는 그런 항목이 생기는 실행이 없다.

## 수용 기준별 근거

변이 열하나로 확인했다. 도구는 `D:\hbstudio-wt\n1\target\n15f\mut\mutate.py`이고 로그는 그 아래 `logs\`다. 변이마다 시험을 돌린 뒤 되돌렸고, 되돌린 소스의 md5를 대조했다.

1. **결정 48절의 1~4마다 그 규칙이 깨지면 실패하는 시험.**
   - 1: `twins::the_host_takes_the_events_of_every_change_instant_so_time_passes_whoever_listens`. 변이 "구독이 없으면 끝에서만 꺼냄"(S2-N15의 답)에서 실패한다.
   - 1의 되돌리기: `twins::a_change_instant_...`, `session::an_advance_past_the_activation_bound_...`, `streams::an_advance_in_steps_past_the_step_bound_...`. 변이 "거부한 걸음을 되돌리지 않음"에서 셋 다 실패한다.
   - 2: `twins::a_reading_takes_the_arguments_its_parameters_declare`와 `bundle_b::s2_flash`. 변이 "읽기의 인자를 거부함"에서 둘 다 실패한다.
   - 3: `twins::a_safe_entry_that_overflows_is_not_commanded_and_the_entries_before_it_stay_done`.
     - 사건을 많이 내는 둘째 항목에서 첫 항목이 지령된 채로 남는다: `probe`는 halted이고, 그 `halted` 메시지가 답 앞에 온다.
     - 요청은 `rejected`가 아니고 답은 `[참, 거짓]`이다.
     - 다음 변이에서 모두 실패한다: 요청 전체 거부, 앞 항목 되돌림, 항목 뒤에 사건을 꺼내지 않음, stderr의 까닭 없음, 답을 메시지보다 먼저 씀.
   - 4: `streams::subscribe_and_mark_refuse_in_the_order_of_section_22_and_a_refusal_changes_nothing`. 변이 "파생 읽기를 받음"에서 실패한다.
2. **F1~F6이 닫혔다.** 위 "결정 48절과 F1~F6마다 한 일". F3의 시험은 변이 "사슬의 뿌리 파일만 읽음"에서 실패한다.
3. **핵심 gate.** PASS(아래).

## 설계 결정과 이유
- **모든 `sim.advance`가 걸음으로 간다.** `hbs_sim`을 고치지 않고 바뀜 시각마다 사건을 꺼낼 길은 `next_event_time`과 `advance(t)`의 걸음뿐이다.
  - 9절 보장 4와 13 때문에 구독 없는 세션의 답은 1단계와 같다.
  - 1단계 대화록 여섯과 `bundle_b`의 일곱이 그대로 통과한다.
- **세계를 복제해서 되돌린다.** 세계의 각 호출은 스스로 되돌리지만, 앞 걸음은 되돌려 주지 않는다.
  - 복제 비용은 세계의 크기에 비례하고 `sim.advance`마다 한 번이다.
  - `device.safe`는 되돌리지 않으므로 복제하지 않는다(H44를 고쳤다).
- **stderr 줄은 `Reply::notes`로 서빙 고리에 넘긴다.** 세션은 stderr에 쓰지 않는다.
- **파생 읽기는 타입이 선언한 `Reading::derived`로만 가린다.**
- **시험의 요청 줄은 기준 대화록 줄을 틀로 쓴다.** 봉투 이름은 `wire-keys.txt` 때문에 이 크레이트의 글에 쓸 수 없다. `streams`가 이미 쓰는 방법이다.
- **세계에 기대는 시험은 전제를 먼저 보인다.** 모두 `hbs_sim`으로 지은 세계로 보인다.

## gate 출력
```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-N15f\scope.txt base=adb6b5e239bd76076a25922e1e2e223593b0c079; 12 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 12 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 325 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 609 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1467 files outside legacy/ (1465 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 71 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_simhost]; crate entries [hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 596 file(s) from 22 dep-info file(s); none under legacy/, every .rs file scanned; 273 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
- 전문은 `D:\hbstudio-wt\n1\target\n15f\gate2.log`에 있다.
- 첫 실행(`gate1.log`)은 같은 호출 안에서 `.\ops\env.ps1`를 돌리지 않아 `[gate] FAIL [toolchain]: cargo is not on PATH`로 빌드 없이 끝났다. 위가 그다음 실행이다.
- gate는 커밋 직전의 작업 트리에서 돌았다. 커밋의 내용은 그 트리와 같다.

## 계약과 다른 점, 남은 것
- 기준 대화록과 fixture는 고치지 않았다. 바뀐 규칙이 기준 대화록과 다르게 답하는 곳은 없다.
- 시험으로 닫지 못한 길(26.1절에 적었다).
  - 알림 `device.credit`의 `Normal` 분류.
  - H32, H45.
  - H33: 세션의 역할은 세계의 역할이고, 정격의 종류는 타입 파일의 표 열쇠라 겹치지 않는다.
  - H51과 `sim.advance`의 답을 쓸 수 없는 갈래.
- `sim.advance`마다 하는 `World::clone`의 비용은 재지 않았다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
1. H49~H51의 확인.
2. H44, H45, H47, H48의 확인.
3. 지령되지 않은 안전 항목의 stderr 줄을 엔진이 어떻게 다룰지.

관련 파일:
- D:\hbstudio-wt\n1\crates\hbs_simhost\src\session.rs
- D:\hbstudio-wt\n1\crates\hbs_simhost\tests\twins\mod.rs
- D:\hbstudio-wt\n1\crates\hbs_simhost\tests\bundle_b\mod.rs
- D:\hbstudio-wt\n1\docs\interfaces\hbs_sim.md
