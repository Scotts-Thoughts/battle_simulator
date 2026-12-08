//! The loaded battle's variants in the app: bringing the last one back with the battle, keeping
//! edits in the variant being edited, switching, adding and copying them (the bar on 2 Configure
//! and 3 Strategy), comparing them, and testing one across levels, one stat's EVs or one move's PP
//! (the cards on 4 Test).

use crate::theme::Bold;
use super::{App, PathBuf, Screen, mtime};
use crate::compare::{self, CompareJob, Kind, Live, Until};
use crate::form::display_name;
use crate::library;
use crate::mon_edit;
use crate::theme;
use crate::variants::{self, BatchKind, Variant, VariantResult};
use sim::edit::MonConfig;
use std::time::{Duration, Instant};

/// What a click on the bar or the card asks for, done once the drawing is over.
enum Act {
    Switch(u64),
    New,
    Duplicate,
    DuplicateN(u32),
    StartRename(u64),
    Rename(u64, String),
    CancelRename,
    AskDelete(u64),
    Delete(u64),
    CancelDelete,
    CopyFrom(PathBuf),
    SaveDetached,
    BackToVariants,
    GoCompare,
    Include(Vec<u64>, bool),
    IncludeOnly(Vec<u64>),
    RenameBatch(u64, String),
    Compare,
    StopCompare,
    TestLevels,
    TestEvs,
    TestPps,
    OpenResult(PathBuf),
    ExportLevelsGraphic,
    ExportEvsGraphic,
    ExportPpsGraphic,
    ExportVariantsGraphic,
}

/// What the list of variants on 4 Test (`variant_picker`) keeps between frames.
#[derive(Default)]
pub(super) struct Picker {
    /// Whether each group is open, by its batch (0: those made on their own), once it has been
    /// drawn or clicked.
    open: std::collections::HashMap<u64, bool>,
    /// What is being renamed there, and the name typed so far.
    renaming: Option<(Renaming, String)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Renaming {
    Variant(u64),
    Batch(u64),
}

impl App {
    /// The variant being edited, if the editor holds one of the loaded battle's variants.
    pub(super) fn active_variant(&self) -> Option<&Variant> {
        let set = self.variants.as_ref().filter(|s| !self.detached && s.state == self.state.trim())?;
        set.active.and_then(|id| set.get(id))
    }

    /// The loaded state has variants kept for it.
    fn has_variants(&self) -> bool {
        self.variants.as_ref().is_some_and(|s| s.state == self.state.trim() && !s.variants.is_empty())
    }

    /// A battle (`self.state`) is being loaded: bring back its variants, the last one edited in
    /// the editor; without any, the Pokémon changes kept for the state as before.
    pub(super) fn enter_variants(&mut self) {
        let state = self.state.trim().to_owned();
        self.variants = variants::load_for(&state);
        self.detached = false;
        self.renaming = None;
        self.picker = Picker::default();
        self.confirm_delete = None;
        self.others.0 = None;
        self.levels = (0, 0);
        self.levels_vs = None;
        self.evs = None;
        self.pp_slot = 0;
        self.pps = None;
        let current = self.variants.as_ref().and_then(|s| s.current().cloned());
        match current {
            Some(v) => {
                if let Some(set) = &mut self.variants {
                    set.active = Some(v.id);
                }
                self.put_on_editor(&v);
                self.results = None;
                self.selected = None;
            }
            None => {
                self.mon = mon_edit::saved_for(&state);
                self.mon_changed = None;
            }
        }
    }

    /// Put a variant's strategy and Pokémon in the editor (the battle is prepared again by the
    /// caller if its Pokémon changed).
    fn put_on_editor(&mut self, v: &Variant) {
        self.text = v.strategy.clone();
        // Keep the file only if it still holds this text; otherwise an unsaved copy.
        let path = v.strategy_path.as_ref().map(PathBuf::from).filter(|p| std::fs::read_to_string(p).is_ok_and(|t| t == v.strategy));
        self.dirty = path.is_none() && !v.strategy.trim().is_empty();
        self.strategy_mtime = path.as_deref().and_then(mtime);
        self.strategy_path = path;
        self.disk_conflict = false;
        self.put_aside = None;
        self.test_name.clear();
        self.mon = v.mon.clone();
        self.mon_changed = None;
        mon_edit::save_for(self.state.trim(), self.mon.as_ref());
        self.revalidate();
    }

    /// Switch the editor to another variant of this battle.
    fn activate_variant(&mut self, id: u64) {
        self.flush_variants();
        let Some(v) = self.variants.as_ref().and_then(|s| s.get(id)).cloned() else { return };
        if let Some(set) = &mut self.variants {
            set.active = Some(id);
        }
        self.detached = false;
        let mon_before = self.mon.clone();
        self.put_on_editor(&v);
        self.results = None;
        self.selected = None;
        if self.mon != mon_before {
            self.load_setup();
        }
        self.save_variants();
    }

    /// Copy the editor into the variant being edited; true if anything changed.
    fn capture_editor(&mut self) -> bool {
        if self.detached {
            return false;
        }
        let state = self.state.trim().to_owned();
        let path = self.strategy_path.as_ref().map(|p| p.display().to_string());
        let (text, mon) = (&self.text, &self.mon);
        let Some(set) = self.variants.as_mut().filter(|s| s.state == state) else { return false };
        let Some(v) = set.active.and_then(|id| set.variants.iter_mut().find(|v| v.id == id)) else { return false };
        if v.strategy == *text && v.mon == *mon && v.strategy_path == path {
            return false;
        }
        v.strategy = text.clone();
        v.mon = mon.clone();
        v.strategy_path = path;
        v.modified = crate::issues::now();
        true
    }

    /// Keep edits in the variant being edited, written once they pause.
    pub(super) fn sync_variants(&mut self, ctx: &egui::Context) {
        if self.capture_editor() {
            self.variants_changed = Some(Instant::now());
        }
        if let Some(t) = self.variants_changed {
            if t.elapsed() >= Duration::from_millis(400) {
                self.save_variants();
            } else {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }
    }

    /// Write the variants now (before the editor is given something else).
    pub(super) fn flush_variants(&mut self) {
        self.capture_editor();
        if self.variants_changed.is_some() {
            self.save_variants();
        }
    }

    fn save_variants(&mut self) {
        self.variants_changed = None;
        if let Some(set) = &self.variants
            && let Err(e) = variants::save(set)
        {
            self.say(format!("Could not keep the variants: {e:#}"));
        }
        self.briefs.0 = None;
    }

    /// The battle has loaded: make sure it has its variants (the strategy in the editor is the
    /// first), and that they are for this battle.
    pub(super) fn settle_variants(&mut self) {
        let (Some(game), Some(p)) = (&self.game, &self.prepared) else { return };
        let state = self.state.trim().to_owned();
        let info = &p.info;
        let trainer = format!("{}:{}", info.trainer_class, info.trainer_id);
        let trainer_name = format!("{} {}", display_name(&info.class_name), display_name(&info.trainer_name));
        let battle = format!("{} L{} vs {trainer_name}", display_name(&info.me.species_name), info.me.level);
        let game = game.kind.title().to_string();
        if let Some(set) = &self.variants
            && set.state == state
            && !set.trainer.is_empty()
            && set.trainer != trainer
        {
            // The file now holds another battle: its old variants are kept aside, not used.
            variants::put_aside(set);
            self.variants = None;
            self.detached = false;
            self.say("This save state now holds another battle: its old variants were put aside");
        }
        if self.variants.as_ref().is_none_or(|s| s.state != state) {
            self.variants = Some(variants::new_for(&state));
            self.detached = false;
        }
        let first_name = self.strategy_path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned());
        let (text, path, mon, detached) = (self.text.clone(), self.strategy_path.as_ref().map(|p| p.display().to_string()), self.mon.clone(), self.detached);
        let set = self.variants.as_mut().unwrap();
        let mut changed = false;
        for (field, value) in [(&mut set.game, game), (&mut set.trainer, trainer), (&mut set.trainer_name, trainer_name), (&mut set.battle, battle)] {
            if *field != value {
                *field = value;
                changed = true;
            }
        }
        if set.variants.is_empty() && !detached {
            let name = first_name.unwrap_or_else(|| set.next_name());
            let id = set.add(&name, text, path, mon);
            set.active = Some(id);
            changed = true;
        }
        if changed {
            self.save_variants();
        }
    }

    /// A saved test or past result was opened: the variant it is, if one has its strategy and
    /// Pokémon; else it is edited apart from the variants.
    pub(super) fn match_variant(&mut self, state: &str) {
        self.variants = variants::load_for(state);
        self.renaming = None;
        self.picker = Picker::default();
        self.confirm_delete = None;
        self.others.0 = None;
        let found = self.variants.as_ref().and_then(|s| s.variants.iter().find(|v| v.strategy == self.text && v.mon == self.mon)).map(|v| v.id);
        match found {
            Some(id) => {
                self.variants.as_mut().unwrap().active = Some(id);
                self.detached = false;
            }
            None => self.detached = self.variants.as_ref().is_some_and(|s| !s.variants.is_empty()),
        }
    }

    /// The strategy just read into the editor (from `path`, named `name`) is this battle's
    /// variant: the one with the same text, or a new one.
    pub(super) fn take_editor_as_variant(&mut self, name: &str) {
        let path = self.strategy_path.as_ref().map(|p| p.display().to_string());
        let same = self.variants.as_ref().and_then(|s| s.variants.iter().find(|v| v.strategy == self.text)).map(|v| v.id);
        match same {
            Some(id) => {
                if let Some(v) = self.variants.as_mut().and_then(|s| s.get_mut(id)) {
                    v.strategy_path = path;
                }
                let n = self.variants.as_ref().and_then(|s| s.get(id)).map(|v| v.name.clone()).unwrap_or_default();
                self.activate_variant(id);
                self.say(format!("The variant \"{n}\" has this strategy: switched to it"));
            }
            None => {
                self.add_variant_from_editor(Some(name));
            }
        }
    }

    /// The editor as a new variant of the loaded battle (if it has variants), named `name` or
    /// "Variant N".
    pub(super) fn add_variant_from_editor(&mut self, name: Option<&str>) {
        if !self.has_variants() {
            return;
        }
        let (text, path, mon) = (self.text.clone(), self.strategy_path.as_ref().map(|p| p.display().to_string()), self.mon.clone());
        let set = self.variants.as_mut().unwrap();
        let name = name.map(str::to_owned).unwrap_or_else(|| set.next_name());
        let id = set.add(&name, text, path, mon);
        set.active = Some(id);
        let name = set.get(id).map(|v| v.name.clone()).unwrap_or_default();
        self.detached = false;
        self.test_name.clear();
        self.results = None;
        self.selected = None;
        self.save_variants();
        self.say(format!("New variant \"{name}\" for this battle (the others are kept)"));
    }

    /// "+ New": a fresh strategy, your Pokémon as the save state has it.
    fn new_variant(&mut self) {
        self.flush_variants();
        self.detached = true;
        self.text = self.starter_strategy();
        self.strategy_path = None;
        self.strategy_mtime = None;
        self.disk_conflict = false;
        self.dirty = true;
        self.put_aside = None;
        let had_mon = self.mon.take().is_some();
        self.mon_changed = None;
        mon_edit::save_for(self.state.trim(), None);
        self.revalidate();
        self.detached = false;
        self.add_variant_from_editor(None);
        if had_mon {
            self.load_setup();
        }
    }

    /// "Duplicate": the variant being edited, copied (not tied to its strategy file, so saving one
    /// does not change the other).
    fn duplicate_variant(&mut self) {
        self.flush_variants();
        let name = self.active_variant().map(|v| format!("{} copy", v.name));
        self.strategy_path = None;
        self.strategy_mtime = None;
        self.disk_conflict = false;
        self.dirty = true;
        self.add_variant_from_editor(name.as_deref());
    }

    /// "Duplicate ×N": `n` copies of the variant being edited, added after the others; the editor
    /// stays on the one copied. The copies are not tied to its strategy file.
    fn duplicate_variant_n(&mut self, n: u32) {
        self.flush_variants();
        let Some(v) = self.active_variant().cloned() else { return };
        let Some(set) = &mut self.variants else { return };
        let base = format!("{} copy", v.name);
        let copies = vec![(base, v.strategy.clone(), v.mon.clone()); n.max(1) as usize];
        set.add_batch(BatchKind::Copies, &format!("Copies of {}", v.name), String::new(), copies);
        self.save_variants();
        self.say(format!("Made {n} cop{} of \"{}\" (still editing it)", if n == 1 { "y" } else { "ies" }, v.name));
    }

    /// Variants made from a step's menu (3 Strategy): each strategy as a new variant, named for
    /// what it changes ("Withdraw x3"), with this one's Pokémon; the editor stays on this one.
    /// They are a batch, and the only ones ticked to compare. `against`: the enemy the step is for
    /// (empty: any).
    pub(super) fn add_swept_variants(&mut self, made: Vec<(String, String)>, against: &str) {
        self.flush_variants();
        if made.is_empty() {
            return;
        }
        let Some(v) = self.active_variant().cloned() else {
            self.say("Load a battle (and pick one of its variants) to make variants of a strategy");
            return;
        };
        let Some(set) = &mut self.variants else { return };
        let n = made.len();
        let name = variants::batch_name(&made[0].0, &made[n - 1].0);
        let about = if against.is_empty() { format!("from {}", v.name) } else { format!("against {against} · from {}", v.name) };
        let ids = set.add_batch(BatchKind::Step, &name, about, made.into_iter().map(|(label, text)| (label, text, v.mon.clone())).collect());
        set.compare_only(&ids);
        // The new group open, the others as they start out.
        self.picker = Picker::default();
        self.save_variants();
        self.say(format!("Made {n} variant{} of \"{}\" (still editing it), ticked to compare on 4 Test", if n == 1 { "" } else { "s" }, v.name));
    }

    fn delete_variant(&mut self, id: u64) {
        self.confirm_delete = None;
        let Some(set) = &mut self.variants else { return };
        if set.variants.len() < 2 {
            return;
        }
        let was_active = set.active == Some(id) && !self.detached;
        let name = set.get(id).map(|v| v.name.clone()).unwrap_or_default();
        set.remove(id);
        let next = set.active;
        self.save_variants();
        if was_active && let Some(n) = next {
            // The editor still holds the deleted one: not to be kept in the next.
            self.detached = true;
            self.activate_variant(n);
        }
        self.say(format!("Deleted the variant \"{name}\""));
    }

    /// Copy another battle's variants (the same trainer, another playthrough): their strategies,
    /// with your Pokémon as this save state has it.
    fn copy_variants_from(&mut self, file: &std::path::Path) {
        let Some(from) = variants::read_file(file) else {
            self.say("Could not read those variants");
            return;
        };
        let Some(set) = &mut self.variants else { return };
        if !from.variants.is_empty() {
            set.add_batch(BatchKind::Elsewhere, &from.source, from.battle.clone(), from.variants.iter().map(|v| (v.name.clone(), v.strategy.clone(), None)).collect());
        }
        self.save_variants();
        self.say(format!("Copied {} variant{} from {} (strategies only; your Pokémon as this save state has it)", from.variants.len(), if from.variants.len() == 1 { "" } else { "s" }, from.source));
    }

    /// Keep a finished run's numbers with its variant (this battle's, or another's on disk).
    pub(super) fn record_variant_result(&mut self, state: &str, id: u64, r: VariantResult) {
        match self.variants.as_mut().filter(|s| s.state == state) {
            Some(set) => {
                if let Some(v) = set.get_mut(id) {
                    v.last = Some(r);
                }
                self.save_variants();
            }
            None => variants::update(state, |s| {
                if let Some(v) = s.get_mut(id) {
                    v.last = Some(r);
                }
            }),
        }
    }

    /// Every save state with variants, by path (lower case), read again every few seconds.
    pub(super) fn variant_briefs(&mut self) -> &std::collections::HashMap<String, variants::Brief> {
        if self.briefs.0.is_none_or(|t| t.elapsed() > Duration::from_secs(3)) {
            self.briefs = (Some(Instant::now()), variants::briefs());
        }
        &self.briefs.1
    }

    // ---------------------------------------------------------------------------------------------
    // Comparing

    fn compare_until(&self) -> Until {
        if self.prefs.compare_until_clear { Until::Clear { cap: self.prefs.compare_cap.max(1) } } else { Until::Fixed(self.prefs.compare_runs.max(1)) }
    }

    /// Why nothing can be compared now (something else is running, no battle), if so.
    fn compare_busy(&self) -> Option<&'static str> {
        if let Some(c) = &self.compare {
            Some(match c.kind {
                Kind::Levels => "levels are being tested",
                Kind::Evs => "EVs are being tested",
                Kind::Pps => "PP values are being tested",
                Kind::Route => "the route is being tested",
                Kind::Variants => "a comparison is running",
            })
        } else if self.job.is_some() {
            Some("a run is in progress")
        } else if self.queue_running || self.queue_job.is_some() {
            Some("the queue is running (Queue)")
        } else if self.loading.is_some() || self.mon_changed.is_some() {
            Some("the battle is still being prepared")
        } else if self.prepared.is_none() {
            Some("choose a battle first (1 Load)")
        } else {
            None
        }
    }

