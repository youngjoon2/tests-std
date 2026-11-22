# S3-C1 보고
- rev: 15 | package: S3-C1 | status: done
- branch: pkg/S3-C1 | commit: 22249b74a1842153e9179ce67b39aa934e9e26fb | gate: PASS

1부(행 b, c, d)와 그 수정 회차(판정 27절, `fix.md`)의 보고다. 커밋은 행 b `d74481b35ecd52b521c03c808aaec33c5ab2124d`, 행 c `3a220c67f67045419faa64d16bb6d8de0c2c4038`, 행 d `ca34f24dc9733c77c21bda061308418d9dd14b98`, 수정 회차 `22249b74a1842153e9179ce67b39aa934e9e26fb`다. 머리의 commit과 gate는 수정 회차의 것이다. 행 d가 이 파일을 처음 만들었고 수정 회차가 그 자리에서 고쳐 썼다: 각 절의 맨 앞에 수정 회차의 소절을 두고, 앞 행의 소절(행 d, 그리고 아래 행 b와 c의 보고)은 지우지 않았다. 앞 소절의 글 가운데 수정 회차가 바꾼 것에는 그렇다고 적었다. 2부(행 g)는 이 실행에 없다(판정 22절).

## 변경 요약

### 수정 회차(판정 27절)

**커밋.** `22249b74a1842153e9179ce67b39aa934e9e26fb`(가지 `pkg/S3-C1`, 부모는 행 d의 `ca34f24dc9733c77c21bda061308418d9dd14b98`)
- 메시지: "S3-C1: 1부 수정 회차(판정 27절): 부모를 잃으면 EOF든 쓰기 실패든 안전 계획, 빈 계획의 장치도 이름으로, 일지의 거짓 통과 없음, 문서 맞춤". 귀속 줄로 끝난다.
- 이 커밋의 트리에서 핵심 gate가 PASS다. 작업 트리는 깨끗하다. 보고한 커밋은 다시 쓰지 않았다.

**고친 파일(크레이트마다).**
- `hbs_simhost`
  - `src/serve.rs`: 끝의 갈래 `Ended`.
  - `src/lib.rs`: 그 갈래의 `match`, 머리 글.
  - `src/faults.rs`: 문서 줄 둘.
  - `tests/faults/mod.rs`: 시험 둘을 더하고, 하나를 고치고, 하나를 지웠다.
  - `tests/hbs_simhost.rs`: 모듈 목록의 글.
- `hbs_rpc`의 `src/server.rs`: `serve_stdio`의 문서 주석. 단위 시험 하나에 단언을 더했다.
- 문서: `docs/interfaces/hbs_sim.md`, `docs/interfaces/hbs_rpc.md`.
- 매니페스트, `Cargo.lock`, `tools/`, `fixtures/`, 다른 계약 문서는 그대로다. 범위 밖 경로는 없다(gate의 paths 단계).

**결함마다 한 일.**

- **F1 [주요, 안전]: 고침.**
  - **규칙(`hbs_sim.md` 29.1절).** 서빙이 `shutdown` 없이 끝나면 같은 안전 계획을 지령하고, 같은 줄(29.2절)과 일지를 쓴다. 그런 끝은 두 길이다.
    - stdin이 끝남(credit을 기다리던 중 포함).
    - 전송이 끊김: 답이나 스트림 메시지의 쓰기 실패, H51, stdin 읽기 실패, 받는 큐의 넘침, H28의 넘침, `Ended` 없는 끝.
    - 전송 실패는 그 뒤에 24절의 자기 한 줄과 코드 1로 끝난다.
    - 그래서 결과가 엔진이 죽은 순간(요청을 쓴 직후, 답을 읽은 뒤, credit을 기다리던 스트림 중)에 갈리지 않는다.
  - **전송 실패를 모두 넣은 까닭.** 전송 실패 가운데 "부모를 잃은 것"만 골라내지 않았다. 어느 실패든 그 뒤로는 그 연결로 안전화 요청을 받을 수 없다. 그러니 안전 계획을 하는 쪽이 fail-closed다(HB-16: 모든 종료 경로가 안전 계획을 실행한다).
  - **같은 뜻으로 고친 자리(`hbs_sim.md`).**
    - 29절: 제목과 머리. 29.1절의 언제, 까닭, 그 앞의 요청, 하지 않을 때, 끝의 코드.
    - 29.2절: 두 길의 줄이 바이트로 같음, `end`와 전송 실패 줄의 차례, `eof-safe` 철자를 두 길에 그대로 쓰는 까닭.
    - 29.3절, 30.1절, 31.1절 보장 4, 31.2절 두 줄, 31.4절 F7(근거를 고쳐 적음).
    - 앞 절: 머리, 17절 상태 줄, 23절의 "전송 실패"와 "끝날 때의 안전 계획", 25절 가정 금지, 27절 표, 28.1절 표, 28.4절 표.
  - **골격도 같은 규칙을 말한다.**
    - `serve::serve`가 `Result<Ended, TransportFailure>`를 돌려주고 `Ended::{Shutdown, InputEnd}`를 가른다. 전에는 `shutdown`과 stdin의 끝이 같은 `Ok(())`였다.
    - `lib.rs`의 `serve_session`이 `shutdown`과 "`shutdown` 없는 끝" 둘(stdin의 끝, 전송 실패)을 한 `match`에서 가른다. 주석이 그 두 갈래를 S3-F1이 안전 계획을 넣을 자리로 적는다. 머리 글도 같은 규칙과 박아 둔 답을 적는다.
    - 동작(종료 코드, stdout, stderr)은 바뀌지 않았다. 두 길 모두 23절의 박아 둔 답이다(W-2 (a)).
  - **새 시험** `faults::the_end_of_stdin_and_a_broken_transport_end_alike_for_the_safe_plan`.
    - 세 세션 모두 `a_pass`의 첫 요청 여섯으로 시작한다(`d1`에 계획 `off`를 저장하고 `on`). 그 뒤가 갈린다.
      - (가) stdin이 끝난다.
      - (나) `id`가 줄을 줄 한도까지 채운 `setpoint` 읽기. 답이 줄 한도를 넘어 쓸 수 없다(전송 실패).
      - (다) 전송이 받는 줄보다 긴 줄. stdin을 읽을 수 없다(전송 실패).
    - 단언:
      - 세 세션의 stdout은 첫 답 여섯이다. 29.2절의 줄은 셋이 같다.
      - (가)는 코드 0이고 그 밖의 줄이 없다.
      - (나)와 (다)는 코드 1이다. stderr의 마지막 줄이 전송 실패의 한 줄이고 29.2절의 줄은 그 바로 앞이다.
      - 그 밖의 줄의 수는 (나)가 1, (다)가 2다(20절의 `Fault` 줄과 전송 실패의 줄).
      - 박아 둔 단언: 이 단계에는 29.2절의 줄이 없다.
    - S3-F1 뒤에 보는 것은 31.3절 S3-F1 목록 5에 적었다. 세 세션 모두 `d1`의 항목 `off`의 줄과 `end`이고 서로 바이트로 같다. 나머지 단언은 그대로다. 같은 목록 5에 전송 실패의 두 사례(답을 쓰지 못함, stdin을 읽지 못함)를 S3-F1의 몫으로 더했다.
  - **이 시험이 보지 못하는 길.**
    - 시험이 일으키는 쓰기 실패는 `hbs_rpc`가 줄 한도를 넘는 답을 큐에 넣지 않는 것(`respond`의 오류)이다.
    - 엔진이 죽어 생기는 쓰기 실패(`Receipt`의 오류, 읽을 쪽이 없는 파이프)는 이 단계의 시험 수단으로 일으킬 수 없다. `run_bounded`는 stdout을 끝까지 읽고, `hbs_rpc`의 연결에는 읽는 쪽만 닫는 표면이 없다.
    - 두 오류는 `serve.rs`의 `answer`에서 같은 `TransportFailure`가 되고 같은 갈래로 간다(아래 "리드에게 요청"의 수정 회차 2).
  - **지운 시험.** 행 d의 `faults::until_s3_f1_the_end_of_stdin_after_a_stored_plan_ends_with_0_and_writes_nothing_more`. 같은 세션과 단언이 위 시험의 (가)다.
- **F2 [주요]: 고침.**
  - 29.2절에 줄 `hbs-sim: eof-safe <장치> empty plan`을 더했다.
    - `no plan`(계획을 저장하지 않은 장치)과 함께, 열려 있고 지령할 항목이 없는 장치마다 한 줄이다. 장치를 연 차례로 항목 줄 앞에 온다.
    - 그래서 그 장치가 이름으로 불리고, 장치를 하나도 열지 않은 세션(`end` 한 줄)과 갈린다(정직성 6, 관문 G1, I12).
    - 29.1절의 "무엇을"과 31.4절 F6을 같이 고쳤다.
  - 새 시험 `faults::open_devices_with_nothing_to_command_at_the_end_of_stdin`.
    - stdin이 끝나는 세 세션: `initialize`만, `d1`을 열고 계획 없음, `d1`에 빈 계획(답 `stored` 1).
    - 셋 다 코드 0이고 답이 대화록대로다. 박아 둔 단언: stderr가 빈다.
    - S3-F1 뒤의 줄은 31.3절 S3-F1 목록 5에 적었다. 차례로 `end` 한 줄, `d1 no plan`과 `end`, `d1 empty plan`과 `end`다.
- **F3: 고침.** 일지의 규칙을 fail-closed로 다시 썼다. 고친 자리는 29.2절의 "옆 일지", 28.6절의 새 걸음 10a, 31.1절 보장 5, 31.2절, 31.3절 S3-F1 목록 4와 5, 31.4절 F12다.
  - **만들기.**
    - 시작의 10a(19절의 10 다음, 서빙 전)에서 새 파일로 만든다.
    - 그 자리에 파일이 이미 있으면 만들지 않는다. 그 파일을 비우거나 그 뒤에 쓰지 않고, 서빙하지 않는다. 만들지 못해도 같다(시작 실패, 코드 2, 일지의 경로와 까닭을 적은 stderr 한 줄).
    - 그래서 시작 때 일지를 만들지 못하면 서빙하지 않는다. 이것이 F3의 물음에 대한 문서의 답이다.
  - **쓰기.** 줄마다 쓰고 비운다. 한 번 실패하면 stderr에 한 줄을 쓰고 그 뒤로는 일지에 쓰지 않는다. 안전 계획은 끝까지 한다. 그래서 `end`가 있으면 그 앞의 줄도 모두 있다.
  - **읽기.** 시험은 띄우기 전에 그 자리에 일지가 없게 한다(다시 띄우면 지우고, 지워졌는지 본다). 그 전제에서 일지만 읽는 시험이 읽는 것은 둘뿐이다.
    - 일지가 없으면 서빙하지 않았다.
    - 마지막 줄이 `end`이면 끝까지 했고 줄이 모두 있다.
    - 빈 일지나 `end` 없는 일지는 "모른다"이다. "안전 계획을 하지 않았다"는 일지로 읽지 않고 stderr와 종료 코드로 본다.
  - **본문과 시험은 S3-F1이다.** 이 단계의 결함 시뮬레이터는 9b의 표지에서 끝나 10a에 닿지 않는다. 31.3절 목록 5에 그 시험을 적었다: 자리에 파일이 있으면 코드 2이고 그 파일의 바이트가 그대로다. 기존 시험 `the_fault_simulator_ends_before_serving_with_the_stage_stub`이 이 단계에 일지가 없음을 본다.
