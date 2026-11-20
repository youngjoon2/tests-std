# S1-14 보고
- rev: 14 | package: S1-14 | status: done
- branch: pkg/S1-14 | commit: 7526549d5a4cf960db3e8dfde00b2898d3ca7ed8 | gate: PASS

## 변경 요약

- `crates/hbs_simhost/src/`: 골격 `main.rs`를 본문으로 채우고 모듈 다섯으로 나눴다.
  - `args.rs`: 18절의 argv. 넷씩 묶고, `type` 하나 이상 → `dut` 하나 → `sim` 없거나 하나 순서다. 그 밖은 사용 오류이고 argv 자리 번호를 함께 적는다.
  - `start.rs`: 19절의 시작 1~9단계. 모든 입력을 argv 순서로 `read_input(경로, Some(다이제스트))`로 먼저 읽는다. 그다음 타입 → 레지스트리 → 프로필(이름 규칙 없이) → 모델의 있고 없음 → 역할의 타입(`Found`만 받음) → `World::new` → `registry_digest` 순서다. 첫 실패에서 멈춘다.
  - `session.rs`: 21·22절. 세션 상태는 세계, 열린 장치 표, 장치마다 저장된 안전 계획, 다음 장치 번호, 역할마다 열렸는지다. 메서드마다 답을 짓는다. 인자는 `arg_from_wire`로, 답할 값은 `value_out_to_wire`로만 옮긴다.
  - `serve.rs`: 20·23절. `serve_stdio(DevicePolicy { classify })`로 연결을 만든다. 사건을 하나씩 `block_on`으로 받고, 답 하나를 `Server::respond`로 쓰고, `Receipt`를 기다린 뒤 다음 사건을 받는다.
    - `shutdown`과 `Ended(InputClosed)`는 `close_output` 뒤 코드 0이다.
    - 그 밖의 `Ended`, `Ended` 없이 끝난 스트림, 쓰기 실패는 코드 1이다.
  - `text.rs`: `detail`과 stderr의 글. 계약이 아니다.
  - `main.rs`: 종료 코드 0/1/2와 stderr 한 줄. `HostError::NotInThisStage`를 없앴다.
- `crates/hbs_simhost/tests/`
  - `skeleton/`을 지우고 `transcripts/`, `start/`, `session/`, `ends/`를 더했다.
  - `premises/`의 두 시험은 그대로 두고, 코덱으로 읽는 전제 시험 둘을 더했다.
  - `support/mod.rs`: 낡은 주석("`hbs_wire` is a skeleton here")을 지금에 맞췄다. 입력 저장소, 시뮬레이터 띄우기, 요청 본문 도우미를 더했다.

## 수용 기준별 근거

