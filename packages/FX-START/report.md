# FX-START 보고 (수정 회차 1)
- rev: 16 | package: FX-START | status: done
- branch: pkg/FX-START | commit: c1d04b707ad18924ab516f5e82200656f78954e3 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(조율 폴더의 report.md는 도구가 하위 에이전트의 보고 파일 쓰기를 막아 쓰지 못했다. 지시대로 보고 본문 전체가 이 메시지다.)

## 변경 요약
fix.md 항목마다 한 일. 커밋은 둘이다. d3627e0a(코드·시험·계약 문서)와 c1d04b70(hbs_runs.md)이며, 보고한 커밋 b09e25da는 다시 쓰지 않았다.

### F1 [주요]: 고침. 실제 속도와 가상 속도의 기록이 같다. 같게 할 수 없는 입력은 시작 전에 거부한다.
- **(나) 걸음 한도.** 실제 속도의 기다림을 10 ms 걸음으로 나누지 않는다.
  - 엔진의 `WaitUntil { to }` 하나는 가상 시계와 같은 `sim.advance { to }` 하나로 간다(`session.rs::paced` → `Drive::advance`).
  - 보내는 때는 벽시계가 그 기다림의 시작부터 `to - from`만큼 간 뒤다.
  - 그래서 시뮬레이터의 `MAX_ADVANCE_STEPS`가 같은 요청 하나에 걸리고, 거절도 같고, 기록도 같다.
  - 시험: `hbs_cli` `fx_start::a_model_past_the_step_bound_is_refused_alike_at_real_speed`. 1 ns마다 다시 무장하는 모델에 `wait 1 ms`를 둔다. `hbs run`의 기록에 "more than 10000 change instants"가 있고, 실제 속도 엔진 실행의 기록이 그것과 같다.
  - 고치기 전 코드에서는 걸음마다 따로 세어 실행이 통과하므로 이 시험이 실패한다.
- **(가) 코드 명령.** 시뮬레이션에서 도는 코드 명령을 부르는 계획은 실제 속도로 시작하지 않는다.
  - 실행 폴더 전에 거부한다(`run::real_speed_fits`, 새 `CliError::RealTime`, 제어의 `usage`).
  - 영어/한국어 글이 있고, 명령 이름을 말한다.
  - 그래서 실제 속도 실행에는 명령이 없다. `pace_until`이 `commands.poll`/`due()`를 보지 않는 문제도 이 경로에서는 생기지 않는다.
  - 시험: `fx_simcmd::the_engine_mode_refuses_real_speed_for_a_code_command`. 거부되고, 폴더도 명령 프로세스의 journal도 없으며, `real_time` 없는 같은 시작은 돈다.
  - 고치기 전 코드에서는 시작되고 명령이 돌아 실패한다.
- 계약 글도 고쳤다: `hbs_wire.md` 25.1.1의 `real_time` 행, `hbs_cli.md` 「엔진 제어의 시작」.

### F2 [주요]: 고침. 차례 줄은 그 차례의 실행에만 붙는다.
- `Runs::start_with`는 차례에 속하지 않는 시작이면 `RunsSnapshot::series`를 지운다.
- 새 필드 `RunView::in_series`.
- `series::lines`는 지금 실행이 차례의 실행이 아니면 아무 줄도 내지 않는다. 도는 실행의 줄은 그 실행 자신의 프로필 이름이다.
- 패널은 실행 단계가 바뀔 때도 줄을 다시 만든다. basis가 이제 단계를 지닌다.
- 시험:
  - `hbs_view_run` `run::fx_start::the_lines_of_a_series_do_not_go_with_a_later_run`. 고치기 전에는 머리·끝난 실행·「돌지 않은 DUT 프로필」 줄이 남아 실패한다.
  - `hbstudio` `fx_start::two_profiles_are_two_runs_and_the_worst_stands_first`에 차례 뒤의 프로필 하나 실행을 더했다: `in_series` 거짓, `series` 없음, 줄 없음.

