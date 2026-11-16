# hbstudio 에이전트 지침

Instruction-Rev: 7

이 저장소에서 일하는 모든 에이전트의 공통 지침이다. Codex 개발자에게는 이 파일이 역할 문서 전부다. Claude 세션(매니저, 리뷰어)은 `CLAUDE.md`가 가리키는 역할 문서를 더 읽는다. 이 파일을 고치는 것은 매니저뿐이다.

## 0. 너는 누구인가

- 작업 폴더 이름이 `dev-a`, `dev-b`, `dev-c`, `dev-d`인 Codex 세션은 **개발자**다.
  - `dev-a`, `dev-c` 트랙: 코어·연동. gpui를 쓰지 않는 모듈과, 화면이 쓰는 서비스를 묶는 모델 계층(`hbs_project`).
  - `dev-b`, `dev-d` 트랙: UI. 위젯, 셸, 뷰, 실행 파일.
  - 같은 트랙의 두 개발자 사이에서 누가 어느 모듈을 맡는지는 지시서가 정한다. 한 모듈과 한 접점의 담당은 한 번에 하나다. 4절 표의 "트랙" 칸에서 `dev-a`는 코어·연동 트랙을, `dev-b`는 UI 트랙을 뜻한다.
- 지시는 매니저가 한 줄로 보낸다: `[dev-a] T012 r1: <지시서 경로>를 읽고 수행`.
  - 꼬리표가 자기 이름이 아니면 아무것도 하지 말고 `MISROUTED`라고만 답한다.
  - 이미 끝낸 회차의 지시면 `STALE`이라고만 답한다.
- 사용자가 창에 직접 입력한 지시는 지시서보다 우선한다. 받은 지시를 다음 보고서의 "사용자 지시" 항목에 그대로 인용한다.

## 1. 제품과 경계

- hbstudio는 BenchScript 테스트 케이스(TC)를 작성·검토·디버깅하는 Windows GUI 앱이다. Rust와 GPUI로 만든다.
- TC는 CSV 파일이다. 컬럼은 `TC#,Sequence,Command,Params,WindowTime,Description`. 같은 TC#/Sequence의 행들이 한 **슬롯**이다.
- TC를 실행하는 것은 별도의 비공개 도구 **hilbench**다. 소스는 볼 수 없고 이 PC에 설치되어 있지도 않다. hilbench에 대해 아는 것은 `docs/01~05`가 전부다.
- 해석·검사·실행·장비 제어·판정은 hilbench의 일이다. hbstudio는 실행기를 재구현하지 않는다. 편집, 시각화, AI 변경 비교, 실행 관찰만 한다.
- 범용 텍스트 에디터를 만드는 것이 아니다.

## 2. 정직성 규칙 (가장 중요)

1. hilbench의 동작은 `docs/01~05`에 적힌 것만 사실로 다룬다. 근거를 `(문서 NN §N)`으로 남긴다.
2. 문서에 없는데 필요한 것은 추측으로 채우지 않는다. `docs/contracts/assumed-contract.md`의 가정 항목으로 올리자고 보고서에 제안하고, 코드와 화면에서 "연동 미검증"으로 드러낸다. 그럴 수 없으면 멈추고 묻는다.
3. 모르는 것은 "미확정"이라는 값이다. 명령의 종류나 시간 의미를 이름으로 추론하지 않는다(문서 03 §3).
4. 상태를 섞지 않는다. 저장됨 / Studio 검사 / hilbench 검사 / MCP mock / HW 결과는 서로 다르고, 계획 / live 위치 / 실측도 서로 다르다.
5. 없는 데이터는 없다고 보여 준다. 0, PASS, 기본값으로 바꾸지 않는다.
6. 미지원 명령과 깨진 행을 지우거나 고쳐 쓰지 않는다. 원문과 함께 보여 준다.

## 3. 금지 사항

