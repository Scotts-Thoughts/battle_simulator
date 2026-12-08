//! Writing a battle as an MP4. Runs keep only their results, so the battle is played again on the
//! emulator, as the viewer does (same seed, same random stream), and each frame it draws goes
//! straight to ffmpeg. Nothing has to be carried by a replay, so this works for every game and
//! every RNG mode, native engine battles included. No sound: the machines do not keep any.

use crate::driver::{Driver, RunConfig, RunProgress, RunRecord};
use anyhow::{Context, Result, bail};
use emu::Machine;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

/// Frames left out at the start: the state can be from the middle of a frame, so a Game Boy draws
/// only the rest of the first one, and the DS draws its 3D layer a frame late.
const SETTLE: u64 = 2;

/// The speeds a video can be written at.
pub const SPEEDS: [u32; 3] = [1, 2, 4];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// 1 is the console's own speed; at `n`, every `n`th frame is kept.
    pub speed: u32,
    /// Only these turns, both included (the battle's intro goes with turn 1); `None` is all of it.
    pub turns: Option<(u32, u32)>,
}

impl Default for Options {
    fn default() -> Self {
        Options { speed: 1, turns: None }
    }
}

impl Options {
    /// Whether the frame after `seen` frames of the clip, in `turn`, is written.
    fn keeps(&self, turn: u32, seen: u64) -> bool {
        self.in_clip(turn) && seen.is_multiple_of(self.speed.max(1) as u64)
    }

    fn in_clip(&self, turn: u32) -> bool {
        self.turns.is_none_or(|(from, to)| (from..=to).contains(&turn.max(1)))
    }

    fn past_clip(&self, turn: u32) -> bool {
        self.turns.is_some_and(|(_, to)| turn > to)
    }
}

/// ffmpeg: on the PATH, or where winget links it (a program started before the install has an
/// older PATH).
fn find_ffmpeg() -> Result<PathBuf> {
    let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    let on_path = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default();
    let winget = std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Microsoft/WinGet/Links"));
    on_path
        .into_iter()
        .chain(winget)
        .map(|d| d.join(name))
        .find(|p| p.is_file())
        .context("writing a video needs ffmpeg, which was not found (install it with: winget install Gyan.FFmpeg)")
}

/// The console's frame rate (clock / clocks per frame), as ffmpeg takes it.
fn frame_rate(size: (u16, u16)) -> &'static str {
    match size {
        (256, 384) => "33513982/560190",
        // Game Boy and Game Boy Advance alike.
        _ => "262144/4389",
    }
}

/// Enlarged with hard pixel edges: both DS screens at 2x (512x768); the others by whole pixels
/// past 1080 lines and then down to exactly 1080 (1200x1080 Game Boy, 1620x1080 Game Boy Advance).
fn filter(size: (u16, u16)) -> String {
    let enlarge = match size {
        (256, 384) => "scale=iw*2:ih*2:flags=neighbor".to_string(),
        (_, h) => format!("scale=iw*{0}:ih*{0}:flags=neighbor,scale=-2:1080:flags=area", 1080u32.div_ceil(h as u32)),
    };
    format!("{enlarge},scale=out_color_matrix=bt709:out_range=tv,format=yuv420p")
}

/// An ffmpeg taking frames; killed if dropped before [`Encoder::finish`].
struct Encoder {
    child: Child,
    errors: Option<std::thread::JoinHandle<String>>,
    buf: Vec<u8>,
}

impl Encoder {
    fn start(ffmpeg: &Path, size: (u16, u16), out: &Path) -> Result<Encoder> {
        let mut cmd = Command::new(ffmpeg);
        cmd.args(["-hide_banner", "-loglevel", "error", "-y", "-f", "rawvideo", "-pixel_format", "bgra"]);
        cmd.args(["-video_size", &format!("{}x{}", size.0, size.1), "-framerate", frame_rate(size), "-i", "-"]);
        cmd.args(["-vf", &filter(size), "-c:v", "libx264", "-preset", "veryfast", "-crf", "16"]);
        cmd.args(["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv"]);
        cmd.args(["-movflags", "+faststart", "-f", "mp4"]).arg(out);
        cmd.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: no console flashing up over the app.
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd.spawn().with_context(|| format!("starting {}", ffmpeg.display()))?;
        let mut stderr = child.stderr.take().expect("ffmpeg's piped stderr");
        let errors = std::thread::spawn(move || {
            let mut s = Vec::new();
            let _ = stderr.read_to_end(&mut s);
            String::from_utf8_lossy(&s).trim().to_string()
        });
        Ok(Encoder { child, errors: Some(errors), buf: Vec::new() })
    }

