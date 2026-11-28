# AIC-P 검토
- reviewed_commit: 1da10416e8e04308086f128a44a777096d1aa649 | base: 0bfa3cdae2f1c8e3b905022d69e63e0cf342e7b5 | verdict: 수정 필요

별도 검토(ADR 0026: 실행과 무장의 길, 벤치 실행 확인, 경로 규칙)다. 앞 회차에 검토가 없었으므로 이 검토는 base부터 보고된 커밋까지 전부를 본다.

## 수행한 검증

- 읽은 것: `AGENTS.md`(Rev 18), `brief.md`, `fix-r2.md`, `fix.md`, `scope.txt`, `report.md`(와 `report-r2.md`), `AIC-C/plan.md`의 「가용성 판단의 자리」와 「AIC-P」, `FR/judgment.md`의 「AIC-C」~「AIC-P」, ADR 0045, 계약 59 전부, 차이에 든 문서 여섯.
- `git diff 0bfa3cda...1da10416`를 끝까지 읽었다(코드 7133줄). `tests/aic_p/bench.rs`는 git이 바이너리로 보아(F8) `--text`로 읽었다.
- 차이 밖에서 판단에 필요한 코드를 읽었다: `hbs_view_run`의 `Launch::confirm`·`advance`·`authorized_target`·`review::surface`·패널의 `LaunchEvent` 구독, `hbs_view_bench`의 `BenchAction::enabled`·`unavailable`과 `ApprovalDialog::answer`, 조립의 `bench_action`·`inspect`·`discover`·`create_document`·사람의 가져오기, `hbs_runs`의 `RunView`·`RunEntry`·`EntryState`, `hbs_wire::operate::facts`의 `halt`·`RecordEntry`·`StartSimulation` 쓰기, `hbs_files`의 `SaveBaseline::Absent`.
- 범위: 바뀐 경로가 모두 `scope.txt`의 `path` 안이다. `hbs_runs/src/lib.rs`와 `hbs_assist/src/operate.rs`의 더함은 `pub use`와 주석뿐이다.
- 트리에 `NotInThisStage`가 없다(grep 0). 바뀐 제품 코드에 `unwrap`·`expect`·`dbg!`·`todo!`·`#[allow]`·환경 변수 읽기·sleep이 없다. fixture와 시험 글의 값은 `C:\EXAMPLE`, scratch, `EXAMPLE0001` 같은 가짜다.
- cargo와 gate는 돌리지 않았다(지시 없음).

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| plan 1 ACC-7.9 | 충족 | `look::the_state_is_what_the_screen_shows`(손 바이트), `paths`의 `다른 실행이 진행 중임`, `runs::a_persons_start_meanwhile_…` |
| plan 2 ACC-7.10 | 충족(판정의 예외) | `runs::an_allowed_run_…`, `cards::*`. withdrawn 둘째 카드는 판정이 받은 예외 |
| plan 3 ACC-7.11 | 충족 | `bench::an_unarmed_…`, `bench::an_armed_…`, `operate::tests::no_operation_is_a_persons_answer`. 다만 무장 길의 판단이 사람의 [무장]과 다르다(F4) |
| plan 4 ACC-7.12 | 미충족 | `without-approval`은 충족. 수락한 전원 넣는 줄의 실행 전 확인은 카드만 기다리고 창이 어디에도 뜨지 않는다(F1). 시험이 그것을 보지 않는다 |
| plan 5 ACC-7.13 | 충족 | `cards::a_cancelled_turn_…`, `runs::a_persons_start_meanwhile_…`, `bench`의 턴 취소와 창 닫힘 |
| plan 6 ACC-7.15 | 충족(연결점 자체는 판정의 예외) | `paths::unavailable_operations_…` |
| plan 7 ACC-7.16 | 충족 | `wizard::…`, `same::a_discovery_answers_only_how_many_it_found` |
| plan 8 같은 판단·같은 화면 | 일부(판정이 나머지를 AIC-F로) | `same::*`, `paths`의 고름. `export_test`의 판단은 나누지 않았다(F12). `list_records`의 화면 대조가 비어 있는 이력만 본다(F2) |
| plan 9 gate, `NotInThisStage` | 보고상 핵심 PASS, 트리 0 | 돌려 보지 않음 |
| brief 10 판단 5 | 충족 | AIC-S 상태 표시줄, AIC-V 그려진 카드와 답·거두기 가름, R7 낱말, AIC-R 행과 `started_by`, AIC-A `start_with_control`과 `Peer::start` 지움, AIC-M2 계약 줄 |
| brief 11 변이 | 충족 | 보고의 표. 다만 F1, F2의 시험은 그 이름의 변이 밖을 잡지 못한다 |
| brief 12 | 충족 | 재생 엔진, 실제 `hbs_control_mcp.exe`, scratch 폴더 |
| brief 13 | 충족 | grep 0 |
| fix 2 (Q2) | 충족 | `runs`의 `f-started-by` |
| fix 3 (Q4의 1~6) | 일부 | 1·3·4·6 충족, 2는 F1, 5는 판정대로 AIC-F |

