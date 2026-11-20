# S1-13 보고
- rev: 14 | package: S1-13 | status: done
- branch: pkg/S1-13 | commit: 516aa01f04fe3215b8dc8523009cdb2c1663fac6 | gate: PASS

(보고서 파일 `D:\hbstudio-wt\coord\packages\S1-13\report.md`에 쓰려 했으나 이 실행 환경이 파일 쓰기를 막았다. brief의 "보고" 절에 따라 같은 내용을 여기에 싣는다.)

## 변경 요약

- `crates/hbs_run_store/src/lib.rs`: `StoreError`에서 `NotInThisStage`를 뺐다. 크레이트 설명을 골격의 글에서 본문의 글로 바꿨다. `RunRecord`와 파일·폴더 이름 상수(`run.jsonl`, `inputs`)가 여기 있다.
- `crates/hbs_run_store/src/store.rs`(새 파일): `create_run`, `RunStore`, `store_input`, `append`, 폴더 이름 꼴 검사. `RunStore`의 비공개 필드는 실행 폴더, 실행 id, 기록 경로, 입력 폴더, 덧붙이기로 연 기록 파일, 원천, 쓴 줄 수, 실패한 쓰기의 글이다.
- `crates/hbs_run_store/src/read.rs`(새 파일): `read_run`.
- `crates/hbs_run_store/tests/`: `skeleton/`을 지우고 동작 시험으로 바꿨다. 통합 시험 대상은 여전히 하나다(`hbs_run_store.rs`). 모듈은 `surface`(골격에서 옮긴 시그니처 고정), `folder`, `inputs`, `append`, `read`, `references`, `support`이고 시험은 29개다.

## 수용 기준별 근거

