# UXR-L2 보고
- rev: 24 | package: UXR-L2 | status: done
- branch: pkg/UXR-L2 | commit: 42d1dabed8ad145c5bc4c2898a8d72dfb13e2ed5 | gate: PASS

(주도 세션이 옮김: 에이전트가 보고 파일을 쓰지 못해 마지막 메시지의 본문을 줄여 옮겼다. 일은 하위 에이전트 넷 A(한 글 문·원문 표지), B(전환 뒤 남는 글), C1(고정 어휘·금지 이형), C2(문법·문체·꼴)가 나눠 했고, 전수 시험·통합·범위 크레이트 전체 시험(`--no-fail-fast`, 실패 0)·gate·커밋은 구현 에이전트가 했다.)

## 변경 요약
- **Q1 / ACC-7.24.** 화면 쪽 `same` 여섯과 `example.rs`의 암묵 `?`를 없앰(`hbs_runs` `load.rs`·`reviewed_input.rs`에 운영체제 원문 표지, OS 코드 없으면 `시스템의 글 없음`/`No system text`; `hbs_view_run` `panel.rs`의 `off_reasons`, `person.rs`의 `ANSWER_OFF`; `hbs_workspace` `example.rs`의 `system_cause`, `new_project.rs`). `run_inputs.rs`의 `ImportTarget::Unreadable` 세부에 표지. `DOORS`에는 `hbs_link` `command/process.rs`의 둘만 남음(이름 붙은 한계).
- **원문 표지.** `StatusWord`로 일곱 선언(`원문`/`Raw text`, `운영체제 원문`/`OS raw text`, `장비 원문`/`Device raw text`, `해석기 원문`/`Parser raw text`, `팩 원문`/`Pack raw text`, `에이전트 원문`/`Agent raw text`, `엔진 원문`/`Engine raw text`), `RawSource`(`word`, `marked_in`), `LocalizedText::raw_marked`, `ux.md` 3절 표에 행. 옛 꼴(`OS message`, `Engine detail`/`엔진 세부 원문`, `Engine text`, `읽기 원문`/`Reader message`, `신원 원문`/`Raw identity`, CSV 격자 `Original`)을 `{표지}: {글}` 한 꼴로. 결과 행의 엔진 세부와 팩 관리자의 TOML 해석기 글에 표지. `BANNED_PINNED` 지움, 새 시험 `no_old_raw_marker_stands_in_product_code`.
- **Q2 / I9 / 판정 FLOW 4.** 팩 관리자의 메시지 줄·확인 대화상자, 유휴 한계 알림(`IdleCountdown`; 시계 표본 없이 무장한 상태에서 「남은 시간 모름」 줄이 지워지던 결함도 고침), 알림 목록과 상태 표시줄 신호 줄, 조립의 한 언어 알림(앱 폴더, 창 상태, 닫힌 뒤 저장 실패, 다시 읽기 거부, 고르기 물음, 에이전트 출력, 벤치 닫기의 안전 미확인), 뷰들(벤치 편집기·허가·마법사, DUT, 새 프로젝트, 모니터, 문제, 결과, 실행 설정, 단계, 명령, 다이어그램, 설정)의 메시지를 값으로.
- **Q3 / ACC-7.26.** `Product location (verified)`, `Not permitted`, `Explicitly permitted`, `Opening session`, `Unset`, `Pack location`, `Requested`, `Safety plan not stored`, `No selection`을 선언에서. `Document closed` 하나, `Could not save · {}`/`저장하지 못함 · {}`.
- **Q4 금지 이형.** 해시→다이제스트, 편집의 실행 취소·다시 실행→되돌리기·다시 하기, 좌측·중앙·우측·하단→왼쪽·가운데·오른쪽·아래, 무인 허가→무인 실행 허가, 장비 저장 폴더→PC 저장소 폴더, 아니오→아니요, `Endpoint`→`Connection point`, `File finder`→`Find file`, `Source`/`View: Source`→`Source text`/`View: Source text`, 키 편집기 열→`Origin`, `staging place`→`staging folder`. Codex 설명의 한국어에만 있던 문장을 영어에도.
- **Q5 / ACC-7.27.** `hbs_ui::english_noun`으로 영어 단수, 값 뒤 조사(`'{title}' 파일이 …`, `옮긴 자리 {}`), 합쇼체 모두 없앰, 물음·요청 해요체, 줄 번호 `{n}줄`.
- **ACC-7.28 꼴.** 열기 창 다섯을 `hbs_ui::path_window::open_one`으로(`파일 선택`/`Select file`, `폴더 선택`/`Select folder`), 언어 후보 `English`/`한국어`, 크기 `hbs_schema::byte_size`, 사람 글의 `Debug` 꼴 없앰(콤보 상자, 모니터 `Multiline`, 키 등록 실패).
- **문서.** `ux.md` 1절 글·`Source text`·`Origin`·`아니요`가 코드와 같음, 10절의 미정 둘 닫음, 13.3절, 3절 벤치 요청 행의 안내문을 코드의 글로. 용어집에 L1 요청 6의 낱말 여섯, `자리표시자`를 금지 이형(남길 꼴 `자리표시`). 계약 문서 스물 남짓.

