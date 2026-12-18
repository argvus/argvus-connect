---
title: ARGVUS Connect
description: Linux 데스크톱에서 FUSE를 통해 읽기와 쓰기가 가능한 폴더로 마운트되는 Google Drive.
---

# ARGVUS Connect

ARGVUS Connect는 Linux 데스크톱에서 Google Drive를 폴더로 보여 줍니다. 폴더는 FUSE3으로 마운트되며 변경을 받아들입니다. 파일을 열고 복사할 수 있고, 새 파일을 복사해 넣고, 파일을 편집하고 덮어쓰고, 폴더를 만들고, 파일과 폴더의 이름을 바꾸고 이동하고, 삭제할 수 있습니다. 변경 사항은 Google Drive에 바로 반영됩니다. 삭제하면 항목이 Google Drive 휴지통으로 이동합니다. 오프라인 복사본이나 양방향 동기화는 없습니다. 다른 곳에서 한 변경은 주기적인 확인 후에 폴더에 나타납니다.

ARGVUS Connect는 독립적이고 선택적인 프로젝트입니다. ARGVUS 데스크톱이 필요하지 않지만 함께 사용할 수 있습니다. `argvus`가 설치되어 있으면 `argvus connect`로 실행할 수 있고, ARGVUS의 테마와 언어를 따릅니다.

```bash
argvus-connect                  # the interface chosen in ARGVUS, or the window
argvus-connect --gui            # window
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## 제한 사항

- Google 포토는 지원하지 않습니다. 2025년 3월 31일부터 Google Photos Library API는 앱이 직접 만든 미디어에만 접근할 수 있으므로, 사진 보관함 전체를 마운트할 수 없습니다.
- Google 문서, 스프레드시트, 프레젠테이션은 브라우저에서 열리는 링크 파일로 나타납니다(아래 폴더 섹션 참조). 이름을 바꾸고, 이동하고, 휴지통으로 삭제할 수 있지만, 폴더를 통해 내용을 편집할 수는 없습니다.
- 순차적으로 쓰인 8 MiB보다 큰 파일에서 이미 Google Drive로 보낸 바이트를 다시 써야 하는 프로그램은 I/O 오류를 받습니다.
- `fsync`는 업로드를 강제하지 않습니다. 업로드는 프로그램이 파일을 닫을 때 이루어집니다.
- 권한 및 소유자 변경(`chmod`, `chown`)은 성공하지만 무시됩니다. Google Drive가 이를 저장하지 않기 때문입니다.
- 파일을 쓰는 중에 폴더를 마운트 해제하면 그 파일의 마지막 변경 사항이 사라집니다.
- 변경 사항에 대한 오프라인 접근이나 양방향 동기화는 없습니다.

## 패키지

| 패키지 | 필수 | 제공하는 것 |
|---|---|---|
| `argvus-connect` | 예 | `argvus-connect` 명령, 창, 터미널 인터페이스, 백그라운드 서비스, 데스크톱 항목. `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs`, `glibc`에 의존합니다. ARGVUS 데스크톱은 필요하지 않습니다. |
| `argvus` | 선택 | `argvus connect` 명령, 그리고 ARGVUS 테마와 언어. |
| `gnome-keyring` | 선택, 권장 | Google 로그인 정보를 저장합니다. 모든 Secret Service 제공자를 사용할 수 있습니다. |

```bash
sudo pacman -S argvus-connect
```

`argvus-connect`가 설치되어 있지 않으면 `argvus connect`는 중단되고 설치 명령을 보여 줍니다.

## Google 클라이언트 설정

ARGVUS Connect에는 Google 클라이언트가 포함되어 있지 않습니다. 각 사용자가 **Google Auth Platform**에서 자신의 Google Cloud 프로젝트에 OAuth 클라이언트를 만듭니다. Google Auth Platform의 변경 사항이 적용되는 데 몇 분이 걸릴 수 있습니다.

1. [Google Cloud 콘솔](https://console.cloud.google.com/)을 열고 프로젝트를 만들거나, 페이지 상단의 프로젝트 선택기에서 기존 프로젝트를 고릅니다.
2. Google Drive API를 사용 설정합니다. **APIs & Services** > **Library**로 이동해 **Google Drive API**를 검색한 뒤 **Enable**을 선택합니다.
3. **Google Auth Platform**을 엽니다. 프로젝트에 아직 구성이 없다면 **Get started**를 선택하고 다음을 입력합니다.
   - **App information**: 앱 이름(예: "ARGVUS Connect")과 지원 이메일;
   - **Audience**: **External**;
   - **Contact information**: 자신의 이메일.

   사용자 데이터 정책에 동의하고 **Create**를 선택합니다.
4. **Data Access** > **Add or remove scopes**로 이동해 `https://www.googleapis.com/auth/drive`를 추가합니다(Google Drive API, `.../auth/drive`로 표시됩니다). 그다음 **Update**와 **Save**를 선택합니다. 제한된 범위입니다. 이 범위는 ARGVUS Connect에 Google Drive 파일에 대한 읽기 및 쓰기 접근을 줍니다. 목록에 `https://www.googleapis.com/auth/drive.readonly`가 이미 있다면 그대로 두어도 됩니다. 변경을 허용하는 것은 전체 범위입니다.
5. **Audience**에서 앱을 게시하는 방식을 고릅니다. 두 가지 옵션이 있습니다.
   - **Testing**(기본값): **Test users**에서 **Add users**를 선택하고 로그인할 정확한 Google 계정을 추가합니다. 목록에 있는 계정만 로그인할 수 있습니다. Google은 Testing 상태 앱의 로그인을 7일 후 만료시키므로 매주 다시 로그인해야 합니다.
   - **In production**: **Publish app**을 선택합니다. 테스트 사용자는 필요 없고, 로그인은 매주 만료되지 않습니다. Google이 앱을 확인하지 않았으므로 브라우저에 "Google hasn't verified this app"이 표시됩니다. **Advanced**를 선택하고 앱으로 이동해 접근을 허용하세요. 개인적으로 사용할 때는 확인이 필요하지 않습니다.