## 결함

회차 판정의 상태:
- fix.md Q1: 해결(열하나는 판정대로 남김). 단 목록 밖의 멤버를 알리지 않고 빈 값으로 채운 곳이 있다(F2).
- Q2: 해결. 계약 10절의 문장이 낡았다(F9).
- Q3: 해결.
- Q4의 1: 해결. 2: 미해결. 카드는 기다리지만 확인 창이 뜨지 않는다(F1). 판정이 AIC-F로 옮긴 "[확인하고 실행] 뒤의 시작"이 막힌 원인은 이 꾸러미의 코드다. 3·4·6: 해결. 5: 판정대로 AIC-F.
- Q5, Q6: 해결(판정대로).
- fix-r2.md P1·P2: 해결. P3: 해결(만들지 못하면 원인과 함께 panic). P4: 해결(코드와 7절. 앱 시험은 판정대로 AIC-F).

F1 [주요] `crates/hbs_view_run/src/launch.rs`의 `Launch::start_operation`(282행)과 `Launch::confirm`(431행). 계약 59의 4.3(실행 전 확인이 사람에게 뜬다), `hbs_view_run.md` 「조작의 시작」("실행 전 확인은 다시 실행처럼 패널에 뜨고(`RevealReview`)"), plan 수용 기준 4.
   실패 방식: 수락한 전원 넣는 줄이 있는 파일을 AI가 `start_simulation`으로 시작한다(벤치 실행 확인을 지난 `start_bench_run`도 같다). `start_operation`이 `review_for_rerun = true`로 둔 뒤 부르는 `confirm`이 그 값을 `false`로 되돌린다. 그래서 검토가 오면 패널은 `RevealReview`를 내지 않고 포커스도 옮기지 않는다(`panel.rs` 141행의 조건). 패널의 면(`review::surface(true, …)`)은 그리지 않는다. 그리는 면은 실행 설정 창의 것뿐인데 그 창은 열려 있지 않다. 카드는 `실행 전 확인 기다림`에 남고, 사람이 답할 창이 어디에도 없다. 카드는 턴 취소나 대화 닫기로만 끝난다. 기대: 확인이 사람에게 뜨고, 사람의 [확인하고 실행]이나 [취소]로 카드가 이어지거나 끝난다. `runs::an_accepted_energizing_line_asks_before_the_run_even_without_approval`은 카드 상태와 시작 없음만 본다. 그래서 이 결함을 잡지 못한다(보고의 "검토 면의 버튼을 찾지 못했다"가 이 증상이다).

