//! The Updates screen and the updater's questions (`updater.rs`, docs/updates.md), as the unified
//! frontend has them: the version you have and a check, the download, whether to be asked about
//! new versions (and which ones were skipped or put off), the rollback, and every release on
//! GitHub to install, newer or older.

use crate::theme;
use crate::updater::{self, Ask, Job, Updater};
use egui::RichText;
use std::cmp::Ordering;

pub enum Action {
    None,
    /// The new version is starting: close this window.
    Close,
    /// Show the Updates screen (after "Update now").
    Show,
}

/// "38.2 MB"
pub fn bytes(n: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    if n < 1024 * 1024 {
        format!("{} KB", (n / 1024).max(1))
    } else if (n as f64) < 1024.0 * MB {
        let mb = n as f64 / MB;
        if mb < 10.0 { format!("{mb:.1} MB") } else { format!("{mb:.0} MB") }
    } else {
        format!("{:.2} GB", n as f64 / (1024.0 * MB))
    }
}

/// The release notes as shown: the commit message without its Co-Authored-By lines.
fn notes(text: &str) -> String {
    text.lines().filter(|l| !l.trim_start().to_ascii_lowercase().starts_with("co-authored-by:")).collect::<Vec<_>>().join("\n").trim().to_owned()
}

/// The release's summary line without its version: "faster splits" from "v3.3.0 faster splits".
fn summary(text: &str) -> String {
    let first = text.lines().next().unwrap_or("");
    let mut removed = false;
    let words: Vec<&str> = first
        .split_whitespace()
        .filter(|w| {
            let version = !removed && w.starts_with('v') && updater::parse_version(w.trim_end_matches(|c: char| !c.is_ascii_digit())).is_some();
            removed |= version;
            !version
        })
        .collect();
    words.join(" ").trim_start_matches(['-', ':', '–']).trim().to_owned()
}

fn open_page(url: &str) {
    if url.starts_with("https://github.com/") {
        #[cfg(windows)]
        let _ = std::process::Command::new("explorer").arg(url).spawn();
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("open").arg(url).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
    ui.add_space(10.0);
}

fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).color(theme::MUTED).size(12.5)
}

/// What a restart costs while a run or the queue is going.
fn busy_line(ui: &mut egui::Ui, busy: bool) {
    if busy {
        ui.label(RichText::new("A run is going: restarting stops it.").color(theme::WARN).size(12.5));
    }
}

fn restart(up: &Updater) -> Action {
    match up.restart_and_install() {
        Ok(()) => Action::Close,
        Err(e) => {
            up.set_ask(Some(Ask::Failed(e)));
            Action::None
        }
    }
}

fn rollback(up: &Updater) -> Action {
    match up.rollback() {
        Ok(()) => Action::Close,
        Err(e) => {
            up.set_ask(Some(Ask::Failed(e)));
            Action::None
        }
    }
}

