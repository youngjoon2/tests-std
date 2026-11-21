# S2-CGb3 보고
- rev: 14 | package: S2-CGb3 | status: done
- branch: pkg/S2-CGb3 | commit: 115bd71f874a5080b8b7e19e9d9e776b82e651cf | gate: PASS

## 변경 요약

### 본문

- **커밋**: `115bd71f874a5080b8b7e19e9d9e776b82e651cf`(base `41d55e6`). 이 행(본문)은 혼자 했다. 핵심 gate는 커밋한 것과 같은 바이트의 작업 트리에서 돌아 통과했다. 작업 트리는 깨끗하다.
- **한 일.**
  1. **엔진 키워드의 정의**(지시의 1, `hbs_catalog.md` 25절).
     - 더한 것: `CommandKind::Keyword(hbs_script::Keyword)`, `KeywordEntry { keyword, title, help }`, 상수 표 `KEYWORD_ENTRIES`(29줄, 설계 6.2절의 차례), `keyword_entry(k)`(빠짐없는 `match`).
     - 글은 설계 6.1, 6.2, 6.4~6.8절의 문장에서 옮겼고 새 뜻을 짓지 않았다. 문서 25절에 같은 표를 적었다.
     - 시험 `tests/keywords`: 문서의 표와 상수를 줄마다 견준다(근거). 철자와 차례를 설계 6.2절의 줄과 견준다(근거). 손으로 쓴 차례(사본), 글의 꼴, `CommandKind::Keyword`의 같음도 본다.
     - 레지스트리에는 키워드 명령이 없다(OD-D-39 (a)).
  2. **완성의 차례**(지시의 2, `hbs_plan.md` 8절, 15절의 62, 64, 67, 96~100).
     - 줄 머리에서 `hbs_plan::complete`가 키워드를 먼저 내고 그다음에 역할을 낸다.
     - 자리: 캐럿 줄이 들여쓰기로 놓일 부모다(`hbs_script.md` 4.2절의 사슬). 빈 줄도 같다.
     - 키워드: 부모가 받는 줄(19.1절)에서, 그 자리만으로 19.3절이 거절하는 셋을 뺀 것이다. 그 셋은 창 밖의 `always`·`never`와 `step` 안의 `step`이다. 차례는 설계 6.2절이고, 도움말은 `keyword_entry`의 글이다.
     - `$name`(`Reference`): 값 자리에서 `$dut.` 값 뒤에 낸다. 4.10절의 15의 범위에서 타입이 맞는 것(`value::fits`)을 선언한 줄의 차례로 낸다.
     - 완성 표에 여섯 경우를 더했다. 자름 경우의 역할 이름은 `r…`에서 `q…`로 바꿨다(`repeat`과 겹치지 않게).
     - 시험: `tests/completion_table`에 셋, `tests/scenarios/binding/completion`에 둘을 더했다.
  3. **`ProductUnverified`의 낱말**(지시의 3).
     - `ux.md` 3절의 팩 관리자 줄에 `제품 자리(미검증)`을 적었다.
     - 10절의 미정 칸을 닫은 칸 표로 옮겼다.
     - `hbs_catalog.md` 23.3절의 "낱말이 아직 없다"를 고쳤다.
  4. **이름 무늬 없는 TOML**(지시의 4, `hbs_workspace.md` 27.32의 4).
     - `settings.toml` 같은 파일은 `FileKind::Other`다. 분석은 `Other`가 하는 일만 한다: 토큰·개요·발견이 없고 세 층이 `Unavailable(NotThisKind)`다.
     - 확장자에서 TOML임을 읽지 않는다(AGENTS 2.1). `kind_of`는 바꾸지 않았다.
  5. **넘어온 N 차선의 표면**(지시의 5).
     - `group_command`의 문서 인자와 `Param`, `NotInDocument`(27.33의 3).
     - `PlanInput::pack_groups`(27.30의 9, `PackGroupFile`).
     - 프로젝트 팩 자리는 그 폴더가 있을 때만 준다(27.30의 2).
     - 발견은 링크를 따라가지 않고, `TooMany`인 자리는 팩을 주지 않는다(27.30의 5).
  6. **`hbs_workspace` 2부와 3부의 표면**(`hbs_workspace.md` 27.28~27.38).
     - `registry.rs`: `PackPlaceInputs`, `FileFindings`, `ProjectFileProblem`, `ProjectFileState`, `PackGroupFile`, `RegistryReady`, `RegistryState`, `RegistryEvent`, `Registries`.
     - `analysis.rs`: `ANALYSES_RUNNING_MAX`, `AnalysisKey`, `Now`, `CheckLayer`, `CHECK_LAYERS`, `ProfileProblem`, `LayerReason`, `LayerState`, `Freshness`, 진짜 `freshness`, `TomlTokenClass`, `TokenClass`, `SourceToken`, `OutlineKind`, `OutlineEntry`, `FixState`, `Finding`, `AnalysisInput`, `PackNote`, `DocumentAnalysis`, `AnalysisError`, `AnalysisEvent`, `Analysis`.
     - `completion.rs`: `CompletionRequest`, `ItemPack`, `CompletionItem`, `CompletionList`.
     - 넘겨준 값: `hbs_files`의 `ChainError`, `FindProjectError`, `InputError`, `TomlError`, `excerpt`. `hbs_plan`의 `CandidateKind`, `COMPLETION_ITEMS_MAX`.
     - 두 서비스는 단계 표지다: `RegistryState::NotInThisStage`, `snapshot`·`now`가 `None`, `complete`가 `Err(NotInThisStage)`이고 사건이 없다.
  7. **fixture** `src/fixtures/analysis.rs`.
     - `ANALYSIS_TEXT`와 `analysis_example()`(`done`, `unavailable` 다섯, `pack_note`, `with_inputs`).
     - 범위는 `hbs_script::fixtures::token`과 `line_id`로 찾는다.
     - 성질의 시험이 토큰, 발견, 수정, 개요, 들여쓰기 단위를 계약 22의 병합된 함수가 같은 문서에 주는 답과 견준다.
  8. **시험 틀** `tests/support/`.
     - 더한 것: `copy_folder`, `example_project`, `demo_project`, `product_place`(경로는 `hbs_files::fixtures`에서 받는다), `files_under`, `Services::new`.
     - 모듈 `registry`, `analysis`(단계 표지의 시험 하나씩)와 `derived`(빈 모듈)를 걸었다.
     - 표면 시험은 `surface/contract27b/`다.