F2 [주요] `crates/hbstudio/src/assembly_operate_look.rs`의 `run_facts`(`halt: None`)와 `records_facts`(`exit_code: None, complete: None, unreadable: None`). 정직성 규칙 2·6, 계약 59의 3.1(`get_run`의 `halt`, `list_records`의 `exit_code`·`complete`·`unreadable`), 7절("표가 `null`을 적은 자리(없음이 뜻인 자리)만 `null`").
   실패 방식: (a) 디버그 실행이 중단점이나 일시 정지에서 멈춰 실행 패널이 그 멈춤을 보이는 동안, `get_run`이 `"halt":null`(멈춤 없음)을 답한다. 멈춤의 상태와 줄은 조립이 닿는 `RunView::debug`에 있다. (b) 이력에 기록된 실행(`EntryState::Recorded { complete, exit }`)이 있으면, `list_records`가 항목마다 `"exit_code":null,"complete":null`을 답한다. 결과 패널은 그 값을 보인다. 읽지 못한 기록(`EntryState::Unreadable`)에는 `unreadable` 글이 없다. 이 멤버들은 보고의 「지을 수 없는 사실」에도 없어, 알리지 않고 빈 값으로 채운 것이다. 기대: 화면이 보이는 값 그대로다. 짓지 못하면 `이 판에서 지을 수 없는 사실`이다. `same::the_operations_change_the_screen_as_the_commands_do`의 `list_records`는 빈 이력(`"total":0`)만 본다. 그래서 이것을 잡지 못한다.

F3 [주요] `crates/hbstudio/src/assembly_operate_run.rs`의 `perform_run`(`StartSimulation`의 대상 검사)과 `operate_runs`(사실), `launch.rs`의 `advance` 안 `authorized_target`. 계약 59의 4.3과 11절(AI 벤치 실행은 실행마다 무장 대화상자나 벤치 실행 확인), 3.3(`start_simulation`의 결과 `target: simulated`).
   실패 방식: 조작은 대상을 수행 때 한 번 본다. 실행의 대상은 Launch가 뒤에 `advance`에서 그때의 작업공간으로 다시 정한다. Launch가 기다리는 동안(탭에 없는 파일의 문서 열기, 디버그 시작의 중단점 풀기, 실행 전 확인)에도 대상 고르기는 꺼지지 않는다(`choice_reason`은 진행 중인 실행만 본다). 그동안 사람이 벤치를 연결해 무장하고 대상을 벤치로 바꾸면, 그 AI 실행은 `requested_by`가 agent인 벤치 실행으로 시작한다. 무장 대화상자도 벤치 실행 확인도 지나지 않는다. 카드의 답은 `start_simulation`의 `"target":"simulated"`다. 기대: AI가 시작하는 벤치 실행은 그 실행의 사람 확인 없이 시작하지 않는다. 답의 사실은 실제로 시작한 실행의 것이다. 반대 방향도 있다: 확인을 지난 `start_bench_run`이 기다리는 동안 벤치를 닫고 대상을 시뮬레이션으로 바꾸면, `arming: confirmed_by_person`의 답이 시뮬레이션 실행에 붙는다.

F4 [주요] `crates/hbstudio/src/assembly_operate_run.rs`의 `ask_arming`(무장되지 않은 벤치의 `start_bench_run`). 계약 59의 4.3("사람의 [무장]과 같은 길로 무장 대화상자"), ADR 0045 A의 1(같은 가용성 검사).
   실패 방식: 사람의 [무장](`bench_action`)은 먼저 `BenchAction::Arm.enabled`를 본다(신선한 벤치, 지문 있는 관찰, 상태 `Disarmed`·`SafeConfirmed`). 아니면 `현재 벤치 상태에서 쓸 수 없음` 알림으로 끝나고 창을 열지 않는다. 조작은 연결이 있고 무장되지 않았으면 그 판단 없이 `approval(Arm)`을 바로 연다. 그래서 상태를 모르는 벤치, 응답을 기다리는 벤치, 지문 없는 관찰, 그 밖의 상태(결함 같은 것)의 벤치에서, 사람의 단추로는 열리지 않는 무장 대화상자가 뜨고 카드는 `무장 확인 기다림`이다. 그 창의 [무장]은 대화상자 자신의 검사(관찰·목적·지문)가 거부한다. 사람은 취소할 수밖에 없고, 카드는 `수행하지 못함(무장 확인 취소)`로 끝난다. 기대: 그 상태에서 사람의 [무장]이 주는 판단과 이유를 받는다.

