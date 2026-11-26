# FX-START 검토
- reviewed_commit: b09e25dadb948fef88ba1c21d6b68a77c7c06ffe | base: 1767816d4f56ebf3f06a3b0860172577e83b6a37 | verdict: 수정 필요

## 수행한 검증
- `AGENTS.md`(Instruction-Rev 16), `brief.md`, `scope.txt`, `report.md`, `packages/FR/fix-common.md`를 읽었다.
- `git diff 1767816d...b09e25da`(53개 파일, +4758/−380)를 끝까지 읽었다. 커밋은 ca57147e, 01b2827f, b09e25da 셋이고 작업 트리는 깨끗하다.
- 실패 방식을 확인하려고 diff 밖의 코드를 읽었다.
  - `hbs_simhost/src/session.rs`의 `advance`, `steps`(`MAX_ADVANCE_STEPS` = `hbs_sim::MAX_ACTIVATIONS` = 10 000, `sim.advance` 한 번마다 센다)
  - `hbs_cli/src/packs/command/host.rs`(`PROCESS_LIMIT` = `CALL_DEADLINE_MS` 5000 ms, 시뮬레이션에서는 실제 시간이고 실행 시작 때부터 센다)
  - `hbs_engine/src/command.rs`(콜백의 `Waiting::Time`이 `Effect::WaitUntil`을 낸다)
  - `hbs_cli/src/engine_control.rs`의 심장박동 한도
  - `hbs_cli/src/run.rs`의 `apply_images`(같은 이름 두 번, 선언 안 된 이름을 거부한다)
  - `hbs_plan`의 `listed_profiles`(중복을 없앤다)
  - `hbs_workspace`의 `Documents::open`, `disk::resolve`
  - `hbs_runs`의 `reviewed_input::match_request`(`inputs` 전체를 본다)
- cargo와 gate는 돌리지 않았다(지시). gate 결과는 보고의 원문을 믿었다.

## 수용 기준 대조
| 기준 | 판단 | 근거 |
|---|---|---|
| 공통 4.1 FR-UXB-25 | 충족 | `hbs_view_run` `a_test_file_is_chosen_in_the_settings_whatever_the_tab`. 앞 동작을 박은 시험의 기대를 바꾼 것도 보고에 있다 |
| 공통 4.1 FR-GAP-10 (2) | 충족 | `hbstudio` `two_files_and_a_tag_are_one_run_and_the_command_lines_record`(저장하고 실행, `hbs run a b --tag pair`와 같은 기록), `hbs_cli` `two_files_and_a_tag_are_the_command_lines_run`, `hbs_view_run` `two_files_are_one_run_and_a_tag_is_across_them`, `hbs_wire` `control::start` |
| 공통 4.1 FR-GAP-14 | 부분 | 맞춤의 셈은 `pace.rs`의 손 시계 시험이 본다. 일시 정지가 긴 기다림 안에 서는 것은 `a_pause_at_real_speed_lands_inside_a_long_wait`가 본다. 다만 판단 1이 깨지는 입력이 있고(F1), 세션의 hold/release 연결을 보는 시험은 없다(F4) |
| 공통 4.1 FR-FNB-27 | 충족 | `hbstudio` `an_image_file_chosen_in_the_settings_is_the_runs_and_a_pin_refuses_it`, `hbs_cli` `an_image_override_is_the_command_lines_and_a_pin_refuses_another_file`. 벤치가 연결된 동안의 이미지 선택은 요청 2로 넘겼다(아래 「계약의 문제」 2) |
| 공통 4.1 D-28의 화면 몫 | 부분 | `two_profiles_are_two_runs_and_the_worst_stands_first`, `the_worst_run_of_a_series_stands_first`, `the_panel_names_each_profiles_run_and_the_worst_stands_first`. 차례가 끝난 뒤에도 패널이 차례를 무관한 실행에 붙여 보인다(F2) |
| 공통 4.1 단계 5 흔들리는 시험 | 충족 | 기록이 원인을 보고, 실패 메시지가 모델이 받은 원인을 보인다. 제품 경로는 요청 1로 보고했다(「계약의 문제」 4) |
| 공통 4.2 계약 문서 | 충족 | `hbs_wire.md` 25.1.1과 25.4, `hbs_cli.md`, `hbs_engine_client.md`, `hbs_runs.md`, `hbs_view_run.md`, `hbstudio.md` 49.33.2. 모두 관련 절의 하위 절이고 파일 끝이 아니다. 다만 F1의 경우에는 계약 글이 사실과 다르다 |
| 공통 4.4 gate | 보고 기준 PASS | 돌려 보지 않았다 |
| 지시 수용 1 | 충족 | 실제 엔진과 시뮬레이터를 거치는 창 없는 시험 셋(`hbstudio` `tests/fx_start`, 한도 있는 감독기). 엔진 쪽 `hbs_cli` `tests/fx_start` 넷 |
| 지시 수용 2 | 부분 | `Pacer`는 주입한 시계로 시험한다. 켜고 끈 기록이 같은 것은 fixture 하나로 본다. 판단 1이 깨지는 입력이 있다(F1). 세션 쪽 연결은 시험이 없다(F4) |
| 지시 수용 3 | 충족 | 새 라벨은 보고의 표대로 두 언어다. 새 상태 낱말은 찾지 못했다(`쓸 수 없음(…)`, `선택됨`, `찾는 중`, `StatusWord::Stopped`만 쓴다) |
| 판단 1 「기록 머리에 싣지 않음」 | 충족 | 머리·줄에 실제 속도가 없다 |
| 판단 2 「시작 요청의 넓힘은 계약 변경, 같은 커밋」 | 부분 | 손 대화록은 새 파일이고 앞 바이트는 그대로다. 다만 `hbs_wire.md`와 손 대화록이 다른 커밋에 있다(F3) |
| 범위, `mod` 줄 자리, `fixtures/README.md` 안 고침 | 충족 | 바뀐 파일은 모두 `scope.txt` 안이다. `wire-fields.txt`는 `protected` 줄에 있다 |
| private 값 | 충족 | fixture와 시험은 `C:\EXAMPLE\…`, 반복 숫자 다이제스트, 임시 폴더만 쓴다 |
| 장비 안전(3절) | 충족 | `real_time`은 wire, 모델, 화면이 벤치에서 거부한다. 벤치가 연결된 동안 시스템 경로 창을 열지 않는다. 무장과 가드는 바뀌지 않았다 |

