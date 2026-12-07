# 주도 세션의 절차

주도 세션(`D:\hbstudio`에서 연 Claude 세션, Fable 5.2)이 이행을 어떻게 굴리는지 정한다. 새 세션이 이 문서와 보드만 읽고 이어받을 수 있어야 한다. 처음 행동하기 전에, 그리고 대화가 압축된 뒤마다 처음부터 끝까지 읽는다.

- 근거는 [설계 12장](../design/12-migration.md)과 [ADR 0017](../adr/0017-single-lead-session.md)이다. 다르면 설계가 맞다. ADR 0017의 꾸러미 흐름 가운데 별도 검토와 재검토는 [ADR 0026](../adr/0026-light-process-and-stage-3-first.md)이 좁혔고, 꾸러미의 gate를 언제 돌리는지는 [ADR 0073](../adr/0073-faster-package-checks.md)이, 전체 gate를 조용할 때 돌리는 것은 [ADR 0074](../adr/0074-quiet-full-gate.md)가 정했다.
- 꾸러미의 흐름과 파일 형식은 [workflow.md](workflow.md), 이 PC의 배치는 [setup.md](setup.md), 에이전트의 규칙은 [AGENTS.md](../../AGENTS.md)에 있다.
- 도구의 동작은 [tools/README.md](../../tools/README.md)가 원천이다. 이 문서의 명령 줄이 도구와 다르면 도구가 맞고, 이 문서를 고친다.

## 1. 하는 일과 하지 않는 일

하는 일: 소유자와의 소통. 설계와 계약의 수락. 꾸러미 쓰기(`brief.md`, `scope.txt`). worktree 만들기와 에이전트 띄우기. 인수 점검과 지적의 판정. main 병합, 전체 gate, push. 보드와 결정 기록.

| # | 하지 않는 것 | 대신 |
|---|---|---|
| 1 | 제품 코드, 시험, fixture를 쓰지 않는다. 계약, 골격, 문서의 초안도 에이전트가 쓰고 주도 세션은 수락한다. 크레이트를 들일 때 뿌리 `Cargo.toml`, `Cargo.lock`, `tools\policy\layers.json`을 고치는 것도 계약 꾸러미의 에이전트다(4절) | 꾸러미로 맡긴다 |
| 2 | 지시에서 설계를 처방하지 않는다: 계약에 없는 타입, 함수 이름, 내부 구조, 고치는 방법 | 문제, 목표, 계약, 수용 기준을 준다(5절) |
| 3 | 별도 검토가 붙는 꾸러미는 검토의 `PASS` 없이 병합하지 않는다. 별도 검토가 붙는 것은 장비 안전과 프로토콜에 닿는 크레이트뿐이고, 그 밖은 핵심 gate와 인수 점검으로 병합한다. 수정 회차 뒤에는 재검토가 없다([ADR 0026](../adr/0026-light-process-and-stage-3-first.md)). 차단 결함을 면제하지 않는다 | 차단의 면제는 소유자만 한다 |
| 4 | 병합 충돌을 손으로 풀지 않는다 | 병합을 물리고 꾸러미를 다시 자른다(10절) |
| 5 | 검토 에이전트에게 자기 결론을 넘기지 않는다 | 경로와 커밋만 준다(7절) |
| 6 | 되돌릴 수 없는 일을 권장값으로 하지 않는다(가지와 태그의 삭제, 커밋되지 않은 것이 있는 worktree의 제거 등) | 소유자의 답을 기다린다(13절) |
| 7 | `git stash`, gc, prune, main의 강제 push를 하지 않는다. 툴체인을 설치하거나 지우지 않는다 | |
| 8 | 데스크톱에 입력을 합성하지 않고, 화면을 읽는 도구를 쓰지 않고, GUI 프로그램을 띄우지 않고, 실장비를 찾지 않는다. 예외는 [ADR 0051](../adr/0051-ui-overhaul-in-one-codex-session.md)의 GUI 실물 확인(찍기만)을 허락한 꾸러미의 리뷰다: 그 꾸러미의 worktree에서 지은 창을 띄우고 그 창 하나만 찍는다 | 소유자 확인 지점에 올린다(12절) |
| 9 | 다른 세션에 일을 보내지 않는다. 피벗 전의 세션과 worktree는 얼어 있다. 예외는 소유자 지시로 구현을 맡은 Codex 세션이다: [ADR 0033](../adr/0033-codex-session-for-stage-3.md)의 S3-X, [ADR 0035](../adr/0035-stages-4-to-7-in-one-codex-session.md)의 S47-X(정리의 코드 몫과 4~7단계), [ADR 0051](../adr/0051-ui-overhaul-in-one-codex-session.md)의 UIX(화면 다듬기의 뼈대), 소유자가 더 연 둘째 Codex 세션의 UIX-B(내용 화면, 소유자 지시 2026-11-29. 소유자 리뷰 회차의 고침은 두 세션이 나눠 했다, [ADR 0054](../adr/0054-owner-review-of-the-ui-overhaul-and-zoom-keys.md)의 결정 6), 같은 두 Codex 세션의 두 번째 블랙박스 검토 BB2와 그 고침 BB2-FIX(소유자 지시 2026-11-30). 설계 [README](../design/README.md)의 D3와 같다. 지시나 판정의 경로를 든 글을 herdr의 `agent prompt`로 보낸다 | 에이전트를 띄운다 |

## 2. 세션을 시작할 때

읽는 순서: `CLAUDE.md` → 이 문서 → `D:\hbstudio-wt\coord\BOARD.md` → [docs/design/README.md](../design/README.md). 그다음 보드를 실제 상태와 대조한다. 전부 읽기 전용이다.

처음 이어받는 세션은 [handover.md](handover.md)(기준 커밋에서 끝난 것, 열린 일, 처음 할 명령)와 [코드 지도의 색인](../architecture/code-map/README.md)(크레이트 표, 기능에서 코드로, 고치는 법)도 읽는다.

```powershell
git -C D:\hbstudio status --porcelain
git -C D:\hbstudio log --oneline --first-parent -10
git -C D:\hbstudio worktree list
git -C D:\hbstudio branch --list 'pkg/*'
git -C D:\hbstudio-wt\coord status --porcelain
Get-ChildItem D:\hbstudio\.git\hbs-build-tokens
(Get-PSDrive D).Free / 1GB
powershell -NoProfile -ExecutionPolicy Bypass -File D:\hbstudio\ops\worktree.ps1 -Action Hook -DryRun
```