6. **Clients** > **Create client**로 이동해 **Application type**을 **Desktop app**으로 설정하고, 이름은 아무거나 입력한 뒤 **Create**를 선택합니다. 대화상자의 다운로드 버튼으로, 또는 나중에 클라이언트 목록에서 클라이언트의 JSON 파일을 내려받습니다.
7. 다음 방법 중 하나로 클라이언트를 ARGVUS Connect에 전달합니다.

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

창에서는 **Google 클라이언트 설정**을 사용한 뒤 **클라이언트 파일 가져오기**를 선택하거나, 클라이언트 ID와 비밀 값을 붙여 넣을 수 있습니다. 클라이언트를 바꾸면 로그아웃됩니다. 로그인은 그것을 발급한 클라이언트에 속하기 때문입니다. 그다음 다음 섹션에서 설명하는 대로 `argvus-connect login`으로 로그인합니다.

## 로그인과 마운트

```bash
argvus-connect login
```

명령은 로그인 주소를 보여 주고, 디스플레이를 사용할 수 있으면 브라우저에서 엽니다. 로그인은 `127.0.0.1`에서 제공되는 페이지에서 완료됩니다. 명령은 결과를 기다립니다. 완료되지 않은 로그인은 5분 후 자동으로 중단됩니다.

로그인에 성공하면 `mount.automount`가 켜져 있을 때(기본값) Google Drive가 `~/Google Drive`에 마운트됩니다. 수동으로 마운트하거나 마운트 해제할 수도 있습니다.

```bash
argvus-connect mount
argvus-connect unmount
```

쓰기를 지원하기 전에 로그인한 계정은 읽기 권한만 있습니다. 폴더는 읽기 전용으로 유지되며, **액세스** 행에는 값으로 **읽기 전용**가 표시되고 두 번째 줄에 "다시 로그인하고 파일 변경을 허용하세요"가 표시됩니다(`argvus-connect status`는 값 아래에 이 줄을 출력합니다). 그러면 창과 터미널 인터페이스가 다시 **Sign in**을 제공합니다. **Data Access**에서 범위 `https://www.googleapis.com/auth/drive`를 추가하고(위의 4단계), 그다음 다시 로그인하면 쓰기가 활성화됩니다.