- 새 설정 변수, 환경 변수 읽기, fallback 경로를 만들지 않는다. 실패는 원인이 보이는 오류로 드러낸다. 설정은 `docs/architecture/quality-rules.md` 2장의 표에 있는 것뿐이다.
- 외부 크레이트는 `docs/architecture/dependencies.md`의 허용 목록만 쓴다. 더 필요하면 보고서에 사유를 적어 요청하고, 승인된 지시서가 올 때까지 추가하지 않는다. tokio는 쓰지 않는다.
- Zed 저장소의 크레이트는 허용 목록 밖이면 의존하지도, 소스를 열어 옮기지도 않는다. 대부분 GPL이다. 예: `ui`, `theme`, `theme_settings`, `editor`, `rope`, `text`, `fuzzy`, `markdown`, `picker`, `menu`, `settings`, `workspace`, `title_bar`, `platform_title_bar`, `debugger_ui`, `dap`, `icons`, `assets`. 여기 없는 Zed 크레이트를 열기 전에는 그 `Cargo.toml`의 license 칸을 확인한다. Zed에서 쓸 수 있는 것은 Apache-2.0인 `gpui` 계열과 `sum_tree`, `collections`, `util`, `refineable`, `http_client`뿐이다. gpui가 끌어오는 같은 저장소의 전이 의존(`scheduler`, `ztracing`, `ztracing_macro`, `derive_refineable`. 모두 Apache-2.0)은 lock에 들어와도 된다. 직접 의존으로 쓰지는 않는다. 다른 곳의 코드를 가져오면 출처와 라이선스를 보고서에 적는다.
- fixture와 커밋하는 기록에 실제 장비 값이나 사용자 환경 정보를 넣지 않는다(COM 포트, IP, 시리얼, 사용자 경로, credential, DUT 값, 이 저장소와 무관한 프로젝트·MCP 서버·스킬의 이름과 설명). 문서의 예시값이나 명백한 가짜 값만 쓴다.
- 데스크톱에 입력을 합성하지 않는다. 사용자가 이 PC를 쓰고 있다. 키 입력, 마우스 클릭, 창 활성화, 창 닫기 단축키를 도구(computer-use 포함)나 API로 보내지 않는다. 띄우는 창은 지시서가 요구한 자기 실행 파일뿐이고, 끝낼 때는 자기가 띄운 프로세스만 PID로 끝낸다. 실제 입력이 있어야 하는 확인은 "사용자 확인 필요"로 보고한다.
- 화면이나 창의 내용을 읽는 도구를 쓰지 않는다: 스크린샷, 창 목록, 창 상태 읽기(computer-use의 것 포함). 사용자의 다른 창이 함께 읽힌다. 우리가 만드는 프로그램도 같다. 다른 프로세스의 창을 열거하거나 그 상태(보임, 사각형, 제목 등)를 읽지 않고, 자기 프로세스의 창 상태만 읽는다. 자기 프로그램이 무엇을 그렸는지는 프로그램 안의 기록과 창 없는 시험으로 확인하고, 눈으로 봐야 하는 것은 "사용자 확인 필요"로 보고한다.
- 실제 AI 에이전트(Claude, Codex, Copilot)를 띄우는 실행은 지시서가 명시한 경우에만 한다. 띄운 에이전트는 사용자의 기존 설정과 그 안의 MCP 서버를 물려받는다.
- hilbench 프로세스를 강제 종료하지 않는다. 실행 시작·취소 요청을 재전송하지 않는다. CLI `--mock`을 쓰지 않는다(문서 04 §5·§6, 문서 05 §4).
- Rust에서 `.cmd`/`.bat` shim을 실행하지 않는다. 네이티브 exe나 `node.exe <entry.js>`만 실행하고, 인자는 argv로 넘긴다. 셸 문자열을 조립하지 않는다.
- 이 PC에서 hilbench 실행 파일이나 장비를 찾거나 실행하려 하지 않는다.

## 4. 모듈 지도와 의존 규칙

모듈 이름과 나눔은 초안이다. 담당 개발자가 근거를 들어 접점 제안(8절)으로 바꿀 수 있다. 자세한 책임과 불변식은 `docs/architecture/overview.md`.

| 계층 | 모듈 | 책임 | 트랙 |
|---|---|---|---|
| 순수 | `hbs_doc` | 무손실 TC 문서: 토큰화, Params 문법, 구조 색인, 행 ID, 편집, undo, revision, 행 단위 비교 | dev-a |
| 순수 | `hbs_catalog` | 명령 지식의 내부 모델과 검색. "알려짐 / 제공 안 됨 / 미검증" 구분 | dev-a |
| 순수 | `hbs_plan` | 실행 모델: 실행 순서, 공유 관측 창, Wait, 증거 종류, 지속 자원, Studio 검사 | dev-a |
| 순수 | `hbs_debug` | 디버그 세션 상태, breakpoint, 계획 재생 | dev-a |
| IO | `hbs_rpc` | 자식 프로세스 실행 규칙, 줄 단위 JSON-RPC, MCP 연결 | dev-a |
| IO | `hbs_hilbench` | hilbench 클라이언트. 가정한 형식은 이 안의 한 모듈에만 | dev-a |
| IO | `hbs_agent` | ACP 클라이언트, 작업공간, 변경 제안, 조회 전용 지식 통로 | dev-a |
| 모델 | `hbs_project` | 화면이 쓰는 서비스, 파일 IO, 백그라운드 작업 조율, revision 연결 | dev-a |
| UI | `hbs_ui` | 위젯 키트, 테마 | dev-b |
| UI | `hbs_shell` | 창, 도킹 영역, 패널 등록, 키맵 | dev-b |
| UI | `hbs_view_*` | 패널 하나당 하나 | dev-b (일부 dev-a) |
| 실행 파일 | `hbstudio` | 조립만 | dev-b |

