# S2-N16b 보고
- rev: 14 | package: S2-N16b | status: done
- branch: pkg/S2-N16b | commit: 9bfb6fa6a71955ba0a9eeaab8b573fd4013f51b3 | gate: PASS

## 변경 요약

(행 r1의 소절은 이 파일에 없었다. 행 r1이 고른 읽기는 `hbs_cli.md` 20.19절에 있고, 행 r2는 그 절과 커밋 `4264a9f`를 이어받았다.)

### r1 run의 적재와 선택 (커밋 4264a9f, gate PASS)

행 r1의 소절이 파일에 없어 주도 세션이 그 행의 마지막 메시지를 그대로 옮겼다.

D:\hbstudio-wt\coord\packages\S2-N16b\report.md에 쓰려 했으나 도구가 거부했다("Subagents should return findings as text"). 아래가 그 보고 전문이다.

- rev: 14 | package: S2-N16b | status: done(행 r1 run의 적재와 선택. 행 r2 스트림을 받는 호스트, 행 r3 프로세스 시나리오가 남았다)
- branch: pkg/S2-N16b | commit: 4264a9f3f01bced7d9ade44037c7139e48eb81a4(행 r1) | gate: PASS(행 r1, core)

#### 변경 요약

#### r1 run의 적재와 선택

- 커밋: `4264a9f3f01bced7d9ade44037c7139e48eb81a4`(메시지는 지시대로 쓰고 귀속 줄로 끝냈다). 바탕은 `94d86c4`다.
  - 경로 35개가 바뀌었다. 새 파일은 셋이다: `src/run_inputs.rs`, `tests/headers/mod.rs`, `tests/headers/refusals.rs`.
  - 지운 파일은 둘이다: `src/load.rs`, `tests/stage_two/mod.rs`.
  - 모두 scope의 `path`와 `protected` 줄 안이다. `Cargo.lock`은 바뀌지 않았고 작업 트리는 깨끗하다.

**한 일**

1. **20.3절의 `run`**(`src/command.rs`, `src/main.rs`)
   - 테스트 파일을 하나 이상 받는다. 받은 차례대로 두고, 같은 파일을 두 번 받으면 둘이다.
   - `--test`, `--tag`는 3.3절의 값 규칙을 따르고 여러 번 쓸 수 있으며 받은 차례로 든다. 이름이 아닌 태그는 `NotAName`이다.
   - 3단계 선택 넷은 그대로 `NotSupportedYet`이다.
   - 사용법 줄을 20.3절의 줄로 바꿨다. 내는 곳이 없어진 `NotSupportedYet{"<test.hbt>"}` 글은 지웠다.
2. **`run`의 적재**: S2-N16a의 적재기(`loader::load`, `Tests::Run`)로 읽는다.
   - `loader::Request`에 `out`을 더했다. A0이 `packs()` 다음에 `out`과 `sim_host()`가 유니코드인지 보고 `out`을 절대 경로로 만든다.
   - `loader::Inputs`를 20.8절에 맞게 바꿨다: 팩 폴더마다의 타입 파일, 모델의 값, 계획 파일마다의 경로와 글.
   - `dead_code`의 `expect`는 없어졌다.
3. **A11, A12와 20.8절**(`src/run_inputs.rs`)
   - 타입: 프로필 역할 차례의 `Found` 타입이고, 그 파일은 `pack_of_type` 팩 폴더의 `[[type]]` 파일(조각의 글)이다.
   - 적재 오류: `TooManyTypes`, `Units`.
   - 타입 집합 다이제스트(`initialize`가 견주는 것).
   - 머리의 `inputs` 차례, `packs`(고른 팩과 읽지 않은 자리), `units`, `selection`, `images`, `run_inputs_digest`.
   - 20.9절의 새 글은 `src/load_text.rs`에 있다.
4. **20.7절**(`src/run.rs`)
   - 저장의 차례: `inputs`, 그다음 단위 입력.
   - 시뮬레이터 인자: 타입, 단위, 사슬(잎 먼저), 모델.
   - 계획이 돌 수 있으면 `preflight`를 한다. 거절이 있으면 `refused` 줄(`preflight` 단계, 진단 `[]`, 거절마다 철자·subject·자리), 꼬리, 20.9절의 줄을 쓰고 종료 2다.
   - 그다음 테스트 없음, 그다음 `with_images`와 `with_selected`다. `with_selected`의 `Err`은 엔진 오류처럼 종료 4다.
   - 거부한 진단은 계획의 모든 파일의 것이다.
5. **세션**(`src/session.rs`)
   - `initialize` 뒤에 `roles_to_open`을 부른다. `Err`이면 아무 역할도 열지 않고 `shutdown`, 종료 4다.
   - 중단 길의 `device.safe`는 `safe_order`의 연 역할이 먼저이고 그다음 연 차례다. `device.close`는 연 차례다.
   - `OpenedRole`의 정격과 그룹은 열기 답에서 온다(결정 39절의 9, C7).
6. **2단계 열기**(11.2절 행 j0, 11.3절 `device.open`(2단계) 행, `src/reply.rs::opened`)
   - `per_channel=false`인 타입의 채널은 끝점 id여야 한다.
   - 그룹은 모두 이름이어야 한다.
   - `ratings_from_wire`가 받고 모르는 멤버가 없어야 한다.
