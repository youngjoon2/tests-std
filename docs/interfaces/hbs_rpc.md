# 접점 10: 프로세스·줄 단위 JSON-RPC (계약 20의 장비용 추가, 계약 29a, 계약 31과 단위 33a 포함)

T014의 전송 접점에 T020의 MCP 클라이언트, T057의 stderr 누락 계수와 T063의 독립적인 전송 종료 통지를 더한다. `hbs_rpc`는 도메인을 모르는 IO 계층이다. 접점의 보장은 `architecture/interfaces.md` 4.10, 실행·수명 제약은 I6~I8과 WU-1~4·9, HB-1~2다. MCP 초기화·도구 나열·호출은 별도 `mcp` 표면이 맡는다. ACP 초기화, 도메인 도구·응답 본문과 종료 코드의 의미는 포함하지 않는다.

T로 시작하는 번호(T014 등)는 피벗 전의 작업 번호다. 이 표면을 만든 순서를 가리키는 이름으로만 남겼고, 그때의 기록은 git 이력(`pre-pivot` 태그까지의 커밋 제목)에 있다. 장비용 추가 가운데 서버 루프, 기한 있는 대기, 한도 있는 회수, 우선순위 칸, 받는 쪽 분류, 스레드 모델은 계약 20이 더하고 아래 "장비용 추가 (계약 20)" 절에 있다. 계약 20은 그 절이 "계약 10 보장의 수정"으로 적은 한 곳 말고는 계약 10의 보장을 바꾸지 않는다. 받는 쪽의 알림 보내기, 칸을 고른 알림, `Flow` 칸, 받는 차례의 보장은 계약 29(프로토콜 묶음 B)의 단위 29a가 더하고 아래 "묶음 B의 추가 (계약 29a)" 절에 있다. 계약 29a는 계약 10과 20의 보장을 바꾸지 않는다. 그 절이 넓힌 계약 20의 문장(칸의 목록, 받는 쪽이 보내는 것, 이 단계에 없는 것)은 제자리에서 고쳤다. 종료 정책 `SafeOnEof`, 감싼 Job의 확인, 프로세스 신원과 기록된 프로세스 끝내기, 받는 큐의 여유 칸(`reserve`)은 계약 31이, kick 칸은 계약 33의 단위 33a가 더하고 아래 "SafeOnEof와 장비 연결의 넓힘 (계약 31과 단위 33a)" 절에 있다. 계약 31은 그 절이 적은 넓힘 말고는 계약 10, 20, 29a의 보장을 바꾸지 않는다. 그 절이 넓힌 앞 절의 문장(공개 표면 표의 `Termination`, `terminate`, `pid()`의 줄, 종료 정책 표, 칸과 받는 규칙의 목록, 이 단계에 없는 것)은 제자리에서 고쳤다.

## 공개 표면

| 표면 | 계약 |
|---|---|
| `LaunchSpec` | `executable: PathBuf`, `args: Vec<OsString>`, `cwd: PathBuf`, `environment: Environment`, `termination: Termination`을 모두 명시한다. 기본 정책이 없다 |
| `Environment` | `InheritAndOverride(Vec<(OsString, OsString)>)` 또는 `ExplicitOnly(...)` |
| `Termination` | `Cooperative`, `OwnedTree` 또는 `SafeOnEof`(계약 31). 실행 뒤 변경할 수 없다 |
| `run(spec).await` | stdin을 닫고 프로세스 종료까지 기다린다. 성공은 기존 `Output { stdout: Vec<u8>, stderr: Vec<u8>, exit: Exit }`, 실패는 `RunError { error: Box<Error>, observed: ObservedOutput }` |
| `ObservedOutput` | `stdout`, `stderr`는 각각 `Option<Vec<u8>>`, `exit`는 `Option<Exit>`. 관측하지 못한 것은 `None`. 읽기로 EOF를 관측한 빈 스트림은 `Some(vec![])` |
| `object_fields(&RawValue)` | 바로 그 객체의 키만 읽어 `BTreeMap<String, &RawValue>`를 반환. 비객체는 `ObjectError::ExpectedObject`, 중복은 `DuplicateKey { key }`. 키는 escape를 푼 문자열이고 값 내부는 원문 그대로 빌림. 프로토콜과 도메인 클라이언트가 공유 |
| `connect(spec).await` | `(Connection, Events)` 또는 `Error`. 시작 IO도 백그라운드에서 한다 |
| `Connection::request(&mut self, method, params)` | 즉시 큐에 넣고 `PendingResponse` 또는 보내기 전 거절 `Error`. `params`는 `Option<&RawValue>` |
| `PendingResponse` | `Future<Output = Result<Message, RequestError>>`. 공개 `id: Id`. wire 성공/오류 응답은 모두 `Message`로 온다. 응답 없이 끝난 것은 `RequestError::NoResponse(EndReason)` |
| `notify(method, params)` | 명시적인 알림 하나. `Receipt` 또는 큐에 넣기 전 거절 |
| `respond(&Id, Outcome)` | 상대가 보낸 요청의 id로 답한다. `Outcome::Result(&RawValue)` 또는 `Outcome::Error(&RawValue)`. 에러 객체의 의미는 해석하지 않는다 |
| `Receipt` | `Future<Output = Result<(), Error>>`. 해당 쓰기의 완료 또는 실패. 성공은 상대 수신·실행 보장이 아니다 |
| `Events` | 실행기에 독립적인 `Stream<Item = Event>`. `Message`, `Stderr(Vec<u8>)`, `StderrDropped(StderrLoss)`, `Fault(Error)`. stderr 누락은 연결을 끝내지 않는다. 보통 마지막은 `Ended(EndReason)`이나, `Message`·`Fault`의 수신 큐 초과 때는 마지막 `Fault(QueueFull)` 뒤 스트림이 끝나며 `Ended`는 오지 않는다. 계약 20의 장비 연결에서는 `Dropped(DropCount)`가, 받는 쪽(`serve_stdio`)에서는 `Ended(EndReason::InputClosed)`가 더 있다. `connect`로 만든 연결에는 둘 다 오지 않는다 |
| `StderrLoss` | `bytes: u64`, `overflowed: bool`. `StderrDropped`에서는 직전 누락 알림 이후 버린 바이트 수다. 계수가 `u64` 범위를 넘으면 `bytes`는 `u64::MAX`인 하한이며 `overflowed = true`로 정확한 합계를 셀 수 없음을 알린다 |
| `Connection::stderr_loss()` | 연결의 누적 `StderrLoss` 사본. `Events` 해제로 버린 미소비 stderr와 마지막 사건 뒤 비운 stderr도 포함한다. 사건의 delta와 합산하지 않는다. `wait` 완료와 `Events`의 완전 소비 또는 해제 뒤 최종값이 된다 |
| `close_stdin()` | 이미 수락한 쓰기들을 마친 뒤 stdin을 닫는다. 취소 메시지를 만들지 않는다 |
| `wait().await` | 자식 종료와 IO worker 완료 뒤 `Exit` 또는 `Error`. stdout 마지막 응답을 먼저 처리한다. stdin을 자동으로 닫는 메서드가 아니므로 정상 종료는 `close_stdin()` 뒤 기다린다 |
| `terminate(&mut self).await` | `OwnedTree`만 Job 전체 종료와 정리를 기다린다(`SafeOnEof`도 같다, 계약 31). `Cooperative`는 `ForceForbidden`으로 거절하고 연결을 유지한다 |
| `pid()`, `end_reason()` | 자신이 띄운 PID, 전송이 끝난 원인. 외부 PID만 받아 종료하는 표면은 없다. PID와 생성 시각이 함께 맞을 때만 끝내는 `end_recorded`는 계약 31 절에 있다. 그 대상은 `SafeOnEof`로 띄운 프로세스의 기록된 신원뿐이고, 그것을 지키는 것은 호출자다(HB-1, 계약 31 절의 "누가 `terminate`를 부르나") |
| `Connection::termination()` → `TerminationSignal` | 최초 전송 종료 이유를 기다리는 독립적인 future. `Future<Output = EndReason> + Clone + Send + 'static`. `Events` 소비나 자식 회수·대기 요청 없이도 깨어나고 `end_reason()`과 같은 값을 준다. 연결·프로세스의 소유권을 갖지 않는다 |
| `Message` | `kind`, `raw()`, `field(name)`, `fields()`, `parse(bytes)`. 원문과 모르는 필드를 보존한다 |
| `Id` | `String(String)`, `Number(String)`, `Null`. 숫자 표현은 원래 JSON 토큰 문자열이다. 문자열 `"1"`과 숫자 `1`은 다르다 |
| `Error` | `kind`, `operation`, `detail`, 원래 `path`, 원문 바이트 `excerpt`(앞 512바이트). `Display`는 읽을 수 있는 표현을 주되 원래 바이트는 필드에 남는다 |
| `Exit` | `code: Option<i64>`. Windows의 unsigned 32-bit 종료 코드를 손실 없이 표현한다. 다른 OS에서 신호 종료처럼 숫자가 없으면 `None`이다 |

`RawValue`는 serde_json의 검증된 JSON 조각이며 이 크레이트에서 재공개한다. 숫자를 f64/u64로 바꾸지 않는다. 2^64보다 큰 정수, 긴 소수, error 객체 안의 code/message/data와 확장 필드는 그대로 간다. `raw()`에는 메시지 전체 원문이 있다. `fields()`와 `field()`는 중복 없는 메시지 객체의 원문 조각을 준다. 메시지 객체나 그 `error` 객체에서 같은 키가 겹치면 `Message`를 만들지 않고 `ErrorKind::DuplicateKey`로 거절한다. 오류 detail에 객체 위치와 디코딩한 키, excerpt에 원문 앞 512바이트가 있다. 요청·응답·알림으로 분류하지 않으므로 대기 요청을 끝내거나 서버 요청에 답하지 않으며 다음 줄은 계속 읽는다. 모르는 키와 escape로 다르게 적은 같은 키도 이 규칙을 따른다. `params`, `result`, error의 `data`, 확장 값 내부는 이 층에서 읽지 않는다. `MessageKind::Response { is_error: true, .. }`는 JSON-RPC 오류 응답이며 전송 오류나 도메인 판정과 다르다.

실패한 `run`도 모든 캡처 worker와 종료 대기를 회수한 후 원래 오류와 관측값을 돌려준다. 각 스트림은 기존 8 MiB 한도까지만 보관하고, 초과분은 계속 비운다. 실행 전 거절·Spawn 실패·관측 전 worker 실패에는 관측값을 만들지 않는다. 첫 읽기 실패는 그 스트림 `None`, 일부 읽은 후 실패는 받은 바이트 `Some`이다. 종료 코드 관측 후 트리 정리가 실패해도 그 종료 값은 남는다. 여러 실패가 겹치면 기존 stdout → stderr → 종료/정리 순서로 대표 오류를 택하고 양쪽 관측값은 함께 보존한다. `RunError::source()`는 원래 `Error`다. `Some(Exit { code: None })`과 종료 미관측 `None`은 다르다. 성공 결과·종료 정책·실행 횟수는 바꾸지 않는다.

호출자는 `Events`를 응답 future와 함께 계속 소비해야 한다. 서버가 클라이언트에게 요청한 뒤 그 응답을 기다리는 동안, 클라이언트가 자기 요청의 응답만 기다리면 교착할 수 있다. `Events`, `PendingResponse`, `TerminationSignal`은 프로세스 소유권을 갖지 않는다. `Connection`은 복제할 수 없다.

### 전송 종료 통지 (T063)

변경 전에는 `end_reason()`을 동기적으로 읽거나, 미결 요청의 실패·사건·회수 뒤의 `Ended`로만 종료를 관찰했다. 변경 후에는 `connection.termination().await`로 최초 종료 이유 자체를 기다릴 수 있다. stdout EOF, 읽기·쓰기 실패, 수신 큐 초과, 회수 오류, 소유자 해제 등 `Core::end`가 처음 저장한 값을 그대로 한 번 게시한다. 이후 다른 이유로 덮어쓰지 않으며, 이유를 게시한 뒤 깨우므로 깨어난 관측자가 읽는 `end_reason()`과 같다(T063 결정 1).

신호는 사건 큐와 분리되어 있다. `Events`를 소비하지 않거나 해제해도 알림은 전달된다. 종료 후에 신호를 얻거나 처음 poll해도 같은 이유가 즉시 준비되어 있고, 복제본과 별도로 얻은 신호는 각각 깨울 수 있다. 기다리는 신호 하나를 해제하면 그 신호의 waker 등록만 지우며 다른 관측자는 영향을 받지 않는다(결정 2·4).

신호가 보유하는 것은 종료 이유와 관측자 등록뿐이다. `Core`, 연결, MCP 세션, 파이프, 프로세스, Job을 보유하지 않아 `wait`·소유자 해제·회수의 수명을 늘리지 않는다. 통지 때문에 새 스레드·타이머·폴링·종료 요청을 만들지 않는다. `Cooperative`의 강제 종료 금지는 그대로다(결정 5·6, HB-1).

기존 사건 계약도 그대로다. stdout만 닫히고 자식과 stderr가 살아 있으면 신호는 먼저 오고 `Ended`와 `wait`는 계속 기다릴 수 있다. 메시지 큐 초과는 기존처럼 마지막 `Fault(QueueFull)` 뒤 스트림이 끝나며 `Ended`가 없다. 종료 신호는 사건을 소비하거나 순서를 바꾸지 않고 stderr 누락 계수에도 관여하지 않는다(결정 3).

컴파일되는 소비자 예와 결정적 시험 상대는 `tests/transport/termination.rs`, `tests/support/peer.rs`의 `idle_stdout_close`·`termination_flood`다. 시험 전용 신호 장벽이 stdout 종료와 자식 해제를 나누며, 양쪽 종료 정책과 `Events` 유지·해제 조합을 확인한다. `src/termination.rs`의 단위 시험은 관측자별 깨움, 늦은 관측, 관측자 해제와 waker 교체를 확인한다. 기존 flood·stderr 누락·마지막 사건 시험의 기대값은 바꾸지 않는다.

stderr는 원문 바이트 조각으로만 전달하며 내용을 해석하지 않는다. 수신 큐에 payload가 15개 이상 있으면 새 stderr 조각을 저장하지 않고 바이트 수만 센다. 뒤따르는 `Message` 또는 `Fault` 하나를 위한 자리를 남기므로 stderr만으로 16칸을 모두 채우지 않는다. 버린 양은 `StderrDropped`로 알리며, 그 뒤 수락한 stderr 조각보다 먼저 전달한다. 알림을 보낼 공간을 기다리며 버린 바이트를 쌓아 두지 않는다. 누락이 없을 때 stderr의 바이트와 순서는 그대로다.

`StderrDropped`는 연결 오류나 종료가 아니다. `Events`를 해제했거나 전송이 끝났어도 기존 stderr worker가 EOF 또는 실제 읽기 실패까지 파이프를 계속 비운다. 넘길 수 없는 바이트는 누적 계수에 더하며, 읽기 실패는 기존 `Read` 오류 규칙을 따른다. 새 스레드·타이머·재시도는 없고 `wait`의 기존 IO worker 회수에 포함된다. `Cooperative`의 강제 종료 금지는 그대로다.

### 사용하는 쪽의 순서

- 한 번 실행하고 출력을 받는 호출자: 호출자가 확정한 exe/CWD/argv/환경 정책과 `Cooperative`를 `run`에 준다. 돌아온 stdout을 호출자 자신의 엄격한 계약으로 해석하고, stderr와 종료 코드는 함께 판단한다. 빈 stdout과 비 UTF-8 바이트도 이 계층에서는 손대지 않는다.
- 강제 종료하면 안 되는 상대에 붙는 MCP stdio 호출자: 같은 실행 입력과 `Cooperative`로 `connect`한 뒤 아래 MCP 표면에 소유권을 넘긴다. MCP 초기화·개정 협상·도구 나열·호출은 `mcp`가, 도메인 응답의 해석은 호출자가 한다. 이 모듈의 줄 구분은 이 전송의 계약이며 실제 서버가 그것을 따른다고 검증한 것이 아니다.
- ACP stdio 호출자(에이전트 백엔드): 실행할 때 `OwnedTree`를 명시한다. 요청 future와 `Events`를 동시에 구동하고, 상대 요청의 정책 판단 뒤 `respond`를 호출한다. 턴 취소 알림은 상위 계층이 명시적으로 `notify`한다. 턴 취소와 프로세스 정리는 다르다(피벗 전 에이전트 조사 T003의 관측).
- `node.exe <entry.js>`는 `executable`에 절대 경로 node.exe, `args[0]`에 entry.js를 주는 같은 argv 규칙이다. node 실행, 어댑터 탐색과 사용자 MCP 상속 차단은 이번 검증에 포함하지 않는다.

컴파일되는 호출 예와 시험 fixture는 `crates/hbs_rpc/tests/contract.rs`, `tests/transport.rs`, `tests/support/`에 있다(뒤에 바뀜, 꾸러미 FU-TOOL, main `e7fef78`: 이 크레이트의 시험 대상은 `tests/hbs_rpc.rs` 하나이고 모듈 `contract`(`tests/contract/mod.rs`), `mcp`(`tests/mcp/mod.rs`), `support`, `transport`(`tests/transport/mod.rs`)를 묶는다. 시험의 몸은 그대로이고 바뀐 것은 모듈 경로와 시험의 전체 이름이다. 이 문서의 아래에 나오는 옛 경로는 그 모듈로 읽는다). 별도 런타임을 제품에 추가하지 않는다. gpui가 있는 제품 호출자는 gpui 실행기에서 future/stream을 기다린다. gpui가 없는 호스트는 호출 스레드에서 기다린다: 기한이 있는 대기는 이 크레이트의 `wait_until`(계약 20)이고, 기한 없는 대기는 `architecture/dependencies.md`가 허용한 `futures`의 `block_on`이다(결정 OD-38). 시험도 `block_on`을 쓴다.

## 실행과 환경

실행 파일은 절대 경로의 `.exe` 파일만 받는다. 대소문자와 무관하게 `.cmd`/`.bat`를 먼저 구분해 거절한다. 상대 경로, 이름만 있는 값, 다른 확장자, 없는 파일과 존재하지 않는 CWD도 실행 전에 거절한다. CWD 역시 절대 경로여야 한다. 거절에는 입력 경로가 그대로 있다. 실행 파일을 PATH나 다른 위치에서 찾지 않는다.

