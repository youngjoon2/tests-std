# S3-C1 검토 (1부: 행 b, c, d)
- reviewed_commit: ca34f24dc9733c77c21bda061308418d9dd14b98 | base: 9f8b5dccfdee9df215699027d73c713c639a03de | verdict: 수정 필요

## 수행한 검증
- 읽은 것: brief.md 전체(끝의 "주도 세션의 결정"과 판정 22절 포함), scope.txt, report.md(행 d 본문과 행 b, c 소절), `git diff 9f8b5dc...ca34f24` 전부(41 파일). 행별 커밋 셋(d74481b, 3a220c6, ca34f24)의 파일 묶음과 메시지 꼴이 행 b, c, d와 맞는다. 작업 트리는 깨끗하고 HEAD는 ca34f24다.
- 대조한 문서:
  - 부록 1의 1.1, 1.5, 1.6절("문서가 적을 것"), plan.md의 OD-45 행.
  - 설계 4장 56행(EOF의 안전 계획), 7장 62행(`initialize`의 선언)과 80~86행(종료 경로 표), 16장 3.6절의 관문 표(G1, G4, G7, I2, I12, I13).
  - ADR 0032의 E와 O. quality-rules의 HB-1, HB-18, HB-22, TS-6. `docs/architecture/interfaces.md` 4.10절. decisions.md 26절(1부 보고에 대한 주도 세션의 답).
  - `tools/policy/layers.json`(`crates`, `reach`, `api`의 `spawn`, `device`, `ffi`, `knowledge`, `testBins`), `wire-fields.txt`, `wire-keys.txt`.
- 코드에서 본 것: `hbs_testkit/src/job.rs`의 한도(`KILL_ON_JOB_CLOSE`뿐), `hbs_simhost/src/serve.rs`의 전송 실패 길(134~171행), `hbs_cli/src/link.rs`, `hbs_cli/src/why.rs`의 `_` 갈래, `fixtures/s2/transcripts/a_pass.transcript`의 첫 여섯 요청.
- 렌즈 셋(계약, 정직성과 안전, 계층)을 묶었다. 계층 렌즈는 PASS였고 다른 둘은 수정 필요였다. 그래서 F1과 F2의 자리를 diff와 base에서 다시 읽었다: `hbs_sim.md` 21절 1070행, 23·24·25절, 29절, 31.4절, `serve.rs`의 쓰기 실패 길, `a_pass`의 요청. 두 결함 모두 글대로 선다. 계층 렌즈는 그 자리를 보지 않았고 반대 근거도 내지 않았다.
- 초점마다 본 것:
  - **표지가 1·2단계 동작을 바꾸지 않는다.**
    - `admit`는 `reserve` 0에 `Ok`다.
    - `LaunchSpec::spawn`의 `Cooperative`와 `OwnedTree`는 예전 차례대로 `command()`를 거쳐 `platform::spawn`으로 간다. 두 플랫폼 구현에서 `policy == ..` 비교를 bool로 바꾼 것은 뜻이 같다.
    - `Writer::push`는 `Closed`를 먼저 본다. `Lane::Kick` 표지는 그 뒤다. `Core::request`의 kick 거절은 id와 대기 칸을 쓰기 전이다.
    - 제품 `host()`는 옛 `main.rs`의 `run`과 같은 차례, 같은 종료 코드, 같은 stderr 글이다.
  - **`reserve: 0` 밖의 기대 변경이 없다.** 기대값이 바뀐 기존 시험은 없다. 기존 시험이 바뀐 곳은 셋이다.
    - `reserve: 0` 리터럴.
    - `SimError`의 빠짐없는 `match`(`hbs_sim`의 `tests/surface`).
    - `tests/contract.rs`의 `classify` 이동(F9).
  - **새 `windows` 기능이 없다.** `crates/hbs_rpc/Cargo.toml`은 그대로다. 문서가 적은 기능 다섯이 매니페스트와 같다. `containment.rs`와 `stamp.rs`는 Win32를 부르지 않는다. testkit의 breakaway 시험은 std의 `CommandExt`와 손으로 적은 상수만 쓴다.
  - **켜는 길이 없다.**
    - diff의 `.rs`에 `std::net`, `Tcp`, COM, `LoadLibrary`, `env::var`, `LOCALAPPDATA`, sleep, `Instant`가 없다. 새 `allow`나 `expect`도, 시험 밖의 `unwrap`도 없다.
    - 제품 `main.rs`는 `host`만 부르고 `fault_host`에 닿지 않는다. `install.rs`의 설치 배치는 `hbs-sim.exe`만 안다.
    - 결함은 시험 전용 실행 파일로만 켜진다. `! grip port`는 해석에서 거절되어 아무것도 묶지 않는다.
  - **HB-1.** `hbs_rpc.md` 487행과 `hbs_sim.md` 30.1절이 `terminate`를 부르는 자리를 사다리의 "어댑터 종료" 걸음 하나로 적는다. `end_recorded`에 대해서는 F6을 보라.
  - **새 지시는 S3-F1까지 대본 오류다.** 해석기는 diff에 없다. 지시 일곱마다 감독기 아래의 시험이 그 줄 번호와 `EXIT_SETUP`을 본다.
  - **상대는 코덱 없이 원문으로 답한다.** `hbs_testkit.md` 12절 머리와 12.4절, `reach` 규칙(`hbs_testkit`은 `hbs_wire`에 닿지 못한다)이 그렇다.
  - **breakaway 보장(판정 26절 행 b (4)).** `hbs_testkit.md` 12.6절이 그것을 싣는다. `job.rs`는 breakaway 한도를 켜지 않는다.
  - **하류.**
    - `Termination`을 가르는 `match`는 `hbs_rpc` 밖에 없다.
    - `TwinReply`의 `_` 갈래는 `session.rs`의 두 곳에 있다.
    - `SimError`의 빠짐없는 `match` 두 곳은 W-3 자리다.
    - `hbs_simhost`에 의존하는 크레이트가 정책에 없다.
  - **나머지.**
    - 결함 계획 파일의 키는 `wire-fields.txt`와 겹치지 않는다.
    - 보고된 시험 이름이 트리에 있다.
    - diff에 private 값이 없다. `D:\layout\…`은 지어낸 경로다.
