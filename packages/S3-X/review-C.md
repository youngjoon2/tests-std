# S3-X-C 검토 (렌즈 C: 프로토콜 묶음 C, 실행 기록, 엔진 제어 통로, 손 기준)
- reviewed_commit: 049ca48246511d3a2173a1f2e31beed73af690a7 | base: b0ba87854ef6f0a20b41498067fd3f1070df40d3 | verdict: 수정 필요

판정 근거: 주요 결함 셋(F1~F3). F1, F2는 결과를 거짓으로 보이거나 기록을 읽을 수 없게 만든다. F3은 1·2단계에 동결된 종료 코드 규칙을 바꿨고, 계약 문서가 스스로 어긋난다. 차단 결함은 없다. 무장 경로, CheckedCall, 실장비는 이 렌즈에서 건드리지 않았다.

## 수행한 검증
- 읽은 것: worktree의 AGENTS.md, 판정 24~62 전체(38~42, 44, 48, 53, 60은 문장 단위), 설계 7장의 프로세스 모델과 27행 종료 코드, 보고서의 S3-C2a, C2f a4·r2, CX a~d, N4w, N4r, N4c, GATE(인계와 38~42), ON, CGc c1, 마감 절.
- diff 정독(`git diff b0ba878...049ca48`): `hbs_wire`(bodies, bundle_c, control, mask, line_read, line_write, stage_three), `hbs_record`(fold, streaming, stage_three, fixtures), `hbs_engine_client` 전부. 시험: hbs_record의 verdicts, exit, incremental, part_b. hbs_wire의 codec_c, bundle_c. 계약 문서 다섯과 `fixtures/README.md`, `fixtures/s2` 변경 전부, `fixtures/s3/{control,runs,digests}`.
- `hbs_files`와 `hbs_run_store`는 독립 읽기 에이전트 둘에게 파일별로 읽혔고, 그 지적 가운데 코드에서 다시 확인한 것만 넣었다.
- 시험 대상 밖 도구로 손 해시를 다시 셌다(Git Bash `sha256sum`, cargo 없음). 모두 적힌 값과 같다: `fixtures/s2/digests/registry.txt`의 블록 5, `runs.txt`의 블록 20, `demo.txt`의 블록 2, `fixtures/s3/digests/demo.txt`의 블록 3, `run-import.txt`의 블록과 그 입력 두 파일(test `9623dfcc…`, import `610e36bd…`), `packs/std/types/supply.type.toml`(`7bab472f…`).
- 위치 확인으로 렌즈 밖 코드를 읽기만 했다: `hbs_engine/src/walk.rs:2570-2600`, `session_run.rs:196-221`, `run.rs:640-700`, `hbs_plan/src/build.rs:36-76`, `hbs_cli/src/run.rs:765-800`, `engine_control.rs:255-285`.
- cargo와 gate는 돌리지 않았다.