F5 [주요] 카드가 끝나지 않는 길. `crates/hbstudio/src/assembly_operate_act.rs`의 `NewTest`, `assembly_operate_run.rs`의 `BenchConnect`·`BenchDiscover`·`BenchClose`. 정직성(카드가 사실을 보인다), 계약 59의 5절(한 번에 하나), 9절 「삼킨 오류」.
   실패 방식: 사람의 길이 곧바로 거부하거나 실패를 알림으로만 말하면, 조작이 기다리는 사건이 오지 않는다. 그래서 카드가 `수행 중`에 남는다.
   - (a) `new_test`: `create_document`에서 `Documents::create_with`가 곧바로 거부하면 알림만 있다. `Created`도 `CreateFailed`도 없다.
   - (b) `bench_connect`: 이미 검사가 도는 중이면 `inspect_with_scope`가 그냥 돌아간다. 벤치 파일을 읽지 못하면 알림만 있다. DUT나 벤치를 고르지 않았으면 찾기 창이 뜨는데, 사람이 그 창을 닫는다. 사람이 연결 검토를 취소한다. 어느 경우도 `operate_station`이 기다리는 관찰이나 `bench.error`를 만들지 않는다.
   - (c) `bench_discover`: 세션 시작이 곧바로 실패하면 알림만 있다.
   - (d) `bench_close`: 닫기가 실패해 연결이 남는다.
   수행 중인 카드는 턴 취소로 끝나지 않는다(계약 5절). 그래서 그 대화의 다음 조작은 대화를 닫을 때까지 모두 `거부됨(앞 조작이 끝나지 않음)`이다. 기대: 카드가 그 거부나 실패의 이유로 끝나고 답이 간다.

F6 [경미] 승인 뒤에야 보는 인자와 대상. `assembly_operate_act.rs`의 `choose_file_for`(이름)과 `set_setting_for`(값), `assembly_operate_run.rs`의 `perform_run`(대상, 연결, `profile`, 태그 이름). 계약 59의 3절("인자 자체의 문제는 같은 꼴의 이유(`unavailable`)"), 4.1("쓸 수 없으면 승인을 묻지 않고"), `unavailable.operate`의 차례.
   실패 방식: 설정 11이 꺼진 동안 다음 조작이 오면, 카드가 `허용 기다림`으로 사람의 [허용]을 받은 뒤, 바뀐 것 없이 `쓸 수 없음(…)`으로 끝난다: 프로젝트에 없는 이름의 `choose_dut`, 받지 않는 값의 `set_setting`, 연결이 없는 `start_bench_run`, 대상이 벤치인 `start_simulation`. 기대: `가용성 확인 중`에서 곧바로 `쓸 수 없음(이유)`다. 경로와 파일의 검사(`argument_state`)는 이미 그렇게 한다.

F7 [경미] `assembly_operate_run.rs`의 `operate_station`과 `arming_closed`의 `무장 확인 취소`. 정직성.
   실패 방식: 사람이 카드의 무장 대화상자에서 [무장]을 눌렀는데 무장되지 않으면(엔진의 거부, 응답 뒤에도 무장되지 않은 상태), 카드가 `수행하지 못함(무장 확인 취소)`로 끝난다. 사람이 취소했다고 말하는 것이다. 기대: 무장하지 못한 이유를 말한다.

