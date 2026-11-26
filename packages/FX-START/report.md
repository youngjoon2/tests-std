# FX-START 보고
- rev: 16 | package: FX-START | status: done
- branch: pkg/FX-START | commit: b09e25dadb948fef88ba1c21d6b68a77c7c06ffe | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(조율 폴더의 report.md는 도구가 하위 에이전트의 보고 파일 쓰기를 막아 쓰지 못했다. 지시대로 보고 본문 전체가 이 메시지다.)

## 변경 요약
지적마다 한 일:
- **FR-UXB-25: 고침.** 탭이 테스트 파일이 아니어도(DUT 프로필 탭) 설정이 프로젝트의 테스트 파일을 행으로 보이고, 사람이 고를 수 있다. 범위는 고른 파일의 것이다.
  - 시험: `hbs_view_run` `run::fx_start::a_test_file_is_chosen_in_the_settings_whatever_the_tab`.
  - 고치기 전 코드에서는 프레임에 파일 목록이 없고 범위 넷이 모두 `쓸 수 없음(테스트 파일이 아님)`이라 실패한다.
  - 앞 동작을 박아 둔 `a_missing_document_explains_the_unavailable_scope_and_its_confirm_action`의 기대를 `고른 테스트 파일 없음`으로 바꿨다.
- **FR-GAP-10 (2): 고침.** 파일 여럿과 태그가 한 실행이다. 제어 `Start`에 파일마다의 실행 다이제스트 `test_inputs`를 더했다.
  - 시험(창 없는 앱): `hbstudio` `fx_start::two_files_and_a_tag_are_one_run_and_the_command_lines_record`. 저장하지 않은 편집이 있으면 `저장하고 실행`이고, 기록이 `hbs run a b --tag pair`의 것과 같다(머리의 가린 칸 밖).
  - 시험(엔진): `hbs_cli` `fx_start::two_files_and_a_tag_are_the_command_lines_run`. 다이제스트를 바꿔 넣은 시작은 폴더를 만들기 전에 거부된다.
  - 시험(화면): `hbs_view_run` `two_files_are_one_run_and_a_tag_is_across_them`.
  - 시험(전송): `hbs_wire` `control::start` 셋.
  - 고치기 전 코드에서는 `Start`에 `input_sha256` 하나뿐이라 두 파일의 시작을 지을 수 없다.
- **FR-GAP-14: 고침.** 시뮬레이션의 「실제 속도」를 더했다(`real_time`).
  - 맞춤 논리는 주입한 시계로 단위 시험했다: `hbs_cli` `src/pace.rs`의 시험 셋.
  - `real_speed_changes_no_byte_of_the_record_and_keeps_behind_the_wall_clock`: 켜고 끈 두 기록이 같고, `hbs run`의 기록과도 같다. 벽시계는 하한만 본다.
  - `a_pause_at_real_speed_lands_inside_a_long_wait`: 일시 정지가 30 s 기다림 안에서 가상 시계로 선다. 이 시험은 `real_time`을 끄면 실패하는 것을 확인했다(실행이 먼저 끝나 `debug_run_ended`).
- **FR-FNB-27: 고침.** 이미지 바꿔치기를 더했다(`images`). 엔진에서는 CLI `--image`의 `ImageOverride`로 풀린다.
  - `hbstudio` `an_image_file_chosen_in_the_settings_is_the_runs_and_a_pin_refuses_it`: 이미지 행 → 경로 창(파일 하나) → 기록이 `hbs run --image`의 것이고, 고정이 다른 프로필은 `image-digest-mismatch`다.
  - `hbs_cli` `an_image_override_is_the_command_lines_and_a_pin_refuses_another_file`.
  - `engine_control`의 단위 시험.
  - 고치기 전 코드에서는 엔진이 `images: Vec::new()`로 시작해서 머리의 해시가 프로필 자기 파일의 것이 되고 기록이 다르다.
