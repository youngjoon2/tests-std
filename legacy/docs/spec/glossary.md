# hbstudio 용어집

hbstudio 문서·지시서·보고서·UI 문구에서 쓰는 도메인 용어와 프로젝트 용어를 정한다. 새 세션은 낯선 낱말을 여기서 먼저 찾는다. 유지는 매니저가 한다.

- 출처 표기: `문서 NN §N` = `docs\NN_*.md`의 N절(hilbench 인계 문서). `계획 N` = 계획서의 절. hilbench 용어의 뜻은 인계 문서에 적힌 만큼만 옮겼다. 문서에 정의가 없으면 "정의 없음"이라고 적었다.
- 여기 낱말은 어휘다. 타입·함수·모듈 이름을 정하지 않는다(결정 D7).
- hilbench 용어(명령·컬럼·도구 이름)는 원문 그대로 쓴다.

## 1. BenchScript 입력

| 용어 | 뜻 | 출처 |
|---|---|---|
| BenchScript | hilbench가 실행하는 테스트 스크립트. 기본 작성 형식은 CSV다 | 문서 01, 문서 02 |
| TC | BenchScript의 시험 단위(테스트 케이스로 읽는다. 문서는 약어를 풀어 쓰지 않는다). CSV의 `TC#`(정수)로 구분한다. 파일 하나에 여러 TC가 있을 수 있다 | 문서 01 §4, 문서 02 §1 |
| Sequence | TC 안의 슬롯 번호. `TC#`와 함께 실행 순서를 정한다 | 문서 02 §1, 문서 03 §1 |
| 슬롯 | 같은 `TC#`/`Sequence`를 가진 행의 묶음. 공유 관측 창 하나를 함께 쓴다 | 문서 02 §1, 문서 03 §1 |
| Command | 행의 명령. 등록 명령 또는 alias이고 대소문자를 가리지 않는다 | 문서 02 §1 |
| Action | 슬롯 안에서 동작을 하는 명령 행(예: `SendCanMsgOnce`). 슬롯 안에서 파일 순서로 실행된다. 문서에 따로 정의는 없다. 어떤 명령이 Action인지 catalog가 알려 주는지는 미확인이다 | 문서 02 §1, 문서 03 §1, 계획 10 |
| Expect | 기대 결과를 확인하는 명령 행(예: `ExpectCanRx`, `ExpectContextValue`). 증거를 근거로 한다. 문서에 따로 정의는 없다 | 문서 02 §1·§3, 문서 03 §4 |
| Params | 명령 인자 셀. `key=value;key=value` 형식이고 없으면 빈 셀이다. 결과 CSV의 `Parameters` 컬럼과 다르다 | 문서 02 §1·§2, 문서 05 §6 |
| WindowTime | ms 단위 시간 컬럼. 빈 값은 0이다. 행마다 더해 행 사이 대기로 쓰는 값이 아니다. legacy 헤더 `Timeout`과 함께 쓸 수 없다 | 문서 02 §1, 문서 03 §1 |
| WaitTime | 시간 컬럼이 아니다. Wait 명령의 alias다 | 문서 02 §1 |
| Description | 선택 설명 컬럼. 실행 의미를 바꾸지 않는다 | 문서 02 §1 |
| Batch | 여러 script를 묶는 YAML. 경로 기준과 script별 설정을 갖는다 | 문서 02 §4 |
| Pipeline, FUNC | BenchScript CSV와 다른 문법이다(Pipeline은 op YAML, FUNC는 별도 문법). hbstudio는 열지 않는다 | 문서 02 머리말·§4, 계획 6.7 |
| 저작 형식 | hbstudio의 TC 원천 파일 형식. 들여쓰기 DSL이고 확장자는 `.hbtc`다. 한 줄이 CSV 한 행이다. hilbench는 이 파일을 읽지 않는다. 형식에는 CSV 밖의 의미가 없다 | ADR 0014 |
| 생성 CSV | 저작 형식 파일을 저장할 때 같은 폴더에 같은 이름으로 만드는 CSV. hilbench가 검사·실행하고, 화면의 계획도 이것으로 계산한다. Studio에서 편집하지 않는 산출물이다. 생성은 명령 지식 없이 글자만 옮긴다 | ADR 0014, FMT-2 |

