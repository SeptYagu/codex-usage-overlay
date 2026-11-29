# QuotaMaestro 升级验收矩阵

## 旧公开版样本（2026-11-29）

| 用途 | 版本与源码提交 | 发布时间（UTC） | 实际发布的 Windows 架构 | 发布清单 | 校验文件 |
| --- | --- | --- | --- | --- | --- |
| 最新正式版 | [`v1.11.1`](https://github.com/SeptYagu/codex-usage-overlay/releases/tag/v1.11.1) · `06482df9c771edc484ca87560fbc5878d14e912a` | 2026-11-29 02:19:31 | x64、ARM64 | [latest.json](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.1/latest.json) | [SHA256SUMS.txt](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.1/SHA256SUMS.txt) |
| 最近预览版 | [`v1.11.0-preview.2`](https://github.com/SeptYagu/codex-usage-overlay/releases/tag/v1.11.0-preview.2) · `d78afa5993f96e2b8f1e63fc9ada074f3eeaee47` | 2026-11-27 06:58:26 | x64、ARM64 | [latest.json](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.0-preview.2/latest.json) | [SHA256SUMS.txt](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.0-preview.2/SHA256SUMS.txt) |
| 较早正式版，用于跳版 | [`v1.10.0`](https://github.com/SeptYagu/codex-usage-overlay/releases/tag/v1.10.0) · `968c1909c492bcc1ca16614609b0c51bfc4d10a3` | 2026-11-24 03:57:43 | x64 | [latest.json](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.10.0/latest.json) | [SHA256SUMS.txt](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.10.0/SHA256SUMS.txt) |
| ARM64 适用范围起点 | [`v1.10.1-preview.1`](https://github.com/SeptYagu/codex-usage-overlay/releases/tag/v1.10.1-preview.1) · `c6580c8a76b6639ec86ff15b23ce3f47150ecd33` | 2026-11-25 18:57:13 | x64、ARM64 | [latest.json](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.10.1-preview.1/latest.json) | [SHA256SUMS.txt](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.10.1-preview.1/SHA256SUMS.txt) |
| ARM64 首个正式版，用于跳版 | [`v1.10.1`](https://github.com/SeptYagu/codex-usage-overlay/releases/tag/v1.10.1) · `3536ff711f0f201a0f78b65259ef38338866b0ca` | 2026-11-27 01:09:40 | x64、ARM64 | [latest.json](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.10.1/latest.json) | [SHA256SUMS.txt](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.10.1/SHA256SUMS.txt) |

- 旧仓库[正式通道入口](https://github.com/SeptYagu/codex-usage-overlay/releases/latest/download/latest.json)实际返回 `1.11.1`，与该 tag 的清单字段一致。旧仓库[预览通道入口](https://api.github.com/repos/SeptYagu/codex-usage-overlay/releases?per_page=30)也包含正式版，算法会优先选择语义版本更高的 `1.11.1`。用预览版启动一次正式通道、再启动一次含预览通道，可覆盖预览客户端跳到稳定桥接版的行为。新仓库此时无 Release。
- `v1.11.1`、`v1.11.0-preview.2`、`v1.10.1`、`v1.10.0` 的 21 个程序包已下载。每个包的文件长度、SHA-256、清单 URL 和 `.sig` 一致。用源码内置公钥校验了包内容和 Minisign 受信任注释，各更改 1 字节后均验签失败。四个 tag 和新仓库基线的 Minisign 公钥包一致，SHA-256 为 `b77f4aba4a91140e55d2ea953f41941b8236b18db882dc1d7613dd1ff8b33c81`，公钥 ID 为 `0CFA38F145C3FAF8`。对应的四个 DSH 适配层包也通过发布 SHA-256 校验。
- 用 Windows Installer 只读打开上述七份 MSI：产品名均为 `codex-usage-overlay`，UpgradeCode 均为 `{11409595-8169-536D-B99D-59B7831A5755}`。产品版本分别为 `1.10.0`、`1.10.1`、`1.11.0.2`、`1.11.1`。七个便携 ZIP 均包含 `CodexUsageOverlay.exe`、`CodexUsageUpdater.exe`、`claude-usage-bridge.exe`、`antigravity-usage-bridge.exe`、`README.md`、`README.en.md`，且各 EXE 的 PE machine 与下载架构一致。
- 旧公开仓库的迁移基线 `6fc21e8` 与新仓库样本矩阵提交 `f0b7868` 的 x64、ARM64 Windows CI 均成功。新仓库基线 `9510086` 的运行被后续提交取代而取消。 [旧仓库 Windows CI](https://github.com/SeptYagu/codex-usage-overlay/actions/runs/46322548718) · [新仓库 Windows CI](https://github.com/SeptYagu/quota-maestro/actions/runs/46325121335)

## 两跳安装验收

计划版本为 `1.11.2`（旧仓库稳定桥接）→ `1.11.3`（新仓库首发）。复测时重新解析两个已发布清单，并以源码应用版本和 MSI 实际 `ProductVersion` 验证排序。下表每行需独立回放正式和预览检查。真实安装及每次重启结果保存在该行对应的验收记录中。

| 用例 | 形态 | 最新正式旧样本 | 预览旧样本 | 跳版起点 | 目标版本 | 预期 | 产物／模拟／原生实测 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| X-N | x64 NSIS | [1.11.1](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.1/codex-usage-overlay_1.11.1_x64-setup.exe) | [1.11.0-preview.2](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.0-preview.2/codex-usage-overlay_1.11.0-preview.2_x64-setup.exe) | 1.10.0 | 1.11.2 → 1.11.3 | 原目录内升级，一条卸载项 | 旧包通过／打包夹具通过／待测 |
| X-M | x64 MSI | [1.11.1](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.1/codex-usage-overlay_1.11.1_x64_en-US.msi) | [1.11.0-preview.2](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.0-preview.2/codex-usage-overlay_1.11.0-preview.2_x64_en-US.msi) | 1.10.0 | 1.11.2 → 1.11.3 | 原目录内升级，沿用 UpgradeCode，一条卸载项 | 旧包通过／打包夹具通过／待测 |
| X-P | x64 便携 | [1.11.1](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.1/CodexUsageOverlay-v1.11.1-Windows-x64.zip) | [1.11.0-preview.2](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.0-preview.2/CodexUsageOverlay-v1.11.0-preview.2-Windows-x64.zip) | 1.10.0 | 1.11.2 → 1.11.3 | 原目录内由助手替换，随后启动同一文件名 | 旧包通过／打包夹具通过／待测 |
| A-N | ARM64 NSIS | [1.11.1](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.1/codex-usage-overlay_1.11.1_arm64-setup.exe) | [1.11.0-preview.2](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.0-preview.2/codex-usage-overlay_1.11.0-preview.2_arm64-setup.exe) | 1.10.1 | 1.11.2 → 1.11.3 | 原生 ARM64、原目录内升级，一条卸载项 | 旧包通过／打包夹具通过／待测 |
| A-M | ARM64 MSI | [1.11.1](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.1/codex-usage-overlay_1.11.1_arm64_en-US.msi) | [1.11.0-preview.2](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.0-preview.2/codex-usage-overlay_1.11.0-preview.2_arm64_en-US.msi) | 1.10.1 | 1.11.2 → 1.11.3 | 原生 ARM64、沿用 UpgradeCode，一条卸载项 | 旧包通过／打包夹具通过／待测 |
| A-P | ARM64 便携 | [1.11.1](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.1/CodexUsageOverlay-v1.11.1-Windows-arm64.zip) | [1.11.0-preview.2](https://github.com/SeptYagu/codex-usage-overlay/releases/download/v1.11.0-preview.2/CodexUsageOverlay-v1.11.0-preview.2-Windows-arm64.zip) | 1.10.1 | 1.11.2 → 1.11.3 | 原生 ARM64、原目录内由助手替换并启动 | 旧包通过／打包夹具通过／待测 |

跳版包的精确下载地址与对应平台键见上表的 tag 清单。`v1.10.0` 的 x64 和 `v1.10.1` 的 ARM64 跳版包已下载验签。

### 独立 Windows 环境与证据

1. 在可快照恢复的 x64 和 ARM64 Windows 环境中为每个形态安装旧样本。在快照记录写下用例 ID、应用和系统架构、安装路径、Windows 卸载项、启动项、Tauri 应用身份、`%LOCALAPPDATA%\CodexUsageOverlay` 的文件列表、便携包内部条目。保留基线快照。主机的现有用户配置不用于安装演练。
2. 预置易辨识且无敏感信息的窗口位置、主题、保护阈值、记录过的两段额度历史和一个开机启动项。在测试配置中建立 Claude／Antigravity 钩子及 DSH 连接。记录桥接版本、钩子条目数量和脱敏连接结果。凭据及含认证数据的快照留在测试环境。
3. 每次升级分别记录发现的 tag、清单和平台键、下载地址、文件 SHA-256、签名结果、安装日志和重启后的应用版号。与基线对比卸载项和启动项数量、配置及历史、钩子及 DSH 连接。另在隔离下载入口测试损坏签名和后续一次更高版本发现。ARM 主机上的 x64 仿真用例记录为 x64。
4. 用 `用例 ID / 起始 tag / 通道 / 跳次` 命名证据并在矩阵补链接。打包夹具通过只覆盖标签、签名结构、架构与合并校验。真实安装、用户数据连续性和应用层的签名拒绝须另行取证。

首次采样在 x64 Windows 开发主机完成，尚未配置可复原的独立 Windows 快照或 ARM64 环境。原生栏仍待验，分发门槛见[实施计划](implementation-plan.md)及[发布流程](../RELEASING.md)。

## 桌面品牌与现有功能

设置标题、更新通知和保护提示覆盖英语、简体中文、繁体中文、俄语。主窗和托盘等待状态使用 QuotaMaestro。初次运行按所选来源显示连接状态。Windows 安装列表、文件名、数据目录和桥接标识的兼容说明见[中文版使用指南](../README.md)和[英文版使用指南](../README.en.md)。

| 来源 | 预测与额度 | 当前保护及可用证据 |
| --- | --- | --- |
| Codex | 5 小时消耗估算。每周显示剩余量、重置与历史。 | 已启用时向符合条件的活动会话发出协作式暂停请求。桌面桥接可确认请求已接受。模型是否停下需要进一步确认。保留当前会话的手动继续入口。 |
| Claude Code | 额度来源报告有效的 5 小时记录时可估算。每周显示剩余量、重置与历史。 | 已安装并启用钩子时拦截下一条提示或工具调用。钩子报告实际拦截次数和时间。 |
| Antigravity | 按所选有效池使用 5 小时记录；窗口显示取决于池报告的字段。 | 已安装并启用钩子时拦截下一次模型调用。钩子报告实际拦截次数和时间。 |
| DSH Codex 订阅 | 同账号的有效 5 小时记录可用于估算。每周显示剩余量、重置与历史。 | 只为用户绑定的 DSH 会话请求暂停。适配层报告请求已接受。任务是否停止需要进一步确认。 |

预测回放使用[消耗估算测试](../src-tauri/src/codex/burn_rate.rs)及[算法对照样本](../src-tauri/src/codex/burn_rate/shadow_tests.rs)，覆盖旧状态、样本过期或缺失、换号、跨窗口以及异常回退。[配置回放](../src-tauri/src/config.rs)核对旧配置反序列化和偏好保留。[保护状态测试](../src-tauri/src/pause_control/status.rs)核对过期读数与暂停请求回执。 [设置渲染](../src/components/SettingsView.test.tsx)与[通知文案测试](../src-tauri/src/commands/settings.rs)核对四种语言的标题及版本通知。原生窗口、托盘和通知中心留待独立 Windows 环境取证。

本机 x64 通过前端构建、234 个前端测试、469 个 Rust 测试（5 个保持忽略）、16 个 DSH 适配层测试、Claude 续期子进程回归及 Windows 打包回归夹具。

## 桥接构建与放行顺序

| 发布 | 发布仓库 | 应用版本 | 应用稳定和预览的检查仓库 | 清单内包的下载仓库 |
| --- | --- | --- | --- | --- |
| 桥接包 | `SeptYagu/codex-usage-overlay` | `1.11.2` | `SeptYagu/quota-maestro` | `SeptYagu/codex-usage-overlay` |
| 后续首发 | `SeptYagu/quota-maestro` | `1.11.3` | `SeptYagu/quota-maestro` | `SeptYagu/quota-maestro` |

本机两仓库的清单生成、完整六平台合并、签名文件和清单字段一致、错误仓库拒绝、运行时预览筛选与草稿发布保护均已通过回放。路径变更后 Rust 工作区 470 个测试通过，5 个测试保持忽略。正式和预览入口、签名公钥及安装身份需在两份签名发布包上再核对。代码、历史版本和安装数据处理见[实施计划](implementation-plan.md)。

1. 在新仓库配置与内置公钥相匹配的 GitHub Actions 签名密钥。GitHub Secrets 元数据在本轮核查时显示旧仓库已配置 `TAURI_SIGNING_PRIVATE_KEY`，新仓库未配置。确认可用性以签名资产通过验签为准。密钥由有权的维护者从安全备份配置。若原密钥无法恢复，可评估[签名换键方案](product-renaming-plan.md)并单独验证桥接信任。
2. 对两仓库各自的候选提交查看 x64、ARM64 Windows CI，确认通过后使用其完整 SHA 创建对应草稿及 tag。按 [RELEASING.md](../RELEASING.md) 构建，两边分别核对六个包、六个签名、合并清单、校验文件和 DSH 适配层。可先用隔离入口访问受保护的草稿资产，按矩阵演练。
3. 先公开新仓库后续版本，复核其 `releases/latest`、预览 API、资产和签名。旧仓库的桥接草稿保持私有，待安装矩阵、生产影响和授权核对后，再把桥接版本标为旧仓库最新正式版。旧仓库长期保留桥接资产。
4. 生产切换后检查新旧通道分别指到正确的 tag，补一次后续更新发现证据。发现数据或安装身份异常时暂停扩大分发，对已安装版本准备更高的修复版。
