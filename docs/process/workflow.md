# 작업 흐름과 조율 파일

이 문서는 작업 하나가 지시서에서 main 병합까지 가는 절차, 조율 파일의 배치와 형식, gate 정의, 모두에게 적용되는 git 규칙을 정한다. 매니저가 관리한다. 근거는 승인된 계획(`docs\plan.md`) 6.2·6.3·6.5이고, 다르면 계획이 맞다. 개발자(Codex)는 `AGENTS.md`와 지시서로 일하고, 이 문서에서는 보고서 형식(5.2)을 본다.

## 1. 용어

일반 용어(지시서, 보고서, 리뷰, 수정 전달, 접점, gate, 대역, 연동 미검증 등)는 `docs\spec\glossary.md`에 있다. 이 문서가 더하는 말은 아래뿐이다.

| 용어 | 뜻 |
|---|---|
| 사용자 | 제품 책임자. 결정 D1~D8(계획 2장 "사용자 결정")을 내린 사람 |
| 회차 | 한 작업 안에서 보고와 리뷰가 한 번 오가는 단위. 파일 이름의 `rN`이고 r1부터 센다 |
| 보호 경로 | 지시서가 이름을 적은 경우에만 바꿀 수 있는 경로. 계획은 매니페스트, lock, gate, 지침서를 든다. 전체 목록은 `AGENTS.md` 6절에 있다(모든 `Cargo.toml`, `Cargo.lock`, `tools/`, `ops/`, `docs/`, `AGENTS.md`, `CLAUDE.md` 등) |
| 시험 병합 | 리뷰어가 review worktree에서 현재 main 위에 작업 커밋을 병합해 보는 것. main은 바뀌지 않는다 |
| 재게이트 | PASS 뒤에 main이 움직였을 때 시험 병합과 gate만 다시 하는 것 |

## 2. 수명주기

| # | 누가 | 하는 일 | 결과 |
|---|---|---|---|
| 1 | 매니저 | 지시서를 쓴다: 문제, 목표, 제약, 수용 기준, 추측 금지 항목, 보고 방법 | `brief.md`, 상태 `ready` |
| 2 | 매니저 | herdr로 한 줄 지시를 보내고 전달을 확인한다(`herdr.md`) | `dispatched` |
| 3 | 개발자 | 자기 worktree에서 `task/T###-slug` 브랜치를 만들고, 설계·구현·테스트하고, gate를 통과시키고, 커밋하고, 보고서를 쓰고, 창 마지막 줄에 `REPORT T### rN <커밋> gate=PASS\|FAIL`을 남기고 턴을 끝낸다 | `report-rN.md` |
| 4 | 매니저 | 보고서와 브랜치 상태를 디스크에서 확인하고(`manager.md` 6절) 리뷰어에게 요청한다. 세션 간 메시지로 경로만 보낸다 | `reported`, 요청 뒤 `in_review` |
| 5 | 리뷰어 | review worktree에서 현재 main 위에 그 커밋을 시험 병합하고, main의 gate를 돌리고, 전체 diff를 검토한다. 리뷰 파일에 기준 main 커밋과 병합 결과 트리 해시를 적고, 판정을 매니저에게만 알린다 | `review-rN.md`. PASS면 `approved` |
| 6 | 매니저 | 판정이 "수정 필요"면 결함과 실패 방식만 수정 전달에 담는다. 고치는 방법은 쓰지 않는다. 그 뒤 2번으로 돌아간다 | `fix-r(N+1).md`, `changes_requested` |
| 7 | 매니저 | 판정이 PASS면 main이 리뷰 때와 같을 때만 병합하고, 결과 트리가 리뷰된 해시와 같은지 확인하고, push한다 | `merged` |

덧붙는 규칙:

