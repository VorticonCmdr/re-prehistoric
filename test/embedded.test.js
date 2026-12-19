import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { readEmbedded, diskPrompts, readTerrain } from '../src/embedded.js';
import { readArchive } from '../src/formats.js';
import { composeFrames, spriteBank } from '../src/frames.js';
import { browse } from '../src/catalog.js';
import { createAtlas, required, verify } from '../src/runtime.js';

const symbols = readFileSync('rebuild/symbols.txt', 'utf8');
const available = required.every(name => existsSync('game/' + name));
const files = available && new Map(required.map(name => [name, readFileSync('game/' + name)]));
const exe = files && files.get('HISTORIK.EXE');
const assets = available && readEmbedded(exe, symbols);
const subset = type => assets.filter(a => a.type === type);
const record = name => assets.find(a => a.name === name).record;

test('rejects short headers, missing disk terminators and truncated terrain', () => {
  assert.throws(() => readEmbedded(new Uint8Array(20), symbols), /header/);
  const mz = new Uint8Array(28);
  mz.set([77, 90]);
  assert.throws(() => readEmbedded(mz, symbols), /Truncated/);
  assert.throws(() => diskPrompts(new Uint8Array(4)), /count/);
  assert.throws(() => diskPrompts(new Uint8Array([15, 0, 50, 50, 50])), /Unterminated/);
  assert.throws(() => readTerrain(new Uint8Array(959)), /size/);
  const terrain = new Uint8Array(960);
  terrain.set([255, 255], 24);
  const rows = readTerrain(terrain);
  assert.equal(rows[0].at(-1), 'No sentinel');
  assert.equal(rows[1].at(-1), '−1');
  assert.ok(rows.every(row => row.length === 6));
});

test('mirroring includes byte padding and transparent pixels preserve the previous part', () => {
  const sprite = { width: 2, height: 1, rgba: Uint8ClampedArray.of(1, 2, 3, 255, 0, 0, 0, 0) };
  const frame = { parts: [{ id: 1, x: 0, y: 0 }, { id: 1, x: 0, y: 0, flip: true }] };
  const [pose] = composeFrames({ frames: [frame] }, [sprite]);
  assert.equal(pose.width, 8);
  assert.equal(pose.rgba[0], 1);
  assert.equal(pose.rgba[28], 1);
  assert.throws(() => composeFrames({ frames: [frame] }, []), /Missing sprite/);
  frame.parts[1].x = 321;
  assert.throws(() => composeFrames({ frames: [frame] }, [sprite]), /bounds/);
});

test('only the known executable is accepted and invalid far pointers fail safely', { skip: !available }, async () => {
  const exeOnly = new Map([['HISTORIK.EXE', exe]]);
  await verify(exeOnly, null, ['HISTORIK.EXE']);
  const bad = Buffer.from(exe);
  const base = (bad.readUInt16LE(8) + 0x1d99) * 16;
  bad.writeUInt16LE(0, base + 0x5c2);
  assert.throws(() => readEmbedded(bad, symbols), /segment/);
  await assert.rejects(verify(new Map([['HISTORIK.EXE', bad]]), null, ['HISTORIK.EXE']), /Unsupported/);
  bad.writeUInt16LE(0x1d99, base + 0x5c2);
  bad.writeUInt16LE(0x8708, base + 0x5c0);
  assert.throws(() => readEmbedded(bad, symbols), /address/);
  bad.writeUInt16LE(0x8707, base + 0x5c0);
  bad[base + 0x8707] = 65;
  assert.throws(() => readEmbedded(bad, symbols), /Unterminated/);
});

