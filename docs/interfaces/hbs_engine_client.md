# hbs_engine_client — 엔진 제어 클라이언트

계약 33d, S3-C2a a3. 모델 계층이 엔진에 닿는 유일한 길이다. S3-N4c가 본문과 독립 재생 시험을 구현했다. 실제 엔진과의 통합은 S3-N4e다. 근거는 설계 7장 프로세스 모델, 설계 11장 규칙 4, N 계획 3.1·8절과 OD-48·49·50·53, 부록 2의 33d, ADR 0032 I다. 바이트는 `hbs_wire.md` 25절이 소유한다.

## 1. 표면

```rust
pub const HEARTBEAT_INTERVAL_MS: u64 = 500;
pub type Reply<T> = BoxFuture<'static, Result<T, ClientError>>;
pub struct EngineControl { /* 비공개, Clone 없음 */ }
pub struct ControlEvents { /* 비공개, 소비자 하나 */ }
pub fn launch(executable: &Path) -> Reply<(EngineControl, ControlEvents)>;
impl EngineControl {
    pub fn handshake(&mut self, client: PeerInfo) -> Reply<Initialized>;
    pub fn start(&mut self, request: StartRequest) -> Reply<StartOutcome>;
    pub fn stop(&mut self, run: &str) -> Reply<StopRequested>;
    pub fn heartbeat(&self) -> Reply<()>;
    pub fn shutdown(&mut self) -> Reply<()>;
    pub fn close(&self);
}
impl ControlEvents {
    pub fn next_event(&mut self) -> BoxFuture<'_, Result<Option<ClientEvent>, ClientError>>;
}
pub enum StartOutcome {
    Started(Started), NotStarted(NotStarted), OutcomeUnknown { reason: EngineEnd }
}
pub enum ClientEvent {
    Progress(Progress), Finished(Finished), Ended(EngineEnd),
    Stderr(Vec<u8>), StderrDropped(hbs_rpc::StderrLoss)
}
pub enum EngineEnd { Unknown, Transport(hbs_rpc::EndReason), Protocol(ProtocolFault), Remote(ErrorObject) }
pub enum ProtocolFault {
    Version { expected: u32, received: u32 },
    Body { error: WireError, raw: String },
    UnknownMembers { fields: Vec<String>, raw: String }, Unexpected { raw: String }
}
pub enum ClientError {
    Launch(hbs_rpc::Error), Transport(hbs_rpc::Error),
    Protocol(ProtocolFault), Remote(hbs_wire::control::ErrorObject),
    Ended(EngineEnd), NotReady
}
```

이 크레이트는 wire의 순수 데이터 타입을 다시 내보낸다: PeerInfo, Known, Initialized, InputFile, Selection, `Start as StartRequest`, Started, NotStarted, RefusalData, StopRequested, Progress, Finished, Frame, FrameKind, Target. 동일 메시지의 DTO를 복제하지 않는다. JSON 문자열의 키/부호화는 wire 안에 있다. StartRequest의 프로필 사슬은 선택 leaf부터 부모 차례다. 대상은 Simulated 하나이고 이미지 대체·벤치·디버그·“안전 상태로” 명령은 없다(3단계의 글. 뒤 단계가 넓혔다: 벤치는 「계약 37 벤치 제어」, 디버그는 「5단계 연결과 사건」, 이미지 대체는 「FX-START · 시작의 새 멤버」).

## 2. 띄우기와 소유

launch는 받은 실행 파일 경로 그대로 argv의 한 항목 `engine`을 주고 hbs_rpc::connect로 띄운다. 실행 파일의 부모를 cwd로 주며 부모 없는/상대 실행 경로는 오류다. 환경은 RPC의 InheritAndOverride(빈 변경 목록), 종료 정책은 **Cooperative**다. 별도 셸, PATH 찾기, 파일 존재에 따른 다른 실행 경로, 자동 재실행은 없다. 앱은 계약 36의 경로 함수를 써서 hbstudio.exe 옆 hbs.exe 경로를 준다. 경로를 구하거나 띄우지 못하면 기능은 `쓸 수 없음(이유)`다.

정상 세션의 마지막은 idle 상태의 shutdown 요청과 그 답이다. close는 이미 받아들인 쓰기 뒤 stdin EOF를 주며 여러 번 불러도 된다. 동기 대기·종료 요청·강제 종료를 덧붙이지 않는다. EngineControl을 놓아도 Cooperative 규칙대로 EOF만 준다. Events를 놓는 것으로 엔진을 죽이지 않는다. 끝 원인은 제어 통로가 끝났다는 관측이고 엔진 프로세스·장비가 모두 멎었다는 증거가 아니다.

죽이기/terminate/pid로 끝내기 메서드는 없다. runtime, 자체 스레드, 타이머, 백그라운드 자동 사건 펌프도 없다. RPC의 future만 호출자의 실행기에서 기다린다. 프로세스 생성·파이프의 스레드는 RPC가 소유한다.

## 3. 요청과 사건

1. handshake는 독립 CONTROL_PROTOCOL을 보낸다. 상대 판이 다르면 기대/실제 값을 가진 ProtocolFault::Version이고 이후 실행 요청을 쓰지 않는다. 악수 전/실패 뒤에 실행을 허용하지 않는다. 악수의 엔진 이름·판·대상은 받은 값이며 Job 확인을 덧붙이지 않는다.
2. Reply는 `'static` future다. 응답 대기 동안 EngineControl을 빌리지 않으므로 모델이 심장박동/정지를 보낼 수 있다. 요청을 받은 뒤 future를 버리는 것은 취소/재전송 허가가 아니다. RPC의 미결 요청 한도가 계속 적용된다.
3. Started는 실행 폴더가 생겼다는 뜻이다. 사전 점검 거부도 Started 뒤 종료 2의 Finished가 온다. NotStarted는 기록/입력 사본을 쓰지 않았으며 reason(종류와 자료)와 엔진의 한국어 message를 함께 받는다. `usage`와 `load`에는 같은 글의 영어와 한국어 `words`(전송 `reason {en, ko}`, FX-CLI3)도 있다. message와 words를 분석하여 논리를 정하지 않는다.
4. 쓰기 대기에 들어간 start의 유효한 답을 받기 전에 연결/프로토콜을 잃으면 OutcomeUnknown이다. 쓰기 전 거절만 ClientError로 준다. 모르는 시작 답을 성공이나 NotStarted로 대신하지 않는다. 결과 불명 뒤에는 **다시 보내지 않는다**. 엔진 자동 재기동도 없다.
5. stop은 urgent 요청이다. StopRequested는 요청을 받았다는 답이고 멈춤 완료/안전 상태가 아니다. 실행의 끝은 credit 밖 Finished 하나다. 실행 id와 target을 확인하며 잘못된 실행의 답/알림은 원문을 가진 ProtocolFault다.
6. 진행은 지금 틀의 더미이며 들어감/나감 사건 전부가 아니다. 엔진이 credit 1 아래에서 최신 위치로 합친다. ControlEvents::next_event가 Progress를 호출자에게 넘길 때 그 실행에 credit 하나를 돌려준다. 호출자가 따로 credit을 보내는 표면은 없다. 읽지 않는 소비자는 진행을 무한히 쌓지 못한다. credit을 쓰지 못한 원인은 숨기지 않고 제어의 끝으로 드러낸다. 쓰는 쪽이 끝나 쓰지 못한 credit은 이미 받은 줄을 모두 넘긴 뒤의 끝이다(아래 「FX-CREDIT」).
7. heartbeat는 호출할 때마다 flow 알림 한 줄을 쓰며 답을 기다리지 않는다(Reply는 쓰기 영수증이다). 모델의 포그라운드 실행기가 500 ms 주기로 부른다. 엔진 한도 3,000 ms와 값의 근거는 wire 25절 한 곳이다. 자체 타이머로 UI 정지를 감추지 않는다.
8. 엔진의 끝을 이유와 함께 Ended **하나**로 주고 그 뒤 next_event는 None이다. 종료 이유가 빈 성공으로 사라지지 않는다. Stderr와 손실량은 RPC가 준 바이트/관측 그대로이며 invalid UTF-8을 다른 글자로 바꾸지 않는다. 진단은 프로토콜 본문이나 판정이 아니다.

