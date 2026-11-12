"""Generate the Rust stubs every ported C function starts from (one `unsupported` per function),
so the parts of the port compile on their own while they are written in parallel, and the
registry of `void f(void)` functions the engine calls through function pointers (battle script
and AI commands, `gBattleMainFunc`, the turn-action tables).

python tools/gen_stubs.py A:/decomps/stp-pokeemerald src [--only-registry]

Each C file is split into parts by line; a function belongs to the part its definition starts in.
Functions are methods of `Battle` named in snake case after the C name (static functions that
share a name with another file's get the file's prefix). A part file that exists is not
overwritten (the registry always is).
"""
import os, re, sys

# (C file, prefix for clashing statics, [(rust file, first line, last line)])
PARTS = [
    ('src/battle_main.c', 'main', [('battle_main.rs', 1, 99999)]),
    ('src/battle_util.c', 'util', [('battle_util.rs', 1, 99999)]),
    ('src/battle_util2.c', 'util2', [('battle_main.rs', 1, 99999)]),
    ('src/battle_script_commands.c', 'cmd', [('cmds1.rs', 1, 3600), ('cmds2.rs', 3601, 7100), ('cmds3.rs', 7101, 99999)]),
    ('src/battle_ai_script_commands.c', 'ai', [('ai.rs', 1, 99999)]),
    ('src/battle_ai_switch_items.c', 'ai_switch', [('ai_switch.rs', 1, 99999)]),
    ('src/battle_controllers.c', 'ctrl', [('controllers.rs', 1, 99999)]),
    ('src/battle_controller_player.c', 'player', [('controller_player.rs', 1, 99999)]),
    ('src/battle_controller_opponent.c', 'opponent', [('controller_opponent.rs', 1, 99999)]),
    ('src/pokemon.c', 'mon', [('pokemon.rs', 1, 99999)]),
]

# Other files: only the functions the battle files above call (`misc.rs`).
MISC = ['src/item.c', 'src/event_data.c', 'src/berry.c', 'src/pokedex.c', 'src/overworld.c', 'src/battle_tv.c',
        'src/battle_setup.c', 'src/battle_gfx_sfx_util.c', 'src/battle_interface.c', 'src/recorded_battle.c',
        'src/party_menu.c', 'src/util.c', 'gflib/string_util.c', 'src/battle_message.c', 'src/battle_tower.c',
        'src/battle_anim.c', 'src/trainer_hill.c', 'src/frontier_util.c', 'src/battle_pyramid.c', 'src/battle_arena.c',
        'src/battle_dome.c', 'src/battle_factory.c', 'src/battle_pike.c', 'src/battle_palace.c', 'src/link.c',
        'src/sound.c', 'src/main.c', 'src/evolution_scene.c', 'src/pokemon_summary_screen.c', 'src/rtc.c',
        'src/battle_records.c', 'src/battle_anim_mons.c', 'src/daycare.c', 'src/field_specials.c']

# Functions the framework (battle.rs) implements by hand.
FRAMEWORK = {'Random', 'Random2', 'BattleMainCB1', 'BattleMainCB2'}

SCALAR = {
    'u8': 'u8', 's8': 'i8', 'u16': 'u16', 's16': 'i16', 'u32': 'u32', 's32': 'i32', 'int': 'i32', 'unsigned': 'u32',
    'bool8': 'bool', 'bool32': 'bool', 'bool16': 'bool', 'u64': 'u64', 'char': 'u8', 'unsigned int': 'u32',
}


def snake(name):
    s = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', name)
    s = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', s)
    s = s.lower().replace('__', '_')
    if s in ('move', 'type', 'match', 'loop', 'ref', 'box', 'fn', 'self', 'use', 'mod', 'crate', 'random'):
        s += '_'
    return s


def rtype(t):
    t = t.replace('const ', '').replace('static ', '').replace('inline ', '').strip()
    if t.startswith('enum '):
        return 'u32'
    return SCALAR.get(t)


def param(p):
    p = re.sub(r'\bconst\b', '', p).strip()
    p = re.sub(r'\s+', ' ', p)
    if p in ('void', ''):
        return None
    if '(*' in p:  # function pointer
        m = re.search(r'\(\*\s*(\w+)\)', p)
        return f'{snake(m.group(1)) if m else "f"}: u32 /* {p} */'
    m = re.match(r'(.+?)\s*(\*+)?\s*(\w+)\s*(\[[^\]]*\])*$', p)
    if not m:
        return f'_x: u32 /* {p} */'
    ty, star, name, arr = m.group(1).strip(), m.group(2) or '', m.group(3), m.group(4)
    if ty.endswith('*'):
        star += '*'
        ty = ty.rstrip('*').strip()
    rn = snake(name)
    if star or arr:
        return f'{rn}: u32 /* {p} (an address) */'
    st = rtype(ty)
    if st:
        return f'{rn}: {st}'
    return f'{rn}: u32 /* {p} */'