- 새 시험마다 잡을 변이 하나를 댄다. 빠짐없이 댈 수 있었다.
  - **hbs_rpc**
    - `contract_31_surface_keeps_its_signatures_and_the_kick_lane_s_place`: Kick을 Flow 뒤로 옮기거나, `KICK_SEND_SLOTS` 값을 바꾸거나, 신원에서 `created`를 빼면 실패하거나 컴파일되지 않는다.
    - `a_safe_on_eof_launch_is_the_stage_marker_before_any_launch_step`: 표지를 `command()` 검사 뒤로 옮기면 `MissingExecutable`이 온다.
    - `a_device_reserve_is_refused_before_any_launch_step_and_zero_launches_as_before`: `admit`를 지우거나 경계를 바꾸면(`>=`를 `>`로) 15나 16의 사례가 실패한다.
    - `the_job_check_and_this_process_s_stamp_are_the_stage_marker_not_an_unknown_answer`: 표지를 `Ok(false)`나 `OperatingSystem`으로 바꾸면 실패한다.
    - `a_reserve_above_zero_is_refused_before_this_process_s_stdio_is_taken`: `admit`를 한 번만 성공하는 표시 뒤로 옮기면 `SERVING`이 참이 된다.
    - `contract_31_stubs_on_a_live_connection_write_nothing_and_end_nothing`: 실패하는 변이는 셋이다.
      - kick을 칸에 넣으면 일지에 kick이 남는다.
      - id를 쓰면 다음 id가 `rpc:2`다.
      - PID만으로 끝내면 자식이 죽는다.
  - **hbs_testkit**
    - 철자 시험: 상수의 철자를 바꾸거나 한 철자가 다른 철자의 앞부분이 되면 실패한다.
    - 지시 시험 일곱: 해석기가 그 지시를 받아들이면 `EXIT_SETUP`이 아니다.
    - breakaway 시험 둘: `job.rs`에 `BREAKAWAY_OK`를 켜면 띄우기가 성공한다(보고서가 이 변이를 확인했다).
  - **hbs_sim**
    - `building_a_world_with_a_fault_plan_is_the_stage_stub`: `with_faults`가 `Ok(self)`를 돌려주면 실패한다.
    - `a_world_built_by_new_has_no_fault_ahead_of_any_call`: `fault_ahead`가 `Some`을 돌려주면 실패한다.
    - `a_fault_plan_is_a_value_and_the_kinds_are_told_apart`: `Refused` 갈래를 지우거나 필드 이름을 바꾸면 컴파일되지 않는다. `Send`/`Sync`를 깨는 필드도 잡는다. 실행 단언은 파생 `PartialEq`에서 실패할 수 없어 약하다. 결함으로 올리지 않는다.
    - `the_exported_bound_is_the_bound_one_advance_passes`: 공개 상수를 내부 상한과 다른 값으로 두면 실패한다.
    - `FaultKind`의 `compile_fail` 문서 시험: `#[non_exhaustive]`를 지우면 실패한다. gate는 `--all-targets` 없이 `cargo test`를 돌리므로 문서 시험이 돈다.
  - **hbs_simhost**
    - 표지 시험: `apply`가 `Ok(session)`을 돌려주면 실패한다.
    - 계획 없음 시험: 계획이 없을 때 제품처럼 서빙하거나 표지를 계획 읽기 앞에 두면 실패한다.
    - 시작 차례 시험: 계획 읽기를 `start::session` 앞에 두면 실패한다.
    - 제품 시험: 제품이 옆 계획을 읽으면 코드 2가 되거나 `on`의 답이 바뀐다.
    - 박아 둔 답 시험: EOF에 줄을 쓰면 실패한다.
    - 이름 시험: 접미를 바꾸면 실패한다.
