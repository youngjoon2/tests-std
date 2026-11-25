# FR-FNB 검토
- tree: 39564011ee8202f2904c0059cf4ccd29016b61b4 | lens: FNB | reviewer: claude

## 수행한 검증

**읽은 문서**
- 기본: `AGENTS.md`, `D:\hbstudio-wt\coord\packages\FR\brief.md`.
- 설계: README, 0장, 7장, 11장, 그리고 4장과 16장의 해당 줄.
- 요구: `docs/spec/requirements.md`의 ACC-7.5.
- 설명서 `docs/manual/README.md`:
  - 실행 기록 내보내기, 결과 보기와 실행 이력, 기록 삭제
  - 저장과 디스크의 변경, 가져오기와 내보내기
  - 안전 상태로와 연결 닫기, 지금 판의 한계
- 계약: `hbs_cli.md`(3, 6, 8, 19~22절, 판정 77, 사람용 출력 언어, 기록 내보내기), `hbs_run_store.md`, `hbs_machine_store.md`, `hbs_files.md`(일부), `hbs_rpc.md`, `hbs_wire.md`, `hbs_link.md`, `hbs_engine_client.md`, `hbs_adapter.md`, `hbs_transport.md`, `hbs_driver_std.md`, `hbs_driver_gdb.md`, `hbs_driver_t32.md`, `hbs_agent.md`, `hbs_knowledge_mcp.md`, `conformance.md`, `safety-gate.md`.

**읽은 코드**
- 렌즈의 크레이트 전부를 읽었다: `hbs_cli`, `hbs_files`, `hbs_workspace`(파일 IO 쪽), `hbs_run_store`, `hbs_machine_store`, `hbs_rpc`, `hbs_wire`, `hbs_link`, `hbs_engine_client`, `hbs_adapter`, `hbs_transport`, `hbs_driver_std/gdb/t32`, `hbs_agent`, `hbs_knowledge_mcp`.
- 지적이 걸린 바깥 크레이트는 그 줄만 읽었다: `hbs_runs`, `hbs_view_results`, `hbs_view_packs`, `hbs_engine`, `hbstudio`.
- 읽은 방식:
  - 크레이트를 네 묶음으로 나눴다(명령줄 앞단, 엔진 호스트, 프로세스와 프로토콜, 어댑터·드라이버·AI). 같은 렌즈의 하위 읽기 넷이 먼저 읽었다.
  - 파일 저장, 문서, 설정, 기록 저장소, PC 저장소는 이 검토자가 직접 읽었다.
  - 아래의 지적은 모두 이 검토자가 해당 줄을 다시 읽어 확인했다.
  - 뺀 후보가 둘 있다.
    - 팩 검사 답이 256 KiB를 넘으면 제어 상실이 된다는 후보: `crates/hbs_cli/src/packs/management.rs:378-388`이 답을 쓰기 전에 크기를 재어 오류로 거부하므로 뺐다.
    - 적합성 기록이 팩 해시마다 늘어난다는 후보: `same_conformance`가 해시를 보지 않고 같은 열쇠의 기록을 바꿔 쓰므로 뺐다.

**돌린 것**
- 없다. cargo, gate, `hbs.exe`, GUI는 돌리지 않았다.
- `%LOCALAPPDATA%\hbstudio`에는 아무것도 쓰지 않았다.

## 지적

FR-FNB-1 [주요] [결함] driver_std: 동작 바이트를 보낸 뒤 `*OPC?` 단계에서 실패하면 결과가 `not_sent`다
   위치:
   - `crates/hbs_driver_std/src/worker.rs:380-393`: 주 동작이 끝난 뒤 `self.write(*OPC?)`를 부른다.
   - `worker.rs:262-277`: `write_marked`가 `controls(deadline, safety, false)`를 부른다.
   - `worker.rs:199-219`: 기한이 지났거나 취소됐으면 `sent=false`라서 `NotSent`다.
   - `crates/hbs_driver_std/src/io.rs:44-48`, `io.rs:253`: 0바이트 전송 오류도 `NotSent`다.
   실패 방식:
   - 조건: `opc = true`인 기술 파일(제품 템플릿 `templates/scpi_supply/supply.driver.toml`)로 `set`, `on`, `off`를 보냈고, 주 바이트를 다 쓰고 답까지 받았다.
   - 계기: `*OPC?`를 쓰기 전에 셋 가운데 하나가 일어난다.
     - Stop으로 취소됨
     - 절대 기한에 닿음(`command_interval` 대기 중에도 일어난다)
     - TCP reset 같은 0바이트 쓰기 오류
   - 관찰: 그 호출의 답이 오류 `not_sent`이고, 엔진 기록 줄도 `not_sent`다(`crates/hbs_engine/src/run.rs:300`). 사용자는 전원 켜기나 설정 명령이 장비에 가지 않았다고 믿게 된다.
   - 기대: 이미 보낸 동작이므로 `outcome_unknown`이다. 보낸 사실을 지켜야 한다.
   근거: `hbs_driver_std.md` 41행("쓰기 일부 진행, 닫힘과 IO 오류도 전송 진행에 따라 보낸 사실을 보존한다"), `hbs_wire.md` 158행(오류 종류의 뜻), AGENTS 2절의 2·5.
   확인: 코드를 읽음

