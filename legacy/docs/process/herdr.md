# herdr 제어 절차

이 문서는 매니저가 herdr로 Codex 창(dev-a, dev-b)에 지시를 보내고, 기다리고, 읽는 방법과 매니저·리뷰어 사이의 연락 방법을 정한다. 매니저가 관리한다. 근거는 승인된 계획(`docs\plan.md`) 6.4다. 명령 문법은 2026-11-16에 이 PC의 `herdr --help` 출력으로 확인했다. 실제 동작 중 아직 보지 못한 것은 10절에 모았다. 용어는 `docs\spec\glossary.md`와 `workflow.md` 1절에 있다.

## 1. 대상

| 이름 | pane | 종류 | 작업 폴더 | herdr로 입력 |
|---|---|---|---|---|
| dev-a | w1:p2 | codex | `D:\hbstudio-wt\dev-a` | 매니저만 |
| dev-b | w1:p4 | codex | `D:\hbstudio-wt\dev-b` | 매니저만 |
| manager-hbstudio | w1:p1 | claude | `D:\hbstudio` | 하지 않는다 |
| reviewer-hbstudio-1 | w1:p3 | claude | `D:\hbstudio` | 하지 않는다(9절의 메시지를 쓴다) |
| reviewer-hbstudio-2 | w1:p5 | claude | `D:\hbstudio` | 하지 않는다(9절의 메시지를 쓴다) |
| reviewer-hbstudio-3 | w1:p9 | claude | `D:\hbstudio` | 하지 않는다(9절의 메시지를 쓴다) |

herdr 세션 이름은 `hbstudio`다. `dev-a`·`dev-b`는 `herdr agent rename`으로 붙인 이름이다(`setup.md` 3.5). 이름이 없으면 pane id를 대상으로 쓴다. 리뷰어는 어떤 창에도 입력하지 않는다. 맡은 개발자 pane은 읽기만 하는 `herdr agent wait`와 `herdr agent get`으로 지켜본다(`reviewer.md` 2절).

## 2. 규칙

1. 보내기 직전에, 같은 명령 안에서 `herdr agent get`으로 확인한다: 종류, pane, 작업 폴더, 상태가 `idle` 또는 `done`, `focused`가 false, `state_change_seq`가 보드에 적어 둔 값과 같음. 하나라도 다르면 보내지 않는다. 사용자가 그 창을 쓰고 있을 수 있다. 화면(`herdr pane read <pane> --source visible`)도 읽어 대화상자가 없는지 본다. herdr 상태가 `done`이어도 대화상자가 떠 있을 수 있다(10절의 `/new`). **예외는 진행 중인 작업에 추가 제약을 보낼 때 하나다.** 상태가 `working`이어도 보낸다. 종류, pane, 작업 폴더, `focused` false, 화면에 대화상자가 없음은 그대로 확인한다. 보내는 것은 제약을 적은 파일의 경로 한 줄이다. `--wait`를 붙이지 않는다(3.3절 끝: 진행 중인 턴의 완료가 일치할 수 있다). seq는 바뀌지 않으니 보드의 `last_seq`는 그대로 둔다(10절).
2. PowerShell 도구에서, 작은따옴표로 감싼 한 줄만 보낸다. 그 줄에는 `/`, 백틱, `$`, 큰따옴표가 없어야 한다. 내용은 파일에 두고 경로만 보낸다. 경로는 `\`로 쓴다.
3. 보낸 뒤 상태가 `working`으로 바뀌었는지 보고 pane 내용을 읽어 전달을 확인한다. 재전송은 한 번까지다.
4. Tab(Codex의 대기열 입력)은 쓰지 않는다.
5. 완료는 Codex의 알림이 아니라 디스크에서 읽는다: 보고서가 있고, worktree가 깨끗하고, HEAD가 보고서의 커밋과 같다(`manager.md` 6절).
6. 기다림은 백그라운드 `herdr agent wait`로 한다.
7. 대화상자는 내용을 읽고 6절의 기준으로 판단한다. 일상적인 선택은 답하고 보드에 적는다. 그 밖은 답하지 않고 사용자에게 여쭙는다.
8. 사용자 지시 없이 세션, pane, 탭을 열거나 닫지 않는다. 계획이 승인한 것은 부트스트랩의 Codex 재시작 한 번이다.
9. Codex에게 턴 안에서 기다리라고 시키지 않는다. 막히면 중간 커밋, 보고, 종료다.

## 3. 보내기

### 3.1 한 줄 형식

```
[dev-a] T012 r1: D:\hbstudio-wt\coord\tasks\T012-csv\brief.md를 읽고 수행
[dev-a] T012 r2: D:\hbstudio-wt\coord\tasks\T012-csv\fix-r2.md를 읽고 수행
```

- 꼬리표 `[dev-a]`는 받는 개발자, `T012`는 작업, `r1`은 회차다. 가리키는 파일은 넘긴 뒤 바뀌지 않는 파일이어야 한다.
- 설명, 결함 내용, 여러 줄을 넣지 않는다. 전부 파일에 있다.

### 3.2 절차

전송은 `ops\dispatch.ps1`로 한다. 직접 `herdr agent prompt`를 치지 않는다. 진행 중인 작업에 추가 제약을 보낼 때만 직접 보낸다(2절 1번의 예외. 스크립트는 `working`이면 보내지 않는다). 스크립트는 화면의 대화상자를 확인하지 않는다. 실행하기 전에 2절 1번대로 화면을 읽는다.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File D:\hbstudio\ops\dispatch.ps1 -Target dev-a -Line '[dev-a] T012 r1: D:\hbstudio-wt\coord\tasks\T012-csv\brief.md를 읽고 수행' -ExpectSeq 31
```