## 결함
F1 [주요] `crates/hbs_cli/src/session.rs`의 `Drive::paced`, `Drive::pace_until`(실제 속도). 어긴 요구: 지시 판단 1(같은 입력이면 실제 속도를 켜든 끄든 기록 바이트가 같다). 같은 성질을 적은 계약 글: `hbs_wire.md` 25.1.1의 `real_time` 「기록의 바이트는 같다」, `hbs_cli.md` FX-START 절 「실제 속도」의 「시뮬레이터는 걸음 없이도 같은 순간에 멈추므로 … 기록 줄이 같다」.
   실패 방식: 두 입력에서 기록이 달라진다.
   - (가) 시뮬레이션 실행의 코드 명령 콜백이 기다림을 청하는 경우다(`hbs_engine` `command.rs`의 `Waiting::Time` → `Effect::WaitUntil`). 그 기다림이 가상 시간 5 s 이상이라고 하자.
     - 가상 시계 실행: 기다림이 곧바로 지나고, 호출은 `PROCESS_LIMIT`(실제 시간 5 s, `packs/command/host.rs`의 `due`) 안에 끝난다.
     - 실제 속도 실행: 같은 기다림이 벽시계로 5 s를 넘긴다. 그러면 다음 `next_effect_held`에서 `Idle::Expired`가 되어 `commands.expire`로 호출이 끝난다. 기록에는 명령의 답 대신 한도로 끝난 호출이 남는다.
     - 또 걸음 사이의 `pace_until`은 `self.commands.poll`과 `commands.due()`를 보지 않는다.
   - (나) 한 기다림 동안 모델의 변화 시점이 10 000개를 넘는 경우다. 예: 두 규칙이 1 ms마다 값을 서로 뒤집는 모델에서 `wait 30 s`를 하면 30 000개다.
     - 가상 시계 실행: `sim.advance { to }` 하나가 `hbs_simhost` `steps`의 `MAX_ADVANCE_STEPS` 한도로 거절된다.
     - 실제 속도 실행: 10 ms 걸음마다 `sim.advance`가 따로 세어 걸음마다 10개뿐이고, 모두 통과한다.
   - 기대: 두 경우 모두 켜고 끈 두 실행의 기록이 가린 칸 밖에서 같다. 같게 할 수 없다면 계약 글이 그 경계를 적는다.
   - 시험 `real_speed_changes_no_byte_of_the_record_and_keeps_behind_the_wall_clock`은 둘 다 없는 fixture 하나만 본다.

