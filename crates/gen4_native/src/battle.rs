//! The battle: the `BattleContext` (byte for byte), the parts of `BattleSystem` the battle logic
//! reads, the parties, the battle LCG, and the accessors of `battle_system.c`.
//!
//! Conventions for the ported code (every `*.rs` that ports a C file):
//! - A C function `Foo_BarBaz(battleSys, battleCtx, ...)` is `self.foo_bar_baz(...)` on [`Battle`].
//! - `battleCtx->x` is `self.ctx.x` (snake case); C bitfields are `self.ctx....x()` / `set_x(v)`.
//! - `BattleSystem_RandNext(battleSys)` is `self.rand_next("<the C function it is called from>")`.
//! - Anything not ported is `self.unsupported("what")`, which ends the battle natively (the
//!   emulator plays it instead). Never guess.
//! - Display, sound, animation and link code is left out, with a `// display` comment where a
//!   call was dropped. A wait on the clients (`BattleIO_QueueIsEmpty`) is always satisfied.

use crate::consts::*;
#[allow(unused_imports)]
use crate::consts::u;
use crate::ctx::*;
use crate::pokemon::{Party, Pokemon};
use crate::rom::Engine;
use native_core::{Choice, Controller, Event, Stop};

/// `Trainer` (0x34 bytes): `TrainerHeader`, the name, the win and loss messages.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Trainer {
    pub mon_data_type: u8,
    pub trainer_type: u8,
    pub sprite: u8,
    pub party_size: u8,
    pub items: [u16; 4],
    pub ai_mask: u32,
    pub battle_type: u32,
    pub name: [u16; 8],
    pub win_msg: [u16; 4],
    pub lose_msg: [u16; 4],
}

/// `TrainerInfo` (0x20 bytes): the player's name, ID, money, gender, badges.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct TrainerInfo {
    pub name: [u16; 8],
    pub id: u32,
    pub money: u32,
    pub gender: u8,
    pub language: u8,
    pub badge_mask: u8,
    pub appearance: u8,
    pub game_code: u8,
    pub bits: u8,
    pub padding: u16,
}

/// The end of `BattleSystem`, `battleInitialized` (0x23FC) to `recordedChatter` (0x2484).
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct BsTail {
    pub battle_initialized: u8,
    pub render_mode: u8,
    pub command_is_end_wait: u8,
    pub bits: u8,
    pub terrain: i32,
    pub background: i32,
    pub map_header: i32,
    pub battle_status_mask: u32,
    pub time: i32,
    pub safari_balls: i32,
    pub battle_participant_mask: [u8; 4],
    pub ruleset_mask: u32,
    pub result_mask: u8,
    pub catching_tutorial_low_hp: u8,
    pub balls_thrown: u16,
    pub map_evolution_method: i32,
    pub visited_contest_hall: i32,
    pub field_weather: i32,
    pub met_bebe: i32,
    pub seed_lcrng: u32,
    pub y_offset: i32,
    pub caught_battler_idx: i32,
    pub command_selection_flags: i32,
    pub unread_2440: u8,
    pub overlay_flags: u8,
    pub network_id: u16,
    pub seed_rand_next: u32,
    pub seed_dto: u32,
    pub recording_collected_pos: [u16; 4],
    pub recording_write_pos: [u16; 4],
    pub recording_ack_pos: [u16; 4],
    pub link_player_positions: [i32; 4],
    pub recording_stopped_bits: u32,
    pub playback_stop_button: u32,
    pub recorded_chatter: [u8; 4],
}

/// Where [`BsTail`] starts in `BattleSystem`.
pub const BS_TAIL: u32 = 0x23FC;

const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<Trainer>() == 0x34);
    assert!(size_of::<TrainerInfo>() == 0x20);
    assert!(offset_of!(BsTail, result_mask) == 0x2420 - 0x23FC);
    assert!(offset_of!(BsTail, overlay_flags) == 0x2445 - 0x23FC);
    assert!(offset_of!(BsTail, seed_rand_next) == 0x2448 - 0x23FC);
    assert!(size_of::<BsTail>() == 0x2484 - 0x23FC);
};

/// The parts of `BattleSystem` the battle logic reads and writes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bs {
    /// 0x2C
    pub battle_type: u32,
    /// 0x44
    pub max_battlers: i32,
    /// 0xA0
    pub trainer_ids: [u16; 4],
    /// 0xAC
    pub trainers: [Trainer; 4],
    /// `battlers[i]->battlerType` and `->bootState`.
    pub battler_types: [u8; 4],
    pub boot_states: [u8; 4],
    /// `*trainerInfo[i]` (zero where the pointer is null).
    pub trainer_info: [TrainerInfo; 4],
    /// `*options` (text speed, sound, scene, style, ...).
    pub options: u16,
    pub tail: BsTail,
}

