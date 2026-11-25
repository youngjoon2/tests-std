# FX-SAFE 검토
- reviewed_commit: 66d0a5cf9146efe1d4fcaafa59d62edcbf7970ac | base: 7f231b866ece1c0a6b1242eefcc56c06786a0344 | verdict: 수정 필요

## 수행한 검증

- `brief.md`, `scope.txt`, `report.md`, `packages/FR/fix-common.md`, worktree의 `AGENTS.md`(Rev 16)를 읽었다.
- worktree `g1`에서 `git diff <base>...66d0a5cf`의 45개 파일을 끝까지 읽었다: `hbs_wire`(본문, 메서드 표, 가림, 시험), `hbs_cli`(`bench/recovery.rs`, `bench/interactive.rs`, `bench/service.rs`, `engine_control.rs`, `bench/mod.rs`, 시험), `hbs_engine_client`, `hbs_station`(새 `recovery.rs`, `bench.rs`, `session.rs`, 시험 장치), `hbs_view_bench`(새 `ledger.rs`, `lib.rs`, `rows.rs`, 시험), `hbstudio`(`assembly_bench.rs`, `tests/fx_safe/`), 계약 문서 여섯, `fixtures/s9/safe/` 다섯, `fixtures/README.md`, 정책 두 파일.
- 변경 밖에서 맞춰 본 코드: 엔진의 연결된 벤치 루프(`bench/drive/live.rs`의 `mail`: 세대 없는 요청은 `busy / bench_connected`), 우편함의 Urgent 칸(`service.rs`의 `submit`/`poll`), 진단 큐의 넘침 처리(`run_bridge.rs`의 `Diagnostics`, `engine_control.rs`의 `DiagnosticFailed`), 명령줄 `safe`의 진입(`main.rs`, `stage_three.rs`: `bench::safe` 밖의 관문 검사 없음), 엔진 모드의 `install`(`engine_control.rs`의 `with_machine_root`), Station의 `request_bench` 공통 검사와 `bench_control_lost`, 벤치 패널의 `read_ledger` 촉발 자리, 환영 쪽의 연결 중 막기(`welcome_busy`).
- 엔진 모드 `recover`의 `?` 자리를 모두 봤다. 장비에 닿기 전(벤치 파일, `before_lock`, 저장소 열기, 기록부 읽기, `DeviceKey`)에만 있고, 그 뒤는 모두 답에 적힌다. `Lines`는 쓰기 오류를 버린다. 그 이유(진단 큐가 넘침을 제 장애로 알리고 제어 통로가 끝남)는 코드에서 확인했다.
- fixture의 바이트: CR 0개, BOM 없음, 주소는 192.0.2.0/24, 경로는 `C:\EXAMPLE\…`, 세션은 `EXAMPLE_SESSION`. `rigol.dp800`, `DP832`는 base의 `fixtures/s2/example/benches/desk3.bench.toml`에 이미 있다.
- cargo와 gate는 돌리지 않았다(지시). gate 결과는 보고에 붙은 것만 봤다.

## 수용 기준 대조

1. 창 없는 시험
   - 시작하면 알림이 선다: `hbstudio`의 `fx_safe::the_ledger_is_named_with_its_bench_file_and_the_prompt_makes_it_safe_without_a_connection`. 시험의 임시 기록부로 시작하고, 물음과 그 세부를 본다. 충족.
   - [안전 상태로]가 연결 없이 엔진의 안전 길을 지난다: 두 시험으로 나뉜다. 화면→재생 상대(`hbstudio` `fx_safe`)와 클라이언트→실제 엔진→루프백 가짜(`hbs_cli` `bench_run::interactive::recovery`). 둘은 손 대화록과 같은 코덱으로 이어진다. 엔진 쪽은 `hbs safe`와 한 함수이고, 장비 바이트 `ID? STOP STATE?`가 명령줄과 같다. 충족. 화면에서 실제 엔진까지 한 시험으로 도는 것은 없다(아래 "확인하지 못한 것").
   - 결과 낱말과 기록부의 변화가 엔진의 답과 같다: 답이 물은 채널을 모두 담을 때는 충족. 답에 물은 채널이 빠진 경우는 F1.