- **F4: 고침.** `faults::the_product_host_reads_no_fault_plan_beside_it`를 바꿨다.
  - 계획 옆에 놓은 제품과 계획 없이 놓은 같은 제품의 `Bounded`(종료 코드, stdout, stderr)가 바이트로 같고, 답이 `a_pass`의 첫 여섯이다.
  - stderr가 빈다는 단언을 뺐다. 그래서 S3-F1이 29절을 채운 뒤에도 고치지 않고 선다. 31.3절의 이 행 시험 설명과 S3-F1 목록 6을 그렇게 고쳤다.
  - 같은 목록 5에 한 줄을 더했다: 1·2단계 시험 가운데 stdin의 끝이나 전송 실패로 끝나는 세션의 stderr를 단언하는 것은 S3-F1이 29.2절의 줄을 받게 고친다(W-2 (a)). `shutdown`으로 끝나는 세션의 시험은 그대로다.
- **F5: 고침.**
  - 17절의 "하지 않는 일"과 25절 보장 6에, 그것이 제품 `hbs-sim.exe`의 말이라고 적었다.
  - 결함 시뮬레이터는 파일 둘만 다르다고 적었다: 옆 계획을 읽고, 옆 일지 하나를 쓴다.
  - `crates/hbs_simhost/src/lib.rs` 머리에 같은 예외를 더했다.
- **F6: 고침.**
  - `hbs_rpc.md` 계약 31 절에 단락 "`end_recorded`의 대상 (HB-1)"을 더했다.
    - 대상은 `SafeOnEof`로 띄운 프로세스(어댑터, 시뮬레이터 호스트)의 기록된 신원뿐이다.
    - `Cooperative`로 띄운 엔진의 신원을 주지 않는 것이 호출자의 의무다. 엔진 자신의 `own_stamp()`와 계약 51 잠금 소유자의 엔진 신원도 그렇다.
    - 이 함수는 띄울 때의 정책을 모르므로 막지 못한다.
  - `interfaces.md` 4.10절의 문장은 이 함수 앞에서 그 의무로 선다고 적었다. 그 절의 고침과 `api` 규칙은 병합 때 주도 세션의 몫으로 가리켰다(판정 27절).
  - 공개 표면 표의 `pid()` 줄, 부르는 자리의 줄, 가정 금지에 한 줄씩 더했다.
- **F7: 고침.**
  - 종료 정책 표의 `SafeOnEof` "자식의 정상 종료" 칸과 "종료 정책 `SafeOnEof`"의 줄에 조건을 적었다: 연결을 쥔 엔진이 살아 연결을 쥐고 있는 동안이다.
  - 연결을 놓았거나 엔진이 죽은 뒤에 자식이 끝나면 남은 자손을 아무것도 끝내지 않는다. 그 Job은 kill-on-close가 없고 핸들을 쥔 쪽이 없으며, `end_recorded`도 기록된 프로세스 하나만 끝낸다.
  - 이것을 가정 금지에 이름 붙은 한계로 적었다. 받을지는 S3-N6, S3-GATE(G7), 32b가 판단한다고 가리켰다(판정 26절 행 b (5)).
- **F8: 고침.**
  - 계약 20의 "받는 쪽 연결" 첫 줄이 코드의 차례를 적는다.
    - 정책의 `reserve`를 먼저 본다. 받아들이지 않으면 한 번만 성공하는 표시를 보지도 쓰지도 않고 거절한다.
    - 그다음 표시를 본다. 받아들이는 정책만 `AlreadyServing`이다.
    - 그래서 이미 서빙하는 프로세스에서도 받아들이지 않는 `reserve`에는 그 거절이 온다.
  - 계약 31의 거절 규칙 줄도 그 차례를 적는다. `server.rs`의 `serve_stdio` 문서 주석도 같은 차례로 고쳤다(코드는 그대로).
  - 그 차례를 보는 단언을 행 b의 단위 시험 `server::tests::a_reserve_above_zero_is_refused_before_this_process_s_stdio_is_taken`에 더했다. 표시를 손으로 세운 프로세스에서 `reserve` 1은 `NotInThisStage`, 16은 `InvalidReserve`, 0은 `AlreadyServing`이다. 문서의 "시험"에도 적었다.
- **F9: 보고로 닫음(되돌리지 않음).** 행 b는 기존 시험 `tests/contract.rs`의 `device_surface_keeps_the_contract_signatures_and_send_order`에서 W-3 리터럴 `reserve: 0`(행 b의 W-3 표에 있음) 말고도 두 곳을 고쳤다.
  - 그 시험 안의 지역 함수 `classify`를 같은 본문 그대로 모듈 수준(같은 파일 65행)으로 옮겼다.
  - 그 자리의 주석에 "A reserve of zero is the receive rule of contract 20 (contract 31)"을 더했다.
  - 까닭: 같은 파일의 새 계약 31 시험 `a_device_reserve_is_refused_before_any_launch_step_and_zero_launches_as_before`(121행, 151행)가 같은 분류표를 쓴다. 되돌리면 같은 함수가 둘이 된다(AGENTS 10절의 중복).
  - 그 시험의 단언, 입력, 동작은 바뀌지 않았다. W-3 맞춤(`DevicePolicy` 리터럴)과 함께 한 옮김이다.

**새 시험과 고친 시험이 잡는 변이.**
- 변이마다 넣어 보고 되돌렸다. 되돌린 파일의 해시가 백업과 같은지 보고 수정 시각을 새로 한 뒤 시험과 gate를 다시 돌렸다.
- 백업과 로그는 `D:\hbstudio-wt\n1\target\s3c1fix\mut\`에 있다.

| 변이 | 실패한 시험 |
|---|---|
| M1: `lib.rs`가 전송 실패를 깨끗한 끝(코드 0)으로 | `the_end_of_stdin_and_a_broken_transport_end_alike_for_the_safe_plan`(코드) |
| M2: stdin의 끝에서만 `hbs-sim: eof-safe end`를 씀 | 위 시험(박아 둔 단언), `open_devices_with_nothing_to_command_at_the_end_of_stdin` |
| M2b: M2에 더해 위 시험의 박아 둔 단언을 뺌(S3-F1이 EOF 길만 채운 경우) | 위 시험의 "the same safe plan as at the end of stdin"(전송 실패의 줄이 stdin의 끝과 다름) |
| M3: `session.rs`가 항목이 없는 계획을 거부 | `open_devices_with_nothing_to_command_at_the_end_of_stdin` |
| M4: 제품 `host`가 옆에 계획이 있으면 stderr에 한 줄 | `the_product_host_reads_no_fault_plan_beside_it`(계획 없는 같은 배치와 다름) |
| M5: `serve_stdio`가 `admit`를 한 번만 성공하는 표시 뒤에 봄 | `a_reserve_above_zero_is_refused_before_this_process_s_stdio_is_taken`의 더한 단언(`AlreadyServing`이 옴). 앞의 단언은 이 변이에서 통과했다 |

### d

**커밋.** `ca34f24dc9733c77c21bda061308418d9dd14b98`
- 메시지: "S3-C1: 행 d: 계약 24·44 넓힘(hbs_sim 결함 표면 골격, hbs_simhost 결함 적용 골격과 시험 전용 실행 파일, hbs_sim.md)"
- 작업 트리는 깨끗하다.

**크레이트별로 고친 파일.**
- `hbs_sim`
  - `src/fault.rs`(새): `FaultPlan`, `Fault`, `FaultAt`, `FaultKind`.
  - `src/world.rs`: `World::with_faults`(단계 표지), `World::fault_ahead`, `pub const MAX_ACTIVATIONS`.
  - `src/error.rs`: `SimError::DuplicateFault(FaultAt)`, `SimError::NotInThisStage`.
  - `src/reply.rs`: `TwinReply::Refused { detail }`.
  - `src/lib.rs`: 내보내기와 문서.
  - 시험: `tests/faults/mod.rs`(새), `tests/activations/mod.rs`(시험 하나 더함), `tests/surface/mod.rs`(W-3), `tests/hbs_sim.rs`.
- `hbs_simhost`
  - `src/lib.rs`(새): 지난 `main.rs`의 본문을 옮겼다. `host`와 `fault_host`가 여기 있다.
  - `src/main.rs`, `src/bin/hbs-sim-faults/main.rs`: 몇 줄로 줄였다.
  - `src/faults.rs`(새): 옆 파일의 이름, 계획 읽기, 적용의 골격.
  - `src/text.rs`(W-3).
  - 시험: `tests/faults/mod.rs`(새), `tests/hbs_simhost.rs`.
- `docs/interfaces/hbs_sim.md`
  - 새 28~31절.
  - 머리: 규칙 6을 ADR 0032 O로 읽음, 상태.
  - 8절, 9절 1, 10절, 11절 표.
  - 17절 머리(크레이트 줄, 상태)와 표의 종료 정책 줄.
  - 20절의 연결 줄(1028행): `DevicePolicy { classify, reserve: 0 }`.
  - 23절의 "끝날 때의 안전 계획"과 "종료 정책", 25절의 가정 금지, 27절 표.
- 매니페스트, `Cargo.lock`, `tools/`, `fixtures/`, 다른 계약 문서는 그대로다.

**한 일.**
- **순수 부분.**
  - 결함 계획의 갈래는 다섯이다: 세계의 거부, 한계 위반 값, 무응답, 늦은 응답, 종료.
  - `with_faults`는 단계 표지다.
  - `fault_ahead`는 진짜 본문이다. `World::new`가 지은 세계에는 계획이 없으므로 언제나 `None`이다.
  - 결함의 거부 답 `TwinReply::Refused`를 더했다. 결함의 거부는 장비의 거부(`outcome rejected`)이고, 정격의 거부와 갈래를 나눈다.
  - 한 호출에 두 결함이 있으면 `DuplicateFault`로 거부한다.
  - H44를 위해 `MAX_ACTIVATIONS`를 공개했다. 값은 10 000 그대로다.
- **호스트 부분.**
  - 두 실행 파일이 라이브러리 하나를 쓴다. `#[path]`, `include!`, 매니페스트 변경 없이 cargo가 `src/lib.rs`를 찾는다.
  - 제품 `hbs-sim.exe`의 동작은 같다.
  - `hbs-sim-faults.exe`의 차례: 제품의 시작 → 자기 경로(`current_exe`)와 옆의 `<자기 경로>.faults` 읽기 → 계획 적용. 계획 적용이 단계 표지다: 코드 2, stdout 없음, stderr 한 줄 "the fault plan is not applied: … not in this stage …".

