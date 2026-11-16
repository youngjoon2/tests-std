# T010 r1 보고
- Instruction-Rev: 6
- task: T010-zed-docs | round: 1 | status: done
- branch: task/T010-zed-docs | commit: 4f40e14aca9e971310b705ec6cb6951853fd00cd | gate: PASS
- base: main@2c5d32eb4a8becd8111332e6464b71b891648bd6

## 변경 요약

- ADR 0009와 색인을 추가했다. 사용자 지시 원문, 참고 범위, GPL 코드 경계, 계획 5.5·ADR 0005·0006에서 바뀌는 부분, 매니저 확정 결정과 미정 M1·Q2·Q3를 기록했다.
- 설정을 일곱 개로 맞추고 설정 화면·파일·UI 상태·자식 프로세스 고정 값의 규칙을 정리했다. 잘못된 모양 설정에만 기본값과 지속 오류 표시를 쓰는 FB 예외를 명시했다.
- UX에 One Dark/One Light 전체 토큰 표, 토큰 대응, 디버거 키 문맥, AI 대화 요소와 설정 화면을 반영했다. 라이선스 고지의 저작권자와 Feather 유래분도 명시했다.
- 허용된 문서 6개만 변경했다. 코드·테스트·의존성·gate는 바꾸지 않았다. 커밋 후 작업 트리는 깨끗하다.

## 수용 기준별 근거

| 기준 | 근거와 관찰 결과 |
|---|---|
| 1 | `docs/adr/0009-zed-as-reference.md`의 머리 표·배경·결정·근거·결과가 ADR 형식이다. 결정 1~2에 참고 범위·에디터 제외·라이선스, 결정 4~6에 매니저 결정과 미정, 결과 표에 계획 5.5·ADR 0005·0006 변경 관계를 기록했다. `docs/adr/README.md` 색인에 0009 한 줄을 추가했다 |
| 2 | 아래 C 번호별 반영 표. C3~C9, C12~C16 모두 반영했다 |
| 3 | UX·requirements·quality-rules·reviewer에서 옛 설정 수, 테마·글꼴 설정 일괄 금지, One Light 값 부재, 룩앤필만 참고한다는 현재 규칙이 남지 않았음을 검색했다. 변경할 수 없는 옛 문장은 아래 목록으로 분리했다 |
| 4 | UX 9절 토큰 표 49개 데이터 행을 참고서 2.2절 표와 문자열로 대조해 완전히 같음을 확인했다. 고정 커밋의 `one.json`·LICENSE 링크, MIT와 `Copyright (c) 2014 GitHub Inc.`가 있다 |
| 5 | 기준 커밋과의 diff에서 `docs/plan.md`, ADR 0001~0008, 문서 01~05, `AGENTS.md` 변경이 없음을 확인했다. 실제 변경 경로는 허용된 6개뿐이다 |
| 6 | 지정 gate exit 0, PASS. Rust 1.98.1 MSVC 확인, format·clippy·tests·dependencies·paths 모두 통과했다. 테스트는 속성 5개, 읽기 계약 32개, doctest 2개가 통과했다 |

문서 확인: 변경 파일 6개 모두 UTF-8 LF(CR 바이트 0), `git diff --check` 통과. 별도 읽기 점검에서도 원천 대비 미확인 상태, 설정·FB 일관성, ADR 형식, 토큰 표의 결함을 찾지 못했다. 이는 매니저가 요청하는 공식 리뷰를 대신하지 않는다.

| C 번호 | 고친 파일과 절 | 반영 내용 |
|---|---|---|
| C3 | `docs/architecture/quality-rules.md` 2장 ST 표·ST-1·ST-3·ST-6 | 일곱 설정과 기본값·적용 시점, UI 상태 분리, 금지 설정 범위, 설정 화면·파일 규칙 |
| C4 | `docs/spec/requirements.md` 1.10 수용 기준·3장 범위 밖 | 일곱 설정 및 One 밖 테마·글꼴 이름 등 제외 범위, 즉시 반영과 모양 오류 표시 |
| C5 | `docs/spec/ux.md` 9절·11절 | 테마 모드·크기 설정, 두 테마 전체 토큰 값과 이름·대응, 설정 화면 |
| C6 | `docs/spec/ux.md` 10절 | 다크·라이트 선택 미정 제거, 세션 밖 F5와 F4 시작의 Zed 근거 및 남은 문맥 미정 |
| C7 | `docs/spec/ux.md` 7.1절 | Zed 키 문맥과 hbstudio 적용 출발점을 분리한 표 |
| C8 | `docs/spec/ux.md` 3절·9절 | 추가에 created 색 허용, PASS 등 결과 상태의 아이콘+문구 필수를 같은 자리에 명시 |
| C9 | `docs/architecture/quality-rules.md` 9장 LC-4, `docs/spec/ux.md` 9절, ADR 0009 결정 2 | One MIT의 GitHub Inc., Lucide ISC와 Feather 유래분 MIT의 Cole Bemis 고지 |
| C12 | `docs/process/reviewer.md` 4절 표 3번 | 설정 표를 기준으로 검사, ST-7·ST-6·FB 예외 참조 |
| C13 | `docs/architecture/quality-rules.md` 2장 ST 표 2~4·M1 문단, ADR 0009 결정 6, UX 10절 | 경로가 어댑터/CLI 중 무엇인지와 하나로 충분한지 미정 유지 |
| C14 | `docs/architecture/quality-rules.md` 2장 ST-4·ST-7, ADR 0009 결정 6 | 자식 프로세스 고정 값의 출처·버전·집중 위치·미검증 규칙. MCP 상속 정책·실행 승인은 미정 |
| C15 | `docs/spec/ux.md` 8.1절, ADR 0009 결정 5 | 항상 허용·항상 거절은 이유와 함께 비활성 |
| C16 | `docs/architecture/quality-rules.md` 2장 ST-6·3장 FB 예외, UX 11절, ADR 0009 결정 5 | 모양 오류에 문서 기본값 사용과 지속 오류 표시, 파일 보존. 경로 오류에는 예외 미적용 |