같은 계정으로 다시 로그인하면(예: 변경을 허용하려고) 파일 목록과 캐시가 유지됩니다. 이전에 마운트되어 있었거나 `mount.automount`가 활성화되어 있으면(기본값) 새 권한으로 폴더가 다시 마운트됩니다. 다른 계정으로 로그인하면 모두 바뀝니다.

## 폴더

- 기본 마운트 지점은 `~/Google Drive`입니다. 다른 절대 경로를 쓰려면 설정의 `mount.path`를 지정합니다. 폴더가 없으면 만들어집니다. 비어 있지 않은 디렉터리는 그 안의 파일이 숨겨지기 때문에 거부됩니다.
- Google 문서, 스프레드시트, 프레젠테이션 등 Google 기본 파일은 `.desktop` 링크 파일로 나타납니다(예: `Plan.desktop`). 이 파일을 열면 문서가 브라우저에서 열립니다. 웹 링크가 없는 기본 파일과 휴지통에 있는 파일은 표시되지 않습니다.
- 파일 이름의 `/`는 `／`(전각 슬래시)로 표시됩니다. 같은 폴더의 두 항목 이름이 같으면 두 번째 항목에 번호가 붙습니다: `보고서 (2).pdf`, 또는 폴더나 확장자가 없는 이름이면 `Photos (2)`. 번호는 재시작 후에도 그대로 유지됩니다.
- Google Drive의 변경 사항은 기본적으로 60초마다 확인됩니다. 창이나 터미널 인터페이스의 **Check for changes**, 또는 `argvus-connect sync`로 지금 확인할 수 있습니다.

### 폴더에 쓰기

- 폴더를 만들고, 새 파일을 폴더에 복사하고, 기존 파일을 덮어쓰거나 편집하고, 파일과 폴더의 이름을 바꾸고 이동(폴더 간 이동 포함)하고, 파일과 빈 폴더를 삭제할 수 있습니다.
- 삭제하면 항목이 **Google Drive 휴지통**으로 이동하며, 거기서 복구할 수 있습니다. 기존 파일 위로 파일 이름을 바꾸면 대체된 파일이 휴지통으로 이동합니다.
- 비어 있지 않은 폴더는 제거할 수 없습니다. 프로그램은 `Directory not empty`를 받습니다. 먼저 내용을 비우세요.
- 업로드는 로컬 복사본으로 보관되지 않습니다. 처음부터 끝까지 쓰인 파일(예: `cp`, `rsync` 또는 파일 관리자 사용)은 쓰이는 동안 8 MiB 단위로 Google Drive에 전송되며, 메모리만 사용합니다. 8 MiB 이하의 파일은 닫힐 때까지 메모리에 머뭅니다. 프로그램이 순서를 어기고 쓰거나 기존 파일을 제자리에서 편집할 때에만 업로드가 끝날 때까지 내용이 `~/.cache/argvus/connect/uploads`의 이름 없는 임시 파일에 보관됩니다. 이 파일에는 이름이 없고, 비정상 종료 후에도 자동으로 제거됩니다.
- 업로드는 프로그램이 파일을 닫을 때 완료됩니다. 오류는 닫을 때 프로그램에 보고됩니다. Google Drive 저장 공간이 가득 차면 `No space left on device`, 권한을 잃으면 `Permission denied`가 나타납니다.
- `df`와 파일 관리자에 표시되는 여유 공간은 Google Drive 저장 용량 할당량입니다.
- Google Drive가 변경을 거부하면 상태에 "폴더의 변경 사항이 Google Drive에 반영되지 않았습니다: …"와 함께 원인이 표시됩니다.

## 인터페이스

