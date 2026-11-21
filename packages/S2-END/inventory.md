# S2-END 목록: 2단계 결정 기록이 단계 끝과 3단계로 보낸 일

이 파일은 2단계 결정 기록이 단계 끝(문서 손질, 단계 전체 검토, 소유자 화면 확인표 1차, 주도 세션의 일)과 3단계로 보낸 일의 목록이다. 근거: `packages\S2-C\decisions.md` 1~48절과 그 뒤 문단, `packages\S2-CG\decisions.md` 1~31절, `BOARD.md`의 "후속 후보" 문단과 3단계 목록, `packages\S2-C\plan.md` 7.2절(S2-CX 행과 표 뒤 글머리)과 11절 L-7~L-10(함께 11절 L-8, L-13과 10절의 OD-36·OD-56·OD-59·OD-44·OD-62). 계약 32~36이 3단계 계약인 것은 `docs\architecture\interfaces.md` 3.4절이다. 3절의 "ux.md 12에 있음/없음"은 main `7779a3b`의 `docs\spec\ux.md` 12절 목록과 견준 것이고, "main에 그대로"는 같은 커밋에서 읽은 것이다(2026-11-21).

표기: 출처는 `S2-C 결정 N절의 M`, `S2-CG 결정 N절의 M`, `plan <절>`. 뒤 결정이 답했거나 한 것은 (닫힘: …), 다른 꾸러미로 넘긴 것은 (옮김: …).

## 1. 단계 끝 문서 손질

### 설계 문서 (L-1 가운데 S2-D1이 싣지 않은 것. 그때까지는 계약 문서가 기준)
- 설계 3장: `console`과 `can`의 안전 동사, 아무것도 보내지 않는 위치의 끝 상태 — S2-C 결정 7절
- 설계 3장과 14장의 타입 발췌 — S2-C 결정 23절(d2 6)
- 설계 4장: 매니페스트의 꼴, `program` 구분자, 2단계에 매니페스트 `[[unit]]` 없음, 검증되지 않은 제품 팩 상태, 메시지 스케치 — S2-C 결정 7절
- 설계 5장: 심각도 `hint` — S2-C 결정 7절
- 설계 6.9: 말뭉치의 자리를 파일(`hbs_script.md` 27.4)에 맞춤 — S2-C 결정 7절, 9절 행 b의 4
- 설계 6.9: 새 종류 이름 — S2-C 결정 9절 행 b의 10
- 설계 6.9: 목록과 `(12행)`을 말뭉치(`(6행)`)에 맞춤. 설계 밖의 말뭉치 줄 넷(`boot.hbt` 6 `role-undeclared`, `left-held`의 `boot.hbt` 11·15와 `cycle.hbt` 8) — S2-C 결정 31절의 2
- 설계 7장: `sim.advance`의 이른 멈춤, `safe_order`에서 빠진 역할 — S2-C 결정 7절
- 설계 10장 31행: 참고서 절의 때 — S2-C 결정 7절 (닫힘: S2-D2가 설계 10장의 참고서 목록을 고쳤고 S2-CG 결정 18절이 남긴 목록에 없음)
- 설계 11장 11행: "임의 깊이" → `MAX_DEPTH`까지 — S2-C 결정 7절, 9절 행 b의 10
- 설계 14장: 타입 발췌의 그룹과 사건, `hbstudio.toml`, `[role.<r>.limits]`, 이미지 표, `value`와 `as` — S2-C 결정 7절
- 설계 14장: 행 d1이 쓴 `ecu_a.dut.toml`·`ecu_b.dut.toml`(`dut-value-missing`이 나오게)과 다른 줄 — S2-C 결정 9절 행 b의 5
- 설계 14장의 줄과 `hbstudio.toml` 예 — S2-C 결정 23절(d1 1)
- 설계 14장의 모델 — S2-C 결정 23절(e1 9)
- 설계 14장을 고치는 손질은 그 블록을 견주는 `hbs_bench` 시험(`tests/example`, `tests/ecu_a_model`)도 고친다. 범위에 넣는다 — S2-C 결정 24절 계약 문제 2

### 접점 등록부와 요구
- `interfaces.md` 3.3, 3.5: 참고서 절의 때를 말하는 문장 — S2-C 결정 7절, S2-CG 결정 18절
- `interfaces.md` 4.3: 계약 28의 키트 보장 — S2-CG 결정 18절
- `requirements.md` 대응표의 S2 행 — S2-C 결정 7절 (4절 L-10과 같이)

