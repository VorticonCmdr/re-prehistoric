const ascii = (data, start, length) => new TextDecoder('ascii').decode(data.subarray(start, start + length));
const view = data => new DataView(data.buffer, data.byteOffset, data.byteLength);
const requireBytes = (data, start, length) => {
  if (start < 0 || length < 0 || start + length > data.length) throw new Error('Truncated or invalid asset');
};
export const extension = name => name.split('.').at(-1).toUpperCase();

export function decompress(data) {
  requireBytes(data, 0, 4);
  const size = view(data).getUint32(0);
  if (size > 16 * 1024 * 1024) throw new Error('Decoded asset exceeds 16 MiB');
  const result = new Uint8Array(size);
  let bit = 32, pos = 0;
  const read = n => {
    if (bit + n > data.length * 8) throw new Error('Truncated LZSS stream');
    let value = 0;
    while (n--) { value = (value << 1) | ((data[bit >> 3] >> (7 - (bit & 7))) & 1); bit++; }
    return value;
  };
  while (pos < size) {
    if (!read(1)) { result[pos++] = read(8); continue; }
    const length = read(2) + 2, distance = read(8) + 1;
    if (pos + length > size) throw new Error('LZSS output overrun');
    for (let i = 0; i < length; i++) {
      // The original decoder's prehistory is zero-filled.
      result[pos] = pos < distance ? 0 : result[pos - distance];
      pos++;
    }
  }
  return result;
}

export function readArchive(data, archive) {
  requireBytes(data, 0, 6);
  const dv = view(data), start = dv.getUint16(0, true);
  if (start < 6 || start > data.length) throw new Error('Invalid archive directory offset');
  const assets = [];
  let p = 2, offset = start, terminated = false;
  while (p + 4 <= start) {
    const size = dv.getUint32(p, true); p += 4;
    if (!size) { terminated = true; break; }
    const end = data.indexOf(0, p);
    if (end < p || end >= start) throw new Error('Unterminated archive filename');
    const name = ascii(data, p, end - p); p = end + 1;
    if (!/^[ -~]+$/.test(name)) throw new Error('Invalid archive filename');
    requireBytes(data, offset, size);
    const stored = data.subarray(offset, offset + size);
    const compressed = ['MAT', 'MDI', 'PC1'].includes(extension(name)) && name.toUpperCase() !== 'CHARSET1.MAT';
    assets.push({ name, archive, stored, data: compressed ? decompress(stored) : stored, compressed });
    offset += size;
  }
  if (!terminated || offset !== data.length) throw new Error('Archive length or terminator mismatch');
  return assets;
}

export function unpackRle(data, expected) {
  const out = new Uint8Array(expected);
  let p = 0, o = 0;
  while (o < expected) {
    requireBytes(data, p, 1);
    const code = data[p++];
    if (code === 128) continue; // ByteRun1 no-op, verified against local assets.
    const count = code < 128 ? code + 1 : 257 - code;
    if (o + count > expected) throw new Error('RLE output overrun');
    requireBytes(data, p, code < 128 ? count : 1);
    if (code < 128) { out.set(data.subarray(p, p + count), o); p += count; }
    else out.fill(data[p++], o, o + count);
    o += count;
  }
  if (p !== data.length) throw new Error('Unexpected trailing RLE data');
  return out;
}

export const egaPalette = [
  [0,0,0],[0,0,170],[0,170,0],[0,170,170],[170,0,0],[170,0,170],[170,85,0],[170,170,170],
  [85,85,85],[85,85,255],[85,255,85],[85,255,255],[255,85,85],[255,85,255],[255,255,85],[255,255,255],
];

