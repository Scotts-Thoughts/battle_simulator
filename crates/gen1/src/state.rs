//! A snapshot of the battle as the game holds it in WRAM.

use crate::addrs::Addrs;
use crystal::charmap::decode_name;
use crystal::symbols::Sym;
use emu::Mem;
use serde::Serialize;

pub const BATTLE_STRUCT_LENGTH: u16 = 29;
pub const PARTYMON_STRUCT_LENGTH: u16 = 44;
pub const NAME_LENGTH: u16 = 11;

/// One side's battle struct (`wBattleMon` / `wEnemyMon`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BattleMon {
    pub species: u8,
    pub hp: u16,
    /// Party position (the player's) or box level.
    pub party_pos: u8,
    pub status: u8,
    pub types: [u8; 2],
    pub catch_rate: u8,
    pub moves: [u8; 4],
    pub dvs: [u8; 2],
    pub level: u8,
    pub max_hp: u16,
    /// Attack, Defense, Speed, Special, as the game currently uses them (stat stages, badge
    /// boosts, burn and paralysis applied).
    pub stats: [u16; 4],
    /// Low six bits: PP left. High two bits: PP Ups.
    pub pp: [u8; 4],
}

impl BattleMon {
    pub fn read(mem: &impl Mem, at: Sym) -> BattleMon {
        let b = mem.read_bytes(at.bank, at.addr, BATTLE_STRUCT_LENGTH as usize);
        let w = |i: usize| u16::from_be_bytes([b[i], b[i + 1]]);
        BattleMon {
            species: b[0],
            hp: w(1),
            party_pos: b[3],
            status: b[4],
            types: [b[5], b[6]],
            catch_rate: b[7],
            moves: [b[8], b[9], b[10], b[11]],
            dvs: [b[12], b[13]],
            level: b[14],
            max_hp: w(15),
            stats: [w(17), w(19), w(21), w(23)],
            pp: [b[25], b[26], b[27], b[28]],
        }
    }

    pub fn status(&self) -> crystal::state::Status {
        crystal::state::Status::from_byte(self.status)
    }

    pub fn move_slot(&self, id: u8) -> Option<usize> {
        self.moves.iter().position(|&m| m == id && id != 0)
    }
}

/// Battle status bits: (byte index into `Side::status`, bit).
pub mod status {
    pub const STORING_ENERGY: (usize, u8) = (0, 0);
    pub const THRASHING_ABOUT: (usize, u8) = (0, 1);
    pub const ATTACKING_MULTIPLE_TIMES: (usize, u8) = (0, 2);
    pub const FLINCHED: (usize, u8) = (0, 3);
    pub const CHARGING_UP: (usize, u8) = (0, 4);
    pub const USING_TRAPPING_MOVE: (usize, u8) = (0, 5);
    pub const INVULNERABLE: (usize, u8) = (0, 6);
    pub const CONFUSED: (usize, u8) = (0, 7);
    pub const USING_X_ACCURACY: (usize, u8) = (1, 0);
    pub const PROTECTED_BY_MIST: (usize, u8) = (1, 1);
    pub const GETTING_PUMPED: (usize, u8) = (1, 2);
    pub const HAS_SUBSTITUTE_UP: (usize, u8) = (1, 4);
    pub const NEEDS_TO_RECHARGE: (usize, u8) = (1, 5);
    pub const USING_RAGE: (usize, u8) = (1, 6);
    pub const SEEDED: (usize, u8) = (1, 7);
    pub const BADLY_POISONED: (usize, u8) = (2, 0);
    pub const HAS_LIGHT_SCREEN_UP: (usize, u8) = (2, 1);
    pub const HAS_REFLECT_UP: (usize, u8) = (2, 2);
    pub const TRANSFORMED: (usize, u8) = (2, 3);
}

