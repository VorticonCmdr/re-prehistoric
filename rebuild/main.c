#include "display.h"
#include "input.h"
#include "storage.h"
#include "midi.h"
#define BANK_ALLOC 64000U
#define LARGE_TAIL 32768UL
#define VGA_MIN_HEAP 0x4d648UL
#define PLANAR_HIGH_HEAP 0x40358UL
#define TANDY_HIGH_HEAP 0x58358UL
#define TANDY_MIN_HEAP 0x32e98UL
#define CGA_HIGH_HEAP 0x31390UL
#define CGA_MIN_HEAP 0x17400UL
#define VGA_POOL 140000UL
#define PLANAR_POOL 170000UL
#define TANDY_POOL 260000UL
#define CGA_POOL 130000UL
#define PLANE_PAGE_1 0xa2000000UL
#define PLANE_PAGE_2 0xa4000000UL
#define PLANE_PAGE_3 0xa6000000UL
#define PLANE_PAGE_4 0xa8000000UL
#define CURSOR_CONVERT_BYTES 120L
#define VGA_PAGE_SIZE 64000U
#define TANDY_PAGE_SIZE 32768U
#define CGA_PAGE_SIZE 16384
enum {
  PLANAR_CURSOR_SIZE = 120, MONO_CURSOR_SIZE = 72, VGA_SHAPE_BYTES = 8000,
  SHAPE_BYTES = 7000, CURSOR_BUFFER = 200, TANDY_CURSOR_BUFFER = 400,
  SAMPLE_TABLE_BYTES = 136, DIALOG_TABLE_BYTES = 60, PIXEL_TABLE_BYTES = 258,
  PIXEL_VALUES = 256, CACHE_SHARE_SHIFT = 3, SECTOR_SHIFT = 9
};
#define MIN_CACHE 2048
#define MAX_CACHE 20480

extern void *malloc(unsigned size);
extern void *buffers[BUFFER_SLOTS];

/* A far pointer wraps at the end of its segment. Allocate separate
   64000-byte banks so an entire sprite fits in one without crossing that
   boundary. */
void allocateBuffers(unsigned long remaining)
{
  register unsigned bankSlot, index;
  unsigned last, size;
  for (bankSlot = 0; bankSlot < BUFFER_SLOTS; ++bankSlot)
    buffers[bankSlot] = 0;
  index = 0;
  while (remaining) {
    if (remaining > BANK_LIMIT) {
      size = BANK_ALLOC;
      remaining -= BANK_LIMIT;
    } else {
      size = remaining;
      remaining = 0;
    }
    if (remaining >= LARGE_TAIL)
      last = index;
    buffers[index] = malloc(size);
    ++index;
  }
  /* The DOS code records this slot but never reads it back. */
  (void)last;
}

typedef unsigned char byte;
typedef unsigned word;

#include "page.h"
#include "cursors.h"
extern char configName[], jumboName[], charsetName[];
extern byte language, graphicsMode, soundMode, controlMode, sbIrq;
extern word sbPort, previousMode;
extern byte hercules, tandy, cga, vga, planar, packed, mouse, joystick;
extern byte mouseActive, joystickActive, highMemory, displayPage;
extern byte scanF1, scanF2, scanF3, scanF4, scanF5, scanF6, scanF7, scanF8, scanF9, scanF10;
extern byte spaceKey, upKey, rightKey, downKey, leftKey;
extern void *sampleBank, *sampleDataBase, *shapes;
extern byte *identityColors, *pageColors;
extern struct page page0, page1, page2, page3, page4, *activePage;
extern byte soundEnabled, musicEnabled;
extern int masterVolume;
extern word charsetIndex, resourceIndex, cursorX, cursorY, oldX, oldY;
extern void *cursorSave, *cursorTandy, *cursorPacked, *cursor;
extern void *samples, *sampleStorage, *dialogBoxes, *dialogStorage, *pixelStorage;
extern byte *pixels;
extern word pixelIndex;
extern void *block, *savedBlockPointer, *shapeStorage;
extern byte *backPage, *workPage, *extraPage;
extern word pageIndex, archiveIndex, ticks;
extern unsigned long cacheSize;
extern void *voices[AUDIO_SLOTS], *songs[AUDIO_SLOTS];

