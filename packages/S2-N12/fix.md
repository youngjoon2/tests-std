# S2-N12 수정 회차
- reviewed_commit: 39e943d88b40587c7a58a63bd51071cc1f7a059a | base: 1220610735b6286f0bab67338a9d940ef8da14bc | 검토: `review.md`(수정 필요)

주도 세션의 판정이다(`S2-C\decisions.md` 44절). 받아들인 결함만 고친다. 고치는 방법은 네가 정한다. 재검토는 없다.

**이 회차의 자리.** `D:\hbstudio-wt\n3`의 가지 `pkg/S2-N12m`이다. 그 가지는 main `41d55e6`(S2-N11과 S2-N9b가 병합된 main)에서 시작한다. 먼저 `git merge --no-ff 39e943d88b40587c7a58a63bd51071cc1f7a059a`로 이 꾸러미의 머리를 합친다. 충돌은 `docs/interfaces/hbs_record.md` 한 파일, 이웃한 두 자리다(2절 끝의 `FoldError` 항목과 `LineValue` 항목, 4.5절의 `Value::Unit` 줄과 "기록 쪽 값" 줄). 두 쪽의 뜻을 모두 지켜 풀고 병합 커밋 하나로 남긴다(메시지 `S2-N12: S2-N12(39e943d)를 main(41d55e6)과 합침`과 세션의 귀속 줄). 한쪽을 버려야 풀리면 멈추고 보고한다. `merge --abort`, `reset`, `checkout`으로 되돌리지 않는다. 그 위에 수정 커밋을 더한다. 범위 파일은 `D:\hbstudio-wt\coord\packages\S2-N12\scope.txt`(base `41d55e6`)다.

결함의 실패 방식은 `review.md`의 같은 번호에 있다.

## 받아들인 결함

- **주요**: F1, F2.
- **경미**: F3, F4, F5, F6, F7.

## 계약의 문제에 대한 결정

- **C1**(W-1의 글): 이 꾸러미가 바꾼 1단계 함수의 답(`as`를 단 `Int`·`Text`, 참거짓 인자의 철자, `encode_line`의 `Int`·`Bool`·`Text`, 받은 `as`를 `kind`로 읽음, `Volt`·`v`·`mV2`의 `UnknownUnit`, `refused` 읽기 줄)은 계약이 요구한 W-2 (a)의 넘김이다(4.1절, ADR 0028 D, 부록 C 3.3.2절, 결정 31절의 11). `hbs_wire.md` 17.5절과 8.1절의 W-1 문장이 그 예외를 22.2절의 목록으로 가리키게 고친다. 동결 바이트가 그대로라는 사실도 적는다.
- **C2**(거부된 읽기의 오류): 본문대로다. 가드가 거부한 읽기는 거부된 동작과 같은 `error`와 그 멤버를 지닌다(`effect_refused`이면 `detail` {`kind`}). `hbs_record.md` 18.1절의 `read` 행과 `hbs_wire.md` 16절의 48을 그에 맞춘다.
- **C3**(단위 값의 모르는 기호의 글): `crates/hbs_simhost/src/text.rs`의 `ValueFault::UnitUnknown` 글을, 선언된 타입이 단위 값일 때는 차원을 말하지 않는 글로 고친다(그 갈래의 글만).
- **C4**(범위 밖 문서의 낡은 "이 판" 글): 이 회차가 고친다: `hbs_record.md` 244, 584, 649, 893, 922행 근처, `hbs_run_store.md` 14.1절의 셋째 항목(범위에 더했다), `hbs_cli.md` 6.1절의 8. 이 판의 바이트를 말하게 한다.

## 보고

- `report.md`의 머리(status, commit, gate)를 이 회차의 마지막 커밋과 gate로 고치고, "변경 요약"의 맨 앞에 `### 수정 회차(결정 44)`를 넣는다: 병합 커밋, 결함과 C마다 한 일, 새 시험과 그것이 잡는 변이. 앞의 소절은 지우지 않는다.
