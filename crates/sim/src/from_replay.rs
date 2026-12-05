//! Battle states out of Super Shuckie replays. A replay holds keyframes (full save states, every
//! couple of seconds) and every input, so its keyframes say where each trainer battle is, and
//! playing the recorded inputs from the keyframe before a battle up to the battle's first frame
//! gives a state at that battle, exactly as it was played (your party, your items, the trainer's
//! real party). `prepare` then plays it to the top of turn 1 as for any state saved in battle.
//!
//! The battle's first frame comes before your Pokémon is sent out, so the battle still builds its
//! data from the party: a change made with [`crate::edit`] reaches it as in an overworld state.
//!
//! Read with Super Shuckie's own replay reader (`supershuckie-replay-recorder`).

use crate::backend::MachineKind;
use crate::game::Game;
use anyhow::{Context, Result, anyhow, bail};
use emu::{Buttons, Machine};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use supershuckie_replay_recorder::Packet;
use supershuckie_replay_recorder::replay_file::playback::ReplayFilePlayer;

/// Open a replay (memory-mapped: they reach several gigabytes), finding the ROM it was recorded
/// on in the ROM library when its keyframes need it (see [`open_with_rom`]).
pub fn open(path: &Path) -> Result<ReplayFilePlayer> {
    open_with_rom(path, None)
}

/// Open a replay. A Nintendo DS replay from Super Shuckie 0.5.4 on (and a 3DS one) stores its
/// keyframes as copies of the game's ROM where they hold the same bytes, so reading them needs
/// that ROM: the one it was recorded on, by its hash, from `rom` (a ROM given by hand) or else
/// the ROM library.
pub fn open_with_rom(path: &Path, rom: Option<&Path>) -> Result<ReplayFilePlayer> {
    let file = std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    // SAFETY: the file is only read, and Super Shuckie does not write a replay it is not recording.
    let map = unsafe { memmap2::Mmap::map(&file) }.with_context(|| format!("mapping {}", path.display()))?;
    let src: Arc<dyn AsRef<[u8]> + Send + Sync> = Arc::new(map);
    let mut player = ReplayFilePlayer::new_shared(src, true).map_err(|e| anyhow!("{} is not a readable Super Shuckie replay ({e:?})", path.display()))?;
    if player.wants_rom() {
        let bytes = recorded_rom_bytes(&player, rom)?;
        player.set_rom(Arc::new(bytes));
    }
    Ok(player)
}

/// The bytes of the ROM a replay was recorded on: `rom` if it is that ROM, else the library's copy.
fn recorded_rom_bytes(player: &ReplayFilePlayer, rom: Option<&Path>) -> Result<Vec<u8>> {
    let meta = player.get_replay_metadata();
    let hash: [u8; 32] = meta.rom_checksum;
    if let Some(p) = rom {
        let bytes = std::fs::read(p).with_context(|| format!("reading {}", p.display()))?;
        if *blake3::hash(&bytes).as_bytes() == hash {
            return Ok(bytes);
        }
    }
    let library = crate::roms::ensure_current();
    let Some(entry) = library.by_blake3(&hash) else {
        bail!(
            "this replay's save states are stored as copies from the ROM it was recorded on ({}), and the ROM folders do not have that ROM: add its folder under ROMs",
            meta.rom_filename
        );
    };
    let p = &entry.file.path;
    std::fs::read(p).with_context(|| format!("reading {}", p.display()))
}

fn keyframes(player: &ReplayFilePlayer) -> Vec<u64> {
    player.all_keyframes().keys().copied().collect()
}

/// The state of the keyframe at `frame`, and whether its output buffers are stale.
fn keyframe(player: &mut ReplayFilePlayer, frame: u64) -> Result<(Vec<u8>, Buttons, bool)> {
    player.go_to_keyframe(frame).map_err(|e| anyhow!("seeking to frame {frame}: {e:?}"))?;
    let input = match player.next_packet().map_err(|e| anyhow!("reading frame {frame}: {e:?}"))? {
        Some(Packet::Keyframe { metadata, .. }) => metadata.input.to_vec(),
        _ => bail!("no keyframe at frame {frame}"),
    };
    Ok((player.current_keyframe_state().to_vec(), decode_input(&input), player.current_keyframe_has_stale_transients()))
}

