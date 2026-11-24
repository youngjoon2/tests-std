# S7-T 보고
- rev: 15 | package: S7-T | status: done
- branch: pkg/S7-T | commit: b3e61e3f7427ab412eb212e106d0723a725ab869 | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 그대로 옮겼다.)

## 변경 요약

- `tools/gate.ps1`
  - `Get-TreeFiles`에서 `legacy/` 거르기를 뺐다. format, layers(clippy 설정 파일 검사 포함), scans, 컴파일 원천 검사가 받는 파일 목록이 트리 전체다(추적 파일과 무시되지 않은 미추적 파일).
  - 경로 패키지 거부 글에서 `under legacy/ ...` 꼬리말을 뺐다. 규칙은 그대로다: 작업공간 회원이 아닌 경로 패키지는 어디에 있든 거부된다.
  - 컴파일 원천 검사(dep-info)의 "`legacy\` 아래 파일" 규칙을 "훑기가 덮는 파일이 아닌 모든 파일" 규칙으로 바꿨다.
    - `.rs` 규칙은 그대로다: 크레이트 자기 훑기가 읽는 파일이어야 한다.
    - `.rs`가 아닌 파일은 트리의 추적 파일이나 무시되지 않은 미추적 파일이어야 한다. 저장소 밖, git이 무시하는 파일, `target\` 아래 파일은 거부된다.
    - 미해결 읽기가 있는 크레이트도 이 검사를 받는다. 옛 legacy 규칙과 같은 자리, 곧 미해결 건너뛰기 앞에서 본다.
  - 부분집합 표지의 단계 끝 글: 목록이 비면 `after this stage no crate may hold it`이다. 전에는 `only no crate may hold it`이었다.
  - 요약 줄 둘을 고쳤다: `Scans: N files outside legacy/` → `Scans: N files`, `none under legacy/, every .rs file scanned` → `all among the files the scans cover, every .rs file scanned with its crate`.
  - 주석: 머리말, 순서 비교의 예(`crates/hbs_wi<U+00AD>re/`로 바꿈), 경로 패키지와 모듈 원천의 주석.
- `tools/policy/names.json`
  - `subsetMarker.stageEndCrates`를 `[]`로 바꿨다.
  - `about`의 네 글을 지금 규칙으로 고쳤다: 폴더 예외 없음, 트리 전체를 훑음, 두 표지 글에서 `outside legacy/`를 뺌, 목록이 비었음. `subsetMarker.why`도 고쳤다.
  - `terms`와 `exempt`는 바꾸지 않았다.
- `tools/test-gate.ps1`
  - 새 목록 사례 `no-folder-exception-{format,layers,scans}`와 각 `...-as-elsewhere`(두 회차 모두 돈다). `legacy/`와 `attic/`에 같은 파일(CR 바이트가 있는 `.rs`, 떠도는 `clippy.toml`, 금지 낱말이 있는 `notes.md`, 전송 필드 이름이 있는 `.rs`)을 둔다. `legacy/` 쪽은 기대한 단계와 줄로 실패해야 하고, FAIL 줄과 그 위 세부 줄은 폴더 이름만 빼면 `attic/` 쪽과 글자까지 같아야 한다.
  - 새 목록 사례 `full-stage-end-subset-marker-empty-list`: fixture의 목록을 `[]`로 바꾸고 표지를 원래 허용된 크레이트 `hbs_link`에 둔다. `-Mode full -StageEnd`가 scans에서 그 파일·줄·크레이트와 `no crate may hold it`으로 실패한다. 실패 이유는 표지 하나뿐이다.
  - 옛 legacy 예 셋을 저장소 밖 예로 바꿨다: `layers-outside-package`(트리 옆 경로 패키지), `sources-outside-path`와 `-full`(`#[path]`가 저장소 밖 파일, core와 full stage-end), `compiled-outside-and-unscanned`(미해결 독자의 계산된 `include_str!`로 읽는 트리 옆 데이터, 리터럴 `include_str!`로 읽는 `.gitignore`가 숨긴 데이터 파일, `.gitignore`가 숨긴 모듈 파일. clippy에서 셋 다 거부).
  - 스캐너 모듈 원천 표: `../../../legacy/old.rs` 대신 저장소 밖 `../../../../beside/old.rs`(`#[path]`, `include!`, 메타변수 키, 이름 바꾼 `include`, `concat!`)와 저장소 안 다른 폴더 `../../../attic/old.rs`.
  - 순서 비교 사례에서 `leg<U+00AD>acy/` 줄을 뺐다. 요약 줄 패턴 다섯을 새 글에 맞췄다.
- `tools/README.md`: 컴파일 원천, 텍스트 비교, `legacy\\` 절을 "No folder is excepted" 절로, 경로 패키지, 모듈 원천, clippy 설정 파일, 텍스트 파일, 전송 필드, 사적 경로, 두 표지, 미해결 독자, 자체 시험 목록, 정책 결정 19와 32.

## 수용 기준별 근거