| 명령 | 결과 |
|---|---|
| `argvus-connect` | ARGVUS에서 선택한 인터페이스를 엽니다(아래 섹션 참조). 그 선택이 없으면 디스플레이가 있을 때 GTK 창을, 없으면 터미널 인터페이스를 엽니다. |
| `argvus-connect --gui` | GTK 창을 엽니다. 창은 ARGVUS 제어 센터와 같은 크기인 `1380 × 840`으로 열립니다. ARGVUS에서는 화면 가운데에 떠 있는 형태로 표시됩니다. |
| `argvus-connect --tui` | 터미널 인터페이스를 엽니다. 터미널 밖에서 시작하면 ARGVUS가 설치되어 있을 때 `argvus tui-terminal`을 통해 터미널 창을 엽니다. |
| `argvus-connect status [--json]` | 계정, 마운트, 액세스, 업데이트, 캐시를 보여 줍니다. `--json`은 상태를 JSON으로 출력합니다. |
| `argvus-connect configure` | Google 클라이언트를 설정합니다(`--client-id`와 `--client-secret`, 또는 `--credentials-file`). |
| `argvus-connect login` | Google Drive에 로그인하고 결과를 기다립니다. |
| `argvus-connect logout` | 로그아웃합니다. |
| `argvus-connect mount`, `unmount` | 폴더를 마운트하거나 마운트 해제합니다. |
| `argvus-connect sync` | Google Drive의 변경 사항을 지금 확인합니다. |
| `argvus-connect clear-cache` | 내려받은 파일 블록을 삭제합니다. |

`--gui`와 `--tui`는 함께 쓸 수 없습니다. 같은 명령을 같은 인수와 함께 `argvus connect`로도 쓸 수 있습니다(예: `argvus connect --tui`, `argvus connect sync`).

ARGVUS Connect 창은 한 번에 하나만 실행됩니다. `argvus-connect --gui`는 새 창을 여는 대신 이미 열린 창에 포커스를 줍니다. Hyprland에서는 창이 앞으로 나오고 Hyprland가 해당 작업 공간으로 전환합니다. Hyprland 밖에서는 두 번째 실행이 실행 중인 창으로 전달됩니다. 터미널 밖에서(메뉴나 키 바인딩 등으로) 시작한 `--tui`는 열려 있는 ARGVUS Connect 터미널 창에 포커스를 줍니다. 없으면 새 창을 열며, `$XDG_RUNTIME_DIR`의 잠금 파일 `argvus-connect-tui.lock`이 빠르게 두 번 시작될 때 창이 두 개 열리는 것을 막습니다. Hyprland 밖에서는 열린 터미널 창을 감지하지 못하므로 나중의 실행은 다른 창을 엽니다. 터미널 안에서 시작한 `--tui`는 그 터미널에서 실행되며 검사하지 않습니다.

창과 터미널 인터페이스는 같은 상태를 보여 주고 같은 작업을 제공합니다. 상태에는 **액세스** 행이 있으며, 값은 "읽기 및 쓰기" 또는 "읽기 전용"입니다. 새로 로그인해야 하는 읽기 전용 로그인은 "읽기 전용"와 두 번째 줄 "다시 로그인하고 파일 변경을 허용하세요"를 표시합니다.

### 인터페이스 선택

`--gui` 또는 `--tui` 없이 `argvus-connect`(및 `argvus connect`)를 실행하면 ARGVUS Control Center > Appearance > Application Style > Application Interfaces > ARGVUS Connect에서 선택한 인터페이스가 열립니다. 선택은 `/appearance/application_interfaces/connect`에 `gui` 또는 `tui`로 저장되며, 기본값은 창입니다. ARGVUS 부동 창 모드에서는 터미널 애플리케이션이 허용되지 않으므로 창이 항상 열립니다. 디스플레이가 없으면 터미널 인터페이스가 열립니다. ARGVUS가 설치되지 않은 경우 디스플레이가 있으면 창이 열립니다. `--gui`와 `--tui`는 항상 이 선택보다 우선합니다.

### 레이아웃

창과 터미널 인터페이스는 같은 레이아웃을 사용합니다.

헤더 아래에는 상태를 요약하는 제목이 있습니다.
왼쪽에는 **연결** 섹션(계정, 폴더, 액세스)과 **활동 및 캐시** 섹션(업데이트, 사용량 막대가 있는 캐시)이 있습니다.
오른쪽에는 카드 그리드인 **작업** 섹션이 있습니다. 첫 번째 작업은 전체 너비를 차지하고, 나머지는 한 줄에 두 개씩 표시됩니다.
아래에는 **구성** 섹션(세션과 함께 시작, Google 클라이언트 설정)이 있고, **로그아웃**은 빨간색으로 단독 표시됩니다.

