# T100 r2 리뷰 (첫 리뷰)
- task: T100-command-panel | round: 2 | reviewed_commit: a7e43b57ee55ddff69249b1615473fef3ea7aca8
- main_at_review: 67b7a6cdb15fb47323363d6ae36e28eee211c01f | merge_tree: eb4e20205cb78dc3f8783d72dc411031321416e2
- gate_on_merge: PASS | verdict: 수정 필요

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 전체(`brief-v2.md`). r1은 막힘 보고라 리뷰하지 않았다. 이것이 첫 리뷰다. 지시서 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 시작 때 여유 commit 7.8 GiB와 다른 빌드 하나 → 기다렸다가 11.2 GiB, 다른 빌드 하나일 때 gate를 시작했다(결정 기록 37) |
| 1~2 | main = `67b7a6c…`(지시서의 기준 192adb9 뒤에 T099 등이 들어감). detached |
| 3 | `git merge --no-ff --no-edit a7e43b5…` 충돌 없음 |
| 4 | merge_tree `eb4e20205cb78dc3f8783d72dc411031321416e2` |
| 5 | main의 gate 사본(`-j 2`)을 `-Brief …\brief-v2.md -ChangeBase 67b7a6c…`로 돌렸다. PASS(13:29~13:39). PowerShell 도구에서 직접 돌렸다. `env.ps1` 출력에 `cpus=14,15`. `test result: ok` 127번, `FAILED` 0번이다. 패널 시험 14개 |
| 6 | `git diff 67b7a6c...a7e43b5`를 처음부터 끝까지 읽었다. 바뀐 경로 9개: `Cargo.toml`(members 한 줄), `Cargo.lock`(새 패키지 13줄), `crates/hbs_view_command/**`(매니페스트, README, `examples/command.rs`, `fixtures/sample.rs`, `src/lib.rs`, `src/presentation.rs`, `src/tests.rs`). 모두 수정 가능 경로 안이다. `hbstudio`와 다른 패키지는 바뀌지 않았다 |
| 7 | 변이 여덟(아래) |

- 매니페스트: 일반 의존은 gpui, hbs_ui, hbs_project, hbs_doc, hbs_catalog다. dev 의존은 gpui test-support, `gpui_platform`(v2가 승인), `hbs_shell`(견본이 셸을 쓴다. 지시서가 허용)이다. 새 외부 패키지가 없고 gate의 구조·라이선스 검사가 PASS다.
- 제품 코드(`src`의 시험 밖)에 파일·프로세스·환경 변수 호출이 없다. 견본(`examples`)만 실행 파일 옆의 자기 폴더(`t100-command-example\<pid>-<시각>`)에 가짜 CSV와 설정 파일을 쓴다. 가짜 backend는 그 가짜 exe를 실행하지 않는다.
- 이 작업은 제품 코드에 파일 IO가 없다. 그래서 백업 권한 맥락의 재실행은 하지 않았다.

### 구현을 읽기 전에 정한 기대값(지시서, 접점 문서, 가정 목록에서)

| 입력·상태 | 기대 | 근거 |
|---|---|---|
| 슬롯·TC·없음을 고름 | "행을 고르면 그 명령을 보입니다". 조회와 카드 요청이 없다 | 결정 2 |
| 고른 행의 origin이 지금 문서가 아님, Presence가 Present가 아님 | 그 사실. 조회하지 않는다 | 결정 2 |
| Unique | 일치한 철자, aliases, 허용 키, lifecycle 셋, effect, 분류·대기 성격·역할·증거 종류가 값과 상태로 보인다. 제공 안 됨은 "제공 안 됨"이다. 미검증은 가정 행 ID와 함께 보인다 | 결정 3, `AGENTS.md` 2절 5 |
| Ambiguous / Missing / 지식 없음 / 빈 지식 | 각각 다른 문구. 모호는 후보 전부를 보이고 고르지 않는다. 없음은 "설치본이 모른다는 뜻이 아님"을 함께 보인다 | 결정 2, 접점 5 §3 |
| 행의 Params | 원문 쌍이 허용 키 옆에 있다. "허용되지 않음" 판정이 없다 | 결정 3, 문서 04 §1 L19 |
| 출처 | 설치본 경로 또는 대역 시나리오. 프로필과 명령의 출처는 "사용 불가(설치본에 프로필 기능 없음)" | 결정 3, PRF-1, AC-P.1 |
| 카드 받음 | 요청 id와 응답 id(다르면 둘 다). 본문은 받은 글자 그대로 물리 줄마다 고정 높이 한 행이다. **긴 줄만** 잘림과 툴팁이다. sources는 식별자다 | 결정 4, HC-012 |
| next_part / next_offset | "부분: 이어 읽는 방법이 정해지지 않아 더 읽지 않았음(Q-05)"와 원문. 이어 읽기 호출이 없다 | HC-203, 가정 목록 14.4 |
| 실패 | 종류와 원문. "다시 시도"는 고를 때만 `retry_card`를 한 번 부른다 | 결정 4 |
| 지식 다시 불러오기 | 앞 카드가 낡음으로 보인다. 그 뒤 새 결과 | 결정 4, AC 9 |
| 시간 경과 | 다시 요청하지 않는다 | PF-4 |
| 1만 줄 본문 | 만드는 행이 보이는 범위에 비례한다 | PF-2 |

