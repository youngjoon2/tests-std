# T024 r1 리뷰
- task: T024-hilbench-contract | round: 1 | reviewed_commit: 6b2fd7fa201dd4833032ce90f01c0ec83d766aa5
- main_at_review: 00d8ca71886d6984342510728b5c147183b60b15 | merge_tree: 5123069a6388d516ed27fb1f0dfd657d60ee5c5b | conflict: 없음
- gate_on_merge: PASS(`missing process identifier` 없음) | verdict: PASS (결함 없음)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 변이 시험은 main 95341b492f2c0b609a7b7ca36734007c58b70608 위의 시험 병합(tree `6408f75566088390f05b1ba9a2cfd16870d72378`)에서 했다. 그 뒤 main에 들어온 것은 hbs_plan(T031)과 문서뿐이라 결과는 같다.

대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `00d8ca71886d6984342510728b5c147183b60b15`(매니저가 알린 값과 같다). 브랜치의 기준은 5744336이고 커밋은 하나다.
   - 2~4단계: `switch --detach 00d8ca7` → `merge --no-ff --no-edit 6b2fd7f` 충돌 없음. 시험 병합 커밋은 `7483232ca33a4ab154aebfce136ba27ea4f68639`, `HEAD^{tree}`는 `5123069a6388d516ed27fb1f0dfd657d60ee5c5b`다.
   - Cargo.lock: 병합 결과에서 `hbs_hilbench_double`의 의존은 hbs_catalog, hbs_hilbench, serde_json이다. 이 작업이 더한 두 줄 그대로다.
   - 5단계: 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 돌린 뒤 main의 `tools\gate.ps1 -Tree $wt -Brief …\T024-hilbench-contract\brief.md -ChangeBase 00d8ca7…`를 돌렸다. 시작 전 여유 commit은 12.9 GiB였다.
     - 결과: PASS, exit 0. 통과한 시험은 298개다.
     - `Architecture: 8 workspace modules; R1 and dependency directions PASS`다. 개발 전용 규칙 1·2가 dev 의존 둘을 받아들였다.
     - gate 전체는 111초였다(빌드 캐시가 따뜻한 상태).
     - 대역 시험은 `tests\cli.rs` 28.94초(10개), `tests\contract.rs` 20.19초(4개)다. 그다음으로 긴 것은 hbs_doc `edit_properties` 17.37초다.
     - `query owned tree: missing process identifier`는 나오지 않았다.
   - gate 뒤 남은 것
     - 이름이 `hbs_hilbench_double%`인 프로세스 가운데 실행 파일이 이 worktree의 `target\` 아래인 것을 찾았다. 0개다. 프로세스의 이름과 실행 경로만 읽었고, 창은 읽지 않았다.
     - `target\`의 `계약 시험*`, `대역 시험*` 폴더도 0개다.
   - 6단계: `git diff --stat 00d8ca7...6b2fd7f` → 6개 파일이다.
     - `Cargo.lock`
     - 대역의 `Cargo.toml`: dev 의존 `hbs_hilbench`(path), `hbs_catalog`(workspace)
     - `README.md`, `src/responses.rs`, `tests/cli.rs`, `tests/contract.rs`(새 파일)
     - 모두 수정 가능 경로와 허용된 보호 경로 안이다. 매니페스트의 일반·build 의존은 없다.
2. **기대값의 출처** (매니저 질문 1)
   - 가정 행과 문서에서 따로 적은 것
     - 시나리오 × 조회의 결과 종류(`MATRIX`)
     - 오류의 종류, 경로, 문제, 원문 조각, 종료 코드, stderr
     - 근거 HC 목록과 상태(`CONTRACTS`)
     - "제공 안 됨"과 빈 값, 부분과 전부, 세 버전과 분류·역할·증거 종류의 미제공
   - `MATRIX`는 지시서 수용 기준 3의 표와 한 줄씩 같다. 겹친 키 세 줄과 정상 줄이 더해졌다. `CONTRACTS`는 접점 7 문서 5절의 표를 순서대로 적었고, `Query::contracts()`와 모든 제공 값의 Evidence 양쪽과 견준다.
   - 자리표시 값(`placeholder-*`, 명령 목록과 alias)은 이번 작업이 README에 새로 적은 "정상 fixture의 고정 값" 표에서 온다.
     - 그 표는 대역 자신의 설계값이다. 그래서 이 부분은 해석기와 독립인 기대값이 아니라, 대역 응답과 README의 일치를 보는 것이다.
     - 의미가 없는 값이라 다른 출처가 있을 수 없다. 받아들일 만하다고 본다.
     - 해석기의 fixture나 내부 타입을 쓴 흔적은 없다. import는 공개 표면뿐이다.
3. **코드 읽기**
   - `contract.rs`
     - 대역을 `target\계약 시험 <pid> <n>\`에 시나리오 이름으로 복사하고, CWD를 `작업 폴더`로 한다.
     - `Request::new(Some(경로), cwd, query)` 하나를 `execute`로 한 번 돌린다.
     - future는 시험 안의 `Wake`/`park`로 기다린다. sleep, 폴링, 재시도가 없다.
     - launch spec의 경로와 CWD를 견주고, 종료 정책은 `Cooperative`인지 본다.
   - `responses.rs`
     - `duplicate-top`: KB 셋의 최상위에 `"ok":false,"\u006fk":true`
     - `duplicate-command`: `commands[1]`에 `"name"` 둘
     - `duplicate-opaque`: catalog의 schema·tool과 status의 data에 `{"placeholder-key":1, "placeholder-key":2}`
     - 기존 시나리오의 분기는 바뀌지 않았다.
   - `cli.rs`
     - `search_rejects_type_in_the_fourth_argument_position`(T023 F1)
     - `duplicate_scenarios_preserve_the_injected_bytes_and_unaffected_queries`: stdout 바이트에서 키가 두 번(escape 포함) 있는지 세고, 결정성과 대상 밖 조회가 정상 바이트와 같은지 본다.
4. **변이 시험** (한 번에 하나씩. 매번 두 크레이트의 `src`를 되돌리고 `cargo test -j 4 -p hbs_hilbench_double --test contract`. 스크립트는 scratchpad의 `t024r1_mutate.py`, `t024r1_mutate.ps1`)

   | 변이 | 고친 곳 | 내용 | 결과 |
   |---|---|---|---|
   | d_dup_command_off | 대역 | duplicate-command가 두 번째 name을 넣지 않음 | 잡힘 |
   | d_opaque_spacing | 대역 | 원문 값의 쉼표 뒤 공백이 사라짐 | 잡힘 |
   | d_next_offset_value | 대역 | next_offset 값 7 → 8 | 잡힘 |
   | p_offset_ignored | 해석기 | next_offset만 있으면 "전부" | 잡힘 |
   | p_dup_first_wins | 해석기 | 겹친 키에서 앞 값을 남김 | 잡힘 |
   | p_caps_drop_hc102 | 해석기 | capabilities 근거에서 HC-102 빠짐 | 잡힘(2) |

   - 6개가 모두 잡혔다. 두 구현 중 어느 쪽이 행에서 벗어나도 계약 시험이 알린다. 끝난 뒤 `git status --porcelain`은 비어 있다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | 한글·공백 폴더의 시나리오 사본과 한글·공백 CWD. launch spec과 견준다 |
| 2 | 확인됨 | `normal_snapshot_exposes_unverified_values_absence_and_alias_collisions`와 정상 줄. 근거 표, 대역 표시 `normal`, 스냅샷 명령과 alias(`WaitTime`의 모호한 조회 포함), 미제공과 빈 값, 미검증, 분류·역할·증거 종류와 세 버전의 미제공, 검색 순서·중복·MoreUnknown, 카드 전부와 HC-161·HC-203 |
| 3 | 확인됨 | 17개 주입 줄. 응답을 받은 오류에는 발췌, 종료 코드, stderr가 붙는다. 대상 밖 조회는 정상 값이고, 대역 표시는 시나리오 이름이다 |
| 4 | 확인됨 | 세 경우가 각각 하나씩 있다. 최상위 경우는 escape(`\u006fk`)다. 바이트 확인은 `cli.rs`가 한다. 대상 밖 조회는 정상과 같다 |
| 5 | 확인됨 | 모르는 이름에서 EmptyStdout, stderr에 원래 이름, exit 64 |
| 6 | 확인됨 | 없는 파일, 상대 경로, 실재하는 가짜 `.cmd`가 각각 MissingExecutable, RelativeExecutable, ScriptShim이다. 원래 경로가 보존되고 진단 셋은 None이다. `.cmd`는 실행되지 않는다 |
| 7 | 확인됨 | 리뷰어의 gate 뒤 남은 대역 프로세스 0, 시험 폴더 0 |
| 8 | 확인됨 | 넷째 자리 `--type`이 exit 64, 빈 stdout, 원래 argv로 거절된다(T023 r1의 변이 search_kind_unchecked로 잡히는 시험) |
| 9 | 확인됨 | README "대역 표시"의 문장 |
| 10 | 확인됨 | 어긋남 "없음". 리뷰어의 시험 병합 gate에서도 계약 시험이 모두 통과한다 |
| 11 | 확인됨 | 보고서, `contract.rs`, `cli.rs` 머리의 문구 |
| 12 | 확인됨 | gate Architecture PASS. 보고서의 `cargo tree -e normal` 출력은 패키지 한 줄이다 |

## 결함

없음.

## 매니저가 물은 것

1. **기대값의 출처**: 위 수행한 검증 2.
2. **겹친 키 세 시나리오가 HC-196 ⑦을 덮는가**: 덮는다고 본다.
   - 수용 기준 4는 세 경우를 "적어도 하나씩"이라고 했고, 그것을 지킨다. 최상위 경우는 escape로 쓴 같은 키다.
   - 둘째 경우가 catalog 원소의 `name` 하나뿐이어도 충분하다고 본다. 이유는 둘이다.
     - 해석기는 키를 읽는 모든 객체를 같은 읽기 함수 하나로 처리한다(T022 r2 리뷰 수행한 검증 3).
     - `features`의 기능 이름, 대역 표시의 `scenario`, `lifecycle`, `error`, `results` 원소의 겹침은 T022 r2의 단위 시험(`tests/duplicates.rs`)이 바이트 입력으로 이미 고정한다.
   - 끝에서 끝까지 확인이 더하는 것은 프로세스를 거친 경로뿐이다. 그 경로는 객체 종류와 상관없이 같다.
3. **대역 패키지의 시험 시간**
   - 리뷰어의 실행: `cli.rs` 28.9초, `contract.rs` 20.2초, 합 약 49초. gate 전체는 111초다.
   - 개발자의 실행: 62.7초와 43.1초다. 같은 시험이 두 배 넘게 차이 나므로, 시간은 대부분 PC 부하에 따른 프로세스 띄우기 비용으로 보인다.
   - 프로세스를 띄우는 횟수
     - `cli.rs`: 시나리오 행렬 17 × 5 × 2 = 170, 겹친 키 시험 약 35, 그 밖 수십
     - `contract.rs`: 20 × 5 = 100과 몇 번
   - 지금은 받아들일 만하다고 본다. 60초 표시는 cargo의 느린 시험 안내이고 실패가 아니다. 한 실행의 10초 상한(`cli.rs`)에도 여유가 크다.
   - 다만 대역 시험은 이미 gate의 시험 시간에서 가장 큰 몫이다. T029(MCP 쪽)는 연결마다 여러 메시지를 주고받는 시나리오를 더할 것이다.
   - 그래서 T029 지시서에 대역 시험 전체의 시간이나 프로세스 수의 예산을 수용 기준으로 적고, 보고서에 시간을 적게 하는 편이 좋다고 본다(어떻게 줄일지는 개발자가 정한다).
4. **T023 r1의 F1과 README**: 둘 다 들어갔다(수용 기준 8·9).
5. **실행 실패의 종류를 Debug 이름으로 견주는 것**: 시험 규칙에 맞다고 본다.
   - 개발 전용 규칙 2가 대역의 dev 의존을 `hbs_hilbench`, `hbs_catalog`로 한정한다. 그래서 시험은 `hbs_rpc::ErrorKind`를 이름으로 쓸 수 없고, 해석기도 그 열거형을 다시 내보내지 않는다.
   - 견주는 대상은 derive된 Debug가 내는 단위 변형의 이름이다. 결정적이다.
   - 변형 이름이 바뀌거나 필드가 생기면 시험은 조용히 지나가지 않고 실패한다. 동작이 깨지면 실패해야 한다는 규칙에 맞는다.
   - 오류 설명 문구를 견주지 않는다.
   - 종료 정책(`Cooperative`)도 같은 방식이다.

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- 실제 hilbench와의 대조: 이 PC에 설치본이 없다. 대역 통과는 연동 완료가 아니다(TS-10).
- 대역의 자리표시 값과 README 표의 일치는 같은 작성자가 만든 두 곳의 일치다(수행한 검증 2).
- 부하가 큰 때의 10초 상한: 리뷰어의 실행에서는 여유가 컸다. 개발자 실행처럼 두 배 느린 때에도 한 실행이 10초에 가깝지는 않을 것으로 보지만 재지 않았다.

## gate 출력

시험 병합 트리. main 사본(`D:\hbstudio\tools\gate.ps1`)으로 돌렸다. 전체 로그는 `D:\hbstudio-wt\review-2\target\t024r1-gate.log`다.

```text
[gate] START inputs
> git merge-base --is-ancestor 574433614d3b0e14cd5cae6c82e33e7467ec8151 HEAD
> git merge-base --is-ancestor 00d8ca71886d6984342510728b5c147183b60b15 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T024-hilbench-contract\brief.md; change-base=00d8ca71886d6984342510728b5c147183b60b15
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
[gate] START clippy
[gate] START tests
...
     Running tests\cli.rs (target\debug\deps\cli-244933025391784b.exe)
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 28.94s
     Running tests\contract.rs (target\debug\deps\contract-42632e710d46084b.exe)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.19s
...
(전체 298개 통과, 실패 0)
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-4fb9a8991eec4a3d9514362133a8a8ac.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
