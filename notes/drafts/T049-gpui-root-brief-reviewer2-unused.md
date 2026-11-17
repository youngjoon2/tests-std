# T049 gpui를 루트 워크스페이스에 넣기: UI 계층의 gate 행, R2, 라이선스 검사의 범위, 빈 창 (`hbstudio`)
- task: T049-gpui-root | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T049-gpui-root | base: main@__MAIN__ | Instruction-Rev: 10

> 초안 메모(reviewer-hbstudio-2, 2026-11-17. 지시서로 옮길 때 이 인용 블록을 지운다)
> - 기준 main에는 T042(같은 `tools\gate.ps1`의 지식 통로 행과 `test-gate.ps1` 복구)가 있어야 한다.
> - **매니저가 정할 것 셋.** 아래 본문은 각각 권고로 썼다(결정 5·6·3).
> - **A. gate의 빌드 병렬 수**(결정 5)
>   - 사실
>     - 지금 gate는 cargo에 병렬 수를 넘기지 않는다(`clippy`, `test` 모두). 그래서 cargo의 기본값, 곧 이 PC의 논리 CPU 수 16으로 돈다.
>     - `AGENTS.md` 5절의 "`-j 4`처럼 줄여 빌드한다(권고)"는 gate 안의 빌드에 닿지 않는다. gate는 인자를 받아 cargo에 넘기지 않는다.
>     - 이 작업 뒤로는 모든 worktree의 gate가 gpui를 빌드한다(결정 파일 6절). 이 PC의 여유 commit은 09:35에 8.5 GiB였고, 여러 세션이 동시에 빌드할 수 있다.
>     - S4는 63 GB 기계 조건에서 기본 병렬 수로 dev 단독 약 98초, 세 개 동시 150초를 쟀다. 메모리는 재지 않았다.
>   - (가) 권고: gate가 `clippy`와 `test`에 `-j 4`를 넘긴다. 값은 gate의 상수이고 근거를 주석에 적는다.
>     - 장점: 모든 gate가 같은 상한으로 돈다. gate 출력에 보인다.
>     - 대가: 첫 빌드가 더 길어진다. 이 작업이 시간과 메모리를 재서 보고한다(수용 기준 7).
>   - (나) `-j 2`: 메모리는 더 안전하다. 첫 빌드가 (가)보다 더 길다.
>   - (다) 지금처럼 기본값(16): 가장 빠르다. 여러 worktree가 함께 빌드하면 메모리가 모자랄 위험이 가장 크다.
>   - (라) 저장소의 `.cargo/config.toml`에 `[build] jobs = 4`: gate 밖의 cargo(개발자가 직접 돌리는 시험)에도 걸린다. 대신 보호 경로 `.cargo/`에 cargo 설정 파일이 처음 생긴다.
>   - (가)의 값이 모자라면 이 작업의 측정으로 다시 정한다.
> - **B. 회귀 스크립트(`tools\test-gate.ps1`)에 사례를 더할지**(결정 6)
>   - (가) 권고: 더한다. 넷이다: R2의 허용과 거절, UI 계층 행의 의존 방향, `hbs_view_*` 이름 묶음, 라이선스·출처 검사의 대상 필터.
>     - 대상 필터가 정책 파일에서 빠지거나 넓어지면 지금 그래프로는 아무 신호가 없다(Windows 그래프 밖의 항목만 걸리므로). 그래서 그 경우를 지키는 사례가 특히 필요하다.
>   - (나) T039·T042처럼 임시 변경으로 확인하고 보고서에만 적는다. 다음에 gate를 고치는 작업은 그 확인을 다시 해야 한다.
> - **C. 실행 파일 `hbstudio`의 허용 의존**(결정 3)
>   - (가) 권고: UI 계층 셋(`hbs_view_*`, `hbs_shell`, `hbs_ui`), 모델 계층(`hbs_project`), 순수 계층 넷. 조립하려면 모델의 서비스를 만들어 뷰에 넘겨야 한다.
>   - (나) UI 계층 셋만. 모델을 만드는 길이 뷰 안으로 들어가야 한다.
>   - 어느 쪽이든 IO 계층(`hbs_rpc`, `hbs_hilbench`, `hbs_agent`, `hbs_knowledge_mcp`)과 대역에는 의존하지 않는다.