FR-FNB-2 [주요] [결함] 되읽기가 없어 `지령됨`까지만 갈 수 있는 채널이 있으면 [연결 닫기]가 연결을 닫지 않는다
   위치:
   - `crates/hbs_cli/src/bench/drive/live.rs:50-52`: `connected_after = !shutdown && !(closing && result == SafeConfirmed) && …`
   - `live.rs:83`: `closing = false`
   - `crates/hbs_cli/src/bench/observation.rs:1043-1055`: `final_state`
   - `crates/hbs_cli/src/bench/interactive.rs:206-216`
   실패 방식:
   - 조건: 되읽기가 없는 릴레이처럼 끝 상태가 `Commanded`인 채널이 배선된 벤치에서 [연결 닫기]를 누른다.
   - 관찰:
     - 안전 순서 뒤 결과가 `SafeCommanded`라서 세션이 열린 채로 남고 `closing`이 풀린다. 다시 눌러도 같다.
     - 장비 잠금과 어댑터는 앱을 끝낼 때(제어 EOF)까지 남는다. 그동안 `hbs safe`, `hbs probe`, 다른 창의 연결은 "사용 중"을 받는다.
   - 기대: 확인할 수 없는 장비에서는 `지령됨`이 도달할 수 있는 최선이므로 닫기가 끝나야 한다. 상태는 `안전 지령됨(확인 불가)`으로 정직하게 남긴다.
   근거:
   - 설계 7장 "장비 소유와 통전 기록부": 최선 수준은 "확인 못 하는 장비라면 지령됨"이다.
   - 설명서 "안전 상태로와 연결 닫기": "일을 마쳤으면 [연결 닫기]를 누르세요". 닫히지 않는 경우를 말하지 않는다.
   - 계약 충돌: `hbs_cli.md` "유휴 벤치의 미확인 닫기"(판정 77)는 "확인되지 않은 채널이 남으면 닫기 응답에 그 상태와 열린 세대가 남는다"고 적어 이 동작을 정한다. 계약과 설계·설명서가 어긋나므로 주도 세션이 판정할 일이다.
   확인: 코드를 읽음

FR-FNB-3 [주요] [UX] 팩 관리와 벤치 요청이 거부될 때 실제 이유가 화면에 닿지 않는다
   위치:
   - `crates/hbs_cli/src/bench/service.rs:98`: 갈래에 없는 오류는 모두 `(InvalidRequest, "bench_request_refused")`가 된다.
   - `crates/hbs_cli/src/packs/mod.rs:29-34`: `CliError::Pack`
   - `crates/hbs_cli/src/packs/management.rs:378-450`: 거부 이유들
   - `crates/hbs_view_packs/src/manager.rs:567-580`
   - `crates/hbs_engine_client/src/types.rs:209-237`
   실패 방식:
   - 조건: 팩 관리자에서 설치나 허용이 거부된다. 예: "이미 설치된 팩 판과 충돌", "사용자 팩 자리 없음", "허용할 팩 id를 그대로 입력해야 함", "개발 중 지정에는 현재 프로젝트의 팩 폴더 필요", 설치 준비 실패. 또는 `MachineHost{control: None}`인 벤치 요청이 거부된다.
   - 관찰:
     - 그 원인 글은 `CliError::Pack`의 detail에만 있다. 제어 응답에는 `bench_request_refused`만 실린다.
     - 화면에는 「팩 작업 실패 · … · 이 버전이 모르는 값 bench_request_refused」 꼴만 보인다.
     - 엔진 stderr의 원인 글은 앱 어느 화면에도 나오지 않는다.
   - 기대: 「팩 작업 실패 · {상세}」에 거부의 실제 이유가 보인다.
   근거: 설명서 "팩 관리자 / 입력 칸과 단추"(「팩 작업 실패 · {상세}」), AGENTS 2절의 1·2, 설계 7장(고아와 소유 문제를 "이름으로 알린다").
   확인: 코드를 읽음. 실제 화면 글은 소유자 확인 필요

FR-FNB-4 [주요] [결함] 시뮬레이션 실행의 기록 머리가 PC 신뢰 기록을 읽지 않고 사용자·프로젝트 팩을 `not_enabled`로 적는다
   위치:
   - `crates/hbs_cli/src/run.rs:149-154`: `Destination::Simulation`의 `root()`가 `None`이다.
   - `crates/hbs_cli/src/loader.rs:486-497`: `apply_trust`는 `root`가 있을 때만 부른다.
   - `crates/hbs_files/src/load.rs:301-305`: 신뢰 상태를 모르는 사용자·프로젝트 팩의 기본이 `NotEnabled`다.
   - `crates/hbs_cli/src/run_inputs.rs:260-290`: `pack_flags`와 `packs`
   - `crates/hbs_cli/src/engine_control.rs:265-281`: 앱의 시뮬레이션 실행도 같은 길이다.
   실패 방식:
   - 조건: 이 PC에서 허용했거나 "개발 중"으로 둔 프로젝트 팩이나 사용자 팩의 타입이나 그룹으로 `hbs run --simulated`를 돌리거나 앱에서 시뮬레이션을 돌린다.
   - 관찰: 기록 머리의 `packs[].state`가 `not_enabled`이고, `flags`에 `development_pack`이 없다.
   - 기대: 쓴 상태를 그대로 싣는다. 읽지 않았다면 읽지 않았다고 적는다. 개발 중인 팩이면 표시가 붙는다.
   근거: AGENTS 2절의 1·5·6, 설계 7장 "기록"(플래그: 개발 중인 팩), 설계 4장 85행("무장 대화상자와 실행 기록에 표시"), `hbs_cli.md` 20.8절의 `packs`("the state it was used in").
   확인: 코드를 읽음

