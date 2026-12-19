#include "midi.h"
#include "sound.h"

enum patchField {
  PATCH_KEY_SCALE = 0, PATCH_MULTIPLIER = 1, PATCH_FEEDBACK = 2, PATCH_ATTACK = 3,
  PATCH_SUSTAIN = 4, PATCH_ENVELOPE = 5, PATCH_DECAY = 6, PATCH_RELEASE = 7,
  PATCH_ATTENUATION = 8, PATCH_TREMOLO = 9, PATCH_VIBRATO = 10, PATCH_KEY_RATE = 11,
  PATCH_FM = 12, PATCH_WAVE = 13
};
enum {
  OPERATOR_COUNT = 18, NO_OPERATOR = 255
};
enum {
  MELODIC_VOICES = 9, DRUM_COUNT = 5, OPS_PER_VOICE = 2, LAST_REGISTER = 0xf5,
  OPL_TIMER_CONTROL = 4, TIMER_INIT = 6, TOM_CHANNEL = 8, SNARE_CHANNEL = 7,
  TOM_NOTE = 24, SNARE_NOTE = 31, WAVE_ENABLE = 0x20, OPL_WAVE = 0xe0, OPL_TEST = 1,
  MAX_BEND_RANGE = 12, WAVE_OFFSET = 52, OPERATOR_BYTES = 26, LAST_DRUM = 10,
  KEY_ON = 0x20, KEY_OFF_MASK = 0xdf, OPL_FREQ_HIGH = 0xb0, PATCH_FIELDS = 14,
  OP_BASS_MOD = 12, OP_BASS_CARRIER = 15, OP_SNARE = 16, OP_TOM = 14, OP_CYMBAL = 17,
  OP_HIHAT = 13, PARAM_WORDS = 13, PARAM_STRIDE = 2, WAVE_MASK = 3, PARAM_TREMOLO = 14,
  PARAM_VIBRATO = 15, PARAM_SPLIT = 16, PARAM_RHYTHM = 17, ATTENUATION_MASK = 63,
  VOLUME_ROUND = 64, VOLUME_SHIFT = 7, KEY_SCALE_SHIFT = 6, OPL_LEVEL = 0x40,
  OPL_SPLIT = 8, SPLIT_BIT = 64, OPL_FEEDBACK = 0xc0, NIBBLE_MASK = 15,
  OPL_ATTACK_DECAY = 0x60, OPL_SUSTAIN_RELEASE = 0x80, TREMOLO_BIT = 128,
  VIBRATO_BIT = 64, ENVELOPE_BIT = 32, KEY_RATE_BIT = 16, OPL_MODULATION = 0x20,
  DEEP_TREMOLO = 128, DEEP_VIBRATO = 64, RHYTHM_BIT = 32, OPL_RHYTHM = 0xbd,
  MASK_TIMERS = 0x60, RESET_TIMERS = 0x80, OPL_TIMER_ONE = 2, TIMER_PRELOAD = 0xff,
  START_TIMER_ONE = 0x21, PROBE_READS = 200, OPL_STATUS_MASK = 0xe0,
  TIMER_ONE_EXPIRED = 0xc0
};
enum {
  SNARE_INTERVAL = 7
};

/* YM3812 has nine melodic voices, or six voices and five drums. */
typedef unsigned word;
typedef unsigned char byte;
extern word oplPort, bend[MELODIC_VOICES], voiceCount, bendRange, waveEnable;
extern char note[MELODIC_VOICES], keyOn[MELODIC_VOICES], level[RHYTHM_VOICES],
    highFreq[MELODIC_VOICES];
extern char deepTremolo, deepVibrato, keySplit, rhythm, drums;
extern char drumBits[DRUM_COUNT], operatorOffset[OPERATOR_COUNT];
extern byte melodicOps[MELODIC_VOICES][OPS_PER_VOICE], rhythmOps[RHYTHM_VOICES][OPS_PER_VOICE];
extern void writeOpl(int reg, int value);
extern int detectOpl(void);
extern void updatePitch(word channel);
extern void resetInstruments(void);
extern void updateRhythm(void);
extern void updateSplit(void);
extern void updateLevel(word op);
extern void applyOperator(word op, byte *instrument, word waveform);
void resetOpl(void);
void setRhythm(register int enabled);
void setDepth(int tremolo, int vibrato, int split);
void setBendRange(register word range);
void enableWaveforms(int enabled);

