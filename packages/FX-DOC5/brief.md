# FX-DOC5 마지막 문서 맞춤 (FX-ASK3 뒤)

## 문제

FX-DOC4가 남겼다(`packages/FX-DOC4/report.md`의 「계약과 다른 점」 1~4·6, 판정 「FX-DOC4」).

1. 설계 7장 95·98행이 FX-ASK2 앞의 판이다.
   - 95행: 통로가 없는 실행에 「앱이 통로를 열기 전의 엔진」이 들어 있다.
   - 98행: 「앱에서 사람이 답하는 통로(제어 통로와 화면)는 꾸러미 FX-ASK2가 연다」
2. ADR 0043이 `docs/adr/README.md`와 설계 README의 결정 목록에 없다.
3. FX-ASK3이 병합되면 설명서와 ux가 그 동작과 맞아야 한다. 맞출 곳은 아래다.
   - ux 3절 「라벨의 아이콘」에 실행 패널 물음의 머리 행
   - 설명서의 시계 이름 자리 표시 「남은 시간 약 {n}초 · {시계}」(대조표 두 곳과 아이콘 표)
   - 「앱에서 답하기」의 「답하지 않으면」과 「정지와 일시 정지」: 벤치의 늦은 답, 시뮬레이션 재개 뒤의 한계, 엔진이 이미 끝낸 물음
   - FX-ASK3 보고의 문서 요청
   - ux 3절의 시계 이름 문장(494행 근처)에 한 문장을 더한다(판정 「FX-ASK3」 요청 1).
     - 사람의 줄의 남은 시간은 이 PC의 단조 카운터(`엔진` 시계)로 잰다. 시뮬레이션 실행에서도 그렇다.
     - 그것은 벤치·연습의 엔진 시계와 같은 카운터다.
     - 시뮬레이션의 가상 시계는 묻는 동안 선다.
   - `fixtures/README.md`의 `s9/operator`에 FX-ASK3의 `bench-person.transcript`
4. 요구 문서(`docs/spec/requirements.md`)에 사람의 줄(GEN-R-21)의 요구 행이 없다.
5. 설명서의 판 줄은 병합된 main이어야 한다.

## 목표

위 1~5를 고친다. FX-ASK3의 새 fixture가 있으면 `fixtures/README.md`에 넣는다.

## 판단 (주도 세션)

- 글만 고친다. 동작, 계약의 뜻, 기준 바이트를 바꾸지 않는다.
- 설명서의 화면 글은 코드의 글과 같아야 한다. 코드를 읽어 맞춘다.
- 요구 행은 다음을 따른다.
  - 이 문서의 다른 행과 같은 꼴로 쓴다.
  - 근거는 소유자 답 2026-11-26, GEN-R-21, ADR 0043이다.
  - 단계 칸은 FX-ASK1·FX-ASK2·FX-ASK3이다.
- private 값을 쓰지 않는다.

## 필독

- `AGENTS.md`(경로는 절대 경로만. 파일은 편집 도구로만 고친다. 범위 밖 파일은 잠시라도 고치지 않는다. 하위 에이전트를 띄우지 않는다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`
- `packages/FX-DOC4/report.md`
- `packages/FX-ASK3/`의 지시와 보고
- `packages/FR/judgment.md`의 「FX-ASK2」, 「FX-ASK3」, 「FX-DOC4」 절

## 범위

범위 파일의 경로다.

## 수용 기준

1. 위 1~5마다 고친 자리가 보고의 대조표에 있다.
2. 설명서의 화면 글이 코드의 글과 같다. 대조한 표본을 보고에 적는다.
3. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FX-DOC5\report.md`