읽기/보내기 오류의 분류는 enum 값이고 Display는 없다. 엔진의 Remote 메시지는 받은 한국어 글 그대로, 프로토콜 문제는 원문/미지 필드와 함께 모델에 전달한다. 화면은 고정 UX 상태 문구와 원인을 함께 보인다.

## 4. 모델이 가정하면 안 되는 것

- Started가 통과이거나 진행이 모든 범위/회차마다 온다는 것. 진행은 합쳐지며 판정을 싣지 않는다.
- 결과가 제어 알림에서 온다는 것. Finished 뒤 run_store로 기록을 읽고 접는다. exit_code/complete 알림도 기록 읽기의 대용이 아니다.
- 제어를 잃으면 장비가 안전하다는 것, 실행이 자동으로 다시 시작되거나 시작 요청을 재전송해도 된다는 것.
- 신뢰 기록 없는 팩이 허용됐다는 것, 고정 없는 사용자 팩이 고려됐다는 것, std가 언제나 product라는 것. 기대 바이트가 다르면 product_unverified다. 클라이언트는 이런 결정을 대신하지 않는다(N 계획 8절).
- 렌더에서 이 입구들을 호출해도 된다는 것. 모델은 실행기에서 기다리고 불변 Arc 스냅샷을 뷰에 준다.

## 5. 구현에서 정한 읽기와 검증

S3-N4c가 모든 입구의 본문을 채우고 단계 오류 갈래를 지웠다. 요청은 메서드를 부를 때 RPC 쓰기 대기에 넣는다. 반환한 future만 기다릴 때까지 송신을 미루지 않는다. 악수·시작의 답 처리는 공유 future 하나이며, 호출자가 그 future를 버렸어도 사건을 꺼내는 경로에서 같은 답을 처리한다. 두 실행기가 동시에 기다려도 답을 두 번 적용하지 않는다. 이 공유는 새 사건 펌프나 스레드를 만들지 않는다. 소유자를 놓으면 EOF를 주고 내부 공유 future의 보유를 풀어 순환 소유를 남기지 않는다.

악수 전, 같은 악수의 재요청, 동시 두 시작, 알지 못하는 실행의 stop, 명시적으로 닫은 뒤 요청은 쓰기 전 NotReady다. 악수의 모르는 대상과 받은 몸의 미지 멤버는 원문을 둔 프로토콜 끝이다. 시작 뒤의 모르는 status·target·추가 멤버도 결과 불명이다. 유효한 제어 오류 답은 Remote 그대로이며, 모르는 not_started의 거부 kind·data도 원문 그대로다. 이들은 오류 글을 분석해 다른 시작 결과로 바뀌지 않는다. 로컬 부호화 거부는 아직 JSON이 없으므로 Body 오류의 raw가 빈 문자열이며, 받은 몸 오류의 raw는 받은 봉투 전체다.

활성 실행은 Started의 run·target·directory로 확인한다. Finished의 폴더도 시작과 같아야 하고 Finished를 받은 뒤 같은 실행의 추가 알림은 거부한다. credit의 쓰기 거부·실패는 Ended의 전송 원인이다. 쓰는 쪽이 끝나 거부·실패한 것이면 그 Ended는 이미 받은 줄 뒤에 온다(「FX-CREDIT」). 진단 바이트와 손실량은 RPC 값을 그대로 전달한다. 상태 잠금의 poison은 원인을 가진 전송 끝으로 드러내며 정상 상태로 재사용하지 않는다.

시험은 통합 대상 하나 아래 있다. 프로세스 시험은 testkit 감독기 안에서만 돈다. `replay::every_hand_transcript_matches_the_actual_client_journal`은 손 대화록 다섯의 송신 줄을 가린 뒤 전부 비교한다. 대화록은 마지막 shutdown 답 뒤 EOF를 기대하므로 시험 재생 배치에는 끝 지시 `! exit 0`을 붙인다. 원래 손 대화록 바이트는 바꾸지 않는다.

| 시험 | 확인 |
|---|---|
| invalid_paths_fail_without_a_fallback_executable | 빈·상대·없는 경로의 실제 띄우기 오류, 파일 부작용 없음 |
| every_hand_transcript_matches_the_actual_client_journal | 악수, 시작됨, 거부 원문, 정적 거절 종료, 정지 접수와 끝, 정확한 credit와 송신 바이트 |
| lost_start_is_unknown_and_lost_engine_is_one_event_without_retry | 결과 불명과 엔진 끝 하나, 자동 재시작·시작 재송신 없음 |
| heartbeat_is_only_explicit_and_does_not_borrow_an_outstanding_reply | 세 번 부르면 세 줄, 정지 답과 독립된 future, 숨은 심장박동 없음 |
| abandoned_reply_is_processed_by_events_and_progress_credit_is_not_automatic | 버린 시작 future의 처리, 사건 소비 전 credit 없음, 소비마다 하나 |
| close_and_owner_drop_deliver_eof_and_never_kill_or_restart | 반복 close·drop의 EOF, 부분 poll 뒤 소유 순환 없음 |
| failed_handshakes_keep_the_cause_and_write_no_later_request | 판·대상·몸·미지 멤버 거절, 그 뒤 송신 없음 |
| unknown_start_answers_are_unknown_but_remote_and_unknown_refusal_data_are_retained | 모르는 시작 답과 유효한 오류·거부 자료를 구분 |
| mismatched_and_out_of_order_events_end_once_with_the_original_line | run·target·폴더 불일치, 중복 Finished, 잘못된 방향, 요청·미지 id·비JSON 원문 |
| a_protocol_fault_wakes_an_outstanding_start_as_unknown | 사건 경로의 오류가 대기 중 시작 future에도 같은 끝을 전달 |
| local_encoding_refusal_sends_nothing_and_dropped_events_do_not_kill_the_engine | 로컬 거절의 송신 없음, Events를 놓은 뒤에도 shutdown 답 수신 |
| diagnostic_bytes_are_separate_from_protocol_and_the_terminal_event | stderr 바이트는 프로토콜 답과 별도이며 끝 원인은 보존 |

잘못된 상대의 손 줄은 `fixtures/s3/control/client_faults.lines`다. 실제 hbs.exe engine·기록 바이트 통합은 N4e이고, 이 시험은 실장비 안전 검증이 아니다. 의존성·매니페스트·lock·정책 변경은 없다.

### 33d의 관찰 — 제어 EOF와 프로세스 종료 (판정 53)

`EngineControl::process_exit(&self) -> Reply<Option<i64>>`는 rpc 감독기가 그 자식의 OS 종료 상태를 얻을 때 해결되는 독립된 future다. `Some(code)`는 OS가 돌려준 종료 코드다. 수치가 없는 상태와 감독 오류도 각각 보존한다. 제어 통로의 `ClientEvent::Ended`와 순서나 동시성을 가정하지 않는다. EOF만 왔으면 종료 확인은 대기 중이다. 정상 끝내기 호출과 EOF 순서, 마지막 응답을 받는 규칙은 기존 33d를 따른다. 관찰을 취소하거나 손잡이를 버려도 Cooperative 엔진에 종료를 명령하지 않는다.

