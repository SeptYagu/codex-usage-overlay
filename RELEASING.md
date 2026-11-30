# Publishing a Tauri release / 发布 Tauri 版本

GitHub Actions builds release assets from the tagged source. The Windows CI run for the source commit is the compilation and automated-check gate; published packages come from the Release workflow. Local builds are optional diagnostics. Preview versions are numbered, `X.Y.Z-preview.N`, tagged `vX.Y.Z-preview.N`, and do not replace the latest stable release.

Generate a Tauri updater key once with `npm run tauri -- signer generate --write-keys <private-key-path>`. Put the public key in `src-tauri/tauri.conf.json` and store the private key as the GitHub Actions secret `TAURI_SIGNING_PRIVATE_KEY`. Keep the private key outside the repository. If the key is password-protected, also set `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

GitHub Actions 从标签对应的源码生成发布附件。先确认源码提交的 Windows CI 成功；本机构建可用于辅助排查，正式附件由发布流程生成。

Each release has its own app version, because `latest.json` carries it and the updater installs only a higher one: `1.5.0-preview.1` < `1.5.0-preview.2` < `1.5.0`. A preview that reused the stable version would never be offered to the previous preview, nor the stable release to it.

1. Update the app version in `package.json`, `package-lock.json` (the root version and the root package entry), `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, and `src/version.ts`. The last one is the frontend constant behind the settings-window badge and the tray menu, so a release that skips it ships an installer that shows the previous version. `src/version.test.ts` fails when the locations drift apart. The two frontend tests that assert the rendered version (`SettingsView.test.tsx`, `TrayMenuView.test.tsx`) read that constant instead of a hardcoded string, so they need no manual update — keep it that way, a hardcoded version there is a seventh place that silently drifts. Windows Installer accepts only numeric versions, so a preview also sets `bundle.windows.wix.version` in `tauri.conf.json` to `X.Y.Z.N` (`1.6.0-preview.1` → `1.6.0.1`); a stable release removes it or sets `X.Y.Z`. The version test checks this too.
2. Commit and push the source branch (`main`), then confirm that its Windows CI run passed `npm test`, `npm run build`, and `cargo test --manifest-path src-tauri/Cargo.toml --locked`. Do not tag a failed or incomplete CI commit.
3. Complete Windows smoke checks when the environment permits; record any remaining native or installed-package limitations in the release notes before tagging.
4. Tag that exact commit with `v` plus the app version. Packaging fails when they differ:

```powershell
git tag -a v1.6.0-preview.1 -m "v1.6.0-preview.1"
git push origin v1.6.0-preview.1
```

5. The **Release overlay** workflow builds each architecture natively on its own runner: x64 on `windows-latest` and ARM64 on `windows-11-arm`. Each build job installs dependencies, runs the frontend/Rust tests, builds NSIS and MSI installers, packages the standalone executable into a ZIP, and runs `Build-TauriRelease.ps1 -Arch x64|arm64`, which refuses binaries of the other architecture, verifies ZIP contents against the source executable and documentation, and writes that architecture's `latest.json` and SHA256 checksums. The publish job runs only when both builds pass; `Merge-TauriRelease.ps1` combines them into one `latest.json` with the `windows-x86_64-*` and `windows-aarch64-*` platforms and one `SHA256SUMS.txt`, re-checking every hash, and the release is published from that set. The app's updater picks the platform entry of its own architecture, so an x64 copy running under emulation on an ARM64 PC keeps updating to x64.
6. A tag containing a prerelease suffix creates a GitHub prerelease and does not replace the latest stable release. If a draft release already exists for the tag, the workflow uploads assets to that draft; publish it after the workflow succeeds and the expected installers, signatures, portable ZIP, checksums, and `latest.json` are verified.

For a new release, the workflow uses `docs/releases/<tag>.md` as its release body when that file exists; otherwise it generates GitHub release notes. Keep preview limitations and migration changes in that file before pushing the tag.

Before uploading assets, the publish job verifies all six updater packages against the public key in `tauri.conf.json`. Each package must match its manifest signature and sidecar, and its authenticated version must match the manifest and app version.

For the repository migration, create draft Releases for the original repository's bridge `v1.11.2` and the destination repository's first release `v1.11.3` before pushing the corresponding tags. The workflow only uploads to drafts for these two tags. Keep the bridge draft private while validating both signed release sets. Publish and verify the destination first, then use the bridge draft to cut over the original repository once the migration has been approved. See the [migration acceptance matrix](docs/migration-acceptance.md).

`Build-TauriRelease.ps1` and `Merge-TauriRelease.ps1` use the publishing repository for asset URLs. GitHub Actions passes its own repository explicitly. For a local bridge packaging check, pass `-ReleaseRepository SeptYagu/codex-usage-overlay` to both scripts. The run-time stable and preview endpoints for the bridge are set to `SeptYagu/quota-maestro`.

Expected assets for `v1.6.0-preview.1`:

- `codex-usage-overlay_1.6.0-preview.1_x64-setup.exe` and its `.sig`
- `codex-usage-overlay_1.6.0-preview.1_x64_en-US.msi` and its `.sig`
- `CodexUsageOverlay-v1.6.0-preview.1-Windows-x64.zip` and its `.sig`
- the same three packages and signatures with `arm64` in place of `x64`
- `dsh-codex-usage-overlay-bridge-<version>.tgz`
- `SHA256SUMS.txt`
- `latest.json`

Local packaging check:

```powershell
cargo build --manifest-path src-tauri/Cargo.toml --locked --release --bin claude-usage-bridge
npm run tauri -- build --ci --bundles nsis,msi
cargo build --manifest-path src-tauri/Cargo.toml --locked --release --bin codex-usage-updater
.\scripts\Build-TauriRelease.ps1 -Tag v1.6.0-preview.1
```

The NSIS and MSI bundlers install every Cargo binary that exists at bundle time, including `claude-usage-bridge.exe`, so build the bridge before `tauri build`. Do not also list it as a bundle resource: the MSI would install the same file from two components and fail WiX validation (ICE30). The portable ZIP contains `CodexUsageOverlay.exe`, `CodexUsageUpdater.exe`, `claude-usage-bridge.exe`, and the Chinese/English README files. It does not include a PowerShell launcher.

Preview releases are published as GitHub prereleases with `latest.json`. Installed copies only see them when "Include preview releases" is on, because the stable endpoint (`releases/latest`) never names a prerelease.
