---
title: ARGVUS Connect
description: 在 Linux 桌面上通过 FUSE 将 Google 云端硬盘挂载为可读写的文件夹。
---

# ARGVUS Connect

ARGVUS Connect 在 Linux 桌面上将您的 Google 云端硬盘显示为一个文件夹。该文件夹通过 FUSE3 挂载，并接受更改：您可以打开和复制其中的文件，复制新文件进去，编辑和覆盖文件，创建文件夹，重命名和移动文件及文件夹，以及删除它们。更改会直接发送到 Google 云端硬盘。删除会将项目移入 Google 云端硬盘的回收站。没有离线副本，也没有双向同步：在其他地方所做的更改会在定期检查后出现在文件夹中。

ARGVUS Connect 是一个独立的可选项目。它不需要 ARGVUS 桌面，但可以与其配合使用：安装 `argvus` 后，`argvus connect` 会启动 ARGVUS Connect，并且它会跟随 ARGVUS 的主题和语言。

```bash
argvus-connect                  # the interface chosen in ARGVUS, or the window
argvus-connect --gui            # window
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## 限制

- 不支持 Google 相册。自 2025 年 3 月 31 日起，Google Photos Library API 只允许访问应用自身创建的媒体，因此无法挂载整个相册库。
- Google 文档、表格和幻灯片会显示为链接文件，在浏览器中打开（请参阅下文的文件夹部分）。可以重命名、移动和删除到回收站，但无法通过文件夹编辑其内容。
- 对于一个顺序写入的、大于 8 MiB 的文件，如果程序回写已发送到 Google 云端硬盘的字节，会收到 I/O 错误。
- `fsync` 不会强制上传。上传在程序关闭文件时进行。
- 权限和所有者更改（`chmod`、`chown`）会成功返回，但会被忽略，因为 Google 云端硬盘不保存这些信息。
- 如果在文件仍在写入时卸载文件夹，该文件的最后一次更改会丢失。
- 不支持离线访问更改，也不支持双向同步。

## 软件包

| 软件包 | 必需 | 提供内容 |
|---|---|---|
| `argvus-connect` | 是 | `argvus-connect` 命令、窗口、终端界面、后台服务和桌面入口。依赖 `dbus`、`fuse3`、`gtk4`、`glib2`、`hicolor-icon-theme`、`xdg-utils`、`gcc-libs` 和 `glibc`。不需要 ARGVUS 桌面。 |
| `argvus` | 可选 | `argvus connect` 命令，以及 ARGVUS 的主题和语言。 |
| `gnome-keyring` | 可选，推荐 | 保存 Google 登录信息。任何 Secret Service 提供程序均可使用。 |

```bash
sudo pacman -S argvus-connect
```

未安装 `argvus-connect` 时，`argvus connect` 会停止运行并显示安装命令。

## 设置 Google 客户端

ARGVUS Connect 不附带 Google 客户端。每位用户都需要在自己的 Google Cloud 项目中，通过 **Google Auth Platform** 创建一个 OAuth 客户端。Google Auth Platform 中的更改可能需要几分钟才能生效。

1. 打开 [Google Cloud 控制台](https://console.cloud.google.com/)，创建一个项目，或在页面顶部的项目选择器中选择现有项目。
2. 启用 Google Drive API：进入 **APIs & Services** > **Library**，搜索 **Google Drive API**，然后选择 **Enable**。
3. 打开 **Google Auth Platform**。如果项目还没有配置，请选择 **Get started**，并填写：
   - **App information**：应用名称（例如 "ARGVUS Connect"）和您的支持邮箱；
   - **Audience**：**External**；
   - **Contact information**：您的邮箱地址。

   接受用户数据政策，然后选择 **Create**。
4. 进入 **Data Access** > **Add or remove scopes**，添加 `https://www.googleapis.com/auth/drive`（显示为 Google Drive API，`.../auth/drive`），然后选择 **Update** 和 **Save**。这是受限范围，它授予 ARGVUS Connect 对 Google 云端硬盘中文件的读写权限。如果列表中已有 `https://www.googleapis.com/auth/drive.readonly`，可以保留；允许更改的是完整范围。
5. 在 **Audience** 中选择应用的发布方式，有两个选项：
   - **Testing**（默认）：在 **Test users** 下选择 **Add users**，添加您将用来登录的确切 Google 账户。只有列出的账户可以登录。Google 会在 7 天后使处于 Testing 状态的应用的登录失效，因此您需要每周重新登录。
   - **In production**：选择 **Publish app**。无需测试用户，登录也不会每周失效。由于 Google 尚未验证该应用，浏览器会显示 "Google hasn't verified this app"：选择 **Advanced**，进入应用并允许访问。仅供个人使用时，无需验证。
