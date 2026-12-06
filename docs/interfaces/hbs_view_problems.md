# 문제 패널 계약 57

## 1. 범위와 입력

아래 패널의 머리 `열린 문서`는 작업공간이 분석하는 문서의 범위다(ADR 0032 Q, [ADR 0042](../adr/0042-project-scope-of-the-problems-panel.md)). 이 범위는 편집기에서 열지 않은 파일의 진단 수를 내지 않는다. 프로젝트의 모든 테스트 파일은 요청으로 도는 프로젝트 검사의 범위 `프로젝트`가 보인다(1.1, 꾸러미 FX-PRJ가 ADR 0032 Q의 미룬 결정을 닫음. 그 결정의 기록이 ADR 0042다). 설계 6.9·6.10절과 10장, UX 2.1·3·4.8절, 참고서 13.6·19·25절, CHK-1·CHK-4·DUT-6·ACC-3.11·UC-3.4가 근거다.

`ProblemsServices::new(documents, navigator, analysis)`의 인자와 같은 이름의 접근자는 실제 서비스의 엔티티를 주고받는다. 조립은 이 묶음과 `UiAppearance` 엔티티, 포커스 순번, 창 및 앱을 `create_problems`에 준다. 돌려주는 `Entity<ProblemsView>`는 실패 없이 만들어지며 `Render`·`Focusable`이다. 문서와 서비스의 소유는 호출자에게 있다. 패널은 다른 뷰를 열거나 다른 뷰의 핸들을 받지 않는다.

### 1.1 프로젝트 검사의 범위 (꾸러미 FX-PRJ, 판정 96 물결 3, FR-UXA-45, FR-GAP-19)

패널은 두 범위 가운데 하나를 보인다(`ProblemsScope::OpenDocuments`, `Project`). 머리 줄은 범위마다 단추 하나(`열린 문서` / `Open documents`, 그리고 보고가 없으면 `프로젝트` / `Project`, 있으면 `프로젝트 · 파일 {n}개` / `Project · {n} files`), 프로젝트 범위에서 보고의 신선도 낱말(`현재` / `낡음`, 아이콘은 `ux.md` 3의 문제 줄), 그리고 [`프로젝트 검사`] / [`Check project`] 단추다. 두 범위의 행은 섞이지 않는다: 열린 문서의 실시간 발견은 지금처럼 `열린 문서` 범위의 그 문서 행에 있고, 프로젝트 범위는 마지막 검사의 보고만 보인다. 처음 범위는 `열린 문서`다.

