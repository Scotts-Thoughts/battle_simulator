//! Generation 3: Pokémon Emerald and FireRed (the `gen3` crate) behind [`Backend`], on mGBA.

use crate::backend::*;
use crate::calibrate::{self, CritRow, DamageCheck, Mismatch, RngGate};
use crate::driver::{Driver, Outcome, RngMode, RunRecord};
use crate::edit::{BattleLead, MonConfig, nature_effect, patch_battle};
use crate::game::{GameKind, GamePaths};
use crate::rng::Rng;
use anyhow::{Context, Result, bail};
use emu::gba::{Gba, GbaMem, Hit, HookKind};
use emu::{Buttons, Machine};
use gen3::addrs::*;
use gen3::damage::{Attack, Context as DmgContext, DYNAMIC_TYPE_MASK};
use gen3::fixture::{FixtureBuilder, MonSpec};
use gen3::mon::{MON_SIZE, Mon, SecureEdit};
use gen3::state::{BattleMon, Battler, party_size, side, status1, status2, status3, weather};
use gen3::{Addrs, RomData, Syms};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::sync::Arc;
use strategy::ast::{Flag, Stat, StatusKind, WeatherKind, Who};

pub struct Gen3 {
    pub kind: GameKind,
    pub rom: Vec<u8>,
    pub paths: GamePaths,
    pub syms: Syms,
    pub addrs: Addrs,
    pub data: RomData,
    emerald: bool,
    dex: Dex,
}

fn gba(m: &dyn Machine) -> &Gba {
    m.as_any().downcast_ref::<Gba>().expect("a Game Boy Advance machine")
}

fn gba_mut(m: &mut dyn Machine) -> &mut Gba {
    m.as_any_mut().downcast_mut::<Gba>().expect("a Game Boy Advance machine")
}

pub fn status_kind(status: u32) -> StatusKind {
    if status & status1::SLEEP != 0 {
        StatusKind::Slp
    } else if status & (status1::POISON | status1::TOXIC_POISON) != 0 {
        StatusKind::Psn
    } else if status & status1::BURN != 0 {
        StatusKind::Brn
    } else if status & status1::FREEZE != 0 {
        StatusKind::Frz
    } else if status & status1::PARALYSIS != 0 {
        StatusKind::Par
    } else {
        StatusKind::None
    }
}

impl Gen3 {
    pub fn load(kind: GameKind, rom: &[u8], paths: &GamePaths) -> Result<Gen3> {
        let syms = Syms::load(&paths.sym)?;
        let emerald = kind == GameKind::Emerald;
        let addrs = Addrs::resolve(&syms, rom, emerald)
            .with_context(|| format!("{} is missing a symbol the simulator needs", paths.sym.display()))?;
        let data = RomData::load(rom, &syms)?;
        let e = &data.effects;
        let variable = [
            e.hidden_power,
            e.return_,
            e.frustration,
            e.flail,
            e.eruption,
            e.weather_ball,
            e.low_kick,
            e.magnitude,
            e.present,
            e.rollout,
            e.fury_cutter,
            e.triple_kick,
            e.spit_up,
            e.beat_up,
        ];
        let dex = Dex {
            moves: data
                .moves
                .iter()
                .map(|m| MoveInfo {
                    id: m.id,
                    name: m.name.clone(),
                    power: m.power,
                    kind: m.kind,
                    // Generation 3 stores accuracy in percent (0: never misses by accuracy).
                    accuracy: if m.accuracy == 0 { 100 } else { m.accuracy },
                    pp: m.pp,
                    priority: m.priority,
                    sure_hit: m.accuracy == 0,
                    effect: m.effect as u16,
                    variable_power: variable.contains(&m.effect),
                })
                .collect(),
            species: data.species_names.clone(),
            items: data.items.iter().map(|i| i.name.clone()).collect(),
            types: data.type_names.clone(),
            trainer_classes: data.trainer_classes.clone(),
            abilities: data.ability_names.clone(),
        };
        Ok(Gen3 { kind, rom: rom.to_vec(), paths: paths.clone(), syms, addrs, data, emerald, dex })
    }

    fn controller_is_menu(&self, mem: &impl GbaMem) -> bool {
        let c = mem.read_u32(self.addrs.gBattlerControllerFuncs);
        c == self.addrs.HandleInputChooseAction || c == self.addrs.HandleInputChooseMove
    }

    fn mon_info(&self, m: &Mon) -> MonInfo {
        MonInfo {
            species: m.species,
            species_name: self.data.species_name(m.species).to_string(),
            level: m.level,
            item: m.item,
            moves: m.moves,
            pp: m.pp,
            hp: m.hp,
            max_hp: m.max_hp,
            stats: m.stats,
        }
    }

    fn battle_mon_info(&self, m: &BattleMon) -> MonInfo {
        MonInfo {
            species: m.species,
            species_name: self.data.species_name(m.species).to_string(),
            level: m.level,
            item: m.item,
            moves: m.moves,
            pp: m.pp,
            hp: m.hp,
            max_hp: m.max_hp,
            stats: m.stats,
        }
    }

    fn party_mon(&self, mem: &impl GbaMem, party: u32, i: u32) -> Mon {
        Mon::read(&mem.read_bytes(party + i * MON_SIZE as u32, MON_SIZE), self.addrs.mon_codec)
    }

