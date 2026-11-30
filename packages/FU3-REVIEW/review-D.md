# FU3-REVIEW-D 검토 (렌즈 D: 문서와 코드)
- reviewed_commit: 76d88d55d4885b4a2b0b038840f943ff359ccf9b | base: 66de98ec3643a2cb5a395f34b236bf008c437ae1 | verdict: 수정 필요

> 주도 세션이 옮김: 검토 에이전트의 마지막 메시지 본문이다.

## 수행한 검증
- 범위: `git diff 66de98ec..76d88d55`에서 Markdown 49개를 읽었다. 대상은 설명서, 기능 사양서, 실행 구조, 코드 지도 넷, 이어받기 안내, 계약 문서 스물여섯, `ux.md`, 설계 목차와 10장, 뿌리 README 둘, `docs/process/` 셋, `tools/README.md`, `third-party/README.md`, `crates/hbs_ui/NOTICE.md`이다. 76d88d55는 b81cb876과 내용이 같은 병합이다(차이 없음).
- 원천 대조: FU3-DOC의 brief와 보고, FU3-TOOL·UI·PLAN·ENG(현재 판과 `7c326327` 첫 회차 판)·KIT·LIC의 「문서에 고칠 것」, BB2-FIX-FN·UI 보고, `FR/judgment.md`의 BB2·FU3 절(J73~J82), `BB2/judgment.md`, `FU3/common.md`를 읽었다. 항목마다 지금 문서에 반영됐는지 봤다.
- 이름 훑기: 범위에서 더해진 문서 줄(1,054줄)의 백틱 안 코드 이름 625개를 76d88d55 트리(`crates`, `tools`, `ops`, `third-party`)에서 `git grep -w -F`로 찾았다. 없는 14개는 13개가 「없앴다」고 적은 이름이고 하나는 gpui 타입이었다. 바뀐 문서 전체의 시험 꼴 이름 646개도 같은 방식으로 봤다. `crates/…rs`의 `이름` 꼴 쌍은 모두 그 파일에 있었다.
- 코드로 사실을 확인한 것:
  - 엔진 끝 코드: `engine_control.rs`의 `Ending`, `holds`, `Service::connected`(연결 요청 때부터), `ending_tests`.
  - 전송 글: `hbs_rpc/src/said.rs`, `hbs_assist/src/display.rs`와 `peer.rs`의 머리 글.
  - 창 글: `hbs_plan/src/words.rs`(`window`, `hatched`, `command_to_response`)와 그 시험의 손 글.
  - CSV: `scenario_csv`의 `Reason::Unmapped`·`label`, `csv_grid.rs`의 여덟 열.
  - 문제 패널: `hbs_view_problems/src/rows.rs`의 행·툴팁·아이콘.
  - 팩 관리자의 이유 글.
  - 키트 치수(`metrics.rs`, `TreeRowHeight`, `Icon::ALL` 48, SVG 48개).
  - `TAB_*`: 65, 66, 67.
  - 장면 행렬: 24×4 + 17×4 + 2×2 = 168.
  - 앱 폴더: 정책 `appFolder.notices` 열 개, `$notices`와 `_hbs_notices`, `build-app`의 FAILED 글, `third-party/README.md`(패키지 263, 본문 161, 빌린 것 14).
  - gate 함수 `Get-AppNotices`, `Get-ThirdParty`, `Test-ThirdParty`와 `cargo tree --locked --offline` 인자.
  - 적합성 기한: `LIMIT` 5 s, `deadline_ms: 4000`.
  - `hbs_driver_std` `load.rs`의 `unread`, `hbs_station`의 `SessionEnd::message_in`.
- 이어받기 안내:
  - 2.1·3.4절이 든 main 커밋 스무 개가 모두 `git log --first-parent 7edf2ef9`에 있다.
  - 3.4절 새 줄의 시험 이름 서른 개 남짓이 모두 적은 파일에 있다.
  - 2.2절의 수(90 = 자동 75, 소유자 확인 1, 소유자 확인 필요 9, 실장비 미검증 1, 그 밖 4)가 `requirements.md` 4장과 같다.
- 사진: 설명서 글이 가리키는 커밋된 사진 둘(`pack-manager.png`, `problems.png`)을 파일로 열어 글과 견줬다. 화면을 띄우거나 찍지 않았다.
- cargo, gate, 시험은 돌리지 않았다. git은 읽기 명령만 썼다.

