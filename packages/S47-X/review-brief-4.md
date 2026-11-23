# S47-X 4단계 검토의 초점 (단계 검토, ADR 0035 결정 5)

- 검토할 범위: `git diff 29eac2d3bc7d07259f0007edebd0d85efb1da45b...68246e70850c2c8b4bf8505e8f5c47a7b4d2d830`(S3-BF 끝 → S4-END). 앞 끝은 main에 이미 병합되었다.
- 읽을 것: `brief.md`, `scope.txt`, `plan-4.md`, `report-4.md`(이 폴더), 판정 `D:\hbstudio-wt\coord\packages\S3-C\decisions.md` 64·73~75절, 설계 16장 4절(끝 조건, 기능, 사용 사례, 구현 계획, 넘겨받은 일, 장비 없는 검증), 12장 4단계, `docs/spec/requirements.md`의 ACC-4.x, `docs/interfaces/safety-gate.md`, 그 렌즈가 보는 크레이트의 계약 문서.
- 형식과 판정의 규칙은 `AGENTS.md` 9절이다. 결함에는 실패 방식을 적고 고치는 방법은 쓰지 않는다. 새 시험마다 그것이 잡는 변이를 이름 붙일 수 없으면 결함이다.
- 아무 파일도 고치지 않는다. cargo는 돌리지 않는다. 실제 장비, 포트, GUI를 열지 않는다.

## 렌즈

| 렌즈 | 보는 것 | 파일 |
|---|---|---|
| A 엔진·안전 | 벤치 세션의 수명, 무장과 무장 해제, "안전 상태로" 요청의 길(취소, 정리 건너뜀, 안전 순서는 건너뛰지 않음, 무장 풀림), 무인 실행 허가 발급(사람의 동작으로만, 만료, 벤치·DUT·장비 신원 묶음, 전원 역할의 워치독), 역할별 끝점과 채널, 유휴 기한, 사전 점검이 모든 역할의 배선을 요구함, `supply.on` 전의 설정값 되읽기, 끝 상태와 종료 코드. fail-open, 삼킨 오류, 재시도, 기본값 채우기 | `crates/hbs_engine`, `hbs_link`, `hbs_cli`, `hbs_adapter`, `hbs_machine_store`, `hbs_engine_client`, 그 시험 |
| B 장비에 가는 바이트 | 시리얼 설정 전체, 제어선, HID 보고서(ID, 길이, 방향, 부분 IO), SLCAN, 템플릿 묶음과 기술 파일, 탐색이 장비를 열지 않음, Win32 층의 "미검증" 표시, 검증 수준이 "자기 시뮬레이션과 일치"를 넘지 않음, 손 벡터가 시험 대상의 출력이 아님, 시험이 실제 포트·HID·DLL을 열지 않음, 벤더 근거 | `crates/hbs_transport`, `hbs_driver_std`, `hbs_bench`, `templates/`, `packs/`, `conformance/`, `hbs_link/src/conformance` |
| C 프로토콜 | 묶음 C의 4단계 추가 멤버(탐색, 벤치 제어, 안전 요청, 세션·선택·허가·유휴 관찰)와 동결 기록, 기존 바이트 보존, 손으로 쓴 기준 대화록, 전송 필드 이름이 `hbs_wire`에만 있음, 모르는 필드와 판의 처리 | `crates/hbs_wire`, `hbs_engine_client`, `hbs_rpc`, `fixtures/s4/control`, `docs/interfaces/hbs_wire.md` 29~31절 |
| D 화면과 모델 | ACC-4.1, 4.2, 4.5의 자동 몫: 무장 대화상자의 내용(설계 7·10장 목록, 기본 단추 취소, 소프트웨어는 비상 정지가 아니라는 말), 무장 안 됨에서 전원 컨트롤이 꺼짐, `Ctrl+Shift+F12`가 모든 창·모달·글자 칸에서 같은 안전 요청 하나에 닿음, OS 대화상자 한계의 표시, 실장비가 연결된 창의 닫기 물음, 벤치 패널·쪽·설정 흐름·DUT 쪽, 환영 쪽 예제가 끝까지 시뮬레이션으로 표시됨, DUT·벤치를 바꾸면 낡음. 정직성 낱말(ux 3절의 고정 어휘), 없는 값을 0이나 통과로 보임, render 안의 일, 스냅샷 비용, 가상화, 유휴 폴링, 계층(뷰는 ui·모델·순수 크레이트에만) | `crates/hbs_station`, `hbs_runs`, `hbs_view_bench`, `hbs_view_dut`, `hbs_view_welcome`, `hbs_shell`, `hbs_ui`, `hbs_workspace`, `hbstudio` |
| E 결함 장치 | 4단계가 더한 동작 위치의 결함 장치와 쌍둥이 결함 모드, 관문 목록 `safety-gate.md`의 새 행이 시험으로 닫히는가. 결함이 계약 글대로인가(엔진 내부에 맞춰 고르거나 줄이지 않았나), 각 칸이 보낸 호출 수·재전송·끝 상태·채널별 확인·기록 원인을 단언하는가. **이 렌즈는 `crates/hbs_engine/src`와 `crates/hbs_link/src`를 읽지 않는다.** 계약 글과 결함 장치, 관문 시험만 대조한다 | `crates/hbs_testkit`, `hbs_sim`, `hbs_simhost`, 관문 시험(`hbs_engine/tests`, `hbs_cli/tests`), `docs/interfaces/safety-gate.md`, `hbs_testkit.md`, `hbs_sim.md` |

모든 렌즈가 함께 본다: 범위(`scope.txt`), private 값, `AGENTS.md` 3·4절, 계약 문서가 코드와 맞는가, 계획(`plan-4.md`)과 보고가 말한 것이 코드에 있는가.
