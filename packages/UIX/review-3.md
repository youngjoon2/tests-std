# UIX 검토 (몫 3: 나머지 화면)
- reviewed_commit: 82a541f18705ed173c94da54e8363be642b70226 | base: f67aa0aead6c9d4fb0580c4e31044b77849cfe40 | verdict: 수정 필요

## 수행한 검증
- 읽은 것: worktree 루트의 `AGENTS.md`(Rev 20), UIX-B 지시(추가 1~3), UIX 지시(추가 1~6), UIX-B 범위, 두 보고, ADR 0052·0053, 확정 견본 `ui-mock.html`의 HTML 원본 중 해당 부분(아래 영역의 Problems·Run and debug·Results·Monitor, 오른쪽의 Command·Conversation, Run setup 모달, Pack manager·Review 창).
- `git diff f67aa0a...82a541f1`를 끝까지 읽었다. 범위는 `hbs_view_command`, `run`, `results`, `monitor`, `bench`, `packs`, `review`, `conversation`, `problems`, `dut`와 `hbs_station`(34개 파일, +1395/−247)이다.
- 비교를 위해 읽은 것:
  - 키트: `Button::unavailable/disabled`, `TruncatedLabel`, `UiStyle::section/section_row/code_box/segment_group`, `VirtualList`(행 높이, `set_count`, 선택), `Tree`의 누르기와 활성화.
  - 계약: `docs/interfaces/hbs_view_run.md`, 바뀐 `hbs_view_*.md`의 덧붙인 절, `hbs_station.md`의 103~108줄.
  - `docs/spec/ux.md`: 3절, 116줄, 403줄, 569줄, 1063줄.
  - `BenchAction::enabled/unavailable`, `RunSettingsView::select_target`, `export_reason`.
- 글꼴 확인: 저장소의 `IBMPlexSansKR-Regular.ttf`와 `D2Coding.ttf`의 cmap 표를 읽기만 하는 작은 스크립트로 확인했다(작업 영역 밖의 임시 자리). U+2610과 U+2611은 Plex Sans KR에 없고 D2Coding에 있다.
- cargo는 돌리지 않았다. 그림 파일을 열지 않았고 창을 띄우지 않았다. 어떤 파일도 고치지 않았다.

## 수용 기준 대조
- **정보 구역과 Details(결정 3·4).** 다음이 구역이 되었다.
  - Command: 원문 코드 상자, `Command help`, `Parameters`, `Argument form`, `Value form` 구역.
  - Run setup: `Tests`, `Target and profiles`, `Options` 구역과 제목.
  - Run and debug: `Position`, `Inspect`, 중단점 목록.
  - Results: `Run history`와 `Results`가 나란히.
  - Monitor: 표와, 고른 행의 전체 글을 보이는 `Details`.
  - Pack manager: `Packs`와 `Details`가 나란히.
  - Review: 두 상세가 `Details` 구역.
  - DUT 폼: `Profile fields`.
  - 벤치: `Bench configuration`과 `Devices`. 벤치 설정의 항목은 `section_row`다.

  모자란 곳: 팩 Details는 여전히 평평한 줄 목록이다(F10). 원문 행에는 잘림이 있다(F6).
- **정직성.**
  - 모니터의 값·출처·원천: `reading_text_parts_in`이 원래 관측에서 따로 짓는다. 목록 값(`halt · run`)과 모르는 원문(`Value unknown to this version replayed · raw`)의 구분자는 그 칸에 남는다. 검증 수준은 원천 칸에 붙는다. `Unknown`과 `구간 알 수 없음` 같은 낱말, 시계 이름도 그대로다.
  - 실행 위치 줄은 `실행 중 · …`를 지닌다.
  - 꺼진 이유:
    - 벤치: `안전 상태로 · 쓸 수 없음(…)`이 단추 아래의 보이는 줄이 되었다.
    - 팩: 보이는 글에 툴팁이 더해졌다.
    - 결과: 대신 그리는 [내보내기]가 이유와 함께 그려진다.
    - 실행 설정: 행의 세부 글에 이유가 남는다.
  - 새 상태 낱말은 없다. 어긋난 곳은 F5의 구역 머리 낱말이다.
