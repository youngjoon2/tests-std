# 접점 47: 한도 있는 감독기와 재생 상대 (`hbs_testkit`)

계약 47의 설명 문서다. 코드는 `crates/hbs_testkit/`에 있다.

- 크레이트: `hbs_testkit`. 개발 전용 계층이다. 다른 크레이트는 dev 의존으로만 쓴다. `hbs_` 크레이트에도 외부 크레이트에도 의존하지 않는다. 정책의 `spawn` 집합에 있어 프로세스를 띄우고, 외부 함수(kernel32)를 선언한다.
- 대상: 라이브러리 하나와 실행 파일 `hbs-peer`(`hbs-peer.exe`) 하나.
- 하는 일: 자식 프로세스를 기다리는 시험을 한도 안에 가두고, 시험이 띄운 프로세스를 남기지 않는다(TS-11). 시험 폴더를 배타적으로 만든다(TS-12). 기준 대화록을 코덱 없이 원문 줄로 되돌려주는 상대가 있다(설계 11장 규칙 5).
- 상태: 동작한다. 계약을 병합할 때 동작하는 코드와 그 시험이 함께 들어갔다(꾸러미 S1-C 결정 2절 8번). 1단계의 프로세스 시험이 이 감독기 아래에서 돈다. 이 문서에는 "이 단계에 없음"을 돌려주는 자리가 없다.
- 제품에 관한 지식이 없다. 메서드 이름, JSON, 필드, 종료 코드의 뜻을 모른다. 재생 상대의 대본 형식 줄(`hbs-transcript 1`)만 안다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 개발 전용 크레이트: 한도 있는 감독기, 원문 fixture로 답하는 상대 | 설계 11장 크레이트 표, 규칙 5. `architecture/overview.md` DR-3, DR-5 |
| 1단계 앞에 병합할 계약 목록의 "한도 있는 감독기" | 설계 12장 1단계 |
| 감독기의 원료는 피벗 전 감독기 파일 세 개다 | 설계 12장 S0-2, 부록 A. `legacy\salvage\supervisor\` |
| 답이 오지 않으면 정해진 시간 안에 실패하고, 무엇을 기다렸는지 보이고, 띄운 것을 남기지 않는다. 시험이 하나도 돌지 않으면 통과하지 않는다 | `architecture/quality-rules.md` TS-11 |
| 폴더는 성공하면 지우고, 남의 폴더를 열거나 덮거나 지우지 않는다. 생성물은 `target\` 아래에 둔다 | TS-12, AR-6 |
| 사건으로 촉발하고, 멈춤에는 넉넉한 기한의 시험을 둔다 | TS-14 |
| Job 완료 알림은 보장되지 않으므로 구성원 목록으로 비었는지 묻는다 | `docs/interfaces/hbs_rpc.md`(Job 알림의 비보장), Microsoft Learn `JOBOBJECT_ASSOCIATE_COMPLETION_PORT` |
| 목록이 센 수보다 짧으면 버퍼를 늘려 다시 묻는다 | Microsoft Learn `JOBOBJECT_BASIC_PROCESS_ID_LIST` |
| 버퍼가 넉넉해도 목록이 센 수보다 짧을 수 있다: 스스로 끝나는 중인 구성원은 세지만 목록에 없다. `CREATE_NO_WINDOW`로 띄운 콘솔 프로그램의 `conhost.exe`도 같은 Job의 구성원이다 | 꾸러미 S1-F1의 실험: 콘솔 프로그램이 끝난 뒤 그 `conhost.exe`가 (센 수 1, 목록 1)에서 (센 수 1, 목록 0)을 거쳐 (0, 0)이 되는 것을 봤다. 전체 gate에서는 (센 수 2, 목록 1, 버퍼 2)를 봤다 |
| 프로세스 객체는 그 프로세스가 연 핸들을 모두 닫은 뒤에 신호된다. 끝내기는 비동기이고, 끝났는지는 프로세스 핸들로 기다린다. 이미 끝난 프로세스를 끝내면 접근 거부다 | Microsoft Learn `ExitProcess`(비고 6·8단계), `TerminateProcess`(비고) |
| 끝난 구성원은 핸들이 닫히기 전에 구성원 목록에서 빠진다(그래서 빈 목록은 핸들이 닫혔다는 뜻이 아니다) | 꾸러미 S1-F1의 실험: `TerminateJobObject`가 돌아온 직후 목록이 비어 있었고, 그때 구성원은 아직 신호되지 않았고 그 구성원이 배타적으로 연 파일은 잠겨 있었다(400회 모두). 신호된 뒤에는 파일이 언제나 열렸다 |
| 자식은 argv로만 띄운다. `.cmd`·`.bat`, PATH 탐색, 셸 문자열은 없다. 콘솔 창은 보이지 않는다 | `AGENTS.md` 4절. `architecture/interfaces.md` 4.10절 |
| 표면(`Limits`, `Role`, `supervise`, `Bounded`, `run_bounded`, `scratch_dir`), 재생 상대의 동작 | 꾸러미 S1-C 계획 계약 47, 결정 OD-36 |
| 대본 형식: 첫 줄 `hbs-transcript 1 ...`, `> `·`< ` 줄, `! exit <code>` | 꾸러미 S1-C 계획 계약 18의 기준 대화록, 5장 |

## 2. 공개 표면

```rust
#[derive(Clone, Copy, Debug)] pub struct Limits { pub case: Duration, pub reap: Duration }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Role { Supervisor, Worker }
pub fn supervise(test_name: &str, limits: Limits) -> Role;

