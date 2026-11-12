"""Generate src/layout.rs: the battle's structs and globals for Emerald and FireRed, from the
decomps' headers.

The headers are compiled with arm-none-eabi-gcc -g (the struct layout rules are agbcc's: both are
GCC on little-endian ARM; the generated offsets are checked against the simulator's own and the
symbol sizes), and the DWARF read back. For each struct the engine gets one handle type with every
field either game has (the union by name); each game's offsets are in its `Layout`, `NONE` where
the game has no such field.

python tools/gen_layout.py A:/decomps
"""
import os, re, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dwarf

GCC = 'C:/devkitPro/devkitARM/bin/arm-none-eabi-gcc'

STRUCTS = [
    'BattlePokemon', 'DisableStruct', 'ProtectStruct', 'SpecialStatus', 'SideTimer', 'WishFutureKnock',
    'BattleScripting', 'BattleStruct', 'BattleResources', 'BattleScriptsStack', 'BattleCallbacksStack',
    'StatsArray', 'AI_ThinkingStruct', 'BattleHistory', 'BattleResults', 'BattleEnigmaBerry',
    'Pokemon', 'BoxPokemon', 'PokemonSubstruct0', 'PokemonSubstruct1', 'PokemonSubstruct2', 'PokemonSubstruct3',
    'BattleMove', 'SpeciesInfo', 'Item', 'Trainer', 'ResourceFlags', 'UsedMoves', 'LinkBattlerHeader',
    'MultiPartnerMenuPokemon', 'Main', 'BattleTvMovePoints', 'BattleTv', 'BattleTv_Side', 'BattleTv_Position',
    'BattleTv_Mon', 'Evolution', 'LevelUpMove', 'ChooseMoveStruct', 'BattleSpriteData', 'BattleSpriteInfo',
    'BattleHealthboxInfo', 'BattleBarInfo', 'BattleAnimationInfo', 'MultiBattlePokemonTx',
]

GLOBALS = [
    'gBattleTypeFlags', 'gBattleTerrain', 'gBattleBufferA', 'gBattleBufferB', 'gActiveBattler',
    'gBattleControllerExecFlags', 'gBattlersCount', 'gBattlerPartyIndexes', 'gBattlerPositions',
    'gActionsByTurnOrder', 'gBattlerByTurnOrder', 'gCurrentTurnActionNumber', 'gCurrentActionFuncId',
    'gBattleMons', 'gBattlerSpriteIds', 'gCurrMovePos', 'gChosenMovePos', 'gCurrentMove', 'gChosenMove',
    'gCalledMove', 'gBattleMoveDamage', 'gHpDealt', 'gTakenDmg', 'gLastUsedItem', 'gLastUsedAbility',
    'gBattlerAttacker', 'gBattlerTarget', 'gBattlerFainted', 'gEffectBattler', 'gPotentialItemEffectBattler',
    'gAbsentBattlerFlags', 'gCritMultiplier', 'gMultiHitCounter', 'gBattlescriptCurrInstr',
    'gChosenActionByBattler', 'gSelectionBattleScripts', 'gPalaceSelectionBattleScripts', 'gLastPrintedMoves',
    'gLastMoves', 'gLastLandedMoves', 'gLastHitByType', 'gLastResultingMoves', 'gLockedMoves', 'gLastHitBy',
    'gChosenMoveByBattler', 'gMoveResultFlags', 'gHitMarker', 'gTakenDmgByBattler', 'gUnusedFirstBattleVar2',
    'gSideStatuses', 'gSideTimers', 'gStatuses3', 'gDisableStructs', 'gPauseCounterBattle', 'gPaydayMoney',
    'gRandomTurnNumber', 'gBattleCommunication', 'gBattleOutcome', 'gProtectStructs', 'gSpecialStatuses',
    'gBattleWeather', 'gWishFutureKnock', 'gIntroSlideFlags', 'gSentPokesToOpponent', 'gDynamicBasePower',
    'gExpShareExp', 'gEnigmaBerries', 'gActionSelectionCursor', 'gMoveSelectionCursor',
    'gBattlerStatusSummaryTaskId', 'gBattlerInMenuId', 'gDoingBattleAnim', 'gTransformedPersonalities',
    'gPlayerDpadHoldFrames', 'gBattleStruct', 'gBattleResources', 'gBattleMovePower', 'gMoveToLearn',
    'gBattleMonForms', 'gBattleScripting', 'gBattleResults', 'gLeveledUpInBattle', 'gBattleMainFunc',
    'gBattlerControllerFuncs', 'gHealthboxSpriteIds', 'gMultiUsePlayerCursor', 'gNumberOfMovesToChoose',
    'gBattleControllerData', 'gBattleTextBuff1', 'gBattleTextBuff2', 'gBattleTextBuff3', 'gDisplayedStringBattle',
    'gBattleSpritesDataPtr', 'gPlayerParty', 'gEnemyParty', 'gPlayerPartyCount', 'gEnemyPartyCount',
    'gRngValue', 'gMain', 'gTrainerBattleOpponent_A', 'gTrainerBattleOpponent_B', 'gPartnerTrainerId',
    'gBattleMoves', 'gSpeciesInfo', 'gItems', 'gTrainers', 'gTypeEffectiveness', 'gStatStageRatios',
    'gBattleScriptingCommandsTable', 'gExperienceTables', 'gLevelUpLearnsets', 'gEvolutionTable',
    'gSaveBlock1Ptr', 'gSaveBlock2Ptr', 'gAIScriptPtr', 'gBattleAI_ScriptsTable', 'gBattleEnvironment',
    'gUnusedFirstBattleVar1', 'gLinkPlayers', 'gBattleMsgDataPtr', 'gBattleMoveEffects',
]

