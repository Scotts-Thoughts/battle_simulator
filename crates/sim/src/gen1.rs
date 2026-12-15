//! Generation 1: Pokémon Red, Blue and Yellow (the `gen1` crate) behind [`Backend`].

use crate::backend::*;
use crate::calibrate::{self, CritRow, DamageCheck, Mismatch, RngGate};
use crate::driver::{Driver, Outcome, RngMode};
use crate::edit::{MonConfig, patch_battle};
use crate::game::{GameKind, GamePaths, boot_rom_for};
use crate::gb_mon;
use crate::rng::Rng;
use anyhow::{Context, Result, bail};
use emu::{Breakpoint, Buttons, Emulator, Machine, Mem, RamCopy};
use gen1::damage::{Attack, KnownIds, effect};
use gen1::fixture::{FixtureBuilder, MonSpec};
use gen1::screen::{Screen as TileScreen, Tilemap};
use gen1::state::{BattleMon, PARTYMON_STRUCT_LENGTH, PartyMon, Side, status};
use gen1::{Addrs, RomData, Symbols};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::sync::Arc;
use strategy::ast::{Flag, Stat, StatusKind, WeatherKind, Who};

/// `wOptions` bits.
pub const BATTLE_STYLE_SET: u8 = 1 << 6;
pub const BATTLE_ANIMATION_OFF: u8 = 1 << 7;
/// `wd730` bit 6: print text without a delay per letter.
pub const NO_LETTER_DELAY: u8 = 1 << 6;

pub struct Gen1 {
    pub kind: GameKind,
    pub rom: Vec<u8>,
    pub paths: GamePaths,
    pub syms: Symbols,
    pub addrs: Addrs,
    pub data: RomData,
    pub ids: KnownIds,
    /// `hStatsDisabled` (the patch's game statistics; the turn counter is one of them).
    stats_disabled: Option<gen1::Sym>,
    /// `wMoveNum`: the move a level-up is trying to teach.
    move_num: Option<gen1::Sym>,
    dex: Dex,
}

fn gb(m: &dyn Machine) -> &Emulator {
    m.as_any().downcast_ref::<Emulator>().expect("a Game Boy machine")
}

fn gb_mut(m: &mut dyn Machine) -> &mut Emulator {
    m.as_any_mut().downcast_mut::<Emulator>().expect("a Game Boy machine")
}

fn status_kind(b: u8) -> StatusKind {
    crate::gen2::status_kind(crystal::state::Status::from_byte(b))
}

