// Only use a release checked by runtime.verify. Names and boundaries come from
// rebuild/symbols.txt and rebuild/extract.py, including the C local initializers.
const group = 0x1d99, first = 0x84, end = 0x8708;
const high = 'ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■ ';
const cp437 = bytes => Array.from(bytes, c => c < 128 ? String.fromCharCode(c) : high[c - 128]).join('');
const range = n => Array.from({ length: n }, (_, i) => i);
const fields = names => names.split(' ');

function dataSegment(exe, symbols) {
  const header = new DataView(exe.buffer, exe.byteOffset, exe.byteLength);
  if (exe.length < 28 || header.getUint16(0, true) !== 0x5a4d) throw new Error('Invalid DOS header');
  const base = (header.getUint16(8, true) + group) * 16;
  if (base + end > exe.length) throw new Error('Truncated data segment');
  const data = exe.subarray(base, base + end);
  const view = new DataView(data.buffer, data.byteOffset, end);
  const names = new Map(symbols.trim().split(/\r?\n/).map(line => {
    const [hex, name] = line.split(/\s+/);
    return [name.replace(/^_/, ''), Number.parseInt(hex, 16)];
  }));
  function address(key, size = 1) {
    const p = typeof key === 'number' ? key : names.get(key);
    if (!Number.isInteger(p) || p < first || p + size > end) throw new Error('Invalid DGROUP address for ' + key);
    return p;
  }
  function string(key) {
    const p = address(key);
    const stop = data.indexOf(0, p);
    if (stop < 0) throw new Error('Unterminated DOS string');
    return cp437(data.subarray(p, stop));
  }
  function pointer(key, i) {
    const slot = address(address(key) + 4 * i, 4);
    if (view.getUint16(slot + 2, true) !== group) throw new Error('Unexpected DOS string segment');
    const offset = view.getUint16(slot, true);
    return { slot, offset, text: string(offset) };
  }
  function words(key, n) {
    const p = address(key, n * 2);
    return range(n).map(i => view.getInt16(p + 2 * i, true));
  }
  function bytes(key, n) {
    const p = address(key, n);
    return Array.from(data.subarray(p, p + n));
  }
  return { address, words, bytes, pointer, string };
}

// files.c loadStringPool and diskPrompt. Offsets refer to the decoded pool,
// starting after the count. The two spare bytes do not belong to a prompt.
export function diskPrompts(data) {
  if (data.length < 4 || data.length > 65535) throw new Error('Invalid JUMBO.EXE size');
  const count = new DataView(data.buffer, data.byteOffset).getUint16(0, true);
  if (count !== 15) throw new Error('Unexpected disk prompt count');
  const pool = Uint8Array.from(data.subarray(2, -2), b => b - 50);
  let offset = 0;
  return range(count).map(id => {
    const stop = pool.indexOf(0, offset);
    if (stop < 0) throw new Error('Unterminated disk prompt');
    const language = ['French', 'Italian', 'German', 'Spanish', 'English'][Math.floor(id / 3)];
    const label = language + ' · ' + ['Error', 'Disk A', 'Disk B'][id % 3];
    const row = { label, offset, text: cp437(pool.subarray(offset, stop)) };
    offset = stop + 1;
    return row;
  });
}

