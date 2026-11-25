# 문제 패널 계약 57

## 1. 범위와 입력

아래 패널의 머리 `열린 문서`는 작업공간이 분석하는 문서의 범위다(ADR 0032 Q). 편집기에서 열지 않은 파일의 진단 수를 내지 않는다. 프로젝트 전체 배경 검사는 4단계 범위를 정할 때 다룬다. 설계 6.9·6.10절과 10장, UX 2.1·3·4.8절, 참고서 13.6·19·25절, CHK-1·CHK-4·DUT-6·ACC-3.11·UC-3.4가 근거다.

`ProblemsServices::new(documents, navigator, analysis)`의 인자와 같은 이름의 접근자는 실제 서비스의 엔티티를 주고받는다. 조립은 이 묶음과 `UiAppearance` 엔티티, 포커스 순번, 창 및 앱을 `create_problems`에 준다. 돌려주는 `Entity<ProblemsView>`는 실패 없이 만들어지며 `Render`·`Focusable`이다. 문서와 서비스의 소유는 호출자에게 있다. 패널은 다른 뷰를 열거나 다른 뷰의 핸들을 받지 않는다.

## 2. 기록과 위치로 가기

`frame(&App)`는 마지막 그리기의 `ProblemsFrame`이다. 범위는 `ProblemsScope::OpenDocuments`다. `files`가 있으면 각 `FileGroupRecord`에 문서 id와 전체 경로, 검사 순서의 세 층, 위치순 발견 행이 있다. 목록과 행은 불변 Arc 사본을 공유한다. `rows_built`는 화면이 실제로 만든 행 수다. 목록이 준비되지 않았거나 그리기 전이라 그 수를 모를 때는 선택 멤버로 남긴다. render는 정렬·파일 읽기·복호를 하지 않는다. 1 ms를 넘는 준비는 배경 실행기로 보내며 고정 높이 목록은 보이는 행만 짓는다.

`set_analysis(document, analysis, now, window, cx)`는 주어진 문서의 게시된 자료와 현재 입력을 받는 길이다. `go_to(document, row, cx)`는 파일 안의 해당 발견을 고르는 동작이다. 행에 Enter를 누르거나 두 번 누르면 같은 동작으로 `Navigator::go_to`를 한 번 호출한다. 요청은 그 파일 경로와 원래 바이트 범위, 분석 당시 판을 가진 `NavTarget::Range`다. 조립이 문서를 연다. 문맥이 바뀌어도 패널이 지금 판으로 범위를 바꾸지 않는다.

`ProblemRecord`는 심각도, 층, 종류의 철자, 메시지 첫 줄, 1부터 세는 줄·칸, 원래 범위와 판, 신선도를 지닌다. 진단의 데이터가 그 발견을 찾은 DUT 프로필을 이름 지으면(`DiagnosticData::Profile`: 실행의 프로필이나 `duts` 줄이 나열한 프로필) 그 이름도 지닌다(`profile`. 꾸러미 FX-GEN-W2, FX-DOC1 요청 6b). 행의 이름표는 자리 뒤에 ` · DUT 프로필 {이름}` / ` · DUT profile {name}`을 붙인다. 데이터가 프로필을 이름 짓지 않는 발견에는 없다. 시험: `tests/problems/fx_gen_w2.rs`의 `a_finding_of_a_listed_profile_names_it_on_its_row`. 칸은 유니코드 스칼라 수로 센다. `LayerRecord::Counts`는 검사가 돈 층의 심각도별 수와 신선도다. 그 층에 발견이 없을 때만 0개가 될 수 있다. `Unavailable`은 실제 이유와 함께 `쓸 수 없음(이유)`이며, 첫 분석 전 `Searching`은 `찾는 중`이다. 문맥·레지스트리·입력·문서 판이 바뀌면 작업공간의 `freshness`를 층마다 적용한다. 기존 행과 수는 해당 층의 `낡음`을 함께 보인다. 새 키로 게시된 분석이 `현재`를 회복한다.

## 3. 고정 표

| 심각도 | 낱말 | 키트 아이콘 |
|---|---|---|
| error | 문제 | Error |
| warning | 경고 | Warning |
| unresolved | 풀리지 않음 | Error |
| hint | 힌트 | Info |

같은 아이콘은 낱말로 구별한다. 근거는 UX 3절의 진단 축과 아이콘 표, 원문 뷰 9.3·9.14절이다. 층 이름은 검사 순서대로 `텍스트`, `레지스트리`, `DUT 프로필과 벤치`다. 범위 머리는 [출발점] `열린 문서`다. 가용하지 않은 층의 이유는 원문 뷰 9.9절 표를 그대로 읽는다. 뷰 사이에 의존 간선이 없어 이 뷰가 다시 내보내는 `layer_reason_text_in`(창의 언어를 받는다. 한국어를 고르던 `layer_reason_text`는 S7-LANG4가 지웠다)이 공개 열거를 직접 읽으며 시험이 같은 원문 표를 확인한다. 모르는 값은 `이 버전이 모르는 값` 뒤에 받은 철자를 붙인다. (`duts` 줄이 이름 지은 프로필을 쓸 수 없던 이유 `ProfileNotLoaded`는 꾸러미 FX-GEN-W가 지웠다: 그때도 벤치 층이 돌고 계획이 그 이름에 경고를 세운다, 판단 D-21.)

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
