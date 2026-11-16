# T036 job fixture

모든 파일은 문서 04 §3~§6과 가정 대장 HC-215~222에서 손으로 옮겼다. 실제 hilbench 응답이나 제품 해석기로 생성한 데이터가 아니다. UTF-8, BOM 없음, LF다. 실제 연동은 **미검증**이다.

| 파일 | 근거와 기대 |
|---|---|
| job-tools.json | HC-209·216·217. 검사와 세 job 도구를 한 목록에 광고한다. 시작의 세 선택 키는 properties에 있지만 required가 아니다 |
| job-start.json | HC-218·219, 문서 04 §5 L66~74. queued인 시작 수락, 한글·공백·따옴표가 있는 불투명한 가짜 ID, 모르는 data 키 보존 |
| job-running.json | HC-096·100·101·220·221, 문서 04 §5 L75·L79~80. progress=100/reporting이어도 running. sequence는 위치가 아니고 current_tc/current_sequence는 원래 표기. 큰 exit_code는 의미를 붙이지 않는 관측값이며 terminal 종료 코드가 아님 |
| job-busy.json | HC-103·218·219, 문서 04 §5 L70~78·§6 L85. 형태가 맞는 ok:false는 NotStarted이며 code/message 원문을 유지하고 재시작하지 않음 |

세 envelope은 MCP 결과 content의 단 하나인 text 원소의 text 문자열에 넣는다(HC-207·208·215). `tests/job_decode.rs`의 공개 decode 표면은 프로세스 없이 이를 읽는다. 반환 outcome의 contracts()는 성공·실패마다 미검증 HC 목록을 준다.

연결 예는 `src/job_tests.rs::shared_session_prepares_once_interleaves_features_and_drives_ping`이다. 하나의 세션으로 검사와 시작·조회·취소를 보내며, 같은 모듈의 재연결 시험은 첫 세션을 닫고 같은 workspace에 새 세션을 연 뒤 저장한 ID로 조회한다. 가짜 peer는 `src/inspect_tests.rs::peer_entry`이고 자기 libtest 실행 파일만 구동한다. 기존 검사 시험의 프로토콜 harness만 공유하고 응답은 독립 fixture/리터럴로 고정한다.

실제 사용은 `SessionRequest::new` → `connect` → 사건 구동과 함께 `prepare` → `SessionReady`의 기능별 결과 확인 → `start_mock/get_job/cancel_job` → `close`다. `McpEvents`는 응답 대기 중에도 계속 소비해야 한다. 저장·입력 확정·revision 연결·조회 간격·결과 불명 뒤 새 실행 차단은 모델 계층의 책임이다. 실제 argv로 대역 패키지를 사용하는 계약 시험과 실제 hilbench 확인은 이 fixture 시험의 범위가 아니다.