### F5 [주요]: 고침. 뷰가 파일을 읽지 않는다.
- `std::fs::read`를 지웠다.
- 선언된 이미지 이름은 작업공간의 읽기(`hbs_workspace::DutDocumentReader`)가 준다. 모델의 한도 있는 사슬 읽기(`read_profile_chain`, DutLayer 한도)다.
- 방법: 그 프로필만 `extends`하고 아무것도 선언하지 않는 메모리 안의 잎(`run_settings_image_names`, 파일 없음)을 읽기에 준다. 그러면 읽는 사슬이 그 프로필과 부모의 저장본, 곧 엔진이 읽는 것이다. `hbs_view_dut`가 같은 읽기를 쓴다.
- 첫 프로필이나 프로젝트 스캔(상태 Arc)이 바뀔 때만 다시 읽는다.
- 시험: 기존 `profiles_images_and_real_speed_are_the_runs_choices`(이름 app, boot이 이 읽기로 나옴)와 `hbstudio`의 이미지 시험 둘.
- 뷰가 IO를 다시 하게 되는 변이를 잡는 시험은 없다. gate도 보지 못한다.

### F4 [경미]: 고침(구조로).
- `Pacer::hold`/`release`와 전역 기준 시각을 없앴다.
- 기다림의 벽시간은 그 기다림의 시작에서 센다. 그래서 디버거가 멈춘 시간, 기다림 밖의 일시 정지, 느린 호스트를 따라잡는 길 자체가 없다. 멈추면 기다림이 거둬지고 가상 시계는 기다림의 시작에 있으므로, 다시 가면 그 길이를 다 기다리는 것이 맞다.
- 순수 셈(`src/pace.rs`): 스트림이 일찍 끝낸 기다림의 뒤처짐(`to - x`)은 다음 기다림에서 한 번 덜어 평균 속도를 맞춘다. 시험 둘.
- 세션 수준 시험: `fx_start::a_wait_paused_at_real_speed_is_waited_whole_after_it`. 2 s 기다림에서 멈춘 뒤 계속하면 계속부터 끝까지 벽시계가 2 s 이상 간다(하한만 본다). 실행은 완전히 끝나고 기록에 멈춤과 재개가 있다.
- 기준 시각을 실행 시작에 두는 변이를 이 시험이 잡는다.

### F6 [경미]: 고침. 탭에 열린 고른 파일의 범위는 그 문서의 지금 글의 분석에서 온다.
- 활성 탭이 아니어도 같다. 그 분석이 지금 판의 것이 아니면 `<파일> · 분석이 낡음` 같은 까닭으로, 아직 모른다고 보인다.
- 다른 탭의 문서들을 설정이 모아 배경 계산에 넘긴다.
- 시험: `hbstudio` `fx_start::the_scopes_of_a_file_open_in_another_tab_are_those_of_its_open_text`(프로세스 없음). `pair_b`의 저장 안 된 새 테스트 `Night only`와 태그 `nightly`가 범위 행에 있고, 확인은 `저장하고 실행`이다.
- 고치기 전에는 저장본 색인에서 와서 실패한다.

### F7 [경미]: 고침.
- 여는 요청마다 고른 파일을 지닌다(`Opening.waiting: Vec<(OpenRequest, Arc<Path>)>`). 답한 문서는 탭의 경로 철자와 상관없이 그 파일의 것이다.
- `pend`는 고른 파일에 문서가 없거나 두 경로가 한 문서면 시작하지 않는다. 글은 「고른 테스트 파일이 열리지 않음 · <경로>」/「같은 테스트 파일을 두 번 고름 · <경로>」(두 언어)다. 버리는 `let _`를 없앴다.
- 시험: `hbstudio` `fx_start::two_files_and_a_tag_are_one_run_and_the_command_lines_record`에 `pair_b.hbt`를 다른 철자(`TESTS\pair_b.hbt`)로 연 탭을 더했다.
- 고치기 전에는 `pair_b`가 말없이 빠져 테스트 제목이 달라지고 실패한다.

### R2: 고침. 벤치가 연결된 동안에도 이미지 파일을 고를 수 있다.
- 조립의 다른 경로 창과 같이, 경고 `hbstudio.system-path` 뒤에 시스템 경로 창을 연다(`PathPurpose::Image`).
- 주 창의 덮개가 하나라 실행 설정이 경고에 자리를 비킨다. 대화 상자를 닫고 뷰를 지닌다.
- 답하면 같은 실행 설정이 돌아온다(`Assembly::run_settings_back`). [경로 창 열기]면 그 위에 창이 열리고, [취소]나 경고 실패면 그대로 돌아온다.
- 시험: `hbstudio` `fx_start::while_a_bench_is_connected_the_image_window_opens_after_the_warning`(벤치 연결은 손 상태, 프로세스 없음). 경고가 먼저 오고 창은 아직 없다. 답한 뒤 설정 대화 상자가 다시 서고, 창(파일 하나)이 열리며, 같은 설정이 고른 파일을 지닌다.
- 앞 판의 「벤치가 연결된 동안 시스템 경로 창을 열지 않음」 알림은 지웠다.