- 돌리지 않은 것: cargo와 gate(지시대로).

## 수용 기준 대조
1. **충족한다.**
   - 행마다 커밋 하나다. 보고된 gate 요약은 셋 다 PASS다.
   - 기대값을 바꾼 기존 시험은 없다. 기존 시험이 바뀐 곳은 W-3 맞춤(`reserve: 0` 리터럴, `SimError`의 빠짐없는 `match`)이고, 그 밖에는 `classify`의 이동 하나다(F9). 그 이동은 보고서의 맞춤 목록에 없다.
2. **충족한다.**
   - 더한 `NotInThisStage`는 문서가 적은 자리에만 있다: `hbs_rpc`의 일곱 자리, `World::with_faults`, `FaultStartError::NotInThisStage`.
   - 자리마다 시험이 있다. 문서는 자리마다 채울 꾸러미(S3-N1, S3-F1)를 적는다.
   - 진짜로 둔 것에도 시험이 있다: `InvalidReserve`, 철자 상수, breakaway, `fault_ahead`, `MAX_ACTIVATIONS`, 옆 파일 이름, 계획 읽기, 시작 차례. 시험이 없는 것은 `FaultStartError::Program` 하나뿐이다. `current_exe`의 실패를 시험이 만들 수 없다.
   - `fault_ahead`의 `None`은 표지가 아니다. 이 단계의 모든 세계에서 참이고, 문서가 S3-F1의 몫으로 적었다.
3. **충족한다.** diff의 경로가 모두 scope의 glob 안이다. 매니페스트, `Cargo.lock`, `tools/`, `fixtures/`, 다른 계약 문서는 그대로다. 시험이 TCP, COM, 네트워크, `%LOCALAPPDATA%`에 닿지 않는다.
4. **충족한다.**
   - `SafeOnEof`와 `reserve`의 표지는 띄우기 검사보다 앞이다. 띄우지 않음은 없는 실행 파일로 본다.
   - `end_recorded`와 kick의 표지는 산 자식을 끝내지 않고 아무것도 쓰지 않는다.
   - `containment`의 표지는 종류 `NotInThisStage`이고 `OperatingSystem`과 갈린다.
5. **충족한다.** `reserve` 0은 계약 20 그대로다. `KICK_SEND_SLOTS` = 8이고 값과 까닭이 "고정 한도" 표에 있다. 그 까닭의 상한은 "계약의 문제"를 보라.
6. **항목은 모두 있다.** 1~8(1.1절 대조), OD-17·18·19·20·88 (c)의 문장, 231행의 새 모양 리터럴, 그대로인 `Cargo.toml`이 있다. 내용에는 F6, F7, F8이 걸린다.
7. **충족한다.**
   - 12절이 지시, 루프백 상대, 포트를 쥔 가짜, 도우미, breakaway 보장(12.6절)을 적는다.
   - 루프백 줄은 9절 표에서 이 단계(12.4절)로 옮겼다. GDB 상대와 대역 DLL은 5단계 그대로다.