## 수용 기준 대조
- **동결(W-1).** s2의 기록 머리 17, 대화록 16, 다이제스트 4가 바뀌었다. 근거는 판정 30.3이고 값은 다시 센 값과 같다. 판 줄은 그대로인데 README 규칙 4상 내용만 바뀐 경우라 맞다. 재발행 기록이 문서에 남지 않았다(F4). 종료 코드 기대 2→4는 F3이다.
- **손 기준과 규칙 5.** record fixture(`stage3.rs`, `guard.rs`, `arming.rs`)는 코덱·fold·exit_code를 부르지 않는다. 다이제스트는 리터럴이다. 판정 60: 판 2, 작은따옴표 import, Node.js와 .NET으로 다시 냈다는 기록이 `fixtures/README.md`와 `hbs_files.md` 39절 둘 다에 있고 해시도 맞다.
- **모르는 값과 없는 값.** 제어 몸은 모르는 status, refusal kind, target, error kind를 원문 그대로 지닌다(`bodies/control.rs:202-232, 268-298`). 기록 줄은 닫힌 철자표라 모르는 철자는 WrongType이다. `?` 멤버를 빈 값으로 쓰면 거부한다(`line_read.rs:73-81`). 판정 44의 `received`: 없음과 `[]`을 가르고(`[]`, `""` 거부, 쓰기의 빈 배열은 Unencodable), 대소문자 검사에 틈이 있다(F6). 판정 48: `Arm(refused)` 한 줄로 2가 되고 호스트는 거부 줄을 더 쓰지 않는다(bench `execute.rs:39`의 Refused는 사전 점검 길).
- **접기와 종료 코드.** 순서 4 → 2 → 1 → 3 → 0(`fold.rs:1246-1271`). 정리 실패는 판정을 바꾸지 않는다(`fold.rs:1098-1111`). 판정 40의 `engine_release` 두 갈래, 판정 42의 좁은 조건(`fold.rs:816-876`), 손 시험(part_b `unentered_body_checks…`)은 맞다. 판정 39 unrun의 거부 사례에 틈(F5). 제어 유실의 위치 없는 꼴은 F1.
- **엔진 제어 통로.** 다시 보내지 않는다: 시작 답을 잃으면 OutcomeUnknown(`requests.rs:122-182`). credit은 Progress를 넘길 때 정확히 하나(`events.rs:79-107`). heartbeat는 호출한 만큼만. kill과 pid 표면 없음. Exited는 OS 종료 코드일 때만(`lib.rs:99-107`, `process_exit`). EOF는 따로 관찰(`control_end`).
- **저장.** `hbs_files::save_file`: 비교 → create_new → write → sync_all → rename. 실패하면 원래 원인을 지키고 정리 실패는 둘째 원인. 재시도와 대체 쓰기 없음, 번호는 checked_add. 입력 한도: 메타데이터 크기 먼저, 한도+1까지 읽고, UTF-8 다음에 줄. 엔진·기록 자리는 짓기만 하고 IO와 환경 변수를 쓰지 않는다. run_store 입력 공개: 완전히 쓰고 sync한 임시 파일을 hard link로 올린다. 같은 바이트면 둘 다 성공, 다르면 Exists.

## 결함
F1 [주요] `crates/hbs_record/src/fold.rs:370-407`, `:1246-1271`. 판정 38.4·41.2(제어 EOF는 실행의 중단), 설계 7장 27행(2는 "오류나 중단").
   실패 방식: 엔진은 테스트 밖에서 제어를 잃으면(첫 테스트 전, 테스트 사이, `TestAt::Enter/Leave`, `hbs_engine/src/walk.rs:2590-2593`, `session_run.rs:196-221`) `step`도 `engine_release`도 없는 `control_lost`를 쓰고 비상 안전화로 가서 남은 테스트를 돌리지 않는다. 접기는 이 줄을 아무 효과 없이 받는다. 그래서 앞 테스트가 통과면 종료 0(Clean), 아무 테스트도 없으면 3(NothingRan)이고 CLI, `run.finished`, 앱 이력이 그 값을 쓴다. 기대: 중단이므로 2, 끝 상태 미확인이면 4. 시험이 반대를 고정한다: `tests/incremental/mod.rs:61-97`(step 없는 ControlLost를 넣은 결과가 통과 기준과 같다고 단언), `tests/verdicts/mod.rs:374-376`(열린 테스트 안에서 step 없이 제어를 잃은 뒤에도 Pass), `hbs_run_store/tests/stage_three/mod.rs:10-47`(유실 사건이 든 벤치 기록이 NothingRan).

F2 [주요] `crates/hbs_record/src/fold.rs:540-555`(파일 준비·정리 enter에서 같은 input의 루트를 거부). W-1. base `fold.rs:522-531`의 `file_left`는 같은 input의 결과를 합쳐 받았다. `hbs_cli.md:150`은 "같은 파일 둘은 둘이다"(OD-66 (a)).
   실패 방식: 파일 준비가 있는 시험 파일을 `hbs run a.hbt … a.hbt`처럼 두 번 주거나 바이트가 같은 두 파일을 주면, `build_run`은 입력마다 파일 범위를 짓고(`hbs_plan/src/build.rs:64-`) 엔진은 같은 다이제스트의 `file_setup`을 두 번 연다. 접기는 둘째 enter를 `Misplaced`로 거부하고 끝난 실행의 기록 전체가 접히지 않는다. CLI와 앱에 결과가 없다. 기대: 2단계처럼 접힌다. 코드에서만 확인했다.

