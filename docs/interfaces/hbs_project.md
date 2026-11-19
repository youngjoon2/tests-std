# 모델 계층의 파일·문서·실행 상태 접점 — hbs_project

- 상태: T038 r2·T051 r1의 파일 접점과 T053의 `run` 실행 상태에 T061 r2의 gpui 서비스를 더하는 제안이다. 기존 파일 공개 타입·시그니처는 그대로이며, 실행 시작 입력과 현재/낡음 판정의 변경은 9.1·9.6절에 적었다. T063은 전송 종료 신호를 기존 변경 통지에 연결하여, 사건 없는 종료도 포그라운드에 게시한다(10.6절).
- 범위: TC 파일의 목록·읽기·명시적 조건부 저장·호출 시 바깥 변경 감지, 열린 문서의 공통 편집 이력·미저장·파생 계획과 Studio 검사·공유 선택, 작업 폴더별 MCP mock 실행 상태다. 파일 IO와 편집·해석·계획·조회는 gpui 백그라운드에서 수행하고 준비된 상태를 포그라운드 엔터티에 게시한다(PF-3, T061 v2 결정 3). 자체 실행기·스레드·타이머, 환경 변수·설정 읽기는 없다. 실행 상태는 9절, gpui 서비스와 호출 순서는 10절이다.
- 문서 원문은 `hbs_doc::Document::as_bytes()`다. 저장 성공은 저장된 바이트의 확인이며, Studio/hilbench 검사나 실행·HW 판정이 아니다(AC-2.6).

## 1. 표면과 호출 순서

| 표면 | 반환·의미 |
|---|---|
| `list_directory(&Path)` | `DirectoryListing { path, entries, truncated }`. 한 폴더의 제한된 목록 |
| `open_file(&Path)` | `OpenedFile { document, disk }`. UTF-8 문서와 읽은 디스크 스냅샷 |
| `detect_change(&DiskSnapshot)` | `Detection`: Unchanged / Changed / Deleted / KindChanged / Unreadable |
| `save_file(&DiskSnapshot, &Document)` | `Result<Saved, SaveError>`. 그 관찰 상태와 같을 때만 저장 |
| `observe_file(&Path)` | 해석 없이 정확한 바이트·부재·종류를 관찰한다. 일반 파일 이외의 항목을 따라 읽지 않는다 |
| `create_file(&Path, &[u8])` | `Result<Saved, SaveError>`. 새 파일 하나를 배타 생성하고 flush·실제 바이트 확인. 이미 있으면 거절 |
| `DiskSnapshot::path()/state()` | 불변 경로·관찰값 조회. 스냅샷은 IO만 만들며 호출자는 Clone할 수 있다 |
| `fixtures::MIXED_TC`, `PLAIN_TC` | 소비자용 손으로 쓴 가짜 바이트. BOM·혼합 줄바꿈·한글·빈 행·주석·깨진 행 포함 |

1. 폴더를 목록으로 읽고 선택한 파일을 연다. 문서를 편집기에 넘기되 `disk`를 저장 기준으로 보관한다.
2. 호출자가 필요할 때 감지를 요청한다. 감지 함수 자체는 디스크에 쓰지 않는다.
3. 사용자의 저장 선택 때 현재 문서와 기준 스냅샷으로 저장한다.
4. `Conflict { observed, cleanup_errors }`면 바깥 변경이다. 새 바이트 또는 지워짐·종류 바뀜을 보여 주고, 문서를 미저장 상태로 유지한다. 사용자가 그 상태에 덮어쓰기를 선택했을 때만 `observed`로 다시 호출한다. 다시 바뀌었으면 또 거절한다.
5. `Ok(Saved)`일 때만 저장 기준을 `saved.disk`로 갱신한다. `remaining_backup`이 있으면 저장됨과 함께 남은 백업 경로·원인을 보여 준다. 실패를 저장됨으로 바꾸지 않는다.

새 파일 만들기는 별도 `create_file`로 한다(15절의 가져오기 원천·없는 생성 CSV). 다른 이름으로 저장은 없다. `save_file`에 Missing/폴더/링크 스냅샷으로 재호출해도 그것을 파일로 바꾸지 않는다. 오류는 타입으로 구분하며 메시지 문자열로 분기하지 않는다. Win32 오류는 코드와 원문 메시지, 작업, 경로를 가진다. 비 UTF-8은 `ParseError::InvalidUtf8 { valid_up_to, error_len }`를 그대로 보존하며 문서를 만들지 않는다.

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

`create_file`은 1절과 같은 경로 검사를 거쳐 `create_new`로만 예약하고, 쓰기·flush 후 경로를 다시 읽어 자기 파일 ID와 전체 바이트를 확인한다. 기존 항목은 `NameOccupied`이며 덮거나 지우지 않는다. 내용 크기 한도는 같은 `MAX_FILE_BYTES`다. 새 파일 쓰기·확인 실패는 자기 ID인 파일만 정리하고 원인과 정리 실패를 `SaveError::Failed`에 담는다. 파일 ID 조회 자체의 실패와 ID 확인 뒤 경로 삭제의 경쟁은 6절의 임시 파일과 같은 한계다. 새 파일 생성은 다른 이름의 임시나 백업으로 대신하지 않는다.

## 5. 실패 갈래와 남는 파일

`SaveError::Failed`는 `cause`, `original_path`, `cleanup_errors`다. 대상 경로가 외부에서 이미 지워지거나 바뀐 경우에는 그 관찰이 `Conflict`에 있다. 외부가 옮기거나 지운 원본을 이 모듈이 복원한다는 의미가 아니다.

새 파일의 `original_path`는 요청한 경로이며 이전 원본이 있었다는 뜻이 아니다. 생성 전 실패는 아무것도 만들지 않는다. 생성 후 실패는 자기 파일의 정리를 시도하고, 다른 ID로 바뀌었거나 정리할 수 없으면 해당 원인을 `cleanup_errors`로 남긴다. `Ok(Saved)`는 실제 바이트 확인까지 성공한 경우뿐이고 새 파일에는 `remaining_backup`이 없다.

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

| `interfaces.md` 4.2의 보장 | 파일·문서·실행 상태 접점 |
|---|---|
| 포그라운드 상태 변경, 뷰의 잠금·스레드·경로 은닉 | `OpenDocument`·`DerivedModel`·`SelectionModel`·`RunService`의 준비된 상태와 별도 알림. 파일 IO·편집 적용·계산은 백그라운드. 실행 연결의 사건 없는 종료도 독립된 전송 종료 신호로 통지(10.6절) |
| 요청 revision 연결·변경 알림·현재/낡음 | `RevisionStamp`의 문서·Editor 수명·revision 공통 판정. `OperationReceipt`와 `DocumentEvent`가 요청과 게시 revision을 함께 전달. DiskSnapshot은 revision이 아님 |
| 계획·Studio 검사 최신 승리, 재계산 표시 | `DerivedModel`의 실행 중 한 계산과 교체 가능한 최신 입력. 마지막 적용 결과·입력 stamp·catalog 세대와 `is_updating`을 함께 제공 |
| 외부 결과 보존과 낡음 표시 | `RevisionBound<T>`는 값과 요청 stamp를 유지. 실행 응답·원문·요약은 `RunRecord`에 보존하고 같은 판정 사용. hilbench 검사·AI 대화·디버그 결과의 실제 연결은 범위 밖 |
| 공유 선택·이동 | 프로젝트 하나의 `SelectionModel`. 행 ID 유지·사라짐·Editor 교체 구분, 네 조회 결과와 미확정 오류 보존. 모호하면 선택 유지 |
| 숨은 자동 저장 없음, 저장 실패의 원인·미저장 유지 | 명시적 `Save`만 실행. 성공 시 저장한 스냅샷을 기준으로 갱신하고, 실패·충돌은 기준과 원인을 유지. 저장 중 편집은 완료 뒤에도 미저장으로 남음 |
| 검사·실행은 저장 파일 대상, 실행 시작 바이트 보관 | mock 시작 전에 저장 스냅샷과 편집본을 비교하고 바깥 변경을 감지. 시작 당시 저장 바이트를 상태 파일에 보관. 검사 연결은 범위 밖 |
| 공유 상태만 모델 계층에 둠 | `Project`가 열린 문서·명령 지식·선택·연결된 실행 서비스를 소유. 패널 고유 상태와 UI 조립은 범위 밖 |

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

파일 API 호출마다 코드에 공식 근거와 unsafe 전제를 적었다. 파일 구현은 hbs_doc과 Windows 대상 windows 0.62.2를 사용한다. T053의 실행 서비스에는 승인된 hbs_hilbench·hbs_rpc·futures·serde_json 의존을 더한다. 실제 hilbench·장비·AI 에이전트는 실행하지 않는다. 새 hilbench 가정도 만들지 않는다.

## 9. MCP mock 실행 상태 (T053 제안)

실행별 5단계 결과 상태와 사용자가 고른 RESULT의 메모리 보관·행 연결은 20절을 본다.

`hbs_project::run`은 접점 7의 한 번짜리 요청을 작업 폴더의 상태·보관·관찰 규칙으로 묶는다. 실제 실행과 도구·응답 해석은 계속 `hbs_hilbench`가 맡고, 프로세스·전송은 접점 10을 쓴다. hardware·Batch 시작, 진행 위치의 화면 표시, RESULT 행 대응, artifact/log 취득은 없다. `INTEGRATION_NOTICE`는 **연동 미검증**이며 `RunRecord::contracts()`와 기능별 `Feature::contracts()`의 근거도 확정으로 올리지 않는다.

근거는 문서 04 §3 L40~42·§5 L74~80·§6 L84~90, 문서 05 §4~5, I3·I7·I9, RUN-1~5, HC-168·215~224와 T053 결정 1~8이다. 아래 저장 방식·1초 간격·재연결 정책은 Studio의 결정이며 hilbench의 보장이 아니다.

### 9.1 공개 표면과 호출 수명

| 표면 | 계약 |
|---|---|
| `RunModel::open(workspace, state_directory)` | `(RunModel, EventDriver)`. 명시한 상태 폴더에서 기록을 읽고 작업 폴더별 소유권을 확보한다. 저장 오류도 모델의 `storage_error()`와 observer에 남긴다. 연결·시작은 하지 않는다 |
| `workspace()`, `records()`, `record(RunId)` | 작업 폴더와 실행 기록의 읽기 전용 관찰. 로컬 `RunId`는 hilbench의 불투명한 `JobId`와 다르다 |
| `observer()` → `RunObserver` | `snapshot()`으로 기록·저장 오류, `connection()`으로 별도의 연결 상태를 읽는다. 모델의 요청 future가 응답을 기다리는 동안에도 읽을 수 있다. `changes()`가 주는 `RunChanges::changed().await`는 두 스냅샷을 다시 읽도록 깨운다. 여러 변화는 합쳐질 수 있으며, 사건 없는 전송 종료도 같은 통지를 깨운다(10.6절) |
| `connect(executable).await` | 명시적 사용자 연결 동작. 이전 세션을 닫고 회수한 뒤 같은 workspace로 한 세션을 연결·준비한다. job 조회·시작은 보내지 않는다 |
| `start_availability(disk, document)` | 저장본 일치·바깥 변경·보관 기록의 차단·연결·시작 기능을 확인한다. 실패 원인을 `RunError`로 구분하며 요청은 보내지 않는다. T061에서 `&Editor` 대신 게시된 `&Document`를 받도록 바뀜 |
| `start(disk, document, stamp, MockRun, now)` | 같은 `DocumentSnapshot`의 문서와 `RevisionStamp`를 받아 소스 스냅샷을 소유하는 future를 반환한다. 첫 poll에서 바깥 변경을 다시 확인하고, intent를 저장한 뒤 시작을 한 번 보낸다. `Ok(RunId)`가 Started를 뜻하지는 않는다. 해당 기록의 `start`를 확인한다 |
| `query_due(now)` / `poll_job(now).await` | 호출자가 준 단조 시각으로 조회 필요를 판별한다. 필요할 때만 한 번 조회하며, 이번 응답이 terminal이면 요약을 한 번 시도한다 |
| `stop_observing()` | 조회를 멈추고 job·기록을 남긴다. 취소를 보내거나 연결을 강제로 끝내지 않는다 |
| `reconnect(executable, id, now).await` | 사용자 동작 한 번에 이전 세션을 회수하고 같은 workspace로 새 세션을 준비하여 보관한 `JobId`를 한 번 조회한다. 시작을 보내지 않는다 |
| C1 뒤의 앱에서 다시 관찰 | 연결 서비스와 `resume_observing(id, now)`를 사용한다. 현재 세션에서만 다시 관찰하는 표면은 22절을 본다 |
| `request_cancel(id)` → `PendingCancel` | 취소 시도 표시를 먼저 저장하고 한 번 큐에 넣는다. 반환 후 모델 borrow가 풀려 취소 응답 대기와 job 조회를 함께 구동할 수 있다 |
| `PendingCancel.await` → `CancelReply`, `finish_cancel(reply)` | 받은 취소 응답을 원래 모델·기록에 적용한다. 다른 모델에는 `WrongModel`, 이미 지운 기록에는 `MissingRun`이며 기록을 다시 만들지 않는다 |
| `cancel(id).await` | 위 취소 요청·응답 적용의 편의 함수. 응답 대기 중 모델을 빌리므로 동시 job 조회가 필요하면 분리된 두 표면을 쓴다 |
| `forget(id)` | 사용자가 고른 기록만 영구 보관에서 해소하고 메모리 목록에서 꺼내 반환한다. 시작·취소를 보내지 않는다 |
| `close().await` | 관찰을 멈추고 stdin 닫기·세션 회수를 기다린다. job 기록은 남고 강제 종료·취소는 없다 |

파일 읽기·감지·상태 기록이 동기 IO이므로 이 표면 전체를 백그라운드 서비스에서 다룬다. `start`가 반환한 future는 문서의 참조를 보관하지 않는다. 호출 때 확보한 저장 소스를 기준으로 요청하고, 그 뒤 편집을 계속할 수 있다. T061에서 `start(disk, &Editor, input, now)`는 `start(disk, &Document, RevisionStamp, input, now)`로 바뀌었다. 문서와 stamp를 다른 게시 상태에서 섞으면 안 된다. `MockRun`의 세 선택값은 호출자가 명시적으로 확정한 것만 준다. 생략·빈 문자열을 구분하며 예시 경로나 값을 채우지 않는다. 전달한 script가 `DiskSnapshot::path()`와 다르면 시작하지 않는다.

그 밖의 `&mut RunModel` 요청 future를 기다리는 동안에는 모델에 또 다른 가변 조작을 할 수 없다. 사용자가 그 작업의 대기를 중단하려면 해당 future를 버린 뒤 관찰 멈춤·닫기 등을 호출한다. 이미 큐에 넣은 요청은 future를 버려도 원격에서 취소되지 않는다. 시작 응답 대기를 버리면 메모리도 `Unknown`으로 바뀌며 intent가 차단을 유지한다. 취소·요약 시도 표시는 남아 다시 보내지 않는다. 취소 응답을 기다리지 않고 조회를 계속할 때는 `request_cancel`을 사용한다. 응답과 EOF를 무시하는 상대에 대한 요청·`close`의 완료 시간은 보장하지 않는다.

### 9.2 상태를 나누는 기준과 전이

시작 상태, job 관찰, Studio 연결, 결과 확인은 별개다. 하나의 성공·실패 상태로 합치지 않는다.

| 입력·관찰 | 보이는 상태·전이 | 새 실행과 영구 기록 |
|---|---|---|
| 저장소·파일·연결·기능 검사 실패 | `RunError`의 사용 불가 이유. TC를 자동 저장하지 않음 | 시작 요청 없음. 손상·읽기 불가 저장소는 닫힌 쪽으로 유지 |
| intent 저장 후 시작 응답 대기 | `StartState::Requesting` | 같은 작업 폴더 차단 |
| 시작됨 | `Started`, 원문 `JobId`·status, `Watching` | 조회로 terminal을 관측하기 전까지 차단 |
| 형태가 맞는 시작 거절(busy 등) | `NotStarted(reason)`와 시작 원문 | intent는 제거. 자동 재시작·기존 실행 종료 없음 |
| 보내기 전 접점 7의 로컬 거절 | `Unavailable(reason)` | 실행이 없으므로 intent는 제거 |
| 시작 결과 불명·시작 응답 대기 포기 | `Unknown`과 있는 증거 | 앱 재시작 뒤에도 차단. 시간 경과·연결 종료로 해소하지 않음 |
| active·모르는 status 조회 | hilbench의 원문 status와 마지막 조회, `Watching` | 계속 관찰. 모르는 값은 active나 terminal로 추정하지 않음 |
| 사용자 관찰 멈춤·기록 복원 | `Stopped` | job·차단 유지. 취소 없음 |
| `unknown_job`·`not_found` | `NotFound(reason)`와 원문 | terminal로 바꾸지 않고 자동 조회를 멈춤. 이전 terminal 관측이 없으면 계속 차단 |
| 연결 EOF·프로세스 끝·수신 큐 초과 등 | `ConnectionState::Disconnected(reason)` | job 상태를 취소·terminal로 바꾸지 않고 기록 유지 |
| 이번 조회가 terminal | `Terminal`, 이후 `ResultState::Requested` | terminal을 먼저 저장. 새 실행 차단은 풀리며 요약 미수집 기록은 남음 |
| 요약 성공 | `Received(Summary(...))`와 사실·이유·어긋남 | 그 실행만 영구 보관에서 해소. 메모리의 결과 기록은 유지 |
| 요약 실패·사용 불가·응답 대기 포기 | 실패 원문/사용 불가 또는 미완료 시도. 복원 뒤 `PreviousAttempt` | 기록 유지. 새 실행이 옛 terminal 기록을 덮지 않으며 요약 재요청 없음 |
| 사용자 `forget` | 반환한 기록을 목록에서 제거 | 그 기록의 차단 해소. 다른 기록과 원격 job은 그대로 |

시작 응답의 status가 terminal이어도 요약에는 조회의 `JobSnapshot`이 필요하다. 따라서 시작 뒤 첫 조회를 한 번 받을 때까지 차단하며, 시작 응답만으로 요약을 요청하지 않는다. 뒤의 조회가 실패하거나 찾지 못함이어도 이미 관측한 terminal의 증거를 지우지 않는다. 다만 그 실패 응답을 새 terminal 관측으로 보아 요약을 호출하지는 않는다.

차단은 `retained && !terminal_observed()`인 기록이 하나라도 있는지로 정한다(T053 결정 4). 다른 작업 폴더의 실행은 막지 않는다. 취소의 결과 불명 자체는 새 차단 사유가 아니다. 아직 terminal이 아닌 기존 job에 대한 차단은 그대로이며, 취소 완료 여부는 후속 조회로만 확인한다(HC-222).

### 9.3 보관 위치·형식·실패

호출자가 상태 폴더의 절대 경로를 준다. 위치를 찾거나 기본값·환경 변수·fallback을 사용하지 않는다(ST-6·FB-4). 폴더가 없으면 그 지정 위치만 만들며, 경로가 없거나 만들 수 없으면 사용 불가다. workspace 자신과 그 아래는 거부한다. 기존 조상을 먼저 정규화하여 junction 때문에 workspace 안에 새 폴더를 만드는 경우도 검사한다. 설정 파일 위치, hilbench state-dir 위치·인자는 이 접점이 정하지 않는다(Q-11).

workspace의 정규 경로 UTF-16LE에 대한 안정 FNV-1a 값으로 `run-<16자리 hex>.json`과 같은 stem의 `.lock`을 쓴다. 해시는 보안 식별자가 아니며 상태 파일 안의 정규 workspace가 일치하는지도 검사하여 충돌 시 사용 불가로 남긴다. `.lock`은 공유를 허용하지 않는 Windows 파일 handle로 소유한다. 같은 상태 폴더의 같은 workspace를 두 모델이 동시에 열 수 없으며, 프로세스가 끝나면 handle 소유권이 풀린다. lock 파일 이름은 삭제·재생성 경쟁을 피하려고 남긴다. Windows 밖에서는 저장을 지원하지 않는다는 오류를 낸다.

Studio JSON 판 1의 내용은 다음이다. hilbench wire 형식을 복제한 구조가 아니며, 인자·응답은 접점 7이 준 원문 문자열로 담는다.

| 범위 | 내용 |
|---|---|
| 최상위 | `format: 1`, 정규 `workspace`, 다음 로컬 ID `next`, 영구 보관할 `runs` 목록 |
| 실행 하나 | `local_id`, `phase`(intent/unknown/job), 확인된 경우만 `remote_id` |
| `source` | 원래 저장 파일 `path`, 정확한 UTF-8 바이트를 담는 `text`, 불투명한 시작 revision 표시 `revision` |
| `input` | `script_path`와 호출자가 준 경우만 `selected_bench`·`selected_image`·`selected_report` |
| 요청 증거 | `start`, `last_query`, `cancel`, `summary`에 있는 경우만 실제 `arguments`, 원래 JSON-RPC `response`, 오류 `detail` |
| 성공한 마지막 조회 | `observed`의 별도 증거. 나중의 조회 실패가 terminal의 근거를 지우지 않음 |
| 한 번만 시도하는 조작 | `cancel_sent`, `summary_sent`. 원격 수신·완료의 증거가 아니라 재전송을 막는 Studio 표시 |

JSON의 생략은 부재이고 null로 바꾸지 않는다. 읽을 때 판·workspace·필수/추가 키·타입·ID 관계·보관 상태의 모순을 검사한다. 중복 키는 모든 객체 깊이에서 거절한다. 보관된 원문은 기존 클라이언트 해석기로 다시 확인하며, 확인된 job이나 terminal을 원문 증거 없이 만들어 내지 않는다. 읽기·쓰기 바이트 한도는 `MAX_FILE_BYTES`(16 MiB), JSON 깊이는 64, 문자열 밖 구조 토큰 한도는 65,536이다. 큰 소스·누적 기록 때문에 이 한도를 넘으면 사용 불가로 남기며 옛 기록을 지우거나 줄이지 않는다.

새 파일은 `create_new`로 예약하여 쓰고 flush한 다음 실제 바이트를 확인한다. 기존 파일의 교체는 4~6절의 `save_file`과 예상 스냅샷 비교를 재사용한다. 쓰기 실패 시 이전 기록은 원래 파일이나 오류에 표시된 백업에 남는다. 백업 정리 실패도 저장소 오류로 드러내며 후속 쓰기를 막는다. 파일을 지울 때도 예상 스냅샷과 현재 바이트가 같은지 확인한다. 확인과 교체·삭제 사이 외부 경쟁, 조상 폴더 교체, 전원 차단은 6절과 같은 보장 밖이다. 오래된 백업으로 자동 복구하여 실행 차단을 풀지 않는다.

깨진 JSON·모르는 판·읽기 불가·외부 충돌은 `StoreError { path, reason, raw }`로 보이고 원 파일을 덮어쓰지 않는다. 원문을 읽을 수 있으면 정확한 바이트를 보존하며 한도 초과나 부분 읽기는 발췌임을 이유에 표시한다. 읽을 수 없는 원문은 없는 그대로다. 잘못된 상태 파일의 복구·삭제는 사용자가 외부에서 명시적으로 처리한 후 모델을 다시 여는 절차이며, 모델이 빈 기록으로 바꾸지 않는다.

### 9.4 기록 순서와 중단 시점

1. 저장 스냅샷과 편집본의 바이트가 같고 바깥 변경이 없음을 확인한다. source 바이트와 revision 표시를 소유값으로 확보한다.
2. 시작 입력·source를 가진 intent를 영구 기록한다. 이 단계가 실패하면 시작을 보내지 않는다.
3. 접점 7의 시작 함수를 한 번 호출한다. 해당 함수는 검증 후 즉시 큐에 넣으므로 실제 송신 arguments를 시작 전에 따로 얻는 공개 표면은 없다.
4. 응답 future가 끝나면 실제 arguments·받은 원문·결과와 확인된 JobId를 기록한다. 시작 거절이나 보내기 전 사용 불가는 실행이 없으므로 intent만 해소한다.
5. terminal 조회를 받으면 그 원문을 먼저 기록한다. 요약 시도 표시를 저장한 다음 요약을 한 번 요청한다. 취소도 시도 표시를 먼저 저장한다.
6. 요약 성공 또는 사용자 해소 때 해당 영구 기록만 제거한다. 남은 기록이 없을 때 상태 JSON 파일을 지우며 lock 파일은 남긴다.

intent를 기록한 직후 실제로 보내기 전에 앱이 끝나면 실행하지 않았어도 다음 열기는 결과 불명으로 차단된다. 반대로 큐에 넣은 뒤 응답·후속 기록 전에 끝나면 실행됐을 수 있지만 실제 인자 원문·응답·JobId는 기록에 없을 수 있다. 둘 다 오래된 intent를 재전송하지 않는 보수적인 규칙이다(I7, 문서 04 §5 L78). 결과 불명의 job을 목록으로 찾아 복구하는 방법은 만들지 않는다(Q-32).

취소·요약도 표시 저장과 송신 사이에 끝나면 실제로 보내지 않은 시도가 남을 수 있다. 재시작은 그 표시를 보존하고 다시 보내지 않는다. 요약 실패한 terminal 기록은 뒤에 새 실행을 시작해도 목록에 남는다. 연결 끊김·관찰 멈춤·앱 종료는 기록을 지우는 사유가 아니다. 시작 확인 뒤 디스크 쓰기가 실패했을 때는 메모리의 더 최신 관찰과 디스크의 보수적인 intent가 다를 수 있으며, 저장 오류가 계속 보인다.

### 9.5 조회·재연결·사건 구동

`now`는 호출자가 같은 단조 시각 기준의 `Duration`으로 준다. `QUERY_INTERVAL`은 1초이며 다음 조회 시각은 요청을 시작하는 호출 시각+1초다(T053 결정 6, Q-58 미확정). 관찰 중이고 아직 terminal을 조회하지 않은 job에서만 `query_due`가 참이다. active나 모르는 status는 관찰을 계속한다. 시작 직후의 첫 조회는 즉시 가능하며, 유휴·관찰 멈춤·찾지 못함·terminal·연결 끊김에서는 자동 조회하지 않는다. 모델에 타이머·sleep·조회 루프가 없고 호출자가 필요할 때 `poll_job`을 구동한다.

앱을 다시 열면 보관한 job은 `Stopped`이며 연결되지 않는다. 다시 관찰하는 사용자 동작은 `reconnect`다. 이전 세션의 stdin을 닫고 회수한 뒤, 내부 `wait_detached`로 그 사건 스트림이 끝까지 소비됐음을 기다린다. 그 후 같은 workspace로 새 세션을 한 번 연결·준비하고 저장한 JobId를 그대로 한 번 조회한다(HC-097·168). 자동 재연결, 시작 재전송, state-dir 인자 추정은 없다. 찾지 못함은 원문과 기록을 남기며 사용자가 다시 관찰하거나 해소할 수 있다.

`EventDriver`는 모델과 별도의 지속 future다. 호출자는 준비·모든 응답 대기·유휴·관찰 멈춤·닫기 중에도 이를 백그라운드 실행기에서 계속 poll해야 한다. 화면 갱신, 프레임 타이머, `query_due`가 참인 때에만 실행하는 작업으로 묶으면 안 된다. driver는 IO·UI callback 없이 사건을 소비하고, 한 poll에서 64개를 처리하면 스스로 다시 깨워 다음 사건을 소비한다. 프레임마다 또는 1초마다 한 번 비우는 방식이 아니다. 실행기의 스케줄링이 무기한 지연되지 않는 것은 호출자의 책임이다.

연결 스냅샷은 최근 사건 16개와 이전 기록에서 제거한 `discarded_events` 수를 가진다. 이것은 모델의 표시 이력 한도이며 접점 10의 수신 큐나 `StderrDropped` 손실 보고와 다르다. 종료 이유는 이력 제거와 별도로 보존한다. `Event::Fault` 하나만으로 연결을 끝난 것으로 추정하지 않으며 독립된 종료 신호, `Ended` 또는 스트림 끝을 확인한다. Fault 뒤 스트림이 먼저 끝나면 `StreamEnded { last_fault }`에 원문 오류가 남는다. QueueFull을 포함한 공식 종료 이유가 신호로 도착하면 `Transport(EndReason)`으로 보존하며, 이후 스트림 끝으로 덮지 않는다. 모델과 `RunObserver`의 `connection()`은 세션의 공식 `end_reason()`도 확인한다. stdout EOF나 Read/Write 오류 뒤 상대가 종료되지 않아 사건 스트림이 계속 열려 있어도 종료 이유를 읽고 변경 통지를 받는다. 관찰자는 weak 소유권으로 세션을 읽으므로 모델이 사라진 뒤 프로세스를 살려 두지 않는다. driver를 버리면 `DriverDropped`가 보이고 새 요청을 받지 않는다. 이 어느 상태도 job의 취소·끝남을 뜻하지 않는다(HC-108).

모델의 응답·저장 상태는 `RunObserver` 스냅샷으로 읽는다. 사건 driver는 그 기록 스냅샷의 잠금을 사용하지 않으므로 느린 UI 갱신이나 요청 결과 적용에 묶이지 않는다. T061의 `RunService`가 driver의 지속 Task 수명, 명시적 서비스 조작의 직렬화, 포그라운드 스냅샷과 변경 알림을 맡는다(10.6절). 조회 간격을 실제 타이머나 화면 조작에 연결하는 일은 실행 패널의 범위다. 전달할 `now`도 그 호출자가 정한다.

### 9.6 실행 소스·결과·검증 경계

`RunSource`는 시작할 때 저장돼 있던 UTF-8 바이트를 별도로 보관한다. BOM·CRLF·혼합 줄바꿈도 JSON 문자열을 다시 UTF-8로 꺼내면 같은 바이트이며, 이후 TC 편집·저장으로 바뀌지 않는다(I9, HC-123). hilbench의 실행 스크립트 복사본 위치를 안다는 의미는 아니다(Q-37). 실행 직전의 감지 뒤 외부 프로그램이 파일을 바꾸거나 hilbench가 나중에 읽는 경쟁까지 잠그지는 않는다.

T061에서 `RunSource::freshness(&Editor)`는 `freshness(&RevisionStamp)`로 바뀌었다. 결과도 실행 전용 `Stale { started_revision }`에서 공통 `revision::Freshness::{Current, Stale}`로 바뀌며, 시작 revision 표시는 `RunSource.revision_label`과 `revision`에 남는다. 생존 중의 `stamp: Some(RevisionStamp)`는 문서 정체성·Editor 수명 정체성·revision 세 값을 공통 함수로 비교한다(10.4절). 같은 바이트라도 편집·undo 후나 새 Editor에서는 낡음이다.

Revision에는 T070에서 사람용 `Display` 표시가 추가되지만 공개 직렬화·복원 표면은 여전히 없다. 현재 실행 기록 구현은 파일에 Debug 표시를 불투명한 문자열로 보관하고 이를 파싱하지 않는다(표시 접점 적용은 별도 작업). 복원된 `RunSource.revision`과 `stamp`는 None이고 항상 낡음이다. 진행과 결과는 동일한 `RunSource`에 연결한다(I3). 파일에 프로세스 수명 안의 정체성 토큰을 저장하지 않으므로 기록 형식 판은 그대로다.

요약 전은 `BeforeSummary`, 응답 대기는 `Requested`, 복원된 이전 시도는 `PreviousAttempt`로 구분한다. 성공 요약에는 원래 job 상태, `ResultSummary.facts`, 이유 목록·획득 불가 정보가 그대로 있다. `run.passed`와 terminal job 상태가 어긋나면 `SummaryDisagreement`를 따로 제공하며 어느 쪽도 고쳐 쓰지 않는다. job 상태 passed·ok:true·종료 코드 0·빈 이유 목록을 종합 PASS로 바꾸는 표면은 없다. 결과는 MCP mock 관찰이며 HW 결과가 아니다.

호출자가 가정하면 안 되는 것:

- 연결 끊김이 job의 끝이거나 취소다.
- 관찰 멈춤·기록 지우기·future 버리기가 원격 취소다.
- 결과 불명이 시간이 지나거나 앱을 다시 켜면 풀린다.
- JobId가 없으면 실행되지 않았고, 보관한 JobId를 찾지 못하면 끝났다.
- job 상태 passed나 이유 목록이 빈 것이 PASS다.
- 상태 폴더나 hilbench state-dir의 실제 위치가 정해져 있다.
- 저장한 revision 표시와 새 Editor의 같은 숫자가 같은 문서 revision이다.
- 응답 future만 poll하면 사건도 소비되거나, `close`가 반드시 끝난다.
- 인자·상태·요약 형태가 실제 hilbench에서 확인됐다. HC-168·215~224는 연동 미검증이다.

실행 서비스 시험은 `src/run/tests.rs`의 test-only 상대와 실제 상태 파일, `src/run/events.rs`의 메모리 사건 스트림, `src/run/codec.rs`·`store.rs`의 손으로 만든 저장 입력을 쓴다. 실제 hilbench·네트워크·장비·추가 프로세스·sleep 없이 요청 수, 주입 시각, 재시작, 손상 원문 불변, 응답 대기 중 사건 소비, 낡음과 결과 어긋남을 검증한다. 파일 접점의 `AclGuard`는 unwind 중 복원 실패가 두 번째 panic이 되지 않도록 원래 panic을 보존하며 정상 종료 중 복원 실패는 계속 시험 실패다.

## 10. gpui 문서·파생·선택·실행 서비스 (T061 r2 제안)

`service`, `derived`, `revision`, `selection`, `run_service` 모듈이 화면이 관찰하는 상태를 제공한다. gpui 엔터티만 사용하고 그리지 않는다. 일반 의존에 추가한 것은 워크스페이스의 gpui와 hbs_plan·hbs_catalog·hbs_agent다. gpui_platform이나 새 실행기는 사용하지 않는다. 기존 동기 파일 API는 1~8절대로 남으며, 아래 서비스가 그 호출을 백그라운드에서 맡는다.

### 10.1 소유권과 뷰의 호출 순서

| 표면 | 계약 |
|---|---|
| `Project::new(root, cx)` | 호출자가 정한 열린 폴더, 열린 문서 목록, 공급받은 명령 지식, 공유 선택 하나를 소유. 생성만으로 파일·hilbench를 읽거나 연결하지 않음 |
| `Project::refresh_directory(cx)` | 백그라운드 목록 조회 후 `directory()`에 `Result<Arc<DirectoryListing>, FileError>`를 게시하는 Task. 오류를 빈 목록으로 바꾸지 않음 |
| `Project::open(path, cx)` | 백그라운드 읽기·해석·Editor 준비 후 `Entity<OpenDocument>`를 반환하는 Task. 상대 경로는 root에 붙이고 절대 경로는 파일 API로 전달 |
| `Project::documents()` / `selection()` / `run()` | 열린 문서들의 엔터티, 단 하나의 공유 선택 엔터티, 이 프로젝트의 실행 서비스 엔터티. 실행 서비스는 열기 완료 전 None |
| `Project::set_catalog(Option<Arc<Catalog>>, cx)` | 모든 열린 문서의 파생 입력을 교체. None은 아직 공급받지 못함. hilbench 조회나 자동 수집 없음 |
| `Project::catalog() -> Option<&Arc<Catalog>>` | set_catalog로 공급한 바로 그 Arc를 읽음. None은 지식 미공급이며 빈 Catalog와 구별. 조회·복제·수집 없음 |
| `Project::open_run(state_directory, cx)` | 프로젝트 root의 실행 서비스를 열고 소유하는 Task. 이미 열었으면 같은 엔터티, 최초 열기 중 중복 호출이면 `RunOpening`. 반환 대기 Task를 버려도 프로젝트가 열기 작업을 계속 소유. 실행 시작·연결·조회 요청은 보내지 않음 |
| `Project::close(document, cx)` | 프로젝트의 해당 문서 소유권을 놓음. 뷰가 같은 엔터티를 계속 소유하면 문서는 계속 살아 있음 |
| `OpenDocument::snapshot()` | stamp, 불변 Document, 저장 기준 Document와 DiskSnapshot, dirty·can_undo·can_redo·saving을 함께 반환 |
| `OpenDocument::submit(DocumentCommand)` | 요청을 즉시 큐에 보내고 `Operation` future 반환. 결과는 포그라운드 게시 이후 준비됨. future를 버려도 이미 보낸 요청은 철회되지 않음 |
| `OpenDocument::last_operation()` / `disk_observation()` | 마지막 처리 receipt와 마지막 저장·감지·재읽기 receipt. 디스크 관찰은 이후 편집 때문에 지워지지 않음 |
| `OpenDocument::derived()` | 이 문서의 계획·Studio 검사를 관찰할 별도 `Entity<DerivedModel>` |

