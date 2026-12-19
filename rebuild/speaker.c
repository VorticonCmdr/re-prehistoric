#include "sound.h"

enum {
  OCTAVE_MASK = 7, FREQUENCY_SHIFT = 5
};

extern void sound(unsigned hz);
extern void nosound(void);
extern unsigned noteFrequencies[SEMITONES];
extern unsigned char soundEnabled;

/* Reuse one octave of frequencies. Each octave doubles the base frequency
   before the final divide by 32. */
void playSpeakerNote(unsigned channel, unsigned note)
{
  register unsigned octave, hz;
  unsigned semitone;
  (void)channel;
  octave = note / SEMITONES;
  octave &= OCTAVE_MASK;
  semitone = note % SEMITONES;
  hz = noteFrequencies[semitone];
  while (octave) {
    hz <<= 1;
    --octave;
  }
  hz >>= FREQUENCY_SHIFT;
  if (soundEnabled)
    sound(hz);
  else
    nosound();
}

void stopSpeaker(unsigned channel)
{
  (void)channel;
  nosound();
}
