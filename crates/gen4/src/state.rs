//! Reading the battle out of RAM: the battle application through the field system's process
//! chain (the battle structures live on the heap), the battlers, the parties, and the save data.

use crate::addrs::*;
use crate::mon::{MON_SIZE, Mon};
use crate::msg;
use crate::rom::Version;
use emu::nds::NdsMem;

/// Whether overlay `id` is loaded (the loaded-overlay table: 24 entries of {id, active}).
pub fn overlay_loaded(mem: &impl NdsMem, a: &Addrs, id: u32) -> bool {
    (0..24).any(|i| mem.read_u32(a.overlay_table + i * 8) == id && mem.read_u32(a.overlay_table + i * 8 + 4) != 0)
}

/// The running battle: its `BattleSystem` and `BattleContext` (0 until the battle has made it).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BattlePtrs {
    pub bs: u32,
    pub ctx: u32,
}

/// The battle application, if one is running: field system -> process manager -> its child,
/// which must be the battle's overlay with its data allocated.
pub fn battle_ptrs(mem: &impl NdsMem, a: &Addrs) -> Option<BattlePtrs> {
    if !overlay_loaded(mem, a, a.battle_overlay) {
        return None;
    }
    let fs = mem.read_u32(a.field_system);
    if !mem.is_ram(fs) {
        return None;
    }
    let pm = mem.read_u32(fs);
    if !mem.is_ram(pm) {
        return None;
    }
    let child = mem.read_u32(pm + APP_CHILD);
    if !mem.is_ram(child) || mem.read_u32(child + APP_OVERLAY_ID) != a.battle_overlay {
        return None;
    }
    let bs = mem.read_u32(child + APP_DATA);
    if !mem.is_ram(bs) {
        return None;
    }
    let ctx = mem.read_u32(bs + BS_CTX);
    Some(BattlePtrs { bs, ctx: if mem.is_ram(ctx) { ctx } else { 0 } })
}

/// The running battle's setup data (`FieldBattleDTO` / `BattleSetup`, the battle application's
/// arguments), from the battle's first frame on: what the field built for it.
pub fn battle_setup(mem: &impl NdsMem, a: &Addrs) -> Option<u32> {
    let fs = mem.read_u32(a.field_system);
    let pm = if mem.is_ram(fs) { mem.read_u32(fs) } else { 0 };
    let child = if mem.is_ram(pm) { mem.read_u32(pm + APP_CHILD) } else { 0 };
    if !mem.is_ram(child) || mem.read_u32(child + APP_OVERLAY_ID) != a.battle_overlay {
        return None;
    }
    let dto = mem.read_u32(child + APP_ARGS);
    mem.is_ram(dto).then_some(dto)
}

/// A battler's party in the setup data (0 the player, 1 the first opponent): the trainer's as the
/// game built it.
pub fn setup_party(mem: &impl NdsMem, a: &Addrs, dto: u32, battler: u32) -> Vec<Mon> {
    read_party(mem, a, mem.read_u32(dto + SETUP_PARTIES + battler * 4))
}

/// `BattleMon`: a battler as the battle keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BattleMon {
    pub species: u16,
    /// Attack, Defense, Speed, Sp.Atk, Sp.Def.
    pub stats: [u16; 5],
    pub moves: [u16; 4],
    pub ivs: u32,
    /// HP, Attack, Defense, Speed, Sp.Atk, Sp.Def, Accuracy, Evasion; 6 is neutral.
    pub stat_stages: [i8; 8],
    /// In 0.1 kg.
    pub weight: i32,
    pub types: [u8; 2],
    pub form: u8,
    pub ability: u8,
    pub pp: [u8; 4],
    pub pp_ups: [u8; 4],
    pub level: u8,
    pub friendship: u8,
    pub nickname: String,
    pub hp: i32,
    pub max_hp: u32,
    pub exp: u32,
    pub personality: u32,
    pub status: u32,
    pub status_volatile: u32,
    pub item: u16,
    pub times_damaged: u8,
    pub gender: u8,
    pub effects_mask: u32,
    /// `MoveEffectsData` (0x38 bytes).
    pub effects: Vec<u8>,
}