## 수용 기준 대조
FU3-DOC brief 기준이다. 범위 안 다른 꾸러미의 문서 의무(BB2-FIX-FN brief의 「계약 문서와 설명서는 바뀐 동작에 맞춘다」)도 함께 봤다.
1. **D1 항목마다 고침 또는 이유.** 보고에 있다. 문서와 대조하니 하나 빼고 반영됐다. FU3-PLAN의 `scenario-csv.md` 39행은 덧붙임만 달렸다(D-F3).
2. **이어받기 안내의 기준 커밋, 2.1, 3.1, 3.4.** 목표대로다.
   - 3.4절의 줄마다 근거 위치가 있다.
   - 「닫힘(꾸러미 FU3-DOC)」 두 줄에 병합 커밋이 없다. 판정 J81의 2가 이미 다뤘으니 결함으로 세지 않는다.
3. **문서 안의 코드 이름이 트리에 있음.** 더한 줄에서는 맞다. 다만 같은 범위에서 FU3-PLAN이 더하고 FU3-KIT가 지운 시험 이름 하나가 고침 없이 남았다(D-F2).
4. **핵심 gate PASS.** 직접 돌리지 않았다. 보고의 gate 출력만 있다.
- **BB2-FIX-FN의 계약 문서 몫.** `hbs_control_mcp.md`, `hbs_view_packs.md`, `hbs_view_results.md`, `hbstudio.md`, `hbs_workspace.md`(`made`)는 맞췄다. 새 공개 표면 대부분은 계약 문서에 없다(D-F1). 설명서의 AI 사실 줄도 그대로다(D-F4).

## 결함
D-F1 [주요] BB2-FIX-FN이 더한 공개 표면이 계약 문서에 없다. `hbs_view_run.md`, `hbs_runs.md`의 골격은 낡았다.
- **어긴 요구.** `AGENTS.md` 10절(계약 문서와 골격은 코드의 표면), BB2-FIX-FN brief의 「계약 문서는 바뀐 동작에 맞춘다」, 렌즈 D의 「빠진 것」.
- **위치와 차이.**
  - `docs/interfaces/hbs_view_run.md` 227행 골격: `pub struct OperationStart { pub file, pub scope, pub debug, pub who, pub bench }`. 코드(`crates/hbs_view_run/src/lib.rs` 187~200행)에는 필수 필드 `pub selected: Arc<hbs_workspace::HeldPath>`가 있다. 234행 「조작의 시작」에는 `selected.is_file()`이 아니면 `프로젝트에 없는 파일`로 거부한다는 규칙이 없다(`launch.rs`).
  - `docs/interfaces/hbs_runs.md` 30행: `RunChoices`의 멤버 목록에 `selected_file: Option<Arc<Path>>`(`lib.rs` 197행, 엔진 넘김에 쓰는 물리 이름)가 없다. `RunResults::read_from`, `RunResults::test_id_lookup`, `ResultsError::message_with_paths`도 어느 문서에도 없다.
  - `docs/interfaces/hbs_files.md`: `HeldPath`(`held_path.rs`), `save_selected`, `read_limited_file`, `delete_on_close`가 2절에도 뒤의 절에도 없다. 코드 지도 io.md의 `save.rs`·`limits.rs` 행에도 없다.
  - `docs/interfaces/hbs_workspace.md`: `Documents::open_selected`, `save_selected`, `create_selected`, `selected_document`, `scenario_file::read_held`, `layer_reason_with_paths`가 없다. `HeldPath`는 FU3-UI의 다시 내보내기 줄에만 나온다.
  - `docs/interfaces/hbs_wire.md`: `operate::TestListPage`가 없다. 큰 단독 항목의 `truncated`·`<필드>_count`를 짓는 `operate/fact_page.rs`의 규칙도 없다. 계약 59 7절에만 있다.
- **실패 방식.** 계약 문서의 골격으로 `OperationStart`를 짓거나 `RunChoices`를 읽으면 필드가 맞지 않는다. 핸들로 묶는 문서 열기·저장·만들기, 실행 입력의 핸들 유지, 롤백의 삭제 예약을 계약에서 찾는 사람은 그 표면이 없다고 읽는다. 기대는 공개 항목과 그 규칙이 그 크레이트의 계약 문서에 있는 것이다.