UI 계층의 첫 작업이다(UI 나눔 `notes\drafts\UI-M1-split.md`의 U0). 이 작업이 끝나면 모든 작업의 gate가 gpui를 빌드한다.

## 문제

- 사용자 결정(2026-11-17, 결정 대기 4번 (가))으로 라이선스·출처 검사의 범위가 Windows 대상 그래프로 정해졌다([ADR 0010](../../../hbstudio/docs/adr/0010-license-check-windows-graph.md)를 main의 `docs\adr`에서 읽는다). 그 전에는 gpui를 루트 워크스페이스에 넣는 작업을 보내지 않았다(`dependencies.md` 5장).
- 지금 gate의 사정
  - 구조 검사(`tools\gate.ps1`의 `Check-Architecture`)의 R2는 모든 모듈의 gpui 의존을 거절한다.
  - 분류 표에 UI 계층의 행이 없다. 그래서 `hbs_ui`, `hbs_shell`, `hbs_view_*`, `hbstudio`라는 이름의 패키지는 "Unclassified workspace module"로 거절된다(`overview.md` 5장 보충).
  - 정책 파일(`deny.toml`)에는 대상 필터가 없어 lock 전체의 그래프를 본다. 그대로 gpui를 넣으면 MPL-2.0 3개와 허용되지 않은 git 출처 넷 때문에 gate가 실패한다. 모두 Windows 그래프 밖이다(S5 4절).
- ADR 0010 결정 4: 정책 파일을 이 범위로 바꾸는 일은 gpui를 루트에 넣는 작업에서 하고, 그 작업이 이 범위의 그래프를 실제 빌드의 그래프와 대조한다.
- 매니저 결정(결정 파일 6절): gate는 gpui가 들어온 뒤에도 모든 작업에서 워크스페이스 전체를 빌드하고 시험한다. UI 계층의 gate 행은 이 작업에서 한꺼번에 넣는다.

