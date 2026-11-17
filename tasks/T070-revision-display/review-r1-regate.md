# T070 r1 재게이트
- task: T070-revision-display | round: 1 | reviewed_commit: 720177102d3470b013c74fbf928515b15339464e
- main_at_review: 70e5b204506611681028ea4651c85d42ae01bfc9 | merge_tree: b40c6504f943b2ed36285a015724d2758ec8ed83
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)

결함과 관찰은 review-r1.md 그대로다(결함 없음).

## 수행한 것

- 시작 전 여유 commit은 13.2 GiB였다(8 GiB 이상). review worktree가 깨끗한 것을 확인했다.
- `switch --detach 70e5b20`, `merge --no-ff --no-edit 7201771`를 했다. 충돌은 없다. 시험 병합 커밋은 `d31ad9067cebedc33795697ef0ed3526ebdd4ec8`이다. main 위에 더해진 것은 T070의 4개 경로(+117 −1)뿐이다.
- c357492 → 70e5b20 사이에 바뀐 것은 문서 커밋 하나다(`70e5b20`).
  - `AGENTS.md`(Instruction-Rev 11)
  - ADR 0013·0014와 ADR 목록
  - 제안 P9·P10과 제안 목록
  - `quality-rules.md`, `roadmap.md`, `glossary.md`, `requirements.md`, `ux.md`
  - T070이 바꾼 `crates/hbs_doc`와 `docs/interfaces/`의 두 문서와는 겹치지 않는다.
- gate는 이 main의 사본으로 돌렸다.
  - 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`을 먼저 돌렸고 `hbstudio env OK`(1.98.1, msvc)가 나왔다.
  - 지시서는 `brief.md`, `-ChangeBase`는 70e5b20이다. 실행 맥락은 PowerShell 직접 실행이다.
  - clippy와 시험의 명령 줄에 `-j 4`가 있다.
  - 결과: PASS, exit 0. 워크스페이스 모듈 15개, Paths 4개 승인, 통과한 시험 792개(c357492 위와 같음)다. 시간은 18:24:54~18:27:12(139초)이고, 그동안 여유 commit의 최솟값은 7.4 GiB였다.
- 끝난 뒤 실행 파일이 이 worktree 아래인 프로세스는 0개였다. 0xC0000409는 없었다.

## gate 출력의 요약 줄

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review-2 -Brief D:\hbstudio-wt\coord\tasks\T070-revision-display\brief.md -ChangeBase 70e5b204506611681028ea4651c85d42ae01bfc9`다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
> cargo clippy --workspace --all-targets --all-features --locked -j 4 --target-dir D:\hbstudio-wt\review-2\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
> cargo test --workspace --all-features --locked -j 4 --target-dir D:\hbstudio-wt\review-2\target
[gate] Architecture: 15 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Paths: 4 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
