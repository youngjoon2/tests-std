# FX-CONF 적합성 상대의 Modbus TCP와 레지스터, 정수 레지스터 자리

## 문제

FX-FMT가 남긴 것이다(`packages/FX-FMT/report-r1.md`의 "리드에게 요청" 1~3, 판정 「FX-FMT의 검토와 요청에 대한 판정」).

- **적합성 상대가 모른다.** `hbs pack test`의 바이트 상대(`hbs_link`)가 `modbus_tcp` 프레이밍과 `reg` 형식을 모른다.
  - `peer_frame::binary`가 TCP를 빼고, 러너(`runner/opening.rs`)가 `unit`을 RTU에만 준다.
  - `peer_text`가 `Decimal`을 십진 글로 그린다.
  - 그래서 이 둘을 쓰는 기술 파일의 `hbs pack test`는 원인이 다른 불일치로 실패한다. 정직성 7(쓸 수 없음은 이유와 함께)에도 걸린다.
- **정수 레지스터 자리가 없다.** 부호와 바이트·워드 차례를 가진 정수 자리를 적을 형식이 없다. `hex(폭)`은 부호 없는 높은 바이트부터다.
- **시험이 없다.** 정수·enum 자리의 `reg`가 binding 층 `template-type`이라는 계약 문장(`hbs_bench.md` 32.3.1)을 지키는 시험이 없다.

## 목표

1. `hbs pack test`가 `modbus_tcp`와 `reg`를 쓰는 기술 파일을 시험한다.
   - MBAP 프레이밍과 트랜잭션 대조, 러너의 TCP `unit` 전달, `reg` 자리의 값 철자를 다룬다.
   - FX-FMT의 시험 팩(`fixtures/s9/register/pack/`)이 통과한다.
   - 틀린 답(트랜잭션 어긋남, 예외 답)을 원인과 함께 실패로 보인다.
2. 기술 파일이 부호와 바이트·워드 차례를 가진 정수 레지스터 자리를 적는다.
   - FX-FMT의 `reg` 꼴과 같은 낱말을 쓴다.
   - 순수 해석, 계획의 타입 검사, 드라이버의 변환, 적합성 상대가 모두 다룬다.
3. 정수·enum 자리에 쓴 양의 `reg`가 binding 층 `template-type`이라는 시험이 있다.
4. Modbus 레지스터 장비의 제품 템플릿을 "템플릿(미검증)"으로 하나 더한다. 그 템플릿의 `hbs pack test`가 통과한다. 실장비 값은 없다.

## 판단 (주도 세션)

1. **선언형만.** 설계 13장의 산술 제외를 지킨다(FX-FMT와 같다).
2. **바이트 기준은 손으로 쓴다**(공통 규칙 2.5). 적합성 상대의 기대 바이트는 FX-FMT의 손 기준과 같은 값이어야 한다.
3. **장비 안전.** 실제 장비나 포트를 열지 않는다. TCP는 127.0.0.1 루프백 시험 상대만 쓴다. 드라이버 바이트를 바꾸므로 병합 전에 따로 검토한다.
4. **`fixtures/README.md`는 고치지 않는다**(공통 규칙 3절).

## 필독

- `AGENTS.md`(3절 장비 안전. 경로는 절대 경로만. PowerShell의 .NET 호출은 현재 폴더가 main일 수 있다. 파일은 편집 도구로만 고친다. 범위 밖 파일은 잠시라도 고치지 않는다)
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `packages/FX-FMT/report-r1.md`, `report.md`, `review.md`
- `docs/interfaces/hbs_bench.md` 32절, `hbs_driver_std.md`, `hbs_link.md`(적합성 상대), `hbs_plan.md`(형식·타입 표), `hbs_cli.md`(`hbs pack test`)

## 범위

- 범위 파일의 경로다.

## 수용 기준

공통 규칙 4절. 더해서:

1. 실제 `hbs.exe pack test`가 FX-FMT의 시험 팩과 새 제품 템플릿을 통과시킨다. 틀린 답을 넣은 사본은 원인을 말하며 실패한다.
2. 정수 레지스터 자리의 해석·진단·변환 시험이 손 기준과 같다(부호, 두 차례).
3. 정수·enum 자리의 양 `reg`가 `template-type`이라는 시험이 있다.
4. 지금 기술 파일 말뭉치, 드라이버, 적합성 시험이 그대로 통과한다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-CONF\report.md`
