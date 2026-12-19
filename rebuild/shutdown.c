#include "storage.h"
#include "midi.h"

typedef unsigned char byte;
extern void *cursorSave, *cursorTandy, *cursorPacked, *pixelStorage, *backPage, *workPage;
extern void *extraPage, *shapeStorage, *savedBlockPointer,
    *dialogStorage, *sampleStorage, *identityColors, *pageColors;
extern void *driverImage, *sampleBank, *voices[AUDIO_SLOTS], *songs[AUDIO_SLOTS], *buffers[BUFFER_SLOTS];
extern byte soundMode, driverLoaded, planar, cga, tandy, packed;
extern unsigned midiPort, midiPresent, midiError, previousMode;
extern void free(void *pointer);
extern void farfree(void *pointer);
extern void stopMusic(void);
extern void resetOpl(void);
extern void closeSequence(void);
extern void stopVoice(void);
extern void closeVoice(void);
extern void silenceMidi(void);
extern byte __inportb__(int port);
extern void __outportb__(int port, byte value);
extern void restoreInterrupts(void);
extern void setVideoMode(unsigned mode);
extern void exit(int code);

/* Video memory belongs to the adapter. Only free conventional-memory page
   buffers for modes that allocated them. Restore DOS vectors before exit. */
void shutdownGame(void)
{
  register int slot;
  free(cursorSave);
  free(cursorTandy);
  free(cursorPacked);
  free(pixelStorage);
  if (!planar) {
    if (cga || tandy || packed)
      free(backPage);
    free(workPage);
    free(extraPage);
  }
  free(shapeStorage);
  farfree(savedBlockPointer);
  free(dialogStorage);
  free(sampleStorage);
  if (sampleBank)
    free(sampleBank);
  free(identityColors);
  free(pageColors);
  if (soundMode != 'N') {
    stopMusic();
    resetOpl();
    closeSequence();
  }
  if (driverLoaded)
    free(driverImage);
  if (soundMode == 'S') {
    stopVoice();
    closeVoice();
  }
  if (soundMode == 'R') {
    silenceMidi();
    if (midiPresent && !midiError) {
      while (__inportb__(midiPort + 1) & MPU_BUSY) {}
      __outportb__(midiPort + 1, MPU_RESET);
    }
  }
  for (slot = 0; slot < AUDIO_SLOTS; ++slot)
    if (songs[slot])
      free(songs[slot]);
  for (slot = 0; slot < AUDIO_SLOTS; ++slot)
    if (voices[slot])
      free(voices[slot]);
  for (slot = 0; slot < BUFFER_SLOTS; ++slot)
    if (buffers[slot])
      free(buffers[slot]);
  restoreInterrupts();
  setVideoMode(previousMode);
  exit(0);
}