7. **사전 점검 거절의 글**(결정 40절의 3, 20.9절에 새 표)
   - 꼴: `<경로>:<줄>:<칸> 사전 점검[<종류>] <글>: <subject>`. 자리가 없으면 줄이 `사전 점검[`로 시작한다.
   - 프로필 이미지가 `Unreadable`이면 그 사실의 `detail`을 ` (…)`로 붙인다.
8. **없앤 것**
   - `src/load.rs`(6.1절의 1~6), `Install::type_files`, `STD_TYPE_FILES`(OD-7).
   - `CliError::NotInThisStage`와 그 글.
   - `CliError::Registry`와 `duplicate_type`: 내던 `Registry::new`가 없어졌다.
   - `diagnostic::Shown`과 그 시험 둘.
   - 크레이트에 `NotInThisStage`가 없다. gate 표시는 21에서 9로 줄었다(남은 것은 다른 크레이트다).
9. **`Cargo.toml`**: dev 의존 `hbs_files = { workspace = true, features = ["fixtures"] }` 한 줄(결정 50절의 3). lock은 그대로다.
10. **`hbs_cli.md`**: 상태, 2·3·4절, 6.1(머리와 0·4행), 6.3~6.5, 7.3, 8.1~8.5, 10, 11.3, 15·16·18절의 행, 20.2·20.3·20.4·20.7·20.9·20.11·20.12·20.14·20.16(8은 답함)·20.17·20.18을 사실로 맞췄다. 새 20.19절에 행 r1의 읽기 14개와 시험을 적었다.
11. **새 시험**
    - `tests/headers`: 기준 실행 열일곱을 시뮬레이터 없이 돌려 본다. 열일곱은 `s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`(파일 둘, `--tag`), `demo_fan`, `demo_fan_limit`, `a_<id>` 아홉이다. 결과:
      - 머리가 `mask_header` 뒤에 기준과 바이트로 같다.
      - 실행 입력 다이제스트와 그 해시한 줄이 `runs.txt`의 블록과 같다.
      - 입력이 저장소에 있고, 타입 파일의 경로가 맞고, 고르지 않은 팩이 머리에 없다.
    - `tests/headers/refusals`: 없는 이미지, 빈 이미지, 쌍둥이 항목 없는 멤버의 사전 점검 거절, 쓴 그대로의 선택.
    - 단위 시험:
      - `reply::tests` 셋.
      - `session::aborted` 둘: 열기 전의 엔진 오류, `safe_order` 차례.
      - `loader_cases::a0_of_run_…`.
      - `load_text`의 거절 글.
12. **변이**: 열다섯 가운데 열넷이 잡혔다.
    - 잡히지 않은 하나는 "`roles_to_open` 대신 계획의 모든 역할을 엶"이다.
    - 선택이 역할을 빼는 실행을 프로세스로 돌려야 보이고, 그것은 행 r3의 `pair`가 본다.

**넘김 목록의 시험과 근거**(20.14절, 결정 34절의 12)

- `tests/load`, `text.rs`의 `TestCount`: 0개일 때만이고 20.9절의 글이다. 파일 둘은 한 실행이다.
- UTF-8이 아닌 프로필: `Chain(NotText)`과 발췌 줄이다.
- TOML이 아닌 프로필: `Chain(Toml)`과 그 오류가 실은 발췌다.
- 유니코드가 아닌 설치: 첫 경로가 `packs()`다.
- 복호하지 못한 타입 파일: 멈추지 않는 레지스트리 문제이고, 그 타입을 쓰는 계획이 거부된다(종료 2).
- 20.3절이 적은 시험: `tests/args`의 `run` 행, `tests/binary`의 사용법 줄과 둘째 파일 행.
- 기준의 옮김(20.14절, W-5): 1단계 시나리오 아홉을 `a_<id>`와 2단계 `runs.txt`로 옮겼다. 해당 시험은 `scenarios`의 real과 peer, `results`다.
- 없앤 표면에 따라 바뀐 시험:
  - `install`, `surface`, `exit`.
  - `stage_two`: 지웠다.
  - 골격 글 시험: 지웠다.
  - `session::aborted`: 20.7절의 11 때문에 엔진 오류가 열기 전에 나므로, 열기 전의 길로 바꿨다.
  - `link.rs`의 열기 시험: 인자만 바뀌었다.
  - `loader_cases`: `places` 대신 `packs`의 자리, `TestCount`의 글.
  - `check/calls`: `TestCount`의 글.

**계획과 달라진 곳과 이유**

1. **넘김 목록 밖에서 기대를 바꾼 1단계 시험이 있다.** 확인을 구한다.
   - 지시는 "그 밖의 1단계 시험은 고치지 않는다"였다.
   - 그러나 계약이 모든 2단계 실행에 쓰게 한 사용자 자리의 줄(`hbs: 팩 자리 user: 쓸 수 없음(이 단계에서 읽지 않음)`, 20.4절 A3, 20.9절, 20.12절의 5, 멈춘 적재는 20.17절의 9)을 20.14절의 목록이 세지 않았다.
   - 그 줄 하나만 기대에 더한 시험:
     - `tests/load`의 `the_file_name_of_a_dut_profile_gives_its_name`, `a_model_path_that_leaves_the_rule_names_its_place_in_the_profile`, `a_profile_that_does_not_decode_follows_its_diagnostics`.
     - `scenarios/real.rs`의 `expected_stderr`, `scenarios/peer.rs`의 `host_lines`.
   - 또 결정 31절의 5·6대로 `peer_faults`에 `left-held`(6:3)를 더했다.
   - `a_peer_faults`의 `device.safe` 답 번호를 `rpc:17`로 바꿨다. 다시 낸 대화록에는 그 앞에 놓기 요청이 하나 더 있다.
   - 받아들이지 않으면 이 커밋의 gate는 그 시험들에서 FAIL이 된다.
