# hbs_engine_client — 엔진 제어 클라이언트

계약 33d, S3-C2a a3. 모델 계층이 엔진에 닿는 유일한 길이다. 구현은 S3-N4c, 실제 엔진과의 통합은 S3-N4e다. 근거는 설계 7장 프로세스 모델, 설계 11장 규칙 4, N 계획 3.1·8절과 OD-48·49·50·53, 부록 2의 33d, ADR 0032 I다. 바이트는 `hbs_wire.md` 25절이 소유한다.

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
pub enum EngineEnd { Transport(hbs_rpc::EndReason), Protocol(ProtocolFault) }
pub enum ProtocolFault {
    Version { expected: u32, received: u32 },
    Body { error: WireError, raw: String },
    UnknownMembers { fields: Vec<String>, raw: String }, Unexpected { raw: String }
}
pub enum ClientError {
    NotInThisStage, Launch(hbs_rpc::Error), Transport(hbs_rpc::Error),
    Protocol(ProtocolFault), Remote(hbs_wire::control::ErrorObject),
    Ended(EngineEnd), NotReady
}
```

이 크레이트는 wire의 순수 데이터 타입을 다시 내보낸다: PeerInfo, Known, Initialized, InputFile, Selection, `Start as StartRequest`, Started, NotStarted, RefusalData, StopRequested, Progress, Finished, Frame, FrameKind, Target. 동일 메시지의 DTO를 복제하지 않는다. JSON 문자열의 키/부호화는 wire 안에 있다. StartRequest의 프로필 사슬은 선택 leaf부터 부모 차례다. 대상은 Simulated 하나이고 이미지 대체·벤치·디버그·“안전 상태로” 명령은 없다.

## 2. 띄우기와 소유

launch는 받은 실행 파일 경로 그대로 argv의 한 항목 `engine`을 주고 hbs_rpc::connect로 띄운다. 실행 파일의 부모를 cwd로 주며 부모 없는/상대 실행 경로는 오류다. 환경은 RPC의 InheritAndOverride(빈 변경 목록), 종료 정책은 **Cooperative**다. 별도 셸, PATH 찾기, 파일 존재에 따른 다른 실행 경로, 자동 재실행은 없다. 앱은 계약 36의 경로 함수를 써서 hbstudio.exe 옆 hbs.exe 경로를 준다. 경로를 구하거나 띄우지 못하면 기능은 `쓸 수 없음(이유)`다.

정상 세션의 마지막은 idle 상태의 shutdown 요청과 그 답이다. close는 이미 받아들인 쓰기 뒤 stdin EOF를 주며 여러 번 불러도 된다. 동기 대기·종료 요청·강제 종료를 덧붙이지 않는다. EngineControl을 놓아도 Cooperative 규칙대로 EOF만 준다. Events를 놓는 것으로 엔진을 죽이지 않는다. 끝 원인은 제어 통로가 끝났다는 관측이고 엔진 프로세스·장비가 모두 멎었다는 증거가 아니다.

죽이기/terminate/pid로 끝내기 메서드는 없다. runtime, 자체 스레드, 타이머, 백그라운드 자동 사건 펌프도 없다. RPC의 future만 호출자의 실행기에서 기다린다. 프로세스 생성·파이프의 스레드는 RPC가 소유한다.

## 3. 요청과 사건

1. handshake는 독립 CONTROL_PROTOCOL을 보낸다. 상대 판이 다르면 기대/실제 값을 가진 ProtocolFault::Version이고 이후 실행 요청을 쓰지 않는다. 악수 전/실패 뒤에 실행을 허용하지 않는다. 악수의 엔진 이름·판·대상은 받은 값이며 Job 확인을 덧붙이지 않는다.
2. Reply는 `'static` future다. 응답 대기 동안 EngineControl을 빌리지 않으므로 모델이 심장박동/정지를 보낼 수 있다. 요청을 받은 뒤 future를 버리는 것은 취소/재전송 허가가 아니다. RPC의 미결 요청 한도가 계속 적용된다.
3. Started는 실행 폴더가 생겼다는 뜻이다. 사전 점검 거부도 Started 뒤 종료 2의 Finished가 온다. NotStarted는 기록/입력 사본을 쓰지 않았으며 reason(종류와 자료)와 엔진의 한국어 message를 함께 받는다. message를 분석하여 논리를 정하지 않는다.
4. 쓰기 대기에 들어간 start의 유효한 답을 받기 전에 연결/프로토콜을 잃으면 OutcomeUnknown이다. 쓰기 전 거절만 ClientError로 준다. 모르는 시작 답을 성공이나 NotStarted로 대신하지 않는다. 결과 불명 뒤에는 **다시 보내지 않는다**. 엔진 자동 재기동도 없다.
5. stop은 urgent 요청이다. StopRequested는 요청을 받았다는 답이고 멈춤 완료/안전 상태가 아니다. 실행의 끝은 credit 밖 Finished 하나다. 실행 id와 target을 확인하며 잘못된 실행의 답/알림은 원문을 가진 ProtocolFault다.
6. 진행은 지금 틀의 더미이며 들어감/나감 사건 전부가 아니다. 엔진이 credit 1 아래에서 최신 위치로 합친다. ControlEvents::next_event가 Progress를 호출자에게 넘길 때 그 실행에 credit 하나를 돌려준다. 호출자가 따로 credit을 보내는 표면은 없다. 읽지 않는 소비자는 진행을 무한히 쌓지 못한다. credit을 쓰지 못한 원인은 숨기지 않고 제어의 끝으로 드러낸다.
7. heartbeat는 호출할 때마다 flow 알림 한 줄을 쓰며 답을 기다리지 않는다(Reply는 쓰기 영수증이다). 모델의 포그라운드 실행기가 500 ms 주기로 부른다. 엔진 한도 3,000 ms와 값의 근거는 wire 25절 한 곳이다. 자체 타이머로 UI 정지를 감추지 않는다.
8. 엔진의 끝을 이유와 함께 Ended **하나**로 주고 그 뒤 next_event는 None이다. 종료 이유가 빈 성공으로 사라지지 않는다. Stderr와 손실량은 RPC가 준 바이트/관측 그대로이며 invalid UTF-8을 다른 글자로 바꾸지 않는다. 진단은 프로토콜 본문이나 판정이 아니다.

