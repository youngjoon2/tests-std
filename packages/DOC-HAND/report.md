# DOC-HAND 보고
- rev: 18 | package: DOC-HAND | status: done
- branch: pkg/DOC-HAND | commit: 55db4ea73ecd3ca490ef7f012b3fc368560a77ba | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(rev는 이 꾸러미가 읽은 판이다. 이 꾸러미가 `AGENTS.md`를 19로 올렸다.)

## 변경 요약

커밋은 하나이고 바꾼 파일은 16개다(새 파일 둘). 기준은 `scope.txt`의 `base` `72ad54dc`(물결 1을 병합한 main)이고, 새 문서 머리의 기준 줄도 그 커밋이다. 작업 트리는 깨끗하다.

- **새 파일 `docs/architecture/code-map/README.md`(코드 지도의 색인).**
  - 1절 뿌리 폴더와 파일: 트리의 뿌리 항목 21개와 커밋하지 않는 `target/`. 항목마다 고치는 이와 자세한 곳을 적었다.
  - 2절 크레이트 51개의 표: 계층, 책임, 실행 파일과 견본, 지도 절, 계약 문서.
  - 3절 기능에서 코드로: 영역 열다섯, 59행. `FS-…` 132개를 모두 덮는다.
  - 4절 고치는 법: 공통 사항과 변경 열하나(새 패널, 셸 명령과 키, 화면 문구, 키트 부품, `hbs` 하위 명령, 장비 타입과 동작, 전송 필드, 상태 낱말, AI 조작 동작, 새 크레이트, 설정). 변경마다 손댈 자리, 지킬 규칙, 꾸러미, 시험, 예 커밋이 있다.
- **새 파일 `docs/process/handover.md`(이어받기 안내).**
  - 1절 역할마다 읽는 차례. 역할 규칙은 되풀이하지 않고 `AGENTS.md` 0절과 `CLAUDE.md`로 가리킨다.
  - 2절 main `72ad54d`의 상태:
    - 끝난 일과 커밋, 근거: 단계 0~7, 전체 검토와 수정 물결, cmd 준비, 블랙박스 검증, AI 조작과 후속, 문서 정리.
    - 검증 수준의 나눔: 수용 항목 90개.
  - 3절 열린 일: 소유자 확인, 실장비, 소유자의 결정, 경미한 후속 후보. 후속 후보는 항목마다 상태와 근거가 있다. 실시간 원천을 가리키고, 이 목록이 기준 커밋의 사진이라고 밝혔다.
  - 4절 처음 할 명령, 꾸러미 흐름(절 링크), 하지 않는 것(3·4절 링크).
- **연결.**
  - `docs/README.md`·`docs/README.ko.md`: 시작 표의 기여자·에이전트 줄, 폴더 표, `spec/`·`architecture/`·`process/` 표.
  - 뿌리 `README.md`·`README.ko.md`: 문서 표에 세 줄.
  - `overview.md` 6절.
  - `AGENTS.md` 13절과 `Instruction-Rev: 19`.
  - `lead.md` 2절에 한 줄.
- **목표 5.**
  - 시험 명령:
    - `AGENTS.md` 6절, `lead.md` 6절, `setup.md` 6절, `tools/README.md` Commands를 `--all-features`가 붙은 꼴로 고쳤다. 시험과 `clippy --all-targets` 둘 다다.
    - 그것을 요구하는 크레이트 열일곱을 코드에서 찾아 `tools/README.md`와 `AGENTS.md`에 적었다.
    - 기능 없이 말없이 빠지는 `fixtures` 시험도 적었다: `hbs_runs`, `hbs_view_bench`의 `approval`, `hbs_link`의 적합성 두 무리.
  - `hbstudio`의 계층:
    - `AGENTS.md` 5절 표와 `overview.md` 2절 표에서 UI 줄에서 빼고 "실행 파일: 앱 창(gpui를 씀)" 줄로 옮겼다.
    - `AGENTS.md` 5절 규칙 2에 "(조립 `hbstudio`도 쓴다. `layers.json`의 `layer: exe`, `gpui: all`)"을 붙였다.
  - 의존 규칙의 수: `tools/README.md` Layer policy 첫 줄과 `layers.json`의 `about` 첫 줄을 "seven"에서 "eight"로 고쳤다. `layers.json`의 다른 값은 그대로다.
