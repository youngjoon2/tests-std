# 접점 47: 한도 있는 감독기와 재생 상대 (`hbs_testkit`)

계약 47의 설명 문서다. 코드는 `crates/hbs_testkit/`에 있다.

- 크레이트: `hbs_testkit`. 개발 전용 계층이다. 다른 크레이트는 dev 의존으로만 쓴다. `hbs_` 크레이트에도 외부 크레이트에도 의존하지 않는다. 정책의 `spawn` 집합에 있어 프로세스를 띄우고, 외부 함수(kernel32, 20절의 shell32와 ole32)를 선언한다. 3단계 넓힘의 루프백 상대와 `! grip port`는 `std::net`으로 127.0.0.1에만 묶는다(정책 `device` 규칙의 이 크레이트 예외, TS-6. 12절).
- 대상: 라이브러리 하나와 실행 파일 `hbs-peer`(`hbs-peer.exe`) 하나.
- 하는 일: 자식 프로세스를 기다리는 시험을 한도 안에 가두고, 시험이 띄운 프로세스를 남기지 않는다(TS-11). 시험 폴더를 배타적으로 만든다(TS-12). 기준 대화록을 코덱 없이 원문 줄로 되돌려주는 상대가 있다(설계 11장 규칙 5). 3단계에는 그 상대의 결함 지시, 127.0.0.1 루프백 상대, 뿌리만 끝내는 도우미가 더해진다(12절).
- 상태: 동작한다. 계약을 병합할 때 동작하는 코드와 그 시험이 함께 들어갔다(꾸러미 S1-C 결정 2절 8번). 1단계의 프로세스 시험이 이 감독기 아래에서 돈다. 이 문서에는 "이 단계에 없음"을 돌려주는 자리가 없다. 3단계 넓힘(12절)도 S3-F1이 구현했다: 새 지시 일곱, 루프백 상대, 뿌리만 끝내는 도우미가 계약대로 동작한다(12.1절).
- 제품에 관한 지식이 없다. 메서드 이름, JSON, 필드, 종료 코드의 뜻을 모른다. 재생 상대의 대본 형식 줄(`hbs-transcript 1`)만 안다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 개발 전용 크레이트: 한도 있는 감독기, 원문 fixture로 답하는 상대 | 설계 11장 크레이트 표, 규칙 5. `architecture/overview.md` DR-3, DR-5 |
| 1단계 앞에 병합할 계약 목록의 "한도 있는 감독기" | 설계 12장 1단계 |
| 감독기의 원료는 피벗 전 감독기 파일 세 개다 | 설계 12장 S0-2, 부록 A. 태그 `pre-pivot`의 옛 대역 크레이트 시험 |
| 답이 오지 않으면 정해진 시간 안에 실패하고, 무엇을 기다렸는지 보이고, 띄운 것을 남기지 않는다. 시험이 하나도 돌지 않으면 통과하지 않는다 | `architecture/quality-rules.md` TS-11 |
| 폴더는 성공하면 지우고, 남의 폴더를 열거나 덮거나 지우지 않는다. 생성물은 `target\` 아래에 둔다 | TS-12, AR-6 |
| 사건으로 촉발하고, 멈춤에는 넉넉한 기한의 시험을 둔다 | TS-14 |
| Job 완료 알림은 보장되지 않으므로 구성원 목록으로 비었는지 묻는다 | `docs/interfaces/hbs_rpc.md`(Job 알림의 비보장), Microsoft Learn `JOBOBJECT_ASSOCIATE_COMPLETION_PORT` |
| 목록이 센 수보다 짧으면 버퍼를 늘려 다시 묻는다 | Microsoft Learn `JOBOBJECT_BASIC_PROCESS_ID_LIST` |
| 버퍼가 넉넉해도 목록이 센 수보다 짧을 수 있다: 스스로 끝나는 중인 구성원은 세지만 목록에 없다. `CREATE_NO_WINDOW`로 띄운 콘솔 프로그램의 `conhost.exe`도 같은 Job의 구성원이다 | 꾸러미 S1-F1의 실험: 콘솔 프로그램이 끝난 뒤 그 `conhost.exe`가 (센 수 1, 목록 1)에서 (센 수 1, 목록 0)을 거쳐 (0, 0)이 되는 것을 봤다. 전체 gate에서는 (센 수 2, 목록 1, 버퍼 2)를 봤다 |
| 프로세스 객체는 그 프로세스가 연 핸들을 모두 닫은 뒤에 신호된다. 끝내기는 비동기이고, 끝났는지는 프로세스 핸들로 기다린다. 이미 끝난 프로세스를 끝내면 접근 거부다 | Microsoft Learn `ExitProcess`(비고 6·8단계), `TerminateProcess`(비고) |
| 끝난 구성원은 핸들이 닫히기 전에 구성원 목록에서 빠진다(그래서 빈 목록은 핸들이 닫혔다는 뜻이 아니다) | 꾸러미 S1-F1의 실험: `TerminateJobObject`가 돌아온 직후 목록이 비어 있었고, 그때 구성원은 아직 신호되지 않았고 그 구성원이 배타적으로 연 파일은 잠겨 있었다(400회 모두). 신호된 뒤에는 파일이 언제나 열렸다 |
| 멈춘 채 띄운 자식의 첫 스레드를 그 자식의 스레드 스냅샷에서 찾는다. 스레드 id는 그 스레드가 끝나면 다시 쓰일 수 있어 연 핸들의 프로세스를 확인한다 | Microsoft Learn `PssCaptureSnapshot`, `PssWalkSnapshot`, `PSS_THREAD_ENTRY`, `GetProcessIdOfThread`, `ResumeThread`. 꾸러미 GATE-DIAG(앞의 방법이 PC 전체의 스레드 수를 따른다), GATE-SPAWN(찾아 깨우기 한 번의 중앙값이 약 80 ms에서 0.2 ms로 줄고 스레드 4,000개를 더해도 같았다) |
| 자식은 argv로만 띄운다. `.cmd`·`.bat`, PATH 탐색, 셸 문자열은 없다. 콘솔 창은 보이지 않는다 | `AGENTS.md` 4절. `architecture/interfaces.md` 4.10절 |
| 표면(`Limits`, `Role`, `supervise`, `Bounded`, `run_bounded`, `scratch_dir`), 재생 상대의 동작 | 꾸러미 S1-C 계획 계약 47, 결정 OD-36 |
| 대본 형식: 첫 줄 `hbs-transcript 1 ...`, `> `·`< ` 줄, `! exit <code>` | 꾸러미 S1-C 계획 계약 18의 기준 대화록, 5장 |
| 3단계 넓힘(12절): 재생 상대의 새 지시(읽지 않고 붙잡기, EOF를 무시, 늦은 응답, 줄 가운데에서 끝남, 이름 붙은 바이트 접두의 줄을 세지 않음, 포트를 쥠), 루프백 상대, 뿌리만 끝내는 도우미, breakaway를 허용하지 않는 Job. 글과 지시 철자는 계약 행, 본문은 S3-F1 | 꾸러미 S3-C의 N 계획(`plan.md`) 4절 "계약 47 넓힘", 2절 4행, OD-89, 부록 1(`part-engine.md`) 1.6절, 부록 3(`part-adapter.md`) 1.4절, G 계획(`S3-CG\plan.md`) OD-40 (a)와 B-18, Step 0(`step0.md`) 1.1절의 F-2. 설계 12장 "안전 관문"의 G4, G7, I13, 16장 3.4절의 47 넓힘 행 |
| 늦은 응답은 시간이 아니라 사건(다음 요청)으로 정한다. 상대는 원문으로 답하고 시험 대상의 코덱이나 파서로 답을 짓지 않는다 | TS-14, TS-7, FX-3. N 계획 T-4, 부록 1 X-2 |
| breakaway를 청한 띄우기는 그것을 허용하는 한도가 없는 Job 안에서 접근 거부로 거절된다 | Microsoft Learn `CREATE_BREAKAWAY_FROM_JOB`(감싼 Job이 `JOB_OBJECT_LIMIT_BREAKAWAY_OK`를 켜야 한다). 꾸러미 S3-C1 행 c의 시험이 본 답(`ERROR_ACCESS_DENIED`, 5)이다(11절) |
| 시험의 판정이 같은 시험 프로세스의 다른 시험이 주는 부하로 뒤집히지 않는다. 제품의 기한은 그대로 둔다 | `AGENTS.md` 12절. 주도 세션의 판정 J78, J82. 꾸러미 FU3-CONF(18절) |

## 2. 공개 표면

```rust
#[derive(Clone, Copy, Debug)] pub struct Limits { pub case: Duration, pub reap: Duration }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Role { Supervisor, Worker }
pub fn supervise(test_name: &str, limits: Limits) -> Role;
pub fn supervise_alone(test_name: &str, limits: Limits) -> Role; // 18절(FU3-CONF)

#[derive(Clone, Debug, PartialEq, Eq)] pub struct Bounded { pub exit_code: Option<i64>, pub stdout: Vec<u8>, pub stderr: Vec<u8> }
pub fn run_bounded(program: &Path, args: &[OsString], cwd: &Path, stdin: &[u8], limits: Limits) -> Bounded;
pub fn start_unread_stdout(program: &Path, args: &[OsString], cwd: &Path, limits: Limits) -> Unread; // 14절(LOAD)
pub fn hold_member(root: u32) -> HeldMember; // 19절(SIM-REAP)

pub fn scratch_dir(prefix: &str) -> PathBuf;

pub fn in_worker() -> bool; // 20절(TEST-STORE)
pub fn user_folder() -> PathBuf; // 20절
pub fn user_environment() -> Vec<(OsString, OsString)>; // 20절

pub mod peer {
    pub const SCRIPT_SUFFIX: &str = ".script";
    pub const JOURNAL_SUFFIX: &str = ".journal";
    pub const SCRIPT_FORMAT: &str = "hbs-transcript 1";
    pub const JOURNAL_ARG_PREFIX: &str = "# arg ";
    pub const EXIT_SETUP: u8 = 90;
    pub const EXIT_BEYOND_SCRIPT: u8 = 91;
    pub const EXIT_IO: u8 = 92;
    pub fn script_path(program: &Path) -> PathBuf;
    pub fn journal_path(program: &Path) -> PathBuf;

    // 3단계 넓힘(12.2절): 실행되는 지시의 철자
    pub const DIRECTIVE_STALL: &str = "! stall";
    pub const DIRECTIVE_LINGER: &str = "! linger";
    pub const DIRECTIVE_LATE: &str = "! late";
    pub const DIRECTIVE_CUT: &str = "! cut";
    pub const DIRECTIVE_ASIDE: &str = "! aside";
    pub const DIRECTIVE_GRIP_FILE: &str = "! grip file";
    pub const DIRECTIVE_GRIP_PORT: &str = "! grip port";

    // FX-UI2c(17절): 받은 바이트를 응답 줄에 넣는 머리 지시와 그 실패 코드
    pub const DIRECTIVE_CAPTURE: &str = "! capture";
    pub const EXIT_CAPTURE: u8 = 93;

    // 꾸러미 LOAD-5(12.2절, 12.3절): 섬기기 직전에 일지에 적는 준비 줄
    pub const DIRECTIVE_READY: &str = "! ready";
    pub const JOURNAL_READY: &str = "# ready";
}
```

계획의 표면에 `Bounded`의 파생 trait과 `peer` 모듈을 더했다. 실행 파일과 시험이 파일 이름 규칙과 종료 코드를 한 곳에서 읽게 하려는 것이다. 주도 세션이 받아들였다(꾸러미 S1-C 결정 6절 14번).

S3-F1이 구현한 루프백 상대와 뿌리만 끝내는 도우미의 공개 표면은 12.4절과 12.5절 그대로다. 루프백 상대의 `close_later_connections`와 `later_connections`는 꾸러미 LOAD-2가 더했다(12.4절의 「뒤의 연결 닫기」). `hold_later_connections`와 `wait_later_connections`는 꾸러미 ENG-LATE가 더했다(12.4절의 「뒤의 연결 붙잡기」). 재생 상대의 머리 지시 `! ready`와 그 일지 줄 `# ready`(`DIRECTIVE_READY`, `JOURNAL_READY`)는 꾸러미 LOAD-5가 더했다(12.2절, 12.3절).

모든 실패는 panic이다. 시험 도구이고, 실패한 감독은 시험의 실패이기 때문이다. panic 문구는 아래 각 절이 적는 것을 담는다.

## 3. 한도 있는 감독기: `supervise`

### 3.1 쓰는 법

시험 함수의 맨 앞, 프로세스를 띄우는 어떤 일보다 먼저 부른다.

```rust
const LIMITS: Limits = Limits { case: Duration::from_secs(60), reap: Duration::from_secs(10) };

#[test]
fn launches_a_peer() {
    if supervise("module::launches_a_peer", LIMITS) == Role::Supervisor {
        return;
    }
    // 본문은 작업자에서 돈다.
}
```

`test_name`은 libtest가 보이는 시험의 전체 이름이다(통합 시험이면 크레이트 이름을 뺀 모듈 경로와 함수 이름). 한도는 시험의 상수다. 제품의 타임아웃이나 설정이 아니고 명령줄이나 환경 변수로 바꿀 수 없다.

### 3.2 감독 쪽

시험 프로세스에서 부르면 이렇게 한다.

