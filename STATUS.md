# Status

## v1.11.1 stable source — 2026-11-28

- Combines `v1.11.0-preview.1` and `v1.11.0-preview.2` (sidebar Settings window, the labeled Remaining / Used choice and history retention) with a fix that reports an expired Claude Code sign-in. With Claude live reading on, the overlay reads `refreshTokenExpiresAt` from the credentials file (never the tokens). It stops renewing past that date and shows the expiry on the overlay, in the tray tooltip, in a one-time notification and in Settings → Claude. App and MSI versions are aligned to `1.11.1`; [release notes](docs/releases/v1.11.1.md).
- All CI steps pass locally. The sign-in warnings were checked in a browser preview, not with a real expired sign-in; the Settings layout has not been checked in an installed copy, and the ARM64 packages have not been installed on an ARM64 PC.
- The [release workflow](https://github.com/SeptYagu/codex-usage-overlay/actions/runs/46214079238) published [v1.11.1](https://github.com/SeptYagu/codex-usage-overlay/releases/tag/v1.11.1) as the latest stable release with all 15 assets; the 7 `SHA256SUMS.txt` entries match the uploaded files, and `latest.json` (also served by the stable endpoint) lists all six signed x64 and ARM64 packages.

## v1.11.0-preview.2 source — 2026-11-27

- Implements [the unified usage-history plan](docs/usage-history-unified-implementation-plan.md) stages one and two ([release notes](docs/releases/v1.11.0-preview.2.md)): a labeled Remaining / Used select in the History window, the same choice beside the history entry in Settings, and local disk retention choices of three months, six months, one year or all (the default for new and existing settings). The History window still views at most 90 days. App version `1.11.0-preview.2`, MSI version `1.11.0.2`.
- [Windows CI](https://github.com/SeptYagu/codex-usage-overlay/actions/runs/45953049440) passed on x64 and ARM64. The [release workflow](https://github.com/SeptYagu/codex-usage-overlay/actions/runs/45953697388) published [v1.11.0-preview.2](https://github.com/SeptYagu/codex-usage-overlay/releases/tag/v1.11.0-preview.2) with both architectures' installers, portable ZIPs, signatures, companion package, checksums and a six-platform updater manifest. Installed-package smoke checks remain open.
- The prediction-state recovery assessment is a separate, pending decision. Earlier versions' deleted history cannot be restored.

## v1.11.0-preview.1 source — 2026-11-26

- Reorganizes the Settings window around a sidebar with headed sections ([release notes](docs/releases/v1.11.0-preview.1.md)): General, Overlay, Quota rotation and Usage history pages, then one page per provider with Monitoring, Protection, Display and Notifications. No setting changes meaning or default. App version `1.11.0-preview.1`, MSI version `1.11.0.1`.
- All CI steps pass locally and every page was checked in a browser preview; the layout has not been checked in an installed copy.

## v1.10.1 stable source — 2026-11-26

- Combines `v1.10.1-preview.1` to `v1.10.1-preview.3` (Windows ARM64 packages, the remaining-quota timeline and the usage history reset fixes) with a Remaining / Used switch for the timeline, saved as `historyShowUsed`. App and MSI versions are aligned to `1.10.1`; [release notes](docs/releases/v1.10.1.md).
- All CI steps pass locally. The switch was checked in a browser preview with real history, not in an installed copy; the ARM64 packages have not been installed on an ARM64 PC.

## v1.10.1-preview.3 source — 2026-11-26

- Fixes usage history around an early weekly reset that flickers through 0% ([release notes](docs/releases/v1.10.1-preview.3.md)): 0% readings inside a window that comes back with the same reset time are part of that window, and a window reset well before its reported time ends at the reset. Checked against real Antigravity history (one weekly reset instead of two, 7.85% weekly use for the day instead of 99.19%; Claude and Codex unchanged). App version `1.10.1-preview.3`, MSI version `1.10.1.3`.

## v1.10.1-preview.2 source — 2026-11-26

- Implements the [remaining-quota timeline plan](docs/usage-history-remaining-chart-plan.md): lines, points, hover values and protection thresholds now show remaining percent, with 100% at the top and 0% at the bottom. Daily consumption, window summaries and recorded history keep their existing meanings. App version `1.10.1-preview.2`, MSI version `1.10.1.2`; [release notes](docs/releases/v1.10.1-preview.2.md).

## v1.10.1-preview.1 source — 2026-11-25

- Adds Windows ARM64 packages and treats a 0% usage history window as not in use, so an Antigravity reset is drawn once ([release notes](docs/releases/v1.10.1-preview.1.md)). The Release workflow builds x64 on `windows-latest` and ARM64 on `windows-11-arm`, then merges both into one `latest.json`; the updater stays on its own architecture. App version `1.10.1-preview.1`, MSI version `1.10.1.1`.
- CI passes on both architectures. This is the first build of the ARM64 NSIS and MSI packages; nobody has installed them on an ARM64 PC yet.

## v1.10.0 stable source — 2026-11-23

- Combines the linear previews `v1.10.0-preview.1` to `v1.10.0-preview.3` (usage history, the History window freeze fix and accurate reset times) with no further code changes. App and MSI versions are aligned to `1.10.0`; [release notes](docs/releases/v1.10.0.md).
- Approved for stable after the user looked at the History window in an installed `v1.10.0-preview.3`; all CI steps also pass locally.

## v1.10.0-preview.3 source — 2026-11-23

- Places usage history resets at the provider's reset time ([release notes](docs/releases/v1.10.0-preview.3.md)): a reset through an unused window is one reset instead of two, Claude reset times are whole minutes, an unused Codex window records no sliding reset, and existing files are read with the same rules. Checked against real history from an installed preview.2; signed-installer check still open. App version `1.10.0-preview.3`, MSI version `1.10.0.3`.

## v1.10.0-preview.2 source — 2026-11-23

- Fixes the app freezing when the Usage history window opens ([release notes](docs/releases/v1.10.0-preview.2.md)): Tauri's window builder deadlocks on Windows when called from a synchronous command or a menu event handler, so the window is now built on a worker thread. Confirmed by hand on an isolated debug build (tray menu and overlay menu); signed-installer check still open. App version `1.10.0-preview.2`, MSI version `1.10.0.2`.

## v1.10.0-preview.1 source — 2026-11-23

- Adds local quota usage history ([plan](docs/usage-history-plan.md), [release notes](docs/releases/v1.10.0-preview.1.md)): a 90-day recorder hooked into every successful read, a query layer for timeline, daily consumption and window summaries, and a History window opened from the tray, the overlay menu and Common settings. App version `1.10.0-preview.1`, MSI version `1.10.0.1`.
- Verified locally (all CI steps) and in a browser preview with sample data. Installed-app checks of the window entry points and a full day of live recording are still open.

## v1.9.7 stable source — 2026-11-23

- Combines `v1.9.7-preview.1` (overlay refit after display changes) with the agy 1.5.9 Argon fix: agy now lists the Argon models in the Gemini group and reports no Argon bucket, so the Argon pool falls back to the Gemini limits. App and MSI versions are aligned to `1.9.7`; [release notes](docs/releases/v1.9.7.md) list the remaining installed-package checks.
- Verified locally rather than by waiting on Windows CI: frontend build and 198 tests, Rust workspace tests, DSH companion tests and packaging, packaging regression and Claude process-tree checks.

## v1.9.6 stable source — 2026-11-21

- The stable source combines the three linear preview tags `v1.9.5-preview.1`, `v1.9.5-preview.2`, and `v1.9.6-preview.1`. The app and MSI versions are aligned to `1.9.6`; [release notes](docs/releases/v1.9.6.md) list all fixes and the remaining installed-machine acceptance gaps.

## Five-hour reset notification repair — 2026-11-21

- [Implementation plan](docs/five-hour-reset-notification-plan.md): Codex, Claude and DSH now track original five-hour usage, capture time, account identity and a consumed-window baseline. A fresh explicit idle recovery can alert once; a later deadline alone establishes a new baseline silently. Claude's display-only expiry projection is excluded from decisions. The previous timestamp-only state migrates without a retroactive alert.
- Antigravity's five-hour notification behavior remains on its existing path pending real quota-pool samples. DSH's current upstream parser requires a future reset timestamp, so it can suppress the false first-message alert but cannot prove an idle recovery until a distinct upstream signal is verified.
- The preview source passed [Windows CI](https://github.com/SeptYagu/codex-usage-overlay/actions/runs/44960856684) before `v1.9.6-preview.1` was tagged and published. Installed Windows notification and sound behavior still requires a live smoke test.

## v1.7.0 stable release — 2026-11-07

- [v1.7.0 is published](https://github.com/SeptYagu/codex-usage-overlay/releases/tag/v1.7.0) as a stable, non-draft release and GitHub's latest release. Release commit/tag: `cd4046e` / `v1.7.0`. Version metadata, Windows MSI version and UI version are aligned to 1.7.0; [release notes](docs/releases/v1.7.0.md) cover independent settings, Codex pause/continuation/estimators, quota rotation and the latest delivery/default-language fixes.
- [CI](https://github.com/SeptYagu/codex-usage-overlay/actions/runs/42342626678) and the [release workflow](https://github.com/SeptYagu/codex-usage-overlay/actions/runs/42342634226) succeeded. Local frontend 184/build, Rust main library 481 + helper 10 (8 existing ignored), packaging 7 and 96 synthetic parity origins pass. CI additionally verifies 16 DSH offline tests.
- All nine release assets are present: NSIS, MSI, portable ZIP, three updater signatures, companion 0.1.1, latest.json and SHA256SUMS.txt. Downloaded manifest/signature files were checked for version, three matching platform URLs/signatures and signature packet structure; all four published SHA256 entries match GitHub's server-side asset digests. Manifest/checksum file bytes also match their GitHub digests.
- Native installed-window, mixed-DPI, real audio and live chat/task wake-up acceptance remain unperformed and are documented in the release notes. No local installation or running application replacement was performed.

## Three-plan implementation — 2026-11-06 (SOURCE COMPLETE)

- [Implementation and review log](docs/handoff/2026-11-06-three-plan-implementation.md): all three plans have completed implementation, source review and repairs, with each stage committed and pushed.
- Schema 3 and three fixed settings columns provide provider-specific refresh, notifications and audio preferences. Frontend 165/build, Rust 449 + 10 plus an explicit Registry isolation regression, Edge 634 + 252 and packaging 6 pass. Native installed-window/audio acceptance remains unperformed. No release or installed application changes.
- Repair verification: frontend 167/build and Rust library 452 pass (8 existing ignored). Correlated playback errors, late async failures and partial migrations are covered; a controlled mutation demonstrates the preview race regression detects the old defect.
- Codex customization source milestone: custom messages/absolute continuation templates, quota-cycle deduplication with unknown-submission suppression, selectable Classic/Weighted/continuous Personalized display and cache-only projection. Frontend 173/build and Rust library 461 pass; 13 regenerated replay evidence files remain byte-identical. Review and repair completed: Rust 467, frontend 176/build and the 96-case independent synthetic parity check pass. Response correlation, unknown delivery telemetry, cancellation gates, actual learning cadence and visible capacity refusal are covered. No live delivery or task creation.

- Carousel source milestone: opt-in rotation, provider participation, a 3–30-second slider, effective/manual selection separation, pause aggregation, identity/freshness filtering and stable measured capsule sizing. Frontend 181/build, Rust 476 (8 ignored) and Edge 634 + 252 + 200 pass. Repair complete: frontend 184/build, Rust 478 + 10 (8 existing ignored), all-targets, DSH offline 16, packaging 6 and 96 synthetic parity origins pass. The new App regression detects the old cross-source bug under a controlled mutation and passes after restoration, including StrictMode. No installed/native acceptance or release.

## Multi-agent quota carousel — 2026-11-06 (PLAN)

- [Implementation plan](docs/handoff/2026-11-06-quota-carousel-plan.md) defines opt-in display rotation among eligible Codex/Claude/DSH sources, a matching settings slider from 3–30 seconds in one-second steps (default eight), per-provider participation, 30-second manual hold and interaction/visibility pauses. Slider saves use existing debounce behavior; only successfully committed intervals change scheduling.
- Introduces a single runtime display coordinator distinct from persisted manual selection; requires fresh identity-matched cached readings, consistent overlay/tray/refresh targets and zero automatic settings writes or forced quota reads.
- Coordinates with the independent settings and Codex customization plans. Documentation only; no application/configuration changes, messages, schedules, release or installation.

## Independent provider settings columns — 2026-11-06 (PLAN ONLY)

- [Implementation plan](docs/handoff/2026-11-06-independent-provider-settings-columns-plan.md) specifies a collapsible common area and fixed Codex/Claude/DSH columns, with a 1320×800 default and responsive wrapping.
- Extends provider preferences with independent refresh intervals, reset notification switches and sounds; defines schema 3 migration, compatibility mirrors, explicit provider-bound saves and playback identity so concurrent columns do not share errors or preview state.
- Links the Codex customization plan and resolves their UI/schema assumptions for joint implementation. Documentation only; production code, version, user settings, histories and running applications are unchanged. No release, installation, messages or schedules.

## Codex customization implementation plan — 2026-11-06 (PLAN ONLY)

- [Implementation plan](docs/handoff/2026-11-06-codex-custom-pause-continuation-estimator-plan.md) specifies independent 5H/Weekly pause messages, an explicitly applied scheduled-continuation preset and classic/weighted/experimental personalized 5H estimation on baseline `ef98b6d` (v1.6.0).
- Covers existing multi-provider runtime integration, send-time rendering, delivery uncertainty and deduplication, continuous calibration, side-effect-free cache projection, compatible persistence and phased automated/native acceptance. Upgrades retain pure pause messages and the classic estimator by default.
- Scheduling refinement: the overlay computes reset time plus 120 seconds and renders `{resume_at}` as one absolute date/time with UTC offset and time-zone identity. The receiving chat schedules that instant without adding another delay; acceptance includes rollover, DST, expired targets and delivery-time invariance.
- Documentation only. Production code, version, saved preferences, estimator history and running applications are unchanged. No messages or schedules were created; release and installation are outside this milestone.

## v1.6.0 stable release — 2026-11-03

- Reviewed and merged `feat/dsh-auto-connect` as `47db6e7`, adapting its singleton and binding commands to independent background providers. Removed the merged local and remote `tauri-rewrite` branch.
- Integration fixes cover background attach/bind/disconnect, display-switch stability, disabled-monitor handshake cancellation, and guarded target revisions. All 18 DSH transport regressions pass. Final release validation and remaining native limits are recorded in the [release notes](docs/releases/v1.6.0.md).
- Version was explicitly confirmed as `v1.6.0` stable; existing v1.5.0/v1.5.1 releases remain unchanged. Preview.4's earlier publication workflow was canceled and no preview.4 release exists.

## v1.6.0-preview.4 preparation — 2026-11-03

- Preview.3 was pushed and published successfully. A final-review DSH reconnect cancellation race is fixed in this follow-up; the published tag is unchanged.
- Reconnect/disconnect freezes the old runtime before transport replacement, and queued refreshes recheck eligibility under the source gate. Local checks pass: 161 frontend tests, production build, 424 main-library + 10 helper Rust tests (7 existing ignored). Native smoke limitations remain as documented in the [release notes](docs/releases/v1.6.0-preview.4.md).

## v1.6.0-preview.3 preparation — 2026-11-03

- Multi-provider monitoring, independent protection, logo switching, persisted show/hide and selected-provider tray rendering are implemented. Schema 2 preserves histories and enables protection only for the previously selected provider on migration.
- Validation and native-access limits are recorded in the [implementation report](docs/handoff/2026-11-03-multi-provider-implementation.md). [Release notes](docs/releases/v1.6.0-preview.3.md).

## v1.6.0-preview.2 preparation — 2026-11-02

- Clarified settings descriptions in English, Simplified Chinese and Traditional Chinese. The percentage-grid toggle is shown only when edge auto-hide is enabled; its saved preference survives hiding.
- Fixed invalid empty-track background colors and scaled pill clipping. Provisional hover expansion now reserves space for the provider logo.
- Local validation: 156 frontend tests, production build, 415 main-library + 10 helper Rust tests (7 existing ignored), 15 companion tests, companion packaging, 7 packaging regressions and 1,402 Edge rendering cases passed. General Settings checks allow intentional column scrolling and verify every control remains reachable.
- Native WebView2, mixed-monitor hover, installed-package smoke checks and real DSH pause remain unverified for this preview. [Release notes](docs/releases/v1.6.0-preview.2.md).

## v1.5.1 release — 2026-11-01

- v1.5.0's renewal did not work: live Claude reading stopped when the CLI login expired at 06:56 and stayed on that reading for six hours. `claude auth status` renews an expired login only when `CLAUDE_CODE_ENTRYPOINT` is set (as inside a Claude Code session, where the 1.5.0 check was made); started by the overlay it just reports the stored login.
- Checked with a throwaway `CLAUDE_CONFIG_DIR` holding an expired fake login and a copy of `~/.claude.json`, without the session's variables: `auth status` and `auth status --text` leave it alone; `plugin list`, `plugin marketplace list` and `doctor` attempt the refresh and write no other files. `renew_login` now runs `plugin list`, then `doctor`, and stops once `.credentials.json` holds a valid login (`src-tauri/src/claude/live.rs`).
- Not yet observed end to end with the real login: the current one expires at 20:58.

## v1.5.0 release preparation — 2026-11-01

- Live Claude reading stopped when the terminal CLI's login expired (about eight hours after sign-in). `claude auth status` renews it without a session; the overlay now runs it at most every ten minutes on an authentication failure (`src-tauri/src/claude/live.rs`). Failed or rate-limited live reads keep the stored reading and honor `Retry-After`.
- The tray icon without a reading was a near-black disc, close to invisible on a dark taskbar; the rim and unread rings are now lighter. A failed icon update re-registers the tray icon (throttled to every 30 seconds). Neither was observed on the taskbar: the screen was locked during the investigation.
- Previews now carry numbered versions (`X.Y.Z-preview.N`) so the updater can order them; the MSI takes `X.Y.Z.N` through `bundle.windows.wix.version`. Packaging requires the tag to equal `v` + app version.
- Target tag: `v1.5.0` (stable), with [release notes](docs/releases/v1.5.0.md).

## v1.5.0-preview.2 — 2026-10-31

- `v1.5.0-preview` received no Claude limits on a desktop-app-only machine: the desktop app never runs a statusline. Added opt-in live reading (`src-tauri/src/claude/live.rs`). It uses the terminal CLI's `.credentials.json` login, throttled to one request a minute, and writes readings to the snapshot the guard hooks read.
- On this machine `.credentials.json` holds empty tokens: the desktop app keeps its login elsewhere. The overlay reports this as a sign-in requirement. A successful live read still needs a terminal `/login`.
- Replaced the "Claude" capsule label with provider logos fetched from Simple Icons (Claude, CC0) and LobeHub Icons (OpenAI, MIT), with a show/hide setting.
- App version stays 1.5.0, so the in-app updater does not offer this preview to `v1.5.0-preview` installs.

## v1.5.0-preview release preparation — 2026-10-31

- Added an opt-in preview update channel (`includePrereleaseUpdates`). It resolves the highest-versioned published release's signed `latest.json` through the GitHub API (`src-tauri/src/update_channel.rs`), reusing the updater's reqwest/rustls stack with no new crates.
- All six version locations are aligned at 1.5.0. The target tag is `v1.5.0-preview`, with [release notes](docs/releases/v1.5.0-preview.md). Published packages are built and signed by GitHub Actions from the tag.

## Claude usage limits — 2026-10-31

- Added Claude as a second, switchable usage source. The `claude-usage-bridge` helper (`src-tauri/src/bin/claude_bridge.rs`) is registered as Claude Code's statusline command and stores the statusline `rate_limits` in `claude-rate-limits.json`. The overlay maps that snapshot onto the existing sample type (`src-tauri/src/claude/source.rs`), so burn rate, reset notifications, tray and dock are reused. Learner and reset files are per provider.
- The low-quota guard for Claude runs as Claude Code `UserPromptSubmit` / `PreToolUse` hooks served by the same helper. Codex Smart Pause, resume and bridge probing are skipped in Claude mode.
- Connect/Disconnect edits `~/.claude/settings.json` with a one-time backup and chains the existing statusline (`src-tauri/src/claude/install.rs`).
- Release packaging builds the helper before `tauri build`, so NSIS and MSI install it as a Cargo binary. It is also added to the portable ZIP. A first `v1.5.0-preview` release run failed in WiX (ICE30) because the bridge was also declared as a bundle resource; the resource was removed, and the run published nothing.
- Validation: Rust, frontend, production build, packaging fixtures and a local NSIS build that includes the bridge. A live Claude Code session and an installed-package smoke test have not been run yet.

## v1.4.1 quota read reliability — 2026-10-23

- Implemented the [quota reliability plan](docs/handoff/2026-10-23-quota-read-reliability-plan.md): one 45-second refresh budget, one bounded early transient retry, completion-based recovery polling starting at 15 seconds, shared failures for concurrent callers, conservative action freshness, and bounded retained diagnostics.
- Settings shows reading/retry progress, recovery countdown and last failure/success timing in all three languages. Slow responses update display without extending the 30-second pause/resume action window.
- Validation: 355 regular Rust tests, locked all-target check, 113 frontend tests, production build, six packaging fixtures and 616 Edge rendering cases passed. Three native read-only quota samples at normal cadence succeeded with owned-process cleanup. [Implementation record and smoke limits](docs/handoff/2026-10-23-quota-read-reliability-implementation.md).
- All release versions are aligned at 1.4.1. Target tag: `v1.4.1`; [release notes](docs/releases/v1.4.1.md). Published packages are built and signed by GitHub Actions from the tag.

## v1.4.0 stable release preparation — 2026-10-23

- Implemented safe assisted resume mechanism: transition cooperative pause plans to `Ready` once quota reset is verified (2 fresh samples >= 15s apart, >= threshold + 2%), providing a one-click `[Resume chat]` action button in Settings that dispatches localized `"继续"` / `"繼續"` / `"Continue"`.
- Fixed phantom chat creation in desktop client: routed `tools/call` caller thread ID directly to target thread ID instead of an arbitrary transcript UUID, eliminating empty sidebar chats and cross-chat warning badges.
- Localized pause signal to match overlay display language (`"暂停"` / `"暫停"` / `"Pause"`).
- Added quota check guarding manual resume against low quota (`quotaStillLow`).
- Validation: 109 frontend tests, 334 regular Rust tests, production build, locked all-target Cargo check, and 6 packaging fixtures passed cleanly.
- Target release tag: `v1.4.0`. All version locations remain aligned at 1.4.0. [Release notes](docs/releases/v1.4.0.md).

## CI and Node runtime follow-up — 2026-10-23

- The first preview's CI failed in all four owned-process lifecycle tests while waiting for PowerShell fixture readiness at the ten-second setup boundary. The production cleanup assertions had not run. The release run for `v1.4.0-preview` was cancelled; the original tag is retained.
- The test helper now uses the compiled Rust test executable and keeps a real owned process alive for cleanup verification. The four regression tests and all deadlines remain active. Its ignored child entry point is invoked explicitly by those tests; Cargo now reports five ignored entries (four existing estimator replays plus this helper), with the same 330 regular tests.
- CI already installed Node 22.23.4; the local runtime is 22.19.0. The deprecation warning referred to `actions/setup-node@v4`'s bundled Node 20 runtime. Both workflows now use v6 (Node 24 action runtime) while continuing to install Node 22 for the build.
- The intended corrected release tag is `v1.4.0-preview.1`, after the corrected main-branch CI passes. App/package version remains 1.4.0. [Corrected preview notes](docs/releases/v1.4.0-preview.1.md).

## v1.4.0-preview release preparation — 2026-10-23

- The user authorized pushing the implementation and starting the release workflow. All app version locations now carry 1.4.0; the intended tag is `v1.4.0-preview` because native smoke checks remain outstanding.
- [Release notes](docs/releases/v1.4.0-preview.md) record cooperative stopping, disabled direct interruption/automatic continuation and external-timer migration. The workflow uses these notes when creating the prerelease.
- Publication/build status must be verified in GitHub Actions; this preparation record does not assert that remote packaging or publication succeeded.

## Smart Pause improvements 1–4 — 2026-10-23

- Implemented versioned protection status in Settings, the tray menu and tooltip, with bounded per-active-period outcomes, sample age/cadence and separate accepted-request/verified-interruption counters.
- Implemented adaptive 15-second polling near quota thresholds, recovery hysteresis, failure backoff, wakeable monotonic deadlines and fair delivery across bounded batches.
- Added a default-off resume preference, durable guarded eligibility state and restart/cancellation handling. **Automatic execution remains unavailable**: the investigated desktop connection cannot demonstrate exact-turn interruption/completion and later-user-activity observation. No production continuation sender is wired.
- Cooperative requests are pause-only. They no longer ask Codex to create an external continuation timer. Existing external tasks may still run and are not cancelled by disabling the overlay.
- Validation: 330 Rust tests and 107 frontend tests passed; production build, locked all-target check, six packaging cases and 526 Edge layout cases passed. Native installed-package and real control smoke tests remain outstanding. Changes are local and uncommitted; version remains 1.3.3.
- See the [implementation record](docs/handoff/2026-10-23-smart-pause-improvements-implementation.md) for capability evidence, supported behavior, reader measurements and remaining integration work.

## Quota stopping review — 2026-10-23

- Updated `main` from `61566eb` to upstream `b792bdf` (v1.3.3).
- Fixed stale queued/in-flight Smart Pause deliveries after recovery, account loss, read failure or settings changes; retained de-duplication of accepted sends. Malformed bridge listings now fail the handshake.
- Hardened reader initialization and process cleanup; validated Codex buckets and supported quota-window durations.
- Rust: 311 passed, 4 existing ignored; frontend: 97 passed; production build, locked all-target Rust check and six packaging cases passed.
- Smart Pause remains cooperative. Accepted messages do not verify stopped inference or scheduled resumption; live pause/timer and packaged GUI smoke tests remain outstanding. See the [review report](docs/handoff/2026-10-23-quota-stop-review.md).

## v1.3.3 shadow & smart pause remediation — 2026-10-20

- The 6 post-release review findings of the `v1.3.2` and `v1.3.1` lines are fixed: 2×High, 2×Medium, 2×Low. The plan and the implementation record are in `docs/handoff/`.
- The two serious ones: the flushed audit slot was never persisted in its cleared state, so a restart appended the same evidence to the log again and could push real history out of the bounded 10,000-event log; and a pending five-minute interval was blind to the invalidating signals while the audit slot was occupied, so it could survive a quota cycle and train the learner across it.
- The busy-window blindness is gone: a quota cycle, an overnight resume, a confirmed correction, a decrease or a saturation in that window latches the rejection on the interval, the decision can no longer be washed away, and the rejection is reported with the observation that caused it. A restored interval is additionally validated against the production quota state — percentage range, reset timestamp, rates, learner snapshot, segment identity and observation timestamps.
- The smart pause fixes: a pipe that answered without an active session is not probed again for every caller identity; the active periods are released when the switch is off or the quota is comfortable, so a session that returns in that window is paused again; and a read-only handshake probe answers the bridge connection status instead of leaving it at `Unknown` while the quota is comfortable.
- One deliberate behavior change: a pending interval keeps advancing (`lastValidAt`) while the audit slot is occupied, but it is still not settled and the learner does not move. A busy audit slot no longer costs a learning interval that the quota really produced. The one existing test that pinned the old "frozen interval" contract was updated accordingly.
- Seven points of the plan did not match the running code (the evidence-line counter lives on the tracker, the startup path never saved, the reason enum is named differently, the stable evidence codes, the time-consistency condition, the connection enum and the replay gate command). Each one is implemented in the repository's own terms and documented with its reason in §3 of the implementation handoff.
- Rust **293** regular tests passed (0 failed, 4 pre-existing ignored replay tests unchanged), frontend **97** passed, the production build passed, the locked Cargo check with `--all-targets` is clean with zero warnings, and the 13 committed replay evidence files stay byte-identical.
- A 10-probe mutation audit confirms the coverage: every probe mutates one fix of the plan and the named test turns red. **The first run exposed one probe that no test covered** — the second write of the cleared slot in the refresh path — and the missing regression test was added before the audit was repeated. No probe now relies on a compile failure.
- The version is `1.3.3` in all six release locations. **Published.** `v1.3.3` is tagged at `7dc33c7` and published as the latest GitHub release: the signed NSIS installer, the signed MSI, the signed portable archive, their `.sig` files, the `latest.json` updater manifest and `SHA256SUMS.txt`. The release workflow ran green on windows-latest (9m43s), including the packaging regression, the frontend and Rust suites, and the signed Tauri build. The three package checksums in `SHA256SUMS.txt` match the published asset digests, and the updater manifest carries `1.3.3` with real minisign signatures. `1.3.2` stays the rollback baseline.
- The packaged and native smoke validation could **not** be performed on this machine. The restart without a duplicate append, the paused-again session after the switch was toggled and the real bridge status are covered by the automated tests only.
- [Implementation handoff](docs/handoff/2026-10-20-v1.3.3-shadow-and-smart-pause-remediation-implementation.md) records the per-finding contracts, the seven deviations, the behavior change, the mutation table, the gate results and the residual risks.

## 5H shadow personalization review pass — 2026-10-20

- The shadow implementation was reviewed by an independent read-only reviewer, which first reproduced the published behavior of the base commit `6137faa` side by side: the published `five_hour_per_hour`, `weekly_per_hour` and `state_changed` sequences were byte-identical, and all 13 committed evidence files were independently reproduced. The review returned **FAIL**.
- The critical finding: the audit slot was only guarded for the personal outcome, so a lifecycle transition (an account switch or a segment transition) could overwrite an unappended matured or rejected event and destroy it for good, while the learner state had already advanced. The event placement now requires an empty slot, so no event of any kind can take an occupied slot.
- Seven minor findings are fixed as well: the outbox is now flushed before the new sample is processed, so a transient append failure no longer drops a five-minute learning interval; a backwards observation no longer writes a negative gap duration; a quota cycle, an overnight resume and a confirmed correction have their own stable codes; the effective-factor test now uses a case where `p != y`; the "failed usage read" test really injects a failure into the production read boundary; the "visible values" test was split into a structural frontend-contract test and a golden-vector test over the full persist-and-flush cycle; and the failing-append path is covered at the production refresh boundary.
- The two nits are fixed too: a pending interval that carries another algorithm version is now discarded by the shadow normalization, and the handoff is listed in `docs/handoff/INDEX.md`.
- A 16-probe mutation audit confirms the coverage: every probe mutates one frozen production rule and the named test turns red. One probe did not turn red at first — the code compares the decrease with the previous observation, but the old test could not tell that apart from a comparison with the origin. The test now uses a reading that is below the previous observation and still above the origin.
- The published rates stay pinned: a golden vector captured from the base commit matches in all 14 samples, and the full persist-and-flush cycle produces the same values.
- **Published.** `v1.3.2` is tagged at `3600d82` and published as the latest GitHub release: the signed NSIS installer, the signed MSI, the signed portable archive, their `.sig` files, the `latest.json` updater manifest and `SHA256SUMS.txt`. The release workflow ran green on windows-latest (14m57s), including the packaging regression, the frontend and Rust suites, and the signed Tauri build. `1.3.1` stays the rollback baseline.
- The plan's packaged and native smoke validation (installing the signed package and observing the learner across a real restart) was **not performed**; the release notes keep that limitation visible.
- A release near-miss is now closed: the first `v1.3.2` tag was cancelled because `src/version.ts` still carried `1.3.1`, which would have shipped an installer whose settings badge and tray menu showed the old version. `src/version.test.ts` now fails when the six version locations drift apart, and `RELEASING.md` lists all of them.

## 5H shadow personalization implementation — 2026-10-20

- The 5-hour burn-rate estimator now carries an invisible personalization stack that collects causal feedback for a later publication decision. Nothing user-visible changed: the overlay, the pill, the tray, the notifications, the settings, the polling cadence and the frontend DTO are untouched, and the frontend suite is unchanged.
- The Fixed Weighted candidate was promoted from the offline replay code into `src-tauri/src/codex/burn_rate/weighted.rs`, and the replay suite now imports it. The regenerated real-history forecast matches the pre-refactor baseline in all 318 rows with a **maximum prediction deviation of 0**, and the 13 committed evidence files stay byte-identical.
- New `personal.rs` holds the frozen learner (`A0=B0=10`, `lambda=0.99`, `c=clamp(A/B,0.75,1.50)`, `E` decayed, `g=E/(E+8)`) and the five-minute pending interval with a complete causal origin snapshot. New `shadow.rs` holds the v2 state subtree, the algorithm-version isolation and the at-least-once audit outbox.
- The burn-rate state schema moved from v1 to v2. A v1 file keeps its 5H and Weekly crossing history and gains a neutral shadow subtree; a malformed shadow subtree keeps the recoverable quota history; an algorithm-version mismatch keeps the history and the audit identity and resets only the incompatible learner state.
- The matured outcome scores the three predictions that were stored at the origin (published, Fixed Weighted, personalized), each capped by the quota remaining at the origin. The learner always trains on the Fixed Weighted prediction. A reset-correction, a decrease, a saturation, a gap over the frozen 90 seconds, a confirmed segment transition and a backward timestamp all reject the interval without touching the long-lived `A/B/E`.
- The personal transitions are paused while an audit event is waiting for the durable log, and a retained event is flushed on the next startup. The local evidence log is bounded to 10,000 events, carries no account identifier, and a save or log failure never fails a usage refresh.
- Rust **284** regular tests passed (4 pre-existing ignored replay tests unchanged), frontend 95 passed, the production build passed, the packaging regression passed, and the locked Cargo check is clean with zero warnings.
- The packaged and native smoke validation of the plan could **not** be performed on this machine; the restart, pending resume/reject, account switch, quota reset, log retry and the 30/60/120/300-second cadence behavior are covered by the automated tests only.
- [Implementation handoff](docs/handoff/2026-10-20-5h-shadow-personalization-implementation.md) records the test counts, the migration and isolation results, two de-identified evidence records, the outbox recovery result and the thirteen implementation-level deviations.

## v1.3.1 smart pause implementation — 2026-10-19

- The confirmed smart pause plan is implemented: a cooperative `暂停` request is sent to the running Codex session through the desktop client's own control plane, and a 5-hour trigger asks Codex to schedule a one-time task that sends `继续` two minutes after the reset. The feature is opt-in and off by default.
- New `src-tauri/src/pause_control.rs` module holds the threshold and message decisions, the in-memory de-duplication ledger, the ordered bridge-candidate discovery and the Windows named-pipe transport. `refresh_usage` hands the fresh successful sample to it; the account identity is read from the raw sample because the UI model does not carry it.
- Three points of the plan did not match the running client and the implementation follows the client: the `tools/call` tool name lives under `tool` (not `name`) in a closed parameter schema; the session transcripts are compressed `.jsonl.zst` with the thread UUID before the extension chain; and a single call carries a two-second sub-deadline inside the unchanged five-second batch deadline.
- The read-only `list_threads` handshake was exercised against the running Codex desktop client — pipe discovery, caller-identity discovery, the framed JSON-RPC call and the session-record shape. No session was active at that moment, so no message was sent. A real delivery, the one-time scheduled `继续` task and the signed package are **not** verified.
- Frontend 95 tests passed, the production build passed, Rust 194 regular tests passed and the locked Cargo check is clean. The production estimator, the polling cadence and the release channel are unchanged. No packaging or publication.
- [Implementation handoff](docs/handoff/2026-10-19-v1.3.1-smart-pause-implementation.md) records each acceptance layer, the protocol corrections and the residual risks separately.

## v1.3.1 smart pause review pass — 2026-10-19

- The first implementation was reviewed before the release gate — once by an independent reviewer that only read the code, once by a self-review that mutated the production logic to prove the tests react. Both passes found real problems; all of them are fixed, and the fixes are covered by tests that turn red under the corresponding mutation.
- The most serious one: an empty session listing was treated as a **failed handshake**, so the active periods were never released. A session that went idle and came back kept its old period identity and was paused **once per quota cycle for the life of the process**. A confirmed listing with no active session is now recorded as an observation — the bridge is reachable, every active period ends there, and a returning session starts a new period and is prompted again.
- Two of the plan's §10.6 mutation checks did not turn a test red: the five-second batch deadline (the old test cancelled the batch *before* any reservation existed, and measured the refresh instead of the batch) and the quota-cycle expiry (the old test passed because the first `prune` also switched the account, which empties the whole ledger). Both tests now fail when the rule is removed.
- The candidate discovery no longer runs while the app-wide lock is held; it runs on the blocking pool, and the session walk is bounded at 32 files and visits the newest names first.
- Smaller fixes: the bridge status follows the last handshake, a session listed with and without a `hostId` is contacted once using the record that carries the host id, a reset further than six hours falls back to the plain pause, the remaining time uses `checked_sub`, the live listing shape is pinned by a test, and the dead `present` flag was removed.
- Two reported findings did not reproduce and are recorded as such: a session listed with two host ids is sent to once, and the cycle-less key of a missing `resetsAt` is a documented residual risk (R-8) rather than a defect.
- The synthetic `turnId` was traced through the installed client: the schema only requires a non-empty string, the envelope's `turnId` is read only by the `wait_threads` completion matching and a call de-duplication key, and the send path routes by the target `threadId` and `hostId`. The read-only handshake with a synthetic turn id was accepted live, so the risk is small — but only a real delivery closes it completely.
- After the fixes: Rust **201** regular tests passed (4 pre-existing ignored replay tests unchanged), frontend 95 passed, the production build passed, and the locked Cargo check is clean with zero warnings.
- **Published.** `v1.3.1` is tagged at `6d5d0a1` and published as the latest GitHub release: the signed NSIS installer, the signed MSI, the signed portable archive, their `.sig` files, the `latest.json` updater manifest and `SHA256SUMS.txt`. The release workflow ran green on windows-latest (13m36s), including the packaging regression, the frontend and Rust suites, and the signed Tauri build. `1.3.0` stays the rollback baseline.

## Real quota history validation — 2026-10-03

- Causal forecasts over 3,854 local integer quota observations compare all nine offline variants. On 87 common 5H five-minute windows, MAE is 2.047 points (legacy), 1.704 (fixed weighted) and 2.258 (adaptive); later-period and equal-session comparisons also favor fixed over adaptive.
- Preferred next integration candidate revised to fixed weighting without interpolation/adaptation. Weekly adaptive gains are tiny and do not persist in the later period. Active-session logs, integer precision and sparse long-horizon coverage limit this evidence; current Phase 5 publication gates remain unresolved.
- [Real usage report](docs/handoff/2026-10-03-burn-rate-real-usage-validation.md), extraction/replay tools and aggregate evidence added. 145 regular Rust tests, real-history generator, locked Cargo check and data consistency checks passed. Production estimator/state and running overlay unchanged. Raw observations remain ignored locally.

## Adaptive estimator validation — 2026-10-03

- Fractional interpolation and change-detected local fitting validated offline across 664 trajectories / nine variants. Matched 5H constant mean error falls from 14.26% (legacy) to 0.76%; standard acceleration/deceleration integrals improve 43.3%/28.6%.
- Broader responses remain mixed: only 35/80 5H fixtures improve; all 80 Weekly integrals improve but two excursion regressions remain. Production estimator remains unchanged; this is partial validation, not publication approval.
- Evidence and limitations: [adaptive validation report](docs/handoff/2026-10-03-burn-rate-adaptive-validation.md). Regular Rust tests 142 passed; matrix/stress generators and locked Cargo check passed.

## Phase 5 estimator replay — 2026-10-03

- Weighted local regression, conservative idle metadata and migration are implemented as offline test candidates; production estimator/schema remain unchanged.
- Expanded search: 240 parameter combinations, zero passing the current combined gates. Legacy itself fails the universal raw 5% bound; accuracy/response tradeoffs and possible contract revisions are recorded in the [replay report](docs/handoff/2026-10-03-burn-rate-estimator-replay.md).
- Frontend 86 tests, production frontend build, Rust 136 tests plus the separately run grid, and locked Cargo check passed. Publication of Phase 5 remains deferred under the current plan.

## v1.3.1 display implementation — 2026-10-03

- Phases 2–4 of the revised `ad8dd4f` plan implemented: independent display preferences, Weekly-only overlay/pill/tray, full tray read lifecycle, and composition-aware dock sizing.
- Display-only path selected; optional estimator refinement deferred, with v1.3.0 estimator/schema preserved.
- Automated/browser verification and native release limitations: [implementation handoff](docs/handoff/2026-10-03-v1.3.1-display-controls-implementation.md).
- No version bump, packaging or publication; native WebView2/tray/hover/mixed-monitor smoke checks and independent implementation review remain pending.

## v1.2.1 patch — 2026-09-30

- Left tray single-click immediately shows/hides the overlay; a double-click toggles once. Only right-click opens/closes the menu.
- Portable updater manifest signatures now come from the generated .sig file with format validation; packaging regression tests cover trailing CLI instructions and invalid signatures.
- Local validation: frontend build passed, frontend tests 56/56 passed, locked Rust tests 102/102 passed, locked cargo check passed with incremental caching disabled, and all six packaging regression cases passed.
- Release policy for this patch: amend the previous commit and replace v1.2.1 through GitHub Actions after CI passes on the exact replacement commit, as requested by the user.
- Interactive Windows gestures and signed-package smoke tests were not performed. The historical v1.2.0 review and manual verification gaps below remain unchanged.


_Last updated: 2026-10-20 (v1.3.3 published: the 6 post-release review findings of the v1.3.2 and v1.3.1 lines — 2×High, 2×Medium, 2×Low — are fixed, each with a regression test that turns red under the corresponding mutation, and 10/10 mutation probes are detected. `v1.3.3` is tagged at `7dc33c7` and published as the latest release; the release workflow ran green in 9m43s and the three package checksums match the published assets. The gates are green: npm test 97/97, npm run build, cargo test 293/293, cargo check 0 warnings, plus the 13 byte-identical replay evidence files. The packaged and native smoke validation is not verified.)_

## Current state

| Item | Value |
| --- | --- |
| Version | `1.3.3` (package metadata, lockfiles, Tauri config, and `src/version.ts` unified; tagged at `7dc33c7` and published as the latest release); `1.3.2` stays the upgrade and rollback baseline |
| Reviewed commit | `1a5314d` (`fix(review): resolve round 2 findings (P3-1 call-site adapters, P3-2 compaction sentinels)`) — v1.2.0 line, the last line with an independent review |
| Baseline of that review | `6eeed35` (range `6eeed35..1a5314d`, 25 files / +2606 −390) |
| v1.3.3 line | **Remediation implemented and published** — the 6 post-release review findings of the `v1.3.2` and `v1.3.1` lines (2×High, 2×Medium, 2×Low) are fixed, each with a regression test that turns red under the corresponding mutation; 10/10 mutation probes are detected. Seven plan points did not match the running code and are documented with their reasons. `v1.3.3` is tagged at `7dc33c7` and published as the latest release (see the remediation section above) |
| v1.3.2 line | **5H shadow personalization: reviewed and fixed** — an independent read-only review reproduced the published behavior of the base commit side by side and returned FAIL with 1 critical, 1 major, 7 minor and 2 nit findings; every finding is fixed and covered by a test that turns red under the corresponding mutation (see the review-pass section above). Shadow only: no user-visible behavior changed |
| v1.3.1 line | **Smart pause: reviewed and fixed** — an independent read-only review and a mutation-based self review both ran over the smart pause implementation; every finding is fixed and covered by a test that turns red under the corresponding mutation (see the review-pass section above). The display-controls line still has **no** independent review round |
| Historical manual verification gate | **Unfinished** — stage 0 Windows checks (see `docs/stage0-verification.md`); v1.2.1 uses the automated release policy above |
| Code review gate (v1.1.3) | **Passed** — v1.1.3 round 5 (Mode C) closed the line with **0 defects**. Round 4's P3-1 is closed: `AppState::for_test` (`src-tauri/src/commands.rs:53-81`) plus the cache-read wiring tests make the capture/read/priority decisions falsifiable, and three acceptance mutations were each verified to fail tests. Rust tests 61 → 65 |
| Code review gate (v1.2.0) | **Passed** — v1.2.0 round 3 (Mode C) closed the line with **0 defects**. Round 2's P3-1 (M1~M4, M9 call-site adapter traits) and P3-2 (SoundPicker compaction layout budget sentinels) confirmed closed. Dead helper code cleaned up. Rust tests 94 → 98 |
| Design review gate (v1.2.0) | **Superseded by implementation** — the design round-3 residuals (P3-1 landing seam, P3-2 §7.2.6 observation points, P3-3 unique attribution rule) were addressed in `998a558` and doc sync R-5 completed. See `docs/handoff/2026-09-29-workbuddy-code-review-round3-handoff.md` |
| Compliance audit | **Compliant** — the v1.1.2 and v1.1.3 plans and the v1.1.1 behavior review were audited line-by-line against the code: every in-scope deliverable is implemented, with no omissions, reversals, or v1.1.2 regressions (`docs/handoff/2026-09-29-cross-plan-compliance-audit.md`) |

## Gates (reproduced locally on 2026-10-20 with the v1.3.3 line)

- `npm test` → 97/97 pass
- `npm run build` (tsc + vite) → pass
- `cargo test --manifest-path src-tauri/Cargo.toml --locked` → 293/293 pass (4 pre-existing ignored replay tests)
- `cargo check --manifest-path src-tauri/Cargo.toml --locked --all-targets` → pass (0 warnings)
- `node scripts/check-replay-evidence.mjs` → 13/13 evidence files byte-identical
- mutation probes M1–M6 → 10/10 detected

Green gates do **not** constitute review approval, and none of them exercise a real GUI.

## Open defects

None in the v1.1.3 review line.
None in the v1.2.0 review line (all 0×P0, 0×P1, 0×P2, 0×P3). Closed by WorkBuddy review round 3.
The v1.3.1 **smart pause** line had a review round on 2026-10-19: 2×P1, 2×P2 and 6×P3 were reported, all are fixed and covered by regression tests, and 2 reported findings did not reproduce. The v1.3.1 **display controls** line has had no independent review round yet, so it still has no defect count — that is a gap, not a clean bill of health.

## Residual risks (not defects — they need a packaged, multi-monitor GUI to close)

| # | Item |
| --- | --- |
| R-1 | The plans' own real-machine checks are unexecuted: settings-window drag-resize → close → reopen exact restore, tray label truncation, the settings version badge rendering (v1.1.3 plan §三-2), and the signed-package NSIS/MSI/portable upgrade, exit-install, elevation and failure-recovery smoke tests (v1.1.2 plan, "发布前验证"). |
| R-2 | `apply_settings_geometry` / `center_settings_window` (`src-tauri/src/tray.rs:514`, `:546`) have no test or mutation probe — the geometry restore chain is automated only up to the pure planner (`select_work_area` / `place_within_work_area`) and the config read/write path. This is the `tray.rs` counterpart of the round-4/5 `lib.rs` wiring concern. |
| R-3 | **Closed** — the settings-window version badge is now asserted in `src/components/SettingsView.test.tsx` (the header badge read `v1.3.0` and follows the unified version, `v1.3.2` now). |
| R-4 | `README.md` / `README.en.md` do not describe the v1.1.3 user-visible behaviour (free settings-window resize, cross-process geometry memory). The v1.1.3 plan did not list README changes, so this is a coverage suggestion rather than a contract gap. |
| R-5 (v1.2.0) | **Closed** (round 2). The design proposal §3.2 case B and the §3.3.1 pseudocode comment now state the same totality contract as the shipped `select_monitor_by_overlap` (`src-tauri/src/dock.rs:561-599`): strictly largest intersection area wins, the host screen (`fallback_index`) breaks a tie that includes it, a non-host tie is broken by the smallest `(x, y)`, and zero overlap falls back to the host. §3.1's user-visible rule (>50 % ⇒ the target screen) holds either way. |
| R-6 (v1.2.0) | If Windows foreground lock keeps `set_focus()` failing *and* a transient `Focused(false)` arrived inside the grace window, the popup still hides at expiry (`pending_blur && !is_focused`, which is the specified contract). This is the extreme-focus variant of the symptom module 2 fixes; it can only be settled on a real machine with passthrough enabled. |
| R-7 (v1.3.1) | The auto-pause bridge is verified read-only against the live Codex client, but a real `send_message_to_thread` delivery, the one-time `继续` task and the signed package are not. The client has no `turnId` in its thread records, so the active period falls back to the synthetic counter, which deliberately under-sends rather than double-interrupting. See the [handoff](docs/handoff/2026-10-19-v1.3.1-smart-pause-implementation.md) §5 and §7. |
| R-8 (v1.3.1) | A 5-hour window reported **without** `resetsAt` has no cycle identity, so its de-duplication key never expires and the session is paused only once per active period. The plan is split here on purpose (§3.1 excludes data without a cycle identity, §4.1 requires the plain `暂停` anyway); the implementation follows §4.1. The impact is bounded, because a missing reset time also means a plain pause with no resume timer — nothing scheduled is missed, and a session that leaves the active list starts a new period and is prompted again. A regression test pins the behaviour. |

## Next steps

0. v1.3.1: run an independent code review round over the **display controls** line. The smart pause implementation has had one (findings fixed); the display controls have not, and the green gates do not substitute for it.
1. v1.3.1: run the end-to-end auto-pause acceptance on a *disposable* Codex session — the 5-hour case, the Weekly case, the simultaneous case, the repeated refresh, the bridge-failure path and the one-time `继续` task two minutes after the reset. Do not use a live working session.
2. Run the stage-0 Windows checks and the real signed-package smoke tests (NSIS / MSI / portable): upgrade, exit-install, elevation, failure recovery.
3. Verify on a real multi-monitor / mixed-DPI desktop: the v1.2.0 cross-screen drag attribution and seam防误折叠, the pill percentage grid at 100/150/200 % DPI, settings-window resize → close → reopen exact restore, display detach fallback, and the tray click/toggle timing with passthrough enabled (R-6).
4. Optional hardening: give `apply_settings_geometry` an offline falsifiability path (or an integration probe), and update `README.md` / `README.en.md` for the v1.3.1 user-visible behaviour.
5. Only then consider lifting the release gate; note that the v1.1.1 review's future-version items (transparency real-machine comparison, border-alpha coordination, the click-to-expand / narrow-label edge-hiding state machine) are explicitly **not** part of v1.1.2/v1.1.3 and remain unimplemented by design.