FR-FNB-5 [주요] [부족] 종료 경로 "USB 장비가 다시 잡힘"을 만드는 쪽이 제품에 없다
   위치:
   - 엔진만 받을 준비가 돼 있다: `crates/hbs_engine/src/safety.rs:183`(`Invalidation::UsbReattached`), `crates/hbs_engine/src/session_run.rs:253-291`.
   - `hbs_transport`, `hbs_driver_*`, `hbs_link`, `hbs_cli` 어디에도 이 입력을 만드는 곳이 없다(전 트리를 grep으로 확인).
   - `crates/hbs_transport/src/platform.rs:191-226`과 `crates/hbs_transport/src/platform/windows_serial.rs:105-130`은 장치 제거를 `Io`나 `Timeout`으로만 분류한다.
   실패 방식:
   - 조건: 실행 중에 USB 시리얼이나 HID 장비가 빠졌다가 다시 잡힌다.
   - 관찰: 드라이버가 IO 오류와 `outcome_unknown`을 낸다. "이름 있는 결함, 그 장비의 채널은 알 수 없음, 단계는 오류, 안전 순서"라는 정해진 처리는 오지 않는다.
   - 기대: 설계 7장 종료 경로 표의 그 행대로 처리된다.
   근거: 설계 7장 종료 경로 표, 16장 669행(33: "USB 다시 잡힘은 엔진 입력까지만이고 4단계 `hbs_transport` 2부가 넘겨받는다"). 7단계가 끝났는데 이어지지 않았다.
   확인: 코드를 읽음. 실제 계기는 소유자 확인 필요(실장비)

FR-FNB-6 [주요] [부족] 같은 정규 포트를 쓰는 장비 둘 이상(RS-485 멀티드롭)이 든 벤치는 연결, 실행, probe, safe가 모두 거부된다. 이유 글은 지난 "4단계"를 약속한다
   위치:
   - `crates/hbs_cli/src/bench/mod.rs:174-195`: `distinct_ports`
   - 이 검사를 부르는 곳: `crates/hbs_cli/src/bench/execute.rs:318`, `bench/mod.rs:313`, `crates/hbs_cli/src/bench/recovery.rs:284`
   - `DeviceKey`에 unit이 들지 않는다: `crates/hbs_machine_store/src/records.rs:141-148`
   실패 방식:
   - 조건: 국번만 다른 릴레이 보드 둘을 한 COM 포트에 적은 벤치를 쓴다.
   - 관찰: 「같은 포트 …에 장비 …와 …가 있음. 한 어댑터의 여러 인스턴스는 4단계에서 지원한다」로 거부된다. 영어 명령줄에서도 한국어다.
   - 기대: 한 어댑터가 그 인스턴스를 모두 맡는다.
   근거: 설계 4장 10행("RS-485 버스 하나에 릴레이 보드 여럿이 달리면 한 어댑터가 그 인스턴스들을 모두 맡는다"), `hbs_cli.md` 1830행(4단계 몫).
   확인: 코드를 읽음

FR-FNB-7 [경미] [결함] 마지막 줄이 찢긴 실행 기록은 결과 이력에서 "쓸 수 없음"이 되고 `hbs export`로도 내보낼 수 없다
   위치:
   - `crates/hbs_run_store/src/read.rs:138-145`: `MissingLf`
   - `crates/hbs_run_store/src/stage_three.rs:204-228`: `fold_run_with`
   - `crates/hbs_runs/src/load.rs:320-345`: 항목이 `EntryState::Unreadable`이 된다.
   - `crates/hbs_cli/src/export.rs:35-36`
   실패 방식:
   - 조건: 정전이나 프로세스 종료로 한 줄을 쓰다가 끊긴 실행 폴더가 있다.
   - 관찰:
     - 이력 항목은 「쓸 수 없음(… · {n}행 · 끝 LF 없음 …)」이다. 그 앞의 온전한 줄들의 판정은 보이지 않는다.
     - `hbs export`는 `hbs export · … · …: truncated final line …`과 종료 2로 끝나고 문서를 내지 않는다.
   - 기대: 꼬리가 없는 기록이므로 「기록 미완」이다. 온전한 줄까지의 투영이 보인다. 내보내기는 `[run]` 항목에 미완을 싣는다.
   근거: 설계 7장 "기록"("결과는 기록의 투영이다 … 꼬리가 없으면 미완이다"), `docs/spec/scenario-and-export.md` 30행(미완 실행), 설명서 "실행 이력"(「기록 미완 · 종료 코드 {n}」).
   계약 충돌: `hbs_run_store.md` 251행("끝 LF가 없는 바이트는 MissingLf 오류에 보존하며 접은 결과는 발행하지 않는다")이 이 동작을 정한다. 주도 세션이 판정할 일이다.
   확인: 코드를 읽음

FR-FNB-8 [경미] [UX] 실행한 적이 없는 새 프로젝트에서 결과 패널이 「실행 이력 없음」 대신 오류를 보인다
   위치:
   - `crates/hbs_run_store/src/stage_three.rs:144-145`: 폴더가 없으면 `Read` 오류다.
   - `crates/hbs_runs/src/load.rs:320-324`: 그 오류가 `HistoryState::Failed`가 된다.
   - `crates/hbs_view_results/src/view.rs:414-425`
   - `crates/hbstudio/src/assembly_run.rs:167-193`: 프로젝트가 준비되면 바로 이력을 읽는다.
   - `crates/hbs_workspace/src/example.rs:15-57`: 예제를 만들 때 `.hbstudio\runs`를 만들지 않는다.
   실패 방식:
   - 조건: 환영 탭에서 예제를 막 만들었거나, 아직 돌리지 않은 폴더를 연다.
   - 관찰: 이력이 경고 아이콘과 「쓸 수 없음(<프로젝트>\.hbstudio\runs: <같은 경로> · 지정된 경로를 찾을 수 없습니다 …)」을 보인다.
   - 기대: 「실행 이력 없음」. 기록이 없는 것은 없다고 보인다.
   근거: 설명서 "실행 이력"("이력이 비면 「실행 이력 없음」입니다"), AGENTS 2절의 6.
   확인: 코드를 읽음. 실물 화면은 소유자 확인 필요