1. 부른 스레드의 이름이 `test_name`과 같은지 본다. 다르면 아무것도 띄우지 않고 panic한다(두 이름을 적는다). 맞으면 이 시험 프로세스의 공유 차례를 받는다(18절. 혼자 도는 사례가 기다리거나 도는 동안 기다린다). 차례는 사례가 끝나거나 panic할 때 돌려준다.
2. `scratch_dir("case")`로 사례 폴더를, `scratch_dir("user")`로 사용자 폴더를 만든다(20절).
3. 같은 시험 실행 파일을 다시 띄운다. 인자는 `--exact <test_name> --nocapture --test-threads=1 --skip "hbs-testkit worker <test_name>"`이다. 마지막 `--skip` 값은 작업자 표식이고, 공백이 있어 어떤 시험 이름과도 맞지 않는다. 작업 폴더는 사례 폴더, stdin은 파이프, stdout과 stderr는 사례 폴더의 파일이다. 콘솔 창은 없다. 환경은 시험 프로세스의 것을 물려받고 `USERPROFILE`만 사용자 폴더다(20절).
4. 작업자를 Job 하나에 넣는다. 그 Job은 마지막 핸들이 닫히면 구성원을 모두 끝낸다(`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`). 감독하는 시험 프로세스가 어떤 이유로 끝나도 작업자의 트리가 같이 끝난다. 넣기에 실패하면 아직 장벽 앞에 있는 작업자를 끝내고 panic한다.
5. stdin에 장벽 바이트 `1`을 쓰고 파이프를 닫는다. 작업자는 이 바이트를 읽기 전에는 아무것도 띄울 수 없으므로, 작업자가 띄우는 모든 것은 처음부터 Job의 구성원이다.
6. 작업자가 끝나기를 `limits.case`까지 기다린다. 시간은 장벽을 연 때부터 잰다.
7. 성공한 경우에도 Job을 거둔다. 거두기는 `limits.reap` 안에서 다음을 되풀이한다.
   1. 구성원 목록 전체를 묻는다. 목록이 센 수보다 짧고 버퍼가 센 수보다 작으면 센 수만큼 버퍼를 늘려 다시 묻고, 그 전에는 아무것도 끝내지 않는다. 버퍼가 넉넉한데도 목록이 센 수보다 짧으면 목록이 전부다. 세었지만 목록에 없는 것은 이미 스스로 끝나는 중인 구성원이다(1절). 잡을 id가 없어 기다리지 않는다.
   2. 목록에서 아직 끝남을 보지 못한 구성원마다, 어느 것도 끝내기 전에 먼저 핸들을 잡고 아직 이 Job의 구성원인지 확인한다. 구성원 하나를 끝내면 다른 구성원이 같이 끝날 수 있다. 예를 들어 작업자는 `run_bounded`가 만든 안쪽 Job의 마지막 핸들을 쥐고 있고, 작업자가 끝나 그 핸들이 닫히면 안쪽 Job의 구성원이 끝난다. 그렇게 끝나는 구성원도 먼저 잡혀 있어야 기다릴 수 있다.
   3. 잡은 구성원을 그 핸들로 끝내고(`TerminateProcess`, 이미 끝나는 중이면 접근 거부이고 그대로 기다린다), 잡은 핸들마다 신호될 때까지 기다린다.
   4. 목록의 구성원이 모두 이 거두기가 끝남을 본 프로세스이면(빈 목록 포함) 거두기가 끝난다. 끝남을 본 프로세스의 핸들은 거두기가 끝날 때까지 쥐고 있어서, 그 사이 목록에 같은 id가 보이면 같은 프로세스다.

   빈 목록만으로는 모자라다. 끝난 구성원은 핸들이 닫히기 전에 목록에서 빠진다(1절). Windows는 프로세스가 연 핸들을 모두 닫은 뒤에 프로세스 객체를 신호한다. 그래서 거두기가 끝나면 거두기가 끝낸 프로세스는 핸들을 모두 닫았고, 그것들이 쥐었던 파일과 폴더를 곧바로 열고, 쓰고, 지울 수 있다. 완료 알림과 `TerminateJobObject`는 쓰지 않는다. 거둔 프로세스의 종료 코드는 99다.
8. 순서대로 확인하고 처음 어긋난 것에서 panic한다: Job이 한도 안에 비었다, 작업자가 사례 한도 안에 끝났다, 종료 코드가 0이다, 작업자가 정확히 `test_name`에 들어갔다는 기록이 있다.
9. 모두 맞으면 사용자 폴더와 사례 폴더를 지우고 `Role::Supervisor`를 돌려준다. 시험은 곧 돌아간다. 폴더를 지우지 못하면 panic한다.

panic 문구는 첫 줄에 `supervised test <이름>: <문제>`를 적고, 이어서 무엇을 기다렸는지(작업자의 종료와 사례 한도, 트리가 비는 것과 거두기 한도), 사례와 거두기 각각의 결과와 걸린 시간, 작업자의 종료 코드, 장벽, 들어간 시험, 남겨 둔 사례 폴더와 사용자 폴더의 경로, 작업자 stdout과 stderr의 마지막 64 KiB를 적는다. 문제 문구는 다음 넷 가운데 하나다.

| 문제 | 언제 |
|---|---|
| `the owned tree was not seen empty within the reap limit` | 거두기 한도 안에 구성원 목록이 비지 않았다 |
| `the case limit passed before the worker exited` | 작업자가 사례 한도 안에 끝나지 않았다(작업자는 거둬졌다) |
| `the worker failed` | 작업자의 종료 코드가 0이 아니다 |
| `the worker never entered the test (a run of zero tests does not pass)` | 작업자가 0으로 끝났지만 시험에 들어간 기록이 없다. 다른 시험에 들어갔으면 `the worker entered another test` |

거두기 한도는 구성원 목록을 처음 묻기 전에 확인한다. 그래서 거두기 한도 0은 Job이 비어 있어도 언제나 실패한다.

### 3.3 작업자 쪽

작업자 표식이 `test_name`의 것이면 `supervise`는 장벽 바이트를 정확히 하나 읽는다. 그 바이트가 `1`이 아니거나 stdin이 먼저 끝나면 panic한다. 그다음 Windows가 주는 로컬 앱 자료 폴더가 자기 사용자 폴더의 것인지 보고, 아니면 panic한다(20절). 그다음 들어간 시험의 이름(부른 스레드의 이름)을 사례 폴더에 배타적으로 기록하고 `Role::Worker`를 돌려준다. 그 뒤 작업자의 stdin은 끝(EOF)이다.

- 작업자의 작업 폴더는 사례 폴더다. 사례가 통과하면 감독 쪽이 지운다. 작업자가 거기에 둔 파일도 같이 지워진다.
- 작업자에서 다른 이름으로 `supervise`를 부르면 panic한다. 작업자는 자기 시험만 감독한다.
- 같은 작업자에서 두 번 부르면 panic한다.

## 4. `run_bounded`

작업자 안에서 프로그램 하나를 인자 벡터로 띄워 끝까지 돌리고, 종료 코드와 출력을 돌려준다.

1. 장벽을 지난 작업자가 아니면 아무것도 띄우지 않고 panic한다.
2. `program`이 `.exe`로 끝나는 절대 경로가 아니면 panic한다(PATH 탐색, `.cmd`·`.bat`이 없다).
3. 프로그램을 멈춘 채로(`CREATE_SUSPENDED`) 띄우고, 프로그램만의 Job에 넣은 뒤에 첫 스레드를 깨운다. 첫 스레드는 그 프로그램 하나의 스레드만 담는 프로세스 스냅샷(`PssCaptureSnapshot`)에서 찾은 멈춘 스레드이고, 그 프로그램의 것임을 확인한 뒤에 깨운다. 시스템 전체의 스레드 목록을 읽지 않는다(꾸러미 GATE-SPAWN. 방법과 한계는 `hbs_rpc.md`의 "종료 정책"과 같다). Job에 넣기나 깨우기가 실패하면 그 프로그램만 끝내고 panic한다. 멈춘 스레드가 없는 것도 실패다. 이 Job은 작업자의 Job 안에 있다. 그래서 프로그램이 띄우는 모든 것이 처음부터 두 Job의 구성원이다. 작업 폴더는 `cwd`, 환경은 물려받고, 콘솔 창은 없다.
4. `stdin`을 따로 된 스레드에서 쓰고 파이프를 닫는다. stdout과 stderr는 각자의 스레드에서 끝까지 읽는다.
5. 프로그램이 끝나기를 `limits.case`까지 기다린다.
6. 끝났든 한도가 지났든 프로그램의 Job을 3.2절 7번과 같이 `limits.reap` 안에서 거둔다. 프로그램이 남긴 프로세스는 이때 끝나고, 거두기는 그 프로세스들이 핸들을 모두 닫은 뒤에 끝난다. 남긴 것은 보고하지 않는다.
7. 같은 거두기 기한 안에 출력 파이프가 닫히고 입력 쓰기가 끝나야 한다.
8. 순서대로 확인하고 처음 어긋난 것에서 panic한다: 트리가 한도 안에 비었다, 프로그램이 사례 한도 안에 끝났다, 출력이 닫혔고 읽혔다, 입력 쓰기가 끝났다. 프로그램이 입력을 다 읽지 않고 닫은 것(파이프가 깨짐)은 실패가 아니다.
9. `Bounded`를 돌려준다. `exit_code`는 Windows가 보고하는 32비트 부호 없는 값이다(`process::exit(-2)`는 `4294967294`). 돌려준 실행에서는 언제나 `Some`이다. `stdout`, `stderr`는 프로그램과 그 트리가 쓴 바이트 전부다.

panic 문구는 첫 줄에 `run_bounded(<프로그램>): <문제>`를 적고, 인자, 무엇을 기다렸는지, 사례와 거두기의 결과와 걸린 시간, stdout과 stderr의 마지막 64 KiB를 적는다. 사례 한도의 문제 문구는 `the case limit passed before the program exited`다.

## 5. `scratch_dir`

`<작업공간>\target\testkit\<prefix>-<프로세스 id>-<n>` 폴더를 새로 만들어 절대 경로를 돌려준다. 작업공간은 이 크레이트의 매니페스트 폴더에서 두 단계 위다.

- 폴더는 `create_dir`이 성공해야 내 것이다. 이름이 이미 있으면(다른 시험, 이전 실행) `-1`, `-2`, ...를 붙여 다음 이름을 시도하고, 있던 폴더는 열지도 덮지도 지우지도 않는다.
- 부른 쪽이 시험이 성공하면 지우고, 실패하면 진단을 위해 남긴다.
- `prefix`는 1~32바이트의 ASCII 글자, 숫자, `-`, `_`다. 그 밖이면 panic한다.

## 6. 재생 상대 `hbs-peer.exe`

결정 OD-36의 상대다. 코덱 없이 대본의 원문 줄로 답하고, 받은 것을 그대로 일지에 적는다. 받은 것을 대본과 견주지 않는다. 견주는 것은 시험이 일지로 한다.

### 6.1 놓는 법과 파일

시험이 `hbs-peer.exe`를 사례 폴더나 `scratch_dir`의 설치 배치에, 대신할 프로그램의 파일 이름으로 복사한다. 상대는 자기 실행 파일의 경로(확장자 포함)에 접미사를 붙인 파일을 쓴다.

| 파일 | 경로 | 함수 |
|---|---|---|
| 대본(읽음) | `<복사한 경로>.script`, 예: `<배치>\hbs-sim.exe.script` | `peer::script_path` |
| 일지(새로 만듦) | `<복사한 경로>.journal`, 예: `<배치>\hbs-sim.exe.journal` | `peer::journal_path` |