    /// Why the variants cannot be compared now, if they cannot.
    fn compare_not_ready(&self) -> Option<&'static str> {
        let n = self.variants.as_ref().filter(|s| s.state == self.state.trim()).map(|s| s.to_compare().len()).unwrap_or(0);
        self.compare_busy().or((n < 2).then_some("tick at least two variants"))
    }

    /// Why the strategy cannot be tested across levels now, if it cannot.
    fn levels_not_ready(&self) -> Option<&'static str> {
        self.compare_busy().or(self.levels_base().is_none().then_some("this game cannot change your Pokémon's level"))
    }

    /// The variant to test against the one being edited across the same levels, if one is picked
    /// (and is still one of the battle's variants, and not the one being edited).
    fn levels_versus(&self) -> Option<&Variant> {
        let id = self.levels_vs?;
        let set = self.variants.as_ref().filter(|s| s.state == self.state.trim())?;
        set.get(id).filter(|v| self.active_variant().is_none_or(|a| a.id != v.id))
    }

    /// Your Pokémon as tested across levels: as edited (2 Configure), else as the save state has it.
    fn levels_base(&self) -> Option<MonConfig> {
        let lead = self.prepared.as_ref().and_then(|p| p.lead.clone())?;
        Some(self.mon.clone().unwrap_or(lead))
    }

    /// The levels to test, lowest first: as chosen, else five either side of your Pokémon's.
    fn levels_range(&self) -> (u8, u8) {
        let (a, b) = self.levels_entered();
        (a.min(b), a.max(b))
    }

    /// The "from" and "to" levels as the boxes show them: as chosen, else five either side of
    /// your Pokémon's. They can be the wrong way round while one is being typed in (see
    /// `levels_card`); [`Self::levels_range`] puts them in order.
    fn levels_entered(&self) -> (u8, u8) {
        let own = self.levels_base().map(|c| c.level).unwrap_or(50);
        let (a, b) = if self.levels == (0, 0) { (own.saturating_sub(5), own.saturating_add(5)) } else { self.levels };
        (a.clamp(1, 100), b.clamp(1, 100))
    }

    /// The variant being edited, by name (or the test's title when the editor holds none).
    fn levels_who(&self) -> String {
        self.active_variant().map(|v| v.name.clone()).unwrap_or_else(|| self.test_title())
    }

    /// Test the strategy being edited with your Pokémon at each level of the range: its stats
    /// worked out again for the level (moves, IVs, EVs, item and the rest as they are), every
    /// level on the same battles. With a second setup picked ([`Self::levels_versus`]), that
    /// variant too (its own strategy and Pokémon) at the same levels on the same battles, so the
    /// two can be compared level by level.
    fn start_levels(&mut self) {
        if self.levels_not_ready().is_some() {
            return;
        }
        self.flush_variants();
        self.save_prefs();
        let (Some(game), Some(base)) = (self.game.clone(), self.levels_base()) else { return };
        let lead = self.prepared.as_ref().and_then(|p| p.lead.clone());
        let (lo, hi) = self.levels_range();
        self.levels = (lo, hi);
        let until = Until::Fixed(self.prefs.levels_runs.max(1));
        let who = self.levels_who();
        let mut spec = self.current_spec();
        spec.name = who.clone();
        spec.runs = until.most();
        spec.use_ci = false;
        let versus = self.levels_versus().cloned();
        // Two setups: each level's name says whose it is ("Brave · Level 45").
        let named = |who: &str, level: u8| if versus.is_some() { format!("{who} · Level {level}") } else { format!("Level {level}") };
        let mut entries: Vec<compare::Entry> = (lo..=hi)
            .map(|level| {
                let mut spec = spec.clone();
                spec.mon = Some(at_level(&game, &base, level)).filter(|c| Some(c) != lead.as_ref());
                compare::Entry { id: level as u64, name: named(&who, level), spec, route: None }
            })
            .collect();
        if let Some(v) = &versus {
            // Its own strategy, and its Pokémon as the variant has it (else as the save state has
            // it), at each level.
            let Some(base) = v.mon.clone().or(lead.clone()) else { return };
            let mut spec = spec.clone();
            spec.name = v.name.clone();
            spec.strategy = v.strategy.clone();
            spec.strategy_path = v.strategy_path.clone();
            entries.extend((lo..=hi).map(|level| {
                let mut spec = spec.clone();
                spec.mon = Some(at_level(&game, &base, level)).filter(|c| Some(c) != lead.as_ref());
                compare::Entry { id: compare::VS + level as u64, name: named(&v.name, level), spec, route: None }
            }));
        }
        let n = (hi - lo) as usize + 1;
        let mut job = CompareJob::start(Kind::Levels, self.state.trim().to_owned(), entries, until, Some(game));
        job.subject = who.clone();
        match &versus {
            Some(v) => {
                job.versus = v.name.clone();
                self.compare = Some(job);
                self.say(format!("Testing {who} against {} at {n} levels ({lo}–{hi}): {}", v.name, until.text()));
            }
            None => {
                self.compare = Some(job);
                self.say(format!("Testing {who} at {n} levels ({lo}–{hi}): {}", until.text()));
            }
        }
    }

    /// The game's rules for your Pokémon (EV limits, DVs), once a battle is loaded.
    fn edit_rules(&self) -> Option<sim::edit::EditRules> {
        self.game.as_ref().map(|g| g.backend.edit_rules())
    }

    /// The stat tested across EVs: as last chosen, Special (4) for Sp. Def in Generations 1 and 2.
    fn ev_stat(&self) -> usize {
        let stat = (self.prefs.ev_stat as usize).min(5);
        if self.edit_rules().is_some_and(|r| r.uses_dvs()) && stat == 5 { 4 } else { stat }
    }

    /// The highest EV (or stat experience) the game keeps.
    fn ev_max(&self) -> u16 {
        self.edit_rules().map(|r| r.ev_max).unwrap_or(255)
    }

    /// The "from" and "to" EVs as the boxes show them: as chosen, else the whole range (0–252,
    /// the most that counts, from Generation 3 on; 0–65,535 stat experience before).
    fn evs_entered(&self) -> (u16, u16) {
        let max = self.ev_max();
        let (a, b) = self.evs.unwrap_or((0, if max == 255 { 252 } else { max }));
        (a.min(max), b.min(max))
    }

    /// The EVs to test, lowest first.
    fn evs_range(&self) -> (u16, u16) {
        let (a, b) = self.evs_entered();
        (a.min(b), a.max(b))
    }

    /// Why the strategy cannot be tested across EVs now, if it cannot.
    fn evs_not_ready(&self) -> Option<&'static str> {
        self.compare_busy().or(self.levels_base().is_none().then_some("this game cannot change your Pokémon's EVs"))
    }

    /// Test the strategy being edited with one stat's EVs (stat experience in Generations 1 and 2)
    /// at each value of the range, in steps of 4 (see [`ev_values`]): the stats worked out again
    /// for each (the level, moves, IVs, other EVs and the rest as they are), every value on the
    /// same battles.
    fn start_evs(&mut self) {
        if self.evs_not_ready().is_some() {
            return;
        }
        self.flush_variants();
        self.save_prefs();
        let (Some(game), Some(base)) = (self.game.clone(), self.levels_base()) else { return };
        let dvs = game.backend.edit_rules().uses_dvs();
        let lead = self.prepared.as_ref().and_then(|p| p.lead.clone());
        let stat = self.ev_stat();
        let (lo, hi) = self.evs_range();
        self.evs = Some((lo, hi));
        let until = Until::Fixed(self.prefs.evs_runs.max(1));
        let who = self.levels_who();
        let (short, _) = ev_stat_name(stat, dvs);
        let unit = ev_unit(dvs);
        let mut spec = self.current_spec();
        spec.name = who.clone();
        spec.runs = until.most();
        spec.use_ci = false;
        let entries: Vec<compare::Entry> = ev_values(dvs, lo, hi)
            .into_iter()
            .map(|v| {
                let mut spec = spec.clone();
                spec.mon = Some(at_ev(&game, &base, stat, v)).filter(|c| Some(c) != lead.as_ref());
                compare::Entry { id: v as u64, name: format!("{v} {short} {unit}"), spec, route: None }
            })
            .collect();
        let n = entries.len();
        let mut job = CompareJob::start(Kind::Evs, self.state.trim().to_owned(), entries, until, Some(game));
        job.subject = who.clone();
        job.stat = short.to_owned();
        self.compare = Some(job);
        self.say(format!("Testing {who} at {n} {short} {unit} values ({lo}–{hi}): {}", until.text()));
    }

    /// The move tested across PP, by its slot: as last chosen, else the first one there is.
    fn pp_slot(&self) -> usize {
        let moves = self.levels_base().map(|c| c.moves).unwrap_or_default();
        Some(self.pp_slot).filter(|&k| k < 4 && moves[k] != 0).or_else(|| moves.iter().position(|&m| m != 0)).unwrap_or(0)
    }

    /// The tested move's own PP (without PP Ups), and what your Pokémon has of it now.
    fn pp_of_move(&self) -> (u8, u8) {
        let (Some(game), Some(base)) = (&self.game, self.levels_base()) else { return (0, 0) };
        let k = self.pp_slot();
        (game.data.moves.get(base.moves[k] as usize).map(|m| m.pp).unwrap_or(0), base.pp[k])
    }

    /// The most PP the tested move can start with: its own with three PP Ups (or what it has, if
    /// 2 Configure gives it more).
    fn pp_max(&self) -> u8 {
        let (own, now) = self.pp_of_move();
        self.edit_rules().map(|r| r.pp_max(own)).unwrap_or(own).max(now)
    }

    /// The "from" and "to" PP as the boxes show them: as chosen, else from none to the move's full
    /// PP (what your Pokémon has, if PP Ups make that more).
    fn pps_entered(&self) -> (u8, u8) {
        let (own, now) = self.pp_of_move();
        let max = self.pp_max();
        let (a, b) = self.pps.unwrap_or((0, own.max(now)));
        (a.min(max), b.min(max))
    }

    /// The PP to test, lowest first.
    fn pps_range(&self) -> (u8, u8) {
        let (a, b) = self.pps_entered();
        (a.min(b), a.max(b))
    }

    /// Why the strategy cannot be tested across PP now, if it cannot.
    fn pps_not_ready(&self) -> Option<&'static str> {
        self.compare_busy().or(self.levels_base().is_none().then_some("this game cannot change your Pokémon's PP"))
    }

    /// Test the strategy being edited with one move starting the battle at each PP of the range
    /// (the other moves' PP and the rest as they are), every value on the same battles.
    fn start_pps(&mut self) {
        if self.pps_not_ready().is_some() {
            return;
        }
        self.flush_variants();
        self.save_prefs();
        let (Some(game), Some(base)) = (self.game.clone(), self.levels_base()) else { return };
        let lead = self.prepared.as_ref().and_then(|p| p.lead.clone());
        let slot = self.pp_slot();
        let (lo, hi) = self.pps_range();
        self.pps = Some((lo, hi));
        let until = Until::Fixed(self.prefs.pps_runs.max(1));
        let who = self.levels_who();
        let mv = display_name(game.data.move_name(base.moves[slot]));
        let mut spec = self.current_spec();
        spec.name = who.clone();
        spec.runs = until.most();
        spec.use_ci = false;
        let entries: Vec<compare::Entry> = (lo..=hi)
            .map(|pp| {
                let mut spec = spec.clone();
                let mut mon = base.clone();
                mon.pp[slot] = pp;
                spec.mon = Some(mon).filter(|c| Some(c) != lead.as_ref());
                compare::Entry { id: pp as u64, name: format!("{pp} {mv} PP"), spec, route: None }
            })
            .collect();
        let n = entries.len();
        let mut job = CompareJob::start(Kind::Pps, self.state.trim().to_owned(), entries, until, Some(game));
        job.subject = who.clone();
        job.stat = mv.clone();
        self.compare = Some(job);
        self.say(format!("Testing {who} at {n} {mv} PP values ({lo}–{hi}): {}", until.text()));
    }

    fn start_compare(&mut self) {
        if self.compare_not_ready().is_some() {
            return;
        }
        self.flush_variants();
        self.save_prefs();
        let until = self.compare_until();
        let base = self.current_spec();
        let Some(set) = &self.variants else { return };
        let entries: Vec<compare::Entry> = set
            .to_compare()
            .into_iter()
            .map(|v| {
                let mut spec = base.clone();
                spec.name = v.name.clone();
                spec.strategy = v.strategy.clone();
                spec.strategy_path = v.strategy_path.clone();
                spec.mon = v.mon.clone();
                spec.runs = until.most();
                spec.use_ci = false;
                compare::Entry { id: v.id, name: v.name.clone(), spec, route: None }
            })
            .collect();
        let n = entries.len();
        self.compare = Some(CompareJob::start(Kind::Variants, set.state.clone(), entries, until, self.game.clone()));
        self.say(format!("Comparing {n} variants: {}", until.text()));
    }

    /// Pick up a finished comparison: its numbers go with the variants.
    pub(super) fn poll_compare(&mut self, ctx: &egui::Context) {
        let Some(job) = &mut self.compare else { return };
        if !job.is_finished() {
            ctx.request_repaint_after(Duration::from_millis(250));
            return;
        }
        let (state, kind, subject, stat) = (job.state.clone(), job.kind, job.subject.clone(), job.stat.clone());
        let result = job.take();
        self.compare = None;
        self.last_scan = None;
        match result {
            Ok(f) if kind == Kind::Route => {
                self.say(f.comparison.verdict.clone());
                self.finish_route_test(f.comparison);
            }
            Ok(f) => {
                // Two setups: the line on how they compare.
                let verdict = f.versus.as_ref().map(|b| b.verdict.clone()).unwrap_or_else(|| f.comparison.verdict.clone());
                let apply = |s: &mut variants::VariantSet| {
                    if kind == Kind::Levels {
                        s.levels = Some(variants::Comparison { subject: subject.clone(), ..f.comparison.clone() });
                        s.levels_vs = f.versus.clone();
                        return;
                    }
                    if kind == Kind::Evs {
                        s.evs = Some(variants::Comparison { subject: subject.clone(), stat: stat.clone(), ..f.comparison.clone() });
                        return;
                    }
                    if kind == Kind::Pps {
                        s.pps = Some(variants::Comparison { subject: subject.clone(), stat: stat.clone(), ..f.comparison.clone() });
                        return;
                    }
                    for (id, r) in &f.results {
                        if let Some(v) = s.get_mut(*id) {
                            v.last = Some(r.clone());
                        }
                    }
                    s.comparison = Some(f.comparison.clone());
                };
                match self.variants.as_mut().filter(|s| s.state == state) {
                    Some(set) => {
                        apply(set);
                        self.save_variants();
                    }
                    None => variants::update(&state, apply),
                }
                self.say(verdict);
            }
            Err(e) => {
                let what = match kind {
                    Kind::Levels => "test across levels",
                    Kind::Evs => "test across EVs",
                    Kind::Pps => "test across PP",
                    Kind::Route => "route test",
                    Kind::Variants => "comparison",
                };
                self.say(format!("The {what} did not finish: {e:#}"));
            }
        }
    }

    // ---------------------------------------------------------------------------------------------
    // Drawing

    fn do_acts(&mut self, acts: Vec<Act>) {
        for a in acts {
            match a {
                Act::Switch(id) => self.activate_variant(id),
                Act::New => self.new_variant(),
                Act::Duplicate => self.duplicate_variant(),
                Act::DuplicateN(n) => self.duplicate_variant_n(n),
                Act::StartRename(id) => {
                    let name = self.variants.as_ref().and_then(|s| s.get(id)).map(|v| v.name.clone()).unwrap_or_default();
                    self.renaming = Some((id, name));
                }
                Act::Rename(id, name) => {
                    self.renaming = None;
                    if let Some(set) = &mut self.variants {
                        set.rename(id, &name);
                    }
                    self.save_variants();
                }
                Act::CancelRename => self.renaming = None,
                Act::AskDelete(id) => self.confirm_delete = Some(id),
                Act::Delete(id) => self.delete_variant(id),
                Act::CancelDelete => self.confirm_delete = None,
                Act::CopyFrom(f) => self.copy_variants_from(&f),
                Act::SaveDetached => {
                    let name = (!self.test_name.trim().is_empty()).then(|| self.test_name.trim().to_owned());
                    self.detached = false;
                    self.add_variant_from_editor(name.as_deref());
                }
                Act::BackToVariants => {
                    if let Some(id) = self.variants.as_ref().and_then(|s| s.current()).map(|v| v.id) {
                        self.activate_variant(id);
                    }
                }
                Act::GoCompare => self.screen = Screen::Test,
                Act::RenameBatch(id, name) => {
                    if let Some(b) = self.variants.as_mut().and_then(|s| s.batches.iter_mut().find(|b| b.id == id)).filter(|_| !name.trim().is_empty()) {
                        b.name = name.trim().to_owned();
                    }
                    self.save_variants();
                }
                Act::Include(ids, on) => {
                    for v in self.variants.iter_mut().flat_map(|s| &mut s.variants).filter(|v| ids.contains(&v.id)) {
                        v.skip_compare = !on;
                    }
                    self.save_variants();
                }
                Act::IncludeOnly(ids) => {
                    if let Some(set) = &mut self.variants {
                        set.compare_only(&ids);
                    }
                    self.save_variants();
                }
                Act::Compare => self.start_compare(),
                Act::TestLevels => self.start_levels(),
                Act::TestEvs => self.start_evs(),
                Act::TestPps => self.start_pps(),
                Act::StopCompare => {
                    if let Some(c) = &self.compare {
                        c.stop();
                    }
                }
                Act::OpenResult(dir) => match library::read_meta(&dir) {
                    Some(m) if self.job.is_none() => self.open_result(&m),
                    Some(_) => self.say("Wait for the run to finish (or stop it) before opening another result"),
                    None => self.say("That result is no longer on disk (History)"),
                },
                Act::ExportLevelsGraphic => self.export_graphic(super::graphics_ui::Graphic::Levels),
                Act::ExportEvsGraphic => self.export_graphic(super::graphics_ui::Graphic::Evs),
                Act::ExportPpsGraphic => self.export_graphic(super::graphics_ui::Graphic::Pps),
                Act::ExportVariantsGraphic => self.export_graphic(super::graphics_ui::Graphic::Variants),
            }
        }
    }

    /// The battle's variants, across the top of 2 Configure and 3 Strategy: a dropdown listing them
    /// with their latest win rates (pick one to switch to it), and New, Duplicate, Rename, Delete,
    /// Copy from, Compare.
    pub(super) fn variant_bar(&mut self, ui: &mut egui::Ui) {
        let state = self.state.trim().to_owned();
        let Some(set) = self.variants.as_ref().filter(|s| s.state == state && !s.variants.is_empty()) else { return };
        let mut acts = Vec::new();
        let active = if self.detached { None } else { set.active };
        let (game, trainer) = (set.game.clone(), set.trainer.clone());
        if self.others.0.is_none_or(|t| t.elapsed() > Duration::from_secs(5)) {
            self.others = (Some(Instant::now()), variants::others(&game, &trainer, &state));
        }
        let set = self.variants.as_ref().unwrap();
        let others = &self.others.1;
        let compare_n = set.to_compare().len();
        let mut renaming = self.renaming.clone();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            theme::caption(ui, "Variants");
            if let Some((id, name)) = renaming.as_mut() {
                let id = *id;
                let r = ui.add(theme::text_field(name).desired_width(220.0));
                if !r.has_focus() && !r.lost_focus() {
                    r.request_focus();
                }
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
                if enter || ui.add(theme::ghost("OK").small()).clicked() {
                    acts.push(Act::Rename(id, name.clone()));
                } else if escape || ui.add(theme::ghost("Cancel").small()).clicked() {
                    acts.push(Act::CancelRename);
                }
            } else {
                match variant_dropdown(ui, set, active) {
                    Some(Picked::Switch(id)) => acts.push(Act::Switch(id)),
                    Some(Picked::Rename(id, name)) => acts.push(Act::Rename(id, name)),
                    None => {}
                }
            }
            ui.add_space(4.0);
            if ui.add(theme::dashed("+ New")).on_hover_text("A fresh strategy for this battle as another variant, your Pokémon as the save state has it").clicked() {
                acts.push(Act::New);
            }
            // One Duplicate button; several copies at once are in the "…" menu beside it (two
            // Duplicate buttons side by side read as the same thing twice).
            if active.is_some() && ui.add(theme::ghost("Duplicate")).on_hover_text("A copy of this variant to change (several at once: the … menu)").clicked() {
                acts.push(Act::Duplicate);
            }
            if let Some(id) = active {
                // How many copies, remembered while the app is open.
                let count_id = egui::Id::new("duplicate-n-count");
                let mut count: u32 = ui.data(|d| d.get_temp(count_id)).unwrap_or(2);
                theme::menu_button(ui, theme::ghost("…").small(), |ui| {
                    ui.label(egui::RichText::new("Several copies of this variant (you stay on this one)").size(12.0).color(theme::MUTED));
                    ui.horizontal(|ui| {
                        let mut n = count as i64;
                        if theme::stepper(ui, &mut n, 1..=50, "", "") {
                            count = n as u32;
                        }
                        let label = format!("Make {count} cop{}", if count == 1 { "y" } else { "ies" });
                        if ui.add(theme::ghost(&label)).clicked() {
                            acts.push(Act::DuplicateN(count));
                            ui.close();
                        }
                    });
                    ui.separator();
                    if ui.button("Rename").clicked() {
                        acts.push(Act::StartRename(id));
                        ui.close();
                    }
                    if ui.add_enabled(set.variants.len() > 1, egui::Button::new("Delete…")).on_disabled_hover_text("A battle keeps at least one variant").clicked() {
                        acts.push(Act::AskDelete(id));
                        ui.close();
                    }
                    ui.separator();
                    ui.label(egui::RichText::new("Copy variants from the same trainer in").size(12.0).color(theme::MUTED));
                    if others.is_empty() {
                        ui.label(egui::RichText::new("(no other playthrough has any)").size(12.0).color(theme::FAINT));
                    }
                    for (label, file, n) in others {
                        if ui.button(format!("{label}  ({n})")).on_hover_text("Their strategies are added as variants here; your Pokémon stays as this save state has it").clicked() {
                            acts.push(Act::CopyFrom(file.clone()));
                            ui.close();
                        }
                    }
                })
                .on_hover_text("Several copies, rename, delete, copy from another playthrough");
                ui.data_mut(|d| d.insert_temp(count_id, count));
            }
            ui.add_space(8.0);
            // Always there (issue #53): 4 Test also tests one strategy across levels, which needs
            // only the one variant.
            let b = ui.add(theme::ghost(&format!("Compare ({compare_n})")));
            let tip = if set.variants.len() >= 2 {
                "Test the variants against each other on the same battles, or this one across levels (4 Test)"
            } else {
                "Test this strategy across levels (4 Test); add a second variant to compare them"
            };
            if b.on_hover_text(tip).clicked() {
                acts.push(Act::GoCompare);
            }
        });
        if let Some(id) = self.confirm_delete {
            let name = set.get(id).map(|v| v.name.clone()).unwrap_or_default();
            egui::Frame::new().fill(theme::BAD_BG).corner_radius(2).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(format!("Delete the variant \"{name}\"? Its strategy file (if saved) stays on disk.")).size(12.5).color(theme::BAD));
                    if ui.add(theme::danger("Delete")).clicked() {
                        acts.push(Act::Delete(id));
                    }
                    if ui.add(theme::ghost("Cancel").small()).clicked() {
                        acts.push(Act::CancelDelete);
                    }
                });
            });
        }
        if self.detached {
            let back = set.current().map(|v| v.name.clone()).unwrap_or_default();
            egui::Frame::new().fill(theme::WARN_BG).corner_radius(2).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Opened from a saved test or result: none of this battle's variants, and edits here are not kept in one.").size(12.5).color(theme::WARN));
                    if ui.add(theme::ghost("Save as a new variant").small()).clicked() {
                        acts.push(Act::SaveDetached);
                    }
                    if ui.add(theme::ghost(&format!("Back to \"{back}\"")).small()).clicked() {
                        acts.push(Act::BackToVariants);
                    }
                });
            });
        }
        // The name typed so far (a rename finished or cancelled below clears it).
        self.renaming = renaming;
        self.do_acts(acts);
    }

    /// 4 Test: compare the battle's variants on the same battles, and the last comparison.
    pub(super) fn compare_card(&mut self, ui: &mut egui::Ui) {
        let state = self.state.trim().to_owned();
        let mut acts = Vec::new();
        let why = self.compare_not_ready();
        let until = self.compare_until();
        let threads = self.threads;
        let live = self.compare.as_ref().filter(|c| c.kind == Kind::Variants).map(|c| (c.live.lock().unwrap().clone(), c.started.elapsed(), c.stopped()));
        let mut until_clear = self.prefs.compare_until_clear;
        let (mut runs, mut cap) = (self.prefs.compare_runs, self.prefs.compare_cap);
        let presets = super::run_presets(self.mode);
        let editing = self.active_variant().map(|v| v.id);
        theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Compare variants").bold().size(13.0));
                ui.label(egui::RichText::new("every variant of this battle on the same battles (the same seed), side by side").size(12.0).color(theme::FAINT));
            });
            let Some(set) = self.variants.as_ref().filter(|s| s.state == state && !s.variants.is_empty()) else {
                ui.label(egui::RichText::new("Load a battle first (1 Load). Its variants show on 2 Configure and 3 Strategy.").color(theme::FAINT));
                return;
            };
            if set.variants.len() < 2 {
                ui.label(egui::RichText::new("This battle has one variant. Add another with + New or Duplicate (2 Configure or 3 Strategy) to compare them.").color(theme::MUTED));
                return;
            }
            ui.add_space(4.0);
            ui.add_enabled_ui(live.is_none(), |ui| variant_picker(ui, set, editing, &mut self.picker, &mut acts));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                theme::caption(ui, "Run");
                let items = [("Until a clear winner".to_string(), until_clear), ("A set number".to_string(), !until_clear)];
                if let Some(i) = theme::segmented(ui, &items) {
                    until_clear = i == 0;
                }
                if until_clear {
                    ui.label("at most");
                    ui.add(egui::DragValue::new(&mut cap).range(100..=1_000_000).speed(50));
                    ui.label("battles each");
                } else {
                    runs_picker(ui, &mut runs, &presets, true);
                    ui.label("battles each");
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if live.is_some() {
                        if ui.add(theme::danger("■  Stop").big()).on_hover_text("Esc · the battles so far are kept and compared").clicked() {
                            acts.push(Act::StopCompare);
                        }
                    } else {
                        let n = set.to_compare().len();
                        let b = ui.add_enabled(why.is_none(), theme::run(&format!("▶  Compare {n} variants")));
                        let b = match why {
                            Some(w) => b.on_disabled_hover_text(w),
                            None => b.on_hover_text(format!("{}; the RNG, seed, threads and turbo from the run settings above", until.text())),
                        };
                        if b.clicked() {
                            acts.push(Act::Compare);
                        }
                    }
                });
            });
            ui.label(
                egui::RichText::new(if until_clear {
                    format!(
                        "Runs in rounds ({} battles each, then longer ones), and stops once the best is better than every other beyond chance (99%, judged on the battles that went differently for the two), or at the cap.",
                        compare::round_size(threads)
                    )
                } else {
                    "One variant plays all its battles, then the next plays the same ones; at the end, the best is checked against each other (95%, judged on the battles that went differently for the two).".to_string()
                })
                .size(12.0)
                .color(theme::FAINT),
            );
            ui.add_space(8.0);

            if let Some((live, elapsed, stopping)) = &live {
                live_view(ui, "compare-live", "Variant", live, *elapsed, *stopping);
                ui.ctx().request_repaint_after(Duration::from_millis(250));
            } else if let Some(c) = &set.comparison {
                let color = if c.winner.is_some() { theme::GOOD } else { theme::WARN };
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&c.verdict).bold().color(color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::ghost("Export graphic…")).on_hover_text("The variants ranked, as a Scott's Thoughts graphic (1920 x 1080 png)").clicked() {
                            acts.push(Act::ExportVariantsGraphic);
                        }
                    });
                });
                ui.label(egui::RichText::new(format!("{} · {}", c.settings, crate::issues::ago(&c.finished))).size(12.0).color(theme::FAINT)).on_hover_text(crate::issues::pretty_time(&c.finished));
                ui.add_space(4.0);
                egui::Grid::new("compare-last").striped(true).num_columns(8).spacing([14.0, 5.0]).show(ui, |ui| {
                    for h in ["Variant", "Battles", "Win rate", "95% CI", "Against the best", "Loses most to", "Most losses by", ""] {
                        ui.label(egui::RichText::new(h).size(12.0).color(theme::MUTED));
                    }
                    ui.end_row();
                    let mut rows: Vec<&variants::CompareRow> = c.rows.iter().collect();
                    rows.sort_by(|a, b| {
                        let rate = |r: &variants::CompareRow| r.result.as_ref().map(|x| x.win_rate).unwrap_or(-1.0);
                        rate(b).total_cmp(&rate(a))
                    });
                    for row in rows {
                        let winner = c.winner == Some(row.id);
                        let name = if winner { format!("★ {}", row.name) } else { row.name.clone() };
                        let changed = set.get(row.id).zip(row.result.as_ref()).is_some_and(|(v, r)| v.strategy != r.strategy || v.mon != r.mon);
                        let gone = set.get(row.id).is_none();
                        let r = ui.label(egui::RichText::new(name).bold().color(if winner { theme::GOOD } else { theme::TEXT }));
                        if gone {
                            r.on_hover_text("This variant has been deleted since");
                        } else if changed {
                            r.on_hover_text("Changed since this comparison");
                        }
                        match (&row.result, &row.error) {
                            (Some(res), _) => {
                                ui.label(egui::RichText::new(library::group(res.battles)).monospace());
                                ui.label(egui::RichText::new(format!("{:.1}%", res.win_rate * 100.0)).bold());
                                ui.label(egui::RichText::new(format!("{:.1} – {:.1}", res.ci_low * 100.0, res.ci_high * 100.0)).size(12.5).color(theme::MUTED));
                                let vs = if row.vs_best.contains("clearly") { theme::BAD } else { theme::MUTED };
                                ui.label(egui::RichText::new(&row.vs_best).size(12.5).color(if row.vs_best == "best" { theme::GOOD } else { vs }));
                                ui.label(egui::RichText::new(&res.top_foe).size(12.5).color(theme::TEXT2));
                                ui.label(egui::RichText::new(&res.top_cause).size(12.5).color(theme::TEXT2));
                                if !res.dir.as_os_str().is_empty() && ui.add(theme::ghost("Results").small()).on_hover_text("Open its battles under 5 Results (switches to this variant)").clicked() {
                                    acts.push(Act::OpenResult(res.dir.clone()));
                                }
                            }
                            (None, Some(e)) => {
                                ui.label(egui::RichText::new("could not run").color(theme::BAD)).on_hover_text(e);
                                for _ in 0..6 {
                                    ui.label("");
                                }
                            }
                            (None, None) => {
                                ui.label(egui::RichText::new("no battles").color(theme::FAINT));
                                for _ in 0..6 {
                                    ui.label("");
                                }
                            }
                        }
                        ui.end_row();
                    }
                });
            } else {
                ui.label(egui::RichText::new("Not compared yet.").color(theme::FAINT));
            }
        });
        if until_clear != self.prefs.compare_until_clear || runs != self.prefs.compare_runs || cap != self.prefs.compare_cap {
            self.prefs.compare_until_clear = until_clear;
            self.prefs.compare_runs = runs;
            self.prefs.compare_cap = cap;
            self.prefs.save();
        }
        self.do_acts(acts);
    }

    /// The status strip while comparing.
    pub(super) fn compare_status(&self, ui: &mut egui::Ui) -> bool {
        let Some(c) = &self.compare else { return false };
        let live = c.live.lock().unwrap().clone();
        let levels = c.kind != Kind::Variants;
        ui.label(
            egui::RichText::new(match c.kind {
                Kind::Levels if !c.versus.is_empty() => format!("Testing levels: {} vs {}", c.subject, c.versus),
                Kind::Levels => "Testing levels".to_owned(),
                Kind::Evs => "Testing EVs".to_owned(),
                Kind::Pps => "Testing PP".to_owned(),
                Kind::Route => "Testing the route".to_owned(),
                Kind::Variants => "Comparing".to_owned(),
            })
            .bold(),
        );
        let done: u64 = live.rows.iter().map(|r| r.done).sum();
        let total = live.most * live.rows.iter().filter(|r| r.error.is_none()).count() as u64;
        ui.add_sized([160.0, 8.0], egui::ProgressBar::new(done as f32 / total.max(1) as f32).desired_height(8.0).fill(theme::accent()).corner_radius(2));
        ui.label(egui::RichText::new(&live.phase).size(13.0).color(theme::MUTED));
        for r in live.rows.iter().filter(|r| r.error.is_none() && !levels) {
            ui.label(egui::RichText::new(format!("{} {:.1}%", r.name, r.wins as f64 * 100.0 / r.decided.max(1) as f64)).size(13.0));
        }
        theme::end_hint(ui, "Esc stops · battles so far are kept");
        ui.ctx().request_repaint_after(Duration::from_millis(250));
        true
    }

    /// 4 Test: the strategy being edited at each level of a range, and the last such test.
    pub(super) fn levels_card(&mut self, ui: &mut egui::Ui) {
        let state = self.state.trim().to_owned();
        let mut acts = Vec::new();
        let why = self.levels_not_ready();
        let base = self.levels_base();
        let lead = self.prepared.as_ref().and_then(|p| p.lead.clone());
        let (mut lo, mut hi) = self.levels_entered();
        let (lo_was, hi_was) = (lo, hi);
        let mut runs = self.prefs.levels_runs;
        let presets = super::run_presets(self.mode);
        let mut target = self.prefs.levels_target;
        let who = self.levels_who();
        let split = self.game.as_ref().is_none_or(|g| g.backend.edit_rules().split_special);
        let text = self.text.clone();
        let live = self.compare.as_ref().filter(|c| c.kind == Kind::Levels).map(|c| (c.live.lock().unwrap().clone(), c.started.elapsed(), c.stopped()));
        // A second setup to test against this one: any other variant of the battle.
        let active_id = self.active_variant().map(|v| v.id);
        let others: Vec<(u64, String)> = self.variants.as_ref().filter(|s| s.state == state).map(|s| s.variants.iter().filter(|v| Some(v.id) != active_id).map(|v| (v.id, v.name.clone())).collect()).unwrap_or_default();
        let versus = self.levels_versus().map(|v| v.name.clone());
        let mut vs_pick = self.levels_versus().map(|v| v.id);
        let vs_was = vs_pick;
        theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Across levels").bold().size(13.0));
                ui.label(egui::RichText::new("one strategy with your Pokémon at each level of a range, its stats worked out again for each, every level on the same battles").size(12.0).color(theme::FAINT));
            });
            let Some(base) = &base else {
                ui.label(egui::RichText::new(if self.prepared.is_none() { "Load a battle first (1 Load)." } else { "This game cannot change your Pokémon's level." }).color(theme::FAINT));
                return;
            };
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::caption(ui, "Levels");
                // Levels step one at a time, as on 2 Configure: steppers.
                let level = |ui: &mut egui::Ui, v: &mut u8| {
                    let mut n = *v as i64;
                    let stepped = ui.add_enabled_ui(live.is_none(), |ui| theme::stepper_state(ui, &mut n, 1..=100, "", "")).inner;
                    *v = n as u8;
                    stepped
                };
                ui.label("from");
                let a = level(ui, &mut lo);
                ui.label("to");
                let b = level(ui, &mut hi);
                // Keep the lowest at or below the highest: the box changed last keeps its number
                // and the other moves to it. Never while either box is being typed in, so the
                // box you are typing in, and the one you just left, keep what you typed (typing
                // 80 in "to" used to go through 8 and pull "from" down with it).
                let last_id = egui::Id::new("levels-to-changed-last");
                if a.changed || b.changed {
                    ui.data_mut(|d| d.insert_temp(last_id, b.changed));
                }
                if lo > hi && !a.typing && !b.typing {
                    if ui.data(|d| d.get_temp::<bool>(last_id)).unwrap_or(false) {
                        lo = hi;
                    } else {
                        hi = lo;
                    }
                    ui.ctx().request_repaint();
                }
                ui.label(egui::RichText::new(format!("(yours is level {})", base.level)).size(12.0).color(theme::FAINT));
                ui.add_space(12.0);
                theme::caption(ui, "Battles");
                runs_picker(ui, &mut runs, &presets, live.is_none());
                ui.label("at each level");
                ui.add_space(12.0);
                theme::caption(ui, "Target");
                ui.add(egui::DragValue::new(&mut target).range(1..=100).suffix("%"))
                    .on_hover_text("The win rate you are aiming for: the graphic picks out in green the first level that reaches it, and draws its line there");
                ui.add_space(12.0);
                theme::caption(ui, "Against");
                if others.is_empty() {
                    ui.label(egui::RichText::new("add a second variant to test two setups against each other").size(12.0).color(theme::FAINT));
                } else {
                    let shown = vs_pick.and_then(|id| others.iter().find(|(i, _)| *i == id)).map(|(_, n)| n.clone()).unwrap_or_else(|| "nothing (this one alone)".into());
                    ui.add_enabled_ui(live.is_none(), |ui| {
                        egui::ComboBox::from_id_salt("levels-versus")
                            .selected_text(shown)
                            .width(200.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut vs_pick, None, "nothing (this one alone)");
                                for (id, name) in &others {
                                    ui.selectable_value(&mut vs_pick, Some(*id), name.as_str());
                                }
                            })
                            .response
                            .on_hover_text("Another variant (its own strategy and Pokémon: a different nature, say) to test at the same levels on the same battles, for a head-to-head at each level");
                    });
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if live.is_some() {
                        if ui.add(theme::danger("■  Stop").big()).on_hover_text("Esc · the battles so far are kept").clicked() {
                            acts.push(Act::StopCompare);
                        }
                    } else {
                        // In order: the two can be the wrong way round while one is typed in.
                        let n = lo.max(hi) - lo.min(hi) + 1;
                        let setups: u64 = if vs_pick.is_some() { 2 } else { 1 };
                        let label = format!("▶  Test {n} level{}{}", if n == 1 { "" } else { "s" }, if setups == 2 { " × 2" } else { "" });
                        let b = ui.add_enabled(why.is_none(), theme::run(&label));
                        let b = match why {
                            Some(w) => b.on_disabled_hover_text(w),
                            None => b.on_hover_text(format!("{} battles in all; the RNG, seed, threads and turbo from the run settings above", library::group(setups * n as u64 * runs.max(1)))),
                        };
                        if b.clicked() {
                            acts.push(Act::TestLevels);
                        }
                    }
                });
            });
            let kept = if split { "IVs, EVs" } else { "DVs, stat exp" };
            let about = match &versus {
                Some(other) => format!(
                    "Tests {who} against {other}: each with its own strategy and Pokémon (nature, moves, {kept}, item and the rest kept), with the stats for each level, both on the same battles."
                ),
                None => format!("Tests {who}: its strategy, and your Pokémon as 2 Configure has it (moves, {kept}, item and the rest kept), with the stats for each level."),
            };
            ui.label(egui::RichText::new(about).size(12.0).color(theme::FAINT));
            ui.add_space(8.0);

            let set = self.variants.as_ref().filter(|s| s.state == state);
            if let Some((live, elapsed, stopping)) = &live {
                live_view(ui, "levels-live", "Level", live, *elapsed, *stopping);
                ui.ctx().request_repaint_after(Duration::from_millis(250));
            } else if let (Some(a), Some(b)) = (set.and_then(|s| s.levels.as_ref()), set.and_then(|s| s.levels_vs.as_ref())) {
                versus_view(ui, a, b, lead.as_ref(), split, &mut acts);
            } else if let Some(c) = set.and_then(|s| s.levels.as_ref()) {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&c.verdict).bold().color(theme::GOOD));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(theme::ghost("Export graphic…"))
                            .on_hover_text("The win rate at each level as a Scott's Thoughts graphic (1920 x 1080 png)")
                            .clicked()
                        {
                            acts.push(Act::ExportLevelsGraphic);
                        }
                    });
                });
                ui.label(egui::RichText::new(format!("{} · {}", c.settings, crate::issues::ago(&c.finished))).size(12.0).color(theme::FAINT)).on_hover_text(crate::issues::pretty_time(&c.finished));
                let changed = c.rows.iter().filter_map(|r| r.result.as_ref()).any(|r| r.strategy != text || r.mon.as_ref().or(lead.as_ref()).is_some_and(|m| !same_but_level(m, base)));
                if changed {
                    ui.label(egui::RichText::new("The strategy or your Pokémon has changed since this test.").size(12.0).color(theme::WARN));
                }
                ui.add_space(4.0);
                let stat_names = if split { "HP / Atk / Def / Spe / SpA / SpD" } else { "HP / Atk / Def / Spe / Spc" };
                egui::Grid::new("levels-last").striped(true).num_columns(10).spacing([14.0, 5.0]).show(ui, |ui| {
                    for h in ["Level", "Stats", "Battles", "Win rate", "", "95% CI", "Win time", "Loss time", "Loses most to", ""] {
                        let r = ui.label(egui::RichText::new(h).size(12.0).color(theme::MUTED));
                        match h {
                            "Stats" => {
                                r.on_hover_text(stat_names);
                            }
                            "Win time" | "Loss time" => {
                                r.on_hover_text(TIME_HINT);
                            }
                            _ => {}
                        }
                    }
                    ui.end_row();
                    for row in &c.rows {
                        ui.label(egui::RichText::new(row.id.to_string()).bold());
                        match &row.result {
                            Some(res) => {
                                let mon = res.mon.as_ref().or(lead.as_ref());
                                let stats = mon.map(|m| m.stats[..if split { 6 } else { 5 }].iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" / ")).unwrap_or_default();
                                ui.label(egui::RichText::new(stats).monospace().size(12.0).color(theme::TEXT2)).on_hover_text(stat_names);
                                result_cells(ui, res, &mut acts);
                            }
                            None => no_result_cells(ui, row.error.as_deref()),
                        }
                        ui.end_row();
                    }
                });
            } else {
                ui.label(egui::RichText::new("Not tested across levels yet.").color(theme::FAINT));
            }
        });
        if (lo, hi) != (lo_was, hi_was) {
            self.levels = (lo, hi);
        }
        if vs_pick != vs_was {
            self.levels_vs = vs_pick;
        }
        if runs != self.prefs.levels_runs || target != self.prefs.levels_target {
            self.prefs.levels_runs = runs;
            self.prefs.levels_target = target;
            self.prefs.save();
        }
        self.do_acts(acts);
    }

    /// 4 Test: the strategy being edited with one stat's EVs at each value of a range (in steps of
    /// 4), and the last such test.
    pub(super) fn evs_card(&mut self, ui: &mut egui::Ui) {
        let state = self.state.trim().to_owned();
        let mut acts = Vec::new();
        let why = self.evs_not_ready();
        let base = self.levels_base();
        let lead = self.prepared.as_ref().and_then(|p| p.lead.clone());
        let dvs = self.edit_rules().is_some_and(|r| r.uses_dvs());
        let ev_total = self.edit_rules().and_then(|r| r.ev_total);
        let max = self.ev_max();
        let (mut lo, mut hi) = self.evs_entered();
        let (lo_was, hi_was) = (lo, hi);
        let mut stat = self.ev_stat();
        let stat_was = stat;
        let mut runs = self.prefs.evs_runs;
        let presets = super::run_presets(self.mode);
        let mut target = self.prefs.levels_target;
        let who = self.levels_who();
        let split = self.game.as_ref().is_none_or(|g| g.backend.edit_rules().split_special);
        let unit = ev_unit(dvs);
        let text = self.text.clone();
        let live = self.compare.as_ref().filter(|c| c.kind == Kind::Evs).map(|c| (c.live.lock().unwrap().clone(), c.started.elapsed(), c.stopped()));
        theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Across EVs").bold().size(13.0));
                ui.label(
                    egui::RichText::new(if dvs {
                        "one strategy with one stat's stat experience at each value of a range (each value one more stat point at level 100), every value on the same battles"
                    } else {
                        "one strategy with one stat's EVs at each value of a range, in steps of 4, every value on the same battles"
                    })
                    .size(12.0)
                    .color(theme::FAINT),
                );
            });
            let Some(base) = &base else {
                ui.label(egui::RichText::new(if self.prepared.is_none() { "Load a battle first (1 Load)." } else { "This game cannot change your Pokémon's EVs." }).color(theme::FAINT));
                return;
            };
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                theme::caption(ui, "Stat");
                ui.add_enabled_ui(live.is_none(), |ui| {
                    for s in ev_stats(dvs) {
                        let (short, long) = ev_stat_name(s, dvs);
                        ui.selectable_value(&mut stat, s, short).on_hover_text(long);
                    }
                });
                ui.add_space(12.0);
                theme::caption(ui, if dvs { "Stat exp" } else { "EVs" });
                let ev = |ui: &mut egui::Ui, v: &mut u16| {
                    let mut n = *v as i64;
                    let stepped = ui.add_enabled_ui(live.is_none(), |ui| theme::stepper_state(ui, &mut n, 0..=max as i64, "", "")).inner;
                    *v = n as u16;
                    stepped
                };
                ui.label("from");
                let a = ev(ui, &mut lo);
                ui.label("to");
                let b = ev(ui, &mut hi);
                // As on the levels card: the box changed last keeps its number, never while typing.
                let last_id = egui::Id::new("evs-to-changed-last");
                if a.changed || b.changed {
                    ui.data_mut(|d| d.insert_temp(last_id, b.changed));
                }
                if lo > hi && !a.typing && !b.typing {
                    if ui.data(|d| d.get_temp::<bool>(last_id)).unwrap_or(false) {
                        lo = hi;
                    } else {
                        hi = lo;
                    }
                    ui.ctx().request_repaint();
                }
                ui.label(egui::RichText::new(format!("(yours: {})", base.evs[stat])).size(12.0).color(theme::FAINT));
                ui.add_space(12.0);
                theme::caption(ui, "Battles");
                runs_picker(ui, &mut runs, &presets, live.is_none());
                ui.label("at each value");
                ui.add_space(12.0);
                theme::caption(ui, "Target");
                ui.add(egui::DragValue::new(&mut target).range(1..=100).suffix("%"))
                    .on_hover_text("The win rate you are aiming for: the graphic picks out in green the first value that reaches it, and draws its line there (shared with the levels test)");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if live.is_some() {
                        if ui.add(theme::danger("■  Stop").big()).on_hover_text("Esc · the battles so far are kept").clicked() {
                            acts.push(Act::StopCompare);
                        }
                    } else {
                        let n = ev_values(dvs, lo.min(hi), lo.max(hi)).len();
                        let b = ui.add_enabled(why.is_none(), theme::run(&format!("▶  Test {n} value{}", if n == 1 { "" } else { "s" })));
                        let b = match why {
                            Some(w) => b.on_disabled_hover_text(w),
                            None => b.on_hover_text(format!("{} battles in all; the RNG, seed, threads and turbo from the run settings above", library::group(n as u64 * runs.max(1)))),
                        };
                        if b.clicked() {
                            acts.push(Act::TestEvs);
                        }
                    }
                });
            });
            let (short, long) = ev_stat_name(stat, dvs);
            ui.label(
                egui::RichText::new(format!(
                    "Tests {who}: its strategy, and your Pokémon as 2 Configure has it (level, moves, {}, item and the rest kept), with its {long} {unit} at each value and the stats for each.",
                    if split { "IVs, the other EVs" } else { "DVs, the other stat exp" }
                ))
                .size(12.0)
                .color(theme::FAINT),
            );
            if let Some(total) = ev_total {
                let others: u32 = base.evs.iter().enumerate().filter(|(k, _)| *k != stat).map(|(_, v)| *v as u32).sum();
                if others + lo.max(hi) as u32 > total {
                    ui.label(
                        egui::RichText::new(format!("With your other EVs ({others}), more than {} {short} EVs goes over the {total} the game allows in all; those are tested as set anyway.", total.saturating_sub(others)))
                            .size(12.0)
                            .color(theme::WARN),
                    );
                }
            }
            ui.add_space(8.0);

            let set = self.variants.as_ref().filter(|s| s.state == state);
            if let Some((live, elapsed, stopping)) = &live {
                live_view(ui, "evs-live", if dvs { "Stat exp" } else { "EVs" }, live, *elapsed, *stopping);
                ui.ctx().request_repaint_after(Duration::from_millis(250));
            } else if let Some(c) = set.and_then(|s| s.evs.as_ref()) {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&c.verdict).bold().color(theme::GOOD));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::ghost("Export graphic…")).on_hover_text("The win rate at each EV value as a Scott's Thoughts graphic (1920 x 1080 png)").clicked() {
                            acts.push(Act::ExportEvsGraphic);
                        }
                    });
                });
                ui.label(egui::RichText::new(format!("{} · {}", c.settings, crate::issues::ago(&c.finished))).size(12.0).color(theme::FAINT)).on_hover_text(crate::issues::pretty_time(&c.finished));
                // The stat tested, by its short name.
                let tested = ev_stats(dvs).into_iter().find(|&s| ev_stat_name(s, dvs).0 == c.stat);
                let changed = c.rows.iter().filter_map(|r| r.result.as_ref()).any(|r| r.strategy != text || r.mon.as_ref().or(lead.as_ref()).is_some_and(|m| tested.is_none_or(|t| !same_but_ev(m, base, t, dvs))));
                if changed {
                    ui.label(egui::RichText::new("The strategy or your Pokémon has changed since this test.").size(12.0).color(theme::WARN));
                }
                ui.add_space(4.0);
                let stat_names = if split { "HP / Atk / Def / Spe / SpA / SpD" } else { "HP / Atk / Def / Spe / Spc" };
                egui::Grid::new("evs-last").striped(true).num_columns(10).spacing([14.0, 5.0]).show(ui, |ui| {
                    let first = format!("{} {}", c.stat, if dvs { "stat exp" } else { "EVs" });
                    for h in [first.as_str(), "Stats", "Battles", "Win rate", "", "95% CI", "Win time", "Loss time", "Loses most to", ""] {
                        let r = ui.label(egui::RichText::new(h).size(12.0).color(theme::MUTED));
                        match h {
                            "Stats" => {
                                r.on_hover_text(stat_names);
                            }
                            "Win time" | "Loss time" => {
                                r.on_hover_text(TIME_HINT);
                            }
                            _ => {}
                        }
                    }
                    ui.end_row();
                    for row in &c.rows {
                        ui.label(egui::RichText::new(row.id.to_string()).bold());
                        match &row.result {
                            Some(res) => {
                                let mon = res.mon.as_ref().or(lead.as_ref());
                                let stats = mon.map(|m| m.stats[..if split { 6 } else { 5 }].iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" / ")).unwrap_or_default();
                                ui.label(egui::RichText::new(stats).monospace().size(12.0).color(theme::TEXT2)).on_hover_text(stat_names);
                                result_cells(ui, res, &mut acts);
                            }
                            None => no_result_cells(ui, row.error.as_deref()),
                        }
                        ui.end_row();
                    }
                });
            } else {
                ui.label(egui::RichText::new("Not tested across EVs yet.").color(theme::FAINT));
            }
        });
        if (lo, hi) != (lo_was, hi_was) {
            self.evs = Some((lo, hi));
        }
        if runs != self.prefs.evs_runs || target != self.prefs.levels_target || stat != stat_was {
            self.prefs.evs_runs = runs;
            self.prefs.levels_target = target;
            self.prefs.ev_stat = stat as u8;
            self.prefs.save();
        }
        self.do_acts(acts);
    }

    /// 4 Test: the strategy being edited with one move starting the battle at each PP of a range,
    /// and the last such test.
    pub(super) fn pps_card(&mut self, ui: &mut egui::Ui) {
        let state = self.state.trim().to_owned();
        let mut acts = Vec::new();
        let why = self.pps_not_ready();
        let base = self.levels_base();
        let lead = self.prepared.as_ref().and_then(|p| p.lead.clone());
        let move_name = |id: u16| self.game.as_ref().map(|g| display_name(g.data.move_name(id))).unwrap_or_default();
        let mut slot = self.pp_slot();
        let slot_was = slot;
        let max = self.pp_max();
        let (mut lo, mut hi) = self.pps_entered();
        let (lo_was, hi_was) = (lo, hi);
        let mut runs = self.prefs.pps_runs;
        let presets = super::run_presets(self.mode);
        let mut target = self.prefs.levels_target;
        let who = self.levels_who();
        let text = self.text.clone();
        let live = self.compare.as_ref().filter(|c| c.kind == Kind::Pps).map(|c| (c.live.lock().unwrap().clone(), c.started.elapsed(), c.stopped()));
        theme::card().inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Across PP").bold().size(13.0));
                ui.label(egui::RichText::new("one strategy with one move starting the battle at each PP of a range, every value on the same battles").size(12.0).color(theme::FAINT));
            });
            let Some(base) = &base else {
                ui.label(egui::RichText::new(if self.prepared.is_none() { "Load a battle first (1 Load)." } else { "This game cannot change your Pokémon's PP." }).color(theme::FAINT));
                return;
            };
            ui.add_space(4.0);
            // Run beside the moves: the range, battles and target fill a row of their own.
            ui.horizontal(|ui| {
                theme::caption(ui, "Move");
                let slots: Vec<usize> = (0..4).filter(|&k| base.moves[k] != 0).collect();
                let items: Vec<(String, bool)> = slots.iter().map(|&k| (move_name(base.moves[k]), k == slot)).collect();
                if let Some(i) = theme::segmented(ui, &items).filter(|_| live.is_none()) {
                    slot = slots[i];
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if live.is_some() {
                        if ui.add(theme::danger("■  Stop").big()).on_hover_text("Esc · the battles so far are kept").clicked() {
                            acts.push(Act::StopCompare);
                        }
                    } else {
                        let n = lo.abs_diff(hi) as u64 + 1;
                        let b = ui.add_enabled(why.is_none(), theme::run(&format!("▶  Test {n} value{}", if n == 1 { "" } else { "s" })));
                        let b = match why {
                            Some(w) => b.on_disabled_hover_text(w),
                            None => b.on_hover_text(format!("{} battles in all; the RNG, seed, threads and turbo from the run settings above", library::group(n * runs.max(1)))),
                        };
                        if b.clicked() {
                            acts.push(Act::TestPps);
                        }
                    }
                });
            });
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                theme::caption(ui, "PP");
                let pp = |ui: &mut egui::Ui, v: &mut u8| {
                    let mut n = *v as i64;
                    let stepped = ui.add_enabled_ui(live.is_none(), |ui| theme::stepper_state(ui, &mut n, 0..=max as i64, "", "")).inner;
                    *v = n as u8;
                    stepped
                };
                ui.label("from");
                let a = pp(ui, &mut lo);
                ui.label("to");
                let b = pp(ui, &mut hi);
                // As on the levels card: the box changed last keeps its number, never while typing.
                let last_id = egui::Id::new("pps-to-changed-last");
                if a.changed || b.changed {
                    ui.data_mut(|d| d.insert_temp(last_id, b.changed));
                }
                if lo > hi && !a.typing && !b.typing {
                    if ui.data(|d| d.get_temp::<bool>(last_id)).unwrap_or(false) {
                        lo = hi;
                    } else {
                        hi = lo;
                    }
                    ui.ctx().request_repaint();
                }
                ui.label(egui::RichText::new(format!("(yours: {})", base.pp[slot])).size(12.0).color(theme::FAINT));
                ui.add_space(12.0);
                theme::caption(ui, "Battles");
                runs_picker(ui, &mut runs, &presets, live.is_none());
                ui.label("at each PP");
                ui.add_space(12.0);
                theme::caption(ui, "Target");
                ui.add(egui::DragValue::new(&mut target).range(1..=100).suffix("%")).on_hover_text(
                    "The win rate you are aiming for: the graphic picks out in green the first PP that reaches it (the most PP that still does, when fewer win more), and draws its line there (shared with the levels test)",
                );
            });
            ui.label(
                egui::RichText::new(format!("Tests {who}: its strategy, and your Pokémon as 2 Configure has it (the other moves' PP too), with {} starting at each PP.", move_name(base.moves[slot])))
                    .size(12.0)
                    .color(theme::FAINT),
            );
            // Struggle needs every move out: say what still stands in its way.
            let others: Vec<String> = (0..4).filter(|&k| k != slot && base.moves[k] != 0 && base.pp[k] > 0).map(|k| format!("{} {}", move_name(base.moves[k]), base.pp[k])).collect();
            let struggle = if others.is_empty() {
                format!("No other move has PP, so your Pokémon uses Struggle once {} runs out.", move_name(base.moves[slot]))
            } else {
                format!("Struggle comes only once every move is out of PP. The others start with: {} (change them on 2 Configure).", others.join(", "))
            };
            ui.label(egui::RichText::new(struggle).size(12.0).color(theme::FAINT));
            ui.add_space(8.0);

            let set = self.variants.as_ref().filter(|s| s.state == state);
            if let Some((live, elapsed, stopping)) = &live {
                live_view(ui, "pps-live", "PP", live, *elapsed, *stopping);
                ui.ctx().request_repaint_after(Duration::from_millis(250));
            } else if let Some(c) = set.and_then(|s| s.pps.as_ref()) {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&c.verdict).bold().color(theme::GOOD));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(theme::ghost("Export graphic…")).on_hover_text("The win rate at each PP as a Scott's Thoughts graphic (1920 x 1080 png)").clicked() {
                            acts.push(Act::ExportPpsGraphic);
                        }
                    });
                });
                ui.label(egui::RichText::new(format!("{} · {}", c.settings, crate::issues::ago(&c.finished))).size(12.0).color(theme::FAINT)).on_hover_text(crate::issues::pretty_time(&c.finished));
                // The move tested, by its name.
                let tested = (0..4).find(|&k| base.moves[k] != 0 && move_name(base.moves[k]) == c.stat);
                let changed = c.rows.iter().filter_map(|r| r.result.as_ref()).any(|r| r.strategy != text || r.mon.as_ref().or(lead.as_ref()).is_some_and(|m| tested.is_none_or(|t| !same_but_pp(m, base, t))));
                if changed {
                    ui.label(egui::RichText::new("The strategy or your Pokémon has changed since this test.").size(12.0).color(theme::WARN));
                }
                ui.add_space(4.0);
                egui::Grid::new("pps-last").striped(true).num_columns(10).spacing([14.0, 5.0]).show(ui, |ui| {
                    let first = format!("{} PP", c.stat);
                    for h in [first.as_str(), "Struggled", "Battles", "Win rate", "", "95% CI", "Win time", "Loss time", "Loses most to", ""] {
                        let r = ui.label(egui::RichText::new(h).size(12.0).color(theme::MUTED));
                        match h {
                            "Struggled" => {
                                r.on_hover_text("The share of battles in which your Pokémon came to use Struggle (every move out of PP)");
                            }
                            "Win time" | "Loss time" => {
                                r.on_hover_text(TIME_HINT);
                            }
                            _ => {}
                        }
                    }
                    ui.end_row();
                    for row in &c.rows {
                        ui.label(egui::RichText::new(row.id.to_string()).bold());
                        match &row.result {
                            Some(res) => {
                                match res.struggled {
                                    Some((won, lost)) => ui
                                        .label(egui::RichText::new(format!("{:.1}%", (won + lost) as f64 * 100.0 / res.decided.max(1) as f64)).monospace().size(12.5).color(theme::TEXT2))
                                        .on_hover_text(format!("Came to Struggle: {} won, {} lost", library::group(won), library::group(lost))),
                                    None => ui.label(egui::RichText::new("-").color(theme::FAINT)),
                                };
                                result_cells(ui, res, &mut acts);
                            }
                            None => no_result_cells(ui, row.error.as_deref()),
                        }
                        ui.end_row();
                    }
                });
            } else {
                ui.label(egui::RichText::new("Not tested across PP yet.").color(theme::FAINT));
            }
        });
        if slot != slot_was {
            // Another move has its own full PP: its whole range again.
            self.pp_slot = slot;
            self.pps = None;
        } else if (lo, hi) != (lo_was, hi_was) {
            self.pps = Some((lo, hi));
        }
        if runs != self.prefs.pps_runs || target != self.prefs.levels_target {
            self.prefs.pps_runs = runs;
            self.prefs.levels_target = target;
            self.prefs.save();
        }
        self.do_acts(acts);
    }
}