    fn side_state(&self, st: &gen3::BattleState, b: &Battler, side_index: usize) -> SideState {
        let m = &b.mon;
        let side_status = st.side_status[side_index];
        let disabled_slot = (b.disable.disabled_move != 0).then(|| m.moves.iter().position(|&x| x == b.disable.disabled_move)).flatten();
        let mut out = SideState {
            species: m.species,
            level: m.level,
            hp: m.hp,
            max_hp: m.max_hp,
            status: status_kind(m.status1),
            stages: [m.stage(1), m.stage(2), m.stage(3), m.stage(4), m.stage(5), m.stage(6), m.stage(7)],
            moves: m.moves,
            pp: m.pp,
            disabled_slot,
            locked: st.locked_slots(side_index as u8, &self.data),
            last_move: b.last_move,
            flags: 0,
            item: m.item,
            limited_stats: None,
        };
        let flags = [
            (Flag::Reflect, side_status & side::REFLECT != 0),
            (Flag::LightScreen, side_status & side::LIGHTSCREEN != 0),
            (Flag::Safeguard, side_status & side::SAFEGUARD != 0),
            (Flag::Spikes, side_status & side::SPIKES != 0),
            (Flag::Mist, side_status & side::MIST != 0),
            (Flag::Confused, m.status2 & status2::CONFUSION != 0),
            (Flag::Attracted, m.status2 & status2::INFATUATION != 0),
            (Flag::Cursed, m.status2 & status2::CURSED != 0),
            (Flag::Encored, b.disable.encored_move != 0),
            (Flag::Disabled, b.disable.disabled_move != 0),
            (Flag::Seeded, b.status3 & status3::LEECHSEED != 0),
            (Flag::Substitute, m.status2 & status2::SUBSTITUTE != 0),
            (Flag::Toxic, m.status1 & status1::TOXIC_POISON != 0),
            (Flag::Nightmare, m.status2 & status2::NIGHTMARE != 0),
            (Flag::PerishSong, b.status3 & status3::PERISH_SONG != 0),
            (Flag::Identified, m.status2 & status2::FORESIGHT != 0),
            (Flag::Recharging, m.status2 & status2::RECHARGE != 0),
            (Flag::FocusEnergy, m.status2 & status2::FOCUS_ENERGY != 0),
            (Flag::Protected, b.protected),
            (Flag::Flinched, m.status2 & status2::FLINCHED != 0),
            // Held by the other side's Wrap, Bind, Fire Spin, Clamp, Whirlpool or Sand Tomb.
            (Flag::Trapped, m.status2 & status2::WRAPPED != 0),
            (Flag::Bound, m.status2 & status2::WRAPPED != 0),
            // Locked into the second turn of a two-turn move (`MOVE_EFFECT_CHARGING`).
            (Flag::Charging, m.status2 & status2::MULTIPLE_TURNS != 0 && TWO_TURN_MOVES.contains(&b.locked_move)),
            (Flag::SemiInvulnerable, b.status3 & (status3::ON_AIR | status3::UNDERGROUND | status3::UNDERWATER) != 0),
        ];
        for (f, on) in flags {
            out.set(f, on);
        }
        out
    }

    fn badge_count(&self, mem: &impl GbaMem) -> u32 {
        gen3::state::badges(mem, &self.addrs).count_ones()
    }

    fn fixture_builder<'e>(&'e self, gba: &'e mut Gba) -> FixtureBuilder<'e> {
        FixtureBuilder {
            gba,
            addrs: &self.addrs,
            rom: &self.data,
            syms: &self.syms,
            verbose: std::env::var_os("BATTLESIM_VERBOSE").is_some(),
        }
    }

    /// The party slot the battle sends out first: the first Pokémon with HP left that is not an
    /// egg.
    fn lead_slot(&self, mem: &impl GbaMem) -> Option<u32> {
        let party = self.addrs.gPlayerParty;
        (0..party_size(mem, party)).find(|&i| {
            let m = self.party_mon(mem, party, i);
            m.species != 0 && m.hp != 0 && !m.is_egg
        })
    }

    /// The species' two abilities (the second 0 when it has one).
    fn abilities_of(&self, species: u16) -> [u8; 2] {
        self.data.species.get(species as usize).map(|s| s.abilities).unwrap_or_default()
    }

    fn trainer_party_text(&self, t: &gen3::rom::TrainerData) -> String {
        t.party.iter().map(|m| format!("{} L{}", self.data.species_name(m.species), m.level)).collect::<Vec<_>>().join(", ")
    }
}

impl Gen3 {
    /// `Random`'s load of `gRngValue` (`ldr r1, [r2]`, its second instruction): where the parity
    /// hook goes, so that an interrupt's `Random` cannot run between the hook and the load.
    pub fn random_load(&self) -> Result<u32> {
        let at = (self.addrs.Random & !1) + 2;
        let off = (at & 0x01FF_FFFF) as usize;
        if self.rom.get(off..off + 2) != Some(&[0x11, 0x68]) {
            bail!("`Random` does not load gRngValue with `ldr r1, [r2]` at +2; parity mode cannot hook this ROM");
        }
        Ok(at)
    }

    /// The code whose `Random` calls are the battle's (`gen3_native::callers`), as sorted,
    /// disjoint address ranges.
    pub fn parity_ranges(&self) -> Vec<(u32, u32)> {
        let names = if self.emerald { gen3_native::callers::EMERALD } else { gen3_native::callers::FIRERED };
        let mut ranges: Vec<(u32, u32)> = names
            .iter()
            .flat_map(|n| self.syms.all(n))
            .filter(|(file, s)| s.function && file.is_none_or(|f| gen3_native::callers::FILES.contains(&f)))
            .map(|(_, s)| (s.start(), s.start() + s.size.max(2)))
            .collect();
        ranges.sort_unstable();
        let mut merged: Vec<(u32, u32)> = Vec::with_capacity(ranges.len());
        for (a, b) in ranges {
            match merged.last_mut() {
                Some(last) if a <= last.1 => last.1 = last.1.max(b),
                _ => merged.push((a, b)),
            }
        }
        merged
    }

    /// The battle as the strategy sees it, from any memory (the emulator's, or a native battle's).
    pub fn state_at(&self, mem: &impl GbaMem) -> BattleState {
        let st = gen3::BattleState::read(mem, &self.addrs);
        let w = st.weather;
        let weather = if w & weather::RAIN != 0 {
            WeatherKind::Rain
        } else if w & weather::SUN != 0 {
            WeatherKind::Sun
        } else if w & weather::SANDSTORM != 0 {
            WeatherKind::Sand
        } else if w & weather::HAIL != 0 {
            WeatherKind::Hail
        } else {
            WeatherKind::None
        };
        let weather_turns = match weather {
            WeatherKind::None => 0,
            _ if w & weather::PERMANENT != 0 => WEATHER_FOREVER,
            _ => st.weather_duration,
        };
        BattleState {
            me: self.side_state(&st, &st.me, 0),
            foe: self.side_state(&st, &st.foe, 1),
            weather,
            weather_turns,
            foe_slot: st.foe.party_index,
            foe_party_hp: st.foe_party_hp.clone(),
            foe_party_species: st.foe_party_species.clone(),
            raw: Arc::new(st),
        }
    }