function planarPixels(raw, width, height, planes, rowBytes, palette, arrangement, mask = false, colorPlanes = mask ? planes - 1 : planes) {
  if (width * height > 4_000_000) throw new Error('Image dimensions too large');
  const rgba = new Uint8ClampedArray(width * height * 4);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const bit = 7 - x % 8, col = x >> 3;
    const at = plane => arrangement === 'rows' ? (y * planes + plane) * rowBytes + col : (plane * height + y) * rowBytes + col;
    let index = 0;
    for (let plane = 0; plane < colorPlanes; plane++) index |= ((raw[at(plane)] >> bit) & 1) << plane;
    const p = (y * width + x) * 4;
    rgba.set(palette[index] || [0, 0, 0], p);
    rgba[p + 3] = mask && !((raw[at(planes - 1)] >> bit) & 1) ? 0 : 255;
  }
  return { width, height, rgba };
}

export function readLbm(data) {
  requireBytes(data, 0, 12);
  if (ascii(data, 0, 4) !== 'FORM') throw new Error('Not an IFF image');
  const dv = view(data), kind = ascii(data, 8, 4), end = dv.getUint32(4) + 8;
  if (!['ILBM', 'PBM '].includes(kind) || end > data.length) throw new Error('Invalid IFF image');
  const chunks = new Map();
  for (let p = 12; p < end;) {
    requireBytes(data, p, 8); const n = dv.getUint32(p + 4);
    requireBytes(data, p + 8, n); chunks.set(ascii(data, p, 4), data.subarray(p + 8, p + 8 + n));
    p += 8 + n + (n & 1);
  }
  const header = chunks.get('BMHD'), body = chunks.get('BODY');
  if (!header || !body) throw new Error('Missing image header or pixels');
  requireBytes(header, 0, 20);
  const h = view(header), width = h.getUint16(0), height = h.getUint16(2), planes = header[8], mask = header[9];
  if (!width || !height || planes > 8 || planes < 1 || mask > 2 || header[10] > 1 || width * height > 4_000_000) throw new Error('Unsupported image parameters');
  const colors = chunks.get('CMAP');
  const palette = colors ? Array.from({ length: Math.floor(colors.length / 3) }, (_, i) => Array.from(colors.subarray(i * 3, i * 3 + 3))) : egaPalette;
  const rowBytes = kind === 'ILBM' ? Math.ceil(width / 16) * 2 : (width + 1) & ~1;
  const storedPlanes = kind === 'ILBM' ? planes + (mask === 1 ? 1 : 0) : 1;
  const expected = rowBytes * height * storedPlanes;
  const raw = header[10] ? unpackRle(body, expected) : body;
  if (raw.length !== expected) throw new Error('Image pixel length mismatch');
  let result;
  if (kind === 'ILBM') {
    result = planarPixels(raw, width, height, storedPlanes, rowBytes, palette, 'rows', false, planes);
    for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
      if (mask === 1 && !((raw[(y * storedPlanes + planes) * rowBytes + (x >> 3)] >> (7 - x % 8)) & 1)) result.rgba[(y * width + x) * 4 + 3] = 0;
    }
  } else {
    const rgba = new Uint8ClampedArray(width * height * 4);
    for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
      const i = raw[y * rowBytes + x], p = (y * width + x) * 4;
      rgba.set(palette[i] || [0,0,0], p); rgba[p + 3] = 255;
    }
    result = { width, height, rgba };
  }
  if (mask === 2) {
    const transparent = h.getUint16(12);
    for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
      let index = kind === 'PBM ' ? raw[y * rowBytes + x] : 0;
      if (kind === 'ILBM') for (let plane = 0; plane < planes; plane++) index |= ((raw[(y * storedPlanes + plane) * rowBytes + (x >> 3)] >> (7 - x % 8)) & 1) << plane;
      if (index === transparent) result.rgba[(y * width + x) * 4 + 3] = 0;
    }
  }
  return { ...result, palette, kind };
}

