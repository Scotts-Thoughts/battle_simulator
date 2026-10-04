//! Issues reported from inside the app (F12 or the Report button): one folder per issue under
//! `issues/` at the top of the repository, committed with the code so they travel between
//! computers. The `/issues` Claude Code skill (.claude/skills/issues) reads the same folders,
//! fixes the bugs and writes the fix notes back; the Issues screen is where they are checked
//! and closed.
//!
//! ```text
//! issues/0007-results-table-sorts-wrong/
//!     issue.json          title, description, status, history, what the app was doing
//!     screenshot.png      the window when it was reported, with the reporter's markings
//!     attachments/        files dropped onto the report
//!     fix-technical.md    how it was fixed (written by Claude)
//!     fix-user.md         what changed, in plain words (written by Claude)
//! ```
//!
//! Open -> Fix applied (Claude) -> Resolved (a person, after checking). A fix that did not
//! work goes back to Open, and so does a resolved issue that comes back.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    Open,
    FixApplied,
    Resolved,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Open => "Open",
            Status::FixApplied => "Fix applied",
            Status::Resolved => "Resolved",
        }
    }
}

/// One line of an issue's history: a status change, or a note left without changing it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub at: String,
    /// "user" for changes made in the app, "claude" for the skill.
    pub by: String,
    pub status: Status,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// issue.json. Fields this version does not know (added by hand or by a later version) are
/// kept when the file is rewritten.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IssueFile {
    pub id: u32,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub status: Status,
    pub created: String,
    pub updated: String,
    /// Relative to the issue's folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screenshot: Option<String>,
    /// Relative to the issue's folder.
    #[serde(default)]
    pub attachments: Vec<String>,
    /// What the app was doing when it was reported: screen, files, run settings.
    #[serde(default)]
    pub context: BTreeMap<String, String>,
    #[serde(default)]
    pub history: Vec<Event>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub dir: PathBuf,
    pub file: IssueFile,
    pub fix_user: Option<String>,
    pub fix_technical: Option<String>,
}

impl Issue {
    /// The folder name, which tells issues apart even if two computers handed out the same id.
    pub fn key(&self) -> String {
        self.dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }
}

/// Where issues live: `issues/` in the repository this app was built from (found from the
/// executable, then the working directory, then the build), or `BATTLESIM_ISSUES` if set.
/// Away from a checkout, under %APPDATA%\battlesim.
pub fn root() -> PathBuf {
    if let Some(dir) = std::env::var_os("BATTLESIM_ISSUES") {
        return PathBuf::from(dir);
    }
    let is_repo = |d: &Path| d.join("Cargo.toml").is_file() && d.join("crates").join("gui").is_dir();
    let starts = [std::env::current_exe().ok(), std::env::current_dir().ok(), Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")))];
    for start in starts.into_iter().flatten() {
        if let Some(repo) = start.ancestors().find(|d| is_repo(d)) {
            return repo.join("issues");
        }
    }
    let base = std::env::var_os("APPDATA").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"))).unwrap_or_default();
    base.join("battlesim").join("issues")
}

/// Every issue under `root`, newest first, and a line for each folder that could not be read.
pub fn scan(root: &Path) -> (Vec<Issue>, Vec<String>) {
    let mut issues = vec![];
    let mut errors = vec![];
    let Ok(entries) = std::fs::read_dir(root) else { return (issues, errors) };
    for e in entries.flatten() {
        let dir = e.path();
        if !dir.join("issue.json").is_file() {
            continue;
        }
        match load(&dir) {
            Ok(i) => issues.push(i),
            Err(err) => errors.push(format!("{}: {err:#}", dir.file_name().unwrap_or_default().to_string_lossy())),
        }
    }
    issues.sort_by(|a, b| b.file.id.cmp(&a.file.id).then_with(|| b.key().cmp(&a.key())));
    (issues, errors)
}

pub fn load(dir: &Path) -> Result<Issue> {
    let text = std::fs::read_to_string(dir.join("issue.json")).context("reading issue.json")?;
    let file: IssueFile = serde_json::from_str(text.trim_start_matches('\u{feff}')).context("issue.json")?;
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).ok().filter(|t| !t.trim().is_empty());
    Ok(Issue { dir: dir.to_owned(), file, fix_user: read("fix-user.md"), fix_technical: read("fix-technical.md") })
}

fn write(dir: &Path, file: &IssueFile) -> Result<()> {
    let mut text = serde_json::to_string_pretty(file)?;
    text.push('\n');
    std::fs::write(dir.join("issue.json"), text).context("writing issue.json")
}