/// A recorded input as the simulator's buttons (1 byte: the Game Boy's mask; 2: the GBA's
/// KEYINPUT; 4: the DS's input word).
fn decode_input(b: &[u8]) -> Buttons {
    let mut w = [0u8; 4];
    for (i, v) in b.iter().take(4).enumerate() {
        w[i] = *v;
    }
    let v = u32::from_le_bytes(w);
    match b.len() {
        1 => Buttons(v),
        2 => Buttons::from_gba_keys(v as u16),
        _ => Buttons::from_nds_input(v),
    }
}

/// The state of a replay's first keyframe (to tell which game it is).
pub fn first_state(player: &mut ReplayFilePlayer) -> Result<Vec<u8>> {
    let first = *keyframes(player).first().ok_or_else(|| anyhow!("the replay has no keyframes"))?;
    Ok(keyframe(player, first)?.0)
}

/// The machine the replay's states belong to (its first keyframe's: a Game Boy game can be played as
/// a Game Boy Color, a Game Boy or a Super Game Boy 2).
fn machine_kind(game: &Game, player: &mut ReplayFilePlayer) -> Result<MachineKind> {
    let state = first_state(player)?;
    Ok(game.backend.machine_kind_for_state(&state).unwrap_or_else(|_| game.default_machine_kind()))
}

fn load(game: &Game, m: &mut dyn Machine, state: &[u8], stale: bool) -> Result<()> {
    if stale && let Some(n) = m.as_any_mut().downcast_mut::<emu::nds::Nds>() {
        return n.load_keyframe_with_stale_output(state);
    }
    game.backend.load_state(m, state)
}

/// A trainer battle seen in a replay's keyframes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BattleSeen {
    pub trainer: u16,
    /// The last keyframe before the battle, and the first and last inside it.
    pub before: u64,
    pub first: u64,
    pub last: u64,
}

/// Every trainer battle in the replay, in order (`on_progress` gets the share of keyframes read).
pub fn battles(game: &Game, player: &mut ReplayFilePlayer, on_progress: &dyn Fn(f64)) -> Result<Vec<BattleSeen>> {
    battles_until(game, player, on_progress, &AtomicBool::new(false))
}

/// [`battles`], stopping with an error once `cancel` is set.
pub fn battles_until(game: &Game, player: &mut ReplayFilePlayer, on_progress: &dyn Fn(f64), cancel: &AtomicBool) -> Result<Vec<BattleSeen>> {
    let frames = keyframes(player);
    let kind = machine_kind(game, player)?;
    // Made only for a keyframe the game cannot read without loading it.
    let mut m: Option<Box<dyn Machine>> = None;
    // The player would copy each state into the packet it hands out; it is read in place instead.
    player.set_keyframe_states_wanted(false);
    let mut out: Vec<BattleSeen> = Vec::new();
    let mut outside = None;
    let mut current: Option<BattleSeen> = None;
    for (k, &f) in frames.iter().enumerate() {
        if k % 64 == 0 {
            if cancel.load(Ordering::Relaxed) {
                bail!("cancelled");
            }
            on_progress(k as f64 / frames.len() as f64);
        }
        player.go_to_keyframe(f).map_err(|e| anyhow!("seeking to frame {f}: {e:?}"))?;
        if !matches!(player.next_packet().map_err(|e| anyhow!("reading frame {f}: {e:?}"))?, Some(Packet::Keyframe { .. })) {
            bail!("no keyframe at frame {f}");
        }
        let state = player.current_keyframe_state();
        let (trainer, in_battle) = match game.backend.battle_in_state(state) {
            Some(seen) => seen,
            None => {
                let m = match &mut m {
                    Some(m) => m,
                    None => m.insert(game.machine(kind)?),
                };
                if load(game, m.as_mut(), state, player.current_keyframe_has_stale_transients()).is_err() {
                    continue;
                }
                (game.backend.battle_trainer(m.as_ref()), game.backend.in_battle(m.as_ref()))
            }
        };
        match trainer {
            Some(t) => match &mut current {
                Some(c) if c.trainer == t => c.last = f,
                _ => {
                    if let Some(c) = current.take() {
                        out.push(c);
                    }
                    current = outside.map(|before| BattleSeen { trainer: t, before, first: f, last: f });
                }
            },
            None => {
                if !in_battle {
                    outside = Some(f);
                }
                if let Some(c) = current.take() {
                    out.push(c);
                }
            }
        }
    }
    out.extend(current);
    Ok(out)
}