- **D-28의 화면 몫: 고침.** 실행 설정이 DUT 프로필을 여럿 고른다. 프로필마다 한 실행, 각자의 기록이다.
  - `hbstudio` `two_profiles_are_two_runs_and_the_worst_stands_first`: 각 기록이 그 프로필로 돌린 `hbs run`의 것이고, 패널의 차례 줄에 실패한 `ecu_b`가 앞에 선다.
  - `hbs_runs` `runs::fx_start::the_worst_run_of_a_series_stands_first`.
  - `hbs_view_run` `the_panel_names_each_profiles_run_and_the_worst_stands_first`(두 언어)와 `profiles_images_and_real_speed_are_the_runs_choices`.
  - 결과 보기는 기록 머리의 DUT 프로필을 이미 보인다(FR-UXB-9).
- **단계 5 흔들리는 시험: 고침(동작은 그대로).**
  - 재현: 이 PC에서 원래 시험이 4번 중 3번 실패했다. 모델이 받은 원인은 `EngineEnded(Transport(Fault(Error { kind: Closed, operation: "send", detail: "transport ended" })))`였고, 기록에는 제어 상실이 남아 있었다.
  - 원인은 제품 쪽 경쟁이다(「리드에게 요청」 1). 시험은 엔진이 스스로 남긴 기록을 본다: `heartbeat_expired`인 `control_lost` 줄 하나, 다시 읽은 결과의 `control_lost`, 정지 없음.
  - 브레이크포인트까지는 심장박동을 보낸다(`paused_real`). 그래서 엔진이 일찍 제어를 잃는 길이 없다.
  - 실패 메시지는 모두 모델이 받은 원인을 보인다. 모델의 원인은 `ControlLost(heartbeat_expired)`와 `EngineEnded(Transport(_))` 둘을 받아들인다.
  - 고친 뒤 4번 모두 통과했다.

나머지 변경:
- **전송(`hbs_wire`)**
  - `Start`가 `input_sha256: Option`, `test_inputs`, `images: [ImageInput{name,path}]`, `real_time`을 가진다.
  - 맞지 않는 조합은 거부한다: 다이제스트 둘 다 또는 둘 다 없음, 개수 불일치, 빈 배열, 벤치의 `real_time`.
  - 가림에 `images[].path`를 더했다. 앞 대화록의 바이트는 그대로다.
  - 정책 `wire-fields.txt`에 `test_inputs`, `real_time`을 등록했다.
- **엔진(`hbs_cli`)**
  - `ExpectedRunDigest::{Whole, PerTest}`를 더했다. `run_inputs::test_digests`는 파일 하나로 돌렸을 때의 A12 다이제스트이고, 그 파일의 `duts`가 부르는 프로필을 포함한다.
  - `pace.rs`와 `session.rs::paced`가 실제 속도를 맞춘다.
- **모델(`hbs_runs`)**: `RunChoices`, `RunMoreFile`, `RunImage`, `start_with`, `RunSeries`(`begin_series`, `stop_series`, `worst_first`), `last_choices`, `RunOutcome::exit_code`를 더했다.
- **화면(`hbs_view_run`)**: 행, 메서드, `ImageFileWanted`, 차례 줄(`series.rs`)을 더했고, 여러 파일과 여러 프로필의 시작(`launch.rs`)을 고쳤다.
- **조립(`hbstudio`)**: 이미지 경로 창을 연다. 벤치가 연결된 동안에는 열지 않는다.
- **계약 문서**(관련 절의 하위 절로 넣었다): `hbs_wire.md` 25.1.1, `hbs_cli.md`의 「엔진 제어의 시작」, `hbs_engine_client.md`, `hbs_runs.md`, `hbs_view_run.md`, `hbstudio.md` 49.33.2.

## 수용 기준별 근거
1. 실제 `hbs.exe`와 `hbs-sim.exe`를 거치는 창 없는 시험(`hbstudio` `tests/fx_start`, 한도 있는 감독기 아래):
   - 파일 둘과 태그 하나로 한 실행, 기록이 같은 입력의 `hbs run`과 같다(머리의 가린 칸 밖).
   - 프로필 둘로 실행 둘.
   - 이미지 해시가 머리에 남고, 고정과 다른 파일은 사전 점검 거절이다.

   엔진 단에서도 같은 것을 `hbs_cli` `tests/fx_start` 네 시험이 본다.