- **물결 1 문서의 맞춤.** 링크와 어긋난 사실만 고쳤다: `functional-spec.md` 11곳, `runtime.md` 7곳, `app.md` 6곳, `io.md` 5곳. 목록은 수용 기준 5에 있다.
- **목차의 낡은 사실 하나.** `docs/README.md`·`.ko.md`의 결정 기록 범위를 "0016~0045"에서 "0016~0046"으로 고쳤다(`docs/adr/0046-square-corners.md`가 있다). 범위 안의 파일이지만 요구받지 않은 변경이라 따로 적는다.

## 수용 기준별 근거

1. **코드 지도의 색인.**
   - 넷은 1~4절이다.
   - 크레이트 표: 스크립트로 2절 표의 첫 칸과 뿌리 `Cargo.toml`의 `members`를 견줬다. 51 대 51이고 차집합이 없다.
   - 3절은 기능 사양서의 `#### FS-…` 머리 132개를 모두 덮는다. `~` 범위를 풀어 견줬고 빠짐과 남음이 0이다.
   - 고치는 법 열하나의 예 커밋:
     - 새 패널: `25df6b5` S3-C0. 등록의 참고로 `c56bf87` S2-G10.
     - 셸 명령과 키: `877cc8d` S3-CGa. 참고 `7f231b8` FX-NEWPRJ.
     - 화면 문구: `eb0c404` S7-LANG2
     - 키트 부품: `f2c5b15` AIC-TGL
     - `hbs` 하위 명령: `e569cb8` FX-CLI2
     - 장비 타입과 동작: `034b6ed` FX-STD7
     - 전송 필드: `1767816` FX-SAFE. 참고 `e85ff8f`.
     - 상태 낱말: `70a41fb` AIC-V
     - AI 조작 동작: `45b9cc5` AIC-F. 참고 `e50fbff`.
     - 새 크레이트: `e50fbff` AIC-C
     - 설정: `66d90f1` AIC-S
   - 위 커밋이 모두 `git log --first-parent --format=%h 72ad54dc`에 있는 것을 스크립트로 확인했다.
   - 커밋마다 `git diff --name-only <h>^1 <h>`로 글에 적은 경로를 건드렸는지 하나씩 확인했다. 58개 경로가 모두 맞았다.
2. **이어받기 안내.**
   - 넷은 1~4절이다.
   - 경미한 후속 후보는 보드와 지시의 목록 21항목 모두에 상태와 근거가 있다. 대화 닫기의 넷은 네 행으로 나눴다.
     - AI 조작과 문서 정리 뒤: 11행 모두 열림.
     - 전체 검토 뒤: 10행 모두 열림. 다만 값 없는 읽기의 원인 낱말은 문장 몫만 `0e972f4`가 닫았다.
     - 범용성 검토 뒤: 3행 모두 닫힘(`a124294`, `9d7558b`와 `e83a306`, `63d7d9b`). 남은 몫을 함께 적었다.
   - 판정 파일 「DOC-SET 물결 1」에서 "뒤"로 둔 항목도 표 하나로 더했다. 모두 열림이다.
   - 확인 방법:
     - 판정 파일과 꾸러미 보고에서 출처를 찾았다.
     - 기준 트리의 코드와 문서를 읽었다.
     - 닫은 커밋은 `git log --first-parent -S<철자>`와 `-- <경로>`로 찾았다.
     - 닫힘 셋은 직접 다시 보았다: `trust_shown`, `korean_member_alone`과 `SHOWN_NAMES`, 두 `Display`의 영어 글.