`std::process::Command::args`에 각 인자를 전달한다. 셸 문자열, raw_arg, shell 실행 표면이 없다. Windows에서는 항상 `CREATE_NO_WINDOW`를 사용한다. 한글·공백·BMP 밖 문자 경로와 인자를 시험 상대로 확인했다. 경로를 원문으로 보관하되 Windows의 `current_exe/current_dir` 반환에는 verbatim 접두사 `\\?\`가 생략될 수 있다.

`InheritAndOverride`는 부모 환경을 상속하고 호출자가 명시한 쌍을 더하거나 덮는다. `ExplicitOnly`는 `env_clear` 후 주어진 쌍만 설정한다. Windows에서 주어진 쌍이 비어 있으면 OS API로 얻은 `SystemRoot` 하나만 설정한다(판정 37). 빈 환경의 Winsock 초기화 오류 10106을 막는 고정 OS 값이며 부모 환경을 읽거나 상속하지 않는다. 쌍이 있는 명시 환경과 `InheritAndOverride`의 규칙은 그대로다. 환경 변수 조회 API를 사용하지 않는다. 빈 이름, 이름의 `=`, 이름/값의 NUL은 `InvalidEnvironment`다. 값은 비밀일 수 있어 오류 내용에 넣지 않는다. 중복 이름과 Windows의 이름 대소문자 처리는 `Command`의 환경 처리 규칙을 따른다.

Windows 11/MSVC 시험에서 `ExplicitOnly` 자식에게 보인 환경은 전달한 `RPC_FIXTURE_MODE=echo`, `RPC_FIXTURE_한글=값 🦀 공백` **두 쌍뿐**이었다. Windows나 Rust가 별도 변수를 추가한 것은 관측하지 않았다. 테스트는 그 밖의 이름이 하나라도 나타나면 실패한다. 상속 시험은 가짜 변수만 가진 부모 시험 상대로부터 상속과 덮어쓰기를 확인하며 사용자 환경 값을 기록하지 않는다.

## 종료 정책

| 상황 | Cooperative | OwnedTree (Windows) | SafeOnEof (Windows, 계약 31) |
|---|---|---|---|
| 실행 | 일반 자식, kill-on-close Job 없음 | 정지 상태로 생성 → Job 등록 → 해당 자식의 최초 스레드 재개. 자손 생성 전 소유권 확정 | `OwnedTree`와 같은 차례로 이 연결의 Job에 등록한다. 그 Job은 kill-on-close가 없다. 감싼 kill-on-close Job이 breakaway를 허용하면 그 Job을 벗어나 생성한다 |
| `close_stdin` | 수락한 쓰기 뒤 stdin 닫기 | 동일 | 동일 |
| `terminate` | `ForceForbidden`, 프로세스·연결 유지 | 소유 Job 구성원을 핸들로 고정해 종료·대기하고 목록에 끝남을 보지 않은 구성원이 없음을 확인한 뒤, 자식 wait와 IO worker 회수 | `OwnedTree`와 같은 정리. 부르는 것은 엔진의 안전 사다리뿐이다(HB-1) |
| 자식의 정상 종료 | 그 프로세스의 종료를 관측. 다른 프로세스는 건드리지 않음 | 남아 있는 Job 구성원도 종료·회수한 뒤 완료 | 연결을 쥔 쪽(엔진)이 살아 연결을 쥐고 있는 동안: `OwnedTree`와 같다. 포트를 쥔 손자를 남기지 않는다. 연결을 놓았거나 그 쪽이 죽은 뒤에 자식이 끝나면: 남은 Job 구성원을 아무것도 끝내지 않는다(계약 31 절의 가정 금지, 이름 붙은 한계) |
| Connection 해제 / run future 취소 | stdin 소유권 해제 요청. kill 호출 없음 | 마지막 비상속 Job 핸들을 놓으면 트리 종료 | stdin 소유권 해제. kill도 Job의 정리도 없다. 자식은 EOF를 본다 |
| 애플리케이션 정상·비정상 종료 | OS가 부모 핸들을 닫을 뿐, 트리 종료 정책 없음 | OS가 Job 핸들을 닫아 트리 종료. Drop을 생략한 시험 상대의 process exit로 검증 | OS가 Job 핸들을 닫아도 아무것도 끝나지 않는다. 자식은 EOF를 본다 |
| 깨진 입력/IO 오류/호출자 panic | 프로세스를 강제 종료하지 않음 | 전송 오류는 별도이며, 소유 핸들을 놓으면 위 정리 정책 적용 | 강제 종료하지 않는다. 소유 핸들을 놓아도 위 해제와 같다 |

`SafeOnEof` 열은 S3-N1에서 구현했다. 이 절의 나머지 글(Job의 보유, 최초 스레드 재개, 정리의 순회, 상한 없음, OS 오류)은 `SafeOnEof`의 Job에도 그대로다. 다른 것은 그 Job에 kill-on-close가 없다는 것 하나다: 그래서 핸들을 놓아도 아무것도 끝나지 않고, 정리 오류 뒤 마지막 Job 핸들이 닫힐 때 kill-on-close가 남은 트리를 끝낸다는 문장은 `SafeOnEof`에 맞지 않는다.

Job은 breakaway를 허용하지 않고 비상속 핸들로 보유한다. 일반 CreateProcess 계열로 생긴 자손의 Job 상속을 이용한다. 프로세스 이름 검색·전체 프로세스 종료·창 열거가 없다. 최초 스레드 핸들을 Command가 제공하지 않아, **막 띄운 정지 상태 자식 하나**의 스레드만 담는 프로세스 스냅샷(`PssCaptureSnapshot`의 `PSS_CAPTURE_THREADS`, 자식의 핸들로)에서 정지된 스레드를 찾아 재개한다. 시스템 전체의 스레드나 프로세스 목록을 읽지 않으므로, 띄우는 값이 그 PC에 도는 다른 스레드의 수에 따라 늘지 않는다(꾸러미 GATE-SPAWN. 그 전에는 ToolHelp로 PC 전체의 스레드 목록을 훑었다). 찾은 id로 연 스레드는 `GetProcessIdOfThread`로 그 자식의 것임을 확인한 뒤에만 재개한다: 자식의 PID는 자식의 핸들을 쥔 동안 다른 프로세스에 가지 않으므로, 스레드 id가 그새 다른 스레드의 것이 되었어도 다른 프로세스를 깨우지 않는다. Job 등록 또는 재개 실패 때만 그 OwnedTree 또는 SafeOnEof 자식 하나를 회수한다. 그 자식은 아래 한계 (1)이 아니면 아직 실행되지 않았다. Cooperative 실행은 이 분기에 들어가지 않는다.

이 방법의 이름 붙은 한계(GATE-SPAWN). (1) 자식에 정지된 스레드가 없거나 재개할 때 정지 상태가 아니면(다른 프로그램이 먼저 깨운 경우 포함) 시작이 아니라 `OperatingSystem` 오류(`resume child`)이고 그 자식을 회수한다. 이때만은 그 자식이 이미 돌았을 수 있고, 언제부터 돌았는지는 알지 못한다: 다른 프로그램이 생성과 Job 등록 사이에 깨웠으면 등록 앞에도 돌았다. 회수하는 것은 그 자식 하나다. 그 자식이 띄운 자손 가운데 등록 앞의 것은 이 연결의 Job의 구성원이 아니어서 두 정책 모두 여기서 끝내지 않고, 등록 뒤의 것은 `OwnedTree`면 Job이 닫히며 끝나고 `SafeOnEof`면 남는다(kill-on-close가 없다). (2) 다른 프로그램이 자식을 겹쳐 정지시켰으면 재개는 성공하고 자식은 그 프로그램이 풀 때까지 멈춰 있다(앞의 방법도 같다). (3) 스냅샷을 막는 보안 프로그램 아래에서는 `OperatingSystem` 오류(`snapshot child threads`)로 띄우지 못한다. 다른 방법으로 다시 찾지 않는다. 그런 프로그램 아래에서 시험하지 않았다. 확인하는 시험(`src/windows.rs`): `a_child_its_job_refuses_never_runs_and_is_the_only_one_ended`, `a_child_that_did_not_wait_to_join_its_job_is_refused_and_ended`, `a_thread_of_another_process_is_never_resumed`.

명시적 종료와 루트 정상 종료 뒤 정리는 같은 경로다. 회차마다 `QueryInformationJobObject(JobObjectBasicProcessIdList)`로 소유 Job의 구성원 목록 전체를 읽는다. 목록에서 이 정리가 아직 끝남을 보지 않은 PID마다 핸들을 열고 `IsProcessInJob`으로 소속을 확인한다. PID가 이미 사라졌거나 재사용되어 소유 Job 밖에 있으면 그 프로세스에는 종료·대기를 하지 않는다. 그 회차의 구성원을 모두 핸들로 고정한 뒤에야 어느 것이든 끝낸다. 한 구성원의 끝이 다른 구성원을 끝낼 수 있고(그 구성원이 kill-on-close인 중첩 Job의 마지막 핸들을 쥔 경우), 그렇게 끝난 구성원은 Windows가 그 핸들을 닫기 전에 목록에서 빠지므로(꾸러미 S1-F1) 미리 고정해야 기다릴 수 있다. 고정한 핸들마다 `TerminateProcess`를 한 번 요청하고, 그다음 각각 `WaitForSingleObject`로 종료 신호를 기다린다. 이후 다시 목록을 읽어 남은 구성원(그 사이 생긴 자손 포함)을 처리한다. 목록의 PID가 모두 이 정리가 끝남을 본 구성원이면(빈 목록 포함) 완료로 표시한다. 스스로 끝나기 시작해 고정되기 전에 목록에서 빠진 구성원은 기다리지 않는다.

메모리는 끝낸 구성원 수가 아니라 동시에 있는 구성원 수를 따른다(ST-3). 끝남을 본 구성원의 핸들은 그 PID가 가장 최근 목록에 있는 동안만 쥔다. 그동안 목록의 같은 PID는 그 끝난 프로세스다. PID가 목록에서 빠지면 그 핸들을 닫는다. 다음 조회의 칸은 직전 조회가 센 구성원 수(최소 하나)다. 그래서 쥔 핸들은 가장 최근 목록의 PID 수를, 목록 버퍼는 직전 조회가 센 수를 넘지 않는다. 정리 도중에도 구성원을 계속 만드는 트리에서도 끝낸 구성원만큼 쌓이지 않는다. OS 오류는 `OperatingSystem`으로 반환한다. 완료 포트를 만들지 않으며 전달이 보장되지 않는 `ACTIVE_PROCESS_ZERO` 알림에 기대지 않는다.

Job 조회의 배정 수와 실제 반환 PID 수를 같은 값으로 간주하지 않는다(T020 추가 1, 기준 21). 반환 PID가 배정 수보다 적으면 둘로 나눈다. 조회한 칸이 배정 수보다 적었으면 부분 목록이다. 아무것도 끝내기 전에 배정 수만큼 칸을 넓혀 다시 조회한다. `ERROR_MORE_DATA`는 PID가 하나 이상 실제 반환된 경우만 이 부분 목록으로 받고 나머지 OS 실패를 삼키지 않는다. 칸이 넉넉했는데 적으면(`Changing`, 예: 성공, `assigned = 1, returned = 0`) 목록은 완전하다. 목록에 없는 구성원은 이미 스스로 끝나는 중이고 고정할 PID가 없어 기다릴 수 없으므로 끝난 것으로 본다(`hbs_testkit`의 거두기와 같다. 꾸러미 S1-3의 결정). 이것은 정리 오류가 아니며 `yield_now`로 되풀이해 기다리지 않는다. 반환 PID는 배정 수와 무관하게 처리한다. 고정 주기·sleep·타임아웃·시계에 따른 분기·스케줄링 대기·메시지 재전송은 없다. 구성원이 계속 생기면 종료 순회 역시 계속되며 종료 시간의 상한은 없다.

T020 검토 때의 별도 탐침에서는 자연 종료 200회 중 166회, 강제 종료 200회 중 171회(합계 400회 중 337회)에 `Changing`이 나왔다. 모두 해당 프로세스의 종료 신호 뒤였고, 모두 바로 다음 조회에서 `(0, 0)`으로 끝났다(연속 최대 한 번, 관측 지속 시간 1 µs 미만). 아래의 기존 64회 관측과 표본·조회 시점이 다르므로 발생률을 일반화하지 않는다. OS 보장도 아니다. T026은 이 설명만 추가하고 종료 동작은 바꾸지 않았다. 그때의 정리 스레드는 이 상태에서 `yield_now` 뒤 쉬지 않고 재조회했다. 꾸러미 S1-3부터는 위처럼 완료로 본다. 꾸러미 S1-F1은 콘솔 프로그램이 끝난 뒤 같은 Job의 `conhost.exe`가 (센 수 1, 목록 1)에서 (센 수 1, 목록 0)을 거쳐 (0, 0)이 되는 것을 보았다(`hbs_testkit.md`의 근거 표).

T026의 직접 관측(2026-11-17): 자기 시험 실행 파일만 Job에 넣고 조회한 자연 종료 40회 중 38회, 정지 상태의 자기 시험 상대를 종료한 40회 중 31회에서 나타났다. 69회 모두 종료 신호 뒤였고 중간 상태는 한 번의 조회뿐, 다음 조회는 빈 Job이었다. 이 탐침은 sleep·시간 제한 없이 진행했고 시간 자체는 측정하지 않았다. 작은 시험 상대 표본의 관측이며 장시간 커널 정리나 일반 프로세스에 대한 보장이 아니다.

근거: Microsoft [PID 목록 구조체](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_process_id_list)는 배정 수와 실제 반환 수를 따로 정의하고, [조회 함수](https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-queryinformationjobobject)는 성공 여부를 반환한다. 종료 중 두 필드가 일치한다는 보장은 문서에서 확인하지 못했다. 직접 관측에서는 정상 종료 64회 중 한 번 `success, assigned=1, returned=0`을 보았고 그때 해당 프로세스의 종료 핸들은 이미 signaled였다. 따라서 이전의 `missing process identifier`는 OS 실패가 아니라 제품의 잘못된 추론이었다. Job 내부 갱신 순서·불일치 지속 시간은 확정하지 않는다. `a_list_shorter_than_its_count_in_room_enough_completes_the_drain`은 이 응답(성공, 배정 수보다 적은 반환)을 정리에 주입하는 결정적 회귀 시험이다. 칸이 모자라면 넓혀 다시 묻고, 칸이 넉넉하면 오류도 재조회도 없이 완료한다. 자연 발생을 강제하는 OS API가 없어 관측 자체를 항상 재현하는 단정은 넣지 않았다.

정리의 다른 단위 시험(`src/windows.rs`): `every_member_listed_in_a_round_is_waited_for_even_when_the_next_list_omits_it`(한 회차의 구성원을 모두 고정한 뒤 끝내고, 부분 목록에서는 아무것도 끝내지 않는다), `a_member_ended_by_the_end_of_another_member_is_waited_for`(실제 중첩 kill-on-close Job), `a_drain_holds_handles_and_list_room_for_the_listed_members_only`(정리 도중 구성원을 계속 만드는 트리의 모형. 쥔 핸들은 가장 최근 목록을, 목록 칸은 직전 조회가 센 수를 넘지 않고, 아직 목록에 있는 끝난 구성원을 다시 끝내지 않는다), `partial_membership_and_real_query_errors_stay_distinct`.

`OwnedTree`도 완료 시간의 상한을 보장하지 않는다. 순회 중 아직 고정되지 않은 구성원은 계속 실행하며 새 프로세스를 만들 수 있다. Job 목록 순서를 보장하지 않으므로, 구성원이 계속 생기는 트리에서는 완료에 도달하지 못해 `terminate`·`wait`·`run`이 끝나지 않고 남은 트리가 계속 실행될 수 있다. 또한 프로세스 종료는 커널의 미완료 IO 정리가 끝나야 신호가 되므로 OS 종료 대기가 남을 수 있다.

종료·조회·대기 권한이나 OS 호출 실패를 정상 정리로 간주하지 않는다. 중간 OS 오류에서 순회를 멈추며, 나머지 구성원에는 종료 요청을 보내지 않으므로 계속 실행될 수 있다. 오류가 트리 종료 또는 종료 진행을 뜻하지 않는다. 이후 `Connection`을 놓거나 앱이 종료되어 마지막 Job 핸들이 닫힐 때 kill-on-close가 나머지 트리의 비동기 종료를 시작한다. 루트 정상 종료 경로에서는 정리 오류가 `wait`의 결과가 되지만, 남은 자손이 파이프를 쥐면 IO worker 회수 때문에 그 오류 자체도 아직 반환되지 않을 수 있다. 핸들 해제 자체는 모든 자손의 종료 완료를 기다리는 API가 아니다. 완료 확인은 오류 없이 끝난 `terminate` 또는 `wait`로 한다. T020 기준 20은 이 설명을 실제 순회 동작에 맞췄고(T014 r2 F5), 추가 기준 21은 위 조회의 변동 상태 처리만 고쳤다. 꾸러미 S1-3은 회차의 구성원을 모두 고정한 뒤 끝내는 것, 끝남을 본 핸들을 놓는 때, 변동 상태를 완료로 보는 것을 고쳤다. 종료 정책은 그대로다.

`Cooperative`의 자식이 EOF를 무시하거나 자손이 파이프를 계속 가지고 있으면 `wait`/`run`은 계속 대기할 수 있다. 타임아웃이나 강제 종료로 바꾸지 않는다. stdin 닫기/해제는 현재 진행 중인 쓰기 시스템 호출을 강제 중단하지 않는다. 자식이 읽지 않는 경우 그 쓰기와 IO worker도 자식의 읽기/종료까지 남을 수 있다. 호출 스레드는 이를 기다리며 막히지 않는다. 이 경우에도 큐와 프레임 메모리는 아래 한도 안이다.

Windows 외 OS를 컴파일 단계에서 막지 않는다. `Cooperative`는 표준 프로세스/파이프 동작을 쓴다. 콘솔 창 플래그는 적용하지 않는다. `OwnedTree`는 **실행 전에** `UnsupportedTreeTermination`을 반환한다. 단일 자식 kill로 대체하지 않는다. `SafeOnEof`도 같다(계약 31). 다른 OS 실행 검증은 다음 작업이다.

## 줄, 오류, 메모리와 한 번만 전송

한 메시지는 LF로 끝난다. CRLF이면 마지막 CR도 구분자로 제거한다. 그 밖의 CR이나 공백은 원문에 남는다. 송신 시에는 RawValue 내부의 문자열 밖 JSON 공백만 제거해 한 줄을 만든다. 문자열 내용·escape·숫자 토큰은 바꾸지 않는다. LF 없는 마지막 바이트는 `UnterminatedLine`이고 응답으로 수락하지 않는다.

| 입력/실패 | 종류 | 연결 동작 |
|---|---|---|
| JSON 아닌 줄, 빈 줄 | `InvalidJson` + 원문 발췌 | 다음 줄 계속 |
| 메시지 또는 error 객체에 겹친 키 | `DuplicateKey` + 객체 위치·키·원문 발췌 | 분류·응답 짝짓기·서버 응답 없이 다음 줄 계속 |
| 비 UTF-8 줄 | `InvalidUtf8` + 원래 바이트 발췌 | 다음 줄 계속 |
| jsonrpc가 문자열 2.0이 아님/누락 | `InvalidVersion` | 다음 줄 계속 |
| 배열(batch) | `BatchUnsupported` | 다음 줄 계속 |
| 모르는 id의 응답 | `UnknownId` | 사건으로 알리고 계속 |
| 이미 처리한 생성 id의 두 번째 응답 | `DuplicateResponse` | 사건으로 알리고 계속 |
| 응답의 result/error 양쪽 존재/양쪽 부재, 잘못된 error 객체 | `InvalidResponse` | 사건으로 알리고 계속. 해당 요청은 유효한 응답이나 연결 종료까지 대기 |
| 잘못된 메시지/ID/메서드/params 유형 | `InvalidMessage` | 사건으로 알리고 계속 |
| 줄 길이 초과 | `LineLimit` | 읽기 중단, 미완료 요청 모두 `NoResponse(Fault)` |
| LF 전에 EOF | `UnterminatedLine` | 같은 종료 규칙 |
| stdout EOF | `StdoutClosed` | 미완료 요청 모두 `NoResponse`. 자식 종료와는 별개 |
| 파이프 읽기/쓰기 실패 | `Read` / `Write` | 미완료 요청 모두 `NoResponse(Fault)`. 재전송 없음 |
| `Message`·`Fault` 수신 큐 초과/Events 해제 후 해당 사건 도착 | `QueueFull` | 미완료 요청 종료. 기존 큐와 누락 알림 뒤 예약된 마지막 오류 사건 하나. stdout 수신은 중단하며 stderr는 계속 비우고 센다 |
| 수신 payload가 15개 이상일 때 또는 Events 해제/종료 뒤 stderr 도착 | `StderrDropped` / 누적 `StderrLoss` | stderr 바이트를 버리고 센다. 이것만으로 연결을 끝내지 않는다. 사건 수신이 가능한 동안 누락 알림을 보내며, 해제 또는 마지막 사건 뒤의 누락도 `stderr_loss()`에 남는다 |
| 송신 큐 초과, 대기/미소비 응답 한도 | `QueueFull` / `PendingLimit` | 새 메시지를 보내기 전에 거절. 기존 연결 유지 |
| ID 범위 소진 | `IdExhausted` | 새 요청 거절. 기존 ID 재사용 없음 |
| 종료된 연결에 송신 | `Closed` | 새 메시지 없음 |
| 프로세스 생성/OS/worker 실패 | `Spawn` / `OperatingSystem` / `Worker` | 원인 값 반환. 다른 경로나 기본값으로 대체하지 않음 |

원문이 있는 프로토콜 오류는 앞 512바이트를 가진다. 로그 파일은 만들지 않는다. 원문/진단은 상대가 보낸 내용이므로 호출자가 저장·표시할 때 필요한 정보 보호를 적용해야 한다. 이 계층은 도메인 필드나 credential 이름을 알지 않는다.

고정 한도(ST-3):

| 대상 | 한도와 이유 |
|---|---|
| 한 줄 | `MAX_LINE_BYTES = 256 KiB`, LF/CRLF 제외. 큰 구조화 응답을 수용하되 외부 줄 하나로 메모리가 계속 늘지 않게 한다. reader는 4 KiB씩 읽고 최대 한도+CR 한 바이트만 보관한다 |
| 수신 사건 | `EVENT_CAPACITY = 16` payload. 페이로드 약 4 MiB에 파싱 메타데이터가 추가된다. `Message`·`Fault`는 16칸이 차면 명시적 `QueueFull`로 종료한다. stderr는 큐 길이가 15 미만일 때만 수락하여 뒤따르는 엄격한 사건 하나의 자리를 남긴다. 조각은 각각 최대 4096바이트다. 누락 알림과 마지막 사건은 payload 한도 밖이다. 누락 계수는 각 항목 앞의 고정 크기 값 최대 16개, 큐 뒤의 미통지 값 하나와 누적값 하나로 보관하며 버린 바이트는 보관하지 않는다 |
| 송신 대기열 | 16개와 현재 쓰는 한 프레임. 초과 시 즉시 거절 |
| 요청/미소비 응답 | `MAX_PENDING_REQUESTS = 32`. 응답이 도착했어도 future가 아직 소비되지 않았으면 한 자리를 차지한다. future를 먼저 버렸어도 응답/EOF 전에는 자리를 유지한다 |
| CLI 캡처 | `MAX_CAPTURE_BYTES = 8 MiB`씩 stdout/stderr. 초과 시 버퍼 증가를 멈추고 계속 읽어 파이프를 비운 뒤 `CaptureLimit`을 반환한다. 잘린 값을 완전한 결과로 주지 않는다 |

이 값은 외부 서버의 크기 보장이 아니다. 모두 코드 상수이며 설정/환경 변수로 바꾸지 않는다. 작은 한도를 인자로 넣는 내부 reader/capture 시험으로 경계 동작을 검증한다. 호출자가 이미 받아 보관한 `Message`나 입력 `RawValue`의 수명은 호출자 소유다.

요청 ID는 연결마다 문자열 `rpc:1`, `rpc:2`, ... 순서다. 정상 응답, 오류 응답, future 포기 뒤에도 다시 쓰지 않는다. 완료 ID 집합을 무한히 보관하지 않고 단조 카운터와 미완료 목록으로 늦은/중복 응답을 구분한다. 문자열과 숫자 id를 강제 변환하지 않는다.

이 계층에는 재시도·재전송·재연결이 없고 타이머 스레드도 없다. 기한은 이 계층이 정하지 않는다: 호출자가 `wait_until`에 준다(계약 20). 기한이 지나도 요청은 그대로 대기 중이다. 부분 쓰기 실패도 메시지를 처음부터 보내지 않는다. 요청 future를 포기하는 일은 원격 취소 요청이 아니다. 전송 완료를 확인하지 못한 요청은 성공·오류 응답과 다른 `NoResponse`이며, 그 결과를 어떻게 확인하고 복구할지는 상위 계층의 일이다(I7).

## 수용 기준과 증거

아래는 T014 기준 번호다. `transport::` 접두사는 `tests/transport.rs`의 시험이다(뒤에 바뀜, main `e7fef78`: 모듈 `transport`, `tests/transport/mod.rs`. 시험의 전체 이름도 `transport::`로 시작한다).

| 기준 | 상태 | 증거 |
|---|---|---|
| 1 argv/특수 문자/entry 인자 | 이번에 테스트로 보임 | `argv_unicode_environment_and_hidden_console` |
| 2 한글·공백 실행 경로/CWD | 이번에 테스트로 보임 | 같은 시험, 시험 상대 exe를 target 하위로 복사 |
| 3 실행 전 경로 거절 | 이번에 테스트로 보임 | `rejects_launch_before_spawn_and_keeps_original_paths` |
| 4 콘솔 없음 | 이번에 테스트로 보임 | argv 시험의 시험 상대 자신 GetConsoleWindow=null, `both_policies_isolate_a_windowless_console_with_inheritance_control`. 창 없는 전용 콘솔을 가진 부모 시험 상대에서 플래그 없는 자식은 콘솔을 공유함을 대조하고, 두 실제 실행 정책의 자식은 각자 독립된 콘솔과 GetConsoleWindow=null임을 확인 |
| 5 환경 두 정책 | 이번에 테스트로 보임 | argv 시험과 `inherited_environment_preserves_and_overrides` |
| 6 stdout/stderr 분리 | 이번에 테스트로 보임 | `captures_bytes_stderr_numeric_exit_and_true_empty_output`, `rpc_stderr_is_separate_and_complete` |
| 7 끝까지 실행/빈 출력/임의 바이트/종료 코드 | 이번에 테스트로 보임 | capture 시험, 4와 0xffffffff 원래 값, `capture_limit_is_explicit_and_drains_the_source` |
| 8 양방향 요청·알림·응답 | 이번에 테스트로 보임 | `reordered_responses_unique_ids_and_last_reply_survive_exit`, `duplex_ids_precision_extensions_and_explicit_notification` |
| 9 id 비재사용/종류 | 이번에 테스트로 보임 | 위 시험과 `pending_capacity_and_id_history_are_bounded` |
| 10 숫자/모르는 필드/error 보존 | 이번에 테스트로 보임 | duplex 시험, `raw_message_is_the_lossless_extension_surface`, pretty payload 단위 시험 |
| 11 잘못된 입력 구분 | 이번에 테스트로 보임 | `malformed_input_is_visible_and_connection_continues`, parser 단위 시험 |
| 12 길이/CRLF/LF | 이번에 테스트로 보임 | `bounded_frames_and_endings`, `oversized_line_and_unread_events_are_bounded_and_fatal` |
| 13 재전송 없음 | 이번에 테스트로 보임 | `requests_are_sent_once_and_dropping_wait_does_not_send_cancel`, `write_failure_ends_pending_without_retry`, 시험 상대의 수신 journal |
| 14 EOF와 마지막 응답 | 이번에 테스트로 보임 | `all_pending_finish_on_stdout_eof_before_process_exit`, stdout-close/reordered 시험 |
| 15 future 포기가 취소를 보내지 않음 | 이번에 테스트로 보임 | requests-once 시험에서 수신 journal 전체 대조 |
| 16 실행 시 두 종류 | 이번에 테스트로 보임 | 종료·capture 취소 시험들 |
| 17 소유 트리 종료/drop/호스트 종료 | 이번에 테스트로 보임 | `owned_tree_explicit_drop_and_owner_process_exit_reap_descendants`, `owned_root_exit_reaps_stdout_holding_descendant_before_wait_and_ended`, `owned_capture_reaps_stdout_holding_descendant_on_root_exit`. 완료 포트 없는 빈 Job도 단위 시험으로 확인 |
| 18 강제 종료 금지 | 이번에 테스트로 보임 | `cooperative_close_drop_and_caller_unwind_never_force_termination`, oversized/write-failure/stdout-close 시험, `cancelling_capture_future_obeys_the_launch_policy` |
| 19 정상 종료 | 이번에 테스트로 보임 | `close_stdin` 뒤 `wait`와 code=0 대조 |
| 20 남은 시험 상대 없음 | 이번에 테스트로 보임 | Fixture Drop, 소유 Job 구성원 종료 대기와 빈 목록 확인, 직접 받은 PID의 프로세스 핸들에 대한 종료 사건. 이름 검색 없음 |
| 21 시험 상대는 제품에서 제외 | 이번에 테스트로 보임 및 빌드 확인 | 시험 상대는 integration test 내부. Cargo bin/example/feature/build script 없음. release 라이브러리 및 패키지 target 확인은 T014 작업 기록 |
| 22 허용 의존과 gate | 이번에 테스트로 보임 및 gate 확인 | Cargo manifest/lock, T014 작업 기록의 normal tree·라이선스 |
| 23 비동기 대기 | 이번에 테스트로 보임 | 모든 transport 시험의 future/stream 대기. capture future 취소는 waker로 전달 |
| 24 설명 문서 | 이번 제안에 포함 | 이 문서와 컴파일되는 public surface/fixture |

이 절이 보이지 않은 것: 실제 에이전트/MCP/ACP 연결, node 실행, ACP 초기화·개정 협상, 사용자 MCP 상속 차단, 다른 OS 검증. MCP 초기화·개정 협상의 시험 상대 검증은 아래 T020 절에 있다. 시험 상대 통과는 실제 상대와의 연결을 확인한 것이 아니다.

## 시험 상대 위치와 호출자가 가정하면 안 되는 것

시험 상대는 `tests/support/peer.rs`의 `support::peer::entry`이며 `tests/transport.rs`를 빌드한 Cargo test 실행 파일 자신이다(뒤에 바뀜, main `e7fef78`: `tests/hbs_rpc.rs`를 빌드한 실행 파일이다. `support`는 그 뿌리의 모듈이라 상대의 이름은 그대로 `support::peer::entry`다). 실행 시 `--exact support::peer::entry --nocapture --quiet --`와 시험 전용 가짜 환경을 사용한다. libtest의 시작 두 줄도 `InvalidJson` 사건으로 대조하며 제품에서 숨기지 않는다. 별도 exe target을 추가하지 않아 제품에 링크되거나 설치 대상으로 선택될 실행 파일이 없다. 프로세스를 띄우는 시험은 모두 `hbs_testkit::supervise`의 작업자로 돈다(계약 47, 공통 부분은 `tests/support/kit.rs`). 시험이 쓰는 파일은 그 사례 폴더(해당 worktree의 `target\testkit\case-*`) 안에만 있고, 사례가 통과하면 감독 쪽이 폴더를 지운다. 자손도 같은 시험 상대뿐이다. 제품 라이브러리에 시험 환경 스위치가 없다.

호출자는 응답이 반드시 온다거나 stdout이 JSON뿐이라고 가정하면 안 된다. stdin EOF가 자식 종료를 보장하지 않는다. 전송 오류·JSON-RPC 오류 응답·취소·도메인 실패를 같게 취급하지 않는다. 종료 코드나 result에 성공/PASS 뜻을 부여하지 않는다. 요청을 이 계층이 다시 보내 주지 않는다. 수신 사건을 소비하지 않고도 계속 요청을 쌓을 수 있다고 가정하지 않는다.

종료 신호를 받았다고 프로세스가 끝났다고, `Ended`가 곧 온다고, 모든 사건을 받았다고 가정하면 안 된다. 신호는 최초 전송 종료 이유만 알린다. 자식·IO 회수는 `wait`, 사건의 원문과 순서는 `Events`의 별도 계약으로 확인한다.

stderr가 모두 전해진다고 가정하지 않는다. `StderrDropped`를 연결의 오류나 끝으로 취급하지 않는다. 아직 stderr 누락이 없다는 이유로 사건을 늦게 비워도 된다고 가정하지 않는다. `Message`와 `Fault`는 여전히 수신 큐가 넘치면 연결을 끝낸다. 누락 계수는 바이트 양만 나타내며 내용의 뜻이나 중요도를 알려 주지 않는다.

OwnedTree의 종료 순회가 남은 구성원을 미리 정지시킨다고 가정하지 않는다. 계속 생성되는 트리의 종료 완료, Job 목록 순서, 중간 OS 오류 뒤 나머지 구성원에 종료 요청이 도달했다는 보장도 없다. 정리 오류 뒤에는 위 종료 정책에 따라 소유 핸들의 수명을 판단해야 한다.

`Events`가 항상 `Ended`로 끝난다고 가정하지 않는다. `Message`·`Fault` 수신 큐 초과는 마지막 `Fault(QueueFull)` 뒤 `None`이며 `Ended`가 없다. 보통의 마지막 사건은 `Ended`다. 두 경우 모두 마지막 사건을 반환하는 순간까지 센 누락을 그 사건보다 먼저 모두 알린다. 이 경계는 마지막 사건 반환과 stderr 계수가 공유하는 같은 잠금 안에서 결정한다. 그 뒤에도 stderr를 비우지만 스트림은 다시 열리지 않으며, 이후 누락은 `Connection::stderr_loss()`로 조회한다. 스트림 종료가 프로세스 종료 완료를 의미하지도 않는다.

`Events`를 해제한 경우에는 이후 사건을 받을 수 없다. 큐에 남은 미소비 stderr도 버린 양에 더하되 이미 센 누락을 다시 더하지 않는다. 프로세스와 IO 회수 결과는 별도로 `Connection::wait`에서 확인하고, `wait` 완료와 `Events`의 완전 소비 또는 해제 뒤 `stderr_loss()`를 읽으면 최종 누락량을 얻는다. 누적 계수의 `overflowed`는 한번 참이 되면 유지된다. `oversized_line_and_unread_events_are_bounded_and_fatal`은 메시지 큐 초과 뒤 `Ended` 없이 끝나며, 나중에 프로세스를 회수해도 스트림이 다시 열리지 않음을 확인한다.

종료 구현의 OS 계약: [Job 알림의 비보장](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_associate_completion_port), [Job 구성원 목록](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_process_id_list), [핸들의 Job 소속 확인](https://learn.microsoft.com/en-us/windows/win32/api/jobapi/nf-jobapi-isprocessinjob), [프로세스 종료와 핸들 대기](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-terminateprocess).

구현 근거: [Rust Command](https://doc.rust-lang.org/std/process/struct.Command.html), [Microsoft Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects), [serde_json RawValue](https://docs.rs/serde_json/1.0.154/serde_json/value/struct.RawValue.html). 외부 소스 코드를 가져오지 않고 API 계약을 참고해 작성했다.

## 장비용 추가 (계약 20)

`hbs.exe`가 어댑터와 시뮬레이터(`hbs-sim.exe`)에 기한을 두고 말하고 safe 요청을 언제나 내보낼 수 있게 하며, 띄워진 쪽이 자기 stdio로 요청을 받으면서 하던 일과 무관하게 EOF를 보게 하는 추가다. 근거: 설계 [4장](../design/04-packs.md)의 프로토콜 규칙(모든 호출에 기한, EOF를 보는 스레드는 장비 IO와 독립, 큐의 우선순위와 `hbs_rpc`의 예약 칸), [7장](../design/07-engine.md)(호스트는 스레드를 쓰고 `hbs_rpc`의 future를 호출 스레드에서 기다린다), [11장](../design/11-modules.md)의 `hbs_rpc` 행, [12장](../design/12-migration.md)의 1단계 물결 1. 불변식과 규칙: I7, I8, HB-1, HB-2, ST-3, TS-11, TS-14. 결정: OD-37(받는 쪽 분류), OD-38(기다림의 자리). 이 절이 적지 않은 것은 계약 10의 규칙을 따른다.

### 이 단계의 상태

| 표면 | 지금 |
|---|---|
| `wait_until`, `Elapsed` | 동작한다 |
| `Lane`, `Intake`, `DevicePolicy`, `DropCount`, `Reaped`, `Event::Dropped`, `EndReason::InputClosed`, `ErrorKind::AlreadyServing` | 값 타입. 그대로 쓴다 |
| `Connection::dropped()` | 동작한다. `connect`로 만든 연결에서는 늘 0이다 |
| `connect_device`, `Connection::request_in`, `Connection::reap_within`, `serve_stdio`, `Server`(`respond`, `close_output`, `end_reason`, `termination`) | 동작한다. 1단계 물결 1의 `hbs_rpc` 꾸러미(S1-3)가 이 절의 규칙대로 채웠다 |

시험은 아래 "시험"에 있다. 계약 20의 표면에는 "이 단계에 없음" 오류 갈래가 없다. 계약 29a의 골격이 그 갈래(`ErrorKind::NotInThisStage`)를 다시 들였고, 물결 1a의 `hbs_rpc` 꾸러미(S2-N2)가 본문을 채우며 지웠다(아래 "묶음 B의 추가 (계약 29a)"). 계약 31의 골격이 그 갈래를 다시 들였고 S3-N1이 본문을 채우며 지웠다(아래 "SafeOnEof와 장비 연결의 넓힘 (계약 31과 단위 33a)"의 "이 단계의 상태").

### 공개 표면

| 표면 | 계약 |
|---|---|
| `Lane` | `Urgent`, `Kick`(단위 33a), `Flow`(계약 29a), `Normal`. `#[non_exhaustive]`. 변형의 순서(`Urgent < Kick < Flow < Normal`)가 보내는 순서다 |
| `Intake` | `Urgent`, `Normal`, `Lossy`. 받은 메시지 하나의 분류 |
| `DevicePolicy { classify: fn(&Message) -> Intake, reserve: usize }` | 호출자의 분류표. 이 크레이트는 메서드 이름을 모른다. `Event::Message`가 될 받은 메시지(요청과 알림)마다 한 번 묻는다. 자기 요청의 응답은 그 `PendingResponse`로 가므로 묻지 않는다. `reserve`는 계약 31의 받는 큐 여유 칸이고, 0이 이 절의 받는 규칙이다(아래 계약 31 절) |
| `connect_device(spec, policy).await` | `(Connection, Events)` 또는 `Error`. `connect`의 실행 규칙(실행 파일, CWD, 환경, 종료 정책, 스레드 넷)에 아래 받는 쪽 분류를 더한다. 받아들이지 않는 `reserve`는 띄우기 전에 거절한다(계약 31) |
| `Connection::request_in(&mut self, lane, method, params)` | 칸을 고른 요청. `Lane::Normal`은 `request`와 같다. 거절은 보내기 전이고 `request`와 같은 종류를 쓴다. `Lane::Flow`는 계약 29a 절에 있다 |
| `Connection::reap_within(&self, limit)` → `Reaped` | `Exited(Exit)`, `Unsettled { exit, failure }`, `StillRunning`, `Failed(Error)`(아래 「한도 있는 회수」) |
| `Connection::dropped(&self)` → `DropCount` | 연결이 버린 것의 누적값 사본. `stderr_loss()`와 같은 방식이다 |
| `serve_stdio(policy)` | 이 프로세스의 stdin과 stdout을 받는 쪽 연결로 쓴다. `(Server, Events)` 또는 `Error`. 받아들이지 않는 `reserve`는 표준 입출력을 쥐기 전에 거절한다(계약 31) |
| `Server` | 복제할 수 없다. `respond(&Id, Outcome)` → `Receipt`, `close_output()`, `end_reason()`, `termination()`. 알림을 보내는 `notify`는 계약 29a 절에 있다 |
| `DropCount` | `messages`(버린 `Lossy` 메시지), `faults`(버린 형식 위반 사건), `overflowed`. 기본값은 0, 0, 거짓 |
| `wait_until(&mut future, limit)` | `Result<F::Output, Elapsed>`. `F: Future + Unpin`을 빌린다 |
| `Elapsed` | 한 번의 `wait_until`에서 limit이 먼저 지났다. 상대에 대해서는 아무것도 말하지 않는다 |
| 넓힌 열거 | `Event::Dropped(DropCount)`, `EndReason::InputClosed`, `ErrorKind::AlreadyServing` |