1. 10절("구현 꾸러미가 닫는 것")의 항목마다 시험이 하나 이상 있다.
   - **사건 왕복.** 모든 시나리오에서 `events_<id>()`를 `append`하고 `read_run`하면 같은 사건이 나온다. 시험은 `references::every_reference_record_written_and_read_back_is_its_events_and_its_bytes`이고 아홉 시나리오를 모두 돈다. 파일 바이트가 기준 기록과 같고, `fold`가 `result_<id>()`, `exit_code`가 `exit_<id>()`를 준다(8.5절, EXE-3).
   - **줄마다 견줌.** 1줄은 `mask_header` 뒤에, 나머지 줄은 그대로 기준과 같고 줄 수도 같다. 시험은 `references::a_record_with_the_values_of_a_run_is_the_reference_after_the_header_mask`다.
     - 머리의 가릴 네 자리에 실제 실행의 값을 넣었다. `inputs[].path`에는 한글과 공백이 있다.
     - 가리기 전에는 기준과 다르고 가린 뒤에는 같다는 것을 둘 다 본다.
   - **찢긴 줄.** 줄 중간에서 끊긴 파일을 읽으면 그 바이트가 `trailing`에 그대로 있다.
     - `read::a_torn_last_line_is_kept_byte_for_byte`: 저장소가 `events_truncated()`를 쓰고, 그 뒤에 찢긴 조각 여섯을 붙인다. 조각은 꼬리 줄의 앞, 반, LF 없는 꼬리 줄 전체, 잘린 한글 바이트, UTF-8이 아닌 바이트와 NUL, CR 하나다. 어느 조각이든 fold가 `result_truncated()`와 종료 4를 준다.
     - `references::a_reference_record_cut_anywhere_reads_its_whole_lines_and_keeps_the_rest`: 기준 기록 아홉의 192줄을 줄마다 시작, 1바이트, 가운데, LF 앞에서 자른다. 모두 768개다.
   - **한글과 공백이 든 `--out`.** 모든 시험의 `out`이 `<scratch>\기록 폴더\실행 결과 out`이고, 처음에는 부모 폴더 둘이 없다. `folder::a_new_run_is_an_empty_record_in_its_folder_beside_the_shared_inputs`가 부모까지 만든 것을 본다.
   - **있는 실행 폴더.** `Exists`이고 손대지 않는다. 시험은 `folder::an_existing_run_folder_is_exists_and_stays_as_it_was`이고, 남이 둔 폴더와 이 저장소가 쓴 폴더를 둘 다 본다.
   - **같은 입력 두 번.** 두 번째는 쓰지 않는다. 시험은 `inputs::the_same_input_again_writes_nothing`다.
     - 첫 저장 뒤 시험이 파일을 읽기 전용으로 만든다. 쓰려고 열면 실패하는 상태다.
     - 그래도 같은 실행과 다음 실행의 두 번째 저장이 성공한다. 그것이 "쓰지 않음"의 근거다.
   - **나머지 셋.**
     - 다른 내용이면 `Exists`: `inputs::other_bytes_under_the_name_are_exists_and_stay`.
     - 틀린 다이제스트면 `DigestMismatch`: `inputs::bytes_without_the_given_digest_are_digest_mismatch_and_nothing_is_written`.
     - 머리의 원천이 다르면 `SourceMismatch`: `append::a_header_of_another_source_is_source_mismatch_and_writes_nothing`.
   - **7절의 오류마다 사례.** 아래 표에 있다.
   - **TS-12.** 모든 시험이 `hbs_testkit::scratch_dir`의 폴더 안에만 쓰고 마지막 단계에서 그 폴더를 지운다. 실패한 시험의 폴더는 남는다. gate 뒤에 `target\testkit\`에 이 크레이트의 폴더가 남지 않은 것을 보았다.
   - **`tests/skeleton/`.** 지웠다. 시그니처 고정 시험은 `surface`로 옮겼다.

   | 7절의 오류 | 시험 |
   |---|---|
   | `Create` | `folder::a_folder_that_cannot_be_created_is_create_with_its_path`: `out`이 파일인 경우와 `out\inputs`가 파일인 경우 |
   | `Exists` | 위의 실행 폴더 시험과 입력 시험 |
   | `Write` | `append::after_a_failed_write_the_record_takes_no_more_lines`: 둘째 핸들이 기록을 잠가 쓰기가 실패한다. 그리고 `inputs::an_input_that_cannot_be_written_is_write_with_its_path` |
   | `Read` | `read::a_record_that_is_not_there_is_read_with_its_path`, 그리고 `inputs::a_stored_input_that_cannot_be_read_is_read_with_its_path`(잠근 입력 파일) |
   | `Line` | 읽기: `read::a_line_that_is_not_utf8_is_line_not_object`, `read::a_line_the_codec_refuses_is_line_with_the_codec_error`. 쓰기: `append::an_event_the_codec_refuses_is_line_n_plus_1_and_writes_nothing` |
   | `UnknownFields` | `read::a_line_with_members_this_version_does_not_know_is_unknown_fields` |
   | `SourceMismatch` | `append::a_header_of_another_source_is_source_mismatch_and_writes_nothing` |
   | `InvalidName` | `folder::a_run_folder_name_of_another_form_is_invalid_name_and_creates_nothing`: 꼴이 다른 18쌍을 두 원천으로 부른다. `out`이 생기지 않는다. 달력은 보지 않으므로 `20269999T999999Z`는 된다 |
   | `DigestMismatch` | `inputs::bytes_without_the_given_digest_are_digest_mismatch_and_nothing_is_written` |

   - **속성 시험.** 이 크레이트에는 `proptest` dev 의존이 없다. `Cargo.toml`은 범위 밖이고 의존성 변경도 없다. 그래서 proptest 시험이 없고, `failure_persistence: None`에 해당하는 시험도 없다.
     - 무손실 왕복은 기준 기록 아홉 모두로 본다.
     - 찢긴 줄의 성질은 모든 줄을 네 자리에서 자른 768개로 빠짐없이 본다.

2. `crates/hbs_run_store`에 `NotInThisStage`가 없다(grep 결과 없음). 골격의 두 시험(`create_run`과 `read_run`이 이 단계의 오류로 답한다)은 동작 시험으로 바뀌었다.
3. 핵심 gate가 통과했다.
   - 범위 파일의 `crate hbs_cli` 항목이 선택에 들어가 `hbs_cli`의 시험도 돌았다(gate의 `Selection` 줄).
   - `hbs_cli`는 `StoreError`의 갈래를 이름으로만 쓰고 `NotInThisStage`는 쓰지 않는다. 그래서 고칠 것이 없었다.
4. 기준 기록 아홉을 저장하고 다시 읽으면 같은 사건과 같은 바이트다. 찢긴 마지막 줄의 바이트는 그대로 남는다. 시험이 쓰는 폴더는 `scratch_dir` 안뿐이다.
5. `hbs_run_store.md` 13절의 읽기(결정 9절 65로 확인됨)를 지킨다.
   - **1 `UnknownFields`.** `unknown_fields`가 빈 줄만 받는다. 시험: `read::a_line_with_members_this_version_does_not_know_is_unknown_fields`.
   - **2 `InvalidName`.** 꼴을 먼저 보고, 틀리면 아무것도 만들지 않는다. 시험: `folder::a_run_folder_name_of_another_form_is_invalid_name_and_creates_nothing`.
   - **3 `DigestMismatch`.** `hbs_files::digest`로 다시 계산해 견준 뒤에만 파일 시스템에 닿는다. 시험: `inputs::bytes_without_the_given_digest_are_digest_mismatch_and_nothing_is_written`.
   - **4 같은 이름, 다른 바이트.** 배타적 만들기가 `AlreadyExists`면 있는 파일을 읽어 견준다. 시험: `inputs::other_bytes_under_the_name_are_exists_and_stay`.
   - **5 `out`이 없으면 만든다.** `create_dir_all(out)`로 만든다. 시험: `folder::a_new_run_is_an_empty_record_in_its_folder_beside_the_shared_inputs`.
   - **6 `sync_data`.** 입력과 줄 모두 `write_all` 뒤에 `sync_data`를 부른다.
     - 디스크 내림 자체는 시험으로 볼 수 없다.
     - 돌아온 줄이 다른 핸들에서 온전한 것은 본다: `append::a_line_is_whole_in_the_file_when_append_returns`.
   - **7 `Write` 뒤에는 쓰지 않는다.** 실패한 쓰기의 글을 지니고, 그 뒤의 모든 `append`가 `Write`다. 코덱 거절과 `SourceMismatch`는 저장소를 그대로 두어 다음 줄이 같은 `n`을 받는다. 시험:
     - `append::after_a_failed_write_the_record_takes_no_more_lines`
     - `append::an_event_the_codec_refuses_is_line_n_plus_1_and_writes_nothing`
     - `append::a_header_of_another_source_is_source_mismatch_and_writes_nothing`
   - **8 쓰기의 `Line`은 `n + 1`.** 줄 둘을 쓴 뒤 거절되면 `number`가 3이다. 시험: `append::an_event_the_codec_refuses_is_line_n_plus_1_and_writes_nothing`.
   - **9 순서와 `n`을 보지 않는다.** fold가 `OutOfOrder`, `MixedSource`, `NoHeader`를 준다. 시험:
     - `append::the_store_writes_lines_in_any_order_and_the_fold_judges_them`
     - `read::lines_out_of_order_or_of_another_source_come_back_as_they_are`

## 설계 결정과 이유

1. **`create_run`의 차례.** 이름의 꼴 → `create_dir_all(out)` → `create_dir_all(out\inputs)` → 실행 폴더 `create_dir`(배타적, `AlreadyExists`면 `Exists`) → `run.jsonl`을 `create_new`로 만든다.
   - 꼴이 틀리면 아무것도 만들지 않는다.
   - `inputs\`를 만들지 못하면 실행 폴더가 생기지 않는다.
   - `Exists`일 때 새로 생길 수 있는 것은 없던 `inputs\`뿐이다. 같이 쓰는 폴더이고, 계약은 "있으면 그대로 쓴다"고 한다.
2. **기록 파일.** `create_run`에서 `append(true).create_new(true)`로 한 번 열고 `RunStore`가 쥔다.
   - 덧붙이기 전용 핸들이므로 쓰기는 언제나 파일 끝으로 간다.
   - 줄과 LF를 한 버퍼로 `write_all` 하고 `sync_data` 한다. 버퍼 쓰기는 없다.
3. **`store_input`의 차례.** 먼저 배타적으로 만들고, 이미 있으면(`AlreadyExists`) 읽어 견준다. 있는지 본 뒤에 만드는 차례와 달리 그 사이에 끼어드는 경합이 없다.
4. **입력 파일 실패의 갈래.** 입력 파일을 만들거나 쓰거나 내리지 못하면 모두 `Write { path, detail }`이다.
   - 4절 4번의 "배타적으로 만들어 바이트를 다 쓰고 디스크에 내린 뒤 ... 실패하면 `Write`"를 따랐다.
   - 7절 표의 `Create` 행("폴더나 파일을 만들지 못했다")은 3절, 곧 `create_run`의 폴더와 `run.jsonl`의 것으로 읽었다.
   - 확인을 요청한다(리드에게 요청 1).
5. **실패한 뒤의 `append`.** `Write`로 실패한 뒤의 `append`는 같은 경로와 첫 실패의 `detail` 글을 그대로 돌려준다. 새 글을 짓지 않으려는 것이다.
6. **`read_run`.** LF로 나눈다(`split_inclusive`). 줄마다 엄격하게 UTF-8로 해석하고, 실패하면 `Line { number, NotObject }`다. LF 앞의 CR은 줄의 일부로 코덱에 간다(아래 "남은 것" 3).
7. **이름의 꼴.** 바이트 틀 `########T######Z`와 소문자 16진 여덟 자리로 본다. ASCII 숫자만 숫자로 친다.
8. **장비 없이 실패를 일으키는 방법(시험).** 모두 scratch 폴더 안의 파일에서 한다.
   - 둘째 핸들의 `File::lock`(std의 배타 잠금)으로 기록 쓰기와 입력 읽기를 실패시킨다.
   - 입력 폴더를 지워 입력 쓰기를 실패시킨다.
   - `out`이나 `out\inputs`를 파일로 두어 만들기를 실패시킨다.
   - 읽기 전용 속성으로 두 번째 저장이 쓰지 않는다는 것을 본다.