1. 26절의 항목이 모두 시험으로 닫혔다.
   - **대화록 다섯과 `sim_faults`:** `transcripts::{pass, fail_current, fail_teardown, foreign_setpoint, no_verdict, sim_faults}`.
     - 입력을 다이제스트 16진 64자 이름으로 저장하고, `connect_device`로 띄운다. 띄우는 조건은 `hbs_cli.md`와 같다: `Cooperative`, 빈 환경 `ExplicitOnly(vec![])`.
     - `> ` 줄마다 그 메서드와 `params`로 요청 하나를 보낸다. 칸은 `Method::class`대로다. 받은 원문을 `mask_transcript_line`으로 가려 `< ` 줄과 바이트로 견준다.
     - `foreign_setpoint`만 `board_a_foreign`이다.
     - `shutdown` 뒤 코드 0, stderr는 비어 있고, 시뮬레이터가 스스로 보낸 사건은 없다.
   - **stdin을 닫으면 0:** `ends::at_the_end_of_stdin_every_request_before_it_is_answered_and_the_code_is_0`. 요청 16개를 한 번에 쓰고 닫으면 모두 차례대로 답하고 0으로 끝난다. 빈 stdin도 0이다.
   - **`shutdown` 뒤 0, 그 뒤 줄은 읽지 않음:** `ends::after_shutdown_is_answered_no_later_line_is_read_and_the_code_is_0`.
   - **다이제스트가 틀린 입력 하나면 답 없이 2:** `start::every_failure_of_the_start_order_ends_with_code_2_before_serving`의 앞 두 사례(프로필, 모델). 사례마다 stdin에 `initialize`를 주어, 서빙했다면 답했을 것을 보인다. 같은 stdin의 대조 사례는 답을 받는다.
   - **다이제스트 이름으로 저장된 프로필을 서빙:** 모든 `transcripts::*`와 `session::*`가 그 저장소로 돈다. 모듈 주석에 적었다.
   - **18절의 사용 오류:** `start::every_usage_error_of_the_argument_vector_ends_with_code_2_before_serving`.
     - 사례: 빈 argv, 낱말만, 다이제스트 없음, 경로 없음, 다른 낱말, 다른 종류, 대문자 다이제스트, 접두어 없는 다이제스트, 남는 인자 둘, `type` 없음, `dut` 없음 둘, 다른 순서 셋, 두 번째 `dut`, 두 번째 `sim`, UTF-8이 아닌 낱말·종류·다이제스트 자리.
     - UTF-8이 아닌 경로는 받는다: `start::a_path_that_is_not_unicode_is_read_as_given`.
   - **19절의 실패:** 같은 시험의 15사례와 없는 파일 하나.
     - 사례: 읽지 못함, 다이제스트 둘, 타입의 TOML과 복호, `DuplicateType`, 프로필의 TOML과 복호, 모델의 있고 없음 두 방향, 모델의 TOML과 복호, `Missing`, `Ambiguous`(supply@1과 supply@2), 세계의 `UnknownRole`, 세계의 `Unsettled { at: 0 }`(13.5절 22행의 모델).
     - 손으로 고친 파일이 그 종류의 파일로 복호된다는 것을 같은 시험이 먼저 확인한다.
     - 모델 없는 프로필의 대조: `start::a_profile_without_a_model_starts_without_one`.
   - **22절의 거부:** `session::*` 다섯 시험. 종류, code, message, `detail`의 있고 없음만 단언한다.
     - `rejected`:
       - `params`: 없음, `{}`, 배열, 모르는 멤버.
       - `initialize`: 다른 `protocol`, 다른 레지스트리 다이제스트.
       - `device.open`: 모르는 `mode` 철자, `safe_only`, 다른 `driver`와 `address`, 비지 않은 `settings`, `unit`, `target`, 프로필에 없는 역할, 이미 열린 역할(닫은 뒤 포함).
       - 열리지 않은 장치: invoke, safe_plan, close, 닫은 뒤의 invoke.
       - `device.invoke`: 다른 `endpoint`, `channel` 없음과 다른 채널, 이름이 아닌 `verb`, 인자가 아닌 인자 이름, 읽기와 인자 없는 동작에 준 인자.
       - `arg_from_wire`의 `Err`: 다른 차원, 단위 없음, 단위 표에 없는 단위, 수가 아님.
       - 쌍둥이의 `Rejected`: 빠진 `limit`.
       - 안전 계획 항목: 다른 끝점과 채널, 타입에 없는 대상, 읽기인 대상, 이름이 아닌 대상, 지연, 유예.
       - 계획 없는 `device.safe`, 모르는 멤버가 든 `shutdown`.
       - 세계의 `Err` 둘: 읽기의 `Mismatch`(13.5절 25행의 모델), `sim.advance`의 `Unsettled`(13.5절 24행의 모델).
     - `unsupported`:
       - 묶음 A 밖 메서드(`params` 없음, 배열, 객체 모두).
       - 타입에 없는 멤버. 인자를 보지 않는다.
       - 쌍둥이에 항목이 없는 동작: `supply@1`에 쌍둥이 항목 없는 `erase`를 더한 타입 파일로 본다.
     - `out_of_range`: 뒤로 가는 `sim.advance`, 저장된 판보다 크지 않은 판 셋(같은 판, 작은 판, 0).
     - 오류 답이 아무것도 바꾸지 않음:
       - 거부 뒤의 첫 열기가 `d1`이다.
       - 거부 뒤의 설정값 되읽기가 시작 값이다.
       - `out_of_range` 뒤 읽기의 `t`가 그대로다.
       - 낡은 판을 거부한 뒤 `device.safe`가 이전 계획을 부른다.
       - `Unsettled` 거부 뒤에도 `299 999 999`로 갈 수 있고, 그 시각의 읽기가 답한다.
     - 그 밖의 21절 동작:
       - `initialize`의 답과 두 번째 `initialize`, `device.open`의 답 전체.
       - 빈 계획을 받는다. 계획은 저장된 채 남는다. 항목 순서대로 부른다.
       - 쌍둥이 항목이 없는 `erase`는 `commanded` 거짓이다.
       - 같은 시각의 `sim.advance`를 받는다.
       - `12000 mV` 인자가 받은 그대로 세계에 가고, 필드 단위로 `12 V`로 읽힌다.
       - 닫은 역할은 다시 열 수 없다.
   - **20절**
     - 알림과 짝 없는 응답에는 답하지 않고 아무것도 바꾸지 않으며 stderr에 한 줄씩 쓰고 서빙을 계속한다: `ends::a_notification_and_a_response_get_no_answer_and_change_nothing`.
     - 형식 위반 줄: `ends::a_line_that_is_not_a_message_gets_no_answer_and_serving_goes_on`.
     - 전송 실패의 코드 1: `ends::a_broken_input_ends_serving_with_code_1_after_the_answers_before_it`. 한도를 넘는 줄이고, 그 앞 요청의 답은 쓰였다.
   - **속성 시험:** 26절은 호스트 부분에 속성 시험을 요구하지 않는다. 이 크레이트에는 속성 시험이 없다.
