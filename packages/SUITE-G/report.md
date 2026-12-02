# SUITE-G 보고
- rev: 24 | package: SUITE-G | status: done
- branch: pkg/SUITE-G | commit: 93b0c89026a34065f260a8963ad975bfc146d473 | gate: PASS

## 변경 요약
- **hbs_workspace** (`src/suite.rs` 새 파일). 묶음 파일의 복호와 경로 풀기를 엔진과 같게 했다(`resolve_sibling` 뒤에 `std::path::absolute`). 새 타입과 함수는 `ProjectSuite`, `SuiteFacts`, `SuiteEntryFacts`, `suite_facts`다.
  - 스캔이 묶음 파일마다 사실을 둔다(`ProjectSnapshot::suite`). 묶음 파일을 저장하면 다시 스캔한다.
  - `read_suite`는 실행할 때 묶음 파일, 범위 파일, 범위의 import 닫힘을 다시 읽는다.
  - `suite_run_digest`는 엔진 적재기와 같은 줄로 묶음 실행 입력 다이제스트를 짓는다. 이를 위해 `RunInputs`에 줄별 다이제스트 `parts`(크레이트 안)를 더했다.
  - 열린 묶음 문서는 `Decoder::Suite`로 진단을 보인다. 앞 판은 `Unread`였다.
- **hbs_runs**
  - `RunChoices::suite`(`RunSuite`)를 더했다. 시작은 `suite`를 싣고, `input_sha256`은 묶음 다이제스트이며, `test_inputs`와 선택은 비운다.
  - `RunResults::suite`와 `suite_entries`를 더했다.
  - 낱말 함수: `suite_setup_failed_verdict_in`, `test_verdict_reason_in`, `suite_stop_text_in`, `suite_stopped_text_in`, `left_by_suite_stop`.
- **hbs_view_explorer.** 테스트 보기에 넷째 구역 `실행 묶음` / `Run suites`를 더했다.
  - 행의 글은 이름, 메모는 `항목 n`, 아이콘은 `Outline`이다.
  - 읽지 못한 묶음은 `Warning`과 `줄:칸 · 진단`이다. 폴더 보기의 행도 같은 메모를 단다.
  - `script_rows`의 펼침 인자가 `[bool; 4]`가 되었다.
- **hbs_view_run**
  - `select_suite`, `row_words`를 더했다. 프레임에 `suites`, `chosen_suite`, `profiles_set_by_suite`가 더해졌다.
  - 묶음을 고르면 항목이 실행 파일이 된다. 항목의 선택은 읽기 전용으로 보이고, 범위는 `File`이다.
  - 파일·범위·프로필을 고르면 `쓸 수 없음(묶음이 정함)`이다. `duts`를 선언한 묶음은 그 목록이 프로필이다(묶음의 차례, 프로필 여럿은 실행 여럿).
  - 묶음 파일이나 범위 파일이 저장 안 된 열린 문서면 [저장하고 실행]의 저장 목록에 든다.
  - 시작할 때 묶음을 다시 읽는다. 항목이 바뀌었으면 `고른 뒤에 실행 묶음이 바뀜`으로 시작하지 않는다. 요청의 경로는 묶음이 푼 항목 경로다. 마지막 실행 다시도 같은 묶음을 다시 읽어 돈다.
  - 패널 `RunFrame::suite`는 `실행 묶음 · 이름`이다. 끝 사실은 `미평가(묶음 중단) · n`(Info) 한 줄이다.
- **hbs_view_results.** 묶음 기록을 이 차례로 짓는다: 묶음 범위의 준비, 항목마다의 머리 행(File)과 그 아래 행, 묶음 범위의 정리.
  - 묶음을 멈춘 테스트 뒤에 `묶음 중단 · <판정> · 위치 · 기록 · 시각 · 시계`(Warning)가 선다.
  - 묶음 준비 실패의 테스트는 `오류(묶음 준비 실패)`이고, `<이름> · 묶음 준비 실패` 행이 붙는다.
  - 상세에 `실행 묶음`과 `중단 정책`이 선다.
- **기존 결함 하나를 고쳤다(base의 컴파일 오류).** `hbs_view_run/tests/run/key_g1.rs`가 `Station::bench_files`를 인자 둘로 불렀다. LB-N이 셋째 인자 `bench_local`을 더한 뒤라 hbs_view_run 시험 대상이 base에서 컴파일되지 않았다. 인자에 `None`을 더했다.
- **문서.**
  - 계약: `hbs_workspace.md` 새 절, `hbs_runs.md`, `hbs_view_run.md`, `hbs_view_results.md`, `hbs_view_explorer.md`의 「P2-C」, `hbs_files.md`의 「뒤에 바뀜」.
  - 그 밖: functional-spec FS-EXE-10, ux.md 3절의 라벨 아이콘 행, 설명서 「실행 묶음」의 앱 몫, code-map, fixtures/README.
- **새 손 fixture.**
  - `fixtures/s11/suites/setup_failed.run.jsonl`: 범위 준비가 실패한 기록.
  - `fixtures/s11/suites/nightly.opened.run.jsonl`: nightly 기록의 가린 머리를 채운 것. 시험 안에서 머리를 글자로 고치면 wire 필드 스캔에 걸려 손 파일로 뺐다.