/// The Updates screen. `busy`: a run or the queue is going, which a restart stops.
pub fn screen(ui: &mut egui::Ui, up: &Updater, busy: bool) -> Action {
    let s = up.snapshot();
    let mut action = Action::None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.set_max_width(820.0);
        let about = match &s.last_checked {
            Some(t) => format!("You have version {}. Last checked {}.", s.current, crate::issues::ago(t)),
            None => format!("You have version {}.", s.current),
        };
        theme::title(ui, "Updates", &about);
        if !s.enabled {
            card(ui, |ui| {
                ui.label(s.disabled_reason.as_deref().unwrap_or("Updates are off."));
            });
            return;
        }
        if ui.add_enabled(!s.checking, theme::ghost(if s.checking { "Checking…" } else { "Check for updates" })).clicked() {
            up.check(false);
        }
        ui.add_space(10.0);
        if let Some(v) = &s.just_installed {
            card(ui, |ui| {
                ui.label(RichText::new(format!("Version {v} is installed.")).color(theme::GOOD));
            });
        }
        if let Some(e) = &s.error {
            card(ui, |ui| {
                ui.label(RichText::new(e).color(theme::BAD));
            });
        }

        let downloading = matches!(s.job, Some(Job::Downloading { .. }));
        match &s.job {
            Some(Job::Downloading { version, received, total }) => card(ui, |ui| {
                ui.label(format!("Downloading version {version}: {} of {}", bytes(*received), bytes(*total)));
                ui.add_space(4.0);
                let frac = if *total > 0 { *received as f32 / *total as f32 } else { 0.0 };
                theme::progress(ui, ui.available_width().min(520.0), frac, theme::accent());
                ui.add_space(6.0);
                if ui.add(theme::danger("Stop")).clicked() {
                    up.stop();
                }
            }),
            Some(Job::Ready { version }) => card(ui, |ui| {
                ui.label(format!("Version {version} is downloaded. Battle Simulator closes and opens again to install it, which takes a few seconds."));
                busy_line(ui, busy);
                ui.add_space(6.0);
                if ui.add(theme::action("Restart and install")).clicked() {
                    action = restart(up);
                }
            }),
            None => {
                if let Some(v) = &s.available {
                    let skipped = s.prefs.skipped.as_deref().is_some_and(|k| updater::compare_versions(v, k) != Ordering::Greater);
                    card(ui, |ui| {
                        ui.label(RichText::new(format!("Version {v} is available.")).font(theme::bold(15.0)));
                        if let Some(r) = s.release(v) {
                            let line = summary(&r.notes);
                            if !line.is_empty() {
                                ui.label(muted(line));
                            }
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui.add(theme::action(&format!("Update to {v}"))).clicked() {
                                up.install(v);
                            }
                            if !skipped && ui.add(theme::ghost("Skip this version")).clicked() {
                                up.set_prefs(|p| p.skipped = Some(v.clone()));
                            }
                        });
                        if skipped {
                            ui.label(muted("You skipped this version, so you won't be asked about it. You will be asked about the next one."));
                        }
                    });
                } else if s.last_checked.is_some() && s.error.is_none() {
                    card(ui, |ui| {
                        ui.label("You have the newest version.");
                    });
                }
            }
        }

        card(ui, |ui| {
            theme::caption(ui, "Update questions");
            let mut asking = !s.prefs.silenced;
            if ui.checkbox(&mut asking, "Ask me when a new version comes out").changed() {
                up.set_prefs(|p| p.silenced = !asking);
            }
            ui.label(muted(if s.prefs.silenced {
                "Off: Battle Simulator never checks or asks on its own, and you stay on the version you have. You can still check and install any version here."
            } else {
                "When Battle Simulator starts, it looks for a new version and asks before downloading anything. Nothing is ever installed without you saying so."
            }));
            if let Some(k) = &s.prefs.skipped {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Skipped: version {k} and older.")).size(12.5));
                    if ui.link(RichText::new("Stop skipping").size(12.5)).clicked() {
                        up.set_prefs(|p| p.skipped = None);
                    }
                });
            }
            if s.prefs.remind_after.is_some_and(|t| updater::unix_now() < t) {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Reminding you tomorrow.").size(12.5));
                    if ui.link(RichText::new("Clear").size(12.5)).clicked() {
                        up.set_prefs(|p| p.remind_after = None);
                    }
                });
            }
        });

        card(ui, |ui| {
            theme::caption(ui, "Roll back");
            match &s.previous {
                Some(p) => {
                    ui.label(format!(
                        "The version you had before, {p}, is kept on this computer. Rolling back puts it back without downloading anything, and you can return to {} the same way.",
                        s.current
                    ));
                    ui.add_space(6.0);
                    if ui.add_enabled(!downloading, theme::ghost(&format!("Roll back to {p}"))).clicked() {
                        up.set_ask(Some(Ask::Rollback(p.clone())));
                    }
                    ui.label(muted(format!(
                        "If an update stops Battle Simulator from starting at all, run \"{}\" in the {} folder next to the program.",
                        updater::ROLLBACK_CMD,
                        updater::UPDATES
                    )));
                }
                None => {
                    ui.label(muted("There is no previous version on this computer yet. One is kept after the next update."));
                }
            }
        });

        card(ui, |ui| {
            theme::caption(ui, "All versions");
            ui.label(muted("Any version published on GitHub can be installed, newer or older."));
            ui.add_space(4.0);
            if s.releases.is_empty() {
                ui.label(muted(if s.checking { "Loading the list…" } else { "No versions found yet." }));
            }
            for (i, r) in s.releases.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&r.version).font(theme::bold(15.0)));
                    if r.version == s.current {
                        theme::pill(ui, "Installed", theme::GOOD, theme::GOOD_BG);
                    } else if s.previous.as_deref() == Some(r.version.as_str()) {
                        theme::pill(ui, "Previous", theme::TEXT2, theme::RAISED);
                    }
                    if i == 0 {
                        let a = theme::accent();
                        theme::pill(ui, "Newest", theme::ink_on(a), a);
                    }
                    if !r.published.is_empty() {
                        ui.label(RichText::new(crate::issues::ago(&r.published)).size(12.0).color(theme::FAINT)).on_hover_text(crate::issues::pretty_time(&r.published));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if r.page.starts_with("https://github.com/") && ui.add(theme::ghost("GitHub").small()).on_hover_text(&r.page).clicked() {
                            open_page(&r.page);
                        }
                        if r.version != s.current {
                            let size = r.download_size();
                            let tip = if size > 0 { format!("Download {} and install version {}", bytes(size), r.version) } else { format!("Install version {}", r.version) };
                            if ui.add_enabled(s.job.is_none(), theme::ghost("Install").small()).on_hover_text(tip).clicked() {
                                up.set_ask(Some(Ask::Install(r.clone())));
                            }
                        }
                    });
                });
                let line = summary(&r.notes);
                if !line.is_empty() {
                    ui.label(muted(line));
                }
                let text = notes(&r.notes);
                if text.lines().count() > 1 {
                    egui::CollapsingHeader::new(RichText::new("Notes").size(12.0).color(theme::MUTED)).id_salt(("release-notes", &r.version)).show(ui, |ui| {
                        ui.label(RichText::new(text).size(12.5).color(theme::TEXT2));
                    });
                }
                if i + 1 < s.releases.len() {
                    ui.separator();
                }
            }
        });
    });
    action
}