2. 잃은 답과 실패: `알 수 없음`, `실패`, 남는 기록부를 화면, 패널, Station, 클라이언트, 엔진 층에서 본다. 충족.
3. `hbs safe --bench`의 지금 시험: 시험 코드는 바뀌지 않았다. 명령줄 바이트도 바뀌지 않았다(`distinct_ports`의 글은 고른 언어로 같고, 건너뛴 채널의 줄은 차례가 같다). 보고의 gate PASS를 근거로 충족.
4. 새 화면 라벨은 두 언어이고, 상태 낱말은 고정 어휘다. 충족.
- 판단 1(같은 안전 길, 가드, 화면이 상태를 만들지 않음): 엔진 쪽은 충족. 화면이 답을 읽는 몫은 F1.
- 판단 2(`hbs_engine_client`로만, 계약 변경은 `hbs_wire.md`와 손 대화록을 같은 커밋에): 충족(29.1, `fixtures/s9/safe/`, 정책 두 파일은 `protected`로 허용됨).
- 판단 3(실장비): 시험은 장비, COM, 바깥 네트워크를 열지 않는다. `hbs_cli` 시험은 testkit의 127.0.0.1 루프백 가짜를 쓴다(아래 "계약의 문제").

## 결함

F1 [주요] `crates/hbs_view_bench/src/ledger.rs`의 `recovery_state`(120행)와 `recovery_lines`(151행). 이 둘을 쓰는 자리도 같다: `crates/hbstudio/src/assembly_bench.rs`의 `recovery_changed`, `rows.rs`의 `add_recovery`. 어긴 요구: AGENTS 2절 2·6("모르는 것은 값이다", "없는 것은 0, 통과로 바꾸지 않는다"), 지시 목표 2("결과를 채널마다 보인다"), 판단 1("화면은 엔진이 답한 결과만 보인다").
   실패 방식: 기록부에 벤치 `desk3`의 채널 둘이 있다. 열린 프로젝트의 `desk3.bench.toml`은 장비 주소가 기록과 다르다. 앞 세션 뒤에 파일을 고쳤거나, 같은 벤치 이름의 다른 프로젝트일 때다. 사용자가 [안전 상태로]를 누른다. 엔진은 주소가 맞는 항목을 찾지 못하고 명령줄처럼 "이 벤치에 주소가 일치하는 통전 기록부 항목 없음"으로 종료 0을 낸다(`bench/recovery.rs` 433행). 답은 `all_confirmed: true`이고 세 목록이 비었다. 관찰: 알림은 `연결 없이 안전 상태로 · 벤치 파일 <경로> · 안전(확인됨)`이다. 패널의 복구 행은 같은 글을 성공 모양으로 보이고, 채널 행은 없다. 물은 두 채널은 어느 줄에도 나오지 않는다. 기록부를 다시 읽으면 둘이 그대로 `통전 가능성 남음`이다. 일부만 맞을 때도 같다. 벤치 파일에서 장비 하나가 빠졌거나 계획 없는 항목이면, 맞은 장비가 확인되는 순간 `안전(확인됨)`이 되고 빠진 채널은 말해지지 않는다. `LedgerRecovery::asked`는 답을 잃은 경우에만 읽힌다. 기대: 엔진이 손대지 않은 채널(물었으나 답에 없는 채널)은 이름과 함께 결과가 없다고 보이고, 벤치 파일 전체가 `안전(확인됨)`으로 보이지 않는다. 이 화면 해석을 정한 것은 이 꾸러미의 계약 글이다(`hbs_view_bench.md` "`안전(확인됨)`(맞은 의도를 모두 확인)", `hbstudio.md` "모든 항목을 확인하면 `안전(확인됨)`"). 이 경우를 보는 시험은 없다.

