//! XP router routes in the app (`route`): open one on 1 Load (after a replay, whose battles give
//! the save states); on 2 Configure, the route's battle for the loaded one, and **Set from route**
//! puts your Pokémon as the route has it there and a strategy from the route's plan into a
//! "Route" variant; on 4 Test, **Test route** runs every battle of the replay that is in the route
//! (or only the major ones) with your Pokémon as the route has it, each with its current strategy.

use crate::theme::Bold;
use super::{App, PathBuf, Screen};
use crate::compare::{self, CompareJob, Kind, Until};
use crate::form::display_name;
use crate::library;
use crate::mon_edit;
use crate::prefs;
use crate::theme;
use crate::variants::{self, Comparison};
use route::apply::Fit;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

/// A route being read on a thread.
pub(super) struct RouteLoading {
    path: PathBuf,
    handle: JoinHandle<anyhow::Result<route::Route>>,
}

/// The last route test, kept between launches (`route-test.json`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct RouteTest {
    pub route: String,
    pub replay: String,
    pub major_only: bool,
    /// For each battle (by route index): the strategy it ran ("variant X", "from the route").
    pub sources: Vec<(u64, String)>,
    pub comparison: Comparison,
}

fn test_file() -> Option<PathBuf> {
    Some(prefs::dir()?.join("route-test.json"))
}

pub(super) fn load_last_test() -> Option<RouteTest> {
    serde_json::from_slice(&std::fs::read(test_file()?).ok()?).ok()
}

fn save_last_test(t: &RouteTest) {
    if let (Some(path), Ok(bytes)) = (test_file(), serde_json::to_vec_pretty(t)) {
        let _ = std::fs::write(path, bytes);
    }
}

/// The replay's battles matched to the route's, kept until either changes (`matched_battles`):
/// the key (which route, how many battles and states), and the matches.
pub(super) type MatchCache = std::cell::RefCell<Option<(String, Vec<Matched>)>>;

/// One battle of the replay in the route: the replay's battle, its state, and the route's battle.
#[derive(Clone)]
pub(super) struct Matched {
    replay: sim::from_replay::ReplayBattle,
    state: PathBuf,
    route: usize,
    fit: Fit,
}

enum Act {
    Open,
    Close,
    SetAll,
    SetMon,
    Test(bool),
    Stop,
    OpenResult(PathBuf),
    Graphic,
}

impl App {
    // ---------------------------------------------------------------------------------------------
    // Loading

    pub(super) fn open_route_dialog(&mut self) {
        let mut d = rfd::FileDialog::new().add_filter("XP router route", &["json"]);
        let dir = self.route.as_ref().and_then(|r| r.path.parent().map(PathBuf::from)).or_else(route::saved_routes_dir);
        if let Some(dir) = dir {
            d = d.set_directory(dir);
        }
        if let Some(p) = d.pick_file() {
            self.open_route(p);
        }
    }

    /// Read a route on a thread (`poll_route` picks it up).
    pub(super) fn open_route(&mut self, path: PathBuf) {
        let p = path.clone();
        let handle = std::thread::spawn(move || route::load(&p));
        self.route_loading = Some(RouteLoading { path, handle });
        self.route_error = None;
    }

    pub(super) fn poll_route(&mut self, ctx: &egui::Context) {
        let Some(l) = &self.route_loading else { return };
        if !l.handle.is_finished() {
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }
        let l = self.route_loading.take().unwrap();
        match l.handle.join().unwrap_or_else(|_| Err(anyhow::anyhow!("reading the route crashed"))) {
            Ok(r) => {
                self.say(format!("Route \"{}\": {} trainer battles ({})", r.name, r.battles.len(), r.version));
                self.prefs.route = l.path.display().to_string();
                self.prefs.save();
                self.route = Some(Arc::new(r));
                self.route_error = None;
            }
            Err(e) => {
                self.route_error = Some(format!("{e:#}"));
                self.say(format!("Could not read the route: {e:#}"));
            }
        }
    }

    // ---------------------------------------------------------------------------------------------
    // Which of the route's battles

