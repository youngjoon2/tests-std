# S1-14 검토
- reviewed_commit: 7526549d5a4cf960db3e8dfde00b2898d3ca7ed8 | base: 49f9e9cdb08e6d4da18f5336fd597aea0b1f95b8 | verdict: PASS

## 수행한 검증

- 읽은 것: `AGENTS.md`(worktree), `brief.md`, `scope.txt`, `hbs_sim.md` 13.4~13.5절과 17~27절, `hbs_wire.md`의 4, 6, 7, 9, 16절 관련 줄, `hbs_rpc.md`의 받는 쪽 연결·분류·큐·끝남 절, `hbs_testkit.md` 1~3절, `packages\S1-C\decisions.md`.
- `git diff 49f9e9c...7526549`를 끝까지 읽었다(14파일, src 6, tests 8). 모두 `scope.txt`의 `path` 줄 안이다. `Cargo.toml`, `fixtures\`, `packs\`, `docs\`는 바뀌지 않았다.
- 정적 확인: `hbs_simhost`에 `NotInThisStage`가 없다. `tests/support/mod.rs`의 낡은 주석("`hbs_wire` is a skeleton here")이 없어졌다. src에 `unwrap`, `expect`, `allow`, `println`, 파일 IO, 환경 변수 읽기, 프로세스 띄우기가 없다. 시험에 sleep, 시각 단언이 없다. 시험의 문자열 리터럴을 `tools/policy/wire-keys.txt`, `wire-fields.txt`의 이름과 대 봤다: 키로 쓴 곳은 `hbs_rpc` 봉투(`params`, `result`, `error`)뿐이고 나머지(`type`, `dut`, `sim`, `inputs`)는 argv 낱말과 폴더 이름이다.
- 의존 크레이트의 사실을 원문에서 확인했다: `hbs_files::registry_digest`는 줄을 정렬한다. `hbs_rpc`의 `encode`는 256 KiB를 넘는 프레임을 `LineLimit`으로 거절한다. `Events`는 큐 초과 때 `Fault(QueueFull)` 뒤 `Ended` 없이 끝난다. `hbs_files::parse_toml`의 `detail`은 toml_edit 0.22.27의 `message()`이고, 그것은 winnow 0.7.15 `ContextError`의 Display다.
- cargo는 돌리지 않았다(9절 3). gate는 worktree의 `target\s1-14-gate.txt`를 읽었다: `[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)`, `hbs_simhost` 24 통과, `hbs_cli` 21 통과. 로그 시각(13:07)은 커밋 시각(13:06:44) 바로 뒤이고 작업 트리는 깨끗하다.
- 새 시험마다 잡는 변이:
  - `transcripts::*`(6): 답의 바이트 하나(멤버 순서, 값의 철자와 단위, 출처, `t`와 시계, 봉투 키 순서, 오류 객체), 규칙 활성화 시각, `F`의 시작 설정값, `shutdown` 뒤의 코드 0, 다이제스트 이름의 프로필, 빈 환경.
  - `premises::every_reading_answer_...`: 대화록의 읽기 답이 `supply_v1()`의 필드 순서, 단위, 낱말, 출처와 어긋남. 동작 인자가 선언된 인자가 아님.
  - `premises::every_error_answer_...`: 대화록 오류 답의 종류가 22절과 다름, `detail`이 붙음, 22절이 오류로 답하라는 요청이 결과로 답됨.
  - `start::every_usage_error_...`: 18절 각 꼴을 받아들이는 변이(두 번째 `dut`, `dut` 앞의 `sim`, 대문자 다이제스트 등). stdin의 `initialize`가 서빙 여부를 드러낸다.
  - `start::a_path_that_is_not_unicode_...`: 경로를 UTF-8로 요구하는 변이.
  - `start::a_profile_without_a_model_...`: `--input sim`을 늘 요구하는 변이.
  - `start::every_failure_of_the_start_order_...`: 다이제스트를 보지 않음, 겹친 타입 id나 주 버전 둘을 받음, 모델의 있고 없음 어긋남을 받음, 세계 오류로도 서빙함.
  - `session::initialize_and_open_...`: 다른 `manifest_sha256`이나 판을 받음, 1단계 밖 열기를 받음, 거부가 장치 번호를 씀(`d1`이 아님), 다시 열기를 받음.
  - `session::invoke_refuses_...`: 인자 확인보다 `unsupported`가 늦음, 선언 밖 인자를 무시함, 단위를 버림(12000 mV가 12000 V가 됨).
  - `session::a_safe_plan_...`: 같은 판을 받음, 판을 꼴보다 먼저 봄, `device.safe`가 계획을 지움, 항목 순서가 바뀜, 읽기를 `target`으로 받음.
  - `session::advance_close_shutdown_...`: 같은 시각을 거부함, 값의 `t`가 [지금, 지금]이 아님, 묶음 A 밖에서 `params`를 읽음, 닫은 장치나 닫은 역할을 받음, `{}`가 아닌 `shutdown`을 받음.
  - `session::the_world_s_answers_...`: 세계의 `Ok(Unsupported)`를 다른 종류로 옮김, `commanded`가 늘 참, 세계 오류가 시계를 움직임.
  - `ends::*`(5): EOF 앞의 요청을 버림, `shutdown` 뒤의 줄에 답함, 형식 위반 줄에서 멈춤, 끊긴 입력을 코드 0으로 끝냄, 알림을 실행하거나 알림에 답함.

## 수용 기준 대조

| 기준 | 판단 | 근거 |
|---|---|---|
| 1. 26절의 항목이 모두 시험으로 닫혀 있다. 속성 시험은 `failure_persistence: None` | 충족. 이 크레이트에는 속성 시험이 없고 26절도 요구하지 않는다 | 대화록 여섯: `tests/transcripts`. stdin 닫힘과 `shutdown` 뒤 코드 0: `ends`, `transcripts`. 틀린 다이제스트 코드 2와 빈 stdout: `start`. 다이제스트 이름의 프로필: `support::store`와 `transcripts`. 18·19·22절 사례: `start`, `session`(19절 10은 "계약의 문제" 1) |
| 2. `NotInThisStage`가 없고 골격 시험이 동작 시험으로 바뀜 | 충족 | `tests/skeleton/` 삭제. grep 결과 0 |
| 3. 핵심 gate 통과(`hbs_cli` 포함) | 충족(로그로 확인) | `target\s1-14-gate.txt` |
| 4. 대화록을 요청 하나씩 보내 바이트 비교, 감독기 아래, 사건으로 촉발 | 충족 | `connect_device`(`Cooperative`, 빈 환경), `mask_transcript_line`, 모든 프로세스 시험이 `supervised(..)`로 시작한다 |
| 5. 봉투 키 정렬, `arg_from_wire`·`value_out_to_wire` 사용 | 충족 | `session.rs` 336, 363행. 키 순서는 `hbs_rpc`의 `BTreeMap` 인코더가 쓰고 대화록 바이트 비교가 확인한다 |
| 6. `tests/premises/`에 코덱 전제 시험, 묶음 A 멤버 이름을 글자로 쓰지 않음 | 충족 | 새 시험 둘. 기존 둘은 그대로다. 멤버는 `hbs_wire` 구조체로만 읽는다 |
| 7. `HostError::NotInThisStage` 제거, 낡은 주석 정리 | 충족 | `main.rs`, `support/mod.rs` |
| 8. 별도 검토 | 이 문서 | |

계약 대조(17~25절): 시작 순서 1~10, 모델 있음과 없음 규칙(H2), `Found`만 받음, 단위 표 `product()`, 경고를 쓰지 않음, 분류(`device.safe`는 `Urgent`, 그 밖의 요청은 `Normal`, 알림은 `Lossy`), 하나씩 처리하고 `Receipt` 뒤 다음 사건, 메서드 표와 21.1의 옮김, 22절의 보는 차례(꼴과 장치 → `unsupported`·`out_of_range` → 인자 → 세계), 오류 답이 상태를 바꾸지 않음(본문을 인코드한 뒤에 상태를 바꾼다), 23·24절 끝남과 코드가 문서와 맞다.

## 결함

F1 [경미] `crates/hbs_simhost/src/start.rs` 183~191행(`describe`, `TomlError::Syntax`). `hbs_sim.md` 24절 "stderr에는 20절의 줄과 끝날 때의 한 줄만 쓴다", 23절 "stderr에 한 줄".
   실패 방식: 문법이 틀린 TOML 입력(예: 타입 파일 `[a]` 아래 `x = [1, 2`, 닫히지 않은 배열)으로 시작하면 `detail`(toml_edit의 `message()`, winnow `ContextError`의 Display)이 `invalid array`와 ``expected `]` ``를 줄바꿈으로 잇는다. 그래서 코드 2로 끝날 때 stderr에 두 줄이 나온다. 기대는 끝날 때의 한 줄이다. `start::every_failure_...`의 "a type file is not TOML" 사례(`this is = = not toml`)는 stderr가 비지 않았다는 것만 보므로 이것을 잡지 못한다.

F2 [경미] `crates/hbs_simhost/src/session.rs` 158~169행(`initialize`), 188~211행(`open`). 거부의 `detail`이 요청의 글(`manifest_sha256`, `instance`, `address`)을 길이 제한 없이 되풀이한다. `hbs_sim.md` 22절(거부도 오류 답 하나를 받는다), 25절 보장 2("요청마다 답이 하나").
   실패 방식: `manifest_sha256`이 약 256 KiB인 문자열인 `initialize`가 오면, 요청 줄은 `MAX_LINE_BYTES`(256 KiB) 안이라 받아진다. 하지만 그 문자열에 문장과 이 세션의 64자 다이제스트를 더한 답 줄은 한도를 넘는다. `Server::respond`가 `LineLimit`으로 거절하고, `serve`는 `TransportFailure`를 내며 답 없이 코드 1로 끝난다(답 줄은 요청 줄보다 약 110바이트 길다). 기대는 `rejected` 오류 답 하나와 계속 서빙하는 것이다. `hbs.exe`는 이런 요청을 보내지 않으므로 손으로 짓거나 깨진 상대에서만 일어난다.

## 계약의 문제

1. `hbs_sim.md` 26절 "19절의 실패마다 사례 하나 이상"에는 19절 10(`serve_stdio` 실패)도 든다. 그런데 시험이 프로세스를 띄우는 길(`hbs_testkit::run_bounded`, `hbs_rpc::connect_device`)은 언제나 stdin과 stdout 파이프를 준다. 그래서 `OperatingSystem`(핸들 없음)이나 스레드를 만들지 못함을 일으킬 수 없다(AGENTS 5절 3). 구현은 이 실패를 코드 2(`StartError::Serve`)로 옮기고, 그것은 코드를 읽어서만 확인했다. 주도 세션이 이 항목을 26절에서 빼거나 "닿을 수 없음"으로 적을지 정할 일이다.
2. 21.1절 표는 쌍둥이 `Rejected`의 `detail`이 "쌍둥이의 글"이라고 적는다. 22절은 `detail`이 계약이 아니라고 적는다. 구현은 쌍둥이의 글 앞에 `the twin refuses the call: `을 붙인다(`session.rs` 380행). 22절로는 맞고 21.1절의 글자와는 다르다. 문서의 두 문장을 하나로 맞출 일이다.
3. 20절의 분류 표에는 상대가 보낸 응답(`MessageKind::Response`)의 칸이 없다. 구현은 `Normal`로 분류한다(`serve.rs` 39행). `hbs_rpc`가 짝 없는 응답을 사건으로 넘기므로 결과는 stderr 한 줄이고, 시험이 그것을 본다(`ends::a_notification_and_a_response_...`).

## 확인하지 못한 것

- `D:\hbstudio-wt\coord\packages\S1-14\report.md`가 검토할 때 없었다. 그래서 보고서의 설계 결정, 계약과 다른 점, 리드에게 한 요청을 대 보지 못했다. 수용 기준은 코드와 시험, worktree의 gate 로그로만 판단했다.
- cargo는 돌리지 않았다. gate 로그가 7526549 그대로의 트리에서 나왔다는 것은 시각과 깨끗한 작업 트리로 미루어 볼 뿐이다.
- 시험으로 관찰되지 않고 코드로만 본 길: `value_out_to_wire`의 `Err`(supply@1로는 닿지 않음), 사건 읽기의 `Unsupported`, 받는 큐 넘침으로 끝나는 코드 1(시험은 너무 긴 줄로 끝나는 길만 본다), `device.safe`의 `Urgent` 분류.
- `adapter.version`이 빌드마다 다른 것은 가려서 견주므로 그 값은 보지 않았다.

REVIEW S1-14 7526549d5a4cf960db3e8dfde00b2898d3ca7ed8 verdict=PASS
