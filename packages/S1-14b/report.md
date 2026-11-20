# S1-14b 보고
- rev: 14 | package: S1-14b | status: done
- branch: pkg/S1-14b | commit: 8bfda22741beb227c71ccd83e07570444fb9ec44 | gate: PASS

D:\hbstudio-wt\coord\packages\S1-14b\report.md에 쓰는 것이 막혔다(도구가 하위 에이전트의 보고 파일 쓰기를 거절했다). 그래서 brief.md의 "보고"절대로 같은 내용을 여기에 싣는다. 주도 세션이 이 글을 report.md에 옮겨야 한다.

## 변경 요약

- F1(stderr 두 줄): stderr에 쓰는 곳은 `serve::note` 하나뿐이다. 거기서 글을 `text::one_line`에 통과시킨다. LF는 U+240A(␊)로, CR은 U+240D(␍)로 쓰고, 다른 글자는 그대로 둔다. 그래서 끝날 때의 한 줄(코드 1, 2)과 20절의 줄(알림, `Fault`, `Dropped`)이 어떤 입력에서도 한 줄이다. 원래 글은 하나도 빠지지 않는다.
- F2(긴 거부): 거부의 `detail`은 `error_reply`에서 `text::bounded_detail`을 지난다. 1024바이트 이하이면 그대로 둔다. 넘으면 앞 480바이트와 뒤 480바이트를 남긴다(글자 경계에서 자른다). 그 사이에는 `[... <N> bytes left out ...]`을 넣는다. N은 뺀 바이트 수다. 줄인 `detail`도 1024바이트를 넘지 않는다. 이것은 컴파일 때 `const` 단언이 확인한다. 그래서 거부의 답 줄은 id를 빼고 6.2 KiB를 넘지 않는다.
- 시험 셋을 더했다. 기존 시험의 본문은 바꾸지 않았고, 바꾼 것은 `use` 줄뿐이다.
  - `start::a_start_failure_whose_text_holds_line_breaks_ends_with_one_stderr_line`
  - `session::a_refusal_that_repeats_a_request_text_as_long_as_a_line_is_one_answer_inside_the_limit`
  - `ends::a_received_text_with_line_breaks_stays_on_the_one_stderr_line_of_its_event`
- 바꾼 파일: `crates/hbs_simhost/src/{text,serve,session}.rs`, `crates/hbs_simhost/tests/{start,session,ends}/mod.rs`. 모두 `scope.txt`의 `path` 안이다.

## 수용 기준별 근거

1. 시험은 `start::a_start_failure_whose_text_holds_line_breaks_ends_with_one_stderr_line`이다. 검토 F1의 예인 타입 파일 `[a]␊x = [1, 2␊`로 시작한다.
   - 전제를 먼저 본다: `hbs_files::parse_toml`의 `TomlError::Syntax`의 `detail`에 LF가 들어 있다.
   - 그다음을 단언한다: 코드 2, stdout은 비어 있음, stderr는 정확히 한 줄(끝의 LF 하나, CR 없음). 그 줄에는 해석기 글 전체가 들어 있고, 그 글의 LF는 ␊로 적혀 있다.
   - 같은 시험의 두 번째 사례는 argv의 경로에 CR LF가 든 경우다(`InputError::Read`의 경로 글). 결과는 같다: 한 줄이고 경로 전체가 있다.
   - 고침을 되돌려 돌리면 실패한다. 관찰된 stderr: `...: not TOML at bytes 14..14: invalid array\nexpected `]`\n`.
2. 시험은 `session::a_refusal_that_repeats_a_request_text_as_long_as_a_line_is_one_answer_inside_the_limit`이다.
   - 요청 줄 넷을 만든다. `pass` 대화록의 원문 요청 줄에서 JSON 글 하나를 `Z`의 줄로 바꾼다. 처음 셋은 줄이 정확히 `MAX_LINE_BYTES`(262144바이트)가 되게 한다.
     - `initialize`의 `manifest_sha256`
     - `device.open`의 `instance`
     - `device.open`의 `address`
     - 넷째는 `instance`를 `Z` 8개로 바꾼 짧은 줄이다.
   - 그 뒤에 세션의 `initialize`와 `device.open`을 보낸다. 모두 `run_bounded`로 stdin에 쓰고, `supervised` 아래에서 stdin의 끝을 사건으로 삼는다.
   - 단언하는 것:
     - 코드 0이고, 요청마다 답이 하나다.
     - 처음 넷의 답 줄은 한도 안이고, 종류는 `rejected`이며 `detail`이 있다.
     - 긴 셋은 `detail`에 줄였다는 표기가 있다. 남은 `Z`의 수와 표기의 N을 더하면 되풀이한 글의 길이와 같다. 그래서 자른 곳이 되풀이한 글 안에 있고, 호스트의 앞뒤 말은 남는다.
     - 짧은 것은 표기가 없고 `Z` 8개가 그대로다.
     - 마지막 두 답은 대화록의 답과 바이트로 같다. 거부가 장치 번호를 쓰지 않았으므로 `d1`이다.
   - 고침을 되돌려 돌리면 실패한다: 코드 1, stderr는 `the answer cannot be queued: encode: LineLimit: outbound fields exceed frame limit`.
