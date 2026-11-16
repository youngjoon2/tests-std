# T013 실행 모델 1차: 실행 순서, 공유 관측 창, Wait (`hbs_plan`, 접점 6의 첫 제안)
- task: T013-plan-core | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T013-plan-core | base: main@2a7e42c5a4977a646cf7961da1831f6adde9664d | Instruction-Rev: 7

이 작업은 코어·연동 트랙의 모듈(`hbs_plan`)이지만 dev-b가 맡는다. 매니저 결정이다: UI 제품 모듈이 결정 대기에 막혀 있는 동안의 배치이고, 이 작업 동안 `hbs_plan`과 접점 6의 담당은 dev-b 하나다.

## 문제

슬롯 카드와 다이어그램은 슬롯마다 대표 시간, 적용된 규칙, 그 값을 정한 행을 보여야 한다. 대상은 다음과 같다.
- SLOT-4: "슬롯 머리에 대표 시간, 적용된 규칙, 그 값을 정한 행이 보인다. 문서 03 §1의 예(Action 100/300 + Expect 1000)가 300ms로 보이고 합산값으로 보이지 않는다"(`requirements.md` 82행)
- DIAG-1, DIAG-2, `ux.md` 5·6절

명령의 분류나 시간 의미를 모르면 대표 시간은 "미확정"이다. 명령 이름으로 추론한 값이 나오면 안 된다(`requirements.md` 84행, I4). 로드맵 M2의 "실행 모델 1차(공유 관측 창, Wait)"가 이 작업이다(`docs\roadmap.md`). 실행 계획 접점(접점 6, `hbs_plan`)은 아직 제안되지 않았다(`interfaces.md` 3장).

문서가 정한 것:
- **실행 순서.**
  - "TC# 오름차순 → 내부 Sequence 오름차순으로 실행한다."(문서 03 §1 L8, HC-040)
  - "같은 TC#/Sequence가 한 슬롯이며 Action은 파일 순서다."(L9, HC-041)
  - "각 행 WindowTime을 더해 행 사이 대기로 쓰지 않는다."(L10, HC-042)
- **공유 관측 창**(문서 03 §1 L12~L20, HC-043~HC-047):

  | 구성 | 계획 관측 구간 |
  |---|---|
  | Action 있음 | 유효 Action 시간의 최댓값 |
  | Expect-only | 가장 긴 Expect WindowTime |
  | Action+Expect, cycle 0 | 최소 5ms |
  | Action-only, cycle 0 | 추가 공유 대기 없음, inline 동작은 수행 |

  "Action이 있으면 Expect WindowTime은 구간을 늘리지 않는다. 예: Action 100/300 + Expect 1000 → 공유 300ms, 합산 아님."
- **Wait**(문서 03 §3 L42~L48, HC-051~HC-056):
  - "현재 Wait/WaitTime은 해당 행에서 직접 기다린 뒤 다음 Action을 실행한다."
  - "waitTime Params가 있으면 직접 대기값, 없으면 CSV WindowTime을 사용한다."
  - "CSV WindowTime은 직접 대기값과 별도로 공유 cycle을 정한다."
  - 예: "waitTime=50, WindowTime=100 → 50ms 직접 대기 후 남은 창까지 진행", "waitTime=100, WindowTime=0도 실제로 100ms 직접 대기"
  - "0ms cycle을 실제 0ms 소요로 표시하지 않는다."
  - "명시한 waitTime이 빈 값/비수치/0 이하면 build 오류다."
  - "모든 Wait*가 같은 규칙이라고 이름만으로 추론하지 않는다."(L51, HC-059)
- **빈 WindowTime은 0이다**(문서 02 §1 L20, HC-020). 이 해석은 실행 모델에서만 한다(`interfaces.md` 4.6).

문서가 정하지 않아 가정으로 둔 것(연동 미검증):
- "유효 Action 시간"의 정의(HC-151)
- "cycle 0"의 조건(HC-152)
- Wait 행이 슬롯의 Action 순서와 공유 cycle에 어떻게 드는지(HC-153)
- 명령의 Action / Expect / Wait 구분을 어디서 읽는지(HC-154. 명령 지식 접점은 그 통로만 준다)

