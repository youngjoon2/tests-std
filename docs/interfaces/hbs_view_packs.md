# hbs_view_packs · 팩 관리자

레지스트리가 보고한 버전·원천 위치·상태·충돌·해시를 표시한다. 사용자 선택과 허용은 그때 보여 준 버전·해시에 묶는다. 목록 변경과 새로 고침, 허용·해제·설치 실패를 실제 읽기 결과에 따라 갱신한다. 설치하지 않은 입력과 제품 팩의 경계는 기존 팩 계약을 따른다.

파일 설치와 허용 기록 쓰기는 창 없는 엔진이 맡는다. 확인 화면에는 실행 argv, 명시한 인터프리터, 나열한 파일, 라이선스, 해시와 그 범위 밖, 통신 수단, 능력별 검증 수준 및 샌드박스 유무를 보인다. 같은 id와 다른 내용의 충돌과 읽기 오류는 이유를 보인다. 프로젝트 안에서 개발 중으로 지정하면 대화상자와 실행 기록에 남기고 무인 허가의 발급과 사용에서 거부한다.

## 한국어를 고르던 기본을 지움 (S7-LANG4, ACC-7.5)

레지스트리가 기계 저장소를 읽지 못한 문제(`RegistryReady::trust_problem`)는 `허용 기록을 읽지 못함 · {이유}`/`Cannot read the grant · {reason}`이고 이유는 `StoreError::message_in`의 창의 언어다(전에는 저장소의 한국어 `Display`였다). 폴더·식별 칸의 입력 거절도 `InputError::message_in`의 창의 언어다. 시험: `src/manager/tests.rs`의 `the_grant_problem_is_worded_in_the_window_language`(뿌리가 절대 경로가 아닌 저장소, 두 언어의 창). 패널은 이 문제를 값으로 쥐고, 화면 언어가 바뀌면 그 줄이 아직 보이는 동안 곧바로 새 언어로 다시 짓는다(보드의 후속 후보, FX-UI2). 그 뒤의 다른 알림은 덮지 않는다. 시험: `src/manager/tests.rs`의 `the_unreadable_trust_record_line_follows_the_language_at_once`.

## FX-UI2b · 단추마다의 이유, 고른 팩의 상세, 확인 글의 한도, 상태의 아이콘 (판정 96)

- **단추마다의 이유(FR-UXB-23의 (1), FR-ALL-21).** 꺼진 단추([폴더 검사], [이 판 설치], [허용], [허용 해제], [개발 중으로 지정])는 저마다 자기 이유를 그 단추 곁에 `쓸 수 없음(<이유>)`으로 보인다. 전에는 [폴더 검사]나 [허용]의 이유 하나만 보였다.
- **고른 팩의 상세(FR-UXB-23의 (2)).** 목록에서 팩을 고르면 레지스트리가 읽은 그 팩의 상세가 곧바로 상세 목록에 나온다: id·판·다이제스트, 팩 자리, 상태, 라이선스, 선언을 주지 않는 팩이면 그 사실, 드라이버(구현하는 타입, 통신 수단), 타입, 그리고 실행 줄·인터프리터·파일은 [폴더 검사]가 보인다는 안내. [폴더 검사]의 답이 오면 엔진이 읽은 상세가 그것을 바꾼다.
- **확인 글의 한도(FR-UXB-23의 (3)).** 허용·설치·해제·개발 중 지정의 확인 글은 승인할 것을 먼저 늘 싣는다: 팩과 그 상태 바로 밑의 `샌드박스 없음`, 실행 줄과 인자, 인터프리터, 통신 수단, 라이선스, 검증 수준, 해시 범위 밖. 해시 범위의 파일은 `CONFIRM_FILES_MAX`(8)개까지 나열하고 나머지는 `해시 범위 · 외 <n>개 파일(상세 목록에 있음)`으로 센다. 글 전체는 `CONFIRM_LINES_MAX`(32)줄까지이고 넘는 줄은 `외 <n>줄(상세 목록에 있음)`로 센다. 모든 줄은 패널의 상세 목록에 그대로 있다. 그래서 파일이 많은 팩에서도 확인 창의 단추가 손에 닿는다.
- **상태의 아이콘(FR-UXB-10).** 목록 행과 상세 줄의 팩 상태, `코드 없음`, 검증 수준, 해시 범위 밖, `샌드박스 없음`, 충돌은 아이콘과 함께 그린다. 허용된 상태(`제품 자리(확인됨)`, `명시 허용`)와 `코드 없음`·검증 수준은 Info, 그 밖의 상태와 `샌드박스 없음`·해시 범위 밖·충돌·레지스트리 문제는 Warning이다.
- 시험: `src/manager/tests.rs`의 `each_button_that_is_off_says_its_own_reason`, `a_chosen_pack_shows_its_detail_and_its_state_has_an_icon`, `the_confirmation_of_a_pack_of_many_files_is_bounded_and_says_no_sandbox_first`.
- **FX-UI2d · 행의 복사(FR-UXB-13).** 팩 목록과 상세 목록은 키트 목록의 `set_copy_text`로 Ctrl+C에 고른 행의 글을 준다: 목록 행의 글(id, 판, 상태), 상세 줄의 글 그대로(다이제스트, 경로, 드라이버 같은 것). 시험: `a_chosen_pack_shows_its_detail_and_its_state_has_an_icon`의 끝.

### FX-UI2c · 거부의 이유 (판정 96, FR-FNB-3의 화면 몫)

