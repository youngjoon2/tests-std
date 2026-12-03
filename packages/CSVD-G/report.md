# CSVD-G 보고
- rev: 24 | package: CSVD-G | status: done
- branch: pkg/CSVD-G | commit: b99fe91f67ca8b5f5cf2e0953e3ada4da2a30161 | gate: PASS

## 변경 요약
- **hbs_workspace**
  - 새 모듈 `draft.rs`:
    - `UnconvertedLine`(줄, 노드 범위, 이유, 원문)과 `label`.
    - `unconverted_reason_label`, `draft_label`.
    - `ReconvertAnswer`, `reconvert_refusal_text`.
    - `ReconvertRefusal`, `Reconverted`, `UnconvertedReason`을 다시 내보낸다.
  - `DocumentAnalysis::unconverted`를 텍스트 층에서 짓는다.
  - `FixState::ConvertAgain(LineId)`: 행 자리 줄의 `unconverted-line`에 붙는다(derived). `hold` 줄은 `NoFixFunction`이다.
  - `Analysis::reconvert(id, line, cx)`: 그 순간의 레지스트리로 배경에서 돌고, 답에 읽은 판을 싣는다.
  - `RunInputsReason::Draft { path, lines }`: 저장을 묻기 전에 판정한다. 실행, 사전 점검, 계획 재생, AI 시작이 모두 이것으로 거부된다.
  - `scenario_file::read_draft`, `scenario_file::draft_summary`.
  - `RegistryReady::csv_maps()`와 `PackCsvMap`(명령 수, 바깥 타입과 공급 팩).
- **hbs_view_source**
  - 빠른 수정 「이 줄 다시 변환」: `QUICK_FIX_TITLES`에 7번째 행 `unconverted-line`을 더했다.
  - `MenuShown::ConvertAgain`.
  - `SourceView::convert_line_again`(캐럿 줄 기준).
  - 알림 `SourceNotice::ConvertAgain(ConvertAgainFailure)`.
  - 풀리면 `Documents::edit` 한 걸음(StaleBase는 거부), 못 풀면 글은 그대로이고 이유를 알린다.
- **hbs_view_steps**: 자리 줄의 행 이름표가 원문, 세부가 `변환 안 된 줄(<이유>)`이다.
- **hbs_view_problems**: `unconverted-line` 행 메시지 끝에 ` · <원문>`이 붙는다.
- **hbs_view_run**: Draft 이유의 글은 `<경로> · 초안(변환 안 된 줄 n)`이다.
- **hbs_view_packs**: 상세에 `대응표: 명령 n개 · 바깥 타입 X(공급 팩)` 줄을 더했고 `csv_map_text`를 공개했다.
- **hbs_shell**: `set_tab_mark`, `tab_mark`. 띠의 이름표가 `<제목> · <표시>`가 되고, TabInfo와 제목은 그대로다.
- **hbstudio**
  - 가져오기에서 CSV를 고르면 확인 창이 [취소]/[가져오기]/[초안으로 가져오기]를 묻는다. `.hbt`는 묻지 않는다.
  - 초안을 쓰면 요약을 경고 알림으로 보인다.
  - 탭 표시 `mark_draft`: 분석 Updated, 탭 열림, 언어가 바뀔 때 다시 짓는다.
  - 팔레트 `hbstudio.editor.convert_line_again`(「편집기: 이 줄 다시 변환」): COMMANDS_WAVE2는 30개, 키 정책 Free, fixtures/keys 갱신.
  - `test_formats` 시험의 가져오기 도우미는 이제 물음에 [가져오기]로 답한다.
- **문서**
  - 계약: hbs_workspace, hbs_view_source, problems, steps, run, packs, shell, hbstudio.
  - `ux.md` 508행에 화면 꼴을 적었다.
  - 기능 사양서 FS-EDT-15.
  - 설명서: CSV 가져오기 절, 초안 절, 팔레트 표, 한계.
  - 코드 지도: README, app.md.

## 수용 기준별 근거
1. `hbstudio` `csvd_g::a_csv_that_converts_imports_as_a_draft_with_the_strict_bytes`:
   - 대화의 초안 갈래로 쓴 `wait.csv`의 초안이 엄격 결과·fixture와 바이트가 같다.
   - 알림의 수, `.hbt`는 묻지 않음, 취소도 본다.
   - `csvd_g::a_draft_is_marked_shown_refused_to_run_and_converted_again`이 손으로 쓴 초안 바이트와 `Unresolved 2` 요약을 본다.
   - `hbs_workspace` `csv_draft::a_csv_is_read_as_a_draft_with_its_counts_and_its_words`: CSVD 손 fixture로 엄격 바이트, 이유별 수, 두 언어.
2. 같은 app 시험에서 확인한다:
   - 대응표 수정 전 「이 줄 다시 변환」은 거부 글을 내고 글은 그대로다.
   - 대응표를 고치고 레지스트리를 다시 읽으면 빠른 수정 메뉴가 「Convert this line again」을 보이고, 그 슬롯과 `uses` 줄만 바뀐 손 기대 바이트가 된다. 되돌리기·다시하기 각 한 걸음이다.
   - 남은 `Mystery`는 거부되고 글은 그대로다.
   - workspace 시험 `a_drafts_lines_are_published_with_their_fix_and_refuse_its_run`도 같은 것을 모델에서 본다(`hold`와 다른 줄의 거부 포함).
