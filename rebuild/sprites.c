#include "display.h"
#include "play.h"
#include "storage.h"

enum {
  HEALTH_ROWS = 9, ARENA_X_BYTE = 10, ARENA_TOP = 7, ARENA_WIDTH_BYTES = 30,
  ARENA_ROWS = 192
};
enum {
  MIRROR_SLOTS = 256, PLANAR_PAGE_MASK = 2, BAND_HEIGHT = 10, BAND_COUNT = 3,
  ALT_LIFT_LEFT = 13, ALT_LIFT_RIGHT = 15, LIFT_LEFT = 1, LIFT_RIGHT = 3,
  TILE_WIDTH = 16, LIFT_INDEX = LIFT_SPRITE - 1
};

/* Dirty rectangles use byte coordinates and five bytes per entry. */
#include "levels.h"

extern byte cga, hercules, dirtyRects[], mirrored[], mirrorIndex[];
extern word mirrorCount, queued, refreshBandY[], spriteActive[], spriteId[], spriteFlip[];
extern int spriteX[], spriteY[];
extern void initMirrorTables(void);
extern void flipPlanes(), flipPacked(), flipTandy();
extern void copyStrip(), stripCga(), stripMono(), stripTandy();
extern void flipPage(struct page *screen);
extern int crossesBank(word offset, word size);
extern byte *buffers[];

#include "shape.h"

void initSpriteTables(void)
{
  /* Keep the same set of callee-saved registers as the DOS routine. */
  register word slot, savedRegister;
  (void)sizeof(savedRegister);
  initMirrorTables();
  for (slot = 0; slot < MIRROR_SLOTS; ++slot) {
    mirrorIndex[slot] = 0;
    mirrored[slot] = 0;
  }
  for (slot = 0; slot < DIRTY_TABLE_BYTES; slot += RECT_SIZE)
    dirtyRects[slot] = 0;
  mirrorCount = 0;
  queued = 0;
}

/* A zero mask marks a free slot. Horizontal units are screen bytes. Each
   five-byte entry stores the page mask, X, Y, width and height. */

static void invalidate(word mask, word x, word y, word width, word height)
{
  register word rectOffset;
  rectOffset = 0;
  while (dirtyRects[rectOffset + PAGE_MASK]) rectOffset += RECT_SIZE;
  dirtyRects[rectOffset + PAGE_MASK] = mask;
  dirtyRects[rectOffset + LEFT_BYTE] = x;
  dirtyRects[rectOffset + TOP_ROW] = y;
  dirtyRects[rectOffset + ROW_BYTES] = width;
  dirtyRects[rectOffset + ROW_COUNT] = height;
}

/* Callers use eight-pixel groups. CGA and Tandy need two and four bytes
   respectively for the same horizontal span. */
#define REGION(x, y, width, rows) \
  if (planar || vga) { \
    invalidate(PLANAR_PAGE_MASK, x, y, width, rows); \
    invalidate(1, x, y, width, rows); \
  } \
  if (cga || hercules) invalidate(1, (x) * CGA_GROUP_BYTES, y, (width) * CGA_GROUP_BYTES, rows); \
  if (tandy) invalidate(1, (x) * TANDY_GROUP_BYTES, y, (width) * TANDY_GROUP_BYTES, rows)

void invalidateScreen(void)
{
  REGION(0, 0, PLANE_PITCH, SCREEN_ROWS);
}

void refreshHud(void)
{
  REGION(0, 0, PLANE_PITCH, BAND_HEIGHT);
}

void refreshLine(void)
{
  REGION(0, BAND_HEIGHT, PLANE_PITCH, HEALTH_ROWS);
}

void refreshArena(void)
{
  REGION(ARENA_X_BYTE, ARENA_TOP, ARENA_WIDTH_BYTES, ARENA_ROWS);
}

void refreshBands(void)
{
  register word band;
  word initialBand;
  initialBand = band = 0;
  for (; band < BAND_COUNT; ++band) {
    REGION(0, refreshBandY[band], PLANE_PITCH, BAND_HEIGHT);
  }
  (void)sizeof(initialBand);
}