2. `grep -rn NotInThisStage crates/hbs_simhost`는 아무것도 찾지 않는다. 골격 시험 `tests/skeleton/`은 `start/`(코드 2의 사례들과 그 대조), `transcripts/`, `ends/`로 바뀌었다.
3. 핵심 gate PASS(아래). 범위 파일의 `crate hbs_cli`의 시험 21개도 돌았다.
4. 1의 `transcripts::*`가 근거다. 모든 프로세스 시험은 `hbs_testkit::supervise`의 작업자로 돌고, 답, stdin의 끝, 종료로 촉발한다. 시간으로 단언하는 곳은 없다.
5. 답은 `Server::respond`로만 쓴다(`hbs_rpc`의 정렬된 키 인코더). 대화록의 바이트 같음이 키 순서를 본다: 정상 답은 `id, jsonrpc, result`, 오류 답은 `error, id, jsonrpc`다. 인자는 `arg_from_wire`, 답할 값은 `value_out_to_wire`이고, 값의 규칙을 이 크레이트에서 다시 쓰지 않았다.
6. 전제 시험 둘. 둘 다 `hbs_wire`의 `Body::decode`로 읽고 멤버 이름을 글자로 쓰지 않는다.
   - `premises::every_reading_answer_holds_the_fields_units_words_and_origin_that_supply_v1_declares`: 여섯 대화록의 읽기 답마다 필드 집합과 순서가 선언과 같다. `value_from_wire`가 선언에 대 받는다. 단위는 필드의 단위이고 출처는 읽기의 출처다. 동작의 인자는 그 동작의 인자이고 `arg_from_wire`가 받는다.
   - `premises::every_error_answer_has_the_kind_of_section_22_for_its_request_and_no_detail`: 요청에서 22절의 조건을 다시 세어 기대 종류를 정한다. 오류 답이 그 종류, code, message이고 `detail`이 없다. 오류 답의 수는 `sim_faults`의 넷이다.
7. `HostError::NotInThisStage`가 없다. `tests/support/mod.rs`의 주석을 고쳤다.
8. 별도 검토는 리드가 붙인다.

## 설계 결정과 이유

1. **역할은 세션마다 한 번 연다.** 21절 `device.open`의 "아직 열리지 않았다"를 H5("역할마다 한 번 연다. 장치 id는 다시 주지 않는다")대로 "이 세션에서 연 적이 없다"로 읽었다. 닫은 역할을 다시 열면 `rejected`다. 확인을 청한다(아래 1).
2. **보는 차례(22절, H8).**
   - 메서드가 묶음 A 밖이면 `params`를 보지 않고 `unsupported`다.
   - 그다음 `params`의 있고 없음과 복호(모르는 멤버, 모르는 철자 포함), 꼴과 장치(거부), `unsupported`와 `out_of_range`의 조건, `device.invoke`의 인자(거부)를 보고, 마지막에 세계를 본다.
   - 안전 계획의 항목 꼴은 "꼴"로 보아 판보다 먼저 본다. 그래서 낡은 판에 타입에 없는 대상이 있으면 `rejected`다. 시험이 이 차례를 본다.
