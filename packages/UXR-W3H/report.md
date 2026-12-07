# UXR-W3H 보고 (주도 세션이 마지막 메시지에서 줄여 옮김)
- rev: 24 | package: UXR-W3H | status: done | commit: d8b8f8d934ccb46612141bebcdd462d1c4a564a8 | gate: PASS

- 1 걸음 장비 타입 → 드라이버 → 역할과 한계 → 이 PC 값 → 쓸 파일. 드라이버가 없으면 이유, 그 타입을 선언한 실린 템플릿 행과 [프로젝트에 두기], 다음 할 일, [허용…]. 레지스트리가 바뀌어도 그 걸음에 남음.
- 2 `BenchSetup::compose`가 DUT 프로필·공용 층(`schema = 2`)·로컬 층(주소, 적었을 때만 `expect`), 엔진 판독기로 다시 읽어 층 확인. 편집안 `SetupPlan`(경로, 새·고침, 글, 줄 비교), `SetupWrite`는 편집안 그대로(지금 글이 앞 글과 같고 저장 안 된 편집이 없을 때만). `.gitignore` 경고, 마법사는 `.gitignore`를 쓰지 않음. 「이 PC」 주소 콤보박스(마지막 탐색 답이 후보).
- 3 `BenchAddition::plan`(범위 패치, 판 1이면 `schema` 값만 2로, 있는 장비·배선 역할 거부, 장비 하나), `벤치: 장비 더하기…`, 닫기 물음 `hbstudio.setup.close`([취소] 처음).
- 4 엔진 `pack.manage` `template`: `PackOperation::Template`, 손 기준 `fixtures/s16/control/pack-flow.transcript`, `Files::place_in_project`(설치와 같은 검사, 덮지 않음, 실패하면 정리), 호스트가 받은 경로를 믿지 않고 이 설치의 `templates\` 바로 아래인지 봄, 프로젝트 필수, 신뢰 기록 쓰지 않음. 팩 관리자 `place_template`, `allow_folder`(검사 뒤 id 칸, 기존 두 확인 그대로). `wire-fields.txt`·`wire-keys.txt`는 바꾸지 않음.
- 5 `hbstudio.bench.add_device`(자유), `hbs_keymap.md` 12.9.
- 6 계약 문서 열하나, `fixtures/README.md`.
- 시험: ACC-7.40~7.42 문장마다(보고 원문), 안전(공용 층에 주소·시리얼 없음, 허용 두 확인, 덮지 않음, 마법사 뒤 스테이션 상대에 요청 없음, 엔진에 간 것은 `template`·검사·사람이 확인한 `enable`뿐), 전송 `a_template_placed_in_the_project_crosses_with_its_bytes`.
- 설계: 셸 겹침 층이 하나라 마법사를 내렸다가 다시 보임, 끝 화면 단추가 마법사를 닫음(저장만으로는 아무것도 고르지 않음), 줄 비교는 Myers(상한 넘으면 전체 바꿈).
- 남은 것: 벤치 쪽 [장비 더하기] 단추 없음, [허용]이 검사를 먼저 도는 팩 관리자 몫은 묶음 O, 그림 없음.
- 요청: 새 글(`Values of this PC`, `Files to write`, 닫기 물음 영어), 셸 겹침 층 계약, 벤치 쪽 단추와 꺼진 명령의 다음 동작, 소유자 확인.
- 문서에 고칠 것: `ux.md` 2.1·2.3, ACC-7.40~7.42, 용어집, 기능 사양서(FS-DUT-7·11, 1479행), 코드 지도(새 파일들, `app.md` 1094행), 설명서, `hbs_machine_store.md`, 설계 10장.

REPORT UXR-W3H d8b8f8d934ccb46612141bebcdd462d1c4a564a8 gate=PASS

## 수정 회차 1 (주도 세션이 옮김)

- 끝 57bf06f0. F1: 마법사가 고른 벤치를 쥐고(`set_chosen_bench`) 저장한 벤치가 아니면 [사전 점검 시작]은 `쓸 수 없음(저장한 벤치를 고르지 않음)`, 다음 동작 [벤치로 고르기], 조립도 사건을 다시 확인. F2: `change_dut_and_bench`로 한 번의 확인. F3: 템플릿 요청 한 번에 하나(`요청 응답 대기 중`). F4: 기다리는 마법사가 있으면 다른 갈래를 열지 않고 그것을 다시 보임. 시험: 앱 `the_end_screen_checks_only_the_saved_bench_and_a_waiting_wizard_is_kept` 등. 핵심 gate PASS.