엔진이 팩 요청을 거부하며 제어 오류 답에 호스트의 이유(`data.reason`, 두 언어)를 실으면 `팩 작업 실패 · {상세}`의 상세 끝에 그 창의 언어로 ` · 이유 · <이유>` / ` · Reason · <reason>`이 온다(계약 33d의 `ClientError::detail_in`). 이 패널은 상세를 바꾸지 않고 그대로 보인다. 다른 언어의 이유는 보이지 않는다. 시험 진입점 `fixtures::message(panel)`은 패널의 알림 줄이다. 시험: `hbstudio`의 `fx_ui2c::a_refused_pack_or_bench_request_shows_the_hosts_reason_in_the_window_language`(재생 상대의 거부 답).

## FU-ENG · 적합성 결과의 언어

팩 관리자가 보이는 적합성의 결과는 [폴더 검사]의 답(`PackInspection`의 `verification`)에 실린 능력별 수준이다. 엔진이 PC 저장소에서 그 팩·판·다이제스트·드라이버의 기록을 읽어 싣는다. 줄은 `<드라이버>.<능력> · <수준>`이고 수준은 창의 언어의 고정 낱말 `Declared` / `선언됨`, `Matches own simulation` / `자기 시뮬레이션과 일치`(ux 3절)이다. `hbs pack test`의 `hbs_link::conformance::level_text_in`과 같은 `StatusWord`다. 적합성 실행의 실패 글은 창에 오지 않는다: 팩 관리자의 어느 작업도 적합성을 돌리지 않고, 실패 글을 보이는 것은 `hbs pack test`의 출력뿐이다(`conformance.md` 2절). 시험: `src/manager/tests.rs`의 `the_conformance_levels_of_an_inspected_pack_read_in_the_window_language`(두 언어의 창, 두 수준).

## AI 조작: 팩 관리자의 글 (계약 59, 꾸러미 AIC-F 수정 회차 2)

AI 조작 `list_packs`는 팩 행의 상태 낱말과 문제를 두 언어로 보낸다. `registry_problem_fact_in`은 읽을 수 없는 팩 자리의 역할과 시스템 원인을 돌려준다. 로컬 팩 관리자는 `registry_problem_text_in`으로 경로와 원인을 보인다.

- `pub fn pack_state_text_in(lang, PackState) -> &'static str`(행의 상태 낱말, 내부 이름 `state`)와 `pub fn registry_problem_text_in(lang, &RegistryProblem) -> String`(`레지스트리 · ` 뒤의 문제 글, 내부 이름 `problems::label`).
- fixture: `fixtures::rows(&PacksPanel) -> Vec<SharedString>`(목록 행의 글, 차례대로). 시험은 조립의 `aic_f::views::the_packs_are_the_pack_managers`.

## 내용 화면 배치 (UIX-B)

팩 목록에서 항목을 고르면 Details가 그 팩을 표시한다. 넓은 폭에서는 목록 오른쪽, 좁은 폭에서는 목록 아래에 Details가 놓인다. 두 구역은 각각 스크롤한다. 폭을 넘는 행은 말줄임표로 표시하며 포인터를 올리면 전체 문구를 읽을 수 있다. `Ctrl+C`는 선택한 행의 원문 전체를 복사한다.

## 소유자 리뷰 회차의 표시

머리의 [폴더에서 설치…]는 경로·인터프리터와 검사·설치 단추를 담은 대화상자를 연다. 상세 머리의 허용과 허용 해제에는 꺼진 이유가 있고, 더 보기에는 개발 중으로 지정과 새로 고침이 있다. 목록은 판·자리·상태를 담고 상세는 라이선스·해시·개수·드라이버·타입을 나누어 보인다.

팩 상세의 위치·라이선스·내용 수는 키와 값으로 나뉜다. 같은 작업 쌍에서 동일한 거부 사유는 한 줄로 보인다. 각 단추에서도 해당 이유를 확인할 수 있다.

고른 팩의 제목에 이름·판·설치 자리를 표시한다. 다이제스트·허용 상태·라이선스와 레지스트리에서 집계한 기여 수를 키·값으로 표시한다. 허용 작업에는 팩 ID 확인 입력을 사용한다.

목록에서 팩 아이콘, 이름과 판, 설치 위치를 한 묶음으로 두고 그 오른쪽에 확인 상태를 둔다. 상세에는 Pack 구역 머리가 있고 폴더 검사 안내는 보조 글이다.

목록 상태 아이콘은 제 크기를 유지한다. 두 구역이 한 줄에 들어가지 않으면 목록과 상세가 줄을 바꾸며, 입력 칸도 쓸 수 있는 너비를 확보한다.

상세 목록이 보이는 높이를 넘으면 상세 영역 오른쪽의 세로 막대로 Permission 아래 항목까지 이동한다.

## 꾸러미 FU3-UI: 머리의 제목과 키 없는 상세 줄, 단추마다의 이유

- 머리 줄은 견본의 도구 줄 `padding: 0 8px 0 12px`이다: 보통 굵기의 제목 `Packs` / `팩`이 12 DIP 안에서 시작한다(앞은 테에 붙은 굵은 글).
- 키 없는 상세 줄(드라이버와 타입의 행, `No declared drivers` 같은 안내)은 위 구역 행의 키 칸에서 시작한다(구역 행의 안쪽 여백 10 DIP). 앞은 10 DIP 왼쪽이었다.
- 꺼진 허용·허용 해제는 저마다 자기 이유를 단추(꺼진 이유, 툴팁)와 그 줄 아래에 보인다. 두 이유가 다르면 줄이 둘이고, 같으면 한 줄이다(`ux.md` 3절 「같은 이유는 한 번 표시한다」). 그대로이고 시험을 더했다.
- 시험: `src/manager/tests.rs`의 `the_title_and_the_key_less_detail_lines_keep_the_mocks_columns`(UI 14와 18), `each_off_permission_button_says_its_own_reason`.
