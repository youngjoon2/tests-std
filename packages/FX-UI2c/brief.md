# FX-UI2c 실행 쪽 화면의 마무리

## 문제

물결 2의 앞 꾸러미들이 화면 몫을 남겼다(`packages/FR/judgment.md` 9절의 FX-UI2c 행들).

1. **새 기록 읽기 적용(D-11, D-12).** FX-CLI가 `hbs_run_store`에 `list_run_folders`(이름 꼴이 틀린 폴더는 그 항목 하나의 읽지 못함)와 `fold_run_to_torn`(찢긴 마지막 줄까지의 미완 투영)을 더했다. 그런데 결과 이력과 기록 열기(`hbs_runs`)는 아직 옛 엄격한 읽기를 쓴다. 그래서 화면에서는 이력 전체가 「쓸 수 없음」이 되고, 찢긴 기록은 열리지 않는다. 옮긴 뒤 쓰이지 않게 된 엄격한 읽기(`list_runs`, `fold_run_with`)는 `hbs_run_store`가 같은 때 FX-STOP의 범위라 지우지 않고, 쓰는 곳이 남았는지 보고에 적는다(`packages/FX-CLI/report.md` 요청 1).
2. **팩 작업 거부 이유(FR-FNB-3의 화면 몫).** FX-CLI가 제어 오류 답에 `data.reason {en, ko}`를 싣는다. 팩 관리자의 「팩 작업 실패 · {상세}」와 벤치 쪽 거부 알림이 그 이유를 화면 언어로 보이는지 확인한다. 보이지 않으면 고친다.
3. **위치 없는 AI 편집 권한(FR-FNB-29).** `packages/FX-UI2b/report.md`의 요청 1대로 한다.
   - 재생 상대(`hbs_testkit`)에 응답 줄의 자리 표시를 `session/new`의 `cwd`로 바꿔 넣는 길을 둔다.
   - `hbs_agent`의 정책이 사본 안임을 보일 수 없는 편집·삭제·이동 권한을 거절한다.
   - `fixtures/s6/acp/`와 `fixtures/s6/scenario/review.script`의 편집 권한 요청에 사본 안 `locations`를 넣는다.
   - 그 각본을 쓰는 시험(`crates/hbstudio/tests/fx_ui2/profile_review.rs`, `stage6`)도 함께 바꾼다.
4. **권한 카드의 자리(FR-UXB-16의 둘째 몫).** 카드가 대화 기록 안에서 그 도구 카드 자리에 뜬다(ux 8.1절).
5. **변경 요약 막대(FR-UXB-17의 셋째 몫).** 입력란 위에 바뀐 파일과 줄 수가 보인다(ux 8.1절 [출발점]).

## 목표

위 다섯의 실패 방식이 더는 나오지 않는다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 이 꾸러미의 `hbstudio` 시험 모듈은 `fx_ui2c`이고, `mod fx_ui2c;` 줄은 `mod fx_ui2b;` 줄 바로 뒤에 둔다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 4절 D-11·D-12와 9절
- `D:\hbstudio-wt\coord\packages\FX-CLI\report.md`, `FX-UI2\report.md`, `FX-UI2b\report.md`
- 지적 원문: `FR-C\review-FNB.md`(FR-FNB-3, 7, 25, 29), `FR-C\review-VER.md`(FR-VER-1, 12), `FR-C\review-UXB.md`(FR-UXB-16, 17)
- `docs/spec/ux.md` 8절, `docs/spec/zed-reference.md` §4

## 범위 밖

- 정지한 실행의 결과 표시(판단 D-1). 기록 형식은 지금 FX-STOP이 바꾸는 중이다. 그 뒤에 따로 한다.
- 벤치 행의 값 나이, 팩의 프로젝트 고정, 템플릿, 팩 적합성 시험 단추(물결 3).
- `hbs_ui`, `hbs_shell`, 작성 쪽 뷰, `hbs_workspace`, `hbstudio`의 작성 쪽 파일은 같은 때 FX-UI1b가 고친다.
- `hbs_cli`, `hbs_wire`, `hbs_record`, `hbs_engine`, `hbs_run_store`, `hbs_machine_store`는 같은 때 FX-STOP과 FX-CLI2가 고친다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 이름 꼴이 틀린 폴더가 든 기록 폴더의 이력이 나머지 실행을 보이고, 그 폴더는 이유와 함께 읽지 못함 한 행이다.
2. 마지막 줄이 찢긴 기록을 열면 `기록 미완`이고, 온전한 줄까지의 결과와 찢긴 줄의 번호가 보인다.

모두 창 없는 시험으로 확인한다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-UI2c\report.md`