**W-3 맞춤.**
- `crates/hbs_simhost/src/text.rs`의 `sim_error`: 빠짐없는 `match`에 `DuplicateFault`, `NotInThisStage` 두 갈래의 글을 더했다.
- `crates/hbs_sim/tests/surface/mod.rs`의 `the_error_variants_are_those_of_the_document`: 갈래 목록, `match`, 철자에 두 갈래를 더했다(`use`에 `NonZeroU32`, `FaultAt`).
- 그 밖의 1·2단계 시험은 고치지 않았다.
- `TwinReply`와 `FaultKind`는 `#[non_exhaustive]`다. `session.rs`와 `hbs_engine` 시험은 `_` 갈래를 둔다.

**단계 표지의 자리.**

| 자리 | 표지 | 그것을 보는 시험 | 채울 꾸러미 |
|---|---|---|---|
| `hbs_sim::World::with_faults` | `SimError::NotInThisStage` | `faults::building_a_world_with_a_fault_plan_is_the_stage_stub` | S3-F1 |
| `hbs_simhost` `faults::apply` | `FaultStartError::NotInThisStage`(코드 2, stderr "not in this stage") | `faults::the_fault_simulator_ends_before_serving_with_the_stage_stub`(감독기 아래 프로세스 시험) | S3-F1 |

박아 둔 답(W-2 (a), 표지 아님, 모두 S3-F1):
- EOF에 0으로 끝남. 시험은 `faults::until_s3_f1_the_end_of_stdin_after_a_stored_plan_ends_with_0_and_writes_nothing_more`다. 수정 회차가 그 시험을 지우고, 전송 실패의 길까지 보는 `faults::the_end_of_stdin_and_a_broken_transport_end_alike_for_the_safe_plan`과 `faults::open_devices_with_nothing_to_command_at_the_end_of_stdin`으로 바꿨다(위 수정 회차의 F1, F2).
- 0이 아닌 `delay_ms`·`grace_ms`의 `rejected`.
- `device.cancel`의 알림 줄.
- H49의 stderr 줄.

**이름의 짝(계획의 가칭 대비).**
- 같다: `FaultPlan`, `Fault`, `FaultAt{role, member, occurrence}`, `FaultKind{Reject{detail}, OutOfLimit{field, value}, NoReply, LateReply, Exit{code}}`, `with_faults`, `hbs-sim-faults`(S3-C0의 이름).
- 다르다: `occurrence`는 `NonZeroU32`다(계획은 `u32`).
- 더했다:
  - `World::fault_ahead(&self, role, member) -> Option<&FaultKind>`: 호스트 몫을 아는 길. 호출 수를 세계 한 곳에서 센다.
  - `TwinReply::Refused{detail}`, `SimError::DuplicateFault(FaultAt)`, `MAX_ACTIVATIONS`.
  - `hbs_simhost::{host, fault_host, FAULTS_SUFFIX = ".faults", JOURNAL_SUFFIX = ".journal", faults_path, journal_path}`.

**꼴.**
- **결함 계획 파일**(`<경로>.faults`, UTF-8 TOML, 문서 28.6절)
  - 맨 위 `schema = 1`.
  - `[[fault]]`마다 `role`, `member`, `occurrence`(1 이상), `kind`(`reject`, `out_of_limit`, `no_reply`, `late_reply`, `exit`)와 그 갈래의 키(`detail` / `field`·`value` / `code` 0~255).
  - 모르는 키와 빠진 키는 시작 실패다.
  - 키는 `wire-fields.txt`와 겹치지 않는다.
- **EOF 줄**(29.2절)
  - `hbs-sim: eof-safe <장치> no plan`
  - `… <장치> <차례> <동작> commanded[; <읽기>: <필드>=<값>, …]`
  - `… commanded; <읽기>: not read (<까닭>)`
  - `… not commanded (<까닭 낱말>): <까닭>`
  - `hbs-sim: eof-safe end`
- **옆 일지**(`<경로>.journal`): stderr와 같은 줄을 같은 차례로 쓴다. 서빙을 시작할 때 비운 채로 만든다. 수정 회차가 바꿨다: 시작의 10a에서 새 파일로 만들고 이미 있으면 서빙하지 않는다. 줄 `empty plan`도 더했다(위 수정 회차의 F2, F3).

**계획과 달라진 곳과 이유.** 문서 31.4절 F1~F11에 있다. 요지:
- F2: `fault_ahead`와 `Refused`를 더했다. 이것이 없으면 S3-F1이 공개 표면을 넓혀야 한다.
- F8: 지연과 유예가 있는 안전 계획을 받는다(30.2절). 계획의 "시작 지연의 차례"가 이것을 전제한다.
- F7: 전송 실패(코드 1) 때는 EOF의 안전 계획을 하지 않는다. 수정 회차가 바꿨다: 전송 실패에도 같은 안전 계획을 한다(위 수정 회차의 F1).
- F11: 결함 시뮬레이터는 제품의 시작 뒤에 자기 경로와 계획을 본다.
- `device.kick`과 `device.health`는 정하지 않았다(요청 2).
- 벡터 시험은 자리만 적었다(요청 3).

**추측 금지 항목.**
- 2: `fault_ahead`는 `Option`을 돌려주며 표지가 아니다. 이 단계의 모든 세계에서 `None`이 참인 답이다. 표지는 `with_faults` 하나다.
- 3: 매니페스트를 바꾸지 않았다.
- 4와 5: 33b의 철자(`device.cancel`의 멤버, `device.safe` 답의 까닭 멤버와 그 낱말)를 짓지 않았다. EOF 줄의 `<까닭 낱말>`은 빈 자리로 남겼다(요청 1).
- 6: TOML로 정했다. wire 훑기를 통과했다.
- 13: 하류는 깨지지 않았다(`hbs_engine`, `hbs_cli` 통과).
- 14: S3-C0이 정한 이름을 쓰고, 라이브러리로 코드를 나눴다.

**변이 확인.**
- `with_faults`를 `Ok(self)`로 바꾸면 `building_a_world_with_a_fault_plan_is_the_stage_stub`가 실패했다.
- `apply`를 `Ok(session)`로 바꾸면 `the_fault_simulator_ends_before_serving_with_the_stage_stub`가 실패했다(코드 0).
- 백업은 `D:\hbstudio-wt\n1\target\s3c1d-mut\`에 있다.
- 첫 gate는 실패했다. 백업에서 되돌린 파일의 수정 시각이 옛 값이라 cargo가 변이된 빌드를 그대로 썼기 때문이다. 두 파일의 시각을 새로 하고 gate를 다시 돌려 통과했다.
- 그 뒤 `fault_host`의 순서를 문서 28.6절의 9a에 맞췄다: `current_exe`를 제품 시작 뒤로 옮기고 문서 한 줄을 고쳤다. gate를 다시 돌려 통과했고, 그 트리 그대로 커밋했다.

## 수용 기준별 근거

### 수정 회차(판정 27절)

수정 회차가 바꾼 것만 적는다. 그 밖의 대조는 아래 행 d의 소절 그대로다.
- **1.** 수정 회차의 커밋에서 핵심 gate가 PASS다. 이 회차는 1·2단계 시험을 고치지 않았다. 고친 시험은 이 꾸러미의 것뿐이다.
  - 행 d의 `the_product_host_reads_no_fault_plan_beside_it`(F4).
  - 지운 `until_s3_f1_the_end_of_stdin_after_a_stored_plan_ends_with_0_and_writes_nothing_more`. F1의 새 시험의 (가)가 같은 세션과 단언이다.
  - 행 b의 단위 시험에 더한 단언(F8).
  - 행 b의 `classify` 옮김은 위 F9에 맞춤과 함께 적었다.
- **2.** 더한 `NotInThisStage`는 없다(gate가 센 수는 54에서 55다. 늘어난 하나는 F8 단언의 `ErrorKind::NotInThisStage`로, 시험 안의 기대값이다). 박아 둔 답의 시험은 하나에서 둘이 되었다. 둘 다 31.3절에 S3-F1의 본문 단언이 적혀 있다.
- **6.** `hbs_rpc.md`가 HB-1의 `end_recorded` 대상(F6), `SafeOnEof`의 조건과 이름 붙은 한계(F7), `admit`와 `AlreadyServing`의 차례(F8)를 적는다.
- **10.** 제품 `hbs-sim.exe`의 동작(종료 코드, stdout, stderr)은 바뀌지 않았다. `serve`의 반환 꼴만 바뀌었다. 제품이 옆 계획을 읽지 않는다는 것은 이제 계획 없는 같은 배치와의 바이트 비교로 본다(F4).
- **11.** 29절이 두 길(stdin의 끝, 전송 실패), `empty plan`, 일지의 fail-closed 규칙을 적는다(F1, F2, F3). 일지의 키와 줄 철자는 `wire-fields.txt`와 겹치지 않는다(gate의 scans 단계).
- **12.** 17절과 25절 보장 6이 제품 호스트의 말임과 결함 시뮬레이터의 예외를 적는다(F5).

### d

1부의 수용 대조(1~12)다.

**1.** 행 d의 커밋에서 핵심 gate가 PASS다. `crate` 항목 여섯이 모두 돌았다.
- 행 b, c의 gate는 각 행의 보고에 있다.
- 고친 기존 시험:
  - 행 b(`reserve: 0` 리터럴): `hbs_rpc`의 `tests/contract.rs`, `tests/support/mod.rs`, `tests/support/peer.rs`, `tests/transport/device.rs`. `hbs_simhost`의 `tests/support/mod.rs`, `tests/support/sessions.rs`.
  - 행 d(`SimError`의 빠짐없는 `match`): 위 "W-3 맞춤"의 두 파일.

**2.** 이 꾸러미가 더한 `NotInThisStage`의 자리, 시험, 채울 꾸러미.
- 행 b(`hbs_rpc.md` "이 단계의 상태"에 적힘, 채움 S3-N1)
  - 자리: `SafeOnEof` 띄우기, `containment`, `own_stamp`, `stamp`, `end_recorded`, `reserve` 1~15, `Lane::Kick` 보내기.
  - 시험: `a_safe_on_eof_launch_is_the_stage_marker_before_any_launch_step`, `a_device_reserve_is_refused_before_any_launch_step_and_zero_launches_as_before`, `the_job_check_and_this_process_s_stamp_are_the_stage_marker_not_an_unknown_answer`, `contract_31_stubs_on_a_live_connection_write_nothing_and_end_nothing`, `a_reserve_above_zero_is_refused_before_this_process_s_stdio_is_taken`.
- 행 c: 없다. `hbs_testkit`은 panic으로 알리고, 새 지시는 대본 오류로 남는다.
- 행 d: 위 표의 두 자리(채움 S3-F1).
- 행 d가 진짜로 둔 것의 시험:
  - `fault_ahead`: `a_world_built_by_new_has_no_fault_ahead_of_any_call`
  - `MAX_ACTIVATIONS`: `the_exported_bound_is_the_bound_one_advance_passes`
  - 옆 파일 이름: `the_files_beside_the_fault_simulator_have_the_names_of_the_document`
  - 계획 읽기: `without_its_plan_the_fault_simulator_names_the_plan_file_and_does_not_serve`
  - 시작 순서: `the_fault_simulator_starts_as_the_product_host_before_its_plan`

**3.** gate의 paths 단계에서 41개 경로가 모두 범위 안이다. 행 d의 시험은 COM, HID, DLL, 네트워크, TCP를 쓰지 않고 `%LOCALAPPDATA%`에 닿지 않는다. 시험은 감독기 case 폴더(`target\testkit\`)에 복사하고 쓴다.

**4.** 행 b의 공개 표면과 2의 시험이 근거다.
- 표지는 실행 파일 검사보다 앞서므로, 표지를 받은 부름은 아무것도 띄우지 않는다. 같은 입력의 다른 정책은 `MissingExecutable`이다.
- 살아 있는 연결에서는 표지가 아무것도 쓰거나 끝내지 않는다.
- `containment`의 표지는 종류 `NotInThisStage`이고, `OperatingSystem`과 갈린다.

**5.** 행 b.
- `reserve` 0은 계약 20 규칙 그대로다. `hbs_rpc`, `hbs_simhost`, `hbs_cli`의 1·2단계 시험이 리터럴 맞춤 말고는 그대로 통과했다.
- `KICK_SEND_SLOTS` = 8이다. 값과 까닭은 `hbs_rpc.md` "고정 한도"에 있다. 시험은 `contract_31_surface_keeps_its_signatures_and_the_kick_lane_s_place`다.

**6.** 행 b의 `hbs_rpc.md` 새 절이 1~8과 단계 상태를 적는다.
- 231행의 리터럴은 새 모양과 맞다.
- `crates/hbs_rpc/Cargo.toml`은 그대로다.

**7.** 행 c의 `hbs_testkit.md` 12절과 9절 표.
- 루프백 상대의 줄을 이 단계로 옮겼다. 가짜 GDB 상대와 대역 DLL은 5단계 그대로다.
- breakaway 보장의 시험: `a_worker_cannot_start_a_process_outside_the_supervisor_s_job`, `a_program_run_bounded_starts_cannot_start_a_process_outside_its_job`.

**8.** 행 c.
- `DIRECTIVE_*` 상수가 문서의 철자와 같다(`the_stage_3_directive_spellings_are_the_contract_s`).
- 지시마다 대본 오류와 `EXIT_SETUP`을 보는 시험이 있다(`a_stall_end_directive_is_a_script_error_on_its_line` 외 여섯).

**9.** 행 d.
- 결함 계획의 표면과 `with_faults`의 표지가 있다.
- 결함 시뮬레이터의 표지는 감독기 아래 프로세스 시험이 코드 2와 stderr로 본다.
- `FaultKind`의 `#[non_exhaustive]`는 문서 시험(`compile_fail`)이 본다.