FR-FNB-9 [경미] [결함] 계약에 있는 호스트 철자가 화면에 「이 버전이 모르는 값 …」으로 보인다
   위치: `crates/hbs_engine_client/src/types.rs:209-237`(`bench_reason_in`). 엔진 쪽에서 이 철자를 내는 곳은 `crates/hbs_cli/src/bench/drive/live.rs:188`, `crates/hbs_cli/src/bench/service.rs:77-98`, `crates/hbs_cli/src/bench/drive/live.rs:113-117`이다.
   실패 방식: 엔진이 이 판에서 내는 철자들이 앱의 표에 없다: `inputs_changed`, `digest_mismatch`, `stale_session`, `safety_pending`, `bench_connected`, `bench_request_refused`, `store_busy`, `store_format`, `link_failed`, `engine_refused`, `machine_store_failed`. 그래서 같은 판의 정상 철자가 「이 버전이 모르는 값 inputs_changed」처럼 보인다. 기대는 고정 어휘의 낱말이나 읽을 수 있는 이유다.
   근거: `hbs_wire.md` 1186행(철자 목록), ux.md 3절, AGENTS 2절의 2.
   확인: 코드를 읽음

FR-FNB-10 [경미] [결함] 어댑터 종료를 확인하지 못하면 장비 잠금이 남는다. 그 뒤 같은 앱의 다시 연결은 자기의 옛 세션 때문에 "사용 중"으로 거부된다
   위치: `crates/hbs_cli/src/bench/connection.rs:439-480`(`finish`), `crates/hbs_cli/src/machine.rs:178-230`, `crates/hbs_machine_store/src/write.rs:344-363, 536-568`
   실패 방식:
   - 조건: 어댑터 하나가 `Reaped::StillRunning`이나 `Failed`로 끝난다.
   - 관찰:
     - `finish`가 `self.locks.release()`에 닿기 전에 돌아가고, `MachineLocks`에는 Drop이 없다. 잠금 기록의 소유 엔진은 살아 있는 앱 엔진으로 남는다.
     - 어댑터가 나중에 끝나도 다시 [연결]하면 `owner_gone`이 엔진을 `Alive`로 보고 `Busy`를 낸다. 화면에는 자기 자신의 옛 세션 이름으로 「세션 … 사용 중」이 나온다.
     - 앱을 다시 띄우기 전에는 연결할 수 없다.
   - 기대: 어댑터가 끝났음이 확인되면 잠금이 풀린다.
   근거: `hbs_cli.md` 판정 77("어댑터가 EOF 계획을 마치고 종료한 뒤 장비 잠금을 놓는다"), 설계 7장 "장비 소유".
   확인: 코드를 읽음

FR-FNB-11 [경미] [결함] 없는 허가 id로 실행하면 허가 없음으로 조용히 바뀌고, 기록 머리에는 그 id가 허가로 남는다
   위치: `crates/hbs_cli/src/machine.rs:75-79`(`read_permit(..)` 뒤의 `.flatten()`), `crates/hbs_cli/src/bench/execute.rs:844-852`(`permit: permit_id`)
   실패 방식: `hbs run … --bench <파일> --arm typo`를 실행하면 장비를 연다. 무장은 권한 없음으로 거부된다. 그런데 `header.arming.permit`에는 `typo`가 적힌다. 기대는 「허가 typo 없음」으로 거부하는 것이고, 기록에 없는 허가를 적지 않는 것이다.
   근거: AGENTS 2절의 1·5, 설계 7장 "무인 실행".
   확인: 코드를 읽음

FR-FNB-12 [경미] [결함] `hbs run --simulated`에서 콘솔·전원 알림의 설치나 해제가 실패하면 아무 글 없이 종료 코드만 바뀐다
   위치: `crates/hbs_cli/src/stage_three.rs:180, 191`(`ConsoleGuard::install(..)?`, `guard.close()?`), `crates/hbs_cli/src/main.rs:273-283`(`Command::Run`의 `Err`는 글 없이 코드만 낸다)
   실패 방식:
   - 설치가 실패하면 stderr가 빈 채 종료 2다.
   - 실행이 끝난 뒤 해제가 실패하면, 기록을 접어 낸 종료 코드(0, 1, 3)가 2로 바뀌고 이유가 보이지 않는다.
   - 기대: 22.3절의 「hbs: 엔진 제어: 쓸 수 없음(…)」 줄이 나오고, 종료 코드는 기록의 접은 값이다.
   근거: `hbs_cli.md` 2.1절의 4, 6.2절, 22.3절.
   확인: 코드를 읽음

FR-FNB-13 [경미] [결함] 제어 줄 하나가 잘못되면 엔진이 제어 통로를 잃은 것으로 치고 원인을 `eof`로 기록한다
   위치: `crates/hbs_cli/src/engine_control.rs:900-955`(`Event::Fault`가 쓰기 오류가 아니면 `ControlLoss::Eof`)
   실패 방식: JSON이 아닌 줄이나 짝 없는 응답 줄이 오면 실행을 중단하고 안전화한다. stdin은 열려 있는데도 기록에는 「제어 상실 · eof」가 남는다. 기대는 원인이 이름으로 남는 것이다.
   근거: `hbs_cli.md` 22.5절 표(EOF, 심장박동, 출력 칸 넘침), AGENTS 2절의 1.
   확인: 코드를 읽음

FR-FNB-14 [경미] [결함] 벤치 실행 시작이 어떤 이유로 거부돼도 세부가 늘 `no_open_bench`다
   위치: `crates/hbs_cli/src/engine_control.rs:708-713`
   실패 방식: 벤치가 열려 있고 무장이나 유지 요청이 진행 중일 때 실행을 시작하면, 응답이 `Busy`인데 세부는 `no_open_bench`다. 화면에는 "바쁨 … 연결 안 됨"이 섞여 보인다.
   근거: `hbs_wire.md` 1186행(`no_open_bench`의 뜻).
   확인: 코드를 읽음

