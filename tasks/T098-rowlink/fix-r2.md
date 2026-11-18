# T098 r2 수정 전달(막힘에 대한 매니저 결정)
- task: T098-rowlink | round: 2 | based_on: report-r1.md
- rebase: 필요 없음. 브랜치 `task/T098-rowlink`의 r1 커밋(71fa5c889d23bab0664702edeab455b756d1daeb)에 이어서 커밋한다. 기준은 그대로 main 937e097이다.
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체
- 지시서: 이제 `brief-v2.md`를 따른다(v1과 다른 것은 경로 세 줄뿐).

## 막힘

r1 보고의 막힘이 맞다. 결정 4(참조를 그대로 접점 1의 행 찾기에 넘긴다)와 결정 9(입력 크기에 선형)는 v1의 범위에서 함께 될 수 없다. `crates/hbs_doc/src/lookup.rs`의 행 찾기는 부를 때마다 전체 행을 훑어, 서로 다른 참조가 M개면 O(N×M)이다. 지시서가 `hbs_doc`을 막은 것은 지시서의 잘못이다.

## 매니저 결정(결정 기록 51)

1. 결정 9(선형)는 그대로 둔다. O(N×M)을 받아들이지 않는다.
2. `crates/hbs_doc/**`와 접점 1 문서를 이 작업에 허용한다(`brief-v2.md`). 접점 1에는 더하기만 한다.
   - 기존 행 찾기의 공개 표면과 결과는 바꾸지 않는다. 기존 시험 파일도 그대로다.
   - 더하는 것: 같은 문서에 대한 여러 참조의 행 찾기를 입력 크기에 선형으로 한다. 결과는 참조마다 기존 행 찾기를 부른 결과와 같다(정확, 모호와 후보 전부, 슬롯까지, 없음, 읽지 못함). 이것을 속성 시험으로 단정한다.
   - 접점 1 문서에 새 절 하나를 더한다.
3. 그 밖의 결정과 수용 기준은 그대로다.

## 범위

수정 가능 경로와 보호 경로는 `brief-v2.md`의 것이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T098-rowlink\report-r2.md(형식은 r1과 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T098-rowlink\brief-v2.md`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
- 창의 마지막 줄: `REPORT T098 r2 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-2다(전체).
