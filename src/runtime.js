// Only this exact release has the layouts described by rebuild/symbols.txt.
// Check the inputs before traversing variable-length tables.
const releases = {
  'HISTORIK.EXE': [164166, '5cea262f9610657af8b55c10b277ec30ffe99df35294d5f8c9f520a30e029c96'],
  'FILESA.CUR': [54304, 'eeb2e85ab2440ef91d54c808bd93fa6e6962b48d422beed1c06e32d684b962ec'],
  'FILESA.VGA': [208705, 'ec0b7a025ff1ef2391afc3675d3a4079f93b9df780d2bdf9715a1d2d5987b0fa'],
  'FILESB.CUR': [61207, '088806e36c4f836862989c5679a68c98b922cdac31c923d4e189cce37dcff098'],
  'FILESB.VGA': [295166, '6bfebd59c28e01878ce7575652a5e2a1f9fc0a9b6d3cf68039b4070ecb463d1a'],
};

export const required = Object.keys(releases);

export async function verify(files, module, names = required) {
  let hasher;
  for (const name of names) {
    const [size, hash] = releases[name];
    const data = files.get(name);
    if (!data) throw new Error('Missing ' + name);
    if (data.length !== size) throw new Error('Unexpected file size for ' + name);
    let digest;
    if (globalThis.crypto?.subtle) {
      digest = new Uint8Array(await crypto.subtle.digest('SHA-256', data));
    } else {
      // Only checksum and reserve run in this instance. LAN HTTP lacks SubtleCrypto.
      hasher ??= new WebAssembly.Instance(module, { env: {
        report() {}, present() {}, midi() {},
      } }).exports;
      const start = hasher.reserve(data.length);
      new Uint8Array(hasher.memory.buffer, start, data.length).set(data);
      const result = hasher.checksum();
      digest = new Uint8Array(hasher.memory.buffer, result, 32);
    }
    if (Array.from(digest, b => b.toString(16).padStart(2, '0')).join('') !== hash) {
      throw new Error('Unsupported release of ' + name);
    }
  }
}

async function loadGame(module, files, present, midi) {
  await verify(files, module);
  let panic;
  const wasm = (await WebAssembly.instantiate(module, { env: {
    midi,
    report(ptr, len) {
      panic = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, ptr, len));
    },
    present(pixels, pcm, samples, bytes) {
      const buf = wasm.memory.buffer;
      present(new Uint8ClampedArray(buf, pixels, bytes), new Float32Array(buf, pcm, samples));
    },
  } })).exports;
  for (const name of required) {
    const data = files.get(name);
    const ptr = wasm.reserve(data.length);
    new Uint8Array(wasm.memory.buffer, ptr, data.length).set(data);
    const ok = name === 'HISTORIK.EXE' ? wasm.prepare() : wasm.load_archive();
    if (!ok) throw new Error('Invalid game data in ' + name);
  }
  function call(run) {
    try {
      return run();
    } catch (error) {
      if (panic) throw new Error(panic, { cause: error });
      throw error;
    }
  }
  return { wasm, call };
}

export async function createGame(module, files, mode, present, midi = () => {}) {
  const { wasm, call } = await loadGame(module, files, present, midi);
  const phases = ['retrace', 'button', 'timed', 'page'];
  let phase;
  return {
    get phase() { return phase; },
    get state() { return new DataView(wasm.memory.buffer, wasm.state_ptr(), 65536); },
    tick(input) {
      phase = phases[call(() => wasm.run(mode.charCodeAt(0), input))];
    },
  };
}

export async function createAtlas(module, files) {
  const { wasm, call } = await loadGame(module, files, () => {}, () => {});
  const ptr = call(() => wasm.room_index());
  const view = new DataView(wasm.memory.buffer, ptr);
  const count = view.getUint32(0, true);
  const rooms = Array.from({ length: count }, (_, index) => {
    const p = 4 + 4 * index;
    return {
      index, stage: view.getUint8(p), kind: ['Room', 'Cave', 'Bonus', 'Boss'][view.getUint8(p + 1)],
      id: view.getUint8(p + 2), from: view.getUint8(p + 3),
    };
  });
  const cache = new Map();
  function read(index) {
    if (!rooms[index]) throw new RangeError('Invalid room index');
    if (!cache.has(index)) {
      const start = call(() => wasm.room_preview(index));
      if (!start) throw new Error('Room preview unavailable');
      const pixels = 320 * 200;
      const bytes = new Uint8Array(wasm.memory.buffer, start, 64 + 2 * pixels + pixels / 8).slice();
      cache.set(index, {
        colors: bytes.subarray(0, 64),
        terrain: bytes.subarray(64, 64 + pixels),
        objects: bytes.subarray(64 + pixels, 64 + 2 * pixels),
        collision: bytes.subarray(64 + 2 * pixels),
      });
    }
    return cache.get(index);
  }
  return { rooms, read };
}
