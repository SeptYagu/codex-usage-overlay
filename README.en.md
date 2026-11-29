# QuotaMaestro (formerly Codex Usage Overlay)

[![GitHub Release](https://img.shields.io/github/v/release/SeptYagu/codex-usage-overlay?color=3b82f6&logo=github)](https://github.com/SeptYagu/codex-usage-overlay/releases/latest)
[![CI](https://github.com/SeptYagu/quota-maestro/actions/workflows/ci.yml/badge.svg)](https://github.com/SeptYagu/quota-maestro/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-10b981.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows-0078D6?logo=windows)](https://github.com/SeptYagu/codex-usage-overlay/releases/latest)

[简体中文](README.md) · English

A small always-on-top Windows overlay that shows how much of your AI coding quota is left. It shows the remaining 5-hour and weekly quota for **Codex**, **Claude Code**, **Antigravity** and **DSH Codex subscriptions**, with reset countdowns, burn rate and usage history. It can also pause or block requests before a quota runs out.

## Features

- **Remaining quota at a glance.** The 5-hour and weekly percentages are color-coded, with reset countdowns, an optional burn rate (%/h) and, where the provider reports one, the credit balance.
- **Several providers at once.** Every enabled provider is monitored in the background. Click the provider logo to switch, or let the overlay rotate through them.
- **Protection when quota runs low.** Codex gets a cooperative pause request. Claude Code and Antigravity get hooks that refuse new requests. Each provider has its own thresholds.
- **Reset notifications** for each quota, with the Windows sound or your own audio file.
- **Usage history.** A timeline, daily consumption and past quota windows, kept on your computer.
- **Edge docking and click-through.** Collapse the overlay into two slim bars at a screen edge or let clicks reach the window underneath.
- English, Simplified Chinese, Traditional Chinese and Russian.

## Install

This repository hosts QuotaMaestro development. The current Windows release and in-app updates are available from the original project. Download the latest release from the [releases page](https://github.com/SeptYagu/codex-usage-overlay/releases/latest). Each version comes as an NSIS installer (`-setup.exe`), an MSI installer, or a portable ZIP:

- `x64` is for most Intel and AMD PCs; `arm64` is for ARM PCs such as Snapdragon laptops.
- For the portable ZIP, extract it and run `CodexUsageOverlay.exe`.
- `SHA256SUMS.txt` lists checksums for every package.

You need Windows 10 or 11 with WebView2, plus at least one supported provider installed and signed in.

**Updates.** The tray menu shows when a new version is available; click the status line to install it. In Settings → General you can let the app check automatically and install updates when you exit. Turn on **Include preview releases** to also get preview builds. Each copy only updates to packages of its own architecture. To move an x64 install to the native ARM64 build, install the ARM64 package once; your settings and history are kept.

The app interface uses the QuotaMaestro name. The Windows installed-apps list, portable executable, hooks, and `%LOCALAPPDATA%\CodexUsageOverlay` folder keep their original names so existing installs, settings and history carry forward.

## Using the overlay

- **Move** it by dragging with the left mouse button. **Right-click** for the menu: refresh, settings, usage history, hide, quit.
- **Tray icon:** left-click shows or hides the overlay, and right-click opens the tray menu. The icon is a small quota ring for the provider on screen, and its tooltip shows the numbers.
- **Switch providers** by clicking the logo at the start of the overlay. **Automatically rotate quotas** (Settings → Quota rotation) cycles through the providers you choose every 3–30 seconds, and pauses while you hover or interact.
- **Auto hide at screen edge:** drag the overlay to the edge of a screen and it collapses into two quota bars, then expands when you hover. It works across multiple monitors. **Show 10% grid on edge bars** adds tick marks to the collapsed bars.
- **Mouse click-through** lets clicks reach the windows behind the overlay. Turn it off again from the tray menu.
- Under **Settings → Overlay**, choose the *Grouped capsule* or *Metric stacks* layout, a size from 100% to 250%, background transparency, and which readings to show.

### Change the theme

Go to **Settings → Overlay → Appearance → Theme**. **Follow Windows** uses the default Windows app mode. Choose **Light** or **Dark** to keep a fixed theme.

Changes apply immediately to the overlay, Settings, Usage history and the tray menu, including the Settings and Usage history title bars. Your choice is kept when the app restarts.

The theme selector was added after `v1.11.1`. See the [changelog](CHANGELOG.md) for release status.

## Settings

Open Settings from the tray or the overlay's right-click menu. A sidebar holds the app-wide pages:

- **General:** language, start on boot and updates.
- **Overlay:** appearance, what the overlay shows, and behavior.
- **Quota rotation**
- **Usage history**

Each provider has its own page with four sections:

- **Monitoring:** turn it on or off, connect it, and set the refresh interval.
- **Protection:** pause or block thresholds.
- **Display:** the 5-hour burn-rate estimate: Classic, Weighted, or Personalized (experimental).
- **Notifications:** reset alerts and sounds.

Changes apply immediately.

The burn-rate display uses recent 5-hour readings from the selected provider. Weekly quota shows the remaining amount, reset time and history.

## Providers

### Codex

Reads quota from the local Codex app through its `app-server` (`account/rateLimits/read`). The overlay does not read or save `auth.json` and never modifies the Codex installation. It finds Codex on `PATH`, through the CLI, or in the Microsoft Store app; set `CODEX_CLI_PATH` to use another location.

**Pause Codex when quota runs low** (off by default) sends a pause request to your active Codex session when the 5-hour or weekly quota reaches its threshold (defaults: 5% and 2%). Near a threshold the overlay checks every 15 seconds. You can edit the 5-hour and weekly pause messages. The pause is cooperative: Codex accepting it does not guarantee that running work stopped. Settings shows what was accepted and what was confirmed.

### Claude Code

1. On the Claude page, click **Connect Claude Code**. This registers the bundled `claude-usage-bridge.exe` as Claude Code's statusline and adds two hooks to `~/.claude/settings.json` (honoring `CLAUDE_CONFIG_DIR`). The original file is backed up once as `settings.json.codex-overlay.bak`. Your existing statusline keeps working through the bridge, and **Disconnect** restores it.
2. Limits then arrive whenever you use the **terminal `claude` CLI** (Claude Code 2.1.80 or later, on a Pro or Max plan). In this mode the overlay reads no credentials and makes no network requests.
3. To get readings while you use the desktop app or IDE extensions, turn on **Read limits live with your Claude login**. At most once a minute, the overlay asks the endpoint behind Claude Code's `/usage`, using the login the terminal CLI keeps in `~/.claude/.credentials.json`. The token is read for each request and never stored, logged or sent anywhere else. The endpoint is undocumented and may change. Sign in once in a terminal with `claude` → `/login`, because the desktop app keeps its own login to itself.

Claude Code renews its login on its own. When the overlay finds it expired, it asks Claude Code to renew it, by running `claude plugin list` and then `claude doctor`, at most every ten minutes. This uses no quota, and the overlay never writes the credentials. Every sign-in also has a final end date, set when you sign in, after which only `/login` helps. The overlay warns about three days ahead. Once the date has passed, it marks the overlay with an amber badge, dims the last reading, and shows a notification telling you to run `/login`.

**Block Claude Code requests when quota runs low** makes the hooks refuse new prompts and tool calls while either quota is at or below its threshold, and Claude Code shows the reason.

Disconnect before uninstalling, or Claude Code keeps calling the removed bridge.

### Antigravity

By default the overlay reads limits live from the Antigravity CLI (`agy /usage`). Choose a **Quota pool**:

- *Auto* follows the active model.
- *Gemini*
- *Argon*
- *Third-Party (Claude / GPT)*

**Connect Antigravity** installs the bundled `antigravity-usage-bridge.exe`, which captures quota from the statusline and adds a `PreInvocation` hook. With that hook, **Block Antigravity requests when quota runs low** stops new model requests at the threshold. AI Credits can be shown when Antigravity reports them.

### DSH Codex subscription

With DSH monitoring on, the overlay finds a running DSH Desktop and sets up its bundled companion through Desktop's own CLI. It then reads the active subscription account. No manual plugin install or pairing is needed on the default Windows profile. Pause protection only goes to sessions you select explicitly. See the [DSH setup and limits](docs/dsh-subscription.md) and the [companion protocol](integrations/dsh-bridge/README.md).

## Usage history

Open **Usage history** from the tray menu, the overlay's right-click menu, or Settings. For each provider it shows:

- a timeline of the last 24 hours to 90 days, as remaining or used quota, with resets and gaps marked;
- daily consumption;
- a table of past quota windows: peak use, whether the limit was hit, how long it took, and how much was left unused at the reset.

Readings stay on this computer. In Settings → Usage history you can stop recording, clear the history, or choose how long to keep it: three months, six months, one year, or everything (the default).

## Data and privacy

All settings and state live in `%LOCALAPPDATA%\CodexUsageOverlay\`. Usage history is in its `history\` subfolder, with one file per provider per month. Custom sound files stay where you picked them.

Over the network, the overlay contacts only Anthropic's usage endpoint (for Claude live reading) and this project's GitHub releases (for update checks). Everything else goes through the providers' own local tools. It sends no telemetry.

## Development

You need Node.js 22, a current stable Rust toolchain, and the Windows prerequisites for Tauri.

```powershell
npm ci
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml --workspace --locked
npm run tauri dev
```

Releases are built, signed and published by the **Release overlay** GitHub workflow when a `v` tag is pushed. See [RELEASING.md](RELEASING.md) for the steps and [CHANGELOG.md](CHANGELOG.md) for the release history.

## License

[MIT](LICENSE). The provider logos come from Simple Icons (Claude, CC0) and LobeHub Icons (OpenAI, MIT) and are trademarks of their owners.

Feedback: septwind@agent.qq.com
