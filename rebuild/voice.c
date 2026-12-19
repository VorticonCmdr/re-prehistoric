#include "storage.h"

enum {
  PARAGRAPH_MASK = 15, PARAGRAPH_SHIFT = 4, VOC_OFFSET_HIGH = 21, VOC_OFFSET_LOW = 20
};

/* CT-VOICE.DRV is loaded at the first paragraph boundary in driverImage. */
typedef unsigned word;
typedef unsigned char byte;
extern byte *driverImage, *voices[AUDIO_SLOTS];
extern word driverSegment, voiceStatus;
extern void driverPort(word, word, word);
extern void driverIrq(word, word, word);
extern byte driverInit(word, word);
extern void driverSpeaker(word, word, word);
extern void driverStatus(word, word, word, word);
extern void driverPlay(word, word, word, word);
extern void driverStop(word, word);
extern void driverExit(word, word);
extern void pollEvents(void);

#define SEG(pointer) ((word)((unsigned long)(pointer) >> 16))
#define OFF(pointer) ((word)(pointer))

static void locateDriver(void)
{
  register word offset, segment;
  segment = SEG(driverImage);
  offset = OFF(driverImage);
  offset += PARAGRAPH_MASK;
  offset = offset >> PARAGRAPH_SHIFT;
  segment += offset;
  offset = 0;
  driverSegment = segment;
}

void setVoicePort(word port)
{
  locateDriver();
  driverPort(driverSegment, 0, port);
}

void setVoiceIrq(word irq)
{
  locateDriver();
  driverIrq(driverSegment, 0, irq);
}

word initVoice(void)
{
  byte result;
  word *status;
  locateDriver();
  result = driverInit(driverSegment, 0);
  if (!result) {
    status = &voiceStatus;
    driverStatus(driverSegment, 0, SEG(status), OFF(status));
  }
  return result;
}

void enableVoice(void)
{
  locateDriver();
  driverSpeaker(driverSegment, 0, 1);
}

void stopVoice(void)
{
  locateDriver();
  driverStop(driverSegment, 0);
}

void disableVoice(void)
{
  stopVoice();
  locateDriver();
  driverSpeaker(driverSegment, 0, 0);
}

/* Bytes 20 and 21 give the little-endian offset of the first sound block.
   Pass the block address to the driver after stopping the previous sample. */
static void playVoc(byte *file)
{
  register word start;
  start = file[VOC_OFFSET_HIGH];
  start <<= 8;
  start += file[VOC_OFFSET_LOW];
  file += start;
  stopVoice();
  locateDriver();
  driverPlay(driverSegment, 0, SEG(file), OFF(file));
}

void closeVoice(void)
{
  locateDriver();
  driverExit(driverSegment, 0);
}

void playVoice(word index)
{
  byte *file = voices[index];
  if (file)
    playVoc(file);
}

void waitVoice(void)
{
  while (voiceStatus)
    pollEvents();
}