/// A party Pokémon: (party index as `BattleSystem_GetParty` picks it, slot).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MonRef {
    pub party: usize,
    pub slot: usize,
}

/// The payload of the panic [`Battle::unsupported`] raises.
#[derive(Clone, Debug)]
pub struct UnsupportedPanic(pub String);

/// A battle in progress.
pub struct Battle<'e> {
    pub engine: &'e Engine,
    pub ctx: Box<BattleContext>,
    pub bs: Bs,
    pub parties: [Party; 4],
    /// The player's and the opponent's choices; taken out while it is being asked.
    pub controller: Option<Box<dyn Controller<Battle<'e>> + 'e>>,
    /// Every battle LCG draw's caller, when logging.
    pub random_log: Option<Vec<&'static str>>,
    /// Battle LCG draws so far.
    pub draws: u64,
    /// Turns begun (1 during the first turn).
    pub turns: u32,
    pub max_turns: u32,
    /// Called at the top of every turn, before anything of it happens.
    pub on_turn: Option<Box<dyn FnMut(&Battle) + 'e>>,
    /// Set when the battle must stop (the controller said so).
    pub stop: Option<Stop>,
    /// A request of the server the player's side has not answered yet (see `client.rs`).
    pub pending: [Option<crate::client::Request>; 4],
    /// The player's choice for the turn, made at the battle menu (as the emulator's driver
    /// decides there) and given when the move menu asks.
    pub player_choice: Option<Choice>,
    /// HP as last seen, for the damage events.
    pub(crate) seen_hp: [i32; 2],
    pub(crate) seen_personality: [u32; 2],
}