- **장비 안전.**
  - 판단은 그대로다. `BenchAction::enabled`·`unavailable`·`safe_label`의 계산은 바뀌지 않았고, 누르기는 여전히 `panel.enabled[i]`를 본 뒤 `cx.emit(action)`한다.
  - 안전 상태로 단추는 패널 위쪽의 따로 된 자리로 옮겼다. 여기서 이유와 판단은 그대로다.
  - 실행 설정의 대상 고르기는 행으로든 나뉜 고르기로든 `select_target`을 지난다(연결 없는 벤치와 실행 중인 상태를 거부한다). [실행] 확인, 벤치 실행 확인, 무장, 허가, 무장 유지의 길은 바뀌지 않았다.
  - 모니터의 수동 폼(`form.rs`)은 바뀌지 않고 표 아래로 옮겼을 뿐이다.
  - 우회로와 새 스위치는 없다. 충족.
- **사람만 하는 동작.** 이 몫의 크레이트에 새 AI 길은 없다. 검토의 수락·거절, 팩 설치·허용·거두기, 허가, 수동 동사, 두 번째 정지, 사람의 줄의 답은 그대로다. 결과의 AI 조작 `export_record`는 같은 `export_reason`을 쓴다. 충족.
- **모니터의 독립 열.** 충족. 시험 `separators_in_evidence_stay_in_their_own_localized_part`, `series.rs`의 칸 단언, `measurement_headers_align_with_cells_and_details_show_full_evidence`가 본다.
- **지금 있던 명령·키·단추.**
  - 결과의 세 내보내기는 메뉴 하나로 모였고 같은 `RecordAction`을 부른다(시험이 줄 단위 CSV를 메뉴로 확인한다). 팔레트 명령은 그대로다.
  - 실행 설정의 두 번 누르기가 깨졌다(F1).
  - Tab 차례가 그린 차례와 어긋난다(F9).
- **render와 가상화.** 실행 설정은 가상 트리에서 키트 `VirtualList`로 옮겼다. 모니터, 팩, 명령도 가상 목록이다. render 안의 일은 보이는 행의 글 짓기와 짧은 복제뿐이고 IO와 정렬은 없다. 모니터의 행 자료는 그대로 백그라운드에서 짓는다.
- **UI 14 잘림 시험.** 다음 시험이 있다.
  - 벤치 설정 단계(`setup_step_labels_fit_at_ui14`)
  - 안전 상태로와 이유(`make_safe_and_its_reason_remain_separate_at_ui14`)
  - 기록부 칩의 줄바꿈(160 px)
  - 팩 동작(`pack_list_details_and_action_labels_fit_at_ui14`)
  - DUT 단추
  - 실행 설정의 확인·닫기
  - 모니터의 머리와 칸(1280 px)

  문제 패널 시험은 겹침만 본다. 결과의 [내보내기] 트리거와 벤치의 다른 단추에는 잘림 시험이 없다.

## 결함
F1 [주요] `D:\hbstudio-wt\g1\crates\hbs_view_run\src\settings.rs:1626` (행의 `on_click`이 `activate_choice(i)`). 이 행동은 계약 `docs/interfaces/hbs_view_run.md` 33줄("키트의 가상 트리에 싣는다. Enter와 두 번 누르기가 고른 행을 적용한다")과 UIX-B 수용 기준 4(지금 있는 키·동작이 그대로)를 어긴다.
   실패 방식: 실행 설정에서 토글 행(테스트 파일, DUT 프로필, `Real speed`, `Debug run`, `Pause on failure`)을 계약대로 두 번 누르면 클릭마다 적용되어 두 번 뒤집힌다. 결과로 고름이 그대로 남는다. 한 번 누르기는 곧 적용된다. 전에는 한 번이 고르기이고 두 번이 적용이었다(`Tree::press`의 `clicks >= 2`). 기대: 두 번 누르기가 그 행을 한 번 적용한다. 바뀐다면 계약과 보고가 그것을 말한다. 덧붙인 「내용 화면 배치」 절과 33줄이 서로 다르다.

F2 [경미] `D:\hbstudio-wt\g1\crates\hbs_view_run\src\settings.rs:1558-1606`(대상의 나뉜 고르기)과 1626(행 누르기). 새 포인터 길을 보는 시험이 없다(UIX 수용 기준 2의 "나뉜 고르기의 고른 칸").
   실패 방식: `v.activate_choice(i + offset, cx)`를 `i`로 바꾸어 [벤치] 칸이 시뮬레이션을 고르게 해도, 행 누르기를 지워도 모든 시험이 통과한다. 기대: 나뉜 고르기의 고른 칸, 연결 없는 [벤치]를 누를 때의 이유, 행 누르기의 적용을 잡는 시험.

F3 [경미] `D:\hbstudio-wt\g1\crates\hbs_view_run\src\settings.rs:1558`. 견본과 다른데 보고에 없다.
   실패 방식: 대상 행 `Target [Simulation | Bench]` 바로 아래에 `Target · Bench run` 행이 하나 더 그려진다(`Row::Target(Bench)`가 일반 행으로 떨어진다). 그래서 벤치가 두 번 보인다. 견본은 `Target`과 나뉜 고르기 한 줄이다. 기대: 견본대로이거나, 다른 점과 까닭이 보고에 있다.