/// What "Win time" and "Loss time" are, in the tables of the tests across a range.
const TIME_HINT: &str = "The average battle's length played at four times the console's speed, from the first turn to the last faint. Shorter than on the console if turbo was on.";

/// A row of a test across a range, from its battles on: battles, win rate, its bar and interval,
/// how long wins and losses took, what beats it most, and its results to open.
fn result_cells(ui: &mut egui::Ui, res: &VariantResult, acts: &mut Vec<Act>) {
    ui.label(egui::RichText::new(library::group(res.battles)).monospace());
    ui.label(egui::RichText::new(format!("{:.1}%", res.win_rate * 100.0)).bold());
    rate_bar(ui, res);
    ui.label(egui::RichText::new(format!("{:.1} – {:.1}", res.ci_low * 100.0, res.ci_high * 100.0)).size(12.5).color(theme::MUTED));
    for (x, color) in [(res.win_frames, theme::GOOD), (res.loss_frames, theme::BAD)] {
        match x {
            Some((mean, median)) => {
                ui.label(egui::RichText::new(super::at_4x(mean)).monospace().size(12.5).color(color))
                    .on_hover_text(format!("{} frames on average, {} median", library::group(mean.round() as u64), library::group(median.round() as u64)));
            }
            None => {
                ui.label(egui::RichText::new("-").color(theme::FAINT));
            }
        }
    }
    ui.label(egui::RichText::new(&res.top_foe).size(12.5).color(theme::TEXT2));
    if !res.dir.as_os_str().is_empty() && ui.add(theme::ghost("Results").small()).on_hover_text("Open its battles under 5 Results").clicked() {
        acts.push(Act::OpenResult(res.dir.clone()));
    }
}

