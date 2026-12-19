#include "midi.h"
#include "sound.h"

enum {
  META_END = 0x2f, META_TEMPO = 0x51, META_VENDOR = 0x7f, ADLIB_ID = 0x3f
};
#define DEFAULT_TEMPO 500000L
#define TRACK_FINISHED 0x7fffffffL
enum {
  TRACK_CAPACITY = 16, CHUNK_LENGTH = 4, CHUNK_HEADER = 8, TRACK_COUNT_FIELD = 10,
  DIVISION_FIELD = 12, DELTA_MORE = 0x80, DELTA_MASK = 0x7f, DELTA_BITS = 7,
  DEFAULT_DIVISION = 480, US_PER_MS = 1000, PIT_PER_MS = 1194, CHANNEL_MASK = 15,
  LAST_MELODY = 5, EVENT_MASK = 0xf0, EVENT_SHIFT = 4, EVENT_INDEX_MASK = 7,
  MIDI_DATA_BITS = 7, INSTRUMENT_WORDS = 28, ADLIB_PATCH = 1, ADLIB_RHYTHM = 2,
  ADLIB_BEND_RANGE = 3, TEMPO_BYTES = 3, TEMPO_PREFIX_BYTES = 2,
  ADLIB_HEADER_BYTES = 5, STATUS_BIT = 128
};
/* Bits 4..6 index the channel message length table. */
#define COMMAND_INDEX(status) (((status) >> EVENT_SHIFT) & EVENT_INDEX_MASK)
enum channelCommand {
  EVENT_OFF = COMMAND_INDEX(MIDI_OFF),
  EVENT_ON = COMMAND_INDEX(MIDI_ON),
  EVENT_POLY_PRESSURE = COMMAND_INDEX(MIDI_POLY_PRESSURE),
  EVENT_PRESSURE = COMMAND_INDEX(MIDI_PRESSURE),
  EVENT_BEND = COMMAND_INDEX(MIDI_BEND)
};

/* MDI uses big-endian MIDI chunk sizes and variable-length delta times. */
typedef unsigned char byte;
extern byte timerActive, playing, restartSong, *songBase;
extern byte *tracks[TRACK_CAPACITY], **currentTrack, statusBytes[TRACK_CAPACITY];
extern int trackCount, division;
extern long delays[TRACK_CAPACITY];
extern void installTimer(void);
extern void restoreTimer(void);
void parseSong(byte *song);
void runSequence(void);

void initSequence(void)
{
  if (!timerActive) {
    installTimer();
    timerActive = 1;
    playing = 0;
  }
}

int startSequence(byte *song)
{
  if (!timerActive)
    return 0;
  playing = 0;
  songBase = song;
  restartSong = 0;
  parseSong(song);
  runSequence();
  return 1;
}

void closeSequence(void)
{
  if (timerActive)
    restoreTimer();
  timerActive = 0;
}

static unsigned bigWord(byte *stream)
{
  register unsigned value;
  value = *stream++;
  value = (value << 8) + *stream++;
  return value;
}

static long bigLong(byte *stream)
{
  register int byteIndex;
  long value = 0;
  for (byteIndex = 0; byteIndex < sizeof(long); ++byteIndex)
    value = (value << 8) + *stream++;
  return value;
}

static void findTracks(int count, byte *stream)
{
  register int trackIndex, chunkCount;
  long length;
  byte **table;
  chunkCount = count;
  table = tracks;
  for (trackIndex = 0; trackIndex < chunkCount; ++trackIndex) {
    length = bigLong(stream + CHUNK_LENGTH);
    table[trackIndex] = stream + CHUNK_HEADER;
    stream += (unsigned)length + CHUNK_HEADER;
  }
}

/* MIDI quantities are big-endian groups of seven bits. The top bit requests
   another group. Advance only the selected track. */
long readDelta(void)
{
  long value;
  byte next;
  byte *stream;
  stream = *currentTrack;
  if ((value = *stream++) & DELTA_MORE) {
    value &= DELTA_MASK;
    do {
      value = (value << DELTA_BITS) + ((next = *stream) & DELTA_MASK);
      ++stream;
    } while (next & DELTA_MORE);
  }
  *currentTrack = stream;
  return value;
}

void parseSong(byte *song)
{
  register int trackIndex;
  long length;
  length = bigLong(song + CHUNK_LENGTH);
  trackCount = bigWord(song + TRACK_COUNT_FIELD);
  division = bigWord(song + DIVISION_FIELD);
  song += (unsigned)length + CHUNK_HEADER;
  findTracks(trackCount, song);
  for (trackIndex = 0; trackIndex < trackCount; ++trackIndex) {
    currentTrack = &tracks[trackIndex];
    delays[trackIndex] = readDelta();
    statusBytes[trackIndex] = **currentTrack;
  }
}

