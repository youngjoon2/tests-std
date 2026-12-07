# UXR-W3L 물결 3 구현: 콘솔 보관과 수동 결과 (Opus, G 차선)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\UXR-W\common.md`와 `D:\hbstudio-wt\coord\packages\UXR-W\judgment.md`(UXR-C4 판정, 「절차 바꿈」)를 끝까지 읽는다. 이 꾸러미는 `common.md`의 「GUI 실물 확인」을 허락받았다(장면 도구로 찍을 수 있으면 찍는다).
- **worktree와 base.** 띄우는 글과 범위 파일에 있다.
- **계약.** main의 ADR 0072 결정 2 가운데 콘솔과 수동 결과, `ux.md` 7.2절, `hbs_station.md`·`hbs_wire.md`·`hbs_record.md`의 「UXR-C4」(수동 답의 `readings`), 요구 문서 EXE-12·ACC-7.46. ADR 0072 「결과」 표의 묶음 **L**이다.

## 목표

1. 실행·디버그 패널의 출력 탭이 보관한 콘솔 줄 전부를 보이고(가상 목록), 보관 한도에서 밀려난 줄의 수를 말한다(지금은 8줄).
2. 수동 결과의 목록(계약의 개수, 넘친 수)과 읽기의 값: 엔진의 수동 답에 실린 `readings`. 값에는 출처와 원천이 붙는다. 기록의 `read` 사건(`cause=manual`)과 어긋나지 않는다.
3. 전송 계약대로, 손 기준은 `fixtures/s16/`에 계약 글대로 손으로 쓴다. 새 전송 이름이 필요하면 `tools/policy/wire-fields.txt`·`wire-keys.txt`(범위의 보호 경로).
4. 바뀐 크레이트 계약 문서를 코드에 맞춘다.

## 수용 기준

1. ACC-7.46의 문장마다 그것을 닫는 시험이 있다(보고에 항목별로). 실제 엔진은 시뮬레이션만.
2. 정직성: 밀려난 줄을 숨기지 않고 수로 말함, 읽지 못한 값을 0이나 빈 글로 보이지 않음, 값마다 출처.
3. 전송: 손 기준 대화록 왕복, `readings`를 싣지 않은 답의 바이트가 앞과 같음.
4. 새 글은 ADR 0070 규칙을 따르고 언어 원본·전수 시험이 통과한다. 새 시험마다 잡을 변이 하나를 보고에 이름 붙인다.
5. 핵심 gate PASS.

## 범위 밖

- 다른 묶음. 설명서, 기능 사양서, 코드 지도: 「문서에 고칠 것」.

## 보고

`common.md`의 「보고」대로다(worktree의 `target\uxr\report.md`, 쓰지 못하면 마지막 메시지). 마지막 줄 `REPORT UXR-W3L <커밋> gate=PASS|FAIL`.