**10.** 행 d.
- 제품은 같은 코드를 `host`로 쓴다.
- EOF에 0으로 끝나는 박아 둔 답이 남는다.
- 제품은 옆에 계획이 있어도 읽지 않는다(`the_product_host_reads_no_fault_plan_beside_it`).
- `hbs_sim`, `hbs_simhost`, `hbs_engine`, `hbs_cli`의 1·2단계 시험이 그대로 통과했다.

**11.** `hbs_sim.md`의 각 항목 자리.
- 여섯 갈래와 관찰, 늦은 응답의 사건 정의: 28.4절
- 결함을 켜는 길: 28.5절
- 결함 계획 파일의 꼴과 W-7: 28.6절
- EOF의 안전 계획과 줄의 꼴: 29.1~29.2절
- 막힌 호출, 굽기 중의 EOF, `grace_ms`: 29.3절
- 종료 정책: 30.1절
- `device.cancel`: 30.3절
- 지령되지 않은 항목의 까닭 멤버: 30.4절
- H44: 30.5절
- 바이트 없는 벡터의 자리: 30.6절
- 결정성: 28.9절

**12.** 행 d.
- 머리와 17절 머리가 규칙 6을 ADR 0032 O의 뜻으로 적는다.
- 1028행이 `reserve: 0`을 싣는다.
- 17절 표, 23절, 27절이 ADR 0032 E를 따르고 32b를 가리킨다.
- 17절이 시험 전용 실행 파일을 적고, 그것이 제품 설치 배치에 들지 않는다고 적는다.

## 설계 결정과 이유

### 수정 회차(판정 27절)

- **전송 실패 모두에 안전 계획(31.4절 F7).** 부모를 잃은 실패만 골라내지 않는다. 어느 전송 실패든 그 뒤로 안전화 요청을 받을 수 없으므로 fail-closed다(HB-16). 1·2단계 전송 실패 길의 코드 1과 한 줄은 그대로이고, 그 앞에 29.2절의 줄이 더해진다(W-2 (a)).
- **줄의 차례.** 29.2절의 줄을 쓰고 `end`, 그다음 24절의 끝날 때의 한 줄이다. 그래서 "끝날 때의 한 줄"이 여전히 stderr의 마지막이고, `end`가 일지의 마지막이다. 코드에서는 `finish`가 그 한 줄을 쓰는 자리 그대로다: S3-F1이 `serve_session`의 두 갈래에서 안전 계획을 하면 그 차례가 된다.
- **`eof-safe` 철자를 두 길에 그대로 쓴다.** 두 길의 줄이 바이트로 같아야 하기 때문이다. 어느 길로 끝났는지는 종료 코드와 전송 실패의 한 줄이 말한다.
- **일지(31.4절 F12).** 있는 파일을 비우는 대신 서빙하지 않는다: 비우기가 실패해도 앞 실행의 `end`가 이번 실행의 것으로 읽히지 않는다. 쓰기가 실패하면 그 뒤로 쓰지 않는다: 빠진 줄 뒤의 `end`가 거짓 통과가 되지 않는다. "하지 않았다"는 일지로 읽지 않는다. 쓰기가 실패한 실행의 일지도 비거나 `end` 없이 끝날 수 있기 때문이다.
- **쓰기 실패를 일으키는 법.** 줄 한도를 넘는 답으로 일으킨다. 결정적이고, 엔진이 죽은 때의 `Receipt` 오류와 같은 갈래(`TransportFailure`)다. 읽기 실패의 사례(긴 줄)도 함께 둔다.
- **골격.** `Ended` 갈래를 두어, S3-F1이 채울 자리를 `serve_session`의 `match` 하나에 모았다. 안전 계획의 상태(세션)를 이 단계에 그 갈래로 넘기지 않은 까닭: 이 단계에는 읽는 쪽이 없어 쓰지 않는 필드가 된다(AGENTS 10절).
- **F9를 되돌리지 않은 까닭.** 되돌리면 같은 `classify`가 둘이 된다(중복). 맞춤으로 보고한다.
- **F8에 단언을 더한 까닭.** 문서가 이제 "이미 서빙하는 프로세스에서도 `reserve`의 거절이 먼저"라고 말한다. 그것을 직접 보는 단언이 없었다: 앞의 단언은 M5에서 통과했다.

### d

`hbs_sim.md` 31.4절의 F1~F11이다.
- F1: 두 실행 파일이 라이브러리 하나를 쓴다. OD-44 (a)의 "같은 코드"를 따르고, 같은 꼴이 `hbs_cli`에 있다.
- F2: 호출 수는 세계 한 곳에서 세고, 호스트는 `fault_ahead`로 묻는다. 규칙이 두 곳에 생기지 않고 `invoke`의 시그니처가 그대로다.
- F3: 결함의 거부는 장비의 거부(`outcome rejected`)이고, 정격의 거부와 갈래가 다르다.
- F4: 호스트 몫의 결함이 있는 호출도 쌍둥이에는 한다. 결과를 모르는 경우를 만들기 위해서다.
- F5: `occurrence`는 `NonZeroU32`다.
- F6: EOF 줄에 확인 값과 `no plan`·`end` 줄이 있다.
- F7: 전송 실패 때는 EOF 안전 계획이 없다. 수정 회차가 바꿨다: 전송 실패에도 같은 안전 계획을 한다.
- F8: 지연과 유예가 있는 안전 계획을 받는다.
- F9: 결함 계획은 TOML이다.
- F10: 계획이 없으면 서빙하지 않는다.
- F11: 제품의 시작이 먼저다.

## gate 출력

### 수정 회차 (커밋 `22249b74a1842153e9179ce67b39aa934e9e26fb`의 트리)

`START` 줄을 뺀 요약부 원문이다. 이 트리 그대로 커밋했다.

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S3-C1\scope.txt base=9f8b5dccfdee9df215699027d73c713c639a03de; 41 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 41 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 375 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 608 include_str!/include_bytes! call(s) in 18 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1617 files outside legacy/ (1615 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 55 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 367 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_rpc, hbs_sim, hbs_simhost, hbs_testkit]; crate entries [hbs_rpc, hbs_testkit, hbs_sim, hbs_simhost, hbs_engine, hbs_cli]; readers of changed files []; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 970 file(s) from 40 dep-info file(s); none under legacy/, every .rs file scanned; 425 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 로그는 `D:\hbstudio-wt\n1\target\s3c1fix\gate2.log`에 있다. 그 앞의 gate(F8의 단언 전 트리, `gate.log`)도 PASS였다.

### d

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S3-C1\scope.txt base=9f8b5dccfdee9df215699027d73c713c639a03de; 41 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 41 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 375 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 608 include_str!/include_bytes! call(s) in 18 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1617 files outside legacy/ (1615 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 54 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 367 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_rpc, hbs_sim, hbs_simhost, hbs_testkit]; crate entries [hbs_rpc, hbs_testkit, hbs_sim, hbs_simhost, hbs_engine, hbs_cli]; readers of changed files []; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 970 file(s) from 40 dep-info file(s); none under legacy/, every .rs file scanned; 425 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 로그: `D:\hbstudio-wt\n1\target\s3c1d-gate.log`

## 계약과 다른 점, 남은 것

### 수정 회차(판정 27절)

