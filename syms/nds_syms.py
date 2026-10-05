"""Turn a Nintendo DS decomp's linker map (`main.nef.xMAP`, `main.elf.xMAP`) into the simulator's
symbol list for Generation 4.

One symbol per line: `ADDRESS SIZE KIND OVERLAY NAME FILE`, where KIND is F (function; Thumb
functions get the Thumb bit, from the map's `$t`/`$a` mapping symbols), O (object) or N (other
label), OVERLAY is the overlay number (`-` for the ARM9 binary, ITCM and DTCM, which are always
loaded), and FILE is the object file. Overlays share address ranges, so the same address can mean
different things depending on which overlay is loaded; the overlay column tells them apart.

Usage: python nds_syms.py main.nef.xMAP out.syms
"""
import re
import sys

LINE = re.compile(r'^  ([0-9A-F]{8}) ([0-9A-F]{8}) (\.\S+)\s+(\S+)\t\((.*)\)\s*$')
OVERLAY_ID = re.compile(r'^#>([0-9A-F]{8})\s+SDK_OVERLAY\.(\S+)\.ID ')
SECTION = re.compile(r'^# \.(\S+?)(\.bss)?$')

lines = open(sys.argv[1], encoding='utf-8', errors='replace').read().splitlines()

overlay_ids = {}
for line in lines:
    m = OVERLAY_ID.match(line)
    if m:
        overlay_ids[m.group(2)] = int(m.group(1), 16)

# First pass: every symbol with its section, and the code-mapping symbols per object file.
entries = []
mapping = {}  # (section, file) -> list of (address, 't' | 'a' | 'd')
section = None
for line in lines:
    s = SECTION.match(line)
    if s:
        section = s.group(1)
        continue
    m = LINE.match(line)
    if not m or section is None:
        continue
    addr, size, kind, name, obj = int(m.group(1), 16), int(m.group(2), 16), m.group(3), m.group(4), m.group(5)
    if name in ('$t', '$a', '$d'):
        mapping.setdefault((section, obj), []).append((addr, name[1]))
        continue
    if name.startswith('$') or name.startswith('.') or name.startswith('@'):
        continue
    entries.append((addr, size, kind, section, name, obj))

for v in mapping.values():
    v.sort(key=lambda e: (e[0], e[1] == 'd'))


def code_kind(section, obj, addr):
    """'t' or 'a' when the code at addr is Thumb or ARM, else None."""
    marks = mapping.get((section, obj), [])
    at = [k for a, k in marks if a == addr and k != 'd']
    if at:
        return at[0]
    before = [k for a, k in marks if a < addr]
    return before[-1] if before and before[-1] != 'd' else None


out = []
for addr, size, kind, section, name, obj in entries:
    ovl = overlay_ids.get(section)
    ovl_text = '-' if ovl is None else str(ovl)
    if kind in ('.text', '.init', '.itcm'):
        k = 'F'
        if code_kind(section, obj, addr) == 't':
            addr |= 1
    elif kind in ('.rodata', '.data', '.bss', '.sbss', '.sdata', '.dtcm', '.ctor', '.exception', '.exceptix'):
        k = 'O'
    else:
        k = 'N'
    obj = obj.replace(' ', '/')
    out.append((addr & ~1, f'{addr:08x} {size:x} {k} {ovl_text} {name} {obj}'))

out.sort(key=lambda e: e[0])
with open(sys.argv[2], 'w', encoding='utf-8', newline='\n') as f:
    f.write('# address size kind(F function, O object, N label) overlay(- = always loaded) name object-file\n')
    for _, e in out:
        f.write(e + '\n')
print(f'{len(out)} symbols, {len(overlay_ids)} overlays')