- **서비스.** `Analysis::project_check()`의 `ProjectCheck`(`hbs_workspace.md` 27.32.1)를 `create_problems`가 받아 구독한다. `ProblemsServices`의 서명은 그대로다.
- **부르기.** `check_project(window, cx)`가 범위를 `프로젝트`로 바꾸고(숨긴 범위의 나무에 포커스가 있었으면 보이는 나무로 옮긴다) 검사를 부른다. 단추와 조립의 팔레트 명령 `문제: 프로젝트 검사`(`hbstudio.md` 49.31.2)가 이것을 부른다. 거절은 답이고 상태 줄의 `쓸 수 없음(이유)`다(`project_refusal_text_in`: `열린 폴더 없음`, `폴더를 훑는 중`, `폴더를 읽지 못함: {시스템의 글}`). `set_scope`가 범위를 바꾸고 `scope()`가 지금 범위다. `Focusable`은 보이는 범위의 나무다.
- **머리와 상태 줄.** 보고가 있으면 머리 아래에 검사한 때의 입력 세대 `검사한 때 입력 세대 {i} · 레지스트리 세대 {r} · 문맥 세대 {c}` / `Checked at input generation {i} · registry generation {r} · context generation {c}`를 보인다(결합한 레지스트리가 없으면 `레지스트리 없음` / `no registry`). 검사가 도는 동안 `찾는 중`, 거절이면 그 글, 발견의 줄로 가지 못했으면 그 답의 글이 상태 줄이다. 도는 동안 앞 보고의 행이 남는다.
- **행.** 고정 높이 나무가 보이는 행만 짓는다. 맨 앞에 넘은 사실의 줄(상한을 넘었으면 `테스트 파일이 상한 {limit}개를 넘음: 검사하지 않은 파일 {left}개` / `More test files than the limit of {limit}: {left} files not checked`, 훑기가 잘렸으면 `폴더의 항목이 {limit}개를 넘음: 그 뒤의 파일은 알지 못해 검사하지 않음` / `The folder has more than {limit} entries: files past them are not known and not checked`), 그다음 파일마다 경로 행(보조 글은 읽은 글 `편집기의 글` / `Editor text` 또는 `디스크의 파일` / `File on disk`, 읽지 못한 파일은 그 뒤에 ` · 쓸 수 없음({문서를 여는 오류의 글})`), 세 층의 요약, 위치순 발견이다. 층 요약과 발견 행의 꼴은 열린 문서의 것과 같고 신선도는 보고의 것이다. 보고에 파일이 없으면 나무의 빈 글은 `프로젝트에 테스트 파일 없음` / `No test files in the project`다. 행은 배경 실행기에서 짓는다.
- **위치로 가기.** 발견 행에서 Enter를 누르거나 `go_to_project(file, row, cx)`를 부르면 `Navigator::request_line(그 파일의 경로, 검사한 글, 줄)`을 한 번 부른다. 조립이 열지 않은 파일을 열고 검사한 글의 그 줄을 지금 글에서 찾는다. 답(`NavLineEvent::Answered`)이 거절이면 그 글이 상태 줄이다. 글은 두 언어의 짝으로 지니고 그 순간의 화면 언어로 그리며, 언어가 바뀌어도 남는다(UXR-L2, 검토 I9). `ProblemsError::Unavailable`의 이유도 두 언어의 짝(`LocalizedText`)이다. 범위의 나무는 `project_tree()`다.
- **기록.** `frame(&App)`의 `scope`가 보이는 범위이고, 보이지 않는 범위의 `painted`는 비었다. `project: ProjectFrame`이 머리 글, 입력 세대의 글, 신선도, 단계, 상태 줄과 그 아이콘, 파일 기록(`ProjectFileRecord`: 경로, 읽은 글, 세 층 또는 읽지 못한 이유, 위치순 `ProjectProblemRecord`, 프로필, 신선도), 넘은 사실(`over: (limit, left)`), 지은 행 수, 그린 행이다.
- **시험.** `tests/problems/fx_prj.rs`: 예제 프로젝트의 아홉 파일(열린 `suite.hbt`는 편집기의 글과 그 줄 5의 발견, 나머지는 디스크의 파일), 범위의 바뀜과 열린 문서 행의 분리, 문맥을 바꾼 뒤의 `낡음`과 남은 보고, Enter가 검사한 글로 낸 줄 요청과 거절의 답, 새 글의 두 언어.

#### 1.1.1 뺀 파일의 줄, 거절의 이유 (꾸러미 FX-UI3, 판정 96의 FX-PRJ 요청 1·3)

- **뺀 파일의 줄.** 보고가 선언으로 뺀 파일(`ProjectCheckReport::left_out`, `hbs_workspace.md` 27.32.1.1)이 있으면 프로젝트 범위의 머리, 입력 세대 줄 아래에 그 수와 까닭이 한 줄로 온다(`left_out_text_in`, `ProjectFrame::left_out`): `따로 검사하지 않은 파일 {n}개 · DUT 프로필의 절차 파일 {p}개 · 팩의 그룹 명령 파일 {g}개 · 그것을 쓰는 테스트 파일의 검사가 읽음` / `Files not checked on their own: {n} · procedure files of DUT profiles: {p} · group command files of packs: {g} · the checks of the test files that use them read them`. 수가 0인 까닭은 쓰지 않는다. 뺀 파일이 없으면 줄이 없다.
- **거절의 이유.** `project_refusal_reason_in(lang, refusal)`은 `쓸 수 없음(…)`을 뺀 이유이고, 상태 줄의 `project_refusal_text_in`이 그것을 싼다. 상수 `PROJECT_NO_FOLDER`(`No folder open` / `열린 폴더 없음`), `PROJECT_SCANNING`(`The folder is being scanned` / `폴더를 훑는 중`)이 그 글이다. 조립의 팔레트가 `문제: 프로젝트 검사`를 같은 이유로 끈다(`hbstudio.md` 49.31.2).
- **시험.** `tests/problems/fx_ui3.rs`(줄의 두 언어와 까닭마다의 수, 팔레트와 패널의 같은 이유). 조립을 지난 줄은 `hbstudio`의 `fx_prj::the_palette_checks_every_file_as_hbs_check_and_a_saved_profile_makes_it_stale`가 본다.