### 계약 설명 문서
- `hbs_script.md` 12~15의 기록 문장(`Unsupported`, 계약 15의 `not-supported-yet`) — S2-C 결정 19절
- `hbs_script.md` 20: 읽기 95(`window-not-attached`의 "윗줄"은 그 줄의 머리)를 옮겨 적음 — S2-C 결정 43절
- `hbs_files.md` 21 규칙 (c)의 "파일이 줄바꿈 없이 끝난다"를 "그 줄과 그 앞의 줄바꿈 하나를 지운다"로 — S2-C 결정 32절의 4
- `hbs_catalog.md` 16.1: 필드 없는 모델 조건은 읽기와 같은 이름의 필드를 읽는다(`hbs_sim.md` 4.3)에 맞춤 — S2-C 결정 33절의 3
- `hbs_bench.md` 5.3의 `twin_forms` 문장 — S2-C 결정 33절의 4
- `hbs_catalog.md` 18의 `hbs_sim` 행과 22 행 20(`SimError::NotInThisStage`) — S2-C 결정 33절의 4
- `hbs_record.md` 11(j1 8) — S2-C 결정 34절의 12
- `hbs_cli.md` 8.4 끝의 `Fold(NotInThisStage)` 글머리 — S2-C 결정 41절의 4 (옮김: S2-C 결정 46절의 6, S2-N16b가 `CliError::NotInThisStage`와 함께. 47절의 9도 8.4, 20.11, 21.7을 S2-N16b로)
- `hbs_workspace.md` 27.18의 6 — S2-CG 결정 23절의 3

### `ux.md` (소유자가 본 뒤 적는 것 포함)
- Zed와 다른 점: 2단계 키 표 여섯 가운데 hbstudio가 받지 않는 Zed 키(`ctrl-shift-o`, `ctrl-shift-b`, `ctrl-shift-e`, `ctrl-shift-m`, `ctrl-r` 등) — S2-CG 결정 18절
- Zed와 다른 점: 모달 outline(참고서 14.1)을 주지 않음 — S2-CG 결정 18절
- Zed와 다른 점: 프로젝트 패널의 기본 자리(참고서 15.1은 `right`, `ux.md` 1은 탐색을 왼쪽에)를 문서 사이트로 확인하고 적음 — S2-CG 결정 18절
- `ux.md` 4.8: 이름 꼴이 없는 TOML 파일, 팩이 `NotNamed`인 완성 항목 — S2-CG 결정 27절의 9
- S2-CGc2의 [출발점] 글과 값(9.9의 글, `QUICK_FIX_TITLES`, `Unresolved`의 꼴, 층 이름 셋, `팩: 알 수 없음`, 명령과 패널 id, 2부 알림 수준)을 소유자가 본 뒤 `ux.md`에 — S2-CG 결정 29절의 1, 31절의 3
- `ux.md` 4.8과 3: 진단 띠의 자리(뷰 맨 위), 띠 항목의 [출발점] 아이콘과 색조, 0인 수의 `Hint` 색조, 개요의 `낡음`·`쓸 수 없음` 라벨을 소유자가 본 뒤 — S2-CG 결정 30절의 1
- 편집기 명령 거절의 수준 전부를 소유자 확인 뒤 맞춤 — S2-CG 결정 31절의 2

### 코드와 시험의 정리
- `crates/hbs_text/tests/line_move/mod.rs` 276~278의 낡은 doc 주석("where number 8 names no case"), 또는 다음 `hbs_text` 꾸러미 — S2-C 결정 17절 (main에 그대로. 그 뒤 `hbs_text`를 고친 꾸러미 없음)
- S2-N2 검토의 경미 셋: F1 서빙 쪽 프로세스 시험이 둘째 답 뒤 사건 하나만 받아 그 답을 앞지르는 알림을 못 잡음, F2 `server.rs`의 시험 대역 `Recorded`/`Broken`이 `rpc.rs`의 것과 중복, F3 흐름 보내기 차선이 찼을 때 `request_in(Lane::Flow)`의 거절 차례 시험 없음. 또는 다음 `hbs_rpc` 꾸러미 — S2-C 결정 18절 (그 뒤 `hbs_rpc`를 고친 꾸러미 없음)
- `hbs_record/src/fixtures/results_b.rs` 1~5의 낡은 모듈 주석 — S2-C 결정 41절의 4 (main에 그대로)
- 1단계 시험 `weightless_lines_give_no_verdict_and_no_check`의 이름(이제 평가 안 됨 판정을 기대) — S2-C 결정 41절의 4 (main에 그대로)
- 1단계 계획 fixture 다섯과 그 `runnable_…`: 읽는 시험이 없어지면 거둠 — S2-C 결정 42절(S2-N9b의 4)
- `hbs_view_explorer/tests/support`의 `keys`에 붙은 `allow(dead_code)` — S2-CG 결정 23절의 3, 29절의 5 (main에 그대로)