`EngineControl::control_end()`는 프로세스 reap·진단 파이프 배수와 독립해 제어 통로의 첫 끝 원인을 알린다. 이 관찰은 쌓여 있는 진행이나 진단을 소비하지 않는다. 모델은 통로 끝을 표시한 뒤에도 기존 사건 소비자에서 앞선 마지막 응답을 받는다.

시작을 보낸 뒤 엔진이 `outcome_unknown`(102)으로 답하면 원문 오류 객체를 보존한 `StartOutcome::OutcomeUnknown`으로 끝난다. 다시 시작을 보내지 않는다. 사건 통로가 끝났으나 RPC도 원인을 관측하지 못했으면 끝 원인은 `EngineEnd::Unknown`이다.

## 계약 37 벤치 제어

BenchControl은 후보 조회, 사전 점검, 연결, 무장, 유지, 안전 요청, 안전화 후 닫기, 허가 발급을 각각 한 번 보낸다. 안전과 닫기는 urgent, 나머지는 normal이다. 반환된 future가 기다리는 동안에도 다른 레인의 요청을 보낼 수 있다. 오류 몸, 프로토콜 원문과 통로 종료를 보존한다. 시작 요청 대상은 같은 연결의 악수가 실제로 선언한 대상에 한한다.

`EngineControl::handshake`는 묶음 C의 동결 요청을 쓰고, `handshake_bench`는 4단계의 선택 멤버를 보낸다. Station은 벤치 제어를 요청한다. 두 호출은 같은 연결에서 한 번만 초기화를 시도하며, 받은 대상 목록이 이후 제어 가능 범위를 정한다.

`final_stderr_loss`는 사건 스트림을 끝까지 소비한 호출자가 프로세스와 파이프 회수 뒤의 누적 stderr 유실을 관찰하는 경로다. 낱개 누락 사건에 다시 더하지 않는다.

### FX-SAFE · 연결 없이 안전 상태로 (판정 96 물결 3, FR-GAP-12)

`BenchControl::recover(&BenchRecovery) -> Reply<RecoveryReport>`는 `bench.recover`(`hbs_wire.md` 29.1)를 Urgent 칸으로 한 번 보낸다. 세대를 싣지 않고 연결이 없어도 된다. 벤치 제어를 협상하지 않은 연결에서는 보내지 않고 `NotReady`다. 엔진의 답을 그대로 주고, 오류 답은 `Remote`, 답 전에 통로가 끝나면 `Ended`다. 결과 불명 뒤에 다시 보내지 않는다. 다시 내보내는 wire 타입: `BenchRecovery`, `RecoveryReport`, `RecoveredChannel`, `RecoveredBus`, `RecoveryFault`, `ErrorReason`, 그리고 `Remote`가 싣는 `ErrorObject`, `ErrorData`, `ErrorKind`(`ControlErrorKind`로). 시험: `tests/bench`의 `a_recovery_is_sent_once_and_its_answer_or_its_loss_is_kept`(`fixtures/s9/safe/`의 손 대화록 둘, 시뮬레이션만 협상한 연결).

## 5단계 연결과 사건

`start_debug`가 수락된 실행만 디버그 관찰을 받는다. `debug_control`은 현재 실행과 마지막 관찰 토큰을 사용한다. 수신한 run·target이 시작 답과 다르거나 token이 이전과 같거나 작으면 원문을 가진 프로토콜 오류로 세션이 끝난다. 디버그 없이 시작한 실행에 들어온 디버그 통지도 같은 오류다.

`observe`는 현재 벤치의 모니터 구독을 요청한다. 모니터 통지는 벤치 대상을 수락한 연결에서 양의 세션 번호와 순번을 가져야 한다. 소비한 순번은 `bench.monitor_credit`으로 돌려준다. `manual`은 표시한 세션·판과 유휴 폴더 또는 정지 토큰을 전하며, `manage_pack`은 검사 때 본 팩 내용과 확인 정보를 전한다. 오류와 결과는 엔진이 준 종류와 원문을 보존한다.

동시 벤치 요청의 응답 순서는 보장하지 않는다. 호출자는 요청 id로 답을 대응한다. EngineEnd와 ClientError의 detail_in(Language)은 알려진 원인을 양 언어로 설명하고 엔진이 준 원문을 구별한다. 기본 언어는 없다: 한국어를 고르던 `EngineEnd::detail()`, `ClientError::detail()`, `bench_reason(raw)`를 지웠고(S7-LANG4, ACC-7.5), 화면은 `detail_in(Language)`와 `bench_reason_in(BenchLabels, raw)`에 자기 창의 언어를 준다. 띄우기와 통로의 원인(`Launch`, `Transport`)은 작업 이름과 시스템의 글 그대로라 두 언어에서 같다.

### FX-SIMMON · 시뮬레이션 실행의 모니터 (FR 판정 97)

- **구독.** `StartRequest::monitor`(`Some(true)`)가 그 실행의 모니터를 구독한다(`start`와 `start_debug`의 `start`). 시작 답 `Started`부터 그 실행의 `run.finished`까지 그 실행의 `run.monitor`를 받는다.
- **사건.** 실행의 배치도 `ClientEvent::Monitor(Arc<MonitorUpdate>)`이고, 누구의 것인지는 `MonitorUpdate::session`(`MonitorSession::Bench(n)` 또는 `Run(id)`, 다시 내보낸다)이 말한다. `run.monitor`는 구독한 시작의 실행 중에, 그 실행의 id와 양의 순번일 때만 받는다. 그 밖(구독하지 않은 시작, 다른 실행, 끝난 뒤, 순번 0)은 원문을 가진 프로토콜 끝이다. `bench.monitor`는 앞과 같이 벤치 대상을 받아들인 연결에서 양의 연결 세대(`Bench(n)`, n > 0)여야 한다.
- **확인.** `next_event`가 배치를 넘길 때 그 배치의 세션으로 확인 하나를 돌려준다: 벤치는 `bench.monitor_credit`(`session`), 실행은 `run.monitor_credit`(`run`). 호출자가 따로 보내는 표면은 없다.
- **시험.** `tests/run_monitor`: 손 대화록 `fixtures/s9/sim_monitor/run-monitor.transcript`의 재생 상대로 배치 다섯이 차례로 호출자에게 가고 보낸 줄(확인 포함)이 대화록의 줄과 같음, 구독하지 않은 시작의 배치는 원문을 가진 프로토콜 끝이고 확인을 보내지 않음.

### FX-LIVE · 멈춤의 들여다보기 (FR-GAP-5, FR-UXB-1)

- **요청.** `DebugStart::inspect`(`Some(true)`)가 멈출 때마다의 들여다보기를 청한다(`hbs_wire.md`의 「FX-LIVE · 멈춤의 들여다보기」). 클라이언트는 이 멤버를 해석하지 않고 wire가 부호화한다. `None`이면 시작의 바이트는 앞과 같다.
- **사건.** 들여다보기는 `ClientEvent::Debug(Arc<DebugChanged>)`의 `DebugChanged::inspection`으로 그대로 간다. 청한 시작의 실행에서만 받는다: 청하지 않은 시작의 관찰에 들여다보기가 있으면 원문을 가진 프로토콜 끝이다(`Unexpected`). 멈춤이 아닌 관찰의 들여다보기는 wire가 읽기에서 거절한다. 다시 내보내는 wire 타입: `Inspection`, `HeldEntry`, `HeldKind`, `HeldBy`, `TargetEntry`, `ObserverEntry`, `ObserverMode`, `INSPECTION_ENTRIES_MAX`, `DebugInspection`.
- **같은 멈춤의 들여다보기 다시(수정 회차 1의 F2).** `run.debug_inspection`은 새 사건 `ClientEvent::Inspection(Arc<DebugInspection>)`(`run`, `token`, `inspection`)으로 간다. 받는 것은 다음이 모두 맞을 때뿐이다:
  - 디버그 시작이 `inspect`를 청했고, 그 실행이 활성 실행이다(`run`이 같다).
  - 토큰이 클라이언트가 지금 쥔 디버그 토큰(마지막 `run.debug_changed`의 것)과 같고, 그 관찰이 멈춤이었다(`DebugState::is_halt`).
  - 관측자에 구간 시작이 있으면 그 멈춤의 관찰에 시계가 있었다.

  그 밖(청하지 않은 시작, 더 작거나 아직 보지 못한 토큰, 멈춤이 아닌 토큰)은 원문을 가진 프로토콜 끝이다(`Unexpected`). 클라이언트의 디버그 토큰은 바뀌지 않는다: 같은 토큰의 `run.debug_control`은 그대로 보낼 수 있고, `run.debug_changed`의 토큰 규칙(같거나 작은 토큰은 프로토콜 끝)도 그대로다. 멈춤의 상태는 `run.finished`와 새 시작이 지운다.