### 받는 쪽 연결 (서버 루프)

- `serve_stdio`는 프로세스마다 한 번 성공한다. 프로세스의 stdin과 stdout은 하나뿐이다. 호출마다 먼저 정책의 `reserve`를 본다(계약 31): 받아들이지 않는 `reserve`(`EVENT_CAPACITY` 이상은 `InvalidReserve`. 0부터 15까지 받아들인다)는 한 번만 성공하게 하는 표시를 보지도 쓰지도 않고 거절한다. 그다음 그 표시를 본다: 받아들이는 정책의 호출은 이미 한 번 성공한 프로세스에서 첫 `Server`를 놓은 뒤에도 `AlreadyServing`이다. 그래서 이미 서빙하는 프로세스에서도 받아들이지 않는 `reserve`의 호출에는 `AlreadyServing`이 아니라 그 `reserve`의 거절이 온다.
- 이 프로세스에 표준 입력이나 표준 출력 핸들이 없으면 `serve_stdio`는 `OperatingSystem`으로 거절한다. 그대로 두면 읽기는 EOF가 되고 쓰기는 조용히 버려지기 때문이다. stdin 읽기 스레드를 띄우기 전에 실패한 호출(핸들 없음, 읽기 스레드를 만들지 못함)은 한 번만 성공하게 하는 표시를 풀어 둔다. 그래서 다음 호출이 다시 시도할 수 있다. 읽기 스레드를 띄운 뒤에 실패하면(stdout 쓰기 스레드를 만들지 못함) stdin은 이미 쓰였으므로 표시는 그대로이고 그 뒤의 호출은 `AlreadyServing`이다.
- 부모의 요청과 알림은 도착 순서대로 `Event::Message`로 온다. 호출자는 요청의 `id`로 `respond`한다. 답은 `respond`를 부른 순서로 쓴다. 송신 대기열은 계약 10의 16칸과 그 한도, 거절 규칙 그대로다.
- 받는 줄의 규칙(줄 한도, CRLF, 형식 위반 표, 읽기를 끝내는 사건)은 계약 10과 같다. 큐에 넣는 규칙은 아래 "받는 쪽 분류"를 따른다. 이 단계의 받는 쪽은 요청을 보내지 않으므로 받은 응답은 짝지을 요청이 없는 `UnknownId`다.
- stdin의 EOF는 `EndReason::InputClosed`다. stdin을 읽는 스레드가, 호출자의 스레드가 무엇을 하든(장비 IO에 막혀 있어도) `termination()` 신호를 깨우고 `Events`에 알린다(설계 4장: EOF를 보는 스레드는 장비 IO와 독립). `Events`에서는 EOF 앞에 받은 메시지가 모두 먼저 오고 `Ended(InputClosed)`가 마지막에 온다. 읽기 실패와 수신 큐 초과는 계약 10과 같다.
- 입력이 끝나도 출력은 열려 있다. `respond`는 `close_output()`이나 쓰기 실패까지 쓴다. 그래서 호출자는 EOF 앞에 받은 요청에 다 답한 뒤에 EOF에 따라 움직일 수 있다(계약 44의 시뮬레이터 호스트).
- `close_output()`은 받아 둔 답을 다 쓴 뒤 출력을 닫는다. 그 뒤의 `respond`는 `Closed`(detail `stdout closed`)다. 메시지를 만들지 않는다.
- Windows에서 출력을 닫는 것은 이 프로세스의 표준 출력 핸들을 실제로 닫는 것이다. 그래서 부모가 EOF를 본다. 닫기 전에 표준 출력 자리를 비운다(`SetStdHandle`). 그 뒤의 `print!`는 오류 없이 버려지고, Windows가 그 핸들 값을 다른 객체에 다시 주어도 거기에 쓰지 않는다. 표준 오류가 같은 핸들이면 그 자리도 비운다. 그때는 그 뒤의 `eprintln!`과 panic 문구도 버려진다. 답의 프레임은 표준 출력의 잠금 하나 안에서 쓰고 비우므로, 다른 스레드의 `print!`가 프레임 가운데를 끊지 못한다. Windows 밖에서는 쓰기만 멈추고, 파일 기술자는 프로세스가 끝날 때 닫힌다(다른 OS는 검증하지 않았다).
- `Server`를 놓으면 `close_output()`과 같다. 받아 둔 답을 쓴 뒤 출력을 닫는다. 놓을 때 닫지 않으면 아무도 답할 수 없는데 쓰기 스레드가 표준 출력을 쥔 채 남기 때문이다. 입력은 끝까지 계속 읽어 호출자가 가진 `Events`에 넘긴다.
- 받는 쪽의 쓰기 실패는 계약 10처럼 전송을 끝낸다. 그것이 처음 이유이면 끝난 이유는 `Fault(Write)`이고 `operation`은 `stdout`이다. 같은 `Fault` 사건이 오고 그 뒤의 `respond`는 `Closed`다. 출력을 닫다가 실패해도 같다(`operation`은 `close stdout`). 입력의 끝(EOF, 읽기 실패, 수신 큐 초과)은 출력을 닫지 않는다. 읽기 오류의 `operation`은 `stdin`이다.
- `end_reason()`과 `termination()`은 계약 10의 규칙이다. 처음 정해진 이유 하나를 덮어쓰지 않는다. 신호는 사건 소비와 무관하게 깨어나고, 관측자 하나를 놓아도 다른 관측자에 영향이 없다.
- 받는 쪽은 답과 알림을 보낸다. 알림을 보내는 `Server::notify`는 계약 29a가 더했다(아래 "묶음 B의 추가 (계약 29a)"의 "보내는 칸 (넓힘)"). `respond`와 같은 송신 대기열로 부른 차례대로 쓴다. 받는 쪽이 요청을 보내는 것은 묶음 D(계약 39)의 일이고 이 크레이트에 아직 없다.

### 보내는 칸