/// A row of a test across a range that has no result: why, and the rest of it blank.
fn no_result_cells(ui: &mut egui::Ui, error: Option<&str>) {
    match error {
        Some(e) => ui.label(egui::RichText::new("could not run").color(theme::BAD)).on_hover_text(e),
        None => ui.label(egui::RichText::new("no battles").color(theme::FAINT)),
    };
    for _ in 0..8 {
        ui.label("");
    }
}

/// A variant's latest win rate for the dropdown: "14.0%", with "*" when it has changed since.
/// The last test of two setups across levels (4 Test, Across levels): how they compare, and side
/// by side at each level the two win rates and the second's against the first's.
fn versus_view(ui: &mut egui::Ui, a: &variants::Comparison, b: &variants::Comparison, lead: Option<&MonConfig>, split: bool, acts: &mut Vec<Act>) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(&b.verdict).bold().color(theme::GOOD));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(theme::ghost("Export graphic…")).on_hover_text("Both setups' win rates at each level, side by side, as a Scott's Thoughts graphic (1920 x 1080 png)").clicked() {
                acts.push(Act::ExportLevelsGraphic);
            }
        });
    });
    // "Brave · levels 40–50 · 1,000 battles each · …": the first's, under the second's name too.
    let settings = a.settings.strip_prefix(&format!("{} · ", a.subject)).unwrap_or(&a.settings);
    ui.label(egui::RichText::new(format!("{} vs {} · {settings} · {}", a.subject, b.subject, crate::issues::ago(&a.finished))).size(12.0).color(theme::FAINT)).on_hover_text(crate::issues::pretty_time(&a.finished));
    for c in [a, b] {
        ui.label(egui::RichText::new(format!("{}: {}", c.subject, c.verdict)).size(12.0).color(theme::MUTED));
    }
    ui.add_space(4.0);
    let stat_names = if split { "HP / Atk / Def / Spe / SpA / SpD" } else { "HP / Atk / Def / Spe / Spc" };
    let stats = |r: &VariantResult| r.mon.as_ref().or(lead).map(|m| m.stats[..if split { 6 } else { 5 }].iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" / ")).unwrap_or_default();
    egui::Grid::new("levels-versus-last").striped(true).num_columns(9).spacing([14.0, 5.0]).show(ui, |ui| {
        let vs = format!("{} vs {}", b.subject, a.subject);
        for h in ["Level", a.subject.as_str(), "", "", b.subject.as_str(), "", "", vs.as_str(), ""] {
            let r = ui.label(egui::RichText::new(h).size(12.0).color(theme::MUTED));
            if h == vs {
                r.on_hover_text("The difference in win rate at that level, and whether it is beyond chance (95%, from the same battles)");
            }
        }
        ui.end_row();
        for ra in &a.rows {
            let rb = b.rows.iter().find(|r| r.id == ra.id);
            ui.label(egui::RichText::new(ra.id.to_string()).bold());
            for row in [Some(ra), rb] {
                match row.and_then(|r| r.result.as_ref()) {
                    Some(res) => {
                        ui.label(egui::RichText::new(stats(res)).monospace().size(12.0).color(theme::TEXT2)).on_hover_text(stat_names);
                        ui.label(egui::RichText::new(format!("{:.1}%", res.win_rate * 100.0)).bold())
                            .on_hover_text(format!("{} battles · 95% CI {:.1} – {:.1}", library::group(res.battles), res.ci_low * 100.0, res.ci_high * 100.0));
                        rate_bar(ui, res);
                    }
                    None => {
                        let why = row.and_then(|r| r.error.clone()).unwrap_or_else(|| "no battles".into());
                        ui.label(egui::RichText::new("could not run").color(theme::BAD)).on_hover_text(why);
                        ui.label("");
                        ui.label("");
                    }
                }
            }
            let line = rb.map(|r| r.vs_other.as_str()).unwrap_or("");
            let colour = if line.contains("clearly better") {
                theme::GOOD
            } else if line.contains("clearly worse") {
                theme::BAD
            } else {
                theme::MUTED
            };
            ui.label(egui::RichText::new(line).size(12.5).color(colour));
            ui.horizontal(|ui| {
                for (row, who) in [(Some(ra), &a.subject), (rb, &b.subject)] {
                    if let Some(res) = row.and_then(|r| r.result.as_ref()).filter(|r| !r.dir.as_os_str().is_empty()) {
                        if ui.add(theme::ghost("Results").small()).on_hover_text(format!("Open {who}'s battles at this level under 5 Results")).clicked() {
                            acts.push(Act::OpenResult(res.dir.clone()));
                        }
                    }
                }
            });
            ui.end_row();
        }
    });
}