8. **충족한다.** 지시는 다섯이 아니라 일곱이다(`! grip` 둘). 그 까닭은 보고서에 있다. 상수 일곱이 문서의 철자와 같다. 해석기는 그대로이고, 지시마다 감독기 아래의 시험이 대본 오류 `EXIT_SETUP`을 본다.
9. **충족한다.** 결함 표면(다섯 갈래, `#[non_exhaustive]`)과 `with_faults`의 표지가 있다. 결함 시뮬레이터의 표지(코드 2와 stderr)는 프로세스 시험이 본다.
10. **충족한다.** 제품 `main`은 `host`만 부르고, `host`는 옛 `run`과 같은 코드다. EOF에 0으로 끝나는 박아 둔 답의 시험이 있다. 결함을 켜는 길은 시험 전용 실행 파일 하나다. 그 실행 파일이 제품 라이브러리에 있다는 점은 "계약의 문제"를 보라.
11. **항목은 모두 있다.**
    - 결함 계획 파일의 키는 `wire-fields.txt`와 겹치지 않는다.
    - `kind`, `detail`, `code`, `role`, `value`, `field`는 `wire-keys.txt`에 있다. 그러나 그 목록은 JSON 키로만 거절하고 기준은 wire-fields다.
    - `<까닭 낱말>`은 33b의 몫으로 비워 두었다(추측 금지 4·5대로).
    - 내용에는 F1, F2, F3, F4, F5가 걸린다.
12. **충족한다.** 머리, 17절 머리(938행), 1028행, 17절 표, 23절, 27절 표, 시험 전용 실행 파일의 글이 고쳐졌다. 17절의 "하지 않는 일"은 F5를 보라.

## 결함
F1 [주요] `docs/interfaces/hbs_sim.md:1638`(29.1절 "언제"의 끝 문장 "전송 실패(코드 1)로 끝날 때도 하지 않는다"), `:1764`(31.4절 F7).
   어긴 요구:
   - 설계 4장 56행: 어댑터는 stdin이 닫히면 저장한 안전 계획을 실행한다.
   - 설계 7장 86행(엔진 충돌): 어댑터가 EOF를 보고 저장된 안전 계획을 실행하고 끝난다.
   - 16장 관문 G4: 엔진 프로세스를 죽이면 살아 있는 어댑터가 저장된 안전 계획을 실행하고 끝난다.
   - OD-45 (a)와, 시뮬레이터도 접속점이라는 N 계획 2절 20행.
   - F7은 근거로 W-1을 든다. 그러나 W-1은 1·2단계 시험을 지키라는 것이다. 29절은 S3-F1 뒤에 EOF 길의 1·2단계 동작(stderr가 빈 끝)을 W-2 (a)로 바꾼다. 전송 실패 길만 W-1로 묶을 까닭이 없다.
   실패 방식:
   - 시나리오: 시뮬레이터 세션이 `device.open`, `device.safe_plan`, `on`까지 지난다. 그 뒤 엔진이 `device.invoke` 요청을 쓴 직후 죽는다(G4의 `end_root_after`).
   - 시뮬레이터는 그 요청을 먼저 받고 답을 쓴다. 읽을 쪽이 없는 stdout이라 쓰기가 실패한다. `serve.rs`의 `TransportFailure`가 되고 코드 1로 끝난다.
   - 관찰되는 것: stderr에는 "서빙 중에 전송이 끊김" 한 줄뿐이다. `eof-safe` 줄이 없고 결함 시뮬레이터의 옆 일지는 비어 있다. 관문 시험은 "안전 계획을 하지 않았다"를 본다. credit을 기다리던 스트림 메시지를 쓰다 실패해도 같다.
   - 엔진이 답을 읽은 뒤에 죽었다면 같은 시나리오가 EOF 길로 가고 안전 계획이 돈다. 결과가 엔진이 죽은 순간에 달린다. 엔진이 쉬는 시뮬레이터를 두고 죽을 때만 안전 계획이 선다.
   - 같은 문서의 29.3절은 "읽을 쪽이 없다"는 까닭으로 붙잡은 답을 쓰지 않는다고 적는다. 붙잡지 않은 답에는 그 읽기를 대지 않았다.
   - 기대: 부모를 잃은 것이 stdin의 EOF로 보이든 쓰기 실패로 보이든, 저장된 안전 계획이 지령되고 그 줄과 일지가 쓰인다.