3. **오류 답은 아무것도 바꾸지 않는다.**
   - `device.open`, `device.safe_plan`, `device.close`, `sim.advance`는 답을 먼저 짓고 그다음 상태를 바꾼다.
   - `device.invoke`의 동작과 `device.safe`는 세계의 답에서 결과를 지으므로 세계를 부른 뒤에 짓는다. 그 본문(`Invoked{done, {}}`, `SafeDone`)은 이 호스트가 넣는 값으로는 짓기가 실패하지 않는다. `Unencodable`은 아는 철자를 모르는 철자로 든 값, 객체가 아닌 `identity` 같은 경우에만 난다.
4. **`settings` = `{}`는 JSON의 빈 객체로 본다.** `hbs_rpc::object_fields`로 멤버가 없음을 보므로 괄호 사이의 공백은 받는다. 바이트 `{}`만 받으면 공백을 쓰는 다른 호스트를 이유 없이 거부한다.
5. **`TwinReply`의 뒤 갈래.** `#[non_exhaustive]`라 와일드카드 갈래가 필요하다. 이 판이 옮길 수 없는 쌍둥이의 답은 `rejected`로 답하고 `detail`에 그 사실을 적는다. 1단계에는 그런 답이 없다.
6. **오류 객체 자체를 지을 수 없으면** 답할 것이 없으므로 전송 실패(코드 1)로 끝낸다. 닿지 않는 길이지만 조용히 넘기지 않는다.
7. **`rejected`의 `detail`은 언제나 비어 있지 않다.** 쌍둥이의 글도 "the twin refuses the call: ..."로 감싼다. 결정 12절(S1-12, 2)의 "빈 `detail.text`는 알아듣지 못함"과 어긋나지 않게 하려는 것이다.
8. **stderr.**
   - 서빙하지 않고 끝날 때: `hbs-sim: 쓸 수 없음(서빙하지 않음): <argv 자리 또는 파일 경로>: <무엇>`. 진단은 종류, 바이트 범위, 메시지를 앞에서 여덟 개까지 적는다.
   - 전송 실패: `hbs-sim: 서빙 중에 전송이 끊김: ...`.
   - 알림, `Fault`, `Dropped`마다 한 줄.
   - 깨끗한 끝(0)에는 아무것도 쓰지 않는다. 24절의 "끝날 때의 한 줄"을 실패로 끝날 때의 줄로 읽었다. 대화록 시험이 깨끗한 세션의 stderr가 비어 있음을 본다.
   - 시작 실패 사례마다 stderr가 그 단계를 가리키는지는 임시로 출력을 찍어 한 번 확인했고, 그 변경은 되돌렸다. 시험은 글을 단언하지 않는다.
9. **받는 쪽에 오지 않는 사건**(`Event::Message`의 응답, `Stderr`, `StderrDropped`)은 stderr에 한 줄을 쓰고 계속한다. 계약 20에 따르면 받는 쪽의 응답은 `Fault(UnknownId)`로 오고, stderr 사건은 띄운 연결에만 있다.
10. **시험의 입력.** fixture 텍스트와 손으로 만든 다이제스트를 쓴다.
    - 시험이 손으로 고친 파일(모델 없는 프로필, `relay` 프로필, `supply@2`, `aux` 모델, 고를 수 없는 모델 둘, `running` 모델, `erase` 타입)의 다이제스트는 `hbs_files::digest`로 계산한다. 시험 대상(`hbs-sim.exe`)의 코드가 아니고, `hbs.exe`가 입력을 계산하는 크레이트다.
    - 가짜 다이제스트는 한 자리를 64번 되풀이했다.
11. **시험 도구.**
    - 통합 시험 대상은 하나다(`tests/hbs_simhost.rs`, 정책의 최대 1). 그 아래 모듈 여섯.
    - stdin을 한 번에 쓰는 실행(`run_bounded`)과, 요청을 하나씩 보내는 연결(`connect_device`)을 나눠 쓴다. 연결의 사건은 따로 된 스레드가 비운다. 알림과 응답은 `hbs_rpc`만 쓸 수 있으므로 연결로 보낸다.
    - 시험에서 전송 필드 이름을 글자로 쓰지 않는다. 요청은 `hbs_wire`의 타입 있는 본문을 `encode`하고, 답은 `decode`한다. envelope는 `Message::field("params" | "result" | "error")`로만 읽는다.
    - argv의 종류 낱말 `type`, `dut`, `sim`은 18절의 낱말이다. `type`, `dut`는 `wire-keys.txt`에도 있지만 키로 쓰지 않았다.

### 시험마다 잡는 변이