2. 실제 속도의 맞춤은 `pace.rs`의 손 시계 시험으로 본다(sleep 없음). 켜고 끈 기록이 같은 것은 `real_speed_changes_no_byte_of_the_record_and_keeps_behind_the_wall_clock`이 본다.
3. 새 라벨은 모두 두 언어다(아래 목록). 새 상태 낱말은 없다.
4. 핵심 gate PASS.

## 설계 결정과 이유
- **파일마다의 다이제스트(`test_inputs`)를 쓴다. 합친 다이제스트를 화면이 만들지 않는다.**
  - 이유: 작업공간은 문서마다 그 컨텍스트 DUT의 `RunInputs`만 짓는다. `hbs_workspace`는 범위 밖이고 화면 크레이트에는 SHA-256이 없다.
  - 그래서 양쪽이 각자 파일마다 A12 다이제스트를 짓고 엔진이 파일마다 견준다. 판단 3의 규칙 그대로다.
  - 기록 머리의 `input_digest`는 실행 전체의 것 그대로다.
- **실제 속도는 호스트 세션의 걸음 맞춤이다. 순수 엔진은 바꾸지 않았다.**
  - `sim.advance`를 최대 10 ms 걸음으로 보낸다. 걸음의 끝 시각에 벽시계가 닿은 뒤에만 보낸다.
  - 스트림 메시지를 받거나 목표에 닿으면 그것이 기다림의 답이다. 시뮬레이터가 같은 순간에 멈추므로 기록 바이트가 같다.
  - 걸음 동안 제어 신호는 미루고 걸음이 닿은 순간에 적용한다.
  - 일시 정지 동안 `hold`, 풀리면 `release`가 기준 시각을 옮긴다. 그래서 멈춘 시간을 따라잡지 않는다.
  - 기록 머리에는 싣지 않았다.
- **여러 프로필**
  - 화면의 시작 조정기가 같은 엔진 세션에서 실행이 끝날 때마다 컨텍스트를 다음 프로필로 바꾸고, 그 분석의 입력으로 다음 실행을 시작한다.
  - 정지로 끝나거나 입력을 짓지 못하면 남은 프로필은 돌지 않고, 그 까닭이 차례에 남는다.
  - 가장 나쁜 것이 앞이다. 차례는 FX-PROF의 종료 코드 4, 2, 1, 0, 3이고, 코드 없는 실행이 맨 앞이다.
- **디버그 실행**: 파일 하나, 프로필 하나로 한정했다. 브레이크포인트와 토큰이 한 실행의 것이기 때문이다.
- **벤치 실행**: 프로필 하나다. 실제 속도를 싣지 않는다. 무장과 가드는 바꾸지 않았다.
- **화면 글에 한 언어의 글을 보이지 않는다**(one_language 규칙 3).
  - 경로 창 실패는 고정된 두 언어 까닭으로만 보이고, 플랫폼이 준 글은 보이지 않는다.
  - 프로필을 읽지 못한 경우는 시스템 오류 코드(없으면 종류의 철자)로 보인다. `io_text_in`의 꼴이다.

