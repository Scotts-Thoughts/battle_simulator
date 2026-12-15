//! Generation 4: Pokémon Platinum and HeartGold/SoulSilver (the `gen4` crate) behind [`Backend`],
//! on melonDS.
//!
//! The battle's random numbers come from its own LCG at `BattleSystem+0x2448`, which moves only on
//! battle logic, never with time: seeding it (and Quick Claw's turn-1 rolls) at the snapshot is the
//! whole of the authentic mode, and the ideal mode reseeds it before every frame. Menus are
//! answered on the touch screen, whose buttons sit at fixed places.

use crate::backend::*;
use crate::calibrate::{self, CritRow, DamageCheck, Mismatch, RngGate};
use crate::driver::{Driver, Outcome, RngMode, RunProgress, RunRecord};
use crate::edit::{BattleLead, MonConfig, patch_battle};
use crate::game::{GameKind, GamePaths};
use crate::rng::Rng;
use anyhow::{Context, Result, bail};
use emu::nds::{Nds, NdsMem};
use emu::{Buttons, Machine};
use gen4::addrs::*;
use gen4::damage::{Attack, Context as DmgContext, divide};
use gen4::fixture::{FixtureBuilder, MonSpec};
use gen4::mon::{MON_SIZE, Mon, MonEdit};
use gen4::state::{BattleMon, BattlePtrs, Snapshot, badges, battle_party, battle_ptrs, battle_setup, player_party, save_body, save_layout};
use gen4::{Addrs, RomData, Syms, Version};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use strategy::ast::{Flag, Stat, StatusKind, WeatherKind, Who};

/// `MON_CONDITION_*`.
mod condition {
    pub const SLEEP: u32 = 0x7;
    pub const POISON: u32 = 1 << 3;
    pub const BURN: u32 = 1 << 4;
    pub const FREEZE: u32 = 1 << 5;
    pub const PARALYSIS: u32 = 1 << 6;
    pub const TOXIC: u32 = 1 << 7;
}

/// `VOLATILE_CONDITION_*`.
mod volatile {
    pub const CONFUSION: u32 = 0x7;
    pub const FLINCH: u32 = 1 << 3;
    pub const MOVE_LOCKED: u32 = 1 << 12;
    pub const BIND: u32 = 0x7 << 13;
    pub const ATTRACT: u32 = 0xF << 16;
    pub const FOCUS_ENERGY: u32 = 1 << 20;
    pub const RECHARGING: u32 = 1 << 22;
    pub const SUBSTITUTE: u32 = 1 << 24;
    pub const MEAN_LOOK: u32 = 1 << 26;
    pub const NIGHTMARE: u32 = 1 << 27;
    pub const CURSE: u32 = 1 << 28;
    pub const FORESIGHT: u32 = 1 << 29;
    pub const TORMENT: u32 = 1 << 31;
}

/// `MOVE_EFFECT_*` (`moveEffectsMask`).
mod move_effect {
    pub const LEECH_SEED: u32 = 1 << 2;
    pub const INGRAIN: u32 = 1 << 10;
    pub const AQUA_RING: u32 = 1 << 24;
    pub const PERISH_SONG: u32 = 1 << 5;
    pub const IMPRISON: u32 = 1 << 13;
    /// Fly (and Bounce), Dig, Dive and Shadow Force.
    pub const SEMI_INVULNERABLE: u32 = (1 << 6) | (1 << 7) | (1 << 18) | (1 << 29);
}

/// `SIDE_CONDITION_*`.
mod side {
    pub const REFLECT: u32 = 1 << 0;
    pub const LIGHT_SCREEN: u32 = 1 << 1;
    pub const SPIKES: u32 = 1 << 2;
    pub const SAFEGUARD: u32 = 1 << 3;
    pub const MIST: u32 = 1 << 6;
    pub const STEALTH_ROCK: u32 = 1 << 7;
    pub const TAILWIND: u32 = 0x3 << 8;
    pub const TOXIC_SPIKES: u32 = 1 << 10;
    pub const LUCKY_CHANT: u32 = 0x7 << 12;
}

/// `FIELD_CONDITION_*`: weather (temporary and permanent bits) and Gravity's counter.
mod field {
    pub const RAIN: u32 = 0x3;
    /// The bits of weather that never runs out (abilities, the overworld's).
    pub const PERMANENT: u32 = 0x2 | 0x8 | 0x20 | 0x80;
    pub const SANDSTORM: u32 = 0xC;
    pub const SUNNY: u32 = 0x30;
    pub const HAIL: u32 = 0xC0;
    pub const GRAVITY: u32 = 0x7 << 12;
    pub const FOG: u32 = 1 << 15;
    pub const TRICK_ROOM: u32 = 0x7 << 16;
}

/// Where the touch screen's battle buttons are (BattleSubscreen's rectangles).
mod touch {
    /// FIGHT fills the top of the action menu.
    pub const FIGHT: (u8, u8) = (128, 84);
    /// The four moves: two rows, split down the middle.
    pub const MOVES: [(u8, u8); 4] = [(64, 52), (192, 52), (64, 116), (192, 116)];
}

/// `BattleSubscreen` / `BattleInput`: the menu on the touch screen.
mod sub {
    pub const TRANSITION_TASK: u32 = 0x0C;
    pub const MENU: u32 = 0x68B;
    pub const SLIDING: u32 = 0x68E;
    pub const CURSOR: u32 = 0x6DC;
}

/// Offsets in `MoveEffectsData` (`BattleMon+0x88`).
mod effects {
    pub const TURNS: usize = 0x00;
    pub const TURNS2: usize = 0x04;
    pub const DISABLED_MOVE: usize = 0x20;
    pub const ENCORED_MOVE: usize = 0x24;
    pub const CHOICE_LOCKED_MOVE: usize = 0x30;
}

/// Moves and hold effects the game's move restrictions name.
#[derive(Clone, Debug, Default)]
struct Known {
    gravity_moves: Vec<u16>,
    heal_block_moves: Vec<u16>,
    choice_effects: Vec<u8>,
}

pub struct Gen4 {
    pub kind: GameKind,
    pub rom: Vec<u8>,
    pub paths: GamePaths,
    pub syms: Syms,
    pub addrs: Addrs,
    pub data: RomData,
    dex: Dex,
    known: Known,
    pool: CorePool,
}

/// Idle melonDS cores, kept for reuse. melonDS gives each core one of four static slices of JIT
/// code memory (even with the JIT off) and any further core a 32 MB `VirtualAlloc`, which it then
/// fails to free on Windows (`ARMJIT_Global::FreeCodeMem` passes a size and `MEM_RELEASE |
/// MEM_DECOMMIT` to `VirtualFree`, which refuses both): every core destroyed while more than four
/// exist leaks 32 MB, about 640 MB per 24-thread run. So cores are not destroyed while the game is
/// loaded: they come back here and the next machine reuses one (a reused core plays a battle
/// exactly like a fresh one, and a state load replaces everything, the cartridge's save memory
/// included). At most as many cores exist as were ever in use at once.
type CorePool = Arc<Mutex<Vec<Nds>>>;

/// A core from the pool, returned to it when dropped. It downcasts as the [`Nds`] it holds.
struct PooledNds {
    nds: Option<Nds>,
    pool: CorePool,
    /// The core's frame count when it was handed out: `frames()` counts from there.
    base: u64,
}

impl PooledNds {
    fn new(nds: Nds, pool: &CorePool) -> PooledNds {
        let base = nds.frames();
        PooledNds { nds: Some(nds), pool: pool.clone(), base }
    }

    fn get(&self) -> &Nds {
        self.nds.as_ref().expect("a pooled core")
    }

    fn get_mut(&mut self) -> &mut Nds {
        self.nds.as_mut().expect("a pooled core")
    }
}

impl Machine for PooledNds {
    fn run_frame(&mut self, buttons: Buttons) {
        self.get_mut().run_frame(buttons)
    }

    fn frames(&self) -> u64 {
        self.get().frames() - self.base
    }

    fn save_state(&self) -> Vec<u8> {
        self.get().save_state()
    }

    fn restore(&mut self, state: &[u8]) {
        self.get_mut().restore(state)
    }