/// Everything about one side beyond the battle struct.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Side {
    pub mon: BattleMon,
    pub nickname: String,
    /// Attack, Defense, Speed, Special, Accuracy, Evasion; 7 is neutral (1..=13).
    pub stat_mods: [u8; 6],
    /// `w*BattleStatus1..3`.
    pub status: [u8; 3],
    pub confused_counter: u8,
    pub toxic_counter: u8,
    /// High nibble: which move is disabled (1-4); low nibble: turns left.
    pub disabled_move: u8,
    pub substitute_hp: u8,
    /// The move chosen this turn.
    pub selected_move: u8,
    /// The last move this side used (for Mirror Move; 0 after switching or while asleep/frozen).
    pub used_move: u8,
    /// The move struct as loaded for the move in progress: id, effect, power, type, accuracy, PP.
    pub move_struct: [u8; 6],
}

impl Side {
    pub fn has(&self, flag: (usize, u8)) -> bool {
        self.status[flag.0] & (1 << flag.1) != 0
    }

    /// Stat stage as -6..=+6 (index as in `stat_mods`).
    pub fn stage(&self, i: usize) -> i8 {
        self.stat_mods[i] as i8 - 7
    }

    /// The disabled move slot (0-3), if a move is disabled.
    pub fn disabled_slot(&self) -> Option<usize> {
        let slot = self.disabled_move >> 4;
        (slot != 0 && self.disabled_move & 0xf != 0).then(|| slot as usize - 1)
    }
}

/// A party member as stored in the party struct.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PartyMon {
    pub species: u8,
    pub hp: u16,
    pub status: u8,
    pub types: [u8; 2],
    pub moves: [u8; 4],
    pub dvs: [u8; 2],
    pub pp: [u8; 4],
    pub level: u8,
    pub max_hp: u16,
    /// Attack, Defense, Speed, Special.
    pub stats: [u16; 4],
}

impl PartyMon {
    pub fn read(mem: &impl Mem, at: Sym) -> PartyMon {
        let b = mem.read_bytes(at.bank, at.addr, PARTYMON_STRUCT_LENGTH as usize);
        let w = |i: usize| u16::from_be_bytes([b[i], b[i + 1]]);
        PartyMon {
            species: b[0],
            hp: w(1),
            status: b[4],
            types: [b[5], b[6]],
            moves: [b[8], b[9], b[10], b[11]],
            dvs: [b[27], b[28]],
            pp: [b[29], b[30], b[31], b[32]],
            level: b[33],
            max_hp: w(34),
            stats: [w(36), w(38), w(40), w(42)],
        }
    }
}

/// Everything the strategy, the logs and the damage calculator need, read at a decision point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BattleState {
    pub me: Side,
    pub foe: Side,
    pub is_in_battle: u8,
    pub battle_type: u8,
    /// Party slot of the enemy mon on the field.
    pub foe_slot: u8,
    pub foe_party_count: u8,
    pub foe_party_hp: Vec<u16>,
    pub foe_party_species: Vec<u8>,
    /// Party slot of my mon on the field, and its party struct's stats (what a critical hit uses).
    pub my_slot: u8,
    pub my_party_stats: [u16; 4],
    pub trainer_class: u8,
    pub trainer_no: u8,
    pub badges: u8,
    pub turn_counter: u16,
}

