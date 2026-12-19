import { createHash } from 'node:crypto';
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { createAtlas, createGame, required, verify } from '../src/runtime.js';
import { readArchive, readLbm } from '../src/formats.js';

const available = required.every(name => existsSync('game/' + name));
const files = available && new Map(required.map(name => [name, readFileSync('game/' + name)]));
const offsets = Object.fromEntries(readFileSync('rebuild/symbols.txt', 'utf8').trim().split('\n').map(line => {
  const [hex, name] = line.split(' ');
  return [name.slice(1), Number.parseInt(hex, 16)];
}));
const fire = 16;
let module;

async function session(mode = 'S', hash) {
  module ??= await WebAssembly.compile(readFileSync('src/generated/prehistorik.wasm'));
  const output = { peak: 0, frames: 0, midi: [] };
  const game = await createGame(module, files, mode, (pixels, samples) => {
    hash?.update(pixels).update(samples);
    output.frames++;
    output.pixels = pixels;
    assert.equal(samples.length, 630);
    for (const sample of samples) output.peak = Math.max(output.peak, Math.abs(sample));
  }, byte => output.midi.push(byte));
  function get(name) {
    assert.ok(name in offsets, name);
    return game.state.getInt16(offsets[name], true);
  }
  function set(fields) {
    for (const [name, value] of Object.entries(fields)) {
      assert.ok(name in offsets, name);
      game.state.setInt16(offsets[name], value, true);
    }
  }
  function until(done, key = 0, limit = 1600) {
    for (let n = 0; n < limit; n++) {
      game.tick(typeof key === 'function' ? key() : key);
      if (done()) return;
    }
    assert.fail('Timed out at ' + [game.phase, get('levelDataNumber'), get('roomNumber'), get('playerX'), get('playerY')]);
  }
  const page = (key = 0) => until(() => game.phase === 'page' && !get('changeRoom'), key);
  const advance = () => ['button', 'timed'].includes(game.phase) ? fire : 0;
  return { game, get, set, until, page, advance, output };
}

test('the Wasm player needs only browser outputs and can hash data on LAN HTTP', async () => {
  module ??= await WebAssembly.compile(readFileSync('src/generated/prehistorik.wasm'));
  const imports = WebAssembly.Module.imports(module).map(i => i.module + '.' + i.name).sort();
  assert.deepEqual(imports, ['env.midi', 'env.present', 'env.report']);
  const wasm = new WebAssembly.Instance(module, { env: {
    report() {}, present() {}, midi() {},
  } }).exports;
  const bytes = Buffer.from('abc');
  const ptr = wasm.reserve(bytes.length);
  new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
  const digest = wasm.checksum();
  assert.deepEqual(Buffer.from(wasm.memory.buffer, digest, 32), createHash('sha256').update(bytes).digest());
});

test('rejects absent, truncated and altered game data before entering Wasm', async () => {
  await assert.rejects(verify(new Map()), /Missing HISTORIK/);
  const bad = new Map([['HISTORIK.EXE', new Uint8Array(8)]]);
  await assert.rejects(verify(bad), /size/);
  bad.set('HISTORIK.EXE', new Uint8Array(164166));
  await assert.rejects(verify(bad), /Unsupported release/);
});

test('title pixels, keyboard movement, attack, jump, room wipe and game over', { skip: !available }, async () => {
  const { game, get, set, until, page, advance, output } = await session();
  until(() => game.phase === 'timed');
  const title = readArchive(files.get('FILESA.VGA'), 'FILESA.VGA').find(a => a.name === 'TITRE1.PC1');
  const { rgba } = readLbm(title.data);
  // VGA discards two component bits before expanding six-bit DAC values.
  assert.ok(output.pixels.every((byte, i) => byte === ((rgba[i] & 252) | (rgba[i] >> 6))));
  assert.ok(output.peak > 0 && output.peak <= 1);
  page(advance);
  assert.deepEqual(['lives', 'playerX', 'playerY', 'remaining', 'health'].map(get), [3, 100, 76, 99, 10]);
  until(() => get('playerY') === 126);
  page(fire);
  assert.equal(get('attackFrames'), 1);
  page();
  page(4);
  assert.ok(get('launched'));
  page(4);
  assert.ok(get('playerY') < 126);
  until(() => get('roomNumber') === 1, 2);
  page();
  assert.equal(get('roomNumber'), 1);
  assert.ok(get('playerX') < 40);
  // Make this death the last one and let the normal game-over path run.
  set({ lives: 0, deathPhase: 1, ghostPhase: 1 });
  until(() => get('lives') < 0);
  until(() => game.phase === 'timed');
  until(() => game.phase === 'button', advance);
  page(advance);
  assert.equal(get('lives'), 3);
  assert.equal(get('roomNumber'), 0);
});

