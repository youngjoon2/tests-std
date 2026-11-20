# S2-N2 2단계 물결 1a: `hbs_rpc` 묶음 B의 전송 (29a 본문)
- package: S2-N2 | 단계: 2 | 물결: 1a | 차선: N

## 문제

계약 29a(`docs\interfaces\hbs_rpc.md`)가 받는 쪽이 보내는 알림, `Flow` 칸, 받는 차례의 보장을 병합했다. 본문 셋(`Connection::notify_in`, `Server::notify`, `Writer::push`의 `Flow` 갈래)은 단계 골격이다. 묶음 B(스트림, credit)가 이것 위에 선다.

## 목표

- 29a의 표면이 동작하고 `NotInThisStage`가 크레이트에서 사라진다. 프로세스 수준의 차례 보장이 시험된다.

## 필독

- `docs\interfaces\hbs_rpc.md` 전체, `hbs_testkit.md`.
- `D:\hbstudio-wt\coord\packages\S2-C\part-proto.md` 3.1절(특히 "Wave package closes"와 "Policy"), `S2-C\plan.md` 0절과 7.2절의 S2-N2 행.
- `D:\hbstudio-wt\coord\packages\S2-C\decisions.md` 9절 행 a의 6(`FLOW_SEND_SLOTS`, 거절의 차례, `QueueFull`, 긴급 알림이 긴급 칸을 씀).
- `D:\hbstudio-wt\coord\packages\S2-C1\report.md`의 행 a 소절(29a).

## 계약과 접점

- 표면과 규칙은 `hbs_rpc.md`가 정한다. 문서와 다르게 해야 하면 멈추고 보고한다.
- 프로세스 시험은 `hbs_testkit`의 한도 있는 감독기와 그 피어로 한다(AGENTS 5절 3). `hbs_testkit`에 없는 것이 필요하면 고치지 않고 보고서에 요청한다.
- 시험은 사건(EOF, 종료, 거부)으로 촉발한다. sleep을 쓰지 않는다(AGENTS 12절).
- 하류(`hbs_simhost`, `hbs_cli`)는 그대로 통과해야 한다.
- `docs\interfaces\hbs_rpc.md`는 이 꾸러미가 끝내는 골격과 단계의 문장, 그리고 계약이 고를 자리를 남긴 곳에서 네가 정한 읽기만 고친다(`S2-C\decisions.md` 17절).

## 범위 밖

- 묶음 B의 메시지(`hbs_wire`), 엔진, 다른 크레이트, fixture, `hbs_rpc.md` 밖의 문서.

## 수용 기준

1. 프로세스 시험이 닫는다.
   - 서비스하는 자식이 답 사이에 알림을 보내면 부모가 쓴 차례로 받는다.
   - 보통 요청 16개가 대기 중일 때 `Flow` 알림이 `Urgent` 다음의 프레임이다(피어의 기록으로 확인).
   - `Flow`가 차면 보내기 전에 거절한다.
   - `close_output` 뒤의 `notify`는 `Closed`다.
2. 문서의 칸과 거절 규칙마다 단위 시험이 있다.
3. `NotInThisStage`가 크레이트에서 사라졌다.
4. 핵심 gate가 통과한다(범위의 `crate` 줄로 하류 시험도 돈다).

## 검토

- `hbs_rpc`는 ADR 0026의 목록이므로 별도 검토가 하나 있다. 받아들인 결함은 한 번의 수정 회차로 고친다.

## 보고

- 파일: D:\hbstudio-wt\coord\packages\S2-N2\report.md. 파일 쓰기가 막히면 같은 내용을 마지막 메시지에 넣는다.
