# TOK 보고
- rev: 22 | package: TOK | status: done
- branch: pkg/TOK | commit: 01e6b263f838a7f84c35b2f9ac2b1de2e9b416d5 | gate: PASS

> 주도 세션이 옮김(줄임): 에이전트의 마지막 메시지 본문이다.

## 변경 요약
- **원인.** 틀린 것은 시험이 아니라 제품 코드(`tools\lib\tokens.ps1`의 `Read-HbsSlotFile`)였다.
  - 바탕에 Windows PowerShell 5.1의 결함이 있다. 함수를 32번 부른 뒤에는 다른 스레드에서 컴파일한 꼴로 도는데, 그 꼴은 catch 절이 셋 이상인 try에서 셋째 절 이후에 맞은 예외에 앞 절을 실행한다.
  - `Read-HbsSlotFile`은 catch 절이 넷이었다. 그래서 컴파일 뒤에는 지울 대기 파일의 `UnauthorizedAccessException`이 `DirectoryNotFoundException` 절로 가서 free로 읽혔다.
- **고침.**
  - `Read-HbsSlotFile`이 catch 절 하나에서 `-is`로 가른다. 모르는 예외는 다시 던진다.
  - 시험: `tokens-vanishing-slot-file-is-busy`는 40번 잇달아 본다(문턱 32를 넘김).
  - 새 정적 사례 `tokens-no-try-with-three-catch-clauses`: `lib\tokens.ps1`에서 catch 절이 셋 이상인 try를 거부한다.
  - `tools\README.md`의 빌드 자리 절에 규칙과 원인을 적었다.

## 수용 기준별 근거
1. **원인.** 재현 스크립트는 `target\tok-repro\`에 있다.
   - Windows 동작은 시험의 가정과 같다: CreateFileW 300/300번이 `STATUS_DELETE_PENDING`이었다.
   - .NET도 기대대로다: 200/200번 `UnauthorizedAccessException`이었다.
   - 어긋난 것은 PowerShell의 catch 고르기다.
     - `Read-HbsSlotFile`은 172/200번 `missing`이었다.
     - 같은 꼴을 복제한 함수에서는 176/200번 dir 절이 돌았다.
   - 결함만 떼어 본 재현:
     - 절 셋 이상에서 컴파일 뒤에 틀린 절이 돈다. 절 둘과 「절 하나 + `-is`」는 맞다.
     - 문턱은 32다(LightLambda `_compilationThreshold`).
   - 부하에서 잦은 까닭: 빌드 자리를 기다리는 바퀴마다 함수가 두 번 불려 32번을 넘긴다.
   - 보고된 실패 글을 그대로 재현했다: 앞서 자리를 N번 보게 하면 N=40·60에서 실패한다.
   - 제품에 미친 영향: 자리를 잘못 내준 적은 없다. 글이 틀렸을 뿐이다.
2. **고침.**
   - 고친 코드는 컴파일 전후 모든 종류가 맞는다. 옛 코드는 컴파일 뒤 locked→releasing, releasing→missing이었다.
   - 각 시험이 잡는 변이를 확인했다.
3. **확인.**
   - 다른 worktree가 빌드하는 부하 아래에서 돌렸다. 고친 코드는 20/20 통과, 옛 코드는 0/10이었다.
   - 자체 시험 전체: 두 번 모두 `[test-gate] PASS (554 passed, 0 failed)`.

## 설계 결정과 이유
- **PowerShell 안에서 최소로 고쳤다.** C# 쪽으로 옮기는 큰 변경은 하지 않았다.
- **정적 사례가 결정적인 지킴이다.** 컴파일 시점은 공개 수단으로 고를 수 없다.
- **정적 사례의 범위는 `lib\tokens.ps1`뿐이다.** 다른 `.ps1`에는 지금 그런 try가 없다(grep).

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```
자체 시험: `[test-gate] PASS (554 passed, 0 failed)`

## 계약과 다른 점, 남은 것
- 탐색 중 `git stash list`(읽기만)를 한 번 실행했다.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `handover.md` 3.4: J90의 흔들리는 자체 시험 줄을 닫는다. VENDOR 줄에서 자체 시험 몫을 닫는다.

## 리드에게 요청
1. 모든 `tools\`, `ops\` `.ps1`에 같은 규칙(catch 절 셋 이상 금지)을 둘지 정해 달라.
2. 이어받기 안내를 갱신해 달라.

REPORT TOK 01e6b263f838a7f84c35b2f9ac2b1de2e9b416d5 gate=PASS