# ONB-1 보고
- rev: 22 | package: ONB-1 | status: done
- branch: pkg/ONB-1 | commit: 12016f89f99830d4030d9edfbac0bdf7370137b0 | gate: PASS

> 주도 세션이 옮김(줄임): 에이전트의 마지막 메시지 본문이다.

## 변경 요약
- **IMP-002 툴체인 호스트.**
  - `rust-toolchain.toml`의 channel을 `"1.98.1-x86_64-pc-windows-msvc"`로 바꿨다(호스트까지 적은 이름).
  - `ops\env.ps1`·`ops\env.cmd`는 override 확인을 뺐다. rustc를 띄우기 전에 차례로 본다:
    1. cargo·rustup이 있는가
    2. `CARGO_TARGET_DIR`·`RUSTUP_TOOLCHAIN`이 비어 있는가
    3. 현재 폴더가 트리 안인가
    4. `rustup toolchain list`에 고정 툴체인이 있는가(cargo bin 폴더에서)
    5. `rustup show active-toolchain`이 고정 툴체인을 고르는가(`RUSTUP_AUTO_INSTALL=0`)
  - `rustc -vV` 확인은 그대로다.
- **IMP-012 운영 배치와 일반 빌드의 분리.**
  - 운영 배치는 git 공통 폴더로 알아본다. 조건: 그 폴더가 `.git`이고, 그것을 가진 폴더 이름이 `hbstudio`이고, 곁에 `hbstudio-wt`가 있다. 대소문자는 가리지 않는다.
  - 커밋 훅: 배치 밖에서는 아무것도 찍지 않고 모두 통과시킨다.
  - `tools\cargo.ps1`·`.cmd`:
    - 배치 안: 빌드 자리, `-j 2`, 30 GB 문턱을 건다.
    - 배치 밖: 한 줄을 찍고 cargo를 인자 그대로 돌린다. 남는 거부는 넷이다: 인자 없음, `+툴체인`, `CARGO_TARGET_DIR`, `RUSTUP_TOOLCHAIN`.
  - `.cargo\config.toml`과 그 글을 짓는 `Format-VendorConfig`에서 `[build] jobs = 2`를 뺐다.
- **IMP-001 `.git` 없는 트리.**
  - `ops\setup.cmd`는 저장소일 때만 git·설정·훅을 본다. 저장소가 아니면 `info git: this tree is not a git repository …` 한 줄이다.
  - 훅의 점검과 설치는 운영 배치에서만 한다.
  - env·cargo·build-app은 git 없이 돈다.
- **setup.cmd의 그 밖의 변경.**
  - `override` 항목을 `active toolchain`으로 바꿨다. apply는 override를 걸지 않는다.
  - `RUSTUP_AUTO_INSTALL=0`으로 돈다.
- **IMP-010 실행 정책 진단.**
  - `reg.exe query`로 MachinePolicy, UserPolicy, CurrentUser, LocalMachine을 읽는다(읽기만).
  - `info` 줄 넷을 찍는다: 값, `.ps1 entry points`, `gate`, `cmd path`.
  - AllSigned나 Restricted 그룹 정책이면 「On this PC build, test and run go by the cmd path; run the gate on another PC」다.
- **`ops\worktree.ps1`.** channel을 자기 트리의 `rust-toolchain.toml`에서 읽어 override로 건다. 호스트 없는 꼴이면 거부한다.
- **문서.**
  - `setup.md`: 0절 「어디서 시작하는가」를 새로 썼고, 4·5·6·7·10·11·12절을 고쳤다.
  - `tools\README.md`, 뿌리 README 두 언어, `AGENTS.md` 6절 한 줄(판은 그대로).