fn variant_rate(v: &Variant) -> String {
    let stale = v.last.as_ref().is_some_and(|r| r.strategy != v.strategy || r.mon != v.mon);
    v.last.as_ref().map(|r| format!("{:.1}%{}", r.win_rate * 100.0, if stale { "*" } else { "" })).unwrap_or_default()
}

/// How typing a name ended.
#[derive(Clone, Copy, PartialEq)]
enum Named {
    Keep,
    /// Tab: keep it and go on to the next one.
    Next,
    Cancel,
}

/// The field a name is typed in, focused while it is there: Enter (or a click elsewhere) keeps the
/// name, Tab keeps it and goes on to the next, Escape leaves it as it was.
fn name_field(ui: &mut egui::Ui, id: egui::Id, name: &mut String, width: f32) -> Option<Named> {
    let r = ui.add(theme::text_field(name).id(id).desired_width(width));
    let begun = id.with("begun");
    if r.lost_focus() {
        ui.data_mut(|d| d.remove::<bool>(begun));
        // The app's shortcuts take the Escape press before the screens are drawn, so whether the
        // key is down is what tells.
        return Some(ui.input(|i| {
            if i.key_down(egui::Key::Escape) {
                Named::Cancel
            } else if i.key_pressed(egui::Key::Tab) {
                Named::Next
            } else {
                Named::Keep
            }
        }));
    }
    if !r.has_focus() {
        r.request_focus();
    }
    if !ui.data_mut(|d| std::mem::replace(d.get_temp_mut_or_default::<bool>(begun), true)) {
        // The whole name selected to start with, to type over (Tab may have focused it already).
        let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(name.chars().count()))));
        state.store(ui.ctx(), id);
    }
    None
}

/// A pencil in `rect` that starts a rename; `lit`: the pointer is on what it renames.
fn pencil(ui: &mut egui::Ui, rect: egui::Rect, id: egui::Id, lit: bool) -> bool {
    let resp = ui.interact(rect, id, egui::Sense::click());
    let colour = if !ui.is_enabled() {
        theme::BORDER
    } else if resp.hovered() {
        theme::TEXT
    } else if lit {
        theme::MUTED
    } else {
        theme::BORDER2
    };
    let at = |x: f32, y: f32| rect.center() + egui::vec2(x, y);
    let stroke = egui::Stroke::new(1.3, colour);
    ui.painter().add(egui::Shape::closed_line(vec![at(-5.0, 5.0), at(-4.0, 1.5), at(2.5, -5.0), at(5.0, -2.5), at(-1.5, 4.0)], stroke));
    ui.painter().line_segment([at(0.7, -3.2), at(3.2, -0.7)], stroke);
    resp.on_hover_text("Rename (Enter keeps the name, Tab goes on to the next, Esc leaves it)").clicked()
}

fn cell_id(variant: u64) -> egui::Id {
    egui::Id::new(("compare-variant", variant))
}

/// The variants to compare, grouped by how they were made ([`variants::VariantSet::groups`]): a
/// line for each group (open or closed, a tick for all of it, "Only these"), and under an open one
/// its variants in columns, each with its latest win rate. A click anywhere on one ticks it; the
/// pencil or a right-click renames it there.
fn variant_picker(ui: &mut egui::Ui, set: &variants::VariantSet, editing: Option<u64>, picker: &mut Picker, acts: &mut Vec<Act>) {
    const CELL: f32 = 250.0;
    const GAP: f32 = 8.0;
    const INDENT: f32 = 20.0;
    let groups = set.groups();
    let ids = |vs: &[&Variant]| vs.iter().map(|v| v.id).collect::<Vec<u64>>();
    ui.horizontal(|ui| {
        theme::caption(ui, "Include");
        ui.label(egui::RichText::new(format!("{} of {}", set.to_compare().len(), set.variants.len())).bold());
        if ui.add(theme::ghost("All").small()).on_hover_text("Tick every variant").clicked() {
            acts.push(Act::Include(set.variants.iter().map(|v| v.id).collect(), true));
        }
        if ui.add(theme::ghost("None").small()).on_hover_text("Untick every variant").clicked() {
            acts.push(Act::IncludeOnly(vec![]));
        }
    });
    for (batch, vs) in &groups {
        let key = batch.map_or(0, |b| b.id);
        let on = vs.iter().filter(|v| !v.skip_compare).count();
        // To start with, open if any of it is ticked, or it is a few variants made on their own.
        let was_open = *picker.open.entry(key).or_insert(on > 0 || groups.len() == 1 || (batch.is_none() && vs.len() <= 8));
        let (mut toggle, mut only) = (false, false);
        theme::card_row(
            ui,
            ("compare-group", key),
            |ui| {
                ui.horizontal(|ui| {
                    let (arrow, r) = ui.allocate_exact_size(egui::vec2(16.0, theme::CONTROL_H), egui::Sense::click());
                    let colour = if r.hovered() { theme::TEXT } else { theme::MUTED };
                    let tri = if was_open { [(-4.5, -2.5), (4.5, -2.5), (0.0, 3.0)] } else { [(-2.5, -4.5), (3.0, 0.0), (-2.5, 4.5)] };
                    ui.painter().add(egui::Shape::convex_polygon(tri.map(|(x, y)| arrow.center() + egui::vec2(x, y)).to_vec(), colour, egui::Stroke::NONE));
                    toggle = r.clicked();
                    let mut all = on == vs.len();
                    let tick = ui.add(egui::Checkbox::without_text(&mut all).indeterminate(on > 0 && on < vs.len()));
                    if tick.on_hover_text("Tick or untick the whole group").changed() {
                        acts.push(Act::Include(ids(vs), on < vs.len()));
                    }
                    if let Some((_, name)) = picker.renaming.as_mut().filter(|(what, _)| *what == Renaming::Batch(key)) {
                        let end = name_field(ui, egui::Id::new(("compare-batch-name", key)), name, 260.0);
                        if matches!(end, Some(Named::Keep | Named::Next)) {
                            acts.push(Act::RenameBatch(key, name.clone()));
                        }
                        if end.is_some() {
                            picker.renaming = None;
                        }
                    } else {
                        let name = batch.map_or("Made one at a time", |b| b.name.as_str());
                        let text = egui::RichText::new(name).bold().size(13.5).color(if on > 0 { theme::TEXT } else { theme::MUTED });
                        let r = ui.add(egui::Label::new(text).selectable(false).sense(egui::Sense::click()));
                        toggle |= r.clicked();
                        if batch.is_some() {
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(20.0, theme::CONTROL_H), egui::Sense::hover());
                            if pencil(ui, rect, egui::Id::new(("compare-batch-pencil", key)), r.hovered()) || r.secondary_clicked() {
                                picker.renaming = Some((Renaming::Batch(key), name.to_owned()));
                            }
                        }
                    }
                    if let Some(b) = batch {
                        let (tag, tip) = match b.kind {
                            BatchKind::Step => ("step range", "Made from a step's copy button (3 Strategy)"),
                            BatchKind::Copies => ("copies", "Several copies made at once"),
                            BatchKind::Elsewhere => ("other playthrough", "Copied from the same trainer in another playthrough"),
                        };
                        theme::pill(ui, tag, theme::MUTED, theme::PANEL2).on_hover_text(tip);
                        let ago = crate::issues::ago(&b.made);
                        let about = if b.about.is_empty() { ago } else { format!("{} · {ago}", b.about) };
                        ui.label(egui::RichText::new(about).size(12.0).color(theme::FAINT)).on_hover_text(crate::issues::pretty_time(&b.made));
                    }
                });
            },
            |ui| {
                only = ui.add(theme::ghost("Only these").small()).on_hover_text("Tick this group and untick everything else").clicked();
                ui.label(egui::RichText::new(format!("{on} of {}", vs.len())).size(12.5).color(if on > 0 { theme::TEXT2 } else { theme::FAINT }));
            },
        );
        if only {
            acts.push(Act::IncludeOnly(ids(vs)));
        }
        picker.open.insert(key, only || was_open != toggle);
        if !was_open {
            continue;
        }
        let room = ui.available_width() - INDENT;
        let columns = (((room + GAP) / (CELL + GAP)) as usize).max(1);
        let width = ((room + GAP) / columns as f32 - GAP).min(340.0);
        for (row, line) in vs.chunks(columns).enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                ui.add_space(INDENT);
                for (k, v) in line.iter().enumerate() {
                    if let Some((_, name)) = picker.renaming.as_mut().filter(|(what, _)| *what == Renaming::Variant(v.id)) {
                        // As wide as the cell it stands in for.
                        let end = ui.allocate_ui(egui::vec2(width, theme::CONTROL_H), |ui| name_field(ui, egui::Id::new(("compare-variant-name", v.id)), name, width)).inner;
                        if matches!(end, Some(Named::Keep | Named::Next)) {
                            acts.push(Act::Rename(v.id, name.clone()));
                        }
                        if let Some(end) = end {
                            let next = vs.get(row * columns + k + 1).filter(|_| end == Named::Next);
                            picker.renaming = next.map(|n| (Renaming::Variant(n.id), n.name.clone()));
                            ui.ctx().request_repaint();
                        }
                    } else if variant_cell(ui, v, editing == Some(v.id), width, acts) {
                        picker.renaming = Some((Renaming::Variant(v.id), v.name.clone()));
                    }
                }
            });
        }
    }
}