    /// The name of the function at `addr` (for logs): the closest symbol at or below it.
    pub fn function_at(&self, addr: u32) -> String {
        self.syms.function_at(addr).map_or_else(|| format!("{addr:08X}"), |(n, off)| if off == 0 { n.to_string() } else { format!("{n}+{off:#x}") })
    }
}

impl Backend for Gen3 {
    fn generation(&self) -> u8 {
        3
    }

    fn dex(&self) -> &Dex {
        &self.dex
    }

    fn machine_kind_for_state(&self, state: &[u8]) -> Result<MachineKind> {
        if emu::gba::state_info(state).is_none() {
            bail!("not a Game Boy Advance save state (or one from an incompatible mGBA version)");
        }
        Ok(MachineKind::Gba)
    }

    fn new_machine(&self, kind: MachineKind) -> Result<Box<dyn Machine>> {
        if kind != MachineKind::Gba {
            bail!("{} runs on a Game Boy Advance", self.kind.title());
        }
        Ok(Box::new(Gba::new(&self.rom)?))
    }

    fn load_state(&self, m: &mut dyn Machine, state: &[u8]) -> Result<()> {
        gba_mut(m).load_state(state)
    }

    fn apply_speed_flags(&self, m: &mut dyn Machine) {
        let a = &self.addrs;
        let g = gba_mut(m);
        let sb2 = g.read_u32(a.gSaveBlock2Ptr);
        if (0x0200_0000..0x0204_0000).contains(&sb2) {
            let o = g.read_u16(sb2 + SB2_OPTIONS);
            let o = (o & !0x7) | OPTIONS_TEXT_SPEED_FAST | OPTIONS_BATTLE_STYLE_SET | OPTIONS_BATTLE_SCENE_OFF;
            g.write_u16(sb2 + SB2_OPTIONS, o);
        }
        // A battle copies these options when it starts; a state saved mid-battle needs them set
        // where the battle reads them.
        if g.read_u8(a.gMain + MAIN_FLAGS) & MAIN_IN_BATTLE != 0 {
            let hm = g.read_u32(a.gHitMarker);
            g.write_u32(a.gHitMarker, hm | HITMARKER_NO_ANIMATIONS);
            g.write(a.gBattleScripting + SCRIPTING_BATTLE_STYLE, &[1]);
        }
    }

    fn in_battle(&self, m: &dyn Machine) -> bool {
        gba(m).read_u8(self.addrs.gMain + MAIN_FLAGS) & MAIN_IN_BATTLE != 0
    }

    fn at_menu(&self, m: &dyn Machine) -> bool {
        self.in_battle(m) && self.controller_is_menu(&gba(m).view())
    }

    fn reach_first_turn(&self, m: &mut dyn Machine) -> Result<()> {
        // Press B through the intro until the turn's action selection is about to begin. The AI
        // picks its move only once that runs, so nothing random has been decided for turn 1.
        let a = &self.addrs;
        let g = gba_mut(m);
        let mut f = 0u64;
        while g.read_u32(a.gBattleMainFunc) != a.HandleTurnActionSelectionState {
            if f > 6000 {
                bail!("the battle started but turn 1 never began (is this a trainer battle?)");
            }
            g.run_frame(if f % 4 < 2 { Buttons::B } else { Buttons::NONE });
            f += 1;
        }
        g.run_frame(Buttons::NONE);
        Ok(())
    }

    fn turn_base(&self, m: &dyn Machine) -> u32 {
        gba(m).read_u8(self.addrs.gBattleResults + RESULTS_TURN_COUNTER) as u32
    }

    fn check_battle(&self, m: &dyn Machine) -> Result<()> {
        let g = gba(m);
        let a = &self.addrs;
        let t = g.read_u32(a.gBattleTypeFlags);
        if t & BATTLE_TYPE_LINK != 0 {
            bail!("link battles are not supported");
        }
        if t & BATTLE_TYPE_TRAINER == 0 {
            bail!("this is a wild battle; the simulator handles trainer battles");
        }
        if t & BATTLE_TYPE_DOUBLE != 0 || g.read_u8(a.gBattlersCount) != 2 {
            bail!("double battles are not supported");
        }
        // Safari, tutorials, the Battle Frontier / Trainer Tower and other special battles.
        let special = BATTLE_TYPE_SAFARI | (1 << 4) | (1 << 6) | (1 << 8) | (1 << 9) | (1 << 15) | 0x3F_0000 | (1 << 24) | (1 << 25);
        if t & special != 0 {
            bail!("this is a special battle (battle type {t:#x}); the simulator handles ordinary trainer battles");
        }
        Ok(())
    }

    fn battle_info(&self, m: &dyn Machine) -> BattleInfo {
        let a = &self.addrs;
        let v = gba(m).view();
        let id = v.read_u16(a.gTrainerBattleOpponent_A);
        let trainer = self.data.trainers.get(id as usize);
        let class = trainer.map(|t| t.class).unwrap_or(0);
        let party: Vec<Mon> = (0..party_size(&v, a.gEnemyParty)).map(|i| self.party_mon(&v, a.gEnemyParty, i)).collect();
        let foe_party = party.iter().map(|p| self.mon_info(p)).collect();
        let me = BattleMon::read(&v, a.gBattleMons);
        let (k, ground) = (&self.data.known, self.data.type_names.iter().position(|n| n.eq_ignore_ascii_case("ground")).map(|t| t as u8));
        let types = |i: usize| self.data.species.get(party[i].species as usize).map(|s| s.types).unwrap_or_default();
        let (foe_order, foe_order_fixed) = crate::order::gen3(
            party.len(),
            |i| crate::order::gen3_type_dmg(me.types.map(|pt| self.data.effectiveness_entries(pt, types(i), false))),
            |i| {
                party[i].moves.iter().any(|&m| {
                    let Some(mv) = self.data.moves.get(m as usize).filter(|mv| m != 0 && m != k.struggle && mv.power != 0) else { return false };
                    let levitating = me.ability == k.levitate && Some(mv.kind) == ground;
                    !levitating && crate::order::gen3_super_effective(&self.data.effectiveness_entries(mv.kind, me.types, me.status2 & status2::FORESIGHT != 0))
                })
            },
        );
        BattleInfo {
            game: self.kind.title().into(),
            trainer_class: class as u16,
            trainer_id: id,
            class_name: self.data.trainer_class_name(class).to_string(),
            trainer_name: trainer.map(|t| t.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| self.data.trainer_class_name(class).to_string()),
            foe_party,
            foe_order,
            foe_order_fixed,
            my_nickname: me.nickname.clone(),
            me: self.battle_mon_info(&me),
            my_party_size: party_size(&v, a.gPlayerParty) as u8,
            badges: format!("{}", self.badge_count(&v)),
            badge_boosts: Some(crate::edit::BadgeBoosts::Gen3 { badges: gen3::state::badges(&v, &self.addrs) }),
        }
    }