function strings({ pointer, string, address }, add) {
  function text(symbol, name, source, lines) {
    add('TEXT', name, lines.length + ' strings', { symbol, source, lines });
  }
  const slots = (key, labels, start = 0) => fields(labels).map((label, i) =>
    ({ label, ...pointer(key, start + i) }));
  text('startup', 'Startup credits', 'setup.c', slots('startup', 'credit contact'));
  text('languages', 'Language selector', 'setup.c', slots('languages', 'keys heading back english french german italian spanish'));
  for (const locale of ['english', 'french', 'german', 'italian', 'spanish']) {
    // The language selector splits the French table. Its device order also differs.
    const french = locale === 'french';
    const audio = french ? 'mt32 adlib speaker blaster silent' : 'adlib speaker blaster mt32 silent';
    const labels = 'videoKeys videoHeading videoBack cga ega vga hercules tandy soundKeys soundHeading soundBack ' +
      audio + ' portKeys portHeading portBack port210 port220 port230 port240 port250 port260' +
      ' irqKeys irqHeading irqBack irq2 irq3 irq5 irq7 inputKeys inputHeading inputBack keyboard joystick';
    text(locale, locale[0].toUpperCase() + locale.slice(1) + ' setup', 'setup.c', [
      ...slots(locale, 'title prompt copyright rights noHardware proceed noBlaster noDriver'),
      ...slots(locale, labels, french ? 16 : 8),
    ]);
  }
  const literal = label => ({ label, offset: address(label), text: string(label) });
  text('bonusLines', 'Score & loading', 'hud.c · objects.c / healthLabel', [
    ...slots('bonusLines', 'level complete heading bonus life score wait loading'), literal('healthLabel'),
  ]);
  text('borderTop', 'DOS menu borders', 'setup.c', fields(
    'borderTop borderSide borderBase ruleTop ruleBase confirmTop confirmSide confirmBase errorTop errorSide errorBase'
  ).map(literal));
}

function palettes({ bytes, pointer }, add) {
  // palette.c PRESET and video.rs dac. Preserve all three representations.
  ['Caves', 'Level 1 bonus', 'Level 5 shaft & bonus', 'Level 5 main', 'Level 3 bonus', 'Level 7 bonus']
    .forEach((name, i) => {
      const symbol = 'colors' + i, raw = bytes(symbol, 48);
      const colors = range(16).map(slot => {
        const stored = raw.slice(slot * 3, slot * 3 + 3);
        const dac = stored.map(c => (c << 3) & 63);
        const rgb = dac.map(c => (c << 2) | (c >> 4));
        return { stored, dac, rgb };
      });
      add('PAL', name, '16 colors · ' + symbol, { symbol, source: 'palette.c · loadColors' + i, colors });
    });
  for (const [symbol, name, keys, count, stride] of [
    ['spriteColors', 'Sprite remapping', 'spriteNames', 21, 16],
    ['imageColors', 'Image remapping', 'imageNames', 12, 17],
    ['alternateColors', 'Alternate colors', 'imageNames', 12, 16],
  ]) {
    const raw = bytes(symbol, count * stride);
    const headers = ['Key', ...(stride === 17 ? ['Mode'] : []), ...range(16)];
    const rows = range(count).map(i => [pointer(keys, i).text, ...raw.slice(i * stride, (i + 1) * stride)]);
    add('MAP', name, count + ' mappings', { symbol, source: 'files.c', headers, rows });
  }
}

// room.h and objects.c selectRoom. Count words including the tag and keep the
// zero-based room number, even when two adjacent zero tags delimit an empty room.
const recordWords = [
  1, 4, 3, 4, 4, 6, 5, 5, 7, 5, 13, 13, 13, 13, 7, 9, 8, 4, 4, 4,
  5, 4, 4, 6, 5, 4, 13, 13, 4, 4, 6, 6, 7, 13, 13, 9, 7, 3, 13, 13,
];
const tags = fields('endRoom ladder contactHazard breakableFood breakableHazard prizeBox hiddenFood food travelSprites verticalHazard ' +
  'stageOnePatrol shootingPatrol stageOneHeavy stageOneWide leftShooter flyer lift decoration bonusDoor animatedHazard ' +
  'powerItem rightExit ceilingTrap wanderer floorSpikes offsetLadder alternatingPatrol contactPatrol largeFood extendingTrap ' +
  'aimedTrap diagonalHazard slowShooter stageThreePatrol stageThreeHeavy pairedAnimation randomHazard spring sleepingPatrol finalPatrol');
const regular = [1, 3, 5, 7], arena = [2, 4, 6];