FR-FNB-15 [경미] [UX] 명령줄의 기본은 영어인데 호스트가 쓴 한국어 전용 글이 나온다
   위치:
   - `crates/hbs_cli/src/run.rs:443`: `--require verified: 3단계에는 실장비 검증 증거가 없음`. 기록의 거부 줄에도 들어간다.
   - `run.rs:550-575`: `--image`의 상세.
   - `crates/hbs_cli/src/loader.rs:877-881`: 줄 전체가 한국어다.
   - `crates/hbs_cli/src/packs/management.rs` 전체의 `bad(path, "…")`, `crates/hbs_cli/src/packs/trust.rs:373, 384`.
   - `crates/hbs_cli/src/bench/mod.rs:188`, `crates/hbs_cli/src/bench/recovery.rs:156, 435, 612`, `crates/hbs_cli/src/machine.rs:318-370`, `crates/hbs_cli/src/bench/connection.rs:450-457, 600-617`.
   - `crates/hbs_link/src/why.rs:118-121`: `reason()`이 `Language::Korean`으로 고정돼 있다.
   - `crates/hbs_link/src/conformance.rs:110-115`: `level_text`가 한국어 고정이다. `crates/hbs_link/src/conformance/runner/calls.rs:186,227,315,376`의 노트는 한국어 머리에 영어 본문이다.
   - `crates/hbs_files/src/executable_pack/install.rs:30, 36`과 `executable_pack/install/windows.rs`의 설치 오류.
   실패 방식: `--lang` 없이 `hbs pack enable|test|list`, `hbs safe`, `hbs probe`, `hbs run --image/--require`를 돌려 거부나 실패가 나면 한국어 글이나 두 언어가 섞인 글이 나온다. 기대는 고른 언어 하나다.
   근거: ACC-7.5("`hbs.exe --lang`도 같다"), 설명서 "명령줄의 언어", `hbs_cli.md` "사람용 출력 언어". 이름 붙은 한계는 "엔진이 쓴 산문"뿐인데, 위의 글은 호스트와 링크가 쓴다. `conformance.md` 17행과 `hbs_cli.md` 22.6절이 능력 낱말을 한국어 고정 문구로 정해 7단계 언어 계약과 부딪친다.
   확인: 코드를 읽음

FR-FNB-16 [경미] [UX] 사람이 읽는 출력에 Rust Debug 서식이 그대로 나온다
   위치:
   - `crates/hbs_cli/src/packs/mod.rs:72-89`: TOML 오류와 매니페스트 진단을 `format!("{error:?}")`로 찍는다.
   - `packs/mod.rs:111-137`: `report`의 `{error:?}`, `{other:?}`
   - `crates/hbs_cli/src/packs/trust.rs:152`: 코드 실행을 허용하기 전에 사람이 읽는 「Execution declaration: {run:?}」
   - `crates/hbs_cli/src/packs/trust.rs:344`: 「hbs: registry problem: {problem:?}」
   - `crates/hbs_cli/src/packs/testing.rs:121, 330-354`
   - `crates/hbs_cli/src/stage_three.rs:228-241`(probe, safe)
   - `crates/hbs_cli/src/engine_control.rs:204`: 실행 시작이 안 될 때 「엔진 세부 원문 · Store(Create { … })」
   - `crates/hbs_link/src/host.rs:58, 194`
   - `crates/hbs_cli/src/machine.rs:218-229`
   실패 방식: `pack.toml`에 TOML 문법 오류가 있으면 `Syntax { range: Some(ByteRange {…}), detail: … }`처럼 나오고 줄:칸과 발췌가 없다. 같은 오류가 `check`와 `run`에서는 8.2절 꼴(줄:칸과 발췌 줄)이다. 어댑터 실행 파일이 없으면 `Detail { kind: "launch", text: Some("…") }`가 나온다.
   근거: `crates/hbs_cli/src/lib.rs` 머리 주석(오류 값을 사람에게 찍지 않는다), `hbs_cli.md` 8.2절 TOML 행과 22.6절, 설계 4장(허용 대화의 내용).
   확인: 코드를 읽음

FR-FNB-17 [경미] [결함] driver_gdb: 장비가 답한 거부를 "장비에 닿기 전 거부"로 보고하고, 쓰기 전 취소를 결과 불명으로 보고한다
   위치: `crates/hbs_driver_gdb/src/backend.rs:24-38`(`Error::Rejected`와 `Error::State`는 `ErrorKind::Rejected`, 그 밖은 `OutcomeUnknown`), `crates/hbs_driver_gdb/src/session.rs:122`(쓰기 전 `Cancelled`), `session.rs:146`(쓴 뒤 NAK), `session.rs:230-231`(스텁의 `E NN`)
   실패 방식:
   - 멈춘 타깃에 `write32`를 보내 스텁이 `E01`로 답하면, 기록은 접촉 전 거부(오류 `rejected`)가 된다. 기대는 장비가 거절로 답했다는 기록이다.
   - 쓰기 전에 취소되면 `outcome_unknown`이 된다. 기대는 `not_sent`다.
   근거: `hbs_wire.md` 158행("오류 `rejected`는 장비에 닿기 전에 거절했다는 것"), `hbs_adapter.md` 5절, AGENTS 2절의 5.
   확인: 코드를 읽음

FR-FNB-18 [경미] [결함] driver_gdb: `E`로 시작하는 값 답을 모두 오류로 읽는다
   위치: `crates/hbs_driver_gdb/src/session.rs:230`(`body.starts_with(b"E")`). 값 해석은 대문자 16진을 받는다(`session.rs:574-581`).
   실패 방식: `m`이나 `p`의 답이 대문자 16진이고 첫 바이트가 0xE_이면(예: `E5A0B1C2`) 값이 아니라 `Rejected`가 된다. RSP의 오류 답은 `E NN` 세 글자 꼴이다.
   근거: RSP의 `m`/`p` 답과 `E NN` 형식(`hbs_driver_gdb.md`가 링크한 규격).
   확인: 코드를 읽음. 대문자로 답하는 실제 스텁이 있는지는 확인하지 못함

