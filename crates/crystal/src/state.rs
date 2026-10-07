//! A snapshot of the battle as the game holds it in WRAM.

use crate::addrs::Addrs;
use crate::charmap::decode_name;
use crate::symbols::Sym;
use emu::Mem;
use serde::Serialize;

pub const BATTLE_STRUCT_LENGTH: u16 = 32;
pub const PARTYMON_STRUCT_LENGTH: u16 = 48;

/// Status condition (the non-volatile one).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Status {
    None,
    Sleep(u8),
    Poison,
    Burn,
    Freeze,
    Paralysis,
}

impl Status {
    pub fn from_byte(b: u8) -> Status {
        if b & 0x07 != 0 {
            Status::Sleep(b & 0x07)
        } else if b & (1 << 6) != 0 {
            Status::Paralysis
        } else if b & (1 << 5) != 0 {
            Status::Freeze
        } else if b & (1 << 4) != 0 {
            Status::Burn
        } else if b & (1 << 3) != 0 {
            Status::Poison
        } else {
            Status::None
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Status::None => "none",
            Status::Sleep(_) => "slp",
            Status::Poison => "psn",
            Status::Burn => "brn",
            Status::Freeze => "frz",
            Status::Paralysis => "par",
        }
    }
}

/// One side's battle struct (`wBattleMon` / `wEnemyMon`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BattleMon {
    pub species: u8,
    pub item: u8,
    pub moves: [u8; 4],
    pub dvs: [u8; 2],
    /// Low six bits: PP left. High two bits: PP Ups.
    pub pp: [u8; 4],
    pub happiness: u8,
    pub level: u8,
    pub status: u8,
    pub hp: u16,
    pub max_hp: u16,
    /// Attack, Defense, Speed, Special Attack, Special Defense, as the game currently uses them
    /// (stat stages, badge boosts, burn and paralysis applied).
    pub stats: [u16; 5],
    pub types: [u8; 2],
}

impl BattleMon {
    pub fn read(emu: &impl Mem, at: Sym) -> BattleMon {
        let b = emu.read_bytes(at.bank, at.addr, BATTLE_STRUCT_LENGTH as usize);
        let w = |i: usize| u16::from_be_bytes([b[i], b[i + 1]]);
        BattleMon {
            species: b[0],
            item: b[1],
            moves: [b[2], b[3], b[4], b[5]],
            dvs: [b[6], b[7]],
            pp: [b[8], b[9], b[10], b[11]],
            happiness: b[12],
            level: b[13],
            status: b[14],
            hp: w(16),
            max_hp: w(18),
            stats: [w(20), w(22), w(24), w(26), w(28)],
            types: [b[30], b[31]],
        }
    }

    pub fn status(&self) -> Status {
        Status::from_byte(self.status)
    }

    pub fn pp_left(&self, slot: usize) -> u8 {
        self.pp[slot] & 0x3f
    }

    pub fn move_slot(&self, id: u8) -> Option<usize> {
        self.moves.iter().position(|&m| m == id && id != 0)
    }
}

/// Everything about one side beyond the battle struct.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Side {
    pub mon: BattleMon,
    pub nickname: String,
    /// Attack, Defense, Speed, Sp.Atk, Sp.Def, Accuracy, Evasion; 7 is neutral (1..=13).
    pub stat_levels: [u8; 7],
    pub substatus: [u8; 5],
    pub confuse_count: u8,
    pub toxic_count: u8,
    pub disable_count: u8,
    pub encore_count: u8,
    pub screens: u8,
    pub safeguard_count: u8,
    pub light_screen_count: u8,
    pub reflect_count: u8,
    /// Turns left held by the other side's Wrap, Bind, Fire Spin, Clamp or Whirlpool.
    pub wrap_count: u8,
    /// Unmodified Attack, Defense, Speed, Sp.Atk, Sp.Def (what a critical hit may fall back to).
    pub base_stats: [u16; 5],
    pub last_move: u8,
    pub turns_taken: u8,
}