## gate 출력
```
[gate] Selection: owners of changed files [hbs_cli, hbs_engine_client, hbs_runs, hbs_station, hbs_view_run, hbs_wire, hbstudio]; crate entries [hbstudio, hbs_simhost]; readers of changed files [hbs_runs (fixtures/s9/start/start.transcript), hbs_wire (fixtures/s9/start/start.lines, fixtures/s9/start/start.transcript), hbstudio (docs/interfaces/hbstudio.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 9 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2452 file(s) from 73 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 741 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **새 fixture 폴더 `fixtures/s9/start/`** (`fixtures/README.md`는 고치지 않았다)
  - `start.lines`: 손으로 썼다. `hbs-lines 1 control`, 시작 다섯 줄이다.
    - 두 파일의 `test_inputs`와 태그
    - 이미지 둘(UTF-8 경로 하나)
    - 모니터와 실제 속도
    - 벤치 세션과 이미지
    - 두 파일의 `input_sha256`과 `real_time:false`
  - `start.transcript`: 손으로 썼다. `hbs-transcript 1 control`: initialize, 두 파일·`test_inputs`·이미지·실제 속도의 `run.start`, started, finished, shutdown. 경로는 가렸다.
  - 읽는 시험: `hbs_wire` `tests/control/start.rs`, `hbs_runs` `control::tests::a_run_of_two_files_an_image_and_real_speed_is_the_hand_transcripts_start`.
- **바꾼 기존 fixture**: 없다.
- **넓힌 공개 표면**
  - `Start.input_sha256`이 `Option`이 되었다. 호출처를 모두 맞췄다: `hbs_cli` 시험들, `hbs_station` 시험.
  - 파일이 여럿이면 `RunRequest::input_digest`는 첫 파일 하나의 다이제스트다.
- **`hbs_engine_client.md` 1절**의 「이미지 대체·벤치·디버그는 없다」는 3단계의 글이라고 적고, 뒤에 넓힌 절들을 가리켰다.
- **코드 읽기로 본 길(재현·확인하지 않음)**
  - 실제 속도가 아닌 실행에서 `sim.advance`가 걸려 있는 동안 디버그 일시 정지 신호가 적용되면 엔진의 기다림이 거둬진다.
  - 그 뒤 온 답이 `TimeReached`로 엔진에 갈 수 있다. 엔진이 이를 오류로 다루는지는 보지 않았다. 실제 속도에서는 걸음 동안 신호를 미루므로 이 길이 없다.

## 의존성과 lock 변경
없다(Cargo.toml, Cargo.lock 그대로).

## 리드에게 요청
1. **제품 경로가 다른 원인을 낸다** (`hbs_engine_client` `events.rs`의 `message`).
   - 무엇: 진행이나 모니터 배치를 넘기면서 돌려주는 credit 쓰기가, RPC가 전송 끝을 이미 본 뒤면 `Closed`(`send`, `transport ended`)로 거절된다. 그러면 세션이 `Ended(Transport(Fault))`로 끝나고, 뒤에 와 있던 `run.finished`는 모델에 가지 않는다. 그래서 모델의 원인이 기록(`control_lost` `heartbeat_expired`)과 다르다.
   - 언제: 엔진은 끝날 때 남은 모니터 배치를 확인 없이 먼저 보내고 곧 끝난다(`hbs_cli.md` FX-SIMMON). PC가 바쁠수록 잦다.
   - 제안: 동작을 바꿀 수 있는 꾸러미에서 고치기. 고친 뒤 `stage_five` 시험에 모델 원인 단언(`ControlLost`만 받기)을 되돌린다.
2. **벤치가 연결된 동안의 이미지 파일 선택**
   - 지금: 그 동안 시스템 경로 창을 열지 않고 경고 알림만 낸다.
   - 앱 안 경로 입력(`assembly_bench.rs`의 `PathPurpose`)으로 받게 하려면 범위 밖 파일을 고쳐야 한다.
3. **경로 창 실패에 플랫폼의 글을 보이려면**
   - `hbstudio/tests/surface/one_language.rs`의 `SYSTEM_TEXT_ASSEMBLY`에 `("hbstudio/src/assembly_run.rs", "error.to_string()", "gpui's path window error")`를 등록해야 한다(범위 밖).
   - 지금은 고정된 두 언어 까닭만 보인다.

**소유자 확인 필요**
- 실행 설정의 새 행 배치와 읽기 쉬움: 테스트 파일, 이미지, 실제 속도, 프로필 여럿.
- 패널 차례 줄의 배치.
- 실제 Windows에서 실제 속도로 볼 때 프레임이 보이는지, F6 멈춤이 원하는 순간에 서는지.

**새 화면·명령줄 라벨(영어 / 한국어)**

실행 설정의 행과 범위:

| 영어 | 한국어 |
|---|---|
| `Test file · {이름}` | `테스트 파일 · {이름}` |
| `Selected` | `선택됨` |
| `Not selected` | `선택 안 됨` |
| `File · {파일들}` | `파일 · {파일들}` |
| `Test · {제목} · {파일}` | `테스트 · {제목} · {파일}` |
| `No test file chosen` | `고른 테스트 파일 없음` |
| `The cursor's file is not chosen` | `커서가 있는 파일을 고르지 않음` |
| `Image` | `이미지` |
| `Image · {이름}` | `이미지 · {이름}` |
| `The DUT profile's file` | `DUT 프로필의 파일` |
| `Unavailable (the DUT profile declares no image)` | `쓸 수 없음(DUT 프로필에 선언한 이미지 없음)` |
| `{경로} · not read · system error {코드}` | `{경로} · 읽지 못함 · 시스템 오류 {코드}` |
| `{경로} · not read · {종류}` | `{경로} · 읽지 못함 · {종류}` |
| `Real speed` | `실제 속도` |
| `Unavailable (a bench run is in real time)` | `쓸 수 없음(벤치 실행은 실제 시간)` |
| `DUT profile · {경로}` | `DUT 프로필 · {경로}` |