function objectStreams({ address, words }, add) {
  const placements = [];
  const bonusStages = new Map();
  for (const [symbol, name, stage] of [
    ...regular.map(n => ['objects' + n, 'Level ' + n + ' objects', n]),
    ['caveObjects', 'Cave objects'], ['extraObjects', 'Bonus objects'],
  ]) {
    const rows = [];
    let room = 0, p = address(symbol);
    while (true) {
      const [tag] = words(p, 1);
      if (tag === 255) break;
      if (!recordWords[tag]) throw new Error('Unknown object tag in ' + symbol);
      if (!tag) room++;
      else {
        const values = words(p + 2, recordWords[tag] - 1);
        rows.push([room, p, tag, tags[tag], values]);
        if (stage) placements.push({ stage, room, tag, values });
        if (stage && tag === 18) bonusStages.set(values[2], stage);
        if (symbol === 'extraObjects') {
          if (!bonusStages.has(room)) throw new Error('Unlinked bonus object stream');
          placements.push({ stage: bonusStages.get(room), room, tag, values });
        }
      }
      p += 2 * recordWords[tag];
    }
    add('OBJECT', name, rows.length + ' records', {
      symbol, source: 'room.h · objects.c / selectRoom',
      description: 'Room and byte offset in DGROUP, followed by the tag and original signed words before initialization.',
      headers: ['Room', 'Offset', 'Tag', 'Object', 'Data words'], rows,
    });
  }
  return placements;
}

const enemyFields = fields('center reach reservedStep width height radius leftReach points food appear spareAppearFrame walk spareWalkFrame hurt strength reverse');
const part = (id, x = 0, y = 0, flip = false) => ({ id, x, y, flip });
const frame = (id, x, y) => ({ parts: [part(id, x, y)] });

function enemies({ words }, placements, add) {
  for (const [symbol, name, tag] of [
    ['stageOnePatrolSpec', 'Standard patrol', 10],
    ['shooterSpec', 'Shooting patrol', 11],
    ['heavyPatrolSpec', 'Heavy patrol', 12],
    ['widePatrolSpec', 'Wide patrol', 13],
    ['activePatrolSpec', 'Active patrol', 26],
    ['restingPatrolSpec', 'Resting patrol', 26],
    ['contactPatrolSpec', 'Contact patrol', 27],
    ['stageThreePatrolSpec', 'Level 3 patrol', 33],
    ['stageThreeHeavySpec', 'Level 3 heavy', 34],
    ['sleeperSpec', 'Sleeping patrol', 38],
    ['finalPatrolSpec', 'Final patrol', 39],
  ]) {
    const raw = words(symbol, 24);
    const spec = Object.fromEntries(enemyFields.map((field, i) => [field, raw[i]]));
    const frames = raw.slice(16).map(delta => ({ ...frame(spec.walk + delta), delta }));
    const rows = placements.filter(p => p.tag === tag).map(({ stage, room, values }) => [stage, room, ...values.slice(0, 4)]);
    const stages = [...new Set(rows.map(row => row[0]))];
    const poses = [
      ['Appear', spec.appear], ['Appear', spec.appear + 1], ['Hurt', spec.hurt],
      ['Food', spec.food], ['Food', spec.food + 1],
    ];
    if (tag === 11) poses.push(['Firing', spec.walk + 2]);
    if (tag === 38) poses.push(['Sleeping', 51]);
    const condition = tag === 38 ? 'A waiting enemy more than 70 px away draws sprite 51 without advancing.' :
      tag === 26 ? 'Active when (patrolCycle & 31) > 16 and the enemy is not collectible. Otherwise the resting table applies.' :
      tag === 27 ? 'The contact check adds a second pickup region worth 100 points.' :
      tag === 11 ? 'When firing, the game replaces the walk sprite with sprite ' + (spec.walk + 2) + '.' : '';
    add('ENEMY', name, 'Tag ' + tag + ' · ' + rows.length + ' spawns', {
      symbol, source: 'objects.c · moveEnemy', tag, stages, spec, frames, poses, shoots: tag === 11,
      description: 'Patrol advances 4 px per animation tick. Each frame adds a signed offset to walk. ' + condition,
      headers: ['Level', 'Room', 'Initial state', 'Lives', 'Start X', 'Start Y'], rows,
    });
  }
}