6. 进入 **Clients** > **Create client**，将 **Application type** 设为 **Desktop app**，输入任意名称，然后选择 **Create**。通过对话框中的下载按钮，或稍后在客户端列表中下载客户端的 JSON 文件。
7. 通过以下任一方式将客户端交给 ARGVUS Connect：

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

在窗口中，使用 **设置 Google 客户端**，然后选择 **导入客户端文件**，或者直接粘贴客户端 ID 和密钥。更换客户端会让您退出登录，因为登录信息属于签发它的那个客户端。然后按下一节所述，使用 `argvus-connect login` 登录。

## 登录并挂载

```bash
argvus-connect login
```

该命令会显示登录地址；如果有显示环境，还会在浏览器中打开它。登录在 `127.0.0.1` 上提供的页面中完成。命令会等待结果。未完成的登录会在五分钟后自动停止。

登录成功后，如果启用了 `mount.automount`（默认启用），Google 云端硬盘会挂载到 `~/Google Drive`。您也可以手动挂载和卸载：

```bash
argvus-connect mount
argvus-connect unmount
```

在支持写入之前登录的账户只有读取权限。文件夹保持只读，**访问权限**行的值显示为 **只读**，第二行为“请重新登录并允许更改您的文件”（`argvus-connect status` 会在值下方输出该行）。随后窗口和终端界面会再次提供 **Sign in**。请在 **Data Access** 中添加范围 `https://www.googleapis.com/auth/drive`（上文第 4 步），然后重新登录以启用写入。

使用**同一**账户重新登录（例如为了允许更改）会保留文件列表和缓存。如果之前已挂载，或启用了 `mount.automount`（默认），文件夹会以新权限重新挂载。使用**其他**账户登录则会替换全部内容。

## 文件夹

- 默认挂载点为 `~/Google Drive`。若要使用其他绝对路径，请在配置中设置 `mount.path`。文件夹不存在时会自动创建。非空目录会被拒绝，因为其中的文件会被隐藏。
- Google 文档、表格、幻灯片及其他 Google 原生文件会显示为 `.desktop` 链接文件，例如 `Plan.desktop`。打开它会在浏览器中打开该文档。没有网页链接的原生文件和回收站中的文件不会显示。
- 文件名中的 `/` 会显示为 `／`（全角斜杠）。同一文件夹中两个项目重名时，第二个会加上编号，例如 `报告 (2).pdf`；文件夹或没有扩展名的名称则为 `Photos (2)`。重启后编号保持不变。
- Google 云端硬盘的变化默认每 60 秒检查一次。窗口或终端界面中的 **Check for changes**，或 `argvus-connect sync`，会立即检查。

### 写入文件夹

- 您可以创建文件夹，将新文件复制到文件夹中，覆盖或编辑已有文件，重命名和移动文件及文件夹（包括在文件夹之间移动），以及删除文件和空文件夹。
- 删除会将项目移入 **Google 云端硬盘回收站**，可以从那里恢复。将文件重命名到已有文件上时，被替换的文件会被移入回收站。
- 非空文件夹无法删除。程序会收到 `Directory not empty`；请先清空该文件夹。
- 上传内容不会保留本地副本。从头到尾写入的文件（例如通过 `cp`、`rsync` 或文件管理器）会在写入时以 8 MiB 为单位分块发送到 Google 云端硬盘，且只使用内存；不超过 8 MiB 的文件会一直留在内存中直到关闭。只有当程序乱序写入或就地编辑已有文件时，内容才会保存在一个匿名的临时文件中，位于 `~/.cache/argvus/connect/uploads`，直到上传完成。该文件没有名称，即使发生崩溃也会被自动删除。
- 程序关闭文件时，上传即完成。错误会在关闭时报告给程序：Google 云端硬盘存储空间已满会返回 `No space left on device`，丢失权限则返回 `Permission denied`。
- `df` 和文件管理器显示的可用空间即为 Google 云端硬盘的存储配额。
- 如果 Google 云端硬盘拒绝某项更改，状态中会显示问题“文件夹中的更改未能同步到 Google 云端硬盘：…”，并附带原因。

## 界面

