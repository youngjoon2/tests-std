# S1-15 보고
- rev: 14 | package: S1-15 | status: done
- branch: pkg/S1-15 | commit: 042f23a0f3b56e7ba7532968b40d2465503a0d10 | gate: PASS

## 변경 요약

`hbs_cli`의 골격 자리를 모두 채웠다. `UsageError::NotInThisStage`, `CliError::NotInThisStage`, 8.6절의 골격 줄을 없앴다(gate scans: "stage-stub marker NotInThisStage found 0 time(s)"). 공개 표면(시그니처, 파생 trait, 남은 오류 갈래)은 계약 그대로다.

소스(`D:\hbstudio-wt\n1\crates\hbs_cli\src\`):
- `command.rs`: `parse_args`. 3.3절의 두 표, 빠진 것을 보는 순서, 자리와 상관없는 `NotUnicode`.
- `load.rs`: 6.1절 0~6번. 테스트 파일, DUT 프로필(파일 이름 규칙), 모델(`resolve_sibling`), 설치의 타입 파일을 스스로 읽고 복호한다. 레지스트리 다이제스트와 실행 입력 다이제스트를 계산하고 계획을 짓는다. 실패하면 그때까지 읽은 파일의 진단(7.3절)을 쓰고 8.2절의 메시지를 쓴다.
- `run.rs`: 7~9번과 14번.
  - 실행 폴더: id는 `00000001`부터, `Exists`면 다음 수, 많아야 16번.
  - 입력 저장, 머리, `refused`, 테스트 없음.
  - 기록 다시 읽기와 fold, 결과 줄, 종료 코드, `Output`.
- `session.rs`: 10~13번.
  - 띄우기, `initialize`, 역할 열기.
  - 엔진 구동: 효과마다 교환 하나, 호스트의 `now`.
  - 끝내기: `device.close`, `shutdown`, stdin 닫기, `reap_within`.
  - 호스트 고장: `launch_failed`, `handshake_failed`, `open_failed`, `sim_not_exited`.
  - 저장·엔진 오류 때의 안전화.
- `link.rs`: 연결을 혼자 쥔다.
  - `connect_device`로 띄운다: 빈 환경, `Cooperative`, 받은 메시지는 모두 `Lossy`.
  - 요청을 하나 쓰고 `sim_reply`까지 기다리는 미래(`Waiting`)가 그동안 `Events`를 비운다.
  - 장비 호출의 입구는 `CheckedCall`을 값으로 받아 `into_parts`로 열고 `device.invoke`로 한 번 보낸다.
  - 응답 대응표의 표 시험이 이 파일에 있다(설계 결정 2).
- `reply.rs`: 11절 응답 대응표. 대상은 `initialize`, `device.open`, `device.safe_plan`, `device.invoke`, `device.safe`, `sim.advance`, `device.close`·`shutdown`이다.
- `why.rs`: 이유 한 값(`Why`)이 둘을 함께 준다. 기록의 `Detail`(`hbs_record.md` 5.4절)과 8.5절의 `<까닭>`이다.
- `text.rs`는 8.2~8.5절의 메시지 표다. `diagnostic.rs`는 7.3절의 진단 줄과 위치, `output.rs`는 7.1·7.2절의 결과 줄, `utc.rs`는 `started_utc`다.
- `main.rs`: 2.1절의 실행 파일. 8.1절의 메시지와 사용법 줄을 쓰고, 자기 경로를 모를 때 8.5절의 줄을 쓴다.

시험(`D:\hbstudio-wt\n1\crates\hbs_cli\tests\`, 대상 하나): `skeleton/`을 지우고 동작의 시험으로 바꿨다.
- `args/`: 3.3절.
- `binary/`: 실행 파일의 8.1절과 적재 오류.
- `load/`: 8.2절. 프로세스 없이 `run`을 부른다.
- `results/`: 실패하는 출력, 모델 없는 프로필, 만들 수 없는 `out`, 띄우지 못하는 시뮬레이터.
- `scenarios/real.rs`: 시뮬레이터 시나리오 일곱을 진짜 `hbs-sim.exe`로 돈다.
- `scenarios/peer.rs`: 재생 상대. 대화록 다섯의 일지, `peer_faults`, `sim_lost`, 멈춤 시험, 인사 실패와 열기 실패.
- 그대로 둔 것과 고친 것:
  - `link/`는 그대로다.
  - `scenarios/mod.rs`의 표에 기준 기록 필드를 더했고, 실제 실행과 견주는 데 쓴다.
  - `exit/`에서는 골격 갈래 한 줄을 뺐다.

## 수용 기준별 근거

1. 16절의 항목:
   - **시뮬레이터 시나리오 일곱**: `scenarios::real::{pass, fail_current, fail_teardown, limit_static, foreign_setpoint, nothing, no_verdict}`.
     - `supervise` 아래에서 `run_bounded`로 돈다. 설치 배치는 한글과 공백이 든 폴더(`설치 폴더`, `프로젝트 폴더`, `기록 폴더`)에 짓는다.
     - 종료 코드는 각 시나리오의 표 값이다: 0, 1, 1, 2, 2, 3, 0.
     - `run.jsonl`을 `mask_header` 뒤에 기준 기록과 바이트로 견준다.
     - stdout 줄을 10절의 줄과 폴더 줄까지 바이트로 견준다.
     - stderr에서 10절의 진단 줄(시작과 끝)과 `hbs:` 줄을 정확히 본다.
   - **재생 상대**: `scenarios::peer::{pass, fail_current, fail_teardown, foreign_setpoint, no_verdict}`.
     - 일지의 받은 줄을 대화록의 `> ` 줄과 `mask_transcript_line` 뒤에 견준다.
     - 일지의 인자가 `--input type|dut|sim <다이제스트> <out>\inputs\<16진>`인지 본다.
     - `peer_faults`와 `sim_lost`는 기준 기록을 주고 종료 2다.
   - **멈춤 시험**: `scenarios::peer::a_simulator_that_does_not_answer_is_lost_at_the_deadline`.
     - `! exit 1`을 `! hold`로 바꾸고 `sim_reply` 3 s로 `run`을 부른다.
     - 기록은 `events_sim_lost()`와 같다. 다른 점은 걸린 읽기와 `fault`의 자세한 것이 `deadline`인 것뿐이다.
     - 일지를 보면 그 뒤에 보낸 요청이 없다.
   - **표 시험**:
     - `link::tests::every_reply_of_the_peer_faults_session_maps_as_the_table_says`: 대화록의 응답 19개.
     - `every_reply_of_the_variants_maps_as_the_table_says`: 묶음 A `variants.lines`의 응답 줄 전부.
     - 그 밖에 빈 `detail`, `sim.advance`, 열기 응답의 모양.
   - **3.3절과 8절의 행마다 사례 하나**:
     - 3.3절: `args::*`.
     - 8.2~8.5절의 모든 행: `text::tests::*`.
     - `<까닭>` 표: `why::tests::*`.
     - 실행 파일 경로를 모름: `main.rs`의 `tests`.
     - 8.1절의 모든 행과 짝 없는 서로게이트: `binary::every_usage_error_is_its_message_and_the_usage_line_with_code_2`. 진짜 `hbs.exe`로 돈다.
     - 8.2절에서 요청으로 만들 수 있는 행: `load::*`.
   - **쓰기가 실패하는 `out`**: `results::an_output_that_fails_keeps_the_exit_code_of_the_fold`. `Output { code: NothingRan }`이고 `exit_code`는 3이며 기록은 온전하다.
   - **실제 끝 이유**:
     - `scenarios::peer::sim_lost`: `stdout_closed`.
     - 멈춤 시험: `deadline`.
     - `why::tests::every_end_reason_of_the_connection_has_its_own_word`: `EndReason`의 갈래마다 낱말.
   - **실행 파일 찾기**: `CARGO_BIN_EXE_hbs`의 폴더에서 찾고, 없으면 파일 이름을 대며 실패한다(`support::built`).
   - **속성 시험**: 이 크레이트에는 없다. `proptest` dev 의존이 없고 16절도 요구하지 않는다.
2. `NotInThisStage`가 없다(위). `tests/skeleton/`은 `args/`, `binary/`, `load/`, `results/`, `scenarios/real.rs`, `scenarios/peer.rs`로 바뀌었다.
3. 핵심 gate가 PASS다(아래). `scope.txt`의 `crate` 항목인 `hbs_simhost`, `hbs_run_store`, `hbs_wire`의 시험도 함께 돌았다.
4. 메시지 표의 코드는 이 base에서 썼다. 아래 크레이트에 `NotInThisStage`가 없고, 코드가 그 오류 열거를 빠짐없이 `match`한다. `tests/link/`는 그대로다. `tests/scenarios/`의 기대 줄로 실제 stdout을 견준다.
5. 16절의 특정 항목:
   - 유니코드가 아닌 인자: `args`, `binary`.
   - 유니코드가 아닌 경로, 요청과 설치 둘 다: `load::a_path_that_is_not_unicode_is_refused_not_written_as_another_text`.
   - `Output`의 코드, 실제 끝 이유, `<까닭>` 표: 1을 보라.
   - `device.open`의 채널 하나:
     - `link::tests`가 두 채널 응답과 빈 채널 응답을 본다.
     - `scenarios::peer::a_device_opened_with_two_channels_is_open_failed_and_the_session_is_shut_down`이 진짜 프로세스로 `open_failed`, `shutdown`, 종료 2를 본다.
6. 빈 `detail.text`는 `reply::answered`가 받지 않는다. 그 답은 받은 원문을 지닌 `not_understood`다(`link::tests::an_error_reply_with_an_empty_detail_is_not_understood`). 호스트가 짓는 다른 글도 비지 않는다(설계 결정 6).
7. `Link::exchange`는 요청 하나를 쓰고 그 답이나 한도까지 기다린 뒤에 돌아온다. 엔진의 교환도 언제나 하나다.
8. 시나리오 실행은 1의 `scenarios::real`과 `scenarios::peer`다. 실제 장비, 포트, 바깥 네트워크를 열지 않는다. 대상은 `RunTarget::Simulated`뿐이고 실장비 연결과 무장의 스위치는 없다.
9. `scenarios::real`의 `assert_digests`가 시뮬레이터 시나리오 일곱과 재생 상대 일곱에서 본다:
   - 머리의 `registry`와 `input_digest`가 `runs.txt`의 `registry.txt`, `run_<id>.txt` 값과 같다.
   - 그 글의 다이제스트가 그 값이다.
   - 그 글이 머리의 입력 다이제스트(시험, 프로필, 모델)와 레지스트리로 지은 줄과 같다.
10. 별도 검토는 주도 세션의 몫이다.

## 설계 결정과 이유

1. **모듈.** `device.invoke` 메서드 이름, 연결, `CheckedCall`을 여는 일은 `link.rs`에만 있다(`tests/link`가 본다). `reply.rs`(응답 해석), `why.rs`(이유의 낱말), `text.rs`(글)는 연결을 모른다. `session.rs`는 `link.invoke`가 돌려준 `CallParts`(번호, 종류, 역할, 멤버)로 응답을 엔진 입력으로 바꾼다.
2. **표 시험의 자리.** 대화록에서 invoke 요청을 가려 `Invoke` 본문을 읽어야 한다. `link.rs` 밖의 파일은 그 이름을 쓸 수 없으므로 `src/link.rs` 안의 `#[cfg(test)]` 모듈에 두었다. 대응 함수는 `pub(crate)`라 통합 시험에서 부를 수 없고, 공개 표면은 넓히지 않았다. 같은 까닭으로 8절의 글도 각 모듈의 단위 시험이 본다.
3. **기다림.** `wait_until`은 미래 하나만 구동한다. 그래서 `PendingResponse`와 `Events`를 함께 폴링하는 미래 `Waiting`을 만들었다. 끝낼 때는 `reap_within` 뒤에 남은 사건을 기다리지 않고 비운다(no-op waker).
4. **이유 하나에 낱말과 글 하나(`Why`).** 기록의 자세한 것과 8.5절의 `<까닭>`이 서로 다른 말을 할 수 없다.
   - `EndReason::Fault(e)`: `e.kind`가 `Read`면 `pipe_read_failed`, `Write`면 `pipe_write_failed`, 그 밖은 `connection_fault`.
   - 쓰기 전 거절이 `Closed`이고 연결의 끝 이유가 있으면 그 낱말, 아니면 `transport`.
5. **`unreachable!`는 깨진 내부 불변식에만 썼다(ER-5).**
   - 엔진이 열지 않은 역할을 부른다.
   - 엔진이 이 판에 없는 효과를 내거나 끝 효과 없는 목록을 낸다(`hbs_engine.md` 4.1절).
   - fold를 지난 기록의 첫 줄이 머리가 아니다.
   - 판정 이유가 이 판의 표에 없다.
   - `parse_args`가 `run` 아닌 명령을 낸다.
   - 진단 범위가 그 파일의 글자 경계가 아니다.
   - `valid_up_to` 앞의 바이트가 UTF-8이 아니다.
   - 외부 입력에서 온 위치는 다르게 다룬다. TOML 해석기의 오류 범위가 글자 경계가 아니면 panic하지 않고 8.2절의 "범위 없음" 꼴을 쓴다.
6. **기록이 받지 않는 글을 짓지 않는다(결정 12절).** 빈 `detail`처럼 `initialize` 답의 빈 `manifest_sha256`도 알아듣지 못한 답으로 다룬다. 빈 `text`는 `encode_line`이 거절하기 때문이다. 호스트가 짓는 그 밖의 글은 비지 않는다: `hbs_rpc` 오류의 `Display`, `hbs_wire` 거절의 글, 받은 원문, 받은 수.
7. **`err` 쓰기 실패.** `err`에 쓰지 못해도 알리지 않는다(`text::say`). 메시지가 갈 곳이 그것뿐이고, 기록과 종료 코드는 그것에 기대지 않는다. `out`에 쓰지 못한 것은 `Output`이다.
8. **진단 줄의 순서.** 진단은 파일마다 모아 두고 7.3절의 순서(테스트 파일, 프로필, 모델, 타입)로 쓴다. 쓰는 자리는 6번의 끝이나 실패한 자리다. 테스트 파일의 진단은 계획을 지었으면 계획의 진단으로 바꾼다. 계획의 진단이 스크립트의 진단을 담는다.
9. **`started_utc`.** `SystemTime`의 초를 내림하고, 날짜는 400년 주기 산술로 짓는다. H. Hinnant가 설명한 civil-from-days 방법을 보고 직접 썼고 가져온 코드는 없다. 0~9999년 밖이면 꼴이 맞지 않아 저장소가 `InvalidName`으로 거부한다.
10. **실행 id.** 16번 시도는 `run.rs`의 `create_folder`에 있다. 단위 시험 `run::tests`가 1부터 시작함, 다음 수로 넘어감, 16번째 `Exists`와 그 폴더 이름을 본다.
11. **시험의 프로세스.**
    - 프로세스를 띄우는 시험은 모두 `supervise` 아래다.
    - 프로세스 없이 끝나는 `run` 시험(`load`, `results`)은 `scratch_dir`에서 돌고 끝나면 지운다.
    - 멈춤 시험과 인사 실패·열기 실패 시험은 `run`을 작업자 안에서 직접 부른다. 재생 상대는 `hbs_rpc`가 띄우고 작업자의 Job에 든다.
12. **시험 대상의 `unwrap`.** 뿌리에 `#![expect(clippy::unwrap_used, reason = ...)]`를 두었다(`hbs_simhost`의 시험과 같다). 도우미 함수의 `unwrap`도 시험의 실패다.
13. **변이 확인.** `HOST_NAME`을 일부러 바꿔 보았다. 재생 상대 시험 전부가 실패했고, 되돌렸다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S1-15\scope.txt base=09904b8d3af62a85496d88fb3e224c6c48da6f89; 25 changed path(s)
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 25 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 194 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 689 files outside legacy/ (689 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_simhost, hbs_run_store, hbs_wire]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 380 file(s) from 26 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
test result: ok. 25 passed; 0 failed; ... (hbs_cli lib)
test result: ok. 1 passed; 0 failed; ...  (hbs bin)
test result: ok. 57 passed; 0 failed; ... finished in 3.32s (hbs_cli tests)
test result: ok. 29 passed / 27 passed / 85 passed (hbs_simhost, hbs_run_store, hbs_wire)
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋 전 작업 트리에서 돌렸고, 통과한 트리를 그대로 커밋했다. 작업 트리는 깨끗하다. 전체 로그는 `D:\hbstudio-wt\n1\target\gate-s1-15.log`에 있다.

## 계약과 다른 점, 남은 것

계약의 표면과 글은 바꾸지 않았다. 계약이 정하지 않아 직접 고른 읽기는 아래와 같고, 확인이 필요하다.

1. **`<이름>.dut.toml`.** 8.2절 프로필 파일 이름 행의 `<이름>`은 채울 이름이 없는 자리다(이름을 얻지 못한 오류이므로). 글자 그대로 `<이름>.dut.toml`을 쓴다.
2. **여러 줄의 TOML 오류 글.** `Syntax::detail`(toml_edit의 글)에는 줄바꿈이 들 수 있다. 8.2절이 "그대로"라 하므로 바꾸지 않았다. 그러면 "두 줄" 꼴이 셋 이상이 된다. 한 줄로 보일지(S1-14b처럼 기호로 바꿀지)는 계약이 정할 일이다.
3. **끝내는 요청에서 연결이 끝난 때.** `device.close`·`shutdown`(그리고 안전화 순서의 `device.safe`)이 쓰이기 전에 거절되거나 답 전에 연결이 끝나는 경우가 8.5절 표에 없다. 기록에는 쓰지 않고 `hbs: 시뮬레이터와의 연결을 잃었다: <까닭>`을 쓴 뒤 요청을 더 보내지 않는다.
4. **저장·엔진 오류 뒤 안전화의 `device.safe` 답.** 기록하지도 판단하지도 않는다. 답이 없거나 연결이 없으면 3의 글이나 한도의 글을 쓰고 멈춘다. 6.1절의 "연 역할마다 `device.safe`, `device.close`, `shutdown`"은 이 순서로 읽었다: 모든 역할의 `device.safe`, 그다음 모든 역할의 `device.close`, 그다음 `shutdown`.
5. **호스트 고장 줄에는 `at`과 `clock`이 없다.** `launch_failed`, `handshake_failed`, `open_failed`, `sim_not_exited`는 엔진 시계가 돌기 전이나 엔진이 끝난 뒤에 생긴다(`hbs_record.md` 4.2절: "`at`은 엔진 시계가 돌고 있을 때").
6. **빈 다이제스트.** `initialize` 답의 `manifest_sha256`이 빈 글이면 `{kind: manifest}`가 아니라 `not_understood`다(설계 결정 6).
7. **폴더를 만든 뒤 실패한 `create_run`.** 결정 15절(S1-13의 2)의 경우다. 호스트는 그 폴더를 모르므로 "기록이 미완이다" 줄 없이 저장 오류만 쓴다. 남은 빈 폴더 때문에 같은 초의 다음 실행은 다음 id를 쓴다.
8. **`read_input`의 `PathForm`.** `read_input`은 `PathForm`을 주지 않는다. 그 갈래의 글은 `profile_name_of`의 행을 쓴다. 모델 경로의 글은 위치를 아는 다른 함수가 짓는다.
9. **`run`으로 만들 수 없는 8절의 행.** 아래 행은 글을 단위 시험으로만 본다.
   - `Registry(DuplicateType)`: 설치가 타입 파일을 하나만 이름 짓는다.
   - `Syntax { range: None }`.
   - 저장소의 `Exists`(16번), `Write`, `Read`, `Line`, `UnknownFields`, `SourceMismatch`, `InvalidName`, `DigestMismatch`.
   - 찢긴 기록, 엔진 오류, fold 오류, 실행 파일 경로를 모름.
   - 다만 `Exists`의 16번은 `create_folder`의 단위 시험이 실제 폴더로 본다.
10. **`overflowed`.** `Event::Dropped`와 `StderrDropped`의 `overflowed`(수가 하한이라는 표시)는 8.5절의 글에 자리가 없어 수만 쓴다.
11. **칸 고르기.** `MessageClass`가 `#[non_exhaustive]`라, `Urgent`면 긴급 칸이고 그 밖은 모두 일반 칸이다. 1단계 메서드 가운데 긴급은 `device.safe`뿐이다.
12. **Windows 전용 API.** 시험이 `OsStringExt::from_wide`를 쓴다. 제품이 Windows용이다.
13. **문서 갱신 거리(S1-D3):**
    - `hbs_cli.md`의 상태 줄, 2절의 골격 표, 15절의 첫 행.
    - 17절의 시험 목록: `skeleton` 대신 `args`, `binary`, `load`, `results`, `scenarios/real`, `scenarios/peer`, 그리고 `src`의 단위 시험.
    - 위 1~8의 읽기.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. "계약과 다른 점" 1~8의 읽기를 확인해 주기 바란다. 특히 2(여러 줄의 TOML 오류 글)와 3(끝내는 요청 중 연결이 끝난 때의 글)은 계약에 해당 행이 없다.
2. 13의 문서 갱신을 S1-D3에 넣어 주기 바란다.
3. 위 보고를 `D:\hbstudio-wt\coord\packages\S1-15\report.md`로 옮겨 주기 바란다. 이 에이전트의 파일 쓰기가 막혔다.