`-ExpectSeq`는 보드 세션 표의 `last_seq`다. 그 창에 처음 보낼 때만 생략한다. 스크립트가 하는 일:

| 단계 | 내용 |
|---|---|
| 줄 검사 | 한 줄인지, 꼬리표 `[대상] `으로 시작하는지, 큰따옴표·백틱·`$`·`/`가 없는지 |
| 사전 확인 | `herdr agent get <pane>`: 종류 codex, 작업 폴더, `focused` false, 상태 `idle`/`done`, `state_change_seq`가 `-ExpectSeq`와 같음 |
| 전송(한 번) | `herdr agent prompt <pane> <줄> --wait --until working --until blocked --timeout 20000` |
| 확인 | 다시 `herdr agent get`, 그리고 `herdr agent read <pane> --source recent-unwrapped --lines 20`으로 pane 끝을 출력 |

| 종료 코드 | 출력 | 뜻 | 다음 행동 |
|---|---|---|---|
| 0 | `DELIVERED. Record seq N on the board.` | 상태가 `working`이거나 seq가 올랐다 | pane 끝에 보낸 줄이 있는지 본다. 보드를 `dispatched`로 고치고 `last_seq`를 적고 4절의 대기를 건다 |
| 2 | `REFUSED: <이유>` | 아무것도 보내지 않았다 | 이유를 푼다. `focused`면 기다리고 사용자에게 그렇게 말한다. seq가 다르면 pane을 읽어 그사이 무슨 일이 있었는지 확인한다 |
| 3 | `NOT CONFIRMED` | 보냈지만 전달을 확인하지 못했다. 전달되지 않았다는 증거가 아니다 | 3.3 |

### 3.3 전달을 확인하지 못했을 때

| pane에서 보이는 것 | 뜻 | 다음 행동 |
|---|---|---|
| 보낸 줄이 기록에 있고 Codex가 일하고 있다 | 전달됨 | 종료 코드 0과 같이 처리 |
| 보낸 줄이 입력란에 남아 있다 | Enter가 먹지 않았다 | `herdr agent send-keys dev-a enter`를 한 번 |
| 보낸 줄이 어디에도 없다 | 유실 | 스크립트를 한 번만 다시 실행한다(사전 확인부터 다시 한다) |
| 대화상자 | herdr는 `blocked`인 대상에 입력을 보내지 않는다(`agent_blocked`) | 6절 |
| 그 밖, 또는 한 번 재시도한 뒤에도 실패 | | 멈추고 사용자에게 알린다 |