    fn set_rendering(&mut self, on: bool) {
        self.get_mut().set_rendering(on)
    }

    fn frame_pixels(&self) -> &[u32] {
        self.get().frame_pixels()
    }

    fn frame_dimensions(&self) -> (u16, u16) {
        Machine::frame_dimensions(self.get())
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self.get()
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self.get_mut()
    }
}

impl Drop for PooledNds {
    fn drop(&mut self) {
        if let Some(mut n) = self.nds.take() {
            n.set_rendering(false);
            self.pool.lock().unwrap_or_else(|e| e.into_inner()).push(n);
        }
    }
}

/// The trainer of the trainer battle running, from the setup data, there from the battle's first
/// frame: the battle's own structures (and your Pokémon's battle data) come later, so a state
/// made here is from before them.
fn battle_trainer_in(n: &impl NdsMem, a: &Addrs) -> Option<u16> {
    let dto = battle_setup(n, a)?;
    let t = n.read_u32(dto + SETUP_BATTLE_TYPE);
    let id = n.read_u32(dto + SETUP_TRAINER_IDS + 4);
    (t & BATTLE_TYPE_TRAINER != 0 && t < 0x800 && id != 0 && id <= u16::MAX as u32).then_some(id as u16)
}

fn nds(m: &dyn Machine) -> &Nds {
    m.as_any().downcast_ref::<Nds>().expect("a Nintendo DS machine")
}

fn nds_mut(m: &mut dyn Machine) -> &mut Nds {
    m.as_any_mut().downcast_mut::<Nds>().expect("a Nintendo DS machine")
}

pub fn status_kind(status: u32) -> StatusKind {
    if status & condition::SLEEP != 0 {
        StatusKind::Slp
    } else if status & (condition::POISON | condition::TOXIC) != 0 {
        StatusKind::Psn
    } else if status & condition::BURN != 0 {
        StatusKind::Brn
    } else if status & condition::FREEZE != 0 {
        StatusKind::Frz
    } else if status & condition::PARALYSIS != 0 {
        StatusKind::Par
    } else {
        StatusKind::None
    }
}

fn le16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// The battle as the strategy and the damage calculator read it.
pub type Gen4State = Snapshot;

impl Gen4 {
    pub fn load(kind: GameKind, rom: &[u8], paths: &GamePaths) -> Result<Gen4> {
        let syms = Syms::load(&paths.sym)?;
        let data = RomData::load(rom, &syms).context("reading the ROM's tables")?;
        let version = data.version.expect("a Generation 4 ROM");
        let addrs = Addrs::resolve(&syms, version).with_context(|| format!("{} is missing a symbol the simulator needs", paths.sym.display()))?;
        let dex = Dex {
            moves: data
                .moves
                .iter()
                .map(|m| MoveInfo {
                    id: m.id,
                    name: m.name.clone(),
                    power: m.power,
                    kind: m.kind,
                    // Accuracy 0 never misses by accuracy.
                    accuracy: if m.accuracy == 0 { 100 } else { m.accuracy },
                    pp: m.pp,
                    priority: m.priority,
                    sure_hit: m.accuracy == 0,
                    effect: m.effect,
                    variable_power: m.power == 1,
                })
                .collect(),
            species: data.species_names.clone(),
            items: data.items.iter().map(|i| i.name.clone()).collect(),
            types: data.type_names.clone(),
            trainer_classes: data.trainer_classes.clone(),
            abilities: data.ability_names.clone(),
        };
        let ids = |names: &[&str]| names.iter().filter_map(|n| data.find_move(n).map(|m| m.id)).collect::<Vec<u16>>();
        let known = Known {
            gravity_moves: ids(&["FLY", "BOUNCE", "JUMP KICK", "HI JUMP KICK", "SPLASH", "MAGNET RISE"]),
            heal_block_moves: ids(&[
                "RECOVER",
                "SOFTBOILED",
                "REST",
                "MILK DRINK",
                "MORNING SUN",
                "SYNTHESIS",
                "MOONLIGHT",
                "SWALLOW",
                "HEAL ORDER",
                "SLACK OFF",
                "ROOST",
                "LUNAR DANCE",
                "HEALING WISH",
                "WISH",
            ]),
            choice_effects: ["CHOICE BAND", "CHOICE SCARF", "CHOICE SPECS"].iter().filter_map(|n| data.find_item(n).map(|i| i.hold_effect)).collect(),
        };
        if version == Version::Platinum && kind != GameKind::Platinum || version.hgss() && kind == GameKind::Platinum {
            bail!("the ROM's game code does not match {}", kind.title());
        }
        Ok(Gen4 { kind, rom: rom.to_vec(), paths: paths.clone(), syms, addrs, data, dex, known, pool: Arc::default() })
    }

    /// A core from the pool (else a new one) as a machine; see [`CorePool`].
    fn pooled(&self) -> Result<PooledNds> {
        let idle = self.pool.lock().unwrap_or_else(|e| e.into_inner()).pop();
        let nds = match idle {
            Some(n) => n,
            None => Nds::new(&self.rom, &[])?,
        };
        Ok(PooledNds::new(nds, &self.pool))
    }