F3 [주요] 종료 코드 규칙을 바꾼 자리와 어긋난 문서. 바꾼 코드: `crates/hbs_record/src/fold.rs:1249-1256`, `src/fixtures/results.rs:278-279, 302-303`, `results_b.rs:447-448`, `fixtures/s3/control/c_stop.transcript:11`. 어긋난 문서: `docs/interfaces/hbs_record.md:461`, `:539-540`, `:778`, `:464`, `hbs_cli.md:672`, `fixtures/README.md:157`. 어긴 요구: 1·2단계의 동결 규칙(base 7절 2행: confirmed가 아닌 끝 상태는 2, OD-34)과 W-1. 판정 38.3은 관문의 끝 안전 결함을 말하고 설계 27행은 "벤치의 끝 상태"라고 적는다. 판정 38.2는 동결 규칙을 이 단계에서 바꾸지 않는다고 했다.
   실패 방식: 결함 장치도 무장도 없는 평범한 시뮬레이션 실행인 s1·s2의 `sim_lost`, `peer_faults`, `stream_faults`가 2 대신 4로 끝난다(`hbs_cli` 시나리오 기대도 4로 바뀜). 머리에는 연습 표시(`arming.rehearsal`)가 있어 관문 실행을 가를 수 있었는데 구현은 "대상에 관계없이"로 넓혔다. 같은 계약 안에서 7절은 4라고 하고, 14절과 16절의 표, 464행("29c가 바꾼 것은 4행뿐"), `hbs_cli.md:672`, README의 `c_stop` 행은 여전히 2라고 적는다.

F4 [경미] `docs/interfaces/hbs_record.md:892`, `fixtures/README.md` 2단계 절의 덧붙임 7. README 규칙 4와 "만든 방법"을 적는 관행.
   실패 방식: 892행은 `types board_a`만 새 값으로 고쳤고 `run a_<id>`의 다이제스트는 옛 값(`a_pass` `132c1434…`)이다. 지금 `runs.txt`는 `819d9885…`. 판정 30으로 다시 낸 파일(s2 기록 17, 대화록 16, 다이제스트 4)과 계산 방법이 README에 없다. std는 같은 `0.3.0` 라벨로 내용이 바뀌었다.

F5 [경미] `crates/hbs_record/tests/verdicts/mod.rs:415-437`. AGENTS 12절, 판정 39.4.
   실패 방식: 거부 사례 넷을 모두 준비 실패 줄이 없는 기록에 넣어서, `fold.rs:856-861`의 unrun 고유 조건(`!setup`, `owner != verdict.step`, `verdict != NotEvaluated(EarlierError)`)을 하나씩 지워도 다른 이유로 Misplaced라 통과한다.

F6 [경미] `crates/hbs_wire/src/bodies.rs:239-245`. `hbs_wire.md:930`("각 덩어리는 소문자 hex").
   실패 방식: `"received":["0D0A"]`가 받아들여지고 그대로 다시 쓰인다. 기대는 WrongType(터널 바이트는 `"fF"`를 거부한다). 시험 `bundle_c/mod.rs:242`에 대문자 사례가 없다.

F7 [경미] `crates/hbs_engine_client/src/events.rs:51-57`. 정직성 2, 계약 33d의 3.8("종료 이유가 사라지지 않는다").
   실패 방식: RPC 사건 흐름이 끝 사건 없이 None이 되고 `end_reason()`도 None이면, 클라이언트는 일어나지 않은 `OwnerDropped`를 끝 원인으로 보인다. 기대: 원인을 모른다는 것을 드러낸다.