int initOpl(word port)
{
  register int present;
  oplPort = port;
  present = detectOpl();
  resetOpl();
  return present;
}

void resetOpl(void)
{
  register int index;
  for (index = 1; index <= LAST_REGISTER; ++index)
    writeOpl(index, 0);
  writeOpl(OPL_TIMER_CONTROL, TIMER_INIT);
  for (index = 0; index < MELODIC_VOICES; ++index) {
    bend[index] = WHEEL_CENTER;
    keyOn[index] = 0;
    note[index] = 0;
  }
  for (index = 0; index < RHYTHM_VOICES; ++index)
    level[index] = MIDI_MAX;
  setRhythm(0);
  setDepth(0, 0, 0);
  setBendRange(1);
  enableWaveforms(1);
}

void setRhythm(register int enabled)
{
  if (enabled) {
    note[TOM_CHANNEL] = TOM_NOTE;
    bend[TOM_CHANNEL] = WHEEL_CENTER;
    updatePitch(TOM_CHANNEL);
    note[SNARE_CHANNEL] = SNARE_NOTE;
    bend[SNARE_CHANNEL] = WHEEL_CENTER;
    updatePitch(SNARE_CHANNEL);
  }
  rhythm = enabled;
  voiceCount = enabled ? RHYTHM_VOICES : MELODIC_VOICES;
  drums = 0;
  resetInstruments();
  updateRhythm();
}

void enableWaveforms(int enabled)
{
  register int operatorIndex;
  waveEnable = enabled ? WAVE_ENABLE : 0;
  for (operatorIndex = 0; operatorIndex < OPERATOR_COUNT; ++operatorIndex)
    writeOpl(OPL_WAVE + operatorOffset[operatorIndex], 0);
  writeOpl(OPL_TEST, waveEnable);
}

void setBendRange(register word range)
{
  if (range > MAX_BEND_RANGE)
    range = MAX_BEND_RANGE;
  if (range < 1)
    range = 1;
  bendRange = range;
}

void setDepth(int tremolo, int vibrato, int split)
{
  deepTremolo = tremolo;
  deepVibrato = vibrato;
  keySplit = split;
  updateRhythm();
  updateSplit();
}

void instrument(register word channel, byte *data)
{
  register word wave1;
  word wave2;
  byte *second;
  word *waves;
  byte *ops;
  if (channel < voiceCount) {
    waves = (word *)(data + WAVE_OFFSET);
    wave1 = *waves++;
    wave2 = *waves;
    second = data + OPERATOR_BYTES;
    if (rhythm)
      ops = rhythmOps[channel];
    else
      ops = melodicOps[channel];
    applyOperator(ops[0], data, wave1);
    if (ops[1] != NO_OPERATOR)
      applyOperator(ops[1], second, wave2);
  }
}

void setVolume(register word channel, register word volume)
{
  byte *ops;
  if (channel < voiceCount) {
    if (volume > MIDI_MAX)
      volume = MIDI_MAX;
    level[channel] = volume;
    if (rhythm)
      ops = rhythmOps[channel];
    else
      ops = melodicOps[channel];
    updateLevel(ops[0]);
    if (ops[1] != NO_OPERATOR)
      updateLevel(ops[1]);
  }
}

void setBend(register word channel, register word value)
{
  if ((!rhythm && channel < MELODIC_VOICES) || channel <= FIRST_DRUM) {
    if (value > WHEEL_MAX)
      value = WHEEL_MAX;
    bend[channel] = value;
    updatePitch(channel);
  }
}

void noteOn(register word channel, register int pitch)
{
  pitch -= SEMITONES;
  if (pitch < 0)
    pitch = 0;
  if ((!rhythm && channel < MELODIC_VOICES) || channel < FIRST_DRUM) {
    note[channel] = pitch;
    keyOn[channel] = KEY_ON;
    updatePitch(channel);
  } else if (rhythm && channel <= LAST_DRUM) {
    if (channel == FIRST_DRUM) {
      note[FIRST_DRUM] = pitch;
      updatePitch(channel);
    } else if (channel == TOM_CHANNEL && note[TOM_CHANNEL] != pitch) {
      note[TOM_CHANNEL] = pitch;
      note[SNARE_CHANNEL] = pitch + SNARE_INTERVAL;
      updatePitch(TOM_CHANNEL);
      updatePitch(SNARE_CHANNEL);
    }
    drums |= drumBits[channel - FIRST_DRUM];
    updateRhythm();
  }
}

