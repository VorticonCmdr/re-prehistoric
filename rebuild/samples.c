#include "input.h"
#define RATE_PERCENT 100
#define SPEAKER_CLEAR 0xfc

typedef unsigned word;
typedef unsigned char byte;
#include "sample.h"
extern void *sampleBank;
extern word sampleRate;
extern byte soundEnabled;
extern void outputSample(word segment, word offset, word size, word rate);
extern byte __inportb__(int port);
extern void __outportb__(int port, byte value);

/* Scale the software delay by the calibration result. The assembly loop
   decrements before testing, so force a minimum count of one. */
void playSample(word index, register word rate)
{
  register word segment;
  byte *data;
  byte port;
  word offset, size;
  unsigned long scaled;
  if (sampleBank) {
    scaled = rate;
    scaled *= sampleRate;
    scaled /= RATE_PERCENT;
    rate = scaled;
    if (!rate)
      rate = 1;
    if (soundEnabled) {
      data = samples[index].data;
      segment = (word)((unsigned long)data >> 16);
      offset = (word)data;
      size = samples[index].length;
      outputSample(segment, offset, size, rate);
      port = __inportb__(SYSTEM_PORT);
      port &= SPEAKER_CLEAR;
      __outportb__(SYSTEM_PORT, port);
    }
  }
}