`herdr agent prompt` 도움말의 요점: `--wait`는 5000ms 안에 `working`이나 `blocked`를 보지 못하면 `agent_prompt_stalled`를 낸다. 턴을 추적하지 않으므로 이미 `working`인 대상에 보내면 진행 중이던 턴의 완료가 일치할 수 있다. 그래서 `working`인 개발자에게는 보내지 않는다.

## 4. 기다리기와 읽기

```powershell
herdr agent wait dev-a --timeout 2700000                      # PowerShell 도구의 run_in_background로 실행
herdr agent read dev-a --source recent-unwrapped --lines 80   # 줄바꿈으로 잘리지 않은 최근 기록
herdr agent read dev-a --source visible                       # 지금 화면(대화상자 확인용)
```

- `--until`이 없는 `wait`는 `idle`, `done`, `blocked` 중 하나에서 끝난다. `--timeout`이 없으면 끝없이 기다린다. 45분(2700000ms)은 출발값이다. 실제 턴 길이를 보고 조정한다.
- 대기는 전달을 확인한 뒤에 건다. 그 전에 걸면 바뀌기 전의 `idle`에 바로 일치한다.
- `/new` 뒤의 첫 지시에서는 이름이 사라질 수 있다(10절). 그때는 대기를 pane id(예: `w1:p4`)로 걸고, 이름은 `herdr agent rename`으로 다시 붙인다.
- `ops\send-new.ps1`을 dot-source 하면 `Send-New <pane> <worktree> <예상 seq> <이름> <한 줄 지시>`가 새 대화로 보내는 절차를 한 번에 한다: 사전 확인, `/new`, "Where should the new conversation run?"의 1번(6절의 기준), 상태가 가라앉은 뒤 `ops\dispatch.ps1`로 전송, 이름 다시 붙이기. 그 질문이 아닌 대화상자가 보이거나 1번이 선택된 것을 확인하지 못하면 아무것도 누르지 않고 멈춘다. 답한 시각을 출력하므로 보드에 옮겨 적는다.
- 대기가 끝나면 상태별로 한다. `idle`·`done`: 인수 점검(`manager.md` 6절). `blocked`: 6절. timeout인데 `working`: HEAD(`git -C <worktree> rev-parse HEAD`)와 pane 끝 20줄을 적어 두고 대기를 다시 건다. 두 번 연속 변화가 없으면 사용자에게 알린다.
- 개발자는 턴을 끝낼 때 창 마지막 줄에 `REPORT T### rN <커밋> gate=PASS|FAIL`을 남긴다(`AGENTS.md` 7절). 이 줄은 단서일 뿐이다. 판단은 디스크에서 한다.
- `idle`인데 보고서가 없으면 80줄을 읽고 분류한다: MISROUTED·STALE 응답(5절), 매니저에게 한 질문, 오류로 중단, 보고 없이 끝냄. 분류한 내용을 보드에 적는다. 같은 지시를 그냥 다시 보내지 않는다.
- 상태가 `unknown`이면 `idle`로 취급하지 않는다. `herdr agent explain dev-a`로 감지 근거를 본다.
- Cargo의 `Blocking waiting for file lock`과 gpui 첫 빌드는 오래 걸려도 정상이다.

## 5. 개발자의 응답 MISROUTED와 STALE