1. legacy/ 아래도 같은 단계, 같은 이유로 실패한다. `no-folder-exception-format`(`LF required; CR byte found: legacy/old.rs`, `FAIL [format]`), `-layers`(`unexpected clippy configuration legacy/clippy.toml`, `FAIL [layers]`), `-scans`(`names: legacy/notes.md:1: banned term (fixture identifier)`, `wire: legacy/old.rs:1: wire field name "probe_field" ...`, `FAIL [scans]: 1 banned name(s), 1 wire field(s) outside hbs_wire`). 각 `-as-elsewhere`에서 폴더 이름을 뺀 실패 줄이 `attic/`과 같다. 변이 확인: `Get-TreeFiles`에 옛 거르기를 되살린 gate 사본으로 `case-folder-scans-legacy`를 돌리면 `[gate] PASS (core: ...)`가 나와 이 사례가 실패한다.
2. 작업공간 밖에 닿으면 거부된다. `layers-outside-package`(`path package old_plan (...\beside-package\old_plan) is not a workspace member; used by hbs_wire`), `sources-outside-path`와 `-full`(`[sources] #[path] names "../../../../beside-path/old.rs" (outside the repository)`), `compiled-outside-and-unscanned`(세 파일과 `FAIL [clippy]: 3 compiled file(s) outside the scanned sources`), 스캐너 표 `sources-1`, `-8`, `-10`의 `(outside the repository)`.
3. 빈 `stageEndCrates`. 저장소의 `names.json`이 `[]`이다. `full-stage-end-subset-marker-empty-list`가 두 회차 모두 ok다. 비어 있지 않은 목록의 기존 사례 `full-stage-end-subset-marker`, `-allowed-crate`, `full-stage-end-pass`도 그대로 통과한다.
4. 자체 시험 `[test-gate] PASS (289 passed, 0 failed)`. 이 worktree(main `78281db2`와 이 커밋)에서 `-Mode full -StageEnd`: `[gate] PASS (full, stage-end: ...)`. 표지: `NotSupportedYet found 0 time(s), 0 outside []`, `NotInThisStage found 0 time(s)`.
5. 핵심 gate PASS.

## 설계 결정과 이유

- 컴파일 원천 규칙을 일반화했다. legacy 규칙이 지키던 것은 "훑기가 읽지 않는 곳의 파일을 컴파일하지 않는다"이다. 이제 트리 안의 모든 파일이 훑기 대상이므로, 훑기가 덮지 않는 곳(저장소 밖, git이 무시하는 파일, `target\`)을 거부한다. 예외를 지우기만 하면 옛 코드가 트리 밖의 비 `.rs` 파일을 보지 않고 무시 파일을 넘겨서 보호를 잃는다. 새 규칙은 옛 것보다 엄격하다. 영향 확인: `D:\hbstudio\target\debug\deps`의 `hbs*.d` 1645개를 읽기만 해서 보았고 트리 밖·`target\` 아래·git 무시 파일은 0개였다. full gate도 작업공간 전체(dep-info 169개, 파일 4238개)에서 통과했다.
- `.rs` 규칙은 바꾸지 않았다.
- 트리 옆 경로 패키지로 옮겼다. 트리 안의 비회원 경로 패키지는 `layers-violations`(`vendor/ext`)가 이미 본다. 저장소 밖 예는 fixture 저장소의 형제 폴더이고 실행마다 `target\gate-selftest\`와 함께 다시 만들어진다.
- `leg<U+00AD>acy/` 줄을 뺐다(`legacy/` 접두어를 다루는 규칙이 없어 잡을 변이가 없다). 대신 정확한 `legacy/`를 다른 폴더와 비교하는 사례를 더했다.
- 비교 사례에 layers를 넣었다(clippy 설정 파일 검사도 `legacy/`를 건너뛰었기 때문).
- 목록 기제는 남겼다. fixture의 기본 목록 `[hbs_link]`도 그대로 두어 허용 기제의 시험을 유지하고 빈 목록 사례를 따로 더했다.

## gate 출력

```text
[gate] Compiled sources: 415 file(s) from 6 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 163 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

전체 gate(`-Mode full -StageEnd`, 커밋 b3e61e3f):

```text
[gate] Scans: 2622 files (2610 text, 12 binary and not read, 0 unreadable); 14 banned terms; 127 wire field names and 273 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] PASS (full, stage-end: inputs, toolchain, format, layers, scans, dependencies, clippy, tests)
```

자체 시험: `[test-gate] PASS (289 passed, 0 failed)`

## 계약과 다른 점, 남은 것

- 컴파일 원천 검사가 옛 것보다 엄격하다. 저장소 밖, git이 무시하는 곳, `target\` 아래의 데이터 파일(`include_str!`/`include_bytes!`)을 거부한다. 지금 작업공간에는 그런 읽기가 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

범위 밖 글이 아직 `legacy\` 예외를 지금 규칙처럼 적는다.

1. `tools/policy/wire-fields.txt` 4행, `tools/policy/wire-keys.txt` 8행의 주석.
2. `AGENTS.md` 51행.
3. `docs/architecture/quality-rules.md` 266행 NM-1.
4. `docs/process/workflow.md` 127행과 268행.
5. `docs/spec/glossary.md` 200행.
6. `fixtures/README.md` 23행.
7. `docs/spec/requirements.md` ACC-7.1의 상태 칸.
8. `docs/design/16-stages-3-to-7.md` 2050행의 `stageEndCrates` 글.

REPORT S7-T b3e61e3f7427ab412eb212e106d0723a725ab869 gate=PASS
