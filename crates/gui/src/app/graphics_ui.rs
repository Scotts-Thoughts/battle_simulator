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
    Evs,
    Pps,
    Route,
}

impl Graphic {
    pub const ALL: [Graphic; 9] = [Graphic::Setup, Graphic::Stats, Graphic::Plan, Graphic::Results, Graphic::Variants, Graphic::Levels, Graphic::Evs, Graphic::Pps, Graphic::Route];

    pub fn title(self) -> &'static str {
        match self {
            Graphic::Setup => "Battle setup",
            Graphic::Stats => "Stat sheet",
            Graphic::Plan => "Battle plan",
            Graphic::Results => "Results",
            Graphic::Variants => "Variant comparison",
            Graphic::Levels => "Win rate by level",
            Graphic::Evs => "Win rate by EVs",
            Graphic::Pps => "Win rate by PP",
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
            Graphic::Levels => "The last test across levels: the win rate at each level, the best in green (two setups: both side by side)",
            Graphic::Evs => "The last test across EVs: the win rate at each EV value of the stat, the best in green",
            Graphic::Pps => "The last test across PP: the win rate at each starting PP of the move",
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
    /// Two setups across levels: each one's chart data and name (the first, then the second).
    LevelsVs(graphics::Comparison, String, graphics::Comparison, String),
    /// The chart, the stat ("Atk"), what is counted ("EVs", "stat exp"), in even steps.
    Evs(graphics::Comparison, String, String, bool),
    /// The chart and the move.
    Pps(graphics::Comparison, String),
    Route(graphics::Comparison),
}

impl Built {
    fn save(&self, path: &Path) -> anyhow::Result<()> {
        match self {
            Built::Setup(s) => graphics::save(path, |ui| graphics::setup(ui, s)),
            Built::Stats(s) => graphics::save(path, |ui| graphics::stat_sheet(ui, s)),
            Built::Plan(p) => graphics::save_sized(path, graphics::plan_size(p), |ui| graphics::plan(ui, p)),
            Built::Results(r) => graphics::save(path, |ui| graphics::results(ui, r)),
            Built::Variants(c) => graphics::save_sized(path, graphics::ranking_size(c), |ui| graphics::ranking(ui, c)),
            Built::Levels(c) => graphics::save(path, |ui| graphics::levels(ui, c)),
            Built::LevelsVs(a, an, b, bn) => graphics::save(path, |ui| graphics::levels_versus(ui, a, an, b, bn)),
            Built::Evs(c, stat, unit, even) => graphics::save(path, |ui| graphics::evs(ui, c, stat, unit, *even)),
            Built::Pps(c, mv) => graphics::save(path, |ui| graphics::pps(ui, c, mv)),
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

/// The local time as an unbroken string of digits, year to second ("20261206221530"), to start
/// a graphic's file name.
fn file_stamp() -> String {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::SYSTEMTIME;
        use windows_sys::Win32::System::SystemInformation::GetLocalTime;
        // SAFETY: GetLocalTime only writes the SYSTEMTIME it is handed, which is plain data.
        let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
        unsafe { GetLocalTime(&mut t) };
        format!("{:04}{:02}{:02}{:02}{:02}{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
    }
    #[cfg(not(windows))]
    {
        // Elsewhere, UTC: "2026-12-06T22:15:30Z" without its separators.
        crate::issues::now().chars().filter(|c| c.is_ascii_digit()).collect()
    }
}

/// "Pidgeot.png" safe: no characters Windows refuses in a file name (nor control characters,
/// nor the trailing dots and spaces it drops).
fn file_safe(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).map(|c| if "<>:\"/\\|?*".contains(c) { '_' } else { c }).collect::<String>().trim().trim_end_matches(['.', ' ']).to_owned()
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
            Graphic::Evs if set.and_then(|s| s.evs.as_ref()).is_none() => Some("test across EVs first (4 Test, Across EVs)"),
            Graphic::Pps if set.and_then(|s| s.pps.as_ref()).is_none() => Some("test across PP first (4 Test, Across PP)"),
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
            build: self.graphic_build(None),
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
            settings: format!("{} battles - {} - seed {}", library::group(r.records.len() as u64), library::mode_name(r.mode), r.seed),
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
            build: self.graphic_build(None),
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
                    build: None,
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
            target: None,
            full_axis: self.prefs.graphics_full_axis,
            build: None,
        }
    }

