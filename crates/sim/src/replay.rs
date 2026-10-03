//! Writing a battle as a Super Shuckie `.replay` file: the seeded start state as the first
//! keyframe, then one packet per frame carrying the buttons the driver pressed. Super Shuckie
//! plays it back on the same SameBoy core, so the battle plays out exactly as simulated.
//!
//! Format (from `supershuckie-replay-recorder`): a 2048-byte header, then a packet stream.
//! Integers are little-endian; a "varint" is one length byte (0..=8) followed by that many bytes.

use crate::driver::{Driver, RngMode, RunConfig};
use crate::game::Game;
use anyhow::{Context, Result, bail};
use std::io::Write;
use std::path::{Path, PathBuf};

const HEADER_LEN: usize = 2048;
const REPLAY_VERSION: u32 = 7;
const CONSOLE_GAME_BOY_COLOR: u32 = 3;
/// What Super Shuckie's recorder writes per frame (59.7275 Hz, rounded up).
const FRAME_MILLIS: u64 = 17;

const PACKET_NEXT_FRAME: u8 = 0x80;
const PACKET_CHANGE_INPUT_8: u8 = 0x81;
const PACKET_KEYFRAME: u8 = 0xF0;

fn varint(out: &mut Vec<u8>, v: u64) {
    if v == 0 {
        out.push(0);
        return;
    }
    let bytes = v.to_le_bytes();
    let n = 8 - (v.leading_zeros() / 8) as usize;
    out.push(n as u8);
    out.extend_from_slice(&bytes[..n]);
}

fn bytes(out: &mut Vec<u8>, b: &[u8]) {
    varint(out, b.len() as u64);
    out.extend_from_slice(b);
}

fn fixed_str(dst: &mut [u8], s: &str) {
    let n = s.len().min(dst.len() - 1);
    dst[..n].copy_from_slice(&s.as_bytes()[..n]);
}

/// The 2048-byte header for a GBC replay of `rom` with `boot_rom`.
fn header(rom: &[u8], boot_rom: &[u8], rom_file_name: &str) -> Vec<u8> {
    let mut h = vec![0u8; HEADER_LEN];
    h[0x000..0x004].copy_from_slice(b"NIDO");
    h[0x004..0x008].copy_from_slice(&REPLAY_VERSION.to_le_bytes());
    h[0x008..0x00C].copy_from_slice(&CONSOLE_GAME_BOY_COLOR.to_le_bytes());
    fixed_str(&mut h[0x010..0x110], emu::CORE_VERSION);
    // patch_data_length (u64 @0x110) = 0, patch_format (u32 @0x118) = 0 (unpatched).
    let rom_name = rom_file_name.rsplit_once('.').map(|(n, _)| n).unwrap_or(rom_file_name);
    fixed_str(&mut h[0x140..0x240], rom_name);
    fixed_str(&mut h[0x240..0x340], rom_file_name);
    h[0x340..0x360].copy_from_slice(blake3::hash(rom).as_bytes());
    h[0x360..0x380].copy_from_slice(blake3::hash(boot_rom).as_bytes());
    // Crop fields, timer offset and packet_stream_end stay 0.
    h[0x7FC..0x800].copy_from_slice(b"RINA");
    h
}

/// The packet stream: a keyframe holding `start_state`, then the frames of `inputs`.
fn packets(start_state: &[u8], inputs: &[u8]) -> Vec<u8> {
    let mut p = Vec::with_capacity(start_state.len() + inputs.len() * 5 + 64);
    let first = inputs.first().copied().unwrap_or(0);
    p.push(PACKET_KEYFRAME);
    bytes(&mut p, &[first]); // input
    p.extend_from_slice(&0x0100u16.to_le_bytes()); // speed 1.0
    varint(&mut p, 0); // elapsed_frames
    varint(&mut p, 0); // elapsed_millis
    varint(&mut p, 0); // counters
    bytes(&mut p, start_state);
    let mut last = first;
    for &mask in inputs {
        if mask != last {
            p.push(PACKET_CHANGE_INPUT_8);
            p.push(mask);
            last = mask;
        }
        p.push(PACKET_NEXT_FRAME);
        varint(&mut p, FRAME_MILLIS);
    }
    p
}

/// Write `inputs` (one button mask per frame) played from `start_state` as a replay of `game`'s ROM.
pub fn write_shuckie_replay(path: &Path, game: &Game, rom_path: &Path, start_state: &[u8], inputs: &[u8]) -> Result<()> {
    let rom_file_name = rom_path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).with_context(|| format!("creating {}", path.display()))?);
    f.write_all(&header(&game.rom, &game.boot_rom, &rom_file_name))?;
    f.write_all(&packets(start_state, inputs))?;
    f.flush()?;
    Ok(())
}

/// Why runs with these settings cannot be exported as Super Shuckie replays, if they cannot.
pub fn export_problem(rng: RngMode, turbo: bool) -> Option<&'static str> {
    match (rng, turbo) {
        (RngMode::Ideal, _) => Some("Super Shuckie replays need authentic RNG: ideal mode feeds the game random numbers the emulator cannot reproduce"),
        (_, true) => Some("Super Shuckie replays need turbo off: turbo patches the ROM in memory"),
        _ => None,
    }
}

