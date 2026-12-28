use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};

pub const REPO_OWNER: &str = "Java-Mx";
pub const REPO_NAME: &str = "fintrack-rustpy";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

const CHECK_TIMEOUT_SECS: u64 = 10;
const DOWNLOAD_TIMEOUT_SECS: u64 = 120;
const MAX_CHECKSUM_FILE_BYTES: usize = 256 * 1024;
const MAX_RELEASE_BODY_CHARS: usize = 360;

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubAsset {
    pub name: String,
    pub browser_download_url: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubRelease {
    pub tag_name: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub published_at: Option<String>,
    #[serde(default)]
    pub html_url: String,
    #[serde(default)]
    pub assets: Vec<GitHubAsset>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetInstallKind {
    WindowsInstallerExe,
    WindowsPortableZip,
    LinuxDeb,
    LinuxArchive,
}

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag_name: String,
    pub title: String,
    pub published_date: Option<String>,
    pub notes_summary: String,
    pub html_url: String,
    pub asset: Option<SelectedAsset>,
    pub checksum_asset: Option<GitHubAsset>,
    pub has_signature_asset: bool,
}

#[derive(Debug, Clone)]
pub struct SelectedAsset {
    pub name: String,
    pub download_url: String,
    pub size: u64,
    pub kind: AssetInstallKind,
}

#[derive(Debug, Clone)]
pub enum UpdateCheckOutcome {
    UpToDate { latest: Option<Box<ReleaseInfo>> },
    UpdateAvailable { release: Box<ReleaseInfo> },
}

#[derive(Debug, Clone)]
pub enum UpdateEvent {
    CheckCompleted(Result<UpdateCheckOutcome, String>),
    DownloadProgress {
        downloaded: u64,
        total: Option<u64>,
        phase: String,
    },
    InstallCompleted {
        message: String,
        should_exit: bool,
    },
    InstallFailed(String),
}

#[derive(Debug, Clone, Default)]
pub enum UpdatePhase {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available,
    ConfirmingInstall,
    Downloading {
        downloaded: u64,
        total: Option<u64>,
        phase: String,
    },
    Installed {
        message: String,
    },
    Error(String),
}

#[derive(Debug, Clone)]
pub struct UpdaterState {
    pub phase: UpdatePhase,
    pub latest_release: Option<ReleaseInfo>,
    pub indicator_unread: bool,
    pub last_backup_path: Option<String>,
}

impl Default for UpdaterState {
    fn default() -> Self {
        Self {
            phase: UpdatePhase::Idle,
            latest_release: None,
            indicator_unread: false,
            last_backup_path: None,
        }
    }
}

impl UpdaterState {
    pub fn has_available_update(&self) -> bool {
        matches!(
            self.phase,
            UpdatePhase::Available | UpdatePhase::ConfirmingInstall
        ) && self.latest_release.is_some()
    }

    pub fn is_busy(&self) -> bool {
        matches!(
            self.phase,
            UpdatePhase::Checking | UpdatePhase::Downloading { .. }
        )
    }
}

pub fn parse_semver_tag(tag: &str) -> Option<Version> {
    let trimmed = tag.trim();
    let stripped = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    Version::parse(stripped).ok()
}

pub fn is_newer_version(current_str: &str, candidate_str: &str) -> Result<bool, String> {
    let current = parse_semver_tag(current_str)
        .ok_or_else(|| format!("Invalid installed version: {current_str}"))?;
    let candidate = parse_semver_tag(candidate_str)
        .ok_or_else(|| format!("Invalid release version: {candidate_str}"))?;
    Ok(candidate > current)
}

/// Selects the highest stable (non-draft, non-prerelease) semantic version release.
pub fn select_latest_stable_release(
    releases: &[GitHubRelease],
) -> Option<(&GitHubRelease, Version)> {
    releases
        .iter()
        .filter(|r| !r.draft && !r.prerelease)
        .filter_map(|r| {
            let ver = parse_semver_tag(&r.tag_name)?;
            if !ver.pre.is_empty() {
                return None;
            }
            Some((r, ver))
        })
        .max_by(|(_, a), (_, b)| a.cmp(b))
}

/// Chooses the safest compatible downloadable asset for the target OS and CPU architecture.
pub fn select_asset_for_platform(
    assets: &[GitHubAsset],
    target_os: &str,
    target_arch: &str,
) -> Option<SelectedAsset> {
    let arch_ok = matches!(target_arch, "x86_64");
    if !arch_ok {
        return None;
    }

    match target_os {
        "windows" => {
            if let Some(a) = assets.iter().find(|a| {
                let n = a.name.to_ascii_lowercase();
                n.ends_with(".exe") && n.contains("windows") && n.contains("setup")
            }) {
                return Some(SelectedAsset {
                    name: a.name.clone(),
                    download_url: a.browser_download_url.clone(),
                    size: a.size,
                    kind: AssetInstallKind::WindowsInstallerExe,
                });
            }
            if let Some(a) = assets.iter().find(|a| {
                let n = a.name.to_ascii_lowercase();
                n.ends_with(".zip") && n.contains("windows") && n.contains("portable")
            }) {
                return Some(SelectedAsset {
                    name: a.name.clone(),
                    download_url: a.browser_download_url.clone(),
                    size: a.size,
                    kind: AssetInstallKind::WindowsPortableZip,
                });
            }
            None
        }
        "linux" => {
            if let Some(a) = assets
                .iter()
                .find(|a| a.name.to_ascii_lowercase().ends_with(".deb"))
            {
                return Some(SelectedAsset {
                    name: a.name.clone(),
                    download_url: a.browser_download_url.clone(),
                    size: a.size,
                    kind: AssetInstallKind::LinuxDeb,
                });
            }
            if let Some(a) = assets.iter().find(|a| {
                let n = a.name.to_ascii_lowercase();
                n.contains("linux") && (n.ends_with(".tar.gz") || n.ends_with(".zip"))
            }) {
                return Some(SelectedAsset {
                    name: a.name.clone(),
                    download_url: a.browser_download_url.clone(),
                    size: a.size,
                    kind: AssetInstallKind::LinuxArchive,
                });
            }
            None
        }
        _ => None,
    }
}

pub fn find_checksum_asset(assets: &[GitHubAsset]) -> Option<GitHubAsset> {
    assets
        .iter()
        .find(|a| {
            let n = a.name.to_ascii_lowercase();
            n.contains("sha256") && n.ends_with(".txt")
        })
        .cloned()
}

/// Parses a `SHA256SUMS.txt` manifest and looks up the expected hex digest for `target_filename`.
pub fn extract_expected_sha256(manifest: &str, target_filename: &str) -> Option<String> {
    let wanted = target_filename.trim().to_ascii_lowercase();
    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let hash = parts.next()?;
        let rest = parts.next()?;
        if hash.len() != 64 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
            continue;
        }
        let file_token = rest.trim_start_matches('*');
        let base = Path::new(file_token)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(file_token);
        if base.to_ascii_lowercase() == wanted {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("Failed to open downloaded file: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0_u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Failed reading downloaded file: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn verify_file_sha256(path: &Path, expected_hex: &str) -> Result<(), String> {
    let actual = sha256_file(path)?;
    let expected = expected_hex.trim().to_ascii_lowercase();
    if actual != expected {
        return Err(format!(
            "SHA-256 checksum mismatch (expected {}..., got {}...). Download rejected.",
            &expected[..12.min(expected.len())],
            &actual[..12.min(actual.len())]
        ));
    }
    Ok(())
}

fn summarize_notes(body: Option<&str>) -> String {
    let raw = body.unwrap_or("").trim();
    if raw.is_empty() {
        return "No release notes provided for this release.".into();
    }
    let cleaned = raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("<!--"))
        .map(|l| l.trim_start_matches('#').trim())
        .collect::<Vec<_>>()
        .join(" · ");
    if cleaned.chars().count() <= MAX_RELEASE_BODY_CHARS {
        cleaned
    } else {
        let mut s: String = cleaned.chars().take(MAX_RELEASE_BODY_CHARS - 1).collect();
        s.push('…');
        s
    }
}

pub fn evaluate_releases_for_platform(
    current_version: &str,
    releases: &[GitHubRelease],
    target_os: &str,
    target_arch: &str,
) -> Result<UpdateCheckOutcome, String> {
    let Some((rel, latest_ver)) = select_latest_stable_release(releases) else {
        let _ = parse_semver_tag(current_version)
            .ok_or_else(|| format!("Invalid installed version: {current_version}"))?;
        return Ok(UpdateCheckOutcome::UpToDate { latest: None });
    };

    let newer = is_newer_version(current_version, &rel.tag_name)?;
    let published_date = rel
        .published_at
        .as_deref()
        .and_then(|s| s.get(..10))
        .map(ToString::to_string);
    let asset = select_asset_for_platform(&rel.assets, target_os, target_arch);
    let checksum_asset = find_checksum_asset(&rel.assets);
    let has_signature_asset = rel
        .assets
        .iter()
        .any(|a| a.name.to_ascii_lowercase().ends_with(".sig"));

    let info = ReleaseInfo {
        version: latest_ver.to_string(),
        tag_name: rel.tag_name.clone(),
        title: rel
            .name
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| rel.tag_name.clone()),
        published_date,
        notes_summary: summarize_notes(rel.body.as_deref()),
        html_url: rel.html_url.clone(),
        asset,
        checksum_asset,
        has_signature_asset,
    };

    if newer {
        Ok(UpdateCheckOutcome::UpdateAvailable {
            release: Box::new(info),
        })
    } else {
        Ok(UpdateCheckOutcome::UpToDate {
            latest: Some(Box::new(info)),
        })
    }
}