2. **1단계 시나리오 아홉의 `a_<id>` 전환은 r3의 몫이었는데 이 행이 했다.** 적재 길을 바꾸면 그 시험이 막히고, 20.14절이 그 옮김을 적는다. r3에는 새 시나리오들의 프로세스 시험이 남는다.
3. **11.3절의 `device.open`(2단계) 행과 11.2절의 j0 규칙을 이 행이 썼다.** 20.7절의 12가 이 행의 몫이기 때문이다. 묶음 B의 행은 r2의 몫이다.
4. **`CliError::Registry`를 없앴다.** 내는 곳이 없어졌다(AGENTS 10). 계약 표면을 줄이는 일이라 확인을 구한다.
5. **프로세스 없는 머리 시험(`tests/headers`)을 더했다.** r3의 프로세스 시나리오를 대신하지는 않는다.

**r2, r3에 넘기는 것**

- `session.rs::drive`는 아직 `Subscribe`, `Mark`, `Capture`, `device.event`, `log`를 모른다. 닿지 않는 갈래로 남아 있다.
- 21.7절의 첫 글머리는 S2-N14 뒤로 사실이 아니다. `DevicePolicy::classify`(6.4절)도 아직 바뀌지 않았다.
- 8.3절 `InvalidName` 글에 첨부 이름을 더하는 일(결정 46절)은 `Capture`와 함께 한다.
- 남은 프로세스 시험: 걸린 교환이 있는 중단 길(21.3절), `safe_order` 프로필의 중단 길, `--input units`의 자리(`demo_fan`의 일지).

#### 수용 기준별 근거

행 r1의 몫만 적는다.

1. 기록, 첨부, 일지: r3의 몫이다. 이 행은 머리만 프로세스 없이 확인했다(`tests/headers`).
2. 1단계 아홉이 `a_<id>`를 준다: `scenarios::real`과 `scenarios::peer`가 통과한다. `pair`와 `demo_fan_limit`은 머리까지만 확인했다.
3. `runs.txt` 견줌: `tests/headers`와 `scenarios::real`이 본다. 중단 길의 차례: `session::aborted::the_safing_of_an_aborted_run_follows_the_stored_safe_plan`이 본다.
4. 1단계 적재 길, 고정 목록, `NotInThisStage`가 없다. 하류 크레이트(`hbs_simhost`, `hbs_run_store`, `hbs_wire`)와 핵심 gate가 통과했다.

#### 설계 결정과 이유

- A11·A12는 `run`만 쓰므로 `src/run_inputs.rs`로 뗐다. 그 오류 글은 적재기가 진단을 다 쓴 뒤에 `run`이 쓴다.
- 타입 파일의 바이트는 `build` 앞에 조각에서 옮겨 쥔다. 다시 읽지 않는다.
- 머리의 경로가 유니코드가 아니면 `NotUnicode`로 멈춘다. 손실 글로 바꿔 담지 않는다.
- `src/` 단위 시험은 `hbs_files::fixtures`를 쓸 수 없어서(gate의 층 규칙) 손으로 쓴 최소 타입과 `loader_cases`의 파일을 쓴다.

#### gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-N16b\scope.txt base=94d86c468695c5da37f09d16c716f06eb366548c; 35 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 35 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 331 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 632 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] Scans: 1489 files outside legacy/ (1487 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 9 time(s)
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_simhost, hbs_run_store, hbs_wire]; readers of changed files []; unresolved readers []
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 734 file(s) from 26 dep-info file(s); none under legacy/, every .rs file scanned; 338 compile-time read(s) of files outside their crate, each named in its source
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 빼고 붙인 줄은 `START` 줄들과 `policy from` 줄이다.
- `test result` 합은 통과 490, 실패 0이다.
- 로그: `D:\hbstudio-wt\n1\target\r1tools\gate3.log`.
- 앞의 두 번은 FAIL이었다: 층 규칙(`src/`에서 fixtures 가져오기), 스캔(시험의 `"method"` 키). 고친 뒤 이 세 번째가 통과했고, 커밋은 통과한 트리 그대로다.

#### 계약과 다른 점, 남은 것

- 다른 점: "계획과 달라진 곳"의 1과 4.
- 20.9절 "이미지의 사실"의 머리글은 그 글이 거절의 `subject`에 실린다고 적는다. 실제 `hbs_plan`은 이미지 이름만 싣는다.
- 남은 것은 r2(21절, 11.3절의 묶음 B, 6.4절의 분류, 21.7절, `InvalidName`)와 r3(부록 C 3.6절의 프로세스 시나리오)다.

#### 의존성과 lock 변경