F4 [경미] `D:\hbstudio-wt\g1\crates\hbs_view_run\src\settings.rs:1637`. 뷰가 체크 표시를 글자 `☑`/`☐`로 짓는다. 이는 ADR 0052 결정 5(모양은 키트 한 곳)와 UIX 수용 기준 4(실은 글꼴로 그린다)를 어긴다.
   실패 방식: 화면 글꼴 IBM Plex Sans KR에는 U+2610과 U+2611이 없어서, 이 표시는 시스템 대체 글꼴로 그려지거나 빈 상자가 된다. 다른 체크와 모양을 맞출 키트 부품도 없다. 기대: 키트의 부품으로, 실은 글꼴 안에서 그린다.

F5 [경미] `D:\hbstudio-wt\g1\crates\hbs_view_run\src\panel.rs:963`. 멈춤 들여다보기 구역의 머리가 `Inspect`/`검사`다. 계약과 ux.md 569줄의 이름은 「멈춤 들여다보기」이고, `검사`는 단계 낱말 `정적 검사`와 `프로젝트 검사`의 낱말이다(정직성 규칙 3: 단계를 섞지 않는다).
   실패 방식: 한국어 창에서 멈춘 실행의 값 목록이 `검사` 구역 아래에 보인다. 실시간 관측이 검사 결과처럼 읽힌다. 기대: 계약의 낱말(들여다보기 쪽)이다.

F6 [경미] `D:\hbstudio-wt\g1\crates\hbs_view_command\src\interaction.rs:310` (`Row::Source`를 `code_box`로). 잘림이 없어야 한다는 요구(수용 기준 3, ADR 0052 결정 5)와, 같은 커밋의 계약 `hbs_view_command.md` 「가상 행의 긴 글은 공용 줄임과 전체 글 도구 설명」을 어긴다.
   실패 방식: Command 패널 폭보다 긴 원문 줄은 고정 높이(2 rem) 행 안에서 `painted_text`가 줄을 바꾼다. 행의 `overflow_hidden`과 가운데 맞춤 때문에 위아래가 잘린다. 줄임표도 툴팁도 없다. 기대: 끝을 줄이고 툴팁에 전체 원문을 보이거나, 행이 전부 보인다.

F7 [경미] `D:\hbstudio-wt\g1\crates\hbs_view_command\tests\form\values.rs` `command_source_precedes_the_localized_help_at_ui14`. 보고가 댄 변이("다른 문서 판의 코드를 보이거나")를 이 시험은 잡지 못한다.
   실패 방식: `rows.rs`의 `document.filter(|doc| doc.revision == answer.key.revision)`를 지워도 시험이 통과한다. 시험은 답의 판과 같은 판의 스냅숏만 쓰기 때문이다. 판이 다를 때 원문 행이 없어지는지는 어느 시험도 보지 않는다. 기대: 판이 다른 상태에서 원문 행이 그려지지 않음을 잡는 시험이 있거나, 보고가 실제로 잡는 변이만 적는다.

F8 [경미] `D:\hbstudio-wt\g1\crates\hbs_view_monitor\src\lib.rs:435`. Details가 선택의 번호로 행을 읽는다. 키트 `VirtualList::set_count`는 번호가 범위 안이면 선택을 그대로 둔다.
   실패 방식: 행 k를 고르고 Details를 보는 동안 세션이 128 배치를 넘는다. 그러면 `Monitor · … Batches outside retention n` 행이 0번에 끼어든다. 새 필드의 계열이 앞에 정렬될 때도 같다. 강조와 Details가 말없이 다른 측정으로 옮겨 간다. 기대: 고른 측정이 그대로 남거나, 선택이 풀린다.

F9 [경미] 두 곳에서 Tab 차례가 새로 그린 차례와 어긋난다. 이전에는 두 차례가 같았다.
   - 벤치 패널 `D:\hbstudio-wt\g1\crates\hbs_view_bench\src\lib.rs:699` 근처. [안전 상태로]는 맨 위에 그려지지만 Tab으로는 아홉째다. 기록부 다시 읽기 단추는 넷째 자리에 그려지지만 Tab으로는 열둘째다.
   - 실행 설정의 아래 줄. [닫기] 다음에 [실행]이 그려지지만 Tab은 목록에서 [실행], 그다음 [닫기]다.

   실패 방식: 키보드로 Tab을 누르면 포커스가 화면의 위아래로 건너뛴다. 기대: 그린 차례대로 돈다.

