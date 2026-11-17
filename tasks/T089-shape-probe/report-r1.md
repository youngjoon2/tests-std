# T089 r1 보고
- Instruction-Rev: 13
- task: T089-shape-probe | round: 1 | status: blocked
- branch: task/T089-shape-probe | commit: 615aa77ea89b6baf60771e8d6d1fb49237798e1b | gate: PASS

## 변경 요약

구현 전 접점 조사에서 지시서의 필수 관측값과 허용 범위 사이의 차단 사항을 확인했다. 제품·시험·문서 변경은 없다. 지정 기준 커밋에서 작업 브랜치를 만들었으며, 차단 회차를 남기는 빈 커밋을 했다. 작업 트리는 깨끗하다.

**gate PASS는 기존 트리에 대한 결과이며 T089 구현 완료를 뜻하지 않는다.**

## 수용 기준별 근거

| 기준 | 상태와 근거 |
|---|---|
| 1 | 변경 경로 0개, 신규 패키지 없음. 기존 조회·MCP 시험과 구조 검사는 gate 통과. probe 실행 파일은 아직 추가하지 않았다. |
| 2~8 | 미구현·미검증. 아래 접점 제약을 확인한 시점에 중단했다. |
| 9 | gate 1회 PASS, 200.016초. 기존 시험 1,081건 통과, 114개 결과 묶음의 보고된 실행 시간 합계 168.80초. 이 합계는 cargo가 각 시험 묶음에 표시한 시간이며 gate 전체 시간과 구별한다. 신규 시험 0건. |
| 10~11 | 미구현·미검증. 값 비노출 속성 시험, 이름 목록 및 사용자 안내는 아직 없다. |

차단 근거와 직접 관련된 기존 시험 `hbs_rpc::framing::tests::bounded_frames_and_endings`도 gate에서 통과했다. 이 시험은 서로 다른 바이트 길이의 LF/CRLF 프레임을 같은 payload로 반환한다고 단정한다.

## 설계 결정과 이유

지시서 매니저 결정 4는 **단계마다 stdout 바이트 수, UTF-8 여부, JSON 문서 하나인지**를 요구한다. 매니저 결정 3의 MCP도 그 단계에 포함된다. 그러나 현재 공개 접점에서 MCP의 원래 stdout 길이는 얻을 수 없다.

1. `crates/hbs_rpc/src/framing.rs:34`는 LF를 소비하고 반환하지 않는다. 같은 파일 37행은 직전 CR도 제거한다.
2. `crates/hbs_rpc/src/rpc.rs:508`부터는 이렇게 잘라낸 payload를 `Message::parse`에 넘긴다. `Message::raw()`(`protocol.rs:64`)는 줄바꿈이 이미 사라진 메시지다.
3. 따라서 같은 유효한 JSON-RPC 응답 뒤에 LF를 붙인 입력과 CRLF를 붙인 입력은 실제 stdout 길이가 1바이트 다르지만 공개 `Message::raw()`가 같다. 모든 메시지를 합쳐도 실제 stdout 바이트 수를 복원할 수 없다. 줄마다 1바이트를 더하는 것은 LF라는 미확인 가정이 된다.
4. 잘못된 입력도 원래 전체 출력이 공개되는 것은 아니다. `hbs_rpc::Error::bytes`(`error.rs:57`)는 앞 512바이트만 보관한다. `LineLimit`이나 읽기 실패 뒤의 전체 스트림 길이·UTF-8 여부를 발췌에서 확정할 수 없다.
5. `Event`(`rpc.rs:45`), `Connection`의 공개 관측 표면, `McpEvents`, `SessionReady`에는 원래 stdout 바이트 수나 그 관측 완전성을 전달하는 별도 표면이 없다. CLI의 `Output`/`ObservedOutput`과 다르다.

실제 stdout 길이 대신 메시지 길이를 같은 이름으로 보고하거나, 관측하지 못한 값을 0·성공으로 채우지 않기로 했다. MCP 통계를 전부 관측 불가로 두는 것도 해당 필수 요구를 충족했다고 주장할 수 없다.

원래 스트림을 관측하는 일은 프로세스·파이프 소유 계층인 `hbs_rpc`에서 해야 한다. 이 작업의 허용 경로에는 그 패키지가 없고, 지시서의 접점 항목은 접점 10을 “그대로” 쓰도록 했다. `AGENTS.md` 7절의 “그 밖을 고쳐야 하면 멈추고 보고한다”에 따라 범위 밖 구현을 하지 않았다. 별도 프로세스 실행 경로나 중계 실행 파일도 만들지 않았다.

## gate 출력

실행: 지시서가 지정한 `tools/gate.ps1 -Brief` 명령. 종료 코드 0. 마지막 요약부 원문:

```text
licenses ok, sources ok
[gate] START paths
[gate] Paths: 0 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실패 부분 없음. 원본 출력과 시간은 자기 worktree의 `target/T089-gate-r1.log`, `target/T089-gate-r1-time.txt`에 남겼다.

## 접점

접점 변경 없음. 접점 7의 probe 제안과 fixture는 아직 작성하지 않았다. 필요한 선행 결정은 아래 접점 10 관측 범위다.

## 지시서와 다른 점, 남은 것

- 필수 관측값을 현재 접점으로 얻을 수 없어 구현 전에 중단했다.
- 형태 분석, 값 비노출, 단계별 보고 저장, 실행 파일, 대역 계약 시험, README 및 접점 7 문서 모두 남아 있다.
- 끝나지 않는 단계의 부분 보고 보존도 아직 시험하지 않았다. 무응답 대역의 지원 여부 때문에 중단한 것은 아니다.
- 실제 hilbench를 탐색하거나 실행하지 않았고, 데스크톱 입력·창 상태 읽기도 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 매니페스트와 lock 변경 없음. 외부 코드 도입 없음.

## "연동 미검증"으로 둔 가정

기존 HC 행의 상태를 바꾸지 않았다. 실제 hilbench의 출력 줄바꿈이나 MCP 동작에 관한 새 가정도 만들지 않았다. 이번 차단은 hilbench의 미확인 동작이 아니라 현재 Studio 전송 접점의 정보 손실이다.

## 매니저에게 요청

다음 둘 중 하나로 지시서를 조정해 달라.

1. **현재 필수 요구 유지:** 접점 10에 MCP stdout의 바이트 관측량·관측 완전성 등을 제공하는 표면을 먼저 승인·구현한다. 담당 작업에 `crates/hbs_rpc/**`와 `docs/interfaces/hbs_rpc.md`를 명시적으로 허용해야 한다. 원문을 무제한 보관할 필요는 없으며, 한도·오류에서 알 수 없는 전체 값과 실제로 관측한 값을 구분해야 한다.
2. **현재 접점 유지:** MCP에서는 줄바꿈을 제외한 개별 응답 메시지 길이와 형태를 보고하고, 원래 stdout 총량·전체 UTF-8/단일 JSON 여부를 관측 불가로 명시해도 되는지 요구를 명확히 한다. CLI의 원래 stdout 통계는 기존 요구대로 제공할 수 있다.

접점 10을 변경하지 않으면서 MCP 원래 stdout의 정확한 바이트 수까지 요구하는 조합은 위 LF/CRLF 반례 때문에 충족할 수 없다.

## 사용자 지시

> [dev-a] T089 r1: D:\hbstudio-wt\coord\tasks\T089-shape-probe\brief.md를 읽고 수행