## 2. 시간 모델

| 용어 | 뜻 | 출처 |
|---|---|---|
| 공유 관측 창 | 슬롯의 행들이 함께 쓰는 계획 관측 구간(문서의 "공유 윈도우"). Action이 있으면 유효 Action 시간의 최댓값, Expect만 있으면 가장 긴 Expect `WindowTime`이다. 합산하지 않는다 | 문서 03 §1 |
| 대표 시간 | 슬롯 머리에 보이는 공유 관측 창 값. 계산 근거와 함께 보인다 | 문서 03 §1 |
| cycle | 문서가 "cycle 0", "공유 cycle"처럼 쓰는 말. CSV `WindowTime`이 정하는 슬롯의 공유 구간 길이로 읽힌다(가정). 문서에 따로 정의는 없다 | 문서 02 §3, 문서 03 §1·§3 |
| zero-cycle | 문서 03 §7이 "최댓값", "최소 5ms"와 따로 세는 경우. §1 표의 "Action-only, cycle 0" 행으로 읽는다: 추가 공유 대기가 없고 inline 동작은 수행한다. cycle 0에 Action과 Expect가 함께 있으면 zero-cycle이 아니라 최소 5ms 규칙이다. 0ms cycle을 실제 0ms 소요로 표시하지 않는다 | 문서 03 §1·§3·§7 |
| 직접 대기 | Wait/WaitTime 행이 그 자리에서 기다리는 것. `waitTime` Params가 있으면 그 값, 없으면 CSV `WindowTime`을 쓴다. 공유 cycle과 별개다 | 문서 03 §3 |
| 조건 대기 | 조건이 충족될 때까지 최대 timeout 동안 기다리는 것. 최대 timeout과 실제 충족 시점을 구분한다. 문서가 든 명령은 `WaitForCanSleep`(timeout 필수, 자기 대기와 cycle 기여를 구분)이다. 모든 `Wait*`가 같은 규칙이라고 이름으로 추론하지 않는다 | 문서 03 §3 |
| overrun | Action이 창보다 오래 걸린 경우. 다음 슬롯은 실제 완료 뒤를 기준으로 하고 밀린 시간을 만회하지 않는다 | 문서 03 §5 |
| 계획 / live 위치 / 실측 | 시간·위치의 출처 셋. 계획 = Studio가 계산한 값, live 위치 = 실행 중 hilbench가 알려 준 슬롯 위치, 실측 = 결과 파일에서 읽은 값 | 문서 03 §6·§7, 계획 5.3 |

## 3. 증거와 자원

| 용어 | 뜻 | 출처 |
|---|---|---|
| 증거 | Expect가 근거로 삼는 것. 증거 확보와 최종 PASS/FAIL 계산은 다른 시점일 수 있다 | 문서 03 §4 |
| 증거: 수신 | 슬롯 시작부터 창 끝까지 받은 CAN/UDP 프레임. 구간으로 그린다. 이전 슬롯의 프레임은 다음 슬롯의 증거가 아니다 | 문서 03 §2·§4 |
| 증거: 상태 확보 | inline 상태 검사가 창 끝 부근에 확보한 값. 지점으로 그린다 | 문서 03 §2·§4 |
| 증거: 저장 결과 | 저장 출력/덤프를 검사하는 것. 수신 구간이 아니라 데이터 연결로 그린다 | 문서 03 §2·§4 |
| 지속 자원 | start 명령에서 stop 명령까지 유지되는 동작(예: 주기 송신). 슬롯·TC 경계를 넘을 수 있다 | 문서 03 §2·§5, 문서 01 §6 |
| context | 명령이 값을 저장하고 뒤의 명령이 참조하는 곳(예: `SetContextValue`로 저장, `ExpectContextValue`로 확인). TC 경계에서 자동으로 초기화되지 않는다 | 문서 02 §3 |
| lifecycle | catalog가 명령마다 주는 수명 정보. role/family/context_param을 담는다. 모든 자원 key와 의존성이 들어 있지는 않다 | 문서 01 §5, 문서 03 §5 |