| 命令 | 结果 |
|---|---|
| `argvus-connect` | 打开在 ARGVUS 中选择的界面（见下一节）。没有该选择时，有显示环境则打开 GTK 窗口，否则打开终端界面。 |
| `argvus-connect --gui` | 打开 GTK 窗口。窗口以 `1380 × 840` 打开，与 ARGVUS 控制中心的尺寸相同；在 ARGVUS 中，窗口为浮动并居中显示在屏幕上。 |
| `argvus-connect --tui` | 打开终端界面。在终端之外启动时，若已安装 ARGVUS，则通过 `argvus tui-terminal` 打开一个终端窗口。 |
| `argvus-connect status [--json]` | 显示账户、挂载、访问权限、更新和缓存。`--json` 以 JSON 格式输出状态。 |
| `argvus-connect configure` | 设置 Google 客户端（`--client-id` 与 `--client-secret`，或 `--credentials-file`）。 |
| `argvus-connect login` | 登录 Google 云端硬盘并等待结果。 |
| `argvus-connect logout` | 退出登录。 |
| `argvus-connect mount`、`unmount` | 挂载或卸载文件夹。 |
| `argvus-connect sync` | 立即检查 Google 云端硬盘的变化。 |
| `argvus-connect clear-cache` | 删除已下载的文件块。 |

`--gui` 和 `--tui` 不能同时使用。相同的命令也可以以 `argvus connect` 的形式使用，并接受相同的参数，例如 `argvus connect --tui` 或 `argvus connect sync`。

同一时间只运行一个 ARGVUS Connect 窗口。`argvus-connect --gui` 会聚焦已打开的窗口，而不是再打开一个：在 Hyprland 中，该窗口会被置于前台，Hyprland 切换到它所在的工作区。在 Hyprland 之外，第二次启动会转交给正在运行的窗口。在终端之外启动的 `--tui`（例如从菜单或快捷键启动）会聚焦已打开的 ARGVUS Connect 终端窗口；若没有，则打开一个新窗口，并且 `$XDG_RUNTIME_DIR` 中的锁文件 `argvus-connect-tui.lock` 可防止两次快速启动打开两个窗口。在 Hyprland 之外无法检测已打开的终端窗口，因此之后的启动会再打开一个。在终端内启动的 `--tui` 会在该终端中运行，不做检查。

窗口和终端界面显示相同的状态，并提供相同的操作。状态中包含**访问权限**行，值为“读写”或“只读”。需要重新登录的只读登录会显示“只读”，第二行为“请重新登录并允许更改您的文件”。

### 选择界面

不带 `--gui` 或 `--tui` 时，`argvus-connect`（以及 `argvus connect`）会打开在 ARGVUS Control Center > Appearance > Application Style > Application Interfaces > ARGVUS Connect 中选择的界面。该选择以 `gui` 或 `tui` 的形式保存在 `/appearance/application_interfaces/connect` 中，默认为窗口。在 ARGVUS 的浮动窗口模式下，窗口始终会打开，因为该模式不允许终端应用。没有显示环境时打开终端界面。未安装 ARGVUS 时，有显示环境则打开窗口。`--gui` 和 `--tui` 始终优先于该选择。

### 布局

窗口和终端界面使用相同的布局：

标题栏下方是一行概括状态的标题。
左侧是 **连接** 部分（账号、文件夹、访问权限）和 **活动与缓存** 部分（更新，以及带使用量条的 缓存）。
右侧是 **操作** 部分，以卡片网格显示。第一个操作占满整行，其余每行两个。
下方是 **配置** 部分（随会话启动、设置 Google 客户端），以及单独显示、红色的 **退出登录**。

四个方向键在卡片之间移动，终端界面还支持 `h`、`j`、`k`、`l`。Enter 运行所选卡片，F5 刷新，Esc 关闭。窄终端会把状态显示在操作上方。短终端会隐藏卡片说明，并滚动以保持所选卡片可见。

## 随会话启动

窗口和终端界面提供 **Start with the session** 选项，它会启用 systemd 用户单元 `argvus-connect.service`。启用后，登录时会挂载该文件夹。**Do not start with the session** 会禁用该单元。未启用时，后台服务会在某个界面或命令需要时启动。

## 退出登录、卸载和缓存

- **Sign out**（退出登录）会卸载文件夹，从密钥环中删除已保存的登录信息，并清除缓存和索引快照。ARGVUS Connect 不会请求 Google 撤销授权。
- **Unmount**（卸载）会从文件管理器中移除该文件夹。文件仍保留在 Google 云端硬盘中。如果文件夹中有文件处于打开状态，文件夹会立即分离，已打开的文件在关闭前仍可读取。如果文件夹仍保留在原位，卸载操作会提示文件仍处于打开状态：请关闭这些文件，然后再次卸载。正在写入的文件在卸载时会丢失其最后的更改。
- **Clear cache**（清除缓存）会删除已下载的副本。下次打开时会重新下载。