9. **변형 줄.** 시험의 변형 줄(같은 키 둘, 모르는 멤버, 잘린 줄, 잘못된 바이트)은 기준 기록의 줄이나 코덱이 쓴 줄에서 지었다. 전송 필드 이름을 Rust 글자로 쓰지 않는다(gate의 wire 훑기).
10. **시험이 잡는 변이.** 시험마다 그것이 잡을 변이를 문서 주석 "The slip it catches"로 적었다.
    - 예: UTF-8이 아닌 줄의 시험은 나쁜 바이트를 `enter` 줄의 제목 안에 둔다.
    - 그래서 손실 해석(대체 문자)이었다면 코덱이 읽는 줄이 된다. 시험이 이것을 먼저 확인한다.

## gate 출력

```text
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S1-13\scope.txt base=49f9e9cdb08e6d4da18f5336fd597aea0b1f95b8; 12 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 12 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 19 workspace crate(s) checked against the policy; API rules applied to 19 crate(s); fixture paths checked in 169 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 631 files outside legacy/ (631 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 87 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 84 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_run_store]; crate entries [hbs_cli]
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 267 file(s) from 20 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

커밋 `516aa01` 위에서 다시 돌린 결과다. 커밋 전의 작업 트리에서 돌린 것도 PASS였다. `hbs_run_store` 시험 29개가 통과했고, `hbs_cli` 시험도 모두 통과했다. 작업 트리는 깨끗하다.

## 계약과 다른 점, 남은 것

공개 표면(시그니처, 파생 trait, 오류 갈래)은 계약 그대로이고 `NotInThisStage`만 없앴다. 계약이 글자로 정하지 않은 자리는 다음과 같다.

1. **입력 파일을 만들지 못한 경우의 갈래.** 설계 결정 4다. 4절은 `Write`라고 하고, 7절 표의 `Create` 행은 "파일을 만들지 못했다"로도 읽힌다. `Write`로 했다.
2. **만들다 만 실행 폴더.** `run.jsonl`을 만들지 못하면 그 직전에 만든 빈 실행 폴더가 남는다.
   - 저장소는 지우지 않으므로(AR-7, 8.2절) 9절의 "폴더는 `create_run`이 성공한 뒤에만 있다"가 이 실패에서는 글자대로 서지 않는다.
   - 오류는 그 경로를 보인다: `Create { path: <실행 폴더>\run.jsonl }`.
3. **LF 앞의 CR.** CR까지 코덱에 넘긴다. 그런 줄을 받을지는 코덱이 정한다(`hbs_wire.md` 5절: 뜻 없는 공백은 받는다).
   - 저장소가 쓰는 줄에는 CR이 없다.
   - 저장소가 덧붙인 규칙은 없다. 이 경우의 시험도 없다.
4. **디스크 내림.** `sync_data`가 실제로 디스크에 내렸는지는 시험으로 보지 못한다. 다른 핸들에서 줄이 온전히 보이는 것까지만 본다.
5. **계약 문서의 골격 문장.** `hbs_run_store.md`는 아직 골격의 상태를 적는다: 머리의 "상태", 2절의 골격 표와 `NotInThisStage` 갈래, 11절 첫 행, 12절. 이 꾸러미에서는 고칠 수 없다(범위 밖).

## 의존성과 lock 변경

없음. 새 크레이트도 새 기능도 없다. `File::lock`은 std의 것이다.

## 리드에게 요청

1. 설계 결정 4(입력 파일을 만들지 못하면 `Write`)를 확인해 달라. `Create`가 맞다면 `crates/hbs_run_store/src/store.rs`에서 한 줄 고치면 된다.
2. "남은 것" 2(만들다 만 빈 실행 폴더)와 3(CR)을 계약 문서에 적을지 정해 달라.
3. 문서 꾸러미에서 `hbs_run_store.md`의 골격 문장을 정리해 달라("남은 것" 5).

파일: `D:\hbstudio-wt\n2\crates\hbs_run_store\src\lib.rs`, `D:\hbstudio-wt\n2\crates\hbs_run_store\src\store.rs`, `D:\hbstudio-wt\n2\crates\hbs_run_store\src\read.rs`, `D:\hbstudio-wt\n2\crates\hbs_run_store\tests\` 아래.