F2 [주요] `docs/interfaces/hbs_sim.md:1639`(29.1절 "무엇을"), `:1659`(29.2절 `no plan`). 21절 1070행의 "빈 계획도 받는다"와 함께 읽는다.
   어긴 요구:
   - AGENTS 2절 6: 없는 것은 없다고 보인다. 문서 자신도 `no plan`의 까닭으로 이 규칙을 든다.
   - 16장 관문 G1의 "시뮬레이션 채널은 모두 안전으로 끝나거나 미확인으로 이름이 불린다".
   - 관문 I12: 안전 계획에 항목이 없는 역할.
   실패 방식:
   - 시나리오: 장치 d1을 열고 `device.safe_plan`으로 빈 계획(항목 0)을 저장한 뒤 stdin이 끝난다.
   - 29.1·29.2절대로면 d1의 줄이 없다. `no plan`은 계획을 저장하지 않은 장치에만 쓰고, 항목 줄은 항목에만 쓰기 때문이다.
   - 관찰되는 것: stderr와 일지는 `hbs-sim: eof-safe end` 한 줄뿐이다. 열린 채 아무것도 지령되지 않은 d1이 이름으로 불리지 않는다. 장치를 하나도 열지 않은 세션과 구별되지 않는다.
   - 기대: 열려 있고 지령할 항목이 없는 장치마다, 그 사실을 장치 이름과 함께 보이는 줄이 있다.

F3 [경미] `docs/interfaces/hbs_sim.md:1663`(29.2절 "옆 일지").
   어긴 요구:
   - AGENTS 2절 6, 7.
   - 같은 문단이 내세운 추론 셋: 일지가 없으면 서빙하지 않았고, 비었으면 안전 계획을 하지 않았으며, `end`가 있으면 끝까지 했다.
   실패 방식:
   - (a) 같은 배치에서 결함 시뮬레이터를 두 번 돌린다(31.3절 S3-F1 목록 4의 "두 번 돈 세션의 일지가 바이트로 같다").
     - 둘째 실행이 앞 일지를 비우지 못한다. 그래도 "일지를 쓰지 못하면 stderr에 한 줄을 쓰고 안전 계획은 그대로 한다"에 따라 서빙과 안전 계획이 이어진다.
     - 일지에는 앞 실행의 줄과 `end`가 남는다. 일지만 읽는 시험(G4에서는 stderr를 읽을 쪽이 없다)은 이번 실행이 끝까지 갔다고 읽는다.
     - 31.3절 4의 비교도 거짓으로 통과한다.
   - (b) 서빙을 시작할 때 일지를 만들지 못하면 서빙하는지 글이 정하지 않았다. 서빙하면 "일지가 없으면 서빙하지 않았다"가 거짓이 된다.
   - 기대: 일지 쓰기가 실패한 실행에서도 세 추론이 거짓 통과를 만들지 않는다.

F4 [경미] `docs/interfaces/hbs_sim.md:1748`(31.3절 S3-F1 목록의 6), `crates/hbs_simhost/tests/faults/mod.rs:188`.
   어긴 요구:
   - 29.1절, 그리고 29.2절 1664행의 "이 줄들은 깨끗한 끝(코드 0)에도 있다"와의 일관성.
   - AGENTS 12절: 시험은 동작이 깨질 때 실패한다. 문서가 S3-F1 뒤에도 남는다고 적은 시험은 같은 문서가 정한 본문 아래에서 서야 한다.
   실패 방식:
   - `the_product_host_reads_no_fault_plan_beside_it`는 `a_pass`의 첫 여섯 요청(initialize, open, safe_plan, invoke 셋. 그 안에 `on`이 있다)을 준다. 그 뒤 stdin의 끝에서 `run.stderr.is_empty()`를 단언한다.
   - 29절을 글대로 채운 S3-F1의 제품은 이 길에서 `hbs-sim: eof-safe d1 1 off commanded…` 줄과 `hbs-sim: eof-safe end` 줄을 쓴다. 그래서 결함을 켜지 않았는데도 이 시험이 실패한다.
   - 그런데 31.3절 6은 이 시험을 박아 둔 답의 시험으로 적지 않고 "남는다"고 적는다. 판정 26절 행 d (5)가 본문 시험으로 바뀐다고 든 것에도 이 시험은 없다.
   - 기대: 박아 둔 답에 기대는 단언이 있는 시험은 S3-F1이 바꿀 목록에 있다. 아니면 남는다고 적은 시험이 그 본문 아래에서 통과한다.

