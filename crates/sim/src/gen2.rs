//! Generation 2: Pokémon Crystal (the `crystal` crate) behind [`Backend`].

use crate::backend::*;
use crate::calibrate::{self, CritRow, DamageCheck, Mismatch, RngGate};
use crate::driver::{Driver, Outcome, RngMode};
use crate::edit::{MonConfig, patch_battle};
use crate::game::{GamePaths, boot_rom_for};
use crate::gb_mon;
use crate::rng::Rng;
use anyhow::{Context, Result, bail};
use crystal::damage::{Attack, KnownIds};
use crystal::fixture::{FixtureBuilder, MonSpec};
use crystal::screen::{Screen as TileScreen, Tilemap};
use crystal::state::{BattleMon, PARTYMON_STRUCT_LENGTH, PartyMon, Side, screens, substatus};
use crystal::{Addrs, RomData, Symbols};
use emu::{Breakpoint, Buttons, Emulator, Machine, Mem, RamCopy};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::sync::Arc;
use strategy::ast::{Flag, Stat, StatusKind, WeatherKind, Who};

/// The species byte of an egg in `wPartySpecies`.
const EGG: u8 = 0xFD;

/// `wOptions` bits.
pub const NO_TEXT_SCROLL: u8 = 1 << 4;
pub const BATTLE_SHIFT_SET: u8 = 1 << 6;
pub const BATTLE_SCENE_OFF: u8 = 1 << 7;

pub struct Gen2 {
    pub rom: Vec<u8>,
    pub boot_rom: Vec<u8>,
    pub paths: GamePaths,
    pub syms: Symbols,
    pub addrs: Addrs,
    pub data: RomData,
    pub ids: KnownIds,
    /// `wPutativeTMHMMove`: the move a level-up is trying to teach.
    move_to_learn: Option<crystal::Sym>,
    dex: Dex,
}

fn gb(m: &dyn Machine) -> &Emulator {
    m.as_any().downcast_ref::<Emulator>().expect("a Game Boy machine")
}

fn gb_mut(m: &mut dyn Machine) -> &mut Emulator {
    m.as_any_mut().downcast_mut::<Emulator>().expect("a Game Boy machine")
}

pub fn status_kind(s: crystal::state::Status) -> StatusKind {
    use crystal::state::Status;
    match s {
        Status::None => StatusKind::None,
        Status::Sleep(_) => StatusKind::Slp,
        Status::Poison => StatusKind::Psn,
        Status::Burn => StatusKind::Brn,
        Status::Freeze => StatusKind::Frz,
        Status::Paralysis => StatusKind::Par,
    }
}

impl Gen2 {
    pub fn load(rom: &[u8], paths: &GamePaths) -> Result<Gen2> {
        let boot_rom = boot_rom_for(MachineKind::Cgb, paths)?;
        let syms = Symbols::load(&paths.sym)?;
        let addrs = Addrs::resolve(&syms).with_context(|| format!("{} is missing a symbol the simulator needs", paths.sym.display()))?;
        let data = RomData::load(rom, &syms)?;
        let ids = KnownIds::resolve(&data);
        let dex = Dex {
            moves: data
                .moves
                .iter()
                .map(|m| MoveInfo {
                    id: m.id as u16,
                    name: m.name.clone(),
                    power: m.power,
                    kind: m.kind,
                    accuracy: ((m.accuracy as u32 * 100 + 128) / 255) as u8,
                    pp: m.pp,
                    priority: crate::backend::gb_priority(2, &m.name),
                    sure_hit: crate::backend::gb_sure_hit(2, &m.name),
                    effect: m.effect as u16,
                    variable_power: matches!(
                        m.effect,
                        crystal::damage::effect::RETURN | crystal::damage::effect::FRUSTRATION | crystal::damage::effect::HIDDEN_POWER
                    ),
                })
                .collect(),
            species: data.species.iter().map(|s| s.name.clone()).collect(),
            items: data.items.iter().map(|i| i.name.clone()).collect(),
            types: data.type_names.clone(),
            trainer_classes: data.trainer_classes.clone(),
            abilities: Vec::new(),
        };
        let move_to_learn = syms.get("wPutativeTMHMMove");
        Ok(Gen2 { rom: rom.to_vec(), boot_rom, paths: paths.clone(), syms, addrs, data, ids, move_to_learn, dex })
    }

    fn r(&self, m: &dyn Machine, s: crystal::Sym) -> u8 {
        gb(m).read(s.bank, s.addr)
    }

    /// The game's `Random` routine, for the "ideal" RNG mode.
    pub fn random_range(&self) -> emu::DivOverride {
        emu::DivOverride { pc_start: self.addrs.Random.addr, pc_end: self.addrs.Random_end.addr, bank: None }
    }

    /// The game's `Random` for the "parity" RNG mode: its final `ret`, and the RNG bytes.
    pub fn random_override(&self, log: bool) -> Result<emu::RandomOverride> {
        let a = &self.addrs;
        let ret = self.addrs.Random_end.offset(0xffff);
        if self.rom.get(ret.rom_offset()) != Some(&0xc9) || ret.addr >= 0x4000 {
            bail!("expected `Random` in ROM bank 0 to end in `ret`; parity mode cannot hook this ROM");
        }
        let hram = |s: crystal::Sym| s.addr as usize - 0xff80;
        Ok(emu::RandomOverride { ret: ret.addr, hram_add: hram(a.hRandomAdd), hram_sub: hram(a.hRandomSub), log })
    }

    fn mon_info(&self, m: &PartyMon) -> MonInfo {
        MonInfo {
            species: m.species as u16,
            species_name: self.data.species_name(m.species).to_string(),
            level: m.level,
            item: m.item as u16,
            moves: m.moves.map(|x| x as u16),
            pp: m.pp.map(|p| p & 0x3f),
            hp: m.hp,
            max_hp: m.max_hp,
            stats: m.stats,
        }
    }