쓸 수 있는 것
- **S1(T002, 리뷰 PASS)**(`D:\hbstudio-wt\coord\tasks\T002-gpui-spike\report-r1.md`)
  - Zed v1.28.1 태그의 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`에 고정한 gpui와 gpui_platform으로, Rust 1.98.1 MSVC의 dev와 release 빌드가 됐다.
  - 최소 창은 직접 의존 둘로 충분했다.
  - 고정 커밋의 루트 `[patch.crates-io]` 14건 가운데 하나도 옮기지 않고 빌드와 창 표시가 됐다. 그 가운데 `async-task`는 crates.io의 4.7.1이 들어갔다. fork와 실행 의미가 같은지는 확인하지 않았다.
  - 창을 닫았을 때 프로세스가 정상으로 끝나는지는 검증하지 못했다.
- **S4**(`s4-build.md`): dev 단독 약 98초, release 약 113초, 한 줄 수정 4~5초, release exe 9.93 MiB, 세 개 동시 빌드는 1.5~1.9배.
- **S5**(`s5-licenses.md`): Windows 대상 normal·build 그래프는 외부 272개, 목록 밖 0건, GPL 계열 0건, git 출처는 Zed 하나(14개). 정책에 Windows 대상 필터를 더하면 `licenses ok, sources ok`.
- **허용 크레이트와 출처**(`dependencies.md` 1장 gpui·gpui_platform 행, 6장의 Zed 출처)

## 목표

1. gpui와 gpui_platform이 고정 커밋으로 루트 워크스페이스의 의존이 된다.
2. 빈 창 하나를 띄우는 실행 파일 `hbstudio`가 생긴다. 조립만 한다(`AGENTS.md` 4절).
3. gate의 구조 검사가 UI 계층의 행을 가지고, R2가 "gpui는 모델·UI 계층만"이 된다.
4. gate의 라이선스·출처 검사가 Windows 대상 그래프만 보고, 그 그래프가 실제 빌드의 그래프와 맞는다는 것을 보인다.
5. gate가 gpui를 빌드하는 비용(시간과 메모리)을 재서 보고한다. 빌드 병렬 수는 결정 5다.
6. 문서(`dependencies.md`, `overview.md` 5장)가 gate와 같은 뜻이 된다.

## 매니저 결정

1. **고정 커밋**은 `dependencies.md` 1장의 것(`e8bc16acee5ae1937600d571d441c4b5d7b0d288`)이다. 직접 의존은 gpui와 gpui_platform 둘이다. 이 둘의 쓸 수 있는 곳은 `dependencies.md` 1장대로다(gpui는 모델·UI 계층, gpui_platform은 UI 계층).
   - patch는 S1처럼 복제하지 않고 시작한다. 빌드나 창 표시에 patch가 필요하면 멈추고 보고한다.
   - `dependencies.md` 1장 밖의 크레이트를 직접 의존으로 더하지 않는다.
2. **UI 계층의 행**(`overview.md` 4·5장)
   - `hbs_ui`: 다른 `hbs_*` 모듈에 의존하지 않는다.
   - `hbs_shell`: `hbs_ui`만. 특정 패널이나 도메인 타입을 참조하지 않는다.
   - `hbs_view_*`(이름이 `hbs_view_`로 시작하는 모든 패키지): `hbs_project`, 순수 계층 넷, `hbs_ui`, `hbs_shell`. 다른 뷰와 IO 계층에는 의존하지 않는다(R4).
   - `hbstudio`: 결정 3.
   - 행을 넣는 것은 지금의 필요가 아니라 방향 규칙이다(T039 결정 1과 같다). 이 작업은 `hbs_ui`, `hbs_shell`, 뷰 패키지를 만들지 않는다.
3. **`hbstudio`의 허용 의존**은 UI 계층 셋, `hbs_project`, 순수 계층 넷이다(초안 메모 C). IO 계층과 대역에는 의존하지 않는다.
4. **R2를 켠다.** gpui 계열(이름이 `gpui`이거나 `gpui_`로 시작하는 외부 패키지)의 의존은 모델 계층(`hbs_project`)과 UI 계층 행에만 허용한다. 순수·IO 계층, 지식 통로(`hbs_knowledge_mcp`), 개발 전용 대역에서는 지금처럼 거절한다.
5. **gate의 빌드 병렬 수.** gate가 `clippy`와 `test`에 `-j 4`를 넘긴다. 값은 gate의 상수이고 근거(`AGENTS.md` 5절, 이 작업의 측정)를 주석에 적는다(초안 메모 A).
6. **회귀 스크립트에 사례를 더한다**(초안 메모 B). R2의 허용과 거절, UI 계층 행의 의존 방향, `hbs_view_*` 이름 묶음, 대상 필터.
7. **라이선스·출처 검사의 범위**는 Windows 대상(`x86_64-pc-windows-msvc`)의 그래프다(ADR 0010). 허용 목록과 SPDX 대응, 허용 출처, dev·build 의존을 함께 보는 것은 그대로다.
8. **창.**
   - 시험은 창을 띄우지 않는다.
   - 창을 띄우는 확인은 이 지시서가 요구한 자기 실행 파일(`hbstudio`)을 한 번 띄우고 자기 PID로 끝내는 것까지다.
   - 화면이나 창의 내용과 상태를 읽는 도구를 쓰지 않는다(`AGENTS.md` 3절. S1 때와 달리 지금은 금지다). 눈으로 봐야 하는 것은 "사용자 확인 필요"로 보고한다.
9. **담당과 리뷰.** 담당은 dev-b다. 리뷰는 reviewer-hbstudio-1이 gate와 정책 파일을 고치는 작업의 절차(main의 사본과 후보 커밋의 사본 둘)로 한다.

## 필독

- `AGENTS.md` (Instruction-Rev 10. 3절의 창과 입력의 금지, 4절의 표와 규칙 1~7, 5절의 메모리와 `-j`, 6절의 보호 경로)
- `D:\hbstudio-wt\coord\notes\manager-decisions-M5-M7.md` 6절
- `D:\hbstudio-wt\coord\notes\drafts\UI-M1-split.md`의 U0 행과 3절
- `D:\hbstudio-wt\coord\tasks\T002-gpui-spike\report-r1.md`(S1), `s4-build.md`, `s5-licenses.md`
- `docs\adr\0010-license-check-windows-graph.md`
- `docs\architecture\dependencies.md` 1·5·6장
- `docs\architecture\overview.md` 4·5장
- `docs\architecture\quality-rules.md` LC-1~LC-5, ST-4, TS-6·TS-11·TS-12
- `docs\process\workflow.md` 7절(gate의 호출과 인자)
- `tools\gate.ps1`(`Check-Architecture`, `Check-DependencyPolicy`, cargo를 부르는 단계), `tools\test-gate.ps1`, `deny.toml`
- `D:\hbstudio-wt\coord\tasks\T039-gate-project-row\brief.md`와 `review-r1.md`(같은 곳을 고친 작업. 임시 변경으로 확인하는 방법)

## 제약

### 수정 가능 경로
- Cargo.toml
- Cargo.lock
- deny.toml
- tools/gate.ps1
- tools/test-gate.ps1
- crates/hbstudio/**
- docs/architecture/dependencies.md
- docs/architecture/overview.md

### 이번에 허용하는 보호 경로
- Cargo.toml (워크스페이스 members에 crates/hbstudio, workspace.dependencies에 gpui와 gpui_platform의 고정 커밋)
- Cargo.lock (gpui 그래프와 hbstudio)
- crates/hbstudio/Cargo.toml (새 매니페스트. gpui, gpui_platform, 결정 3의 워크스페이스 의존만)
- deny.toml (Windows 대상 필터와 그 주석. 허용 목록과 출처는 그대로)
- tools/gate.ps1 (UI 계층의 분류 행과 `hbs_view_` 이름 묶음, R2, 결정 5의 병렬 수와 그 주석)
- tools/test-gate.ps1 (결정 6의 사례)
- docs/architecture/dependencies.md (1장 gpui·gpui_platform 행의 상태, 5장의 gate 정책 문장)
- docs/architecture/overview.md (5장의 gpui와 UI 계층 분류에 관한 보충)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 없음(위젯 키트와 셸의 접점은 U1·U2)

### 승인된 의존성 변경
- 워크스페이스 의존에 gpui와 gpui_platform(git, 결정 1의 커밋). 실행 파일 `hbstudio`의 일반 의존으로 쓴다.
- 그 밖의 외부 크레이트는 더하지 않는다. `log`, `anyhow`는 허용 목록에 있지만 이 작업에 필요하면 이유를 보고서에 적고 쓴다.

### 범위 밖
- `hbs_ui`, `hbs_shell`, 뷰 패키지, `hbs_project`를 만들거나 고치는 일
- 창의 모양(제목 표시줄, 테마, 글꼴), 설정, 패널
- 화면 캡처 자동화, 창 상태를 읽는 도구
- gate의 다른 단계(형식, 경로)와, 결정 2·3·4에 적지 않은 모듈의 허용 목록
- `AGENTS.md`의 표와 규칙(매니저가 고친다. 이 작업 뒤 어긋나는 문장을 찾으면 보고서에 적는다)

### 그 밖의 제약
- **`hbstudio`는 조립만 한다.** 명령줄 인자, 환경 변수, 설정 파일을 읽지 않는다(ST-4). 빈 창 하나와 앱의 정상 종료 연결이 전부다. 창을 만들었다는 사실을 프로그램 안에서 남기는 방법(예: 표준 오류의 한 줄)은 네가 정한다. 그 기록이 화면을 읽는 일을 대신한다.
- **gpui 예제 코드**(Apache-2.0)를 고쳐 쓰면 LC-3대로 출처(저장소, 커밋, 파일 경로, 라이선스)를 파일 머리 주석과 보고서에 적는다. GPL인 Zed 크레이트(LC-2)를 열거나 옮기지 않는다.
- **창을 띄우는 확인**(결정 8)
  - 한 번만 띄우고 바로 자기 PID로 끝낸다. 창이 사용자의 입력 포커스를 가져갈 수 있기 때문이다.
  - 창에 키나 마우스 입력을 보내지 않고, 창을 활성화하거나 닫는 단축키를 보내지 않는다.
  - 다른 프로세스의 창을 열거하지 않는다.
- **임시 변경**(수용 기준 3·4·5의 확인)은 커밋하지 않는다. 대상은 임시 패키지, 루트 `Cargo.toml`의 members, 그에 따른 `Cargo.lock`, 정책 파일의 임시 사본이다. 끝나면 되돌리고 worktree가 깨끗해야 한다. `git stash`는 쓰지 않는다.
- 임시 변경이 외부 패키지를 새로 내려받지 않게 한다. 다른 대상 전용의 의존을 시험하려면 이미 lock에 있는 크레이트나 `target\` 아래의 가짜 경로 크레이트를 쓴다(`test-gate.ps1`의 fixture와 같은 방식).
- **메모리.** 이 PC는 여러 세션이 함께 쓰고 여유가 적다. cargo는 한 번에 하나다. 빌드는 결정 5의 병렬 수로 한다. 측정 전에 여유 commit을 적고, 8 GiB보다 적으면 측정을 미루고 그 사실을 적는다.
- gate와 시험은 PowerShell 도구에서 직접 돌린다. cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다.
- `.ps1` 파일은 ASCII이고 줄바꿈은 LF다(`AGENTS.md` 5절, 6절).

## 수용 기준

1. 루트 워크스페이스가 gpui와 gpui_platform을 결정 1의 커밋으로 가진다. `Cargo.lock`의 Zed 출처 패키지가 모두 그 커밋이다. `[patch]` 표가 없다.
2. `hbstudio` 실행 파일이 dev와 release로 빌드된다. release exe의 크기를 보고서에 적는다.
3. **구조 검사**(이 브랜치의 gate). 실제 임시 변경으로 하나씩 보이고, 거절은 메시지가 어긴 규칙을 가리킨다.
   1. 통과: `hbs_ui`·`hbs_shell`·`hbs_view_` 이름의 임시 패키지가 결정 2의 의존과 gpui를 가진다. `hbstudio`가 결정 3의 의존과 gpui, gpui_platform을 가진다. `hbs_project`가 gpui를 가진다.
   2. 거절(의존 방향): `hbs_ui`가 다른 `hbs_*`에 의존함. `hbs_shell`이 `hbs_ui` 밖에 의존함. 뷰가 다른 뷰나 IO 계층에 의존함. `hbstudio`가 IO 계층에 의존함. 모델·IO·순수 계층이 UI 계층에 의존함.
   3. 거절(R2): 순수 계층, IO 계층, `hbs_knowledge_mcp`가 gpui를 가짐.
   4. 거절(개발 전용 규칙): 대역이 gpui를 가짐(규칙 4), UI 계층 패키지가 대역에 의존함(규칙 3).
4. **라이선스·출처 검사**(이 브랜치의 gate)
   1. 결정 1의 트리가 통과한다.
   2. 다른 대상(예: macOS) 전용 의존으로만 들어온 목록 밖 라이선스와 허용되지 않은 git 출처는 통과한다. 같은 것이 Windows 대상의 의존으로 들어오면 거절된다. 실제 임시 변경으로 보인다.
5. **그래프의 대조**(ADR 0010 결정 4). gate의 검사가 보는 Windows 그래프의 패키지 집합과 실제 빌드가 컴파일하는 패키지 집합(예: `hbstudio`의 dev 빌드의 `Compiling` 줄)을 대조해, 수와 차이를 보고서에 적는다. 차이가 있으면 그 패키지와 이유를 적는다. S5의 272개와도 견준다.
6. **회귀 스크립트**(결정 6). `tools\test-gate.ps1`이 이 브랜치의 트리에서 끝까지 돌고, 새 사례를 포함해 모든 사례가 뜻한 결과를 낸다. 사례 이름과 결과의 목록을 붙인다. 끝난 뒤 `git status --porcelain`이 비어 있다.
7. **gate의 비용.** 결정 5의 병렬 수로 이 브랜치의 gate를 두 번 돌린다(첫 번째는 빈 `target\`에서, 두 번째는 그 뒤 바로).
   - 각각의 시간
   - 그동안 gate가 띄운 자기 프로세스 트리의 최대 commit 메모리. 표본으로 재고 방법을 적는다. 다른 프로세스는 재지 않는다.
   - 시작 전과 끝난 뒤의 여유 commit
   - `target\` 폴더의 크기
8. **창**(결정 8). `hbstudio`를 한 번 띄워 프로세스가 창을 만든 기록(프로그램 안의 기록)을 남기고, 끝내기 전까지 살아 있는 것을 보이고, 자기 PID로 끝낸다. 끝낸 뒤 자기 worktree 아래 실행 파일인 프로세스가 0개다. 사용자 확인 필요 목록을 적는다. 적어도 다음이다.
   - 빈 창이 하나 뜬다
   - 콘솔 창이 함께 뜨지 않는다
   - 창의 닫기 단추로 닫으면 프로세스가 끝난다(S1에서 검증하지 못한 것)
   - 다른 폴더로 복사한 release exe도 같다
9. 워크스페이스의 기존 시험이 모두 통과한다. 시험은 창을 띄우지 않는다.
10. `hbstudio`는 명령줄 인자, 환경 변수, 설정 파일을 읽지 않는다. 리뷰어가 검색으로 확인한다.
11. `dependencies.md` 1장의 gpui·gpui_platform 행이 "도입됨"과 그 쓰임이 되고, 5장의 gate 정책 문장이 실제 정책 파일과 같다. `overview.md` 5장의 보충이 gate와 같은 뜻이다(R2가 모델·UI에 열림, UI 계층의 행, `hbs_view_*` 묶음). 그 밖의 장은 그대로다.
12. 커밋된 변경은 수정 가능 경로 안이다. gate가 통과한다.

## 추측 금지

- hilbench에 관한 내용은 없다.
- gpui의 동작(창의 수명, 종료, DPI)은 실제 빌드와 실행으로 확인한 것만 적는다. 눈으로 봐야 하는 것은 확인했다고 적지 않는다.
- Cargo와 cargo-deny의 대상 필터 동작은 이 PC의 실제 출력으로 확인하고 그 발췌를 붙인다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T049-gpui-root\report-r1.md (형식: docs\process\workflow.md 5.2. 맨 위의 Instruction-Rev는 지금 `AGENTS.md`의 번호)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T049-gpui-root\brief.md`
- 보고서에 적을 것
  - 수용 기준 3·4의 임시 변경, 명령, gate 출력의 해당 줄, `cargo metadata`의 `dep_kinds` 발췌, 되돌린 뒤의 `git status`
  - 수용 기준 5의 대조와 7의 측정
  - 사용자 확인 필요 목록
  - gpui 예제를 고쳐 썼으면 그 출처
  - 네 세션의 실행 맥락
- 창의 마지막 줄: `REPORT T049 r1 <커밋> gate=PASS|FAIL`