/// One variant of [`variant_picker`]: its tick, name and latest win rate. True if it is to be
/// renamed.
fn variant_cell(ui: &mut egui::Ui, v: &Variant, editing: bool, width: f32, acts: &mut Vec<Act>) -> bool {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, theme::CONTROL_H), egui::Sense::hover());
    let resp = ui.interact(rect, cell_id(v.id), egui::Sense::click());
    let on = !v.skip_compare;
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), on, &v.name));
    let lit = ui.is_enabled() && ui.rect_contains_pointer(rect);
    let p = ui.painter();
    if on {
        p.rect_filled(rect, 2.0, theme::alpha(theme::accent(), 0.10));
    }
    if lit || resp.has_focus() {
        p.rect_filled(rect, 2.0, egui::Color32::from_white_alpha(12));
    }
    if editing {
        p.rect_filled(egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height())), 0.0, theme::accent());
    }
    let y = rect.center().y;
    let tick = egui::Rect::from_center_size(egui::pos2(rect.left() + 15.0, y), egui::vec2(14.0, 14.0));
    if on {
        p.rect_filled(tick, 2.0, theme::accent());
        let at = |x: f32, dy: f32| tick.center() + egui::vec2(x, dy);
        p.add(egui::Shape::line(vec![at(-3.5, 0.0), at(-1.0, 3.0), at(4.0, -3.0)], egui::Stroke::new(2.0, theme::ink_on(theme::accent()))));
    } else {
        p.rect(tick, 2.0, theme::SUNKEN, egui::Stroke::new(1.0, if lit { theme::MUTED } else { theme::BORDER2 }), egui::StrokeKind::Inside);
    }
    let rate = variant_rate(v);
    let right = rect.right() - 26.0;
    let rate_left = p.text(egui::pos2(right, y), egui::Align2::RIGHT_CENTER, &rate, egui::FontId::proportional(12.5), if on { theme::TEXT2 } else { theme::MUTED }).left().min(right);
    let left = rect.left() + 30.0;
    let colour = if on { theme::TEXT } else { theme::MUTED };
    let name = egui::RichText::new(&v.name).size(13.5).color(colour);
    let name = egui::WidgetText::from(if editing { name.bold().color(colour) } else { name });
    let galley = name.into_galley(ui, Some(egui::TextWrapMode::Truncate), (rate_left - 8.0 - left).max(20.0), egui::TextStyle::Body);
    ui.painter().galley(egui::pos2(left, y - galley.size().y / 2.0), galley, colour);
    let pencil = pencil(ui, egui::Rect::from_min_max(egui::pos2(rect.right() - 24.0, rect.top()), rect.max), cell_id(v.id).with("pencil"), lit);
    let mut tip = v.name.clone();
    if editing {
        tip += "\nBeing edited";
    }
    if v.mon.is_some() {
        tip += "\nYour Pokémon is changed in this variant (2 Configure).";
    }
    if let Some(r) = &v.last {
        tip += &format!("\nLatest: {:.1}% of {} battles (95% CI {:.1} – {:.1}), {}", r.win_rate * 100.0, library::group(r.battles), r.ci_low * 100.0, r.ci_high * 100.0, crate::issues::ago(&r.finished));
        if rate.ends_with('*') {
            tip += "\n* changed since";
        }
    }
    let resp = resp.on_hover_text(tip + "\nRight-click to rename it");
    if resp.clicked() {
        acts.push(Act::Include(vec![v.id], !on));
    }
    pencil || resp.secondary_clicked()
}

/// What the variants dropdown asks for.
enum Picked {
    Switch(u64),
    Rename(u64, String),
}

/// The variants as a dropdown (issue #46: a chip each was cluttered): the one being edited and its
/// win rate on the button; open, a list with each one's name, win rate and battles, a search box
/// on top (type to filter, arrows, Enter, as the other dropdowns). The list reaches down as far as
/// the window does (egui's combo box kept the size it first opened at, so with few variants then
/// it later showed one row and a scroll bar). Right-click a row to rename it there (Enter keeps
/// the name, Escape leaves it), so a run of variants can be renamed one after another.
fn variant_dropdown(ui: &mut egui::Ui, set: &variants::VariantSet, active: Option<u64>) -> Option<Picked> {
    const WIDTH: f32 = 340.0;
    const ROW_H: f32 = 26.0;
    let id = ui.id().with("variant-dropdown");
    let popup_id = id.with("popup");
    let current = active.and_then(|a| set.get(a));
    let text: egui::WidgetText = match current {
        Some(v) => {
            let rate = variant_rate(v);
            let mut job = egui::text::LayoutJob::default();
            job.append(&v.name, 0.0, egui::TextFormat { font_id: theme::bold(13.5), color: theme::TEXT, ..Default::default() });
            if !rate.is_empty() {
                job.append(&rate, 10.0, egui::TextFormat { font_id: egui::FontId::proportional(13.0), color: theme::MUTED, ..Default::default() });
            }
            job.into()
        }
        None => egui::RichText::new("none (opened from a saved test)").color(theme::MUTED).into(),
    };

    // The button, drawn as egui's combo box draws one: the text, and a triangle on the right.
    let open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    let (rect, button) = ui.allocate_exact_size(egui::vec2(260.0, theme::CONTROL_H), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let visuals = if open { ui.visuals().widgets.open } else { *ui.style().interact(&button) };
        let p = ui.painter();
        p.rect(rect, visuals.corner_radius, visuals.weak_bg_fill, visuals.bg_stroke, egui::StrokeKind::Inside);
        let galley = text.into_galley(ui, Some(egui::TextWrapMode::Truncate), rect.width() - 34.0, egui::TextStyle::Button);
        let at = egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(at, galley, visuals.text_color());
        let c = egui::pos2(rect.right() - 14.0, rect.center().y);
        let tri = if open { vec![c + egui::vec2(-4.5, 2.5), c + egui::vec2(4.5, 2.5), c + egui::vec2(0.0, -3.0)] } else { vec![c + egui::vec2(-4.5, -2.5), c + egui::vec2(4.5, -2.5), c + egui::vec2(0.0, 3.0)] };
        ui.painter().add(egui::Shape::convex_polygon(tri, visuals.fg_stroke.color, egui::Stroke::NONE));
    }
    if button.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // As much room under the button as the window has, less a margin; the rows scroll if they
    // need more.
    let room = (ui.ctx().content_rect().bottom() - rect.bottom() - 16.0).max(160.0);
    let rename_key = id.with("rename");
    let mut picked = None;
    let r = egui::Popup::menu(&button)
        .id(popup_id)
        .width(WIDTH)
        .align(egui::RectAlign::BOTTOM_START)
        .align_alternatives(&[])
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_min_width(WIDTH);
            let key = id.with("filter");
            let mut filter: String = ui.data_mut(|d| d.get_temp(key)).unwrap_or_default();
            let mut renaming: Option<(u64, String)> = ui.data_mut(|d| d.get_temp(rename_key));
            let sel_key = id.with("highlight");
            let shown = |filter: &str| -> Vec<&Variant> {
                let f = sim::backend::normalize(filter);
                set.variants.iter().filter(|v| f.is_empty() || sim::backend::normalize(&v.name).contains(&f)).collect()
            };
            let start = set.variants.iter().position(|v| Some(v.id) == active).unwrap_or(0);
            let mut sel: usize = ui.data_mut(|d| d.get_temp(sel_key)).unwrap_or(start);
            let before = shown(&filter).len();
            let mut moved = false;
            if before > 0 && renaming.is_none() {
                ui.input_mut(|i| {
                    if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
                        sel = (sel + 1).min(before - 1);
                        moved = true;
                    }
                    if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                        sel = sel.saturating_sub(1);
                        moved = true;
                    }
                });
            }
            let old = filter.clone();
            let fr = ui.add(theme::text_field(&mut filter).hint_text("search · right-click a variant to rename it").desired_width(WIDTH));
            if renaming.is_none() && !fr.has_focus() && filter.is_empty() {
                fr.request_focus();
            }
            if filter != old {
                sel = 0;
            }
            let list = shown(&filter);
            sel = sel.min(list.len().saturating_sub(1));
            if renaming.is_none()
                && fr.lost_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                && let Some(v) = list.get(sel)
            {
                picked = Some(Picked::Switch(v.id));
                ui.close();
            }
            ui.add_space(2.0);
            // Column heads over the rows below, at the same x as their values.
            let (head, _) = ui.allocate_exact_size(egui::vec2(ui.available_width().max(WIDTH), 16.0), egui::Sense::hover());
            let caption = |text: &str| theme::caption_text(text, theme::FAINT).text().to_owned();
            let font = theme::bold(10.5);
            let p = ui.painter();
            p.text(egui::pos2(head.left() + 10.0, head.center().y), egui::Align2::LEFT_CENTER, caption("Variant"), font.clone(), theme::FAINT);
            p.text(egui::pos2(head.right() - 86.0, head.center().y), egui::Align2::RIGHT_CENTER, caption("Win rate"), font.clone(), theme::FAINT);
            p.text(egui::pos2(head.right() - 8.0, head.center().y), egui::Align2::RIGHT_CENTER, caption("Battles"), font, theme::FAINT);

            // The rows' height: all of them if they fit under the button, else what does. Set as
            // the scroll area's least height too, since the popup's own size is last frame's.
            let used = ui.min_rect().height() + 12.0;
            let rows_h = list.len().max(1) as f32 * (ROW_H + ui.spacing().item_spacing.y);
            let h = rows_h.min((room - used).max(ROW_H * 3.0));
            egui::ScrollArea::vertical().id_salt(id.with("rows")).max_height(h).min_scrolled_height(h).auto_shrink([false, true]).show(ui, |ui| {
                ui.set_min_width(WIDTH);
                for (n, v) in list.iter().enumerate() {
                    // Being renamed: a text field in its place.
                    if let Some((rid, name)) = renaming.as_mut().filter(|(rid, _)| *rid == v.id) {
                        let rid = *rid;
                        let width = ui.available_width().max(WIDTH);
                        match name_field(ui, id.with(("name", rid)), name, width) {
                            Some(Named::Cancel) => renaming = None,
                            Some(end) => {
                                picked = Some(Picked::Rename(rid, name.clone()));
                                renaming = list.get(n + 1).filter(|_| end == Named::Next).map(|v| (v.id, v.name.clone()));
                            }
                            None => {}
                        }
                        continue;
                    }
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width().max(WIDTH), ROW_H), egui::Sense::click());
                    let on = Some(v.id) == active;
                    let p = ui.painter();
                    if n == sel || resp.hovered() {
                        p.rect_filled(rect, 2.0, theme::RAISED);
                    }
                    if on {
                        p.rect_filled(egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height())), 0.0, theme::accent());
                    }
                    let y = rect.center().y;
                    let name_clip = p.with_clip_rect(egui::Rect::from_min_max(rect.min, egui::pos2(rect.right() - 150.0, rect.bottom())).intersect(p.clip_rect()));
                    name_clip.text(egui::pos2(rect.left() + 10.0, y), egui::Align2::LEFT_CENTER, &v.name, if on { theme::bold(13.5) } else { egui::FontId::proportional(13.5) }, if on { theme::accent() } else { theme::TEXT });
                    let rate = variant_rate(v);
                    p.text(egui::pos2(rect.right() - 86.0, y), egui::Align2::RIGHT_CENTER, if rate.is_empty() { "–" } else { &rate }, egui::FontId::proportional(13.0), if rate.is_empty() { theme::FAINT } else { theme::TEXT2 });
                    let battles = v.last.as_ref().map(|r| library::group(r.battles)).unwrap_or_else(|| "not run".into());
                    p.text(egui::pos2(rect.right() - 8.0, y), egui::Align2::RIGHT_CENTER, battles, egui::FontId::proportional(12.0), theme::MUTED);
                    let mut tip = if on { "Being edited".to_string() } else { "Switch to it (the one being edited is kept as it is)".to_string() };
                    tip += "\nRight-click to rename it";
                    if let Some(r) = &v.last {
                        tip += &format!("\n\nLatest: {:.1}% of {} battles (95% CI {:.1} – {:.1}), {}", r.win_rate * 100.0, library::group(r.battles), r.ci_low * 100.0, r.ci_high * 100.0, crate::issues::ago(&r.finished));
                        if rate.ends_with('*') {
                            tip += "\n* changed since";
                        }
                    }
                    if v.mon.is_some() {
                        tip += "\nYour Pokémon is changed in this variant (2 Configure).";
                    }
                    if moved && n == sel {
                        resp.scroll_to_me(None);
                    }
                    let resp = resp.on_hover_text(tip);
                    if resp.secondary_clicked() {
                        // Another rename under way is kept first.
                        if let Some((rid, name)) = renaming.take() {
                            picked = Some(Picked::Rename(rid, name));
                        }
                        renaming = Some((v.id, v.name.clone()));
                    } else if resp.clicked() {
                        if let Some((rid, name)) = renaming.take() {
                            picked = Some(Picked::Rename(rid, name));
                        } else {
                            picked = Some(Picked::Switch(v.id));
                            ui.close();
                        }
                    }
                }
                if list.is_empty() {
                    ui.label(egui::RichText::new("No variant has that in its name").color(theme::FAINT));
                }
            });
            ui.data_mut(|d| {
                d.insert_temp(key, filter.clone());
                d.insert_temp(sel_key, sel);
                match &renaming {
                    Some(r) => d.insert_temp(rename_key, r.clone()),
                    None => d.remove::<(u64, String)>(rename_key),
                }
            });
        });
    button.on_hover_text("The battle's variants: pick one to switch to it, right-click one to rename it. Delete and more are under …");
    // A closed list starts afresh next time it opens (a rename under way is kept).
    if r.is_none() {
        let pending: Option<(u64, String)> = ui.data_mut(|d| d.get_temp(rename_key));
        ui.data_mut(|d| {
            d.remove::<String>(id.with("filter"));
            d.remove::<usize>(id.with("highlight"));
            d.remove::<(u64, String)>(rename_key);
        });
        if let Some((rid, name)) = pending {
            return Some(Picked::Rename(rid, name));
        }
    }
    picked.filter(|p| !matches!(p, Picked::Switch(id) if Some(*id) == active))
}

/// `base` at `level`: the stats worked out again from its IVs, EVs (or DVs and stat exp) and
/// nature; everything else as it is.
fn at_level(game: &sim::game::Game, base: &MonConfig, level: u8) -> MonConfig {
    let rules = game.backend.edit_rules();
    let mut cfg = base.clone();
    cfg.level = level;
    cfg.normalize(&rules);
    cfg.stats = game.backend.calc_stats(&cfg);
    cfg.normalize(&rules);
    cfg
}

/// The same Pokémon apart from its level and the stats that follow from it.
fn same_but_level(a: &MonConfig, b: &MonConfig) -> bool {
    (a.species, a.moves, a.pp, a.ivs, a.evs, a.item, a.ability) == (b.species, b.moves, b.pp, b.ivs, b.evs, b.item, b.ability)
}

/// The stats whose EVs can be tested: all six, or HP, Atk, Def, Spe and Special (one stat
/// experience) in Generations 1 and 2.
fn ev_stats(dvs: bool) -> Vec<usize> {
    if dvs { (0..5).collect() } else { (0..6).collect() }
}

/// A stat's short and long name: ("Atk", "Attack").
fn ev_stat_name(stat: usize, dvs: bool) -> (&'static str, &'static str) {
    match stat {
        0 => ("HP", "HP"),
        1 => ("Atk", "Attack"),
        2 => ("Def", "Defense"),
        3 => ("Spe", "Speed"),
        4 if dvs => ("Spc", "Special"),
        4 => ("SpA", "Sp. Atk"),
        _ => ("SpD", "Sp. Def"),
    }
}

/// What is counted: "EVs", or "stat exp" in Generations 1 and 2.
fn ev_unit(dvs: bool) -> &'static str {
    if dvs { "stat exp" } else { "EVs" }
}

/// The values a test across EVs tries, from `lo` to `hi`. From Generation 3 on, in steps of 4 (4
/// EVs are one stat point at level 100): 0–12 is 0, 4, 8, 12. In Generations 1 and 2 a stat gets
/// ceil(sqrt(stat exp)) / 4 points (at most 63), so steps of 4 there would mostly change nothing:
/// instead `lo` and each value from which the stat is one point higher, (4k − 1)² + 1 (10, 50,
/// 122, … 63,002), the same one stat point at level 100 a step.
fn ev_values(dvs: bool, lo: u16, hi: u16) -> Vec<u16> {
    if !dvs {
        return (lo..=hi).step_by(4).collect();
    }
    let mut out = vec![lo];
    out.extend((1..=63u32).map(|k| ((4 * k - 1).pow(2) + 1) as u16).filter(|&x| x > lo && x <= hi));
    out
}