- 송신 대기열은 계약 10의 16칸을 그대로 두고 `Urgent` 전용 칸 하나를 더 둔다. 쓰는 스레드는 `Urgent`를 먼저 꺼내고, 한 칸 안에서는 넣은 순서다. 이미 쓰고 있는 프레임은 끊지 않는다.
- 계약 10의 `request`, `notify`, `respond`와 `Server::respond`는 `Normal`이다.
- 대기 요청 한도 `MAX_PENDING_REQUESTS`(32)는 `Normal` 요청과 계약 29a의 `Flow` 요청을 함께 센다(아래 "묶음 B의 추가 (계약 29a)"). `Urgent`는 자기 대기 칸 하나를 따로 가진다. 그래서 `Normal` 요청 32개가 걸려 있어도 긴급 요청 하나는 받는다. 기한이 지난 요청도 응답이나 전송 종료까지 자리를 지키므로, 이 칸이 없으면 safe 요청이 거절될 수 있다.
- 긴급 대기 칸이 차 있으면(응답이 오지 않았거나 그 응답을 아직 소비하지 않은 긴급 요청이 있으면) 다음 긴급 요청은 보내기 전에 `PendingLimit`으로 거절한다. 기다렸다 보내거나 앞의 것을 다시 보내지 않는다(I7).
- 긴급 요청도 같은 id 열(`rpc:1`, `rpc:2`, ...)을 쓴다.
- 칸은 `connect`와 `connect_device`로 만든 연결에 모두 있다. `Urgent`를 쓰지 않는 호출자에게는 계약 10과 달라지는 것이 없다.
- `Urgent`와 `Normal` 사이의 `Flow` 칸은 계약 29a가 더했다(아래 "묶음 B의 추가 (계약 29a)"). `Urgent`와 `Flow` 사이의 `Kick` 칸은 단위 33a가 더한다(아래 계약 31 절).

### 받는 쪽 분류 (꾸러미 S1-C의 결정 OD-37)

`DevicePolicy`를 준 연결(`connect_device`, `serve_stdio`)에만 있다.

| 받은 것 | 받는 큐에 넣는 규칙 |
|---|---|
| `Urgent`로 분류한 메시지 | 16칸이 차 있어도 예약 칸 하나를 더 쓸 수 있다. 예약 칸까지 차 있으면 `Normal`의 넘침과 같다 |
| `Normal`로 분류한 메시지, 해석된 메시지에 대한 사건(`UnknownId`, `DuplicateResponse`), 읽기와 쓰기를 끝내는 사건 | 계약 10과 같다. 16칸이 넘치면 마지막 `Fault(QueueFull)`로 연결이 끝난다 |
| `Lossy`로 분류한 메시지, 프로토콜 메시지가 아닌 줄의 사건(`Message::parse`가 거절한 줄: `InvalidUtf8`, `InvalidJson`, `DuplicateKey`, `BatchUnsupported`, `InvalidVersion`, `InvalidMessage`, `InvalidResponse`) | 받는 큐에 정해진 여유 칸이 비어 있을 때만 넣는다. 아니면 버리고 센다(`messages`, `faults`). 버림은 연결의 끝이 아니다 |
| 자식의 stderr(`connect_device`) | 계약 10과 같다 |

- 분류는 도착 순서를 바꾸지 않는다. 받는 큐에 든 사건은 받은 순서대로 `Events`에 온다. 예약 칸에 든 `Urgent` 메시지도 그 앞에 받은 사건 뒤에 온다. 예약 칸은 큐의 앞자리가 아니라 `EVENT_CAPACITY` 밖의 한 칸이다. 큐가 차 있지 않으면 `Urgent` 메시지는 보통 칸에 든다(꾸러미 S1-C 결정 13절, 꾸러미 S1-3의 요청 1).
- 여유 칸은 넣기 전에 본다. 받는 큐의 빈칸(`EVENT_CAPACITY`에서 큐에 있는 수를 뺀 것)이 여유 칸 수 이상일 때만 넣는다. 그래서 빈 큐에는 손실 허용 항목이 `EVENT_CAPACITY - 여유 칸 수 + 1`개까지 들어간다.
- 버린 수는 다음에 넘기는 사건보다 먼저 `Event::Dropped(DropCount)`로 알린다. 값은 앞의 `Dropped` 뒤에 버린 수다. 마지막 사건 앞에서도 남은 버림을 먼저 알린다. `Dropped`는 받는 큐의 칸을 쓰지 않는다(`StderrDropped`와 같은 방식).
- `dropped()`는 누적값이다. 수가 `u64`를 넘으면 그 값은 `u64::MAX`인 하한이고 `overflowed`가 참이다. 누적값의 `overflowed`는 한 번 참이 되면 유지된다.
- `Events`를 놓을 때 큐에 남아 있던 손실 허용 항목은 `dropped()`에 세지 않는다. 분류 규칙이 버린 것이 아니라 호출자가 스트림과 함께 놓은 것이다.
- `Events`를 놓은 뒤 도착한 손실 허용 항목은 버리고 누적값에만 센다. 연결을 끝내지 않는다. 그 뒤 도착한 `Normal`·`Urgent` 사건은 계약 10처럼 `QueueFull`로 연결을 끝낸다.
- 여유 칸의 수는 코드 상수이고 이유를 그 주석에 적는다(ST-3).
- 이 표는 `DevicePolicy::reserve`가 0일 때다. 0보다 크면 손실 허용 항목과 stderr 조각이 받는 큐의 마지막 `reserve`칸을 쓰지 않는다(계약 31, 아래 "받는 큐의 여유 칸 `reserve`").
- **받는 차례 (계약 29a의 보장).** 받은 줄은 읽기 스레드 하나가 읽은 차례대로 하나씩 다룬다. 한 줄의 사건은 다음 줄을 읽기 전에 받는 큐에 들거나 버린 수로 세어진다. 그래서 요청의 future(`PendingResponse`)가 그 응답(`Ok(Message)`)으로 준비되는 것은, 그 응답보다 먼저 읽은 줄(요청, 알림, 짝 없는 응답, 형식 위반 줄)의 사건이 모두 `Events`에 들었거나 버린 수로 세어진(`Dropped`, `dropped()`) 뒤다. 응답을 받은 뒤 `Events`를 비우는 호출자는, 상대가 그 응답보다 먼저 쓴 메시지를 모두 사건으로 받거나 버린 수로 안다. 이 보장은 분류표가 없는 `connect`의 연결에도 있다(거기서는 버리는 것이 없다). stderr는 다른 파이프라 이 차례 밖이다. 묶음 B의 호스트가 여기에 기댄다: 시간을 묻는 요청의 답보다 먼저 쓴 사건과 장벽의 답보다 먼저 쓴 사건을 그 답과 함께 본다(계약 29).

**계약 10 보장의 수정.** `architecture/interfaces.md` 4.10의 "어긋난 입력은 버리지 않고 구분되는 오류로 올린다"는 장비 연결에서만 위 표처럼 바뀐다. 설계 4장이 요구한다: 형식 위반 줄, `log`, stderr가 safe와 cancel을 굶기지 못하게 한다. `connect`로 만든 연결은 예전 보장을 지킨다. 아무것도 버리지 않고, `dropped()`는 늘 0이며, `Dropped` 사건이 없다. `architecture/interfaces.md` 4.10절은 이 예외를 함께 적는다(꾸러미 S1-C의 결정 OD-37).

### 기한 있는 대기 (꾸러미 S1-C의 결정 OD-38)

- `wait_until(&mut future, limit)`은 호출 스레드에서 future를 구동한다. 준비되면 `Ok(출력)`, limit이 먼저 지나면 `Err(Elapsed)`다.
- future를 빌린다. `Elapsed` 뒤에도 호출자가 `PendingResponse`를 그대로 가진다. 요청은 대기 중이고 대기 칸도 그대로다. 취소도 재전송도 없고, 늦은 응답은 같은 future에 온다(I7, HB-2).
- limit은 호출한 때부터 단조 시계(`std::time::Instant`)로 잰다. 벽시계가 움직여도 바뀌지 않고, 스레드가 깰 때마다 다시 시작하지 않는다.
- 타이머 스레드도 런타임도 없다. 폴링 사이에 호출 스레드는 future의 waker가 깨우거나 남은 시간이 지날 때까지 멈춘다(park). 까닭 없이 깨면 다시 폴링할 뿐이다.
- future는 limit을 보기 전에 폴링한다. limit이 0이어도 한 번은 폴링한다. 스레드가 깰 때마다 limit을 보기 전에 다시 폴링하므로, 멈춰 있는 동안 와 있는 결과는 그사이 limit이 지났어도 `Elapsed`가 아니라 결과로 돌아온다.
- `wait_until`은 넘긴 future만 구동한다. 그동안 `Events`를 비우는 것은 호출자의 일이다. 같은 future에 묶거나 다른 스레드에서 소비한다(계약 10).
- 기한 없는 대기는 이 크레이트에 두지 않는다. gpui 없는 호스트 가운데 그것이 필요한 것(`hbs_simhost`)은 `architecture/dependencies.md`의 `block_on` 예외를 쓴다. 엔진 호스트는 기한 없이 기다리지 않는다.

### 한도 있는 회수

- `reap_within(limit)`은 `wait`이 주는 것을 호출 스레드에서 limit까지 기다린다. `wait`은 셋을 차례로 기다린다: 자식 프로세스의 종료, 그 Job에 남은 구성원의 정리(`Cooperative`에는 없다), IO worker 회수(파이프의 끝). 셋이 다 오지 않으면 자식 프로세스 자신의 종료(`process_exit()`)를 기다림 없이 한 번 본다(꾸러미 SIM-REAP).

| 답 | 뜻 |
|---|---|
| `Exited(Exit)` | `wait`의 성공. 셋이 다 끝났다 |
| `Unsettled { exit, failure }` | 자식 프로세스는 끝났고(`exit`), 나머지는 확인되지 않았다: Job의 구성원이 남아 무엇을 쥐고 있을 수 있고, 파이프를 끝까지 읽지 못했을 수 있다. `failure`가 `None`이면 limit이 먼저 지났고, `Some(오류)`면 `wait`이 그 오류로 끝났다 |
| `StillRunning` | limit이 먼저 지났고 자식의 종료를 보지 못했다 |
| `Failed(Error)` | `wait`(또는 종료의 관찰)이 오류이고 자식의 종료를 보지 못했다 |

- 앞에는 limit이 먼저 지나면 자식이 끝났어도 `StillRunning`이었고, 자식이 끝난 뒤의 정리 오류도 `Failed`였다. 그래서 쓰는 쪽이 끝난 프로세스를 끝나지 않았다고 말했다.
- 장비를 쥘 수 있는 프로세스(드라이버)의 끝은 `Exited`만 확인한다. `Unsettled`에서 잠금을 풀지 않는다.
- 어느 답도 아무것도 바꾸지 않는다. 종료 요청, stdin 닫기, Job 해제가 없다. 나중에 다시 `reap_within`이나 `wait`으로 기다릴 수 있다.
- `Cooperative` 자식은 어떤 결과에서도 강제 종료하지 않는다(I8, HB-1). `OwnedTree`의 정리는 계약 10의 종료 정책 그대로다.
- stdin을 닫지 않는다. 정상 종료를 기다리려면 먼저 `close_stdin()`한다.

### 스레드 모델

- 띄운 연결(`connect`, `connect_device`)은 호스트 스레드 넷을 쓴다. stdout 읽기, stderr 읽기, stdin 쓰기, 자식 회수다(설계 4장).
- 받는 쪽 연결(`serve_stdio`)은 둘을 쓴다. stdin 읽기와 stdout 쓰기다. EOF는 stdin 읽기 스레드가 본다.
- `wait_until`과 `reap_within`은 호출 스레드에서 돈다. 스레드를 더 만들지 않는다.
- 호출자는 응답을 기다리는 동안에도 `Events`를 계속 소비한다(계약 10).

### 고정 한도 (ST-3)

| 대상 | 한도와 이유 |
|---|---|
| 긴급 송신 칸 | 송신 대기열 16칸 밖의 1칸. 일반 요청이 대기열을 채워도 safe 요청을 넣을 수 있다 |
| 긴급 대기 칸 | `MAX_PENDING_REQUESTS` 밖의 1칸. 기한이 지난 일반 요청이 자리를 지켜도 safe 요청이 거절되지 않는다. 하나뿐이라 한 번에 긴급 요청 하나만 걸린다 |
| 긴급 받는 칸 | `EVENT_CAPACITY` 밖의 1칸. 일반 사건이 받는 큐를 채워도 긴급 메시지 하나는 들어간다 |
| 손실 허용 여유 | 받는 큐에 이만큼 칸이 비어 있을 때만 `Lossy` 메시지와 형식 위반 사건을 넣는다. 값과 이유는 `hbs_rpc` 소스의 상수에 있다 |

### 호출자가 가정하면 안 되는 것 (계약 20)

- 기한이 무언가를 취소한다. `Elapsed`가 상대가 아무것도 하지 않았다는 뜻이다. 요청은 이미 쓰였을 수 있고 상대가 실행했을 수 있다.
- 장비 연결에서 `Lossy` 메시지나 형식 위반 줄이 모두 사건으로 온다.
- `Urgent`로 분류한 받은 메시지가 그 앞에 받은 사건보다 먼저 온다. 예약 칸은 넘칠 때 하나 더 받는 칸이고 앞지르는 칸이 아니다.
- 긴급 송신이 이미 쓰고 있는 프레임을 앞지른다.
- EOF가 프로세스를 끝낸다. `InputClosed`는 입력이 끝났다는 것뿐이고, 무엇을 할지는 호출자가 정한다(`SafeOnEof`는 계약 31).
- `StillRunning`이 자식이 멈췄다는 뜻이다. `reap_within`이 무언가를 끝낸다.
- `Unsettled`의 자식이 쥐었던 것이 놓였다. 자식의 자손이 남았을 수 있다. 그때까지 받은 출력이 전부다.
- `Dropped`가 연결의 오류나 끝이다. 같은 사건 앞에 `Dropped`와 `StderrDropped`가 둘 다 있을 때 둘 사이의 순서.
- 거절된 긴급 요청을 이 계층이 나중에 보낸다.

### 이 단계에 없는 것과 넓히는 계약

- `SafeOnEof` 종료 정책: 계약 31(3단계). 아래 절에 있고 S3-N1에서 구현했다.
- 원격 측정이 safe를 싣는 연결을 넘치게 하지 못한다는 보장(묶음 B의 B8): 3단계 안전 관문이 이 크레이트의 몫(손실 허용 여유, stderr의 규칙)과 함께 다시 본다. 묶음 B 동결의 이름 붙인 한계 6이다(`hbs_wire.md` 14.1절, 아래 "호출자가 가정하면 안 되는 것 (계약 29a)"). 이 크레이트의 몫은 계약 31의 `reserve`다(아래 절).
- 받는 쪽에서 알림 보내기와 `Flow` 칸: 계약 29a가 더했다(아래 절. 물결 1a의 S2-N2가 본문을 채웠다).
- 받는 쪽에서 요청 보내기: 묶음 D(계약 39). 칸 더하기(kick): 계약 33의 단위 33a가 계약 31 절에서 더한다.
- credit과 스트림 도우미는 호출자에 남는다.
- 기한 없는 대기: 이 크레이트에 두지 않는다(꾸러미 S1-C의 결정 OD-38).

### 시험

- 지금 있는 것(프로세스 없음): `tests/contract.rs`(뒤에 바뀜, main `e7fef78`: 모듈 `contract`)의 `device_surface_keeps_the_contract_signatures_and_send_order`(시그니처, 보내는 순서, `DropCount`의 기본값), `wait_until_returns_a_ready_result_even_with_a_zero_limit`, `elapsed_wait_keeps_the_future_and_a_late_result_reaches_it`, `a_wake_from_another_thread_ends_the_wait_before_the_limit`(waker가 기다리는 스레드를 깨운다). `src/deadline.rs`의 단위 시험은 시계와 park를 주입해 폴링, limit 확인, park의 순서를 실제 시간 없이 본다: 준비된 future는 시계를 읽기 전에 돌아오고, park는 남은 시간만큼이며, 멈춰 있는 동안 온 결과가 지난 limit보다 먼저이고, 까닭 없이 깨도 limit은 처음부터 잰다. `tests/transport.rs`의 `malformed_input_is_visible_and_connection_continues`는 `connect` 연결의 `dropped()`가 0임을 본다.
- 물결 1의 `hbs_rpc` 꾸러미가 닫는 것(ACC-1.3): 사건으로 촉발하는 프로세스 시험을 `hbs_testkit::supervise` 아래에서 돌린다(TS-11, 계약 47의 [`hbs_testkit.md`](hbs_testkit.md)). 받는 쪽의 EOF를 받는 스레드가 막혀 있는 동안 본다. 자식의 종료와 거절 경로. `Lossy` 알림, stderr, 형식 위반 줄의 홍수 속에서, `Normal` 요청 16개가 대기열에 있고 32개가 걸려 있을 때 쓴 `Urgent` 요청이 상대의 수신 기록에서 다음 프레임이고 그 응답이 온다. 버린 것을 센다.
  - 꾸러미 S1-3이 닫았다. 프로세스 시험은 `tests/transport/device.rs`(`an_urgent_request_is_the_next_frame_and_its_reply_comes_through_a_flood`, `each_receive_class_meets_its_own_limit_in_an_unread_queue`, `a_child_that_exits_ends_the_urgent_request_and_both_lanes_refuse_later_ones`)와 `tests/transport/served.rs`(`the_served_side_sees_the_input_end_while_its_caller_is_blocked_and_still_answers`, `the_served_side_drops_lossy_messages_and_keeps_a_slot_for_an_urgent_one`)에 있다. 프로세스 없는 단위 시험은 `src/queue.rs`(받는 칸과 도착 순서, 손실 허용 여유, 버린 수 알림, 놓은 뒤의 계수, 포화)와 `src/rpc.rs`(긴급 프레임이 먼저, 칸마다 순서, 긴급 송신 칸, 쓰는 쪽의 파이프 이름)에 있다.
- 실제 시간 한도가 지나는 시험은 둘이다(TS-14의 멈춤 시험). 상대가 응답을 장벽 뒤에 잡고 있는 동안 `wait_until`이 `Elapsed`를 돌려주고, 요청은 대기 중이며, 장벽이 열리면 같은 future가 응답을 받는다. `reap_within`은 장벽 뒤에 잡힌 자식에 `StillRunning`을, 장벽이 열린 뒤 `Exited`를 돌려준다. 둘 다 관측한 순서로 단언하고 걸린 시간으로 단언하지 않는다.
  - `tests/transport/device.rs`의 `an_elapsed_wait_keeps_the_request_and_the_same_future_gets_the_late_reply`와 `reap_within_reports_a_held_child_as_running_and_then_its_exit`다.
- `Unsettled`(꾸러미 SIM-REAP)는 실제 시간 없이 본다. `tests/transport/safe_eof.rs`의 `an_exited_child_is_unsettled_until_the_other_members_of_its_job_ended`: `SafeOnEof`와 `OwnedTree` 자식의 Job에 시험이 끝을 쥔 구성원(`hbs_testkit::hold_member`)을 두고, 자식이 도는 동안의 `StillRunning`, 종료를 본 뒤의 `Unsettled`, 구성원을 놓은 뒤의 `Exited`를 본다. `src/rpc.rs`의 `a_bounded_wait_says_running_only_of_a_child_not_seen_to_exit`는 기다림의 답과 종료 관찰의 짝을 모두 본다.
- 같은 꾸러미가 기존 프로세스 시험을 `hbs_testkit`으로 옮기고 `tests/support/`의 자체 감독기를 지운다. 새 시험은 `transport` 시험 대상의 모듈이다.
  - 옮겼다. 감독 한도와 `supervised`는 `tests/support/kit.rs`에 있다.

## 묶음 B의 추가 (계약 29a)

계약 29(프로토콜 묶음 B와 실행의 뜻)의 단위 29a다. 계약 20을 넓힌다. 어댑터와 시뮬레이터는 자기 stdout으로 알림(묶음 B의 `device.event`, `log`)을 보내야 한다. 호스트는 흐름 조절 알림(`device.credit`)을 대기열에 걸린 일반 요청 뒤에 묶이지 않게 보내야 한다. 근거: 설계 [4장](../design/04-packs.md)의 큐 차례("safe, kick, cancel과 credit, invoke 순")와 "스트림은 credit 안에서만 온다". 이 크레이트는 여전히 메서드 이름을 모른다(`architecture/interfaces.md` 4.10). 어느 메시지를 어느 칸에 보낼지, credit을 얼마나 줄지는 호출자가 정한다. 이 절이 적지 않은 것은 계약 10과 20의 규칙을 따른다.

### 이 단계의 상태

| 표면 | 지금 |
|---|---|
| `Lane::Flow`, `FLOW_SEND_SLOTS` | 값. 그대로 쓴다 |
| `Connection::notify_in`, `Server::notify` | 동작한다 |
| `Connection::request_in(Lane::Flow, ..)` | 동작한다. `Flow`의 송신 칸으로 보낸다 |
| 받는 차례의 보장 | 동작한다. 계약 10과 20의 읽기 스레드가 이미 이렇게 한다. 이 절이 보장으로 적는다("받는 쪽 분류"의 "받는 차례") |

계약을 병합할 때 셋째까지의 본문은 골격이었고 `ErrorKind::NotInThisStage`로 거절했다. 물결 1a의 `hbs_rpc` 꾸러미(S2-N2)가 본문을 채우고 그 갈래를 지웠다. 이 절의 표면에는 "이 단계에 없음" 갈래가 없다.

