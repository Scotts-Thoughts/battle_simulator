//! Test fixtures without playing the game (Generation 4): continue a battery save (or start a new
//! game), give the player a party built to order, and start a trainer battle.
//!
//! The battle is started the way a trainer who spots the player starts one. The field calls its
//! trainer-sight check (`FieldSystem_CheckForTrainersWantingBattle` / `TryGetSeenByNpcTrainers`)
//! on every frame the player is free to act; for one frame that check is replaced by a stub making
//! the calls `Encounter_NewVsTrainer` / `SetupAndStartTrainerBattle` make for a single battle (the
//! battle's setup data, the trainer's party, the encounter task), and returning TRUE as if a
//! trainer had seen the player. So the game builds the trainer's party itself. The original code
//! is back in place before the state is saved.

use crate::addrs::*;
use crate::mon::{self, MON_SIZE, NewMon};
use crate::msg::{CHAR_EOS, code_of};
use crate::rom::RomData;
use crate::state::{save_body, save_layout};
use crate::syms::Syms;
use anyhow::{Context, Result, bail};
use emu::Buttons;
use emu::nds::{Nds, NdsMem};

/// `FieldSystem`: the running field task (the same in both games; the stub also reads the save
/// data pointer at +0x0C).
const FS_TASK: u32 = 0x10;
/// `FieldProcessManager`: the field map application while the overworld runs.
const PM_PARENT: u32 = 0x00;
/// `FieldTask`: the task it was called from (the field system points at the newest), its function.
const TASK_PREV: u32 = 0x00;
const TASK_FUNC: u32 = 0x04;
/// `TrainerInfo` / `PlayerProfile`.
const INFO_ID: u32 = 0x10;
const INFO_GENDER: u32 = 0x18;
const INFO_LANGUAGE: u32 = 0x19;
const INFO_VERSION: u32 = 0x1C;

/// The new-game intros (Rowan's speech in Platinum, Oak's in HeartGold/SoulSilver: the info
/// menu, the naming screens); both keep their state at +0x0C of their data.
const PLATINUM_INTRO_OVERLAY: u32 = 73;
const HGSS_INTRO_OVERLAY: u32 = 53;
const INTRO_STATE: u32 = 0x0C;

/// `MON_CONDITION_*`.
pub mod condition {
    pub const SLEEP: u32 = 0x07;
    pub const POISON: u32 = 1 << 3;
    pub const BURN: u32 = 1 << 4;
    pub const FREEZE: u32 = 1 << 5;
    pub const PARALYSIS: u32 = 1 << 6;
    pub const TOXIC: u32 = 1 << 7;
}

/// One party member to build.
#[derive(Clone, Debug)]
pub struct MonSpec {
    pub species: u16,
    pub level: u8,
    pub moves: [u16; 4],
    pub item: u16,
    /// Current HP (default: full).
    pub hp: Option<u16>,
    /// `MON_CONDITION_*` bits (default 0).
    pub status: u32,
}