같은 파일인지 경로 문자열로 비교하지 않는다. 열기가 완료될 때 현재 열린 문서들의 디스크 볼륨·파일 ID와 비교하여 이미 있으면 같은 엔터티를 반환한다. 경로 대소문자 차이와 동시에 요청한 두 열기도 이 규칙을 쓴다. 저장으로 교체된 파일은 새 디스크 스냅샷의 정체성을 사용한다. 읽기 실패에는 `ServiceError::File`의 원인이 있고 문서 엔터티를 만들지 않는다. 프로젝트 루트는 상대 경로의 기준이며 경로 격리 경계라는 계약은 아니다.

뷰 조립 순서는 다음과 같다.

1. 셸이 고른 root로 Project 엔터티를 만들고 필요한 때 목록 조회·열기를 요청한다. 반환된 gpui Task는 완료까지 소유하거나 명시적으로 detach한다.
2. 원문·폼 뷰는 OpenDocument를 관찰하고 `DocumentSnapshot`의 이미 준비된 값으로 그린다. IO, Editor, 백그라운드 잠금은 직접 다루지 않는다.
3. 계획·검사 뷰는 그 문서의 DerivedModel을 별도로 관찰한다. 결과의 stamp·catalog 세대·갱신 중 여부를 읽는다.
4. 행·슬롯·TC 강조는 Project의 SelectionModel 하나를 관찰한다. 선택·위치 이동도 이 엔터티에 요청한다. 뷰끼리 서로 호출하지 않는다.
5. 명령 지식은 공급자가 `set_catalog`로 넣는다. 실행 패널 연결은 `Project::open_run`이 반환한 RunService에 명시적 조작을 보낸다.

### 10.2 편집 요청과 게시 순서

한 열린 문서는 한 Editor를 백그라운드 작업 안에서 소유한다. 원문·폼 편집, Proposal::apply, undo·redo를 그 Editor 하나에 적용한다. 포그라운드에서는 명령 전송과 완료된 값의 게시만 한다(T061 v2 결정 3). 문서 전체를 다시 해석하는 hbs_doc의 현재 구현과 `same_content` 비교도 이 백그라운드 안에서 실행된다.

| `DocumentCommand` | 순서와 결과 |
|---|---|
| `Edit { base: Some(stamp), edits }` | 앞선 요청을 처리한 다음 기준 stamp를 검사. 문서·Editor·revision 하나라도 다르면 `ServiceError::Stale`이며 원문·이력 불변 |
| `Edit { base: None, edits }` | 앞선 요청이 끝난 상태의 좌표로 적용. 화면의 오래된 좌표를 자동 보정하는 기능이 아니며 호출자가 그 상태에 맞는 좌표를 의도한 경우만 사용 |
| `ApplyProposal { base, proposal, selected }` | 공통 stamp 검사 후 Proposal::apply 한 번. 제안 자체의 revision·diff 기준 검사도 그대로 유지. 성공 시 선택 구간은 한 이력 단계 |
| `Undo` / `Redo` | 큐에 들어온 순서의 현재 Editor에 적용. 이력 없음·실제 무변경은 hbs_doc대로 changed=false이며 revision을 만들지 않음 |
| `Save` | 그 명령을 처리할 때의 문서·stamp·디스크 기준을 캡처하고 별도 백그라운드 저장 시작. 상세는 10.3절 |
| `DetectChange` | 앞선 요청이 끝난 뒤 현재 저장 기준에 대해 한 번 관찰. 결과는 `Detected(Detection)` |
| `Reload` | 앞선 요청 뒤 명시적 재읽기. 성공하면 같은 DocumentId에 새 EditorId·새 이력·새 저장 기준을 게시. 실패하면 기존 문서·이력·기준 유지 |

요청은 문서마다 전송한 순서로 처리한다. 편집이 진행 중일 때 보낸 다음 편집도 큐에 남는다. 실패한 편집은 `Edited(Err(...))`로 완료되고 뒤의 요청은 계속 처리한다. 한 묶음 안의 원자성과 좌표 규칙은 hbs_doc의 계약이다. 이미 게시된 상태를 기준으로 한 조작은 `base: Some(snapshot.stamp.clone())`를 사용하는 것이 안전하다. 서로 다른 문서의 명령이나 별도 프로젝트 목록 조회 사이에 전역 순서는 약속하지 않는다.

`OperationReceipt { source, current, result }`의 source는 그 조작이 대상으로 삼은 상태, current는 완료를 게시할 때의 문서 상태다. 요청 결과는 `Edited`, `Saving`, `Saved`, `Detected`, `Reloaded`, `Rejected`로 구별한다. 편집이나 IO 오류를 성공 또는 빈 문서로 바꾸지 않는다. 엔터티가 해제돼 요청 채널이나 결과 채널이 닫히면 대기자는 `ServiceError::Closed`를 받는다.

`cx.observe`는 여러 변경을 합쳐 알릴 수 있다. 모든 처리 통지를 개별로 받아야 하는 소비자는 `DocumentEvent(Arc<OperationReceipt>)`를 구독한다. 각 처리는 스냅샷, 파생 입력, 선택 갱신 요청을 게시한 다음 notify와 이벤트를 낸다. `Saving`은 시작 알림이며 Save의 반환 future는 최종 `Saved` receipt에서 완료된다. 개별 Operation의 완료도 해당 포그라운드 게시 이후다. 이벤트를 받은 때의 최신 snapshot이 그 이벤트의 과거 current와 같다고 가정해서는 안 된다. 이벤트 자체의 stamp를 읽는다.

### 10.3 미저장·저장·바깥 변경

dirty는 현재 Document와 마지막으로 열거나 성공적으로 저장한 Document의 `same_content` 결과다. undo로 저장본 바이트가 되면 dirty=false다. 이는 현재/낡음 판정과 별개다. 수정·시간 경과·선택·계획 계산은 저장을 시작하지 않는다.

저장은 Editor를 소유하지 않고 캡처한 불변 스냅샷만 사용한다. IO를 기다리는 동안 큐의 편집·undo·redo·감지는 계속 처리한다. 한 문서에 저장이 진행 중이면 다음 Save와 Reload는 `Rejected(SaveInProgress)`로 끝나며 대기열에 자동 재시도하지 않는다. 저장 완료와 다음 요청이 동시에 준비됐으면 완료부터 반영하고 다음 요청을 처리한다.

같은 Project의 열기·저장·재읽기는 백그라운드에서 얻는 비동기 mutex의 소유권 토큰을 공유한다. 열기는 파일 읽기부터 포그라운드의 파일 ID 중복 검사·게시까지, 저장은 파일 교체부터 Saved 게시까지, 재읽기도 읽기부터 새 디스크 상태 게시까지 토큰을 유지한다. 따라서 자기 저장이 파일 ID를 바꾸는 중에 같은 파일을 열어도, 읽은 정체성과 게시된 정체성의 시점이 엇갈려 문서가 둘이 되지 않는다. 편집은 이 토큰을 사용하지 않아 저장 중에도 계속된다. 이는 이 프로젝트의 IO와 게시 순서만 맞추며 외부 프로그램의 파일 변경을 막지 않는다. 외부 경쟁은 6절의 보장 밖 범위를 그대로 따른다.

- Saved이면 캡처했던 문서를 저장 기준으로 바꾸고 반환된 disk를 기준으로 게시한다. 저장 사이에 적용된 편집과 이력은 그대로이며, 그 편집본이 캡처한 저장본과 다르면 dirty=true다. receipt의 source와 current가 이 차이를 나타낸다.
- Conflict와 Failed이면 이전 저장 기준을 바꾸지 않는다. Conflict의 관찰 스냅샷, Failed의 원인·원본/백업 위치·정리 오류는 receipt에 보존한다. 편집이 저장돼 있지 않았다면 계속 dirty=true다. 오류를 바이트와 무관한 가짜 편집 상태로 만들지는 않는다.
- 저장 성공 뒤에도 `remaining_backup`은 같은 receipt에서 확인해야 한다. 저장됨과 백업 정리 실패는 동시에 있을 수 있다.

DetectChange는 요청한 시점에만 읽는다. 저장도 기존 파일 접점의 비교 절차로 변경을 확인한다. 감지 결과는 관찰일 뿐 자동 재읽기·원문 변경·저장 기준 채택을 하지 않는다. 저장 중 감지는 그때의 기준과 실제 디스크에 대한 별도 관찰이므로 저장 완료와 동일한 순간이라고 볼 수 없다.

Reload는 사용자 의사를 화면에서 확인한 뒤 보내는 명시적 조작이다. 성공하면 미저장 편집과 과거 undo/redo 이력을 새 Editor로 교체하므로, 기존 외부 결과와 행 선택은 이전 Editor에 속한 것으로 남는다. 실패 시 기존 상태를 유지한다. 고수준 DocumentCommand에는 충돌 관찰을 새 저장 기준으로 채택하는 강제 덮어쓰기 명령, 다른 이름으로 저장, 새 파일 만들기가 없다. 자동으로 Conflict에 재저장하지 않는다.

### 10.4 현재/낡음과 파생 계산

`revision::RevisionStamp`는 `DocumentId`, `EditorId`, `hbs_doc::Revision`을 묶는다. 앞의 두 ID는 모델 수명 안의 불투명한 정체성이다. 경로, 파일 내용, revision 숫자, Debug 표시에서 복원하거나 추론할 수 없다. `stamp.freshness(&current)`는 세 값이 모두 같을 때만 Current다. 나머지는 Stale이며 원래 stamp에서 낡은 revision을 읽는다. 재읽기·닫은 뒤 다시 열기는 새 정체성이므로 바이트가 같아도 이전 결과는 낡음이다.

`RevisionBound<T> { stamp, value }`는 외부 결과를 보관할 공통 자리다. freshness를 조회해도 value를 지우거나 현재 결과로 바꾸지 않는다. hilbench 검사·AI 대화·디버그 결과의 실제 저장소 연결은 각 후속 작업이 이 규칙으로 한다. RunSource도 같은 freshness 함수를 사용하며 복원 기록의 정체성 부재는 Stale다(9.6절).

`derived::DerivedModel`은 `hbs_plan::calculate_analysis(&Document, Option<&Catalog>)`를 직접 호출하여 계획과 Studio 검사를 함께 만든다. 별도 계획 보정·명령 이름 추론은 없다. None 입력과 공급된 빈 Catalog는 다르다. 호출자가 공급한 불변 Catalog의 같은 Arc는 같은 세대이고, 다른 Arc는 내용이나 버전 문자열이 같아도 새 `CatalogGeneration`이다.

계산은 하나만 진행하며 그동안 입력이 바뀌면 원하는 최신 입력만 교체한다. 완료된 결과의 문서 stamp 또는 catalog 세대가 다르면 적용하지 않고 최신 입력으로 한 번 다시 시작한다. 모든 중간 revision마다 계산을 예약하지 않는다. `last_applied()`는 마지막으로 실제 적용한 `DerivedResult { stamp, catalog_generation, analysis }`를 계속 제공한다. 처음 결과가 아직 없으면 None이며 빈 계획이라는 뜻이 아니다.

뷰는 `is_updating()`, `input_stamp()`, `catalog_generation()`, `last_applied()`, `last_freshness()`를 함께 읽는다. 갱신 중에도 옛 결과의 원래 stamp를 표시할 수 있다. 파생 결과의 현재성은 공통 문서 freshness에 공급 catalog 세대 일치까지 더해 판정한다. is_updating=false는 **공급받은 입력**에 대한 계산이 끝났다는 뜻이다. 설치본의 명령 지식까지 실제 최신인지 이 모델은 확인하지 않는다.

### 10.5 공유 선택과 위치로 이동

프로젝트의 `SelectionModel` 하나에 `select(stamp, document, target, cx)`, `refresh(stamp, document, cx)`, `navigate(stamp, document, reference, cx)`, `clear(cx)`를 보낸다. stamp와 document는 같은 현재 게시 스냅샷이어야 한다. OpenDocument는 게시할 때 refresh를 연결하며 다른 문서의 갱신은 선택을 바꾸지 않는다.

`SelectionTarget`은 Row(RowId), Slot(SlotKey), TestCase(u64)다. `selection()`은 선택 당시 origin, 현재 확인 대상 stamp, 원래 target, Presence를 반환한다. Row는 색인으로 확인하여 삽입·이동을 넘어 같은 ID를 따른다. 삭제되면 Missing이며 이전 ID를 유지한다. 새 Editor에서는 우연히 같은 RowId가 있어도 원래 행으로 연결하지 않는다. Slot과 TestCase 존재 확인은 백그라운드 구조 순회이며 완료 전에는 Checking, 완료 뒤 Present 또는 Missing이다. 뷰가 존재 여부를 render에서 다시 계산하지 않는다.

`OwnedReference { tc, sequence, command }`는 hbs_doc의 ExternalReference를 소유값으로 옮긴 것이다. 공백 제거, alias 추론, 외부 줄 번호 규칙을 더하지 않는다. navigate는 백그라운드 Document::lookup 결과를 `navigation()`의 source stamp, current_stamp, reference, pending, result와 함께 보인다. `NavigationSnapshot::freshness()`로 결과의 현재성을 읽는다.

| 조회 결과 | 공유 선택 |
|---|---|
| Exact | 현재 요청이면 정확한 행 선택 |
| Ambiguous | 후보 전부와 파일 순서를 유지하고 기존 선택 유지 |
| SlotOnly | 현재 요청이면 그 슬롯 선택. 행 하나라고 Exact로 올리지 않음 |
| NotFound | 없음 그대로 표시하고 기존 선택 유지 |
| LookupError | 미확정 사유·부분 관찰·원문 참조를 유지하고 기존 선택 유지. 부분 Exact를 완전한 일치로 쓰지 않음 |

조회 도중 문서가 바뀌면 결과는 원래 stamp와 함께 남지만 선택을 옮기지 않는다. 뒤에 보낸 select·clear도 앞선 조회가 선택을 덮지 못하게 한다. 새 navigate는 이전 요청을 대신한다. 이 선택 상태와 조회 상태를 같은 엔터티에서 알리므로 패널끼리 직접 이동을 지시하지 않는다.

### 10.6 실행 서비스의 수명·통지

앱의 상태 폴더 선택·프로젝트별 열기·연결 조립과 추가 주입 표면은 21절을 본다.

`Project::open_run(state_directory, cx)`은 프로젝트 root를 workspace로 하여 `Task<Result<Entity<RunService>, ServiceError>>`를 반환한다. 이미 열린 실행 모델이 있으면 같은 엔터티를 반환한다. 최초 열기가 진행 중인 동안의 중복 호출은 `RunOpening`으로 거절하며, 반환된 대기 Task를 버려도 프로젝트가 소유한 열기는 계속된다. Project가 해제돼 응답 채널이 닫히면 대기자는 Closed를 받는다.

이 표면이 사용하는 `RunService::open(workspace, state_directory, &mut App)`은 백그라운드에서 RunModel을 열고 `Task<Entity<RunService>>`를 반환한다. `from_model(model, driver, &mut App)`은 이미 만든 모델과 유일한 driver를 주입하는 표면이다. workspace·상태 폴더를 자동으로 찾지 않고, 열기만으로 연결·실행을 시작하지 않는다.

엔터티는 별도 백그라운드 Task로 EventDriver를 지속 구동한다. 서비스 조작을 직렬 처리하는 작업, RunObserver 변화 신호를 받아 스냅샷을 준비하는 작업, 포그라운드 게시 작업도 소유한다. driver는 보는 뷰나 응답 대기 요청이 없어도 계속 사건을 비운다. 모든 엔터티 소유자가 놓으면 이 작업들의 소유권도 함께 놓이며, 원격 job 강제 종료나 취소를 보내지 않는다.

`RunService::execute(operation, &App)`는 RunModel을 받는 async 조작을 한 번 큐에 넣고 `Task<Result<R, RunServiceError>>`를 반환한다. 큐는 순서대로 실행하며 반환 Task를 버리는 것은 응답 대기만 포기하는 것이다. 이미 보낸 조작을 철회·재전송·원격 취소하지 않는다. 한 조작이 무응답으로 끝나지 않으면 뒤의 조작도 기다린다. 시작·취소·조회 간격·재연결을 화면 조작에 연결하는 정책은 실행 패널의 책임이다.
T111에서 이 정책을 맡는 실행 조작 모델을 추가했다. 실행 패널은 22절의 `RunControlService`를 사용한다.

기록의 publish와 EventDriver가 관측한 사건·스트림 종료·독립된 전송 종료 신호는 `RunChanges`를 깨운다. 이 신호는 중간 상태를 합칠 수 있다. 스냅샷 복사는 백그라운드에서 하고, 느린 포그라운드 소비자에게는 제한된 대기 슬롯으로 넘긴다. 화면은 `snapshot()`과 `connection()`의 준비된 값을 읽고 엔터티를 관찰한다. 연결 끊김은 연결 상태만 바꾸며 job의 상태나 terminal 판정을 만들지 않는다.

T063 전에는 `end_reason()`의 동기 조회만 있었으므로 stdout만 닫히고 다른 사건·대기 요청이 없으면 자동 게시가 늦어졌다. 이제 연결 때 `Session::termination()`에서 받은 독립된 `TerminationSignal`을 사건 스트림과 함께 기존 EventDriver에 넘긴다. 처음 종료 이유가 정해지면 같은 driver가 깨어 연결 상태를 `Disconnected(Transport(reason))`으로 게시하고 `RunChanges`를 깨운다. 새 스레드·Task·타이머·폴링은 없고 기존 백그라운드 준비 → 포그라운드 교체 → 엔터티 알림 순서와 중간 변화 합치기는 그대로다.

종료 신호는 사건을 합성하거나 `Ended`를 앞당기지 않는다. 이후 stderr 등은 스트림 자체가 끝날 때까지 계속 소비한다. 반대로 수신 큐 넘침으로 스트림이 먼저 끝나도 해당 종료 신호의 관측은 유지한다. 다음 연결은 새 스트림과 새 신호를 함께 붙여 이전 연결의 신호와 섞이지 않는다. 신호는 세션·프로세스의 소유권을 보유하지 않으며, 서비스 해제 때 driver와 관측 대기도 함께 해제된다. 전송 종료는 프로세스 회수·job 종료·모든 사건 수신의 증거가 아니다.

회귀 시험 `src/run/tests.rs::gpui_service_publishes_idle_termination_without_events_or_requests`는 연결 후 모든 요청을 완료하고 사건 큐를 열어 둔 채 종료 이유와 그 신호만 바꾼다. 시험 실행기의 시각을 전진하지 않고 포그라운드 연결 상태와 엔터티 알림, job 기록·영구 저장 바이트 불변을 확인한다.

### 10.7 소비자가 가정하면 안 되는 것과 시험 위치

- 알림 도착 순서나 최신 화면 snapshot만으로 과거 결과의 현재성을 정한다. 결과의 stamp를 비교해야 한다.
- 바이트가 같아지면 이전 검사·제안·실행 결과가 다시 현재가 된다. dirty와 freshness는 다르다.
- 바깥 변경이 저절로 감지되거나 감지가 원문을 자동 교체한다.
- 모호한 참조가 첫 후보로 정해진다. 선택된 행·슬롯·TC가 아직 존재한다.
- 갱신 중이 아니면 설치본의 명령 지식까지 최신이다. 이 서비스가 아는 것은 공급받은 입력이다.
- 같은 revision 숫자·경로 문자열·RowId가 다른 Editor에서도 같은 정체성이다.
- Save 완료가 그동안의 편집까지 저장했다거나, 저장 실패가 자동 재시도를 예약했다.
- 모든 요청에 대한 observe 콜백이 각각 온다. 개별 처리 확인은 Operation receipt 또는 DocumentEvent를 쓴다.
- RunService 실행 조작의 반환과 UI 스냅샷 게시가 같은 순간이다. 실행 화면은 엔터티의 관찰 스냅샷을 사용한다.
- 전송 종료 알림이 프로세스 회수·job 종료·모든 사건 수신 완료를 뜻한다. 신호 뒤에도 사건 스트림은 열려 있을 수 있다.

소비자용 바이트는 기존 `fixtures::PLAIN_TC`, `MIXED_TC`와 hbs_doc의 비교 fixture를 재사용한다. `src/service/tests.rs`는 파일 열기·동일 파일 중복 열기·오류, 순서 있는 편집·실패·공통 이력·개별 알림, 저장 중 편집과 겹친 저장/재읽기, 명시적 감지·충돌·실패·재읽기, 문서 해제를 다룬다. `src/derived.rs`의 시험은 계산 입력을 멈춰 둔 동안 여러 편집 또는 catalog 변경을 넣고 계산 횟수·적용 횟수·공개 calculate_analysis와의 동등성을 확인한다. `src/revision.rs`는 세 정체성과 결과 보존, `src/selection/tests.rs`는 행 안정성·네 조회 결과·미확정·낡은 조회·최신 선택·알림을 확인한다. 모두 창 없는 gpui 맥락이며 시험 실행기의 순서 제어로 재현하고 sleep이나 실제 hilbench를 쓰지 않는다. 실행 bridge와 사건 없는 종료의 회귀 시험은 10.6절을 함께 읽는다.

`src/service/tests.rs::concurrent_open_and_own_file_replacement_keep_one_document_in_both_orders`는 열기 읽기를 멈춘 뒤 저장하는 순서와 저장을 멈춘 뒤 여는 반대 순서를 결정적으로 재현한다. 두 순서 모두 같은 문서 엔터티를 반환하고 열린 문서가 하나임을 확인하며, 저장 대기 중 편집이 계속되고 저장 완료 뒤 미저장으로 남는 것도 확인한다.

## 11. 열린 프로젝트와 보이는 문서 (T064 제안)

`workspace::Workspace` 엔터티 하나를 앱이 만들고 패널과 파일 열기 조작에 전달한다.
T061의 Project/OpenDocument/RevisionStamp 표면은 바꾸지 않는다. Workspace는
현재 프로젝트(없음 또는 하나), 그 프로젝트에 열린 문서 중 보이는 문서(없음 또는
하나), 파일 열기 진행과 실패 원인을 소유한다. 창·뷰·Editor·파일 핸들은 소유하지 않는다.

| 표면 | 계약 |
|---|---|
| `Workspace::default()` | 프로젝트·문서 없음. IO 없이 생성 |
| `project()` / `visible()` | 현재 엔터티의 대여. 패널은 Workspace를 observe하고 문서 엔터티를 별도로 observe/subscribe |
| `set_project(Option<Entity<Project>>, cx)` | 프로젝트가 달라지면 visible과 열기 상태를 비우고 알림. 새 프로젝트를 관찰하며 보이는 문서가 Project::close로 닫히면 visible=None으로 알림 |
| `show_document(Option<Entity<OpenDocument>>, cx)` | 현재 프로젝트의 열린 문서인지 확인. 아니면 `DocumentNotOpen`, 기존 visible 불변. 실제 선택 변경 시 알림 |
| `open_path(PathBuf, cx)` | 파일 고르기가 반환한 절대 경로를 받아 T061 Project::open을 호출하는 Task. 프로젝트가 없으면 그 파일의 부모를 root로 Project 생성. 성공한 문서를 visible로 게시 |
| `is_opening()` / `open_error()` | 현재 요청의 진행과 원인. 실패해도 이미 보이는 문서는 유지하며 빈 문서로 대체하지 않음 |
| `report_open_error(WorkspaceError, cx)` | 파일 고르기 자체의 실패처럼 파일 서비스에 도달하기 전 오류를 게시 |

`WorkspaceError`는 `AbsoluteFileRequired(PathBuf)`, `DocumentNotOpen`,
`Superseded`, `Service(ServiceError)`, `FilePicker(String)`을 구분한다. 파일 고르기
UI는 뷰 모듈에 있으며 Workspace는 플랫폼 API를 부르지 않는다. 파일 IO는 전부
Project::open이 수행한다. 동일 파일 재열기의 엔터티 재사용도 T061에 맡긴다.

동시에 여러 open_path를 요청하면 마지막 요청만 visible·열기 오류를 게시한다.
앞 요청이나 프로젝트 교체 전 요청의 완료는 `Superseded`다. 이미 시작된 T061의
열기 자체를 재전송하거나 닫지 않는다. 호출자는 반환 Task를 끝까지 소유하거나
detach해야 한다. 프로젝트가 없는 첫 파일의 읽기에 실패하면 생성된 프로젝트와
열기 실패 원인이 남고 visible은 없음이다. root를 다른 위치로 자동 대체하지 않는다.

Project::close는 여전히 프로젝트의 소유권만 놓는다. Workspace가 닫힘을 관찰해
visible을 비우면 뷰도 이전 문서의 소유권을 놓아야 한다. 여러 변경 알림은 GPUI가
합칠 수 있으므로 이벤트 개수를 상태 변경 횟수처럼 해석하지 않는다.

소비자 예제·fixture는 `crates/hbs_project/src/workspace/tests.rs`다. 기존
`fixtures::PLAIN_TC`, `MIXED_TC`를 써서 첫 파일의 root, 같은 파일 재사용, 서로 다른
파일 전환, 오류 게시, 닫힌 문서·다른 프로젝트 문서 거절, 알림, 늦은 열기 완료의
격리를 시험한다. 원문 뷰는 이 엔터티를 공유하며 다른 뷰를 참조하지 않는다.

## 12. 탐색의 하위 폴더와 프로젝트 교체 (T065 제안)

기존 1~11절의 표면은 그대로 두고 다음을 더한다.

| 표면 | 계약 |
|---|---|
| `Project::read_subdirectory(relative, cx)` | `Task<Result<Arc<DirectoryListing>, FileError>>`. 빈 경로·절대 경로·부모 이동은 거절. root 아래의 상대 경로를 기존 `list_directory`에 백그라운드로 전달한다. root의 `directory()`를 바꾸지 않는다. 호출자가 Task와 결과를 소유한다 |
| `Workspace::open_entry(relative, cx)` | 나무의 원래 상대 경로를 Project::open에 전달. 기존 open_path와 같은 최신 요청·진행·오류·visible 게시 절차를 공유한다. 폴더 없음은 ProjectNotOpen, 상대 파일 경로가 아니면 RelativeFileRequired |
| `Workspace::prepare_folder(path, cx)` | 고르기 창이 준 절대 경로의 root 목록을 먼저 읽는 Task. 읽기 성공 뒤에만 교체를 검토한다. 실패 시 기존 프로젝트·visible은 그대로이며 원인을 게시한다 |
| `folder_change()` | 없음 또는 `FolderChange { path, status, .. }`. `FolderStatus`는 Reading / Confirmation(미저장 문서 경로와 stamp 전체) / Failed(원인) |
| `confirm_folder_change(cx)` | 현재 미저장 목록·stamp가 확인 화면과 같고 저장 중 문서가 없을 때만 교체. 그사이 편집되면 새 확인 목록을 게시한다 |
| `cancel_folder_change(cx)` | 준비·확인 상태를 취소. 기존 프로젝트와 보이는 문서를 유지하며 늦은 완료를 게시하지 않는다 |
| `report_folder_error(message, cx)` | 고르기 창 등 서비스에 도달하기 전 오류 게시 |

하위 폴더 읽기는 기존 파일 API의 범위·UTF-16 정렬·4,096개 한도·오류 계약을
그대로 쓴다. 새 파일 IO 구현, 자동 감시, 폴링, 캐시 재시도는 없다. 탐색은 링크와
junction·기타 reparse 항목에 이 서비스를 호출하지 않는다. 조상 경로의 외부 교체를
막는 보안 경계는 아니며 기존 파일 API의 한계가 그대로 적용된다.

Workspace의 이전 set_project/show_document/open_path 계약은 유지한다.
새 교체 절차는 새 Project 생성 → root 목록 읽기 → 저장 중 검사 → 미저장 확인 →
set_project 순서다. 교체하면 visible은 없음이고 이전 프로젝트를 놓는다. 화면도
이전 문서를 보유하지 않아야 한다. 저장 중이면 오류를 보이고 새 시도를 요구한다.
취소한 고르기 창은 prepare_folder를 부르지 않는다. 동시에 요청했을 때 마지막
폴더 요청만 게시하며, 다른 set_project가 발생하면 이전 요청은 무효다.

지금 root와 **경로 값이 정확히 같은 선택**은 현재 Project의 root 목록만 다시 읽는다.
대소문자나 다른 철자로 같은 폴더를 고르면 새 Project로 처리한다. 파일 시스템의
폴더 정체가 같거나 다르다는 판정이 아니며, 정규 경로로 바꾸거나 문자열로 파일
정체를 추론하지 않는다. 열린 파일의 중복 처리는 기존 볼륨·파일 ID 규칙 그대로다.

소비자 fixture: `crates/hbs_project/src/workspace/tests.rs`의
`subdirectory_task_keeps_root_publication_and_returns_errors_without_substitutes`,
`folder_change_checks_saving_again_and_reconfirms_new_dirty_revisions`.
탐색 소비 시험은 `crates/hbs_view_explorer/src/tests.rs`에 있다. 한글·공백 경로,
미저장 취소·교체, 이전 문서 해제, root 밖 문서, 오류·동일 경로 재선택을 다룬다.

## 13. 명령 지식 공급 (T074 제안)

`knowledge::KnowledgeSupply`는 호출자가 준 `SettingsService` 하나와 `Workspace`
하나를 관찰한다. 설정 service를 만들거나 설정 파일을 읽지 않는다. 조회 경로는
설정 snapshot의 `SettingKey::Hilbench`에서만 받는다. `FilePresent`의 경로와 현재
Project의 root로 capabilities → catalog → KB status를 순서대로 조회한다(문서 04
§1·§2). `Unavailable`은 경로와 이유, `Checking`은 "사용 불가(설정 경로 확인 중)"으로
표시하며 둘 다 조회하지 않는다. 기본 설치 위치 선택은 T067의 책임이고 이 공급자는
PATH, 다른 실행 파일, 캐시, 내장 명령 목록, 대역을 찾아 대신하지 않는다.

### 13.1 생성과 조립 순서

1. 조립부가 설정 service를 한 번 만들고 T067의 시작 `Reload`를 요청한다. 같은
   service를 설정 화면과 이 공급자에 전달한다. 최초 설정 읽기와 창 생성 순서는
   설정 접점의 계약을 따른다.
2. `Workspace::default()` 엔터티를 만든다. 아직 프로젝트를 넣지 않는다.
3. `cx.new(|cx| KnowledgeSupply::new(settings.clone(), workspace.clone(), cx))`로
   공급자를 만든다. 생성은 구독과 상태 준비뿐이며 파일·프로세스 IO가 없다.
4. 셸 Registry에 상태 항목을 등록한다. 콜백은 다음 형태다. 공급자는 뷰를 닫아도
   살아 있도록 조립부가 보관하고, 한 Workspace에는 한 공급자만 연결한다.

   ```rust,ignore
   registry.add_status(StatusItem::new("knowledge", move |_, cx| {
       cx.new(|cx| KnowledgeStatus::new(supply.clone(), appearance.clone(), cx))
   }))?;
   ```

5. 프로젝트를 `Workspace::set_project`로 넣거나 `open_path`로 처음 연다. 이 변경이
   최초 조회를 시작한다. 이미 프로젝트가 든 Workspace에 공급자를 만들었다면 생성
   후 `supply.update(cx, |s, cx| s.reload(cx))`를 명시적으로 호출한다. 생성 자체는
   조회를 하지 않는다. 실행 파일에 이 순서를 잇는 작업은 조립 2차다.

`hbs_view_knowledge::KnowledgeStatus`는 Render entity다. 뷰 생성도 조회하지 않는다.
요약 버튼은 아이콘·상태 문구와 대역 시나리오·연동 미검증을 보인다. 자세히 보기에는
실행 파일, 시작 시각(Unix UTC 초와 밀리초), 기본 위치 여부, 명령 수, 실패 조회·원인·
발췌, 판 셋, 프로필 상태가 있다. 상세 창은 크기를 제한하고 스크롤하며 방향 키·
PageUp/PageDown/Home으로 읽고 Escape/Tab으로 닫는다. 다시 불러오기는 키트 Button의
Enter/Space 사건을 쓴다. 별도 바인딩은 없으며 앱은 기존 규칙대로 마지막에
`install_text_input_keymap`을 등록한다. 창·화면 캡처나 실제 입력 합성으로 검증하지 않는다.

### 13.2 공급 표면과 상태

| 표면 | 계약 |
|---|---|
| `KnowledgeSupply::new(settings,workspace,cx)` | 기본 CLI 조회 백엔드. 생성 시 IO·조회 없음 |
| `with_backend(settings,workspace,backend,cx)` | 프로세스 없는 소비자 시험용 주입 자리. 제품 조립은 `new` 사용 |
| `snapshot()` | 준비된 `KnowledgeSupplySnapshot`의 공유 참조. 관찰은 `cx.observe` |
| `reload(cx)` | 명시적 재조회. 진행 중이면 `QueryInProgress`, 프로젝트가 없으면 `NoProject`, 경로가 준비되지 않았으면 `PathUnavailable(이유)`로 거절 |
| `KnowledgeState` | `Absent / Unavailable { path, reason } / Querying / Loaded / Failed` |
| `snapshot.loaded` | 모두 성공한 `LoadedKnowledge`. 같은 경로를 재조회하는 동안만 이전 값 유지 |
| `snapshot.flight` | 실제 진행 중인 조회의 실행 파일·프로젝트 root·시작 시각. 경로가 사용 불가로 바뀌어도 앞 조회가 끝나기 전에는 남음 |
| `snapshot.queued` | 앞 조회 종료 뒤 시작할 최신 실행 대상. 중간 경로들은 큐에 쌓지 않음 |
| `snapshot.failure` | 실패한 조회와 원래 `hbs_hilbench::Error`, 백그라운드에서 준비한 진단 문구. 원문 stdout/stderr 바이트·잘림·종료 관측값은 오류에 보존 |
| `KnowledgeSource.profile` / `snapshot.profile` | `KnowledgeProfile::Unsupported` 한 갈래. "사용 불가(설치본에 프로필 기능 없음)" |
| `LoadedKnowledge` | 같은 실행 파일·root의 세 성공 응답으로 만든 원래 `KnowledgeSnapshot`, 공급한 `Arc<Catalog>`, 대역 시나리오와 `Query::contracts()` 목록 |
| `Workspace::project_generation()` | 프로젝트가 실제 교체될 때마다 새 불투명 `ProjectGeneration`. 알림이 합쳐져 A→B→A가 되어도 이전 세대와 다름. 동일 엔터티 재설정은 세대를 바꾸지 않음 |

표시상 `Absent`는 프로젝트 없음 또는 명시 조회 전이다. `Checking`은 실행 중인
CLI 조회가 아니므로 시작 시각을 지어내지 않는다. 실행 중 재조회 거절은 재전송·
추가 예약을 하지 않는다. `flight`가 있는 동안 뷰의 재조회 버튼은 이유와 함께 비활성이다.

상태 항목과 실패 단계의 조회 이름은 `KnowledgeQuery::label()`이
`hbs_hilbench::Query::label()`에서 받는다(T091). 모델은 CLI 하위 명령 글자를
소유하지 않는다. 표시 글은 기존 capabilities·catalog·KB status와 같다.

### 13.3 조회 시점·게시·늦은 결과

자동 조회는 새 프로젝트가 들어오거나 hilbench 경로/가용 상태가 바뀐 때뿐이다.
같은 FilePresent 경로에서 글꼴 등 다른 설정 변경이나 설정 다시 읽기로 알림만
온 것은 재조회하지 않는다. 기본 위치라는 표지는 응답을 얻은 당시 입력의 것이다.
프로젝트가 없으면 조회하지 않는다. 타이머·폴링·자동 재시도는 없다(PF-4).