- **시험.** `tests/live`: 손 대화록 `fixtures/s9/live/inspection.transcript`의 재생 상대로 청한 시작의 실패 멈춤이 보유 둘(줄 8·9), watch 하나, 타깃 없음과 함께 호출자에게 가고 정지가 그 토큰으로 가며 보낸 줄이 대화록의 줄과 같음, `inspect`를 뺀 시작의 같은 관찰은 원문을 가진 프로토콜 끝. 손 대화록 `fixtures/s9/live/manual.transcript`(벤치)로 멈춤의 수동 호출 뒤 같은 토큰의 들여다보기 둘(쌍이 빠짐, 타깃의 상태와 원천 `bench`)이 호출자에게 가고 그 토큰의 계속이 받아들여지며 보낸 줄이 대화록의 줄과 같음. 앞 토큰·아직 보지 못한 토큰·청하지 않은 시작·멈춤이 아닌 토큰의 다시 보냄은 원문을 가진 프로토콜 끝.

### FX-ASK2 · 사람의 물음과 답 (ADR 0043)

- **사건.** `run.person_asked`는 `ClientEvent::Person(Arc<PersonAsked>)`, `run.person_ended`는 `ClientEvent::PersonEnded(PersonEnded)`로 간다(`hbs_wire.md` 25.1.2절). 받는 것은 활성 실행의 것이고, 물음은 열린 물음이 없을 때 지난 토큰보다 큰 토큰으로만, 끝은 열린 물음의 토큰으로만 온다. 열린 물음이 남은 `run.finished`, 그 밖의 차례는 원문을 가진 프로토콜 끝이다(`Unexpected`). 시작의 답과 `run.finished`가 물음의 상태를 지운다. 다시 내보내는 wire 타입: `PersonAsked`, `PersonAnswer`, `PersonEnded`, `PersonLine`, `PersonReply`.
- **요청.** `EngineControl::answer_person(PersonAnswer) -> Reply<StopRequested>`는 열린 물음의 토큰과 활성 실행의 답만 보낸다(그 밖은 보내지 않고 `NotReady`). 답이 그 줄에 맞는지는 엔진이 본다. 접수 답은 엔진이 답을 받았다는 것이고, 물음의 끝은 사건으로 온다. 클라이언트는 한계를 재지 않는다(타이머가 없다): 재는 것은 모델이다(`hbs_runs.md`).
- **끝난 물음에 간 답(FX-ASK3 F1, C2).** 벤치에서 한계에 닿은 뒤 엔진에 닿은 답은 엔진이 받지 않고 `person_answer_late`로 거부한다(`hbs_wire.md` 25.1.2.1). 그래서 접수 답은 그 줄이 그 답으로 적혔다는 것이다. `ClientError::person_asking_ended()`는 `answer_person`의 거부가 답이 닿기 전에 그 물음이 끝났다고 말하는지다: 클라이언트가 이미 그 끝을 받아 보내지 않은 `NotReady`, 엔진의 `invalid_request`와 물음이 끝났다는 까닭(`PersonRefusal::asking_ended`: `no_person_asking`, `person_run_ended`, `person_answer_late`). 다른 종류의 같은 철자, 이 판이 모르는 까닭, 물음을 연 채 두는 까닭, 세션의 끝은 아니다. `ClientEvent::PersonEnded`의 `PersonEnded::answer`는 엔진 스스로 그 줄에 준 답이다(없으면 `None`). 클라이언트는 그것을 해석하지 않고 넘긴다.
- **시험(FX-ASK3).** `tests/person`의 `a_bench_answer_to_an_ended_asking_is_refused_as_its_end`(손 대화록 `fixtures/s9/operator/bench-person.transcript`의 재생 상대: 엔진이 먼저 끝낸 물음에 간 `timeout`의 `no_person_asking`, 끝의 `answer` `timeout`, 그 뒤의 답은 보내지 않는 `NotReady`, 늦은 `confirmed`의 `person_answer_late`, 셋 모두 `person_asking_ended`, 보낸 줄이 대화록의 줄과 같음), `the_refusals_that_end_an_asking_are_the_wire_tables`(손 값: 끝난 물음의 거부와 아닌 거부).
- **시험.** `tests/person`: 손 대화록 `fixtures/s9/operator/person.transcript`의 재생 상대로 물음 넷이 줄·글·한계·엔진 시각과 함께 호출자에게 가고, 열린 물음이 아닌 토큰의 답은 보내지 않으며, 끝이 다음 물음 전에 가고, 보낸 줄이 대화록의 줄과 같음. 열린 물음 위의 물음, 열린 물음이 아닌 끝, 열린 물음이 남은 `run.finished`, 지난 토큰을 다시 쓴 물음은 원문을 가진 프로토콜 끝.

### FX-START · 시작의 새 멤버 (판정 96 물결 3)

`StartRequest`(wire `Start`)의 새 멤버 `test_inputs`(파일마다의 실행 다이제스트), `images`(이미지 대체, 다시 내보내는 `ImageInput {name, path}`), `real_time`(실제 속도)은 `hbs_wire.md` 25.1.1절 그대로이고, `input_sha256`은 `Option`이 되었다(둘 중 하나). 클라이언트는 이 멤버를 해석하지 않고 wire가 부호화한다: 맞지 않는 조합(두 다이제스트, 개수가 다른 `test_inputs`, 벤치의 `real_time`)은 쓰기 전 부호화 거절이다. 사건과 credit은 그대로다.

- FX-START 보고가 본 것(전송 끝 뒤에 거절된 credit이 세션을 먼저 끝내 뒤에 온 `run.finished`가 호출자에게 가지 않음)은 아래 「FX-CREDIT」이 고쳤다.

### AI 조작 · 시작의 `requested_by` (계약 59, ADR 0045)

`StartRequest`(wire `Start`, 디버그 시작의 안쪽도)의 선택 멤버 `requested_by`(`hbs_wire.md`의 「시작한 쪽」, 타입 `hbs_record::started_by::StartedBy`)도 FX-START의 멤버처럼 클라이언트가 해석하지 않고 wire가 부호화한다. 앱은 AI 조작이 시작하는 실행에만 싣는다(`hbs_runs.md`의 「AI 조작: 시작한 쪽」). 멤버가 없는 시작의 바이트는 그대로다. 필드는 구현 꾸러미 AIC-R이 더했다(`StartRequest::requested_by: Option<Known<StartedBy>>`, 꼴과 읽기는 `hbs_wire.md`의 「시작한 쪽」). 이 크레이트의 코드는 바뀌지 않았다: `start`와 `start_debug`가 받은 몸을 그대로 부호화한다. 사건과 credit은 그대로다. 손 기준은 `fixtures/s10/control/agent-start.transcript`다. 시험: 그 대화록의 재생 상대로 모델의 시작이 보낸 줄을 견주는 `hbs_runs`의 `tests/runs/started_by.rs`, 몸의 바이트는 `hbs_wire`의 `tests/control/requested_by.rs`.