impl MonSpec {
    /// Parse `SPECIES:LEVEL:Move1,Move2,...[:ITEM[:HP[:STATUS]]]`, e.g.
    /// `Infernape:40:Flamethrower,Close Combat:Leftovers`. STATUS is psn, tox, brn, par, frz or slp.
    pub fn parse(text: &str, rom: &RomData) -> Result<MonSpec> {
        let parts: Vec<&str> = text.split(':').collect();
        if parts.len() < 3 {
            bail!("expected SPECIES:LEVEL:MOVE,MOVE,...[:ITEM[:HP[:STATUS]]], got `{text}`");
        }
        let Some(species) = rom.find_species(parts[0]) else { bail!("unknown species `{}`", parts[0]) };
        let level: u8 = parts[1].trim().parse()?;
        if !(1..=100).contains(&level) {
            bail!("level must be 1-100");
        }
        let mut moves = [0u16; 4];
        for (i, m) in parts[2].split(',').filter(|s| !s.trim().is_empty()).enumerate() {
            if i >= 4 {
                bail!("at most four moves");
            }
            let Some(mv) = rom.find_move(m.trim()) else { bail!("unknown move `{}`", m.trim()) };
            moves[i] = mv.id;
        }
        let item = match parts.get(3).map(|s| s.trim()) {
            Some(s) if !s.is_empty() => match rom.find_item(s) {
                Some(i) => i.id,
                None => bail!("unknown item `{s}`"),
            },
            _ => 0,
        };
        let hp = match parts.get(4).map(|s| s.trim()) {
            Some(s) if !s.is_empty() => Some(s.parse::<u16>()?),
            _ => None,
        };
        let status = match parts.get(5).map(|s| s.trim().to_ascii_lowercase()) {
            None => 0,
            Some(s) => match s.as_str() {
                "" | "none" => 0,
                "psn" => condition::POISON,
                "tox" => condition::TOXIC,
                "brn" => condition::BURN,
                "frz" => condition::FREEZE,
                "par" => condition::PARALYSIS,
                "slp" => 3,
                other => bail!("unknown status `{other}` (psn, tox, brn, par, frz, slp)"),
            },
        };
        Ok(MonSpec { species, level, moves, item, hp, status })
    }
}

/// The functions the trainer-battle stub calls, and the check it stands in for.
struct StubTargets {
    hook: crate::syms::Sym,
    setup_new: u32,
    setup_init: u32,
    trainer_init: u32,
    effect: u32,
    bgm: u32,
    new_encounter: u32,
    encounter_task: u32,
    create_task: u32,
}

impl StubTargets {
    fn resolve(syms: &Syms) -> Result<StubTargets> {
        let pick = |names: &[&str]| {
            names.iter().find_map(|n| syms.get(n)).with_context(|| format!("the symbol list has none of {}", names.join(", ")))
        };
        Ok(StubTargets {
            // The stp Platinum build's decomp still calls the sight check `sub_02067A84`.
            hook: pick(&["FieldSystem_CheckForTrainersWantingBattle", "sub_02067A84", "TryGetSeenByNpcTrainers"])?,
            setup_new: pick(&["FieldBattleDTO_New", "BattleSetup_New"])?.addr,
            setup_init: pick(&["FieldBattleDTO_Init", "BattleSetup_InitFromFieldSystem"])?.addr,
            trainer_init: pick(&["Trainer_Encounter", "EnemyTrainerSet_Init"])?.addr,
            effect: pick(&["EncEffects_CutInEffect", "BattleSetup_GetWildTransitionEffect"])?.addr,
            bgm: pick(&["EncEffects_BGM", "BattleSetup_GetWildBattleMusic"])?.addr,
            new_encounter: pick(&["NewEncounter", "Encounter_New"])?.addr,
            encounter_task: pick(&["FieldTask_Encounter", "Task_StartEncounter"])?.addr,
            create_task: pick(&["FieldSystem_CreateTask"])?.addr,
        })
    }
}