    fn ptrs(&self, mem: &impl NdsMem) -> Option<BattlePtrs> {
        battle_ptrs(mem, &self.addrs).filter(|p| p.ctx != 0)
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
            hp: m.hp.clamp(0, u16::MAX as i32) as u16,
            max_hp: m.max_hp.min(u16::MAX as u32) as u16,
            stats: m.stats,
        }
    }

    /// The command state of each battler's controller, and the controller's command.
    fn command(&self, mem: &impl NdsMem, ctx: u32) -> (u32, [u8; 4]) {
        (mem.read_u32(ctx + CTX_COMMAND), std::array::from_fn(|i| mem.read_u8(ctx + CTX_COMMAND_STATE + i as u32)))
    }

    /// The battle is at the top of turn 1, before the enemy AI picks its move: the controller is
    /// about to start command selection, or has started it with nobody past their first state.
    fn at_snapshot_point(&self, mem: &impl NdsMem) -> bool {
        let Some(p) = self.ptrs(mem) else { return false };
        let (cmd, states) = self.command(mem, p.ctx);
        mem.read_u32(p.ctx + CTX_TOTAL_TURNS) == 0
            && (cmd == CONTROL_INIT_COMMAND_SELECTION || (cmd == CONTROL_COMMAND_SELECTION_INPUT && states.iter().all(|&s| s == 0)))
    }

    fn read_state(&self, mem: &impl NdsMem) -> Option<Gen4State> {
        self.ptrs(mem).map(|p| Snapshot::read(mem, p))
    }

    /// `BattleSystem_CheckInvalidMoves` for one battler, apart from empty slots, PP and Disable
    /// (reported separately): the slots the game will not let it pick.
    fn locked_slots(&self, st: &Gen4State, b: usize) -> [bool; 4] {
        let m = &st.mons[b];
        let other = &st.mons[1 - b];
        let e = &m.effects;
        let (w0, w1) = (le32(e, effects::TURNS), le32(e, effects::TURNS2));
        let taunted = (w0 >> 8) & 7 != 0;
        let heal_blocked = (w1 >> 16) & 7 != 0;
        let gravity = st.field & field::GRAVITY != 0;
        let encored = le16(e, effects::ENCORED_MOVE);
        let choice = le16(e, effects::CHOICE_LOCKED_MOVE);
        let (effect, _) = self.data.hold_effect(m.item);
        let choice_item = effect != 0 && self.known.choice_effects.contains(&effect);
        let imprisoned = |mv: u16| other.effects_mask & move_effect::IMPRISON != 0 && other.moves.contains(&mv);
        std::array::from_fn(|i| {
            let mv = m.moves[i];
            if mv == 0 {
                return false;
            }
            let power = self.data.moves.get(mv as usize).map(|d| d.power).unwrap_or(0);
            (m.status_volatile & volatile::TORMENT != 0 && mv == st.prev_moves[b])
                || (taunted && power == 0)
                || imprisoned(mv)
                || (gravity && self.known.gravity_moves.contains(&mv))
                || (heal_blocked && self.known.heal_block_moves.contains(&mv))
                || (encored != 0 && encored != mv)
                || (choice_item && choice != 0 && m.moves.contains(&choice) && choice != mv)
        })
    }

    fn side_state(&self, st: &Gen4State, b: usize) -> SideState {
        let m = &st.mons[b];
        let disabled = le16(&m.effects, effects::DISABLED_MOVE);
        let side = st.sides[b];
        let mut out = SideState {
            species: m.species,
            level: m.level,
            hp: m.hp.clamp(0, u16::MAX as i32) as u16,
            max_hp: m.max_hp.min(u16::MAX as u32) as u16,
            status: status_kind(m.status),
            stages: std::array::from_fn(|i| m.stat_stages[i + 1] - 6),
            moves: m.moves,
            pp: m.pp,
            disabled_slot: (disabled != 0).then(|| m.moves.iter().position(|&x| x == disabled)).flatten(),
            locked: self.locked_slots(st, b),
            last_move: st.prev_moves[b],
            flags: 0,
            item: m.item,
            limited_stats: None,
        };
        let v = m.status_volatile;
        for (f, on) in [
            (Flag::Reflect, side & side::REFLECT != 0),
            (Flag::LightScreen, side & side::LIGHT_SCREEN != 0),
            (Flag::Safeguard, side & side::SAFEGUARD != 0),
            (Flag::Spikes, side & side::SPIKES != 0),
            (Flag::Mist, side & side::MIST != 0),
            (Flag::Confused, v & volatile::CONFUSION != 0),
            (Flag::Attracted, v & volatile::ATTRACT != 0),
            (Flag::Cursed, v & volatile::CURSE != 0),
            (Flag::Encored, le16(&m.effects, effects::ENCORED_MOVE) != 0),
            (Flag::Disabled, disabled != 0),
            (Flag::Seeded, m.effects_mask & move_effect::LEECH_SEED != 0),
            (Flag::Substitute, v & volatile::SUBSTITUTE != 0),
            (Flag::Toxic, m.status & condition::TOXIC != 0),
            (Flag::Nightmare, v & volatile::NIGHTMARE != 0),
            (Flag::PerishSong, m.effects_mask & move_effect::PERISH_SONG != 0),
            (Flag::Identified, v & volatile::FORESIGHT != 0),
            (Flag::Recharging, v & volatile::RECHARGING != 0),
            (Flag::FocusEnergy, v & volatile::FOCUS_ENERGY != 0),
            (Flag::Flinched, v & volatile::FLINCH != 0),
            (Flag::Protected, st.protecting[b]),
            (Flag::StealthRock, side & side::STEALTH_ROCK != 0),
            (Flag::ToxicSpikes, side & side::TOXIC_SPIKES != 0),
            (Flag::Tailwind, side & side::TAILWIND != 0),
            (Flag::LuckyChant, side & side::LUCKY_CHANT != 0),
            (Flag::Gravity, st.field & field::GRAVITY != 0),
            (Flag::TrickRoom, st.field & field::TRICK_ROOM != 0),
            (Flag::HealBlock, (m.effects_word(1) >> 16) & 7 != 0),
            (Flag::Embargo, (m.effects_word(1) >> 19) & 7 != 0),
            (Flag::MagnetRise, (m.effects_word(1) >> 13) & 7 != 0),
            (Flag::AquaRing, m.effects_mask & move_effect::AQUA_RING != 0),
            (Flag::Ingrain, m.effects_mask & move_effect::INGRAIN != 0),
            (Flag::Taunted, (m.effects_word(0) >> 8) & 7 != 0),
            (Flag::Trapped, v & (volatile::BIND | volatile::MEAN_LOOK) != 0),
            // Held by the other side's Wrap, Bind, Fire Spin, Clamp, Whirlpool, Sand Tomb or Magma Storm.
            (Flag::Bound, v & volatile::BIND != 0),
            // Locked into the second turn of a two-turn move.
            (Flag::Charging, v & volatile::MOVE_LOCKED != 0 && TWO_TURN_MOVES.contains(&(st.locked_moves[b] as u16))),
            (Flag::SemiInvulnerable, m.effects_mask & move_effect::SEMI_INVULNERABLE != 0),
        ] {
            out.set(f, on);
        }
        out
    }

    /// Calibration, frame by frame: when a battler loses HP to the other side's attack, the
    /// calculator, given the battle as it stood the frame before and the power, type and
    /// multipliers the game used, must produce the damage the game did as one of its 16 rolls.
    /// It must also work out the same power and type itself (for moves whose values do not depend
    /// on luck or on what happened earlier in the turn). Critical hits are counted per crit stage.
    fn check_hits(&self, run: u64, before: &Snapshot, now: &Snapshot, out: &mut Collected, mismatch_limit: usize) {
        let e = &self.data.effects;
        for b in 0..2 {
            let (pb, nb) = (&before.mons[b], &now.mons[b]);
            if nb.personality != pb.personality || nb.hp >= pb.hp || pb.hp <= 0 {
                continue;
            }
            let attacker = 1 - b;
            if now.attacker as usize != attacker {
                continue;
            }
            let move_id = now.move_cur;
            let Some(mv) = self.data.moves.get(move_id as usize) else { continue };
            if mv.class == gen4::rom::CLASS_STATUS {
                continue;
            }
            let drop = pb.hp - nb.hp;
            let game = now.damage.unsigned_abs() as i32;
            // Only the move's own damage (a resist berry may have halved it), not what an Endure,
            // a Focus Sash or a Substitute made of it.
            if game == 0 || (drop != game.min(pb.hp) && drop != divide(game, 2).min(pb.hp)) {
                continue;
            }
            out.damage.hits += 1;
            if Attack::unsupported(&self.data, move_id).is_some() || mv.effect == e.ohko {
                out.damage.unsupported += 1;
                continue;
            }
            let attack = Attack::new(&self.data, before, attacker);
            let ctx = DmgContext { power: now.move_power, kind: now.move_type, power_mul: if now.power_mul == 0 { 10 } else { now.power_mul } };
            let crit_mul = now.critical_mul.max(1);
            let me = attacker == 0;
            let push = |out: &mut Collected, calc: Option<i32>, what: String| {
                out.damage.mismatched += 1;
                if out.damage.mismatches.len() < mismatch_limit {
                    out.damage.mismatches.push(Mismatch {
                        run,
                        attacker_is_me: me,
                        move_name: mv.name.clone(),
                        crit: crit_mul > 1,
                        game: game as u32,
                        calculator: calc.map(|c| c.max(0) as u32),
                        detail: format!("{what}; {}", self.describe(before, attacker)),
                    });
                }
            };
            let fixed = [e.dragon_rage, e.sonicboom, e.level_damage, e.super_fang, e.endeavor, e.psywave].contains(&mv.effect);
            if fixed {
                match attack.range(move_id, false) {
                    Ok(r) if r.min <= game && game <= r.max => out.damage.matched += 1,
                    Ok(r) => push(out, Some(r.max), format!("fixed damage {}..{}", r.min, r.max)),
                    Err(_) => out.damage.unsupported += 1,
                }
                continue;
            }
            let finals = if mv.effect == e.spit_up {
                attack.chart(move_id, ctx, attack.pre_roll(move_id, ctx, crit_mul)).map(|v| vec![v])
            } else {
                attack.finals(move_id, ctx, crit_mul).map(|f| f.to_vec())
            };
            match finals {
                Some(f) if f.contains(&game) => {
                    out.damage.matched += 1;
                    if mv.effect != e.spit_up {
                        let values: Vec<u16> = f.iter().map(|&v| v.clamp(0, u16::MAX as i32) as u16).collect();
                        if let Some(u) = calibrate::roll_position(&values, game as u16, run, out.roll_positions.len()) {
                            out.roll_positions.push(u);
                        }
                        if let Some(stage) = attack.crit_stage(move_id) {
                            let c = out.crit.entry(stage as u8).or_default();
                            c.0 += 1;
                            c.1 += (crit_mul > 1) as u64;
                        }
                    }
                }
                Some(f) => {
                    push(out, Some(f[15]), format!("rolls {}..{} with the game's context {ctx:?} x{crit_mul}", f[0], f[15]));
                    continue;
                }
                None => {
                    push(out, None, format!("the calculator: no effect (context {ctx:?})"));
                    continue;
                }
            }
            // The calculator's own reading of the power and type (state after the script's counters
            // moved for Rollout and Fury Cutter, and after PP for Trump Card: not comparable).
            if [e.rollout, e.fury_cutter, e.trump_card].contains(&mv.effect) {
                continue;
            }
            if let Some(derived) = attack.derived_context(move_id) {
                let power = |p: u16| if p == 0 { mv.power as u16 } else { p };
                let kind = |k: u8| if k == 0 { mv.kind } else { k & 0x3F };
                if power(derived.power) * derived.power_mul / 10 != power(ctx.power) * ctx.power_mul / 10 || kind(derived.kind) != kind(ctx.kind) {
                    out.damage.matched -= 1;
                    push(out, None, format!("the calculator's context {derived:?} vs the game's {ctx:?}"));
                }
            }
        }
    }

    fn describe(&self, st: &Snapshot, attacker: usize) -> String {
        let mon = |m: &BattleMon| {
            format!(
                "{} L{} stats {:?} stages {:?} types {:?} ability {} item {} status {:#x} volatile {:#x} effects {:#x}",
                self.data.species_name(m.species),
                m.level,
                m.stats,
                m.stat_stages,
                m.types,
                self.data.ability_name(m.ability),
                self.data.item_name(m.item),
                m.status,
                m.status_volatile,
                m.effects_mask
            )
        };
        format!(
            "attacker {}; defender {}; sides {:x?} field {:#x}",
            mon(&st.mons[attacker]),
            mon(&st.mons[1 - attacker]),
            st.sides,
            st.field
        )
    }

    /// `BattleSystem_TypeMatchupMultiplier`: 40, times every chart row of `attacking` against the
    /// defender's types, in table order (the Ghost immunities included).
    fn matchup_score(&self, attacking: u8, defender: [u8; 2]) -> u32 {
        let mut mul = 40u32;
        for r in &self.data.matchups {
            if r.attacker != attacking {
                continue;
            }
            if r.defender == defender[0] {
                mul = mul * r.tenths as u32 / 10;
            }
            if r.defender == defender[1] && defender[0] != defender[1] {
                mul = mul * r.tenths as u32 / 10;
            }
        }
        mul
    }

    /// A party Pokémon's move type as `Move_CalcVariableType` reads it (Hidden Power from its IVs).
    fn party_move_type(&self, m: &Mon, mv: u16) -> u8 {
        let data = self.data.moves.get(mv as usize);
        if data.map(|d| d.effect) == Some(self.data.effects.hidden_power) {
            let ivs = m.ivs.iter().enumerate().fold(0u32, |acc, (k, &v)| acc | (v as u32) << (5 * k));
            return gen4::damage::hidden_power(ivs).1;
        }
        data.map(|d| d.kind).unwrap_or(0)
    }

    /// `BattleSystem_CalcEffectiveness`, as the post-knockout AI asks it: whether the move's type
    /// flags super effective on `defender` (status moves count; a later super effective row can
    /// re-flag a move an earlier row made ineffective, as in the game).
    fn ai_super_effective(&self, kind: u8, attacker_ability: u8, defender: &BattleMon, field: u32) -> bool {
        let k = &self.data.known;
        let gravity = field & (0x7 << 12) != 0;
        let (he, _) = self.data.hold_effect(defender.item);
        let iron_ball = he != 0 && he == k.hold("IRON BALL");
        let mold = attacker_ability == k.ability("MOLD BREAKER");
        if !mold && defender.ability == k.ability("LEVITATE") && kind == 4 && !gravity && !iron_ball {
            return false;
        }
        let (mut se, mut nve) = (false, false);
        let flying = 2;
        for r in &self.data.matchups {
            if r.attacker == 0xFE {
                if attacker_ability == k.ability("SCRAPPY") {
                    break;
                }
                continue;
            }
            if r.attacker != kind {
                continue;
            }
            let overridden = (iron_ball || gravity) && r.defender == flying && r.tenths == 0;
            for hit in [r.defender == defender.types[0], r.defender == defender.types[1] && defender.types[0] != defender.types[1]] {
                if !hit || overridden {
                    continue;
                }
                match r.tenths {
                    0 => {
                        se = false;
                        nve = false;
                    }
                    5 => {
                        if se {
                            se = false;
                        } else {
                            nve = true;
                        }
                    }
                    20 => {
                        if nve {
                            nve = false;
                        } else {
                            se = true;
                        }
                    }
                    _ => {}
                }
            }
        }
        se
    }

    /// The player's parties in RAM, the one the battle uses first: the battle's own copy and the
    /// setup data's (in a battle), then the save's.
    fn player_parties(&self, mem: &impl NdsMem) -> Vec<u32> {
        let a = &self.addrs;
        let mut out = Vec::new();
        if let Some(p) = battle_ptrs(mem, a) {
            out.push(mem.read_u32(p.bs + BS_PARTIES));
        }
        if let Some(dto) = battle_setup(mem, a) {
            out.push(mem.read_u32(dto + SETUP_PARTIES));
        }
        if let Some(body) = save_body(mem, a) {
            out.push(body + save_layout(a.version).party);
        }
        out.retain(|&p| mem.is_ram(p));
        out.dedup();
        out
    }

    /// The first Pokémon of a party able to fight (HP left, not an egg): its slot and data.
    fn lead_of(&self, mem: &impl NdsMem, party: u32) -> Option<(u32, Mon)> {
        let n = mem.read_u32(party + PARTY_COUNT).min(6);
        (0..n).map(|i| (i, Mon::read(&mem.read_bytes(party + PARTY_MONS + i * MON_SIZE as u32, MON_SIZE), self.addrs.mon_codec))).find(|(_, m)| m.species != 0 && m.hp != 0 && !m.is_egg)
    }

    fn trainer_party_text(&self, t: &gen4::rom::TrainerData) -> String {
        t.party.iter().map(|m| format!("{} L{}", self.data.species_name(m.species), m.level)).collect::<Vec<_>>().join(", ")
    }

    /// The battle as the strategy sees it, from memory `n` with the battle at `ptrs` (the native
    /// engine serves its own memory through [`NdsMem`]).
    pub fn state_at(&self, n: &impl NdsMem, ptrs: Option<BattlePtrs>) -> BattleState {
        let st = ptrs.map(|p| Snapshot::read(n, p)).unwrap_or_default();
        let w = st.field;
        let weather = if w & field::RAIN != 0 {
            WeatherKind::Rain
        } else if w & field::SUNNY != 0 {
            WeatherKind::Sun
        } else if w & field::SANDSTORM != 0 {
            WeatherKind::Sand
        } else if w & field::HAIL != 0 {
            WeatherKind::Hail
        } else if w & field::FOG != 0 {
            WeatherKind::Fog
        } else {
            WeatherKind::None
        };
        let weather_turns = match weather {
            WeatherKind::None => 0,
            WeatherKind::Fog => WEATHER_FOREVER,
            _ if w & field::PERMANENT != 0 => WEATHER_FOREVER,
            _ => st.weather_turns.min(WEATHER_FOREVER as u32 - 1) as u8,
        };
        let (hp, species) = match ptrs {
            Some(p) => {
                let party = battle_party(n, &self.addrs, p.bs, 1);
                // The battler's live HP for its own slot (not while a switch is half done).
                let hp = party
                    .iter()
                    .enumerate()
                    .map(|(i, m)| {
                        if i == st.foe_slot as usize && m.personality == st.mons[1].personality {
                            st.mons[1].hp.clamp(0, u16::MAX as i32) as u16
                        } else {
                            m.hp
                        }
                    })
                    .collect();
                (hp, party.iter().map(|m| m.species).collect())
            }
            None => (vec![], vec![]),
        };
        BattleState {
            me: self.side_state(&st, 0),
            foe: self.side_state(&st, 1),
            weather,
            weather_turns,
            foe_slot: st.foe_slot,
            foe_party_hp: hp,
            foe_party_species: species,
            raw: Arc::new(st),
        }
    }

    fn fixture_builder<'e>(&'e self, nds: &'e mut Nds) -> FixtureBuilder<'e> {
        FixtureBuilder {
            nds,
            addrs: &self.addrs,
            rom: &self.data,
            syms: &self.syms,
            verbose: std::env::var_os("BATTLESIM_VERBOSE").is_some(),
        }
    }
}

