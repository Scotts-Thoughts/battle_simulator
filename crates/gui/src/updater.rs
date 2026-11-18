//! Updates (docs/updates.md): the same rules as the unified frontend's updater. When the app
//! starts it asks GitHub whether a newer release is out and, only if the user says so, downloads
//! it, checks it against the release's SHA-256s and swaps the exe. Windows lets a running exe be
//! renamed (not overwritten), so the swap needs no helper: the running exe moves into
//! `updates/previous/` (kept for one rollback), the new one takes its name, and the app starts it
//! and closes.
//!
//! The user decides which version they run, and the app never nags: "Remind me tomorrow", "Skip
//! this version" and "Never ask me" are kept in `%APPDATA%\battlesim\updates.json`, and the
//! Updates screen (`updates_screen.rs`) shows and undoes them, lists every release and installs
//! any of them, newer or older.
//!
//! Only a copy built by the release workflow (`.github/workflows/release.yml` sets
//! `BATTLESIM_RELEASE_BUILD`) updates itself; one built on this PC with cargo never does.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// Where releases come from.
pub const REPO: &str = "Scotts-Thoughts/battle_simulator";
/// This copy's version (the release workflow writes the release's into Cargo.toml).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Set by the release workflow: only a copy built there updates itself.
const RELEASE_BUILD: Option<&str> = option_env!("BATTLESIM_RELEASE_BUILD");
const STARTUP_CHECK_DELAY: Duration = Duration::from_secs(5);
const USER_AGENT: &str = "battlesim-updater";
/// The updater's folder, next to the exe.
pub const UPDATES: &str = "updates";
pub const ROLLBACK_CMD: &str = "Roll back to previous version.cmd";
/// The exe's name inside `updates/` (`staging/<version>/` and `previous/`), whatever the user
/// calls their copy.
const KEPT_EXE: &str = "battlesim-gui.exe";
/// The newest `manifest.json` format this updater reads.
const MANIFEST_FORMAT: u32 = 1;

// -------------------------------------------------------------------------------------------------
// Versions and releases

/// "1.2.3" (or "v1.2.3") as numbers; None for anything else.
pub fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let v = v.trim();
    let mut parts = v.strip_prefix('v').unwrap_or(v).split('.');
    let version = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    parts.next().is_none().then_some(version)
}

pub fn compare_versions(a: &str, b: &str) -> Ordering {
    parse_version(a).unwrap_or_default().cmp(&parse_version(b).unwrap_or_default())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub url: String,
    pub size: u64,
}

/// A published release the updater can install: tagged `vX.Y.Z`, with a `manifest.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub name: String,
    /// The release notes: the message of the commit that released it.
    pub notes: String,
    pub published: String,
    pub page: String,
    pub assets: BTreeMap<String, Asset>,
}

impl Release {
    /// The full download, for people who don't have the app yet and for the updater.
    pub fn zip_name(&self) -> String {
        format!("battlesim-{}-win.zip", self.version)
    }

    /// The download's size from the release's file list (0 when it isn't listed).
    pub fn download_size(&self) -> u64 {
        self.assets.get(&self.zip_name()).map_or(0, |a| a.size)
    }
}

/// GitHub's release list (`/repos/<repo>/releases`): the releases the updater can install,
/// newest first.
pub fn parse_releases(json: &str) -> Result<Vec<Release>, String> {
    let body: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("unexpected answer from GitHub ({e})"))?;
    let list = body.as_array().ok_or("unexpected answer from GitHub")?;
    let mut releases = Vec::new();
    for raw in list {
        let tag = raw["tag_name"].as_str().unwrap_or("");
        let Some(version) = tag.strip_prefix('v').filter(|v| parse_version(v).is_some()) else { continue };
        if raw["draft"].as_bool() == Some(true) {
            continue;
        }
        let mut assets = BTreeMap::new();
        for a in raw["assets"].as_array().into_iter().flatten() {
            if let (Some(name), Some(url)) = (a["name"].as_str(), a["browser_download_url"].as_str()) {
                assets.insert(name.to_owned(), Asset { url: url.to_owned(), size: a["size"].as_u64().unwrap_or(0) });
            }
        }
        if !assets.contains_key("manifest.json") {
            continue;
        }
        releases.push(Release {
            version: version.to_owned(),
            name: raw["name"].as_str().filter(|n| !n.is_empty()).unwrap_or(tag).to_owned(),
            notes: raw["body"].as_str().unwrap_or("").to_owned(),
            published: raw["published_at"].as_str().unwrap_or("").to_owned(),
            page: raw["html_url"].as_str().unwrap_or("").to_owned(),
            assets,
        });
    }
    releases.sort_by(|a, b| compare_versions(&b.version, &a.version));
    Ok(releases)
}

/// A release's `manifest.json` (written by `tools/release/ci-build.ps1`): the zip to download
/// and the exe in it, each with its size and SHA-256.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    pub version: String,
    pub zip: String,
    pub zip_size: u64,
    pub zip_sha256: String,
    pub exe: String,
    pub exe_size: u64,
    pub exe_sha256: String,
}

pub fn parse_manifest(text: &str) -> Result<Manifest, String> {
    let m: Manifest = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("its manifest.json can't be read ({e})"))?;
    if m.format > MANIFEST_FORMAT {
        return Err(format!("version {} needs a newer updater than this copy has: download it once from GitHub", m.version));
    }
    if parse_version(&m.version).is_none() {
        return Err(format!("its manifest names version \"{}\"", m.version));
    }
    for name in [&m.zip, &m.exe] {
        if name.is_empty() || name.contains(['/', '\\', ':']) || name.starts_with('.') {
            return Err(format!("its manifest names the file \"{name}\""));
        }
    }
    for hash in [&m.zip_sha256, &m.exe_sha256] {
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("its manifest has a damaged checksum".into());
        }
    }
    Ok(m)
}

// -------------------------------------------------------------------------------------------------
// The user's choices

/// Whether, and about which version, the user wants to be asked (`updates.json`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prefs {
    /// "Never ask me": no check at start-up at all, not even a request to GitHub.
    #[serde(default)]
    pub silenced: bool,
    /// "Skip this version": no question about it or anything older; a newer one is asked about.
    #[serde(default)]
    pub skipped: Option<String>,
    /// "Remind me tomorrow" (also what closing the question does): no question before this
    /// time, the next local midnight (seconds since 1970).
    #[serde(default)]
    pub remind_after: Option<i64>,
}

impl Prefs {
    /// Whether the user asked not to be told about `version` at `now`.
    pub fn quiet_about(&self, version: &str, now: i64) -> bool {
        self.silenced
            || self.skipped.as_deref().is_some_and(|s| compare_versions(version, s) != Ordering::Greater)
            || self.remind_after.is_some_and(|t| now < t)
    }
}