D-F2 [경미] `hbs_view_steps.md`가 없는 시험과 지난 화면 글을 지금 것으로 적고, `hbs_view_diagram.md`의 라벨 목록도 일부가 빠졌다.
- **어긴 요구.** FU3-DOC 수용 기준 3(문서의 코드 이름이 트리에 있음), 렌즈 D의 「낡은 줄」.
- **위치와 차이.**
  - `docs/interfaces/hbs_view_steps.md` 51행(2절, FU3-PLAN이 더함)이 시험 「`src/rows.rs`의 `the_plan_s_words_are_the_workspace_s_words`(계획의 낱말과 `hbs_workspace`의 글이 같다)」를 든다. 그 시험은 76d88d55 트리 어디에도 없다. FU3-KIT가 `hbs_workspace`의 계획 낱말과 함께 거뒀다고 `hbs_plan.md` 「계획의 낱말」이 적는다.
  - 같은 파일 105행(3.1 창 레인)의 새 화면 라벨이 `빗금: 지령부터 응답까지` / `Hatched: command to response`이다. 코드(`lanes.rs` → `hbs_plan::words::hatched`)가 보이는 글은 `빗금: 지령부터 응답까지, 모름(장비 동작)` / `Hatched: Command to response, Unknown (device action)`이다(`lanes.rs` 236·243행의 손 글).
  - `docs/interfaces/hbs_view_diagram.md`의 새 화면 라벨 줄도 `빗금: 지령부터 응답까지` / `Hatched: Command to response`로 끝의 `, 모름(장비 동작)`이 빠졌다. 바로 위 `axis_caption` 줄은 전문이다.
- **실패 방식.** 그 지킴 시험을 찾으면 없다. 화면 글을 문서로 맞추면 다르다. 기대는 지금 시험과 글을 적거나 「뒤에 바뀜」을 다는 것이다.

D-F3 [경미] `docs/interfaces/scenario-csv.md` 「계획과 변환」 절 39행의 괄호 「대응 없는 명령은 꼴과 상관없이 풀리지 않음이다」가 고침 없이 남았다.
- **어긴 요구.** FU3-PLAN 보고의 「문서에 고칠 것」(39행: 대응 없는 줄의 이유는 `Unmapped`), 판정 J47.
- **실패 방식.**
  - 관찰: `.hbt`를 CSV로 바꿀 때 팩이 CSV 꼴을 선언하지 않은 줄은 코드에서 `Reason::Unmapped`(`대응 없음`)다(`reverse.rs`, `values.rs` 182행). 그런데 그 문장은 지금 시제로 「풀리지 않음」이라 말한다. 「뒤에 바뀜」은 다음 문장의 대표 이유 목록에만 붙었다.
  - 기대: 그 괄호가 방향마다의 지금 이유와 같다.

D-F4 [경미] 설명서의 AI 조작 줄이 BB2-FIX-FN 뒤의 계약 59와 다르다.
- **위치.** `docs/manual/README.md` 4201행(AI 조작 절). 이 범위에서 고치지 않았다.
- **어긴 요구.** BB2 판정 FN-F1(계약 59 3절·7절: 가림은 앱이 지은 사실에만 쓴다), `hbs_control_mcp.md` 7절, 기능 사양서 1207행 부근(「앱이 지은 성공 사실은 외부 자리를 역할로 … 프로젝트 내용은 그대로」).
- **실패 방식.**
  - 관찰: 설명서는 「에이전트에게 가는 결과는 화면이 보이는 것과 같은 사실」이고 「프로젝트 밖의 절대 경로는 싣지 않습니다」라고 무조건으로 말한다. 그러나 지금은 두 군데서 다르다.
    - `list_packs`의 팩 자리 문제는 화면(경로와 원인)과 달리 역할 이름으로 간다(`registry_problem_fact_in`).
    - 프로젝트에서 읽은 제목, 원문 줄, 사용자가 쓴 값은 경로처럼 생겼어도 그대로 간다.
  - 기대: 설명서가 계약과 기능 사양서의 범위를 같은 조건으로 적는다.

D-F5 [경미] Codex 세션 예외의 목록이 설계 목차 D3와 어긋난다.
- **위치.** `docs/process/lead.md` 1장 표 9행과 `CLAUDE.md`의 「없어진 것」 항목. 둘 다 이 범위에서 고치지 않았다.
- **어긴 요구.** 렌즈 D의 「서로 어긋나는 문서」.
- **실패 방식.**
  - 관찰: 두 문서는 소유자 지시로 구현한 Codex 세션의 예외를 S3-X, S47-X, UIX(「Codex 세션 하나」)로만 든다. FU3-DOC이 고친 `docs/design/README.md` D3는 그 밖에 둘을 더 사실로 적는다.
    - UIX-B는 소유자가 더 연 둘째 Codex 세션이다.
    - BB2 검토와 그 고침 BB2-FIX도 같은 두 Codex 세션이 했다.
  - 기대: 주도 세션의 절차와 첫 안내가 같은 예외를 든다.