    fn build_graphic(&self, g: Graphic) -> Option<Built> {
        if self.graphic_missing(g).is_some() {
            return None;
        }
        let state = self.state.trim();
        let set = self.variants.as_ref().filter(|s| s.state == state);
        // The battle as loaded (a set's saved label can be from an older version of the app).
        let battle = || self.graphic_setup().map(|s| s.battle()).or_else(|| set.map(|s| s.battle.clone()).filter(|b| !b.is_empty())).unwrap_or_else(|| self.battle_label());
        Some(match g {
            Graphic::Setup => Built::Setup(self.graphic_setup()?),
            Graphic::Stats => Built::Stats(self.graphic_setup()?),
            Graphic::Plan => Built::Plan(self.graphic_plan()?),
            Graphic::Results => Built::Results(self.graphic_results()?),
            Graphic::Variants => {
                let cmp = set?.comparison.as_ref()?;
                let mut c = self.comparison(cmp, battle(), |r| r.name.clone(), |_| None);
                // Each variant's Pokémon: its own changes, else as the save state has it. Built
                // alike, how goes along the top; else under each variant's name.
                let lead = self.prepared.as_ref().and_then(|p| p.lead.clone());
                let mons: Vec<Option<MonConfig>> = cmp.rows.iter().map(|r| set.and_then(|s| s.get(r.id)).and_then(|v| v.mon.clone()).or_else(|| lead.clone())).collect();
                if mons.windows(2).all(|w| w[0] == w[1]) {
                    c.build = mons.first().cloned().flatten().and_then(|m| self.build_of(&m, None));
                } else {
                    for (row, mon) in c.rows.iter_mut().zip(&mons) {
                        row.build = mon.as_ref().and_then(|m| self.build_of(m, None));
                    }
                }
                Built::Variants(c)
            }
            Graphic::Levels => {
                let target = Some(self.prefs.levels_target.clamp(1, 100) as f64 / 100.0);
                let l = set?.levels.as_ref()?;
                let mut c = self.comparison(l, self.levels_kicker()?, |r| format!("L{}", r.id), |_| None);
                c.target = target;
                match set?.levels_vs.as_ref() {
                    // Two setups against each other: both on one chart.
                    Some(v) => {
                        let mut d = self.comparison(v, c.battle.clone(), |r| format!("L{}", r.id), |_| None);
                        d.target = target;
                        // Each row's note: how it did against the other setup at that level.
                        for (g, row) in c.rows.iter_mut().zip(&l.rows).chain(d.rows.iter_mut().zip(&v.rows)) {
                            g.note = row.vs_other.clone();
                        }
                        d.verdict = v.verdict.clone();
                        // Each setup's Pokémon: its variant's changes, else as the save state has it.
                        let lead = self.prepared.as_ref().and_then(|p| p.lead.clone());
                        let mon_of_setup = |subject: &str| set.and_then(|s| s.variants.iter().find(|x| x.name == subject.trim())).and_then(|x| x.mon.clone()).or_else(|| lead.clone());
                        c.build = mon_of_setup(&l.subject).and_then(|m| self.build_of(&m, None));
                        d.build = mon_of_setup(&v.subject).and_then(|m| self.build_of(&m, None));
                        Built::LevelsVs(c, l.subject.trim().to_owned(), d, v.subject.trim().to_owned())
                    }
                    None => {
                        c.build = self.graphic_build(None);
                        Built::Levels(c)
                    }
                }
            }
            Graphic::Evs => {
                let e = set?.evs.as_ref()?;
                let mut c = self.comparison(e, self.evs_kicker()?, |r| r.id.to_string(), |_| None);
                c.target = Some(self.prefs.levels_target.clamp(1, 100) as f64 / 100.0);
                c.build = self.graphic_build(Some(e));
                let (stat, unit) = ev_unit(e);
                // In full on the graphic: "Win Rate by Speed EVs".
                let long = match stat.as_str() {
                    "Atk" => "Attack",
                    "Def" => "Defense",
                    "Spe" => "Speed",
                    "SpA" => "Sp. Atk",
                    "SpD" => "Sp. Def",
                    "Spc" => "Special",
                    s => s,
                };
                let stat = long.to_owned();
                let even = e.rows.windows(2).all(|w| w[1].id == w[0].id + 4);
                Built::Evs(c, stat, unit, even)
            }
            Graphic::Pps => {
                let e = set?.pps.as_ref()?;
                let mut c = self.comparison(e, self.range_kicker(e, &e.stat, "PP")?, |r| r.id.to_string(), |_| None);
                c.target = Some(self.prefs.levels_target.clamp(1, 100) as f64 / 100.0);
                c.build = self.graphic_build(None);
                Built::Pps(c, e.stat.clone())
            }
            Graphic::Route => {
                let t = self.route_test.as_ref()?;
                let route = self.route.as_ref().filter(|r| r.path.display().to_string() == t.route);
                // Each battle's last Pokémon, from the route, for its picture.
                let ace = |row: &variants::CompareRow| route.and_then(|r| r.battles.get(row.id as usize)).and_then(|b| b.party.last()).map(|(s, _)| s.clone());
                let name = std::path::Path::new(&t.route).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                let mut c = self.comparison(&t.comparison, name, |r| r.name.clone(), ace);
                c.species = None;
                if t.major_only {
                    c.settings = format!("major battles - {}", c.settings);
                }
                Built::Route(c)
            }
        })
    }