test('mouse dead zone, BIOS tick sampling, keyboard takeover and sound switches', { skip: !available }, async () => {
  const { game, get, until, page, advance } = await session('N');
  const flag = name => game.state.getUint8(offsets[name]);
  page(advance);
  until(() => get('playerY') === 126);
  const mouse = (dx, dy) => 128 | ((dx & 0xfff) << 8) | (dy << 20);
  game.tick(mouse(-10, 10));
  assert.equal(flag('mouseActive'), 1);
  assert.equal(flag('primary'), 1);
  page();
  assert.equal(flag('inputLeft'), 0);
  assert.equal(flag('inputDown'), 0);
  game.tick(mouse(-11, 11));
  until(() => flag('inputLeft') && flag('inputDown'), 0, 6);
  game.tick(2 | 32 | 64);
  assert.equal(flag('inputRight'), 1);
  assert.equal(flag('mouseActive'), 0);
  assert.equal(flag('inputLeft'), 0);
  assert.equal(flag('soundEnabled'), 0);
  assert.equal(flag('musicEnabled'), 0);
  assert.equal(get('masterVolume'), 0);
});

// Former linked C/Wasm build, using the same scripted inputs below.
// Hash RGBA followed by mono Float32 PCM for every refresh, including fades.
const campaignReference = {
  S: [20224, '04de31c7df995cac5c091ec0349d4606e50b836151cca75bc8c922ebc08fc6e8'],
  A: [20224, 'f85663001e67b1043367ef5a0fb00a07441cc54df53845b63f5910a0d181712b'],
  I: [18220, '61dedd1fdd155c43196e894f884e202067460d0aa78090454745db27771abd27'],
  R: [20224, 'eb35c2266b8a1cba3e38460d200b3a6cbc9608f776ef5103d43fef2a570098ac'],
  N: [18072, 'b9cff7edd452902939da20dd15b03c897089f49f7074ad091d1699e787e916c9'],
};

test('the level browser renders every scene from verified game files', { skip: !available }, async () => {
  module ??= await WebAssembly.compile(readFileSync('src/generated/prehistorik.wasm'));
  await assert.rejects(createAtlas(module, new Map()), /Missing HISTORIK.EXE/);
  const atlas = await createAtlas(module, files);
  const kind = name => atlas.rooms.filter(room => room.kind === name);
  assert.equal(kind('Room').length, 76);
  assert.deepEqual(kind('Boss').map(r => r.stage), [2, 4, 6]);
  assert.deepEqual(kind('Cave').map(r => [r.id, r.from]), [[100, 5], [101, 14]]);
  assert.deepEqual(kind('Bonus').map(r => r.id).sort((a, b) => a - b), Array.from({ length: 53 }, (_, i) => i));
  assert.equal(kind('Bonus').find(r => r.id === 22).stage, 5);
  assert.equal(kind('Bonus').find(r => r.id === 26).stage, 3);
  assert.throws(() => atlas.read(atlas.rooms.length), /Invalid room/);
  for (const room of atlas.rooms) {
    const { terrain, objects, colors, collision } = atlas.read(room.index);
    assert.equal(colors.length, 64);
    assert.equal(terrain.length, 64000);
    assert.equal(objects.length, 64000);
    assert.equal(collision.length, 8000);
    assert.ok(new Set(objects).size > 2);
    assert.ok(objects.every(pixel => pixel < 16) && terrain.every(pixel => pixel < 16));
    assert.ok(colors.some((value, i) => i % 4 !== 3 && value > 0));
  }
});