void noteOff(register word channel)
{
  if ((!rhythm && channel < MELODIC_VOICES) || channel < FIRST_DRUM) {
    keyOn[channel] = 0;
    highFreq[channel] &= KEY_OFF_MASK;
    writeOpl(OPL_FREQ_HIGH + channel, highFreq[channel]);
  } else if (rhythm && channel <= LAST_DRUM) {
    drums &= ~drumBits[channel - FIRST_DRUM];
    updateRhythm();
  }
}

/* Each unpacked patch holds thirteen parameters and a waveform. */
extern char patches[OPERATOR_COUNT][PATCH_FIELDS], isCarrier[], melodicChannel[], drumChannel[];
extern byte defaultMod[], defaultCarrier[], bassMod[], bassCarrier[];
extern byte snare[], tom[], cymbal[], hiHat[];
extern int writePitch(word, int, word, int);
extern int inportb(word);
void loadPatch(word op, byte *data, word wave);
void writeParameter(word op, word parameter);
void refreshOperator(word op);
void feedback(word op);
void attackDecay(word op);
void sustainRelease(word op);
void modulation(word op);
void waveform(word op);

void resetInstruments(void)
{
  register int op;
  for (op = 0; op < OPERATOR_COUNT; ++op)
    if (isCarrier[op])
      loadPatch(op, defaultCarrier, 0);
    else
      loadPatch(op, defaultMod, 0);
  if (rhythm) {
    loadPatch(OP_BASS_MOD, bassMod, 0);
    loadPatch(OP_BASS_CARRIER, bassCarrier, 0);
    loadPatch(OP_SNARE, snare, 0);
    loadPatch(OP_TOM, tom, 0);
    loadPatch(OP_CYMBAL, cymbal, 0);
    loadPatch(OP_HIHAT, hiHat, 0);
  }
}

void setParameter(word op, word parameter, byte value)
{
  patches[op][parameter] = value;
  writeParameter(op, parameter);
}

/* The caller passes word-sized parameters. Copy each low byte into the
   compact patch and mask the waveform to the two OPL selector bits. */
void applyOperator(word op, byte *instrument, word wave)
{
  register int paramIndex;
  char *patchByte;
  paramIndex = 0;
  patchByte = patches[op];
  for (; paramIndex < PARAM_WORDS; ++paramIndex) {
    *patchByte = *instrument;
    instrument += PARAM_STRIDE;
    ++patchByte;
  }
  *patchByte = wave &= WAVE_MASK;
  refreshOperator(op);
}

void loadPatch(word op, byte *data, word wave)
{
  register int paramIndex;
  word parameters[PATCH_FIELDS];
  for (paramIndex = 0; paramIndex < PARAM_WORDS; ++paramIndex) {
    parameters[paramIndex] = *data;
    ++data;
  }
  applyOperator(op, (byte *)parameters, wave);
}

/* Several fields share each OPL register. Rebuild the entire affected
   register after a single parameter changes. */
void writeParameter(register word op, word parameter)
{
  switch (parameter) {
    case PARAM_TREMOLO: case PARAM_VIBRATO: case PARAM_RHYTHM: updateRhythm(); break;
    case PARAM_SPLIT: updateSplit(); break;
    case PATCH_KEY_SCALE: case PATCH_ATTENUATION: updateLevel(op); break;
    case PATCH_FEEDBACK: case PATCH_FM: feedback(op); break;
    case PATCH_ATTACK: case PATCH_DECAY: attackDecay(op); break;
    case PATCH_SUSTAIN: case PATCH_RELEASE: sustainRelease(op); break;
    case PATCH_MULTIPLIER: case PATCH_ENVELOPE: case PATCH_TREMOLO: case PATCH_VIBRATO: case PATCH_KEY_RATE: modulation(op); break;
    case PATCH_WAVE: waveform(op); break;
  }
}