extern int open(char *name, int mode);
extern int read(int fd, void *dest, unsigned count);
extern int close(int fd);
extern word getVideoMode(void);
extern void setVideoMode(word mode);
extern void loadVoiceDriver(void);
extern void detectSystem(void);
extern void setup(void);
extern void initMouse(void);
extern void initJoystick(void);
extern void initSequence(void);
extern void silenceMidi(void);
extern void installInterrupts(void);
extern void restoreInterrupts(void);
extern unsigned long farcoreleft(void);
extern void exit(int code);

extern void initHercules(void);
extern void readPalette(void);
extern void convertTandy(void *src, void *dest, long length);
extern void convertPacked(void *src, void *dest, long length);
extern void loadStringPool(char *name, word index);
extern word loadCharset(word index, char *name, word flags);
extern void runGame(void);

#define PAGE(page, address, pageNumber) \
  screen = &(page); \
  screen->pixels = (byte *)(address); \
  screen->number = (pageNumber); \
  screen->ink = 1; \
  screen->paper = 0; \
  screen->transparent = 1

#define QUIT() { restoreInterrupts(); setVideoMode(previousMode); exit(0); }

void main(int argc, char **argv)
{
  register int fd;
  /* These non-overlapping uses occupy the same byte in the DOS frame. */
  union { byte needSetup, color, soundSlot; } init;
  byte value;
  byte *lowIdentity, *highIdentity, *lowPalette, *highPalette;
  byte largeCursor[PLANAR_CURSOR_SIZE] = PLANAR_CURSOR;
  byte smallCursor[MONO_CURSOR_SIZE] = MONO_CURSOR;
  struct page *screen;

  packed = 0;
  previousMode = getVideoMode();
  loadVoiceDriver();
  detectSystem();
  init.needSetup = 0;
  fd = open(configName, OPEN_BINARY_INPUT);
  if (fd == -1)
    init.needSetup = 1;
  else {
    read(fd, &language, 1);
    read(fd, &graphicsMode, 1);
    read(fd, &soundMode, 1);
    read(fd, &controlMode, 1);
    read(fd, &sbPort, sizeof(sbPort));
    read(fd, &sbIrq, 1);
    close(fd);
  }
  /* An argument beginning with R forces the configuration dialog. */
  if (argc > 1) {
    value = argv[1][0];
    if (value == 'R' || value == 'r')
      init.needSetup = 1;
  }
  planar = vga = cga = tandy = hercules = 0;
  joystick = mouse = 0;
  if (init.needSetup) {
    graphicsMode = soundMode = controlMode = language = 0;
    sbPort = sbIrq = 0;
  }
  setup();
  switch (graphicsMode) {
    case 'C': cga = 1; break;
    case 'E': planar = 1; break;
    case 'V': if (!packed) planar = vga = 1; break;
    case 'H': hercules = 1; break;
    case 'T': tandy = 1; break;
  }
  switch (controlMode) {
    case 'C': joystick = mouse = 0; break;
    case 'M':
      mouse = 1;
      joystick = 0;
      mouseActive = 1;
      initMouse();
      break;
    case 'J':
      joystick = 1;
      mouse = 0;
      initJoystick();
      joystickActive = 1;
      break;
  }
  if (soundMode != 'N')
    initSequence();
  if (soundMode == 'R')
    silenceMidi();

  scanF1 = SCAN_F1; scanF2 = SCAN_F2; scanF3 = SCAN_F3; scanF4 = SCAN_F4; scanF5 = SCAN_F5;
  scanF6 = SCAN_F6; scanF7 = SCAN_F7; scanF8 = SCAN_F8; scanF9 = SCAN_F9; scanF10 = SCAN_F10;
  spaceKey = SCAN_SPACE;
  upKey = SCAN_UP;
  rightKey = SCAN_RIGHT;
  downKey = SCAN_DOWN;
  leftKey = SCAN_LEFT;
  displayPage = 0;
  installInterrupts();

  highMemory = 0;
  if (packed) {
    if (farcoreleft() >= VGA_MIN_HEAP)
      goto configureDisplay;
    QUIT()
  }
  {
    packed = 0;
    if (planar && farcoreleft() >= PLANAR_HIGH_HEAP)
      goto markHighMemory;
    if (tandy) {
      setVideoMode(MODE_TANDY);
      if (farcoreleft() >= TANDY_HIGH_HEAP)
        goto markHighMemory;
      if (farcoreleft() >= TANDY_MIN_HEAP)
        goto configureDisplay;
    }
    if (farcoreleft() >= CGA_HIGH_HEAP) {
markHighMemory:
      highMemory = 1;
    } else if (farcoreleft() < CGA_MIN_HEAP)
      QUIT()
  }
configureDisplay:
  /* The release resets this flag even after the memory checks succeed. */
  highMemory = 0;
  if (packed) setVideoMode(MODE_VGA);
  if (planar) setVideoMode(MODE_PLANAR);
  if (tandy) setVideoMode(MODE_TANDY);
  if (hercules) initHercules();
  if (cga) setVideoMode(MODE_CGA);
  if (packed || vga)
    readPalette();

  sampleBank = sampleDataBase = 0;
  if (packed) {
    allocateBuffers(VGA_POOL);
    shapes = malloc(VGA_SHAPE_BYTES);
    sampleBank = sampleDataBase;
  }
  if (planar) {
    allocateBuffers(PLANAR_POOL);
    sampleBank = sampleDataBase;
    shapes = malloc(SHAPE_BYTES);
  }
  if (tandy) {
    allocateBuffers(TANDY_POOL);
    sampleBank = sampleDataBase;
    shapes = malloc(SHAPE_BYTES);
  }
  if (cga || hercules) {
    allocateBuffers(CGA_POOL);
    sampleBank = sampleDataBase;
    shapes = malloc(SHAPE_BYTES);
  }
  /* Keep an identity mapping and a second map that follows the image
     palette. Both use a low and high group of eight entries. */
  identityColors = malloc(PALETTE_SIZE);
  pageColors = malloc(PALETTE_SIZE);
  lowIdentity = identityColors;
  highIdentity = identityColors + HALF_PALETTE;
  lowPalette = pageColors;
  highPalette = pageColors + HALF_PALETTE;
  for (init.color = 0; init.color < HALF_PALETTE; ++init.color) {
    *lowIdentity++ = init.color;
    *lowPalette++ = init.color;
    *highIdentity++ = init.color + HALF_PALETTE;
    *highPalette++ = init.color + HALF_PALETTE;
  }
  for (init.color = 0; init.color < PALETTE_SIZE; ++init.color) {
    if (init.color < HALF_PALETTE) value = init.color;
    else value = init.color + HALF_PALETTE;
    screen = &page0; screen->colors[init.color] = value;
    screen = &page1; screen->colors[init.color] = value;
    screen = &page2; screen->colors[init.color] = value;
    screen = &page3; screen->colors[init.color] = value;
    screen = &page4; screen->colors[init.color] = value;
  }
  PAGE(page0, VGA_RAM, 0);
  PAGE(page1, PLANE_PAGE_1, 1);
  PAGE(page2, PLANE_PAGE_2, 2);
  PAGE(page3, PLANE_PAGE_3, 3);
  PAGE(page4, PLANE_PAGE_4, 4);

  soundEnabled = musicEnabled = 1;
  masterVolume = MIDI_MAX;
  charsetIndex = resourceIndex = 0;
  cursorSave = malloc(CURSOR_BUFFER);
  cursorTandy = malloc(TANDY_CURSOR_BUFFER);
  cursorPacked = malloc(CURSOR_BUFFER);
  if (planar) cursor = largeCursor;
  if (cga || hercules) cursor = smallCursor;
  if (tandy) cursor = cursorTandy;
  if (packed) cursor = cursorPacked;
  cursorX = oldX = MID_X;
  cursorY = oldY = MID_Y;
  /* The 16 by 12 pointer has two five-byte groups per row. Convert the
     planar colors and mask once for each packed blitter. */
  convertTandy(largeCursor, cursorTandy, CURSOR_CONVERT_BYTES);
  convertPacked(largeCursor, cursorPacked, CURSOR_CONVERT_BYTES);
  samples = malloc(SAMPLE_TABLE_BYTES);
  sampleStorage = samples;
  dialogBoxes = malloc(DIALOG_TABLE_BYTES);
  dialogStorage = dialogBoxes;
  /* Interleave the high and low nibbles, taking one bit from each in turn. */
  pixels = malloc(PIXEL_TABLE_BYTES);
  pixelStorage = pixels;
  for (pixelIndex = 0; pixelIndex < PIXEL_VALUES; ++pixelIndex) {
    pixels[pixelIndex] = ((pixelIndex >> 1) & 32) | (pixelIndex & 128) |
      ((pixelIndex >> 2) & 8) | ((pixelIndex >> 3) & 2) |
      ((pixelIndex << 3) & 64) | ((pixelIndex << 2) & 16) |
      ((pixelIndex << 1) & 4) | (pixelIndex & 1);
  }
  savedBlockPointer = block;
  shapeStorage = shapes;
  if (!planar) {
    if (cga || hercules) {
      pageColors[0] = CGA_COLOR_MASK;
      pageColors[1] = 0;
    }
    screen = &page0;
    if (hercules) screen->pixels = (byte *)MONO_RAM;
    if (cga || tandy) screen->pixels = (byte *)COLOR_RAM;
    if (packed) screen->pixels = (byte *)VGA_RAM;
    if (cga || hercules) { screen->colors[1] = 0; screen->colors[0] = 0; }
    screen = &page1;
    if (hercules) backPage = (byte *)COLOR_RAM;
    if (cga) backPage = malloc(CGA_PAGE_SIZE);
    if (tandy) backPage = malloc(TANDY_PAGE_SIZE);
    if (packed) backPage = malloc(VGA_PAGE_SIZE);
    screen->pixels = backPage;
    if (cga || hercules) { screen->colors[1] = 0; screen->colors[0] = 0; }
    screen = &page2;
    if (cga || hercules) workPage = malloc(CGA_PAGE_SIZE);
    if (tandy) workPage = malloc(TANDY_PAGE_SIZE);
    if (packed) workPage = malloc(VGA_PAGE_SIZE);
    screen->pixels = workPage;
    if (cga || hercules) { screen->colors[1] = 0; screen->colors[0] = 0; }
    screen = &page3;
    if (cga || hercules) extraPage = malloc(CGA_PAGE_SIZE);
    if (tandy) extraPage = malloc(TANDY_PAGE_SIZE);
    screen->pixels = extraPage;
    if (cga || hercules) { screen->colors[1] = 0; screen->colors[0] = 0; }
  }
  activePage = &page1;
  pageIndex = 0;
  cacheSize = farcoreleft();
  cacheSize >>= CACHE_SHARE_SHIFT;
  cacheSize >>= SECTOR_SHIFT;
  cacheSize <<= SECTOR_SHIFT;
  if (cacheSize < MIN_CACHE) cacheSize = MIN_CACHE;
  if (cacheSize > MAX_CACHE) cacheSize = MAX_CACHE;
  /* The fixed size overrides the preceding calculation in the EXE. */
  cacheSize = MIN_CACHE;
  archiveIndex = 0;
  loadStringPool(jumboName, 0);
  charsetIndex += loadCharset(charsetIndex, charsetName, 0);
  ticks = 0;
  for (init.soundSlot = 0; init.soundSlot < AUDIO_SLOTS; ++init.soundSlot)
    songs[init.soundSlot] = voices[init.soundSlot] = 0;
  runGame();
}
