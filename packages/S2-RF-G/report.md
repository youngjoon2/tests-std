# S2-RF-G 보고
- rev: 14 | package: S2-RF-G | status: done
- branch: pkg/S2-RF-G | commit: 44c09ab8676c78000d6df8f59d241a3ff829f099 | gate: PASS

이 꾸러미는 여러 행이 나눠 한다. 머리의 커밋과 gate는 r2의 것이다. 앞 행 r1의 커밋은 `82cc678706bc21ef938aa8d5d1d5afe6cf52dbe9`다. r1의 보고는 주도 세션이 받은 r1의 마지막 메시지에 있을 것이다. r2는 r1이 더한 계약의 절을 읽고 그 위에 이어 썼다: `hbs_shell.md` 48.20, `hbs_view_settings.md` 49.16, `hbs_view_source.md` 9.16, `hbstudio.md` 49.30.

## 변경 요약

### r2 뷰와 테마

- **커밋:** `44c09ab8676c78000d6df8f59d241a3ff829f099`(r1의 `82cc678` 위).
- **계약 표면 변경:** 기록의 필드 둘이고, 둘 다 `Option<Theme>`다. `ShellFrame::theme`과 `SettingsFrame::theme`이다. 조립의 표면과 동작은 그대로다. 새로 보이는 글은 없다.

**tests-1(계약의 문제 16): 테마 모드가 창에 닿는지 보는 수단과 시험**
- `ShellFrame`과 `SettingsFrame`에 `pub theme: Option<Theme>`를 더했다. 설정 창에는 셸이 없어서 그 뷰의 기록에도 두었다.
- 값은 render가 그린 테마다. 첫 render 전에는 `None`이다.
- 시험은 셋이다.
  - `hbs_shell/src/shell_tests.rs`의 `the_frame_records_the_theme_the_render_drew_with`: 모드를 바꿀 때마다 기록이 그 테마이고, 창의 바탕이 그 테마의 색으로 칠해졌다.
  - `hbs_view_settings/tests/settings/writes.rs`의 같은 이름의 시험.
  - `hbstudio/tests/start/settings.rs`의 `the_settings_theme_mode_reaches_both_windows_and_an_invalid_one_draws_the_default`. 이 시험이 보는 것:
    - `dark`로 시작하면 주 창이 `Dark`이고, 그때 연 설정 창도 `Dark`다.
    - 설정 서비스로 `light`나 `dark`를 주면 두 창이 그 테마가 된다.
    - 맞지 않는 값이면 `system`을 시험 플랫폼의 밝은 창에서 푼 `Light`가 된다.

**ui-2(계약의 문제 18): 늦게 온 완성 목록**
- 이제 `hbs_view_source` `view.rs`의 `completions`가 답할 때 위젯의 포커스를 본다.
- 포커스가 없으면 그 목록은 메뉴도 알림도 되지 않고, 기억한 요청은 잊는다.
- 요청의 종류와 상관없는 조건이다. 명시적 요청은 포커스와 상관없이 묻기는 하지만, 메뉴는 답이 올 때 포커스가 있어야 선다.
- 시험: `tests/part2/completion.rs`의 `a_list_that_comes_after_the_focus_left_gets_no_menu`. 글자를 친 뒤에도, 명시적 요청 뒤에도, 목록이 오기 전에 포커스를 개요로 옮기면 메뉴가 없다. 편집기로 돌아와 다시 친 글자에는 메뉴가 선다.

**ui-3(계약의 문제 13): 개요의 원천을 배경에서 짓는다**
- `outline.rs`가 짓는 것(`outline_rows`, 행의 id, 부모의 표, 줄의 표)을 배경 실행기로 옮겼다. 끝난 것만 전경에서 트리에 준다.
- 짓기마다 번호가 있다. 다음 경우에는 앞의 짓기를 끝나도 버린다.
  - 뒤에 시작한 짓기가 있다.
  - 선택이 다른 문서로 옮겼다.
  - 문서가 닫혔다.