네 개의 화살표 키로 카드 사이를 이동합니다. 터미널 인터페이스는 `h`, `j`, `k`, `l`도 받습니다. Enter는 선택한 카드를 실행하고, F5는 새로 고침하며, Esc는 닫습니다. 좁은 터미널은 상태를 작업 위에 표시합니다. 짧은 터미널은 카드 설명을 숨기고, 선택한 카드가 보이도록 스크롤합니다.

## 세션과 함께 시작

창과 터미널 인터페이스는 **Start with the session**을 제공합니다. 이 옵션은 systemd 사용자 유닛 `argvus-connect.service`를 사용 설정합니다. 사용 설정되어 있으면 로그인할 때 폴더가 마운트됩니다. **Do not start with the session**은 유닛을 사용 해제합니다. 사용 설정하지 않아도, 인터페이스나 명령이 필요로 할 때 백그라운드 서비스가 시작됩니다.

## 로그아웃, 마운트 해제, 캐시

- **Sign out**은 폴더를 마운트 해제하고, 키링에 저장된 로그인 정보를 삭제하며, 캐시와 인덱스 스냅샷을 지웁니다. ARGVUS Connect는 Google에 승인을 취소하라고 요청하지 않습니다.
- **Unmount**는 파일 관리자에서 폴더를 제거합니다. 파일은 Google Drive에 그대로 남습니다. 폴더 안의 파일이 열려 있으면 폴더는 즉시 분리되고, 열린 파일은 닫힐 때까지 계속 읽을 수 있습니다. 폴더가 여전히 제자리에 있으면 마운트 해제는 파일이 아직 열려 있다고 알립니다. 파일을 닫은 뒤 다시 마운트 해제하세요. 쓰는 중인 파일은 마운트 해제 시 마지막 변경 사항이 사라집니다.
- **Clear cache**는 내려받은 복사본을 삭제합니다. 다시 열면 다시 내려받습니다.

캐시와 인덱스 스냅샷은 `$XDG_CACHE_HOME/argvus/connect`(기본값 `~/.cache/argvus/connect`)에 저장됩니다. 캐시는 최대 `cache.limit_mib` MiB의 파일 블록을 보관합니다. 임시 파일이 필요한 진행 중 업로드는 같은 디렉터리의 `uploads` 하위 폴더에 보관됩니다.

## 설정

설정 파일은 `$XDG_CONFIG_HOME/argvus/connect/config.toml`(기본값 `~/.config/argvus/connect/config.toml`)입니다. OAuth 클라이언트가 들어 있으므로 비공개(모드 0600)입니다. 백그라운드 서비스가 이 파일을 씁니다. 창, 터미널 인터페이스, 명령줄은 서비스를 통해 설정을 바꿉니다.

```toml
version = 1

[google]
client_id = "YOUR_CLIENT_ID.apps.googleusercontent.com"
client_secret = "YOUR_CLIENT_SECRET"

[mount]
# path = "/home/you/Google Drive"   # empty: ~/Google Drive
automount = true
read_only = false

[cache]
limit_mib = 2048

[sync]
poll_interval_seconds = 60
```

| 키 | 기본값 | 의미 |
|---|---|---|
| `google.client_id`, `google.client_secret` | 비어 있음 | 자신의 OAuth 클라이언트(Desktop app). |
| `mount.path` | `~/Google Drive` | 마운트 지점. 절대 경로여야 합니다. |
| `mount.automount` | `true` | 로그인된 계정으로 서비스가 시작될 때 드라이브를 마운트합니다. |
| `mount.read_only` | `false` | `true`이면 계정에 쓰기 권한이 있어도 폴더를 읽기 전용으로 유지합니다. |
| `cache.limit_mib` | `2048` | 내려받은 파일 블록에 쓸 디스크 공간(MiB). 최소값은 64입니다. |
| `sync.poll_interval_seconds` | `60` | 원격 변경 확인 사이의 간격(초). 최소값은 15입니다. |

