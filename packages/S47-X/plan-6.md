# S47-X 6단계 계획

기준 커밋은 ed4d3360181a265e3e1293c4e2dab4e354cfe306이다. 판정 74, 79~81과 ADR 0036에 따라 이 가지에서 이어간다. 묶음 D의 디버그 제어, 확인된 무장과 허가, 팩의 기존 내용 핀은 5단계의 계약을 따른다. 대화의 권한과 실행의 권한은 별개다.

## 계약과 순서

| 꾸러미 | 공개 표면 또는 구현 | 손 기준과 검증 위치 |
|---|---|---|
| S6-D1 | 요구 AST-1~9와 수용 기준의 관계, ux 10절 경로 대상과 로그인 안내, 참고서의 판과 출처 | 문서 링크와 이름 검사 |
| S6-F5 | 판정 82절의 C1~C6. 거부 이유 한 번 표시, 실제로 받은 검증 수준과 팩 상태, 통전 기록부 생존 채널, 상태 표시줄 선택 거부 이유, 벤치 관찰 나이의 시계 근거 | 실행 설정·수동 폼·기록 삭제, 벤치·모니터·팩 상태 투영과 선택 컨트롤을 검사한다. carry-5.md 2절의 열 행은 수정 또는 ux 변경 제안으로 단계 보고에 기록한다. |
| S6-C 41 | hbs_wire의 스냅샷 v2 전용 형식. hbs_knowledge_mcp의 읽기 전용 stdio 서버, 쪽 조회와 check(text), plan(text). 선택한 프로필과 가린 결합 정보만 투영한다 | 표지 주소·시리얼·신원·호스트가 있는 입력과 독립된 예상 페이지, 마지막·빈 쪽, 잘못된 판, 계산 도구 입력과 예상 진단·시간선 |
| S6-C 42 | hbs_agent가 hbs_rpc의 OwnedTree와 ACP v1을 사용한다. 사본 붙이기, 턴, 제한된 권한 응답, 취소, 턴 끝의 비교용 사본과 기준 판을 제공한다 | 손 ACP 대화록에 인증, 한 차례 허용·거절, 실행 거부, 취소 응답·늦은 응답·EOF를 포함한다 |
| S6-C 13·23·25 | TextBuffer의 기준 판에 묶인 편집 묶음, DUT의 변경 키 검사, 전개된 두 계획의 줄별 영향 | 혼합 개행·BOM, 허용 키와 보호 키의 혼합, 다섯 위험의 양성·음성 쌍 |
| S6-CG 42·49·36 | hbs_assist의 대화와 검토 스냅샷, 대화·검토 뷰와 조립, 사용자가 선택한 편집 결과의 다음 실행 확인 | 각본 턴·조각 선택·낡음·되돌리기, frame 기록, 확인 전의 시작 요청 수 0 |
| 물결 1 순수 | S6-N1 스냅샷 바이트, N2 계획 비교, N3 국소 편집 | 손 기준 왕복, 편집 국소성 속성 시험 |
| S6-C-LANG | 설정 10과 모양 첫 항목, 상태표 영어 열, 기계 식별자와 분리한 두 언어의 메시지, CLI 옵션 계약 | quality-rules 2장의 두 표와 실제 키, 두 상태표에 적힌 모든 쌍 대조, 기본 영어, 잘못된 값의 원문 보존 |
| S6-G-LANG | 앱이 설정 변경을 두 창의 열린 화면에 즉시 전달한다. 모양의 선택·저장·다시 열기와 초기 언어, 대화와 검토 표면을 두 언어로 잇는다 | GPUI 시험에서 같은 창과 대화상자의 표시를 전환하고 원본·프로토콜 바이트와 사용자 텍스트를 대조한다 |
| 물결 1 모델 | S6-G1 대화 모델. 대화 사건에 붙는 설명은 표시 언어별로 준비한다 | 새 대화마다 띄우기 직전 확인, 제공된 정보와 없는 사용량, 취소 뒤 늦은 응답 |
| 물결 2 | S6-N4 조회와 정적 계산, N5 ACP와 사본, G2 검토, G3 대화 패널 | 실제 stdio와 각본 상대, 허용 목록, 한국어 조합 중 Enter와 취소 |
| 물결 3~4 | S6-G4 검토 뷰, G5 다음 실행 확인, G6 앱 조립 | 행 가상화, 개별 수락과 모두 수락, 시험용 대화에서 실제 편집·실행 전 확인까지 |
| S6-C-AUTHOR | 계약 13·20·25·27·56의 작성 동작과 ux 5절. 빈 프로젝트의 손 기준 테스트 파일과 키보드 경로 | 선택한 줄 앞·뒤, 블록 안, 루트의 테스트·그룹, setup·teardown·step, 삭제·복제·이동의 바이트와 한 번 되돌리기 |
| S6-G-AUTHOR | 단계 카드의 추가 메뉴와 원문 줄 메뉴, 팔레트가 같은 작성 동작을 부른다. 인자 편집은 오른쪽 명령 폼을 쓴다 | 역할 동작·읽기, 엔진 키워드, 그룹·코드 명령을 레지스트리에서 선택한다. 현재 쓸 수 없는 후보의 이유와 거부 뒤 동일한 원문, 한계·단위 오류, 키보드 탐색·확정·취소 |
| S6-END | 자동 수용 근거, 단계 전체 검토용 시나리오와 소유자 확인표 후보 기록 | 각 시험이 잡는 변이와 마지막 핵심 gate 원문 |

