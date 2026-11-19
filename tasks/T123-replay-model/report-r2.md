# T123 r2 보고
- Instruction-Rev: 13
- task: T123-replay-model | round: 2 | status: done
- branch: task/T123-replay-model | commit: 6a93923eff31730c3e764da0553cea48279e3528 | gate: PASS

## 변경 요약

- 수정 전달이 지정한 기준 b1b5778c75a98c2892a19fb742404d3682c62bd1 위로 r1 커밋 하나를 rebase했다.
- rebase 전: fc2ee78eab42cc750b221fae663978ee07079eb5 (기준 32803c921052543bdce58764bc4d270884dce7e9).
- rebase 후: 6a93923eff31730c3e764da0553cea48279e3528. 이 커밋의 직접 부모가 지정된 새 기준이다.
- 충돌한 lib.rs와 접점 문서를 정리했다. T121의 모듈 선언·23절을 그대로 유지하고 T123 모듈 선언·24절을 더했다.
- 기능·시험 내용 변경 없음. rebase 때문에 별도로 고친 컴파일 오류나 시험 실패 없음.

## 수용 기준별 근거

- r1 수용 기준의 기능 근거는 report-r1.md와 같다. 새 기준 위에서 전체 gate를 다시 수행했다.
- 새 기준과의 diff는 원래 허용된 9개 파일뿐이다.
- service.rs, replay.rs, replay/types.rs, replay/prepare.rs, replay/tests.rs, fixtures/replay.rs, tests/replay_consumer.rs 총 7개 파일은 r1 커밋과 바이트 단위로 같다.
- 현재 lib.rs에서 T123의 `pub mod replay;` 한 줄을 빼면 새 기준의 lib.rs와 바이트 단위로 같다.
- 접점 문서는 새 기준의 전체 바이트를 그대로 prefix로 가진다. 덧붙인 부분은 r1의 T123 절에서 머리 번호 6곳(23, 23.1~23.5)을 24, 24.1~24.5로 바꾼 것과 정확히 같다.
- T123 구현·시험·fixture에는 고쳐야 할 이전 23절 참조가 없었다. report-r1.md의 접점 참조 5곳은 24절로 갱신하고, r1 당시 번호와 검증 기록을 보존했다는 주석을 더했다.
- 매니페스트·lock·기존 문서 절·T121 구현은 수정하지 않았다.

## 설계 결정과 이유

이번 회차에는 새 설계 결정이 없다. `git rebase --onto <새 기준> <r1 기준> task/T123-replay-model`으로 작업 커밋 하나만 옮겼다.

충돌 해소:
1. crates/hbs_project/src/lib.rs: 새 기준의 바이트를 기준으로 T121의 proposal_review 선언을 유지하고 그 뒤에 replay 선언을 추가했다.
2. docs/interfaces/hbs_project.md: 새 기준의 23절까지 전부 보존하고 r1에서 추가한 T123 절만 추출해 번호를 24절로 바꿔 덧붙였다. 기존 절 내용이나 줄바꿈을 다시 쓰지 않았다.

## 검증 수와 시간

- 최종 gate: PASS, 419.20초.
- 전체 cargo test 결과 합산: 1630 passed / 0 failed / 0 ignored.
- T123 공개 소비자 시험 11개: 0.30초. T123 내부 시험 6개도 모두 통과했다(hbs_project 단위 시험 281개, 6.72초 묶음에 포함).
- 검증 명령은 수정 전달대로 새 기준의 `-ChangeBase`를 명시했다.

```text
. .\ops\env.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T123-replay-model\brief.md -ChangeBase b1b5778c75a98c2892a19fb742404d3682c62bd1
```

## gate 출력

마지막 요약부를 그대로 옮긴다. 실패 부분은 없다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-ffb838b6ed3e4ff99c7e1cd5b034abfb.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 9 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

T123 접점은 `docs/interfaces/hbs_project.md` **24절**이다. T121 접점은 기존 **23절**로 남는다. 공유 fixture와 공개 API는 r1 그대로다.

## 지시서와 다른 점, 남은 것

없음. 기능 수정·새 시험 추가·범위 밖 변경을 하지 않았다. r1 보고서의 역사적 커밋·gate 결과는 유지하고 접점 참조 번호만 현재 번호로 맞췄다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성과 lock 변경 없음. 외부 코드를 가져오지 않았다.

## "연동 미검증"으로 둔 가정

r1과 같다. 새 가정이나 실제 연동 확인은 없다.

## 매니저에게 요청

수정 전달대로 rebase된 r2 커밋을 전체 리뷰하면 된다. 추가 변경 요청 없음.

## 사용자 지시

> [dev-a] T123 r2: D:\hbstudio-wt\coord\tasks\T123-replay-model\fix-r2.md를 읽고 수행

