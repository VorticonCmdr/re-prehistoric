#include "stage.h"

enum {
  TERRAIN_TYPES = 40, WORDS_PER_TILE = 12, FIRST_PIXEL = 128, RUN_WORDS = 3, RUN_Y = 1,
  RUN_WIDTH = 2, FLOOR_INK = 4, ARENA_SPAN = 10000, FLOOR_STEP = 48, FLOOR_Y = 168,
  DECORATION_RANGE = 134, DECORATION_TOP = 10, DECORATION_COUNT = 2,
  FIRST_DECORATION = 17
};

/* Each .DUR entry describes horizontal runs in the 320 x 200 collision map. */
typedef unsigned word;
extern int runs[TERRAIN_TYPES][WORDS_PER_TILE];
extern unsigned char *collision;
extern int openMember(char *name, int mode);
extern void readMember(int handle, void *dest, word size);
extern void closeMember(int handle);

void loadTerrain(char *name)
{
  register int handle;
  handle = openMember(name, 0);
  readMember(handle, runs, sizeof(runs));
  closeMember(handle);
}

void markPixel(word x, word y)
{
  register word offset;
  register int mask;
  offset = x >> 3;
  offset += y * PLANE_PITCH;
  mask = FIRST_PIXEL >> (x & BIT_INDEX_MASK);
  collision[offset] |= mask;
}

/* Read X, Y and width triples until X is -1. Advance the collision bit once
   per pixel, clipping horizontally as the original does. */
void markTerrain(word tile, int left, int top)
{
  register int x, y;
  word runIndex;
  int width;
  word runOffset;
  runIndex = 0;
  while (runs[tile][runOffset = runIndex * RUN_WORDS] != -1) {
    x = runs[tile][runOffset];
    y = runs[tile][runOffset + RUN_Y];
    width = runs[tile][runOffset + RUN_WIDTH];
    ++runIndex;
    x += left;
    while (width--) {
      if (x >= 0 && x < SCREEN_WIDTH)
        markPixel(x, top + y);
      ++x;
    }
  }
}

typedef unsigned char byte;
#include "page.h"
extern struct page page2, page3;
extern word elementBase;
extern void copyPage(struct page *source, struct page *dest, word effect);
extern void drawSprite(int x, int y, word sprite, word flags, struct page *dest);

/* Each room stores the last tile index, so add one per preceding room. Each
   tile consumes three words. Drawing and collision use the same X rounded
   down to a multiple of 16. */
void drawTerrain(word *lastTile, int *placements, word room)
{
  register word index, tileOffset;
  int x;
  copyPage(&page3, &page2, 0);
  for (index = 0; index < PLANE_BYTES; ++index)
    collision[index] = 0;

  tileOffset = 0;
  if (room)
    for (index = 0; index < room; ++index) {
      tileOffset += lastTile[index];
      ++tileOffset;
    }
  tileOffset *= PLACEMENT_WORDS;
  for (index = 0; index <= lastTile[room]; ++index) {
    x = placements[tileOffset];
    x >>= TILE_SHIFT;
    x <<= TILE_SHIFT;
    drawSprite(x, placements[tileOffset + 1],
        placements[tileOffset + TILE_ID] + elementBase - 1, 0, &page2);
    markTerrain(placements[tileOffset + TILE_ID] - 1, x, placements[tileOffset + TILE_Y]);
    tileOffset += PLACEMENT_WORDS;
  }
}

extern unsigned char vga, cga, hercules;
extern void loadColors0(void);
extern void paintRect(int x, int y, int right, int bottom, int color, struct page *dest);
extern int rand(void);

void drawCave(word room)
{
  register word x;
  (void)room;
  if (vga)
    loadColors0();
  for (x = 0; x < PLANE_BYTES; ++x)
    collision[x] = 0;
  if (cga || hercules)
    x = 1;
  else
    x = FLOOR_INK;
  paintRect(0, PLAYFIELD_TOP, LAST_X, PLAYFIELD_EXTENT, x, &page2);
  for (x = 0; x < ARENA_SPAN; x += FLOOR_STEP) {
    drawSprite(x, FLOOR_Y, elementBase + 1, 0, &page2);
    markTerrain(1, x, FLOOR_Y);
    drawSprite(rand() % SCREEN_WIDTH, rand() % DECORATION_RANGE + DECORATION_TOP,
        rand() % DECORATION_COUNT + elementBase + FIRST_DECORATION, 0, &page2);
  }
}