- 리뷰어의 PASS 없이는 main에 들어가지 않는다. PASS는 커밋과 병합 결과 트리를 명시한다.
- 같은 작업이 두 번 "수정 필요"로 돌아오면 지시서가 잘못된 것으로 본다. 매니저가 지시서를 다시 쓴다(4절).
- 판정이 "판단 불가"면 매니저가 원인(충돌, gate 실행 불가, 지시서 모순, 사용자 결정 필요)을 먼저 푼다.
- 7번에서 main이 움직였으면 병합하지 않는다. 리뷰어가 재게이트한다. diff 검토는 다시 하지 않는다.
- 개발자당 진행 중인 작업과 리뷰 중인 회차의 한도는 `manager.md` 4절을 따른다. 개발자는 턴 안에서 기다리지 않는다. 막히면 중간 커밋을 하고, 보고서에 `status: blocked`로 쓰고, 턴을 끝낸다.
- 경미한 결함은 병합을 막지 않는다. 매니저가 후속 작업으로 넘긴다.
- 사용자가 어느 창에 직접 입력한 지시는 지시서보다 우선한다. 받은 세션은 다음 보고서나 리뷰 파일에 그 지시를 인용한다.
- gate가 main에 없는 동안(gate를 만드는 첫 작업이 병합되기 전)에는 지시서에 검증 명령을 적는다. 개발자와 리뷰어가 그 명령을 쓴다.

## 3. 작업 상태 (보드의 작업 표에 쓰는 값)

| 상태 | 뜻 |
|---|---|
| `draft` | 지시서를 쓰는 중 |
| `ready` | 지시서가 끝났고 담당 개발자가 비기를 기다린다 |
| `dispatched` | 한 줄 지시가 전달된 것을 확인했다 |
| `reported` | 보고서가 있고 인수 점검을 통과했다 |
| `in_review` | 리뷰를 요청했다 |
| `changes_requested` | "수정 필요" 판정을 받아 수정 전달을 썼다 |
| `approved` | PASS를 받았고 병합 전이다 |
| `merged` | main에 병합했다 |
| `blocked` | 사용자 결정, 다른 작업, 한도 등으로 멈췄다. 이유를 보드에 적는다 |
| `abandoned` | 버렸다. 이유를 보드에 적는다 |

## 4. 조율 파일

조율 파일은 `D:\hbstudio-wt\coord\` 한 곳에만 둔다(`coord` 브랜치의 worktree). 모든 세션이 같은 절대 경로를 읽으므로 worktree마다 낡은 사본이 생기지 않는다.

```
BOARD.md                         매니저: 사용자 요약(5줄 이내), 결정 대기, 세션 표, 작업 표, 리뷰 대기열
tasks\T012-csv\brief.md          매니저 (지시서)
tasks\T012-csv\report-r1.md      담당 개발자 (보고서)
tasks\T012-csv\review-r1.md      리뷰어 (리뷰)
tasks\T012-csv\fix-r2.md         매니저 (수정 전달)
tasks\T012-csv\report-r2.md      담당 개발자 (이하 반복)
```

- 작업 번호는 T001부터 순서대로, 폴더는 `T###-slug`, 브랜치는 `task/T###-slug`다. slug는 영문 소문자와 `-`만 쓴다.
- **한 파일에 쓰는 세션은 하나뿐이다.** 다른 세션의 파일은 읽기만 한다.
- **넘긴 파일은 고치지 않는다.** 내용이 바뀌면 번호가 다음인 새 파일을 만든다. 그래서 한 줄 지시가 낡은 판을 가리킬 수 없다.
- 커밋은 매니저만 한다. 커밋 전에 `git -C D:\hbstudio-wt\coord status --porcelain`으로 예상한 경로만 바뀌었는지 본다. 이미 커밋된 파일이 수정됨으로 나오면 규칙 위반이다. 커밋하지 않고 원인을 확인한다.
- 세션은 언제든 초기화될 수 있다. 진행 상태는 전부 조율 폴더와 git에 둔다. 보드는 파생물이다. 보드가 `tasks\`나 git 상태와 다르면 그쪽이 맞다.
- 계획에 없어 이 문서에서 정한 것 두 가지: 재게이트 결과는 `review-rN-regate.md`(다시 생기면 `-regate2`)에 쓴다. 다시 쓴 지시서는 `brief.md`를 두고 `brief-v2.md`로 만든다. 범위가 달라지면 새 작업 번호를 주고 옛 작업은 `abandoned`로 둔다.

## 5. 템플릿

머리 항목의 키는 그대로 쓴다. 해당 없는 절은 지우지 않고 "없음"이라고 쓴다.

### 5.1 brief.md (매니저)

```markdown
# T012 <제목>
- task: T012-csv | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T012-csv | base: main@<커밋> | Instruction-Rev: <N>