F2 [주요] `crates/hbs_view_run/src/series.rs`의 `lines`와 `crates/hbs_runs`의 `RunsSnapshot::series` 수명(`start_with`는 이 값을 지우지 않는다). 어긴 요구: 목표 2 「실행 패널과 결과가 어느 프로필의 실행인지 보인다」, 정직성 2.6(없는 것은 없다고 보인다).
   실패 방식: 프로필 둘(`a`, `b`)의 차례가 끝난 뒤, 사람이 테스트 파일 하나와 프로필 하나로 새 실행을 시작한다.
   - 새 실행이 도는 동안 패널의 차례 줄은 `DUT 프로필별 실행 · 2 / 2`, 옛 두 실행의 줄, 그리고 프로필 이름이 빈 줄 ` · 실행 중`이다. `running` 거르개를 새 실행이 통과하고, `series.profiles.get(ended)`가 `None`이라 이름이 빈 글이 된다.
   - 새 실행이 끝난 뒤에도 옛 차례 줄이 새 실행의 끝 사실 아래에 그대로 남는다.
   - 차례가 정지로 멈췄었다면 `돌지 않은 DUT 프로필 · b · 정지 완료`가 그 뒤의 무관한 실행마다 남는다.
   - 기대: 차례에 속하지 않은 실행을 차례의 실행으로 보이지 않는다. 프로필을 모르는 줄을 이름 없이 보이지 않는다.

F3 [경미] 커밋 ca57147e와 b09e25da. 어긴 요구: 지시 판단 2(`hbs_wire.md`와 손 대화록을 같은 커밋에서 고친다).
   실패 방식: `Start`의 새 멤버(코덱 `bodies/control.rs`, `shapes.rs`), 손 기준 `fixtures/s9/start/*`, `wire-fields.txt`는 ca57147e에 있다. `hbs_wire.md` 25.1.1과 25.4는 b09e25da에 있다. ca57147e에서는 계약 문서가 바이트를 설명하지 않는다. 기대: 한 커밋이다.

F4 [경미] `crates/hbs_cli/src/session.rs`의 `next_effect`/`next_effect_held`에 있는 `Pacer::hold`와 `release` 연결. 어긴 요구: 목표 3 「일시 정지한 동안은 따라잡지 않는다」를 보는 시험, AGENTS 12(시간 논리는 주입한 시계로).
   실패 방식: 아래 둘 가운데 어느 것을 지워도 모든 시험이 통과한다. 그런데 실제 속도 실행을 멈췄다가 다시 가면 멈춘 시간만큼 걸음이 곧바로 몰려 간다.
   - `next_effect_held`의 `pace.hold()`
   - `next_effect`의 `pace.release()`
   - 손 시계 시험은 `Pacer`의 셈만 본다. 세션의 `pace`는 `Pacer<SystemWall>`로 고정이다. 프로세스 시험 `a_pause_at_real_speed_lands_inside_a_long_wait`는 다시 가지 않고 정지한다.
   - 기대: 멈춤 뒤 다시 갈 때 따라잡지 않음을 잡는 시험이 있다.

F5 [경미] `crates/hbs_view_run/src/settings.rs`의 `image_names`. 어긴 요구: 계층(5절의 표. IO 계층이 파일을 다루고 UI는 그린다. 설계 11장 「뷰는 … IO에는 의존하지 않는다」의 취지). gate는 이것을 보지 못한다.
   실패 방식: 뷰 크레이트가 제품 코드에서 `std::fs::read(path)`로 DUT 프로필을 통째로 읽는다. base에는 뷰 크레이트의 제품 코드에 파일 읽기가 없었다. 설정을 새로 고칠 때마다(활성 문서의 분석 사건마다) 배경에서 다시 읽는다.
   - 읽기에 크기 한도가 없다. 작업공간의 문서 읽기는 2 MiB 한도(`DOCUMENT_MAX_BYTES`)다. 그보다 큰 프로필 파일도 메모리로 다 읽고 `DutDocumentReader`에 넘긴다.
   - 기대: 뷰는 모델이 준 값으로 보인다. 아니면 이 예외를 주도 세션이 받아들인다.

F6 [경미] `crates/hbs_view_run/src/settings.rs`의 `scopes`. 어긴 요구: 목표 1 「범위는 고른 파일에 대어 풀린다」, EXE-8(저장하고 실행).
   실패 방식: 고른 파일 가운데 활성 탭이 아닌 파일이 다른 탭에 열려 있고 저장하지 않은 편집이 있다고 하자. 그 파일의 테스트와 태그 행은 프로젝트 색인, 곧 저장된 바이트에서 온다.
   - 예: 열린 글에서 테스트에 `tags nightly`를 더했으면 `태그 · nightly` 행이 없다.
   - 예: 테스트 `X`를 `Y`로 바꿨으면 `테스트 · X · <파일>`이 고를 수 있는 행으로 남는다.
   - 확인은 `저장하고 실행`이라서 실행은 새 바이트로 돈다. 그래서 고른 범위와 실제로 도는 바이트가 다르다.
   - 기대: 범위는 실행이 저장해 돌릴 글의 것이다. 아니면 그 파일의 범위를 아직 알 수 없다고 보인다.

