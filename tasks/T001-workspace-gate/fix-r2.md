# T001 r2 수정 전달
- task: T001-workspace-gate | round: 2 | based_on: review-r1.md
- rebase: 필요 없음

r1의 판정은 "수정 필요"다. 리뷰어가 main@3ba94e2 위의 시험 병합에서 gate를 다시 돌렸고(PASS), 수용 기준 1, 2, 4, 5, 6과 3번의 나머지 항목은 확인됐다. 아래 결함은 리뷰 파일의 문장 그대로다. 고치는 방법은 네가 정한다. 결함이 사실이 아니라고 판단하면 근거를 보고서에 적어 이의를 제기한다(`AGENTS.md` 7절).

## 반드시 고칠 결함

### F1 [주요] (병합을 막는다)

> F1 [주요] deny.toml:22-25 (`[licenses.private]` `ignore = true`). 어긴 요구: 수용 기준 3의 넷째 항목("허용 목록에 없는 라이선스의 의존 추가"에서 gate 실패), 목표 3, dependencies.md 5장(GPL 계열 0건, 표기 없음은 목록 밖), quality-rules.md LC-1.
>
> 실패 방식: 워크스페이스 멤버가 아닌 의존이라도 `publish = false`이면 라이선스 검사에서 빠진다. 재현 입력: `target/review-probe/ext/Cargo.toml` = `[package] name = "probe_ext" / version = "0.0.0" / edition = "2024" / license = "GPL-3.0-only" / publish = false` + 빈 `[workspace]`, 내용 없는 `src/lib.rs`. 루트 `[workspace]`에 `exclude = ["target/review-probe"]`. `crates/hbs_rpc/Cargo.toml`에 `[dependencies] probe_ext = { path = "../../target/review-probe/ext" }`. `cargo generate-lockfile --offline` 뒤 gate를 돌린다. 관찰: dependencies 단계가 `licenses ok, sources ok`, 전체 `[gate] PASS`, exit 0. 기대: `FAIL [dependencies]`와 GPL-3.0-only 거부. 같은 입력에서 정책 사본의 `ignore = true`만 `false`로 바꾸면 GPL-3.0-only가 `error[rejected]`로 거부된다. 그래서 제외가 이 설정에서 온다는 것을 확인했다.
>
> 영향: 허용된 git 출처에서 오는 크레이트는 `publish = false`인 경우가 많다. T002 커밋 37f71b7의 `spikes\gpui`에서 `cargo metadata --format-version 1 --locked --offline --filter-platform x86_64-pc-windows-msvc`로 보면 git 출처 패키지 15개 가운데 13개가 `publish = false`다(collections, derive_refineable, gpui_macros, gpui_platform, gpui_shared_string, gpui_util, gpui_windows, http_client, refineable, scheduler, sum_tree, ztracing, ztracing_macro. 지금은 모두 Apache-2.0). 이 정책이 그대로면 gpui가 들어오는 순간 이 크레이트들의 라이선스는 검사되지 않는다. 같은 출처의 `publish = false` 크레이트가 허용 밖 라이선스여도 gate는 `licenses ok`로 통과시킨다.
>
> 보고서와 어긋나는 점: 보고서는 외부 path 의존은 제외되지 않는다고 했고, GPL 시험으로 그 구분을 확인했다고 적었다. 그 시험의 fixture(tools/test-gate.ps1:89-99 `Set-ExternalLicense`)에는 `publish` 키가 없어서 이 경우를 시험하지 않았다.

리뷰 파일의 시험 표에 있는 같은 대조 시험의 관찰도 그대로 옮긴다: 정책 사본에서 `ignore = true`만 `false`로 바꾼 실행에서는 "워크스페이스 멤버 7개도 unlicensed로 나옴".

### F2 [경미]