FR-FNB-19 [경미] [결함] AI 대화: 파일 이름이 같은 문서 둘을 한 턴에 붙일 수 없다
   위치: `crates/hbstudio/src/assembly_assist.rs:714-728`(사본 이름은 `file_name()`뿐), `crates/hbs_agent/src/filesystem.rs:339-351`(대소문자를 접은 이름이 겹치면 `DuplicateName`), `crates/hbs_agent/src/filesystem/resync.rs:34`
   실패 방식: 두 팩의 `pack.toml`이나 서로 다른 폴더의 `smoke.hbt`를 붙이고 보내면, 턴 준비가 「첨부가 중복됨」으로 실패하고 요청이 가지 않는다. 사본 폴더가 평평해서 폴더 구조와 상대 import도 에이전트에게 보이지 않는다.
   근거: 설명서 「문서 붙이기」(후보에 `pack.toml`과 `.type.toml`이 있다), `hbs_agent.md` 턴 절.
   확인: 코드를 읽음

FR-FNB-20 [경미] [결함] 적합성 연결이 `device.cancel`을 제품 링크와 다른 칸으로 보낸다
   위치: `crates/hbs_link/src/conformance/connection.rs:115`(`DeviceCancel => Lane::Urgent`). 제품은 `crates/hbs_link/src/session.rs:304-311`과 `crates/hbs_wire/src/device.rs:160`에 따라 Flow 칸으로 보낸다.
   실패 방식: `hbs pack test`에서는 cancel이 쌓인 kick과 credit을 앞질러 쓰인다. 제품 링크는 그렇게 보내지 않는다. 그래서 적합성 판정이 제품의 쓰기 차례를 시험하지 않는다.
   근거: `hbs_link.md` 3절(cancel과 credit은 Flow).
   확인: 코드를 읽음

FR-FNB-21 [경미] [UX] `hbs pack enable`에서 id를 틀리게 치거나 입력이 끝나면 아무 글 없이 종료 1로 끝난다
   위치: `crates/hbs_cli/src/packs/trust.rs:213-226`(`PackEnableCode::IdMismatch`). `main.rs`는 `Ok` 코드에 글을 쓰지 않는다.
   실패 방식: 허용이 기록되지 않았다는 것을 글로 알 수 없다. 끝에 줄바꿈이 없는 파이프 입력(`echo|set /p`)도 같다.
   근거: `hbs_cli.md` 22.4절과 22.6절(다른 id나 EOF는 허용을 기록하지 않는다). 글은 요구하지 않는다(UX).
   확인: 코드를 읽음

FR-FNB-22 [경미] [UX] `run`의 사용법 줄과 `--arm` 오류가 실제 명령줄과 맞지 않는다
   위치: `crates/hbs_cli/src/main.rs:24`, `main.rs:118-121`(사용법은 `--simulated` 꼴뿐이다), `crates/hbs_cli/src/command.rs:384-386`
   실패 방식: `--bench`, `--arm`, `--image`, `--require`의 오류 뒤에 그 선택이 없는 사용법 줄이 나온다. `--simulated --arm p`는 `missing argument: --bench`라고 답하는데, 그 말대로 `--bench`를 더하면 충돌 오류로 간다.
   근거: 설계 7장 "명령줄"의 전체 꼴. `hbs_cli.md` 3.1절이 2단계의 글을 고정해 둔 채다.
   확인: 코드를 읽음

