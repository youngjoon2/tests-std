# 제안 P4(원본 행 식별자와 스크립트 해시)의 가정 행 초안

- 작성: reviewer-hbstudio-1, 2026-11-18. 기준 main a97c71d737804fa179c4dac5e9e877436207916e.
- 쓰는 곳: 같은 폴더 위의 `P4-row-id-contract-brief.md`(P4 클라이언트·대역·계약 시험). 그 지시서의 결정 1이 이 행만 보고 구현할 수 있게 적었다.
- 파일은 최종 전문이다. 경로는 저장소 경로 그대로 이 폴더 아래에 있다. 기준 커밋의 파일에서 바꾼 곳 말고는 바이트까지 같다. 줄바꿈은 LF다.

## 바뀐 파일

| 파일 | 바뀐 것 |
|---|---|
| `docs/contracts/assumed-contract.md` | 15절의 HC-235 뒤에 HC-236~HC-240(상태 "제안"). HC-181 끝에 "자세한 꼴은 HC-236~HC-240". HC-235의 `source_line` 문장을 "capability가 `events`를 알릴 때만 HC-239로 읽는다. 그 밖에는 원문 보존"으로 |
| `docs/contracts/proposals/P4-source-row-locator.md` | "capability 이름" 절에 Studio가 가정하는 꼴(capability 예시, 네 곳의 자리, 예시 위치 객체와 RESULT 행)을 더했다. 열린 질문 7(해시 표기)·8(진행의 줄 번호 뜻)을 더했다. 상태는 그대로 "초안, 미전달"이다 |

## 행의 짜임

| 행 | 대상 | P4 |
|---|---|---|
| HC-236 | capability `source_locator`(`schema`, `attached`)와 읽는 규칙. 두 값 `source_line`·`script_sha256`의 꼴과, 해시가 같을 때만 줄 번호로 잇는 Studio의 규칙 | "최소 요청", "capability" |
| HC-237 | 검사: data의 `script_sha256`, 위치 객체의 `source_line`. 기존 `line`(HC-166)과 별개 | 붙일 곳 1 |
| HC-238 | 진행: `hilbench_get_job` data의 `source_line`·`script_sha256` | 붙일 곳 2 |
| HC-239 | 이벤트(P1): data의 `script_sha256`, 원소의 `source_line` | 붙일 곳 3 |
| HC-240 | 결과: RESULT의 열 번째 열 `SourceLine`, SUMMARY의 `script_sha256` | 붙일 곳 4 |

## 매니저가 볼 것

- **꼴은 Studio가 정했다.** P4는 이름과 붙일 곳만 정했고 값의 꼴이 없다. 행은 HC-231과 같은 꼴(capability가 없거나 깨지면 이유 있는 사용 불가, 알리는 곳의 알려진 키가 다른 타입이면 형태 오류)로 적었다. 받은 답이 다르면 행을 고친다(16절).
- **capability가 알리지 않은 곳은 지금 그대로다**(HC-236 ⑤). 응답에 같은 이름의 키가 보여도 읽지 않는다. 그래서 지금의 대역 시나리오와 시험의 뜻이 바뀌지 않는다.
- **해시는 소문자 16진 64글자로 정했다.** P4가 표기를 정하지 않았다. 대문자를 쓰는 hilbench라면 형태 오류가 되므로 P4 열린 질문 7로 물었다.
- **RESULT는 열을 더하는 꼴로 정했다**(HC-240). P4 열린 질문 5(별도 파일)가 열려 있다. 받는 길이 없으므로(HC-216) 지금은 바이트 fixture로만 시험한다.
- **SHA-256 계산은 이 행들에 필요 없다.** 클라이언트는 글자를 읽기만 하고, 대역은 파일을 읽지 않으므로(대역 README) 고정된 가짜 해시를 낸다. 해시를 Studio가 보관한 바이트와 견주는 것은 뒤의 `hbs_project` 작업이다. 그때 SHA-256을 계산할 수단(허용 목록에 없는 크레이트, 또는 허용된 `windows` 크레이트의 CNG)을 정해야 한다.