- **계획과 달라진 곳과 이유.** 전부는 `hbs_workspace.md` 27.38의 1~13과 `hbs_plan.md` 15절의 96~100에 있다. 요점:
  1. `RegistryState`는 `Unavailable { cause }` 대신 stub 갈래 `NotInThisStage`를 둔다. 적재기는 실패하지 않으므로 S2-G8 뒤에는 원인 열거가 빈다.
  2. `PackPlaceInputs`에 `user`가 없다(OD-62 (a)). 3단계의 자리는 `#[non_exhaustive]`와 `new`로 남겼다.
  3. `RegistryReady`에 팩 그룹 파일을 함께 둔다. 계약 25가 그룹의 줄을 명령 파일에서 펼치기 때문이다.
  4. `ProjectFileState`에 `SearchFailed`와 `Read(FileFindings)`, `ProjectFileProblem`에 갈래 셋을 두었다.
  5. `LayerReason`에서 `NoRegistry`와 `Failed`를 빼고 `NotToml`과 `DutProfileNotLoaded`를 넣었다.
  6. `Finding { diagnostic, layer, fix: FixState }`다. 계약 22는 진단 하나에 수정 하나를 주고, `NoFixFunction`은 `NoFix`와 가른다.
  7. `DocumentAnalysis::not_toml`을 두었다. TOML 해석기의 거절은 진단이 아니다.
  8. `CompletionItem`에 `detail`이 없고, 팩은 `ItemPack { NoPack, Pack, NotNamed }`다(B-5 (b)가 열려 있다). `CompletionList`에는 `replace` 대신 `offset`과 `document`가 있다.
  9. `COMPLETION_ITEMS_MAX`는 계약 25의 것을 넘겨준다.
  10. 시험 틀은 `include_bytes!` 목록 대신 N 차선의 폴더를 실행할 때 베낀다(N 계획 W-5).
  11. 줄 머리의 역할은 명령 줄이 설 수 있는 자리에서만 낸다. 이 때문에 `hbs_plan`의 기존 시험 둘을 고쳤다(범위 안):
      - `tests/skeleton`의 `complete_answers_with_candidates_not_a_stub`: 파일 첫 줄의 머리가 역할 넷에서 키워드 일곱으로 바뀌었다.
      - `tests/scenarios/binding/completion`의 자름: 역할 이름을 `q…`로 바꿨다.
