# 제안 P1(디버그 제어)의 가정 행 초안

- 작성: reviewer-hbstudio-1, 2026-11-18. 기준 main 4c4520c39c4a7997e7ecff5029b7edb639d57117.
- 쓰는 곳: 같은 폴더 위의 `M7-debug-client-brief.md`(live 디버그 클라이언트 1차). 그 지시서의 결정 1이 이 행만 보고 구현할 수 있게 적었다.
- 파일은 최종 전문이다. 경로는 저장소 경로 그대로 이 폴더 아래에 있다. 기준 커밋의 파일에서 바꾼 곳 말고는 바이트까지 같다. 줄바꿈은 LF다.

## 바뀐 파일

| 파일 | 바뀐 것 |
|---|---|
| `docs/contracts/assumed-contract.md` | 15절에 HC-231~HC-235(상태 "제안"). HC-178 끝에 "자세한 꼴은 HC-231~HC-235" 한 문장 |
| `docs/contracts/proposals/P1-debug-control.md` | 매니저 결정(2026-11-18): 3절 capability 예시의 `modes`를 `["mock", "hardware"]`로, `modes` 행에 "MCP mock과 hardware 둘 다 요청"과 그 이유, 13절 4를 "어느 모드를 지원하는지 알려 달라"(mock의 `mode` 표기 포함)로 |

## 행의 짜임

| 행 | 대상 | P1 |
|---|---|---|
| HC-231 | capability `debug_control`과 사용 가능 판정(도구 목록과 함께) | 3절 |
| HC-232 | 시작 옵션 `debug`(`pause_on_entry`, `breakpoints`) | 4절 |
| HC-233 | 제어 도구 넷, 결과와 오류 code, 한 번만 보내기 | 5절·10절 |
| HC-234 | 조회의 `debug` 객체 | 6절·8절 |
| HC-235 | 이벤트 도구와 이벤트 원소 | 7절 |

## 매니저가 볼 것

- **필수·선택은 Studio가 정했다.** P1의 JSON은 형태를 보이는 예시다(P1 머리말). 행은 HC-196 꼴(필수 누락·`null`·다른 타입·겹친 키는 형태 오류)로 적었다. 받은 값이 다르면 행을 고친다(16절).
- **capability는 CLI, 제어는 MCP다.** 둘이 어긋나면 사용 불가로 둔다(HC-231 ⑥).
- **Studio의 디버그 실행은 mock만이다(M7).** HC-169의 `mock` 글자가 `modes`에 있어야 한다. P1은 이제 mock과 hardware 둘 다를 요청한다(3절 예시 `["mock", "hardware"]`, 13절 4). 대역은 `["mock"]`을 낸다. hardware 디버그 실행은 M7 밖이다.
- **이벤트 `seq`의 빠짐을 형태 오류로 했다**(HC-235). P1 7절의 "1부터 빠짐없이"를 그대로 옮긴 것이다. `limit`으로 잘린 응답도 이어진 범위이므로 해당하지 않는다.
- **정지 한도 초과의 terminal 값은 정하지 않았다**(HC-234, P1 13절 5). 클라이언트는 받은 status와 원문 그대로 둔다.
- `source_line`은 P4가 받아들여지기 전까지 원문 보존만이다(HC-235, HC-181).