## 2. 기록과 위치로 가기

`frame(&App)`는 마지막 그리기의 `ProblemsFrame`이다. 이 절의 범위는 `ProblemsScope::OpenDocuments`다(`Project`는 1.1). `files`가 있으면 각 `FileGroupRecord`에 문서 id와 전체 경로, 검사 순서의 세 층, 위치순 발견 행이 있다. 목록과 행은 불변 Arc 사본을 공유한다. `rows_built`는 화면이 실제로 만든 행 수다. 목록이 준비되지 않았거나 그리기 전이라 그 수를 모를 때는 선택 멤버로 남긴다. render는 정렬·파일 읽기·복호를 하지 않는다. 1 ms를 넘는 준비는 배경 실행기로 보내며 고정 높이 목록은 보이는 행만 짓는다.

`set_analysis(document, analysis, now, window, cx)`는 주어진 문서의 게시된 자료와 현재 입력을 받는 길이다. `go_to(document, row, cx)`는 파일 안의 해당 발견을 고르는 동작이다. 행에 Enter를 누르거나 두 번 누르면 같은 동작으로 `Navigator::go_to`를 한 번 호출한다. 요청은 그 파일 경로와 원래 바이트 범위, 분석 당시 판을 가진 `NavTarget::Range`다. 조립이 문서를 연다. 문맥이 바뀌어도 패널이 지금 판으로 범위를 바꾸지 않는다.

`ProblemRecord`는 심각도, 층, 종류의 철자, 메시지(모든 줄을 ` / `로 이은 글, 아래 「꾸러미 FX-UI1b (물결 2)」의 여러 줄의 메시지), 1부터 세는 줄·칸, 원래 범위와 판, 신선도를 지닌다. `line_id: hbs_text::LineId`는 발견을 찾은 글에서 그 발견의 범위가 시작하는 줄의 식별자다. 열린 문서 목록의 행 id(문서, 줄 식별자, 층, 종류, 칸, 같은 키의 차례)가 그것을 쓴다(`src/rows.rs`). 진단의 데이터가 그 발견을 찾은 DUT 프로필을 이름 지으면(`DiagnosticData::Profile`: 실행의 프로필이나 `duts` 줄이 나열한 프로필) 그 이름도 지닌다(`profile`. 꾸러미 FX-GEN-W2, FX-DOC1 요청 6b). 행의 메시지는 데이터가 이름 지은 프로필을 보여 줄 때 끝에 ` · DUT 프로필 {이름}` / ` · DUT profile {name}`을 붙인다. 데이터가 프로필을 이름 짓지 않는 발견에는 없다. 시험: `tests/problems/fx_gen_w2.rs`의 `a_finding_of_a_listed_profile_names_it_on_its_row`. 칸은 유니코드 스칼라 수로 센다. `LayerRecord::Counts`는 검사가 돈 층의 심각도별 수와 신선도다. 그 층에 발견이 없을 때만 0개가 될 수 있다. `Unavailable`은 실제 이유와 함께 `쓸 수 없음(이유)`이며, 첫 분석 전 `Searching`은 `찾는 중`이다. 문맥·레지스트리·입력·문서 판이 바뀌면 작업공간의 `freshness`를 층마다 적용한다. 기존 행과 수는 해당 층의 `낡음`을 함께 보인다. 새 키로 게시된 분석이 `현재`를 회복한다.