    /// The replay's battles that are in the route, in the order they were fought, with their states
    /// (only those already made).
    fn matched_battles(&self) -> Vec<Matched> {
        let (Some(route), Some(replay)) = (&self.route, &self.replay) else { return Vec::new() };
        let (dir, battles) = replay.battles();
        let made = battles.iter().filter(|b| b.file.is_some()).count();
        let key = format!("{:p} {} {} {made}", Arc::as_ptr(route), replay.path.display(), battles.len());
        if let Some((k, m)) = &*self.route_matches.borrow()
            && *k == key
        {
            return m.clone();
        }
        let parties: Vec<Vec<(String, u8)>> = battles.iter().map(|b| route::apply::parse_party(&b.party)).collect();
        let found = route::apply::match_in_order(route, &parties);
        let matched = battles
            .into_iter()
            .zip(found)
            .filter_map(|(b, m)| {
                let (i, fit) = m?;
                let state = dir.as_ref()?.join(b.file.as_ref()?);
                Some(Matched { replay: b, state, route: i, fit })
            })
            .collect::<Vec<_>>();
        *self.route_matches.borrow_mut() = Some((key, matched.clone()));
        matched
    }

    /// The route's battle for the loaded one: through the replay when the state is one of its
    /// battles (so a rematch with the same party finds its own), else by the trainer's party.
    fn current_route_battle(&self) -> Option<(usize, Fit)> {
        let route = self.route.as_ref()?;
        let state = PathBuf::from(self.state.trim());
        if let Some(m) = self.matched_battles().into_iter().find(|m| m.state == state) {
            return Some((m.route, m.fit));
        }
        let (game, p) = (self.game.as_ref()?, self.prepared.as_ref()?);
        route::apply::find_battle(route, game, &p.info)
    }

    // ---------------------------------------------------------------------------------------------
    // Set from route

    /// Your Pokémon as the route has it in this battle and, with `strategy`, a strategy from the
    /// route's plan: both into the variant "Route" (made if there is none), so the others stay.
    fn set_from_route(&mut self, strategy: bool) {
        let (Some(game), Some(p), Some(route)) = (self.game.clone(), self.prepared.clone(), self.route.clone()) else { return };
        let Some((i, _)) = self.current_route_battle() else {
            self.say("This battle is not in the route");
            return;
        };
        let Some(lead) = p.lead.clone() else {
            self.say("This game's Pokémon cannot be changed");
            return;
        };
        let battle = &route.battles[i];
        let (cfg, mut notes) = match route::apply::mon_config(&game, &lead, &battle.mon) {
            Ok(x) => x,
            Err(e) => {
                self.say(format!("Could not set your Pokémon from the route: {e:#}"));
                return;
            }
        };
        let text = strategy.then(|| {
            let (body, more) = route::apply::strategy_text(&game, &p.info, battle, cfg.moves);
            notes.extend(more);
            format!("{}\n{body}", self.header_line().unwrap_or_default())
        });
        self.flush_variants();
        // Into the "Route" variant: switch to it first, so the variant being edited keeps its own.
        let state = self.state.trim().to_owned();
        let existing = self.variants.as_ref().filter(|s| s.state == state).and_then(|s| s.variants.iter().find(|v| v.name == "Route")).map(|v| v.id);
        if strategy && let Some(id) = existing {
            if let Some(set) = &mut self.variants {
                set.active = Some(id);
            }
            self.detached = false;
        }
        if let Some(t) = text {
            self.text = t;
            self.strategy_path = None;
            self.strategy_mtime = None;
            self.disk_conflict = false;
            self.put_aside = None;
            self.dirty = true;
        }
        // The party members left out stay out.
        let benched = self.mon.as_ref().map(|m| m.benched.clone()).unwrap_or_default();
        self.mon = Some(sim::edit::MonConfig { benched, ..cfg }).filter(|c| *c != lead);
        mon_edit::save_for(&state, self.mon.as_ref());
        if strategy && existing.is_none() {
            self.add_variant_from_editor(Some("Route"));
        }
        self.revalidate();
        self.load_setup();
        let what = if strategy { "Your Pokémon and the strategy" } else { "Your Pokémon" };
        let mut msg = format!("{what} set from the route's battle {} ({})", i + 1, battle.trainer);
        if !notes.is_empty() {
            msg += &format!("; {}", notes.join("; "));
        }
        self.say(msg);
    }

    // ---------------------------------------------------------------------------------------------
    // Cards

