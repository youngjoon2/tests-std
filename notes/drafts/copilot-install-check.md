# Copilot CLI 설치 형태 확인(A4-2의 근거)

- 작성: reviewer-hbstudio-1, 2026-11-18. 읽기만 했다. copilot을 실행하지 않았고(`--version` 포함), npm·node도 실행하지 않았다. 설정·인증 폴더는 열지 않았다.
- 방법: PowerShell `Get-Command`(이름 해석만 한다)와 `Test-Path`, 폴더 이름의 목록

## 1. 결과: 이 PC에는 설치되어 있지 않다

| 본 곳 | 결과 |
|---|---|
| PATH의 `copilot`, `copilot.exe`, `copilot.cmd`, `copilot.ps1`, `copilot*` | 없음 |
| 사용자 폴더 아래 npm 전역(Roaming AppData의 `npm`): `copilot.cmd`·`copilot.ps1` shim, `node_modules\@github\copilot` | 없음. 그 `node_modules`에 `@github` 범위의 패키지가 없다 |
| Program Files의 nodejs 아래 `node_modules\@github\copilot` | 없음 |
| WinGet: Local AppData의 `Microsoft\WinGet\Links\copilot.exe`, `Microsoft\WinGet\Packages` 아래 이름에 copilot이 든 폴더 | 없음 |
| Program Files(두 곳)와 Local AppData의 `Programs` 아래 이름에 copilot이 든 폴더 | 없음 |
| 사용자 폴더 아래 `.local\bin\copilot(.exe)` | 없음 |
| GitHub CLI(`gh`) | PATH에 없음 |

- node와 npm은 PATH에 있다(Program Files의 nodejs).
- 그래서 진입점이 네이티브 exe인지, npm shim인지, Node 패키지인지를 **이 PC에서는 정할 수 없다.** 판·진입 파일·ACP 인자도 읽을 배포 파일이 없다.

## 2. 문서로 아는 것(이미 저장소에 있는 것)

- ACP Registry는 Copilot을 npm 패키지 `@github/copilot`(1.0.112)를 인자 `--acp`로 띄우는 꼴로 적는다(참고서 4.4절. 값은 그때의 latest 색인이고 바뀔 수 있다).
- Copilot ACP 서버는 `/login` 같은 대화형 명령을 받지 않는다. 미리 로그인되어 있어야 한다(참고서 4.4절, GitHub 문서 "ACP server").
- T003은 설치되지 않아 관측하지 못했다(HC-244).
- 네이티브 실행 파일 배포가 있는지는 저장소의 자료에 없다.

## 3. A4-2를 할 수 있는가

- **지금은 할 수 없다.** 설정 5 하나로 띄울 수 있는지의 근거가 없다.
  - 배포가 Registry의 꼴(npm 패키지)뿐이라면 실행 줄은 `node.exe <진입 파일> --acp`다. 그러면 설정 5 하나로는 모자라고, Codex처럼 경로 둘(node, 진입 파일)이 든다. ADR 0011 "위험"대로 새 ADR이 필요하다. 다른 에이전트의 `node.exe` 칸(설정 3)을 함께 쓰는 것은 ADR 0011이 막는다.
  - 네이티브 실행 파일이 있다면 설정 5 하나와 인자 `--acp`로 띄울 수 있다. 새 ADR은 필요 없다.
- **권고**
  - 사용자께서 Copilot CLI를 설치하신 뒤 다시 읽어 확인한다. 설치 방법은 사용자가 고른다. Registry와 같은 꼴을 보려면 npm 전역 설치가 맞다.
  - 그때 볼 것
    - 진입점의 종류(네이티브 exe, npm의 `.cmd`·`.ps1` shim)
    - 패키지라면 `package.json`의 `version`·`bin`·`license`
    - 배포 파일에서 `--acp`를 읽는 곳
    - 로그인이 없을 때의 ACP 오류
  - 설치 전에는 Copilot을 지금처럼 "사용 불가(실행 줄 미정)"로 둔다(HC-244).