구현과 시험의 기대값은 하나를 빼고 위와 맞는다. 다른 하나는 본문 줄의 그리기다(F1).

### 읽은 것

- `lib.rs`가 관찰하는 것: `Workspace`, 지금 보이는 `OpenDocument`, 지금 프로젝트의 `SelectionModel`, `KnowledgeSupply`다.
  - 입력(stamp, 선택 스냅샷, 지식 Arc, 공급 상태)이 바뀌면 `presentation::command_data`를 백그라운드에서 준비한다. 세대 토큰으로 늦은 결과를 버린다.
  - 카드는 Unique이고 공급이 Loaded일 때만 `request_card`(같은 명령 칸 글자)로 요청한다. 같은 (지식 Arc, 명령 index, 선택)이면 다시 요청하지 않는다.
  - 새 지식이 오면 같은 선택의 카드를 한 번 다시 요청한다(AC 9).
  - 본문 줄 나누기(`card_rows`)도 백그라운드다. render는 준비한 행과 두 `VirtualList`만 조합한다(PF-1·PF-3).
- `refresh_card`는 `card.stale`이면 "낡음 · 지식이 바뀜. 새 요청의 결과로 바뀝니다"를 보인다. 실패면 "다시 시도" 단추를 보인다. 단추는 `retry_card`를 한 번 부르고, 거절(false)이면 "접수 안 됨"을 보인다.
- `presentation.rs`
  - `Knowledge::NotProvided`는 "제공 안 됨"이다. 빈 목록과 빈 문자열은 따로 "빈 목록 (0개)"와 "빈 문자열 (길이 0)"이다.
  - 미검증에는 계약 ID가 붙는다.
  - 카드 끝에 "카드 id 규칙·응답 형식: 연동 미검증 (HC-162, HC-203)"이 붙는다.
  - "전부"의 문구가 "이어 읽기 키가 없음. 명령 설명의 완전성을 확인한 것은 아님"이다.
- 키 바인딩이 없다. 단추와 목록은 `FocusRegion` 안이다. 재시도 단추가 사라지면 `restore_hidden_focus`로 영역에 포커스를 돌린다.

### 변이 (review-3에서 하나씩 적용하고 `cargo test --locked -j 2 -p hbs_view_command --lib`를 돌린 뒤 되돌렸다)

| # | 변이 | 결과 |
|---|---|---|
| T2 | `command_data`에서 Presence 검사(Checking·Missing이면 조회하지 않음)를 지움 | 잡힘: `absent_and_unverified_are_independent_and_wrong_presence_prevents_lookup` |
| T3 | `refresh_card`가 실패한 카드에 `retry_card`를 저절로 부름 | 잡힘: 넷(`failure_only_retries_on_user_activation_and_reports_rejection` 등) |
| T4 | 낡은 카드(`card.stale`)를 낡음 없이 그 상태대로 보임 | 잡힘: `reload_marks_old_card_stale_and_requests_new_generation_once` |
| T5 | `next_part`·`next_offset` 원문 행을 지움 | 잡힘: `partial_tokens_remain_raw_and_never_continue` |
| T6 | 값 하나의 "제공 안 됨"을 빈 값(`이름: `)으로 | 잡힘: `absent_and_unverified_are_independent_and_wrong_presence_prevents_lookup` |
| T7 | Missing 문구에서 "설치본이 그 명령을 모른다는 뜻은 아닙니다"를 지움 | 잡힘: `selection_catalog_states_and_non_row_guidance` |
| T8 | 빈 지식의 공급 상태 줄 "빈 명령 지식 (불러옴, 명령 0개)"을 지식 없음의 문구 "명령 지식 없음 (조회 전)"으로 | **살아남음**(14개 통과). F3 |
| T9 | 고른 행의 origin(문서·Editor 정체성) 검사를 지움 | 잡힘: `document_project_and_deleted_row_never_rebind_equal_row_ids` |