새로 고침 토큰은 이 파일에 없습니다. GNOME Keyring 같은 Secret Service 키링에 저장됩니다.

## 문제 해결

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). 브라우저에서 선택한 Google 계정이 테스트 사용자가 아닙니다. **Audience** > **Test users**에 추가하거나 앱을 게시한 뒤, `argvus-connect login`을 다시 실행하세요.
- **매주 로그아웃됨.** 앱이 **Testing** 상태이며, Google은 7일 후 로그인을 만료시킵니다. `argvus-connect login`으로 다시 로그인하거나, 앱을 게시(**Audience** > **Publish app**)하세요.
- **"Google hasn't verified this app" 경고.** 직접 만든 앱이라면 프로덕션 모드에서도 예상되는 동작입니다. **Advanced**를 선택한 뒤 개인적으로 사용한다면 계속 진행하세요.
- **쓰기가 "Read-only file system"으로 실패함.** 계정이 읽기 전용 권한으로 로그인되었거나 `mount.read_only`가 `true`입니다. `argvus-connect login`으로 다시 로그인하여 파일 변경을 허용하거나, `[mount]` 섹션에서 `read_only = false`로 설정하세요. `argvus-connect status`에서 "액세스" 행을 확인할 수 있습니다.
- **모든 프로그램에서 폴더가 비어 있음**(Nautilus, yazi, superfile, `ls`). 서비스가 마운트되어 있지 않습니다. 보통 구성되지 않았거나("설정된 Google 클라이언트 없음" 상태, 또는 `~/.config/argvus/connect/config.toml` 없음) 로그인되지 않은 경우입니다. `argvus-connect status`를 실행하세요. `argvus-connect configure --credentials-file <파일>`로 클라이언트를 구성한 뒤 `argvus-connect login`을 실행하세요. yazi, superfile 같은 터미널 파일 관리자는 다른 디렉터리와 마찬가지로 이 폴더를 다룹니다.
- **복사하거나 저장할 때 "No space left on device".** Google Drive 저장 공간이 가득 찼습니다. Google Drive의 공간을 확보하거나 휴지통을 비운 뒤 파일을 다시 복사하세요.
- **쓸 때 "Permission denied".** 로그인이 더 이상 변경을 허용하지 않습니다. `argvus-connect login`을 다시 실행하세요.
- **로그인 중 Google이 권한마다 체크박스를 표시합니다.** ARGVUS Connect가 Google Drive 파일을 보고, 편집하고, 만들고, 삭제할 수 있도록 하는 권한을 체크하세요. 그렇지 않으면 **액세스**가 **읽기 전용**로 남습니다. 체크한 뒤 `argvus-connect login`을 다시 실행하세요.
- **"A change in the folder did not reach Google Drive: …"(폴더의 변경 사항이 Google Drive에 반영되지 않았습니다).** Google Drive가 폴더에서 한 변경을 거부했습니다. 메시지에 원인이 나옵니다. 원인을 해결한 뒤 변경을 다시 하세요.
- **폴더를 삭제할 때 "Directory not empty".** 빈 폴더만 삭제할 수 있습니다. 먼저 안의 파일을 삭제하세요.
- **"Files … are still open"(열린 파일 있음), 또는 마운트 해제 시 "Device or resource busy".** 프로그램이 폴더의 파일을 사용하고 있습니다. 파일을 닫고 다시 마운트 해제하세요.
- **마운트할 때 "is not empty".** 마운트 지점에 이미 파일이 있습니다. 그 폴더를 옮기거나 비우거나, `mount.path`를 다른 디렉터리로 설정하세요.
- **"Google Drive cannot be reached"(Google Drive에 연결할 수 없음).** 네트워크 연결을 확인한 뒤 `argvus-connect sync`를 실행하세요.
- **"The cache cannot be used"(캐시를 사용할 수 없음).** `argvus-connect clear-cache`를 실행하세요. 계속되면 `$XDG_CACHE_HOME/argvus/connect`의 여유 디스크 공간을 확인하세요.
- **서비스 로그.** `journalctl --user -u argvus-connect.service`를 실행하세요.