## 3. 고정 표

| 심각도 | 낱말 | 키트 아이콘 |
|---|---|---|
| error | 문제 | Error |
| warning | 경고 | Warning |
| unresolved | 풀리지 않음 | Unresolved |
| hint | 힌트 | Info |

같은 아이콘은 낱말로 구별한다. 근거는 UX 3절의 진단 축과 아이콘 표, 원문 뷰 9.3·9.14절이다. 층 이름은 검사 순서대로 `텍스트`, `레지스트리`, `DUT 프로필과 벤치`다. 범위 머리는 [출발점] `열린 문서`와 `프로젝트`(1.1)다. 가용하지 않은 층의 이유는 원문 뷰 9.9절 표를 그대로 읽는다. 뷰 사이에 의존 간선이 없어 이 뷰가 다시 내보내는 `layer_reason_text_in`(창의 언어를 받는다. 한국어를 고르던 `layer_reason_text`는 S7-LANG4가 지웠다)이 공개 열거를 직접 읽으며 시험이 같은 원문 표를 확인한다. 모르는 값은 `이 버전이 모르는 값` 뒤에 받은 철자를 붙인다. (`duts` 줄이 이름 지은 프로필을 쓸 수 없던 이유 `ProfileNotLoaded`는 꾸러미 FX-GEN-W가 지웠다: 그때도 벤치 층이 돌고 계획이 그 이름에 경고를 세운다, 판단 D-21.)

레지스트리의 문제가 특정 파일의 발견이 되면 받은 종류와 메시지를 행에 보인다. CLI 8.5·20.9절의 S3-CS 글을 따른다. 자리 또는 팩 파일의 링크는 `쓸 수 없음(링크는 따라가지 않음)`, 고정하지 않은 팩은 `쓸 수 없음(프로젝트가 고정하지 않은 팩)`, 열거 상한은 `프로젝트가 고정하지 않은 항목이 <limit>개보다 많다. 하나씩 적지 않았다`다. 받은 자리·경로·상한을 보존한다. 앱이 아직 읽지 않는 사용자 자리(GW2 전)의 `PlaceNotRead(User)`는 `팩 자리 user: 쓸 수 없음(읽지 않음)`이다. 위치가 없는 레지스트리 문제에서 파일과 행을 만들어내지 않는다. 사용자 자리의 내부 문제는 그 자리를 읽은 결과가 있어야 보인다(작업공간 27의 레지스트리 계약과 판정 6.3).

## 4. 구현과 시험

열린 파일을 경로 순으로 놓고 그 아래에 검사 세 층의 상태와 위치순 발견을 둔다. 배경에서 분석이 사용한 문서 판에 줄·칸을 대응시키고 마지막 준비 결과를 게시한다. 고정 높이 트리는 파일별 시작 번호에서 요청받은 행을 찾아 그린다.

- `tests/surface`는 두 예제 파일과 실제 서비스 핸들을 확인하고 심각도와 아이콘, 층과 이유, 머리 글을 손 사본과 계약 원문에 각각 대조한다.
- `tests/problems`는 실제 예제 프로젝트의 열린 두 문서를 편집해 생긴 경고의 층·위치와 DUT 미선택을 확인한다. 발견 행에서 Enter를 누르면 원래 파일·범위·판을 가진 위치 요청 하나가 온다.
- DUT 문맥을 고른 뒤 옛 키의 검사 수와 발견은 낡고 새 키의 결과가 현재가 되는지 확인한다. 첫 분석 전에는 세 층 모두 찾는 중이다. 발견 10,000개를 담은 경우 파일에 전부 남으며 한 화면이 만드는 행 수는 100개 미만이다.
- [출발점] 범위 머리의 자리, 파일 묶음과 행의 모양·간격·강조는 소유자 화면 확인표 2차의 문제 패널에서 본다.

