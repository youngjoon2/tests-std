# S2-N13 보고
- rev: 14 | package: S2-N13 | status: done
- branch: pkg/S2-N13 | commit: 84839ae042095541e4e020e089b96d34ad55f61e | gate: PASS

(`D:\hbstudio-wt\coord\packages\S2-N13\report.md` 쓰기가 도구에서 막혔다. 같은 내용을 여기에 넣는다.)

## 변경 요약

### 본문

- 커밋: `84839ae042095541e4e020e089b96d34ad55f61e`. 메시지는 `S2-N13: 물결 4, hbs_run_store (기록 부분 B의 저장: 단위 표, 첨부 파일, 골격 없앰)`이고, 부모는 base `5fb4090`이다. 바뀐 경로는 10개이고 모두 `scope.txt`의 `path` 안이다(수정 9, 새 파일 1). 작업 트리는 깨끗하다.
- 한 일
  1. **`RunStore::append_attachment` 본문**(`src/store.rs`). 처리 차례는 이렇다.
     - 잡기 이름이 Windows 장치 이름이면 `InvalidName`이다.
     - 그 파일의 앞 줄이 실패했으면 다시 `Write`다.
     - 다른 원천의 머리는 `SourceMismatch`다.
     - 코덱이 거절한 줄은 그 파일 안의 번호로 `Line { number: n + 1 }`이다.
     - 이 넷은 아무것도 만들거나 쓰지 않는다.
     - 그 이름의 첫 줄이면 `attachments\`(없을 때)와 `<handle>.jsonl`을 배타적으로 만든다(`Create`, `Exists`).
     - 줄과 LF를 한 번에 쓰고 `sync_data`로 디스크에 내린 뒤 그 파일 안의 `n`(0부터)을 돌려준다.
     - 기록과 첨부는 한 내부 타입 `LineFile`(경로, 파일, 센 줄 수, 실패 상태)을 함께 쓴다. 그래서 `append`는 동작을 바꾸지 않고 이 타입을 쓰도록 다시 짰다.
     - 첨부 줄은 기록의 `n`과 단위 표(`LineUnits`)를 움직이지 않는다.
  2. **`read_attachment` 본문**(`src/read.rs`). 처리 차례는 이렇다.
     - 잡기 이름을 먼저 본다.
     - 단위 표를 짓는다. `run.jsonl`을 `read_run`과 같은 줄 함수로 첫 머리까지(그 머리 포함) 한 줄씩 읽는다. 머리가 없으면 제품 표다.
     - 첨부 파일의 온전한 줄마다 본문 하나를 파일 차례로 돌려준다.
     - 줄 오류는 `read_run`과 같은 갈래이고, 번호는 그 파일의 것이다.
     - 찢긴 마지막 줄은 `Line { NotObject }`다.
  3. **골격 없앰.** `StoreError::NotInThisStage`를 없앴다.
     - 이 크레이트에 그 낱말이 없다(grep).
     - `crates/hbs_cli/src/text.rs`에서 그 갈래 줄을 지웠다.
     - 그 글만 고정하던 단위 시험 `the_stage_stubs_of_contract_29_say_not_in_this_stage`는 단언이 그것 하나뿐이어서 함수째 지웠다.
     - `docs/interfaces/hbs_cli.md` 8.3절의 `Store(NotInThisStage)` 행을 지웠다.
     - `EngineError`의 줄과 행은 건드리지 않았다.
  4. **S2-N12에서 넘어온 것.** `src/units.rs`의 거짓 주석 둘을 사실로 고쳤다.
     - `passed`의 주석: 읽으면 표에 없는 기호의 값은 쓴 그대로 지닌다. 쓰면 알려진 값은 `Unencodable`이다.
     - 단위 시험의 주석: 공개 표면에서 안 보이는 것은 머리 줄 자신의 표뿐이다. 나머지는 `tests/append`의 그 시험이 본다.
  5. **`docs/interfaces/hbs_run_store.md`**(결정 17절).
     - 골격과 단계 상태를 말하던 글을 고쳤다: 머리의 상태와 하는 일, 2절의 표면(`NotInThisStage`와 `S` 표시), 3절의 `attachments\`, 7절의 오류 표, 8절의 8과 새 9, 9절, 11절의 첨부 행 없앰.
     - 13절 14행을 `hbs_record.md` 4.5절에 맞췄다(결정 31절의 12). 문제가 보이는 두 자리는 머리와, 그 선언을 쓰는 값이다.
     - 13절 16행을 고쳤다.
     - 이 꾸러미가 고른 읽기를 13절 17~24행에 적었다.
     - 14.2절의 골격 글머리를 본문 글로 바꿨다. 14.3절은 닫혔다고 적었다. 새 14.4절에 이 꾸러미가 닫은 것과 시험을 적었다.
  6. **시험**
     - `tests/attachments/`의 골격 시험을 본문 시험 11개로 바꿨다. 시그니처 시험은 그대로 두어 모두 12개다.
     - 새 `tests/stage_two/`에 2단계 기준 기록 8개를 저장소로 쓰고 읽는 시험 하나를 두었다.
     - `src/lib.rs`에 장치 이름 표의 단위 시험 하나를 두었다.
     - 1단계 저장 시험(`append`, `folder`, `inputs`, `read`, `references`, `surface`, `support`)은 한 글자도 고치지 않았다.
- 변이 시험(`D:\hbstudio-wt\n1\target\mut\`의 도구로 넣고 되돌림. 되돌린 뒤 세 파일을 백업과 `cmp`로 같음을 보았다). 모두 잡혔다.

  | 변이 | 잡은 시험 |
  |---|---|
  | 첨부 줄이 기록의 단위 표를 움직임(`units.passed`) | 단위 표 시험 |
  | `read_attachment`가 제품 표로 읽음 | 단위 표 시험 |
  | 기록의 마지막 머리 표로 읽음(기록 끝까지 읽음) | 단위 표 시험, 첫 머리까지만 읽는 시험 |
  | 찢긴 마지막 줄을 버림 | 줄 읽기 시험 |
  | 저장소가 만들지 않은 파일을 엶(`create_new` → `create`) | `Exists` 시험 |
  | 첨부에 기록의 `n`을 씀 | 6개 시험 |
  | 실패를 기억하지 않음 | 첨부와 기록의 쓰기 실패 시험 |
  | `attachments` 자리의 파일을 폴더로 받음 | `Create` 시험 |
  | 장치 검사를 끔 | 장치 시험(`nul`로만 하므로 해가 없다) |
  | 읽는 쪽에만 장치 검사 없음 | 장치 시험 |
  | 대소문자를 접지 않음 | 단위 시험 |

- 계획과 달라진 곳과 이유
  1. **장치 이름의 잡기**(13절 19, 계약이 말하지 않은 곳)
     - `con`, `prn`, `aux`, `nul`, `com0`~`com9`, `lpt0`~`lpt9`이면 대소문자와 상관없이 두 함수 모두 `InvalidName { name: <잡기 이름> }`이고 아무것도 열지 않는다.
     - 이유: `attachments\<handle>.jsonl`이 Windows에서 장치를 연다. `nul`은 줄을 버리고 `com1`은 직렬 포트를 연다(AGENTS.md 3절).
     - 새 갈래를 짓지 않고, 이름의 꼴을 보는 기존 갈래를 넓혔다(리드에게 요청 2).
  2. **실패는 그 파일에만 선다**(13절 18). 한 첨부의 쓰기 실패는 기록과 다른 첨부를 멈추지 않는다. 기록의 실패도 첨부를 멈추지 않는다.
     - 계약의 "기록의 `append`와 같은 규칙"을 파일마다 적용했다.
     - 실행을 멈추는 것은 호스트다(`hbs_cli.md` 1275행: 쓰기 실패는 실행을 멈춘다).
  3. **찢긴 마지막 줄**(13절 21). 반환 `Vec<EventBody>`에 `trailing` 자리가 없어서, 버리지 않고 그 줄 번호의 `Line { NotObject }`로 알린다.
  4. **표**(13절 22).
     - 쓰기는 기록이 그때까지 다다른 표를 쓴다. 읽기는 기록의 첫 머리 표를 쓴다.
     - 두 쪽은 첫 머리 뒤에 덧붙인 줄에서 같다. 머리 앞에 덧붙인 줄은 다를 수 있다. 막을 갈래가 없어 막지 않았다(요청 4).
  5. **계약이 요구하지 않은 시험 하나를 더했다.** `tests/stage_two/`: 2단계 기준 기록 8개를 저장소로 쓰면 바이트가 같고, `read_run`과 fold와 종료 코드가 fixture와 같다.
     - 비용이 작고, 머리가 선언한 단위(`demo_fan`의 `rpm`)를 저장소의 표로 쓰고 읽는 것을 기준으로 본다.
  6. **장치 이름의 전체 목록은 단위 시험만 본다.** 파일 시스템에서는 `nul`만 해 본다. 검사가 틀려도 `com1`, `aux`, `lpt1` 같은 포트를 시험이 열 수 없게 하려는 것이다.

## 수용 기준별 근거

1. **부록 C 3.3.6의 저장 부분.** 모든 시험은 `crates/hbs_run_store/tests/` 아래에 있다.
   - 덧붙이기와 다시 읽기: `attachments::the_run_folder_of_s3_cycle_with_its_attachment_is_the_reference_after_the_header_mask`와 `attachments::a_name_used_again_goes_on_in_its_file_and_each_file_counts_its_own_lines`가 `read_attachment`가 `trace_s3_cycle()`의 본문인지 본다.
   - 첨부가 있는 실행 폴더를 `mask_header` 뒤에 견줌: 같은 첫 시험이다. 실행의 값을 넣은 머리로 쓰고 다음을 본다.
     - 1줄은 마스크 뒤에, 나머지 줄은 그대로 `s3_cycle.run.jsonl`과 같다.
     - `attachments\trace.jsonl`은 `s3_cycle.trace.jsonl`과 바이트로 같다.
     - 폴더에는 그 둘만 있다.
     - `attach` 줄의 `path`와 fold의 `attachments`가 그 파일을 가리킨다.
   - `stop` 뒤에 같은 이름을 다시 쓰면 같은 파일에 이어 센다: `a_name_used_again_goes_on_in_its_file_and_each_file_counts_its_own_lines`.
   - 1단계 저장소 시험은 고치지 않은 채 통과한다. gate의 `tests` 단계에서 43개가 통과했고 그 가운데 1단계 시험이 들어 있다.
2. **14.3절이 맡긴 것마다 시험**
   - 덧붙이기와 읽기, 마스크 견줌, 1단계 그대로: 위의 1.
   - 머리 단위로 쓴 기록이 레지스트리 없이 읽힘: S2-N12의 몫이다. 이 크레이트 쪽에서도 `stage_two::every_stage_two_reference_record_written_and_read_back_is_its_events_and_its_bytes`(`demo_fan`, `demo_fan_limit`)와 `attachments::an_attachment_is_written_and_read_with_the_unit_table_of_its_record`로 보았다.
   - `NotInThisStage` 없음: 아래 3.
   - 13절 17~24의 읽기마다 시험이 있다(14.4절 목록).
3. **`NotInThisStage`와 gate**
   - `crates/hbs_run_store`에 `NotInThisStage`가 없다.
   - 범위의 하류 `hbs_cli` 시험이 통과한다: 단위 52, 바이너리 2, 통합 96.
   - 핵심 gate PASS(아래).

## 설계 결정과 이유

- **`LineFile` 한 타입.** 기록과 첨부가 "덧붙이기, 한 번 쓰기, `sync_data`, 실패 뒤 거절, 줄 세기"를 같은 코드로 한다. 그래서 두 규칙이 갈라질 수 없다(중복 구현 금지).
- **첨부는 `BTreeMap<Name, LineFile>`에 열어 둔다.**
  - 줄마다 다시 열지 않는다.
  - 열린 파일의 수는 계획이 쓴 서로 다른 잡기 이름의 수를 넘지 않는다.
  - 저장소는 `start`와 `stop`을 모른다. 같은 이름의 다음 호출은 같은 파일에 잇는다(9절에 적었다).
- **인코딩을 파일 만들기보다 먼저 한다.** 거절된 첫 줄은 `attachments\`도 파일도 남기지 않는다.
- **배타적 만들기.**
  - `create_new`라서 저장소가 이 실행에서 만들지 않은 파일은 `Exists`이고 열지 않는다(AR-7).
  - 대소문자를 가리지 않는 NTFS에서는 `bus` 뒤의 `BUS`도 같은 이유로 `Exists`다. 그래서 두 잡기가 한 파일을 나누지 않는다. 대소문자를 접는 따로 된 논리가 없다.
  - `attachments\`는 폴더로 있으면 그대로 쓴다. 파일 같은 다른 것이 있으면 `Create { path: <실행 폴더>\attachments }`다.
- **표를 지으려 기록을 첫 머리까지만 한 줄씩 읽는다**(`BufReader::read_until`). 그 뒤의 기록 줄은 표와 상관이 없다. 그래서 그 줄의 문제가 첨부 읽기를 막지 않고, 긴 기록을 다 디코드하지 않는다.
- **장치 이름 검사는 순수 함수(`is_device_name`) 하나이고 두 쪽이 같은 경로 함수(`attachment_path`)를 쓴다.** `read_attachment`는 기록보다 먼저 이름을 본다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\n1 scope=D:\hbstudio-wt\coord\packages\S2-N13\scope.txt base=5fb409067821cab275b1b2eba690bf5146d7b87d; 10 changed path(s)
[gate] policy from D:\hbstudio-wt\n1\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 10 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 23 workspace crate(s) checked against the policy; API rules applied to 23 crate(s); fixture paths checked in 317 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 599 include_str!/include_bytes! call(s) in 17 crate(s); 0 unresolved (the source does not name the file)
[gate] START scans
[gate] Scans: 1430 files outside legacy/ (1428 text, 2 binary and not read, 0 unreadable); 16 banned terms; 18 wire field names and 127 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 84 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_cli, hbs_run_store]; crate entries [hbs_cli]; readers of changed files []; unresolved readers []
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 554 file(s) from 20 dep-info file(s); none under legacy/, every .rs file scanned; 258 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 첫 실행은 `clippy` 단계에서 FAIL이었다. 시험의 사례 배열 타입이 `type_complexity`에 걸렸다. 타입 별칭 `ReadCase`로 고친 뒤 둘째 실행이 위의 PASS다. 커밋한 트리는 PASS한 트리 그대로다. 로그는 `D:\hbstudio-wt\n1\target\mut\gate2.log`에 있다.
- `tests` 단계의 수: `hbs_run_store`는 단위 2와 통합 43, `hbs_cli`는 단위 52, 바이너리 2, 통합 96이다.

## 계약과 다른 점, 남은 것

- 계약 문서와 기준 파일은 바꾸지 않았다. `hbs_run_store.md`는 결정 17절이 허락한 글(골격과 단계 상태, 정한 읽기)만 고쳤고 계약의 동작은 그대로다.
- `hbs_cli.md` 8.4절 끝의 글머리(456행)가 아직 `8.3절의 Store(NotInThisStage)`와, 지운 시험 `the_stage_stubs_of_contract_29_say_not_in_this_stage`를 이름 짓는다.
  - 지시("그 줄과 행만", "StoreError의 줄과 행 밖을 다시 쓰지 않는다")대로 그 글머리는 두었다.
  - S2-N11도 같은 글머리를 두었다(S2-N11 보고의 요청 5).
- 시험으로 일으키지 않은 것은 둘이다.
  - 기록의 첫 머리 앞에 덧붙인 첨부 줄이 머리의 표로 다르게 읽히는 경우(13절 22). 저장소가 막지 않는 차례라 규칙만 적었다.
  - 대소문자를 가리는 파일 시스템에서 `bus`와 `BUS`가 두 파일이 되는 경우. 이 PC의 NTFS에서는 일으킬 수 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **읽기 확인.** `hbs_run_store.md` 13절의 17~24행(첨부의 번호와 오류, 파일마다의 실패, 장치 이름, 배타적 만들기와 대소문자, 찢긴 줄, 표, `n`과 원천을 보지 않음, 읽기 차례)을 확인해 달라.
2. **장치 이름의 글.** 13절 19행은 장치 이름의 잡기를 `InvalidName`으로 답한다. 그런데 `hbs_cli.md` 8.3절의 그 행은 `hbs: 내부 결함: 실행 폴더 이름을 쓸 수 없다: <name>`이라 실행 폴더만 말한다.
   - 그 글을 넓히는 것은 계약 21의 글이라 이 꾸러미가 하지 않았다.
   - 정할 것: 그 글을 넓힐지, 아니면 계약 25(`hbs_plan`)가 그런 잡기 이름을 정적으로 거절해 실행이 저장소에 닿지 않게 할지.
   - 글을 넓힌다면 첨부를 부르는 S2-N16b가 알맞은 자리로 보인다.
3. **`Line`과 `UnknownFields`에 경로가 없다**(13절 17). `read_attachment`의 그 오류는 첨부 파일의 줄일 수도 있고, 표를 지으려 읽은 기록의 첫 머리까지의 줄일 수도 있다.
   - 호출자는 `read_run`을 먼저 불러 가를 수 있다.
   - 갈래나 멤버를 더하는 것은 표면의 모양 바뀜이라 하지 않았다.
4. **머리 앞의 첨부 줄**(13절 22). 막으려면 새 오류 갈래가 든다. 필요한지 정해 달라. 엔진은 머리 뒤에만 잡는다.
5. **`read_attachment`는 줄의 `n`과 원천을 보지 않는다**(13절 23). 반환에 그 자리가 없고 fold도 첨부를 접지 않으므로, 순서가 어긋나거나 원천이 다른 첨부 줄은 이 판에서 아무도 보지 않는다.
   - 기록의 `attach` 줄 `items`와 줄 수를 견주는 것까지 포함해, 볼 주인(저장소, fold, 보여 주는 쪽)을 정해 달라.
6. **`hbs_cli.md` 456행의 글머리**(위 "남은 것"). 마지막으로 그 골격을 없애는 S2-N14나 단계 끝 손질에 넘겨 달라.
7. **`report.md`.** 이 행의 도구가 `D:\hbstudio-wt\coord\packages\S2-N13\report.md` 쓰기를 막았다. 이 글을 그 파일에 옮겨 달라.