F8 [경미] `crates/hbstudio/tests/aic_p/bench.rs` 112행. 소스는 글 파일이다(7절).
   실패 방식: 문서 주석 `[취소] (` 다음, `[무장] (1)`과 짝인 자리에 NUL 바이트(0x00)가 있다. 그래서 git이 파일을 바이너리로 본다. `git diff --stat`은 `Bin 0 -> 12034 bytes`, `--numstat`은 `- -`만 보인다. 9절 절차의 차이 읽기에서 이 파일의 내용이 보이지 않는다.

F9 [경미] 계약 문서의 낡은 문장.
   - `docs/interfaces/hbs_control_mcp.md` 10절의 `hbs_record::started_by` 항목: "`StartedByRecord`는 다시 내보내지지 않는다: 조립은 그 값을 기록에서 읽은 것으로만 싣는다". 코드는 `hbs_runs`가 다시 내보내고, 조립이 기록이 없는 실행에 `RunView::started_by`를 `StartedByRecord::Read`로 싣는다. 같은 커밋의 `hbs_assist.md`와 `hbstudio.md`는 그렇게 적는다.
   - `docs/interfaces/hbs_view_bench.md` 「AI 조작: 벤치 실행 확인」의 시험 줄: "조립의 차례(`bench-armed.operate`)는 이 판의 시험이 돌지 않았다: 무장된 벤치 세션의 재생 대화록이 없다". 회차 3의 `aic_p::bench`가 그 차례를 돈다.
   - `docs/interfaces/hbs_view_run.md`의 `RevealReview` 문장은 지금 코드의 동작과 다르다(F1).
   실패 방식: 읽는 이가 계약에서 구현과 반대되는 표면과 시험 상태를 읽는다.

F10 [경미] `crates/hbstudio/src/assembly_operate_paths.rs`의 `system_text`와 `check`. 계약 59 4.4(a)의 `경로를 확인하지 못함 {path}: {시스템의 글}`, 3절("이유의 `{path}`도 받은 글 그대로").
   실패 방식: OS가 경로를 풀지 못하면, `{시스템의 글}` 자리에 두 언어 모두 `io::ErrorKind`의 Rust 이름(`PermissionDenied` 같은 것)이 든다. 시스템의 글이 아니다. 대화 폴더 뿌리를 풀지 못하면, `{path}`가 에이전트가 준 경로가 아니라 뿌리의 절대 경로다. 사용자 프로필 아래의 경로가 에이전트에게 간다.

F11 [경미] 두 언어의 짝. `assembly_operate_run.rs` `ask_bench_run`의 `selection`, `assembly_operate.rs` `finish_facts`의 그 밖의 오류. ADR 0045 A의 9, 계약 7절.
   실패 방식: 한국어 창의 벤치 실행 확인 셋째 행이 `테스트 파일 · welcome.hbt · test Power on`이다(`test`·`tag`가 영어 그대로). `performed`가 `LineTooLong` 밖의 오류를 내면 이유의 `ko`가 영어 글이다.

F12 [경미] `crates/hbstudio/src/assembly_operate.rs` `operation_available`의 `ExportTest => Ok(())`. `plan.md` 「가용성 판단의 자리」의 `export_test` 행(인자 `source`로 명령과 같은 판단을 하는 함수로 나눔), 계약 3.2(`source`는 프로젝트의 `.hbt`, 이유는 그 명령의 이유).
   실패 방식: `source`가 `.hbt`가 아닌 프로젝트 파일(예: `board.dut.toml`)인 `export_test`는 카드가 승인을 받은 뒤 변환의 파일 오류로 `수행하지 못함`이다. 사람의 `hbstudio.test.export`는 그 파일의 탭에서 `no_such_view`의 이유로 꺼져 있다. 기대: 나눈 판단의 이유로 `쓸 수 없음`이다.

