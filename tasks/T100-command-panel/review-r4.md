# T100 r4 리뷰
- task: T100-command-panel | round: 4 | reviewed_commit: 352c8a28c21d5119eeba5d77046db8a4d8e6064b
- main_at_review: da18c8306f1921b5d9c7b828869a9469d21e46df | merge_tree: a8d54d56890a26e4c29b88bc38720b9497121776
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-3. 리뷰 깊이: 가벼운(`fix-r4.md`. r3의 고침을 이어서 보고, 충돌 해결이 members 줄뿐인지 본다). r3(`d9f11ed`)는 main 9fba259에 시험 병합하니 워크스페이스 `Cargo.toml`이 충돌해 리뷰하지 않았다(CONFLICT). 그때 r2→r3 diff는 먼저 읽어 두었다. 이 파일이 r3의 고침과 r4의 rebase를 함께 다룬다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review-3 깨끗함. 시작 때 여유 commit 11.8 GiB, 다른 cargo 빌드 하나 |
| 1~2 | main = `da18c83…`(T101과 문서 커밋이 9fba259 뒤에 들어감). detached |
| 3 | `git merge --no-ff --no-edit 352c8a2…` 충돌 없음 |
| 4 | merge_tree `a8d54d56890a26e4c29b88bc38720b9497121776` |
| 5 | main의 gate 사본(`-j 2`)을 `-Tree D:\hbstudio-wt\review-3 -Brief …\brief-v2.md -ChangeBase da18c83…`로 돌렸다. PASS, 506초. PowerShell 도구에서 직접 돌렸다. `env.ps1` 출력에 `cpus=14,15`. `test result: ok` 130번(통과 합계 1,258), 대소문자를 가린 `FAILED` 0번. 패널 시험 16개 3.08초 |
| 6 | rebase 확인(아래)과 r2→r3 diff(`git diff ee4963e 352c8a2`, 5개 파일)를 처음부터 끝까지 읽었다. main 대비 바뀐 경로 10개: `Cargo.toml`(members 한 줄), `Cargo.lock`(새 패키지 13줄), `crates/hbs_view_command/**`. 모두 수정 가능 경로 안이다 |
| 7 | 변이 셋(고친 결함마다 하나. 아래) |

- 이 작업은 제품 코드에 파일 IO가 없다. 그래서 백업 권한 맥락의 재실행은 하지 않았다.

### rebase 확인

- `git range-diff 192adb9..d9f11ed da18c83..352c8a2`: r1·r3 커밋은 `=`(같음). r2 커밋은 `Cargo.toml` 패치의 문맥만 다르다. 앞 문맥에서 `crates/hbs_view_settings`가 빠지고 `crates/hbs_view_slot`이 들어갔다. 더하는 줄은 `"crates/hbs_view_command",` 하나 그대로다.
- `crates/hbs_view_command`의 트리 해시가 r3(`d9f11ed`)와 r4(`352c8a2`)에서 같다: `7c9196c178fde287841f5595fcc006c7ee3155d9`.
- `git diff da18c83 352c8a2 -- Cargo.toml`: members의 `"crates/hbs_view_slot",` 다음에 `"crates/hbs_view_command",` 한 줄을 더할 뿐이다. 두 줄이 모두 있다.
- `git diff da18c83 352c8a2 -- Cargo.lock`: `hbs_view_command` 0.1.0 항목 13줄을 더할 뿐이다(의존: gpui, gpui_platform, hbs_catalog, hbs_doc, hbs_project, hbs_shell, hbs_ui). 외부 패키지의 판과 checksum은 바뀌지 않았다.

### 구현을 읽기 전에 정한 기대값

r2 리뷰의 표(`review-r2.md`)를 그대로 쓴다. 이번 회차에 다시 계산한 것은 고친 결함의 기대다.