/// Move an issue to `status` (from the app), noting why. Reads the file again first, so edits
/// the skill made since the last scan are kept.
pub fn set_status(dir: &Path, status: Status, note: &str) -> Result<()> {
    let mut issue = load(dir)?;
    let now = now();
    issue.file.status = status;
    issue.file.updated = now.clone();
    issue.file.history.push(Event { at: now, by: "user".into(), status, note: note.trim().to_owned() });
    write(dir, &issue.file)
}

/// A report about to be filed.
pub struct Draft {
    pub title: String,
    pub description: String,
    /// The annotated window.
    pub screenshot: Option<egui::ColorImage>,
    /// Files the reporter dropped or picked, copied in.
    pub attachments: Vec<PathBuf>,
    /// Files made from the app's state (name, contents): the strategy in the editor, the last
    /// run's summary.
    pub generated: Vec<(String, String)>,
    pub context: BTreeMap<String, String>,
}

/// File a report: a new numbered folder with everything in it. Returns the issue.
pub fn create(root: &Path, draft: Draft) -> Result<Issue> {
    std::fs::create_dir_all(root).with_context(|| format!("creating {}", root.display()))?;
    let id = next_id(root);
    let mut dir = root.join(format!("{id:04}-{}", slug(&draft.title)));
    let mut n = 2;
    while dir.exists() {
        dir = root.join(format!("{id:04}-{}-{n}", slug(&draft.title)));
        n += 1;
    }
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;

    let screenshot = match &draft.screenshot {
        Some(img) => {
            let rgba: Vec<u8> = img.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b(), 255]).collect();
            image::save_buffer(dir.join("screenshot.png"), &rgba, img.size[0] as u32, img.size[1] as u32, image::ExtendedColorType::Rgba8).context("saving the screenshot")?;
            Some("screenshot.png".to_owned())
        }
        None => None,
    };

    let mut attachments = vec![];
    if !draft.attachments.is_empty() || !draft.generated.is_empty() {
        let into = dir.join("attachments");
        std::fs::create_dir_all(&into)?;
        for src in &draft.attachments {
            let name = src.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "file".into());
            let dest = unique(&into, &name);
            std::fs::copy(src, &dest).with_context(|| format!("attaching {}", src.display()))?;
            attachments.push(format!("attachments/{}", dest.file_name().unwrap().to_string_lossy()));
        }
        for (name, text) in &draft.generated {
            let dest = unique(&into, name);
            std::fs::write(&dest, text).with_context(|| format!("attaching {name}"))?;
            attachments.push(format!("attachments/{}", dest.file_name().unwrap().to_string_lossy()));
        }
    }

    let now = now();
    let file = IssueFile {
        id,
        title: draft.title.trim().to_owned(),
        description: draft.description.trim().to_owned(),
        status: Status::Open,
        created: now.clone(),
        updated: now.clone(),
        screenshot,
        attachments,
        context: draft.context,
        history: vec![Event { at: now, by: "user".into(), status: Status::Open, note: "Reported".into() }],
        extra: Default::default(),
    };
    write(&dir, &file)?;
    load(&dir)
}

fn next_id(root: &Path) -> u32 {
    let from_name = |n: &str| n.split('-').next().and_then(|d| d.parse::<u32>().ok());
    let names = std::fs::read_dir(root).into_iter().flatten().flatten().filter_map(|e| from_name(&e.file_name().to_string_lossy()));
    names.max().unwrap_or(0) + 1
}

/// "Results table sorts wrong!" -> "results-table-sorts-wrong"
pub fn slug(title: &str) -> String {
    let words: Vec<String> = title.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_ascii_lowercase).collect();
    let mut s = String::new();
    for w in words {
        if s.len() + w.len() > 40 {
            break;
        }
        if !s.is_empty() {
            s.push('-');
        }
        s.push_str(&w);
    }
    if s.is_empty() { "issue".into() } else { s }
}

/// `dir/name`, or `dir/stem-2.ext` and so on if that is taken.
fn unique(dir: &Path, name: &str) -> PathBuf {
    let p = dir.join(name);
    if !p.exists() {
        return p;
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s, format!(".{e}")),
        _ => (name, String::new()),
    };
    (2..).map(|n| dir.join(format!("{stem}-{n}{ext}"))).find(|p| !p.exists()).unwrap()
}