## 2. 단계 전체 검토가 다시 볼 것
- 저장 구현 둘(`hbs_cli/src/save.rs`, `hbs_workspace/src/disk.rs`의 `write_replacing`)을 `hbs_files`의 함수 하나로 합치는 것(두 크레이트의 계약 변경). 둘 다 비교 단계로 시작하고, 기준(읽은 바이트 / 편집기가 마지막으로 읽거나 쓴 바이트나 본 판)과 없는 대상(쓰지 않음 / 씀)이 다르다 — S2-C 결정 21절, 22절 (S2-C2 뒤 `hbs_files` 꾸러미의 후보이기도 했다. 닫는 결정 없음)
- S2-N6 뒤 넘김의 틈: `decode_type`이 주는 새 멤버(읽기 인수, 기본 인수, 그룹 멤버, 사건, 새 쌍둥이 꼴) 가운데 조용히 버려진 것이 없는지 — S2-C 결정 23절의 16, 28절 끝 문단
- S2-N6의 읽기 스물(`hbs_catalog.md` 24) — S2-C 결정 28절의 4
- `ValueType::Unit`인 쌍둥이 인수나 리터럴을 2단계 쌍둥이가 거부함(`console@1`의 파생 사건 `number`만 선언하고 2단계 시나리오는 쓰지 않음) — S2-C 결정 33절의 2
- 읽기 표: `hbs_engine.md` 16.23·16.24, `hbs_sim.md` H36~H41, `hbs_record.md` 19.3, `hbs_cli.md` 21.8(수정 회차 행), `hbs_plan.md` 15 행 68~73 — S2-C 결정 40절 (73의 완성 `help`는 S2-C 결정 44절과 S2-CG 결정 27절의 8이 고침: 2단계에는 help 없음)
- `hbs_record.md` 14의 읽기 41~53 — S2-C 결정 41절의 1
- `hbs_script/src/kind.rs` `message()`의 이름 없는 `WindowNotAttached` 갈래(완전한 match에 필요하고 해석기는 쓰지 않음) — S2-C 결정 43절
- 형제 속성 `the_ends_are_ordered_around_the_centre_in_its_unit`은 `prop_assert_ne!(.., Ok(Greater))`로 차례를 봐서 `Err`이 통과한다. 중심의 단위에서는 `cmp_value`로 볼 수 있다 — S2-C 결정 45절(S2-N1f의 관찰)
- 링크 규칙의 시험(검사 6): 권한 없이 링크를 만들 수 없어 `hbs_testkit`에 junction 도우미가 없고 한계가 적혀 있음(`hbs_workspace.md` 27.10) — S2-CG 결정 11절
- 시험 안 된 것: 질의를 조합하는 동안 picker를 바꾸지 않는 것, 파일 찾기(와 팔레트)의 `ShellNotice::RenderFailed` — S2-CG 결정 16절
- 키트 수준 가드(편집기에 포커스가 있을 때만 메뉴를 보임) — S2-CG 결정 17절
- 키트 수준 실패(`TextInputEvent::Rejected`, `RenderFailed`, 콤보 상자의 것 포함)가 알림에 닿을 길 — S2-CG 결정 25절의 4
- 테마 모드를 시험할 방법(키트나 셸 기록에 모드를 싣는 계약 변경), 위 키트 수준 실패와 함께 — S2-CG 결정 26절
- `hbstudio.toml`의 크기 한도, 다른 입력 한도와 함께 — S2-CG 결정 27절의 5

## 3. 소유자 화면 확인표 1차

### 전체
- 실제 창에서 `ux.md` 12의 1부 항목 전부: 1단계의 편집기, 캐럿, IME, 찾기 막대, 탭, 닫기 확인, 팔레트. 2단계의 탐색, 파일 찾기, 설정 창, 상태 항목, 알림, 디스크에서 바뀐 파일의 물음, 세션 복원. 2부(편집기의 언어 도움, 개요)는 S2-G9, S2-G10과 함께 — S2-CG 결정 26절 (ux.md 12에 있음)
- 실제 Windows 창에서 "끊김 없음"(R6). 그렇지 않으면 줄 길이 한도를 다시 본다 — S2-CG 결정 20절 (ux.md 12에 없음)

