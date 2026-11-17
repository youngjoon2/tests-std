# 모델 계층의 파일 접점 — hbs_project

- 상태: T038 r2의 접점 2 파일 쪽에 T051 r1의 읽기 접근·루트 링크 동작 변경을 제안한다. 공개 타입·시그니처는 그대로다.
- 범위: TC 파일의 목록·읽기·명시적 조건부 저장·호출 시 바깥 변경 감지. 동기 함수이며 호출자가 백그라운드에서 실행한다(PF-3). gpui, 스레드, 타이머, 폴링, 환경 변수·설정 읽기는 없다.
- 문서 원문은 `hbs_doc::Document::as_bytes()`다. 저장 성공은 저장된 바이트의 확인이며, Studio/hilbench 검사나 실행·HW 판정이 아니다(AC-2.6).

## 1. 표면과 호출 순서

| 표면 | 반환·의미 |
|---|---|
| `list_directory(&Path)` | `DirectoryListing { path, entries, truncated }`. 한 폴더의 제한된 목록 |
| `open_file(&Path)` | `OpenedFile { document, disk }`. UTF-8 문서와 읽은 디스크 스냅샷 |
| `detect_change(&DiskSnapshot)` | `Detection`: Unchanged / Changed / Deleted / KindChanged / Unreadable |
| `save_file(&DiskSnapshot, &Document)` | `Result<Saved, SaveError>`. 그 관찰 상태와 같을 때만 저장 |
| `DiskSnapshot::path()/state()` | 불변 경로·관찰값 조회. 스냅샷은 IO만 만들며 호출자는 Clone할 수 있다 |
| `fixtures::MIXED_TC`, `PLAIN_TC` | 소비자용 손으로 쓴 가짜 바이트. BOM·혼합 줄바꿈·한글·빈 행·주석·깨진 행 포함 |

1. 폴더를 목록으로 읽고 선택한 파일을 연다. 문서를 편집기에 넘기되 `disk`를 저장 기준으로 보관한다.
2. 호출자가 필요할 때 감지를 요청한다. 감지 함수 자체는 디스크에 쓰지 않는다.
3. 사용자의 저장 선택 때 현재 문서와 기준 스냅샷으로 저장한다.
4. `Conflict { observed, cleanup_errors }`면 바깥 변경이다. 새 바이트 또는 지워짐·종류 바뀜을 보여 주고, 문서를 미저장 상태로 유지한다. 사용자가 그 상태에 덮어쓰기를 선택했을 때만 `observed`로 다시 호출한다. 다시 바뀌었으면 또 거절한다.
5. `Ok(Saved)`일 때만 저장 기준을 `saved.disk`로 갱신한다. `remaining_backup`이 있으면 저장됨과 함께 남은 백업 경로·원인을 보여 준다. 실패를 저장됨으로 바꾸지 않는다.

새 파일 만들기·다른 이름으로 저장은 없다. Missing/폴더/링크 스냅샷으로 재호출해도 그것을 파일로 바꾸지 않는다. 오류는 타입으로 구분하며 메시지 문자열로 분기하지 않는다. Win32 오류는 코드와 원문 메시지, 작업, 경로를 가진다. 비 UTF-8은 `ParseError::InvalidUtf8 { valid_up_to, error_len }`를 그대로 보존하며 문서를 만들지 않는다.

경로는 호출 시 절대 경로로 고정한다. 드라이브 상대 경로(`X:파일`), 부모 이동(`..`), 장치 namespace·예약 장치 이름, ADS, wildcard, NUL, 끝 점·공백처럼 파일 접점에서 모호하거나 파일이 아닌 경로는 `InvalidPath`다. 경로의 조상 junction은 고정하지 않는다. 파일 이름은 `OsString`/UTF-16으로 다루며 짝 없는 surrogate도 손실 없이 구분한다. UI는 lossy 문자열을 항목 ID로 쓰면 안 된다. Windows 이외에는 같은 API가 `UnsupportedPlatform` 오류를 주며 다른 저장 방식으로 대체하지 않는다(WU-8).

## 2. 목록의 범위·순서·한도