export function readMat(data, palette = egaPalette, monochrome = false, opaque = false) {
  requireBytes(data, 0, 2);
  const dv = view(data), count = dv.getUint16(0), images = [];
  let p = 2;
  if (count > 2048) throw new Error('Too many MAT images');
  for (let i = 0; i < count; i++) {
    requireBytes(data, p, 6);
    const width = dv.getUint16(p), height = dv.getUint16(p + 2), size = dv.getUint16(p + 4); p += 6;
    if (!width || !height || width * height > 1_000_000) throw new Error('Invalid MAT dimensions');
    const planes = monochrome ? 1 : 5;
    const rowBytes = Math.ceil(width / 8), expected = rowBytes * height * planes;
    const length = size || expected; requireBytes(data, p, length);
    const raw = size ? unpackRle(data.subarray(p, p + length), expected) : data.subarray(p, p + length); p += length;
    images.push(planarPixels(raw, width, height, planes, rowBytes, monochrome ? [[0,0,0],[255,255,255]] : palette, 'planes', !monochrome && !opaque, monochrome ? 1 : 4));
  }
  if (p !== data.length) throw new Error('MAT layout has unexplained trailing data');
  return images;
}

export function readVoc(data) {
  requireBytes(data, 0, 26);
  const dv = view(data);
  if (ascii(data, 0, 19) !== 'Creative Voice File' || data[19] !== 26) throw new Error('Invalid VOC signature');
  const version = dv.getUint16(22, true);
  if (dv.getUint16(24, true) !== ((~version + 0x1234) & 65535)) throw new Error('Invalid VOC checksum');
  let p = dv.getUint16(20, true), rate = 0, channels = 1, bits = 8, codec = 0;
  const parts = [];
  while (p < data.length) {
    const type = data[p++]; if (!type) break;
    requireBytes(data, p, 3); const size = data[p] | data[p + 1] << 8 | data[p + 2] << 16; p += 3;
    requireBytes(data, p, size); const b = data.subarray(p, p + size); p += size;
    let samples;
    if (type === 1) { requireBytes(b, 0, 2); rate = 1e6 / (256 - b[0]); codec = b[1]; samples = b.subarray(2); }
    else if (type === 2) samples = b;
    else if (type === 9) { requireBytes(b, 0, 12); const v = view(b); rate = v.getUint32(0, true); bits = b[4]; channels = b[5]; codec = v.getUint16(6, true); samples = b.subarray(12); }
    else if ([3,6,7,8].includes(type)) throw new Error('VOC silence, loops, or extended blocks require additional decoding');
    if (samples) {
      if (!((codec === 0 && bits === 8) || (codec === 4 && bits === 16))) throw new Error('Unsupported VOC codec ' + codec);
      if (!rate || channels < 1 || samples.length % (channels * bits / 8)) throw new Error('Invalid VOC audio parameters');
      const decoded = new Float32Array(samples.length / (bits / 8)), v = view(samples);
      for (let i = 0; i < decoded.length; i++) decoded[i] = bits === 8 ? (samples[i] - 128) / 128 : v.getInt16(i * 2, true) / 32768;
      if (parts.length && (parts[0].rate !== rate || parts[0].channels !== channels)) throw new Error('VOC format changes between blocks');
      parts.push({ decoded, rate, channels });
    }
  }
  if (!parts.length) throw new Error('VOC contains no audio');
  const samples = new Float32Array(parts.reduce((sum, x) => sum + x.decoded.length, 0));
  let offset = 0; for (const part of parts) { samples.set(part.decoded, offset); offset += part.decoded.length; }
  return { samples, rate, channels };
}

export function wavFile({ samples, rate, channels }) {
  const out = new Uint8Array(44 + samples.length * 2), dv = view(out);
  const text = (p, s) => out.set(new TextEncoder().encode(s), p);
  text(0, 'RIFF'); dv.setUint32(4, out.length - 8, true); text(8, 'WAVE'); text(12, 'fmt ');
  dv.setUint32(16, 16, true); dv.setUint16(20, 1, true); dv.setUint16(22, channels, true);
  dv.setUint32(24, Math.round(rate), true); dv.setUint32(28, Math.round(rate) * channels * 2, true);
  dv.setUint16(32, channels * 2, true); dv.setUint16(34, 16, true); text(36, 'data'); dv.setUint32(40, samples.length * 2, true);
  samples.forEach((s, i) => dv.setInt16(44 + i * 2, Math.max(-32768, Math.min(32767, Math.round(s * 32767))), true));
  return out;
}