- **주도 세션에 넘길 요청.** 아래 "리드에게 요청".

## 수용 기준별 근거

1. **골격이 `fixtures`가 있을 때와 없을 때 컴파일되고, 진짜 함수와 fixture마다 시험이 있다.**
   - 기능 없는 `cargo check -p hbs_workspace -p hbs_plan -p hbs_catalog`와 gate의 clippy(`--all-features`)가 통과했다.
   - 시험이 있는 것: `freshness`(손으로 쓴 표 아홉 줄), `CheckLayer::index`, `CHECK_LAYERS`, 상수, `PackPlaceInputs::new`, `RegistryReady`(`surface/contract27b`), 키워드 표(`tests/keywords`와 단위 시험), 완성의 키워드와 `$name`(`hbs_plan` 시험), `analysis_example()`(`fixture/contract27b.rs`), 시험 틀(`support/checks.rs`).
   - 단계 표지를 보는 시험은 그것을 지우는 꾸러미의 폴더에만 있다(`registry`, `analysis`, 결정 9절).
2. **`hbs_workspace.md`가 표면, 보장, 가정, 의무, 사례 목록, 출처를 적고 "함께 닫는 것" 1~5가 문서와 표면에 있다.** 27.28~27.38과, 절 머리의 "행 b가 함께 닫은 것" 1~5다.
3. **S2-G8이 매니페스트, lock, 정책, fixture, 하네스, 문서를 고칠 필요가 없다.**
   - 일반 의존과 시험 의존을 모두 넣었다.
   - 시험 틀이 N 차선의 폴더 셋과 서비스 다섯을 짓고, 시험 모듈 셋이 걸려 있다.
   - 문서가 S2-G8과 S2-G11의 몫을 나눈다(27.37, 27.33의 7).
4. **1부와 1b부의 시험이 고치지 않은 채 통과하고, 세 뷰와 조립의 시험도 통과한다.**
   - `hbs_workspace`의 앞 시험은 하나도 고치지 않았다. 통합 237, 단위 12, 문서 5개가 통과한다.
   - 세 뷰와 `hbstudio`, `hbs_shell`, `hbs_ui`가 gate의 선택에 들어 통과했다.
5. **핵심 gate가 통과한다.** 아래 "gate 출력".

## 설계 결정과 이유

- **키워드의 자리를 들여쓰기의 사슬로 본다.** 빈 줄에는 노드가 없다. 해석기의 규칙대로 사슬과 깊이로 자리를 정하면 빈 줄, 깨진 줄, 묶인 줄이 해석기와 같은 답을 준다.
- **19.3절의 셋을 빼고 구획 순서는 보지 않는다.** 늘 오류가 될 줄을 권하지 않고, 아직 쓰지 않은 아래 줄에 답이 기대지 않게 하려는 것이다.
- **`$name`의 타입은 결합의 함수로 본다.** `listed`, `unify`, `fits`를 쓰고, 그룹 매개변수는 `group_command`를 쓴다. 타입을 모르는 이름은 결합에서도 `ref-type`이므로 내지 않는다.
- **fixture를 실제 해석기의 답과 견주는 성질의 시험을 둔다.** 손으로 쓴 범위가 틀리면 S2-G8은 fixture를 고칠 수 없으므로 계약 행에서 잡는다.
- **`ItemPack::NotNamed`를 둔다.** 허용되지 않은 팩의 선언을 허용된 것처럼 보이지 않으려는 것이다(정직성 2, 6).
- **TOML의 복호기는 레지스트리 층이다.** DUT 프로필, 모델, 타입 파일의 복호기가 레지스트리의 단위 표를 받는다(27.38의 읽기 4).