fn le16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

impl BattleMon {
    pub fn parse(b: &[u8]) -> BattleMon {
        let nick: Vec<u16> = (0..11).map(|i| le16(b, 0x36 + i * 2)).collect();
        BattleMon {
            species: le16(b, 0),
            stats: [le16(b, 2), le16(b, 4), le16(b, 6), le16(b, 8), le16(b, 10)],
            moves: [le16(b, 0x0C), le16(b, 0x0E), le16(b, 0x10), le16(b, 0x12)],
            ivs: le32(b, 0x14),
            stat_stages: std::array::from_fn(|i| b[0x18 + i] as i8),
            weight: le32(b, 0x20) as i32,
            types: [b[0x24], b[0x25]],
            form: b[0x26] & 0x1F,
            ability: b[0x27],
            pp: [b[0x2C], b[0x2D], b[0x2E], b[0x2F]],
            pp_ups: [b[0x30], b[0x31], b[0x32], b[0x33]],
            level: b[0x34],
            friendship: b[0x35],
            nickname: msg::decode(&nick),
            hp: le32(b, 0x4C) as i32,
            max_hp: le32(b, 0x50),
            exp: le32(b, 0x64),
            personality: le32(b, 0x68),
            status: le32(b, 0x6C),
            status_volatile: le32(b, 0x70),
            item: le16(b, 0x78),
            times_damaged: b[0x7C],
            gender: b[0x7E] & 0x0F,
            effects_mask: le32(b, 0x80),
            effects: b[0x88..0xC0].to_vec(),
        }
    }

    pub fn read(mem: &impl NdsMem, ctx: u32, battler: u32) -> BattleMon {
        Self::parse(&mem.read_bytes(ctx + CTX_BATTLE_MONS + battler * BATTLE_MON_SIZE, BATTLE_MON_SIZE as usize))
    }

    /// The `i`th 32-bit word of `MoveEffectsData` (0 and 1 are bitfields; 4 the Slow Start turn).
    pub fn effects_word(&self, i: usize) -> u32 {
        self.effects.get(i * 4..i * 4 + 4).map(|w| le32(w, 0)).unwrap_or(0)
    }
}

/// The battle as the damage formula and the strategy read it: both battlers and the conditions
/// around them.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub mons: [BattleMon; 2],
    pub field: u32,
    /// `fieldConditions.weatherTurns`: turns left of temporary weather.
    pub weather_turns: u32,
    /// Each side's conditions (the player's, the enemy's).
    pub sides: [u32; 2],
    pub total_turns: u32,
    /// `monSpeedValues` (0 before the first turn order).
    pub speeds: [u32; 2],
    pub battle_type: u32,
    pub roosting: [bool; 2],
    pub protecting: [bool; 2],
    /// The last move each battler used.
    pub prev_moves: [u16; 2],
    /// The move each battler is locked into (only meaningful while it is locked in).
    pub locked_moves: [u32; 2],
    /// The enemy battler's party slot.
    pub foe_slot: u8,
    /// What the game has worked out for the attack in progress.
    pub attacker: u32,
    pub move_cur: u16,
    pub move_power: u16,
    pub move_type: u8,
    pub power_mul: u16,
    pub critical_mul: i32,
    pub damage: i32,
}

