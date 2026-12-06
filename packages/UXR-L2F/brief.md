# UXR-L2F hbs_driver_std 시험의 옛 원문 표지 (Opus, n1)

- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/UXR-L2F`, base main `fb782d0a2c12ee0a78330dd3f3cbcf3e7d8bf6df`.
- **보고.** 마지막 메시지에 `AGENTS.md` 8절 형식으로 낸다. 마지막 줄 `REPORT UXR-L2F <커밋> gate=PASS|FAIL`.

## 문제

main `fb782d0a2c12ee0a78330dd3f3cbcf3e7d8bf6df`(UXR-L2 병합)의 전체 gate가 `hbs_driver_std`의 `load::tests::a_manifest_the_driver_cannot_read_is_said_in_words`에서 실패한다. 시험은 `manifest read: {경로} · OS message: `로 시작하기를 기대하는데, UXR-L2가 원문 표지를 고정 어휘의 `OS raw text`로 모았으므로(ADR 0070 B.2, `ux.md` 3절) 실제 글은 `… · OS raw text: …`다. `hbs_driver_std`는 UXR-L2의 범위 밖이라 그 gate에서 돌지 않았다.

## 목표와 수용 기준

1. 그 시험이 새 표지를 기대한다. 표지를 글자로 치지 말고 선언(`hbs_schema`의 원문 표지)에서 읽을 수 있으면 그렇게 한다.
2. 작업공간 전체에서 옛 표지 꼴(`OS message`, `Engine detail`, `엔진 세부 원문`, `Reader message`, `Raw identity`, `parser message`, `Transport message`)을 기대하는 시험이 더 있는지 찾는다. 범위 안이면 고치고, 범위 밖(`hbs_assist` 등)이면 보고에 적는다.
3. `.\tools\cargo.ps1 test -p hbs_driver_std --all-features` 통과, 핵심 gate PASS:
   `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\UXR-L2F\scope.txt`
