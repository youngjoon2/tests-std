# T080 r1 리뷰
- task: T080-gate-jobs | round: 1 | reviewed_commit: f3ac7744ddbe426c1b02040e0497efaf44c19920
- main_at_review: dc082770e7e89074570cd29e8fac019c967c9309 | merge_tree: 0bdecc87a99937d9499bf4c6f0d672638bdda654
- gate_on_merge: PASS(main의 gate와 후보 gate 둘 다) | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`) | 리뷰 깊이: 가벼운

## 수행한 검증

### 시작 조건과 시험 병합

- dev-b가 끝난 뒤 확인했다: 보고서 `status: done`, 보고한 커밋이 dev-b worktree의 HEAD와 같다, 작업 트리가 깨끗하다. `START T080 r1`을 보냈다.
- merge-base는 main dc08277이고 커밋은 하나다. main에 detached로 서서 `--no-ff`로 시험 병합했다. 충돌은 없었다.

### 바뀐 것

- `git diff dc08277 f3ac774`는 `tools/gate.ps1` 한 파일, 두 줄이다.
  - 347행: clippy의 `'-j', '4'` → `'-j', '2'`
  - 352행: test의 `'-j', '4'` → `'-j', '2'`
  - 그 밖의 인자, 단계, 판정은 그대로다. 병렬 수는 값 하나로 박혀 있다. 설정, 환경 변수, 인자가 새로 없다.
- 바이트로 확인했다: 비 ASCII 0, CR 0, 길이는 main의 것과 같은 19423바이트다(`AGENTS.md` 5절).
- 파일 안의 `'-j'`는 이 두 곳뿐이다. fmt, metadata, deny 호출에는 병렬 인자가 없다.

### 두 gate로 같은 병합을 검증

메모리 규칙대로 하나씩 돌렸다. 시작 전에 다른 cargo 빌드가 없었다(review-2의 빌드가 끝나기를 기다렸다). 여유 commit은 11.4 GiB였다. 둘 다 `-Tree` 리뷰 worktree, `-ChangeBase` dc08277이다.

| | main의 gate(`D:\hbstudio\tools\gate.ps1`) | 후보 gate(병합 트리의 `tools\gate.ps1`) |
|---|---|---|
| 판정 | PASS | PASS |
| `[gate]` 줄 | | 같다(임시 metadata 파일 이름만 다름) |
| 시험 결과 줄 | 103줄, 912 passed, 0 failed, 0 ignored | 같다 |
| 시험 이름과 결과 | 906개 | 이름과 결과가 모두 같다 |
| gate가 찍은 cargo 명령 | clippy·test에 `-j 4` | clippy·test에 `-j 2`. 나머지 글자는 같다 |
| 실행 중 프로세스의 명령줄(15초 표본) | clippy `-j 4`, test `-j 4` | test `-j 2`(clippy는 캐시가 따뜻해 표본에 잡히지 않음) |
| 시간 | 321.6초 | 214.1초 |

- 시간은 비교할 수 없다. 후보 gate는 첫 gate가 데운 빌드 캐시 위에서 돌았다. 보고서의 393.3초도 다른 맥락이다.
- main의 gate가 이 변경을 통과시킨 것은 경로 단계가 지시서의 보호 경로 허가(`tools/gate.ps1`)를 읽었기 때문이다(`Paths: 1 changed paths authorized`).

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 병렬 수 2, 그 값의 줄만 | 확인됨 | diff 두 줄. gate가 찍은 명령과 프로세스 명령줄의 `-j 2` |
| 2 바뀐 gate로 PASS | 확인됨 | 후보 gate PASS. main의 gate와 단계·시험이 같다. 바꾸기 전 시간은 보고서가 재지 않았다(메모리 때문이라는 이유가 적혀 있다) |
| 3 변경은 `tools/gate.ps1`뿐 | 확인됨 | 커밋 하나, 파일 하나 |

## 결함

없다.

## 지시서의 문제

없다.

## 확인하지 못한 것과 이유

- `-j 2`가 메모리 정점을 얼마나 낮추는지는 재지 않았다. 지시서가 요구하지 않았다. 다른 프로세스의 메모리를 재면 사용자의 프로그램까지 보게 된다.

## gate 출력

후보 gate의 끝부분:

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 1 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

시험 결과 줄의 합: 912 passed, 0 failed, 0 ignored(두 gate 같다).
