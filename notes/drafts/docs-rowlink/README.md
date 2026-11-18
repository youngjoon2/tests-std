# 결과·검사의 행 잇기(AC-1.7)의 문서 초안

- 작성: reviewer-hbstudio-1, 2026-11-18. 기준 main ec7886d5cb1c40eca90c74453dee98d40c0129f0.
- 쓰는 곳: 같은 폴더 위의 `rowlink-brief.md`
- 파일은 최종 전문이다. 경로는 저장소 경로 그대로 이 폴더 아래에 있다. 기준 커밋의 파일에서 바꾼 줄 말고는 바이트까지 같다. 줄바꿈은 LF다.

## 1. 바뀐 파일

| 파일 | 바뀐 것 |
|---|---|
| `docs/architecture/dependencies.md` | 1장 표에 `sha2` 행(허용, 미도입. 판·전이 크레이트·라이선스·lock·기각한 대안) |
| `docs/contracts/assumed-contract.md` | HC-236 한 문장: "그때 TC#·Sequence·명령 이름의 행 찾기로 대신하지 않는다. 행 찾기는 capability가 그곳을 알리지 않을 때의 길이다" |
| `docs/contracts/proposals/P4-source-row-locator.md` | "hbstudio가 이것으로 하는 일"의 셋째 줄. 해시가 맞지 않거나 없으면 "없을 때" 동작으로 내려간다고 적혀 있던 것을, 잇지 못함(이유)으로 보이고 행 찾기로 잇지 않는다로 고쳤다. 상태는 그대로 "초안, 미전달"이다 |

## 2. 매니저가 볼 것

### 2.1 P4 길과 행 찾기는 대체 경로인가

- **규칙**: "한 기능에 길은 하나다. 길이 죽으면 다른 전송 수단·캐시된 답·모의 결과로 대신하지 않는다"(FB-4, NFR-4)와 "fallback 경로를 만들지 않는다"(`AGENTS.md` 3절)
- **판단: 그곳마다 길이 하나이면 규칙과 맞는다.**
  - 길은 capability가 정한다. 그곳(검사, 결과)을 알리면 P4 길, 알리지 않으면 행 찾기 길이다. 한 번 정하면 행마다 바꾸지 않는다.
  - 두 길은 서로의 대체가 아니라 capability가 고르는 두 계약이다. 행 찾기는 P4가 없을 때의 원래 길이다(계획 4장, FB-8).
- **P4 길 안의 실패는 "잇지 못함(이유)"이다.** 해시 다름, 해시 없음, 줄 번호 없음, 그 줄이 데이터 행이 아님 등이다.
  - 행 찾기로 내려가지 않는다.
  - 해시가 다르면 hilbench가 Studio의 사본과 다른 바이트를 읽었다는 증거다. 그 사본에서 TC#·Sequence로 찾은 행은 엉뚱한 행일 수 있다. 내려가면 그것을 이은 것처럼 보이게 되고, 숨은 fallback이 된다.
  - TC#·Sequence·명령의 원문은 그대로 보이므로 사용자는 읽을 수 있다.
- **P4 제안서가 이와 달랐다.** "해시가 어느 것과도 맞지 않으면 … '없을 때' 동작으로 내려간다"고 적혀 있었다. 아직 전달하지 않은 초안이라 고쳤다. HC-236에도 같은 뜻의 문장을 더했다.
- 다른 안: 해시는 같은데 그 행의 줄 번호만 없을 때는 같은 바이트이므로 행 찾기를 해도 엉뚱하지 않다. 그래도 길을 행마다 바꾸는 것이라 권하지 않는다. 지시서는 "잇지 못함(줄 번호 제공 안 됨)"으로 썼다.

### 2.2 SHA-256: `sha2` 권고를 유지한다

| | `sha2` =0.10.9 | `windows` 크레이트의 CNG |
|---|---|---|
| 새 패키지 | lock에는 없다(이미 있음). Windows 그래프에는 7개(sha2, digest, block-buffer, crypto-common, generic-array, typenum, cpufeatures) | 없다 |
| 매니페스트 | `hbs_project`에 한 줄 | `hbs_project`의 `windows` 기능에 `Win32_Security_Cryptography` |
| 코드 | 안전한 Rust, 호출 한 번 | unsafe FFI(`BCryptOpenAlgorithmProvider`·`BCryptHash` 등), NTSTATUS 처리와 그 시험 |
| 라이선스 | MIT OR Apache-2.0(generic-array는 MIT). `deny.toml` 허용 목록 안 | 이미 허용 |
| 위험 | RustCrypto의 오래 쓰인 판. 0.11로 올리면 hybrid-array가 들어온다 | 리뷰할 unsafe가 는다 |

- 확인한 것: lock의 `sha2` 0.10.9는 `oo7`(gpui의 Linux 백엔드 `gpui_linux`의 의존)만 쓴다. 그래서 지금 Windows 빌드에는 없다.
- 각 판의 `license` 칸은 내려받아 둔 패키지 매니페스트로 확인했다. cpufeatures의 libc는 aarch64·loongarch64 대상에만 붙고, digest의 subtle은 `mac` 기능에만 붙어서, Windows x86_64에는 들지 않는다.
- 권고를 바꿀 이유는 찾지 못했다. unsafe를 늘리지 않고, lock이 바뀌지 않는 쪽이 낫다.