3. 탭 표시가 2 → 1로 따라가고, 한국어 전환 뒤 `초안(변환 안 된 줄 1)`, 마지막 자리를 `.hbt`로 고치면 사라진다(app 시험).
4. app 시험이 `run_inputs`가 `Draft{path, lines:1}`인 것과 그 글 `쓸 수 없음(<경로> · 초안(변환 안 된 줄 1))`을 본다.
   - 실행 설정 확인 단추의 글은 같은 `launch::confirm_state`가 짓는다.
   - 실행 설정 창 자체는 엔진이 없는 시험이라 F4로 열 수 없어 열지 않았다(아래 남은 것).
5. 두 언어를 확인했다. 상태 낱말은 변환 안 된 줄, 초안(…), 풀리지 않음, 변환할 수 없음, 쓸 수 없음뿐이다. 팩 관리자 줄은 `a_chosen_packs_csv_map_is_said_in_its_detail`이 두 언어로 본다.
6. 문서는 위와 같다. 핵심 gate PASS.

## 설계 결정과 이유
- **수정을 고를 때 짓는다.** `FixState::ConvertAgain`은 패치를 미리 짓지 않는다. 다시 변환은 문서 전체를 파싱하므로, 자리 줄마다 미리 짓으면 매 편집이 O(자리×문서)가 된다. 고를 때 그 순간의 대응표로 짓는 것이 ADR의 「지금 대응표로」에도 맞는다.
- **탭 표시는 셸의 별도 필드다.** 제목에 섞으면 변경 확인 창 같은 곳의 제목이 오염된다.
- **초안 알림은 Warning이다.** NoticeLevel에 Info가 없고, 초안은 후속 조치가 필요하다.
- **Draft 실행 거부는 Unsaved보다 먼저다.** 저장해도 돌지 않는다.
- **물음은 확인 창이다.** 내보내기 형식 물음과 같은 방식이다.
- **팩 관리자의 명령 수는 대응표가 선언한 항목 수다.** 지금 main은 바깥 타입 항목을 색인에서 빼므로, 색인 수가 아니라 선언 수를 센다.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **실행 설정 창의 확인 단추는 시험하지 않았다.** 엔진 없는 시험에서는 시작 명령이 꺼져 F4로 열리지 않아, 같은 판정 함수의 글로 대신 확인했다.
- 소유자 확인 필요:
  - 탭의 `<이름> · 초안(…)` 표시 모양과 잘림
  - 가져오기 확인 창의 단추 셋
  - 팩 관리자 줄의 모양
- **프로젝트 검사 범위의 문제 행에는 원문이 없다.** 분석이 없어 메시지만 나온다. 메시지에 이유는 있다.
- **R-07 팩 관리자 몫은 지금 main의 표면만큼만 했다.** 공급자 출처를 색인 항목이 지니는 일, `hbs pack list` 글, 바깥 타입이 실제로 풀리는 일은 REV-CSV1/2A의 몫이다.
- **설명 요약 함수 중복.** `draft_summary`는 `hbs_cli::convert`의 요약 글과 같은 꼴을 workspace에 따로 썼다. hbs_cli는 범위 밖이다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
- 범위 밖 문서를 갱신해 주기 바란다:
  - `docs/interfaces/hbs_keymap.md` 12.2 Free 표에 `hbstudio.editor.convert_line_again`(코드의 손 사본 `fixtures/keys.rs`는 갱신함)
  - `hbs_control_mcp.md`의 「표 밖」 명령 목록(내용을 바꾸므로 제안 경로)
  - `scenario-csv.md` 마지막 줄 「화면의 갈래는 꾸러미 CSVD-G가 한다」의 완료 표기
  - `hbs_script.md` 24절과 빠른 수정 제목 표의 관계: view_source 시험은 24절 뒤에 `unconverted-line` 하나를 더 허용하도록 고쳤다.
- **D:\hbstudio에 빌드 산출물이 생겼다.** 첫 `cargo check` 한 번이 셸 현재 폴더 착오로 D:\hbstudio에서 돌아 `D:\hbstudio\target`에 산출물을 만들었다. 추적 파일은 바뀌지 않았다(git status 깨끗). 지우지는 않았다.

REPORT CSVD-G b99fe91f67ca8b5f5cf2e0953e3ada4da2a30161 gate=PASS

## main 합침 (주도 세션 기록)
- main a63e1691을 합침(c118e437). 충돌은 functional-spec FS-EDT-15 하나. 팩 관리자 대응표 줄을 `Registry::csv_maps()` 요약으로 바꾸고 중복 구현을 지움. `Timeout` 머리 알림을 가져오기에 더함(`scenario_file::import`, `timeout_header_text`). 자기 gate PASS.
- REPORT CSVD-G c118e437656db0ac86267a50e635c4e0e2779c35 gate=PASS