`crates/hbs_cli/Cargo.toml`의 dev 의존 한 줄만 바뀌었다(위 9). `Cargo.lock`은 그대로다.

#### 리드에게 요청

1. "계획과 달라진 곳" 1의 시험 다섯 자리(tests/load 셋, scenarios 둘)를 넘김으로 받아들일지 정해 달라.
2. 20.19절의 읽기를 확인해 달라. 특히 아래 다섯이다.
   - 2: A11의 타입 파일을 고르는 법(첫 자리의 폴더, 맨 위 `type` 키).
   - 8: 사전 점검 거절에는 8.5절의 "진단 n개" 거부 줄을 쓰지 않는다. 마무리 줄이 필요하면 그 글을 정해 달라.
   - 9: `with_selected`의 `Err`은 `UnexpectedInput`, 종료 4다.
   - 10: `roles_to_open`을 `initialize` 뒤에 부른다.
   - 13: `CliError::Registry`를 없앴다.
3. 20.9절에 쓴 종류마다의 거절 글을 봐 달라(결정 40절의 3).
4. 범위 밖이라 손대지 않은 것이 둘 있다.
   - `hbs_files::run_input_digest`는 이제 `hbs_files`의 시험만 부른다.
   - `hbs_plan.md` 6.3절의 "이 판의 `hbs run`은 사전 점검을 아직 부르지 않는다"는 사실이 아니다. 단계 끝 손질 후보다.

