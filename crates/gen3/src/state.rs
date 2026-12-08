//! A snapshot of the battle as the game holds it in RAM. Battler 0 is the player's mon and battler 1
//! the opponent's (single battles only).

use crate::addrs::*;
use crate::charmap::decode;
use crate::mon::{MON_SIZE, Mon};
use emu::gba::GbaMem;
use serde::Serialize;

/// `STATUS1_*`.
pub mod status1 {
    pub const SLEEP: u32 = 0x7;
    pub const POISON: u32 = 1 << 3;
    pub const BURN: u32 = 1 << 4;
    pub const FREEZE: u32 = 1 << 5;
    pub const PARALYSIS: u32 = 1 << 6;
    pub const TOXIC_POISON: u32 = 1 << 7;
    pub const ANY: u32 = SLEEP | POISON | BURN | FREEZE | PARALYSIS | TOXIC_POISON;
}

/// `STATUS2_*`.
pub mod status2 {
    pub const CONFUSION: u32 = 0x7;
    pub const FLINCHED: u32 = 1 << 3;
    pub const MULTIPLE_TURNS: u32 = 1 << 12;
    pub const WRAPPED: u32 = 0x7 << 13;
    pub const INFATUATION: u32 = 0xf << 16;
    pub const FOCUS_ENERGY: u32 = 1 << 20;
    pub const TRANSFORMED: u32 = 1 << 21;
    pub const RECHARGE: u32 = 1 << 22;
    pub const SUBSTITUTE: u32 = 1 << 24;
    pub const ESCAPE_PREVENTION: u32 = 1 << 26;
    pub const NIGHTMARE: u32 = 1 << 27;
    pub const CURSED: u32 = 1 << 28;
    pub const FORESIGHT: u32 = 1 << 29;
    pub const DEFENSE_CURL: u32 = 1 << 30;
    pub const TORMENT: u32 = 1 << 31;
}

/// `STATUS3_*`.
pub mod status3 {
    pub const LEECHSEED: u32 = 1 << 2;
    pub const PERISH_SONG: u32 = 1 << 5;
    pub const ON_AIR: u32 = 1 << 6;
    pub const UNDERGROUND: u32 = 1 << 7;
    pub const MINIMIZED: u32 = 1 << 8;
    pub const CHARGED_UP: u32 = 1 << 9;
    pub const IMPRISONED_OTHERS: u32 = 1 << 13;
    pub const CANT_SCORE_A_CRIT: u32 = 1 << 15;
    pub const MUDSPORT: u32 = 1 << 16;
    pub const WATERSPORT: u32 = 1 << 17;
    pub const UNDERWATER: u32 = 1 << 18;
}

/// `SIDE_STATUS_*`.
pub mod side {
    pub const REFLECT: u16 = 1 << 0;
    pub const LIGHTSCREEN: u16 = 1 << 1;
    pub const SPIKES: u16 = 1 << 4;
    pub const SAFEGUARD: u16 = 1 << 5;
    pub const MIST: u16 = 1 << 8;
}

/// `B_WEATHER_*`.
pub mod weather {
    pub const RAIN_TEMPORARY: u16 = 1 << 0;
    /// The bits of weather that never runs out (Drizzle, Drought, Sand Stream, the overworld's).
    pub const PERMANENT: u16 = (1 << 2) | (1 << 4) | (1 << 6);
    pub const RAIN: u16 = 0x7;
    pub const SANDSTORM: u16 = 0x3 << 3;
    pub const SUN: u16 = 0x3 << 5;
    pub const HAIL: u16 = 1 << 7;
}

/// `struct BattlePokemon`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BattleMon {
    pub species: u16,
    /// Attack, Defense, Speed, Sp.Atk, Sp.Def, unmodified by stages (Generation 3 applies stages
    /// in the damage formula).
    pub stats: [u16; 5],
    pub moves: [u16; 4],
    /// HP, Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub ivs: [u8; 6],
    /// HP, Attack, Defense, Speed, Sp.Atk, Sp.Def, Accuracy, Evasion; 6 is neutral.
    pub stat_stages: [i8; 8],
    pub ability: u8,
    pub types: [u8; 2],
    pub pp: [u8; 4],
    pub hp: u16,
    pub level: u8,
    pub friendship: u8,
    pub max_hp: u16,
    pub item: u16,
    pub nickname: String,
    pub status1: u32,
    pub status2: u32,
}

impl BattleMon {
    pub fn read(mem: &impl GbaMem, at: u32) -> BattleMon {
        let b = mem.read_bytes(at, BATTLE_MON_SIZE as usize);
        let w = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
        let d = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        let iv = d(0x14);
        BattleMon {
            species: w(0),
            stats: [w(2), w(4), w(6), w(8), w(10)],
            moves: [w(0x0c), w(0x0e), w(0x10), w(0x12)],
            ivs: std::array::from_fn(|k| ((iv >> (k * 5)) & 0x1f) as u8),
            stat_stages: std::array::from_fn(|k| b[0x18 + k] as i8),
            ability: b[0x20],
            types: [b[0x21], b[0x22]],
            pp: [b[0x24], b[0x25], b[0x26], b[0x27]],
            hp: w(0x28),
            level: b[0x2a],
            friendship: b[0x2b],
            max_hp: w(0x2c),
            item: w(0x2e),
            nickname: decode(&b[0x30..0x3b]),
            status1: d(0x4c),
            status2: d(0x50),
        }
    }