### FX-CREDIT · 전송 끝 뒤의 쓰기와 이미 받은 줄 (FX-START 보고 요청 1)

엔진이 실행을 스스로 끝내면(제어 상실) 남은 배치를 확인 없이 보내고 `run.finished`를 쓴 뒤 곧 끝난다(`hbs_cli.md` FX-SIMMON). 클라이언트가 그 배치를 넘기며 쓰는 credit은 쓰는 쪽이 이미 끝나 거부된다. 앞 판은 그 거부로 세션을 곧 끝내, RPC가 받아 둔 `run.finished`가 호출자에게 가지 않았고 모델의 끝 원인이 기록과 달랐다(`hbstudio`의 `run::stage_five` 제어 상실 시험이 흔들린 원인).

- **사건 통로 밖에서 본 전송의 끝.** 다음은 사건을 곧 끝내지 않는다.
  - credit 쓰기가 쓰는 쪽이 끝나 거부되거나 실패함: `Closed`(전송이 끝났거나 이 클라이언트가 입력을 닫음), `Write`(쓰기 실패).
  - 알림의 쓰기 영수증 실패(credit, 심장박동). 영수증은 쓰는 쪽의 끝으로만 실패한다.
  - 요청의 답을 전송과 함께 잃음(`NoResponse`).
  - 사건 통로의 `Fault`가 `Write`임(이 클라이언트의 쓰기 실패를 RPC가 사건으로도 알린 것).
- **받은 줄은 모두 간다.** 그런 끝 뒤에도 RPC가 이미 받은 줄(진행, 배치, 디버그 관찰, `run.finished`, 진단 바이트)은 받은 차례로 `next_event`가 호출자에게 준다. 그동안 걸려 있던 요청은 제 답이나 그 답의 잃음을 받는다. 사건 통로가 끝나면 `Ended` **하나**가 오고 그 뒤는 `None`이다.
- **끝 원인.** `Ended`의 원인은 처음 본 끝이다. 거부된 credit이 처음이면 그 거부(`Transport(Fault(Closed …))` 등)가 남는다. 그것이 실행의 끝 원인을 덮지 않을 뿐이다: 실행의 끝은 엔진이 보낸 `run.finished`다. 끝 사건을 받지 못했으면(엔진이 `run.finished` 전에 사라짐) 호출자가 받는 것은 그 전송의 끝이고, 실행의 끝을 지어내지 않는다.
- **다시 보내지 않는다.** 거부된 credit을 다시 쓰지 않는다. 끝을 본 뒤 넘기는 배치에는 credit을 쓰지 않는다. 끝을 본 뒤의 새 요청은 쓰기 전 `Ended`다(앞과 같다).
- **그대로 곧 끝나는 것.** 전송이 살아 있는데 칸이 차 거부된 credit(`QueueFull`), 프로토콜 끝, 원격 끝(`outcome_unknown`), 상태 잠금 poison, 그 밖의 사건 통로 `Fault`는 앞과 같이 곧 끝이다.
- **시험.** `tests/credit`(재생 상대, 사건으로 촉발):
  - `the_lines_an_ended_engine_wrote_reach_the_caller_though_their_credit_is_refused`(수용 기준 1): 손 대화록 `fixtures/s9/credit/end_after_batches.transcript`(진행, 배치 둘, `run.finished` 뒤 끝). 전송 끝(`control_end`)을 본 뒤에 사건을 꺼낸다. 넷이 모두 오고 `Ended`는 거부된 credit(`Closed`)이며 일지에 credit이 없다.
  - `the_lines_after_the_clients_own_close_reach_the_caller`: 같은 줄을 클라이언트가 입력을 닫은 뒤에 꺼낸다.
  - `a_reply_lost_with_the_transport_leaves_the_run_end_to_the_caller`: 정지의 답 없이 `run.finished`만 쓰고 끝나는 엔진. 정지는 전송 끝을 받고 `run.finished`는 호출자에게 간다.
  - `an_engine_gone_before_its_run_end_is_the_transports_end`(목표 2): `c_engine_lost.script`. 진행이 오고 끝은 전송의 끝이다.
  - 쓰기 실패(`Write`)의 두 길(영수증, 사건 통로의 `Fault`)은 상대가 끝난 순간과 RPC가 출력 끝을 읽는 순간의 차례를 사건으로 정할 수 없어 시험하지 않는다. 같은 규칙의 `Closed` 길이 위 시험이다.

## FR 수정 FX-CLI (판정 96)

- `bench_reason_in`은 이 판의 엔진이 내는 철자를 모두 낱말로 보인다(FR-FNB-9): `bench_connected`(연결됨), `safety_pending`(안전화 중), `stale_session`, `inputs_changed`, `digest_mismatch`, `reconnect_required`, `wiring_missing`, `wiring_duplicate`, `wired_device_missing`, `invalid_body`, `invalid_utf8`, `bench_request_refused`, `engine_refused`, `store_busy`, `store_format`, `machine_store_failed`, `link_failed`, `driver_exit_unknown`, `driver_still_running`(`Unavailable (<이유>)` / `쓸 수 없음(<이유>)`). 표에 없는 철자만 「이 버전이 모르는 값」이다.
- `ClientError::detail_in(lang)`은 오류 답의 `data.reason`(`hbs_wire.md`)이 있으면 그 언어의 글을 ` · Reason · <글>` / ` · 이유 · <글>`로 덧붙인다(FR-FNB-3).

## FR 수정 FX-CLI3 (묶음 C의 더하기)

- `StartOutcome::NotStarted`의 `NotStarted::words`는 엔진이 실은 두 언어의 글을 그대로 지닌다(FX-CLI3, `hbs_wire.md`의 「FR 수정 FX-CLI3」). 이 크레이트는 그 글을 고르거나 고치지 않는다. 화면이 창의 언어의 글을 고른다. 시험: `replay::a_refused_start_gives_the_caller_the_engines_words_in_both_languages`.

## 꾸러미 FU3-ENG: 엔진의 끝 코드와 앱의 닫기, 전송 고장의 글

- **엔진의 끝 코드(주도 세션의 판정 J73).** `EngineControl::process_exit`가 주는 엔진의 OS 끝 코드는 `hbs_cli.md` 22.5절의 「엔진 모드의 종료 코드」 표다. 이 크레이트는 그 코드를 해석하지 않고 그대로 준다. 실행이나 열린 벤치 연결이 있을 때 입력을 닫거나 심장박동이 끊기면 엔진은 2로 끝나고(그 실행의 끝 상태가 확인되지 않았으면 4), 앞에는 0이었다.
- **앱의 정상 닫기는 0이다.** 앱이 엔진 세션을 끝내는 길은 `hbs_station`의 `Station`에 있다(FU3-ENG F7: 앞의 이 글은 실행 모델 `hbs_runs`가 입력을 닫는다고 했으나 그런 닫기는 없다).
  - 세션의 끝: 실행 화면(`hbs_view_run`의 `launch.rs`)은 제 실행이 끝나면 `Station::end_session`을 부른다. 그것이 심장박동을 멈추고 `engine.shutdown`을 보내며, 답 뒤에 입력을 닫는다(`EngineControl::close`). 벤치는 그 앞에 `bench.close`이고 `hbstudio`의 창 닫기도 같다.
  - 버린 세션: `Station::abandon_session`, 클라이언트 오류 뒤, `Station`의 `Drop`은 입력만 닫는다.
  - 어느 길이든 실행의 `run.finished` 뒤라면 엔진은 쥔 것이 없어 0으로 끝나고 station의 `SessionEnd::Exited { code: 0 }`이다. 실행 중에 앱이 입력을 닫으면(창을 닫아 버리는 것 같은) 엔진의 2가 `종료 코드 2`로 보인다. 그 실행이 실제로 끊겼기 때문이다.
