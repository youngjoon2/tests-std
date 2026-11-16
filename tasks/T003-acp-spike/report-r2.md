# T003 r2 보고
- Instruction-Rev: 2
- task: T003-acp-spike | round: 2 | status: done
- branch: task/T001-workspace-gate (현재 브랜치 유지) | commit: 924e9fd59606e5262ce4828a45af9b21dc45dc2f | gate: PASS

## 변경 요약

`D:\hbstudio-wt\dev-a\target\T003-local-artifacts\downloads\codex\package\node_modules\@openai\codex`의 junction 항목 한 개를 제거했다. worktree 전체에서 reparse point가 더 이상 없음을 확인했다. 사용자 Codex 설치와 나머지 T003 로컬 자료는 제거 전후 파일 경로·크기·SHA-256 비교에서 동일했다.

코드·스크립트·저장소 문서를 수정하지 않았고 새 커밋도 만들지 않았다. 현재 브랜치와 HEAD는 작업 전후 모두 `task/T001-workspace-gate`, `714efd9f7965ec14740fd167f029c46e16849690`이다. 머리의 commit은 수정 전달이 지정한 T003 r1 커밋이며, `task/T003-acp-spike`도 그 커밋 그대로다. 최종 `git status --porcelain` 출력은 비어 있다.

이번 gate=PASS는 수정 전달의 수용 기준 1~3을 모두 확인했다는 뜻이다. 제품 빌드 gate나 실제 ACP 에이전트 실행은 하지 않았다.

## 수용 기준별 근거

| 기준 | 결과와 확인 방법 |
|---|---|
| 1. 해당 junction 및 외부를 가리키는 링크 없음 | 제거 전 worktree 전체 스캔에서 reparse point는 지정된 junction 한 개뿐이었다. 제거 후 같은 스캔에서 0개였다. `os.path.lexists`와 PowerShell `Test-Path -LiteralPath`로 해당 경로의 부재도 확인했다. |
| 2. 사용자 Codex 설치 보존 | junction 대상의 정규 경로를 직접 읽어 전체 11개 파일, 482,139,541바이트의 상대 경로·크기·SHA-256·수정 시각을 전후 비교했다. 파일 기록과 일반 디렉터리 목록이 모두 일치했고 설치 내부 reparse point는 전후 모두 0개였다. |
| 3. 나머지 T003 자료 보존 | 로컬 자료 전체의 일반 파일 70개, 729,762,830바이트와 일반 디렉터리 28개가 전후 동일했다. 파일별 경로·크기·SHA-256·수정 시각을 비교했으며 삭제된 것은 링크 항목 하나뿐이다. |

로컬 자료의 분류별 전후 동일 결과:

| 분류 | 파일 수 | 합계 바이트 |
|---|---:|---:|
| downloads: 내려받은 어댑터와 배포 archive 등, junction 대상 제외 | 8 | 723,920,478 |
| runs: 기존 관측 기록과 실행 자료 | 52 | 5,824,017 |
| local-*.json: 실행 계획 | 8 | 13,881 |
| T001 r2의 설치 전후 비교 JSON | 2 | 4,454 |
| 합계 | 70 | 729,762,830 |