function sequences({ address, words, string }, placements, add) {
  function sequence(name, symbol, source, stages, frames, description, extra = {}) {
    add('ANIM', name, frames.length + ' frames · ' + (stages.length === 1 ? 'Level ' : 'Levels ') + stages.join(', '),
      { symbol, source, stages, frames, description, ...extra });
  }
  for (const isArena of [false, true]) {
    const [walk, steps, shifts, death, swing] = isArena ?
      ['walkFrames', 'steps', 'walkOffsets', 'deathFrames', 'swingFrames'] :
      ['walking', 'stride', 'shifts', 'deathCycle', 'swing'];
    const file = isArena ? 'level2.c' : 'objects.c';
    const movement = isArena ? 'arenaMovement' : 'updatePlayer';
    const stages = isArena ? arena : regular;
    const prefix = isArena ? 'Arena' : 'Player';
    const stride = words(steps, 6), dx = words(shifts, 6);
    sequence(prefix + ' walk', walk, file + ' · ' + movement, stages,
      words(walk, 6).map((id, i) => ({ ...frame(id, dx[i]), stride: stride[i] })),
      'Right-facing poses relative to the player. Movement comes from ' + steps + ' and the drawing offset comes from ' + shifts + '.');
    sequence(prefix + ' death', death, file + ' · loseLife', stages,
      words(death, 8).map(id => frame(id, -5)), 'Death phases 1–8, before the ghost rises.');
    const body = words(swing, 8);
    // ATTACK_TICKS = 2. Only the body selector adds AIR_SWING_OFFSET.
    // checkPlayer indexes the first two triples in each 12-word initializer.
    for (const strong of isArena ? [false] : [false, true]) {
      const clubOffset = address(swing) + 16 + (strong ? 24 : 0);
      const poses = words(clubOffset, 12);
      for (const air of [false, true]) {
        const frames = range(2).map(i => {
          const p = i * 2 + (air ? 4 : 0);
          return { parts: [part(body[p], 0, body[p + 1]), part(poses[3 * i + 2], poses[3 * i], poses[3 * i + 1])] };
        });
        sequence((strong ? 'Strong' : prefix) + (air ? ' air swing' : ' swing'), swing,
          file + ' · ' + movement + (isArena ? ' / arenaCollision' : ' / checkPlayer'), stages, frames,
          'Body first, club second. The air offset applies only to the body. The game reads the first two club poses.',
          { clubOffset, headers: ['Club pose', 'X', 'Y', 'Sprite', 'Usage'],
            rows: range(4).map(i => [i, ...poses.slice(i * 3, i * 3 + 3), i < 2 ? 'Drawn' : 'Unused']) });
      }
    }
  }
  const stagesFor = tag => [...new Set(placements.filter(p => p.tag === tag).map(p => p.stage))];
  sequence('Flyer', 'flightFrames', 'update.c · updateObjects', stagesFor(15),
    words('flightFrames', 8).map(delta => ({ ...frame(41 + delta), delta })), 'Object 15 adds each offset to sprite 41.');
  sequence('Floor spikes', 'spikeFrames', 'update.c · updateObjects', stagesFor(24),
    words('spikeFrames', 4).map((id, i) => ({ ...frame(id), state: ['Hidden', 'Rising', 'Up', 'Falling'][i] })),
    'Object 24 switches to rising at timer 15 and falling at 30. The timer resets to 14 at 45.');
  for (const base of [41, 45]) {
    sequence('Arena enemy ' + (base === 41 ? 'right' : 'left'), 'enemyFrames', 'level2.c · moveEnemies', [2],
      words('enemyFrames', 4).map(delta => ({ ...frame(base + delta), delta })),
      'The starting phase is randomized in play. This view starts at index 0 with sprite base ' + base + '.');
  }
  const attack = words('bossParts', 30);
  sequence('Level 2 attack', 'bossParts', 'level2.c · animateBoss', [2], range(5).map(i => {
    const [x, y, id, x2, y2, id2] = attack.slice(i * 6);
    return { parts: [part(id, x, y), part(id2, x2, y2)] };
  }), 'Attack phases 1–5. Each pose queues two parts at absolute coordinates.');
  for (const flip of [false, true]) {
    const symbol = flip ? 'facingLeft' : 'facingRight';
    const walk = words(symbol, 60);
    for (const outer of [false, true]) {
      const frames = range(5).map(i => {
        const data = walk.slice(12 * i, 12 * i + 12);
        const parts = [3, 6, 9].map(p => part(data[p + 2], data[p], data[p + 1], flip));
        parts.push(part(outer ? 33 : 32, data[0], data[1] + (outer ? 5 : 0), flip));
        return { parts, data };
      });
      sequence('Boss ' + (flip ? 'left' : 'right') + (outer ? ' · outer' : ' · center'), symbol,
        'level4.c · moveBoss', [4], frames,
        'Undamaged walk. The first triple draws last. X between 100 and 170 exclusive selects sprite 32, otherwise sprite 33 sits 5 px lower.');
    }
  }
  for (const [stage, symbol, x] of [[4, 'jumpFrames', 150], [6, 'springFrames', 110]]) {
    const raw = words(symbol, 8);
    sequence('Level ' + stage + ' spring', symbol, 'level' + stage + '.c · trampoline', [stage],
      range(4).map(i => frame(raw[i * 2 + 1], x, raw[i * 2])), 'Phase 0 is the resting spring. Each pair stores Y and sprite ID.');
  }
  const sheets = [1, 2, 3, 4].map(i => string('bossPartFile' + i).toUpperCase());
  sequence('Level 6 attack', 'bossFrames', 'level6.c · updateBossAttack', [6],
    words('bossFrames', 5).map(delta => ({ delta, parts: [part(delta, 80, 7), part(delta + 3, 208, 7)] })),
    'Phases 16–20 stamp two opaque parts. Indices start at elementBase, with the right part three slots after the left.', { sheets });
  // These sequences are calculated in the C routines, with no array in
  // DGROUP. Keep the controlling enum or function as the source reference.
  function calculated(name, symbol, source, stages, frames, description) {
    sequence(name, symbol, source, stages, frames, description, { calculated: true });
  }
  for (const isArena of [false, true]) {
    const stages = isArena ? arena : regular;
    const prefix = isArena ? 'Arena' : 'Player';
    const file = isArena ? 'level2.c' : 'objects.c';
    const ghost = isArena ? 17 : 39, shield = isArena ? 27 : 128;
    calculated(prefix + ' ghost', isArena ? 'GHOST_BASE' : 'GHOST_FRAME_BASE', file + ' · loseLife',
      stages, [frame(ghost + 1), frame(ghost)], 'The ghost starts at phase 1 and rises 4 px per step. Poses share a fixed origin here.');
    calculated(prefix + ' shield', 'SHIELD_BASE', file + (isArena ? ' · arenaPlayer' : ' · drawShield'),
      stages, [frame(shield + 1, -5, -11), frame(shield, -5, -11)],
      'Shield phases 1 and 0, relative to a standing player. Only phase 1 is visible during the final 15 ticks.');
  }
  calculated('Player climb', 'CLIMB_BASE', 'objects.c · updatePlayer', [...new Set([...stagesFor(1), ...stagesFor(25)])].sort(),
    [frame(16), frame(17)], 'Moving up or down toggles the low bit of walkPhase.');
  calculated('Door entry', 'ENTRY_FRAME_BASE', 'objects.c · updatePlayer', stagesFor(18),
    [1, 2, 3].map(phase => frame(44 + phase, 4)), 'The low two bits of bonusEntry select phases 1 through 3.');
  calculated('Level 2 damage', 'damageBoss', 'level2.c', [2],
    [frame(39, 136, 170), frame(40, 136, 168)], 'Boss damage phases 1 and 2, at absolute coordinates.');
  calculated('Level 6 victory', 'VICTORY_BASE', 'level6.c · level6', [6],
    range(4).map(i => frame(52 + i, 208, 7)), 'The right part cycles through four sprites during the victory scene.');
  const update = 'update.c · updateObjects';
  for (const [tag, name, symbol, base] of [
    [19, 'Bonus hazard', 'ANIMATED_HAZARD_BASE', 26], [23, 'Wanderer', 'WANDER_BASE', 122],
  ]) {
    sequence(name, symbol, update, stagesFor(tag), [frame(base), frame(base + 1)],
      'The low bit toggles on animation ticks. The preview uses the bonus room palette.',
      { calculated: true, bonus: true });
  }
  calculated('Level 7 spring', 'OBJ_SPRING', update, stagesFor(37), [frame(147, 0, 4), frame(148)],
    'Resting and triggered poses. Player contact selects the second sprite.');
  for (const [label, base, n, y] of [['First', 56, 5, 159], ['Second', 77, 4, 165]]) {
    calculated(label + ' paired cycle', 'OBJ_PAIRED_ANIMATION', update, stagesFor(35),
      range(n).map(i => frame(base + i, 0, y)), 'Each sprite lasts three animation ticks. X is randomized at wrap and held fixed here.');
  }
  calculated('Extending trap', 'OBJ_EXTENDING_TRAP', update, stagesFor(29),
    [[151, '0–10'], [152, '11'], [153, '12–19'], [152, '20'], [151, '21–39']].map(([id, phase]) =>
      ({ parts: [part(150), part(id, 16, 20)], state: 'Phase ' + phase })),
    'Each step shows one phase range in the 40-tick cycle.');
  for (const opening of [true, false]) {
    const start = opening ? 16 : 65;
    calculated(opening ? 'Prize box opening' : 'Prize box closing', 'OBJ_PRIZE_BOX', update,
      stagesFor(5), range(opening ? 5 : 6).map(i => ({
        ...frame(opening ? 86 + (i >> 1) : 88 - (i >> 1), 4, 11), state: 'Timer ' + (start + i),
      })), 'The sprite changes every two timer counts. The prize appears between the opening and closing sequences.');
  }
  calculated('Prize wobble', 'BOX_PRIZE_FRAME', update, stagesFor(5),
    [frame(89, 0, 1), frame(89, -1), frame(89, 0, -1), frame(89, 1)],
    'Beginning at timer 21, the low two timer bits move the prize one pixel from the box origin.');

}

