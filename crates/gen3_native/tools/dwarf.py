"""A small reader of `readelf --debug-dump=info` output: the DIE tree, types resolved to layouts.

Used by gen_layout.py. Handles what the decomps' headers use: base types, typedefs, const and
volatile, pointers, arrays (several dimensions), structs and unions (named or anonymous),
bitfields (DWARF 2 `bit_offset` as agbcc writes it, DWARF 4+ `data_bit_offset` as gcc does),
enums, and variables.
"""
import re, subprocess

READELF = 'C:/devkitPro/devkitARM/bin/arm-none-eabi-readelf'

HEAD = re.compile(r'^\s*<(\d+)><([0-9a-f]+)>: Abbrev Number: (\d+)(?: \((\w+)\))?')
ATTR = re.compile(r'^\s*<[0-9a-f]+>\s+(DW_AT_\w+)\s*:\s*(.*)$')


class Die:
    __slots__ = ('off', 'tag', 'attrs', 'children', 'parent')

    def __init__(self, off, tag, parent):
        self.off, self.tag, self.attrs, self.children, self.parent = off, tag, {}, [], parent

    def name(self):
        v = self.attrs.get('DW_AT_name')
        if v is None:
            return None
        m = re.match(r'\(indirect (?:line )?string, offset: 0x[0-9a-f]+\): (.*)', v)
        return (m.group(1) if m else v).strip()

    def ref(self, attr='DW_AT_type'):
        v = self.attrs.get(attr)
        if v is None:
            return None
        m = re.match(r'<0x([0-9a-f]+)>', v)
        return int(m.group(1), 16) if m else None

    def num(self, attr):
        v = self.attrs.get(attr)
        if v is None:
            return None
        v = v.strip()
        m = re.match(r'^(-?\d+)', v)
        if m:
            return int(m.group(1))
        m = re.match(r'^0x([0-9a-f]+)', v)
        if m:
            return int(m.group(1), 16)
        # DWARF 2 location expressions: "2 byte block: 23 4 \t(DW_OP_plus_uconst: 4)"
        m = re.search(r'DW_OP_plus_uconst: (\d+)', v)
        if m:
            return int(m.group(1))
        return None


def parse(path):
    """Every DIE of the object or ELF at `path`, by offset (compile units are reused offsets per CU
    only in DWARF 5 split units, not here)."""
    out = subprocess.run([READELF, '--debug-dump=info', path], capture_output=True, text=True, errors='replace').stdout
    dies = {}
    stack = []
    cur = None
    for line in out.splitlines():
        m = HEAD.match(line)
        if m:
            depth, off, abbrev, tag = int(m.group(1)), int(m.group(2), 16), int(m.group(3)), m.group(4)
            if abbrev == 0:
                # end of siblings
                del stack[depth:]
                cur = None
                continue
            del stack[depth:]
            parent = stack[-1] if stack else None
            cur = Die(off, tag, parent)
            dies[off] = cur
            if parent is not None:
                parent.children.append(cur)
            stack.append(cur)
            continue
        m = ATTR.match(line)
        if m and cur is not None:
            cur.attrs[m.group(1)] = m.group(2)
    return dies


class Type:
    """kind: 'base' (size, signed), 'ptr', 'array' (elem, dims), 'struct'/'union' (name, size,
    members), 'enum' (size), 'func'."""

    def __init__(self, kind, **kw):
        self.kind = kind
        self.__dict__.update(kw)

    def __repr__(self):
        return f'Type({self.kind}, {self.__dict__})'


class Member:
    def __init__(self, name, offset, type, bit_size=None, bit_shift=None, container=None):
        # offset: byte offset of the field (of its container for bitfields)
        self.name, self.offset, self.type = name, offset, type
        self.bit_size, self.bit_shift, self.container = bit_size, bit_shift, container