- `transcripts::*`:
  - 답의 어느 바이트든: 멤버 순서, 값의 철자와 단위, 출처, 시각과 시계, envelope 키 순서, 오류 객체.
  - 세계의 답: 규칙의 활성화, 모델의 시작 설정값.
  - `shutdown` 뒤의 코드.
  - 다이제스트 이름의 프로필이나 빈 환경에서 뜨지 못하는 호스트.
- `start::every_usage_error_…`: 18절의 순서와 개수 규칙을 느슨하게 받는 argv 해석.
- `start::every_failure_…`: 입력 일부로 서빙하는 호스트, 다이제스트를 보지 않는 읽기, 프로필의 `sim` 글을 풀어 쓰는 호스트, `Ambiguous`에서 첫 일치를 고르는 호스트, 서빙 전에 stdout에 쓰는 호스트.
- `start::a_path_…`: 경로를 UTF-8로 요구하는 호스트.
- `start::a_profile_without_a_model_…`: 모델 없는 세션을 거부하는 호스트.
- `session::initialize_and_open_…`: 세션 모양 밖의 열기를 받는 호스트, 거부가 장치 번호를 먹는 호스트, 두 번 여는 호스트, 공백 든 빈 객체를 거부하는 호스트, 다른 매니페스트를 받는 호스트.
- `session::invoke_…`: 인자 규칙을 다시 쓰거나 늦추는 호스트, 타입에 없는 멤버에서 인자를 먼저 보는 호스트(차례), 거부가 세계를 바꾸는 호스트, 인자의 단위를 바꾸는 호스트.
- `session::a_safe_plan_…`: `<=`를 `<`로 쓴 판 비교, 꼴보다 판을 먼저 보는 차례, 계획을 지우는 `device.safe`, 빈 계획을 거부하는 호스트, 항목 순서.
- `session::advance_close_shutdown_…`: 같은 시각을 거부하거나 뒤로 가는 시각을 받는 호스트, `out_of_range`가 시계를 움직이는 호스트, 묶음 A 밖에서 `params`를 읽는 호스트, 닫은 장치를 남기는 호스트, `params`가 틀린 `shutdown`에도 끝나는 호스트.
- `session::the_world_s_answers_…`: 세계의 `Ok(Unsupported)`를 다른 종류로 옮기거나 `commanded`를 언제나 참으로 쓰는 호스트, 세계의 `Err`를 다른 종류로 옮기거나 그때 시계를 움직이는 호스트.
- `ends::*`: stdin의 끝에서 받은 요청을 버리는 호스트, `shutdown` 뒤에도 읽는 호스트, 알림에 답하거나 그것을 실행하는 호스트, 형식 위반 줄에서 멈추는 호스트, 깨진 입력을 깨끗한 끝(0)으로 보는 호스트.
- `premises::every_reading_answer_…`: 대화록의 읽기 답이나 동작의 인자가 `supply_v1()` 선언과 어긋나는 fixture.
- `premises::every_error_answer_…`: 22절과 다른 종류의 오류 답이나 `detail`이 있는 오류 답이 든 대화록.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S1-14\scope.txt base=49f9e9cdb08e6d4da18f5336fd597aea0b1f95b8; 14 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 14 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 172 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 631 files outside legacy/ (631 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 87 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_simhost]; crate entries [hbs_cli]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 291 file(s) from 22 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
     Running tests\hbs_cli.rs (target\debug\deps\hbs_cli-481f6305d8c52c76.exe)
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
     Running unittests src\main.rs (target\debug\deps\hbs_sim-5cc5c303fe598505.exe)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests\hbs_simhost.rs (target\debug\deps\hbs_simhost-50f05d29f333491e.exe)
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.34s
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

커밋 `7526549` 위에서 다시 돌린 출력이다. 전체 출력은 `D:\hbstudio-wt\n3\target\s1-14-gate.txt`에 있다. `NotInThisStage` 87회는 다른 크레이트의 것이고 `hbs_simhost`에는 없다.

## 계약과 다른 점, 남은 것