impl<'e> Battle<'e> {
    /// The battle at the snapshot (the top of turn 1).
    pub fn new(engine: &'e Engine, ctx: Box<BattleContext>, bs: Bs, parties: [Party; 4]) -> Battle<'e> {
        let seen_hp = [ctx.battle_mons[0].cur_hp, ctx.battle_mons[1].cur_hp];
        let seen_personality = [ctx.battle_mons[0].personality, ctx.battle_mons[1].personality];
        Battle {
            engine,
            ctx,
            bs,
            parties,
            controller: None,
            random_log: None,
            draws: 0,
            turns: 0,
            max_turns: 300,
            on_turn: None,
            stop: None,
            pending: [None; 4],
            player_choice: None,
            seen_hp,
            seen_personality,
        }
    }

    /// Log every LCG draw's caller from now on.
    pub fn log_random(&mut self) {
        self.random_log = Some(Vec::new());
    }

    // --- The battle LCG ------------------------------------------------------------------------

    /// `BattleSystem_RandNext`: `caller` is the C function the call is in.
    #[inline]
    pub fn rand_next(&mut self, caller: &'static str) -> u16 {
        let s = self.bs.tail.seed_rand_next.wrapping_mul(1_103_515_245).wrapping_add(24_691);
        self.bs.tail.seed_rand_next = s;
        self.draws += 1;
        if let Some(log) = &mut self.random_log {
            log.push(caller);
        }
        (s >> 16) as u16
    }

    // --- Stopping ------------------------------------------------------------------------------

    /// Something the port does not cover: stop the battle here (the emulator plays it instead).
    #[cold]
    #[track_caller]
    pub fn unsupported(&self, why: impl Into<String>) -> ! {
        std::panic::panic_any(UnsupportedPanic(why.into()))
    }

    // --- The controller ------------------------------------------------------------------------

    /// Ask the controller something.
    pub(crate) fn with_controller<R>(&mut self, f: impl FnOnce(&mut dyn Controller<Battle<'e>>, &Battle<'e>) -> R) -> R {
        let mut c = self.controller.take().expect("a controller");
        let r = f(c.as_mut(), self);
        self.controller = Some(c);
        r
    }

    /// Tell the controller something happened; it may stop the battle.
    pub(crate) fn emit(&mut self, event: Event) {
        if std::env::var_os("GEN4_NATIVE_TRACE").is_some() {
            eprintln!("[native] event {event:?} (command {}, attacker {}, move {})", self.ctx.command, self.ctx.attacker, self.ctx.move_cur);
        }
        let go_on = self.with_controller(|c, b| c.event(b, &event));
        if !go_on && self.stop.is_none() {
            self.stop = Some(Stop::Controller);
        }
    }

    /// The player's move for the turn (`None`: stop the battle).
    pub(crate) fn choose_move(&mut self) -> Option<Choice> {
        self.with_controller(|c, b| c.choose_move(b))
    }

    /// Damage and healing events from HP changes since the last look, as the emulator's driver
    /// reports them (an attack when the HP lost is the damage the attacker's move did).
    pub(crate) fn watch_hp(&mut self) {
        for b in 0..2 {
            let m = &self.ctx.battle_mons[b];
            let (hp, pid) = (m.cur_hp.max(0), m.personality);
            if pid != self.seen_personality[b] {
                self.seen_personality[b] = pid;
                self.seen_hp[b] = hp;
                continue;
            }
            let prev = self.seen_hp[b];
            if hp == prev {
                continue;
            }
            self.seen_hp[b] = hp;
            if hp < prev {
                let dmg = (prev - hp) as u16;
                let damage = self.ctx.damage.unsigned_abs().min(u16::MAX as u32) as u16;
                let attack = self.ctx.attacker != b as i32 && damage > 0 && dmg == damage.min(prev as u16);
                let by_move = if attack { self.ctx.move_cur as u16 } else { 0 };
                let crit = attack && self.ctx.critical_mul > 1;
                self.emit(Event::Damage { on_player: b == 0, amount: dmg, hp_after: hp as u16, by_move, crit });
            } else {
                self.emit(Event::Heal { on_player: b == 0, hp_after: hp.min(u16::MAX as i32) as u16 });
            }
        }
    }

    // --- battle_system.c -----------------------------------------------------------------------

    pub fn battle_system_get_battle_type(&self) -> u32 {
        self.bs.battle_type
    }

    pub fn battle_system_get_max_battlers(&self) -> i32 {
        self.bs.max_battlers
    }

    pub fn battle_system_get_battle_status_mask(&self) -> u32 {
        self.bs.tail.battle_status_mask
    }

    /// Which of `parties` `BattleSystem_GetParty` gives for `battler`.
    pub fn party_index(&self, battler: i32) -> usize {
        let t = self.bs.battle_type;
        let b = battler as usize & 3;
        if t & u::BATTLE_TYPE_2vs2 != 0 || (t & u::BATTLE_TYPE_TAG != 0 && self.battle_system_get_battler_type(battler) as i32 & BATTLER_THEM != 0) {
            b
        } else if t & u::BATTLE_TYPE_DOUBLES != 0 {
            b & 1
        } else {
            b
        }
    }

    pub fn battle_system_get_party(&self, battler: i32) -> &Party {
        &self.parties[self.party_index(battler)]
    }

    pub fn battle_system_get_party_mut(&mut self, battler: i32) -> &mut Party {
        let i = self.party_index(battler);
        &mut self.parties[i]
    }

    pub fn battle_system_get_party_count(&self, battler: i32) -> i32 {
        self.battle_system_get_party(battler).count
    }

    /// `BattleSystem_GetPartyPokemon`.
    pub fn party_mon(&self, battler: i32, slot: i32) -> &Pokemon {
        &self.battle_system_get_party(battler).mons[slot as usize]
    }

    pub fn party_mon_mut(&mut self, battler: i32, slot: i32) -> &mut Pokemon {
        &mut self.battle_system_get_party_mut(battler).mons[slot as usize]
    }

    /// `Pokemon_GetValue(BattleSystem_GetPartyPokemon(battleSys, battler, slot), param, NULL)`.
    pub fn party_mon_get(&self, battler: i32, slot: i32, param: i32) -> u32 {
        self.party_mon(battler, slot).get_value(self.engine, param)
    }

    /// `Pokemon_SetValue(BattleSystem_GetPartyPokemon(battleSys, battler, slot), param, &value)`.
    pub fn party_mon_set(&mut self, battler: i32, slot: i32, param: i32, value: u32) {
        let engine = self.engine;
        self.party_mon_mut(battler, slot).set_value(engine, param, value)
    }

    pub fn battle_system_get_trainer(&self, battler: i32) -> &Trainer {
        &self.bs.trainers[self.party_index(battler)]
    }

    pub fn battler_get_trainer_id(&self, battler: i32) -> u16 {
        self.bs.trainer_ids[self.party_index(battler)]
    }

    pub fn battle_system_get_trainer_info(&self, battler: i32) -> &TrainerInfo {
        let t = self.bs.battle_type;
        let b = battler as usize & 3;
        let i = if t & u::BATTLE_TYPE_2vs2 != 0 || (t & u::BATTLE_TYPE_TAG != 0 && self.battle_system_get_battler_type(battler) as i32 & BATTLER_TYPE_SOLO_ENEMY != 0) {
            b
        } else if t & u::BATTLE_TYPE_DOUBLES != 0 {
            b & 1
        } else {
            b
        };
        &self.bs.trainer_info[i]
    }

    pub fn battle_system_get_trainer_gender(&self, battler: i32) -> u32 {
        self.bs.trainer_info[battler as usize & 3].gender as u32
    }

    pub fn battle_system_get_battler_of_type(&self, battler_type: i32) -> i32 {
        (0..self.bs.max_battlers).find(|&i| self.bs.battler_types[i as usize] as i32 == battler_type).unwrap_or(self.bs.max_battlers)
    }

    pub fn battle_system_get_battler_type(&self, battler: i32) -> u8 {
        self.bs.battler_types[battler as usize & 3]
    }

    pub fn battle_system_get_battler_side(&self, battler: i32) -> u8 {
        self.bs.battler_types[battler as usize & 3] & 1
    }

    pub fn battler_data_get_boot_state(&self, battler: i32) -> u8 {
        self.bs.boot_states[battler as usize & 3]
    }

    pub fn battle_system_get_terrain(&self) -> i32 {
        let t = self.bs.tail.terrain;
        if !(TERRAIN_PLAIN..=TERRAIN_MAX).contains(&t) { TERRAIN_MAX } else { t }
    }

    pub fn battle_system_get_background(&self) -> i32 {
        self.bs.tail.background
    }

    pub fn battle_system_get_map_header(&self) -> i32 {
        self.bs.tail.map_header
    }

    pub fn battle_system_get_partner(&self, battler: i32) -> i32 {
        if self.bs.battle_type & u::BATTLE_TYPE_DOUBLES == 0 {
            return battler;
        }
        let side = self.battle_system_get_battler_side(battler);
        (0..self.bs.max_battlers).find(|&i| i != battler && self.battle_system_get_battler_side(i) == side).unwrap_or(self.bs.max_battlers)
    }

    pub fn battle_system_get_enemy_in_slot(&self, attacker: i32, slot: i32) -> i32 {
        if self.bs.battle_type & u::BATTLE_TYPE_DOUBLES == 0 {
            return attacker ^ 1;
        }
        let side = self.battle_system_get_battler_side(attacker);
        (0..self.bs.max_battlers)
            .find(|&b| b != attacker && (self.battle_system_get_battler_type(b) as i32 & 2) == slot && self.battle_system_get_battler_side(b) != side)
            .unwrap_or(self.bs.max_battlers)
    }

    pub fn battle_system_get_time(&self) -> i32 {
        self.bs.tail.time
    }

    pub fn battle_system_get_field_weather(&self) -> i32 {
        self.bs.tail.field_weather
    }

    pub fn battle_system_get_result_mask(&self) -> u8 {
        self.bs.tail.result_mask
    }

    pub fn battle_system_set_result_mask(&mut self, value: u8) {
        self.bs.tail.result_mask = value;
    }

    pub fn battle_system_get_trainer_item(&self, battler: i32, item_idx: i32) -> u16 {
        self.bs.trainers[battler as usize & 3].items[item_idx as usize & 3]
    }

    /// `BattleSystem_GetBattleParticipantMask` (it sets the bit).
    pub fn battle_system_get_battle_participant_mask(&mut self, battler: i32, party_slot: i32) {
        self.bs.tail.battle_participant_mask[battler as usize & 3] |= flag_index(party_slot) as u8;
    }

    pub fn battle_system_get_visited_contest_hall(&self) -> i32 {
        self.bs.tail.visited_contest_hall
    }

    pub fn battle_system_get_met_bebe(&self) -> i32 {
        self.bs.tail.met_bebe
    }

    pub fn battle_system_set_command_selection_flags(&mut self, flags: i32) {
        self.bs.tail.command_selection_flags = flags;
    }

    pub fn battle_system_get_safari_escape_count(&self) -> u8 {
        self.ctx.safari_escape_count
    }

    pub fn battle_system_set_caught_battler_index(&mut self, value: i32) {
        self.bs.tail.caught_battler_idx = value;
    }

    /// `Options_TextFrameDelay` etc. read from the options word.
    pub fn battle_system_get_battle_style(&self) -> i32 {
        ((self.bs.options >> 6) & 1) as i32
    }

    pub fn battle_system_are_animations_on(&self) -> bool {
        if self.bs.battle_type & u::BATTLE_TYPE_LINK != 0 && self.bs.tail.battle_status_mask & u::BATTLE_STATUS_RECORDING == 0 {
            return true;
        }
        (self.bs.options >> 7) & 1 == OPTIONS_BATTLE_SCENE_ON as u16
    }

    /// `BattleSystem_GetRecordingStopped`.
    pub fn battle_system_get_recording_stopped(&self) -> u32 {
        self.bs.tail.recording_stopped_bits & 1
    }

    // --- ROM data --------------------------------------------------------------------------------

    /// `MoveTable_LoadParam`.
    pub fn move_table_load_param(&self, mv: i32, param: i32) -> u32 {
        self.engine.move_param(mv, param)
    }

    /// `Item_LoadParam`.
    pub fn item_load_param(&self, item: i32, param: i32) -> i32 {
        self.engine.item_param(item, param)
    }

    /// `SpeciesData_GetSpeciesValue`.
    pub fn species_data_get_species_value(&self, species: i32, param: i32) -> i32 {
        self.engine.species_value(species, 0, param)
    }

    /// `SpeciesData_GetFormValue`.
    pub fn species_data_get_form_value(&self, species: i32, form: i32, param: i32) -> i32 {
        self.engine.species_value(species, form, param)
    }

    // --- Battle scripts (battle_lib.c) -----------------------------------------------------------

    /// `BattleSystem_LoadScript`.
    pub fn battle_system_load_script(&mut self, narc: i32, file: i32) {
        self.ctx.script_narc = narc;
        self.ctx.script_file = file;
        self.ctx.script_cursor = 0;
        self.read_script(narc, file);
    }

    /// `BattleSystem_CallScript`.
    pub fn battle_system_call_script(&mut self, narc: i32, file: i32) {
        let sp = self.ctx.script_stack_pointer as usize;
        if sp >= 4 {
            self.unsupported("battle script stack overflow");
        }
        self.ctx.script_stack_narc[sp] = self.ctx.script_narc;
        self.ctx.script_stack_file[sp] = self.ctx.script_file;
        self.ctx.script_stack_cursor[sp] = self.ctx.script_cursor;
        self.ctx.script_stack_pointer += 1;
        self.ctx.script_narc = narc;
        self.ctx.script_file = file;
        self.ctx.script_cursor = 0;
        self.read_script(narc, file);
    }

    /// `BattleSystem_PopScript`.
    pub fn battle_system_pop_script(&mut self) -> bool {
        if self.ctx.script_stack_pointer != 0 {
            self.ctx.script_stack_pointer -= 1;
            let sp = self.ctx.script_stack_pointer as usize;
            let (narc, file) = (self.ctx.script_stack_narc[sp], self.ctx.script_stack_file[sp]);
            self.battle_system_load_script(narc, file);
            self.ctx.script_cursor = self.ctx.script_stack_cursor[sp];
            return false;
        }
        true
    }

    /// `NARC_ReadWholeMemberByIndexPair(&battleCtx->battleScript, narc, file)`: the file's words
    /// over the start of the buffer (the rest keeps what it had).
    fn read_script(&mut self, narc: i32, file: i32) {
        let Some(words) = self.engine.script(narc, file) else {
            self.unsupported(format!("battle script {narc}/{file} is not in the ROM"));
        };
        let n = words.len().min(400);
        self.ctx.battle_script[..n].copy_from_slice(&words[..n]);
    }

    /// `LOAD_SUBSEQ(file)`.
    pub fn load_subseq(&mut self, file: i32) {
        self.battle_system_load_script(NARC_INDEX_BATTLE__SKILL__SUB_SEQ, file);
    }

    // --- Server <-> client I/O (battle_lib.c) ----------------------------------------------------

    /// `BattleIO_QueueIsEmpty`: the clients are always done.
    pub fn battle_io_queue_is_empty(&mut self) -> bool {
        self.ctx.link_battle_timeout = 0;
        true
    }

    pub fn battle_io_clear_buffer(&mut self, battler: i32) {
        self.ctx.io_buffer[battler as usize & 3] = [0; 256];
    }

    /// `BattleContext_IOBufferVal`.
    pub fn battle_context_io_buffer_val(&self, battler: i32) -> u8 {
        self.ctx.io_buffer[battler as usize & 3][0]
    }
}

/// `BATTLER_US` / `BATTLER_THEM` (`battle/common.h`).
pub const BATTLER_US: i32 = 0;
pub const BATTLER_THEM: i32 = 1;

/// `FlagIndex(i)` (a loop of `i` shifts: 1 for `i <= 0`, 0 from 32 on).
#[inline]
pub fn flag_index(i: i32) -> u32 {
    if i <= 0 {
        1
    } else if i >= 32 {
        0
    } else {
        1u32 << i
    }
}