FR-FNB-23 [경미] [UX] `hbs export`의 실패 원인 글이 설명서의 꼴과 다르다
   위치: `crates/hbs_cli/src/export.rs:33-36`(`canonicalize`한 경로로 원인을 만든다), `crates/hbs_cli/src/main.rs:192`, `crates/hbs_cli/src/text.rs:571-583`
   실패 방식: 원인에 `\\?\` 경로와 두 번째 `hbs: ` 머리가 붙는다. 예: `hbs export · <폴더> · hbs: \\?\<드라이브>\…\run.jsonl: …`.
   근거: 설명서 "실행 기록 내보내기"의 표(`hbs export · {폴더} · {원인}`)와 {원인}의 예.
   확인: 코드를 읽음

FR-FNB-24 [경미] [부족] `--require verified`를 만족하는 길이 없고, 거부 글은 낡은 단계 이름을 말한다
   위치: `crates/hbs_cli/src/run.rs:439-445`
   실패 방식: 대상과 상관없이 늘 사전 점검 거부(종료 2)이고, 글은 「3단계에는 실장비 검증 증거가 없음」이다. 설계 7장과 UC-7.3의 "검증된 실행만 0"을 이룰 수 없다.
   근거: 설계 7장 "명령줄", 16장 UC-7.3. `hbs_cli.md` 22.6절, 22.9절과 `hbs_record.md`는 "어떤 수준도 만족하지 않음"으로 정해 설계와 어긋난다.
   확인: 코드를 읽음

FR-FNB-25 [경미] [UX] 기록 폴더에 이름 꼴이 아닌 폴더가 하나라도 있으면 실행 이력 전체가 "쓸 수 없음"이 된다
   위치: `crates/hbs_run_store/src/stage_three.rs:144-176`(`list_runs`는 `<utc>-<id>` 꼴이 아닌 디렉터리가 하나라도 있으면 `InvalidName`으로 실패한다), `crates/hbs_runs/src/load.rs:320-324`
   실패 방식: 사용자가 `.hbstudio\runs`에 백업 폴더(예: `old`)를 두거나 대문자 id 폴더가 생기면, 결과 패널의 이력 전체가 「쓸 수 없음(… · 실행 기록 이름 오류 · old)」이 된다. 멀쩡한 기록도 보이지 않는다.
   근거: 문서 없음(제안). `hbs_run_store.md` 257행이 이 동작을 정하고, 시험(`crates/hbs_run_store/tests/stage_three/mod.rs:258-263`)이 지킨다.
   확인: 코드를 읽음

FR-FNB-26 [경미] [부족] 프로젝트를 만들 때 `.hbstudio\runs\`를 git에서 빼는 줄을 넣지 않는다
   위치: `crates/hbs_workspace/src/example.rs:15-57`(만드는 파일은 넷뿐이다). `crates` 전체에 `.gitignore`를 쓰는 코드가 없다.
   실패 방식: 예제 프로젝트를 git에 넣으면 실행 기록과 입력 사본(`.hbstudio\runs\inputs`)까지 커밋 대상이 된다.
   근거: 설계 7장 "기록"("프로젝트를 만들 때 `.hbstudio\runs\`를 git에서 빼는 줄을 넣는다"). `hbs_files.md` 1048행과 `hbs_run_store.md` 158행은 "4단계"로 미뤘는데, 4단계가 지났다.
   확인: 코드를 읽음

FR-FNB-27 [경미] [부족] 앱의 실행 시작 요청에 이미지 바꿔치기가 없다
   위치: `crates/hbs_cli/src/engine_control.rs:170-171`(`images: Vec::new()`, `require: None`), `crates/hbs_wire/src/control/shapes.rs:37-48`(Start에 그 필드가 없다)
   실패 방식: 이 PC에서만 다른 이미지 파일로 돌리는 일은 명령줄의 `--image`로만 된다.
   근거: 설계 7장 "가드와 한계"("실행 입력으로 준다(`--image`, 실행 설정 화면)").
   확인: 코드를 읽음

FR-FNB-28 [경미] [부족] 무인 실행 허가는 쌓이기만 하고 지우는 길이 없다
   위치: `crates/hbs_machine_store/src/write.rs:313-335`(`issue_permit`과 `read_permit`만 있다), `crates/hbs_machine_store/src/storage.rs:61-82`(파일 한도는 입력 한도 2 MiB)
   실패 방식: 만료된 허가도 파일에 남는다. 파일이 한도에 닿으면 이 PC의 허가 발급이 Format 오류로 거부된다.
   근거: 설계 7장 "무인 실행"(허가에 만료가 있다). 지우는 길은 문서에 없다(제안에 가깝다).
   확인: 코드를 읽음. 한도에 닿는 시점은 확인하지 못함

FR-FNB-29 [경미] [제안] ACP 권한 요청에 위치가 없으면 편집, 삭제, 이동 도구도 허용할 수 있게 뜬다
   위치: `crates/hbs_agent/src/acp/policy.rs:84-94`(`locations.is_some_and(..)`라서 `None`이면 거부하지 않는다)
   실패 방식: 위치를 알리지 않은 `edit`나 `delete` 호출에 「한 번 허용」이 켜진다. 사본 폴더 밖인지 판정할 근거가 없는데도 그렇다. 같은 모듈의 주석은 "위치를 잃은 호출을 허용하지 않는다"는 뜻이다.
   근거: `hbs_agent.md` 턴과 권한 절(사본 폴더 밖 위치는 자동 거절). 위치가 없는 경우는 문서에 없다(제안).
   확인: 코드를 읽음

FR-FNB-30 [경미] [제안] `dec` 응답이 SCPI NR3 지수 표기와 앞자리 0을 받지 않는다
   위치: `crates/hbs_driver_std/src/format.rs:405-414`(`hbs_schema` `Decimal::parse`, `crates/hbs_schema/src/decimal.rs:212-246`)
   실패 방식: 템플릿 `templates/scpi_supply/supply.driver.toml`의 `:MEAS:VOLT?`에 계측기가 `+1.23450000E+00`이나 `05.000`으로 답하면, 매 읽기가 `outcome_unknown`(원문 보존)이 된다. 정직하게 실패하지만 측정을 쓸 수 없다.
   근거: 문서 없음(제안). 템플릿이 근거로 든 SCPI-99의 응답 형식.
   확인: 코드를 읽음. 실장비는 소유자 확인 필요

FR-FNB-31 [경미] [제안] 명령줄 사용성
   위치: `crates/hbs_cli/src/command.rs`, `crates/hbs_cli/src/main.rs`
   실패 방식:
   - 명령줄에 CSV 테스트 변환·가져오기·내보내기가 없다. 앱에만 있다.
   - `hbs fmt *.hbt`의 와일드카드는 cmd도 PowerShell 5.1도 펼치지 않는다. 글 그대로의 경로로 읽기 오류가 난다. 폴더를 받는 길도 없다.
   - `--help`와 `--version`이 없다.
   - `export`는 stdout으로만 쓴다. 설명서가 PowerShell 5.1의 UTF-16 재인코딩을 경고하는데, 출력 파일 선택지가 있으면 피할 수 있다.
   근거: 문서 없음(제안). 설명서 "실행 기록 내보내기"의 PowerShell 경고.
   확인: 코드를 읽음

## 잘 되어 있는 것

- **파일 저장**(`crates/hbs_files/src/save.rs`, `rename.rs`):
  - 비교하고, 배타적으로 임시 파일을 만들고, 내려 쓰고, 바꾼다. 새 파일은 같은 핸들로 덮지 않고 게시한다.
  - 임시 파일을 정리하지 못한 것은 둘째 원인으로 남는다.
  - 문서의 다시 읽기는 되돌리기로 되찾을 수 있는 한 걸음이다.
  - 설정 파일이 깨졌으면 그 위에 쓰지 않는다. 디스크가 바뀌면 다음 읽기 전까지 쓰지 않는다.
- **기록 저장소:**
  - 실행 폴더를 배타적으로 만든다. 줄마다 한 번에 쓰고 `sync_data`한다. 실패한 쓰기 뒤에는 더 잇지 않는다.
  - 입력은 내용 주소로 하드 링크해 공개하고 읽을 때 해시를 다시 본다.
  - 기록 삭제는 핸들로 고정하고 신원을 대조한 뒤 격리 폴더로 옮겨 지운다.
  - 첨부 이름이 Windows 장치 이름(`nul`, `com1` 등)이면 거부한다.
- **PC 저장소:**
  - 파일마다 짧은 쓰기 차례(옆에 둔 잠금 파일)를 둔다.
  - 생존을 모르면 잠금을 빼앗지 않는다. PID와 생성 시각으로 생존을 본다.
  - 통전 의도는 보내기 전에 적는다.
- **`fmt`:** 바뀌지 않으면 쓰지 않는다. BOM과 CRLF를 지키고, 읽은 바이트와 대조한 뒤 원자적으로 쓴다.
- **`export`:** 바이트가 화면 언어와 상관없다. 입력 사본의 해시를 확인한다. 판정 없음은 `skipped`, `no_verdict_line`, `checks=0`이다.
- **프로세스와 프로토콜:**
  - 줄 길이 상한까지만 할당하고, 겹친 키를 거부한다.
  - 모르는 철자는 `Unrecognized`로, 모르는 멤버는 `unknown_fields`로 남긴다.
  - `SafeOnEof`는 정지 상태로 띄운 뒤 Job에 넣는다. 우선순위 칸이 서로의 자리를 쓰지 않는다.
  - stderr는 상한까지 끝까지 비운다.
- **드라이버:**
  - 재전송이 없고, 응답 짝을 잃으면 tainted로 막는다.
  - 십진 값을 깎지 않고 거부한다. 안전 쓰기는 `SafeWrite`로 보낸 사실을 지킨다.
  - gdb는 대응이 어긋난 뒤 대역 밖 0x03만 보낸다.
- **에이전트:** 재분석점과 junction을 막는다. `.cmd`와 `.bat`를 거부한다. `knowledge_mcp`에는 프로세스, 네트워크, 쓰기가 없다.
- **엔진 호스트:** 제어 상실은 메일함에서 따로 칸을 쓴다. 시작 검사를 다 끝낸 뒤에야 실행 폴더를 만든다. 기록 실패는 RecordFailed로 가고, 그 뒤 새 통전을 보내지 않는다.

## 확인하지 못한 것

**프로세스와 연결**
- **핸들 상속.** 엔진이 어댑터와 시뮬레이터를 띄울 때 상속을 막는 코드(`PROC_THREAD_ATTRIBUTE_HANDLE_LIST` 등)를 트리에서 찾지 못했다. 엔진의 stdio 핸들이 자식에게 넘어가면, 엔진이 죽은 뒤에도 앱이 어댑터가 끝날 때까지 EOF를 못 볼 수 있다. 실행해 봐야 안다.
- **응답 크기.** 제어 응답이 줄 상한을 넘으면 쓰기 오류가 되고, 엔진은 그것을 제어 상실로 친다(`crates/hbs_cli/src/engine_control.rs:1050-1065`). 팩 검사 답은 미리 크기를 잰다(`management.rs:378-388`). Discovery와 Observation 답에도 같은 검사가 있는지는 보지 않았다.
- **긴급 칸.** 앱의 엔진 연결은 긴급 칸 하나를 `stop`, `make_safe`, `close_bench`가 함께 쓴다(`crates/hbs_engine_client/src/requests.rs:262`). 안전화 응답을 기다리는 동안 누른 Stop이 `PendingLimit`으로 거부되는지는 화면에서 보지 않았다.
- **심장박동과 큐.**
  - 시스템 경로 창 같은 모달이 앱 전경 실행기를 3초 넘게 막으면 심장박동이 끊길 수 있다. 소유자 확인 필요.
  - 앱의 받는 큐 16칸(`crates/hbs_engine_client/src/lib.rs:84-90`), 진단 큐 16회(`crates/hbs_cli/src/engine_output.rs`), 신호 큐 16개(`crates/hbs_cli/src/run_bridge.rs:113-117`)가 실제로 넘치는지는 관찰하지 못했다.
- **고아 어댑터 끝내기.** 이미 끝나 가는 고아에 대한 `TerminateProcess`의 ACCESS_DENIED를 `end_recorded`는 오류로 낸다(`crates/hbs_rpc/src/windows/identity.rs:117-118`). 같은 크레이트의 `end_process`(`windows.rs:342-349`)는 이 경우를 허용한다. 경합이 실제로 생기는지는 모른다.
- **teardown의 두 번째 답.** 연결 응답을 보낸 뒤 teardown이 실패하면 같은 id로 다시 답할 수 있다(`crates/hbs_cli/src/bench/interactive.rs:79-87`).
- **작업자 패닉.** 실행 중에 벤치 작업자가 패닉하면 실행이 꼬리 없이 끝날 수 있다(`engine_control.rs:976-983`).
- **드라이버.**
  - driver_std는 10 ms, gdb는 20 ms의 짧은 수신 기한을 되풀이하는데, 이것으로 TCP 바이트를 잃는지 모른다.
  - 드라이버가 호출을 등록하기 전에 온 취소가 버려질 때, EOF 안전화가 늦어지는지 모른다.

**파일**
- **Intel HEX.** 한 데이터 레코드가 64 KiB 경계를 넘을 때 규격의 감아 돌기를 하지 않고 이어 센다(`crates/hbs_files/src/image.rs`의 `intel_hex`). 그런 레코드를 만드는 도구가 실제로 있는지 몰라서 지적하지 않았다.
- **예제 만들기 실패.** 중간에 실패하면 반쯤 만든 `hbstudio-example` 폴더가 남는다. 다시 시도하면 "이미 있음"이 된다(`crates/hbs_workspace/src/example.rs:25-52`). 화면 글은 보지 않았다.

**실물 확인 필요**
- 실장비, COM과 HID, TRACE32 DLL, 실제 콘솔·절전·로그오프 사건. 화면에 보이는 실제 글자. 모두 소유자 확인 필요.
- `%LOCALAPPDATA%\hbstudio`에 쓰는 명령(`pack enable`, 허가 발급, 앱 설정과 UI 상태 쓰기)은 돌리지 않았다.

REVIEW FR-FNB 39564011 findings=31