F8 [경미] `crates/hbs_run_store/src/read.rs:136-147`. 계약이 스스로 어긋난다: `hbs_record.md:1102`("기록의 줄 바이트 한도 … 도 계속 적용된다") 대 `:1137`과 `hbs_run_store.md:275`(그런 한도가 정의되지 않았다).
   실패 방식: LF 없는 긴 꼬리나 큰 한 줄을 `read_until`이 통째로 메모리에 담는다. 정의된 상한은 줄 수뿐이다.

F9 [경미] `crates/hbs_run_store/tests/stage_three/mod.rs:206-224`.
   실패 방식: "00000002"를 먼저 만들고 정렬된 목록을 기대하는데 NTFS의 `read_dir`은 이미 이름 차례라 `src/stage_three.rs:58-60`의 정렬을 지워도 통과한다(추론). 같은 파일 12-47행은 다시 읽은 Arm, Pause, Ladder 몸을 손 값과 대조하지 않고 머리와 fold 결과만 본다.

F10 [경미] `crates/hbs_files/tests/run_inputs/mod.rs:33`(`assert_eq!(engine_path(&e), engine_path(&e))`)와 `tests/descriptors/typed.rs:163-197`. AGENTS 12절.
   실패 방식: 첫 단언은 실패할 수 없다. 둘째 시험은 key-conflict의 개수와 종류만 보고 계약 40절의 매니페스트·기술 파일 쪽 범위를 단언하지 않는다(`driver_descriptors.rs:201-219`의 범위를 바꾸거나 기술 파일 쪽 진단을 하나만 내도 통과).

F11 [경미] `crates/hbs_wire/src/device/settings.rs:68,72`. AGENTS 4절, README 규칙 6(문서의 가짜 포트는 `COM99`).
   실패 방식: 시험 글이 실제 포트 이름 꼴인 `"COM3"`을 쓴다.

## 계약의 문제
- 위치 없는 제어 유실(F1)의 종료 코드를 `hbs_record.md` 7절 표와 1078행이 정하지 않는다. 판정 38.4와 접기 규칙 사이의 빈칸.
- F3의 범위(관문·연습만인가, 모든 시뮬레이션인가)는 설계 7장 27행과 OD-34를 함께 바꿀지의 문제라 주도 세션의 판정이 필요하다(구현 세션도 인계 절에서 확인을 요청했다).
- 같은 시험 바이트, 두 줄 모델: `hbs_files.md:934`(외따로 선 CR은 줄을 끝낸다) 대 `hbs_workspace` `disk.rs:85-99`(외따로 선 CR은 내용). 입력 `"x"*40000 + "\r" + "x"*40000 + "\n"`인 `.hbt`를 CLI 한도는 받고 앱은 `LineTooLong`으로 연다. 표의 근거 "편집기와 같은 테스트"(903행)와 어긋난다.
- `hbs_engine_client.md` 3절의 4("쓰기 전 거절만 ClientError")와 5절("유효한 제어 오류 답은 Remote")이 시작 요청에서 겹친다. 시작 뒤 `Remote(outcome_unknown 102)`가 OutcomeUnknown인지 정하지 않았다.
- 전송 필드 정책에 새 철자 등록이 남았다: wire 25.5, 26.3, 판정 39·40·44의 `unrun`, `planned_step`, `blocked_by`, `step`, `engine_release`, `received`(주도 세션 몫).

## 확인하지 못한 것
- 시험과 gate를 실행하지 않았다: F2의 실제 재현, F9의 NTFS 순서, `engine_client/tests/real`의 벽시계 의존(heartbeat를 500 ms `wait_until`로 몰고, `start`를 기다리는 동안 heartbeat가 없다).
- 렌즈 밖이라 깊게 보지 않음: bench `drive.rs:151`이 무장 거부 직후 루프를 끊을 때 보호를 일부만 적용한 채널의 끝 상태가 기록되는지(판정 48.2), `hbs_engine` 비상 길의 leave 흐름.
- 실제 COM, 제어선, 화면, 실장비.

REVIEW S3-X-C 049ca48 verdict=수정 필요
