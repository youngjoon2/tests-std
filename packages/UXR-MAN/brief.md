# UXR-MAN 설명서를 앱 폴더에 싣기 (Opus, n1)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\UXR-W\common.md`와 `D:\hbstudio-wt\coord\packages\UXR-W\judgment.md`의 UXR-FLOW 판정 2를 읽는다.
- **worktree.** `D:\hbstudio-wt\n1`, 가지 `pkg/UXR-MAN`, base main `3145b770f8ddc23c4b2de24f02904ca314f71ad7`.
- **같은 때.** UXR-L2(g1)가 화면 크레이트를 고치고 있다. 범위는 겹치지 않는다.

## 문제

UXR-FLOW가 도움말 메뉴에 「설명서」를 넣었다. 그 항목은 앱 폴더(엔진 실행 파일과 같은 폴더)의 `manual\README.md`를 탭으로 연다. 없으면 `쓸 수 없음(앱 폴더에 설명서 없음)`이다. 그런데 앱 실행 폴더를 만드는 명령(`ops\build-app.ps1`, `ops\build-app.cmd`)과 포터블 ZIP(`ops\package-app.*`)은 설명서를 싣지 않는다. 그래서 배포한 앱에서는 이 항목이 늘 꺼져 있다(리뷰 U28).

## 목표

1. 앱 실행 폴더와 포터블 ZIP에 `manual\`이 들어간다. 내용은 저장소의 `docs\manual\`의 설명서와 그 그림이다. 설명서 안의 상대 링크가 가리키는 그림이 함께 실린다.
2. 앱 폴더의 배치를 gate가 지키는 규칙(정책의 앱 폴더 항목, `[gate] App folder: …` 줄, 자체 시험)이 새 `manual\`을 안다. 배치가 코드나 정책과 어긋나면 gate나 자체 시험이 실패한다.
3. 두 셸(`.ps1`, `.cmd`)의 명령이 같은 배치를 만든다(ADR 0044, 앞선 APP-DIR).
4. 문서(`tools\README.md`의 앱 폴더 절, `docs\process\setup.md`에 앱 폴더 배치가 적혀 있으면 그 줄, 설명서의 앱 폴더 안내)가 새 배치를 적는다.

## 필독

- `tools\README.md`(앱 폴더, 자체 시험, 범위 파일), `ops\build-app.ps1`, `ops\build-app.cmd`, `ops\package-app.ps1`, `ops\package-app.cmd`
- `tools\policy\layers.json`의 앱 폴더 항목, `tools\gate.ps1`의 앱 폴더 확인, `tools\test-gate.ps1`의 앱 폴더 사례
- 조율 가지의 `packages/UXR-FLOW/report.md`(설명서를 찾는 자리)
- `AGENTS.md` 4절의 `.cmd` 규칙과 7절의 `.cmd` 줄 끝(CRLF, ASCII)

## 범위 밖

- 제품 코드(설명서를 찾는 자리는 UXR-FLOW가 정했다). 자리를 바꿔야 하면 「리드에게 요청」에 적는다.
- 설명서의 내용.

## 수용 기준

1. `ops\build-app.ps1`과 `ops\build-app.cmd`가 만든 앱 폴더에 `manual\README.md`와 설명서가 가리키는 그림이 있다. 포터블 ZIP에도 같은 것이 있다. 이것을 보는 자체 시험이 있다(빌드를 돌리지 않고 배치 계산만으로 볼 수 있으면 그렇게 한다).
2. 정책의 앱 폴더 배치에서 `manual\`을 빼거나, 명령이 싣지 않으면 gate나 자체 시험이 실패한다(변이로 확인한다).
3. 핵심 gate PASS, `tools\test-gate.ps1` PASS.
   `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\UXR-MAN\scope.txt`

## 보고

`common.md`의 「보고」대로다(쓰는 곳 `D:\hbstudio-wt\n1\target\uxr\report.md`. 쓰지 못하면 마지막 메시지에 본문을 낸다). 마지막 줄은 `REPORT UXR-MAN <커밋> gate=PASS|FAIL`.