3. 핵심 gate PASS. `hbs_simhost`는 27개 통과, `hbs_cli`는 21개 통과(아래 출력).

더한 것: `ends::a_received_text_with_line_breaks_stays_on_the_one_stderr_line_of_its_event`. 20절의 줄도 한 줄인지 본다.
- 첫 사례는 CR이 든 형식 위반 줄 `not a␍message`이다(`run_bounded`로 바이트를 쓴다). stderr는 정확히 한 줄이고 `not a␍message`가 들어 있다.
- 둘째 사례는 메서드가 `a␍␊b`인 알림이다(`hbs_rpc`로 보낸다). stderr는 한 줄이고 `a␍␊b`가 들어 있다.
- 고침을 되돌리면 실패한다. stderr에 `[excerpt: not a\rmessage]`가 원문 그대로 나온다.

세 시험 모두 두 고침을 잠시 되돌린 트리에서 실패하는 것을 확인했다. 그 뒤 원래대로 되돌렸고, 그 중간 상태는 커밋하지 않았다.

## 설계 결정과 이유

- **고치는 자리는 한 곳씩이다.**
  - 줄바꿈은 `note`에서 고친다. stderr에 쓰는 유일한 함수이고 거기에 오는 글은 모두 바깥에서 온다(해석기 글, 경로, OS 오류 글, 받은 메서드와 줄의 발췌). 그래서 F1의 TOML 글만이 아니라 같은 꼴의 모든 길이 함께 닫힌다.
  - `detail`의 상한은 `error_reply`에서 건다. 모든 `rejected`가 여기를 지난다. 그래서 요청의 글을 되풀이하는 곳(디지스트, instance, address, driver, 모르는 철자, 모르는 멤버 목록, 겹친 키, 받은 값, 쌍둥이와 세계의 글)마다 따로 자르지 않아도 된다.
- **줄바꿈의 표기**(`LINE_FEED_SHOWN`, `CARRIAGE_RETURN_SHOWN`)는 그 글자의 유니코드 제어 문자 그림 U+240A, U+240D이다.
  - 줄 안에서 보이는 글자 하나가 줄바꿈 하나를 대신한다. 그래서 빠지는 글이 없다.
  - `\n` 같은 백슬래시 표기는 쓰지 않았다. Windows 경로(`C:\new`)와 구별되지 않기 때문이다.
  - 이 저장소의 `hbs_files` 시험 주석도 LF를 ␊로 쓴다.
  - 줄바꿈은 CR과 LF다. 셸의 한 줄 글 규칙(계약 46, 주도 세션의 답)과 같다.
- **`detail`의 상한**(`DETAIL_MAX_BYTES` = 1024, `DETAIL_KEPT_BYTES` = 480, `LEFT_OUT_OPEN` = `[... `, `LEFT_OUT_CLOSE` = ` bytes left out ...]`). 이유는 소스 주석에 있고 요약하면 이렇다.
  - 1단계 세션 모양의 요청에서 가장 긴 `detail`은 약 200바이트다. `initialize`의 64자 디지스트 둘이 든다. 그래서 `hbs.exe`가 보내는 요청의 `detail`은 줄지 않는다.
  - JSON 문자열로 쓸 때 `detail`의 한 바이트는 많아야 6바이트다(`\u00xx`, `hbs_wire::json::escape_into`). 그래서 오류 객체는 6.2 KiB를 넘지 않는다.
  - 앞과 뒤를 남기는 까닭: 앞에는 무엇을 받지 않았는지가, 뒤에는 무엇을 기대했는지(세션의 디지스트, `sim:<역할>`)가 있다. 되풀이한 글은 그 사이에 있으므로 자르는 곳이 그 글 안에 떨어진다.
  - 표기는 뺀 바이트 수를 그 자리에 적는다. 그래서 줄인 글이 전체 글로 보이지 않는다(정직성 2, 6).
