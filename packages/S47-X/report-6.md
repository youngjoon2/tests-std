# S47-X 6단계 보고

- rev: 15 | package: S47-X | status: done
- branch: pkg/S47-X | commit: d793800fff2bdeccba120ab2bcb9df92dc0ce0ef | gate: PASS

## 변경 요약

### 판정 86절 수정 회차

- A-F1·B-F2 고침, cb86a789. 같은 턴의 도구 종류·위치·제목을 권한 요청까지 누적한다. 요청에 ID만 보내는 손 대화에서 앞선 실행 종류가 한 번 허용으로 바뀌면 실제 거절 응답 대조가 실패한다. 별도 시험은 위치를 빠뜨린 갱신, 명시적으로 비운 위치, 처음 보는 종류와 새 턴을 구별한다.
- A-F3 고침, cb86a789. DUT 사본의 허용 목록은 features와 var의 값이다. 원본과 사본의 손 바이트, 새 변수·보호 키·가림 줄의 편집, 가림 칩을 검증했다. 실장비 표지, 경로 또는 주석을 사본에 쓰거나 수락 뒤 원본의 CRLF·비공개 값을 바꾸면 시험이 실패한다.

- **A-F4, B-F1, E-F3** · dc2eedc9. 손 대화록을 실제 각본 상대와 주고받아 판 불일치, 인증 필요, 열린 턴의 EOF와 자식 회수, 미지원 메서드, 중복 요청, 거절 없는 선택지, 취소·종료 뒤 권한, 영구 허용 선택 거부와 바깥 위치 거부의 응답을 대조했다. 요청 등록 한도 경계와 중복의 우선순위를 단언한다.
- **B-F3** · dc2eedc9. 지식 v2의 일곱 선언 종류와 아홉 값 종류, 비지 않은 정적 입력, 쪽·검사·계획·도구 오류를 손 바이트로 고정했다. 계산 결과나 응답 형식이 바뀌면 서로 다른 손 기준에서 실패한다.
- **B-F4, E-F2** · dc2eedc9. ACP 필드·메서드와 지식 MCP 필드의 소유권을 wire에 뒀다. 세션과 프롬프트 직렬화는 원시 확장값을 보존하며, 감독 시험의 기대 바이트는 fixture에서 온다. 이 커밋의 핵심 gate는 통과했다.

- **A-F2, E-F4** · f191f551. 비어 있는 시험 폴더의 재분석 지점을 열린 핸들·경로·결과 읽기의 세 입구에서 거부한다. 같은 파일에 붙인 두 이름에서는 제안 바이트를 읽지 않는다. 길이가 같은 다른 폴더의 온전한 표지를 복사하면 정리가 거부되고 증거 파일도 남는다. 미회수·회수 실패와 회수된 비정상 종료를 따로 검증했다. 기존 시험 수를 13개로 정정했다.
- **C-F1, C-F2** · f191f551. 표 배열 원소와 여러 줄 값의 범위, 새 TOML·스크립트 블록 소속을 양쪽에서 결정한다. 부분 수락 결과를 다시 읽어 사본과 의미 경로를 대조한다. 새 머리 없이 자식만 고른 경우, 새 원소의 자식과 인접한 기존 배열 편집을 분리한 경우, DUT의 둘째 원소 안에서 값만 바뀐 경우가 각각 회귀 시험이다.
- **C-F3** · f191f551. 실제 앱 분석기를 망가진 step과 정상 step에 적용했다. 그대로인 기준 진단과 바뀐 소속의 진단을 구분하여 정상 조각을 수락하고 오류 줄을 포함하는 조각은 막는다. TOML도 기준 파일의 같은 범위와 진단을 대조한다.
- **C-F4, D-F5** · f191f551. 문서 변경·닫기와 비동기 비교 완료 때 기준 판을 검사한다. 낡은 행은 앞뒤 바이트를 유지하고 두 언어의 상태를 보이며 개별·전체 수락이 꺼진다. 바로 수락한 편집의 새 판은 따로 추적해 남은 위험 조각을 다시 비교한다. 실제 각본 상대 → 일괄 수락 → 남은 한 조각 확인 → 되돌리기까지 핵심 gate에서 검증했다.

- **C-F5, E-F1** · 5f851212. 역할을 끈 뒤 다음 호출까지 step과 그룹, 반복을 지나 누적한 대기를 비교한다. 조건 대기는 모름으로 남긴다. 손 사례 다섯 행을 읽어 벤더 호출 증가, 관측 약화와 일반 대기 변경을 구별했다.
- **C-F9, D-F3, D-F8** · 5f851212. 실제 선택한 DUT의 17 V와 그룹 매개변수 16 V를 거부하고 원본을 보존한다. 읽기·그룹·코드 명령의 선언과 차단 이유를 검증했다. 팩 상태와 호스트가 만든 작성 오류에는 두 언어의 표시가 있다.
- **D-F1, D-F2, D-F6, E-F5** · 5f851212. 경로를 읽었을 때와 검사 결과가 왔을 때 단추 상태를 바꾸고 인증 요청에는 재시도할 이유를 표시한다. 거부·낡음·위험 상태와 꺼진 단추 사유를 두 언어로 대조한다. 번역 쌍의 치환 인자가 어긋난 경우를 거부한다.
- **D-F4, D-F7** · 5f851212. 창 없는 대화·검토 패널이 실제로 그린 사용량·위험·사용 불가 글을 한국어·영어에서 수집했다. 같은 턴·화자의 연속 조각을 합치고, 한도를 넘는 응답에서도 요청과 상대 구분을 보존한다.
- **C-F13** · 5f851212. 검사된 저장 입력의 물리 테스트 줄에서 명시 id를 읽고 사본 누락·해시 불일치·위치 오류를 보고한다. JUnit·CSV의 영문 기계 철자, 연습 및 실행 수준 오류를 포함한 수, 같은 해시의 경로 여럿, 탭·CR·LF와 빈 판정을 손 기준과 비교했다. 핵심 gate 통과.

