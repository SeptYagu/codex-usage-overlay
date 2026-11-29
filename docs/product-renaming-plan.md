# QuotaButler：品牌定位与改名步骤规划

**状态：** 2026-11-29 品牌已选定为 QuotaButler / AI 额度管家；仓库 slug 拟为 `quota-butler`，迁移方式待定。本文件不执行改名、迁移、发布或安装

**基线：** 2026-11-24，公开版 `main` 的 `e2aa5c0`（应用版本 1.10.0）

## 1. 品牌命名与产品定位提案（2026-11-29）

### 1.1 名称决定

维护者已认可 **QuotaButler** 为新产品品牌。此决定更新原征名阶段的结论；仓库迁移方式、具体实施版本及内部应用身份仍须依照后续章节验证后决定。

| 项目 | 建议规范 |
| --- | --- |
| 英文品牌 | QuotaButler |
| 简体中文名 | AI 额度管家 |
| 繁体中文名 | AI 額度管家 |
| 仓库 slug | `quota-butler`（拟用，尚未创建或迁移） |
| 英文产品类别 | AI Resource Manager |
| 中文产品类别 | AI 资源管理与自动化优化工具 |
| 英文口号 | Make Every Quota Count. |
| 中文口号 | 让每一份 AI 额度都物尽其用。 |
| 核心能力 | Monitor. Predict. Automate. Optimize. |

统一使用大小写 QuotaButler，不在品牌中限定 Codex、Agent、Overlay 或某一种服务商。首次改名的 README 与发布说明使用 **QuotaButler（原 Codex Usage Overlay）** / **QuotaButler (formerly Codex Usage Overlay)**。描述中保留 AI usage、quota monitoring、desktop overlay、automatic pause/resume 等与实际能力相符的检索关键词。拟议仓库 slug 并非现有地址；首版不承诺更改 EXE 名称。

### 1.2 产品理念：从看额度到管额度

传统额度监视器回答“我还有多少额度？”；QuotaButler 要回答“怎样把已经拥有的 AI 资源转化为尽可能多的有效工作？”

Quota 表达订阅额度与有限资源，Butler 表达主动照管、适时干预、减少用户操作负担。悬浮窗是轻量级交互入口，而非产品边界。产品围绕多个服务商的各自额度周期、任务状态与资源特征，形成监控、预测、保护、恢复与优化的闭环，不把资源利用率简单等同于额度消耗率。

| 能力 | 用户价值 | 当前证据或规划 |
| --- | --- | --- |
| 多来源额度显示、重置倒计时与历史 | 随时了解资源状态 | 当前 README 已记录 Codex、Claude Code、Antigravity、DSH Codex 订阅 |
| 消耗速度估算、用量预测 | 规划任务与额度周期 | 当前文档已记录 5 小时消耗速度的经典、加权、个性化估算；预测精度及跨周期扩展另行验证 |
| 低额度自动暂停或拦截 | 避免任务在额度耗尽时失控中断 | 当前已记录 Codex 协作式暂停、Claude Code / Antigravity 钩子拦截、选定 DSH 会话保护；请求送达不等于暂停成功 |
| 额度恢复后自动继续 | 减少等待与人工重启 | 目标能力；CHANGELOG 的 v1.9.3 记载已删除始终禁用的旧自动恢复选项，手动恢复仍保留。不能宣传为当前所有来源均已实现；需按来源验证任务恢复机制 |
| GPT / Gemini 周额度窗口自动激活 | 在服务商规则允许时管理额度周期 | 计划中；具体激活条件、必要操作与实际收益须逐来源验证，不能宣称能增加额度或改变服务商重置规则 |
| Claude 缓存保温 | 在有效工作需要时减少重复上下文处理开销 | 计划中；按实际缓存有效期、命中率、维护成本及服务商规则验证，不能承诺无限保温或免费请求 |
| 跨来源统筹与策略优化 | 减少可用资源闲置、减少任务等待和人工干预 | 长期方向，不代表已实现自动切换或跨平台调度 |

### 1.3 差异化原则

