# UXR-W3L 검토
- reviewed_commit: a4eefba08275bed29bafa1b3fb6d8dcfa6d5488a | base: 6c3e99fcd39b1805c2365ad4403dcecdc08c819c | verdict: 수정 필요

엔진·전송·수동 조작(별도 검토의 초점)에는 결함이 없다. 수정 필요의 까닭은 화면의 F1 하나다.

## 수행한 검증
- `brief.md`, `scope.txt`, `report.md`, `common.md`, ADR 0072의 결정 2, `ux.md` 7.2, `hbs_wire.md`·`hbs_station.md`·`hbs_record.md`의 「UXR-C4」, EXE-12, ACC-7.46을 읽고 `git diff 6c3e99fcd...a4eefba08`을 끝까지 읽었다(41파일).
- 둘레 코드: `hbs_engine`의 `manual.rs`와 `run.rs`의 `record_answer`·`lost`(이 꾸러미는 바꾸지 않음), `hbs_cli`의 `bench/interactive.rs`의 `record`, `bench/manual.rs`, `monitor.rs`, `engine_control.rs`의 답 경로, vendor의 gpui `uniform_list.rs`·`div.rs`·`list.rs`·`taffy.rs`.
- cargo는 돌리지 않았다. 아래는 모두 코드 읽기와 산술이다.

**초점 1. `readings`가 엔진이 아는 값만 출처와 함께 싣는가: 그렇다.**
- 엔진은 수동 읽기의 답에서 `read` 사건(`cause=manual`, `step` 없음)을 먼저, 끝의 `manual` 사건을 뒤에 쓴다(`record_answer`). 호스트의 `Active::recorded`는 기록에 덧붙인 뒤에만 그 사건의 `values`를 옮긴다(덧붙이기가 실패하면 그 앞에서 오류로 나간다). 장비를 다시 읽지 않는다.
- 값, 출처, 시계, 구간은 사건의 필드 그대로이고(`monitor::observed`), 원천은 이 길이 벤치 연결뿐이어서 `bench`다.
- `complete`는 `done`에만 싣는다. `Active`는 요청마다 새로 생겨 앞 요청의 값이 넘어오지 않는다. 동사의 앞조건·신원 읽기도 `cause=manual`이지만 동사는 코덱이 `values`를 거부하므로 섞이지 않는다.

**초점 2. 싣지 않은 답의 동결 바이트: 그대로다.**
- 새 멤버는 요청과 답의 마지막이고 `None`이면 쓰지 않는다. `fixtures/s5`, `s9`, `s10`과 정책 파일의 차이는 0이다. 손 대화록의 셋째·넷째 줄이 두 방향으로 본다. 청하지 않은 답의 `readings`는 클라이언트가 원문을 쥔 프로토콜 끝으로 거부한다.

**초점 3. 수동 조작의 가드와 기록: 바뀌지 않았다.**
- `hbs_engine`과 `hbs_record`의 차이는 0이다. `hbs_cli`에서 기록 줄을 쓰는 코드, 위치 확인(`manual_position`), 무장·유휴 판단은 그대로다. `values`는 엔진의 `manual::Request`에 들어가지 않는다.

## 수용 기준 대조
| 기준 | 판정 | 근거 |
|---|---|---|
| 1. ACC-7.46의 문장마다 시험 | 충족 | 보고의 표대로 시험이 있고, 이름 붙은 변이를 그 단언이 잡는다 |
| 2. 정직성 | 충족 | 밀려난 줄은 보관한 줄이 없어도 수로 선다. 값 없는 `done`은 `알 수 없음(…)`, 빈 목록은 `읽은 필드 없음`으로 가른다. `console_evicted`는 `missing_batches`·`reported_loss`와 섞이지 않는다 |
| 3. 전송 | 충족 | 초점 2 |
| 4. 새 글과 변이 이름 | 충족 | 두 언어의 짝과 단수·복수, 시험마다 변이 이름 |
| 5. 핵심 gate | 보고의 출력으로만 확인 | 범위 밖 파일 0, 보호 경로 변경 0 |
| `ux.md` 7.2 「콘솔」의 따라가기 | **미충족(F1)** | 100 %와 200 %에서는 맞다 |