> F2 [경미] tools/gate.ps1:188-212. 어긴 요구: 수용 기준 4("실패한 단계를 말한다").
>
> 실패 방식: 지시서 해석 오류와 -Tree 확인 오류가 `Start-Stage 'toolchain'`(188줄) 뒤에 나와서 `[toolchain]` 단계 실패로 표시된다. 재현: "이번에 허용하는 보호 경로" 절을 비운 지시서 사본을 -Brief로 주면 `[gate] FAIL [toolchain]: Brief section '이번에 허용하는 보호 경로' has no entries; use an explicit none entry.`가 나온다. -Brief를 빠뜨리면 `[inputs]`로 나온다. 툴체인은 정상인데 단계 이름은 toolchain이다. 메시지 본문으로 원인은 알 수 있고, 보고서 단계표가 "toolchain/입력"을 한 단계로 적었으므로 경미로 둔다.

경미한 결함은 병합을 막지 않는다. 같은 파일을 여는 회차이므로 이번에 함께 고친다.

## 기각하거나 보류한 것과 이유

- 기각한 결함: 없음.
- 리뷰어가 결함이 아닌 관찰로 적은 것은 이번 회차에서 손대지 않는다. 지시서가 gate에 요구하지 않은 것이라 후속 작업으로 따로 다룬다.
  - 이유 없는 `#[allow(...)]`가 붙은 제품 코드가 통과하는 것
  - `clippy.toml`과 `rustfmt.toml`이 보호 경로가 아닌 것
  - gpui 계열 의존이 같은 커밋인지를 기계로 검사하지 않는 것
  - 외부 의존이 아직 없어 확인하지 못한 출처 검사의 실제 동작

## 범위

- 위 결함 F1, F2만. 그 밖의 변경은 하지 않는다.
- 수정 가능 경로와 허용된 보호 경로는 지시서(`D:\hbstudio-wt\coord\tasks\T001-workspace-gate\brief.md`)와 같다.
- 브랜치는 r1과 같은 `task/T001-workspace-gate`다. 보고한 커밋 `2ead586b308f7e817835ffc2bca3c33e8c28d18b` 위에 새 커밋으로 쌓는다. 그 커밋을 다시 쓰지 않는다.
- r1에서 확인된 수용 기준은 계속 통과해야 한다.

## 작업 트리의 상태 (T003 직후에 이 회차를 한다)

- worktree는 지금 `task/T003-acp-spike`에 있다. T003이 무시 처리한 파일이 남아 있다: `spikes/acp/downloads/`, `spikes/acp/runs/`, `spikes/acp/local-*.json`. 그 무시 규칙은 T003 브랜치의 `spikes/acp/.gitignore`에만 있다. 그래서 `task/T001-workspace-gate`로 옮기면 이 파일들이 untracked로 보이고, gate의 경로 검사와 "턴을 끝낼 때 깨끗한 작업 트리"에 걸린다.
- 이 파일들을 T001의 변경에 넣지 않는다. 이 파일들 때문에 T001의 `.gitignore`, gate, 정책 파일을 고치지 않는다. 작업 트리에서 어떻게 치울지는 네가 정한다.
- `downloads` 안에는 사용자의 기존 Codex 설치를 가리키는 junction이 있다(T003 보고서 1절). 치우는 과정에서 junction의 대상, 곧 사용자의 기존 설치에 있는 파일이 지워지거나 바뀌면 안 된다. 치운 뒤 그 설치가 그대로인지 확인한 방법을 보고서에 적는다.
- worktree 밖으로 옮기지 않는다. T003 브랜치의 커밋은 건드리지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T001-workspace-gate\report-r2.md (형식은 r1과 같다)
- F1은 리뷰어의 재현 입력과 같은 경우에서 gate가 실패하는 것을 출력으로 보인다. r1 보고서의 서술("외부 path 의존은 제외하지 않는다. GPL 시험으로 이 구분을 확인했다")을 r2 보고서에서 바로잡는다.
- 창의 마지막 줄: `REPORT T001 r2 <커밋> gate=PASS|FAIL`