## 문제       무엇이 없거나 틀렸는가. 도메인 용어로 쓴다. 근거: (문서 NN §N), 요구사항 ID
## 목표       끝났을 때 모듈 밖에서 관찰되는 결과
## 필독
- <이 작업에 필요한 문서와 절>
## 제약
### 수정 가능 경로
- <경로 glob, 한 줄에 하나>
### 이번에 허용하는 보호 경로
- 없음 | <경로> (사유)
### 접점
- 쓰는 접점: <이름> (확정 커밋) | 제안할 접점: <이름>
### 승인된 의존성 변경
- 없음 | <크레이트> (`docs\architecture\dependencies.md`의 승인 기록)
### 범위 밖
## 수용 기준
1. 모듈 밖에서 관찰 가능한 문장. 타입 이름, 함수 이름, 구현 단계를 쓰지 않는다.
## 추측 금지
- 문서 01~05에 없는 hilbench 사실. 만나면 "연동 미검증"으로 표시하거나 멈추고 보고한다.
## 보고
- 파일: D:\hbstudio-wt\coord\tasks\T012-csv\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. gate가 아직 없으면 여기에 검증 명령을 적는다.
```

"수정 가능 경로"와 "이번에 허용하는 보호 경로"는 gate의 변경 경로 검사가 쓰는 입력이다. 절 이름과 한 줄에 경로 하나인 형식을 바꾸려면 gate 담당과 맞춘다.

### 5.2 report-rN.md (담당 개발자)

```markdown
# T012 r1 보고
- Instruction-Rev: <N>
- task: T012-csv | round: 1 | status: done | blocked | partial
- branch: task/T012-csv | commit: <전체 해시> | gate: PASS | FAIL

## 변경 요약
## 수용 기준별 근거            기준 번호 -> 테스트 이름 또는 관찰 방법
## 설계 결정과 이유
## gate 출력                  요약하지 않고 출력 그대로(마지막 요약부와 실패 부분)
## 접점                       제안하거나 바꾼 접점, 상대 트랙이 쓸 fixture의 위치
## 지시서와 다른 점, 남은 것
## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스
## "연동 미검증"으로 둔 가정    가정 목록에 올리자는 제안 포함
## 매니저에게 요청             다른 접점의 변경 요청, 새 의존성 요청, 결함에 대한 이의, 질문
## 사용자 지시                 창에 직접 입력된 지시를 그대로 인용
```

### 5.3 review-rN.md (리뷰어)

```markdown
# T012 r1 리뷰
- task: T012-csv | round: 1 | reviewed_commit: <전체 해시>
- main_at_review: <main 커밋> | merge_tree: <트리 해시> | conflict
- gate_on_merge: PASS | FAIL | 실행 불가 | verdict: PASS | 수정 필요 | 판단 불가

## 수행한 검증                 실행한 명령과 결과, 문서에서 미리 계산한 기대값
## 수용 기준 대조              기준 번호 -> 확인됨 | 미충족 | 확인 못 함, 근거
## 결함
F1 [차단|주요|경미] 위치. 어긴 요구(수용 기준 번호, 문서 NN §N, 규칙).
   실패 방식: 어떤 입력이나 상태에서 무엇이 관찰되고 무엇이 기대되는가. 고치는 방법은 쓰지 않는다.
## 이전 결함의 상태            2회차부터: 해결 | 미해결 | 이견
## 지시서의 문제
## 확인하지 못한 것과 이유
## gate 출력                  출력 그대로
```

재게이트 파일은 머리 항목과 "gate 출력"만 쓰고 "결함은 review-rN.md 그대로"라고 적는다.

### 5.4 fix-rN.md (매니저, 수정 전달)

```markdown
# T012 r2 수정 전달
- task: T012-csv | round: 2 | based_on: review-r1.md
- rebase: 필요 없음 | main@<커밋> 위로 rebase

## 반드시 고칠 결함            리뷰 파일의 결함을 번호와 함께 그대로 인용(결함과 실패 방식)
## 기각하거나 보류한 것과 이유
## 범위                       위 결함만. 그 밖의 변경은 하지 않는다
## 보고                       report-r2.md, 형식은 r1과 같다
```

### 5.5 BOARD.md (매니저)

```markdown
# BOARD
updated: <일시> | Instruction-Rev: <N> | main@<커밋> | origin: 미인증 | 동기 | 뒤처짐 | Codex 한도: 정상 | 신호 있음