    fn battle_mon_info(&self, m: &BattleMon) -> MonInfo {
        MonInfo {
            species: m.species as u16,
            species_name: self.data.species_name(m.species).to_string(),
            level: m.level,
            item: m.item as u16,
            moves: m.moves.map(|x| x as u16),
            pp: m.pp.map(|p| p & 0x3f),
            hp: m.hp,
            max_hp: m.max_hp,
            stats: m.stats,
        }
    }

    /// Enemy mons with HP left: the party structs for the others, live HP for the one out.
    pub fn foes_left(&self, mem: &impl Mem) -> (u8, u8) {
        let a = &self.addrs;
        let count = mem.read(a.wOTPartyCount.bank, a.wOTPartyCount.addr).min(6);
        let cur = mem.read(a.wCurOTMon.bank, a.wCurOTMon.addr);
        let live = mem.read_u16_be(a.wEnemyMon.bank, a.wEnemyMon.addr + 16);
        let mut left = 0;
        for i in 0..count {
            let hp = if i == cur {
                live
            } else {
                let at = a.wOTPartyMon1.offset(i as u16 * PARTYMON_STRUCT_LENGTH + 34);
                mem.read_u16_be(at.bank, at.addr)
            };
            if hp > 0 {
                left += 1;
            }
        }
        (left, count)
    }

    /// Turbo: `DelayFrames` (`call DelayFrame / dec c / jr nz / ret`) becomes
    /// `call DelayFrame / ld c, 0 / ret`, so every fixed wait lasts one frame.
    pub fn patch_turbo(&self, emu: &mut Emulator) -> Result<()> {
        let df = self.syms.require("DelayFrames")?;
        let one = self.syms.require("DelayFrame")?;
        let [lo, hi] = one.addr.to_le_bytes();
        let off = df.rom_offset();
        let expected = [0xcd, lo, hi, 0x0d, 0x20, 0xfa, 0xc9];
        if self.rom.get(off..off + 7) != Some(&expected[..]) {
            bail!("DelayFrames is not the expected code; turbo mode cannot patch this ROM");
        }
        emu.patch_rom(off, &[0xcd, lo, hi, 0x0e, 0x00, 0xc9]);
        Ok(())
    }

    fn side_state(&self, s: &Side, is_me: bool) -> SideState {
        let mut out = SideState {
            species: s.mon.species as u16,
            level: s.mon.level,
            hp: s.mon.hp,
            max_hp: s.mon.max_hp,
            status: status_kind(s.mon.status()),
            stages: std::array::from_fn(|i| s.stage(i)),
            moves: s.mon.moves.map(|m| m as u16),
            pp: s.mon.pp.map(|p| p & 0x3f),
            disabled_slot: None,
            locked: [false; 4],
            last_move: s.last_move as u16,
            flags: 0,
            item: s.mon.item as u16,
            limited_stats: Some(s.mon.stats),
        };
        if is_me {
            // wPlayerDisableCount: high nibble = disabled slot + 1, low nibble = turns left.
            let d = s.disable_count;
            let slot = d >> 4;
            out.disabled_slot = (slot != 0 && d & 0xf != 0).then(|| slot as usize - 1);
        }
        let flags = [
            (Flag::Reflect, s.has_screen(screens::REFLECT)),
            (Flag::LightScreen, s.has_screen(screens::LIGHT_SCREEN)),
            (Flag::Safeguard, s.has_screen(screens::SAFEGUARD)),
            (Flag::Spikes, s.has_screen(screens::SPIKES)),
            (Flag::Confused, s.has(substatus::CONFUSED)),
            (Flag::Attracted, s.has(substatus::IN_LOVE)),
            (Flag::Cursed, s.has(substatus::CURSE)),
            (Flag::Encored, s.has(substatus::ENCORED)),
            (Flag::Disabled, s.disable_count & 0xf != 0),
            (Flag::Seeded, s.has(substatus::LEECH_SEED)),
            (Flag::Substitute, s.has(substatus::SUBSTITUTE)),
            (Flag::Toxic, s.has(substatus::TOXIC)),
            (Flag::Nightmare, s.has(substatus::NIGHTMARE)),
            (Flag::PerishSong, s.has(substatus::PERISH)),
            (Flag::Identified, s.has(substatus::IDENTIFIED)),
            (Flag::Recharging, s.has(substatus::RECHARGE)),
            (Flag::FocusEnergy, s.has(substatus::FOCUS_ENERGY)),
            (Flag::Mist, s.has(substatus::MIST)),
            (Flag::Protected, s.has(substatus::PROTECT)),
            (Flag::Flinched, s.has(substatus::FLINCHED)),
            (Flag::Trapped, s.has(substatus::CANT_RUN)),
            // Held by the other side's Wrap, Bind, Fire Spin, Clamp or Whirlpool.
            (Flag::Bound, s.wrap_count != 0),
            // The first turn of Solar Beam, Razor Wind, Skull Bash, Sky Attack, Fly or Dig.
            (Flag::Charging, s.has(substatus::CHARGED)),
            (Flag::SemiInvulnerable, s.has(substatus::FLYING) || s.has(substatus::UNDERGROUND)),
        ];
        for (f, on) in flags {
            out.set(f, on);
        }
        out
    }