    /// 1 Load, under the replay: the route, or a button to open one.
    pub(super) fn route_load_section(&mut self, ui: &mut egui::Ui) {
        let mut acts = Vec::new();
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Route").bold().size(13.0));
            if self.route_loading.is_some() {
                ui.spinner();
            } else if self.route.is_some() {
                theme::pill(ui, "loaded", theme::GOOD, theme::GOOD_BG);
            }
        });
        match &self.route {
            Some(r) => {
                let s = r.path.display().to_string();
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(egui::RichText::new(prefs::file_name(&s)).monospace().size(12.5).color(theme::TEXT2)).truncate()).on_hover_text(&s);
                    if ui.add(theme::ghost("×").small()).on_hover_text("Close the route").clicked() {
                        acts.push(Act::Close);
                    }
                });
                ui.label(egui::RichText::new(format!("{} · {} trainer battles", r.version, r.battles.len())).size(12.0).color(theme::FAINT));
            }
            None => {
                ui.label(
                    egui::RichText::new("An XP router route sets your Pokémon (and a plan) for each battle as the route has it, and tests the whole route on 4 Test.")
                        .size(12.5)
                        .color(theme::MUTED),
                );
            }
        }
        if let Some(e) = &self.route_error {
            ui.label(egui::RichText::new(e).size(12.0).color(theme::BAD));
        }
        let b = ui.add(theme::ghost(if self.route.is_some() { "Open another route…" } else { "Open route…" }).width(ui.available_width()));
        let b = b.on_hover_text(format!(
            "A route file from the XP router{}",
            route::saved_routes_dir().map(|d| format!(" ({})", d.display())).unwrap_or_default()
        ));
        if b.clicked() {
            acts.push(Act::Open);
        }
        self.do_route_acts(acts);
    }

    /// 2 Configure, above your Pokémon: the route's battle for this one and Set from route.
    pub(super) fn route_card(&mut self, ui: &mut egui::Ui) {
        let Some(route) = self.route.clone() else { return };
        let (Some(game), Some(p)) = (self.game.clone(), self.prepared.clone()) else { return };
        let mut acts = Vec::new();
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Route").bold().size(13.0));
                ui.add(egui::Label::new(egui::RichText::new(&route.name).monospace().size(12.5).color(theme::TEXT2)).truncate()).on_hover_text(route.path.display().to_string());
            });
            let Some((i, fit)) = self.current_route_battle() else {
                ui.label(egui::RichText::new("This battle is not in the route (no battle against this party).").color(theme::FAINT));
                return;
            };
            let b = &route.battles[i];
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(format!("Battle {} of {}:", i + 1, route.battles.len())).color(theme::MUTED));
                ui.label(egui::RichText::new(b.label()).bold());
                if fit == Fit::Species {
                    theme::pill(ui, "other levels", theme::WARN, theme::WARN_BG).on_hover_text("The route has this trainer's Pokémon at other levels (another build?)");
                }
                if b.disabled {
                    theme::pill(ui, "off in the route", theme::WARN, theme::WARN_BG);
                }
            });
            let m = &b.mon;
            let moves: Vec<String> = m.moves.iter().filter(|x| !x.is_empty()).cloned().collect();
            let item = m.held_item.as_ref().map(|i| format!(" @ {i}")).unwrap_or_default();
            ui.label(egui::RichText::new(format!("{} L{} · {} exp{item} · {}", m.species, m.level, library::group(m.exp as u64), moves.join(", "))).size(12.5).color(theme::TEXT2));
            if b.has_plan() {
                let mut parts = Vec::new();
                if !b.setup_before.is_empty() {
                    parts.push(format!("before: {}", b.setup_before.join(", ")));
                }
                for (slot, plan) in b.plan.iter().enumerate() {
                    let name = b.party.get(slot).map(|(s, _)| s.clone()).unwrap_or_default();
                    let mut bits: Vec<String> = plan.setup.iter().map(|(m, n)| if *n > 1 { format!("{m} x{n}") } else { m.clone() }).collect();
                    bits.extend(plan.highlights.iter().map(|(m, n)| format!("{n}. {m}")));
                    if !bits.is_empty() {
                        parts.push(format!("{name}: {}", bits.join(", ")));
                    }
                }
                ui.label(egui::RichText::new(format!("Plan: {}", parts.join(" · "))).size(12.0).color(theme::MUTED))
                    .on_hover_text("Setup moves (how many times against each Pokémon) and highlighted moves (in their order), as the route has them");
            } else {
                ui.label(egui::RichText::new("No setup or highlighted moves in the route for this battle: the strategy uses the best attack each turn.").size(12.0).color(theme::FAINT));
            }
            let species_ok = p.lead.as_ref().is_some_and(|l| route::apply::mon_config(&game, l, &b.mon).is_ok());
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let why = (!species_ok).then(|| format!("the route has {} here, this battle's Pokémon is {}", m.species, display_name(&p.info.me.species_name)));
                let busy = self.loading.is_some() || self.job.is_some();
                let set = ui.add_enabled(why.is_none() && !busy, theme::action("Set from route"));
                let set = match &why {
                    Some(w) => set.on_disabled_hover_text(w),
                    None => set.on_hover_text(
                        "Your Pokémon as the route has it here (level, experience, moves, DVs/IVs, stat experience/EVs, item) and a strategy from the route's plan: setup moves, highlighted moves in order, then the best attack each turn. Goes into the variant \"Route\"; the others are kept.",
                    ),
                };
                if set.clicked() {
                    acts.push(Act::SetAll);
                }
                let mon = ui.add_enabled(why.is_none() && !busy, theme::ghost("Pokémon only"));
                if mon.on_hover_text("Only your Pokémon as the route has it, in the variant being edited (its strategy stays)").clicked() {
                    acts.push(Act::SetMon);
                }
            });
        });
        self.do_route_acts(acts);
    }

    /// Why the route cannot be tested now, if it cannot.
    fn route_not_ready(&self) -> Option<&'static str> {
        if let Some(c) = &self.compare {
            return Some(if c.kind == Kind::Route { "the route is being tested" } else { "a comparison is running" });
        }
        if self.job.is_some() {
            Some("a run is in progress")
        } else if self.queue_running || self.queue_job.is_some() {
            Some("the queue is running (Queue)")
        } else if self.route.is_none() {
            Some("open a route first (1 Load)")
        } else if self.replay.is_none() {
            Some("load the replay of the run first (1 Load): its battles give the save states")
        } else {
            None
        }
    }

    /// 4 Test: every battle of the replay that is in the route, or only the major ones.
    pub(super) fn route_test_card(&mut self, ui: &mut egui::Ui) {
        let mut acts = Vec::new();
        let why = self.route_not_ready();
        let matched = self.matched_battles();
        // Each route battle once (a battle fought again is the same one): its last attempt.
        let mut unique: Vec<&Matched> = Vec::new();
        for m in &matched {
            match unique.iter_mut().find(|u| u.route == m.route) {
                Some(u) => *u = m,
                None => unique.push(m),
            }
        }
        let all = unique.len();
        let major = unique.iter().filter(|m| m.replay.major.is_some()).count();
        let making = self.replay.as_ref().is_some_and(|r| r.busy());
        let live = self.compare.as_ref().filter(|c| c.kind == Kind::Route).map(|c| (c.live.lock().unwrap().clone(), c.started.elapsed(), c.stopped()));
        let mut runs = self.prefs.route_runs;
        theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Test route").bold().size(13.0));
                ui.label(
                    egui::RichText::new("every battle of the replay that is in the route, with your Pokémon as the route has it there, each with its current strategy")
                        .size(12.0)
                        .color(theme::FAINT),
                );
            });
            match (&self.route, &self.replay) {
                (None, _) => {
                    ui.label(egui::RichText::new("Open a route on 1 Load (after the replay of the run).").color(theme::FAINT));
                }
                (Some(_), None) => {
                    ui.label(egui::RichText::new("Load the replay of the run on 1 Load: its battles give the save states.").color(theme::FAINT));
                }
                (Some(r), Some(_)) => {
                    let mut line = format!("{all} of the route's {} battles are in the replay ({major} major)", r.battles.len());
                    if making {
                        line += "; still making the replay's states, more to come";
                    }
                    ui.label(egui::RichText::new(line).size(12.5).color(theme::MUTED));
                }
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::caption(ui, "Battles");
                ui.add_enabled(live.is_none(), egui::DragValue::new(&mut runs).range(10..=1_000_000).speed(10));
                ui.label("for each");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if live.is_some() {
                        if ui.add(theme::danger("■  Stop").big()).on_hover_text("Esc · the battles so far are kept").clicked() {
                            acts.push(Act::Stop);
                        }
                        return;
                    }
                    for (major_only, n, label) in [(true, major, "Test major battles"), (false, all, "Test all battles")] {
                        let b = ui.add_enabled(why.is_none() && n > 0, if major_only { theme::ghost(&format!("{label} ({n})")).big() } else { theme::run(&format!("▶  {label} ({n})")) });
                        let b = match why {
                            Some(w) => b.on_disabled_hover_text(w),
                            None if n == 0 => b.on_disabled_hover_text("none of the replay's battles are in the route"),
                            None => b.on_hover_text(format!(
                                "{} battles in all; the RNG, seed, threads and turbo from the run settings above{}",
                                library::group(n as u64 * runs.max(1)),
                                if major_only { "; rivals, gym leaders, the Elite Four, champions, bosses and admins" } else { "" }
                            )),
                        };
                        if b.clicked() {
                            acts.push(Act::Test(major_only));
                        }
                    }
                });
            });
            ui.label(
                egui::RichText::new(
                    "Each battle runs its current variant's strategy (a battle with none gets one from the route's plan: setup, highlighted moves, then the best attack), with your Pokémon set as the route has it there.",
                )
                .size(12.0)
                .color(theme::FAINT),
            );
            ui.add_space(8.0);
            if let Some((live, elapsed, stopping)) = &live {
                super::variant_ui::live_view(ui, "route-live", "Battle", live, *elapsed, *stopping);
                ui.ctx().request_repaint_after(Duration::from_millis(250));
            } else if let Some(t) = &self.route_test {
                let c = &t.comparison;
                let mine = self.route.as_ref().is_some_and(|r| r.path.display().to_string() == t.route);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&c.verdict).bold().color(if c.verdict.contains("hardest") { theme::WARN } else { theme::GOOD }));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::ghost("Export graphic…")).on_hover_text("Every battle's win rate as a Scott's Thoughts graphic (1920 x 1080 png)").clicked() {
                            acts.push(Act::Graphic);
                        }
                    });
                });
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {} · {}{}",
                        if t.major_only { "major battles" } else { "all battles" },
                        c.settings,
                        crate::issues::ago(&c.finished),
                        if mine { String::new() } else { format!(" · route {}", prefs::file_name(&t.route)) }
                    ))
                    .size(12.0)
                    .color(theme::FAINT),
                )
                .on_hover_text(crate::issues::pretty_time(&c.finished));
                ui.add_space(4.0);
                egui::Grid::new("route-last").striped(true).num_columns(8).spacing([14.0, 5.0]).show(ui, |ui| {
                    for h in ["Battle", "Strategy", "Battles", "Win rate", "", "95% CI", "Loses most to", ""] {
                        ui.label(egui::RichText::new(h).size(12.0).color(theme::MUTED));
                    }
                    ui.end_row();
                    for row in &c.rows {
                        let source = t.sources.iter().find(|(id, _)| *id == row.id).map(|(_, s)| s.as_str()).unwrap_or("");
                        let rate = row.result.as_ref().map(|r| r.win_rate).unwrap_or(1.0);
                        let color = if row.result.is_none() || rate < 0.8 {
                            theme::BAD
                        } else if rate < 0.95 {
                            theme::WARN
                        } else {
                            theme::TEXT
                        };
                        ui.label(egui::RichText::new(&row.name).bold().color(color));
                        ui.label(egui::RichText::new(source).size(12.5).color(theme::TEXT2));
                        match (&row.result, &row.error) {
                            (Some(res), _) => {
                                ui.label(egui::RichText::new(library::group(res.battles)).monospace());
                                ui.label(egui::RichText::new(format!("{:.1}%", res.win_rate * 100.0)).bold());
                                super::variant_ui::rate_bar(ui, res);
                                ui.label(egui::RichText::new(format!("{:.1} – {:.1}", res.ci_low * 100.0, res.ci_high * 100.0)).size(12.5).color(theme::MUTED));
                                ui.label(egui::RichText::new(&res.top_foe).size(12.5).color(theme::TEXT2));
                                if !res.dir.as_os_str().is_empty() && ui.add(theme::ghost("Results").small()).on_hover_text("Open its battles under 5 Results").clicked() {
                                    acts.push(Act::OpenResult(res.dir.clone()));
                                }
                            }
                            (None, Some(e)) => {
                                ui.label(egui::RichText::new("could not run").color(theme::BAD)).on_hover_text(e);
                                for _ in 0..5 {
                                    ui.label("");
                                }
                            }
                            (None, None) => {
                                ui.label(egui::RichText::new("no battles").color(theme::FAINT));
                                for _ in 0..5 {
                                    ui.label("");
                                }
                            }
                        }
                        ui.end_row();
                    }
                });
            } else {
                ui.label(egui::RichText::new("Not tested yet.").color(theme::FAINT));
            }
        });
        if runs != self.prefs.route_runs {
            self.prefs.route_runs = runs;
            self.prefs.save();
        }
        self.do_route_acts(acts);
    }

    /// Test the route's battles in the replay (only the major ones with `major_only`): each with
    /// its current variant's strategy (or one from the route), your Pokémon as the route has it.
    fn start_route_test(&mut self, major_only: bool) {
        if self.route_not_ready().is_some() {
            return;
        }
        let Some(route) = self.route.clone() else { return };
        self.flush_variants();
        self.save_prefs();
        let until = Until::Fixed(self.prefs.route_runs.max(1));
        let base = self.current_spec();
        let mut chosen: Vec<Matched> = Vec::new();
        for m in self.matched_battles() {
            if major_only && m.replay.major.is_none() {
                continue;
            }
            match chosen.iter_mut().find(|c| c.route == m.route) {
                Some(c) => *c = m,
                None => chosen.push(m),
            }
        }
        chosen.sort_by_key(|m| m.route);
        let mut sources = Vec::new();
        let entries: Vec<compare::Entry> = chosen
            .iter()
            .map(|m| {
                let battle = route.battles[m.route].clone();
                let state = m.state.display().to_string();
                let current = variants::load_for(&state).and_then(|s| s.current().cloned()).filter(|v| !v.strategy.trim().is_empty());
                sources.push((m.route as u64, current.as_ref().map(|v| format!("variant \"{}\"", v.name)).unwrap_or_else(|| "from the route".into())));
                let mut spec = base.clone();
                let name = format!("{}. {}", m.route + 1, battle.trainer);
                spec.name = format!("{} · {name}", route.name);
                spec.battle = name.clone();
                spec.state = state;
                spec.strategy = current.as_ref().map(|v| v.strategy.clone()).unwrap_or_default();
                spec.strategy_path = None;
                spec.mon = None;
                spec.runs = until.most();
                spec.use_ci = false;
                compare::Entry { id: m.route as u64, name, spec, route: Some(battle) }
            })
            .collect();
        let n = entries.len();
        if n == 0 {
            self.say("None of the replay's battles are in the route");
            return;
        }
        let replay = self.replay.as_ref().map(|r| r.path.display().to_string()).unwrap_or_default();
        self.route_test = Some(RouteTest { route: route.path.display().to_string(), replay: replay.clone(), major_only, sources, comparison: Comparison::default() });
        self.compare = Some(CompareJob::start(Kind::Route, replay, entries, until, self.game.clone()));
        self.say(format!("Testing {n} {}battles of the route: {}", if major_only { "major " } else { "" }, until.text()));
    }

    /// A finished route test: keep it (and on disk).
    pub(super) fn finish_route_test(&mut self, comparison: Comparison) {
        let mut t = self.route_test.take().unwrap_or_default();
        t.comparison = comparison;
        save_last_test(&t);
        self.route_test = Some(t);
    }

    fn do_route_acts(&mut self, acts: Vec<Act>) {
        for a in acts {
            match a {
                Act::Open => self.open_route_dialog(),
                Act::Close => {
                    self.route = None;
                    self.prefs.route.clear();
                    self.prefs.save();
                }
                Act::SetAll => self.set_from_route(true),
                Act::SetMon => self.set_from_route(false),
                Act::Test(major) => self.start_route_test(major),
                Act::Graphic => self.export_graphic(super::graphics_ui::Graphic::Route),
                Act::Stop => {
                    if let Some(c) = &self.compare {
                        c.stop();
                    }
                }
                Act::OpenResult(dir) => match library::read_meta(&dir) {
                    Some(m) if self.job.is_none() => {
                        self.open_result(&m);
                        self.screen = Screen::Results;
                    }
                    Some(_) => self.say("Wait for the run to finish (or stop it) before opening another result"),
                    None => self.say("That result is no longer on disk (History)"),
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{App, PathOverrides, load_game_and_state};
    use super::*;

    /// Leader Whitney from the Crystal Magneton run: the replay's state of the battle (copied, so
    /// the test writes its variants elsewhere) and the run's route, when this PC has them.
    fn whitney() -> Option<(String, PathBuf)> {
        let home = PathBuf::from(std::env::var_os("USERPROFILE")?);
        let state = home.join(r"AppData\Roaming\battlesim\replays\c-magneton-1-14849-07d8861e\020 Leader Whitney (2-1).save_state");
        let route = route::saved_routes_dir()?.join("c-magneton-1-14849r.json");
        if !state.exists() || !route.exists() {
            return None;
        }
        let dir = prefs::use_temp_dir().join("route-ui");
        std::fs::create_dir_all(&dir).ok()?;
        let copy = dir.join("whitney.save_state");
        std::fs::copy(&state, &copy).ok()?;
        Some((copy.display().to_string(), route))
    }

    fn load(app: &mut App) {
        let loaded = load_game_and_state(PathOverrides::default(), app.game.clone(), app.state.clone(), true, vec![emu::Buttons::A], app.mon.clone());
        app.loading = None;
        app.finish_load(loaded);
        assert!(app.prepared.is_some(), "{:?}", app.setup_error);
    }

    fn draw(app: &mut App, screen: Screen) {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0))), ..Default::default() };
        app.screen = screen;
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| match screen {
                Screen::Load => app.load_screen(ui),
                Screen::Configure => app.configure_screen(ui),
                Screen::Test => app.run_screen(ui),
                _ => {}
            });
        });
    }

    #[test]
    fn a_battle_is_set_and_tested_from_its_route() {
        let Some((state, route_path)) = whitney() else { return };
        let mut app = App::new(PathOverrides::default());
        app.state = state.clone();
        app.enter_variants();
        load(&mut app);
        let route = Arc::new(route::load(&route_path).unwrap());
        app.route = Some(route.clone());
        let (i, fit) = app.current_route_battle().expect("Whitney is in the route");
        assert_eq!((route.battles[i].trainer.as_str(), fit), ("Leader Whitney", Fit::Exact));
        for screen in [Screen::Load, Screen::Configure] {
            draw(&mut app, screen);
        }

        // Your Pokémon and the strategy go into a "Route" variant; the first one stays as it was.
        let first = app.active_variant().unwrap().clone();
        app.set_from_route(true);
        let v = app.active_variant().unwrap().clone();
        assert_eq!(v.name, "Route");
        assert_ne!(v.id, first.id);
        assert!(app.text.contains("Clefairy: best") && app.text.contains("Miltank: best"), "{}", app.text);
        let mon = app.mon.clone().expect("the route's Pokémon differs from the replay's");
        let game = app.game.clone().unwrap();
        assert_eq!(game.data.move_name(mon.moves[0]), "SWIFT");
        assert_eq!(mon.exp, Some(7840));
        app.flush_variants();
        assert_eq!(variants::load_for(&state).unwrap().get(first.id).unwrap().strategy, first.strategy);
        // Again: the same variant, not another.
        app.set_from_route(true);
        app.flush_variants();
        assert_eq!(app.variants.as_ref().unwrap().variants.iter().filter(|v| v.name == "Route").count(), 1);
        load(&mut app);
        assert!(app.validated.is_some(), "{:?}", app.problems);

        // The route test runs it with the route's Pokémon and the battle's current strategy.
        let mut spec = app.current_spec();
        spec.state = state.clone();
        spec.mon = None;
        spec.threads = 4;
        spec.runs = 20;
        let entry = compare::Entry { id: i as u64, name: "26. Leader Whitney".into(), spec, route: Some(route.battles[i].clone()) };
        let mut job = CompareJob::start(Kind::Route, "replay".into(), vec![entry], Until::Fixed(20), app.game.clone());
        while !job.is_finished() {
            std::thread::sleep(Duration::from_millis(50));
        }
        let f = job.take().unwrap();
        let res = f.comparison.rows[0].result.as_ref().expect("it ran");
        assert_eq!(res.battles, 20);
        assert_eq!(res.mon.as_ref().map(|m| m.exp), Some(Some(7840)));
        assert!(f.comparison.verdict.contains("of 1 battles"), "{}", f.comparison.verdict);
        app.route_test = Some(RouteTest { route: route_path.display().to_string(), ..Default::default() });
        app.finish_route_test(f.comparison);
        draw(&mut app, Screen::Test);
    }
}