3절 수정 커밋은 d793800fff2bdeccba120ab2bcb9df92dc0ce0ef이다.

- **A-F5** · Codex CLI에 네이티브 exe만 허용한다. 설정과 띄우기의 두 입구에서 다른 확장자를 거부한다.
- **A-F6, E-F15** · 강제 종료로 회수·정리를 거치지 못하면 가린 스냅샷과 사본이 남을 수 있다는 한계를 두 계약에 적었다.
- **A-F7** · 창 없는 Studio 확인 창의 프로그램, 인수와 Codex 환경값을 실제 각본 상대의 일지와 대조했다.
- **A-F8, B-F5** · 실행 중인 지식 서버의 원본을 교체한 뒤에도 처음 응답 바이트를 돌려준다. 두 권한 카드의 선택 응답과 Claude 전용 메타를 손 fixture로 검증했다.
- **B-F6, B-F7** · 초기화 응답의 판·능력·서버 정보, 완료 알림 전 질의 거부, 도구 목록의 이름·입력 스키마, 정상 빈 쪽과 범위 밖 도구 오류를 손 대화로 대조했다.
- **B-F8** · 실제 이스케이프된 프레임 한도에 맞춰 목록을 항목 경계에서 나눈다. 단일 항목도 들어가지 않으면 이름과 entry_frame_limit을 보낸다.
- **B-F9** · 절대 스냅샷 경로 하나만 받는다. 중복·추가·누락 및 상대 경로를 시험한다.
- **B-F10, B-F11, B-F12** · 판만 선언한 ACP 응답을 받고 지식 스냅샷 판을 본문보다 먼저 검사한다. wire가 소유하는 프로토콜과 정적 입력을 계약에 적었다.
- **C-F6, D-F11** · 다음 실행에서 새로 위험해진 줄의 수락 뒤 위치와 확인한 입력 해시를 쓴다. 위험과 무관한 조각과 같은 줄 번호의 다른 파일을 구별한다.
- **C-F7, C-F8, E-F9** · CR·LF만 바뀐 조각도 보인다. profile.cases의 보호된 이름 바꾸기·삭제·추가를 실제 시험에 넣었다. interaction.tsv의 양쪽 언어와 명령 ID도 검증했다.
- **C-F10, C-F11, C-F12** · 아래로 이동과 역할 선언 추가가 각각 한 걸음으로 되돌아간다. 단위 공백, BOM만 있는 문서의 뿌리, 표시 후 바뀐 문서판을 시험했다.
- **D-F9, D-F10** · 첨부와 권한 칩 언어를 다시 그린다. 작성 검색어와 유효한 선택은 전환 뒤에도 남고 글꼴 변경만으로 선택기를 다시 만들지 않는다. 다섯 검토 키와 취소, 두 카드의 선택 및 셸의 검토 명령을 창 없는 시험에서 보냈다.
- **D-F12, D-F13** · 붙임 범위·현재판과 붙인 판, 여러 줄 입력을 연결했다. 상대가 확인한 모델과 모드만 에이전트별로 저장·복구한다. DUT 미선택·역할 미선언·한계 없음과 선언된 한계를 구별한다.
- **D-F14, D-F15, D-F16** · 대화 행을 고정 높이로 가상화했다. 구조 작성 메뉴의 영어·한국어 레이블과 카드에서 Tab으로 작성 단추에 이르는 초점 순서를 검증했다. 글꼴·DPI별 넘침은 소유자 확인 필요다.
- **E-F6, E-F7, E-F8** · 구현한 순수 내보내기와 뒤 단계 CLI 행을 구별했다. 설정 번호 10과 아홉 키, 카탈로그·wire·텍스트·실행·기록 공개 표면과 소유권을 명세에 맞췄다.
- **E-F10, E-F11** · 각본 실행 파일과 지식 서버를 testBins에 넣고 층 도달 규칙을 보강했다. wire의 serde derive 승인은 판정 86절에 기록됐다.
- **E-F12, E-F13** · 옛 꾸러미 주석을 없앴다. 고정 인수·환경값의 근거와 실행 확인 범위를 적고 지식 서버 인자 소유권을 한 곳에 뒀다.
- **E-F14** · CLI 목록과 화면의 팩 상태가 함께 명시 허용을 쓴다. CLI 기준도 같은 낱말을 검사한다.
- **E-F16** · 스냅샷 16 MiB, 프레임에서 받는 원문 바이트·물리 줄 한도와 unavailable의 구체적 이유를 시험한다.
- **E-F17** · 다음 일곱 시험이 검출하는 변이를 기록했다.