| 대조 | 볼 것 |
|---|---|
| 보드의 꾸러미 표와 `packages\`, `pkg/*` 가지 | 상태마다 있어야 할 파일(보고서, 검토)과 커밋이 있는가 |
| main의 최근 병합과 보드의 `merged` | 병합이 보드에 빠졌거나 반대인가 |
| 조율 worktree의 `status` | 커밋하지 않은 새 파일(인수하지 않은 보고서와 검토) |
| worktree 목록 | 보드에 없는 꾸러미 worktree, 더러운 worktree |
| 빌드 자리 폴더 | 남아 있는 자리 파일. 주인이 사라진 자리는 다음 cargo가 스스로 치운다. 손으로 지우지 않는다 |
| 디스크 여유 | 30 GB 문턱까지 얼마나 남았는가(16절) |
| 커밋 hook의 설치본 | 원본(`ops\hooks\pre-commit`)과 같은가. 마지막 명령이 `[worktree] hook already installed: …` 한 줄만 찍으면 같다. `> copy …` 줄을 찍으면 다르다(`-DryRun`이라 복사하지는 않는다). 다르면 꾸러미 worktree를 만들거나 에이전트를 띄우기 전에 6절의 준비를 한다 |

- 보드가 `packages\`나 git과 다르면 그쪽이 맞다. 보드를 고친다.
- 에이전트는 대화가 끊기면 없다. 꾸러미의 상태는 디스크에서 읽는다. `running`인데 보고서가 없으면 worktree의 커밋과 변경을 보고, 같은 worktree에서 같은 지시로 다시 띄울지 정한다.
- 마지막으로 소유자에게 알린다: 지금 단계, 어긋나 있던 것과 바로잡은 것, 답을 기다리는 결정.

## 3. 단계와 물결

단계는 0~7이다([설계 12장](../design/12-migration.md)). 지금 단계와 꾸러미의 상태는 보드에 있다.

한 단계는 이렇게 간다.

1. **계약을 먼저 병합한다**(4절). 그 단계의 계약 목록은 [interfaces.md](../architecture/interfaces.md) 3장에 있다.
2. **물결로 나눈다.** 상류가 병합된 뒤에 하류가 시작한다. 한 물결의 꾸러미는 범위가 겹치지 않고 동시에 돈다. 단계마다 병합이 두세 번 있다. 꾸러미, 차선, 수용은 설계 12장의 단계별 표가 정한다.
3. **병합하면 전체 gate를 돌린다**(10절).
4. **문서 꾸러미가 단계마다 하나 있다.** 화면을 만드는 단계의 앞 단계에서 Zed 기준 참고서에 그 화면의 절을 더한다([ux.md](../spec/ux.md) 12절). 편집기, 문서 탭, 명령 팔레트의 절은 1단계의 G 차선 꾸러미를 띄우기 전에 썼다(참고서 8~11절). 완성의 절은 2단계 앞에 썼다(참고서 12절).
5. **단계를 끝낸다.** 마지막 병합에서 `-StageEnd`를 붙인 전체 gate와 그 단계의 시나리오 하나를 돌린다. 단계 전체를 보는 검토 하나를 둔다. 별도 검토가 없는 꾸러미의 계약 위반이나 정직성 낱말은 이 검토가 본다([ADR 0026](../adr/0026-light-process-and-stage-3-first.md)). 프로토콜 묶음을 동결한다(11절). 2~6단계면 화면 확인표를 소유자에게 낸다(12절). worktree를 clean한다(16절). 수용 체크리스트([requirements.md](../spec/requirements.md) 4장)와 보드를 고치고 push한다.

- 안전 관문(3단계)이 전부 통과하기 전에는 실장비 연결과 무장이 꺼져 있다. 켜는 것은 관문을 통과한 커밋이다(3단계 S3-ON). 관문의 결함 장치와 쌍둥이의 결함 모드는 엔진을 구현한 에이전트와 다른 에이전트에게, 계약 글만 주고 맡긴다. 3~7단계는 소유자가 이 규칙을 면제했다: 같은 Codex 세션이 계약 글대로만 짓고, 단계 검토의 결함 장치 렌즈가 엔진·링크 소스를 읽지 않고 대조한다([ADR 0034](../adr/0034-fault-devices-in-the-same-session.md), [ADR 0035](../adr/0035-stages-4-to-7-in-one-codex-session.md)).
- 0단계는 예외였다. worktree 도구가 생기기 전이라 에이전트들이 `D:\hbstudio`의 작업 트리를 경로 범위로 나눠 직접 고쳤고 주도 세션이 꾸러미별로 커밋했다. 1단계부터는 이 문서의 절차를 쓴다.
- 0단계는 수용 체크리스트의 0단계 항목 다섯(ACC-0.1~0.5)이 모두 닫히면 끝난다. ACC-0.4는 그 가운데 하나이고 꾸러미 S0-5의 수용이다: "O8의 답이 문서에 적혔다. O1은 기본값과 새 기한이 문서에 적혔다"([ADR 0024](../adr/0024-stage-0-closing-decisions.md)). 소유자의 장비 목록 없이 0단계를 닫았다(2026-11-19). 다섯 항목이 모두 닫히기 전에는 0단계를 끝났다고 적지 않는다.
- O8: 답을 받았다(2026-11-19). 피벗 전 worktree 다섯 곳의 target을 지웠다(ADR 0024).
- O1: 타입 집합은 기본 다섯(supply, relay, debugger, console, can)으로 간다. 소유자의 장비 목록(모델과 연결 방식)은 아직 받지 않았다. 그 기한이던 "4단계의 꾸러미를 자르기 전"([ADR 0030](../adr/0030-stage-3-without-devices.md)의 결정 7)은 지났다: 3단계는 장비 없이 가상 환경으로 검증했고(ADR 0030), 4~7단계도 장비와 장비 목록 없이 끝났다. 목록이 필요한 4단계 꾸러미 둘(소유자 장비의 기술 파일 S4-N4, VISA 대비책 S4-N5)은 하지 않았다([ADR 0035](../adr/0035-stages-4-to-7-in-one-codex-session.md)의 결정 7). 실장비 확인(ACC-4.3, ACC-4.4, ACC-5.2, ACC-7.3)은 목록과 장비가 생긴 뒤의 소유자 몫이다([수용 체크리스트](../spec/requirements.md#4-수용-체크리스트)).
- O1의 타입 집합은 0단계부터 기본 다섯이었고, 2단계의 계약(타입 파일 전부)이 병합되기 전까지는 소유자의 답으로 바뀔 수 있었다. 1~3단계는 장비 목록 없이 갔다. 3단계 물결 4(`hbs_transport` 1부, `hbs probe`)도 메모리 안의 바이트 상대와 루프백으로 검증했고, 기술 파일은 일반 꼴과 템플릿뿐이었다(ADR 0030). 읽기 전용 탐침의 장비와 소유자 장비의 기술 파일은 목록이 온 뒤 그 목록에서 고른다. 3단계 끝에 하려던 읽기 전용 탐침은 장비가 생길 때까지 미뤘다(ADR 0030의 결정 6). 주도 세션은 3단계를 시작할 때 소유자에게 다시 물었고, 답이 ADR 0030이다(13절).

## 4. 계약이 먼저다

단계를 시작하기 전에 그 단계의 계약을 병합한다. 그래야 하류 꾸러미의 시험이 상류의 구현을 기다리지 않는다.

| 구성 | 내용 |
|---|---|
| 설명 문서 | `docs\interfaces\<이름>.md`. 보장하는 것, 호출자가 가정하면 안 되는 것, 설계의 어느 절에서 왔는지 |
| 컴파일되는 골격 | 타입과 trait뿐이다. 본문이 필요한 자리는 "이 단계에 없음"이라는 타입 있는 오류 하나를 돌려준다 |
| fixture | 손으로 만든 값이다. 빌더로 만들고 상류 로직을 부르지 않는다. 계약이 손으로 쓰는 기준은 크레이트 사이를 넘는 단계의 시나리오(시나리오 파일, 기록, 대화록, 그 계획과 사건 fixture)뿐이다. 한 크레이트 안에서 닫히는 사례는 그 크레이트의 구현 꾸러미가 계약 문서에서 시험으로 쓴다([ADR 0026](../adr/0026-light-process-and-stage-3-first.md)) |

- **"이 단계에 없음" 오류.** 식별자는 `NotInThisStage`다(`tools\policy\names.json`의 `stageStubMarker`). 필요한 크레이트가 오류의 한 갈래로 정의하고, 마지막 골격 자리를 채우는 꾸러미가 그 갈래를 없앤다. gate는 `.rs` 파일에서 이 식별자를 매번 세고, `-Mode full -StageEnd`는 하나라도 남아 있으면 실패한다.
- **크레이트를 들이는 일은 계약 커밋이 한다.** 크레이트는 계약 커밋으로만 작업공간에 들어온다. 3단계에는 두 차선의 비계 꾸러미 하나(S3-C0)가 새 크레이트를 모두 들인다([ADR 0032](../adr/0032-stage-3-contract-decisions.md) A). 같은 커밋이 크레이트를 뿌리 `Cargo.toml`, `Cargo.lock`, `tools\policy\layers.json`에 넣는다. 순서는 `tools\README.md`의 "Adding a crate"다.
- **그 세 파일을 고치는 것은 계약 꾸러미의 에이전트다.** 계약 꾸러미의 범위 파일은 세 파일을 `protected`로 정확히 적는다. 주도 세션은 수락하고 병합한다. 병렬 worktree는 그 파일들을 건드리지 않는다. 이 파일들을 고치는 꾸러미는 한 번에 하나만 돌린다.
- **의존성을 바꾸면 `vendor\`와 `third-party\`도 다시 쓴다(판정 J79, J98).** 주도 세션은 `Cargo.lock`을 바꾸는 꾸러미의 범위 파일에 `path vendor/**`, `protected .cargo/config.toml`, `path third-party/**`를 둔다. `vendor/`는 `path vendor/**` 그 자체로만 허락된다([AGENTS.md](../../AGENTS.md) 7절). 그 꾸러미의 에이전트는 같은 꾸러미에서 다음 순서로 돌린다.
  1. `.\tools\vendor.ps1`: `vendor\`와 `.cargo\config.toml`을 다시 짓는다
  2. `.\tools\third-party.ps1`: 실행 파일이 링크하는 외부 패키지의 목록과 본문을 다시 쓴다
  3. gate

  빠뜨리면 gate의 `vendor` 단계나 `layers` 단계가 어긋남으로 실패한다. 새 패키지를 받는 동안만 네트워크를 쓰는 절차는 `tools\README.md`의 "Vendored sources"에 있고, 목록은 같은 문서의 "Third-party licenses"다([ADR 0055](../adr/0055-vendored-dependencies.md)).

  **받기 단계의 네트워크(주도 세션의 결정, 판정 J109).** `Cargo.lock`을 바꾸는 꾸러미는 그 `brief.md`가 받기 단계를 명시해 허락할 때만 네트워크를 쓴다. 받는 곳은 crates.io의 색인과, 바뀐 `Cargo.lock`이 커밋(`rev`)으로 고정한 git 출처뿐이다. 그 가운데 Windows 그래프에 드는 출처는 `deny.toml`의 `[sources]`(`allow-registry`, `allow-git`)가 허락해야 하고, gate의 deny 검사가 그것을 본다(판정 J111). 받는 동안만 `.cargo\config.toml`의 `[net]`과 `[source…]`를 빼고, 끝나면 `tools\vendor.ps1`이 그 글을 다시 쓴다(`tools\README.md`의 "Vendored sources"). 시험이 바깥 네트워크를 쓰지 않는다는 [AGENTS.md](../../AGENTS.md) 3절은 그대로다.
- 계약의 초안도 에이전트가 쓴다. 수락은 주도 세션이 한다. 수락한 뒤 전체 gate를 돌린다.
- 계약이 병합되기 전에는 그 계약에 기대는 꾸러미를 띄우지 않는다. 병합하면 [interfaces.md](../architecture/interfaces.md)의 상태를 "골격 병합"으로 고친다.
- 병합된 계약을 바꾸는 것은 계약 변경 꾸러미뿐이다. 기능 꾸러미에 끼워 넣지 않는다. 기준 파일을 다시 만드는 것도 계약 변경 꾸러미뿐이다.
- 프로토콜 계약의 규범은 손으로 쓴 기준 대화록과 적합성 벡터다. 시험 대상 코덱이 뱉은 것을 기준으로 삼지 않는다. 전송 필드 이름을 정하는 계약 꾸러미가 `tools\policy\wire-fields.txt`를 채운다.

## 5. 꾸러미 쓰기

꾸러미 폴더는 `D:\hbstudio-wt\coord\packages\<id>\`다. 형식은 [workflow.md](workflow.md) 2~4절이다.

**brief.md.** 절은 문제, 목표, 필독, 계약과 접점, 범위 밖, 수용 기준, 추측 금지, 보고다.

- 구현 에이전트는 `AGENTS.md`와 지시 하나로 일한다. 필요한 문서와 절을 "필독"에 적는다.
- 수용 기준은 번호를 붙인, 크레이트 밖에서 관찰되는 문장이다. 자동 시험으로 닫혀야 한다. 사람, 장비, 스크린샷, 합성 입력, sleep이 필요한 기준은 쓰지 않는다. 눈으로 봐야 하는 것은 소유자 확인 지점으로 보낸다.
- 처방하지 않는다. 계약에 없는 타입 이름, 함수 이름, 내부 구조, 구현 단계, 고치는 방법을 쓰지 않는다. 계약의 공개 표면은 인용해도 된다.
- 설계와 계약이 정하지 않은 것을 이 꾸러미가 만날 것 같으면 "추측 금지"에 적는다. 값을 지어 주지 않는다.
- 크기는 크레이트 하나쯤이다. 설계 12장의 표가 꾸러미를 나눴다. 한 번에 끝나는 크기로 작게 자른다([ADR 0073](../adr/0073-faster-package-checks.md)의 결정 3).

| | 수용 기준 | 판단 |
|---|---|---|
| 나쁨 | "`parse(bytes) -> Result<Script, ParseError>`를 만들고 줄은 `Vec<Line>`에 담는다" | 타입과 함수와 내부 구조를 정했다. 크레이트 밖에서 관찰할 수도 없다 |
| 좋음 | "설계 6.11절의 시나리오 S1 파일을 해석해 그대로 직렬화하면 입력과 바이트 단위로 같다. 깨진 줄 하나가 든 파일은 진단 하나를 내고 그 줄의 원문이 남는다. 이를 확인하는 시험이 핵심 gate에서 돈다" | 입력과 관찰 결과만 말한다. 근거가 설계에 있다. 만드는 방법은 에이전트가 정한다 |

**scope.txt.** 넘기기 전에 본다.

- `base`는 그 꾸러미가 기대는 계약이 든 main 커밋의 전체 id(소문자 40자리)다.
- `path`의 glob이 같은 물결의 다른 꾸러미와 겹치지 않는다.
- 보호 경로는 `protected`로 정확한 경로를 적는다. glob은 보호 경로를 덮지 못한다.
- 그 꾸러미가 바꾸는 동작을 쓰는 하류 크레이트가 있으면 `crate`로 적어 그 시험도 돌게 한다.
- 화면 크레이트를 고치는 꾸러미에는 `crate hbs_cli`(언어 원본 시험, ADR 0073의 결정 2)와 `crate hbstudio`(화면을 조립한 시험, 주도 세션의 결정, 꾸러미 UXR-W3L 뒤)를 늘 넣는다.
- 에이전트가 도는 동안에는 고치지 않는다.

## 6. 차선, worktree, 빌드 토큰

| 차선 | 무엇 | worktree | 수명 |
|---|---|---|---|
| N | gpui 없는 크레이트. 빌드가 빠르다 | `D:\hbstudio-wt\n<숫자>` | 쓰고 버린다. 병합하면 지운다 |
| G | gpui 크레이트 | `D:\hbstudio-wt\g<숫자>` | 따뜻하게 둔다. 둘까지다. 다음 꾸러미로 돌려쓴다 |

worktree는 `ops\worktree.ps1`로만 만들고 지운다. `D:\hbstudio`에서, `.\ops\env.ps1`과 같은 PowerShell 호출 안에서 실행한다(rustup과 rustc가 PATH에 있어야 한다).

```powershell
Set-Location D:\hbstudio; .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Add    -Lane n1 -Package S1-1 -Base <40-hex>
powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Switch -Lane g1 -Package S2-1 -Base <40-hex>
powershell -NoProfile -ExecutionPolicy Bypass -File ops\worktree.ps1 -Action Remove -Lane n1
```

| 동작 | 하는 일 |
|---|---|
| `Add` | 차선 이름, 꾸러미 id, 기준 커밋, `pkg/<id>` 가지가 없는지, G 차선의 한도(둘), 디스크 여유(30 GB)를 확인한다. `git worktree add -b pkg/<id> <경로> <base>`를 하고, 툴체인 override를 걸고, 새 worktree에서 `rustc -vV`를 확인한다 |
| `Switch` | 깨끗한 따뜻한 worktree를 돌려쓴다: `git switch -c pkg/<id> <base>`. `target\`은 남는다 |
| `Remove` | worktree가 깨끗해야 한다. override를 풀고 `git worktree remove`를 한다. 가지는 남는다 |

- 어느 동작에나 `-DryRun`을 붙이면 바꾸지 않고 할 일만 찍는다. 처음 쓰는 동작은 먼저 `-DryRun`으로 본다. 거부하면 `[worktree] REFUSED: <이유>`를 찍고 종료 코드 1로 끝난다.
- worktree를 `D:\hbstudio` 안에 두지 않는다. cargo가 상위 폴더의 `.cargo` 설정을 합친다.
- 커밋 hook이 worktree와 가지의 짝을 강제한다([setup.md](setup.md) 5절). 설치본이 원본과 같을 때만 그렇다(아래의 준비).

**첫 꾸러미 worktree 앞의 준비.** 커밋 hook의 설치본은 저장소 밖의 상태라서 병합으로 따라오지 않는다. 첫 꾸러미 worktree를 만들기 전에 설치하고, clone한 뒤와 hook의 원본(`ops\hooks\pre-commit`)이 바뀐 뒤에 다시 설치한다.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File D:\hbstudio\ops\worktree.ps1 -Action Hook
```

- git은 원본의 위치를 읽지 않는다. 모든 worktree가 함께 쓰는 `D:\hbstudio\.git\hooks\pre-commit`이 설치본이다. 설치본이 원본과 다르면 이 명령이 복사하고 `[worktree] hook installed`를 찍는다. 다시 실행하면 `[worktree] hook already installed: …`를 찍어야 한다.
- 피벗 전의 설치본은 `n<숫자>`와 `g<숫자>`를 모르는 폴더로 보고 커밋을 거부한다. 설치하지 않으면 구현 에이전트의 첫 커밋([AGENTS.md](../../AGENTS.md) 8절 4번)이 막히고, hook은 건너뛸 수 없다(같은 문서 7절).
- `Add`, `Switch`, `Remove`를 처음 쓸 때는 같은 인자에 `-DryRun`을 붙여 먼저 본다. gate 자체 시험은 이 동작들을 `-DryRun`으로만 본다. 실제 실행은 1단계부터 주도 세션이 꾸러미마다 해 왔다([setup.md](setup.md) 7절).

**빌드 토큰.** cargo는 빌드 자리가 있어야 돈다. 자리는 모든 worktree를 합쳐 둘이다(`D:\hbstudio\.git\hbs-build-tokens\slot-1.lock`, `slot-2.lock`). gate의 cargo 단계와 `tools\cargo.ps1`이 자리를 잡는다. `cmd.exe`의 `tools\cargo.cmd`도 같은 두 자리를 같은 규칙으로 잡는다(ADR 0044). 다른 길로 cargo를 돌리지 않는다.

```powershell
.\tools\cargo.ps1 test -p hbs_text --all-features
.\tools\cargo.ps1 clippy -p hbs_text --all-targets --all-features '--' -D warnings
```

- 시험과 `clippy --all-targets`에는 gate처럼 `--all-features`를 붙인다. 없으면 열일곱 크레이트의 시험 대상이 `compile_error!`로 멈춘다(목록은 [tools/README.md](../../tools/README.md)의 Commands).
- 자리가 없으면 기다린다. 기다리기 시작할 때와 1분마다 자리의 주인(프로세스, worktree, 명령)을 찍는다. 60분이 지나면 실패한다.
- 자리를 내주기 전에 그 worktree가 있는 드라이브의 여유를 본다. 30 GB 아래면 빌드를 거부한다.
- 작업 수는 4로 고정이다([ADR 0073](../adr/0073-faster-package-checks.md)의 결정 5). 다른 `-j` 값과 `+toolchain`은 거부한다.
- 자리의 값과 하위 명령 목록은 `tools\lib\tokens.ps1`과 `tools\lib\TokenNative.cs`(`cargo.cmd`의 도우미) 두 곳에 있다. 바꾸는 꾸러미는 둘 다 범위에 넣는다. gate 자체 시험이 두 값이 같은지 본다.
- 컴파일하지 않는 하위 명령(`fmt`, `metadata`, `tree`, `deny`, `clean` 등)은 자리 없이 돈다.
- 글은 여럿이 동시에 써도 된다. 그래서 띄우는 에이전트 수는 자리 수보다 많아도 되지만, 대기가 60분 한도를 넘지 않을 만큼만 띄운다.

## 7. 에이전트 띄우기

| 역할 | 모델 | 비고 |
|---|---|---|
| 주도 세션 | Fable 5.2 | 설계와 판단 |
| 구현 에이전트 | Opus 5.5 | 꾸러미 하나, worktree 하나, 가지 하나 |
| 검토 에이전트 | Opus 5.5 | 구현 에이전트와 다른 에이전트. 별도 검토가 붙는 꾸러미(1절 3번)와 단계 끝의 단계 전체 검토(3절)에만 띄운다(ADR 0026) |

- 설계와 판단이 본문인 초안(설계 개정, 결정 기록, 규칙 문서)은 Fable 5.2 에이전트에 맡길 수 있다. 0단계의 문서 꾸러미가 그랬다. 그 밖의 구현과 검토는 Opus 5.5다.
- 에이전트는 역할 문서로 `AGENTS.md`와 `brief.md`만 읽는다. 띄우는 글에는 사실만 적는다.

구현 에이전트에게 주는 글:

```text
너는 hbstudio 꾸러미 <id>의 구현 에이전트다.
worktree: D:\hbstudio-wt\<n1 | g1>  (가지 pkg/<id>)
지시: D:\hbstudio-wt\coord\packages\<id>\brief.md
범위: D:\hbstudio-wt\coord\packages\<id>\scope.txt
보고: D:\hbstudio-wt\coord\packages\<id>\report.md
worktree 루트의 AGENTS.md를 끝까지 읽고 8절의 절차대로 한다.
```

검토 에이전트에게 주는 글:

```text
너는 hbstudio 꾸러미 <id>의 검토 에이전트다.
worktree(읽기만): D:\hbstudio-wt\<n1 | g1>   검토할 커밋: <40자리>
지시: D:\hbstudio-wt\coord\packages\<id>\brief.md
범위: D:\hbstudio-wt\coord\packages\<id>\scope.txt
보고: D:\hbstudio-wt\coord\packages\<id>\report.md
검토: D:\hbstudio-wt\coord\packages\<id>\review.md
worktree 루트의 AGENTS.md를 끝까지 읽고 9절의 절차대로 한다.
```

- 수정 회차에는 `수정: D:\hbstudio-wt\coord\packages\<id>\fix.md` 한 줄을 더한다.
- **검토 에이전트에게 넘기지 않는 것**: 주도 세션의 결론이나 기대하는 판정, 구현 에이전트의 대화와 요약, 어디가 의심스럽다는 귀띔. 검토가 볼 초점은 `brief.md`에 적는다. 그 글은 구현 에이전트도 읽는다.
- 구현 에이전트에게도 지시에 없는 설계를 글로 얹지 않는다. 더 줄 것이 있으면 `brief.md`를 고친 뒤에 띄운다.
- 에이전트의 마지막 줄(`REPORT …`, `REVIEW …`)은 신호다. 근거는 디스크다(8절).
- 에이전트가 `report.md`나 `review.md`를 쓰지 못하는 때가 있다. 그때는 주도 세션이 에이전트의 마지막 메시지를 그 파일에 옮기고, 옮겼다고 적는다. gate 출력은 원문 그대로 옮긴다.
- `WAIT <id>`로 끝난 턴은 끝난 꾸러미가 아니다. 전체 gate를 기다리는 것이고, 전체 gate가 끝나면 주도 세션이 깨운다(10절).
- 구현 에이전트가 `status: blocked`로 끝나면 질문을 풀고(지시 보완, 계약 변경, 소유자에게 질문) 같은 worktree에서 다시 띄운다.

## 8. 인수 점검

병합하기 전에 한다. 에이전트의 말이 아니라 디스크에서 읽는다.

```powershell
$wt = 'D:\hbstudio-wt\n1'; $pkg = 'D:\hbstudio-wt\coord\packages\S1-1'
Test-Path "$pkg\report.md"                         # 1. 보고서가 있다(에이전트가 쓰지 못했으면 옮긴 것, 7절)
git -C $wt status --porcelain                      # 2. 비어 있다(worktree가 깨끗하다)
git -C $wt rev-parse HEAD                          # 3. 보고서의 commit과 같다
git -C $wt symbolic-ref --short HEAD               # 4. pkg/<id>다
git -C D:\hbstudio-wt\coord status --porcelain     # 5. 이 꾸러미의 새 파일 말고 바뀐 것이 없다
```

이어서 본다.

- **gate를 바꾼 꾸러미만 핵심 gate를 main의 사본으로 다시 돌린다.** gate를 바꾼 꾸러미는 gate나 그 정책, `tools\`, `ops\`를 바꾼 꾸러미다([workflow.md](workflow.md) 1절). 그 밖의 꾸러미는 이 걸음 없이 병합하고 전체 gate 한 번으로 판정한다([ADR 0073](../adr/0073-faster-package-checks.md)의 결정 1, 10절). 정책과 훑기 도구는 실행한 `gate.ps1`이 든 저장소의 것이 쓰인다. 꾸러미가 고친 gate나 정책의 사본으로 그 꾸러미를 판정하지 않는다. 마지막 줄이 `[gate] PASS (core: …)`여야 한다. 자체 시험(`tools\test-gate.ps1`)도 통과해야 한다. 빌드는 그 worktree의 `target\`을 쓰므로 에이전트가 빌드한 것을 다시 쓴다.

```powershell
Set-Location D:\hbstudio; .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode core -Scope D:\hbstudio-wt\coord\packages\S1-1\scope.txt -Tree D:\hbstudio-wt\n1
```

- **보고서를 끝까지 읽는다.** `status`, `rev`(지금의 Instruction-Rev와 같은가), gate 출력 원문, "계약과 다른 점, 남은 것", "의존성과 lock 변경", "리드에게 요청".
- **검토 파일을 직접 읽는다**(별도 검토가 붙는 꾸러미). `reviewed_commit`이 보고된 커밋이고 `base`가 범위 파일의 것인가. 판정 한 줄로 판단하지 않고 결함과 "확인하지 못한 것"을 읽는다.
- **범위.** 보고된 커밋의 핵심 gate에서 `paths` 단계가 통과했는가. 범위 파일이 띄운 뒤에 바뀌지 않았는가. 보고의 gate가 `NOT-RUN`이면(수정 회차) `paths` 단계가 돌지 않았고 전체 gate에도 없다. 그때는 주도 세션이 병합 전에 아래가 찍는 경로가 모두 범위 파일 안인지 본다(ADR 0073의 결정 4).

```powershell
git -C $wt diff --name-only --no-renames <범위 파일의 base> HEAD
```

- **private 값.** 조율 worktree에 커밋하기 전에 새 파일에 사용자 경로나 실제 장비 값이 없는지 본다. gate의 훑기는 제품 저장소만 본다. 있으면 그 파일을 쓴 쪽을 다시 띄워 고치게 한다.

하나라도 어긋나면 병합하지 않는다. 통과하면 꾸러미 파일을 조율 worktree에 커밋한다.

```powershell
git -C D:\hbstudio-wt\coord add -- packages/S1-1
git -C D:\hbstudio-wt\coord commit -m 'S1-1: 보고와 검토 인수'
```

## 9. 판정과 수정 회차

- 지적의 판정은 주도 세션이 한다. 결함마다 받아들임, 기각(이유), 보류(후속 꾸러미) 가운데 하나다. 차단은 사실이 아닐 때만 기각한다. 차단의 면제는 소유자에게 묻는다.
- `수정 필요`: 받아들인 결함을 `fix.md`로 한 번 돌려보낸다([workflow.md](workflow.md) 7절). 전하는 것은 결함과 실패 방식뿐이다. 고치는 방법을 얹지 않는다. 고친 뒤에는 재검토 없이 주도 세션이 차이를 읽는다(ADR 0026). 수정 회차에는 핵심 gate를 돌리지 않는다: 에이전트는 바꾼 크레이트와 범위 파일의 `crate` 크레이트의 시험과 clippy, `fmt --check`를 돌리고 gate를 `NOT-RUN`으로 보고한다. 주도 세션은 바뀐 경로가 범위 파일 안인지 보고(8절의 「범위」) 병합하며, 병합 뒤의 전체 gate가 판정한다. gate를 바꾼 꾸러미(8절)는 예외다: 에이전트가 핵심 gate를 다시 통과시키고 주도 세션이 main의 사본으로 다시 돌린다([ADR 0073](../adr/0073-faster-package-checks.md)의 결정 4).
- 수정 회차 뒤에도 받아들인 결함이 남으면(재검토가 없으므로 주도 세션이 차이를 읽어 찾는다): 지시가 잘못된 것으로 본다. 수정 전달을 또 쓰지 않고 꾸러미를 다시 자른다. 새 id, 새 지시, 새 범위다. 옛 가지는 지우지 않는다.
- `판단 불가`: 검토 파일이 적은 원인을 먼저 푼다(계약의 모순, 소유자 결정, 보고의 어긋남).
- 경미한 결함은 병합을 막지 않는다. 후속 꾸러미 후보로 보드에 올린다.
- 구현 에이전트가 보고서에 낸 이의는 근거를 읽고 판정한다. 검토 에이전트와 구현 에이전트를 서로 말하게 하지 않는다.

## 10. 병합

인수 점검을 통과한 커밋만 병합한다. 가지 이름이 아니라 보고된 커밋을 병합한다. 별도 검토가 붙는 꾸러미는 그 커밋의 판정이 `PASS`이거나, 수정 회차의 커밋이면 주도 세션이 9절의 확인을 한 것이어야 한다([ADR 0026](../adr/0026-light-process-and-stage-3-first.md), [ADR 0073](../adr/0073-faster-package-checks.md)). 그 밖의 꾸러미는 구현 에이전트의 핵심 gate와 인수 점검으로 병합한다.

```powershell
git -C D:\hbstudio status --porcelain            # 비어 있어야 한다
git -C D:\hbstudio symbolic-ref --short HEAD     # main
git -C D:\hbstudio merge --no-ff -m 'S1-1: <제목>' <보고된 커밋>
```

- `--no-ff`로 꾸러미당 병합 커밋 하나다. squash와 fast-forward는 쓰지 않는다. 메시지는 15절을 따른다.
- 충돌하면 `git -C D:\hbstudio merge --abort`를 한다. 손으로 풀지 않는다. 한 물결의 꾸러미는 범위가 겹치지 않으므로 충돌은 꾸러미를 잘못 자른 신호다. 새 기준 커밋에서 다시 자른다.
- **병합하면 전체 gate를 돌린다.** 병합을 몇 개 모아 그 마지막 뒤에 한 번 돌려도 된다([ADR 0074](../adr/0074-quiet-full-gate.md)의 결정 3). 병합된 트리는 꾸러미마다의 핵심 gate가 본 트리와 다르고, main 사본 핵심 gate를 뺀 꾸러미와 수정 회차는 이 전체 gate가 판정한다([ADR 0073](../adr/0073-faster-package-checks.md)의 결정 1, 4).

```powershell
Set-Location D:\hbstudio; .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Mode full -StageEnd
```

- 둘째 줄은 단계의 마지막 병합에서 쓴다. 골격의 "이 단계에 없음" 오류가 남아 있으면 실패한다. 이때 그 단계의 시나리오 하나도 돌린다(설계 12장의 수용 칸).
- 전체 gate는 작업공간 전체를 빌드하고 빌드 자리 하나를 쓴다. `D:\hbstudio\target\`에 쌓인다.
- **조용할 때 돌린다**(ADR 0074). 전체 gate는 다른 worktree의 cargo와 시험이 돌지 않을 때 돌린다.
  - 시작하기 전에 도는 에이전트에게 청한다: 새 cargo를 시작하지 말고 글은 이어 쓰되, cargo가 필요해지면 `WAIT <id>`로 턴을 끝낸다. 전체 gate가 끝나면 깨운다.
  - 시작할 때 이미 도는 시험 하나는 전체 gate의 컴파일 단계와 겹쳐도 된다.
  - 전체 gate가 도는 동안 `D:\hbstudio`에 병합하거나 커밋하지 않는다. 하면 gate가 섞인 트리를 본다.
- **다음 꾸러미는 띄워도 된다.** 병합한 커밋에서 다음 꾸러미를 띄우는 데 전체 gate의 끝을 기다리지 않는다. 전체 gate가 도는 동안 띄우면 위의 청을 지시나 띄우는 글에 적는다.
- push는 전체 gate가 PASS인 뒤에만 한다(15절). 전체 gate가 실패하면 push하지 않는다. 원인이 된 꾸러미를 가려 고침을 연다. 고쳐질 때까지 다음 것을 병합하지 않는다.
- 병합한 뒤: N 차선의 worktree를 지운다(`-Action Remove`). G 차선의 worktree는 다음 꾸러미로 돌려쓴다(`-Action Switch`). 계약이면 [interfaces.md](../architecture/interfaces.md)의 상태를, 단계가 끝났으면 수용 체크리스트를 고친다. 보드를 고친다.
- 주도 세션이 main에 직접 커밋하는 것은 병합 커밋과 작은 갱신뿐이다: 상태 칸(접점 등록부, 수용 체크리스트, 결정 기록의 색인)과 gate 정책 파일의 조정. 크레이트를 들이는 변경은 조정이 아니다. 계약 꾸러미가 한다(4절). 직접 커밋한 뒤에도 전체 gate를 돌린다. 그 밖의 글과 코드는 꾸러미로 한다.

## 11. 프로토콜 묶음의 동결

프로토콜은 메시지 묶음별로, 실제 소비자가 써 본 뒤에 동결한다.

| 묶음 | 담는 것 | 골격을 병합하는 때 | 동결하는 때 |
|---|---|---|---|
| A | 열기, 호출, 안전 계획, 안전, 기록 핵심 | 1단계 앞 | 1단계 뒤 |
| B | 스트림, credit, 장벽, 워터마크 | 2단계 앞 | 2단계 뒤 |
| C | 제어 메시지와 장비 쪽 멤버 가운데 3단계에 실제 소비자가 있는 것. 디버그 메시지는 5단계, `driver.discover`, 벤치 세션의 제어, "안전 상태로"는 4단계에 자라는 규칙으로 더한다 | 3단계 앞 | 3단계의 안전 관문 뒤. 뒤에 더한 멤버는 그 단계 끝 |
| D | `command.run` | 5단계 앞 | 5단계 뒤 |

- 동결은 [interfaces.md](../architecture/interfaces.md)의 상태를 "동결"로 고치는 것이다. 그 뒤로 그 묶음의 메시지를 바꾸는 것은 계약 변경 꾸러미뿐이고, 기준 대화록과 기준 파일의 판 필드가 함께 바뀐다.
- 묶음은 한 타입만 보고 얼리지 않는다. 바깥 팩 fixture(`demo` 팩)가 2, 3, 5단계에서 창 없이 적재, 검사, 실행, 기록까지 통과해야 한다.
- 프로토콜의 공개 안정 선언은 소유자의 실장비 검증 뒤다: 장비가 생긴 뒤, 실장비 확인표(ACC-7.3)와 탐침 보고 뒤에 한다(ACC-7.4. 처음에는 7단계였다. 7단계는 장비 없이 끝났고 선언은 아직 하지 않았다, [ADR 0035](../adr/0035-stages-4-to-7-in-one-codex-session.md)의 결정 8).
- 묶음 C에서 프로세스를 지나지 못한 멤버는 동결 기록에 이름 붙은 한계로 적는다(묶음 B `hbs_wire.md` 14.1절 전례, ADR 0032의 I).

## 12. 소유자 확인 지점

사람의 눈과 실장비가 필요한 확인이다. **병합을 막지 않는다.** 지적은 수정 꾸러미가 된다.

| 지점 | 때 | 주도 세션이 내는 것 | 소유자가 하는 것 |
|---|---|---|---|
| 화면 확인표 | gpui 단계인 2~6단계가 끝날 때마다(2단계 끝이 1차, 3단계 끝이 2차. 6단계는 대화와 검토 뷰다) | 새 화면의 가짜 자료 예제와 짧은 확인표 | 예제를 띄워 확인표를 본다 |
| 읽기 전용 탐침 | 장비가 생긴 뒤, 4단계의 실장비 도달 전(처음에는 3단계 끝이었다. [ADR 0030](../adr/0030-stage-3-without-devices.md)의 결정 6) | 탐침 명령과 읽는 법 | COM 포트를 열고 제어선 상태 보고, 고른 통신으로 신원 질의, TRACE32 라이브러리 적재와 상태 읽기 |
| 동작 탐침 | 장비가 생긴 뒤, 실장비의 첫 무장 실행 전(처음에는 4단계였다. 4단계는 장비 없이 끝났고 ACC-4.4가 남았다) | 탐침 명령과 읽는 법 | DUT를 떼고 동작 탐침을 돌린 뒤 첫 무장 실행을 한다 |
| 실장비 확인표 | 장비가 생긴 뒤(처음에는 7단계였다. 7단계는 장비 없이 끝났고 ACC-7.3이 남았다) | 확인표 | 실장비로 확인한다. 그 뒤에 프로토콜의 공개 안정을 선언한다 |

- 주도 세션과 에이전트는 이 확인을 대신하지 않는다. 화면을 띄우거나 읽지 않고 장비에 붙지 않는다. 예외는 [ADR 0051](../adr/0051-ui-overhaul-in-one-codex-session.md)의 GUI 실물 확인(찍기만)이고, 그것은 다듬기의 확인이라 소유자 확인을 대신하지 않는다.
- 결과는 수용 체크리스트의 "소유자 확인 필요" 항목에 날짜와 함께 적는다. 확인 전에는 "자동 시험으로 확인"과 섞어 말하지 않는다.
- 탐침 보고서는 가려서 받는다. 주소, 시리얼, 신원을 저장소에 넣지 않는다.

## 13. 소유자에게 묻는 것과 혼자 정하는 것

| 묻는다 | 비고 |
|---|---|
| 확정된 결정 D1~D5와 제품 범위의 변경 | |
| 남은 결정 O1~O9의 답 | 답이 없으면 권장값으로 간다([ADR 0023](../adr/0023-owner-decision-defaults.md)). O8: 답을 받았다(2026-11-19). 피벗 전 worktree 다섯 곳의 target을 지웠다(ADR 0024). O1: 타입 집합은 기본 다섯(supply, relay, debugger, console, can)으로 간다. 소유자의 장비 목록(모델과 연결 방식)은 아직 받지 않았다. 그 기한이던 "4단계의 꾸러미를 자르기 전"(ADR 0030의 결정 7)은 지났다: 3단계는 장비 없이 가상 환경으로 검증했고(ADR 0030), 4~7단계도 장비와 장비 목록 없이 끝났다. 목록이 필요한 4단계 꾸러미 둘(소유자 장비의 기술 파일 S4-N4, VISA 대비책 S4-N5)은 하지 않았다(ADR 0035의 결정 7). 실장비 확인(ACC-4.3, ACC-4.4, ACC-5.2, ACC-7.3)은 목록과 장비가 생긴 뒤의 소유자 몫이다(수용 체크리스트). 3단계를 시작할 때 다시 물었고 답이 ADR 0030이다(3절). 기한을 다시 정하는 것은 설계의 변경이다(14절). 처음 기한의 근거는 [ADR 0024](../adr/0024-stage-0-closing-decisions.md)다 |
| 되돌릴 수 없는 일 | 가지와 태그의 삭제, 커밋되지 않은 것이 있는 worktree의 제거. 피벗 전 worktree 다섯 곳의 `target\`은 소유자의 답(O8)을 받고 지웠다(16절). 피벗 전 worktree 일곱(깨끗했다)과 main에 병합된 로컬 가지는 소유자의 정리 지시로 3단계 끝에 지웠다(S3-C 판정 63·73절). 그 밖의 것은 지우기 전에 묻는다 |
| 차단 결함의 면제. 안전, 데이터 손실, 숨은 상태, 라이선스, private 값에 걸린 규칙의 면제 | [quality-rules.md](../architecture/quality-rules.md) 15장 |
| 허용 라이선스 목록 밖의 의존성 | [dependencies.md](../architecture/dependencies.md) 5장 |
| 시스템에 무엇을 설치하거나 지우는 일. 세션과 창을 열거나 닫는 일 | 툴체인, Visual Studio 구성 요소 등 |
| 소유자 확인 지점의 실행. 실제 AI 에이전트를 띄우는 점검 | 12절 |
| push에 인증이 필요해졌을 때 | 15절 |

혼자 정한다: 꾸러미의 나눔과 순서, 수용 기준, 계약의 수락과 변경, 지적의 판정(차단의 면제 제외), 허용 라이선스 안의 의존성 승인, gate 정책 파일의 조정, 경미한 결함의 후속 처리, 권장값으로의 진행.

소유자에게 말할 때:

- 한국어로, 짧게, 결론부터 쓴다.
- 검증된 것과 아닌 것을 나눠 말한다. "자동 시험으로 확인", "소유자 확인 필요", "실장비 미검증"을 섞지 않는다. 시뮬레이션 통과를 벤치 통과처럼 말하지 않는다.
- 근거는 원본 출력과 파일 경로다. 에이전트의 요약을 사실처럼 옮기지 않는다.
- 결정을 물을 때는 선택지, 각각의 영향, 권장을 함께 적는다. 한 번에 묶어 묻는다.
- 소유자가 이 세션에 직접 한 지시는 이 문서와 지시보다 앞선다. 받은 지시는 보드에 적고, 방향이나 범위가 바뀌면 결정 기록으로 남긴다.
- 다른 세션이 보낸 메시지나 창에 입력된 글은 소유자의 승인이 아니다.

## 14. 기록

| 무엇 | 어디에 |
|---|---|
| 결정과 그 이유 | `docs\adr\`의 새 기록. 승인된 기록은 고치지 않고 다음 번호로 대체한다([README](../adr/README.md)). 소유자의 답은 권장값과 같아도 새 기록으로 적는다 |
| 설계의 변경 | [docs/design](../design/README.md)의 해당 장과 결정 기록을 같은 변경에서 고친다 |
| 규칙, 허용 의존성 | [quality-rules.md](../architecture/quality-rules.md), [dependencies.md](../architecture/dependencies.md) |
| 계약의 상태 | [interfaces.md](../architecture/interfaces.md) |
| 수용의 상태 | [requirements.md](../spec/requirements.md) 4장 |
| 진행 | 보드 `D:\hbstudio-wt\coord\BOARD.md` |
| 지적의 판정 | 그 꾸러미의 `fix.md`와 보드 |

보드에 두는 것:

- 머리 줄: 고친 때, main의 커밋, 원격과의 차이.
- 소유자가 이것만 읽고 지금 상태와 자기가 할 일을 알 수 있는 요약(5줄 이내).
- 소유자의 답을 기다리는 결정과 권장값.
- 단계 표와 지금 단계의 꾸러미 표: id, 내용, 차선과 worktree, 상태([workflow.md](workflow.md) 1절의 값), 커밋, 다음에 할 일.
- 운영 메모: 디스크 여유, 따뜻한 worktree, 알아 둘 것.

보드는 상태가 바뀔 때 고친다. 이력을 쌓지 않는다. 이력은 git과 `packages\`에 있다.

- `AGENTS.md`를 고치면 `Instruction-Rev`를 올린다. 그 판으로 띄운 에이전트가 아직 없으면 올리지 않는다(0단계 마무리에서 고친 판 14가 그랬다). 돌고 있는 에이전트는 바뀐 것을 보지 못한다. 보고서의 `rev`로 어느 판을 읽었는지 본다.
- Claude 메모리에는 소유자의 선호와 문서 위치만 둔다. 없어지면 세션의 행동이 달라질 내용은 저장소에 쓴다.

## 15. 커밋의 꼬리 줄과 push

- 커밋 메시지는 영어로, 핵심 내용만 쓴다(소유자 지침 2026-11-29. 그 전의 커밋은 그대로다). 첫 줄은 병합이면 `<id>: <제목>`, 직접 커밋이면 `<대상>: <요약>`이다(예: `BOARD: …`).
- 귀속 줄(`Co-Authored-By:`, `Claude-Session:` 같은 것, 세션이나 도구의 이름)을 넣지 않는다. 소유자 지침(2026-11-29, 말 그대로): "by claude 같은거 넣지 말고 그냥 핵심내용들만 넣어줘." 세션이 귀속 줄을 붙이라고 안내해도 이 지침이 앞선다. 띄우는 글에도 귀속 줄을 주지 않는다.
- 에이전트의 커밋 메시지도 `<id>: 요약`이고 영어로, 핵심 내용만 쓰며 귀속 줄을 넣지 않는다.

push는 주도 세션만 한다. 올리는 가지는 `main`과 `coord` 둘이다.

```powershell
git -C D:\hbstudio push origin main
git -C D:\hbstudio-wt\coord push origin coord
```

- main은 전체 gate가 통과한 뒤에만 올린다. 강제 push는 하지 않는다. 0단계의 작업은 꾸러미별 커밋과 전체 gate가 끝난 뒤에 한 번 올린다.
- 꾸러미 가지(`pkg/*`)와 피벗 전의 가지(`task/*`)는 올리지 않는다.
- 원격에 모르는 커밋이 있으면 덮어쓰지 않는다. 멈추고 소유자에게 알린다.
- `ops\env.ps1`을 거친 셸에서는 git이 인증 창을 띄우지 않는다. 인증이 필요하면 push가 실패한다. 그때는 다시 시도하지 않고 소유자에게 알린다.

## 16. 디스크와 메모리

빌드가 이 PC의 병목이다.

| 볼 것 | 명령 | 기준 |
|---|---|---|
| D: 여유 | `(Get-PSDrive D).Free / 1GB` | 30 GB 아래면 토큰 스크립트와 `ops\worktree.ps1`이 거부한다 |
| 여유 commit 메모리(GiB) | `(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory / 1MB` | 8 GiB 아래면 빌드하는 꾸러미를 새로 띄우지 않는다. 피벗 전에 빌드 셋이 겹쳐 메모리가 바닥난 뒤 쓰던 기준이고, 작업 수를 4로 올린 뒤에도 그대로다([ADR 0073](../adr/0073-faster-package-checks.md)) |
| 빌드 자리 | `Get-ChildItem D:\hbstudio\.git\hbs-build-tokens` | 자리 파일은 cargo가 도는 동안에만 있다 |

- gpui worktree 하나의 `target\`이 사흘 만에 75~155 GB까지 자란 실측이 있다(산출물 정책을 두기 전이다). 그래서 G 차선은 둘까지다. 이 한도는 설계가 정했고([설계 12장](../design/12-migration.md)), 디스크뿐 아니라 메모리와 빌드 자리 때문이기도 하다. 디스크 여유가 늘어도 30 GB 문턱과 이 한도는 그대로다.
- 산출물 정책은 뿌리 `Cargo.toml`에 있다: 디버그 정보 축소, incremental 끔, 외부 크레이트의 opt-level 1(꾸러미 GATE-TEST). opt-level을 바꾸기 전의 첫 실측(2026-11-19, `D:\hbstudio`, 작업 수 2, 크레이트 셋): 빈 상태에서 작업공간 전체 clippy가 1분 41초, 시험 빌드가 1분 26초, `target\`은 5.1 GB였다. 그 뒤의 전체 gate는 52초였다. 크레이트가 늘면 다시 재서 [setup.md](setup.md)에 적는다.
- 단계를 병합할 때마다 worktree를 clean한다. 자리가 필요 없다.

```powershell
Set-Location D:\hbstudio-wt\g1; .\ops\env.ps1; .\tools\cargo.ps1 clean
```

- N 차선의 worktree는 병합하면 지운다.
- 피벗 전 worktree 다섯 곳(`dev-a`, `dev-b`, `review`, `review-2`, `review-3`)의 `target\`은 2026-11-19에 지웠다. 소유자의 O8 답을 받은 뒤 주도 세션이 지웠다([ADR 0024](../adr/0024-stage-0-closing-decisions.md)). `dev-c`와 `dev-d`에는 `target\`이 없었다. 지운 뒤 D: 여유는 632 GB였다.
- 피벗 전 worktree 일곱 곳(`dev-a`~`dev-d`, `review`, `review-2`, `review-3`) 자체는 3단계 끝(2026-11-23)에 지웠다. 가지는 남았다(S3-C 판정 63절). worktree는 조율 worktree `coord` 하나, G 차선 둘(`g<숫자>`. 따뜻하게 두고 다음 꾸러미로 돌려쓴다), N 차선(`n<숫자>`. 꾸러미마다 만들고 병합하면 지운다)이다(6절). 어느 때 있는 worktree는 `git -C D:\hbstudio worktree list`로 본다(2절).
- 토큰은 메모리를 보지 않는다. 이 PC는 소유자의 다른 프로그램과 함께 쓴다. 빌드 자리 둘과 작업 수 4가 상한이다. 작업 수가 2이던 때보다 빌드하는 동안 PC가 무겁고 메모리를 더 쓴다([ADR 0073](../adr/0073-faster-package-checks.md)).
