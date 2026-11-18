# P4. 원본 행 식별자와 스크립트 해시 (제안)

hilbench가 내놓는 검사 오류·진행·이벤트·결과에 "스크립트의 어느 행인가"와 "어느 스크립트 바이트인가"를 붙여 달라는 초안이다. hbstudio 매니저가 유지한다. 상태: 초안, 미전달.

> 이 문서의 필드·capability 이름은 모두 제안이며 현재 hilbench에 없다. 현재 동작은 (문서 NN §N)으로 표시했다.

## 문제

- 같은 슬롯의 반복 명령은 tc/seq/name만으로 행을 유일하게 식별하지 못한다(문서 02 §5). 결과에서도 같다(문서 05 §6).
- RESULT CSV의 열은 TC#, Sequence, Command, Parameters, WindowTime, Description, Details, Result, ReasonCode다(문서 05 §6). 원본 행을 가리키는 열이 없다.
- 검사의 errors는 문자열이거나 위치 객체일 수 있다(문서 02 §5). 위치 객체에 무엇이 들어 있는지는 문서에 없다.
- 진행 JSON은 슬롯 위치(`current_tc`, `current_sequence`)이고 명령 단위 이벤트가 아니다(문서 03 §6, 문서 04 §2·§5).
- 편집본이 바뀌었으면 결과를 실행 스크립트 복사본 기준으로 연결해야 한다(문서 05 §5). 어떤 바이트가 실행됐는지 확인할 수단은 문서에 없다.

hbstudio는 실패 결과에서 실행 당시 행으로 이동해야 한다(문서 01 §7). 지금은 같은 명령이 한 슬롯에 두 번 있으면 어느 행이 실패했는지 확정할 수 없다.

## 최소 요청

두 가지 값을 정의하고 아래 네 곳에 붙인다.

| 값(이름 제안) | 정의(제안) |
|---|---|
| `source_line` | hilbench가 읽은 스크립트 파일에서 그 행이 시작하는 물리 줄 번호. 1부터 세고 헤더·빈 행·주석 행도 센다 |
| `script_sha256` | hilbench가 읽은 스크립트 파일 바이트 전체의 SHA-256. BOM과 줄바꿈을 바꾸지 않은 그대로 |

| 붙일 곳 | `source_line` | `script_sha256` |
|---|---|---|
| `hilbench_inspect_script`의 오류 위치 객체 | 오류가 가리키는 행 | 응답에 한 번 |
| 진행 JSON | hilbench가 현재 행을 알 때만. 모르면 넣지 않는다 | 한 번 |
| 이벤트(P1) | 행 단위 이벤트마다 | 조회 응답에 한 번 |
| 결과 | RESULT 행마다 | SUMMARY에 한 번 |

- 줄 번호를 식별자로 쓸 수 있는 것은 해시가 같은 바이트를 가리킬 때뿐이다. 그래서 둘을 함께 요청한다.
- 행을 특정할 수 없는 오류(파일 전체 오류 등)는 `source_line` 없이 지금처럼 주면 된다.
- 기존 열과 필드는 바꾸지 않는다. 더하기만 한다.

## capability 이름(제안)

`source_locator`. 항목에 schema 버전과, 네 곳 가운데 어디에 붙였는지를 둔다(일부만 먼저 제공할 수 있게).

hbstudio가 가정하는 꼴은 아래와 같다(가정 목록 HC-236~HC-240). 형태를 보이려는 예시이고 값은 가짜다. 다른 꼴이 낫다면 알려 주면 된다.

~~~json
{"schema": 1, "features": {"source_locator": {"schema": 1, "attached": ["inspect", "progress", "events", "results"]}}}
~~~

- `attached`에 있는 곳만 붙인 것으로 본다. 없는 곳은 지금처럼 동작한다.
- `source_line`은 1 이상의 정수다. RESULT CSV에서는 같은 수의 10진 글자다.
- `script_sha256`은 소문자 16진 64글자다.
- 둘 다 붙인 곳에서도 선택 값이다. 모를 때는 넣지 않는다.