세 조회, 응답 해석, `KnowledgeSnapshot` 생성, Catalog 복제는 백그라운드다(PF-3).
제품 백엔드는 `hbs_hilbench::Request::execute`만 호출한다. JSON 필드나 응답 값을
모델에서 다시 해석·보정하지 않는다. 셋 모두 성공했을 때만 같은 Catalog Arc를
`Project::set_catalog`에 넣는다. 열린 문서의 계획·Studio 검사는 10.4절의 기존
규칙으로 다시 계산되고, 같은 바이트라도 새 Arc면 새 지식 세대다.

같은 경로의 재조회는 기존 지식과 대역 표시를 유지하고 "다시 불러오는 중"이다.
한 조회라도 실패하면 지식은 `None`이며 이전 지식과 부분 응답을 쓰지 않는다.
실패 단계 뒤 조회도 보내지 않는다. 오류에는 어느 조회인지와 원래 오류·발췌가
있다. 관측하지 못한 출력은 "제공 안 됨"이며 빈 스트림이나 0 종료 코드로 채우지 않는다.

경로·프로젝트가 바뀌면 기존 지식을 먼저 비우고 새 세대로 무효화한다. 공급자 전체에
진행 중인 묶음 하나만 두므로 프로젝트가 바뀌어도 겹쳐 실행하지 않는다. 이전 묶음이
끝난 뒤 최신 대상의 묶음을 시작한다. 앞 결과는 버리고 어느 프로젝트에도 넣지 않는다.
경로 A→B→A, 프로젝트 A→B→A도 앞 결과가 살아나지 않는다. 완료 처리 때 입력을
다시 읽으므로 아직 observe 콜백이 오지 않은 변경도 확인한다. 교체되거나 버리는 큰
스냅샷은 백그라운드에서 해제한다. 서비스가 해제돼도 이미 시작한 작업을 강제 종료하지
않으며 완료 게시만 포기한다. 뷰를 닫는 것은 공급자 해제나 조회 취소가 아니다.

**타임아웃이 없다.** 접점 7의 Cooperative 프로세스나 파이프가 끝나지 않으면
"조회 중"과 원래 시작 시각·실행 파일이 계속 남고, 다음 경로도 기다린다. 시간 한도를
추정하지 않고 취소·kill·재시도를 하지 않는다(접점 7 §8, 결정 5).

### 13.4 출처·미검증·판·프로필과 한계

`Surrogate::Declared`이면 시나리오 원문과 "대역"을 그 지식이 쓰이는 내내 요약에
남긴다. 표시가 없으면 대역을 선언하지 않은 것일 뿐 실제 설치본 확인이 아니다.
모든 조회 계약은 `Query::contracts()`의 미검증 상태를 유지하고, 불러온 지식에
"연동 미검증"을 붙인다(P-3). runner·catalog·KB 판은 각자 "제공 안 됨"이며
schema/tool/KB data에서 채우거나 서로 같다고 판단하지 않는다(HC-158).
프로필은 ADR 0013의 미지원 갈래만 있으며 capabilities로 기능을 만들어 내지 않는다.

현재 접점 7의 catalog는 분류·대기 성격·역할·증거 종류를 공급하지 않는다. 명령을
불러왔다는 이유로 다이어그램의 분류·시간이 확정되지는 않는다. 이름이나 lifecycle로
채우지 않는다(문서 03 §3, 접점 5 §4·접점 7 §3). 조립 2차의 다이어그램 점검에서도
공급된 필드와 여전히 "미확정"인 필드를 구분해야 한다. 이 작업은 새 hilbench 가정을
추가하지 않는다.

호출자가 가정하면 안 되는 것:

- 조회가 반드시 끝난다. 타임아웃이 없다.
- 대역 표시가 없으면 실제 설치본으로 확인됐다.
- 불러온 지식이 설치본의 최신이다. 명시적 사건 사이 설치본 변경은 관찰하지 않는다.
- 실패해도 앞의 지식이 남는다. 실패 시 지식은 없음이다.
- 프로필을 고를 수 있다. 현재는 이유 있는 사용 불가다.
- 명령 수가 있으면 분류·시간·Params schema까지 제공됐다.

### 13.5 소비자 fixture와 사용자 점검

`crates/hbs_project/fixtures/knowledge.rs`는 `#![cfg(test)]`인 공유 시험 자료다.
`Queries`는 한 조회를 보류하고 시험이 응답을 해제하면 다음 단계만 진행한다.
응답은 접점 7의 공용 바이트를 `KnowledgeQuery::decode` 어댑터로 넘기며 이 어댑터는
`Query::finish`를 호출한다. 제품의 해석과 동일하고 모델에 JSON 파서가 없다.
`Sandbox`의 가짜 exe 파일은 경로 관찰용 바이트일 뿐 실행하지 않는다. 시험 폴더는
target 아래에 배타 생성하고 성공 시 지운다. 실제 설정 폴더·hilbench·장비·네트워크·
sleep·실제 창을 쓰지 않는다. 모델 시험은 `src/knowledge/tests.rs`, 그리기와 키 사건
시험은 `crates/hbs_view_knowledge/src/tests.rs`다.

T074 r2부터 뷰 시험의 루트는 실제 `hbs_shell::Shell`이다. 승인된 시험 전용 셸
의존성으로 Registry의 StatusItem 생성 콜백에 항목을 등록한다. 시험용 Root는 두지
않으며, 항목에 직접 notify하거나 별도로 그리지 않고 셸 상태 행 안의 그리기 기록을
확인한다. 같은 설정 service·Workspace·공급자를 유지하면서 프로젝트 삽입, 경로
변경, 키보드 재조회의 문구 변화를 검증한다. 제품의 일반 의존성과 실행 파일 조립은
바뀌지 않는다.

조립 2차 사용자 점검: 설정 1번을 비우고 기본 위치가 없을 때 사용 불가와 이유 확인;
명시적 대역 실행 파일로 불러옴·대역 시나리오·연동 미검증 확인; 다이어그램의 공급된
항목과 미제공 분류를 구분; 키보드 다시 불러오기와 그동안 대역 표시 유지; 잘못된
경로로 변경 시 즉시 지식 없음; 상세 보기의 시작 시각·실행 파일·타임아웃 없음;
긴 원인·시나리오와 좁은 창·높은 DPI에서 상세 스크롤·포커스 확인. 실제 외관과
Windows 키보드 조작은 이 작업에서 확인했다고 주장하지 않는다.

### 13.6 명령 카드 조회 (T084, T085 캐시·재시도 변경)

기존 공급 표면에 `KnowledgeSupply::request_card(input, cx)`, `retry_card(cx) -> bool`,
`card_snapshot()`을 더한다. 관찰은 같은 엔터티의 `cx.observe`다. 생성·지식 불러오기·시간 경과만으로는
카드를 요청하지 않는다. 호출자는 선택한 명령 이름을 명시적으로 전달한다.
`LoadedKnowledge.catalog.lookup(input)`을 백그라운드에서 수행하고 Unique의 원래
`command.name`으로 `KbId::for_command`를 호출한다. 대소문자 변형이나 alias를
받아도 id에는 catalog의 정식 이름을 쓴다. alias 자체로 id를 만들지 않는다.
Missing·Ambiguous·지식 없음은 각각 이유 있는 사용 불가이며 프로세스를 띄우지 않는다.

| 표면 | 계약 |
|---|---|
| `CardSnapshot.state` | `Absent / Querying / Received / Failed / Unavailable`. Querying에는 catalog 조회·실제 조회 대기가 포함됨 |
| `selection` | 요청 당시 `Arc<LoadedKnowledge>`와 입력 원문. 지식이 없거나 공급 중이라 거절하면 None |
| `result` | `Arc<CardResult>`. 새 선택은 먼저 이전 표시 결과를 비우며, 선택하지 않은 카드의 늦은 완료를 현재 결과로 게시하지 않음 |
| `unavailable` | `NoKnowledge / KnowledgeReloading / KnowledgeChanged / Missing / Ambiguous`. `description()`은 이유를 포함한 사용 불가 문구. 보관 한도 때문에 요청을 거절하지 않음 |
| `stale` | 선택·결과가 낡았음. state가 Received여도 true이면 현재 지식의 카드로 표시하면 안 됨 |
| `flight`, `started_at` | 실제 시작한 카드 요청과 시작 시각. 선택 교체·지식 변경 뒤에도 종료까지 유지 |
| `queued` | 진행 중 카드 뒤에 기다리는 최신 정식 이름 하나. 이름 해석 중에는 None일 수 있음 |
| `CardResult.request` | 조회 당시 지식의 Arc와 catalog의 정식 이름. `knowledge.source`, `surrogate`, `contracts`도 이 Arc에서 읽음 |
| `CardResult.requested_id` | 요청 ID. 응답 ID를 채우거나 고치는 데 사용하지 않음 |
| `CardResult.outcome` | 성공은 `CardReply`(접점 7 KbGet), 실패는 `CardFailure` |
| `CardReply` | `card`의 id·body·sources·coverage, `continuation`의 next_part·next_offset 원문, 본문까지 포함한 `evidence`를 그대로 보존 |
| `CardFailure::Query` | 원래 접점 7 Error의 Arc. 종류·계약·stdout/stderr 바이트 발췌·잘림·종료 관측값 유지 |
| `CardFailure::BackendUnsupported / UnexpectedReply` | 주입 backend 미구현 또는 다른 종류 응답. 빈 카드나 실제 실행으로 대체하지 않음 |
| `KnowledgeBackend::card(source, query)` | 기존 backend 주입 자리에 추가한 메서드. 백그라운드 호출·poll. 기본 구현은 BackendUnsupported이며 기존 supply-only backend는 그대로 컴파일됨 |
| `CardQuery::decode(stdout,stderr,exit_code)` | 바이트만 받는 소비자 시험 어댑터. 뷰 fixture는 IO 크레이트 의존 없이 사용할 수 있음 |
| `CardQuery::finish(output)` | 프로세스 없는 시험 어댑터. Output 또는 RunError를 접점 7 Query::finish로 전달. 모델에서 JSON을 읽지 않음 |
| `KnowledgeSupply::retry_card(cx) -> bool` | 현재 선택이 낡지 않은 Failed이고 공급이 Loaded일 때만 재시도 접수(true). 그 밖에는 false이며 추가 조회 없음. Querying(해석·대기·실행 중), Received(부분 카드 포함), 낡은 실패도 대상 아님 |

조회 순서는 다음과 같다.

- 진행 중 카드 하나는 끝까지 기다린다. 그동안 이름을 바꾸면 대기 선택은 마지막
  하나만 남는다. 캐시에 있는 같은 정식 이름을 다시 고르면 성공·실패를 재사용하고,
  진행 중 이름으로 돌아가도 요청은 재전송하지 않는다. 선택을 벗어난 완료도 같은
  지식의 보관 묶음에 남긴다.
- 공급의 capabilities → catalog → KB status는 한 묶음으로 우선한다. 카드가 이미
  진행 중이면 공급을 예약하고 그 카드가 끝난 뒤 세 조회를 시작한다. 공급 중에는
  새 카드 요청을 NoKnowledge 또는 KnowledgeReloading으로 거절한다. 공급과 카드가
  동시에 실행되거나 세 조회 사이에 카드가 끼는 일이 없다.
- 명시적 reload를 접수하거나 경로·프로젝트가 바뀌면 기존 카드 선택·결과를 즉시
  stale로 표시하고 보관 묶음과 대기 선택을 폐기한다. 폐기된 해석·대기 요청은
  KnowledgeChanged 사용 불가이며 조회 중으로 남기지 않는다. 이미 보낸 조회는 끝까지
  기다린다. 그 결과를 아직 선택 중이면 낡은 결과로 게시하지만 새 지식에 넣지
  않는다. 새 지식에서도 보려면 명시적으로 다시 요청한다. 같은 바이트·경로의 새
  LoadedKnowledge라도 다른 Arc이며 이전 결과를 재사용하지 않는다.
- 조회의 타임아웃·강제 종료·자동 재시도·자동 재조회는 없다. 공급자를 해제해도 발행한
  조회는 완료까지 수행하고 게시만 포기하며 대기 카드·공급은 시작하지 않는다.

보관 수명은 한 LoadedKnowledge 세대이고 `CARD_CACHE_LIMIT = 8`이다(ST-3).
완료된 성공·실패를 함께 세며 LRU 순서로 보관한다. 캐시 적중(같은 명령의 alias도
포함)과 조회 완료를 최근 사용으로 센다. snapshot 관찰만으로는 순서를 바꾸지 않는다.
새 조회를 실제 시작할 때 가득 찼으면 가장 오래 쓰지 않은 완료 한 건을 밀어내고
받는다. 밀려난 명령을 다시 명시적으로 선택하면 새 조회 하나를 한다.

진행 중 조회는 완료 캐시 밖의 별도 한 자리이므로 밀어낼 수 없다. 대기 요청을
교체하는 것만으로는 캐시를 밀어내지 않는다. 같은 지식의 조회가 끝나면 선택을
벗어났어도 결과를 최근 항목으로 넣고, 이어서 마지막 대기 요청을 시작한다.
따라서 진행 중 항목이 밀려난 뒤 늦은 결과가 캐시로 부활하는 경우는 없다.
지식 변경으로 폐기된 조회 결과는 앞의 stale 규칙대로 새 캐시에 넣지 않는다.

실패를 다시 시도하려면 호출자가 `retry_card(cx)`를 명시적으로 한 번 호출한다.
접수 즉시 Querying으로 바뀌고 표시 결과를 비우며, 실행 자리 또는 마지막 대기
한 자리를 사용한다. 같은 재시도 도중의 중복 호출은 false다. 대기 중 다른 선택이나
지식 변경이 있으면 재시도도 폐기된다. 실제 시작할 때만 기존 실패를 캐시에서 빼므로,
대기가 다른 선택으로 취소된 뒤 그 실패를 다시 선택해도 저절로 재시도하지 않는다
(다른 새 조회가 그 항목을 LRU로 밀어낸 경우는 새 조회 규칙을 따른다).
실행한 요청 하나에는 조회 하나만 있고, 다시 실패해도 다음 명시적 재시도 전에는
반복하지 않는다. 성공한 결과는 부분 카드도 재시도하지 않는다.

reload가 새 묶음을 시작한다. 고정 상한은 카드 본문을 무제한 누적하지 않기 위한
모델 정책이며 설정이 아니다. 개별 CLI 출력은 접점 10의 스트림당 8 MiB
한도를 따른다. 디코딩된 문자열·출처 목록은 그 출력의 크기에 비례하며, 성공 뒤
stdout 사본은 보관하지 않는다. 현재 선택한 낡은 결과 하나는 표시를 위해 남을 수
있다. 소비자가 보관한 Arc의 수명은 소비자가 관리한다.

catalog 해석, 카드 IO·응답 해석·id 준비와 축출·재시도로 폐기한 결과 및 묶음의
해제는 백그라운드다. 포그라운드는 준비된 상태 교체·게시, 최대 여덟 캐시 키 비교와
작은 Arc 목록의 순서 교체만 한다(PF-3).
키 비교에는 같은 지식 Arc 안의 command_index를 사용해 긴 이름을 순회하지 않는다.
공급자를 해제할 때도 카드 묶음은 백그라운드로 넘겨 해제한다.
원문을 복제해 렌더하지 말고 결과 Arc를 공유한다. 캐시 조회는 같은 지식 Arc와
정식 이름으로만 하며 실행 파일 경로·응답 id·대역 시나리오를 캐시 키로 쓰지 않는다.

근거와 호출자의 표시 의무:

- 이름→id는 HC-162의 **연동 미검증** 일반화다. 성공 Evidence와 원래 조회 오류의
  contracts에 HC-162·HC-203이 들어간다. 문서 04 §1의 예시를 설치본 전체의 규칙으로
  확인했다고 표시하지 않는다.
- next_part 또는 next_offset이 하나라도 있으면 coverage는 Partial이다. 두 토큰의
  원문을 그대로 제공하고 **이어 읽기는 호출하지 않는다**(HC-203, 가정 목록 14.4절).
  Complete는 이어 읽기 키가 없다는 뜻일 뿐 명령 설명이 완전하다는 확인이 아니다.
- body를 해석해 필수 Params·형식·Action/Expect 관계를 만들지 않는다(문서 01 §5,
  가정 목록 14.4절). sources는 출처 식별자이며 파일 열기 링크가 아니다(HC-012).
- 대역 정상 시나리오는 요청 이름과 무관하게 `cmd:ExpectCanRx`의 같은 가짜 카드를
  돌려준다. requested_id와 응답 card.id를 둘 다 유지하고, 불일치를 숨기지 않는다.
  그 본문을 선택한 실제 명령의 확인된 설명으로 취급하면 안 된다.
- 오류 code가 말하는 범위를 넘어 카드 없음·미지원·빈 본문으로 치환하지 않는다.
  `CardQueryError`, `CardQueryErrorKind`, `CardReply`, `Continuation`은 knowledge 모듈이
  다시 내보내므로 뷰가 IO 크레이트에 직접 의존할 필요가 없다.
- 클론한 snapshot은 그 시점의 관측값이다. 뷰는 공급자의 알림 후 최신 snapshot의
  stale을 읽어야 한다. 따로 보관한 결과는 공급 state가 Loaded인지 확인하고
  현재 loaded와 Arc 정체를 비교해야 한다. 재조회 중 유지되는 앞 loaded는 현재
  카드의 근거로 사용하지 않는다.

공유 소비자 fixture는 `crates/hbs_project/fixtures/cards.rs`다. `Queries`의 공통
응답 장벽은 공급/카드의 중첩 호출을 즉시 실패시키며 시험이 응답을 직접 해제한다.
가짜 catalog·완료·각 이어 읽기 토큰·오류 응답을 포함한다. 모델 시험은
`src/knowledge/cards_tests.rs`이며 실제 프로세스·네트워크·sleep·창이 없다.
이 추가 표면은 T084 리뷰·병합 전에는 확정이 아니다. 화면 구현은 M2-D의 범위다.

## 14. 슬롯 명령과 미리보기 (T075 제안)

`slots::SlotCommand`는 계획에 쓰인 문서의 RowId와 `hbs_plan::SlotKey`를 받는다.
화면은 바꿀 값과 대상을 말하고 CSV Edit를 만들거나 받지 않는다. 변환은
`src/slots.rs` 한 곳이고, 이번 구현의 원천은 CSV뿐이다. 형식 원천의 구현과
생성 CSV 대응표는 F3의 일이다. 기존 T061·T064 공개 서명과 이력은 그대로다.

### 14.1 명령과 원천별 옮기기

| SlotCommand | CSV 원천 (이번 동작) | 형식 원천 (T086, 상세는 15.9절) |
|---|---|---|
| `SetRow { row, field, value }` | Command·WindowTime·Description 중 한 셀의 SetCell | 대응하는 형식 행 한 줄의 명령·자기 시간 `@`·설명 |
| `Param { row, command }` | SetValue/Rename/Insert/Remove를 각각 SetParamValue/RenameParam/InsertParam/RemoveParam으로 | 같은 CSV 셀에 쌍 편집한 해제 값으로 그 형식 행의 Params 전체를 씀 |
| `SetWindow { slot, value }` | 떨어진 행까지 모든 WindowTime을 같은 값으로. 이미 같은 디코딩 값이면 제외 | 떨어진 블록을 포함한 해당 키의 모든 slot 줄의 `window`. 자기 `@` 값과 raw는 그대로 |
| `InsertRow { slot, at, row, newline }` | 슬롯의 첫 행에서 읽은 TC·Sequence 글자와 NewRow의 나머지 네 칸으로 InsertRow. Before 또는 슬롯의 마지막 행 After | 형식의 슬롯 안 한 줄 삽입 |
| `DeleteRow` / `DuplicateRow` | DeleteRow / 원본 바로 After에 DuplicateRow. 원본의 인용·줄바꿈 바이트 유지 | 형식의 행 한 줄 삭제·복제 |
| `MoveRow { slot, row, at, newline }` | 같은 슬롯의 다른 행 Before 또는 마지막 행 After로 MoveRow. 번호 그대로 | 같은 형식 slot 블록 안에서 MoveLine. 다른 블록이면 DifferentSlotBlock |
| `Renumber { target, numbers }` | Row/Slot/TestCase의 해당 행 모두에 TC·Sequence SetCell. None은 그 번호 유지, Some(빈 문자열)은 비움. 줄 위치 그대로 | 해당 tc·slot 번호. 행 하나는 앞에 새 번호 머리말, 뒤에 기존 번호·창 머리말을 넣어 다른 행을 보존. 슬롯의 TC 변경은 공유 부모의 다른 슬롯을 보존하도록 선택 블록을 분리 |
| `DuplicateSlot { slot, numbers, newline }` | 모든 행의 여섯 셀을 복사하되 두 번호를 주어진 글자로, 마지막 원본 행 After에 파일 순서로 InsertRow | 떨어진 slot 블록의 줄들을 마지막 원본 블록 뒤에 새 번호로 복제 |
| `DeleteSlot` | 떨어진 행 포함 해당 슬롯의 모든 행 DeleteRow. 주석·빈 줄은 삭제하지 않음 | 해당 slot 블록 전체 줄 삭제(블록 안 주석·빈 줄·raw 포함) |
| `DuplicateTestCase { tc, new_tc, newline }` | 모든 행을 파일 순서로 복제. TC만 주어진 글자로, Sequence는 원문 값 유지. 마지막 원본 행 After에 삽입 | 떨어진 tc 블록 전체를 마지막 원본 블록 뒤에 새 TC로 복제 |
| `DeleteTestCase` | 떨어진 행 포함 해당 TC의 모든 행 DeleteRow | 해당 tc 블록 전체 줄 삭제 |
| `NewSlot` / `NewTestCase` | 주어진 두 번호, 나머지 네 칸은 빈 문자열인 행 하나. DocumentPosition의 Before/After/End에 InsertRow | 주어진 tc·slot 머리말과 빈 Command의 CSV raw 행 하나. 뒤 원래 블록의 소속·창은 복원 |

행 순서와 번호 변경은 별도 명령이다. 번호를 자동 생성하거나 보정하지 않는다.
`01`, 빈 값도 그대로 남으며 소속이 읽히지 않으면 계획의 미배치·미확정으로 보인다.
`NewSlot`·`NewTestCase`는 기존 번호와 충돌하는지 검사하거나 새 번호를 고르지 않는다.

슬롯·TC 행 목록은 `Document::test_cases()` 색인을 쓴다. TC는 슬롯별 목록을 합친
후 물리 줄 순서로 정렬한다. 복제는 원래 마지막 행의 **After 한 곳**에 역순으로
InsertRow들을 준비하여 결과를 파일 순서로 만든다. 미리보기에서 발급한 ID를 다음
Edit 좌표로 사용하지 않는다. 슬롯·TC 복제에서 원본 셀은 그대로이고 새 행은
InsertRow의 인용 규칙을 따른다. 새 복제 행의 인용이 원본과 같다는 보장은 없다.

삽입·복제·이동의 슬롯 끝과 바로 뒤는 T076의 `After(RowId)`다. 뒤따르는 주석·빈
줄 앞에 넣는다. 주석·빈 줄을 슬롯에 귀속시키거나 다음 데이터 행까지 건너뛰지 않는다.
`DocumentPosition::End`만 마지막 주석·빈 줄 뒤 파일 끝이다.

줄바꿈 선택은 삽입 경계 바로 앞 물리 줄(헤더·주석·빈 줄 포함)의 줄바꿈 → 바로 뒤
물리 줄 → 명령의 `Newline::Lf/CrLf` 순서다. 끝 줄바꿈 없는 줄은 후보가 아니다.
셋 다 없으면 `NewlineRequired`, 인접 후보가 단독 CR이면 원래 `InvalidSeparator`
거절을 보인다. 먼 줄을 찾거나 파일의 다수결로 대체하지 않는다. 실제 복제·이동은
원본 줄바꿈을 유지하고, EOF 경계 추가·끝 줄바꿈 없음은 접점 1 §6.2를 따른다.

### 14.2 요청·계산 중·대신하기

| OpenDocument 표면 | 계약 |
|---|---|
| `request_slot_preview(base, command, cx) -> SlotPreviewId` | 화면이 좌표를 읽은 RevisionStamp를 명시. 입력 스냅샷·catalog 세대를 캡처하고 Calculating을 즉시 게시 |
| `slot_preview() -> Option<&SlotPreviewState>` | 마지막 요청의 id, stamp, catalog_generation, status. 미요청은 None |
| `slot_preview_freshness(cx) -> Option<Freshness>` | RevisionStamp의 세 값과 DerivedModel의 동일 catalog 세대를 함께 검사 |
| `apply_slot_preview(&id, cx) -> Result<Operation, SlotError>` | 최신 Ready 미리보기 한 번만 편집 큐에 제출. Operation 완료·통지는 기존 10.2절 그대로 |

계산은 `EditSession::new(현재 Document.clone())`의 전후 snapshot과
`compare_edits`를 쓴다. 본 Editor에 임시 편집·undo를 하지 않는다. 번역·문서 복사·
편집·두 계획·영향·셀 비교는 모두 gpui 백그라운드다. 한 계산과 교체 가능한 다음
요청 하나만 소유한다. 계산 중 재요청하면 가장 마지막 요청만 남고, 먼저 끝난 옛
결과는 게시하지 않는다. 바뀐 문서나 지식에 맞춰 명령 좌표를 자동으로 다시 계산하지 않는다.

요청한 base가 게시된 문서와 이미 다르면 Failed(Stale)다. 계산 도중 문서나 지식이
바뀌면 결과는 원래 stamp·세대와 함께 남으며 freshness가 Stale다. 상태만 Ready라고
반영할 수 있는 것이 아니다. catalog 세대는 별도 규칙을 만들지 않고 DerivedModel의
토큰을 그대로 사용한다. 같은 Arc를 다시 공급하면 같은 세대, 내용이 같아도 다른
Arc면 새 세대다. 지식 변경도 OpenDocument를 notify하여 낡음 표시가 갱신된다.

`SlotPreviewStatus`는 Calculating / Ready(Arc<SlotPreview>) / Failed(SlotError) /
Submitted(Arc<SlotPreview>)다. Submitted는 큐에 제출했다는 뜻이며 반영 성공이라는
뜻이 아니다. 성공·Stale·EditError는 반환 Operation 또는 DocumentEvent에서 읽는다.

### 14.3 미리보기 내용과 영향

SlotPreview는 읽기 메서드만 제공한다. `changed()`는 실제 편집의 변경 여부이고,
`cells()`는 기존 행의 바뀐 셀마다 행 ID·컬럼·전후 원문(`before/after`)과 전후
디코딩 결과(`before_value/after_value`)를 준다. Params 쌍 편집도 바뀐 Params 셀을
보인다. 같은 값의 셀은 재인용하지 않으며 목록에도 없다. `inserted()`·`removed()`는
행 ID와 줄바꿈을 포함한 원문이다. `moved()`는 명시적으로 이동한 행의 ID와 전후
물리 줄 번호다. 삽입 때문에 밀린 다른 행을 이동 명령으로 표시하지 않는다.

삽입 행의 ID와 영향의 새 행 ID는 **미리보기 안에서만** 유효하다. 본 Editor의
과거 삭제·undo 이력에 따라 실제 삽입 ID가 다를 수 있다(접점 6 §11). 반영 뒤의
위치는 새 게시 스냅샷·파생 계획에서 다시 읽는다. 미리보기 ID를 실제 행 ID로 쓰지 않는다.

`impacts()`는 hbs_plan의 다섯 EditImpact와 관련 행·슬롯·전후 사실·근거·notice를
그대로 준다. 모델은 종류·Changed·NoChange·Undetermined를 재판정하지 않는다.
Expect의 다른 슬롯 이동은 EvidenceRangeNotModeled가 든 Undetermined이며,
EvidenceScopeChanges notice와 전후 슬롯을 함께 읽는다(T075 r2 결정 B2).
같은 슬롯 context 정의·참조의 순서 등 다른 미확정도 그대로 남는다. 지식이 없으면
CatalogUnavailable 등 원래 이유가 남지만 셀 변경 목록은 얻을 수 있다.

`changed() == false`와 영향의 NoChange는 별개다. 같은 값 쓰기는 편집 이력을
만들지 않지만 지식 부족 때문에 영향은 Undetermined일 수 있다. 영향은 Studio의
계획 사실이며 hilbench 검사·실행 변화·HW 결과가 아니다(문서 03 §6).

### 14.4 반영·거절과 소비 순서

반영 호출 시 최신 요청 ID·Ready·stamp·지식 세대를 확인한다. ID가 다르면 Superseded,
계산 중·미요청이면 NotReady, 이미 제출했으면 AlreadySubmitted, 입력이 바뀌면 Stale다.
Failed의 원인도 그대로 반환한다. 이 단계의 거절은 큐에 편집을 보내지 않는다.

수락하면 준비된 불변 편집 묶음을 기존 단일 Worker 큐에 한 번 보낸다. 지식 세대와
현재 요청의 수락 시점은 제출 호출이다. 그 뒤 새 미리보기·지식 공급이 이미 보낸
편집을 철회하지는 않는다. Worker는 앞선 편집이 끝난 뒤 문서 stamp를 **다시** 확인하고
한 `Editor::apply`로 반영한다. 큐 앞의 편집 때문에 낡았으면 `Edited(Err(ServiceError::Stale))`
이고 원문·이력은 그대로다. 무변경은 changed=false, revision·undo·redo 그대로다.
실제 변경은 한 이력 단계이며 기존 DocumentCommand::Undo 한 번으로 돌아간다.

UnresolvedRowBoundary·Notation·ParamIndex·InvalidSeparator 등의 hbs_doc 오류는
`SlotError::Edit` 또는 실제 반영 receipt의 `ServiceError::Edit`에 남긴다. 모델 자체의
MissingSlot·MissingTestCase·RowOutsideSlot·NewlineRequired도 구별한다. 원문 Replace,
다른 자리, 다른 줄바꿈, 자동 재제출로 대신하지 않는다.

M2-C 소비 순서: 현재 snapshot의 stamp와 행/슬롯을 읽음 → 슬롯 명령 요청 →
OpenDocument 관찰로 Calculating/Failed/Ready 및 freshness 표시 → cells/inserted/
removed/moved와 다섯 영향 표시 → 해당 id 반영 → Operation receipt 확인.
Stale·실패 뒤에는 새 스냅샷을 읽어 새 미리보기를 요청한다.

```rust
use gpui::Context;
use hbs_plan::SlotKey;
use hbs_project::{service::OpenDocument, slots::{SlotCommand, SlotPreviewId}};

fn preview_window(doc: &mut OpenDocument, slot: SlotKey,
    value: String, cx: &mut Context<OpenDocument>) -> SlotPreviewId {
    doc.request_slot_preview(doc.snapshot().stamp.clone(),
        SlotCommand::SetWindow { slot, value }, cx)
}
```

소비자가 가정하면 안 되는 것: 미리보기 없이 반영할 수 있음, 낡은 좌표가 자동으로
맞춰짐, 모델이 번호를 매김, 형식 원천에서도 바뀌는 셀이 CSV와 같음, Ready나 Submitted가
반영 성공임, 미리보기 새 ID가 본 문서 ID임, Changed가 실제 실행 변화임.

### 14.5 비용과 시험

포그라운드는 Arc·정체성 복사/비교, 한 상태 교체, 큐 전송과 알림만 한다. 준비된 큰
결과·교체한 입력의 해제도 백그라운드로 보낸다. 새 파일 IO·설정·환경 변수·실행기는 없다.
슬롯 조회는 TC·슬롯 색인 탐색과 해당 행 K개, TC 조회는 색인 합치기와 K개 정렬
O(K log K)이다. RowId 조회와 삽입 경계의 물리 줄 접근은 기존 색인으로 O(1),
슬롯 내부 목적지 검사는 O(K)다. 전체 문서를 별도 파싱하여 행 목록을 찾지 않는다.

문서 크기를 B, 행 수를 N, 공급 역할 수를 R, 실제 Edit 수를 K라 하면 문서 복사와
두 계획·영향·변경 목록은 입력 크기에 비례하는 비용을 가진다(접점 6 §12).
**전체 미리보기가 단순히 계획 두 번의 비용인 것은 아니다.** 현재 hbs_doc은 각
실제 Edit마다 문서를 복사·재해석하므로 큰 슬롯 창 쓰기·그룹 복제/삭제는 K회의
전체 문서 편집 비용을 더한다(접점 1 §6.3). 추가 메모리는 전후 스냅샷·계획·결과와
준비된 편집 문자열 크기이며, N×N 비교 표나 행마다 전체 슬롯 사실 복사는 만들지 않는다.
실제 반영도 같은 K개 Edit의 비용을 백그라운드에서 지불한다.

소비자 fixture는 `crates/hbs_project/fixtures/slot_edits.rs`, 호출 예제와 수용 시험은
`src/service/tests/slot_commands.rs`다. 창 없는 gpui 실행기의 순서 제어로 최신 요청,
계산 도중 변경, 큐 대기 중 stamp 변경, 동일/다른 catalog Arc, 실제·미리보기 ID 차이를
재현한다. BOM·LF/CRLF 혼합·끝 줄바꿈 없음·주석·빈 줄·떨어진 슬롯/TC 행의 모든
명령은 손으로 정한 전체 기대 바이트·행 ID·한 번 undo로 검증한다. 1만 행/1행 변경
미리보기의 시간은 시험이 출력하고 보고서에 기록한다. 시간 자체는 합격 조건이 아니다.

## 15. 저작 형식 문서 (T082 제안)

T082 r3 결정에 따라 `DocumentSnapshot`과 기존 CSV 소비자는 유지한다. 형식은
`authoring::OpenAuthoring` 엔터티와 `AuthoringSnapshot`으로 따로 나타낸다.
이 절은 F3-A 모델 접점이고 뷰·실행 파일·탐색 목록·기존 Workspace의 visible 표면은
바꾸지 않는다. F4가 새 열기 표면과 두 종류의 엔터티를 화면에 연결한다.

### 15.1 여는 길과 소유권

| 표면 | 계약 |
|---|---|
| `Project::open_source(path, cx)` | 형식 인식 열기. `.hbtc`의 ASCII 대소문자를 무시하고 `OpenedSource::Authoring`으로, 나머지는 기존 `open`을 써 `OpenedSource::Csv`로 반환 |
| `Project::open_authoring(path, cx)` | 형식 전용 열기. 다른 확장자는 `NotAuthoringPath`. UTF-8 오류·읽기 오류는 원인을 담은 `AuthoringError::File` |
| `Project::authoring_documents()` / `close_authoring` | 별도 열린 형식 목록과 프로젝트 소유권 해제. CSV의 `documents`·`close`는 그대로 |
| `OpenedSource::dirty(cx)` / `saving(cx)` / `Project::close_source` | 두 종류에 공통인 닫기 확인 사실과 소유권 해제. 화면의 닫기 절차를 실행하거나 자동 저장하지 않음 |
| `OpenAuthoring::snapshot()` | 준비된 원천·선택적 계획·저장 기준·산출물 관찰·이력·저장 상태 |
| `OpenAuthoring::derived()` | 첫 유효 계획 전에는 None. 그 뒤에는 기존 DerivedModel. 오류 중에는 입력이 정지되고 이전 결과는 낡음 |
| `last_operation()` / `disk_observation()` | 마지막 처리와 마지막 저장·감지·재읽기·명시적 생성 결과. 편집으로 IO 오류를 지우지 않음 |

형식 엔터티는 기존 Project의 파일 작업 토큰, 지식 공급, 공유 SelectionModel을 쓴다.
파일 읽기부터 파일 ID 중복 검사·게시까지 같은 토큰을 유지하므로 자기 저장 뒤
파일 ID가 바뀌는 도중 열어도 형식 엔터티가 둘이 되지 않는다. 형식 목록 안에서
볼륨·파일 ID로 중복을 판정한다. Project::open은 기존 CSV용 표면이다. 형식 인식이
필요한 새 소비자는 open_source를 사용한다. 기존 Workspace::open_path/open_entry의
반환 타입을 형식 엔터티로 바꾸지 않으며, 형식 원천의 화면 노출은 F4다.

### 15.2 원천·계획·저장본과 부재

`AuthoringSnapshot`의 `source: Arc<hbs_script::Document>`가 원천이다. `plan`은
`Result<Arc<GeneratedPlan>, Arc<PlanError>>`다. Err는 형식 진단 전체(위치·원문 포함),
원천 줄 대응 오류, 생성 문서의 거절을 구분한다. 진단이면 “형식 오류 N개로 CSV를
만들 수 없음”과 원인을 제공한다. 처음부터 오류인 UTF-8 문서도 열고 편집·저장한다.
빈 CSV나 과거 CSV를 현재 `plan`에 넣지 않는다.