fn build_http_agent(timeout_secs: u64) -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(timeout_secs)))
        .http_status_as_error(false)
        .build();
    config.into()
}

pub fn check_github_updates_blocking() -> Result<UpdateCheckOutcome, String> {
    let url = format!("https://api.github.com/repos/{REPO_OWNER}/{REPO_NAME}/releases?per_page=10");
    let agent = build_http_agent(CHECK_TIMEOUT_SECS);
    let mut response = agent
        .get(&url)
        .header("User-Agent", &format!("FinTrack-Rustpy/{CURRENT_VERSION}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Unable to reach GitHub Releases (offline or network error): {e}"))?;

    let status = response.status().as_u16();
    if status == 403 || status == 429 {
        return Err("GitHub API rate limit reached. Try checking again later.".into());
    }
    if status == 404 {
        return Err("No published GitHub releases were found for this repository.".into());
    }
    if !(200..300).contains(&status) {
        return Err(format!("GitHub Releases returned HTTP {status}."));
    }

    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("Failed reading GitHub Releases response: {e}"))?;
    let releases: Vec<GitHubRelease> = serde_json::from_str(&body)
        .map_err(|e| format!("Received invalid release metadata from GitHub: {e}"))?;

    evaluate_releases_for_platform(
        CURRENT_VERSION,
        &releases,
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
}