빌드된 `hbs-peer.exe`는 다른 실행 파일과 같은 `target\debug\`에 있다. 이 크레이트의 통합 시험은 `CARGO_BIN_EXE_hbs-peer`로 찾는다.

### 6.2 대본

- 줄은 LF로 끝난다. 마지막 LF는 빈 줄을 시작하지 않는다. 두 바이트 머리 뒤의 바이트가 그 줄이다. CR과 UTF-8이 아닌 바이트도 그대로다.
- 1줄: 형식 줄. `hbs-transcript 1`이거나, 그 뒤에 공백 하나와 아무 글이 온다(`hbs-transcript 1 bundle A`). 나머지는 읽지 않는다.
- 2줄부터 한 줄에 하나:
  - `> ` + 요청 줄. 요청 하나를 연다. 내용은 읽지 않는다.
  - `< ` + 응답 줄. 바로 위 요청의 응답이다. 요청 하나에 응답 줄이 0개 이상이다.
  - `! exit <code>`: 바로 위 요청에 답한 뒤 그 코드(0~255의 십진수)로 끝난다. 요청 줄이 위에 없으면 시작하자마자 끝난다.
  - `! hold`: 바로 위 요청에 답한 뒤 더는 답하지 않고 계속 읽는다. 요청 줄이 위에 없으면 처음부터 답하지 않는다.
- 지시(`!` 줄)는 대본의 마지막 줄이다.
- 그 밖의 줄(빈 줄, 공백 없는 `>`, 첫 요청 앞의 `< `, 지시 뒤의 줄, 범위 밖의 코드)은 대본 오류다. 오류 문구는 줄 번호(1부터)를 적는다.
- 계약 18의 기준 대화록(`fixtures/s1/transcripts/*.transcript`)은 그대로 대본이 된다. `variants.lines`는 형식 줄이 달라서 대본이 아니다.
- 묶음 B의 대화록(계약 29, `hbs-transcript 1 bundle B`)도 같은 꼴이다: `> ` 줄은 호스트가 쓴 요청이나 알림(`device.credit`)이고 알림 뒤에는 `< ` 줄이 없을 수 있으며, `< ` 줄은 응답이나 알림(`device.event`, `log`)이다. 상대는 내용을 읽지 않으므로 코드는 그대로다(꾸러미 S2-C 부록 C 3.2.4절, `hbs_cli.md` 21.4절).
- 3단계의 지시 일곱과 그 자리(머리, 요청, 끝)는 12.2절이다. S3-F1부터 상대는 12.2절의 넓힌 문법도 읽는다.

### 6.3 동작

1. 일지를 배타적으로 만든다. 이미 있으면 덮지도 잇지도 않고 설정 실패다.
2. 받은 인자를 순서대로 한 줄에 하나씩 `# arg <인자>`로 일지에 적는다. 유니코드가 아니거나 CR·LF가 든 인자는 설정 실패다.
3. 대본을 읽고 해석한다. 없거나 읽을 수 없거나 틀리면 설정 실패다.
4. 받은 k번째 줄(LF까지)을 먼저 일지에 받은 그대로 적고, 대본의 k번째 요청 줄 아래 응답 줄들을 각각 LF를 붙여 stdout에 쓰고 비운다. 그다음 그 뒤의 지시를 따른다.
5. 대본의 요청보다 많이 받으면 그 줄을 일지에 적은 뒤 `EXIT_BEYOND_SCRIPT`로 끝난다.
6. stdin이 끝나면 0으로 끝난다. 끝에 LF 없는 바이트가 있으면 일지에 적고 답하지 않는다.
7. 설정 실패와 서비스 중의 입출력 실패는 stderr에 `replay peer: <이유>` 한 줄을 쓰고 고정 코드로 끝난다. 설정 실패에서는 아무것도 답하지 않았다.

| 종료 코드 | 뜻 |
|---|---|
| 0 | stdin이 끝났다 |
| `! exit`의 코드 | 대본이 끝내라고 했다 |
| 90 `EXIT_SETUP` | 일지나 대본을 준비하지 못했다 |
| 91 `EXIT_BEYOND_SCRIPT` | 대본에 없는 요청을 받았다. 그 요청은 일지에 있다 |
| 92 `EXIT_IO` | 서비스 중에 stdin 읽기, stdout 쓰기, 일지 쓰기가 실패했다 |

일지는 `# arg ` 줄들 다음에 받은 바이트가 그대로 이어지고 구분 줄은 없다. 일지를 읽는 시험은 자기가 기대하는 인자 수만큼 `# arg ` 줄을 읽고 나머지를 요청 줄로 본다.

3단계의 지시가 이 차례에 어떻게 드는지는 12.3절이다.

## 7. 보장

- 감독한 시험의 자식은 시험보다 오래 살지 않는다. 사례가 통과해도 Job을 거두고, 감독하는 프로세스가 죽어도 Job 핸들이 닫히며 끝난다.
- 멈춘 작업자는 시험을 `case + reap` 안에 끝낸다. 실패 문구는 시험 이름과 기다린 것을 적고, 작업자의 출력 꼬리를 담는다.
- 시험이 하나도 돌지 않은 작업자는 통과하지 않는다.
- 이 크레이트는 자기가 만든 Job의 구성원만 끝낸다. 프로세스를 이름으로 찾지 않고, 창을 읽지 않는다. 목록의 프로세스 id가 그새 다른 프로세스의 것이 되었으면 건드리지 않는다.
- `run_bounded`는 프로그램의 트리가 비고 출력이 닫힌 뒤에만 돌아오거나 panic한다. 돌아오거나 panic할 때 프로그램과, 프로그램이 남겨 거두기가 끝낸 프로세스는 핸들을 모두 닫았다. 시험은 곧바로 그것들이 쥐었던 파일을 열고, 쓰고, 지울 수 있다. 부하와 상관없다: 기다리는 것은 시간이 아니라 각 프로세스의 신호다.
- 감독기가 사례 폴더를 지울 때 작업자와, 작업자가 남겨 거두기가 끝낸 프로세스는 핸들을 모두 닫았다(작업 폴더의 핸들 포함).
- `scratch_dir`은 남의 폴더를 다시 쓰지 않는다.
- 재생 상대는 대본의 응답 줄을 바이트 그대로 쓰고, 받은 바이트를 그대로 일지에 적는다. 같은 대본과 같은 입력이면 같은 출력과 같은 일지다.
- 이 크레이트가 만드는 Job은 breakaway를 허용하지 않는다. 그래서 `hbs_rpc`의 `SafeOnEof`로 띄운 자식도 시험보다 오래 살지 않는다(12.6절).

## 8. 호출자가 가정하면 안 되는 것

- 한도가 제품의 타임아웃이다. 한도의 값에 뜻이 있다.
- 이 크레이트가 자기가 띄우지 않은 프로세스를 끝낼 수 있다.
- GUI 프로그램에 쓸 수 있다. 창이 보인다.
- 작업자의 stdout과 stderr가 시험 콘솔에 나온다. 실패 문구의 꼬리로만 나온다.
- 사례 폴더나 작업자의 작업 폴더가 통과 뒤에도 남는다.
- `run_bounded`가 출력을 흘려준다. 끝난 뒤 한 번에 돌려준다.
- `run_bounded`가 프로그램이 남긴 프로세스를 알린다. 끝내기만 한다. 자식이 스스로 끝났는지는 시험이 따로 보인다(예: 기록의 `fault` 줄, 상대의 종료 코드).
- 스스로 끝난 자손의 핸들도 돌아올 때 닫혔다. 거두기는 목록에서 본 구성원만 잡아 기다린다. 거두기가 잡기 전에 스스로 끝나기 시작해 목록에서 빠진 자손(예: 프로그램이 끝난 뒤의 `conhost.exe`)은 기다리지 않는다. 그런 자손이 쥐었던 파일이 필요한 시험은 그 자손의 끝남을 따로 기다린다.
- 자식의 환경이 비어 있다. 작업자의 환경을 물려받는다(시험 프로세스의 것에 `USERPROFILE`만 다르다, 20절). 제품은 환경 변수를 읽지 않는다.
- 재생 상대가 무언가를 확인한다. 받은 줄을 대본과 견주지 않고 JSON을 모른다.
- 거둔 프로세스의 종료 코드 99, 상대의 고정 코드 90~92에 이 문서 밖의 뜻이 있다.
- 3단계 넓힘의 가정 금지는 12.7절이다.

## 9. 이 단계에 없는 것

| 없는 것 | 넓히는 곳 |
|---|---|
| 가짜 GDB 상대, 대역 디버거 DLL | 16절의 손 RSP 바이트 상대와 ABI 대역 DLL |
| 받은 줄을 해석해 답을 고르는 상대 | 없다. 상대는 원문 줄만 되돌린다(설계 11장 규칙 5) |
| 루프백 상대의 결함과 연결 수 | 무응답, 늦은 응답, 보류와 끊음은 12.4·16절을 따른다. 한 상대는 한 연결을 받는다 |

127.0.0.1 루프백으로 듣는 상대(TS-6의 장비 통신 예외)는 1단계에 이 표에 있었고, 3단계로 옮겼다(12.4절. 본문은 S3-F1).

## 10. 피벗 전 감독기와 다른 점

원료는 태그 `pre-pivot`의 옛 대역 크레이트 시험에 있는 세 파일이고, 이 표면에 맞춰 다시 썼다.

- 고정 한도 두 개가 `Limits` 인자가 되었다.
- 옛 작업 번호가 든 표식과 문구를 없앴다. 작업자 표식은 `hbs-testkit worker <시험 이름>`이다.
- Job이 비기를 완료 알림(완료 포트)으로 기다리던 것을 구성원 목록 질의로 바꿨다. 목록에서 본 구성원을 모두 핸들로 잡고 구성원인지 확인한 뒤에 그 핸들로 끝내고 기다린다(3.2절 7번).
- 비동기 대기 도우미와 `futures` 의존을 뺐다. 외부 크레이트가 없다.
- 시험 이름을 스레드 이름에서 읽던 것을 인자로 받고, 감독 쪽에서 스레드 이름과 견준다.
- 작업자의 시험 폴더 대신 `scratch_dir`과 사례 폴더를 쓴다.
- `run_bounded`와 재생 상대는 새로 썼다.

## 11. 시험

`cargo test -p hbs_testkit --all-features`가 돌린다. 프로세스를 띄우는 시험은 모두 `supervise` 아래에서 돈다. 다른 시험이 띄우는 시험(아래 "문 닫힌 시험")은 자기 표식 인자가 없으면 아무것도 하지 않고 통과한다.

| 계획이 요구한 회귀 시험 | 시험 |
|---|---|
| 살아 있는 자손을 둔 멈춘 작업자를 거두고 알린다 | `supervisor::tests::a_stalled_worker_is_reported_with_what_it_waited_for_and_its_tree_reaped` |
| 거두기 한도의 진단 | `supervisor::tests::a_reap_limit_failure_names_the_test_the_limits_and_the_worker_output` |
| 폴더의 배타성 | `scratch::tests::a_taken_name_is_skipped_and_its_folder_left_as_it_was`, `cases::scratch::each_call_creates_a_new_empty_folder_under_target_testkit` |
| 상대가 대본을 되돌리고 받은 것을 일지에 적는다 | `cases::peer::it_replays_a_script_and_journals_what_it_got` |

그 밖에 감독기는 실패한 작업자, 시험 0개, 통과하며 자손을 남긴 작업자, 장벽이 열리지 않은 작업자, 잘못된 이름과 두 번 부르기, 거두기가 끝낸 프로세스가 핸들을 닫은 뒤에 돌아오는 거두기(`supervisor::tests::a_reap_returns_only_after_the_processes_it_ended_closed_their_handles`), 멈춘 채 띄운 프로그램의 시작(`supervisor::tests::a_program_its_job_refuses_never_runs_and_is_the_only_one_ended`, `a_program_that_did_not_wait_to_join_its_job_is_refused_and_ended`, `a_thread_of_another_process_is_never_resumed`. GATE-SPAWN)을, `run_bounded`는 작업자 밖의 호출, 찾아야 하는 경로, 입력·출력·종료 코드, 읽지 않은 입력, 남긴 자손, 사례 한도를, 상대는 원문 바이트, `! exit`, `! hold`, 시작 시의 지시, 대본 밖의 요청, 입력의 끝, 설정 실패, 대본 오류를 시험한다. 문 닫힌 시험: `stalling_worker`, `parked_descendant`, `chatty_worker`, `failing_worker`, `leaving_worker`, `alone_worker`, `shared_worker`(`src/supervisor.rs`. 뒤의 둘은 18절), `parked_program`, `leaving_program`, `parked_descendant`(`tests/cases/run_bounded.rs`), `breakaway_program`(`tests/cases/breakaway.rs`).

3단계 넓힘(12절, 꾸러미 S3-C1 행 c)의 시험:

| 무엇 | 시험 |
|---|---|
| 지시 철자 일곱이 12.2절의 철자이고, 1단계의 두 지시와 함께 어느 철자도 다른 철자로 시작하지 않는다 | `cases::directives::the_stage_3_directive_spellings_are_the_contract_s` |
| 새 지시의 실행·문법 오류·쥔 자원의 수명 | `cases::directives`의 아홉 시험. 늦은 답·cut·aside, stall·linger, 파일·포트, 전체 문법 검사와 자원 실패를 본다 |
| breakaway를 청한 띄우기는 감독 Job 안의 작업자에서도, `run_bounded`의 Job 안의 프로그램에서도 접근 거부다(12.6절) | `cases::breakaway::a_worker_cannot_start_a_process_outside_the_supervisor_s_job`, `cases::breakaway::a_program_run_bounded_starts_cannot_start_a_process_outside_its_job` |

기존 지시(`! exit`, `! hold`)와 계약 18, 29의 대화록을 대본으로 쓴 동작은 위 6절의 시험과, 그 대화록을 `hbs-sim.exe` 자리의 재생 상대에 주는 하류의 프로세스 시험(`hbs_cli`의 `tests/scenarios/peer.rs`, `tests/streams/`)이 바뀌지 않은 채 본다. S3-F1이 단계의 답 시험을 동작의 시험으로 바꿨다(12.8절).

## 12. 3단계의 넓힘 (계약 47 넓힘)

계약 47을 넓힌다. 3단계 안전 관문(설계 12장 "안전 관문"의 G4, G7, I13)의 시험, 기술 파일 드라이버의 TCP 시험(ACC-3.9의 "TCP는 루프백"), 엔진 역할의 재생 상대(G의 S3-G3, N의 S3-N4c)가 쓸 수단이다. 이 절은 꾸러미 S3-C1의 행 c가 쓴 글이다. 본문은 S3-F1이 구현했다. 소유자 판정 25와 ADR 0034에 따라 S3-X의 한 세션이 맡았고, 결함 장치는 엔진의 내부가 아닌 계약 글에 맞춰 썼다. 근거는 1절의 3단계 행이다.

변하지 않는 것: 상대는 받은 것을 해석하지 않고 대본의 원문 줄이나 원문 바이트로 답한다. 시험 대상의 코덱, 인코더, 응답 파서로 답을 짓지 않는다(설계 11장 규칙 5, TS-7, FX-3). 이 크레이트는 `hbs_wire`에 닿지 못한다(`tools/policy/layers.json`의 reach). 새 지시가 견주는 것은 바이트뿐이고, 정하는 차례는 받은 줄과 바이트 수뿐이다.

### 12.1 이 단계의 상태

| 자리 | 지금 | 채우는 꾸러미 |
|---|---|---|
| 재생 상대의 새 지시 일곱(12.2절, 12.3절) | 전체 대본 검사 뒤 머리·요청·끝 지시를 실행한다 | S3-F1 완료 |
| 루프백 상대(12.4절) | `Exchange`, `loopback_peer`, `LoopbackPeer::port/finish` 구현 | S3-F1 완료 |
| 뿌리만 끝내는 도우미(12.5절) | `start_bounded`, `Started::end_root_after/finish` 구현 | S3-F1 완료 |
| 포트를 쥔 가짜 | `! grip file`의 배타 파일과 `! grip port`의 루프백 listener | S3-F1 완료 |
| breakaway를 허용하지 않는 Job(12.6절) | 지금 참이다. 시험이 있다(11절) | |

이 크레이트는 실패를 panic으로 알리므로 단계 골격이 없다. 잘못 놓인 새 지시의 오류도 전체 대본 검사에서 줄 번호로 보인다. 기존 지시(`! exit`, `! hold`)와 계약 18, 29의 기준 대화록을 대본으로 쓴 동작과 일지는 이 넓힘으로 바뀌지 않는다: 그 대본에는 새 지시가 없고, S3-F1 뒤에도 새 지시가 없는 대본의 동작은 6.3절 그대로다.

### 12.2 넓힌 대본 문법

6.2절의 문법에 지시 일곱을 더한다. 줄 규칙(LF로 끝남, 두 바이트 머리 뒤의 원문, CR과 UTF-8 아닌 바이트도 그대로)과 형식 줄은 그대로다. 지시는 자리로 셋이다: 머리 지시는 형식 줄과 첫 요청 줄 사이에, 요청 지시는 자기 요청의 응답 줄 뒤에, 끝 지시는 대본의 마지막 줄에 있다.

| 지시 | 상수 | 자리 | 뜻(12.3절) |
|---|---|---|---|
| `! aside <접두>` | `DIRECTIVE_ASIDE` | 머리 | 그 바이트로 시작하는 받은 줄은 일지에만 적고 요청으로 세지 않는다(OD-89) |
| `! grip file <이름>` | `DIRECTIVE_GRIP_FILE` | 머리 | 자기 실행 파일의 폴더에 있는 그 이름의 파일을 배타로 쥔 채 머문다 |
| `! grip port` | `DIRECTIVE_GRIP_PORT` | 머리 | 127.0.0.1의 빈 포트 하나를 묶어 쥔 채 머물고, 그 번호를 일지에 적는다 |
| `! ready` | `DIRECTIVE_READY` | 머리 | 섬기기 직전(쥘 것을 쥔 뒤, 첫 줄을 읽기 전)에 일지에 `# ready`를 적고 디스크까지 흘린다(꾸러미 LOAD-5) |
| `! late` | `DIRECTIVE_LATE` | 요청 | 그 요청의 답을 다음 요청을 받은 뒤에야 쓴다(늦은 응답) |
| `! stall` | `DIRECTIVE_STALL` | 끝 | 위 요청에 답한 뒤 stdin을 더 읽지 않고 머문다(읽지 않고 붙잡기, I13) |
| `! linger` | `DIRECTIVE_LINGER` | 끝 | 위 요청에 답한 뒤 더 답하지 않고 읽기만 하며, stdin이 끝나도 끝나지 않는다(EOF를 무시하는 고아, G7) |
| `! cut <코드>` | `DIRECTIVE_CUT` | 끝 | 위 요청의 응답 줄을 쓰되 마지막 줄의 LF를 빼고 그 코드로 끝난다(줄 가운데에서 끝남) |

6.2절의 `! exit <code>`와 `! hold`도 끝 지시다.

- 대본의 차례: 형식 줄, 머리 지시 0개 이상, 요청 블록 0개 이상, 끝 지시 많아야 하나. 요청 블록은 `> ` 줄 하나, 그 아래 `< ` 줄 0개 이상, 그리고 블록의 마지막 줄인 `! late` 많아야 하나다.
- 6.2절의 "지시는 대본의 마지막 줄이다"는 끝 지시의 규칙으로 남는다: 끝 지시는 많아야 하나이고, 대본의 마지막 줄이며, 그 위 요청에 답한 뒤에 따른다. 위에 요청 줄이 없으면 머리 지시를 마친 뒤 시작할 때 따른다. 대본의 마지막 줄이 아닌 지시는 머리 지시와 `! late`뿐이고, 둘 다 요청 줄의 차례를 바꾸지 않는다.
- 철자 뒤에는 공백 하나와 인자가 온다. 인자가 없는 지시는 철자가 줄 전부다.
  - `! aside`: 인자는 그 공백 뒤 줄 끝까지의 바이트 전부다(공백, CR, UTF-8 아닌 바이트 포함). 비면 안 된다. `! aside` 줄은 여럿일 수 있다.
  - `! grip file`: 인자는 파일 이름 하나다. 비지 않은 UTF-8이고, `\`, `/`, `:`를 담지 않으며, `.`이나 `..`가 아니다. `! grip` 줄은 `file`과 `port`를 합쳐 많아야 하나다: 가짜 하나는 하나를 쥔다.
  - `! cut`: 인자는 `! exit`와 같은 0~255의 십진수 코드다. 위 요청에 응답 줄이 하나 이상 있고 그 마지막 응답 줄이 비어 있지 않아야 한다: 그 줄이 LF 없이 쓰는 마지막 바이트다.
  - `! grip port`, `! late`, `! stall`, `! linger`, `! ready`: 인자가 없다.
- 넓힌 문법의 대본 오류(S3-F1이 6.2절의 오류처럼 줄 번호(1부터)로 알린다): 첫 요청 줄 뒤의 머리 지시, 둘째 `! grip`, 둘째 `! ready`, 빈 `! aside` 접두, 위 규칙 밖의 `! grip file` 이름, 첫 요청 줄 앞의 `! late`, 한 블록의 둘째 `! late`, `! late` 뒤 같은 블록의 `< ` 줄, 위에 요청 줄이 없거나 위 요청에 응답 줄이 없거나 그 마지막 응답 줄이 빈 `! cut`, 범위 밖의 코드, 인자가 없는 지시 뒤의 글, 끝 지시 뒤의 줄(6.2절 그대로), 모르는 `!` 줄.
- 철자는 서로 앞부분이 되지 않는다(1단계의 `! exit`, `! hold`와 함께). 그래서 인자 앞의 낱말이 지시 하나를 정한다.

철자를 고른 까닭(작성자가 정한다, N 계획 T-14): 1단계 지시처럼 영어 낱말 하나다. `stall`은 읽기를 멈춤, `linger`는 끝나야 할 때 남음, `late`는 늦은 답, `cut`은 줄을 자름, `aside`는 따로 치움, `grip`은 쥠이고 그 뒤의 `file`과 `port`가 쥘 것이다. `! hold`(답하지 않고 읽음)와 갈리도록 쥠에 `hold`를 쓰지 않았다. 포트를 쥔 가짜를 재생 상대의 지시로 둔 것은 그것이 고아 어댑터의 자리에 선 프로세스여야 하고(호스트가 `end_recorded`로 끝낸다), 이 크레이트의 실행 파일이 `hbs-peer.exe` 하나이기 때문이다(부록 1 1.6절의 "머무는 지시").

### 12.3 새 지시의 동작 (6.3절과의 이음)

6.3절의 차례에 이렇게 든다. 적지 않은 것은 6.3절 그대로다.

1. (6.3절의 1, 2) 일지를 만들고 인자 줄을 적는다. 그대로다.
2. (6.3절의 3) 대본을 읽고 해석한다. 12.2절의 대본 오류도 설정 실패다.
3. (새) `! grip`이 있으면 무엇에도 답하기 전에 쥔다. 쥐지 못하면 그 이유를 적은 설정 실패이고 아무것도 답하지 않았다. 쥔 것은 상대가 끝날 때까지 놓지 않는다.
   - `file <이름>`: 자기 실행 파일의 폴더(시험의 설치 배치)에 있는 그 이름의 파일을 읽기와 쓰기로, 공유 없이(share mode 0) 연다. 없으면 만든다. 쓰지도, 자르지도, 지우지도 않는다. 그동안 다른 프로세스가 그 파일을 열면 공유 위반으로 실패한다. 실제 장치(COM 포트)는 열지 않는다: 이 파일이 시험에서 고아 어댑터가 쥔 포트를 대신한다(설계 16장 UC-3.10: "실제 COM 포트를 쥔 상태는 시험이 포트를 열 수 없어 가짜로만 본다").
   - `port`: `127.0.0.1`의 포트 0에 듣는 소켓을 묶는다(운영체제가 빈 포트를 고른다). 그 번호를 인자 줄 바로 다음에 `# port <번호>`(십진수, LF) 한 줄로 일지에 적는다. 연결을 받지 않는다. 그동안 같은 주소와 포트에 다시 묶기(std의 `TcpListener::bind`)는 실패한다. 다른 주소에는 묶지 않는다.
   - (꾸러미 LOAD-5) `! ready`가 있으면 쥘 것을 쥔 뒤(없으면 대본을 읽은 뒤), 첫 줄을 읽기 전에 `# ready`(LF) 한 줄을 일지에 적고 디스크까지 흘린다(`sync_all`: 일지의 변화 알림이 뜬다). 제품이 상대를 띄우는 시험이 이 줄을 `wait_for_journal_line`으로 기다린 뒤에 제품의 실시간 한도가 걸린 일을 시작하면, 부하가 늦춘 프로세스의 시작은 그 한도 밖에 있다. 적지 못하면 `EXIT_IO`다.
4. (6.3절의 4를 넓힘) 받은 줄(LF까지)은 무엇이든 먼저 일지에 받은 그대로 적는다. 그다음 처음 맞는 것 하나를 한다.
   1. 그 줄이 `! aside`의 접두 가운데 하나로 시작하면(줄의 첫 바이트부터 바이트로 견준다) 그것뿐이다: 요청으로 세지 않고, 답하지 않고, 늦은 답을 부르지 않고, 끝 지시를 부르지 않는다.
   2. 답하지 않는 동안(`! hold`나 `! linger`를 따른 뒤)이면 그것뿐이다(6.2절 `! hold` 그대로).
   3. 늦은 답이 걸려 있으면(앞 요청 j가 `! late`) j의 응답 줄을 지금 쓰고 비운다(j 아래의 끝 지시가 `! cut`이면 그 규칙대로 마지막 줄의 LF 없이). j 아래에 끝 지시가 있으면 이제 그 지시를 따르고, 이 줄은 요청으로 답하지 않는다(대본에 그 요청 줄이 없다). 끝 지시가 없으면 아래 넷째로 간다.
   4. 이 줄은 k번째 요청이다. 대본에 k번째 요청 줄이 없으면 `EXIT_BEYOND_SCRIPT`로 끝난다(6.3절의 5). k가 `! late`면 그 답을 쥐고 다음 줄을 기다린다. 아니면 응답 줄을 쓰고 비운 뒤 그 아래의 끝 지시를 따른다(6.3절의 4).
5. (6.3절의 6을 넓힘) stdin이 끝나면 0으로 끝난다. 끝에 LF 없는 바이트는 일지에 적고 요청으로 세지 않는다(그대로). 걸려 있는 늦은 답은 쓰지 않는다: 다음 요청이 오지 않았다. 그래서 늦은 요청 아래의 끝 지시도 따르지 않는다. 다만 `! linger`를 따르는 중이면 끝나지 않는다.
6. 끝 지시(새 셋):
   - `! stall`: 위 요청의 응답 줄을 쓰고 비운 뒤 stdin을 더 읽지 않는다. stdout과 stderr를 닫지 않고, 더 쓰지 않으며, 스스로 끝나지 않는다. 일지는 그 요청 줄에서 멈춘다: 상대가 이미 자기 읽기 버퍼에 들인 바이트도 적지 않는다. 호스트가 더 쓰면 파이프가 차서 호스트의 쓰기가 막힌다(관문 I13: 호스트의 쓰는 스레드가 막혀 칸이 찬다). 막히기까지의 바이트 수는 파이프와 상대의 읽기 버퍼에 달렸고 이 계약은 정하지 않는다. 위에 요청 줄이 없으면 처음부터 읽지 않는다.
   - `! linger`: 위 요청의 응답 줄을 쓴 뒤 더 답하지 않고 받은 줄을 일지에 적는다(`! hold`와 같다). stdin이 끝나도 끝나지 않고 stdout을 닫지 않으며 쥔 것을 놓지 않는다. 그 뒤에는 아무것도 하지 않는다.
   - `! cut <코드>`: 위 요청의 응답 줄을 쓰되 마지막 응답 줄은 LF 없이 쓰고 비운 뒤 그 코드로 끝난다. 그래서 상대의 stdout은 줄 가운데에서 끝난다. 위 요청이 `! late`면 그 답을 쓰는 때(다음 줄을 받은 뒤)에 이렇게 한다.
   - `! stall`과 `! linger`로 머무는 상대는 다른 것이 끝낸다: 호스트의 `terminate`, `hbs_rpc::end_recorded`(`hbs_rpc.md`의 계약 31 절), 12.5절 도우미의 거두기, Job의 거두기(3.2절 7번. 종료 코드 99). `run_bounded`로 돌리면 사례 한도에서 panic한다(4절의 8).
7. (6.3절의 7) 실패의 알림과 고정 코드는 그대로다. `! cut`의 코드는 `! exit`처럼 대본이 정한다. 새 고정 코드는 없다. `! grip`을 쥐지 못한 설정 실패의 문구는 `replay peer: gripping <경로나 127.0.0.1> failed: <이유>`다.

**일지.** 6.3절의 꼴에서 `! grip port`의 `# port <번호>` 줄 하나가 인자 줄과 받은 바이트 사이에 든다. `! ready`의 `# ready` 줄은 그 뒤, 받은 바이트 앞에 든다. `! aside`로 센 줄도 받은 바이트이므로 일지에 그대로 있다. 심장박동 줄을 세는 것은 시험이 일지로 한다(G 계획 7.2절 S3-G3의 (14)).

**결정성.** 같은 대본과 같은 입력 줄이면 같은 출력과 같은 일지다(7절). 늦은 답은 시간이 아니라 사건(다음 요청 줄)으로 정했다(TS-14). 실행마다 다른 것은 `! grip port`의 번호뿐이고 일지의 그 줄에 있다.

**기준 대화록과의 이음.** 기준 대화록(계약 18, 29, 33c)에는 새 지시가 없고 이 넓힘으로 바뀌지 않는다. 대화록을 대본으로 쓰면서 심장박동 줄을 견디려면 형식 줄 바로 다음에 `! aside` 줄을 둔 대본을 쓴다. 그 접두 바이트를 어느 꾸러미가 어느 파일에 손으로 쓰는지는 이 계약이 정하지 않는다(G 꾸러미는 제어 바이트가 든 대본을 쓰지 않는다, G 계획 G-21).

**견본.** 늦은 응답: 아래 대본에 `x`, `y`를 차례로 주면, `x`를 받고는 아무것도 쓰지 않고, `y`를 받은 뒤에 `a1`, `a2`를 그 차례로 쓴다.

```
hbs-transcript 1 late reply
> r1
< a1
! late
> r2
< a2
```

포트를 쥔 고아 어댑터(관문 G7): 파일 `port.lock`을 쥐고, 첫 요청에 답한 뒤 EOF를 무시한다. 호스트의 다음 시작이 `end_recorded`로 끝내면 그 파일이 다시 열린다(뒤에 바뀜, main `5e0d66c`: 그 "시작"은 장비를 잠그기 전의 길이 지나는 `hbs_cli`의 `before_lock`이다. [ADR 0047](../adr/0047-containment-and-orphan-check-at-bench-binding.md)).

```
hbs-transcript 1 orphan adapter
! grip file port.lock
> r1
< a1
! linger
```

### 12.4 루프백 상대

127.0.0.1의 빈 포트에서 듣고, 그 포트를 일지 첫 줄에 쓰고, 손으로 쓴 원문 바이트 대본으로 답하고, 받은 바이트를 그대로 일지에 적는 상대다. 시험 프로세스 안의 함수와 그 핸들이다(부록 3 1.4절). 코덱이 없다.

```rust
pub struct Exchange { pub receive: usize, pub reply: Vec<u8> }
pub fn loopback_peer(exchanges: Vec<Exchange>, journal: &Path, limit: Duration) -> LoopbackPeer;
impl LoopbackPeer {
    pub fn port(&self) -> u16;
    pub fn finish(self);
}
```

이름과 꼴은 S3-F1이 이대로 쓴다. 바꿔야 하면 보고하고 주도 세션이 이 글을 고친다. 함수 이름을 `listen_loopback`으로 하지 않은 것은 N 계획 OD-5가 `hbs_transport`에 두지 않기로 한 제품 듣기의 이름과 가르려는 것이다: 이것은 시험 상대이고 제품에는 듣기가 없다.

1. 감독한 작업자 안에서만 부른다. 장벽을 지난 작업자가 아니면 아무것도 묶지 않고 panic한다(4절의 1과 같다. 기다림이 감독기의 한도 안에 든다).
2. `127.0.0.1`의 포트 0에 듣는 소켓을 묶고(운영체제가 빈 포트를 고른다) 일지를 새로 만든 뒤(`create_new`. 있으면 panic) 돌아온다. 일지 첫 줄은 `# port <번호>`(십진수, LF)다. `port()`도 같은 번호를 준다. 다른 주소에는 묶지 않는다.
3. 연결을 하나만 받는다. 받은 뒤 듣는 소켓을 닫는다. 그래서 둘째 연결은 거절된다. 예외는 연결 전에 `close_later_connections()`나 `hold_later_connections()`를 부른 상대다(아래 「뒤의 연결 닫기」, 「뒤의 연결 붙잡기」).
4. 바이트 수 대본은 교환의 차례다. 교환마다, 받은 바이트의 합이 그 교환까지의 `receive` 합에 이르면 그 교환의 `reply` 바이트를 그대로 쓴다. 받은 바이트를 견주지도 해석하지도 않는다: 요청의 경계는 바이트 수로만 정한다. 그래서 TCP가 바이트를 어떻게 나눠 오든 같은 차례다. `receive`가 0인 교환은 앞 교환 바로 뒤에(첫 교환이면 연결을 받자마자) 쓴다(연결하면 먼저 말하는 장치).
5. 받은 바이트는 받은 그대로 일지에 이어 적는다. 구분 줄은 없다. 대본의 끝 뒤에 받은 바이트도 적는다.
6. 연결한 쪽(시험 대상)이 연결을 닫거나(읽기 0) 연결이 재설정되거나 중단되면, 또는 쓰기가 그렇게 끝난 연결로 실패하면, 연결이 끝났다. 일지를 닫고 끝난다. 그때 남은 교환은 쓰지 않는다. 대본을 다 쓴 뒤에도 연결한 쪽이 닫을 때까지 읽는다. 끊음 대본의 마지막 교환, 보류 기한 초과, 15.1절 줄 대본의 불일치에서는 상대가 먼저 닫는다.
7. `finish()`는 연결이 끝나고 일지가 닫히기를 `loopback_peer`를 부른 때부터 `limit` 안에 기다린다. 넘으면 panic한다. 연결의 끝이 아닌 입출력 오류도 panic이다. panic 문구는 첫 줄에 `loopback peer on 127.0.0.1:<번호>: <문제>`를 적고, 무엇을 기다렸는지(연결 받기, 교환 몇째의 바이트, 연결의 끝)와 받은 바이트 수, 쓴 교환 수를 적는다.
8. 핸들을 `finish` 없이 놓으면 기다리지 않는다. 듣는 스레드는 작업자가 끝날 때 같이 끝난다.

4단계 제어 경합 시험에서는 연결 전에 `hold_reply(at)`로 누적 수신 바이트 경계 하나를 지정한다. `wait_received(at)`가 돌아오면 그 요청의 바이트는 일지에 있고, 상대는 `release_reply()`까지 답을 보류한다. 선언에 없는 경계·순번, 연결 전 해제, 장벽에 도달하지 못한 해제는 시험 실패다. 해제는 실제로 장벽에 도착할 때까지 원래 상대 기한 안에서 기다린다. 누적 바이트가 같은 비동기 입력은 0부터 세는 교환 순번 `hold_exchange(index)`로 따로 보류한다.

**뒤의 연결 닫기(꾸러미 LOAD-2).** `pub fn close_later_connections(&self)`, `pub fn later_connections(&self) -> usize`.

- 연결 전에 `close_later_connections()`를 부르면 상대는 첫 연결을 받은 뒤에도 듣는 소켓을 쥔다. 뒤의 연결은 받자마자 세고 읽지 않고 닫는다. 다시 연결하는 쪽은 연결 직후 흐름의 끝을 본다. 연결 뒤에 부르면 panic이다.
- `later_connections()`는 그렇게 받아 닫은 연결의 수다. 세기는 닫기 전이라, 흐름의 끝을 본 쪽은 그 연결이 센 수에 든 것을 본다.
- 듣는 소켓은 첫 연결이 끝나도 두고, `finish`가 돌아올 때나 핸들을 놓을 때 닫는다(기다리지 않는다). 다시 연결은 첫 연결이 끝난 뒤에 오기 때문이다(예: 끝낸 어댑터 뒤의 재시작).
- 일지에는 첫 연결의 바이트만 있다. 4~7의 규칙은 첫 연결에 그대로다.
- 까닭: 닫힌 루프백 포트로의 연결은 Windows에서 SYN 재시도 뒤 약 2 s에 거절된다. 엔진의 안전 전용 재시작은 사다리의 기한(5 s, `CALL_DEADLINE_MS`) 안에 끝나야 하는데, 그 2 s가 부하에서 기한을 넘기게 했다(`hbs_cli.md`의 「꾸러미 LOAD-2」).

**뒤의 연결 붙잡기(꾸러미 ENG-LATE).** `pub fn hold_later_connections(&self)`, `pub fn wait_later_connections(&self, count: usize)`.

- 연결 전에 `hold_later_connections()`를 부르면 상대는 첫 연결을 받은 뒤에도 듣는 소켓을 쥐고, 뒤의 연결을 받아 세고 쥔다: 읽지 않고, 답하지 않고, 닫지 않는다. 다시 연결하는 쪽은 답도 흐름의 끝도 없는 장치를 만난다(느린 장치처럼). 그쪽의 기한이 그 교환을 끝낸다. 쥔 연결은 `finish`가 돌아올 때나 핸들을 놓을 때 닫힌다(기다리지 않는다. 읽지 않은 바이트가 남은 연결은 재설정으로 끝날 수 있다).
- 연결 뒤에 부르면 panic이다. `close_later_connections()`와 함께 부르면(어느 차례든) panic이다. 같은 것을 두 번 부르는 것은 된다.
- `later_connections()`는 받은 뒤의 연결의 수다(닫았든 쥐었든). `wait_later_connections(count)`는 그 수가 `count`에 이를 때까지 상대의 한도 안에서 기다린다(사건). 넘으면 panic이다.
- 일지에는 첫 연결의 바이트만 있다. 쥔 연결의 바이트는 읽지 않으므로 어디에도 적히지 않는다.
- 까닭: 사다리가 기한으로 포기한 뒤에 오는 재시작의 결과를 결정적으로 만든다. 재시작한 드라이버의 열기는 그 기한(호출 기한 5 s)을 드라이버가 열기를 받은 때부터 재므로, 같은 5 s인 사다리의 재시작 기한보다 늦게 끝난다(`hbs_cli.md`의 「꾸러미 ENG-LATE」).

쓰는 쪽: `hbs_driver_std`의 프로세스 시험(TCP로 여는 `hbs-driver-std.exe`), 바깥 팩 2부 드라이버의 TCP 시험, TCP를 쓰는 관문 시험과 S3-ON의 루프백 벤치. 그 시험은 지시서가 127.0.0.1 루프백 TCP를 허용한 꾸러미의 것이다(AGENTS 3절, TS-6, N 계획 L-4). 이 크레이트에서는 S3-F1의 자기 시험만 쓴다.

### 12.5 뿌리만 끝내는 도우미

관문 G4의 "엔진 프로세스를 죽이면"을 시험이 만드는 수단이다(N 계획 5.3절의 ACC-3.4 행). 띄운 프로그램의 뿌리 프로세스 하나만 끝내고, 그 자손(예: `SafeOnEof`로 띄운 어댑터와 시뮬레이터)은 건드리지 않는다. 자손은 stdin의 EOF를 보고 스스로 끝나거나, 끝나지 않으면 Job이 거둔다.

```rust
pub fn start_bounded(program: &Path, args: &[OsString], cwd: &Path, stdin: &[u8], limits: Limits) -> Started;
impl Started {
    pub fn end_root_after(&mut self, marker: &[u8]);
    pub fn finish(self) -> Bounded;
}
```

이름과 꼴은 12.4절과 같은 규칙이다.

1. 띄우기는 `run_bounded`(4절)의 1~3과 같다: 장벽을 지난 작업자 안에서만, `.exe`로 끝나는 절대 경로만, 멈춘 채 짓고 프로그램만의 Job(작업자의 Job 안)에 넣은 뒤 깨운다.
2. `stdin`을 따로 된 스레드에서 쓰되 파이프를 닫지 않는다. 그래서 프로그램은 뿌리가 끝나거나 `finish`가 닫을 때까지 stdin의 끝을 보지 않는다(엔진이 제어 쪽 EOF로 먼저 끝나지 않는다). stdout과 stderr는 각자의 스레드에서 끝까지 읽는다.
3. `end_root_after(marker)`: 뿌리의 stdout에 처음부터 쌓인 바이트에 `marker`가 나오기를 기다린다(사건). 나오면 뿌리 프로세스 하나를 그 핸들로 끝내고(종료 코드 99) 그 핸들이 신호될 때까지 기다린다. Job의 다른 구성원은 끝내지 않는다. 뿌리가 그 전에 스스로 끝났으면 끝내지 않고 그 종료 코드가 남는다. 한 핸들에 한 번만 부른다(둘째는 panic). 빈 `marker`는 panic이다.
4. `finish()`: stdin이 열려 있으면 닫는다. 뿌리와 Job의 구성원이 모두 스스로 끝나기를 기다린다: 3.2절 7번처럼 구성원 목록을 묻고 핸들로 잡아 신호를 기다리되, 끝내지 않는다. 그다음 3.2절 7번처럼 거둔다(남은 것이 없으면 아무것도 끝내지 않는다). 그 뒤 출력 파이프가 닫히고 입력 쓰기가 끝나야 한다(4절의 7).
5. 기한: 사례 한도(`limits.case`)는 띄운 때부터 잰다. 표지 기다림과 스스로 끝나기 기다림이 다 그 안이다. 거두기와 출력의 닫힘은 거두기 한도(`limits.reap`) 안이다. 기다림은 시간이 아니라 사건(바이트, 프로세스의 신호)으로 끝난다(TS-14).
6. 부름마다 순서대로 확인하고 처음 어긋난 것에서 panic한다. `end_root_after`: 표지가 사례 한도 안에 나왔다(뿌리의 stdout이 표지 없이 닫혔으면 그 문제). `finish`: 트리가 거두기 한도 안에 비었다, 트리가 사례 한도 안에 스스로 끝났다, 출력이 닫혔고 읽혔다, 입력 쓰기가 끝났다. 어느 panic이든 3.2절 7번처럼 트리를 거둔 뒤다. 프로그램이 입력을 다 읽지 않은 것은 실패가 아니다.
7. `Bounded`를 돌려준다: 뿌리의 종료 코드(이 도우미가 끝냈으면 99), 뿌리의 stdout과 stderr에 뿌리와 그 트리가 쓴 바이트 전부. 돌아올 때 트리는 비었고, 거두기가 끝냈거나 끝남을 본 프로세스는 핸들을 모두 닫았다(7절의 `run_bounded`와 같다).
8. 핸들을 `finish` 없이 놓으면(시험이 panic했을 때) 프로그램의 Job 핸들이 닫혀 트리가 끝난다(kill-on-close). 확인은 없다.
9. panic 문구는 첫 줄에 `start_bounded(<프로그램>): <문제>`를 적고 4절의 panic 문구와 같은 것을 담는다. 문제 문구는 `the case limit passed before the marker appeared on the root's stdout`, `the root's stdout closed before the marker appeared`, `the case limit passed before the program's tree ended by itself`와 4절의 것이다.

관문 G7처럼 EOF를 무시하는 자손(`! linger`)을 둔 시험은 `finish` 전에 그것을 끝내는 것(호스트의 다음 시작이 부르는 `end_recorded`. 뒤에 바뀜, main `5e0d66c`: 그 "시작"은 장비를 잠그기 전의 `before_lock`이다, ADR 0047)을 부른다. 끝내지 않으면 `finish`는 사례 한도에서 그 자손을 거두고 panic한다.

### 12.6 보장의 더함: breakaway를 허용하지 않는 Job

- 이 크레이트가 만드는 Job은 모두(감독 Job, `run_bounded`의 Job, 12.5절의 Job) 마지막 핸들이 닫히면 구성원을 끝내는 한도 하나만 켠다(`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`). breakaway를 허용하는 한도(`JOB_OBJECT_LIMIT_BREAKAWAY_OK`, `JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`)는 켜지 않는다(`src/job.rs`, Step 0 1.1절의 F-2).
- 그래서 작업자와 그 자손이 띄우는 모든 프로세스는 처음부터 감독 Job의 구성원이고 벗어나지 못한다. 벗어나 짓기를 청한 띄우기(`CREATE_BREAKAWAY_FROM_JOB`)는 Windows가 접근 거부(`ERROR_ACCESS_DENIED`)로 거절한다. 감독 Job 안의 작업자에서도, `run_bounded`의 Job 안의 프로그램에서도 그렇다(11절의 두 시험).
- 그래서 `hbs_rpc`의 `SafeOnEof`로 띄운 자식과 그 자손도 시험보다 오래 살지 않는다(7절의 첫 보장). 그 자식은 연결을 놓아도 끝나지 않지만 감독기의 거두기가 끝낸다. 감독기 아래에서 `hbs_rpc::containment()`는 "Job 안, kill-on-close, breakaway 안 됨"이다(`hbs_rpc.md`의 계약 31 절).
- 감싼 Job이 breakaway를 허용하는 길은 감독기 아래의 시험이 닿지 않는다. 이 크레이트는 그 길을 여는 선택이나 스위치를 두지 않는다.

### 12.7 호출자가 가정하면 안 되는 것 (넓힘)

- 전체 대본 검사가 끝나기 전에 자원을 쥐거나 stdin을 읽는다.
- 상대가 지시의 뜻(심장박동, 포트, 고아)을 안다. 바이트를 견주고 정해진 차례를 따를 뿐이다. `! aside`는 줄의 머리만 보고 줄 가운데를 보지 않는다.
- `! stall`이나 `! linger`의 상대가 스스로 끝난다. `! stall`이 정해진 바이트 수에서 호스트의 쓰기를 막는다.
- 늦은 답이 시간에 맞춰 쓰인다. 다음 요청이 오지 않으면 쓰이지 않는다.
- `! cut`이 쓴 바이트가 어떤 꼴(JSON 같은 것)의 앞부분이다. 대본의 원문일 뿐이다.
- `! grip file`이 실제 장치나 COM 포트를 연다. 시험 폴더의 파일 하나다. `! grip port`가 `SO_REUSEADDR`를 켠 소켓의 묶기도 막는다. 그 번호가 실행마다 같다.
- 루프백 상대가 둘째 연결을 받는다(`close_later_connections`나 `hold_later_connections` 없이). 받아 닫은 뒤의 연결이나 쥔 연결에서 읽거나 그 바이트를 일지에 적는다. 쥔 연결에 답한다. 127.0.0.1 밖에서 듣는다. 바이트 수 대본에서 요청 내용을 견준다. 15.1절의 줄 대본은 LF로 끝난 명령과 aside를 내용으로 구분한다.
- 뿌리만 끝내는 도우미가 자손을 끝낸다. 표지가 나오기 전에 뿌리를 끝낸다. 자손의 출력이나 파일에서 표지를 찾는다.
- 감싼 Job이 breakaway를 허용하는 길을 시험이 본다.

### 12.8 S3-F1이 닫는 것

부록 1 4절 S3-F1의 1~4와 9가 이 절에 닿는다(5~8은 `hbs_sim.md`). 시험은 감독기 아래에서 사건으로 촉발한다(TS-11, TS-14). S3-F1의 지시서는 127.0.0.1 루프백 TCP를 허용한다(N 계획 L-4).

1. 새 지시마다 그 동작을 사건으로 확인하는 시험이 있다: `! stall`은 일지가 그 요청에서 멈추고 호스트 쪽 쓰기가 끝나지 않음, `! linger`는 EOF 뒤에도 살아 있음(거두기의 99), `! late`는 다음 줄 뒤의 답 차례와 EOF에서 쓰지 않음, `! cut`은 LF 없는 끝과 그 코드, `! aside`는 그 줄이 일지에 있고 요청 수에 들지 않음, `! grip`은 아래 3, `! ready`는 입력 전에 일지의 변화로 기다린 그 줄이 인자 줄 뒤에 있고 그때 쥘 것을 쥐었음(꾸러미 LOAD-5, `ready_is_journaled_after_the_grip_and_before_the_first_input_line`). 12.2절의 넓힌 대본 오류마다 줄 번호.
2. 루프백 상대는 127.0.0.1에서만 듣고, 그 포트를 일지 첫 줄에 쓰고, 대본의 바이트를 그대로 쓰고, 받은 바이트를 그대로 일지에 적는다. 나눠 온 바이트도 같은 차례다. 둘째 연결은 거절된다.
3. 포트를 쥔 가짜가 쥔 파일이나 포트는 그것이 끝날 때까지 다른 프로세스가 열거나 묶을 수 없고, 끝난 뒤에는 열리거나 묶인다.
4. 뿌리만 끝내는 도우미는 뿌리만 끝내고, 그 자손은 살아 있다가 스스로 끝나거나 Job이 거둔다. 표지가 없으면 정해진 문구로 panic한다.
5. 11절의 단계의 답 시험(`cases::directives`)을 동작의 시험으로 바꾸고 12.1절의 표를 고친다. 지시 철자 시험과 breakaway 시험은 남는다.
6. 상대의 답은 시험 대상의 코덱이나 파서로 짓지 않는다(검토).

### 12.9 S3-F1의 구현 읽기와 시험

- 파일을 쥐기 전에 자기 실행 파일 폴더를 Windows 확장 절대 경로로 정규화한다. 선언한 이름을 그 폴더의 파일 이름으로 열며 DOS 장치 이름이나 끝의 점·공백을 Win32가 다른 이름으로 해석하지 않게 한다. 이름의 문법은 12.2절 그대로다.
- `Started`의 stdout 표지는 시작한 뿌리의 stdout 파이프에서 찾는다. 파이프를 자손이 상속한 경우 OS는 쓰는 프로세스의 신원을 붙이지 않는다. 시험의 뿌리는 자손의 준비를 읽어 자기 표지를 직접 쓴다. 뿌리 종료 확인은 프로세스 핸들의 신호로 한다.
- 루프백 상대의 worker는 한 연결의 바이트 수를 누적한다. 시작부터 잰 기한은 `finish`에서만 기다림의 한도로 쓰며, 메시지 차례나 분할을 벽시계로 고르지 않는다.

| 동작 | 시험 |
|---|---|
| 늦은 답과 EOF의 버림, 연속 늦은 답, cut과 late의 조합 | `cases::directives::late_replies_wait_for_the_next_request_and_eof_discards_them_and_the_end`, `cut_omits_only_the_last_lf_even_when_the_request_is_late` |
| 접두 바이트, 전체 문법·줄 번호, 자원 실패 | `aside_matches_only_initial_raw_bytes_and_never_releases_a_pending_reply`, `each_extended_grammar_error_names_its_line_before_reading_or_gripping`, `grip_setup_failure_answers_nothing_and_names_the_resource` |
| 막힌 쓰기, EOF 뒤 파일을 쥠, 포트의 해제 | `stall_stops_the_journal_and_the_writer_until_the_process_is_ended`, `linger_keeps_the_orphan_file_after_eof_until_reaped_with_99`, `gripped_port_is_named_after_arguments_and_is_released_only_after_exit` |
| 루프백 합계·0 교환·원문·나눔·둘째 연결·조기 종료·새 일지·기한·작업자 경계 | `cases::loopback`의 네 시험 |
| 뒤의 연결을 받자마자 닫고 셈, 부르지 않으면 거절, 연결 뒤에 부르면 실패, 일지는 첫 연결의 것(꾸러미 LOAD-2) | `cases::loopback::later_connections_end_at_once_and_are_counted_only_when_asked` |
| 뒤의 연결을 받아 세고 읽지도 답하지도 닫지도 않고 쥠, 그 사건을 기다림, 상대가 멈추면 끝남, 닫기와 함께 부르거나 연결 뒤에 부르면 실패, 일지는 첫 연결의 것(꾸러미 ENG-LATE) | `cases::loopback::later_connections_are_held_open_and_unread_until_the_peer_stops` |
| 뿌리만 99, 자손의 자체 종료, stdin 유지, 표지 오류와 기한 뒤 거두기 | `cases::started`의 다섯 동작 시험과 두 프로그램 도우미 |
| 먼저 스스로 끝난 뿌리의 코드 보존 | `started::tests::an_already_exited_root_keeps_its_own_code_after_the_marker` |

감독 Job의 breakaway 허용 길은 12.6절대로 닿지 않는다. junction 도우미는 계약 표면이 없어 만들지 않았다(판정 25, S3-END의 이름 붙은 틈).

## 13. 프로세스 시험의 사건 장벽 (S3-N4l 작은 계약 변경)

TestSignal은 프로세스 사이의 수동 해제 사건이다. new는 PID·순번으로 새 이름을 만들며 이미 있는 사건이면 실패한다. name으로 받은 이름을 argv로 전달하고, 자식은 open으로 같은 사건을 연다. set이 사건을 알리며 wait(Duration)은 신호 여부를 유한한 시간 안에 돌려준다(0도 허용). 무한 대기·sleep·환경 변수·실장비 포트가 없다. 허용 접두 밖 이름과 너무 긴 대기는 오류다.

이 도우미는 자식을 띄우거나 끝내지 않는다. 호출자는 supervise의 감독 아래에 있어야 한다. N4l의 argv/cwd/명시 환경과 drop→EOF 시험은 준비, EOF, 해제, 자체 작업 완료의 네 사건으로 차례를 정한다. EOF 뒤 해제 전에도 자식이 살아서 자기 작업을 끝낼 수 있어야 한다. TestSignal의 소유 핸들은 Drop에서 한 번 닫힌다.

## 14. 읽기를 멈춘 제어 상대 (N4e 작은 계약 보완)

뒤에 바뀜(꾸러미 LOAD, 판정 J103의 N3): 처음의 `run_unread_stdout(program, argv, cwd, stdin, Limits)`는 입력 전부를 한 번에 쓰고 stderr를 끝에만 돌려, 시험이 입력의 속도를 프로그램의 사건에 맞출 길이 없었다. 그 함수를 지우고 아래 도우미로 바꿨다.

```rust
pub fn start_unread_stdout(program: &Path, args: &[OsString], cwd: &Path, limits: Limits) -> Unread;
impl Unread {
    pub fn write(&mut self, bytes: &[u8]);
    pub fn stderr_line(&mut self) -> Option<Vec<u8>>;
    pub fn finish(self) -> Bounded;
}
```

1. 띄우기와 소유는 `run_bounded`(4절)와 같다: 장벽을 지난 작업자 안에서만, `.exe`로 끝나는 절대 경로만, 멈춘 채 짓고 프로그램만의 Job에 넣은 뒤 깨운다. 감독 바깥의 부름, 프로그램의 꼴, 띄우기 실패의 panic도 같다(문구의 함수 이름은 `start_unread_stdout`).
2. stdout은 프로그램의 트리가 끝날 때까지 읽지 않는다. 파이프가 차면 프로그램의 stdout 쓰기가 기다린다(읽기를 멈춘 제어 쪽). stdin은 `finish`까지 열려 있고 EOF를 짓지 않는다.
3. `write(bytes)`: 입력 조각을 줄에 세운다. 따로 된 스레드가 차례대로 쓴다. 조각 1 MiB, 대기 16개이며 넘으면 실패다(`Started::write`, 15절과 같다). 시험의 쓰기가 막히지 않는다.
4. `stderr_line()`: 프로그램의 다음 stderr 줄(LF로 끝난 원시 바이트, LF 포함)을 기다린다(사건). stderr가 끝나면(그것을 쥔 프로세스가 모두 닫으면) `None`이다. 마지막 LF 뒤의 바이트는 줄로 돌려주지 않고 `finish`의 stderr에만 있다. 1 MiB를 넘는 줄, 읽지 못한 stderr, 사례 한도가 먼저 온 것은 트리를 거둔 뒤의 panic이다(`the case limit passed before the next stderr line`).
5. `finish()`: 입력을 연 채 프로그램(뿌리)이 사례 한도 안에 끝나기를 기다린다. 그다음 남은 트리를 거두기 한도 안에 거둔다(남겨 둔 프로세스는 실패가 아니다). 입력을 닫고 stdout을 읽기 시작하는 것은 트리를 거둔 뒤다: 사례 한도에 닿은 프로그램은 막혀 있던 곳(찬 stdout에 쓰기, stdin 읽기)에서 그대로 끝나고 더 말하지 않는다(꾸러미 GATE-TEST. 앞에는 stdout을 읽기 시작한 다음에 거두어, 그 틈에 막힌 쓰기가 풀린 프로그램이 더 말할 수 있었다). 트리를 거둔 뒤에 panic하는 3과 4의 실패도 같은 차례다. 그다음 출력이 닫히고 입력 쓰기가 끝나야 한다(4절의 7, 프로그램이 입력을 닫은 것은 실패가 아니다). 돌려주는 `Bounded`는 뿌리의 종료 코드, stdout의 바이트 전부, stderr의 바이트 전부(이미 돌려준 줄 포함)다. 어긋나면 `the case limit passed before the program exited`나 4절의 문구로 panic한다.
6. 핸들을 `finish` 없이 놓으면 Job이 트리를 끝낸다(kill-on-close).

쓰는 곳: `hbs_cli`의 `tests/control`(`an_unread_control_pipe_cannot_block_the_run_safety_worker`). 시험(`tests/cases/unread.rs`):
- `stderr_lines_pace_the_input_and_finish_returns_every_byte_and_the_code`: 입력 조각과 stderr 줄의 차례, stderr의 끝의 `None`, 마지막 LF 뒤의 바이트, `finish`의 stderr 전부, 끝난 뒤에 읽은 stdout, 종료 코드.
- `a_program_whose_stdout_is_full_does_not_end_its_write_while_it_runs`: 파이프보다 큰 stdout 쓰기 한 번 뒤에 스스로 끝나는 프로그램은 끝나지 않고, 사례 한도(5 s)가 그 기다림을 끝낸다. stdout을 도중에 읽으면 쓰기가 끝나 프로그램이 스스로 끝나므로 실패한다. stdout이 막힌 동안에도 stderr 줄은 온다.
- `src/unread.rs`의 `a_program_past_its_case_limit_is_still_held_when_it_is_reaped`(꾸러미 GATE-TEST, GATE-FIX)와 `a_program_a_write_or_a_stderr_wait_fails_is_still_held_when_it_is_reaped`(꾸러미 GATE-FIX): 찬 stdout과 stdin을 기다리는 프로그램을 `finish`의 사례 한도, `write`의 실패, `stderr_line`의 사례 한도로 끝낸다. 거두기 바로 앞에서 파이프를 본다: stdout은 아직 아무도 읽지 않고, 프로그램은 그때 쓴 입력 한 줄에 답한다. 거두기 전에 stdout을 읽거나 입력을 닫으면 언제나 실패한다. 시간에 기대지 않는다(GATE-FIX 전에는 더 말할 틈 1 s를 주어, 부하로 그 안에 말하지 못한 되돌림을 놓칠 수 있었고 `write`와 `stderr_line`의 차례는 보지 않았다).
- `the_case_limit_ends_a_stderr_wait_and_an_exit_wait_after_reaping_the_tree`, `outside_a_worker_it_refuses_to_start_anything`.
- 문 닫힌 시험: `talking_program`, `filling_program`, `src/unread.rs`의 `held_program`. 바깥 프로그램이나 실제 포트를 쓰는 표면이 아니다. 생성물은 작업자의 target 사례 폴더뿐이다.

run_closed_stdout(program, argv, cwd, stdin, Limits)(꾸러미 BB3-FIX-FN)는 run_bounded와 같은 감독·배타 Job·사례/거두기 상한을 사용하고, 프로그램에 입력을 한 바이트도 쓰기 전에 stdout 파이프의 읽는 쪽을 닫는다. 그 뒤에 프로그램이 stdout에 쓰는 것은 모두 실패한다(읽는 쪽이 사라진 제어 쪽). 입력에 답해서만 쓰는 프로그램(엔진 모드)은 모든 쓰기가 실패하고, 읽기 전에 쓰는 프로그램은 닫기와 경합할 수 있다. stdin은 run_bounded처럼 쓰고 닫고, stderr는 수집하며, 돌려주는 stdout은 비어 있다. 쓰는 곳: hbs_cli의 tests/bb3_fn(엔진의 마지막 답을 쓰지 못함). 시험: tests/cases/run_bounded.rs의 a_closed_stdout_fails_the_programs_first_write(대역 hbs-peer가 받은 줄을 일지에 남기고 답을 쓰지 못해 EXIT_IO로 끝난다).

N4e의 실제 engine stdout 과부하 시험이 이 도우미를 사용한다. 제어 출력 큐가 찰 때 기록에 output_failed가 남고 안전 작업자가 꼬리까지 끝내야 한다. EOF를 먼저 넣거나 stdout을 버리는 읽기 스레드로 막힘을 숨기는 변이를 잡는다(stdout을 읽으면 엔진의 출력이 실패하지 않아 시험이 정한 묶음 수를 넘는다). 시험은 입력을 묶음으로 쓰고, 묶음마다 엔진이 그 묶음 끝의 모르는 알림을 stderr에 말한 뒤에 다음 묶음을 쓴다: 엔진의 받기 큐에는 한 묶음만 있다(`hbs_cli.md`의 「꾸러미 LOAD」). 걸린 OS 파이프를 푸는 것은 소유 트리의 종료이며 sleep이나 데스크톱 입력을 쓰지 않는다.

## 15. 감독된 프로세스와 사건별 대화 (N5c 작은 계약 보완)

`Started::write(&[u8])`는 이미 감독 Job에 속한 프로세스의 stdin에 한도 있는 조각을 보낸다. 한 조각 1 MiB, 대기 16개이며 가득 참·닫힘은 실패다. `read_line()`은 다음 LF까지 원시 바이트를 반환한다. 프로토콜·JSON·필드를 해석하지 않으며 원래 사례 기한, 1 MiB 줄 한도, EOF를 확인한다. stdout 전달은 16개 조각, 보관은 16 MiB 한도다. finish는 기존대로 stdin을 닫고 트리가 끝나기를 기다려 거둔다. 새 프로세스 시작 길·포트·환경 변수·sleep은 없다.

driver_std의 실제 프로세스 시험은 출력된 터널 질의 바이트를 받은 사건 뒤에만 응답·취소·EOF를 넣는다. 쓴 것과 읽은 것의 기대는 손 바이트이며 제품 코덱이 만든 결과를 기준으로 쓰지 않는다. 이 시험이 새 write/read_line의 차례, 끝, 원문 보존도 확인한다.

### 관문의 루프백 포트와 일지 사건

감독된 시험의 `probe_loopback_port(port)`는 127.0.0.1의 지정 포트에 잠시 bind하고 결과를 그대로 돌려준다. G7은 고아가 보고한 포트의 점유와 종료 뒤 재획득을 각각 본다. `wait_for_journal_line(path, limit, matches)`는 부모 폴더 변경 사건을 등록한 다음 이미 있는 줄을 읽고, 사건마다 다음 알림을 등록한 뒤 다시 읽는다. 완전한 UTF-8 LF 줄만 대조하고 원래의 기한을 지킨다. G4는 결함을 접수한 뒤에만 엔진을 끝낸다.

### 15.1 긴 장비 응답과 제어 상대의 주기

`Started::read_line_before(until)`는 감독된 자식의 LF 한 줄을 기다린다. 호출자가 준 단조 시각이 먼저 오면 부분 바이트를 보관하고 None을 반환한다. 다음 호출에서 같은 줄을 이어받는다. 원래 시험 기한과 출력 상한은 그대로 적용하며 상대의 EOF는 실패다. 바이트 내용과 어느 통로에 어떤 패킷을 보낼지는 호출자가 정한다.

4단계의 제어 상대는 안전 되읽기 실패와 재열기가 진행되는 동안에도 정상 클라이언트와 같이 심장박동을 보낸다. 안전 요청 답에서 세대·잠금·채널 결과를 검사한다. 심장박동 유실 시험은 입력을 열어 둔 채 장비 상대의 종료를 기다리고, 제어 EOF 시험은 입력을 닫는다.

창 없는 무장 화면 시험의 `loopback_lines`는 완전한 LF 명령과 답을 차례로 검사한다. 별도로 선언한 응답 없는 한 줄(워치독 kick)은 몇 번이든 원문 일지에 남고 다음 요청을 소비하지 않는다. 64 KiB 줄 상한과 감독 기한을 지킨다.

각본의 한 요청에서 마지막 비어 있지 않은 답 다음의 `! fragment`는 그 답의 LF를 쓰지 않고 flush한다. 다음 요청에서 뒷부분을 보낼 수 있다. 같은 요청에 late와 fragment를 함께 쓰거나 fragment 뒤에 다른 답을 두면 문법 오류다. `Started::wait_for_stdout`은 감독 기한 안에 표지 바이트를 관찰하며 소비하지 않는다. 이 둘로 줄 중간의 기한과 다음 호출에서의 복원을 시험한다.

## 16. 디버거 상대 · 계약 40의 계약 47 확장

RSP는 기존 루프백 바이트 상대에 송신 길이·답 바이트·EOF를 손으로 준다. 장비 프로토콜 파서를 공유하지 않는다. 대역 DLL은 hbs_testkit의 cdylib 산출물이다. 장비 IO와 벤더 코드가 없으며 ABI의 반환과 타깃 상태를 독립적으로 바꾼다. 테스트는 자기 scratch 경로에서 이 라이브러리만 연다. GDB·PowerView·벤더 DLL의 프로세스나 포트를 사용하지 않는다.

RSP 손 상대는 질의에 오류 패킷을 보내거나 응답을 보류하고, 지정한 교환 뒤 소켓을 닫을 수 있다. 제어 취소를 받은 뒤에만 늦은 정지 답을 풀 수 있다. 잘린 패킷과 체크섬 오류는 원시 바이트로 주며 일지는 ACK를 포함한 전체 송신 바이트를 보존한다. [GDB Remote Protocol](https://sourceware.org/gdb/current/onlinedocs/gdb.html/Remote-Protocol.html)

대역 DLL의 독립 사례는 scratch의 호출 일지와 선택한 함수의 반환 코드 또는 이름 있는 시험 사건을 사용한다. 진입한 함수는 반환 전에 일지를 쓴다. halt와 reset, attach와 step, 메모리 읽기·쓰기와 레지스터 읽기·쓰기는 서로 다른 줄이다. 메모리는 주소·공간·바이트 수를, 레지스터는 이름을 적는다. 대역이 오류를 반환하면 out 인자와 상태는 그 호출 전 값이다. 사건 대기는 바깥 감독 기한 안에서 정지와 EOF가 실제로 막혔는지 판별한다. 적재 전 거부에는 호출 줄이 없다. 선언 해시와 다른 바이트, 상대 경로, 필수 심벌 부재, 다른 기계 형식은 각각 별도 사례다. [Remote API for C](https://www2.lauterbach.com/pdf/api_remote_c.pdf)

뒤에 바뀜(꾸러미 FU3-CONF): 진입한 함수는 선택(실행 파일 곁의 `trace32-test.fault`)을 먼저 읽고 그다음 일지를 쓴다. 그래서 일지의 줄을 본 시험이 선택을 바꾸면 그 변경은 다음 호출에 들고, 이미 진입한 호출에는 들지 않는다. 앞에는 일지를 먼저 써서, 부하로 그 사이가 벌어지면 붙잡혀야 할 호출이 시험이 그 뒤에 쓴 선택을 읽고 끝났다(꾸러미 FU3-CONF의 핵심 gate: `hbs_cli`의 `bench_run::interactive::dll_fault::blocked_vendor_call_and_failed_reopen_leave_the_station_channel_unconfirmed`에서 `read_memory … hold`로 붙잡힐 읽기가 `Done`으로 끝나 기록에 `Unknown`이 없었다). 반환 코드, 사건, 일지의 줄은 앞과 같다.

대화 상대는 요청 하나의 답을 쓰기 전이나 flush한 뒤 이름 있는 시험 사건을 기다릴 수 있다. 각본에는 요청마다 각 위치에 사건 하나만 들어간다. 대기 상한은 30초다. 이 사건으로 기록 잠금, 진행 중 콜백에서의 자식 종료와 늦은 답을 실제 장비 호출의 접수 뒤에 배치한다.

## 실시간 stderr 증거

감독 시험에서 RPC stderr 사건을 동기화 신호로 써야 할 때 `StreamedStderr`는 받은 조각과 누락 사건의 위치·길이를 보관한다. 마지막 사건을 소비하고 자식을 회수한 뒤 누적 손실에서 이미 센 양을 뺀다. 손으로 적은 바이트와 전체 길이, 누락되지 않은 모든 구간이 일치해야 한다. 전체 바이트가 수용 근거인 유한 시험은 `hbs_rpc`의 독립 stderr 수집 또는 testkit의 파이프를 EOF까지 읽는다.

### 조립 측정과 실시간 엔진 시험

measurement::Stats::of는 표본의 중앙값·p95·p99·최댓값 및 개수를 준다. measurement::commit은 측정한 체크아웃의 커밋을 읽는다. studio_measure는 개발 또는 release 종류, 부하 통제 여부, 창 크기와 항목별 표본 수를 기록한다.

GPUI 시험 시계는 시험 실행기가 park한 시간과 명시적 advance_clock으로 진행한다. 자식 엔진은 실행 시작과 심박 수신부터 실시간 3초 기한을 계산한다. 디버그 시험은 실행·디버그 상태 사건을 받아 심박을 갱신한다. 시험 실행기가 바쁜 상태로 3초 이상 배정받지 못하면 실제 제어 상실을 관찰할 수 있다.

뒤에 바뀜(꾸러미 LOAD-3): 이 키트는 바뀌지 않았다. `hbstudio`의 실제 엔진 시험은 심박을 시험 시계가 아니라 실시간으로 잰다(`hbstudio.md`의 「꾸러미 LOAD-3」, `hbs_station.md`의 `time_heartbeat`). 사건마다 `advance_clock`으로 심박을 밀던 방식은 그 꾸러미가 고친 시험(`tests/fx_simmon`, `tests/run/stage_five.rs`)에서 없어졌다. 시험 실행기가 전경을 3초 넘게 한 번도 돌리지 못하면 제어 상실은 여전히 관찰될 수 있다(제품과 같다).

## 17. 받은 바이트를 응답에 넣는 머리 지시 (FX-UI2c, 판정 96, FR-FNB-29)

상대가 실행 때에야 아는 값(호스트가 요청에 적어 보내는 시험 폴더 같은 것)을 응답 줄에 넣는 머리 지시 하나를 더한다. 견주는 것은 바이트뿐이고 받은 바이트를 해석하지 않는다(12절의 "변하지 않는 것" 그대로).

```rust
pub mod peer {
    pub const DIRECTIVE_CAPTURE: &str = "! capture";
    pub const EXIT_CAPTURE: u8 = 93;
}
```

- **문법.** `! capture <이름> <앞> <뒤>`: 형식 줄과 첫 요청 줄 사이의 머리 지시다. 인자는 공백 하나로 나눈 셋이고 모두 비지 않은 바이트다(그래서 셋 다 공백을 담지 않는다). 여럿 둘 수 있고, 한 이름이 다른 이름을 담거나 다른 이름에 담기면 대본 오류다. 첫 요청 줄 뒤의 `! capture`, 인자가 셋이 아님, 빈 인자도 줄 번호를 단 대본 오류(설정 실패, `EXIT_SETUP`)다. 철자는 다른 지시의 앞부분이 아니다.
- **받기.** LF로 끝난 받은 줄마다(일지에 적은 뒤, `! aside`와 답하지 않는 동안을 가리기 전에), 아직 받지 않은 `! capture`의 `<앞>`이 그 줄에 있으면 그 첫 자리 바로 뒤부터 다음 `<뒤>` 앞까지의 바이트를 받는다. 받은 값은 상대가 끝날 때까지 그대로다(뒤 줄이 바꾸지 않는다). `<앞>`은 있는데 그 뒤에 `<뒤>`가 없으면 `EXIT_CAPTURE`로 끝난다.
- **쓰기.** 응답 줄을 쓸 때 그 줄의 모든 `<이름>`을 받은 바이트로 바꿔 쓴다(왼쪽부터 한 번 훑는다. 넣은 바이트를 다시 보지 않는다). 아직 받지 않은 이름이 든 응답 줄이 있으면 그 요청의 응답 줄을 하나도 쓰지 않고 `EXIT_CAPTURE`로 끝난다. 늦은 답(`! late`)은 쓰는 때에 바꾼다.
- **일지.** 그대로다: 받은 바이트를 받은 그대로 적고 받은 값을 따로 적지 않는다.
- **견본.** ACP 대본이 `session/new`의 `cwd`(JSON 글의 이스케이프 그대로)를 권한 요청의 위치에 넣는다: `! capture @EDIT_DIR@ "cwd":" "`, 응답 줄 `…"locations":[{"path":"@EDIT_DIR@\\example.hbt"}]…`. 쓰는 곳: `fixtures/s6/acp/supervised-turn.script`, `permission-lifecycle.script`, `fixtures/s6/scenario/review.script`.
- 시험: `tests/cases/directives.rs`의 `capture_writes_the_received_bytes_into_later_replies_and_refuses_an_early_name`, 문법 오류 사례는 `each_extended_grammar_error_names_its_line_before_reading_or_gripping`.

## 18. 혼자 도는 사례: `supervise_alone` (FU3-CONF, 판정 J78·J82)

판정을 제품의 기한이 정하는 사례가 있다. 예: 제품 드라이버로 적합성을 돌리는 `hbs pack test`는 드라이버에 교환마다 4~5 s의 절대 기한을 준다(`hbs_cli.md`의 「꾸러미 FU3-CONF」). 같은 시험 프로세스의 다른 프로세스 시험이 함께 돌면 그 부하로 드라이버의 교환이 기한을 넘겨 판정이 뒤집혔다(main `76d88d55`의 전체 gate 둘). 제품의 기한은 그대로 둔다. 그런 사례는 `supervise` 대신 `supervise_alone`으로 감독한다: 그 작업자는 같은 시험 프로세스의 다른 감독된 사례가 돌지 않는 동안 돈다.

```rust
pub fn supervise_alone(test_name: &str, limits: Limits) -> Role;
```

- **차례.** 시험 프로세스마다 차례가 있다(`src/turns.rs`). `supervise`의 감독 쪽은 공유 차례를, `supervise_alone`의 감독 쪽은 혼자 차례를 받는다. 받는 때는 3.2절 1번(이름 확인) 뒤, 사례 폴더를 만들기 전이다. 사례가 끝나면, panic으로 끝나도, 돌려준다.
  - 공유 차례는 혼자 차례가 쥐어져 있지 않고 기다리는 혼자 차례도 없을 때 받는다. 공유 차례끼리는 함께 쥔다.
  - 혼자 차례는 혼자 차례도 공유 차례도 쥐어져 있지 않을 때 받는다. 그래서 혼자 사례는 지금 도는 감독된 사례가 모두 끝나기를 기다리고, 그동안 오는 공유 사례는 혼자 사례가 끝날 때까지 기다린다. 뒤에 온 공유 사례가 혼자 사례를 계속 밀어내지 않는다.
  - 기다림은 사건(차례를 돌려줌)으로 끝난다. 시계로 정하지 않는다. 앞선 사례는 저마다 자기 한도(`case + reap`) 안에 끝나므로 기다림도 끝난다.
- **한도.** 차례를 기다린 시간은 사례 한도에 들지 않는다. 사례 한도는 3.2절 6번대로 장벽을 연 때부터 잰다.
- **작업자 쪽.** 3.3절과 같다. 작업자는 차례를 받지 않는다(작업자 프로세스에는 그 시험 하나만 돈다). 작업자에서 다른 이름으로 부르거나 두 번 부르면 panic하고, 문구의 함수 이름은 `supervise_alone`이다(`supervise_alone("<이름>") was called in the worker of <자기 시험>; …`). 감독 쪽의 이름 확인 문구도 같다.
- **보장.** 혼자 사례의 작업자와 그 트리가 도는 동안, 같은 시험 프로세스에서 `supervise`나 `supervise_alone`으로 감독된 다른 사례의 작업자는 돌지 않는다.
- **가정하면 안 되는 것.**
  - 다른 시험 프로세스를 막는다. 다른 시험 실행 파일, 다른 worktree의 gate와 빌드, 이 PC의 다른 프로그램은 그대로 돈다. 차례는 한 프로세스 안의 것이다.
  - 감독되지 않은 시험(프로세스를 띄우지 않는 시험)을 막는다. 그 시험은 그대로 함께 돈다.
  - 혼자 사례의 순서나 시작 시각이 정해진다. libtest가 시험을 고르는 차례(이름의 차례)와 앞선 사례의 끝에 달렸다. 사례의 판정은 그 차례에 기대지 않는다. 걸리는 시간은 기댄다: 혼자 사례가 이름의 차례에서 흩어져 있으면 무리마다 앞선 사례가 다 끝나기를 기다린다. 그래서 `hbs_cli`는 혼자 사례를 이름이 맨 앞인 모듈 `ahead`에 모은다(꾸러미 GATE-SPLIT). 이름이 그보다 앞서는 사례가 생기면 느려질 뿐 실패하지 않는다.
  - 제품의 기한이 늘어난다. 기한은 그대로이고, 사례가 그 기한 안에 할 일을 다른 사례의 부하 없이 한다.
- **비용.** 혼자 사례가 도는 동안 같은 프로세스의 다른 감독된 사례는 기다린다. 혼자 사례가 많으면 시험 실행 파일 전체가 그만큼 길어진다. 판정을 제품의 기한이 정하는 사례에만 쓴다.
- **쓰는 곳.**
  - `hbs_cli`의 모듈 `ahead`(`tests/pack_commands/ahead.rs`, 스물다섯). 파일은 제자리에 있고 시험 이름이 `ahead::`로 시작한다: `ahead::shipped::…`(아홉: 꾸러미 LOAD-7이 제품 템플릿과 데모의 한 사례를 팩마다 나눴다), `ahead::conformance::…`(다섯), `ahead::external::…`(셋), `ahead::fx_conf::…`(셋), `ahead::calc::…`(둘), `ahead::rsp::…`(둘), `ahead::bad_descriptors_…`(하나). `support::supervised_alone`과 `support::turn_alone`은 이름이 `ahead::`로 시작하지 않으면 실패한다. 까닭은 `hbs_cli.md`의 「꾸러미 FU3-CONF」다.
  - `hbs_link`의 `tests/conformance_process`(일곱: `conformance::runner::tests::…`, `hbs_link.md`의 「꾸러미 FU3-CONF」).
  - `hbstudio`의 `tests/`(열여덟): `aic_f::facts`(둘), `fx_ask2`, `fx_brk::debug`(둘), `fx_live`, `fx_replay::run`, `fx_simmon`, `run::stage_five`(셋), `uxr_fin2::engine`(셋), `uxr_run::fix2`(둘), `uxr_run::sim`(둘). 꾸러미 LOAD-3의 넷과 LOAD-8의 여섯의 까닭은 `hbstudio.md`의 「혼자 도는 사례」 두 곳이다.

| 무엇 | 시험 |
|---|---|
| 혼자 차례는 쥐어진 공유 차례를 기다리고, 그동안 청한 공유 차례는 혼자 차례 뒤다(혼자 차례가 쥐어진 동안 공유 차례를 받지 않는다) | `turns::tests::an_alone_turn_waits_for_the_shared_turns_and_holds_back_the_shared_turns_asked_meanwhile` |
| 공유 차례끼리는 함께 쥐고, 혼자 차례는 하나씩이다 | `turns::tests::shared_turns_are_held_together_and_alone_turns_one_at_a_time` |
| panic한 사례의 차례도 돌아온다 | `turns::tests::the_turn_of_a_case_that_panics_is_given_back` |
| `supervise`는 공유 차례를, `supervise_alone`은 혼자 차례를 받는다: 공유 사례는 쥐어진 공유 차례 곁에서 돌고 쥐어진 혼자 차례를 기다리며, 혼자 사례는 쥐어진 공유 차례를 기다린다(실제 작업자) | `supervisor::tests::the_alone_and_the_shared_cases_take_their_turns_of_the_test_process`. 감독되지 않은 시험이다: 이 시험 프로세스의 차례를 직접 쥐고, 두 문 닫힌 시험 `alone_worker`, `shared_worker`를 감독한다(작업자는 자기 시험만 감독하므로) |
| `supervise_alone`의 본문은 작업자에서 돌고, 작업자는 다른 시험을 감독하지 않으며 그 문구가 `supervise_alone`을 적는다 | `cases::supervise::an_alone_case_runs_its_body_in_a_worker_that_supervises_nothing_else` |

차례를 보는 시험의 기다림에는 넉넉한 한도(60 s, 120 s)가 있고 고장 난 경우만 묶는다(TS-14). 차례를 기다리는 사례가 보이는지는 시험 전용 `Turns::seen_waiting`이 차례의 상태가 바뀔 때마다 본다.

## 19. 끝을 쥔 Job 구성원: `hold_member` (꾸러미 SIM-REAP)

프로그램이 끝난 뒤 그 Job에 남은 구성원(콘솔 호스트, 자손)이 언제 끝나는지는 Windows가 정한다. 그 구성원이 한도를 넘겨 남는 사례를 부하나 시간의 우연 없이 만든다.

```rust
pub fn hold_member(root: u32) -> HeldMember;
impl HeldMember { pub fn release(self); }
```

- `hold_member(root)`는 도는 프로세스 `root`의 자식으로 프로세스 하나를 만든다(`PROC_THREAD_ATTRIBUTE_PARENT_PROCESS`). 그래서 `root`의 Job의 구성원이 된다. 핸들을 물려받지 않고 창이 없다.
- 그 프로세스는 시험 스레드의 디버그 대상으로 만든다(`DEBUG_ONLY_THIS_PROCESS`). 첫 스레드가 첫 명령 앞에서 디버거의 답을 기다리고 아무도 답하지 않으므로, 코드를 한 줄도 돌리지 않고, 누가 끝내도(`TerminateProcess`) 끝났다는 신호가 나지 않는다.
- `release()`는 그 프로세스를 끝내고 놓아준 뒤 끝난 것을 보고 돌아온다. 핸들을 그냥 놓아도(panic 포함) 끝내고 놓아준다. 만든 스레드에서만 놓을 수 있어 `HeldMember`는 `Send`가 아니다.
- 감독된 작업자 안에서, `root`가 끝나기 전에 부른다. 실패는 모두 panic이다. 작업자 밖에서는 아무것도 만들지 않고 panic한다.
- 손대는 프로세스는 자기가 만든 하나뿐이다. `root`는 부모로 이름 붙이려고만 연다.
- 근거: Microsoft Learn `UpdateProcThreadAttribute`(부모의 Job을 물려받는다), `Debugging Events`, `DebugActiveProcessStop`(만든 스레드에서 부른다). 끝낸 프로세스의 신호가 놓기 전에는 나지 않는 것은 문서가 아니라 아래 시험의 관찰이다.
- 시험(`src/held.rs`): `a_held_member_ends_only_once_it_is_released_or_dropped`, `outside_a_worker_it_refuses_to_start_anything`. 쓰는 곳: `hbs_rpc`의 `tests/transport/safe_eof.rs`, `hbs_cli`의 `session::reap_tests`와 `bench::reap`.

## 20. 작업자의 사용자 폴더 (꾸러미 TEST-STORE)

시험이 띄우는 프로그램의 앱 자료가 그 PC를 쓰는 사람의 것이 아니게 한다. 제품의 실행 파일은 그대로다: 프로그램이 Windows에 묻는 폴더(`SHGetKnownFolderPath`)의 답이 작업자마다 다르다.

```rust
pub fn in_worker() -> bool;
pub fn user_folder() -> PathBuf;
pub fn user_environment() -> Vec<(OsString, OsString)>;
```

- **폴더.** 감독 쪽이 사례마다 `target\testkit\user-<pid>-<n>`을 만들고 그 안에 `AppData\Local`과 `AppData\Roaming`을 둔다. 작업자의 `USERPROFILE`이 그 폴더다. Windows는 로컬·로밍 앱 자료 폴더를 프로세스의 `USERPROFILE`에서 만든다. 그래서 작업자와, 환경을 물려받은 모든 자손이 그 안의 `AppData`를 받는다. 처음에는 비어 있다.
- **확인.** Windows의 그 동작은 문서에 없다(확인한 판: Windows 11 빌드 26200. 변수와 근거는 `src/user.rs`의 `VARIABLE` 한 곳에 둔다, `quality-rules.md` ST-7). 그래서 작업자는 시험 본문 앞에서 로컬 앱 자료 폴더를 직접 묻고, 답이 자기 사용자 폴더의 `AppData\Local`이 아니면 panic한다. 시험은 돌지 않고 아무것도 뜨지 않는다. 사용자 폴더에 그 폴더가 없으면 Windows의 호출이 실패하고 다른 폴더로 대신하지 않는다.
- **로밍은 확인하지 않는다.** 회사 PC에서는 로밍 폴더를 정책이 다른 곳에 둘 수 있다. 시험이 띄우는 실행 파일 가운데 로밍 폴더를 여는 것은 없다(`hbs.exe`는 경로만 얻는다).
- `user_folder()`는 그 폴더, `in_worker()`는 감독된 작업자인지다. `user_folder()`와 `user_environment()`는 작업자 밖에서 panic한다: 거기서는 앱 자료가 그 PC를 쓰는 사람의 것이다.
- **환경을 손으로 적는 자식.** 환경을 비우고 띄운 프로세스는 `USERPROFILE`이 없어 그 PC를 쓰는 사람의 폴더를 받는다. 그런 자식에는 `user_environment()`의 변수를 준다.
- 시험(`src/user.rs`): `a_worker_and_what_it_starts_have_their_app_data_under_target`, `a_worker_whose_app_data_is_not_its_own_runs_no_test`, `another_folder_than_the_workers_own_is_refused`, `outside_a_worker_there_is_no_user_folder`. 문 닫힌 시험: `asking_program`, `passed_worker`.
- 쓰는 곳: `hbs_cli`의 `tests/support`(`environment`, `app_folders`), `hbs_engine_client`의 `tests/real`, `hbstudio`의 `tests/support/engine.rs`.
