# ONB-2 보고 (수정 회차 1)
- rev: 22 | package: ONB-2 | status: done
- branch: pkg/ONB-2 | commit: 4b16db2f66a500938916267443e4d6cb585682c4 | gate: PASS

> 주도 세션이 옮김(요약): 에이전트의 마지막 메시지. 1회차는 `report-1.md`.

## 변경 요약
- **N1.** 합침 d1c658bd(`git merge 7cdbb496`). 충돌 넷을 두 꾸러미의 동작을 다 살려 풀었다: `ops/build-app.*`(ONB-1의 운영 배치 판별 + `dev`·`DEV-BUILD.txt`·디버거 템플릿), `tools/test-gate.ps1`(`Get-BuildCallProblems`가 `Head`와 `Drivers`를 함께, 묶음·clone 사례도 디버거 템플릿까지, `New-CmdFixture`가 ONB-1 이름과 `package-app.*`), `setup.md`, `tools/README.md`.
- **N2.** 커밋 4b16db2f: 뿌리 README 두 언어(`dev`, `package-app`, 디버거 템플릿), `fixtures/README.md` templates 절.

## 근거
- 자체 시험 build-app 41, package-app 18, 템플릿 시험, 화면 시험. 기본 `build-app`의 배치는 디버거 템플릿 둘 말고 그대로.
- 핵심 gate PASS. 자체 시험 588 통과, 1 실패(`tokens-vanishing-slot-file-is-busy`, 기준 커밋에서도 실패).

## 남은 것
- gate `layers`의 디버거 목록 확인(열린 줄), 마법사의 실행 드라이버(IMP 후보), 실장비 검증 없음.

## 문서에 고칠 것
- `handover.md`(주도 세션).

REPORT ONB-2 4b16db2f66a500938916267443e4d6cb585682c4 gate=PASS