F5 [경미] `docs/interfaces/hbs_sim.md:940`(17절 "하지 않는 일: … 파일을 쓰지 않는다. 환경 변수와 설정을 읽지 않는다"), `:1234`(25절 보장 6).
   어긴 요구:
   - 문서와 코드의 일치. 같은 문서 28.5·28.6절(`.faults`를 읽음)과 29.2절(`.journal`을 씀)과의 일관성.
   - brief 행 d의 "17절 머리를 시험 전용 실행 파일에 맞게".
   실패 방식:
   - 17절의 크레이트 줄과 25절의 호스트 부분 보장은, 이 패키지(결함 시뮬레이터를 포함한다)가 파일을 쓰지 않는다고 단서 없이 말한다.
   - 28.8절은 25절 보장 2에 결함 시뮬레이터의 예외를 적었다. 보장 6과 17절에는 그 예외가 없다. 29.2절의 괄호("제품 `hbs-sim.exe`는 … 25절의 6")만 그것을 제품의 말로 읽는다.
   - 결과: 문서만 읽고 쓰는 S3-F1(T-4)이 같은 문서에서 "호스트는 파일을 쓰지 않는다"와 "결함 시뮬레이터는 일지를 쓴다"를 함께 본다. `src/lib.rs` 머리는 이미 "The product host … writes no file"이라고 적었다.
   - 기대: 두 자리가 제품 호스트의 말이라는 것이 글에 있다. 아니면 결함 시뮬레이터의 예외가 거기에 적혀 있다.

F6 [경미] `docs/interfaces/hbs_rpc.md:29`, `:487`, `:513`, `:568`. `docs/architecture/interfaces.md:222`와 함께 읽는다.
   어긴 요구:
   - HB-1: 강제 종료는 띄울 때 정한 정책으로만 한다. `Cooperative`로 띄운 프로세스(엔진)는 어느 경로로도 강제 종료하지 않는다.
   - interfaces.md 4.10절: `Cooperative`는 이 계층의 어떤 경로로도 강제 종료되지 않는다.
   - 수용 6의 HB-1 항목.
   실패 방식:
   - `end_recorded`는 PID와 생성 시각만 맞으면 어떤 프로세스든 끝낸다. 띄울 때의 정책을 보지 않는다.
   - 계약 51의 잠금 소유자에는 엔진의 `ProcessStamp`도 적힌다(brief 행 g, OD-88 (a)). 엔진은 `Cooperative`로 뜬다.
   - 다음 시작(S3-N6)이 잠금 기록에서 아직 살아 있는 엔진의 신원을 보고 그것을 `end_recorded`에 주면, `Cooperative` 엔진이 이 계층의 경로로 강제 종료된다.
   - 무엇이 빠졌는가:
     - `hbs_rpc.md`는 부르는 자리(`hbs_cli`의 다음 시작)와 "기록된 고아"만 적는다. 대상이 `SafeOnEof`로 띄운 어댑터나 시뮬레이터의 신원이어야 한다는 호출자의 의무를 적지 않는다.
     - 4.10절의 문장이 이 함수 앞에서 더는 서지 않는다는 것도 적지 않는다.
     - 가정 금지 568행은 이 크레이트가 부르는 쪽을 보지 않는다고만 한다.
   - 기대: HB-1의 금지가 `end_recorded`의 대상에 대해서도 계약 글에 있다. 그래야 검토가 호출자를 그것으로 본다.

F7 [경미] `docs/interfaces/hbs_rpc.md:84`(종료 정책 표 `SafeOnEof` 열, "자식의 정상 종료"), `:475`. 같은 표 85·86행, 511행, 가정 금지 558~570행과 함께 읽는다.
   어긴 요구: AGENTS 2절 1(선언한 대로만 안다)과 OD-17 둘째 물음 (i)의 범위.
   실패 방식:
   - 시나리오는 이 정책의 주된 경우다: 엔진이 죽어 `SafeOnEof` 연결이 사라진다. 어댑터는 EOF를 보고 안전 계획을 한 뒤 스스로 끝난다.
   - 그 Job을 쥔 쪽이 없고 kill-on-close도 없다. 그래서 어댑터가 띄운 자손(포트를 쥔 손자)이 산다.
   - 다음 시작의 `end_recorded(어댑터 신원)`은 `Gone`이고 자손을 모른다(511행).
   - 그런데 84행과 475행은 조건 없이 "포트를 쥔 손자를 남기지 않는다"고 적는다. 가정 금지에는 연결이 없을 때의 이 경우가 없다. 566행은 `end_recorded`의 몫만 덮는다.
   - 기대: 그 보장이 연결을 쥔 엔진이 살아 있는 동안만이라는 것이 글에 보인다. 판정 26절 (5)의 이름 붙은 한계와 같은 줄기다.