3. **연결과 짝.**
   - 목표 3의 일곱 자리를 모두 고쳤다. `Instruction-Rev`는 19다.
   - 두 언어 짝에는 같은 줄을 같은 자리에 더했다. `docs/README` 두 파일은 124줄과 링크 114개가 같다. 뿌리 README 두 파일은 312줄이고 문서 표에 같은 세 줄이 있으며 링크는 37개다.
   - 목표 5의 셋을 고쳤다. 고친 시험 명령 `.\tools\cargo.ps1 test -p hbs_text --all-features`를 돌린 출력의 끝이다(종료 0).

   ```text
      Compiling hbs_text v0.1.0 (D:\hbstudio-wt\n2\crates\hbs_text)
       Finished `test` profile [unoptimized + debuginfo] target(s) in 9.60s
        Running unittests src\lib.rs (target\debug\deps\hbs_text-7cc0d2baf7266e48.exe)
   test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
        Running tests\hbs_text.rs (target\debug\deps\hbs_text-52b3fe09d8af4bf2.exe)
   test result: ok. 99 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.08s
      Doc-tests hbs_text
   test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
   exit=0
   ```

   - 고치기 전의 두 꼴 `.\tools\cargo.ps1 test -p hbs_text`와 `.\tools\cargo.ps1 clippy -p hbs_text --all-targets '--' -D warnings`는 같은 오류로 종료 101이었다. 오류는 `error: the hbs_text tests build their documents with hbs_text::fixtures: run cargo with --all-features`(`crates\hbs_text\tests\hbs_text.rs:8`)다. 그래서 clippy 예에도 `--all-features`를 붙였다.
4. **링크.** 세션 scratchpad의 스크립트 `DOC-HAND\linkcheck.py`(커밋하지 않음)로 16개 파일을 보았다.
   - 본 파일:
     - 새 문서 둘
     - 물결 1의 다섯
     - 고친 목차와 문서 아홉: `docs/README.md`, `docs/README.ko.md`, `README.md`, `README.ko.md`, `overview.md`, `AGENTS.md`, `lead.md`, `setup.md`, `tools/README.md`
   - 방법:
     - 펜스 블록과 코드 스팬을 빼고 인라인 링크와 참조 정의를 모은다.
     - 상대 링크의 대상이 저장소 안에 있고 `target/` 밖에 있는지 본다.
     - `#` 앵커는 대상 Markdown의 머리를 GitHub 규칙으로 바꾼 목록에서 찾는다. 규칙은 이렇다: 그린 글을 소문자로 바꾸고, 글자·숫자·결합 표시·공백·`-`·`_` 밖의 문자를 지우고, 공백을 `-`로 바꾸고, 겹치면 `-1`을 붙인다.
     - 규칙이 맞는지는 이 꾸러미의 변경 전에 돌려 확인했다. 주도 세션이 센 것과 같은 결과가 나왔다: 다섯 문서의 링크 1531개, 깨진 것은 `code-map/README.md`로 가는 넷.
   - 결과: 상대 링크 2394개, 깨진 것 0. 바깥 URL 4개(뿌리 README)는 검사하지 않았다. 예외는 없다.