명령의 분류는 명령 지식(접점 5, `hbs_catalog`, T008 확정)에서 온다. 그 접점은 분류를 `Action / Expect / Wait / Other`로, 각 값을 "알려짐 / 제공 안 됨 / 미검증"으로 준다. "제공 안 됨"은 실행 계획에서 미확정으로 표시해야 한다(`hbs_catalog.md` 2절).

## 목표

1. `interfaces.md` 4.6의 보장 가운데 다음을 구현하고 테스트로 보인다. 편집 영향과 start/stop 후보는 다음 작업이다.
   - 실패하지 않고 결정적인 계산
   - 파생 사실마다 규칙과 근거 행
   - 모든 분류의 "미확정(이유)"
   - 계획값만 담는 시간
   - 빈 WindowTime 해석의 위치
   - 대상 범위: 실행 순서, 행 분류, 공유 관측 창, Wait의 직접 대기
2. 실행 계획 접점의 설명 문서와 공개 표면을 처음으로 제안한다. 다른 트랙(슬롯·다이어그램 뷰, 디버그)이 쓸 fixture도 낸다.
3. 문서 03의 예시를 기준 테스트로 옮긴다(TS-4).

## 필독

- `AGENTS.md` (Instruction-Rev 7. 5절의 메모리 주의 포함)
- `docs\03_슬롯_시간_증거_표시.md` 전부
- `docs\02_CSV_Params_Batch_핵심.md` §1(L9~L30), §3(L48~L60)
- `docs\architecture\interfaces.md` 1·2장, 4.5, 4.6
- `docs\interfaces\hbs_doc.md`(행, 셀, `Reading`, Params 조회, 슬롯 색인), `docs\interfaces\hbs_catalog.md`(분류, `Knowledge`, 조회 결과, HC-188)
- `docs\architecture\overview.md` 6장 I4·I5, 7장 5·9번
- `docs\architecture\quality-rules.md` 1장(PF), 3장(FB), 5장(TS-1, TS-4, TS-5와 TS-4 최소 기준 사례 표)
- `docs\contracts\assumed-contract.md` 4·5절(HC-040~HC-059), HC-020, HC-024, HC-147~HC-149, HC-151~HC-154, HC-187
- `docs\contracts\questions-for-hilbench.md` Q-03, Q-23~Q-26
- `docs\spec\requirements.md` SLOT-1, SLOT-4, DIAG-1, DIAG-2와 그 수용 기준(78~84행)

## 제약