그 밖: 1회차에 세션의 `wait(…, signals: bool)`에 더했던 인자를 되돌렸다(쓰는 곳이 없어졌다).

## 수용 기준별 근거
- **지시 판단 1.** 기록이 같은 것은 `real_speed_changes_no_byte_of_the_record_and_keeps_behind_the_wall_clock`와 `a_model_past_the_step_bound_is_refused_alike_at_real_speed`가 본다. 같게 할 수 없는 입력의 시작 전 거부는 `the_engine_mode_refuses_real_speed_for_a_code_command`가 본다. 두 경우를 모두 시험이 본다.
- **목표 3.** 일시 정지가 긴 기다림 안에서 선다(`a_pause_at_real_speed_lands_inside_a_long_wait`). 멈춘 시간을 따라잡지 않는다(`a_wait_paused_at_real_speed_is_waited_whole_after_it`, `pace.rs`의 시험).
- **목표 1, 2, 4와 판단 4.** 위 F2·F6·F7·R2의 시험.
- **화면 글.** 새 글은 모두 두 언어다(아래 목록). 새 상태 낱말은 없다.
- **gate.** 핵심 gate PASS.

## 설계 결정과 이유
- **실제 속도: 기다림 하나 = advance 하나.**
  - 기록이 같아지는 유일한 길이다. 걸음으로 나누면 시뮬레이터의 걸음 한도와 그 거절 글(`to`, `at`)이 달라진다. 이를 맞추려면 장치 프로토콜 멤버가 필요한데 `hbs_link`는 범위 밖이다.
  - 값(대가) 하나: 구독이 살아 있는 기다림(`within`, `watch`)에서 스트림 항목은 벽시계가 그 기다림 길이만큼 간 뒤에 엔진에 닿는다. 가상 시각은 항목의 것이 맞다. 그 뒤 기다림들이 뒤처짐을 덜어 따라간다. 가상 시간은 늘 벽시계보다 뒤에 있다.
  - 값(대가) 둘: 일시 정지는 기다림의 시작 순간에 곧바로 선다.
  - 계약 글(`hbs_cli.md`)에 적었다.
- **코드 명령 실행의 거부.** 프로세스 한도가 실제 시간(`PROCESS_LIMIT` 5000 ms)이라 같게 할 수 없다. 계획에 있는 코드 명령이면 선택하지 않은 테스트의 것도 거부한다. 판단이 계획 전체에 걸린 보수적인 쪽이다.
- **`CliError::RealTime { detail: LocalizedText }`.** `RunOption`의 한 언어 detail 대신 두 언어 글로 거부를 낸다. 제어에서는 `usage`, detail은 영어다.
- **F5.** 작업공간에 공개 표면을 더하는 것은 범위 밖이다. 범위 안의 모델 크레이트(`hbs_runs`, `hbs_station`)는 TOML·프로필을 풀지 못한다. 그래서 `hbs_view_dut`와 같은 공개 읽기를 잎 하나로 썼다.
- **R2.** 셸의 덮개가 하나라 프롬프트를 대화 상자 위에 얹을 수 없다(`OverlayOpen`). 그래서 설정이 자리를 비켰다가 같은 뷰로 돌아온다.
- **F2.** 차례 소속을 경로 비교로 가리지 않는다. 시작 때 모델이 아는 것(`in_series`)으로 정한다.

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
(c1d04b70의 hbs_runs.md 고침 뒤에 다시 돌린 gate다. 커밋한 트리는 그 gate가 통과한 것이다.)