    /// Save `g` at `path`; `None` when there is nothing to draw it from yet.
    pub(crate) fn save_graphic_to(&self, g: Graphic, path: &Path) -> Option<anyhow::Result<()>> {
        Some(self.build_graphic(g)?.save(path))
    }

    /// A test across levels, over its graphic: "Nidoking Lv 60–80 vs Champion Wallace" (your
    /// Pokémon and the range, the trainer; how it is built is in the strip over the chart, and two
    /// setups are named in the key over it).
    fn levels_kicker(&self) -> Option<String> {
        let state = self.state.trim();
        let set = self.variants.as_ref().filter(|s| s.state == state)?;
        let c = set.levels.as_ref()?;
        let (lo, hi) = (c.rows.iter().map(|r| r.id).min()?, c.rows.iter().map(|r| r.id).max()?);
        let range = if lo == hi { format!("Lv {lo}") } else { format!("Lv {lo}–{hi}") };
        let (species, trainer) = match self.graphic_setup() {
            Some(s) => (display_name(&s.me.species), s.trainer.clone()),
            None => {
                let b = self.variants.as_ref().map(|s| s.battle.clone()).unwrap_or_default();
                let (me, trainer) = b.split_once(" vs ").unwrap_or((&b, ""));
                (me.split(' ').next().unwrap_or("").to_owned(), trainer.to_owned())
            }
        };
        Some(if trainer.is_empty() { format!("{species} {range}") } else { format!("{species} {range} vs {trainer}") })
    }

    /// A test across EVs, over its graphic: "Nidoking Atk EVs 0–252 vs Champion Wallace".
    fn evs_kicker(&self) -> Option<String> {
        let state = self.state.trim();
        let c = self.variants.as_ref().filter(|s| s.state == state)?.evs.as_ref()?;
        let (stat, unit) = ev_unit(c);
        self.range_kicker(c, &stat, &unit)
    }

    /// Your Pokémon, what a test went across and the trainer: "Metapod Harden PP 0–30 vs Leader
    /// Brock" (`what` "Harden", `unit` "PP").
    fn range_kicker(&self, c: &variants::Comparison, what: &str, unit: &str) -> Option<String> {
        let (lo, hi) = (c.rows.iter().map(|r| r.id).min()?, c.rows.iter().map(|r| r.id).max()?);
        let range = if lo == hi { format!("{lo} {what} {unit}") } else { format!("{what} {unit} {lo}–{hi}") };
        let (species, trainer) = match self.graphic_setup() {
            Some(s) => (display_name(&s.me.species), s.trainer.clone()),
            None => {
                let b = self.variants.as_ref().map(|s| s.battle.clone()).unwrap_or_default();
                let (me, trainer) = b.split_once(" vs ").unwrap_or((&b, ""));
                (me.split(' ').next().unwrap_or("").to_owned(), trainer.to_owned())
            }
        };
        Some(if trainer.is_empty() { format!("{species} {range}") } else { format!("{species} {range} vs {trainer}") })
    }

    /// How your Pokémon is set up now (as edited, else as the battle has it), for the strip over
    /// a levels or EVs chart: its nature, EVs, held item and moves. `evs`: a test across EVs, whose
    /// stat shows the range tested.
    fn graphic_build(&self, evs: Option<&variants::Comparison>) -> Option<graphics::Build> {
        let cfg = self.mon.clone().or_else(|| self.prepared.as_ref()?.lead.clone())?;
        self.build_of(&cfg, evs)
    }