층이 쓸 수 없었던 분석도 층별 신선도를 보존한다. 새 분석의 행을 준비하는 동안 기존 행을 그대로 두고(꾸러미 FX-UI1b, FR-UXA-49) 첫 준비는 찾는 중, 이전 결과가 있으면 낡음으로 표시한다. 선택은 문서와 원문 줄의 신원을 따르며 같은 발견을 다시 발행해도 유지된다. frame의 painted 행은 실제 보인 label·detail·아이콘·선택을 싣는다. 원문과 분석의 판이 맞는 짝만 줄·칸을 계산한다.

## 화면 언어 (S7-LANG3, ACC-7.5)

- `OPEN_DOCUMENTS: (&str, &str)`는 범위 머리의 영어와 한국어(Open documents/열린 문서), `LAYERS: [(CheckLayer, &str, &str); 3]`은 층 이름의 영어와 한국어(Text/텍스트, Registry/레지스트리, DUT profile and bench/DUT 프로필과 벤치), `SEVERITIES: [(Severity, StatusWord, Icon); 4]`는 심각도마다 `ux.md` 3의 선언된 짝(문제/Problem, 경고/Warning, 풀리지 않음/Unresolved, 힌트/Hint)이다.
- 머리는 키트의 그린 글로 그린다. 상태 줄(찾는 중, 낡음, 거절)의 아이콘과 색조는 그 글이 아니라 상태의 종류로 정한다.
- `ProblemsError`의 한국어 `Display`를 지웠다. 시험: `hbstudio`의 `lang::panels::the_problems_panel_labels_are_drawn_in_the_window_language`.

## 꾸러미 FX-UI1b (물결 2)

시험은 `tests/problems/fx_ui1b.rs`, `tests/problems/mod.rs`의 `a_context_change_marks_the_previous_publication_and_a_new_key_restores_counts`, `tests/surface/tables.rs`다.

- **깜박이지 않음**(FR-UXA-49). 새 분석의 행을 짓는 동안 보이던 행이 남는다. 머리 줄의 `낡음`과 새로 고침 아이콘이 준비 중임을 말한다.
- **저장된 내용 기준**(FR-UXA-43). 분석이 열린 채 저장 안 된 파일(고른 DUT 프로필 같은 것)을 저장된 바이트로 읽었으면, 그 테스트의 파일 행의 보조 글이 `저장된 내용 기준: {이름}, …`이다. 원문 뷰의 띠와 같은 글이다.
- **검사한 프로필**(GEN-R-7). 벤치 층의 요약은 `DUT 프로필과 벤치 · {프로필 파일 이름}: …`이다(`DocumentAnalysis.profile`).
- **여러 줄의 메시지**(FR-UXA-32). 행의 메시지는 첫 줄만이 아니라 모든 줄을 ` / `로 이은 글이다. 행이 좁으면 끝이 줄고 툴팁에 전문이 있다.
- **층 이유의 원인**(FR-UXA-44). 층 요약의 이유도 원인을 단다(`hbs_workspace::layer_reason_with_cause_in`, `hbs_workspace.md`의 FX-UI1b 절). 다시 내보내는 `layer_reason_text_in`은 원인 없는 글 그대로다. 꾸러미 FX-GEN-W부터 `프로젝트 파일에 문제가 있음`도 원인을 단다(원문 뷰 9.9의 표, `hbs_workspace.md` 27.40.1의 5). 시험: `tests/surface/tables.rs`의 `each_label_and_reason_has_its_contract_source`(두 언어).

## 내용 화면 배치 (UIX-B)

열린 문서와 프로젝트는 공용 나뉜 고르기다. 프로젝트 검사와 최신 여부는 같은 머리에서 별도로 표시한다.

## 소유자 리뷰 회차의 표시

파일 행은 프로젝트 기준 경로와 발견 개수를 보인다. 접힌 파일의 진단은 숨기고, 펼치면 층별 검사 상태와 원래 발견을 보여 준다. 저장된 바이트를 사용한 경우 파일 행에 그 출처도 남긴다.