pub mod substatus {
    // (byte index into Side::substatus, bit)
    pub const CURSE: (usize, u8) = (0, 1);
    pub const PROTECT: (usize, u8) = (0, 2);
    pub const IDENTIFIED: (usize, u8) = (0, 3);
    pub const PERISH: (usize, u8) = (0, 4);
    pub const ENDURE: (usize, u8) = (0, 5);
    pub const ROLLOUT: (usize, u8) = (0, 6);
    pub const IN_LOVE: (usize, u8) = (0, 7);
    pub const NIGHTMARE: (usize, u8) = (0, 0);
    pub const CURLED: (usize, u8) = (1, 0);
    pub const BIDE: (usize, u8) = (2, 0);
    pub const RAMPAGE: (usize, u8) = (2, 1);
    pub const IN_LOOP: (usize, u8) = (2, 2);
    pub const FLINCHED: (usize, u8) = (2, 3);
    pub const CHARGED: (usize, u8) = (2, 4);
    pub const UNDERGROUND: (usize, u8) = (2, 5);
    pub const FLYING: (usize, u8) = (2, 6);
    pub const CONFUSED: (usize, u8) = (2, 7);
    pub const X_ACCURACY: (usize, u8) = (3, 0);
    pub const MIST: (usize, u8) = (3, 1);
    pub const FOCUS_ENERGY: (usize, u8) = (3, 2);
    pub const SUBSTITUTE: (usize, u8) = (3, 4);
    pub const RECHARGE: (usize, u8) = (3, 5);
    pub const RAGE: (usize, u8) = (3, 6);
    pub const LEECH_SEED: (usize, u8) = (3, 7);
    pub const TOXIC: (usize, u8) = (4, 0);
    pub const TRANSFORMED: (usize, u8) = (4, 3);
    pub const ENCORED: (usize, u8) = (4, 4);
    pub const LOCK_ON: (usize, u8) = (4, 5);
    pub const DESTINY_BOND: (usize, u8) = (4, 6);
    pub const CANT_RUN: (usize, u8) = (4, 7);
}

pub mod screens {
    pub const SPIKES: u8 = 0;
    pub const SAFEGUARD: u8 = 2;
    pub const LIGHT_SCREEN: u8 = 3;
    pub const REFLECT: u8 = 4;
}

impl Side {
    pub fn has(&self, flag: (usize, u8)) -> bool {
        self.substatus[flag.0] & (1 << flag.1) != 0
    }

    pub fn has_screen(&self, bit: u8) -> bool {
        self.screens & (1 << bit) != 0
    }

    /// Stat stage as -6..=+6. Index as in `stat_levels`.
    pub fn stage(&self, i: usize) -> i8 {
        self.stat_levels[i] as i8 - 7
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Weather {
    None,
    Rain,
    Sun,
    Sandstorm,
}

/// A party member as stored in the party struct (for `inspect` and for fixtures).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PartyMon {
    pub species: u8,
    pub item: u8,
    pub moves: [u8; 4],
    pub pp: [u8; 4],
    pub dvs: [u8; 2],
    pub happiness: u8,
    pub level: u8,
    pub status: u8,
    pub hp: u16,
    pub max_hp: u16,
    pub stats: [u16; 5],
}

impl PartyMon {
    pub fn read(emu: &impl Mem, at: Sym) -> PartyMon {
        let b = emu.read_bytes(at.bank, at.addr, PARTYMON_STRUCT_LENGTH as usize);
        let w = |i: usize| u16::from_be_bytes([b[i], b[i + 1]]);
        PartyMon {
            species: b[0],
            item: b[1],
            moves: [b[2], b[3], b[4], b[5]],
            dvs: [b[21], b[22]],
            pp: [b[23], b[24], b[25], b[26]],
            happiness: b[27],
            level: b[31],
            status: b[32],
            hp: w(34),
            max_hp: w(36),
            stats: [w(38), w(40), w(42), w(44), w(46)],
        }
    }
}

/// Everything the strategy and the logs need, read at a decision point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BattleState {
    pub me: Side,
    pub foe: Side,
    pub weather: Weather,
    pub weather_count: u8,
    pub battle_mode: u8,
    pub battle_result: u8,
    pub battle_ended: bool,
    pub turn_counter: u16,
    /// Party slot of the enemy mon on the field.
    pub foe_slot: u8,
    pub foe_party_count: u8,
    pub foe_party_hp: Vec<u16>,
    pub foe_party_species: Vec<u8>,
    pub trainer_class: u8,
    pub trainer_id: u8,
    pub johto_badges: u8,
    pub kanto_badges: u8,
}