읽기/보내기 오류의 분류는 enum 값이고 Display는 없다. 엔진의 Remote 메시지는 받은 한국어 글 그대로, 프로토콜 문제는 원문/미지 필드와 함께 모델에 전달한다. 화면은 고정 UX 상태 문구와 원인을 함께 보인다.

## 4. 모델이 가정하면 안 되는 것

- Started가 통과이거나 진행이 모든 범위/회차마다 온다는 것. 진행은 합쳐지며 판정을 싣지 않는다.
- 결과가 제어 알림에서 온다는 것. Finished 뒤 run_store로 기록을 읽고 접는다. exit_code/complete 알림도 기록 읽기의 대용이 아니다.
- 제어를 잃으면 장비가 안전하다는 것, 실행이 자동으로 다시 시작되거나 시작 요청을 재전송해도 된다는 것.
- 신뢰 기록 없는 팩이 허용됐다는 것, 고정 없는 사용자 팩이 고려됐다는 것, std가 언제나 product라는 것. 기대 바이트가 다르면 product_unverified다. 클라이언트는 이런 결정을 대신하지 않는다(N 계획 8절).
- 렌더에서 이 입구들을 호출해도 된다는 것. 모델은 실행기에서 기다리고 불변 Arc 스냅샷을 뷰에 준다.

## 5. 이 행의 상태와 검증

a3에서 launch/handshake/start/stop/heartbeat/shutdown/next_event는 **모두** ClientError::NotInThisStage다. launch는 경로 검사나 프로세스 생성 전부터 거부한다. close를 부를 실제 공개 세션도 아직 만들 수 없다. 오류 없는 가짜 악수/빈 사건/시작 거부 응답으로 대신하지 않는다. N4c가 본문과 단계 표지를 닫는다.

표면 시험은 모든 시그니처, 세 시작 갈래의 자료 타입과 exhaustiveness, 주기 500을 고정한다. 내부의 단계 시험은 private 골격 손잡이만 만들어 여섯 요청과 next_event를 확인하고, stop 응답을 기다리는 동안 heartbeat/close를 부를 수 있는지 컴파일한다. launch 시험은 target 아래 없는 경로와 빈 경로 모두 같은 단계 오류이며 파일 부작용 없음을 본다. 어떤 프로세스나 GUI도 띄우지 않는다.

N4c는 C2f의 대화록/독립 재생 상대와 정확한 송신 줄, 세 시작 결과, 한 번의 Ended, 호출된 만큼의 heartbeat, 판 거절을 검증한다. N4e는 실제 hbs.exe engine과 c_s1_boot 및 동일 기록 바이트를 확인한다. 지금 표면 시험의 PASS를 그 동작이나 실장비 안전의 검증이라고 하지 않는다. 의존성과 크레이트 등록은 S3-C0이 이미 제공했으며 a3는 매니페스트/lock/정책을 바꾸지 않는다.