/// Play a whole replay on a fresh machine, from its first keyframe to its last frame, as Super
/// Shuckie plays one back (for checking replays the simulator writes).
pub fn play(game: &Game, player: &mut ReplayFilePlayer) -> Result<Box<dyn Machine>> {
    let first = *keyframes(player).first().ok_or_else(|| anyhow!("the replay has no keyframes"))?;
    let mut m = game.machine(machine_kind(game, player)?)?;
    let (state, input, stale) = keyframe(player, first)?;
    load(game, m.as_mut(), &state, stale)?;
    let mut held = input;
    while let Some(packet) = player.next_packet().map_err(|e| anyhow!("reading the replay: {e:?}"))? {
        match packet {
            Packet::ChangeInput { data } => held = decode_input(data),
            Packet::NextFrame { .. } => m.run_frame(held),
            Packet::WriteMemory { .. } | Packet::ResetConsole | Packet::LoadSaveState { .. } => {
                bail!("the replay changes memory or resets; not one the simulator wrote")
            }
            _ => {}
        }
    }
    Ok(m)
}

/// Apply a replay's `WriteMemory` (a RAM tool's write while recording, e.g. Poke-A-Byte setting
/// an option) at the address Super Shuckie gives it on that console.
fn write_memory(m: &mut dyn Machine, address: u64, data: &[u8]) -> Result<()> {
    let address = u32::try_from(address).map_err(|_| anyhow!("address {address:X} out of range"))?;
    let any = m.as_any_mut();
    if let Some(gb) = any.downcast_mut::<emu::Emulator>() {
        return gb.write_any(address, data);
    }
    if let Some(gba) = any.downcast_mut::<emu::gba::Gba>() {
        return gba.write_any(address, data);
    }
    if let Some(nds) = any.downcast_mut::<emu::nds::Nds>() {
        return nds.write_any(address, data);
    }
    bail!("this machine takes no memory writes")
}

/// Whether the replay was recorded on this ROM (Super Shuckie keeps the ROM's hash in the header),
/// and the name of the ROM it was recorded on. Another build can play differently from the
/// recording.
pub fn recorded_rom(game: &Game, player: &ReplayFilePlayer) -> (bool, String) {
    let meta = player.get_replay_metadata();
    (meta.rom_checksum == *blake3::hash(&game.rom).as_bytes(), meta.rom_filename.clone())
}

/// The ROM and symbols to play a replay on: the ROM it was recorded on if the ROM library has it
/// (by its hash), else the ROM its first save state was made on ([`GamePaths::resolve`]). `rom`,
/// `sym` and `boot_rom` given by hand win.
pub fn replay_paths(player: &ReplayFilePlayer, first_state: &[u8], rom: Option<PathBuf>, sym: Option<PathBuf>, boot_rom: Option<PathBuf>) -> Result<crate::game::GamePaths> {
    if rom.is_none() {
        let hash = player.get_replay_metadata().rom_checksum;
        if let Some(p) = crate::roms::ensure_current().by_blake3(&hash).and_then(|e| e.paths()) {
            return Ok(crate::game::GamePaths { sym: sym.unwrap_or(p.sym), boot_rom: boot_rom.unwrap_or(p.boot_rom), rom: p.rom });
        }
    }
    crate::game::GamePaths::resolve(None, rom, sym, boot_rom, Some(first_state))
}

/// Play the replay from the keyframe before `battle` until the battle against its trainer is
/// running, and return the state there.
pub fn battle_state(game: &Game, player: &mut ReplayFilePlayer, battle: &BattleSeen) -> Result<Vec<u8>> {
    let mut m = game.machine(machine_kind(game, player)?)?;
    let (state, input, stale) = keyframe(player, battle.before)?;
    load(game, m.as_mut(), &state, stale)?;
    let mut held = input;
    let mut frame = battle.before;
    while frame <= battle.last {
        let packet = player.next_packet().map_err(|e| anyhow!("reading the replay at frame {frame}: {e:?}"))?;
        match packet {
            None => break,
            Some(Packet::ChangeInput { data }) => held = decode_input(data),
            Some(Packet::WriteMemory { address, data }) => {
                // As Super Shuckie plays them: applied where they can be, skipped where not.
                let _ = write_memory(m.as_mut(), *address, data);
            }
            Some(Packet::NextFrame { .. }) => {
                m.run_frame(held);
                frame += 1;
                if game.backend.battle_trainer(m.as_ref()) == Some(battle.trainer) {
                    return Ok(m.save_state());
                }
            }
            Some(Packet::ResetConsole) | Some(Packet::LoadSaveState { .. }) => {
                bail!("the replay resets or loads a state before the battle (frame {frame}); pick another battle")
            }
            Some(_) => {}
        }
    }
    bail!("the battle against trainer {} never started when playing the replay from frame {}", battle.trainer, battle.before)
}

