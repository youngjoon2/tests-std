# E-1 수정 회차 1 (판정 J204)

- reviewed_commit: 359801d7d2b3b43a1ac0024c6057fcb5183f89a8
- 검토: `packages\E-1\review.md`. 결함과 실패 방식은 그 파일에 있다. 고치는 방법은 네가 정한다.

## 고칠 결함
1. **F1 [주요]** `-Handoff`로 끝나면 끝 줄 없이 끝 코드 0이라, `gate.cmd`나 `hbs-gate.exe`를 직접 돌린 호출자에게 일곱 단계가 돌지 않은 실행이 통과로 읽힌다. 기대: 넘김의 끝은 PASS의 0과 구분되는 0이 아닌 끝 코드이고 `gate.ps1`만 그것을 이어받는다. `-Handoff`는 아무 경로나 덮어쓰지 않는다(gate 저장소의 정해진 자리만, 있는 파일은 거부 등 네가 정한다). ADR 0069의 끝 코드 표는 E-4에서 주도 세션이 고친다: 바꾼 값을 보고에 적는다.
2. **F2 [주요]** catch 절 확인이 `powershell -ExecutionPolicy Bypass`로 실행 정책을 넘는다. 판정: 소유자 결정 J123(정책을 우회하는 길은 택하지 않는다)과 지시대로 `-ExecutionPolicy Bypass` 없이 `powershell.exe -NoProfile -File …`로 띄운다. 정책 때문에 돌지 못하면 까닭 있는 `FAIL [format]`이다. 자체 시험의 기대값과 문서를 맞춘다. (사람이 `gate.ps1`을 여는 명령줄의 `-ExecutionPolicy Bypass`는 이 판정과 무관하다.)
3. **F3 [경미]** `gate.ps1` 경유에서 cargo 없음, `CARGO_TARGET_DIR`·`RUSTUP_TOOLCHAIN` 설정, GNU 호스트가 `hbs_gate` 빌드에서 먼저 막혀 `ops\env.ps1` 안내 없는 REFUSED가 된다. 기대: 사람이 무엇을 할지 아는 글(옛 toolchain 문구의 안내). toolchain 단계의 구현을 두 곳에 두지 않는다.
4. **F4 [경미]** 넘김 파일에 끝 표시가 없고 `stage` 레코드를 확인하지 않는다. 온전한 파일과 그 모드의 옮긴 단계 이름이 모두 있을 때만 이어 간다.
5. **F5 [경미]** `gate.ps1`의 새 거부 길(REFUSED 3, 넘김 파일 없음, exe의 0 아닌 끝, `Read-Handoff`의 확인, 실행 전 지우기)과 `Test-ClippyConfig`의 `@tool` 처리에 자체 시험을 둔다.
6. **F6 [경미]** `tools/README.md` Self-tests 문단의 두 문장을 실제와 맞춘다(꼭대기 아닌 `-Tree` 사례를 `gate.cmd`로도 돌리거나 문장을 고침, 프로그램 찾기의 실제 차례).

## 절차
같은 worktree와 가지(`D:\hbstudio-wt\n1`, `pkg/E-1`)에 커밋을 더한다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\n1`이다.** 핵심 gate와 `tools\test-gate.ps1`을 다시 통과시키고(끝날 때까지 기다림), 보고를 「수정 회차 1」로 쓴다. 「변경 요약」 맨 앞에 결함마다 한 일을 적는다. 마지막 줄은 `REPORT E-1 <커밋> gate=PASS|FAIL`.