F8 [경미] `docs/interfaces/hbs_rpc.md:247`(계약 20 "받는 쪽 연결"), `crates/hbs_rpc/src/server.rs:32`.
   어긴 요구: 문서와 코드의 일치. 계약 31 절은 넓힌 앞 절의 문장을 제자리에서 고쳤다고 적는다(5행).
   실패 방식:
   - 이미 서빙 중인 프로세스에서 `serve_stdio(DevicePolicy { classify, reserve: 3 })`를 부르면 `NotInThisStage`가 온다. `reserve: 16`이면 `InvalidReserve`가 온다. `admit`가 `SERVING` 검사보다 앞이기 때문이다.
   - 247행은 "그 뒤의 호출은 첫 `Server`를 놓은 뒤에도 `AlreadyServing`이다"를 그대로 둔다.
   - 531행의 "이 거절은 다른 검사(실행 파일, 종료 정책)보다 먼저다"는 `AlreadyServing`과의 차례를 말하지 않는다. 그 차례는 코드 주석(`server.rs:29-30`)과 단위 시험에만 있다.
   - 기대: 문서가 `admit`와 `AlreadyServing`의 차례를 적는다.

F9 [경미] `crates/hbs_rpc/tests/contract.rs:21~46`, `:65`.
   어긴 요구: 수용 1("W-3 맞춤 밖에서는 고치지 않은 채", "고친 시험마다 어느 맞춤인지 보고서에 있다")과, 보고서의 "고친 시험은 위 W-3 리터럴뿐이다".
   실패 방식:
   - 기존 시험 `device_surface_keeps_the_contract_signatures_and_send_order` 안의 지역 함수 `classify`가 모듈 수준(65행)으로 옮겨졌다. 이것은 `reserve: 0` 리터럴 밖의 변경이다.
   - 동작과 단언은 같다. 그러나 보고서의 맞춤 목록에 없다.
   - 기대: 기존 시험의 변경은 W-3 리터럴뿐이다. 아니면 보고서가 이 변경을 맞춤과 함께 적는다.

## 계약의 문제
- **고아 어댑터의 자손(판정 26절 (5)).** F7은 글의 정확성이고, 한계 자체는 이것이다. 엔진이 죽은 뒤 `SafeOnEof` 자식의 자손은 아무도 핸들을 쥐지 않은 이름 없는 Job에 남는다. 어댑터가 EOF에 스스로 끝나도, `end_recorded`로 끝나도 남는다. 그래서 어댑터의 자손이 쥔 포트는 두 길 모두에서 남는다. 행 c의 G7 가짜(`! grip file` + `! linger`)는 뿌리 프로세스가 직접 파일을 쥐므로, 관문 시험이 이 자손 경우를 보지 않는다. S3-N6, S3-GATE, 32b가 판단한다.
- **`end_recorded`를 막는 기계 검사가 없다.**
  - `crates/hbs_rpc/src/lib.rs:40`이 `end_recorded`를 공개한다.
  - 정책상 `hbs_rpc`에 의존할 수 있는 크레이트(`hbs_knowledge_mcp`, `hbs_agent`, `hbs_adapter`, `hbs_engine_client`, `hbs_link`, `hbs_simhost`)는 모두 그것을 부를 수 있다. gate는 막지 않는다.
  - `layers.json`의 `knowledge` 규칙("no processes")은 `hbs_rpc`의 띄우는 입구(`LaunchSpec`, `run`, `connect`, `connect_device`)만 이름 대고, 끝내는 새 입구는 없다.
  - 문서는 부르는 자리를 "`hbs_cli`의 다음 시작 하나"(513행)로 적는다. 보고서는 `api` 규칙을 넓혀 달라고 요청하지 않았다.
  - 정책은 주도 세션의 몫이다. 판정 26절 (3)의 interfaces.md 4.10절 고침에는 `SafeOnEof`만 있다. 그 절의 "`Cooperative`는 이 계층의 어떤 경로로도 강제 종료되지 않는다"도 `end_recorded` 앞에서 고칠 문장이다(F6).