관련 경로:
- `D:\hbstudio-wt\n1\crates\hbs_cli\src\run.rs`, `run_inputs.rs`, `session.rs`, `reply.rs`, `loader.rs`, `command.rs`
- `D:\hbstudio-wt\n1\crates\hbs_cli\tests\headers\`
- `D:\hbstudio-wt\n1\docs\interfaces\hbs_cli.md`(20.19절)

### r2 스트림을 받는 호스트

- 커밋: `0268329a0c3235e6d073cca1f48e656e1ed2f41b` (앞 행 r1 `4264a9f3f01bced7d9ade44037c7139e48eb81a4` 위)
- 한 일
  1. **받기 모듈 `src/intake.rs`(새 모듈, 21.3절, OD-71 (a)).** 받는 분류 `classify`(`Method::parse`, `direction`, `class`에서: 어댑터의 알림 가운데 칸이 `Normal`인 것, 곧 `device.event`만 `Normal`, 나머지는 `Lossy`), 받은 메시지의 갈래(`device.event`, `log`, 어댑터의 요청, 그 밖), 연결의 구독 표 `Subscriptions`(구독 id, 스트림, 항목을 읽는 사건 읽기, 남은 credit), `take`(21.3절의 1~5: 복호, 모르는 구독과 credit의 B9, 항목마다 `data_from_wire`로 `Understood`나 받은 글 그대로의 `Raw`, 메시지 수준의 모르는 멤버와 모르는 시계의 워터마크는 `LineThrough::Raw`(C10), 실행 시계의 순간), `passed`(중단 길의 1~3).
  2. **`src/link.rs`.** 요청 하나를 한 번 쓰고(`Exchange`), 그 답을 쓴 때부터 `sim_reply`까지 기다리며 사건을 온 차례로 섬긴다(`Link::next`): `device.event`는 부른 쪽에 주고, 답의 future가 준비되면 그때 와 있는 사건(계약 29a의 받는 차례)을 한 묶음까지 먼저 섬긴 뒤 답을 넘긴다. `device.subscribe`, `device.mark`, `device.credit`(칸 `Flow`, 알림이라 답을 기다리지 않음). 어댑터의 요청에 묶음 A의 오류 객체 `unsupported`(`detail` 없음)로 답한다. `log`, 그 밖의 메시지, 어댑터의 요청의 줄은 실행마다 `LOG_LINES_MAX`까지 쓰고 나머지는 센다(`Said`, `Ended::unsaid`).
  3. **`src/session.rs`.** 엔진 몰기를 `Drive`로 다시 짰다: 효과 `Subscribe`(예산 B8: 구독이 `STREAM_BUDGET`개면 보내지 않고 `NotSent`, `{kind: stream_budget}`), `Mark`, `Capture`(`append_attachment`, 실패는 기록 줄처럼 실행을 멈춘다), 구독이 있는 세션의 `sim.advance`(V5), 걸린 교환 동안 받은 `device.event`를 `Input::Stream`으로(`at`: `sim.advance` 아래면 그 메시지가 지닌 실행 시계의 순간, 그 밖이면 지금, C12), 엔진의 줄을 덧붙인 뒤 credit(B8). 받은 메시지로 포트를 잃으면(F4, B9, credit의 거절 21.4절, 결정 40절의 4) 그것이 걸린 교환의 답이다. 중단 길(F6, 21.3절): 실패한 메시지의 credit을 먼저 돌려주고, 걸린 교환의 답을 `sim_reply`까지 기다리고(그사이 메시지는 엔진에 넘기지 않고 credit만), 안전화(저장한 안전 계획의 차례), 닫기, `shutdown`. 답이 오지 않으면 8.5절의 "걸린 요청에 답이 없다" 줄과 연 채널마다 `알 수 없음`, 연결이 끝나거나 credit이 거절되면 끝내기 줄. 엔진이 받지 않는 때(돌기 전의 인사와 열기, `Completed` 뒤의 닫기, 중단 길)의 `device.event`는 중단 길의 규칙대로다(`Host::settled`). 실패의 메시지는 안전화 뒤에 쓴다(`Failure`).
  4. **`src/reply.rs`.** 11.3절의 `device.subscribe`(`subscribed`: 처음 보는 빈 글이 아닌 id만 `done`), `device.mark`(`marked`: 아는 시계, `mark_seq`), 구독이 있는 세션의 `sim.advance`(`advanced`가 `Advance`를 받아 11.2절과 V5를 가른다).
  5. **`src/why.rs`, `src/text.rs`.** 21.6절의 이유 둘(`subscription_unknown`, `credit_exceeded`와 그 글), 21.5절의 `log` 줄(CR, LF는 그림 글자)과 세는 줄, 8.5절의 "걸린 요청에 답이 없다" 줄, 8.3절의 첨부(장치 이름인 잡기의 새 글, 결정 46절의 2; 첨부 줄의 `<기록>`은 첨부 파일).
  6. **시험.** `tests/streams`(새 모듈 셋)와 단위 시험(아래 "수용 기준별 근거").
  7. **`hbs_cli.md`.** 상태 줄, 6.4절(받는 분류, 사건의 줄), 8.3절(첨부의 행과 글머리), 20.7절, 20.11절의 표, 20.14절(행 r2가 닫은 것), 21절 머리, 21.7절의 낡은 문장(결정 47절의 C11), 새 21.9절(행 r2가 정한 읽기 열둘과 시험).
- 행 r1이 이미 한 것(이 행은 시험으로 확인만 했다): C7(열기 답의 `ratings`와 `groups`를 엔진에 줌, 20.19절의 12), 사전 점검 거절의 `err` 줄과 20.9절의 종류마다의 글(20.19절의 8, 결정 40절의 3: 주도 세션이 글을 본다), 8.4절 끝의 글머리와 20.11절의 낡은 문장(결정 46절의 6, 47절의 9).
- 계획과 달라진 곳과 이유
  - 20.14절과 21.7절이 든 "`STREAM_BUDGET`을 넘는 구독"의 사례: std 팩과 `ecu_a`로는 구독할 수 있는 스트림이 아홉이 안 되어 프로세스 시나리오를 지을 수 없다. 그래서 프로세스 없는 쪽에 가깝게, 인사만 하는 재생 상대와 손으로 채운 구독 표로 `Drive`의 구독 효과를 이 프로세스에서 부른다(`session::budget`). 계약이 허락한 "프로세스 없는 시험"의 꼴이다.
  - 1단계 시험 셋의 기대가 계약의 글로 바뀌었다(넘김 목록 밖, 21.9절의 12): `tests/scenarios/peer.rs`의 `aborted`가 쓰는 시험 셋은 상대가 스스로 보내는 메시지가 요청이라 이제 호스트가 `unsupported`로 답하고(21.3절), 대본이 그 답을 셋째 줄로 지닌다. `src/peer.rs`의 시험 셋은 쏟아지는 요청의 줄이 21.5절의 한도에 들어 한도 뒤에 센 수를 더한다. 바꾼 것은 기대의 그 부분뿐이다.
- 넣어 본 변이(되돌렸다. 열 가운데 열이 잡혔다; 하나는 처음에 잡히지 않아 시험을 더했다)
  1. 엔진에 넘긴 메시지의 credit을 주지 않음: `streams::*`의 일곱(재생 상대의 일지, 실제 시뮬레이터의 `s3_cycle`, `suite`).
  2. `sim.advance` 아래의 메시지를 지금(앞 순간)으로 넘김: `streams::*`의 아홉(기록의 `at`과 판정).
  3. 중단 길의 메시지에 credit을 주지 않음: `streams::aborted::the_credit_is_given_back_and_the_outstanding_answer_awaited_before_the_safing`.
  4. 중단 길이 걸린 답을 기다리지 않음: `streams::aborted`의 둘.
  5. 실패한 메시지의 credit을 먼저 주지 않음: `streams::aborted`의 둘.
  6. `log` 줄의 한도 없음: `link::waiting::the_lines_of_the_simulator_s_messages_stop_at_the_bound_and_the_rest_is_counted`.
  7. 어댑터의 요청에 답하지 않음: `streams::messages`와 `scenarios::peer`의 셋.
  8. 모르는 멤버가 든 메시지의 항목을 알아들은 것으로 봄: `intake::tests`의 둘.
  9. 구독 예산을 지키지 않음: 처음에는 잡히지 않았다. `session::budget::a_subscription_past_the_budget_is_not_sent`를 더했고 잡혔다.
  10. (기존 시험) `reply::advanced`의 V5 조건: `link::tests::a_session_with_a_subscription_takes_an_early_stop_only_after_a_message`의 여섯 경우가 조건마다 하나씩 본다.

### r3 프로세스 시나리오와 마무리

- 커밋: `9bfb6fa6a71955ba0a9eeaab8b573fd4013f51b3` (앞 행 r2 `0268329a0c3235e6d073cca1f48e656e1ed2f41b` 위)
- 한 일
  1. **20.14절의 S2-N16b 행과 부록 C 3.6절의 대조.** 이 행의 몫(프로세스 시나리오)은 행 r2가 이미 썼다(`tests/streams`). 항목마다 그것을 보는 시험을 찾아 대조했고 모두 있었다: 기록의 `mask_header` 뒤 견줌, `s3_cycle`의 첨부, 종료 코드, 재생 상대의 일지와 credit 줄(`tests/streams`), `pair`와 `demo_fan_limit`(`tests/streams`), `a_<id>` 아홉(`tests/scenarios`), `runs.txt`와 다이제스트 함수(`tests/run_digests`, `tests/headers`), 중단 길의 차례(`session::aborted`)와 걸린 교환이 있는 중단 길(`tests/streams/aborted`), 1단계 적재 길·고정 제품 목록·`NotInThisStage`가 없음(`tests/install`, `tests/surface`, `tests/exit`, 크레이트 안의 어느 파일에도 그 이름이 없다). 새 프로세스 시험은 더하지 않았다. 목록은 `hbs_cli.md` 21.10절이다.
  2. **물러난 1단계 기준을 읽던 단위 시험을 `a_<id>`로**(계획 W-5, 지시의 "넘어온 것", `fixtures/README.md` 덧붙임 5). 행 r1은 통합 시험만 옮겼고 `src/`의 단위 시험 셋이 S2-CX가 지울 파일을 읽고 있었다:
     - `src/link.rs`의 표 시험: `fixtures/s1/transcripts/peer_faults.transcript` → `fixtures/s2/transcripts/a_peer_faults.transcript`. 기대가 세 곳 바뀌었다(기준 대화록과 기준 기록 `a_peer_faults.run.jsonl`에서 손으로): 인사의 다이제스트(`runs.txt`의 `types board_a`), 열기 답의 그룹 셋과 정격 둘(11.3절), 첫 테스트가 켜 둔 출력을 엔진이 놓는 `off`(기록의 `release` `engine`)가 넷째 invoke로 더해져 교환이 스물. 그 밖의 기대는 그대로다.
     - `src/link.rs`의 `sim.advance` 답 시험과 `src/peer.rs`의 시험 상대: `pass.transcript` → `a_pass.transcript`(빌리는 줄의 꼴과 마지막 id `rpc:38`이 같아 기대는 그대로).
     - 이제 이 크레이트가 읽는 `fixtures/s1/`은 참으로 남는 것뿐이다: `fixtures/s1/project/`, 두 `variants.lines`, `peer_faults_results.lines`.
  3. **옮겨 둔 std 팩의 경로**(`fixtures/README.md` 덧붙임 1, 지시의 W-5). 행 r2의 `src/intake.rs` 단위 시험이 `fixtures/s2/packs/std/types/{console,can}.type.toml`을 `include_str!`로 박고 있었다. 스트림 메시지를 대 읽는 사건 읽기 둘(`console@1`의 `line`, `can@1`의 `frame`)을 `hbs_catalog.md` 16절대로 손으로 쓴 타입에 선언했다(`src/reply.rs`의 시험과 같은 방식). 이 크레이트에 옮겨 둔 경로를 글로 적는 곳이 없다.
  4. **전환 뒤의 `src/link.rs`.** 표 시험과 변형 시험의 선언 파일은 바탕 그대로 `packs/std/types/supply.type.toml`이다. 그 파일은 S2-CX 뒤 2단계 바이트가 된다(계획 L-8). `link`의 단위 시험 열여섯을 2단계 `supply.type.toml`의 바이트로도 돌려 모두 통과했다(되돌렸다): 전환이 이 시험의 기대를 바꾸지 않는다.
  5. **`hbs_cli.md`.** 상태 줄, 16절의 표 시험 글머리, 20.14절(행 r3이 닫은 것), 20.19절(행 r2가 썼음, 행 r1이 잡지 못한 변이가 이제 잡힘), 새 21.10절(행 r3의 읽기 셋과 시험 목록). 8.4절 끝의 글머리, 20.11절과 21.7절의 낡은 문장(결정 46절의 6, 47절의 9)은 앞 행들이 이미 사실로 맞췄고, 이 행이 다시 대조했다.
- 넣어 본 변이(되돌렸다. 넷 모두 잡혔다)
  1. `roles_to_open` 대신 계획의 모든 역할을 엶(행 r1이 잡지 못한 것): `streams::pair_with_the_simulator`, `streams::pair_with_the_replay_peer`.
  2. 고른 목록을 엔진에 주지 않음(`with_selected` 없음): 같은 둘.
  3. 중단 길에서 `safe_order`를 무시하고 연 차례로 안전화: `session::aborted::the_safing_of_an_aborted_run_follows_the_stored_safe_plan`.
  4. 열기 답의 그룹과 정격을 버림: `link::tests::every_reply_of_the_peer_faults_session_maps_as_the_table_says`. 1단계 세션의 열기 답은 그룹과 정격이 비어 이 변이를 잡지 못했다(옮긴 덕이다).
- 계획과 달라진 곳과 이유
  - 행의 몫인 프로세스 시나리오는 행 r2가 이미 썼다. 그래서 이 행은 대조, W-5의 마무리, 문서였다.
  - 첫 시도로 `src/`의 시험에서 `hbs_catalog::fixtures`의 상수(`TEXT_STD_SUPPLY`, `TEXT_STD_CONSOLE` 같은 것)를 썼다가 gate의 `layers`가 거부했다(`tools/README.md`의 "Fixture paths": fixture 모듈은 `src`의 `#[cfg(test)]`에서도 이름 지을 수 없다). 그래서 위의 3과 4가 되었다.
  - 표 시험의 기대 바뀜(위 2)은 20.14절의 넘김 목록에 없다. 20.14절은 "`run`의 적재가 바꾸는 기대"의 목록이고, 이것은 W-5의 기준 옮김이 바꾼 기대로 읽었다(21.10절의 1). 주도 세션이 확인해 달라.
