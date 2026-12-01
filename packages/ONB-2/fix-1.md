# ONB-2 수정 회차 1 (주도 세션, 판정 J115)
- reviewed_commit: df7d183af0456a80e4ff2aa1d47bb7a65a6ea436

보고를 받아들인다. 디버거 팩을 템플릿으로 둔 결정과 그 까닭을 받아들인다.

## 할 것

**N1. main을 합친다.** main 7cdbb49651f0db8c48ace2f520a4f5eecd72647b에 ONB-1이 들어왔다.
- 이 가지에 합친다: `git merge 7cdbb496`.
- 겹치는 파일의 충돌을 푼다: `ops/build-app.*`, `tools/test-gate.ps1`, `docs/process/setup.md`, `tools/README.md`.
  - ONB-1의 바뀐 점: 운영 배치의 판별, `.cargo\config.toml`의 `jobs`를 뺌, cmd fixture 이름 `hbstudio`와 `hbstudio-wt`, `Get-Calls`의 칸, `Get-BuildCallProblems`의 `$Head`, rustup 대역의 답.
  - 두 꾸러미의 시험이 모두 산다.
- `scope.txt`의 base는 주도 세션이 그 커밋으로 옮겼다. 새 셸에서는 `.\ops\env.ps1`부터 실행한다.

**N2. 문서에 고칠 것의 둘.** 범위에 `README.md`, `README.ko.md`, `fixtures/README.md`를 더했다.
- 뿌리 README 두 언어의 빌드 절: `dev`, `package-app`, 디버거 템플릿
- `fixtures/README.md`의 templates 절

`handover.md`는 주도 세션이 병합 뒤 고친다.

## 판정 (J115)
- **gate의 `layers`가 디버거 목록과 `DEV-BUILD.txt`를 보는 일.** 이 회차에서 하지 않는다. 자체 시험이 일관성을 보고 있다. 이어받기 안내의 열린 줄로 둔다.
- **`tokens-vanishing-slot-file-is-busy`.** 이미 열린 줄이다. 기준 커밋에서도 실패한다는 관찰을 그 줄에 더한다(주도 세션).
- **마법사가 실행 드라이버를 고르는 일.** 이번 범위가 아니다. 개선 명세(IMP)의 새 후보로 적는다.

## 보고
- 같은 가지에 커밋을 더한다(합침 커밋 포함).
- 핵심 gate와 자체 시험을 다시 돌린다.
- 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N1, N2).
- 마지막 줄은 `REPORT ONB-2 <커밋> gate=PASS|FAIL`이다.