## 4. hilbench 연동

| 용어 | 뜻 | 출처 |
|---|---|---|
| hilbench | BenchScript를 해석·검사·준비·실행하고 장비를 제어하고 판정하는 비공개 도구. hbstudio는 설치본의 CLI/MCP/KB로만 연동한다 | 문서 01 §1 |
| capabilities | hilbench가 지원 schema/features를 알려 주는 조회. 지원 여부는 버전이 아니라 이것으로 판단한다 | 문서 04 §1 |
| catalog | 명령 정보 조회. 이름·alias·허용 키·수명·effect를 준다. 완전한 Params 타입 schema가 아니다. effect의 뜻은 문서에 정의 없음 | 문서 01 §5, 문서 04 §1·§2 |
| KB | 설치본이 주는 대상 버전의 명령 정보와 사용법(문서는 약어를 풀어 쓰지 않는다). `kb search`/`kb get`으로 조회한다. 검색 snippet만 쓰지 않고 본문을 `next_part`/`next_offset`으로 이어 읽는다 | 문서 01 §1·§5, 문서 04 §1 |
| KB 카드 | KB의 명령별 본문(예: `kb get 'cmd:ExpectCanRx'`). 설명·필수 Params·형식·Action/Expect 조합이 들어 있다 | 문서 01 §5, 문서 02 §2, 문서 04 §1 |
| inspect | MCP 도구 `hilbench_inspect_script`의 검사. 제한된 정적 검사이고 필수값·build·HW 준비를 보장하지 않는다 | 문서 04 §3 |
| 정적 검사 / build 검사 | hilbench 쪽의 서로 다른 검사. 정의 전 참조 같은 build 검사는 정적 검사와 구분한다. 정적 검사 통과는 build/HW 준비 완료가 아니다 | 문서 02 §3, 문서 05 §4 |
| job | MCP로 시작한 실행 작업. `job_id`로 조회한다. active: `queued`/`running`/`cancelling`, terminal: `passed`/`failed`/`error`/`cancelled` | 문서 04 §3·§5 |
| envelope | MCP 도구와 KB 응답의 겉 구조: `schema_version`, `ok`, 그리고 `data` 또는 `error`. `ok`는 요청 성공이지 TC PASS가 아니다 | 문서 04 §2·§5 |
| busy | 요청이 busy로 거부된 상태. MCP는 error code `busy`, CLI는 exit code 4다(상태 파일이 없을 수 있어 exit code/stderr를 함께 본다). 기존 실행을 자동 종료하지 않는다 | 문서 04 §5·§6, 문서 05 §4 |
| 진행 JSON | `--progress-json`이 쓰는 진행 파일. `current_sequence`는 TC 슬롯 위치이고 `sequence`는 기록 순번이다. 명령 단위 이벤트가 아니다 | 문서 04 §2·§5, 문서 03 §6 |
| prereq | 실행 전 준비. `prereq`는 전원/T32, `prereq_tp`는 Tester Present 추가다. `no_prereq`, `batch_prerequisite`, 본문의 Attach/Flash는 서로 별개다 | 문서 05 §3, 문서 02 §4 |
| MCP mock | MCP 실행의 mock 모드. 물리 backend를 격리하고 지원되는 core/CAN 범위만 실행한다. hbstudio의 mock 실행은 이것만 쓴다 | 문서 04 §4, 계획 5.3 |
| CLI `--mock` | CAN만 모사하고 다른 장비 backend는 실제로 동작한다. MCP mock과 다르다. hbstudio는 쓰지 않는다 | 문서 05 §4, 계획 5.3 |
| bench 설정 | 장비 매핑을 담는 YAML 묶음(`bench_default.yaml`과 장비별 파일). run/batch는 overlay 순서로 병합한다 | 문서 05 §1·§2 |
| 프로필 | 보드 하나의 묶음: DUT 자원, 보드 의존 명령의 구현(예: 보드별 cmm), 그 보드의 명령 지식. 장비 연결(bench)은 프로필 밖이다. 지금 hilbench에는 없고 기능으로 요청했다 | ADR 0013, 제안 P9 |
| 결과 파일 | SUMMARY, RESULT, TIMING, TRACE/BLF. 이 순서로 읽는다 | 문서 05 §5 |

