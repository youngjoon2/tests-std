# FX-DOC4 문서 마무리 (FX-ASK2 뒤)

## 문제

FX-DOC3(문서 2차 2부)은 FX-ASK2 앞의 판을 적었다. 남긴 것은 아래다(`packages/FX-DOC3/report.md`, 판정 「FX-DOC3」).

1. **FX-ASK2의 설명서·안내 몫.** FX-ASK2(앱에서 사람이 답하는 통로와 화면)가 병합되면, 설명서의 「사람에게 묻는 줄」이 지금 판과 다르다. 지금 그 절은 "앱은 `운영자 없음`으로 답하고 `이 버전이 모르는 값 no_operator`로 보인다"고 적는다. FX-ASK2 보고의 문서 요청도 여기에 든다(`packages/FX-ASK2/report*.md`, 판정 「FX-ASK2」).
2. **설계 README 52행.** "화면의 실행 설정에서 프로필 여럿을 고르는 몫은 꾸러미 FX-START가 하는 중이다"가 낡았다. FX-START는 병합되었다.
3. **`hbs_engine.md` 1553행 근처.** 「ADR은 문서 꾸러미가 쓴다」(D-8)가 낡았다. ADR 0041이 있다.
4. **`hbs_workspace.md` 601행 근처.** 링크 `[출발점](OD-23)`의 대상이 파일이 아니다.
5. **`fixtures/s4/control/protection.peer`.** FX-DOC3이 이 경로를 읽는 시험을 찾지 못했다(`hbs_cli`의 `tests/bench_run/interactive/protection.rs`는 시험 안에서 바이트를 짓는다).

## 목표

1. 설명서, ux, fixture 안내, 계약 문서가 FX-ASK2 뒤의 판과 같다. 다룰 것은 아래다.
   - 답하는 화면
   - 기다림과 남은 시간
   - 새 이유 낱말과 출처의 화면 글
   - 작성의 완성·삽입 메뉴·키워드 값 폼
   - 계획 투영의 길이 낱말, 디버그 색인
   - 새 제어 통로 메시지
   - 새 fixture
2. 위 2~4를 고친다.
3. `protection.peer`를 읽는 곳(Rust의 `include_str!`·`include_bytes!`, 경로 글자, 스크립트, 문서)을 다시 찾는다.
   - 없으면 파일을 지우고 안내의 행도 지운다.
   - 읽는 곳이 있으면 안내에 그 시험을 적는다.
4. 설명서의 「지금 판의 한계」와 판 줄을 병합된 main에 맞춘다.

## 판단 (주도 세션)

- **글만 고친다.** 동작, 계약의 뜻, 기준 바이트를 바꾸지 않는다. 예외는 목표 3의 읽는 곳 없는 fixture를 지우는 것 하나다.
- **확인하고 적는다.** 설명서의 화면 글은 코드의 글과 같아야 한다. 코드를 읽어 맞춘다. 화면 모양은 소유자 확인으로 남긴다.
- private 값을 쓰지 않는다.
- **FX-ASK3과 겹칠 수 있다.** 같은 때 FX-ASK3(FX-ASK2 검토의 경미와 계약의 문제)이 계약 문서 여럿을 고친다(`hbs_wire.md`, `hbs_cli.md`, `hbs_engine.md`, `hbs_runs.md`, `hbs_view_run.md` 등). 그 꾸러미가 바꾸는 동작은 아래다.
  - 벤치의 늦은 답과 한계의 경쟁
  - 시뮬레이션 재개 뒤의 한계
  - 남은 시간 줄의 시계 이름
  
  설명서에는 FX-ASK2의 큰 흐름을 적는다. 위 셋은 "FX-ASK3이 맞추는 중"이라고 적지 말고 쓰지 않는다. 계약 문서는 목표 1의 자리만 고친다.

## 필독

- `AGENTS.md`(경로는 절대 경로만. 파일은 편집 도구로만 고친다. 범위 밖 파일은 잠시라도 고치지 않는다. 하위 에이전트를 띄우지 않는다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`
- `packages/FX-DOC3/report.md`
- `packages/FX-ASK1/`, `packages/FX-ASK2/`의 지시와 보고
- `packages/FR/judgment.md`의 「FX-ASK2」, 「FX-DOC3」 절

## 범위

범위 파일의 경로다.

## 수용 기준

1. 위 문제 1~5마다 고친 자리 또는 까닭이 보고의 대조표에 있다.
2. 설명서의 화면 글이 코드의 글과 같다. 보고에 대조한 표본을 적는다.
3. `fixtures/README.md`가 `fixtures/` 아래의 모든 폴더를 적는다.
4. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FX-DOC4\report.md`