| 입력·상태 | 기대 | 근거 |
|---|---|---|
| 본문 `"A\r\nB\nC\r"`의 각 물리 줄 | `A`, `B`, `C`가 말줄임표 없이 그려진다 | 결정 4, 수용 기준 7, `hbs_ui.md` 155줄 |
| 줄끝만 있는 물리 줄(빈 줄) | 빈 행. `…` 하나로 그리지 않는다 | 같음 |
| 너비를 넘는 한 줄 | 잘림과 `…`, 툴팁에 그 줄 전체 | 결정 4 |
| 본문 행들을 이은 바이트 | 받은 본문과 같다(줄끝 포함) | 수용 기준 7, `AGENTS.md` 2절 6 |
| Params·명령 칸 미확정 이유, 카드 실패 종류, UTF-8이 아닌 발췌 | 사람이 읽는 꼴. Rust의 Debug 이름이나 `[0x..]` 목록이 아님 | r2 리뷰 F2, T065 F3, T079 |
| 빈 지식을 불러온 뒤 행을 고르지 않음 | 공급 상태 줄이 "빈 명령 지식 (불러옴, 명령 0개)"이고, 지식 없음의 문구로 바뀌면 시험이 실패한다 | r2 리뷰 F3 |

구현과 시험은 위와 맞는다.

### 읽은 것(r2→r3)

- F1
  - `DisplayRow`에 `display: Option<SharedString>`을 더했다. `label_text()`는 `display`가 있으면 그것을, 없으면 `text`를 준다.
  - `physical_lines`는 `text`에 줄끝을 포함한 원문 줄을 그대로 두고, `display`에 줄끝을 뺀 글자를 둔다. 마지막 줄(줄끝 없음)은 `display: None`이다.
  - `make_list`는 `TruncatedLabel`에 `row.label_text()`를 넘긴다. 줄 나누기는 그대로 백그라운드 준비 단계에 있다. render의 일은 늘지 않았다.
- F2
  - `uncertainty()`가 `hbs_doc::Uncertainty` 24개를 한국어 문구로 옮긴다(T079의 표현).
  - 카드 실패는 `CardQueryErrorKind` 11개를 문구로 옮기고, 종류마다 공개 항목을 따로 보인다: 실패한 작업·원인 원문·경로·실행 오류 원문, UTF-8 오류 위치, JSON 오류 원문, 형식이 맞지 않는 위치와 값 원문, 응답 형식 원문, 도구 오류 코드·원문, 잘못된 연동 가정 ID.
  - 종료 상태는 "관측 없음"과 "종료 코드: 제공 안 됨"과 숫자를 구분한다.
  - `raw_bytes()`: UTF-8이면 글자 그대로(빈 값은 "빈 문자열 (길이 0)"), 아니면 "UTF-8 아님 · 원문 바이트 (16진수): FE 00 AB" 꼴. 대체 문자로 바꾸지 않는다.
- 시험
  - `tests/paint.rs`: `NoopTextSystem`에 위임하는 시험 글꼴 장치다. `layout_line`이 받은 글자를 기록하고 glyph id를 그 줄의 번호로 바꾼다. `glyph_raster_bounds`가 불린 줄만 "그린 글자"로 남긴다. 창, 스크린샷, GPU는 쓰지 않는다.
  - `physical_body_lines_paint_without_false_ellipsis_and_keep_long_line_tooltip`: CRLF·LF·CR의 짧은 줄, 줄끝 종류마다 빈 줄 하나, 긴 줄(`"긴 본문 "` 200번), 줄끝 없는 마지막 줄. 이은 바이트가 원문과 같고, 그린 글자에 `짧은 줄…`과 `…`이 없고, 긴 줄은 `…`로 끝나는 더 짧은 글자로 그려지고, 툴팁에 넘기는 글자가 긴 줄 전체인지 본다.
  - `card_failures_use_readable_reasons_and_lossless_hex_excerpts`: 빈 출력, UTF-8 아님, JSON 오류, 필드 형식, 도구 실패, 종료 불일치의 여섯. stderr의 `FE 00 AB` 16진수 발췌, `query failed:`·`Some(`·`Envelope {`가 없음을 본다.
  - `empty_catalog_and_unavailable_failed_supply_stay_distinct`: 고르기 전 첫 명령 행이 정확히 "빈 명령 지식 (불러옴, 명령 0개)"인지 본다.

