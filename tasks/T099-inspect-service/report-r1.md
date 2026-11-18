# T099 r1 보고
- Instruction-Rev: 13
- task: T099-inspect-service | round: 1 | status: blocked
- branch: task/T099-inspect-service | commit: 941eb2986d069edfbf91cbb51f3a17c93b036b22 | gate: PASS

## 변경 요약

제품 코드·시험·접점 문서는 변경하지 않았다. 지정 기준 커밋 `778cabdfb1bcf99f7cdf7c768ee68ed6fe2760e6`에서 작업 브랜치를 만들고 지시서, 필독 문서 및 관련 공개 표면을 확인했다. 구현 전에 접점 부족을 확인하여 지시서의 범위 밖 규칙에 따라 멈췄다.

차단 사유는 **검사 경로를 송신 없이 사전 판정할 공개 접점이 없음**이다. 지시서 결정 4는 경로를 포함한 사용 불가 이유를 화면이 요청 전에 읽도록 요구한다. 그러나 클라이언트에서 해당 판정에 접근하는 유일한 공개 호출은 유효한 입력이면 즉시 요청을 큐에 넣는 `Session::inspect`다.

## 수용 기준별 근거

| 기준 | 결과와 근거 |
|---|---|
| 1 | 파일 변경 없음. 매니페스트·lock 및 기존 시험은 수정하지 않았다. gate 결과는 아래에 기록한다. |
| 2~4 | 미구현. 세션 공유·독립 응답 대기·저장본/형식 판정의 기존 구현만 확인했다. |
| 5 | 차단. 경로 사유를 요청 전에 동일한 판정으로 얻는 공개 접점이 없다. 아래 코드 근거 참조. |
| 6~9 | 미구현. 결과 저장소·행 연결 조율·주입 표면·소비자 fixture를 추가하지 않았다. |
| 10 | 미구현. 구현하지 않은 기능을 제공한다고 접점 문서에 쓰지 않았다. |
| 11 | gate 및 시험 수·시간은 아래에 기록한다. 기준 커밋 검증이며 T099 기능 수용을 뜻하지 않는다. |

## 설계 결정과 이유

1. 지시서 결정 4: “화면이 요청 전에 읽을 수 있다”, 경로는 “`Session::inspect`의 이유 그대로”, “이유를 바꾸거나 합치지 않는다”. 이를 충족하려면 송신하지 않는 사전 판정이 필요하다.
2. `crates/hbs_hilbench/src/session.rs:528`의 `Session::inspect`는 준비·검사 도구·경로를 검사하고, 같은 함수의 552행에서 `wire::feature_call`을 즉시 호출한다. 반환 future를 poll하기 전에도 송신 큐 등록이 일어난다. 따라서 이 함수를 단순 상태 조회로 호출하거나 반환 future를 버리는 방식은 사용할 수 없다. 접점 7 문서 9.1절도 즉시 큐 등록과 future 포기가 원격 취소가 아님을 명시한다.
3. 같은 파일 536행의 경로 판정은 `inspect_path::contained`다. 이 함수는 `crates/hbs_hilbench/src/inspect_path.rs:98`의 `pub(crate)` 함수이고, 모듈도 `src/lib.rs:7`에서 비공개다. `SessionReady.inspect`는 도구 판정만 보관한다. 나머지 공개 세션 표면에도 특정 검사 경로의 송신 없는 판정은 없다.
4. 모델에서 별도 경로 판독기를 만들면 접점 7 문서 9.2절의 드라이브/UNC, `.`/`..`, ASCII 대소문자, 장치명, 모호한 구성요소 등의 규칙을 중복 유지해야 한다. 클라이언트가 반환한 원래 판정과 근거를 사용하는 요구를 대신하는 구현으로 두지 않았다.
5. 지시서 범위 밖 규칙은 “`hbs_hilbench`, `hbs_doc`의 변경. 모자라면 멈추고 보고한다”다. AGENTS.md 8절도 남의 접점 변경을 직접 하지 말고 보고서에 요청하도록 정한다. 따라서 클라이언트 수정이나 임의의 요구 축소 없이 여기서 중단했다.

## gate 출력

실행 명령:

```powershell
.\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T099-inspect-service\brief.md
```

- gate: PASS, 종료 코드 0, 전체 벽시계 시간 297.686초.
- 시험: 로그의 결과 요약 124개(0개 시험인 doc-test 묶음 포함), 1,196 passed / 0 failed / 0 ignored. 각 시험 묶음이 출력한 실행 시간의 합은 231.01초다. 이 합은 빌드·의존성 검사 등을 포함하는 gate 전체 시간과 다르다.
- 새 T099 시험은 0개다. 위 수치는 수정하지 않은 기준 트리의 회귀 검증이다. T099 수용 기준 충족을 뜻하지 않는다.
- 빈 중간 커밋은 gate가 검사한 트리와 바이트가 같다. 작업 트리는 깨끗하다.

마지막 요약부 원문(실패 부분 없음):

```text
licenses ok, sources ok
[gate] START paths
[gate] Paths: 0 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

새 공개 표면과 fixture는 없다. 접점 7 담당에게 필요한 추가 기능을 요청한다.

- 준비 상태, `SessionReady.inspect`, 검사 경로를 **요청 없이** 확인하고 원래 `Unavailable`(이유·requested_path·도구 목록·contracts 포함)을 반환하는 공개 표면.
- 기존 `Session::inspect`도 같은 내부 판정을 사용하여 사전 판정과 실제 송신의 규칙이 갈라지지 않을 것.
- 사전 판정은 연결·준비·도구 호출·파일 IO를 하지 않을 것.
- 유효 경로의 반복 사전 판정에서도 수신 요청 수가 늘지 않으며, 잘못된 경로와 도구 사용 불가의 이유·원문이 실제 검사 호출과 같은지 시험할 것.

가능한 표면의 예는 `Session::inspect_availability(&self, path: &Path) -> Result<(), Unavailable>`이다. 이름과 최종 타입은 접점 담당의 설계 사항이다. 이는 hilbench wire 계약 추가 요청이 아니라 기존 Studio 클라이언트 판정의 공개 요청이다.

## 지시서와 다른 점, 남은 것

T099 구현 전체가 남아 있다. 위 접점이 병합된 기준 커밋과 재개 지시, 또는 해당 접점 변경을 포함하는 명시적 범위 확대 지시가 필요하다. 대기·재전송·실제 hilbench 탐색/실행은 하지 않았다. 제품 파일 변경 없이 중단 상태를 남기는 빈 중간 커밋을 사용한다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

변경 없음. 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

새 가정 없음. 기존 HC-086·087·166·168·207~211·236·237을 확인했다. 실제 hilbench와 연결하거나 기능을 검증하지 않았다.

## 매니저에게 요청

접점 7의 송신 없는 검사 사전 판정을 선행 작업으로 지정하고, 병합 후 기준 커밋을 갱신해 T099를 다시 전달해 주기 바란다. T099 안에서 처리하려면 `crates/hbs_hilbench/**`와 해당 접점 문서·시험 변경의 허용 범위를 명시한 지시가 필요하다. 현재 수정 가능 경로만으로 클라이언트 판정을 공개할 수는 없다.

## 사용자 지시

> [dev-a] T099 r1: D:\hbstudio-wt\coord\tasks\T099-inspect-service\brief.md를 읽고 수행