## 5. hbstudio 개념

| 용어 | 뜻 | 출처 |
|---|---|---|
| 원문 | 파일의 텍스트 그대로. 문서의 단일 원천이다. 구조와 화면은 원문에서 파생된다 | 계획 5.3 |
| revision | 문서의 한 편집 시점. 검사·AI 제안·실행 결과·디버그 세션은 만들어진 revision을 달고 "현재/낡음"으로 보인다 | 문서 01 §4, 계획 5.3 |
| 행 ID | 화면이 행을 가리키는 안정 식별자(문서의 "editor ID"). `TC#`/`Sequence`/명령 이름에서 만들지 않고 파일에 저장하지 않는다 | 문서 02 §5, 계획 5.3 |
| 실행 당시 복사본 | 실행을 시작할 때 보관한 스크립트 바이트. 결과는 현재 편집본이 아니라 이것에 연결한다 | 문서 05 §5, 계획 5.3 |
| 변경 제안 | AI 턴이 끝난 뒤 작업공간과 기준 revision을 행 단위로 비교해 만든 변경 묶음. 사용자가 수락한 부분만 반영된다 | 계획 5.4 |
| 작업공간(AI) | Studio가 문서를 복사해 두는 별도 폴더. 에이전트는 여기서만 일한다. hilbench의 workspace와 다른 말이다 | 계획 5.4 |
| 조회 전용 지식 통로 | 에이전트에게 명령 지식을 주는 길. 조회 도구만 있고 실행 도구가 없다 | 계획 5.4 |
| 대역 | 개발 전용 hilbench 대역(test double). 가정 계약과 제안 계약대로 응답하는 실행 파일이다. 제품에 넣지 않는다. 명시적으로 지정할 때만 쓰이고 화면에 항상 표시된다. hilbench의 mock과 다른 말이다 | 계획 5.2·5.3 |
| 가정 목록 | 문서에 없는 hilbench 세부(JSON 필드 등)를 가정으로 적은 표. 항목 ID, 근거, 상태(미검증/확인됨), 틀렸을 때 영향을 담는다. `docs\contracts\`에 있다 | 계획 4 |
| 연동 미검증 | 실제 hilbench로 확인하지 못했다는 표시. 화면에서는 가정 목록에서 나오고, 체크리스트에서는 완료로 세지 않는다 | 문서 01 §1, 계획 4·9 |
| 미확정 / 미확인 | 미확정 = 근거가 없어 정하지 못한 값(명령 분류, 시간 의미, AI가 모르는 값). 미확인 = 실측이 없는 시간. 둘 다 0이나 기본값으로 바꾸지 않는다 | 계획 5.3, 문서 03 §6 |
| 알려짐 / 제공 안 됨 / 미검증 | 명령 지식의 상태 셋. hilbench가 준 것 / 주지 않는 것 / 가정에 기대는 것 | 계획 5.2 |
| 계획 재생 | 디버거 방식 ①. Studio의 실행 모델 위를 명령(Action과 Wait 행) 단위로 step한다. Expect 행은 걸음이 아니라 그 슬롯의 관측이다. 장비가 필요 없고 항상 "계획"으로 표시한다 | 계획 5.4 |
| 관찰 | 디버거 방식 ②. 지금의 hilbench가 주는 슬롯 위치를 보여 주고 취소만 한다 | 계획 5.4 |
| live 제어 | 디버거 방식 ③. 제안한 디버그 제어 계약으로 슬롯 경계에서 정지·진행한다. capabilities에 있을 때만 켜진다 | 계획 4.1·5.4 |
| probe(형태 probe) | hilbench가 있는 PC에서 조회 응답의 키와 타입만 보고하는 작은 실행 파일(M8). hilbench의 `config probe`와 다른 말이다 | 계획 4, 문서 05 §2 |

## 6. 개발 체제

| 용어 | 뜻 | 출처 |
|---|---|---|
| 매니저 / 리뷰어 / dev-a / dev-b | herdr 세션 `hbstudio`의 네 세션. 매니저(manager-hbstudio, Claude, w1:p1) = 조율·지시서·병합, 리뷰어(reviewer-hbstudio, Claude, w1:p3) = 리뷰·gate 재실행·판정, dev-a(Codex, w1:p2) = 코어·연동 트랙, dev-b(Codex, w1:p4) = UI 트랙 | 계획 6.1 |
| 트랙 | 개발자별 담당 범위. 경로로 나눈다. 코어·연동 = gpui 없는 모듈, UI = 위젯·셸·뷰 | 계획 6.1 |
| 접점 | 모듈 사이의 인터페이스. 담당 Codex가 설명 문서 + 컴파일되는 공개 표면 + fixture로 제안하고, 리뷰와 병합으로 확정한다. 확정 뒤 변경은 별도 작업이다 | 계획 6.2 |
| 지시서 | 매니저가 쓰는 작업 정의 `brief.md`. 문제·목표·제약·수용 기준·추측 금지 항목·보고 방법을 담는다 | 계획 6.2·6.3 |
| 보고서 | 담당 Codex가 쓰는 결과 `report-rN.md` | 계획 6.3 |
| 리뷰 | 리뷰어가 쓰는 판정 `review-rN.md`. PASS / 수정 필요 / 판단 불가. 결함은 차단·주요·경미 | 계획 6.2·6.3 |
| 수정 전달 | 매니저가 쓰는 `fix-rN.md`. 고칠 결함과 실패 방식을 인용하고, 기각·보류한 것과 이유를 적는다. 고치는 방법은 적지 않는다 | 계획 6.2·6.3 |
| 조율 파일 | `D:\hbstudio-wt\coord\`의 `BOARD.md`와 `tasks\T###-slug\`. `coord` 브랜치에 있다. 작업 ID는 T001, T002, …이고 작업 브랜치는 `task/T###-slug`다 | 계획 6.2·6.3 |
| gate | 병합 전 검사 스크립트 `tools\gate.ps1`(첫 작업에서 Codex 개발자가 쓴다). MSVC 호스트 확인 → 형식 → clippy 경고 0 → 전체 테스트 → 라이선스·출처 → 허용 경로와 보호 경로 확인. 리뷰어와 매니저는 main의 것을 실행한다 | 계획 6.2 |
| worktree | 세션별 git 작업 폴더. `D:\hbstudio-wt\{dev-a, dev-b, review, coord}`. main은 `D:\hbstudio`(매니저 전용) | 계획 6.5 |
| herdr | 세션과 pane을 다루는 도구. 매니저가 Codex 세션에 한 줄 지시를 보내는 수단이다 | 계획 6.4 |
| 스파이크 | M0에서 시간을 정해 두고 하는 확인 작업 S1~S8 | 계획 7 |
| ACP / MCP | ACP = Studio와 AI 에이전트 사이의 프로토콜. MCP = hilbench와의 stdio 프로토콜. 에이전트에 MCP 서버를 넘기는 방식은 S7에서 확인한다 | 계획 2·5.1·7, 문서 04 §1 |
