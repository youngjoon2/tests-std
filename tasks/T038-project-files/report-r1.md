# T038 r1 보고
- Instruction-Rev: 9
- task: T038-project-files | round: 1 | status: blocked
- branch: task/T038-project-files | commit: 1447b92b1e2f8116896303652f1eb78ccac70633 | gate: PASS

## 변경 요약

구현 전 저장 안전성의 미해결 경계를 확인하여 중간 커밋으로 멈춘다. 결정 6의 “이 모듈이 만들지 않은 파일은 어떤 갈래에서도 바뀌지 않는다”를 `ReplaceFileW`의 백업 이름에 대해서도 유지하는 설계를 입증하지 못했다. 지시서가 허용한 대상 파일·조상 폴더의 경쟁을 임시·백업 이름의 경쟁까지 확장해 해석하지 않았다.

`docs/interfaces/hbs_project.md`에 차단 이유, 탐침 관찰, 공식 API 계약, 저장 실패 시 원본 위치 표와 필요한 결정을 적었다. `crates/hbs_project/probes/backup-name-race.ps1`은 이 경계를 재현하는 ASCII 설계 탐침이다. 공개 Rust API, hbs_project 패키지, 목록·읽기·감지·저장 제품 코드는 아직 없다. gate 결과는 이 중간 변경과 기존 워크스페이스의 검사 결과이며 T038 수용 완료를 뜻하지 않는다.

## 수용 기준별 근거

| 기준 | 상태와 근거 |
|---|---|
| 1 목록 | 미구현. |
| 2·3 읽기·읽기 오류 | 미구현. 접점 1의 parse/as_bytes와 ParseError 위치를 확인했다. |
| 4·5 저장·실패 보존 | 미구현. 공식 ReplaceFileW 실패 분기별 원본 위치만 설명 문서 3절에 정리했다. |
| 6 다른 파일 보호 | 차단. 아래 탐침에서 검사 뒤 백업 이름에 생긴 가짜 외부 파일이 덮인다. 제품에 이 후보를 넣지 않았다. |
| 7 백업 삭제 실패 | 미구현. 저장됨과 정리 오류를 구분해야 한다는 요구만 설명 문서에 적었다. |
| 8·9 외부 변경 거절·속성 보존 | 미구현. |
| 10 감지 | 미구현. |
| 11 다른 프로그램 비간섭 | 미구현. 탐침은 같은 프로세스의 순차 handle 동작이며 별도 프로세스 비간섭 시험이 아니다. |
| 12 실행 맥락 | 아래에 현재 맥락을 기록했다. 두 맥락의 제품 시험은 미실행. |
| 13 결정성·panic 방지 | 제품 미구현, 속성 시험 없음. |
| 14 접점 설명 | 파일은 있지만 설계 중단 기록이다. 공개 표면·목록 한도·소비자 fixture를 갖춘 접점 제안으로 세지 않는다. |
| 15 의존·gate | 의존성 변경 없음. hbs_project 패키지 추가도 보류했다. gate 결과는 아래 원문 참조. |

## 설계 결정과 이유

### 백업 이름의 검사와 사용 사이

공식 [ReplaceFileW 문서](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew)는 이름 세 개를 받으며, 백업 이름의 배타 생성이나 조건부 파일 ID를 인자로 받지 않는다. 지원 플래그에도 기존 백업 이름을 덮어쓰지 않는 선택이 없다. 탐침은 플래그 0, 백업 이름 있음으로 실행했다. 기존 이름 처리의 실제 결과는 관찰로만 다루고, 문서에 없는 동작을 제품의 안전 보장으로 삼지 않았다.

최종 탐침 출력:

```text
{"case":"absent-at-check","success":true,"win32":null,"original":"fake requested","backup":"fake original","replacementExists":false}
{"case":"reserved-share-delete","success":true,"win32":null,"original":"fake requested","backup":"fake original","replacementExists":false}
{"case":"reserved-deny-delete","success":false,"win32":1175,"original":"fake original","backup":"","replacementExists":true}
probe cleanup: no remaining fixture directory
```

첫째는 백업 이름 부재를 검사한 직후 가짜 외부 파일을 놓는다. 둘째는 CREATE_NEW로 자기 예약 파일을 만들고 삭제 공유를 허용한 handle을 계속 보유하지만, 그 이름을 지우고 가짜 외부 파일로 바꾼다. 둘 다 바꾸기는 성공하면서 가짜 외부 파일의 바이트가 원본 바이트로 대체된다. 셋째는 삭제 공유를 금지한 예약 handle을 유지하며, 바꾸기 자체가 1175로 실패한다.

[CreateFileW 문서](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)의 CREATE_NEW와 공유 계약을 후보 설계의 근거로 삼았다. 고유 이름·재검사·ID 확인만으로 검사와 경로 사용을 원자화했다고 주장할 수는 없다. 모든 Windows 해법이 불가능하다고 증명한 것은 아니며, 조사한 후보로 요구를 함께 입증하지 못해 결정을 요청한다.

