# T098 r1 보고
- Instruction-Rev: 13
- task: T098-rowlink | round: 1 | status: blocked
- branch: task/T098-rowlink | commit: 71fa5c889d23bab0664702edeab455b756d1daeb | gate: PASS

## 변경 요약

지시서와 필독 문서, 사용 접점의 구현을 확인했다. 지정 기준 937e097f74908dd841863adedfb2b9b08e73bb13에서 작업 브랜치를 만들었다. 구현에 앞서 아래 범위 충돌을 확인하여 중단했다. 제품 소스·매니페스트·lock·접점 문서는 변경하지 않았다. 중단 상태를 기록하는 빈 커밋만 만들었으며, T098 기능을 구현했다는 뜻이 아니다.

## 수용 기준별 근거

1. 기준 커밋과 작업 커밋의 트리 동일, 변경 파일 0개. 기존 시험의 의미를 변경하지 않았다.
2~7. 미구현·미충족. 아래 조회 비용과 범위 충돌을 먼저 해소해야 한다.
8. 새 구현 접점을 확정할 수 없어 18절을 추가하지 않았다.
9. 신규 시험 0개, 신규 시험 실행 시간 0초. 기존 전체 gate의 결과와 시험 수·시간은 아래에 기록한다. 기준 트리의 gate 결과는 T098 기능 수용 기준 통과가 아니다.

## 설계 결정과 이유

차단 사유는 지시서의 세 요구를 현재 허용 범위에서 동시에 충족할 수 없다는 것이다.

- 매니저 결정 4: RESULT의 원래 tc·sequence·command와 검사 위치의 row_reference()를 ExternalReference로 그대로 넘긴다. 번호 해석과 행 찾기는 hbs_doc에 맡긴다.
- 매니저 결정 9: 해석·해시·행 찾기는 백그라운드에서 수행하며 입력 크기에 선형이어야 한다.
- 수정 가능 경로/범위 밖: hbs_doc 변경을 금지하며 접점이 모자라면 멈추고 보고한다.

근거: crates/hbs_doc/src/lookup.rs:93의 Document::lookup은 :118에서 매 호출마다 `for row in self.rows()`로 전체 원본 행을 순회한다. 유효한 참조에 대해 중간 종료하거나 재사용하는 조회 색인은 없다. crates/hbs_doc/src/lib.rs:211의 row(RowId) 색인은 ID 조회 전용이고, TC#/Sequence/명령 조회를 대신할 공개 표면은 없다.

원본 N행, 서로 다른 유효 참조 M개이면 이 API를 요구대로 호출하는 전체 작업은 O(N*M)회의 행 방문이다. 작은 반례: 서로 다른 슬롯에 FakeCommand 하나씩 있는 원본과 각 슬롯의 결과를 주면 모든 결과가 Exact 하나여서 출력은 선형인데, N=M=2일 때 4회, N=M=4일 때 16회 행을 방문한다. 이는 시간 측정의 추정이 아니라 위 반복문에서 직접 계산한 횟수다.

같은 참조를 캐시해도 이 반례의 참조는 모두 달라 비용이 줄지 않는다. 백그라운드로 옮기는 것도 총 작업량을 바꾸지 않는다. hbs_project에서 별도의 번호 읽기·행 찾기를 만들거나 일부 행만 담은 문서로 재해석하면 요구된 원본 Document::lookup의 역할과 LookupError::Incomplete의 전체 미확정 행 계약을 다시 구현해야 하므로 채택하지 않았다. 선형이라고 잘못 문서화하거나 비용 조건을 임의로 완화하지 않았다.

## gate 출력

실행: `. .\ops\env.ps1` 후 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T098-rowlink\brief.md`.

기준 트리 gate PASS. 기존 시험 1,175개 통과, 실패 0개. libtest가 출력한 각 시험 묶음 시간 합계 226.94초(실행기 간 준비 시간 제외). gate 로그 생성부터 최종 PASS 기록까지 약 290.43초. 신규 시험은 없다. 커밋은 빈 커밋으로 gate 대상과 트리가 같으며, T098 기능 수용 기준이 통과했다는 뜻이 아니다.

마지막 요약부 원문(실패 부분 없음):

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 19 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-f5fa5aad72f043619e4697b70f0f4c0d.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 0 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

새 접점·소비자 fixture 없음. 필요한 접점 보완은 hbs_doc 쪽이다. 기존 Exact/Ambiguous/SlotOnly/NotFound/LookupError와 파일 순서·미확정 관련성·원문 보존을 유지하는 조회 인덱스 또는 일괄 조회 표면이 필요하다. 구체적인 공개 형식은 해당 모듈의 작업에서 정할 수 있다.

## 지시서와 다른 점, 남은 것

매니저 결정 9의 선형 비용을 충족할 공개 조회 수단이 없어, 범위 밖 항목의 "모자라면 멈추고 보고한다"에 따라 중단했다. RESULT/검사 연결, P4 해시, 현재 문서 대응, 근거 집계, 시험과 접점 문서 모두 남아 있다. UI나 실제 연동의 확인 문제 때문에 중단한 것은 아니다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

변경 없음. 허용된 sha2 =0.10.9도 아직 추가하지 않았다. 외부 코드 도입 없음.

## "연동 미검증"으로 둔 가정

새 가정·확정 판정 없음. 구현 재개 시 HC-123, RESULT HC-175·225, P4 HC-236·237·240, ROW_LOOKUP_ASSUMPTIONS 및 기존 근거의 미검증 상태를 유지해야 한다. 이번 차단은 hilbench 사실 부족이 아닌 Studio 조회 비용/작업 범위 문제이므로 가정 대장 추가 제안은 없다.

## 매니저에게 요청

권고: hbs_doc의 조회 비용 개선을 먼저 승인·배정하거나, 이 작업의 수정 가능 경로에 필요한 hbs_doc 소스·시험·접점 문서를 명시하여 다시 전달해 달라. 기존 번호·공백·미확정 행 계약을 유지하면서 N개의 서로 다른 참조를 N행에 조회하는 경우에도 N제곱 전체 순회를 피하는 것이 필요하다. 반환 후보가 많은 경우의 비용 기준은 입력과 반환 결과 크기를 구분해 명시하면 좋다.

대안으로 현재 O(N*M) 조회를 이번 단계에서 허용하려면 매니저 결정 9를 명시적으로 조정해야 한다. 어느 쪽도 임의로 승인된 것으로 간주하지 않았다.

## 사용자 지시

> [dev-a] T098 r1: D:\hbstudio-wt\coord\tasks\T098-rowlink\brief.md를 읽고 수행
