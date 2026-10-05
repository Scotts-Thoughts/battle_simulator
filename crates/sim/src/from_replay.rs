//! Battle states out of Super Shuckie replays. A replay holds keyframes (full save states, every
//! couple of seconds) and every input, so its keyframes say where each trainer battle is, and
//! playing the recorded inputs from the keyframe before a battle up to the battle's first frame
//! gives a state at that battle, exactly as it was played (your party, your items, the trainer's
//! real party). `prepare` then plays it to the top of turn 1 as for any state saved in battle.
//!
//! Read with Super Shuckie's own replay reader (`supershuckie-replay-recorder`).

use crate::game::Game;
use anyhow::{Context, Result, anyhow, bail};
use emu::{Buttons, Machine};
use std::path::Path;
use std::sync::Arc;
use supershuckie_replay_recorder::Packet;
use supershuckie_replay_recorder::replay_file::playback::ReplayFilePlayer;

/// Open a replay (memory-mapped: they reach several gigabytes).
pub fn open(path: &Path) -> Result<ReplayFilePlayer> {
    let file = std::fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    // SAFETY: the file is only read, and Super Shuckie does not write a replay it is not recording.
    let map = unsafe { memmap2::Mmap::map(&file) }.with_context(|| format!("mapping {}", path.display()))?;
    let src: Arc<dyn AsRef<[u8]> + Send + Sync> = Arc::new(map);
    ReplayFilePlayer::new_shared(src, true).map_err(|e| anyhow!("{} is not a readable Super Shuckie replay ({e:?})", path.display()))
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
    let frames = keyframes(player);
    let mut m = game.machine(game.default_machine_kind())?;
    let mut out: Vec<BattleSeen> = Vec::new();
    let mut outside = None;
    let mut current: Option<BattleSeen> = None;
    for (k, &f) in frames.iter().enumerate() {
        if k % 64 == 0 {
            on_progress(k as f64 / frames.len() as f64);
        }
        let (state, _, stale) = keyframe(player, f)?;
        if load(game, m.as_mut(), &state, stale).is_err() {
            continue;
        }
        match game.backend.battle_trainer(m.as_ref()) {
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
                if !game.backend.in_battle(m.as_ref()) {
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
    let mut m = game.machine(game.default_machine_kind())?;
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

/// Play the replay from the keyframe before `battle` until the battle against its trainer is
/// running, and return the state there.
pub fn battle_state(game: &Game, player: &mut ReplayFilePlayer, battle: &BattleSeen) -> Result<Vec<u8>> {
    let mut m = game.machine(game.default_machine_kind())?;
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
                let (address, data) = (*address as u32, data.to_vec());
                let Some(n) = m.as_any_mut().downcast_mut::<emu::nds::Nds>() else {
                    bail!("the replay writes to memory at frame {frame}, which is only followed for Nintendo DS replays");
                };
                n.write_any(address, &data)?;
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