## 수용 기준별 근거
1. **1~4의 자체 시험.**
   - 1(`.git` 없는 트리): `setup-cmd-bundle-*`, `cargo-*-bundle-*`, `env-*-bundle-real-toolchain`, `build-app-*-bundle-without-git`
   - 2(툴체인): `toolchain-file-*`, `env-*` 셸마다 열둘, `setup-cmd-active-toolchain-other`, `worktree-channel-without-host-refused`
   - 3(배치 분리): `hook-clone-*`, `cargo-*-clone-*`, `setup-cmd-clone-*`, `cargo-config-sets-no-jobs`
   - 4(실행 정책): `setup-cmd-policy-*` 열(reg 대역), `setup-cmd-policy-real-registry`
2. **운영 배치는 그대로.** cmd fixture를 운영 배치 꼴로 옮겼고, 기존 시험이 그대로 통과한다. `this-repository-arrangement-as-the-scripts-tell-it`도 통과한다.
3. **gate.** 핵심 gate PASS, 자체 시험 `[test-gate] PASS (553 passed, 0 failed)`.

## 설계 결정과 이유
- **운영 배치를 알아보는 법.** `git clone`의 기본 폴더 이름이 `hbstudio`라서 이름만으로는 모자란다. 그래서 곁의 `hbstudio-wt`도 요구한다.
- **배치 밖의 cargo.** 인자 그대로 돈다. `TokenNative.cs`의 도우미가 빌드 자리 폴더를 git으로만 찾기 때문이다. gate와 자체 시험은 어디서나 빌드 자리와 `-j 2`를 쓴다.
- **override는 차선에만 남긴다.** `D:\hbstudio`의 override는 건드리지 않았다.
- **rustup의 근거(1.29.3, fixture에서 확인).**
  - 호스트가 든 channel이면 그것을 고른다.
  - `"1.98.1"`이면 이 PC의 기본 GNU를 고른다.
  - 설치되지 않은 이름이면 `error: target tuple in channel name`으로 멈춘다(네트워크 없음).
- **실행 정책의 차례.** 그룹 정책 → CurrentUser → LocalMachine → 기본값 Restricted. gate는 `-ExecutionPolicy Bypass`를 넘기므로, 그 앞에 오는 것은 그룹 정책뿐이다.
- **`.cmd`의 PowerShell 정적 규칙.** 이름을 적는 것은 허락하고 띄우는 것만 막도록 고쳤다(`cmd-scripts-powershell-rule`).

## gate 출력
```
[gate] Note: workspace-wide files changed (.cargo/config.toml, rust-toolchain.toml); core mode still checks only the selection; the full gate covers the rest
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **비 ASCII 경로.** cmd 쪽은 git과 rustup의 답을 콘솔 코드 페이지로 읽는다. 그래서 비 ASCII 경로에서는 운영 배치를 알아보지 못할 수 있다(setup.md 11절에 적음).
- **확인하지 못한 것.**
  - `rustup toolchain install`의 동작(설치 명령이라 권한 분류기가 막음)
  - `RUSTUP_AUTO_INSTALL=0`의 실제 효과
- **`.git` 없는 트리.** gate와 자체 시험은 돌지 않는다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `code-map/README.md` 34·38행
- `runtime.md` 445행
- `functional-spec.md` 1385행
- `handover.md` 307행과 ONB-1 상태
- ADR 0044 6항의 보충 기록
- `AGENTS.md` 13절

## 리드에게 요청
- **훅.** 병합한 뒤 `D:\hbstudio`에서 `ops\worktree.ps1 -Action Hook`으로 훅을 다시 설치한다.
- **전체 gate.** 전역 파일이 바뀌었다. 병합할 때 전체 gate를 돌린다.
- **ONB-2와 겹치는 곳.** `tools\test-gate.ps1`의 fixture 이름(`repo` → `hbstudio`, `hbstudio-wt`), `Get-Calls`의 칸, `Get-BuildCallProblems`의 `$Head`, rustup 대역의 답, `ops\build-app.*` 머리 주석, setup.md 6절, README.
- **override.** `D:\hbstudio`의 rustup override를 남길지 정한다.

REPORT ONB-1 12016f89f99830d4030d9edfbac0bdf7370137b0 gate=PASS