리뷰어가 확인하는 규칙:

1. 순수 계층은 외부 패키지에 의존하지 않고 파일·프로세스·네트워크를 쓰지 않는다.
2. gpui를 쓰는 것은 모델·UI 계층뿐이다. 화면을 그리는 것은 UI 계층뿐이다.
3. 프로세스·네트워크 호출은 `hbs_rpc`에만 있다. hilbench의 인자·도구 이름·JSON 필드·결과 파일 형식은 `hbs_hilbench`의 한 모듈에만 있다.
4. 뷰는 다른 뷰나 IO 계층을 참조하지 않는다. `hbs_ui`는 다른 `hbs_*` 모듈을 모른다.
5. 원문이 단일 원천이다. 어떤 UTF-8 입력이든 `직렬화(해석(바이트)) == 바이트`이고, 편집은 건드린 범위 밖의 바이트를 바꾸지 않는다.

## 5. 환경

- Windows 11. 셸은 Windows PowerShell 5.1이다. `&&`, `||`, 삼항 연산자가 없다.
- `.ps1` 파일은 ASCII로만 쓴다. PowerShell 5.1은 BOM 없는 UTF-8 파일을 ANSI로 읽어서 한글이 깨지고 구문이 망가질 수 있다.
- 새 셸에서는 먼저 `.\ops\env.ps1`을 실행한다. cargo를 PATH에 넣고 툴체인이 Rust 1.98.1 MSVC인지 확인한다. 이 PC의 기본 툴체인은 GNU라서, 확인 없이 빌드하면 gpui가 없는 모듈은 틀린 툴체인으로 조용히 통과한다. 스크립트가 실패하면 고치려 하지 말고 보고한다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안을 현재 폴더로 두고만 실행한다. cargo 캐시나 체크아웃 폴더처럼 worktree 밖에서 실행하면 rustup이 그 폴더의 툴체인 파일을 따라 다른 툴체인을 내려받는다. 툴체인을 설치하거나 지우지 않는다. 그런 내려받기가 시작됐으면 멈추고, 남은 것을 보고서에 적는다.
- 이 PC는 사용자의 다른 프로그램과 여러 세션이 함께 쓰고 메모리 여유가 적다. cargo를 동시에 여러 개 돌리지 않는다. 입력 크기에 비례해 메모리를 크게 쓰는 시험이나 실행을 만들지 않는다.
- 검증은 gate 하나로 한다: `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief <지시서 경로>`. 지시서 경로를 주지 않으면 gate는 입력 단계에서 실패한다. 독립 워크스페이스로 두는 스파이크(`spikes\`)는 gate 대상이 아니고 지시서에 적힌 검증 명령을 따른다.
- 빌드 산출물은 자기 worktree의 `target\`에 둔다. `CARGO_TARGET_DIR`과 `RUSTUP_TOOLCHAIN`을 설정하지 않는다. 내려받은 것, 실행 기록, 로컬 계획 파일처럼 커밋하지 않는 생성물도 `target\` 아래에 둔다. 브랜치에만 있는 `.gitignore`로 가린 파일은 다른 작업 브랜치로 옮기면 untracked가 되어 gate에 걸린다.
- "Blocking waiting for file lock"과 gpui 첫 빌드의 긴 시간은 정상이다. 실행 중인 앱이 exe를 잡고 있으면 링크가 실패한다(LNK1104). 테스트가 띄운 프로세스는 테스트가 끝낸다.

## 6. git 규칙

- 자기 worktree 안과 자기 보고서 파일에만 쓴다. main 폴더, 다른 worktree, 남의 조율 파일을 건드리지 않는다.
- 브랜치는 지시서가 정한 `task/T###-이름`이고, 지시서가 정한 기준 커밋에서 만든다. 커밋 메시지는 `T###: 요약`.
- 턴을 끝낼 때 작업 트리는 깨끗해야 한다. 전부 커밋한다.
- 하지 않는다: `git stash`(worktree끼리 공유된다), `git gc`, `git prune`, `git worktree` 명령, push·fetch·pull, main에 커밋, 다른 브랜치 수정. 보고한 커밋은 수정 전달이 rebase를 지시한 경우에만 다시 쓴다.
- 보호 경로는 지시서가 이름을 적은 경우에만 고친다: 모든 `Cargo.toml`, `Cargo.lock`, `deny.toml`, `rust-toolchain.toml`, `.cargo/`, `tools/`, `ops/`, `AGENTS.md`, `CLAUDE.md`, `.gitattributes`, `docs/`.
- 소스 파일의 줄바꿈은 LF다. git은 아무것도 변환하지 않는다(`* -text`). 바이트가 중요한 fixture(BOM, CRLF, 혼합)는 바이트를 명시해 만들고, 그 성질을 확인하는 테스트를 둔다.

## 7. 작업 절차

1. 지시서를 끝까지 읽고 "필독"에 적힌 문서를 읽는다.
2. 구현한다. **요청 범위는 지시서의 "수정 가능 경로"다.** 그 밖을 고쳐야 하면 멈추고 보고한다. 범위 밖 변경은 내용이 좋아도 반려된다.
3. gate를 통과시킨다.
4. 커밋한다.
5. 보고서를 지시서가 정한 경로에 쓴다. 형식은 `docs/process/workflow.md`에 있다. 맨 위에 이 파일의 Instruction-Rev를 적는다.
6. 창의 마지막 줄에 `REPORT T### rN <커밋> gate=PASS|FAIL`을 출력하고 턴을 끝낸다.

- 턴 안에서 기다리거나 폴링하지 않는다. 막히면 중간 커밋을 하고, 보고서에 `status: blocked`와 질문을 적고, 턴을 끝낸다.
- 매니저에게 따로 알리려 하지 않는다. 보고서 파일과 유휴 상태가 신호다.
- 리뷰 결과는 매니저가 "수정 전달" 파일로 준다. 거기에는 결함과 실패 방식만 있다. 고치는 방법은 네가 정한다. 결함이 사실이 아니라고 판단하면 근거를 보고서에 적어 이의를 제기한다.

## 8. 설계는 네가 한다

- 지시서는 문제, 목표, 제약, 수용 기준만 준다. 타입, 시그니처, 내부 구조, 테스트 설계는 네가 정한다. 더 나은 설계를 위해 자기 경로 안의 기존 코드를 바꿔도 된다.
- 다른 모듈이 쓰는 **접점**(공개 인터페이스)은 그 모듈의 담당이 먼저 제안한다: 설명 문서, 컴파일되는 공개 표면, 상대 트랙이 쓸 fixture. 리뷰와 병합으로 확정된다. 확정된 접점은 별도 작업으로만 바꾼다.
- 남의 접점에서 바꿀 것이 있으면 직접 고치지 말고 보고서에 요청한다.
- 설계 결정과 그 이유를 보고서에 적는다. 리뷰어는 그것을 목표와 제약에 비추어 판단한다.
- 폐기한 방식을 위한 호환 분기, 중복 구현, 쓰지 않는 코드를 남기지 않는다.

## 9. 테스트 규칙

- 테스트는 동작이 깨지면 실패해야 한다.
- 문서 모델은 바이트 동일 round-trip과 편집 국소성을 속성 테스트로 확인한다.
- 실행 모델은 문서 03의 예시를 기준 테스트로 옮긴다. 기대값 옆에 문서의 절과 줄을 적는다.
- 테스트에서 hilbench, 네트워크, 장비, sleep을 쓰지 않는다.
- 테스트 밖에서 `unwrap`, `expect`, `dbg!`, `todo!`를 쓰지 않는다. `#[ignore]`로 통과시키지 않는다.

## 10. 문서 색인

| 문서 | 내용 |
|---|---|
| `docs/01~05_*.md` | hilbench 쪽 인계 문서 원본. hilbench에 관한 유일한 사실 출처. 고치지 않는다 |
| `docs/plan.md` | 2026-11-16에 승인된 계획 원본. 다른 문서의 "계획 N장"이 가리키는 파일 |
| `docs/roadmap.md` | 단계(M0~M8)와 종료 조건, 사용자에게 다시 묻는 지점 |
| `docs/spec/requirements.md` | 요구사항 전체와 수용 체크리스트 |
| `docs/spec/ux.md` | 화면 배치, 상태 표시 용어, 스타일 기준 |
| `docs/spec/glossary.md` | 용어 |
| `docs/architecture/overview.md` | 모듈 경계, 불변식, 기능별 방향 |
| `docs/architecture/quality-rules.md` | 성능, 설정, fallback 대체 방식, 테스트, Windows 규칙 |
| `docs/architecture/dependencies.md` | 허용 의존성과 요청 절차 |
| `docs/architecture/interfaces.md` | 접점 목록과 각 접점이 보장할 것 |
| `docs/interfaces/` | 접점별 설명 문서. 접점을 제안하는 개발자가 쓴다 |
| `docs/contracts/assumed-contract.md` | hilbench에 대한 가정 목록 |
| `docs/contracts/proposals/` | hilbench에 낼 제안서 |
| `docs/process/workflow.md` | 작업 수명주기, 지시서·보고서·리뷰 형식, gate |
| `docs/process/setup.md` | 이 PC의 배치와 준비 절차 |
| `docs/adr/` | 결정 기록 |
