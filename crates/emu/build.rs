//! Builds the mGBA shim against the mGBA sources Super Shuckie vendors, and links the `libmgba.a`
//! Super Shuckie's build produced (MSYS2 UCRT64 gcc, the toolchain this workspace builds with), so
//! both programs run the very same Game Boy Advance core.
//!
//! Override the locations with BATTLESIM_MGBA_SRC (the mGBA source tree) and BATTLESIM_MGBA_LIB
//! (the directory holding libmgba.a).

use std::env;
use std::path::PathBuf;

const DEFAULT_MGBA_SRC: &str = "A:/Programs/supershuckie/mgba-rs/mgba";
const DEFAULT_MGBA_LIB: &str = "A:/Programs/supershuckie/build/mgba";

fn main() {
    println!("cargo:rerun-if-changed=shim/gba_shim.c");
    println!("cargo:rerun-if-env-changed=BATTLESIM_MGBA_SRC");
    println!("cargo:rerun-if-env-changed=BATTLESIM_MGBA_LIB");

    let src = PathBuf::from(env::var("BATTLESIM_MGBA_SRC").unwrap_or_else(|_| DEFAULT_MGBA_SRC.into()));
    let lib = PathBuf::from(env::var("BATTLESIM_MGBA_LIB").unwrap_or_else(|_| DEFAULT_MGBA_LIB.into()));
    if !src.join("include/mgba/core/core.h").exists() {
        panic!("mGBA's headers are not at {} (set BATTLESIM_MGBA_SRC)", src.display());
    }
    if !lib.join("libmgba.a").exists() {
        panic!("libmgba.a is not in {} (build Super Shuckie's cores, or set BATTLESIM_MGBA_LIB)", lib.display());
    }

    // The same configuration libmgba.a was compiled with (build/mgba/build.ninja), so the internal
    // structures the shim touches have the same layout on both sides.
    let mut b = cc::Build::new();
    b.include(src.join("include"));
    for d in [
        "BUILD_STATIC",
        "ENABLE_DIRECTORIES",
        "ENABLE_VFS",
        "ENABLE_VFS_FD",
        "HAVE_SETLOCALE",
        "HAVE_STRDUP",
        "HAVE_STRNDUP",
        "HAVE_VASPRINTF",
        "M_CORE_GB",
        "M_CORE_GBA",
        "_GNU_SOURCE",
        "NDEBUG",
    ] {
        b.define(d, None);
    }
    b.define("_FILE_OFFSET_BITS", "64");
    b.flag_if_supported("-std=gnu11");
    b.warnings(false);
    b.file("shim/gba_shim.c");
    b.compile("battlesim_gba_shim");

    println!("cargo:rustc-link-search=native={}", lib.display());
    println!("cargo:rustc-link-lib=static=mgba");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        for l in ["shlwapi", "ws2_32", "ole32", "shell32", "uuid"] {
            println!("cargo:rustc-link-lib=dylib={l}");
        }
    }
}