| 시험 | 검출하는 변이 |
|---|---|
| a_watch_that_forbids_excess_current_gets_weaker_only_as_its_threshold_increases | 과전류 문턱 비교 방향을 뒤집음 |
| an_authored_empty_step_keeps_its_diagnostic_until_its_first_child | 빈 step의 진단을 미리 지움 |
| configuration_sends_only_the_current_peer_choice_and_replaces_its_list | 상대가 교체한 선택지를 계속 보냄 |
| duplicate_cancellation_depends_on_response_state_not_caller_polling | 호출자의 폴링 여부로 중복 취소 가능 상태가 바뀜 |
| only_the_two_declared_language_codes_select_a_language | 대소문자를 무시하고 언어 코드를 받음 |
| root_positions_and_duplication_preserve_comments_bom_endings_and_one_undo | 뿌리 삽입·복제 때 BOM·주석·줄끝을 잃거나 따로 되돌림 |
| unparsable_target_and_protected_table_rename_cannot_be_applied | 해석할 수 없는 대상이나 보호 표 이름 변경을 수락함 |

### 처음 보고

S6-D1에서 AST와 수용 기준의 관계, Claude와 Copilot 실행 파일의 대상, Codex 전용 로그인 안내를 정리했다. 사용량이 없을 때의 문구를 판정 64절 K22와 ux 8.1절에 맞췄다.

- **C1 고침.** 실행 확인 단추, 모니터의 수동 폼, 기록 삭제 거부가 원인을 한 번만 감싼다. disconnected_bench_keeps_one_unavailable_reason_on_confirmation, typed_verb_uses_the_current_revision_and_an_old_button_cannot_send, clicking_the_visible_history_row_while_its_replacement_is_being_built_opens_its_folder가 두 번 감싸는 변이를 검출한다.
- **C2 철회(83.1).** 현 계약의 검증 수준은 declared와 self_simulated다. 미지 철자는 원문을 표시한다. 실장비 두 수준의 생산자가 생기면 철자·기록·화면 대응을 한 커밋에 넣는다. 이 한계를 hbs_record.md의 VerificationLevel 표에 붙였다.
- **C3 고침.** 팩의 미지 철자는 원문 앞 공백 하나로, 확인된 내용 허용은 명시 허용으로 그린다. known_grant_and_unknown_pack_state_have_separate_labels가 두 경우의 오표시를 검출한다.
- **C4 고침.** 벤치 패널에서 통전 기록부를 읽어 남은 채널과 역할을 표시한다. 다시 읽기와 읽기 실패 이유도 표시한다. ledger_lists_saved_channel_names_without_connecting_and_keeps_read_failures_visible가 연결 전 채널 누락과 손상된 파일을 빈 장부로 보이는 경우를 검출한다. 기계 저장소 시험에서 남은 이미지 의도를 채널로 세지 않는지도 확인한다.
- **C5 고침.** 오른쪽 DUT·벤치·대상 고르기 세 단추는 세션이 선택을 막는 이유를 각각 표시한다. status_pickers_inspect_saved_inputs_and_changing_live_wiring_requires_a_human이 표시 글과 활성 여부를 확인한다.
- **C6 계약 확인.** 벤치 근거 응답은 시계 이름만 담고 개별 값을 읽은 시각이 없다. 세션의 유휴 기한은 개별 값의 측정 시각이 아니다. 채널 행에는 시계도 없다. hbs_view_bench.md에 이 제약을 기록했고, rendered_connection_device_and_unwired_channel_keep_their_origin_and_authority가 엔진 시계 이름만으로 나이를 계산하는 변이를 검출한다. 모니터의 시각 있는 표본은 별도 경로에서 나이를 계산한다.

2절의 실행·디버그 패널명, 여덟 명령의 이름공간, 두 양식의 Escape와 상태 표시줄의 오른쪽 배치를 수정했다. 나머지 행의 판단과 요청은 아래에 있다.

계약 41에서 지식 통로를 제품 작업공간으로 가져왔다. 서버의 줄 읽기·종료·초기화·식별자 보존을 건지고, 카탈로그 판 1의 도구를 판 2의 고정된 입력과 쪽 조회로 교체했다. S6-N4에서 check와 plan의 정적 계산을 연결했다.

계약 42에서 hbs_agent를 옮기고 ACP의 턴·취소·권한 사건, 띄우기 경로와 인수, 프로세스 소유를 이어받았다. 사본의 Windows 핸들 기능은 판정 83.2에서 승인했다. 계약 13·23·25는 원래 판을 요구하는 편집 묶음, 변경 전후의 DUT 키 경로와 보호 분류, 전개된 계획에 귀속할 영향과 미해석 위치를 정의했다.

계약 42·49·36에서 옛 대화 패널을 옮겼고, 대화·검토가 읽는 공유 모델과 검토 뷰를 작업공간에 넣었다. 띄우기 확인은 그 창에서 본 프로그램·인수·격리 옵션이 든 실행 줄 하나에 묶인다. 계약 49의 조립 입력은 설치한 엔진 옆의 지식 실행 파일과 Local AppData의 대화 상위 폴더를 정한다. 계약 36은 사람이 수락한 위험 줄과 실행 입력의 파일·다이제스트 대조를 제공한다.

S6-N2가 두 실행 계획의 전개된 줄에서 통전·피크·감시 약화·자원 해제 누락·비가드/벤더 호출을 비교한다. 단위가 동등하거나 관측이 강화된 반대 사례, 원인이 되는 줄과 미해석 위치도 검사했다. 판정 84절의 언어·작성 작업 순서와 두 언어의 고정 어휘 제안을 plan-6.md에 더했다.

