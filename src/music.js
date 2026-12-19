// MDI event parsing and a lightweight Web Audio FM preview.
// This is not cycle-accurate OPL emulation; rhythm instruments are approximated.
export function readMidi(data) {
  const dv = new DataView(data.buffer, data.byteOffset, data.byteLength);
  const str = (p, n) => String.fromCharCode(...data.subarray(p, p + n));
  const need = (p, n) => { if (p + n > data.length) throw new Error('Truncated MIDI'); };
  need(0, 14);
  if (str(0, 4) !== 'MThd' || dv.getUint16(8) !== 0 || dv.getUint16(10) !== 1) throw new Error('Expected Type-0 MIDI');
  const division = dv.getUint16(12);
  if (!division || division & 0x8000) throw new Error('Unsupported MIDI time division');
  let p = 8 + dv.getUint32(4);
  need(p, 8); if (str(p, 4) !== 'MTrk') throw new Error('Missing MIDI track');
  const end = p + 8 + dv.getUint32(p + 4); need(p, end - p); p += 8;
  let tempo = 500000, seconds = 0, running = 0;
  const events = [];
  const byte = () => { if (p >= end) throw new Error('Truncated MIDI event'); return data[p++]; };
  const variable = () => {
    let value = 0;
    for (let i = 0; i < 4; i++) { const b = byte(); value = value * 128 + (b & 127); if (!(b & 128)) return value; }
    throw new Error('Invalid MIDI variable-length value');
  };
  while (p < end) {
    seconds += variable() * tempo / division / 1e6;
    let status = byte();
    if (status < 128) { if (!running) throw new Error('Invalid MIDI running status'); p--; status = running; }
    if (status === 255) {
      const type = byte(), length = variable();
      if (p + length > end) throw new Error('Truncated MIDI meta event');
      const payload = data.slice(p, p + length); p += length;
      if (type === 81) { if (length !== 3) throw new Error('Invalid MIDI tempo'); tempo = payload[0] * 65536 + payload[1] * 256 + payload[2]; }
      if (type === 127) events.push({ time: seconds, type: 'patch', payload });
      if (type === 47) break;
      continue;
    }
    if (status === 240 || status === 247) { const n = variable(); if (p + n > end) throw new Error('Truncated MIDI SysEx'); p += n; running = 0; continue; }
    if (status >= 240) throw new Error('Unsupported MIDI event');
    running = status;
    const type = status >> 4, channel = status & 15, a = byte(), b = [12,13].includes(type) ? 0 : byte();
    if (a > 127 || b > 127) throw new Error('Invalid MIDI event data');
    events.push({ time: seconds, type, channel, a, b });
  }
  return { events, duration: seconds, division };
}

export class MusicPlayer {
  context = null;
  nodes = [];
  timer = null;
  session = 0;
  setVolume(value) {
    if (this.nodes[0] && this.context) this.nodes[0].gain.setTargetAtTime(value * 0.16, this.context.currentTime, 0.02);
  }
  async play(midi, buzzer, volume, onEnd) {
    this.stop();
    this.context ||= new AudioContext();
    // The viewer may already have switched tracks while audio was resuming.
    const session = this.session;
    await this.context.resume();
    if (session !== this.session) return;
    const ctx = this.context, start = ctx.currentTime + 0.08;
    const master = ctx.createGain(); master.gain.value = volume * 0.16; master.connect(ctx.destination);
    this.nodes.push(master);
    const active = Array(16).fill(null), patches = Array(16).fill(null), levels = Array(16).fill(1), bends = Array(16).fill(0);
    let bendRange = 1;
    const endVoice = (channel, time) => {
      const v = active[channel]; if (!v) return;
      v.gain.gain.cancelScheduledValues(time);
      v.gain.gain.setTargetAtTime(0, time, 0.018);
      for (const osc of v.osc) osc.stop(time + 0.15);
      active[channel] = null;
    };
    const multipliers = [0.5,1,2,3,4,5,6,7,8,9,10,10,12,12,15,15];
    for (const e of midi.events) {
      const t = start + e.time;
      if (e.type === 'patch') {
        const d = e.payload;
        const base = d[0] === 0 ? 3 : 1;
        const manufacturer = d[0] === 0 ? d[1] * 256 + d[2] : d[0];
        if (manufacturer !== 63 || d.length < base + 2) continue;
        const opcode = d[base] * 256 + d[base + 1], params = d.subarray(base + 2);
        if (opcode === 1 && params.length === 29 && params[0] < 16) patches[params[0]] = params.subarray(1);
        if (opcode === 3) bendRange = params[0];
        continue;
      }
      const channel = e.channel;
      if (e.type === 13 || (e.type === 11 && e.a === 7)) {
        levels[channel] = (e.type === 13 ? e.a : e.b) / 127;
        if (active[channel]) active[channel].gain.gain.setValueAtTime(levels[channel], t);
      } else if (e.type === 14) {
        bends[channel] = ((e.b * 128 + e.a) - 8192) / 8192 * bendRange * 100;
        if (active[channel]) for (const osc of active[channel].osc) osc.detune.setValueAtTime(bends[channel], t);
      } else if (e.type === 8 || (e.type === 9 && e.b === 0)) {
        if (!e.a || active[channel]?.note === e.a) endVoice(channel, t);
      } else if (e.type === 9) {
        endVoice(channel, t);
        levels[channel] = e.b / 127;
        const patch = patches[channel], frequency = 440 * 2 ** ((e.a - 69) / 12);
        const carrier = ctx.createOscillator(), gain = ctx.createGain();
        carrier.type = buzzer ? 'square' : 'sine';
        carrier.frequency.value = frequency * (buzzer ? 1 : multipliers[(patch?.[14] ?? 1) & 15]);
        carrier.detune.value = bends[channel]; carrier.connect(gain); gain.connect(master);
        gain.gain.setValueAtTime(0, t); gain.gain.linearRampToValueAtTime(levels[channel], t + 0.006);
        const osc = [carrier]; this.nodes.push(carrier, gain);
        if (!buzzer) {
          const modulator = ctx.createOscillator(), depth = ctx.createGain();
          modulator.frequency.value = frequency * multipliers[(patch?.[1] ?? 1) & 15];
          modulator.detune.value = bends[channel];
          depth.gain.value = frequency * 3 * 2 ** (-(patch?.[8] ?? 24) / 8);
          modulator.connect(depth); depth.connect(carrier.frequency); modulator.start(t);
          osc.push(modulator); this.nodes.push(modulator, depth);
        }
        carrier.start(t); active[channel] = { osc, gain, note: e.a };
      }
    }
    for (let ch = 0; ch < 16; ch++) endVoice(ch, start + midi.duration);
    this.timer = setTimeout(() => { this.stop(); onEnd?.(); }, (midi.duration + 0.3) * 1000);
  }
  stop() {
    this.session++;
    clearTimeout(this.timer);
    for (const node of this.nodes) { try { node.stop?.(); } catch {} node.disconnect(); }
    this.nodes = [];
  }
}