impl Gen1 {
    pub fn load(kind: GameKind, rom: &[u8], paths: &GamePaths) -> Result<Gen1> {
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
                    priority: crate::backend::gb_priority(1, &m.name),
                    sure_hit: crate::backend::gb_sure_hit(1, &m.name),
                    effect: m.effect as u16,
                    variable_power: false,
                })
                .collect(),
            species: data.species_names.clone(),
            items: data.items.clone(),
            types: data.type_names.clone(),
            trainer_classes: data.trainer_classes.clone(),
            abilities: Vec::new(),
        };
        let stats_disabled = syms.get("hStatsDisabled");
        let move_num = syms.get("wMoveNum");
        Ok(Gen1 { kind, rom: rom.to_vec(), paths: paths.clone(), syms, addrs, data, ids, stats_disabled, move_num, dex })
    }

    fn r(&self, m: &dyn Machine, s: gen1::Sym) -> u8 {
        gb(m).read(s.bank, s.addr)
    }

    /// The game's `Random_` routine (switchable ROM), for the "ideal" RNG mode.
    pub fn random_range(&self) -> emu::DivOverride {
        let r = self.addrs.Random_;
        emu::DivOverride { pc_start: r.addr, pc_end: self.addrs.Random_end.addr, bank: Some((r.bank, self.addrs.rom_bank_hram())) }
    }

    /// Parity mode: `Random` (home bank) ends `ldh a, [hRandomAdd] / pop bc / pop de / pop hl /
    /// ret`; the hook sits on that `ret`.
    pub fn random_override(&self, log: bool) -> Result<emu::RandomOverride> {
        let a = &self.addrs;
        let random = self.syms.require("Random")?;
        let want = [0xf0, (a.hRandomAdd.addr & 0xff) as u8, 0xc1, 0xd1, 0xe1, 0xc9];
        let at = random.rom_offset();
        let ret = (at..at + 0x20)
            .find(|&i| self.rom.get(i..i + 6) == Some(&want[..]))
            .map(|i| i + 5)
            .filter(|&i| i < 0x4000)
            .ok_or_else(|| anyhow::anyhow!("`Random` is not the expected code; parity mode cannot hook this ROM"))?;
        let hram = |s: gen1::Sym| s.addr as usize - 0xff80;
        Ok(emu::RandomOverride { ret: ret as u16, hram_add: hram(a.hRandomAdd), hram_sub: hram(a.hRandomSub), log })
    }

    /// Generation 1's `Random` returns `hRandomAdd`, and VBlank calls it every frame: that call
    /// (found as the `call Random` inside `VBlank`) is left alone, so the stream only moves on
    /// the battle's own calls, whatever the timing.
    pub fn random_options(&self) -> Result<emu::RandomOptions> {
        let random = self.syms.require("Random")?;
        let vblank = self.syms.require("VBlank")?;
        let [lo, hi] = random.addr.to_le_bytes();
        let start = vblank.rom_offset();
        // VBlank is about 0x70 bytes long in every build.
        let skip: Vec<u16> = (start..(start + 0x80).min(0x4000))
            .filter(|&i| self.rom.get(i..i + 3) == Some(&[0xcd, lo, hi][..]))
            .map(|i| (i + 3) as u16)
            .collect();
        if skip.is_empty() {
            bail!("VBlank does not call `Random` where expected; parity mode cannot hook this ROM");
        }
        Ok(emu::RandomOptions { returns_add: true, skip_callers: skip, roll_map: None })
    }

    fn stats5(s: [u16; 4]) -> [u16; 5] {
        [s[0], s[1], s[2], s[3], s[3]]
    }

    fn mon_info(&self, m: &PartyMon) -> MonInfo {
        MonInfo {
            species: m.species as u16,
            species_name: self.data.species_name(m.species).to_string(),
            level: m.level,
            item: 0,
            moves: m.moves.map(|x| x as u16),
            pp: m.pp.map(|p| p & 0x3f),
            hp: m.hp,
            max_hp: m.max_hp,
            stats: Self::stats5(m.stats),
        }
    }

    fn battle_mon_info(&self, m: &BattleMon) -> MonInfo {
        MonInfo {
            species: m.species as u16,
            species_name: self.data.species_name(m.species).to_string(),
            level: m.level,
            item: 0,
            moves: m.moves.map(|x| x as u16),
            pp: m.pp.map(|p| p & 0x3f),
            hp: m.hp,
            max_hp: m.max_hp,
            stats: Self::stats5(m.stats),
        }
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

    fn side_state(&self, s: &Side, other: &Side, is_me: bool) -> SideState {
        let st = |i: usize| s.stage(i);
        let mut out = SideState {
            species: s.mon.species as u16,
            level: s.mon.level,
            hp: s.mon.hp,
            max_hp: s.mon.max_hp,
            status: status_kind(s.mon.status),
            // Special is one stat: it answers for both Sp.Atk and Sp.Def.
            stages: [st(0), st(1), st(2), st(3), st(3), st(4), st(5)],
            moves: s.mon.moves.map(|m| m as u16),
            pp: s.mon.pp.map(|p| p & 0x3f),
            disabled_slot: if is_me { s.disabled_slot() } else { None },
            locked: [false; 4],
            last_move: s.used_move as u16,
            flags: 0,
            item: 0,
            limited_stats: Some([s.mon.stats[0], s.mon.stats[1], s.mon.stats[2], s.mon.stats[3], s.mon.stats[3]]),
        };
        let flags = [
            (Flag::Reflect, s.has(status::HAS_REFLECT_UP)),
            (Flag::LightScreen, s.has(status::HAS_LIGHT_SCREEN_UP)),
            (Flag::Confused, s.has(status::CONFUSED)),
            (Flag::Disabled, s.disabled_move & 0xf != 0),
            (Flag::Seeded, s.has(status::SEEDED)),
            (Flag::Substitute, s.has(status::HAS_SUBSTITUTE_UP)),
            (Flag::Toxic, s.has(status::BADLY_POISONED)),
            (Flag::Recharging, s.has(status::NEEDS_TO_RECHARGE)),
            (Flag::FocusEnergy, s.has(status::GETTING_PUMPED)),
            (Flag::Mist, s.has(status::PROTECTED_BY_MIST)),
            (Flag::Flinched, s.has(status::FLINCHED)),
            // Held in place by the other side's Wrap, Bind, Fire Spin or Clamp.
            (Flag::Trapped, other.has(status::USING_TRAPPING_MOVE)),
            (Flag::Bound, other.has(status::USING_TRAPPING_MOVE)),
            // The first turn of Solar Beam, Razor Wind, Skull Bash, Sky Attack, Fly or Dig.
            (Flag::Charging, s.has(status::CHARGING_UP)),
            (Flag::SemiInvulnerable, s.has(status::INVULNERABLE)),
        ];
        for (f, on) in flags {
            out.set(f, on);
        }
        out
    }

    fn at_main_loop(&self, emu: &Emulator) -> bool {
        let ml = self.addrs.MainInBattleLoop;
        let bank = emu.read(self.addrs.hLoadedROMBank.bank, self.addrs.hLoadedROMBank.addr);
        emu.registers().pc == ml.addr && bank == ml.bank
    }

    /// The battle as the strategy sees it, from any memory (the emulator's or a native battle's).
    pub fn state_of(&self, mem: &impl Mem) -> BattleState {
        let st = gen1::BattleState::read(mem, &self.addrs);
        BattleState {
            me: self.side_state(&st.me, &st.foe, true),
            foe: self.side_state(&st.foe, &st.me, false),
            weather: WeatherKind::None,
            weather_turns: 0,
            foe_slot: st.foe_slot,
            foe_party_hp: st.foe_party_hp.clone(),
            foe_party_species: st.foe_party_species.iter().map(|&s| s as u16).collect(),
            raw: Arc::new(st),
        }
    }

    /// Party members other than the one in battle with HP left.
    pub fn others_alive(&self, mem: &impl Mem) -> bool {
        let a = &self.addrs;
        let count = mem.read(a.wPartyCount.bank, a.wPartyCount.addr).min(6);
        let active = mem.read(a.wPlayerMonNumber.bank, a.wPlayerMonNumber.addr);
        (0..count).filter(|&i| i != active).any(|i| {
            let at = a.wPartyMon1.offset(i as u16 * PARTYMON_STRUCT_LENGTH + 1);
            mem.read_u16_be(at.bank, at.addr) > 0
        })
    }

    fn fixture_builder<'e>(&'e self, emu: &'e mut Emulator) -> FixtureBuilder<'e> {
        FixtureBuilder { emu, addrs: &self.addrs, rom: &self.data, verbose: std::env::var_os("BATTLESIM_VERBOSE").is_some() }
    }

    fn default_emulator(&self) -> Result<Emulator> {
        let boot = boot_rom_for(MachineKind::Cgb, &self.paths)?;
        Ok(Emulator::with_model(&self.rom, &boot, emu::Model::Cgb0))
    }

    /// The party slot the battle sends out first: the first Pokémon with HP left.
    fn lead_slot(&self, emu: &Emulator) -> Option<u16> {
        let a = &self.addrs;
        let count = emu.read(a.wPartyCount.bank, a.wPartyCount.addr).min(6) as u16;
        (0..count).find(|&i| {
            let at = a.wPartyMon1.offset(i * PARTYMON_STRUCT_LENGTH + 1);
            emu.read_bytes(at.bank, at.addr, 2) != [0, 0]
        })
    }
}

