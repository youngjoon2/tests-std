# T099 r2 수정 전달(막힘에 대한 매니저 결정)
- task: T099-inspect-service | round: 2 | based_on: report-r1.md
- rebase: 필요 없음. 브랜치 `task/T099-inspect-service`의 r1 커밋(941eb2986d069edfbf91cbb51f3a17c93b036b22)에 이어서 커밋한다. 기준은 그대로 main 778cabd다.
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체
- 지시서: 이제 `brief-v2.md`를 따른다(v1과 다른 것은 경로 세 줄뿐).

## 막힘

r1 보고의 막힘이 맞다. 결정 4(화면이 요청 전에 이유를 읽고, 경로 이유는 `Session::inspect`의 것을 그대로 쓴다)에는 송신하지 않는 사전 판정이 필요하다. 지금 `Session::inspect`는 판정한 뒤 곧바로 보내고(`session.rs`의 inspect), 경로 판정은 비공개 모듈에 있다. 지시서가 `hbs_hilbench`를 막은 것은 지시서의 잘못이다.

## 매니저 결정(결정 기록 52)

1. 결정 4는 그대로 둔다.
2. `crates/hbs_hilbench/**`와 접점 7 문서를 이 작업에 허용한다(`brief-v2.md`). 접점 7에는 더하기만 한다.
   - `Session::inspect`의 공개 표면과 동작은 바꾸지 않는다. 기존 시험 파일도 그대로다.
   - 더하는 것: 보내지 않고 검사의 사전 판정만 하는 길이다. 같은 입력이면 `Session::inspect`가 보내기 전에 내는 거절과 같은 이유를 낸다. 판정 규칙은 한 곳에만 두고, 두 길이 그것을 함께 쓴다.
   - 사전 판정은 프로세스, 송신 큐, 연결 상태를 바꾸지 않는다. 시험으로 단정한다.
   - 접점 7 문서에 새 절 하나를 더한다.
3. 그 밖의 결정과 수용 기준은 그대로다.

## 범위

수정 가능 경로와 보호 경로는 `brief-v2.md`의 것이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T099-inspect-service\report-r2.md(형식은 r1과 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T099-inspect-service\brief-v2.md`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
- 창의 마지막 줄: `REPORT T099 r2 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-2다(전체).
