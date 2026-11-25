# FX-MRG2 보고
- rev: 16 | package: FX-MRG2 | status: done
- branch: pkg/FX-MRG2 | commit: 8dd099966a2ab2fdf940e848aa9754064820ae1a | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

- **`hbs_runs`(모델): 기록의 프로젝트와 입력의 파일.** 공개 표면은 더하기만 했다.
  - `RunResults::project_root()`: 머리의 경로가 쓰인 뿌리. `load::record`(끝 알림의 읽기와 `open_record`가 같이 쓴다)가 기록 폴더에서 정한다(`record_project`). 조건은 셋이다.
    - 폴더가 `P\.hbstudio\runs\<실행>`이다(P의 실행 폴더 자리, `hbs_files::run_folder_place`).
    - 그 폴더가 `..` 마디 없는 절대 경로다.
    - 읽을 때 `P\hbstudio.toml`이 파일이다.
    - 그 밖에는 `None`이다.
  - `RunResults::input_path(digest) -> Option<Cow<Path>>`: 그 입력이 이 PC에서 가리키는 파일. 머리에서 같은 digest의 항목이 모두 같은 경로일 때만 있다(전에 결과 보기의 `record::input_path`가 정하던 규칙을 옮겼다). 판 2 이상의 기록에서 보통 이름을 `/`로 이은 경로는 뿌리에서의 경로라서, 뿌리가 있으면 뿌리 아래에 이 PC의 가름표로 잇는다. 그 밖(절대 경로, 판 1, `\`·`.`·`..`·빈 이름·드라이브가 든 상대 경로, 뿌리 없음)은 쓴 그대로다.
  - `fixtures::in_project(results, root)`: 손으로 지은 `RunResults`에 읽기가 준 것과 같은 뿌리를 단다(`fixtures` 기능에서만 있다).
- **`hbs_view_results`(보기).** 크레이트 안의 `record::input_path`를 지우고, 기록을 원문 줄로 잇는 네 곳이 모두 `RunResults::input_path`를 쓰게 했다.
  - 결과 행과 원인 행의 연결(`record::compare`)
  - Enter(`go_to`, `go_to_cause`의 `follow`)
  - 기록 걷기의 중단점 맞춤(`playback::marks`)
  - `원본 줄`(`follow_position`)
  - 행의 파일 이름(`file_name`)도 같은 경로에서 얻는다.
- **계약 문서.** 공통 규칙 3절대로 다루는 절의 하위 절로 넣었고, 파일 끝에 붙이지 않았다.
  - `docs/interfaces/hbs_runs.md`: 「원천과 증거」 아래 `### FX-MRG2 · 기록 입력의 경로`
  - `docs/interfaces/hbs_view_results.md`: 「기록에서 줄로」 아래 `### FX-MRG2 · 프로젝트 뿌리에서 쓴 입력 경로`
- **시험.**
  - `crates/hbs_runs/tests/results/record_paths.rs`(새 파일, `load.rs`가 `#[path]`로 단다)
  - `crates/hbs_view_results/tests/results/fx_mrg2.rs`(새 파일, `tests/results/mod.rs`에 `mod fx_mrg2;`)
- `crates/hbstudio`는 고치지 않았다. 실패하던 시험은 고친 모델과 보기로 통과한다.

## 수용 기준별 근거

1. **`run::real::the_real_example_saves_runs_follows_moves_reruns_and_refuses_changed_bytes` 통과.** 핵심 gate의 시험 단계에서 통과했다(범위의 크레이트 항목 `hbstudio`).
   - 그 전에 `hbs.exe`와 `hbs-sim.exe`를 base 소스로 새로 지었다(`.\tools\cargo.ps1 build --locked -p hbs_cli -p hbs_simhost --bins`). 아래 "남은 것"의 4를 보라.
   - 변이 확인: `read_record`가 뿌리를 정하지 않게(`results.project = None`) 잠시 바꾸면, 이 시험이 main과 같은 자리(`real.rs:325`, `LinkState::Same`이 아님)에서 실패했다. 확인한 뒤 되돌렸다.
2. **상대 경로 기록과 절대 경로(판 1) 기록이 각각 열린 문서와 이어지는 시험.** 각 시험이 잡는 변이도 적는다.
   - `hbs_view_results` `results::fx_mrg2::a_version_2_path_from_the_root_links_to_the_open_file_of_the_records_project`(상대 경로): 판 2 기록 `tests/boot.hbt`에 뿌리를 달았다. 행은 문서를 열기 전 `NotOpen`, 연 뒤 `Same`이다. Enter는 `<뿌리>\tests\boot.hbt`를 OS 문자열 그대로 넘긴다.
     - 변이: 머리 글을 문서 경로와 글자 그대로 견주는 main `3efe2ca`의 비교는 계속 `NotOpen`이다. 상대 경로라 Enter를 거절하는 것도 잡는다.
   - `results::fx_mrg2::an_absolute_path_links_to_its_open_file_as_written`(절대 경로): 판 1 절대 경로를 뿌리 없이, 다른 뿌리와 함께, 판 2 절대 경로(뿌리 밖의 입력)로 각각 본다. 모두 `Same`이고 Enter는 그 경로를 넘긴다.
     - 변이: 뿌리에서의 경로만 풀고 절대 경로를 버리는 해석은 `Unavailable`이 된다.
   - `results::fx_mrg2::a_path_from_the_root_without_a_known_project_and_a_relative_version_1_path_name_no_file`: 파일이 열려 있어도, 뿌리 없는 판 2 `tests/boot.hbt`와 뿌리 있는 판 1 `tests/boot.hbt`는 `NotOpen`이다. Enter는 `쓸 수 없음(기록의 입력 경로가 절대 경로가 아님)`이고 요청이 없다.
     - 변이: 뿌리를 다른 데서 짐작하는 것(열린 문서, 현재 폴더), 판 1 경로에 뿌리를 대는 것.
   - `hbs_runs` `load::record_paths::a_record_read_from_the_run_folder_place_of_a_project_has_that_project_as_its_root`: 디스크의 기록을 읽는다. `P\.hbstudio\runs\<실행>`에 `P\hbstudio.toml`이 있으면 뿌리는 P이고, 경로는 `P\tests\first.hbt`(이 PC의 가름표)다. `hbstudio.toml`이 폴더거나 없으면 뿌리는 없다. 자리 이름이 다르면(`P\records\runs\…`, `P\.hbstudio\records\…`) P에 프로젝트 파일이 있어도 뿌리는 없다.
     - 변이: 뿌리를 정하지 않는 읽기, 프로젝트 파일을 보지 않는 읽기(폴더도 받음), 자리 이름을 보지 않고 세 단계 위를 뿌리로 삼는 읽기.
   - `load::record_paths::only_a_version_2_path_of_plain_names_is_from_the_root_and_any_other_stays_as_written`: 꼴 열두 가지를 판·뿌리별로 본다. 한 digest가 두 경로면 `None`이다.
     - 변이: 판 1을 푸는 것, `\`·`.`·`..`·빈 이름·드라이브 상대 경로를 푸는 것, 뿌리를 무시하는 것, 절대 경로를 바꾸는 것, 두 경로의 digest를 정하는 것.
   - 판 1 절대 경로의 기존 시험(`open_compare_follow_edit_delete_and_limit_keep_korean_crlf_identity`, `a_record_path_uses_its_own_open_answer_and_forgets_the_alias_on_close`, `fx_ui2b`의 원인 행)도 그대로 통과한다.
3. **핵심 gate PASS.** 아래 출력이다.

## 설계 결정과 이유

- **뿌리를 정하는 곳은 모델(`hbs_runs`)이다.**
  - 기록 폴더를 알고 IO를 하는 곳은 기록을 읽는 모델이다. 보기는 IO를 하지 않는다(계층 규칙).
  - 작업공간의 열린 프로젝트를 쓰려면 `ResultsServices`에 프로젝트를 넣어야 한다. 그걸 짓는 `crates/hbstudio/src/assembly_register.rs`가 범위 밖이라 그 길은 쓰지 않았다.
  - 앱이 보이는 기록은 모두 `hbs_workspace::run_folder(열린 폴더, 레지스트리)`, 곧 `<P>\.hbstudio\runs` 아래에 있다. 이력이 거기서 읽고 앱의 실행도 거기에 쓴다. 그래서 폴더의 길만으로 앱의 기록이 모두 덮인다.
- **프로젝트 파일을 본다.** 그 자리는 프로젝트 없이 연 폴더의 자리이기도 하다(`run_folder_place`). 그런 P의 기록에서 상대 경로는 실행이 받은 글이지 뿌리에서의 경로가 아니다. 그래서 P에 `hbstudio.toml` 파일이 있을 때만 P를 뿌리로 둔다.
  - 이 확인은 다음 경우도 막는다. 앱이 프로젝트 Q 안의 하위 폴더 O를 열면 A2는 Q를 뿌리로 쓰지만 기록은 `O\.hbstudio\runs`에 있다. 이때 O로 잘못 풀지 않는다.
  - 프로젝트 파일을 볼 수 없는 경우(없음 밖의 IO 오류)도 뿌리 없음이다. 지시대로 정하지 못하면 `문서가 열려 있지 않음`이다. 이유를 따로 싣는 길은 두지 않았다.
- **판으로 가른다.** 판 1 기록은 받은 글 그대로라서 상대 경로가 실행의 현재 폴더에서의 경로다. 그래서 풀지 않는다(지시: 판 1은 지금처럼). 판 2와 뿌리 상대 경로는 같은 커밋(FX-STOP)에서 들어왔다. 기준 판은 상수 `PATHS_FROM_THE_ROOT_SINCE = 2`다.
- **꼴로 가른다.** `run_inputs::header_path`가 쓰는 뿌리 상대 경로는 보통 이름을 `/`로 이은 것뿐이다. 그래서 `\`, `.`, `..`, 빈 이름, 드라이브가 든 상대 경로는 뿌리 밖에서 받은 글이고 풀지 않는다.
- **가름표.** 이름을 하나씩 `join`해서 이 PC의 가름표로 짓는다. Enter가 문서를 여는 경로와 별칭 표의 열쇠가 열린 문서의 꼴과 같다.
- **`input_path`의 자리.** "같은 digest의 항목이 모두 같은 경로" 규칙과 뿌리 해석이 한 곳(모델)에 있게 했다. 보기 넷이 같은 답을 쓴다.
- **상태 낱말.** 새 낱말은 없다. `문서가 열려 있지 않음`, `쓸 수 없음(기록의 입력 경로가 절대 경로가 아님)`은 지금의 글이다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_runs, hbs_view_results]; crate entries [hbstudio]; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 2 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1433 file(s) from 51 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 379 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 위 출력은 커밋 8dd09996의 작업 트리(깨끗함)에서 돌린 것이다. 전체 로그는 `D:\hbstudio-wt\g2\target\gate-fxmrg2-2.log`다.
- 첫 실행(`D:\hbstudio-wt\g2\target\gate-fxmrg2-1.log`, PASS)이 도는 중에 `hbs_runs.md`의 한 문장을 고쳤다. 그래서 커밋한 뒤 다시 돌렸다.

## 계약과 다른 점, 남은 것

1. **뿌리 밖에서 받은 상대 경로와 구별하지 못하는 경우.** 판 2 머리에서 뿌리 밖의 입력은 받은 글 그대로다(`hbs_cli.md` 7.5절). 명령줄에서 뿌리 밖의 현재 폴더로 `other/x.hbt`처럼 `/`로만 적으면, 그 글은 뿌리에서의 경로와 꼴이 같다. 그러면 뿌리 아래의 파일로 풀린다. 기록이 어느 경로를 뿌리에서 썼는지 적지 않으므로 읽는 쪽에서는 가릴 수 없다(리드에게 요청 1). `\`나 `..`가 든 글은 가린다.
2. **겹친 프로젝트.** 열린 폴더 P에 `hbstudio.toml`이 있고 테스트가 그 아래의 다른 프로젝트 `P\sub`(자기 `hbstudio.toml`)에 있는 경우다.
   - A2의 뿌리는 `P\sub`(가장 가까운 것)인데, 기록은 `P\.hbstudio\runs`에 있다. 그래서 P로 풀려 다른 파일을 가리킨다.
   - 반대로, 프로젝트 Q의 하위 폴더 O를 연 경우는 뿌리 없음이다(위 설계 결정). 거기서는 상대 경로 행이 `문서가 열려 있지 않음`으로 남는다.
   - 둘 다 기록이나 요청이 뿌리를 직접 지녀야 닫힌다(요청 1).
3. **이름 상수의 중복.** `hbs_runs`는 `hbs_files`에 의존하지 않는다(`tools/policy/layers.json`의 의존, 보호된 `Cargo.toml`). 그래서 `hbstudio.toml`과 `.hbstudio`·`runs`를 `load.rs`에 상수로 다시 적고 원래 자리(`hbs_files::PROJECT_FILE`, `run_folder_place`)를 주석에 적었다(요청 2).
4. **`hbstudio` 시험과 엔진 실행 파일.**
   - `cargo test -p hbstudio`는 `target\debug\hbs.exe`와 `hbs-sim.exe`를 다시 짓지 않는다.
   - 이 worktree의 처음 `hbs.exe`는 base보다 오래된 것이었다. 그것으로는 판 1 절대 경로 기록이 나와, 고치기 전에도 시험이 통과한다.
   - 그래서 base 소스로 두 실행 파일을 새로 지은 뒤 시험과 gate를 돌렸다. 이 꾸러미는 엔진 소스를 바꾸지 않았다. 이 gate의 핵심 모드는 실행 파일을 짓지 않았다(로그에 `Executables` 줄이 없다).
5. **글로 보이는 경로.** 다음 둘은 기록 머리를 쓴 그대로 보인다(상대 경로 그대로). 기록이 적은 글이라 바꾸지 않았다.
   - 연 기록의 문맥 줄 `테스트 파일 · <경로>`(FX-UI2)
   - 읽지 못한 입력 사본 오류의 경로(`ResultsError::Read`의 `path`)
6. **기록 걷기.** `marks`와 `follow_position`도 같은 `input_path`를 쓴다. 다만 손 기록에는 걷기가 없어서 보기 시험은 결과 행과 Enter로만 확인했다.
7. 소유자 확인 필요: 없음.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **기록이 뿌리를 지니게 할지.** 위 남은 것 1·2는 읽는 쪽에서 닫을 수 없다. 기록을 쓰는 쪽(`hbs_cli`, 기록 계약)이 다음 가운데 하나를 하면 닫힌다.
   - 머리에 뿌리에서 쓴 경로인지 표시한다.
   - 머리에 뿌리 자체(예: 실행 폴더에 대한 상대 경로)를 싣는다.
   - 계약 변경이 필요한지 판단을 바란다.
2. **프로젝트 이름 상수의 공유.** `hbs_runs`가 `hbs_files::PROJECT_FILE`과 `run_folder_place`의 이름을 쓰려면 다음 가운데 하나가 필요하다.
   - `layers.json`과 `crates/hbs_runs/Cargo.toml`에 `hbs_files` 의존을 둔다.
   - `hbs_run_store`가 그 이름을 다시 내보낸다.
   - 지금은 주석으로 원래 자리를 가리킨다.

REPORT FX-MRG2 8dd099966a2ab2fdf940e848aa9754064820ae1a gate=PASS