fn read_side(mem: &impl Mem, a: &Addrs, player: bool) -> Side {
    let (mon, nick, mods, status, confused, toxic, disabled, sub, selected, used, mv) = if player {
        (
            a.wBattleMon,
            a.wBattleMonNick,
            a.wPlayerMonStatMods,
            a.wPlayerBattleStatus1,
            a.wPlayerConfusedCounter,
            a.wPlayerToxicCounter,
            a.wPlayerDisabledMove,
            a.wPlayerSubstituteHP,
            a.wPlayerSelectedMove,
            a.wPlayerUsedMove,
            a.wPlayerMoveNum,
        )
    } else {
        (
            a.wEnemyMon,
            a.wEnemyMonNick,
            a.wEnemyMonStatMods,
            a.wEnemyBattleStatus1,
            a.wEnemyConfusedCounter,
            a.wEnemyToxicCounter,
            a.wEnemyDisabledMove,
            a.wEnemySubstituteHP,
            a.wEnemySelectedMove,
            a.wEnemyUsedMove,
            a.wEnemyMoveNum,
        )
    };
    let r = |s: Sym| mem.read(s.bank, s.addr);
    let m = mem.read_bytes(mods.bank, mods.addr, 6);
    let st = mem.read_bytes(status.bank, status.addr, 3);
    let ms = mem.read_bytes(mv.bank, mv.addr, 6);
    Side {
        mon: BattleMon::read(mem, mon),
        nickname: decode_name(&mem.read_bytes(nick.bank, nick.addr, NAME_LENGTH as usize)),
        stat_mods: [m[0], m[1], m[2], m[3], m[4], m[5]],
        status: [st[0], st[1], st[2]],
        confused_counter: r(confused),
        toxic_counter: r(toxic),
        disabled_move: r(disabled),
        substitute_hp: r(sub),
        selected_move: r(selected),
        used_move: r(used),
        move_struct: [ms[0], ms[1], ms[2], ms[3], ms[4], ms[5]],
    }
}

/// Enemy mons with HP left: the party structs for the others, live HP for the one out.
pub fn foes_left(mem: &impl Mem, a: &Addrs) -> (u8, u8) {
    let count = mem.read(a.wEnemyPartyCount.bank, a.wEnemyPartyCount.addr).min(6);
    let cur = mem.read(a.wEnemyMonPartyPos.bank, a.wEnemyMonPartyPos.addr);
    let live = mem.read_u16_be(a.wEnemyMon.bank, a.wEnemyMon.addr + 1);
    let mut left = 0;
    for i in 0..count {
        let hp = if i == cur {
            live
        } else {
            let at = a.wEnemyMon1.offset(i as u16 * PARTYMON_STRUCT_LENGTH + 1);
            mem.read_u16_be(at.bank, at.addr)
        };
        if hp > 0 {
            left += 1;
        }
    }
    (left, count)
}

impl BattleState {
    pub fn read(mem: &impl Mem, a: &Addrs) -> BattleState {
        let r = |s: Sym| mem.read(s.bank, s.addr);
        let count = r(a.wEnemyPartyCount).min(6);
        let foe_slot = r(a.wEnemyMonPartyPos);
        let foe_party_hp = (0..count as u16)
            .map(|i| {
                if i as u8 == foe_slot {
                    mem.read_u16_be(a.wEnemyMon.bank, a.wEnemyMon.addr + 1)
                } else {
                    let at = a.wEnemyMon1.offset(i * PARTYMON_STRUCT_LENGTH + 1);
                    mem.read_u16_be(at.bank, at.addr)
                }
            })
            .collect();
        let foe_party_species = (0..count as u16).map(|i| r(a.wEnemyPartySpecies.offset(i))).collect();
        let my_slot = r(a.wPlayerMonNumber).min(5);
        let mine = PartyMon::read(mem, a.wPartyMon1.offset(my_slot as u16 * PARTYMON_STRUCT_LENGTH));
        BattleState {
            me: read_side(mem, a, true),
            foe: read_side(mem, a, false),
            is_in_battle: r(a.wIsInBattle),
            battle_type: r(a.wBattleType),
            foe_slot,
            foe_party_count: count,
            foe_party_hp,
            foe_party_species,
            my_slot,
            my_party_stats: mine.stats,
            trainer_class: r(a.wTrainerClass),
            trainer_no: r(a.wTrainerNo),
            badges: r(a.wObtainedBadges),
            // Builds without the stp turn counter: 0 (the simulator counts turns on the host).
            turn_counter: a.wStatsBattleTurns.map_or(0, |t| u16::from_be_bytes([r(t), r(t.offset(1))])),
        }
    }
}
