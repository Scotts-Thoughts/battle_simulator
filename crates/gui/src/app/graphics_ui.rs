//! Graphics exports: each graphic's data gathered from the app (the loaded battle, the strategy,
//! the last run, the comparisons), saved as a Scott's Thoughts graphic (`graphics.rs`), one at a
//! time or all at once; the Graphics card on 6 Save, and a button beside each result.

use super::*;
use crate::graphics;

/// The graphics there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Graphic {
    Setup,
    Stats,
    Plan,
    Results,
    Variants,
    Levels,
    Route,
}

impl Graphic {
    pub const ALL: [Graphic; 7] = [Graphic::Setup, Graphic::Stats, Graphic::Plan, Graphic::Results, Graphic::Variants, Graphic::Levels, Graphic::Route];

    pub fn title(self) -> &'static str {
        match self {
            Graphic::Setup => "Battle setup",
            Graphic::Stats => "Stat sheet",
            Graphic::Plan => "Battle plan",
            Graphic::Results => "Results",
            Graphic::Variants => "Variant comparison",
            Graphic::Levels => "Win rate by level",
            Graphic::Route => "Route test",
        }
    }

    fn about(self) -> &'static str {
        match self {
            Graphic::Setup => "Your Pokémon (stats, moves) against the trainer's team in the order they come out",
            Graphic::Stats => "Every Pokémon's stats side by side, the enemy's better than yours lit up, the speed gaps",
            Graphic::Plan => "The strategy as what will happen: the moves against each enemy in order, what breaks in, when to reset",
            Graphic::Results => "The last run: the win rate, who beats you and how, the HP left after wins",
            Graphic::Variants => "The last comparison of the battle's variants, ranked",
            Graphic::Levels => "The last test across levels: the win rate at each level, the best in green",
            Graphic::Route => "The last route test: every battle's win rate, the hardest in red",
        }
    }
}

/// A graphic's data, gathered.
enum Built {
    Setup(graphics::Setup),
    Stats(graphics::Setup),
    Plan(graphics::Plan),
    Results(graphics::Results),
    Variants(graphics::Comparison),
    Levels(graphics::Comparison),
    Route(graphics::Comparison),
}

impl Built {
    fn save(&self, path: &Path) -> anyhow::Result<()> {
        match self {
            Built::Setup(s) => graphics::save(path, |ui| graphics::setup(ui, s)),
            Built::Stats(s) => graphics::save(path, |ui| graphics::stat_sheet(ui, s)),
            Built::Plan(p) => graphics::save_sized(path, graphics::plan_size(p), |ui| graphics::plan(ui, p)),
            Built::Results(r) => graphics::save(path, |ui| graphics::results(ui, r)),
            Built::Variants(c) => graphics::save(path, |ui| graphics::ranking(ui, c)),
            Built::Levels(c) => graphics::save(path, |ui| graphics::levels(ui, c)),
            Built::Route(c) => graphics::save(path, |ui| graphics::route(ui, c)),
        }
    }
}

/// A move of the game, as a chip.
fn move_of(game: &Game, id: u16, pp: Option<u8>) -> graphics::Move {
    let Some(m) = game.data.moves.get(id as usize).filter(|_| id != 0) else { return graphics::Move::named("?") };
    graphics::Move { name: m.name.clone(), kind: game.data.type_name(m.kind).to_owned(), power: m.power, accuracy: m.accuracy, pp: pp.unwrap_or(m.pp), best: false }
}

/// A strategy's move, as a chip: `best`, `Mimic(Leer)`, or one of the game's.
fn move_ref(game: &Game, m: &strategy::ast::MoveRef) -> graphics::Move {
    if strategy::ast::is_best(&m.name) || m.id == strategy::ast::BEST {
        return graphics::Move::named("best");
    }
    let mut out = if m.id != 0 { move_of(game, m.id, None) } else { graphics::Move::named(&m.name) };
    if let Some(c) = &m.copies {
        out.name = format!("{} ({})", display_name(&out.name), display_name(&c.name));
    }
    out
}