impl Backend for Gen4 {
    fn generation(&self) -> u8 {
        4
    }

    fn dex(&self) -> &Dex {
        &self.dex
    }

    fn machine_kind_for_state(&self, state: &[u8]) -> Result<MachineKind> {
        if emu::nds::state_info(state).is_none() {
            bail!("not a Nintendo DS save state (or one from an incompatible melonDS version)");
        }
        Ok(MachineKind::Nds)
    }

    fn new_machine(&self, kind: MachineKind) -> Result<Box<dyn Machine>> {
        if kind != MachineKind::Nds {
            bail!("{} runs on a Nintendo DS", self.kind.title());
        }
        Ok(Box::new(self.pooled()?))
    }

    fn load_state(&self, m: &mut dyn Machine, state: &[u8]) -> Result<()> {
        nds_mut(m).load_state(state)
    }

    fn apply_speed_flags(&self, m: &mut dyn Machine) {
        // Text FAST (2), battle style SET (bit 6), battle scene OFF (bit 7), in the save's options
        // and, mid-battle, in the copy the battle reads.
        let a = &self.addrs;
        let n = nds_mut(m);
        let set = |o: u16| (o & !0xCF) | 2 | (1 << 6) | (1 << 7);
        if let Some(body) = gen4::state::save_body(n, a) {
            let at = body + gen4::state::save_layout(a.version).options;
            let o = n.read_u16(at);
            n.write_u16(at, set(o));
        }
        if let Some(p) = battle_ptrs(n, a) {
            let opt = n.read_u32(p.bs + BS_OPTIONS);
            if n.is_ram(opt) {
                let o = n.read_u16(opt);
                n.write_u16(opt, set(o));
            }
        }
    }