/// The updater's questions, over any screen: the start-up question, after "Never ask me", the
/// download ready, installing a picked version, rolling back, and a failed install.
pub fn dialogs(ctx: &egui::Context, up: &Updater, busy: bool) -> Action {
    let Some(ask) = up.ask() else { return Action::None };
    let frame = theme::modal_frame().inner_margin(egui::Margin::same(20));
    let heading = |ui: &mut egui::Ui, text: &str| {
        ui.label(RichText::new(text).font(theme::bold(18.0)));
        ui.add_space(6.0);
    };
    let mut action = Action::None;
    // The button picked, or None; closing (Esc, a click outside) picks `closing`.
    let show = |id: &str, width: f32, add: &mut dyn FnMut(&mut egui::Ui) -> Option<usize>, closing: usize| -> Option<usize> {
        let m = egui::Modal::new(egui::Id::new(("updates", id))).frame(frame).show(ctx, |ui| {
            ui.set_width(width);
            add(ui)
        });
        theme::dialog_top_line(ctx, m.response.layer_id, m.response.rect);
        m.inner.or(m.should_close().then_some(closing))
    };
    let buttons = |ui: &mut egui::Ui, labels: &[&str]| -> Option<usize> {
        let mut picked = None;
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            for (i, label) in labels.iter().enumerate() {
                let b = if i == 0 { theme::action(label) } else { theme::ghost(label) };
                if ui.add(b).clicked() {
                    picked = Some(i);
                }
            }
        });
        picked
    };
    match ask {
        Ask::Available(r) => {
            let text = notes(&r.notes);
            let text = if text.chars().count() > 600 { format!("{}…", text.chars().take(600).collect::<String>()) } else { text };
            let size = r.download_size();
            let picked = show(
                "available",
                620.0,
                &mut |ui| {
                    heading(ui, "Update available");
                    ui.label(format!("Version {} of Battle Simulator is available.", r.version));
                    ui.label(muted(if size > 0 { format!("You have {}. The update downloads {}.", updater::VERSION, bytes(size)) } else { format!("You have {}.", updater::VERSION) }));
                    if !text.is_empty() {
                        ui.add_space(8.0);
                        theme::well().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| ui.label(RichText::new(&text).size(12.5).color(theme::TEXT2)));
                        });
                    }
                    buttons(ui, &["Update now", "Remind me tomorrow", "Skip this version", "Never ask me"])
                },
                1,
            );
            match picked {
                Some(0) => {
                    up.set_ask(None);
                    up.install(&r.version);
                    action = Action::Show;
                }
                Some(1) => {
                    up.set_prefs(|p| p.remind_after = Some(updater::next_local_midnight(updater::unix_now())));
                    up.set_ask(None);
                }
                Some(2) => {
                    up.set_prefs(|p| {
                        p.skipped = Some(r.version.clone());
                        p.remind_after = None;
                    });
                    up.set_ask(None);
                }
                Some(3) => {
                    up.set_prefs(|p| p.silenced = true);
                    up.set_ask(Some(Ask::Silenced));
                }
                _ => {}
            }
        }
        Ask::Silenced => {
            let picked = show(
                "silenced",
                480.0,
                &mut |ui| {
                    heading(ui, "Update questions turned off");
                    ui.label("Battle Simulator won't ask about new versions again.");
                    ui.label(muted(format!(
                        "You stay on version {}. To check or update yourself, or to turn the questions back on, open Updates on the left, under Report.",
                        updater::VERSION
                    )));
                    buttons(ui, &["OK"])
                },
                0,
            );
            if picked.is_some() {
                up.set_ask(None);
            }
        }
        Ask::Ready(version) => {
            let picked = show(
                "ready",
                520.0,
                &mut |ui| {
                    heading(ui, "Update ready");
                    ui.label(format!("Version {version} is ready to install."));
                    ui.label(muted("Battle Simulator closes and opens again in a few seconds. Your tests, results and settings stay as they are."));
                    busy_line(ui, busy);
                    buttons(ui, &["Restart now", "Later"])
                },
                1,
            );
            match picked {
                Some(0) => {
                    up.set_ask(None);
                    action = restart(up);
                }
                Some(_) => up.set_ask(None),
                None => {}
            }
        }
        Ask::Install(r) => {
            let older = updater::compare_versions(&r.version, updater::VERSION) == Ordering::Less;
            let size = r.download_size();
            let picked = show(
                "install",
                520.0,
                &mut |ui| {
                    heading(ui, if older { "Install an older version" } else { "Install update" });
                    ui.label(format!("Install version {}?", r.version));
                    let download = if size > 0 { format!("This downloads {}, then", bytes(size)) } else { "Once it has downloaded,".to_owned() };
                    ui.label(muted(format!(
                        "You have {}. {download} Battle Simulator closes and opens again.{}",
                        updater::VERSION,
                        if older { " Your settings stay; an older version may not know settings added later." } else { "" }
                    )));
                    buttons(ui, &["Install", "Cancel"])
                },
                1,
            );
            match picked {
                Some(0) => {
                    up.set_ask(None);
                    up.install(&r.version);
                }
                Some(_) => up.set_ask(None),
                None => {}
            }
        }
        Ask::Rollback(version) => {
            let picked = show(
                "rollback",
                520.0,
                &mut |ui| {
                    heading(ui, "Roll back");
                    ui.label(format!("Roll back to version {version}?"));
                    ui.label(muted(format!(
                        "Battle Simulator closes and opens again with {version}. Nothing is downloaded, and you can come back to {} the same way.",
                        updater::VERSION
                    )));
                    busy_line(ui, busy);
                    buttons(ui, &["Roll back", "Cancel"])
                },
                1,
            );
            match picked {
                Some(0) => {
                    up.set_ask(None);
                    action = rollback(up);
                }
                Some(_) => up.set_ask(None),
                None => {}
            }
        }
        Ask::Failed(why) => {
            let picked = show(
                "failed",
                520.0,
                &mut |ui| {
                    ui.label(RichText::new("The update could not be installed").font(theme::bold(18.0)).color(theme::BAD));
                    ui.add_space(6.0);
                    ui.label(format!("You still have version {}.", updater::VERSION));
                    ui.label(muted(why.clone()));
                    buttons(ui, &["OK"])
                },
                0,
            );
            if picked.is_some() {
                up.set_ask(None);
            }
        }
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_and_notes_read_plainly() {
        assert_eq!(bytes(200), "1 KB");
        assert_eq!(bytes(5 * 1024 * 1024 + 300_000), "5.3 MB");
        assert_eq!(bytes(52 * 1024 * 1024), "52 MB");
        assert_eq!(summary("v0.3.0 faster splits\n\nmore"), "faster splits");
        assert_eq!(summary("v0.3.0 - fixes for the queue"), "fixes for the queue");
        assert_eq!(summary("v0.3.0"), "");
        assert_eq!(summary("v0.3.0: fixes the 0.2.0 crash"), "fixes the 0.2.0 crash");
        assert_eq!(notes("v0.3.0 x\n\nbody\n\nCo-Authored-By: Someone <a@b>\n"), "v0.3.0 x\n\nbody");
    }

    /// The screen in each of its states, and every question, draw for a frame without a window.
    #[test]
    fn the_screen_and_its_questions_draw() {
        crate::prefs::use_temp_dir();
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut assets = std::collections::BTreeMap::new();
        assets.insert("battlesim-9.0.0-win.zip".to_owned(), updater::Asset { url: "http://x/z".into(), size: 52 << 20 });
        let release = updater::Release {
            version: "9.0.0".into(),
            name: "v9.0.0".into(),
            notes: "v9.0.0 a test release\n\nwith notes".into(),
            published: "2026-11-17T22:42:39Z".into(),
            page: "https://github.com/x/y".into(),
            assets,
        };
        let older = updater::Release { version: updater::VERSION.into(), ..release.clone() };
        let on = updater::State {
            enabled: true,
            current: updater::VERSION.into(),
            previous: Some("0.1.0".into()),
            available: Some("9.0.0".into()),
            prefs: updater::Prefs { skipped: Some("9.0.0".into()), remind_after: Some(i64::MAX), ..Default::default() },
            last_checked: Some("2026-11-17T22:50:00Z".into()),
            releases: vec![release.clone(), older],
            error: Some("Could not check for updates: offline".into()),
            just_installed: Some(updater::VERSION.into()),
            ..Default::default()
        };
        let jobs = [None, Some(Job::Downloading { version: "9.0.0".into(), received: 10 << 20, total: 52 << 20 }), Some(Job::Ready { version: "9.0.0".into() })];
        let mut updaters = vec![Updater::off("Updates are off in tests.")];
        updaters.extend(jobs.into_iter().map(|job| Updater::with_state(updater::State { job, ..on.clone() })));
        let asks = [None, Some(Ask::Available(release.clone())), Some(Ask::Silenced), Some(Ask::Ready("9.0.0".into())), Some(Ask::Install(release)), Some(Ask::Rollback("0.1.0".into())), Some(Ask::Failed("why".into()))];
        for up in &updaters {
            for ask in &asks {
                up.set_ask(ask.clone());
                let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0))), ..Default::default() };
                let _ = ctx.run(input, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let _ = screen(ui, up, true);
                    });
                    let _ = dialogs(ctx, up, true);
                });
            }
        }
    }
}