F10 [경미] `D:\hbstudio-wt\g1\crates\hbs_view_packs\src\lib.rs`의 Details 구역. ADR 0053 결정 3(상세는 머리 줄이 있는 구역으로 나눈다)과 견본(Pack 구역, 드라이버마다 검증 수준을 보이는 Drivers 구역)에 맞지 않는다. 보고의 「견본과 다른 점」에도 없다.
   실패 방식: 팩을 고르면 Details는 `report_rows`의 평평한 줄 목록이다. 팩 정보와 드라이버별 검증 수준이 구역 머리 없이 섞여 보인다. 기대: 견본의 구역대로이거나, 다른 점이 보고에 있다.

F11 [경미] `D:\hbstudio-wt\g1\crates\hbs_view_results\src\view.rs:104-108`. 내보내기 메뉴의 항목 글이 서로 맞지 않는다.
   실패 방식: 영어는 `JUnit XML`, `CSV`, `Export line CSV`, 한국어는 `JUnit XML`, `CSV`, `줄 단위 CSV로 내보내기`다. 셋째만 동사가 붙는다. 같은 커밋의 설명서 표는 `Export JUnit XML, Export CSV, Export line CSV`라고 적는다. 기대: 세 항목이 한 꼴이고 설명서의 글과 같다.

F12 [경미] `D:\hbstudio-wt\g1\crates\hbs_view_run\tests\run\mod.rs`. 두 시험의 키 차례가 바뀌었는데 까닭이 보고에 없다. 바뀐 차례는 `end up up up up enter`에서 `end up up up enter`로, `home enter`에서 `home down enter`로다. UIX 수용 기준 5는 "바뀐 시험은 무엇을 왜 바꿨는지 적는다"이다. `settings.rs` 23~25줄의 `Row` 주석("the test files, the images and real speed stand between the scopes and the DUT profiles")도 새 차례와 다르다.
   실패 방식: 행 차례가 바뀌어(구역 행, 실제 속도를 옵션으로 옮김) 키보드로 같은 항목에 가는 키가 달라졌다. 시험만 고쳐졌고 보고와 주석은 옛 차례를 말한다. 기대: 바뀐 까닭이 보고에 있고, 주석이 새 차례를 말한다.

## 계약의 문제
- `docs/interfaces/hbs_view_run.md` 33줄: 실행 설정을 "키트의 가상 트리"와 "Enter와 두 번 누르기"로 적는다. 구현은 `VirtualList`와 한 번 누르기다(F1). 덧붙인 「내용 화면 배치」 절과 한 문서 안에서 서로 다르다.
- `docs/interfaces/hbs_view_results.md` 60줄과 97줄: 없어진 단추 [JUnit XML로 내보내기]·[CSV로 내보내기]를 이름으로 든다. 같은 글이 `docs/spec/functional-spec.md` 976줄, `docs/spec/scenario-and-export.md` 29줄, `docs/interfaces/hbstudio.md` 325줄에도 있다. 이 문서들은 다른 몫이고 덧붙인 절은 메뉴를 말한다. 주도 세션이 문서 몫에서 맞출지 정한다.
- 모니터의 띠를 지을 수 없을 때 `띠를 쓸 수 없음(…)`은 행의 칸에 나오지 않고 Details의 글에만 남는다. 계약은 보관 제한을 Details에 둔다고 적는다. 지금 타입(`u8` scale, `STRIP_SAMPLES_MAX`에서 표본을 자름)으로는 그 갈래에 닿을 입력을 찾지 못해 결함으로 올리지 않았다. 갈래가 살아나면 그 행의 띠 칸은 이유 없이 빈칸이 된다.

## 확인하지 못한 것
- 시험을 돌리지 않았다. 핵심 gate PASS는 보고의 말이다.
- 실물 화면(정렬, 잘림, 두 테마, 두 언어)은 보지 않았다. F6이 실물에서 얼마나 잘리는지와 F4의 대체 글꼴 모양은 소유자 확인이 필요하다.
- 조립 `hbstudio`의 시험과 장면(예: `fx_wiz/reasons.rs`가 벤치 패널의 안전 상태로 이유를 읽는 법), 공통 문서, 키트 내부는 다른 몫이다.
- gpui의 Tab 순회가 `tab_index`만 따르는지(F9)는 키트의 `focus_handle`과 셸의 영역 순환 규칙을 다 따라가 확인하지 않았다.

REVIEW UIX-3 82a541f18705ed173c94da54e8363be642b70226 verdict=수정 필요