- 用户应能专注于实际工作，由管家负责观察、提醒和经授权的自动化；自动行为应可独立启停，尊重用户选择的会话与来源。
- 优化目标是有效工作量、连续性与订阅价值，而非为消耗额度而消耗额度。预测是估算，不是保证；状态不明时不盲目恢复或重复触发。
- 自动激活、缓存维护及恢复须遵循服务商规则和用户授权；计入自身消耗，设置必要的停止条件，避免无意义请求、重复调度、额外成本及绕过限额。
- 保持轻量桌面交互与本地优先的数据处理原则。新增服务商交互需要说明其数据访问、请求行为和配置影响，不因改名改变现有隐私承诺。

建议衡量有效任务完成率、额度耗尽造成的中断时长、人工恢复次数、预测误差及自动维护的净收益，而非只追求重置前剩余额度最低。这些是研究与验证方向，不是本次提案的工程交付门槛。

### 1.4 对比与选名依据

| 英文名 | 中文意象 | 仓库 slug | 评价 |
| --- | --- | --- | --- |
| Agent Quota Overlay | Agent 额度悬浮窗 | `agent-quota-overlay` | 描述现有界面，但限制于 Agent 与 Overlay |
| AI Usage Overlay | AI 用量悬浮窗 | `ai-usage-overlay` | 来源范围宽，但突出显示而非主动管理 |
| QuotaPeek | 额度速览 | `quota-peek` | 适合轻量查看，不能充分表达自动化 |
| QuotaSteward | 额度统筹者 | `quota-steward` | 专业且准确，但较长，较弱的人格化记忆点 |
| QuotaMaestro | 额度指挥家 | `quota-maestro` | 突出调度，但对当前能力容易产生过度期待 |
| **QuotaButler** | **AI 额度管家** | `quota-butler` | **采纳的品牌**；兼顾资源管理、主动服务、易记性与未来扩展 |

2026-11-29 对 QuotaButler 软件、AI 额度工具、GitHub 及商标相关关键词进行初步公开网页检索，未返回明显同名结果；这不是完整的 GitHub slug、商标注册或域名可用性核查。正式迁移及公开品牌发布前应核实目标 owner 下仓库 slug、主要软件分发渠道及适用商标范围。

### 1.5 对外描述建议

中文定位：QuotaButler（AI 额度管家）是一款面向多种 AI 服务的轻量桌面资源管理工具。它通过额度监控、消耗预测与自动保护帮助用户管理订阅资源，并以任务恢复、额度周期管理和资源优化为进一步发展方向。

英文定位：QuotaButler is a lightweight desktop AI resource manager that helps you make the most of your subscriptions through quota monitoring, usage forecasting, and automated protection. Its roadmap includes task resumption, quota-window management, and resource optimization.

功能实际发布后再将对应 roadmap 表述改为已支持，不提前承诺 GPT/Gemini 自动激活或 Claude 缓存保温的可用性与效果。

### 1.6 执行边界

本次仅提交品牌与定位决议，不修改代码、安装标识、数据路径、签名密钥、桥接协议、版本号或仓库地址。已有阶段 0–3 的兼容性设计及旧版无感升级契约继续有效。待核实名称及锁定实施基线后进入阶段 1，仓库迁移方式仍由阶段 2 的兼容验证决定。私有 P 版不在本次决议实施范围内。

## 2. 现状与影响清单