C1은 지시서대로 매니저가 병합 때 반영한다. C2·C10·C11은 원본을 고치지 않고 ADR 0009의 변경 관계로 반영했다. 수용 기준의 C 번호 중 미반영 항목은 없다.

## 설계 결정과 이유

- ADR 0009는 승인된 매니저 적용을 기록하되 원래 D5·D6 전체를 폐기한 것처럼 쓰지 않았다. 참고 범위와 설정 수의 변경만 명시하고 기존 gpui·자체 위젯·ACP 경계를 유지했다.
- 미확인과 출발점을 구분했다. Zed의 F10/F11 문맥은 사실 표로, hbstudio에서의 적용은 출발점·미정으로 썼다. 폰트 글리프와 Windows fallback 결과는 확인 필요로 남겼다.
- ST-7은 C14를 충족하는 관리 규칙으로 지금 반영했다. 상속 차단 방식의 확정이나 실제 에이전트 실행 승인으로 넓히지 않았다.
- 설정 파일 위치와 글꼴 크기의 hbstudio 허용 범위는 이번에 정하지 않았다. 설정 표는 값·빈 값·적용 시점을 구분해 경로 오류가 기본 경로 탐색으로 이어지지 않게 했다.
- 참고서는 허용 범위 밖의 새 문서로 복사하지 않고 조율 경로를 인용했다. 토큰 표는 UX 안에서 직접 확인할 수 있도록 전체를 옮겼다.

## gate 출력

