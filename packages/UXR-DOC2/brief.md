# UXR-DOC2 물결 2·3의 문서 정리 (문서만, N 차선, Opus)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\UXR-W\common.md`를 끝까지 읽는다. GUI 실물 확인은 없다.

## 문제

UXR 물결 2와 3의 구현이 main에 들어갔고, 꾸러미들이 범위 밖이라 고치지 못한 문서의 줄을 보고에 남겼다. 사람이 읽는 문서(요구, 화면 기준, 용어집, 기능 사양서, 설명서, 코드 지도, 이어받기 안내)가 지금의 제품과 어긋난다.

## 목표

문서가 지금 main의 제품을 말한다. 원천은 코드와 시험이고, 아래는 어디가 어긋났는지를 모은 것이다(조율 폴더, 읽기만).

- `packages\UXR-W\judgment.md`: `UXR-DOC2`라고 적은 모든 줄.
- `packages\UXR-*\report*.md`: 「문서에 고칠 것」, 「리드에게 요청」 가운데 판정이 받아들인 것. 특히 물결 2(UXR-RUN, TEST, RUN2, NAV, WORK, FIN, FIN2)와 물결 3(UXR-W3H~W3O, UXR-T1). 보고가 짧게 옮겨진 꾸러미는 커밋과 계약 문서에서 읽는다.
- `packages\SIM-REAP\review.md`의 F3(`hbs_link.md`).

| 문서 | 할 것 |
|---|---|
| `docs/spec/requirements.md` | ACC-7.30~7.51의 상태를 근거(시험의 이름)와 함께. 소유자가 볼 것은 「소유자 확인 필요」 그대로다 |
| `docs/spec/ux.md`, `docs/spec/glossary.md` | 받아들인 새 글과 낱말, 구현된 절의 「그때까지 화면은 앞의 동작」 같은 낡은 글, 12절의 소유자 확인 목록 |
| `docs/spec/functional-spec.md` | 바뀌거나 새로 생긴 기능마다 입구, 규칙과 한계, 검증 수준, 크레이트 |
| `docs/manual/` | 사람이 쓰는 순서대로. 설명서 밖을 가리키는 링크 여섯(UXR-MAN의 보고) |
| `docs/architecture/code-map/`, `runtime.md`, `interfaces.md` | 파일과 흐름, 계약의 상태 |
| `docs/process/handover.md` | 지금 상태, 열린 일, 처음 할 일. 아래 「실장비 전에 볼 것」을 열린 일에 |
| 계약 문서 | 판정이 이름 든 것(`hbs_station.md`의 허가 목록 자리, `hbs_wire.md`의 `origin?`과 UXR-C4의 상태, `hbs_keymap.md`의 `hbstudio.bench.permits` 줄, `hbs_link.md`) |

**실장비 전에 볼 것(안전, 코드로만 본 것).** 드라이버 프로세스는 끝났으나 그 Job의 구성원이 남은 때, 남긴 장비 잠금이 같은 엔진의 다음 연결을 막지 못한다: `acquire_device`(`hbs_machine_store.md`의 FR-FNB-10)는 기록한 어댑터 프로세스가 끝났는지만 본다. 실장비가 붙기 전에 정한다. 고쳐졌다고 적지 않는다.

## 범위 밖

- 코드, 시험, fixture, 도구. 동작을 문서에 맞추지 않는다. 제품이 계약을 어긴 곳을 찾으면 문서를 제품에 맞추지 말고 보고에 적는다.
- 지금 다른 꾸러미가 고치는 문서: `docs/interfaces/`의 `hbs_cli.md`, `hbs_transport.md`, `hbs_view_bench.md`, `hbs_assist.md`, `hbs_text.md`, `hbs_schema.md`, `hbs_testkit.md`, 그리고 `docs/adr/`, `docs/design/`, `docs/process/lead.md`·`workflow.md`·`setup.md`, `tools/README.md`.
- 아직 없는 것(꾸러미 UXR-T2: 벤치 쪽 [장비 더하기] 단추, 세션이 끝나는 중의 허가 목록의 까닭, `검토: 열기`의 포커스)은 있는 것처럼 적지 않는다.

## 수용 기준

1. 위의 판정과 보고의 줄마다 한 일(고침, 이미 맞음, 하지 않은 까닭)의 표가 보고에 있다.
2. 적은 동작마다 코드나 시험의 근거가 있다. 자동 시험으로 확인한 것, 소유자 확인이 필요한 것, 실장비 미검증을 섞지 않는다.
3. 문서의 낱말이 `ux.md` 3절과 용어집의 것이고 금지 이형이 없다. 문서를 읽는 시험이 통과한다.
4. private 값이 없고, 링크가 살아 있다.
5. 핵심 gate PASS.

## gate를 돌리는 때

main의 전체 gate가 지금 돌고 있다. `D:\hbstudio\target\lead\t1-full.txt`의 끝에 `[gate] PASS`나 `[gate] FAIL`이 있기 전에는 cargo와 gate를 돌리지 않는다. 주도 세션이 그 뒤에도 멈춤을 청할 수 있다.

## 보고

`common.md`의 「보고」대로다(worktree의 `target\uxr\report.md`, 쓰지 못하면 마지막 메시지). 마지막 줄 `REPORT UXR-DOC2 <커밋> gate=PASS|FAIL`.