묶음 B는 2단계 끝에 동결했다(2026-11-22, `hbs_wire.md` 14.1절). 29a에는 바이트가 없다: 프레임과 id(`rpc:N`)는 계약 10의 것이고, 이 절은 칸과 차례를 정한다. 묶음 B는 칸의 차례(`Urgent` < `Flow` < `Normal`)와 받는 차례에 기대고, 아무것도 이 둘을 약하게 하지 않는다. 계약 20의 상태는 `골격 병합` 그대로다(꾸러미 S2-C 결정 57절의 3).

### 공개 표면

| 표면 | 계약 |
|---|---|
| `Lane::Flow` | `Urgent`와 `Normal` 사이에 든 변형. 변형의 순서(`Urgent < Flow < Normal`)가 보내는 순서라는 계약 20의 문장은 그대로 참이다. `Lane`은 `#[non_exhaustive]`라서 하류의 `match`는 깨지지 않는다 |
| `FLOW_SEND_SLOTS` | `Flow` 칸의 송신 칸 수(8). 공개 코드 상수다 |
| `Connection::notify_in(&self, lane, method, params)` | 칸을 고른 알림 하나. `Receipt` 또는 보내기 전 거절. `Lane::Normal`은 `notify`와 같다 |
| `Server::notify(&self, method, params)` | 받는 쪽이 부모에게 보내는 알림 하나. `Receipt` 또는 보내기 전 거절 |

### 보내는 칸 (넓힘)

- 송신 대기열은 계약 10의 16칸, 계약 20의 `Urgent` 칸 하나, `Flow` 칸 `FLOW_SEND_SLOTS`(8)다. 칸은 서로의 자리를 쓰지 않는다.
- 쓰는 스레드는 프레임 사이에서 `Urgent`, `Flow`, `Normal`의 차례로 꺼낸다. 한 칸 안에서는 넣은 순서다. 이미 쓰고 있는 프레임은 끊지 않는다. 단위 33a가 `Urgent`와 `Flow` 사이에 `Kick` 칸을 더한다(아래 계약 31 절의 "kick 칸"). 이 절의 차례와 칸 수는 그 칸 밖에서 그대로다.
- `Flow` 칸이 차 있으면 보내기 전에 거절한다(`QueueFull`, 다른 칸이 찼을 때와 같은 종류). 기다렸다 보내거나 앞의 것을 다시 보내지 않는다(I7).
- 칸의 송신 규칙(칸 수, 꺼내는 차례, 보내기 전 거절)은 요청과 알림에 같다. 알림은 대기 칸을 쓰지 않는다.
- `notify_in(Lane::Normal, ..)`은 `notify`와 같다.
- `notify_in`의 거절 차례는 어느 칸에서나 계약 10의 `notify`와 같다(S2-N2가 정한 읽기, 꾸러미 S2-C 결정 18절의 (a)가 받아들였다): 먼저 프레임(`LineLimit`, `InvalidMessage`), 그다음 전송이 끝났으면 `Closed`(detail `transport ended`), 마지막으로 그 칸의 송신 칸(찼으면 `QueueFull`). 알림은 id를 쓰지 않는다. `notify_in(Lane::Urgent, ..)`는 긴급 송신 칸 하나를 쓰므로, 그 칸에 프레임이 있으면 긴급 요청도 `QueueFull`이다(S2-C 결정 9절 행 a의 6).
- `request_in(Lane::Flow, ..)`은 받는다. 그 요청은 대기 한도 `MAX_PENDING_REQUESTS`(32)를 `Normal` 요청과 함께 센다. `Urgent`의 대기 칸은 쓰지 않는다. 송신 칸만 `Flow`의 것을 쓴다. 거절 차례는 `request`와 같다: `Closed`, 대기 한도(`PendingLimit`), id(`IdExhausted`), 프레임(`LineLimit`), 마지막으로 `Flow`의 송신 칸(`QueueFull`). 어떤 거절도 id와 대기 칸을 쓰지 않는다. 2단계의 호출자는 `Flow`로 요청을 보내지 않는다(묶음 B의 `device.credit`과 묶음 C의 `device.cancel`은 알림이다).
- `Server::notify`는 알림 프레임 하나를 `respond`와 같은 송신 대기열(`Normal`의 16칸)로 쓴다. `respond`와 `notify`는 부른 차례대로 쓰인다. `close_output()` 뒤와 쓰기 실패로 출력이 닫힌 뒤에는 `Closed`이고 아무것도 쓰지 않는다. `respond`처럼 입력이 끝난 뒤(`InputClosed`)에도 출력이 닫힐 때까지 받는다(S2-N2가 정한 읽기, 꾸러미 S2-C 결정 18절의 (b)가 받아들였다). 거절 차례는 `respond`와 같다: 프레임, 그다음 닫힌 출력(`Closed`, detail `stdout closed`)이나 찬 대기열(`QueueFull`).
- 알림의 `Receipt`는 그 쓰기의 완료나 실패다. 상대가 받았다는 뜻이 아니다(계약 10).

### 받는 차례

"받는 쪽 분류"의 "받는 차례"에 있다. 응답이 준비되면 그보다 먼저 읽은 메시지는 모두 `Events`에 있거나 버린 수로 세어져 있다. 시험이 보는 것은 `connect_device`의 연결에서 `Normal` 알림이 답보다 먼저 `Events`에 있다는 것이다(`tests/transport/served.rs`). 손실 허용 메시지를 버린 수로 센 뒤에 답이 준비되는 몫과 `connect`의 연결의 몫은 시험이 없다. 묶음 B의 호스트는 `device.event`를 `Normal`로 받으므로 버림의 몫은 `log`뿐이다(`hbs_cli.md` 21.3절).

### 고정 한도 (ST-3)

| 대상 | 한도와 이유 |
|---|---|
| `Flow` 송신 칸 | 송신 대기열 16칸과 긴급 칸 밖의 8칸(`FLOW_SEND_SLOTS`). credit 같은 흐름 조절 알림이 대기열의 일반 요청 뒤에 묶이면, credit을 기다리며 스트림을 붙든 상대와 그 상대의 답을 기다리는 호스트가 서로를 기다릴 수 있다. 8은 한 연결의 스트림이 여덟까지일 때 스트림마다 기다리는 credit 줄 하나다. 스트림을 여는 호출자는 스트림 수를 이 상수 이하로 두고 컴파일할 때 확인한다(계약 29의 단위 29f, `hbs_cli`의 `STREAM_BUDGET`과 그 컴파일 단언, 꾸러미 S2-C 결정 9절 행 a의 6) |

### 호출자가 가정하면 안 되는 것 (계약 29a)

- 알림을 상대가 받았다. `Receipt`의 성공은 쓰기가 끝났다는 것뿐이다.
- `Flow` 프레임이 이미 쓰고 있는 프레임이나 `Urgent` 프레임을 앞지른다.
- 받는 쪽이 요청을 보낼 수 있다. 그것은 묶음 D(계약 39)의 일이다.
- 이 크레이트가 credit을 세거나 스트림을 안다. credit과 스트림 도우미는 호출자에 남는다.
- 받는 차례의 보장이 stderr에도 있다.
- 장비 연결의 받는 규칙이 원격 측정이 safe를 싣는 연결을 넘치게 하지 못하게 한다(묶음 B의 B8). 그것은 이 판의 보장이 아니고 3단계 안전 관문의 항목이다(묶음 B 동결의 이름 붙인 한계 6, `hbs_wire.md` 14.1절, 17.2절의 B8). 이 크레이트의 몫이 그 안에 든다: 손실 허용 여유(`LOSSY_HEADROOM`)와 stderr의 규칙, 그리고 받는 쪽 `Server`의 송신 칸이 `Normal`의 16칸 하나라 `respond`가 그 앞에 쌓인 `notify` 뒤에 서는 것. 이 크레이트는 `Flow` 칸이 찬 `QueueFull`과 끝난 전송의 `Closed`를 가려 준다: 둘을 하나로 합치는 것은 호출자 쪽이다(꾸러미 S2-R 계약의 문제 11). 계약 31이 이 받는 규칙에 `reserve`를 더하고 호출자가 둘을 가를 의무를 적는다(아래 절). `reserve`가 0인 연결에는 이 문장이 그대로다.

### 시험

- 계약 단위(프로세스 없음): `tests/contract.rs`(뒤에 바뀜, main `e7fef78`: 모듈 `contract`)의 `device_surface_keeps_the_contract_signatures_and_send_order`가 `Connection::notify_in`과 `Server::notify`의 시그니처, `Urgent < Flow < Normal`, `FLOW_SEND_SLOTS`의 값을 본다. 공유 fixture는 없다. 이 크레이트는 메서드 이름을 모른다(`architecture/interfaces.md` 4.10).
- 칸과 거절 규칙의 단위 시험(프로세스 없음, 꾸러미 S2-N2). `src/rpc.rs`: `each_lane_has_its_own_send_slots_and_a_full_lane_refuses_before_queueing`(칸 수, 칸이 서로의 자리를 쓰지 않음, 찬 칸의 `QueueFull`이 아무것도 넣지 않음), `the_writer_takes_urgent_then_flow_then_normal_frames_each_in_push_order`(꺼내는 차례와 칸 안의 차례), `the_writer_writes_the_lanes_in_their_order_and_a_discarding_close_refuses_every_lane`(쓰는 스레드의 차례와 `Receipt`, 전송이 끝날 때 남은 프레임의 `Closed`), `a_flow_frame_alone_wakes_the_writer`, `a_notification_takes_its_lane_s_send_slot_and_no_id_or_pending_slot`(요청과 알림의 같은 송신 규칙, 알림은 대기 칸과 id를 쓰지 않음, 긴급 알림의 긴급 송신 칸, 끝난 전송의 `Closed`와 그보다 먼저인 프레임 검사), `a_flow_request_meets_the_refusals_of_request_and_is_queued_in_the_flow_lane`(`Closed`, `IdExhausted`, `LineLimit`이 id, 대기 칸, 송신 칸을 쓰지 않음), `a_flow_request_counts_against_the_normal_pending_limit_not_the_urgent_slot`(`Flow`가 `Normal`의 대기 한도를 함께 세고 긴급 대기 칸은 세지 않음), `a_closed_writer_refuses_the_flow_lane_and_queues_nothing_more`. `src/server.rs`: `notifications_and_answers_are_written_in_call_order_and_refused_after_close_output`(`respond`와 부른 차례, 입력이 끝난 뒤에도 받음, `close_output()` 뒤의 `Closed`), `a_notification_is_refused_before_queueing_in_a_full_queue_and_after_a_failed_write`.
- 물결 1a의 `hbs_rpc` 꾸러미(S2-N2)가 닫는 것: `hbs_testkit::supervise` 아래에서 사건으로 촉발하는 프로세스 시험(TS-11).
  - 받는 쪽 자식이 답 사이에 알림을 쓰고, 부모는 그것을 쓴 차례대로 받는다.
  - `Normal` 요청 16개가 대기열에 있을 때 쓴 `Flow` 알림이, 상대의 수신 기록에서 `Urgent` 프레임 바로 다음 프레임이다.
  - `Flow` 칸이 차면 보내기 전에 거절한다.
  - `close_output()` 뒤의 `Server::notify`는 `Closed`다.
  - 받는 차례: 받는 쪽 자식이 알림 여럿을 쓰고 나서 답을 쓴다. 부모는 future가 준비된 때 그 알림을 모두 `Events`에서 찾는다.
  - 그리고 `NotInThisStage`를 지운다.
  - 꾸러미 S2-N2가 닫았다. `tests/transport/served.rs`의 `a_served_child_s_notifications_between_its_answers_arrive_in_write_order`가 첫째, 넷째, 다섯째 항목이다: 자식이 알림 다섯과 첫 답을 쓰고 장벽에서 멈춘다. 부모는 사건을 비우지 않고 첫 답을 기다린 뒤, 기다리지 않고 꺼낸 사건이 그 알림 다섯뿐임을 본다. 장벽이 열리면 자식은 알림, 둘째 답, 알림을 쓴다. 부모는 둘째 답이 준비된 때 두 답 사이의 알림이 `Events`에 있음을 보고, 마지막 알림은 끝에 받는다. 자식이 `close_output()` 뒤에 부른 `notify`는 `Closed`이며 부모에게 아무것도 오지 않는다. 이 프로세스 시험은 마지막 알림이 둘째 답을 앞지르는지 가리지 못한다: 자식이 그 알림을 멈추지 않고 쓰므로, 답 뒤에 왔어도 답이 준비된 때 이미 `Events`에 있을 수 있다. 답과 알림이 부른 차례대로 쓰이는 것은 `src/server.rs`의 단위 시험 `notifications_and_answers_are_written_in_call_order_and_refused_after_close_output`이 본다(S2-N2 검토 F1, 단계 끝 손질 S2-D3이 이 글을 고쳤다, 꾸러미 S2-C 결정 54절의 1). `tests/transport/device.rs`의 `kick_and_flow_have_independent_slots_and_urgent_overtakes_both`가 둘째와 셋째 항목이다: 쓰는 스레드가 큰 프레임 안에 있는 동안 `Normal` 요청 16개, `Flow` 알림 8개, 마지막으로 `Urgent` 요청을 넣는다. 아홉째 `Flow` 알림과 `Flow` 요청은 `QueueFull`이고 요청은 id를 쓰지 않는다. 상대의 수신 기록은 큰 프레임, `Urgent`, `Flow` 8개, `Normal` 16개의 차례이고 거절한 프레임은 없다. `NotInThisStage`는 크레이트에서 지웠다.
  - `request_in(Lane::Flow, ..)`의 거절 차례(위 "보내는 칸")는 `src/rpc.rs`의 단위 시험 `a_flow_request_meets_the_refusals_of_request_before_its_full_send_slots`가 `Flow` 송신 칸이 찬 상태에서 본다: 그 칸만 찼으면 `QueueFull`이고, 프레임, id, 대기 한도, 끝난 전송을 하나씩 더하면 `LineLimit`, `IdExhausted`, `PendingLimit`, `Closed`이며, 어느 거절도 id, 대기 칸, 송신 칸을 쓰지 않는다(S2-N2 검토 F3, 단계 끝 손질 S2-D3이 더했다, 꾸러미 S2-C 결정 54절의 1).

## SafeOnEof와 장비 연결의 넓힘 (계약 31과 단위 33a)

계약 31이다. 계약 10과 20을 넓힌다. 계약 33(장비 쪽 묶음 C)의 단위 33a(kick 칸)를 이 절이 함께 쓴다(3단계 N 계획의 OD-20 (a), 부분 "proto"의 OD-proto-10 (a)). 엔진이 죽어도 어댑터는 살아서 stdin의 EOF를 보고 저장된 안전 계획을 실행해야 한다. 엔진은 시작할 때 자기가 닫히면 전부 죽이는 Job 안에 있는지와 벗어날 수 있는지를 무장 기록에 적고, 다음 시작은 자기가 남긴 고아 어댑터를 끝낸다(뒤에 바뀜, main `5e0d66c`, 벤치 연결의 길은 main `a216431`: 두 일은 엔진 프로세스가 뜰 때가 아니다. Job 확인은 벤치 세션이 장비를 역할에 묶을 때 `hbs_cli`의 `src/bench/execute.rs`의 `bind`가 한 번 하고 장비 연결마다 무장 기록에 적는다. 고아 끝내기는 장비를 잠그기 전의 길(벤치 연결, 탐침, 연결 없는 안전화, 명령줄 벤치 실행)이 모두 지나는 `src/bench/mod.rs`의 `before_lock`이 한다. 아래 「프로세스 신원과 기록된 프로세스 끝내기」, [ADR 0047](../adr/0047-containment-and-orphan-check-at-bench-binding.md)). 원격 측정은 safe를 싣는 연결을 넘치게 하지 못해야 하고(묶음 B의 B8), 워치독 kick은 흐름 조절과 일반 호출 뒤에 묶이지 않아야 한다. 근거: 설계 [7장](../design/07-engine.md)의 프로세스 모델, 종료 경로의 표, "장비 소유와 통전 기록부", [4장](../design/04-packs.md)의 프로토콜 규칙(EOF의 안전 계획, 큐의 차례 "safe, kick, cancel과 credit, invoke", `hbs_rpc`의 예약 칸), [12장](../design/12-migration.md)의 안전 관문(G4, G7, I2, I13), [16장](../design/16-stages-3-to-7.md) 3.4절의 31행, [ADR 0032](../adr/0032-stage-3-contract-decisions.md)의 E. 규칙: HB-1, HB-18, HB-22, ST-3. 결정: 3단계 N 계획(꾸러미 S3-C의 `plan.md`)의 OD-9, OD-17, OD-18, OD-19, OD-20, OD-88. 모두 권고대로 받아들였다(같은 꾸러미의 판정 1절).

이 크레이트는 여전히 메서드 이름을 모르고, 누구를 어느 정책으로 띄우는지, `terminate`를 언제 부르는지, `reserve`를 얼마로 주는지, kick을 언제 내는지 모른다. 그것은 호출자의 계약이다. 어댑터와 시뮬레이터를 `SafeOnEof`로 띄우는 것, `reserve`의 값과 그 컴파일 단언은 32b(`hbs_link.md`)의 문장이다(OD-9, ADR 0032의 E, OD-18 (a)). kick을 내는 때와 안전 사다리는 32a(`hbs_engine.md`), 고아를 끝내는 자리는 `hbs_cli`의 다음 시작(계약 52)이다(뒤에 바뀜, main `5e0d66c`: 그 "시작"은 장비를 잠그기 전의 길이 지나는 `before_lock`이다. ADR 0047). 이 계약은 정책과 수단만 준다. 이 절이 적지 않은 것은 계약 10, 20, 29a의 규칙을 따른다.

### 이 단계의 상태

| 표면 | 지금 | 구현 꾸러미 |
|---|---|---|
| `Termination::SafeOnEof` | 공통 실행 검사를 거쳐 kill-on-close 없는 Job으로 실행한다 | S3-N1 |
| `containment()` | 바로 위 Job을 조회한다. 모르는 답은 OS 오류를 보존한다 | S3-N1 |
| `own_stamp()`, `Connection::stamp()` | OS 생성 FILETIME과 PID를 보존한다. 연결은 실행 때 읽은 결과를 보유한다 | S3-N1 |
| `end_recorded(stamp)` | 한 핸들로 생성 시각을 비교하고 종료·대기한다 | S3-N1 |
| `DevicePolicy::reserve` | 0부터 15까지 동작한다. 16 이상은 실행 검사와 서빙 표시보다 먼저 `InvalidReserve`로 거절한다 | S3-N1 |
| `Lane::Kick`, `KICK_SEND_SLOTS` | 독립된 8칸 FIFO. `Urgent` 뒤, `Flow` 앞이다 | S3-N1 |
| `ProcessStamp`, `Recorded`, `Containment`, `ErrorKind::InvalidReserve` | 값. 그대로 쓴다 | |

`reserve`가 0인 장비 연결, `Cooperative`와 `OwnedTree`, `Urgent`·`Flow`·`Normal` 칸은 이 계약으로 바뀌지 않는다(꾸러미 S2-C 계획의 W-1). 1·2단계의 호출자는 `DevicePolicy`의 리터럴에 `reserve: 0`을 더한 것 말고 바뀌지 않았다(W-3). `Termination`의 새 갈래, `Lane::Kick`, `InvalidReserve`는 하류를 깨지 않는다: `Termination`을 가르는 `match`가 작업공간에 없고, `Lane`은 `#[non_exhaustive]`이며, `hbs_rpc::ErrorKind`를 가르는 하류의 `match`(`hbs_cli`의 `why.rs`)는 `_`를 갖는다.

`crates/hbs_rpc/Cargo.toml`은 이 계약에서 바뀌지 않는다. 본문은 지금 켠 `windows` 기능(`Win32_Foundation`, `Win32_Security`, `Win32_System_Diagnostics_ToolHelp`, `Win32_System_JobObjects`, `Win32_System_Threading`)으로 쓴다. S3-N1은 이 기능만으로 감싼 Job 확인, 생성 시각, 신원으로 끝내기, breakaway 실행 분기를 컴파일했다. 뒤에 바뀜(꾸러미 GATE-SPAWN): `Win32_System_Diagnostics_ToolHelp`를 빼고 자식의 스레드 스냅샷에 드는 `Win32_System_Diagnostics_ProcessSnapshotting`, `Win32_System_Diagnostics_Debug`, `Win32_System_Kernel`을 켰다(뒤의 둘은 `PSS_THREAD_ENTRY`가 든다). 감독 Job은 breakaway를 허용하지 않으므로 그 허용 분기의 실행은 자동 시험이 닿지 않는다.

### 공개 표면

| 표면 | 계약 |
|---|---|
| `Termination::SafeOnEof` | 셋째 종료 정책. 아래 "종료 정책 `SafeOnEof`"와 위 "종료 정책" 표의 열. `Termination`은 `#[non_exhaustive]`가 아니다 |
| `containment()` → `Containment` | 이 프로세스가 든 Job의 확인. `in_job`, `kill_on_close`, `breakaway`가 각각 `Result<bool, Error>`다 |
| `ProcessStamp { pid: u32, created: u64 }` | 프로세스 신원. `Clone`, `Copy`, `Eq`. 평범한 값이다 |
| `own_stamp()` → `Result<ProcessStamp, Error>` | 이 프로세스의 신원 |
| `Connection::stamp(&self)` → `Result<ProcessStamp, Error>` | 이 연결이 띄운 자식의 신원 |
| `end_recorded(stamp).await` → `Result<Recorded, Error>` | 기록된 신원의 프로세스를 끝내고 그 끝을 기다린다. `Recorded`는 `Ended`, `NotThatProcess`, `Gone` |
| `DevicePolicy { classify, reserve: usize }` | `reserve`는 받는 큐의 여유 칸 수(B8). 아래 "받는 큐의 여유 칸 `reserve`" |
| `Lane::Kick` | `Urgent`와 `Flow` 사이의 칸. 변형의 순서 `Urgent < Kick < Flow < Normal`이 보내는 순서다 |
| `KICK_SEND_SLOTS` | kick 칸의 송신 칸 수(8). 공개 코드 상수다 |
| `ErrorKind::InvalidReserve` | `reserve`가 `EVENT_CAPACITY` 이상인 정책의 거절 |