계약 행에서 hbs_knowledge_mcp, hbs_agent, hbs_view_conversation을 옮기고 hbs_assist, hbs_view_review를 새로 들인다. 코드와 기준은 같은 계약을 가리키게 한다. 기존 공개 표면을 넓히는 행에는 해당 문서의 변경을 함께 둔다. 외부 의존 추가 계획은 없다.

## 열린 결정

1. 등록부의 41은 지식, 42는 백엔드와 검토 모델이다. G의 새 뷰는 42의 표시와 49의 조립으로 넓힌다. 새 번호는 요청하지 않는다. G 번호 배치는 주도 세션 판정 대기.
2. 각 크레이트는 계약 커밋에서 git mv로 가져온다. ACP 대화, 안전한 사본 수집과 서버 루프의 유효한 동작을 건지고 이전 문서 타입과 판 전용 로직은 교체한다. 근거는 판정 74.7이다.
3. 지식 통로는 절대 경로의 stdio 실행 파일로 유지한다. Studio가 대화 준비 때 가린 v2 입력을 작성하고 ACP의 session/new에 이 실행 파일과 --snapshot의 절대 경로를 넘긴다. 에이전트가 고치는 사본과 기준 스냅샷의 보관 자리를 분리한다. 서버는 고정된 입력을 읽어 응답한다. 기존 실행 형태를 재사용하며 새 네트워크 서비스는 필요 없다. 배치 위치는 주도 세션 판정 대기.
4. TOML의 조각은 파서가 확인한 테이블과 키 경계를 사용한다. 바뀐 값이 배열·여러 줄이면 값 전체가 한 단위다. 삭제·이름 변경·테이블 소속 변경은 양쪽 의미 경로를 검사한다. 문법 오류와 대상이 모호한 편집은 수락을 거부한다. 테스트 머리·setup·teardown·그룹·step은 설계 6.10을 따른다. TOML 단위는 주도 세션 판정 대기.
5. hbs_plan에서 전개한 명령의 선언 효과, 한계 종류와 단위, 관측 창·허용 오차, 자원 수명, 가드 종류를 비교한다. hbs_assist가 결과를 문서와 조각에 연결한다. fixture는 그룹 내부 변경과 변수 변경을 직접 명령 변경과 함께 다룬다.
6. hbs_assist와 지식 서버의 그래프에 엔진 클라이언트, 링크, 장비, 무장 저장소로 향하는 경로를 허용하지 않는다. 앱이 수락된 편집을 문서 모델에 적용하고 대상 문서·판·줄을 실행 전 확인에 전달한다. 실행 동작은 기존의 사용자 진입점에만 있다. 도구 열거, 미등록 호출 거부, 조립에서 수락 전후 실행 상태를 함께 검증한다.
7. 검토와 권한 키는 해당 패널 초점에서 해석한다. 전역 안전 키는 기존 셸의 우선순위를 유지한다. ux 8.1의 키를 쓰고 입력란의 IME 조합을 먼저 확정한다.
8. 각본은 hbs_agent 시험 자료가 소유한다. 계약 47의 제품 지식을 모르는 바이트 상대와 한도 있는 감독기가 자식 수명을 맡는다.
9. 판 2, 페이지당 최대 64개 항목, 고정된 한 스냅샷의 순서와 다음 위치를 제공한다. 선택하지 않은 DUT와 선택했지만 결합 여부를 모르는 역할을 구별한다. 결합은 현재 해석한 역할별 결과만 투영한다. 주소를 받는 필드가 없다. 쪽 크기와 순서 계약은 주도 세션 판정 대기.
10. 벤치 첨부는 명시적 선택 때만 만들고 장비의 주소·포트, 시리얼, 신원, 호스트, 원문 주석이 유출되지 않게 허용된 필드만 투영한다. 첨부 칩에 생략된 필드를 표시한다. 배선 또는 가린 필드를 건드리는 제안을 거부한다. 가린 사본을 원본 전체와 교체하지 않는다.
11. check와 plan은 입력 예산 표의 테스트 기준인 2,097,152바이트와 물리 줄 본문 65,536바이트를 적용한다. 한도 초과·미해석은 근거와 함께 반환한다. 계산에는 스냅샷 시점의 선언과 정적 입력만 쓴다.
12. 판정 74.3에 따라 단계 검토에서 AI 경계와 프로토콜을 본다.
13. 단계 시나리오는 각본 ACP의 테스트 수정 → 두 step의 제안 → 위험 조각을 제외한 수락 → 위험 조각 개별 수락 → 변경 줄 확인 → 사용자가 선택한 시뮬레이션이다. 턴 종료, 기준 판, 실제 문서 바이트, 되돌리기, 실행 전 장벽을 단언한다.
14. 기존 계약 10의 양방향 요청, 알림, EOF와 OwnedTree를 사용한다. 공개 표면 변경이 필요하면 계약 행을 먼저 둔다. 검토는 판정 74.3을 따른다.
15. Claude는 ACP 어댑터 exe, Copilot은 --acp를 받는 네이티브 CLI exe, Codex는 node.exe·진입 JS·CLI 경로 셋이다. 참고서 4.4~4.5의 판에 근거하며 실제 설치·로그인·격리는 소유자 확인 필요다. Codex 인증 필요가 오면 전용 CODEX_HOME에서 벤더 CLI 로그인이 필요함을 알린다. 로그인 정보를 읽거나 옮기지 않는다.
16. 각 기준의 판과 바이트는 해당 계약 행에서 고정한다. 뒤의 변경은 계약과 손 기준을 같은 커밋에서 고친다. 6단계는 공개 프로토콜 안정 선언을 하지 않는다.

