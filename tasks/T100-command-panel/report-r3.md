# T100 r3 보고
- Instruction-Rev: 13
- task: T100-command-panel | round: 3 | status: done
- branch: task/T100-command-panel | commit: d9f11ed091dee8e3f1ff460b6f52dee79beba6e0 | gate: PASS

## 변경 요약

F1: 본문 행은 원문(줄끝 포함)을 보관하되, 한 줄 라벨과 툴팁에는 CRLF·LF·CR만 제외한 글자를 넘긴다. 짧은 줄과 빈 줄에 가짜 말줄임표가 생기지 않고, 너비를 넘는 줄에는 기존 키트의 말줄임과 전체 줄 툴팁을 사용한다.

F2: 명령 칸·Params 미확정 이유와 카드 실패 종류를 사람이 읽는 문구로 바꿨다. 도구 오류 코드·메시지, 오류 위치·발췌, 종료 상태를 각각 표시한다. UTF-8이 아닌 원문은 손실 없는 공백 구분 16진수로 보인다.

F3: 행을 고르기 전의 공급 상태 행을 직접 검사하도록 시험을 보강했다. r2 커밋에 이어 수정했으며 rebase하지 않았다. 이번 회차 변경은 hbs_view_command의 5개 파일뿐이다.

## 수용 기준별 근거

| 결함·기준 | 고친 동작을 지키는 시험 |
|---|---|
| F1 / 기준 7 | physical_body_lines_paint_without_false_ellipsis_and_keep_long_line_tooltip: CRLF·LF·CR의 짧은 줄, 각각의 빈 줄, 긴 줄, 마지막 줄을 실제 목록·라벨 경로로 그림. glyph paint 경계의 글자를 기록하여 짧은 줄의 말줄임표 부재와 긴 줄의 말줄임을 확인. 원문 재결합 바이트와 긴 줄의 전체 툴팁 입력도 확인. |
| F1 / 기준 7 | unique_alias_fields_raw_params_and_p11_evidence: 기존 한글·혼합 줄끝 원문 재결합 검사를 유지. |
| F2 / 기준 3·7 | malformed_command_and_unresolved_params_preserve_raw_input: 둘레 공백, Params 작은따옴표, 쌍 형식 미확정의 문구와 원문을 검사. |
| F2 / 기준 7 | card_failures_use_readable_reasons_and_lossless_hex_excerpts: 빈 출력, UTF-8, JSON, 필드 형식, 도구 실패, 종료 불일치의 문구·원문·오류 위치·16진수 발췌를 검사. |
| F3 / 기준 3 | empty_catalog_and_unavailable_failed_supply_stay_distinct: 선택이 없을 때 첫 공급 상태 행이 정확히 빈 지식 상태인지 검사. 다른 이유 행의 같은 부분 문구로 통과하지 않음. |
| 기준 10·11 | 기존 1만 줄·많은 후보 가상화, Tab/Shift+Tab·재시도 시험 유지. |
| 기준 1·13 | 전체 gate, 일반 의존성 출력, 변경 경로·깨끗한 작업 트리 확인. |

모두 crates/hbs_view_command/src/tests.rs의 시험이다. 표시한 내용의 근거는 brief-v2 결정 4·수용 기준 7, hbs_ui 접점의 줄바꿈·말줄임 계약, hbs_doc의 Uncertainty와 모델의 CardQueryErrorKind다. 실패 원문은 받은 값 그대로이며 본문·명령 의미를 새로 해석하지 않았다.

## 설계 결정과 이유

- DisplayRow.text는 원문을 유지한다. 본문 줄에만 표시 문자열을 따로 준비하고 make_list가 그 값을 TruncatedLabel에 넘긴다. 줄끝 제거는 물리 줄을 나누는 백그라운드 준비 단계에서 한다. render의 크기 비례 작업은 늘리지 않았다.
- 키트와 공개 접점은 바꾸지 않았다. 가상 목록·글꼴·말줄임·툴팁은 기존 키트가 맡는다. README를 실제 표시 계약에 맞췄다.
- F1 시험은 준비한 문자열만 검사하지 않는다. 공개 TestAppContext::build_with_text_system으로 NoopTextSystem에 위임하는 시험 글꼴 장치를 넣었다. 측정한 후보 글자는 기록하지 않고, glyph_raster_bounds가 호출된 글자만 기록한다. 따라서 원문 줄끝을 라벨에 다시 넘기는 변이가 paint 단정에서 실패한다. 네이티브 창·스크린샷·실제 GPU 출력은 쓰지 않는다.
- F2의 표시 매핑은 T079의 문구를 따른다. 오류의 Debug/Display 문자열은 화면용으로 재사용하지 않고 모델의 공개 항목을 각각 표시한다. UTF-8이 아닌 바이트를 대체 문자로 바꾸지 않는다.
- F3는 선택하지 않은 상태의 공급 행 전체를 비교한다. 빈 지식을 '조회 전'으로 바꾸는 r2의 T8 변이를 잡는다.