## 사용자 요약 (5줄 이내)
## 결정 대기
| # | 여쭐 것 | 선택지와 권고 | 막힌 작업 |
## 세션
| 세션 | 종류 | pane | 작업 폴더 | 진행 작업 | last_seq |
## 작업
| id | 제목 | 담당 | 상태 | 회차 | 브랜치 | 커밋 | 다음 행동(누가) |
## 리뷰 대기열
| id | 회차 | 커밋 | 요청 시각 | 상태 |
```

`last_seq`는 매니저가 마지막으로 읽은 herdr `state_change_seq` 값이다. 다음 전송의 사전 확인에 쓴다(`herdr.md` 3절).

## 6. 접점 제안 절차

자세한 절차와 접점별 보장은 `docs\architecture\interfaces.md`에 있다. 흐름만 적는다.

1. 매니저가 접점 제안 작업의 지시서를 쓴다. 보장과 수용 기준을 적고 모양은 정하지 않는다.
2. 담당 개발자가 세 가지를 함께 낸다: 설명 문서, 컴파일되는 공개 표면, 상대 트랙이 쓸 fixture.
3. 리뷰와 병합으로 확정한다. 매니저가 `interfaces.md`의 상태를 고친다. 그 접점에 의존하는 작업은 확정 뒤에 시작한다.
4. 확정된 접점의 변경은 별도 작업으로만 한다. 쓰는 쪽 개발자는 직접 고치지 않고 보고서의 "매니저에게 요청"에 적는다.

## 7. gate

gate는 스크립트 하나(`tools\gate.ps1`)다. T001에서 만들었고 2026-11-16에 main(161acc6)에 들어왔다. 검사 순서는 계획 6.2가 정한다.

| 순서 | 단계 이름 | 검사 | 이유 |
|---|---|---|---|
| 0 | inputs | 지시서와 검사 대상 트리, 기준 커밋을 확인한다 | 입력이 틀리면 빌드를 시작하지 않는다 |
| 1 | toolchain | Rust 1.98.1, 호스트가 MSVC인지 | 기계 기본값이 GNU다. 순수 모듈은 틀린 툴체인에서도 조용히 통과한다 |
| 2 | format | 소스의 LF, `.ps1`의 ASCII, rustfmt | 소스의 LF는 rustfmt와 gate가 강제한다(8절) |
| 3 | clippy | 경고 0. 테스트 밖의 unwrap, expect, dbg!, todo! 거부 | |
| 4 | tests | 전체 테스트 | |
| 5 | dependencies | 순수 계층의 외부 의존(R1)과 모듈 사이의 의존 방향, 라이선스·출처 | 허용 라이선스와 허용 출처(`docs\architecture\dependencies.md`) 밖의 의존성을 막는다 |
| 6 | paths | 변경이 지시서의 수정 가능 경로 안인지, 허용되지 않은 보호 경로를 건드리지 않았는지. 커밋, index, 작업 트리, untracked를 모두 본다 | |

호출 형식:

```powershell
# 개발자: 자기 worktree에서, 보고하기 전에
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief <지시서 경로>