새 검증 기록은 로컬 자료 밖인 `D:\hbstudio-wt\dev-a\target\T003-r2-evidence\`에 보관했다. 저장소 소스나 기존 기록을 덮어쓰지 않았다.

- `worktree-before.json`, `worktree-after.json`: worktree 스캔의 파일·디렉터리 수와 reparse 항목 목록.
- `install-before.json`, `install-after.json`: 사용자 설치 전체 파일별 상대 경로, 크기, SHA-256, 수정 시각 및 디렉터리 목록.
- `local-before.json`, `local-after.json`: T003 로컬 자료의 같은 정보와 링크 항목. 전후 차이는 지정된 junction 하나다.
- `verification.log`: 아래 검증 출력.

설치 전후 JSON 두 파일 자체의 SHA-256도 동일하다:

```text
8F9D1D9889D05837E084685447BD5C8B96341C2976A2725A87803F6B4ECA3281
```

로컬 자료의 `files` 배열만 키 정렬 및 공백 없는 JSON으로 직렬화하여 계산한 SHA-256도 전후 동일하다:

```text
412fde8e6661678030bdeed2c9864846344eb321dee5ec8fb7dbdd411aee590b
```

## 설계 결정과 이유

검사는 Python 3.12.10의 `os.scandir`로 각 디렉터리의 바로 아래 항목을 읽고, `stat(follow_symlinks=False)`의 `FILE_ATTRIBUTE_REPARSE_POINT`를 먼저 확인하는 명시적 스택 탐색으로 수행했다. reparse 항목은 대상 문자열과 태그만 기록하고 하위로 들어가지 않았다. gitignore나 숨김 속성에 따른 제외를 두지 않아 target, 내려받은 자료, 숨김 파일도 검사 범위에 들어갔다. 검사 오류는 무시하지 않고 실패하도록 했다. 제거 전 484개 디렉터리·2,268개 파일·링크 1개, 제거 후 484개 디렉터리·2,273개 파일·링크 0개를 확인했다. 파일 수 증가는 별도 검증 기록 생성 때문이다.

제거 직전에는 절대 경로가 worktree 안에 있고 모든 부모가 일반 디렉터리인지, 해당 항목이 실제 junction이며 mount-point 태그를 가지는지, 해석된 대상이 기존 사용자 Codex 설치와 같은지 재확인했다. 이후 Python ctypes에서 **Win32 `RemoveDirectoryW`를 그 junction 절대 경로로 한 번만 호출**했다. 대상 폴더의 내용 열거나 나열하는 재귀 삭제는 하지 않았다. 삭제가 끝난 뒤 설치와 로컬 자료를 새로 읽고 해시를 계산해 비교했다.

이 API는 junction 자체를 제거하며 대상 디렉터리와 내용은 영향을 받지 않는 것으로 명시되어 있다. 근거: [Microsoft RemoveDirectoryW 문서의 Remarks](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-removedirectoryw). API 보장과 별도로 이번 실제 설치의 전후 해시 일치도 검증했다.

사용자 설치 폴더에는 읽기만 수행했다. 실제 Claude·Codex·Copilot과 어댑터, `prepare.ps1`은 실행하지 않았다. 사용자 설정·전역 npm 설치·CLI 버전도 변경하지 않았다.

## gate 출력

검증 종료 코드 0, `verification.log` 내용 그대로:

```text
[T003-r2] PASS junction removed: one RemoveDirectoryW call; no recursion; entry absent
[T003-r2] PASS worktree scan: 484 directories, 2273 files, 0 reparse points
[T003-r2] PASS Codex installation unchanged: 11 files, 482139541 bytes; paths, sizes, SHA-256 and mtimes equal
[T003-r2] PASS T003 local artifacts unchanged: 70 files, 729762830 bytes; 28 ordinary directories retained
[T003-r2] PASS downloads unchanged: 8 files, 723920478 bytes
[T003-r2] PASS runs unchanged: 52 files, 5824017 bytes
[T003-r2] PASS local-plans unchanged: 8 files, 13881 bytes
[T003-r2] PASS acceptance criteria 1-3
```

실패 부분: 없음.

## 접점

없음.

## 지시서와 다른 점, 남은 것

지시서와 다른 점 없음. 이번 PC에 남아 있던 junction은 제거했다. `prepare.ps1`이 junction을 생성하는 구현 자체는 수정 전달대로 변경하지 않았다. 해당 준비 절차의 수정과 실제 에이전트 재검증은 후속 작업 범위다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 기존 Python 표준 라이브러리와 Windows API만 사용했다. 외부 코드 복사·패키지 설치·lock 변경 없음.

## "연동 미검증"으로 둔 가정

없음. 이 회차는 로컬 파일시스템 정리이며 새 ACP 또는 hilbench 동작을 관측하거나 주장하지 않는다.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T003 r2: D:\hbstudio-wt\coord\tasks\T003-acp-spike\fix-r2.md를 읽고 수행