    /// The party slot the battle sends out first: the first Pokémon with HP left that is not an egg.
    fn lead_slot(&self, emu: &Emulator) -> Option<u16> {
        let a = &self.addrs;
        let count = emu.read(a.wPartyCount.bank, a.wPartyCount.addr).min(6) as u16;
        (0..count).find(|&i| {
            let at = a.wPartyMon1.offset(i * PARTYMON_STRUCT_LENGTH + 34);
            emu.read(a.wPartySpecies.bank, a.wPartySpecies.addr.wrapping_add(i)) != EGG && emu.read_bytes(at.bank, at.addr, 2) != [0, 0]
        })
    }

    /// The battle as the strategy sees it, from any memory holding the game's RAM (the
    /// emulator's, or the native engine's).
    pub fn state_of(&self, mem: &impl Mem) -> BattleState {
        let st = crystal::BattleState::read(mem, &self.addrs);
        BattleState {
            me: self.side_state(&st.me, true),
            foe: self.side_state(&st.foe, false),
            weather: match st.weather_byte() {
                1 => WeatherKind::Rain,
                2 => WeatherKind::Sun,
                3 => WeatherKind::Sand,
                _ => WeatherKind::None,
            },
            weather_turns: if st.weather_byte() == 0 { 0 } else { st.weather_count },
            foe_slot: st.foe_slot,
            foe_party_hp: st.foe_party_hp.clone(),
            foe_party_species: st.foe_party_species.iter().map(|&s| s as u16).collect(),
            raw: Arc::new(st),
        }
    }

    fn at_battle_turn(&self, emu: &Emulator) -> bool {
        let bt = self.addrs.BattleTurn;
        emu.registers().pc == bt.addr && emu.read(self.addrs.hROMBank.bank, self.addrs.hROMBank.addr) == bt.bank
    }
}

const HRAM_ROM_BANK: usize = 0x1d;

impl Backend for Gen2 {
    fn generation(&self) -> u8 {
        2
    }

    fn dex(&self) -> &Dex {
        &self.dex
    }

    fn machine_kind_for_state(&self, state: &[u8]) -> Result<MachineKind> {
        let model = emu::state_model(state)?;
        if model != emu::MODEL {
            bail!("the save state is for {model:?}, but Super Shuckie runs Game Boy Color games as {:?}", emu::MODEL);
        }
        Ok(MachineKind::Cgb)
    }

    fn new_machine(&self, kind: MachineKind) -> Result<Box<dyn Machine>> {
        if kind != MachineKind::Cgb {
            bail!("Crystal runs on a Game Boy Color");
        }
        let mut emu = Emulator::new(&self.rom, &self.boot_rom);
        if self.addrs.wBattleTurnCounter.is_none() {
            // The cartridge keeps no turn counter: count `BattleTurn` (its turn loop starts there)
            // on the host instead, without touching the game.
            let bt = self.addrs.BattleTurn;
            emu.set_pc_counter(Some(Breakpoint { bank: bt.bank, addr: bt.addr }), HRAM_ROM_BANK);
        }
        Ok(Box::new(emu))
    }

    fn load_state(&self, m: &mut dyn Machine, state: &[u8]) -> Result<()> {
        gb_mut(m).load_state(state)
    }

    fn apply_speed_flags(&self, m: &mut dyn Machine) {
        let a = &self.addrs;
        let emu = gb_mut(m);
        let o = emu.read(a.wOptions.bank, a.wOptions.addr);
        let o = (o & !0x07) | 0x01 | NO_TEXT_SCROLL | BATTLE_SHIFT_SET | BATTLE_SCENE_OFF;
        emu.write(a.wOptions.bank, a.wOptions.addr, &[o]);
    }

    fn in_battle(&self, m: &dyn Machine) -> bool {
        self.r(m, self.addrs.wBattleMode) != 0
    }

    fn at_menu(&self, m: &dyn Machine) -> bool {
        !matches!(Tilemap::read(gb(m), &self.addrs).screen(), TileScreen::Other)
    }

    fn reach_first_turn(&self, m: &mut dyn Machine) -> Result<()> {
        // Advance through the intro (B only answers text) until the first turn begins.
        let emu = gb_mut(m);
        let mut f = 0u64;
        loop {
            if f > 4000 {
                bail!("the battle started but turn 1 never began (is this a trainer battle?)");
            }
            emu.set_buttons(if f % 12 < 6 { Buttons::B } else { Buttons::NONE });
            if emu.run_until(1, |e| self.at_battle_turn(e)) {
                break;
            }
            f += 1;
        }
        emu.set_buttons(Buttons::NONE);
        Ok(())
    }

    fn check_battle(&self, m: &dyn Machine) -> Result<()> {
        if self.r(m, self.addrs.wBattleMode) != 2 {
            bail!("this is a wild battle; the simulator handles trainer battles");
        }
        if self.r(m, self.addrs.wLinkMode) != 0 {
            bail!("link battles are not supported");
        }
        Ok(())
    }