`end_recorded`는 `terminate`처럼 future를 준다. 끝을 기다리는 데 상한이 없어서(아래), 부르는 쪽이 막혀 기다릴지(`block_on`, `architecture/dependencies.md`의 예외) 한도를 둘지(`wait_until`, `Box::pin`으로 고정한 future)를 고른다.

### 종료 정책 `SafeOnEof` (OD-17)

위 "종료 정책" 표의 `SafeOnEof` 열이다. 그 열을 풀어 적는다.

- 실행: 정지 상태로 짓고, 이 연결의 Job에 넣은 뒤 최초 스레드를 재개한다. `OwnedTree`와 같은 차례라 자식이 자손을 짓기 전에 소속이 정해진다. 그 Job은 kill-on-close가 없고, breakaway를 허용하지 않으며, 비상속 핸들로 보유한다. 그래서 자식의 자손은 그 Job을 벗어나지 못하고, 핸들을 놓아도 아무것도 끝나지 않는다.
- `close_stdin`: 계약 10과 같다.
- `terminate`: 그 Job의 구성원을 핸들로 고정해 끝내고 기다린다. `OwnedTree`의 정리 길과 같다(위 "종료 정책"의 순회 규칙, 상한 없음, OS 오류의 규칙 포함).
- 자식의 정상 종료: 연결을 쥔 쪽(엔진)이 살아 연결을 쥐고 있는 동안, 남은 Job 구성원(자식이 띄운 자손)도 끝내고 기다린 뒤 완료한다. 그래서 그동안 자식이 스스로 끝났는데 포트를 쥔 손자가 남지 않는다(OD-17의 둘째 물음 (i)). 그 정리는 연결이 쥔 Job 핸들로 한다. 연결을 놓았거나 그 쪽이 죽은 뒤에 자식이 끝나면(이 정책의 주된 경우: 엔진이 죽고 자식이 EOF를 보고 안전 계획을 한 뒤 스스로 끝난다) Job 핸들을 쥔 쪽이 없고 그 Job은 kill-on-close가 없어서, 남은 자손을 아무것도 끝내지 않는다. 이것은 이름 붙은 한계다(아래 "호출자가 가정하면 안 되는 것 (계약 31)").
- 연결을 놓음, `run` future의 취소, 이 프로세스의 정상·비정상 종료: stdin 소유를 놓을 뿐이다. kill 호출도 Job의 정리도 없다. 자식은 EOF를 본다.
- 깨진 입력, IO 오류, 호출자 panic: 강제 종료하지 않는다. 소유 핸들을 놓아도 위와 같다.
- Windows 밖에서는 `OwnedTree`처럼 실행 전에 `UnsupportedTreeTermination`이다. 단일 자식이나 보통 자식으로 대신하지 않는다.

**감싼 Job과 breakaway (OD-17 (a)).**

`SafeOnEof`를 띄우기 전에 감싼 Job의 상태를 질의한다. 이 질의에 OS 오류가 오면 OperatingSystem 오류를 반환하며 자식을 띄우지 않는다.

- 이 프로세스가 든 Job(중첩이면 바로 위 Job)이 kill-on-close이고 breakaway를 허용하면, `SafeOnEof`의 자식은 그 Job을 벗어나 짓는다(`CREATE_BREAKAWAY_FROM_JOB`). 그래서 그 Job이 닫혀도 자식은 그 때문에 끝나지 않는다.
- 허용하지 않으면 자식은 그 Job 안에 남고 그 Job과 함께 끝날 수 있다. 감싼 Job이 kill-on-close가 아니면 벗어나지 않는다. 이것은 대체 경로가 아니라 정해진 규칙이다. 무엇이 됐는지는 `containment()`가 말하고, 엔진이 무장 기록에 적는다(설계 7장 프로세스 모델. 기록 줄의 철자는 3단계 기록 몫의 것이다).
- 벗어나 짓기가 OS에서 실패하면 그 `Spawn` 오류다. 벗어나지 않고 다시 짓지 않는다.
- 시험 안에서는 언제나 "벗어나지 못함"이다. `hbs_testkit`의 감독 Job은 kill-on-close이고(`hbs_testkit.md` 3절의 4) breakaway를 허용하지 않는다(Step 0 1.1절의 F-2. `hbs_testkit.md`가 계약 47 넓힘에서 보장으로 적는다). 그래서 `SafeOnEof`로 띄운 자식도 시험보다 오래 살지 않는다. 감싼 Job이 breakaway를 허용할 때의 길은 감독기 아래의 시험이 닿지 않는다. S3-N1은 그것을 "자동 시험이 닿지 않음"으로 보고하고 시험 스위치를 두지 않는다(꾸러미 S3-C 판정 15절의 3).

**누가 `terminate`를 부르나 (HB-1).** `SafeOnEof`의 `terminate`를 부르는 것은 엔진의 안전 사다리뿐이다(걸음 "어댑터 종료"). 이 크레이트는 누가 부르는지 모르고 막지도 않는다. 그 한 자리는 호스팅 계약(32b, `hbs_link.md`)이 적고 검토가 본다. 기록된 고아를 끝내는 `end_recorded`도 같은 걸음을 기록된 고아에 대는 것이다(아래 "프로세스 신원과 기록된 프로세스 끝내기").

**`end_recorded`의 대상 (HB-1).** HB-1: 강제 종료는 띄울 때 정한 정책으로만 하고, `Cooperative`로 띄운 프로세스(엔진)는 어느 경로로도 강제 종료하지 않는다. `end_recorded`는 띄운 연결 없이 신원만 받으므로, 그 프로세스가 어느 정책으로 떠 있었는지 모르고 막지도 못한다: 신원이 맞으면 `Cooperative`로 뜬 엔진도 끝낸다. 그래서 HB-1의 금지가 이 함수에서는 호출자의 의무다.
- 대상은 `SafeOnEof`로 띄운 프로세스(어댑터, 시뮬레이터 호스트)의 기록된 신원뿐이다. 그 신원은 띄운 엔진이 그 연결의 `Connection::stamp()`로 읽어 기록한 값이다.
- `Cooperative`로 띄운 프로세스의 신원은 주지 않는다. 엔진 자신의 신원(`own_stamp()`)도 그렇다: 계약 51의 장비 잠금 소유자에는 엔진의 신원도 적히지만(꾸러미 S3-C1 행 g. 살아 있음을 보는 값이다, OD-88 (a)), 그 값은 이 함수에 주지 않는다. `OwnedTree`로 띄운 프로세스는 그 연결의 `terminate`로 끝내고 이 함수에 주지 않는다.
- `architecture/interfaces.md` 4.10절의 "`Cooperative`는 이 계층의 어떤 경로로도 강제 종료되지 않는다"는 이 함수 앞에서 이 의무로 선다. 그 절의 고침과, `end_recorded`를 `hbs_rpc`와 `hbs_cli` 밖에서 부르지 못하게 하는 `api` 규칙(`tools/policy/layers.json`, HB-1의 기계 검사)은 이 계약을 병합할 때 주도 세션이 넣는다(꾸러미 S3-C 판정 27절). 부르는 자리(`hbs_cli`의 다음 시작. 뒤에 바뀜, main `5e0d66c`: 장비를 잠그기 전의 `src/bench/mod.rs`의 `before_lock`이 부르는 `src/machine.rs`의 `OrphanRecovery::at_start`, ADR 0047)가 그 의무를 지키는지는 검토가 본다.

### 감싼 Job의 확인

- `containment()`는 이 프로세스의 Job을 묻는다. 프로세스를 띄우거나 끝내지 않고, Job의 한도를 바꾸지 않는다.
- `in_job`: 이 프로세스가 어떤 Job에 들어 있다(`IsProcessInJob`, Job 인자 없음).
- `kill_on_close`: 이 프로세스의 Job(중첩이면 바로 위 Job)이 마지막 핸들이 닫힐 때 구성원을 끝낸다(`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`). Job 밖이면 `Ok(false)`다.
- `breakaway`: 그 Job이 자식이 벗어나 지어지는 것을 허용한다(`JOB_OBJECT_LIMIT_BREAKAWAY_OK`나 `JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`). Job 밖이면 `Ok(false)`다: 벗어날 Job이 없고, 자식은 어느 감싼 Job에도 들지 않는다.
- 확인할 수 없는 답은 `Err`이고 OS가 준 이유를 싣는다(종류 `OperatingSystem`). `false`나 기본값으로 바꾸지 않는다(정직성 규칙 2, 6). `in_job`을 확인할 수 없으면 다른 둘도 무엇에 대한 답인지 모르므로 `Err`이다. 그 밖에는 한 답을 확인하지 못해도 다른 답은 확인한 대로다. S3-N1에서 단계 표지 갈래를 지웠다.
- Windows 밖에서는 세 답이 모두 확인할 수 없음(`Err`)이다. 다른 OS는 검증하지 않는다.
- 화면과 기록의 낱말(Job 안인지, kill-on-close인지, 벗어날 수 있는지, 확인할 수 없음)은 `docs/spec/ux.md` 3절이 꾸러미 S3-C1의 행 g에서 받는다. 이 크레이트는 낱말을 모른다.

### 프로세스 신원과 기록된 프로세스 끝내기 (OD-19, OD-88)

- `ProcessStamp`는 PID와 OS가 그 프로세스에 준 생성 시각이다(Windows: `GetProcessTimes`의 생성 FILETIME을 한 수로). 둘이 다 같을 때만 같은 프로세스다. PID만으로는 나중 프로세스를 가리킬 수 있다. 생성 시각은 같은지만 보고, 어떤 시계의 시각으로도 읽지 않는다(이름 붙은 시계의 값이 아니다).
- 실행 파일 경로는 신원에 넣지 않고 견주지 않는다(OD-19 (a)). 이름으로 찾지 않고 창이나 프로세스 목록을 읽지 않는다.
- `own_stamp()`는 이 프로세스의 것이다. `Connection::stamp()`는 그 연결이 띄운 자식의 것이고, 띄울 때 읽어 둔 값이라 자식이 끝난 뒤에도 같다. OS가 생성 시각을 주지 않으면 `Err(OperatingSystem)`이고 그 이유를 싣는다.
- 저장(`hbs_machine_store`, 계약 51)은 이 값을 두 수로 적을 뿐이다. 그 크레이트는 `hbs_rpc`에 닿지 못한다(`tools/policy/layers.json`). 기록된 신원이 살아 있는지는 호스트가 이 크레이트로 보고 값으로 준다(OD-88 (a)).
- `end_recorded(stamp)`는 그 PID의 프로세스를 열고 같은 핸들로 생성 시각을 견준다.
  - 같고 아직 돌고 있으면 그 핸들로 끝내고 끝을 기다린 뒤 `Ended`다.
  - 다르면 `NotThatProcess`이고 그 프로세스를 건드리지 않는다.
  - PID가 어떤 프로세스도 가리키지 않거나, 같은 생성 시각의 프로세스가 이미 끝났으면 `Gone`이다.
  - 열기, 견주기, 끝내기, 기다리기가 OS에서 실패하면(권한이 없는 프로세스 포함) `Err(OperatingSystem)`이다. 그 프로세스를 끝났다고 치지 않는다.
  - 견주기와 끝내기가 같은 핸들이라, 그 사이에 PID가 다른 프로세스에 가도 그 프로세스를 끝내지 않는다.
  - 그 프로세스 하나만 끝낸다. 자손은 끝내지 않는다: 기록된 프로세스의 Job은 이름이 없고 그 핸들을 쥔 엔진은 이미 없어서 이 함수가 그 Job을 열 수 없다.
  - 기다림에 상한이 없다(`terminate`와 같은 까닭: 프로세스의 끝은 커널의 IO 정리가 끝나야 신호가 된다).
- 이것이 통전 기록부의 "자기가 남긴 고아 어댑터를 끝낸다"의 프로세스 몫이다(설계 7장). 고아 끝내기는 다음 엔진의 사다리 걸음 "어댑터 종료"를 기록된 고아에 대는 것이고(HB-1), 부르는 자리는 `hbs_cli`의 하나다(OD-88 (c)): 장비를 잠그기 전의 길(벤치 연결, 탐침, 연결 없는 안전화, 명령줄 벤치 실행)이 모두 지나는 `src/bench/mod.rs`의 `before_lock`이 `src/machine.rs`의 `OrphanRecovery::at_start`를 부르고, 그것이 `end_recorded`를 부른다. 엔진 프로세스가 뜰 때는 부르지 않는다([ADR 0047](../adr/0047-containment-and-orphan-check-at-bench-binding.md)). 그 자리가 주는 신원은 기록된 어댑터와 시뮬레이터 호스트(`SafeOnEof`로 띄운 것)의 것뿐이다(위 "`end_recorded`의 대상"). 언제 부르는지(기록된 어댑터가 `initialize`에서 선언한 EOF 뒤 끝내는 기한이 지난 뒤, OD-88 (b))는 그 호출자의 계약이다.

### 받는 큐의 여유 칸 `reserve` (B8, OD-18)

`DevicePolicy`를 준 연결(`connect_device`, `serve_stdio`)에만 있다. `connect`로 만든 연결은 계약 10 그대로다.

- 받는 큐의 `EVENT_CAPACITY`(16)칸 가운데 마지막 `reserve`칸은 손실 허용 항목과 stderr 조각이 쓰지 않는다. 그 칸은 "받는 쪽 분류" 표의 `Normal` 줄(`Normal`로 분류한 메시지, 해석된 메시지에 대한 사건, 읽기와 쓰기를 끝내는 사건)과 `Urgent` 메시지의 것이다. 손실 허용 항목은 그 표의 `Lossy` 줄이다: `Lossy`로 분류한 메시지와 프로토콜 메시지가 아닌 줄의 사건.
- 넣는 규칙은 넣기 전에 본다.

| 받은 것 | 넣는 때 |
|---|---|
| 손실 허용 항목 | 받는 큐의 빈칸이 손실 허용 여유(`LOSSY_HEADROOM`) 이상이고 `reserve`보다 많을 때. 아니면 버리고 센다(계약 20과 같다) |
| 자식의 stderr 조각(`connect_device`) | 큐 길이가 `EVENT_CAPACITY − max(reserve, 1)`보다 작을 때. 아니면 버리고 센다(계약 10과 같다) |
| `Normal` 줄의 사건, `Urgent` 메시지 | 계약 20 그대로(16칸. `Urgent`는 예약 칸 하나를 더) |

- `reserve`가 0이면 위 두 줄은 계약 10과 20의 규칙 그대로다(빈칸 8 이상, 길이 15 미만). 1·2단계의 호출자는 모두 0을 준다.
- 보장: 받는 큐에 손실 허용 항목도 stderr 조각도 아닌 사건이 `reserve`개보다 적게 있는 동안, 다음 `Normal` 줄의 사건은 넘침으로 연결을 끝내지 않는다. 손실 허용 입력과 stderr가 무엇을 하든 그렇다. 까닭: 손실 허용 항목과 stderr 조각은 큐 길이가 `EVENT_CAPACITY − reserve`보다 작을 때만 들므로, 큐에 든 그 둘은 `EVENT_CAPACITY − reserve`개를 넘지 않는다. 큐가 찰 수 있는 것은 그 밖의 사건이 `reserve`개 이상 있을 때뿐이다.
- 그래서 호출자가 날아올 수 있는 `Normal` 메시지 수(credit 예산)보다 작지 않은 `reserve`를 주면, credit을 지키는 상대의 원격 측정은 그 연결을 끝내지 못한다(관문 I2의 이 크레이트 몫).
- 거절 규칙: `reserve`는 `EVENT_CAPACITY`보다 작아야 한다. 아니면 빈 큐에도 손실 허용 항목과 stderr 조각이 하나도 들지 못한다. `connect_device`는 띄우기 전에, `serve_stdio`는 표준 입출력을 쥐기 전에 그런 정책을 `InvalidReserve`로 거절한다(`operation`은 그 함수의 이름, `detail`에 값). 거절한 `serve_stdio`는 한 번만 성공하는 표시를 보지도 쓰지도 않는다. 이 거절은 다른 검사(`connect_device`의 실행 파일과 종료 정책, `serve_stdio`의 `AlreadyServing`과 표준 입출력 핸들)보다 먼저다(위 계약 20 절의 "받는 쪽 연결").
- `reserve`는 받는 차례(계약 29a)를 바꾸지 않는다. 받은 순서대로 넣거나 버린다. `Dropped`와 `StderrDropped`의 규칙도 그대로다.
- 값과 그 컴파일 단언(`reserve` ≥ `STREAM_BUDGET` × `STREAM_CREDIT`)은 32b의 문장이다(`hbs_link.md`, OD-18 (a)). 이 크레이트는 credit을 세지 않는다.

### 보내는 쪽 거절의 두 갈래 (관문 I13의 이 크레이트 몫)

- 이미 따로다. 끝난 전송은 `Closed`다: 그 연결로는 더 쓸 수 없다(`detail`은 `transport ended`, 쓰는 쪽이 `close_stdin()`이나 쓰기 실패로 닫혔으면 그 파이프 이름의 `stdin closed`). 그 칸이 찬 것은 `QueueFull`이다: 지금 그 칸에 자리가 없을 뿐이고 연결은 산다. 요청에는 대기 칸이 찬 `PendingLimit`도 있다.
- 호출자는 이들을 하나로 합치지 않는다. 특히 credit 알림(`Flow`)과 kick(`Kick`)의 거절에서 "연결이 끝남"과 "칸이 참"을 가른다(관문 I13). 어느 쪽에 무엇을 할지는 32a의 L-규칙이다. 이 크레이트는 거절한 프레임을 나중에 보내지 않는다(I7).
- 거절의 차례는 계약 10, 20, 29a 그대로다.

### kick 칸 (단위 33a, OD-20)

- `Lane::Kick`은 `Urgent`와 `Flow` 사이의 칸이다. 설계 4장의 큐 차례 "safe, kick, cancel과 credit, invoke"의 둘째 자리다(`Urgent`, `Kick`, `Flow`, `Normal`).
- 송신 칸 `KICK_SEND_SLOTS`(8)를 따로 가진다. 송신 대기열 16칸, 긴급 송신 칸, `Flow` 칸의 자리를 쓰지 않고, 그것들도 이 칸을 쓰지 않는다. 그래서 kick은 긴급 송신 칸과 긴급 대기 칸을 쓰지 않고, kick이 칸에 있어도 긴급 요청은 받는다.
- 쓰는 스레드는 프레임 사이에서 `Urgent`, `Kick`, `Flow`, `Normal`의 차례로 꺼낸다. 한 칸 안에서는 넣은 순서다. 이미 쓰고 있는 프레임은 끊지 않는다.
- 칸이 차 있으면 보내기 전에 `QueueFull`로 거절하고 아무것도 넣지 않는다. 기다렸다 보내거나 앞의 것을 다시 보내지 않는다(I7).
- 칸의 송신 규칙은 요청과 알림에 같다(계약 29a). `request_in(Lane::Kick, ..)`은 대기 한도 `MAX_PENDING_REQUESTS`(32)를 `Normal`, `Flow` 요청과 함께 세고 긴급 대기 칸은 쓰지 않는다. 거절 차례는 `Flow`와 같다(위 "보내는 칸 (넓힘)"): 요청은 `Closed`, 대기 한도(`PendingLimit`), id(`IdExhausted`), 프레임(`LineLimit`), 마지막으로 kick 칸이다. 알림은 프레임, `Closed`, kick 칸이다. 어떤 거절도 id와 대기 칸을 쓰지 않는다.
- kick은 알림뿐이다. 묶음 C의 `device.kick`은 답이 없는 알림이다(계약 33의 단위 33b). 이 크레이트는 메서드를 모르므로 그것을 강제하지 않는다. 호출자(32b)는 이 칸으로 kick 알림만 보낸다. kick을 언제 내는지(엔진이 깨움 입력에서 내고, 호스트의 독립 타이머는 내지 않는다)는 32a의 것이다(OD-20 (a)).
- 받는 쪽 `Server`에는 칸을 고르는 표면이 없다(계약 29a). kick은 엔진에서 어댑터로만 간다.

### 고정 한도 (ST-3)

| 대상 | 한도와 이유 |
|---|---|
| `Kick` 송신 칸 | 송신 대기열 16칸, 긴급 칸, `Flow` 칸 밖의 8칸(`KICK_SEND_SLOTS`). 워치독 kick이 대기열의 credit이나 일반 프레임 뒤에 묶이면 엔진이 살아 있어도 계측기가 트립할 수 있다. 8은 한 연결(접속점)의 장비가 여덟까지일 때 장비마다 기다리는 kick 하나다. 앞의 kick이 아직 기다리는 장비의 새 kick은 더 알릴 것이 없다: 앞의 것이 먼저 쓰인다. 칸이 찬 것은 쓰는 스레드가 상대가 읽지 않는 파이프에 막혔다는 뜻이다. 한 연결에서 kick을 내는 장비가 이보다 많을 수 있는지와 넘을 때 무엇을 하는지는 32a와 32b가 정한다 |
| `reserve` | `EVENT_CAPACITY`(16)보다 작다. 값은 호출자가 준다(32b) |

### 호출자가 가정하면 안 되는 것 (계약 31)