fn prefs_file() -> Option<PathBuf> {
    crate::prefs::dir().map(|d| d.join("updates.json"))
}

fn load_prefs() -> Prefs {
    prefs_file().and_then(|f| fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn save_prefs(prefs: &Prefs) -> Result<(), String> {
    let file = prefs_file().ok_or("no folder for the app's files (APPDATA)")?;
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(&file, serde_json::to_string_pretty(prefs).unwrap_or_default()).map_err(|e| format!("could not save {} ({e})", file.display()))
}

pub fn unix_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// The next local midnight after `now`: "Remind me tomorrow" asks again on the first launch of
/// the next day.
pub fn next_local_midnight(now: i64) -> i64 {
    let offset = local_offset();
    ((now + offset).div_euclid(86_400) + 1) * 86_400 - offset
}

/// How far the local clock is ahead of UTC, in seconds.
#[cfg(windows)]
fn local_offset() -> i64 {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
    let secs = |t: &SYSTEMTIME| crate::issues::parse_time(&format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond));
    // SAFETY: both only write the SYSTEMTIME they are handed, which is plain data.
    let (mut local, mut utc): (SYSTEMTIME, SYSTEMTIME) = unsafe { (std::mem::zeroed(), std::mem::zeroed()) };
    unsafe {
        GetLocalTime(&mut local);
        GetSystemTime(&mut utc);
    }
    match (secs(&local), secs(&utc)) {
        // Read a moment apart, so rounded to the quarter hour every time zone is a multiple of.
        (Some(l), Some(u)) => ((l - u) as f64 / 900.0).round() as i64 * 900,
        _ => 0,
    }
}

#[cfg(not(windows))]
fn local_offset() -> i64 {
    0
}

// -------------------------------------------------------------------------------------------------
// The install: the exe and updates/ beside it

/// Where this copy lives: the exe, with `updates/` beside it.
#[derive(Clone, Debug)]
pub struct Install {
    pub exe: PathBuf,
}

impl Install {
    fn root(&self) -> &Path {
        self.exe.parent().unwrap_or(Path::new("."))
    }

    pub fn updates(&self) -> PathBuf {
        self.root().join(UPDATES)
    }

    fn previous_dir(&self) -> PathBuf {
        self.updates().join("previous")
    }

    fn previous_exe(&self) -> PathBuf {
        self.previous_dir().join(KEPT_EXE)
    }

    fn staging_root(&self) -> PathBuf {
        self.updates().join("staging")
    }

    fn staging(&self, version: &str) -> PathBuf {
        self.staging_root().join(version)
    }

    fn staged_exe(&self, version: &str) -> PathBuf {
        self.staging(version).join(KEPT_EXE)
    }

    /// The version kept in `updates/previous/` for a rollback, if its exe is there.
    pub fn previous_version(&self) -> Option<String> {
        if !fs::metadata(self.previous_exe()).is_ok_and(|m| m.len() > 0) {
            return None;
        }
        let v = fs::read_to_string(self.previous_dir().join("version.txt")).ok()?;
        let v = v.trim();
        parse_version(v).is_some().then(|| v.to_owned())
    }
}

/// A rename, retried for a few seconds: a virus scanner holds a new exe open for a moment after
/// it is written.
fn rename(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut tries = 0;
    loop {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(e) if tries < 20 && e.kind() != std::io::ErrorKind::NotFound => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(150));
            }
            Err(e) => return Err(e),
        }
    }
}

fn remove(path: &Path) -> std::io::Result<()> {
    let mut tries = 0;
    loop {
        match fs::remove_file(path) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(_) if tries < 20 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(150));
            }
            Err(e) => return Err(e),
        }
    }
}

/// Puts `new_exe` in the running exe's place. The running exe moves to `updates/previous/` as
/// the version to roll back to; the one kept there before goes once the swap has worked. Undone
/// if the new exe can't take its place.
pub fn swap_in(install: &Install, new_exe: &Path, current_version: &str) -> Result<(), String> {
    let dir = install.previous_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("could not make {} ({e})", dir.display()))?;
    let previous = install.previous_exe();
    let older = dir.join("older.exe");
    remove(&older).map_err(|e| format!("could not remove {} ({e})", older.display()))?;
    let had_older = previous.exists();
    if had_older {
        rename(&previous, &older).map_err(|e| format!("could not move the version kept in {} ({e}). Is another copy of it open?", dir.display()))?;
    }
    let restore_older = || {
        if had_older {
            let _ = rename(&older, &previous);
        }
    };
    if let Err(e) = rename(&install.exe, &previous) {
        restore_older();
        return Err(format!("could not move {} aside ({e}). Nothing changed.", install.exe.display()));
    }
    if let Err(e) = rename(new_exe, &install.exe) {
        let _ = rename(&previous, &install.exe);
        restore_older();
        return Err(format!("could not put the new version in place ({e}). Nothing changed."));
    }
    let _ = fs::write(dir.join("version.txt"), current_version);
    let _ = remove(&older);
    Ok(())
}

/// A rollback: the version in `updates/previous/` and the running one change places, so rolling
/// forward again is the same swap. Returns the version now in place.
pub fn swap_back(install: &Install, current_version: &str) -> Result<String, String> {
    let target = install.previous_version().ok_or("there is no previous version to roll back to")?;
    let previous = install.previous_exe();
    let aside = install.previous_dir().join("swap.exe");
    remove(&aside).map_err(|e| format!("could not remove {} ({e})", aside.display()))?;
    rename(&install.exe, &aside).map_err(|e| format!("could not move {} aside ({e}). Nothing changed.", install.exe.display()))?;
    if let Err(e) = rename(&previous, &install.exe) {
        let _ = rename(&aside, &install.exe);
        return Err(format!("could not put version {target} in place ({e}). Nothing changed."));
    }
    let version_file = install.previous_dir().join("version.txt");
    if rename(&aside, &previous).is_ok() {
        let _ = fs::write(&version_file, current_version);
    } else {
        // Version `target` is in place; the newer one stays in previous/swap.exe, not offered.
        let _ = fs::remove_file(&version_file);
    }
    Ok(target)
}