## 계약과 다른 점, 남은 것
- **실제 속도의 표시 성질.** 구독이 살아 있는 기다림 안의 항목은 그 기다림의 벽시간 끝에 닿는다(위 설계 결정). 소유자가 화면에서 확인할 일이다.
- **F5의 잎 이름.** 프로젝트에 `run_settings_image_names`라는 프로필이 있으면 읽기의 순환 검사가 그 이유를 말한다. 뷰가 IO를 하지 않음을 잡는 시험은 없다(gate도 보지 않음).
- **넓힌 공개 표면.**
  - `hbs_cli::CliError::RealTime` 변형
  - `hbs_runs::RunView::in_series` 필드
  - fixture `hbs_runs::fixtures::run_of_no_series`
  - `fixtures::ended_run`의 실행은 `in_series`다
- **지운 것.** 1회차의 `pace::{PACE_STEP, Wall, SystemWall}`, `Pacer::{new, due, step, hold, release}`.
- **범위에만 들어온 것.** `hbs_simhost`, `hbs_sim`은 범위에 들어왔지만 고치지 않았다(필요 없었다).
- **fixture.** 새 폴더 `fixtures/s9/start/`(1회차, 바뀌지 않음)는 손으로 썼다:
  - `start.lines`: `hbs-lines 1 control`, 시작 다섯 줄
  - `start.transcript`: `hbs-transcript 1 control`
  - 읽는 시험: `hbs_wire` `tests/control/start.rs`, `hbs_runs` `control::tests::a_run_of_two_files_an_image_and_real_speed_is_the_hand_transcripts_start`
  - `fixtures/README.md`는 고치지 않았다.
- **수정 회차 1의 새 글(영어 / 한국어).** 상태 낱말은 없다.

  | 영어 | 한국어 |
  |---|---|
  | `hbs: Real speed: Unavailable ({detail})` | `hbs: 실제 속도: 쓸 수 없음({detail})` |
  | `the run calls the code command {명령}, whose process has a limit of real time` | `실행이 코드 명령 {명령}을 부르고, 그 프로세스의 한도는 실제 시간이다` |
  | `The chosen test file was not opened · {경로}` | `고른 테스트 파일이 열리지 않음 · {경로}` |
  | `The same test file is chosen twice · {경로}` | `같은 테스트 파일을 두 번 고름 · {경로}` |
  | `Not the file name of a DUT profile · {경로}` | `DUT 프로필의 파일 이름이 아님 · {경로}` |
  | `{파일} · Stale analysis` | `{파일} · 분석이 낡음` |
  | `{파일} · No current analysis` | `{파일} · 현재 분석이 없음` |
  | `{파일} · Not a test file` | `{파일} · 테스트 파일이 아님` |
  | `Unavailable (no main window)` | `쓸 수 없음(주 창 없음)` |

  지운 글: `{경로} · not read · system error {코드}`/`… · 읽지 못함 · 시스템 오류 {코드}`, `Image file · Unavailable (no system path window while a bench is connected…)`/`이미지 파일 · 쓸 수 없음(벤치가 연결된 동안…)`.
- **소유자 확인 필요.**
  - 실제 속도에서 `within`/`watch` 기다림의 항목이 기다림 끝에 보이는 흐름
  - 벤치 연결 중 이미지 선택에서 설정 대화 상자가 경고에 비켰다가 돌아오는 모습
  - 1회차의 배치 확인들

## 의존성과 lock 변경
없다.

## 리드에게 요청
1. **F5의 더 곧은 길.** 원하면 작업공간에 컨텍스트 DUT 프로필의 선언 이미지 이름을 주는 공개 표면을 더하는 꾸러미가 필요하다(범위 밖, `hbs_workspace`). 예: bench 층이 읽은 프로필의 `images`를 분석 스냅샷에 싣는다. 그러면 잎을 쓰는 읽기를 대신한다.
2. **실제 속도에서 항목을 제때 보이기.** 구독이 살아 있는 기다림에서도 항목을 제때 보이려면, 걸음 기다림과 걸음 한도를 함께 세는 장치 프로토콜 멤버가 필요하다(`sim.advance`의 기다림 정보, `hbs_link`·`hbs_simhost`·`hbs_wire` 묶음 B). 지금은 기록이 같음을 먼저 택했다.
3. 1회차 요청 1(credit 경쟁, FX-CREDIT)은 판정대로 그대로다.

REPORT FX-START c1d04b707ad18924ab516f5e82200656f78954e3 gate=PASS
