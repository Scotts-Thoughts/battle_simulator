//! Writing a battle as a Super Shuckie `.replay` file: the seeded start state as the first
//! keyframe, then one packet per frame carrying the buttons the driver pressed. Super Shuckie
//! plays it back on the same core (SameBoy, mGBA or melonDS), so the battle plays out exactly as
//! simulated.
//!
//! Format (from `supershuckie-replay-recorder`): a 2048-byte header, then a packet stream.
//! Integers are little-endian; a "varint" is one length byte (0..=8) followed by that many bytes.

use crate::backend::{MachineKind, ReplayFormat};
use crate::driver::{Driver, RngMode, RunConfig};
use crate::game::{Game, boot_rom_for};
use anyhow::{Context, Result, bail};
use std::io::Write;
use std::path::{Path, PathBuf};

const HEADER_LEN: usize = 2048;
const REPLAY_VERSION: u32 = 7;
/// What Super Shuckie's recorder writes per frame (59.7275 Hz, rounded up).
const FRAME_MILLIS: u64 = 17;

const PACKET_NEXT_FRAME: u8 = 0x80;
const PACKET_CHANGE_INPUT_8: u8 = 0x81;
const PACKET_CHANGE_INPUT_16: u8 = 0x82;
const PACKET_CHANGE_INPUT_32: u8 = 0x83;
const PACKET_KEYFRAME: u8 = 0xF0;
/// `ReplayConsoleType::NintendoDS`.
pub const CONSOLE_NDS: u32 = 5;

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

/// The 2048-byte header for a replay of `rom` with `boot_rom` (empty for the GBA's skipped BIOS).
/// For the DS, Super Shuckie writes the ROM's name with its extension and a BIOS checksum of
/// zeros (melonDS runs its built-in FreeBIOS).
fn header(format: ReplayFormat, rom: &[u8], boot_rom: &[u8], rom_file_name: &str) -> Vec<u8> {
    let mut h = vec![0u8; HEADER_LEN];
    h[0x000..0x004].copy_from_slice(b"NIDO");
    h[0x004..0x008].copy_from_slice(&REPLAY_VERSION.to_le_bytes());
    h[0x008..0x00C].copy_from_slice(&format.console.to_le_bytes());
    fixed_str(&mut h[0x010..0x110], format.core);
    // patch_data_length (u64 @0x110) = 0, patch_format (u32 @0x118) = 0 (unpatched).
    let nds = format.console == CONSOLE_NDS;
    let rom_name = if nds { rom_file_name } else { rom_file_name.rsplit_once('.').map(|(n, _)| n).unwrap_or(rom_file_name) };
    fixed_str(&mut h[0x140..0x240], rom_name);
    fixed_str(&mut h[0x240..0x340], rom_file_name);
    h[0x340..0x360].copy_from_slice(blake3::hash(rom).as_bytes());
    if !nds {
        h[0x360..0x380].copy_from_slice(blake3::hash(boot_rom).as_bytes());
    }
    // Crop fields, timer offset and packet_stream_end stay 0.
    h[0x7FC..0x800].copy_from_slice(b"RINA");
    h
}

/// One frame's input as the console's replay encoding stores it.
fn encode_input(format: ReplayFormat, mask: u32) -> Vec<u8> {
    match format.input_bytes {
        1 => vec![mask as u8],
        2 => emu::Buttons(mask).to_gba_keys().to_le_bytes().to_vec(),
        _ => emu::Buttons(mask).to_nds_input().to_le_bytes().to_vec(),
    }
}

/// The packet stream: a keyframe holding `start_state`, then the frames of `inputs` (button masks
/// as the driver pressed them).
fn packets(format: ReplayFormat, start_state: &[u8], inputs: &[u32]) -> Vec<u8> {
    let mut p = Vec::with_capacity(start_state.len() + inputs.len() * 5 + 64);
    let first = inputs.first().copied().unwrap_or(0);
    p.push(PACKET_KEYFRAME);
    bytes(&mut p, &encode_input(format, first)); // input
    p.extend_from_slice(&0x0100u16.to_le_bytes()); // speed 1.0
    varint(&mut p, 0); // elapsed_frames
    varint(&mut p, 0); // elapsed_millis
    varint(&mut p, 0); // counters
    bytes(&mut p, start_state);
    let mut last = first;
    for &mask in inputs {
        if mask != last {
            let data = encode_input(format, mask);
            p.push(match data.len() {
                1 => PACKET_CHANGE_INPUT_8,
                2 => PACKET_CHANGE_INPUT_16,
                _ => PACKET_CHANGE_INPUT_32,
            });
            p.extend_from_slice(&data);
            last = mask;
        }
        p.push(PACKET_NEXT_FRAME);
        varint(&mut p, FRAME_MILLIS);
    }
    p
}