### 변이 (review-3에서 하나씩 적용하고 `cargo test --locked -j 2 -p hbs_view_command --lib`를 돌린 뒤 되돌렸다)

| # | 변이 | 결과 |
|---|---|---|
| U1 (F1) | `DisplayRow::label_text`가 `display` 대신 `text`(줄끝을 포함한 원문 줄)를 준다 | 잡힘: `physical_body_lines_paint_without_false_ellipsis_and_keep_long_line_tooltip`(15 통과, 1 실패, exit 101) |
| U2 (F2) | Params 미확정 문구를 `"Params 미확정: {:?}"`와 `reason`으로 되돌린다(Debug 이름) | 잡힘: `malformed_command_and_unresolved_params_preserve_raw_input`(15 통과, 1 실패, exit 101) |
| U3 (F3) | 빈 지식의 공급 상태 줄을 "명령 지식 없음 (조회 전)"으로 바꾼다(r2의 T8과 같음) | 잡힘: `empty_catalog_and_unavailable_failed_supply_stay_distinct`(15 통과, 1 실패, exit 101) |

세 변이 모두 컴파일되었고 시험의 단정에서 실패했다.

변이 전마다 여유 commit이 8 GiB 이상이고 다른 cargo 빌드가 하나 이하인지 확인했다(결정 기록 37). 소스를 되돌렸고 `git status --porcelain`이 비었다.

## 수용 기준 대조

r2 리뷰에서 "확인됨"인 기준(1~6, 8~13)은 그 뒤 패널 코드의 바뀐 곳이 본문 줄 표시, 이유 문구, 실패 행뿐이라 그대로다. 16개 시험이 시험 병합 트리의 gate에서 통과했다.

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | gate의 구조 검사, 바뀐 경로 10개. `hbstudio`와 다른 패키지 무변경 |
| 3 | 확인됨 | 고르기 전 공급 상태 줄을 정확히 비교한다(`empty_catalog_and_unavailable_failed_supply_stay_distinct`). U3 |
| 7 | 확인됨 | `physical_body_lines_paint_without_false_ellipsis_and_keep_long_line_tooltip`(그린 글자), `unique_alias_fields_raw_params_and_p11_evidence`(한글·혼합 줄끝 원문). U1 |
| 9 | 확인됨 | 실패가 종류와 원문으로 보인다(`card_failures_use_readable_reasons_and_lossless_hex_excerpts`). 낡음·재시도 시험은 그대로 통과 |
| 13 | 확인됨 | gate PASS, 경로 10개 허용. 보고서의 rebase 전후 커밋, 충돌, lock 요약이 위 확인과 맞는다 |

## 결함

차단·주요 없음.

F4 [경미] `crates/hbs_view_command/src/presentation.rs` 472·491줄(`card_rows`의 `CardQueryErrorKind::Execution`과 `Shape` 갈래). 어긴 요구: 결정 4의 실패 "원인(오류의 종류와 원문)". r3에서 생긴 것이다.
   실패 방식: 두 종류의 실패에서 모델이 주는 아래 단계의 종류가 화면에 나오지 않는다. r2에서는 Debug 꼴로나마 보였다.
   - `Execution(hbs_rpc::Error)`: `hbs_rpc::ErrorKind`(Spawn, Read, CaptureLimit, Closed 등)가 없다. 작업·원인 원문·경로·발췌만 보인다. 원인 원문이 그 종류를 담는지는 오류마다 다르다.
   - `Shape { path, problem, excerpt }`: `ShapeProblem`(Missing, Null, ExpectedString, DuplicateKey{key} 등)이 없다. 위치와 값 원문만 보인다. 필드가 없음, null, 타입이 다름, 키 중복을 화면만으로 가리기 어렵다. 예: `{"schema_version":1,"ok":true,"data":{"body":123}}`은 "응답 필드 형식 오류", 위치, "해당 값 원문: 123"으로 보인다. 키 중복이면 중복된 키 이름이 보이지 않는다.
   - 위의 종류("실행·통신 실패", "응답 필드 형식 오류")와 원문은 보이므로 수용 기준 9는 충족한다. 없는 값을 기본값으로 바꾸지도 않는다.