| 응답 | 개발자가 그렇게 답하는 때 | 매니저의 처리 |
|---|---|---|
| `MISROUTED` | 꼬리표가 자기 이름이 아니다. 아무것도 하지 않는다 | 재전송하지 않는다. `herdr agent list`로 이름·pane·작업 폴더 대응을 다시 확인하고 원인을 보드에 적는다 |
| `STALE` | 이미 끝낸 회차의 지시다. 아무것도 하지 않는다 | 보드와 `tasks\`를 대조해 현재 회차를 바로잡는다 |

개발자 쪽 규칙은 `AGENTS.md` 0절에 있다. 이 응답은 사전 확인이 놓친 오전송을 막는 두 번째 장치다.

## 6. 대화상자와 한도

- 대화상자가 보이면(상태 `blocked`, `agent_blocked`, 또는 2절 1번의 화면 읽기) `herdr agent read <대상> --source visible`로 내용을 읽는다.
- **매니저가 판단해 답한다.** 사용자 허락(2026-11-16): `/new`의 대화상자에 대해 "너가 항상 눌러도 돼", 이어서 "너가 알아서 판단하에 누르면돼". 판단의 기준은 이렇다.
  - 답하는 것: 작업을 계속하는 데 필요한 일상적인 선택이고, 답이 이 PC의 배치와 절차에서 하나로 정해지는 것. 지금까지의 예: `/new` 뒤 "Where should the new conversation run?"의 1번(현재 worktree 유지), `D:\hbstudio-wt\dev-a`와 `dev-b`의 "Trust this folder?"의 1번.
  - 답하지 않고 사용자에게 전하는 것: 비용, 계정, 설치 상태를 바꾸거나 되돌릴 수 없는 것. 한도 신호인 모델 변경, 업데이트 설치, 로그인과 결제, 파일 삭제나 덮어쓰기 확인, 처음 보는 종류라 결과를 알 수 없는 것.
  - 누르기 전에 화면이 그 대화상자이고 고르려는 항목이 선택되어 있는지 읽어서 확인한다. `focused`가 true면 누르지 않는다. 누른 뒤 화면을 다시 읽는다. 원문과 고른 답을 보드에 적는다.
- **"모델을 바꿀까요?"는 Codex 한도 신호다.** 답하지 않는다. 두 개발자 모두에게 배분을 멈추고, 보드 머리의 Codex 한도를 `신호 있음`으로 고치고, 사용자에게 알린다. 다시 시작할 시점과 방식은 사용자가 정한다.

## 7. 하지 않는 것

| 하지 않는 것 | 이유 |
|---|---|
| Tab으로 대기열에 넣기 | 낡은 지시가 나중에 실행된다 |
| Git Bash에서 보내기 | 계획이 PowerShell로 정했다. Bash는 인용과 경로 처리가 다르다 |
| 6절이 사용자에게 전하라고 한 대화상자에 답하기 | 사용자의 결정이다 |
| pane을 읽지 않고 재전송 | 같은 지시가 두 번 실행될 수 있다 |
| `focused`가 true인 창에 보내기 | 사용자가 입력 중일 수 있다 |
| `working`인 개발자에게 보내기 | 진행 중인 턴에 끼어든다 |
| `/`가 든 줄 보내기 | 계획 6.4가 금한다. 줄 머리의 `/`는 Codex 명령으로 해석된다. 예외는 둘뿐이다: 작업이 바뀔 때 새 대화를 여는 `/new`(계획 6.6의 "새 대화". 사용자가 2026-11-16에 묻지 않고 보내도 된다고 확인했다. 2026-11-16 관측: 새 대화가 바로 열리지 않고 어디서 실행할지 묻는 대화상자가 뜬다, 10절. 그 대화상자에는 매니저가 1번(현재 worktree 유지)으로 답한다, 6절. `/new`를 보낸 뒤 화면에서 그 대화상자와 1번이 선택된 것을 확인하고 `herdr agent send-keys <pane> enter`를 보낸다. 그 뒤 화면을 다시 읽어 새 대화가 열렸는지와 `git worktree list`의 수가 그대로인지 본다), 재시작 런북의 `/quit`(`setup.md` 4절. 부트스트랩 뒤의 재시작은 매번 사용자에게 여쭙는다). 둘 다 `ops\dispatch.ps1`이 거절하므로 2절 1번의 확인을 직접 한 뒤 `herdr agent prompt <pane> '/new'`로 보내고 pane을 읽는다 |
| `herdr pane send-text`·`run`으로 지시 보내기 | 재시작 런북에서 셸에 명령을 넣을 때만 쓴다 |
| Claude 창에 herdr로 입력하기 | 9절의 메시지를 쓴다 |

## 8. 실패 표

| 실패 | 대응 |
|---|---|
| 지시가 전달되지 않음(Enter 유실, 새 대화의 첫 지시) | 스크립트의 확인과 pane 읽기. Enter 한 번 또는 재전송 한 번. 읽지 않고 다시 보내지 않는다 |
| 낡은 지시가 나중에 실행됨 | `idle`·`done`일 때만 보낸다. Tab을 쓰지 않는다. 지시는 바뀌지 않는 파일을 가리킨다. 개발자가 `STALE`로 답한다 |
| 사용자가 같은 창에 입력 중 | `focused`가 false이고 `state_change_seq`가 그대로일 때만 보낸다. 아니면 기다리고 사용자에게 그렇게 말한다 |
| 긴 Codex 턴 | timeout 있는 백그라운드 대기, HEAD와 pane 끝으로 생존 확인. 두 번 변화가 없으면 사용자에게 |
| 개발자 세션의 맥락 압축 | 지시서가 디스크에 있다. 작업이 바뀔 때 새 대화로 시작시킨다 |
| 매니저 세션 초기화, herdr 재시작 | 역할 문서와 보드로 이어받는다. 전달 여부가 불명한 지시는 pane과 git을 보고 판단한다. 다시 보내서 확인하지 않는다 |
| 한도 신호 | 6절 |
| 다른 창으로 감 | 종류·pane·작업 폴더 사전 확인, 꼬리표와 `MISROUTED` |
| 개발자가 자기 worktree 밖에 씀 | 인수와 배분 때마다 main, 상대 worktree, 조율 폴더의 `git status`를 본다. 발견하면 배분을 멈추고 사용자에게 알린다. 매니저가 제품 코드를 고쳐 수습하지 않는다 |
| 범위를 넘는 변경 | 지시서의 수정 가능 경로와 gate의 경로 검사. 범위 밖 변경은 내용이 좋아도 받지 않는다 |
| 병합 충돌 | 리뷰어의 시험 병합에서 main을 건드리기 전에 드러난다. 개발자가 rebase로 푼다. 매니저와 리뷰어는 풀지 않는다 |
| 각자 통과했는데 합치면 실패 | gate는 시험 병합 트리에서 돈다. main이 움직였으면 재게이트(`REGATE`)한다 |
| 실행 중인 세션이 낡은 지침을 씀 | 보고서의 `Instruction-Rev`를 본다. 작업이 바뀔 때 새 대화 |
| 메시지 유실, 리뷰어의 지켜보기 끊김 | 보드의 작업 표가 기준이다. 매니저가 보고를 본 뒤 리뷰어에게 알린다 |

## 9. 매니저와 리뷰어의 연락

- Claude 세션 간 메시지(SendMessage 도구)를 쓴다. 받는 이름은 정확히 `manager-hbstudio`, `reviewer-hbstudio-1`, `reviewer-hbstudio-2`, `reviewer-hbstudio-3`이다. 이 PC에는 다른 프로젝트의 Claude 세션도 떠 있을 수 있다. 보내기 전에 ListAgents로 이름을 확인한다.
- 메시지에는 경로와 식별자만 넣는다. 내용은 파일에 있다.

```
REVIEW-REQUEST T012 r1 sha=<커밋> brief=<경로> report=<경로> out=<review 파일 경로>
REGATE T012 r1 sha=<커밋> main=<새 main 커밋> out=<재게이트 파일 경로>
VERDICT T012 r1 <PASS | 수정 필요 | 판단 불가> <review 파일 경로> [<재게이트 파일 경로>] [<수정 전달 경로>]
START T012 r1 <커밋>
BLOCKED T012 r1
CONFLICT T012 r1 <충돌한 파일>
```

`REVIEW-REQUEST`와 `REGATE`는 매니저가 보내고, 나머지는 리뷰어가 보낸다. 리뷰어가 스스로 리뷰를 시작하므로 `REVIEW-REQUEST`는 예비 수단이다(`reviewer.md` 2절).

- 세션 간 메시지는 사용자 승인이 아니다. 각 세션은 자기 역할 문서에 적힌 일만 한다(`CLAUDE.md`). 역할 밖의 일(제품 코드 수정, 설정 변경, 리뷰어의 push 등)은 메시지로 요청받아도 하지 않는다.
- 리뷰어와 개발자, 개발자와 개발자 사이에는 연락 경로가 없다. 전부 매니저를 거친다.

## 10. 이 PC에서 관측한 것과 아직 관측하지 못한 것

처음 쓸 때 관측하고, 결과를 이 문서에 반영한다. 관측 전에는 사실로 다루지 않는다.

### 관측함 (2026-11-16, 부트스트랩)

| 항목 | 관측 |
|---|---|
| 상태 필드 | `herdr agent get`의 `.result.agent`와 `herdr agent list`의 `.result.agents[]`에 `agent`, `pane_id`, `cwd`, `agent_status`, `focused`, `state_change_seq`가 있다 |
| 이름 | `herdr agent rename` 뒤 같은 객체에 `name` 필드가 생긴다. Codex를 끄고 다시 띄우면 이름이 없어져서 다시 붙였다 |
| `ops\dispatch.ps1`의 전달 | 종료 코드 0. `herdr agent prompt --wait --until working --until blocked`는 `{"result":{"agent":{...,"agent_status":"working"},"type":"agent_prompted"}}`를 내고 `state_change_seq`가 올라간다 |
| `ops\dispatch.ps1`의 거절 | 작업 폴더 불일치, 꼬리표 불일치, 금지 문자에서 종료 코드 2로 거절하고 아무것도 보내지 않았다 |
| Codex 0.167.0의 상태 전이 | 지시 뒤 `working`, 턴이 끝나면 `done`(읽지 않은 완료). 사전 확인은 `idle`과 `done`을 모두 받는다 |
| 한글이 든 한 줄 | 깨지지 않고 도착했다. 읽을 때는 `[Console]::OutputEncoding`을 UTF-8로 두어야 한글이 보인다 |
| 답 읽기 | Codex의 답은 `herdr agent read <대상> --source visible`에 보인다. 빈 줄이 많아서 비어 있지 않은 줄만 걸러 읽는다 |
| `/quit` | `herdr agent prompt <pane> '/quit'`로 Codex가 끝나고 셸로 돌아왔다 |
| 폴더 신뢰 대화상자 | 새 폴더에서 처음 띄우면 "Trust this folder?"가 뜨고 `blocked`로 잡힌다. `herdr agent send-keys <pane> enter`로 1번을 골랐다(사용자 허락 범위는 `setup.md` 4절) |
| 시작 직후의 `wait` | Enter 직후 몇 초는 `agent_not_found`가 난다. 10초쯤 뒤에 건다 |
| `/new` (Codex 0.167.0) | `herdr agent prompt <pane> '/new'`는 명령으로 처리된다. 바로 새 대화가 열리지 않고 "Where should the new conversation run?"(1. Use current Git worktree / 2. Create new Git worktree, enter select · esc back) 대화상자가 뜬다. herdr 상태는 `blocked`가 아니라 `done` 그대로이고 `state_change_seq`도 바뀌지 않는다 |
| `/new` 대화상자에서 Enter | 1번이 선택된 상태에서 `herdr agent send-keys <pane> enter`를 보내자 새 대화가 열렸다(dev-b, 22:50). `state_change_seq`가 89에서 128로 올랐고 상태는 `done`이었다. worktree 수(5)와 브랜치는 그대로였다. 대화상자는 `/new`를 보낸 뒤 한 시간 넘게 떠 있었고 그동안 저절로 닫히지 않았다 |
| 같은 대화에 다음 작업 보내기 | `/new` 없이 `ops\dispatch.ps1`로 다음 지시를 보냈고 전달됐다(T003 뒤 T001 r2, T003 r2, T005). 대화상자에 답할 수 없던 동안의 임시 방식이었다 |
| 인자 없는 `ccodex`로 다시 띄우기 | `/quit` 뒤 셸에 `ccodex`를 넣어 다시 띄웠다(dev-a). 이름이 없어져 다시 붙였다. 하단 표시는 "GPT-6-Astra xhigh"였다 |
| 백그라운드 `wait`의 일치 | 종료 코드 0과 `agent_info` JSON을 낸다 |
| 개발자의 데스크톱 자동화 | T002에서 개발자가 창을 확인하려고 computer-use로 창 활성화, Alt+F4, 닫기 클릭을 시도했다. 그 뒤 `AGENTS.md` 3절(Instruction-Rev 3)이 입력 합성을 금지한다 |
| 에이전트 실행과 사용자 설정 | T003의 스파이크가 띄운 Claude·Codex 세션은 사용자의 기존 설정에 있는 MCP 서버를 함께 띄웠다. 실제 에이전트를 띄우는 작업은 사용자 결정(보드의 결정 대기) 전에는 배분하지 않는다 |
| `ops\dispatch.ps1`의 종료 코드 3 | 2026-11-16 23:51 dev-a. `/new` 직후의 첫 지시에서 `NOT CONFIRMED`가 나왔다. 몇 초 뒤 pane을 읽으니 보낸 줄이 기록에 있고 상태는 `working`이었다. 다시 보내지 않았다. 새 대화의 첫 지시는 상태가 바뀌는 데 스크립트의 대기(`--wait`의 5000ms)보다 오래 걸릴 수 있다. 3.3절대로 처리하면 된다 |
| 새 대화 직후의 `state_change_seq` | 대화상자에서 Enter로 새 대화가 열리면 seq가 오른다(2026-11-16 22:50 dev-b: 89 → 128). 그 직후에도 한 번 더 바뀔 수 있다. 2026-11-17 01:23 dev-b. 대화상자 Enter 뒤에 읽은 값으로 dispatch.ps1을 부르니 종료 코드 2였다. 화면을 읽고 seq를 다시 읽으니 255였고, 3초 뒤에도 같아서 그 값으로 보내 256으로 전달됐다. 그 뒤로는 seq가 두 번 연속 같을 때까지 기다렸다가 보낸다 |
| 새 대화의 첫 지시 | 유실된 적은 없다(2026-11-16 23:51 dev-a, 2026-11-17 00:31·01:23 dev-b). 다만 위의 두 경우처럼 전달 확인이 늦거나 사전 확인에 걸린다 |
| `/new` 뒤 herdr 이름 | 2026-11-16 23:12 dev-b. 새 대화의 첫 지시가 시작되자 `rename`으로 붙인 이름이 사라졌다(세션 id가 바뀜). 전송은 됐지만 이름으로 건 `herdr agent wait dev-b`가 `agent_not_found`로 바로 끝났다. `herdr agent rename w1:p4 dev-b`로 다시 붙이고 대기는 pane id로 다시 걸었다. `/new` 뒤에는 첫 지시를 보낸 다음 이름을 확인해 다시 붙이고, 대기는 pane id로 건다 |
| `/new` 대화상자에 답한 횟수 | 2026-11-16 22:50부터 2026-11-17 00:31까지 여섯 번(dev-a, dev-b) 모두 1번 "Use current Git worktree"로 답했다. worktree는 늘지 않았다 |
| 작업 중인 창에 한 줄 더 보내기 | 2026-11-17 00:00(dev-b T007)과 00:38(dev-b T009). 상태가 `working`일 때 `herdr agent prompt w1:p4 '<추가 제약 파일 경로>'`를 `--wait` 없이 보냈다. 화면에 그 줄이 뜨고 진행 중인 작업은 계속됐다(seq 207 그대로). 개발자는 그 줄을 진행 중인 작업의 추가 지시로 받았다. 2절 1번의 예외로 둔다 |

### 아직 관측하지 못함

| 항목 | 확인할 것 |
|---|---|
| `herdr agent prompt --wait`의 실패 | `agent_prompt_stalled`, `timeout`, `agent_blocked`의 실제 출력과 종료 코드 |
| `state_change_seq` | 사용자가 입력란에 글자만 쳤을 때도 바뀌는지. 바뀌지 않으면 사전 확인이 그 경우를 잡지 못한다 |
| 한도 대화상자 | "모델을 바꿀까요?"가 `blocked`로 잡히는지와 실제 문구 |
| 백그라운드 `wait`의 timeout | timeout일 때의 출력과 종료 코드 |