## 결함
F1 [주요] `crates/hbs_view_run/src/console.rs:71`(`Console::show`의 `follow`). `ux.md` 7.2 「콘솔」: "새 줄이 올 때 끝을 보고 있었으면 따라간다".
   실패 방식: Windows 화면 배율 150 %, 기본 글꼴(행 24 DIP), 출력 탭의 안쪽 높이가 152 장치 픽셀(101.333… DIP)이고 보관한 줄이 60개인 상태. 목록을 끝까지 내려도 오프셋은 1440 − 101.333 = 1338.6667이고, gpui가 적는 `max_offset`은 소수 둘째 자리로 반올림한 1338.67이다(`div.rs`의 `clamp_scroll_position`). `UniformListScrollHandle::is_scrolled_to_end`는 `1338.6667 >= 1338.67`이라 `Some(false)`다. 휠로 더 내려도 `uniform_list`의 prepaint가 오프셋을 1338.6667로 되돌린다.
   관찰: 끝을 보고 있는데 새 줄이 와도 목록이 움직이지 않고 새 줄이 화면 아래에 숨는다. 처음 넘친 뒤의 다음 배치부터 그렇고, 패널 높이를 바꾸기 전에는 낫지 않는다. 기대: 끝을 따라간다.
   범위: 150 %에서는 탭 높이의 1/3쯤, 175 %에서는 3/7쯤이고, 125 %에서는 f32 오차로 드물게 난다. 100 %와 200 %에서는 나지 않는다.
   시험이 못 잡는 까닭: 시험 창의 배율이 2.0이다(vendor `platform/test/window.rs:134`). 대화 기록은 다른 목록(`ListState`)이고 그 판정은 반올림하지 않아 이 문제가 없다.
   확실함: 산술과 gpui 소스로 확인했고 창에서 돌려 보지는 않았다.

F2 [경미] `crates/hbs_view_run/src/console.rs`의 `keep_in_view`·`row_height`. `hbs_view_run.md` 「꾸러미 UXR-W3L」: 위를 읽는 중이면 "같은 줄이 같은 자리에 남는다".
   실패 방식: `row_height`는 배치 전의 DIP 높이인데 목록의 실제 행 높이는 장치 픽셀로 맞춘 값이다. UI 글꼴 16, 배율 125 %면 27과 27.2 DIP로 다르다. 위를 읽는 동안 줄 128개짜리 배치가 밀려나면 읽던 줄이 25.6 DIP(한 행쯤) 어긋난다. 기대: 제자리. 기본 글꼴(24 DIP)에서는 125·150·175 % 모두 나지 않는다.

## 계약의 문제
- **루프백(보고의 요청 2).** 수동 조작은 벤치 연결에만 있으므로 ACC-7.46의 "청한 수동 읽기의 답이 값을 싣고 그 기록 사건의 값과 같다"는 실제 엔진의 시뮬레이션만으로는 닫을 수 없다. 이미 있던 127.0.0.1 대본 시험에 교환 하나를 더한 것이고 새 소켓은 없어 결함으로 세지 않았다. 지시의 "시뮬레이션만"과의 정리는 주도 세션 몫이다.
- **수동 결과의 자리.** 계약 글은 모니터 스냅샷, 구현은 `BenchSnapshot::manual_results`다. 뜻(세션마다, 16개, 넘친 수)은 같다.

## 확인하지 못한 것
- 시험과 gate의 실제 통과, F1·F2의 창 재현, 그림과 눈으로 보는 배치.
- 멈춘 실행 안(`halted`)의 `values` 읽기: 유휴와 같은 코드를 지나지만, 그 자리에서 `values`를 청하는 실제 엔진 시험은 없다(`live.rs`는 모두 `values: None`).
- 답의 줄이 256 KiB(`MAX_LINE_BYTES`)를 넘는 큰 읽기: 넘으면 `respond`가 실패해 제어를 잃는다(`OutputFailed`). 장비 줄에도 같은 상한이 있어 경계의 수백 바이트에서만 가능해 보이고, 닿는 드라이버가 있는지는 보지 않았다. 구독한 모니터 배치에는 이 꾸러미 앞부터 같은 성질이 있다.
- 보고가 적은 흔들리는 시험 둘(`hbs_cli` `control`, `hbs_simhost` `bundle_b`)의 원인.

REVIEW UXR-W3L a4eefba08275bed29bafa1b3fb6d8dcfa6d5488a verdict=수정 필요