F13 [경미] 답 없이 일찍 돌아가는 갈래. 지금은 닿지 않는다. 대상: `perform_look`의 `_ => return`, `perform_change`·`perform_run`의 `_ => {}`, `perform_run` `StopRun`의 패널 없음, `import_for`·`export_test_for`의 경로 없음, `choose_file_for`의 `text(name)` 없음, `start_bench_card`의 다른 동작. 9절 「삼킨 오류」.
   실패 방식: 그 갈래에 들면 잡은 카드가 답 없이 `수행 중`에 남는다(F5와 같은 결과). 덧붙여, `state_facts`의 턴 0과 `stop_available`의 패널 없음은 상황과 맞지 않는 낱말(`진행 중인 실행 없음`, 팩 없음의 글)을 이유로 쓴다.

## 계약의 문제

1. **UNC 경로와 사람의 답 전의 접속.** 4.4의 최종 경로 견줌은 `가용성 확인 중`, 곧 사람의 [허용] 전에 OS에게 경로를 풀게 한다. 절대 경로를 받는 칸(`open_folder`, `new_project`·`open_example`의 폴더, `import_test`의 `source`, `export_test`·`export_record`의 대상)에 `\\<호스트>\<공유>\…`를 주면, 앱이 사람의 답 전에 그 호스트에 붙는다(SMB 연결과 그 인증). 계약은 원격 경로와 UNC 경로를 어떻게 다룰지 적지 않는다.
2. **`get_run`의 `verdicts[].verdict` 철자.** 7절은 철자가 있는 낱말에 `spelling`을 요구한다. 그런데 `verdict_counts_in`에는 철자가 없어 `spelling: None`으로 쓴다. 보고가 질문으로 남겼고 판정에는 없다.
3. **`bench_connect`가 사람의 연결 검토를 기다리는 동안의 카드 상태.** 4.1·4.3의 네 기다림 밖이다. 그동안 카드는 `수행 중`이다. F5의 (b)와 맞물린다.
4. **AI 시작이 저장하는 다른 입력.** 실행 설정의 길(EXE-8)은 저장 안 된 실행 입력(DUT 프로필 문서 같은 것)을 시작 전에 저장한다. 4.4는 `file`의 저장 안 된 편집만 거부한다. 그래서 AI 실행의 승인 하나로 다른 문서의 저장이 일어난다. 그 저장은 `save_document`라면 카드로 하는 일이다. 계약이 이것을 받는지 적혀 있지 않다.

## 확인하지 못한 것

- cargo와 gate를 돌리지 않았다. 보고의 핵심 gate PASS는 원문으로만 보았다.
- 다음은 코드를 읽어서만 판단했다.
  - F3: 사람이 대상을 바꿀 수 있는 틈의 실제 길이(문서 열기, 중단점 풀기, 실행 전 확인).
  - F5: `Documents::create_with`가 곧바로 거부하는 실제 조건, 연결 검토의 취소가 스테이션 사건을 내지 않는다는 것.
  - F4: `ApprovalDialog::answer`의 자체 검사가 `Arm.enabled`가 거짓인 모든 상태에서 무장을 막는지. 읽은 범위에서는 관찰, 목적, 지문을 다시 본다.
- 앱의 `open_chat`이 `Peer::start_with_control`과 `attach_operations`로 대화를 여는 길은 앱 시험이 거치지 않는다. `aic_p`는 모델에 `Link::ready`를 직접 붙이고, 재생 ACP 상대는 쓰지 않는다. 아래 층(`hbs_agent`, `hbs_assist`)의 시험만 그 길을 본다.
- 디버그 시작(`debug: true`)의 `requested_by`, `pause_run`·`debug_control`의 앱 흐름은 시험이 없다(판정대로 AIC-F).
- 다음은 이 검토 밖이다: 연결점(junction) 자체, 실제 에이전트, 화면의 모양(벤치 실행 확인, 카드, 실행 패널의 시작한 쪽 행). 소유자 확인이 필요하다.

REVIEW AIC-P 1da10416e8e04308086f128a44a777096d1aa649 verdict=수정 필요