/// The stub (Thumb) that stands in for the trainer-sight check at `at`, for trainer `trainer`:
///
/// ```text
/// dto = FieldBattleDTO_New(HEAP_ID_FIELD2, BATTLE_TYPE_TRAINER);
/// FieldBattleDTO_Init(dto, fieldSystem);
/// dto->trainerIDs[1] = trainer;
/// Trainer_Encounter(dto, fieldSystem->saveData, HEAP_ID_FIELD2);
/// encounter = NewEncounter(dto, EncEffects_CutInEffect(dto), EncEffects_BGM(dto), NULL);
/// FieldSystem_CreateTask(fieldSystem, FieldTask_Encounter, encounter);
/// return TRUE;
/// ```
///
/// (HeartGold/SoulSilver: the same with their names.) Calls go through `blx` on addresses with the
/// Thumb bit, so their distance does not matter.
fn trainer_battle_stub(at: u32, t: &StubTargets, trainer: u16) -> Vec<u8> {
    enum Op {
        H(u16),
        /// `ldr rN, [pc, #...]` of a literal.
        Lit(u16, u32),
    }
    use Op::{H, Lit};
    let ops = [
        H(0xB570), // push {r4-r6, lr}
        H(0x1C05), // adds r5, r0, #0: the field system
        H(0x200B), // movs r0, #11: HEAP_ID_FIELD2 (HEAP_ID_FIELD in HeartGold)
        H(0x2101), // movs r1, #1: BATTLE_TYPE_TRAINER
        Lit(3, t.setup_new),
        H(0x4798), // blx r3
        H(0x1C04), // adds r4, r0, #0: the setup data
        H(0x1C29), // adds r1, r5, #0
        Lit(3, t.setup_init),
        H(0x4798),
        Lit(0, trainer as u32),
        H(0x61E0), // str r0, [r4, #0x1C]: trainerIDs[1]
        H(0x1C20), // adds r0, r4, #0
        H(0x68E9), // ldr r1, [r5, #0x0C]: the save data
        H(0x220B), // movs r2, #11
        Lit(3, t.trainer_init),
        H(0x4798),
        H(0x1C20),
        Lit(3, t.effect),
        H(0x4798),
        H(0x1C06), // adds r6, r0, #0: the transition effect
        H(0x1C20),
        Lit(3, t.bgm),
        H(0x4798),
        H(0x1C02), // adds r2, r0, #0: the music
        H(0x1C31), // adds r1, r6, #0
        H(0x1C20),
        H(0x2300), // movs r3, #0: no result pointer
        Lit(6, t.new_encounter),
        H(0x47B0), // blx r6
        H(0x1C02), // adds r2, r0, #0: the encounter
        H(0x1C28), // adds r0, r5, #0
        Lit(1, t.encounter_task),
        Lit(3, t.create_task),
        H(0x4798),
        H(0x2001), // movs r0, #1: TRUE
        H(0xBD70), // pop {r4-r6, pc}
    ];
    let literals: Vec<u32> = ops.iter().filter_map(|o| if let Lit(_, v) = o { Some(*v) } else { None }).collect();
    let mut pool = at + ops.len() as u32 * 2;
    let pad = !pool.is_multiple_of(4);
    if pad {
        pool += 2;
    }
    let mut out = Vec::new();
    let mut k = 0u32;
    for (i, op) in ops.iter().enumerate() {
        let hw = match op {
            H(h) => *h,
            Lit(r, _) => {
                let pc = at + 2 * i as u32;
                let offset = pool + 4 * k - ((pc + 4) & !3);
                k += 1;
                assert!(offset.is_multiple_of(4) && offset / 4 < 256);
                0x4800 | r << 8 | (offset / 4) as u16
            }
        };
        out.extend_from_slice(&hw.to_le_bytes());
    }
    if pad {
        out.extend_from_slice(&0x46C0u16.to_le_bytes()); // nop
    }
    for v in literals {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// Frames in a row the player must be free to act before [`FixtureBuilder::continue_game`] stops.
pub const CONTINUE_STEADY_FRAMES: u64 = 120;

pub struct FixtureBuilder<'a> {
    pub nds: &'a mut Nds,
    pub addrs: &'a Addrs,
    pub rom: &'a RomData,
    pub syms: &'a Syms,
    pub verbose: bool,
}

impl FixtureBuilder<'_> {
    fn field_system(&self) -> Option<u32> {
        let fs = self.nds.read_u32(self.addrs.field_system);
        self.nds.is_ram(fs).then_some(fs)
    }

    /// The player stands in the overworld and can act: the field map runs, with no other
    /// application (battle, menu) on top and no field task (script, menu, transition) running.
    pub fn controllable(&self) -> bool {
        let Some(fs) = self.field_system() else { return false };
        let pm = self.nds.read_u32(fs);
        self.nds.is_ram(pm)
            && self.nds.is_ram(self.nds.read_u32(pm + PM_PARENT))
            && self.nds.read_u32(pm + APP_CHILD) == 0
            && self.nds.read_u32(fs + FS_TASK) == 0
    }

    /// The game's main application (`sApplication` / `_02111868`): its overlay (as its template
    /// names it) and its data.
    fn main_app(&self) -> Option<(u32, u32)> {
        let s = self.syms.get("sApplication").or_else(|| self.syms.get("_02111868"))?;
        let app = self.nds.read_u32(s.addr + 4);
        self.nds.is_ram(app).then(|| (self.nds.read_u32(app + APP_OVERLAY_ID), self.nds.read_u32(app + APP_DATA)))
    }

    /// Where a new game's intro is, for [`Self::intro_press`]: (its state, whether a naming screen
    /// runs on top of it), or `None` outside an intro this knows.
    fn intro_state(&self) -> Option<(u32, bool)> {
        let (overlay, data) = self.main_app()?;
        let hgss = self.addrs.version.hgss();
        if overlay != if hgss { HGSS_INTRO_OVERLAY } else { PLATINUM_INTRO_OVERLAY } || !self.nds.is_ram(data) {
            return None;
        }
        // Platinum runs its naming screens on top of the intro (+0x14).
        let naming = !hgss && self.nds.read_u32(data + 0x14) != 0;
        Some((self.nds.read_u32(data + INTRO_STATE), naming))
    }

    /// What to press in a new game's intro, `pulses` presses into its current state. A, except:
    /// Platinum's info menu (state 7: DOWN to "No info needed", then A), Rowan's Poké Ball (state
    /// 47: a touch on its button; the stp build takes any key too) and the naming screens (A types
    /// a letter, START moves to OK, A confirms); HeartGold/SoulSilver's info menu (states 3-4: a
    /// touch on NO INFO NEEDED; their naming screens take A).
    fn intro_press(&self, state: (u32, bool), pulses: u64) -> Buttons {
        if self.addrs.version.hgss() {
            return match state {
                (3 | 4, _) => Buttons::touch(132, 152),
                _ => Buttons::A,
            };
        }
        match state {
            (_, true) => [Buttons::A, Buttons::START, Buttons::A][pulses.min(2) as usize],
            (7, false) if pulses < 4 => Buttons::DOWN,
            (47, false) => Buttons::touch(128, 100),
            _ => Buttons::A,
        }
    }

    /// Press A, A, START in turn (START closes Platinum's journal after CONTINUE and moves a naming
    /// screen's cursor to OK) through the title screen, the menus and an intro (with what the
    /// intro's state calls for, see [`Self::intro_press`]), then only B once the field map is up,
    /// until the player can act for two seconds in a row.
    fn play_until_controllable(&mut self, max_frames: u64) -> Result<()> {
        let mut steady = 0u32;
        let mut field = false;
        // The intro's state, and how many presses went into it so far.
        let (mut intro, mut pulses) = (None, 0u64);
        for f in 0..max_frames {
            if !field && self.field_system().is_some_and(|fs| self.nds.is_ram(self.nds.read_u32(self.nds.read_u32(fs) + PM_PARENT))) {
                field = true;
                if self.verbose {
                    eprintln!("frame {f}: the field map is up");
                }
            }
            if self.controllable() {
                steady += 1;
                if steady >= CONTINUE_STEADY_FRAMES as u32 {
                    if self.verbose {
                        eprintln!("frame {f}: the player can act");
                    }
                    return Ok(());
                }
            } else {
                steady = 0;
            }
            if f % 8 == 0 {
                let now = self.intro_state();
                if now != intro {
                    if self.verbose {
                        eprintln!("frame {f}: intro state {now:?}");
                    }
                    (intro, pulses) = (now, 0);
                }
            }
            // Once in the overworld, only B: A could talk to someone.
            let press = match (field, intro, (f / 8) % 3) {
                (true, _, _) => Buttons::B,
                (false, Some(state), _) => self.intro_press(state, pulses),
                (false, None, 2) => Buttons::START,
                _ => Buttons::A,
            };
            self.nds.run_frame(if f % 8 < 4 { press } else { Buttons::NONE });
            if f % 8 == 7 {
                pulses += 1;
            }
        }
        bail!("the game did not reach the overworld in {max_frames} frames")
    }

    /// From power-on, play a new game's intro until the player can act.
    pub fn new_game(&mut self, max_frames: u64) -> Result<()> {
        self.play_until_controllable(max_frames)
    }

    /// From power-on with battery save data: CONTINUE until the player can act. A battery save
    /// without a game (only NEW GAME on the menu) ends in a new game with no Pokémon, which is
    /// refused.
    pub fn continue_game(&mut self, max_frames: u64) -> Result<()> {
        self.play_until_controllable(max_frames)?;
        if self.party_count()? == 0 {
            bail!("the battery save holds no saved game with Pokémon (the game started a new one)");
        }
        Ok(())
    }

    fn body(&self) -> Result<u32> {
        save_body(&*self.nds, self.addrs).context("the save data is not set up (not in the overworld?)")
    }

    fn party_count(&self) -> Result<u32> {
        let party = self.body()? + save_layout(self.addrs.version).party;
        Ok(self.nds.read_u32(party + PARTY_COUNT))
    }

    /// Replace the party. The Pokémon belong to the player (their OT), with a neutral nature, 31 in
    /// every IV, no EVs and the species' base friendship.
    pub fn set_party(&mut self, mons: &[MonSpec]) -> Result<()> {
        if mons.is_empty() || mons.len() > 6 {
            bail!("a party has one to six Pokémon");
        }
        let layout = save_layout(self.addrs.version);
        let body = self.body()?;
        let info = body + layout.trainer_info;
        let mut ot_name = [CHAR_EOS; 8];
        for (k, c) in ot_name.iter_mut().enumerate() {
            *c = self.nds.read_u16(info + 2 * k as u32);
        }
        let ot_id = self.nds.read_u32(info + INFO_ID);
        let personality = mon::neutral_personality(ot_id);
        let party = body + layout.party;
        for (i, m) in mons.iter().enumerate() {
            let species = self.rom.species_info(m.species, 0).cloned().unwrap_or_default();
            let name = self.rom.species_name(m.species);
            let mut nickname = [CHAR_EOS; 11];
            for (d, ch) in nickname.iter_mut().take(10).zip(name.chars()) {
                *d = code_of(ch).unwrap_or_else(|| code_of('?').unwrap());
            }
            let spec = NewMon {
                species: m.species,
                form: 0,
                level: m.level,
                moves: m.moves,
                item: m.item,
                ivs: [31; 6],
                evs: [0; 6],
                friendship: species.friendship,
                hp: m.hp,
                status: m.status,
                ot_id,
                ot_name,
                ot_gender: self.nds.read_u8(info + INFO_GENDER),
                nickname,
                language: self.nds.read_u8(info + INFO_LANGUAGE),
                origin_game: self.nds.read_u8(info + INFO_VERSION),
                fateful_encounter: matches!(name, "MEW" | "DEOXYS" | "DARKRAI" | "SHAYMIN" | "ARCEUS"),
            };
            let bytes = mon::build(self.rom, &spec, personality, self.addrs.mon_codec);
            self.nds.write(party + PARTY_MONS + (i * MON_SIZE) as u32, &bytes);
        }
        for i in mons.len()..6 {
            self.nds.write(party + PARTY_MONS + (i * MON_SIZE) as u32, &[0u8; MON_SIZE]);
        }
        self.nds.write_u32(party + PARTY_COUNT, mons.len() as u32);
        Ok(())
    }

    /// Set the badges: Sinnoh's (Platinum) or Johto's, and Kanto's (HeartGold/SoulSilver); bit 0
    /// is the first badge.
    pub fn set_badges(&mut self, badges: u8, kanto: u8) -> Result<()> {
        let layout = save_layout(self.addrs.version);
        let body = self.body()?;
        self.nds.write_u8(body + layout.badges, badges);
        if let Some(k) = layout.kanto_badges {
            self.nds.write_u8(body + k, kanto);
        }
        Ok(())
    }

    /// Start a single battle against trainer `id`, as if they had spotted the player (see the
    /// module notes). Afterwards the encounter's transition is running; the battle follows by
    /// itself.
    pub fn start_trainer_battle(&mut self, id: u16) -> Result<()> {
        if !self.controllable() {
            bail!("start the battle from the overworld, with the player free to move");
        }
        let fs = self.field_system().context("no field system")?;
        let t = StubTargets::resolve(self.syms)?;
        let at = t.hook.start();
        let stub = trainer_battle_stub(at, &t, id);
        if stub.len() as u32 > t.hook.size {
            bail!("the battle stub ({} bytes) does not fit in the sight check ({} bytes)", stub.len(), t.hook.size);
        }
        let original = self.nds.read_bytes(at, stub.len());
        // A Thumb function starts by pushing the link register.
        if original[1] != 0xB5 {
            bail!("the trainer-sight check at {at:#x} does not look like its code ({:02x?})", &original[..4]);
        }
        self.nds.write(at, &stub);
        let mut started = None;
        for f in 0..240 {
            self.nds.run_frame(Buttons::NONE);
            let task = self.nds.read_u32(fs + FS_TASK);
            if self.nds.is_ram(task) {
                started = Some((f, task));
                break;
            }
        }
        // The stub returns right after making the task; once a few more frames have passed it is
        // certainly done (and not called again while a task runs), so its bytes can go.
        for _ in 0..4 {
            self.nds.run_frame(Buttons::NONE);
        }
        self.nds.write(at, &original);
        let Some((f, task)) = started else { bail!("the field never checked for trainers (is the player free to move?)") };
        // The encounter task may already have called its transition (a task on top of it).
        let mut funcs = Vec::new();
        let mut at_task = task;
        while self.nds.is_ram(at_task) && funcs.len() < 8 {
            funcs.push(self.nds.read_u32(at_task + TASK_FUNC));
            at_task = self.nds.read_u32(at_task + TASK_PREV);
        }
        if !funcs.contains(&t.encounter_task) {
            bail!("the field started other tasks ({funcs:#x?}) instead of the encounter");
        }
        if self.verbose {
            eprintln!("frame {f}: the encounter with trainer {id} started");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syms::Sym;

    fn targets() -> StubTargets {
        let s = |addr: u32| Sym { addr, size: 0x124, function: true, overlay: None };
        StubTargets {
            hook: s(0x0206_7E31),
            setup_new: 0x0205_1E85,
            setup_init: 0x0205_240D,
            trainer_init: 0x0207_953D,
            effect: 0x0205_1CF9,
            bgm: 0x0205_1D09,
            new_encounter: 0x0205_0BC5,
            encounter_task: 0x0205_0C29,
            create_task: 0x0205_09FD,
        }
    }

    /// The literals are where the `ldr`s point, at either halfword alignment of the stub.
    #[test]
    fn stub_literals_resolve() {
        let t = targets();
        for at in [0x0206_7E30u32, 0x0206_7E32] {
            let code = trainer_battle_stub(at, &t, 0x149);
            let hw = |i: usize| u16::from_le_bytes([code[2 * i], code[2 * i + 1]]);
            let word = |addr: u32| {
                let o = (addr - at) as usize;
                u32::from_le_bytes(code[o..o + 4].try_into().unwrap())
            };
            let loads: Vec<(u16, u32)> = (0..37)
                .filter(|&i| hw(i) & 0xF800 == 0x4800)
                .map(|i| ((hw(i) >> 8) & 7, word(((at + 2 * i as u32 + 4) & !3) + 4 * (hw(i) & 0xFF) as u32)))
                .collect();
            assert_eq!(
                loads,
                vec![
                    (3, t.setup_new),
                    (3, t.setup_init),
                    (0, 0x149),
                    (3, t.trainer_init),
                    (3, t.effect),
                    (3, t.bgm),
                    (6, t.new_encounter),
                    (1, t.encounter_task),
                    (3, t.create_task)
                ]
            );
            assert_eq!((hw(0), hw(36)), (0xB570, 0xBD70));
            assert!(code.len() <= 0x124);
        }
    }
}
