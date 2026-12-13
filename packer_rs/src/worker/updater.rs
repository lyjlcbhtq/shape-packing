use serde::Deserialize;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const DEFAULT_RELEASES_API_URL: &str =
    "https://api.github.com/repos/targed/shape-packing/releases/latest";

pub const CURRENT_RELEASE_VERSION: &str = match option_env!("SHAPE_PACKING_RELEASE_TAG") {
    Some(tag) => tag,
    None => env!("CARGO_PKG_VERSION"),
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseUpdate {
    pub tag_name: String,
    pub html_url: String,
    pub asset_name: String,
    pub asset_url: String,
    pub checksums_url: String,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

/// Pure-Rust FIPS 180-4 SHA-256 hex digest (zero external dependencies).
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(((data.len() + 9 + 63) / 64) * 64);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{:08x}", word));
    }
    out
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

pub fn platform_asset_name() -> Option<&'static str> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some("shape-packing-worker-windows-x86_64.zip")
    } else if cfg!(all(target_os = "windows", target_arch = "aarch64")) {
        Some("shape-packing-worker-windows-arm64.zip")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("shape-packing-worker-linux-x86_64.tar.gz")
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        Some("shape-packing-worker-linux-arm64.tar.gz")
    } else if cfg!(target_os = "macos") {
        Some("shape-packing-worker-macos-universal.tar.gz")
    } else {
        None
    }
}

pub fn parse_checksum_for_asset(checksums_text: &str, asset_name: &str) -> Option<String> {
    for line in checksums_text.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name == asset_name && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

pub fn default_update_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(4))
        .timeout_read(Duration::from_secs(15))
        .timeout(Duration::from_secs(20))
        .build()
}

pub fn check_latest_release(current_version: &str) -> Result<Option<ReleaseUpdate>, String> {
    let agent = default_update_agent();
    check_latest_release_with_url(&agent, DEFAULT_RELEASES_API_URL, current_version)
}

pub fn check_latest_release_with_url(
    agent: &ureq::Agent,
    api_url: &str,
    current_version: &str,
) -> Result<Option<ReleaseUpdate>, String> {
    let resp = agent
        .get(api_url)
        .set("User-Agent", "shape-packing-worker")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Release check failed: {}", e))?;

    let release: GithubRelease = resp
        .into_json()
        .map_err(|e| format!("Failed to parse release JSON: {}", e))?;

    if release.draft || release.prerelease || !is_newer_version(current_version, &release.tag_name) {
        return Ok(None);
    }

    let asset_name = platform_asset_name()
        .ok_or_else(|| "Unsupported OS/arch for automatic binary release lookup.".to_string())?;
    let asset = release
        .assets
        .iter()
        .find(|a| a.name == asset_name)
        .ok_or_else(|| format!("Release {} has no asset '{}'.", release.tag_name, asset_name))?;
    let checksums = release
        .assets
        .iter()
        .find(|a| a.name == "checksums.sha256")
        .ok_or_else(|| format!("Release {} is missing checksums.sha256.", release.tag_name))?;

    Ok(Some(ReleaseUpdate {
        tag_name: release.tag_name,
        html_url: release.html_url,
        asset_name: asset_name.to_string(),
        asset_url: asset.browser_download_url.clone(),
        checksums_url: checksums.browser_download_url.clone(),
    }))
}

fn read_response_bytes(resp: ureq::Response, max_bytes: usize) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    let mut reader = resp.into_reader().take((max_bytes + 1) as u64);
    reader
        .read_to_end(&mut buf)
        .map_err(|e| format!("Failed reading download stream: {}", e))?;
    if buf.len() > max_bytes {
        return Err(format!("Download exceeded max size limit ({} bytes).", max_bytes));
    }
    Ok(buf)
}