    /// Stat stage as -6..=+6 (index as in `stat_stages`).
    pub fn stage(&self, i: usize) -> i8 {
        self.stat_stages[i] - 6
    }
}

/// `struct DisableStruct`: move locks and counters.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct DisableInfo {
    pub disabled_move: u16,
    pub disable_timer: u8,
    pub encored_move: u16,
    pub stockpile: u8,
    pub substitute_hp: u8,
    pub fury_cutter: u8,
    pub rollout_timer: u8,
    pub perish_song_timer: u8,
    pub taunt_timer: u8,
    pub encore_timer: u8,
}

/// One battler and the per-battler state around it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Battler {
    pub mon: BattleMon,
    pub status3: u32,
    pub disable: DisableInfo,
    pub protected: bool,
    pub helping_hand: bool,
    pub last_move: u16,
    /// `gLockedMoves`: the move the battler is locked into (two-turn moves, rampages, Uproar,
    /// Bide, Rollout), while `STATUS2_MULTIPLETURNS` holds.
    pub locked_move: u16,
    pub flash_fire: bool,
    /// Party slot of this battler.
    pub party_index: u8,
    /// The move a Choice Band holds this battler to (0 or 0xFFFF: none).
    pub choiced_move: u16,
}

/// Everything the strategy, the logs and the damage calculator need, read at a decision point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BattleState {
    pub me: Battler,
    pub foe: Battler,
    /// `gSideStatuses` of the player's side and the opponent's.
    pub side_status: [u16; 2],
    pub weather: u16,
    /// `gWishFutureKnock.weatherDuration`: turns left of temporary weather.
    pub weather_duration: u8,
    pub battle_type: u32,
    pub trainer_a: u16,
    /// Badge flags 1-8 (bit 0 = the first badge).
    pub badges: u8,
    pub foe_party_hp: Vec<u16>,
    pub foe_party_species: Vec<u16>,
    pub battlers_count: u8,
    // The attack in progress (for calibration).
    pub attacker: u8,
    pub target: u8,
    pub current_move: u16,
    pub move_damage: i32,
    pub crit_multiplier: u8,
    pub dynamic_power: u16,
    pub dynamic_type: u8,
    pub dmg_multiplier: u8,
}

fn read_battler(mem: &impl GbaMem, a: &Addrs, i: u32) -> Battler {
    let ds = mem.read_bytes(a.gDisableStructs + i * DISABLE_STRUCT_SIZE, DISABLE_STRUCT_SIZE as usize);
    let protect = mem.read_u32(a.gProtectStructs + i * PROTECT_STRUCT_SIZE);
    let resources = mem.read_u32(a.gBattleResources);
    let flags = if resources != 0 { mem.read_u32(resources + 4) } else { 0 };
    let flash_fire = flags != 0 && mem.read_u32(flags + i * 4) & 1 != 0;
    let last = mem.read_u16(a.gLastMoves + i * 2);
    let battle_struct = mem.read_u32(a.gBattleStruct);
    Battler {
        mon: BattleMon::read(mem, a.gBattleMons + i * BATTLE_MON_SIZE),
        status3: mem.read_u32(a.gStatuses3 + i * 4),
        disable: DisableInfo {
            disabled_move: u16::from_le_bytes([ds[4], ds[5]]),
            disable_timer: ds[0x0b] & 0xf,
            encored_move: u16::from_le_bytes([ds[6], ds[7]]),
            stockpile: ds[0x09],
            substitute_hp: ds[0x0a],
            fury_cutter: ds[0x10],
            rollout_timer: ds[0x11] & 0xf,
            perish_song_timer: ds[0x0f] & 0xf,
            taunt_timer: ds[0x13] & 0xf,
            encore_timer: ds[0x0e] & 0xf,
        },
        choiced_move: if battle_struct != 0 { mem.read_u16(battle_struct + STRUCT_CHOICED_MOVE + i * 2) } else { 0 },
        protected: protect & 1 != 0,
        helping_hand: protect & (1 << 3) != 0,
        last_move: if last == 0xffff { 0 } else { last },
        locked_move: mem.read_u16(a.gLockedMoves + i * 2),
        flash_fire,
        party_index: mem.read_u16(a.gBattlerPartyIndexes + i * 2) as u8,
    }
}

