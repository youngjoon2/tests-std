# FU3-UI 나머지 화면의 끝과 모델 쪽 시험 (구현 에이전트, g2)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\FU3\common.md`를 끝까지 읽는다. 원천, 하지 않는 것, 보고, GUI 실물 확인이 거기 있다.
- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/FU3-UI`, base main `b93b2d44f4ee6336de3b501f5992fcabe14b56dd`.
- **범위.** `scope.txt`다. 키트, 셸, FU3-PLAN이 맡지 않은 뷰, 조립 `hbstudio`(장면 도구 포함), 모델 `hbs_runs`·`hbs_assist`·`hbs_workspace`, `hbs_files`의 프로필 사슬 읽기.
  - 단계, 다이어그램, 원문·CSV 뷰와 `hbs_plan`은 FU3-PLAN의 범위다.

## 문제와 목표

번호는 보고의 「변경 요약」에서 그대로 쓴다.

1. **U1 견본과의 경미한 차이(`packages/UIX/owner-check.md` 3절, 이 꾸러미의 화면 몫).**
   - 트리와 패널:
     - 펼침표가 본문 색이고 견본보다 크다. 행 아이콘이 14 px다(견본 12).
     - 구역 제목과 (i)의 사이가 좁다.
     - 벤치 패널과 Command 패널의 안쪽 여백이 다르다.
     - DUT 폼의 긴 키가 잘린다(전체는 툴팁).
     - 환영 화면의 왼쪽과 오른쪽 빈 상태 글의 꼴이 다르다.
   - 검토와 팩:
     - 검토의 조각 머리가 본문 크기다. 비교 줄이 색 글자다(견본은 줄 바탕색).
     - 팩 관리자 Drivers·Types 행이 10 px 왼쪽이다.
     - 툴바의 `Packs`가 테에 붙는다.
   - 아래 패널:
     - 모니터의 `Manual`이 표 글보다 3~4 px 왼쪽이다.
     - 4단계 확대에서 결과 행의 DUT 이름이 먼저 잘린다.
     - 여러 프로필 실행의 DUT 행 키 칸이 Run 구역과 다르다.
     - 결과 이력 행 앞에 빈 펼침 칸이 남아 시각이 26 px에서 시작한다(G7②, 키트 Tree에 선택지가 필요할 수 있다).
   - 권한 카드: 글 줄과 단추 줄 사이가 좁다.
   - 확대 장면: 한국어와 One Light의 +4가 장면 목록에 없다(영어 One Dark만). 장면 도구가 찍게 한다.
   - 견본과 다르게 두는 편이 맞으면(요구, 결정, 정직성 때문에) 고치지 않고 까닭을 적는다. 차이마다 견본 6판의 해당 부분을 근거로 든다.
2. **U2 낡은 결과의 구분과 꺼진 단추의 이유(BOARD 경미 후보 ⑤).**
   - 설명서 「문제」 절의 행 글 표에는 신선도 낱말(`현재`, `낡음`)이 있다. 화면의 행에는 그 낱말이 없다.
   - 목표:
     - 분석이 낡은 결과가 화면에서 낡은 것으로 구분되는지 코드와 시험으로 확인한다(정직성 3). 구분이 없으면 고친다.
     - 화면과 설명서 가운데 어느 쪽이 맞는지 보고의 「문서에 고칠 것」에 적는다.
   - 팩 관리자의 꺼진 단추 둘에 이유 줄이 하나다. 꺼진 동작마다 자기 이유가 보인다(`ux.md` 0절의 「쓸 수 없는 동작은 이유와 함께」).
3. **U3 장면 도구의 결정성(BOARD ⑪).**
   - 장면 `uc03-project`의 중앙 원문 첫 가시 줄이 찍는 순간에 따라 1이나 7이다(중단점 줄로 내리는 스크롤).
   - 같은 장면을 다시 찍으면 같은 그림이 나와야 한다.
4. **U4 부하에 민감한 시험(BOARD ②, handover 3.4 「FU-GA 남은 것 3」).**
   - `hbs_runs`의 `runs::fx_ask3::a_limit_reached_while_a_refused_answer_was_on_its_way_sends_timeout`: 바쁠 때 심장박동이 앞서 보낸 사람의 답을 앞질러 대본과 순서가 어긋난 적이 있다(main 사본 gate에서 한 번).
   - `hbs_assist/tests/operate.rs`의 인사, 거부, `busy` 시험: 시험 스레드에서 막히는 파이프 읽기를 쓴다. 감독기(`hbs_testkit::supervise`)는 dev 의존에 있다.
   - 목표: 이 시험들이 사건(EOF, 종료, 거부, 받은 줄)으로 촉발되고 실시간 기한에 기대지 않는다(`AGENTS.md` 12절). 막히면 감독기가 끊는다.
5. **U5 작은 글과 거두기.**
   - handover 3.4 「FU-GA 남은 것 4」: `crates/hbs_view_settings/src/text.rs`의 `fault_text_in` 문서 주석이 이유 하나(`SettingFault::UnknownLanguage`)를 빠뜨린다.
   - BOARD ⑧: `docs/interfaces/hbstudio.md`가 실행 파일 판정을 `Path::is_file`로 적는다. 코드는 열린 핸들의 검사다. 계약 글을 코드에 맞춘다.
   - handover 3.4 「FU-LIM 요청 2」: `hbs_files`의 `read_profile_chain_in`은 `read_profile_chain`과 같은 답이다. 부르는 곳(조립, 시험)을 하나로 모으고 남는 것을 거둔다. 공개 표면이 바뀌면 그 계약 문서도 고친다.

## 필독

- `D:\hbstudio-wt\g2\AGENTS.md` 전체.
- `docs/spec/ux.md` 0·3·7~11절, 설계 10장, ADR 0053(확정 견본), ADR 0054.
- 계약: `docs/interfaces/hbs_ui.md`, `hbs_shell.md`, 범위 안 뷰의 `hbs_view_*.md`, `hbstudio.md`, `hbs_runs.md`, `hbs_assist.md`, `hbs_workspace.md`, `hbs_files.md`, `hbs_testkit.md`.
- 조율 가지: `packages/UIX/owner-check.md`, `packages/UIX/report.md`(G7②의 메모), `packages/BB2-FIX-UI/report.md`.

## 수용 기준

1. U1의 차이마다 고침 또는 이의(근거)가 보고에 있다.
   - 치수로 말할 수 있는 고침(여백, 크기, 정렬, 잘림)은 창 없는 시험이 잡는다. 그 시험은 고치기 전에는 실패하고 고친 뒤에는 통과한다.
   - 색과 모양은 장면 그림으로 보인다.
2. 확대 장면이 두 언어·두 테마로 찍힌다. 갤러리에 있다.
3. 분석이 낡은 결과가 화면에서 구분되는지 보는 시험이 있다. 팩 관리자의 꺼진 동작마다 자기 이유가 보이는 시험이 있다.
4. `uc03-project` 장면을 두 번 찍으면 같은 그림이다(보고에 두 그림의 SHA-256).
5. U4의 시험들이 실시간 기한 없이 사건으로 결정된다. 감독기 아래에서 돈다. 시험 이름과 무엇을 기다리는지 보고에 적는다.
6. U5의 셋이 끝났다. `read_profile_chain_in`을 부르는 곳이 없다.
7. 핵심 gate PASS(기본 설정, 시험 환경을 바꾸지 않음).

## 추측 금지

- 견본에 없는 화면 상태의 모양은 짓지 않는다. 견본과 `ux.md`가 정하지 않은 것은 지금대로 두고 보고한다.
- 상태 낱말은 `ux.md` 3절의 고정 어휘만 쓴다. `ux.md`는 FU3-PLAN의 범위다. 새 낱말이 필요하면 고치지 말고 「리드에게 요청」에 적는다.

## GUI 실물 확인

공통 `common.md`의 같은 이름의 절대로 허락한다. 이 worktree는 `D:\hbstudio-wt\g2`다.

## 보고

공통의 「보고」대로. 마지막 줄은 `REPORT FU3-UI <커밋> gate=PASS|FAIL`.