impl Backend for Gen1 {
    fn generation(&self) -> u8 {
        1
    }

    fn dex(&self) -> &Dex {
        &self.dex
    }

    fn machine_kind_for_state(&self, state: &[u8]) -> Result<MachineKind> {
        let model = emu::state_model(state)?;
        MachineKind::from_gb_model(model).ok_or_else(|| anyhow::anyhow!("the save state is for {model:?}, which Super Shuckie never uses"))
    }

    fn new_machine(&self, kind: MachineKind) -> Result<Box<dyn Machine>> {
        let Some(model) = kind.gb_model() else { bail!("{} runs on a Game Boy", self.kind.title()) };
        let boot = boot_rom_for(kind, &self.paths)?;
        let mut emu = Emulator::with_model(&self.rom, &boot, model);
        emu.set_rom_bank_hram(self.addrs.rom_bank_hram());
        if self.addrs.wStatsBattleTurns.is_none() {
            // The cartridges keep no turn counter: count, on the host, the place in the turn loop
            // where the stp builds count a turn, without touching the game.
            let t = self.addrs.TurnCounted;
            emu.set_pc_counter(Some(Breakpoint { bank: t.bank, addr: t.addr }), self.addrs.rom_bank_hram());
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
        let o = (o & 0x30) | 0x01 | BATTLE_STYLE_SET | BATTLE_ANIMATION_OFF;
        emu.write(a.wOptions.bank, a.wOptions.addr, &[o]);
        let d = emu.read(a.wd730.bank, a.wd730.addr);
        emu.write(a.wd730.bank, a.wd730.addr, &[d | NO_LETTER_DELAY]);
    }

    fn in_battle(&self, m: &dyn Machine) -> bool {
        self.r(m, self.addrs.wIsInBattle) != 0
    }

    fn at_menu(&self, m: &dyn Machine) -> bool {
        !matches!(Tilemap::read(gb(m), &self.addrs).screen(), TileScreen::Other)
    }

    fn reach_first_turn(&self, m: &mut dyn Machine) -> Result<()> {
        // Advance through the intro (B only answers text) until the battle loop first runs. In
        // Generation 1 the enemy picks its move after the player, so nothing random happens before.
        let emu = gb_mut(m);
        let mut f = 0u64;
        loop {
            if f > 4000 {
                bail!("the battle started but turn 1 never began (is this a trainer battle?)");
            }
            emu.set_buttons(if f % 12 < 6 { Buttons::B } else { Buttons::NONE });
            if emu.run_until(1, |e| self.at_main_loop(e)) {
                break;
            }
            f += 1;
        }
        emu.set_buttons(Buttons::NONE);
        // The turn counter is one of the patch's game statistics, which a tool can switch off.
        if let Some(s) = self.stats_disabled {
            emu.write(s.bank, s.addr, &[0]);
        }
        Ok(())
    }

    fn check_battle(&self, m: &dyn Machine) -> Result<()> {
        let a = &self.addrs;
        if self.r(m, a.wIsInBattle) != 2 {
            bail!("this is a wild battle; the simulator handles trainer battles");
        }
        if self.r(m, a.wLinkState) != 0 {
            bail!("link battles are not supported");
        }
        if self.r(m, a.wBattleType) != 0 {
            bail!("this is not a normal battle (old man tutorial or Safari Zone)");
        }
        Ok(())
    }

    fn battle_info(&self, m: &dyn Machine) -> BattleInfo {
        let a = &self.addrs;
        let emu = gb(m);
        let r = |s: gen1::Sym| emu.read(s.bank, s.addr);
        let count = r(a.wEnemyPartyCount).min(6);
        let foe_party = (0..count as u16)
            .map(|i| self.mon_info(&PartyMon::read(emu, a.wEnemyMon1.offset(i * PARTYMON_STRUCT_LENGTH))))
            .collect();
        let me = BattleMon::read(emu, a.wBattleMon);
        let class = r(a.wTrainerClass);
        let name = crystal::charmap::decode_name(&emu.read_bytes(a.wTrainerName.bank, a.wTrainerName.addr, 13));
        BattleInfo {
            game: self.kind.title().into(),
            trainer_class: class as u16,
            trainer_id: r(a.wTrainerNo) as u16,
            class_name: self.data.trainer_class_name(class).to_string(),
            trainer_name: if name.is_empty() { self.data.trainer_class_name(class).to_string() } else { name },
            // EnemySendOut takes the next Pokémon in the party, whoever the player has out.
            foe_order: (0..count).collect(),
            foe_order_fixed: count as usize,
            foe_party,
            me: self.battle_mon_info(&me),
            my_nickname: crystal::charmap::decode_name(&emu.read_bytes(a.wBattleMonNick.bank, a.wBattleMonNick.addr, 11)),
            my_party_size: r(a.wPartyCount),
            badges: format!("{}", r(a.wObtainedBadges).count_ones()),
            badge_boosts: Some(crate::edit::BadgeBoosts::Gen1 { badges: r(a.wObtainedBadges) }),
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
            RngMode::Authentic => {}
            RngMode::Ideal => emu.set_div_override(Some(self.random_range())),
            RngMode::Parity => {
                emu.set_random_options(self.random_options()?);
                emu.set_random_override(Some(self.random_override(false)?));
            }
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
                emu.write(a.hRandomAdd.bank, a.hRandomAdd.addr, &[rng.byte()]);
                emu.write(a.hRandomSub.bank, a.hRandomSub.addr, &[rng.byte()]);
                // Generation 1 computes the damage roll (rejection-sampled from `Random`, which
                // returns hRandomAdd) right before the accuracy roll, so the accuracy roll depends
                // strongly on the divider's phase: 97% of 70% moves hit at one phase. In real
                // play the phase at the start of a battle is anywhere in its 4096-frame cycle, so
                // pick it uniformly too (keeping its low four bits, which are fixed at this point
                // of the frame). See docs/verification.md.
                let phase = (rng.next_u64() >> 48) as u16 & 0xfff0;
                if let Some(d) = emu.div_counter() {
                    emu.set_div_counter((d & 0x000f) | phase);
                }
            }
            RngMode::Ideal | RngMode::Parity => emu.seed_div_override(rng.next_u64()),
        }
    }

