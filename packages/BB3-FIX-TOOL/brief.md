# BB3-FIX-TOOL 도구 (구현 에이전트, n4)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\BB3-FIX\common.md`를 끝까지 읽는다.
- **worktree.** `D:\hbstudio-wt\n4`, 가지 `pkg/BB3-FIX-TOOL`, base는 `scope.txt`의 `base`다.
- **원천.** 결함의 실패 방식은 `D:\hbstudio-wt\coord\packages\BB3-FN\review.md`의 F17~F19에 있다. 먼저 읽는다.
- **병합.** gate와 그 자체 시험을 고치므로 이 물결의 마지막에 병합한다.

## 고칠 것

1. **FN-F17.** `tools/third-party.ps1`은 대소문자만 다른 파일 이름을 같은 파일로 보고 넘기지 않는다. 그런 파일이 있으면 원인이 보이는 실패로 끝난다. 자체 시험(`tools/test-gate.ps1`)이 그 경우를 본다.
2. **FN-F18.** `tools/README.md` 913~915행의 「Both run offline」과 `tools/gate.ps1`의 `cargo metadata` 호출이 같은 사실을 말한다.
   - 둘 중 무엇을 고칠지는 네가 정한다.
   - 다만 gate가 바깥 네트워크에 닿는 새 길을 만들지 않는다.
3. **FN-F19.** `ops/build-app.cmd`와 `ops/build-app.ps1`이 빈 인자(`""`)를 같게 다룬다. 둘 다 인자가 있는 것으로 보고 2로 거부한다. 자체 시험이 두 입구를 본다.
   - 자체 시험은 `cmd.exe`로 `.cmd`를 실행한다(ADR 0044). 그 밖의 실행에서는 `.cmd`를 돌리지 않는다.

## 수용 기준

1. 항목마다 고침과 자체 시험이 있다.
2. 핵심 gate PASS. 자체 시험을 포함한다.

## 보고

공통의 「보고」대로 한다. 마지막 줄은 `REPORT BB3-FIX-TOOL <커밋> gate=PASS|FAIL`이다.