S6-N3(7888c054)에서 원문 줄 조각을 선택한 결과와 한 번 되돌린 결과를 손 바이트와 대조했다. 혼합 줄 끝·BOM·문서 끝의 개행 변화도 범위에 포함한다. S6-C-LANG(c588d095)은 설정 10 language, 처음과 비어 있을 때의 en, ko 선택·저장·되돌림, 두 언어의 고정 어휘와 CLI 언어 선택 계약을 추가했다. 두 커밋 모두 핵심 gate를 통과했다.

S6-G-LANG(1b8a3d87)은 두 창이 같은 설정 판을 받아 모양의 첫 항목과 열린 명령 팔레트, 새 대화의 띄우기 확인과 검토 화면의 글을 같은 표시 언어로 그린다. 기존 화면 전체와 CLI는 S7-G-LANG·S7-N-LANG에서 마감한다.

S6-G1(b457f4ff)은 대화 열기와 턴을 각각 한 번 쓰는 표에 묶었다. 사용량 미제공·실제 제공, 취소 요청·확정, 한 번 권한과 에이전트가 기억하는 선택을 구분하고, 양쪽 언어의 표제와 사용자가 쓴 글·상대 원문을 분리한다. 대화 이력은 256행·2 MiB 안에서 온전한 행 단위로 보관하고 생략 수를 남긴다.

S6-N4의 조회 경로는 레지스트리와 선택한 DUT에서 공개 선언만 스냅샷으로 보낸다. 역할 결합은 결합됨, 결합 안 됨, 정보 없음의 세 값이다. 조회 커밋의 핵심 gate가 통과했다.

S6-N5에서 승인된 Windows 바인딩으로 편집 사본과 지식 스냅샷을 분리하고 턴이 끝난 뒤 원본과 대조한다. 프로세스 회수가 확인된 뒤 소유한 사본과 스냅샷을 정리한다. Windows의 HRESULT에서 원래 Win32 오류 번호를 꺼내 빈 디렉터리 열거가 정상 종료되도록 했다.

S6-G2는 공통 줄 사이의 변경을 앞뒤 의미 단위에 연결한다. DUT의 보호된 키와 여러 줄 값, 명시한 벤치 한 장비의 드라이버 값, 낡은 문서 판을 검사한다. 벤치 사본에는 선택한 장비의 드라이버만 내보내고 수락 시 원본 드라이버 값 토큰만 교체한다.

S6-G3에서 대화 입력·권한·취소와 상대가 내놓은 설정 선택지를 연결했다. 선택지가 없거나 알 수 없는 형식이면 원문과 상태를 남긴다.

S6-G4는 가상화한 조각 목록과 선택한 조각의 원문·제안·위험·거부 이유를 보인다. 위험 조각 확인, 취소, 개별·전체 거절과 남은 안전 조각의 모두 수락은 같은 검토 판에 묶인다.

S6-G5는 수락한 통전 추가·최고 설정 증가의 변경 줄을 다음 실행 설정에 표시한다. 사용자가 취소하면 확인을 폐기하고 해당 변경의 확인 의무는 남긴다. 판정 83.3의 팔레트 키는 처음 연 문맥의 실제 GPUI 키 바인딩을 읽어 표시한다.

S6-G6 사용자가 확인한 ACP 세션을 대화·검토 패널에 연결했다. 선택한 원문의 판을 고정하고 사본만 건넨다. 일괄 수락과 개별 위험 확인 뒤에 문서 모델을 통해 편집하고, 다음 실행 전에는 그 줄을 사람이 확인한다.

S6-C-AUTHOR 빈 원문과 선택한 줄의 앞·뒤·자식 위치에 삽입하는 계약, 블록 복제와 한 걸음 되돌리기, 작성 기준 파일을 커밋했다.

S6-G-AUTHOR 원문 줄의 오른쪽 메뉴, 단계 카드, 팔레트를 같은 문서 편집 경로에 연결했다. 선언·타입·단위·범위·DUT 한계를 제시하고 변경 전후 바이트를 확인한 뒤 한 번 반영한다.

S6-N4 85.1에서 허용한 digest만 사용해 같은 파서·계획기의 진단과 시간선을 응답한다.

S6-N4는 공개 선언과 받은 원문으로 같은 정적 계획기를 사용한다. S6-END에서 외부 import의 위치와 사유를 확인하고 대화·검토·실행 경계를 문서화했다.

## 수용 기준별 근거