/// Badge flags 1-8 from SaveBlock1's flag array.
pub fn badges(mem: &impl GbaMem, a: &Addrs) -> u8 {
    let sb1 = mem.read_u32(a.gSaveBlock1Ptr);
    if sb1 == 0 {
        return 0;
    }
    (0..8u16).fold(0u8, |acc, k| {
        let flag = a.flag_badge01 + k;
        let byte = mem.read_u8(sb1 + a.sb1_flags + (flag / 8) as u32);
        acc | (((byte >> (flag % 8)) & 1) << k)
    })
}

/// Slots of a party in use: the leading ones holding a species (the `hasSpecies` bit, outside the
/// encoded part), as `CalculateEnemyPartyCount` counts them. (`gEnemyPartyCount` itself is only
/// computed for trades.)
pub fn party_size(mem: &impl GbaMem, party: u32) -> u32 {
    (0..6u32).take_while(|&i| mem.read_u8(party + i * MON_SIZE as u32 + 19) & 0b10 != 0).count() as u32
}

/// HP of the opponent's party members, from the party structs. The game writes a battler's HP
/// change into its party struct the same frame, and the party structs never pass through the
/// in-between state of a switch (the battler's party index changes a frame before its data).
fn foe_hps(mem: &impl GbaMem, a: &Addrs) -> Vec<u16> {
    (0..party_size(mem, a.gEnemyParty)).map(|i| mem.read_u16(a.gEnemyParty + i * MON_SIZE as u32 + 86)).collect()
}

/// The opponent's party: (species, HP) per mon.
pub fn foe_party(mem: &impl GbaMem, a: &Addrs) -> Vec<(u16, u16)> {
    foe_hps(mem, a)
        .into_iter()
        .enumerate()
        .map(|(i, hp)| (Mon::read(&mem.read_bytes(a.gEnemyParty + (i * MON_SIZE) as u32, MON_SIZE), a.mon_codec).species, hp))
        .collect()
}

/// Enemy mons with HP left.
pub fn foes_left(mem: &impl GbaMem, a: &Addrs) -> u8 {
    foe_hps(mem, a).iter().filter(|&&hp| hp > 0).count() as u8
}

impl BattleState {
    /// Slots of battler `i` that `CheckMoveLimitations` rules out besides PP and Disable: Torment,
    /// Taunt, Imprison, Encore and a Choice Band lock.
    pub fn locked_slots(&self, i: u8, rom: &crate::RomData) -> [bool; 4] {
        let b = self.battler(i);
        let other = self.battler(1 - i);
        let (he, _) = rom.hold_effect(b.mon.item);
        std::array::from_fn(|k| {
            let mv = b.mon.moves[k];
            if mv == 0 {
                return false;
            }
            let power = rom.moves.get(mv as usize).map(|m| m.power).unwrap_or(0);
            (b.mon.status2 & status2::TORMENT != 0 && mv == b.last_move)
                || (b.disable.taunt_timer != 0 && power == 0)
                || (other.status3 & status3::IMPRISONED_OTHERS != 0 && other.mon.moves.contains(&mv))
                || (b.disable.encore_timer != 0 && b.disable.encored_move != mv)
                || (he == rom.known.he_choice_band && b.choiced_move != 0 && b.choiced_move != 0xffff && b.choiced_move != mv)
        })
    }

    pub fn read(mem: &impl GbaMem, a: &Addrs) -> BattleState {
        let party = foe_party(mem, a);
        let battle_struct = mem.read_u32(a.gBattleStruct);
        BattleState {
            me: read_battler(mem, a, 0),
            foe: read_battler(mem, a, 1),
            side_status: [mem.read_u16(a.gSideStatuses), mem.read_u16(a.gSideStatuses + 2)],
            weather: mem.read_u16(a.gBattleWeather),
            weather_duration: mem.read_u8(a.gWishFutureKnock + WFK_WEATHER_DURATION),
            battle_type: mem.read_u32(a.gBattleTypeFlags),
            trainer_a: mem.read_u16(a.gTrainerBattleOpponent_A),
            badges: badges(mem, a),
            foe_party_hp: party.iter().map(|p| p.1).collect(),
            foe_party_species: party.iter().map(|p| p.0).collect(),
            battlers_count: mem.read_u8(a.gBattlersCount),
            attacker: mem.read_u8(a.gBattlerAttacker),
            target: mem.read_u8(a.gBattlerTarget),
            current_move: mem.read_u16(a.gCurrentMove),
            move_damage: mem.read_u32(a.gBattleMoveDamage) as i32,
            crit_multiplier: mem.read_u8(a.gCritMultiplier),
            dynamic_power: mem.read_u16(a.gDynamicBasePower),
            dynamic_type: if battle_struct != 0 { mem.read_u8(battle_struct + STRUCT_DYNAMIC_MOVE_TYPE) } else { 0 },
            dmg_multiplier: mem.read_u8(a.gBattleScripting + SCRIPTING_DMG_MULTIPLIER),
        }
    }

    pub fn battler(&self, i: u8) -> &Battler {
        if i == 0 { &self.me } else { &self.foe }
    }
}