/// Starts `exe` with this copy's arguments, outside any job object this copy runs in: a
/// terminal or launcher may kill everything in its job when this copy closes, the new one too.
pub fn relaunch(exe: &Path) -> Result<(), String> {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
        let start = |flags: u32| {
            std::process::Command::new(exe)
                .args(&args)
                .creation_flags(flags)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
        };
        if start(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_BREAKAWAY_FROM_JOB).is_ok() {
            return Ok(());
        }
        // In a job that forbids breaking away: a process WMI creates belongs to no job.
        if start_through_wmi(exe, &args) {
            return Ok(());
        }
        start(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP).map(drop).map_err(|e| format!("could not start {} ({e})", exe.display()))
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new(exe).args(&args).spawn().map(drop).map_err(|e| format!("could not start {} ({e})", exe.display()))
    }
}

#[cfg(windows)]
fn start_through_wmi(exe: &Path, args: &[OsString]) -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let quote = |s: String| if s.is_empty() || s.contains([' ', '\t', '"']) { format!("\"{}\"", s.replace('"', "\\\"")) } else { s };
    let line = std::iter::once(exe.as_os_str()).chain(args.iter().map(OsString::as_os_str)).map(|a| quote(a.to_string_lossy().into_owned())).collect::<Vec<_>>().join(" ");
    let cwd = std::env::current_dir().ok().or_else(|| exe.parent().map(Path::to_path_buf)).unwrap_or_default();
    let script = "$r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $env:BATTLESIM_RELAUNCH; CurrentDirectory = $env:BATTLESIM_RELAUNCH_CWD }; exit [int]$r.ReturnValue";
    std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("BATTLESIM_RELAUNCH", line)
        .env("BATTLESIM_RELAUNCH_CWD", cwd)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .is_ok_and(|s| s.success())
}

/// `updates\Roll back to previous version.cmd`: puts back the previous version without the app,
/// for when a new version won't even start. Written on every launch and by every swap, with the
/// two versions it swaps written in.
fn rollback_cmd(exe_name: &str, current: &str, previous: Option<&str>) -> String {
    let Some(previous) = previous else {
        return ["@echo off", "rem Written by Battle Simulator's updater (crates/gui/src/updater.rs).", "echo There is no previous version to roll back to.", "pause", ""].join("\r\n");
    };
    format!(
        r#"@echo off
rem Written by Battle Simulator's updater (crates/gui/src/updater.rs). Puts back version {previous}
rem in place of {current}, for when the newer one does not even start.
if not exist "%~dp0previous\{KEPT_EXE}" (
    echo There is no previous version to roll back to.
    pause
    exit /b 1
)
echo This puts back version {previous} of Battle Simulator in place of {current}.
echo Close Battle Simulator first. It opens again when the rollback is done.
pause
move /y "%~dp0..\{exe_name}" "%~dp0previous\swap.exe" >nul || goto failed
move /y "%~dp0previous\{KEPT_EXE}" "%~dp0..\{exe_name}" >nul || goto undo
move /y "%~dp0previous\swap.exe" "%~dp0previous\{KEPT_EXE}" >nul
> "%~dp0previous\version.txt" echo {current}
start "" "%~dp0..\{exe_name}"
exit /b 0
:undo
move /y "%~dp0previous\swap.exe" "%~dp0..\{exe_name}" >nul
:failed
echo The rollback did not work. Is Battle Simulator still open? Close it and try again.
pause
exit /b 1
"#
    )
    .replace('\n', "\r\n")
}

fn write_rollback_cmd(install: &Install, current: &str, previous: Option<&str>) {
    let name = install.exe.file_name().map_or_else(|| KEPT_EXE.to_owned(), |n| n.to_string_lossy().into_owned());
    let _ = fs::create_dir_all(install.updates());
    let _ = fs::write(install.updates().join(ROLLBACK_CMD), rollback_cmd(&name, current, previous));
}

// -------------------------------------------------------------------------------------------------
// Downloads

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether the file at `path` has this size and SHA-256.
fn file_is(path: &Path, size: u64, sha256: &str) -> bool {
    if !fs::metadata(path).is_ok_and(|m| m.len() == size) {
        return false;
    }
    let Ok(mut f) = fs::File::open(path) else { return false };
    let mut hash = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        match f.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => hash.update(&buf[..n]),
            Err(_) => return false,
        }
    }
    hex(hash.finalize().as_slice()).eq_ignore_ascii_case(sha256)
}

fn agent() -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    let config = ureq::Agent::config_builder()
        .tls_config(tls)
        .http_status_as_error(false)
        .user_agent(USER_AGENT)
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(60)))
        .build();
    ureq::Agent::new_with_config(config)
}

fn get(agent: &ureq::Agent, url: &str, accept: &str) -> Result<ureq::http::Response<ureq::Body>, String> {
    let response = agent.get(url).header("Accept", accept).call().map_err(|e| format!("could not reach GitHub ({e})"))?;
    let status = response.status().as_u16();
    if (200..300).contains(&status) {
        return Ok(response);
    }
    let limited = matches!(status, 403 | 429) && response.headers().get("x-ratelimit-remaining").is_some_and(|v| v.as_bytes() == b"0");
    Err(if limited { "GitHub's limit on update checks was reached; try again in an hour".into() } else { format!("GitHub answered {status}") })
}

fn get_text(agent: &ureq::Agent, url: &str, accept: &str) -> Result<String, String> {
    get(agent, url, accept)?.into_body().read_to_string().map_err(|e| format!("the answer did not arrive whole ({e})"))
}

/// Every release the updater can install, newest first (`feed`: GitHub's release list, or
/// `BATTLESIM_UPDATE_FEED`, any server answering with the same JSON).
pub fn list_releases(feed: &str) -> Result<Vec<Release>, String> {
    parse_releases(&get_text(&agent(), feed, "application/vnd.github+json")?)
}

fn fetch_manifest(agent: &ureq::Agent, release: &Release) -> Result<Manifest, String> {
    let asset = release.assets.get("manifest.json").ok_or_else(|| format!("release {} has no manifest.json", release.version))?;
    let manifest = parse_manifest(&get_text(agent, &asset.url, "application/octet-stream")?).map_err(|e| format!("release {}: {e}", release.version))?;
    if manifest.version != release.version {
        return Err(format!("release {} has the manifest of {}", release.version, manifest.version));
    }
    if !release.assets.contains_key(&manifest.zip) {
        return Err(format!("release {} is missing {}", release.version, manifest.zip));
    }
    Ok(manifest)
}

// -------------------------------------------------------------------------------------------------
// The updater

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Job {
    Downloading { version: String, received: u64, total: u64 },
    /// Downloaded and checked, in `updates/staging/<version>/`: a restart installs it.
    Ready { version: String },
}