// Stored lookup tables have no playback cadence.
function lookups({ words, bytes }, add) {
  function table(symbol, name, source, headers, rows) {
    add('ITEM', name, rows.length + ' entries', { symbol, source, headers, rows });
  }
  const powers = ['Jump', 'Clear', 'Time', 'Life', 'Shield', 'Club'];
  table('powerFrames', 'Power-ups', 'update.c · powerUp in objects.c', ['Kind', 'Power', 'Sprite'],
    words('powerFrames', 6).map((id, i) => [i, powers[i], id]));
  table('foodPoints', 'Food rewards', 'update.c · OBJ_FOOD', ['Kind', 'Sprite', 'Points'],
    words('foodPoints', 10).map((points, i) => [i, 62 + i, points]));
  table('pointValues', 'Score labels', 'objects.c · award', ['Slot', 'Points', 'Sprite'],
    words('pointValues', 5).map((points, i) => [i, points, 33 + i + 1]));

  const params = fields('keyScale multiplier feedback attack sustain envelope decay release attenuation tremolo vibrato keyRate fm wave');
  for (const [effect, count, note] of [['bonus', 10, 36], ['spring', 6, 36], ['club', 6, 24]]) {
    const symbol = effect + 'Opl', patch = words(symbol, 28);
    // adlib.c instrument reads two banks of 13 words, then both wave selectors.
    const rows = params.map((label, i) => [label, patch[i === 13 ? 26 : i], patch[i === 13 ? 27 : 13 + i]]);
    add('PATCH', effect[0].toUpperCase() + effect.slice(1) + ' effect', 'OPL · MIDI', {
      symbol, source: 'campaign.c · adlib.c / instrument', headers: ['Parameter', 'Operator 1', 'Operator 2'], rows,
      midi: bytes(effect + 'Midi', count), note,
      description: 'OPL note ' + note + '. The driver reads the low byte of each word and masks wave selectors to two bits.',
    });
  }
  const names = fields('defaultMod defaultCarrier bassMod bassCarrier snare tom cymbal hiHat');
  const patches = names.map(name => bytes(name, 13));
  add('PATCH', 'Default instruments', '8 OPL patches', {
    symbol: names[0], source: 'adlib.c · resetInstruments', headers: ['Parameter', ...names],
    rows: params.map((label, i) => [label, ...patches.map(p => i === 13 ? 0 : p[i])]),
    description: 'loadPatch reads 13 bytes per instrument. resetInstruments supplies waveform 0.',
  });
  const en = bytes('englishKeys', 49), other = bytes('otherKeys', 49);
  add('INPUT', 'Setup keys', '49 scan codes', {
    symbol: 'englishKeys', source: 'setup.c · readKey', headers: ['Scan', 'englishKeys', 'otherKeys'],
    rows: range(49).map(i => [i + 1, en[i], other[i]]),
    description: 'The English table also applies before a language is selected. Zero bytes are ignored.',
  });
  // main.c cursor initializers. Show source groups without assuming a display palette.
  for (const [symbol, offset, width] of [['PLANAR_CURSOR', 0x1bf4, 10], ['MONO_CURSOR', 0x1bf4 + 120, 6]]) {
    const data = bytes(offset, width * 12);
    add('CURSOR', width === 10 ? 'Planar cursor' : 'CGA / Hercules cursor', data.length + ' bytes', {
      symbol, offset, source: 'main.c · events.c / drawCursor',
      description: width === 10 ? 'Two groups per row. Each contains a mask and four bitplanes.' :
        'Original initializer in storage order, divided into six-byte blocks.',
      headers: ['Block', ...range(width)], rows: range(12).map(i => [i, ...data.slice(i * width, i * width + width)]),
    });
  }
}