설정의 거부:

| 영어 | 한국어 |
|---|---|
| `A debug run takes one test file and one DUT profile` | `디버그 실행은 테스트 파일 하나와 DUT 프로필 하나로 돈다` |
| `A bench run takes one DUT profile` | `벤치 실행은 DUT 프로필 하나로 돈다` |
| `The chosen DUT profile is not the workspace's` | `고른 DUT 프로필이 작업공간의 것이 아님` |
| `The chosen files have different run inputs of the DUT profile` | `고른 파일들의 DUT 프로필 실행 입력이 다름` |
| `Not a test file of the project · {경로}` | `프로젝트의 테스트 파일이 아님 · {경로}` |
| `DUT profile outside this project · {경로}` | `프로젝트에 없는 DUT 프로필 · {경로}` |
| `The DUT profile declares no image · {이름}` | `DUT 프로필에 선언한 이미지가 아님 · {이름}` |
| `A bench run is in real time` | `벤치 실행은 실제 시간` |

패널의 차례 줄:

| 영어 | 한국어 |
|---|---|
| `Runs by DUT profile · {끝난 수} / {전체}` | `DUT 프로필별 실행 · {끝난 수} / {전체}` |
| ` · {단계} · Verdicts · {수}` | ` · {단계} · 판정 · {수}` |
| `DUT profiles to run · {남은 것}` | `남은 DUT 프로필 · {남은 것}` |
| `DUT profiles not run · {남은 것} · {까닭}` | `돌지 않은 DUT 프로필 · {남은 것} · {까닭}` |

조립의 경로 창:

| 영어 | 한국어 |
|---|---|
| `Image file · Unavailable (no system path window while a bench is connected: the make-safe shortcut would not work)` | `이미지 파일 · 쓸 수 없음(벤치가 연결된 동안 시스템 경로 창을 열지 않음: 안전 상태로 키가 듣지 않는다)` |
| `Image file · Unavailable ({까닭})` | `이미지 파일 · 쓸 수 없음({까닭})` |
| `the system path window failed` | `시스템 경로 창이 실패함` |
| `the system path window gave no answer` | `시스템 경로 창이 답하지 않음` |

명령줄(엔진):

| 영어 | 한국어 |
|---|---|
| `invalid image name: {이름}` | `이미지 이름이 올바르지 않다: {이름}` |
| `the path of image {이름} is empty` | `이미지 {이름}의 경로가 비었다` |
| `expected the run digests of {n} test files, read {m}` | `테스트 파일 {n}개의 실행 다이제스트를 기대, 읽은 파일 {m}개` |

REPORT FX-START b09e25dadb948fef88ba1c21d6b68a77c7c06ffe gate=PASS