    fn lead(&self, m: &dyn Machine) -> (MonInfo, u8) {
        let a = &self.addrs;
        let v = gba(m).view();
        (self.mon_info(&self.party_mon(&v, a.gPlayerParty, 0)), party_size(&v, a.gPlayerParty) as u8)
    }

    fn configure(&self, m: &mut dyn Machine, rng: RngMode, turbo: bool) -> Result<()> {
        if turbo {
            bail!("turbo mode is only available for Game Boy games");
        }
        match rng {
            // Every call of the game's Random gets a fresh, independent value.
            RngMode::Ideal => {
                gba_mut(m).add_hook(self.addrs.Random, HookKind::Reseed(self.addrs.gRngValue))?;
            }
            // Every call from the battle logic gets the stream's next value; the frame's own calls
            // (VBlank, animations) keep the LCG, so the battle does not depend on timing.
            RngMode::Parity => {
                let g = gba_mut(m);
                g.add_hook(self.random_load()?, HookKind::Parity(self.addrs.gRngValue))?;
                g.set_parity_ranges(&self.parity_ranges());
            }
            RngMode::Authentic => {}
        }
        Ok(())
    }

    fn turbo_supported(&self) -> bool {
        false
    }

    fn waits_for_verdict(&self) -> bool {
        true
    }

    /// The game gives its verdict on a lost battle once the player's picture has slid off and the
    /// "fainted" message has shown: until then, the picture counts as on screen.
    fn my_pic_shown(&self, m: &dyn Machine) -> bool {
        self.frame(m).ended.is_none()
    }

    /// The battle message (`gDisplayedStringBattle`) is the "defeated" one and the message
    /// window's text printer (`sTextPrinters[B_WIN_MSG]`) has drawn its closing "!" (or finished).
    fn win_text_done(&self, m: &dyn Machine) -> bool {
        let (Some(text), Some(printers)) = (self.syms.get("gDisplayedStringBattle"), self.syms.get("sTextPrinters")) else { return true };
        let g = gba(m);
        let bytes = g.read_bytes(text.addr, 0x12c);
        let s = &bytes[..bytes.iter().position(|&b| b == gen3::charmap::EOS).unwrap_or(bytes.len())];
        let word = gen3::charmap::encode("defeated");
        let Some(at) = s.windows(word.len()).position(|w| w == word) else { return false };
        let Some(bang) = s[at..].iter().rposition(|&b| b == 0xAB).map(|k| at + k) else { return false };
        // struct TextPrinter: the template's currentChar first, `active` at 0x1B.
        g.read_u8(printers.addr + 0x1B) == 0 || g.read_u32(printers.addr) > text.addr + bang as u32
    }

    fn seed(&self, m: &mut dyn Machine, rng: &mut Rng, mode: RngMode) {
        let a = &self.addrs;
        let g = gba_mut(m);
        match mode {
            RngMode::Authentic => g.write_u32(a.gRngValue, (rng.next_u64() >> 32) as u32),
            RngMode::Ideal | RngMode::Parity => g.seed_hooks(rng.next_u64()),
        }
        // Quick Claw's roll for the turn, drawn when the turn began (before the snapshot).
        g.write_u16(a.gRandomTurnNumber, (rng.next_u64() >> 48) as u16);
    }

    fn turn_counting(&self) -> TurnCounting {
        TurnCounting::BeforeChoice
    }

    fn frame(&self, m: &dyn Machine) -> FrameInfo {
        let a = &self.addrs;
        let v = gba(m).view();
        let damage = v.read_u32(a.gBattleMoveDamage) as i32;
        let ended = match v.read_u8(a.gBattleOutcome) {
            0 => None,
            B_OUTCOME_WON => Some(Outcome::Win),
            B_OUTCOME_DREW => Some(Outcome::Draw),
            _ => Some(Outcome::Loss),
        };
        FrameInfo {
            // The game counts finished turns; during turn n it holds n - 1.
            turn_counter: v.read_u8(a.gBattleResults + RESULTS_TURN_COUNTER) as u32 + 1,
            my_slot: 0,
            my_hp: v.read_u16(a.gBattleMons + 0x28),
            foe_hp: v.read_u16(a.gBattleMons + BATTLE_MON_SIZE + 0x28),
            foe_slot: v.read_u16(a.gBattlerPartyIndexes + 2) as u8,
            attack: AttackInfo {
                by_me: v.read_u8(a.gBattlerAttacker) == 0,
                move_id: v.read_u16(a.gCurrentMove),
                damage: damage.clamp(0, u16::MAX as i32) as u16,
                crit: v.read_u8(a.gCritMultiplier) == 2,
            },
            ended,
            foes_left: gen3::state::foes_left(&v, a),
        }
    }

    fn screen(&self, m: &dyn Machine) -> (Screen, bool) {
        let screen = match gen3::screen::read(&gba(m).view(), &self.addrs) {
            gen3::screen::Screen::BattleMenu { cursor } => Screen::BattleMenu { cursor: Some(cursor) },
            gen3::screen::Screen::MoveMenu { cursor } => Screen::MoveMenu { cursor: Some(cursor) },
            gen3::screen::Screen::YesNo { want_yes, yes_selected, text } => Screen::YesNo { want_yes, yes_selected, text: text.into() },
            gen3::screen::Screen::Other => Screen::Other,
        };
        // The controllers read the buttons themselves: the cursor variable is the cursor.
        (screen, true)
    }

    fn state(&self, m: &dyn Machine) -> BattleState {
        self.state_at(&gba(m).view())
    }