/// How the router (`pkmn_yellow_xp_router`) groups the battles that matter, each with its own
/// colour in the route list.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Major {
    Rival,
    GymLeader,
    EliteFour,
    Champion,
    PostGame,
    Boss,
    TeamLeader,
}

impl Major {
    pub fn label(self) -> &'static str {
        match self {
            Major::Rival => "Rival",
            Major::GymLeader => "Gym leader",
            Major::EliteFour => "Elite Four",
            Major::Champion => "Champion",
            Major::PostGame => "Post-game",
            Major::Boss => "Boss",
            Major::TeamLeader => "Team admin",
        }
    }

    /// The category of a trainer, from the name the ROM gives them (`trainers()`'s class column:
    /// "LEADER ROARK", "Galactic Boss Cyrus", Generation 1's "BROCK"). `key` is the trainer as
    /// [`trainer_key`] writes it.
    pub fn of(label: &str, key: &str) -> Option<Major> {
        let l = label.to_uppercase();
        let l = l.trim_end_matches(" (DOUBLE)").trim();
        let (first, rest) = l.split_once(' ').unwrap_or((l, ""));
        let name = rest.rsplit(' ').next().unwrap_or("");
        // Generation 1 names gym leaders and the Elite Four by class; Giovanni's third battle is his gym.
        match l {
            "BROCK" | "MISTY" | "LT.SURGE" | "ERIKA" | "KOGA" | "SABRINA" | "BLAINE" => return Some(Major::GymLeader),
            "GIOVANNI" => return Some(if key.ends_with(":3") { Major::GymLeader } else { Major::Boss }),
            "LORELEI" | "BRUNO" | "AGATHA" | "LANCE" => return Some(Major::EliteFour),
            "RIVAL3" => return Some(Major::Champion),
            "RIVAL1" | "RIVAL2" => return Some(Major::Rival),
            _ => {}
        }
        if l.contains("ELITE FOUR") {
            Some(Major::EliteFour)
        } else if first == "CHAMPION" {
            Some(Major::Champion)
        } else if first == "LEADER" {
            Some(Major::GymLeader)
        } else if ["AQUA LEADER", "MAGMA LEADER", "GALACTIC BOSS", "ROCKET BOSS"].iter().any(|b| l.starts_with(b)) || first == "BOSS" {
            Some(Major::Boss)
        } else if l.contains("ADMIN") || first == "COMMANDER" || first == "EXECUTIVE" || l.starts_with("ROCKET EXECUTIVE") {
            Some(Major::TeamLeader)
        } else if first == "RIVAL" {
            Some(Major::Rival)
        } else if l.contains("TRAINER") {
            // PKMN TRAINER (the é does not always survive): the player's rivals (Platinum's is
            // Cedric in the stp build, Barry in the original), and Red.
            match name {
                "BRENDAN" | "MAY" | "WALLY" | "BARRY" | "CEDRIC" | "LUCAS" | "DAWN" => Some(Major::Rival),
                "RED" | "STEVEN" => Some(Major::PostGame),
                _ => None,
            }
        } else {
            None
        }
    }
}

/// A trainer as `trainers()` and the CLI write it: `CLASS:ID` on the Game Boy, the number after.
pub fn trainer_key(game: &Game, trainer: u16) -> String {
    if game.backend.generation() <= 2 { format!("{}:{}", trainer >> 8, trainer & 0xFF) } else { trainer.to_string() }
}

/// Frames per second of the replay's console (for "when" in a replay).
pub fn frame_rate(game: &Game) -> f64 {
    frame_rate_of(game.kind)
}

/// [`frame_rate`], from the game alone.
pub fn frame_rate_of(kind: crate::game::GameKind) -> f64 {
    if kind.is_nds() { 59.8261 } else { 59.7275 }
}

