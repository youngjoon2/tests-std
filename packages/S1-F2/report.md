# S1-F2 보고
- rev: 14 | package: S1-F2 | status: done
- branch: pkg/S1-F2 | commit: 2d193b09b5c0537cadfd606d4052a7f4ba284804 | gate: PASS

## 변경 요약

1. `crates/hbs_wire/tests/support/mod.rs`: 시험 매크로 `transcript!`(`include_str!(concat!(...))`)를 없앴다.
   - 대화록 여덟과 `variants.lines`를 상수 아홉으로 읽는다. 상수마다 글자 경로 하나를 받는 `include_str!`이고, 매크로 몸 밖에 있다.
   - `transcripts()`는 (이름, 글, 줄 수) 표에서 `File`을 만든다. 이름은 읽은 파일의 줄기 그대로다.
   - `variants()`는 상수 `VARIANTS`를 쓴다.
   - 시험의 동작은 같다.
2. `crates/hbs_cli/tests/scenarios/peer.rs`:
   - 시험 `sim_lost`의 doc 주석에, 상대가 끝나는 때와 호스트가 쓰는 때의 차례를 정하는 사건 셋을 적었다(아래 수용 기준 1).
   - 근거 1의 전제를 단언으로 더했다. 대본의 마지막 줄은 `! exit 1`이고, 바로 위 줄은 마지막 요청 줄(`> ` 줄)이다. 그래서 둘 사이에 응답 줄이 없다.
   - 모듈 머리 주석과 멈춤 시험의 주석에 이 연결을 적었다. 근거 2는 멈춤 시험이 결정적으로 본다.
   - 대본, 기준 기록, 대화록, 제품 코드, `hbs_testkit`은 바꾸지 않았다.

## 수용 기준별 근거

1. **`sim_lost`의 차례는 사건으로 정해진다.** 따른 계약은 `hbs_testkit.md` 6.3절 4, `hbs_cli.md` 6.5절과 6.6절 2, 그리고 `hbs_rpc.md`의 세 곳이다: "stdout EOF" 행, "종료된 연결에 송신" 행, 최초 종료 이유를 덮어쓰지 않는다는 44행.
   - **근거 1. 상대는 사건 하나 바로 뒤에 끝난다: 호스트의 마지막 요청(`rpc:7`, 창의 첫 표본)을 LF까지 받은 것.**
     - 대본에서 그 요청 줄 아래에는 응답 줄이 없고 `! exit 1`이 온다. 그래서 상대는 그 줄을 읽어 일지에 적고 끝난다.
     - LF는 프레임의 마지막 바이트다. 상대가 LF를 읽기 전에 파이프는 프레임 전부를 받았고, 호스트의 그 쓰기는 끝났다. 따라서 상대가 끝날 때 진행 중인 호스트의 쓰기는 없다.
     - 시험은 이것을 두 곳에서 본다.
       - 대본의 모양: 새 단언.
       - 일지: 요청 일곱이 온전히 있고, 마지막 요청은 LF로 끝나며, 그 뒤에는 아무것도 없다. `replayed`의 `received == requests(..)`와 `lines_of`의 LF 끝 단언이 이것을 본다.
   - **근거 2. 요청과 그 답 사이에 호스트는 아무것도 쓰지 않는다.**
     - 걸려 있는 교환은 언제나 하나다(`hbs_cli.md` 6.5절).
     - 멈춤 시험 `a_simulator_that_does_not_answer_is_lost_at_the_deadline`은 같은 요청 뒤에서 상대를 붙잡아 둔다. 그리고 그 요청 뒤에 일지에 아무것도 없음을 본다.
     - 이 확인은 시각에 기대지 않는다. 붙잡힌 상대는 호스트가 stdin을 닫을 때까지 모든 바이트를 읽어 적고, 호스트는 상대가 끝날 때까지 기다린다.
   - **근거 3. 그 요청의 답은 연결의 끝 자체다.**
     - 상대의 stdout이 끝에 닿으면 최초 끝 이유 `StdoutClosed`가 저장되고, 다시 바뀌지 않는다.
     - 끝난 연결로 보내는 요청은 쓰기 전에 거절된다(`Closed`, 새 메시지 없음).
     - `port_lost` 뒤에 호스트는 요청을 더 보내지 않는다(6.6절 2).
   - 그러므로 상대가 끝난 뒤, 호스트가 stdout의 끝을 보기 전에 파이프에 닿는 호스트의 쓰기는 없다. 첫 끝 이유로 `pipe_write_failed`가 나올 수 없다.
   - 같은 근거를 시험 주석(`sim_lost` 위의 doc 주석)에 적었다.
   - 참고로 `scenarios::peer::sim_lost`를 따로 20번 돌렸고 20번 모두 통과했다. 이 반복은 근거가 아니라 참고다.
2. **`hbs_wire` 시험이 읽는 파일마다 글자 경로의 `include_str!`가 있다.** 대화록 여덟과 `variants.lines`, 모두 아홉이다.
   - gate 줄: `[gate] Compile-time reads: 147 include_str!/include_bytes! call(s) in 9 crate(s); 0 unresolved (the source does not name the file)`.
   - 선택 줄의 `unresolved readers []`도 같은 것을 보인다.
3. 핵심 gate는 PASS다. 선택은 `hbs_cli`와 `hbs_wire`이고, 그 시험이 모두 통과했다. `hbs_cli` 통합 시험은 65개이고 `scenarios::peer::sim_lost`가 들어 있다.

## 설계 결정과 이유

