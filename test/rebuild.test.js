import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import {
  cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync,
} from 'node:fs';
import { join, resolve, basename } from 'node:path';
import { tmpdir } from 'node:os';

const tc = resolve(process.env.TC15 || 'rebuild/tc');
const reference = 'game/HISTORIK.EXE';
const tools = ['TCC.EXE', 'TLINK.EXE', 'C0L.OBJ', 'CL.LIB'];
const available = existsSync(reference) && tools.every(file => existsSync(join(tc, file)));

function relocations(exe) {
  const count = exe.readUInt16LE(6);
  const table = exe.readUInt16LE(24);
  return Array.from({ length: count }, (_, i) => {
    const pos = table + 4 * i;
    return exe.readUInt16LE(pos) + 16 * exe.readUInt16LE(pos + 2);
  }).sort((a, b) => a - b);
}

test('Turbo C and NASM rebuild from source after extracting data once', { skip: !available }, t => {
  const dir = mkdtempSync(join(tmpdir(), 'historik-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const src = join(dir, 'rebuild');
  cpSync('rebuild', src, {
    recursive: true,
    filter: path => !['tc', 'local', 'build', '__pycache__'].includes(basename(path)),
  });

  function run(script) {
    return spawnSync('python3', [script], {
      cwd: src, encoding: 'utf8', env: { ...process.env, TC15: tc }, timeout: 30000,
    });
  }

  const original = readFileSync(reference);
  const copy = join(dir, reference);
  mkdirSync(join(dir, 'game'));
  writeFileSync(copy, original.subarray(0, 100));
  assert.match(run('extract.py').stderr, /Unknown HISTORIK.EXE release/);
  writeFileSync(copy, original);
  const preparation = run('extract.py');
  assert.equal(preparation.status, 0, preparation.stderr);
  rmSync(copy);

  const build = run('build.py');
  assert.equal(build.status, 0, build.stdout + build.stderr);
  const linked = readFileSync(join(src, 'build/linked.exe'));
  assert.equal(linked.readUInt16LE(6), 1917);
  assert.deepEqual(relocations(linked), relocations(original));
  assert.ok(linked.subarray(linked.readUInt16LE(8) * 16).equals(original.subarray(8192)));
  assert.ok(readFileSync(join(src, 'build/HISTORIK.EXE')).equals(original));

  const report = readFileSync(join(src, 'build/c_sizes.tsv'), 'utf8').trim().split('\n');
  assert.equal(report.shift(), 'source\tsegment\tbytes');
  const sizes = new Map(report.map(row => {
    const [file, , bytes] = row.split('\t');
    return [file, Number(bytes)];
  }));
  assert.equal(sizes.size, 28);
  assert.equal(sizes.get('farfree.c'), 569);
  sizes.delete('farfree.c');
  assert.equal([...sizes.values()].reduce((sum, size) => sum + size, 0), 100321);

  // Each edit should change one byte per expansion in its own load range.
  // The VGA macro emits eight directions. The shared health limit is used
  // on entry to four stages and when restoring health during play.
  const edits = [
    ['video.c', 'rgb = malloc(PLANAR_RGB_BYTES);', 'rgb = malloc(PLANAR_RGB_BYTES + 1);', [0x00521, 0x041e0]],
    ['files.c', 'CACHE_EXTRA = 300', 'CACHE_EXTRA = 301', [0x04d41, 0x0847f]],
    ['events.c', 'cursorX = CURSOR_MAX_X;', 'cursorX = CURSOR_MAX_X - 1;', [0x0847f, 0x09b44]],
    ['asm/vga.asm', 'sub bx, byte +LINE_UNIT', 'sub bx, byte +(LINE_UNIT+1)', [0x0caaa, 0x0cfab, 8]],
    ['asm/unpack.asm', 'mov ch, TOKEN_FIRST_BIT', 'mov ch, TOKEN_FIRST_BIT >> 1', [0x10b0c, 0x110c2]],
    ['play.h', 'MAX_HEALTH = 10', 'MAX_HEALTH = 9',
      [0x11f30, 0x1276d], [0x1276d, 0x13616], [0x13616, 0x13cf7],
      [0x15b2c, 0x163c3], [0x1823b, 0x1a043]],
    ['update.c', 'WANDER_RESET_Y = 130', 'WANDER_RESET_Y = 131', [0x1a043, 0x1bd76]],
    ['campaign.c', 'STARTING_LIVES = 3', 'STARTING_LIVES = 4', [0x1bd76, 0x1c7ca]],
    ['asm/timer.asm', 'mov al, PIT_SQUARE_LO_HI', 'mov al, PIT_SQUARE_LO_HI - 2', [0x1c8d6, 0x1ca27]],
    ['farfree.c', 'HEAP_HEADER_BYTES 4', 'HEAP_HEADER_BYTES 6', [0x1cd64, 0x1cf9d]],
  ];
  for (const [file, before, after] of edits) {
    const path = join(src, file);
    const code = readFileSync(path, 'utf8');
    assert.ok(code.includes(before), file);
    writeFileSync(path, code.replace(before, after));
  }
  const changed = run('build.py');
  assert.equal(changed.status, 1);
  assert.match(changed.stderr, /differs from the reference/);
  const modified = readFileSync(join(src, 'build/HISTORIK.EXE'));
  assert.equal(modified.length, original.length);
  const differences = [];
  original.forEach((byte, i) => {
    if (byte !== modified[i]) differences.push(i - 8192);
  });
  let expected = 0;
  for (const [file, , , ...ranges] of edits) {
    for (const [start, end, count = 1] of ranges) {
      const actual = differences.filter(pos => pos >= start && pos < end);
      assert.equal(actual.length, count, file + ' starting at ' + start.toString(16) + 'h');
      expected += count;
    }
  }
  assert.equal(differences.length, expected);
});