/// Your Pokémon with `stat`'s EVs (stat experience) at `value`, its stats worked out again.
fn at_ev(game: &sim::game::Game, base: &MonConfig, stat: usize, value: u16) -> MonConfig {
    let rules = game.backend.edit_rules();
    let mut cfg = base.clone();
    cfg.evs[stat] = value;
    if rules.uses_dvs() && stat == 4 {
        cfg.evs[5] = value;
    }
    cfg.normalize(&rules);
    cfg.stats = game.backend.calc_stats(&cfg);
    cfg.normalize(&rules);
    cfg
}

/// The same Pokémon apart from `stat`'s EVs and the stats that follow from them.
fn same_but_ev(a: &MonConfig, b: &MonConfig, stat: usize, dvs: bool) -> bool {
    let others = |m: &MonConfig| {
        let mut e = m.evs;
        e[stat] = 0;
        if dvs && stat == 4 {
            e[5] = 0;
        }
        e
    };
    (a.species, a.level, a.moves, a.pp, a.ivs, others(a), a.item, a.ability) == (b.species, b.level, b.moves, b.pp, b.ivs, others(b), b.item, b.ability)
}

/// The same Pokémon apart from the PP of the move in `slot`.
fn same_but_pp(a: &MonConfig, b: &MonConfig, slot: usize) -> bool {
    let mut a = a.clone();
    a.pp[slot] = b.pp[slot];
    a == *b
}

/// A win rate as a bar, with its 95% CI as a line across it.
pub(super) fn rate_bar(ui: &mut egui::Ui, r: &VariantResult) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(140.0, 10.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 3.0, theme::RAISED);
    let x = |v: f64| rect.min.x + rect.width() * v.clamp(0.0, 1.0) as f32;
    p.rect_filled(egui::Rect::from_min_max(rect.min, egui::pos2(x(r.win_rate).max(rect.min.x + 2.0), rect.max.y)), 3.0, theme::accent());
    p.line_segment([egui::pos2(x(r.ci_low), rect.center().y), egui::pos2(x(r.ci_high), rect.center().y)], egui::Stroke::new(1.5, theme::TEXT));
    resp.on_hover_text(format!("{:.1}% (95% CI {:.1} – {:.1})", r.win_rate * 100.0, r.ci_low * 100.0, r.ci_high * 100.0));
}

/// A running comparison's numbers: what it is doing, how far along, and each row so far.
pub(super) fn live_view(ui: &mut egui::Ui, id: &str, what: &str, live: &Live, elapsed: Duration, stopping: bool) {
    ui.horizontal(|ui| {
        ui.spinner();
        ui.label(egui::RichText::new(if stopping { "Stopping…".to_string() } else { live.phase.clone() }).bold());
        let done: u64 = live.rows.iter().map(|r| r.done).sum();
        let total = live.most * live.rows.iter().filter(|r| r.error.is_none()).count() as u64;
        ui.add_sized([200.0, 8.0], egui::ProgressBar::new(done as f32 / total.max(1) as f32).desired_height(8.0).fill(theme::accent()).corner_radius(2));
        if let Some(t) = super::time_left(done, total, elapsed) {
            ui.label(egui::RichText::new(format!("{t} left at most")).size(12.5).color(theme::MUTED));
        }
    });
    egui::Grid::new(id).striped(true).num_columns(4).spacing([16.0, 4.0]).show(ui, |ui| {
        for h in [what, "Battles", "Win rate", "95% CI"] {
            ui.label(egui::RichText::new(h).size(12.0).color(theme::MUTED));
        }
        ui.end_row();
        for r in &live.rows {
            ui.label(egui::RichText::new(&r.name).bold());
            if let Some(e) = &r.error {
                ui.label(egui::RichText::new("cannot run").color(theme::BAD)).on_hover_text(e);
                ui.label("");
                ui.label("");
            } else {
                let (lo, hi) = sim::stats::wilson(r.wins, r.decided);
                ui.label(egui::RichText::new(library::group(r.done)).monospace());
                ui.label(egui::RichText::new(format!("{:.1}%", r.wins as f64 * 100.0 / r.decided.max(1) as f64)).bold());
                ui.label(egui::RichText::new(format!("{:.1} – {:.1}", lo * 100.0, hi * 100.0)).size(12.5).color(theme::MUTED));
            }
            ui.end_row();
        }
    });
}

/// The number of battles on a test card: the run presets as a toggle, as in the top bar, so a
/// common number is one click, and beside it the box for any other number. The two follow each
/// other: a click puts its number in the box, and a typed number that is a preset lights its chip.
fn runs_picker(ui: &mut egui::Ui, runs: &mut u64, presets: &[u64], enabled: bool) {
    let items: Vec<(String, bool)> = presets.iter().map(|&n| (library::short_count(n), n == *runs)).collect();
    if let Some(i) = theme::segmented(ui, &items).filter(|_| enabled) {
        *runs = presets[i];
    }
    ui.add_enabled(enabled, egui::DragValue::new(runs).range(10..=1_000_000).speed(10)).on_hover_text("or type any number of battles");
}

#[cfg(test)]
mod tests {
    use super::super::{App, PathOverrides, load_game_and_state};
    use super::*;
    use super::tests_support::test_state;
    use sim::game::Game;
    use std::sync::Arc;

    /// Draw a step for one frame without a window.
    fn draw(app: &mut App, screen: Screen) {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0))), ..Default::default() };
        app.screen = screen;
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| match screen {
                Screen::Configure => app.configure_screen(ui),
                Screen::Strategy => app.strategy_screen(ui),
                Screen::Test => app.run_screen(ui),
                _ => {}
            });
        });
    }

    fn load(app: &mut App, game: &Arc<Game>) {
        let loaded = load_game_and_state(PathOverrides::default(), Some(game.clone()), app.state.clone(), true, vec![emu::Buttons::A], app.mon.clone());
        app.loading = None;
        app.finish_load(loaded);
        assert!(app.prepared.is_some(), "{:?}", app.setup_error);
    }

    #[test]
    fn a_battle_keeps_its_variants() {
        let Some((game, state)) = test_state("keeps") else { return };
        let mut app = App::new(PathOverrides::default());
        app.state = state.clone();
        app.enter_variants();
        assert!(app.variants.is_none());
        load(&mut app, &game);
        // The strategy in the editor became the battle's first variant.
        let set = app.variants.as_ref().unwrap();
        assert_eq!(set.variants.len(), 1);
        assert!(!set.trainer.is_empty() && set.battle.contains("Raichu"), "{set:?}");
        let first = app.active_variant().unwrap().id;

        // Edits go into the variant being edited.
        app.text = "default: Thunder\n".into();
        app.flush_variants();
        assert_eq!(app.active_variant().unwrap().strategy, "default: Thunder\n");

        // A copy to change; switching back brings the first one's text.
        app.duplicate_variant();
        let second = app.active_variant().unwrap().id;
        assert_ne!(first, second);
        app.text = "default: Thunderbolt\n".into();
        app.flush_variants();
        app.activate_variant(first);
        assert_eq!(app.text, "default: Thunder\n");

        // Loaded again later (another launch): the last one edited comes back, both kept.
        let mut again = App::new(PathOverrides::default());
        again.state = state.clone();
        again.enter_variants();
        assert_eq!(again.text, "default: Thunder\n");
        assert_eq!(again.variants.as_ref().unwrap().variants.len(), 2);

        // Several copies at once: the editor stays on the one copied, the copies have its text.
        again.duplicate_variant_n(3);
        let set = again.variants.as_ref().unwrap();
        assert_eq!(set.variants.len(), 5);
        assert_eq!(again.active_variant().map(|v| v.id), Some(first));
        let copies: Vec<_> = set.variants.iter().filter(|v| v.name.contains("copy") && v.id != second).collect();
        assert_eq!(copies.len(), 3, "{set:?}");
        assert!(copies.iter().all(|v| v.strategy == "default: Thunder\n" && v.strategy_path.is_none()));
        let first_name = &set.get(first).unwrap().name;
        // The first duplicate above is already "<name> copy".
        for (i, v) in copies.iter().enumerate() {
            assert_eq!(v.name, format!("{first_name} copy {}", i + 2));
        }
        for id in copies.iter().map(|v| v.id).collect::<Vec<_>>() {
            again.delete_variant(id);
        }

        // A saved test with the second variant's strategy is that variant; another one is apart
        // from them, and its edits change no variant.
        let mut spec = app.current_spec();
        spec.strategy = "default: Thunderbolt\n".into();
        app.apply_spec(&spec);
        assert_eq!(app.active_variant().map(|v| v.id), Some(second));
        spec.strategy = "default: Growl\n".into();
        app.apply_spec(&spec);
        assert!(app.detached && app.active_variant().is_none());
        app.text = "default: Growl\nfoo".into();
        app.flush_variants();
        let set = variants::load_for(&state).unwrap();
        assert!(set.variants.iter().all(|v| !v.strategy.contains("Growl")));

        // Saving it as a variant makes a third.
        app.do_acts(vec![Act::SaveDetached]);
        assert!(!app.detached);
        assert_eq!(app.variants.as_ref().unwrap().variants.len(), 3);
        app.flush_variants();
        assert_eq!(variants::load_for(&state).unwrap().variants.len(), 3);
        // Opening a file with another variant's text switches to that one; the one being edited
        // keeps its own text.
        app.activate_variant(first);
        let file = std::path::Path::new(&state).with_extension("strat");
        std::fs::write(&file, "default: Thunderbolt\n").unwrap();
        app.open_strategy(file.clone());
        assert_eq!(app.active_variant().map(|v| v.id), Some(second));
        let kept = |app: &App, id: u64| app.variants.as_ref().unwrap().get(id).unwrap().strategy.clone();
        assert_eq!(kept(&app, first), "default: Thunder\n");
        // A file with new text is a new variant, named after it.
        std::fs::write(&file, "default: Growl\ndefault2: x\n").unwrap();
        app.open_strategy(file.clone());
        assert_eq!(app.active_variant().map(|v| v.name.as_str()), Some("keeps"));
        assert_eq!(kept(&app, second), "default: Thunderbolt\n");

        // Deleting the one being edited goes to another without writing over it.
        let gone = app.active_variant().unwrap().id;
        app.delete_variant(gone);
        assert!(app.variants.as_ref().unwrap().get(gone).is_none());
        assert_eq!(kept(&app, first), "default: Thunder\n");
        assert_eq!(kept(&app, second), "default: Thunderbolt\n");
        assert_eq!(app.text, kept(&app, app.active_variant().unwrap().id));

        for screen in [Screen::Configure, Screen::Strategy, Screen::Test] {
            draw(&mut app, screen);
        }
    }

    #[test]
    fn variants_are_compared_on_the_same_battles() {
        let Some((game, state)) = test_state("compare") else { return };
        let mut app = App::new(PathOverrides::default());
        app.state = state.clone();
        app.enter_variants();
        load(&mut app, &game);
        app.text = "default: Thunder\n".into();
        app.flush_variants();
        app.duplicate_variant();
        app.text = "default: Thunderbolt\n".into();
        app.flush_variants();
        app.threads = 2;
        app.prefs.compare_until_clear = false;
        app.prefs.compare_runs = 6;
        app.start_compare();
        assert!(app.compare.is_some(), "{:?}", app.compare_not_ready());
        let started = Instant::now();
        while !app.compare.as_ref().unwrap().is_finished() {
            assert!(started.elapsed().as_secs() < 600, "the comparison never finished");
            std::thread::sleep(Duration::from_millis(50));
        }
        app.poll_compare(&egui::Context::default());
        let set = app.variants.as_ref().unwrap();
        let c = set.comparison.as_ref().expect("a comparison");
        assert_eq!(c.rows.len(), 2);
        for row in &c.rows {
            let r = row.result.as_ref().unwrap_or_else(|| panic!("{row:?}"));
            assert_eq!(r.battles, 6);
            assert!(library::read_meta(&r.dir).is_some_and(|m| m.source == "compare"));
            // The same battles: runs 0 to 5 of the same seed.
            let runs: Vec<u64> = library::load_records(&r.dir).unwrap().iter().map(|x| x.run).collect();
            assert_eq!(runs, (0..6).collect::<Vec<_>>());
            assert!(set.get(row.id).unwrap().last.is_some());
        }
        // A Raichu at level 100 wins either way.
        assert!(c.rows.iter().all(|r| r.result.as_ref().unwrap().win_rate > 0.5), "{c:?}");
        assert!(!c.verdict.is_empty());
        // The card shows it.
        draw(&mut app, Screen::Test);
    }

    #[test]
    fn a_strategy_is_tested_at_each_level_with_the_stats_for_it() {
        let Some((game, state)) = test_state("levels") else { return };
        let mut app = App::new(PathOverrides::default());
        app.state = state.clone();
        app.enter_variants();
        load(&mut app, &game);
        app.text = "default: Thunderbolt\n".into();
        app.flush_variants();
        app.threads = 2;
        // On the emulator: the test checks how many frames wins and losses took, which the
        // native engine (the default) doesn't count.
        app.mode = sim::driver::RngMode::Authentic;
        app.prefs.levels_runs = 4;
        // Five either side of its own level, kept within 1-100.
        assert_eq!(app.levels_range(), (95, 100));
        app.levels = (100, 97);
        assert_eq!(app.levels_range(), (97, 100));
        app.start_levels();
        assert!(app.compare.as_ref().is_some_and(|c| c.kind == Kind::Levels), "{:?}", app.levels_not_ready());
        assert_eq!(app.compare_not_ready(), Some("levels are being tested"));
        let started = Instant::now();
        while !app.compare.as_ref().unwrap().is_finished() {
            assert!(started.elapsed().as_secs() < 600, "the test across levels never finished");
            std::thread::sleep(Duration::from_millis(50));
        }
        app.poll_compare(&egui::Context::default());
        let set = app.variants.as_ref().unwrap();
        // Kept apart from the variants' own numbers and comparison.
        assert!(set.comparison.is_none() && set.variants.iter().all(|v| v.last.is_none()));
        let c = set.levels.as_ref().expect("a test across levels");
        assert_eq!(c.rows.iter().map(|r| r.id).collect::<Vec<_>>(), vec![97, 98, 99, 100]);
        let lead = app.prepared.as_ref().unwrap().lead.clone().unwrap();
        let mut hp = 0;
        for row in &c.rows {
            let r = row.result.as_ref().unwrap_or_else(|| panic!("{row:?}"));
            assert_eq!(r.battles, 4);
            assert!(library::read_meta(&r.dir).is_some_and(|m| m.source == "levels" && m.spec.name.ends_with(&format!("Level {}", row.id))));
            let runs: Vec<u64> = library::load_records(&r.dir).unwrap().iter().map(|x| x.run).collect();
            assert_eq!(runs, (0..4).collect::<Vec<_>>());
            // How long its wins and losses took (each level has one or the other).
            assert!(r.win_frames.or(r.loss_frames).is_some_and(|(mean, median)| mean > 0.0 && median > 0.0), "{r:?}");
            // Its own level runs as the save state has it; the others with their stats worked out.
            let mon = r.mon.clone().unwrap_or_else(|| lead.clone());
            assert_eq!(mon.level as u64, row.id);
            assert_eq!(mon.stats, game.backend.calc_stats(&mon));
            assert!(mon.stats[0] > hp, "{c:?}");
            hp = mon.stats[0];
        }
        assert!(c.rows[3].result.as_ref().unwrap().mon.is_none());
        assert!(c.verdict.contains("level 97") && c.verdict.contains("level 100"), "{}", c.verdict);
        draw(&mut app, Screen::Test);
    }

    /// Steps of 4 EVs; in Generations 1 and 2, one stat point at level 100 a step.
    #[test]
    fn ev_values_step_a_stat_point_at_a_time() {
        assert_eq!(ev_values(false, 0, 12), vec![0, 4, 8, 12]);
        assert_eq!(ev_values(false, 2, 13), vec![2, 6, 10]);
        assert_eq!(ev_values(false, 0, 252).len(), 64);
        assert_eq!(ev_values(true, 0, 130), vec![0, 10, 50, 122]);
        assert_eq!(ev_values(true, 20, 20), vec![20]);
        let all = ev_values(true, 0, 65535);
        assert_eq!((all.len(), all.last()), (64, Some(&63002)));
        // Each step is one more point of ceil(sqrt(x)) / 4 (at most 255 / 4).
        let points = |x: u16| ((x as f64).sqrt().ceil().min(255.0) as u32) / 4;
        for (k, w) in all.windows(2).enumerate() {
            assert_eq!((points(w[0]), points(w[1]), points(w[1] - 1)), (k as u32, k as u32 + 1, k as u32), "{w:?}");
        }
    }

    #[test]
    fn a_strategy_is_tested_across_one_stats_evs() {
        let Some((game, state)) = test_state("evs") else { return };
        let mut app = App::new(PathOverrides::default());
        app.state = state.clone();
        app.enter_variants();
        load(&mut app, &game);
        app.text = "default: Thunderbolt\n".into();
        app.flush_variants();
        app.threads = 2;
        app.prefs.evs_runs = 4;
        app.prefs.ev_stat = 3;
        let dvs = game.backend.edit_rules().uses_dvs();
        app.evs = Some((if dvs { 130 } else { 12 }, 0));
        app.start_evs();
        assert!(app.compare.as_ref().is_some_and(|c| c.kind == Kind::Evs), "{:?}", app.evs_not_ready());
        assert_eq!(app.compare_not_ready(), Some("EVs are being tested"));
        let started = Instant::now();
        while !app.compare.as_ref().unwrap().is_finished() {
            assert!(started.elapsed().as_secs() < 600, "the test across EVs never finished");
            std::thread::sleep(Duration::from_millis(50));
        }
        app.poll_compare(&egui::Context::default());
        let set = app.variants.as_ref().unwrap();
        assert!(set.comparison.is_none() && set.levels.is_none());
        let c = set.evs.as_ref().expect("a test across EVs");
        assert_eq!(c.stat, "Spe");
        let want: Vec<u64> = if dvs { vec![0, 10, 50, 122] } else { vec![0, 4, 8, 12] };
        assert_eq!(c.rows.iter().map(|r| r.id).collect::<Vec<_>>(), want);
        let lead = app.prepared.as_ref().unwrap().lead.clone().unwrap();
        let mut speed = 0;
        for row in &c.rows {
            let r = row.result.as_ref().unwrap_or_else(|| panic!("{row:?}"));
            assert_eq!(r.battles, 4);
            assert!(library::read_meta(&r.dir).is_some_and(|m| m.source == "evs" && m.spec.name.ends_with(&row.name)), "{}", row.name);
            let mon = r.mon.clone().unwrap_or_else(|| lead.clone());
            assert_eq!(mon.evs[3] as u64, row.id);
            assert_eq!((mon.level, mon.stats), (lead.level, game.backend.calc_stats(&mon)));
            assert!(mon.stats[3] >= speed, "{c:?}");
            speed = mon.stats[3];
        }
        assert!(c.verdict.contains(&c.rows[0].name), "{}", c.verdict);
        draw(&mut app, Screen::Test);
        let out = crate::prefs::use_temp_dir().join("evs-graphic.png");
        app.save_graphic_to(super::super::graphics_ui::Graphic::Evs, &out).expect("the graphic has its data").unwrap();
        assert!(std::fs::metadata(&out).unwrap().len() > 10_000);
    }

    /// Growl starting at 0 to 3 PP with nothing else to use: Struggle from the turn after it runs
    /// out, on the native engine and on the emulator.
    #[test]
    fn a_strategy_is_tested_across_a_moves_pp() {
        let Some((game, state)) = test_state("pps") else { return };
        let mut app = App::new(PathOverrides::default());
        app.state = state.clone();
        app.enter_variants();
        load(&mut app, &game);
        // Raichu knows Thunder, Thunderbolt and Growl (40 PP, 64 with PP Ups).
        assert_eq!((app.pp_slot(), app.pps_range()), (0, (0, 10)));
        app.pp_slot = 2;
        assert_eq!((app.pps_range(), app.pp_max()), ((0, 40), 64));
        let mut mon = app.prepared.as_ref().unwrap().lead.clone().unwrap();
        (mon.pp[0], mon.pp[1]) = (0, 0);
        app.mon = Some(mon.clone());
        app.text = "default: Growl\n".into();
        app.flush_variants();
        app.threads = 2;
        for mode in [sim::driver::RngMode::Parity, sim::driver::RngMode::Authentic] {
            app.mode = mode;
            // Set each time: drawing the card puts it up to its least, 10.
            app.prefs.pps_runs = 4;
            app.pps = Some((3, 0));
            app.start_pps();
            assert!(app.compare.as_ref().is_some_and(|c| c.kind == Kind::Pps), "{:?}", app.pps_not_ready());
            assert_eq!(app.compare_not_ready(), Some("PP values are being tested"));
            let started = Instant::now();
            while !app.compare.as_ref().unwrap().is_finished() {
                assert!(started.elapsed().as_secs() < 600, "the test across PP never finished");
                std::thread::sleep(Duration::from_millis(50));
            }
            app.poll_compare(&egui::Context::default());
            let set = app.variants.as_ref().unwrap();
            assert!(set.comparison.is_none() && set.levels.is_none() && set.evs.is_none());
            let c = set.pps.as_ref().expect("a test across PP");
            assert_eq!(c.stat, "Growl");
            assert_eq!(c.rows.iter().map(|r| r.id).collect::<Vec<_>>(), vec![0, 1, 2, 3]);
            for row in &c.rows {
                let r = row.result.as_ref().unwrap_or_else(|| panic!("{row:?}"));
                assert_eq!(r.battles, 4);
                assert!(library::read_meta(&r.dir).is_some_and(|m| m.source == "pps" && m.spec.name.ends_with(&row.name)), "{}", row.name);
                let mut want = mon.clone();
                want.pp[2] = row.id as u8;
                assert_eq!(r.mon.as_ref(), Some(&want), "only the move's PP differ");
                for x in library::load_records(&r.dir).unwrap() {
                    assert_eq!(x.struggled, Some(row.id as u32 + 1), "{mode:?}, {} PP, run {}", row.id, x.run);
                }
                assert_eq!(r.struggled.map(|(w, l)| w + l), Some(4));
            }
            assert!(c.verdict.contains("0 Growl PP") && c.verdict.contains("3 Growl PP"), "{}", c.verdict);
            assert!(c.settings.contains("Growl PP 0–3"), "{}", c.settings);
            draw(&mut app, Screen::Test);
        }
        let out = crate::prefs::use_temp_dir().join("pps-graphic.png");
        app.save_graphic_to(super::super::graphics_ui::Graphic::Pps, &out).expect("the graphic has its data").unwrap();
        assert!(std::fs::metadata(&out).unwrap().len() > 10_000);
    }

    /// A test across a range keeps the turn logs of the first battles only, and the battles after
    /// them are the same battles as with their logs.
    #[test]
    fn a_range_test_keeps_the_first_turn_logs() {
        let Some((game, state)) = test_state("pps-logs") else { return };
        let mut app = App::new(PathOverrides::default());
        app.state = state.clone();
        app.enter_variants();
        load(&mut app, &game);
        app.text = "default: Thunder\n".into();
        app.flush_variants();
        app.threads = 2;
        app.mode = sim::driver::RngMode::Parity;
        app.prefs.pps_runs = compare::LOGGED + 200;
        app.pps = Some((1, 1));
        app.start_pps();
        while !app.compare.as_ref().unwrap().is_finished() {
            std::thread::sleep(Duration::from_millis(50));
        }
        app.poll_compare(&egui::Context::default());
        let r = app.variants.as_ref().unwrap().pps.as_ref().unwrap().rows[0].result.clone().unwrap();
        let got = library::load_records(&r.dir).unwrap();
        assert_eq!(got.iter().map(|x| x.run).collect::<Vec<_>>(), (0..compare::LOGGED + 200).collect::<Vec<_>>());
        assert!(got.iter().all(|x| x.log.is_empty() == (x.run >= compare::LOGGED)));
        // The last ones again, with their logs.
        let p = sim::prepare(&game, &std::fs::read(&state).unwrap(), &sim::SetupOptions { mon: r.mon.clone(), ..Default::default() }).unwrap();
        let (s, _) = sim::load_strategy(&app.text, &game, &p.info).unwrap();
        let config = library::read_meta(&r.dir).unwrap().spec.run_config(&game);
        let driver = sim::driver::Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config, master_seed: app.seed };
        let runner = sim::runner::Runner { driver: &driver, threads: 2, stop: sim::runner::StopRule { max_runs: 200, until_ci: None, first: compare::LOGGED } };
        let logged = runner.run(&Default::default(), &|_| {});
        for (mut a, b) in logged.into_iter().zip(&got[compare::LOGGED as usize..]) {
            assert!(!a.log.is_empty());
            a.log.clear();
            assert_eq!(serde_json::to_string(&a).unwrap(), serde_json::to_string(b).unwrap());
        }
    }

    /// Typing in "from", then in "to": a box being typed in changes nothing until the typing
    /// ends, and the box left keeps what was typed in it (typing 80 in "to" used to go through 8
    /// and pull "from" down to 8; 100 went through 1). The other box moves only to keep the
    /// lowest at or below the highest, once neither is being typed in.
    #[test]
    fn typing_one_level_box_leaves_the_other_alone() {
        let Some((game, state)) = test_state("levels-typing") else { return };
        let mut app = App::new(PathOverrides::default());
        app.state = state.clone();
        app.enter_variants();
        load(&mut app, &game);
        assert_eq!(app.levels_entered(), (95, 100));
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let frame = |app: &mut App, events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0))), events, ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.levels_card(ui));
            });
        };
        let key = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
        // The text in the field being typed in, if one is.
        let typing = || ctx.memory(|m| m.focused()).and_then(|id| ctx.data_mut(|d| d.get_temp::<String>(id)));
        // Tab along to the number field showing `shown`, as a keyboard user would.
        let tab_to = |app: &mut App, shown: &str| {
            for _ in 0..30 {
                frame(app, vec![key(egui::Key::Tab)]);
                frame(app, vec![]);
                if typing().as_deref() == Some(shown) {
                    return;
                }
            }
            panic!("no field showing {shown}");
        };
        let type_in = |app: &mut App, text: &str| {
            for c in text.chars() {
                frame(app, vec![egui::Event::Text(c.to_string())]);
            }
        };
        frame(&mut app, vec![]);

        tab_to(&mut app, "95");
        type_in(&mut app, "60");
        assert_eq!(app.levels_entered(), (95, 100), "nothing changes while typing");
        tab_to(&mut app, "100");
        assert_eq!(app.levels_entered(), (60, 100), "\"from\" took effect on leaving it");
        type_in(&mut app, "8");
        assert_eq!(app.levels_entered(), (60, 100), "a half-typed 80 moves nothing");
        type_in(&mut app, "0");
        frame(&mut app, vec![key(egui::Key::Enter)]);
        frame(&mut app, vec![]);
        assert_eq!(app.levels_entered(), (60, 80), "\"from\" kept its 60");
        assert_eq!(app.levels_range(), (60, 80));

        // "to" typed below "from": "from" moves down to it once the typing ends.
        tab_to(&mut app, "80");
        type_in(&mut app, "20");
        assert_eq!(app.levels_entered(), (60, 80));
        frame(&mut app, vec![key(egui::Key::Enter)]);
        frame(&mut app, vec![]);
        assert_eq!(app.levels_entered(), (20, 20));

        // "from" typed above "to": "to" moves up to it.
        tab_to(&mut app, "20");
        type_in(&mut app, "90");
        frame(&mut app, vec![key(egui::Key::Enter)]);
        frame(&mut app, vec![]);
        assert_eq!(app.levels_entered(), (90, 90));
    }
}

