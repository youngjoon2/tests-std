# DOC-TIDY 낡은 상태 문장 정리 (소유자 요청 "문서 정리"의 나머지, 글만, N)

## 문제

소유자 요청(2026-11-28, 말 그대로): "추가적으로 문서 정리해주고 메인 화면에 슬 readme.md 작성해줘. …" 꾸러미 DOC-HOME이 첫 화면과 문서 목차를 썼고, 그 보고(`D:\hbstudio-wt\coord\packages\DOC-HOME\report.md`의 「범위 밖에서 찾은 낡은 문장」)가 지금 사실과 맞지 않는 문장을 찾았다. 이 꾸러미는 그 가운데 아래 파일에 든 것을 고친다(나머지는 다른 꾸러미나 주도 세션이 한다).

## 목표

1. `docs/spec/requirements.md` 3장 표: "그 밖" 행이 CSV 가져오기를 뺀 것으로 적는다. 설계 13장과 ADR 0038은 옛 CSV 형식을 보기·변환·가져오기·내보내기의 형식으로 들였다. "실행" 행에는 ADR 0045(AI가 시작하는 실행, 13장의 그 제외를 지움)가 없다. 두 행을 결정 기록대로 고친다.
2. `docs/architecture/quality-rules.md` 머리가 의존 규칙을 "DR-1~DR-7"이라고 적는다. `overview.md`는 DR-1~DR-8이다. 실제 표를 세어 맞는 쪽으로 고친다.
3. 기한이 지난 소유자 결정 O1의 문장: "소유자의 장비 목록은 4단계의 꾸러미를 자르기 전까지 받는다"(설계 목차 `docs/design/README.md` 46행, 설계 0장 7행 둘레, `requirements.md` 0장, `docs/process/setup.md` 9절, 그 밖에 이 범위에서 찾은 같은 문장). 사실은 이렇다(주도 세션의 판단): 4~7단계는 장비 없이 끝났다. 장비 목록은 아직 받지 않았다. 실장비 확인(`packages/FR/owner-checks.md` 2절, 수용 항목 ACC-4.3·4.4·5.2·7.3)은 그 목록과 장비가 생긴 뒤의 소유자 몫이다. 결정의 뜻(타입 집합은 기본 다섯)은 바꾸지 않는다.
4. `docs/design/README.md` 27행 16장의 설명 "4~7단계는 잠정이다": 4~7단계는 끝났다. 그 계획이 잠정이었다는 사실과 지금 끝났다는 사실을 함께 적는다(근거는 `requirements.md` 4장).
5. 위 파일들에서 같은 꼴로 낡은 다른 상태 문장을 찾으면 고치고 보고에 적는다. 설계의 뜻, 결정, 계약을 바꾸지 않는다. 상태와 기한의 사실만 고친다.

## 판단 (주도 세션)

1. 글만 고친다. 결정 기록(`docs/adr/`)은 고치지 않는다.
2. 고친 문장마다 근거(ADR, 수용 항목, 커밋)를 보고의 표에 적는다.
3. 범위 밖에서 찾은 것은 고치지 않고 보고에 적는다.

## 필독

- `AGENTS.md`(Rev 18)
- `D:\hbstudio-wt\coord\packages\DOC-HOME\report.md`
- `docs/adr/0030-stage-3-without-devices.md`, `0038-csv-format-view-convert-import-export.md`, `0045-ai-agent-operates-the-app.md`
- `docs/spec/requirements.md` 0·3·4장, `docs/design/13-risks-and-exclusions.md`

## 범위

`scope.txt`의 경로다. 설계 목차, 설계 0장, `setup.md`는 `protected` 줄로 이 꾸러미에 허락한다.

## 수용 기준

1. 목표 1~4의 문장이 고쳐졌고, 고친 자리와 근거가 보고의 표에 있다.
2. 목표 5로 고친 것과 범위 밖에서 찾은 것이 보고에 있다.
3. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\DOC-TIDY\report.md`