    fn battle_info(&self, m: &dyn Machine) -> BattleInfo {
        let a = &self.addrs;
        let emu = gb(m);
        let r = |s: crystal::Sym| emu.read(s.bank, s.addr);
        let count = r(a.wOTPartyCount).min(6);
        let party: Vec<PartyMon> = (0..count as u16).map(|i| PartyMon::read(emu, a.wOTPartyMon1.offset(i * PARTYMON_STRUCT_LENGTH))).collect();
        let foe_party = party.iter().map(|p| self.mon_info(p)).collect();
        let me = BattleMon::read(emu, a.wBattleMon);
        let se = |kind: u8, defender: [u8; 2]| crate::order::fold(self.data.effectiveness_entries(kind, defender, false)) > 10;
        let (foe_order, foe_order_fixed) = crate::order::crystal(
            party.len(),
            |i| party[i].moves.iter().take_while(|&&m| m != 0).any(|&m| self.data.moves.get(m as usize).is_some_and(|mv| se(mv.kind, me.types))),
            |i| self.data.species.get(party[i].species as usize).is_some_and(|s| se(me.types[0], s.types) || se(me.types[1], s.types)),
        );
        let class = r(a.wOtherTrainerClass);
        let id = r(a.wOtherTrainerID);
        BattleInfo {
            game: "Pokémon Crystal".into(),
            trainer_class: class as u16,
            trainer_id: id as u16,
            class_name: self.data.trainer_class_name(class).to_string(),
            trainer_name: self
                .data
                .trainers
                .iter()
                .find(|t| t.class == class && t.id == id)
                .map(|t| t.name.clone())
                .unwrap_or_else(|| crystal::charmap::decode_name(&emu.read_bytes(a.wOTPlayerName.bank, a.wOTPlayerName.addr, 11))),
            foe_party,
            foe_order,
            foe_order_fixed,
            me: self.battle_mon_info(&me),
            my_nickname: crystal::charmap::decode_name(&emu.read_bytes(a.wBattleMonNickname.bank, a.wBattleMonNickname.addr, 11)),
            my_party_size: r(a.wPartyCount),
            badges: format!("{} Johto, {} Kanto", r(a.wJohtoBadges).count_ones(), r(a.wKantoBadges).count_ones()),
            badge_boosts: Some(crate::edit::BadgeBoosts::Crystal { johto: r(a.wJohtoBadges) }),
        }
    }

    fn lead(&self, m: &dyn Machine) -> (MonInfo, u8) {
        let a = &self.addrs;
        let emu = gb(m);
        let p = PartyMon::read(emu, a.wPartyMon1);
        (self.mon_info(&p), emu.read(a.wPartyCount.bank, a.wPartyCount.addr))
    }

    fn configure(&self, m: &mut dyn Machine, rng: RngMode, turbo: bool) -> Result<()> {
        let emu = gb_mut(m);
        match rng {
            RngMode::Ideal => emu.set_div_override(Some(self.random_range())),
            RngMode::Parity => emu.set_random_override(Some(self.random_override(false)?)),
            RngMode::Authentic => {}
        }
        if turbo {
            self.patch_turbo(emu)?;
        }
        Ok(())
    }

    fn seed(&self, m: &mut dyn Machine, rng: &mut Rng, mode: RngMode) {
        let a = &self.addrs;
        let emu = gb_mut(m);
        match mode {
            RngMode::Authentic => {
                // Turn 1 begins before any menu, so the battle's entropy goes in here.
                emu.write(a.hRandomAdd.bank, a.hRandomAdd.addr, &[rng.byte()]);
                emu.write(a.hRandomSub.bank, a.hRandomSub.addr, &[rng.byte()]);
            }
            RngMode::Ideal | RngMode::Parity => emu.seed_div_override(rng.next_u64()),
        }
    }

    fn turn_counting(&self) -> TurnCounting {
        TurnCounting::BeforeChoice
    }

    fn frame(&self, m: &dyn Machine) -> FrameInfo {
        let a = &self.addrs;
        let v = gb(m).view();
        let r = |s: crystal::Sym| v.read(s.bank, s.addr);
        let by_me = r(a.hBattleTurn) == 0;
        let ended = (r(a.wBattleEnded) != 0).then(|| match r(a.wBattleResult) & 0x3f {
            0 => Outcome::Win,
            1 => Outcome::Loss,
            _ => Outcome::Draw,
        });
        let turn_counter = match a.wBattleTurnCounter {
            Some(t) => u16::from_be_bytes([r(t), r(t.offset(1))]) as u32,
            None => gb(m).pc_count() as u32,
        };
        FrameInfo {
            turn_counter,
            my_slot: r(a.wCurBattleMon),
            my_hp: v.read_u16_be(a.wBattleMon.bank, a.wBattleMon.addr + 16),
            foe_hp: v.read_u16_be(a.wEnemyMon.bank, a.wEnemyMon.addr + 16),
            foe_slot: r(a.wCurOTMon),
            attack: AttackInfo {
                by_me,
                move_id: if by_me { r(a.wCurPlayerMove) } else { r(a.wCurEnemyMove) } as u16,
                damage: v.read_u16_be(a.wCurDamage.bank, a.wCurDamage.addr),
                crit: r(a.wCriticalHit) != 0,
            },
            ended,
            foes_left: self.foes_left(&v).0,
        }
    }

    fn foe_pic_shown(&self, m: &dyn Machine) -> bool {
        Tilemap::read(&gb(m).view(), &self.addrs).foe_pic_shown()
    }

    fn my_pic_shown(&self, m: &dyn Machine) -> bool {
        Tilemap::read(&gb(m).view(), &self.addrs).my_pic_shown()
    }

    fn win_text_done(&self, m: &dyn Machine) -> bool {
        defeated_text_done(&Tilemap::read(&gb(m).view(), &self.addrs).textbox())
    }

