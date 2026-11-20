# S2-C2f 보고
- rev: 14 | package: S2-C2f | status: done
- branch: pkg/S2-C2f | commit: 7db136d773448ff70c3f6333174382e73640d828 | gate: PASS

## 변경 요약

### S2-C2f

- 커밋: `7db136d773448ff70c3f6333174382e73640d828`, 바탕은 `78149aa84272118829d86ef6c2a324c22ab2e085`이다. worktree는 D:\hbstudio-wt\g1이고 작업 트리는 깨끗하다.
- 한 일: `D:\hbstudio-wt\g1\crates\hbs_workspace\src\settings.rs`의 `decode`에서 `TomlError::Syntax` 패턴에 `..`을 더했다(`{ range, detail }` → `{ range, detail, .. }`). 그 위에 발췌를 쓰지 않는 이유를 주석 두 줄로 적었다. 바뀐 파일은 이것 하나다. `BrokenFile`, 계약 문서, fixture, 시험은 그대로다.
- 계획과 달라진 곳과 이유: 없음. 새 `excerpt`는 쓰지 않았다. `hbs_workspace.md` 27.7절 6번에 따르면 `BrokenFile`은 해석기가 준 범위와 글만 가진다. 같은 절은 "계약 23의 규칙으로 줄, 칸, 발췌를 주는 접근자는 행 a2다"라고 정했다. 지금 발췌를 쓰면 행 a2의 일을 앞당기게 된다. 이 고침은 계약 23이 하류 크레이트에 한 수리(`hbs_files.md` 14.2절: `hbs_cli`와 `hbs_simhost`에 `..`을 더했다)와 같은 꼴이다.
- 주도 세션에 넘길 요청: 없음.

## 수용 기준별 근거

1. 핵심 gate가 통과한다. 아래 "gate 출력"의 마지막 줄이 `[gate] PASS (core: ...)`다. gate가 고른 크레이트는 다섯이다: 바뀐 파일이 속한 `hbs_workspace`와, 범위의 `crate` 줄 넷(`hbs_view_settings`, `hbs_view_explorer`, `hbs_view_source`, `hbstudio`). 이 다섯에 clippy가 두 번(비시험 대상, 모든 대상) 돌았고 `cargo test --all-features --locked`가 돌았다.
2. 계약 27의 시험이 고치지 않은 채 통과한다. 시험 파일은 바꾸지 않았다(diff에는 `settings.rs` 한 파일만 있다). `tests\hbs_workspace.rs`의 시험 159개가 통과했다. 그 가운데 깨진 설정 파일에 대한 답을 보는 시험은 넷이다:
   - `surface::contract27::settings::a_broken_file_keeps_the_parsers_place_outside_equality`
   - `settings::a_file_that_cannot_be_used_leaves_every_value_unknown`
   - `settings::each_settings_case_reads_as_its_snapshot`
   - `fixture::contract27::each_settings_snapshot_agrees_with_its_text`

## 설계 결정과 이유

- `excerpt: _`가 아니라 `..`을 썼다. 계약 23이 하류에 한 수리(`hbs_files.md` 14.2절)와 같은 꼴이고, 컴파일에 필요한 가장 작은 변경이다.
- 발췌를 `BrokenFile`에 싣지 않았다. 27.7절 6번이 그 접근자를 행 a2(S2-CGb2)에 맡겼다. 지금 실어도 `BrokenFile`끼리의 비교가 언제나 같음이라서 계약 27의 답은 바뀌지 않는다. 다만 범위 밖의 표면을 더하는 일이 된다.

## gate 출력

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\S2-C2f\scope.txt base=78149aa84272118829d86ef6c2a324c22ab2e085; 1 changed path(s)
[gate] policy from D:\hbstudio-wt\g1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 1 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 282 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 353 include_str!/include_bytes! call(s) in 16 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1090 files outside legacy/ (1088 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 107 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 162 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_workspace]; crate entries [hbs_view_settings, hbs_view_explorer, hbs_view_source, hbstudio]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 668 file(s) from 29 dep-info file(s); none under legacy/, every .rs file scanned; 209 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
> cargo test -j 2 -p hbs_workspace -p hbs_view_settings -p hbs_view_explorer -p hbs_view_source -p hbstudio --all-features --locked
     Running tests\hbs_view_explorer.rs   test result: ok. 33 passed; 0 failed; 0 ignored
     Running tests\hbs_view_settings.rs   test result: ok. 34 passed; 0 failed; 0 ignored
     Running tests\hbs_view_source.rs     test result: ok. 41 passed; 0 failed; 0 ignored
     Running examples\measure\main.rs     test result: ok. 2 passed; 0 failed; 0 ignored
     Running hbs_workspace src\lib.rs     test result: ok. 9 passed; 0 failed; 0 ignored
     Running tests\hbs_workspace.rs       test result: ok. 159 passed; 0 failed; 0 ignored
     Running tests\hbstudio.rs            test result: ok. 40 passed; 0 failed; 0 ignored
   Doc-tests hbs_workspace                test result: ok. 4 passed; 0 failed; 0 ignored
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

`[gate]` 줄은 원문 그대로다. cargo 시험 줄은 대상마다 `Running`과 `test result`를 한 줄로 합쳤고, 시험이 0개인 대상은 뺐다. 전체 로그는 D:\hbstudio-wt\g1\target\gate-S2-C2f.log에 있다.

## 계약과 다른 점, 남은 것

없음. 깨진 설정 파일의 줄, 칸, 발췌를 주는 접근자는 계약대로 행 a2(S2-CGb2)의 몫으로 남는다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

- report.md 쓰기가 막혔다. 위 내용을 D:\hbstudio-wt\coord\packages\S2-C2f\report.md에 옮겨 달라.