- 29절의 본문은 S3-F1이다: 두 길의 안전 계획, `empty plan`, 일지의 10a와 쓰기 규칙. 이 회차는 글, 끝의 갈래 `Ended`, 박아 둔 답의 시험 둘만 더했다.
- 엔진이 죽어 생기는 stdout 쓰기 실패 자체(읽을 쪽이 없는 파이프의 `Receipt` 오류)는 이 단계의 시험이 일으키지 못했다. 같은 갈래를 줄 한도의 `respond` 오류로 본다.
- `fix.md`의 "계약의 문제에 대한 결정"대로 다음은 고치지 않았다(판정 26절, S3-X의 몫): 중첩 Job의 `containment()`, `KICK_SEND_SLOTS`의 까닭, 33b의 철자, `fault_ahead`, 시뮬레이터의 `initialize` 선언.
- `docs/architecture/interfaces.md` 4.10절과 `end_recorded`의 `api` 규칙은 범위 밖이라 고치지 않았다. 문서가 그 둘을 병합 때 주도 세션의 몫으로 가리킨다(판정 27절).

### d

- 29.2절의 `<까닭 낱말>`과 세계 답을 그 낱말로 옮기는 표가 비어 있다. 33b가 이 가지에 없기 때문이다. 33b 뒤에 S3-F1이 채운다.
- `device.kick`과 `device.health`를 시뮬레이터가 어떻게 받는지 정해지지 않았다.
- 벡터 시험은 자리만 적었다.
- `session.rs`는 `TwinReply::Refused`를 아직 `_` 갈래로 받는다. 제품에서는 닿지 않는다. 장비의 거부로 옮기는 것은 S3-F1이다.
- `MAX_ADVANCE_STEPS`를 `MAX_ACTIVATIONS`에 잇는 것은 S3-F1이다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

### 수정 회차(판정 27절)

1. **S3-F1 지시서.** `hbs_sim.md`의 새 글을 계약으로 받게 해 달라.
   - 29.1절의 두 길(stdin의 끝, 모든 전송 실패)과 그 줄의 차례.
   - 29.2절의 `empty plan`.
   - 일지의 fail-closed 규칙: 28.6절의 10a, 쓰기 실패 뒤 멈춤, 읽기의 전제.
   - 31.3절 목록 5: 이 회차의 두 시험의 박아 둔 단언을 본문 단언으로 바꾸기, 1·2단계 시험 가운데 `shutdown` 없이 끝나는 세션의 stderr 단언을 고치기(W-2 (a)).
   - 목록 6: `the_product_host_reads_no_fault_plan_beside_it`는 고치지 않는다.
2. **관문 G4(S3-GATE, S3-C1b h).**
   - 엔진을 끝내는 순간을 둘 다 시나리오에 두기를 권한다: 시뮬레이터가 쉬고 있을 때, 그리고 엔진이 요청을 쓴 직후(시뮬레이터가 그 답을 쓰다 실패한다).
   - 이 단계의 시험은 읽을 쪽이 없는 stdout의 쓰기 실패를 일으키지 못해, 같은 갈래를 줄 한도의 거절로 보았다.
   - 그 순간을 만드는 수단은 S3-F1과 S3-GATE가 고른다.
3. **`hbs_cli`의 1·2단계 시험(확인하지 않았다).** 행 d의 요청 2대로 `hbs.exe`가 시뮬레이터의 stderr 바이트를 옮긴다면, `shutdown` 없이 시뮬레이터 세션을 끝내는 `hbs_cli` 시험의 stderr 단언도 S3-F1 뒤에 바뀔 수 있다. `hbs.exe`가 보통의 끝에 보내는 `shutdown` 길은 바뀌지 않는다. 범위를 정해 달라.
4. **병합 때의 주도 세션 몫(판정 27절).** `interfaces.md` 4.10절과 `end_recorded`의 `api` 규칙이다. `hbs_rpc.md`의 "`end_recorded`의 대상 (HB-1)"이 그 둘을 가리킨다.

### d

1. **33b의 까닭 낱말.** S3-C2a a2가 `device.safe` 답의 까닭 멤버 `kind`를 정할 때 함께 정해 달라. 세계 답(쌍둥이에 항목이 없음, `Rejected`, `OutsideRating`, `Refused`, 세계의 `Err`)을 그 `kind`로 옮기는 표다. 아니면 S3-F1 지시서에 맡겨 달라. EOF 줄도 같은 낱말을 쓴다. `device.cancel`의 멤버도 33b의 것이다.
2. **시뮬레이터 세션의 `device.kick`과 `device.health`.** 쌍둥이가 그룹 `watchdog`을 알린다. 그래서 엔진이 kick을 내면 지금은 kick마다 stderr에 알림 한 줄이 생기고, `hbs.exe`가 그 바이트를 옮긴다. 32a·32b·33b 쪽에서 정해 달라. 정한 뒤 `hbs_sim.md` 30.3절에 한 줄을 더하는 작은 계약 변경이 필요하다.
3. **바이트 없는 벡터를 `hbs-sim.exe`에 대는 시험의 꾸러미를 정해 달라(30.6절).** S3-F1의 base에는 벡터(S3-C3b e)와 그 꼴(34c)이 없다.
4. **S3-N2 지시서.** 시뮬레이터가 0이 아닌 `delay_ms`·`grace_ms`를 받는 것은 S3-F1 뒤부터다(30.2절).
5. **S3-F1 지시서.** S3-F1은 이 넓힘의 표면을 계약으로 받는다: `fault_ahead`, `Refused`, `DuplicateFault`, 28.6·29.2절의 꼴, 일지 규칙, `MAX_ACTIVATIONS`. 가칭과 다른 것은 `occurrence: NonZeroU32` 하나다. 표지 시험 둘과 박아 둔 답의 시험 하나는 S3-F1이 본문 시험으로 바꾼다.
6. **S3-C1b h와 S3-GATE.** 결함 계획은 28.6절의 꼴로 쓴다. `hbs_cli`의 시험은 `hbs_simhost`의 라이브러리에 닿지 못한다. 그래서 옆 파일 이름은 문서 28.5절대로 손으로 쓴다(`testBins`의 `hbs_cli` 항목에 `hbs_simhost`가 있어 `hbs-sim-faults.exe`도 지어진다).
7. **규칙 6의 `api` 규칙(ADR 0032 O).** S3-C3a d 병합 때 주도 세션이 넣는다. 이 행은 정책을 고치지 않았다.

REPORT S3-C1 22249b74a1842153e9179ce67b39aa934e9e26fb gate=PASS

---

## 행 b의 보고 (행 b를 닫은 에이전트의 마지막 글, 주도 세션이 옮김)

I could not write report.md: the tool refused the file write ("Subagents should return findings as text, not write report files"). As the task allows, the content for `D:\hbstudio-wt\coord\packages\S3-C1\report.md` is below. It goes under "변경 요약" as `### b`, and the gate part goes under "## gate 출력". If the file is new, its header is:
`# S3-C1 보고` / `- rev: 15 | package: S3-C1 | status: done | blocked` / `- branch: pkg/S3-C1 | commit: d74481b35ecd52b521c03c808aaec33c5ab2124d (행 b) | gate: PASS`

---

### b

- 커밋: `d74481b35ecd52b521c03c808aaec33c5ab2124d` (가지 `pkg/S3-C1`, base `9f8b5dccfdee9df215699027d73c713c639a03de`).
  - 메시지: `S3-C1: 행 b: 계약 31과 33a(hbs_rpc 골격, DevicePolicy 하류 맞춤, hbs_rpc.md 새 절)`. 귀속 줄로 끝난다.
  - 이 커밋 그대로 핵심 gate가 PASS다. 작업 트리는 깨끗하다.
- 계약과 문서: 계약 31과 단위 33a다(계약 10, 20을 넓힌다).
  - `docs/interfaces/hbs_rpc.md`에 새 절 "SafeOnEof와 장비 연결의 넓힘 (계약 31과 단위 33a)"을 더했다.
  - 앞 절은 제자리에서 고쳤다: 머리, 공개 표면 표, 종료 정책 표, 계약 20의 `Lane`·`DevicePolicy`·`connect_device`·`serve_stdio` 줄, 받는 쪽 분류, 이 단계에 없는 것, 29a의 칸 차례와 B8 문장.

**한 일**

`hbs_rpc` 골격을 들였다. 새 `windows` 기능은 없고 `crates/hbs_rpc/Cargo.toml`은 그대로다.

- **`Termination::SafeOnEof`.**
  - `LaunchSpec::spawn`이 실행 파일·CWD·환경 검사보다 먼저 `NotInThisStage`(operation `spawn`)로 거절한다. `run`, `connect`, `connect_device`가 모두 이 길을 지난다.
  - 비공개 플랫폼 `spawn`은 `owned_tree: bool`을 받게 바꿨다. `SafeOnEof`가 `OwnedTree`나 `Cooperative`의 길로 들어갈 자리가 없다.
- **`containment()` → `Containment { in_job, kill_on_close, breakaway }`.**
  - 세 필드가 각각 `Result<bool, Error>`다.
  - 골격은 세 답 모두 `Err(NotInThisStage)`다. 새 모듈은 `src/containment.rs`다.
- **프로세스 신원과 기록된 프로세스 끝내기.**
  - 표면: `ProcessStamp { pid: u32, created: u64 }`, `own_stamp()`, `Connection::stamp()`, `Recorded { Ended, NotThatProcess, Gone }`, `end_recorded(stamp).await`.
  - 골격은 모두 `NotInThisStage`이고 OS에 아무것도 묻지 않는다.
  - 새 모듈은 `src/stamp.rs`다. `Connection::stamp`는 `src/rpc.rs`에 있다.
- **`DevicePolicy::reserve: usize`와 비공개 `DevicePolicy::admit`.**
  - `connect_device`는 띄우기 전에, `serve_stdio`는 한 번만 성공하는 표시를 쓰기 전에 `admit`를 부른다.
  - `reserve` ≥ `EVENT_CAPACITY`는 `ErrorKind::InvalidReserve`다(진짜 본문).
  - 1~15는 `NotInThisStage`다.
  - 0은 지금 규칙 그대로다. 받는 큐의 코드는 바꾸지 않았다.
- **`Lane::Kick`과 `KICK_SEND_SLOTS = 8`.**
  - `Lane::Kick`은 `Urgent`와 `Flow` 사이의 칸이다.
  - `Writer::push`의 `Kick` 갈래가 넣기 전에 `NotInThisStage`(operation `queue write`)로 거절한다. 29a의 `Flow` 골격과 같은 자리다.
  - kick 칸의 요청은 `Core::request`에서 `Normal`·`Flow`와 함께 대기 한도를 센다.
- **오류 갈래.** `ErrorKind::InvalidReserve`와 `ErrorKind::NotInThisStage`(29a의 전례로 다시 들였다)를 더했다. 비공개 도우미 `Error::not_in_this_stage`도 더했다.

**고친 파일(크레이트마다)**

- `hbs_rpc`:
  - 새 파일: `src/containment.rs`, `src/stamp.rs`
  - 고친 소스: `src/device.rs`, `src/error.rs`, `src/lib.rs`, `src/platform.rs`, `src/process.rs`, `src/rpc.rs`, `src/server.rs`, `src/windows.rs`
  - 고친 시험: `tests/contract.rs`, `tests/support/mod.rs`, `tests/support/peer.rs`, `tests/transport/device.rs`
