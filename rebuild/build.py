"""Rebuild the 16-bit program from C, NASM and local initialized data."""
import argparse
import hashlib
import os
import re
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent
TC = Path(os.environ.get('TC15', ROOT / 'tc')).resolve()
BUILD = ROOT / 'build'
REFERENCE = ROOT.parent / 'game' / 'HISTORIK.EXE'
EXPECTED = '5cea262f9610657af8b55c10b277ec30ffe99df35294d5f8c9f520a30e029c96'

# Object order determines the placement of initialized data within DGROUP.
# layout.asm independently controls the order of the public code segments.
MODULES = {
    'files': 'FILES', 'setup': 'SETUP', 'samples': 'SAMPLES',
    'video': 'VIDEO', 'events': 'IRQ',
    'sequence': 'SEQUENCE', 'music': 'MUSIC', 'adlib': 'ADLIB',
    'voice': 'VOICE', 'speaker': 'SPEAKER', 'main': 'MAIN',
    'level1': 'LEVEL1', 'level2': 'LEVEL2', 'level3': 'LEVEL3',
    'level5': 'LEVEL5', 'level6': 'LEVEL6', 'level7': 'LEVEL7',
    'sprites': 'SPRITES', 'text': 'DIALOG', 'level4': 'LEVEL4',
    'update': 'UPDATE', 'farfree': 'FFREE', 'hud': 'HUD',
    'palette': 'PALETTE', 'terrain': 'WORLD', 'objects': 'WORLD',
    'campaign': 'CAMPAIGN', 'shutdown': 'MAIN',
}
LOCAL_FILES = ('early.inc', 'menus.inc', 'tables.inc', 'resources.inc',
               'rooms.inc', 'cursors.h', 'data.inc')


def tool(name):
    value = os.environ.get(name.upper()) or (TC / name if (TC / name).is_file() else shutil.which(name))
    if not value:
        raise SystemExit(f'Missing {name}. Set {name.upper()} or install it on PATH.')
    path = Path(value).resolve()
    if not path.is_file():
        raise SystemExit(f'Set {name.upper()} to the path of {name}')
    return path


def code_size(obj):
    """Measure the first SEGDEF in a Turbo C 1.5 large-model OMF object."""
    data = obj.read_bytes()
    pos = 0
    while pos + 3 <= len(data):
        kind, length = struct.unpack_from('<BH', data, pos)
        pos += 3
        if length < 1 or pos + length > len(data):
            break
        if kind == 0x98:
            # Byte-aligned public segment, 16-bit length, then indexes into
            # LNAMES for the text segment, CODE class and empty overlay.
            if length != 7 or data[pos] != 0x28 or data[pos+3:pos+6] != b'\x02\x03\x01':
                break
            return struct.unpack_from('<H', data, pos + 1)[0]
        pos += length
    raise ValueError(f'Unexpected Turbo C segment layout in {obj.name}')