INCLUDES = [
    'global.h', 'main.h', 'battle.h', 'battle_main.h', 'battle_controllers.h', 'battle_ai_script_commands.h',
    'battle_ai_switch_items.h', 'battle_script_commands.h', 'battle_util.h', 'battle_message.h', 'pokemon.h',
    'random.h', 'item.h', 'data.h', 'battle_tv.h', 'link.h', 'battle_anim.h', 'battle_gfx_sfx_util.h', 'battle_interface.h',
]

GAMES = [('Emerald', 'stp-pokeemerald'), ('FireRed', 'stp-pokefirered')]

# FireRed's names for fields Emerald names otherwise (merged into Emerald's name).
ALIASES = {
    ('BattleStruct', 'atkCancellerTracker'): 'atkCancelerTracker',
    ('BattleStruct', 'safariRockThrowCounter'): 'safariGoNearCounter',
    ('BattleStruct', 'safariBaitThrowCounter'): 'safariPkblThrowCounter',
}


def snake(n):
    n = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', n)
    n = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', n)
    n = n.lower()
    if n in ('type', 'move', 'match', 'ref', 'mod', 'fn', 'loop', 'in', 'use', 'self', 'super', 'crate', 'impl', 'struct', 'enum', 'box', 'priv', 'pub', 'where', 'as', 'const', 'static', 'trait', 'unsafe', 'dyn', 'final', 'override', 'yield', 'macro', 'abstract', 'become', 'do', 'virtual', 'typeof', 'unsized', 'try', 'async', 'await', 'gen'):
        n += '_'
    return n


def global_name(n):
    return snake(re.sub(r'^[gs](?=[A-Z])', '', n))


def build(root, game, folder, workdir):
    inc = os.path.join(root, folder)
    includes = [h for h in INCLUDES if os.path.exists(os.path.join(inc, 'include', h))]
    globals_ok = list(GLOBALS)
    for attempt in range(6):
        src = ''.join(f'#include "{h}"\n' for h in includes)
        src += ''.join(f'struct {s} *lay_{s};\n' for s in STRUCTS)
        src += 'const void *lay_refs[] = {\n' + ''.join(f'    (const void *)&{g},\n' for g in globals_ok) + '};\n'
        c = os.path.join(workdir, f'lay_{game}.c')
        o = os.path.join(workdir, f'lay_{game}.o')
        open(c, 'w').write(src)
        r = subprocess.run([GCC, '-g', '-c', '-mthumb', '-mstructure-size-boundary=32', '-std=gnu99', '-fno-short-enums', '-w',
                            '-iquote', os.path.join(inc, 'include'), '-iquote', os.path.join(inc, 'gflib'), '-iquote', inc,
                            '-o', o, c], capture_output=True, text=True, env={**os.environ, 'TMP': workdir, 'TEMP': workdir})
        if r.returncode == 0:
            return o, globals_ok
        bad = set(re.findall(r"'(g\w+)' undeclared", r.stderr))
        if not bad:
            print(r.stderr[:3000])
            raise SystemExit(f'{game}: compile failed')
        globals_ok = [g for g in globals_ok if g not in bad]
    raise SystemExit('too many attempts')


