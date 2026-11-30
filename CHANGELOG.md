# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.11.2]

### Changed

- The original repository's stable bridge takes existing installs to QuotaMaestro and directs later stable and preview checks to the new repository.
- The main window, settings, startup tray tooltip, update notices, and quota guard messages display the new brand.

### Added
- A **Theme** choice in Settings → Overlay → Appearance: **Follow Windows** (the default, as before), **Light** or **Dark**. It applies to every window, including the title bars of Settings and Usage history and windows opened later, and takes effect immediately.

## [1.11.1] - 2026-11-28

Stable release of the Settings window and usage history changes from `1.11.0-preview.1` and `1.11.0-preview.2`, plus the fix below. There was no separate `1.11.0` stable release.

### Fixed

- **An expired Claude Code sign-in no longer looks like a current reading.** With Claude live reading on, Claude Code's terminal sign-in stops renewing at the end date the server sets at sign-in (`refreshTokenExpiresAt`), and only `/login` fixes it. The overlay used to keep showing the last stored reading without saying why it stopped updating, and kept starting Claude Code every ten minutes to renew a login that could not renew. Now:
  - The overlay badges and dims the last reading, and its tooltip says to run `/login` in a terminal. The docked pill shows the badge too.
  - The tray tooltip reads "Claude | Sign-in expired — run /login".
  - A Windows notification appears once when the sign-in expires, and once about three days before the end date. Neither repeats on later reads or restarts.
  - Settings → Claude says the sign-in expired, with its end date when one is recorded, and warns ahead of it. The monitoring status reads "Claude Code sign-in expired" instead of "Showing an older reading".
  - Claude Code is no longer started to renew a login past its end date.

## [1.11.0-preview.2] - 2026-11-27

### Changed
- Usage history's Remaining / Used choice is now a labeled dropdown in the History window and sits beside the history entry in Settings. Both control the same saved setting.
- Local history files now offer three months, six months, one year or all retention; all is the default for new and upgraded settings. Selecting a shorter period previews the data to delete and asks for confirmation. The History window's viewing choices still end at 90 days.

## [1.11.0-preview.1] - 2026-11-26

### Changed
- The Settings window is reorganized around a sidebar: **General** (language, startup, updates), **Overlay** (appearance, what the overlay shows, behavior), **Quota rotation** (with the included providers listed together), **Usage history** (recording, and what the timeline shows), then one page per provider with **Monitoring**, **Protection**, **Display** and **Notifications** sections. A dot marks the provider the overlay shows. No setting changed meaning or default.

## [1.10.1] - 2026-11-26

Stable release of Windows ARM64 packages and the usage history fixes from `1.10.1-preview.1` through `1.10.1-preview.3`, plus the timeline switch below.

### Added
- A **Remaining / Used** switch on the Usage history timeline. Remaining stays the default; Used shows the timeline as it was before `1.10.1-preview.2`, with the matching title, hover values and protection threshold lines. The choice is saved in settings (`historyShowUsed`). Daily consumption and the window table are unchanged.

## [1.10.1-preview.3] - 2026-11-26

### Fixed
- A quota window that flickers to 0% is not a reset. Around an early weekly reset, agy reported the weekly window at 91%, then 0% with no reset time, then 91% with the old reset time again, then 0%. The History window drew two weekly resets, listed a two-minute window and counted 91% of weekly use for the day. When a window comes back with the same reset time and no less usage, the 0% readings in between now count as part of that window.
- A window that was reset well before its reported reset time now ends at that reset in the window table, with its unused share, instead of showing as in progress until the old reset time.

## [1.10.1-preview.2] - 2026-11-26

### Changed
- The Usage history timeline now shows the percentage of quota remaining. Lines fall as quota is used and rise after resets; the 0–100% axis, hover values, selected points and protection thresholds use the same remaining-quota scale. Missing readings stay missing. Daily consumption, window summaries, recorded history and protection behavior are unchanged.

## [1.10.1-preview.1] - 2026-11-25

### Added
- Windows ARM64 packages. Every release now also ships the NSIS installer, MSI and portable ZIP built natively for ARM64 (`arm64` in the file name), next to the x64 ones. The Release workflow builds and tests each architecture on its own GitHub runner and merges both into one `latest.json`. The updater installs packages of its own architecture only, so an x64 copy running under emulation on an ARM64 PC stays on x64 until the ARM64 package is installed. CI also runs the tests on ARM64.

### Fixed
- An Antigravity 5-hour reset is drawn once. After a reset, agy can report an unused 0% window running to the next five-hour mark and then no window at all; the history took that drop as a second reset (for example at 01:46 after a 01:12 reset) and listed an empty window. Any window at 0% is now treated as not in use, for every provider, so its reported reset time is ignored. Existing history files are read with the same rule.

## [1.10.0] - 2026-11-23

Stable release of usage history. Includes everything from `1.10.0-preview.1` through `1.10.0-preview.3`, with no further changes.

### Added
- Usage history: 90 days of readings recorded locally, and a Usage history window with a timeline, daily consumption and a table of past quota windows (see `1.10.0-preview.1`).

### Fixed
- Opening the Usage history window no longer freezes the app (`1.10.0-preview.2`).
- Usage history resets are placed at the provider's reset time (`1.10.0-preview.3`).

## [1.10.0-preview.3] - 2026-11-23