    fn screen(&self, m: &dyn Machine) -> (Screen, bool) {
        let a = &self.addrs;
        let v = gb(m).view();
        let screen = Tilemap::read(&v, a).screen();
        let (cy, cx) = (v.read(a.wMenuCursorY.bank, a.wMenuCursorY.addr), v.read(a.wMenuCursorX.bank, a.wMenuCursorX.addr));
        let agrees = match &screen {
            TileScreen::BattleMenu { cursor: Some(c) } => cy >= 1 && cx >= 1 && (cy - 1) * 2 + (cx - 1) == *c,
            TileScreen::MoveMenu { cursor: Some(c) } => cy == c + 1,
            TileScreen::ForgetMenu { cursor: Some(c) } => cy == c + 1,
            _ => true,
        };
        let learning = self.move_to_learn.map_or(0, |s| v.read(s.bank, s.addr) as u16);
        let screen = match screen {
            TileScreen::BattleMenu { cursor } => Screen::BattleMenu { cursor },
            TileScreen::MoveMenu { cursor } => Screen::MoveMenu { cursor },
            // A level-up's new move with every slot full: "Delete an older move to make room for
            // X?", and after a no, "Stop learning X?". The strategy's `learn` rules answer.
            TileScreen::YesNo { text, yes_selected } if learning != 0 && text.to_ascii_lowercase().contains("stop learning") => {
                Screen::LearnAsk { stop: true, yes_selected, learning }
            }
            TileScreen::YesNo { text, yes_selected } if learning != 0 && text.to_ascii_lowercase().contains("room") => {
                Screen::LearnAsk { stop: false, yes_selected, learning }
            }
            // Decline everything else (and, without `wPutativeTMHMMove`, every new move: "Stop
            // learning X?" yes).
            TileScreen::YesNo { text, yes_selected } => {
                let want_yes = text.to_ascii_lowercase().contains("stop learning");
                Screen::YesNo { want_yes, yes_selected, text }
            }
            TileScreen::ForgetMenu { cursor } => Screen::ForgetMenu { cursor },
            TileScreen::Other => Screen::Other,
        };
        (screen, agrees)
    }

    fn state(&self, m: &dyn Machine) -> BattleState {
        self.state_of(&gb(m).view())
    }

    fn battle_menu_press(&self, cursor: u8) -> Buttons {
        match cursor {
            0 => Buttons::A,
            1 => Buttons::LEFT,
            _ => Buttons::UP,
        }
    }

    fn move_menu_press(&self, cursor: u8, slot: u8) -> Buttons {
        if cursor == slot {
            Buttons::A
        } else if cursor < slot {
            Buttons::DOWN
        } else {
            Buttons::UP
        }
    }

    fn foe_choice(&self, m: &dyn Machine, at: ChoicePoint) -> Option<u16> {
        // The AI chooses before the battle menu opens.
        if at != ChoicePoint::Decision {
            return None;
        }
        let a = &self.addrs;
        let emu = gb(m);
        let mv = emu.read(a.wCurEnemyMove.bank, a.wCurEnemyMove.addr);
        let foe = BattleMon::read(emu, a.wEnemyMon);
        Some(if foe.moves.contains(&mv) { mv as u16 } else { 0 })
    }

    fn raised_stat(&self, move_id: u16) -> Option<Stat> {
        let effect = self.data.moves.get(move_id as usize)?.effect;
        Some(match effect {
            10 | 50 | 109 | 142 => Stat::Atk, // Attack up (2), Curse, Belly Drum
            11 | 51 | 156 => Stat::Def,       // Defense up (2), Defense Curl
            12 | 52 => Stat::Spe,
            13 | 53 => Stat::Spa,
            14 | 54 => Stat::Spd,
            15 | 55 => Stat::Acc,
            16 | 56 => Stat::Eva,
            _ => return None,
        })
    }

    fn lowered_stat(&self, move_id: u16) -> Option<Stat> {
        // Down 1, down 2, and down when an attack hits.
        Some(match self.data.moves.get(move_id as usize)?.effect {
            18 | 58 | 68 => Stat::Atk,
            19 | 59 | 69 => Stat::Def,
            20 | 60 | 70 => Stat::Spe,
            21 | 61 | 71 => Stat::Spa,
            22 | 62 | 72 => Stat::Spd,
            23 | 63 | 73 => Stat::Acc,
            24 | 64 | 74 => Stat::Eva,
            _ => return None,
        })
    }

    fn damage_supported(&self, move_id: u16) -> Result<(), String> {
        let id = u8::try_from(move_id).map_err(|_| format!("unknown move id {move_id}"))?;
        crystal::damage::is_supported(&self.data, id).map_err(|e| e.to_string())
    }

    fn damage(&self, state: &BattleState, attacker: Who, move_id: u16, crit: bool) -> DamageRange {
        let Some(st) = state.raw.downcast_ref::<crystal::BattleState>() else { return DamageRange::NONE };
        let Ok(id) = u8::try_from(move_id) else { return DamageRange::NONE };
        let (a, d) = match attacker {
            Who::Me => (&st.me, &st.foe),
            Who::Foe => (&st.foe, &st.me),
        };
        let attack = Attack {
            rom: &self.data,
            ids: &self.ids,
            attacker: a,
            defender: d,
            attacker_is_player: attacker == Who::Me,
            field: crystal::damage::Field { weather: st.weather_byte(), johto_badges: st.johto_badges, kanto_badges: st.kanto_badges },
        };
        match attack.range(id, crit) {
            Ok(r) => DamageRange { min: r.min, max: r.max, hits: r.hits, ohko: r.ohko, rolls: r.rolls, same_roll_each_hit: false },
            Err(_) => DamageRange::NONE,
        }
    }

    /// `DetermineMoveOrder` (after move priority and Quick Claw): the battle structs' Speed,
    /// which already has the stat stage and paralysis applied.
    fn speed_order(&self, state: &BattleState) -> std::cmp::Ordering {
        let Some(st) = state.raw.downcast_ref::<crystal::BattleState>() else { return std::cmp::Ordering::Equal };
        st.me.mon.stats[2].cmp(&st.foe.mon.stats[2])
    }