缓存和索引快照保存在 `$XDG_CACHE_HOME/argvus/connect` 中（默认为 `~/.cache/argvus/connect`）。缓存最多保留 `cache.limit_mib` MiB 的文件块。需要临时文件的进行中上传，会保存在同一目录下的 `uploads` 子文件夹中。

## 配置

配置文件为 `$XDG_CONFIG_HOME/argvus/connect/config.toml`（默认为 `~/.config/argvus/connect/config.toml`）。由于其中包含您的 OAuth 客户端，该文件是私有的（权限模式 0600）。该文件由后台服务写入；窗口、终端界面和命令行通过该服务修改配置。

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

| 键 | 默认值 | 含义 |
|---|---|---|
| `google.client_id`、`google.client_secret` | 空 | 您自己的 OAuth 客户端（Desktop app）。 |
| `mount.path` | `~/Google Drive` | 挂载点。必须是绝对路径。 |
| `mount.automount` | `true` | 服务以已登录账户启动时挂载云端硬盘。 |
| `mount.read_only` | `false` | 设为 `true` 时，即使账户有写入权限，文件夹也保持只读。 |
| `cache.limit_mib` | `2048` | 已下载文件块可使用的磁盘空间，单位 MiB。最小值为 64。 |
| `sync.poll_interval_seconds` | `60` | 两次远程变化检查之间的秒数。最小值为 15。 |

刷新令牌不在此文件中，而是保存在 Secret Service 密钥环中，例如 GNOME Keyring。

## 故障排除

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied)。浏览器中选择的 Google 账户不是测试用户。请将其添加到 **Audience** > **Test users**，或发布应用，然后重新运行 `argvus-connect login`。
- **每周都会退出登录。** 应用处于 **Testing** 状态，Google 会在 7 天后使登录失效。请使用 `argvus-connect login` 重新登录，或发布应用（**Audience** > **Publish app**）。
- **“Google hasn't verified this app”警告。** 对于您自己创建的应用，这是正常现象，正式版中也是如此。选择 **Advanced**，个人使用时可以继续。
- **写入时出现“Read-only file system”。** 账户是以只读权限登录的，或者 `mount.read_only` 为 `true`。请使用 `argvus-connect login` 重新登录并允许更改您的文件，或在 `[mount]` 部分设置 `read_only = false`。`argvus-connect status` 会显示“访问权限”行。
- **所有程序中文件夹都是空的**（Nautilus、yazi、superfile、`ls`）。服务没有挂载。通常是未配置（状态显示“未设置 Google 客户端”，或缺少 `~/.config/argvus/connect/config.toml`）或尚未登录。请运行 `argvus-connect status`。使用 `argvus-connect configure --credentials-file <文件>` 配置客户端，然后运行 `argvus-connect login`。yazi、superfile 等终端文件管理器会像处理其他目录一样处理该文件夹。
- **复制或保存时出现“No space left on device”。** Google 云端硬盘存储空间已满。请释放 Google 云端硬盘的空间或清空回收站，然后重新复制文件。
- **写入时出现“Permission denied”。** 登录不再允许更改。请重新运行 `argvus-connect login`。
- **登录时 Google 会为每项权限显示一个复选框。** 请勾选允许 ARGVUS Connect 查看、编辑、创建和删除 Google Drive 文件的权限。否则 **访问权限** 会保持 **只读**。勾选后请重新运行 `argvus-connect login`。
- **“A change in the folder did not reach Google Drive: …”（文件夹中的更改未能同步到 Google 云端硬盘）。** Google 云端硬盘拒绝了在文件夹中所做的更改。消息中会给出原因。请解决后重新进行更改。
- **删除文件夹时出现“Directory not empty”。** 只能删除空文件夹。请先删除其中的文件。
- **卸载时出现“Files … are still open”（文件仍处于打开状态）或“Device or resource busy”。** 有程序正在使用文件夹中的某个文件。请关闭该程序，然后再次卸载。
- **挂载时出现“is not empty”。** 挂载点中已有文件。请移动或清空该文件夹，或将 `mount.path` 设置为其他目录。
- **“Google Drive cannot be reached”（无法连接 Google 云端硬盘）。** 请检查网络连接，然后运行 `argvus-connect sync`。
- **“The cache cannot be used”（无法使用缓存）。** 运行 `argvus-connect clear-cache`。如果问题仍然存在，请检查 `$XDG_CACHE_HOME/argvus/connect` 中的可用磁盘空间。
- **服务日志。** 运行 `journalctl --user -u argvus-connect.service`。