## gate 출력

```
[gate] Selection: owners of changed files [hbs_catalog, hbs_plan, hbs_workspace]; crate entries [hbs_plan, hbs_files, hbs_view_source, hbs_view_explorer, hbs_view_settings, hbstudio]; readers of changed files [hbs_catalog (docs/interfaces/hbs_catalog.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers []
[gate] Note: workspace-wide files changed (Cargo.lock); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 1444 file(s) from 42 dep-info file(s); none under legacy/, every .rs file scanned; 363 compile-time read(s) of files outside their crate, each named in its source
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **다른 점**: 위 "계획과 달라진 곳과 이유"와 `hbs_workspace.md` 27.38.
- **남은 것**: `Registries`와 `Analysis`의 본문이다(S2-G8, S2-G11). 단계 표지 셋(`RegistryState::NotInThisStage`, `AnalysisError::NotInThisStage`, `LayerReason::NotInThisStage`)도 그 꾸러미들의 몫이다(27.37).
- **주도 세션이 볼 것**: 키워드 표의 글이 설계의 뜻과 맞는지(결정 37절).

## 의존성과 lock 변경

- **`crates/hbs_workspace/Cargo.toml`**(보호, 지시가 허용):
  - 일반 의존에 `hbs_catalog`, `hbs_bench`, `hbs_plan`을 더했다.
  - 기능 `fixtures`가 `hbs_schema/fixtures`와 `hbs_script/fixtures`도 켠다.
  - 시험 의존에 `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_files`의 `fixtures`를 더했다.
  - 새 외부 크레이트는 없다.
- **`Cargo.lock`**: `hbs_workspace` 항목의 의존 목록에 `hbs_bench`, `hbs_catalog`, `hbs_plan` 셋만 더해졌다(`cargo update` 없이).

## 리드에게 요청

1. **키워드 표의 글 58개**(`hbs_catalog.md` 25절): 받아 주거나 고쳐 달라(결정 37절). `늘 참`, `한 번도 아님`, `값 줄`, `값마다 반복` 같은 제목은 설계가 이름을 주지 않은 곳에서 지은 것이다.
2. **완성의 읽기 다섯**(`hbs_plan.md` 15절의 96~100):
   - 키워드가 역할 앞이다.
   - 키워드는 19.1절과 19.3절로 고른다.
   - 역할은 명령 줄이 서는 자리에서만 낸다. 그래서 `hbs_plan` 시험 둘을 고쳤다.
   - `$name`은 `$dut.` 값 뒤다.
   - `$name`을 내는 자리는 값 자리뿐이다.
3. **이름 무늬 없는 TOML 파일의 색**(B-3 (b)): 색을 원하면 N 차선의 계약 23 변경이다(`FileKind`의 갈래와 `kind_of`의 규칙).
4. **완성 후보의 팩**(B-5 (b)): 계약 25의 `Candidate`가 선언의 팩(또는 타입 id)을 싣지 않으면 멤버·인자·낱말 항목은 `NotNamed`로 남는다.
5. **`hbstudio.toml`의 크기 한도**: 계획과 계약 50에 없다.
6. **목록의 프로필을 찾는 `hbs_files` 함수**(OD-41 = N OD-69 (a)): 아직 없다. S2-G11 앞에 있어야 한다.
7. **TOML 복호기의 기대 이름**: `decode_bench`와 `decode_dut_layer`에 줄 이름을 명령줄(계약 50)이 어디서 얻는지 정해야 한다.
8. **문서와 결정의 어긋남**: `hbs_plan.md` 15절의 73은 "파일 그룹과 절차의 `help`는 정해지지 않음"이고 본문도 `None`이다. S2-C 결정 40절은 "그 `about`"이다. 이 행은 고치지 않았다.
9. **문서 꾸러미**: `ux.md` 4.8절에 이름 무늬 없는 TOML 파일의 표시와 완성 항목의 `NotNamed`를 더할지.