변이는 다른 빌드가 둘 이상이면 멈췄다가 이어서 했다(결정 기록 37). 소스를 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | 매니페스트와 gate 구조 검사. 보고서의 `cargo tree`. `hbstudio`와 다른 패키지 무변경 |
| 2 | 확인됨 | `selection_catalog_states_and_non_row_guidance`, `document_project_and_deleted_row_never_rebind_equal_row_ids`. T9 |
| 3 | 확인됨 | 같은 시험, `empty_catalog_and_unavailable_failed_supply_stay_distinct`, `malformed_command_and_unresolved_params_preserve_raw_input`. T7. 행을 고른 경우의 구분은 이유 줄이 지킨다. 공급 상태 줄은 F3 |
| 4 | 확인됨 | `unique_alias_fields_raw_params_and_p11_evidence`(HC-226~230), `absent_and_unverified_are_independent_and_wrong_presence_prevents_lookup`. T2·T6 |
| 5 | 확인됨 | 같은 시험(`!rows.contains("허용되지")`). 관찰 1 |
| 6 | 확인됨 | 같은 시험(설치본 경로 `FAKE-a.exe`, 프로필·명령의 출처 문구). 대역 시나리오는 패널 머리 |
| 7 | **미충족** | 준비한 문자열은 맞다: 연결하면 원래 바이트와 같고 물리 줄이 셋이다(`unique_alias_fields_raw_params_and_p11_evidence`). 화면에 그리는 본문 줄은 그렇지 않다. F1 |
| 8 | 확인됨 | `partial_tokens_remain_raw_and_never_continue`. T5 |
| 9 | 확인됨 | `reload_marks_old_card_stale_and_requests_new_generation_once`, `late_card_does_not_replace_new_selection_or_empty_selection`, `card_unavailable_reason_and_stale_failure_retry_rejection_are_visible`. T4 |
| 9-1 | 확인됨 | `failure_only_retries_on_user_activation_and_reports_rejection`(backend 호출 수). T3 |
| 10 | 확인됨 | `ten_thousand_lines_construct_only_visible_rows_at_each_position`(처음·가운데·끝, 생성 < 80, painted + 4 이내, 막대) |
| 11 | 확인됨 | `tab_and_shift_tab_remain_in_panel_and_retry_is_keyboard_accessible`. 키 바인딩이 없다 |
| 12 | 확인됨 | README와 보고서의 점검표. 창 제목 "명령 설명 견본 · 가짜 자료", 패널 탭 "명령 설명 · 가짜 자료" |
| 13 | 확인됨 | 보고서의 문구 표·시간. gate PASS, 경로 9개 허용 |

## 결함

F1 [주요] `crates/hbs_view_command/src/presentation.rs`의 `physical_lines`와 `crates/hbs_view_command/src/lib.rs`의 `make_list`(본문 행을 `TruncatedLabel`로 그림).
   어긴 요구: 수용 기준 7("본문이 받은 글자 그대로 물리 줄마다 보인다(CRLF·한글 포함)"), 결정 4("물리 줄마다 고정 높이 한 행이고, 긴 줄은 잘림과 툴팁이다"), `AGENTS.md` 2절 5.
   실패 방식: 본문의 마지막이 아닌 모든 줄이 말줄임표가 붙은 잘린 줄로 그려진다.
   - 원인: 행 글자에 그 줄의 줄끝(`\r\n`, `\n`, `\r`)이 들어 있다. 키트의 `TruncatedLabel`은 줄바꿈이 든 글자를 "첫 줄과 말줄임표"로 그린다. 키트 접점 문서 `docs\interfaces\hbs_ui.md` 155줄이 그렇게 정하고, `crates/hbs_ui/src/label_text.rs`의 `request_layout`과 `prepaint`가 그렇게 한다.
   - 예: 견본의 받은 카드 본문 `"가짜 첫 줄\r\n둘째 줄\n끝\r"`은 `가짜 첫 줄…`, `둘째 줄…`, `끝…`으로 그려진다. 1만 줄 본문은 모든 줄이 `…`로 끝난다. 빈 줄(`\n`)은 `…` 하나로 그려진다.
   - 사용자는 짧은 줄과 실제로 잘린 긴 줄을 구분할 수 없다. 화면이 없는 글자가 더 있다고 알린다.
   - 시험은 준비한 문자열만 본다: 연결한 바이트와 줄 수다. 그린 글자를 보는 단정이 없어 이 결과를 잡지 못한다.
   - 확인 방법: 코드와 키트 계약으로 확인했다. 이 패키지의 시험에서는 키트의 그리기 기록(`PAINTED_LABELS`, 키트 안의 `cfg(test)`)을 읽을 수 없다. 그래서 그린 글자를 이 리뷰에서 직접 관찰하지는 않았다.
   - 기대: 줄 나누기가 넣은 표시만큼은 잘림으로 보이지 않는다. 너비를 넘는 줄만 잘림과 툴팁이다.