- **시험.** `tests/real`의 `the_apps_close_after_a_run_ends_the_real_engine_with_0`(실제 `hbs.exe engine`과 `hbs-sim.exe`: 실행의 끝 뒤 세션의 끝 길인 `engine.shutdown`과 `close`도, 버린 세션의 길인 `close`만도 0)과 `real_debug_eof_while_held_records_loss_and_end_state_before_process_exit`(멈춘 디버그 실행 중의 `close`는 2, 끝 상태는 확인됨). shutdown 뒤의 0은 `process_status_after_control_eof_is_the_actual_replay_exit`(재생 상대)와 `tests/bench`가 앞처럼 본다.
- **`ProtocolFault::Body`의 글(FU-LANG 남은 것 4).** 받은 몸을 코덱이 읽지 못한 고장의 글은 코덱의 그 언어 글(`WireError::message_in(lang)`, `hbs_wire.md`의 「꾸러미 FU-LANG」) 뒤에 받은 줄이다: `<코덱의 글> · <받은 줄>`. 앞에는 이 크레이트가 갈래마다 자기 두 언어 글을 지었고 그 글이 `WireError::message_in`의 것과 달랐다(`Missing field · <필드>` / `필수 필드 없음 · <필드>` 같은 것). 이제 같은 고장의 글을 짓는 곳은 `hbs_wire` 하나다. 그래서 글이 바뀌었다: `Missing member: <필드>` / `멤버가 없다: <필드>`, `Duplicate key: <키>` / `같은 키가 둘이다: <키>`, `Invalid member type: <필드>` / `멤버의 꼴이 다르다: <필드>`, `Expected a JSON object` / `JSON 객체가 아니다`, `Unsupported value: <세부>` / `쓸 수 없는 값: <세부>`(앞에는 세부만). 시험: `tests/protocol/messages.rs`의 `a_body_fault_is_said_in_the_codecs_words_of_that_fault`.
- **전송의 끝과 고장의 글(FU3-ENG F4).** `EngineEnd::Transport`의 `detail_in`과 `ClientError`의 `Launch`·`Transport`는 `hbs_rpc`가 짓는 글을 쓴다(`EndReason::said(lang.labels())`, `Error::said()`, `hbs_rpc.md`의 「사람이 읽는 글」). 앞에는 이 크레이트가 같은 글(`rpc_detail`과 끝 사유의 두 언어 글)을 따로 지었고, `hbs_link`와 `hbs_cli`의 콘솔이 같은 사실을 다른 낱말로 지었다. 글은 앞과 같다: `Standard output closed` / `표준 출력이 닫힘` 들, `<작업> · <세부>[ · <경로>][ · <발췌>]`(UTF-8이 아닌 발췌는 바이트마다 ` <16진>`). 예기치 않게 버린 제어 사건의 오류 세부(`events.rs`)도 그 셈의 `Debug` 꼴이 아니라 `DropCount::said`의 영어 글이다. 시험: `hbs_rpc`의 `said::tests`, 이 크레이트의 `tests/protocol/messages.rs`.
- **시험의 심장박동(FU3-ENG F3).** `tests/real`의 실제 엔진 시험은 앱의 주기(`HEARTBEAT_INTERVAL_MS`)마다 심장박동을 제때 보낸다(`Lease`): 진행과 디버그 보고가 이어져도, 시작과 디버그 조작의 답을 기다리는 동안에도. 앞에는 사건 없는 0.5 s가 지나야 보내, 사건이 이어지면 3 s 임대가 끝날 수 있었다.
  - 뒤에 바뀜(꾸러미 FU3-FIX-C, 독립 리뷰 C-F6): 디버그 시작의 답(`Started`)도 임대를 지키며 기다린다. 디버그 사이클 시험 셋의 도우미 `begin_cycle_debug`가 그 답을 `Lease::answered`로 기다리고, 그 임대를 시험에 넘긴다. 앞에는 그 답을 심장박동 없이 기다렸고, 시험은 그 뒤에 새 임대를 열어 첫 심장박동을 0.5 s 뒤에 보냈다. 그 사이가 부하로 3 s를 넘으면 `heartbeat_expired`로 끊길 수 있었다.

## 꾸러미 FU3-FIX-E: 엔진이 쓴 글의 자리 (판정 J91)

- **판정.** `hbs.exe`는 제품이다. 그래서 엔진이 쓴 글(시작 거부의 `message`·`words`·`detail`, 오류 답의 `message`·`detail`·`reason`, 엔진이 보낸 줄, 전송 고장이 옮긴 바이트)도 호스트가 지은 글이고, AI 조작의 글에 실릴 때 계약 59 7절의 「글의 자리」를 따른다(「엔진이 쓴 글」). 사람의 화면은 쓴 그대로다. 전송 필드와 바이트는 그대로다.
- **표면.**

```rust
#[derive(Clone, Copy)]
pub enum Places<'a> { Written, Shown(&'a dyn Fn(&Path) -> String) }
impl Places<'_> {
    pub fn path(&self, path: &Path) -> String;               // 값으로 지닌 자리
    pub fn engine<'t>(&self, words: &'t str) -> Cow<'t, str>; // 엔진의 글: Written이면 그대로
}
pub fn engine_words_with_paths(words: &str, show: &dyn Fn(&Path) -> String) -> String;
impl EngineEnd   { pub fn detail_with(&self, lang: Language, places: Places<'_>) -> String; }
impl ClientError { pub fn detail_with(&self, lang: Language, places: Places<'_>) -> String; }
```