문서의 현재인 층은 신선도 낱말을 생략한다. 진단이 있으면 가장 무거운 심각도의 아이콘을 사용하고 현재이며 비어 있는 층에는 아이콘이 없다. 열린 문서와 프로젝트 보고의 발견 행은 심각도 아이콘, 흐린 줄·열(`줄:칸`), 본문 메시지 순서다. 왼쪽 위치 열은 UI 14에서 52 DIP이며 확대에 비례한다. 본문은 남은 폭에서 끝이 줄어든다. 위치나 메시지에 포인터를 두면 심각도·층·종류의 원문·줄과 칸·해당 프로필·전체 메시지·신선도를 볼 수 있다. Enter와 두 번 누르기는 같은 발견 위치로 이동한다.

열린 문서와 프로젝트 검사 모두 같은 깊이의 층과 발견이 상태 아이콘 한 칸을 공유한다. 상태 아이콘이 없는 층도 그 칸을 비워 이름의 시작점을 맞춘다.

열린 문서와 프로젝트의 풀리지 않음은 도구 줄과 같은 물음표 아이콘과 심각도 색이다.

## 꾸러미 FU3-UI: 낡은 결과의 구분

분석이 낡은 층과 그 발견은 행에서 낡은 것으로 보인다(정직성 3, `ux.md` 3절): 층 요약 행은 ` · 낡음` / ` · Stale`을 붙이고, 발견이 없는 낡은 층은 `Refresh` 아이콘이다. 발견 행은 메시지 끝에 ` · 낡음`을 붙인다. 현재 층과 그 발견은 신선도 낱말과 아이콘을 둘 다 생략한다(`현재`는 툴팁의 전문에만 있다). 동작은 그대로이고 시험을 더했다: `tests/problems/fu3.rs`의 `rows_of_a_stale_analysis_say_stale_and_current_rows_say_no_freshness`(두 언어, 입력 세대가 오른 뒤 텍스트 층은 그대로 현재이고 레지스트리와 벤치 층이 낡음).

프로젝트 범위의 층 요약 행도 같은 규칙이다(판정 J81 1, 꾸러미 FU3-FIX-B): 행은 `{층}: 문제 {n}, 경고 {n}, 풀리지 않음 {n}, 힌트 {n}`이고, 보고가 낡았을 때만 ` · 낡음`이 붙는다. 앞에는 현재 보고에도 ` · 현재`가 붙었다. 시험: `tests/problems/fx_prj.rs`의 `the_project_section_shows_the_report_apart_from_the_open_documents`.

## CSV 초안의 자리 줄 (꾸러미 CSVD-G, ADR 0056)

열린 문서 범위에서 `unconverted-line`(계획의 발견, 풀리지 않음)의 행 메시지 끝에 그 줄의 원문이 온다: `<메시지> · <원문>`(CSV 행, `hold` 줄은 해제 명령). 메시지는 이미 이유를 싣는다(`변환 안 된 줄(<이유>)`). 원문은 분석의 `DocumentAnalysis::unconverted`에서 발견의 범위로 찾는다. 프로젝트 검사의 보고에는 분석이 없어 메시지만이다. 시험: `hbstudio`의 `csvd_g::a_draft_is_marked_shown_refused_to_run_and_converted_again`.

## 꾸러미 UXR-VIS: 진단은 자기 층 아래

- 열린 문서의 트리에서 진단은 층 요약의 형제가 아니다(리뷰 L8): 파일(깊이 0) 아래에 층 요약 셋(깊이 1)이 있고, 진단은 자기 층의 요약 아래(깊이 2)에 원문 순서로 놓인다. 0건인 층과 「쓸 수 없음(이유)」인 층의 요약은 그대로 보인다. 모든 진단 행은 같은 깊이와 같은 위치 칸이라 글의 시작선이 한 줄이다. 행 id는 그대로다.
- 시험: `tests/problems/fu3.rs`(진단의 깊이 2), `tests/problems/mod.rs`의 `real_project_groups_open_files_and_preserves_location_on_enter`.

## 꾸러미 UXR-FLOW: 프로젝트 행의 깊이와 거름

