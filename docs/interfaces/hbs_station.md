# 계약 36 — 엔진 세션

## 생성과 관찰

`Station::new(Option<EnginePlace>, cx)`는 창을 열지 않는 gpui 엔티티를 만든다. `EnginePlace::new`는 절대 경로만 받는다. 조립이 선택한 실행 파일의 자리를 그대로 보유한다. 초기 스냅샷은 `Idle`, 세대 0이다. 자리가 없으면 `EngineUnavailable::NoPlace`다. 자리를 받았다는 사실은 파일의 존재, 성공한 띄우기나 악수를 보장하지 않는다. 파일이 없거나 띄우지 못하면 그 자리와 원인을 표시한다. `snapshot()`은 같은 발행본의 `Arc<StationSnapshot>`을 돌려준다.

`start_session`은 시뮬레이션 실행 하나를 위한 요청이다. 한가한 엔진을 미리 띄우지 않는다. 요청을 받아들이면 새 세대의 `Starting`을 발행하고 33d의 `launch`로 그 파일에 argv 하나 `engine`을 보낸다. 프로세스 소유 정책은 Cooperative다. 악수에 성공해야 `Ready`와 `SessionReady {generation, control}`을 발행한다. 세션이 도는 동안 겹치는 시작은 거부한다. 경로 찾기, 자동 재시작, 모의 접속으로의 대체를 하지 않는다.

뒤에 바뀜: 4단계부터 `start_session`은 실행 패널 밖에서도 부른다(main `a216431`). 엔진 세션이 `Idle`이거나 끝났을 때 그 일의 세션을 연다. 기준 트리에서 부르는 곳은 실행 패널의 시작(`hbs_view_run`의 `src/launch.rs`), 벤치 설정 마법사의 탐색(`hbs_view_bench`의 `src/setup.rs`), 팩 관리자의 [폴더 검사] 단추(`hbs_view_packs`의 `src/manager.rs`), 조립의 벤치 연결과 사전 점검, 탐색, 연결 없는 "안전 상태로"(`hbstudio`의 `src/assembly_bench.rs`의 `begin_inspect`, `discover`, `pump_recovery`)다. 한가한 엔진을 미리 띄우지 않는 것, 겹치는 시작의 거부, 띄우는 길은 그대로다.

## 전달과 시간

33d의 단일 수신자 `ControlEvents`는 Station이 소유한다. 배경 실행기가 `next_event`를 기다리고, 전경이 같은 세대의 `StationEvent::Control {generation,event}`을 발행한다. 전경에서 공유하는 송신 손잡이는 `Rc<RefCell<EngineControl>>`이다. 송신 호출로 future를 꺼낸 직후 빌림을 끝낸다. 사건을 Runs에 전달하는 것은 실행 패널의 시작 모델(`hbs_view_run`의 `src/launch.rs`, 크레이트 안의 `Launch`)이다. 그 실행이 쓰는 엔진 세대의 사건만 전달한다: 실행은 `Runs::start_with`로 시작하고(세션을 새로 열었으면 `SessionReady`가 온 뒤, 벤치 실행처럼 이미 `Ready`인 세션이면 곧바로), `StationEvent::Control`은 `Runs::receive`에 준다. 조립(`hbstudio`)은 전달하지 않는다. 진단 바이트와 잃은 진단 수는 클라이언트의 별도 사건으로 남는다. `Changed`는 새 불변 스냅샷을 싣는다.

심장박동은 `Ready`인 세대의 전경 타이머에만 붙는다. 주기는 33d의 `HEARTBEAT_INTERVAL_MS`이고 대기, 끝내기, 해제에는 타이머가 없다. 전경이 막히면 함께 멎는다. 진행을 확인하기 위한 주기적 조회를 하지 않는다. OS 대기가 없는 모델 시험은 같은 전경 송신 경로에서 세션을 열기 전, 네 주기의 직전과 경계, 해제 후의 횟수를 확인한다. 실제 프로세스 재생에서는 OS를 기다리는 동안에도 박동이 올 수 있으므로 33c 대본의 aside에 받은 박동을 따로 기록하고 요청 교환과 실제 종료를 확인한다.

## 끝내기와 실제 종료