- 주도 세션에 넘길 요청: 아래 "리드에게 요청"의 7~10.

## 수용 기준별 근거

1. 부록 C 3.6절: `tests/streams`의 `s1_boot`, `s3_cycle`, `suite`, `demo_fan`(실제 시뮬레이터와 재생 상대)과 `stream_faults`(재생 상대)가 기록을 `mask_header` 뒤에 기준과 같게 쓰고(`assert_record`), `s3_cycle`의 첨부가 `s3_cycle.trace.jsonl`과 바이트로 같고, 종료 코드가 `exit_<id>()`이며 결과 줄이 `result_<id>()`의 fold다. 재생 상대의 일지가 대화록의 `> ` 줄과 같다(credit 줄 포함). `s2_flash`도 둘 다로 돈다.
2. `pair`(`--tag pair`, 파일 둘): 두 쪽으로. `demo_fan_limit`: 기록과 종료 코드, 자식을 띄우지 않음(재생 상대의 일지가 없다). 1단계 시나리오 아홉의 `a_<id>`: 행 r1의 `tests/scenarios`가 그대로 통과한다.
3. `runs.txt`와 다이제스트 함수의 견줌, 중단 길의 차례: 행 r1(`tests/headers`, `tests/run_digests`, `session::aborted`). 걸린 교환이 있는 중단 길: `tests/streams/aborted`의 셋.
4. 1단계 적재 길과 고정 제품 팩 목록, `NotInThisStage`가 없다(행 r1). 범위의 하류 크레이트(`hbs_simhost`, `hbs_run_store`, `hbs_wire`)의 시험이 통과한다. 핵심 gate PASS(아래).