### 표시 문구 변경

| 입력 | 표시 |
|---|---|
| 줄끝만 있는 본문 물리 줄 | 빈 행 |
| 짧은 본문 줄 + CRLF/LF/CR | 줄 글자 그대로; 말줄임표 없음 |
| 너비를 넘는 본문 줄 | 너비에 맞는 말줄임과 그 물리 줄 전체 툴팁 |
| SurroundingWhitespace | 둘레 공백 |
| SingleQuotedParams / InvalidParamPair | Params 작은따옴표 / Params 쌍 형식 미확정 |
| Envelope | 조회 도구가 실패를 응답함; 코드·메시지 원문 별도 |
| InvalidUtf8 | 응답이 UTF-8이 아님; 오류 시작 바이트 위치 |
| UTF-8이 아닌 FE 00 AB | UTF-8 아님 · 원문 바이트 (16진수): FE 00 AB |
| 불러온 빈 catalog, 선택 없음 | 빈 명령 지식 (불러옴, 명령 0개) |

## gate 출력

최종 소스에서 다음 명령을 실행했다. 이번 회차 gate는 한 번 실행하여 PASS했다.

```powershell
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T100-command-panel\brief-v2.md
```

- 최종 gate 벽시계: **470.737894초**, 종료 코드 0. 로그는 `target/t100-r3-gate.log`.
- 전체 시험 로그의 passed 합계 **1,214개**, 실패 0개. 패널 시험 **16개, 3.83초**.
- 별도 `cargo test --locked -p hbs_view_command --lib -j 2`: **16개, 3.59초** 통과.
- 변이는 한 번에 하나씩 적용하고 원본 바이트로 원복했다. 각 표적 시험의 실패(종료 코드 101)를 확인했으며 컴파일 실패를 성공적인 변이 검출로 세지 않았다. 원복 후 위 전체 gate를 실행했다.
- `git diff --cached --check` 통과. r3 커밋의 변경은 5개 파일이며, gate가 기준 커밋부터 검사한 T100 전체 변경 경로는 10개다. 모두 허용 범위다. 커밋 뒤 dev-b 작업 트리는 깨끗하다.

| 변이 | 표적 시험 | 결과 |
|---|---|---|
| F1: make_list에서 표시용 글자 대신 줄끝 포함 원문을 TruncatedLabel에 전달 | physical_body_lines_paint_without_false_ellipsis_and_keep_long_line_tooltip | paint 단정 실패. 벽시계 16.2308802초, 시험 0.38초 |
| F2: 둘레 공백 문구를 SurroundingWhitespace로 되돌림 | malformed_command_and_unresolved_params_preserve_raw_input | 사람이 읽는 이유 단정 실패. 벽시계 14.4461717초, 시험 0.21초 |
| F3: 빈 지식 공급 상태 줄을 명령 지식 없음 (조회 전)으로 바꿈 | empty_catalog_and_unavailable_failed_supply_stay_distinct | 선택 전 첫 상태 행 단정 실패. 벽시계 13.5355377초, 시험 0.13초 |

변이 명령은 `cargo test --locked -p hbs_view_command --lib -j 2 <표적 시험 전체 이름> -- --exact`다. 출력 원문:

```text
F1 CAUGHT exit=101 seconds=16.2308802


failures:
    tests::physical_body_lines_paint_without_false_ellipsis_and_keep_long_line_tooltip

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 15 filtered out; finished in 0.38s

error: test failed, to rerun pass `-p hbs_view_command --lib`
F2 CAUGHT exit=101 seconds=14.4461717


failures:
    tests::malformed_command_and_unresolved_params_preserve_raw_input

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 15 filtered out; finished in 0.21s

error: test failed, to rerun pass `-p hbs_view_command --lib`
F3 CAUGHT exit=101 seconds=13.5355377


failures:
    tests::empty_catalog_and_unavailable_failed_supply_stay_distinct

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 15 filtered out; finished in 0.13s

error: test failed, to rerun pass `-p hbs_view_command --lib`
```