| 기준 | 결과와 시험 |
|---|---|
| ACC-6.1 | a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation. 한 각본의 권한, 편집 사본, 일반·위험 수락, 저장과 사용자 시뮬레이션 기록을 대조했다. |
| ACC-6.2 | only_public_role_facts_leave_the_profile_and_bindings_stay_three_valued는 가린 표지를 검사한다. typed_snapshot_binds_pack_units_and_dut_limits_after_roundtrip과 child_checks_and_projects_the_exact_submitted_text는 한계·단위·원문 해시·원문 위치·5 ms 길이를 검증한다. line_budget_is_bytes_without_bom_or_crlf_and_missing_declarations_are_named는 없는 선언이나 줄 한도를 무시하는 계산을 잡는다. an_import_outside_the_snapshot_retains_its_exact_source_location은 읽을 수 없는 import를 진단 없이 생략하는 변이를 검출한다. |
| ACC-6.3 | child_serves_the_immutable_page_and_refuses_an_execution_tool과 scripted_session_reviews_only_the_copy_refuses_execute_and_cancels_once가 양 프로토콜의 실행 거부를 검증한다. 별칭을 쓴 시험 코드의 read_input도 gate가 knowledge-files-digest 위반으로 거부했다. G6 조립 시험은 사용자가 실행하기 전 실행 모델과 장비 세대를 단언한다. |
| ACC-6.4 | protected_toml_keeps_its_bytes_when_adjacent_variables_are_accepted_and_undone. 보호 키가 수락되지 않고 허용된 편집을 한 번 되돌리면 같은 바이트가 된다. |
| ACC-6.5 | group_body_and_profile_variable_changes_are_attributed_to_the_expanded_line, the_deleted_observer_looser_window_tolerance_and_shortened_discharge_wait_are_marked, an_unreleased_stream_and_a_new_unguarded_call_are_detected_independently. 위험 종류, 위치와 반대 사례를 비교했다. |
| ACC-6.6 | 소유자 화면 확인 필요. 주 창과 설정 창의 언어 전환, 첨부·권한·취소, 한국어 조합, 검토 행의 초점·되돌리기, 빈 프로젝트에서 키보드·값 폼으로 작성 후 저장·실행. |

saved_current_input_opens_one_session_and_reuses_the_selection은 취소 전후 빈 엔진 기록과 확인 뒤 시작 요청 하나, 재실행의 동일한 선택을 검사한다. a_prompt_cannot_be_replayed_after_cancellation_different_inputs_or_a_different_mode는 입력·취소·모드 변경 뒤 이전 확인의 재사용을 검출한다. debug_shortcuts_follow_the_originating_focus_context는 셸 밖에서 가짜 디버그 키를 보이는 변이를 잡는다.

risk_needs_an_individual_confirmation_and_rejecting_a_row_removes_it_from_bulk는 위험 개별 확인 생략, 확인 취소 뒤 수락 사건, 제외한 조각의 재등장, 이전 판의 거절이 새 판을 지우는 변이를 검출한다.

korean_composition_enter_and_shift_enter_leave_only_the_explicit_submit은 IME 확정·줄바꿈이 전송으로 바뀌거나 사용자 전송이 두 번 일어나는 변이를 잡는다. config.script는 실제 파이프에서 제안된 값만 요청으로 나가고 명시적인 거부와 뒤따른 선택지 알림이 구분되는지 확인한다. 실제 에이전트 로그인과 화면 실측은 소유자 확인 필요다.

protected_toml_keeps_its_bytes_when_adjacent_variables_are_accepted_and_undone는 보호 한계가 모두 수락에 포함되거나 한 번의 되돌리기로 BOM·혼합 개행이 복원되지 않는 변이를 잡는다. explicit_bench_attachment_maps_only_its_selected_driver_back_to_the_original은 가린 표지 유출·배선 추가·이웃 주석 삭제를 검출한다. all_skips_a_risky_step_and_rechecks_the_combined_text는 위험 조각의 일반 수락과 결합 뒤 정적 검사 생략을 잡는다. an_unresolved_line_blocks_its_own_step_and_repairing_that_step_is_allowed는 한 step으로 묶어야 할 추가·삭제가 분리되거나 별도의 정상 step까지 막히는 변이를 잡는다. 이 시험의 계획 위험 입력은 주입값이다. G6의 조립 시험이 실제 프로젝트의 바인더와 화면을 잇는다.

scripted_session_reviews_only_the_copy_refuses_execute_and_cancels_once는 감독한 ACP 자식에게 session/new·한 번 허용·실행 거절·다음 턴 취소를 보내고 실제 요청 전체를 손 대화록과 대조한다. 원본을 고치는 경우, 취소를 거절로 보고하는 경우, 회수 뒤 사본이나 지식 파일이 남는 경우에 실패한다. collection_compares_only_the_copies_with_their_attached_revision은 기준 판 변경, 잘못된 UTF-8·없어진 파일을 수정 제안으로 취급하는 변이를 검출한다.

ACC-6.2의 조회 시험 only_public_role_facts_leave_the_profile_and_bindings_stay_three_valued는 가린 표지 유출과 결합 정보 없음이 false로 바뀌는 변이를 검출한다. child_serves_the_immutable_page_and_refuses_an_execution_tool은 실제 stdio 자식의 손 입력과 응답을 대조해 쪽의 내용 누락과 실행 도구 허용을 검출한다. 받은 원문의 다이제스트, 정적 진단과 시간선은 아래 S6-N4 시험에서 다뤘다.

- only_the_current_turn_can_update_usage_answer_permissions_or_confirm_cancellation은 누락 사용량을 0으로 채우거나 다른 턴의 응답이 되살아나는 변이, 권한의 재사용과 항상 허용을 잡는다. history_bounds_keep_whole_messages_and_the_previous_snapshot은 상한 초과로 글이 중간에 잘리거나 보관하던 이전 판의 내용까지 달라지는 변이를 잡는다.

- choosing_language_updates_both_open_windows_without_translating_the_query는 열린 팔레트에서 영어 명령을 찾은 뒤 설정을 한국어와 영어로 전환한다. 두 창 중 하나만 낡은 글을 보이거나 사용자의 검색어를 지우는 회귀를 잡는다.