`GeneratedPlan`은 생성 CSV를 읽은 `document`, 생성 바이트·양방향 대응표·창 출처를
담은 `csv: Arc<GeneratedCsv>`, CSV 물리 줄별 `source_lines: Arc<[Option<LineId>]>`,
그 원천 revision에 묶인 공통 `RevisionStamp`다. 계획과 Studio 검사는 이 document에
기존 `calculate_analysis`를 적용한다. 생성기의 slot 창 글자에 모델이 새 의미를 붙이지 않는다.

`saved_source`와 `saved_plan`은 마지막으로 연/성공적으로 저장한 **동일한 원천**에
대한 값이다. 저장 원천 자체가 잘못돼도 보존해야 하고, 그때 생성 CSV가 없다는
사실도 보존해야 하므로 둘을 분리했다. saved_plan은 디스크 CSV를 읽은 결과가
아니다. 산출물이 손으로 바뀌어도 saved_plan을 그 바이트로 바꾸지 않는다.
`disk`는 원천 파일의 저장 기준이며 CSV의 관찰은 `artifact`에 있다.

`dirty`는 현재 원천과 saved_source의 바이트 비교다. undo로 저장본으로 돌아가면
false지만 이전 revision의 계산·미리보기는 여전히 낡다. `can_undo`·`can_redo`는
형식 편집기의 이력이고, `saving`은 두 파일 저장 조작의 진행 상태다.

### 15.3 두 stamp와 행 ID 수명

형식의 `SourceStamp`는 DocumentId·EditorId·`hbs_script::Revision`을 갖는다.
초기 오류에도 존재하며 source 편집의 기준 검사·미리보기·receipt에 사용한다.
기존 `RevisionStamp::new`와 `revision() -> hbs_doc::Revision`은 그대로다.
유효한 생성 계획에는 같은 두 ID와 `source_revision()`을 더한 RevisionStamp를
붙인다(`with_source_revision`). 새 필드는 동등성·Hash·freshness에 포함된다.
따라서 같은 값의 인용만 바꾸거나 동일 raw 줄 둘을 교환하여 CSV 바이트가 같아도 낡다.

생성 CSV는 편집 이력을 갖지 않는다. 생성 수명의 첫 **실제 유효 CSV**로 초기
읽기 revision을 얻어 계획 stamp의 기존 revision 칸에 유지하고, 이후 현재성은
실제 source_revision으로 바뀐다. `revision()` 하나만 비교하거나 r0 표시를 형식의
원천 revision으로 읽으면 안 된다. 존재하지 않는 초기 CSV의 revision을 만들지 않기
위해 SourceStamp와 생성 계획의 stamp를 분리했다.

행 ID는 T083의 `GeneratedDocument<LineId>`가 발급한다(접점 1 §10).
매 생성의 전체 `csv.map.csv_to_source`를 생성 당시 source.line_id에 연결한다.
헤더만 None이고 raw·미확정·주석·빈 줄도 대응 키를 전달한다. 원천 위치가 있는데
ID를 찾지 못하면 PlanError::MissingSourceLine이며 None으로 바꾸지 않는다.
칸 편집·순서 이동·다른 줄 삽입·삭제·undo·redo를 넘어 같은 키는 같은 실제 RowId다.
새 줄은 새 키·새 ID이며 다른 키가 사라진 ID를 물려받지 않는다.

생성 수명은 형식 EditorId 하나에 묶인다. 첫 유효 생성에 시작하고 편집·오류 구간·
undo·redo·저장·명시적 생성·외부 변경 감지 중에는 유지한다. 과거 키 짝은 줄이지
않는다. Reload **성공**과 닫은 뒤 재열기는 새 형식 편집기·새 생성 수명을 만든다.
Reload 실패와 단순 외부 변경 감지는 기존 수명을 유지한다. 독립 재파싱·다른
EditorId·재열기의 LineId/RowId는 비교하지 않는다.

유효 계획 게시 때 기존 SelectionModel::refresh에 실제 생성 document와 그 stamp를
전달한다. 오류 때는 해당 문서의 진행 중 위치 조회·선택 검사를 중단하고 마지막
선택과 검사 당시 stamp만 유지한다(`suspend_document`). 과거 Present/Missing을
현재 오류 revision의 사실로 표시하면 안 된다. F4는 먼저 현재 plan의 존재를 검사해야 한다.
복구하면 같은 ID를 새 계획에서 다시 확인한다. 새 Presence 값이나 빈 문서를 만들지 않는다.

### 15.4 편집·통지·파생 계산

`OpenAuthoring::submit(impl Into<AuthoringCommand>)`는 단일 백그라운드 큐에 즉시
넣고 AuthoringOperation을 반환한다. 결과 대기를 버려도 이미 보낸 명령을 철회하지
않는다. `AuthoringEvent(Arc<AuthoringReceipt>)`와 receipt의 source/current는 CSV 서비스와
같이 개별 처리 기준·게시 시점의 상태를 구분한다. snapshot·파생 입력·공유 선택을
먼저 게시하고 notify·event를 낸 뒤 Operation을 완료한다.

| 명령 | 결과·거절 |
|---|---|
| `AuthoringCommand::Edit { base, edits }` | 형식 Edit 묶음 하나가 이력 한 단계. 큐 처리 시 base 재검사, Stale이면 전체 원천 유지 |
| `DocumentCommand::Undo / Redo` | 형식 이력. 빈 이력·무변경은 새 원천 revision을 만들지 않음 |
| `DocumentCommand::Edit / ApplyProposal` | Rejected(GeneratedCsvNotEditable). 생성 CSV를 고치거나 형식 원문 치환으로 번역하지 않음 |
| `OpenAuthoring::request_slot_preview / apply_slot_preview` | T086에서 자리표 AuthoringCommand::SlotPreview와 SlotCommandsPending을 제거. 같은 SlotCommand로 백그라운드 미리보기·원천 한 이력 단계 반영(15.9절) |
| `DocumentCommand::Save / DetectChange / Reload` | 15.5절. 공통 명령은 From 변환으로 직접 submit 가능 |
| `PreviewGeneration { base } / Generate { preview }` | 15.6절. 명시적 미리보기와 그 바이트 수락 |

형식 해석·생성·ID 연결·dirty 비교는 worker에서 수행한다. 유효 계획만 기존
DerivedModel에 입력하며 계산 합치기·catalog 세대는 10.4절 그대로다. 초기 오류에는
DerivedModel 자체가 없다. 이후 오류는 `suspend`로 입력을 중단하고 `has_input=false`,
last_freshness=Stale을 보인다. 진행 중이던 옛 계산도 현재 결과로 적용하지 않는다.
원천 복구 뒤에는 새 source revision으로 계산한다. 지식 공급도 형식 엔터티에 전달되지만
CSV 생성 바이트는 지식과 독립이다.

### 15.5 산출물 관찰과 두 파일 저장

`ArtifactObservation`은 CSV 경로, 원천 Detection, CSV의 `Result<DiskSnapshot, FileError>`,
ArtifactState를 함께 담는다. 열기·DetectChange·Save·명시적 생성 후 관찰한다.

| ArtifactState | 의미 |
|---|---|
| Matches | 원천 저장 기준이 현재 디스크와 같고, saved_plan의 예상 CSV와 디스크 CSV 전체 바이트가 같음 |
| Differs(ByteDiff) | 원천 기준·예상이 유효하고 CSV가 있으나 전체 바이트가 다름. 정확한 실제→예상 차이 포함 |
| Missing | 원천 기준·예상이 유효하고 CSV가 없음 |
| Unavailable | 원천 바깥 변경·삭제·읽기 실패, 저장 원천의 생성 실패, CSV 읽기 실패·일반 파일 아님. 원인을 구분 |

먼저 원천 기준, 다음 예상 생성 가능 여부, 다음 CSV를 판정한다. 원천에 문제가
있어도 별도 disk 관찰에는 CSV의 실제 부재·종류·읽기 오류가 보존된다. 인용·줄바꿈만
다른 경우도 Differs이고 해시·마커·명령 지식으로 같다고 바꾸지 않는다.

Save 순서는 원천 저장 기준 재검사 → 기존 CSV 상태 관찰 → 현재 원천 저장 →
현재 생성이 성공했고 **저장 전 CSV가 Matches일 때만** CSV 저장이다. 기존 조건부
교체·검증 절차를 내부 바이트 함수로 공유한다. 원천 문법을 저장 전에 고치지 않는다.
두 파일 저장은 함께 원자적이지 않다.

`SourceSaveResult`는 `source: Result<Saved, SaveError>`와 `csv: CsvSave`, 완료 후 artifact다.

| 결과 | 저장 기준·파일 |
|---|---|
| 원천 Conflict/Failed | CSV 쓰기 없음, Skipped(SourceSaveFailed). 기존 원천 저장 기준 유지 |
| 원천 성공, 생성 오류 | 원천 저장 기준 갱신. CSV Skipped(Plan). saved_plan도 오류, CSV는 그대로 |
| 원천 성공, 기존 CSV가 다름/없음/확인 불가 | 원천만 저장. CSV Skipped(Artifact)의 저장 전 상태·이유 유지 |
| 원천 성공, CSV 쓰기 실패 | 원천 저장 기준은 갱신. CSV Written(Err)의 원인·백업·정리 오류를 보존하고 두 파일 상태 재관찰 |
| 두 파일 성공 | 각각 검증된 Saved와 남은 백업 원인. 저장 원천과 생성 CSV 바이트 일치 |

dirty는 원천 저장 성공 여부만 반영한다. CSV 오류를 원천의 가짜 미저장 편집으로
바꾸지 않는다. Saving 알림 뒤에도 원천 편집·undo·redo·감지는 처리한다. 완료 때
캡처한 원천·plan만 저장 기준으로 바꾸고 사이의 새 편집은 유지한다. 저장 중 Save,
Reload, PreviewGeneration, Generate는 SaveInProgress다. 숨은 재시도는 없다.

진단을 저장한 다음에는 saved_plan이 없으므로 CSV를 자동 갱신하지 않는다. 원천을
고친 첫 저장도 그 이전 기준이 생성 불가였다는 이유로 CSV를 건너뛴다. 현재 원천을
명시적으로 생성하는 것은 다음 절이다. 이후의 상태는 다시 관찰한 전체 바이트로 결정한다.

### 15.6 명시적 생성과 바이트 차이

PreviewGeneration은 현재 source stamp, 생성 바이트, 관찰한 CSV DiskSnapshot을
묶은 읽기 전용 GenerationPreview를 만든다. 원천 진단이면 Plan 오류이며 미리보기가
없다. CSV가 없으면 before=None, 파일이면 정확한 바이트(비 UTF-8 포함)를 보인다.
폴더·링크·읽기 불가는 File 오류다. 미리보기는 파일을 쓰지 않는다.

Generate는 해당 불변 preview만 받으며 큐에서 source stamp를 다시 검사한다.
source가 바뀌면 Rejected(Stale), CSV가 바뀌면 Generated(Err(Conflict))다. 파일이
있으면 관찰 스냅샷 기준 교체, 없으면 create_file을 쓴다. 부재 검사 뒤 파일이
생겨도 create_new로 거절하며, 그 관찰을 Conflict로 반환한다. 원천은 저장하지
않으므로 미저장 원천으로 생성한 CSV는 saved_plan과 여전히 다를 수 있다.

`ByteDiff`는 before의 부재와 빈 파일을 구분한다. `after()`와 `changes()`의 전후
물리 줄·바이트 범위를 제공하며 원문 바이트를 보정하지 않는다. CRLF는 한 줄바꿈,
단독 CR/LF도 줄 경계이고 마지막 줄바꿈 뒤 가상 줄은 없다. 앞뒤의 동일한 물리 줄을
제외한 가운데를 한 변경 구간으로 보인다. 최소 LCS 편집 목록이나 의미상 동일성을
주장하지 않는다. 이 방식은 모든 줄의 인용·줄바꿈이 바뀌는 첫 생성에서도 선형
비교 비용을 유지하며, 비 UTF-8 CSV도 정확하게 보여 준다. 맨 앞 BOM은 별도 Bom 변경이며
물리 줄 범위는 1..1이다. BOM뿐인 입력은 물리 줄 0개이고 BOM 제거만 별도 변경이다.

### 15.7 가져오기

`Project::preview_import(relative, cx)`는 프로젝트 root 아래의 정상 상대 구성요소로
이루어진 CSV 경로를 받는다. 절대 경로·부모 이동·다른 확장자는 거절한다. 파일 접점과
마찬가지로 조상 junction을 고정하는 보안 경계는 아니다. 다른 자리로 대신하지 않는다.

`ImportPreview`의 읽기 메서드는 원래 디스크, 대상 `.hbtc` 관찰(이미 있음·읽기 실패
포함), ImportedCsv의 원천·raw·이유, 생성 결과, ByteDiff, ImportChange 목록을 제공한다.
ImportChange는 BOM 제거, 생성 줄의 LF화(원래 줄 번호), 인용 변화, 주석 앞 공백 제거,
헤더의 첫 줄 이동을 구분한다. 헤더 앞 raw·주석·빈 줄이 뒤로 가는 정확한 바이트는
diff에 있고 raw payload는 그대로다. importer의 UTF-8·헤더·Timeout·경계 거절을
ImportError::Csv로 그대로 반환하며 거절 뒤 파일을 쓰지 않는다.

`Project::apply_import(preview, cx)`는 그 프로젝트가 만든 preview만 받는다.
이미 있던 대상은 TargetExists다. 원래 CSV를 먼저 재검사하여 이미 낡았으면 쓰기
전에 Conflict로 끝낸다. 그 다음 `.hbtc`를 create_new로 만들어 검증하고, 원래 CSV를
preview의 관찰 기준으로 다시 검사·교체한다. 뒤 단계 실패면 검증된 `.hbtc`를 남기고
CSV 결과·산출물 관찰을 함께 반환한다. 되돌리려고 원천을 지우거나 자동으로 재시도하지 않는다.
성공 뒤 자동 열기는 하지 않는다. 이미 열린 CSV의 메모리 원문을 바꾸지 않으며,
기존 DetectChange가 이 변화를 드러낸다. 가져오기는 전체 바이트 보존이나 hilbench의
동일한 실행 의미를 보장하지 않는다(HC-146, 연동 미검증).

### 15.8 비용·시험·후속 소비

전체 해석·생성·대응·계획·IO·차이는 백그라운드다. 포그라운드는 준비된 Arc와 상태
교체·통지·큐 전송만 하며 큰 교체 스냅샷·결과의 해제도 백그라운드로 보낸다.
생성 ID 표는 살아 있는 생성 수명에서 한 번이라도 발급한 키 수에 비례하고 자동
절단하지 않는다. 형식 이력은 hbs_script의 스냅샷 정책을 따른다. ByteDiff는 원문과
물리 줄 수에 비례하는 메모리·시간을 쓰며 행 수의 제곱 크기 표를 만들지 않는다.

소비 시험·호출 예제는 `src/authoring/tests.rs`, `src/authoring/tests/{import_tests,lifecycle_tests}.rs`다.
F4의 바이트 fixture는 `fixtures::{AUTHORING_SOURCE, AUTHORING_CSV}`이며 BOM·혼합
줄바꿈·raw·끝 줄바꿈 없음과 정확한 생성 바이트를 모델 시험으로 확인한다.
원천/생성 ID 계약 fixture는 `tests/script_generation_contract.rs`다. 창 없는 gpui
시험 실행기로 초기 오류·회복·이력·stamp·공유 선택·거절·저장 중 편집·중복 열기·
부분 실패·미리보기 충돌·가져오기를 확인한다. 실제 hilbench·장비·에이전트를 실행하지 않는다.
새 파일 실패 정리는 Windows 파일 시험의 체크포인트로 재현한다.

성능 측정은 10,000줄 형식(머리말 2+행 9,998)에서 한 행의 Description 편집을 제출한
때부터 그 revision의 새 계획 게시까지, 그리고 10,000행 CSV의 파일 읽기·가져오기·
생성·차이·대상 관찰을 포함한 미리보기 반환까지다. fixture 준비·처음 열기는 제외한다.
Windows/MSVC Rust 1.98.1 debug test profile의 창 없는 TestAppContext에서
`cargo test -p hbs_project -j 2 --locked --offline measure_t082 -- --nocapture`로
2026-11-18에 측정했다. 두 시험은 같은 실행기의 기본 스케줄로 실행했다.

| 작업 | 입력 | 한 번의 관찰 |
|---|---|---|
| Description 편집 제출 → 새 계획 게시 | 형식 10,000줄, 90,007바이트 | 171.984ms |
| 가져오기 미리보기 | CSV 10,000행, 178,945바이트 | 161.537ms |

시간 자체는 시험의 합격 조건이 아니다. release·실제 UI 프레임·hilbench 성능을
나타내지 않으며 두 시험 모두 결과 바이트와 현재성을 별도로 단정한다.

F3-B는 같은 GeneratedPlan의 csv.map/rows와 source_lines, 같은 AuthoringSnapshot의
source.line(id)를 함께 사용한다. 다른 revision의 줄 번호·표를 섞거나 현재 plan이
없는 상태에서 이전 결과를 지금 계획으로 사용하는 것은 계약 밖이다. 형식 슬롯 명령,
외부 위치의 원천 이동, 실행 기록·Wait 경고는 이번 접점에 포함하지 않는다.

### 15.9 형식 원천 슬롯 명령 (T086 제안)

이하 F3-B 추가 표면은 앞 절의 F3-A 후속 범위를 구현한다. CSV 서비스의 공개 서명과
동작은 유지하며 형식 번역은 `authoring/slot_edits.rs`에 둔다. 화면은 같은 `SlotCommand`,
`SlotPreviewStatus`, `SlotPreview`, `SlotError`를 사용한다.

| OpenAuthoring 표면 | 계약 |
|---|---|
| `request_slot_preview(SourceStamp, SlotCommand, cx)` | 원천 기준과 그 revision의 생성 RowId·SlotKey를 캡처. 즉시 Calculating |
| `slot_preview()` | `AuthoringSlotPreviewState`: id, 원천 stamp, 선택적 catalog_generation, 기존 SlotPreviewStatus |
| `slot_preview_freshness(cx)` | 원천 DocumentId·EditorId·revision과 같은 DerivedModel catalog 세대 모두 검사 |
| `apply_slot_preview(&id, cx)` | 현재 Ready만 한 번 원천 worker 큐에 제출. AuthoringOperation 반환 |

계산 하나와 교체 가능한 다음 입력 하나만 유지한다. Superseded·NotReady·AlreadySubmitted·
Stale은 14절과 같다. 최초 형식 오류로 DerivedModel이 없을 때 catalog_generation은 None이며
미리보기는 원래 PlanError를 담은 `SlotError::AuthoringPlan`으로 실패한다. 원천 편집기의
거절은 `AuthoringEdit`다. 숫자·명령·줄바꿈·위치를 자동 보정하거나 다른 편집으로 재시도하지 않는다.
준비된 편집 묶음은 포그라운드에서 복제하지 않고 Arc로 큐에 넘긴다. worker가 앞선 편집 뒤
SourceStamp를 다시 검사하고 `Editor::apply` 한 번으로 반영한다. undo도 한 번이다.

`SlotPreview::authoring()`이 형식일 때만 `AuthoringSlotPreview`를 준다. 읽기 메서드는
`base`, `changed_lines`, `inserted_lines`, `removed_lines`, `moved_lines`, `reparented`,
`generated_csv`다. 각 줄에는 LineId·당시 1부터인 물리 줄 번호·줄바꿈을 포함한 원문이 있다.
변경·이동은 전후를 함께 담는다. 새 LineId와 RowId는 미리보기 안에서만 유효하다.
실제 반영 이후에는 새 snapshot에서 ID·줄 번호를 다시 읽는다.

원천 복사본에 실제 묶음을 적용한 뒤 다시 생성한 바이트가 미리보기의 기준이다.
CSV 쪽 cells·inserted·removed·moved도 이 바이트에서 계산한다. 영향은 현재 생성 문서의
복사본을 가진 **하나의 EditSession**에서 전후 snapshot을 만들어 compare_edits에 전달한다.
MoveRow는 먼저 실제 CSV MoveRow로 옮겨 ID를 유지한다. 나머지는 원천 줄 키의 순서로
맞춘 물리 줄 패치를 한 묶음으로 적용한다. 같은 키의 변경 줄은 개별 Replace이며, 없어진
줄의 삭제와 새 줄의 삽입은 분리해 옛 ID가 새 줄에 넘어가지 않게 한다. 끝 바이트를 재생성
CSV와 비교하고 맞지 않거나 공통 키 순서가 맞지 않으면 SourceCorrespondence로 실패한다.
원천 Move를 삭제+삽입으로 영향 계산하지 않으며, 독립 재파싱의 ID를 같은 ID로 간주하지 않는다.

slot 블록은 slot 머리말부터 다음 slot/tc 직전까지, tc 블록은 다음 tc 직전까지다.
그 안의 주석·빈 줄·raw도 그룹 복제·삭제 대상이다. 블록 밖 바이트는 그대로다.
그룹 안 raw payload는 불투명하게 복제하며 새 부모 번호의 의미를 부여하거나 고치지 않는다.
행 단독 raw 셀/Params 수정은 기존 CSV 편집기로 얻은 payload를 raw 한 줄에 다시 담는다.
빈 Command는 형식 Row 문법이 허용하지 않으므로 새 빈 행은 ADR 0014·접점 12 §2.3대로 raw다.
가짜 명령 이름을 채우지 않는다. raw는 slot 창을 상속하지 않는다.

행 번호 변경은 기존 창 값을 새·복원 slot 머리말에 그대로 복사하여 CSV의 TC·Sequence
외 셀이 바뀌지 않게 한다. 슬롯 TC 변경에서 같은 부모 아래 다른 슬롯이 있으면 선택 블록
앞에 새 TC 머리말, 뒤 형제 앞에 원래 TC 머리말을 넣는다. reparented는 편집기의 실제 보고다.
삽입의 인접 물리 줄 기반 줄바꿈 선택은 14.1절을 따르며 따옴표·줄바꿈을 정규화하지 않는다.

### 15.10 현재 계획에서 원천 위치 찾기

`AuthoringSnapshot::locate_row(&RevisionStamp, RowId)`는 `SourceLocation { line: LineId,
number: usize }`를 준다. 같은 생성 수명의 옛 stamp도 그 ID가 현재 계획에 있으면 현재 줄을
준다. 삭제됐다면 NotInCurrentPlan, Reload/다시 열기 등 수명이 다르면 NoCorrespondence다.
raw 후보도 source_lines로 간다. 가까운 줄·같은 이름·파일 순서로 대신하지 않는다.

`locate_slot(&RevisionStamp, SlotKey)`는 떨어진 같은 키의 모든 slot 머리말 목록을 준다.
`rows_for_line(&SourceStamp, LineId)`는 현재 그 원천 줄에서 생성된 RowId 목록(없으면 빈 목록)을
준다. 머리말·주석·빈 줄에 임의의 행을 붙이지 않는다. 모두 계획이 Err면 먼저
`SourceLocationError::NoPlan(PlanError)`이며 과거 대응을 현재로 내지 않는다.
슬롯 조회는 원천 순회이므로 백그라운드에서 호출한다. stamp와 좌표는 같은 snapshot에서 읽는다.

### 15.11 실행과 보관한 형식의 위치

백그라운드 RunModel에 `authoring_start_availability(&AuthoringSnapshot)`와
`start_authoring(&AuthoringSnapshot, MockRun, now)`를 더한다. dirty면 UnsavedSource,
계획 Err면 NoPlan, artifact가 Matches가 아니면 실제 관찰을 담은 Artifact로 시작 불가다.
원천 디스크를 다시 확인하고, 산출물 관찰의 CSV DiskSnapshot·현재 생성 document로 기존
start_availability를 호출한다. 실행되는 script와 RunSource의 path/bytes는 CSV다.
원천 바깥 변경도 SourceChanged로 거절하며 원래 실행 차단·연결·저장소 검사는 그대로다.

`RunSource.authoring: Option<RunAuthoringSource>`에는 형식 path와 saved_source의 정확한 bytes가
있다. 시작 intent부터 두 파일을 함께 보관한다. 형식 실행의 revision_label은 SourceStamp의
원천 revision 표시이고, CSV 전용 revision은 None이다. 생존 중 stamp는 생성 계획의 stamp다.
CSV 실행 기록은 authoring=None이며 기존 revision 계약을 유지한다.

Studio 상태 JSON은 **판 2**로 쓴다. source 안 선택적 authoring 객체의 필수 키는 path·text다.
판 1은 기존 필수/추가 키 검사 그대로 읽고 형식 없음으로 복원한다. 판 2도 추가 키·null·
자료형·절대 경로·바이트 한도를 검사하며 모르는 판은 거절한다. 복원 뒤 revision/stamp는
여전히 None이다. 이 판은 Studio 보관 형식이며 hilbench 프로토콜 판이 아니다.

`RunSource::authoring_map(current_source: Option<&[u8]>)`은 형식 바이트를 독립 재파싱·재생성한다.
NoAuthoring·InvalidSource·NoPlan·CsvMismatch를 구분하며 CSV 전체 바이트가 일치할 때만
Ready(RecordedAuthoringMap)다. 이 작업은 백그라운드다. map의 document와 lookup은 **그 기록
안에서만** 쓰는 ID이며 기존 Exact/Ambiguous/SlotOnly/NotFound/LookupError를 유지한다.
`locate_row`는 실행 당시 원천 줄 번호 executed_line을 준다. 현재 원천 바이트가 기록과
같을 때만 current_line도 주며, 다르면 “지금 원천과 다름: 실행 당시 줄만”이다.
독립 재파싱한 원천 LineId를 live 편집기의 LineId와 비교하지 않는다. 외부 행 번호 규칙이나
실제 hilbench 결과 대응을 확인한 것은 아니다(HC-166, 제안 P4).

### 15.12 슬롯 창을 상속한 Wait 경고

`AuthoringSnapshot::wait_warnings(Option<&DerivedResult>)`는 백그라운드 계산이다.
`OpenAuthoring::request_wait_warnings(cx)`는 현재 snapshot·파생 결과·catalog 현재성을 함께
캡처해 그 계산의 Task를 돌려준다. 이미 낡은 catalog 결과는 Stale이다.
NoPlan·Pending·Stale·Ready를 구분한다. 현재 생성 계획과 파생 결과 stamp가 다르면 계산하지
않는다. 호출자는 DerivedModel의 catalog 현재성도 확인하고 Ready의 catalog_generation을
그대로 표시해야 한다. 같은 stamp라도 낡은 지식 세대의 결과를 현재 지식으로 표시하지 않는다.

Ready에는 원천 계획 stamp, catalog 세대, warnings와 cannot_check 목록이 있다.
조건은 공급된 분류가 Wait, 직접 대기 근거가 WindowTime, GeneratedRow의 WindowOrigin이
Slot인 경우다. WaitWarning에는 생성 RowId, 원천 행 위치, slot 위치, 물려받은 창의 글자와
계획의 근거가 있다. notice는 문서 03 §3 L43~L44·HC-154와 “Studio 경고 / 연동 미검증”이다.
명시적인 @, waitTime, 다른 분류는 이 경고가 아니다. 명령 지식 없음·이름 불일치·분류 미제공은
cannot_check의 행과 원래 Issue로 남긴다. 직접 대기 미확정도 별도 확인 불가다.
“경고 0개”만으로 검사됨을 표시하지 않고 cannot_check.len()을 함께 읽는다.
hbs_plan의 StudioCheck와 hilbench 오류·HW 결과를 바꾸지 않는다.

### 15.13 T086 비용·시험과 호출자 주의

포그라운드는 Arc·작은 토큰 복사와 상태 교체·큐 전송이다. 번역·원천 복사 편집·재생성·
두 영향 계획·차이와 큰 교체 자료의 해제는 백그라운드다. 현재 생성 CSV는 재사용한다.
원천 묶음 K개는 접점 12대로 최대 K회 전체 해석한다. 영향용 CSV 패치 M개도 현재
EditSession/Editor 계약상 최대 M회 전체 복사·해석이 든다. 단순히 계획 두 번의 비용이 아니다.
모든 CSV 패치를 한 apply로 처리하여 행마다 undo 스냅샷을 누적하지 않는다. 보조 메모리는
전후 문서·계획과 패치 문자열·줄 수에 비례하며 N×N 대응표를 만들지 않는다.

1만 데이터 행 측정은 `measure_t086_authoring_slot_previews`다. 100개 slot 블록에 각 100행,
머리말을 포함해 10,101줄이며 SetWindow는 첫 슬롯의 100행, Renumber는 첫 행 하나다.
측정은 요청 제출부터 Ready 게시까지이고 준비·열기는 제외한다. 시간 자체는 합격 조건이 아니다.
2026-11-18 Windows/MSVC Rust 1.98.1 debug test profile, 창 없는 TestAppContext에서
`cargo test -p hbs_project -j 2 --locked --offline measure_t086_authoring_slot_previews -- --nocapture`로
관찰했다. 원천은 101,997바이트다. 각 명령 한 번이며 워밍업·중앙값 측정은 아니다.

| 작업 | 변경 범위 | 한 번의 관찰 |
|---|---|---|
| SetWindow | 한 slot 머리말, 생성 100행 | 4.197575s |
| Renumber(Row) | 한 행 TC·Sequence, 새/복원 머리말 | 447.939ms |

첫 수치는 원천 머리말 한 줄만 바꾸어도 영향 비교용 CSV의 100개 패치에 전체 해석이
반복되는 현재 접점 비용을 포함한다. 1만 행 전체가 한 슬롯인 경우, release 성능,
UI 프레임 시간이나 hilbench 실행 시간의 상한으로 일반화하지 않는다.

소비자 바이트 fixture는 `crates/hbs_project/fixtures/authoring_slots.rs`다. 모델 시험은
`authoring/tests/{slot_tests,model_tests}.rs`, 실행 시험은 `run/tests.rs`, 상태 판 검사는
`run/codec.rs`다. 손으로 정한 전체 원천·CSV, 떨어진 블록·@·주석·빈 줄·raw·CRLF·EOF,
한 번 undo, CSV와 같은 Params 해제 값·Move 영향, 기준 재검사·위치 수명·경고·기록 재열기를 확인한다.

호출자가 가정하면 안 되는 것: 미리보기 ID가 본 편집기 ID, 원천 슬롯 창이 실제 관측 창,
Ready가 반영 완료, 형식과 CSV에서 SetWindow가 같은 셀을 변경함, RowId가 Reload를 넘음,
형식 없는 기록에 현재 형식을 붙일 수 있음, 기록 CSV 불일치를 무시할 수 있음,
cannot_check가 경고 없음, Studio 편집 영향이 실제 실행 변화라는 것.

## 16. live 디버그 (T090, 접점 2 추가 제안)

P1·HC-169·HC-231~235의 **MCP mock 전용, 연동 미검증** 연결이다. 실행기나
HW 판정을 만들지 않는다. 기존 정식 실행과 15.11절의 형식 실행 API는 그대로다.
`run::RunModel`이 `hbs_debug::Session<Live>`를 소유하고, 기존 `RunService::execute`
작업 안에서 계획 계산·관측·제어·스냅샷 복사를 한다. foreground는 준비된 스냅샷을
교체한다. 새로운 Task·타이머·환경 설정·프로세스 경로 탐색은 없다.

### 16.1 지식과 사용 가능 여부

21절의 연결 서비스를 쓰는 조립은 이 지식 전달을 그 서비스에 맡긴다.

조립부는 `LoadedKnowledge`가 바뀔 때 `execute` 안에서
`set_debug_knowledge(Option<Arc<LoadedKnowledge>>)`를 호출한다. 공급자가 비워지면
None을 전달한다. 실행 서비스가 공급자를 만들거나 capabilities를 다시 조회하지 않는다.
이 입력과 연결 준비 변경 때만 T087 판정을 갱신한다. capabilities는 원래 지식 snapshot을
빌려 쓰며 따로 캐시하지 않는다. 연결 종료는 기존 EventDriver 통지로 반영된다.

`RunSnapshot.debug_support`와 `debug_support()`의 갈래는 KnowledgeAbsent,
NotConnected, ExecutableMismatch { knowledge, connected }, Client(DebugAvailability)다.
실행 파일은 호출자가 전달한 PathBuf 값이 같아야 한다. alias·다른 표기·다른 실행 파일을
같다고 추측하지 않는다. Client 안에 T087의 원래 capability 원문, 상세 실패 이유와
contracts가 있다. `is_available()`은 Client.result가 Ok인 경우뿐이다.

CSV의 `debug_start_availability(disk, document)`와 형식의
`authoring_debug_start_availability(snapshot)`은 기존 시작 조건을 먼저 검사한 뒤
디버그 지원을 확인한다. 따라서 미저장·바깥 변경·형식 계획 실패·산출물 불일치·기존
실행 차단은 원래 RunError이고, 디버그 조건은 `RunError::Debug(DebugError)`다.
이 사전 검사는 디스크 IO를 포함하므로 render에서 부르지 않는다. 문서 변경 때
서비스 작업으로 다시 검사해 반환한 이유를 표시한다.

### 16.2 시작과 실행 복사본

| 표면 | 계약 |
|---|---|
| `start_debug(disk, document, stamp, input, DebugStart, now)` | CSV의 저장 바이트로 시작. `DebugStart`의 pause_on_entry는 호출자가 정하며 breakpoints는 Row 또는 Slot 입력 목록 |
| `start_authoring_debug(snapshot, input, DebugStart, now)` | 형식의 생성 CSV를 실행하고 saved 형식 바이트도 기존 intent에 함께 보관 |
| `DebugStartMetadata` | 처음 시작에 보낸 pause_on_entry와 중복 제거·정렬한 슬롯 집합. 후속 breakpoint 교체로 바뀌지 않음 |
| `debug_session(RunId)` | 백그라운드에서 읽는 live 세션의 공유 참조. mutable 세션이나 재송신 경로를 노출하지 않음 |

행 입력은 현재 Document로 계산한 계획에서 슬롯 키로 옮긴다. RowAbsent 또는
RowUnplaced(행 ID와 계획 gap 근거)는 전송하지 않고 오류로 반환한다. Action뿐 아니라
슬롯에 배치된 행은 같은 슬롯 경계 breakpoint다. Slot 입력은 실행 복사본에 없더라도
그대로 보낸다. 계획 재생의 명령 단위 breakpoint로 바꾸지 않는다.

live의 불변 계획은 RunSource의 CSV 바이트를 독립 파싱하여 계산한다. 편집기의 RowId를
이 계획과 비교하지 않는다. intent 저장 → 한 번 송신 → 시작 결과 저장 순서를 유지한다.
시작 수락 뒤 세션을 만들고 시작 응답의 debug를 즉시 넣는다. debug 부재는 첫 조회까지
관측 전이다. 세션 생성 실패도 이미 수락된 job·기록을 지우지 않고 record.debug_error에
남긴다. 시작 거절·불명은 기존 StartState/차단 규칙이며, 로컬 디버그 거절은
StartState::DebugUnavailable다. 시작과 제어를 자동 재시도하지 않는다.

### 16.3 조회·이벤트·terminal

기존 `query_due(now)`·`poll_job(now)`의 1초 간격을 그대로 쓴다. now는 호출자가
같은 단조 시각 기준으로 전달한다. 이 간격은 Studio 결정이며 hilbench 권장값이 아니다.
정지 중 status도 active이며 조회한다(HC-234). 끊김·유휴·관찰 중단·terminal에서는
자동 상태 조회가 없다. `RunService` 자체는 타이머를 만들지 않는다.

이번 get 응답의 debug 전체를 세션에 적용한 뒤, 그 응답의 last_event_seq가 세션의
after_seq보다 클 때에만 이벤트를 한 번 요청한다. after_seq는 그대로 보내며 +1을
하지 않는다. limit와 wait_ms는 보내지 않는다. 응답 more로 즉시 반복하지 않는다.
terminal status와 data 원문은 observe_terminal에 넣고, 같은 응답이 알린 남은 이벤트를
한 번 읽은 뒤 기존 결과 요약 경로를 수행한다. 끝난 job의 다음 자동 조회는 없다.
terminal 시 서버가 한 번에 전부 주지 않으면 받은 이벤트와 커서까지 보이며 추가
배치가 전부 수집됐다고 약속하지 않는다.

