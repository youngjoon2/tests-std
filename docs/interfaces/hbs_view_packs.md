# hbs_view_packs · 팩 관리자

레지스트리가 보고한 버전·원천 위치·상태·충돌·해시를 표시한다. 사용자 선택과 허용은 그때 보여 준 버전·해시에 묶는다. 목록 변경과 새로 고침, 허용·해제·설치 실패를 실제 읽기 결과에 따라 갱신한다. 설치하지 않은 입력과 제품 팩의 경계는 기존 팩 계약을 따른다.

파일 설치와 허용 기록 쓰기는 창 없는 엔진이 맡는다. 확인 화면에는 실행 argv, 명시한 인터프리터, 나열한 파일, 라이선스, 해시와 그 범위 밖, 통신 수단, 능력별 검증 수준 및 샌드박스 유무를 보인다. 같은 id와 다른 내용의 충돌과 읽기 오류는 이유를 보인다. 프로젝트 안에서 개발 중으로 지정하면 대화상자와 실행 기록에 남기고 무인 허가의 발급과 사용에서 거부한다.

## 한국어를 고르던 기본을 지움 (S7-LANG4, ACC-7.5)

레지스트리가 기계 저장소를 읽지 못한 문제(`RegistryReady::trust_problem`)는 `허용 기록을 읽지 못함 · {이유}`/`Cannot read the grant · {reason}`이고 이유는 `StoreError::message_in`의 창의 언어다(전에는 저장소의 한국어 `Display`였다). 폴더·식별 칸의 입력 거절도 `InputError::message_in`의 창의 언어다. 시험: `src/manager/tests.rs`의 `the_grant_problem_is_worded_in_the_window_language`(뿌리가 절대 경로가 아닌 저장소, 두 언어의 창). 패널은 이 문제를 값으로 쥐고, 화면 언어가 바뀌면 그 줄이 아직 보이는 동안 곧바로 새 언어로 다시 짓는다(보드의 후속 후보, FX-UI2). 그 뒤의 다른 알림은 덮지 않는다.

**알림 줄의 두 언어(UXR-L2, 리뷰 I9, ACC-7.25).** 패널의 알림 줄(요청의 거절과 그 이유, `응답 대기 중`, `팩 상태 · …`, `팩 작업 실패 · …`, 엔진 연결 없음, 시스템 경로 창의 오류, zip이 아님, 입력 거절, 허용 기록 문제, 레지스트리 상태)은 사건 때 영어와 한국어의 짝(`LocalizedText`)으로 지어 쥐고, 그릴 때 창의 그때 언어의 반쪽을 `hbs_ui::painted_text`로 그린다. 그래서 화면 언어가 바뀌면 다음 사건을 기다리지 않고 새 언어로 보이고 앞 언어의 글은 남지 않는다(전에는 사건 때 언어의 글 하나를 쥐어 다음 사건까지 앞 언어로 남았다). 고른 팩의 레지스트리 상세(폴더 검사 전)도 언어가 바뀌면 다시 짓는다. 확인 창 `PackConfirmation`의 `title`과 `text`는 `[영어, 한국어]` 짝이고(`title_in`, `text_in`), 조립이 그 짝으로 확인 창을 열어 열린 동안에도 창의 언어를 따른다. 시험 진입점 `fixtures::message(panel, cx)`는 패널의 지금 언어의 알림 줄이다. 시험: `src/manager/tests.rs`의 `the_message_line_and_the_confirmation_follow_a_language_change`, `the_grant_problem_is_worded_in_the_window_language`(양방향 전환), `hbstudio`의 `lang::switch::the_pack_managers_message_line_follows_a_language_change`.

## FX-UI2b · 단추마다의 이유, 고른 팩의 상세, 확인 글의 한도, 상태의 아이콘 (판정 96)

- **단추마다의 이유(FR-UXB-23의 (1), FR-ALL-21).** 꺼진 단추([폴더 검사], [이 판 설치], [허용], [허용 해제], [개발 중으로 지정])는 저마다 자기 이유를 그 단추 곁에 `쓸 수 없음(<이유>)`으로 보인다. 전에는 [폴더 검사]나 [허용]의 이유 하나만 보였다.
- **고른 팩의 상세(FR-UXB-23의 (2)).** 목록에서 팩을 고르면 레지스트리가 읽은 그 팩의 상세가 곧바로 상세 목록에 나온다: id·판·다이제스트, 팩 자리, 상태, 라이선스, 선언을 주지 않는 팩이면 그 사실, 드라이버(구현하는 타입, 통신 수단), 타입, 그리고 실행 줄·인터프리터·파일은 [폴더 검사]가 보인다는 안내. [폴더 검사]의 답이 오면 엔진이 읽은 상세가 그것을 바꾼다.
- **확인 글의 한도(FR-UXB-23의 (3)).** 허용·설치·해제·개발 중 지정의 확인 글은 승인할 것을 먼저 늘 싣는다: 팩과 그 상태 바로 밑의 `샌드박스 없음`, 실행 줄과 인자, 인터프리터, 통신 수단, 라이선스, 검증 수준, 다이제스트 범위 밖. 다이제스트 범위의 파일은 `CONFIRM_FILES_MAX`(8)개까지 나열하고 나머지는 `다이제스트 범위 · 외 <n>개 파일(상세 목록에 있음)`으로 센다. 글 전체는 `CONFIRM_LINES_MAX`(32)줄까지이고 넘는 줄은 `외 <n>줄(상세 목록에 있음)`로 센다. 모든 줄은 패널의 상세 목록에 그대로 있다. 그래서 파일이 많은 팩에서도 확인 창의 단추가 손에 닿는다.
- **상태의 아이콘(FR-UXB-10).** 목록 행과 상세 줄의 팩 상태, `코드 없음`, 검증 수준, 다이제스트 범위 밖, `샌드박스 없음`, 충돌은 아이콘과 함께 그린다. 허용된 상태(`제품 자리(확인됨)`, `명시 허용`)와 `코드 없음`·검증 수준은 Info, 그 밖의 상태와 `샌드박스 없음`·다이제스트 범위 밖·충돌·레지스트리 문제는 Warning이다.
- 시험: `src/manager/tests.rs`의 `each_button_that_is_off_says_its_own_reason`, `a_chosen_pack_shows_its_detail_and_its_state_has_an_icon`, `the_confirmation_of_a_pack_of_many_files_is_bounded_and_says_no_sandbox_first`.
- **FX-UI2d · 행의 복사(FR-UXB-13).** 팩 목록과 상세 목록은 키트 목록의 `set_copy_text`로 Ctrl+C에 고른 행의 글을 준다: 목록 행의 글(id, 판, 상태), 상세 줄의 글 그대로(다이제스트, 경로, 드라이버 같은 것). 시험: `a_chosen_pack_shows_its_detail_and_its_state_has_an_icon`의 끝.