F2 [주요] `crates/hbstudio/src/assembly_bench.rs`의 `make_ledger_safe`(1258행, 1282~1296행)와 `read_left_energized`(241행). 가용성 판정은 `crates/hbs_station/src/recovery.rs`의 `recovery_available`(59행)이다. 어긴 요구: 지시 목표 2("벤치 패널의 `통전 가능성 남음` 행과 상태 표시줄의 [안전 상태로]가 연결이 없어도 그 채널을 안전 상태로 보낸다"), `make_safe` 주석의 FR-UXB-5("보낼 수 없는 요청을 조용히 버리지 않는다"), AGENTS 2절 1.
   실패 방식: 조립이 기록부를 읽는 때는 시작할 때, 다른 프로젝트 폴더를 열 때, 복구 답을 받은 뒤뿐이다. Station의 `left_energized`와 조립의 `left.channels`는 그 읽기의 것이다. 패널의 [통전 기록부 다시 읽기]는 패널의 행만 바꾸고 둘을 바꾸지 않는다. 아래 셋이 나온다.
   - (a) 앱을 빈 기록부로 시작했다. 실행 중에 다른 엔진(터미널의 `hbs run --bench`)이나 이 앱의 엔진이 통전한 채 죽어 기록부에 벤치 X의 채널이 남았다. 사용자가 패널에서 기록부를 다시 읽으면 X의 `통전 가능성 남음` 행이 보인다. 그 행을 활성화하거나 상태 표시줄의 [안전 상태로]를 누르면 `recovery_available()`이 거짓이다(`left_energized == Some(0)`). 알림은 `연결 없이 안전 상태로 · 쓸 수 없음(연결 안 됨)`이고 요청은 가지 않는다.
   - (b) 이 앱의 엔진이 연결된 채 끝났으면 `bench_control_lost`가 `connection`을 남긴다. 그래서 (a)의 알림 까닭이 `벤치가 연결되어 있음`이 된다. 엔진은 이미 없다.
   - (c) 시작 때 기록부에 벤치 `desk3`만 있었고 나중의 다시 읽기에서 X가 더해졌다. 이때는 `recovery_available()`이 참이지만 X의 행을 활성화해도 아무 일이 없다. `make_ledger_safe(Some("X"))`가 조립의 옛 목록에서 X를 찾지 못해 줄에 아무것도 넣지 않고, 알림도 없다.
   기대: 보이는 `통전 가능성 남음` 행의 벤치는 연결 없이 엔진에 물어진다. 물을 수 없으면 참인 까닭이 알림에 선다. 이 경우들을 보는 시험은 없다.

F3 [경미] `crates/hbs_view_bench/tests/panel/fx_safe.rs`의 `a_ledger_row_asks_for_its_bench_and_the_answer_is_shown_and_the_ledger_read_again`, `crates/hbstudio/tests/fx_safe/mod.rs`의 `the_ledger_is_named_with_its_bench_file_and_the_prompt_makes_it_safe_without_a_connection`. 어긴 요구: AGENTS 9절의 시험의 질(시험이 이름 붙인 변이를 잡는가).
   실패 방식: 두 시험은 "답으로 기록부를 세어 줄인 것(다시 읽지 않고)"을 잡는다고 적었다. 보고는 "답으로 행을 지움(패널 시험이 실패한다)"이라고 적었다. 그런데 바꿔 둔 파일 `energize-after.json`은 원래 기록부에서 답의 `settled` 채널만 뺀 것과 같다. 그래서 정산된 채널을 답에서 지우고 다시 읽지 않는 구현도 같은 행(채널 2만)과 같은 수(1)를 낸다. 두 시험 모두 그 변이에서 통과한다. 다시 읽기를 아예 하지 않는 변이는 잡는다(행 둘, 수 2가 남는다). 계약 `hbs_view_bench.md`의 "답으로 행을 지우지 않는다"를 지키는 시험은 없다.