## 수용 기준별 근거
1. ACC-7.24: `hbs_cli` `language_sources`의 `the_one_text_doors_are_the_listed_places`(변이: `reviewed_input.rs`에 `same` → 실패). 두 `From`을 잠시 끄고 화면 쪽 크레이트 컴파일 → 오류 없음.
2. ACC-7.25: `hbstudio` `tests/lang/sweep.rs`의 `every_place_of_the_app_is_drawn_in_the_window_language` — 언어마다 앱을 따로 띄우고 플랫폼 글자 체계를 감싼 기록기로 모든 줄(한 언어 약 1,500줄)을 읽음. 허용 목록은 까닭과 함께 시험 안. 돈 곳: 처음 화면, 프로젝트를 연 화면, 패널 열둘, 메뉴 일곱, 팔레트, 보기 셋, 파일 찾기·DUT·벤치·대상 고르기, 키 목록·정보·알림 목록·중단점, 실행 설정 둘, 벤치 마법사, 찾기·바꾸기 줄, 멈춘 디버그의 실행·모니터·결과, 기록된 대화와 검토, DUT 폼, 벤치 편집기, 명령 파일, 저장 안 한 변경의 물음, 설정 창과 범주 셋. 변이 둘 잡힘. 전환 뒤: `tests/lang/switch.rs` 둘, 뷰 `language_change` 넷, packs·dut 시험.
3. ACC-7.26: `vocabulary.rs` 넷과 옛 표지 시험(선언 `StatusWord::ALL`, 용어집 표와 손 목록 일치).
4. ACC-7.27: `grammar.rs`의 단수 시험과 L1 문법 시험을 모든 크레이트로 넓힘(합쇼체 포함).
5. ACC-7.28 앞 셋: 언어 후보 시험 둘, `a_size_is_its_bytes_in_each_language`, 열기 창 시험 셋.
6. 원문 표지: 3절 표와 선언 대조 통과, `each_raw_sender_has_its_declared_marker`, `a_rows_engine_detail_carries_the_engine_marker_in_each_language`, `the_parser_message_and_the_system_words_carry_their_raw_markers`.
7. 새 시험마다의 변이 표(대부분 실제로 돌림; 뷰 `language_change` 넷은 돌렸는지 확인 못 함).
8. 핵심 gate PASS(앞선 두 실패: 옛 합쇼체 기대·`one_language` 손 목록·한국어 기본 선택 넷, 그리고 fmt — 고침).

