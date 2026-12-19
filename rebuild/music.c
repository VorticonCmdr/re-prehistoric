#include "midi.h"
#include "sound.h"
#include "storage.h"

enum {
  ALL_NOTES_OFF = 123, FADE_STEP = 4, FADE_TICKS = 4, CHANNEL_VOLUME = 7,
  START_DELAY = 10
};

extern void setVolume(unsigned channel, unsigned level);
extern void noteOff(unsigned channel);
extern void sendMidi(unsigned value, unsigned port);
extern void stopSequence(void);
extern void nosound(void);
extern void waitTicks(int ticks);
extern void free(void *data);
extern int audible, masterVolume;
extern unsigned midiPort, volumes[RHYTHM_VOICES];
extern unsigned char soundMode;
extern void *songs[AUDIO_SLOTS];

/* Mute the hardware channels without losing the saved per-channel volumes.
   Restore them when playback becomes audible again. */
static void setAudible(int enabled)
{
  register int voiceIndex, state;
  state = enabled;
  if (state != audible) {
    if (!state) {
      for (voiceIndex = 0; voiceIndex < RHYTHM_VOICES; ++voiceIndex) {
        setVolume(voiceIndex, 0);
        noteOff(voiceIndex);
      }
    } else {
      for (voiceIndex = 0; voiceIndex < RHYTHM_VOICES; ++voiceIndex)
        setVolume(voiceIndex, volumes[voiceIndex]);
    }
  }
  audible = state;
}

void silenceMidi(void)
{
  register unsigned voiceIndex;
  for (voiceIndex = 0; voiceIndex < MIDI_CHANNELS; ++voiceIndex) {
    sendMidi(MIDI_CONTROL + voiceIndex, midiPort);
    sendMidi(ALL_NOTES_OFF, midiPort);
    sendMidi(0, midiPort);
  }
}

void stopMusic(void)
{
  if (soundMode != 'N') {
    if (soundMode == 'A' || soundMode == 'S')
      setAudible(0);
    stopSequence();
    if (soundMode == 'A' || soundMode == 'S')
      setAudible(1);
    if (soundMode == 'R')
      silenceMidi();
    if (soundMode == 'I')
      nosound();
  }
}

void fadeMusic(void)
{
  register int fadeLevel, saved;
  saved = masterVolume;
  if (soundMode != 'N') {
    if (soundMode != 'N' && soundMode != 'I') {
      for (fadeLevel = saved; fadeLevel >= FADE_STEP; fadeLevel -= FADE_STEP) {
        masterVolume = fadeLevel;
        waitTicks(FADE_TICKS);
      }
    }
    stopMusic();
  }
  masterVolume = saved;
}

void midiProgram(unsigned channel, unsigned program)
{
  sendMidi(MIDI_PROGRAM + channel, midiPort);
  sendMidi(program, midiPort);
  sendMidi(MIDI_CONTROL + channel, midiPort);
  sendMidi(CHANNEL_VOLUME, midiPort);
  sendMidi(MIDI_MAX, midiPort);
}

void freeSong(register unsigned index)
{
  if (songs[index])
    free(songs[index]);
  songs[index] = 0;
}

extern unsigned char playing, midiNotes[MIDI_CHANNELS], midiChannels[MIDI_CHANNELS], midiReady;
extern void setRhythm(int enabled);
extern int startSequence(void *song);

/* Channels 6 through 10 share the percussion channel on the MT-32. */
#define CHANNELS(fifth, sixth) \
  midiChannels[0] = 1; midiChannels[1] = 2; midiChannels[2] = 3; \
  midiChannels[3] = 4; midiChannels[4] = fifth; midiChannels[5] = sixth

void playSong(unsigned index, unsigned arrangement)
{
  register int voiceIndex;
  register unsigned midiIndex;
  if (soundMode == 'A' || soundMode == 'S' ||
      soundMode == 'R' || soundMode == 'I') {
    if (!songs[index])
      return;
    if (playing)
      fadeMusic();
    waitTicks(START_DELAY);
    for (voiceIndex = 0; voiceIndex < RHYTHM_VOICES; ++voiceIndex)
      volumes[voiceIndex] = 0;
    if (soundMode == 'S' || soundMode == 'A')
      setRhythm(1);
    if (soundMode == 'R') {
      for (midiIndex = 0; midiIndex < MIDI_CHANNELS; ++midiIndex)
        midiNotes[midiIndex] = NOTE_IDLE;
      midiChannels[6] = midiChannels[7] = midiChannels[8] =
        midiChannels[9] = midiChannels[10] = MIDI_DRUMS;
      midiChannels[11] = midiChannels[12] = midiChannels[13] =
        midiChannels[14] = midiChannels[15] = MIDI_DRUMS;
      midiReady = 1;
      /* Each arrangement lists the channel and patch numbers sent to the MT-32. */
      switch (arrangement) {
        case SONG_GAME_OVER:
          CHANNELS(5, 5);
          midiProgram(1, 14);
          midiProgram(2, 34);
          midiProgram(3, 32);
          midiProgram(4, 56);
          midiProgram(5, 77);
          break;
        case SONG_TALLY:
          CHANNELS(5, 6);
          midiProgram(1, 69);
          midiProgram(2, 26);
          midiProgram(3, 44);
          midiProgram(4, 30);
          midiProgram(5, 24);
          midiProgram(6, 63);
          break;
        case SONG_STAGE_ONE:
          CHANNELS(5, 6);
          midiProgram(1, 28);
          midiProgram(2, 98);
          midiProgram(3, 44);
          midiProgram(4, 30);
          midiProgram(5, 117);
          midiProgram(6, 37);
          break;
        case SONG_STAGE_FIVE:
          CHANNELS(5, 6);
          midiProgram(1, 66);
          midiProgram(2, 92);
          midiProgram(3, 39);
          midiProgram(4, 30);
          midiProgram(5, 104);
          midiProgram(6, 43);
          break;
        case SONG_BOSS:
          CHANNELS(4, 4);
          midiProgram(1, 30);
          midiProgram(2, 0);
          midiProgram(3, 122);
          midiProgram(4, 95);
          break;
        case SONG_STAGE_THREE:
          CHANNELS(5, 2);
          midiProgram(1, 30);
          midiProgram(2, 78);
          midiProgram(3, 15);
          midiProgram(4, 39);
          midiProgram(5, 87);
          break;
        case SONG_INTRO:
          CHANNELS(5, 6);
          midiProgram(1, 63);
          midiProgram(2, 98);
          midiProgram(3, 44);
          midiProgram(4, 7);
          midiProgram(5, 43);
          midiProgram(6, 113);
          break;
        case SONG_VICTORY:
          CHANNELS(5, 6);
          midiProgram(1, 8);
          midiProgram(2, 98);
          midiProgram(3, 44);
          midiProgram(4, 30);
          midiProgram(5, 43);
          midiProgram(6, 25);
          break;
        case SONG_STAGE_SEVEN:
          CHANNELS(5, 6);
          midiProgram(1, 30);
          midiProgram(2, 97);
          midiProgram(3, 43);
          midiProgram(4, 68);
          midiProgram(5, 98);
          midiProgram(6, 51);
          break;
        default: goto beginSequence;
      }
      midiProgram(MIDI_DRUMS, 0);
    }
beginSequence:
    startSequence(songs[index]);
  }
  waitTicks(FADE_TICKS);
}
