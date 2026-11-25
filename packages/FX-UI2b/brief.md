# FX-UI2b 실행 쪽 화면의 나머지

## 문제

전체 검토 FR(판정 95, 96)에서 실행·결과·벤치·모니터·팩·AI 화면(흐름 4~7)의 경미한 결함과 작은 부족이 나왔다. 물결 1(FX-UI2, main `a124294`)이 차단 결함과 주요 결함을 고쳤다. 이 꾸러미가 나머지를 고친다.

## 목표

아래 지적의 실패 방식이 더는 나오지 않는다.

## 필독

- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙, 꼭 먼저). 이번 물결에서 `hbstudio` 시험 묶음의 새 모듈 이름은 `fx_ui2b`다. `mod fx_ui2b;` 줄은 `mod fx_ui2;` 줄 바로 뒤에 둔다. 공용 도우미 `tests/support/`는 고치지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 1·2·4·9절
- `D:\hbstudio-wt\coord\packages\FX-UI2\report.md`(앞 물결이 바꾼 것)
- 아래 지적 전체:
  - `FR-C\review-UXB.md`, `FR-X\review.md`(FR-ALL-21, 24)
  - `FR-C\review-GAP.md`(FR-GAP-7, 20), `FR-C\review-FNB.md`(FR-FNB-29)
- 설계 7~10장, `docs/spec/ux.md`(3, 7, 8절), `docs/spec/zed-reference.md`의 §4, §20
- 계약 `docs/interfaces/`의 범위 안 문서들

## 지적

| 지적 | 한 줄 |
|---|---|
| FR-UXB-10의 뷰 몫 | 상태 낱말이 아이콘 없이 글만 그려진다. 대상은 벤치 패널의 상태 줄·카운트다운·상세·통전 기록부, 채널 행의 끝 상태, 모니터 폼의 벤치 상태, 디버그 툴바의 경고, 팩 목록·상세, 대화 패널. 상태 표시줄은 FX-UI1b가 한다 |
| FR-UXB-11 | 결과의 판정 이유가 기록 철자로 보이고 영어 꼴의 빈칸이 빠졌다 |
| FR-UXB-16 | 권한 카드가 도구 호출 id만 보인다. 도구의 제목·종류·대상 경로를 보인다 |
| FR-UXB-17, FR-ALL-24 | 검토 화면이 줄 단위 차이를 보이지 않고, 목록으로 같은 파일의 조각을 가를 수 없다 |
| FR-UXB-22 | 벤치 설정 마법사의 탐색 단서가 모르는 값을 「없음」으로 보인다 |
| FR-UXB-23, FR-ALL-21 | 팩 관리자의 단추마다의 꺼진 이유, 목록에서 고른 팩의 상세, 확인 창 글의 높이 한도 |
| FR-UXB-26 | 실행 위치와 결과 행에 파일이 없고, 시각이 ns 정수이며, 영어 반복 회차 표기가 틀렸다 |
| FR-UXB-27 | [저장하고 실행]이 저장할 문서를 밝히지 않는다 |
| FR-UXB-28 | [마지막 실행 다시]가 DUT와 대상을 알림 없이 바꾼다 |
| FR-UXB-32 | 첨부 칩이 가린 필드를 나열하지 않고, 같은 뜻에 두 낱말을 쓴다 |
| FR-GAP-20의 (3) | 실행 중 반복 프레임에 전체 회차가 없다(`37/1000`) |
| FR-GAP-7의 남은 몫 | 결과의 원인 행(노드 오류, 가드 거부)에서 원문 줄로 가는 길 |
| FR-FNB-29 | 위치가 없는 ACP 권한 요청은 편집·삭제·이동을 거절한다. 같은 꾸러미에서 루트 `fixtures/s6/acp/`의 `supervised-turn.script`, `permission-lifecycle.script`, `permission-model.json`, `no-reject-model.json`, `two-cards.jsonl`과 `fixtures/s6/scenario/review.script`의 편집 권한 요청에 사본 안 `locations`를 넣는다(`packages/FX-UI2/report.md`의 요청 1) |

## 계약과 접점

- 범위의 크레이트는 FX-UI2와 같다. 실행 쪽 뷰, `hbs_runs`, `hbs_station`, `hbs_assist`, `hbs_agent`, `hbstudio`의 실행 쪽 파일이다. 이 꾸러미에만 `fixtures/s6/**`가 더해진다.
- 키트(`hbs_ui`)와 셸(`hbs_shell`)은 같은 물결의 FX-UI1b가 고친다. 고치지 않는다.
- `crates/hbs_view_bench/src/editor.rs`, `crates/hbstudio/tests/stage4/mod.rs`, `crates/hbstudio/tests/surface/`는 FX-UI1b의 몫이다.
- 계획·엔진·명령줄·전송(`hbs_plan`, `hbs_engine`, `hbs_cli`, `hbs_wire`, `hbs_engine_client`, `hbs_record`)은 고치지 않는다.

## 범위 밖

- 정지한 실행의 결과 표시(판단 D-1). 기록 형식이 먼저 바뀌어야 한다(FX-STOP 뒤).
- 벤치 행의 값 나이(FR-ALL-16, FR-UXB-19, FR-GAP-15). 전송에 관찰 시각이 먼저 실려야 한다.
- 팩의 프로젝트 고정(FR-GAP-2), 템플릿에 닿는 길(FR-GAP-13), 팩 적합성 시험 단추(FR-GAP-10의 (3)). 명령줄과 파일 쪽이 함께 바뀐다.
- 물결 3의 기능.

## 수용 기준

공통 규칙 4절.

## 보고

`D:\hbstudio-wt\coord\packages\FX-UI2b\report.md`