### FX-UI2c · 거부의 이유 (판정 96, FR-FNB-3의 화면 몫)

엔진이 팩 요청을 거부하며 제어 오류 답에 호스트의 이유(`data.reason`, 두 언어)를 실으면 `팩 작업 실패 · {상세}`의 상세 끝에 그 창의 언어로 ` · 이유 · <이유>` / ` · Reason · <reason>`이 온다(계약 33d의 `ClientError::detail_in`). 이 패널은 상세를 바꾸지 않고 그대로 보인다. 다른 언어의 이유는 보이지 않는다. 시험 진입점 `fixtures::message(panel, cx)`는 패널의 알림 줄이다. 시험: `hbstudio`의 `fx_ui2c::a_refused_pack_or_bench_request_shows_the_hosts_reason_in_the_window_language`(재생 상대의 거부 답).

## FU-ENG · 적합성 결과의 언어

팩 관리자가 보이는 적합성의 결과는 [폴더 검사]의 답(`PackInspection`의 `verification`)에 실린 능력별 수준이다. 엔진이 PC 저장소에서 그 팩·판·다이제스트·드라이버의 기록을 읽어 싣는다. 줄은 `<드라이버>.<능력> · <수준>`이고 수준은 창의 언어의 고정 낱말 `Declared` / `선언됨`, `Matches own simulation` / `자기 시뮬레이션과 일치`(ux 3절)이다. `hbs pack test`의 `hbs_link::conformance::level_text_in`과 같은 `StatusWord`다. 적합성 실행의 실패 글은 창에 오지 않는다: 팩 관리자의 어느 작업도 적합성을 돌리지 않고, 실패 글을 보이는 것은 `hbs pack test`의 출력뿐이다(`conformance.md` 2절). 뒤에 바뀜(계약 변경 UXR-C4, ADR 0072): 팩 상세의 [적합성 시험]이 같은 시험을 돌리고 실패를 상세에 보인다(끝의 「계약 변경 UXR-C4」와 「꾸러미 UXR-W3O」). 시험: `src/manager/tests.rs`의 `the_conformance_levels_of_an_inspected_pack_read_in_the_window_language`(두 언어의 창, 두 수준).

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

## 꾸러미 PKX: 찾아보기, 기대 다이제스트, zip ([ADR 0060](../adr/0060-pack-install-ux-and-zip.md))