    fn battle_menu_press(&self, cursor: u8) -> Buttons {
        gen3::screen::battle_menu_press(cursor)
    }

    fn move_menu_press(&self, cursor: u8, slot: u8) -> Buttons {
        gen3::screen::move_menu_press(cursor, slot)
    }

    fn foe_choice(&self, m: &dyn Machine, at: ChoicePoint) -> Option<u16> {
        // Set when the opponent's choice is taken in (cleared when the turn ends).
        if at != ChoicePoint::Frame {
            return None;
        }
        let a = &self.addrs;
        let v = gba(m).view();
        let mv = v.read_u16(a.gChosenMoveByBattler + 2);
        let moves = BattleMon::read(&v, a.gBattleMons + BATTLE_MON_SIZE).moves;
        (mv != 0 && moves.contains(&mv)).then_some(mv)
    }

    fn raised_stat(&self, move_id: u16) -> Option<Stat> {
        let effect = self.data.moves.get(move_id as usize)?.effect;
        self.data.effects.raises.iter().find(|&&(e, _)| e == effect).map(|&(_, i)| Stat::ALL[i])
    }

    fn lowered_stat(&self, move_id: u16) -> Option<Stat> {
        let effect = self.data.moves.get(move_id as usize)?.effect;
        self.data.effects.lowers.iter().find(|&&(e, _)| e == effect).map(|&(_, i)| Stat::ALL[i])
    }

    fn damage_supported(&self, move_id: u16) -> Result<(), String> {
        if self.data.moves.get(move_id as usize).is_none() || move_id == 0 {
            return Err(format!("unknown move id {move_id}"));
        }
        match gen3::damage::unsupported(&self.data, move_id) {
            Some(why) => Err(why.to_string()),
            None => Ok(()),
        }
    }

    fn damage(&self, state: &BattleState, attacker: Who, move_id: u16, crit: bool) -> DamageRange {
        let Some(st) = state.raw.downcast_ref::<gen3::BattleState>() else { return DamageRange::NONE };
        let attack = Attack::new(&self.data, st, attacker == Who::Me, self.emerald);
        let clamp = |v: i32| v.clamp(0, u16::MAX as i32) as u16;
        match attack.range(move_id, crit) {
            Ok(r) => DamageRange {
                min: clamp(r.min),
                max: clamp(r.max),
                hits: r.hits,
                ohko: r.ohko,
                rolls: r.rolls.into_iter().map(clamp).collect(),
                same_roll_each_hit: false,
            },
            Err(_) => DamageRange::NONE,
        }
    }

    fn speed_order(&self, state: &BattleState) -> std::cmp::Ordering {
        let Some(st) = state.raw.downcast_ref::<gen3::BattleState>() else { return std::cmp::Ordering::Equal };
        let attack = Attack::new(&self.data, st, true, self.emerald);
        attack.speed(0).cmp(&attack.speed(1))
    }

    fn calibrate(&self, driver: &Driver, runs: u64, threads: usize) -> Result<Calibration> {
        let a = &self.addrs;
        let threads = threads.max(1);
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build()?;
        let chunks: Vec<Vec<u64>> =
            (0..runs).collect::<Vec<_>>().chunks(((runs as usize) / threads).max(1)).map(|c| c.to_vec()).collect();
        let results: Vec<Result<(Collected, Vec<RunRecord>)>> = pool.install(|| {
            chunks
                .par_iter()
                .map(|chunk| {
                    let mut machine = driver.emulator();
                    let g = gba_mut(machine.as_mut());
                    let hooks = Hooks {
                        normal: g.add_hook(a.Cmd_adjustnormaldamage, HookKind::Record)?,
                        animation: g.add_hook(a.Cmd_attackanimation, HookKind::Record)?,
                        set: g.add_hook(a.Cmd_adjustsetdamage, HookKind::Record)?,
                    };
                    let mut c = Collected::default();
                    let mut recs = Vec::new();
                    for &i in chunk {
                        let rec = driver.run(machine.as_mut(), i, None);
                        let hits = gba_mut(machine.as_mut()).take_hits();
                        self.process(i, &hooks, hits, &mut c, 50);
                        recs.push(rec);
                    }
                    Ok((c, recs))
                })
                .collect()
        });
        let mut damage = DamageCheck::default();
        let mut crit: BTreeMap<u8, (u64, u64)> = BTreeMap::new();
        let mut positions = Vec::new();
        let mut records = Vec::new();
        for r in results {
            let (c, recs) = r?;
            damage.merge(c.damage);
            for (k, (t, n)) in c.crit {
                let e = crit.entry(k).or_default();
                e.0 += t;
                e.1 += n;
            }
            positions.extend(c.roll_positions);
            records.extend(recs);
        }
        records.sort_by_key(|r| r.run);
        damage.mismatches.truncate(50);
        // One row per crit stage: a one in `sCriticalHitChance[stage]` chance.
        let crit_rows = crit
            .into_iter()
            .map(|(stage, (t, n))| {
                let chance = self.data.crit_chances.get(stage as usize).copied().unwrap_or(16).max(1);
                CritRow::new(stage, 1.0 / chance as f64, t, n)
            })
            .collect();
        Ok(Calibration { damage, gate: RngGate::from_positions(crit_rows, &positions, 10), records })
    }

    fn replay_format(&self, _kind: MachineKind) -> ReplayFormat {
        ReplayFormat { console: 4, core: emu::gba::CORE_NAME, input_bytes: 2 }
    }

    fn new_game(&self, kind: MachineKind) -> Result<Vec<u8>> {
        if kind != MachineKind::Gba {
            bail!("{} runs on a Game Boy Advance", self.kind.title());
        }
        let mut g = Gba::new(&self.rom)?;
        self.fixture_builder(&mut g).new_game(30_000)?;
        Ok(g.save_state())
    }

    fn continue_save(&self, sav: &[u8]) -> Result<Vec<u8>> {
        let mut g = Gba::new(&self.rom)?;
        g.boot_with_savedata(sav)?;
        self.fixture_builder(&mut g).continue_game(20_000)?;
        Ok(g.save_state())
    }

    fn battery(&self, m: &dyn Machine) -> Vec<u8> {
        gba(m).savedata()
    }