`debug_bridge.rs`가 T087 → T088 변환의 유일한 모듈이다. Number로 옮길 수 없는 토큰은
해당 관측 전체를 넣지 않고 오류·원래 토큰을 보인다. 이벤트 슬롯은
`hbs_hilbench::DebugEvent::slot()`에서 받으며 fields를 키 이름으로 찾지 않는다(T091).
두 DebugNumber를 모두 Number로 옮길 수 있을 때만 slot을 준다. 없음의 이유가 있거나
변환이 실패하면 기존처럼 slot=None이다. 문자열·음수·소수·미제공의 처리와 큰 정수
보존은 같다. T088 LiveEvent의 표면을 유지하므로 없음의 이유를 별도 칸에 추가하지 않는다.
fields의 이름·원문, raw, source_line은 그대로 옮기며 이름을 해석하지 않는다.
source_line을 행 번호로 연결하지 않는다.

`TranslationError { field, token }`의 공개 타입은 그대로다. field는 hilbench 키가 아닌
모델의 보일 이름이며 token은 실패한 원래 토큰이다. 이름은 다음과 같다(T091).

| 값 | 보일 이름 |
|---|---|
| 슬롯의 TC# / Sequence | 슬롯 TC 번호 / 슬롯 Sequence 번호 |
| 디버그 계약 판 | 디버그 계약 판 |
| 정지 순번 | 정지 순번 |
| 관측된 정지 경과 / 한도 | 관측된 정지 경과(ms) / 정지 한도(ms) |
| 마지막 이벤트 순번 | 마지막 이벤트 순번 |
| 이벤트 순번 / 실측 시간 | 이벤트 순번 / 이벤트 실측 시간(ms) |
| 송신 변환의 번호 | 요청 번호 |

이벤트 묶음의 이음 거절·변환 오류, 클라이언트 해석 실패·거절은 events_stopped와
원문 증거에 남기고 그 세션의 이벤트 요청을 중단한다. 상태 조회는 계속한다. 같은 앱의
재연결에서도 이 중단을 해제하지 않는다. 재시작한 새 세션만 처음부터 읽는다.

### 16.4 제어와 현재 문서의 breakpoint

`request_debug_control(id, Operation)`은 세션 execute가 새로 발급한 ControlRequest만
한 번 보낸다. Continue/StepOver/StepOut/Pause가 대상이다. 세션의 불가 이유는
DebugError::OperationUnavailable에 원래 이유의 소유 문자열로 반환한다. StepIn은
SlotBoundaryOnly, Stop은 CancelThroughModel이며 stop 버튼은 기존
`request_cancel`/`finish_cancel`을 사용한다. 정지 중 취소도 같은 경로다.

반환된 `PendingDebugControl`을 await한 `DebugControlReply`는
`finish_debug_control`로 적용한다. 모델 소유권·RunId·원래 RequestId를 확인하고,
accepted/rejected/unknown과 거절 종류·code·message·응답 원문을 보존한다. 수락에
포함된 debug는 별도 상태 관측으로 적용한다. 수락 자체가 위치 이동이나 성공 판정은 아니다.
`debug_control(id, op).await`는 위 두 단계를 합친 편의 함수다.

응답을 기다리는 동안에도 조회하려면 `execute`에서 request만 반환하고, 그 pending을
서비스 직렬 큐 밖에서 기다린 뒤 별도 execute로 finish한다. 편의 함수를 한 execute에서
기다리면 기존 10.6절처럼 뒤의 조작도 기다린다. pending을 버려도 전송을 철회하거나
같은 정지 순번을 다시 열지 않는다. 결과 불명은 다음 상태 조회로만 확인한다.

`request_debug_breakpoints(id, &DebugDocument, &[BreakpointInput])`은 현재 문서 계획으로
행을 해소한 전체 슬롯 집합을 session.replace_breakpoints에 넘긴다. 세션이 불가이면
보내지 않는다. 반환 pending/finish는 일반 제어와 같다. `DebugDocument::csv` 또는
`DebugDocument::authoring`을 쓰며, 형식의 Row 입력은 그 snapshot의 생성 CSV RowId다.
원천 LineId를 직접 넣지 않는다. 현재 문서가 수정될 때
`observe_debug_document(id, Some(&current))`도 서비스 작업으로 호출한다. 표시할 현재
문서가 없거나 유효한 생성 계획이 없으면 None으로 관측을 지운다.

### 16.5 스냅샷·재연결·비용

RunRecord.debug는 `Arc<LiveRunSnapshot>`이다. position(출처·위치·소유한 원문 근거),
모든 조작의 availability와 이유, breakpoint availability·보낸 집합·해소·받은 verified
목록·차이, events·dropped_events·after_seq, 최신 상태·terminal·last_control,
control/events 원문 증거, error·events_stopped, document_matches를 가진다.
정지 경과·한도는 snapshot.paused_ms/max_pause_ms의 받은 값이며 시계로 늘리지 않는다.
document_matches는 실행 CSV와 현재 CSV 및 선택 형식 원천 바이트를 비교한 Some(bool)이다.
현재 문서가 미제공이면 None이다. false여도 실행 세션을 편집본으로 다시 만들지 않는다.
세션 생성 전 오류는 RunRecord.debug_error, 디버그 지원은 RunSnapshot.debug_support다.

상태 JSON은 **판 3**으로 쓴다. 선택 `debug_start`에 entry_pause와 initial_slots(숫자 쌍)를
intent부터 보관한다. 재시작 때 처음 보낸 집합을 정확히 복원하려고 판을 올렸다.
판 1·2는 이전 계약대로 읽는다. 판 3도 추가 키·null·자료형·중복·정렬·음수 오류를 거절한다.
이벤트·제어 요청·세션의 사용한 정지 순번은 저장하지 않으며 자동 재송신 자료가 아니다.

같은 앱에서 reconnect하면 같은 workspace와 보관 job ID로 조회하고 기존 세션·정지·
after_seq를 유지한다. 연결 종료만으로 정지를 풀거나 terminal로 만들지 않는다(HC-097·168).
앱을 다시 열면 debug_start로 디버그 시작 기록임을 알 수 있고, 첫 debug 조회에서 새
세션을 만들어 after_seq=0부터 읽는다. 판 1·2에는 초기 목록이 없으므로 첫 debug 조회
전에는 일반 기록으로 보인다. 이후 debug가 관측되어도 초기 집합을 지어내지 않고
record.debug_error=InitialBreakpointsAbsent로 표시하며 live 제어를 열지 않는다.
기존 job 조회·취소는 계속 가능하고 받은 debug는 record.snapshot에 보존한다.
재시작한 계획은 보관한 CSV와 그때 공급된 지식으로 다시 계산하며, 과거 catalog를
보관했다고 가정하지 않는다. 지식이 없으면 명령 분류는 미확정으로 남는다.

계획 계산과 행 해소는 문서 크기에 비례하는 백그라운드 작업이다. live 세션은
LIVE_EVENT_LIMIT(1024)개의 최근 이벤트와 현재 위치 근거를 보유한다. 게시 복사는 이
한도 안의 이벤트·최신 원문 크기에 비례하며, 기존 서비스의 한 슬롯 채널이 늦은 UI의
스냅샷 누적을 막는다. 이 한도는 이벤트 개수이며 개별 원문의 절대 바이트 한도가 아니다.

소비자 fixture는 `crates/hbs_project/fixtures/live_run.rs`이며 대역 계약 시험에서도
컴파일한다. 프로세스 없는 시험은 `src/run/tests/debug_tests.rs`, 실제 대역을 띄우는
시험은 `src/run/tests/double_contract.rs`다. 후자는 기존 TS-11 감독으로 상한·소유 PID
정리를 수행한다. 단독 실행 시 먼저 workspace의 hbs_hilbench_double을 빌드해야 한다.

호출자가 가정하면 안 되는 것: capability가 없는 live 제어를 계획 재생으로 대신함,
수락이 슬롯 완료·PASS임, 경계 정지가 판정에 영향 없음, 이벤트 시계가 TIMING과 같음,
새 앱 세션이 과거 제어 결과를 기억함, terminal의 한 번 읽기로 모든 페이지가 수집됨,
정지 경과가 현재 시각까지의 값임, 대역 통과가 실제 hilbench·HW 연동 확인임.

## 17. AI 대화 서비스 (T093, 접점 2 추가 제안)

`conversation::ConversationService`는 한 Workspace가 소유하는 gpui 엔터티다.
파일·ACP 실행·스냅샷 직렬화·범위 문맥 생성·resync·비교·정리는 백그라운드에서
수행한다. 화면은 준비된 원문 사건과 결과를 관찰하고 요청을 보낸다. 실제 에이전트,
격리 옵션의 효과, 지식 통로를 실제 에이전트가 띄우고 읽는 동작은 **연동 미검증**이다.

### 17.1 생성·열기·지식

1. 13.1절대로 Workspace와 그 Workspace의 KnowledgeSupply를 만든다. 공급자는
   조립부가 계속 보관한다. 동일 Workspace의 `conversation(&supply, &locations, cx)`는
   언제나 같은 서비스 엔터티를 반환한다. 다른 Workspace의 공급자는 거절한다.
2. `LaunchRequest`는 agent_name, executable, args, environment, meta,
   isolation_options, knowledge_executable이다. 17.7절의 모델 서비스가 설정 snapshot과
   hbs_agent의 실행 줄 규칙으로 만든다. 이름별 분기·실행 파일 탐색은 모델에 없다.
   knowledge_executable은 조립부가 주며 경로 검증은 기존 hbs_agent/hbs_rpc이다.
3. 확인 화면은 `LaunchRequest::notice()`의 에이전트 이름, `inheritance()`의 MCP 상속
   문장, 격리 옵션 목록과 `isolation_verification()`의 "연동 미검증"을 보인다.
   목록이 비었으면 넘기는 옵션이 없다. 옵션 전달은 격리의 증거가 아니다(ADR 0012).
4. 사용자가 확인한 이번 요청만
   `open(launch, Some(UserConfirmedMcpInheritance), cx)`로 보낸다. None은
   ConfirmationRequired이며 파일·프로세스를 만들지 않는다. 확인을 보관하거나
   다음 열기에 재사용하지 않는다. `launch_notice()`에는 표시 자료만 남는다.
5. 열기 요청에서 공급자의 현재 입력을 다시 확인한다. Loaded일 때의
   `Arc<LoadedKnowledge>`만 채택한다. Absent/Unavailable/Querying/Failed는
   `Rejection::Knowledge { state, failure }`이며 이전 loaded 값도 쓰지 않는다.
   같은 root라는 문자열만으로 다른 프로젝트의 지식을 채택하지 않는다.
6. worker가 Catalog를 그대로 복제해 Snapshot을 만들고, surrogate가 있으면
   `Declared { scenario }`로 원문을 옮긴다. 없으면 NotDeclared다. 카드 본문을
   보충하려고 조회하지 않는다. 64 KiB 초과와 인코딩 오류는 원래 SnapshotEncoding
   실패다. 일부 명령을 줄여 열지 않는다. 실제 쓰기는 Conversation::open 한 번이다.

`opening_knowledge()`에는 당시 출처·원래 지식·대역 시나리오·계약 근거가 남는다.
열린 뒤 다른 지식 세대, 미제공 상태, 프로젝트 변경이 관찰되면 `knowledge_changed()`가
참이므로 "열 때의 지식(지금 불러온 지식과 다름)"으로 표시한다. 파일을 다시 쓰지 않는다.
이는 공급자 상태의 비교이며 실제 설치본이나 스냅샷 파일의 외부 변경 감시가 아니다.

### 17.2 자리·수명·백그라운드 소유

자리는 호출자가 제공한 `SettingsLocations.local_app_data`다. 기존 절대 폴더여야 한다.
그 아래 `hbstudio/conversations/`가 모든 대화의 공통 부모다. 작업공간 이름은
`<Unix 시각 나노초>-<프로세스 내 단조 번호>`이며 스냅샷은 같은 부모의
`<같은 이름>.json`이다. 스냅샷은 작업공간 밖이다. 폴더 생성은 배타적 create_dir,
스냅샷은 hbs_agent의 새 파일 생성이다. 충돌은 오류이고 이름을 바꿔 재시도하지 않는다.
이전 대화의 폴더나 파일을 검색·재사용·정리하지 않는다. 환경 변수와 임시 경로 대체가 없다.

모델이 예약한 빈 루트를 hbs_agent가 아직 소유하지 못하고 열기가 실패한 경우만
비재귀 remove_dir를 한 번 시도하고 `empty_root_cleanup`에 결과·경로·원인을 남긴다.
내용이 생겼으면 삭제 실패로 드러난다. hbs_agent가 소유한 뒤의 정리는 그 모듈만 한다.

| 관찰 값 | 의미 |
|---|---|
| `snapshot().stage` | Closed, Unavailable(사유), Opening, Open, Unusable, Closing, Ended, OpenFailed(원래 실패) |
| `snapshot().opened` | 작업공간·스냅샷 경로와 원래 Initialization/SessionInfo. 미제공이면 None |
| `snapshot().close` | 명시적 닫기의 원래 CloseReport. 회수·준비 rollback·작업공간·스냅샷 결과와 남은 경로 |
| `OpenFailure::Agent` | 원래 OpenError와 cleanup. 인증 필요는 `authentication_required()`로 구별 |
| `OpenFailure::Location` | 바탕 부재·상대 경로·생성 실패와 원인. 다른 자리로 진행하지 않음 |
| `last_rejection()` | 최근 로컬 요청 거절. 원격 오류와 섞지 않음 |

Opening/Open/Unusable/Closing 중 새 열기는 AlreadyOpen이다. 기존 대화는 명시적으로
닫은 뒤 새로 연다. 대화 중 agent_name은 고정이다. 초기화와 세션 열기는 hbs_agent의
completion을 끝까지 구동한다. Opening 중 닫기 요청은 그 완료 뒤 소비된다. 초기화가
응답하지 않으면 그 요청도 대기하며, 임의 timeout이나 확인되지 않은 정리 완료는 없다.

worker는 Conversation을 소유한다. Turn의 가변 빌림 동안에도 요청 채널에서 권한·취소·
닫기를 처리한다. Events는 독립 백그라운드 task가 초기화·턴·유휴 모두 계속 구동한다.
느린 foreground는 사건 구동을 막지 않는다. 원문 기록은 제한된 저장소에 남고 변경 신호는
합쳐진다. sampler는 백그라운드에서 스냅샷을 복사하고 한 슬롯 채널로 게시한다.
foreground는 준비된 값 교체·알림과 기존 문서 명령 전송만 한다. 타이머·폴링은 없다.

창 닫기 순서: 조립부가 서비스에 `close(cx)` → Ended와 CloseReport를 관찰 → 실패 단계와
남은 경로 표시 → 엔터티를 놓는다. 진행 중 Turn은 빌림만 끝내고 Conversation::close가
소유 프로세스를 회수한다. 서비스 해제나 Events 종료를 정리 완료로 표시하지 않는다.
UI 뷰를 닫는 것은 Workspace의 서비스 소유권을 없애지 않는다.

### 17.3 첨부·보내기·대기열

`capture(&OpenedSource, PromptScope, cx)`는 현재 프로젝트에 열린 CSV의 게시된
Document Arc와 RevisionStamp를 함께 묶은 `AttachedDocument`를 준다. 내부 바이트·
revision·엔터티 대응은 호출자가 교체할 수 없다. `info()`의 AttachmentInfo에는 서비스가
부여한 AttachmentId, 작업공간 이름 `document-<ID>.csv`, stamp, scope가 있다.
파일 이름은 원본 경로나 엔터티 정체성이 아니다. 칩은 이 info를 표시하고 같은 첨부를 보낸다.
캡처 뒤 문서를 고쳐도 이미 붙인 사본의 기준은 바뀌지 않는다. 다시 붙이기는 새 capture다.

형식 OpenedSource와 source_revision이 있는 생성 계획은 FormatUndecided다.
현재 프로젝트에 열린 형식 문서의 산출 CSV를 일반 CSV로 열었어도 거절한다. 근거 문구는
"AI가 쓰는 파일 형식 미정(F5, ux.md 10절)"이다. 닫힌 문서·다른 서비스가 준 첨부·같은
문서의 중복 첨부도 거절한다. 미저장 편집을 저장하거나 디스크에서 다시 읽지 않는다.

`send(Draft { message, attachments }, cx)`는 유휴이면 Some(TurnId), 진행 중이면
None과 대기 글 하나를 남긴다. 둘째 대기 글은 QueueFull이다. `queued()`로 읽고
`edit_queued`로 바꾸거나 `delete_queued`로 지운다. `send_now`는 현재 턴의 cancel을
한 번 보낸다. 같은 요청을 반복해도 추가 취소하지 않는다. 대기 글은 원래 턴 결과를
게시한 뒤에만 시작한다. 전송 종료로 재사용 불가이면 글을 남기고 이유를 표시한다.

턴은 반드시 `turn_with_context`로 시작한다. 범위 오류·문맥 한도 오류는 resync나
프롬프트 전에 TurnFailure::Context로 게시한다. 그 뒤의 준비 실패는 원래 TurnReport의
preparation이며 prompt/collection 부재를 유지한다. 자동 재시도하지 않는다.
`draft(TurnId)`는 사용자 글과 캡처한 첨부를 결과와 함께 읽는 표면이다.

### 17.4 원문 사건·권한·취소

`snapshot().events`는 수신 순서의 `RecordedEvent { turn, event: Arc<acp::Event> }`다.
알 수 없는 알림, 도구 kind/status, 콘텐츠의 diff, 권한 선택지 name/kind, 쓰기 실패와
원래 JSON을 보존한다. 도구 diff는 "에이전트 보고"다. Studio의 Proposal과 구분한다.
`usage`는 최근 usage_update 사건 또는 None("제공 안 됨")이다. 숫자를 채우지 않는다.

`active.pending_permissions`는 기다리는 원래 Permission이다. 결정은 그 active의
TurnId와 token을 함께 `decide`에 준다. 다른 턴·이미 결정한 요청에는 보내지 않는다.
Select는 allow_once/reject_once뿐이다. 항상·미지 선택지는 이유 있는 OptionNotSelectable이며
전송하지 않는다. Reject의 reject_once 부재에 따른 취소도 원래 DecisionResult로 남는다.
`active.decisions`와 완료 턴의 controls에 결정 쓰기 결과가 남는다.
늦게 도착한 결정 결과도 요청한 TurnId의 controls에 남긴다. 닫기로 턴을 중단하면
`closed_turn`에 남은 제어 결과를 보관한다. 이때 응답이나 수집 결과를 만들어 내지 않는다.

cancel은 턴당 한 번이다. `CancelState::Sending`은 큐 전송이며,
`Written(Ok(cancellation))`의 notification.is_ok()일 때만 "취소 요청됨"이다.
권한별 cancelled 쓰기도 같은 Cancellation에 있다. 완료 턴의
`cancellation_confirmed()`가 참일 때 "취소됨"으로 표시한다. 응답 없이 끊긴 턴의
TurnReport.cancelled만으로 취소 완료라고 표시하지 않는다. 원래 prompt 오류의
NoResponse와 cleanup은 회수 증거이며, 다음 send는 ConversationUnavailable이다.
종료 이유의 원문·Unknown을 TC 성공이나 편집 완료로 바꾸지 않는다.

ST-3 한도: 첨부는 턴당 8개, 원문 사건은 최근 128개, 완료 턴과 그 제안은 최근 8개,
턴의 결정 결과는 최근 128개다. 각각 AttachmentLimit 거절, dropped_events,
dropped_turns, controls.dropped_decisions로 드러난다. 사건 한도는 개수이며 개별 바이트
상한은 hbs_rpc의 메시지 상한, 제안 파일 상한은 hbs_agent의 1 MiB다. 이 숫자는 Studio의
메모리 정책이며 에이전트 수용량이나 hilbench TC 제한이 아니다. 대기 글은 하나다.

### 17.5 제안·기존 반영 길

완료 턴은 원래 TurnReport와 controls, 읽기용 Arc<Proposal> 목록을 보관한다.
원래 collection의 문서별 Unchanged/Proposal/Missing/Unreadable/InvalidUtf8/TooLarge,
수집 전체 실패, extras 묶음과 원본 목록의 오류·truncated를 모두 함께 읽는다.
AttachmentId는 해당 턴의 캡처한 열린 문서 엔터티에만 대응한다. 경로가 같은 새 문서를
찾아 다시 붙이지 않는다. 제안은 다음 턴에서도 남으며 `forget_turn`으로 지울 수 있다.
완료 턴 상한에 밀린 개수는 dropped_turns다. 닫은 대화의 제안도 한도 안에서 남는다.

`proposal_availability(turn, attachment, cx)`는 Current/Stale/DocumentClosed다.
현재 문서의 전체 stamp와 `Proposal::freshness(current_revision)`를 함께 확인한다.
재읽기로 Editor가 바뀌어 같은 revision 숫자가 나와도 Stale이다. 문서가 프로젝트에서
닫혔거나 프로젝트가 교체됐으면 다른 소유자가 엔터티를 들고 있어도 DocumentClosed다.

사용자가 고른 변경 구간 번호만 `apply(turn, attachment, selected, cx)`로 넘긴다.
서비스는 기존 `DocumentCommand::ApplyProposal { base, proposal, selected }`를 한 번
보내고 원래 OperationReceipt 또는 ServiceError를 ApplyResult에 보존한다.
Stale, Unconfirmed, Diff 거절을 보정하거나 직접 Editor에 적용하지 않는다.
같은 반영의 선택 구간은 한 이력 단계이며 undo 한 번으로 돌아간다. 호출자가 반환 Task를
버려도 제출된 문서 명령은 취소되지 않는다. `last_apply()`로 결과를 관찰할 수 있다.
취소한 턴의 제안도 사용자가 고른 경우에만 이 길로 반영한다. 자동 수락은 없다.

### 17.6 주입·시험·가정 금지

`Workspace::conversation_with_backend`와 ConversationBackend/BackendOpen/BackendCommand/
Updates는 프로세스 없는 소비자 시험용 표면이다. 제품은 conversation을 쓴다.
Updates는 worker에서만 호출하며, fixture도 결정·사건·결과를 명시적으로 공급한다.
공유 fixture는 `crates/hbs_project/fixtures/conversation.rs`, 단위 시험은
`src/conversation/tests.rs`, 공개 표면 계약 시험은 `tests/conversation.rs`다.
자식 시험은 hbs_agent의 peer 대본과 T040·T056 감독을 재사용하며 동시 peer는 하나다.
실제 Local AppData·벤더 에이전트·지식 서버·hilbench·장비·화면·sleep을 쓰지 않는다.

호출자가 가정하면 안 되는 것: 확인 enum이 실제 사용자 확인을 증명함, 격리 옵션이나
cwd가 샌드박스임, 서버가 스냅샷을 실제로 읽었음, KB 본문이 모두 있음, 턴 응답 뒤 파일이
더 바뀌지 않음, 범위 밖 파일 변경이 차단됨, 도구 diff가 반영할 제안임, 취소 요청이 응답임,
원문 사건 한도가 무제한임, 백엔드 Drop이나 서비스 해제가 정리 완료임. 실제 화면의
확인 동선·외관·키 입력·창 닫기 조립은 후속 UI 작업과 사용자 확인 대상이다.

### 17.7 설정에서 실행 요청으로 (T097 추가 제안)

`conversation::launch::LaunchService::new(settings, locations, cx)`를 SettingsService와
함께 보관한다. `statuses()`는 Claude/Codex/Copilot 순서의 AgentStatus 세 개다.
각 값에는 agent, settings_revision, Checking/Ready(LaunchDetails)/Unavailable이 있다.
생성 및 설정 게시 때마다 백그라운드에서 다시 계산하고 엔터티 알림을 보낸다.
이전 revision의 결과는 게시하지 않는다. 타이머·폴링은 없다. 선택기 다시 열기에는
`refresh(cx)`로 전용 폴더만 재관찰할 수 있다. 설정 경로의 관찰은 기존 Reload/Set
계약 그대로이며 Ready는 실행·인증·호환 검증이 아닌 요청 준비 가능 상태다.

`prepare(agent, knowledge_executable, cx)`는 현재 SettingsService의 게시 snapshot을
새로 읽고 백그라운드 Task<Result<PreparedLaunch, Unavailable>>를 반환한다.
선택기에 보였던 캐시를 쓰지 않는다. 설정 파일의 임의 재읽기나 경로 탐색은 하지 않는다.
Task를 기다려 얻은 request가 기존 LaunchRequest이며 details와 settings_revision을
함께 준다. 이 단계는 프로세스를 띄우거나 확인을 대신하지 않는다. 준비된 요청으로
기존 17.1절의 확인을 받고 open에 넘긴다. 확인 뒤 임의로 설정을 다시 바꿔 끼우지 않는다.

Claude 단일 경로 상태와 Codex의 기존 codex_availability() 판정을 소비한다.
Unavailable::Input의 Paths에는 실패한 모든 SettingKey, 원래 PathState와 ItemState가
있다. Invalid의 원문과 이유도 유지한다. Local AppData 실패는 Location, 폴더 오류는
Unavailable::Home의 원래 WorkspaceError(경로·종류·OS 원인)다. Copilot은 설정 5가
있어도 Undetermined(HC-244)이며 실행 요청이 없다. 이름별 규칙은 접점 9의 13절뿐이다.

Codex 전용 폴더는 `local_app_data/hbstudio/codex-home`이다. statuses/refresh는
만들지 않고 prepare만 없으면 만든다. 기존 내용은 읽거나 지우지 않는다. 대화의
conversations 폴더 밖이므로 close와 열기 실패의 정리 대상에도 넣지 않는다.
폴더가 아닌 항목·reparse point·부모/생성 IO 실패는 원인 있는 사용 불가다.
검사 시점 뒤 외부 교체까지 막는 지속 잠금이나 격리 보장은 없다.

PreparedLaunch.details는 HC 근거·판·출처, Claude CLI 선택 규칙, LoginContext를 준다.
verification()은 항상 "연동 미검증"이다. LoginContext의 dedicated_home은 Codex의
위치이고 separate_login은 "그 폴더로 따로 로그인해야 한다"는 표시 자료다.
로그인 명령·경로 안내 문구는 정하지 않는다. 열기 전에 인증 상태를 추정하지 않는다.
UI는 details를 보관하고 OpenFailure::login_requirement(&details)를 호출한다.
인증 필요인 열기 오류에만 Some(LoginContext)이며 "벤더 CLI에서 로그인 필요"로
표시할 수 있다. 원래 오류/cleanup은 그대로다. 첫 턴 등 일반 오류는 이 길에 넣지 않는다.

소비자 예·계약 시험은 `crates/hbs_project/tests/agent_launch.rs`다. 기존 T093 fixture와
T040/T056 감독을 쓰며 `examples/agent_launch_peer.rs`는 개발 전용 네이티브 대역이다.
Cargo test가 빌드한 exe를 시험의 target 하위에 복사해 argv 수정 없이 실행한다.
가짜 계획 파일은 exe 옆에 두며 실제 에이전트·환경·로그인 파일을 읽지 않는다.

### 17.8 화면용 타입·턴 기록·메모리 대본 (T109 추가 제안)

T113 사람용 문구: `OpenFailure`, `LocationError`, `TurnFailure`, `launch::InputProblem`의 Display, `launch::unavailable_description`, `close_summary`, `CancelState::description`, `DecisionReceipt::description`, `permission_summary`는 원래 오류 문구와 부재·미회수 상태를 보존하며 동작을 바꾸지 않는다. T118: `Rejection`의 Display는 모든 갈래를 사람 문구로 설명하며 Knowledge는 상태 설명과 failure.description을 쓴다. `TurnFailure::description`, `prompt_error_description`, `turn_start_description`, `scope_item_description`, `workspace_error_description`, `resync_error_description`, `acp_error_description`는 화면용 설명이다. 원래 TurnFailure와 IO 타입의 Display·스냅샷 값·동작은 그대로이며 경로·번호·원인·응답 원문을 보존한다. 뷰는 이 함수로 턴 실패·문서별 준비·수집·턴 응답 오류를 표시하고 rpc 오류를 직접 분기하지 않는다.

기존 메서드·원문 사건·권한·취소·닫기 계약은 그대로이며 표시 자료를 더한다.
뷰는 `hbs_project::conversation`만으로 IO 계층 타입을 이름 부를 수 있다.
이름 충돌을 피하고 기존 enum의 정체성을 유지하려고 acp, agent(원래 대화 모듈),
launch_line, rpc를 모듈로 다시 내보낸다. wrapper나 새 권한 토큰은 없다.
따라서 acp::LaunchConfirmation/PermissionToken/Decision/Event/Resolution/StopReason,
agent::TurnReport/CloseReport/OpenError/Step, rpc::Message/RawValue/EndReason 등을
그 이름으로 읽는다. launch의 Agent/LaunchDetails/LoginContext는 기존 경로도 유지한다.

직접 다시 내보내는 이름: Attachment, AttachmentId, AttachmentScope, PromptScope,
ScopeItem, PromptError, Proposal, ApplyError, ProposalFreshness(원래 Freshness),
UnknownMarker, UnknownReason, IoFailure, WorkspaceError, WorkspaceErrorKind,
CleanupError, Collection, CollectedDocument, DocumentResult, EntryKind, ExtraEntry,
ExtraListing, Resync, ResyncError, ResyncErrorKind, ResyncedDocument, RetiredAttachment.
열기 오류의 내부 갈래도 읽도록 SnapshotError, SnapshotErrorKind, LaunchArgsError를
원래 지식 통로 타입 그대로 다시 내보낸다.

`snapshot().display: ConversationDisplay`의 turns는 TurnId별 Arc<Transcript>이고,
outside_turn은 활성 턴이 없는 때의 사건이다. items는 수신 순서의 Arc<TranscriptItem>
목록이며 각 id는 그 기록 안에서 안정적이다. 0은 잘림 안내다.

| TranscriptContent | 준비된 표시 값 |
|---|---|
| User | 보낸 Draft 글의 TextPages와 캡처한 AttachmentInfo 목록(이름·범위·stamp). 전송 원문·첨부를 수정하지 않음 |
| Text | Speaker, 선택적 message_id, UTF-8 TextPages, 최근 조각의 DisplayEvent 원문 |
| Content | 비텍스트 콘텐츠의 종류·원문과 Speaker/message_id |
| Tool | toolCallId로 묶은 카드. title/kind/status/content/locations는 각각 Reported { value, source }이며 없으면 None |
| Plan | 마지막 plan 전체 목록과 원문. 처음 나타난 자리에 교체 |
| Notice | 심각도·제목·설명과 원문. 발생마다 별도 항목 |
| Raw | 미지 갈래, 해석하지 않는 알려진 갈래, 형태 오류, 그 밖의 사건 원문·타입 |
| Result | 원래 TurnReport 또는 TurnFailure, 선택적 취소 상태, 기존 cancellation_confirmed 판정. 제어 기록이 없으면 cancellation=None. 닫기로 중단하면 report=None, closed=true |
| Truncated | 앞부분 잘림. 밀린 항목 수·계산상 payload 바이트·권한 기록 수 |

연속된 같은 Speaker와 같은 message_id(둘 다 None인 경우 포함)의 텍스트만 이어 붙인다.
ID·화자 변경이나 다른 사건은 메시지 경계다. user_message_chunk는 에이전트가 보고한
사용자 글이며 Studio가 보낸 User 항목과 구분한다. 도구는 같은 ID의 갱신에서 제공한
필드만 바꾼다. 앞 값의 source도 유지하므로 필드가 어느 보고에서 왔는지 읽을 수 있다.
권한은 같은 도구 카드의 permissions 안에 원래 Permission·Resolution·DecisionReceipt·
취소 응답을 함께 둔다. 카드가 먼저 없으면 그 자리에 만든다. 과거 AwaitingDecision은
당시 사건이며 현재 조작 가능 여부는 기존 active.pending_permissions로 결정한다.
도구 diff는 에이전트 보고이며 Proposal이 아니다.

display.usage는 가장 최근 usage_update의 DisplayEvent다. Usage의 숫자를 읽고,
None은 제공 안 됨, Malformed는 원래 경로·원문과 형태 오류로 보인다. 잘못된 새 보고를
이전 정상 숫자로 대체하지 않는다. 기존 snapshot.usage 원문도 그대로 남는다.

ST-3: 턴별·턴 밖 각각 데이터 항목 256개, payload 계산량 2 MiB다. TextPages는 최대
4096바이트 UTF-8 페이지로 준비되어 화면은 페이지를 순서대로 그린다. 같은 메시지의
과거 페이지를 매 조각마다 하나의 String으로 합치지 않는다. 계산량은 텍스트 바이트,
ID, 첨부 이름·선택 목록, 보관한 원문 메시지 길이다. 카드의 각 필드 source는 각각
계산하므로 같은 원문을 공유하면 보수적으로 중복 계산한다. 전송 사건은 256 KiB로
계산한다. 원문 해석 객체·할당 오버헤드를 포함한 실제 힙 사용량의 정확한 수치는 아니다.
Result는 기존 report/controls의 Arc를 공유하여 이 별도 payload 계산에서는 제외한다.
카드별 권한 이력은 최근 8개다. 바뀐 필드의 이전 원문은 기존 events의 한도를 따른다.

한도를 넘으면 오래된 항목부터 제거하고, 앞의 텍스트만으로 바이트를 줄일 수 있으면
UTF-8 경계에서 앞부분을 자른다. 잘림은 items 맨 앞 Truncated 하나로 누적하며 한도에서
별도 1칸이다. 권한 이력이 밀린 경우도 같은 안내의 permissions/bytes에 표시한다.
완료 기록은 기존 최근 8개 완료 턴과 함께 밀리고 forget_turn으로 함께 사라진다.
닫기로 중단한 턴은 closed_turn과 함께 남으며 새 대화에서 제거한다.
이 한도는 Studio의 메모리 정책이며 에이전트의 문맥 한도나 영구 대화 보관이 아니다.

해석·합치기·한도 처리는 Updates를 부르는 백그라운드에서 수행한다. sampler는 준비된
Arc를 게시하고 foreground는 교체·알림만 한다. 각 사건은 한 번 처리하며 이전 사건
목록을 재생하지 않는다. 변경된 항목의 작은 Arc 목록과 최대 4096바이트 꼬리 페이지만
복사한다. 도구/plan 탐색은 고정 항목 상한 안이다. 원문 128개 한도와 dropped_events는
변하지 않아 128조각보다 긴 글도 표시 기록의 한도에 이르기 전에는 앞부분이 남는다.

소비 순서: 서비스 관찰 → display의 턴/항목과 기존 stage/active/turns 읽기 → 사용자가
선택한 기존 send/decide/cancel/close 호출. Result의 종료 이유를 TC 성공으로 해석하거나
cancel 쓰기를 취소 완료로 해석하지 않는다. 아직 화면·키 입력·IME·조립을 검증하지 않았다.

공유 fixture는 `crates/hbs_project/fixtures/conversation_display.rs`(Scene, UPDATES),
시험은 `tests/conversation_display.rs`다. ScriptBackend::new(OpeningScript)의 JSON
초기화/세션 응답과 ScriptControl::push(Event/Finish/Disconnect)로 장면을 만든다.
일회 backend이며 다시 열기는 새 backend/service를 만든다. 이벤트는 실제 ACP와 같은
wire 해석기를 지나므로 fixture가 해석된 콘텐츠를 지어내지 않는다. 사건·권한 선택지,
인증 필요, 다섯 정지 사유·미지 값, 취소 요청/완료, 끊김, 닫기 장면이 있다.
프로세스·로그인·실제 Local AppData는 사용하지 않고 Harness의 target 아래 자리만 쓴다.
모의 전송 성공은 실제 전송·에이전트·MCP 상속 차단의 증거가 아니다. ScriptBackend는
제품 권한 정책을 검증하는 대역도 아니다. 기존 backend 주입·설치본 시험의 뜻은 유지한다.

## 18. RESULT·검사 오류의 실행 당시 행 연결 (T098 r2 추가 제안)

