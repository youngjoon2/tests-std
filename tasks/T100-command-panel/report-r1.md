# T100 r1 보고
- Instruction-Rev: 13
- task: T100-command-panel | round: 1 | status: blocked
- branch: task/T100-command-panel | commit: 63d514f8c5a2d3b5b978d50339bb4a8f10fa64d2 | gate: FAIL

## 변경 요약

지시서의 필수 견본 실행 파일과 승인된 의존성 목록 사이의 누락을 확인하여 구현 전에 중단했다. 제품·시험·매니페스트·lock 변경은 없다. 지정된 기준 커밋 192adb93de6fede40ab91080a4568345c6fa44e1에서 지정 브랜치를 만들었고, 중단 시 중간 커밋을 남기라는 AGENTS.md 7절에 따라 파일 변경 없는 빈 커밋을 남겼다. 작업 트리는 깨끗하다.

현재 지시서는 dev 의존으로 gpui(test-support), hbs_catalog, 필요할 때 hbs_shell만 명시한다. 그러나 사용자 점검용 실제 창을 여는 견본에는 gpui_platform이 필요하다. 이 크레이트는 저장소 전체 허용 목록과 lock에는 이미 있지만, 이번 지시서의 승인된 의존성 변경 목록에는 없다.

## 수용 기준별 근거

| 기준 | 결과 |
|---|---|
| 1 | 일반 의존 추가 없음. 패키지를 만들지 않아 요청된 cargo tree 명령은 실행하지 않았다. |
| 2~11 | 미구현·미검증. 선택·상태·카드·가상 목록·포커스의 공개 접점을 조사했다. |
| 12 | 차단 사유. 실제 창을 여는 견본에 필요한 플랫폼 생성 크레이트가 작업의 승인 목록에 없다. |
| 13 | 이 보고서 작성. 시험 0개, 시험 실행 시간 0초. gate 미실행, gate 실행 시간 0초. PASS로 보고하지 않는다. |

## 설계 결정과 이유

- 필요한 변경은 새 패키지의 dev 의존 한 줄 `gpui_platform.workspace = true`다. 일반 의존은 늘리지 않는다.
- 고정 GPUI 커밋 e8bc16acee5ae1937600d571d441c4b5d7b0d288의 `crates/gpui/src/app.rs:240`에서 확인한 Application 생성 표면은 `Application::with_platform(Rc<dyn Platform>)`다. gpui 자체가 Windows 플랫폼을 만들어 주는 생성자는 없다.
- 같은 커밋의 `crates/gpui_platform/src/gpui_platform.rs:16`의 `application()`이 `current_platform(false)`를 만들어 위 생성자에 넘긴다. Windows 분기는 같은 파일의 `gpui_windows::WindowsPlatform`을 사용한다.
- 기존 `crates/hbs_view_settings/examples/settings.rs`와 `crates/hbs_view_diagram/examples/diagram.rs`도 `gpui_platform::application()`으로 견본을 시작하고, 각각의 매니페스트에 gpui_platform dev 의존이 있다.
- hbs_shell은 플랫폼 생성 함수를 다시 내보내지 않는다. gpui의 test-support로 제공되는 시험 플랫폼은 사용자가 실제 창을 보고 점검하는 수용 기준 12의 대체물이 아니다.
- Windows 플랫폼 직접 구현·전이 의존 직접 참조·다른 패키지의 실행 파일 변경은 이 UI 패널 작업의 적절한 해결책이 아니다.

중단 근거: `docs/architecture/dependencies.md` 2절 3항은 **“개발자는 지시서가 그 크레이트를 명시한 작업에서만 매니페스트에 추가한다. 승인만으로는 추가하지 않는다.”**라고 명시한다. AGENTS.md 7절은 막히면 보고서에 blocked와 질문을 적고 턴을 끝내도록 정한다. 위 규칙의 적용은 저장소 전체 허용 여부와 이번 작업의 직접 의존 추가 승인을 구분한 것이다.

## gate 출력

없음. 의존성 범위 차단으로 구현과 gate를 실행하지 않았다. 머리의 FAIL과 마지막 REPORT의 FAIL은 gate PASS를 얻지 못했다는 표기이며, gate를 실행하여 실패했다는 주장이 아니다.

환경 초기화는 성공했다: Rust 1.98.1, x86_64-pc-windows-msvc. 툴체인 설치·변경은 하지 않았다.

## 접점

변경·제안 없음. Workspace의 보이는 문서, 공유 SelectionModel, KnowledgeSupply의 카드 조회·재시도, VirtualList·FocusRegion을 사용할 수 있음을 조사했다. 패널 생성 함수나 fixture는 아직 작성하지 않았다.

## 지시서와 다른 점, 남은 것

T100 구현 전체가 남아 있다. 의존성 추가가 명시된 수정 지시서에서 이어서 수행해야 한다. 사용자가 점검할 견본 실행 명령·점검표, 실제 표시 문구 표·근거, 시험 수·시간, cargo tree, gate 결과는 구현 후에 제공할 수 있다.

실제 GUI 실행, 데스크톱 입력 합성, 화면·창 읽기, 실제 hilbench·장비·AI 에이전트 실행을 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

변경 없음. 외부 코드 도입 없음.

요청할 gpui_platform은 workspace.dependencies에 이미 같은 GPUI 커밋으로 고정되어 있고 Cargo.lock에도 있다. 해당 커밋의 `crates/gpui_platform/Cargo.toml`에서 `license = "Apache-2.0"`를 먼저 확인한 뒤 생성 API를 읽었다. 새 외부 패키지나 버전 변경을 요청하는 것이 아니다. 승인 후에는 새 hbs_view_command 패키지의 lock 의존 목록에 기존 gpui_platform을 참조하면 된다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 구현을 시작하면 기존 HC-162·HC-203의 미검증 표시, Q-05의 부분 카드와 이어 읽기 미호출, HC-188의 조회 비교 근거를 유지해야 한다. 이번 회차에 이를 화면으로 구현했다고 주장하지 않는다.

## 매니저에게 요청

수정 지시서의 승인된 dev 의존에 `gpui_platform`을 명시해 주기 바란다. 구체적인 매니페스트 변경은 다음 한 줄이다.

```toml
[dev-dependencies]
gpui_platform.workspace = true
```

루트 workspace.dependencies에는 이미 선언되어 있으므로 루트 변경 범위는 기존 지시서대로 members 한 줄이면 충분하다. 실제 견본 창 실행은 승인 요청 대상이 아니며, 다음 회차에서도 지시서대로 직접 실행하지 않고 사용자 확인 대상으로 남긴다.

질문: 위 dev 의존을 명시한 수정 지시서로 계속해도 되는가?

## 사용자 지시

> [dev-b] T100 r1: D:\hbstudio-wt\coord\tasks\T100-command-panel\brief.md를 읽고 수행