test('setup includes the split French menu and disk prompts retain pool IDs', { skip: !available }, () => {
  assert.equal(subset('TEXT').flatMap(a => a.record.lines).length, 255);
  const fr = record('French setup').lines, en = record('English setup').lines;
  assert.equal(fr.length, 45);
  assert.equal(fr[8].slot - fr[7].slot, 36);
  assert.equal(en[8].slot - en[7].slot, 4);
  assert.equal(fr[19].label, 'mt32');
  assert.equal(en[19].label, 'adlib');
  assert.ok(fr.some(line => line.text.includes('é')));
  assert.ok(record('Score & loading').lines[3].text.endsWith('  '));
  const jumbo = readArchive(files.get('FILESA.CUR'), 'FILESA.CUR').find(a => a.name === 'JUMBO.EXE');
  const prompts = diskPrompts(jumbo.data);
  assert.equal(prompts.length, 15);
  assert.equal(prompts[12].label, 'English · Error');
  assert.equal(prompts[14].text, 'INSERT DISK B');
});

test('room streams select patrol specs and preserve the original signed offsets', { skip: !available }, () => {
  assert.equal(subset('OBJECT').flatMap(a => a.record.rows).length, 719);
  assert.equal(subset('ENEMY').length, 11);
  const shot = record('Shooting patrol');
  assert.deepEqual(shot.stages, [1, 3, 5, 7]);
  assert.equal(shot.rows.length, 14);
  assert.deepEqual(record('Active patrol').rows, record('Resting patrol').rows);
  assert.equal(Object.keys(shot.spec).length, 16);
  assert.equal(shot.spec.walk, 106);
  assert.equal(shot.frames[1].parts[0].id, 107);
  const walk = record('Player walk');
  assert.equal(walk.files[3], 'L5SPR.MAT');
  assert.equal(walk.frames[1].parts[0].x, -6);
  assert.equal(record('Strong air swing').clubOffset, 0x8068);
  assert.equal(record('Strong air swing').frames[1].parts[1].y, 3);
  assert.equal(record('Arena swing').clubOffset, 0x1e46);
  assert.equal(record('Player climb').offset, undefined);
  assert.equal(browse(assets, 'walk', 'ANIM', 'HISTORIK.EXE', false)[0].name, 'Player walk');
  assert.equal(record('Bonus effect').midi.length, 10);
  assert.deepEqual(record('Bonus effect').rows.at(-1), ['wave', 3, 0]);
});

test('all presets match the Rust DAC and all frame references resolve in the selected art sets', { skip: !available }, async () => {
  const wasm = await WebAssembly.compile(readFileSync('src/generated/prehistorik.wasm'));
  const atlas = await createAtlas(wasm, files);
  const bank = spriteBank(atlas, ['FILESA.VGA', 'FILESB.VGA'].flatMap(f => readArchive(files.get(f), f)));
  const examples = [[1, 'Cave'], [1, 'Bonus'], [5, 'Bonus'], [5, 'Room'], [3, 'Bonus'], [7, 'Bonus']];
  assert.equal(subset('PAL').length, 6);
  examples.forEach(([stage, kind], i) => {
    const room = atlas.rooms.find(r => r.stage === stage && r.kind === kind);
    const colors = subset('PAL').find(a => a.record.symbol === 'colors' + i).record.colors;
    assert.deepEqual(colors.flatMap(c => [...c.rgb, 255]), [...atlas.read(room.index).colors]);
  });
  assert.equal(subset('ANIM').length, 39);
  const transparent = [];
  for (const { record: r } of assets.filter(a => a.record.frames)) {
    assert.ok(r.stages.length);
    for (const stage of r.stages) {
      const images = bank(r, stage);
      for (const [, id] of r.poses || []) assert.ok(images[id - 1]);
      const poses = composeFrames(r, images);
      assert.equal(poses.length, r.frames.length);
      poses.forEach((pose, i) => {
        if (!pose.rgba.some((b, j) => j % 4 === 3 && b)) transparent.push([stage, r.frames[i].parts[0].id]);
      });
    }
  }
  // Three 16×1 sprites with entirely clear masks in L7SPR.MAT.
  assert.deepEqual(transparent, [[7, 59], [7, 60], [7, 80]]);
  assert.notEqual(bank(record('Heavy patrol'), 5), bank(record('Heavy patrol'), 5, true));
});
