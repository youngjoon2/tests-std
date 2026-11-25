# FX-TWIN 보낸 것에 답하는 쌍둥이와 전원의 전류 제한

## 문제

- **GEN-R-10, GEN-V-11.** std의 `console`·`can` 쌍둥이와 DUT 모델이 보낸 것에 반응하지 못한다. 그래서 요청과 응답이 있는 보드를 시뮬레이션할 수 없다.
  - 예: `uart.send_line text="version?"` 뒤의 응답 기대, `bus.send id=0x7E0 …` 뒤의 응답 프레임 `expect`.
  - 쌍둥이의 `send`류는 `set = {}`다.
  - 모델 조건은 레벨 읽기만 받는다. 콘솔 줄 같은 사건을 조건에 쓰면 사전 점검 `cannot-simulate`다.
  - 규칙은 살아 있음이 될 때 한 번만 선다(`hbs_sim.md` 6.4).
- **GEN-V-12.** std 전원 쌍둥이가 전류 제한을 모델하지 않는다.
  - `main.set limit=100mA` 뒤에 모델이 150 mA를 몰면 `main.current`가 0.15 A로 읽힌다. 그래서 벤치에서 걸릴 테스트가 시뮬레이션에서 통과한다.

검토 원문: `packages/GEN-C/review-GEN-R.md`, `review-GEN-V.md`.

## 목표

1. 쌍둥이가 보낸 줄과 프레임을 사건으로 남기고, DUT 모델의 규칙이 그 사건마다 답할 수 있다.
   - 예: 보낸 글이 `version?`이면 콘솔 줄 `v1.0`을 낸다. 보낸 프레임 id가 `0x7E0`이면 응답 프레임을 낸다.
   - 같은 글을 두 번 보내면 두 번 답한다.
2. std 전원 쌍둥이가 출력이 켜진 동안 전류 제한을 넘는 부하를 제한으로 읽는다.
   - 제한에 걸렸다는 것이 읽기(또는 상태)로 보인다.
   - 그때의 전압은 지어내지 않는다. 모델이 그 값을 모르면 모른다로 읽힌다(AGENTS 2절의 2).
3. 예제와 회귀 fixture에 묻고 답하는 셸 테스트와 전류 제한에 걸리는 테스트가 들어가고, 시뮬레이션에서 그 이유로 통과하거나 실패한다.

## 판단 (주도 세션)

1. **선언형만.**
   - 쌍둥이와 모델 언어의 넓힘은 선언형이다. 설계 13장의 산술 제외를 지킨다: 일반 식, 함수, 반복을 넣지 않는다.
   - 비교와 낱말·값의 대응(지금의 `Lookup`, `when`/`otherwise` 같은 꼴)으로 표현한다.
   - 무엇을 더할지는 네가 설계하고 계약(`hbs_sim.md`, `hbs_bench.md` 5절, `hbs_catalog.md`의 쌍둥이 선언)에 적는다.
2. **판 필드.**
   - 타입 파일이나 모델 파일의 형식이 넓어지면 그 판 규칙을 따른다. 지금 파일은 그대로 읽힌다.
   - 기준 파일은 손으로 쓴다(공통 규칙 2.5).
3. **계층.** 쌍둥이 쪽(`hbs_sim`, `hbs_simhost`)은 기술 파일을 해석하지 않는다(AGENTS 5절의 6).
4. **기록.**
   - 시뮬레이션 기록에 새 사건이 필요하면 기록 계약을 같이 고친다. 줄은 `hbs_wire`에 있다.
   - 기존 손 기준 기록의 바이트는 바뀌지 않아야 한다. 바뀔 수밖에 없으면 멈추고 보고한다.

## 필독

- `AGENTS.md`(경로는 절대 경로만. PowerShell의 .NET 호출은 현재 폴더가 main일 수 있다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- 설계 3장(쌍둥이는 데이터), 7장(DUT 모델), 13장(산술 제외)
- `docs/interfaces/hbs_sim.md`(4, 6절), `hbs_bench.md` 5절(모델 파일), `hbs_catalog.md`(쌍둥이 선언), `docs/interfaces/demo-pack.md`
- `packs/std/types/console.type.toml`, `can.type.toml`, `supply.type.toml`
- `packages/FX-SIMCMD/report.md`

## 범위

- 범위 파일의 경로다.
- 회귀 fixture `fixtures/s8/multi_profile/`에 사례를 더할 때는 새 파일로 더한다. 기존 파일의 기대가 바뀌면 보고에 적는다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 실제 `hbs.exe run --simulated`로 묻고 답하는 콘솔 테스트와 CAN 요청·응답 테스트가 통과하는 시험이 있다.
   - 답하지 않는 모델에서는 같은 테스트가 실패한다(이유가 있는 실패).
2. 전류 제한 사례가 손 기대대로 실패하고, 제한에 걸렸다는 것이 기록에 보인다.
3. 기존 시뮬레이션 손 기준 기록 시험이 그대로 통과한다.
4. 순수 크레이트(`hbs_sim`, `hbs_bench`, `hbs_catalog`)의 새 규칙에 시계를 주입한 단위 시험이 있다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-TWIN\report.md`
