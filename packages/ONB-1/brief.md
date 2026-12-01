# ONB-1 준비와 빌드의 진입 (구현 에이전트, n1)

- 공통 `D:\hbstudio-wt\coord\packages\ONB\common.md`를 먼저 읽는다. worktree `D:\hbstudio-wt\n1`, 가지 `pkg/ONB-1`.

## 문제와 목표

1. **IMP-001 버전 관리 없는 소스 묶음.** `.git`이 없는 트리(압축 파일로 받은 소스)에서도 세 가지가 된다:
   - 준비 확인(`ops\setup.cmd`, `ops\env.ps1`·`ops\env.cmd`)
   - 빌드와 시험(`tools\cargo.ps1`·`tools\cargo.cmd`)
   - 앱 실행 폴더(`ops\build-app.*`)

   git과 훅의 점검은 저장소일 때만 한다. 저장소가 아니면 그 사실을 한 줄로 알리고 넘어간다. 그 밖의 확인(툴체인, MSVC·SDK)은 그대로 거부할 것을 거부한다.
2. **IMP-002 툴체인 호스트.** 기본 툴체인이 GNU인 PC에서도 프로젝트 선언만으로 1.98.1 MSVC가 골라진다. 폴더마다 `rustup override`를 손으로 걸 필요가 없다.
   - 잘못된 툴체인으로 조용히 빌드되지 않게 하는 확인은 남긴다.
   - rustup이 그 선언을 어떻게 다루는지 확인하고 근거를 적는다. 확인하는 데 툴체인을 설치하거나 지우지 않는다.
3. **IMP-012 운영 규칙과 일반 빌드의 분리.**
   - **어떤 폴더 이름·가지라도 된다.** 클론에서 빌드, 시험, 로컬 커밋이 된다. 커밋 훅은 여러 worktree 운영 배치에서만 걸린다. 그 배치를 무엇으로 알아보는지 정하고 적는다.
   - **일반 빌드의 병렬도.** 일반 사용자의 `cargo build`는 PC에 맞는 cargo 기본 병렬도로 돈다(`.cargo\config.toml`의 `jobs`). 이 PC의 운영 규칙(`tools\cargo.ps1`의 `-j 2`와 빌드 자리, 디스크 문턱)은 그대로다.
   - `.cargo\config.toml`의 글은 `tools\vendor.ps1`이 짓고 gate가 본다. 함께 고친다.
4. **IMP-010의 진단.**
   - `ops\setup.cmd`(확인만)가 이 PC의 PowerShell 실행 정책(그룹 정책 포함)을 읽어 알린다. 무엇이 되고 무엇이 안 되는지 한 줄씩이다: `.ps1` 진입점, gate, cmd 길.
   - AllSigned 정책이면 「이 PC에서는 빌드·시험·실행은 cmd 길로 되고, gate는 다른 PC에서」라고 알린다(J112의 E).
   - 바꾸지 않는다. 확인만이다.
5. **문서.**
   - `docs\process\setup.md`: 사용자 유형별 진입. 일반 클론과 압축 묶음, 이 PC의 운영 배치.
   - `tools\README.md`, 뿌리 `README.md`·`README.ko.md`의 빌드 절
   - `AGENTS.md` 6절: 운영 배치의 규칙은 그대로라는 한 줄. 판은 올리지 않는다.

## 수용 기준

1. 위 1~4마다 자체 시험이 있다.
   - 1의 fixture: `.git` 없는 트리
   - 3의 fixture: 다른 폴더 이름의 저장소, 운영 배치
   - 4의 fixture: 정책 값 주입. 레지스트리를 쓰지 않는다.
2. 이 PC의 꾸러미 절차(`ops\worktree.ps1`, 훅, 빌드 자리, `-j 2`)는 그대로 돈다. 자체 시험이 이것도 본다.
3. 핵심 gate PASS, 자체 시험 PASS.

## 범위 밖
- `ops\build-app.*`의 새 선택지, ZIP, 디버거 팩은 ONB-2의 몫이다. 이 꾸러미는 1번(git 없는 트리)에 필요한 만큼만 `build-app`을 고친다.