`hbs_project::rowlink`는 호출자가 준 RESULT와 검사 응답을 별도로 보관한 실행·검사
당시 CSV 바이트의 행에 잇는다. 파일 취득, 검사 호출·보관 서비스, 화면 이동,
진행/P1 연결, `.hbtc` 원천 위치 연결은 이 표면에 없다. **연동 미검증**이며
`integration_notice()`와 `contracts: Vec<LinkContract>`를 결과와 함께 표시한다.

### 18.1 입력·백그라운드 작업·원문

- `link_results(&BackgroundExecutor, ResultLinkRequest) -> Task<Result<ResultLinks, InvalidContractId>>`
- `link_inspection(&BackgroundExecutor, InspectionLinkRequest) -> Task<InspectionLinks>`

두 진입점은 동기 계산을 하지 않고 실행기에 작업을 보낸다. 요청은 작업이 소유하며,
해석·SHA-256·현재 바이트 비교·조회 색인 준비·행 연결은 모두 그 작업 안에서 끝낸다.
파일·프로세스·네트워크 IO나 에디터 변경은 없다. 결과 게시·수명은 호출자가 맡는다.

RESULT 요청에는 `result_bytes`, 해당 `Arc<RunRecord>`, 선택적인 P4 판정 `availability`,
선택적인 현재 `Arc<Document>`가 있다. 실행 당시 바이트는 `run.source.bytes`다.
그 RESULT가 그 실행의 것이라는 것은 호출자의 주장일 뿐이며 `association_notice()`로
명시한다(HC-122·177). 원본 RESULT 전체, T092의 줄·셀·문제·형태 오류·한계를 `file`에
보존한다. `links`는 `file.parts`와 같은 길이·순서다. BOM/Undecoded는 None이고,
각 Line은 연결 결과 또는 잇지 않은 이유가 있다. 이것은 원본 TC의 행 순서 대응이 아니다.
`Err(InvalidContractId)`는 T092의 고정 근거 ID 정의 오류이며 파일의 형태 오류는
`file.shape_errors`에 있다.

검사 요청에는 요청 당시 저장 바이트 `saved_bytes`, 원래 `InspectResponse`, 선택적인
동일 실행 파일의 `availability`와 현재 문서가 있다. 원래 응답은 `original`에 남고,
새 P4 판정을 적용한 `outcome`을 사용한다. `status=Read`이면 `links`는 errors와 같은
길이·순서다. 문자열 오류는 TextDiagnostic이다. 응답 거절·형태 오류면 ResponseFailed,
전송 실패처럼 응답이 없으면 ResponseMissing이고 links는 비어 있다. 원래 오류와
원문은 outcome/original에 남는다. 빈 목록은 통과나 오류 없음으로 승격하지 않는다.

### 18.2 입력 전체에서 한 가지 연결 경로

RESULT는 Results, 검사는 Inspect의 판정으로 `LinkRoute`를 한 번 정한다.
capabilities가 없으면 Lookup(CapabilitiesNotProvided), 그곳을 알리지 않으면
Lookup(Reported(원래 SourceLocatorUnavailable))다. 잘못된 capability의 원문도
availability에 남는다. 응답에 같은 이름의 키가 보인다는 이유로 P4를 켜지 않는다.
RESULT의 기대 헤더는 같은 판정의 `ResultHeader::from_availability`를 쓴다.

Lookup 경로는 접점 1 §12의 색인을 한 번 만든 뒤 원래 tc·sequence·command를 그대로
넘긴다. 결과는 `RowLink::Lookup(IndexedLookup)`이며 정확/모호/슬롯까지/없음과
LookupError의 부분 관찰·미확정 사유를 유지한다. 검사 TC#나 Sequence가 없으면
LocationMissing이다. 기존 line은 쓰지 않고 빈 문자열·0으로 채우지 않는다(HC-166).
이 경로에는 `route.limitation()`의 “hilbench가 같은 바이트를 읽었는지 확인할 수 없다
(P4 없음)”를 함께 표시한다.

P4 경로에서는 입력 바이트 전체의 SHA-256을 sha2 =0.10.9로 한 번 계산하여
`source.local_sha256`에 소문자 16진수로 둔다. BOM·CRLF를 포함해 바이트를 바꾸지 않는다.
RESULT의 받은 해시는 run.summary_evidence.response를 접점 10의 Message로 읽고,
run.snapshot과 같은 availability로 read_summary한 결과에서만 얻는다. 원래 요약
응답·실행 기록은 run에, 다시 읽은 outcome/source/contracts는 summary에 보존한다.
검사는 read_inspection의 source에서 얻는다. 이들 응답의 필드 문법을 모델에서
재구현하지 않는다.

| 상태/행 조건 | 결과 |
|---|---|
| 해시 같음 + 유효 SourceLine + Data 행 | SourceLine { row, different, unavailable }: 줄 번호로 정확 |
| 해시 다름 | HashMismatch: 실행된 바이트가 보관한 바이트와 다름 |
| 해시 필드 없음 | HashMissing(NotProvided) |
| 요약 아직 없음/이전 시도/대기 | HashMissing(SummaryAbsent), 원래 ResultState 보존 |
| 요약 기능 사용 불가 | HashMissing(SummaryUnavailable), 원래 이유 보존 |
| 요약 원문 없음/조회 job 없음 | SummaryResponseMissing / SummaryJobMissing |
| 요약 JSON-RPC 해석 실패/요약 응답 실패 | SummaryInvalidMessage / SummaryFailed, 원문과 해석 오류 보존 |
| 줄 번호 없음/RESULT의 잘못된 SourceLine 셀 | SourceLineMissing / InvalidSourceLine |
| 줄 번호 범위 밖(기계 정수 한도 초과 포함) | SourceLineOutOfRange; 원래 숫자 글자 보존 |
| 헤더·주석·빈 줄·미확정 구역 | SourceLineNotData(원래 LineKind/미확정 사유) |
| 보관한 CSV가 비 UTF-8 | InvalidSource(원래 ParseError), bytes 보존 |

어느 P4 실패에서도 조회 색인을 만들거나 Lookup으로 대신하지 않는다. Data 행의
TC#·Sequence·명령의 인용을 푼 글자가 보고한 글자와 다르면 different에 해당 Column을
둔다. source의 셀을 읽을 수 없으면 unavailable이며 일치로 간주하지 않는다. 검사에서
제공하지 않은 필드는 비교하지 않는다. 양쪽 원문은 file 또는 original/outcome과
source.row(row).raw에 있고, 어느 쪽도 수정하지 않는다. 명령 대소문자 동등성으로
이 글자 어긋남을 지우지 않는다. 줄 번호 연결 자체는 계속 정확이다.

RESULT Header/Broken/Unbound/NonRow와 형태 오류 파일은 연결하지 않는다. T092의
원래 문제·형태 오류와 원문을 함께 읽어야 한다. RESULT의 Result·Details·ReasonCode는
해석하지 않는다. 해시가 같다는 것은 hilbench가 그렇게 알렸다는 의미이며 실제 실행
검증·HW PASS로 올리지 않는다(HC-236·240).

### 18.3 보관본 행과 현재 문서의 행

`LinkSource`는 독립 해석한 Document와 원래 bytes를 소유한다. 반환 RowId는 그
Document 안에서만 사용한다. `source.row(id)`는 물리 줄 번호·줄 원문(줄바꿈 포함)과
선택적인 current_row를 준다. LookupError::Incomplete의 관찰·미확정 RowId도 같은
문서로 조회하며 완전한 답으로 표시하지 않는다.

현재 문서가 주어지고 bytes가 완전히 같을 때만 SameBytes이고, 같은 물리 줄의
현재 문서 RowId를 제공한다. 서로 다른 파싱/편집 세션의 ID를 비교하지 않는다.
한 바이트라도 다르면 DifferentBytes이며 “지금 문서와 다름: 실행 당시 행만”이다.
주지 않았으면 NotProvided이며 현재 행은 없다. 현재 문서 Arc를 함께 보관하므로
current_row는 요청 때 제공한 그 스냅샷의 ID다. 뒤의 편집에 자동 추적하거나 현재
선택을 옮기지 않는다. 이 바이트 동등성은 기존 revision freshness 판정을 바꾸지 않는다.

### 18.4 비용·근거·소비자 fixture

해석·해시·현재 비교는 바이트 크기에 선형이다. Lookup은 원본 색인 한 번과 참조별
기대 선형 조회를 사용한다(접점 1 §12). 후보·미확정 목록을 공유하고 원문 행도
source에서 대여하므로 준비 과정에서 원본 N행×결과 M행 복사·순회를 하지 않는다.
화면이 모든 후보를 열거하거나 materialize하는 비용은 그 출력량에 별도로 비례한다.
P4의 물리 줄 접근은 배열 조회이며 번호를 줄 수보다 큰 값으로 잘라 맞추지 않는다.
TC#·Sequence·명령의 비교값도 원본 준비 때 한 번 읽어 공유한다. 열 수가 깨진 원본
행을 여러 결과가 가리켜도 매번 그 행의 전체 셀 목록을 다시 훑지 않는다.

contracts는 HC-123, 원본 읽기 근거, 해당 P4 read의 contracts, T092의 evidence,
Lookup 경로의 ROW_LOOKUP_ASSUMPTIONS를 모은다. 중복 HC ID는 하나로 두며 P4의
ProposedUnverified 상태를 지우지 않는다. Confirmed 값은 없다.

소비자 바이트 fixture는 `crates/hbs_project/fixtures/rowlink.rs`다. 같은 슬롯의 반복
명령, 원본 해시, 9열 RESULT, P4 RESULT와 capability가 있다. 입력은 모두 가짜다.
`src/rowlink/tests.rs`는 공개 백그라운드 진입점, 연결 갈래·원문·근거·현재 ID를
검증한다. SHA-256은 NIST의 공개 abc 벡터로 먼저 확인하고, 고정 TC 및 BOM/CRLF
바이트의 기대 해시는 제품 구현과 별개인 .NET SHA256으로 계산했다. 실제 hilbench,
장비, 네트워크, sleep과 창은 이 시험에 없다.

호출자는 RESULT의 수·순서가 실행 입력과 같음, 파일의 실행 귀속이 확인됨,
capability의 실행 파일 동일성을 모델이 검증함, 해시 일치가 실제 연동 완료임,
여러 줄 셀·Batch/include/FUNC의 식별 의미가 확정됨을 가정하면 안 된다.

## 19. 저장된 파일의 hilbench 검사 서비스 (T099 r2 추가 제안)

`hbs_project::inspection`은 저장 파일 하나의 제한된 정적 검사를 요청하고, 요청
당시 revision과 관찰한 바이트에 결과를 묶어 보관한다. Studio 검사인
`DerivedModel`은 그대로다. 두 진단 목록을 합치거나 같은 행의 진단을 병합하지
않는다. 검사 진단의 `source()`는 항상 `hilbench 검사(inspect)`다(문서 02 §5·§6,
문서 04 §3). 실제 hilbench 연동은 **미검증**이다.

### 19.1 소유권과 호출 순서

21절의 연결 서비스를 쓰면 아래 3번의 지식 전달을 그 서비스가 맡는다.

1. 기존 프로젝트의 `RunService` 엔터티에서 `inspections(cx)`를 부른다. 같은 실행
   서비스에서는 항상 같은 `Entity<InspectionService>`를 반환한다. 이 생성은
   연결·저장·검사를 하지 않는다. 검사는 `RunModel`이 소유한 기존 세션을 사용한다.
2. `track(InspectionDocument::Csv(open_document), cx)` 또는
   `track(InspectionDocument::Authoring(open_authoring), cx)`로 문서를 등록하고
   반환한 `DocumentId`를 보관한다. 같은 문서의 반복 등록은 같은 자리를 쓴다.
3. 지식 공급의 현재 `LoadedKnowledge`를 `set_knowledge(Some(loaded), cx)`로 전달한다.
   지식이 없어지면 None을 전달한다. 검사 서비스가 지식을 다시 조회하지 않는다.
4. 엔터티를 관찰하고 `state(&id)`의 준비된 값을 읽는다. 문서 변경과 실행 서비스
   통지 때 사전 판정을 갱신한다. 외부 파일 변경을 새로 확인하거나 주입 상대의
   상태를 바꾼 때는 `refresh(&id, cx)`를 명시적으로 부른다. 폴링은 없다.
5. 사용자 검사 동작은 `request(&id, cx)`다. 같은 문서에 요청이 진행 중이면 즉시
   `InProgress`, 등록되지 않았으면 `NotTracked`로 거절한다. 요청을 줄 세우지 않는다.
   다른 사전 조건은 송신 직전 백그라운드에서 다시 확인하며, 거절은 상태에 게시한다.
6. 닫힌 문서는 `untrack(&id, cx)`로 해제한다. 등록은 문서 엔터티를 보관한다.
   결과는 메모리에만 있고 서비스/앱을 다시 열면 없다. 원격 취소·재전송은 없다.

저장과 검사는 **두 명시적 동작**이다. 화면의 “저장 후 검사”는 기존 문서의
`DocumentCommand::Save`(형식 문서도 같은 명령)를 제출하고 성공 receipt를 확인한
후, 현재 게시 상태를 대상으로 `request`를 부른다. 저장 실패·충돌이면 검사를
요청하지 않는다. 저장 중 추가 편집이 남아 있으면 검사가 다시 미저장으로 막힌다.
검사 서비스는 저장을 호출하지 않는다(I9).

### 19.2 조건과 원래 이유

`InspectionAvailability`는 Checking / Available / Unavailable다. Checking은
사전 판정이 아직 준비되지 않았다는 뜻이다. `InspectionUnavailable`은 다음과 같다.

| 갈래 | 의미 |
|---|---|
| Connection(ConnectionSnapshot) | 연결 없음·끊김·driver 해제 등 현재 연결 상태와 사건 그대로 |
| Client(Unavailable) | 접점 7의 검사 도구/경로 사유, 요청 경로, 도구 목록 전체와 contracts 그대로 |
| Source(RunError) | 기존 저장본·바깥 변경·형식 조건의 원래 오류 그대로 |
| InProgress | 그 문서의 요청이 보내기 준비 또는 응답 처리 중. 중복 요청은 보내지 않음 |
| NotTracked | 등록하지 않은 문서 정체성 |
| ServiceClosed | 실행 서비스 소유자가 해제되어 조작을 전달/완료할 수 없음 |

CSV는 기존 `start_availability`와 같은 내부 `saved_document_bytes`를 사용한다.
관찰했던 저장 바이트와 문서가 다르면 UnsavedChanges(“저장하지 않은 편집 있음:
저장 후 검사”), 디스크가 바뀌었으면 ExternalChange(원래 Detection)다. 형식 문서는
실행과 같은 `authoring_inputs`를 사용한다. dirty는 UnsavedSource, 계획 오류는
NoPlan, Matches가 아닌 산출물은 Artifact(동일 관찰), 원천 바깥 변경은 SourceChanged다.
그 후 생성 CSV에도 같은 저장본 검사를 한다. 실행 중 job의 존재나 실행 기록 저장소
상태는 검사 차단 조건이 아니다. CLI 검사·다른 도구·Studio 결과로 대신하지 않는다.

접점 7의 `inspect_availability`를 통해 송신 없는 도구·경로 판정을 얻는다.
`request`도 `Session::inspect`가 다시 판정한다. 미리 표시한 Available은 예약이나
이후 송신 성공의 보장이 아니다. 변경 감지는 요청 때 다시 한다.

#### 19.2.1 사람이 읽는 사용 불가 문구 (T114 추가 제안)

`InspectionUnavailable`의 Display는 화면에 바로 쓰는 전체 가용성 문구다.
연결·도구/경로·원천·진행 중·등록 안 됨·서비스 닫힘을 구분하고, 저장하지 않은
편집의 기존 "저장하지 않은 편집 있음: 저장 후 검사"와 바깥 변경의 구분을 유지한다.
내부 enum의 Debug 이름을 문구로 쓰지 않는다. 원래 enum·오류·도구 목록은 그대로다.

`details() -> Vec<String>`은 Connection의 연결 관찰·최근 사건, Client의 요청 경로·
작업공간·근거 계약 ID를 준비한다. 경로가 없으면 "제공 안 됨"이고 Debug 따옴표가 없다.
도구 목록 원문의 페이지·도구 순서와 원문 펼치기는 기존 tool_list를 사용한다.
두 문구 길은 IO 없이 동작하며 화면의 변경 처리에서 준비하고 render에서 호출하지 않는다.
연결 사유의 화면에는 상태 표시줄의 hilbench 항목에서 연결하라는 안내를 별도로 둔다.

### 19.3 보내기·응답 처리와 재연결

백그라운드 `RunModel::inspection_availability(&InspectionTarget)`와
`request_inspection(&InspectionTarget, Option<&LoadedKnowledge>)`를 더했다.
후자는 한 번 보낸 뒤 `PendingInspection`을 반환하므로 모델 borrow가 풀린다.
중복 요청 관리와 보관은 문서별 서비스가 맡는다. 직접 사용하는 호출자도 문서당
하나의 진행 요청을 유지해야 한다.

제품 adapter는 기존 `RunService` 조작 큐에서 **보내기까지만** 한다. 그 뒤
`PendingInspection::complete(&BackgroundExecutor)`는 독립된 Task에서 응답을
해석하고 T098의 `link_inspection`을 호출한다. 서비스가 이 Task와 게시 작업을
보유하므로 화면이 상태를 읽지 않는 동안에도 처리가 계속된다. 검사를 기다리는
동안 job 조회·취소·다른 조작이 가능하며, 반대로 실행 조작이 응답을 기다려도
이미 보낸 검사의 응답 처리·결과 게시를 막지 않는다. EventDriver는 기존과 같이
준비·대기·유휴·회수 동안 계속 구동된다.

재연결은 기존처럼 이전 세션을 회수한다. 이미 보낸 검사의 future와 요청 당시
지식 판정은 이전 세션의 것이다. 그 세션의 응답 또는 전송 종료로 완료되며 새
세션으로 재전송하지 않는다. 응답이 없으면 임의 결과나 빈 진단을 만들지 않는다.
서비스를 해제하거나 문서를 untrack하여 대기를 버리는 것도 원격 취소가 아니다.
응답·전송 종료가 오지 않는 상대에 대한 완료 시간은 보장하지 않는다.

### 19.4 결과·현재성·행 연결

문서마다 `InspectionState`에 마지막 `Arc<RevisionBound<InspectionResult>>` 하나와
진행 중 요청 하나가 있다. 새 요청을 보내도 이전 결과는 남고, 새 응답을 처리하면
교체한다. `phase()`는 Idle / InProgress / Result / Unknown이다. Unknown은 원래
MCP의 NoResponse/Transport를 보존한 결과 불명이다. 응답이 온 busy·모르는 code·
isError·형태 오류·MCP 거절을 Unknown으로 합치지 않는다.

`requested`는 제출 당시의 stamp이며 `in_progress`를 함께 읽는다. `freshness`는
현재 문서의 stamp와 마지막 결과를 비교한다. 현재 형식에 생성 계획이 없으면
Stale이다. 편집·undo·재읽기의 stamp 규칙은 10.4절과 같고, 낡아도 결과를 지우지
않는다. 같은 바이트가 됐다는 이유로 revision freshness를 Current로 올리지 않는다.

`InspectionResult.source`에는 요청 때 관찰한 디스크 CSV의 path/bytes가 있다.
형식이면 `authoring`에 원천 path/저장 바이트도 보관한다. 이후 파일 변경으로 이
바이트를 바꾸지 않는다. `input_notice()`는 요청 뒤 hilbench가 읽기 전의 변화는
확인할 수 없다는 점과 메모리 보관 수명을 설명한다. 이 기록은 hilbench가 바로
그 바이트를 읽었다는 증거가 아니다.

`links.original`은 원래 `InspectResponse`(request·outcome·Message·contracts)이고,
`links.outcome`은 T098이 P4 판정을 적용한 결과다. 진단 순서·중복·위치 원문,
Truncated/NotTruncated/Unknown, command_samples 원문을 그대로 제공한다.
`limitation()`은 실패·결과 불명을 포함한 모든 결과에 제한된 검사 범위를 준다.
빈 errors·NotTruncated·ok:true는 실행 가능, build/HW 준비나 PASS가 아니다.

`InspectionLocatorSupport`는 KnowledgeAbsent / ExecutableMismatch { knowledge,
connected } / Assessed(SourceLocatorAvailability)다. 요청 당시 지식의 실행 파일
PathBuf와 연결에 사용한 PathBuf가 같을 때만 capabilities를 판정한다(16.1절과
같은 규칙). 다르거나 없으면 판정 없이 T098의 Lookup 경로로 가고 별도 이유가 남는다.
Assessed가 Inspect를 알리지 않으면 원래 capability 사유가 남는다. P4 읽기는
`SourceLocatorAvailability::read_inspection`을 사용하는 T098에만 맡긴다.

보관한 `result.value.links`는 검사 당시 행만 가리키고 현재 문서 RowId를 갖지 않는다.
현재 행이 필요하면 **현재 문서의 stamp**를 주어 `state.current_links(&stamp)`를
읽는다. 새 편집이나 늦은 관찰 통지가 있어도 stamp가 다르면 None이다. 이 별도
백그라운드 연결은 18절과 같이 바이트가 완전히 같을 때만 current_row를 준다.
다르면 DifferentBytes와 검사 당시 행만 준다. 원천 `.hbtc` 줄로는 연결하지 않는다.
행 연결이 준비 중이거나 현재 계획이 없으면 None이다. UI가 보관한 이전 스냅샷도
반드시 현재 stamp로 확인한다.

### 19.5 비용·주입·시험

파일 읽기·사전 판정·응답 해석·행 연결·큰 결과의 해제는 백그라운드에서 한다.
포그라운드는 Arc 스냅샷 게시와 상태 통지만 한다. 문서의 갱신 중간값은 합치고
최신 입력을 준비하며, 오래된 사전 판정이나 연결 결과는 게시하지 않는다.
사전 판정과 현재 행 연결은 각각 하나의 진행 작업과 교체 가능한 최신 입력을
갖는다. 현재 행 연결은 실행 조작 큐의 응답 대기와도 독립적으로 게시한다.

`InspectionService::with_backend(Arc<dyn InspectionBackend>, cx)`는 프로세스 없는
소비자 시험 자리다. backend의 availability와 request는 백그라운드에서 실행한다.
request는 응답을 기다리지 않고 `PendingInspection`을 반환해야 한다. fixture는
기존 클라이언트의 `InspectRecord::finish`와 손작성 응답을 사용한다. 제품 조립은
`RunService::inspections`를 사용하며 주입 상대를 쓰지 않는다.

소비자 fixture는 `crates/hbs_project/fixtures/inspection.rs`다. 테스트 모듈에서
`hbs_project::inspection::*`와 `hbs_project::knowledge::LoadedKnowledge`를 가져온
뒤 path 모듈로 포함한다. 검사 결과·거절·P4 판정 타입과 주입에 필요한 원래 메시지·
MCP 오류 타입은 모델 접점에서 공개하므로 화면이 IO 크레이트에 직접 의존할 필요가
없다. `tests/inspection_consumer.rs`가 이 가져오기만으로 fixture를 컴파일하고
요청 기록과 응답 원문·순서·중복을 확인한다.

| fixture | 용도 |
|---|---|
| CSV, MIXED | 문자열 중복, TC#/Sequence가 있는 위치, 좌표 없는 위치, 반복 명령 모호 |
| NOT_TRUNCATED, UNKNOWN_TRUNCATION | 잘림 false와 잘림 필드 없음; MIXED는 true |
| BUSY, UNKNOWN_CODE, TOOL_FAILURE, INVALID | envelope·모르는 code·isError·형태 오류의 원문 |
| RPC_REJECTED, Replies::reject | MCP 거절의 원래 Message; 결과 불명과 구분 |
| LOCATED, CAPABILITIES | 고정 CSV 해시와 Inspect의 P4 제안 |
| AUTHORING, AUTHORING_CSV | 형식 원천과 생성 CSV의 저장본 |
| Injected, Replies | 요청을 메모리에 기록하고 respond로 응답/close로 NoResponse를 주입 |

`src/run/tests/inspection_tests.rs`는 이 주입 자리에서 상태를 생성하고 문서 편집으로
낡음을 만든다. 같은 시험 파일의 실행 모델 상대는 연결 수, 요청 수, job 종료 중
검사 대기, job 대기 중 검사 게시, 재연결, 저장/형식 조건과 P4 실행 파일 비교를
확인한다. 실제 hilbench·장비·네트워크·sleep·창은 사용하지 않는다. 클라이언트의
사전 판정 검증은 접점 7 §17에 있다.

## 20. 실행별 결과 단계와 사용자 선택 RESULT (T101 추가 제안)

`hbs_project::results`는 실행 기록과 사용자가 고른 RESULT 하나를 문서 05 §5
L68~L73의 순서로 제공한다. 모든 `RunResult::notice()`는 **MCP mock 결과(실장비
결과 아님)**이다(RUN-4, 문서 05 §4). `run`은 게시 당시 `Arc<RunRecord>`이고,
`input()`은 실제로 보관한 `MockRun` 그대로다. 실행 성공·준비 실패·TC 실패·미실행
등의 종합 판정 타입은 없다. `run.contracts()`와 각 원래 응답의 근거는 계속
**연동 미검증**이다. 저장 형식, hilbench 요청과 취소 규칙은 바뀌지 않는다.

### 20.1 읽기·관찰·요청 표면

`RunSnapshot.results`는 `records`와 같은 순서의 `Vec<Arc<RunResult>>`다.
`RunSnapshot::result(RunId)` 및 `RunService::result(RunId)`는 준비된 값을 빌린다.
화면은 기존 `RunService` 엔터티를 관찰한다. job 조회·요약·취소 기록이 게시되거나
파일 선택이 바뀌면 결과도 함께 갱신된다. `RunObserver::changes`도 같은 변경을
알린다. 별도 타이머·폴링·문서 편집 구독은 없다.

| RunService 표면 | 계약 |
|---|---|
| `select_result(id, absolute_path, current, cx)` | 사용자가 고른 절대 경로 하나를 해당 실행에 연결하고 한 번 읽는다 |
| `reread_result(id, current, cx)` | 현재 선택한 경로를 명시적으로 한 번 다시 읽는다 |
| `relink_result(id, current, cx)` | 보관한 바이트만 다시 잇는다. 디스크를 읽지 않는다 |
| `result(id)` | 실행이 있으면 현재 결과, 없거나 forget 뒤면 None |

세 요청은 `Task<Result<(), ResultRequestError>>`를 반환한다. Ok는 백그라운드 모델에
완료를 반영했다는 뜻이다. 엔터티로의 게시는 별도 통지이므로 화면은 관찰 통지를
받아 준비된 스냅샷을 읽는다.
파일 오류는 결과의 `ReadFailed(FileError)`에 있고 Ok를 파일·TC 성공으로 쓰지 않는다.
요청 오류는 MissingRun / NotChosen / NoReadBytes / Superseded / WrongModel /
ServiceClosed다. 같은 경로를 다시 선택해도 새 요청이다. 나중 요청이 먼저 끝났다면
이전 요청은 Superseded이며 새 선택을 덮지 않는다. forget 뒤 응답은 MissingRun이고
기록을 되살리지 않는다. 호출자가 반환 Task를 놓아도 시작된 선택·게시는 계속된다.

요청 오류의 사람 문구와 준비된 결과 표면은 20.6절을 따른다.

`current: Option<Arc<Document>>`에는 **그 실행 소스 문서가 현재 열려 있으면 그
문서의 요청 시점 스냅샷**을 준다. 없으면 None이다. 다른 열린 문서나 `.hbtc` 원천
문서를 대신 주지 않는다. 이 접점은 열린 문서를 찾거나 파일 대화상자를 만들지 않는다.
현재 행 ID는 이 스냅샷의 것일 뿐, 이후 편집본의 ID가 아니다. 이후 문서로 이동하려면
현재 스냅샷을 주고 명시적으로 다시 잇는다(18.3절).

백그라운드 직접 소비자는 `RunModel::request_result(id, path)` /
`reread_result(id)` / `relink_result(id)`로 `PendingResult`를 얻고,
`complete(&BackgroundExecutor, current).await`의 `ResultReply`를
`finish_result(reply)`로 원래 모델에 게시한다. begin/finish만 모델을 빌리므로
읽기·행 잇기 중에도 job 조회·취소·요약 조작을 할 수 있다. 직접 소비자는 이
완료 작업을 보유하고 끝까지 구동해야 한다. 제품의 `RunService`가 이 수명을 맡는다.

### 20.2 다섯 단계와 앞 단계의 사실

`RunResult::stages()`는 고정 길이 배열을 빌림으로 만든다. IO·해석·할당이 없다.
앞 단계의 미완료는 뒤 단계를 막지 않는다.

| 순서 / StageValue | 상태와 원문 |
|---|---|
| ① Job | `JobFacts`: status 원문, NotProvided/Active/Terminal/Unknown, terminal 조회 관측 여부, 종료 코드 원래 토큰, error 원문, 관찰 상태, 취소 시도·결과·증거 |
| ② Summary | `SummaryStage`: 기존 ResultState 전부, summary_evidence, SummaryDisagreement 그대로. facts()는 유효 SUMMARY에서만 Some |
| ③ Result | None은 고르지 않음. Some(SelectedResult)은 Reading / Read(T092 파일과 T098 연결) / ReadFailed(FileError) / LinkFailed(내부 InvalidContractId) |
| ④ Timing | 항상 `미확인(받는 길 없음)`. 시간 숫자 필드가 없고 HC-216 획득 불가 사유만 있다 |
| ⑤ Evidence | SUMMARY files의 불투명한 이름별 `exists: Option<bool>`와 원문. TRACE/snapshots/BLF 내용은 모두 획득 불가 |

②의 `preceding.job`, ③~⑤의 `preceding.job`과 `preceding.summary`가 앞 단계의
원래 사실을 함께 제공한다. 연결 종료는 기존 별도 `RunService::connection()`에
남는다. 연결이 끊기거나 관찰이 멈췄다는 이유로 job 상태를 terminal·취소로 바꾸지
않는다. terminal 시작 응답과 terminal 조회 관측도 구분한다. 종료 코드의 -0·큰
정수를 보존하며 bench 코드 뜻(HC-111)을 적용하지 않는다(HC-220).

SUMMARY의 `facts`는 HC-224 그대로다. `reported_passed()`의 참·거짓·부재,
`executed_tc_count()`의 Some(0)·양수·None, command_results 원문,
reporting_complete·warnings·files의 값과 부재를 구분한다. command_results로
TC 수를 채우지 않는다(HC-120). `files`의 키와 ContentKind를 대응시키지 않는다.
TRACE 등의 실제 키 이름은 미정이므로 파일 이름별 존재 관찰만 표시한다.

RUN-3의 네 구분에 필요한 사실은 다음 출처에 남는다. 취소는 ①의 원문 status와
취소 기록, 실행 TC 0은 ②의 NoExecutedTestCases, 아직 terminal이 아님은 ①,
RESULT NoRows는 ③의 별도 한계다. TC 실패를 검토하는 run.passed·job status·
RESULT의 Result/ReasonCode/Details도 각각 원문이다. Details의 `Executed=No`는
미실행으로 바꾸지 않는다(문서 05 §6 L89, HC-126·225). 준비 실패의 키는 미정이므로
②의 `facts.data`와 ①의 error 원문만 제공하며, 키를 짐작해 추출하지 않는다.

### 20.3 완전하다고 볼 수 없는 이유

`RunResult.reasons`는 백그라운드에서 준비한 목록이고 각 `ResultReason::source()`가
Integration / Job / Summary / RetrievalContract / UserSelection / Result /
RowLink를 구분한다. 순서는 판정 우선순위가 아니다.

- 항상 IntegrationUnverified 및 HC-216의 여섯 RetrievalUnavailable이 있다.
- 요약이 없거나 불명이면 BeforeSummary·Requested·PreviousAttempt·Unavailable·
  NotFound·Envelope·Failed를 구분한다. 실제 오류와 응답 원문은 SummaryStage에 있다.
- 유효 요약의 SummaryLimitation 전부와 UnavailableContent 전부, 어긋남을 보존한다.
- RESULT의 limitations·shape_errors 전부와 물리 줄 번호를 붙인 각 줄의 problems를
  모은다. 고르지 않음·읽는 중·읽기 실패·내부 연결 오류도 구분한다.
- 고른 파일에는 늘 `사용자가 이 실행의 결과로 고름(연결 미검증)`과
  LocatorExecutableNotRecorded가 있다. 읽었으면 원래 LinkRoute와 그 limitation도 있다.

선택한 파일이 있어도 ResultRows의 “도구로 얻을 수 없음”을 제거하지 않는다. 도구의
계약 한계와 사용자 선택은 서로 다른 출처다. 모든 상태에서 이유 목록은 비지 않으며,
앞으로 빈 목록이 생겨도 PASS 의미는 없다. reporting_complete나 files.exists가
참이어도 부분 증거를 완전한 증거로 올리지 않는다(문서 05 §7 L97~98).

### 20.4 파일·바이트·연결의 수명

읽기는 기존 `observe_file` 한 번이다. 상대 경로는 InvalidPath, 관측한 Missing은
Missing, Other는 NotFile(종류)로 내고 크기 초과·OS 오류는 원래 FileError 그대로다.
16 MiB 한도를 재사용한다. BOM·CRLF·비 UTF-8도 변환 없이 T098에 넘긴다. 선택에는
`path`, 원래 `observation: Option<Arc<DiskSnapshot>>`, `bytes: Option<Arc<[u8]>>`,
상태가 있다. Missing/Other 관찰도 보관하며, observe_file 자체가 실패하면 관찰은
None이다. 비 UTF-8은 읽기 실패가 아니라 T092의 형태 오류와 원본 바이트다.

실행마다 선택은 하나다. 다시 고르면 교체하며 읽기 실패도 새 선택의 실패로 남는다.
파일을 바꾸거나 지워도 명시적 다시 읽기 전까지 앞의 바이트는 유지된다. 경로를
결과 폴더·stem·SUMMARY files·실행 소스에서 만들거나 폴더를 훑지 않는다. 대화상자의
초기 폴더를 그 정보로 추론해서도 안 된다(HC-122·177, FB-4).

행 잇기는 기존 `rowlink::link_results`이며 availability는 항상 None이다. 실행 기록에
실행 파일이 없으므로 capabilities가 동일 실행 파일의 것인지 확인할 수 없다(16.1절).
따라서 `Lookup(CapabilitiesNotProvided)`이고 P4를 응답 키나 현재 연결에서 짐작하지
않는다. 반복 명령은 모호와 후보로 남고, SameBytes일 때만 제공한 현재 문서의 행을
갖는다. T098의 원문·근거·연결 한계를 그대로 유지한다.

job·요약 갱신은 RunResult의 최신 run과 이유를 다시 준비하지만 파일을 읽거나 행을
다시 잇지 않는다. `SelectedResult`와 `ResultLinks`의 Arc를 재사용한다. 따라서
`ResultLinks.run`은 **마지막으로 잇기를 요청했을 당시 기록**이며 최신 job·요약은
`RunResult.run` 또는 단계 표면에서 읽는다. 현재 Lookup 경로는 요약에 의존하지 않는다.

선택·바이트·관찰·연결은 메모리 전용이다. 기록의 codec·저장 형식에는 넣지 않으며,
앱/실행 모델을 다시 열면 고르지 않음이다. `forget`은 모델과 새 게시 목록에서 함께
해제한다. 소비자가 보관한 과거 Arc 스냅샷의 수명까지 강제로 끊지는 않는다.

### 20.5 비용·주입·소비자 fixture

파일 IO·해석·행 잇기·이유 목록 계산은 백그라운드다. 포그라운드는 기존 실행 서비스의
준비된 스냅샷 교체와 통지만 한다. 큰 이전 스냅샷의 해제도 기존 백그라운드 경로를
따른다. 파일 작업은 실행 조작 큐 밖에서 수행하고 begin/finish만 큐에 넣는다.
원본/RESULT 비용은 T098의 선형 해석·조회 규칙을 따르며, 결과 게시 때 이유 수에
비례한 목록을 만든다. 원격 요청이나 파일 감시를 추가하지 않는다.