일반 파일은 확장자 `.csv`만(ASCII 대소문자 무시) 표시한다. 폴더, symbolic link, junction, 그 밖의 reparse 종류는 항목으로 보이고 따라 내려가지 않는다. 숨김·시스템 항목도 표시한다. 사용자가 목록 대상으로 준 루트가 폴더를 가리키는 junction/폴더 symbolic link이면 대상 폴더의 목록을 낸다(T051 결정 3). 루트가 파일이면 종류가 담긴 오류, 링크 대상이 없으면 OS 코드·메시지가 담긴 오류다. 반환 경로는 호출자가 고른 루트이며 대상의 정규 경로로 바꾸지 않는다. 부모 경로 안의 junction을 고정하거나 거부하는 기능은 아니다. 루트 대상 확인에는 링크를 따라가는 [std::fs::metadata](https://doc.rust-lang.org/std/fs/fn.metadata.html)를 쓰며, 목록 안 항목의 분류는 기존 검색 자료를 그대로 쓴다.

이름의 UTF-16 코드 단위 오름차순, 대소문자 구별, locale 무관이다. 원래 이름을 바꾸지 않는다. `MAX_DIRECTORY_ENTRIES = 4096`은 메모리 상한(ST-3)이다. 전체 열거 중 작은 이름 4096개만 보관하여 반환하고, 그보다 많았으면 `truncated = true`다. 한도는 반환·보관 항목 수이며 열거 시간의 한도가 아니다. 시험에서는 비공개 함수의 작은 한도로 같은 알고리즘을 확인한다.

Win32 검색 handle만 열고 폴더를 잠그는 handle은 유지하지 않는다. 파일 종류·속성은 열거 당시 관찰이다. 열거 중 외부 변경이 있으면 트랜잭션 스냅샷이 아니며, 열거 오류를 빈 목록으로 바꾸지 않는다. 근거: [FindFirstFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-findfirstfilew), [FindNextFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-findnextfilew), [WIN32_FIND_DATAW](https://learn.microsoft.com/en-us/windows/win32/api/minwinbase/ns-minwinbase-win32_find_dataw).

## 3. 디스크 상태·읽기·감지

`DiskState`는 Missing / Other(종류·속성) / File(종류·내용)이다. File은 원문 바이트 `Arc<[u8]>`, 크기, 생성·수정 시각, 원시 속성 비트, 볼륨·파일 ID, hard link 수를 담는다. 시간은 Windows FILETIME의 1601년부터 100ns tick이다. 해석되지 않은 OS 관찰값이며 문서 revision과 다르다. 종류가 바뀌었으면 먼저 Other로 반환하므로 새 junction 너머를 읽지 않는다.

일반 파일을 읽을 때 백업 의도(`FILE_FLAG_BACKUP_SEMANTICS`)를 주지 않는다. 공유 READ|WRITE|DELETE를 허용하고 GENERIC_READ 접근만 요청한다(T051 결정 1). 파일 열기, 바깥 변경 감지, 저장 전 비교와 저장 후 확인 읽기 모두 이 방식이다. 다른 handle이 READ 공유만 또는 READ|WRITE 공유만 허용해도 읽기·감지는 가능하다. 파일 DELETE와 부모의 FILE_DELETE_CHILD를 함께 거부한 ACL에서도 읽기 권한이 있으면 읽는다. 공유를 전혀 허용하지 않는 handle은 읽기·감지·저장 모두 코드 32와 원문 메시지가 있는 오류다. ACL을 우회하거나 권한·토큰을 바꾸지 않는다. 링크인 파일의 최초 열기는 대상 바이트를 읽지만 저장은 거절한다. hard link가 여럿인 파일도 읽기는 하고 저장은 거절한다(T038 결정 8).

저장은 내용 비교와 별도로 대상의 GENERIC_READ|DELETE 접근을 공유 READ|WRITE|DELETE로 검사한다. 임시 작성 전과 바꾸기 전의 두 검사이며, handle은 즉시 닫는다. 다른 handle이 지우기 공유를 막거나 ACL이 지우기를 거부하면 이 검사에서 실패하고 원본은 그대로다. 이 검사는 이후의 접근 가능성까지 예약하지 않는다. 실제 바꾸기는 [ReplaceFileW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew)가 수행하며 대상 접근은 GENERIC_READ·DELETE·SYNCHRONIZE, 공유는 READ|WRITE|DELETE다. 바꾸기 직후 새 파일을 지우기 공유 없이 열어도 READ 공유를 허용했으면 확인 읽기는 성공하여 `Saved`다. 공유를 전혀 허용하지 않아 확인 읽기가 실패하면 기존처럼 `Failed`와 원본 백업의 위치·읽기 원인을 돌려주며 백업을 남긴다(T051 결정 2).

감지는 종류와 바이트를 비교한다. 시각·파일 ID만으로 변경 여부를 판정하지 않는다. 수정 시각만 바뀌고 바이트가 같으면 Unchanged, 바이트를 바꾼 뒤 수정 시각을 되돌리면 Changed다. 현재 바이트가 비 UTF-8이어도 비교 자료로 반환하며 임의 변환하지 않는다. 현재 내용을 읽지 못하거나 너무 크면 Unreadable에 원인이 있다. 읽기·감지·저장은 내용 크기 `MAX_FILE_BYTES = 16 MiB` 하나를 공유한다. 큰 파일을 앞부분의 문서로 만들지 않는다. 이 값은 계획 5.5의 1만 행 열기+해석+계획 100ms 목표에 따른 지시서의 메모리 한도이며 성능 달성을 뜻하지 않는다. 읽는 중 커져도 한도+1까지만 읽어 거절한다.

근거: [CreateFileW의 공유·접근·CREATE_NEW 계약](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew), [GetFileInformationByHandle](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfileinformationbyhandle).

## 4. 저장 절차와 이름

1. 최신 바이트를 읽어 기대 스냅샷과 비교한다. 종류·hard link 수·읽기 전용 속성과 교체에 필요한 접근도 확인한다.
2. 같은 폴더에 `원래이름의앞80UTF16단위.hbstudio-GUID.tmp`와 같은 stem의 `.bak` 이름을 고른다. `.csv`로 끝나지 않는다. GUID는 [CoCreateGuid](https://learn.microsoft.com/en-us/windows/win32/api/combaseapi/nf-combaseapi-cocreateguid)로 얻고 실패는 원인과 함께 반환한다. 고유 이름은 원자적 경로 예약의 증명이 아니다.
3. 백업 이름 부재를 확인하고 임시는 `create_new`로만 만든다. 어느 이름이든 이미 있으면 오류로 끝내며 다른 이름을 고르거나 재시도하지 않는다. 그 기존 파일은 지우거나 덮어쓰지 않는다.
4. 원문 바이트를 쓰고 숨김·시스템 속성을 임시에 명시적으로 적용한 다음 [FlushFileBuffers](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers)로 디스크에 내린다. 읽기 전용 원본의 속성은 풀지 않는다.
5. 임시 handle을 닫고 대상의 바이트·종류·속성·hard link 수와 교체 접근을 다시 검사한다. 사용 직전 임시의 ID·바이트와 백업 이름 부재를 확인한다.
6. 백업 이름을 반드시 준 `ReplaceFileW`를 flags=0, reserved=null로 한 번 호출한다. ACL/merge 오류를 무시하는 플래그는 없다.
7. 대상 자리의 실제 바이트를 새로 읽어 문서 바이트와 같은지 확인한다. 다르거나 읽지 못하면 실패이며 백업을 지우지 않는다. 새 파일 ID·메타데이터는 이 읽기에서 얻는다.
8. 일치할 때만 백업의 원본 ID를 확인하고 한 번 삭제한다. 삭제 실패는 `Saved.remaining_backup`의 경로와 원인이다. 기다리거나 반복하지 않는다.

실패 시 임시 이름은 확인 시점에 자기 파일 ID와 맞을 때만 정리한다. 그 시점에 다른 ID·링크이면 삭제하지 않고 `cleanup_errors`에 남긴다. 확인과 경로 삭제 사이의 교체 경쟁은 6절의 보장 밖이다. 임시를 잠그는 외부 handle·권한 변화로 삭제가 불가능해도 같은 결과로 알린다. 원본 백업은 실패 정리 대상으로 쓰지 않는다. 일반적인 실패에서는 임시·백업이 남지 않지만, 원본을 백업으로 보존해야 하는 아래 분기는 다르다.

## 5. 실패 갈래와 남는 파일

`SaveError::Failed`는 `cause`, `original_path`, `cleanup_errors`다. 대상 경로가 외부에서 이미 지워지거나 바뀐 경우에는 그 관찰이 `Conflict`에 있다. 외부가 옮기거나 지운 원본을 이 모듈이 복원한다는 의미가 아니다.

| 단계·결과 | 원본 위치 | 임시·백업과 반환 |
|---|---|---|
| 읽기/검사/임시 생성·쓰기·flush 실패 | 대상 원래 이름 | 생성한 임시만 정리, 원인 반환 |
| 임시 작성 중 외부 변경 | 외부 변경된 대상; 외부가 옮긴 원본은 옮긴 자리 | 새 관찰을 Conflict로 반환, 자기 임시 정리 |
| ReplaceFileW 1175 | 대상 원래 이름 | 자기 임시 정리, 원인 반환 |
| ReplaceFileW 1176 | 백업 이름을 주므로 대상 원래 이름 | 자기 임시 정리, 원인 반환 |
| ReplaceFileW 1177 | 지정한 백업 이름 | 백업 유지, original_path에 백업, 자기 임시 정리 |
| 그 밖의 ReplaceFileW 실패 | 대상 원래 이름 | 자기 임시 정리. 속성·스트림 병합 완료는 가정하지 않음 |
| 바꾸기 성공 후 바이트 불일치/확인 불가 | 지정한 백업 이름 | 백업 유지, original_path와 불일치/읽기 원인 반환 |
| 바꾸기·검증 성공 후 백업 정리 실패 | 새 문서는 대상, 옛 원본은 백업 | Saved와 remaining_backup의 경로·원인 |
| 전원 끊김·프로세스 종료·조상 경로 외부 이동 | 중단 단계의 대상 또는 백업, 외부 이동 시 그 이동된 폴더 | 자동 복구·자동 삭제 없음. 위 이름 규칙의 임시/백업이 남을 수 있음 |

1175·1176·1177 및 기타 오류의 원본 위치는 [ReplaceFileW 공식 Return value 계약](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew)에 따른다. 1175·1176·1177 각각을 OS에서 강제로 재현했다고 주장하지 않는다. 시험은 실제 잠금 실패를 만들고, OS가 주는 코드를 원인으로 유지한다. 문서에 없는 기존 백업 덮어쓰기 결과를 시험 기대값으로 삼지 않는다.

원본에서 이어받는 공식 계약은 생성 시각, 짧은 이름, 객체 ID, DACL, 보안 리소스 속성, 암호화·압축, 새 파일에 없는 이름 붙은 스트림이다. 파일 ID는 새 파일의 것으로 바뀐다. 숨김·시스템 속성은 명시적으로 임시에 설정한다([SetFileAttributesW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-setfileattributesw)). 생성 시각·숨김·시스템·대체 스트림은 실제 파일 시험으로 확인한다. ACL의 모든 조합·암호화·압축·보안 리소스 속성은 독립 재현하지 않았으며 공식 계약을 근거로 한다. 수정/접근 시각, archive 등 모든 비트, 파일 ID의 동일성은 보장하지 않는다. 원본의 hard link가 여러 개면 저장 자체를 거절한다.

## 6. 보장하지 않는 것

- 대상 파일의 마지막 확인과 바꾸기 사이에 외부 프로그램이 그 대상을 다시 바꾸는 경쟁은 원자적 compare-and-swap이 아니다. 그 외부 변경을 감지해 모두 거절한다고 보장하지 않는다.
- **임시·백업 이름도 확인과 바꾸기 사이에, 다른 프로그램이 정확히 그 이름을 만들거나 바꿀 수 있다.** 확인 시 이미 있던 파일은 보호하지만 확인 이후의 이 경쟁은 T038 r2 결정 1의 보장 밖이다. 확인은 사용 직전에 하고 GUID로 우연한 이름 충돌을 줄인다.
- **정리에도 ID 확인과 경로 삭제 사이의 틈이 있다.** 저장 성공 뒤 백업을 지울 때와 실패 뒤 임시를 지울 때, 파일 ID를 확인한 handle을 닫고 경로로 삭제한다. 그 사이 외부 프로그램이 기존 파일을 치우고 정확히 그 이름에 자기 파일을 놓으면 그 파일이 삭제될 수 있다. 임시 생성 직후 ID 조회 자체가 실패한 드문 갈래도 handle을 닫고 임시 경로를 삭제하므로 같은 한계가 있다. T051 결정 4에 따라 이 경쟁은 보장 밖으로 둔다. 이유는 짧은 틈에 GUID가 포함된 정확한 이름을 쓰는 일이 의도적 개입 없이는 일어나기 어렵기 때문이다. ID 확인과 GUID는 위험을 줄이지만 원자적 삭제를 보장하지 않는다.
- r1 탐침의 **관찰**: 부재를 확인한 백업 이름에 뒤늦게 놓인 가짜 외부 파일이 ReplaceFileW 성공 후 원본 바이트로 덮였다. 삭제 공유가 있는 예약 파일도 같은 관찰이었고, 삭제 공유를 금지하면 1175로 실패했다. 이것은 High/백업·복원 권한 Disabled인 한 환경의 관찰이다. 공식 문서는 기존 백업 이름을 배타적으로 예약하는 선택을 제공하지 않으며, 그 이름이 덮인다는 관찰을 공식 보장이나 시험 기대값으로 승격하지 않는다. 탐침 스크립트는 제품 패키지에서 제거했다.
- r2 결정 2에 따라 임시가 바꿔치기되어 **대상 바이트가 요청 문서와 다르면 실패하고 원본 백업을 남긴다**. 이 검사는 원본 보존을 위한 것이며, 위 틈에 다른 프로그램이 만든 임시·백업 이름의 파일까지 보호하지는 못한다. 시험은 임시를 마지막 확인 뒤 교체하여 불일치, 백업 원문, 오류 원인과 경로를 함께 단정한다.
- 확인한 뒤 또 외부에서 대상이나 백업 자체를 지우는 행동까지 막지 않는다. 저장 결과는 검증한 시점의 관찰이다. 공격자가 모든 파일을 계속 바꾸는 조건, 조상 폴더의 교체·junction 전환, 전원 차단의 전체 파일 시스템 복구는 이 접점의 계약이 아니다. 이 모듈은 조상을 잠그지 않는다.
- 읽는 동안 외부가 같은 handle의 파일을 수정할 수 있으므로 읽기 전체의 원자적 스냅샷도 보장하지 않는다. 한도는 적용하고, 저장 전에 다시 읽어 비교한다.
- 저장 성공은 실행이나 판정의 성공이 아니다. 감지를 부르지 않아도 변경이 알려지는 것도 아니다. Unchanged는 관찰 사이에 누군가 쓰고 되돌린 적이 없다는 뜻이 아니다. 목록은 모든 확장자·한도 밖 항목을 담지 않는다.
- Windows 파일 symlink 생성은 권한에 따라 갈려 자동 시험에서 만들지 않는다. junction·hard link로 권한에 기대지 않는 계약을 고정한다. 파일 symlink 최초 읽기와 저장 거절은 코드의 reparse 분기로 제공하며 별도 환경 검증이 남는다.

## 7. 모델 계층 보장과의 대조

| `interfaces.md` 4.2의 보장 | 이번 파일 접점 |
|---|---|
| 포그라운드 상태 변경, 뷰의 잠금·스레드·경로 은닉 | 동기 IO만 제공. 다음 서비스 계층이 백그라운드에서 호출하고 UI 상태를 적용해야 함 |
| 요청 revision 연결·변경 알림·현재/낡음 | 후속 서비스 작업. DiskSnapshot은 revision이 아님 |
| 계획·Studio 검사 최신 승리, 재계산 표시 | 범위 밖 |
| 외부 결과 보존과 낡음 표시 | 범위 밖 |
| 공유 선택·이동 | 범위 밖 |
| 숨은 자동 저장 없음, 저장 실패의 원인·미저장 유지 | 명시 호출과 Saved/Conflict/Failed를 제공. 호출자가 성공 때만 저장 기준을 갱신 |
| 검사·실행은 저장 파일 대상, 실행 시작 바이트 보관 | 파일 스냅샷은 제공. 검사·실행 연결과 기록은 범위 밖 |
| 공유 상태만 모델 계층에 둠 | 상태 저장 서비스 없음. 호출자가 스냅샷을 소유 |

## 8. 검증의 위치

`src/windows/tests.rs`와 `src/windows/tests/followup.rs`에 수용 계약 시험이 있다. 작은 임의 바이트·짝 없는 UTF-16 이름, 실제 공유 잠금, 읽기 전용, hard link, junction, BOM/혼합 줄바꿈, 확인된 충돌의 재거절, 수정 시각 독립 비교, 대체 스트림과 속성 계승을 다룬다. `tests/peer.ps1`은 시험이 띄우는 창 없는 가짜 파일 작업 프로세스로, 목록·읽기·감지·저장의 실행 중 부모와 조상 안에서 옮겨 넣기·이름 변경을 실제로 수행한다. 대기는 process handle 사건에 10초 한도가 있고 sleep·폴링이 없다. 함수 반환 후 파일·부모 이름 변경도 단정한다. 시험 폴더는 worktree `target` 아래에서 새로 배타 생성하고 실패해도 RAII로 정리한다.

`tests/delete-acl.ps1`은 시험이 만든 파일의 DELETE와 그 부모의 FILE_DELETE_CHILD만 거부한다. DACL을 변경 전에 보관하고 RAII에서 복원하며, 복원 뒤 실제 삭제까지 단정한다. 제품 코드는 권한을 조절하지 않는다. 폴더 링크 시험은 별도 symlink 권한이 필요 없는 junction으로 수행했다. 폴더 symbolic link는 같은 루트 처리 분기를 쓰지만 실제 생성 시험은 하지 않았다.

### 긴 경로의 관측(T051 결정 5)

Windows 11, Rust 1.98.1 MSVC의 PowerShell 직접 실행에서 아래를 확인했다. High/SeBackupPrivilege·SeRestorePrivilege Disabled인 gate와 두 권한을 Enabled로 둔 별도 실행 모두 패키지 시험 21개가 통과했고 긴 경로 결과도 같았다. 권한 조정은 별도 시험 실행기의 토큰에만 적용하고 종료 전에 복원했다. 길이는 NUL과 `\\?\` 접두사를 제외한 UTF-16 코드 단위다. 대상 이름은 8단위이고 부모는 각각 241/271단위다. 임시·백업은 원래 이름에 50단위가 붙어 300/330단위다. 이름 한 성분은 255단위보다 작게 만들었다.

| 대상 길이·경로 형식 | 목록 | 읽기 | 저장 |
|---|---|---|---|
| 250, 일반 경로(임시·백업만 260 초과) | 성공 | 성공, 바이트 동일 | 임시 속성 설정 오류 3. 원본·다른 파일 그대로, 임시·백업 없음 |
| 280, 일반 경로(대상·부모도 260 초과) | 열거 오류 3, 원문 메시지 반환 | 성공, 바이트 동일 | 임시 속성 설정 오류 3. 원본·다른 파일 그대로, 임시·백업 없음 |
| 250/280, 명시적 `\\?\` 경로 | 성공 | 성공, 바이트 동일 | 성공, 요청 바이트 동일, 임시·백업 없음 |

이 표는 이 PC의 관측이며 모든 Windows 실행 설정에 대한 보장이 아니다. 자동 시험은 목록·저장의 성공 또는 코드·메시지가 있는 실패를 허용하되, 성공 시 내용과 목록, 실패 시 원본, 모든 경우 이웃 파일과 정리 결과를 단정한다. 읽기는 네 경우 모두 성공을 고정했다. 직접 호출하는 Windows API에 전달할 경로를 자동으로 확장 경로로 바꾸거나 실패 뒤 다른 방식으로 재시도하지 않는다. [CreateFileW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)와 [ReplaceFileW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew)의 경로 제한 설명과 별개로, 각 함수가 실제로 성공하는지는 위 시험으로 확인했다.

API 호출마다 코드에 공식 근거와 unsafe 전제를 적었다. 일반 의존은 hbs_doc과 Windows 대상 windows 0.62.2뿐이며 새 외부 패키지는 없다. 실제 hilbench·장비·AI 에이전트는 실행하지 않는다. 새 hilbench 가정도 만들지 않는다.