### Fixed
- Usage history resets are placed accurately. A reset through an unused window (Claude and Antigravity report one reading with no reset time before the next window starts) was drawn twice, the second time at the next window's first use; it is now one reset, at the old window's reset time. Claude's whole-minute reset times, which read back a second early on some polls, are recorded as the minute, so the table no longer shows 21:09 for a 21:10 reset. Codex's unused window, whose reset moves a full window ahead on every read, is no longer recorded with a reset time, which also stops it writing a line every minute. A reading that only loses its reset time while the window is still in use is not a reset. Existing history files are read with the same rules.

## [1.10.0-preview.2] - 2026-11-23

### Fixed
- Opening the Usage history window no longer freezes the app. On Windows, building a window from a synchronous command or a menu event handler deadlocks, and the tray menu, the overlay's right-click menu and the Settings button all did that; the window is now built on a worker thread. The history commands also run off the main thread.

## [1.10.0-preview.1] - 2026-11-23

### Added
- Usage history. Every successful read is recorded locally for 90 days (only when a reading changes, plus a heartbeat every 30 minutes) in `%LOCALAPPDATA%\CodexUsageOverlay\history\`, one JSONL file per provider and month. A new **Usage history** window, opened from the tray menu, the overlay's right-click menu or Common settings, shows each provider over 24 hours to 90 days: a timeline of used percent with resets, protection thresholds and gaps without readings; daily consumption; and a table of past 5-hour and weekly windows with peak, whether the limit was hit, time to limit and unused share at reset. Common settings add **Record usage history** (on by default) and **Clear history**. Stale snapshots and Claude's display-only expiry projection are never recorded, account switches start a new line segment, and Antigravity lines record their effective pool. Nothing is uploaded.

## [1.9.7] - 2026-11-23

Includes the fixes from `1.9.7-preview.1`.

### Fixed
- Antigravity's Argon pool falls back to the Gemini limits when agy reports no Argon bucket. Since agy 1.5.9, `/usage` lists Gemini 4 Argon and Orchestrator (Argon) inside the Gemini group, which shares `gemini-weekly` and `gemini-5h`. Before this fix, an Argon model under `auto`, or the `argon` pool selected in settings, left WK blank and low-quota protection had no weekly limit to act on. Older agy versions that still report an Argon WTU bucket behave as before.
- The overlay no longer stays cropped after a remote-desktop virtual display (Vibepollo, Sunshine and similar) comes and goes. When the display layout changes back, Windows restores the window to the size it remembered for that layout. If the readings had grown in the meantime (for example a third quota block), part of the capsule was cut off until something else made it resize. The overlay now notices when the window size no longer matches its content and writes the correct size back. It also re-checks its size after every display change.
- The overlay now follows the display's real pixel ratio after a DPI change. WebView2 can apply the new monitor scale after the scale-change event arrives, which left the size correction for Windows text scaling one step behind.

## [1.9.6] - 2026-11-21

Includes the fixes from `1.9.5-preview.1`, `1.9.5-preview.2`, and `1.9.6-preview.1`.

### Fixed
- Five-hour reset alerts now require a fresh, explicit recovery reading after a window with observed usage. The first message that opens a new window no longer produces a false reset alert. Claude's expired display projection is excluded from notification decisions; legacy state and account changes establish a silent baseline.
- Alt+F4 no longer closes the overlay for good. The overlay has no close button, but it takes focus whenever the tray shows it, and a close request (Alt+F4, or `taskkill` without `/F`) used to destroy it: tray clicks then did nothing until the app was restarted. Close requests are now ignored; hiding and exiting stay in the tray and overlay menus.
- A WebView2 process that dies no longer leaves the overlay blank. A crashed or hung page renderer is reloaded in place. If the WebView2 browser process exits, which takes the overlay, the settings window and the tray menu with it, the app restarts itself, unless that happens within a minute of launch, so a broken WebView2 runtime cannot cause a restart loop.
- A free-floating overlay comes back on screen after a display change. Adding or removing a monitor, changing its resolution or scaling, or moving the taskbar now puts the overlay back at its saved spot (where it was last dragged), fitted inside that screen's work area. If that screen is gone it lands on the nearest one, and it returns once the screen is back. The next usage refresh does the same as a fallback. A docked pill is re-placed on these changes too.
- A free-floating overlay near the right or bottom edge no longer gets cut off when it grows. The window keeps fitting its content, and growing used to push it past the screen edge, for example when the provider carousel switched to a provider with wider readings. It now shifts left or up just enough to stay on screen, and goes back to its saved spot when it shrinks again.

## [1.9.4] - 2026-11-19

### Added
- Russian (`ru-RU`) interface language, selectable under Common settings → Language and picked automatically for a Russian Windows locale. Pause and resume messages, tray tooltips and notifications are translated too (#6).

### Changed
- The compact overlay's short labels (`5H`, `WK`, `AR`, `CR`) are defined in every language's translations instead of as fallbacks in the overlay component, and a test now checks that every language defines exactly the English keys.

## [1.9.3] - 2026-11-18

Includes every change from `1.9.3-preview.1` through `1.9.3-preview.3`.

### Fixed
- The Antigravity `auto` pool sends "Orchestrator (Neon)" to the Gemini pool, where agy now counts it, instead of Argon. Only models whose name includes Argon use the Argon pool.

## [1.9.3-preview.3] - 2026-11-16

### Fixed
- Antigravity quota polls run `agy` with `AGY_CLI_DISABLE_AUTO_UPDATE=true`, so its self-updater no longer opens a console window, and a timed-out or cancelled poll terminates its whole process tree (#4).
- The portable updater helper is a GUI-subsystem program started with `CREATE_NO_WINDOW` and null stdio, so portable updates no longer open a console window (#4).
- A wrong-typed value inside `providerPreferences` falls back for that field instead of loading the whole `settings.json` as defaults.
- Schema v0/v1 migration keeps an explicit nested `protectionEnabled` instead of overwriting it with the legacy `autoPauseOnLowQuota`.
- The status loop wakes when the next reading is due to go stale instead of up to 15 seconds later.

## [1.9.3-preview.2] - 2026-11-15

### Fixed
- Source-specific settings (`claudeLivePolling`, `antigravityLivePolling`, `dshSessionIds`) no longer reset, revoke and re-poll the provider runtimes that do not own them.
- The `CI` and `Release overlay` workflows run `cargo test --workspace`, so the `agent-bridge` guard and statusline tests are part of the gate again.

## [1.9.3-preview.1] - 2026-11-14

### Changed
- Consolidated shared provider bridge logic into the workspace `agent-bridge` crate (`claude-usage-bridge` and `antigravity-usage-bridge`), unified physical rectangle/monitor selection into `geometry.rs`, shared live polling throttling in `live_poll.rs`, and unified the provider bridge settings card into `BridgeConnectionCard.tsx`.
- Unified backend runtime ownership on `AppServices` and `ProviderRegistry` with direct `settings.json` per-provider preferences (`providerPreferences`) while preserving one-way migration for legacy v1–v4 config files.
- Unified frontend monitor updates onto a single `monitor_updated` / `get_monitor_snapshots` IPC stream and split monolithic backend modules (`commands/*`, `pause_control/*`).
- Replaced mock-only tray/dock wrapper traits and intermediate action enums with direct pure planners and tested recovery boundaries, and moved Antigravity hook repair out of periodic status polling.
- Replaced the 1-second unconditional backend status loop with `status_wake` notifications plus a 15-second fallback probe when Codex protection is enabled.

### Removed
- Retired unconsumed scalar burn-rate telemetry/replay modules (`personal.rs`, `shadow.rs`, `replay*`, `burn-rate-shadow-evidence.jsonl`), historical handoff/research scripts (`docs/handoff/*`, `scripts/burn-rate-*.mjs`, `scripts/affine-parity-fixture.mjs`), and the permanently disabled `autoResumeAfterQuotaReset` UI/disk state machine (`pause-resume-state.json`), keeping `Legacy`/`Weighted`/`Personalized` (`AffineCalibration`) forecasts, existing `burn-rate-state.json` migration, and in-memory manual thread resume intact.

## [1.9.2] - 2026-11-14

### Fixed
- Expired Claude CLI login renewal now runs inside a bounded Windows process job. When `claude plugin list` or `claude doctor` ends or times out, the overlay reaps the whole command tree, including processes left behind by a batch shim. This prevents repeated renewals from accumulating Claude Code and console host processes.

## [1.9.1] - 2026-11-14

### Changed
- Antigravity now shows the Argon weekly (WTU) limit as a third reading, `AR`, after 5H and WK, in the overlay and the tray tooltip. The readings are always 5H, Gemini weekly and Argon weekly, whichever quota pool is selected or picked by Auto; when Argon is the pool, WK still shows Gemini's weekly limit and the weekly burn rate moves to AR. Low-quota protection, notifications and burn rates keep acting on the selected pool's own limits. The docked edge pill still shows two bars.

## [1.9.0] - 2026-11-13

### Added
- First-class **Antigravity** (`antigravity`) provider support alongside Codex, Claude, and DSH, with an independent monitor, tray/overlay/carousel integration, settings tab, and localization in `en-US`, `zh-CN`, and `zh-Hant`.
- Live `agy /usage` polling (`antigravity_live_polling`, enabled by default) paired with the bundled `antigravity-usage-bridge.exe` (`statusline` quota capture into `%LOCALAPPDATA%\CodexUsageOverlay\antigravity-rate-limits.json` with chaining/backup of `~/.gemini/antigravity-cli/settings.json`, plus `PreInvocation`-only low-quota guard via `~/.gemini/config/hooks.json`).
- Multi-pool Antigravity selector (`auto`, `gemini`, `argon`, `3p`) with pool-isolated burn-rate history (`antigravity-<pool>`) and optional AI Credits extraction.
- Colourful four-pointed Gemini star provider logo for Antigravity in the overlay and settings tabs.

### Changed
- Fixed Windows `.cmd` shim hook quoting for the Antigravity bridge so installed hook/statusline commands invoke reliably under paths and shells with spaces.
- With automatic update checks on, check right at launch instead of 15 seconds later, then every 12 hours as before. A failed check retries after 30 seconds, 2 minutes and 10 minutes before falling back to that interval.
- Always notify when an automatic check finds an update. With automatic installation on, the notification says the update has been downloaded and installs when you quit, instead of downloading silently. Notifications now come from the app itself, so one found right at launch is not lost while the overlay is still loading.

## [1.8.5] - 2026-11-11

### Fixed
- Keep a closed tray menu closed. The hidden menu still re-measures itself when its content changes, and that relayout used to show and focus it again, so status changes such as auto-pause acting on low quota popped the menu open. Only a tray click opens it now; an open menu resizes without taking focus again.

## [1.8.4] - 2026-11-11

### Fixed
- Recover a missing Windows tray icon in place using its original native window and identity. Background quota updates no longer remove and recreate tray resources, preventing abandoned windows and duplicate icons after Explorer restarts.
- Serialize tray updates and recovery on the Windows owner thread. Retain the 30-second recovery backoff and repaint the latest quota and tooltip after recovery.

## [1.6.0] - 2026-11-03

### Added
- Automatic DSH Desktop discovery and connection through its official CLI and bundled companion 0.1.1. Enabled DSH monitoring continues while another provider is displayed; subscription accounts are selected for reading, while pause targets always require explicit authorization.
- Stable multi-provider monitoring, independent protection, cached logo switching, remembered visibility and selected-provider tray rendering from the 1.6.0 previews.

### Fixed
- Integrate DSH connection changes with per-provider commit gates and cancellation. Background disconnect clears saved bindings; stale generic settings patches cannot bypass connection-revision checks for pause targets.
- Clarify localized settings and fix collapsed percentage-grid rendering and scaling; the grid setting is visible only when edge auto-hide is enabled.

## [1.6.0-preview.4] - 2026-11-03

### Fixed
- Freeze the previous DSH runtime before reconnecting or disconnecting its shared transport. Already dispatched requests finish before the connection changes; queued reads and unsent pause requests are canceled before the new binding becomes active.
- Recheck source eligibility under the refresh commit gate so a read queued before monitoring was disabled cannot start afterward. Two regressions verify that canceled work neither reads/writes usage history nor consumes pause attempts.

## [1.6.0-preview.3] - 2026-11-03

### Added
- Independent background monitoring and burn-rate histories for all available enabled Codex, Claude and DSH providers. Display selection and per-provider monitoring/protection settings are separate; legacy protection enablement migrates only to the previously selected provider.
- Click or keyboard-activate the overlay logo to cycle available providers using their cached readings. New controls and descriptions support English, Simplified Chinese and Traditional Chinese.

### Fixed
- Show/hide state persists across launches; hidden startup avoids a visible flash while monitoring continues.
- Tray quota rings follow the displayed provider and retain its cached values on temporary read failures. Background providers cannot overwrite the selected icon.
- Provider-scoped cancellation, immutable history stores and monotonic status revisions preserve source isolation during account changes. DSH attempt deduplication survives account switching and display changes.

## [1.6.0-preview.2] - 2026-11-02

### Changed
- Settings explain edge docking, percentage-grid behavior, layout, transparency, quota visibility, burn rate, click-through, usage sources and refresh cadence in English, Simplified Chinese and Traditional Chinese. Descriptions are associated with their controls for assistive technology.
- The percentage-grid option is visible only while edge auto-hide is enabled. Hiding it preserves the saved preference.

### Fixed
- Empty docked quota tracks now have a visible background in both themes, and scaling above 100% no longer clips the bars or grid.
- Provisional expanded-window sizing reserves space for the provider logo before the frontend measures the capsule.

## [1.6.0-preview.1] - 2026-11-02

### Added
- Independent DSH Codex subscription source with explicit instance/account/session selection, isolated histories and source-generation guards. Failed DSH reads never fall back to the local Codex account.
- Restricted zero-dependency Desktop companion (`dsh-codex-usage-overlay-bridge-0.1.0.tgz`) with private loopback pairing, exact RPC schemas, bounded requests and Windows ACL enforcement. Host/OAuth credentials are not read or copied.
- Opt-in cooperative pause for explicitly bound, running ordinary DSH sessions. DSH thresholds default to 0% and are separate from local Codex; dispatch requires fresh matching quota and active-account observations.

### Safety and validation
- DSH requests only send fixed localized pause text through `steer`, not a hard interruption or automatic resume. Accepted requests are not proof that the model stopped; a fully exhausted account may be unable to process the message.
- Source changes and cancellation revoke unsent actions. Once transport begins, uncertain outcomes are not retried automatically; instance/account/session/quota-cycle attempts survive source switches in the current process.
- Local validation: 415 main-library and 10 helper Rust tests passed (7 ignored), 153 frontend tests passed, 15 companion tests passed on both Node 22 and 24, production build and packaging checks passed. Actual DSH installation, live delivery and visual WebView acceptance remain unverified, so the first DSH release is a preview.

## [1.5.1] - 2026-11-01

### Fixed
- Expired Claude CLI logins are renewed again. `claude auth status`, which 1.5.0 ran for this, only reports the stored login and does not renew it, so live reading stopped about eight hours after sign-in. The overlay now runs `claude plugin list`, then `claude doctor` if the login is still expired, at most every ten minutes. Both make Claude Code renew its own login without starting a session or using quota; the overlay still never writes the credentials.

## [1.5.0] - 2026-11-01

First stable release with Claude usage limits, live Claude reading, provider logos and the preview update channel from the 1.5.0 previews.

### Fixed
- Live Claude reading no longer stops when the terminal CLI's login expires (after about eight hours). The overlay runs `claude auth status`, at most every ten minutes, so Claude Code renews its own login without using quota; the overlay still never writes the credentials.
- A failed live Claude read, or a `Retry-After` wait, no longer blanks the overlay: it keeps showing the last stored reading with its age, and Settings shows the live failure. Refused requests now wait for the server's retry time instead of being repeated every poll.
- Claude read failures no longer report a Codex "executable discovery" stage.
- The tray icon stays visible on a dark taskbar without a reading: the rim and unread rings are lighter. If the shell has lost the icon, the next update registers it again.

### Changed
- Future previews carry numbered app versions (`1.6.0-preview.1`), so the updater offers each preview the next one and then the stable release. The MSI gets the preview number as its fourth version field (`1.6.0.1`). The 1.5.0 previews already report 1.5.0, so the updater does not offer them this release; install it manually once.

## [1.5.0-preview.2] - 2026-10-31

### Added
- Opt-in live reading of Claude limits for the desktop app and IDE extensions, which never run a statusline. It reads the terminal CLI's login from `.credentials.json` for each request (never stored or refreshed), throttles the usage endpoint to once a minute, and stores readings in the local snapshot so the guard hooks use them.
- Provider logo (OpenAI / Claude) at the start of the capsule in place of the "Claude" text label, with a **Show provider logo** toggle (on by default). Marks from Simple Icons 16.36.0 (Claude, CC0) and LobeHub Icons 1.101.0 (OpenAI, MIT).

### Changed
- A missing Claude sample is reported as "No Claude limits yet" instead of "Claude Code is not connected". Settings explains that only the terminal CLI feeds the statusline, and that a missing terminal login blocks live reading.

## [1.5.0-preview] - 2026-10-31

### Added
- Optional preview update channel ("Include preview releases", off by default). When enabled, update checks read the `latest.json` of the highest-versioned published release, preview or stable. The manifest is still signature-verified by the updater.
- Claude usage limits as a second usage source, selected in Settings. The 5-hour and weekly windows come from the `rate_limits` data Claude Code passes to its statusline (Claude Code 2.1.80+, Pro/Max sign-in). The overlay reads no credentials and makes no network requests.
- Bundled `claude-usage-bridge.exe` helper with one-click Connect/Disconnect. It is registered as Claude Code's statusline and guard hooks, chains the user's existing statusline, backs up `settings.json` once, and removes only its own entries on disconnect.
- Claude quota guard: with protection on, `UserPromptSubmit` and `PreToolUse` hooks refuse new prompts and tool calls at or below the thresholds, with a localized reason. It fails open whenever the quota is uncertain.
- Provider-aware tray tooltip, overlay label and protection status. Burn rate and reset state are kept per provider.

### Changed
- `serde_json` preserves key order, so editing Claude Code's settings keeps the user's layout.
- Portable updates also replace the Claude bridge when the archive contains one.

## [1.4.1] - 2026-10-23

### Fixed
- Accept delayed quota responses within a shared 45-second refresh budget, with one bounded retry for early transient failures and cancellable helper cleanup.
- Recover from transient read failures after 15 seconds, then back off progressively, instead of immediately waiting two minutes at the default polling interval.
- Return the actual shared failure to concurrent refresh callers instead of treating cached usage as a successful refresh.
- Count pause/resume observation freshness from quota-request start; responses older than 30 seconds remain usable for display while protection waits for fresh data. Manual resume refreshes quota and checks freshness and settings again before dispatch.
- Keep protection freshness independent of failure backoff, so a longer retry interval cannot make old quota appear fresh again.

### Added
- Bounded local quota-read history with per-stage timings, structured error categories, safe executable/version metadata, and summarized helper diagnostics. Successful recovery retains the last failure evidence.
- Localized reading, retrying, next-check countdown, and retained failure/timing details in Settings.

## [1.4.0] - 2026-10-23

### Added
- Localized pause requests matching the overlay display language (`"暂停"` for zh-CN, `"暫停"` for zh-Hant, `"Pause"` for en-US/default).
- Assisted safe resume mechanism: when quota resets and completes verification (two samples $\ge 15$s apart, $\ge \text{threshold} + 2\%$), the resume plan transitions to `Ready`. Settings provides a one-click `[Resume chat]` action button to dispatch localized continuation signals (`"继续"` / `"繼續"` / `"Continue"`).
- Quota check safeguard preventing premature manual resumption when quota is still below the threshold (`quotaStillLow`).
- Versioned Smart Pause status in Settings, the tray menu and tooltip, with sample age, effective polling cadence, per-active-period outcomes and separate accepted-request/verified-interruption counters.

### Fixed
- In-thread message routing: Route `tools/call` caller identity to the target thread ID rather than an arbitrary transcript UUID, eliminating empty "ghost" chats in the desktop client and avoiding cross-chat badges.
- Cancel unsent Smart Pause requests when newer quota data, read failures or settings changes supersede a delivery batch.
- Replace PowerShell test fixtures with compiled Rust test helpers, resolving setup timeouts in CI while preserving cleanup regression coverage.
- Bounded batch delivery and rotation to prevent starvation of later sessions by a slow target.
- Await Codex initialization before requesting usage, report initialization errors immediately, and clean up the reader process with bounded timeout.

### Changed
- Poll every 15 seconds near a pause threshold while protection is enabled, returning to the normal interval with two-sample hysteresis.
- Upgrade `actions/setup-node` from v4 to v6 in CI and release workflows.
- Send pause-only cooperative requests without asking Codex to create external continuation timers.

## [1.4.0-preview.1] - 2026-10-23

### Fixed
- Replace the Windows PowerShell lifecycle-test helper with the compiled Rust test executable. The first preview's CI timed out waiting for all four shell helpers to become ready, before testing reader cleanup. All four lifecycle regressions remain active with the same startup, request, cancellation and process-exit deadlines.

### Changed
- Upgrade `actions/setup-node` from v4 to v6 in CI and release workflows to remove the deprecated Node 20 action runtime. The project build continues to use Node 22.

## [1.4.0-preview] - 2026-10-23

### Added
- Versioned Smart Pause status in Settings, the tray menu and tooltip, with sample age, effective polling cadence, per-active-period outcomes and separate accepted-request/verified-interruption counters. Connection health retries while protection is enabled.
- An explicit automatic-resume preference (default off) and schema-versioned resume eligibility store. Raw quota recovery, freshness, account/activity identity, expiry, restart review and unknown-submission safeguards are covered offline. Automatic execution stays disabled on the current cooperative connection.

### Fixed
- Cancel unsent Smart Pause requests when newer quota data, read failures or settings changes supersede a delivery batch. Preserve accepted requests for de-duplication when a newer low sample describes the same account, active period and quota cycle.
- Reject malformed bridge listings instead of treating them as a successful observation of no active sessions.
- Await Codex initialization before requesting usage, report initialization errors immediately, and clean up the owned reader process on cancellation and early errors with a bounded cleanup deadline.
- Match quota windows by their reported duration and reject malformed or unrelated buckets. Retain positional compatibility when older responses omit the duration.
- Rotate delivery attempts after bounded batches so a slow first target cannot permanently starve later chats. Keep inactive-period status history from appearing as a current pause request.

### Changed
- Poll every 15 seconds near a pause threshold while protection is enabled, recover to the user's normal interval with two-sample hysteresis, and back off after failures. Settings changes interrupt the old polling sleep; long reads do not queue catch-up bursts.
- Send pause-only cooperative requests. Do not ask Codex to create external continuation timers. Existing external tasks are not cancelled by this change.
- Clarify in all three settings languages and both READMEs that Smart Pause is cooperative; acceptance does not verify actual stopping. Direct interruption and automatic continuation require capabilities that have not been established on this desktop connection.

## [1.3.3] - 2026-10-20

### Fixed
- The shadow audit slot is now persisted in its cleared state. An event that reached the local evidence log is no longer left behind in `burn-rate-state.json`, so a restart can no longer append the same evidence a second time and push real history out of the bounded log.
- A pending five-minute interval is no longer blind while the audit slot is occupied. A quota cycle, an overnight resume, a confirmed correction, a decrease or a saturation in that window latches the rejection on the interval, and the rejection is reported as soon as the slot is free — with the observation that caused it, not with the tick that finally reported it. An interval can no longer survive a quota cycle and train the learner across it.
- A restored pending interval is validated against the production quota state before it is resumed: the percentage range, the reset timestamp, the published and personalized rates, the learner snapshot, the segment identity and the observation timestamps.
- The smart pause handshake no longer repeats the same read-only call for every caller identity of a pipe that already answered without an active session.
- The active periods are released when the auto-pause switch is off or the quota is back above the threshold, so a session that returns in that window is paused again instead of being swallowed by the de-duplication ledger of its previous period.
- The bridge connection status is no longer stuck at `Unknown` while the quota is comfortable. A read-only handshake probe answers it, and the probe never sends a message to a session.

### Changed
- While the audit slot is occupied, the pending interval keeps advancing (`lastValidAt`) instead of being frozen, but it is still not settled and the learner does not move. A busy audit slot no longer costs a learning interval that the quota really produced.

### Verification
- Frontend: 97 tests passed; TypeScript/Vite production build passed.
- Rust: 293 regular tests passed, 0 failed, 4 pre-existing ignored replay tests unchanged; locked Cargo check with `--all-targets` passed with no warnings.
- Mutation gates: 10 of 10 single-mutation probes (the plan's M1–M6) turned a named test red. The first run exposed one probe that no test covered, and the missing regression test was added.
- Estimator parity: the 13 committed replay evidence files stay byte-identical.
- The version is `1.3.3` in all six release locations.

### Scope
- The shadow stack stays a shadow: **no user-visible behavior changed.** The personalized rate is still internal evidence and is never published.
- The packaged and native smoke validation could **not** be performed on this machine. The restart without a duplicate append, the paused-again session after the switch was toggled and the real bridge status are covered by the automated tests only.

## [1.3.2] - 2026-10-20

### Added
- An invisible 5-hour personalization stack that collects causal feedback for a later publication decision: the Fixed Weighted candidate promoted to production code, a frozen multiplicative learner (`A0=B0=10`, `lambda=0.99`, `c=clamp(A/B,0.75,1.50)`, decayed evidence `E`, trust `g=E/(E+8)`), a five-minute pending interval with a complete causal origin snapshot, a v2 state subtree with an algorithm-version boundary and an at-least-once audit outbox, and a bounded, de-identified local evidence log.
- The burn-rate state schema moved from v1 to v2. A v1 file keeps its 5H and Weekly crossing history and gains a neutral shadow subtree; a malformed shadow subtree keeps the recoverable quota history; an algorithm-version mismatch keeps the history and the audit identity and resets only the incompatible learner state.
- Offline gates that keep the committed replay evidence honest: the replay suite now imports the production weighted helper, and `scripts/check-replay-evidence.mjs` compares the regenerated evidence with the committed files byte by byte.

### Fixed
- The audit slot is now guarded for every event, not only for the personal outcome. A lifecycle transition during an occupied slot could overwrite an unappended matured or rejected event and destroy it for good, while the learner state had already advanced.
- A retained audit event is flushed before the next sample is processed, so a transient append failure no longer drops one five-minute learning interval.
- A backwards observation no longer records a negative gap duration.
- A quota cycle, an overnight resume and a confirmed correction are recorded with their own stable codes instead of one shared code.
- A pending interval that carries another algorithm version is discarded when the shadow state is normalized.

### Verification
- Frontend: 95 tests passed; TypeScript/Vite production build passed.
- Rust: 284 regular tests passed, 4 pre-existing ignored replay tests unchanged; locked Cargo check passed with no warnings.
- Estimator parity: the regenerated real-history forecast matches the pre-refactor baseline in all 318 rows with a **maximum prediction deviation of 0**, and the 13 committed evidence files stay byte-identical.
- Review: the shadow implementation was reviewed before the release gate by an independent read-only reviewer, which first reproduced the published behavior of the base commit side by side. The review found one critical, one major, seven minor and two nit defects; all of them are fixed and each fix has a regression test that turns red when the rule is removed.

### Scope
- Shadow only: **no user-visible behavior changed.** The overlay, the pill, the tray, the notifications, the settings, the polling cadence and the frontend DTO are untouched, and the frontend suite is unchanged. The personalized rate is internal evidence and is never published.
- The packaged and native smoke validation of the plan could **not** be performed on this machine. The restart, pending resume/reject, account switch, quota reset, log retry and the 30/60/120/300-second cadence behavior are covered by the automated tests only.

## [1.3.1] - 2026-10-19

### Added
- Independent, persisted 5-hour quota and Burn Rate visibility switches, enabled by default for fresh and upgraded profiles, with English/Simplified Chinese/Traditional Chinese labels.
- Weekly-only expanded overlay, centered single-bar edge pill, and large single-ring tray presentation when 5H is hidden.
- Optional low-quota auto pause: a cooperative `暂停` request is sent to the running Codex session through the desktop client's own control plane, and a 5-hour trigger asks Codex to schedule a one-time task that sends `继续` two minutes after the reset. Off by default; `autoPauseOnLowQuota`, `autoPauseFiveHourThresholdPercent` (5 %) and `autoPauseWeeklyThresholdPercent` (2 %) are persisted settings with English/Simplified Chinese/Traditional Chinese labels.
- New `src-tauri/src/pause_control.rs` module: the threshold and message decisions, the in-memory de-duplication ledger, the ordered bridge-candidate discovery (`codex-app-tools-*` first, `codex-browser-use-*` as the legacy fallback) and the Windows named-pipe transport.
- A read-only bridge status command that reports whether a candidate answered the `list_threads` handshake and how many pause requests were positively confirmed; it never claims a delivery the client did not confirm.
- Offline production-entry tray lifecycle tests and a repeatable Edge layout QA runner.
- Offline weighted crossing-regression/idle/migration prototypes and a repeatable 240-parameter replay search with matched legacy accuracy/response evidence.
- Offline fractional-interpolation and adaptive-window ablations with actual Weekly polling cadences, independent-observation change detection, conditional recovery and committed matched stability/response/stress summaries; [validation remains partial](docs/handoff/2026-10-03-burn-rate-adaptive-validation.md).
- Private-log quota extraction and causal real-history forecast comparison across nine candidates, with availability, chronological checks and committed aggregate evidence; [real usage favors fixed weighting as the next candidate](docs/handoff/2026-10-03-burn-rate-real-usage-validation.md), without production integration.

### Fixed
- Apply the saved tray mode during cold startup, read failures and settings changes without cached usage; preserve pending/error tooltips and cached data until recovery.
- Repaint display preferences immediately without fetching usage; invalidate dock geometry for either switch and size temporary expansion from the visible composition.
- Increase temporary grouped height and credit width budgets to cover measured content, and keep all default settings controls visible at 960x620.
- Preserve the collapsed pill's session anchor across display switches and background refreshes, clamping the actual pill to the selected work area.
- Reserve 120px per quota when Burn Rate is hidden so 100% readings fit during expansion; include full-quota fixtures in browser QA.
- The caller-identity discovery accepts the compressed `.jsonl.zst` session transcripts and reads the thread UUID from before the extension chain, which is where the current Codex client puts it.
- The auto-pause active periods are released again when the client reports no active session. An empty listing used to be treated as a failed handshake, so the periods were never refreshed and a session that went idle and came back was paused only once per quota cycle for the life of the process.
- The bridge status follows the last handshake instead of staying `available` after the bridge stopped answering; a confirmed listing with no active session counts as an answered bridge, not a missing one.
- The bridge candidate discovery no longer runs while the app-wide lock is held. It runs on the blocking pool, and the session-directory walk is bounded at 32 files and visits the newest names first.
- A session that the listing reports twice, once with and once without a `hostId`, is contacted once, using the record that carries the host id.
- A 5-hour reset further than six hours away is no longer turned into a scheduled instruction to wait for days; it falls back to the plain `暂停`. The remaining time is computed with an overflow check, so a malformed reset value cannot produce a plausible looking duration.
- The session listing parser tolerates one extra layer of JSON encoding instead of silently emptying the target list.

### Verification
- Frontend: 95 tests passed; TypeScript/Vite production build passed.
- Rust: 201 regular tests passed, including a real Windows named-pipe protocol simulation and an offline run of the production refresh path through an injectable transport; locked Cargo check passed with no warnings.
- Review: the smart pause implementation was reviewed before the release gate, once read-only and once by mutating the production logic. The active-period release, the five-second batch deadline and the quota-cycle expiry each have a regression test that turns red when the rule is removed.
- Browser: 406 offline Edge layout cases passed, including normal and 100% quota fixtures; all four tray lifecycle regression mutations were detected during initial implementation.
- Bridge: the read-only `list_threads` handshake was exercised against the running Codex desktop client — pipe discovery, caller-identity discovery, the framed JSON-RPC `tools/call` and the session-record shape. No session was active at that moment, so no message was sent. The client's handling of the synthetic `turnId` was traced in the installed package: the schema only requires a non-empty string, and the send path routes by the target thread id.
- Estimator: the separately executed fixed estimator grid still generates 240 candidates with zero passing its current combined gates; the adaptive ablations still produce 5676 result rows and preserve the broader response/excursion regressions explicitly.

### Scope
- Selected path: display-only. The optional Phase 5 weighted estimator, idle metadata and migration remain deferred from production after the offline parameter search failed the current combined gates. Raw accuracy standards and stability/response tradeoffs are documented in the [replay report](docs/handoff/2026-10-03-burn-rate-estimator-replay.md). The v1.3.0 production estimator and state schema remain unchanged.
- The auto-pause feature is opt-in and ships dark: the code path, the automated tests and the read-only handshake are verified, but a real `send_message_to_thread` delivery, the one-time scheduled `继续` task and the signed package are **not**. The [handoff](docs/handoff/2026-10-19-v1.3.1-smart-pause-implementation.md) records each acceptance layer separately.
- Version metadata, the frontend, the Rust crate and the Tauri config now read 1.3.1, with 1.3.0 kept as the upgrade and rollback baseline. Packaging, signing and publication await the native WebView2/tray/hover/mixed-monitor smoke checks, which are still outstanding.

## [1.3.0] - 2026-10-02

### Added
- Account-level 5-hour and weekly Burn Rate estimates derived from observed quota crossings, with idle decay, long-gap segmentation, reset/correction handling, and account-switch isolation.
- Persistent Burn Rate estimator state in `burn-rate-state.json`, including accepted observation timing and bounded crossing history.
- Expanded-overlay Burn Rate display on the second row beside each reset countdown, with bounded `—`, `<0.1%/h`, and `>999%/h` presentation states.

### Changed
- Split raw Codex rate-limit snapshots from the UI-facing usage model so raw `usedPercent` precision remains `f64`.
- Unified background, manual, and post-reset usage refreshes behind one backend processing path and limited the Codex client lock to app-server I/O.
- Replaced the duplicate React startup fetch with listener-first, cache-only `get_last_usage` startup hydration.
- Increased provisional dock expansion geometry for the wider quota metadata row while keeping final sizing content-driven.

### Fixed
- Suppress Burn Rate output when the current quota sample is unavailable or invalid while preserving valid historical estimator state for recovery.
- Prevent delayed startup cache hydration from overwriting newer live usage events, including multiple updates within the same second and component cleanup races.

### Verification
- Frontend test suite: 63 tests passed.
- Rust test suite: 119 tests passed.
- Production frontend build completed successfully.
- Interactive Windows DPI/multi-monitor layout checks remain a release smoke-test item.

## [1.2.1] - 2026-09-30

### Changed
- Left-click on the tray icon immediately shows or hides the overlay using its existing dock-aware behavior. Left double-click toggles once, without a delay.
- Right-click exclusively opens or closes the tray menu, retaining its burst debounce.

### Fixed
- Portable updater manifests read the generated signature file instead of mistakenly using Tauri CLI instructions as the signature. Missing, empty, and malformed signatures fail packaging.

### Verification
- Interactive Windows gesture and signed-package smoke checks have not been performed for this patch; historical verification gaps remain documented in STATUS.md.

## [1.2.0] - 2026-09-29

### Added
- **Multi-Monitor Free Dragging & Screen Attribution**:
  - Full-desktop roaming allowing free movement across multiple displays.
  - Majority intersection area arbitration (>50%) determining screen ownership on release, with deterministic 50/50 host tie-breaking.
  - Decoupling of internal display seams from physical outer borders: releases across monitor seams stay expanded without false docking.
  - Safe out-of-bounds snapping and clamping at outer physical screen edges, with authoritative post-drag anchor persistence.
- **Docked Percentage Grid**:
  - Optional 10-equal-segment dividing grid (9 subtle divider lines) on docked capsule progress bars for rapid visual percentage estimation.
  - "Show percentage grid" setting toggle positioned beneath "Auto hide at screen edge", with persistent configuration sync.
- **Two-Column Settings Window Layout**:
  - Refactored settings window to a 960×620 two-column layout (Appearance & Overlay on the left, Notifications & System on the right).
  - Displays all configuration options in a single view with zero vertical scrolling under default settings.
  - Compact sound picker component with single-line path truncation, monospace styling, and compact buttons.

### Improved
- **Tray Menu Compact Sizing & Click Robustness**:
  - Adaptive tray menu width tightening formula (`clamp(280, 500, ceil(textW) + 40)`), eliminating excessive horizontal padding while guaranteeing single-line text in all supported languages.
  - Robust click debounce (280ms) and idempotent Toggle state machine for tray icon clicks.
  - 180ms focus grace period preventing premature collapse when mouse click-through is active.
  - Graceful fallback for Windows notification area flyout rect errors.

### Fixed
- Fixed settings window vertical clipping when both reset notifications have custom sound paths configured.
- Cleaned up internal adapter traits and test doubles for offline falsifiability across tray, focus, and drag session workflows.

---

## [1.1.3] - 2026-09-29

### Added
- Settings window free resize and cross-process geometry persistence.
- Adaptive tray menu popup width calculation based on content width.
- Version badge display in settings window and tray menu.

---

## [1.1.2] - 2026-09-28

### Added
- Mouse click-through mode support via settings toggle and tray menu.
- Automatic update background download, verification, and exit installation.

---

## [1.1.1] - 2026-09-28

### Added
- Grouped capsule and metric stack layouts.
- Auto-docking and edge-hide capabilities.
- 5-hour and weekly reset notifications with custom sound preview.