- 원천의 부분은 `Arc`로 나눠 쥔다. 트리는 자기 사본의 손잡이만 놓고, 패널이 쥔 앞 원천(분석 포함)은 배경에서 놓는다. 탐색 화면과 같은 방식이다.
- 짓는 동안 패널이 보이는 것:
  - 같은 문서의 새 분석: 보이던 개요를 그대로 보인다. 그 개요가 낡았으면 `낡음`이 붙는다.
  - 그 문서의 첫 개요: `찾는 중`.
  - 다른 문서로 옮긴 선택: 보이던 개요를 곧 버린다.
- 시험은 `tests/part2/outline.rs`에 둘이다.
  - `a_new_outline_is_made_off_the_foreground_and_the_one_it_replaces_is_released`: 실행기가 돌기 전에는 기록의 행도 트리가 그린 행도 앞의 것이다. 한 걸음씩 돌리면, 새 행이 들어선 걸음에서 앞 행은 아직 돌지 않은 놓기가 쥐고 있다. 다 돈 뒤에는 시험만 앞 행을 쥔다.
  - `of_two_outlines_published_before_the_executor_runs_only_the_last_is_shown`.

**문서**
- `hbs_view_source.md`: 9.5의 1과 2, 9.7의 2와 4(9.7의 4를 사실로 고쳤다), 9.10, 9.14의 읽기 9, 9.16의 2와 3.
- `hbs_shell.md`: 표면 표, 46.2의 주석, 48.20의 머리말과 4, 5.
- `hbs_view_settings.md`: 49.2, 49.10, 새 49.17.
- `hbstudio.md`: 49.17, 49.21, 49.30의 4와 5.

**계획과 달라진 곳과 이유**
1. **모드가 아니라 푼 테마를 싣는다.**
   - 지시는 "모드를 싣는" 가장 작은 변경이었다. 기록에는 `ThemeMode`가 아니라 창의 모양에 맞춰 푼 `Theme`을 실었다. 창이 실제로 그린 색이 그 테마의 것이기 때문이다.
   - 그래서 시험 플랫폼의 밝은 창에서는 `System`과 `Light`가 같은 값이 된다.
   - 시험은 `dark`로 시작하고 설정 창도 그때 열어서, 기본 모드로 창을 만드는 변이를 가른다.
2. **기록이 둘이다.**
   - 검토가 든 변이 가운데 하나는 설정 창을 만들 때 주는 모드다(`assembly_window.rs` 328행). 셸의 기록만으로는 그 변이를 잡지 못한다.
   - 조립의 접근자로 모양 엔티티를 내보이는 길은 택하지 않았다. 그 엔티티는 창이 그린 것이 아니라 조립이 쥔 것이다.
3. **명시적 완성 요청에도 답할 때의 포커스 조건을 걸었다.** 결정 17절 (c)를 요청 때와 답할 때 모두로 읽었다.
   - 편집기에서 연 팔레트는 닫힐 때 포커스를 편집기로 돌려준다. 그래서 그 경우의 메뉴는 그대로 선다(이은 시나리오의 `complete` 걸음이 gate에서 통과했다).
   - 다른 영역에서 연 팔레트의 `편집기: 완성 보이기`는 이제 메뉴도 알림도 없다(계약의 문제 18의 둘째 경우).
   - 키트 수준 가드는 두지 않았다.
4. **"패널이 보일 때만 짓기"는 택하지 않았다.** 패널이 보일 때에도 전경의 일이 항목 수에 비례하기 때문이다.
5. **변이 시험(열한 개 모두 잡혔다).**
   - 답할 때의 포커스 검사를 지움.
   - 개요를 전경에서 지음.
   - 앞 원천을 전경에서 놓음.
   - 짓기 번호의 검사를 지움.
   - 셸이 테마를 기록하지 않음.
   - 설정 뷰가 고정된 테마를 기록함.
   - 조립의 다섯: `light`·`dark` 대응을 맞바꿈, `set_mode`를 지움, 주 창을 기본 모드로 만듦, 설정 창을 기본 모드로 만듦, 바뀜을 주 창에만 적용함.

**주도 세션에 넘길 요청**
1. **다른 영역에서 돌린 `편집기: 완성 보이기`.** 이제 메뉴도 알림도 없다(`hbstudio.md` 49.30의 5). 다음 셋 가운데 하나를 정해 주기 바란다.
   - 그대로 둔다.
   - 명령이 편집기에 포커스를 준다(49.21의 변경).
   - 알림을 낸다(새 글).