fn read_side(emu: &impl Mem, a: &Addrs, player: bool) -> Side {
    let (mon, nick, levels, sub, confuse, toxic, disable, encore, screens, counts, wrap, base, last, turns) = if player {
        (
            a.wBattleMon,
            a.wBattleMonNickname,
            a.wPlayerStatLevels,
            a.wPlayerSubStatus1,
            a.wPlayerConfuseCount,
            a.wPlayerToxicCount,
            a.wPlayerDisableCount,
            a.wPlayerEncoreCount,
            a.wPlayerScreens,
            a.wPlayerSafeguardCount,
            a.wPlayerWrapCount,
            a.wPlayerAttack,
            a.wLastPlayerMove,
            a.wPlayerTurnsTaken,
        )
    } else {
        (
            a.wEnemyMon,
            a.wEnemyMonNickname,
            a.wEnemyStatLevels,
            a.wEnemySubStatus1,
            a.wEnemyConfuseCount,
            a.wEnemyToxicCount,
            a.wEnemyDisableCount,
            a.wPlayerEncoreCount.offset(8),
            a.wEnemyScreens,
            a.wEnemySafeguardCount,
            a.wEnemyWrapCount,
            a.wEnemyAttack,
            a.wLastEnemyMove,
            a.wEnemyTurnsTaken,
        )
    };
    let r = |s: Sym| emu.read(s.bank, s.addr);
    let lv = emu.read_bytes(levels.bank, levels.addr, 7);
    let sb = emu.read_bytes(sub.bank, sub.addr, 5);
    let bs = emu.read_bytes(base.bank, base.addr, 10);
    let w = |i: usize| u16::from_be_bytes([bs[i], bs[i + 1]]);
    Side {
        mon: BattleMon::read(emu, mon),
        nickname: decode_name(&emu.read_bytes(nick.bank, nick.addr, 11)),
        stat_levels: [lv[0], lv[1], lv[2], lv[3], lv[4], lv[5], lv[6]],
        substatus: [sb[0], sb[1], sb[2], sb[3], sb[4]],
        confuse_count: r(confuse),
        toxic_count: r(toxic),
        disable_count: r(disable),
        encore_count: r(encore),
        screens: r(screens),
        safeguard_count: r(counts),
        light_screen_count: r(counts.offset(1)),
        reflect_count: r(counts.offset(2)),
        wrap_count: r(wrap),
        base_stats: [w(0), w(2), w(4), w(6), w(8)],
        last_move: r(last),
        turns_taken: r(turns),
    }
}

impl BattleState {
    pub fn read(emu: &impl Mem, a: &Addrs) -> BattleState {
        let r = |s: Sym| emu.read(s.bank, s.addr);
        let count = r(a.wOTPartyCount).min(6);
        let foe_party_hp = (0..count as u16)
            .map(|i| {
                let hp = a.wOTPartyMon1.offset(i * PARTYMON_STRUCT_LENGTH + 34);
                u16::from_be_bytes([r(hp), r(hp.offset(1))])
            })
            .collect();
        let foe_party_species = (0..count as u16).map(|i| r(a.wOTPartySpecies.offset(i))).collect();
        BattleState {
            me: read_side(emu, a, true),
            foe: read_side(emu, a, false),
            weather: match r(a.wBattleWeather) {
                1 => Weather::Rain,
                2 => Weather::Sun,
                3 => Weather::Sandstorm,
                _ => Weather::None,
            },
            weather_count: r(a.wWeatherCount),
            battle_mode: r(a.wBattleMode),
            battle_result: r(a.wBattleResult),
            battle_ended: r(a.wBattleEnded) != 0,
            turn_counter: u16::from_be_bytes([r(a.wBattleTurnCounter), r(a.wBattleTurnCounter.offset(1))]),
            foe_slot: r(a.wCurOTMon),
            foe_party_count: count,
            foe_party_hp,
            foe_party_species,
            trainer_class: r(a.wOtherTrainerClass),
            trainer_id: r(a.wOtherTrainerID),
            johto_badges: r(a.wJohtoBadges),
            kanto_badges: r(a.wKantoBadges),
        }
    }

    /// Weather as the game encodes it in `wBattleWeather`.
    pub fn weather_byte(&self) -> u8 {
        match self.weather {
            Weather::None => 0,
            Weather::Rain => 1,
            Weather::Sun => 2,
            Weather::Sandstorm => 3,
        }
    }
}