    /// `cfg` as a graphic shows how a Pokémon is built (see [`Self::graphic_build`]).
    fn build_of(&self, cfg: &MonConfig, evs: Option<&variants::Comparison>) -> Option<graphics::Build> {
        let game = self.game.as_ref()?;
        let rules = game.backend.edit_rules();
        let dvs = rules.uses_dvs();
        // In the table's order, two a row. Stat experience keeps one Special value (in Sp. Atk).
        let stats: &[(usize, &str)] = if dvs { &[(0, "HP"), (3, "Spe"), (1, "Atk"), (4, "Spc"), (2, "Def")] } else { &[(0, "HP"), (3, "Spe"), (1, "Atk"), (4, "SpA"), (2, "Def"), (5, "SpD")] };
        let tested = evs.and_then(|c| {
            let (lo, hi) = (c.rows.iter().map(|r| r.id).min()?, c.rows.iter().map(|r| r.id).max()?);
            let at = stats.iter().find(|(_, n)| *n == c.stat || (c.stat == "Spc" && *n == "SpA"))?.0;
            Some((at, if lo == hi { lo.to_string() } else { format!("{lo}–{hi}") }))
        });
        let maxed_at = if dvs { rules.ev_max } else { rules.ev_max.min(252) };
        let ev_list = stats
            .iter()
            .map(|&(i, n)| match &tested {
                Some((at, range)) if *at == i => graphics::EvStat { stat: n.into(), value: range.clone(), maxed: false, tested: true },
                _ => graphics::EvStat { stat: n.into(), value: cfg.evs[i].to_string(), maxed: cfg.evs[i] >= maxed_at, tested: false },
            })
            .collect();
        const NATURE_STATS: [&str; 5] = ["Atk", "Def", "Spe", "SpA", "SpD"];
        Some(graphics::Build {
            nature: cfg.nature.filter(|_| !dvs).map(|n| sim::edit::NATURES[n as usize % 25].to_owned()).unwrap_or_default(),
            nature_effect: cfg.nature.and_then(sim::edit::nature_effect).map(|(up, down)| (NATURE_STATS[up].to_owned(), NATURE_STATS[down].to_owned())),
            ev_unit: if dvs { "Stat Exp".into() } else { "EVs".into() },
            evs: ev_list,
            item: if cfg.item != 0 { game.data.item_name(cfg.item).to_owned() } else { String::new() },
            moves: cfg.moves.iter().zip(cfg.pp).filter(|(id, _)| **id != 0).map(|(id, pp)| move_of(game, *id, Some(pp))).collect(),
        })
    }