- `SafeOnEof`의 자식이 부모가 죽은 뒤에도 언제나 산다. 감싼 Job이 breakaway를 허용하지 않으면 자식은 그 Job과 함께 끝날 수 있고(`containment()`가 말한다), 프로세스 트리 강제 종료(작업 관리자, CI 취소)에도 끝난다(설계 7장 종료 경로).
- EOF를 본 자식이 끝난다. 끝나지 않는 자식은 사다리가 끝낸다.
- `terminate`나 `end_recorded`가 정해진 시간 안에 끝난다.
- breakaway가 언제나 된다. 중첩 Job에서 이 확인은 바로 위 Job만 본다: `kill_on_close`가 `Ok(false)`여도 바깥 Job이 닫히며 자식을 끝낼 수 있다.
- `reserve`가 credit을 넘는 상대를 알아본다. 넘은 `Normal` 메시지는 큐를 채워 연결을 끝낼 뿐이다.
- `reserve`가 손실 허용 항목이나 stderr를 지킨다. `reserve`는 그 둘의 버림을 늘린다.
- `end_recorded`가 기록된 프로세스의 자손을 끝낸다. PID만 같은 다른 프로세스를 끝낸다.
- `SafeOnEof`가 연결이 없을 때도 자식의 자손을 남기지 않는다. 연결을 쥔 쪽(엔진)이 죽었거나 연결을 놓은 뒤에 자식이 끝나면, 그 Job은 kill-on-close가 없고 핸들을 쥔 쪽도 없어서 남은 자손(포트를 쥔 손자 포함)을 아무것도 끝내지 않는다. 다음 시작의 `end_recorded`도(뒤에 바뀜, main `5e0d66c`: 장비를 잠그기 전의 `before_lock`에서. ADR 0047) 기록된 프로세스 하나만 끝내고(자식이 이미 끝났으면 `Gone`) 그 자손을 모른다. 그래서 어댑터의 자손이 쥔 포트는 두 길 모두에서 남을 수 있다. 이것은 이름 붙은 한계다: 받을지는 S3-N6, S3-GATE(관문 G7), 32b가 판단하고, 받으면 `safety-gate.md`에 이름 붙은 한계로 적고, 받지 않으면 그 꾸러미가 계약 변경으로 닫는다(꾸러미 S3-C 판정 26절 행 b (5)).
- 생성 시각이 어떤 시계의 시각이다. 두 신원의 생성 시각으로 차례를 정할 수 있다.
- 이 크레이트가 `SafeOnEof`의 `terminate`나 `end_recorded`를 누가 부르는지 본다.
- `end_recorded`가 기록된 신원의 종료 정책을 본다. 신원에는 정책이 없다: `Cooperative`로 띄운 엔진의 신원을 주면 그 엔진도 끝낸다. `SafeOnEof`로 띄운 프로세스의 신원만 주는 것은 호출자의 의무다(위 "`end_recorded`의 대상", HB-1).
- kick 칸의 프레임이 이미 쓰고 있는 프레임이나 `Urgent` 프레임을 앞지른다. kick의 `Receipt` 성공이 상대가 받았다는 뜻이다.
- `QueueFull`이 연결의 끝이다. `Closed`가 지나가는 상태다.

### 시험

- 계약 단위(프로세스 없음). `tests/contract.rs`(뒤에 바뀜, main `e7fef78`: 모듈 `contract`):
  - `contract_31_surface_keeps_its_signatures_and_the_kick_lane_s_place`: 시그니처, `Urgent < Kick < Flow < Normal`, `KICK_SEND_SLOTS`의 값, 생성 시각이 신원의 일부다.
  - `a_safe_on_eof_launch_validates_the_executable_like_the_other_policies`: 세 정책 모두 없는 실행 파일을 `MissingExecutable`로 거절한다.
  - `only_a_reserve_at_or_above_capacity_is_refused_before_the_launch_checks`: 0부터 15까지 실행 검사로 가고, 16과 `usize::MAX`는 실행 검사보다 먼저 `InvalidReserve`다.
- `src/server.rs`의 `an_invalid_reserve_is_refused_before_this_process_s_stdio_is_taken`: 16 이상은 서빙 표시를 보거나 쓰기 전에 거절한다. 이미 서빙할 때 허용된 정책은 `AlreadyServing`이다.
- `src/queue.rs`의 `every_reserve_preserves_normal_slots_under_all_lossy_kinds_and_stderr`: 모든 허용 값에서 stderr, 손실 허용 메시지와 오류의 합계, Normal 경계와 추가 Urgent 칸을 확인한다.
- 프로세스 시험은 모두 `hbs_testkit::supervise` 아래에 있다(TS-11). `tests/transport/safe_eof.rs`는 EOF, 소유권 해제, 사건 스트림 해제, 기한 대기, 명시적 트리 종료, 부모의 Drop 없는 종료를 본다. `device.rs`의 `a_process_stamp_names_the_same_child_and_rejects_a_different_creation_time`은 자식이 보고한 신원과 연결의 신원, 생성 시각 불일치, 종료 후 같은 신원, 없는 PID와 바로 위 Job을 본다. `reserve.rs`는 양 끝에서 reserve 8과 15, n개와 넘치는 n+1개를 본다. 기존 루트 종료·캡처 취소 시험에도 SafeOnEof를 더했다.
- `kick_and_flow_have_independent_slots_and_urgent_overtakes_both`는 큰 프레임을 쓰는 중에 Normal 16, Flow 8, Kick 8, Urgent 1을 채운다. 각 큐 초과 거부, 거부한 요청의 id 보존, 실제 수신 순서와 종료 뒤 거절을 확인한다.
- S3-N1의 검증 항목(사건으로 촉발하는 프로세스 시험, TS-11, TS-14):
  1. `SafeOnEof`로 띄운 자식은 연결을 놓으면 stdin의 EOF를 보고 스스로 끝난다. 그 사이 어떤 경로도 그것을 강제로 끝내지 않는다(상대의 일지와 종료 코드).
  2. `SafeOnEof`의 `terminate`는 자식과 그 자손을 모두 끝내고 기다린다. 같은 자리의 `Cooperative`는 `ForceForbidden`이다.
  3. 부모 역할의 시험 프로세스가 갑자기 끝나도 `SafeOnEof`의 자식은 그 때문에 끝나지 않고 EOF를 보고 스스로 끝난다. 같은 시나리오의 `OwnedTree` 자식은 부모와 함께 끝난다.
  4. `containment()`는 감독 Job 안에서 "Job 안, kill-on-close, breakaway 안 됨"을 답한다. 그 안에서 `SafeOnEof`로 띄운 자식은 감독 Job을 벗어나지 않는다.
  5. `end_recorded`는 생성 시각이 같은 프로세스만 끝낸다. PID가 같고 생성 시각이 다르면 `NotThatProcess`이고 그 프로세스는 산다.
  6. 장비 연결에서 `reserve`가 n이면, 상대가 손실 허용 알림과 stderr를 넘치게 보낸 뒤에도 `Normal` 메시지 n개가 연결을 끝내지 않고 모두 사건으로 온다. n+1째가 칸을 넘으면 그때만 연결이 끝난다.
  7. kick 칸: `Normal` 요청 16개가 대기열에 있고 `Flow` 프레임이 칸을 채운 동안 쓴 kick 알림은, 상대의 수신 기록에서 앞의 `Urgent` 프레임 바로 다음 프레임이다. kick 칸이 차면 보내기 전에 거절하고 아무것도 넣지 않는다. kick이 칸에 있어도 긴급 요청은 받는다.
  8. 이 크레이트에 단계 표지가 없다. 위 계약 단위 시험의 표지 단언은 본문의 단언으로 바뀐다.

### 근거와 고른 것

- 프로세스 다루기는 이 크레이트 하나에 있다(OD-19 (a)). 저장(계약 51)은 `hbs_rpc`에 닿지 못하고, 고아를 끝내는 규칙이 두 크레이트로 갈리지 않는다. 생성 시각만 견주고 실행 파일 경로를 더하지 않는다.
- `reserve`(OD-18 (a)): 고정 상수를 단언하는 안(OD-18 (b))은 지금 수로 서지 않는다. 손실 허용 항목만 9개, stderr 조각은 15개까지 큐를 채울 수 있어 `STREAM_BUDGET` 8의 `Normal` 메시지와 합하면 16을 넘는다(Step 0 1.1절의 F-3). 다른 큐를 두는 안(OD-18 (c))은 받는 차례(계약 29a)를 흔든다.
- `InvalidReserve`는 이 단계부터 동작한다. 그 거절은 큐의 본문 없이 값만 보므로 골격으로 둘 까닭이 없고, 물결 꾸러미가 거절의 갈래를 지을 일이 없게 한다.
- `SafeOnEof`는 다른 정책과 같은 실행 검사를 먼저 한다. 없는 실행 파일은 `MissingExecutable`이며 실행하지 않는다.
- `containment()`의 답을 `Result<bool, Error>`로 둔 것(계획의 요지는 `Option<bool>`이었다): 확인할 수 없는 답이 OS 이유를 원문으로 싣는다(정직성 규칙 2). 알 수 없음을 `None`이나 `false`로 바꾸지 않는다.
- `own_stamp()`와 `Connection::stamp()`가 `Result`인 것: 생성 시각은 OS 호출로 읽고 그 호출은 실패할 수 있다. 읽지 못한 신원을 0이나 PID만으로 채우지 않는다.
- `end_recorded`가 future인 것(계획의 요지는 동기 함수였다): 끝의 기다림에 상한이 없으므로 부르는 쪽이 한도를 둘 수 있어야 한다. `terminate`와 같은 꼴이다.
- kick 칸의 요청: 이 크레이트는 메서드를 모르므로 칸의 규칙은 요청과 알림에 같다(계약 29a의 원칙). 요청을 거절하는 갈래를 따로 두지 않는다.
- 고르지 않은 안: kick 칸을 묶음 C의 꾸러미가 쓰는 안(OD-20 칸 (b), 설계 16장의 S3-N4w: 두 꾸러미가 이 문서를 쓴다). 감싼 Job에서 벗어나지 않는 안(OD-17 (b): CI가 Job째 끝내면 어댑터도 EOF 없이 죽는다). 자식이 스스로 끝났을 때 자손을 알리기만 하는 안(OD-17의 둘째 물음 (ii): 포트를 쥔 손자가 남는다). 신원과 고아 끝내기를 저장이 Win32로 하는 안(OD-19 (b): 프로세스 다루기가 둘로 갈린다).

## MCP 클라이언트 (T020)

`crates/hbs_rpc/src/mcp/`는 초기화, 전체 도구 목록 나열, 도구 하나 호출만 제공한다. 전송 바닥의 공개 의미와 종료 정책은 바꾸지 않는다. 실제 MCP 서버와는 확인하지 않았다(시험 상대로만 검증했다). 도구의 의미와 도구 결과 안의 도메인 구조는 이 계층에 없다.

### 공개 표면과 사용 순서

| 표면 | 계약 |
|---|---|
| `mcp::McpClient::new(connection, events)` | 아직 요청하지 않은 T014 연결과 그 연결의 사건 스트림을 받아 `(McpClient, McpEvents)`를 만든다. 프로세스를 띄우거나 종료 정책을 선택하지 않는다 |
| `initialize(&mut self)` | 즉시 `initialize` 하나를 큐에 넣고 `BoxFuture<Result<ServerInfo, McpError>>`를 준다. 최초 호출만 허용한다. 성공 응답 검증 → `notifications/initialized` 한 번 쓰기 완료 → Ready 순서다 |
| `server_info()` | Ready이면 `ServerInfo` 사본, 아니면 `None`. `protocol_version()`은 협상된 개정, `response`는 전체 원문, `capabilities()`, `server_info()`, `instructions()`는 원문 JSON 조각이다 |
| `list_tools(&mut self)` | Ready + tools capability가 있어야 요청을 보낸다. 반환 future는 모든 페이지를 따라가 `ToolList { tools, pages }`를 준다. tools는 각 도구 객체의 원문, pages는 알 수 없는 페이지 필드까지 포함하는 전체 응답이다. 실패하면 부분 목록을 성공으로 돌려주지 않는다 |
| `call_tool(&mut self, name, arguments)` | 인자는 JSON 객체 `RawValue`. 즉시 요청 하나를 큐에 넣고 독립적인 응답 future를 준다. 여러 요청을 동시에 기다릴 수 있다. 결과는 원문 `Message`이며 `isError: true`도 결과다 |
| `McpEvents` | 반드시 응답 future와 함께, 초기화 중과 유휴 중에도 계속 소비하는 Stream. T014 사건을 `Transport`로 넘긴다. 서버 요청에는 아래 정책으로 답한 뒤 `ServerRequest { request, reply }`를 내며 reply는 쓰기 결과다 |
| `close_stdin()` | 이후 새 MCP 메시지를 막고 이미 수락한 쓰기 뒤 stdin을 닫는다. 종료·취소 메시지를 만들지 않는다 |
| `wait()` / `close()` | 전자는 프로세스와 IO 회수만 기다린다. 후자는 먼저 `close_stdin()`하고 같은 완료를 기다린다. 둘 다 소유권을 연장하지 않는 future를 준다. 강제 종료 표면은 없다 |
| `pid()`, `end_reason()` | 자신이 소유한 프로세스와 전송 종료 이유. 다른 프로세스 조회·종료는 없다 |
| `McpClient::termination()` → `TerminationSignal` | 소유한 연결의 종료 신호를 그대로 전달한다. MCP 상태로 바꾸거나 사건 스트림에 합치지 않는다. future는 MCP 클라이언트·세션·프로세스의 소유권을 연장하지 않는다 |

호출 순서: 호출자가 확정한 실행 입력과 종료 정책(강제 종료하면 안 되는 상대에는 **Cooperative**)으로 `connect` → `McpClient::new` → `initialize` → 성공 뒤 `list_tools`/`call_tool` → `close`. `McpEvents`를 별도 실행기 작업 또는 응답 future와 함께 구동한다. 사건을 구동하지 않으면 서버가 ping 등의 답을 기다리는 동안 교착할 수 있다. 컴파일되는 사용 예는 `tests/mcp.rs`의 `Fixture`, `drive`, `accepted_revisions_order_raw_fields_and_tools`다. `McpClient`가 유일한 프로세스 소유자이고 사건·응답 future는 소유권을 갖지 않는다. 상위 계층은 받은 서버 설명·instructions·도구 annotations를 신뢰할 수 없는 외부 데이터로 다룬다.

초기화 오류 또는 초기화 future 포기는 그 세션의 초기화를 끝내고 stdin을 닫는다. 다시 초기화하거나 다른 개정으로 보내지 않는다. 초기화 응답을 소비한 뒤 실패를 확인하면 이후 사건 스트림도 새 응답을 보내지 않는다. 도구 future 포기는 원격 취소가 아니다. 도구 요청과 페이지 요청은 자동으로 재시도되지 않으며, 호출자가 새 API 호출을 하는 것은 별개의 명시적 요청이다. `close`와 future 포기에서 프로세스의 수명은 원래 T014 종료 정책을 따른다. 따라서 강제 종료하면 안 되는 상대에는 반드시 Cooperative를 준다(I8, HB-1).

### 개정과 규격 근거

2026-11-17에 공식 페이지와 각 개정의 `schema.ts`를 직접 확인했다. T020 작업에 동봉된 규격 발췌(`mcp-spec-excerpts.md` 1~3절)도 대조했다. 개정 상수·허용 목록·wire 메서드·메시지 구성·검증은 **`src/mcp/wire.rs` 한 곳**에 있다. 호출자는 개정별 분기를 하지 않는다. 같은 초기화 계열을 추가·제거할 때는 이 파일의 `ACCEPTED`와 필요한 wire 검증 정책을 수정하고 시험 상대 계약 시험을 더한다. 새로운 계열은 그 파일의 wire 절차부터 별도로 설계해야 하며 목록에 문자열만 더해 지원한다고 주장하지 않는다.