    fn turn_counting(&self) -> TurnCounting {
        TurnCounting::AfterChoice
    }

    fn frame(&self, m: &dyn Machine) -> FrameInfo {
        let a = &self.addrs;
        let v = gb(m).view();
        let r = |s: gen1::Sym| v.read(s.bank, s.addr);
        let by_me = r(a.hWhoseTurn) == 0;
        let my_hp = v.read_u16_be(a.wBattleMon.bank, a.wBattleMon.addr + 1);
        let foes_left = gen1::state::foes_left(&v, a).0;
        // Both fainted: the game's verdict is whether anyone else in the party can still fight.
        let ended = (my_hp == 0 && foes_left == 0).then(|| if self.others_alive(&v) { Outcome::Win } else { Outcome::Loss });
        FrameInfo {
            turn_counter: match a.wStatsBattleTurns {
                Some(t) => u16::from_be_bytes([r(t), r(t.offset(1))]) as u32,
                None => gb(m).pc_count() as u32,
            },
            my_slot: 0,
            my_hp,
            foe_hp: v.read_u16_be(a.wEnemyMon.bank, a.wEnemyMon.addr + 1),
            foe_slot: r(a.wEnemyMonPartyPos),
            attack: AttackInfo {
                by_me,
                move_id: if by_me { r(a.wPlayerMoveNum) } else { r(a.wEnemyMoveNum) } as u16,
                damage: v.read_u16_be(a.wDamage.bank, a.wDamage.addr),
                crit: r(a.wCriticalHitOrOHKO) == 1,
            },
            ended,
            foes_left,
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
        let item = v.read(a.wCurrentMenuItem.bank, a.wCurrentMenuItem.addr);
        let top_x = v.read(a.wTopMenuItemX.bank, a.wTopMenuItemX.addr);
        let agrees = match &screen {
            TileScreen::BattleMenu { cursor: Some(c) } => top_x == if c % 2 == 0 { 9 } else { 15 } && item == c / 2,
            TileScreen::MoveMenu { cursor: Some(c) } => item == c + 1,
            TileScreen::MimicMenu { cursor: Some(c) } => item == c + 1 && v.read(a.wTopMenuItemY.bank, a.wTopMenuItemY.addr) == 7,
            TileScreen::ForgetMenu { cursor: Some(c) } => item == *c && top_x == 5 && v.read(a.wTopMenuItemY.bank, a.wTopMenuItemY.addr) == 8,
            _ => true,
        };
        let learning = self.move_num.map_or(0, |s| v.read(s.bank, s.addr) as u16);
        let screen = match screen {
            TileScreen::BattleMenu { cursor } => Screen::BattleMenu { cursor },
            TileScreen::MoveMenu { cursor } => Screen::MoveMenu { cursor },
            TileScreen::MimicMenu { cursor } => Screen::CopyMenu { cursor },
            // A level-up's new move with every slot full: "Delete an older move to make room for
            // X?", and after a no, "Abandon learning X?". The strategy's `learn` rules answer.
            TileScreen::YesNo { text, yes_selected } if learning != 0 && text.to_ascii_lowercase().contains("abandon") => {
                Screen::LearnAsk { stop: true, yes_selected, learning }
            }
            TileScreen::YesNo { text, yes_selected } if learning != 0 && text.to_ascii_lowercase().contains("room") => {
                Screen::LearnAsk { stop: false, yes_selected, learning }
            }
            // Decline everything else (and, without `wMoveNum`, every new move: "Abandon learning X?" yes).
            TileScreen::YesNo { text, yes_selected } => {
                let want_yes = text.to_ascii_lowercase().contains("abandon learning");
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
        // The AI chooses after the player, right before the turn counter goes up.
        if at != ChoicePoint::Counter {
            return None;
        }
        let a = &self.addrs;
        let emu = gb(m);
        let mv = emu.read(a.wEnemySelectedMove.bank, a.wEnemySelectedMove.addr);
        let foe = BattleMon::read(emu, a.wEnemyMon);
        foe.moves.contains(&mv).then_some(mv as u16)
    }

    fn raised_stat(&self, move_id: u16) -> Option<Stat> {
        let effect = self.data.moves.get(move_id as usize)?.effect;
        Some(match effect {
            0x0a | 0x32 => Stat::Atk,
            0x0b | 0x33 => Stat::Def,
            0x0c | 0x34 => Stat::Spe,
            0x0d | 0x35 => Stat::Spa,
            0x0e | 0x36 => Stat::Acc,
            0x0f | 0x37 => Stat::Eva,
            _ => return None,
        })
    }

    fn lowered_stat(&self, move_id: u16) -> Option<Stat> {
        // Down 1, down 2, and down as a side effect of an attack.
        Some(match self.data.moves.get(move_id as usize)?.effect {
            0x12 | 0x3a | 0x44 => Stat::Atk,
            0x13 | 0x3b | 0x45 => Stat::Def,
            0x14 | 0x3c | 0x46 => Stat::Spe,
            0x15 | 0x3d | 0x47 => Stat::Spa, // Special
            0x16 | 0x3e => Stat::Acc,
            0x17 | 0x3f => Stat::Eva,
            _ => return None,
        })
    }

    fn damage_supported(&self, move_id: u16) -> Result<(), String> {
        let id = u8::try_from(move_id).map_err(|_| format!("unknown move id {move_id}"))?;
        gen1::damage::is_supported(&self.data, &self.ids, id).map_err(|e| e.to_string())
    }

    fn damage(&self, state: &BattleState, attacker: Who, move_id: u16, crit: bool) -> DamageRange {
        let Some(st) = state.raw.downcast_ref::<gen1::BattleState>() else { return DamageRange::NONE };
        let Ok(id) = u8::try_from(move_id) else { return DamageRange::NONE };
        let attack = Attack::new(&self.data, &self.ids, st, attacker == Who::Me);
        match attack.range(id, crit) {
            Ok(r) => DamageRange { min: r.min, max: r.max, hits: r.hits, ohko: r.ohko, rolls: r.rolls, same_roll_each_hit: true },
            Err(_) => DamageRange::NONE,
        }
    }

    /// `MainInBattleLoop` (after Quick Attack and Counter): the battle structs' Speed, which
    /// already has the stat stage and paralysis applied.
    fn speed_order(&self, state: &BattleState) -> std::cmp::Ordering {
        let Some(st) = state.raw.downcast_ref::<gen1::BattleState>() else { return std::cmp::Ordering::Equal };
        st.me.mon.stats[2].cmp(&st.foe.mon.stats[2])
    }

    fn calibrate(&self, driver: &Driver, runs: u64, threads: usize) -> Result<Calibration> {
        let bps = self.breakpoints()?;
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads.max(1)).build()?;
        let chunks: Vec<Vec<u64>> =
            (0..runs).collect::<Vec<_>>().chunks(((runs as usize) / threads.max(1)).max(1)).map(|c| c.to_vec()).collect();
        let bank_hram = self.addrs.rom_bank_hram();
        let results: Vec<(Collected, Vec<crate::driver::RunRecord>)> = pool.install(|| {
            chunks
                .par_iter()
                .map(|chunk| {
                    let mut machine = driver.emulator();
                    gb_mut(machine.as_mut()).set_breakpoints(bps.clone(), bank_hram);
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
        // Crit chances depend on the attacker's base Speed: one row per threshold (out of 256).
        let crit_rows = crit.into_iter().map(|(b, (t, n))| CritRow::new(b, b as f64 / 256.0, t, n)).collect();
        Ok(Calibration { damage, gate: RngGate::from_positions(crit_rows, &positions, 10), records })
    }

    fn replay_format(&self, kind: MachineKind) -> ReplayFormat {
        let console = match kind {
            MachineKind::Dmg => 1,
            MachineKind::Sgb2 => 2,
            _ => 3,
        };
        ReplayFormat { console, core: emu::CORE_VERSION, input_bytes: 1 }
    }

    fn new_game(&self, kind: MachineKind) -> Result<Vec<u8>> {
        let Some(model) = kind.gb_model() else { bail!("{} runs on a Game Boy", self.kind.title()) };
        let boot = boot_rom_for(kind, &self.paths)?;
        let mut emu = Emulator::with_model(&self.rom, &boot, model);
        self.fixture_builder(&mut emu).new_game(40_000)?;
        Ok(emu.save_state())
    }

    fn continue_save(&self, sav: &[u8]) -> Result<Vec<u8>> {
        let mut emu = self.default_emulator()?;
        emu.load_sram(sav);
        self.fixture_builder(&mut emu).continue_game(20_000)?;
        Ok(emu.save_state())
    }

    fn battery(&self, m: &dyn Machine) -> Vec<u8> {
        gb(m).sram()
    }

    fn continue_timed(&self, kind: MachineKind, sav: &[u8]) -> Result<(Vec<u8>, u64)> {
        let Some(model) = kind.gb_model() else { bail!("{} runs on a Game Boy", self.kind.title()) };
        let mut emu = Emulator::with_model(&self.rom, &boot_rom_for(kind, &self.paths)?, model);
        emu.load_sram(sav);
        self.fixture_builder(&mut emu).continue_game(20_000)?;
        Ok((emu.save_state(), emu.frames().saturating_sub(gen1::fixture::CONTINUE_QUIET_FRAMES)))
    }

    fn fixture(&self, base: &[u8], spec: &FixtureSpec) -> Result<Vec<u8>> {
        let model = emu::state_model(base)?;
        let kind = MachineKind::from_gb_model(model).unwrap_or(MachineKind::Cgb);
        let boot = boot_rom_for(kind, &self.paths)?;
        let mut emu = Emulator::with_model(&self.rom, &boot, model);
        emu.load_state(base)?;
        let mut fb = self.fixture_builder(&mut emu);
        if !spec.mons.is_empty() {
            let specs = spec.mons.iter().map(|m| MonSpec::parse(m, &self.data)).collect::<Result<Vec<_>>>()?;
            fb.set_party(&specs)?;
        }
        if let Some((badges, _)) = spec.badge_sets() {
            fb.set_badges(badges);
        }
        if let Some(t) = &spec.trainer {
            let found = self.data.find_trainers(t);
            match found.as_slice() {
                [one] => fb.queue_trainer_battle(one.class, one.id),
                [] => bail!("no trainer `{t}` (use a class name like BROCK, or CLASS:ID)"),
                many => bail!(
                    "`{t}` is ambiguous: {}; use CLASS:ID",
                    many.iter()
                        .map(|x| format!(
                            "{}:{} ({})",
                            x.class,
                            x.id,
                            x.party.iter().map(|(l, s)| format!("{} L{l}", self.data.species_name(*s))).collect::<Vec<_>>().join(", ")
                        ))
                        .collect::<Vec<_>>()
                        .join("; ")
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
                    self.data.trainer_class_name(t.class).to_string(),
                    t.party.iter().map(|(l, s)| format!("{} L{l}", self.data.species_name(*s))).collect::<Vec<_>>().join(", "),
                )
            })
            .collect()
    }

    fn battle_trainer(&self, m: &dyn Machine) -> Option<u16> {
        // wCurOpponent holds the trainer class + 200 from before the battle starts.
        let a = &self.addrs;
        let (opp, no) = (self.r(m, a.wCurOpponent), self.r(m, a.wTrainerNo));
        (self.r(m, a.wIsInBattle) == 2 && opp >= 200 && no != 0).then(|| ((opp - 200) as u16) << 8 | no as u16)
    }

    fn lead_config(&self, m: &dyn Machine) -> Option<MonConfig> {
        let emu = gb(m);
        let at = self.addrs.wPartyMon1.offset(self.lead_slot(emu)? * PARTYMON_STRUCT_LENGTH);
        Some(gb_mon::read_party(&emu.read_bytes(at.bank, at.addr, gb_mon::GEN1.party_len), &gb_mon::GEN1))
    }

    fn calc_stats(&self, cfg: &MonConfig) -> [u16; 6] {
        let Some(base) = self.data.base_of(cfg.species as u8) else { return cfg.stats };
        let s = |k: usize, iv: usize| gen1::fixture::calc_stat(base.stats[k], cfg.ivs[iv], cfg.evs[iv], cfg.level, k == 0);
        [s(0, 0), s(1, 1), s(2, 2), s(3, 3), s(4, 4), s(4, 4)]
    }

    fn exp_at_level(&self, species: u16, _form: u8, level: u8) -> Option<u32> {
        let base = self.data.base_of(u8::try_from(species).ok()?)?;
        Some(self.data.exp_at_level(base.growth_rate, level))
    }

    fn learnset(&self, species: u16, _form: u8) -> Vec<(u8, u16)> {
        self.data.learnsets.get(species as usize).map(|l| l.iter().map(|&(lv, m)| (lv, m as u16)).collect()).unwrap_or_default()
    }

    fn can_forget_moves(&self) -> bool {
        self.move_num.is_some()
    }

    fn write_lead_config(&self, m: &mut dyn Machine, cfg: &MonConfig) -> Result<()> {
        let range = self.exp_range(cfg.species, cfg.form, cfg.level);
        let emu = gb_mut(m);
        let Some(slot) = self.lead_slot(emu) else { bail!("the party has no Pokémon able to fight") };
        let at = self.addrs.wPartyMon1.offset(slot * PARTYMON_STRUCT_LENGTH);
        let mut b = emu.read_bytes(at.bank, at.addr, PARTYMON_STRUCT_LENGTH as usize);
        let old = gb_mon::read_party(&b, &gb_mon::GEN1);
        let exp = crate::edit::exp_to_write(cfg, old.level, old.exp.unwrap_or(0), range);
        gb_mon::write_party(&mut b, &gb_mon::GEN1, cfg, exp);
        emu.write(at.bank, at.addr, &b);
        Ok(())
    }

    fn write_lead_species(&self, m: &mut dyn Machine, species: u16) -> Result<()> {
        let Ok(id) = u8::try_from(species) else { bail!("no species {species} in this game") };
        let Some(base) = self.data.base_of(id) else { bail!("no species {species} in this game") };
        let a = self.addrs.clone();
        let emu = gb_mut(m);
        let Some(slot) = self.lead_slot(emu) else { bail!("the party has no Pokémon able to fight") };
        let at = a.wPartyMon1.offset(slot * PARTYMON_STRUCT_LENGTH);
        let mut b = emu.read_bytes(at.bank, at.addr, PARTYMON_STRUCT_LENGTH as usize);
        let level = b[gb_mon::GEN1.level];
        // The species, its types and catch rate (the box struct keeps them), and the least
        // experience the level takes for its growth rate.
        b[0] = id;
        b[5] = base.types[0];
        b[6] = base.types[1];
        b[7] = base.catch_rate;
        let exp = self.data.exp_at_level(base.growth_rate, level);
        b[gb_mon::GEN1.exp..gb_mon::GEN1.exp + 3].copy_from_slice(&exp.to_be_bytes()[1..]);
        emu.write(at.bank, at.addr, &b);
        let list = a.wPartySpecies.offset(slot);
        emu.write(list.bank, list.addr, &[id]);
        let mut nick = crystal::charmap::encode(self.data.species_name(id));
        nick.resize(gen1::state::NAME_LENGTH as usize, 0x50);
        let nk = a.wPartyMonNicks.offset(slot * gen1::state::NAME_LENGTH);
        emu.write(nk.bank, nk.addr, &nick);
        Ok(())
    }

    fn party(&self, m: &dyn Machine) -> Vec<PartyMember> {
        let a = &self.addrs;
        let emu = gb(m);
        let count = emu.read(a.wPartyCount.bank, a.wPartyCount.addr).min(6) as u16;
        (0..count)
            .map(|i| {
                let at = a.wPartyMon1.offset(i * PARTYMON_STRUCT_LENGTH);
                let c = gb_mon::read_party(&emu.read_bytes(at.bank, at.addr, gb_mon::GEN1.party_len), &gb_mon::GEN1);
                let egg = false;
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
            let at = a.wPartyMon1.offset(s as u16 * PARTYMON_STRUCT_LENGTH + gb_mon::GEN1.hp as u16);
            emu.write(at.bank, at.addr, &[0, 0]);
        }
        Ok(())
    }

    fn species_list(&self) -> Vec<(u16, String)> {
        (1..=255u8).filter(|&i| self.data.base_of(i).is_some()).map(|i| (i as u16, self.data.species_name(i).to_string())).collect()
    }

    fn patch_battle_lead(&self, m: &mut dyn Machine, cfg: &MonConfig, original: &MonConfig) -> Result<bool> {
        let a = &self.addrs;
        let emu = gb_mut(m);
        let l = &gb_mon::GEN1;
        let mut b = emu.read_bytes(a.wBattleMon.bank, a.wBattleMon.addr, l.battle_len);
        if b[0] as u16 != cfg.species {
            return Ok(false);
        }
        let Some(lead) = patch_battle(original, cfg, &gb_mon::read_battle(&b, l)) else { return Ok(false) };
        gb_mon::write_battle(&mut b, l, &lead);
        emu.write(a.wBattleMon.bank, a.wBattleMon.addr, &b);
        // The stats before badge boosts and status, which stat changes start from.
        let unmodified = [("wPlayerMonUnmodifiedMaxHP", cfg.stats[0]), ("wPlayerMonUnmodifiedAttack", cfg.stats[1]), ("wPlayerMonUnmodifiedDefense", cfg.stats[2]), ("wPlayerMonUnmodifiedSpeed", cfg.stats[3]), ("wPlayerMonUnmodifiedSpecial", cfg.stats[4])];
        for (name, v) in unmodified {
            if let Some(s) = self.syms.get(name) {
                emu.write(s.bank, s.addr, &v.to_be_bytes());
            }
        }
        Ok(true)
    }
}

/// What the breakpoints gathered over a chunk of runs.
#[derive(Default)]
struct Collected {
    damage: DamageCheck,
    /// Crit threshold (out of 256) -> (trials, crits).
    crit: BTreeMap<u8, (u64, u64)>,
    roll_positions: Vec<f64>,
}

impl Gen1 {
    /// - **Damage calculator vs the game.** A breakpoint at the entry of `RandomizeDamage` copies
    ///   RAM when `wDamage` holds the whole formula except the random roll; the calculator, fed
    ///   the same RAM, must produce exactly that value.
    /// - **RNG.** Critical hits against `CriticalHitTest`'s own threshold (computed from RAM at its
    ///   entry), and where in the 217-255 range the rolls land.
    fn breakpoints(&self) -> Result<Vec<Breakpoint>> {
        let rd = self.addrs.RandomizeDamage;
        let crit = self.addrs.CriticalHitTest;
        let next = self.addrs.ExecuteEnemyMove;
        let ret = next.offset(0xffff); // RandomizeDamage's final `ret`
        if ret.bank != rd.bank || self.rom[ret.rom_offset()] != 0xc9 {
            bail!("expected `ret` at the end of RandomizeDamage");
        }
        Ok(vec![
            Breakpoint { bank: rd.bank, addr: rd.addr },
            Breakpoint { bank: ret.bank, addr: ret.addr },
            Breakpoint { bank: crit.bank, addr: crit.addr },
        ])
    }

    fn process(&self, run: u64, hits: Vec<(usize, RamCopy)>, out: &mut Collected, mismatch_limit: usize) {
        let a = &self.addrs;
        let mut pending_pre: Option<u16> = None;
        let mut pending_threshold: Option<u8> = None;
        for (bp, ram) in hits {
            let r = |s: gen1::Sym| ram.read(s.bank, s.addr);
            let me = r(a.hWhoseTurn) == 0;
            let move_id = if me { r(a.wPlayerMoveNum) } else { r(a.wEnemyMoveNum) };
            match bp {
                2 => {
                    let state = gen1::BattleState::read(&ram, a);
                    pending_threshold = Attack::new(&self.data, &self.ids, &state, me).crit_threshold(move_id);
                }
                0 => {
                    let observed = ram.read_u16_be(a.wDamage.bank, a.wDamage.addr);
                    let crit = r(a.wCriticalHitOrOHKO) == 1;
                    if let Some(b) = pending_threshold.take() {
                        let e = out.crit.entry(b).or_default();
                        e.0 += 1;
                        if crit {
                            e.1 += 1;
                        }
                    }
                    pending_pre = Some(observed);
                    out.damage.hits += 1;
                    let eff = self.data.moves.get(move_id as usize).map(|m| m.effect).unwrap_or(0);
                    if eff == effect::OHKO || gen1::damage::is_supported(&self.data, &self.ids, move_id).is_err() {
                        out.damage.unsupported += 1;
                        pending_pre = None;
                        continue;
                    }
                    let mut state = gen1::BattleState::read(&ram, a);
                    if !me {
                        // EnemyCalcMoveDamage swaps the two levels around CalculateDamage
                        // (SwapPlayerAndEnemyLevels) and only swaps them back afterwards.
                        std::mem::swap(&mut state.me.mon.level, &mut state.foe.mon.level);
                    }
                    let attack = Attack::new(&self.data, &self.ids, &state, me);
                    let predicted = attack.pre_roll(move_id, crit).ok().flatten();
                    if predicted == Some(observed) {
                        out.damage.matched += 1;
                        continue;
                    }
                    out.damage.mismatched += 1;
                    if out.damage.mismatches.len() < mismatch_limit {
                        let (att, def) = if me { (&state.me, &state.foe) } else { (&state.foe, &state.me) };
                        out.damage.mismatches.push(Mismatch {
                            run,
                            attacker_is_me: me,
                            move_name: self.data.move_name(move_id).to_string(),
                            crit,
                            game: observed as u32,
                            calculator: predicted.map(|p| p as u32),
                            detail: format!(
                                "attacker {} L{} stats {:?} mods {:?} types {:?} crit stats {:?}; defender {} stats {:?} mods {:?} types {:?} status {:02x?} crit stats {:?}",
                                self.data.species_name(att.mon.species),
                                att.mon.level,
                                att.mon.stats,
                                att.stat_mods,
                                att.mon.types,
                                attack.attacker_crit_stats,
                                self.data.species_name(def.mon.species),
                                def.mon.stats,
                                def.stat_mods,
                                def.mon.types,
                                def.status,
                                attack.defender_crit_stats,
                            ),
                        });
                    }
                }
                1 => {
                    let Some(pre) = pending_pre.take() else { continue };
                    if pre < 2 {
                        continue;
                    }
                    let fin = ram.read_u16_be(a.wDamage.bank, a.wDamage.addr);
                    if let Some(u) = calibrate::roll_position(&Attack::rolls(pre), fin, run, out.roll_positions.len()) {
                        out.roll_positions.push(u);
                    }
                }
                _ => {}
            }
        }
    }
}