/// Write `inputs` (one button mask per frame) played from `start_state` as a replay of `game`'s ROM
/// on `machine`.
pub fn write_shuckie_replay(
    path: &Path,
    game: &Game,
    machine: MachineKind,
    rom_path: &Path,
    start_state: &[u8],
    inputs: &[u32],
) -> Result<()> {
    let rom_file_name = rom_path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let format = game.backend.replay_format(machine);
    let boot_rom = boot_rom_for(machine, &game.paths)?;
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).with_context(|| format!("creating {}", path.display()))?);
    f.write_all(&header(format, &game.rom, &boot_rom, &rom_file_name))?;
    f.write_all(&packets(format, start_state, inputs))?;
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
    let start = driver.start_state(emu.as_mut(), index);
    let rec = driver.run(emu.as_mut(), index, None);
    let inputs = rec.inputs.as_deref().unwrap_or_default();
    write_shuckie_replay(path, driver.game, driver.machine, rom_path, &start, inputs)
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

    const GBC: ReplayFormat = ReplayFormat { console: 3, core: emu::CORE_VERSION, input_bytes: 1 };
    const GBA: ReplayFormat = ReplayFormat { console: 4, core: emu::gba::CORE_NAME, input_bytes: 2 };

    /// A tiny reader of what we write (Game Boy encoding): (keyframe input, state, input per frame).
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
        let h = header(GBC, b"rom bytes", b"boot", "crystal.gbc");
        assert_eq!(h.len(), HEADER_LEN);
        assert_eq!(&h[0..4], b"NIDO");
        assert_eq!(&h[0x7FC..], b"RINA");
        assert_eq!(u32::from_le_bytes(h[4..8].try_into().unwrap()), REPLAY_VERSION);
        assert_eq!(u32::from_le_bytes(h[8..12].try_into().unwrap()), 3);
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
        let inputs = [0u32, 0, 0x10, 0x10, 0, 0x20, 0x20, 0x20, 0];
        let (first, st, frames) = decode(&packets(GBC, &state, &inputs));
        assert_eq!(first, 0);
        assert_eq!(st, state);
        assert_eq!(frames, inputs.map(|x| x as u8));
        let (first, _, frames) = decode(&packets(GBC, &state, &[0x10, 0x10, 0]));
        assert_eq!(first, 0x10);
        assert_eq!(frames, [0x10, 0x10, 0]);
    }

    #[test]
    fn gba_inputs_are_keyinput_words() {
        // A (driver bit 4) is KEYINPUT bit 0; Start (bit 7) is bit 3.
        let p = packets(GBA, &[1, 2, 3], &[0, 0x10, 0x80]);
        // keyframe: F0, varint 2, [00 00], speed, 0, 0, 0, state
        assert_eq!(&p[..4], &[PACKET_KEYFRAME, 1, 2, 0]);
        let tail = &p[p.len() - 15..];
        assert_eq!(tail, &[0x80, 1, 17, 0x82, 1, 0, 0x80, 1, 17, 0x82, 8, 0, 0x80, 1, 17][..]);
    }

    #[test]
    fn nds_header_and_inputs() {
        const NDS: ReplayFormat = ReplayFormat { console: CONSOLE_NDS, core: "melonDS", input_bytes: 4 };
        let h = header(NDS, b"rom", b"", "4-Platinum v6.nds");
        assert!(h[0x140..0x240].starts_with(b"4-Platinum v6.nds "));
        assert!(h[0x360..0x380].iter().all(|&b| b == 0));
        // A touch at (0x80, 0x30): pen bit 12, x and y in the top bytes.
        let t = emu::Buttons::touch(0x80, 0x30).0;
        let p = packets(NDS, &[9], &[0, t]);
        let tail = &p[p.len() - 11..];
        assert_eq!(tail, &[0x80, 1, 17, 0x83, 0x00, 0x10, 0x80, 0x30, 0x80, 1, 17][..]);
    }

    #[test]
    fn replays_dir() {
        let p = Path::new("A:/x/UserData/crystal.gbc-data/save states/a.save_state");
        assert_eq!(replays_dir_for(p).unwrap(), Path::new("A:/x/UserData/crystal.gbc-data/replays"));
        assert!(replays_dir_for(Path::new("C:/tmp/a.save_state")).is_none());
    }
}