    /// "20261206221530-Mudkip-Wattson-Default-LV70-80.png": when it is saved (the local time, to
    /// the second), your Pokémon, the trainer (their name, no class), the strategy, then what was
    /// run (the level or EV range, else which graphic it is), the parts joined by dashes with no
    /// spaces around them.
    fn graphic_file_name(&self, g: Graphic) -> String {
        let state = self.state.trim();
        let set = self.variants.as_ref().filter(|s| s.state == state);
        let range = |c: &variants::Comparison| -> Option<(u64, u64)> { Some((c.rows.iter().map(|r| r.id).min()?, c.rows.iter().map(|r| r.id).max()?)) };
        let span = |(lo, hi): (u64, u64)| if lo == hi { lo.to_string() } else { format!("{lo}-{hi}") };
        // The strategy: what a level or EV test recorded when it ran, else the one being edited.
        let (strategy, run) = match g {
            Graphic::Route => {
                let route = self.route_test.as_ref().and_then(|t| std::path::Path::new(&t.route).file_stem().map(|s| s.to_string_lossy().into_owned())).unwrap_or_else(|| "route".into());
                return file_safe(&format!("{}-{route}-Route.png", file_stamp()));
            }
            // Two setups against each other: "Nidoqueen-Blue-Brave vs Quiet-LV40-50.png".
            Graphic::Levels => match set.and_then(|s| s.levels.as_ref()) {
                Some(c) => {
                    let who = match set.and_then(|s| s.levels_vs.as_ref()) {
                        Some(v) => format!("{} vs {}", c.subject.trim(), v.subject.trim()),
                        None => c.subject.trim().to_owned(),
                    };
                    (Some(who), range(c).map(|r| format!("LV{}", span(r))).unwrap_or_else(|| "Levels".into()))
                }
                None => (self.strategy_name(), "Levels".into()),
            },
            Graphic::Evs => match set.and_then(|s| s.evs.as_ref()) {
                Some(c) => {
                    let (stat, unit) = ev_unit(c);
                    let unit = if unit == "EVs" { "EV".to_owned() } else { title_case_words(&unit) };
                    (Some(c.subject.trim().to_owned()), range(c).map(|r| format!("{stat}{unit}{}", span(r))).unwrap_or_else(|| "EVs".into()))
                }
                None => (self.strategy_name(), "EVs".into()),
            },
            Graphic::Pps => match set.and_then(|s| s.pps.as_ref()) {
                Some(c) => (Some(c.subject.trim().to_owned()), range(c).map(|r| format!("{}PP{}", title_case_words(&c.stat), span(r))).unwrap_or_else(|| "PP".into())),
                None => (self.strategy_name(), "PP".into()),
            },
            // A comparison of every variant is no one strategy's.
            Graphic::Variants => (None, "Variants".into()),
            Graphic::Setup => (self.strategy_name(), "Setup".into()),
            Graphic::Stats => (self.strategy_name(), "Stats".into()),
            Graphic::Plan => (self.strategy_name(), "Plan".into()),
            Graphic::Results => (self.strategy_name(), "Results".into()),
        };
        let (species, trainer) = match self.prepared.as_ref() {
            Some(p) => (display_name(&p.info.me.species_name), display_name(&p.info.trainer_name)),
            // No battle loaded: what the variants' battle was ("Nidoking L65 vs Champion Blue").
            None => {
                let b = set.map(|s| s.battle.clone()).unwrap_or_default();
                let (me, trainer) = b.split_once(" vs ").unwrap_or((&b, ""));
                (me.split(' ').next().unwrap_or("").to_owned(), trainer.rsplit(' ').next().unwrap_or("").to_owned())
            }
        };
        let parts: Vec<String> = [Some(species), Some(trainer), strategy, Some(run)].into_iter().flatten().map(|p| file_safe(p.trim())).filter(|p| !p.is_empty()).collect();
        format!("{}-{}.png", file_stamp(), parts.join("-"))
    }

    /// The strategy being edited, by name: the test's name, else the variant's, else the strategy
    /// file's.
    fn strategy_name(&self) -> Option<String> {
        let name = if !self.test_name.trim().is_empty() {
            self.test_name.trim().to_owned()
        } else if let Some(v) = self.active_variant() {
            v.name.clone()
        } else {
            self.strategy_path.as_ref()?.file_stem()?.to_string_lossy().into_owned()
        };
        Some(name).filter(|n| !n.trim().is_empty())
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
                    if ui.add_enabled(any, theme::action("Export all…")).on_hover_text("Every graphic there is data for, into one folder").on_disabled_hover_text("load a battle first (1 Load)").clicked() {
                        all = true;
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::caption(ui, "Win rate axis");
                let mut full = self.prefs.graphics_full_axis;
                ui.selectable_value(&mut full, false, "Zoomed to the data").on_hover_text("The axis stops a little over the highest win rate (0–30% when they are all low)");
                ui.selectable_value(&mut full, true, "Always 0–100%").on_hover_text("The same scale on every graphic, to put them side by side");
                ui.add_space(16.0);
                theme::caption(ui, "Target win rate");
                let mut target = self.prefs.levels_target;
                ui.add(egui::DragValue::new(&mut target).range(1..=100).suffix("%")).on_hover_text("Win rate by level (and by EVs or PP): the first level (or value) to reach it is picked out in green, and its line drawn there");
                if full != self.prefs.graphics_full_axis || target != self.prefs.levels_target {
                    self.prefs.graphics_full_axis = full;
                    self.prefs.levels_target = target;
                    self.prefs.save();
                }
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

/// "stat exp" -> "StatExp", for a file name.
fn title_case_words(s: &str) -> String {
    s.split_whitespace().map(|w| {
        let mut c = w.chars();
        c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default()
    }).collect()
}

/// A test across EVs: its stat ("Atk") and what it counted ("EVs", or "stat exp" in Generations 1
/// and 2), from its rows' names ("252 Atk EVs").
fn ev_unit(c: &variants::Comparison) -> (String, String) {
    let stat = c.stat.clone();
    let unit = c.rows.first().and_then(|r| r.name.strip_prefix(&format!("{} {stat} ", r.id)).map(str::to_owned)).unwrap_or_else(|| "EVs".into());
    (stat, unit)
}