1. **대본은 바꾸지 않았다.**
   - 결정 19절이 고른 길은 "호스트의 마지막 쓰기를 읽은 뒤에만 상대가 끝난다"다. 기준 대화록을 대본으로 그대로 쓰면 이미 그렇다. `! exit 1`이 마지막 `> ` 줄 바로 아래에 있다.
   - 더 늦은 사건은 이 세션에 없다. `rpc:7` 뒤에 호스트는 끝을 보기 전까지 쓰지 않는다. 상대가 입력을 더 기다리게 하면 호스트 한도가 지나 `deadline`이 된다. 그것은 멈춤 시험이다.
   - "두 낱말을 다 받는다"는 다른 길은 쓰지 않았다. 수용 기준 1과 기준 기록(`stdout_closed`)에 맞지 않는다.
2. **새 단언이 잡는 변이.** 대본이 바뀌어 `! exit`가 응답 줄 뒤에 오거나 다른 요청 뒤에 오는 변이를 잡는다. 그런 대본에서는 상대가 호스트의 다음 쓰기와 경합하며 끝난다. 상대가 마지막 요청을 온전히 받았다는 것은 일지 대조(`replayed`)가 본다.
3. **근거 2는 이미 있는 멈춤 시험에 맡겼다.** 시험을 새로 만들지 않고 주석으로 이었다. 호스트가 `rpc:7`의 답을 기다리지 않고 다음 요청을 쓰는 변이는 그 시험의 일지 대조가 결정적으로 잡는다.
4. **`hbs_wire`는 상수 표로 썼다.**
   - `include_str!`를 인자로 받는 매크로도 gate가 풀 수 있다. 그래도 `hbs_cli`의 `peer.rs`처럼 상수로 썼다. 매크로가 남을 까닭이 없었다.
   - 매크로는 이름과 경로를 하나로 묶었지만, 이제 둘은 따로 적힌다. 둘이 어긋나는 변이는 기존 시험이 잡는다.
     - `transcripts::`의 줄 수 단언: 대화록마다 줄 수가 다르다. 다만 `fail_current`와 `fail_teardown`은 둘 다 87줄이다.
     - `records::`의 시험: 같은 이름의 기준 기록과 견준다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n3 scope=D:\hbstudio-wt\coord\packages\S1-F2\scope.txt base=92bb6c4ec9019d2bc099529540625c085152e9cf; 2 changed path(s)
[gate] policy from D:\hbstudio-wt\n3\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 2 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 195 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 147 include_str!/include_bytes! call(s) in 9 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 690 files outside legacy/ (690 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_wire]; crate entries []; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 326 file(s) from 20 dep-info file(s); none under legacy/, every .rs file scanned; 96 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

1. **문제 1의 전제가 이 시나리오에는 맞지 않는다.**
   - 지시는 `sim_lost`에서 상대가 끝나는 바로 그때 호스트가 쓰면 첫 끝 이유가 `pipe_write_failed`일 수 있다고 적었다(S1-15 보고 "남은 것" 5).
   - 위 근거 1~3에 따르면 이 시나리오에서는 그런 쓰기가 생기지 않는다. 상대는 호스트의 마지막 쓰기를 읽은 뒤에 끝나고, 호스트는 끝을 보기 전까지 더 쓰지 않는다.
   - S1-15 보고가 말한 경합은 다른 시험에 실제로 있다: `a_peer_that_ends_after_the_greeting_is_open_failed_and_ending_says_the_connection_is_lost`. 거기서는 상대가 인사에 답한 뒤 끝나므로, 호스트의 다음 쓰기(`device.open`)와 상대의 끝이 경합한다. 그 시험은 계약이 허용하는 두 낱말을 이미 다 받는다.
   - 이번 꾸러미는 `sim_lost`의 차례를 주석과 단언으로 드러냈다. 제품이나 `hbs_testkit`을 바꿀 일은 없었다.
2. **쓰기가 아닌 쪽은 다루지 않았다.**
   - 위 근거는 쓰기만 다룬다. 상대가 끝날 때 호스트는 stderr 파이프의 끝을 읽기 오류가 아니라 EOF로 받는다. 이것은 표준 라이브러리의 몫이다(Windows의 `ERROR_BROKEN_PIPE`를 끝으로 읽는다).
   - 그 끝이 읽기 오류로 보고되면 첫 끝 이유는 `pipe_read_failed`가 될 수 있다. 이번 반복에서도, 그 전에도 관찰된 적이 없다. 이 꾸러미의 범위(쓰기와의 경합) 밖이다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. S1-15 보고의 "남은 것" 5와 결정 19절의 후속을 위 "계약과 다른 점" 1로 닫아도 되는지 정해 주기 바란다. `sim_lost`에는 쓰기 경합이 없다. 경합은 인사 뒤 끝나는 상대의 시험에 있고, 그 시험은 두 낱말을 받는다.
2. S1-D3에서 `hbs_cli.md` 17절의 시험 목록을 고칠 때, `sim_lost`의 차례 근거(사건 셋)를 한 줄 적을지 정해 주기 바란다.
3. 이 보고를 `D:\hbstudio-wt\coord\packages\S1-F2\report.md`로 옮겨 주기 바란다. 이 에이전트의 보고 파일 쓰기가 도구에 막혔다.

Changed files (worktree D:\hbstudio-wt\n3, committed, tree clean):
- D:\hbstudio-wt\n3\crates\hbs_wire\tests\support\mod.rs
- D:\hbstudio-wt\n3\crates\hbs_cli\tests\scenarios\peer.rs
