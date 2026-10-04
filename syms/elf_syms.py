"""Turn `readelf -sW x.elf` output into the simulator's symbol list.

One symbol per line: `ADDRESS SIZE KIND NAME [FILE]`, where KIND is F (function; the address keeps
the Thumb bit), O (object) or N (other label), and FILE is the object file a local (static) symbol
belongs to (`battle_controller_player.o`), so equal static names in different files can be told
apart. Section and file entries, absolute symbols and local labels (asm-internal) are dropped.
"""
import sys

out = []
current_file = ''
for line in open(sys.argv[1], encoding='utf-8', errors='replace'):
    parts = line.split()
    if len(parts) < 8 or not parts[0].endswith(":") or not parts[0][:-1].isdigit():
        continue
    _, value, size, kind, bind, _vis, ndx, *rest = parts
    name = ' '.join(rest)
    if kind == 'FILE':
        current_file = name
        continue
    if kind == 'SECTION' or ndx in ('UND', 'ABS') or not name:
        continue
    k = {'FUNC': 'F', 'OBJECT': 'O'}.get(kind, 'N')
    if k == 'N' and bind == 'LOCAL':
        continue
    try:
        size_n = int(size, 0) if size.startswith('0x') else int(size)
    except ValueError:
        size_n = 0
    entry = f'{value} {size_n:x} {k} {name}'
    if bind == 'LOCAL':
        entry += f' {current_file}'
    out.append((int(value, 16), entry))

out.sort(key=lambda e: e[0])
with open(sys.argv[2], 'w', encoding='utf-8', newline='\n') as f:
    f.write('# address size kind(F function, O object, N label) name [object file, for static symbols]\n')
    for _, e in out:
        f.write(e + '\n')
print(f'{len(out)} symbols')