- 계약 표면(argv, 종료 코드, 메서드의 답, 오류 종류)은 계약 그대로이고, 다른 점은 없다.
- **받는 큐의 넘침.**
  - 처음에 `pass`의 요청 37개를 stdin에 한 번에 쓰는 시험을 썼더니 코드 1로 끝났다.
  - 원인: `serve_stdio`의 받는 큐는 `EVENT_CAPACITY`(16)이다. 답을 기다리지 않고 그보다 많이 앞서 쓴 부모는 큐를 넘치게 하고, `Fault(QueueFull)` 뒤 `Ended` 없이 스트림이 끝난다.
  - 23절의 "받는 큐의 넘침 → 1" 그대로라 호스트가 맞다. 시험을 16개 이하로 고쳤다.
  - `hbs.exe`는 요청 하나를 쓰고 답을 기다리므로(계약 21) 이 한도에 닿지 않는다. S1-15와 문서가 알면 좋을 성질이다(아래 요청 2).
- **시험으로 닫지 못한 길.**
  - 19절 10단계 `serve_stdio`의 실패: 감독기와 `run_bounded`는 언제나 파이프를 준다. stdin이나 stdout 핸들이 없는 프로세스를 띄울 길이 시험 도구에 없다.
  - `value_out_to_wire`의 `Err`(답할 값을 지을 수 없음): 쌍둥이가 내는 값(양과 낱말)으로는 닿지 않는다.
  - 사건 읽기의 `unsupported`: 1단계 타입 파일은 `class = "event"`를 받지 않는다(`hbs_catalog`의 `not-supported-yet`). 쌍둥이 항목이 없는 동작의 `unsupported`는 닫았다.
  - `Event::Dropped`의 stderr 줄과 `device.safe`의 `Urgent` 분류: 버림과 칸은 시점에 따라 달라서 결정적으로 촉발할 길이 없다. 분류는 `hbs_wire`의 `Method::class`를 그대로 쓴다.
  - stdout 쓰기 실패의 코드 1: 부모가 자식 stdout의 읽는 끝만 닫을 수단이 `hbs_rpc`에 없다. 깨진 입력(한도를 넘는 줄)의 코드 1은 닫았다.
  - 끝 줄바꿈 없는 마지막 바이트: `hbs_rpc`가 `UnterminatedLine`의 `Fault` 끝으로 알리므로 같은 코드 1이다. 시험하지 않았다.
- 끝날 때의 안전 계획 실행, `SafeOnEof`, 묶음 B는 이 단계에 없다(27절). 만들지 않았다.

## 의존성과 lock 변경

없음. `Cargo.toml`과 `Cargo.lock`을 고치지 않았다. 시험은 이미 있는 일반 의존(`futures`, `hbs_rpc`, `hbs_wire`, `hbs_files`, `hbs_schema`, `hbs_bench`, `hbs_catalog`)과 dev 의존(`hbs_testkit`, 두 fixture 기능)만 쓴다.

## 리드에게 요청

1. **읽기 확인: 역할은 세션마다 한 번 연다.** 21절 `device.open`의 "아직 열리지 않았다"를 H5대로 "이 세션에서 연 적이 없다"로 구현했다. 닫은 뒤 다시 열면 `rejected`다. 뜻이 "지금 열려 있지 않다"였다면 `session.rs`의 한 줄과 `session::advance_close_shutdown_and_methods_outside_bundle_a`의 단언 한 줄을 바꾸면 된다.
2. **문서 후속: 받는 큐.** 받는 쪽은 `EVENT_CAPACITY`보다 많이 앞서 쓴 요청을 받지 못하고 코드 1로 끝난다. 다음 둘을 적을지 판단을 청한다.
   - `hbs_sim.md` 20절 "차례"나 23절에 이 한도를 적는 것.
   - S1-15의 brief에 "`hbs.exe`는 시뮬레이터에 요청을 하나씩 쓰고 답을 기다린다"가 이 성질에 기댄다는 것을 적는 것.
3. **문서 후속: 낡은 글.** 다음 셋은 본문이 채워진 지금과 맞지 않는다. 리드의 문서 꾸러미에 넘긴다.
   - `hbs_sim.md` 17절의 "상태: 골격 … 24절의 서빙하지 않음으로 끝난다".
   - 24절 끝의 "골격은 어떤 argv에도 … 코드 2로 끝난다".
   - 27절 표의 첫 행.
4. **읽기 확인: 깨끗한 끝의 stderr.** 24절의 "끝날 때의 한 줄"을 실패로 끝날 때(1, 2)의 줄로 읽었다. 그래서 깨끗한 끝(0)에는 아무것도 쓰지 않고, 대화록 시험이 깨끗한 세션의 stderr가 비어 있음을 단언한다.