/// A question for the user, drawn by `updates_screen::dialogs` on any screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// At start-up: a newer version is out.
    Available(Release),
    /// After "Never ask me": how to change their mind.
    Silenced,
    /// A download finished: restart now or later.
    Ready(String),
    /// Install this release, picked on the Updates screen (newer or older).
    Install(Release),
    /// Roll back to the version kept in `updates/previous/`.
    Rollback(String),
    /// The swap or the restart did not work.
    Failed(String),
}

#[derive(Clone, Debug, Default)]
pub struct State {
    pub enabled: bool,
    /// Why updates are off, shown on the Updates screen.
    pub disabled_reason: Option<String>,
    pub current: String,
    /// The version kept for a rollback.
    pub previous: Option<String>,
    /// A newer version than this one.
    pub available: Option<String>,
    pub prefs: Prefs,
    pub checking: bool,
    pub last_checked: Option<String>,
    pub releases: Vec<Release>,
    pub job: Option<Job>,
    pub error: Option<String>,
    /// This version, when the last swap put it in place.
    pub just_installed: Option<String>,
    pub ask: Option<Ask>,
}

impl State {
    /// Whether the user asked not to be told about the version available now.
    pub fn quiet(&self) -> bool {
        self.available.as_deref().is_none_or(|v| self.prefs.quiet_about(v, unix_now()))
    }

    pub fn release(&self, version: &str) -> Option<&Release> {
        self.releases.iter().find(|r| r.version == version)
    }
}

struct Inner {
    state: Mutex<State>,
    install: Option<Install>,
    feed: String,
    /// Bumped to stop a download: one whose number is out of date stops and leaves the state
    /// alone.
    generation: AtomicU64,
    ctx: Mutex<Option<egui::Context>>,
    started: AtomicBool,
    announced: AtomicBool,
}

/// The app's updater; cheap to clone (the threads it starts hold a clone).
#[derive(Clone)]
pub struct Updater {
    inner: Arc<Inner>,
}

/// Why this copy doesn't update itself, or None when it does.
fn disabled_reason() -> Option<String> {
    if !cfg!(windows) {
        return Some("Updates only work on Windows.".into());
    }
    if std::env::var("BATTLESIM_UPDATES").is_ok_and(|v| v.eq_ignore_ascii_case("off")) {
        return Some("Updates are turned off (BATTLESIM_UPDATES=off).".into());
    }
    if RELEASE_BUILD.is_none() && std::env::var_os("BATTLESIM_UPDATE_FEED").is_none() {
        return Some("This copy was built on this computer, not downloaded from a GitHub release, so it doesn't update itself. Copies from a release do.".into());
    }
    None
}

impl Updater {
    /// The main window's updater: on only in a copy from a GitHub release, on Windows.
    pub fn new() -> Updater {
        let feed = std::env::var("BATTLESIM_UPDATE_FEED").unwrap_or_else(|_| format!("https://api.github.com/repos/{REPO}/releases?per_page=100"));
        match (disabled_reason(), std::env::current_exe()) {
            (None, Ok(exe)) => Updater::on(Install { exe }, feed),
            (Some(reason), _) => Updater::off(reason),
            (None, Err(e)) => Updater::off(format!("Updates are off: the app could not find its own file ({e}).")),
        }
    }

    pub fn off(reason: impl Into<String>) -> Updater {
        let state = State { current: VERSION.into(), disabled_reason: Some(reason.into()), prefs: load_prefs(), ..Default::default() };
        Updater::with(state, None, String::new())
    }

    fn on(install: Install, feed: String) -> Updater {
        let mut state = State { enabled: true, current: VERSION.into(), prefs: load_prefs(), ..Default::default() };
        let updates = install.updates();
        let marker = updates.join("just-installed.txt");
        if let Ok(v) = fs::read_to_string(&marker) {
            let _ = fs::remove_file(&marker);
            if v.trim() == VERSION {
                state.just_installed = Some(VERSION.into());
            }
        }
        state.previous = install.previous_version();
        // A download of the version now running isn't needed any more.
        let _ = fs::remove_dir_all(install.staging(VERSION));
        if updates.exists() {
            write_rollback_cmd(&install, VERSION, state.previous.as_deref());
        }
        Updater::with(state, Some(install), feed)
    }

    /// An updater in `state` that never touches the network or the disk, for drawing the screen.
    #[cfg(test)]
    pub fn with_state(state: State) -> Updater {
        Updater::with(state, None, String::new())
    }

    fn with(state: State, install: Option<Install>, feed: String) -> Updater {
        Updater {
            inner: Arc::new(Inner {
                state: Mutex::new(state),
                install,
                feed,
                generation: AtomicU64::new(0),
                ctx: Mutex::new(None),
                started: AtomicBool::new(false),
                announced: AtomicBool::new(false),
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.inner.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn repaint(&self) {
        if let Some(ctx) = self.inner.ctx.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            ctx.request_repaint();
        }
    }

    pub fn snapshot(&self) -> State {
        self.lock().clone()
    }

    /// Once a frame. The first one starts the start-up check (after 5 s), unless the user chose
    /// "Never ask me": then not even a request goes to GitHub.
    pub fn frame(&self, ctx: &egui::Context) {
        if self.inner.started.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        *self.inner.ctx.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctx.clone());
        let s = self.lock();
        if !s.enabled || s.prefs.silenced {
            return;
        }
        drop(s);
        let me = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(STARTUP_CHECK_DELAY);
            me.run_check(true);
        });
    }

    /// "Updated to version …", once, for the status line after an update.
    pub fn take_installed_note(&self) -> Option<String> {
        let v = self.lock().just_installed.clone()?;
        (!self.inner.announced.swap(true, std::sync::atomic::Ordering::SeqCst)).then(|| format!("Updated to version {v}"))
    }