- **프로젝트 범위의 행**(리뷰 L8의 나머지, P12). 열린 문서와 같은 문법이다: 넘은 사실의 줄(깊이 0), 파일(깊이 0, 펼침표가 있어 접고 편다), 층 요약 셋(깊이 1), 자기 층의 요약 아래 진단(깊이 2, 원문 순서). 0건인 층과 「쓸 수 없음(이유)」인 층의 요약은 그대로 보인다. 읽지 못한 파일은 파일 행 하나다(보조 글의 이유 그대로). 행 id는 그대로다(`project:{파일}:file`, `project:{파일}:layer:{층}`, `project:{파일}:finding:{번호}`, 번호는 그 파일의 진단 목록의 자리).
- **거름.** 두 범위 위에 거름 줄이 있다: 글 칸(자리 문구 `글로 거르기` / `Filter by text`)과 심각도마다 나뉜 고르기 단추 하나(`문제`, `경고`, `풀리지 않음`, `힌트`, 3절의 낱말). 단추가 눌려 있으면 그 심각도의 진단이 보인다. 글은 진단의 메시지나 종류에 글자 그대로 들어 있어야 한다(패턴 없음, 대소문자를 바꾸지 않음). 거름은 진단 행만 숨긴다: 파일 행과 층 요약은 남고 요약의 수는 거르기 전의 모든 진단의 수다. 두 범위가 같은 거름을 쓴다.
- **거름의 줄.** 거름이 켜진 동안(글이 있거나 꺼진 심각도가 있음) 거름 줄 아래에 `거름 켬 · 숨은 진단 {n}건` / `Filter on · {n} hidden`이 보인다. `{n}`은 보이는 범위에서 거름이 숨긴 진단의 수이고 0도 그대로 보인다(접힌 파일의 진단도 센다). 꺼지면 줄이 없다.
- **공개 면.** `ProblemFilter`(`text`, `shows`, `is_on`), `filter_line_in(lang, n)`, `FILTER_PLACEHOLDER`, `ProblemsView::filter`, `set_filter_text`, `set_severity_shown`. `ProblemsFrame::filter`와 `hidden`, `ProjectFrame::hidden`(거름이 꺼져 있으면 `None`).
- **다음 동작.** 층 요약 `DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)`의 Enter와 두 번 누르기(두 범위)는 `ProblemsEvent::PickDutProfile`을 낸다. 조립이 DUT 프로필 찾기를 연다. 패널은 프로필을 고르지 않는다. 그 행의 툴팁 끝에 `DUT_NEXT_STEP`(` · 다음 할 일: DUT 프로필 고르기(Enter)`)이 붙는다.
- 시험: `tests/problems/flow.rs`(프로젝트 행의 깊이와 자기 층, 0건 층과 쓸 수 없는 층, 두 범위의 거름 결과와 숨은 수, 대소문자, 다음 동작의 사건), `src/filter.rs`와 `src/fixtures/mod.rs`의 단위 시험.

## 꾸러미 UXR-TEST: 행의 문맥 메뉴 (계약 변경 UXR-C2, ADR 0071의 결정 6)

- 두 트리(열린 문서, 프로젝트)가 메뉴를 허락한다. `ProblemsView::row_menu(id, project)`: 진단 행은 `그 줄로 가기`, 다음 동작이 있는 층 요약 행은 `DUT 프로필 고르기`. 고르면 그 행의 활성(Enter)과 같다. 다른 행에는 메뉴가 없다.

## 꾸러미 UXR-FIN2: 행의 문맥 메뉴 시험

- 시험 없던 갈래(계약 정리 UXR-C3의 6): `tests/problems/uxr_fin2.rs`의 `a_finding_rows_menu_goes_to_its_line`(지적 행의 `Shift+F10`이 `그 줄로 가기`를 든 메뉴를 열고 고르면 행의 `Enter`처럼 그 범위로 감, 동작이 없는 파일 머리 행에는 메뉴가 없음). 동작은 그대로다.