### 원문 편집기와 언어 도움
- [출발점] 목록: 밑줄, 띠, 메뉴, 옆 도움말, 포인터 — S2-CG 결정 12절 (ux.md 12에 있음)
- `syntax.variable`이 `editor.foreground`와 같은 것 — S2-CG 결정 10절의 (2) (ux.md 12에 있음)
- 실제 한글 입력기로 한 음절씩 조합할 때의 완성 메뉴 — S2-CG 결정 17절 (ux.md 12에 있음)
- S2-CGc2의 [출발점] 글과 값: 9.9의 글, `QUICK_FIX_TITLES`, `Unresolved`의 꼴, 층 이름 셋, `팩: 알 수 없음`, 명령과 패널 id — S2-CG 결정 29절의 1 (ux.md 12에 없음)
- 진단 띠가 뷰 맨 위에 있음, 띠 항목의 [출발점] 아이콘과 색조, 0인 수의 `Hint` 색조 — S2-CG 결정 30절의 1 (ux.md 12에 없음)
- 진단 띠(S2-G10 수용 4): 자리, 바탕과 선, 줄 넘김, 항목마다의 아이콘과 색조, 0인 수의 색조, `텍스트: 낡음`, 층마다의 `쓸 수 없음(이유)`, `std: 제품 자리(미검증)` — S2-CG 결정 31절의 3 (ux.md 12에 없음)
- 편집기 안의 그림(S2-G10 수용 4): 실제 분석으로 칠한 토큰 색(`.hbt`와 TOML), 밑줄과 메시지 띠의 낱말(`문제`, `경고`, `풀리지 않음`, `힌트`), 편집 뒤의 낡은 표시 — S2-CG 결정 31절의 3 (ux.md 12에 없음)
- 완성 메뉴(S2-G10 수용 4): 실제 항목, 메모, 옆 도움말 `제공 안 됨`, 빈 목록이 오면 앞 메뉴가 닫힘 — S2-CG 결정 31절의 3 (ux.md 12에 없음)
- 빠른 수정 메뉴의 제목과 자리 — S2-CG 결정 31절의 3 (ux.md 12에 없음)
- 들여쓰기 단위: 4칸 파일의 `tab`, TOML의 2칸 — S2-CG 결정 31절의 3 (ux.md 12에 없음)
- 설치 폴더 옆 `packs`(제품 자리)에서 읽은 레지스트리, 그 폴더가 없을 때 띠와 완성이 보이는 모습 — S2-CG 결정 31절의 3 (ux.md 12에 없음)

### 키
- 문서 사이트가 키를 적지 않아 `[ours]`로 정한 키: 다음·이전 진단, 완성 메뉴와 코드 동작 메뉴 닫기, 프로젝트 패널의 `enter`, 개요 패널과 파일 찾기 안의 키, 앱 안의 경로 picker — S2-CG 결정 6절 (ux.md 12에 있음)
- 팔레트의 명령 넷과 실제 Windows의 키: `편집기: 완성 보이기`(`ctrl-space`), `편집기: 빠른 수정`(`ctrl-.`), `편집기: 다음 진단`(`f8`), `편집기: 이전 진단`(`shift-f8`) — S2-CG 결정 31절의 3 (ux.md 12에는 키 쪽만 있음)

### 왼쪽 영역과 개요 패널
- 왼쪽 영역의 두 패널 `탐색`과 `개요`, 그 띠, 패널 바꾸기 — S2-CG 결정 31절의 3 (ux.md 12에 없음)
- 패널 id `hbstudio.panel.outline` — S2-CG 결정 31절의 3 (ux.md 12에 없음)
- 개요의 `낡음`과 `쓸 수 없음` 라벨 — S2-CG 결정 30절의 1 (ux.md 12에는 "상태 문구"만 있음)
- 개요의 상태 줄(`열린 문서 없음`, `찾는 중`, `개요 없음`), 행의 깊이, 트리의 선택으로 보이는 캐럿의 행, `enter`나 두 번 누르기로 그 줄에 가기 — S2-CG 결정 31절의 3 (ux.md 12에 일부 있음: 자리, 행, 누르기, 캐럿 행, 상태 문구)

### 탐색
- 걸린 트리 행의 모양 — S2-CG 결정 10절의 (2) (ux.md 12에 있음)
- 탐색의 배치와 간격(읽기 8) — S2-CG 결정 23절의 4 (ux.md 12에는 배치만 있음)
- 거르는 동안 문제가 있는 폴더가 접혀 보이는 모양(읽기 1) — S2-CG 결정 23절의 4 (ux.md 12에 없음)
- 탐색에서 테스트 열기: 첫 분석 뒤 그 테스트의 줄로 감 — S2-CG 결정 31절의 3 (ux.md 12에 없음)

### 파일 찾기와 창 닫기
- 파일 찾기의 행 — S2-CG 결정 8절 (ux.md 12에 있음)
- 창 닫기의 물음, 실제 창의 닫기 단추와 시스템 닫기 — S2-CG 결정 8절 (ux.md 12에 있음)

### 창이 뜨기까지, 상태 항목, 알림, 디스크, 설정 창, 경로 창, 세션 복원
- S2-CGc1 행 3 요청 4: 상태 항목 셋의 모양과 툴팁, 알림의 활성, 디스크에서 바뀐 파일의 물음, 설정 창(둘째 창)의 열기·닫기·활성 전환, 경로 창, 세션 복원, 창이 뜨기까지 — S2-CG 결정 13절 (ux.md 12에 있음)
- 설정 창의 [출발점](`hbs_view_settings.md` 49.15): 배치, 꺼진 컨트롤이 이유를 보이는 모양, 상태 라벨의 색조, 발췌의 `…`, 폴더 이름 — S2-CG 결정 25절의 5 (ux.md 12에 없음)