#[cfg(test)]
mod picking {
    use super::super::{App, PathOverrides};
    use super::*;

    /// The card on 4 Test, driven by clicks and keys: no game needed.
    struct Card {
        app: App,
        ctx: egui::Context,
    }

    impl Card {
        fn new(name: &str) -> Card {
            let dir = crate::prefs::use_temp_dir();
            let mut app = App::new(PathOverrides::default());
            let state = dir.join(format!("picking-{name}.save_state")).display().to_string();
            let mut set = variants::new_for(&state);
            set.active = Some(set.add("Variant 1", "default: Tackle\n".into(), None, None));
            set.add("Growl first", "default: Growl\n".into(), None, None);
            app.state = state;
            app.text = "default: Tackle\n".into();
            app.variants = Some(set);
            let ctx = egui::Context::default();
            theme::apply(&ctx);
            Card { app, ctx }
        }

        fn set(&self) -> &variants::VariantSet {
            self.app.variants.as_ref().unwrap()
        }

        fn ticked(&self) -> Vec<&str> {
            self.set().to_compare().iter().map(|v| v.name.as_str()).collect()
        }

        /// One frame: the app's shortcuts, then the card, in the order the app runs them.
        fn frame(&mut self, events: Vec<egui::Event>) {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1100.0, 900.0))), events, ..Default::default() };
            let app = &mut self.app;
            let _ = self.ctx.run(input, |ctx| {
                app.shortcuts(ctx);
                egui::CentralPanel::default().show(ctx, |ui| app.compare_card(ui));
            });
        }

        fn click(&mut self, variant: u64, button: egui::PointerButton) {
            self.frame(vec![]);
            let pos = self.ctx.read_response(cell_id(variant)).expect("the variant is listed").rect.left_center() + egui::vec2(40.0, 0.0);
            let press = |pressed| egui::Event::PointerButton { pos, button, pressed, modifiers: egui::Modifiers::NONE };
            self.frame(vec![egui::Event::PointerMoved(pos)]);
            self.frame(vec![press(true)]);
            self.frame(vec![press(false)]);
            self.frame(vec![]);
            self.frame(vec![]);
        }

        fn key(&mut self, key: egui::Key) {
            let event = |pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE };
            self.frame(vec![event(true)]);
            self.frame(vec![event(false)]);
            self.frame(vec![]);
        }
    }

    /// What the step menu makes for a move taken from stage 0 to -6.
    fn stages(name: &str) -> Vec<(String, String)> {
        (0..=6).map(|n| (if n == 0 { format!("{name} to 0") } else { format!("{name} to -{n}") }, format!("default: Tackle\n# {n}\n"))).collect()
    }

    /// Variants made from a step are the only ones ticked, as a group of their own, the newest
    /// first; the group made before closes.
    #[test]
    fn variants_from_a_step_are_the_only_ones_ticked() {
        let mut card = Card::new("step");
        card.app.add_swept_variants(stages("Tail Whip"), "Pidgey");
        card.frame(vec![]);
        assert_eq!(card.ticked(), ["Tail Whip to 0", "Tail Whip to -1", "Tail Whip to -2", "Tail Whip to -3", "Tail Whip to -4", "Tail Whip to -5", "Tail Whip to -6"]);
        assert_eq!(card.set().active, Some(1), "still editing the one copied");
        card.app.add_swept_variants(stages("Growl"), "");
        card.frame(vec![]);
        assert_eq!(card.ticked().len(), 7);
        assert!(card.ticked().iter().all(|n| n.starts_with("Growl to")));
        let groups = card.set().groups();
        let heads: Vec<(&str, &str)> = groups.iter().map(|(b, _)| b.map_or(("", ""), |b| (b.name.as_str(), b.about.as_str()))).collect();
        assert_eq!(heads, [("Growl, 0 to -6", "from Variant 1"), ("Tail Whip, 0 to -6", "against Pidgey · from Variant 1"), ("", "")]);
        assert_eq!((card.app.picker.open[&2], card.app.picker.open[&1], card.app.picker.open[&0]), (true, false, true));
        // Kept with the battle.
        let back = variants::load_for(&card.app.state).unwrap();
        assert_eq!((back.batches.len(), back.to_compare().len()), (2, 7));
    }

    #[test]
    fn a_click_ticks_and_names_are_typed_in_place() {
        let mut card = Card::new("rename");
        card.click(2, egui::PointerButton::Primary);
        assert_eq!(card.ticked(), ["Variant 1"]);
        card.click(2, egui::PointerButton::Primary);
        assert_eq!(card.ticked().len(), 2);

        // Right-click, type over the name, Tab on to the next, Enter.
        card.click(1, egui::PointerButton::Secondary);
        card.frame(vec![egui::Event::Text("Tackle only".into())]);
        card.key(egui::Key::Tab);
        assert_eq!(card.set().get(1).unwrap().name, "Tackle only");
        card.frame(vec![egui::Event::Text("Growl, then Tackle".into())]);
        card.key(egui::Key::Enter);
        assert_eq!(card.set().get(2).unwrap().name, "Growl, then Tackle");
        assert!(card.app.picker.renaming.is_none());

        // Escape leaves the name, though the app's shortcuts take the key first.
        card.click(1, egui::PointerButton::Secondary);
        card.frame(vec![egui::Event::Text("Nope".into())]);
        card.key(egui::Key::Escape);
        assert!(card.app.picker.renaming.is_none());
        assert_eq!(card.set().get(1).unwrap().name, "Tackle only");
        assert_eq!(card.ticked().len(), 2, "renaming ticks nothing");
    }

    /// Pictures of the card, `picker-*.png` in `SNAPSHOT_DIR` (else the temp folder's
    /// `battlesim-snapshots`): run with `cargo test -p gui picker_pictures -- --ignored`.
    /// `PICKER_SET` pictures the variants in that file (only read).
    #[test]
    #[ignore]
    fn picker_pictures() {
        let out = std::env::var("SNAPSHOT_DIR").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("battlesim-snapshots"));
        std::fs::create_dir_all(&out).unwrap();
        let Some(mut renderer) = crate::export::Renderer::new() else { return };
        let Card { mut app, ctx } = Card::new("pictures");
        app.add_swept_variants(stages("Tail Whip"), "Pidgey");
        app.duplicate_variant_n(3);
        app.add_swept_variants(stages("Sand-Attack"), "Pidgeotto");
        if let Some(mut set) = std::env::var("PICKER_SET").ok().and_then(|f| variants::read_file(std::path::Path::new(&f))) {
            let own = app.variants.as_ref().unwrap();
            (set.state, set.file) = (own.state.clone(), own.file.clone());
            app.variants = Some(set);
            app.picker = Picker::default();
        }
        for (name, width) in [("wide", 1400.0), ("narrow", 900.0), ("renaming", 1400.0)] {
            if name == "renaming" {
                let v = app.variants.as_ref().unwrap().to_compare()[1];
                app.picker.renaming = Some((Renaming::Variant(v.id), v.name.clone()));
            }
            let picture = renderer.render(&ctx, egui::vec2(width, 800.0), 1.0, 3, false, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.compare_card(ui));
            });
            picture.save(out.join(format!("picker-{name}.png"))).unwrap();
        }
    }
}

#[cfg(test)]
mod rounds {
    use super::tests_support::*;

    /// A comparison runs in rounds: two rounds of 3 battles are the same battles as one of 6.
    #[test]
    fn rounds_carry_on_where_the_last_stopped() {
        use sim::driver::{Driver, RunConfig};
        use sim::runner::{Runner, StopRule};
        use std::sync::atomic::AtomicBool;
        let Some((game, state)) = test_state("rounds") else { return };
        let p = sim::prepare(&game, &std::fs::read(&state).unwrap(), &Default::default()).unwrap();
        let (s, _) = sim::load_strategy("default: Thunder", &game, &p.info).unwrap();
        let driver = Driver { game: &game, strategy: &s, snapshot: &p.snapshot, machine: p.machine, config: RunConfig::default(), master_seed: 7 };
        let run = |first: u64, n: u64| {
            let runner = Runner { driver: &driver, threads: 2, stop: StopRule { max_runs: n, until_ci: None, first } };
            runner.run(&AtomicBool::new(false), &|_| {}).into_iter().map(|r| (r.run, r.outcome, r.turns, r.frames)).collect::<Vec<_>>()
        };
        let mut two = run(0, 3);
        two.extend(run(3, 3));
        assert_eq!(two, run(0, 6));
    }
}

#[cfg(test)]
mod tests_support {
    use crate::prefs;
    use sim::game::{Game, GameKind, GamePaths};
    use std::sync::Arc;

    /// An Emerald save state facing trainer 318 (one Pokémon) with a Raichu that wins in a turn or
    /// two (if the ROM is on this PC).
    pub fn test_state(name: &str) -> Option<(Arc<Game>, String)> {
        let game = Game::load(&GamePaths::for_game(GameKind::Emerald)).ok()?;
        let dir = prefs::use_temp_dir().join("variant-ui");
        std::fs::create_dir_all(&dir).unwrap();
        let base = game.backend.new_game(game.default_machine_kind()).unwrap();
        let spec = sim::backend::FixtureSpec { mons: vec!["Raichu:100:Thunder,Thunderbolt,Growl".into()], trainer: Some("318".into()), badges: true, badge_count: None };
        let state = dir.join(format!("{name}.save_state"));
        std::fs::write(&state, game.backend.fixture(&base, &spec).unwrap()).unwrap();
        Some((Arc::new(game), state.display().to_string()))
    }

}