- `hbs_cli`: `src/link.rs`
- `hbs_simhost`: `src/serve.rs`, `tests/support/mod.rs`, `tests/support/sessions.rs`
- 문서: `docs/interfaces/hbs_rpc.md`

**W-3 맞춤**

Step 0 1.3절의 C1대로 `DevicePolicy` 리터럴에 `reserve: 0`을 더했다. 줄 번호는 이 커밋의 것이다. 기대값을 바꾼 시험은 없다.

- `hbs_rpc` 안:
  - `crates/hbs_rpc/src/server.rs:169` (단위 시험의 `served()`)
  - `crates/hbs_rpc/tests/contract.rs:46`
  - `crates/hbs_rpc/tests/support/mod.rs:150`
  - `crates/hbs_rpc/tests/support/peer.rs:209`, `:262`, `:325`
  - `crates/hbs_rpc/tests/transport/device.rs:170`
- 하류:
  - `crates/hbs_cli/src/link.rs:281` (제품)
  - `crates/hbs_simhost/src/serve.rs:68` (제품, `policy()`)
  - `crates/hbs_simhost/tests/support/mod.rs:377`
  - `crates/hbs_simhost/tests/support/sessions.rs:314`
- 문서: `hbs_rpc.md` 계약 20 절의 `DevicePolicy` 줄(옛 231행).
  - `hbs_sim.md:1028`은 행 d의 몫이라 건드리지 않았다.
- `Termination`의 새 갈래, `Lane::Kick`, 두 `ErrorKind` 때문에 고친 하류는 없다.

**단계 표지의 자리**

모두 S3-N1이 채우고 지운다.

| 표면 | 자리 |
|---|---|
| `SafeOnEof` | `src/process.rs`의 `LaunchSpec::spawn` |
| `containment` | `src/containment.rs` |
| `own_stamp`, `end_recorded` | `src/stamp.rs` |
| `Connection::stamp` | `src/rpc.rs` |
| `Lane::Kick` | `src/rpc.rs`의 `Writer::push` |
| 0 < `reserve` < 16 | `src/device.rs`의 `DevicePolicy::admit` |

문서의 "이 단계의 상태" 표가 같은 목록과 채울 꾸러미를 적는다.

**계획과 달라진 곳과 이유 (계획의 가칭 → 고른 것)**

1. **`Connection::stamp() -> Option<ProcessStamp>` → `Result<ProcessStamp, Error>`.**
   - 추측 금지 2: `None`으로 표지를 대신하지 않는다.
   - 본문에서도 생성 시각을 읽는 OS 호출이 실패할 수 있어서 그 이유를 싣는다. `own_stamp`와 같은 꼴이다.
2. **`Containment`의 필드 `Option<bool>` → `Result<bool, Error>`.** `containment() -> Containment`이고 바깥 `Result`는 없다.
   - 표지는 각 답의 `Err(NotInThisStage)`다. 확인할 수 없음은 OS 이유를 실은 `Err(OperatingSystem)`이다. 둘은 종류로 갈린다(수용 4).
   - 바깥 `Result`를 두면 S3-N1 뒤에 그 `Err`가 쓰이지 않거나 시그니처가 바뀐다.
3. **`end_recorded` 동기 함수 → `async fn`.**
   - 끝의 기다림에 상한이 없어서, 부르는 쪽(`hbs_cli`의 다음 시작)이 `wait_until`로 한도를 둘 수 있어야 한다.
   - `terminate`와 같은 꼴이다.
4. **`ErrorKind::InvalidReserve`를 더했다(진짜 본문, 시험 있음).**
   - 계획은 "`reserve` < `EVENT_CAPACITY`의 거절 규칙"을 문서에 적으라고만 했다.
   - 거절의 갈래가 없으면 S3-N1이 공개 표면을 넓혀야 한다. 값만 보는 검사라 골격으로 둘 까닭이 없다.
5. **`SafeOnEof` 표지를 실행 파일 검사보다 앞에 두었다.**
   - 표지를 돌려준 부름이 아무것도 띄우지 않았다는 것을 프로세스 없이 시험한다.
   - 본문은 다른 정책과 같은 검사를 먼저 한다. 문서에 그렇게 적었다.
6. **`KICK_SEND_SLOTS`는 8이다(T-14, 작성자 몫).**
   - 까닭: 한 연결의 장비 여덟까지, 장비마다 기다리는 kick 하나.
   - kick 칸의 요청은 거절하지 않고 `Flow`처럼 대기 한도를 센다(29a: 이 크레이트는 메서드를 모른다).
   - "kick은 알림뿐이다"는 호출자(32b)의 문장으로 적었다.
7. **받는 규칙을 OD-18 (a)대로 구체화했다.**
   - `reserve`칸을 쓰지 않는 것은 `Lossy` 줄(손실 허용 메시지, 형식 위반 줄의 사건)과 stderr 조각이다.
   - 손실 허용 항목은 빈칸 ≥ `LOSSY_HEADROOM`이고 빈칸 > `reserve`일 때만 든다.
   - stderr는 길이 < `EVENT_CAPACITY − max(reserve, 1)`일 때만 든다.
   - 0이면 지금 규칙과 같다. 보장의 까닭(증명 요지)을 문서에 적었다.
8. **문서의 제목 "두 종료 정책"을 "종료 정책"으로 바꿨다.** 열이 셋이 되었기 때문이다. 이 제목을 가리키는 링크는 없다.
9. **감싼 Job의 규칙은 작성자의 읽기다.**
   - 계획대로 감싼 Job이 kill-on-close이고 breakaway를 허용할 때만 벗어나 띄운다.
   - 벗어나 띄우기가 실패하면 `Spawn` 오류이고 다시 띄우지 않는다(대체 경로 없음).
   - Windows 밖은 `OwnedTree`처럼 `UnsupportedTreeTermination`이다.

**추측 금지에서 정한 것**

- **2(표지를 실을 꼴):** 위 1, 2로 정했다.
- **3(`windows` 기능, 매니페스트):** 골격은 Win32를 부르지 않는다. 새 기능도 매니페스트 변경도 없다. 본문이 지금 기능으로 되는지는 Step 0 3.1절의 추론이고, S3-N1이 컴파일로 확인한다.
- **13(범위 밖의 깨짐):** 없었다. G 크레이트는 `hbs_rpc`에 의존하지 않는다.

**수용 기준과 그것을 닫는 시험**

- **수용 1:** 이 커밋에서 핵심 gate가 PASS다. 고친 시험은 위 W-3 리터럴뿐이다.
- **수용 2:** 표지 자리마다 시험이 있다.

  | 자리 | 시험 |
  |---|---|
  | `SafeOnEof` | `tests/contract.rs::a_safe_on_eof_launch_is_the_stage_marker_before_any_launch_step` |
  | `containment`, `own_stamp` | `the_job_check_and_this_process_s_stamp_are_the_stage_marker_not_an_unknown_answer` |
  | `reserve` 1~15와 진짜 `InvalidReserve` | `a_device_reserve_is_refused_before_any_launch_step_and_zero_launches_as_before`, `src/server.rs::a_reserve_above_zero_is_refused_before_this_process_s_stdio_is_taken` |
  | `Connection::stamp`, `end_recorded`, `Lane::Kick` | `tests/transport/device.rs::contract_31_stubs_on_a_live_connection_write_nothing_and_end_nothing` (감독기 아래) |

  문서는 자리마다 S3-N1을 적는다.
- **수용 3:** 범위 밖 변경이 없다(gate의 paths 단계).
  - 새 시험은 COM, HID, 벤더 DLL, 네트워크, TCP를 쓰지 않고 `%LOCALAPPDATA%`에 닿지 않는다.
  - 프로세스 시험은 기존 시험 상대와 그 사례 폴더(`target\testkit\case-*`)만 쓴다.
- **수용 4:**
  - 띄우지 않음: 없는 폴더의 없는 exe를 든 `SafeOnEof`와 `reserve`가 `MissingExecutable` 대신 표지를 받는다.
  - 끝내지 않음: 산 자식의 PID를 든 `end_recorded` 뒤에도 그 자식이 살아서 다음 요청(`rpc:1`)에 답하고 0으로 끝난다.
  - 확인할 수 없음과의 구별: `containment` 시험이 종류 `NotInThisStage`를 본다.
- **수용 5:**
  - `reserve` = 0인 `hbs_rpc`, `hbs_simhost`, `hbs_cli`의 1·2단계 시험이 리터럴 밖에서 바뀌지 않고 통과한다.
  - `KICK_SEND_SLOTS`는 공개 상수다. 값은 `contract_31_surface_keeps_its_signatures_and_the_kick_lane_s_place`가 보고, 까닭은 문서의 "고정 한도 (ST-3)"가 적는다.
- **수용 6:** 새 절이 부록 1 1.1절 "문서가 적을 것" 1~8을 적는다.
  1. 종료 정책 표의 `SafeOnEof` 열과 "종료 정책 `SafeOnEof`" 소절
  2. 감싼 Job, breakaway, OD-17의 두 답
  3. HB-1 ("누가 `terminate`를 부르나")
  4. 프로세스 신원, `end_recorded`, OD-88 (c)의 문장
  5. `reserve`의 뜻, 거절 규칙, 0의 뜻
  6. 보내는 쪽 거절 두 갈래와 호출자의 의무
  7. kick 칸
  8. 가정 금지

  그 밖에:
  - 단계 표지의 자리는 "이 단계의 상태" 표에 있다.
  - 계약 20 절의 `DevicePolicy` 줄을 새 모양으로 고쳤다.
  - OD-9(32b의 문장으로 가리킴), OD-17 (a)(i), OD-18 (a), OD-19 (a), OD-20 칸 (a)의 답을 실었다.
- **시험마다 잡는 변이:**
  - 시그니처 시험: 칸의 순서나 `KICK_SEND_SLOTS`를 바꾸거나, 신원에서 생성 시각을 빼면 실패한다.
  - `SafeOnEof` 시험: 표지를 검사 뒤로 옮기거나 지우면 `MissingExecutable`이 와서 실패한다.
  - `reserve` 시험: `admit`를 지우거나 경계를 틀리면 실패한다(15와 16을 함께 본다).
  - `serve_stdio` 단위 시험: `admit`를 한 번만 성공하는 표시 뒤로 옮기면 `SERVING`이 참이 되어 실패한다.
  - `containment` 시험: 표지를 `Ok(false)`나 다른 종류의 `Err`로 바꾸면 실패한다.
  - 프로세스 시험: kick 프레임이 들어가면 수신 기록에 `kick`이 있고, id를 쓰면 다음 요청이 `rpc:2`이며, PID로 끝내면 자식이 답하지 않아 실패한다.
- 변이 시험은 돌리지 않았다. 위 목록은 시험 코드를 읽고 고른 것이다.

**주도 세션에 넘길 요청**