- `str::floor_char_boundary`와 `ceil_char_boundary`를 쓴다. 표준 라이브러리이고 1.98.1에서 안정이다. 의존성은 없다.
- 시험은 호스트의 표기(␊ ␍, `[... N bytes left out ...]`)를 글자로 적는다. 이 크레이트는 라이브러리가 없어 상수를 가져올 수 없다. 시험 주석에 어느 상수의 사본인지 적었다.
- 시험의 긴 요청은 대화록 원문 줄에서 값 하나만 바꿔 만든다. 그래서 줄 길이를 바이트까지 정할 수 있다. 봉투나 묶음 A의 키를 글자로 쓰지 않는다. 바꾸는 글은 `"main"`, `"sim:main"`, 그리고 `manifest()`가 준 디지스트다.

## gate 출력

```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 293 file(s) from 22 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

그 앞의 줄(요약):
```
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S1-14b\scope.txt base=aa0f33fa620566da8bede0385d0d686872d60121; 6 changed path(s)
[gate] Paths: 6 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Selection: owners of changed files [hbs_simhost]; crate entries [hbs_cli]
```
시험: `hbs_cli` 21 passed, `hbs_simhost` 27 passed. gate는 커밋 바로 앞의 같은 트리에서 돌렸고, 커밋 뒤 작업 트리는 깨끗하다. 전체 로그는 D:\hbstudio-wt\n2\target\s1-14b-gate.txt에 있다.

## 계약과 다른 점, 남은 것

1. **id가 줄의 거의 전부인 요청은 여전히 답을 쓸 수 없다.**
   - 답은 요청의 `id`를 그대로 되돌려야 한다(`hbs_rpc`의 봉투).
   - 오류 답은 `detail` 없이 약 102바이트에 id를 더한 길이이고, 상한이 있는 `detail`은 많아야 6144바이트다. 그래서 거부의 답이 한도 안에 드는 것은 id의 JSON 글이 약 255,898바이트(= 262144 - 6246) 이하일 때다.
   - 그보다 긴 id면 `Server::respond`가 `LineLimit`으로 거절한다. 그때는 23절 "답을 쓰지 못함"대로 stderr 한 줄을 쓰고 코드 1로 끝난다. 정상 답도 마찬가지다.
   - `hbs.exe`의 id는 `rpc:<n>`이므로 손으로 짓거나 깨진 상대에서만 일어난다. 이 크레이트가 id를 줄일 수는 없다.
2. **검토 F2의 `device.open` 예는 고치기 전에도 한도를 넘지 않았다.**
   - 세션 모양의 `device.open` 요청은 오류 답에 없는 멤버(driver, settings, mode, deadline_ms 들)를 약 130바이트 더 가진다. 그래서 `instance`나 `address`를 줄 한도까지 늘려도 옛 답은 한도보다 12~26바이트 짧았다(계산으로 확인).
   - 실제로 넘던 것은 `initialize`다. 옛 답은 요청 줄보다 109바이트 길었다.
   - 시험은 셋 모두에서 상한과 표기를 본다.
3. 줄바꿈으로 다루는 것은 CR과 LF뿐이다. VT, FF, U+0085, U+2028, U+2029는 그대로 쓴다.
4. 원래 글에 ␊나 ␍가 들어 있으면 줄바꿈을 쓴 자리와 구별되지 않는다. `[... N bytes left out ...]`를 글자 그대로 가진 요청 글도 같다. 그런 글은 사람이 읽을 때만 헷갈리고, `detail`과 stderr는 계약이 아니다.
5. stderr 줄의 길이에는 상한을 두지 않았다. 지시의 목표 밖이고, `hbs_rpc`의 받는 쪽은 stderr를 4096바이트 조각으로 받는다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

- report.md 쓰기가 막혔다. 이 글을 D:\hbstudio-wt\coord\packages\S1-14b\report.md에 옮겨 주기 바란다.
- 문서 정리 때 넣을 문장의 제안이다. `docs\interfaces\`는 범위 밖이라 고치지 않았다.
  - `hbs_sim.md` 22절, `rejected`의 `detail` 칸에 덧붙일 것: "길이에 상한이 있다(크레이트 상수, 1024바이트). 요청의 글을 되풀이해 그보다 길어지면 앞과 뒤를 남기고 가운데를 뺀 바이트 수의 표기로 바꾼다. 줄였다는 것이 글에 보인다."
  - `hbs_sim.md` 24절, "stderr에는 20절의 줄과 끝날 때의 한 줄만 쓴다" 뒤에 덧붙일 것: "줄마다 한 줄이다. 글 안의 CR과 LF는 그 글자의 제어 문자 그림(U+240D, U+240A)으로 쓴다."
  - `hbs_sim.md` 25절 보장 2 또는 "가정하면 안 되는 것"에 덧붙일 것: "요청의 `id`가 한 줄의 거의 전부라(약 6 KiB의 자리도 남기지 않아) 어떤 답도 줄 한도에 들지 않으면, 그 요청은 답을 받지 못하고 23절의 전송 실패(코드 1)로 끝난다."