`prepare_result(&BackgroundExecutor, Arc<RunRecord>, ResultInput, current)`는
프로세스·파일 없이 같은 RunResult를 만드는 공개 소비자 주입 자리다. 입력은
NotChosen / Reading(path) / Bytes { path, bytes } / ReadFailed(FileError) /
Retained(Arc<SelectedResult>)다. Retained는 새 기록에 기존 선택을 연결하고 다시
잇지 않는다. Bytes만 명시적으로 T098을 호출한다. 주입된 바이트에는 실제 디스크
관찰을 만들어 붙이지 않는다(observation=None). 제품 조립은 이 자리를 쓰지 않는다.

소비자 시험에서 `hbs_project::{results::*, run::*, FileError, FileErrorKind}`를
가져온 뒤 `fixtures/results.rs`를 path 모듈로 포함한다. 필요한 클라이언트 사실 타입과
fixture용 ResultMessage는 모델에서 공개하여 UI가 IO 크레이트를 직접 참조하지 않는다.

| 손작성 fixture | 관찰 내용 |
|---|---|
| CANCELLED / ERROR / RUNNING / UNKNOWN | 취소, error terminal과 큰 종료 코드·error 원문, active, 모르는 상태 |
| PASSED_ZERO | passed 참, 실행 TC 0, 별도 command_results, reporting_complete 거짓, warnings, files 있음·없음·모름, cancelled와 SummaryDisagreement |
| FAILED_MISSING / EMPTY | passed 거짓 또는 부재, TC 수·reporting_complete·files·warnings 제공 안 됨 |
| NOT_FOUND / REJECTED / INVALID / summary_unavailable() | 요약을 받지 못한 각 갈래와 ToolAbsent 원인 |
| RESULT / BROKEN / HEADER_ONLY / NON_UTF8 / BOM_CRLF | 반복 명령 모호, 깨진 줄, NoRows, 비 UTF-8, 바이트 보존 |
| read_error(Missing / TooLarge) | 파일 없이 읽기 실패 상태 주입 |

`tests/results_consumer.rs`는 이 표면만으로 단계·출처·부재·오류·모호·현재 ID·보관 선택
갱신을 시험한다. `src/run/tests/results_tests.rs`는 target 아래 임시 파일로 실제 읽기,
선택 교체·다시 읽기·디스크 없는 다시 잇기, 늦은 완료·다른 소유자·forget·재시작,
창 없는 gpui 관찰·요약 갱신을 시험한다. 기존 실행·T098·T099 시험의 의미는 유지한다.

### 20.6 준비된 결과 문구 (T116 추가 제안)

`RunResult.text: Arc<RunResultText>`는 게시 작업의 백그라운드에서 준비된다.
`text.stages()`는 Job → Summary → Result → Timing → Evidence의 빌림 배열이다.
원래 `stages()`, 원래 값과 이유의 내용·순서는 그대로다. 앞 단계는 뒤 단계를 막지
않는다. 이 표면은 종합 판정이 없으며, job/status와 run.passed는 받은 사실이다
(문서 05 §4~§7, HC-120·126·216·220·224·225).

| 빌리는 곳 | 문구와 원문 |
|---|---|
| `text.job` | JobClass, class_text, status, terminal_observed, exit_code, error, observation, cancel, cancel_evidence |
| `text.summary` | status, passed, executed_tc_count, command_results와 TC 수가 아니라는 안내, reporting_complete, warnings_count·warnings, files_notice·files, run_raw·test_cases·data, disagreement, evidence |
| `text.result_status` / `text.result` | 고르지 않음 문구 또는 선택 Arc. 선택에는 path·kind·status·association_notice·file |
| `SelectedResult.text.file` | 부분 목록, 한계, 형태 오류, 인코딩 방침, 파일/연결 계약 ID·상태, 연결 경로·한계, 해시·로컬 해시, 지금 문서 상태 |
| `text.timing` | 미확인(받는 길 없음), TIMING 획득 불가 문구 |
| `text.evidence` | SUMMARY와 같은 files Arc, TRACE/snapshots/BLF 획득 불가 문구 |
| `text.reasons` | 원래 이유와 같은 차례의 ReasonText: source·source_text·description |

`PartText`는 모델이 정의한 Bom / Undecoded / Line이다. LineText에는 물리 줄 번호,
범위, 원문 줄(줄바꿈 포함), 셀 원문과 해석 가능 문구, 문제 목록, 연결 문구와
SourceLine 원래 숫자가 있다. ResultLineDisplay는 Header / Row / Unbound / Broken /
Blank / CommentLike / WhitespaceOnly다. 데이터 아닌 세 종류도 별도로 그릴 수 있다.
원문은 인용을 벗기거나 공백을 다듬지 않는다. 비 UTF-8은 글자로 변환하지 않고
범위·바이트 수를 보이며, 원래 선택의 bytes에 그대로 남는다.

행 이동은 같은 부분 인덱스의 기존 `ResultLinks.links`와 `source.row(id)`를 쓴다.
RowLink·Unlinked와 순수 계층의 IndexedRowLookup/RowId는 가를 수 있다. 문구는
LineText.link를 빌리므로 Unlinked::ResultNonRow 안의 IO 줄 종류를 가를 필요가 없다.
후보 목록은 기존 공유 색인 그대로이고, 문구 준비에서 후보 전체를 복제하지 않는다.

| 사실 갈래 | 준비된 문구(매개 값은 원문) / 근거 |
|---|---|
| JobClass 4개 | 제공 안 됨 / active / terminal / 이 버전이 모르는 값. status는 기존 기록 문구와 같음(22.5절, HC-220) |
| 관찰 4개 | 관찰 멈춤 / 관찰 중 / job을 찾지 못함: code — message / terminal 관측(22.5절) |
| 취소 | 요청 안 함 / 수락: terminal 조회로 끝을 확인 / 거절: code — message / 결과 불명: 다시 보내지 않음. 시도만 있으면 “취소를 시도했으나 결과 없음: 다시 보내지 않음”(HC-222) |
| 요약 상태 8개 | 요청 전 / 응답을 기다리는 중 / 이전 시도: 다시 보내지 않음 / 도구 사용 불가 이유 / 받음: 종합 판정 아님 / 찾지 못함: code — message / 요청 거절: code — message / 결과 불명(22.5절) |
| SUMMARY 값 | 참(true) / 거짓(false) / 제공 안 됨. TC 수 0과 부재, warnings 0과 부재를 구분. files는 있음 / 없음 / 모름과 각 raw(HC-224) |
| SummaryLimitation 10개 | 실행 TC 수 0 / TC 수 제공 안 됨 / run.passed 제공 안 됨 / reporting_complete 거짓 / 제공 안 됨 / 이름별 파일 없음 / 존재 모름 / warnings 있음 / 관측 job 상태 원문 / 해당 내용의 받는 길 없음 |
| SummaryAbsence 7개 | 요약 요청 전 / 응답 대기 / 이전 시도 / 사용 불가 / 찾지 못함 / 요청 거절 / 결과 불명 |
| ReasonSource 7개 | 연동 / Job / Summary / 받는 길의 계약 / 사용자 선택 / Result / 행 잇기 |
| ResultReason 17개 | 연동 미검증 / terminal 조회 관측 없음 / 요약 부재 / 요약 한계 / SUMMARY 내용 한계 / 어긋남(job 상태·passed) / 받는 길 없음 / 사용자 선택 안내 / 고르지 않음 / 읽는 중 / 파일 오류 / 내부 연결 오류 / RESULT 한계 / 형태 오류 / 물리 줄 번호와 줄 문제 / 실행 파일 미기록 안내 / 연결 경로 |
| RESULT 상태 | 고르지 않음 / 읽는 중 / 읽음 / T114 파일 오류(동작·경로·원인) / 내부 연결 오류(InvalidContractId) |
| ResultLimitation 8개 | 입력 행 대응 미확정 / 보고 완전성 미확인 / 데이터 행 없음 / 형태 오류 있음 / 깨진 줄 있음 / 파일 끝까지 닫히지 않은 인용(잘림 미확정) / 데이터 아닌 줄 있음 / CSV 읽기 규칙 연동 미검증 |
| 형태/줄 문제 | UTF-8 오류 위치·길이 또는 끝의 끊긴 바이트 / 머리 없음 / 머리의 물리 줄·칸별 기대와 실제·문제. 열 수 기대/실제, CSV 위치/이유, SourceLine 형식 오류(HC-225·240) |
| 연결 경로 | SourceLine과 해시(P4) / TC#/Sequence/Command 조회와 capability 부재 또는 원래 위치 지원 오류. 각 route.limitation도 함께 빌림(18.2절) |
| SourceLocatorUnavailable 8개 | capability 제공 안 됨 / 객체 아님 / 필수 값 없음 / 겹친 키 / 형태 오류 / 모르는 schema와 원문 / 해당 위치를 알리지 않음 / 원문 오류 |
| 해시 상태/부재 | 사용 안 함 / 같음(연동 미검증) / 다름 / 없음. 부재는 해시 제공 안 됨, 요약 아직 없음, 요약 사용 불가, 응답 원문 없음, 조회 job 없음, 메시지 해석 오류, 요약 응답 실패 |
| 행 잇기 | 정확 / 모호: 후보 N개 / 슬롯까지: 행 N개 / 없음 / 불완전과 부분 관찰. SourceLine 연결도 정확으로 시작하며 다른 열·없는 열도 보임(18.2~18.3절, ux.md 2절) |
| Unlinked 12개 | 실행 당시 CSV UTF-8 오류 / 해시 부재 이유 / 해시 다름 / 해시 확인 안 함 / SourceLine 부재 / 형식 오류 / 범위 밖 / 데이터 행 아님 / 위치 부재 / 문자열 진단 / RESULT 형태 오류 / RESULT 줄 종류 |
| 요청 오류 6개(Display) | 실행 기록 없음: ID / RESULT 고르지 않음: 실행 ID / 읽은 RESULT 바이트 없음: 실행 ID / 나중 RESULT 요청에 밀림 / 다른 실행 모델의 RESULT 응답 / 실행 서비스가 닫힘 |

화면은 JobStatus, RawJson, JobRejection, CancelOutcome, ResultState 안의 Unavailable·
SummaryOutcome, SummaryFacts/Run/File/Limitation, SummaryDisagreement 안의 JobStatus,
FileError/InvalidContractId, ResultPart/LineKind/NonRow/LineProblem/ShapeError/ShapeProblem/
Limitation/Evidence/EncodingPolicy/Contract, SourceLocatorUnavailable, ScriptSha256,
UnavailableContent/ContentKind/ContentUnavailableReason을 match하거나 Debug로 표시하지
않는다. 모델 enum과 준비된 문구·원문만 읽으면 된다. 계약 상태는 문서 명시 / 가정 /
제안 각각에 연동 미검증을 붙이며 확인됨으로 승격하지 않는다.

읽기·다시 잇기 때 SelectedResult.text와 그 안의 파일 문구·파일 유래 이유를 한 번
준비한다. job·요약 게시에서는 같은 Arc를 사용하고 RESULT 부분을 다시 순회하지 않는다.
비용은 읽기·잇기 때 바이트/부분/이유 수에 선형이고, 이후 게시에서는 최신 사실과
이유 수에 비례한다. 지금 문서 비교·파일 읽기는 자동으로 되풀이하지 않는다.
`tests/results_text.rs`는 준비된 문구의 소비와 1만 행 Arc 재사용을 검증한다.
기존 실행 기록과 같은 사실의 job/관찰/취소/요약/사용 불가 문구는 공통 함수로
준비하므로 22.5절의 문구가 바이트까지 그대로다.

## 21. 앱의 명시적 hilbench 연결 (T107 추가 제안)

`connection::ConnectionService`는 Workspace 하나의 현재 프로젝트를 따라 실행
서비스를 열고, 명시적 연결·끊기와 표시용 `ConnectionViewSnapshot`을 제공한다.
새 프로세스 경로나 hilbench 프로토콜을 구현하지 않는다. `Project`·`Workspace`만
만든 기존 앱은 실행 서비스를 자동으로 열지 않는다. 이 서비스를 만든 앱에서만
열기가 시작된다. 근거: 문서 04 §1·§5·§6, P-3, ST-4·ST-6, PF-3~5, HC-097·168.

### 21.1 생성과 C2 조립 순서

1. 기존 시작 경로가 얻은 `SettingsLocations`로 설정 서비스를 만들고 시작 Reload를
   요청한다. 위치를 다시 찾거나 환경 변수를 읽지 않는다.
2. Workspace를 만들고, 같은 설정 서비스와 Workspace로 KnowledgeSupply를 만든다
   (13.1절). 아직 프로젝트를 넣지 않는 순서를 권한다.
3. `cx.new(|cx| ConnectionService::new(settings.clone(), workspace.clone(),
   knowledge.clone(), &locations, cx))`로 연결 서비스를 하나 만든다. 조립부가 뷰와
   별도로 보관한다. 지식 공급과 연결 서비스에 **같은** Workspace·설정 서비스를 준다.
4. 연결 상태 항목에는 이 엔터티를 넘기고 observe한다. 사용자 연결·끊기 동작에서만
   `connect(cx)`·`disconnect(cx)`를 호출한다. render에서 호출하지 않는다.
5. Workspace에 프로젝트를 넣거나 파일을 연다. 연결 서비스가 그 프로젝트의
   `open_run(Some(state_directory))`를 한 번 호출한다. 생성 전에 프로젝트가 이미
   있어도 같은 열기를 시작한다. 이미 열린 실행 서비스는 재사용한다.
6. 검사 패널은 프로젝트의 기존 RunService·InspectionService를 사용한다. 지식이
   게시될 때마다(None 포함), 그리고 실행 서비스가 열렸을 때 현재 지식을 검사
   `set_knowledge`와 실행 큐 안의 `set_debug_knowledge`에 전달한다. C2가 같은 전달을
   중복 구현하지 않는다. 기능별 판정은 9.1·16.1·19.2절에 그대로 맡긴다.

상태 폴더는 `<SettingsLocations.local_app_data>\hbstudio\run-state`다. 프로젝트별
하위 폴더는 만들지 않는다. Local AppData 오류는 원래 SettingsProblem으로 게시한다.
그 밖의 폴더 생성·포함관계·임차·손상 검사는 기존 저장소(9.3절)가 백그라운드에서
수행한다. 실패한 위치 대신 다른 폴더를 쓰지 않는다. 이 폴더는 hilbench의
state-dir이 아니며, 그 위치나 인자를 추측하지 않는다(HC-168).

프로젝트 세대가 바뀌면 이전 실행 서비스와 구독·대기 Task를 놓는다. 이전 Project를
보관하지 않으며 늦은 완료는 새 프로젝트의 상태에 적용하지 않는다. 같은 엔터티로
돌아오는 A→B→A도 Workspace의 세대로 구분한다. 서비스 해제는 기존 협조적 수명을
따르고 job 취소·강제 종료를 보내지 않는다.

### 21.2 공개 표면과 표시 자료

| 표면 | 계약 |
|---|---|
| `ConnectionService::new(settings, workspace, knowledge, locations, cx)` | 프로젝트를 관찰하고 저장소 열기를 시작. 세션 연결·실행·추가 capabilities 조회 없음 |
| `snapshot()` | 준비된 ConnectionViewSnapshot 참조. 엔터티 observe로 갱신 |
| `run()` | 현재 프로젝트의 열린 RunService. 열기 전·프로젝트 없으면 None |
| `connect(cx)` / `disconnect(cx)` | 즉시 `Result<(), ConnectionUnavailable>`. Ok는 큐에 한 번 넣었다는 뜻. 완료는 snapshot에서 관찰 |
| `RunSnapshot.executable` | 실행 모델의 최근 명시적 세션 연결 시도에 전달한 경로. 저장 파일에 추가로 기록하지 않음 |
| `RunService::storage_error()` | 백그라운드에서 준비한 `Option<&Arc<StoreError>>`. 큰 원문 바이트를 포그라운드에서 복제하지 않음 |
| `InspectionService::knowledge()` | 현재 전달된 지식 참조. 이전 검사 결과에 묶인 평가와 별개 |

스냅샷의 `status`는 아래 상태다. `connect_unavailable`은 **지금 새 연결을 요청할
수 없는 이유**다. 기존 세션이 Connected인 상태에서도 설정이 사용할 수 없게 되면
그 사유가 따로 존재한다. 기능별 검사/시작/디버그 가능 여부를 이 값으로 대신하지 않는다.

| 입력·진행 | status |
|---|---|
| 준비됐으나 아직 연결한 적 없음 | NotConnected: 연결 안 됨 |
| 프로젝트·저장소·설정 조건 미충족 | Unavailable(원래 이유): 사용 불가 |
| 연결 큐 제출부터 connect 완료 전 | Connecting: 연결 중. 내부 전송이 먼저 Connected여도 유지 |
| 동작 진행·실패가 없고 실행 서비스가 Connected를 게시 | Connected: 연결됨 |
| 끊기 큐 제출부터 close 완료 전 | Disconnecting: 끊는 중 |
| 실행 서비스가 Disconnected를 게시하고 동작 대기 없음 | Disconnected(DisconnectReason): 끊김 |
| connect/close 오류, 끊김 관측 없음 | Unavailable(Operation). `failure`에도 원래 오류와 문구 보존 |

`connection`은 RunService의 원래 ConnectionSnapshot이다. DisconnectReason,
최근 사건 16개, discarded_events를 그대로 보존한다. 연결 상태를 job 상태로 바꾸지
않으며, 사건 Fault 하나만으로 끊김을 추정하지 않는다. 실패와 끊김이 함께 있으면
status는 끊김이고 `failure`에 동작 오류가 별도로 남는다.

`executable`은 이번 세션/연결 시도의 실행 파일, `workspace`는 Project root,
`state_directory`는 선택한 상태 폴더다. `failure`는 ConnectionAction,
ConnectionFailureCause::Run(RunError) 또는 Service(RunServiceError), 오류 Display를
바꾸지 않은 description을 담는다. 새 명시적 동작 또는 프로젝트 교체 전까지 보존한다.
연결 실패를 재전송하지 않는다. 연결·끊기의 완료 receipt와 서비스 스냅샷 게시 시점은
같지 않을 수 있다(10.7절). Connected·Disconnected의 근원은 서비스 게시값이다.

#### 21.2.1 사람이 읽는 연결 문구 (T114 추가 제안)

`ConnectionViewSnapshot::text() -> ConnectionText`는 순수 문구 투영이다. 서비스의
상태·조건·전이·공개 원문을 바꾸지 않는다. 뷰는 스냅샷이 바뀔 때 render 밖에서
한 번 준비해 보관한다. IO·정렬·재조회·연결 요청은 하지 않는다.

| ConnectionText 필드 | 문구와 근거 |
|---|---|
| status | 21.2절의 여섯 상태. 사용 불가와 끊김에는 사람이 읽는 이유 포함 |
| connect_unavailable | 21.3절 각 거절의 이유 또는 None. 연결된 세션과 새 연결의 가용성을 구별 |
| surrogate | 21.4절대로 "대역 여부 확인 안 됨" / None / "대역 <시나리오 원문>" |
| details | 실행 파일·작업 폴더·상태 폴더, 현재 연결 거절, 실패 원문, 연결 관찰·최근 사건, 근거 계약 ID 순서 |

`ConnectionStatus`와 `ConnectionUnavailable`도 같은 문구의 Display를 제공한다.
Location은 SettingsProblem 문구를, Storage는 경로와 reason을 그대로 표시한다.
Operation은 "연결 실패" 또는 "끊기 실패"이며 details의 "실패 원문"에 기존
`ConnectionFailure.description`을 수정 없이 함께 둔다. 없는 경로는 "제공 안 됨"이다.
`integration_notice`와 `applies_on_reconnect`는 기존 스냅샷 값을 그대로 사용한다.

최근 사건은 수신 순서다. 전송 끝·스트림 끝·구동기 해제를 구별하고, 마지막 전송 오류,
제외된 이전 사건 수, 표준 오류 유실 바이트와 최소값 여부를 표시한다. 사건의 긴 원문은
앞부분 256자에 잘림을 명시하고 제어 문자는 한 줄 공백으로 표시한다. 원래 이벤트·바이트는
ConnectionSnapshot에 그대로 남는다. 서버 요청 응답의 로컬 쓰기 완료는 서버 수신이나
job 성공을 뜻하지 않는다. 문구 시험은 `tests/connection_consumer.rs`에 있다.

### 21.3 연결 전 조건과 오류

새 연결은 프로젝트 있음 → 상태 폴더 위치 확보 → 실행 서비스 열림 → 연결/끊기
진행 없음 → 저장 오류 없음 → 설정 1 FilePresent 조건을 모두 만족해야 한다.
성공하면 그 FilePresent 경로를 `connect(Some(path))`에 한 번 넣는다. 별도의 경로
찾기·파일 확인·CLI 조회는 하지 않는다. 호출 시 현재 게시된 설정과 프로젝트를
다시 읽으므로 observe 콜백보다 먼저 누른 경우도 이전 값으로 보내지 않는다.

| ConnectionUnavailable | 보존하는 사유 |
|---|---|
| NoProject | 프로젝트 없음 |
| Opening | 실행 기록을 여는 중. 같은 프로젝트의 기존 열기를 기다리는 경우 포함 |
| Location(SettingsProblem) | Local AppData 확보 실패 원문 |
| Storage(Arc<StoreError>) | 경로·이유·원문 바이트. 생성 실패, 작업 폴더 안, 임차 실패, 손상 파일 포함 |
| SettingChecking | 설정 1 확인 중 |
| SettingUnavailable { path, reason, item } | 설정의 경로·이유 그대로와 원래 ItemState(잘못된 값 포함) |
| MissingSetting | 설정 스냅샷이 Hilbench 항목을 제공하지 않음 |
| InProgress(Connect/Disconnect) | 진행 중. 같은 동작·반대 동작 모두 추가 제출하지 않음 |
| OpenFailed(ServiceError) | 서비스 열기 실패 원문 |
| Operation(ConnectionFailure) | 제출한 동작의 완료 오류. 다음 명시적 연결 시도 자체를 영구 차단하지 않음 |

끊기는 설정·저장소 오류가 생겼어도 열린 실행 서비스에 요청할 수 있다. 프로젝트나
실행 서비스가 없거나 다른 연결 동작이 진행 중이면 제출하지 않는다.

### 21.4 대역 표시와 설정 변경

`surrogate`는 다음 세 값이다. 경로 비교는 기존 ExecutableMismatch와 같은 PathBuf
동등성이다. alias·대소문자·다른 표기를 추가 정규화하거나 파일 이름으로 추론하지 않는다.

| SurrogateStatus | 표시·근거 |
|---|---|
| Unchecked | 대역 여부 확인 안 됨. 세션 실행 파일과 같은 LoadedKnowledge를 받지 못함 |
| Declared(scenario) | 대역 + 시나리오 원문 |
| NotDeclared | 대역 표시 없음. 같은 실행 파일의 지식이 대역을 선언하지 않았다는 뜻뿐 |

같은 실행 파일의 새 지식은 표시를 갱신한다. 다른 실행 파일의 지식이나 None은
현재 세션에서 이미 확인한 표시를 지우지 않는다. 새 연결 시도·프로젝트 세대에서는
초기화하고 현재의 같은 실행 파일 지식을 적용한다. MCP serverInfo로 대역을 추론하지
않으며 capabilities를 연결용으로 추가 조회하지 않는다. 기존 지식 조회 실패 원문은
KnowledgeSupply에 있고 연결 오류로 바꾸지 않는다.

Connected 동안 설정 1이 다른 경로·확인 중·사용 불가이면 `applies_on_reconnect=true`다.
C2는 “다시 연결하면 적용”으로 표시한다. 같은 경로의 기본 위치 표시만 달라지는
경우는 아니다. 세션은 그대로이고 자동 재연결하지 않는다.

`integration_notice`는 기존 `run::INTEGRATION_NOTICE`(연동 미검증), `contracts`는
기존 `Feature::Summary.contracts()`다(기존 RunRecord와 같음). 새 HC를 만들거나
계약 상태를 승격하지 않는다. 대역 표시가 없거나 연결됐다는 사실은 실제 hilbench
연동 확인, 실행 성공, HW 결과의 증거가 아니다.

### 21.5 협조적 끊기와 비용

끊기는 기존 큐의 `close()` 한 번이다. stdin 닫기와 회수가 끝나지 않으면 계속
Disconnecting이다. 시간 한도·kill·취소·재시도는 없다. 이 연결 서비스는 그동안 새
connect를 InProgress로 거절한다. 실행 패널 등이 RunService::execute로 직접 넣은
후속 조작(연결 포함)은 같은 큐에서 앞 close가 끝날 때까지 기다린다. 앞 동작이
끝나지 않으면 뒤 동작도 끝나지 않는다. 지식의 디버그 전달도 이 큐를 따른다.

끊김과 끊기는 실행 기록·JobId·status·terminal 증거를 지우거나 취소·실패로 바꾸지
않는다(HC-097). close가 관찰을 Stopped로 바꾸는 기존 의미는 그대로다. 프로젝트
교체·앱 종료에서도 기존 Cooperative 정책을 따른다(접점 10 “두 종료 정책”).

파일 IO·실행 모델·오류 문구 준비는 백그라운드다. 연결 관찰은 RunChanges와 GPUI
observe만 사용한다. 유휴 타이머·프레임 callback·폴링은 없다. 연결 서비스 생성과
프로젝트의 실행 저장소 열기는 프로세스를 시작하지 않는다. KnowledgeSupply의
기존 CLI 지식 조회와 명시적 MCP 연결은 서로 다른 동작이다.

### 21.6 공개 주입과 소비자 시험

`with_backend(settings, workspace, knowledge, locations, BackendFactory, cx)`는
실제 RunModel·저장소·EventDriver·RunService 큐를 쓰면서 세션 상대만 주입한다.
BackendFactory는 인자가 없는 `Arc<dyn Fn() -> Box<dyn run::backend::Backend> + Send + Sync>`다.
포그라운드에서 메모리 상대만 만들고 IO를 하지 않는다. backend 메서드는 백그라운드에서
호출된다. 제품 조립은 `new`를 쓴다.

이를 위해 기존 내부 `run::backend::{Backend, Connected, EventStream, EndMonitor}`와
`RunModel::with_backend`를 공개했다. Client는 계속 비공개다. trait가 쓰는 클라이언트
사실 타입·전송 사건 타입은 backend 모듈에서 재공개하므로 UI fixture는 IO 크레이트에
직접 의존하지 않는다. `RunService::open_with_backend`와
`Project::open_run_with_backend`는 기존 열기의 단일 소유·중복 열기 거절·저장 규칙을
동일하게 쓴다. 가짜 상태를 화면 스냅샷에 직접 덮는 길은 없다.

`crates/hbs_project/fixtures/connection.rs`를 `#[path]`로 포함한다. `Harness`는
설정·Workspace·지식·연결 엔터티와 target 아래 가짜 폴더를 만든다. `Peer`의
hold_prepare/hold_close, 오류 주입, event/end/stream_end로 모든 표시 상태를 만들며
knowledge(bool)로 세 대역 표시를 재현한다. 실제 실행 파일을 실행하지 않는다.
`tests/connection_consumer.rs`가 공개 표면만으로 이 fixture를 사용한다. 시간 전진·
sleep·네트워크·실제 Local AppData·창을 사용하지 않으며 성공한 임시 폴더를 지운다.

소비자는 연결됨을 기능 지원·job 성공으로 읽거나, close 완료 시간을 가정하거나,
지식과 MCP 세션의 실행 파일이 항상 같다고 가정하면 안 된다. 자동 재연결, 실행
시작·취소, 보관 job 재조회, 결과·디버그 화면 정책은 이 접점이 제공하지 않는다.

## 22. 연결 위의 mock 실행 조작 (T111 추가 제안)

`run_control::RunControlService`는 지금 보이는 저장 CSV의 명시적 시작·취소·관찰
멈춤·해소·보관 job 다시 관찰과 조회 예약을 소유한다. 화면·프로세스·실행기를
만들지 않는다. 연결 소유자는 21절의 `ConnectionService`이고 실행 상태·보관·요약은
기존 `RunModel`과 `RunService`가 맡는다. 문서 04 §3·§5·§6, 문서 05 §4~5,
I7, HC-097·169·215~224를 따른다. 메모리 상대 통과는 실제 연동 검증이 아니다.

### 22.1 생성과 실행 패널 조립

1. 21.1절대로 설정·Workspace·지식·연결 서비스를 만든다.
2. 같은 Workspace와 ConnectionService로
   `cx.new(|cx| RunControlService::new(workspace.clone(), connection.clone(), cx))`를
   한 번 만들고 조립부가 보관한다. 프로젝트마다 따로 `open_run`을 부르지 않는다.
3. 실행 패널에 이 엔터티를 넘기고 observe한다. `snapshot()`의 준비된 Arc를 읽는다.
4. 연결·다시 연결은 계속 ConnectionService에서 사용자가 요청한다. 보관 job의
   다시 관찰은 연결된 뒤 실행 조작 서비스에서 별도로 요청한다.
5. 시작 입력의 세 선택값은 사용자 확정을 거쳐 `ConfirmedInputs`로 넘긴다.
   script는 호출자가 고르지 않고 현재 Workspace의 게시된 CSV 경로를 사용한다.

서비스는 `ConnectionService::run()`과 현재 Project의 실행 서비스가 같은 경우만
사용한다. 프로젝트 세대가 바뀌면 이전 구독·작업·예약·시각을 놓고 늦은 완료를
새 프로젝트에 적용하지 않는다. A→B→A도 세대로 구분한다. 자기 프로그램 밖의
시각·창·프로세스를 확인하지 않는다. 생성·프로젝트 열기로 세션 연결을 보내지 않는다.

### 22.2 동작과 거절

| 표면 | 계약 |
|---|---|
| `snapshot()` | `Arc<ControlSnapshot>`의 빌림. 렌더에서 IO·해석·문구 준비 없음 |
| `start(ConfirmedInputs, cx)` | 현재 문서의 disk/document/stamp를 한 게시 상태에서 캡처해 시작 조작을 한 번 큐에 넣음. 저장하지 않음 |
| `cancel(id, cx)` | 한 기록에 취소 요청 한 번. 큐 제출 즉시 중복을 막고, 모델도 영구 시도 표시로 재검사 |
| `stop_observing(cx)` | 조회 예약 해제 후 로컬 관찰 멈춤을 큐에 넣음. 원격 취소 없음 |
| `forget(id, cx)` | 사용자 해소. 기록 제거·보관 해소만 하고 원격 취소 없음 |
| `resume_observing(id, cx)` | 연결된 현재 세션에서 같은 JobId로 조회 한 번. 연결 요청 없음 |
| `refresh_availability(cx)` | 조건의 명시적 재확인. 디스크의 유휴 폴링 없음 |
| `result_snapshot()` / RESULT 요청 셋 | 별도 결과 조작 게시와 명시적 선택·재읽기·재잇기(22.7절) |

동작 반환의 `Ok(())`는 큐에 넣었다는 뜻이며 시작됨·취소됨·PASS가 아니다.
기록의 결과와 `failure`를 관찰한다. 문서 없음·형식 확장자·연결 안 됨·연결 동작
진행 중·중복 조작 등은 즉시 `Rejection`으로 거절한다. 파일/저장소/도구의 최종
검사는 백그라운드 큐가 실행할 때 기존 `start_availability`와 `start`가 한다.
따라서 즉시 거절하지 않은 요청도 백그라운드에서 거절될 수 있고 원격 시작은 0회다.
클릭 후 다른 문서로 옮겨도 이미 캡처한 입력을 다른 문서로 바꾸지 않는다.

`ControlSnapshot.start`는 확인 중/사용 가능/사용 불가다. `Rejection.kind`는
NoDocument, AuthoringDocument, Unsaved, ExternalChange, RetainedRun, NotConnected,
ConnectionBusy, StartTool, Storage, InProgress 등을 구분한다. `description`은
사람용 문구이고 `original`은 있는 경우 원래 RunError다. 파일의 바깥 변경은 문서
통지·명시적 재확인·시작 시 재검사에서 발견하며 저절로 감지된다고 가정하지 않는다.
Workspace의 현재 visible 표면은 OpenDocument다. 그 경로가 `.hbtc`이면 거절하며
별도 OpenAuthoring을 실행 입력으로 받거나 생성 CSV를 대신 고르지 않는다.

### 22.3 조회 구동과 취소 대기

조회 조건은 연결 서비스 Connected, 같은 실행 서비스, JobId 있음,
Observation::Watching, terminal 조회 증거 없음이다. 조건이 거짓이거나 직렬 조작이
진행 중이면 예약 Task가 없다. 유휴·terminal·찾지 못함·관찰 멈춤·끊김에서는
`next_query_at=None`이고 시각이 지나도 조회하지 않는다(PF-4).

조건이 맞으면 예약 하나를 유지한다. 시작 뒤 첫 조회는 즉시 가능하다(9.5절).
그 뒤는 실제 조작 시작 시각+`QUERY_INTERVAL`이며 예약이 깨면 큐에서 다시
`query_due(now)`를 확인하고 참일 때 `poll_job(now)`를 한 번 부른다. active와 모르는
status에서 이어지고 terminal을 조회하면 기존 모델이 요약을 한 번 시도한다.
1초는 Studio 결정이며 hilbench 보장이 아니다(Q-58). 시각은 GPUI 백그라운드
실행기의 `now()`와 `timer()`를 사용한 단조 경과이고 시험은 실행기의 가짜 시각이다.

조회가 응답하지 않으면 뒤의 조작은 기존 직렬 큐에서 기다린다. `operations`는
Action과 Queued/Waiting/Applying을 구분하고 “조회 응답을 기다리는 중”,
“실행 큐에서 기다리는 중” 등을 준비한다. 시간 한도·강제 종료·자동 재연결은 없다.

취소는 큐 안에서 `request_cancel`만 하고 반환한 PendingCancel을 큐 밖의
백그라운드 작업에서 기다린다. 받은 응답은 `finish_cancel`을 큐에 넣어 적용한다.
따라서 취소 응답 대기 중 조회가 가능하지만 먼저 기다리는 조회를 추월하지 않는다.
수락은 CancelDisplay::Accepted이고 끝은 terminal 조회로만 확인한다(HC-222).
응답 유실은 Unknown이며 두 번째 취소와 자동 재전송은 없다.

### 22.4 현재 세션에서 다시 관찰

새 모델 표면 `RunModel::resume_observing(id, now).await`는 현재 세션을 검사하고,
해당 기록의 JobId가 있으면 이전 관찰을 멈추고 그 ID를 한 번 조회한다. 세션 없음은
NotConnected/DriverStopped, 기록 없음은 MissingRun, ID 없음은 NoJob다.
연결 실행 파일·대역 표시·설정 적용 상태를 바꾸지 않는다. 조회 후 관찰·요약·찾지
못함의 처리는 기존 `query`와 같다. `unknown_job`·`not_found`는 terminal이 아니다.

기존 `reconnect(executable, id, now)`는 기존 의미와 시험을 유지한다. 그 표면은
세션 연결부터 수행한다. C1 뒤 앱은 ConnectionService로 연결한 다음 새 표면으로
다시 관찰한다. 앱 재시작의 보관 기록은 Stopped이며 자동으로 다시 관찰하지 않는다.

### 22.5 게시와 원문

`ControlSnapshot`은 시작 가능 여부, 기록 목록, 진행 중 조작, 다음 조회 예약,
게시 시각, 마지막 조작 오류, 연동 미검증과 MCP mock 결과 안내를 담는다.
문구와 기록 투영은 백그라운드에서 준비한다. 구독은 Workspace·보이는 문서·연결·
실행 서비스의 변경 통지다. 문서/모델 IO는 기존 실행 큐에서 한다.

| RecordView 필드 | 의미 |
|---|---|
| start / start_text | Requesting, Started, NotStarted(busy 포함), Unknown, Unavailable |
| job_class / job_status / job_text | T101 JobClass와 status 원문. 모르는 값은 그대로 보임 |
| observation / observation_text | Stopped, Watching, NotFound, Terminal. 연결 상태와 독립 |
| last_query_at / last_query_elapsed | 이 서비스에서 마지막 조회 조작 시작 시각과 게시 시점 경과. 복원 전 시각은 None |
| cancel / cancel_text | 미요청·큐 대기·응답 대기·수락·거절·결과 불명 |
| summary / summary_text | 요약 전·요청 중·이전 시도·사용 불가·받음·찾지 못함·거절·불명 |
| progress | progress, phase, current_tc, current_sequence의 원문 값 또는 None |
| actions | 각 기록의 취소·다시 관찰·관찰 멈춤·해소 가능 여부와 이유 |
| result | 동일한 T101 RunResult Arc. 다섯 결과 단계와 원래 RunRecord·증거를 보존 |