    fn in_battle(&self, m: &dyn Machine) -> bool {
        battle_ptrs(nds(m), &self.addrs).is_some()
    }

    fn battle_trainer(&self, m: &dyn Machine) -> Option<u16> {
        battle_trainer_in(nds(m), &self.addrs)
    }

    fn battle_in_state(&self, state: &[u8]) -> Option<(Option<u16>, bool)> {
        // Only a state of this cartridge, as loading one checks.
        if emu::nds::state_info(state)?.code.as_bytes() != self.rom.get(0x0C..0x10)? {
            return None;
        }
        let ram = emu::nds::NdsRamRef(emu::nds::main_ram_of(state)?);
        Some((battle_trainer_in(&ram, &self.addrs), battle_ptrs(&ram, &self.addrs).is_some()))
    }

    fn at_menu(&self, m: &dyn Machine) -> bool {
        let n = nds(m);
        let Some(p) = self.ptrs(n) else { return false };
        let (cmd, states) = self.command(n, p.ctx);
        cmd == CONTROL_COMMAND_SELECTION_INPUT && states[0] != 0
    }

    fn reach_first_turn(&self, m: &mut dyn Machine) -> Result<()> {
        // Let the intro play (its text advances by itself) until command selection is about to
        // begin: the enemy AI picks its move only after that, so nothing random is decided yet.
        let mut f = 0u64;
        while !self.at_snapshot_point(nds(m)) {
            if f > 12_000 {
                bail!("the battle started but turn 1 never began (is this a trainer battle?)");
            }
            m.run_frame(Buttons::NONE);
            f += 1;
        }
        Ok(())
    }

    fn turn_base(&self, m: &dyn Machine) -> u32 {
        let n = nds(m);
        self.ptrs(n).map(|p| n.read_u32(p.ctx + CTX_TOTAL_TURNS)).unwrap_or(0)
    }

    fn check_battle(&self, m: &dyn Machine) -> Result<()> {
        let n = nds(m);
        let Some(p) = battle_ptrs(n, &self.addrs) else { bail!("not in a battle") };
        let t = n.read_u32(p.bs + BS_BATTLE_TYPE);
        if t & BATTLE_TYPE_LINK != 0 {
            bail!("link battles are not supported");
        }
        if t & BATTLE_TYPE_TRAINER == 0 {
            bail!("this is a wild battle; the simulator handles trainer battles");
        }
        if t & (BATTLE_TYPE_DOUBLES | BATTLE_TYPE_2VS2 | BATTLE_TYPE_TAG) != 0 {
            bail!("double and tag battles are not supported");
        }
        let special = BATTLE_TYPE_SAFARI | BATTLE_TYPE_FRONTIER | BATTLE_TYPE_ROAMER | BATTLE_TYPE_PAL_PARK | BATTLE_TYPE_CATCH_TUTORIAL;
        if t & special != 0 {
            bail!("this is a special battle (battle type {t:#x}); the simulator handles ordinary trainer battles");
        }
        Ok(())
    }

    fn battle_info(&self, m: &dyn Machine) -> BattleInfo {
        let n = nds(m);
        let a = &self.addrs;
        let p = battle_ptrs(n, a).expect("in a battle");
        let id = n.read_u16(p.bs + BS_TRAINER_IDS + 2);
        let trainer = self.data.trainers.get(id as usize);
        let class = n.read_u8(p.bs + BS_TRAINERS + TRAINER_SIZE + 1);
        let party = battle_party(n, a, p.bs, 1);
        let me = BattleMon::read(n, p.ctx, 0);
        let (b1, b2) = badges(n, a);
        let field = n.read_u32(p.ctx + CTX_FIELD_CONDITIONS_MASK);
        let (foe_order, foe_order_fixed) = crate::order::gen4(
            party.len(),
            |i| {
                let t = self.data.species_info(party[i].species, party[i].form).map(|s| s.types).unwrap_or_default();
                (self.matchup_score(t[0], me.types) as u8).wrapping_add(self.matchup_score(t[1], me.types) as u8)
            },
            |i| party[i].moves.iter().any(|&mv| mv != 0 && self.ai_super_effective(self.party_move_type(&party[i], mv), party[i].ability, &me, field)),
        );
        BattleInfo {
            game: self.kind.title().into(),
            trainer_class: class as u16,
            trainer_id: id,
            class_name: self.data.trainer_class_name(class).to_string(),
            trainer_name: trainer.map(|t| t.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| self.data.trainer_class_name(class).to_string()),
            foe_order,
            foe_order_fixed,
            foe_party: party.iter().map(|m| self.mon_info(m)).collect(),
            my_nickname: me.nickname.clone(),
            me: self.battle_mon_info(&me),
            my_party_size: battle_party(n, a, p.bs, 0).len() as u8,
            badges: if a.version.hgss() {
                format!("{} Johto, {} Kanto", b1.count_ones(), b2.count_ones())
            } else {
                format!("{}", b1.count_ones())
            },
            badge_boosts: None,
        }
    }

    fn lead(&self, m: &dyn Machine) -> (MonInfo, u8) {
        let party = player_party(nds(m), &self.addrs);
        let lead = party.first().map(|m| self.mon_info(m)).unwrap_or(MonInfo {
            species: 0,
            species_name: "???".into(),
            level: 0,
            item: 0,
            moves: [0; 4],
            pp: [0; 4],
            hp: 0,
            max_hp: 0,
            stats: [0; 5],
        });
        (lead, party.len() as u8)
    }

    fn configure(&self, _m: &mut dyn Machine, _rng: RngMode, turbo: bool) -> Result<()> {
        if turbo {
            // Instant battle text hangs battles (an instant printer returns ID 8, one past the
            // printer table, and the battle waits for that ID to go idle); see PLAN-gen4.md.
            bail!("turbo mode is not available for Generation 4");
        }
        Ok(())
    }

    fn turbo_supported(&self) -> bool {
        false
    }

    fn default_max_delay(&self) -> u16 {
        0
    }

    fn waits_for_verdict(&self) -> bool {
        true
    }