    fn frame(&mut self, pixels: &[u32]) -> std::io::Result<()> {
        self.buf.clear();
        self.buf.extend(pixels.iter().flat_map(|p| p.to_le_bytes()));
        self.child.stdin.as_mut().expect("ffmpeg's piped stdin").write_all(&self.buf)
    }

    /// Close the stream and wait for the file; ffmpeg's own words if it failed.
    fn finish(mut self) -> Result<()> {
        drop(self.child.stdin.take());
        let status = self.child.wait()?;
        let errors = self.errors.take().and_then(|e| e.join().ok()).unwrap_or_default();
        if !status.success() {
            bail!("ffmpeg failed ({status}): {errors}");
        }
        Ok(())
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // After `finish` it has already exited and both do nothing.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Play run `index` again and write it to `path`; `None` if `on_frame` (given the frames played
/// so far) returned false, which cancels. The record is the battle's, cut short if the clip ends
/// before the battle does. `path` is only replaced once the video is complete.
pub fn export_run(driver: &Driver, index: u64, path: &Path, options: Options, on_frame: &mut dyn FnMut(u64) -> bool) -> Result<Option<RunRecord>> {
    let ffmpeg = find_ffmpeg()?;
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let result = write(driver, index, &part, &ffmpeg, options, on_frame);
    match result {
        Ok(Some(record)) => {
            std::fs::rename(&part, path).with_context(|| format!("writing {}", path.display())).inspect_err(|_| {
                let _ = std::fs::remove_file(&part);
            })?;
            Ok(Some(record))
        }
        other => {
            let _ = std::fs::remove_file(&part);
            other
        }
    }
}

fn write(driver: &Driver, index: u64, part: &Path, ffmpeg: &Path, options: Options, on_frame: &mut dyn FnMut(u64) -> bool) -> Result<Option<RunRecord>> {
    // Kept inputs make the driver play on until the fainted Pokémon is off the screen.
    let driver = Driver { config: RunConfig { keep_inputs: true, ..driver.config.clone() }, ..*driver };
    let mut emu = driver.emulator();
    emu.set_rendering(true);
    let mut encoder = Encoder::start(ffmpeg, emu.frame_dimensions(), part)?;
    let (mut seen, mut written) = (0u64, 0u64);
    let mut cancelled = false;
    let mut failed = false;
    let mut hook = |m: &dyn Machine, p: &RunProgress| -> bool {
        if !on_frame(p.frame) {
            cancelled = true;
            return false;
        }
        if options.past_clip(p.turn) {
            return false;
        }
        if p.frame <= SETTLE {
            return true;
        }
        if options.keeps(p.turn, seen) {
            if encoder.frame(m.frame_pixels()).is_err() {
                // ffmpeg has gone; `finish` says why.
                failed = true;
                return false;
            }
            written += 1;
        }
        seen += options.in_clip(p.turn) as u64;
        true
    };
    let record = driver.run(emu.as_mut(), index, Some(&mut hook));
    if cancelled {
        return Ok(None);
    }
    if written == 0 && !failed {
        bail!("the battle has no such turns (it lasted {})", record.turns);
    }
    encoder.finish()?;
    if failed {
        bail!("ffmpeg stopped before the battle ended");
    }
    Ok(Some(record))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clip_keeps_its_turns_at_its_speed() {
        let o = Options { speed: 2, turns: Some((1, 2)) };
        // The intro (turn 0) belongs to turn 1.
        assert!(o.keeps(0, 0) && !o.keeps(0, 1) && o.keeps(2, 4));
        assert!(!o.keeps(3, 4) && o.past_clip(3) && !o.past_clip(2));
        assert!(!Options { speed: 1, turns: Some((2, 3)) }.keeps(0, 0));
        assert!((0..9).all(|t| Options::default().keeps(t, 7) && !Options::default().past_clip(t)));
    }
}