1. **S3-N1 지시서의 이름 맞춤.** 위 "계획과 달라진 곳"의 1~4를 반영해야 한다. S3-N1 수용 4의 "Job 안, kill-on-close, breakaway 안 됨"은 `in_job = Ok(true)`, `kill_on_close = Ok(true)`, `breakaway = Ok(false)`로 읽는다.
2. **행 g(`ux.md` 3절의 job 확인 낱말).** 가를 값은 세 답 각각의 `Ok(true)`, `Ok(false)`, `Err`(확인할 수 없음)이다. Job 밖이면 `kill_on_close`와 `breakaway`가 `Ok(false)`다.
3. **`docs/architecture/interfaces.md` 4.10절.** 범위 밖이라 고치지 않았다.
   - 계약 20, 29a 뒤의 전례처럼 "계약 31이 넓힌 보장" 단락이 필요하다.
   - "강제로 끝낼 수 있는 프로세스(`OwnedTree`)와 강제로 끝내지 않는 프로세스(`Cooperative`)는 띄울 때 구분된다"는 문장에 `SafeOnEof`가 없다.
4. **행 c.** 이 문서는 감독 Job이 breakaway를 허용하지 않는다는 보장을 `hbs_testkit.md`(계약 47 넓힘)가 적는다고 가리킨다. 행 c의 12절이 그 문장을 실어야 한다.
5. **남는 한계(관문 G7에 닿을 수 있다).** 둘 다 문서의 가정 금지에 적었다. S3-N6, S3-GATE, 32b가 받아들일지 판단이 필요하다.
   - `end_recorded`는 기록된 프로세스 하나만 끝내고 그 자손은 끝내지 않는다. 그 Job은 이름이 없고 핸들을 쥔 엔진도 없다.
   - 중첩 Job에서 `containment()`는 바로 위 Job만 본다.
6. **kick 칸을 넘는 경우.** 한 연결에서 `KICK_SEND_SLOTS`(8)보다 많은 장비가 kick을 낼 수 있는지와 그때 무엇을 하는지는 32a·32b(S3-C1b e, S3-C2b b1)가 정해야 한다.

---