pub fn spawn_update_check() -> Receiver<UpdateEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let outcome = check_github_updates_blocking();
        let _ = tx.send(UpdateEvent::CheckCompleted(outcome));
    });
    rx
}

fn download_url_to_file(
    agent: &ureq::Agent,
    url: &str,
    dest: &Path,
    expected_total: Option<u64>,
    tx: &mpsc::Sender<UpdateEvent>,
) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("Refusing to download update over non-HTTPS URL.".into());
    }
    let mut response = agent
        .get(url)
        .header("User-Agent", &format!("FinTrack-Rustpy/{CURRENT_VERSION}"))
        .call()
        .map_err(|e| format!("Download failed: {e}"))?;

    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(format!("Update download failed with HTTP {status}."));
    }
    let content_len = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .or(expected_total);

    let mut reader = response.body_mut().as_reader();
    let mut file = File::create(dest).map_err(|e| format!("Failed creating temp file: {e}"))?;
    let mut buf = [0_u8; 32 * 1024];
    let mut downloaded: u64 = 0;
    let mut last_report: u64 = 0;

    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Interrupted while downloading update: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .map_err(|e| format!("Failed writing update file: {e}"))?;
        downloaded = downloaded.saturating_add(n as u64);
        if downloaded.saturating_sub(last_report) >= 64 * 1024 {
            last_report = downloaded;
            let _ = tx.send(UpdateEvent::DownloadProgress {
                downloaded,
                total: content_len,
                phase: "Downloading update package...".into(),
            });
        }
    }
    file.flush()
        .map_err(|e| format!("Failed flushing update file: {e}"))?;
    let _ = tx.send(UpdateEvent::DownloadProgress {
        downloaded,
        total: content_len.or(Some(downloaded)),
        phase: "Verifying SHA-256 checksum...".into(),
    });
    Ok(())
}

