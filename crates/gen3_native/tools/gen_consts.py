"""Generate src/consts.rs from the decomps' headers (stp-pokeemerald, stp-pokefirered).

Constants keep their C names. A constant with the same value in both games is at the top level;
one whose value differs, or that only one game has, is in `consts::emerald` or `consts::firered`
(so ported code has to say which game it means). Every value is a `u32` (negative ones `i32`).

python tools/gen_consts.py A:/decomps
"""
import os, re, sys

HEADERS = [
    'include/constants/global.h', 'include/constants/battle.h', 'include/constants/battle_ai.h',
    'include/constants/battle_anim.h', 'include/constants/battle_move_effects.h',
    'include/constants/battle_script_commands.h', 'include/constants/battle_string_ids.h',
    'include/constants/battle_setup.h', 'include/constants/abilities.h', 'include/constants/moves.h',
    'include/constants/items.h', 'include/constants/item_effects.h', 'include/constants/hold_effects.h',
    'include/constants/pokemon.h', 'include/constants/species.h', 'include/constants/trainers.h',
    'include/constants/flags.h', 'include/constants/vars.h', 'include/constants/item.h',
    'include/constants/opponents.h', 'include/constants/battle_frontier.h', 'include/constants/battle_palace.h',
    'include/constants/battle_arena.h', 'include/constants/songs.h', 'include/constants/game_stat.h',
    'include/constants/_stp_vars.h', 'include/constants/party_menu.h', 'include/constants/easy_chat.h',
    'include/constants/weather.h', 'include/constants/field_weather.h',
    'include/battle.h', 'include/battle_controllers.h', 'include/battle_ai_script_commands.h',
    'include/battle_script_commands.h', 'include/battle_util.h', 'include/battle_main.h', 'include/pokemon.h',
    'include/item.h', 'include/battle_message.h', 'include/random.h', 'include/battle_ai_switch_items.h',
    'include/global.h', 'include/main.h', 'include/data.h', 'include/battle_interface.h', 'include/battle_setup.h',
    'include/gba/io_reg.h', 'include/battle_anim.h', 'include/battle_gfx_sfx_util.h', 'include/config.h',
    'include/constants/battle_tower.h', 'include/constants/trainer_tower.h', 'include/constants/game_stat.h',
    'include/constants/battle_pyramid.h', 'include/constants/battle_pike.h', 'include/constants/battle_dome.h',
    'include/constants/battle_factory.h', 'include/constants/union_room.h',
]


def cexpr(e, values, local={}):
    e = e.split('//')[0]
    e = re.sub(r'/\*.*?\*/', '', e).strip()
    if not e:
        return None
    e = re.sub(r'\((?:u8|u16|u32|s8|s16|s32|int|unsigned|unsigned int)\)', '', e)
    e = re.sub(r'\b(0x[0-9A-Fa-f]+|\d+)[uUlL]+\b', r'\1', e)
    if re.search(r'["\'{}\[\]]|\w\s*\(|->|\.\w', e) or '?' in e:
        return None
    toks = re.findall(r'\b[A-Za-z_]\w*', e)
    for t in toks:
        if t not in values and t not in local:
            return None
    py = re.sub(r'\b[A-Za-z_]\w*', lambda m: f'({local.get(m.group(0), values.get(m.group(0)))})', e)
    py = py.replace('/', '//').replace('&&', ' and ').replace('||', ' or ').replace('!', ' not ').replace(' not =', '!=')
    try:
        v = eval(py, {}, {})
    except Exception:
        return None
    if isinstance(v, bool):
        v = int(v)
    if not isinstance(v, int):
        return None
    return v


def read_game(folder):
    values = {}
    order = []
    defines = []
    for f in HEADERS:
        p = os.path.join(folder, f)
        if not os.path.exists(p):
            continue
        text = open(p, encoding='utf-8', errors='replace').read()
        text = re.sub(r'/\*.*?\*/', '', text, flags=re.S)
        text = re.sub(r'//[^\n]*', '', text)
        text = text.replace('\\\n', ' ')
        for m in re.finditer(r'^\s*#define\s+([A-Za-z_]\w*)[ \t]+(.+)$', text, flags=re.M):
            defines.append((m.group(1), m.group(2), f))
        for m in re.finditer(r'enum\s*\w*\s*\{(.*?)\}', text, flags=re.S):
            cur = -1
            for item in m.group(1).split(','):
                item = item.strip()
                if not item:
                    continue
                mm = re.match(r'([A-Za-z_]\w*)\s*(?:=\s*(.+))?$', item, flags=re.S)
                if not mm:
                    continue
                name, expr = mm.group(1), mm.group(2)
                if expr is not None:
                    v = cexpr(expr.strip(), values)
                    if v is None:
                        continue
                    cur = v
                else:
                    cur += 1
                if name not in values:
                    values[name] = cur
                    order.append(name)
    # #defines can refer to each other in any order: iterate to a fixed point.
    for _ in range(12):
        changed = False
        for name, expr, f in defines:
            if name in values or name.endswith('_H') or name.startswith('GUARD_'):
                continue
            v = cexpr(expr, values)
            if v is not None:
                values[name] = v
                order.append(name)
                changed = True
        if not changed:
            break
    return values, order


def rust(name, v):
    if v < 0:
        return f'pub const {name}: i32 = {v};'
    if v > 0xFFFFFFFF:
        return f'pub const {name}: u64 = {v:#x};'
    return f'pub const {name}: u32 = {v if v < 256 else hex(v)};'


def main():
    root = sys.argv[1]
    here = os.path.dirname(os.path.abspath(__file__))
    em, em_order = read_game(os.path.join(root, 'stp-pokeemerald'))
    fr, fr_order = read_game(os.path.join(root, 'stp-pokefirered'))
    out = ['//! Generated by `tools/gen_consts.py` from the decomps\' headers: every constant under its C',
           '//! name. The same value in both games: here; different or one game only: in `emerald` or',
           '//! `firered`.', '#![allow(non_upper_case_globals, dead_code, clippy::all)]', '']
    common = [n for n in em_order if n in fr and fr[n] == em[n]]
    seen = set()
    for n in common:
        if n in seen:
            continue
        seen.add(n)
        out.append(rust(n, em[n]))
    for game, vals, order, other in (('emerald', em, em_order, fr), ('firered', fr, fr_order, em)):
        out.append('')
        out.append(f'/// {game.capitalize()}\'s values where the games differ, and its own constants.')
        out.append(f'pub mod {game} {{')
        s2 = set()
        for n in order:
            if n in s2 or (n in other and other[n] == vals[n]):
                continue
            s2.add(n)
            out.append('    ' + rust(n, vals[n]))
        out.append('}')
    out.append('')
    open(os.path.join(here, '..', 'src', 'consts.rs'), 'w', newline='\n').write('\n'.join(out))
    print(len(common), 'common;', sum(1 for l in out if l.startswith('    pub const')), 'per game')


main()