extern long sequenceTime;
extern int track;
extern byte *currentStatus, sequenceFinished;
extern void setTempo(unsigned ticks, long microseconds);
extern void setCountdown(unsigned ticks);
extern void setPitDivisor(unsigned divisor);
void resetTempo(void);

void runSequence(void)
{
  sequenceTime = 0;
  track = 0;
  currentTrack = tracks;
  currentStatus = statusBytes;
  sequenceFinished = 0;
  playing = 1;
  setTempo(DEFAULT_DIVISION, DEFAULT_TEMPO);
  setCountdown(1);
}

void stopSequence(void)
{
  playing = 0;
  resetTempo();
}

void resetTempo(void)
{
  setPitDivisor(0);
}

/* Convert microseconds per quarter note to timer clocks per tick. The
   original drops fractional milliseconds before multiplying by 1194. */
void setTempo(unsigned ticks, long microseconds)
{
  long divisor;
  if (!ticks)
    divisor = 0;
  else {
    microseconds /= US_PER_MS;
    divisor = microseconds * PIT_PER_MS / ticks;
  }
  setPitDivisor((unsigned)divisor);
}

/* Advance the track just played, then select the earliest pending event. */
static unsigned advanceTrack(void)
{
  register int trackIndex, next;
  long delta;
  if (*currentStatus != META_END) {
    delta = readDelta();
    delays[track] += delta;
  } else delays[track] = TRACK_FINISHED;
  next = 0;
  for (trackIndex = 1; trackIndex < trackCount; ++trackIndex)
    if (delays[trackIndex] < delays[next] && statusBytes[trackIndex] != META_END)
      next = trackIndex;
  if (statusBytes[next] == META_END) {
    restartSong = sequenceFinished = 1;
    return 0;
  }
  delta = delays[next] - sequenceTime;
  sequenceTime = delays[next];
  currentTrack = &tracks[next];
  currentStatus = &statusBytes[next];
  track = next;
  return (unsigned)delta;
}

extern int audible, masterVolume;
extern unsigned midiPort, volumes[], eventBytes[];
extern byte midiNotes[], midiChannels[], midiReady, drumNotes[], soundMode;
extern void noteOff(unsigned), noteOn(unsigned, int), setVolume(unsigned, unsigned);
extern void setBend(unsigned, unsigned), setBendRange(unsigned);
extern void stopSpeaker(unsigned), playSpeakerNote(unsigned, unsigned);
extern void sendMidi(unsigned value, unsigned port);
extern void instrument(unsigned, void *);

void playNote(register int channel, int pitch, register int volume)
{
  if (!audible) volumes[channel] = volume;
  else {
    if ((soundMode != 'A' || channel != EFFECT_CHANNEL) && volume > masterVolume)
      volume = masterVolume;
    if (!volume) {
      noteOff(channel);
      volumes[channel] = volume;
    } else {
      if (volumes[channel] != volume) {
        setVolume(channel, volume);
        volumes[channel] = volume;
      }
      noteOn(channel, pitch);
    }
  }
}

static void midiOff(register unsigned channel)
{
  channel &= CHANNEL_MASK;
  sendMidi(MIDI_ON + midiChannels[channel], midiPort);
  sendMidi(midiNotes[channel], midiPort);
  sendMidi(0, midiPort);
  midiNotes[channel] = NOTE_IDLE;
}

static void midiOn(register unsigned channel, unsigned pitch, register unsigned volume)
{
  channel &= CHANNEL_MASK;
  if (midiNotes[channel] < NOTE_IDLE) midiOff(channel);
  if (midiReady && channel > LAST_MELODY) pitch = drumNotes[channel - FIRST_DRUM];
  midiNotes[channel] = pitch;
  if (volume > masterVolume) volume = masterVolume;
  if (!volume) midiOff(channel);
  else {
    sendMidi(MIDI_ON + midiChannels[channel], midiPort);
    sendMidi(pitch, midiPort);
    sendMidi(volume & MIDI_MAX, midiPort);
  }
}