def functions(path):
    text = open(path, encoding='latin-1').read()
    lines = text.split('\n')
    lines = [re.sub(r'\s*//.*$', '', l) for l in lines]
    out = []
    i = 0
    while i < len(lines):
        line = lines[i]
        if re.match(r'^[A-Za-z_]', line) and '(' in line and not line.rstrip().endswith(';') and not line.startswith('#') \
                and not re.match(r'^(typedef|struct\s+\w+\s*$|enum|union|extern|static const|const|EWRAM|IWRAM|COMMON)', line):
            # gather the signature up to the opening brace
            sig = line
            j = i
            while '{' not in lines[j] and j + 1 < len(lines) and not lines[j].rstrip().endswith(';'):
                j += 1
                sig += ' ' + lines[j].strip()
            if lines[j].rstrip().endswith(';') and '{' not in sig:
                i = j + 1
                continue
            head = sig.split('{')[0].strip()
            m = re.match(r'^(.*?)\b(\w+)\s*\((.*)\)\s*$', head)
            if m and m.group(2) not in ('if', 'while', 'for', 'switch', 'return', 'sizeof'):
                ret, name, params = m.group(1).strip(), m.group(2), m.group(3)
                static = ret.startswith('static')
                ret = re.sub(r'\b(static|inline|NOINLINE|UNUSED|NAKED|__attribute__\(\(\w+\)\))\b', '', ret).strip()
                out.append((name, static, ret, params, i + 1, head))
            i = j + 1
            continue
        i += 1
    return out


def main():
    root, outdir = sys.argv[1], sys.argv[2]
    only_registry = '--only-registry' in sys.argv
    all_funcs = []
    names = {}
    for cfile, prefix, parts in PARTS:
        for f in functions(os.path.join(root, cfile)):
            all_funcs.append((cfile, prefix, parts) + f)
            names.setdefault(f[0], set()).add(cfile)
    called = set()
    for cfile, _, _ in PARTS:
        called |= set(re.findall(r'\b([A-Za-z_]\w*)\s*\(', open(os.path.join(root, cfile), encoding='latin-1').read()))
    defined = set(names)
    for cfile in MISC:
        path = os.path.join(root, cfile)
        if not os.path.exists(path):
            continue
        for f in functions(path):
            if f[0] in called and f[0] not in defined:
                defined.add(f[0])
                all_funcs.append((cfile, 'misc', [('misc.rs', 1, 99999)]) + f)
                names.setdefault(f[0], set()).add(cfile)
    by_part = {}
    registry = []
    seen_rust = {}
    for cfile, prefix, parts, name, static, ret, params, line, head in all_funcs:
        if name in FRAMEWORK:
            continue
        rust = snake(name)
        if len(names[name]) > 1 and static:
            rust = f'{prefix}_{rust}'
        if rust in seen_rust:
            rust = f'{prefix}_{rust}'
        seen_rust[rust] = name
        part = next((p for p, a, b in parts if a <= line <= b), parts[-1][0])
        ps = [x for x in (param(p) for p in split_params(params)) if x]
        rt = rtype(ret) if ret != 'void' else None
        if ret != 'void' and rt is None:
            rt = 'u32'
            ret_note = f' (returns `{ret}`: an address)'
        else:
            ret_note = ''
        sig = f'pub fn {rust}(&mut self{"".join(", " + p for p in ps)}){" -> " + rt if rt else ""}'
        body = f'self.unsupported("{name} is not ported")'
        doc = f'    /// `{head}` ({os.path.basename(cfile)}:{line}){ret_note}'
        by_part.setdefault(part, []).append(f'{doc}\n    #[allow(unused_variables)]\n    {sig} {{\n        {body}\n    }}\n')
        if ret == 'void' and not ps:
            obj = os.path.basename(cfile).replace('.c', '.o')
            registry.append((name, obj if static else None, rust))
    if not only_registry:
        for part, items in by_part.items():
            path = os.path.join(outdir, part)
            if os.path.exists(path):
                print('keeping', path)
                continue
            src = ['//! Ported from the decomp (see each function\'s C name). Generated stubs: every function', '//! hands the battle over until it is ported.', '',
                   '#![allow(unused_imports, unreachable_code, clippy::all)]', '', 'use crate::prelude::*;', '', 'impl<\'e> Battle<\'e> {']
            src += items
            src.append('}')
            open(path, 'w', newline='\n').write('\n'.join(src) + '\n')
            print('wrote', path, len(items))
    reg = ['//! Generated by `tools/gen_stubs.py`: every `void f(void)` function of the ported files, by its',
           '//! C name (and object file for a static one), for calls through function pointers.', '',
           'use crate::battle::Battle;', '',
           '/// (C name, object file of a static function, the port).',
           'pub const FUNCS: &[(&str, Option<&str>, fn(&mut Battle))] = &[']
    for name, obj, rust in registry:
        reg.append(f'    ("{name}", {"Some(" + chr(34) + obj + chr(34) + ")" if obj else "None"}, |b| b.{rust}()),')
    reg.append('];')
    open(os.path.join(outdir, 'registry.rs'), 'w', newline='\n').write('\n'.join(reg) + '\n')
    print(len(registry), 'void functions in the registry')


def split_params(s):
    out, depth, cur = [], 0, ''
    for ch in s:
        if ch == '(':
            depth += 1
        elif ch == ')':
            depth -= 1
        if ch == ',' and depth == 0:
            out.append(cur)
            cur = ''
        else:
            cur += ch
    if cur.strip():
        out.append(cur)
    return out


main()
