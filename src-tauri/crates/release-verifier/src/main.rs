use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{bail, ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::{de::DeserializeOwned, Deserialize};

#[derive(Deserialize)]
struct AppConfig {
    version: String,
    plugins: Plugins,
}

#[derive(Deserialize)]
struct Plugins {
    updater: UpdaterConfig,
}

#[derive(Deserialize)]
struct UpdaterConfig {
    pubkey: String,
}

#[derive(Deserialize)]
struct Manifest {
    version: String,
    platforms: BTreeMap<String, Platform>,
}

#[derive(Deserialize)]
struct Platform {
    url: String,
    signature: String,
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let source = fs::read(path).with_context(|| format!("Could not read {}", path.display()))?;
    serde_json::from_slice(&source).with_context(|| format!("Invalid JSON in {}", path.display()))
}

fn decode(encoded: &str) -> Result<String> {
    Ok(String::from_utf8(STANDARD.decode(encoded.trim())?)?)
}

fn verify_package(
    key: &PublicKey,
    content: &[u8],
    encoded_signature: &str,
    expected_version: &Version,
) -> Result<()> {
    let signature = Signature::decode(&decode(encoded_signature)?)?;
    // The version field is trustworthy only after validating the package and comment.
    key.verify(content, &signature, true)?;
    let signed_version = signature
        .trusted_comment()
        .split('\t')
        .find_map(|field| field.strip_prefix("version:"))
        .context("Signature has no signed app version")?;
    let signed_version = Version::parse(signed_version.trim_start_matches('v'))?;
    ensure!(
        &signed_version == expected_version,
        "Signed version {signed_version} does not match release version {expected_version}"
    );
    Ok(())
}

fn verify_release(app_config: &Path, assets: &Path) -> Result<()> {
    let config: AppConfig = read_json(app_config)?;
    let manifest: Manifest = read_json(&assets.join("latest.json"))?;
    ensure!(
        manifest.version == config.version,
        "Manifest version {} does not match app version {}",
        manifest.version,
        config.version
    );
    let version = Version::parse(&manifest.version)?;
    let key = PublicKey::decode(&decode(&config.plugins.updater.pubkey)?)
        .context("Invalid app updater public key")?;
    ensure!(
        manifest.platforms.len() == 6,
        "Expected six updater platforms"
    );

    for (asset_arch, platform_arch) in [("x64", "x86_64"), ("arm64", "aarch64")] {
        for (kind, name) in [
            (
                "nsis",
                format!("codex-usage-overlay_{version}_{asset_arch}-setup.exe"),
            ),
            (
                "msi",
                format!("codex-usage-overlay_{version}_{asset_arch}_en-US.msi"),
            ),
            (
                "portable",
                format!("CodexUsageOverlay-v{version}-Windows-{asset_arch}.zip"),
            ),
        ] {
            let platform = format!("windows-{platform_arch}-{kind}");
            let entry = manifest
                .platforms
                .get(&platform)
                .with_context(|| format!("Missing updater platform {platform}"))?;
            ensure!(
                entry
                    .url
                    .rsplit_once('/')
                    .is_some_and(|(_, file)| file == name),
                "Expected {name} in the update URL for {platform}"
            );
            let signature = fs::read_to_string(assets.join(format!("{name}.sig")))
                .with_context(|| format!("Could not read {name}.sig"))?;
            ensure!(
                signature.trim() == entry.signature,
                "Manifest signature differs for {name}"
            );
            let content =
                fs::read(assets.join(&name)).with_context(|| format!("Could not read {name}"))?;
            verify_package(&key, &content, &entry.signature, &version)
                .with_context(|| format!("Updater verification failed for {name}"))?;
            println!("Verified {platform}: {name}");
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let arguments = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [app_config, assets] = arguments.as_slice() else {
        bail!("Usage: release-verifier <tauri.conf.json> <merged release directory>");
    };
    verify_release(Path::new(app_config), Path::new(assets))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Signed with a disposable Tauri test key. Only public verification data is retained.
    const CONTENT: &[u8] = b"QuotaMaestro release verifier fixture\n";
    const KEY: &str = concat!(
        "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDI4REU3MkRFNEFBNTcyM0IKUldRN2NxVkszbk",
        "xlS0VDa0o4QXg1a3JVVzhjMFBkeVE1QmVza09yWjh1dXlwai9rMmdkVEVveFkK",
    );
    const PREVIEW_SIGNATURE: &str = concat!(
        "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRN2NxVkszbkxlS0UxNV",
        "FTeTRGd0R1SlBocXpYTGM2UFQ5UmVaN21ERTJjcHU2RVVmeG5rOHRkeDhUeUFybzRNN3BiVDRCSTlXbG1CU0dMdjl4",
        "NnkwanJ3WE9Ea1cxWHdNPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk2MDA1MjYzCWZpbGU6Zml4dHVyZS",
        "50eHQJdmVyc2lvbjoxLjIuMy1wcmV2aWV3LjEKR0RuajQ0MS9WMnl4ZC81VjdlSWVSZXdKUVpmUmR0YmtsSEo5a051",
        "ZlVGQUY2QnpYZFhWc2tsaG8xTFFrVDl3Tklxalh2bzdydHY4TWpjYUdEUDRkQ1E9PQo=",
    );
    const UNVERSIONED_SIGNATURE: &str = concat!(
        "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRN2NxVkszbkxlS0laQX",
        "VUQzJHSWNDaE1jZm50OWFaeXNLaGxUUTdnTlh0dmxWZHNTV0VyOXBTYnFtM0VBVlVicmFSNkxTZ0VRK3NKclNzbXZ4",
        "d0cvdWdrbFhTL0VSYkFRPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk2MDA1MjYzCWZpbGU6Zml4dHVyZS",
        "50eHQKcndRTGw2RUZ3RjBrZDd1MGd6ODdROUw5T254K25TbGJhTER0aW5waUVvWTJKTkdOVGxSd01yaytJc25HdkhT",
        "cGEwVVgrT09hNWJFV3A2Wm1hZEJGQ1E9PQo=",
    );

    #[test]
    fn authentic_preview_cannot_be_advertised_as_stable() {
        let key = PublicKey::decode(&decode(KEY).unwrap()).unwrap();
        let preview = Version::parse("1.2.3-preview.1").unwrap();
        verify_package(&key, CONTENT, PREVIEW_SIGNATURE, &preview).unwrap();

        let stable = Version::parse("1.2.3").unwrap();
        let error = verify_package(&key, CONTENT, PREVIEW_SIGNATURE, &stable).unwrap_err();
        assert_eq!(
            error.to_string(),
            "Signed version 1.2.3-preview.1 does not match release version 1.2.3"
        );
    }

    #[test]
    fn mismatched_bytes_or_edited_trusted_comments_fail_authentication() {
        let key = PublicKey::decode(&decode(KEY).unwrap()).unwrap();
        let version = Version::parse("1.2.3-preview.1").unwrap();
        let mut changed = CONTENT.to_vec();
        changed[0] ^= 1;
        let error = verify_package(&key, &changed, PREVIEW_SIGNATURE, &version).unwrap_err();
        assert!(error.downcast_ref::<minisign_verify::Error>().is_some());

        let changed_comment = decode(PREVIEW_SIGNATURE)
            .unwrap()
            .replace("preview.1", "preview.2");
        let next_version = Version::parse("1.2.3-preview.2").unwrap();
        let error = verify_package(
            &key,
            CONTENT,
            &STANDARD.encode(changed_comment),
            &next_version,
        )
        .unwrap_err();
        assert!(error.downcast_ref::<minisign_verify::Error>().is_some());
    }

    #[test]
    fn an_authentic_legacy_signature_needs_a_signed_version_for_publication() {
        let key = PublicKey::decode(&decode(KEY).unwrap()).unwrap();
        let version = Version::parse("1.2.3").unwrap();
        let error = verify_package(&key, CONTENT, UNVERSIONED_SIGNATURE, &version).unwrap_err();
        assert_eq!(error.to_string(), "Signature has no signed app version");
    }
}