- **중첩 Job(판정 26절 (5)).** `containment()`는 바로 위 Job만 본다. 바깥 Job이 kill-on-close여도 `kill_on_close = Ok(false)`가 확인된 값으로 무장 기록과 `ux.md`의 낱말(행 g)에 간다. 문서는 가정 금지 563행에 이것을 적었다. S3-GATE가 이름 붙은 한계로 받지 않으면 정직성 규칙 2(모르는 것은 값)에 닿는다.
- **`KICK_SEND_SLOTS` = 8의 까닭.** 까닭은 "한 연결의 장비가 여덟까지"다. 그 상한은 어디에도 정해져 있지 않다(행 b 보고의 요청 6, 판정 26절 (6)).
- **시뮬레이터의 `initialize` 선언.** 설계 7장 62행은 어댑터가 `initialize`의 답에서 EOF 뒤 끝내는 기한과 지연 한도를 선언한다고 한다. 30.2절은 시뮬레이터가 `delay_ms`와 `grace_ms`의 어떤 `u64`도 받는다고 적는다. 그러나 시뮬레이터 쪽 선언은 적지 않는다. 33b나 S3-F1의 몫일 수 있다. 시뮬레이터에 그 선언이 필요한지는 확인하지 못했다.
- **33b의 철자.** 29.2절의 `<까닭 낱말>`과 30.4절의 멤버가 비어 있다. 33b의 철자가 이 가지에 없기 때문이고, 추측 금지 4와 5대로다(판정 26절 행 d (1)).
- **결함 코드의 자리.** `hbs_simhost`의 결함 코드는 제품 `hbs-sim.exe`가 링크하는 라이브러리에 있다(OD-44 (a)의 "같은 코드"). 지금은 `host`에서 닿는 길이 없다. 제품이 결함을 켤 수 없다는 보장은 그 사실과 `the_product_host_reads_no_fault_plan_beside_it`에 기댄다. 그 시험의 단언은 S3-F1 뒤에 바뀌어야 한다(F4).
- **`World::fault_ahead`는 인자를 보지 않고 늘 `None`이다.** 지금은 참이다. S3-F1이 `with_faults`를 채우면서 이것을 고치지 않으면 gate의 표지 훑기가 잡지 못한다. 잡는 것은 호스트 결함의 본문 시험뿐이다(판정 26절 행 d (5)가 S3-F1의 몫으로 넘겼다).

## 확인하지 못한 것
- cargo와 gate는 돌리지 않았다(지시대로). gate PASS와 변이 확인은 보고서의 말이다. 보고서가 적은 백업은 보지 않았다.
- 중첩 Job에서 `CREATE_BREAKAWAY_FROM_JOB`의 정확한 동작은 OS 문서로 대 보지 않았다. 바로 위 Job만 보는지, 사슬 전체가 허용해야 하는지, 바깥 Job을 물을 수 있는지가 그렇다. breakaway가 `ERROR_ACCESS_DENIED`로 거절된다는 것은 시험 코드를 읽어 확인했을 뿐이다.
- Step 0 3.1절의 추론(지금 켠 `windows` 기능으로 S3-N1 본문을 쓸 수 있다)은 바인딩 소스로 확인하지 않았다.
- 몇 가지는 보지 않았다.
  - `hbs.exe`가 시뮬레이터의 stderr 바이트를 자기 stderr로 옮기는지. F1과 F4의 사용자 쪽 영향이 여기에 달린다.
  - S3-F1이 EOF 줄을 더한 뒤 `hbs_cli`의 1·2단계 기준이 바뀌는 범위.
  - 제품 `hbs-sim.exe` 이미지에 링커가 닿을 수 없는 결함 코드를 남기는지. 제품 `main`에서 그 코드에 닿는 길이 없다는 것만 확인했다.
- 부록 3 1.4절, G 계획, decisions.md의 지정 절은 대조에 필요한 행만 읽었다.

REVIEW S3-C1 ca34f24dc9733c77c21bda061308418d9dd14b98 verdict=수정 필요