정상 `end_session`은 `Ending`을 발행하고 33d의 shutdown 답 뒤에 제어 표준입력을 닫는다. 창이나 앱이 떠나면 `abandon_session(cx)`가 해당 세대의 심장박동을 해제하고 shutdown을 보내지 않고 제어 입력을 닫는다. 열기가 아직 진행 중이면 그 열기가 돌아오는 즉시 악수 없이 닫는다. 이미 보내 둔 악수가 늦게 돌아와도 Ready나 새 송신 손잡이를 발행하지 않는다. 같은 세대에서 여러 번 호출해도 닫기 한 번이고, Station을 유지하면 OS의 실제 종료를 계속 관찰한다. 종료 요청을 보냈거나 제어 통로가 끊어져도 프로세스가 끝났다고 할 수 없다. 33d의 `control_end`가 통로 끝을 관찰하면 그 원인을 `ControlEnded(EngineEnd)`에 보존한다. `EngineControl::process_exit`가 OS의 수치 종료 상태를 관찰해야 `Ended(Exited {code})`가 된다. OS가 수치를 주지 않았으면 `ExitedWithoutCode`다. EOF만 본 동안에는 통로 끝과 종료 미확인을 보인다. 먼저 관찰한 종료를 늦은 통로 사건이나 이전 세대의 사건으로 되돌리지 않는다. 강제 종료 권한은 없다. 판정 53과 33d가 근거다. 뒤에 바뀜(꾸러미 FU3-ENG, main `5c76336`, 주도 세션 판정 J73·J75·J76): `Exited {code}`의 코드는 엔진이 정하고 Station은 그것을 해석하지 않고 「종료 코드 {code}」(`SessionEnd::message_in`)로 보인다. 정상 `end_session`(shutdown 답 뒤의 입력 닫기)과 쥔 것이 없을 때의 `abandon_session`은 0이다. 실행이나 열린 벤치 연결이 있는 동안 제어 입력이 끝났거나 심장박동이 끊긴 세션은 2이고, 그 제어 상실이 끊은 실행의 끝 상태가 확인되지 않았으면 4다([hbs_cli.md](hbs_cli.md#225-엔진-제어와-콘솔) 22.5절). 앞에는 제어 입력의 끝과 심장박동 만료가 실행을 끊어도 0이었다.

## 시험 경계

세션은 한 세대에 하나의 제어 수신자와 한 개의 전경 심장박동 작업을 갖는다. 악수 실패, 심장박동 또는 끝내기의 오류는 제어 오류 사건에 담긴다. 끝을 기다리거나 엔티티를 버릴 때 통로를 닫고, OS 종료의 관찰은 통로를 강제로 끝내지 않는다. 창 없는 실제 재생 세션은 S3-G3의 시험이 다룬다.

`tests/support`는 N 소유의 악수·시작·정지·거절 대화록, 시작 결과 불명·진행 뒤 제어 잃음·심장박동 대본을 읽는다. V-1은 한도 있는 감독기 안에서 재생 상대의 실제 악수·끝내기·프로세스 종료를 gpui 시험 실행기에서 기다린다. 시험 실행기의 now는 시간을 따로 전진시키지 않아도 실제 프로세스 응답을 기다리는 동안 나아갔다. 프로토콜 재생은 경과 시간으로 도착 순서를 정하지 않고 사건과 수신 일지로 확인한다. V-2는 시험 실행 파일의 부모인 빌드 폴더에서 세 실행 파일을 찾고 팩을 포함한 스크래치 설치 배치를 확인한다. 시험은 윈도우를 띄우거나 실제 장비를 열지 않는다.

뒤에 바뀜(꾸러미 LOAD-3): 심장박동 작업의 간격을 주입할 수 있다. 작업은 하나다(`heartbeat_every`): 간격이 끝날 때마다 그 세대가 `Ready`이면 전경에서 한 번 보내고, 첫 실패에서 멈춘다. 제품의 간격은 전경 실행기의 타이머(`HEARTBEAT_INTERVAL_MS`)다. fixtures의 `time_heartbeat(station, interval, cx) -> bool`은 지금 `Ready`인 세대의 심장박동 작업을 `interval`로 재는 같은 작업으로 바꾼다. 보내는 길(전경, `EngineControl::heartbeat`)은 그대로다. `Ready`인 세션이 없으면 아무것도 바꾸지 않고 `false`다. 까닭: gpui 시험 실행기의 시계는 시험 스레드가 park한 동안과 `advance_clock`으로만 나아가고, 배경 작업도 그 스레드에서 돈다. 시험 스레드가 일하는 동안 시계가 멈춰 심장박동이 가지 않았고, 실제 엔진의 3 s 임대(실시간)가 부하에서 끝났다(`heartbeat_expired`). 실제 엔진을 쓰는 `hbstudio`의 창 없는 시험이 실시간 간격을 준다(`hbstudio.md`의 「꾸러미 LOAD-3」). 시험: `src/session.rs`의 `virtual_intervals_send_once_only_while_ready`(제품의 간격, 앞과 같음)와 `tests/session`의 `a_given_interval_times_the_ready_sessions_heartbeat`.

설계 7장·11장, 16장 UC-3.1과 UC-3.2, G 계획 4.6의 1·2·6, 33d, EXE-8·EXE-9·SIM-6에 따른다.

수신 통로의 EOF만 먼저 도착한 경우와 수치 종료가 먼저 도착한 경우를 각각 창 없는 모델 시험에서 관찰한다. 33d의 실제 파이프·프로세스 시험과 함께, EOF만 도착한 동안 종료 미확인이 유지되고 뒤늦은 통로 사건이 확인한 종료 코드를 고치지 않음을 확인한다.

## 계약 37 벤치 세션

`Station::request_bench`는 현재 엔진 세대가 준비됐을 때만 새 요청을 접수한다. `BenchSnapshot`은 후보 목록, 마지막 호스트 관찰, 실제 연결 세대, 진행 중인 요청, 실패 원인과 마지막 관찰의 신선도를 독립적으로 보존한다. 후보 조회 결과는 장비를 열었다는 증거가 아니다. 미응답과 빈 목록은 다른 값이다. 모델은 장비 열기나 무장 승인을 대신 수행하지 않는다.

정상 요청은 동시에 하나다. 안전 요청은 앞선 일반 요청을 추월할 수 있다. 두 요청의 답이 거꾸로 와도 세대와 요청 번호가 모두 현재인 답만 게시한다. 수락된 안전·무장 요청이 응답을 잃으면 마지막 관찰에 낡음을 붙이고 원인을 보존한다. 자동 재전송은 없다. 장벽 상대는 호출과 요청 내용을 먼저 내고 시험이 답할 때만 future를 깨운다. 답을 버리면 응답 유실이다. `attach_bench`와 `BenchBarrier`는 fixtures 기능으로만 제공한다.

화면은 응답의 장비 신원, 보호값의 요청과 되읽기, 채널별 결과를 개별 행으로 읽는다. 안전 지령과 읽어서 확인된 안전은 다른 상태다. 이 계약에서 관찰의 이름과 증거를 무장 권한으로 사용할 수 없다. 실제 수락·거절은 엔진의 기존 안전 관문을 지난다.

### FX-WIZ · 탐색의 질의 (판정 96)

`BenchSnapshot::discovery: Option<DiscoveryQuery>`는 이 엔진 세대에서 마지막으로 보낸 탐색 요청의 질의(드라이버와 전송)다. `candidates`와 `discovery_issues`는 그 질의의 답이다. 새 탐색 요청은 질의를 바꾸고 앞 질의의 답을 지운다(`candidates`는 `None`, 문제는 빈 목록): 답이 오기 전과 거부된 탐색(`error`에 결함)은 `None`이고, 주소가 없는 답은 빈 목록이라 다른 값이다. 벤치 패널, 벤치 쪽, 설정 마법사가 이 질의로 답이 어느 드라이버와 전송의 것인지 보인다. 요청과 답의 길(`request_bench(BenchRequest::Discover)`, 한 번에 하나, 세대와 순번 검사)은 그대로다. 시험: `tests/bench`의 `a_discovery_answer_belongs_to_its_query_and_a_new_query_drops_the_old_answer`.

### FX-SAFE · 연결 없이 안전 상태로 (판정 96 물결 3, FR-GAP-12)

- **기록부의 읽기(수정 회차 1의 F2).** 앱이 이 PC의 통전 기록부를 읽을 때마다, 누가 읽었든(조립의 시작·프로젝트·답 뒤 읽기, 벤치 패널의 처음과 [통전 기록부 다시 읽기]) 그 읽기를 Station에 준다. 주는 길은 아래 「읽기의 차례」 그대로다: 배경에서 읽는 읽기는 시작할 때 번호를 받고 그 번호로 준다(`begin_ledger_read`, `note_ledger_read`). `Station::note_ledger(LedgerReading, cx)`로 주는 것은 기다릴 것 없이 곧바로 끝나는 읽기(저장소 위치 자체가 오류)뿐이다(꾸러미 AIC-C가 BB-FG 별도 검토 F1대로 이 문장을 아래 규칙에 맞췄다). `LedgerReading`은 `Read(Arc<[LedgerChannel]>)`(통전 의도가 있는 채널, 기록부 차례) 또는 `Failed(Arc<LocalizedText>)`(저장소의 두 언어 글)다. 마지막 읽기를 `BenchSnapshot::ledger: Option<LedgerReading>`에 둔다(읽기 전에는 `None`). 같은 읽기는 사건을 내지 않는다. 패널의 `통전 가능성 남음` 행, 연결 없는 "안전 상태로"의 가용성, 그것이 묻는 채널이 모두 이 한 값에서 온다: `ledger_channels()`는 그 채널(읽기 전과 실패한 읽기는 없음)이다. 채널의 상태가 아니고, 엔진의 답으로 세지 않는다.
  - **읽기의 차례(꾸러미 BB-FG, BB-X-4).** 읽기는 시작할 때 Station에서 번호를 받는다: `begin_ledger_read(cx) -> Option<LedgerTicket>`(이 Station에서 늘어난다). 읽은 것은 그 번호와 함께 준다: `note_ledger_read(LedgerTicket, LedgerReading, cx) -> bool`. Station은 그 읽기보다 늦게 시작한 읽기를 이미 받았으면 받지 않고 `false`를 돌려준다(사건 없음). 그래서 `ledger`는 받은 읽기 가운데 가장 늦게 시작한 읽기이고, 읽기가 끝나는 차례와 실패(`Failed`도 같은 읽기다)에 상관없다. 늦게 끝난 옛 읽기(빈 기록부)가 더 최근 읽기(남은 채널)를 덮어 연결 없는 "안전 상태로"와 그 채널을 지우지 않는다. 기다릴 것 없이 곧바로 끝나는 읽기(저장소 위치 자체가 오류)는 `note_ledger`이고, 그때까지 시작한 모든 읽기보다 늦은 읽기다: 그 뒤에 끝나는 앞의 읽기는 받지 않는다. 번호를 모두 쓰면 읽기는 시작하지 않고(`None`), `ledger`는 `Failed(ledger read numbers exhausted / 통전 기록부 읽기 번호를 모두 사용함)`이다. 기록부의 뜻(무엇이 남은 채널인가)은 그대로다. 시험: `tests/bench/ledger_order.rs`의 `the_read_that_began_last_stays_whichever_order_the_reads_end_in`(빈 기록부·실패·채널의 짝과 두 끝 차례), `a_read_that_ends_at_once_is_later_than_every_read_begun_before_it`.
- **요청.** `BenchRequest::Recover(RecoveryRequest { bench, asked })`: 저장된 벤치 파일의 경로와, 앱이 묻는 기록부 채널(`LedgerChannel`, 기록된 이름 다섯)이다. 엔진 세션이 `Ready`여야 하고 연결은 필요 없다. 걸린 벤치 요청이 있으면 `BenchPending`이다(다른 요청의 답을 버리지 않는다). 보내면 `pending = Recover`이고 `BenchSnapshot::recovery`가 새 번호(`LedgerRecovery::number`, 이 Station에서 늘어난다)의 `RecoveryAnswer::Pending`이다. 한 번만 보낸다.
- **답.** `Answered(엔진의 답)`, 엔진의 오류 답은 `Refused`(채널에 손대지 않았다), 이 세션이 실을 수 없으면 `NotSent`, 그 밖의 끝(통로·프로토콜·엔진의 끝)은 `Lost`다: 엔진이 한 일을 모른다. 엔진 세션이 답 전에 끝나면 그 끝으로 `Lost`가 되고, 늦게 온 답이 있으면 그 답이 낫게 말한다. 답은 번호로만 맞춘다. 새 엔진 세대도 `recovery`와 `ledger`를 지닌다(PC의 기록부 일이다). 연결, 관찰, 낡음은 바뀌지 않는다.
- **답과 물은 채널(수정 회차 1의 F1).** `LedgerRecovery::unanswered()`는 엔진이 답했을 때 물은 채널 가운데 답이 이름 다섯으로 부르지 않은 것이다(답하지 않았으면 없다). `LedgerRecovery::confirmed()`는 답의 `all_confirmed`가 참이고 물은 채널을 답이 모두 불렀을 때만 참이다: 아무것도 맞지 않은 답은 안전 상태로 보낸 벤치가 아니다. `LedgerChannel::is(&RecoveredChannel)`가 이름 다섯을 맞춘다.
- **안전 상태로의 가용성.** `safety_request_unavailable_in`은 연결된 벤치의 `bench.safe`가 갈 수 있거나 `recovery_available()`이면 `None`이다. `recovery_unavailable(bench: Option<&str>) -> Option<LocalizedText>`는 연결 없는 "안전 상태로"가 그 벤치(없으면 모든 벤치)의 채널을 지금 보낼 수 없는 까닭이고, 차례대로 지금의 사실이다: 살아 있는 엔진 세션에 벤치가 연결됨(`A bench is connected` / `벤치가 연결되어 있음`, 그 벤치는 `bench.safe`가 받는다. 연결의 엔진 세션이 끝났으면 이 까닭이 아니다), 복구가 답을 기다림(`Awaiting engine response` / `엔진 응답 대기`), 기록부를 읽지 않음(`the energization ledger has not been read` / `통전 기록부를 읽지 않음`), 읽지 못함(`the energization ledger could not be read: <글>` / `통전 기록부를 읽지 못함: <글>`), 마지막 읽기에 채널 없음(`no channel in the energization ledger at last read` / `마지막 조회의 통전 기록부에 채널 없음`), 그 벤치의 채널 없음(`no channel of bench <b> in the energization ledger at last read` / `마지막 조회의 통전 기록부에 벤치 <b>의 채널 없음`). `recovery_available()`은 `recovery_unavailable(None)`이 없을 때다. 복구가 기다리는 동안 `safety_request_unavailable_in`은 `엔진 응답 대기`다. `session_safety_available()`은 연결의 `bench.safe` 몫만이다. `status_in`은 복구가 기다리는 동안 ` · 안전 상태로 · 요청됨 · 엔진 응답 대기`를 붙인다.
- **두 창의 [안전 상태로](꾸러미 FX-SAFE3).** 상태 표시줄과 설정 창의 단추, Ctrl+Shift+F12는 이 두 함수를 쓴다. 벤치 패널의 단추와 팔레트의 줄은 그 이유를 쓴다(`hbstudio.md` 「연결 없이 안전 상태로」).
  - `safety_offered()`: 연결이 없어도 그 단추를 그릴지다. 마지막 읽기에 채널이 있거나(FX-SAFE2), 기록부를 읽지 못했을 때(`Failed`: 앞 세션이 전원을 남겼는지 모른다, 정직성 2절 2) 참이다. 읽기 전과 채널 없는 읽기는 거짓이다.
  - `make_safe_unavailable() -> Option<LocalizedText>`: 그 누르기가 지금 아무것도 보내지 않는 까닭이다. `safety_request_unavailable_in`의 까닭이되, 살아 있는 엔진 세션에 연결된 벤치가 없고 복구가 답을 기다리지 않는 동안 기록부를 읽지 못했으면 `recovery_unavailable`의 그 갈래(`the energization ledger could not be read: <글>` / `통전 기록부를 읽지 못함: <글>`)다. 그 밖에는 `safety_request_unavailable_in`의 두 언어 그대로다(예: 읽기 전이나 채널 없는 읽기에 연결이 없으면 `Disconnected` / `연결 안 됨`). 새 낱말은 없다. `safety_request_unavailable_in` 자체는 바꾸지 않았다. 벤치 패널의 단추, 벤치 쪽, 팔레트의 줄도 `hbs_view_bench::BenchAction::unavailable`을 거쳐 이 함수의 이유를 쓴다(수정 회차 1의 F1). 그래서 다섯 곳이 한 판단이다.
  - 시험: `tests/bench/recovery.rs`의 `an_unread_ledger_offers_make_safe_off_with_the_ledgers_reason`(읽기 전, 읽지 못함, 빈 읽기, 채널, 복구 대기 중의 실패한 읽기, 살아 있는 연결, 엔진이 끝난 연결).
- 다시 내보내는 것: `ClientError`, `EngineEnd`(화면이 잃은 답의 까닭을 적는다), 그리고 wire의 복구 타입. 시험 장치 `BenchBarrier`에 `BenchCall::Recover`가 있다. 시험: `tests/bench/recovery.rs`의 `a_recovery_goes_without_a_connection_once_and_keeps_the_engines_answer`(읽지 않음·읽지 못함·채널 없음·그 벤치의 채널 없음의 까닭도), `a_lost_refused_or_unsent_recovery_keeps_its_cause_and_is_not_sent_again`, `a_connection_whose_engine_is_gone_does_not_hold_back_a_recovery`(F2의 b), `an_answer_that_leaves_a_channel_asked_for_unnamed_is_not_confirmed`(F1).

## 5단계 · 모니터와 수동 조작

측정은 역할·읽기 이름·출처·원천·시계·시각 구간을 갖는다. 시각이 없거나 다른 시계의 현재 시각이라면 나이는 알 수 없다. 수동 변경 요청은 현재 엔진 세대·무장 확인과 기존 가드에 의존한다. 실행 중 자동 갱신은 새 사건이 올 때만 한다.

DUT·벤치 선택이 바뀌거나 사전 점검을 다시 요청하면 직전 사전 점검 관찰과 그 판을 보존하고 낡음을 표시한다. 새로 고른 파일의 답을 받을 때만 낡음을 지운다. 연결 검토는 현재 세대의 신선한 사전 점검을 요구한다.

수동 호출은 연결의 현재 판과 정지 중이면 실행 위치 토큰에 묶인다. 관측은 장비 선언의 읽기·관측 효과만, 변경은 무장과 안전 가드가 허용한 때만 보낸다. 실행 중인 본문과 안전화 중에는 수동 변경을 보낼 수 없다. 배선 밖 끝점은 직접 선택하고 세션 한계·신원·보호·안전 계획을 별도로 확인해야 한다. 화면에서 보낸 수락으로 측정값·채널 상태를 만들지 않는다. 세션 교체 뒤 도착한 답·배치와 같은 순번의 배치는 현재 관찰을 바꾸지 않는다.

### FX-SIMMON · 시뮬레이션 실행의 모니터 (FR 판정 97)

station은 시뮬레이션 실행의 배치(`ClientEvent::Monitor`, 세션 `MonitorSession::Run`)도 받는다. 벤치 연결의 배치는 앞과 같이 `BenchSnapshot::monitor`(현재 연결의 것만)에 간다.

```rust
pub struct StationSnapshot { /* 앞의 넷 */ pub run_monitor: Option<Arc<RunMonitor>>, pub monitor_shown: MonitorShown }
pub struct RunMonitor { pub generation: u64, pub run: Arc<str>, pub monitor: Arc<MonitorSnapshot> }
pub enum MonitorShown { Bench, Run }                       // 기본 Bench
pub enum ShownMonitor<'a> { Bench(&'a Arc<MonitorSnapshot>), Run(&'a RunMonitor) }
impl StationSnapshot { pub fn monitor(&self) -> ShownMonitor<'_> }
impl ShownMonitor<'_> { pub fn snapshot(self) -> &Arc<MonitorSnapshot> }
// MonitorSnapshot::session: Option<MonitorSession> (앞은 Option<u64>)
```

- **실행의 모니터.** 엔진 세션 `generation`의 실행 `run`의 배치는 그 실행의 `RunMonitor`에 쌓인다(같은 순번 규칙, 128개 보관). 다른 실행(다른 id이거나 다른 엔진 세션의 같은 id)의 배치는 새 `RunMonitor`를 열어 앞의 것을 바꾼다. 두 실행의 배치는 한 스냅샷에 섞이지 않는다. 실행의 모니터는 `BenchSnapshot` 밖에 있어 실행이 끝나도, 그 엔진 세션이 끝나고 새 세션이 시작해도 남는다.
- **보이는 세션(고르는 규칙).** 모니터는 첫 배치가 가장 늦게 온 세션의 값을 보인다(`monitor_shown`): 실행 모니터가 열리면 `Run`, 벤치 연결의 모니터가 첫 배치를 받으면 `Bench`. 한 세션의 그 뒤 배치는 보이는 세션을 바꾸지 않는다. 그래서 한 세션의 값은 다음 세션의 값이 올 때까지 남고, 앞 세션의 늦은 배치가 모니터를 되돌리지 않는다. 엔진은 벤치 연결 중의 시뮬레이션 시작과 실행 중의 연결을 거부하므로 두 세션이 함께 배치를 보내는 일은 없다.
- **띠.** 세션이 바뀌면 스냅샷이 바뀐다(새 스냅샷이다. `MonitorSnapshot::session`은 같은 id의 두 실행에서 같을 수 있다. 아래 「MON-FIX」 절). 그래서 두 세션의 값은 한 띠에 이어지지 않는다(지금 규칙: 원천·시계가 달라지면 잇지 않는다).
- **끝.** station은 실행의 끝을 낱말로 짓지 않는다(정지를 받아들였는지는 `hbs_runs`가 안다). 머리의 끝 낱말은 조립이 `hbs_runs`에서 가져와 모니터에 준다(`hbs_view_monitor.md`).
- **시험.** `tests/monitor/runs.rs`(`src/monitor.rs`의 시험 모듈): 실행의 첫 배치가 모니터를 열고 보임, 같은 배치는 한 번, 새 엔진 세션 뒤에도 남음, 벤치 연결의 첫 배치가 연결을 보이고 앞 실행의 늦은 배치가 되돌리지 않음, 다른 실행과 다른 세션의 같은 id는 새 모니터, 벤치 배치는 벤치 규칙(현재 연결만, 실행 모니터를 열지 않음).

#### MON-FIX · 같은 id의 다음 실행 (판정 J127)

실행 id는 실행 폴더마다 `00000001`부터 매기므로(폴더 이름의 초가 다르면 다시 `00000001`) 다음 실행이 끝난 실행의 id를 가질 수 있다. 다른 엔진 세션에서도, 한 엔진 세션의 연달은 실행(프로필 여럿, 묶음)에서도 그렇다.

```rust
// MonitorSnapshot의 새 필드 둘(더하기만)
pub opened: u64,     // station이 연 실행 모니터의 번호: 첫 배치의 차례로 1, 2, …. 벤치 연결의 것과 station이 열지 않은 것은 0
pub finished: bool,  // 엔진이 그 실행이 끝났다고 했다(`run.finished`). 벤치 연결의 것은 늘 false
```

- **끝남.** station은 엔진 세션 `generation`의 `ClientEvent::Finished`가 지금 가진 실행 모니터의 실행(같은 세션, 같은 id)을 말하면 그 모니터에 `finished`를 단다. 엔진은 한 실행의 배치를 모두 그 `run.finished` 앞에 보낸다(`hbs_engine_client`, FX-SIMMON). 다른 실행이나 다른 세션의 끝은 아무것도 달지 않는다.
- **다음 실행.** 끝난 실행 모니터는 배치를 더 받지 않는다. 같은 세션에서 그 id의 배치가 오면 그것은 다음 실행의 첫 배치이고 새 `RunMonitor`를 연다(앞의 규칙: 다른 실행의 배치는 새 모니터를 열어 앞의 것을 바꾼다). 앞에는 그 배치의 순번(1)이 끝난 실행의 마지막 순번보다 크지 않아 버려졌고, 끝난 실행의 값이 다음 실행의 것으로 남았다.
- **번호.** 새 실행 모니터의 `opened`는 앞에 가졌던 실행 모니터의 번호에 1을 더한 것이다. station은 실행 모니터를 비우지 않으므로 번호는 station이 사는 동안 늘기만 한다. 세션 이름(`MonitorSession::Run(id)`)과 엔진 세션이 같은 두 실행도 번호가 다르다. 모니터 패널은 세션 이름, 엔진 세션, 번호로 누구의 값인지 가른다(`hbs_view_monitor.md`의 「MON-FIX」 절).
- **그대로인 것.** `monitor()`, 보이는 세션을 고르는 규칙, 벤치 연결의 모니터는 바뀌지 않는다(`monitor_of`는 아래 「MON-FIX2」 절에서 바뀌었다). 벤치 연결 번호도 엔진 세션마다 1부터이지만 벤치 연결의 모니터는 새 엔진 세션에서 비워지고(`start_generation`) 그 세션의 연결만 받는다.
- 시험: `tests/monitor/runs.rs`의 `a_batch_of_a_finished_runs_id_is_the_next_runs_own_monitor`(끝나기 전에는 같은 순번을 버림, 다른 실행이나 다른 세션의 끝은 아무것도 달지 않음, 끝난 뒤 같은 id의 배치가 번호 2의 새 모니터를 열고 그 배치만 가짐, 다른 세션의 같은 id는 번호 3).

#### MON-FIX2 · 다음 실행의 첫 배치 전 (판정 J166)

한 엔진 세션에서 같은 id의 다음 실행이 시작해 첫 배치를 보내기 전에는 station이 끝난 실행의 모니터(같은 엔진 세션, 같은 id)를 그대로 가진다. 엔진 세션과 id만으로 찾으면 그 값이 다음 실행의 것으로 보인다. 그래서 실행은 시작을 청할 때의 station 번호를 가진다.

```rust
impl StationSnapshot { pub fn next_run_monitor(&self) -> u64 }   // 지금 가진 실행 모니터의 번호 + 1, 없으면 1
impl RunMonitor { pub fn is_of(&self, generation: u64, run: &str, from: u64) -> bool }
pub enum MonitorOf<'a> { Run { generation: u64, run: &'a str, from: u64 }, Bench(u64) }
```

- **시작의 번호.** 실행을 시작하는 쪽(`hbs_view_run`의 launch)은 시작을 청하기 바로 앞에 `next_run_monitor`를 읽어 실행과 함께 둔다(`hbs_runs::StartSession`, `RunView::monitor_from`). 그 실행의 첫 배치가 여는 모니터는 그 번호이거나 그 뒤의 것이다. 지금 가진 실행 모니터는 앞 실행의 것이다.
- **고르기.** `is_of`는 엔진 세션과 id가 같고 `opened >= from`일 때 참이다. 번호가 작은 모니터는 앞 실행의 것이다. 같은 id의 더 뒤 실행은 더 큰 번호로 청하므로, 두 실행의 번호가 다 맞으면 그 모니터는 뒤 실행의 것이다. 지금 실행(실행 모델의 `current`)은 늘 가장 뒤의 실행이다.
- `monitor_of`의 `Run`은 `from`까지 맞아야 준다. 다음 실행의 첫 배치 전에는 `None`이고, 들여다보기는 `쓸 수 없음(이 실행의 모니터 값 없음)`을 보인다.
- 시험: `tests/monitor/runs.rs`의 `the_next_run_of_an_id_finds_no_monitor_of_the_run_before_it`(번호 1의 끝난 모니터는 번호 2로 청한 다음 실행의 것이 아님, 끝난 실행은 자기 것을 찾음, 다음 실행의 첫 배치가 번호 2를 엶, 다음 번호 3).

#### FX-LIVE · 한 실행의 모니터와 마지막 값 (FR-GAP-5, FR-UXB-1)

실행 패널의 멈춤 들여다보기(`hbs_view_run.md`의 FX-LIVE 절)가 그 실행의 역할 읽기를 찾는 길이다. 모니터 패널이 무엇을 보이든 상관없다.

```rust
pub enum MonitorOf<'a> { Run { generation: u64, run: &'a str, from: u64 }, Bench(u64) }
impl StationSnapshot { pub fn monitor_of(&self, of: &MonitorOf<'_>) -> Option<&Arc<MonitorSnapshot>> }
impl MonitorSnapshot { pub fn last_readings(&self) -> Vec<&MonitorReading> }
```

- `monitor_of`는 시뮬레이션 실행의 모니터를 엔진 세션과 실행 id, 실행의 시작 번호로(셋 다 맞아야 한다, 「MON-FIX2」 절), 벤치 실행의 것을 연결 세대로(`BenchSnapshot::monitor`의 세션이 `Bench(n)`일 때) 준다. 없으면 `None`이다.
- `last_readings`는 보관한 배치(128개까지)의 필드마다 마지막 값을 역할·읽기·필드의 차례로 준다. 보관 한도 밖으로 밀려난 배치의 값은 없다.
- 시험: `tests/monitor/runs.rs`의 `a_runs_monitor_and_its_last_values_are_found_by_their_session`(엔진 세션·id가 다르면 없음, 새 값이 옛 값을 바꿈, 필드가 따로 남음, 다른 연결 세대는 없음).
- 같은 멈춤의 들여다보기 다시(`ClientEvent::Inspection`, `hbs_engine_client.md`의 FX-LIVE 절, 수정 회차 1)는 다른 제어 사건처럼 `StationEvent::Control`로 그대로 간다. 같은 멈춤이므로 벤치 모니터의 멈춘 자리(`halted_position`, 수동 조작의 `ManualAt::Halted` 토큰)를 바꾸지 않는다.
- 사람의 물음과 그 끝(`ClientEvent::Person`, `ClientEvent::PersonEnded`, 꾸러미 FX-ASK2)도 `StationEvent::Control`로 그대로 실행 모델에 간다. station은 물음을 쥐거나 답하지 않는다. 한계를 재는 것과 답은 `hbs_runs`의 몫이다. 물음은 모니터와 벤치의 상태를 바꾸지 않는다: 벤치 실행에서 기다리는 동안 장비, 무장, [안전 상태로]는 그대로다.

#### FU-RUN · 값의 글

모니터의 행(`hbs_view_monitor`)과 실행 패널의 역할 읽기·읽은 타깃(`hbs_view_run`의 FX-LIVE)이 한 값을 보이는 글을 이 함수 하나가 짓는다. 뷰끼리는 서로 의존하지 않으므로 둘이 모두 닿는 이 크레이트에 둔다. 모니터는 `reading_text_parts_in`이 원래 관측에서 지은 값·출처·원천을 각각의 열에 쓴다. 목록 값·검증 수준·미해석 원문 안의 ` · `도 그 조각에 속한다. 한 줄 표시용 `reading_text_in`은 세 조각을 기존 순서와 구분 기호로 잇는다.

```rust
pub struct monitor::ReadingText { pub value: String, pub origin: String, pub source: String }
pub fn monitor::reading_text_parts_in(lang: Language, reading: &MonitorReading,
    verification: Option<&EvidenceValue>) -> ReadingText;
pub fn monitor::reading_text_in(lang: Language, reading: &MonitorReading,
    verification: Option<&EvidenceValue>) -> String;                          // 새것
```

- 꼴은 `<값> · <출처> · <원천>`이다. 값: 엔진이 준 값 그대로(텍스트, 정수, `<수> <단위>`, 참거짓은 `예`/`아니요`(Yes/No), 목록은 ` · `로 이음, 범위 `<처음>..<끝>`, 모르는 종류는 `이 버전이 모르는 값 <종류> · <원문>`), 값이 없으면 `알 수 없음`. 출처: ux 3절의 출처 축. 원천: `시뮬레이션`, 또는 `벤치 드라이버 · <검증 수준>`. 모르는 출처와 원천은 `이 버전이 모르는 값 <철자>`다.
- `verification`은 엔진의 벤치 관찰이 그 읽기가 드는 능력에 대해 말한 것이다: 그 역할이 배선된 장비의 `verification` 증거 가운데 그 능력(읽기의 그룹, 없으면 `base`)의 관찰 값. 화면이 그런 증거를 모르면 `None`이다. 벤치 드라이버의 값에만 쓰고, 시뮬레이션의 값은 받아도 쓰지 않는다(검증 수준이 붙지 않는다).
- 검증 수준의 낱말은 엔진이 쓰는 두 철자(`hbs_record::VerificationLevel`)의 것이다: `declared`는 `선언됨`, `self_simulated`는 `자기 시뮬레이션과 일치`. 다른 철자는 `이 버전이 모르는 값 <철자>`, 증거가 없거나 글이 아니면 `검증 수준 알 수 없음`(Verification level unknown)이다. 수준을 지어내지 않는다. `이 장비에서 읽기 검증`과 `이 장비에서 동작·안전 검증`에는 생산자도 계약 철자도 없다(`hbs_record.md`의 「이름 붙은 한계 · 실장비 검증 수준」).
- 시험: `tests/monitor/words.rs`(`src/monitor/words.rs`의 시험 모듈)의 `a_values_words_are_its_value_origin_and_source_with_the_level_of_its_capability`(손 글, 두 언어). 모르는 종류의 값은 원문 JSON을 통신의 읽기만 지으므로 손 값으로 만들지 않았다.

#### FU-RUN2 · 능력의 증거를 찾는 곳과 수준의 낱말

벤치 값의 검증 수준이 될 증거를 찾는 일과 수준 철자의 낱말을 이 크레이트가 한 번씩 쥔다. 모니터의 행(`hbs_view_monitor`), 실행 패널의 역할 읽기와 읽은 타깃(`hbs_view_run`의 FX-LIVE), 벤치 패널의 능력별 검증 행과 벤치 드라이버의 수준(`hbs_view_bench`)이 이것을 쓴다. 모니터와 벤치 패널의 글은 앞과 같다. 실행 패널은 레지스트리를 받으면 벤치 값의 수준을 보인다(`hbs_view_run.md`의 FX-LIVE 절).

```rust
pub const monitor::BASE_CAPABILITY: &str = "base";                                         // 새것
pub struct monitor::BenchReading<'a> { pub role: &'a str,
    pub reading: &'a hbs_catalog::Reading, pub verification: Option<&'a EvidenceValue> }   // 새것
pub fn monitor::bench_readings<'a>(report: &'a BenchObservation,
    registry: &'a hbs_catalog::Registry) -> impl Iterator<Item = BenchReading<'a>> + 'a;   // 새것
pub fn monitor::capability_verification<'a>(device: &'a BenchDevice, capability: &str)
    -> Option<&'a EvidenceValue>;                                                          // 새것
pub fn monitor::verification_level_in(lang: Language, raw: &str) -> String;                // 새것
```

- **찾기 하나(`bench_readings`).** 관찰의 `role_type` 증거마다(관찰의 차례) 그 글을 타입 이름으로 읽고 `Registry::lookup`이 타입 하나로 답하면 그 타입의 읽기마다 하나를 준다. 각 읽기의 증거는 역할 → 배선된 장비 → 그 읽기 능력의 증거다: 관찰에서 그 역할을 가진 첫 채널의 장비, 그 장비의 그 능력(읽기의 그룹, 없으면 `base`)의 `verification` 증거의 관찰 값. 채널이나 장비나 증거가 없으면 `None`이다. 타입 이름이 아니거나, 레지스트리에 없거나, 둘 이상의 주판이 그 이름을 가지면 그 역할의 읽기는 없다: 타입을 짐작하지 않는다. 한 역할을 두 번 타입하면 두 번 준다(모니터와 실행 패널은 뒤의 것을 쓴다).
- `capability_verification`은 장비가 지닌 `verification` 증거 가운데 그 능력(`subject.name`)의 첫 증거가 관찰한 값이다. 그런 증거가 없거나 관찰한 것이 없으면 `None`이다. 벤치 패널이 장비의 `base` 수준에 쓴다.
- `verification_level_in`은 엔진이 쓰는 두 철자의 낱말이다: `declared`는 `선언됨`, `self_simulated`는 `자기 시뮬레이션과 일치`, 다른 철자는 `이 버전이 모르는 값 <철자>`. `reading_text_in`의 수준 자리도 이 함수다(증거가 없거나 글이 아니면 앞과 같이 `검증 수준 알 수 없음`).
- **의존.** 이 크레이트가 `hbs_catalog`에 의존한다(모델 → 순수 자료, `tools/policy/layers.json`). 레지스트리가 읽기의 능력을 말하기 때문이다. 시험은 `hbs_catalog`의 `fixtures`(std 레지스트리)를 쓴다.
- 시험: `tests/monitor/verification.rs`(`src/monitor/verification.rs`의 시험 모듈)의 `a_readings_evidence_is_its_capabilitys_on_the_device_its_role_is_wired_to`(채널과 다른 차례의 장비, 두 채널의 역할, 다른 종류의 같은 이름 증거, 한 능력의 두 증거, 관찰 없는 증거, 장비가 없는 채널), `every_reading_of_a_typed_role_takes_its_own_capabilitys_evidence`(std 레지스트리의 `supply` 셋: 읽기마다 제 그룹의 증거, 증거 없는 그룹, 목록에 없는 장비; 없는 타입, 타입 이름이 아닌 글, 글이 아닌 값, 두 주판의 이름은 읽기 없음), `tests/monitor/words.rs`의 `a_levels_spelling_has_one_word_in_each_language`.
SessionEnd::message_in(Language)은 종료 코드, 코드가 없는 끝, 닫힘, 엔진을 사용할 수 없는 이유를 해당 언어로 표시한다.

## 화면 언어 (S7-LANG3, ACC-7.5)

화면에 닿는 이 크레이트의 글은 두 화면 언어로 준다.

- `StationError::reason_in(Language)`(이유만)와 `message_in(Language)`(`쓸 수 없음(이유)`, 선언된 짝). 한국어만 내던 `reason()`과 `Display`를 지웠다. `ManualUnavailable(LocalizedText)`는 두 언어의 이유를 쥔다: 현재 벤치 연결의 관찰 없음(No observation of the current bench connection), 수동 세션 한계 없음(No manual session limit), `실행 중`(선언된 짝 Running), `이 버전이 모르는 값 {철자}`(선언된 짝), 무장 또는 일시 정지 확인 필요(Armed or paused state must be confirmed), 실행 위치 또는 벤치 상태가 바뀜(Run position or bench state changed).
- `BenchFault::description_in(Language)`(`description()`을 바꿈): 응답의 연결 세대 불일치(Reply connection generation mismatch), 연결 세대 불일치(Connection generation mismatch), 없음(None). 통로 오류는 `ClientError::detail_in`이다.
- `SessionEnd`의 한국어 `Display`, `BenchSnapshot::status()`·`safety_request_unavailable()`, `StatusWord::word()`, `status_text`(모두 한국어를 고르던 기본)를 지웠다. 화면은 `message_in`, `status_in`, `safety_request_unavailable_in`, `word_in`, `status_text_in`에 화면 언어를 준다.
- 엔진 시작 실패(S7-LANG4): `EngineUnavailable::SpawnFailed { path, error: Arc<ClientError> }`는 띄우기의 오류 값을 쥔다(전에는 한국어로 지은 `detail: Arc<str>`). `EngineUnavailable::message_in(Language)`가 `Could not start engine: {경로}: {원인}`/`엔진을 띄울 수 없음: {경로}: {원인}`으로 보이고 원인은 `ClientError::detail_in`의 같은 언어다. `EngineUnavailable`의 한국어 `Display`와 `bench_reason`의 다시 내보내기를 지웠다. 시험: `tests/session/mod.rs`의 `a_failed_engine_start_is_worded_in_the_language_asked_for`.
- 자리를 받아 짓는 글(꾸러미 FU3-FIX-A 2회차, 판정 J89의 N2·N3). AI 조작의 글은 호스트의 자리를 열린 프로젝트 밖의 절대 경로로 싣지 않는다(계약 59 7절). 그래서 엔진을 쓸 수 없는 까닭의 글은 그 글이 말하는 자리마다 부르는 쪽이 준 이름으로도 짓는다.

  ```rust
  impl EngineUnavailable {
      pub fn message_with_paths(&self, lang: Language, show: &dyn Fn(&Path) -> String) -> String;
      pub fn path(&self) -> Option<&Path>;   // 엔진의 파일(`Missing`, `SpawnFailed`의 `path`). `NoPlace`는 없음
  }
  impl StationError {
      pub fn reason_with_paths(&self, lang: Language, show: &dyn Fn(&Path) -> String) -> String;
      pub fn message_with_paths(&self, lang: Language, show: &dyn Fn(&Path) -> String) -> String;
  }
  impl SessionEnd {
      pub fn message_with_paths(&self, lang: Language, show: &dyn Fn(&Path) -> String) -> String;
  }
  ```

  자리는 엔진의 파일(`Missing`, `SpawnFailed`의 `path`)과, 띄우기의 오류(`ClientError::Launch`, `ClientError::Transport`)가 싣는 경로(띄운 프로그램이나 띄우기 검증이 본 작업 폴더, `hbs_rpc::Error::said_with_paths`)다. `show`가 경로 그대로이면 `message_in`, `reason_in`과 같다. 자리의 이름은 부르는 쪽이 고른다(`hbs_view_run.md`의 `engine_place`). 시험: `src/lib.rs`의 `an_engines_words_name_its_locations_as_the_caller_names_them`(없는 엔진과 띄우기 검증이 거부한 엔진: 경로를 주면 같은 글, 자리를 주면 엔진의 경로가 글에 없음).
- 엔진이 쓴 글의 자리(꾸러미 FU3-FIX-E, 판정 J91). 엔진이 쓴 글도 호스트가 지은 글이다(계약 59 7절의 「엔진이 쓴 글」). 그래서 위의 그 밖의 원인(시작에 엔진이 답한 오류, 프로토콜 고장)도 `ClientError::detail_with(lang, Places::Shown(show))`로 짓고, 엔진의 글이 지닌 자리를 `show`의 이름으로 싣는다(`hbs_engine_client.md`의 「엔진이 쓴 글의 자리」). 벤치 고장도 같다.

  ```rust
  pub use hbs_engine_client::Places;   // 다시 내보냄: 뷰가 엔진 클라이언트에 닿지 않고 쓴다
  impl BenchFault {
      pub fn description_with(&self, lang: Language, places: Places<'_>) -> String;   // Client(e)는 e.detail_with
  }
  ```

  사람의 화면에 주는 글(`message_in`, `reason_in`, `description_in`)은 `Places::Written`으로 짓고 앞과 같은 바이트다: 앞 판처럼 `show`에 경로를 주어 짓지 않는다(엔진의 글을 다시 쓰지 않는다). 시험: `src/lib.rs`의 `an_engines_error_words_name_their_locations_as_the_caller_names_them`(PC 저장소와 벤치 파일을 말하는 오류 답: 벤치 고장과 시작 실패의 글에 자리, 화면의 글은 경로 그대로).

## FX-UI2 · 발급한 무인 실행 허가 (판정 96, FR-GAP-1)

`BenchSnapshot::permits: Arc<[IssuedPermit]>`는 이 앱 실행에서 엔진이 발급한 허가다. 허가 요청의 답 관찰이 이름(`BenchObservation::permit`)을 실으면, 그 이름(`hbs run --arm <id>`가 받는 id), 관찰의 연결 세대, 사람이 요청한 만료(`expires_utc`, UTC 초), 테스트 묶음 다이제스트와 워치독 예외를 하나 더한다. 오래된 것이 앞이다. 새 엔진 세대도 목록을 지닌다(허가는 엔진이 이 PC에 저장했다). 이 목록은 허가의 유효함을 뜻하지 않는다: 허가의 검사는 엔진이 실행 때 한다.

## FX-UI2b · 상태의 심각도 (판정 96, FR-UXB-10)

화면은 상태 낱말 곁에 아이콘을 그린다(ux 3절: 모든 상태 라벨은 아이콘과 문구). 그 아이콘을 고르는 값이 `Severity`(`Info`, `Success`, `Warning`, `Error`)다. 낱말이 여전히 유일한 완전한 신호다.

- `phase_severity(&BenchPhase)`: `안전(확인됨)`만 `Success`, `안전 미확인`은 `Error`, `무장 안 됨`은 `Info`, 그 밖(`무장됨`, `실행 중`, `일시 정지`, `안전화 중`, `안전 지령됨(확인 불가)`)은 `Warning`이다.
- `channel_severity(&ChannelOutcome)`: `확인됨`만 `Success`, `실패`는 `Error`, `지령됨(확인 불가)`와 `알 수 없음`은 `Warning`이다.
- `BenchSnapshot::status_severity()`는 `status_in`의 글의 심각도다: 결함이 있으면 `Error`, 낡음·바뀐 선택·답을 기다리는 요청·확인하지 못한 앞 벤치가 있으면 `Warning`, 그 밖에는 지금 벤치 상태의 것이고 닫혔거나 관찰이 없으면(`연결 안 됨`) `Info`다. 모르는 철자는 `Warning`이다.
- 시험: `src/words.rs`의 `a_state_is_a_success_only_when_confirmed_and_an_error_when_safety_is_not`.

## AI 조작과 벤치 (계약 59, ADR 0045)

Station의 표면은 바뀌지 않는다. AI가 시킨 벤치 조작(`bench_discover`, `bench_connect`, `bench_preflight`, `start_bench_run`, `bench_close`, `make_safe`)은 조립이 사람의 단추와 같은 요청(탐색, `request_bench`의 연결·사전 점검·닫기, 안전 요청)을 같은 가용성(`BenchAction::unavailable`, `safety_request_unavailable_in` 같은 지금의 함수)으로 보낸다. 무장(`BenchRequest::Arm`)은 사람이 무장 대화상자에서 누른 뒤에만 조립이 보낸다: AI 도구가 무장을 보내는 길은 없다. 허가 발급, 수동 호출, 무장 유지는 조작이 아니다(계약 59의 3.6절).

- **AI 벤치 실행마다의 확인.** AI가 시작하는 벤치 실행은 실행마다 사람이 확인한다(계약 59의 4.3절, ADR 0045 B의 12). 조립은 스냅샷의 무장 상태로 고른다: 무장되지 않았으면 무장 대화상자(사람의 [무장]이 그 확인), 무장되었으면 벤치 실행 확인 창. 어느 쪽이든 사람이 답하기 전에는 실행의 시작(`run.start`)을 보내지 않는다. 사람이 시작하는 실행의 무장은 지금처럼 세션에 한 번이다(O2): Station의 무장 규칙과 유휴 한계는 바뀌지 않는다. 확인을 기다리는 동안 무장이 풀리면(유휴 한계, 연결 끊김) 조립은 사람이 [시작]을 누른 뒤 가용성을 다시 보고, 무장되지 않았으면 무장 대화상자로 간다.
- 스냅샷의 관찰이 조작의 결과(`facts`)의 원천이다: 연결의 결과는 연결 관찰이고, 요청이 받아들여졌다는 것만으로 연결되었다고 하지 않는다. 탐색의 결과는 찾은 것의 수이고, 주소와 신원은 사람에게만 보인다.

## P2-C · 벤치의 두 층 (계약 변경 P2-C, ADR 0057)

구현은 꾸러미 LB-N(엔진 쪽)과 LB-G(모델과 화면)다.

**상태(LB-G 뒤).** 엔진 쪽은 LB-N이(`hbs_cli.md`의 「P2-C · 로컬 벤치 층」), 모델과 화면은 LB-G가 넣었다. 앱은 사전 점검과 연결에 읽은 로컬 층을 싣는다. 구현이 정한 읽기는 아래 「LB-G가 정한 읽기」다. LB-G 전에는 `Station::bench_files`가 `bench_local: None`을 지어 로컬 층이 있는 벤치를 엔진이 `bench_local_mismatch`로 거부했다.

- **읽기.** 벤치를 고르고 연결할 때 모델은 공용 층과 그 곁의 로컬 층을 읽는다(`hbs_files::read_bench_layers`, `Unchecked`). 읽은 로컬 층의 경로와 다이제스트를 `bench.preflight`·`bench.connect`의 `bench_local`로 싣고, 없으면 싣지 않는다(`hbs_wire.md`의 「P2-C」). 엔진이 `bench_local_mismatch`로 거부하면 그 글 그대로 보이고 연결하지 않는다(다시 읽고 사람이 다시 누른다).
- **스냅샷.** 장비마다 값의 층을 지닌다: 주소, unit, 기대 신원, 설정 각각 `벤치 파일` / `벤치 로컬 층`, 값이 없으면 없음. 엔진 관찰의 근거(`source` `bench_local`)가 오면 그것이 이긴다: 모델이 읽은 것과 엔진이 쓴 것이 다르면 엔진의 것이다(그리고 그 차이는 `bench_local_mismatch`가 이미 막았다).
- **주소 없음.** 관찰 근거의 `unavailable` `no_address`인 장비는 `쓸 수 없음(주소 없음)`이다. 연결 단추는 그 장비 때문에 꺼지지 않는다(그 장비만 쓸 수 없다). 벤치 실행은 엔진의 사전 점검이 거부한다.
- **바뀜.** 로컬 층 파일의 바이트가 바뀌면 그 벤치의 사전 점검과 연결은 낡음이다(공용 층과 같은 규칙). 무장된 세션에서 로컬 층의 `expect`를 바꾸면 지문이 바뀌어 무장이 풀린다(엔진의 규칙, 설계 7장).

### LB-G가 정한 읽기

- **`Station::bench_files`의 꼴.** `bench_files(bench: (&Path, &str), bench_local: Option<(&Path, &str)>, chain: &[(&Path, &str)]) -> Result<BenchFiles, LocalizedText>`. 둘째 인자가 모델이 읽은 로컬 층의 경로와 16진 다이제스트이고, `None`이면 `bench_local`을 싣지 않는다. 경로가 제어 통로에 실을 수 없는 글이면 공용 층과 같은 거부다. 이 크레이트는 파일을 읽지 않는다(`hbs_files`에 의존하지 않는다): 읽기는 `hbs_workspace::saved_bench_files`(`hbs_workspace.md`의 「LB-G」)가 배경에서 하고 조립이 그 결과를 여기에 준다.
- **읽는 때.** 사전 점검과 연결을 누를 때 한 번이다(조립의 `inspect_with_scope`). 그 자리에서 로컬 층이 있는데 읽지 못하면 그 누름이 원인과 함께 끝나고(`벤치 로컬 층 · {경로} · …`) 엔진에 아무것도 보내지 않는다. 저장 안 된 편집을 견주는 문서에 로컬 층의 문서도 든다(`저장 안 됨 · 벤치 또는 DUT 프로필`).
- **스냅샷의 층.** 값마다의 층은 이 크레이트의 `BenchSnapshot`에 두지 않았다. 관찰이 있으면 엔진의 근거(`source` `bench_file`·`bench_local`, `unavailable` `no_address`)가 곧 층이고 벤치 패널과 무장 대화상자가 그것을 보인다(엔진의 것이 이긴다). 관찰 전의 선언 행은 벤치 패널이 배경에서 읽는 저장본의 선언(`hbs_workspace::saved_bench_declaration`, 두 층을 합친 `LayeredBench`)에서 층을 보인다. 까닭: 이 크레이트는 벤치 파일을 복호하지 않고, 스냅샷은 엔진이 알린 것만 지닌다(관찰과 다른 출처를 한 값에 섞지 않는다).
- **바뀜.** 앱 안의 규칙은 공용 층과 같다: 선택이 바뀌면 사전 점검이 낡음이고, 저장본이 바뀐 연결은 엔진이 실행을 시작할 때 연결이 고정한 두 층과 견주어 거부한다(LB-N). 벤치 패널의 선언 행은 로컬 층의 저장(문서의 저장이든 벤치 쪽 「이 PC」 구역의 쓰기든)마다 다시 읽는다.
- **시험.** `tests/bench/mod.rs`의 `the_files_sent_carry_the_local_layer_the_model_read`(로컬 층이 있으면 그 경로와 다이제스트가 `bench` 바로 뒤의 `bench_local`로, 없으면 멤버 없이 사전 점검과 연결에 실린다).

## 계약 변경 UXR-C4 · 허가의 목록, 수동 결과의 목록, 콘솔의 보관, 팩의 새 작업 (ADR 0072)

- **상태.** 계약만이다. 구현은 ADR 0072의 묶음 I(허가), L(콘솔과 수동 결과), H·O(팩의 새 작업)다. 전송의 꼴은 `hbs_wire.md`의 「UXR-C4」다. 이 크레이트는 지금처럼 엔진 클라이언트로만 엔진에 닿고 PC 저장소를 읽지 않는다.

### 살아 있는 허가의 목록과 거두기

- `BenchSnapshot::permits`(이 앱 실행에서 발급한 허가, 「FX-UI2」)는 그대로다. 그 곁에 이 PC의 허가 파일을 엔진이 읽은 목록을 둔다.

```rust
pub struct PermitListing { pub listed_utc: Option<i64>, pub permits: Arc<[ListedPermit]> }   // 엔진의 답 그대로
pub enum PermitRequest { List, Revoke(Arc<str>) }                                              // Revoke: 허가의 id
// StationSnapshot::permit_listing: Option<Arc<PermitListing>>, 그리고 답을 기다리는 요청과 마지막 거부의 글
impl Station { pub fn request_permits(&mut self, request: PermitRequest, cx) -> Result<(), LocalizedText>; }
```

- **읽는 때.** 사람이 목록을 열 때, [새로 고침]을 누를 때, 거두기의 답이 올 때뿐이다. 폴링하지 않고 발급 뒤에 스스로 다시 읽지 않는다. 그래서 목록은 `listed_utc`의 것이고 화면이 그 시각을 말한다(`ux.md` 2.3절). 아직 읽지 않았으면 `None`이고 화면은 빈 목록으로 보이지 않는다.
- **만료.** `expired`는 엔진이 답을 지은 순간의 판단이다. 이 크레이트는 시계를 읽어 다시 판단하지 않는다. 엔진이 싣지 않았으면(시계를 읽지 못함) 모름이다.
- **거두기.** `Revoke(id)`는 `permit.manage`의 `revoke`를 보낸다. 답의 목록이 스냅샷을 바꾼다. 요청을 보낸 것만으로 목록에서 빼지 않는다(화면에서 보낸 수락으로 사실을 만들지 않는다). 거부(`permit_unknown`, 저장소 오류)는 그 글 그대로 남는다. 전송이 끊기면 다시 보내지 않는다.
- **무장과 실행.** 거두기는 이 크레이트의 무장 상태, 유휴 한계, 진행 중인 실행을 바꾸지 않는다. `BenchSnapshot::permits`의 줄도 지우지 않는다: 그 목록은 "이 앱 실행에서 발급했다"는 사실이고 유효함을 뜻하지 않는다(「FX-UI2」). 벤치 패널은 거둔 id의 줄에 그 사실을 붙인다(`hbs_view_bench`의 몫).
- **사람만.** `request_permits(Revoke)`를 부르는 것은 사람의 확인 창 뒤의 조립뿐이다. AI 조작에는 그 길이 없다(「AI 조작과 벤치」 그대로: 허가 발급과 거두기는 조작이 아니다).

### 수동 결과의 목록 (「5단계 · 모니터와 수동 조작」을 넓힌다)

- 모니터 스냅샷이 마지막 수동 결과 하나 대신 그 세션의 수동 결과를 `MANUAL_RESULTS_KEPT`(16, [출발점], 코드 상수)개까지 온 차례로 지닌다. 넘으면 오래된 것부터 버리고 버린 수를 센다. 버린 결과도 기록에 있다(그 사건 번호로).
- 결과마다: 보낸 요청(역할 또는 직접 고른 끝점, 읽기나 동사, 인자), 엔진의 답(`outcome`, `detail`, 기록 폴더와 사건 번호), 읽기의 답이 실은 값(`readings`: 필드마다 값, 출처, 원천, 시계, 구간). 값이 없는 답은 값이 없다: 0이나 앞 결과의 값으로 채우지 않는다.
- 수동 요청은 읽기에 `values`를 실어 보낸다. 엔진이 `readings`를 싣지 않은 `done`의 답은(그 멤버를 모르는 엔진은 없다: 앱과 엔진은 한 설치의 같은 판이다) 값 모름이다.
- 목록은 세션의 것이다: 연결 세대가 바뀌면 새 목록이다. 앞 세션의 결과를 새 세션의 것으로 보이지 않는다. 세션 교체 뒤 도착한 답은 지금처럼 현재 관찰을 바꾸지 않는다.

### 콘솔의 보관

- 보관 한도는 지금 그대로다: 실행의 모니터와 벤치 연결의 모니터가 배치 128개를 지니고, 배치 하나의 콘솔 줄은 128개까지다(`hbs_wire.md`의 「수동 호출과 모니터」).
- 모니터 스냅샷이 보관 한도 밖으로 밀려난 배치의 콘솔 줄 수를 센다(`MonitorSnapshot::console_evicted: u64`). 엔진이 버린 배치의 수(`lost`)와 다른 수이고 합치지 않는다: 앞의 것은 줄 수를 알고 뒤의 것은 모른다.
- 콘솔 줄을 차례로 주는 읽기를 둔다(`MonitorSnapshot::console_lines()`: 보관한 배치의 줄을 배치와 줄의 차례로, 줄마다 그 배치의 순번·관찰 시각·시계, 벤치면 장비). 실행 패널의 출력 탭이 그것을 가상 목록으로 그린다(`ux.md` 7.2절). 줄의 글은 받은 원문 그대로다.

### 팩의 새 작업

- `pack.manage`의 `template`과 `test`는 지금의 팩 요청과 같은 길로 간다(같은 요청 함수, 같은 답 관찰). `test`의 답은 시험이 끝나야 오고, 그동안 팩 요청은 `응답 대기 중`이다. 이 크레이트는 그 답에 제 기한을 두지 않는다.
- 답의 `changes`와 `conformance`는 받은 그대로 팩 관리자에 간다. 이 크레이트는 다이제스트를 견주거나 수준을 짓지 않는다.

### 시험 (구현 꾸러미)

- 허가: 읽기 전의 `None`, 답의 목록과 `listed_utc`, 거두기의 답이 목록을 바꿈, 보낸 것만으로는 바뀌지 않음, 거부의 글, 끊긴 전송에서 다시 보내지 않음, 무장 상태가 그대로임.
- 수동 결과: 열일곱째 결과가 첫 결과를 밀어내고 수를 셈, 값 없는 답에 값이 없음, 세대가 바뀌면 빈 목록.
- 콘솔: 백스물아홉째 배치가 첫 배치의 줄 수를 `console_evicted`에 더함, `lost`와 섞이지 않음, 줄의 차례.

## 꾸러미 UXR-W3H: 팩의 `template`

- 이 크레이트는 바뀌지 않았다. `template`은 다른 팩 요청과 같은 길(`ready_control`의 `manage_pack`)로 가고, 그 요청과 답은 팩 관리자(`hbs_view_packs`의 `place_template`)가 쥔다. 이 크레이트는 답에 제 기한을 두지 않는다.

## 꾸러미 UXR-W3I · 이 PC의 허가 목록과 거두기 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 I)

위 「계약 변경 UXR-C4」의 「살아 있는 허가의 목록과 거두기」를 넣었다. 다른 점은 자리 하나다.

- **자리.** 목록은 `StationSnapshot`이 아니라 `BenchSnapshot::pc_permits: PcPermits`에 있다. `StationSnapshot`을 글자 그대로 짓는 범위 밖 크레이트의 시험(`hbs_view_run`)이 있어 그 구조체에 필드를 더하지 못했다. 뜻은 계약 그대로이고, 새 엔진 세션이 그것을 지닌다(`start_generation`이 통전 기록부처럼 넘긴다): 이 PC의 저장소의 것이지 세션의 것이 아니다.

```rust
pub struct PermitListing { pub listed_utc: Option<i64>, pub permits: Arc<[ListedPermit]> }   // ListedPermit = 전송의 PermitEntry
pub enum PermitRequest { List, Revoke(Arc<str>) }
pub struct PermitFailure { pub request: PermitRequest, pub error: ClientError }
pub struct PcPermits {
    pub listing: Option<Arc<PermitListing>>,   // 답 전에는 None(빈 목록이 아니다)
    pub pending: Option<PermitRequest>,        // 답을 기다리는 요청
    pub failure: Option<Arc<PermitFailure>>,   // 답이 되지 않은 마지막 요청(거부, 잃은 답). 다음 답이 지운다
    pub revoked: Arc<[Arc<str>]>,              // 이 앱 실행에서 엔진이 거뒀다고 답한 id, 그 차례
}
impl Station { pub fn request_permits(&mut self, request: PermitRequest, cx) -> Result<(), LocalizedText>; }
```

- **보내기.** 엔진 세션이 `Ready`가 아니면 `열린 엔진 세션 없음`, 다른 허가 요청이 답을 기다리면 `엔진 응답 대기`로 거부하고 보내지 않는다. 벤치 요청(`BenchSnapshot::pending`)과는 따로다: 벤치가 무엇을 기다리든 막지 않고 막히지 않는다. 요청 번호가 다음 답을 그 요청의 것으로 가린다.
- **답.** 답의 목록이 `listing`을 바꾸고, `revoked`가 있으면 그 id를 `revoked`에 더한다. 보낸 것만으로는 목록이 바뀌지 않는다. 거부는 그 요청과 함께 `failure`에 남고 목록은 그대로다. 답을 잃으면(오류의 끝, 엔진 세션의 끝: `bench_control_lost`가 `PcPermits::lost`를 부른다) `failure`가 `Ended`이고 다시 보내지 않는다.
- **무장과 실행.** 이 길은 `observation`, `connection`, `pending`, 유휴 한계, `BenchSnapshot::permits`(이 앱 실행에서 발급한 허가)를 건드리지 않는다. 벤치 패널이 `revoked`로 발급한 줄에 ` · 거둠`을 붙인다(`hbs_view_bench`).
- **다시 내보냄.** `PermitAction`, `PermitOperation`, `PermitReport`, `PermitDevice`, `ListedPermit`, `PERMIT_UNKNOWN`, 그리고 거부의 몸을 가르려는 `ErrorObject`, `ErrorData`, `ControlErrorKind`.
- **고정물.** `fixtures::BenchCall::ManagePermit(PermitAction, BenchAnswer<PermitReport>)`(`BenchBarrier`).
- **시험.** `tests/bench/permits.rs`: `only_the_engines_answer_changes_the_list_and_a_revoke_disarms_nothing`(읽기 전 `None`, `list`와 `revoke`의 몸, 기다리는 동안 목록 그대로와 둘째 요청의 거부, 답의 목록과 `revoked`, 무장한 벤치의 관찰·연결·발급 목록이 그대로), `a_refusal_or_a_lost_answer_is_kept_and_nothing_is_sent_again`(세션 없음, 시각 없는 답, `permit_unknown` 거부가 목록을 비우지 않음, 잃은 거두기를 다시 보내지 않음, 다음 답이 실패를 지움).

## 꾸러미 UXR-W3L · 수동 결과의 목록과 콘솔의 보관 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 L)

위 「계약 변경 UXR-C4」의 「수동 결과의 목록」과 「콘솔의 보관」을 넣었다.

```rust
pub const MANUAL_RESULTS_KEPT: usize = 16;
pub struct ManualEntry { pub request: ManualRequest, pub result: ManualResult }      // 보낸 요청과 그 답
pub struct ManualResults { pub kept: VecDeque<Arc<ManualEntry>>, pub dropped: u64 }  // 답이 온 차례
// BenchSnapshot::manual_results: Arc<ManualResults>   (앞의 last_manual을 바꿈)
// MonitorSnapshot::console_evicted: u64
pub struct ConsoleLine<'a> { pub sequence: u64, pub at: Nanos, pub clock: &'a Known<ClockName>, pub device: Option<&'a str>, pub text: &'a str }
impl MonitorSnapshot { pub fn console_lines(&self) -> impl Iterator<Item = ConsoleLine<'_>> }
```

- **자리.** 수동 결과는 `MonitorSnapshot`이 아니라 앞의 `last_manual`의 자리인 `BenchSnapshot`에 있다: 수동 조작은 벤치 연결에만 있고, 배치마다 바뀌는 모니터 스냅샷과 따로 바뀐다. 뜻은 계약 그대로다.
- **청하기.** `request_bench`가 수동 읽기마다 `values`를 `true`로 싣는다(부르는 쪽이 준 값과 상관없이). 동사에는 싣지 않는다.
- **목록.** 지금 연결의 답만 더한다. 열일곱째가 첫째를 밀어내고 `dropped`를 센다. 답을 잃은 요청은 더하지 않는다(지금처럼 `error`와 `stale`이다). 새 연결의 답과 새 엔진 세션이 빈 목록을 연다. 연결이 닫힌 뒤에는 다음 연결까지 남는다(모니터의 값과 같다).
- **콘솔.** 배치가 보관 한도 밖으로 밀려날 때 그 배치의 줄 수를 `console_evicted`에 더한다. `missing_batches`, `reported_loss`와 합치지 않는다.
- **다시 내보냄.** `monitor::ValueKind`.
- **시험.** `tests/bench`의 `the_manual_results_of_a_connection_are_kept_in_their_order`, `tests/bench/revisions.rs`의 `monitor_history_distinguishes_transport_gaps_reported_loss_and_its_own_eviction`(백스물아홉째 배치, 줄의 차례와 배치의 사실).