## 판정 82절 반영

열린 결정 1~16은 판정 82절에서 수락되었다. 41·42·49 번호를 사용한다. 지식 서버는 hbstudio.exe 옆에 배포하고 hbs.exe와 같은 설치 기준으로 절대 경로를 구한다. 대화별 Local AppData 폴더 아래에서 가린 지식 입력과 에이전트의 편집 사본을 서로 다른 하위 폴더에 둔다. 계약 42에 정리 시점과 실패 처리를 둔다. 쪽당 64개와 TOML 조각 경계를 계획대로 고정한다. 5단계 화면 결함은 S6-D1 다음, 물결 1 이전에 S6-F5로 처리한다.

사용량이 오지 않았을 때는 판정 64절 K22와 ux 3·8.1절에 따라 `알 수 없음`을 표시한다. 설계 16장의 S6-G1에 남아 있는 `제공 안 됨`은 단계 보고의 설계 정정 요청에 넣는다.

## 수용과 확인 책임

| 기준 | 시험 위치와 실패 조건 |
|---|---|
| ACC-6.1 | hbs_agent의 프로세스 대화록과 hbstudio의 창 없는 시나리오. 턴 완료 전 제안 생성, 취소 중복, 다른 step 바이트나 원본 파일 수정, 되돌리기 분할을 잡는다. |
| ACC-6.2 | hbs_wire와 hbs_knowledge_mcp. 문서용 표지를 주입한 뒤 인코딩과 모든 MCP 쪽을 검사하고, 허용된 역할·한계와 마지막 쪽도 단언한다. |
| ACC-6.3 | 계층 검사, MCP·ACP 거부 응답, 앱 수락 뒤 엔진 동작 횟수. 도구 이름만 바꾸거나 거부 뒤에도 실행 요청을 보내는 변이를 다룬다. |
| ACC-6.4 | hbs_bench와 hbs_assist. 허용된 변수·features·설명만 성공하며 한계·역할·배선·이미지·시간 등 보호 키의 추가·삭제·혼합과 낡은 판의 직접 수락을 거부한다. |
| ACC-6.5 | hbs_plan에서 다섯 위험별 앞뒤 fixture를 비교한다. 그룹과 변수 경유, 약화와 강화, 동등한 값·단위, 관련 줄 귀속도 단언한다. |
| ACC-6.6 | 소유자 확인 필요. 대화의 첨부·권한·취소·한글 입력, 검토의 가상 행·표시와 되돌리기, 실제 Windows 글꼴과 초점을 확인한다. |