| 对象 | 当前锚点 | 改名处理 |
| --- | --- | --- |
| 界面和说明 | [`tauri.conf.json`](../src-tauri/tauri.conf.json) 的窗口标题；[`i18n.ts`](../src/i18n.ts)、[`ru-RU.json`](../src/locales/ru-RU.json)、托盘与通知文案；中英文 README | 第一阶段更新用户可见名称和说明。 |
| Tauri/安装身份 | `productName=codex-usage-overlay`、`identifier=com.codex.usage.overlay`；[`Cargo.toml`](../src-tauri/Cargo.toml) 的包与主二进制名 | 第一阶段保留。以后逐项验证 MSI、NSIS、开机自启和旧版升级，再决定是否迁移。 |
| 本地持久化 | [`config.rs`](../src-tauri/src/config.rs) 使用 `%LOCALAPPDATA%\CodexUsageOverlay\`；[`agent-bridge`](../src-tauri/crates/agent-bridge/src/lib.rs) 和 DSH 安装器也使用该目录 | 默认长期保留旧目录作为兼容路径；若确需迁移，另做有回滚的专门设计。 |
| 便携版更新 | [`Build-TauriRelease.ps1`](../scripts/Build-TauriRelease.ps1) 打包 `CodexUsageOverlay.exe`、`CodexUsageUpdater.exe`；[`commands/updater.rs`](../src-tauri/src/commands/updater.rs) 按这两个条目取包并替换 | 首次品牌发布保留 ZIP 内名称；以后先交付能同时识别旧、新条目的过渡版。 |
| 安装版与发布资产 | 构建脚本、[`Test-TauriRelease.ps1`](../scripts/Test-TauriRelease.ps1)、[`release.yml`](../.github/workflows/release.yml)、[`RELEASING.md`](../RELEASING.md) 使用旧二进制、安装包、ZIP 与签名名称 | 名称变更要同步构建、校验、`latest.json`、签名和发布流程，不能只改产物显示名。 |
| 更新服务地址 | [`tauri.conf.json`](../src-tauri/tauri.conf.json)、[`update_channel.rs`](../src-tauri/src/update_channel.rs)、构建脚本包含 `SeptYagu/codex-usage-overlay` | 无论选择原仓库改名还是新建仓库，都要用已安装旧版实测旧 URL 的更新链路。 |
| 外部桥接标识 | Antigravity 钩子名 `codex-usage-overlay`、Claude/Antigravity helper 文件名、DSH 包名 `dsh-codex-usage-overlay-bridge` | 第一阶段保留。若改名，须能识别并清理自己安装的旧条目，同时保留用户原有钩子和备份。 |
| 历史资料 | 旧版发布说明、历史评审和测试快照 | 保留历史名称与当时证据；只更新当前产品说明和仍执行的脚本。 |

GitHub 官方说明：若选择原仓库改名，旧仓库的网页与 Git 访问通常会重定向，但**引用该仓库的 Action/可复用工作流不会随之重定向**，旧仓库名也不应被重新占用。因此更新器和工作流都需要按实际调用路径核验，不能把重定向当成唯一保障。[Renaming a repository](https://docs.github.com/en/repositories/creating-and-managing-repositories/renaming-a-repository)

## 3. 旧版用户的无感升级契约

这里的“无感”指旧用户沿用应用内更新，不需要手动卸载、重装、重新配置或处理第二份安装。Windows 安装程序仍可能显示进度或系统提权提示，Tauri 在安装更新时会退出正在运行的应用，不能承诺完全没有界面和重启。[Tauri Updater](https://v2.tauri.app/plugin/updater/)

1. 已发布旧版的正式通道先从硬编码的旧仓库 URL 读取 `releases/latest/download/latest.json`，再按安装形态选取清单中的 NSIS、MSI 或便携包，校验原公钥对应的签名，且只接受更高版本。启用预览通道的旧版还使用旧仓库的 Release API 地址，需单独验收。旧客户端的这些入口不能靠未来代码修补；仓库改名后，旧 URL 和清单内的实际资产地址必须继续可访问。
2. 新品牌首版继续使用旧 Tauri `identifier`、`productName`、安装身份、运行目录、更新签名公钥和便携 ZIP 条目名。用户在窗口、托盘和帮助中看到新名称，现有安装位置、Windows 安装列表及可执行文件名在这一版仍可能显示旧名称。Tauri 的 `productName` 会影响 Windows 安装目录、开始菜单、注册表项和默认 MSI UpgradeCode，因此不能把它当作单纯的界面文案替换。[Tauri Configuration](https://v2.tauri.app/reference/config/#productname)
3. 现有便携版更新器固定读取 ZIP 内的 `CodexUsageOverlay.exe` 和 `CodexUsageUpdater.exe`。当前更新入口是静态 `latest.json`，旧用户可以跳过任何中间版本。若**原仓库改名并继续发布所有新版到同一更新入口**，该入口的每个后续便携包都必须保留旧版可读条目。若**新建仓库**，可把旧仓库的最后一个稳定 Release 固定为兼容旧客户端的“桥接版”，以后不再向旧仓库发布更高版本；旧用户先更新到桥接版，桥接版再从新仓库更新。两种路径都必须用真实旧版验证 NSIS、MSI 和便携版。
4. 新版应用继续读取原 `%LOCALAPPDATA%\CodexUsageOverlay\` 配置和历史，沿用原桥接标识或提供已验证的无损迁移。不要因改名自动生成空的新设置目录，或让旧版开机自启项同时启动第二份程序。
5. 用实际已发布旧版分别执行“旧 NSIS → 目标新版”“旧 MSI → 目标新版”“旧便携版 → 目标新版”的跳版更新；采用新仓库时还要验证“旧版 → 桥接版 → 新仓库新版”。核对同一安装、同一设置/历史、同一自动启动项、可用桥接和下一次更新。只验证相邻版本升级不足以证明旧用户无感升级。

## 4. 分阶段执行

### 阶段 0：锁定基线与兼容矩阵

1. 在开始改代码前记录当时的最新正式版、预览版、远端分支、签名公钥、当前安装包三种形态（NSIS、MSI、便携 ZIP）及其实际更新地址；只使用可复现的已发布包做旧版样本。
2. 建立旧版 → 新版矩阵：NSIS 原地升级、MSI 原地升级、便携版更新助手替换、开机自启、设置/额度历史/窗口位置、Claude 与 Antigravity 钩子、DSH 连接。记录每项原始路径、文件名和验收结果。
3. 全局检索旧名称，但按“用户文案、构建产物、持久化身份、外部协议、历史资料”归类。保留 `Codex` 来源本身的名称；不做无差别替换。

**通过条件：** 有一份可核对的基线和升级矩阵，能够区分哪些旧名是品牌，哪些旧名是兼容标识。

### 阶段 1：只更改用户可见品牌

第 1 节已记录品牌决定；开始实施前仍需完成阶段 0，并核实拟用名称。

1. 更新窗口标题、设置标题、托盘、通知和额度保护提示中的产品名、多语言文案、中英文 README、当前截图/图标说明和发布说明；来源标签仍分别叫 Codex、Claude、DSH、Antigravity。
2. 第一版保留 Tauri `identifier`、`productName`、Cargo 包/二进制名、`%LOCALAPPDATA%\CodexUsageOverlay\`、helper/钩子/DSH 包名、GitHub 仓库地址与更新清单路径。应用内显示新品牌，旧安装和自动更新继续使用原身份；Windows 安装列表和文件名的旧名称在发布说明中解释。
3. 检查英语、简体、繁体、俄语界面和 Windows 通知；确认当前帮助文本准确描述多来源功能，不再把 Codex 登录写成所有来源的唯一前提。

**通过条件：** 自动化检查通过；三种旧版安装形态升级到该版本后仍只保留一份程序，设置与历史不变，更新签名有效，桥接连接和开机自启正常。发布说明明确告知旧文件名/数据目录仍为兼容名称。

### 阶段 2：比较仓库迁移方式并实施选定方案

| 方案 | 做法 | 主要代价与核对点 |
| --- | --- | --- |
| A：原仓库改名 | 将当前仓库改为最终 slug，继续在同一仓库发布。 | 演练并实测旧 Release、预览 API 与更新清单 URL 的重定向；旧用户可能直接跳到任何未来版本，因此未来包持续兼容旧客户端。检查外部 Action/工作流引用。 |
| B：新仓库加旧仓库桥接版 | 新建最终 slug 的仓库；旧仓库最后发布一个高于所有旧版、沿用旧安装身份且用原密钥签名的稳定桥接版，此后让旧仓库的 `latest.json` 和预览查询始终选到它。桥接版的正式更新地址、预览 API 和资产前缀改指新仓库。 | 长期保留旧仓库和桥接 Release；新仓库配置签名与发布工作流。新仓库首版版本必须高于桥接版，并由桥接版验证新地址和新包。旧版必须能从旧仓库直接跳到桥接版。 |

1. 名称和仓库 slug 确定后，比较 A/B 的旧版升级实测结果、维护成本和回退路径，再记录最终选择。不得因为已提出某个候选名称而提前创建或重命名仓库。
2. 选择 A 时，先用独立测试仓库演练重定向，再改正式仓库；立即用旧版实测正式及预览更新、签名和下载。检查其他仓库是否以旧地址调用本仓库 Action/可复用工作流；这些引用不能依赖重定向。旧名不再创建同名仓库。
3. 选择 B 时，旧仓库桥接版继续使用旧包名、ZIP 条目、安装身份和数据目录，桥接安装包仍由原密钥签名；其运行时正式与预览更新逻辑均指向新仓库，不能仅在 Tauri `endpoints` 末尾增加新地址，因为旧地址仍返回有效清单时不会自动切到第二地址。[Tauri Updater](https://v2.tauri.app/plugin/updater/) 新仓库发布包须由桥接版内置公钥所信任的密钥签名；若要换键，先在桥接版内置新公钥，旧仓库桥接安装包仍用旧密钥签名。旧仓库停止发布更高版本并保持桥接 Release 可下载；新仓库的 CI、签名密钥配置和 Release 资产需单独核验。

**通过条件：** 已发布旧版的正式及预览通道能沿选定路径发现、验签并安装新版本；NSIS、MSI 和便携版都不产生第二份安装或空设置；新仓库的 CI 和发布工作流成功，后续更新也能继续工作。

### 阶段 3：决定是否更改二进制、安装身份和数据目录

1. 先评估用户收益。若旧内部名称不影响使用，保留它们并在维护文档中标记为兼容常量；项目完成品牌改名不要求强制搬迁每个旧路径。
2. 若决定改可执行文件或安装包名称，新版更新器先兼容**旧、新便携 ZIP 条目**。选择 A 时，旧版所访问的静态更新入口须持续提供旧版可读条目；选择 B 时，旧仓库的桥接包须永久保留旧条目，新仓库后续包至少要与桥接版兼容。真正迁移便携版主程序文件名时，还需处理原路径上的旧启动入口和更新助手，不能只在 ZIP 内新增一个新名字。对 NSIS/MSI 分别核对升级身份、卸载记录和升级后的应用数量；如要更改 `productName`，先从已发布 MSI 核对并固定原 UpgradeCode，再实测升级。不能假定改 `productName` 或 `identifier` 后仍会原地升级。
3. 若决定迁移数据目录，设计幂等的单向迁移：确认旧目录所有权、原子复制与校验、失败回滚；旧版本再次运行或更新时不能产生两份相互覆盖的设置。没有可靠方案时继续使用旧目录。
4. 若决定改 Claude/Antigravity 钩子名或 DSH 包名，以明确的旧标识识别自家条目，保留用户自定义条目和备份；断开、升级、卸载都要在旧/新配置上验证。任何迁移不得通过杀进程或清空用户配置实现。

**通过条件：** 所有已发布旧版到新版本的安装、便携更新和卸载回归通过；没有重复开机项、重复钩子、丢失历史、错误安装类型识别或不可恢复的半迁移。未通过时保持旧内部名称。

## 5. 每阶段的交付与发布门槛

- 各阶段分别提交，只纳入本阶段改动并审阅 diff。代码阶段运行 `npm run build`、`npm test`、`cargo test --manifest-path src-tauri/Cargo.toml --workspace --locked` 和 `./scripts/Test-TauriRelease.ps1`；仅文档阶段做链接与 `git diff --check`。
- 推送 `main` 后等待该提交的 Windows `CI` 成功。按 [`AGENTS.md`](../AGENTS.md) 和 [`RELEASING.md`](../RELEASING.md) 更新版本及发布说明，再为**同一已验证提交**创建标签；正式 Windows 包只由 `Release overlay` 工作流签名发布。
- 对阶段 1–3 的正式包核对 NSIS、MSI、便携 ZIP、三份更新签名、`latest.json`、`SHA256SUMS.txt` 与公开 Release，并用已安装旧版实测升级。未完成的实机验收写入发布说明，不用单元测试代替升级证明。
- 任何阶段发现旧版无法升级、目标文件名不匹配、签名失败或设置分叉，停止该阶段发布，修复并重新验收；保留上一版可用的下载与更新路径。

## 6. 本次文档任务边界

本规划记录品牌决议、产品定位、实施顺序、兼容要求和验收门槛。实际品牌、仓库、安装身份、运行目录和外部桥接配置的改动将在后续阶段分别实施与验证。