경과 값은 게시 때의 값이며 유휴 상태에서 시간을 갱신하는 별도 타이머가 없다.
진행의 숫자 토큰(예: `1e2`), 앞자리 0을 가진 TC/Sequence, 모르는 상태를 고치지 않는다.
화면은 모델이 정의한 갈래와 준비된 문구를 사용한다. 원문 증거는 result에 있고
IO 타입을 직접 match하거나 Debug 형식으로 표시할 필요가 없다.

### 22.6 공유 fixture와 소비자가 가정하면 안 되는 것

`fixtures/run_control.rs`를 `#[path]`로 포함한다. Peer는 start/get/cancel/summary의
MCP 응답 JSON 텍스트를 받고 공개 decode를 지나게 한다. reply는 즉시 응답,
hold는 응답 게이트와 응답 유실을 만든다. start 입력과 get/cancel/summary의 정확한
JobId를 기록한다. 연결 동작은 기존 connection fixture의 Peer를 재사용한다.
Harness는 같은 Workspace·연결·실행 조작 서비스를 조립하며 target 아래 분리된
프로젝트/상태 폴더를 사용하고 성공한 파일을 지운다. 실제 프로세스나 sleep은 없다.
`tests/run_control_consumer.rs`가 공개 표면으로 요청 횟수·가짜 시각·재시작·대기를
확인하고 `run/tests.rs`가 새 모델 표면의 무연결 거절과 정확한 ID를 확인한다.

T116 결과 요청 fixture와 소비자 시험은 22.7절을 따른다.

소비자는 ok:true·Started·passed·빈 이유를 TC PASS로, 취소 수락을 취소됨으로,
끊김을 job 끝으로 바꾸면 안 된다. progress=100과 reporting은 완료가 아니다.
원문 진행을 행 위치로 연결하거나 결과 경로를 추정하는 기능은 이 표면에 없다.
시작/취소 응답 유실 뒤 다시 보내기, 자동 연결, 저장 후 자동 실행, hardware·Batch·
Flash·준비 인자는 제공하지 않는다. 선택 입력의 None은 사용자가 제공하지 않은
것이며 예시값/빈 문자열/0으로 채우지 않는다.

### 22.7 RESULT 선택·다시 읽기·다시 잇기 (T116 추가 제안)

기존 ControlSnapshot·RecordView·RecordActions·Action·각 Display는 바꾸지 않는다.
`RunControlService::result_snapshot() -> &Arc<ResultControlSnapshot>`는 별도의
준비된 게시값이다. 기존과 같은 엔터티를 observe하고 읽는다.

| 메서드/필드 | 계약 |
|---|---|
| `select_result(id, path, cx)` | 대화상자에서 사용자가 고른 경로 그대로 RunService::select_result 한 번 |
| `reread_result(id, cx)` | 현재 고른 경로를 RunService::reread_result 한 번 |
| `relink_result(id, cx)` | 보관 바이트로 RunService::relink_result 한 번; 파일 읽기 없음 |
| `result_snapshot().record(id)` | 준비된 ResultActions의 select/reread/relink 가능 여부 또는 준비된 서비스/기록 부재 이유 |
| `result_snapshot().operations` | ResultActionView의 요청 식별자·RunId·동작·Waiting/Applied/Rejected와 사람 문구 |

세 메서드는 `Result<Task<ResultAvailability>, ResultRejection>`이다. 바깥 Err는
즉시 거절이며 RunService에 제출하지 않는다. 바깥 Ok는 기존 실행 서비스에 한 번
넘겼다는 뜻이다. 안쪽 Ok는 원래 모델에 반영됐다는 뜻이며 파일/TC의 성공을 말하지
않는다. 파일 읽기 실패는 원래 결과 단계의 상태와 T114 파일 문구로 보인다.
상대 경로도 고치거나 미리 거르지 않고 넘겨 InvalidPath 읽기 실패로 남긴다.

ResultRejection은 kind와 description, 있는 경우 원래 ResultRequestError다.
ServiceNotOpen은 “실행 서비스 열기 전: RESULT 요청 사용 불가”다. 나머지
MissingRun/NotChosen/NoReadBytes/Superseded/WrongModel/ServiceClosed는 20.6절
요청 오류와 같은 문구다. 기록별 다시 읽기·다시 잇기는 선택이 필요하고, 다시
잇기는 읽은 bytes도 필요하다. 연결 여부·terminal·요약은 어느 요청의 조건도 아니다.
보관 기록을 연결 없이 복원한 경우에도 고를 수 있다.

현재 문서는 요청 순간 Workspace.visible의 게시 snapshot.document만 고려한다.
그 disk.path가 해당 RunSource.path와 같고 형식 문서가 아닐 때만 넘긴다. 다른 문서,
숨긴 문서, .hbtc는 None이며 다른 열린 문서나 생성 CSV를 찾아 대신하지 않는다.
요청 중의 편집은 이미 캡처한 스냅샷을 바꾸지 않는다. 이후 이동을 위해서는 다시 잇는다.

요청마다 독립 식별자가 있다. 대기 중 요청과 마지막 명시적 RESULT 동작 이후의
결과를 operations에 보존하고 다음 명시적 동작에서 끝난 항목을 치운다. 영구 기록이나
별도 타이머는 아니다. 반환 Task를 놓아도 서비스가 결과/오류를 게시한다. 두 선택의
밀림, 해소 뒤 MissingRun, 읽기·행 잇기는 기존 RunService/RunModel의 규칙 그대로다.
프로젝트 세대가 바뀌면 이전 요청의 늦은 완료를 새 스냅샷에 게시하지 않는다.

가능 여부와 문구는 기존 ControlSnapshot과 같은 백그라운드 게시 작업에서 준비한다.
시작·취소·조회 큐와 조회 예약은 변경하지 않고, RESULT 요청은 그 예약의 조작으로
등록하지 않는다. 문서 편집·job 갱신·파일 변경·시각 경과에 자동 재읽기/재잇기·재전송이
없다. 경로를 결과 폴더·stem·SUMMARY files·실행 소스에서 만들지 않는다(HC-122·177).

M6-2b는 대화상자에서 받은 절대 경로를 select_result에 전달하고, 세 단추의 가능
여부를 result_snapshot().record(id)에서 빌린다. 요청 오류는 바깥 Err 또는 operations의
Rejected에서 읽고, 읽는 중/파일 오류/줄·행 이동 자료는 RecordView.result의
20.6절 표면을 쓴다. 행 잇기 문구는 정확 / 모호: 후보 N개 / 슬롯까지: 행 N개 / 없음이다.
`tests/run_control_results.rs`는 메모리 상대와 공유 fixture로
요청 횟수, 연결 없는 읽기, 지금 문서 선택, 재읽기/재잇기, 경합·해소·프로젝트 교체를
검증한다. 실제 hilbench 연동 확인의 근거로 사용하지 않는다.

## 23. AI 제안의 슬롯 검토 자료 (T121 추가 제안)

`proposal_review`는 17.5절의 제안과 반영 길을 소비하는 표시 모델이다. 대화 서비스,
`Proposal::apply`, 문서 명령의 동작은 그대로다. UI는 검토 선택을 모아 기존
`ConversationService::apply(turn, attachment, selected, cx)`를 한 번 호출한다.
제안의 `diff()`를 편집기에 직접 적용하지 않는다. 이 절은 AI-4·AI-5와
ux.md 8절·8.1절, hbs_agent 12.3~12.5절, hbs_doc 8절에 근거한다.

### 23.1 준비와 검토 단위

- `prepare(&BackgroundExecutor, Arc<Proposal>) -> Task<ProposalReview>`를 제안마다
  한 번 호출한다. 이미 백그라운드 작업 안이라면 동기 `ProposalReview::new`를 쓴다.
  화면의 render에서 준비하지 않는다(PF-1·PF-3). 이 계산에는 IO가 없다.
- `proposal()`은 같은 제안 Arc, `units()`는 파일 순서의 검토 단위,
  `summary()`는 요약 수와 문구다. `unit_for_change(index)`는 구간에서 단위로 가는
  상수 시간 조회이며 없는 구간에는 None이다. 제안 밖에서 인덱스를 재사용하지 않는다.
- 한 구간이 닿는 슬롯은 기준·대상 양쪽 `DiffRange.lines`의 SlotKey 합집합이다.
  슬롯을 공유한 구간들과 그 슬롯들이 이어진 연결 성분 하나가 한 단위다.
  두 슬롯에 걸친 구간은 나눌 수 없고, 떨어진 구간도 같은 SlotKey이면 묶인다(HC-149).
  한 쪽에서만 보인 슬롯과 번호 변경 전후의 슬롯도 함께 연결된다.
- 슬롯이 전혀 없는 구간은 구간마다 독립 단위다. BOM·머리·주석·빈 행·번호 미확정·
  미확정 구역에 슬롯을 추정해 붙이지 않는다. `slot_notice()`는 이때 `슬롯 없음`이다.
- 모든 구간은 정확히 한 단위에 들어간다. 단위는 첫 구간 순서이고 `changes`는
  오름차순이다. `ReviewSlot { key, in_base, in_target, description }`는 단위의
  서로 다른 슬롯을 첫 등장 순서(구간 순서, 기준 쪽 다음 대상 쪽)로 보관한다.
  어느 쪽에 있던 슬롯인지 `기준`, `대상`, `기준·대상` 문구로도 명시한다.
- 구간·단위·표시 인덱스는 모두 **0부터**다. 물리 행 번호는 **1부터**다.
  양쪽 RowId를 같은 논리 행으로 잇거나 같은 슬롯의 떨어진 행을 한 행으로 세지 않는다.

`ReviewUnit`의 `unknown_markers`는 제안의 표시 목록 인덱스다. `marker(index)`는
`MarkerText { change_index, target_line, reason, description }`를 준다. reason은
제안 원문에서 빌린 `Option<&str>`이고 공백·CSV 인용·빈 이유를 그대로 둔다.
None은 `깨진 미확정 표시`다. 한 단위에 표시가 하나라도 있으면 `blocked_reason()`은
`반영 불가: 미확정값(사용자가 확정하기 전에는 반영하지 않음)`이다. 표시 없는 단위의
None은 값의 진실성이나 실행 가능성을 뜻하지 않는다(hbs_agent 12.5절).

### 23.2 요약 수의 정의와 비용

`ReviewSummary.slots`는 변경 구간 양쪽에 등장한 **서로 다른 SlotKey 수**다.
번호 변경 1/1 → 1/2는 슬롯 2개이며, 기준·대상에 같은 키가 있으면 1개다.
`units`는 연결 성분 수(슬롯 없는 단위 포함), `unknown_markers`는 깨진 표시까지
포함한 표시 출현 수다. 중첩된 표시도 기존 제안 목록 그대로 센다.

`RowCounts`는 CSV 데이터 행이 아닌 **변경된 물리 행**을 센다.

| 값 | 정의 |
|---|---|
| added | Insert 구간의 대상 행 수 합 |
| removed | Delete 구간의 기준 행 수 합 |
| modified | Modify 구간마다 max(기준 행 수, 대상 행 수)를 구한 뒤 합산 |
| base / target | 모든 구간의 해당 쪽 물리 행 수 합 |
| total() | added + removed + modified |

BOM은 독립 구간·단위지만 물리 행 수는 0이다. 주석·머리·빈 행도 물리 행에 포함한다.
2행 → 1행의 변경은 변경 2행이며 행 대응을 추정하지 않는다. 여러 Modify 구간의
기준·대상 수를 먼저 합쳐 max를 취하지 않는다. 단위별 `rows`와 전체 `summary.rows`는
같은 규칙이다. `row_description`은 `추가 N행 · 삭제 N행 · 변경 N행 (기준 N행 · 대상 N행)`;
요약은 `변경 제안: 슬롯 N개, 행 M개 · 검토 단위 U개 · 미확정 표시 K개`다.

준비는 구간↔슬롯 그래프를 한 번 구성하고 순회한다. 해시 조회의 기대 시간 기준으로
O(구간+양쪽 행+표시+출력 문구 크기) 시간·보조 공간이다. 해시 순회 순서는 노출하지
않으며 정렬·성분별 전체 재탐색은 없다. 슬롯의 반복 출현도 입력 행 수 안에서만 저장한다.
제안의 전체 원문은 같은 Arc를 공유하고 이유도 span을 통해 빌린다. 단위별로 원문이나
중첩 이유를 복제하지 않는다. 기존 제안 생성의 LCS 비용(hbs_doc 8.4절)은 별도다.
1만 행 삭제 제안을 통한 1만 슬롯 준비 시험이 있으며 시간 상한을 제품에 추가하지 않는다.

### 23.3 사람이 읽는 수집·반영 문구

아래 함수는 백그라운드의 표시 준비 때 호출한다. 원래 IO 타입과 Display는 바꾸지 않는다.
`DocumentResultText.raw_excerpt`는 원시 바이트이고 대체 문자로 바꾸지 않는다.
`CollectedDocumentText`는 원래 첨부 ID·이름·기준 revision을 함께 둔다.
ExtraEntryText/ExtraGroupText는 원래 PathBuf도 보관하므로 표시 문자열에서 경로를
역으로 만들지 않는다. UI는 모델이 준비한 종류·크기·문구를 사용한다.

| 표면/갈래 | 문구와 남기는 정보 | 근거 |
|---|---|---|
| document_result_text: Unchanged / Proposal | 바뀌지 않음 / 변경 제안 | hbs_agent 4절 |
| InvalidUtf8 | UTF-8 아님, 실제 size, 앞부분 raw_excerpt | hbs_agent 4·5절 |
| Missing | 없어짐: 문서 전체 삭제 제안이 아님 | hbs_agent 4절 |
| TooLarge | 크기 한도 초과, size·limit 바이트 | hbs_agent 4·5절 |
| Unreadable | 읽지 못함 + T118 workspace_error_description | 17.8절 |
| collection_text: None | 수집하지 않음. prompt도 None이면 준비 실패로 프롬프트를 보내지 않음과 전체/첨부별 준비 오류 | hbs_agent 11절, 17.3절 |
| collection_text: Err | 수집 전체 실패 + T118 작업공간 오류 문구 | hbs_agent 4절, 17.8절 |
| extra_entry_text | 원래 경로, 파일·폴더·링크·기타, size 바이트 또는 크기 없음 | hbs_agent 4절 |
| extra_listing_text | 항목, 목록 잘림(전체 목록 아님), 모든 목록 오류 | hbs_agent 4·5절 |
| extra_group_text | 같은 자리의 항목과 오류를 함께, 앞선 준비 실패와 원래 원인 | hbs_agent 11.4절 |
| apply_result_description: 실제 변경 | 반영됨: 이번 반영은 되돌리기 한 번으로 돌아갑니다 | 17.5절, AI-4 |
| 실제 무변경 | 변경 없음: 새 되돌리기 단계가 생기지 않음 | hbs_agent 6절 |
| proposal_error_description: Stale | 낡음, 기준 revision·지금 revision | hbs_agent 6절 |
| Unconfirmed | 미확정값으로 반영 전체 거절, 거절 구간과 그 검토 단위 | hbs_agent 12.4절 |
| Diff 네 갈래 | 기준 다름 / 없는 구간 / 겹친 선택 / 편집 엔진 거절과 원인 | hbs_doc 8.3절 |
| service_error_description | 문서 서비스 닫힘 / 파일 처리 실패 / 저장 중 / 실행 서비스를 여는 중 / 낡음 / 편집 거절 / 제안 거절 | 접점 10절, ServiceError |
| ApplyResult::Rejected | Rejection의 T118 Display 그대로 | 17.8절 |
| availability_description | 현재: 지금 문서에 대한 제안 / 낡음: 제안의 기준 이후 문서가 바뀜 / 반영 불가: 문서가 닫힘 | 17.5절 |

제안 밖 자료에는 항목이 없거나 오류만 있어도 항상 `제안에 들지 않음: Studio가 반영하지 않음`과
`에이전트가 만들었다고 단정하지 않음`을 같이 보인다. CollectionText.extras가 None이면
목록이 수집되지 않은 것이지 빈 목록이 아니다. extra_groups와 원본 목록은 같은 관찰의
두 표현이므로 합쳐서 항목 수를 이중으로 세지 않는다.

반영 문구 함수의 두 번째 인자는 해당 제안의 `Option<&ProposalReview>`다.
미확정 거절 구간의 단위 대응을 못 받았으면 `검토 단위 제공 안 됨`으로 표시한다.
ServiceError::Stale는 같은 revision 숫자여도 문서/편집기/저작 원천이 달라졌으면
그 차이를 명시한다. 반영 작업의 바깥 Err와 receipt 안 Edited(Err)/Rejected를 모두
처리하고, 편집 결과가 아닌 receipt에는 `반영 결과 확인 불가`를 보인다.
이 문구는 저장·Studio 검사·hilbench 검사·실행 유효성·HW 판정이 아니다.

### 23.4 프로세스 없는 제안 대본과 소비자 fixture

`conversation::script::ScriptStep::Collect { response, edits }`를 추가한다.
response는 기존 Finish와 같은 ACP JSON 응답이며 같은 ReplayDecoder로 해석한다.
현재 턴의 실제 첨부·캡처 revision을 사용한다. 처음 Collect에서 기존 대본의
`local_app_data/FAKE-script-workspace`를 배타적으로 만들고 실제 Workspace::prepare 후
resync한다. 다음 Collect는 같은 Workspace를 resync한다. 이전 첨부를 새 턴의 기준으로
재사용하지 않는다. 기존 자리가 있으면 실패하고 다른 자리로 진행하지 않는다.

| ScriptEdit | 가짜 작업공간에서 하는 일 |
|---|---|
| WriteAttachment { id, bytes } | 이번 첨부의 원시 대상 바이트 쓰기 |
| RemoveAttachment { id } | 이번 첨부 파일 지우기(Missing 장면) |
| ResizeAttachment { id, size } | 파일 길이만 바꾸기(TooLarge 장면). 늘어난 내용은 지정하지 않음 |
| ExtraFile { name, bytes } | 첨부·소유 표시와 다른 한 구성요소 이름에 새 파일 생성 |
| ExtraDirectory { name } | 같은 이름 규칙으로 새 폴더 생성 |

바이트·삭제·추가 뒤 **실제 Workspace::collect** 결과를 Updates::finish로 게시한다.
제안을 직접 만들거나 ACP 도구 diff에서 추출하지 않는다. 원래 Collection.extras와
경로별 ExtraGroup(앞선 resync 실패 포함)을 함께 게시한다. 준비·대본 파일 변경에
실패하면 prompt/collection 없이 준비 오류로 남고 다시 쓰지 않는다. 파일 변경 오류의
IO 원인은 그대로 남긴다. Close 또는 대본 채널 종료 시 소유 표시를 검사하는 기존
Workspace::cleanup을 사용해 실제 정리 결과를 CloseReport에 남긴다. 자신이 만들지
못한 폴더는 정리하지 않는다. 전송·프로세스·스냅샷 파일은 만들지 않는다.

Event/Finish/Disconnect만 쓴 대본은 기존처럼 collection=None이고 파일을 만들지 않는다.
Collect도 활성 턴이 있을 때만 처리한다. 실제 에이전트의 문맥 준수·권한 정책·격리·
전송·파일 수정 시점의 증거로 사용하지 않는다. **대역, 연동 미검증**이다.
IO·수집·diff는 기존 대본 backend의 백그라운드에서 수행하고 render에서 실행하지 않는다.
ResizeAttachment는 큰 원시 버퍼 없이 크기 한도 장면을 만들기 위한 대본 작업이다.

공유 fixture `crates/hbs_project/fixtures/proposal_review.rs`는 소비자 시험이 `#[path]`로
읽는 Scene, HEADER/BASE/TARGET/RESPONSE를 제공한다. Scene::new(base)는 대화를 열고
실제 열린 문서를 캡처해 전송한다. target(text) 또는 collect(edits)로 끝내고 proposal()로
완료 턴의 Arc를 얻는다. close()는 실제 가짜 작업공간 제거를 확인한다. fixture의
프로젝트·설정·작업공간은 기존 Harness의 target 아래 고유 자리뿐이다. 제품 견본은
테스트 전용 Harness 대신 공개 ScriptBackend와 Collect를 직접 조립한다.

소비자 계약 시험은 `tests/proposal_review.rs`, 오류의 직접 구성 시험은
`src/proposal_review/text/tests.rs`다. 수집 전체 실패는 허용한 대본 파일 작업만으로
루트·소유 표시를 훼손하지 않으므로 장면을 추가하지 않았다. 그 문구는 실제 오류 타입의
직접 구성으로 확인한다. 제안 밖 링크·기타 종류와 읽지 못함의 문구도 직접 구성으로
확인하며 실제 링크나 사용자 파일을 만들지 않는다.

## 24. 프로젝트의 계획 재생·breakpoint·공유 디버그 위치 (T123 제안)

`replay` 모듈의 모델 표면이다. 화면·키 등록·live 제어는 포함하지 않는다.
근거는 DBG-1·DBG-3, ux 2·3·7절, 접점 8의 2~7절이다.

### 24.1 자리, 수명과 시작

뷰가 가진 `Workspace::project()` → `Project::replay()`로 하나의
`Entity<ReplayModel>`에 닿는다. 패널과 다이어그램·슬롯·원문은 이 엔터티를 각각
관찰한다. `Project::new`의 인자는 바뀌지 않는다. 공유 선택 엔터티와는 별개이며
재생 시작·조작·breakpoint 변경은 선택이나 문서 바이트를 바꾸지 않는다.

`replay::start_availability(&Workspace, &App)`는 시작 가능 여부를 읽는다.
`replay::start(&Entity<Workspace>, &mut App)`는 명시적 사용자 동작 한 번이다.
그때 보이는 CSV의 현재 파생 결과를 캡처한다. 문서의 현재 게시 stamp와
`DerivedResult.stamp` 전체, 공급 `CatalogGeneration`이 모두 같아야 한다.
이 함수는 IO·계획 재계산·외부 실행을 하지 않는다.

시작 단추의 가능 여부를 갱신할 때는 Workspace와 보이는 문서의 DerivedModel도
관찰한다. 파생 계획 준비가 끝난 사실은 DerivedModel이 통지하며, 세션의 위치와
조작·breakpoint 게시를 관찰하는 엔터티는 ReplayModel 하나다.

| StartErrorKind | 준비된 message |
|---|---|
| NoProject | 사용 불가: 열린 프로젝트가 없습니다 |
| NoDocument | 사용 불가: 보이는 문서가 없습니다 |
| AuthoringDocument | 사용 불가: 형식 문서의 계획 재생은 지원하지 않습니다 |
| NoPlan | 사용 불가: 아직 게시된 계획이 없습니다 |
| PlanUpdating | 사용 불가: 현재 문서와 명령 지식의 계획을 갱신 중입니다 |
| InvalidPlan | 사용 불가: 계획 구조 오류입니다 |

앞의 다섯 오류는 start의 Err이며 세션을 만들지 않고 기존 재생을 유지한다.
프로젝트가 있으면 `start_error()`에도 게시한다. NoPlan은 처음 계산이 게시되지
않은 상태이고 PlanUpdating은 현재 입력과 다른 결과만 남은 상태다.
`start_error()`는 마지막 시작 요청의 오류다. 입력 변경만으로 지우지 않으므로
현재 단추의 가능 여부는 `start_availability`로 읽고, 새 시작 요청과 구별해 표시한다.
현재 Workspace의 visible은 OpenDocument이므로 형식 문서 판별은 그 스냅샷의
`.hbtc` 경로를 사용한다(기존 실행 조작의 판별과 동일). OpenAuthoring의 계획이나
원천 위치로 연결하는 API는 제공하지 않는다.

받아들인 시작은 앞 재생을 놓고 `starting()`에 시작 stamp·catalog 세대와
`Starting::message()`의 "계획 재생 시작 중"을 게시한다. 계획 복제·세션 색인·행
설명 준비는 백그라운드다. 구조 오류는 준비 뒤 `start_error()`에 게시하며
`StartError.invalid`에 `InvalidKind`, 사람 문구, 해당 행/슬롯을 남긴다.
DuplicateRow / DuplicateSlot / SlotOrderMismatch / MissingRow / DuplicatePlacement /
UnaccountedRow / InvalidActionOrder / EmptyUncertainty를 각각 구별한다.
`Display`도 사람 문구만 사용한다.

첫 슬롯 경계에서 시작하며, 걸을 슬롯이 없으면 성공한 세션의 PlanEnd다.
보이는 문서가 바뀌어도 세션은 시작한 문서에 남는다. 새 시작은 앞 재생과
시작 준비를 교체한다. 준비 결과는 요청 토큰과 Workspace의 프로젝트 세대가
모두 맞을 때만 게시한다. A→B→A 교체도 같은 세대로 보지 않는다.
새 프로젝트는 자기 엔터티와 빈 breakpoint 저장소를 가진다. 이전 프로젝트를
외부에서 계속 소유해도 그 상태는 새 프로젝트에 보이지 않는다.

### 24.2 패널이 읽는 스냅샷과 조작

`snapshot() -> Option<&ReplaySnapshot>`을 빌려 읽는다. 큰 값은 Arc로 공유한다.

| 게시 값 | 의미 |
|---|---|
| source / mode / progress_unit | 항상 "계획" / "계획 재생" / "명령" |
| stamp, catalog_generation | 시작한 문서·Editor·revision 전체와 공급 지식 세대 |
| freshness(), stale_reason | 현재/낡음과 DocumentChanged / EditorReplaced / CatalogChanged / DocumentClosed. 각 이유의 message는 "낡음:"으로 시작 |
| state | Paused 또는 Stopped. 계획 끝은 저절로 Stopped가 되지 않음 |
| position | Location, 원문을 가진 command 행, 슬롯과 관측 행 목록, order_incomplete |
| data | 한 번 준비한 ReplayData: 파일 순서 rows, gaps, row(RowId), slot(SlotKey) 색인 |
| operations | 여섯 조작 각각의 Result<(), Unavailable> |
| breakpoints | 세션의 과거 계획에 해소한 행 목록과 이유 |
| last_operation | 마지막 허용 조작·도착 위치·멈춘 행 전부·건너뛴 미확정 슬롯과 원래 이유 |

`Location`은 SlotBoundary(SlotKey), Command { slot, row }, SlotEnd(SlotKey),
PlanEnd다. `label()`은 슬롯 경계 / 명령 / 슬롯 끝 / 계획 끝이다.
`Position.source`도 항상 "계획"이며 `order_notice()`는 해당하면
"순서가 불완전함"이다. `Slot.observations`는 Expect 행 ID의 파일 순서이지
Expect 사이 실행 순서가 아니다(문서 03 §4). 관측 행 원문은 data.row로 읽는다.

`ReplayRow`는 row·원래 span·raw·kind·slot·location·issues를 가진다.
kind의 다섯 갈래와 label은 Command(걸음), Observation(관측),
ClassificationUndetermined(분류 미확정), SlotOrderUndetermined(순서 미확정),
Unplaced(미배치)다. `Gap`은 행과 원래 OrderScope·issues를 보존한다.
`IssueDetail`은 원래 `hbs_plan::Issue`와 준비한 사람 문구를 모두 가진다.
미지원 분류의 원문 값, 원인 행, 번호 입력 미확정을 지우거나 기본값으로 바꾸지 않는다.

`availability(Operation)`와 `execute(Operation, cx)`는 Continue / StepOver /
StepIn / StepOut / Pause / Stop을 받는다. 가능한 조작만 순수 세션에 한 번 적용한다.
불가 조작은 Err를 반환하고 위치·상태·last_operation·게시를 바꾸지 않는다.
이동 순서와 breakpoint에서 멈추는 규칙은 접점 8의 4절 그대로다.
마지막 결과의 Outcome은 Moved / Stopped이며 이동과 판정을 섞지 않는다.

| UnavailableKind | 문구의 이유 |
|---|---|
| NoSession / Starting | 계획 재생 세션 없음 / 시작 중 |
| NoPauseTarget | 계획 재생에는 멈출 대상이 없음 |
| Stopped | 끝낸 계획 재생 세션 |
| Stale | 낡음인 계획 재생은 진행할 수 없음 |
| NothingToWalk | 걸을 슬롯 없음. gaps 전체 공유 |
| PlanEnd | 계획 끝 |
| SlotOrderUndetermined | 슬롯의 명령 순서 미확정. slot과 원래 issues 공유 |

message는 모두 "사용 불가:"로 시작한다. 세션에서 우선순위는 pause →
Stopped → stop 허용 → 낡음 → 계획 사실이다. pause는 낡거나 끝낸 세션에서도
NoPauseTarget이며, 낡은 세션에서 진행은 불가이고 stop은 가능하다.

### 24.3 문서별 breakpoint와 계보

`breakpoints(&DocumentId) -> Option<&DocumentBreakpoints>`는 현재 게시 stamp와
`rows()`를 함께 제공한다. 메모리에만 두고 저장·복원하지 않는다.
`set_breakpoint(&RevisionStamp, RowId, enabled, cx)`는 정확히 현재 게시 stamp로
요청한다. DocumentClosed / StaleStamp / RowAbsent 거절은 `BreakpointError`와
`message()`로 읽는다. 켤 행은 현재 문서에 있어야 한다. 끄기는 삭제되어 보관 중인
ID에도 가능하다. 무변경 요청은 통지를 만들지 않는다.

같은 Editor에서 편집·undo·redo가 일어나면 행 ID 집합을 그대로 유지한다.
지워진 행을 집합에서 버리지 않으므로 새 세션에서 RowAbsent, undo 뒤 새
세션에서 다시 Command가 될 수 있다. 현재 세션과 같은 문서·Editor의 토글은
즉시 세션에 적용한다. 세션이 낡아도 해소 대상은 그 세션의 고정된 과거 계획이다.

재읽기로 Editor가 바뀌면 새 계보의 집합은 비운다. `reset`에는 이전 stamp와
이전 breakpoint 수, `message()`의 "다시 읽기로 편집 계보가 바뀌어 이전
breakpoint를 새 문서에 연결하지 않았습니다"를 남긴다. 기존 세션은 자기의 옛
집합·해소·계획을 유지한다. 새 계보의 토글을 옛 세션에 전달하지 않는다.
닫기는 그 문서의 집합을 놓는다. 닫힌 OpenDocument를 다른 곳에서 계속 가지고
추가 편집하더라도 저장소에 다시 등록되지 않는다.

| BreakpointKind | message와 해소 위치 |
|---|---|
| Command | 명령 행의 걸음에 해소됨 |
| ObservationBoundary | 관측 행이므로 더 거친 슬롯 경계에 해소됨 |
| UndeterminedBoundary | 순서 미확정이므로 더 거친 슬롯 경계에 해소됨 |
| Unplaced | 해소 안 됨: 자리를 정하지 못한 행입니다. 원래 issues 포함 |
| RowAbsent | 해소 안 됨: 세션 계획에 없는 행입니다 |

앞의 세 갈래만 location이 있다. 접점 8처럼 미확정 슬롯의 Expect도
UndeterminedBoundary로 해소된다. 같은 위치의 여러 행은 마지막 조작의
hit_breakpoints에 모두 남는다. 시작 중 토글은 준비 뒤 같은 Editor의 최신
집합으로 해소한다. 시작 중 재읽기는 옛 집합을 새 계보에 붙이지 않는다.

### 24.4 입력 변경과 화면 위치의 사용

문서 게시·catalog 입력 교체에서 동기로 전체 RevisionStamp와 공급 세대를
비교한다. 새 파생 계산의 게시를 기다리지 않는다. `hbs_debug::observe_inputs`의
revision 숫자 비교에 의존하지 않는다. 한번 낡아지면 같은 바이트로 undo하거나
옛 catalog Arc를 다시 공급해도 되살아나지 않는다. r0→재읽기 r0도 Editor가
다르므로 낡음이다. 시작 중 입력 변경도 `Starting.stale_reason`에 즉시 기록되어
나중에 게시되는 세션으로 이어진다. 닫기는 DocumentClosed를 게시한다.

DBG-1b는 starting/start_error와 snapshot의 조작·이유·결과·gaps·rows를 읽는다.
DBG-1c는 `ReplayModel::debug_location()`의 `DebugLocation`을 빌린다. 그 origin의
`DebugOrigin::PlanReplay { stamp, stale_reason }`와 `can_highlight(&current_stamp)`로
자기 문서의 현재 위치를 그릴 수 있는지 판단한다. 이 함수는 **낡지 않고 전체
stamp가 같은 경우만** true다. 과거 위치를 현재 문서의 같은 번호 행으로 옮기지
않는다. 현재 문서 breakpoint 표식은 문서별 집합의 stamp와 rows를 사용한다.
세션 해소 표식을 함께 그리려면 세션의 stamp·낡음도 확인한다.

DBG-2는 같은 Project 엔터티와 `debug_location()` 반환 표면에 live 위치를 더할 수
있다. DebugOrigin과 Location은 non_exhaustive이며 아직 쓰지 않는 live 갈래는 없다.
미래 live는 별도 origin에 실행 복사본/job 정체성을 담을 수 있으므로 가짜 문서
stamp를 만들 필요가 없다. 재생의 상세는 ReplaySnapshot에 남긴다. 위치의
출처·방식·단위, 세션 정체성과 문서 정체성을 함께 게시하는 계약을 이어갈 수 있다.
현재 `DocumentBreakpoints`의 stamp·행 ID 목록을 모델 코드가 읽어 live 시작/
교체 입력으로 옮기는 길은 열려 있다. 이 작업은 live에 전달하거나 기존 live
세션을 교체하지 않는다. 미래 접점 확장은 별도 승인 작업이다.

### 24.5 비용, 검증, 금지 추론

시작은 Analysis의 Arc만 캡처하고 백그라운드에서 Plan을 한 번 복제한 뒤
Session 색인·ReplayData·최초 ReplaySnapshot과 breakpoint 해소를 한 번 만든다.
준비 중 토글이 있었을 때만 게시 직전에 원래 계보의 최신 집합으로 다시 해소한다.
입력 변경으로 생긴 낡음은 준비된 위치를 유지한 채 조작 가능 여부에 반영한다.
행별 원문과 분류, gap·슬롯 이유를
준비하며 동일 슬롯의 큰 이유·관측 목록은 Arc로 공유한다. 준비 중 슬롯 순회는
BTreeMap을 쓰고 게시한 슬롯(숫자 쌍)·행·gap 검색은 HashMap이다.
조작은 backend 이동 비용에 위치의 Arc 복제와
hit 수·건너뛴 슬롯 수에 비례하는 게시를 더한다. 전체 행 목록을 복제하지 않는다.
breakpoint 변경은 집합 크기와 backend 해소 비용에 비례하며 전체 계획을 순회하지
않는다. 문서 게시의 낡음 판정은 stamp·세대 비교이고 catalog 내용을 비교하지 않는다.
교체된 계획·문서의 큰 소유 값 해제는 백그라운드에 보낸다. 타이머·폴링은 없다.

소비자는 `hbs_project::replay`의 갈래와 `hbs_doc`·`hbs_plan`의 키로 나누고,
준비된 message/label과 원문으로 표시한다. hbs_debug의 빌린 타입 또는 Debug
문자열을 화면에서 해석할 필요가 없다. 모든 위치는 계획이며 걸음은 순서다.
슬롯 끝을 관측 창의 끝으로, 계획 끝을 완전한 실행 경로로, 조작을 실제 명령
실행·시간·증거 확보·판정으로 해석하지 않는다(문서 03 §1·§3~§6).

공유 fixture는 `crates/hbs_project/fixtures/replay.rs`, 공개 소비자 시험은
`tests/replay_consumer.rs`, 결정적 시작 경합·구조 오류 시험은
`src/replay/tests.rs`다. fixture는 접점 8의 가짜 문서와 분류를 사용한다.
실제 장비나 외부 프로세스를 쓰지 않고, 파일이 필요한 시험은 target 아래의
고유한 가짜 폴더를 만들고 성공하면 지운다. 1만 행 시험은 준비 데이터 Arc의
동일성과 가짜 시각을 진행해도 추가 게시가 없음을 확인한다.