    /// The game gives its verdict on a lost battle once the player's picture has slid off and the
    /// "fainted" message has shown: until then, the picture counts as on screen.
    fn my_pic_shown(&self, m: &dyn Machine) -> bool {
        self.frame(m).ended.is_none()
    }

    fn seed(&self, m: &mut dyn Machine, rng: &mut Rng, _mode: RngMode) {
        let n = nds_mut(m);
        let Some(p) = self.ptrs(n) else { return };
        n.write_u32(p.bs + BS_RNG, (rng.next_u64() >> 32) as u32);
        // Quick Claw's rolls for turn 1, drawn when the battle set its counters up.
        for b in 0..4 {
            n.write_u16(p.ctx + CTX_SPEED_RAND + b * 2, (rng.next_u64() >> 48) as u16);
        }
    }

    fn before_frame(&self, m: &mut dyn Machine, rng: &mut Rng, mode: RngMode) {
        if mode != RngMode::Ideal {
            return;
        }
        // Every frame starts from a fresh, independent seed.
        let n = nds_mut(m);
        if let Some(p) = battle_ptrs(n, &self.addrs) {
            n.write_u32(p.bs + BS_RNG, (rng.next_u64() >> 32) as u32);
        }
    }

    fn turn_counting(&self) -> TurnCounting {
        TurnCounting::BeforeChoice
    }

    fn frame(&self, m: &dyn Machine) -> FrameInfo {
        let n = nds(m);
        let a = &self.addrs;
        let Some(p) = self.ptrs(n) else {
            return FrameInfo {
                turn_counter: 0,
                my_slot: 0,
                my_hp: 0,
                foe_hp: 0,
                foe_slot: 0,
                attack: AttackInfo { by_me: false, move_id: 0, damage: 0, crit: false },
                ended: None,
                foes_left: 0,
            };
        };
        let hp = |b: u32| (n.read_u32(p.ctx + CTX_BATTLE_MONS + b * BATTLE_MON_SIZE + 0x4C) as i32).clamp(0, u16::MAX as i32) as u16;
        let foe_slot = n.read_u8(p.ctx + CTX_SELECTED_PARTY_SLOT + 1);
        let party = battle_party(n, a, p.bs, 1);
        // During a switch the slot changes a frame before the battler does: use the battler's
        // live HP only while it is the Pokémon in that slot.
        let foe_pid = n.read_u32(p.ctx + CTX_BATTLE_MONS + BATTLE_MON_SIZE + 0x68);
        let foe_hp = match party.get(foe_slot as usize) {
            Some(m) if m.personality != foe_pid => m.hp,
            _ => hp(1),
        };
        let foes_left = party.iter().enumerate().filter(|(i, m)| if *i == foe_slot as usize { foe_hp > 0 } else { m.hp > 0 }).count() as u8;
        let damage = n.read_u32(p.ctx + CTX_DAMAGE) as i32;
        let ended = match n.read_u8(p.bs + BS_RESULT_MASK) {
            0 => None,
            RESULT_WIN => Some(Outcome::Win),
            RESULT_DRAW => Some(Outcome::Draw),
            _ => Some(Outcome::Loss),
        };
        FrameInfo {
            // The game counts finished turns; during turn n it holds n - 1.
            turn_counter: n.read_u32(p.ctx + CTX_TOTAL_TURNS) + 1,
            my_slot: 0,
            my_hp: hp(0),
            foe_hp,
            foe_slot,
            attack: AttackInfo {
                by_me: n.read_u32(p.ctx + CTX_ATTACKER) == 0,
                move_id: n.read_u32(p.ctx + CTX_MOVE_CUR) as u16,
                // The battle keeps damage negative.
                damage: damage.unsigned_abs().min(u16::MAX as u32) as u16,
                crit: n.read_u32(p.ctx + CTX_CRITICAL_MUL) > 1,
            },
            ended,
            foes_left,
        }
    }

    fn screen(&self, m: &dyn Machine) -> (Screen, bool) {
        let n = nds(m);
        let Some(p) = self.ptrs(n) else { return (Screen::Other, true) };
        // The bag and party screens swap the subscreen out.
        if n.read_u8(p.bs + BS_RENDER_MODE) == 3 {
            return (Screen::Other, true);
        }
        let s = n.read_u32(p.bs + BS_SUBSCREEN);
        if !n.is_ram(s) || n.read_u8(s + sub::SLIDING) != 0 || n.read_u32(s + sub::TRANSITION_TASK) != 0 {
            return (Screen::Other, true);
        }
        let menu = n.read_u8(s + sub::MENU) as i8;
        let (cmd, states) = self.command(n, p.ctx);
        let selecting = cmd == CONTROL_COMMAND_SELECTION_INPUT;
        let yes_selected = n.read_u8(s + sub::CURSOR + 1) == 0;
        let screen = match menu {
            1..=6 if selecting && states[0] == 1 => Screen::BattleMenu { cursor: Some(0) },
            11 if selecting && states[0] == 4 => Screen::MoveMenu { cursor: Some(0) },
            // "Delete a move to make room?": keep the old moves.
            14 => Screen::YesNo { want_yes: false, yes_selected, text: "forget a move".into() },
            // "Stop learning the move?": yes.
            15 => Screen::YesNo { want_yes: true, yes_selected, text: "give up on the move".into() },
            13 | 16 | 17 => Screen::YesNo { want_yes: false, yes_selected, text: format!("menu {menu}") },
            _ => Screen::Other,
        };
        (screen, true)
    }

    fn state(&self, m: &dyn Machine) -> BattleState {
        let n = nds(m);
        self.state_at(n, self.ptrs(n))
    }

    fn battle_menu_press(&self, _cursor: u8) -> Buttons {
        Buttons::touch(touch::FIGHT.0, touch::FIGHT.1)
    }

    fn move_menu_press(&self, _cursor: u8, slot: u8) -> Buttons {
        let (x, y) = touch::MOVES[slot as usize & 3];
        Buttons::touch(x, y)
    }

    fn foe_choice(&self, m: &dyn Machine, at: ChoicePoint) -> Option<u16> {
        if at == ChoicePoint::Counter {
            return None;
        }
        // Once the enemy's controller has its command (13: fight), its move is in the context.
        let n = nds(m);
        let p = self.ptrs(n)?;
        let state = n.read_u8(p.ctx + CTX_COMMAND_STATE + 1);
        if !(13..=14).contains(&state) || n.read_u32(p.ctx + CTX_BATTLER_ACTIONS + 16) != 13 {
            return None;
        }
        let mv = n.read_u16(p.ctx + CTX_MOVE_SELECTED + 2);
        let moves = BattleMon::read(n, p.ctx, 1).moves;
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
        match Attack::unsupported(&self.data, move_id) {
            Some(why) => Err(why.to_string()),
            None => Ok(()),
        }
    }

    fn damage(&self, state: &BattleState, attacker: Who, move_id: u16, crit: bool) -> DamageRange {
        let Some(st) = state.raw.downcast_ref::<Snapshot>() else { return DamageRange::NONE };
        let attack = Attack::new(&self.data, st, if attacker == Who::Me { 0 } else { 1 });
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
        let Some(st) = state.raw.downcast_ref::<Snapshot>() else { return std::cmp::Ordering::Equal };
        gen4::damage::speed_order(&self.data, st)
    }