## 계약과 다른 점, 남은 것
1. 원문 지적을 타입으로 가르기: 하지 않음(범위 밖 `hbs_plan`, `hbs_catalog`, `hbs_bench`, `hbs_script`의 구조체 문자를 깸). `hbs_schema.md` 9.2절에 적음.
2. `hbs_workspace::document_words::io_text_in`과 그 무리(`hbs_view_explorer` `strings.rs`, `hbstudio` `assembly_operate_paths.rs`)의 운영체제 표지: 넣지 않음.
3. 한 언어로 남은 것: 키트의 `RenderFailed`, `hbs_workspace`의 `LocalSection::write`·`BenchForm::edit` 거부, 시작 전 키 표 결함 글(13.2절대로 영어).
4. 밖의 글인지 가리지 못함: `ImportTarget::Unreadable`·`PartProblem::Unreadable` 세부, `hbs_view_bench` `evidence.rs`의 `e.detail`, `hbs_engine_client` `ProtocolFault`의 엔진 줄.
5. 범위 밖 크레이트에 남은 것(시험 손 목록에 까닭): `hbs_assist`(`통신 원문`/`Transport message`, `{n} B` 셋), `hbs_link`(해시, 값 뒤 조사 약 23), `hbs_machine_store`(`unknown pack place`), `hbs_plan`(`자리표시자`), 드라이버·simhost·transport·calc·record·plan의 글자로 친 표지.
6. 남긴 판단: `고름`/`선택됨`, 엔진 클라이언트의 `Save failed`/`저장 실패`, 모니터 값의 `{raw:?}`.

## 의존성과 lock 변경
없음.

## 문서에 고칠 것
- `docs/manual/README.md`: 옛 엔진 표지(192, 1945, 1953~1954, 6970~6971줄 근처), 근거 행 표지, CSV 거부 열 `Source text`, TOML 지적 `해석기 원문`, 금지 이형들, 환영 쪽 폴더 창(`폴더 선택`), 바뀐 합쇼체 글, 언어 후보, `{n}바이트`, 영어의 수.
- `docs/spec/functional-spec.md`: FS-UI-8(1392, 1628줄 근처)의 낡은 문장, 원문 표지, 언어 후보, 열기 창의 글, 크기, 금지 이형(538줄 아니오 등).
- 코드 지도: 새 파일 `size_words.rs`, `path_window.rs`, `count_words.rs`, `grammar.rs`, `vocabulary.rs`, `sweep.rs`, `switch.rs`, 새 타입 `RawSource`, `raw_marked`, `IdleCountdown` 등.
- `docs/interfaces/hbs_control_mcp.md` 299줄(입력 다이제스트 불일치, `엔진 원문:`).
- `docs/spec/requirements.md` ACC-7.24~7.28 상태 칸은 시험 자리로 고침(ACC-7.5와 맞는지는 주도 세션).

## 리드에게 요청
1. 원문 지적을 타입으로 가르는 계약 변경 꾸러미(`hbs_schema`, `hbs_plan`, `hbs_catalog`, `hbs_bench`, `hbs_script`).
2. `io_text_in`과 그 무리에 운영체제 표지.
3. 환영 쪽 `다음 걸음`/`NEXT STEPS`를 `다음 단계`로 바꿀지.
4. LOAD-11 뒤 `hbs_assist`: 표지 꼴, `{n} B` → `byte_size`, `Impact.subject` `.into()`, 그 뒤 시험의 면제 줄 지움.
5. 용어집에 `고름`/`선택됨`.
6. 한 글 문의 API 규칙(`hbs_link`, `hbs_assist` 정리 뒤).

## 확인하지 못한 것
1. B의 둘째 도우미(마지막 보고 없음)의 몫: 문제, 결과, 실행 설정, 단계, 명령, 다이어그램, 설정 뷰의 메시지와 `language_change` 넷 — 시험은 통과, 변이는 확인 못 함.
2. B의 첫째 도우미가 변이 뒤 `hbs_view_bench` `editor.rs`, `setup.rs`를 백업으로 되돌리며 C의 편집이 사라졌을 수 있음(컴파일·시험 통과, diff 대조는 안 함).
3. 눈으로 보는 확인(잘림, 길이 차, 열기 창 단추 글)은 소유자 확인.

REPORT UXR-L2 42d1dabed8ad145c5bc4c2898a8d72dfb13e2ed5 gate=PASS
