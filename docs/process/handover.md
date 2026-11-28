# 이어받기 안내

main `7e4c32e`(`7e4c32eb23e15645b1417bbe52b6c0e0c14ff222`) 기준이다. 이 저장소를 처음 이어받는 사람(새 주도 세션, 구현·검토 에이전트, 사람 기여자)이 어디서 시작하고, 지금 무엇이 끝났고 무엇이 열려 있고, 처음에 무엇을 할지 적는다. 이 문서는 주도 세션이 고친다.

- 2절과 3절은 기준 커밋의 사진이다. 그 뒤의 상태는 실시간 원천에서 읽는다: 조율 가지 `coord`의 `BOARD.md`(보드), 조율 가지 `coord`의 `packages/FR/owner-checks.md`(소유자 확인 목록), [수용 체크리스트](../spec/requirements.md#4-수용-체크리스트). 이 PC에서 조율 가지는 `D:\hbstudio-wt\coord`에 있다([setup.md](setup.md) 2절).
- 절차는 되풀이하지 않는다. 주도 세션의 절차는 [lead.md](lead.md), 꾸러미의 흐름과 파일 형식은 [workflow.md](workflow.md), 에이전트의 규칙은 [AGENTS.md](../../AGENTS.md), 이 PC의 배치는 [setup.md](setup.md), 도구는 [tools/README.md](../../tools/README.md)다.
- 진행 이력(꾸러미마다의 지시, 보고, 판정)은 git과 조율 가지에 있다. 판정의 원천은 조율 가지 `coord`의 `packages/FR/judgment.md`(판정 파일)다.

## 1. 누가 무엇을 먼저 읽는가

역할을 정하는 규칙은 [AGENTS.md](../../AGENTS.md) 0절과 [CLAUDE.md](../../CLAUDE.md)에 있다. 여기서는 역할마다 읽는 차례만 적는다.

| 읽는 사람 | 차례 | 그다음 |
|---|---|---|
| 새 주도 세션 | [CLAUDE.md](../../CLAUDE.md) → [lead.md](lead.md) → 보드 → [설계 목차](../design/README.md) | 이 문서의 2~4절, [코드 지도의 색인](../architecture/code-map/README.md). 보드를 실제 상태와 대조한다([lead.md](lead.md) 2절) |
| 구현·검토 에이전트 | [AGENTS.md](../../AGENTS.md)와 꾸러미의 `brief.md`. 둘이 역할 문서 전부다 | 지시의 "필독". 코드의 자리는 [코드 지도](../architecture/code-map/README.md)(크레이트 표, 기능에서 코드로, 고치는 법) |
| 사람 기여자 | [저장소 README](../../README.ko.md) → [문서 목차](../README.ko.md) → [설계 목차](../design/README.md)와 설계 0~2장 | [overview.md](../architecture/overview.md), [코드 지도](../architecture/code-map/README.md), [실행 구조](../architecture/runtime.md), [기능 사양서](../spec/functional-spec.md), [workflow.md](workflow.md) |

새로 들어온 문서 다섯이 지도 노릇을 한다. 규범이 아니다. 규범(설계, 계약, [ux.md](../spec/ux.md), [requirements.md](../spec/requirements.md))과 다르면 규범이 맞다.

| 문서 | 물음 |
|---|---|
| [기능 사양서](../spec/functional-spec.md) | 지금 무엇을 할 수 있고, 어디까지 확인했는가 |
| [실행 구조](../architecture/runtime.md) | 프로세스, 통로, 스레드, 흐름, 디스크 위의 상태가 어떻게 도는가 |
| [코드 지도의 색인](../architecture/code-map/README.md) | 뿌리 폴더와 크레이트 51개, 기능은 어느 코드에, 자주 하는 변경은 어디를 고치는가 |
| [pure.md](../architecture/code-map/pure.md), [io.md](../architecture/code-map/io.md), [app.md](../architecture/code-map/app.md) | 크레이트 안에서 파일마다 무엇을 하는가 |

## 2. 지금 상태 (main `7e4c32e`)

기준은 이 문서 머리의 main `7e4c32e`다. 3.4절의 「닫힘(`003e225`)」은 그 뒤의 병합 하나(DOC-LAST)가 닫은 것이다.

설계 12장의 단계 0~7, 그 뒤의 전체 검토와 수정 물결, AI 조작과 그 후속, 문서 정리가 모두 main에 병합됐다. 아래 커밋은 모두 `git log --first-parent 7e4c32eb`에 있다.

### 2.1 끝난 것과 근거

| 일 | 끝난 main 커밋 | 근거 |
|---|---|---|
| 0단계: 재설정(저장소 재편, 새 문서와 규칙, gate와 도구) | `b42631e` | ACC-0.1~0.5. [ADR 0024](../adr/0024-stage-0-closing-decisions.md) |
| 1단계: 창 없는 최소 줄기(`hbs run --simulated`, `supply` 한 타입) | `f75f328` | ACC-1.1~1.10. 묶음 A와 기록 핵심 동결([접점 등록부](../architecture/interfaces.md#5-프로토콜-묶음과-동결-시점) 5장) |
| 2단계: 언어 전체와 첫 실행 가능한 앱 | `27628b4` | ACC-2.1~2.12. 묶음 B 동결. [ADR 0028](../adr/0028-stage-2-contract-decisions.md) |
| 3단계: 엔진 완성과 안전 관문, 시뮬레이션 실행 화면 | `b9fdab0`(묶음 C 동결 `f7b7774`) | ACC-3.1~3.30. 장비 없이 가상 환경으로 검증([ADR 0030](../adr/0030-stage-3-without-devices.md)), Codex 세션 하나([ADR 0033](../adr/0033-codex-session-for-stage-3.md), [ADR 0034](../adr/0034-fault-devices-in-the-same-session.md)) |
| 4단계: 벤치 화면과 실장비 도달 | `30399e8`(상태 칸 `e5258c3`) | ACC-4.1~4.5. 4~7단계는 Codex 세션 하나([ADR 0035](../adr/0035-stages-4-to-7-in-one-codex-session.md)) |
| 5단계: 디버그, 모니터, 팩, 디버거 | `26af609`(묶음 D 동결 `9e07631`) | ACC-5.1~5.6. [ADR 0036](../adr/0036-codex-session-reset-after-stage-5.md) |
| 6단계: AI 대화와 제안 검토, 지식 통로 | `4863b65` | ACC-6.1~6.6 |
| 7단계: 증명과 `legacy\` 제거, 화면 언어, 명령을 치지 않는 작성, CSV 형식 | `fe3a27d`, 후속의 마지막 `3956401` | ACC-7.1~7.7. [ADR 0037](../adr/0037-ui-language-and-typing-free-authoring.md), [ADR 0038](../adr/0038-csv-format-view-convert-import-export.md) |
| 전체 검토 FR과 수정 물결 1~3(꾸러미 71개) | `f65dbac` ~ `c90f879` | 판정 파일 1~9절. [ADR 0039](../adr/0039-full-review-owner-bundles.md)~[ADR 0043](../adr/0043-operator-lines-and-ai-turns.md) |
| 명령 프롬프트(cmd.exe)만 있는 PC의 준비와 빌드 | `a603a55` | [ADR 0044](../adr/0044-build-from-cmd.md), [setup.md](setup.md) 11절 |
| 블랙박스 검증 BB-X와 그 수정 | `fd78b2d`, `5b70561`, `b485853` | 판정 파일 「BB-X」~「BB-DOC」 |
| AI 조작(계약 59, 새 크레이트 `hbs_control_mcp`) | 계약 `e50fbff`, 구현 `66d90f1` ~ `5ef0d50`, 상태 칸 `7ff0aa0` | ACC-7.8~7.16. [ADR 0045](../adr/0045-ai-agent-operates-the-app.md), [접점 등록부](../architecture/interfaces.md#37-7단계-뒤-ai-조작-adr-0045) 3.7절 |
| AI 조작의 후속 | `8e451db`, `6674db0`, `f2c5b15`, `ffaca1b`, `01eb4ec`, 상태 칸 `20eff48` | 판정 파일 「AIC-CLI」~「AIC-CLOSE」 |
| 문서 정리와 각진 모서리 | `196cc4f`, `7da3cf4`, `68a54fc`, `e95adb8`, `27b9655` | [ADR 0046](../adr/0046-square-corners.md). 판정 파일 「DOC-HOME」~「DOC-FIN」 |
| 문서 정리 물결 1: 기능 사양서, 실행 구조, 코드 지도 셋 | `9b7e07e`, `1128499`, `d5a03f5`, `b9a3f92`, `72ad54d` | 판정 파일 「DOC-SET 물결 1」 |
| 문서 정리 물결 2: 코드 지도의 색인과 이 문서(DOC-HAND), 계약 문서·요구·등록부·설계의 글을 코드에 맞춤(DOC-ALIGN) | `65182af`, `7e4c32e` | [ADR 0047](../adr/0047-containment-and-orphan-check-at-bench-binding.md). 판정 파일 「DOC-SET 물결 2」 |

- 프로토콜 묶음 A~D는 동결했다. 공개 안정 선언은 아직 하지 않았다(ACC-7.4, 실장비 확인 뒤).
- 실장비 연결과 무장은 3단계 안전 관문 뒤에 켜졌다(ACC-3.13). 그러나 이 PC에는 장비가 없고([setup.md](setup.md) 9절), 아무것도 실장비로 확인하지 않았다.

### 2.2 검증 수준

수용 체크리스트의 항목은 90개다(ACC-0.1~ACC-7.16). 상태 칸을 그대로 나누면 이렇다. 단계별 칸은 [requirements.md](../spec/requirements.md#4-수용-체크리스트) 4장, 기능별로는 [기능 사양서](../spec/functional-spec.md#5-수용-항목에서-기능으로) 5절이다.

| 상태 | 항목 |
|---|---|
| 자동 시험으로 확인 | 75개. 그 가운데 ACC-2.12, 5.3, 6.1, 7.2, 7.5, 7.6, 7.7, 7.11, 7.14는 상태 칸이 실물 화면, 실제 보드, 실제 에이전트의 몫을 소유자 확인으로 따로 남긴다 |
| 소유자 확인 | ACC-0.4(2026-11-19) |
| 소유자 확인 필요 | ACC-2.9, 3.14, 3.15, 4.4, 4.5, 5.6, 6.6, 7.3, 7.4 |
| 실장비 미검증 | ACC-4.3(자동 몫은 루프백과 메모리 안 상대) |
| 자동 몫만 확인 | ACC-5.2(루프백 RSP 상대와 시험 DLL. 실제 GDB 서버와 벤더 DLL은 실장비 미검증), ACC-5.4(실제 Python 실행은 소유자 확인 필요) |
| 그 밖의 글 | ACC-5.5 동결, ACC-6.3 자동 시험과 gate의 계층 규칙으로 확인 |

- 시뮬레이션, 쌍둥이, 결함 장치, 재생 상대, 루프백으로 닫은 항목은 드라이버와 실장비를 증명하지 않는다.
- 실제 AI 에이전트(Claude, Codex, Copilot)로 확인한 것은 없다. AI 대화와 조작의 자동 시험은 각본대로 답하는 상대와 재생 상대로 돈다.
- 화면은 창 없는 gpui 시험으로만 확인했다. 눈으로 보는 확인은 3.1절의 소유자 몫이다.

## 3. 열린 일

기준 커밋의 사진이다. 보드와 소유자 확인 목록이 바뀌었을 수 있다.

### 3.1 소유자 확인(화면, 실제 프로그램)

목록의 원천은 조율 가지 `coord`의 `packages/FR/owner-checks.md`(화면 A~M과 J10~J16, M-README, 실장비 R1~R8, 그 밖의 소유자 몫)와 수용 체크리스트의 "소유자 확인 필요"다. 주도 세션과 에이전트는 화면을 띄우거나 읽지 않는다([lead.md](lead.md) 12절).

- 화면 확인표 1차·2차(ACC-2.9, ACC-3.14), 단계 화면 ACC-4.5, ACC-5.6, ACC-6.6
- 실제 Python 실행(ACC-5.4)
- 실제 에이전트의 로그인과 MCP 상속(ACC-6.1)
- AI 조작의 실물 창(ACC-7.11)과 실제 에이전트 왕복(ACC-7.14)
- cmd만 있는 PC의 `ops\setup.cmd apply`([setup.md](setup.md) 11절)
- 앱 실행 폴더(`ops\build-app.ps1`, `ops\build-app.cmd`)에서 띄운 `target\app\hbstudio.exe`의 실물 창. 창 없이는 그 폴더의 `hbs.exe`로 시뮬레이션 실행과 팩 목록까지만 확인했다(꾸러미 APP-DIR, main `b4e9237`)
- GitHub에서 README가 그려지는 모양(M-README)
- 각진 모서리와 토글 손잡이의 구분(J15)
- 창의 바깥 모서리(J16, [ADR 0049](../adr/0049-square-window-corners.md)): Windows 11에서 주 창과 설정 창의 바깥 모서리가 각진지, 최대화했다가 복원한 뒤와 화면 가장자리에 붙였다가 뗀 뒤에도 그런지, Windows 10에서 두 창이 전과 같이 열리는지
- 설명서 사진 다시 찍기(지금 사진은 둥근 모서리 때의 화면)

### 3.2 실장비

모두 소유자의 장비 목록(O1)과 장비가 생긴 뒤다([lead.md](lead.md) 12절).

- ACC-4.3(시리얼과 HID), ACC-4.4(동작 탐침 뒤 첫 무장 실행), ACC-5.2(실제 GDB 서버와 벤더 DLL), ACC-7.3(실장비 확인표)
- 읽기 전용 탐침(ACC-3.15)과 동작 탐침
- 프로토콜의 공개 안정 선언(ACC-7.4)

### 3.3 소유자의 결정

- 라이선스: 닫힘(`1b556ee`, [ADR 0048](../adr/0048-license-mit-or-apache-2.0.md)). 소유자의 답(2026-11-29)은 `MIT OR Apache-2.0`이고, 뿌리에 `LICENSE-MIT`와 `LICENSE-APACHE`가 있다(뿌리 [README](../../README.ko.md#라이선스))
- 앱 창의 바깥 모서리: 닫힘(`076b1d2`, [ADR 0049](../adr/0049-square-window-corners.md)). 소유자의 답(2026-11-29)은 각지게이고, 실물 창은 위 3.1의 소유자 확인(J16)이다
- O1 장비 목록([설계 15장](../design/15-owner-decisions.md))
- 옛 CSV 명령의 대응표. 장비 팩 쪽 몫이다([ADR 0038](../adr/0038-csv-format-view-convert-import-export.md)의 5)
- std 팩의 라이선스: 닫힘(`1b556ee`, [ADR 0048](../adr/0048-license-mit-or-apache-2.0.md)). 제품 std 0.7.1의 `license`는 `MIT OR Apache-2.0`이다
- OD-8 TRACE32 시점(권고 b)
- gnu 툴체인 제거(이 PC의 기계 기본값, [setup.md](setup.md) 1절)
- Codex 업데이트

### 3.4 경미한 후속 후보

원천은 보드와 판정 파일이다. 항목마다 기준 트리의 코드와 문서에서 지금도 열려 있는지 확인했다. 상태는 열림(근거 위치), 닫힘(닫은 main 커밋), 판단할 수 없음(이유) 가운데 하나다. 「닫힘(`003e225`)」은 꾸러미 DOC-LAST가 닫은 것이다(그 병합의 main 커밋).

**AI 조작과 문서 정리 뒤**

| 항목 | 상태 | 근거 |
|---|---|---|
| 시작한 쪽(`started_by`)의 글을 짓는 세 곳을 하나로 | 열림 | 같은 짝짓기가 셋에 따로 있다: `crates/hbs_view_results/src/words.rs`의 `started_by`, `crates/hbstudio/src/assembly_operate.rs`의 `started_by_row`, `crates/hbs_cli/src/export.rs`의 `started_by_words`. `crates/hbs_record/src/started_by.rs`에는 철자 함수만 있다 |
| 새 파일 제안의 낡음을 분석이 읽은 파일로 좁힘 | 열림 | 낡음은 저장마다 오르는 세는 값이다: `crates/hbstudio/src/assembly_assist_review.rs`의 `NewFileInputs`의 `generation`, `crates/hbs_workspace/src/project.rs`의 `inputs`. 분석이 읽은 파일 목록을 내는 함수가 없다 |
| 견본 창(`examples/gallery`)의 토글 | 열림 | `crates/hbs_ui/examples/gallery/main.rs`의 쪽은 여덟(`completion`, `decorations`, `editor`, `modal`, `picker`, `table`, `tabs`, `tree`)이고 키트 `Toggle`을 쓰는 쪽이 없다 |
| 시험 도움의 폴더 지우기 실패(`os error 5`) | 열림 | `crates/hbstudio/tests/support/mod.rs`의 `finish`가 `fs::remove_dir_all` 한 번이 실패하면 곧 패닉한다 |
| 대화 닫기 검토 F1: 계약 59 5절의 글이 코드보다 좁음 | 열림 | [hbs_control_mcp.md](../interfaces/hbs_control_mcp.md) 5절은 서버를 기다리던 답만 말한다. 코드(`crates/hbs_assist/src/operate/link.rs`의 `close_with`)와 [hbs_assist.md](../interfaces/hbs_assist.md)는 쓰이지 않은 답을 모두 끊는다 |
| 대화 닫기 검토 F2: 채널 스레드의 패닉이 `Ended(Closed)`로 보임 | 열림 | `crates/hbs_assist/src/operate/link.rs`에서 보고가 끊기면 `ChannelEnd::Closed`를 보낸다 |
| 대화 닫기 검토 F3: `Closing`의 `Drop` 시험 없음 | 열림 | `crates/hbs_assist/src/operate/link/tests.rs`의 시험은 모두 일을 끝까지 돌리고, 일을 버리는 시험이 없다 |
| 대화 닫기 검토 F4: 감독기 없는 시험 | 열림 | 같은 파일의 `answers_taken_are_written_without_the_tasks_next_turn`이 시험 스레드에서 막히는 읽기를 쓴다. 이 크레이트의 dev 의존에 감독기가 없다 |
| invoke 길의 소스 훑기(gate에 없음) | 열림 | `tools/policy/layers.json`의 `api` 규칙에 그 훑기가 없다. [설계 16장](../design/16-stages-3-to-7.md)과 [hbs_cli.md](../interfaces/hbs_cli.md)가 할 일로 적고, [quality-rules.md](../architecture/quality-rules.md)의 HB-11 확인 칸이 "그 훑기는 gate에 없다"고 적는다 |
| 계약 34c의 개발 중 허용 글 | 열림 | [conformance.md](../interfaces/conformance.md)의 34c 절은 다이제스트가 맞는 허용 기록만 말한다. 코드는 개발 중 허용을 받는다(`crates/hbs_cli/src/packs/command_test.rs`의 `development_folder` 갈래). 그 갈래를 적는 곳은 [hbs_machine_store.md](../interfaces/hbs_machine_store.md)뿐이다 |
| 소스 빌드로 앱 실행 폴더(곁의 `hbs.exe`, `hbs-sim.exe`, 드라이버, `packs`)를 만드는 길 | 닫힘(`b4e9237`) | `ops\build-app.ps1`과 `ops\build-app.cmd`가 제품 실행 파일 여섯을 release로 짓고 worktree의 `target\app\`에 코드가 찾는 배치대로 꾸린다([실행 구조](../architecture/runtime.md#63-소스-빌드에서-실행-폴더로) 6.3절). 배치가 코드와 어긋나면 `tools/test-gate.ps1`의 `build-app-*`가 실패한다. 실물 창(`target\app\hbstudio.exe`)은 소유자 확인이다 |
| `Install::templates`를 부르는 제품 코드가 없음 | 열림 | `crates/hbs_cli/src/install.rs`의 `templates()`를 부르는 것은 시험(`crates/hbs_cli/tests/surface/stage_three.rs`)뿐이다. 앱 실행 폴더는 그 자리에 `templates\`를 꾸리지만(설명서 「적합성과 템플릿」의 설치 폴더) 제품 코드는 읽지 않는다 |

**전체 검토 뒤**

| 항목 | 상태 | 근거 |
|---|---|---|
| 적합성 실패 글의 두 언어 | 열림 | 글이 영어 리터럴 하나다: `crates/hbs_link/src/conformance/runner.rs`, `observations.rs`, `peer.rs`. 설명서의 한계 장도 "아직 영어만"이라고 적는다 |
| 닫힌 벤치 연결의 머리 끝 낱말 | 열림 | `crates/hbs_view_monitor/src/lib.rs`의 `MonitorSession::Bench` 갈래는 연결 상태를 보지 않고 `벤치 연결 {n}`을 쓴다 |
| 값 없는 읽기의 원인 낱말 | 열림(꼴의 몫). 문장의 몫은 닫힘(`0e972f4`) | 쌍둥이가 주지 않은 값은 아직 `UnknownCause::NotUnderstood`다(`crates/hbs_link/src/reply.rs`, `crates/hbs_engine/src/port.rs`). [hbs_sim.md](../interfaces/hbs_sim.md)가 지금 동작과 "꼴은 보류"를 적는다 |
| 판정 줄의 경계(기록 판 4) | 열림 | `crates/hbs_record/src/event.rs`의 `VerdictEvent`에 경계 멤버가 없다. 지금의 판 4는 사람의 줄(`ask`, `operator`)에 쓰였다 |
| 실제 속도에서 구독 기다림의 항목을 제때 보이기 | 열림 | `sim.advance`의 몸(`crates/hbs_wire/src/device.rs`의 `SimAdvance`)은 `to_ns` 하나다. 항목은 기다림의 끝에 닿는다([hbs_cli.md](../interfaces/hbs_cli.md)). 소유자 확인 목록 B4 |
| step 범위 수락 뒤 이어 쓰기 | 열림 | `crates/hbstudio/src/assembly_assist.rs`의 `sent_base`가 바뀐 step 범위를 `낡음`으로 거절하고, `crates/hbstudio/tests/fx_ai/attach.rs`가 그것을 기대한다 |
| 기록 판 2의 `evidence_file` 열 | 열림 | 트리에 `evidence_file`이 없다. 내보내기 머리(`crates/hbs_record/src/export.rs`)에 파일 열이 없다 |
| 값의 글이 두 뷰에 있음 | 열림 | 값·출처·원천의 글을 `crates/hbs_view_run/src/inspection.rs`와 `crates/hbs_view_monitor/src/series.rs`가 따로 짓는다 |
| 실행 패널의 벤치 값 검증 수준 | 열림 | `crates/hbs_view_run/src/inspection.rs`는 벤치 값에 늘 `검증 수준 알 수 없음`을 쓴다. 모니터는 팩의 검증 수준을 보인다 |
| 설계 6장 186행의 벤치 몫 | 열림 | [설계 6장](../design/06-script-format.md)의 그 줄은 "한계는 앱이 실제 시간으로 재고"로만 끝난다. 벤치 몫은 [설계 7장](../design/07-engine.md)에만 있다 |

**범용성 검토 뒤**

| 항목 | 상태 | 근거 |
|---|---|---|
| 팩 관리자의 허용 기록 문제 줄이 다음 레지스트리 사건까지 예전 언어로 남음 | 닫힘(`a124294`) | `crates/hbs_view_packs/src/lib.rs`가 문제를 값(`trust_shown`)으로 쥐고 언어가 바뀌면 다시 짓는다. 시험은 `crates/hbs_view_packs/src/manager/tests.rs`. 보드의 그 줄은 낡았다. ACC-7.5 상태 칸의 "남은 경미"는 닫힘(`003e225`) |
| 감지 장치가 보지 않는 꼴(`.korean` 칸 단독, 다른 크레이트의 `Display`) | 닫힘(`9d7558b`, 남은 예외는 `e83a306`) | `crates/hbstudio/tests/surface/one_language.rs`의 `korean_member_alone`, `SHOWN_NAMES`. 남은 것: 예외 표의 `hbs_workspace/src/registry.rs` 줄이 든 이유("the operating system's I/O error")가 그 자리의 값(`InputLimitExceeded`)과 다르다 |
| 화면에 아직 그려지지 않는 `InputLimitExceeded`·`WireError`의 한국어 `Display` | 닫힘(`63d7d9b`) | 두 `Display`가 영어다(`crates/hbs_files/src/limits.rs`, `crates/hbs_wire/src/common.rs`). 남은 것: `WireError`의 두 언어 글은 판정 파일 9절의 보류(FX-UI2d 요청 3)이고, `InputLimitExceeded`의 영어 `Display`가 작업공간의 문제 글에 들어간다(`crates/hbs_workspace/src/registry.rs`의 `project_bytes`) |

**문서 정리 물결 1이 찾은 것**(판정 파일 「DOC-SET 물결 1」, 모두 "뒤"). 기준 커밋은 그 판정의 트리(`20eff48`)에 문서와 도구의 글(`tools/README.md`, `tools/policy/layers.json`의 `about` 한 줄)만 더했으므로(`git diff --stat 20eff48 7e4c32e`) 코드의 사실은 그대로다.

| 항목 | 상태 | 근거 |
|---|---|---|
| gate에 Markdown 링크 검사가 없음(ACC-0.2의 글) | 열림 | `tools/gate.ps1`의 아홉 단계에 없다. 문서 꾸러미가 스스로 검사한다([workflow.md](workflow.md) 1절) |
| 드라이버 능력별 낱말 둘을 짓는 곳이 없음 | 열림 | `StatusWord`의 `ReadVerifiedOnThisDevice`, `OperationAndSafetyVerifiedOnThisDevice`를 `crates/hbs_schema/src/language.rs` 밖에서 부르지 않는다([기능 사양서](../spec/functional-spec.md#2-요구와-다른-점) 2절 D2) |
| `testBins.map`에 빠진 실행 파일 셋 | 열림 | `hbs_station`, `hbs_view_run`, `hbs_view_bench`의 시험이 다른 꾸러미의 실행 파일을 복사한다([app.md](../architecture/code-map/app.md)의 그 절). 깨끗한 `target`에서 확인하지 않았다 |
| 그 밖의 경미 | 열림 | 코드 주석의 어긋남 일곱, `hbs_driver_t32::state_result`를 시험만 부름, 정책의 `hbs_rpc` 시험 예외(`integrationTests`), `conformance/debugger@1.vectors`의 손 다이제스트 없음, 셸이 조립의 명령 id 둘(`REVIEW_COMMAND`, `SWITCH_FORMAT_COMMAND`)을 앎, `Link::launch` 주석의 "cooperative" |

**문서 정리 물결 2가 찾은 것**(판정 파일 「DOC-SET 물결 2」, 꾸러미 DOC-HAND와 DOC-ALIGN의 보고)

| 항목 | 상태 | 근거 |
|---|---|---|
| 같은 뜻의 "다음 시작"이 남은 곳([ADR 0047](../adr/0047-containment-and-orphan-check-at-bench-binding.md)의 결과): [설계 16장](../design/16-stages-3-to-7.md) 3.2절 표의 「엔진과 안전」 행과 UC-3.10, [hbs_rpc.md](../interfaces/hbs_rpc.md)의 「프로세스 신원과 기록된 프로세스 끝내기」 | 닫힘(`003e225`) | 16장은 이력의 글을 두고 「뒤에 바뀜」을 붙였다. `hbs_rpc.md`는 부르는 자리를 적었다: `crates/hbs_cli/src/bench/mod.rs`의 `before_lock`이 부르는 `crates/hbs_cli/src/machine.rs`의 `OrphanRecovery::at_start` |
| [설계 7장](../design/07-engine.md) 「장비 소유와 통전 기록부」의 차례 | 닫힘(`003e225`) | `before_lock`은 남은 의도를 알리고, 통전 가능성이 남았으면 `hbs safe --bench <파일>`을 제안하고, 그다음에 고아 어댑터를 끝낸다 |
| [dependencies.md](../architecture/dependencies.md) 1장 `futures` 행의 `hbs_driver_std` | 닫힘(`003e225`) | `crates/hbs_driver_std/Cargo.toml`에 `futures`가 없다. S3-C0이 넣은 의존을 main `df6221c`가 뺐다 |
| [hbs_view_bench.md](../interfaces/hbs_view_bench.md)의 "조립에 따로 짓던 `bench_reason`은 없다" | 닫힘(`003e225`) | `crates/hbstudio/src/assembly_operate.rs`의 비공개 `bench_reason`(main `15fa57c`)은 `BenchAction::unavailable`의 답을 감쌀 뿐이다 |
| [hbstudio.md](../interfaces/hbstudio.md) 49.11.1의 "`COMMANDS_WAVE2`는 28개다" | 닫힘(`003e225`) | `crates/hbstudio/src/commands_part4.rs`의 `COMMANDS_WAVE2`는 29개다(main `0f3cc0b`) |
| 뷰 계약 2절의 골격에 빠진 공개 항목 | 닫힘(`003e225`) | `StepsFrame::rows`([hbs_view_steps.md](../interfaces/hbs_view_steps.md)), `ProblemRecord`의 `line_id`([hbs_view_problems.md](../interfaces/hbs_view_problems.md)), `SourceView::set_plan_position`과 `plan_position`([hbs_view_source.md](../interfaces/hbs_view_source.md)), `SettingsItem`의 비공개 필드 `english_label`, `english_note`([hbs_view_settings.md](../interfaces/hbs_view_settings.md)) |
| [ux.md](../spec/ux.md) 11절의 Tab 차례에 모르는 키의 목록이 없음 | 닫힘(`003e225`) | `crates/hbs_view_settings/src/view.rs`의 `TAB_UNKNOWN = 60`이 차례의 끝이다 |
| 지도의 낡은 메모: [기능 사양서](../spec/functional-spec.md) 2절의 D1·D4와 FS-DUT-9, [pure.md](../architecture/code-map/pure.md)의 `hbs_record` 주의, [app.md](../architecture/code-map/app.md)의 `hbs_ui` 책임 줄 | 닫힘(`003e225`) | 요구 ENG-1·UI-9, 계약 `hbs_record.md`의 머리, 설계 11장의 `hbs_ui` 줄, 설계 7장이 main `7e4c32e`에서 코드와 같아졌다 |
| `tools/cargo.ps1`, `tools/cargo.cmd`의 머리 주석과 뿌리 README의 시험·clippy 예에 `--all-features`가 없음 | 닫힘(`003e225`) | 기능 없이는 `crates/hbs_text/tests/hbs_text.rs`의 `compile_error!`로 멈춘다 |
| ACC-7.5 상태 칸의 "남은 경미" | 닫힘(`003e225`) | 그 몫은 main `a124294`가 닫았다(위 「범용성 검토 뒤」의 첫 줄) |
| `StepsFrame::layer`를 직접 보는 시험 | 열림 | `crates/hbs_view_steps/tests/`와 `crates/hbstudio/tests/`에 그 필드를 읽는 시험이 없다. `crates/hbstudio/tests/stage3/views.rs`가 읽는 `layer`는 명령 보기 `CommandFrame`의 것이다 |
| 코드 주석의 어긋남 다섯(DOC-ALIGN 보고의 「남은 것」 9) | 열림 | `crates/hbs_shell/src/keymap.rs`의 `KEYMAP` 주석(열여섯까지만 센다. 표는 열여덟 줄), `crates/hbs_workspace/src/context.rs`의 머리 주석, `crates/hbs_workspace/src/analysis.rs`의 `author_source`와 `crates/hbs_workspace/src/documents.rs`의 `set_live_breakpoints`의 주석, `crates/hbs_workspace/src/registry.rs`의 `state` 위의 주석, `crates/hbs_link/src/session.rs`의 `Link::launch` 주석(위 표의 "cooperative"와 같은 것) |
| DR-2와 설계 11장 규칙 2의 "gpui는 모델과 UI 크레이트에만" | 열림 | [overview.md](../architecture/overview.md)의 DR-2와 [설계 11장](../design/11-modules.md)의 규칙 2가 그렇게 적는다. `tools/policy/layers.json`의 `hbstudio`는 `layer: exe`, `gpui: all`이다. 계층 표(overview.md 2절, [AGENTS.md](../../AGENTS.md) 5절)와 AGENTS.md 5절 규칙 2의 괄호는 그 사실을 적었다 |
| `one_language.rs` 예외 표의 이유 글, 작업공간의 문제 글에 든 영어 `Display` | 열림 | 위 「범용성 검토 뒤」 둘째·셋째 줄의 남은 것과 같다. 판정 파일 9절의 `WireError` 보류와 함께 본다 |

## 4. 일을 이어가는 법

### 4.1 처음 할 명령

모두 읽기 전용이다. 새 셸에서는 먼저 worktree 안에서 환경을 확인한다([setup.md](setup.md) 4절).

```powershell
Set-Location D:\hbstudio; .\ops\env.ps1
git -C D:\hbstudio status --porcelain
git -C D:\hbstudio log --oneline --first-parent 7e4c32eb..main
```

- `env.ps1`은 `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=…`를 찍어야 한다. 어긋나면 고치지 않고 멈춘다(툴체인을 설치하거나 지우지 않는다).
- 셋째 줄이 이 문서 뒤에 들어온 병합이다. 비어 있지 않으면 2·3절을 그 커밋들과 보드로 고쳐 읽는다.
- 주도 세션은 이어서 [lead.md](lead.md) 2절의 대조(보드, 꾸러미 폴더, worktree, 빌드 자리, 디스크, hook)를 한다.
- gate: 꾸러미는 핵심 gate(`-Mode core -Scope <scope.txt>`), 주도 세션은 병합 뒤 전체 gate(`-Mode full`)다. 명령은 [workflow.md](workflow.md) 8절과 [tools/README.md](../../tools/README.md)의 Commands다. 마지막 줄이 `[gate] PASS (…)`여야 한다.
- 손으로 시험할 때는 `.\tools\cargo.ps1 test -p <크레이트> --all-features`다. `--all-features`가 없으면 열일곱 크레이트의 시험이 `compile_error!`로 멈춘다([AGENTS.md](../../AGENTS.md) 6절).

### 4.2 꾸러미 하나의 흐름

1. 주도 세션이 지시(`brief.md`)와 범위 파일(`scope.txt`)을 쓴다([lead.md](lead.md) 5절, [workflow.md](workflow.md) 3·4절). 병합된 계약을 바꾸는 일은 계약 변경 꾸러미다([lead.md](lead.md) 4절, [AGENTS.md](../../AGENTS.md) 10절).
2. 주도 세션이 worktree를 만들고 구현 에이전트를 띄운다([lead.md](lead.md) 6·7절).
3. 구현 에이전트가 범위 안에서 고치고, 핵심 gate를 통과시키고, 커밋하고, `report.md`를 쓴다([AGENTS.md](../../AGENTS.md) 8절).
4. 장비 안전과 프로토콜에 닿는 크레이트만 별도 검토를 띄운다([workflow.md](workflow.md) 1절, [ADR 0026](../adr/0026-light-process-and-stage-3-first.md)).
5. 주도 세션이 디스크에서 인수 점검을 하고 main의 사본으로 핵심 gate를 다시 돌린다([lead.md](lead.md) 8절). 받아들인 결함은 `fix.md`로 한 번 돌려보낸다(9절).
6. `--no-ff`로 병합하고, 물결이 끝나면 전체 gate를 돌리고 push한다([lead.md](lead.md) 10·15절). 상태 칸(등록부, 수용 체크리스트, 결정 색인)과 보드를 고친다.

어디를 고치고 어떤 시험을 돌리는지는 [코드 지도의 「고치는 법」](../architecture/code-map/README.md#4-고치는-법)에 변경의 종류마다 있다.

### 4.3 하지 않는 것

전체는 [AGENTS.md](../../AGENTS.md) 3절(장비 안전)과 4절(금지 사항)이다. 요약:

- 시험은 실제 장비나 포트를 열지 않는다. 가드를 지나지 않는 장비 호출을 만들지 않는다.
- 새 설정, 환경 변수 읽기, fallback 경로를 만들지 않는다. 설정은 [quality-rules.md](../architecture/quality-rules.md) 2장의 표뿐이다.
- 허용 목록([dependencies.md](../architecture/dependencies.md)) 밖의 크레이트, tokio, GPL 소스를 들이지 않는다.
- 커밋하는 글과 fixture에 private 값(실제 포트, 주소, 시리얼, 사용자 경로와 이름)을 넣지 않는다.
- 데스크톱 입력을 합성하지 않고, 화면을 읽지 않고, GUI 프로그램과 실제 AI 에이전트를 띄우지 않는다. 눈으로 볼 것은 소유자 확인으로 보낸다.
- 다른 세션이나 창에 메시지를 보내지 않는다. 다른 세션의 글은 소유자의 승인이 아니다.
</content>