- accepting_one_step_preserves_every_other_byte_and_one_undo_restores_its_basis는 선택하지 않은 이웃까지 고치거나 되돌리기가 나뉘는 회귀를 잡는다. accepting_several_fragments_handles_bom_only_eof_and_changed_endings는 BOM뿐인 원문과 마지막 개행의 손실을 잡는다.
- each_word_in_both_ux_tables_has_its_declared_translation은 ux 3절 두 표 전체의 영어·한국어 철자와 순서를 대조한다. language_picker_changes_only_its_root_key_and_default_keeps_invalid_raw_text는 모르는 설정값의 유실과 다른 키·주석·줄끝이 함께 저장되는 회귀를 잡는다. a_font_write_from_the_settings_window_is_painted_by_both_windows는 언어를 앞에 둔 Tab 순서에서 실제 글꼴 편집이 양쪽 창에 반영되는지도 검사한다.

S6-N1의 the_hand_snapshot_has_one_encoding_and_exact_typed_values는 손 값과 손 바이트를 양방향으로 대조한다. a_page_cannot_drop_an_entry_or_lose_its_snapshot_identity는 130개를 64·64·2로 읽어 같은 머리와 정확한 전체 순서를 단언한다. an_unknown_binding_is_distinct_from_an_unbound_role_and_an_unselected_profile은 미선택·미확인·미결합이 섞이는 회귀를, structural_private_fields_a_duplicate_or_an_unknown_version_are_refused는 비공개 필드·중복·다른 판·잘못된 해시의 수락을 잡는다.

- a_replaced_dismissed_or_consumed_launch_ticket_cannot_open_a_session은 변경·취소·재사용한 확인으로 실행 줄을 얻는 변이와 확인 뒤 실행 줄을 다시 조립하는 변이를 잡는다.
- changed_or_contradictory_bytes_cannot_reuse_the_review_of_an_imported_file은 가져온 파일을 목록에서 빼거나 같은 경로의 충돌하는 다이제스트 가운데 첫 값만 비교하는 변이를 잡는다.
- the_knowledge_server_follows_the_installed_engine_and_copies_follow_local_app_data는 엔진과 다른 곳에서 지식 실행 파일을 찾거나 대화 사본을 Roaming에 두는 변이를 잡는다. 설치 위치 누락, Local AppData 조회 실패와 상대 경로도 각각 확인한다.

hand_turn_retains_speaker_content_and_rejects_execute_even_with_a_permission_card는 ACP 발화자와 내용 누락, 권한 카드로 실행 요청을 허용하는 변이를 검출한다. profile_edits_check_both_paths_even_for_renames_and_mixed_selections는 변수 이름 변경·테이블 이동·보호 한계의 삭제와 다중 행 features 변경을 실제 TOML에서 검사한다. 바뀐 값만 보고 삭제된 보호 키를 놓치거나 주석의 글을 설정으로 잘못 읽으면 실패한다.

tools_require_initialization_and_only_reveal_the_requested_declarations는 악수 전 도구 수락, 쪽 위치 무시, execute 추가를 검출한다. malformed_snapshot_refuses_the_handshake_and_keeps_the_cause는 읽기 실패 때 악수가 성공하거나 원인이 사라지는 변이를 검출한다. 자동 수용 근거는 위 표에 모았다.

a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation은 각본 상대가 권한을 청한 동안 사본에만 변경한 두 step을 실제 앱에서 검토한다. 안전한 조각과 통전 조각의 분리, 원본 저장 전후의 손 기준 바이트, 한 번 되돌리기, 사용자 시뮬레이션 기록, 대화 폴더 정리 누락을 잡는다. closing_one_session_keeps_another_and_refuses_a_replaced_directory는 이름이 같은 교체 디렉터리나 다른 세션이 지워지는 변이를 잡는다.

구조 편집 시험 27개가 통과했다. BOM, 혼합 개행, 마지막 개행 없음, 주석 소유를 바꾸거나 이름이 같은 테스트를 복제해도 성공시키는 변이를 잡는다.

keyboard_authoring_from_empty_project_matches_the_handwritten_scenario는 빈 프로젝트에서 실제 키보드 사건으로 기준 원문을 만들고 단위 없는 값 거부, 취소·복제·이동·삭제, 저장 전후와 한 걸음 되돌리기를 단언한다.

child_checks_and_projects_the_exact_submitted_text가 CRLF 원문 해시·5 ms 계획 시간과 미해석 원문을 실제 자식 프로세스에서 대조했다. 별칭을 통한 read_input 호출도 layers gate에서 거부되었다.

## 설계 결정과 이유

carry-5.md의 화면 결함은 판정 82·83절에서 결정한 코드 변경과 UX 문서 정정 분담에 따랐다.

## gate 출력