// -------------------------------------------------------------------------------------------------
// Time, as UTC "2026-10-03T14:05:09Z" in the files, without a date library.

pub fn now() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let (y, m, d) = civil(days);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem / 60 % 60, rem % 60)
}

/// Seconds since 1970 for a timestamp in the files ("…Z" or with no zone, read as UTC).
pub fn parse_time(t: &str) -> Option<i64> {
    let t = t.trim().trim_end_matches('Z');
    let (date, time) = t.split_once('T').unwrap_or((t, "00:00:00"));
    let mut d = date.split('-').map(|x| x.parse::<i64>());
    let (y, m, day) = (d.next()?.ok()?, d.next()?.ok()?, d.next()?.ok()?);
    let mut h = time.split(':').map(|x| x.split('.').next().unwrap_or("0").parse::<i64>());
    let (hh, mm, ss) = (h.next().and_then(Result::ok).unwrap_or(0), h.next().and_then(Result::ok).unwrap_or(0), h.next().and_then(Result::ok).unwrap_or(0));
    Some(days_from_civil(y, m, day) * 86_400 + hh * 3600 + mm * 60 + ss)
}

/// "5 min ago", "3 days ago"; the timestamp itself if it cannot be read.
pub fn ago(t: &str) -> String {
    let Some(at) = parse_time(t) else { return t.to_owned() };
    let now = parse_time(&now()).unwrap_or(at);
    match (now - at).max(0) {
        s @ 0..=59 => if s < 10 { "just now".into() } else { format!("{s} s ago") },
        s @ 60..=3599 => format!("{} min ago", s / 60),
        s @ 3600..=86_399 => format!("{} h ago", s / 3600),
        s @ 86_400..=2_591_999 => format!("{} days ago", s / 86_400),
        _ => t.split('T').next().unwrap_or(t).to_owned(),
    }
}

/// "2026-10-03 14:05 UTC"
pub fn pretty_time(t: &str) -> String {
    match t.trim().trim_end_matches('Z').split_once('T') {
        Some((d, time)) => format!("{d} {} UTC", time.get(..5).unwrap_or(time)),
        None => t.to_owned(),
    }
}

// Howard Hinnant's days <-> civil date conversions.
fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_round_trips() {
        assert_eq!(parse_time("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_time("2000-03-01T00:00:00Z"), Some(951_868_800));
        let t = now();
        let secs = parse_time(&t).unwrap();
        let (y, m, d) = civil(secs.div_euclid(86_400));
        assert!(t.starts_with(&format!("{y:04}-{m:02}-{d:02}T")));
    }

    #[test]
    fn slugs() {
        assert_eq!(slug("Results table sorts wrong!"), "results-table-sorts-wrong");
        assert_eq!(slug("¿¿"), "issue");
    }

    #[test]
    fn create_scan_and_change_status() {
        let root = std::env::temp_dir().join(format!("battlesim-issues-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let note = root.with_extension("txt");
        std::fs::write(&note, "hello").unwrap();
        let draft = |title: &str| Draft {
            title: title.into(),
            description: "It broke".into(),
            screenshot: Some(egui::ColorImage::new([4, 3], vec![egui::Color32::RED; 12])),
            attachments: vec![note.clone()],
            generated: vec![("strategy.strat".into(), "use tackle".into())],
            context: [("screen".to_owned(), "Results".to_owned())].into(),
        };
        let a = create(&root, draft("First bug")).unwrap();
        let b = create(&root, draft("First bug")).unwrap();
        assert_eq!((a.file.id, b.file.id), (1, 2));
        assert_eq!(a.key(), "0001-first-bug");
        assert!(a.dir.join("screenshot.png").is_file());
        assert_eq!(a.file.attachments.len(), 2);

        // Fields written by something else survive a status change.
        let mut raw: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(a.dir.join("issue.json")).unwrap()).unwrap();
        raw["labels"] = serde_json::json!(["ui"]);
        std::fs::write(a.dir.join("issue.json"), raw.to_string()).unwrap();
        set_status(&a.dir, Status::Resolved, "works now").unwrap();

        let (all, errors) = scan(&root);
        assert!(errors.is_empty());
        assert_eq!(all.iter().map(|i| i.file.id).collect::<Vec<_>>(), [2, 1]);
        let a = &all[1];
        assert_eq!(a.file.status, Status::Resolved);
        assert_eq!(a.file.history.last().unwrap().note, "works now");
        assert_eq!(a.file.extra["labels"], serde_json::json!(["ui"]));
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_file(&note);
    }
}