#define ADDRESS(pointer) (word)((unsigned long)(pointer) >> 16), (word)(pointer)
#define MIRROR(name, factor, routine) \
  static void name(word index) \
  { \
    register word width, savedRegister; \
    byte *data; \
    byte rows; \
    (void)sizeof(savedRegister); \
    data = shapes[index].pixels; \
    width = shapes[index].stride; \
    factor; \
    rows = shapes[index].height; \
    routine(rows, width, ADDRESS(data)); \
  }

MIRROR(mirrorPlanar, width = (width << 2) + width, flipPlanes)
MIRROR(mirrorCga, width <<= 1, flipPacked)
MIRROR(mirrorTandy, width <<= 1, flipTandy)

#define STRIP(routine) \
  routine(ADDRESS(src + offset), ADDRESS(dest + offset), \
      width, dirtyRects[rectOffset + ROW_COUNT], bank)
#define ALIGN_WIDTH() \
  if (x & 1) { \
    offset += x - 1; \
    ++width; \
  } else offset += x; \
  if (width & 1) ++width

#define CGA_OFFSET() \
  bank = dirtyRects[rectOffset + TOP_ROW] & 1; \
  offset = (dirtyRects[rectOffset + TOP_ROW] >> 1) * CGA_PITCH; \
  if (bank) offset += BANK_BYTES; \
  ALIGN_WIDTH()

#define TANDY_STRIP() \
  if (tandy) { \
    bank = dirtyRects[rectOffset + TOP_ROW] & TANDY_BANK_MASK; \
    offset = bank; \
    offset <<= BANK_SHIFT; \
    offset += (dirtyRects[rectOffset + TOP_ROW] >> 2) * TANDY_PITCH; \
    ALIGN_WIDTH(); \
    STRIP(stripTandy); \
  }

/* Page 2 holds the clean background. On planar displays, shift mask 1 to 2
   on the first frame and restore the rectangle when its page returns. */
void eraseSprites(struct page *screen)
{
  register word offset, rectOffset;
  byte *src, *dest;
  word bank, width, x;
  src = page2.pixels;
  dest = screen->pixels;
  for (rectOffset = 0; rectOffset < DIRTY_TABLE_BYTES; rectOffset += RECT_SIZE) {
    if (dirtyRects[rectOffset + PAGE_MASK]) {
      width = dirtyRects[rectOffset + ROW_BYTES];
      x = dirtyRects[rectOffset + LEFT_BYTE];
      if (planar && dirtyRects[rectOffset + PAGE_MASK] == PLANAR_PAGE_MASK) {
        offset = dirtyRects[rectOffset + TOP_ROW] * PLANE_PITCH;
        offset += x;
        copyStrip(ADDRESS(src + offset), ADDRESS(dest + offset),
            width, dirtyRects[rectOffset + ROW_COUNT]);
        dirtyRects[rectOffset + PAGE_MASK] = 0;
      }
      if (cga || hercules) {
        CGA_OFFSET();
        STRIP(stripCga);
      }
      TANDY_STRIP();
      dirtyRects[rectOffset + PAGE_MASK] <<= 1;
    }
  }
}

/* Flip hardware pages where possible. On packed banked displays, copy only
   dirty strips from the back buffer and retire the previous frame. */
void presentFrame(struct page *screen)
{
  register word offset, rectOffset;
  byte *src, *dest;
  word bank, width, x;
  if (planar || vga)
    flipPage(screen);
  else {
    src = page1.pixels;
    dest = page0.pixels;
    for (rectOffset = 0; rectOffset < DIRTY_TABLE_BYTES; rectOffset += RECT_SIZE) {
      if (dirtyRects[rectOffset + PAGE_MASK]) {
        width = dirtyRects[rectOffset + ROW_BYTES];
        x = dirtyRects[rectOffset + LEFT_BYTE];
        if (cga || hercules) {
          CGA_OFFSET();
          if (cga) STRIP(stripCga);
          else STRIP(stripMono);
        }
        TANDY_STRIP();
        dirtyRects[rectOffset + PAGE_MASK] &= 1;
      }
    }
  }
}