행 r3이 1~4를 항목마다 다시 대조했다(`hbs_cli.md` 21.10절의 시험 목록). 행 r3의 커밋에서 핵심 gate PASS. 이 크레이트의 시험은 물러난 1단계 기준(`fixtures/README.md` 덧붙임 5)과 옮겨 둔 std 팩의 경로(덧붙임 1)를 읽지 않는다.

단위 시험: `intake::tests`(받는 분류, 메시지 갈래, credit, B9, 원문 항목, 출처와 필드, 모르는 멤버와 시계, 순간, 중단 길, 예산, 배열 나누기), `link::tests`(V5), `link::waiting`(답보다 먼저 섬기는 메시지와 요청, 한도와 센 수), `reply::tests`(구독과 장벽의 답), `session::budget`, `text::tests`, `why::tests`.

## 설계 결정과 이유

`hbs_cli.md` 21.9절의 열둘이다. 요약: (1) 모듈의 나눔, (2) 원문 항목의 글을 받은 `params`의 `items`에서 자름, (3) 받은 메시지로 잃은 포트의 걸린 교환(`sim.advance`는 `None`, 그 밖은 `Written(ReplyLost)`), (4) `sim.advance` 아래에서 지금보다 이른 순간의 메시지와 그런 답은 포트를 잃음, (5) 엔진이 받지 않는 때의 `device.event`는 중단 길의 규칙, (6) 어댑터의 요청에 답하는 바이트와 그 거절, (7) 세는 줄의 자리, (8) 답 하나의 한도는 쓴 때부터, (9) credit의 칸과 셈, (10) 구독의 항목을 읽는 선언, (11) 첨부의 저장 오류, (12) 바꾼 시험의 기대.

행 r3: `hbs_cli.md` 21.10절의 셋. (1) 표 시험의 세션을 `a_peer_faults`로, 선언 파일은 그대로(두 판의 `supply@1`로 다 통과), (2) `src/intake.rs`의 시험은 사건 읽기 둘을 손으로 쓴 타입에 선언(옮겨 둔 경로도 fixture 모듈도 쓰지 않음), (3) 20.14절의 행의 대조.

## gate 출력

행 r3의 커밋 `9bfb6fa6a71955ba0a9eeaab8b573fd4013f51b3`(통과한 작업 트리 그대로 커밋했다)의 핵심 gate. 요약부 원문:

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-N16b\scope.txt base=94d86c468695c5da37f09d16c716f06eb366548c; 41 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 41 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 332 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 652 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1493 files outside legacy/ (1491 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 8 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_simhost, hbs_run_store, hbs_wire]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 749 file(s) from 26 dep-info file(s); none under legacy/, every .rs file scanned; 344 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

(`NotInThisStage` 여덟은 이 크레이트 밖이다: `hbs_workspace` 같은 G 크레이트와 다른 크레이트의 주석과 시험. `hbs_cli`에는 없다.)

