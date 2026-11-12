"""Generate the Rust stubs every ported C function starts from (one `todo!()` per function), so
the parts of the port compile on their own while they are written in parallel.

python crates/gen4_native/tools/gen_stubs.py A:/decomps/pokeplatinum crates/gen4_native/src

Each C file is split into parts by line; a function belongs to the part its definition starts in.
Functions are methods of `Battle` named in snake case after the C name.
"""
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
out = Path(sys.argv[2])

# (C file, [(rust file, first line, last line)])
PARTS = [
    ("src/battle/battle_lib.c", [("lib1.rs", 1, 4100), ("lib2.rs", 4101, 99999)]),
    ("src/battle/battle_script.c", [("script/cmds1.rs", 1, 4050), ("script/cmds2.rs", 4051, 8100), ("script/cmds3.rs", 8101, 99999)]),
    ("src/battle/battle_controller_player.c", [("server.rs", 1, 99999)]),
    ("src/battle/trainer_ai/trainer_ai.c", [("ai.rs", 1, 99999)]),
]

# Functions the framework (battle.rs, script/mod.rs, client.rs) implements by hand.
FRAMEWORK = {
    "BattleSystem_LoadScript", "BattleSystem_CallScript", "BattleSystem_PopScript",
    "BattleIO_EnqueueVal", "BattleIO_DequeueVal", "BattleIO_QueueIsEmpty", "BattleIO_UpdateTimeout",
    "BattleIO_ClearBuffer", "BattleScript_Exec", "BattleContext_New", "BattleContext_Free",
    "BattleContext_Main", "BattleContext_IOBufferVal",
}


def snake(name):
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name)
    s = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", s)
    s = s.lower().replace("__", "_")
    if s in ("move", "type", "match", "loop", "ref", "box", "fn", "self", "use", "mod", "crate"):
        s += "_"
    return s


SCALAR = {
    "int": "i32", "s32": "i32", "u32": "u32", "u16": "u16", "u8": "u8", "s8": "i8", "s16": "i16",
    "BOOL": "bool", "unsigned": "u32", "fx32": "i32",
}


def rtype(t):
    t = t.replace("const ", "").strip()
    if t.startswith("enum "):
        return "i32"
    if t in SCALAR:
        return SCALAR[t]
    return None


def param(p):
    """(rust param or None to drop, ok)."""
    p = p.replace("const ", "").strip()
    if p in ("void", ""):
        return None, True
    m = re.match(r"(.+?)\s*(\*+)?\s*(\w+)(\[\w*\])?$", p)
    if not m:
        return f"/* {p} */", False
    ty, star, name, arr = m.group(1).strip(), m.group(2) or "", m.group(3), m.group(4)
    ty = ty.replace("*", "").strip()
    if ty in ("BattleSystem", "BattleContext") and star:
        return None, True
    rn = snake(name)
    if arr:
        st = rtype(ty)
        return (f"{rn}: &mut [{st}]" if st else f"{rn}: /* {p} */"), st is not None
    if star == "*":
        st = rtype(ty)
        if st:
            return f"{rn}: &mut {st}", True
        if ty in ("BattleMessage", "BattleMon", "Pokemon", "MoveTable", "AIContext"):
            return f"{rn}: &mut {ty}", True
        if ty == "void":
            return f"{rn}: &mut [u8]", True
        return f"{rn}: /* {p} */", False
    st = rtype(ty)
    if st:
        return f"{rn}: {st}", True
    if ty in ("BattleMessage",):
        return f"{rn}: {ty}", True
    return f"{rn}: /* {p} */", False


defn = re.compile(r"^(static\s+)?(inline\s+)?([A-Za-z_][\w ]*?[\w\*])\s*(\*?)\s*\b([A-Za-z_]\w*)\(([^)]*)\)\s*\n\{", re.M)

for cfile, parts in PARTS:
    text = (root / cfile).read_text(encoding="utf-8")
    funcs = []
    for m in defn.finditer(text):
        line = text.count("\n", 0, m.start()) + 1
        static, ret, ptr, name, params = m.group(1), m.group(3).strip(), m.group(4), m.group(5), m.group(6)
        if ret in ("return", "else", "if"):
            continue
        funcs.append((line, bool(static), ret + ptr, name, " ".join(params.split())))
    for rust, first, last in parts:
        mine = [f for f in funcs if first <= f[0] <= last]
        lines = [
            f"//! Port of `{cfile}` (Platinum), lines {first}-{min(last, text.count(chr(10)) + 1)}. Each function is the C",
            "//! function of the same name in snake case; the doc line names it and its C line.",
            "#![allow(unused_variables, unused_mut, unused_assignments, non_snake_case, clippy::all)]",
            "",
            "use crate::prelude::*;",
            "",
            "impl<'e> Battle<'e> {",
        ]
        for line, static, ret, name, params in mine:
            if name in FRAMEWORK:
                continue
            ps = []
            ok = True
            for p in params.split(","):
                rp, good = param(p)
                ok &= good
                if rp:
                    ps.append(rp)
            rt = "" if ret == "void" else rtype(ret)
            if rt is None:
                rt = f"/* {ret} */ i32"
                ok = False
            sig = ", ".join(["&mut self"] + ps)
            ret_s = f" -> {rt}" if rt else ""
            vis = "pub(crate) " if static else "pub "
            note = "" if ok else "  // CHECK the signature"
            lines.append(f"    /// `{name}` ({cfile.split('/')[-1]}:{line}).{note}")
            if "SysTask" in params:
                lines.append(f"    // {ret} {name}({params}) is a task: port it as synchronous code where it is started.")
                continue
            lines.append(f"    {vis}fn {snake(name)}({sig}){ret_s} {{")
            lines.append(f"        todo!(\"{name}\")")
            lines.append("    }")
            lines.append("")
        lines.append("}")
        p = out / rust
        if p.exists() and "--force" not in sys.argv:
            print(f"{rust} exists (ported code); not overwritten (--force to)", file=sys.stderr)
            continue
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text("\n".join(lines) + "\n", encoding="utf-8")
        print(f"{rust}: {len(mine)} functions", file=sys.stderr)