    fn calibrate(&self, driver: &Driver, runs: u64, threads: usize) -> Result<Calibration> {
        let bps = self.breakpoints()?;
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads.max(1)).build()?;
        let chunks: Vec<Vec<u64>> =
            (0..runs).collect::<Vec<_>>().chunks(((runs as usize) / threads.max(1)).max(1)).map(|c| c.to_vec()).collect();
        let results: Vec<(Collected, Vec<crate::driver::RunRecord>)> = pool.install(|| {
            chunks
                .par_iter()
                .map(|chunk| {
                    let mut machine = driver.emulator();
                    gb_mut(machine.as_mut()).set_breakpoints(bps.clone(), HRAM_ROM_BANK);
                    let mut c = Collected::default();
                    let mut recs = Vec::new();
                    for &i in chunk {
                        let rec = driver.run(machine.as_mut(), i, None);
                        let hits = gb_mut(machine.as_mut()).take_hits();
                        self.process(i, hits, &mut c, 50);
                        recs.push(rec);
                    }
                    (c, recs)
                })
                .collect()
        });

        let mut damage = DamageCheck::default();
        let mut crit: BTreeMap<u8, (u64, u64)> = BTreeMap::new();
        let mut positions = Vec::new();
        let mut records = Vec::new();
        for (c, recs) in results {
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

        let chances = &self.data.crit_chances;
        let crit_rows = crit
            .into_iter()
            .map(|(stage, (trials, crits))| CritRow::new(stage, chances.get(stage as usize).copied().unwrap_or(0) as f64 / 256.0, trials, crits))
            .collect();
        let gate = RngGate::from_positions(crit_rows, &positions, 10);
        Ok(Calibration { damage, gate, records })
    }

    fn replay_format(&self, _kind: MachineKind) -> ReplayFormat {
        ReplayFormat { console: 3, core: emu::CORE_VERSION, input_bytes: 1 }
    }

    fn new_game(&self, kind: MachineKind) -> Result<Vec<u8>> {
        if kind != MachineKind::Cgb {
            bail!("Crystal runs on a Game Boy Color");
        }
        let mut emu = Emulator::new(&self.rom, &self.boot_rom);
        let mut fb = FixtureBuilder { emu: &mut emu, addrs: &self.addrs, rom: &self.data, syms: &self.syms, verbose: false };
        fb.new_game(30_000)?;
        Ok(emu.save_state())
    }

    fn continue_save(&self, sav: &[u8]) -> Result<Vec<u8>> {
        let mut emu = Emulator::new(&self.rom, &self.boot_rom);
        emu.load_sram(sav);
        let mut fb = FixtureBuilder { emu: &mut emu, addrs: &self.addrs, rom: &self.data, syms: &self.syms, verbose: false };
        fb.continue_game(20_000)?;
        Ok(emu.save_state())
    }

    fn battery(&self, m: &dyn Machine) -> Vec<u8> {
        gb(m).sram()
    }

    fn continue_timed(&self, kind: MachineKind, sav: &[u8]) -> Result<(Vec<u8>, u64)> {
        if kind != MachineKind::Cgb {
            bail!("Crystal runs on a Game Boy Color");
        }
        let mut emu = Emulator::new(&self.rom, &self.boot_rom);
        emu.load_sram(sav);
        let mut fb = FixtureBuilder { emu: &mut emu, addrs: &self.addrs, rom: &self.data, syms: &self.syms, verbose: false };
        fb.continue_game(20_000)?;
        Ok((emu.save_state(), emu.frames().saturating_sub(crystal::fixture::CONTINUE_QUIET_FRAMES)))
    }