F2 [경미] `crates/hbs_view_command/src/presentation.rs` 126·143·327·411·424줄. 어긴 요구: 원문과 이유를 사람이 읽는 꼴로 보인다(T065 리뷰 F3, T079와 같은 종류).
   실패 방식: 사용자에게 보이는 문구에 Rust Debug 이름이 나온다.
   - `Params 미확정: SurroundingWhitespace`, `Params 값 미확정: …`, `명령 칸을 읽지 못함: 미확정 (…)`
   - `카드 실패 종류: <ErrorKind의 Debug>`
   - UTF-8이 아닌 발췌의 `[0x.., ..]` 꼴 바이트 목록
   - 뜻은 대략 읽히고 동작에는 영향이 없다.

F3 [경미] `crates/hbs_view_command/src/tests.rs`의 `empty_catalog_and_unavailable_failed_supply_stay_distinct`. 어긴 요구: TS-1.
   실패 방식: 빈 지식을 불러온 상태에서, 패널의 공급 상태 줄이 지식 없음의 문구로 잘못 바뀌어도 시험이 통과한다.
   - 변이 T8: 공급 상태 줄을 "명령 지식 없음 (조회 전)"으로 바꿨다. 그러면 화면은 불러온 빈 지식을 "조회 전"이라고 보인다. 그래도 14개가 모두 통과한다.
   - 시험의 단정 `contains("빈 명령 지식")`은 행을 고른 뒤의 이유 줄 "빈 명령 지식 (명령 0개)"에서도 참이다. 그래서 공급 상태 줄의 회귀를 잡지 못한다.
   - 행을 고르지 않은 동안에는 두 상태를 그 줄만 구분한다.

## 이전 결함의 상태

첫 리뷰라 없음(r1은 막힘 보고).

## 지시서의 문제

없음.

관찰(결함 아님)
1. 허용 Params 키와 행의 Params 원문·쌍을 한 행의 두 열에 순서대로 짝지어 놓는다. 그래서 i번째 허용 키 옆에 i번째 원문 쌍이 온다. 판정 문구는 없다. 그래도 둘 사이에 대응이 있는 것처럼 읽힐 수 있다. 사용자 점검표 2번에서 함께 보면 좋다.
2. 문서를 편집하면(stamp가 바뀌면) 선택 스냅샷이 바뀐다. 그때마다 카드 표시를 비우고 같은 명령의 카드를 다시 요청한다. 모델 캐시가 받아 backend 호출은 늘지 않는다. 시간 경과의 재요청이 아니므로 PF-4와 부딪치지 않는다. 다만 편집마다 본문이 잠깐 비었다 다시 준비된다.
3. 견본은 실행할 때마다 새 폴더(`t100-command-example\<pid>-<시각>`)를 만들고 지우지 않는다. 사용자가 여러 번 실행하면 쌓인다.
4. Ambiguous를 뷰가 저절로 고르게 하는 변이는 하지 않았다. 그렇게 해도 모델의 `request_card`가 스스로 조회해 모호를 사용 불가로 거절한다. 그래서 뷰의 검사는 두 번째 방어선이다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| F1의 그린 글자 | 이 패키지 시험에서 키트의 그리기 기록을 읽을 수 없다. 코드와 키트 계약으로 판단했다 |
| 견본 창: 메뉴로 행 고르기, 표시, 툴팁, 막대 끌기, 높은 DPI, 한글 글리프 | 견본을 띄우지 않았다(지시서). 사용자 확인 필요 |
| 실제 hilbench의 catalog·KB 카드 | 이 PC에 설치본이 없다. 가짜 backend로만 봤다. 카드 id 규칙(HC-162)과 응답 꼴(HC-203)은 연동 미검증이다 |
| 성능 목표 | 재지 않았다. 확인한 것은 만들어진 행 수가 보이는 범위에 비례한다는 것뿐이다 |

## gate 출력

시험 병합 트리(main 67b7a6c 위)에서 main의 gate 사본을 돌렸다. 로그는 review worktree의 `target\t100-r2-gate.log`다. 머리, 이 패키지의 시험, 끝부분이다.

```text
[gate] START inputs
> git merge-base --is-ancestor 192adb93de6fede40ab91080a4568345c6fa44e1 HEAD
> git merge-base --is-ancestor 67b7a6cdb15fb47323363d6ae36e28eee211c01f HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T100-command-panel\brief-v2.md; change-base=67b7a6cdb15fb47323363d6ae36e28eee211c01f
[gate] START toolchain
...
     Running unittests src\lib.rs (target\debug\deps\hbs_view_command-57c801160d2f9837.exe)
running 14 tests
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.27s
...
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-1c198605188c407b835155e6e9dde794.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cpus=14,15`, `gate exit=0`.