#[derive(Clone, Debug, PartialEq, Eq)] pub struct Bounded { pub exit_code: Option<i64>, pub stdout: Vec<u8>, pub stderr: Vec<u8> }
pub fn run_bounded(program: &Path, args: &[OsString], cwd: &Path, stdin: &[u8], limits: Limits) -> Bounded;

pub fn scratch_dir(prefix: &str) -> PathBuf;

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
}
```

계획의 표면에 `Bounded`의 파생 trait과 `peer` 모듈을 더했다. 실행 파일과 시험이 파일 이름 규칙과 종료 코드를 한 곳에서 읽게 하려는 것이다. 주도 세션이 받아들였다(꾸러미 S1-C 결정 6절 14번).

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

1. 부른 스레드의 이름이 `test_name`과 같은지 본다. 다르면 아무것도 띄우지 않고 panic한다(두 이름을 적는다).
2. `scratch_dir("case")`로 사례 폴더를 만든다.
3. 같은 시험 실행 파일을 다시 띄운다. 인자는 `--exact <test_name> --nocapture --test-threads=1 --skip "hbs-testkit worker <test_name>"`이다. 마지막 `--skip` 값은 작업자 표식이고, 공백이 있어 어떤 시험 이름과도 맞지 않는다. 작업 폴더는 사례 폴더, stdin은 파이프, stdout과 stderr는 사례 폴더의 파일이다. 콘솔 창은 없다. 환경은 시험 프로세스의 것을 물려받는다.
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
9. 모두 맞으면 사례 폴더를 지우고 `Role::Supervisor`를 돌려준다. 시험은 곧 돌아간다. 폴더를 지우지 못하면 panic한다.

panic 문구는 첫 줄에 `supervised test <이름>: <문제>`를 적고, 이어서 무엇을 기다렸는지(작업자의 종료와 사례 한도, 트리가 비는 것과 거두기 한도), 사례와 거두기 각각의 결과와 걸린 시간, 작업자의 종료 코드, 장벽, 들어간 시험, 남겨 둔 사례 폴더의 경로, 작업자 stdout과 stderr의 마지막 64 KiB를 적는다. 문제 문구는 다음 넷 가운데 하나다.

| 문제 | 언제 |
|---|---|
| `the owned tree was not seen empty within the reap limit` | 거두기 한도 안에 구성원 목록이 비지 않았다 |
| `the case limit passed before the worker exited` | 작업자가 사례 한도 안에 끝나지 않았다(작업자는 거둬졌다) |
| `the worker failed` | 작업자의 종료 코드가 0이 아니다 |
| `the worker never entered the test (a run of zero tests does not pass)` | 작업자가 0으로 끝났지만 시험에 들어간 기록이 없다. 다른 시험에 들어갔으면 `the worker entered another test` |

거두기 한도는 구성원 목록을 처음 묻기 전에 확인한다. 그래서 거두기 한도 0은 Job이 비어 있어도 언제나 실패한다.

### 3.3 작업자 쪽

작업자 표식이 `test_name`의 것이면 `supervise`는 장벽 바이트를 정확히 하나 읽는다. 그 바이트가 `1`이 아니거나 stdin이 먼저 끝나면 panic한다. 그다음 들어간 시험의 이름(부른 스레드의 이름)을 사례 폴더에 배타적으로 기록하고 `Role::Worker`를 돌려준다. 그 뒤 작업자의 stdin은 끝(EOF)이다.

- 작업자의 작업 폴더는 사례 폴더다. 사례가 통과하면 감독 쪽이 지운다. 작업자가 거기에 둔 파일도 같이 지워진다.
- 작업자에서 다른 이름으로 `supervise`를 부르면 panic한다. 작업자는 자기 시험만 감독한다.
- 같은 작업자에서 두 번 부르면 panic한다.

## 4. `run_bounded`

작업자 안에서 프로그램 하나를 인자 벡터로 띄워 끝까지 돌리고, 종료 코드와 출력을 돌려준다.

1. 장벽을 지난 작업자가 아니면 아무것도 띄우지 않고 panic한다.
2. `program`이 `.exe`로 끝나는 절대 경로가 아니면 panic한다(PATH 탐색, `.cmd`·`.bat`이 없다).
3. 프로그램을 멈춘 채로(`CREATE_SUSPENDED`) 띄우고, 프로그램만의 Job에 넣은 뒤에 첫 스레드를 깨운다. 이 Job은 작업자의 Job 안에 있다. 그래서 프로그램이 띄우는 모든 것이 처음부터 두 Job의 구성원이다. 작업 폴더는 `cwd`, 환경은 물려받고, 콘솔 창은 없다.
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

## 7. 보장

- 감독한 시험의 자식은 시험보다 오래 살지 않는다. 사례가 통과해도 Job을 거두고, 감독하는 프로세스가 죽어도 Job 핸들이 닫히며 끝난다.
- 멈춘 작업자는 시험을 `case + reap` 안에 끝낸다. 실패 문구는 시험 이름과 기다린 것을 적고, 작업자의 출력 꼬리를 담는다.
- 시험이 하나도 돌지 않은 작업자는 통과하지 않는다.
- 이 크레이트는 자기가 만든 Job의 구성원만 끝낸다. 프로세스를 이름으로 찾지 않고, 창을 읽지 않는다. 목록의 프로세스 id가 그새 다른 프로세스의 것이 되었으면 건드리지 않는다.
- `run_bounded`는 프로그램의 트리가 비고 출력이 닫힌 뒤에만 돌아오거나 panic한다. 돌아오거나 panic할 때 프로그램과, 프로그램이 남겨 거두기가 끝낸 프로세스는 핸들을 모두 닫았다. 시험은 곧바로 그것들이 쥐었던 파일을 열고, 쓰고, 지울 수 있다. 부하와 상관없다: 기다리는 것은 시간이 아니라 각 프로세스의 신호다.
- 감독기가 사례 폴더를 지울 때 작업자와, 작업자가 남겨 거두기가 끝낸 프로세스는 핸들을 모두 닫았다(작업 폴더의 핸들 포함).
- `scratch_dir`은 남의 폴더를 다시 쓰지 않는다.
- 재생 상대는 대본의 응답 줄을 바이트 그대로 쓰고, 받은 바이트를 그대로 일지에 적는다. 같은 대본과 같은 입력이면 같은 출력과 같은 일지다.

## 8. 호출자가 가정하면 안 되는 것

- 한도가 제품의 타임아웃이다. 한도의 값에 뜻이 있다.
- 이 크레이트가 자기가 띄우지 않은 프로세스를 끝낼 수 있다.
- GUI 프로그램에 쓸 수 있다. 창이 보인다.
- 작업자의 stdout과 stderr가 시험 콘솔에 나온다. 실패 문구의 꼬리로만 나온다.
- 사례 폴더나 작업자의 작업 폴더가 통과 뒤에도 남는다.
- `run_bounded`가 출력을 흘려준다. 끝난 뒤 한 번에 돌려준다.
- `run_bounded`가 프로그램이 남긴 프로세스를 알린다. 끝내기만 한다. 자식이 스스로 끝났는지는 시험이 따로 보인다(예: 기록의 `fault` 줄, 상대의 종료 코드).
- 스스로 끝난 자손의 핸들도 돌아올 때 닫혔다. 거두기는 목록에서 본 구성원만 잡아 기다린다. 거두기가 잡기 전에 스스로 끝나기 시작해 목록에서 빠진 자손(예: 프로그램이 끝난 뒤의 `conhost.exe`)은 기다리지 않는다. 그런 자손이 쥐었던 파일이 필요한 시험은 그 자손의 끝남을 따로 기다린다.
- 자식의 환경이 비어 있다. 시험 프로세스의 환경을 물려받는다. 제품은 환경 변수를 읽지 않는다.
- 재생 상대가 무언가를 확인한다. 받은 줄을 대본과 견주지 않고 JSON을 모른다.
- 거둔 프로세스의 종료 코드 99, 상대의 고정 코드 90~92에 이 문서 밖의 뜻이 있다.

## 9. 이 단계에 없는 것

| 없는 것 | 넓히는 곳 |
|---|---|
| 가짜 GDB 상대, 대역 디버거 DLL | 설계 11장의 `hbs_testkit` 몫. 5단계의 디버거 드라이버 계약(40)이 쓴다. 이 계약을 넓히는 꾸러미는 주도 세션이 정한다 |
| 127.0.0.1 루프백으로 듣는 상대(TS-6의 장비 통신 예외) | 그 상대가 필요한 계약이 이 계약을 넓힌다. 1단계에는 없다 |
| 받은 줄을 해석해 답을 고르는 상대 | 없다. 상대는 원문 줄만 되돌린다(설계 11장 규칙 5) |

## 10. 피벗 전 감독기와 다른 점

원료는 `legacy\salvage\supervisor\`의 세 파일이고, 이 표면에 맞춰 다시 썼다.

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

그 밖에 감독기는 실패한 작업자, 시험 0개, 통과하며 자손을 남긴 작업자, 장벽이 열리지 않은 작업자, 잘못된 이름과 두 번 부르기, 거두기가 끝낸 프로세스가 핸들을 닫은 뒤에 돌아오는 거두기(`supervisor::tests::a_reap_returns_only_after_the_processes_it_ended_closed_their_handles`)를, `run_bounded`는 작업자 밖의 호출, 찾아야 하는 경로, 입력·출력·종료 코드, 읽지 않은 입력, 남긴 자손, 사례 한도를, 상대는 원문 바이트, `! exit`, `! hold`, 시작 시의 지시, 대본 밖의 요청, 입력의 끝, 설정 실패, 대본 오류를 시험한다. 문 닫힌 시험: `stalling_worker`, `parked_descendant`, `chatty_worker`, `failing_worker`, `leaving_worker`(`src/supervisor.rs`), `parked_program`, `leaving_program`, `parked_descendant`(`tests/cases/run_bounded.rs`).