### 수정 가능 경로
- crates/hbs_plan/**
- docs/interfaces/hbs_plan.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_plan.md (새 접점 설명 문서)

### 접점
- 쓰는 접점: 문서(접점 1, 확정), 명령 지식(접점 5, 확정) | 제안할 접점: 실행 계획(접점 6)의 첫 부분

### 승인된 의존성 변경
- 없음. `hbs_plan`은 이미 `hbs_doc`과 `hbs_catalog`에 의존한다. `Cargo.toml`과 `Cargo.lock`은 바뀌지 않는다. dev 의존 proptest는 쓸 수 있다(`dependencies.md`).

### 범위 밖
- 증거 종류와 판정 시점(문서 03 §4), 지속 자원과 start/stop 후보(§5), context 흐름, 편집 영향(§6), Studio 검사(waitTime build 오류 같은 검사 결과의 표시. HC-056).
- 조건 대기와 `WaitForCanSleep`의 시간 규칙(문서 03 §3 L49~L50). 이번에는 해당 행을 미확정으로 둔다(Q-26).
- 실측 시간, overrun, 실행 결과(문서 03 §5 L70~L73).
- 디버그 세션과 계획 재생(`hbs_debug`), 화면.
- hilbench 응답의 해석(`hbs_hilbench`). 명령 지식은 이미 만들어진 스냅샷으로 받는다.
- `hbs_doc`, `hbs_catalog`의 수정. 바꿀 것이 있으면 보고서에 요청한다.

### 그 밖의 제약
- 순수 계층이다. 외부 의존 0개, 파일·프로세스·네트워크 없음(R1).
- **이름으로 추론하지 않는다**(I4, 문서 03 §3 L51). 명령 이름, 접두사, alias, lifecycle role, KB 본문에서 분류를 끌어내지 않는다(`hbs_catalog.md` 2절). 문서가 이름을 적은 명령(`Wait`, `WaitTime`)도 예외가 아니다(아래 "매니저 결정" 1번).
- **미확정은 값이다.**
  - 분류, 시간, 순서를 정할 수 없으면 "미확정"과 이유를 결과에 담는다. 0이나 기본 분류로 채우지 않는다(FB 규칙).
  - 미확정 행이 영향을 주는 슬롯 사실은 미확정이 된다(`interfaces.md` 4.6).
  - "명령 지식이 아직 없음"과 "이 스냅샷에 그 명령이 없음"은 다른 이유다(`hbs_catalog.md` 3절의 `Missing` 설명, `overview.md` 7장 9번).
- **가정은 드러낸다.** HC-151·HC-152·HC-153을 쓰는 계산 결과는 어느 가정에 기댔는지 알 수 있어야 한다. 명령 지식의 "미검증" 근거도 결과까지 이어져야 한다. 미검증 분류로 계산한 결과를 "알려짐"처럼 보이지 않는다.
- **시간은 계획값이다.** 결과의 시간은 "계획(Studio 계산)"이다. 실측처럼 보이는 표현이나 실행 전체 시간의 합계를 내지 않는다(문서 03 §5 L73, I5).
- 문서의 원래 입력 상태(빈 셀, `-`, 미확정)는 결과에서도 구분된다. 해석(빈 WindowTime = 0)을 했다면 해석했다는 사실과 근거(HC-020, `-`는 HC-148)가 남는다.
- 같은 슬롯의 행이 떨어져 있어도 한 슬롯이다(HC-149). 파일 순서를 실행 순서로 가정하지 않는다(`interfaces.md` 4.1).
- 외부 입력(어떤 문서, 어떤 명령 지식)으로 panic하지 않는다(ER-5). 계산은 실패하지 않는다(`interfaces.md` 4.6).
- 메모리(`AGENTS.md` 5절): 속성 테스트의 입력은 작게 두고 사례 사이에 상태를 쌓지 않는다.
- 접점의 모양(타입, 함수, 결과의 표현)은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

### 매니저 결정
1. **분류는 전부 명령 지식(접점 5)에서만 받는다.** `Wait`와 `WaitTime`도 명령 지식이 Wait로 분류해야 Wait다. 명령 지식이 없거나 그 분류를 주지 않으면 그 행은 미확정이고, 그 행이 든 슬롯의 사실도 미확정이다. 이 모듈의 제품 코드에는 명령 이름이 하나도 들어가지 않는다(시험과 fixture는 예외). 문서가 이름으로 정한 사실(문서 02 §1 L29, 문서 03 §3 L42)을 근거와 함께 명령 지식에 싣는 일은 공급자 쪽(`hbs_hilbench`, M4)에서 따로 정한다. 이 작업에서 하지 않는다.
2. **waitTime 값의 숫자 표기는 HC-189를 따른다.** ASCII 숫자(0~9)만으로 된 값을 10진 정수 ms로 읽는다(WindowTime의 HC-187과 같은 규칙). 그 밖의 표기는 미확정이다. 0은 문서 03 §3 L48의 "0 이하"에 해당하므로 직접 대기는 미확정이다. HC-189에 기댄 결과에는 그 근거가 남는다.
3. **HC-151, HC-152, HC-153에 기대는 값은 계산해서 내고 그 가정을 결과에 단다.** 미확정으로 숨기지 않는다. 가정으로도 정해지지 않는 조합은 미확정이다.
4. legacy `Timeout` 헤더의 문서는 모든 슬롯의 관측 구간이 미확정이다(HC-147).
5. "명령 지식이 아직 없음"을 이 모듈이 어떤 모양으로 받는지는 네가 정한다.

## 수용 기준

gate가 도는 테스트와 보고서로 확인할 수 있어야 한다. 기대값 옆에 근거(문서 절과 줄, HC ID, `interfaces.md` 4.6의 항목)를 적는다.

실행 순서

1. 한 문서와 명령 지식으로부터 슬롯의 실행 순서를 얻는다.
   - 순서: TC# 오름차순, 그 안에서 Sequence 오름차순(문서 03 §1 L8).
   - 슬롯 안의 행은 파일 순서다(L9).
   - 같은 슬롯의 행이 파일에서 떨어져 있어도 한 슬롯이다(HC-149).
   - 파일에서 순서가 뒤섞인 TC#·Sequence로 시험한다.
2. TC#나 Sequence를 읽을 수 없는 행은 순서에서 조용히 빠지지 않는다. 대상은 빈 셀, `-`, 미확정 값, 미확정 구역의 행이다. 그런 행이 있을 때 순서의 어느 부분이 미확정인지 결과가 보인다. 규칙을 정해 설명 문서에 적는다.

행 분류

3. 행마다 분류가 Action / Expect / Wait / 미확정(이유) 중 하나다. 분류는 명령 지식에서 받는다. 미확정의 이유는 적어도 다음을 구분한다.
   - 명령 지식이 아직 없음
   - 그 이름이 명령 지식에 없음
   - 여러 명령에 일치함
   - 분류가 제공되지 않음
   - 모르는 분류(`Other`)
   - 명령 셀을 읽을 수 없음
4. 명령 지식이 "미검증"으로 준 분류로 계산하면 결과에 그 사실과 근거(HC ID)가 남는다.
5. 명령 이름 비교는 명령 지식 접점의 조회 규칙(HC-188)을 따른다. 이 모듈이 따로 대소문자나 alias를 견주지 않는다.

공유 관측 창

6. 슬롯마다 계획 관측 구간이 다음 중 하나로 나온다.
   - 값과 적용한 규칙(문서 03 §1의 네 행 가운데 무엇인지), 그 값을 정한 행들
   - 미확정(이유)
7. 기준 테스트(TS-4). 기대값은 문서에서 계산하고, 옆에 문서의 절과 줄을 적는다.
   - 문서 03 §1 L14~L17의 네 규칙을 각각 따로
   - L19~L20: Action 100/300 + Expect 1000 → 300ms. 결정 행은 300인 Action 행이다. 합산이 아니다
   - 문서 02 §3 L52~L54·L57: 첫 슬롯(SetContextValue, ExpectContextValue, WindowTime 0)은 최소 5ms 규칙. 이 기대값은 두 명령의 분류(Action, Expect)를 명령 지식으로 준 경우다
8. HC-151(유효 Action 시간 = Action 행의 WindowTime)과 HC-152(cycle 0의 조건)에 기대는 결과는 그 가정을 결과에 단다. 가정 밖의 경우는 미확정이다. 예: "최소 5ms"가 5ms보다 길어지는 경우(HC-152의 미정).
9. 행 하나라도 미확정이 슬롯 사실에 영향을 주면 그 슬롯의 관측 구간은 미확정이고, 이유와 그 행이 보인다. 대상은 분류 미확정, WindowTime 미확정, legacy `Timeout` 헤더의 시간 의미(HC-147)다. 미확정 행을 빼고 나머지로 계산한 값을 내지 않는다.
10. WindowTime의 입력 상태별 결과가 구분된다.
    - 빈 셀은 0으로 해석했다는 사실과 HC-020이 남는다.
    - `-`는 HC-148과 HC-020 둘 다가 근거로 남는다.
    - 숫자는 HC-187을 따른다.
    - 그 밖의 표기는 미확정이다.

Wait

11. Wait로 분류된 행마다 계획 직접 대기가 나온다.
    - waitTime Params가 있으면 그 값, 없으면 그 행의 CSV WindowTime이다(문서 03 §3 L43).
    - 기준 테스트:
      - `waitTime=50, WindowTime=100` → 직접 대기 50ms(L45)
      - `waitTime=100, WindowTime=0` → 직접 대기 100ms. 0ms 소요로 나오지 않는다(L46~L47)
      - 문서 02 §3 L54의 `1,2,Wait,waitTime=100,0,…` → 직접 대기 100ms
12. waitTime이 빈 값, 숫자가 아닌 값, 0 이하이면 직접 대기는 미확정이고 이유가 남는다(문서 03 §3 L48은 이것을 build 오류라고 한다. 검사 결과로 보이는 것은 다음 작업이다).
    - waitTime 키의 대소문자 후보가 있어 조회가 미확정이면 그것도 미확정이다(`hbs_doc.md` 2절의 `WaitTime=100` 예).
    - waitTime 값의 숫자 표기는 매니저 결정 2번(HC-189)을 따른다.
13. Wait가 있는 슬롯의 공유 cycle 합성(L44, L45의 "남은 창까지 진행", HC-053·HC-153)은 다음과 같이 나눈다.
    - 문서 예시로 정해지는 경우만 값을 낸다.
    - 그 밖의 조합(예: 같은 슬롯에 다른 Action이 함께 있음, waitTime 없이 WindowTime이 직접 대기와 cycle에 모두 쓰이는지)은 미확정이다(Q-25의 처리).
    - 어느 쪽인지 시험으로 고정한다.
14. 이름이 Wait로 시작하는 다른 명령에 Wait 규칙을 적용하지 않는다(L51). 시험에 이름이 `Wait`로 시작하지만 명령 지식이 Wait로 분류하지 않은 명령을 넣는다.

결과의 성질

15. 계산은 실패하지 않고 결정적이다(`interfaces.md` 4.6).
    - 대상 입력: 빈 문서, 헤더 없는 문서, 깨진 행, 미확정 구역, 모르는 명령, 비어 있는 명령 지식.
    - 같은 입력이면 같은 결과다.
    - 속성 테스트가 임의의 작은 문서와 명령 지식으로 확인한다.
16. 결과마다 어느 문서 revision 또는 내용과 어느 명령 지식 스냅샷(버전 식별자)으로 계산했는지 알 수 있다(`overview.md` 7장 5번, HC-049).
17. 결과의 시간이 "계획(Studio 계산)"임이 결과의 표현에서 구분된다. 실측 자리가 없거나, 있어도 비어 있다고 명시된다(I5, 문서 03 L3).

접점과 측정

18. `docs\interfaces\hbs_plan.md`가 있다. 다음이 들어간다.
    - 범위와 아직 아닌 것(`interfaces.md` 4.6의 각 줄과 대조)
    - 공개 표면과 쓰는 법
    - 미확정 이유의 목록
    - 2·9·13번에서 정한 규칙
    - 기대는 가정(HC ID)
    - 호출자가 가정하면 안 되는 것
    - 다른 트랙이 쓸 fixture(문서와 가짜 명령 지식. 가짜임을 밝힌다)
19. `hbs_plan`의 일반 의존은 `hbs_doc`, `hbs_catalog`뿐이다. gate가 통과한다.
20. 보고서에 1만 행 문서의 계획 계산 시간을 적는다. 통과 기준은 아니다.
    - 조건: release, 가짜 데이터, 측정 방법 포함.
    - 편집 한 번 뒤 다시 계산하는 비용도 함께 적는다. 모델 계층이 백그라운드로 보낼지 정할 재료다(PF-3).

## 추측 금지

- 실행 의미는 문서 01~05와 가정 목록에 있는 것만 쓴다. 문서에 없는데 필요한 것(예: Wait와 다른 Action의 합성)은 조용히 구현에 넣지 않는다. 미확정으로 두거나, 보고서의 "'연동 미검증'으로 둔 가정"에 HC 후보로 제안한다.
- "유효 Action 시간"의 "유효"가 빼거나 바꾸는 경우를 지어내지 않는다(HC-151의 미정).
- 명령 지식이 주지 않은 분류를 다른 정보(lifecycle role, effect, KB 본문, 이름)로 메우지 않는다.
- 예시의 명령 이름(SendCanMsgOnce, ExpectCanRx, SetContextValue 등)은 형태를 보이려는 것이다(`assumed-contract.md` 22행). 시험에서 그 분류는 명령 지식 fixture로 준다.
- hilbench 버전이 바뀌면 규칙이 달라질 수 있다(HC-049). 규칙을 버전과 무관한 사실로 쓰지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T013-plan-core\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T013-plan-core\brief.md`
- 보고서의 "접점" 절에 제안한 표면과 fixture의 위치를 적는다. `hbs_doc`·`hbs_catalog`에 바라는 변경이 있으면 "매니저에게 요청"에 적는다.
- 창의 마지막 줄: `REPORT T013 r1 <커밋> gate=PASS|FAIL`