export function readEmbedded(exe, symbols) {
  const ds = dataSegment(exe, symbols);
  const assets = [];
  function add(type, name, summary, record) {
    if (!record.calculated) record.offset ??= ds.address(record.symbol);
    if (record.stages && !record.sheets) {
      // level3.c and level5.c swap the numbered art sets.
      record.files = Object.fromEntries(record.stages.map(stage =>
        [stage, ds.string('spriteFile' + ({ 3: 5, 5: 3 }[stage] || stage)).toUpperCase()]));
    }
    assets.push({ type, name, archive: 'HISTORIK.EXE', summary, record });
  }
  const placements = objectStreams(ds, add);
  sequences(ds, placements, add);
  enemies(ds, placements, add);
  palettes(ds, add);
  strings(ds, add);
  lookups(ds, add);
  return assets;
}

export function readTerrain(data) {
  if (data.length !== 40 * 24) throw new Error('Invalid terrain table size');
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  const word = p => view.getInt16(p, true);
  return range(40).map(i => {
    const runs = [];
    for (let p = i * 24; p < (i + 1) * 24; p += 6) {
      if (word(p) === -1) return [i + 1, ...runs, ...Array(4 - runs.length).fill('—'), '−1'];
      runs.push([word(p), word(p + 2), word(p + 4)]);
    }
    return [i + 1, ...runs, 'No sentinel'];
  });
}