static void channelEvent(unsigned status)
{
  register int channel, pitch;
  unsigned event;
  if ((event = status & EVENT_MASK) == MIDI_PROGRAM) {
    pitch = **currentTrack;
    ++*currentTrack;
    if (soundMode == 'R') {
      sendMidi(status, midiPort);
      sendMidi(pitch, midiPort);
    }
  } else {
    event = COMMAND_INDEX(status);
    channel = status;
    channel &= CHANNEL_MASK;
    if (soundMode == 'A' && channel == EFFECT_CHANNEL) channel = RHYTHM_VOICES;
    if (channel < RHYTHM_VOICES) {
      switch (event) {
        case EVENT_OFF:
          if (soundMode == 'A' || soundMode == 'S') noteOff(channel);
          if (!channel && soundMode == 'I') stopSpeaker(channel);
          if (soundMode == 'R') midiOff(channel);
          break;
        case EVENT_ON:
          pitch = **currentTrack;
          if (soundMode == 'A' || soundMode == 'S')
            playNote(channel, pitch, (*currentTrack)[1]);
          if (!channel && soundMode == 'I') playSpeakerNote(channel, pitch);
          if (soundMode == 'R') midiOn(channel, pitch, (*currentTrack)[1]);
          break;
        case EVENT_POLY_PRESSURE:
          if (soundMode != 'R' && soundMode != 'I' && audible)
            setVolume(channel, (*currentTrack)[1]);
          volumes[channel] = (*currentTrack)[1];
          break;
        case EVENT_PRESSURE:
          if (audible && soundMode != 'R' && soundMode != 'I')
            setVolume(channel, **currentTrack);
          volumes[channel] = **currentTrack;
          break;
        case EVENT_BEND:
          if (soundMode != 'R' && soundMode != 'I')
            setBend(channel, ((*currentTrack)[1] << MIDI_DATA_BITS) | **currentTrack);
          break;
      }
    }
    *currentTrack += eventBytes[event];
  }
}

static void adlibEvent(register unsigned type, byte *data)
{
  register int paramIndex;
  unsigned params[INSTRUMENT_WORDS];
  if (soundMode != 'R' && soundMode != 'I') {
    if (type == ADLIB_PATCH) {
      if (soundMode != 'A' || *data != EFFECT_CHANNEL) {
        for (paramIndex = 0; paramIndex < INSTRUMENT_WORDS; ++paramIndex)
          params[paramIndex] = data[paramIndex + 1];
        instrument(*data, params);
      }
    } else if (type == ADLIB_RHYTHM) {
      /* Rhythm mode is already configured by the player. */
    } else if (type == ADLIB_BEND_RANGE) setBendRange(*data);
  }
}

static void metaEvent(void)
{
  byte *data;
  long value;
  if (**currentTrack == META_END) {
    *currentStatus = META_END;
    --*currentTrack;
  } else if (**currentTrack == META_TEMPO) {
    *currentTrack += TEMPO_PREFIX_BYTES; /* Type and single-byte length. */
    value = **currentTrack;
    value = (value << 8) + (*currentTrack)[1];
    value = (value << 8) + (*currentTrack)[2];
    *currentTrack += TEMPO_BYTES;
    setTempo(division, value);
  } else if (**currentTrack == META_VENDOR) {
    ++*currentTrack;
    value = readDelta();
    data = *currentTrack;
    if (!data[0] && !data[1] && data[2] == ADLIB_ID)
      adlibEvent((data[3] << 8) | data[4], data + ADLIB_HEADER_BYTES);
    *currentTrack += (unsigned)value;
  } else {
    ++*currentTrack;
    *currentTrack += (unsigned)readDelta();
  }
}

static void skipSystem(unsigned status)
{
  long count;
  (void)status;
  count = readDelta();
  *currentTrack += (unsigned)count;
}

/* A data byte reuses the running status for this track. Dispatch
   simultaneous events in one interrupt and return the delay until the next
   event. At the end, reparse the song to loop. */
unsigned musicTick(void)
{
  register unsigned next;
  if (!playing) return 1;
  do {
    restartSong = 0;
    do {
      if (**currentTrack & STATUS_BIT) {
        *currentStatus = **currentTrack;
        ++*currentTrack;
      }
      if (*currentStatus == MIDI_ESCAPE || *currentStatus == MIDI_SYSEX)
        skipSystem(*currentStatus);
      else if (*currentStatus == MIDI_META)
        metaEvent();
      else
        channelEvent(*currentStatus);
      next = advanceTrack();
    } while (!next && !sequenceFinished);
    if (restartSong) {
      currentTrack = tracks;
      currentStatus = statusBytes;
      sequenceFinished = 0;
      playing = 1;
      sequenceTime = 0;
      track = 0;
      parseSong(songBase);
    }
  } while (restartSong);
  if (!next) return 1;
  return next;
}