### 알림과 명령 거절의 수준
- 2부 알림 수준(`CompletionUnavailable`, `FixStale`은 `Warning`, `FixRefused`는 `Error`)과 메시지 항목의 2부 알림(`완성: 쓸 수 없음(…)`, `빠른 수정: 쓸 수 없음(분석이 낡음)`, `편집기: 빠른 수정: 캐럿 아래에 고칠 수 있는 진단이 없습니다`)과 그 `Warning` 아이콘 — S2-CG 결정 29절의 1, 30절의 3, 31절의 3 (ux.md 12에 없음)
- 편집기 명령 거절의 수준 전부(1부의 `편집기: 찾기`, `편집기: 바꾸기`는 2단계에 `Error`), 2부 명령 거절 수준 — S2-CG 결정 31절의 2, 3 (ux.md 12에 없음)

## 4. 주도 세션의 단계 끝 일

### 차례와 gate
- S2-N16b 바로 뒤에 S2-CX(사이에 병합 없음, 계약 변경, 별도 검토, 전체 gate가 수용) — plan 7.2 S2-CX 행, 11절 L-8
- S2-CX의 일: `fixtures\s2\packs\std\`를 같은 바이트로 `packs\std\`에(다이제스트 그대로), `hbs_files::fixtures::product_place()`가 새 자리, `supply.type.toml`의 1단계 바이트를 `fixtures\s1\` 아래 얼린 파일로 두고 `TEXT_SUPPLY_V1`의 `include_str!`를 그리로, W-5가 거둔 파일 삭제, `fixtures\README.md` 갱신. 시험 기대값은 바꾸지 않음(바꿔야 하면 발견), G 크레이트는 건드리지 않음, 지시가 크레이트마다 파일 목록을 적음 — plan 11절 L-8, 7.2 S2-CX 행
- S2-CX는 `std.txt`의 경로 칸과 그것을 견주는 시험 셋을 바꿀 수 있음(경로만, 내용 다이제스트 그대로). W-5의 "준비 자리를 부르는 시험 없음"은 "S2-CX 뒤"로 읽음 — S2-C 결정 24절 계약 문제 3
- S2-N16b와 S2-CX 사이의 main은 `packs\std\`에 매니페스트가 없다(발견 문제). 단계 끝 gate는 S2-CX 뒤에만 — plan 7.2 넷째 글머리
- S2-CX 뒤 `gate.ps1 -Mode full -StageEnd` — plan 7.2 다섯째 글머리, 설계 12장 2단계 "끝"
- 단계 끝에 `NotInThisStage`가 남지 않음: 크레이트마다 마지막 꾸러미(N1, N2, N3, N4b, N6, N7, N8, N9b, N10, N11, N12, N13, N14, N15, N16b)가 없애고 N4a, N6, N7은 `NotSupportedYet`도 없앰. 사전 점검의 벤치 몫에도 표지가 남지 않음 — plan 7.2 셋째 글머리, 10절 OD-36
- 단계 시나리오 `s1_boot`(실제 `hbs-sim.exe`로) — plan 7.2 다섯째 글머리, S2-N16b 행
- `hbstudio`와 `hbs_view_source`의 창 없는 시험을 `ITERATIONS=40`으로 한 번(점검이고 gate 규칙 아님). 씨앗에 기대는 실패는 발견 — S2-CG 결정 31절의 5
- 단계 전체 검토 하나(2절의 목록) — 설계 12장 "일하는 방식(D3)"

### 묶음 B 동결 (ACC-2.8)
- S2-CX와 `-StageEnd` gate 뒤에 묶음 B 동결 — plan 7.2 다섯째 글머리, plan 5절(ACC-2.8)
- 이름 붙인 한계 1: 묶음 B에 수준 스트림의 소비자가 없음(계약 32의 일) — plan 11절 L-9, 10절 OD-56, S2-C 결정 1절
- 이름 붙인 한계 2: 워터마크의 벤치 시계 대응이 없음(계약 32의 일) — plan 11절 L-9
- 이름 붙인 한계 3: `device.event`의 메시지 수준 모르는 멤버를 기록하지 않음(2단계에는 닿지 않음. 3단계 어댑터 계약이 바깥 팩 드라이버가 돌기 전에 닫음) — S2-C 결정 40절의 6

### 도구 (L-7, 주도 세션이 gate를 고침)
- `NotSupportedYet`의 단계 끝 허용 목록(S1-C OD-45). 2단계 뒤 남는 곳은 `hbs_plan`(코드 명령, 부록 A 4.9)과 `hbs_cli`(3단계의 명령과 선택지)뿐 — plan 11절 L-7, 0절 C-7, 6절 표
- 제품 소스나 std 팩이 demo 팩을 부르면 실패하는 훑기(증명 규칙: `src/fixtures/` 밖의 `crates/*/src/`, `packs/`, `fixtures/s2/packs/std/`의 어떤 파일도 그 팩, 타입, 단위, 명령을 부르지 않음) — plan 11절 L-7, 4절 계약 30, 6절 표

### 요구와 ACC (L-10)
- ACC-2.1의 말뭉치 문장은 두 곳에서 닫힘(스크립트 줄 S2-N4a, 결합 줄 S2-N9b). 확인표 행이 그렇게 적음 — plan 11절 L-10
- CHK-5는 S2-N16b에서 닫힘. 확인표 행이 그렇게 적음 — plan 11절 L-10
- `requirements.md` 대응표의 S2 행(1절의 같은 항목) — S2-C 결정 7절
- BOARD의 틈 "계획이 DUT 역할의 `needs`를 보지 않음"과 "낱말 필드의 순서 비교"는 계약 25와 함께 닫힘(계약 25는 S2-C3로 병합, 순서 비교는 `order-on-word`로 S2-N9b, S2-C 결정 35절의 1) — plan 11절 L-10

### 소유자에게
- 소유자 화면 확인표 1차를 2단계 끝에 냄(3절의 목록) — BOARD "지금", 설계 12장 2단계 "끝"
- std 팩의 라이선스 `LicenseRef-hbstudio`는 자리표시. 소유자의 물음을 2단계 끝 목록에 — S2-C 결정 23절의 15
- 한글 글꼴은 확인표 1차 뒤 소유자 몫(라이선스) — S2-CG 결정 4절

### BOARD의 "후속 후보"(2단계 입력) 정리
- 계약 50: abort의 안전화 차례 (닫힘: S2-C 결정 34절, 저장된 안전 계획의 차례)
- 계약 50: 명령줄 메시지의 한 줄 꼴 (닫는 결정을 찾지 못함)
- 계약 50: `sim.advance` 오류 답의 기록 낱말 (닫힘: S2-C 결정 40절의 1, 2단계는 1단계 읽기. 벤치 실행은 계약 32, 5절)
- 기록 길이의 상한(계약 25나 50) (3단계로: S2-C 결정 34절의 11, 5절)
- 안전 동사의 효과 검사(3단계 관문 앞) (5절 안전 관문 목록)
- 계획이 DUT 역할의 `needs`를 봄(계약 25) (L-10으로 지움, 위)
- 낱말 필드의 순서 비교 정적 검사(계약 25) (닫힘: S2-C 결정 35절의 1, S2-N9b)
- 이미 활성인 탭을 누를 때 포커스(계약 48의 키트 변경) (BOARD의 S2-G1 행에 "탭 다시 누름". 결정 파일에 닫는 줄은 없음. `ux.md` 12의 확인표에 있음)
- 팔레트 검색 칸의 거절을 보일 자리(2단계 조립) (닫는 결정을 찾지 못함. 가까운 것: S2-CG 결정 25절의 4가 키트 수준 실패의 길을 단계 전체 검토로)
- 저장 실패의 둘째 원인(계약 27) (닫힘: S2-CG 결정 14절, 21절의 4)
- 코드만 근거인 동작의 시험(다음에 그 크레이트를 고치는 꾸러미) (닫는 결정을 찾지 못함)

## 5. 3단계로 넘기는 것

### 안전 관문 목록
- 안전 동작이 아닌 동작이 켠 것(디버거의 대상 전원, `debugger.power_on`)을 범위 끝과 실행 끝에 내리는 규칙 — S2-C 결정 25절(F2), 34절의 12, BOARD
- B8: 원격 측정이 안전 연결의 받는 큐를 넘치게 하지 못한다는 보장(`hbs_rpc`의 손실 허용 여유와 stderr 규칙까지). 2단계는 적힌 보장만 참으로 — S2-C 결정 39절의 5(C11), BOARD
- safety-1: 관문 앞에 한 계약이 안전 동사가 `de_energize`(또는 선언된 안전 쪽 부류)이고 인수를 받지 않음을 적고 시험 — S2-C 결정 5절, BOARD "안전 동사의 효과 검사" (일부: S2-C 결정 47절의 7(C10), 2단계 엔진은 안전 동작에 필수 인수가 있는 타입을 `Engine::new`에서 거부)
- std 팩 검증(설치 목록이나 `hbs.exe`에 넣은 기대 id와 다이제스트)이 있어야 제품 자리의 팩이 허용 없이 쓰임. 그 전에는 3단계가 "미검증"을 프로세스 시작과 무장에 허용 안 됨으로 다룸 — plan 11절 L-13 (1), 10절 OD-46, S2-C 결정 1절
- 계약 29의 가드 규칙(차례, 그룹, 정격, 영역, 신원)을 벤치 대상에 맞춰 다시 검토(쌍둥이에서만 증명됨) — plan 11절 L-13 (2)
- E3와 B16 (a)는 계약 32가 시계를 잇기 전까지 시뮬레이션 실행에만 — plan 11절 L-13 (3)
- 스트림 받기가 바뀌지 않고 `hbs_link`로 옮겨졌는지(OD-71) — plan 11절 L-13 (4)
- 알 수 없는 형식의 이미지를 원시 이진으로 읽는 규칙(`hbs_files.md` 22, 부록 B): 굽기의 영역 검사가 그 구간을 믿기 전에 다시 봄 — S2-R 계약의 문제 5
- 쓰기 너비(`write16/32/64`)의 영역 검사와 너비를 선언하는 계약(지금은 시작 주소 하나만 영역에 댐) — S2-R 계약의 문제 7
- 정격 하한의 출처(`min_from`)와 정격 하한 아래 값의 거부(지금 std 팩에는 정격 min이 없음) — S2-R 계약의 문제 8
- `supply@1` `clear_trip`의 사전 조건(`requires_fresh`, HB-15). std 팩 개정과 함께 — S2-R 계약의 문제 9
- 안전 계획에 항목이 없는 역할(OD-64)에 대한 중단 길과 끝 안전화의 말 맞추기 — S2-R 계약의 문제 10
- credit 거절이 "연결이 끝남"과 "연결은 살아 있는데 차선이 참"을 가르지 않아 안전화를 건너뜀(B8과 함께, 재생 상대의 "읽지 않고 붙잡기" 같은 testkit 수단도) — S2-R 계약의 문제 11

### 3단계 계약들 (계약 31~36은 3단계, `interfaces.md` 3.4)
- arch-3: 기록을 통째로 읽는 fold와 기록 길이의 상한(벤치 기록이 긴 기록을 현실로 만듦) — S2-C 결정 34절의 11, 5절, BOARD "3단계로 미룬 것"
- 어댑터 계약: `device.event`의 메시지 수준 모르는 멤버의 기록, 바깥 팩 드라이버가 돌기 전에 — S2-C 결정 40절의 6
- 어댑터 계약: 지령되지 않은 안전 항목의 stderr 이유를 기록에 싣기 — S2-C 결정 48절 끝 문단
- 3단계 엔진: 파생 읽기를 읽지 않음, 안전 동작에 필수 인수가 있는 타입을 받지 않음(지금은 `Engine::new`가 선언을 부르며 거부하는 적힌 한계) — S2-C 결정 47절의 7(C8, C10)
- 타입 계약(3단계나 4단계): 확인 읽기의 원천을 능력 그룹에 잇는 타입 키(C1을 좁힐 수 있음) — S2-C 결정 40절의 7
- 계약 32: 벤치 실행에서 `sim.advance`의 아는 거절 낱말을 나눌 수 있음 — S2-C 결정 40절의 1
- 계약 32: 벤치 실행의 `Stream::at` 규칙(실행 시계 워터마크도 항목 시각도 없는 메시지) — S2-C 결정 40절의 4
- 계약 32: 수준 스트림 소비자와 워터마크의 벤치 시계 대응(묶음 B 한계 1, 2) — plan 11절 L-9
- 계약 32: 테어다운 전체의 기한(OD-59 (b), 아직 열림) — S2-C 결정 1절, plan 10절 OD-59
- 계약 34나 35: 벤더 동사를 어디에 선언하나(OD-44 (c), 아직 열림). 그동안 `vendor-action`은 사례 없음 — S2-C 결정 1절, 31절의 1, plan 10절 OD-44
- 사용자 팩 자리: 기계 저장소와 `hbs pack enable`과 함께 3단계에 — S2-C 결정 1절(OD-62 (a)), plan 10절 OD-62, 11절 L-1
- 입력 크기 한도를 한 표로(`read_input`에 상한 없음, 계약마다 따로) — S2-R arch-4, 계약의 문제 15
- 저장 구현 하나로(`hbs_cli` save와 `hbs_workspace` disk가 `hbs_files`의 함수 하나를 씀) — S2-R arch-5
- import 매핑 하나로(`hbs_cli` loader와 `hbs_workspace` beside, S2-CG 결정 32절의 2와 함께) — S2-R arch-7
- FX-5의 주소 검사를 gate로 기계화 — S2-R 계약의 문제 23
- 링크한 팩 폴더(심볼릭 링크, junction)가 있다는 사실을 레지스트리 문제 줄로 남김: `hbs_catalog::PlaceProblem`과 `hbs_files` 발견 문제의 새 갈래, 사용자 팩 자리와 함께 — S2-R 계약의 문제 6, S2-C 결정 55절의 2
- `hbs_script` `kind.rs` `message()`의 `WindowNotAttached` 갈래가 `unreachable!`(편집기 분석이 도는 길): 타입으로 막거나 panic하지 않는 길로 — S2-C 결정 55절의 3
- `Engine::new`가 인자를 단 `start`를 거부함(지금은 맞춘 인자를 보내지 않음, B1). 사용자 팩 자리를 읽기 전에 — S2-C 결정 57절의 3(엔진 C-1)
- 3단계 기록 계약: `reply_lost`의 넓은 쓰임(C9 (a)), 빈 구독 글, 정적 거부와 사전 점검 거절이 함께 쓰는 `stage = preflight`(C6), 판정 줄 없는 노드 오류의 원인 줄, C14 — S2-C 결정 51절, 49절의 2, 57절의 4
- 목록 프로필의 절차 파일(결정 40절의 2)과 결정 49절의 4 — S2-C 결정 40절의 2, 49절의 4
- `hbs_run_store`: 프로젝트 안의 기록 폴더 `.hbstudio\runs\`와 같은 `out`에 동시에 쓰기(RS-6, RS-7) — S2-C 결정 57절의 4
- 시뮬레이터 호스트 `MAX_ADVANCE_STEPS`와 `hbs_sim` `MAX_ACTIVATIONS`를 컴파일 시점에 잇기와 그 경계 시험(H44) — `S2-END\bundle-b-open.md`

### 3단계 G 계약
- 빠진 `uses` 줄을 넣는 완성 단계의 앱 수준 시나리오(작업공간 수준은 S2-G11) — S2-CG 결정 29절의 2
- 앱 수준에서 레지스트리 층과 벤치 층을 이은 시나리오 — S2-CG 결정 29절의 4
- 레지스트리 빌드와 완성의 차례를 정하는 시험 수단(하네스 도우미나 서비스 이음매), 완성 목록의 레지스트리 세대 검사를 시험하려고 — S2-CG 결정 30절의 4
- 조립 수준에서 `FixRefused`를 시험할 수단 — S2-CG 결정 31절의 4
- 포커스가 편집기 밖일 때 돌린 `편집기: 완성 보이기`가 편집기에 포커스를 먼저 줌(지금은 아무것도 보이지 않음, `hbstudio.md` 49.30의 5, 49.21) — S2-CG 결정 34절의 1
- 설정 창의 글꼴 크기가 창에 닿는지 보는 수단과 시험(테마는 S2-RF-G가 기록에 실음) — S2-CG 결정 34절의 3

### 결과 계약 (`hbs_runs`, `hbs_view_results`)
- `FileResult`에 파일 `setup`·`teardown`의 판정 줄과 그 안의 호출을 둘 자리를 결과가 실을지 — S2-C 결정 41절의 2
- 첨부의 줄 번호와 원천을 기록의 `attach` 줄과 대조하는 검사(다른 결과 쪽 검사와 함께) — S2-C 결정 46절의 5

### 참고: 4단계로 적힌 것
- 설정 창과 시스템 경로 창에는 "안전 상태로" 키가 닿지 않음(`hbstudio.md` 49.13), 4단계 계약의 메모 — S2-CG 결정 13절

## 6. 단계 끝 일의 기록 (주도 세션)
- 2026-11-22: `hbstudio`와 `hbs_view_source`의 창 없는 시험을 `ITERATIONS=40`으로 한 번 돌림(main `fc0c851`, `tools\cargo.ps1 test -p hbstudio -p hbs_view_source --all-features --locked`). 106개, 114개, 시나리오 2개 모두 통과. 씨앗에 기대는 실패 없음. 출력은 `D:\hbstudio\target\lead\iter40.txt`.
- 2026-11-22: 단계 끝 gate `gate.ps1 -Mode full -StageEnd`가 S2-RF-N 병합 트리(main `d53d22f`)에서 통과(`NotInThisStage` 0, `[hbs_plan, hbs_cli]` 밖 `NotSupportedYet` 0, 데모 팩 이름 0줄). 출력은 `D:\hbstudio\target\lead\stageend-S2-RF-N.txt`.
- 2026-11-22: 단계 시나리오를 release 실행 파일로 손으로 돌림(main `d53d22f`, `tools\cargo.ps1 build --release -p hbs_cli -p hbs_simhost --locked`). `target\lead\s2-end\install\`에 `hbs.exe`, `hbs-sim.exe`, `packs\`를 두고 `fixtures\s2\example`의 사본에서:
  - `hbs fmt --check tests\boot.hbt tests\s1_boot.hbt`: 종료 0
  - `hbs check tests\boot.hbt tests\s1_boot.hbt --dut duts\ecu_a.dut.toml`: 종료 0
  - `hbs run tests\s1_boot.hbt --dut duts\ecu_a.dut.toml --simulated --out runs`: 종료 0, `[시뮬레이션 실행] 통과: Power-on boot check`
  - `hbs run tests\boot.hbt --dut duts\ecu_a.dut.toml --simulated --out runs`(설계 14장): 종료 0, 두 테스트 `통과`
  - 같은 실행을 `duts\ecu_b.dut.toml`로: 종료 0, 두 테스트 `통과`
  - 모든 실행이 `hbs: 팩 자리 user: 쓸 수 없음(이 단계에서 읽지 않음)`을 쓴다(2단계의 사용자 팩 자리, `hbs_cli.md` 20.12의 5).
- 2026-11-22: 소유자 화면 확인표 1차를 페이지로 냄: https://claude.ai/artifact/3KMj4qcXkBAooecBMVmqsV (화면별 20묶음 70항목, `ux.md` 12절 목록 전부, 손순서와 답 칸. 답은 그 페이지의 `answers` 모음에 항목 id로 남고 주도 세션이 읽는다). 원천은 `ux.md` 12절이고, 항목 JSON은 주도 세션의 scratch에서 만들었다(main `d03d7e4`).