F4 [경미] `crates/hbstudio/src/assembly_bench.rs`의 `pump_recovery`(1371행). 어긴 요구: FR-UXB-5(누르기가 조용히 사라지지 않는다), AGENTS 2절 6.
   실패 방식: 엔진 세션은 준비됐고 연결은 없으며, 다른 벤치 요청(예: 탐색)이 답을 기다린다. 이때 [안전 상태로]를 누르면 복구는 줄에만 들어간다. 그 요청의 답이 올 때까지 알림, 상태 표시줄, 패널 어디에도 바뀌는 것이 없다. Station의 `pending`이 `Recover`가 아니어서 ` · 안전 상태로 · 요청됨 · 엔진 응답 대기`도 붙지 않는다. 기대: 누른 것이 기다리는 중임이 보인다.

## 계약의 문제

- **TCP 루프백 허용.** AGENTS 3절은 "TCP는 `brief.md`가 허용한 곳에서만 127.0.0.1 루프백으로 쓴다"이다. 이 지시는 "시뮬레이션 쌍둥이와 감독된 가짜만 쓴다"라고만 하고 TCP를 명시하지 않는다. `hbs_cli`의 새 시험 셋은 기존 `hbs safe` 시험과 같은 testkit 루프백 가짜(`tcp:127.0.0.1:<port>`)를 쓴다. 바깥 네트워크, 실장비, COM은 열지 않는다. "감독된 가짜"에 이 루프백 가짜가 들어가는지는 주도 세션이 판정하기 바란다.
- **엔진 답의 모양.** `hbs_wire.md` 29.1은 "맞는 항목이 없으면 `all_confirmed`는 참이고 세 목록이 비었다"로 정했다. 명령줄은 이 경우를 따로 줄로 말하지만, 답에는 그 구별이 없다. 화면은 물은 채널과 답을 맞대어 보면 구별할 수 있다. F1의 판정에서 함께 보기 바란다.
- **보고의 절차 어긋남.** 띄우는 글은 편집 도구만 쓰라고 했다. 셸로 쓴 파일 몇 개(보고의 "변경 요약")는 AGENTS의 금지 사항에는 해당하지 않는다. 바이트(LF, CR 없음)는 위에서 확인했다. 기록 여부는 주도 세션의 몫이다.

## 확인하지 못한 것

- cargo, gate, 시험을 돌리지 않았다(지시). 시험이 통과한다는 것은 보고의 gate 출력에 기댄다.
- 화면에서 실제 `hbs.exe engine`과 장비 가짜까지 한 번에 도는 시험은 없다. 화면 쪽 시험은 재생 상대, 엔진 쪽 시험은 클라이언트에서 시작한다. 두 쪽 요청 바이트가 같다는 것은 같은 코덱과 손 대화록으로만 이어진다.
- 엔진에 벤치가 열린 동안 `bench.recover`가 `busy / bench_connected`로 거부되는지를 끝에서 끝까지 보는 시험은 없다. `a_recovery_takes_the_urgent_slot_and_names_no_session`이 세대 없음을 보고, `live.rs`의 기존 규칙이 거부한다. 거부되지 않더라도 열린 세션의 장비 잠금이 막는다고 읽었으나 돌려 보지 않았다.
- 행 활성화는 Enter만 시험한다. Space와 두 번 누르기는 보지 않았다.
- 물음의 모양과 길이, 패널의 답 행, 상태 표시줄 [안전 상태로]가 켜진 모양: 소유자 확인 필요(보고와 같다).
- 실장비에서의 안전 도달은 실장비 미검증이다.

REVIEW FX-SAFE 66d0a5cf9146efe1d4fcaafa59d62edcbf7970ac verdict=수정 필요