앞 단계의 장비별 확인표, GDB·TRACE32 및 Python 실제 환경, 팩의 실제 장비 수준은 각 단계 보고의 상태를 유지한다. 벤치에서 변경 줄을 확인한 뒤 실제 장비를 구동하는 것은 실장비 미검증이다. 7단계의 공개 안정 선언에는 가린 탐침 보고와 소유자의 실장비 확인이 필요하다.

## 7단계에 이어서 검증할 행

| 순서 | 꾸러미 | 수용 조건과 시험 |
|---|---|---|
| 7단계 계약 뒤 | S7-G-LANG | 셸과 모든 기존 뷰·알림·대화상자·툴팁을 같은 글 목록으로 옮긴다. 글을 단언하는 fixture에 언어를 명시한다. 같은 기록을 두 언어로 열어 판정·시각·원천·원문 데이터가 그대로인지 확인한다. |
| S7-G-LANG 다음 | S7-N-LANG | hbs.exe의 모든 사람용 출력을 옮긴다. 실제 자식으로 기본값·두 유효 언어·잘못된 인자·사용법·오류·진단을 확인한다. 구조화된 stdout과 기록·내보내기의 기계 값은 바이트로 대조한다. |
| 7단계 마감 전 | S7-AUTHOR-E2E | ACC-7.6. 빈 프로젝트에서 키보드로 테스트와 블록, 세 가지 이상의 명령과 타입 있는 인자를 작성하고 저장한다. 손 기준 바이트와 비교하고 기존 실행 진입점으로 시뮬레이션 결과를 확인한다. |
| 단계 화면 확인표 | ACC-6.6, ACC-7.5·7.6 | 열린 주 창·설정 창·대화·검토의 즉시 전환, 한국어 조합과 초점, 두 언어에서 작성·저장·실행을 소유자가 확인한다. |

## 판정 83절 반영

C2는 거둔다. 현 계약에 없는 실장비 검증 수준은 hbs_record.md에 이름 붙은 한계로 둔다. C6은 수락되었다. hbs_agent의 Windows 대상에 승인된 =0.62.2의 일곱 기능을 사용한다. 직접 extern/link 선언은 두지 않는다. carry-5의 코드와 UX 문서 분담은 83.3을 따른다.

## 판정 84절 반영

기준은 ADR 0037과 UI-14·15, ACC-7.5·7.6이다. S6-N2 뒤에는 위 표의 S6-N3부터 진행한다. 언어 계약과 적용 장치를 G1 앞에 둔다. 6단계에 작성 경로를 넣어 ACC-6.6에서도 직접 확인할 수 있게 한다.

언어는 순수한 값으로 전달한다. 고정 어휘는 의미별 식별자에 영어와 한국어를 한 쌍으로 선언한다. 일반 화면 문구도 양쪽 문자열을 요구하는 자료형으로 작성한다. 한쪽 누락은 컴파일할 수 없고, 빈 문자열이나 두 언어의 치환 인자 불일치는 목록 시험에서 실패한다. 손으로 쓴 UX 표에서 올린 영어 열과 한국어 열을 각각 실제 표시 결과와 대조한다. 장비·OS 응답, 파일·명령 이름, 사용자·팩의 글은 값 인자로 보존한다. 기록에 언어 필드를 추가하지 않는다.