    fn calibrate(&self, driver: &Driver, runs: u64, threads: usize) -> Result<Calibration> {
        let threads = threads.max(1);
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build()?;
        let chunks: Vec<Vec<u64>> =
            (0..runs).collect::<Vec<_>>().chunks(((runs as usize) / threads).max(1)).map(|c| c.to_vec()).collect();
        let results: Vec<(Collected, Vec<RunRecord>)> = pool.install(|| {
            chunks
                .par_iter()
                .map(|chunk| {
                    let mut machine = driver.emulator();
                    let mut c = Collected::default();
                    let mut recs = Vec::new();
                    for &i in chunk {
                        let mut prev: Option<Snapshot> = None;
                        let mut hook = |m: &dyn Machine, _p: &RunProgress| -> bool {
                            let n = nds(m);
                            let now = self.ptrs(n).map(|p| Snapshot::read(n, p));
                            if let (Some(before), Some(now)) = (&prev, &now) {
                                self.check_hits(i, before, now, &mut c, 50);
                            }
                            prev = now;
                            true
                        };
                        recs.push(driver.run(machine.as_mut(), i, Some(&mut hook)));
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
        let crit_rows = crit
            .into_iter()
            .map(|(stage, (t, n))| {
                let rate = self.data.crit_rates.get(stage as usize).copied().unwrap_or(16).max(1);
                CritRow::new(stage, 1.0 / rate as f64, t, n)
            })
            .collect();
        Ok(Calibration { damage, gate: RngGate::from_positions(crit_rows, &positions, 10), records })
    }

    fn replay_format(&self, _kind: MachineKind) -> ReplayFormat {
        ReplayFormat { console: crate::replay::CONSOLE_NDS, core: emu::nds::CORE_NAME, input_bytes: 4 }
    }

    fn new_game(&self, kind: MachineKind) -> Result<Vec<u8>> {
        if kind != MachineKind::Nds {
            bail!("{} runs on a Nintendo DS", self.kind.title());
        }
        // A freshly powered-on core, kept in the pool afterwards.
        let mut m = PooledNds::new(Nds::new(&self.rom, &[])?, &self.pool);
        self.fixture_builder(m.get_mut()).new_game(60_000)?;
        Ok(m.save_state())
    }

    fn continue_save(&self, sav: &[u8]) -> Result<Vec<u8>> {
        if sav.iter().all(|&b| b == 0xFF) || sav.iter().all(|&b| b == 0) {
            bail!("the battery save is blank (no saved game)");
        }
        // Powered on with the save, kept in the pool afterwards (a state load replaces the save).
        let mut m = PooledNds::new(Nds::new(&self.rom, sav)?, &self.pool);
        self.fixture_builder(m.get_mut()).continue_game(20_000)?;
        Ok(m.save_state())
    }

    fn battery(&self, m: &dyn Machine) -> Vec<u8> {
        nds(m).sram()
    }

    fn continue_timed(&self, _kind: MachineKind, sav: &[u8]) -> Result<(Vec<u8>, u64)> {
        let mut m = PooledNds::new(Nds::new(&self.rom, sav)?, &self.pool);
        self.fixture_builder(m.get_mut()).continue_game(20_000)?;
        // It stops once the player has been free to act for a while, from the first such frame.
        Ok((m.save_state(), m.frames().saturating_sub(gen4::fixture::CONTINUE_STEADY_FRAMES - 1)))
    }

    fn start_menu_buttons(&self) -> &'static [Buttons] {
        &[Buttons::X, Buttons::START]
    }

    /// The battle message (`BattleSystem.msgBuffer`) is a won trainer battle's "Player
    /// defeated {class} {name}!" (`subscript_battle_won`; "Player beat ..." in a tag battle) and
    /// the text printer printing it has read its last character, or is gone (finished). The
    /// printer is the one among `sTextPrinterTasks` whose current character points into the buffer.
    fn win_text_done(&self, m: &dyn Machine) -> bool {
        // String: u16 maxSize, u16 size, u32 integrity, u16 data[].
        const STRING_INTEGRITY: u32 = 0xB6F8_D2EC;
        let n = nds(m);
        let Some(p) = self.ptrs(n) else { return true };
        let sb = n.read_u32(p.bs + BS_MSG_BUFFER);
        if !n.is_ram(sb) || n.read_u32(sb + 4) != STRING_INTEGRITY {
            return false;
        }
        let size = (n.read_u16(sb + 2) as u32).min(0x400);
        let data = sb + 8;
        let codes: Vec<u16> = (0..size).map(|i| n.read_u16(data + 2 * i)).collect();
        let text = gen4::msg::decode(&codes);
        if !text.starts_with("Player defeated") && !text.starts_with("Player beat") {
            return false;
        }
        let Some(last) = codes.iter().rposition(|&c| !matches!(c, 0xE000 | 0x25BC | 0x25BD | 0xFFFE | 0xFFFF)) else { return true };
        let run = self.syms.get("SysTask_RunTextPrinter").or_else(|| self.syms.get("RunTextPrinter"));
        let (Some(tasks), Some(run)) = (self.syms.get("sTextPrinterTasks"), run) else { return true };
        for i in 0..8 {
            // SysTask: the printer at 0x10, the task's function at 0x14; the printer's current
            // character first.
            let task = n.read_u32(tasks.addr + 4 * i);
            if !n.is_ram(task) || n.read_u32(task + 0x14) != run.addr {
                continue;
            }
            let printer = n.read_u32(task + 0x10);
            if !n.is_ram(printer) {
                continue;
            }
            let cur = n.read_u32(printer);
            if (data..=data + 2 * (size + 1)).contains(&cur) {
                return cur > data + 2 * last as u32;
            }
        }
        true
    }

    fn fixture(&self, base: &[u8], spec: &FixtureSpec) -> Result<Vec<u8>> {
        let mut m = self.pooled()?;
        m.get_mut().load_state(base)?;
        let mut fb = self.fixture_builder(m.get_mut());
        if !spec.mons.is_empty() {
            let specs = spec.mons.iter().map(|m| MonSpec::parse(m, &self.data)).collect::<Result<Vec<_>>>()?;
            fb.set_party(&specs)?;
        }
        if let Some((badges, kanto)) = spec.badge_sets() {
            fb.set_badges(badges, kanto)?;
        }
        if let Some(t) = &spec.trainer {
            let found = self.data.find_trainers(t);
            match found.as_slice() {
                [one] if one.double => bail!("trainer {} ({} {}) fights double battles, which are not supported", one.id, self.data.trainer_class_name(one.class), one.name),
                [one] => fb.start_trainer_battle(one.id)?,
                [] => bail!("no trainer `{t}` (use a trainer's name like ROARK or FALKNER, a class name, or the trainer's number)"),
                many => bail!(
                    "`{t}` is ambiguous: {}; use the number",
                    many.iter()
                        .map(|x| format!("{} ({} {}: {})", x.id, self.data.trainer_class_name(x.class), x.name, self.trainer_party_text(x)))
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
            }
        }
        Ok(m.save_state())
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

    fn lead_config(&self, m: &dyn Machine) -> Option<MonConfig> {
        let n = nds(m);
        let (_, mon) = self.player_parties(n).into_iter().find_map(|p| self.lead_of(n, p))?;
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
            ability: mon.ability as u16,
            exp: Some(mon.exp),
            nature: Some(gen4::mon::nature_of(mon.personality)),
            form: mon.form,
            benched: Vec::new(),
        })
    }

    fn calc_stats(&self, cfg: &MonConfig) -> [u16; 6] {
        let Some(info) = self.data.species_info(cfg.species, cfg.form) else { return cfg.stats };
        let shedinja = self.data.species_name(cfg.species) == "SHEDINJA";
        gen4::mon::calc_stats(info.stats, cfg.ivs, cfg.evs.map(|e| e.min(255) as u8), cfg.level, cfg.nature.unwrap_or(0), shedinja)
    }

    fn exp_at_level(&self, species: u16, form: u8, level: u8) -> Option<u32> {
        self.data.species_info(species, form).map(|s| self.data.exp_at_level(s.growth_rate, level))
    }

    fn learnset(&self, species: u16, form: u8) -> Vec<(u8, u16)> {
        self.data.learnset(species, form).to_vec()
    }

    fn species_abilities(&self, species: u16) -> Vec<u16> {
        let a = self.data.species_info(species, 0).map(|s| s.abilities).unwrap_or_default();
        if a[1] != 0 && a[1] != a[0] { vec![a[0] as u16, a[1] as u16] } else { vec![a[0] as u16] }
    }

    fn write_lead_config(&self, m: &mut dyn Machine, cfg: &MonConfig) -> Result<()> {
        let n = nds_mut(m);
        let parties = self.player_parties(&*n);
        let Some((_, lead)) = parties.iter().find_map(|&p| self.lead_of(&*n, p)) else { bail!("the party has no Pokémon able to fight") };
        let range = self.exp_range(cfg.species, cfg.form, cfg.level);
        // Another nature: another personality with it (same gender and shininess).
        let personality = cfg
            .nature
            .filter(|&k| k as u32 % 25 != lead.personality % 25)
            .map(|k| gen3::mon::personality_with_nature(lead.personality, lead.ot_id, k));
        // The same Pokémon in every copy of the party.
        for party in parties {
            let Some((slot, old)) = self.lead_of(&*n, party).filter(|(_, m)| m.personality == lead.personality && m.species == lead.species) else { continue };
            let at = party + PARTY_MONS + slot * MON_SIZE as u32;
            let mut b = n.read_bytes(at, MON_SIZE);
            if let Some(p) = personality {
                gen4::mon::set_personality(&mut b, self.addrs.mon_codec, p);
            }
            // PP Ups stay with the moves that stay.
            let hp = crate::edit::hp_to_write(cfg, old.hp, old.max_hp);
            let edit = MonEdit {
                item: cfg.item,
                ability: cfg.ability as u8,
                exp: crate::edit::exp_to_write(cfg, old.level, old.exp, range),
                evs: cfg.evs.map(|e| e.min(255) as u8),
                moves: cfg.moves,
                pp: cfg.pp,
                pp_ups: std::array::from_fn(|k| if cfg.moves[k] == old.moves[k] { old.pp_ups[k] } else { 0 }),
                ivs: cfg.ivs,
                level: cfg.level,
                hp,
                stats: cfg.stats,
            };
            gen4::mon::rewrite(&mut b, self.addrs.mon_codec, &edit);
            n.write(at, &b);
        }
        Ok(())
    }

    fn write_lead_species(&self, m: &mut dyn Machine, species: u16) -> Result<()> {
        let Some(info) = self.data.species_info(species, 0).filter(|i| species != 0 && i.stats.iter().any(|&v| v != 0)).cloned() else {
            bail!("no species {species} in this game")
        };
        let name = self.data.species_name(species);
        let mut nickname = [gen4::msg::CHAR_EOS; 11];
        for (d, ch) in nickname.iter_mut().take(10).zip(name.chars()) {
            *d = gen4::msg::code_of(ch).unwrap_or_else(|| gen4::msg::code_of('?').unwrap_or(gen4::msg::CHAR_EOS));
        }
        let n = nds_mut(m);
        let parties = self.player_parties(&*n);
        let Some((_, lead)) = parties.iter().find_map(|&p| self.lead_of(&*n, p)) else { bail!("the party has no Pokémon able to fight") };
        let exp = self.data.exp_at_level(info.growth_rate, lead.level);
        // The same Pokémon in every copy of the party.
        for party in parties {
            let Some((slot, _)) = self.lead_of(&*n, party).filter(|(_, m)| m.personality == lead.personality && m.species == lead.species) else { continue };
            let at = party + PARTY_MONS + slot * MON_SIZE as u32;
            let mut b = n.read_bytes(at, MON_SIZE);
            gen4::mon::set_species(&mut b, self.addrs.mon_codec, &self.data, species, exp, nickname);
            n.write(at, &b);
        }
        Ok(())
    }

    fn party(&self, m: &dyn Machine) -> Vec<PartyMember> {
        let n = nds(m);
        // The copy the battle reads first (its own, once it has one).
        let Some(&party) = self.player_parties(n).first() else { return Vec::new() };
        let count = n.read_u32(party + PARTY_COUNT).min(6);
        (0..count)
            .map(|i| {
                let mon = Mon::read(&n.read_bytes(party + PARTY_MONS + i * MON_SIZE as u32, MON_SIZE), self.addrs.mon_codec);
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
        let n = nds_mut(m);
        let parties = self.player_parties(&*n);
        let Some(&first) = parties.first() else { bail!("this state has no party to leave Pokémon out of") };
        // The Pokémon left out, as the first copy has them; then the same Pokémon in every copy.
        let out: Vec<(u32, u16)> = slots
            .iter()
            .map(|&s| {
                let m = Mon::read(&n.read_bytes(first + PARTY_MONS + s as u32 * MON_SIZE as u32, MON_SIZE), self.addrs.mon_codec);
                (m.personality, m.species)
            })
            .collect();
        for party in parties {
            let count = n.read_u32(party + PARTY_COUNT).min(6);
            for i in 0..count {
                let at = party + PARTY_MONS + i * MON_SIZE as u32;
                let mut b = n.read_bytes(at, MON_SIZE);
                let m = Mon::read(&b, self.addrs.mon_codec);
                if out.contains(&(m.personality, m.species)) {
                    gen4::mon::set_hp(&mut b, self.addrs.mon_codec, 0);
                    n.write(at, &b);
                }
            }
        }
        Ok(())
    }

    fn species_list(&self) -> Vec<(u16, String)> {
        // National Pokédex numbers; the personal data after them is forms, eggs and blanks.
        (1..=493u16.min(self.data.species_names.len().saturating_sub(1) as u16))
            .filter(|&i| self.data.species_info(i, 0).is_some_and(|s| s.stats.iter().any(|&v| v != 0)))
            .map(|i| (i, self.data.species_name(i).to_string()))
            .collect()
    }

    fn patch_battle_lead(&self, m: &mut dyn Machine, cfg: &MonConfig, original: &MonConfig) -> Result<bool> {
        let n = nds_mut(m);
        let Some(p) = self.ptrs(&*n) else { return Ok(false) };
        // Battler 0 is the player's in a single battle.
        let at = p.ctx + CTX_BATTLE_MONS;
        let mut b = n.read_bytes(at, BATTLE_MON_SIZE as usize);
        let w = |b: &[u8], i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
        let d = |b: &[u8], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        if w(&b, 0) != cfg.species {
            return Ok(false);
        }
        let ivs_word = d(&b, 0x14);
        let now = BattleLead {
            level: b[0x34],
            hp: (d(&b, 0x4C) as i32).clamp(0, u16::MAX as i32) as u16,
            max_hp: d(&b, 0x50).min(u16::MAX as u32) as u16,
            stats: std::array::from_fn(|k| w(&b, 2 + k * 2)),
            moves: std::array::from_fn(|k| w(&b, 0x0C + k * 2)),
            pp: std::array::from_fn(|k| b[0x2C + k]),
            ivs: std::array::from_fn(|k| ((ivs_word >> (k * 5)) & 0x1F) as u8),
            item: w(&b, 0x78),
            ability: b[0x27] as u16,
        };
        let Some(lead) = patch_battle(original, cfg, &now) else { return Ok(false) };
        let put = |b: &mut [u8], i: usize, v: u16| b[i..i + 2].copy_from_slice(&v.to_le_bytes());
        for k in 0..5 {
            put(&mut b, 2 + k * 2, lead.stats[k]);
        }
        for k in 0..4 {
            if lead.moves[k] != now.moves[k] {
                b[0x30 + k] = 0;
            }
            put(&mut b, 0x0C + k * 2, lead.moves[k]);
            b[0x2C + k] = lead.pp[k];
        }
        let ivs = lead.ivs.iter().enumerate().fold(0u32, |acc, (k, &v)| acc | ((v as u32 & 0x1F) << (k * 5)));
        b[0x14..0x18].copy_from_slice(&(ivs | (ivs_word & 0xC000_0000)).to_le_bytes());
        b[0x27] = lead.ability as u8;
        if lead.level != now.level {
            b[0x34] = lead.level;
            let range = self.exp_range(cfg.species, cfg.form, lead.level);
            let exp = crate::edit::exp_to_write(cfg, now.level, u32::from_le_bytes([b[0x64], b[0x65], b[0x66], b[0x67]]), range);
            b[0x64..0x68].copy_from_slice(&exp.to_le_bytes());
        }
        b[0x4C..0x50].copy_from_slice(&(lead.hp as u32).to_le_bytes());
        b[0x50..0x54].copy_from_slice(&(lead.max_hp as u32).to_le_bytes());
        put(&mut b, 0x78, lead.item);
        n.write(at, &b);
        Ok(true)
    }
}

/// What calibration gathered over a chunk of runs.
#[derive(Default)]
struct Collected {
    damage: DamageCheck,
    /// Crit stage -> (trials, crits).
    crit: BTreeMap<u8, (u64, u64)>,
    roll_positions: Vec<f64>,
}