static void markSprite(register int x, int y, word index)
{
  register int width;
  word height;
  height = shapes[index].height;
  width = shapes[index].stride;
  ++width;
  if (y > LAST_Y || x > LAST_X) return;
  if (x < 0) x = 0;
  if (y < 0) y = 0;
  if (y + height > SCREEN_ROWS) height = SCREEN_ROWS - y;
  if (planar) {
    x >>= 3;
    if (x + width > PLANE_PITCH) width = PLANE_PITCH - x;
  } else if (cga || hercules) {
    x >>= 2;
    if (x + width > CGA_PITCH) width = CGA_PITCH - x;
  } else if (tandy) {
    x >>= 1;
    if (x + width > TANDY_PITCH) width = TANDY_PITCH - x;
  } else return;
  invalidate(1, x, y, width, height);
}

static void drawLift(int x, int y, struct page *screen)
{
  register word left, right;
  if (levelDataNumber == RESOURCE_THREE) {
    left = ALT_LIFT_LEFT;
    right = ALT_LIFT_RIGHT;
  } else {
    left = LIFT_LEFT;
    right = LIFT_RIGHT;
  }
  left += elementBase - 1;
  right += elementBase - 1;
  drawSprite(x, y, left, 0, screen);
  drawSprite(x + TILE_WIDTH, y, right, 0, screen);
  markSprite(x, y, left);
  markSprite(x + TILE_WIDTH, y, right);
}

/* Store one-based sprite IDs as zero-based indices. The caller supplies
   priority but the queue draws in insertion order. */
void queueSprite(word priority, int x, int y, word sprite, word flip)
{
  (void)priority;
  spriteActive[queued] = 1;
  spriteX[queued] = x;
  spriteY[queued] = y;
  spriteId[queued] = sprite - 1;
  spriteFlip[queued] = flip;
  ++queued;
}

/* ID 999 draws a two-tile platform. For ordinary sprites prefer a cached
   mirror, otherwise flip the original only when its orientation changes. */
void paintSprites(struct page *screen)
{
  register word slot, id;
  word index;
  for (slot = 0; slot < queued; ++slot) {
    id = spriteId[slot];
    if (id == LIFT_INDEX)
      drawLift(spriteX[slot], spriteY[slot], screen);
    else {
      if (mirrorIndex[id]) {
        if (spriteFlip[slot])
          index = nextSprite + mirrorIndex[id] - 1;
        else
          index = spriteBase + id;
      } else {
        if (spriteFlip[slot] != mirrored[id]) {
          if (planar) mirrorPlanar(spriteBase + id);
          if (cga || hercules) mirrorCga(spriteBase + id);
          if (tandy) mirrorTandy(spriteBase + id);
          mirrored[id] = spriteFlip[slot];
        }
        index = spriteBase + id;
      }
      drawSprite(spriteX[slot], spriteY[slot], index, 0, screen);
      markSprite(spriteX[slot], spriteY[slot], index);
    }
  }
  queued = 0;
}

/* Precompute a mirror just past the live shape range. The lookup is one-
   based so zero still means there is no cached copy. */
void cacheMirror(word sprite)
{
  register word size, byteIndex;
  unsigned long end;
  word bank, offset, index, original;
  byte *src, *dest;
  struct shape *from, *to;
  index = nextSprite + mirrorCount;
  original = spriteBase + sprite - 1;
  end = shapes[index - 1].end;
  size = shapes[original].height;
  size *= shapes[original].stride;
  if (cga || hercules || tandy) size <<= 1;
  if (planar) size *= MASKED_PLANES;
  bank = end / BANK_LIMIT;
  offset = end % BANK_LIMIT;
  if (crossesBank(offset, size)) {
    ++bank;
    offset = 0;
    end = bank * BANK_LIMIT;
  }
  dest = buffers[bank];
  dest += offset;
  src = shapes[original].pixels;
  for (byteIndex = 0; byteIndex < size; ++byteIndex) {
    *dest = *src;
    ++src;
    ++dest;
  }
  dest -= size;
  end += size;
  from = &shapes[original];
  to = &shapes[index];
  *to = *from;
  to->end = end;
  to->pixels = dest;
  if (planar) mirrorPlanar(index);
  if (cga || hercules) mirrorCga(index);
  if (tandy) mirrorTandy(index);
  mirrorIndex[sprite - 1] = mirrorCount + 1;
  ++mirrorCount;
}