fn extract_binary_from_archive(archive_path: &Path, extract_dir: &Path, asset_name: &str) -> Result<PathBuf, String> {
    if asset_name.ends_with(".tar.gz") {
        let status = std::process::Command::new("tar")
            .args(["-xzf"])
            .arg(archive_path)
            .arg("-C")
            .arg(extract_dir)
            .status()
            .map_err(|e| format!("Failed to invoke tar: {}", e))?;
        if !status.success() {
            return Err(format!("tar extraction exited with status {}", status));
        }
        let candidate = extract_dir.join("shape-packing-worker");
        if candidate.is_file() {
            return Ok(candidate);
        }
    } else if asset_name.ends_with(".zip") {
        let status = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command"])
            .arg(format!(
                "Expand-Archive -Path '{}' -DestinationPath '{}' -Force",
                archive_path.display(),
                extract_dir.display()
            ))
            .status()
            .map_err(|e| format!("Failed to invoke PowerShell Expand-Archive: {}", e))?;
        if !status.success() {
            return Err(format!("Expand-Archive exited with status {}", status));
        }
        let candidate = extract_dir.join("shape-packing-worker.exe");
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err("Extracted archive did not contain shape-packing-worker binary.".to_string())
}

/// Downloads, SHA-256 verifies, swaps the executable, and spawns the updated process.
/// Returns `Ok(true)` after spawning the new binary so the caller can exit cleanly.
pub fn perform_auto_update(agent: &ureq::Agent, update: &ReleaseUpdate) -> Result<bool, String> {
    let cs_resp = agent
        .get(&update.checksums_url)
        .set("User-Agent", "shape-packing-worker")
        .call()
        .map_err(|e| format!("Failed downloading checksums.sha256: {}", e))?;
    let cs_text = cs_resp
        .into_string()
        .map_err(|e| format!("Invalid checksums.sha256 text: {}", e))?;
    let expected_hash = parse_checksum_for_asset(&cs_text, &update.asset_name)
        .ok_or_else(|| format!("No SHA-256 entry for {} in checksums.sha256", update.asset_name))?;

    let asset_resp = agent
        .get(&update.asset_url)
        .set("User-Agent", "shape-packing-worker")
        .call()
        .map_err(|e| format!("Failed downloading {}: {}", update.asset_name, e))?;
    // Cap release archive at 64 MB
    let archive_bytes = read_response_bytes(asset_resp, 64 * 1024 * 1024)?;
    let actual_hash = sha256_hex(&archive_bytes);
    if actual_hash != expected_hash {
        return Err(format!(
            "SHA-256 mismatch for {}: expected {}, got {}",
            update.asset_name, expected_hash, actual_hash
        ));
    }

    let tmp_dir = std::env::temp_dir().join(format!("shape-packing-update-{}", std::process::id()));
    std::fs::create_dir_all(&tmp_dir).map_err(|e| format!("Failed creating temp dir: {}", e))?;
    let archive_path = tmp_dir.join(&update.asset_name);
    std::fs::write(&archive_path, &archive_bytes)
        .map_err(|e| format!("Failed writing temp archive: {}", e))?;

    let extracted_bin = extract_binary_from_archive(&archive_path, &tmp_dir, &update.asset_name)?;
    let current_exe =
        std::env::current_exe().map_err(|e| format!("Failed locating current executable: {}", e))?;

    let mut backup_os = current_exe.as_os_str().to_os_string();
    backup_os.push(".old");
    let backup_path = PathBuf::from(backup_os);
    let _ = std::fs::remove_file(&backup_path);
    std::fs::rename(&current_exe, &backup_path)
        .map_err(|e| format!("Failed moving current executable to backup: {}", e))?;

    if let Err(copy_err) = std::fs::copy(&extracted_bin, &current_exe) {
        let _ = std::fs::rename(&backup_path, &current_exe);
        return Err(format!("Failed installing updated binary: {}", copy_err));
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&current_exe, std::fs::Permissions::from_mode(0o755));
    }
    let _ = std::fs::remove_dir_all(&tmp_dir);

    let forward_args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    std::process::Command::new(&current_exe)
        .args(&forward_args)
        .spawn()
        .map_err(|e| format!("Failed restarting updated worker: {}", e))?;

    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256_nist_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn test_semver_comparison() {
        assert!(is_newer_version("0.2.6", "v0.2.7"));
        assert!(is_newer_version("v0.2.6", "v0.3.0"));
        assert!(!is_newer_version("v0.2.6", "v0.2.6"));
        assert!(!is_newer_version("v0.2.7", "v0.2.6"));
    }

    #[test]
    fn test_parse_checksum_for_asset() {
        let txt = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef  shape-packing-worker-linux-x86_64.tar.gz\n";
        assert_eq!(
            parse_checksum_for_asset(txt, "shape-packing-worker-linux-x86_64.tar.gz"),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string())
        );
        assert_eq!(parse_checksum_for_asset(txt, "missing.zip"), None);
    }

    #[test]
    fn test_check_latest_release_detects_newer_with_mock() {
        let asset_name = platform_asset_name().unwrap();
        let body = serde_json::json!({
            "tag_name": "v99.0.0",
            "html_url": "https://github.com/targed/shape-packing/releases/tag/v99.0.0",
            "prerelease": false,
            "draft": false,
            "assets": [
                {"name": asset_name, "browser_download_url": "https://example.test/asset"},
                {"name": "checksums.sha256", "browser_download_url": "https://example.test/cs"}
            ]
        })
        .to_string();

        let agent = ureq::AgentBuilder::new()
            .middleware(move |_req: ureq::Request, _next: ureq::MiddlewareNext| {
                ureq::Response::new(200, "OK", &body)
            })
            .build();

        let found = check_latest_release_with_url(&agent, "https://api.test/latest", "v0.2.6")
            .unwrap()
            .expect("Expected newer release");
        assert_eq!(found.tag_name, "v99.0.0");
        assert_eq!(found.asset_name, asset_name);

        let none = check_latest_release_with_url(&agent, "https://api.test/latest", "v99.0.0").unwrap();
        assert!(none.is_none());
    }
}