## 이전 결함의 상태

| 결함 | 상태 | 근거 |
|---|---|---|
| F1 [주요] 본문 줄마다 가짜 말줄임표 | 해결 | 라벨에 줄끝을 뺀 글자를 넘기고, 원문 줄은 `text`에 남는다. 그린 글자를 보는 시험이 생겼고 U1을 잡는다 |
| F2 [경미] 사용자에게 보이는 Debug 꼴 | 해결 | r2의 126·143·327·411·424줄 다섯 곳이 문구 표와 16진수 발췌로 바뀌었다. U2를 잡는다. 다만 바꾸는 과정에서 두 갈래의 아래 단계 종류가 빠졌다(F4) |
| F3 [경미] 빈 지식 공급 상태 줄을 잡지 못하는 시험 | 해결 | 고르기 전 첫 행을 정확히 비교한다. r2의 T8과 같은 U3를 잡는다 |

개발자의 이의는 없다. fix-r3의 기각·보류 칸에 매니저가 F2·F3을 이번에 함께 고친다고 적었고, r3가 그대로 했다.

## 지시서의 문제

없음.

관찰(결함 아님)
1. 보고서는 gate에 `-ChangeBase da18c83…`을 넘겼다. `brief-v2.md`의 기준 줄은 192adb9다. 이 리뷰의 gate도 같은 값이고(3절 5단계), 결과가 같다.
2. r2 리뷰의 관찰 1~4(허용 키와 원문 쌍의 나란한 배치, 편집마다 본문이 비었다 다시 준비됨, 견본 폴더가 쌓임, Ambiguous 자동 선택 변이 안 함)는 그대로다.

## 확인하지 못한 것과 이유

| 항목 | 이유 |
|---|---|
| 실제 창의 그린 글자, 툴팁 외관, 높은 DPI, 한글 글리프 | 시험 글꼴 장치는 `NoopTextSystem`(글자마다 고정 폭)이라 "어느 글자가 그려졌는가"만 본다. 실제 글꼴의 너비, 말줄임 위치, 툴팁 모습은 사용자 확인 필요 |
| 견본 창: 메뉴로 행 고르기, 막대 끌기 | 견본을 띄우지 않았다(지시서). 사용자 확인 필요 |
| 실제 hilbench의 catalog·KB 카드와 실패 꼴 | 이 PC에 설치본이 없다. 가짜 backend와 `CardQuery::decode`로만 봤다. 카드 id 규칙(HC-162)과 응답 꼴(HC-203)은 연동 미검증이다 |
| 성능 목표 | 재지 않았다. r2에서 본 것처럼 만들어진 행 수가 보이는 범위에 비례한다는 것뿐이다 |

## gate 출력

시험 병합 트리(main da18c83 위)에서 main의 gate 사본을 돌렸다. 로그는 review worktree의 `target\t100r4-gate.log`다. 머리, 이 패키지의 시험, 끝부분이다.

```text
[gate] START inputs
> git merge-base --is-ancestor 192adb93de6fede40ab91080a4568345c6fa44e1 HEAD
> git merge-base --is-ancestor da18c8306f1921b5d9c7b828869a9469d21e46df HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T100-command-panel\brief-v2.md; change-base=da18c8306f1921b5d9c7b828869a9469d21e46df
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-3
...
     Running unittests src\lib.rs (target\debug\deps\hbs_view_command-57c801160d2f9837.exe)
running 16 tests
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.08s
...
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 21 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-3\Cargo.toml --metadata-path D:\hbstudio-wt\review-3\target\gate-dependencies-3631a690437242de80ff3038fd5e04e6.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 10 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

실행 결과: `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cpus=14,15`, `gate_exit=0 seconds=506`.