/// Simulate run `index` and write it as a Super Shuckie replay.
pub fn export_run(driver: &Driver, index: u64, rom_path: &Path, path: &Path) -> Result<()> {
    if let Some(why) = export_problem(driver.config.rng, driver.config.turbo) {
        bail!("{why}");
    }
    let driver = Driver { config: RunConfig { keep_inputs: true, ..driver.config.clone() }, ..*driver };
    let mut emu = driver.emulator();
    let start = driver.start_state(&mut emu, index);
    let rec = driver.run(&mut emu, index, None);
    let inputs = rec.inputs.as_deref().unwrap_or_default();
    write_shuckie_replay(path, driver.game, rom_path, &start, inputs)
}

/// Where Super Shuckie looks for replays of this ROM, if `state_path` is inside its data folder
/// (`.../<rom>-data/save states/x.save_state` gives `.../<rom>-data/replays`).
pub fn replays_dir_for(state_path: &Path) -> Option<PathBuf> {
    let parent = state_path.parent()?;
    if parent.file_name()?.to_string_lossy().eq_ignore_ascii_case("save states") {
        Some(parent.parent()?.join("replays"))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny reader of what we write: (keyframe input, state, input per frame).
    fn decode(stream: &[u8]) -> (u8, Vec<u8>, Vec<u8>) {
        let read_var = |i: &mut usize| -> u64 {
            let n = stream[*i] as usize;
            *i += 1;
            let mut b = [0u8; 8];
            b[..n].copy_from_slice(&stream[*i..*i + n]);
            *i += n;
            u64::from_le_bytes(b)
        };
        let mut i = 0;
        assert_eq!(stream[i], PACKET_KEYFRAME);
        i += 1;
        let n = read_var(&mut i) as usize;
        let input = stream[i];
        i += n;
        assert_eq!(&stream[i..i + 2], &[0x00, 0x01]);
        i += 2;
        assert_eq!(read_var(&mut i), 0);
        assert_eq!(read_var(&mut i), 0);
        assert_eq!(read_var(&mut i), 0);
        let n = read_var(&mut i) as usize;
        let state = stream[i..i + n].to_vec();
        i += n;
        let mut cur = input;
        let mut frames = vec![];
        while i < stream.len() {
            match stream[i] {
                PACKET_CHANGE_INPUT_8 => {
                    cur = stream[i + 1];
                    i += 2;
                }
                PACKET_NEXT_FRAME => {
                    i += 1;
                    assert_eq!(read_var(&mut i), FRAME_MILLIS);
                    frames.push(cur);
                }
                other => panic!("unexpected packet {other:#x} at {i}"),
            }
        }
        (input, state, frames)
    }

    #[test]
    fn varint_matches_the_recorder() {
        let mut v = vec![];
        varint(&mut v, 0);
        varint(&mut v, 17);
        varint(&mut v, 0x1234);
        varint(&mut v, u64::MAX);
        assert_eq!(v, [0, 1, 17, 2, 0x34, 0x12, 8, 255, 255, 255, 255, 255, 255, 255, 255]);
    }

    #[test]
    fn header_layout() {
        let h = header(b"rom bytes", b"boot", "crystal.gbc");
        assert_eq!(h.len(), HEADER_LEN);
        assert_eq!(&h[0..4], b"NIDO");
        assert_eq!(&h[0x7FC..], b"RINA");
        assert_eq!(u32::from_le_bytes(h[4..8].try_into().unwrap()), REPLAY_VERSION);
        assert_eq!(u32::from_le_bytes(h[8..12].try_into().unwrap()), CONSOLE_GAME_BOY_COLOR);
        assert!(h[0x010..0x110].starts_with(emu::CORE_VERSION.as_bytes()));
        assert!(h[0x140..0x240].starts_with(b"crystal\0"));
        assert!(h[0x240..0x340].starts_with(b"crystal.gbc\0"));
        assert_eq!(&h[0x340..0x360], blake3::hash(b"rom bytes").as_bytes());
        assert_eq!(&h[0x360..0x380], blake3::hash(b"boot").as_bytes());
        assert!(h[0x380..0x7FC].iter().all(|&b| b == 0));
    }

    #[test]
    fn packets_round_trip() {
        let state: Vec<u8> = (0..300u32).map(|x| x as u8).collect();
        let inputs = [0, 0, 0x10, 0x10, 0, 0x20, 0x20, 0x20, 0];
        let (first, st, frames) = decode(&packets(&state, &inputs));
        assert_eq!(first, 0);
        assert_eq!(st, state);
        assert_eq!(frames, inputs);
        let (first, _, frames) = decode(&packets(&state, &[0x10, 0x10, 0]));
        assert_eq!(first, 0x10);
        assert_eq!(frames, [0x10, 0x10, 0]);
    }

    #[test]
    fn replays_dir() {
        let p = Path::new("A:/x/UserData/crystal.gbc-data/save states/a.save_state");
        assert_eq!(replays_dir_for(p).unwrap(), Path::new("A:/x/UserData/crystal.gbc-data/replays"));
        assert!(replays_dir_for(Path::new("C:/tmp/a.save_state")).is_none());
    }
}