## 수용 기준별 근거
- **탐색기.** `hbs_view_explorer` `tests/explorer/rows.rs::the_run_suites_are_their_own_section_with_their_entries_count`가 두 언어로 읽은 묶음, 거부된 묶음, 폴더 보기를 본다.
- **스캔과 진단.** `hbs_workspace` `tests/suites`가 본다.
  - `the_scan_reads_each_suite_file_as_the_engine_decodes_it`: nightly의 사실과 거부 넷의 `*.diag` 자리.
  - `an_open_suite_document_shows_its_decoders_findings`.
- **다이제스트.** `a_suite_runs_digest_is_the_one_the_engine_checks`에서 손 `start.lines` 첫 몸의 `input_sha256`(25d0d49a…)과 같았다.
- **시작 몸.** `hbs_runs` `control.rs::a_run_suites_start_is_the_hand_body_the_engine_accepts`에서 `start.lines` 첫 몸과 바이트로 같았다.
- **실행 설정과 패널.** `hbs_view_run` `tests/run/suite_g.rs`의 시험 셋이 묶음 고르기, 선언 프로필, 패널 머리와 끝 사실을 두 언어로 본다.
- **결과.** `hbs_view_results` `tests/results/suite_g.rs`의 시험 둘이 항목별 무리와 깊이, 묶음 중단, 미평가, 준비 실패, 상세를 두 언어로 본다.
- **낱말.** `hbs_runs` `tests/results/words.rs::the_suites_words_are_ux_3s_in_both_languages`.
- **실제 엔진 끝까지.** `hbstudio` `tests/suite_g`가 실행 설정에서 묶음을 고르고 진짜 `hbs.exe`와 `hbs-sim.exe`로 돌렸다. 엔진이 시작을 받았고, 종료 코드는 1, 둘째 항목은 suite_stopped였다. 기록은 `hbs run --suite` 기록과 같았다(가린 머리 제외).
- **화면 낱말.** ux 3의 `미평가(묶음 중단)`, `오류(묶음 준비 실패)`, `묶음 중단`만 상태 낱말로 쓴다. 나머지는 라벨이다.
- **소유자 확인 필요.** 실행 설정의 묶음 구역과 항목 행 배치, 탐색 구역의 아이콘(Outline), 결과 보기의 항목 무리를 눈으로 보는 것.

## 설계 결정과 이유
1. **다이제스트 짓기.** 항목마다 작업공간이 준비한 입력을 그대로 쓰고, 묶음과 범위만 따로 다시 읽어 엔진과 같은 줄로 합쳤다.
   - 목록 프로필은 항목 차례로, 잎 경로로 한 번씩 넣었다.
   - 엔진과 같은 값임을 손 다이제스트와 실제 엔진 시험 둘로 확인했다.
2. **요청 경로.** 요청의 파일 경로는 문서 경로가 아니라 묶음이 푼 경로다. 탭이 다른 철자로 열려 있어도 엔진의 `suite_entries` 대조가 맞는다.
3. **디버그 거부.** 묶음 실행은 디버그를 `쓸 수 없음(실행 묶음은 디버그 실행이 없음)`으로 거부한다. 중단점 풀이는 한 파일의 계획 기준이고, 묶음 범위가 든 계획의 풀이는 계약에 없다.
4. **바이트를 언제 읽나.** 묶음 바이트는 저장이 끝난 뒤 실행 시작 직전에 읽는다. 고를 때의 항목과 다르면 시작하지 않는다.
5. **항목별 무리.** 무리는 기록 머리의 테스트 입력 차례를 따르고, 항목의 머리 글은 머리의 입력 경로다.
6. **탐색 행.** 행의 글은 이름이고 메모는 `항목 n`이다. 계약의 예 `nightly · 항목 2`를 글과 메모로 나눠 보였다.
7. **아이콘.** 키트에 목록 아이콘이 없어 `Outline`을 골랐다. ux 3절에 적었다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2607 file(s) from 79 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 517 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것
- **AI 조작과 무인 허가.** 계약에 SUITE-G의 몫이 없어 아무것도 하지 않았다.
  - AI 조작의 시작(계약 59)은 테스트 파일 하나다.
  - 앱의 허가 창에서 묶음 실행의 test_bundle을 고르는 길은 정의되지 않았다.
  - 명령줄의 `--suite --bench`는 N1·N2가 같은 다이제스트를 묶는다.
- **벤치 다시 실행 확인 창.** 묶음 실행이면 첫 파일만 보인다.
- **범위 파일의 계획 오류.** `suite-scope-test`는 앱이 미리 보이지 않는다. 엔진의 거부로 드러난다.
- **실장비.** 벤치 실행의 묶음은 실장비 미검증이다.

## 의존성과 lock 변경
없음.

## 리드에게 요청
- 결정 3(묶음의 디버그 실행 거부)과 결정 6(탐색 행을 글과 메모로 나눔)을 확인해 주십시오.
- 공용 PC의 디스크가 30 GB 아래로 내려가, g2의 `target\testkit`에 남은 시험 스크래치 17.8 GB를 지웠습니다.

REPORT SUITE-G 93b0c89026a34065f260a8963ad975bfc146d473 gate=PASS
