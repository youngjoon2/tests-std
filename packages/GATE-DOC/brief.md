# GATE-DOC 전체 gate의 절차를 바로잡고 gate 문서를 맞추기 (문서만, N 차선, Opus)

## 문제

ADR 0073의 결정 6(전체 gate를 기다리지 않고 다음 꾸러미와 겹쳐 돌리기)은 주도 세션의 결정이었고, 주도 세션이 2026-12-07에 거두었다. 문서는 아직 앞의 결정을 적는다.

- 겹쳐 돌린 전체 gate는 시험 실행이 496초에서 682~732초로 늘었고, main 9e0c6239에서 서로 다른 시험 하나씩으로 두 번 실패했다. 같은 커밋이 조용할 때 11.0분에 통과했다.
- 소유자의 2026-12-02 답(「제안한대로 진행」: 부하로 gate가 흔들리는 동안 새 꾸러미를 띄우지 않는다)과도 어긋난다.

## 목표 (문서에 적을 결정)

| # | 결정 | 누가 |
|---|---|---|
| 1 | 전체 gate는 다른 worktree의 cargo와 시험이 돌지 않을 때 돌린다. 도는 에이전트에게는 새 cargo를 시작하지 말고 글은 이어 쓰되 필요해지면 `WAIT <id>`로 턴을 끝내라고 청하고, 끝나면 깨운다. 시작할 때 이미 도는 시험 하나는 전체 gate의 컴파일 단계와 겹쳐도 된다 | 주도 세션 |
| 2 | 전체 gate가 도는 동안 `D:\hbstudio`에 병합하거나 커밋하지 않는다(섞인 트리를 본다) | 주도 세션 |
| 3 | 병합을 몇 개 모아 전체 gate 한 번으로 판정해도 된다. 실패하면 원인이 된 꾸러미를 가려 고침을 연다. push는 PASS 뒤에만 한다(그대로) | 주도 세션 |
| 4 | 병합한 커밋에서 다음 꾸러미를 띄우는 것은 된다(ADR 0073의 결정 6의 앞 문장). 거두는 것은 전체 gate와 시험을 겹치는 것이다. 전체 gate가 실패하면 고쳐질 때까지 다음 것을 병합하지 않는다(그대로) | 주도 세션 |

새 기록은 `docs/adr/0074-quiet-full-gate.md`다. 승인된 기록의 본문은 고치지 않는다. 같은 까닭의 후속(GATE-TEST의 opt-level 1, GATE-SPAWN, GATE-SPLIT)은 사실로만 짧게 적는다. 잰 값은 `packages\UXR-W\judgment.md`와 각 보고에 있는 것만 쓰고, 조건을 함께 적는다. 재지 않은 수를 적지 않는다.

함께 맞출 것:
1. `tools/README.md`의 「Artifact policy」: 뿌리 `Cargo.toml`과 같게(외부 크레이트 opt-level 1, 꾸러미 GATE-TEST).
2. `lead.md` 5절: 화면 크레이트를 고치는 꾸러미의 범위 파일에 `crate hbstudio`도 넣는다(주도 세션, UXR-W3L 뒤).
3. `hbs_testkit.md` 18절: 쓰는 곳의 시험 이름과, 혼자 도는 사례의 차례에 판정은 기대지 않으나 시간은 이름의 차례에 기댄다는 것(꾸러미 GATE-SPLIT, `packages\GATE-SPLIT\review.md`).
4. 하위 에이전트는 보고와 검토 파일을 쓰지 못하는 때가 있고 그때는 주도 세션이 마지막 메시지를 옮긴다는 것(`lead.md`에 없으면).

## 필독

`AGENTS.md` 7·8절, ADR 0073과 `docs/adr/README.md`, `docs/process/lead.md`, `docs/process/workflow.md`, `docs/design/12-migration.md`의 「일하는 방식」, `tools/README.md`의 해당 절. 조율 폴더(읽기만): `packages\UXR-W\judgment.md`의 「gate 빠르게」부터 끝까지, `packages\GATE-*\report.md`.

## 범위 밖

제품 코드, 시험, 도구의 동작, `AGENTS.md`, `hbs_cli.md`(다른 꾸러미가 고치는 중). 요구·화면·설명서의 문서(꾸러미 UXR-DOC2).

## 수용 기준

1. 위의 네 결정이 ADR 0074, 그 색인, `lead.md`, `workflow.md`, 설계(`12-migration.md`, `README.md`)에 서로 어긋나지 않게 있다. ADR 0073의 결정 6을 지금의 규칙처럼 적은 글이 남지 않는다(검색을 보고에 적는다).
2. 함께 맞출 것 넷이 사실과 같다.
3. 문체가 저장소의 글과 같고 private 값이 없다. 커밋하는 글에 세션이나 도구의 귀속이 없다.
4. 핵심 gate PASS.

## gate를 돌리는 때

main의 전체 gate가 지금 돌고 있다. `D:\hbstudio\target\lead\t1-full.txt`의 끝에 `[gate] PASS`나 `[gate] FAIL`이 있기 전에는 cargo와 gate를 돌리지 않는다. 글을 다 썼는데 아직 없으면 커밋하지 않은 채 턴을 `WAIT GATE-DOC`으로 끝낸다.

## 보고

본문을 worktree의 `target\gate\report.md`에 쓰고(쓰지 못하면 마지막 메시지만) 마지막 메시지에도 낸다. 형식은 `AGENTS.md` 8절이다. 마지막 줄 `REPORT GATE-DOC <커밋> gate=PASS|FAIL`.