| 붙일 곳 | hbstudio가 가정하는 자리 |
|---|---|
| `inspect` | `hilbench_inspect_script` data의 `script_sha256`, `errors`의 위치 객체마다 `source_line`. 기존 위치 키(예: `line`)는 그대로 둔다 |
| `progress` | `hilbench_get_job` data의 `source_line`과 `script_sha256`. `current_tc`·`current_sequence`는 그대로 둔다 |
| `events` | P1 `hilbench_get_job_events` data의 `script_sha256`, 이벤트 원소마다 `source_line` |
| `results` | RESULT CSV의 마지막 열 `SourceLine`(헤더 `…,ReasonCode,SourceLine`), SUMMARY data의 `script_sha256` |

~~~json
{"message": "fake-message", "tc": 1, "sequence": 2, "command": "FakeCommand", "source_line": 5}
~~~

~~~csv
TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode,SourceLine
1,1,ExpectCanRx,network=B;id=0x123,0,no frame,Executed=No; Received=No,Fail,NO_FRAME_TIMEOUT,3
~~~

위 CSV는 문서 05 §6의 구조 예시에 열 하나를 더한 것이며 실제 HW 결과가 아니다.

## hbstudio가 이것으로 하는 일

- 검사 오류, 실패 결과, 디버그 이벤트에서 해당 행으로 "정확"하게 이동한다.
- 해시가 실행 기록에 보관한 바이트와 같으면 결과를 그 실행 복사본의 행에 연결한다. 현재 편집본의 해시와 다르면 결과를 "낡음"으로 표시한다.
- 해시가 맞지 않거나 없으면 줄 번호를 쓰지 않고 "잇지 못함(이유)"으로 보인다. hilbench가 다른 바이트를 읽었을 수 있으므로 TC#·Sequence·명령 이름으로 찾아 잇지도 않는다. 아래 "없을 때" 동작은 capability가 그곳을 알리지 않을 때만이다.

## 없을 때 hbstudio의 동작

- 가진 정보(TC#, Sequence, 명령 이름, Parameters 문자열)로 행을 찾고 결과를 네 가지로 구분해 보여 준다: 정확 / 모호(후보 목록) / 슬롯까지 / 없음.
- 후보가 여럿이면 첫 번째를 고르지 않는다. 후보를 모두 보여 주고 사용자가 고른다.
- 결과는 hbstudio가 실행 시작 때 보관한 바이트 기준으로 연결한다. hilbench가 실제로 같은 바이트를 읽었는지는 확인할 수 없으므로 그렇게 적는다.
- 문자열 오류는 원문 그대로 보여 주고 위치로 이동을 제공하지 않는다.

## 열린 질문

1. 줄 번호 기준이 위 정의와 맞는가. 한 셀이 여러 줄에 걸칠 수 있는가(걸친다면 시작 줄로 충분한가).
2. hilbench는 실행 당시 스크립트 복사본을 결과 폴더에 남기는가. 남긴다면 위치는 어디인가.
3. Batch와 include(문서 02 §4, 문서 04 §3)에서는 줄 번호만으로 부족하다. 파일을 무엇으로 가리킬 것인가.
4. FUNC처럼 변환을 거치는 입력(문서 02 머리말)에서 원본 행을 가리킬 수 있는가.
5. RESULT CSV에 열을 더하면 기존 소비자에게 영향이 있는가. 있다면 별도 파일이 나은가.
6. 현재 inspect 위치 객체에는 어떤 필드가 있는가.
7. 해시를 소문자 16진 64글자로 써도 되는가. 다른 표기(대문자, base64)를 쓴다면 무엇인가.
8. 진행의 `source_line`은 슬롯과 슬롯 사이, 그리고 job이 끝난 뒤의 응답에서 무엇을 뜻하는가.