- **글 속의 자리.** 전송은 엔진의 글을 글로만 싣고 그 자리를 값으로 싣지 않는다. 그래서 `engine_words_with_paths`가 그 글에서 아래 꼴의 절대 호스트 경로를 찾아 `show`의 이름으로 바꾼다. 모든 꼴을 찾지는 않는다(아래 「찾지 않는 꼴」).
  - 찾는 꼴: 그대로 쓴 것(`C:\…`, `C:/…`, `\\?\C:\…`, `\\?\UNC\…`, `\\.\…`, `\\server\share\…`)과 따옴표 글이 쓴 것(값의 `Debug` 꼴과 JSON 줄: `C:\\…`, `\\\\?\\C:\\…`처럼 역슬래시가 겹치고 `\u{…}`·`\uXXXX` 문자 부호가 이름의 글자다).
  - 시작: 드라이브 경로는 앞 글자가 ASCII 글자나 숫자가 아닐 때, 역슬래시 둘로 여는 경로는 앞 글자가 이름의 글자(글자, 숫자, `.`, `_`, `-`, `/`, `\`)가 아닐 때다. 상대 경로, 시각(`12:30`), 웹 주소, 따옴표 글의 다른 이스케이프는 경로가 아니다.
  - 끝: Windows 이름이 지닐 수 없는 글자(`"`, `<`, `>`, `|`, `*`, `?`, `:`, 제어 글자), 같은 꼴의 다른 경로의 시작, 경로가 열지 않은 닫는 괄호, 글의 끝 앞이다. 따옴표 글에서는 역슬래시 쌍이나 문자 부호가 아닌 이스케이프(`\"`, `\n`) 앞에서도 끝난다. 끝의 공백·마침표·쉼표·쌍반점은 글의 것이다(Windows 이름은 공백과 마침표로 끝나지 않는다).
  - 끝을 가를 수 없으면(이름 뒤에 쌍점 없이 낱말이 이어짐) 그 낱말까지 자리 하나로 이름 짓는다: 찾은 경로의 조각은 글에 남지 않는다. 그 대신 그 낱말이 자리 이름에 묻힌다. 프로젝트 밖의 경로면 그 뒤의 실패 낱말이 역할 이름에 묻혀 남지 않는다(예: `hbs: <밖의 경로> · profile chain exceeds 8 layers`는 `hbs: 실행 입력`). 고치지 않은 한계다(판정 J94의 E-F2, 계약 59 7절의 「묻히는 낱말」).
  - 찾지 않는 꼴(판정 J94의 E-F1). 이 꼴은 경로의 전부나 꼬리가 남는다. 앞 글자가 ASCII 글자나 숫자인 드라이브 경로(`x86C:\…`). ASCII 글자나 숫자로 시작하지 않는 서버 이름의 공유. 드라이브 없는 경로(뿌리 상대 `\…`, NT 이름 `\??\…`, 앞이 잘린 꼬리). `Debug` 꼴 이름 안의 짝 없는 대리 부호(`\u{d800}`, 글자로 풀리지 않아 그 앞에서 끝난다). 열지 않은 닫는 괄호가 든 폴더 이름(그 괄호 앞에서 끝난다). 그대로 쓴 글의 겹친 구분자(드라이브 바로 뒤의 `\\`는 따옴표 글의 꼴로 읽혀, 그 뒤의 홑 역슬래시 앞에서 끝난다).
  - 지금 엔진이 그 꼴을 짓지 않는 근거(코드로 확인, `hbs_cli`의 `engine_control.rs`의 `refusal`·`refusal_words`, `text.rs`·`load_text.rs`의 글, `hbs_machine_store`의 `StoreError`). 엔진과 그 의존은 경로를 `Path::display()`나 값의 `Debug` 꼴로 쓰고, 그 앞은 글의 시작, 공백, `(`, `"`, `: `다. 엔진의 경로는 앱이 보낸 JSON 글(늘 유니코드), `std::path::absolute`(드라이브를 붙이고 겹친 구분자를 모은다), 핸들의 최종 이름(`\\?\C:\…`)에서 오고 NT 이름을 짓지 않는다. 짝 없는 대리 부호는 디스크의 유니코드가 아닌 이름(팩 폴더, 프로젝트 위의 폴더)에서만, 열지 않은 닫는 괄호와 글자·숫자가 아닌 첫 글자의 서버 이름은 사용자가 지은 폴더와 공유의 이름에서만 온다.
  - 따옴표 글 안에 넣는 이름은 그 글의 철자로 쓴다(역슬래시와 따옴표를 이스케이프).
- **값으로 지닌 자리.** `ClientError::Launch`·`Transport`와 `EngineEnd::Transport(Fault)`의 경로는 `hbs_rpc::Error::said_with_paths`로 값으로 짓고, 그 오류가 옮긴 엔진의 바이트만 글 속에서 찾는다. 오류 답(`Remote`)은 `message`(종류의 철자가 아니면), `detail`, `reason`의 그 언어 글이 엔진의 글이다. 프로토콜 고장은 받은 줄이다.
- **사람의 화면.** `detail_in(lang)`은 `detail_with(lang, Places::Written)`이고 앞과 같은 글이다. `Places::Written`은 아무것도 바꾸지 않는다.
- **시험.** `tests/protocol/places.rs`(단위): `each_form_of_a_host_path_in_the_engines_words_is_named_whole`(진단 줄, `Debug` 꼴, 최종 이름, JSON 줄, 공유, 괄호 안, 여럿, 문자 부호), `words_without_a_host_path_stay_as_they_are`, `a_path_followed_by_words_is_named_with_them`, `a_place_in_a_quoted_path_is_spelled_as_the_string_spells_it`, `written_words_are_the_engines_own`. `tests/protocol/messages.rs`의 `the_host_locations_in_an_end_or_an_error_are_named_by_their_places`(오류 답, 프로토콜 고장의 줄, 전송 고장의 경로와 바이트: 자리로 짓고 화면은 그대로).

## UXR-L1 · 두 언어의 글 (꾸러미 UXR-L1, ADR 0070)

- **코드는 바뀌지 않았다.** 사람의 글(`detail_in`, `detail_with`)은 이미 두 언어다. 이 크레이트는 꾸러미의 크레이트(`hbs_cli`의 `tests/language_sources/`의 `PAIRED`)라서 그 시험이 한국어 글의 규칙과 금지 꼴을 본다.
- **영어로 남는 글.** 이 크레이트가 남의 타입에 싣는 글은 영어 하나다: `hbs_rpc::Error`의 `detail`(`absolute executable path with a parent required`, `state lock was poisoned; control is unusable`)과 `hbs_wire::WireError::Unencodable`의 `detail`(`target was not accepted in the handshake`). 그 타입은 이름 붙은 한계의 크레이트(`hbs_rpc`, `hbs_wire`)의 것이고 글 하나를 싣는다(`ux.md` 13.1과 13.4).
- **옛 표지.** 꾸러미 UXR-L2가 바꿨다(아래 「UXR-L2」).

## UXR-L2 · 엔진의 글에 한 표지 (꾸러미 UXR-L2, ADR 0070)

- **오류 답의 글.** `detail_in`·`detail_with`이 짓는 엔진 오류 답의 글은 엔진 쪽의 산문(`ux.md` 13.1의 이름 붙은 한계)을 표지 한 꼴 뒤에 싣는다. 표지는 `hbs_schema::language::RawSource::Engine`에서 읽는다: `Code <code> · <종류> · Engine raw text: <엔진 글> · Engine raw text: <세부> · Reason · <호스트의 이유>` / `코드 <code> · <종류> · 엔진 원문: <엔진 글> · 엔진 원문: <세부> · 이유 · <호스트의 이유>`. 앞에는 `Engine text · <엔진 글>` / `엔진 원문 · <엔진 글>`과 `Engine detail · <세부>` / `엔진 세부 원문 · <세부>`였다. 글이 종류의 철자와 같으면 앞처럼 엔진 글을 싣지 않는다. 세부가 없으면 그 조각이 없다.
- **시험.** `tests/protocol/messages.rs`의 글 견줌이 새 꼴이다. `hbs_cli`의 `tests/language_sources/`의 `no_old_raw_marker_stands_in_product_code`가 옛 꼴과 리터럴에 친 표지를 찾는다(`BANNED_PINNED`의 이 파일 줄은 지웠다).

## 계약 변경 UXR-C4 · 새 멤버와 허가 요청 (ADR 0072)

전송의 꼴은 `hbs_wire.md`의 「UXR-C4」다. 이 크레이트는 그 몸을 옮기고 규칙을 지킬 뿐이다. 계약만이고 구현은 ADR 0072의 묶음 H, I, J, L, O다(3단계 엔진 꾸러미 뒤).

- **멈춤의 이름과 멈춘 까닭.** `ClientEvent`의 디버그 관찰과 `ClientEvent::Inspection`(「FX-LIVE」)의 `Inspection`이 `bindings`와 `stopped_by`를 지닌다. 토큰의 규칙은 그대로다. 더한 거절: `values`를 청하지 않은 시작의 관찰에 `bindings`나 `stopped_by`가 있으면, 청한 시작의 들여다보기에 `bindings`가 없으면, `at-failure`가 아닌 관찰에 `stopped_by`가 있으면 원문을 가진 프로토콜 끝이다. `at-failure`에 `stopped_by`가 없는 것은 끝이 아니다(엔진이 까닭을 주지 않았다: 모름).
- **수동 읽기의 값.** 수동 요청의 `values`와 답의 `readings`를 옮긴다. 청하지 않은 답의 `readings`, 동사나 `done`이 아닌 답의 `readings`는 원문을 가진 거절이다. 답을 잃으면 지금처럼 다시 보내지 않는다.
- **허가.** `manage_permit(&c::PermitAction) -> Reply<c::PermitReport>`. `manage_pack`과 같은 길과 같은 연결이다. `revoke`의 답을 잃으면 다시 보내지 않는다: 모델은 목록을 다시 읽어(`list`) 사실을 안다.
- **팩.** `manage_pack`이 작업 `template`과 `test`, 답의 `changes`와 `conformance`를 옮긴다. `test`의 답은 엔진이 시험을 끝낸 뒤에 온다.
  - **확인 못 함(꾸러미 UXR-C4).** 이 크레이트가 요청의 답에 제 기한을 두는지 확인하지 못했다. 둔다면 긴 시험의 답이 그 안에 오지 않을 수 있다. 구현 꾸러미가 그 사실을 확인하고, 기한이 있으면 답을 기다리는 길(기한 없는 요청, 또는 진행 알림을 더하는 계약 변경)을 보고한다. 기한을 넘긴 답을 실패한 시험으로 보이지 않는다: `결과 불명`이다.
- **가림.** 새 멤버에 경로와 주소가 없다. 대화록의 가림은 그대로다.
- **시험(구현 꾸러미).** `tests/live`(손 기준 `fixtures/s16/control/values.transcript`와 거절하는 꼴), `tests/manual`, 허가와 팩의 재생 상대 시험(`permits.transcript`, `pack-flow.transcript`).

## 꾸러미 UXR-W3H · `template`과 답의 기한 (계약 변경 UXR-C4의 구현)

- **옮김.** `manage_pack`은 `PackAction`을 바꾸지 않고 보내고 `PackReport`를 받는다(`bench_reply` → `simple`). 작업의 철자를 보지 않으므로 `template`(`hbs_wire.md`의 「꾸러미 UXR-W3H」)을 고치지 않고 옮긴다.
- **기한(위 「확인 못 함」의 답).** 이 크레이트는 요청의 답에 제 기한을 두지 않는다: `requests.rs`의 `response`는 답이나 세션의 끝 가운데 먼저 오는 것을 기다리고 시계를 읽지 않는다. 긴 `test`의 답도 세션이 살아 있는 동안 기다린다. 끝은 `ClientError::Ended`이고 실패한 시험이 아니다.
- **재생 시험.** 이 크레이트에는 `pack.manage`의 재생 상대 시험이 없고(`tests/bench`는 벤치 요청만 대화록으로 재생한다), 손 기준 `fixtures/s16/control/pack-flow.transcript`는 악수 없는 교환만 싣는다(`pack-digest.transcript`와 같은 꼴). 그래서 더하지 않았다.

## 꾸러미 UXR-W3I · `permit.manage` (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 I)

- **옮김.** `BenchControl::manage_permit(&PermitAction) -> Reply<PermitReport>`. `EngineControl`은 다른 벤치 요청과 같은 `bench_reply`(정상 차선)로 보낸다: 벤치 제어를 협상하지 않은 엔진에는 보내지 않고 `ClientError::NotReady`다. 몸을 바꾸지 않고 옮긴다. 답을 잃으면 다시 보내지 않는다(`revoke`도): 모델이 목록을 다시 읽어 사실을 안다. 답에 제 기한을 두지 않는 것은 다른 요청과 같다.
- **다시 내보냄.** `PermitAction`, `PermitOperation`, `PermitReport`, `PermitEntry`, `PermitDevice`, `PERMIT_UNKNOWN`(`hbs_wire.md`의 「꾸러미 UXR-W3I」).
- **재생 시험.** `tests/bench`의 `permits_are_listed_and_revoked_as_the_hand_transcript_writes_them`: 손 기준 `fixtures/s16/control/permits.transcript`의 교환에 이 세션의 악수와 끝(`fixtures/s9/safe/recover.transcript`의 머리, `engine.shutdown`)을 붙이고 id를 이 세션의 것으로 바꾼 대본이다. 보낸 줄이 대본의 요청 줄과 같고(일지), 답과 거부가 그대로 온다. 벤치 제어 없는 엔진에는 아무것도 보내지 않는다.

## 꾸러미 UXR-W3J · 멈춤의 이름과 멈춘 까닭 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 J)

- **옮김.** `start_debug`가 `DebugStart::values`를 바꾸지 않고 보내고, 디버그 관찰과 `ClientEvent::Inspection`의 `bindings`·`stopped_by`를 그대로 넘긴다. 다시 내보냄: `BindingEntry`, `BindingKind`, `BindingState`, `MissingWhy`, `StopCause`, `StoppedBy`, `StoppedVerdict`, `ValueKind`(이름과 판정 줄의 값은 `ManualArgument`의 꼴이다).
- **거절(원문을 가진 프로토콜 끝).** 위 「계약 변경 UXR-C4」의 셋 그대로다: `values`를 청하지 않은 시작의 들여다보기에 `bindings`나 `stopped_by`가 있음, 청한 시작의 들여다보기에 `bindings`가 없음, `at-failure`가 아닌 멈춤의 들여다보기에 `stopped_by`가 있음(관찰은 코덱이, 같은 토큰의 다시 보낸 들여다보기는 이 크레이트가 그 멈춤의 상태로 본다: `State::halt_at_failure`). `at-failure`에 `stopped_by`가 없는 것은 받는다.
- **시험.** `tests/live`: `values.transcript`의 재생(일지가 대본의 요청 줄과 같음, 이름과 까닭이 호출자에게 감), 거절 셋, 까닭 없는 실패를 받음.

## 꾸러미 UXR-W3L · 수동 읽기의 값 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 L)

- **옮김.** `manual`이 요청의 `values`를 바꾸지 않고 보내고 답의 `readings`를 그대로 넘긴다.
- **거절.** `values`가 `true`가 아닌 요청의 답에 `readings`가 있으면 원문을 가진 프로토콜 끝이다(`ProtocolFault::Unexpected`). `done`이 아닌 답의 `readings`는 코덱이 거절한다(`ProtocolFault::Body`). 동사에 실은 `values`는 코덱이 쓰지 않으므로 보내지 않고 `ProtocolFault::Body`다(세션은 그대로다). 청한 `done`의 답에 `readings`가 없는 것은 받는다: 모델이 값 모름으로 둔다.
- **시험.** `tests/bench`의 `a_manual_reads_values_come_only_to_the_request_that_asked`: 손 기준 `fixtures/s16/control/manual-values.transcript`의 두 읽기에 이 세션의 악수와 끝을 붙인 대본(일지가 대본의 요청 줄과 같음), 보내지 않은 동사, 청하지 않은 답의 값이 세션을 끝냄.

## 꾸러미 UXR-W3O · 팩의 `test`와 바뀐 파일 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 O)

- **옮김.** `manage_pack`이 작업 `test`와 답의 `changes`·`conformance`를 바꾸지 않고 옮긴다. 다시 내보냄: `FileChange`, `FileChangeKind`, `ConformanceResult`, `ConformanceVerdict`, `ConformanceFailure`, `ConformanceDetail`, `ConformanceNote`.
- **기한.** 「꾸러미 UXR-W3H」의 답 그대로다: 이 크레이트는 답에 제 기한을 두지 않는다. 세션이 끝나 답을 잃은 시험은 `ClientError::Ended`이고, 화면은 그것을 실패한 시험이 아니라 `결과 불명`으로 보인다(`hbs_view_packs.md`의 「꾸러미 UXR-W3O」).