최종 패널 시험 출력 원문:

```text
Running unittests src\lib.rs (target\debug\deps\hbs_view_command-57c801160d2f9837.exe)

running 16 tests
test tests::ten_thousand_lines_construct_only_visible_rows_at_each_position ... ok
test tests::malformed_command_and_unresolved_params_preserve_raw_input ... ok
test tests::absent_and_unverified_are_independent_and_wrong_presence_prevents_lookup ... ok
test tests::physical_body_lines_paint_without_false_ellipsis_and_keep_long_line_tooltip ... ok
test tests::card_failures_use_readable_reasons_and_lossless_hex_excerpts ... ok
test tests::selection_catalog_states_and_non_row_guidance ... ok
test tests::empty_catalog_and_unavailable_failed_supply_stay_distinct ... ok
test tests::reload_marks_old_card_stale_and_requests_new_generation_once ... ok
test tests::long_alias_collection_is_virtual_and_every_candidate_remains_reachable ... ok
test tests::partial_tokens_remain_raw_and_never_continue ... ok
test tests::failure_only_retries_on_user_activation_and_reports_rejection ... ok
test tests::late_card_does_not_replace_new_selection_or_empty_selection ... ok
test tests::document_project_and_deleted_row_never_rebind_equal_row_ids ... ok
test tests::card_unavailable_reason_and_stale_failure_retry_rejection_are_visible ... ok
test tests::unique_alias_fields_raw_params_and_p11_evidence ... ok
test tests::tab_and_shift_tab_remain_in_panel_and_retry_is_keyboard_accessible ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.83s
```

최종 gate 마지막 요약부 원문(실패 부분 없음):

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
    Blocking waiting for file lock on package cache
    Blocking waiting for file lock on package cache
[gate] Architecture: 20 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-b\Cargo.toml --metadata-path D:\hbstudio-wt\dev-b\target\gate-dependencies-fc6593d5358f4e808ee27f3ca4be2bf1.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-b\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

변경 없음. 기존 create(workspace, supply, appearance, window, cx) 그대로다. 새 시험 보조 파일은 crates/hbs_view_command/src/tests/paint.rs이며 시험에만 컴파일된다. 키트·모델·다른 뷰는 수정하지 않았다.

## 지시서와 다른 점, 남은 것

fix-r3의 '후속 후보(이번에 고치지 않는다)'와 '위 결함 하나만' 문구가 남아 있으나, 그 앞의 명시적 매니저 결정인 '후속 후보 둘 ... 이번 회차에 함께 고친다'에 따라 F1·F2·F3을 함께 고쳤다. 그 밖의 변경은 없다.

사용자 확인 필요: 실제 한글 글리프, 툴팁 외관, 높은 DPI. 견본 실행 명령과 점검표는 기존 README다. 실제 창을 띄우거나 읽지 않았고 데스크톱 입력을 합성하지 않았다. 실제 hilbench·장비·AI 에이전트를 실행하지 않았다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

매니페스트·Cargo.lock·의존성 변경 없음. GPUI 고정 커밋 e8bc16acee5ae1937600d571d441c4b5d7b0d288의 공개 시험 API와 NoopTextSystem을 사용했다. Cargo.toml의 Apache-2.0 라이선스를 확인했다. 외부 코드를 복사하지 않았으며, 시험 어댑터는 해당 API에 위임한다. 이유 문구는 이 저장소 T079의 navigation.rs와 같은 표현을 썼다.

일반 의존성 확인:

```text
> cargo tree --locked -p hbs_view_command -e normal --depth 1
hbs_view_command v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_view_command)
├── gpui v0.2.2 (https://github.com/zed-industries/zed?rev=e8bc16acee5ae1937600d571d441c4b5d7b0d288#e8bc16ac)
├── hbs_catalog v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_catalog)
├── hbs_doc v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_doc)
├── hbs_project v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_project)
└── hbs_ui v0.1.0 (D:\hbstudio-wt\dev-b\crates\hbs_ui)
```

## "연동 미검증"으로 둔 가정

변경 없음. HC-162·HC-203과 기존 공급 근거 표시를 유지했다. 새 hilbench 동작이나 가정은 추가하지 않았다.

## 매니저에게 요청

없음. F1·F2·F3 모두 수정했고 각각의 변이가 시험에 잡혔다.

## 사용자 지시

> [dev-b] T100 r3: D:\hbstudio-wt\coord\tasks\T100-command-panel\fix-r3.md를 읽고 수행

