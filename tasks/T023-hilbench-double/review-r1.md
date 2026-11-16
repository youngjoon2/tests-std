# T023 r1 리뷰
- task: T023-hilbench-double | round: 1 | reviewed_commit: 37e4674d09ac305ca25e491250c6c3db0643aed6
- main_at_review: 27068b11b83f2e147654e1816712d76097314a93 | merge_tree: 410ef2630432432d31f40e1cdc082aa878ac1445 | conflict: 없음
- gate_on_merge: PASS(`missing process identifier` 없음) | verdict: PASS (경미 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `27068b11b83f2e147654e1816712d76097314a93`(매니저가 알린 값과 같다). 브랜치의 기준은 2183a73이고 커밋은 하나다.
   - 2~4단계: `switch --detach 27068b1` → `merge --no-ff --no-edit 37e4674` 충돌 없음. 시험 병합 커밋은 `6524ecadaf046817d7bd161628801b9c2256c1bf`, `HEAD^{tree}`는 `410ef2630432432d31f40e1cdc082aa878ac1445`다.
   - 5단계: 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 돌린 뒤 main의 `tools\gate.ps1 -Tree $wt -Brief …\T023-hilbench-double\brief.md -ChangeBase 27068b1…`를 돌렸다. 시작 전 여유 commit은 13.4 GiB였다.
     - 결과: PASS, exit 0. 통과한 시험은 249개다.
     - `Architecture: 8 workspace modules; R1 and dependency directions PASS`이므로 T025의 개발 전용 네 규칙이 이 패키지에 대해 통과했다.
     - 대역 시험(`tests\cli.rs` 8개)은 38.73초다. gate의 시험 실행 파일 가운데 가장 길다. 다음은 hbs_doc `edit_properties`의 17.93초다.
     - 시험이 만든 `target\대역 시험 …` 폴더는 남지 않았다.
   - 6단계: `git diff --stat 27068b1...37e4674` → 7개 파일이다.
     - 루트 `Cargo.toml`: members에 `crates/hbs_hilbench_double` 한 줄
     - `Cargo.lock`: 새 패키지 항목 7줄. 의존은 `serde_json` 하나다.
     - `crates/hbs_hilbench_double/`의 Cargo.toml, README.md, src/main.rs, src/responses.rs, tests/cli.rs
     - 모두 수정 가능 경로와 허용된 보호 경로 안이다. 라이브러리, example, build script는 없다. 매니페스트의 의존은 `[dev-dependencies] serde_json = "=1.0.154"`뿐이다.
2. **구현을 읽기 전에 가정 행과 지시서에서 정한 기대값**
   - 형태: 해석 쪽(T022 리뷰)과 같은 HC-196~HC-204의 키와 규칙이다. 정상 응답은 그 규칙을 지키고, 주입 응답은 지시서 수용 기준 6의 표대로 한 가지씩 어긴다.
   - 시나리오는 실행 파일 이름으로만 고른다(결정 2). 대역 표시는 capabilities 최상위의 `hbstudio_surrogate.scenario`다(결정 1).
   - 대역은 환경 변수, 파일, 시계, stdin을 읽지 않는다. 프로세스와 네트워크도 쓰지 않는다(`AGENTS.md` Rev 9 4절 규칙 3).
3. **코드 읽기**
   - `main.rs`
     - `current_exe().file_stem()`을 ASCII 소문자로 바꿔 고른다. `hbs_hilbench_double`이면 normal이고, `hbs_hilbench_double-<목록의 이름>`이면 그 시나리오다. 그 밖은 오류다.
     - argv는 다섯 모양과 정확히 맞아야 한다. 값 자리(질의, kind, top-k, id)는 불투명하다.
     - 오류면 stdout을 비우고 stderr에 원문(debug 표기)을 쓴 뒤 exit 64로 끝난다. stderr 쓰기가 실패하면 74다.
     - 제품 소스를 검색했다. `std::env`의 쓰임은 `current_exe`와 `args_os`뿐이다. `std::fs`, `std::process::Command`, sleep, thread, stdin, 시계가 없다.
   - `responses.rs`: 키 상수마다 HC 근거가 있고, 정적 JSON 조각을 손으로 조립한다. 가정 행과 견준 결과는 다음과 같다.
     - capabilities: `schema`(자리표시 문자열), `features`(객체), 최상위 `hbstudio_surrogate`. HC-197과 결정 1에 맞다.
     - catalog: `schema`, `tool`, `commands`. 원소 다섯은 다음과 같다. 선택 키의 "있음·빔·없음"과 lifecycle 세 키의 세 상태가 모두 나온다. 분류·역할·증거 종류의 키는 없다(HC-198·HC-199).
       - Wait: 모든 선택 키가 값을 가진다.
       - WaitTime: 선택 키가 빈 값이다.
       - ExpectCanRx: 이름만 있다.
       - SendCanMsgOnce, SetContextValue: lifecycle의 일부만 있다.
     - KB: `schema_version` 1, `ok:true`, `data`. status의 data는 자리표시 문자열이다(HC-201). search는 결과 둘이다(HC-202). get에는 `id`·`body`·`sources`가 있고 이어 읽기 키는 없다(HC-203).
     - 주입 16종은 지시서 표의 12행을 모두 덮는다. `schema_version`은 `2`와 `"1"`, `ok:false`는 종료 0과 17, 이어 읽기는 `next_offset`과 `next_part`, capabilities는 envelope와 배열 features로 나뉘었다.
     - `error-zero`의 code `busy`는 문서 04 §5 L71의 예다. `placeholder-error`는 모르는 값이다.
   - 해석기와 독립인지
     - 이 패키지는 `hbs_hilbench`에 어떤 종류로도 의존하지 않는다(매니페스트, lock, gate 규칙 1·2).
     - 값이 T022의 fixture와 겹치지 않는다. T022는 `FAKE`, `fake:`…이고 대역은 `placeholder-*`와 문서의 예시 이름이다.
     - 겹치는 것은 가정 행이 정한 키 이름뿐이다.
     - 리뷰어가 확인할 수 있는 범위에서는 손으로 옮긴 것이다(소스를 읽었는지 여부는 확인할 수 없다).
   - `tests/cli.rs`
     - 빌드된 실행 파일을 worktree `target` 아래 `대역 시험 <pid> <n>` 폴더에 복사하고 `CREATE_NO_WINDOW`로 띄운다. stdin은 열어 둔 채다.
     - stdout EOF를 채널로 받고 `recv_timeout(10초)`로 상한을 둔다. 넘으면 자기 자식만 `kill`하고 실패한다.
     - 출력은 serde_json으로 읽어, HC 행에서 직접 적은 규칙(키, 타입, 배열, `source:line` 꼴, 금지 키)과 견준다. 응답 표의 상수나 함수를 쓰지 않는다.
     - 주입 확인은 대상 조회의 형태와 종료 코드를 본다. 대상 밖 조회는 정상 바이트와 같은지 본다(대역 표시만 다름).
4. **변이 시험** (한 번에 하나씩. 매번 `crates/hbs_hilbench_double/src`를 되돌리고 `cargo test -j 4 -p hbs_hilbench_double --test cli`. 스크립트는 scratchpad의 `t023r1_mutate.py`, `t023r1_mutate.ps1`)

   | 변이 | 내용 | 결과 |
   |---|---|---|
   | first_name_dropped | 정상 catalog 첫 원소의 `name` 빠짐 | 잡힘(2) |
   | missing_name_noop | missing-name이 `name`을 빼지 않음 | 잡힘 |
   | exit_mismatch_zero | exit-mismatch가 종료 0 | 잡힘 |
   | extra_keys_noop | extra-keys가 키를 더하지 않음 | 잡힘 |
   | marker_fixed_normal | 대역 표시가 늘 `normal` | 잡힘(2) |
   | non_utf8_everywhere | non-utf8이 다섯 조회 모두를 깸 | 잡힘 |
   | no_empty_state | 정상 catalog에 "빔" 상태가 없음 | 잡힘 |
   | schema_string_int | schema-string이 정수 1을 냄 | 잡힘 |
   | case_sensitive | 이름 비교가 대소문자를 가림 | 잡힘 |
   | unknown_name_normal | 모르는 이름을 normal로 | 잡힘 |
   | **search_kind_unchecked** | `kb search`의 넷째 자리가 `--kind`인지 보지 않음(빈 값만 아니면 받음) | **살아남음(F1)** |
   | get_json_unchecked | `kb get`의 끝이 `--json`인지 보지 않음 | 잡힘 |
   | stderr_on_success | 성공 응답에도 stderr를 씀 | 잡힘(6) |
   | stdin_wait_one | next-part의 kb get이 stdin EOF를 기다림 | 잡힘(10초 상한에 걸려 실패) |

   - 14개 가운데 13개가 잡혔다. 괄호가 없으면 실패한 시험은 하나다.
   - 끝난 뒤 `git status --porcelain`은 비어 있고, `target`에 시험 폴더가 남지 않았다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | 실행 파일만 있다. 일반·build 의존이 없다. gate의 개발 전용 검사 PASS. 보고서에 `cargo tree -e normal` 출력이 있다 |
| 2 | 확인됨 | 다섯 argv. 값 자리의 빈 문자열, 공백, 한글, 따옴표. 짝 없는 UTF-16 인자와 파일 이름 |
| 3 | 확인됨 | 수행한 검증 3. 시험이 출력 JSON을 가정 행의 규칙으로 읽는다 |
| 4 | 확인됨 | 정상 출력의 stderr는 비어 있다. 환경 변수를 읽지 않는다(소스 검색) |
| 5 | 확인됨 | 한글·공백 폴더의 사본, 이름 규칙, ASCII 대소문자 무시 |
| 6 | 확인됨 | 17종 × 5조회 × 2회, README의 표 |
| 7 | 확인됨 | 모르는 이름 여섯, 모르는 인자 열아홉(범위 밖 하위 명령, `--mock`, 빠진 `--json`, 순서, 추가 인자). 모두 stdout이 비고 원문이 붙고 0이 아닌 코드다 |
| 8 | 확인됨 | 바이트와 종료 코드가 같다. stdin을 연 채 끝난다 |
| 9 | 확인됨 | 모든 시나리오의 capabilities에 표시가 있다. 예외는 capabilities를 깨는 empty-output, two-json이다. capabilities-envelope는 `data` 안에 있다. README에 적혀 있다 |
| 10 | 확인됨 | 키 상수의 HC 주석, README의 필드별 출처 표. `ALLOWED_KEYS`(45행) 한 곳 |
| 11 | 확인됨 | README에 연동 미검증의 경계, 이름 규칙, 시나리오 표, 대역 표시, 설정 1(스위치 없음), 답하지 않는 것이 있다 |
| 12 | 확인됨 | gate 규칙 3 PASS. 다른 매니페스트는 바뀌지 않았다 |

## 결함

F1 [경미] `crates/hbs_hilbench_double/src/main.rs`의 `query`, `kb search` 갈래의 `kind == "--kind"` 조건. `tests/cli.rs`의 `unsupported_commands_missing_flags_and_reordered_arguments_are_errors`.
- 어긴 요구: 테스트 규칙(동작이 깨지면 실패해야 한다). 수용 기준 7("모르는 인자 … 시험이 각 경우를 확인한다")과 관련된다.
- 실패 방식
  - 변이 search_kind_unchecked는 넷째 자리가 `--kind`인지 보지 않고 빈 값만 아니면 받는다. 이 변이에서 대역 시험 8개가 모두 통과한다.
  - 그러면 `kb search <질의> --type command --top-k 5 --json`처럼 `--kind` 자리에 다른 플래그가 온 요청에 정상 검색 응답을 내도 시험이 알리지 않는다.
  - 시험의 오류 사례 가운데 search는 `--json` 빠짐과 `--kind`/`--top-k` 순서 바꿈뿐이다. 둘 다 다른 조건에서 걸린다.
- 지금의 코드는 그런 요청을 오류로 거절한다(코드 읽기). 시험이 그것을 고정하지 않는다는 것만 결함이다.

## 지시서의 문제

없음.
- 결정 2는 "그 밖은 `hbs_hilbench_double-<시나리오>`"라고 적었다. 구현은 `hbs_hilbench_double-normal`도 normal로 받는다. README에 그렇게 적혀 있다. 해가 없어 결함으로 세지 않았다.

## 매니저가 물은 것

1. **가정 행에서 손으로 옮겼는가**: 그렇게 보인다(수행한 검증 3). 의존, 값, 구조가 해석기와 겹치지 않는다. 시험의 기대값도 응답 표가 아니라 가정 행의 규칙에서 나왔다.
2. **10초 제한과 gate 시간**
   - 시험 규칙에 맞다. `recv_timeout`은 stdout EOF라는 사건을 기다리는 상한이다. sleep도 폴링도 아니다.
   - 상한을 넘으면 그 시험이 띄운 자식만 `kill`한다(`AGENTS.md` 3절 "자기가 띄운 프로세스만").
   - 대역이 stdin을 기다리면 이 상한에 걸려 실패한다. 수용 기준 8을 잡는 장치다(변이 stdin_wait_one).
   - gate 시간: 리뷰어의 실행에서 38.7초, 개발자의 실행에서 44.8초다. 받아들일 만하다고 본다.
     - 프로세스는 약 200번 띄운다. 시나리오 17종마다 실행 파일을 한 번 복사한다.
     - `cli.rs`의 시험 8개는 cargo의 기본값대로 동시에 돌 수 있지만, 한 시험 안의 실행은 차례대로다. 그래서 동시에 떠 있는 대역은 많아야 8개다.
     - 실행 파일 하나는 즉시 끝나므로 메모리 부담은 작다.
3. **대역 표시가 capabilities에만 있다는 메모와 README**
   - 맞다. README는 표시를 "capabilities의 최상위"에 둔다고 적었고, "대상 밖 조회는 정상과 같은 응답"이라고 적었다. 실제로 catalog와 KB 응답에는 표시가 없다.
   - 다만 README에는 그 결과가 적혀 있지 않다. catalog나 KB 응답 하나만으로는 대역에서 온 것인지 알 수 없고, 같은 실행 파일의 capabilities와 묶어야 안다는 점이다. 접점 7 설명 문서(T022) 6절에는 이 책임이 모델 계층에 있다고 적혀 있다. 결함이 아니라 의견이다.
4. **HC-196 ⑦의 "겹친 키" 주입 시나리오**: 결함으로 세지 않았다. T024에서 더할 것으로 적는다. ⑦의 문장에 따르면 세 경우가 다르게 답해야 한다.
   - 최상위 키가 겹침. 예: KB envelope의 `ok`. 형태 오류여야 한다.
   - 행이 구조를 정한 안쪽 객체의 키가 겹침. 예: catalog 원소의 `name`, `features`의 기능 이름, 대역 표시 객체의 `scenario`. 형태 오류여야 한다.
   - 원문 그대로 넘기는 값의 안쪽에서 키가 겹침. 예: `schema`, `tool`, `kb status`의 `data`, `next_part`의 안쪽. 오류가 아니고 원문에 남아야 한다.
   - 지금의 정상과 주입 응답에는 겹친 키가 없다. 그래서 ⑦이 생겨도 기존 시나리오의 기대는 바뀌지 않는다.

## 확인하지 못한 것과 이유

- 대역을 해석기(T022)로 읽는 것: T024의 범위다. T022는 아직 병합되지 않았다(r2 진행 중).
- 앱의 설정 1에 넣어 쓰는 것: 앱이 아직 없다.
- 실제 hilbench와의 대조: 이 PC에 설치본이 없다. 대역의 응답은 가정 행의 실행 가능한 사본일 뿐이고, 모두 연동 미검증이다(README에 적혀 있다).
- 개발자가 해석기의 소스를 읽지 않았다는 것: 결과물로만 판단했다.

## gate 출력

시험 병합 트리. main 사본(`D:\hbstudio\tools\gate.ps1`)으로 돌렸다. 전체 로그는 `D:\hbstudio-wt\review-2\target\t023r1-gate.log`다.

```text
[gate] START inputs
> git merge-base --is-ancestor 2183a738e891f64c906979dcc411ba8d605cc870 HEAD
> git merge-base --is-ancestor 27068b11b83f2e147654e1816712d76097314a93 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T023-hilbench-double\brief.md; change-base=27068b11b83f2e147654e1816712d76097314a93
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
[gate] START clippy
[gate] START tests
...
     Running tests\cli.rs (target\debug\deps\cli-d347f5176c6d69ce.exe)
running 8 tests
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 38.73s
...
(전체 249개 통과, 실패 0)
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 7 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