async function checkCampaign(mode) {
  const hash = createHash('sha256');
  const { game, get, set, until, page, advance, output } = await session(mode, hash);
  const atlas = mode === 'S' ? await createAtlas(module, files) : null;
  let stage;
  function checkTerrain(kind, id) {
    if (!atlas) return;
    const scene = atlas.rooms.find(room => room.stage === stage && room.kind === kind && room.id === id);
    assert.ok(scene, [stage, kind, id].join(' '));
    const state = game.state;
    const start = state.byteOffset + state.getUint32(offsets.collision, true);
    const collision = new Uint8Array(state.buffer, start, 8000);
    assert.ok(Buffer.from(collision).equals(atlas.read(scene.index).collision),
      'Terrain mismatch for ' + [stage, kind, id].join(' '));
  }
  const bonusRanges = { 1: [0, 22], 3: [26, 39], 5: [22, 26], 7: [39, 53] };
  const atTally = () => output.pixels.length === 640 * 200 * 4;
  const place = (x, y) => set({
    playerX: x, playerY: y, deathPhase: 0, ghostPhase: 0, shieldTicks: 99,
    climbing: 0, launched: 0, ridingPair: 0, rideOrEntryTimer: 0, attackFrames: 0,
  });
  const room = number => {
    place(100, 50);
    set({ roomNumber: number, changeRoom: 1 });
    page();
    assert.equal(get('roomNumber'), number);
    checkTerrain(number >= 100 ? 'Cave' : 'Room', number);
  };
  for (stage = 1; stage <= 7; stage++) {
    page(advance);
    assert.equal(game.state.getUint8(0x7cd1 + 20), 48 + stage);
    if (stage % 2) {
      checkTerrain('Room', 0);
      // Inject entry state only. The game still loads the object stream,
      // builds the terrain, updates objects and paints the first frame.
      const [first, end] = bonusRanges[stage];
      for (let index = first; index < end; index++) {
        const original = get('roomObjects');
        place(100, 50);
        set({ bonusEntry: index * 4 + 3 });
        page();
        checkTerrain('Bonus', index);
        assert.notEqual(get('roomObjects'), original, 'bonus room ' + index);
        set({ changeRoom: 1 });
        page();
        assert.equal(get('roomObjects'), original);
      }
      if (stage === 1) {
        room(100);
        room(101);
      }
      for (let index = 1; index <= 18; index++) room(index);
      // Exercise each stage's own gate instead of assigning STAGE_COMPLETE.
      set({ foodCount: 45, roomCleared: 1 });
      if (stage === 1) place(270, 120);
      if (stage === 3) { place(299, 2); set({ ridingPair: 1 }); }
      if (stage === 5) place(300, 68);
      if (stage === 7) {
        // The sleeping patrols in the final room cancel door entry while
        // alive. Collect each one using the POWER_CLEAR effect.
        set({ clearEnemies: 1 });
        for (const x of [32, 108, 164, 226]) {
          place(x, 114);
          page();
        }
        place(240, 127);
        page(8);
        assert.equal(get('roomCleared'), 1);
      }
    } else {
      // Set up the last hit. The game resolves the collision and exit animation.
      const bar = 'bossBar' + stage;
      assert.equal(get(bar), 317);
      place(stage === 6 ? 190 : 100, stage === 6 ? 36 : 166);
      set({ [bar]: 273, attackFrames: 1, playerFacesLeft: 0 });
      if (stage === 4) set({ bossX: 180, bossFacesLeft4: 0 });
      if (stage === 6) set({ attackPhase6: 1 });
      until(() => get(bar) === 272, 0, 30);
    }
    until(atTally);
    assert.equal(game.state.getUint8(0x7c50 + 6), 48 + stage);
    const score = () => game.state.getUint32(offsets.score, true);
    const expected = score() + 5000 + 1000 * get('lives');
    until(() => !atTally(), advance);
    assert.equal(score(), expected);
  }
  until(() => game.phase === 'button');
  assert.ok(output.pixels.some((byte, i) => i % 4 !== 3 && byte > 0));
  until(() => game.phase === 'button', advance);
  page(advance);
  assert.equal(get('levelDataNumber'), 1);
  assert.equal(get('lives'), 3);
  assert.equal(output.frames, campaignReference[mode][0]);
  assert.equal(hash.digest('hex'), campaignReference[mode][1]);
}

for (const mode of process.env.ALL_SOUND_MODES === '1' ? Object.keys(campaignReference) : ['S']) {
  test(`campaign matches the reference through every room and boss exit (${mode})`,
    { skip: !available }, () => checkCampaign(mode));
}

test('other sound modes deliver speaker, OPL, MIDI or silent output', { skip: !available }, async () => {
  for (const mode of ['I', 'A', 'R', 'N']) {
    const { output, until, game } = await session(mode);
    until(() => game.phase === 'timed');
    assert.equal(output.peak > 0, mode === 'I' || mode === 'A', mode);
    assert.equal(output.midi.length > 0, mode === 'R', mode);
  }
});