    fn continue_timed(&self, _kind: MachineKind, sav: &[u8]) -> Result<(Vec<u8>, u64)> {
        let mut g = Gba::new(&self.rom)?;
        g.boot_with_savedata(sav)?;
        self.fixture_builder(&mut g).continue_game(20_000)?;
        // It stops once the player has been free to act for a while, from the first such frame.
        Ok((g.save_state(), g.frames().saturating_sub(gen3::fixture::CONTINUE_STEADY_FRAMES - 1)))
    }

    fn fixture(&self, base: &[u8], spec: &FixtureSpec) -> Result<Vec<u8>> {
        let mut g = Gba::new(&self.rom)?;
        g.load_state(base)?;
        let mut fb = self.fixture_builder(&mut g);
        if !spec.mons.is_empty() {
            let specs = spec.mons.iter().map(|m| MonSpec::parse(m, &self.data)).collect::<Result<Vec<_>>>()?;
            fb.set_party(&specs)?;
        }
        if let Some((badges, _)) = spec.badge_sets() {
            fb.set_badges(badges)?;
        }
        if let Some(t) = &spec.trainer {
            let found = self.data.find_trainers(t);
            match found.as_slice() {
                [one] => fb.start_trainer_battle(one.id)?,
                [] => bail!("no trainer `{t}` (use a trainer's name like ROXANNE, a class name, or the trainer's number)"),
                many => bail!(
                    "`{t}` is ambiguous: {}; use the number",
                    many.iter()
                        .map(|x| format!("{} ({} {}: {})", x.id, self.data.trainer_class_name(x.class), x.name, self.trainer_party_text(x)))
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
            }
        }
        Ok(g.save_state())
    }

    fn trainers(&self) -> Vec<(String, String, String)> {
        self.data
            .trainers
            .iter()
            .filter(|t| !t.party.is_empty())
            .map(|t| {
                let class = format!("{} {}{}", self.data.trainer_class_name(t.class), t.name, if t.double { " (double)" } else { "" });
                (t.id.to_string(), class, self.trainer_party_text(t))
            })
            .collect()
    }

    fn battle_trainer(&self, m: &dyn Machine) -> Option<u16> {
        let a = &self.addrs;
        let g = gba(m);
        let id = g.read_u16(a.gTrainerBattleOpponent_A);
        (self.in_battle(m) && g.read_u32(a.gBattleTypeFlags) & BATTLE_TYPE_TRAINER != 0 && id != 0).then_some(id)
    }

    fn lead_config(&self, m: &dyn Machine) -> Option<MonConfig> {
        let v = gba(m).view();
        let mon = self.party_mon(&v, self.addrs.gPlayerParty, self.lead_slot(&v)?);
        let abilities = self.abilities_of(mon.species);
        let ability = if mon.ability_num == 1 && abilities[1] != 0 { abilities[1] } else { abilities[0] };
        Some(MonConfig {
            species: mon.species,
            level: mon.level,
            stats: [mon.max_hp, mon.stats[0], mon.stats[1], mon.stats[2], mon.stats[3], mon.stats[4]],
            hp: Some(mon.hp),
            moves: mon.moves,
            pp: mon.pp,
            ivs: mon.ivs,
            evs: mon.evs.map(|e| e as u16),
            item: mon.item,
            ability: ability as u16,
            exp: Some(mon.experience),
            nature: Some((mon.personality % 25) as u8),
            form: 0,
            benched: Vec::new(),
        })
    }

    fn calc_stats(&self, cfg: &MonConfig) -> [u16; 6] {
        let Some(info) = self.data.species.get(cfg.species as usize) else { return cfg.stats };
        let effect = nature_effect(cfg.nature.unwrap_or(0));
        let tenths = |k: usize| match effect {
            Some((up, _)) if up == k => 11,
            Some((_, down)) if down == k => 9,
            _ => 10,
        };
        std::array::from_fn(|i| gen3::mon::calc_stat(info.stats[i], cfg.ivs[i], cfg.evs[i].min(255) as u8, cfg.level, i == 0, if i == 0 { 10 } else { tenths(i - 1) }))
    }

    fn exp_at_level(&self, species: u16, _form: u8, level: u8) -> Option<u32> {
        self.data.species.get(species as usize).map(|s| self.data.exp_at_level(s.growth_rate, level))
    }

    fn learnset(&self, species: u16, _form: u8) -> Vec<(u8, u16)> {
        self.data.learnsets.get(species as usize).cloned().unwrap_or_default()
    }

    fn species_abilities(&self, species: u16) -> Vec<u16> {
        let a = self.abilities_of(species);
        if a[1] != 0 && a[1] != a[0] { vec![a[0] as u16, a[1] as u16] } else { vec![a[0] as u16] }
    }

    fn write_lead_config(&self, m: &mut dyn Machine, cfg: &MonConfig) -> Result<()> {
        let party = self.addrs.gPlayerParty;
        let g = gba_mut(m);
        let Some(slot) = self.lead_slot(&g.view()) else { bail!("the party has no Pokémon able to fight") };
        let at = party + slot * MON_SIZE as u32;
        let mut b = g.read_bytes(at, MON_SIZE);
        let old = Mon::read(&b, self.addrs.mon_codec);
        // Another nature: another personality with it (same gender and shininess).
        if let Some(n) = cfg.nature.filter(|&n| n as u32 % 25 != old.personality % 25) {
            let p = gen3::mon::personality_with_nature(old.personality, old.ot_id, n);
            gen3::mon::set_personality(&mut b, self.addrs.mon_codec, p);
        }
        let abilities = self.abilities_of(old.species);
        let ability_num = match cfg.ability {
            x if x == abilities[0] as u16 => 0,
            x if x == abilities[1] as u16 && x != 0 => 1,
            x => bail!("{} cannot have {} (Generation 3 picks one of the species' own abilities)", self.data.species_name(old.species), self.data.ability_name(x as u8)),
        };
        // PP Ups stay with the moves that stay.
        let pp_bonuses = (0..4).filter(|&k| cfg.moves[k] == old.moves[k]).fold(0u8, |acc, k| acc | (old.pp_bonuses & (3 << (2 * k))));
        let evs = cfg.evs.map(|e| e.min(255) as u8);
        let experience = crate::edit::exp_to_write(cfg, old.level, old.experience, self.exp_range(cfg.species, cfg.form, cfg.level));
        gen3::mon::rewrite(&mut b, self.addrs.mon_codec, &SecureEdit { item: cfg.item, experience, moves: cfg.moves, pp: cfg.pp, evs, ivs: cfg.ivs, ability_num, pp_bonuses });
        b[84] = cfg.level;
        let hp = crate::edit::hp_to_write(cfg, old.hp, old.max_hp);
        b[86..88].copy_from_slice(&hp.to_le_bytes());
        for (k, v) in cfg.stats.iter().enumerate() {
            b[88 + k * 2..90 + k * 2].copy_from_slice(&v.to_le_bytes());
        }
        g.write(at, &b);
        Ok(())
    }

    fn write_lead_species(&self, m: &mut dyn Machine, species: u16) -> Result<()> {
        let Some(info) = self.data.species.get(species as usize).filter(|i| species != 0 && i.stats.iter().any(|&v| v != 0)) else {
            bail!("no species {species} in this game")
        };
        let party = self.addrs.gPlayerParty;
        let g = gba_mut(m);
        let Some(slot) = self.lead_slot(&g.view()) else { bail!("the party has no Pokémon able to fight") };
        let at = party + slot * MON_SIZE as u32;
        let mut b = g.read_bytes(at, MON_SIZE);
        let level = b[84];
        let mut nickname = [gen3::charmap::EOS; 10];
        for (d, c) in nickname.iter_mut().zip(gen3::charmap::encode(self.data.species_name(species))) {
            *d = c;
        }
        gen3::mon::set_species(&mut b, self.addrs.mon_codec, species, self.data.exp_at_level(info.growth_rate, level), nickname);
        g.write(at, &b);
        Ok(())
    }

    fn party(&self, m: &dyn Machine) -> Vec<PartyMember> {
        let v = gba(m).view();
        let party = self.addrs.gPlayerParty;
        (0..party_size(&v, party))
            .map(|i| {
                let mon = self.party_mon(&v, party, i);
                PartyMember {
                    species: mon.species,
                    species_name: if mon.is_egg { "Egg".into() } else { self.data.species_name(mon.species).to_string() },
                    level: mon.level,
                    hp: mon.hp,
                    max_hp: mon.max_hp,
                    egg: mon.is_egg,
                }
            })
            .collect()
    }

    fn bench_party(&self, m: &mut dyn Machine, slots: &[u8]) -> Result<()> {
        let party = self.addrs.gPlayerParty;
        let g = gba_mut(m);
        // HP now: bytes 86-87, outside the encrypted part.
        for &s in slots {
            g.write(party + s as u32 * MON_SIZE as u32 + 86, &[0, 0]);
        }
        Ok(())
    }

    fn species_list(&self) -> Vec<(u16, String)> {
        (1..self.data.species.len() as u16)
            .filter(|&i| self.data.species[i as usize].stats.iter().any(|&v| v != 0))
            .map(|i| (i, self.data.species_name(i).to_string()))
            .filter(|(_, n)| !n.is_empty() && n != "?" && n != "??????????")
            .collect()
    }

    fn patch_battle_lead(&self, m: &mut dyn Machine, cfg: &MonConfig, original: &MonConfig) -> Result<bool> {
        // Battler 0 is the player's in a single battle.
        let at = self.addrs.gBattleMons;
        let ability_two = self.abilities_of(cfg.species)[1] as u16;
        let g = gba_mut(m);
        let mut b = g.read_bytes(at, BATTLE_MON_SIZE as usize);
        let w = |b: &[u8], i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
        if w(&b, 0) != cfg.species {
            return Ok(false);
        }
        let ivs_word = u32::from_le_bytes([b[0x14], b[0x15], b[0x16], b[0x17]]);
        let now = BattleLead {
            level: b[0x2A],
            hp: w(&b, 0x28),
            max_hp: w(&b, 0x2C),
            stats: std::array::from_fn(|k| w(&b, 2 + k * 2)),
            moves: std::array::from_fn(|k| w(&b, 0x0C + k * 2)),
            pp: std::array::from_fn(|k| b[0x24 + k]),
            ivs: std::array::from_fn(|k| ((ivs_word >> (k * 5)) & 0x1F) as u8),
            item: w(&b, 0x2E),
            ability: b[0x20] as u16,
        };
        let Some(lead) = patch_battle(original, cfg, &now) else { return Ok(false) };
        let put = |b: &mut [u8], i: usize, v: u16| b[i..i + 2].copy_from_slice(&v.to_le_bytes());
        for k in 0..5 {
            put(&mut b, 2 + k * 2, lead.stats[k]);
        }
        for k in 0..4 {
            put(&mut b, 0x0C + k * 2, lead.moves[k]);
            b[0x24 + k] = lead.pp[k];
        }
        let ability_num = u32::from(lead.ability != 0 && lead.ability == ability_two);
        let ivs = lead.ivs.iter().enumerate().fold(0u32, |acc, (k, &v)| acc | ((v as u32 & 0x1F) << (k * 5)));
        b[0x14..0x18].copy_from_slice(&(ivs | (ivs_word & (1 << 30)) | ability_num << 31).to_le_bytes());
        b[0x20] = lead.ability as u8;
        if lead.level != now.level {
            b[0x2A] = lead.level;
            let range = self.exp_range(cfg.species, cfg.form, lead.level);
            let exp = crate::edit::exp_to_write(cfg, now.level, u32::from_le_bytes([b[0x44], b[0x45], b[0x46], b[0x47]]), range);
            b[0x44..0x48].copy_from_slice(&exp.to_le_bytes());
        }
        put(&mut b, 0x28, lead.hp);
        put(&mut b, 0x2C, lead.max_hp);
        put(&mut b, 0x2E, lead.item);
        g.write(at, &b);
        Ok(true)
    }
}

/// The calibration's hooks (indices into the machine's hooks).
struct Hooks {
    normal: usize,
    animation: usize,
    set: usize,
}

/// What the hooks gathered over a chunk of runs.
#[derive(Default)]
struct Collected {
    damage: DamageCheck,
    /// Crit stage -> (trials, crits).
    crit: BTreeMap<u8, (u64, u64)>,
    roll_positions: Vec<f64>,
}

impl Gen3 {
    /// - **Damage calculator vs the game.** At the entry of `Cmd_adjustnormaldamage`,
    ///   `gBattleMoveDamage` holds the whole formula except the random roll; the calculator, fed
    ///   the same RAM (and the power, type and multiplier the move's script set), must produce
    ///   exactly that value, and must itself work out the same power, type and multiplier from the
    ///   battle (for moves whose values do not depend on luck or on earlier in the turn). Fixed
    ///   damage is checked at the entry of `Cmd_adjustsetdamage`.
    /// - **RNG.** Critical hits against `sCriticalHitChance` at the attack's stage, and where the
    ///   damage lands among the 16 rolls (read when the attack animation starts).
    fn process(&self, run: u64, hooks: &Hooks, hits: Vec<Hit>, out: &mut Collected, mismatch_limit: usize) {
        let a = &self.addrs;
        let e = &self.data.effects;
        let mut pending_pre: Option<i32> = None;
        for hit in hits {
            let ram = &hit.ram;
            let no_effect = ram.read_u8(a.gMoveResultFlags) & MOVE_RESULT_NO_EFFECT != 0;
            if hit.hook == hooks.animation {
                // The roll just made: the damage when the attack's animation starts.
                let Some(pre) = pending_pre.take() else { continue };
                if pre <= 0 || no_effect {
                    continue;
                }
                let fin = ram.read_u32(a.gBattleMoveDamage) as i32;
                let rolls: Vec<u16> = Attack::rolls(pre).iter().map(|&v| v.clamp(0, u16::MAX as i32) as u16).collect();
                if let Ok(fin) = u16::try_from(fin)
                    && let Some(u) = calibrate::roll_position(&rolls, fin, run, out.roll_positions.len())
                {
                    out.roll_positions.push(u);
                }
                continue;
            }
            pending_pre = None;
            let st = gen3::BattleState::read(ram, a);
            let attacker = st.attacker;
            if attacker > 1 || st.target > 1 || attacker == st.target {
                continue;
            }
            let me = attacker == 0;
            let move_id = st.current_move;
            let Some(mv) = self.data.moves.get(move_id as usize) else { continue };
            let attack = Attack::new(&self.data, &st, me, self.emerald);
            out.damage.hits += 1;
            if gen3::damage::unsupported(&self.data, move_id).is_some() {
                out.damage.unsupported += 1;
                continue;
            }
            let crit = st.crit_multiplier == 2;
            let push = |out: &mut Collected, game: i32, calculator: Option<i32>, what: &str| {
                out.damage.mismatched += 1;
                if out.damage.mismatches.len() < mismatch_limit {
                    out.damage.mismatches.push(Mismatch {
                        run,
                        attacker_is_me: me,
                        move_name: mv.name.clone(),
                        crit,
                        game: game.max(0) as u32,
                        calculator: calculator.map(|c| c.max(0) as u32),
                        detail: format!("{what}; {}", self.describe(&st, me)),
                    });
                }
            };
            if hit.hook == hooks.set {
                // Fixed damage. Spit Up's stockpile is already spent here, so it is not checked.
                if mv.effect == e.spit_up || mv.effect == e.counter || mv.effect == e.mirror_coat {
                    out.damage.unsupported += 1;
                    continue;
                }
                if no_effect {
                    out.damage.missed += 1;
                    continue;
                }
                let game = st.move_damage;
                match attack.range(move_id, false) {
                    Ok(p) if p.min <= game && game <= p.max => out.damage.matched += 1,
                    Ok(p) => push(out, game, Some(p.max), &format!("fixed damage {}..{}", p.min, p.max)),
                    Err(_) => out.damage.unsupported += 1,
                }
                continue;
            }
            if hit.hook != hooks.normal {
                continue;
            }
            // The crit roll was made at `critcalc`, just before.
            if let Some(stage) = attack.crit_stage(move_id) {
                let c = out.crit.entry(stage as u8).or_default();
                c.0 += 1;
                c.1 += crit as u64;
            }
            let ctx = DmgContext {
                power: st.dynamic_power,
                kind: st.dynamic_type,
                multiplier: st.dmg_multiplier,
                ignore_screens: mv.effect == e.brick_break,
            };
            let predicted = attack.pre_roll(move_id, ctx, crit);
            let game = st.move_damage;
            if no_effect {
                // The game says the move does nothing (an immunity, Levitate, Wonder Guard).
                if predicted.is_none() {
                    out.damage.matched += 1;
                } else {
                    push(out, 0, predicted, "the game: no effect");
                }
                continue;
            }
            if predicted != Some(game) {
                push(out, game, predicted, &format!("context {ctx:?}"));
                continue;
            }
            // The calculator's own reading of the move's power, type and multiplier.
            if let Some(derived) = attack.derived_context(move_id) {
                // 0 stands for the move's own power and type.
                let power = |p: u16| if p == 0 { mv.power as u16 } else { p };
                let kind = |k: u8| if k == 0 { mv.kind } else { k & DYNAMIC_TYPE_MASK };
                if power(derived.power) != power(ctx.power) || kind(derived.kind) != kind(ctx.kind) || derived.multiplier != ctx.multiplier {
                    push(out, game, attack.pre_roll(move_id, derived, crit), &format!("the calculator's context {derived:?} vs the game's {ctx:?}"));
                    continue;
                }
            }
            out.damage.matched += 1;
            pending_pre = Some(game);
        }
    }

    fn describe(&self, st: &gen3::BattleState, me: bool) -> String {
        let (att, def) = if me { (&st.me, &st.foe) } else { (&st.foe, &st.me) };
        let mon = |b: &Battler| {
            format!(
                "{} L{} stats {:?} stages {:?} types {:?} ability {} item {} status1 {:#x} status2 {:#x} status3 {:#x}",
                self.data.species_name(b.mon.species),
                b.mon.level,
                b.mon.stats,
                b.mon.stat_stages,
                b.mon.types,
                self.data.ability_name(b.mon.ability),
                self.data.item_name(b.mon.item),
                b.mon.status1,
                b.mon.status2,
                b.status3
            )
        };
        format!(
            "attacker {}; defender {}; sides {:x?} weather {:#x} badges {:08b}",
            mon(att),
            mon(def),
            st.side_status,
            st.weather,
            st.badges
        )
    }
}
