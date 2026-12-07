[English](README.md) | **한국어**

# hbstudio 문서

hbstudio의 문서를 폴더마다 안내합니다: 무엇이 들었는지, 누가 읽는지, 어디서부터 읽는지. 프로젝트 자체는 [저장소 README](../README.ko.md)를 보세요.

문서는 대부분 한국어입니다. 아래의 파일 이름과 절 이름은 문서에 적힌 그대로입니다.

## 여기서 시작하세요

| 읽는 사람 | 시작할 곳 | 그다음 |
|---|---|---|
| **사용자**(앱을 쓰는 사람) | [사용 설명서](manual/README.md)의 [처음 띄우기와 화면 언어](manual/README.md#처음-띄우기와-화면-언어), 그다음 [빠른 시작](manual/README.md#빠른-시작) | 하려는 일의 장, [상태 낱말](manual/README.md#상태-낱말), [문제 해결](manual/README.md#문제-해결), [지금 판의 한계](manual/README.md#지금-판의-한계) |
| **테스트 작성자** | 설명서의 [명령을 치지 않고 쓰기](manual/README.md#명령을-치지-않고-쓰기), [DUT 프로필과 상속](manual/README.md#dut-프로필과-상속), [멀티 프로필로 보드 계열 짜기](manual/README.md#멀티-프로필로-보드-계열-짜기), [판정 읽는 법](manual/README.md#판정-읽는-법), [명령줄과 종료 코드](manual/README.md#명령줄과-종료-코드) | [설계 6장](design/06-script-format.md)(`.hbt` 형식), [14장](design/14-example.md)(전체 예제), [용어집](spec/glossary.md), 따라 하기 [scenario-and-export.md](spec/scenario-and-export.md) |
| **기여자** | [process/handover.md](process/handover.md)(끝난 것과 열린 것, 처음 할 명령), [design/README.md](design/README.md), 그다음 설계 [0](design/00-conclusion-and-decisions.md), [1](design/01-product-and-principles.md), [2](design/02-domain-model.md)장 | [architecture/overview.md](architecture/overview.md), 코드 지도 [architecture/code-map/README.md](architecture/code-map/README.md), [architecture/runtime.md](architecture/runtime.md), [spec/functional-spec.md](spec/functional-spec.md), [architecture/quality-rules.md](architecture/quality-rules.md), 접점 등록부 [architecture/interfaces.md](architecture/interfaces.md), [process/workflow.md](process/workflow.md), [tools/README.md](../tools/README.md) |
| **에이전트**(구현, 검토) | [AGENTS.md](../AGENTS.md)와 꾸러미의 `brief.md`: 둘이 역할 문서 전부입니다 | 지시가 필독으로 적은 문서, 그리고 코드가 어디 있는지는 코드 지도 [architecture/code-map/README.md](architecture/code-map/README.md). 누가 무엇을 먼저 읽는지는 [process/handover.md](process/handover.md)에 있습니다. [CLAUDE.md](../CLAUDE.md)는 주도 세션만의 것입니다 |

## 폴더 일곱

| 폴더 | 든 것 | 읽는 사람 | 시작할 곳 |
|---|---|---|---|
| [`manual/`](#manual-사용-설명서) | 사용 설명서 | 사용자, 테스트 작성자 | [manual/README.md](manual/README.md) |
| [`design/`](#design-규범-설계) | 구현이 따르는 설계 | 기여자, 에이전트 | [design/README.md](design/README.md) |
| [`adr/`](#adr-결정-기록) | 결정 기록과 그 이유 | 왜 그런지 묻는 누구나 | [adr/README.md](adr/README.md) |
| [`spec/`](#spec-요구와-화면-기준) | 요구, 수용 체크리스트, 화면 기준, 낱말, 기능 사양서 | 기여자, 검토자. 낱말은 테스트 작성자도 | [spec/requirements.md](spec/requirements.md) |
| [`architecture/`](#architecture-계층-규칙-계약) | 계층, 규칙, 허용 의존성, 접점 등록부, 실행 구조, 코드 지도 | 기여자, 에이전트 | [architecture/overview.md](architecture/overview.md) |
| [`interfaces/`](#interfaces-계약) | 크레이트 사이의 계약 문서 | 크레이트를 맡은 기여자와 에이전트 | [architecture/interfaces.md](architecture/interfaces.md) |
| [`process/`](#process-일하는-방식) | 이어받기, 꾸러미의 흐름, 주도 세션, 이 PC | 기여자, 주도 세션 | [process/workflow.md](process/workflow.md) |

[`assets/`](assets)에는 README 파일의 그림(로고)이 있습니다.

### `manual/`: 사용 설명서

제목 표시줄의 메뉴와 패널을 바꾸는 방법은 [화면 둘러보기](manual/README.md#화면-둘러보기)에 있습니다. 프로젝트 트리, 테스트 보기, 실은 글꼴과 모양 설정의 기준은 [UX 기준](spec/ux.md)에서 확인할 수 있습니다.

- **읽는 사람:** 앱을 쓰는 사용자와 테스트 작성자.
- **든 것:** 한국어 설명서 하나 [manual/README.md](manual/README.md)이고, 맨 위에 목차가 있습니다. 화면, 단추, 키마다의 설명, 보드·벤치·팩을 적는 파일, AI 도우미, 명령줄과 종료 코드, 상태 낱말, 문제 해결, 지금 판의 한계를 다룹니다. 끝까지 확인하지 못한 동작은 그렇다고 밝혀 두었습니다. [manual/images/](manual/images)의 사진은 main `6217106`의 한국어 화면입니다. One Dark 테마, 1400×860 창이고, 화면 다듬기의 장면 도구가 격리된 견본 프로젝트 `bench-demo`(문제 패널 사진은 `problems-demo`)로 찍은 그림에서 잘라 냈습니다. 빌드가 이 폴더를 통째로 앱 폴더의 `manual\`로 복사합니다. 그래서 이 폴더에는 설명서와 그 사진만 두고, 설명서는 폴더 밖으로 링크하지 않습니다.
- **시작할 곳:** [처음 띄우기와 화면 언어](manual/README.md#처음-띄우기와-화면-언어), 그다음 장비 없이 예제를 돌리는 [빠른 시작](manual/README.md#빠른-시작).

### `design/`: 규범 설계

- **읽는 사람:** 기여자와 에이전트. 테스트 작성자는 6장과 14장.
- **든 것:** 장마다 파일 하나입니다. 구현과 검토가 이 폴더를 따르고, 다른 문서와 다르면 설계가 맞습니다.

| 장 | 다루는 것 | 장 | 다루는 것 |
|---|---|---|---|
| [0](design/00-conclusion-and-decisions.md) | 결론과 확정된 결정 | [9](design/09-ai.md) | AI 지원 |
| [1](design/01-product-and-principles.md) | 제품 정의와 원칙 | [10](design/10-ui.md) | UI |
| [2](design/02-domain-model.md) | 도메인 모델 | [11](design/11-modules.md) | 모듈 지도 |
| [3](design/03-device-types.md) | 장비 타입 | [12](design/12-migration.md) | 이행 계획과 안전 관문 |
| [4](design/04-packs.md) | 팩 구조 | [13](design/13-risks-and-exclusions.md) | 위험과 제외 |
| [5](design/05-command-model.md) | 명령 모델 | [14](design/14-example.md) | 예제 |
| [6](design/06-script-format.md) | 스크립트 형식(`.hbt`) | [15](design/15-owner-decisions.md) | 남은 소유자 결정 |
| [7](design/07-engine.md) | 실행 엔진 | [16](design/16-stages-3-to-7.md) | 3~7단계 |
| [8](design/08-debugging.md) | 디버깅 | [A](design/appendix-a-reuse-map.md), [B](design/appendix-b-format-candidates.md), [C](design/appendix-c-critique-changes.md) | 부록 |

- **시작할 곳:** [design/README.md](design/README.md)(목차와 소유자 결정 D1~D5), 그다음 0, 1, 2장, 그다음 작업이 가리키는 장.
- **고치는 사람:** 이 폴더는 주도 세션만 고치고, 고칠 때마다 `adr/`에 결정 기록이 남습니다.

### `adr/`: 결정 기록

- **읽는 사람:** 무언가가 왜 지금 모양인지 알고 싶은 누구나.
- **든 것:** 2026-11-19의 범용 벤치 스튜디오 전환([ADR 0016](adr/0016-generic-bench-studio-pivot.md))부터의 기록으로, 번호는 0016부터입니다. 그 전의 기록 0001~0015는 git 태그 `pre-pivot`에 있습니다.
- **시작할 곳:** 색인 [adr/README.md](adr/README.md). 기록마다 요약, 결정자, 날짜, 상태가 있습니다.

### `spec/`: 요구와 화면 기준

- **읽는 사람:** 기여자와 검토자. 용어집과 따라 하기는 테스트 작성자도.

| 파일 | 든 것 |
|---|---|
| [requirements.md](spec/requirements.md) | 영역별 요구 ID(PRD, TYP, PCK, CMD, DUT, HBT, ENG, SIM, EDT, CHK, EXE, DEB, AST, UI, QLT), 첫 릴리스에서 뺀 것(3장), 항목마다 상태가 적힌 수용 체크리스트(4장) |
| [ux.md](spec/ux.md) | 화면 기준: 배치, 화면마다의 Zed 본보기와 차이, 고정 상태 낱말(3절), 편집기의 최소 기능, 키, 스타일 토큰, 기계 검사 |
| [glossary.md](spec/glossary.md) | 낱말: 한국어 낱말, 영어 식별자, 한 줄 뜻, 설계의 장 |
| [scenario-and-export.md](spec/scenario-and-export.md) | 시나리오를 쓰는 데서 내보낸 기록을 CI에서 읽는 데까지의 짧은 따라 하기 |
| [zed-reference.md](spec/zed-reference.md) | Zed가 하는 일과 공개 출처: 결정 D5의 근거 |
| [functional-spec.md](spec/functional-spec.md) | 기능 사양서: 구현된 기능마다(`FS-<영역>-<번호>`) 입구, 규칙과 한계, 검증 수준, 크레이트. 명령줄·파일 형식·설정·화면의 참조 표, 없는 것과 한계 |

- **시작할 곳:** [requirements.md](spec/requirements.md). 화면의 낱말은 [ux.md](spec/ux.md) 3절.

### `architecture/`: 계층, 규칙, 계약

- **읽는 사람:** 기여자와 에이전트.

| 파일 | 든 것 |
|---|---|
| [overview.md](architecture/overview.md) | 텍스트에서 장비까지 하나뿐인 경로, 계층, 의존 규칙 DR-1~DR-8, 불변식 I1~I15 |
| [quality-rules.md](architecture/quality-rules.md) | 모든 변경이 지키고 검토가 인용하는, ID가 붙은 규칙 |
| [dependencies.md](architecture/dependencies.md) | 쓸 수 있는 외부 크레이트, 라이선스, git 출처, 기각한 것 |
| [interfaces.md](architecture/interfaces.md) | 접점 등록부: 계약마다 번호, 크레이트, 문서, 상태, 그리고 프로토콜 묶음마다 동결한 때 |
| [runtime.md](architecture/runtime.md) | 실행 구조: 프로세스와 띄우는 자리, 통로, 스레드, 주요 흐름, 디스크 위의 상태, 빌드와 설치 배치, 시계 |
| [code-map/README.md](architecture/code-map/README.md) | 코드 지도의 색인: 뿌리 폴더, 크레이트 54개, 기능에서 코드로, 자주 하는 변경을 고치는 법 |
| [code-map/pure.md](architecture/code-map/pure.md), [io.md](architecture/code-map/io.md), [app.md](architecture/code-map/app.md) | 크레이트마다 파일별 코드 지도: 순수 크레이트, IO 크레이트·창 없는 실행 파일·시험 도구·데이터 폴더, 모델·UI·조립 |

- **시작할 곳:** [overview.md](architecture/overview.md), 그다음 [code-map/README.md](architecture/code-map/README.md).

### `interfaces/`: 계약

- **읽는 사람:** 크레이트를 맡은 기여자와 에이전트.
- **든 것:** 크레이트 사이의 계약마다의 설명 문서입니다. 대부분 크레이트마다 하나(`hbs_<크레이트>.md`, `hbstudio.md`)이고, 그 밖에 넷이 있습니다: [safety-gate.md](interfaces/safety-gate.md)(3단계 안전 관문의 항목과 시험), [conformance.md](interfaces/conformance.md)(적합성 벡터와 판정), [demo-pack.md](interfaces/demo-pack.md)(fixture로 쓰는 바깥 팩), [scenario-csv.md](interfaces/scenario-csv.md)(테스트 문서의 CSV 형식).
- **시작할 곳:** 등록부 [architecture/interfaces.md](architecture/interfaces.md), 그다음 그 크레이트의 문서.
- **고치는 사람:** 병합된 계약은 계약 변경 꾸러미로만 바뀝니다([AGENTS.md](../AGENTS.md) 10절).

### `process/`: 일하는 방식

- **읽는 사람:** 기여자와 주도 세션.

| 파일 | 든 것 |
|---|---|
| [workflow.md](process/workflow.md) | 꾸러미가 지시에서 병합까지 가는 길, 파일 형식(`brief.md`, `scope.txt`, `report.md`, `review.md`, `fix.md`), gate |
| [lead.md](process/lead.md) | 주도 세션의 절차 |
| [setup.md](process/setup.md) | 개발 PC: 배치, 저장소 밖의 상태, 툴체인, 커밋 hook, 빌드 자리, 꾸러미 worktree, 명령 프롬프트만 있는 PC |
| [handover.md](process/handover.md) | 저장소 이어받기: 누가 무엇을 먼저 읽는지, 기준 커밋의 상태와 그 근거, 열린 일, 처음 할 명령 |

- **시작할 곳:** 이어받을 때는 [handover.md](process/handover.md), 그 밖에는 [workflow.md](process/workflow.md).
- **고치는 사람:** 주도 세션입니다. 에이전트에게 `docs/process/`, `docs/design/`, `docs/adr/`는 보호 경로입니다([AGENTS.md](../AGENTS.md) 7절).

## `docs/` 밖

| 파일 | 든 것 |
|---|---|
| [AGENTS.md](../AGENTS.md) | 구현 에이전트와 검토 에이전트의 규칙: 정직성, 장비 안전, 금지 사항, 모듈 지도, git, 절차 |
| [CLAUDE.md](../CLAUDE.md) | 주도 세션이 먼저 읽는 것 |
| [tools/README.md](../tools/README.md) | gate와 그 단계, 범위 파일, 빌드 자리, 정책(영어) |
| [fixtures/README.md](../fixtures/README.md) | 손으로 만든 시험 데이터의 규칙과 주인 |
| [crates/hbs_ui/NOTICE.md](../crates/hbs_ui/NOTICE.md), [crates/hbs_shell/NOTICE.md](../crates/hbs_shell/NOTICE.md) | 제3자 출처와 라이선스(영어) |
| [third-party/README.md](../third-party/README.md) | 앱 실행 폴더의 프로그램이 링크하는 외부 패키지의 목록(판, 출처)과 라이선스 본문(`texts/`). 손으로 고치지 않는 `tools/third-party.ps1`의 생성물(영어) |