F7 [경미] `crates/hbs_view_run/src/launch.rs`의 `doc_event`(`Opened`)와 `pend`. 어긴 요구: 정직성 2.2(지우거나 건너뛰지 않는다).
   실패 방식: 고른 파일의 경로 글이 이미 열린 탭의 경로 글과 글자로는 다르고 같은 파일일 수 있다(대소문자, 다른 철자로 연 탭). 그러면 다음과 같이 흘러간다.
   - `id(path)`가 탭을 찾지 못해 `Documents::open`을 부른다.
   - `open`은 정규 경로로 그 탭을 답한다.
   - `doc_event`는 고른 경로에 맞는 것이 없어 탭의 경로로 `opened`에 넣는다.
   - `pend`의 `filter_map`은 고른 경로에 맞는 문서를 찾지 못해 그 파일을 말없이 뺀다.
   - 파일 둘을 골랐으면 한 파일의 실행이 오류 없이 시작된다.
   - 기대: 고른 파일이 실행에서 빠지면 그 까닭을 보이고 시작하지 않는다.

## 계약의 문제
1. **판단 3과 파일마다의 다이제스트.** 판단 3은 「입력 다이제스트를 견주는 규칙은 여러 파일에도 그대로다」라고 했다. 구현은 실행 전체의 다이제스트 대신 파일마다의 A12 다이제스트(`test_inputs`)를 견주도록 `hbs_wire.md` 25.1.1을 넓혔다.
   - 덮는 입력은 같다. 파일마다 입력 모음의 합이 실행 전체의 입력이다.
   - 다만 여러 파일 실행에서 기록 머리의 `input_digest`는 GUI가 만든 어떤 값과도 견주지 않는다.
   - 이것이 판단 3의 「그대로」에 맞는지 주도 세션이 확인한다.
2. **벤치 실행의 이미지 바꿔치기.** 판단 4는 이 꾸러미의 입력이 벤치 실행에도 쓰인다고 했다. 그런데 벤치가 연결된 동안에는 경로 창을 열지 않으니(요청 2), 화면에서 벤치 실행에 이미지를 바꿔 넣을 길이 없다.
   - 실행 설정의 선택은 보기마다 새로 시작한다. 그래서 연결 전에 골라 둘 수도 없다(코드 읽기, 확인하지 않음).
   - 벤치 실행의 파일 여럿과 이미지는 프로세스 수준 시험이 없다. 코덱 시험만 있다.
3. **경로 창 실패의 원인.** `assembly_run.rs`는 플랫폼이 준 실패 글을 버리고 고정된 두 언어 까닭만 보인다(요청 3). AGENTS 4절의 「실패는 원인이 보이는 오류로」와 one_language 규칙 사이의 판단이 필요하다.
4. **단계 5 시험과 제품 경쟁.** `stage_five`의 `losing_control_at_a_breakpoint_preserves_the_recorded_cause`는 이제 모델 원인으로 `EngineEnded(Transport(_))`도 받는다. 기록 쪽 단언(`heartbeat_expired`인 `control_lost` 줄 하나, `control_lost`, 정지 없음)이 동작을 지킨다.
   - 이 경쟁은 `hbs_engine_client.md`에 「관찰(고치지 않음)」로 적혔다. credit 쓰기가 `Closed`로 거절되어 `run.finished`가 호출자에게 가지 않는 경우다.
   - 이 경쟁을 고칠 꾸러미를 정하고, 고친 뒤에는 단언을 되돌려야 한다(요청 1).
5. **D-28의 기록 폴더 자리.** 명령줄(FX-PROF)은 `<out>\<프로필 이름>\<run>`에 쓴다. 화면의 차례는 모든 실행을 작업공간의 같은 출력 부모에 쓴다. 따로 기록을 둔다는 뜻은 지키지만 자리가 다르다. 같아야 하는지는 주도 세션이 정한다.

## 확인하지 못한 것
- 핵심 gate와 시험 실행(cargo를 돌리지 않았다).
- 실행 설정의 새 행 배치, 패널 차례 줄의 배치, 실제 Windows에서 실제 속도로 볼 때의 프레임과 F6 멈춤(소유자 확인 필요, 보고와 같음).
- 실제 속도의 걸음 사이에 `Stop`이나 `ControlLost` 신호를 엔진 시계보다 앞선 `self.now`(걸음이 닿은 순간)로 적용할 때의 엔진 답. 프로세스 시험은 일시 정지만 본다.
- 보고 「코드 읽기로 본 길」의 실제 속도가 아닌 디버그 일시 정지 경로(`sim.advance`가 걸린 동안 기다림을 거둔 뒤 온 답).
- F1 (나)를 일으키는 진동 모델을 지금 모델 문법으로 쓸 수 있는지. 규칙의 `after`와 위상 전환을 코드로 읽어 가능하다고 판단했다. 실제 모델로 돌려 보지는 않았다.

REVIEW FX-START b09e25dadb948fef88ba1c21d6b68a77c7c06ffe verdict=수정 필요
