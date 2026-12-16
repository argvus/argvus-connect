---
title: ARGVUS Connect
description: 在 Linux 桌面上通过 FUSE 将 Google 云端硬盘挂载为只读文件夹。
---

# ARGVUS Connect

ARGVUS Connect 在 Linux 桌面上将您的 Google 云端硬盘显示为一个文件夹。该文件夹通过 FUSE3 挂载，且为只读：您可以打开、读取和复制其中的文件，但写入时会失败，并提示 `Read-only file system`。本版本不包括文件上传和双向同步。

ARGVUS Connect 是一个独立的可选项目。它不需要 ARGVUS 桌面，但可以与其配合使用：安装 `argvus` 后，`argvus connect` 会启动 ARGVUS Connect，并且它会跟随 ARGVUS 的主题和语言。

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## 限制

- 文件夹为只读。不支持上传、编辑、删除和创建新文件夹。
- 不支持 Google 相册。自 2025 年 3 月 31 日起，Google Photos Library API 只允许访问应用自身创建的媒体，因此无法挂载整个相册库。
- Google 文档、表格和幻灯片会显示为链接文件，在浏览器中打开（请参阅下文的文件夹部分）。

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
4. 进入 **Data Access** > **Add or remove scopes**，添加 `https://www.googleapis.com/auth/drive.readonly`（显示为 Google Drive API，`.../auth/drive.readonly`），然后选择 **Update** 和 **Save**。这是受限范围：ARGVUS Connect 只读取文件。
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

## 文件夹

- 默认挂载点为 `~/Google Drive`。若要使用其他绝对路径，请在配置中设置 `mount.path`。文件夹不存在时会自动创建。非空目录会被拒绝，因为其中的文件会被隐藏。
- 写入文件夹会失败，并提示 `Read-only file system`。
- Google 文档、表格、幻灯片及其他 Google 原生文件会显示为 `.desktop` 链接文件，例如 `Plan.desktop`。打开它会在浏览器中打开该文档。没有网页链接的原生文件和回收站中的文件不会显示。
- 文件名中的 `/` 会显示为 `／`（全角斜杠）。同一文件夹中两个项目重名时，第二个会加上编号，例如 `报告 (2).pdf`；文件夹或没有扩展名的名称则为 `Photos (2)`。重启后编号保持不变。
- Google 云端硬盘的变化默认每 60 秒检查一次。窗口或终端界面中的 **Check for changes**，或 `argvus-connect sync`，会立即检查。

## 界面

| 命令 | 结果 |
|---|---|
| `argvus-connect` | 有显示环境时打开 GTK 窗口，否则打开终端界面。 |
| `argvus-connect --gui` | 打开 GTK 窗口。窗口以 `1380 × 840` 打开，与 ARGVUS 控制中心的尺寸相同；在 ARGVUS 中，窗口为浮动并居中显示在屏幕上。 |
| `argvus-connect --tui` | 打开终端界面。在终端之外启动时，若已安装 ARGVUS，则通过 `argvus tui-terminal` 打开一个终端窗口。 |
| `argvus-connect status [--json]` | 显示账户、挂载、更新和缓存。`--json` 以 JSON 格式输出状态。 |
| `argvus-connect configure` | 设置 Google 客户端（`--client-id` 与 `--client-secret`，或 `--credentials-file`）。 |
| `argvus-connect login` | 登录 Google 云端硬盘并等待结果。 |
| `argvus-connect logout` | 退出登录。 |
| `argvus-connect mount`、`unmount` | 挂载或卸载文件夹。 |
| `argvus-connect sync` | 立即检查 Google 云端硬盘的变化。 |
| `argvus-connect clear-cache` | 删除已下载的文件块。 |

`--gui` 和 `--tui` 不能同时使用。相同的命令也可以以 `argvus connect` 的形式使用，并接受相同的参数，例如 `argvus connect --tui` 或 `argvus connect sync`。

窗口和终端界面显示相同的状态，并提供相同的操作。

## 随会话启动

窗口和终端界面提供 **Start with the session** 选项，它会启用 systemd 用户单元 `argvus-connect.service`。启用后，登录时会挂载该文件夹。**Do not start with the session** 会禁用该单元。未启用时，后台服务会在某个界面或命令需要时启动。

## 退出登录、卸载和缓存

- **Sign out**（退出登录）会卸载文件夹，从密钥环中删除已保存的登录信息，并清除缓存和索引快照。ARGVUS Connect 不会请求 Google 撤销授权。
- **Unmount**（卸载）会从文件管理器中移除该文件夹。文件仍保留在 Google 云端硬盘中。如果文件夹中有文件处于打开状态，文件夹会立即分离，已打开的文件在关闭前仍可读取。如果文件夹仍保留在原位，卸载操作会提示文件仍处于打开状态：请关闭这些文件，然后再次卸载。
- **Clear cache**（清除缓存）会删除已下载的副本。下次打开时会重新下载。

缓存和索引快照保存在 `$XDG_CACHE_HOME/argvus/connect` 中（默认为 `~/.cache/argvus/connect`）。缓存最多保留 `cache.limit_mib` MiB 的文件块。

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
| `cache.limit_mib` | `2048` | 已下载文件块可使用的磁盘空间，单位 MiB。最小值为 64。 |
| `sync.poll_interval_seconds` | `60` | 两次远程变化检查之间的秒数。最小值为 15。 |

刷新令牌不在此文件中，而是保存在 Secret Service 密钥环中，例如 GNOME Keyring。

## 故障排除

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied)。浏览器中选择的 Google 账户不是测试用户。请将其添加到 **Audience** > **Test users**，或发布应用，然后重新运行 `argvus-connect login`。
- **每周都会退出登录。** 应用处于 **Testing** 状态，Google 会在 7 天后使登录失效。请使用 `argvus-connect login` 重新登录，或发布应用（**Audience** > **Publish app**）。
- **“Google hasn't verified this app”警告。** 对于您自己创建的应用，这是正常现象，正式版中也是如此。选择 **Advanced**，个人使用时可以继续。
- **“No keyring service is running”（没有正在运行的密钥环服务）。** 请安装并启动 `gnome-keyring` 或其他 Secret Service 提供程序，然后重新登录。如果密钥环已锁定（“密钥环已锁定”），请先解锁，然后重试。
- **“Files … are still open”（文件仍处于打开状态），或卸载时出现“Device or resource busy”。** 有程序正在使用文件夹中的某个文件。请关闭该程序，然后再次卸载。
- **挂载时出现“is not empty”。** 挂载点中已有文件。请移动或清空该文件夹，或将 `mount.path` 设置为其他目录。
- **“Google Drive cannot be reached”（无法连接 Google 云端硬盘）。** 请检查网络连接，然后运行 `argvus-connect sync`。
- **“The cache cannot be used”（无法使用缓存）。** 运行 `argvus-connect clear-cache`。如果问题仍然存在，请检查 `$XDG_CACHE_HOME/argvus/connect` 中的可用磁盘空间。
- **服务日志。** 运行 `journalctl --user -u argvus-connect.service`。