설정 파일에는 `language = "en"` 또는 `"ko"`를 쓰고 비었으면 영어다. 설정 10은 화면의 모양 첫 항목이다. 유효하지 않은 값은 ST-6을 따른다. CLI는 `--lang en|ko`를 읽고 생략 시 영어다. CLI의 환경과 앱 설정은 언어 결정 입력에 들어가지 않는다.

작성 메뉴의 본보기는 저장소의 Zed 참고서 13.5·13.7절(선택 줄에서 동작을 고르고 Enter로 확정)과 26절의 명령 팔레트다. 단계 카드를 선택했을 때와 원문 줄을 선택했을 때 같은 위치와 문서 판을 쓴다. 빈 파일에는 루트 블록 추가를 제공한다. 폼에서 값·이름·글을 입력하고 확정할 때 문서 서비스가 기존 구조 편집과 같은 경로로 패치 묶음을 한 번 적용한다. 취소·유효하지 않은 위치·낡은 문서 판은 바이트를 바꾸지 않는다. BOM·혼합 줄 끝·이웃 주석과 undo를 따로 시험한다.

### ux 3절의 영어 열 제안

아래 두 표의 순서는 ux 3절과 같다. 괄호 안 이유와 세션 식별자는 표시할 때 실제 값으로 채운다. 주도 세션이 계획 판정에서 바꾼 낱말은 계약과 손 기준에 함께 반영한다.

| 한국어 | English |
|---|---|
| 저장됨 / 정적 검사 / 사전 점검 / 시뮬레이션 실행 / 벤치 실행 | Saved / Static check / Preflight / Simulation run / Bench run |
| 계획 / 실행 중 / 측정 / 기록 | Plan / Running / Measurement / Record |
| 지령 / 응답 확인 / 지령(미확인) / 설정값 되읽기 / 측정 / 알 수 없음 | Commanded / Acknowledged / Commanded (unconfirmed) / Setpoint readback / Measurement / Unknown |
| 시뮬레이션 / 벤치 드라이버(검증 수준과 함께) | Simulation / Bench driver |
| 연결 안 됨 / 연결 중 / 연결됨 / 신원 불일치 / 신원 확인 불가 / 응답 없음 / 상태 알 수 없음 | Disconnected / Connecting / Connected / Identity mismatch / Identity unverifiable / No response / State unknown |
| 일치 / 선언 없음 / 확인할 수 없음 / 불일치 | Match / No declaration / Cannot verify / Mismatch |
| 세션 X가 사용 중 | In use by session X |
| 통전 가능성 남음 | May still be energized |
| Job 안 / Job 밖; 닫힐 때 종료 / 닫힐 때 종료 안 함; 분리 가능 / 분리 불가; 확인할 수 없음 | In Job / Outside Job; Terminate on close / Keep running on close; Breakaway allowed / Breakaway prohibited; Cannot verify |
| 무장 안 됨 / 무장됨 / 실행 중 / 일시 정지 / 안전화 중 / 안전(확인됨) / 안전 지령됨(확인 불가) / 안전 미확인 | Disarmed / Armed / Running / Paused / Making safe / Safe (confirmed) / Safe state commanded (unverifiable) / Safety unconfirmed |
| 확인됨 / 지령됨(확인 불가) / 실패 / 알 수 없음 | Confirmed / Commanded (unverifiable) / Failed / Unknown |
| 선언됨 / 자기 시뮬레이션과 일치 / 이 장비에서 읽기 검증 / 이 장비에서 동작·안전 검증 | Declared / Matches own simulation / Read verified on this device / Operation and safety verified on this device |
| 통과 / 실패 / 판정 불가(이유) / 미평가(이유) / 오류 / 건너뜀(이유) / 중단 / 판정 없음 | Passed / Failed / Indeterminate (reason) / Not evaluated (reason) / Error / Skipped (reason) / Aborted / No verdict |
| 현재 / 낡음 | Current / Stale |
| 쓸 수 없음(이유) | Unavailable (reason) |
| 같음 / 옮겨짐 / 사라짐 / 문서가 열려 있지 않음 | Unchanged / Moved / Gone / Document is not open |
| 요청됨 / 엔진 응답 대기 | Requested / Awaiting engine response |
| 세션 시작 중 / 시작 중 / 실행 중 / 정지 요청됨 / 정지 완료 / 끝남 / 진행 중인 실행 없음 | Opening session / Starting / Running / Stop requested / Stopped / Finished / No active run |
| 동작 지령 / 앞 줄 끝 / call 끝 / 조건 성립 / 창 시작 | Action command / End of previous line / End of call / Condition met / Window start |
| 일시 정지 / 일시 정지 · 중단점 / 일시 정지 · 실패 또는 오류 / 일시 정지 한계 도달 · 엔진 관찰 대기 | Paused / Paused · Breakpoint / Paused · Failure or error / Pause limit reached · Awaiting engine observation |
| 중단점 확인 대기 / 중단점 위치 잃음 / 정리 줄에서는 멈출 수 없음 / 계획에 없는 줄 / 선택한 실행 범위 밖 / 관측자 선언 줄 / 실행할 줄이 없는 블록 | Breakpoint awaiting confirmation / Breakpoint location lost / Cannot pause on a teardown line / Line outside the plan / Outside selected run scope / Observer declaration / Block has no executable line |
| 응답 확인 / 실패 / 알 수 없음 / 쓸 수 없음(보내지 못함) / 쓸 수 없음(가드 거부) / 쓸 수 없음(장비 거부) / 쓸 수 없음(드라이버 거부) | Acknowledged / Failed / Unknown / Unavailable (could not send) / Unavailable (guard refused) / Unavailable (device refused) / Unavailable (driver refused) |
| 수동 세션 한계 / 벤치 파일 / DUT 프로필 / 드라이버 선언 / 엔진 / 벤치 드라이버 / 파일 / 기록 | Manual session limit / Bench file / DUT profile / Driver declaration / Engine / Bench driver / File / Record |
| 저장 안 됨 / 저장 중 | Unsaved / Saving |
| 문제 / 경고 / 힌트 | Problem / Warning / Hint |

