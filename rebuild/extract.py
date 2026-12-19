"""One-time conversion of the release's initialized game data to local source."""
from bisect import bisect_right
import hashlib
import struct

from build import EXPECTED, REFERENCE, ROOT

LOCAL = ROOT / 'local'
DGROUP = 0x1d99
# The runtime supplies both ends of DGROUP. main.c emits the cursor data.
FIRST, CURSORS, AFTER_CURSORS, END = 0x84, 0x1bf4, 0x1cb4, 0x8708
SIGNATURE, AFTER_SIGNATURE = 0x400, 0x408
HERCULES, AFTER_HERCULES = 0x9ce, 0x9fa
CLUB, AFTER_CLUB = 0x1e46, 0x1e5e
SWING, AFTER_SWING = 0x8050, 0x8080
BSS, BSS_END = 0x87b6, 0x9c78


def string_labels():
    """Name each far string by its pointer slot, independent of the text."""
    labels = {}

    def slots(start, prefix, fields):
        for index, field in enumerate(fields.split()):
            labels[start + index * 4] = prefix + field

    slots(0x008a, 'spriteKey_', '''l1spr eleml1 grot1 l2spr eleml2 l4spr l6spr
          h1 h2 h3 h4 l3spr eleml3 eleml3b grot3 l5spr eleml5 grot5 eleml7 l7spr cool2''')
    slots(0x022e, 'imageKey_', '''fond1 ring fond3 grot3 fond5 bulle
          fond7 theend cool3 titus titre1 titre2''')
    slots(0x05c0, 'startup_', 'credit contact')
    slots(0x05e8, 'language_', 'keys heading back english french german italian spanish')
    slots(0x7c30, 'tally_', 'level complete heading bonus life score wait loading')

    # French has the language selector between the captions and video menu.
    # Its sound list also puts the MT-32 first.
    for locale, base in [('fr', 0x05c8), ('de', 0x069c), ('it', 0x0750),
                         ('es', 0x0804), ('en', 0x08b8)]:
        prefix = locale + '_'
        slots(base, prefix, '''title prompt copyright rights noHardware
              proceed noBlaster noDriver''')
        video = base + (64 if locale == 'fr' else 32)
        slots(video, prefix, 'videoKeys videoHeading videoBack cga ega vga hercules tandy')
        slots(video + 32, prefix, 'soundKeys soundHeading soundBack')
        slots(video + 44, prefix, 'mt32 adlib speaker blaster silent' if locale == 'fr'
              else 'adlib speaker blaster mt32 silent')
        slots(video + 64, prefix, '''portKeys portHeading portBack port210 port220
              port230 port240 port250 port260 irqKeys irqHeading irqBack irq2 irq3
              irq5 irq7 inputKeys inputHeading inputBack keyboard joystick''')
    return labels


def main():
    with REFERENCE.open('rb') as f:
        exe = f.read(164167)
    if hashlib.sha256(exe).hexdigest() != EXPECTED:
        raise SystemExit('Unknown HISTORIK.EXE release')

    count, paragraphs = struct.unpack_from('<HH', exe, 6)
    table = struct.unpack_from('<H', exe, 24)[0]
    base = 16 * (paragraphs + DGROUP)
    data = exe[base:base + END]
    names = {int(address, 16): name for address, name in
             (line.split() for line in (ROOT / 'symbols.txt').read_text().splitlines())}
    exports = set(names)

    # Replace the 276 far pointers with symbolic OMF references. A DOS
    # relocation points to the segment word, two bytes after the offset.
    labels = string_labels()
    pointers = {}
    for offset, segment in struct.iter_unpack('<HH', exe[table:table + count * 4]):
        pos = 16 * (segment - DGROUP) + offset - 2
        if FIRST <= pos < END:
            target, group = struct.unpack_from('<HH', data, pos)
            if group != DGROUP or not FIRST <= target < END:
                raise ValueError(f'Unexpected far pointer at DGROUP+{pos:04x}')
            pointers[pos] = names.setdefault(target, labels[pos])
    if pointers.keys() != labels.keys():
        raise ValueError('Unexpected string pointer layout')

    boundaries = sorted(set(names) | set(pointers) | {SIGNATURE, AFTER_SIGNATURE, HERCULES, AFTER_HERCULES, CURSORS, CLUB, SWING, END})

    def initialized(pos, stop):
        lines = ['segment _DATA']
        while pos < stop:
            if pos in exports:
                lines.append('global ' + names[pos])
            if pos in names:
                lines.append(names[pos] + ':')
            if pos in pointers:
                lines.append(f'  dw {pointers[pos]} wrt DGROUP, DGROUP')
                pos += 4
            else:
                end = min(pos + 16, boundaries[bisect_right(boundaries, pos)])
                lines.append('  db ' + ', '.join(f'0x{v:02x}' for v in data[pos:end]))
                pos = end
        return lines

    LOCAL.mkdir(exist_ok=True)
    # Far pointers to filenames and menu strings cross object boundaries.
    # C emits the intervening driver signature and Hercules register tables.
    ranges = [('early', FIRST, SIGNATURE), ('menus', AFTER_SIGNATURE, HERCULES),
              ('tables', AFTER_HERCULES, CURSORS), ('resources', AFTER_CURSORS, CLUB),
              ('rooms', AFTER_CLUB, SWING), ('data', AFTER_SWING, END)]
    for module, start, stop in ranges:
        here = {name for addr, name in names.items() if start <= addr < stop}
        imports = {target for pos, target in pointers.items()
                   if start <= pos < stop and target not in here}
        public = {target for pos, target in pointers.items()
                  if not start <= pos < stop and target in here}
        lines = ['extern ' + name for name in sorted(imports)]
        lines.extend('global ' + name for name in sorted(public - {names[a] for a in exports}))
        lines.extend(initialized(start, stop))
        if module == 'data':
            lines.append('segment _BSS')
            pos = BSS
            for address in sorted(key for key in exports if BSS <= key < BSS_END):
                lines.extend([f'  resb {address - pos}', 'global ' + names[address], names[address] + ':'])
                pos = address
            lines.append(f'  resb {BSS_END - pos}')
        (LOCAL / (module + '.inc')).write_text('\n'.join(lines) + '\n')

    with (LOCAL / 'cursors.h').open('w') as f:
        for macro, block in [('PLANAR_CURSOR', data[CURSORS:CURSORS + 120]),
                             ('MONO_CURSOR', data[CURSORS + 120:AFTER_CURSORS])]:
            values = ','.join(map(str, block))
            f.write(f'#define {macro} {{{values}}}\n')

if __name__ == '__main__':
    main()