| 개정 | 판단과 근거 |
|---|---|
| 2025-11-25 | 내는 개정. [lifecycle](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle)의 초기화 절차, [tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools), [schema](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/schema/2025-11-25/schema.ts) |
| 2025-06-18 | 받아들임. 동일한 세 조작과 공통 송신 필드, batch 없음. [tools](https://modelcontextprotocol.io/specification/2025-06-18/server/tools), [schema](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/schema/2025-06-18/schema.ts), 발췌 2절 |
| 2024-11-05 | 받아들임. 동일한 초기화·도구 요청, batch 없음. structuredContent/outputSchema는 이 개정의 알려진 필드가 아니므로 확장 필드처럼 보존한다. [tools](https://modelcontextprotocol.io/specification/2024-11-05/server/tools), [schema](https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/schema/2024-11-05/schema.ts), 발췌 2절 |
| 2025-03-26 | 제외. [basic/index](https://modelcontextprotocol.io/specification/2025-03-26/basic/index)는 batch 수신을 요구하지만 T014는 배열 메시지를 `BatchUnsupported`로 알린다 |
| 2026-07-28 및 나머지 | 지원하지 않는다. 초기화 없는 계열·계열 판별·`server/discover`는 범위 밖. 전용 서버가 initialize를 오류로 거절하면 그 code/message/data(supported 포함)를 그대로 `Rejected`로 돌려주고 종료한다. 근거: 동봉 발췌 3절의 [versioning](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning) 호환표 |

보내는 clientInfo는 `name="hbstudio"`, `version="0.1.0"`인 코드 상수다. 클라이언트 capabilities는 `{}`다. roots/sampling/elicitation/tasks를 선언하지 않는다. 보내는 값은 세 개정에 공통인 필드만 쓰며 환경 변수를 읽지 않는다(ST-3·4). 원문 인자는 문자열 밖 공백만 T014 줄 전송에서 줄인다. 숫자 토큰·중복 키·문자열 escape는 보존한다.

### 검증 범위, 오류와 사건

MCP의 모든 schema를 검증하는 범용 검사기가 아니다. 이 표면이 소비하는 envelope와 도구 descriptor의 다음 필드를 엄격히 확인한다. 모르는 필드는 지우거나 타입을 추측하지 않는다. `content` 원소가 객체이면 바로 그 객체의 중복 키만 검사한다. 원소의 필드 타입·필수 여부, 비객체 원소의 뜻, JSON Schema의 의미·방언·인스턴스는 검사하지 않는다. 결과의 뜻은 상위 클라이언트가 판단한다.

| 대상 | 검사 |
|---|---|
| 모든 결과 | result 객체, 있으면 `_meta` 객체. JSON-RPC code 정수·message 문자열·id 대응은 T014가 검사 |
| InitializeResult | protocolVersion 문자열 및 허용 목록, capabilities 객체, serverInfo 객체와 그 name/version 문자열. instructions는 있으면 문자열 |
| capabilities.tools | 있으면 객체, 그 listChanged는 있으면 boolean. 없으면 나열·호출 모두 `ToolsUnavailable`로 보내기 전에 거절 |
| ListToolsResult | tools 배열, nextCursor는 있으면 문자열(빈 문자열도 있는 cursor). 각 도구는 객체, name 문자열, inputSchema 객체와 type 문자열 `object` 필수 |
| 도구 descriptor | description은 있으면 문자열. inputSchema 및 알려진 개정의 outputSchema는 properties 객체, required 문자열 배열의 모양만 확인. 그 안의 schema는 원문 전달 |
| CallToolResult | content 배열 필수. isError는 있으면 boolean. 2025-06-18/2025-11-25의 structuredContent는 있으면 객체. 없음을 false·빈 객체로 채우지 않음 |

`McpError`는 `Rejected`(JSON-RPC 오류), `NoResponse`(T014 종료 이유), `Transport`(보내기 거절·쓰기 실패), `UnsupportedVersion`, `InvalidResult`(MissingField/WrongType/InvalidValue 및 field 경로), `Pagination`, `ToolsUnavailable`, `NotReady`, `InitializationAlreadyStarted`, `InvalidArguments`를 구분한다. 서버 응답에 대한 오류는 전체 `Message`가 붙어 원문이 보존된다. 비객체 인자는 앞 512바이트, 전송 오류는 기존 Error 발췌를 가진다. 도구 오류·잘못된 결과만으로 자동 재연결하거나 재전송하지 않는다.

T026의 `InvalidKind::DuplicateKey { key }`는 `InvalidResult`에 더한 구분이다(`InvalidKind`는 String을 가지므로 Copy가 아니다). `field`는 겹친 키가 있는 객체의 경로, `response`는 전체 메시지다. 검사 대상은 initialize 결과·capabilities·capabilities.tools·serverInfo, tools/list 결과·도구 객체·inputSchema·알려진 개정의 outputSchema, tools/call 결과·content의 객체 원소다. 모르는 키도 중복이면 거절하고 부분 목록을 내지 않는다. initialize 오류는 Ready가 되지 않고 stdin을 닫는다. 2024-11-05의 outputSchema는 확장 값이므로 내부를 읽지 않는다.

`_meta`, `properties`, `structuredContent`는 기존 객체 타입 검사만 한다. 그 내부, properties의 각 schema, content 원소의 값, 확장 값과 요청 params 내부는 중복을 포함해 원문을 보존한다. 어떤 값을 읽는지에 따른 Studio 규칙이며 상대 서버가 실제로 중복을 보내는지는 미검증이다.

### T026 중복 키 조사 31개 사례의 계약

모든 행의 기대값은 거절이다. JSON-RPC 행은 Fault와 원문 발췌로 드러나며 대기 요청이 유지된다. MCP 행은 해당 조작 전체가 InvalidResult로 끝나고 전체 응답이 붙는다. 표의 원문 내부 보존 규칙은 별도 opaque 시험으로 고정한다.

| 사례 | 중복 키 | 검사 객체 / 결과 |
|---|---|---|
| J1 | id (문자열 둘) | 메시지 / Fault |
| J2 | id (문자열·null) | 메시지 / Fault |
| J3 | jsonrpc (1.0→2.0) | 메시지 / Fault |
| J4 | jsonrpc (2.0→1.0) | 메시지 / Fault |
| J5 | result | 메시지 / Fault |
| J6 | error (문자열→객체) | 메시지 / Fault |
| J7 | error (객체→문자열) | 메시지 / Fault |
| J8 | code (문자열→정수) | error / Fault |
| J9 | code (정수→문자열) | error / Fault |
| J10 | method (other→ping) | 메시지 / Fault, 답 없음 |
| J11 | method (ping→other) | 메시지 / Fault, 답 없음 |
| J12 | params | 메시지 / Fault |
| I1 | protocolVersion (미지원→지원) | result / 초기화 실패 |
| I2 | protocolVersion (지원→미지원) | result / 초기화 실패 |
| I3 | capabilities | result / 초기화 실패 |
| I4 | tools | result.capabilities / 초기화 실패 |
| I5 | name | result.serverInfo / 초기화 실패 |
| I6 | instructions | result / 초기화 실패 |
| L1 | tools | result / 목록 전체 실패 |
| L2 | nextCursor | result / 목록 전체 실패, 다음 요청 없음 |
| L3 | name (문자열 둘) | result.tools[0] / 목록 전체 실패 |
| L4 | name (문자열·숫자) | result.tools[0] / 목록 전체 실패 |
| L5 | inputSchema | result.tools[0] / 목록 전체 실패 |
| L6 | properties | result.tools[0].inputSchema / 목록 전체 실패 |
| L7 | required | result.tools[0].inputSchema / 목록 전체 실패 |
| C1 | content | result / 호출 실패 |
| C2 | isError (true→false) | result / 호출 실패 |
| C3 | isError (문자열→true) | result / 호출 실패 |
| C4 | text | result.content[0] / 호출 실패 |
| C5 | structuredContent | result / 호출 실패 |
| C6 | result | 메시지 / Fault |

시험: `duplicate_survey_rpc_rows_and_decoded_keys_are_rejected`, `duplicate_survey_initialize_rows_fail_the_session`, `duplicate_survey_list_and_call_rows_fail_whole_operations`. 실제 연결의 짝짓기와 답 없음은 `duplicate_ids_do_not_complete_any_request_and_valid_replies_still_work`, `duplicate_server_methods_are_faults_without_replies`. 내부 원문·구개정 확장은 `opaque_rpc_values_keep_duplicate_keys_and_spelling`, `opaque_interiors_and_old_revision_extensions_are_preserved`. stdin 자동 닫기는 `initialization_failure_and_abandonment_close_stdin_before_explicit_close`가 명시적 close 전에 실제 EOF와 종료를 확인한다.

JSON 아닌 줄·미지 알림·목록 변경/로그 알림은 기존 사건을 그대로 넘기고 연결을 계속한다. 목록 변경 알림에 따른 자동 나열은 없다. 서버 `ping`은 `{}` 결과 한 번, 나머지 요청은 `-32601` 오류 한 번으로 답하고 둘 다 원문과 쓰기 결과를 사건으로 올린다. null/비정수 요청 ID와 배열 params는 MCP 형식 위반 사건으로 올리며 답하지 않는다. 종료·초기화 실패 후 요청은 `RequestAfterClose`로 넘기고 답하지 않는다. `Message`·`Fault`의 수신 큐 초과·줄 길이 초과·EOF의 종료 규칙은 T014와 같다. T057의 `StderrDropped`도 `Transport`로 넘긴다. 사건 스트림 완료와 프로세스 회수 완료는 서로 다르다.

페이지 cursor는 해석하거나 변형하지 않는다([pagination](https://modelcontextprotocol.io/specification/2025-11-25/server/utilities/pagination)). 한번 얻은 cursor가 다시 나타나면 다음 요청 전에 `RepeatedCursor`. nextCursor가 없을 때만 목록 완료다. 빈 목록은 유효하다. 끝나지 않는 새 cursor 열은 64번째 페이지가 다음 cursor를 내는 순간 `Pages` 오류다. 별도로 응답 누적 4 MiB 또는 도구 4096개 초과는 `Bytes`/`Tools` 오류다. 이 값은 서버 보장이 아닌 코드 상수이며 빈 페이지 무한 순회와 payload·도구 메타데이터 누적을 각각 제한한다. Message의 전체 원문·필드 조각 및 도구 조각을 함께 보관하므로 정상 목록의 payload 사본은 약 12 MiB 이내이고 파싱 메타데이터·cursor 및 현재 프레임이 더해진다. 호출자가 반환값을 계속 보관하는 메모리는 호출자 책임이다.

### 따르지 않는 권고와 미검증 가정

타임아웃·취소 알림·주기적 ping·재연결 권고는 ST-3과 접점 4.10에 따라 적용하지 않는다. 응답이 없으면 응답/전송 종료/호출자 포기까지 기다린다. [lifecycle](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle)의 stdio 종료 권고 중 stdin 닫기와 종료 대기만 쓰고, SIGTERM/SIGKILL은 I8·HB-1 때문에 적용하지 않는다. 프로세스가 EOF를 무시하면 종료 대기도 끝나지 않을 수 있다.

2025-11-25 [basic/index](https://modelcontextprotocol.io/specification/2025-11-25/basic/index)의 JSON Schema 방언에 따른 검증 요구는 T020의 결정 5에 따라 **검증을 할 때 선언된/기본 방언으로 한다**로 읽는다. 이 계층은 스키마를 원문으로 넘기고 인자·구조화 결과를 스키마로 검사하지 않는다. MUST를 검사기 구현 의무로 읽는 해석과는 차이가 있음을 명시한다.

호출자는 응답이 반드시 오거나 도구 목록이 불변이라고 가정하면 안 된다. `isError`의 부재/false가 도구의 도메인 성공이나 테스트 통과를 뜻하지 않는다. 연결 성공은 기대한 도구의 존재를 보장하지 않는다. 이 계층이 요청을 다시 보내거나 초기화 계열을 판별하지 않는다. 실제 서버의 개정·framing·서버 역방향 요청은 확인하지 않았다(시험 상대로만 검증했다).

### 시험 상대와 수용 기준

시험 상대는 `tests/mcp_support/peer.rs`, 컴파일되는 계약 fixture는 `tests/mcp.rs`다(뒤에 바뀜, 꾸러미 FU-TOOL, main `e7fef78`: 상대는 `tests/mcp/peer.rs`, fixture는 모듈 `mcp`의 `tests/mcp/mod.rs`이고, 상대를 고르는 이름은 `mcp::peer::entry`다). Cargo integration test 실행 파일을 `peer::entry`로 선택하고 가짜 계획만 명시적 환경에 넘긴다. 제품의 bin/example/feature와 환경 스위치를 추가하지 않았다. 시험은 `hbs_testkit::supervise`의 작업자로 돌고, 기록은 그 사례 폴더(`target\testkit\case-*`) 안에만 둔다. 기존 T014 시험은 수정하지 않았다.

| T020 기준 | 시험/증거 |
|---|---|
| 1~3, 6, 8, 10 | `accepted_revisions_order_raw_fields_and_tools`: 세 개정, 순서, raw 값·큰 수·중복 키·opaque cursor, isError 결과 |
| 4 | `failed_initialization_is_terminal_with_original_response`, `silence_is_pending_until_close_and_abnormal_exit_ends_all_requests`: 거절/미지원/누락/잘못된 타입/EOF/종료 뒤 추가 메시지 없음 |
| 5, 9, 14~15 | silence 시험과 `dropping_pending_sends_no_cancel_and_dropping_initialization_cannot_restart`: 사건 장벽 뒤 Pending 확인, EOF/비정상 종료, 여러 미완료 요청, 취소·재전송 없음 |
| 7 | `tools_capability_empty_list_and_bad_arguments_are_explicit`, `pagination_has_cursor_page_tool_and_byte_bounds`: capability 없음, 빈 목록, cursor 반복과 세 한도 |
| 8, 11 | `malformed_tool_envelopes_are_distinct_and_preserve_source`, `rpc_errors_and_no_response_never_become_tool_results`: 필수 필드·타입과 raw 오류, list/call의 EOF·비정상 종료 |
| 12~13 | `server_requests_and_unrecognized_messages_are_visible_and_connection_continues`: 초기화 중 ping, 네 미지원 요청, 일반 로그 줄·세 알림, 계속 호출 |
| 16~18 | integration test만으로 시험 상대 제공, release 라이브러리 문자열 검사·normal dependency tree·기존 시험·gate는 T020 작업 기록에 있다 |
| 19 | 이 절의 표면·규격·검증 경계·권고와 한계 |
| 20 | 위 OwnedTree 설명과 호출자가 가정하면 안 되는 것. 구성원별 종료·중간 오류 뒤 상태 설명 |
| 21 (추가 1) | `a_list_shorter_than_its_count_in_room_enough_completes_the_drain`(꾸러미 S1-3에서 변동 상태가 완료로 바뀌어 이전의 `changing_membership_is_neither_an_error_nor_completion`을 대신한다), `partial_membership_and_real_query_errors_stay_distinct`. 정상 종료 관측, 기존 transport 파일 순차 반복 결과와 최종 gate는 T020 작업 기록에 있다 |

### N6 호스트의 읽기 전용 프로세스 생존 관찰

recorded_life(ProcessStamp)는 RecordedLife의 Alive, Gone, NotThatProcess를 돌려준다. PID와 생성 표식을 같은 읽기 전용 프로세스 핸들에서 확인하고 종료 상태를 기다림 없이 조회한다. PID 재사용은 NotThatProcess이며 접근 실패는 OperatingSystem 오류다. 어떤 프로세스도 종료하지 않고 이름이나 목록으로 찾지 않는다. 호스트는 Gone/NotThatProcess만 저장소의 Gone으로 옮기고 오류는 원인 있는 Unknown으로 준다. end_recorded의 뜻은 그대로다. N6/GATE의 호스트만 고아의 첫 관찰과 EOF 기한을 확인한 뒤 그 종료 함수를 호출한다.

### 판정 37: 빈 Windows 자식 환경

빈 ExplicitOnly의 SystemRoot는 GetSystemWindowsDirectoryW의 답이다. hbs_rpc의 공통 LaunchSpec 실행 한 곳에서만 더하며 API 실패·고정 버퍼 초과는 프로세스 생성 전 OperatingSystem 오류다. 기본 경로·환경 상속·환경 변수 읽기·설정은 없다. 매니페스트의 windows 기능을 바꾸지 않고 기존 Kernel32 직접 바인딩 자리에 UINT(LPWSTR, UINT) 선언을 둔다. 근거: [Microsoft GetSystemWindowsDirectoryW](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemwindowsdirectoryw). 외부 소스 코드는 가져오지 않았다.

empty_environment_child_has_exactly_the_os_system_root는 자식의 환경이 정확히 한 변수이고 OS API 답과 같음을 검사한다. S3-GATE orphans 시험은 같은 빈 환경으로 파일/127.0.0.1 점유 상대를 띄워 소켓 초기화, 살아 있음, 기한 뒤 종료를 검사한다. 명시한 가짜 환경 쌍의 기존 시험은 그 쌍만 받는 규칙을 계속 검증한다.

### 자식 종료의 관찰 (33d, 판정 53)

`Connection::process_exit()`는 그 연결이 띄운 자식의 OS 대기 결과 `Result<Exit, Error>`를 비동기로 돌려준다. 여러 관찰자가 같은 상태를 받을 수 있다. 돌려준 future는 `Clone`이고 복제마다 같은 결과를 준다(꾸러미 SIM-REAP). 프로세스 감독 스레드가 자식 핸들에서 얻은 결과를 파이프 작업자 합류보다 먼저 발행한다. `wait()`는 입출력 작업자 합류까지 포함한다. 표준 출력 EOF와 자식 종료는 독립 사건이다. 관찰 future에는 자식을 끝내는 권한이 없다.

## 적합성 실행의 유한 stderr 수집 (계약 34)

`connect_device_capturing_stderr`는 장비 통로와 별도의 수집 결과를 돌려준다. 유한한 적합성 실행이 EOF 안전 순서와 바이트 증거를 검사할 때 사용한다. RPC 읽기와 stderr 비우기는 독립이다. 자식의 stderr 바이트 전체를 EOF까지 별도로 읽어 기존 `MAX_CAPTURE_BYTES` 안에서 보존한다. 상한 초과나 읽기 실패는 수집 오류와 원문 앞부분을 남긴다. 수집 결과가 확정되기 전에 자식 실행을 통과로 판정할 수 없다. 일반 장비 통로의 stderr 사건, 예약 자리, 누락 계수는 계약 20·31을 따른다.

## 5단계 계약 39 · 코드 명령

Server의 역방향 요청은 Connection과 동일한 유한 pending 표와 쓰기 차선을 쓴다. 반대 방향의 요청이 같은 ID를 써도 원래 pending을 완료시키지 않는다. EOF·전송 실패가 남은 요청을 깨우며 호출자가 자동으로 재전송하지 않는다. [손 기준과 묶음 D](hbs_wire.md#32-계약-39--코드-명령의-묶음-d)

## 사람이 읽는 글 (꾸러미 FU3-ENG 수정 회차 F4)

이 크레이트의 값을 사람이 읽는 글은 여기 한 곳에서 짓는다(`src/said.rs`). 앱의 화면(`hbs_engine_client`의 `EngineEnd::detail_in`, `ClientError`의 세부), `hbs_cli`의 콘솔(엔진 제어의 `hbs: Engine control: Unavailable (…)` 줄), `hbs_link`의 적합성 실패와 명령 연결의 `words`가 같은 사실을 같은 낱말로 말하게 하려는 것이다. 앞에는 세 크레이트가 같은 글을 따로 지어 낱말이 갈렸다(`Input closed` / `입력 닫힘`과 `Standard input closed` / `표준 입력이 닫힘`, UTF-8이 아닌 발췌의 꼴 같은 것).

- 이 크레이트는 언어를 고르지 않는다. 사람의 낱말은 `(영어, 한국어)`의 짝이고, 부르는 쪽이 제 언어의 고르개를 준다: `pub type Labels = fn(&'static str, &'static str) -> &'static str`(`hbs_schema`의 `Language::labels()`가 이 꼴이다). 의존은 늘지 않는다.
- 운영체제와 상대가 쓴 글은 쓴 그대로다. 값의 `Debug` 꼴은 글에 들지 않는다. `ErrorKind`는 부르는 쪽의 분류이지 낱말이 아니라 넣지 않는다.

| 값 | 글 |
|---|---|
| `Error::said()` | `<operation> · <detail>`, 경로가 있으면 ` · <path>`, 발췌가 있으면 ` · <발췌>`. UTF-8이 아닌 발췌도 ` · ` 뒤에 오고, 바이트마다 16진 두 자리를 빈칸 하나로 띄운다(` · ff fe 41`). 언어와 상관없다. 뒤에 바뀜(꾸러미 BB3-FIX-FN, 판정 J96의 5): 앞에는 16진 앞에 ` · `가 없었다(바이트마다 ` <16진 두 자리>`). 설명서 「hbs engine」과 `hbs_cli.md` 22.5의 꼴이 맞았다 |
| `EndReason::said(labels)` | `StdoutClosed` `Standard output closed` / `표준 출력이 닫힘`, `OwnerDropped` `Connection owner closed` / `연결 소유자가 닫힘`, `InputClosed` `Standard input closed` / `표준 입력이 닫힘`, `Fault(error)`는 `error.said()` |
| `RequestError::said(labels)` | `No response: <끝 사유>` / `응답 없음: <끝 사유>` |
| `Reaped::said(labels)` | `Exit code <n>` / `종료 코드 <n>`, 코드 없음 `Exit code unknown` / `종료 코드 알 수 없음`, `StillRunning` `Still running after the limit` / `한도가 지나도 실행 중`, `Failed(error)`는 `error.said()`. `Unsettled`(꾸러미 SIM-REAP)는 그 종료 코드의 글 뒤에 ` · `와, `failure`가 없으면 `End of remaining processes and output unconfirmed after the limit` / `한도가 지나도 남은 프로세스와 출력의 끝 확인 못 함`, 있으면 `error.said()` |
| `StderrLoss::said(labels)` | `Discarded stderr bytes: <n>` / `버린 표준 오류 바이트: <n>`. 넘쳐 아래 한계인 수는 뒤에 ` or more` / ` 이상` |
| `DropCount::said(labels)` | `Discarded messages / faults: <messages> / <faults>` / `버린 메시지 / 형식 위반: <messages> / <faults>`. 넘침은 위와 같다 |
| `Event::said(labels)` | 메시지는 받은 줄, stderr는 그 바이트(UTF-8이 아닌 바이트는 U+FFFD), 그 밖은 위의 글 |
| `Error::said_with_paths(show)` | `Error::said()`와 같고 경로만 `show(path)`가 준 이름이다(꾸러미 FU3-FIX-A 2회차) |

- `Display`(`<operation>: <ErrorKind>: <detail> (<path>) [excerpt: …]`)는 그대로다. 그것을 바이트로 지니는 곳(`hbs_link`의 명령 연결이 기록에 주는 `Fault::detail`)이 있어서다.
- **글의 자리(꾸러미 FU3-FIX-A 2회차, 판정 J89의 N3).** 오류의 경로는 띄운 프로그램이나 띄우기 검증이 본 작업 폴더다(`LaunchSpec::command`가 없는 작업 폴더를 `validate cwd · existing absolute directory required · <폴더>`로 거부한다). AI 조작의 글은 그 경로를 열린 프로젝트 밖의 절대 경로로 싣지 않는다(계약 59 7절). 그 글을 짓는 쪽이 `said_with_paths`에 자리의 이름을 준다(`hbs_station.md`의 `message_with_paths`, `hbs_view_run.md`의 `engine_place`). 이 크레이트는 자리를 고르지 않는다.
- 시험: `said::tests::the_values_of_the_transport_are_said_in_words`(손으로 쓴 글: 두 언어, 발췌의 두 꼴과 UTF-8이 아닌 발췌 앞의 ` · `, 아래 한계, `show`가 준 경로의 이름. 엔진의 줄은 `hbs_cli`의 `tests/bb3_fn`의 `a_control_line_that_is_not_utf8_is_said_in_hex_after_its_separator`). `process::tests::a_missing_working_folder_is_the_path_of_its_refusal`(없는 작업 폴더의 거부가 그 폴더를 경로로 쥐고, `said_with_paths`가 그 이름만 바꾼다).

## P3-C2 · 묶음 E (계약 변경 P3-C2, ADR 0061)

이 크레이트의 표면과 한도는 바뀌지 않는다. 묶음 E의 메서드([hbs_wire.md](hbs_wire.md)의 「P3-C2」)는 모두 일반 칸(`Lane::Normal`)으로 보내고 받는다. `device.session_event`는 손실 없는 알림이라 받는 쪽이 Normal로 분류한다(Lossy가 아니다, `hbs_link.md`의 「P3-C2」. 뒤에 넓힘, 계약 변경 P3-C2A: 받는 쪽 분류에 자리를 세는 넷째 갈래를 더하고 세션 사건을 그 갈래로 받는다, 아래 「P3-C2A」). 세션 정지를 일반 호출보다 먼저 처리하는 것은 어댑터 런타임의 처리 차례이고 칸이 아니다(`hbs_adapter.md`의 「P3-C2」). 표 파일은 한 줄(`MAX_LINE_BYTES`)에 싣지 않고 저장한 입력의 경로로 간다. 아티팩트도 파이프로 싣지 않는다(ADR 0061 결정 9).

## P3-C2A · 받는 쪽 분류의 넷째 갈래: 자리를 세는 칸 (계약 변경 P3-C2A, ADR 0075)

[ADR 0075](../adr/0075-session-stop-safety.md)의 이 크레이트 몫이고 계약 20의 「받는 쪽 분류」를 넓힌다. 계약만 있고 구현은 어댑터와 링크의 조각이다. 표면의 이름(`Intake`의 넷째 갈래 `Budgeted`, `DevicePolicy`의 자리 수 `budget`, 받아들이는 가장 큰 수 `BUDGET_MAX` 64)은 그 조각이 이 규칙 안에서 정하고 보고한다. 꾸러미 P3-SES가 구현했다: 자리 수는 정책이 아니라 분류의 답이 지닌다(`Intake::Budgeted { places }`, `BUDGET_MAX` 64). 아래의 `budget`은 그 수다.

`Budgeted`로 분류한 메시지는 받는 큐에 지금 든 `Budgeted` 메시지가 `budget`개보다 적으면 16칸이 차 있어도 넣는다. 그 자리는 `EVENT_CAPACITY` 밖이고 다른 규칙이 보는 큐의 길이(16칸, `Urgent`의 예약 칸, `reserve`, 손실 허용 여유, stderr 조각)에 들지 않는다. `budget`개가 이미 들어 있으면 `Normal`로 분류한 메시지와 같이 다룬다(빈칸이 없으면 마지막 `Fault(QueueFull)`). 어느 때도 버리고 세지 않으며 받은 차례는 그대로다(`Urgent`의 예약 칸과 같은 방식). 그래서 호출자가 날아올 수 있는 `Budgeted` 메시지를 `budget` 이하로 묶으면 그 메시지는 호출자가 얼마나 늦게 꺼내든, 스트림과 일지가 무엇을 하든 연결을 끝내지 못한다. `budget`이 0이면 `Normal`과 같다: 지금의 모든 호출자는 0이고 동작이 그대로다. `BUDGET_MAX`를 넘는 `budget`은 `reserve`의 거절과 같은 자리에서 거절한다. `Urgent`, `Normal`, `Lossy`의 규칙과 보내는 큐는 글자 그대로다. 이 칸을 쓰는 것은 세션 사건이다(`hbs_link.md`의 「P3-C2A」).
