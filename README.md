# QuotaMaestro · 额度指挥家（原 Codex Usage Overlay）

[![GitHub Release](https://img.shields.io/github/v/release/SeptYagu/codex-usage-overlay?color=3b82f6&logo=github)](https://github.com/SeptYagu/codex-usage-overlay/releases/latest)
[![CI](https://github.com/SeptYagu/quota-maestro/actions/workflows/ci.yml/badge.svg)](https://github.com/SeptYagu/quota-maestro/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-10b981.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows-0078D6?logo=windows)](https://github.com/SeptYagu/codex-usage-overlay/releases/latest)

简体中文 · [English](README.en.md)

一个始终置顶的 Windows 小悬浮窗，显示 AI 编程工具还剩多少额度。支持 **Codex**、**Claude Code**、**Antigravity** 和 **DSH Codex 订阅**，显示 5 小时和每周剩余额度、重置倒计时、消耗速度和用量历史，并可在额度耗尽前暂停或拦截请求。

## 功能

- **剩余额度一目了然**：按颜色区分 5 小时和每周剩余百分比，显示重置倒计时、可选的消耗速度（%/h），以及来源提供的余额。
- **同时监控多个来源**：所有已启用的来源都在后台监控。点击来源图标切换，或让浮窗自动轮播。
- **额度不足时保护**：Codex 发送协作式暂停请求；Claude Code 和 Antigravity 通过钩子拒绝新请求。各来源阈值独立设置。
- **重置通知**：每个额度可单独提醒，使用 Windows 提示音或自选音频文件。
- **用量历史**：时间折线、每日消耗和历次额度窗口，只保存在本机。
- **浮窗贴边与鼠标穿透**：可贴边收成两条细额度条，也可让点击传到下方窗口。
- 支持简体中文、繁体中文、英文和俄文。

## 安装

本仓库用于 QuotaMaestro 的开发。现行 Windows 版仍从原项目下载和更新。 从[发布页](https://github.com/SeptYagu/codex-usage-overlay/releases/latest)下载最新版本。每个版本提供 NSIS 安装程序（`-setup.exe`）、MSI 安装包和便携 ZIP：

- `x64` 适用于常见的 Intel/AMD 电脑，`arm64` 适用于 Snapdragon 等 ARM 电脑。
- 便携版解压后运行 `CodexUsageOverlay.exe`。
- `SHA256SUMS.txt` 包含全部安装包的校验值。

需要 Windows 10 或 11、WebView2，以及至少一个已安装并登录的受支持来源。

**更新**：有新版本时托盘菜单会提示，点击状态行即可安装。可在设置 → 通用中开启自动检查，以及在退出时自动安装更新；开启“更新时包含预览版”可同时收到预览版。每个副本只更新到同一架构的安装包；在 ARM 电脑上已安装 x64 版时，安装一次 ARM64 版即可改用原生版本，设置和历史都会保留。

QuotaMaestro 界面使用新名称。Windows 安装列表、便携可执行文件、钩子名称及 `%LOCALAPPDATA%\CodexUsageOverlay` 数据目录沿用原名称，供旧用户继续使用同一份安装、设置和历史。

## 使用浮窗

- 左键**拖动**浮窗；**右键**打开菜单：刷新、设置、用量历史、隐藏、退出。
- **托盘图标**：左键显示或隐藏浮窗，右键打开托盘菜单。图标是当前来源的额度环，悬停提示显示具体数值。
- 点击浮窗开头的图标**切换来源**。“自动轮播额度”（设置 → 额度轮播）每 3–30 秒轮换所选来源，鼠标悬停或操作时暂停。
- **自动贴边隐藏**：把浮窗拖到屏幕边缘会收成两条额度条，悬停时展开，支持多显示器。“贴边额度条显示 10% 刻度”为收起的额度条加上刻度。
- **鼠标穿透悬浮窗**：鼠标操作落到浮窗下方的窗口；可随时从托盘菜单关闭。
- **外观**可在设置 → 浮窗中调整，包括“分组胶囊”和“指标堆叠”布局、100%–250% 缩放、背景透明度和显示内容。

### 切换主题

打开 **设置 → 浮窗 → 外观 → 主题**。默认的 **跟随 Windows** 使用系统的默认应用模式。选择 **浅色** 或 **深色** 可固定外观。

切换会立即应用到悬浮窗、设置、用量历史和托盘菜单，也会改变设置和用量历史的标题栏。重新启动后会保留选择。

主题选项在 `v1.11.1` 之后加入。可在[版本历史](CHANGELOG.md)中查看发布状态。

## 设置

从托盘或浮窗右键菜单打开设置。左侧边栏先是应用级页面：

- **通用**：语言、开机自启和更新。
- **浮窗**：外观、显示内容和行为。
- **额度轮播**
- **用量历史**

然后每个来源一页，分为四节：

- **监控**：开关、连接和刷新间隔。
- **保护**：暂停或拦截阈值。
- **显示**：所选来源的 5 小时消耗速度估算，可选经典、加权或个性化（实验性）。估算需要新鲜、连续的额度样本。每周额度显示剩余量、重置时间和历史。
- **通知**：重置提醒和提示音。

改动即时生效。

## 来源

### Codex

通过本机 Codex 应用的 `app-server`（`account/rateLimits/read`）读取额度。不读取或保存 `auth.json`，不修改 Codex 安装文件。会在 `PATH`、CLI 和 Microsoft Store 版中查找 Codex；如在其他位置，可设置 `CODEX_CLI_PATH`。

“额度不足时暂停 Codex”（默认关闭）：5 小时或每周额度达到阈值（默认 5% 和 2%）时，向当前 Codex 会话发送暂停请求；接近阈值时每 15 秒检查一次。5 小时和每周的暂停文案可分别编辑。暂停依赖 Codex 配合：请求被接收不代表正在进行的工作已经停止；设置中会分别显示已接收和已确认的结果。

### Claude Code

1. 在 Claude 页面点击“连接 Claude Code”。这会把附带的 `claude-usage-bridge.exe` 注册为 Claude Code 的状态栏，并在 `~/.claude/settings.json`（遵循 `CLAUDE_CONFIG_DIR`）中添加两个钩子。原文件会备份一次为 `settings.json.codex-overlay.bak`；原有状态栏通过助手继续显示，“断开连接”会恢复它。
2. 之后，只要使用**终端 `claude` CLI**（Claude Code 2.1.80 或更高版本，Pro 或 Max 套餐），额度就会更新。此模式下浮窗不读取凭据，也不发起网络请求。
3. 如需在使用桌面版或 IDE 扩展时也能读取，开启“使用 Claude 登录实时读取额度”。浮窗最多每分钟请求一次 Claude Code `/usage` 背后的接口，使用终端 CLI 保存在 `~/.claude/.credentials.json` 中的登录。令牌每次请求时读取，不会保存、记录或发送到其他地方。该接口未公开，可能变化。桌面版的登录不会共享，请先在终端用 `claude` → `/login` 登录一次。

Claude Code 会自行续期登录。浮窗发现登录已过期时，会请 Claude Code 续期（运行 `claude plugin list`，必要时再运行 `claude doctor`，最多每十分钟一次），不消耗额度，浮窗也从不写入凭据。每次登录还有一个在登录时设定的最终截止时间，过期后只能重新 `/login`：浮窗会提前约三天提醒；过期后在浮窗上显示琥珀色标记、调暗上次读数，并弹出通知提示运行 `/login`。

“额度不足时拦截 Claude Code 请求”：任一额度达到或低于阈值时，钩子拒绝新的提问和工具调用，Claude Code 会显示原因。

卸载前请先断开连接，否则 Claude Code 会继续调用已删除的助手。

### Antigravity

默认通过 Antigravity CLI（`agy /usage`）实时读取额度。可选择监控额度池：

- 自动：随当前模型切换。
- Gemini
- Argon
- 第三方（Claude / GPT）

“连接 Antigravity”会安装附带的 `antigravity-usage-bridge.exe`，用于从状态栏读取额度并添加 `PreInvocation` 钩子；有了该钩子，“额度不足时拦截 Antigravity 请求”会在达到阈值时阻止新的模型请求。Antigravity 报告 AI Credits 时可一并显示。

### DSH Codex 订阅

开启 DSH 监控后，浮窗会寻找运行中的 DSH Desktop，通过其自带 CLI 配置随包适配层，并读取当前活动订阅账户。Windows 默认配置下无需手动安装插件或配对。暂停保护只发送给你明确选择的会话。详见 [DSH 主动连接与行为边界](docs/dsh-subscription.md) 和[适配层协议](integrations/dsh-bridge/README.md)。

## 用量历史

从托盘菜单、浮窗右键菜单或设置中打开“用量历史”。每个来源显示：

- 最近 24 小时至 90 天的时间折线，可显示剩余或已用额度，并标出重置和无读数时段；
- 每日消耗；
- 历次额度窗口表：已用峰值、是否触及上限、到达上限用时，以及重置时未用的额度。

读数只保存在本机。可在设置 → 用量历史中停止记录、清除历史，或选择保留期限：三个月、六个月、一年或全部保留（默认）。

## 数据与隐私

所有设置和状态保存在 `%LOCALAPPDATA%\CodexUsageOverlay\`，用量历史位于其 `history\` 子目录，每个来源每月一个文件。自定义音效文件保留在你选择的位置。

网络方面，浮窗只访问 Anthropic 的用量接口（Claude 实时读取时）和本项目的 GitHub 发布页（检查更新时）；其余都通过各来源的本机工具完成。不发送任何遥测数据。

## 开发

需要 Node.js 22、当前稳定版 Rust 工具链和 Windows 上的 Tauri 构建依赖。

```powershell
npm ci
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml --workspace --locked
npm run tauri dev
```

推送 `v` 标签后，GitHub 的 **Release overlay** 工作流负责构建、签名和发布。步骤见 [RELEASING.md](RELEASING.md)，版本历史见 [CHANGELOG.md](CHANGELOG.md)。

## 开源协议

[MIT](LICENSE)。来源图标取自 Simple Icons（Claude，CC0）和 LobeHub Icons（OpenAI，MIT），商标归各自所有者。

反馈邮箱：septwind@agent.qq.com