void refreshOperator(register word op)
{
  updateRhythm();
  updateSplit();
  updateLevel(op);
  feedback(op);
  attackDecay(op);
  sustainRelease(op);
  modulation(op);
  waveform(op);
}

void updateLevel(register word op)
{
  register word volume;
  word channel, percussion;
  if (rhythm) channel = drumChannel[op];
  else channel = melodicChannel[op];
  volume = ATTENUATION_MASK;
  volume -= patches[op][PATCH_ATTENUATION] & ATTENUATION_MASK;
  percussion = rhythm && channel > FIRST_DRUM;
  if (isCarrier[op] || !patches[op][PATCH_FM] || percussion)
    volume = (volume * level[channel] + VOLUME_ROUND) >> VOLUME_SHIFT;
  volume = ATTENUATION_MASK - volume;
  volume |= patches[op][PATCH_KEY_SCALE] << KEY_SCALE_SHIFT;
  writeOpl(operatorOffset[op] + OPL_LEVEL, volume);
}

void updateSplit(void)
{
  writeOpl(OPL_SPLIT, keySplit ? SPLIT_BIT : 0);
}

void feedback(register word op)
{
  register int value;
  if (!isCarrier[op]) {
    value = patches[op][PATCH_FEEDBACK] << 1;
    value |= patches[op][PATCH_FM] ? 0 : 1;
    writeOpl(melodicChannel[op] + OPL_FEEDBACK, value);
  }
}

void attackDecay(register word op)
{
  register int value;
  value = patches[op][PATCH_ATTACK];
  value <<= 4;
  value |= patches[op][PATCH_DECAY] & NIBBLE_MASK;
  writeOpl(operatorOffset[op] + OPL_ATTACK_DECAY, value);
}

void sustainRelease(register word op)
{
  register int value;
  value = patches[op][PATCH_SUSTAIN];
  value <<= 4;
  value |= patches[op][PATCH_RELEASE] & NIBBLE_MASK;
  writeOpl(operatorOffset[op] + OPL_SUSTAIN_RELEASE, value);
}

void modulation(register word op)
{
  register int value;
  value = patches[op][PATCH_TREMOLO] ? TREMOLO_BIT : 0;
  value += patches[op][PATCH_VIBRATO] ? VIBRATO_BIT : 0;
  value += patches[op][PATCH_ENVELOPE] ? ENVELOPE_BIT : 0;
  value += patches[op][PATCH_KEY_RATE] ? KEY_RATE_BIT : 0;
  value += patches[op][PATCH_MULTIPLIER] & NIBBLE_MASK;
  writeOpl(operatorOffset[op] + OPL_MODULATION, value);
}

void updateRhythm(void)
{
  register int value;
  value = deepTremolo ? DEEP_TREMOLO : 0;
  value |= deepVibrato ? DEEP_VIBRATO : 0;
  value |= rhythm ? RHYTHM_BIT : 0;
  value |= drums;
  writeOpl(OPL_RHYTHM, value);
}

void waveform(word op)
{
  register int value;
  if (waveEnable) {
    value = patches[op][PATCH_WAVE];
    value &= WAVE_MASK;
  } else value = 0;
  writeOpl(operatorOffset[op] + OPL_WAVE, value);
}

void updatePitch(register word channel)
{
  highFreq[channel] = writePitch(channel, note[channel], bend[channel], keyOn[channel]);
}

int detectOpl(void)
{
  register word delayRead, before;
  word after;
  writeOpl(OPL_TIMER_CONTROL, MASK_TIMERS);
  writeOpl(OPL_TIMER_CONTROL, RESET_TIMERS);
  before = inportb(oplPort);
  writeOpl(OPL_TIMER_ONE, TIMER_PRELOAD);
  writeOpl(OPL_TIMER_CONTROL, START_TIMER_ONE);
  for (delayRead = 0; delayRead < PROBE_READS; ++delayRead) inportb(oplPort);
  after = inportb(oplPort);
  writeOpl(OPL_TIMER_CONTROL, MASK_TIMERS);
  writeOpl(OPL_TIMER_CONTROL, RESET_TIMERS);
  return !(before & OPL_STATUS_MASK) && (after & OPL_STATUS_MASK) == TIMER_ONE_EXPIRED;
}