- **머리 단추와 대화상자.** 이름이 [팩 설치…] / [Install pack…]다(앞은 [폴더에서 설치…]). 첫 줄 「팩 폴더 또는 zip의 절대 경로」 칸 곁에 폴더를 고르는 [찾아보기…]와 파일을 고르는 [zip 찾아보기…], 「인터프리터 절대 경로」 칸 곁에 파일을 고르는 [찾아보기…], 그 아래 「기대 다이제스트(zip은 필수)」 칸과 흐린 보조 글 `보내는 쪽이 hbs pack digest로 준다. 일치는 바이트가 그 값의 바이트라는 뜻이고 서명이 아니다`다. 탭 차례는 칸 곁의 단추가 그 칸 바로 뒤다(같은 탭 번호, 그리는 차례).
- **찾아보기(a).** 폴더 열기가 쓰는 시스템 경로 창(`cx.prompt_for_paths`)을 연다: 폴더는 `directories`, zip과 인터프리터는 `files`, 하나만. 확인 단추의 글은 창 언어의 `폴더 선택` / `Select folder`, `파일 선택` / `Select file`이다(`hbs_ui::path_window`, 꾸러미 UXR-L2). 고른 경로가 그 칸에 들어간다(친 것과 같다. 칸의 바뀜이 검사 결과를 지운다). 닫은 창은 아무것도 바꾸지 않는다. 창의 오류는 `시스템 경로 창 · <글>`, UTF-8이 아닌 경로는 `UTF-8 경로 필요`, [zip 찾아보기…]로 고른 `.zip`이 아닌 파일은 `.zip 파일이 아님 · <경로>`이고 칸을 바꾸지 않는다. 실제 시스템 창은 소유자 확인 필요다.
- **기대 다이제스트(b).** 칸이 비면 다이제스트 없이, 아니면 `sha256:`와 소문자 16진 64자리 하나만 받아 모든 요청의 `expected_digest`에 싣는다. 다른 꼴이면 단추가 꺼지고 이유가 `쓸 수 없음(기대 다이제스트가 sha256:와 소문자 16진 64자리가 아님)`이다. 경로가 `.zip`으로 끝나고 칸이 비면 [폴더 검사]와 [이 판 설치]가 `쓸 수 없음(기대 다이제스트 없음)`이다(패널은 키를 칠 때 파일 시스템을 보지 않으므로 이름만 본다. 폴더인지는 엔진이 본다). 목록에서 팩을 고르거나 설치 뒤 설치한 폴더를 다시 검사할 때는 칸을 비운다(그 값은 친 입력의 것이다).
- **확인 글(b).** 답에 `digest_match`가 있으면 상세와 확인 창에 상태 줄 밑으로 두 줄이 온다: `다이제스트 일치 · 팩 다이제스트 · <값>` 또는 `다이제스트 일치 · 아카이브 SHA-256 · <값>`(아이콘 Info), 그리고 `받은 바이트가 이 값의 바이트라는 뜻이다. 누가 만들었는지는 말하지 않는다. 서명이 아니다.` 영어는 `Digest matches · Pack digest · <value>`, `Digest matches · Archive SHA-256 · <value>`, `The bytes received are the bytes of this value. It does not say who made them. It is not a signature.`이다. 불일치는 엔진의 거부이고 `팩 작업 실패 · … · 이유 · 다이제스트 불일치: 기대 <값>, 실제 <값>`으로 보인다.
- **zip(c).** zip의 검사 답은 자리가 `input`이라 [허용]·[개발 중으로 지정]·[허용 해제]는 지금처럼 `쓸 수 없음(사용자 또는 프로젝트 팩 자리 필요)`이다. [이 판 설치]는 zip을 사용자 자리에 풀어 게시하고, 그 뒤 패널은 설치한 폴더를 기대 다이제스트 없이 다시 검사한다.
- **[적합성 시험]은 없다.** 앞(FU-ENG)과 같다: 팩 관리자의 어느 작업도 적합성을 돌리지 않는다. 넣는 것은 다음 꾸러미의 몫이다(ADR 0060 결정 5). 뒤에 바뀜: 계약 변경 UXR-C4가 그 계약을 쓰고([ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 4가 ADR 0060의 결정 5를 대체한다) 꾸러미 UXR-W3O가 넣었다(끝의 두 절).
- 시험: `src/manager/tests.rs`의 `the_install_dialog_has_its_browse_buttons_the_digest_field_and_its_note`, `each_browse_opens_the_system_path_window_and_fills_its_field`(시험 플랫폼의 `simulate_path_prompt_response`로 창의 선택지와 답), `the_stated_digest_goes_with_the_request_and_a_zip_needs_one`, `a_matched_digest_and_its_meaning_are_in_the_confirmation`.

## 꾸러미 CSVD-G: 대응표의 줄 (DRAFT-REV R-07의 팩 관리자 몫)

고른 팩의 대응표가 레지스트리의 색인에 있으면 상세의 타입 목록 뒤에 한 줄이 온다: `대응표: 명령 <n>개` / `CSV map: <n> commands`, 그리고 항목이 가리키는 다른 팩의 타입마다 ` · 바깥 타입 <타입>(<공급 팩>)` / ` · outer type <type> (<pack>)`. 값은 `Registry::csv_maps()`의 `CsvMapSummary`(꾸러미 REV-CSV1, ADR 0066: 팩·판·자리 `origin`, 색인한 항목 수 `commands`, 바깥 타입과 그것을 주는 선택된 팩 `outside`)이고 이 패널은 셈하지 않는다. 고른 행의 팩 id·판·자리가 `origin`과 같은 요약이 그 팩의 것이다. 공급 팩이 없으면(그 항목의 행은 변환에서 거부된다) `선택된 팩 없음` / `no selected pack`이다. `pub fn csv_map_text(lang, &CsvMapSummary) -> String`이 그 글이다. 대응표가 없거나 선택되지 않은 팩에는 줄이 없다. 명령줄 `hbs pack list`의 같은 사실은 REV-CSV1의 것이다. 시험: `src/manager/tests.rs`의 `a_chosen_packs_csv_map_is_said_in_its_detail`(두 언어, 공급 팩 없는 바깥 타입).

## 꾸러미 PKG-HINT-G: 꺼진 단추 이유의 다음 할 일 (R-11, 판정 J172)

엔진에 보내기 전에 패널이 스스로 막는 꺼진 단추의 이유 가운데 사람이 고칠 수 있는 넷은 이유 뒤에 다음 할 일을 붙인다: `쓸 수 없음(<이유> · 다음 할 일: <할 일>)` / `Unavailable (<reason> · Next step: <step>)`. 할 일의 글은 명령줄과 엔진의 `pack.manage`가 같은 거부에 쓰는 글이다. 원천은 순수 크레이트의 `hbs_schema::next_step` 하나이고(`hbs_schema.md`, `hbs_cli.md`의 「꾸러미 PKG-HINT-G」), 이 패널은 IO 크레이트에 의존하지 않는다. 이유의 낱말과 거부 조건, 꺼지는 차례는 그대로다.

| 꺼진 이유 | 단추 | 다음 할 일 |
|---|---|---|
| `사용자 또는 프로젝트 팩 자리 필요`(검사 답의 자리가 `input`) | [허용], [개발 중으로 지정] | [허용]: `사용자 팩 자리에 설치(hbs pack digest <폴더>, 그 값으로 hbs pack install <폴더> --expect <다이제스트>)한 뒤 hbs pack enable <사용자 자리>\<id>\<판>, 또는 프로젝트 팩 자리 <프로젝트>\.hbstudio\packs\<id>에 복사한 뒤 hbs pack enable …`. [개발 중으로 지정]: 프로젝트 쪽만(`hbs pack dev`) |
| `현재 프로젝트의 팩만 개발 중으로 지정할 수 있음` | [개발 중으로 지정] | `이 폴더를 그대로 허용(hbs pack enable <폴더>)하거나, 프로젝트 팩 자리 <…>\<id>에 복사한 뒤 hbs pack dev <…>\<id>` |
| `인터프리터 선언과 명시한 경로가 일치해야 함` | [허용], [개발 중으로 지정] | 선언이 있으면 `이 팩이 선언한 인터프리터: python. 그 절대 경로와 함께 hbs pack enable <폴더> --interpreter <인터프리터 python의 절대 경로>`, 없으면 `이 팩은 인터프리터를 선언하지 않는다. --interpreter 없이 hbs pack enable <폴더>`(개발 중은 `dev`) |
| `표시한 팩 id 입력 필요` | [허용], [개발 중으로 지정] | `팩 id를 그대로 입력: <id>` |

- **자리.** 엔진이 같은 요청에 쓰는 자리다. 프로젝트 자리는 요청이 싣는 프로젝트(`PackAction::project`, UTF-8 경로일 때)의 `<프로젝트>\.hbstudio\packs\<id>`(`hbs_schema::next_step::PROJECT_PACKS`. `hbs_files::project_pack_place`도 이것으로 짓는다)이고, 싣지 않으면 꼴 `<프로젝트 폴더>\.hbstudio\packs\<id>` / `<project folder>\.hbstudio\packs\<id>`다. 사용자 자리는 조립이 준 사용자 팩 자리(`PacksPanel::set_user_pack_place`, `hbs_workspace::PackPlaceInputs::user`)의 `<id>\<판>`이다. 앱 곁의 엔진도 같은 known-folder 호출의 같은 자리에 설치한다. 조립이 자리를 주지 않으면 설치의 길은 빠지고 복사의 길만 남는다(사용자 자리가 없는 엔진과 같다). 폴더는 요청이 싣는 폴더, id와 판은 검사 답의 것이다.
- **인터프리터.** 검사 답의 `needs_interpreter`가 참이면 선언한 인터프리터는 `python`이다(`hbs_schema::next_step::INTERPRETER`): 엔진은 그 밖의 인터프리터를 선언한 팩을 검사하지 못하고 거부한다. 검사 답이 없으면(`inspection`이 없는 답) 선언을 모르므로 다음 할 일을 붙이지 않는다.
- **다음 할 일이 없는 꺼진 이유.** 엔진의 거부와 같다: [허용 해제]의 `사용자 또는 프로젝트 팩 자리 필요`(그 자리에 거둘 허용이 없다), 제품 자리의 팩, zip(설치한 뒤 허용한다. 엔진은 다음 할 일 없이 거부한다), 그 밖의 꺼진 이유(검사 결과 필요, 이미 설치된 판, 허용 기록 없음, 충돌, 팩 파일을 읽을 수 없음, 기대 다이제스트).
- **줄의 수.** 두 자리 밖의 폴더에서 [허용]의 이유에는 다음 할 일이 붙고 [허용 해제]의 이유에는 붙지 않으므로, 두 이유가 달라 「허용할 팩 id」 줄 아래의 이유 줄이 둘이다(FU3-UI의 규칙 그대로). 이유 줄과 툴팁의 길이, 잘림은 소유자 확인 필요다.
- **조립.** `hbstudio`가 팩 관리자를 지을 때 입력의 사용자 팩 자리를 넘긴다(`hbstudio.md`의 「꾸러미 PKG-HINT-G」). 시험 진입점 `fixtures::user_pack_place(panel)`.
- **시험.** `src/manager/tests.rs`의 `each_off_reason_a_person_can_fix_names_the_command_line_s_next_step`: 손으로 쓴 표 `crates/hbs_schema/src/next_step/cases.txt`의 사례 아홉(두 자리 밖의 [허용] 셋 — 프로젝트와 사용자 자리가 있을 때, 프로젝트가 없을 때, 사용자 자리가 없을 때 — 과 [개발 중으로 지정], 사용자 자리 팩의 개발 중 둘, 인터프리터 둘, 다른 id)을 패널이 만나는 꼴(검사 답, 친 칸, 프로젝트, 사용자 자리)로 만들고, 두 언어의 꺼진 이유가 패널의 이유 뒤에 표의 다음 할 일을 그대로 싣는지 본다. `hbs_cli`의 `the_command_line_names_the_steps_of_the_table_the_pack_manager_shows`가 같은 표를 명령줄의 함수와 견주므로, 두 시험이 함께 같은 거부의 다음 할 일이 같음을 본다. `an_off_reason_with_nothing_to_do_next_has_no_step`: [허용 해제], zip, 제품 자리, 검사 없는 답은 이유만이다. 고친 기대: `each_button_that_is_off_says_its_own_reason`과 `each_off_permission_button_says_its_own_reason`의 `표시한 팩 id 입력 필요` 줄에 다음 할 일이 붙었다.

## 꾸러미 UXR-VIS: 상세의 닫힌 묶음

- 상세 열의 머리는 팩 이름의 구역 머리 띠이고, 그 아래 가상 목록의 머리 줄마다 닫힌 묶음이 시작한다: 행마다 옆선, 머리 줄의 윗선, 묶음의 마지막 행의 아랫선(키트의 `section_list_row`). 키 없는 줄도 묶음 안의 키 칸 자리에 선다. 키 칸은 `KeyWidth::Narrow`.

## UXR-L2 · 해석기와 운영체제의 글에 표지 (꾸러미 UXR-L2, ADR 0070, 리뷰 I10)

- **글.** 팩 관리자의 문제 줄(`problems::label`)에서 TOML이 아닌 팩 파일은 `<파일> · 해석기 원문: <해석기 글>` / `<file> · Parser raw text: <parser text>`이고(앞에는 `<파일> · <글>`), 읽지 못한 팩 자리는 `<경로> · 운영체제 원문: <시스템의 글>` / `<path> · OS raw text: <system text>`다. 팩이 나열한 파일을 읽지 못한 줄(`PartProblem::Unreadable`)의 세부는 시스템의 글이거나 `hbs_files`의 입력 한도 글이고 문제가 어느 쪽인지 말하지 않아 `hbs`처럼 표지 없이 그대로다. AI에게 주는 사실(`fact_label`)은 그대로다. 표지는 `hbs_schema::language::RawSource`에서 읽는다.
- **시험.** `src/problems.rs`의 `the_parser_message_and_the_system_words_carry_their_raw_markers`.

## 꾸러미 UXR-TEST: 목록 행의 문맥 메뉴 (계약 변경 UXR-C2, ADR 0071의 결정 6)

- 목록(`VirtualList::allow_menu`)의 오른쪽 단추가 그 행을 고르고 메뉴를 연다: 상세의 [허용]과 [허용 해제], 더 보기의 `개발 중으로 지정`과 `새로 고침`. 앞의 셋은 그 단추의 이유로 꺼지고, 고르면 단추와 같은 요청과 확인을 거친다(`row_menu_labels`, `row_menu_chosen`). 시험: `manager/tests.rs`의 `a_pack_rows_menu_holds_the_detail_and_more_actions_with_their_reasons`.

## 계약 변경 UXR-C4: 검사에서 허용까지, 허용 뒤 바뀐 것, 적합성 시험, 템플릿 (ADR 0072의 결정 1과 4)

- **상태.** 구현됨: 템플릿의 입구는 꾸러미 UXR-W3H, 나머지는 꾸러미 UXR-W3O다(끝의 두 절). 화면의 규칙은 `ux.md` 2.4절이다.
- **그대로인 것.** 허용의 두 확인(「허용할 팩 id」 칸에 표시한 id를 치는 것과 확인 창), `샌드박스 없음`의 고지, 확인 글이 승인할 것을 먼저 싣는 규칙(「FX-UI2b」), 꺼진 단추마다의 이유와 다음 할 일(「꾸러미 PKG-HINT-G」). 어떤 흐름도 사람의 답 없이 허용하지 않는다.

### 검사가 허용 흐름에 이어진다

- **[폴더 검사]의 자리.** 고른 팩의 상세 머리에 [폴더 검사] / [Inspect folder]가 있다(설치 대화상자 안의 것은 친 경로의 검사로 그대로 남는다). 고른 팩의 폴더(레지스트리가 읽은 자리)를 기대 다이제스트 없이 검사하고 답이 상세를 바꾼다.
- **[허용]이 검사를 먼저 돌린다.** 검사 결과가 없는 팩에서 [허용]은 꺼지지 않고(앞에는 `쓸 수 없음(검사 결과 필요)`였다) 누르면 검사 요청을 보낸다. 답이 와서 상세가 그것을 보인 뒤에 「허용할 팩 id」 칸에 포커스가 간다. 그 뒤는 지금과 같다: id를 치고, [허용]이 확인 창을 열고, 사람이 확인한다. 검사가 거부되면 그 이유가 보이고 흐름이 끝난다. [개발 중으로 지정]도 같다.
- **render.** 흐름의 걸음(검사 대기, id 대기)은 패널의 상태이고 요청의 답 사건에서 바뀐다. render에서 판단하지 않는다.

### 허용 뒤 바뀐 것

- 상태가 `허용 뒤 바뀜`인 팩의 검사 답에 `changes`가 있으면 상세에 구역 `허용 뒤 바뀐 것` / `Changed since allowed`가 온다(상태 줄 바로 아래).
  - 첫 줄: `팩 다이제스트 · 허용 때 <값> · 지금 <값>` / `Pack digest · When allowed <value> · Now <value>`(검사 답의 `grant.pin.digest`와 `pin.digest`).
  - 파일마다 한 줄: `<경로> · 바뀜 · 허용 때 <다이제스트> · 지금 <다이제스트>` / `<path> · Modified · When allowed <digest> · Now <digest>`, `<경로> · 더해짐 · 지금 <다이제스트>` / `<path> · Added · Now <digest>`, `<경로> · 없어짐 · 허용 때 <다이제스트>` / `<path> · Removed · When allowed <digest>`. 아이콘은 Warning이다. 차례는 답의 차례다.
  - 넘친 수(`changes_omitted`)는 `외 <n>개 파일` / `and <n> more files`(1이면 `and 1 more file`) 한 줄이다. 모르는 `change` 철자는 `이 버전이 모르는 값 {값}`이다.
- `changes`가 없으면(허용 기록에 파일별 다이제스트가 없다) 첫 줄 뒤에 `바뀐 파일 · 알 수 없음(이 허용 기록에 파일별 다이제스트 없음)` / `Changed files · Unknown (this grant holds no digest per file)`이다. 바뀐 파일이 없다고 보이지 않는다.
- 구역 끝에 다음 할 일 `다시 허용하려면 팩 id를 그대로 입력: <id>` / `To allow again, type the pack id as shown: <id>`와 [다시 허용…] / [Allow again…]이 있다. [다시 허용…]은 [허용]과 같은 요청과 같은 두 확인이다. 확인 글은 지금의 줄(실행 줄, 인터프리터, 통신 수단, 라이선스, 검증 수준, 다이제스트 범위 밖) 앞에 바뀐 파일의 수를 싣는다.
- 글의 꼴은 [출발점]이다. 낱말 `다이제스트`는 용어집 7.2절대로다.

### [적합성 시험]

- **자리.** 상세 머리의 더 보기와 목록 행의 문맥 메뉴에 `적합성 시험` / `Conformance test`가 있고, 검증 수준 줄들의 구역 머리에 같은 단추가 있다. 팔레트의 명령은 `팩: 고른 팩의 적합성 시험` / `Packs: Conformance test of the chosen pack`이다(기본 키 없음).
- **요청.** 검사 답이 보인 id·판·다이제스트를 `expected`로 실은 `pack.manage`의 `test`다. 검사 결과가 없으면 [허용]처럼 검사가 먼저 돈다.
- **꺼지는 이유.** 엔진 연결 없음, 답을 기다리는 팩 요청이 있음, zip의 검사 결과(설치한 뒤에 시험한다), 팩 파일을 읽을 수 없음, 인터프리터를 선언한 팩에 경로가 없음(다음 할 일은 「꾸러미 PKG-HINT-G」의 인터프리터 줄), 진행 중인 실행이 있음(`쓸 수 없음(다른 실행이 진행 중임)`). 허용되지 않은 기술 파일 팩은 시험할 수 있다(`hbs pack test`와 같다).
- **도는 동안.** 알림 줄이 `적합성 시험 중 · <id> <판>` / `Conformance test running · <id> <version>`이고 팩의 다른 요청 단추는 `쓸 수 없음(응답 대기 중)`이다. 멈추는 단추는 없다(전송에 그 요청이 없다).
- **결과.** 상세에 구역 `적합성 시험` / `Conformance test`가 온다.
  - 머리 줄: 고정 문구 `실장비 검증 아님` / `Not verified on real equipment`(`ux.md` 3절의 「물결 3의 낱말」, 아이콘 Info)와 전체 판정 `적합성 통과` / `Conformance passed` 또는 `적합성 실패` / `Conformance failed`다. 전체 판정의 글은 메시지이고 `ux.md` 3절의 판정 축 낱말(테스트의 `통과`, `실패`)을 홀로 쓰지 않는다: 테스트의 판정이 아니다. 답의 철자는 `passed`·`failed`다. 통과한 결과에도 고정 문구가 붙는다.
  - 능력별 수준은 지금의 줄(`<드라이버>.<능력> · <수준>`, 「FU-ENG」)이 시험 뒤의 값으로 바뀐다. 수준의 낱말은 `선언됨`과 `자기 시뮬레이션과 일치`뿐이다.
  - 실패마다: `<드라이버> · <타입> · <능력> · 벡터 <id> · 단계 <n> · <원인의 글>` / `… · vector <id> · step <n> · <cause>`, 그 아래 `보낸 바이트 <16진>` / `Sent bytes <hex>`와 `받은 바이트 <16진>` / `Received bytes <hex>`(있을 때만). 원인의 글은 답의 두 언어 가운데 창의 언어이고, 원인의 종류 철자와 바이트는 그대로다. 넘친 실패는 `외 <n>건` 한 줄이다.
  - 노트(`형식만 본다`, `제공 안 됨`)는 그 능력의 줄 아래에 온다.
- **거부.** 준비의 거부(상대 선언이 없는 실행 드라이버, 시험할 드라이버 없음)는 `팩 작업 실패 · … · 이유 · <이유>`의 지금 꼴이다.
- **남는 것.** 결과 구역은 그 팩을 고른 동안 남는다. 다른 팩을 고르거나 새로 고치면 사라진다: 영속하는 것은 PC 저장소의 수준이고 다음 검사가 그것을 싣는다.
- **Rust.** 이 패널은 답의 값을 그리고 수준을 짓지 않는다. 낱말은 `hbs_schema`의 선언에서 읽는다.

### 템플릿과 벤치 설정 마법사

- 벤치 설정 마법사의 드라이버 걸음이 보이는 템플릿의 [프로젝트에 두기]와 [허용…](`ux.md` 2.3절, `hbs_view_bench`의 몫)은 이 패널의 요청 함수와 허용 대화상자를 쓴다: `template`의 요청과 답, 그리고 둔 폴더를 고른 [허용]의 흐름(위 「검사가 허용 흐름에 이어진다」)이다. 마법사를 위한 다른 허용의 길은 없다.
- 그 흐름을 마법사 위에서 열 수 있게 조립이 허용 대화상자를 셸의 대화 상자 층에 연다(마법사를 닫지 않는다). 허용이 끝나거나 취소되면 마법사가 레지스트리의 바뀜을 받아 드라이버 목록을 다시 짓는다(「FX-WIZ」의 "레지스트리가 바뀌면" 그대로. 다만 처음 단계로 돌아가지 않고 드라이버 걸음에 남는 것은 `hbs_view_bench`의 계약 변경이다).

### 시험 (구현 꾸러미)

- `src/manager/tests.rs`: 검사 없는 [허용]이 검사를 먼저 보내고 id 칸에 포커스가 가며 확인 창 전에는 허용 요청이 없음, `changes`의 줄과 넘친 수와 모르는 철자, `changes` 없는 `허용 뒤 바뀜`의 `알 수 없음`, [다시 허용…]이 두 확인을 거침, [적합성 시험]의 꺼진 이유 여섯, 통과와 실패의 결과 구역(통과에도 `실장비 검증 아님`), 두 언어.
- 잡을 변이: 검사 답 없이 허용 요청을 보냄, `changes` 없음을 "바뀐 파일 없음"으로 그림, 통과한 결과에서 고정 문구를 뺌, 실패의 바이트를 버림.

## 꾸러미 UXR-W3H: 템플릿 요청과 허용의 입구 (계약 변경 UXR-C4의 「템플릿과 벤치 설정 마법사」)

- **`place_template(folder) -> Result<(), LocalizedText>`.** `pack.manage`의 `template`(멤버는 `folder`와 `project`뿐)을 보낸다. 열린 프로젝트가 없으면 `열린 폴더 없음`, 답을 기다리는 요청이 있으면 `요청 응답 대기 중`으로 보내지 않는다. 세션이 없으면 검사처럼 세션을 열고 준비되면 보낸다. 답은 사건 `TemplateAnswer { folder, answer }`다: 둔 팩의 상태 낱말(`reported_state`, 두 언어), 또는 엔진의 거부(`detail_in`, 두 언어). 둔 뒤 레지스트리를 다시 읽는다. 두는 것은 허용이 아니고 이 패널의 검사 결과와 메시지를 바꾸지 않는다.
- **한 번에 한 요청(수정 회차 1).** 세션을 기다리는 템플릿 요청이나 검사가 있으면 `place_template`은 `요청 응답 대기 중`으로 보내지 않고 기다리는 요청을 덮지 않는다. 기다리는 템플릿 요청이 있는 동안 패널의 다른 요청도 같은 이유로 꺼진다(`action`). 세션이 끝나면 기다리던 템플릿 요청은 `팩 요청을 처리할 엔진 연결 없음`으로 답한다.
- **`allow_folder(folder, window)`.** 폴더 칸에 그 폴더를 넣고 인터프리터·기대 다이제스트·id 칸을 비운 뒤(칸의 바뀜 사건이 지나간 다음) 검사를 청한다. 그 폴더의 검사 결과가 보이면 메시지 `허용하려면 팩 id를 그대로 입력: {id}`와 사건 `AllowReady { folder }`다(조립이 `focus_identity`로 id 칸에 포커스를 준다). id를 치는 것, [허용], 확인 창은 이 패널의 것 그대로이고 사람이 한다. 다른 폴더의 검사 결과는 그 입구의 것이 아니다.
- **시험.** `src/manager/tests.rs`의 `the_wizards_allow_entry_waits_for_the_typed_id_and_its_confirmation`, 조립의 `tests/uxr_w3h`(재생 상대에 간 `template`의 몸, 허용이 id와 확인 뒤에만 감).

## 꾸러미 UXR-W3O: 검사에서 허용까지, 허용 뒤 바뀐 것, 적합성 시험 (계약 변경 UXR-C4의 구현, ADR 0072의 묶음 O)

위 「계약 변경 UXR-C4」의 세 절이다. 글과 꼴은 그 절 그대로이고 여기에는 정한 것과 다른 것을 적는다. 코드는 `src/conformance.rs`와 `src/manager.rs`다.

- **무엇의 작업인가(수정 회차 1, F1).** 상세의 작업([폴더 검사], [허용], [허용 해제], [개발 중으로 지정], [적합성 시험])은 목록에서 고른 팩의 것이다(`chosen`: 레지스트리가 읽은 그 행의 폴더). 설치 대화상자의 칸에 다른 폴더를 치거나 고른 채 닫아도 그 글은 상세의 작업을 바꾸거나 끄지 않고, 거기 친 기대 다이제스트도 실리지 않는다. 대화상자의 두 단추(검사, 설치)만 칸의 폴더다. 칸의 폴더를 검사하면 목록의 선택이 풀리고 상세는 그 폴더의 것이 된다: 상세의 글과 단추가 두 팩의 것이 되지 않는다. 고른 팩도 검사한 폴더도 없으면 상세의 작업은 꺼지고(`선택한 폴더의 검사 결과 필요`, [폴더 검사]와 팔레트는 `고른 팩 없음`), 칸에 친 검사하지 않은 폴더는 쓰지 않는다. 대화상자를 닫으면 고른 팩의 레지스트리 상세를 다시 보인다.
- **검사가 먼저.** `action(op)`는 고른 팩에 검사 답이 없는 [허용]·[개발 중으로 지정]·[적합성 시험]에 검사의 요청을 준다. `request`가 그 작업을 `flow`에 적고 검사를 보내고, 답이 상세에 보인 뒤 `go_on`이 잇는다. 허용과 개발 중은 메시지 `허용하려면 팩 id를 그대로 입력: {id}`와 사건 `AllowReady`(조립이 id 칸에 포커스를 준다)에서 멈춘다: id가 미리 쳐져 있어도 확인 창을 스스로 열지 않는다. 허용할 수 없는 답(두 자리 밖, 충돌, 읽지 못함)은 그 이유가 메시지다. 폴더나 고른 팩이 바뀌거나 검사가 거부되면 흐름이 끝난다(`invalidate`). 적합성 시험은 검사의 답이 보인 그 pin으로 이어진다.
- **[폴더 검사].** 고른 팩의 상세 머리(이름 띠의 오른쪽, `pack-inspect-chosen`)에 있다. 고른 팩의 폴더를 기대 다이제스트 없이 검사하고 칸의 글은 건드리지 않는다.
- **허용 뒤 바뀐 것.** 상세 목록의 구역이고 상태 줄 바로 아래다. 그 뒤의 팩의 줄은 구역 `내용` / `Contents`가 된다. 구역의 마지막 줄이 다음 할 일이고 그 줄 끝에 단추 [다시 허용…]이 있다(`pack-allow-again`): [허용]과 같은 요청이고 같은 이유로 꺼진다. 확인 글의 줄은 `허용 뒤 바뀐 파일 · {n}개` / `Changed since allowed · {n} files`이고, 모르면 `바뀐 파일 · 알 수 없음(…)` 줄이다(`샌드박스 없음` 바로 뒤). `changes`가 비고 넘친 수도 0이면(허용 기록의 파일별 다이제스트가 팩 다이제스트와 어긋난 것) `바뀐 파일 · 알 수 없음(이 허용 기록의 파일별 다이제스트가 바뀐 파일을 대지 않음)`이고 없다고 하지 않는다.
- **[적합성 시험]의 자리.** 상세 목록의 구역 머리 `드라이버`(`pack-test`), 더 보기, 행의 문맥 메뉴, 팔레트(`test_chosen`, `hbs_keymap.md` 12.10). 확인 창이 없다: 아무것도 허용하지 않고 팩을 바꾸지 않는다.
- **꺼지는 이유의 글.** 요청 대기 `요청 응답 대기 중`, 실행 중 `다른 실행이 진행 중임`(검사 전에도), zip `zip은 설치한 뒤에 시험함` / `a zip is tested after it is installed`, 읽지 못함 `팩 파일을 읽을 수 없음`, 인터프리터 `선언한 인터프리터의 경로 없음 · 다음 할 일: …`(친 경로도 허용 기록의 경로도 없을 때), 세션 없음 `엔진 세션 연결 없음`. 진행 중인 실행은 조립이 `set_run_active`로 알린다. 허용되지 않은 것과 팩 id는 이유가 아니다.
- **결과.** 구역 `적합성 시험`은 `드라이버` 앞이고 머리 줄은 둘이다: 고정 문구(Info)와 전체 판정(통과 Success, 실패 Error). 실패의 줄은 `… · 단계 <n> · <원인의 종류> · <원인의 글>`이다(`ux.md` 2.4절의 「원인의 종류 철자」를 줄에 더했다). 노트는 그 능력의 줄 아래이고, 능력의 줄이 없는 노트(코드 명령)는 구역의 끝이다. 레지스트리를 다시 읽지 않는다: 바뀐 것은 PC 저장소의 수준뿐이고 그 답이 싣는다.
- **알림 줄.** 도는 동안 `적합성 시험 중 · <id> <판>`은 다른 팩을 골라도 남는다(`testing`). 끝나면 `적합성 시험 · <id> <판> · 적합성 통과 · 실장비 검증 아님`(실패도 같은 꼴), 엔진의 거부는 `팩 작업 실패 · …`, 답을 잃으면 `적합성 시험 · <id> <판> · 결과 불명 · …`이다. 그사이 다른 팩을 골랐으면 결과 구역은 보이지 않고 알림 줄만 온다.
- **시험.** `src/manager/tests.rs`의 `an_allow_without_an_inspection_inspects_first_and_then_waits_for_the_person`, `a_changed_pack_without_file_digests_says_unknown_and_is_allowed_again_as_any`, `a_conformance_test_that_is_off_says_why`, `a_running_conformance_test_stays_said_and_a_lost_answer_is_unknown`, `the_details_operations_are_the_chosen_packs_whatever_the_dialog_holds`(F1). 전송의 새 타입이 드는 줄(바뀐 파일, 결과)은 조립의 `tests/uxr_w3o`가 손 대화록으로 본다: 이 크레이트가 보는 모델(`hbs_station`)이 그 타입의 이름을 다시 내보내지 않아 이 크레이트의 시험이 그 값을 지을 수 없다.