    fn fixture(&self, base: &[u8], spec: &FixtureSpec) -> Result<Vec<u8>> {
        let mut emu = Emulator::new(&self.rom, &self.boot_rom);
        emu.load_state(base)?;
        let mut fb = FixtureBuilder { emu: &mut emu, addrs: &self.addrs, rom: &self.data, syms: &self.syms, verbose: false };
        if !spec.mons.is_empty() {
            let specs = spec.mons.iter().map(|m| MonSpec::parse(m, &self.data)).collect::<Result<Vec<_>>>()?;
            fb.set_party(&specs, &self.rom)?;
        }
        if let Some((johto, kanto)) = spec.badge_sets() {
            fb.set_badges(johto, kanto);
        }
        if let Some(t) = &spec.trainer {
            let found = self.data.find_trainers(t);
            match found.as_slice() {
                [one] => fb.queue_trainer_battle(one.class, one.id),
                [] => bail!("no trainer named `{t}`"),
                many => bail!(
                    "`{t}` is ambiguous: {}; use CLASS:ID",
                    many.iter()
                        .map(|x| format!("{}:{} ({}, {} Pokémon)", x.class, x.id, self.data.trainer_class_name(x.class), x.party.len()))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            }
        }
        Ok(emu.save_state())
    }

    fn trainers(&self) -> Vec<(String, String, String)> {
        self.data
            .trainers
            .iter()
            .map(|t| {
                (
                    format!("{}:{}", t.class, t.id),
                    format!("{} {}", self.data.trainer_class_name(t.class), t.name),
                    t.party.iter().map(|m| format!("{} L{}", self.data.species_name(m.species), m.level)).collect::<Vec<_>>().join(", "),
                )
            })
            .collect()
    }
    fn battle_trainer(&self, m: &dyn Machine) -> Option<u16> {
        let a = &self.addrs;
        let (class, id) = (self.r(m, a.wOtherTrainerClass), self.r(m, a.wOtherTrainerID));
        (self.r(m, a.wBattleMode) == 2 && class != 0 && id != 0).then_some((class as u16) << 8 | id as u16)
    }

    fn lead_config(&self, m: &dyn Machine) -> Option<MonConfig> {
        let emu = gb(m);
        let at = self.addrs.wPartyMon1.offset(self.lead_slot(emu)? * PARTYMON_STRUCT_LENGTH);
        Some(gb_mon::read_party(&emu.read_bytes(at.bank, at.addr, gb_mon::GEN2.party_len), &gb_mon::GEN2))
    }

    fn calc_stats(&self, cfg: &MonConfig) -> [u16; 6] {
        let Some(base) = self.data.species.get(cfg.species as usize) else { return cfg.stats };
        let s = |k: usize, iv: usize| crystal::fixture::calc_stat(base.stats[k], cfg.ivs[iv], cfg.evs[iv], cfg.level, k == 0);
        [s(0, 0), s(1, 1), s(2, 2), s(3, 3), s(4, 4), s(5, 4)]
    }

    fn gender(&self, cfg: &MonConfig) -> Option<crate::edit::Gender> {
        let base = self.data.species.get(cfg.species as usize).filter(|_| cfg.species != 0)?;
        Some(crate::edit::gen2_gender(base.gender_ratio, cfg.ivs[1], cfg.ivs[3]))
    }

    fn exp_at_level(&self, species: u16, _form: u8, level: u8) -> Option<u32> {
        let base = self.data.species.get(species as usize)?;
        crystal::fixture::exp_at_level(&self.rom, &self.syms, base.growth_rate, level).ok()
    }

    fn learnset(&self, species: u16, _form: u8) -> Vec<(u8, u16)> {
        self.data.learnsets.get(species as usize).map(|l| l.iter().map(|&(lv, m)| (lv, m as u16)).collect()).unwrap_or_default()
    }

    fn can_forget_moves(&self) -> bool {
        self.move_to_learn.is_some()
    }

    fn write_lead_config(&self, m: &mut dyn Machine, cfg: &MonConfig) -> Result<()> {
        let range = self.exp_range(cfg.species, cfg.form, cfg.level);
        let emu = gb_mut(m);
        let Some(slot) = self.lead_slot(emu) else { bail!("the party has no Pokémon able to fight") };
        let at = self.addrs.wPartyMon1.offset(slot * PARTYMON_STRUCT_LENGTH);
        let mut b = emu.read_bytes(at.bank, at.addr, PARTYMON_STRUCT_LENGTH as usize);
        let old = gb_mon::read_party(&b, &gb_mon::GEN2);
        let exp = crate::edit::exp_to_write(cfg, old.level, old.exp.unwrap_or(0), range);
        gb_mon::write_party(&mut b, &gb_mon::GEN2, cfg, exp);
        emu.write(at.bank, at.addr, &b);
        Ok(())
    }

    fn write_lead_species(&self, m: &mut dyn Machine, species: u16) -> Result<()> {
        let Some(base) = self.data.species.get(species as usize).filter(|b| species != 0 && species < 0xFC && !b.name.is_empty()) else {
            bail!("no species {species} in this game")
        };
        let a = self.addrs.clone();
        let emu = gb_mut(m);
        let Some(slot) = self.lead_slot(emu) else { bail!("the party has no Pokémon able to fight") };
        let at = a.wPartyMon1.offset(slot * PARTYMON_STRUCT_LENGTH);
        let mut b = emu.read_bytes(at.bank, at.addr, PARTYMON_STRUCT_LENGTH as usize);
        let level = b[gb_mon::GEN2.level];
        // The least experience the level takes for the new species' growth rate.
        let exp = crystal::fixture::exp_at_level(&self.rom, &self.syms, base.growth_rate, level)?;
        b[0] = species as u8;
        b[gb_mon::GEN2.exp..gb_mon::GEN2.exp + 3].copy_from_slice(&exp.to_be_bytes()[1..]);
        emu.write(at.bank, at.addr, &b);
        let list = a.wPartySpecies.offset(slot);
        emu.write(list.bank, list.addr, &[species as u8]);
        let mut nick = crystal::charmap::encode(&base.name);
        nick.resize(11, 0x50);
        let nk = a.wPartyMonNicknames.offset(slot * 11);
        emu.write(nk.bank, nk.addr, &nick);
        Ok(())
    }

    fn party(&self, m: &dyn Machine) -> Vec<PartyMember> {
        let a = &self.addrs;
        let emu = gb(m);
        let count = emu.read(a.wPartyCount.bank, a.wPartyCount.addr).min(6) as u16;
        (0..count)
            .map(|i| {
                let species = emu.read(a.wPartySpecies.bank, a.wPartySpecies.addr.wrapping_add(i));
                let at = a.wPartyMon1.offset(i * PARTYMON_STRUCT_LENGTH);
                let c = gb_mon::read_party(&emu.read_bytes(at.bank, at.addr, gb_mon::GEN2.party_len), &gb_mon::GEN2);
                let egg = species == EGG;
                PartyMember {
                    species: c.species,
                    species_name: if egg { "Egg".into() } else { self.data.species_name(c.species as u8).to_string() },
                    level: c.level,
                    hp: c.hp.unwrap_or(0),
                    max_hp: c.stats[0],
                    egg,
                }
            })
            .collect()
    }

    fn bench_party(&self, m: &mut dyn Machine, slots: &[u8]) -> Result<()> {
        let a = &self.addrs;
        let emu = gb_mut(m);
        for &s in slots {
            let at = a.wPartyMon1.offset(s as u16 * PARTYMON_STRUCT_LENGTH + gb_mon::GEN2.hp as u16);
            emu.write(at.bank, at.addr, &[0, 0]);
        }
        Ok(())
    }

    fn species_list(&self) -> Vec<(u16, String)> {
        self.data.species.iter().enumerate().filter(|(i, b)| *i != 0 && *i < 0xFC && !b.name.is_empty() && b.stats.iter().any(|&v| v != 0)).map(|(i, b)| (i as u16, b.name.clone())).collect()
    }

    fn patch_battle_lead(&self, m: &mut dyn Machine, cfg: &MonConfig, original: &MonConfig) -> Result<bool> {
        let a = &self.addrs;
        let emu = gb_mut(m);
        let l = &gb_mon::GEN2;
        let mut b = emu.read_bytes(a.wBattleMon.bank, a.wBattleMon.addr, l.battle_len);
        if b[0] as u16 != cfg.species {
            return Ok(false);
        }
        let Some(lead) = patch_battle(original, cfg, &gb_mon::read_battle(&b, l)) else { return Ok(false) };
        gb_mon::write_battle(&mut b, l, &lead);
        emu.write(a.wBattleMon.bank, a.wBattleMon.addr, &b);
        // wPlayerStats: the stats before badge boosts and status, which stat changes start from.
        let stats: Vec<u8> = cfg.stats[1..].iter().flat_map(|v| v.to_be_bytes()).collect();
        emu.write(a.wPlayerAttack.bank, a.wPlayerAttack.addr, &stats);
        Ok(true)
    }
}

/// What the breakpoints gathered over a chunk of runs.
#[derive(Default)]
struct Collected {
    damage: DamageCheck,
    crit: BTreeMap<u8, (u64, u64)>,
    roll_positions: Vec<f64>,
}

impl Gen2 {
    /// - **Damage calculator vs the game.** A breakpoint at the entry of
    ///   `BattleCommand_DamageVariation` copies RAM at the moment `wCurDamage` holds the whole
    ///   formula except the random roll. The calculator, fed the same RAM, must produce exactly
    ///   that value for every hit.
    /// - **RNG.** Critical-hit rates per crit stage against the game's own chance table (stage read
    ///   from register C at `BattleCommand_Critical.Tally`), and where in the 217-255 range the
    ///   rolls land (pre- and post-roll damage paired across the routine).
    fn breakpoints(&self) -> Result<Vec<Breakpoint>> {
        let s = &self.syms;
        let dv = s.require("BattleCommand_DamageVariation")?;
        let check_hit = s.require("BattleCommand_CheckHit")?;
        let tally = s.require("BattleCommand_Critical.Tally")?;
        let ret = check_hit.offset(0xffff); // the `ret` just before the next routine
        if self.rom[ret.rom_offset()] != 0xc9 {
            bail!("expected `ret` at the end of BattleCommand_DamageVariation");
        }
        Ok(vec![
            Breakpoint { bank: dv.bank, addr: dv.addr },
            Breakpoint { bank: ret.bank, addr: ret.addr },
            Breakpoint { bank: tally.bank, addr: tally.addr },
        ])
    }

