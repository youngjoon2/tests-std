# P5. SUMMARY와 같은 내용의 JSON 결과 (제안)

실행 결과의 요약을 SUMMARY 파일과 같은 내용의 JSON으로 받을 수 있게 해 달라는 초안이다. hbstudio 매니저가 유지한다. 상태: 초안, 미전달.

> 이 문서의 필드·capability 이름은 모두 제안이며 현재 hilbench에 없다. 현재 동작은 (문서 NN §N)으로 표시했다.

## 문제

- 결과는 job/status → `SUMMARY_<stem>.yaml` → `RESULT_<stem>.csv` → TIMING → TRACE/snapshots/BLF 순으로 읽는다(문서 05 §5).
- 판정에 필요한 것을 문서는 이렇게 든다: SUMMARY의 `run.passed`·실행 TC 수·준비 실패, `test_cases`와 `command_results`(서로 다른 집계 단위), 그리고 `reporting_complete`·`warnings`·잘림·`files.*.exists`(문서 05 §5). 뒤의 넷이 SUMMARY의 키인지는 문서에 명시가 없어 가정이다.
- exit 0이어도 실제 TC 수와 SUMMARY 판정을 확인해야 한다(문서 05 §4). SUMMARY를 읽지 못하면 PASS라고 말할 수 없다.
- 같은 stem의 결과 폴더가 달라질 수 있어 실제 summary 경로를 써야 한다(문서 05 §5).
- MCP에는 `hilbench_result_summary` 도구가 있다(문서 04 §3). 이 도구가 무엇을 돌려주는지, SUMMARY 파일과 같은 내용인지는 문서에 없다.

조회·검사·job 응답은 JSON이다(문서 04 §2). 판정의 핵심만 YAML 파일이라 hbstudio는 결과 폴더를 찾아 YAML을 해석해야 하고, 그 형식의 세부도 문서에 없다(문서 05 말미: 실제 응답으로 확인).

## 최소 요청

`hilbench_result_summary`의 응답 `data`(envelope는 기존 — 문서 04 §2)가 아래를 만족한다.

| 요청(제안) | 내용 |
|---|---|
| 같은 내용 | SUMMARY 파일의 모든 키와 값을 같은 이름과 구조로 담는다. 두 표현이 어긋나지 않는다 |
| 실제 경로 | 그 내용의 원천인 summary 파일의 실제 경로와 결과 폴더 경로 |
| 완결 표시 | 응답이 잘렸으면 잘렸다고 표시하고 이어 읽는 방법을 준다(로그·아티팩트의 next_offset 방식 — 문서 04 §6) |
| 없음의 구분 | SUMMARY가 아직 없거나 만들어지지 않았으면 빈 값이 아니라 그 사유를 `error`로 준다 |
| schema 버전 | SUMMARY 내용의 schema 버전 |

- 새 정보를 요청하는 것이 아니다. 이미 파일에 쓰는 내용을 JSON으로도 달라는 것이다.
- SUMMARY 파일은 지금처럼 계속 만들어진다.

## capability 이름(제안)

`result_summary_json`. 항목에 schema 버전을 둔다. 이 항목이 있으면 "`hilbench_result_summary`의 내용이 SUMMARY 파일과 같다"는 약속이다.

## hbstudio가 이것으로 하는 일

- 결과 화면의 첫 단계(SUMMARY)를 이 응답 하나로 읽는다. 결과 폴더를 추측해 찾지 않고 응답이 준 실제 경로를 쓴다.
- 판정을 위해 YAML 파일을 해석하지 않는다.
- 응답의 필수 항목이 없거나 schema 버전을 모르면 원문 발췌와 함께 오류로 보여 준다. 기본값으로 채우지 않는다(문서 04 §2).
- 이어지는 단계(RESULT, TIMING, TRACE/BLF)는 지금과 같은 순서로 읽는다.

## 없을 때 hbstudio의 동작

- 문서 05 §5의 순서대로 `SUMMARY_<stem>.yaml` 파일을 직접 읽는다. 경로는 hilbench가 알려 주는 실제 summary 경로를 쓴다. 그 경로를 어느 응답에서 얻는지는 가정 목록의 항목이다(연동 미검증).
- `hilbench_result_summary`의 현재 응답도 가정 목록의 항목으로 다루고 "연동 미검증"을 표시한다. 그 응답만으로 PASS를 말하지 않는다.
- SUMMARY 파일의 경로를 얻지 못하거나, 파일이 없거나, 해석하지 못하면 결과를 "미확인"으로 표시한다. exit 0만으로 PASS로 보여 주지 않는다(문서 05 §4).
- `reporting_complete`와 `files.*.exists`가 보고 누락을 가리키면 결과를 "부분"으로 표시한다(문서 05 §5·§7).

## 열린 질문

1. `hilbench_result_summary`는 지금 무엇을 돌려주는가. SUMMARY 파일과 무엇이 다른가.
2. job 조회 응답에 실제 summary 경로가 있는가. 없다면 hbstudio가 경로를 아는 방법은 무엇인가.
3. `command_results`가 큰 실행에서 응답이 잘리는가.
4. Batch 결과(`BATCH_SUMMARY.md`와 script별 verdict — 문서 05 §5)도 JSON으로 받을 수 있는가.
5. 결과에 도구·이미지 식별 정보(문서 05 §7)가 들어 있는가. 어느 키인가.