impl Snapshot {
    pub fn read(mem: &impl NdsMem, p: BattlePtrs) -> Snapshot {
        let c = p.ctx;
        let turn = |b: u32| mem.read_u32(c + CTX_TURN_FLAGS + b * TURN_FLAGS_SIZE);
        Snapshot {
            mons: [BattleMon::read(mem, c, 0), BattleMon::read(mem, c, 1)],
            field: mem.read_u32(c + CTX_FIELD_CONDITIONS_MASK),
            weather_turns: mem.read_u32(c + CTX_FIELD_CONDITIONS),
            sides: [mem.read_u32(c + CTX_SIDE_CONDITIONS_MASK), mem.read_u32(c + CTX_SIDE_CONDITIONS_MASK + 4)],
            total_turns: mem.read_u32(c + CTX_TOTAL_TURNS),
            speeds: [mem.read_u32(c + CTX_MON_SPEED_VALUES), mem.read_u32(c + CTX_MON_SPEED_VALUES + 4)],
            battle_type: mem.read_u32(p.bs + BS_BATTLE_TYPE),
            roosting: [turn(0) & (1 << 6) != 0, turn(1) & (1 << 6) != 0],
            protecting: [turn(0) & (1 << 2) != 0, turn(1) & (1 << 2) != 0],
            prev_moves: [mem.read_u16(c + CTX_MOVE_PREV_BY_BATTLER), mem.read_u16(c + CTX_MOVE_PREV_BY_BATTLER + 2)],
            locked_moves: [mem.read_u32(c + CTX_MOVE_LOCKED_INTO), mem.read_u32(c + CTX_MOVE_LOCKED_INTO + 4)],
            foe_slot: mem.read_u8(c + CTX_SELECTED_PARTY_SLOT + 1),
            attacker: mem.read_u32(c + CTX_ATTACKER),
            move_cur: mem.read_u32(c + CTX_MOVE_CUR) as u16,
            move_power: mem.read_u32(c + CTX_MOVE_POWER) as u16,
            move_type: mem.read_u32(c + CTX_MOVE_TYPE) as u8,
            power_mul: mem.read_u32(c + CTX_POWER_MUL) as u16,
            critical_mul: mem.read_u32(c + CTX_CRITICAL_MUL) as i32,
            damage: mem.read_u32(c + CTX_DAMAGE) as i32,
        }
    }
}

/// The Pokémon of a `Party` struct.
pub fn read_party(mem: &impl NdsMem, a: &Addrs, party: u32) -> Vec<Mon> {
    if !mem.is_ram(party) {
        return Vec::new();
    }
    let n = mem.read_u32(party + PARTY_COUNT).min(6);
    (0..n).map(|i| Mon::read(&mem.read_bytes(party + PARTY_MONS + i * MON_SIZE as u32, MON_SIZE), a.mon_codec)).collect()
}

/// The battle's copy of a side's party (0 the player, 1 the opponent).
pub fn battle_party(mem: &impl NdsMem, a: &Addrs, bs: u32, side: u32) -> Vec<Mon> {
    read_party(mem, a, mem.read_u32(bs + BS_PARTIES + side * 4))
}

/// The save data in RAM: where its body starts, and the offsets of what the simulator reads.
pub struct SaveLayout {
    pub body: u32,
    /// `TrainerInfo` / `PlayerProfile`: name, ID, money, gender, language, badges, version.
    pub trainer_info: u32,
    pub party: u32,
    pub options: u32,
    pub badges: u32,
    pub kanto_badges: Option<u32>,
}

pub fn save_layout(version: Version) -> SaveLayout {
    if version.hgss() {
        SaveLayout { body: 0x10, trainer_info: 0x64, party: 0x90, options: 0x60, badges: 0x7E, kanto_badges: Some(0x83) }
    } else {
        SaveLayout { body: 0x14, trainer_info: 0x68, party: 0x98, options: 0x64, badges: 0x82, kanto_badges: None }
    }
}

/// The save data's body (where the save blocks start), or `None` before the game has loaded one.
pub fn save_body(mem: &impl NdsMem, a: &Addrs) -> Option<u32> {
    let p = mem.read_u32(a.save_data_ptr);
    mem.is_ram(p).then(|| p + save_layout(a.version).body)
}

/// The player's party as saved (outside battle the game keeps it here).
pub fn player_party(mem: &impl NdsMem, a: &Addrs) -> Vec<Mon> {
    match save_body(mem, a) {
        Some(body) => read_party(mem, a, body + save_layout(a.version).party),
        None => Vec::new(),
    }
}

/// The badges: (Sinnoh or Johto, Kanto).
pub fn badges(mem: &impl NdsMem, a: &Addrs) -> (u8, u8) {
    let l = save_layout(a.version);
    match save_body(mem, a) {
        Some(body) => (mem.read_u8(body + l.badges), l.kanto_badges.map(|k| mem.read_u8(body + k)).unwrap_or(0)),
        None => (0, 0),
    }
}