실행 명령:

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T010-zed-docs\brief.md
```

출력 보관: 개발 worktree의 `target/t010-gate-r1.log`(커밋하지 않는 생성물). 최종 요약부는 다음과 같다. gate 실패 부분은 없다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 16 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-afcd6f0f12754bf49427f32b166cc9a1.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

없음. 공개 인터페이스와 fixture 변경 없음.

## 지시서와 다른 점, 남은 것

지시서 범위 이탈 없음. 초안과 참고서가 다르거나 매니저 결정으로 갱신된 부분은 다음처럼 처리했다.

| 초안의 내용 | 적용한 기준 |
|---|---|
| ADR 사용자 인용의 띄어쓰기·마침표가 다름 | 참고서 머리 표와 지시서의 원문을 그대로 인용 |
| ADR의 번들 글꼴에 한글이 없다는 단정 | 참고서 2.6·6.1절의 파일 미검사·추정·확인 필요를 적용 |
| ADR의 핵심 주장 107개를 확인했고 틀린 것이 없다는 요약 | 전부 완전 검증으로 읽힐 수 있어 생략. 참고서 6.2절의 실제 구분은 supported 98, partly 9, wrong·unsupported·unreachable 0 |
| UX의 진행 중 step 키가 모두 아무 일도 하지 않는다는 설명 | 참고서 2.11절에 따라 Zed는 정지 밖 F10=앱 메뉴, F11=전체 화면임을 기록. Studio의 step 요청 제한과 별도로 구분 |
| 설정 초안의 ST-7 반영 보류 가능 메모 | 참고서 C14와 T010 수용 기준에 따라 관리 규칙만 반영하고 Q2 미정 유지 |
| 모르는 키의 보존·표시만 적은 ST-6 세부 | 참고서 3.5절과 UX 초안대로 수정 전 파일 덮어쓰기 금지도 명시 |
| Q1·Q4·M2·M3·M4의 미정 표기 | T010 매니저 결정을 적용. M1·Q2·Q3는 미정 유지 |

수정할 수 없는 문서에 남는 옛 문장(행 번호는 이번 기준 커밋과 동일):

| 파일·절·행 | 남는 문장 또는 차이 | 처리 |
|---|---|---|
| `AGENTS.md` 3절 L37 | "설정은 넷뿐이다" | C1. 매니저가 병합 때 수정 |
| `docs/plan.md` 5.5절 L251 | "설정은 네 개뿐", "테마·글꼴·키맵·타임아웃·기능 플래그 설정은 두지 않는다" | 승인된 원본 보존. ADR 0009 결정 4·결과 표가 변경 기록 |
| `docs/plan.md` 5.1절 L196 | "Zed의 룩앤필만 따른다", Lucide ISC만 표기 | 원본 보존. ADR 0009의 참고 범위·라이선스 경계를 따름 |
| `docs/adr/0005-inhouse-widgets-on-pinned-gpui.md` 결과 L38 | "가져오는 것은 룩앤필뿐이다", Lucide ISC만 표기 | 원본 보존. ADR 0009가 범위를 넓히고 고지 대상을 보완 |
| `docs/adr/0006-ai-via-acp-three-agents.md` 결과 L41 | "제품의 설정은 hilbench 실행 파일 경로까지 네 개" | 원본 보존. ADR 0009가 일곱 개로 변경 |
| `docs/plan.md` 2장 L41·5.1절 L197, ADR 0005 결과 L38 | Zed 번들 글꼴에 한글이 없다는 단정 | 원본 보존. 참고서 2.6·6.1의 확인 필요를 ADR 0009·UX에 명시 |
| `docs/architecture/dependencies.md` 2장 L44 | 같은 글꼴 단정 | 수정 허용 경로 밖이다. 후속 문서 정리 시 확인 수준을 맞출 필요가 있음 |

기능의 구현·화면 실측은 이번 문서 작업의 범위가 아니다. 실제 에이전트·hilbench 실행, 웹 추가 조사, GPL 크레이트 소스 열람은 하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

- 의존성과 lock 변경 없음. 가져온 제품 코드 없음.
- UX에 옮긴 색 값의 출처: Zed v1.28.1, 커밋 `e8bc16acee5ae1937600d571d441c4b5d7b0d288`, `assets/themes/one/one.json`. MIT, `Copyright (c) 2014 GitHub Inc.`. 이번에는 제공된 참고서 2.2절에서 옮겼으며 외부 원본을 새로 조사하지 않았다.
- 아이콘 자산을 가져오지 않았다. 향후 upstream Lucide ISC와 Feather 유래분 MIT(`Copyright (c) 2013-present Cole Bemis`)를 함께 고지하는 규칙을 문서에 반영했다.

## "연동 미검증"으로 둔 가정

- 새로운 hilbench 가정 없음.
- 사용자 MCP 서버 상속 차단은 미정·실행 미확인으로 유지했다. Claude 어댑터 전달은 구조에서 내린 결론이고 Codex·Copilot도 차단을 검증하지 않았다.
- ST-7에 따라 향후 실행 미확인 고정 값은 `docs/contracts/assumed-contract.md`에 출처·버전과 함께 등록하고, 그 값에 기대는 화면 요소는 "연동 미검증"으로 표시해야 한다. 이번에는 가정 목록을 수정하지 않았다.
- 에이전트 빈 경로의 "사용 불가" 해석도 기존처럼 가정으로 남겨 M5 전 매니저 확정을 기다린다.

## 매니저에게 요청

- 지시서에 예정된 C1을 병합 때 반영해 `AGENTS.md`의 설정 수를 맞춰 주기 바란다.
- M1(에이전트 경로), Q2(MCP 상속), Q3(Zed 코드)의 미정은 후속 작업에서 결정한다. 이번 작업을 막는 질문은 없다.
- 수정 범위 밖 `dependencies.md`의 글꼴 단정은 후속 정리 대상으로 제안한다. 계획·옛 ADR은 그대로 보존한다.

## 사용자 지시

이번 작업을 지시한 창 입력 원문:

> [dev-b] T010 r1: D:\hbstudio-wt\coord\tasks\T010-zed-docs\brief.md를 읽고 수행

작업 기준으로 함께 받은 사용자 원칙 중 적용한 문장:

> 현재 사용자의 목표와 명시한 요구사항을 설계의 기준으로 삼는다.
> 기존 코드, 구조, 주석, 과거 구현은 현황과 의존관계를 파악하는 자료이며, 그 자체로 보존 의무가 되지 않는다.
> 불필요한 전면 재작성을 강제하지 않는다. 유효한 기능 계약, 사용자 데이터와 다른 작업자의 변경을 확인하고 보호한다.
> 통상적인 구현 선택은 스스로 결정한다. 목표나 영향 범위가 크게 달라지는 불명확한 사항만 질문한다.

T010이 전달한 제품 책임자 지시 원문(2026-11-16)은 ADR 0009 배경에 그대로 기록했다.