def mz_header(linked):
    """Serialize TLINK's header and relocations in the release's MZ format."""
    if len(linked) < 28:
        raise ValueError('Truncated MZ header')
    magic, tail, pages, count, paragraphs = struct.unpack_from('<2s4H', linked)
    body = paragraphs * 16
    table = struct.unpack_from('<H', linked, 24)[0]
    if (magic != b'MZ' or body > len(linked) or table < 28 or
            table + 4 * count > body or tail != len(linked) % 512 or
            pages != (len(linked) + 511) // 512):
        raise ValueError('Malformed TLINK executable')
    offsets = sorted(segment * 16 + offset for offset, segment in
                     struct.iter_unpack('<HH', linked[table:table + 4 * count]))
    header = bytearray(linked[:28])
    # Original DOS minimum allocation in paragraphs. TLINK defaults to 015Dh.
    struct.pack_into('<H', header, 10, 0x2a8)
    struct.pack_into('<H', header, 24, len(header))
    for pos in offsets:
        if pos + 2 > len(linked) - body:
            raise ValueError('Relocation outside load image')
        header.extend(struct.pack('<HH', pos % 16, pos // 16))
    return bytes(header).ljust(body, b'\0') + linked[body:]


def build(work):
    emu, nasm = tool('emu2'), tool('nasm')
    for file in ('TCC.EXE', 'TLINK.EXE', 'C0L.OBJ', 'CL.LIB'):
        if not (TC / file).is_file():
            raise SystemExit(f'Missing {TC / file}. See rebuild/README.md for Turbo C setup.')
        shutil.copyfile(TC / file, work / file)
    for name in ('layout', 'menus', 'tables', 'resources', 'rooms', 'game'):
        subprocess.run([nasm, '-f', 'obj', name + '.asm', '-o', work / (name + '.obj')],
                       cwd=ROOT, check=True)
    for header in ROOT.glob('*.h'):
        shutil.copyfile(header, work / header.name)
    shutil.copyfile(ROOT / 'local/cursors.h', work / 'cursors.h')
    sizes = {}
    for name, segment in MODULES.items():
        source = name + '.c'
        debug = ['-y'] if name in ('level4', 'level7') else []
        # With line records enabled, Turbo C's branch optimizer is sensitive
        # to blank lines. Expand spacing only, keeping the checked-in C legible.
        code = (ROOT / source).read_text()
        if debug:
            code = re.sub(r'^ */\* TC15 lines (\d+) \*/\n',
                          lambda m: '\n' * int(m[1]), code, flags=re.MULTILINE)
        (work / source).write_text(code)
        speed = [] if name == 'farfree' else ['-G']
        subprocess.run([emu, 'TCC.EXE', *debug, '-ml', *speed, '-O', '-Z', '-c',
                        '-zC' + segment + '_TEXT', source], cwd=work, check=True)
        sizes[name] = code_size(work / (name + '.obj'))
    objects = ['c0l', 'layout', *MODULES, 'game']
    objects.insert(objects.index('files') + 1, 'menus')
    objects.insert(objects.index('setup') + 1, 'tables')
    objects.insert(objects.index('level2'), 'resources')
    objects.insert(objects.index('objects'), 'rooms')
    (work / 'link.rsp').write_bytes(('+\r\n'.join(objects) + ',linked,linked,cl\r\n').encode())
    subprocess.run([emu, 'TLINK.EXE', '/m', '@link.rsp'], cwd=work, check=True)
    linked = (work / 'linked.exe').read_bytes()
    result = mz_header(linked)
    with (BUILD / 'c_sizes.tsv').open('w') as report:
        report.write('source\tsegment\tbytes\n')
        for name, size in sizes.items():
            report.write(f'{name}.c\t{MODULES[name]}_TEXT\t{size}\n')
    runtime = sizes['farfree']
    print(f'Turbo C emitted {sum(sizes.values()) - runtime} game code bytes'
          f' and {runtime} runtime bytes from {len(sizes)} C modules')
    print(f'TLINK produced {len(linked) - 16 * struct.unpack_from("<H", linked, 8)[0]} load bytes'
          f' and {struct.unpack_from("<H", linked, 6)[0]} relocations')
    for file in ('linked.exe', 'linked.map'):
        shutil.copyfile(work / file, BUILD / file)
    (BUILD / 'HISTORIK.EXE').write_bytes(result)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--compare', action='store_true', help='also compare directly with game/HISTORIK.EXE')
    args = parser.parse_args()
    if not all((ROOT / 'local' / name).is_file() for name in LOCAL_FILES):
        raise SystemExit('Run python3 rebuild/extract.py once to prepare local data')
    BUILD.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=BUILD) as directory:
        result = build(Path(directory))
    digest = hashlib.sha256(result).hexdigest()
    print(f'{len(result)} bytes, SHA-256 {digest}')
    if args.compare:
        ref = REFERENCE.read_bytes()
        if ref != result:
            first = next((i for i, (a, b) in enumerate(zip(ref, result)) if a != b),
                         min(len(ref), len(result)))
            raise SystemExit(f'First difference at file offset 0x{first:x}')
    if digest != EXPECTED:
        raise SystemExit('Build differs from the reference release')
    print('Exact match')


if __name__ == '__main__':
    main()