    /// The rail's mark: "▶" while downloading; "•" for a download ready to install, or a newer
    /// version the user hasn't asked to be left alone about.
    pub fn badge(&self) -> Option<&'static str> {
        let s = self.lock();
        match &s.job {
            Some(Job::Downloading { .. }) => Some("▶"),
            Some(Job::Ready { .. }) => Some("•"),
            None => (s.available.is_some() && !s.quiet()).then_some("•"),
        }
    }

    /// Looks for new versions; `prompt` asks the start-up question if there is one the user
    /// wants to hear about.
    pub fn check(&self, prompt: bool) {
        {
            let mut s = self.lock();
            if !s.enabled || s.checking {
                return;
            }
            s.checking = true;
        }
        self.repaint();
        let me = self.clone();
        std::thread::spawn(move || me.run_check(prompt));
    }

    fn run_check(&self, prompt: bool) {
        {
            let mut s = self.lock();
            if !s.enabled {
                return;
            }
            s.checking = true;
        }
        let result = list_releases(&self.inner.feed);
        let mut s = self.lock();
        s.checking = false;
        match result {
            Ok(releases) => {
                let available = releases.first().filter(|r| compare_versions(&r.version, &s.current) == Ordering::Greater).map(|r| r.version.clone());
                s.available = available;
                s.releases = releases;
                s.last_checked = Some(crate::issues::now());
                s.error = None;
            }
            Err(e) => s.error = Some(format!("Could not check for updates: {e}")),
        }
        if prompt && !s.quiet() && s.job.is_none() && s.ask.is_none() {
            if let Some(r) = s.available.clone().and_then(|v| s.release(&v).cloned()) {
                s.ask = Some(Ask::Available(r));
            }
        }
        drop(s);
        self.repaint();
    }

    /// The question waiting for the user, if any.
    pub fn ask(&self) -> Option<Ask> {
        self.lock().ask.clone()
    }

    pub fn set_ask(&self, ask: Option<Ask>) {
        self.lock().ask = ask;
        self.repaint();
    }

    pub fn set_prefs(&self, change: impl FnOnce(&mut Prefs)) {
        let mut s = self.lock();
        change(&mut s.prefs);
        if let Err(e) = save_prefs(&s.prefs) {
            s.error = Some(e);
        }
    }

    /// Downloads `version` into `updates/staging/`; when it is checked, asks to restart.
    pub fn install(&self, version: &str) {
        let release = {
            let mut s = self.lock();
            if !s.enabled || matches!(s.job, Some(Job::Downloading { .. })) {
                return;
            }
            let Some(release) = s.release(version).cloned() else {
                s.error = Some(format!("Version {version} is not in the list; check for updates again."));
                return;
            };
            s.error = None;
            s.job = Some(Job::Downloading { version: version.to_owned(), received: 0, total: release.download_size() });
            release
        };
        let generation = self.inner.generation.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        self.repaint();
        let me = self.clone();
        std::thread::spawn(move || {
            let result = me.download(&release, generation);
            let mut s = me.lock();
            if me.stopped(generation) {
                return;
            }
            match result {
                Ok(()) => {
                    s.job = Some(Job::Ready { version: release.version.clone() });
                    if s.ask.is_none() {
                        s.ask = Some(Ask::Ready(release.version.clone()));
                    }
                }
                Err(e) => {
                    s.job = None;
                    s.error = Some(format!("The download of version {} failed: {e}", release.version));
                }
            }
            drop(s);
            me.repaint();
        });
    }

    /// Stops the download running now.
    pub fn stop(&self) {
        self.inner.generation.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut s = self.lock();
        if matches!(s.job, Some(Job::Downloading { .. })) {
            s.job = None;
            s.error = Some("The download was stopped.".into());
        }
    }

    fn stopped(&self, generation: u64) -> bool {
        self.inner.generation.load(std::sync::atomic::Ordering::SeqCst) != generation
    }

    fn progress(&self, generation: u64, version: &str, received: u64, total: u64) {
        let mut s = self.lock();
        if self.stopped(generation) {
            return;
        }
        s.job = Some(Job::Downloading { version: version.to_owned(), received, total });
        drop(s);
        self.repaint();
    }

    /// The zip from the release, checked, and the exe in it unpacked and checked, into
    /// `updates/staging/<version>/`. A download already there and whole is used as it is.
    fn download(&self, release: &Release, generation: u64) -> Result<(), String> {
        let install = self.inner.install.as_ref().ok_or("updates are off")?;
        let agent = agent();
        let manifest = fetch_manifest(&agent, release)?;
        let dir = install.staging(&release.version);
        if file_is(&install.staged_exe(&release.version), manifest.exe_size, &manifest.exe_sha256) {
            return Ok(());
        }
        // One download is kept at a time.
        for entry in fs::read_dir(install.staging_root()).into_iter().flatten().flatten() {
            if entry.path() != dir {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
        fs::create_dir_all(&dir).map_err(|e| format!("could not write to {} ({e}). Battle Simulator has to be in a folder it can write to, not under Program Files.", install.root().display()))?;
        let zip_path = dir.join(format!("{}.part", manifest.zip));
        let total = manifest.zip_size;
        self.progress(generation, &release.version, 0, total);
        let mut reader = get(&agent, &release.assets[&manifest.zip].url, "application/octet-stream")?.into_body().into_reader();
        let mut file = fs::File::create(&zip_path).map_err(|e| format!("could not write {} ({e})", zip_path.display()))?;
        let mut hash = Sha256::new();
        let mut buf = vec![0u8; 256 * 1024];
        let (mut received, mut shown) = (0u64, 0u64);
        let failed = |file: fs::File, why: String| {
            drop(file);
            let _ = fs::remove_file(&zip_path);
            Err(why)
        };
        loop {
            if self.stopped(generation) {
                return failed(file, "stopped".into());
            }
            let n = match reader.read(&mut buf) {
                Ok(n) => n,
                Err(e) => return failed(file, format!("the connection broke ({e})")),
            };
            if n == 0 {
                break;
            }
            if let Err(e) = file.write_all(&buf[..n]) {
                return failed(file, format!("could not write the download ({e})"));
            }
            hash.update(&buf[..n]);
            received += n as u64;
            if received > total {
                return failed(file, "the download is bigger than the release says".into());
            }
            if received - shown >= 512 * 1024 {
                shown = received;
                self.progress(generation, &release.version, received, total);
            }
        }
        if let Err(e) = file.flush() {
            return failed(file, format!("could not write the download ({e})"));
        }
        if received != total || !hex(hash.finalize().as_slice()).eq_ignore_ascii_case(&manifest.zip_sha256) {
            return failed(file, "the download is damaged (it doesn't match the release's checksum); try again".into());
        }
        drop(file);
        let unpacked = unpack(&zip_path, &manifest, &dir);
        let _ = fs::remove_file(&zip_path);
        unpacked
    }

    /// Installs the downloaded version: the swap only. Returns the version put in place.
    fn swap_ready(&self) -> Result<String, String> {
        let install = self.inner.install.as_ref().ok_or("updates are off")?;
        let version = match &self.lock().job {
            Some(Job::Ready { version }) => version.clone(),
            _ => return Err("no update is ready".into()),
        };
        let staged = install.staged_exe(&version);
        if !staged.exists() {
            self.lock().job = None;
            return Err("the download is gone; download it again".into());
        }
        swap_in(install, &staged, VERSION)?;
        let _ = fs::remove_dir_all(install.staging(&version));
        Ok(version)
    }

    /// After a swap: the marker the new copy reads, the rollback .cmd for the new pair, and
    /// the new copy started. Ok means this window should close now.
    fn start_new(&self, version: &str) -> Result<(), String> {
        let install = self.inner.install.as_ref().ok_or("updates are off")?;
        let _ = fs::write(install.updates().join("just-installed.txt"), version);
        write_rollback_cmd(install, version, Some(VERSION));
        relaunch(&install.exe).map_err(|e| format!("Version {version} is installed, but it could not be started ({e}). Close this window and start Battle Simulator again."))
    }

    /// Installs the download that is ready and starts it. Ok: close this window now.
    pub fn restart_and_install(&self) -> Result<(), String> {
        let version = self.swap_ready()?;
        self.lock().job = None;
        self.start_new(&version)
    }

    /// Puts back the version kept in `updates/previous/` and starts it. Ok: close this window now.
    pub fn rollback(&self) -> Result<(), String> {
        let install = self.inner.install.as_ref().ok_or("updates are off")?;
        if matches!(self.lock().job, Some(Job::Downloading { .. })) {
            return Err("a download is running; stop it first".into());
        }
        let version = swap_back(install, VERSION)?;
        self.start_new(&version)
    }
}

/// The exe out of the downloaded zip into `dir`, checked against the manifest.
fn unpack(zip_path: &Path, manifest: &Manifest, dir: &Path) -> Result<(), String> {
    let file = fs::File::open(zip_path).map_err(|e| format!("could not open the download ({e})"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("the download can't be unpacked ({e})"))?;
    let mut entry = archive.by_name(&manifest.exe).map_err(|_| format!("the download has no {}", manifest.exe))?;
    let part = dir.join(format!("{KEPT_EXE}.part"));
    let mut out = fs::File::create(&part).map_err(|e| format!("could not write {} ({e})", part.display()))?;
    let mut hash = Sha256::new();
    let mut size = 0u64;
    let mut buf = vec![0u8; 256 * 1024];
    let result = loop {
        match entry.read(&mut buf) {
            Ok(0) => break out.flush().map_err(|e| e.to_string()),
            Ok(n) => {
                if let Err(e) = out.write_all(&buf[..n]) {
                    break Err(e.to_string());
                }
                hash.update(&buf[..n]);
                size += n as u64;
            }
            Err(e) => break Err(e.to_string()),
        }
    };
    drop(out);
    let ok = result.is_ok() && size == manifest.exe_size && hex(hash.finalize().as_slice()).eq_ignore_ascii_case(&manifest.exe_sha256);
    if !ok {
        let _ = fs::remove_file(&part);
        return Err(match result {
            Err(e) => format!("could not unpack the download ({e})"),
            Ok(()) => "the unpacked program doesn't match the release's checksum".into(),
        });
    }
    rename(&part, &dir.join(KEPT_EXE)).map_err(|e| format!("could not unpack the download ({e})"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::time::Instant;

    fn release_json(version: &str, assets: &[(&str, &str, u64)], draft: bool) -> serde_json::Value {
        serde_json::json!({
            "tag_name": format!("v{version}"),
            "name": format!("v{version}"),
            "body": format!("v{version} notes"),
            "draft": draft,
            "published_at": "2026-11-17T22:42:39Z",
            "html_url": format!("https://github.com/{REPO}/releases/tag/v{version}"),
            "assets": assets.iter().map(|(name, url, size)| serde_json::json!({ "name": name, "browser_download_url": url, "size": size })).collect::<Vec<_>>(),
        })
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert_eq!(parse_version("v1.10.2"), Some((1, 10, 2)));
        assert_eq!(parse_version("0.2.0"), Some((0, 2, 0)));
        assert_eq!(parse_version("1.2"), None);
        assert_eq!(parse_version("1.2.3.4"), None);
        assert_eq!(parse_version("1.2.x"), None);
        assert_eq!(compare_versions("0.10.0", "0.9.9"), Ordering::Greater);
        assert_eq!(compare_versions("1.0.0", "v1.0.0"), Ordering::Equal);
    }

    /// Drafts, tags that aren't versions and releases without a manifest are left out; the
    /// rest come newest first.
    #[test]
    fn the_release_list_keeps_installable_releases_newest_first() {
        let m = ("manifest.json", "https://x/m", 10);
        let list = serde_json::json!([
            release_json("0.9.0", &[m], false),
            release_json("0.10.0", &[m, ("battlesim-0.10.0-win.zip", "https://x/z", 1234)], false),
            release_json("0.11.0", &[m], true),
            release_json("0.8.0", &[("battlesim-0.8.0-win.zip", "https://x/z", 5)], false),
            { "tag_name": "nightly", "assets": [{ "name": "manifest.json", "browser_download_url": "https://x/m" }] },
        ]);
        let releases = parse_releases(&list.to_string()).unwrap();
        assert_eq!(releases.iter().map(|r| r.version.as_str()).collect::<Vec<_>>(), ["0.10.0", "0.9.0"]);
        assert_eq!(releases[0].download_size(), 1234);
        assert_eq!(releases[1].download_size(), 0);
        assert!(parse_releases("{\"message\": \"Not Found\"}").is_err());
    }

    #[test]
    fn a_manifest_names_plain_files_and_whole_checksums() {
        let good = Manifest { format: 1, version: "0.3.0".into(), zip: "battlesim-0.3.0-win.zip".into(), zip_size: 3, zip_sha256: "a".repeat(64), exe: "battlesim-gui.exe".into(), exe_size: 5, exe_sha256: "B".repeat(64) };
        let text = serde_json::to_string(&good).unwrap();
        assert_eq!(parse_manifest(&format!("\u{feff}{text}")).unwrap(), good);
        let bad = |change: fn(&mut Manifest)| {
            let mut m = good.clone();
            change(&mut m);
            parse_manifest(&serde_json::to_string(&m).unwrap())
        };
        assert!(bad(|m| m.exe = "..\\evil.exe".into()).is_err());
        assert!(bad(|m| m.zip = "dir/x.zip".into()).is_err());
        assert!(bad(|m| m.zip_sha256 = "abc".into()).is_err());
        assert!(bad(|m| m.version = "latest".into()).is_err());
        assert!(bad(|m| m.format = 2).unwrap_err().contains("newer updater"));
    }

    #[test]
    fn the_users_choices_quiet_the_question() {
        let now = 1_000_000;
        assert!(!Prefs::default().quiet_about("1.0.0", now));
        assert!(Prefs { silenced: true, ..Default::default() }.quiet_about("1.0.0", now));
        let skipped = Prefs { skipped: Some("1.0.0".into()), ..Default::default() };
        assert!(skipped.quiet_about("1.0.0", now));
        assert!(skipped.quiet_about("0.9.0", now));
        assert!(!skipped.quiet_about("1.0.1", now), "a newer version than the skipped one is asked about");
        let later = Prefs { remind_after: Some(now + 60), ..Default::default() };
        assert!(later.quiet_about("1.0.0", now));
        assert!(!later.quiet_about("1.0.0", now + 60));
    }

    #[test]
    fn tomorrow_is_the_next_local_midnight() {
        let now = unix_now();
        let next = next_local_midnight(now);
        assert!(next > now && next <= now + 86_400);
        assert_eq!((next + local_offset()).rem_euclid(86_400), 0);
        assert_eq!(next_local_midnight(next), next + 86_400);
    }

    fn temp_install(name: &str) -> Install {
        let root = std::env::temp_dir().join(format!("battlesim-updater-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let exe = root.join("My Battle Simulator.exe");
        fs::write(&exe, "version 0.2.0").unwrap();
        Install { exe }
    }

    fn read(p: &Path) -> String {
        fs::read_to_string(p).unwrap()
    }

    /// An update keeps the version it replaces; a rollback puts it back and keeps the newer
    /// one, so rolling forward is the same swap; the next update replaces the kept one.
    #[test]
    fn swaps_keep_one_version_to_go_back_to() {
        let install = temp_install("swap");
        let new = install.updates().join("new.exe");
        fs::create_dir_all(install.updates()).unwrap();
        fs::write(&new, "version 0.3.0").unwrap();
        swap_in(&install, &new, "0.2.0").unwrap();
        assert_eq!(read(&install.exe), "version 0.3.0");
        assert!(!new.exists());
        assert_eq!(install.previous_version().as_deref(), Some("0.2.0"));
        assert_eq!(read(&install.previous_exe()), "version 0.2.0");

        assert_eq!(swap_back(&install, "0.3.0").unwrap(), "0.2.0");
        assert_eq!(read(&install.exe), "version 0.2.0");
        assert_eq!(install.previous_version().as_deref(), Some("0.3.0"));
        assert_eq!(swap_back(&install, "0.2.0").unwrap(), "0.3.0", "rolling forward");
        assert_eq!(read(&install.exe), "version 0.3.0");

        fs::write(&new, "version 0.4.0").unwrap();
        swap_in(&install, &new, "0.3.0").unwrap();
        assert_eq!(read(&install.exe), "version 0.4.0");
        assert_eq!(install.previous_version().as_deref(), Some("0.3.0"));
        assert_eq!(read(&install.previous_exe()), "version 0.3.0");
        assert!(!install.previous_dir().join("older.exe").exists());
    }

    /// A swap that can't finish leaves everything as it was, the kept version too.
    #[test]
    fn a_failed_swap_changes_nothing() {
        let install = temp_install("failed-swap");
        let new = install.updates().join("new.exe");
        fs::create_dir_all(install.updates()).unwrap();
        fs::write(&new, "version 0.3.0").unwrap();
        swap_in(&install, &new, "0.2.0").unwrap();
        let err = swap_in(&install, &install.updates().join("gone.exe"), "0.3.0").unwrap_err();
        assert!(err.contains("Nothing changed"), "{err}");
        assert_eq!(read(&install.exe), "version 0.3.0");
        assert_eq!(install.previous_version().as_deref(), Some("0.2.0"));
        assert_eq!(read(&install.previous_exe()), "version 0.2.0");
        assert!(swap_back(&temp_install("no-previous"), "0.2.0").is_err());
    }

    #[test]
    fn the_rollback_cmd_names_both_versions_and_the_users_exe() {
        let cmd = rollback_cmd("My Battle Simulator.exe", "0.3.0", Some("0.2.0"));
        assert!(cmd.contains("version 0.2.0 of Battle Simulator in place of 0.3.0"));
        assert!(cmd.contains(r#"move /y "%~dp0previous\battlesim-gui.exe" "%~dp0..\My Battle Simulator.exe""#));
        assert!(cmd.contains(r#"> "%~dp0previous\version.txt" echo 0.3.0"#));
        assert!(cmd.contains("\r\n") && !cmd.replace("\r\n", "").contains('\n'), "CRLF throughout");
        assert!(rollback_cmd("x.exe", "0.3.0", None).contains("no previous version"));
    }

    /// A path's status, extra header lines and body.
    type Route = (String, u16, &'static str, Vec<u8>);

    /// A one-connection-at-a-time HTTP server answering `routes` (filled in once its address is
    /// known, since the release list names it); its address.
    fn serve(routes: Arc<Mutex<Vec<Route>>>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut request = Vec::new();
                let mut byte = [0u8; 1];
                while !request.ends_with(b"\r\n\r\n") && stream.read(&mut byte).is_ok_and(|n| n == 1) {
                    request.push(byte[0]);
                }
                let line = String::from_utf8_lossy(&request).lines().next().unwrap_or("").to_owned();
                let path = line.split(' ').nth(1).unwrap_or("").to_owned();
                let found = routes.lock().unwrap().iter().find(|r| r.0 == path).map(|r| (r.1, r.2, r.3.clone()));
                let (status, headers, body) = found.unwrap_or((404, "", b"no".to_vec()));
                let head = format!("HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n", body.len());
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(&body);
            }
        });
        base
    }

    fn sha(bytes: &[u8]) -> String {
        hex(Sha256::digest(bytes).as_slice())
    }

    fn wait_for(what: &str, up: &Updater, done: impl Fn(&State) -> bool) -> State {
        let start = Instant::now();
        loop {
            let s = up.snapshot();
            if done(&s) {
                return s;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "{what}: still {s:?}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// The whole update against a local stand-in for GitHub: the check finds the newer version,
    /// the download is checked and unpacked, the swap puts it in place; a damaged download is
    /// refused and removed.
    #[test]
    fn an_update_downloads_checks_and_swaps() {
        crate::prefs::use_temp_dir();
        let exe_bytes = b"the new battlesim-gui.exe".repeat(100_000);
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file("battlesim-gui.exe", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(&exe_bytes).unwrap();
        let zip_bytes = zip.finish().unwrap().into_inner();
        let manifest = |zip_sha: String| {
            serde_json::to_vec(&Manifest {
                format: 1,
                version: "9.0.0".into(),
                zip: "battlesim-9.0.0-win.zip".into(),
                zip_size: zip_bytes.len() as u64,
                zip_sha256: zip_sha,
                exe: "battlesim-gui.exe".into(),
                exe_size: exe_bytes.len() as u64,
                exe_sha256: sha(&exe_bytes),
            })
            .unwrap()
        };
        // Two feeds on one server: a good release, and one whose zip checksum is wrong.
        let routes = Arc::new(Mutex::new(vec![
            ("/good/manifest.json".to_string(), 200, "", manifest(sha(&zip_bytes))),
            ("/good/zip".to_string(), 200, "", zip_bytes.clone()),
            ("/bad/manifest.json".to_string(), 200, "", manifest("0".repeat(64))),
            ("/bad/zip".to_string(), 200, "", zip_bytes.clone()),
            ("/limited".to_string(), 403, "x-ratelimit-remaining: 0\r\n", b"{}".to_vec()),
        ]));
        let base = serve(routes.clone());
        for which in ["good", "bad"] {
            let feed = serde_json::json!([
                release_json("9.0.0", &[("manifest.json", &format!("{base}/{which}/manifest.json"), 10), ("battlesim-9.0.0-win.zip", &format!("{base}/{which}/zip"), zip_bytes.len() as u64)], false),
                release_json("0.1.0", &[("manifest.json", &format!("{base}/none"), 10)], false),
            ]);
            routes.lock().unwrap().push((format!("/{which}/feed"), 200, "", feed.to_string().into_bytes()));
        }

        // The limit on unauthenticated checks gets its own message.
        assert!(list_releases(&format!("{base}/limited")).unwrap_err().contains("limit on update checks"));

        // A damaged download.
        let install = temp_install("bad-download");
        let up = Updater::on(install.clone(), format!("{base}/bad/feed"));
        up.check(false);
        let s = wait_for("check", &up, |s| s.last_checked.is_some() || s.error.is_some());
        assert_eq!(s.available.as_deref(), Some("9.0.0"), "{s:?}");
        up.install("9.0.0");
        let s = wait_for("bad download", &up, |s| s.job.is_none());
        assert!(s.error.as_deref().is_some_and(|e| e.contains("damaged")), "{s:?}");
        assert!(fs::read_dir(install.staging("9.0.0")).unwrap().next().is_none(), "the damaged zip is removed");

        // A good one: checked, unpacked, ready, swapped in.
        let install = temp_install("good-download");
        let up = Updater::on(install.clone(), format!("{base}/good/feed"));
        up.check(true);
        let s = wait_for("check", &up, |s| s.last_checked.is_some() || s.error.is_some());
        assert!(matches!(&s.ask, Some(Ask::Available(r)) if r.version == "9.0.0"), "the start-up question: {s:?}");
        assert_eq!(up.badge(), Some("•"));
        up.set_ask(None);
        up.install("9.0.0");
        let s = wait_for("good download", &up, |s| matches!(s.job, Some(Job::Ready { .. })) || s.error.is_some());
        assert_eq!(s.job, Some(Job::Ready { version: "9.0.0".into() }), "{s:?}");
        assert_eq!(s.ask, Some(Ask::Ready("9.0.0".into())));
        assert_eq!(fs::read(install.staged_exe("9.0.0")).unwrap(), exe_bytes);
        assert!(!install.staging("9.0.0").join("battlesim-9.0.0-win.zip.part").exists(), "the zip goes once unpacked");
        assert_eq!(up.swap_ready().unwrap(), "9.0.0");
        assert_eq!(fs::read(&install.exe).unwrap(), exe_bytes);
        assert_eq!(install.previous_version().as_deref(), Some(VERSION));
        assert!(!install.staging("9.0.0").exists());

        // Downloading it again finds the copy in staging and skips the download.
        let up = Updater::on(install.clone(), format!("{base}/good/feed"));
        fs::create_dir_all(install.staging("9.0.0")).unwrap();
        fs::write(install.staged_exe("9.0.0"), &exe_bytes).unwrap();
        up.check(false);
        wait_for("check", &up, |s| s.last_checked.is_some());
        up.install("9.0.0");
        let s = wait_for("staged copy", &up, |s| matches!(s.job, Some(Job::Ready { .. })) || s.error.is_some());
        assert_eq!(s.job, Some(Job::Ready { version: "9.0.0".into() }), "{s:?}");
    }

    /// A release made by tools/release/ci-build.ps1 downloads, checks and unpacks here: the zip
    /// PowerShell writes and its manifest.json read as the updater needs. Run with the release's
    /// folder: `BATTLESIM_RELEASE_DIR=dist-release cargo test -p gui -- --ignored made_by`.
    #[test]
    #[ignore = "needs a release folder in BATTLESIM_RELEASE_DIR"]
    fn a_release_made_by_the_build_script_installs() {
        crate::prefs::use_temp_dir();
        let dir = PathBuf::from(std::env::var_os("BATTLESIM_RELEASE_DIR").expect("BATTLESIM_RELEASE_DIR"));
        let text = fs::read_to_string(dir.join("manifest.json")).unwrap();
        let manifest = parse_manifest(&text).unwrap();
        let routes = Arc::new(Mutex::new(vec![("/manifest.json".to_string(), 200, "", text.into_bytes()), ("/zip".to_string(), 200, "", fs::read(dir.join(&manifest.zip)).unwrap())]));
        let base = serve(routes.clone());
        let feed = serde_json::json!([release_json(&manifest.version, &[("manifest.json", &format!("{base}/manifest.json"), 10), (&manifest.zip, &format!("{base}/zip"), manifest.zip_size)], false)]);
        routes.lock().unwrap().push(("/feed".to_string(), 200, "", feed.to_string().into_bytes()));
        let install = temp_install("made-by-script");
        let up = Updater::on(install.clone(), format!("{base}/feed"));
        up.check(false);
        wait_for("check", &up, |s| s.last_checked.is_some() || s.error.is_some());
        up.install(&manifest.version);
        let s = wait_for("download", &up, |s| matches!(s.job, Some(Job::Ready { .. })) || s.error.is_some());
        assert_eq!(s.job, Some(Job::Ready { version: manifest.version.clone() }), "{s:?}");
        assert!(file_is(&install.staged_exe(&manifest.version), manifest.exe_size, &manifest.exe_sha256));
    }

    /// The next launch after a swap says so once, and has its rollback .cmd.
    #[test]
    fn the_next_launch_knows_it_was_just_installed() {
        crate::prefs::use_temp_dir();
        let install = temp_install("relaunch");
        fs::create_dir_all(install.updates()).unwrap();
        fs::write(install.updates().join("just-installed.txt"), VERSION).unwrap();
        let up = Updater::on(install.clone(), String::new());
        assert_eq!(up.snapshot().just_installed.as_deref(), Some(VERSION));
        assert_eq!(up.take_installed_note(), Some(format!("Updated to version {VERSION}")));
        assert_eq!(up.take_installed_note(), None);
        assert!(!install.updates().join("just-installed.txt").exists());
        assert!(read(&install.updates().join(ROLLBACK_CMD)).contains("no previous version"));
    }
}