행 r2의 커밋 `0268329`의 핵심 gate(첫 PASS 뒤에 시험의 주석 둘을 고쳐 다시 돌렸다). 요약부 원문:

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-N16b\scope.txt base=94d86c468695c5da37f09d16c716f06eb366548c; 41 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 41 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 332 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 654 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1493 files outside legacy/ (1491 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 8 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli]; crate entries [hbs_simhost, hbs_run_store, hbs_wire]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 752 file(s) from 26 dep-info file(s); none under legacy/, every .rs file scanned; 348 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 기준 파일과 다른 크레이트의 fixture는 고치지 않았다. 기준과 다르게 답하는 곳은 없다.
- 남은 것: 아래 "리드에게 요청"의 2, 3.
- 행 r3: 이 크레이트 밖에서 물러나는 1단계 기준을 아직 읽는 곳이 있다(아래 요청 8). 범위 밖이라 고치지 않았다.

## 의존성과 lock 변경

없음(행 r1이 결정 50절의 dev 의존 한 줄을 더했다).

## 리드에게 요청

1. `hbs_cli.md` 21.9절의 읽기 1~12의 확인. 특히 3(포트를 잃을 때 걸린 교환의 `Outstanding`), 4(결정 40절의 4를 지금보다 이른 순간으로 넓힘), 5(엔진이 받지 않는 때의 메시지).
2. **원문 항목의 글.** `hbs_wire`의 `device::Event`는 항목을 타입 있는 꼴로만 주어, 21.3절의 4가 요구하는 "그 항목의 JSON 글 그대로"를 호스트가 받은 `params`의 `items` 멤버에서 자른다. 그래서 그 멤버 이름이 `src/intake.rs`에 한 번 있다(21.3절의 5가 `items.`로 이미 이름 짓는 것과 같은 이름). 설계 11장 규칙 5를 지키려면 계약 29b가 항목마다 받은 글을 내주는 표면(예: 복호한 `Event`가 항목의 원문을 함께 지님)을 더할 수 있다. 묶음 B 동결 전에 볼 후보다.
3. **어댑터의 요청에 답하기를 쓰기 전에 거절할 때**의 글이 8.5절에 없다. 이 행은 말하지 않는다(21.9절의 6). 글이 필요하면 정해 달라.
4. 8.3절의 첨부 이름의 글(`hbs: 잡기 <name>의 첨부 파일 이름을 쓸 수 없다: Windows가 장치에 쓰는 이름이다`)과 행 r1이 쓴 20.9절의 사전 점검 거절의 글(결정 40절의 3)을 받아들일 때 봐 달라.
5. 받은 메시지로 잃은 포트의 줄(`hbs: 시뮬레이터와의 연결을 잃었다: 알아듣지 못한 답: <params>`)은 8.5절의 `not_understood` 행의 글이라 메시지에도 "답"이라 한다. 낱말을 나눌지는 계약의 몫이다.
6. 이 꾸러미의 행 둘이 끝났다. 묶음 B의 동결(ACC-2.8)과 S2-CX가 다음이다.

행 r3이 더한 것:

7. `hbs_cli.md` 21.10절의 읽기 1~3의 확인. 특히 1: 20.14절의 넘김 목록 밖에 있는 1단계 단위 시험(`link::tests::every_reply_of_the_peer_faults_session_maps_as_the_table_says`)의 기대를 W-5의 기준 옮김으로 바꿨다(다이제스트, 열기 답의 그룹과 정격, 엔진이 놓는 `off` 하나, 교환 스물).
8. **S2-CX에 넘길 것: 다른 크레이트가 물러나는 1단계 기준을 아직 읽는다.** 계획 L-8은 지울 파일을 "no test reads any more"라 하지만 바탕에 이것들이 있다(이 꾸러미의 범위 밖이라 고치지 않았다): `crates/hbs_wire/tests/support/mod.rs`(1단계 대화록 여덟), `crates/hbs_wire/tests/transcripts/mod.rs`(`fixtures/s1/runs/digest_texts/registry.txt`의 줄), `crates/hbs_record/src/fixtures/files.rs`(1단계 기록 아홉과 `fixtures/s1/digests/runs.txt`), `crates/hbs_record/tests/files/mod.rs`(`fixtures/s1/runs/digest_texts/`), `crates/hbs_run_store/src/units.rs`(`fixtures/s1/runs/pass.run.jsonl`). 묶음 A와 기록 핵심의 바이트 증명(S2-N12)이 읽는 것이면 남기고, 아니면 옮길 꾸러미를 정해야 S2-CX가 지울 수 있다. `hbs_cli`와 `hbs_simhost`는 읽지 않는다.
9. `fixtures/README.md` 덧붙임 1의 "타입 파일의 바이트는 그 주인 크레이트의 fixture에서 받는다"와 계획 W-5의 "`product_place()` 하나에서 받는다"는 `src/`의 단위 시험에는 설 수 없다(`tools/README.md`의 "Fixture paths"가 `src`의 `#[cfg(test)]`에서 fixture 모듈을 막는다). 이 행은 손으로 쓴 선언으로 했다. 규칙 문서에 그 경우를 적을지는 주도 세션의 몫이다.
10. 이 꾸러미의 행 셋이 끝났다. ADR 0026의 별도 검토, 묶음 B의 동결(ACC-2.8), S2-CX가 다음이다.