탐침 작성 중에는 예약 handle을 열어 둔 채 ReadAllText로 결과를 읽어 공유 오류가 난 실행과, 삭제 공유 금지 결과를 32로 예상했으나 실제 1175였던 실행이 있었다. 결과 읽기는 예약 handle을 닫은 뒤 하도록 고쳤고, 최종 문서와 탐침에는 관찰된 1175를 반영했다. 실패했던 실행에서도 finally 정리 후 잔여 fixture는 없다. 탐침을 제품 수용 시험이나 공식 API의 추가 계약으로 계산하지 않는다.

### 현재 실행 맥락

PowerShell 직접 실행, Mandatory Label High(S-1-16-12288). `whoami /priv`에서 SeBackupPrivilege Disabled, SeRestorePrivilege Disabled였다. 권한이나 토큰을 바꾸지 않았고 Git Bash를 통한 별도 맥락은 실행하지 않았다. 제품 패키지가 아직 없으므로 두 맥락의 제품 시험 동등성을 주장하지 않는다.

### 저장 방식과 실패 갈래 표

이 표는 공식 문서에서 확인한 예정 설계이며 구현 결과가 아니다. 항상 백업 이름을 준다.

| 결과 | 디스크에 남는 원본 | 필요한 처리 |
|---|---|---|
| 임시 생성·쓰기·FlushFileBuffers 실패 | 대상 원래 이름 | 원인 반환, 자기 임시 파일만 정리 |
| ReplaceFileW 1175 | 대상 원래 이름 | 임시 정리, 오류 반환 |
| ReplaceFileW 1176 | 백업 이름을 주었으므로 대상 원래 이름 | 임시 정리, 오류 반환 |
| ReplaceFileW 1177 | 지정한 백업 이름 | 실패에 보존 경로를 포함, 백업 삭제 금지 |
| 그 밖의 ReplaceFileW 오류 | 대상 원래 이름 | 임시의 속성·스트림 병합 완료를 가정하지 않음 |
| 바꾸기 성공·백업 삭제 실패 | 새 문서는 대상, 옛 원본은 백업 | 저장됨 + 남은 경로·오류, 재시도 없음 |

### 지킨 성질과 지키지 못한 성질

제품 파일 쓰기를 도입하지 않아 사용자의 TC 파일은 변경하지 않았다. 탐침은 자기 target 아래의 손으로 쓴 가짜 값만 사용했고, 실패해도 finally에서 정확한 파일들과 빈 폴더를 정리한다. 외부 프로세스·실제 에이전트·hilbench·장비를 띄우지 않았다. 화면·창 상태를 읽거나 입력을 합성하지 않았다.

원문 보존, 읽기 오류, byte 기반 외부 변경 비교, 안전한 저장과 속성 계승, 비간섭은 아직 제품 코드로 보이지 못했다. 확인하지 않은 성질을 완료로 보고하지 않는다.

### 시험 폴더의 확인

최종 탐침 뒤 `target/t038-name-race-*` 폴더 수는 0이고, 최초 일회성 탐침의 `target/t038-replace-probe`도 없다. gate 로그와 보고 초안만 target 아래의 커밋하지 않는 생성물로 남긴다. 다른 작업의 시험 폴더는 삭제하지 않았다.

## gate 출력

환경 확인 후 지시서의 gate 명령을 사용했다. 탐침은 설계 조사이며 gate의 제품 검증을 대체하지 않는다.

```text
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-73dab213296141089e62a8ec62070470.json --workspace --all-features --locked --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 2 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

## 접점

접점 2 파일 쪽의 첫 제안은 아직 완료되지 않았다. 설명 문서는 미제안·구현 전 차단임을 맨 위에 표시한다. 다른 모듈의 접점은 변경하지 않았다. 상대 트랙이 사용할 컴파일 표면·fixture는 없다.

## 지시서와 다른 점, 남은 것

수용 기준 구현 전에 결정 6의 보장 경계를 해결하지 못해 blocked로 멈춘다. 브랜치는 지정 기준 커밋 7f07ca00d261db065bb8a7d29cdbc1b8c1396405에서 만들었다. 변경 경로는 허용된 두 파일뿐이다. 이 커밋을 완성된 파일 서비스로 승인해 달라는 요청이 아니다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성·매니페스트·Cargo.lock 변경 없음. 외부 코드 복사 없음. 탐침은 공식 Microsoft API 서명을 보고 직접 작성한 P/Invoke 선언이다. Windows API 근거는 위 링크와 설명 문서에 있다. windows 크레이트를 제품에 추가하지 않았다.

## "연동 미검증"으로 둔 가정

새 hilbench 가정 없음. Windows 백업 이름 충돌 동작은 관찰로 구분했으며 공식 문서에 없는 보장을 제품에 넣지 않았다.

## 매니저에게 요청

**지시서의 대상 파일 경쟁 예외에 임시·백업 이름의 검사 이후 교체 경쟁도 포함되는지 결정해 달라.** 포함한다면, 이미 존재하는 파일은 CREATE_NEW로 보존하면서 이후 경로 교체 경쟁을 보장 밖으로 명시하는 범위로 진행할 수 있다. 포함하지 않는다면, 현재 후보를 채택하지 않고 이름을 원자적으로 예약·교체하는 공식 계약에 근거한 저장 절차를 별도로 승인해야 한다. 이 요구의 해석을 개발자가 임의로 완화하지 않았다.

## 사용자 지시

> [dev-a] T038 r1: D:\hbstudio-wt\coord\tasks\T038-project-files\brief.md를 읽고 수행