D-F6 [경미] 문서 목차에 새 문서 `third-party/README.md`가 없다.
- **위치.** `docs/README.md`, `docs/README.ko.md`의 「Outside `docs/`」 표.
- **어긴 요구.** FU3-DOC brief D6(새 문서나 폴더가 생겼다면 목차).
- **실패 방식.**
  - 관찰: 그 표는 `docs/` 밖의 Markdown 문서와 「Third-party sources and licenses」(`NOTICE.md` 둘)를 든다. 그런데 FU3-LIC가 더한 `third-party/README.md`(링크되는 외부 패키지 263개의 라이선스 목록)는 없다. 보고는 「새 문서가 없어 그대로」라 했다.
  - 기대: 목차에서 그 문서에 닿는다.

D-F7 [경미] 기능 사양서의 두 줄이 그 근거와 다르다.
- **어긴 요구.** 렌즈 D의 「문서가 말하는 동작」.
- **위치와 실패 방식.**
  - `docs/spec/functional-spec.md` 4.2절 FS-PCK-5: 더한 문장(적합성 기한 5 s·4 s가 부하에서 실패할 수 있음, J78)의 「확인한 자리」 칸이 「설명서」다. 설명서에는 그 한계가 없다(「부하」도 기한도 적합성 절에 없다). 사용자의 `hbs pack test`에도 같은 제품 기한이 걸린다. 기대는 칸이 실제 근거를 가리키거나 설명서가 그 한계를 적는 것이다.
  - 같은 파일 1.14절 1358행: 「트리의 펼침표와 행 아이콘은 흐린 색의 0.85 rem」이라 둘 다 흐린 색처럼 읽힌다. 코드(`hbs_ui/src/tree.rs` 1005~1013행)와 `hbs_ui.md`·코드 지도 app.md에서 흐린 색(`icon.muted`)은 펼침표뿐이고, 행 아이콘의 색은 원천의 `row_icon_color`다.

## 계약의 문제
- 이미 판정되어 결함으로 세지 않은 것(독립 리뷰 뒤 수정 회차의 몫):
  - J81의 1: 프로젝트 범위 층 요약의 `· 현재`. `project_rows.rs`의 `layer_text`, 설명서 1488행 부근, 코드 지도의 `project_rows.rs` 행이 지금 코드대로 `현재`를 싣는다고 적는다.
  - J81의 2: 3.4절의 FU3-DOC 병합 커밋.
  - J80의 2: Timeline 역할 이름의 크기.
- 범위 밖(이 범위가 손대지 않은 줄)에서 본 낡은 시험 이름. 이번에 세지 않았다:
  - `hbstudio.md` 1072행의 `tests/fx_ai/place.rs` 두 시험 이름. 지금은 `the_right_dock_switches_to_conversation_beside_the_center_review`, `a_layout_saved_with_the_conversation_in_the_auxiliary_dock_opens_it_there`다.
  - `hbs_cli.md` 1099·1532·1536·1498행, `hbs_plan.md` 210·1048행, `hbs_engine.md` 1100행, `hbs_rpc.md` 734행의 이름 몇. 트리에 없다.

## 확인하지 못한 것
- cargo, gate(`links` 단계 포함), 시험을 돌리지 않았다. 문서가 드는 시험이 통과하는지는 보지 않았다.
- `third-party/README.md`의 263행과 본문 161개가 `cargo tree --offline`의 답과 같은지는 오프라인 cargo를 돌리지 않아 보지 않았다(렌즈 C와 gate의 몫).
- 이어받기 안내의 「gpui `scheduler`의 `TestScheduler::park` 15 s」는 고정한 Zed 커밋의 소스를 열지 않아 확인하지 않았다.
- 설명서 사진과 BB2-FIX-UI·FU3 뒤 화면의 어긋남은 장면 창을 찍지 않아 보지 않았다(렌즈 B). 커밋된 사진은 둘만 열었다.
- 범위가 손대지 않은 설명서와 계약 문서 절은 줄마다 코드와 대조하지 않았다. 바뀐 동작(엔진 끝 코드, 창 글, CSV 이유, 전송 글, AI 경로 규칙)에 닿는 낡은 줄을 낱말로 찾았을 뿐이다.
- 조율 가지의 `BOARD.md`, `owner-checks.md`의 지금 상태는 J81의 3 뒤의 것이라 대조하지 않았다.
- 판정 J82(76d88d55 뒤의 전체 gate)는 검토할 커밋 뒤의 일이라 문서 반영을 보지 않았다.

REVIEW FU3-REVIEW-D 76d88d55d4885b4a2b0b038840f943ff359ccf9b verdict=수정 필요