# 리뷰어와 매니저: main의 사본으로 시험 병합 트리를 검사한다
Set-Location <검사할 worktree>; D:\hbstudio\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File D:\hbstudio\tools\gate.ps1 -Tree <검사할 worktree> -Brief <지시서 경로> -ChangeBase <시험 병합의 기준인 main 커밋의 전체 해시>
```

- 종료 코드는 통과 0, 실패 1이다. 실패하면 `[gate] FAIL [단계]: 이유`가 나온다.
- `-Brief`는 필수다. gate는 지시서의 "수정 가능 경로"와 "이번에 허용하는 보호 경로" 절을 읽는다. 허용할 보호 경로가 없으면 그 절에 `- 없음`이라고 쓴다. 절이 비어 있으면 inputs 단계에서 실패한다.
- `-ChangeBase`가 없으면 지시서의 `base` 커밋부터의 변경을 본다. 시험 병합 트리에서는 반드시 준다. 빼면 그사이 main에 들어온 변경이 범위 밖으로 잡혀 실패한다.
- 정책 파일(`deny.toml`)은 검사 대상 트리가 아니라 gate 스크립트가 있는 쪽의 사본이 쓰인다.
- **리뷰어와 매니저는 항상 main에 있는 사본을 실행한다.** 검사 대상은 시험 병합 트리다. 작업 브랜치가 gate를 고쳤더라도 그 사본으로 판정하지 않는다. gate를 통과하지 않은 트리는 main에 올라가지 않는다.
- 라이선스·출처 검사는 gate를 거칠 때만 온전하다. gate가 외부 패키지의 `publish` 제한을 푼 metadata를 cargo-deny에 넘기기 때문이다. `deny.toml`만으로 `cargo deny`를 직접 돌리면 `publish = false`인 외부 패키지가 검사에서 빠진다.
- 새 워크스페이스 모듈은 gate 안의 모듈 분류(계층과 허용되는 의존)에 올라 있어야 통과한다. 없으면 `Unclassified workspace module`로 실패한다. 모듈을 더하는 작업의 지시서는 `tools/gate.ps1`을 허용 보호 경로에 넣는다.
- `tools\test-gate.ps1 -Brief <지시서 경로>`는 gate 자체의 회귀 시험이다. 금지된 변경을 하나씩 주입해 gate가 실패하는지 본다. gate를 고치는 작업에서 돌린다. worktree를 잠깐씩 바꿨다가 되돌리므로 그 worktree를 혼자 쓸 때만 돌린다.
- 독립 워크스페이스로 두는 스파이크(`spikes\`)는 gate 대상이 아니다. 지시서에 적힌 검증 명령을 쓴다.
- 절차는 가볍게 둔다. 회차마다 개발자 한 번, 리뷰어 한 번이다. 증빙 묶음이나 추가 도구는 문제가 실제로 생길 때 넣는다(계획 6.7).
- gate가 기계로 잡지 않아 리뷰어가 diff로 보는 것(T001 리뷰의 관찰. 후속 작업 후보다): 이유 없는 `#[allow]`, `clippy.toml`·`rustfmt.toml`의 변경, gpui 계열이 같은 커밋인지.

## 8. git 규칙 (모두)

| 규칙 | 내용 |
|---|---|
| 폴더 | `D:\hbstudio`가 main이고 매니저 전용이다. worktree는 형제 폴더 `D:\hbstudio-wt\{dev-a, dev-b, review, coord}`다. worktree마다 자기 `target\`을 쓴다 |
| 브랜치 | 작업마다 `task/T###-slug` 하나를 모든 회차에 쓴다. 개발자가 지시서의 `base` 커밋에서 만든다. 커밋 메시지는 `T###: 요약`이다 |
| 커밋 훅 | worktree와 브랜치의 짝을 강제한다: `D:\hbstudio`는 `main`, `dev-a`·`dev-b`는 `task/*`, `coord`는 `coord`. `review`에서는 커밋할 수 없다 |
| 턴 종료 | 개발자는 턴을 끝낼 때 worktree를 깨끗하게 둔다(전부 커밋) |
| 보고된 커밋 | 다시 쓰지 않는다. rebase는 수정 전달이 지시할 때만 한다 |
| 병합 | 매니저만 한다. `--no-ff`로 작업당 한 줄이다. squash와 fast-forward는 쓰지 않는다 |
| 충돌 | 개발자가 rebase로 푼다. 매니저와 리뷰어는 충돌을 풀지 않는다 |
| push | 매니저만 한다. 병합할 때마다 `main`과 `coord`를 올린다 |
| 줄바꿈 | 저장소 설정으로 변환을 끄고 `.gitattributes`는 `* -text`다. git은 아무것도 바꾸지 않는다. 소스는 LF다. 바이트가 중요한 fixture에는 그 성질을 확인하는 테스트를 둔다 |
| 금지 | `git stash`(worktree끼리 공유된다), gc와 prune, 개발자의 push·fetch·pull·worktree 조작 |
| Cargo.lock | lock을 건드리는 작업은 한 번에 하나다. 충돌하면 손으로 합치지 않고 다시 생성한다 |
| 보호 경로 | 지시서가 이름을 적은 경우에만 바뀐다. 매니페스트가 곧 허용된 의존 목록이다 |