| 한국어 | English |
|---|---|
| 결과 불명 | Outcome unknown |
| 기록 미완 | Incomplete record |
| 첨부가 기록과 맞지 않음 | Attachment does not match the record |
| 풀리지 않음 | Unresolved |
| 허용 안 됨 | Not permitted |
| 제공 안 됨 | Not provided |
| 설정 안 함 | Unset |
| 창 이전 | Before window |
| 자극 미확인 | Stimulus unconfirmed |
| 소프트웨어 한계뿐 | Software limit only |
| 설정값을 확인할 수 없음 | Cannot verify setpoint |
| 정격 하한 미만 | Below rated minimum |
| 벤더 고유 | Vendor-specific |
| 수동 개입 | Manual intervention |
| 수동 세션 한계 | Manual session limit |
| 엔진이 해제 | Released by engine |
| 준비 실패 / 파일 준비 실패 / 정리 실패 | Setup failed / File setup failed / Teardown failed |
| 중단점 위치 잃음 | Breakpoint location lost |
| 정지 유지 / Step Over / Step In / Step Out | Extend pause / Step Over / Step In / Step Out |
| 들여쓰기만 바뀜 | Only indentation changed |
| 소속 바뀜 | Parent changed |
| 모름 | Unknown duration or count |
| 선택 없음 / 명령 줄 아님 | No selection / Not a command line |
| DUT 모델 없음 / 시뮬레이션할 수 없음 | No DUT model / Cannot simulate |
| 이미지 상태 알 수 없음 | Image state unknown |
| 코드 없음 / 개발 중 / 허용 뒤 바뀜 / 템플릿(미검증) / 샌드박스 없음 / 제품 자리(미검증) / 제품 자리(확인됨) | No code / In development / Changed since approval / Template (unverified) / No sandbox / Product location (unverified) / Product location (verified) |
| 이 버전이 모르는 값 | Value unknown to this version |

판정 85.1·2. 정적 검사와 계획은 받은 원문의 SHA-256을 hbs_files::digest로 계산한다. 두 표의 영어 열은 확정했다.