class Types:
    def __init__(self, dies):
        self.dies = dies
        self.cache = {}

    def strip(self, off):
        """Follow typedefs, const and volatile; returns (die, typedef names seen)."""
        names = []
        d = self.dies.get(off)
        while d is not None and d.tag in ('DW_TAG_typedef', 'DW_TAG_const_type', 'DW_TAG_volatile_type'):
            if d.tag == 'DW_TAG_typedef':
                names.append(d.name())
            r = d.ref()
            d = self.dies.get(r) if r is not None else None
        return d, names

    def get(self, off):
        if off in self.cache:
            return self.cache[off]
        d, names = self.strip(off)
        t = self.build(d, names)
        self.cache[off] = t
        return t

    def build(self, d, names):
        if d is None:
            return Type('base', size=0, signed=False, name='void')
        tag = d.tag
        if tag == 'DW_TAG_base_type':
            enc = d.num('DW_AT_encoding')
            size = d.num('DW_AT_byte_size')
            signed = enc in (5, 6)
            nm = names[0] if names else d.name()
            return Type('base', size=size, signed=signed, name=nm, boolean=(enc == 2 or (names and names[0] in ('bool8', 'bool16', 'bool32'))))
        if tag == 'DW_TAG_pointer_type':
            return Type('ptr', size=4, target=d.ref())
        if tag == 'DW_TAG_enumeration_type':
            return Type('base', size=d.num('DW_AT_byte_size'), signed=False, name='enum')
        if tag in ('DW_TAG_subroutine_type',):
            return Type('func', size=0)
        if tag == 'DW_TAG_array_type':
            elem = self.get(d.ref())
            dims = []
            for c in d.children:
                if c.tag == 'DW_TAG_subrange_type':
                    ub = c.num('DW_AT_upper_bound')
                    cnt = c.num('DW_AT_count')
                    dims.append(cnt if cnt is not None else (ub + 1 if ub is not None else 0))
            return Type('array', elem=elem, dims=dims, size=elem.size * prod(dims))
        if tag in ('DW_TAG_structure_type', 'DW_TAG_union_type'):
            kind = 'struct' if tag == 'DW_TAG_structure_type' else 'union'
            t = Type(kind, name=d.name(), size=d.num('DW_AT_byte_size') or 0, members=[], die=d.off)
            self.cache[d.off] = t
            for c in d.children:
                if c.tag != 'DW_TAG_member':
                    continue
                mt = self.get(c.ref())
                bs = c.num('DW_AT_bit_size')
                loc = c.num('DW_AT_data_member_location')
                if bs is not None:
                    container = c.num('DW_AT_byte_size') or mt.size
                    dbo = c.num('DW_AT_data_bit_offset')
                    if dbo is not None:
                        # DWARF 4+: bits from the start of the struct (little-endian).
                        start = (dbo // (container * 8)) * container
                        shift = dbo - start * 8
                    else:
                        # DWARF 2: DW_AT_bit_offset counts from the most significant bit of the
                        # container at data_member_location.
                        bo = c.num('DW_AT_bit_offset')
                        start = loc or 0
                        shift = container * 8 - bo - bs
                    t.members.append(Member(c.name(), start, mt, bs, shift, container))
                else:
                    t.members.append(Member(c.name(), loc or 0, mt))
            return t
        return Type('base', size=d.num('DW_AT_byte_size') or 0, signed=False, name=tag)


def prod(xs):
    p = 1
    for x in xs:
        p *= x
    return p


def find_structs(dies, names):
    """The complete (non-declaration) struct or union DIE of each name (first found)."""
    out = {}
    for d in dies.values():
        if d.tag in ('DW_TAG_structure_type', 'DW_TAG_union_type') and 'DW_AT_declaration' not in d.attrs:
            n = d.name()
            if n in names and n not in out and d.children:
                out[n] = d.off
    return out


def find_variables(dies, names):
    out = {}
    for d in dies.values():
        if d.tag == 'DW_TAG_variable':
            n = d.name()
            if n in names and n not in out and d.ref() is not None:
                out[n] = d.ref()
    return out