판정 86절 수정 최종 커밋 직전의 핵심 gate 요약이다.

    [gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

S6-END를 포함한 각 구현 커밋의 핵심 gate가 위 마지막 줄로 끝났다.

## 계약과 다른 점, 남은 것

실제 에이전트 연동·로그인·MCP 상속은 소유자 확인 필요다. Windows 화면과 한글 IME는 소유자 확인 필요, 실제 벤치는 실장비 미검증이다.

## 의존성과 lock 변경

S6-N4에서 승인된 hbs_files::digest와 기존 순수 크레이트를 연결하고 작업공간 Cargo.lock을 갱신했다. 외부 패키지 추가는 없다.

S6-G6는 기존 hbs_wire에 가린 지식 투영을 모아 앱과 서버가 같은 값을 사용한다. 작업공간·검토 모델·뷰와 앱의 내부 크레이트 의존이 바뀌어 Cargo.lock도 갱신했다. 추가 외부 패키지는 없다.

S6-N5의 hbs_agent는 83.2의 Windows 기능 일곱과 기존 hbs_text를 사용한다. 감독 시험에 작업공간의 hbs_testkit 및 futures executor 개발 의존을 사용한다. 새 외부 패키지나 판 변경은 없다.

계약 41은 기존 hbs_wire·hbs_rpc와 작업공간의 serde_json을 쓴다. hbs_wire의 기존 serde에서 derive 기능을 쓴다. Cargo.lock에 복귀한 hbs_knowledge_mcp 작업공간 패키지가 추가되었다. 외부 패키지 판은 바뀌지 않았다. 계약 42는 복귀한 hbs_agent를 작업공간에 더하고 이미 고정된 hbs_rpc·hbs_wire와 serde_json을 사용한다.

복귀한 대화 뷰와 새 검토 뷰는 기존 gpui와 hbs_ui 및 공유 모델을 쓴다. 새 hbs_assist는 gpui와 hbs_agent를 쓴다. 가져온 세 크레이트의 원천은 같은 저장소의 legacy/crates와 pre-pivot 이력이다. 이 계약들에서 외부 구현을 새로 복사하지 않았다.

## 리드에게 요청

wire 필드 원장의 병합 정리 때 strictMcpConfig, claudeCode, options, isError, inputSchema, reason, detail을 현재 소유 목록과 대조한다.

- 판정 86.3의 전송 이름 목록 반영은 주도 세션 몫이다. 아래에는 분할 멤버·메서드·판별값과 기준 파일에 나온 중첩 키를 함께 적었다.
  - ACP · agentCapabilities, agentInfo, agent_message_chunk, agent_thought_chunk, allow_always, allow_once, amount, authMethods, available_commands_update, code, compaction_summary_chunk, compaction_update, completed, config_option_update, content, cost, currency, current_mode_update, delete, description, diff, edit, entries, error, execute, failed, fetch, in_progress, info, initialize, kind, line, locations, mcpServers[].args[], mcpServers[].command, messageId, move, name, newText, notice, oldText, optionId, options, other, params, params.options, params.options[], params.options[].kind, params.options[].name, params.options[].optionId, params.sessionId, params.toolCall, params.toolCall.kind, params.toolCall.locations, params.toolCall.locations[], params.toolCall.locations[].path, params.toolCall.title, params.toolCall.toolCallId, params.update, params.update.content, params.update.cost, params.update.cost.amount, params.update.cost.currency, params.update.entries, params.update.locations, params.update.sessionUpdate, params.update.size, params.update.title, params.update.used, path, pending, plan, priority, prompt, prompt[], prompt[].name, prompt[].text, prompt[].type, prompt[].uri, protocolVersion, read, reject_always, reject_once, resource_link, result, result.agentCapabilities, result.protocolVersion, result.sessionId, result.stopReason, search, session/cancel, session/new, session/prompt, session/request_permission, session/update, sessionId, sessionUpdate, session_info_update, severity, size, status, stopReason, switch_mode, terminal, terminalId, text, think, title, toolCall, toolCallId, tool_call, tool_call_update, type, update, uri, usage_update, used, user_message_chunk, warning
  - 지식 MCP · arguments, body, bound, code, content, data, diagnostics, entries, error, excerpt, initialize, item, kind, length, line, name, nanoseconds, next_offset, notifications/initialized, offset, params, ping, plan, protocolVersion, range, registry_digest, registry_generation, result, source_digest, tests, text, timeline, tools, tools/call, tools/list, total, unknown, value, verb
  - 지식 v2 기준의 멤버 · action, allow_unguarded, body, bound, category, class, code, commands, conflicts, data, declared, default, device_type, devices, diagnostics, driver, effects, entries, error, feeds, groups, help, host_only, id, item, jsonrpc, kind, length, limit, limits, line, links, major, max_current, maximum, message, minimum, name, nanoseconds, needs, needs_groups, next_offset, nominal, offset, origin, outputs, pack, packs, pair, parameters, params, per_channel, pins, plan, poll_period, primary, profile, range, readings, registry_digest, registry_generation, required, role, roles, safe, safe_order, selected_profile, setup, skipped, snapshot_version, source, source_digest, static_input, streams, switches, teardown, tests, timeline, timing, title, total, type, typical, unavailable, unit, units, unresolved_effect_lines, value, value_type, vendor, vendors, verbs, watches

판정 85.1에서 hbs_files::digest 의존을 승인했다. 새 뿌리 표면을 추가할 때 knowledge-files-digest의 금지 목록도 함께 늘린다.

아래 UX 제안은 83.3에서 판정했다. 실행·디버그 이름, 오른쪽 선택기와 꺼진 이유, 여덟 팔레트 이름과 문맥에 맞는 키, 두 모달의 Escape 및 명시 허용은 코드 몫이다. 나머지 UX 글과 설계 16장의 사용량은 병합 때 주도 세션 몫이다.


- **패널 이름.** 현재 실행 패널의 디버그 동작은 실행 상태에 따라 같은 자리에서 바뀐다. 실행 패널 이름은 `실행·디버그`로 맞추고, 명령 도움말·인자 폼은 같은 선택과 폼을 공유하는 오른쪽 `명령` 패널의 두 내용으로 ux 표에 적기를 제안한다.
- **벤치·DUT 편집.** 두 파일의 원문과 `설정 항목`이 같은 문서 판·저장·되돌리기를 공유한다. ux의 가운데 탭을 ‘가운데 문서 탭의 하위 보기’로 명시하고, DUT의 레일·한계·역할은 한 목록에서 구분해 보이는 형태를 허용하기를 제안한다.
- **상태 표시줄.** 대상 선택 3개를 오른쪽에 두고 꺼지는 이유를 표시하는 코드 변경 대상으로 두었다.
- **명령 팔레트.** 여덟 명령에는 소속 기능의 이름을 붙이고, 문서의 키 표시는 키맵에 실제 바인딩이 있는 명령의 현재 문맥에서 제공하도록 제안한다. 초점이나 실행 위치에 따라 효력이 다른 디버거 키를 탭 명령의 전역 단축키처럼 안내하지 않아야 한다.
- **벤치 패널과 신원.** 연결·무장·안전 명령은 세션 전체에 적용되므로 단추 줄을 유지하는 편이 적용 범위를 정확히 보인다. 마법사는 기대 신원 입력, 실제 관찰과 대조는 연결 후 근거 행에서 수행한다고 UX의 두 단계를 구분하기를 제안한다.
- **두 양식의 Escape.** 실행 설정과 벤치 설정 마법사에서 각각 기존 닫기와 취소 사건으로 보내는 코드 변경 대상으로 두었다.
- **정지 표시.** 벤치 기한이 보고된 경우만 카운트다운을 표시하고, 기한이 없는 가상 시계 정지는 시계·위치만 보이도록 ux 7.1을 명시하기를 제안한다. 원문 줄 전체의 배경은 선택·진단 배경과 혼동될 수 있으므로 현재 위치의 `▶` 표식을 기본으로 두기를 제안한다.
- **수동 개입.** 결과의 기록 행은 영속 증거이고 모니터는 마지막 요청의 결과와 사건 번호를 보인다. 모니터·실행 패널의 ‘수동 개입’은 기록 사건의 수신 이후에만 해당 상황을 가리킨다고 구분하기를 제안한다.
- **다이어그램.** 반복 회차는 계획의 반복 노드와 실제 정지·기록 프레임에서 구별해야 한다. 시작 지연을 보이는 레인의 `창 이전` 표기와 `정격 하한 미만` 진단은 실제 시간 창·하한 비교 근거가 있는 자리에 한정하도록 ux에 명시하기를 제안한다. 정격 하한을 선언했다는 사실만으로 하한 위반 상태를 표시할 수 없다.
- **팩 폴더.** 절대 경로 입력을 명시적인 폴더 선택 방법으로 문서화하기를 제안한다. 시스템 경로 창에서 안전 키를 받을 수 없는 문제와 별개로, 입력한 폴더와 다이제스트를 검사하고 다시 확인하는 기존 절차가 필요하다.
- **상태 낱말.** 팩의 현재 내용과 허용 핀이 일치하는 경우 ux 3절 ‘허용되지 않은 팩’ 문단의 `명시 허용`을 사용한다. 이를 같은 절의 팩 상태 표에도 포함하기를 제안한다. 설계 16장의 사용량 없음 표기는 판정 64절 K22에 맞게 `알 수 없음`으로 조정할 필요가 있다.

### 계약 42의 승인된 Windows 기능 (83.2)

- 대상은 hbs_agent의 Windows 대상 의존 windows =0.62.2(MIT OR Apache-2.0)이다. 복귀한 사본 소유·정리 코드와 시험에 직접 extern/link 선언이 다섯 곳 있다. 핵심 gate가 ffi 규칙으로 이를 거부했고, 6단계 검토 기준 6d48d88d에서 hbs_agent 시험은 13개였다. 처음 보고의 58개 계수는 잘못되어 바로잡았다(A-F2, E-F4).
- Wdk_Storage_FileSystem 및 Wdk_Foundation은 부모 디렉터리의 열린 핸들에 상대적으로 NtOpenFile·NtCreateFile을 호출하는 데 필요하다. windows 크레이트의 두 함수에 Win32_Security, Win32_Storage_FileSystem, Win32_System_IO가 기능 전제로 적혀 있다. Win32_Foundation은 핸들과 NTSTATUS 변환, Win32_Globalization은 Windows 이름의 ordinal 대소문자 비교에 사용한다. 시험의 재분석 지점 제어도 Win32_System_IO를 사용한다.
- windows 크레이트의 이미 고정된 판을 쓰므로 Windows 그래프에 새 외부 패키지는 없다. 열린 객체의 신원을 고정한 채 생성·조회·정리하는 기존 보장을 지키기 위해 판정 83.2에서 이 일곱 기능을 승인했다. 의존성 대장 반영은 병합 때 주도 세션이 한다.

## 단계 경계

S6-END 핵심 gate의 단계 오류 표지는 두 종류 모두 0건이었다. 실제 에이전트의 계정·MCP 상속, 실물 창과 장비를 통한 확인은 수행하지 않았다. 85.4대로 S7-CX는 이 단계의 병합에 포함되고 7단계에서 검토한다. 전체 gate와 프로토콜·AI 경계 검토, UX 문서 몫은 주도 세션에 남긴다.

REPORT S47-X d793800fff2bdeccba120ab2bcb9df92dc0ce0ef gate=PASS stage=6-RF