/// A battle found in a replay, as listed: who, how many times before, when, and its state.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReplayBattle {
    pub trainer: u16,
    /// [`trainer_key`].
    pub key: String,
    /// 1 for the first battle against this trainer in the replay, 2 for the second, ...
    pub nth: usize,
    /// The trainer's class and name.
    pub label: String,
    pub party: String,
    pub major: Option<Major>,
    /// The battle's first keyframe.
    pub frame: u64,
    pub seen: (u64, u64, u64),
    /// The battle's start state, once made (a file name).
    pub file: Option<String>,
    /// Why no state could be made.
    pub error: Option<String>,
}

impl ReplayBattle {
    pub fn battle_seen(&self) -> BattleSeen {
        BattleSeen { trainer: self.trainer, before: self.seen.0, first: self.seen.1, last: self.seen.2 }
    }

    /// The state's file name: trainer-ID[-N].save_state (`CLASS-ID` on the Game Boy).
    pub fn file_name(&self) -> String {
        let id = self.key.replace(':', "-");
        if self.nth > 1 { format!("trainer-{id}-{}.save_state", self.nth) } else { format!("trainer-{id}.save_state") }
    }
}

/// Describe the battles `battles` found.
pub fn describe(game: &Game, found: &[BattleSeen]) -> Vec<ReplayBattle> {
    let trainers = game.backend.trainers();
    let mut seen = std::collections::HashMap::<u16, usize>::new();
    found
        .iter()
        .map(|b| {
            let n = seen.entry(b.trainer).or_default();
            *n += 1;
            let key = trainer_key(game, b.trainer);
            let (label, party) = trainers.iter().find(|t| t.0 == key).map(|t| (t.1.clone(), t.2.clone())).unwrap_or_else(|| (format!("trainer {key}"), String::new()));
            ReplayBattle {
                trainer: b.trainer,
                major: Major::of(&label, &key),
                key,
                nth: *n,
                label,
                party,
                frame: b.first,
                seen: (b.before, b.first, b.last),
                file: None,
                error: None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::Major;

    #[test]
    fn major_battles_are_told_from_the_trainer_names() {
        let cases = [
            ("BROCK", "34:1", Some(Major::GymLeader)),
            ("GIOVANNI", "29:1", Some(Major::Boss)),
            ("GIOVANNI", "29:3", Some(Major::GymLeader)),
            ("RIVAL2", "42:4", Some(Major::Rival)),
            ("RIVAL3", "43:1", Some(Major::Champion)),
            ("LEADER FALKNER", "1:1", Some(Major::GymLeader)),
            ("ELITE FOUR WILL", "11:1", Some(Major::EliteFour)),
            ("CHAMPION LANCE", "16:1", Some(Major::Champion)),
            ("PKMN TRAINER RED", "63:1", Some(Major::PostGame)),
            ("ROCKET EXECUTIVE", "51:1", Some(Major::TeamLeader)),
            ("RIVAL ?", "9:1", Some(Major::Rival)),
            ("LEADER TATE&LIZA (double)", "271", Some(Major::GymLeader)),
            ("AQUA LEADER ARCHIE", "34", Some(Major::Boss)),
            ("MAGMA ADMIN TABITHA", "514", Some(Major::TeamLeader)),
            ("PKMN TRAINER BRENDAN", "520", Some(Major::Rival)),
            ("BOSS GIOVANNI", "348", Some(Major::Boss)),
            ("RIVAL TERRY", "326", Some(Major::Rival)),
            ("Leader Roark", "246", Some(Major::GymLeader)),
            ("Galactic Boss Cyrus", "403", Some(Major::Boss)),
            ("Commander Mars", "295", Some(Major::TeamLeader)),
            ("PKMN Trainer Dawn", "616", Some(Major::Rival)),
            ("PKMN Trainer Cedric", "476", Some(Major::Rival)),
            ("Rival Silver", "1", Some(Major::Rival)),
            ("Executive Archer", "485", Some(Major::TeamLeader)),
            ("PKMN Trainer Red", "260", Some(Major::PostGame)),
            ("Hiker Jim", "359", None),
            ("YOUNGSTER", "1:1", None),
            ("PKMN Trainer Cheryl", "1", None),
        ];
        for (label, key, want) in cases {
            assert_eq!(Major::of(label, key), want, "{label}");
        }
    }
}