5. **물결 1 문서 사이의 어긋남.**
   - 세 갈래로 찾았다.
     - 실행 구조와 세 지도. 읽기 전용 보조 에이전트가 끝까지 읽고 견줬다.
     - 기능 사양서와 나머지 네 문서. 보조 에이전트가 같은 식으로 견줬다.
     - 내가 쓴 색인과 다섯 문서.
   - 어긋남마다 코드를 열어 맞는 쪽을 정했다.

   **고친 것:**
   - `functional-spec.md`
     - "벤치 시계"를 엔진 시계 `engine`으로 고쳤다(`hbs_engine` `src/target.rs`).
     - 겹침 층이 떠 있을 때 동작하는 키: 팔레트 키와 `ctrl-p`가 자기 층을 닫는다(`shell_palette.rs`, `shell_finder.rs`).
     - 글꼴 범위 상수의 자리는 `hbs_workspace` `settings.rs`다.
     - 팩 폴더 입력은 절대 경로만 받는다(`hbs_view_packs` `manager.rs`, `hbs_files` `executable_pack.rs`).
     - 화면의 허가 목록, 두 곳: 벤치 패널은 이 앱 실행에서 발급한 허가만 보인다(`hbs_view_bench` `lib.rs`).
     - 앱이 엔진을 띄우는 때, 두 곳: 세션이 없을 때만 띄운다(`hbs_view_run` `launch.rs`).
     - 벤치 패널의 단추는 열하나다(`BenchAction::items`).
     - `hbstudio.bench.approval`은 셸 대화상자 id다.
     - 팩 프로그램 규칙의 범위: 에이전트는 `InheritAndOverride`이고 작업 폴더는 `edits\`다.
     - 0절의 "기준 트리에는 아직 없다"를 지웠다(링크).
   - `runtime.md`
     - 첫 문단의 "링크가 아직 닿지 않을 수 있다"를 지우고 색인 링크를 걸었다.
     - 6.4절 시험 명령에 `--all-features`를 붙였다.
     - 실행 시작, 두 곳: 제품 경로는 `Runs::start_with`다(`launch.rs`).
     - 중단점을 쥐는 곳은 `documents.rs`다.
     - 기록의 시계는 `RunConfig::clock`이 정한다. 연습 세션도 `engine`이다.
     - 프로세스를 띄우는 코드: 시험에서는 `hbs_testkit` 감독기도 띄운다.
   - `app.md`
     - 지식·조작 서버를 띄우는 것은 에이전트다(두 곳).
     - 뷰는 `hbs_plan`·`hbs_script`·`hbs_debug`에 의존할 수 있다(두 곳, `layers.json`의 `@pure_data`).
     - `hbs_runs`가 읽는 fixture 폴더는 `s1`, `s2`, `s3`, `s5`, `s7`, `s9`, `s10`이다.
   - `io.md`
     - `hbs_station`의 IO 의존은 `hbs_engine_client`뿐이다(`Cargo.toml`).
     - 두 MCP 서버는 `serve_stdio`를 쓰지 않는다(두 곳).
     - std를 고칠 때 함께 바뀌는 손 다이제스트는 `fixtures/s7/csv/std.digests`다. `fixtures/s2/digests/std.txt`는 얼린 0.3.0의 것이다(해시로 확인).
     - 전송 이름 목록을 채우는 쪽을 `lead.md` 4절과 맞췄다.

   **고치지 않은 것:**
   - 기능 사양서 3.1 표의 `engine`, `pack enable`, `probe`, `safe` 행에 입구 파일 `crates/hbs_cli/src/stage_three.rs`가 없다. 표가 적은 파일은 그 아래의 구현이라 틀린 사실이 아니라 빠짐이다.
   - 표현만 다른 것: 어댑터 스레드의 자리(`service.rs`와 `workers.rs`), `hbs_rpc` 스레드의 파일, 심장박동 타이머(전경 작업이 백그라운드 타이머를 기다린다). 코드상 둘 다 맞다.
   - `runtime.md` 4.1절의 "탐색"이 무엇을 가리키는지는 글만으로 정할 수 없어 두었다.
   - 규범(계약, 설계, 요구)과 지도가 다른 곳은 공통 판단 3에 따라 고치지 않았다. 아래 "리드에게 요청"에 적었다.
6. **핵심 gate PASS.** 출력은 아래에 있다. 커밋한 트리와 같은 내용에서 돌렸고, 그 뒤에 고친 것은 없다. 커밋 뒤 작업 트리는 깨끗하다.

## 설계 결정과 이유

- **색인은 지도의 지도다.**
  - 규범과 지도를 되풀이하지 않고 절로 링크했다.
  - 크레이트 표의 책임은 설계 11장의 줄을 줄여 썼다.
  - 다만 `hbs_ui` 줄에는 키트에 없는 부품 이름(물결 1이 보고한 것)을 쓰지 않았다. 지도의 「키트의 부품」 표에 있는 것만 적었다.
- **기능에서 코드로.**
  - 기능 사양서의 영역과 ID를 그대로 써서 두 문서가 같은 ID로 이어진다.
  - 초안은 읽기 전용 보조 에이전트가 지도와 코드에서 지었다. 파일 161개가 `git ls-files`에 있는지, 파일마다 머리 주석이나 핵심 식별자로 그 일을 하는지 확인했다.
  - 나는 FS 덮음, 링크, 코드 스팬을 스크립트로 다시 보았다.
- **고치는 법의 예.** 수백 파일짜리 단계 병합보다 그 일만 한 꾸러미 병합을 골랐다. 두 걸음인 변경(새 패널은 크레이트 들이기와 등록)에는 참고 커밋을 하나 더 적었다.
- **이어받기 안내의 상태.**
  - 단계마다 날짜 대신 커밋을 적었다. 보드와 git의 날짜가 하루 다른 곳이 있다.
  - 검증 수준은 수용 체크리스트의 상태 칸을 스크립트로 나눈 그대로다: 자동 75, 소유자 확인 1, 소유자 확인 필요 9, 실장비 미검증 1, 자동 몫만 2, 그 밖 2.
  - 자동 75 가운데 실물 몫을 따로 남긴 9개는 이름으로 적었다.
- **경미한 후속 후보.**
  - 21항목은 보조 에이전트 셋이 출처를 찾아 확인했다. 닫힘 셋과 남은 몫 둘은 내가 코드에서 다시 보았다.
  - 물결 1의 "뒤" 항목은 열림으로 적었다. 근거: 기준 트리는 그 판정의 트리(`20eff48`)에 문서 다섯만 더한 것이라(`git diff --stat 20eff48 72ad54dc`) 코드의 사실이 같다.
- **시험 명령의 크레이트 수.** 지시는 열여섯이라 적었지만 코드의 `compile_error!`는 열일곱이다(`crates/hbstudio/tests/hbstudio.rs`도 있다). 코드대로 적었다.
- **`AGENTS.md` 5절 규칙 2.** 표에서 `hbstudio`를 실행 파일 줄로 옮기면 "gpui는 모델과 UI에만"과 표가 엇갈려 보인다. 그래서 정책의 사실을 괄호로 붙였다. `overview.md`의 DR-2와 설계 11장의 규칙 2는 설계의 글이라 고치지 않았다(요청 3).
- **확인 스크립트.** 모두 세션 scratchpad의 `DOC-HAND\` 아래에만 두고 커밋하지 않았다.
  - `linkcheck.py`: 링크와 앵커.
  - `tokcheck.py`: 코드 스팬. 경로는 추적 파일이나 폴더인지, 7자리 이상의 16진은 first-parent 커밋인지, 그 밖은 낱말마다 트리의 글에 있는지 본다.
  - `crates_table.py`, `crates_md.py`: 크레이트 표의 자료.
  - `acc.py`: 수용 상태의 나눔.
- **`tokcheck.py`의 결과.**
  - 새 두 문서의 코드 스팬 666종 가운데 못 찾은 것은 25개이고 모두 뜻한 것이다:
    - 커밋하지 않는 `target\…` 폴더 일곱
    - 저장소 밖 조율 가지의 경로 셋(`D:\hbstudio-wt\coord`, `packages/FR/…` 둘)
    - 자리표시 꼴(`<이름>`, `<타입>`, `s<n>`, `*`) 열
    - 없앤 폴더 `legacy\`
    - 트리에 없다고 적은 `evidence_file`
    - 커밋 해시가 든 명령 하나
  - 기존 문서에 더한 줄의 코드 스팬 195종도 같은 검사로 보았다. 못 찾은 5개는 새 파일 경로 둘, `session/new`, `edits\`, 자리표시 꼴이다.

## gate 출력

```text
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\DOC-HAND\scope.txt base=72ad54dc359b943dd1f20426fa46497c5d8f423b; 16 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 16 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 51 workspace crate(s) checked against the policy; API rules applied to 51 crate(s); fixture paths checked in 843 file(s) outside tests/ and src/fixtures/
[gate] Compile-time reads: 1542 include_str!/include_bytes! call(s) in 43 crate(s); 2 unresolved (the source does not name the file)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:14: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] Unresolved read: hbs_bench: crates/hbs_bench/src/fixtures/descriptor_corpus.rs:19: include_str! inside a macro_rules! body (rustc takes the path relative to the file that invokes the macro)
[gate] START scans
[gate] Scans: 3309 files (3297 text, 12 binary and not read, 0 unreadable); 14 banned terms; 199 wire field names and 291 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 0 time(s)
[gate] Subset marker NotSupportedYet found 0 time(s), 0 outside [] (refused at stage end)
[gate] Proof pack demo: 863 text file(s) read in [crates/*/src/**, packs/**, fixtures/s2/packs/std/**, templates/**, conformance/**] outside [crates/*/src/fixtures/**]; 46 name(s) in test code allowed, 0 line(s) refused
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files []; crate entries []; readers of changed files []; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 16 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 422 file(s) from 6 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 167 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계약 문서, 설계, 결정 기록, 요구는 고치지 않았다. DOC-ALIGN의 범위다.
- 이어받기 안내의 2·3절은 `72ad54d`의 사진이다. DOC-ALIGN과 이 꾸러미가 병합된 뒤의 원천은 보드다.
- 확인하지 못한 것:
  - GitHub에서 새 표가 그려지는 모양. 소유자 확인 필요다. 그림은 넣지 않았다.
  - 고치는 법의 "시험이 이것을 잡는다"는 소스와 문서를 읽고 쓴 것이다. `hbs_text` 밖의 시험은 이 꾸러미에서 돌리지 않았다. gate는 `hbs_bench`만 골랐다.
  - 예 꾸러미가 계약 변경이었는지 기능이었는지는 조율 가지에 있는 그 꾸러미의 `brief.md`를 읽지 않고 정했다. 근거는 트리의 문서 규칙과 계약 문서의 글이다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **범위 밖의 시험 명령 예.** `tools/cargo.ps1` 4~6행과 `tools/cargo.cmd` 5~6행의 머리 주석이 `test -p hbs_text`와 `clippy -p hbs_text --all-targets`를 기능 없이 적는다. 둘 다 실제로 멈춘다. 이 꾸러미의 `protected` 줄에 없는 파일이다.
2. **뿌리 README의 clippy 예.** `README.md`·`README.ko.md` 256행의 `.\tools\cargo.ps1 clippy -p hbs_text --all-targets '--' -D warnings`도 같은 `compile_error!`로 멈춘다(돌려서 확인했다). 판단 4가 문서 절 밖을 바꾸지 말라고 해서 두었다.
3. **DR-2와 설계 11장 규칙 2.**
   - 규범의 글: "gpui는 모델과 UI 크레이트에만 나온다".
   - 정책의 사실: `tools/policy/layers.json`의 `hbstudio`는 `layer: exe`, `gpui: all`이다. 설계 11장의 표도 `hbstudio`를 실행 파일 줄에 둔다.
   - 두 표만 고쳤고 규칙의 글은 두었다.
4. **낡은 상태 칸.**
   - 보드 2행의 "범용성 검토 뒤" 후속 후보 셋은 이미 닫혔다(`a124294`, `9d7558b`와 `e83a306`, `63d7d9b`).
   - `requirements.md` ACC-7.5 상태 칸의 "남은 경미: 팩 관리자의 허용 기록 문제 줄이 다음 레지스트리 사건까지 예전 언어"도 `a124294`가 닫았다.
5. **새로 본 경미한 사실.** 고치지 않았다.
   - `crates/hbstudio/tests/surface/one_language.rs`의 예외 표에서 `hbs_workspace/src/registry.rs`의 `e.to_string()` 줄은 이유를 "the operating system's I/O error"로 든다. 그러나 그 자리(`registry.rs` 787행)의 값은 `hbs_files::InputLimitExceeded`다.
   - 그 영어 `Display`가 작업공간의 문제 글(`InputError::Read`의 `detail`)에 들어간다. 화면까지는 따라가지 않았다.
   - `WireError`의 두 언어 글은 판정 파일 9절의 보류(FX-UI2d 요청 3)로 아직 열려 있다.
6. **시험 대상 수의 다름.** 지시와 판정 파일은 `compile_error!`로 멈추는 크레이트를 열여섯이라 적었다. 코드는 열일곱이다(`hbstudio` 포함). 문서는 코드대로 적었다.

REPORT DOC-HAND 55db4ea73ecd3ca490ef7f012b3fc368560a77ba gate=PASS