## gate 출력 (행 b, 커밋 `d74481b35ecd52b521c03c808aaec33c5ab2124d`의 작업 트리와 같다)

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S3-C1\scope.txt base=9f8b5dccfdee9df215699027d73c713c639a03de; 19 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 19 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 372 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 608 include_str!/include_bytes! call(s) in 18 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1610 files outside legacy/ (1608 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 39 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 364 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_rpc, hbs_simhost]; crate entries [hbs_rpc, hbs_testkit, hbs_sim, hbs_simhost, hbs_engine, hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 956 file(s) from 38 dep-info file(s); none under legacy/, every .rs file scanned; 425 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 전체 gate 로그: `D:\hbstudio-wt\n1\target\s3c1b\gate1.log` (worktree의 target 아래, 커밋하지 않음)
- 새 절의 초안 사본: `D:\hbstudio-wt\n1\target\s3c1b\section.md`

---

## 행 c의 보고 (행 c를 닫은 에이전트의 마지막 글, 주도 세션이 옮김)

I could not write D:\hbstudio-wt\coord\packages\S3-C1\report.md: the tool refused it ("Subagents should return findings as text, not write report files"), and the file does not exist yet. As the task says for this case, its content is below. The lead should paste it in under "변경 요약" as section `### c`, keeping the other rows' sections. The worktree D:\hbstudio-wt\n1 is clean and HEAD is 3a220c67f67045419faa64d16bb6d8de0c2c4038.

# S3-C1 보고
- rev: 15 | package: S3-C1 | status: done | blocked
- branch: pkg/S3-C1 | commit: 3a220c67f67045419faa64d16bb6d8de0c2c4038 | gate: PASS

이 꾸러미는 행마다 에이전트가 나눠 쓴다(brief.md "보고"). 아래는 행 c의 소절이다. 1부의 수용 대조(1~12)와 `REPORT` 줄은 행 d를 닫는 쪽이 쓴다.

## 변경 요약

### c

- 커밋: `3a220c67f67045419faa64d16bb6d8de0c2c4038`(`S3-C1: 행 c: 계약 47 넓힘(hbs_testkit 지시 철자 상수, hbs_testkit.md 12절과 9절의 표)`). 부모는 행 b의 `d74481b35ecd52b521c03c808aaec33c5ab2124d`이다. 이 커밋의 트리에서 핵심 gate가 PASS다.
- 고친 파일(크레이트마다):
  - `hbs_testkit`: `src/peer.rs`(지시 철자 상수 일곱과 모듈 문서), `tests/cases/mod.rs`(`mod` 두 줄), `tests/cases/directives.rs`(새 파일), `tests/cases/breakaway.rs`(새 파일).
  - 문서: `docs/interfaces/hbs_testkit.md`.
  - 그 밖의 크레이트, 매니페스트, `Cargo.lock`, `tools/`, `fixtures/`, 다른 계약 문서는 건드리지 않았다. 대본 해석기 `src/main.rs`도 그대로다.
- 한 일:
  1. `hbs_testkit::peer`에 공개 상수 일곱을 더했다: `DIRECTIVE_STALL = "! stall"`, `DIRECTIVE_LINGER = "! linger"`, `DIRECTIVE_LATE = "! late"`, `DIRECTIVE_CUT = "! cut"`, `DIRECTIVE_ASIDE = "! aside"`, `DIRECTIVE_GRIP_FILE = "! grip file"`, `DIRECTIVE_GRIP_PORT = "! grip port"`. 코드는 이것뿐이다(계획 4절).
  2. 대본 해석기는 바꾸지 않았다. 그래서 새 지시의 줄은 지금 6.2절의 "그 밖의 줄" 오류로 거절된다(`line N: not a `> ` or `< ` line, `! exit <code>` or `! hold``, `EXIT_SETUP` 90). 이것이 박아 둔 답이고(W-2 (a)) S3-F1이 바꾼다.
  3. `hbs_testkit.md`에 새 12절을 썼다: 12.1 상태표, 12.2 넓힌 문법과 철자, 12.3 6.3절과의 이음과 견본, 12.4 루프백 상대, 12.5 뿌리만 끝내는 도우미, 12.6 breakaway 보장, 12.7 가정 금지, 12.8 S3-F1이 닫는 것.
     - 9절 표에서 루프백 상대 줄을 빼고 "3단계로 옮겼다(12.4절)"를 적었다. 가짜 GDB 상대와 대역 디버거 DLL은 5단계 그대로다.
     - 머리, 1절 근거(세 행), 2절 표면(상수), 6.2·6.3절(12절로 잇는 한 줄씩), 7절 보장(한 줄), 8절(한 줄), 11절 시험(새 시험 표)을 맞췄다.
  4. 시험을 열 개 더했다: 철자 시험 하나, 지시마다 감독기 아래의 단계의 답 시험 일곱, breakaway 거절 시험 둘(문 닫힌 프로그램 `breakaway_program`은 따로).
- W-3 맞춤: 없다. 이 행은 하류가 쓰는 모양을 바꾸지 않는다. 기존 시험도 고치지 않았다(`tests/cases/mod.rs`에 `mod` 두 줄만 더했다).
- 단계 표지: `NotInThisStage`를 더하지 않았다(이 크레이트는 panic으로 알린다, 부록 1 1.6절). 채울 자리는 12.1절 표에 있다. 새 지시 일곱의 동작, 루프백 상대, 뿌리만 끝내는 도우미는 모두 S3-F1이 채운다.
- 고른 이름, 철자, 값(T-14). 계획에는 이 행의 가칭이 없다.

  | 무엇 | 고른 것 | 자리 | 이유 |
  |---|---|---|---|
  | 읽지 않고 붙잡기 | `! stall` | 끝 지시 | 위 요청에 답한 뒤 stdin을 더 읽지 않는다. `! hold`(답하지 않고 읽음)와 갈린다 |
  | EOF를 보고도 끝나지 않기 | `! linger` | 끝 지시 | 위 요청 뒤로 답하지 않고 읽기만 하며, EOF에 끝나지 않는다 |
  | 늦은 응답 | `! late` | 요청 지시(그 블록의 응답 줄 뒤) | 그 요청의 답을 다음 요청 줄을 받은 뒤에 쓴다(사건, TS-14). 다음 요청 없이 EOF가 오면 쓰지 않는다 |
  | 줄 가운데에서 끝나기 | `! cut <코드>` | 끝 지시 | 위 요청의 마지막 응답 줄을 LF 없이 쓰고 그 코드로 끝난다. 끊긴 바이트는 대본의 원문이다 |
  | 이름 붙은 바이트 접두(OD-89) | `! aside <접두>` | 머리 지시(여럿 가능) | 그 바이트로 시작하는 받은 줄은 일지에만 적고 요청으로 세지 않는다. 바이트로 견주고 코덱이 없다 |
  | 포트를 쥔 가짜(파일) | `! grip file <이름>` | 머리 지시 | 자기 실행 파일 폴더의 그 파일을 공유 없이 연 채 머문다. COM 포트는 열지 않는다 |
  | 포트를 쥔 가짜(루프백 포트) | `! grip port` | 머리 지시 | 127.0.0.1의 빈 포트를 묶어 쥐고, 그 번호를 `# port <번호>` 줄로 일지에 적는다 |
  | 루프백 상대 | `loopback_peer(exchanges: Vec<Exchange>, journal: &Path, limit: Duration) -> LoopbackPeer`, `Exchange { receive: usize, reply: Vec<u8> }`, `port()`, `finish()` | 글만(S3-F1) | 시험 프로세스 안의 함수와 핸들이다(부록 3 1.4절). 요청 경계는 바이트 수로만 정한다. 일지 첫 줄은 `# port <번호>`다. 이름을 `listen_loopback`으로 하지 않은 것은 OD-5가 `hbs_transport`에서 뺀 제품 듣기와 가르려는 것이다 |
  | 뿌리만 끝내는 도우미 | `start_bounded(..) -> Started`, `end_root_after(marker)`, `finish() -> Bounded` | 글만(S3-F1) | 띄운 뒤 stdin을 닫지 않는다. 뿌리 stdout에 표지 바이트가 나오면(사건) 뿌리 하나만 코드 99로 끝낸다. `finish`는 트리가 스스로 끝나기를 사례 한도까지 기다린 뒤 거둔다 |

  철자 일곱은 1단계의 `! exit`, `! hold`와 함께 서로 앞부분이 되지 않는다. 시험이 이것을 본다.

- 계획과 달라진 곳과 이유:
  1. **지시 철자가 다섯이 아니라 일곱이다.** brief의 새 지시 다섯에 더해, 포트를 쥔 가짜를 재생 상대의 머리 지시 `! grip file`과 `! grip port`로 지었다.
     - 까닭: 가짜는 고아 어댑터의 자리에 선 별도 프로세스여야 한다(호스트가 `end_recorded`로 그 신원을 끝낸다). 이 크레이트의 실행 파일은 `hbs-peer.exe` 하나이고 매니페스트는 고칠 수 없다. 부록 1 1.6절도 "머무는 지시"라 적었다.
     - 그래서 수용 8의 "새 지시마다"를 이 둘에도 댔다(상수, 감독기 아래의 시험).
  2. **루프백 상대와 도우미의 표면(이름, 시그니처, panic 문구)을 글로 정했다.** 코드는 넣지 않았다. 소비자(S3-N5c, S3-GATE, S3-N3, S3-ON)의 지시서가 이름으로 부를 수 있게 하려는 것이다. S3-F1이 바꿔야 하면 보고하라고 적었다(12.4절).
  3. **breakaway 보장에 시험 둘을 더했다.** 감독 Job 안의 작업자와 `run_bounded`의 Job 안의 프로그램에서 `CREATE_BREAKAWAY_FROM_JOB`로 띄우면 `ERROR_ACCESS_DENIED`(5)로 거절됨을 본다. 보장이 지금 참이라서 수용 2("작성자가 진짜로 둔 것마다 시험")에 따랐다.
  4. **`! linger`를 끝 지시로 지었다.** EOF 규칙만 바꾸는 머리 지시로 두지 않았다. 그래야 끝 지시는 하나라는 6.2절 규칙이 그대로 서고, "대본보다 많이 받으면 91"과 섞이지 않는다.
  5. **`! aside`는 접두로 견준다**(N OD-89 (a)). G 계획 OD-40 (a)와 B-18의 "대본이 이름 댄 원문 줄"은 줄 전체를 접두로 주면 같다.
  6. **기존 `! exit`, `! hold`의 철자 상수는 더하지 않았다.** 그러려면 해석기를 고쳐야 하는데, 이 행의 코드는 새 지시의 상수뿐이다.
  7. **9절 표에 행 하나를 더했다:** "루프백 상대의 결함(무응답, 늦은 응답, 끊음), 둘째 연결: 없다".
- 변이 확인: 두 변이를 넣어 시험이 잡는지 보았다. 둘 다 되돌렸고 커밋에 없다.
  - `src/job.rs`의 Job 한도에 `JOB_OBJECT_LIMIT_BREAKAWAY_OK`를 더하면 breakaway 시험 둘이 실패했다.
  - 해석기가 `! stall`과 `! aside`를 받아들이게 하면 그 두 단계의 답 시험이 실패했다.

## 수용 기준별 근거

### c

| 수용 | 근거 |
|---|---|
| 1 | `3a220c6`의 트리에서 핵심 gate PASS. `crate` 줄 여섯(`hbs_rpc`, `hbs_testkit`, `hbs_sim`, `hbs_simhost`, `hbs_engine`, `hbs_cli`)의 시험 931개가 통과하고 실패는 0이다. 기존 시험은 고치지 않았다(W-3 맞춤 없음) |
| 2 | `NotInThisStage`를 더하지 않았다. 12.1절이 박아 둔 답(대본 오류)과 채울 꾸러미 S3-F1을 적는다. 진짜로 둔 것(철자 상수, breakaway 보장)마다 시험이 있다 |
| 3 | 바뀐 경로는 `crates/hbs_testkit/src/**`, `crates/hbs_testkit/tests/**`, `docs/interfaces/hbs_testkit.md`뿐이다. 시험은 COM, HID, DLL, 네트워크를 열지 않고 TCP를 쓰지 않는다. `! grip port` 대본은 해석 단계에서 거절되어 아무것도 묶지 않는다(일지에 번호 줄이 없음을 본다). `%LOCALAPPDATA%\hbstudio\`에 닿지 않고, 스크래치는 `target\testkit\` 아래다 |
| 7 | 12.2·12.3절(새 지시 다섯과 `! grip`), 12.4절(루프백 상대), 12.5절(도우미), 12.6절과 7절의 한 줄(breakaway 보장, 그래서 `SafeOnEof` 자식도 시험보다 오래 살지 않음). 9절의 루프백 줄은 12.4절로 옮겼고 GDB와 DLL은 5단계 그대로다. 6.2절 문법(끝 지시가 마지막 줄이라는 규칙 포함)과 6.3절 동작의 이음은 12.2·12.3절이다 |
| 8 | 철자: `cases::directives::the_stage_3_directive_spellings_are_the_contract_s`. 단계의 답(지시마다 감독기 아래 하나): 그 지시의 줄 번호를 든 대본 오류 `EXIT_SETUP`, stdout은 비고 일지는 인자 줄뿐이다. 시험 이름은 `cases::directives::` 아래의 `a_stall_end_directive_is_a_script_error_on_its_line`, `a_linger_end_directive_is_a_script_error_on_its_line`, `a_late_request_directive_is_a_script_error_on_its_line`, `a_cut_end_directive_is_a_script_error_on_its_line`, `an_aside_head_directive_is_a_script_error_on_its_line`, `a_grip_file_head_directive_is_a_script_error_on_its_line`(파일이 생기지 않음도 봄), `a_grip_port_head_directive_is_a_script_error_on_its_line`. 기존 동작: 해석기를 고치지 않았고, `cases::peer::*`와 계약 18, 29의 대화록을 쓰는 `hbs_cli`의 `tests/scenarios/peer.rs`, `tests/streams/`가 고치지 않은 채 통과했다 |
| 보장 | `cases::breakaway::a_worker_cannot_start_a_process_outside_the_supervisor_s_job`, `cases::breakaway::a_program_run_bounded_starts_cannot_start_a_process_outside_its_job`(문 닫힌 `breakaway_program`) |

## 설계 결정과 이유

### c

- 지시를 자리로 셋(머리, 요청, 끝)으로 나눴다. 6.2절의 "지시는 대본의 마지막 줄이다"는 끝 지시의 규칙으로 남는다. 머리 지시와 `! late`는 "k번째 받은 줄에 k번째 요청"이라는 차례를 바꾸지 않는다. 그래서 새 지시가 없는 대본은 S3-F1 뒤에도 6.3절 그대로다.
- 늦은 응답은 사건(다음 요청 줄)으로 정했다. `! aside`로 센 줄과 LF 없는 끝 바이트는 다음 요청으로 치지 않는다. 늦은 요청 아래의 끝 지시는 늦은 답을 쓴 뒤에 따르고, 그 답을 부른 줄에는 답하지 않는다.
- `! stall`이 호스트의 쓰기를 막기까지의 바이트 수는 정하지 않았다.
- `! grip port`가 막는 것은 보통 묶기(std `TcpListener::bind`)다. `SO_REUSEADDR`를 켠 묶기까지 막는다고는 적지 않았다(가정 금지에 둠).
- 루프백 상대는 연결 하나만 받고 먼저 닫지 않는다. 결함은 넣지 않았다.
- 도우미는 stdin을 닫지 않는다. 엔진 역할 프로그램이 제어 쪽 EOF로 먼저 끝나면 그 시험은 G4가 아니라 G3이 되기 때문이다. 표지는 뿌리의 stdout에서만 찾는다.

## gate 출력

### c (커밋 `3a220c6`의 트리)

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S3-C1\scope.txt base=9f8b5dccfdee9df215699027d73c713c639a03de; 24 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 24 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 38 workspace crate(s) checked against the policy; API rules applied to 38 crate(s); fixture paths checked in 372 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 608 include_str!/include_bytes! call(s) in 18 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1612 files outside legacy/ (1610 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 39 time(s)
[gate] Subset marker NotSupportedYet found 28 time(s), 0 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 364 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 30 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_rpc, hbs_simhost, hbs_testkit]; crate entries [hbs_rpc, hbs_testkit, hbs_sim, hbs_simhost, hbs_engine, hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 958 file(s) from 38 dep-info file(s); none under legacy/, every .rs file scanned; 425 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

### c

- S3-F1에 남은 것(12.8절): 새 지시 일곱의 동작과 넓힌 대본 오류, 루프백 상대, 가짜의 쥠, 도우미, 그리고 `cases::directives` 시험을 동작 시험으로 바꾸기.
- 계획과 달라진 곳은 위 "계획과 달라진 곳" 1~7이다.
- 확인하지 못한 것: 감싼 Job이 breakaway를 허용하는 길은 감독기 아래의 시험이 닿지 않는다. 스위치는 두지 않았다.

## 의존성과 lock 변경

### c

없음. 매니페스트, `Cargo.lock`, 정책을 고치지 않았다. 가져온 코드도 없다.

## 리드에게 요청

### c

1. **심장박동 접두의 주인을 정해 주기 바란다.** `! aside` 줄은 대본 안에 있고, 기준 대화록은 바뀌지 않는다. G 꾸러미는 제어 바이트가 든 대본을 쓰지 않는다(G-21). 그래서 엔진 역할 재생에 쓸 `! aside <심장박동 줄의 첫 바이트>` 줄(또는 그 줄을 든 대본)은 N 쪽이 써야 한다. 권고는 S3-C2f a4가 `fixtures/s3/control/`에 두는 것이다. G 행 c1, S3-G3, S3-N4c의 지시서에 적어 주기 바란다.
2. **S3-F1 지시서에 적을 것:** 12.8절의 1~6, 12.4·12.5절의 이름과 꼴(바꾸면 보고), 127.0.0.1 루프백 TCP 허용(L-4), `cases::directives`를 동작 시험으로 바꾸고 12.1절 표를 고칠 것. `! exit`, `! hold`의 철자 상수를 더할지는 그 작성자가 골라도 된다.
3. **G7과 G4 시험이 가리킬 것:** S3-N3, S3-N6, S3-GATE 지시서의 G7 몫은 `! grip file`(또는 `! grip port`)과 `! linger`를 든 대본을, G4 몫은 `start_bounded`와 `end_root_after`를 가리키면 된다.
4. **도우미의 표지는 뿌리의 stdout뿐이다.** G4 시험이 다른 사건을 써야 하면 S3-F1 전에 이 계약을 넓혀야 한다.
5. **이름을 맞춰 주기 바란다.** 하류 문서가 이 수단을 다른 이름으로 부르면 위 "고른 이름" 표로 맞춰야 한다. 특히 부록 1의 `hbs_transport::tcp::listen_loopback`(OD-5로 빠짐)과 `hbs_testkit::loopback_peer`는 다른 것이다.

Files (worktree D:\hbstudio-wt\n1): D:\hbstudio-wt\n1\crates\hbs_testkit\src\peer.rs, D:\hbstudio-wt\n1\crates\hbs_testkit\tests\cases\directives.rs, D:\hbstudio-wt\n1\crates\hbs_testkit\tests\cases\breakaway.rs, D:\hbstudio-wt\n1\crates\hbs_testkit\tests\cases\mod.rs, D:\hbstudio-wt\n1\docs\interfaces\hbs_testkit.md. Gate log: D:\hbstudio-wt\n1\target\gate-row-c-2.log.
