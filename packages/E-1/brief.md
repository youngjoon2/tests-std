# E-1 네이티브 gate로 옮기기 1: inputs, toolchain, paths, format (구현 에이전트, n1)

- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/E-1`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\n1`이다.**
- **원천.** ADR 0069, `tools/README.md`의 단계 표와 「Where each stage runs」, `packages\DRAFT\DRAFT-REV.md` 8절, E-C 보고(`packages\E-C\report.md`)의 「E-1~E-4 수용 기준 초안」, 판정 J200(1~5).
- **이 꾸러미가 하는 일.** `inputs`(인자, 범위 파일, git 확인, `-Tree`가 작업 트리의 꼭대기인지), `toolchain`, `paths`, `format`을 `hbs-gate.exe`로 옮긴다.
  - 옮긴 단계는 `gate.ps1`에서 지우고 그 자리에서 `hbs-gate.exe`를 부른다. 어느 커밋에서도 한 단계의 구현은 한 곳이다(`Read-ScopeFile` 등은 없어진다).
  - 남은 `gate.ps1` 단계가 쓰는 값(범위, 바뀐 경로 등)은 `hbs-gate.exe`가 `target\` 아래 넘김 파일로 쓰고 `gate.ps1`이 읽는다(J200의 2). 넘김 파일의 꼴을 `tools/README.md`에 적는다.
  - `format`의 catch 절 확인(PowerShell 파서)은 `hbs-gate.exe`가 `powershell.exe -NoProfile -File tools\lib\<확인>.ps1`을 argv로 띄운다. 바뀐 `.ps1`이 없으면 해당 없음, 돌릴 수 없으면 까닭 있는 FAIL(J200의 3).
  - base는 소문자 40자리만 받는다(문서대로, J200의 4).
  - `hbs_gate`가 프로세스(git, cargo, rustup, rustfmt, powershell)를 띄우게 되므로 계층 정책·clippy 설정(`crates/hbs_gate/clippy.toml`, `Test-ClippyConfig`의 `@tool` 처리)을 맞춘다.
  - `docs/process/setup.md`에 공용 PC의 CPU 부하 시험 규칙(판정 J122: Idle 우선순위, burner 8개 이하, 한 번 10분 이하)을 옮겨 적는다(DOC-REV가 범위 밖이라 남긴 것, J201).
  - `tools\gate.cmd`의 INCOMPLETE 줄에는 옮기지 않은 일곱(links 이후)만 남는다.
- **수용 기준.**
  1. 지금 자체 시험이 잡는 이 네 단계의 결함 사례(범위 파일 오류, 인자, GNU 호스트, 툴체인, paths, format)가 `gate.ps1` 경유와 `gate.cmd` 경유 양쪽에서 같은 단계 이름과 이유의 FAIL 줄을 낸다. Rust 단위 시험도 있다.
  2. `gate.ps1 -Mode core/full`의 끝 줄과 동작은 사람이 보기에 그대로다(단계 이름, PASS 줄).
  3. `tools\gate.cmd`가 `cmd.exe`에서 네 단계를 돌고 `[gate] INCOMPLETE (not run here: links, vendor, layers, scans, dependencies, clippy, tests)`와 0이 아닌 끝 코드로 끝난다(PowerShell을 띄우지 않음을 덫으로 확인, 단 바뀐 `.ps1`이 있는 catch 확인 사례는 예외로 따로 시험).
  4. 핵심 gate PASS, `tools\test-gate.ps1` PASS.
- **별도 검토.** gate는 병합의 신뢰 근거다(J200의 5): Fable 검토를 받는다. 볼 곳을 「리드에게 요청」에 적는다.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT E-1 <커밋> gate=PASS|FAIL`. gate와 자체 시험은 끝날 때까지 기다린 뒤 보고한다.