    fn process(&self, run: u64, hits: Vec<(usize, RamCopy)>, out: &mut Collected, mismatch_limit: usize) {
        let a = &self.addrs;
        let mut pending_pre: Option<u16> = None;
        let mut pending_stage: Option<u8> = None;
        for (bp, ram) in hits {
            let r = |s: crystal::Sym| ram.read(s.bank, s.addr);
            match bp {
                2 => {
                    // BattleCommand_Critical.Tally: crit stage in C.
                    pending_stage = Some((ram.regs[1] & 0xff) as u8);
                }
                0 => {
                    let observed = ram.read_u16_be(a.wCurDamage.bank, a.wCurDamage.addr);
                    let me = r(a.hBattleTurn) == 0;
                    let crit = r(a.wCriticalHit) != 0;
                    let move_id = if me { r(a.wCurPlayerMove) } else { r(a.wCurEnemyMove) };
                    if let Some(stage) = pending_stage.take() {
                        let e = out.crit.entry(stage).or_default();
                        e.0 += 1;
                        if crit {
                            e.1 += 1;
                        }
                    }
                    pending_pre = Some(observed);
                    out.damage.hits += 1;
                    if r(a.wAttackMissed) != 0 {
                        out.damage.missed += 1;
                        pending_pre = None;
                        continue;
                    }
                    if crystal::damage::is_supported(&self.data, move_id).is_err() {
                        out.damage.unsupported += 1;
                        continue;
                    }
                    let state = crystal::BattleState::read(&ram, a);
                    let (att, def) = if me { (&state.me, &state.foe) } else { (&state.foe, &state.me) };
                    let attack = Attack {
                        rom: &self.data,
                        ids: &self.ids,
                        attacker: att,
                        defender: def,
                        attacker_is_player: me,
                        field: crystal::damage::Field {
                            weather: state.weather_byte(),
                            johto_badges: state.johto_badges,
                            kanto_badges: state.kanto_badges,
                        },
                    };
                    let predicted = attack.pre_variation(move_id, crit).ok().flatten();
                    if predicted == Some(observed) {
                        out.damage.matched += 1;
                        continue;
                    }
                    out.damage.mismatched += 1;
                    if out.damage.mismatches.len() < mismatch_limit {
                        out.damage.mismatches.push(Mismatch {
                            run,
                            attacker_is_me: me,
                            move_name: self.data.move_name(move_id).to_string(),
                            crit,
                            game: observed as u32,
                            calculator: predicted.map(|p| p as u32),
                            detail: format!(
                                "attacker L{} stats {:?} stages {:?} item {}; defender stats {:?} stages {:?} screens {:02x}; weather {}",
                                att.mon.level,
                                att.mon.stats,
                                att.stat_levels,
                                self.data.item_name(att.mon.item),
                                def.mon.stats,
                                def.stat_levels,
                                def.screens,
                                state.weather_byte()
                            ),
                        });
                    }
                }
                1 => {
                    // End of the roll: the final damage for the pre-roll value seen at entry.
                    let Some(pre) = pending_pre.take() else { continue };
                    if pre < 2 {
                        continue;
                    }
                    let fin = ram.read_u16_be(a.wCurDamage.bank, a.wCurDamage.addr);
                    let rolls = Attack::rolls(pre);
                    if let Some(u) = calibrate::roll_position(&rolls, fin, run, out.roll_positions.len()) {
                        out.roll_positions.push(u);
                    }
                }
                _ => {}
            }
        }
    }
}
