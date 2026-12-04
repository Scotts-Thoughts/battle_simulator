//! Double-clicking a `.battlesim` bundle opens it in the app. The app has no installer, so it
//! registers the file type itself, for the current Windows user only (no admin rights needed):
//!
//! - `HKCU\Software\Classes\.battlesim` = `BattleSimulator.Bundle`
//! - `HKCU\Software\Classes\BattleSimulator.Bundle\shell\open\command` = `"<this exe>" "%1"`
//! - `...\BattleSimulator.Bundle\DefaultIcon` = `"<this exe>",0` (the Porygon-Z icon)
//!
//! A release build does it when it starts, if no copy is registered yet or the registered exe is
//! gone (moved or deleted); the Save tab's Bundle card can point it at the copy that's running.
//! Windows then starts `battlesim-gui.exe <file>`, and `main.rs` opens the file. If someone picked
//! another program for `.battlesim` in Windows' "Open with" (Windows keeps that choice per user),
//! that choice wins until they pick Battle Simulator there.

use crate::bundle;
use std::path::PathBuf;

const PROG_ID: &str = "BattleSimulator.Bundle";

/// Which copy of the app opens `.battlesim` files.
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    /// This copy.
    ThisCopy,
    /// Another copy of the app (the exe's path).
    Other(PathBuf),
    /// Nothing registered, or a registered exe that's gone.
    None,
    /// Not on Windows.
    Unsupported,
}

/// The exe Windows starts for a `.battlesim` file, from the open command.
fn exe_of(command: &str) -> Option<PathBuf> {
    let c = command.trim();
    let path = match c.strip_prefix('"') {
        Some(rest) => rest.split('"').next()?,
        None => c.split_whitespace().next()?,
    };
    (!path.is_empty()).then(|| PathBuf::from(path))
}

fn same_file(a: &std::path::Path, b: &std::path::Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a.as_os_str().eq_ignore_ascii_case(b.as_os_str()),
    }
}

pub fn status() -> Status {
    if !cfg!(windows) {
        return Status::Unsupported;
    }
    let Ok(me) = std::env::current_exe() else { return Status::None };
    let ext_ok = reg::get(&format!(".{}", bundle::EXTENSION)).as_deref() == Some(PROG_ID);
    match reg::get(&format!("{PROG_ID}\\shell\\open\\command")).as_deref().and_then(exe_of) {
        Some(exe) if ext_ok && same_file(&exe, &me) => Status::ThisCopy,
        Some(exe) if ext_ok && exe.is_file() => Status::Other(exe),
        _ => Status::None,
    }
}

/// Make this copy the one that opens `.battlesim` files.
pub fn register() -> anyhow::Result<()> {
    anyhow::ensure!(cfg!(windows), "file types are only registered on Windows");
    let me = std::env::current_exe()?;
    let exe = me.display().to_string();
    reg::set(&format!(".{}", bundle::EXTENSION), PROG_ID)?;
    reg::set(PROG_ID, "Battle Simulator bundle")?;
    reg::set(&format!("{PROG_ID}\\DefaultIcon"), &format!("\"{exe}\",0"))?;
    reg::set(&format!("{PROG_ID}\\shell\\open\\command"), &format!("\"{exe}\" \"%1\""))?;
    reg::changed();
    Ok(())
}

/// On startup: register this copy if no working copy is registered. A build made with cargo in
/// debug mode never does (it would take over from the copy actually in use).
pub fn register_if_missing() {
    if cfg!(debug_assertions) || status() != Status::None {
        return;
    }
    if let Err(e) = register() {
        eprintln!("couldn't register .{}: {e:#}", bundle::EXTENSION);
    }
}

#[cfg(windows)]
mod reg {
    use std::ffi::c_void;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ, RegCloseKey, RegCreateKeyExW, RegGetValueW,
        RegSetValueExW,
    };
    use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn classes(key: &str) -> Vec<u16> {
        wide(&format!("Software\\Classes\\{key}"))
    }

    /// The default value of `HKCU\Software\Classes\<key>`.
    pub fn get(key: &str) -> Option<String> {
        let sub = classes(key);
        let mut buf = vec![0u16; 2048];
        let mut bytes = (buf.len() * 2) as u32;
        let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, sub.as_ptr(), std::ptr::null(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr() as *mut c_void, &mut bytes) };
        if r != 0 {
            return None;
        }
        let len = (bytes as usize / 2).saturating_sub(1).min(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]).trim_end_matches('\0').to_owned())
    }

    /// Set the default value of `HKCU\Software\Classes\<key>`, creating the key.
    pub fn set(key: &str, value: &str) -> anyhow::Result<()> {
        let sub = classes(key);
        let mut h: HKEY = std::ptr::null_mut();
        let r = unsafe {
            RegCreateKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, std::ptr::null(), REG_OPTION_NON_VOLATILE, KEY_SET_VALUE, std::ptr::null(), &mut h, std::ptr::null_mut())
        };
        anyhow::ensure!(r == 0, "creating HKCU\\Software\\Classes\\{key} (error {r})");
        let data = wide(value);
        let r = unsafe { RegSetValueExW(h, std::ptr::null(), 0, REG_SZ, data.as_ptr() as *const u8, (data.len() * 2) as u32) };
        unsafe { RegCloseKey(h) };
        anyhow::ensure!(r == 0, "writing HKCU\\Software\\Classes\\{key} (error {r})");
        Ok(())
    }

    /// Tell Explorer, so the icon and double-click work without signing out.
    pub fn changed() {
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as _, SHCNF_IDLIST, std::ptr::null(), std::ptr::null()) };
    }
}

#[cfg(not(windows))]
mod reg {
    pub fn get(_: &str) -> Option<String> {
        None
    }
    pub fn set(_: &str, _: &str) -> anyhow::Result<()> {
        anyhow::bail!("not on Windows")
    }
    pub fn changed() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_exe_from_the_open_command() {
        assert_eq!(exe_of(r#""C:\Program Files\B S\battlesim-gui.exe" "%1""#), Some(PathBuf::from(r"C:\Program Files\B S\battlesim-gui.exe")));
        assert_eq!(exe_of(r#"C:\bs\battlesim-gui.exe "%1""#), Some(PathBuf::from(r"C:\bs\battlesim-gui.exe")));
        assert_eq!(exe_of("  "), None);
    }
}