fn mon_of(game: &Game, m: &sim::backend::MonInfo, slot: usize, order_known: bool) -> graphics::Mon {
    graphics::Mon {
        species: m.species_name.clone(),
        level: m.level,
        hp: m.hp,
        max_hp: m.max_hp,
        stats: m.stats,
        item: if m.item != 0 { game.data.item_name(m.item).to_owned() } else { String::new() },
        moves: m.moves.iter().zip(m.pp).filter(|(id, _)| **id != 0).map(|(id, pp)| move_of(game, *id, Some(pp))).collect(),
        slot,
        order_known,
    }
}

/// "Pidgeot.png" safe: no characters Windows refuses in a file name.
fn file_safe(s: &str) -> String {
    s.chars().map(|c| if "<>:\"/\\|?*".contains(c) { '-' } else { c }).collect::<String>().trim().to_owned()
}

impl App {
    /// Why `g` can't be made now, if it can't.
    pub(crate) fn graphic_missing(&self, g: Graphic) -> Option<&'static str> {
        let state = self.state.trim();
        let set = self.variants.as_ref().filter(|s| s.state == state);
        match g {
            Graphic::Setup | Graphic::Stats if self.prepared.is_none() || self.game.is_none() => Some("load a battle first (1 Load)"),
            Graphic::Plan if self.prepared.is_none() || self.game.is_none() => Some("load a battle first (1 Load)"),
            Graphic::Plan if self.validated.is_none() => Some("the strategy needs to be valid (3 Strategy)"),
            Graphic::Results if self.results.is_none() => Some("run a test first (Ctrl+Enter)"),
            Graphic::Variants if set.and_then(|s| s.comparison.as_ref()).is_none() => Some("compare the battle's variants first (4 Test, Compare variants)"),
            Graphic::Levels if set.and_then(|s| s.levels.as_ref()).is_none() => Some("test across levels first (4 Test, Across levels)"),
            Graphic::Route if self.route_test.as_ref().is_none_or(|t| t.comparison.rows.is_empty()) => Some("test a route first (4 Test, Test route)"),
            _ => None,
        }
    }

    fn graphic_setup(&self) -> Option<graphics::Setup> {
        let (p, game) = (self.prepared.as_ref()?, self.game.as_ref()?);
        let info = &p.info;
        let foes = foe_order(info).into_iter().enumerate().map(|(k, i)| mon_of(game, &info.foe_party[i], i + 1, k < info.foe_order_fixed)).collect();
        Some(graphics::Setup {
            game: info.game.clone(),
            // The game gives a bare count in some generations ("8").
            badges: if !info.badges.is_empty() && info.badges.chars().all(|c| c.is_ascii_digit()) { format!("{} badge{}", info.badges, if info.badges == "1" { "" } else { "s" }) } else { info.badges.clone() },
            me: mon_of(game, &info.me, 1, true),
            trainer: format!("{} {}", display_name(&info.class_name), display_name(&info.trainer_name)).trim().to_owned(),
            foes,
            one_special: game.generation() == 1,
        })
    }

    fn graphic_plan(&self) -> Option<graphics::Plan> {
        let setup = self.graphic_setup()?;
        let (game, s) = (self.game.as_ref()?, self.validated.as_ref()?);
        let rule = |i: &strategy::ast::Interrupt| graphics::Rule { when: graphics::words(&i.cond), then: move_ref(game, &i.action) };
        let key = |n: &str| sim::backend::normalize(n);
        let lanes = setup
            .foes
            .iter()
            .map(|foe| {
                // A section for its slot, else for its species, else the default.
                let own = s.sections.iter().find(|sec| sec.target == strategy::ast::Target::Slot(foe.slot as u8)).or_else(|| s.sections.iter().find(|sec| matches!(&sec.target, strategy::ast::Target::Species(n) if key(n) == key(&foe.species))));
                let section = own.or_else(|| s.sections.iter().find(|sec| sec.target == strategy::ast::Target::Default));
                graphics::Lane {
                    foe: foe.clone(),
                    steps: section.map(|sec| sec.steps.iter().map(|st| graphics::Step { moves: st.moves().map(|m| move_ref(game, m)).collect(), lasts: graphics::lasts(st) }).collect()).unwrap_or_default(),
                    rules: section.map(|sec| sec.interrupts.iter().filter(|i| !i.off).map(rule).collect()).unwrap_or_default(),
                    lose: section.map(|sec| sec.lose.iter().map(|l| graphics::words(&l.cond)).collect()).unwrap_or_default(),
                    fallback: section.and_then(|sec| sec.fallback.as_ref()).map(|m| move_ref(game, m)),
                    from_default: own.is_none() && section.is_some(),
                }
            })
            .collect();
        let learn = s
            .learn
            .iter()
            .map(|r| {
                let mv = display_name(&r.mv.name);
                match &r.slot {
                    strategy::ast::LearnSlot::Over(o) => format!("learn {mv} over {}", display_name(&o.name)),
                    strategy::ast::LearnSlot::Slot(n) => format!("learn {mv} in slot {n}"),
                    strategy::ast::LearnSlot::Skip => format!("don't learn {mv}"),
                }
            })
            .collect();
        Some(graphics::Plan { setup, every: s.interrupts.iter().filter(|i| !i.off).map(rule).collect(), lose: s.lose.iter().map(|l| graphics::words(&l.cond)).collect(), learn, lanes })
    }

    fn graphic_results(&self) -> Option<graphics::Results> {
        let r = self.results.as_ref()?;
        let s = &r.summary;
        let wins = frame_stats(&r.records, Outcome::Win);
        let losses = frame_stats(&r.records, Outcome::Loss);
        let length = match (wins, losses) {
            (Some(w), Some(l)) if w.0 > 0.0 => Some(format!("An average win takes {} at 4x, a loss {}", at_4x(w.0), at_4x(l.0))),
            (Some(w), None) if w.0 > 0.0 => Some(format!("An average win takes {} at 4x", at_4x(w.0))),
            _ => None,
        };
        let before = match &self.history[..] {
            [.., b, last] => Some((b.win_rate, last.differs_from(b))),
            _ => None,
        };
        Some(graphics::Results {
            species: self.prepared.as_ref().map(|p| p.info.me.species_name.clone()).unwrap_or_default(),
            battle: self.graphic_setup().map(|g| g.battle()).unwrap_or_else(|| self.battle_label()),
            settings: format!("{} battles · {} · seed {}", library::group(r.records.len() as u64), library::mode_name(r.mode), r.seed),
            win_rate: s.win_rate,
            ci_low: s.ci_low,
            ci_high: s.ci_high,
            wins: s.wins,
            losses: s.losses,
            stalled: s.stalled,
            decided: s.wins + s.losses + s.draws,
            before,
            by_foe: s.losses_by_foe.iter().map(|c| (display_name(&c.label), c.count)).collect(),
            by_cause: s.losses_by_cause.iter().map(|c| (display_name(&c.label), c.count)).collect(),
            hp_left: (0..10u32).map(|i| (format!("{}–{}%", i * 10, i * 10 + 9), s.hp_left_histogram.iter().find(|(x, _)| *x == i * 10).map(|(_, n)| *n).unwrap_or(0))).collect(),
            length,
        })
    }

    /// A comparison's rows; `name` names each row from its own.
    fn comparison(&self, c: &variants::Comparison, battle: String, name: impl Fn(&variants::CompareRow) -> String, species: impl Fn(&variants::CompareRow) -> Option<String>) -> graphics::Comparison {
        let rows = c
            .rows
            .iter()
            .map(|row| {
                let r = row.result.clone().unwrap_or_default();
                graphics::Row {
                    name: name(row),
                    win_rate: r.win_rate,
                    ci_low: r.ci_low,
                    ci_high: r.ci_high,
                    battles: r.battles,
                    note: row.vs_best.clone(),
                    detail: r.top_foe.clone(),
                    species: species(row),
                    error: row.error.clone().or_else(|| row.result.is_none().then(|| "did not run".to_string())),
                }
            })
            .collect();
        graphics::Comparison {
            battle,
            species: self.prepared.as_ref().map(|p| p.info.me.species_name.clone()),
            settings: c.settings.clone(),
            verdict: c.verdict.clone(),
            rows,
            winner: c.winner.and_then(|w| c.rows.iter().position(|r| r.id == w)),
        }
    }

    fn build_graphic(&self, g: Graphic) -> Option<Built> {
        if self.graphic_missing(g).is_some() {
            return None;
        }
        let state = self.state.trim();
        let set = self.variants.as_ref().filter(|s| s.state == state);
        let battle = || set.map(|s| s.battle.clone()).filter(|b| !b.is_empty()).unwrap_or_else(|| self.battle_label());
        Some(match g {
            Graphic::Setup => Built::Setup(self.graphic_setup()?),
            Graphic::Stats => Built::Stats(self.graphic_setup()?),
            Graphic::Plan => Built::Plan(self.graphic_plan()?),
            Graphic::Results => Built::Results(self.graphic_results()?),
            Graphic::Variants => Built::Variants(self.comparison(set?.comparison.as_ref()?, battle(), |r| r.name.clone(), |_| None)),
            Graphic::Levels => Built::Levels(self.comparison(set?.levels.as_ref()?, battle(), |r| format!("L{}", r.id), |_| None)),
            Graphic::Route => {
                let t = self.route_test.as_ref()?;
                let route = self.route.as_ref().filter(|r| r.path.display().to_string() == t.route);
                // Each battle's last Pokémon, from the route, for its picture.
                let ace = |row: &variants::CompareRow| route.and_then(|r| r.battles.get(row.id as usize)).and_then(|b| b.party.last()).map(|(s, _)| s.clone());
                let name = std::path::Path::new(&t.route).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                let mut c = self.comparison(&t.comparison, name, |r| r.name.clone(), ace);
                c.species = None;
                if t.major_only {
                    c.settings = format!("major battles · {}", c.settings);
                }
                Built::Route(c)
            }
        })
    }

    /// Save `g` at `path`; `None` when there is nothing to draw it from yet.
    pub(crate) fn save_graphic_to(&self, g: Graphic, path: &Path) -> Option<anyhow::Result<()>> {
        Some(self.build_graphic(g)?.save(path))
    }

    /// "Nidoking L65 vs Champion Blue - Battle plan.png"
    fn graphic_file_name(&self, g: Graphic) -> String {
        let who = match g {
            Graphic::Route => self.route_test.as_ref().and_then(|t| std::path::Path::new(&t.route).file_stem().map(|s| s.to_string_lossy().into_owned())).unwrap_or_else(|| "route".into()),
            _ => self.graphic_setup().map(|s| s.battle()).unwrap_or_else(|| self.battle_label()),
        };
        file_safe(&format!("{who} - {}.png", g.title()))
    }

    fn graphics_dir(&self) -> Option<PathBuf> {
        Some(PathBuf::from(&self.prefs.graphics_dir)).filter(|d| !self.prefs.graphics_dir.is_empty() && d.is_dir())
    }

    /// Save `g` where the person picks, then open it.
    pub(crate) fn export_graphic(&mut self, g: Graphic) {
        let Some(built) = self.build_graphic(g) else {
            if let Some(why) = self.graphic_missing(g) {
                self.say(format!("No {} graphic yet: {why}", g.title().to_lowercase()));
            }
            return;
        };
        let mut dialog = rfd::FileDialog::new().set_title(format!("Save the {} graphic", g.title().to_lowercase())).add_filter("PNG image", &["png"]).set_file_name(self.graphic_file_name(g));
        if let Some(d) = self.graphics_dir() {
            dialog = dialog.set_directory(d);
        }
        let Some(path) = dialog.save_file() else { return };
        let path = if path.extension().is_none() { path.with_extension("png") } else { path };
        if let Some(d) = path.parent() {
            self.prefs.graphics_dir = d.display().to_string();
            self.prefs.save();
        }
        match built.save(&path) {
            Ok(()) => {
                self.say(format!("Saved the {} graphic: {}", g.title().to_lowercase(), path.display()));
                let _ = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(&path).spawn();
            }
            Err(e) => self.say(format!("Could not make the {} graphic: {e:#}", g.title().to_lowercase())),
        }
    }

    /// Every graphic there is data for, into a folder the person picks, which then opens.
    pub(crate) fn export_all_graphics(&mut self) {
        let mut dialog = rfd::FileDialog::new().set_title("Save every graphic into…");
        if let Some(d) = self.graphics_dir() {
            dialog = dialog.set_directory(d);
        }
        let Some(dir) = dialog.pick_folder() else { return };
        self.prefs.graphics_dir = dir.display().to_string();
        self.prefs.save();
        let (mut saved, mut failed) = (0, vec![]);
        for g in Graphic::ALL {
            match self.save_graphic_to(g, &dir.join(self.graphic_file_name(g))) {
                None => {}
                Some(Ok(())) => saved += 1,
                Some(Err(e)) => failed.push(format!("{}: {e:#}", g.title())),
            }
        }
        if failed.is_empty() {
            self.say(format!("Saved {saved} graphic{} in {}", if saved == 1 { "" } else { "s" }, dir.display()));
        } else {
            self.say(format!("Saved {saved}; could not make {}", failed.join("; ")));
        }
        if saved > 0 {
            let _ = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(&dir).spawn();
        }
    }

    /// A small "Graphic…" button for `g`, beside a result; greyed out (with why) when there is
    /// nothing to draw yet.
    pub(crate) fn graphic_button(&mut self, ui: &mut egui::Ui, g: Graphic, label: &str) {
        let missing = self.graphic_missing(g);
        let b = ui.add_enabled(missing.is_none(), theme::ghost(label));
        let b = match missing {
            Some(why) => b.on_disabled_hover_text(why),
            None => b.on_hover_text(format!("{}: {} (a 1920 x 1080 png in the Scott's Thoughts look)", g.title(), g.about().to_lowercase())),
        };
        if b.clicked() {
            self.export_graphic(g);
        }
    }

    /// 6 Save: every graphic, each with what it shows and why it can't be made yet if it can't.
    pub(crate) fn graphics_card(&mut self, ui: &mut egui::Ui) {
        let mut export: Option<Graphic> = None;
        let mut all = false;
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Graphics").bold().size(14.0));
                    ui.label(egui::RichText::new("The battle, the plan and the results as Scott's Thoughts graphics: 1920 x 1080 pngs on a transparent background, ready for a video.").size(12.5).color(theme::MUTED));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let any = Graphic::ALL.iter().any(|g| self.graphic_missing(*g).is_none());
                    if ui.add_enabled(any, theme::primary("Export all…")).on_hover_text("Every graphic there is data for, into one folder").on_disabled_hover_text("load a battle first (1 Load)").clicked() {
                        all = true;
                    }
                });
            });
            ui.add_space(6.0);
            egui::Grid::new("graphics").num_columns(3).spacing([14.0, 6.0]).striped(true).show(ui, |ui| {
                for g in Graphic::ALL {
                    let missing = self.graphic_missing(g);
                    ui.label(egui::RichText::new(g.title()).bold().color(if missing.is_none() { theme::TEXT } else { theme::FAINT }));
                    ui.label(egui::RichText::new(missing.map(|m| format!("not yet: {m}")).unwrap_or_else(|| g.about().to_string())).size(12.5).color(if missing.is_none() { theme::TEXT2 } else { theme::FAINT }));
                    if ui.add_enabled(missing.is_none(), theme::ghost("Export…").small()).clicked() {
                        export = Some(g);
                    }
                    ui.end_row();
                }
            });
        });
        if let Some(g) = export {
            self.export_graphic(g);
        }
        if all {
            self.export_all_graphics();
        }
    }
}