/// Downloads the verified release asset, checks SHA-256 against the release's `SHA256SUMS.txt`,
/// and performs a safe platform-appropriate install or handoff.
/// Never executes an unverified file and never modifies the user's database.
pub fn spawn_download_and_install(
    release: ReleaseInfo,
    data_dir: PathBuf,
    backup_note: String,
) -> Receiver<UpdateEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let result = perform_download_and_install(&release, &data_dir, &backup_note, &tx);
        match result {
            Ok((message, should_exit)) => {
                let _ = tx.send(UpdateEvent::InstallCompleted {
                    message,
                    should_exit,
                });
            }
            Err(err) => {
                let _ = tx.send(UpdateEvent::InstallFailed(err));
            }
        }
    });
    rx
}

fn perform_download_and_install(
    release: &ReleaseInfo,
    data_dir: &Path,
    backup_note: &str,
    tx: &mpsc::Sender<UpdateEvent>,
) -> Result<(String, bool), String> {
    let asset = release.asset.as_ref().ok_or_else(|| {
        format!(
            "No compatible update package is published for {}/{}. Visit {} to install manually.",
            std::env::consts::OS,
            std::env::consts::ARCH,
            release.html_url
        )
    })?;
    let checksum_asset = release.checksum_asset.as_ref().ok_or_else(|| {
        "Release does not provide a SHA-256 checksum manifest. Refusing unverified execution."
            .to_string()
    })?;

    let _ = tx.send(UpdateEvent::DownloadProgress {
        downloaded: 0,
        total: Some(asset.size),
        phase: "Fetching SHA-256 checksum manifest...".into(),
    });

    let agent = build_http_agent(DOWNLOAD_TIMEOUT_SECS);
    if !checksum_asset.browser_download_url.starts_with("https://") {
        return Err("Refusing non-HTTPS checksum download URL.".into());
    }
    let mut cs_resp = agent
        .get(&checksum_asset.browser_download_url)
        .header("User-Agent", &format!("FinTrack-Rustpy/{CURRENT_VERSION}"))
        .call()
        .map_err(|e| format!("Failed downloading checksum manifest: {e}"))?;
    let cs_status = cs_resp.status().as_u16();
    if !(200..300).contains(&cs_status) {
        return Err(format!("Checksum download returned HTTP {cs_status}."));
    }
    let manifest_text = cs_resp
        .body_mut()
        .with_config()
        .limit(MAX_CHECKSUM_FILE_BYTES as u64)
        .read_to_string()
        .map_err(|e| format!("Failed reading checksum manifest: {e}"))?;
    let expected_hash = extract_expected_sha256(&manifest_text, &asset.name).ok_or_else(|| {
        format!(
            "No SHA-256 entry found for '{}' in {}. Download aborted.",
            asset.name, checksum_asset.name
        )
    })?;

    let updates_dir = data_dir.join("updates").join(&release.tag_name);
    fs::create_dir_all(&updates_dir)
        .map_err(|e| format!("Could not prepare update directory: {e}"))?;
    let safe_name = Path::new(&asset.name)
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| "Invalid asset filename from release metadata.".to_string())?;
    let dest_path = updates_dir.join(safe_name);
    let temp_path = updates_dir.join(format!("{safe_name}.part"));

    let _ = tx.send(UpdateEvent::DownloadProgress {
        downloaded: 0,
        total: Some(asset.size),
        phase: "Downloading update package...".into(),
    });

    if let Err(err) = download_url_to_file(
        &agent,
        &asset.download_url,
        &temp_path,
        if asset.size > 0 {
            Some(asset.size)
        } else {
            None
        },
        tx,
    ) {
        let _ = fs::remove_file(&temp_path);
        return Err(err);
    }

    if let Err(err) = verify_file_sha256(&temp_path, &expected_hash) {
        let _ = fs::remove_file(&temp_path);
        return Err(err);
    }

    if dest_path.exists() {
        let _ = fs::remove_file(&dest_path);
    }
    fs::rename(&temp_path, &dest_path)
        .map_err(|e| format!("Failed finalising verified download: {e}"))?;

    match asset.kind {
        AssetInstallKind::WindowsInstallerExe => {
            #[cfg(target_os = "windows")]
            {
                let _ = tx.send(UpdateEvent::DownloadProgress {
                    downloaded: asset.size,
                    total: Some(asset.size),
                    phase: "Launching verified installer...".into(),
                });
                std::process::Command::new(&dest_path)
                    .args(["/CLOSEAPPLICATIONS", "/RESTARTAPPLICATIONS"])
                    .spawn()
                    .map_err(|e| {
                        format!(
                            "Verified installer saved at {}, but failed to launch automatically: {e}. Run it manually to complete the upgrade.",
                            dest_path.display()
                        )
                    })?;
                Ok((
                    format!(
                        "SHA-256 verified. DB backed up ({backup_note}). Launching {} installer and closing FinTrack safely...",
                        release.tag_name
                    ),
                    true,
                ))
            }
            #[cfg(not(target_os = "windows"))]
            {
                Ok((
                    format!(
                        "SHA-256 verified. Saved to {} (DB backup: {backup_note}).",
                        dest_path.display()
                    ),
                    false,
                ))
            }
        }
        AssetInstallKind::WindowsPortableZip => Ok((
            format!(
                "SHA-256 verified (DB backup: {backup_note}). Portable archive saved to {}. Close FinTrack and extract over your portable folder.",
                dest_path.display()
            ),
            false,
        )),
        AssetInstallKind::LinuxDeb => Ok((
            format!(
                "SHA-256 verified (DB backup: {backup_note}). Package saved to {}. Run: sudo apt install \"{}\"",
                dest_path.display(),
                dest_path.display()
            ),
            false,
        )),
        AssetInstallKind::LinuxArchive => Ok((
            format!(
                "SHA-256 verified (DB backup: {backup_note}). Archive saved to {}. Close FinTrack and extract to upgrade.",
                dest_path.display()
            ),
            false,
        )),
    }
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn sample_release(
        tag: &str,
        draft: bool,
        prerelease: bool,
        assets: Vec<GitHubAsset>,
    ) -> GitHubRelease {
        GitHubRelease {
            tag_name: tag.into(),
            name: Some(format!("FinTrack-Rustpy {tag}")),
            body: Some("## Highlights\n- Improved alignment\n- Added updater".into()),
            draft,
            prerelease,
            published_at: Some("2026-12-28T10:00:00Z".into()),
            html_url: format!("https://github.com/Java-Mx/fintrack-rustpy/releases/tag/{tag}"),
            assets,
        }
    }

    fn sample_asset(name: &str, size: u64) -> GitHubAsset {
        GitHubAsset {
            name: name.into(),
            browser_download_url: format!(
                "https://github.com/Java-Mx/fintrack-rustpy/releases/download/v0.2.0/{name}"
            ),
            size,
        }
    }

    #[test]
    fn semver_comparison_is_not_alphabetical() {
        assert!(is_newer_version("0.2.0", "v0.10.0").unwrap());
        assert!(is_newer_version("0.1.9", "0.2.0").unwrap());
        assert!(!is_newer_version("0.2.0", "v0.2.0").unwrap());
        assert!(!is_newer_version("0.2.0", "v0.1.9").unwrap());
        assert!(is_newer_version("bad", "0.2.0").is_err());
    }

    #[test]
    fn stable_release_filtering_ignores_drafts_and_prereleases() {
        let releases = vec![
            sample_release("v0.3.0-rc.1", false, true, vec![]),
            sample_release("v0.4.0", true, false, vec![]),
            sample_release("v0.2.0-beta.2", false, false, vec![]),
            sample_release("v0.1.0", false, false, vec![]),
            sample_release("v0.2.0", false, false, vec![]),
        ];
        let (rel, ver) = select_latest_stable_release(&releases).unwrap();
        assert_eq!(rel.tag_name, "v0.2.0");
        assert_eq!(ver, Version::new(0, 2, 0));
    }

    #[test]
    fn asset_selection_picks_correct_platform_or_handles_missing_gracefully() {
        let assets = vec![
            sample_asset("FinTrack-v0.2.0-Windows-x64-Portable.zip", 1_200_000),
            sample_asset("FinTrack-v0.2.0-Windows-x64-Setup.exe", 2_500_000),
            sample_asset("personal-finance-manager_0.2.0-1_amd64.deb", 1_400_000),
            sample_asset("FinTrack-v0.2.0-SHA256SUMS.txt", 640),
        ];
        let win = select_asset_for_platform(&assets, "windows", "x86_64").unwrap();
        assert_eq!(win.kind, AssetInstallKind::WindowsInstallerExe);
        assert_eq!(win.name, "FinTrack-v0.2.0-Windows-x64-Setup.exe");

        let linux = select_asset_for_platform(&assets, "linux", "x86_64").unwrap();
        assert_eq!(linux.kind, AssetInstallKind::LinuxDeb);

        assert!(select_asset_for_platform(&assets, "macos", "aarch64").is_none());
        assert!(select_asset_for_platform(&[], "windows", "x86_64").is_none());
        assert_eq!(
            find_checksum_asset(&assets).unwrap().name,
            "FinTrack-v0.2.0-SHA256SUMS.txt"
        );
    }

    #[test]
    fn checksum_manifest_parsing_and_verification_rejects_mismatches() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("FinTrack-v0.2.0-Windows-x64-Setup.exe");
        fs::write(&file_path, b"verified fintrack installer payload").unwrap();
        let actual = sha256_file(&file_path).unwrap();

        let manifest = format!(
            "# SHA256SUMS\n{actual}  FinTrack-v0.2.0-Windows-x64-Setup.exe\n0000000000000000000000000000000000000000000000000000000000000000 *other.zip\n"
        );
        let parsed =
            extract_expected_sha256(&manifest, "FinTrack-v0.2.0-Windows-x64-Setup.exe").unwrap();
        assert_eq!(parsed, actual);
        assert!(verify_file_sha256(&file_path, &parsed).is_ok());

        // Tampered payload must be rejected
        fs::write(&file_path, b"corrupted payload").unwrap();
        assert!(verify_file_sha256(&file_path, &parsed).is_err());

        // Missing filename returns None
        assert!(extract_expected_sha256(&manifest, "nonexistent.exe").is_none());
    }

    #[test]
    fn evaluate_releases_handles_up_to_date_and_update_available() {
        let releases = vec![sample_release(
            "v0.2.0",
            false,
            false,
            vec![
                sample_asset("FinTrack-v0.2.0-Windows-x64-Setup.exe", 2_000_000),
                sample_asset("FinTrack-v0.2.0-SHA256SUMS.txt", 300),
            ],
        )];

        let available =
            evaluate_releases_for_platform("0.1.0", &releases, "windows", "x86_64").unwrap();
        match available {
            UpdateCheckOutcome::UpdateAvailable { release } => {
                assert_eq!(release.version, "0.2.0");
                assert_eq!(release.published_date.as_deref(), Some("2026-12-28"));
                assert!(release.asset.is_some());
                assert!(release.checksum_asset.is_some());
            }
            other => panic!("expected UpdateAvailable, got {other:?}"),
        }

        let current =
            evaluate_releases_for_platform("0.2.0", &releases, "windows", "x86_64").unwrap();
        assert!(matches!(current, UpdateCheckOutcome::UpToDate { .. }));

        // Empty release list (e.g., no stable release yet) does not crash
        let empty = evaluate_releases_for_platform("0.2.0", &[], "windows", "x86_64").unwrap();
        assert!(matches!(
            empty,
            UpdateCheckOutcome::UpToDate { latest: None }
        ));
    }
}