2. **`ux.md`(범위 밖).**
   - 4.8의 "띄우는 때"(773행 근처)에 "답이 올 때 편집기에 포커스가 있으면"을 적을지.
   - 3절의 `찾는 중` 가운데 개요 쪽 설명에 "첫 개요를 짓는 동안"을 더할지.
3. **설정 창의 글꼴 크기.** 설정 창에 글꼴 크기가 닿는지는 여전히 시험이 없다. 검토의 지적 밖이라 이 행은 테마만 다뤘다. 같은 기록에 글꼴 크기도 실을지는 다음 계약에서 정해 주기 바란다.

## 수용 기준별 근거
1. r2가 맡은 목표(tests-1, ui-2, ui-3)마다 그 동작이 깨지면 실패하는 시험이 있다. 시험의 이름과 잡힌 변이는 "변경 요약 > r2 뷰와 테마"에 있다.
2. 핵심 gate가 통과했다. 출력은 아래에 있다.

## 설계 결정과 이유
"계획과 달라진 곳과 이유"의 1~4를 본다.

## gate 출력
커밋 직전의 같은 작업 트리에서 돌렸다. 요약부:
```
[gate] Selection: owners of changed files [hbs_shell, hbs_view_settings, hbs_view_source, hbs_workspace, hbstudio]; crate entries []; readers of changed files [hbs_view_settings (docs/interfaces/hbs_view_settings.md), hbs_view_source (docs/interfaces/hbs_view_source.md), hbstudio (docs/interfaces/hbs_shell.md, docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 979 file(s) from 29 dep-info file(s); none under legacy/, every .rs file scanned; 334 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
전체 로그: `D:\hbstudio-wt\g1\target\gate-s2rfg-r2.log`

## 계약과 다른 점, 남은 것
- r2: 위의 요청 1~3이다.
- gate의 scans 줄에 이 꾸러미 밖의 표지가 남아 있다. 지금 gate는 통과하지만 단계 끝에 문제가 된다.
  - `NotInThisStage` 4개: S2-CG 결정 33절이 S2-D3의 몫으로 둔 것이다.
  - `[hbs_plan, hbs_cli]` 밖의 `NotSupportedYet` 1개: gate가 "refused at stage end"로 표시했다.

## 의존성과 lock 변경
없음

## 리드에게 요청
"주도 세션에 넘길 요청"의 1~3이다.

## 덧붙임: 행 r1의 보고(원문, 주도 세션이 붙임)

S2-RF-G r1 is done: one commit, 82cc678706bc21ef938aa8d5d1d5afe6cf52dbe9, on pkg/S2-RF-G (base 9d1faa3). The core gate passed and the worktree D:\hbstudio-wt\g1 is clean. The harness would not let me write D:\hbstudio-wt\coord\packages\S2-RF-G\report.md, so the full report is below.

# S2-RF-G 보고
- rev: 14 | package: S2-RF-G | status: done
- branch: pkg/S2-RF-G | commit: 82cc678706bc21ef938aa8d5d1d5afe6cf52dbe9 | gate: PASS

## 변경 요약

### r1 작업공간, 설정, 셸
- 커밋: 82cc678706bc21ef938aa8d5d1d5afe6cf52dbe9. base 9d1faa3 위의 커밋 하나다.
- 한 일:
  - **honesty-2.** 고친 곳: `hbs_workspace`의 derived.rs와 analysis.rs, `hbs_view_source`의 strip.rs.
    - 경로가 유니코드가 아니고 파일 수준의 `import` 줄이 있는 `.hbt` 문서는 레지스트리 층과 벤치 층을 돌리지 않는다.
    - 두 층은 `Unavailable(LayerReason::PathNotUnicode)`이다. 발견, `inputs`, 계획이 없다. 팩의 표시는 그대로다.
    - `import` 줄이 없는 문서는 경로와 상관없이 결합한다.
    - 원문 뷰의 이유 글은 `들여올 파일을 읽지 못함: 경로가 유니코드가 아님`이다 [출발점].
    - 계약 변경: `LayerReason`의 갈래 하나. 문서는 `hbs_workspace.md` 27.29 블록, 27.39의 읽기 11, 27.42의 2와 `hbs_view_source.md` 9.9 표, 9.16이다.
  - **honesty-3과 계약의 문제 12.** 고친 곳: `hbs_view_settings`의 view.rs와 text.rs, `hbstudio`의 assembly_window.rs.
    - 검색 칸, 글 칸, 테마 모드 콤보 상자의 키트 `Rejected`와 `RenderFailed`를 `SettingsViewEvent::FieldRejected(글)`과 `RenderFailed(글)`로 넘긴다.
    - 글은 `field_failure_text`가 짓는 `{칸의 이름}: {키트의 글}`이다 [출발점].
    - 뷰 자신의 `set_value`가 받은 거절은 사건으로 넘기지 않는다. 칸이 받지 못하는 스냅샷 값(49.15의 6)이 그것이고, 그 까닭은 `Result`로 이미 컨트롤에 보인다. 뷰는 칸마다 그런 거절의 수를 센다.
    - 조립은 `FieldRejected`를 `Warning`, `RenderFailed`를 `Error` 알림으로 보인다.
    - 문서: `hbs_view_settings.md` 49.2, 49.4, 49.10, 49.15의 16(거짓 전제를 적었다), 새 49.16.
    - `SettingsViewEvent`는 글을 실으므로 `Copy`가 아니게 되었다.
  - **ui-4와 계약의 문제 19.** 고친 곳: `hbstudio`의 assembly_tabs.rs와 text.rs.
    - 쓰는 중에 `저장 안 함`으로 닫힌 탭의 저장이 실패하면, 문서를 닫기 전에 `Error` 알림 `closed_save_failed_text`를 낸다.
    - 그 글은 `저장하지 못함: {경로}: {원인}`이다 [출발점].
    - 문서: `hbstudio.md` 49.5의 7, 49.8, 49.13, 49.14, 49.19의 읽기 8과 17, 새 49.30.
  - **ui-5, tests-2, 계약의 문제 17.** 고친 곳: `hbs_shell`의 shell_finder.rs.
    - 목록이 다시 `pending`이 될 때 검색 칸이 조합 중이면 picker를 그대로 두고, 그 칸을 gpui `observe_in`으로 지켜본다.
    - 조합이 끝나면 바꾸기를 다시 해 본다. 검색어가 바뀌지 않았으면 같은 검색어의 새 picker가 `찾는 중`이다. 확정이 검색어를 바꿨으면 키트의 picker가 이미 `찾는 중`이라 그대로 둔다.
    - 지켜보기는 조합이 끝나거나, picker가 바뀌거나, 층이 닫히면 끝난다.
    - 문서: `hbs_shell.md` 48.4의 2, 48.19의 S2-G4 읽기 1, 새 48.20.
  - **arch-6.** 고친 곳: `hbs_workspace`의 새 temporary.rs, documents.rs, settings.rs, ui_state.rs.
    - 문서 저장, 설정 쓰기, UI 상태 쓰기가 임시 파일 이름 `.hbs-save-<프로세스>-<n>.tmp`의 `n`을 한 곳에서 받는다. 그 곳은 앱 하나에 하나인 gpui global(`cx.default_global`)이다.
    - 서비스마다 따로 세던 카운터 셋을 지웠다. 이름의 꼴은 그대로다(ER-7).
    - 문서: `hbs_workspace.md` 3.7의 4번의 2와 27.42의 1.
  - **e2e-5.** 문서만 고쳤다.
    - `hbs_workspace.md` 27.40의 읽기 6에 한계를 적었다: 2단계 명령줄은 벤치 파일을 복호하지 않으므로, 2단계에는 벤치 파일의 복호기에 이름을 주지 않는다.
    - 27.40의 "시험하지 않은 것"과 물은 것 3, 6에 검토의 답을 적었다.
  - **계약의 문제 2(G 쪽).** 바꾼 것이 없다.
    - 범위의 G 크레이트 여섯(`hbs_ui`, `hbs_shell`, `hbs_workspace`, `hbs_view_source`, `hbs_view_settings`, `hbstudio`)의 소스에서 모르는 갈래(`_ =>`, `other =>`)의 글을 모두 보았다.
    - 모두 이미 한 꼴 `이 버전이 모르는 값 {Debug}`다. 자리는 `hbstudio` text.rs의 `unknown_text` 일곱 자리, `hbs_view_source`의 strip.rs와 notice.rs, `hbs_view_settings`의 text.rs 둘과 prepare.rs다.
    - 판 번호의 글 둘(`hbs_shell`의 `모르는 배치 글의 판: {found}`, `hbstudio`의 `모르는 판 {found}`)은 갈래가 아니라 판의 수다. 뒤의 것은 `ux.md` 1의 표가 글자 그대로 정한다.
- 계획과 달라진 곳과 이유:
  - **honesty-2의 길.** 그 줄에 `ImportSource::Unreadable`을 지어 주지 않고 두 층을 돌리지 않았다.
    - `import-unreadable` 진단에는 까닭의 글이 실리지 않는다(`hbs_plan` expand.rs는 종류와 범위만 낸다).
    - 들여온 그룹을 부르는 줄도 여전히 풀리지 않아, 지어낸 발견이 남는다.
  - **honesty-2의 완성.** 완성은 그대로 그 문서 자신의 그룹만 내놓는다.
    - `CompletionList`에 이유의 자리를 더하는 것은 목표가 요구하지 않는 더 큰 계약 변경이라 하지 않았다.
    - 띠가 이유를 보인다. 27.42의 2에 적었다.
  - **honesty-3은 알림으로 보인다.** 뷰 안의 줄로 보이지 않았다.
    - 탐색과 셸의 같은 키트 사건이 알림이다(49.19의 17).
    - 계약의 문제 12가 `SettingsViewEvent`에 알림 갈래가 없다는 것을 문제로 들었다.
  - **arch-6은 gpui global로 했다.** 생성자로 넘기는 공유 값은 쓰지 않았다.
    - 세 서비스의 생성자와 그 호출(조립과 많은 시험)을 바꾸지 않는 가장 작은 변경이다.
    - 시험마다 앱이 따로라 번호가 시험 안에서 정해진다.
  - **ui-5의 읽기.** 브리프의 문장("조합이 검색어를 바꾸지 않고 끝나도 `찾는 중`이 남지 않는다")은 검토의 실패 방식과 기대대로 읽었다.
    - 실패 방식: `찾는 중` 없이 지난 줄이 남는다.
    - 기대: 목록이 pending인 동안은 `찾는 중`이다.
  - **빈 경로를 지어내지 않는다.** 문서의 스냅샷이 없으면(닿지 않는 길) 조립은 빈 경로 대신 경로 없는 `save_error_text`를 보인다.
- 변이 시험. 모두 잡혔고 되돌렸다:
  - `temporary`: 설정 쓰기가 1부터 셈, UI 상태 쓰기가 1부터 셈.
  - `derived::unicode`: 유니코드가 아닌 경로의 이른 돌아감을 끔, import 조건을 바꿈.
  - `settings::kit`: 글 칸의 `Rejected`를 버림, 뷰 자신의 거절을 세지 않음.
  - `start::close`: 닫힌 탭의 알림을 지움.
  - `start::settings`: 설정 창 거절의 수준을 `Error`로 바꿈.
  - `finder`: 조합의 지켜보기를 끔, 조합 중에도 picker를 바꿈.
- 주도 세션에 넘길 요청:
  1. **`ux.md`.** 이 꾸러미의 범위 밖이다.
     - 1절 메시지 항목의 알림 출처에 설정 창의 칸의 거절과 그리기 실패, 탭이 닫힌 뒤 실패한 저장을 더한다.
     - 1절 "알림의 글" 표에 두 글(`{칸의 이름}: {키트의 글}`, `저장하지 못함: {경로}: {원인}`)을 더한다.
     - 2.1.2의 "조합이 확정되어 검색어가 바뀌면 그때 `찾는 중`이 된다"에 "바꾸지 않고 끝나도 그때 `찾는 중`이 된다"를 더한다.
     - 4.8의 진단 띠에 `들여올 파일을 읽지 못함: 경로가 유니코드가 아님`을 더한다.
  2. **소유자 화면 확인표 1차.** 위의 [출발점] 글 셋을 올린다.
  3. **N 차선(S2-RF-N).** `hbs_cli.md` 20.17의 4에 e2e-5의 같은 한계(2단계에는 벤치 파일에 이름을 주지 않는다)를 적는다.

## 수용 기준별 근거
1. 목표마다 시험이 있다(r1의 몫):
   - honesty-2:
     - `hbs_workspace` `derived::unicode::a_document_whose_path_is_not_unicode_does_not_bind_without_its_imports`. 짝 없는 서로게이트가 든 실제 폴더를 쓴다.
     - `hbs_view_source` `fixture::part2::every_text_of_part_2_is_stated_in_the_contract_table`(9.9의 새 행)과 `surface::part2`의 띠 글.
   - honesty-3:
     - `hbs_view_settings` `settings::kit`의 시험 셋: 세 종류 칸의 붙여 넣기 거절, 세 종류 칸의 `RenderFailed`, 뷰 자신의 거절은 사건이 아님.
     - `hbs_view_settings` `surface::text::a_failure_in_a_field_names_the_field_and_passes_on_the_kits_text`, `surface::view::the_events_are_plain_values`.
     - `hbstudio` `start::settings::a_refused_edit_and_a_failed_paint_in_the_settings_window_are_notices`.
   - ui-4:
     - `hbstudio` `start::close::a_save_that_fails_after_its_tab_closed_is_a_notice_with_the_file_and_its_cause`.
     - `hbstudio` `surface::text::save_causes_name_the_step_the_cause_and_a_leftover`.
   - ui-5, tests-2:
     - `hbs_shell` `finder::a_pending_list_waits_for_the_composition_and_says_searching_when_it_ends_unchanged`.
     - `hbs_shell` `finder::a_composition_committed_while_the_list_is_pending_says_searching_in_the_same_picker`.
   - arch-6: `hbs_workspace` `temporary::the_three_writers_number_their_temporary_files_in_one_sequence`.
   - e2e-5: 문서만이다. 계약의 문제 2(G): 바꿀 것이 없다(위).
2. 핵심 gate: PASS(아래).

## 설계 결정과 이유
- 위 "계획과 달라진 곳과 이유"와 같다.
- `SettingsViewEvent`의 글은 뷰가 짓고 조립은 그대로 보인다. 탐색의 `FilterRejected`와 같은 꼴이다.
- 키트의 `RenderFailed` 시험은 키트의 칸 entity에서 gpui의 공개 API(`cx.emit`)로 사건을 낸다. 시험 플랫폼에서 그리기를 실패시킬 수단이 없기 때문이다.

## gate 출력
```
[gate] Paths: 35 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 335 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 652 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1508 files outside legacy/ (1506 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 4 time(s)
[gate] Subset marker NotSupportedYet found 29 time(s), 1 outside [hbs_plan, hbs_cli] (refused at stage end)
[gate] Proof pack demo: 327 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**] outside [crates/*/src/fixtures/**]; 12 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_shell, hbs_view_settings, hbs_view_source, hbs_workspace, hbstudio]; crate entries []; readers of changed files [hbs_view_settings (docs/interfaces/hbs_view_settings.md), hbs_view_source (docs/interfaces/hbs_view_source.md), hbstudio (docs/interfaces/hbs_shell.md, docs/interfaces/hbs_view_source.md, docs/interfaces/hbstudio.md)]; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 979 file(s) from 29 dep-info file(s); none under legacy/, every .rs file scanned; 334 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- 경로가 유니코드가 아닌 문서에서 완성은 그 문서 자신의 그룹만 내놓는다. 27.39의 읽기 11 그대로이고 27.42의 2에 적었다.
- 시험하지 않은 길이 하나 있다. 범주를 누를 때 검색 칸이 조합 중이면 키트가 칸 비우기를 거절한다(49.16의 3).
  - 그 길은 시험한 처리기와 같은 처리기를 지난다.
  - 조합 중에는 키트가 범주로 가는 키를 막아, 창 없는 시험으로 그 순서를 만드는 길을 찾지 못했다.
- r2의 몫(tests-1 테마 모드, ui-2 늦은 완성 목록, ui-3 개요 원천)은 다음 행이다.

## 의존성과 lock 변경
없음

## 리드에게 요청
위 r1의 "주도 세션에 넘길 요청" 1~3.