def shape(t):
    """A comparable description of a type."""
    if t.kind == 'base':
        return ('base', t.size, t.signed)
    if t.kind in ('ptr', 'func'):
        return ('ptr',)
    if t.kind == 'array':
        # The first dimension may differ (no bounds are checked); the stride may not.
        return ('array', tuple(t.dims[1:]), shape(t.elem))
    if t.kind in ('struct', 'union'):
        return (t.kind, t.name or '<anon>')
    return (t.kind,)


def scalar(t):
    if t.kind == 'ptr':
        return 'u32'
    if t.kind == 'base':
        return {(1, False): 'u8', (1, True): 'i8', (2, False): 'u16', (2, True): 'i16', (4, False): 'u32', (4, True): 'i32'}.get((t.size, t.signed), 'u32')
    return None


class Merged:
    """One handle type: its Rust name and fields [(rust_name, c_name, {game: (member, type)})]."""

    def __init__(self, rust):
        self.rust = rust
        self.fields = []
        self.by_name = {}
        self.sizes = {}


def main():
    root = sys.argv[1]
    here = os.path.dirname(os.path.abspath(__file__))
    work = os.environ.get('LAYOUT_WORK') or os.path.join(os.environ.get('TEMP', '.'), 'gen3-layout')
    os.makedirs(work, exist_ok=True)
    per_game = {}
    for game, folder in GAMES:
        o, globals_ok = build(root, game, folder, work)
        dies = dwarf.parse(o)
        types = dwarf.Types(dies)
        structs = {n: types.get(off) for n, off in dwarf.find_structs(dies, set(STRUCTS)).items()}
        variables = {n: types.get(off) for n, off in dwarf.find_variables(dies, set(globals_ok)).items()}
        per_game[game] = (structs, variables)
        for v, t in variables.items():
            if t.kind == 'ptr' and t.target is not None:
                pt = types.get(t.target)
                if pt.kind in ('struct', 'union') and pt.name:
                    _targets[(game, v)] = pt.name
        missing = [s for s in STRUCTS if s not in structs]
        print(game, len(structs), 'structs', len(variables), 'globals; no struct', missing)

    handles = {}  # rust name -> Merged

    def merge(rust, by_game):
        """by_game: {game: struct/union Type}."""
        if rust in handles:
            m = handles[rust]
        else:
            m = Merged(rust)
            handles[rust] = m
        for game, t in by_game.items():
            m.sizes[game] = t.size
            m.kind = t.kind
            for mem in t.members:
                if mem.name is None:
                    continue
                cname = ALIASES.get((rust, mem.name), mem.name) if game == 'FireRed' else mem.name
                key = cname
                existing = m.by_name.get(key)
                if existing is not None and game in existing[2]:
                    continue
                if existing is not None:
                    other = next(iter(existing[2].values()))[1]
                    other_bits = next(iter(existing[2].values()))[0].bit_size is not None
                    if (mem.bit_size is not None) != other_bits or (not other_bits and shape(other) != shape(mem.type)):
                        key = cname + '_' + game.lower()
                        existing = m.by_name.get(key)
                if existing is None:
                    existing = [snake(key), cname, {}]
                    m.by_name[key] = existing
                    m.fields.append(existing)
                existing[2][game] = (mem, mem.type)
        # nested anonymous or named struct members
        for f in m.fields:
            for game, (mem, t) in f[2].items():
                inner = t
                while inner.kind == 'array':
                    inner = inner.elem
                if inner.kind in ('struct', 'union'):
                    nested = inner.name or (rust + ''.join(p.capitalize() for p in snake(f[1]).split('_')))
                    f.append(nested)
                    break
        for f in m.fields:
            if len(f) > 3:
                nested = f[3]
                sub = {}
                for game, (mem, t) in f[2].items():
                    inner = t
                    while inner.kind == 'array':
                        inner = inner.elem
                    if inner.kind in ('struct', 'union'):
                        sub[game] = inner
                if nested not in handles or not all(g in handles[nested].sizes for g in sub):
                    merge(nested, sub)

    all_structs = set()
    for game, (structs, _) in per_game.items():
        all_structs |= set(structs)
    for s in STRUCTS:
        by_game = {g: per_game[g][0][s] for g in per_game if s in per_game[g][0]}
        if by_game:
            merge(s, by_game)
    # struct types of globals not listed
    for game, (_, variables) in per_game.items():
        for v, t in variables.items():
            inner = t
            while inner.kind == 'array':
                inner = inner.elem
            if inner.kind == 'ptr':
                continue
            if inner.kind in ('struct', 'union') and inner.name and inner.name not in handles:
                merge(inner.name, {g: x for g in per_game for x in [find_named(per_game[g], inner.name)] if x})

    out = []
    w = out.append
    w('//! Generated by `tools/gen_layout.py` from the decomps\' headers (stp-pokeemerald,')
    w('//! stp-pokefirered): every struct the battle uses, as a handle on the battle\'s memory with one')
    w('//! accessor per field, and each game\'s offsets. A field one game lacks is `NONE` in its layout;')
    w('//! touching it hands the battle over (`absent`).')
    w('#![allow(clippy::all, dead_code, non_snake_case, non_camel_case_types)]')
    w('')
    w('use crate::mem::{Bits, Bf, F, NONE, absent};')
    w('')
    w('/// A struct handle: a struct of the layout at an address.')
    w('pub trait Handle: Copy {')
    w('    fn at(addr: u32, l: &' + "'" + 'static Layout) -> Self;')
    w('}')
    w('')
    # Layout structs
    names = sorted(handles)
    w('/// Every struct\'s offsets in one game.')
    w('#[derive(Debug)]')
    w('pub struct Layout {')
    w('    pub game: crate::Game,')
    for n in names:
        w(f'    pub {snake(n)}: {n}L,')
    w('}')
    w('')
    for n in names:
        m = handles[n]
        w('#[derive(Debug)]')
        w(f'pub struct {n}L {{')
        w('    pub sizeof: u32,')
        for f in m.fields:
            bit = any(mem.bit_size is not None for mem, _ in f[2].values())
            w(f'    pub {f[0]}: {"Bits" if bit else "u32"},')
        w('}')
        w('')
    for game in ('Emerald', 'FireRed'):
        w(f'pub static {game.upper()}: Layout = Layout {{')
        w(f'    game: crate::Game::{game},')
        for n in names:
            m = handles[n]
            size = m.sizes.get(game)
            w(f'    {snake(n)}: {n}L {{')
            w(f'        sizeof: {size if size is not None else "NONE"},')
            for f in m.fields:
                bit = any(mem.bit_size is not None for mem, _ in f[2].values())
                if game in f[2]:
                    mem, t = f[2][game]
                    if bit:
                        w(f'        {f[0]}: Bits {{ off: {mem.offset}, shift: {mem.bit_shift}, width: {mem.bit_size}, size: {mem.container} }},')
                    else:
                        w(f'        {f[0]}: {mem.offset},')
                else:
                    w(f'        {f[0]}: {"Bits::NONE" if bit else "NONE"},')
            w('    },')
        w('};')
        w('')
    # Handles
    for n in names:
        m = handles[n]
        lname = snake(n)
        w(f'/// `struct {n}` at an address.')
        w('#[derive(Copy, Clone, Debug)]')
        w(f'pub struct {n} {{')
        w('    pub addr: u32,')
        w('    pub l: &\'static Layout,')
        w('}')
        w('')
        w(f'impl Handle for {n} {{')
        w(f'    #[inline]')
        w('    fn at(addr: u32, l: &' + "'" + 'static Layout) -> Self {')
        w(f'        {n} {{ addr, l }}')
        w(f'    }}')
        w(f'}}')
        w('')
        w(f'impl {n} {{')
        w(f'    #[inline]')
        w(f'    pub fn sizeof(l: &Layout) -> u32 {{')
        w(f'        let s = l.{lname}.sizeof;')
        w(f'        if s == NONE {{ absent("struct {n}") }}')
        w(f'        s')
        w(f'    }}')
        w('')
        for f in m.fields:
            rname, cname = f[0], f[1]
            ex_mem, ex_t = next(iter(f[2].values()))
            games = '/'.join(g for g in ('Emerald', 'FireRed') if g in f[2])
            label = f'{n}.{cname}'
            bit = ex_mem.bit_size is not None
            t = ex_t
            dims = []
            while t.kind == 'array':
                dims += t.dims
                t = t.elem
            # strides of each dimension
            idx = ', '.join(f'i{k}: usize' for k in range(len(dims)))
            args = (', ' + idx) if dims else ''
            only = '' if games == 'Emerald/FireRed' else f' ({games} only)'
            w(f'    /// `{cname}`{only}{" " + str(dims) if dims else ""}')
            w('    #[inline]')
            if bit:
                w(f'    pub fn {rname}(self) -> Bf {{')
                w(f'        let b = self.l.{lname}.{rname};')
                w(f'        if b.off == NONE {{ absent("{label}") }}')
                w(f'        Bf::new(self.addr + b.off, b)')
                w('    }')
                continue
            if t.kind in ('struct', 'union'):
                nested = f[3] if len(f) > 3 else t.name
                ret = nested
                elem_size = f'{nested}::sizeof(self.l)'
            else:
                sc = scalar(t) or 'u32'
                ret = f'F<{sc}>'
                elem_size = str({'u8': 1, 'i8': 1, 'u16': 2, 'i16': 2, 'u32': 4, 'i32': 4}[sc])
            w(f'    pub fn {rname}(self{args}) -> {ret} {{')
            w(f'        let o = self.l.{lname}.{rname};')
            w(f'        if o == NONE {{ absent("{label}") }}')
            if dims:
                # row-major: offset = ((i0 * d1 + i1) * d2 + i2) * elem
                expr = 'i0'
                for k in range(1, len(dims)):
                    expr = f'({expr} * {dims[k]} + i{k})'
                w(f'        let at = self.addr + o + ({expr}) as u32 * {elem_size};')
            else:
                w('        let at = self.addr + o;')
            if ret.startswith('F<'):
                w('        F::new(at)')
            else:
                w(f'        {ret} {{ addr: at, l: self.l }}')
            w('    }')
            if dims:
                w(f'    /// The number of elements of `{cname}` (the first dimension).')
                w(f'    pub const {rname.upper()}_LEN: usize = {dims[0]};')
        w('}')
        w('')
    # Globals: names and types per game
    w('/// The battle globals the engine reads and writes, by Rust name: (C names in the builds, type).')
    w('pub const GLOBALS: &[(&str, &[&str])] = &[')
    gl = {}
    for game, (_, variables) in per_game.items():
        for v in variables:
            gl.setdefault(global_name(v), set()).add(v)
    for k in sorted(gl):
        w(f'    ("{k}", &[{", ".join(chr(34) + x + chr(34) for x in sorted(gl[k]))}]),')
    w('];')
    w('')
    # Global accessors
    w('/// The globals\' addresses (from the build\'s symbols; `NONE` when the build has none).')
    w('#[derive(Clone, Debug)]')
    w('pub struct Globals {')
    for k in sorted(gl):
        w(f'    pub {k}: u32,')
    w('}')
    w('')
    w('impl Globals {')
    w('    pub fn resolve(addr_of: impl Fn(&str) -> Option<u32>) -> Globals {')
    w('        let find = |names: &[&str]| names.iter().find_map(|n| addr_of(n)).unwrap_or(NONE);')
    w('        Globals {')
    for k in sorted(gl):
        w(f'            {k}: find(&[{", ".join(chr(34) + x + chr(34) for x in sorted(gl[k]))}]),')
    w('        }')
    w('    }')
    w('}')
    w('')
    w('/// Handles on the globals (`gBattleMons[i]` is `self.battle_mons(i)`; a pointer global such as')
    w('/// `gBattleStruct` gives the struct it points to, and `*_ptr()` the pointer itself).')
    w('impl crate::battle::Battle<\'_> {')
    for k in sorted(gl):
        cn = sorted(gl[k])[0]
        t = None
        for game in ('Emerald', 'FireRed'):
            vs = per_game[game][1]
            for c in gl[k]:
                if c in vs:
                    t = vs[c]
                    break
            if t:
                break
        dims = []
        while t.kind == 'array':
            dims += t.dims
            t = t.elem
        idx = ', '.join(f'i{j}: usize' for j in range(len(dims)))
        w(f'    /// `{cn}`{" " + str(dims) if dims else ""}')
        w('    #[inline]')
        if t.kind in ('struct', 'union') and t.name in handles:
            elem = f'{t.name}::sizeof(self.l)'
            w(f'    pub fn {k}(&self{", " + idx if idx else ""}) -> {t.name} {{')
            w(f'        let a = self.g.{k};')
            w(f'        if a == NONE {{ absent("{cn}") }}')
            if dims:
                expr = 'i0'
                for j in range(1, len(dims)):
                    expr = f'({expr} * {dims[j]} + i{j})'
                w(f'        {t.name} {{ addr: a + ({expr}) as u32 * {elem}, l: self.l }}')
            else:
                w(f'        {t.name} {{ addr: a, l: self.l }}')
            w('    }')
        elif t.kind == 'ptr' and not dims and target_struct(per_game, gl[k], handles) in handles:
            sname = target_struct(per_game, gl[k], handles)
            w(f'    pub fn {k}(&self) -> {sname} {{')
            w(f'        let a = self.g.{k};')
            w(f'        if a == NONE {{ absent("{cn}") }}')
            w(f'        {sname} {{ addr: self.mem.r32(a), l: self.l }}')
            w('    }')
            w('    #[inline]')
            w(f'    pub fn {k}_ptr(&self) -> F<u32> {{')
            w(f'        let a = self.g.{k};')
            w(f'        if a == NONE {{ absent("{cn}") }}')
            w('        F::new(a)')
            w('    }')
        else:
            sc = scalar(t) or 'u32'
            size = {'u8': 1, 'i8': 1, 'u16': 2, 'i16': 2, 'u32': 4, 'i32': 4}[sc]
            w(f'    pub fn {k}(&self{", " + idx if idx else ""}) -> F<{sc}> {{')
            w(f'        let a = self.g.{k};')
            w(f'        if a == NONE {{ absent("{cn}") }}')
            if dims:
                expr = 'i0'
                for j in range(1, len(dims)):
                    expr = f'({expr} * {dims[j]} + i{j})'
                w(f'        F::new(a + ({expr}) as u32 * {size})')
            else:
                w('        F::new(a)')
            w('    }')
    w('}')
    w('')
    open(os.path.join(here, '..', 'src', 'layout.rs'), 'w', newline='\n').write('\n'.join(out))
    # Report shape conflicts
    for n in names:
        for f in handles[n].fields:
            if f[0].endswith('_emerald') or f[0].endswith('_firered'):
                print('conflict', n, f[1], f[0])


def find_named(game_data, name):
    structs, variables = game_data
    if name in structs:
        return structs[name]
    for t in variables.values():
        while t.kind == 'array':
            t = t.elem
        if t.kind in ('struct', 'union') and t.name == name:
            return t
    return None


def target_struct(per_game, cnames, handles):
    for game in ('Emerald', 'FireRed'):
        structs, variables = per_game[game]
        types = None
        for c in cnames:
            if c in variables and variables[c].kind == 'ptr':
                return ptr_target_name(game, c, per_game, handles)
    return None


_targets = {}


def ptr_target_name(game, cname, per_game, handles):
    return _targets.get((game, cname))


if __name__ == '__main__':
    main()
