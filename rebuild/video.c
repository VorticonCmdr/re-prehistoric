#include "display.h"
#include "input.h"

enum {
  CGA_SCALE = 1, TANDY_SCALE = 2, CGA_PALETTE_SPLIT = 2, CGA_BRIGHT_SHIFT = 4, PLANAR_TILE_BYTES = 2,
  CLIP_CGA_ADJUST = 4, CLIP_TANDY_ADJUST = 1
};
enum biosVideoService {
  BIOS_GET_MODE = 15, BIOS_PALETTE = 0x10, BIOS_PAGE = 5, BIOS_CGA_PALETTE = 11
};
enum {
  HIDDEN_CURSOR_SHAPE = 0x2000, READ_DAC_ENTRY = 0x15, PLANAR_RGB_BYTES = 72,
  FADE_COMPONENTS = 48, PLANAR_DAC_SPAN = 24, PACKED_COLORS = 128,
  PACKED_RGB_BYTES = 384, HIGH_DAC_FIRST = 16, HIGH_RGB_OFFSET = 24,
  MONO_PAGE_SHIFT = 7, LAST_LOW_COLOR = 7, HALF_ROWS = 100, DOUBLE_PITCH = 640,
  PAGE_SEG_SHIFT = 9, PARAGRAPH_MASK = 15, PARAGRAPH_SHIFT = 4,
  CGA_TILE_BYTES = 4, TANDY_TILE_BYTES = 8,
  LAST_CGA_PALETTE = 5, LAST_NORMAL_PALETTE = 3, BLANK_ROW_BYTES = 82,
  BLANK_ROW_FILL = 81, LAST_BANK_ROW = 99, DISSOLVE_DELAY = 1000,
  HITBOX_INSET_PERCENT = 10, HIGH_NIBBLE = 0xf0, LOW_NIBBLE = 15,
  PLANE_SCROLL_START = 360, CGA_SCROLL_START = 0x2140, SCROLL_ROWS = 191,
  PLANE_KEEP = 38, CGA_KEEP = 76, PLANE_SCROLL_BYTES = 2, CGA_SCROLL_BYTES = 4
};
enum {
  BIOS_CURSOR_SHAPE = 1
};
#define LAST_VGA_ROW 63680U

/* BIOS video services. REGS follows the word layout used by int86. */
typedef unsigned char byte;
typedef unsigned word;

#include "bios.h"

extern struct regs biosIn, biosOut;
extern word clipBottom;

void setClipBottom(word value)
{
  clipBottom = value;
}

void hideCursor(void)
{
  biosIn.cx = HIDDEN_CURSOR_SHAPE;
  ((byte *)&biosIn.ax)[1] = BIOS_CURSOR_SHAPE;
  int86(INT_VIDEO, &biosIn, &biosOut);
}

word getVideoMode(void)
{
  register word mode;
  ((byte *)&biosIn.ax)[1] = BIOS_GET_MODE;
  int86(INT_VIDEO, &biosIn, &biosOut);
  mode = (byte)biosOut.ax;
  return mode;
}

extern byte __inportb__(int port);
extern byte hercules;

void waitRetrace(void)
{
  if (hercules) {
    while (!(__inportb__(MONO_STATUS) & MONO_RETRACE)) {}
    while (__inportb__(MONO_STATUS) & MONO_RETRACE) {}
  } else {
    while (__inportb__(VIDEO_STATUS) & RETRACE_BIT) {}
    while (!(__inportb__(VIDEO_STATUS) & RETRACE_BIT)) {}
  }
}

extern byte red[DAC_ENTRIES], green[DAC_ENTRIES], blue[DAC_ENTRIES];
extern byte savedRed[DAC_ENTRIES], savedGreen[DAC_ENTRIES], savedBlue[DAC_ENTRIES];

void readPalette(void)
{
  register word colorIndex;
  for (colorIndex = 0; colorIndex < DAC_ENTRIES; ++colorIndex) {
    ((byte *)&biosIn.ax)[1] = BIOS_PALETTE;
    ((byte *)&biosIn.ax)[0] = READ_DAC_ENTRY;
    biosIn.bx = colorIndex;
    int86(INT_VIDEO, &biosIn, &biosOut);
    savedRed[colorIndex] = red[colorIndex] = ((byte *)&biosOut.dx)[1];
    savedGreen[colorIndex] = green[colorIndex] = ((byte *)&biosOut.cx)[1];
    savedBlue[colorIndex] = blue[colorIndex] = ((byte *)&biosOut.cx)[0];
  }
}

extern void writeDac(word first, word count, word segment, word offset);

void setPalette(register word first, word count, byte *rgb)
{
  register word colorIndex;
  writeDac(first, count, (word)((unsigned long)rgb >> 16), (word)rgb);
  for (colorIndex = 0; colorIndex < count; ++colorIndex) {
    red[first] = *rgb++;
    green[first] = *rgb++;
    blue[first++] = *rgb++;
  }
}

#include "page.h"
typedef unsigned long dword;
extern void *malloc(word);
extern void free(void *), __outportb__(int, byte);
extern byte paletteIndex, visible, displayPage, vga, planar, cga, tandy, packed;
extern struct page page0, page1, page2, page3, page4;
extern void removeCursor(void), showCursor(void), duplicateMonoBank(byte *);
extern void copyCga(), copyVga(), copyTandy();
#define SEG(pointer) ((word)((dword)(pointer) >> 16))
#define OFF(pointer) ((word)(pointer))
#define AH ((byte *)&biosIn.ax)[1]
#define AL ((byte *)&biosIn.ax)[0]
#define BH ((byte *)&biosIn.bx)[1]
#define BL ((byte *)&biosIn.bx)[0]
#define BIOS() int86(INT_VIDEO, &biosIn, &biosOut)
/* The DAC expects interleaved triples. During a fade each component moves
   one unit per pass until the count of finished components reaches the
   target. */
#define RGB() \
  rgb[rgbOffset++] = fadeRed[colorIndex]; \
  rgb[rgbOffset++] = fadeGreen[colorIndex]; \
  rgb[rgbOffset] = fadeBlue[colorIndex]
#define FADE_DOWN() \
  if (fadeRed[colorIndex]) --fadeRed[colorIndex]; else ++done; \
  if (fadeGreen[colorIndex]) --fadeGreen[colorIndex]; else ++done; \
  if (fadeBlue[colorIndex]) --fadeBlue[colorIndex]; else ++done
#define DAC16() \
  if (colorIndex < HALF_PALETTE) rgbOffset = colorIndex * RGB_STRIDE; \
  else rgbOffset = (colorIndex + HALF_PALETTE) * RGB_STRIDE; \
  RGB()

void fadeIn16(void)
{
  byte fadeRed[PALETTE_SIZE], fadeGreen[PALETTE_SIZE], fadeBlue[PALETTE_SIZE], colorIndex, done,
      rgbOffset;
  byte *rgb;
  rgb = malloc(PLANAR_RGB_BYTES);
  done = 0;
  for (colorIndex = 0; colorIndex < PALETTE_SIZE; ++colorIndex)
      fadeRed[colorIndex] = fadeGreen[colorIndex] = fadeBlue[colorIndex] = 0;
  while (!done) {
    done = 0;
    for (colorIndex = 0; colorIndex < PALETTE_SIZE; ++colorIndex) {
      if (fadeRed[colorIndex] < savedRed[colorIndex]) ++fadeRed[colorIndex]; else ++done;
      if (fadeGreen[colorIndex] < savedGreen[colorIndex]) ++fadeGreen[colorIndex]; else ++done;
      if (fadeBlue[colorIndex] < savedBlue[colorIndex]) ++fadeBlue[colorIndex]; else ++done;
      DAC16();
    }
    setPalette(0, PLANAR_DAC_SPAN, rgb);
    if (done != FADE_COMPONENTS) done = 0;
  }
  free(rgb);
  paletteIndex = 1;
}

void fadeOut16(void)
{
  byte fadeRed[PALETTE_SIZE], fadeGreen[PALETTE_SIZE], fadeBlue[PALETTE_SIZE], colorIndex, done,
      rgbOffset;
  byte *rgb;
  rgb = malloc(PLANAR_RGB_BYTES);
  done = 0;
  for (colorIndex = 0; colorIndex < HALF_PALETTE; ++colorIndex) {
    fadeRed[colorIndex] = red[colorIndex];
    fadeGreen[colorIndex] = green[colorIndex];
    fadeBlue[colorIndex] = blue[colorIndex];
    fadeRed[colorIndex+HALF_PALETTE] = red[colorIndex+HIGH_DAC_FIRST];
    fadeGreen[colorIndex+HALF_PALETTE] = green[colorIndex+HIGH_DAC_FIRST];
    fadeBlue[colorIndex+HALF_PALETTE] = blue[colorIndex+HIGH_DAC_FIRST];
  }
  while (!done) {
    done = 0;
    for (colorIndex = 0; colorIndex < PALETTE_SIZE; ++colorIndex) {
      FADE_DOWN();
      DAC16();
    }
    setPalette(0, PLANAR_DAC_SPAN, rgb);
    if (done != FADE_COMPONENTS) done = 0;
  }
  free(rgb);
}

void fadeIn128(void)
{
  register word colorIndex, rgbOffset;
  byte fadeRed[PACKED_COLORS], fadeGreen[PACKED_COLORS], fadeBlue[PACKED_COLORS];
  word level;
  byte *rgb;
  rgb = malloc(PACKED_RGB_BYTES);
  for (colorIndex = 0; colorIndex < PACKED_COLORS; ++colorIndex)
      fadeRed[colorIndex] = fadeGreen[colorIndex] = fadeBlue[colorIndex] = 0;
  level = DAC_MAX;
  while (level) {
    for (colorIndex = 0; colorIndex < PACKED_COLORS; ++colorIndex) {
      if (fadeRed[colorIndex] < savedRed[colorIndex] &&
          savedRed[colorIndex] >= level) ++fadeRed[colorIndex];
      if (fadeGreen[colorIndex] < savedGreen[colorIndex] &&
          savedGreen[colorIndex] >= level) ++fadeGreen[colorIndex];
      if (fadeBlue[colorIndex] < savedBlue[colorIndex] &&
          savedBlue[colorIndex] >= level) ++fadeBlue[colorIndex];
      rgbOffset = colorIndex * RGB_STRIDE;
      RGB();
    }
    setPalette(0, PACKED_COLORS, rgb);
    --level;
  }
  free(rgb);
  paletteIndex = 1;
}

void fadeOut128(void)
{
  register word colorIndex, rgbOffset;
  byte fadeRed[PACKED_COLORS], fadeGreen[PACKED_COLORS], fadeBlue[PACKED_COLORS];
  word done;
  byte *rgb;
  rgb = malloc(PACKED_RGB_BYTES);
  done = 0;
  for (colorIndex = 0; colorIndex < PACKED_COLORS; ++colorIndex) {
    fadeRed[colorIndex] = red[colorIndex];
    fadeGreen[colorIndex] = green[colorIndex];
    fadeBlue[colorIndex] = blue[colorIndex];
  }
  while (!done) {
    done = 0;
    for (colorIndex = 0; colorIndex < PACKED_COLORS; ++colorIndex) {
      FADE_DOWN();
      rgbOffset = colorIndex * RGB_STRIDE;
      RGB();
    }
    setPalette(0, PACKED_COLORS, rgb);
    if (done != PACKED_RGB_BYTES) done = 0;
  }
  free(rgb);
}

void applyPalette(void)
{
  register word colorIndex, rgbOffset;
  byte *rgb;
  if (!paletteIndex) {
    rgb = malloc(PLANAR_RGB_BYTES);
    for (colorIndex = 0; colorIndex < PALETTE_SIZE; ++colorIndex) {
      rgbOffset = colorIndex * RGB_STRIDE;
      rgb[rgbOffset] = savedRed[colorIndex];
      rgb[rgbOffset+1] = savedGreen[colorIndex];
      rgb[rgbOffset+2] = savedBlue[colorIndex];
    }
    setPalette(0, HALF_PALETTE, rgb);
    setPalette(HIGH_DAC_FIRST, HALF_PALETTE, rgb + HIGH_RGB_OFFSET);
  }
  paletteIndex = 1;
}

void apply128(void)
{
  register word rgbOffset, colorIndex;
  byte *rgb;
  rgb = malloc(PACKED_RGB_BYTES);
  if (!paletteIndex) {
    colorIndex = rgbOffset = 0;
    for (; colorIndex < PACKED_COLORS; ++colorIndex) {
      rgb[rgbOffset++] = savedRed[colorIndex];
      rgb[rgbOffset++] = savedGreen[colorIndex];
      rgb[rgbOffset++] = savedBlue[colorIndex];
    }
    setPalette(0, PACKED_COLORS, rgb);
  }
  free(rgb);
  paletteIndex = 1;
}

#define BEFORE_RETRACE() while (__inportb__(VIDEO_STATUS) & RETRACE_BIT) {}
#define RETRACE() while (!(__inportb__(VIDEO_STATUS) & RETRACE_BIT)) {}

void showPage(struct page *screen)
{
  byte control, restore;
  restore = 0;
  if (visible) {
    removeCursor();
    restore = 1;
  }
  displayPage = screen->number;
  if (planar) {
    AH = BIOS_PAGE;
    AL = screen->number;
    BEFORE_RETRACE();
    BIOS();
    RETRACE();
    if (vga) applyPalette();
  }
  if (hercules) {
    if (screen == &page2) return;
    if (screen->number == 1) duplicateMonoBank((byte *)COLOR_RAM);
    else duplicateMonoBank((byte *)MONO_RAM);
    control = (displayPage << MONO_PAGE_SHIFT) + MONO_GRAPHICS;
    while (!(__inportb__(MONO_STATUS) & MONO_RETRACE)) {}
    __outportb__(MONO_CONTROL, control);
    while (__inportb__(MONO_STATUS) & MONO_RETRACE) {}
  }
  if (cga) {
    displayPage = 0;
    BEFORE_RETRACE();
    if (screen != &page0) copyCga(SEG(screen->pixels), OFF(screen->pixels), COLOR_SEG, 0);
    RETRACE();
  }
  if (packed) {
    displayPage = 0;
    if (screen != &page0) copyVga(SEG(screen->pixels), OFF(screen->pixels), VGA_SEG, 0);
    apply128();
  }
  if (tandy) {
    displayPage = 0;
    BEFORE_RETRACE();
    if (screen != &page0) copyTandy(SEG(screen->pixels), OFF(screen->pixels), COLOR_SEG, 0);
    RETRACE();
  }
  if (restore) showCursor();
}

void flipPage(struct page *screen)
{
  showPage(screen);
}

extern byte *pageColors;
extern void dissolvePlanar(), copyPlanes(), fillPlanes(),
    glyphPlanar(), blitPlanarSprite(), shiftPlanes();
extern void paintRect();
extern int __abs__(int);
#include "shape.h"

void setEgaColor(word index, register word color)
{
  if (color > LAST_LOW_COLOR && (planar || vga)) color += HALF_PALETTE;
  AH = BIOS_PALETTE;
  AL = 0;
  BL = index;
  BH = color;
  BIOS();
}

#define HIDE_POINTER() \
  restore = 0; \
  if (effect > 1) displayPage = to->number; \
  if (visible && (from == &page0 || to == &page0)) { removeCursor(); restore = 1; }

void copyPlanarPage(struct page *from, struct page *to, byte effect)
{
  byte colorIndex, restore;
  HIDE_POINTER();
  if (effect == COPY_WIPE) dissolvePlanar(from, to);
  else {
    if (effect == COPY_FADE && vga) fadeOut16();
    if (!vga && effect == COPY_FADE)
      for (colorIndex = 0; colorIndex < PALETTE_SIZE; ++colorIndex) setEgaColor(colorIndex, 0);
    copyPlanes(SEG(from->pixels), SEG(to->pixels));
    if (!vga && effect == COPY_FADE)
      for (colorIndex = 0; colorIndex < PALETTE_SIZE; ++colorIndex)
          setEgaColor(colorIndex, pageColors[colorIndex]);
    if (effect == COPY_FADE && vga) fadeIn16();
  }
  if (effect > 0 && effect < COPY_WIPE && vga) applyPalette();
  if (restore) showCursor();
}

void wipePacked(byte *from, byte *to)
{
  register word x, y;
  byte *src, *src2, *dst, *dst2;
  dst = to;
  dst2 = to;
  dst2 += LAST_VGA_ROW;
  for (y = 0; y < HALF_ROWS; ++y) {
    for (x = 0; x < SCREEN_WIDTH; ++x) dst[x] = dst2[x] = 0;
    dst += DOUBLE_PITCH;
    dst2 -= DOUBLE_PITCH;
    waitRetrace();
  }
  src = from;
  src2 = from;
  src2 += LAST_VGA_ROW;
  dst = to;
  dst2 = to;
  dst2 += LAST_VGA_ROW;
  apply128();
  for (y = 0; y < HALF_ROWS; ++y) {
    for (x = 0; x < SCREEN_WIDTH; ++x) {
      dst[x] = src[x];
      dst2[x] = src2[x];
    }
    src += DOUBLE_PITCH;
    src2 -= DOUBLE_PITCH;
    dst += DOUBLE_PITCH;
    dst2 -= DOUBLE_PITCH;
    waitRetrace();
  }
}

void copyPackedPage(struct page *from, struct page *to, byte effect)
{
  register word srcSegment, srcOffset;
  byte restore;
  word dstSegment, dstOffset;
  byte *src, *dst;
  src = from->pixels;
  dst = to->pixels;
  HIDE_POINTER();
  if (effect == COPY_WIPE) wipePacked(src, dst);
  if (effect == COPY_FADE) fadeOut128();
  if (effect != COPY_WIPE) {
    srcSegment = SEG(src);
    srcOffset = OFF(src);
    dstSegment = SEG(dst);
    dstOffset = OFF(dst);
    copyVga(srcSegment, srcOffset, dstSegment, dstOffset);
  }
  if (effect == COPY_FADE) fadeIn128();
  if (effect > 1) apply128();
  if (restore) showCursor();
}

void setPageColors(struct page *screen, byte *colors)
{
  byte colorIndex;
  for (colorIndex = 0; colorIndex < PALETTE_SIZE; ++colorIndex)
      screen->colors[colorIndex] = colors[colorIndex];
}

#define CLAMP_RECT() \
  if (x < 0) x = 0; \
  if (y < 0) y = 0; \
  if (x > LAST_X) x = LAST_X; \
  if (y > LAST_Y) y = LAST_Y; \
  if (x + extentX > LAST_X) extentX = LAST_X - x; \
  if (y + extentY > LAST_Y) extentY = LAST_Y - y

void planarRect(x, y, extentX, extentY, color, screen)
register int x, y;
int extentX, extentY;
byte color;
struct page *screen;
{
  byte *dst;
  byte shift, left, right;
  int start, end, rows, ink, mask, dstSegment, dstOffset, offset, width;
  color %= PALETTE_SIZE;
  CLAMP_RECT();
  shift = x % PLANE_PIXELS;
  if (shift) left = ALL_BITS >> shift;
  else left = 0;
  shift = (x + extentX + 1) % PLANE_PIXELS;
  if (shift) right = ALL_BITS << (BITS_PER_BYTE - shift);
  else right = 0;
  rows = extentY + 1;
  start = x / PLANE_PIXELS;
  end = (x + extentX) / PLANE_PIXELS;
  width = end - start + 1;
  if (left) --width;
  if (right) --width;
  if (width < 0) {
    width = 0;
    left &= right;
    right = 0;
  }
  mask = (right << 8) + left;
  ink = color & COLOR_MASK;
  offset = y * PLANE_PITCH + start;
  dst = screen->pixels;
  dst = dst + offset;
  dstSegment = SEG(dst);
  dstOffset = OFF(dst);
  fillPlanes(ink, mask, width, rows, dstSegment, dstOffset);
}

int planarGlyph(int x, register int y, register word id, struct page *screen)
{
  byte *src, *base;
  byte shift, reverse;
  byte *dst;
  word height, width, bits, offset, ink, paper, srcOffset, srcSegment, dstOffset, dstSegment;
  if (x < 0 || x + shapes[id].stride * PLANE_PIXELS >= SCREEN_WIDTH ||
      shapes[id].height > y || y >= SCREEN_ROWS) return;
  y -= shapes[id].height;
  if (y < 0) y = 0;
  ink = screen->ink;
  paper = screen->paper;
  if (!screen->transparent)
    paintRect(x, y, shapes[id].width-1, shapes[id].height-1, paper, screen);
  width = shapes[id].stride;
  height = shapes[id].height;
  shift = x % PLANE_PIXELS;
  if (!shift) reverse = 0;
  else reverse = BITS_PER_BYTE - shift;
  bits = (reverse << 8) + shift;
  src = shapes[id].pixels;
  srcSegment = SEG(src);
  srcOffset = OFF(src);
  base = screen->pixels;
  offset = y * PLANE_PITCH + x / PLANE_PIXELS;
  dst = base + offset;
  dstSegment = SEG(dst);
  dstOffset = OFF(dst);
  if ((long)screen->pixels < (long)dst && (long)(screen->pixels + BANK_BYTES) > (long)dst)
    glyphPlanar(ink, bits, width, height, srcSegment, srcOffset, dstSegment, dstOffset);
  return shapes[id].width;
}

#define SET_SHIFT() \
  shift = x & PLANE_X_MASK; \
  if (!shift) reverse = 0; else reverse = BITS_PER_BYTE - shift; \
  bits = (reverse << 8) + shift
#define SET_ADDRESS(byteOffset) \
  offset = byteOffset; dst = dst + offset; \
  srcOffset = OFF(src); srcSegment = SEG(src); dstOffset = OFF(dst); dstSegment = SEG(dst)
#define BLIT_PLANES(skip, shift, columns) \
  blitPlanarSprite(skip, shift, columns, height, srcSegment, srcOffset, dstSegment, dstOffset)

void planarSprite(int x, int y, word id, word flags, struct page *screen)
{
  register word shift, skip;
  byte *src, *dst;
  word height, srcSegment, srcOffset, dstSegment,
      dstOffset, reverse, bits, offset, width, clipped;
  (void)flags;
  if (x >= SCREEN_WIDTH || y >= (int)clipBottom + 1 ||
      (int)shapes[id].width + x <= 0 || (int)shapes[id].height + y <= 0) return;
  src = shapes[id].pixels;
  width = shapes[id].stride;
  height = shapes[id].height;
  if (y < 0) {
    offset = __abs__(y) * width;
    /* A group has four color bytes and one mask. Keep the shift and add. */
    offset = (offset << 2) + offset;
    src = src + offset;
    height += y;
    y = 0;
  } else if (shapes[id].height + y > clipBottom + 1)
    height = clipBottom + 1 - y;
  dst = screen->pixels;
  if (x < 0) {
    clipped = __abs__(x);
    reverse = clipped & PLANE_X_MASK;
    if (!reverse) shift = 0;
    else shift = BITS_PER_BYTE - reverse;
    bits = (reverse << 8) + shift;
    skip = clipped >> PLANE_X_SHIFT;
    width -= skip;
    if (shift) --width;
    skip = (skip << 2) + skip;
    src = src + skip;
    SET_ADDRESS(y * PLANE_PITCH);
    if (shift) {
      BLIT_PLANES(width * MASKED_PLANES + skip, reverse << 8, 0);
      skip += MASKED_PLANES;
      srcOffset += MASKED_PLANES;
    }
    if (width) BLIT_PLANES(skip, bits, width);
  } else if (shapes[id].width + x > SCREEN_WIDTH) {
    SET_SHIFT();
    skip = width - ((SCREEN_WIDTH - x) >> PLANE_X_SHIFT);
    width = (SCREEN_WIDTH - x) >> PLANE_X_SHIFT;
    skip = (skip << 2) + skip;
    SET_ADDRESS(y * PLANE_PITCH + (x >> PLANE_X_SHIFT));
    if (width) BLIT_PLANES(skip, bits, width);
    if (shift) {
      skip += width * MASKED_PLANES;
      srcOffset += width * MASKED_PLANES;
      dstOffset += width;
      BLIT_PLANES(skip, shift, 0);
    }
  } else {
    SET_SHIFT();
    SET_ADDRESS(y * PLANE_PITCH + (x >> PLANE_X_SHIFT));
    if (!shift) BLIT_PLANES(0, bits, width);
    else shiftPlanes(srcSegment, srcOffset, dstSegment, dstOffset, width, height, shift);
  }
}

extern void blockPlanar(), blockCga(), blockTandy();
#define CGA_OFFSET (((y & 1) << BANK_SHIFT) + y / CGA_BANKS * CGA_PITCH + x / CGA_PIXELS)
#define TANDY_OFFSET (((y & TANDY_BANK_MASK) << BANK_SHIFT) + y / TANDY_BANKS * TANDY_PITCH + x / TANDY_PIXELS)
#define CGA_MODE ((y & 1) ^ 1)
#define TANDY_MODE (y & TANDY_BANK_MASK)

void planarTile(int x, int y, register word id, word flags, struct page *screen)
{
  register word srcSegment;
  word srcOffset, dstSegment, dstOffset, width, height;
  (void)flags;
  srcSegment = SEG(shapes[id].pixels);
  srcOffset = OFF(shapes[id].pixels);
  width = shapes[id].stride;
  height = shapes[id].height;
  dstSegment = (screen->number << PAGE_SEG_SHIFT) + VGA_SEG;
  dstOffset = x / PLANE_PIXELS + y * PLANE_PITCH;
  blockPlanar(srcSegment, srcOffset, dstSegment, dstOffset, width, height);
}

void planarRegion(int x, int y, word id, word row, word height,
                  struct page *screen, word col, word columns)
{
  register word srcOffset, dstOffset;
  word srcSegment, dstSegment, width;
  srcSegment = SEG(shapes[id].pixels);
  srcOffset = OFF(shapes[id].pixels);
  srcOffset += row * PLANE_PITCH + col * PLANAR_TILE_BYTES;
  width = columns * PLANAR_TILE_BYTES;
  dstSegment = (screen->number << PAGE_SEG_SHIFT) + VGA_SEG;
  dstOffset = x / PLANE_PIXELS;
  dstOffset += y * PLANE_PITCH;
  srcSegment += srcOffset >> PARAGRAPH_SHIFT;
  srcOffset &= PARAGRAPH_MASK;
  dstSegment += dstOffset >> PARAGRAPH_SHIFT;
  dstOffset &= PARAGRAPH_MASK;
  blockPlanar(srcSegment, srcOffset, dstSegment, dstOffset, width, height);
}

#define TILE_ADDRESS(address, bank) \
  base = screen->pixels; offset = address; dst = base + offset; \
  mode = bank; dstSegment = SEG(dst); dstOffset = OFF(dst)
#define TILE(fn, address, bank) \
  srcSegment = SEG(shapes[id].pixels); srcOffset = OFF(shapes[id].pixels); \
  width = shapes[id].stride >> 1; height = shapes[id].height; \
  TILE_ADDRESS(address, bank); \
  fn(srcSegment, srcOffset, dstSegment, dstOffset, width, height, mode, 0)

void drawTile(int x, register int y, register word id, word flags, struct page *screen)
{
  byte *dst, *base;
  word srcSegment, srcOffset, dstSegment, dstOffset, width, height, mode, offset;
  if (planar) planarTile(x, y, id, flags, screen);
  if (cga || hercules) { TILE(blockCga, CGA_OFFSET, CGA_MODE); }
  if (tandy) { TILE(blockTandy, TANDY_OFFSET, TANDY_MODE); }
}

#define REGION(fn, address, bank, bytes) \
  width = shapes[id].stride; \
  srcOffset = row * width; srcOffset += col * bytes; src += srcOffset; \
  srcSegment = SEG(src); srcOffset = OFF(src); \
  skip = width - columns * bytes; width = columns * (bytes / 2); \
  TILE_ADDRESS(address, bank); \
  fn(srcSegment, srcOffset, dstSegment, dstOffset, width, height, mode, skip)

void drawRegion(int x, int y, word id, word row, word height,
                struct page *screen, word col, word columns)
{
  register word width;
  word srcOffset;
  byte *dst, *base, *src;
  word srcSegment, dstSegment, dstOffset, offset, mode, skip;
  if (planar) planarRegion(x, y, id, row, height, screen, col, columns);
  if (cga || hercules) {
    src = shapes[id].pixels;
    REGION(blockCga, CGA_OFFSET, CGA_MODE, CGA_TILE_BYTES);
  }
  if (tandy) {
    src = shapes[id].pixels;
    srcSegment = SEG(shapes[id].pixels);
    srcOffset = OFF(shapes[id].pixels);
    REGION(blockTandy, TANDY_OFFSET, TANDY_MODE, TANDY_TILE_BYTES);
  }
}

void setInk(byte color, struct page *screen)
{
  screen->ink = color;
}

void setPaper(byte color, struct page *screen)
{
  screen->paper = color;
}

void setTransparent(byte value, struct page *screen)
{
  if (!value) screen->transparent = 0;
  else screen->transparent = 1;
}

void cgaPalette(byte index, byte value)
{
  BH = index;
  BL = value;
  AH = BIOS_CGA_PALETTE;
  BIOS();
}

void cgaBackground(byte color, byte bright)
{
  if (color >= 0 && color <= COLOR_MASK) cgaPalette(0, (bright << CGA_BRIGHT_SHIFT) + color);
}

extern byte currentMode;
extern void setVideoMode();

void activateColors(struct page *screen)
{
  byte palette, bg, bright;
  palette = screen->colors[0];
  if (palette >= 0 && palette <= LAST_CGA_PALETTE) {
    bg = screen->colors[1];
    bright = palette % CGA_PALETTE_SPLIT;
    if (palette > LAST_NORMAL_PALETTE) {
      if (currentMode != MODE_CGA_ALT) setVideoMode(MODE_CGA_ALT);
    } else {
      if (currentMode != MODE_CGA) setVideoMode(MODE_CGA);
      if (palette < CGA_PALETTE_SPLIT) cgaPalette(1, 0);
      else cgaPalette(1, 1);
    }
    cgaBackground(bg, bright);
  }
}

void setVideoMode(mode)
byte mode;
{
  if (mode >= 0) {
    currentMode = mode;
    AH = 0;
    AL = mode;
    BIOS();
  }
}

extern void wipeCga(), clearPlanes(), clearCga(), clearTandy(), clearVga();
extern void rectCga(), rectTandy(), rectVga(), movmem(void *, void *, word);

/* The source and destination may be hardware pages or conventional-memory
   buffers. Hide and restore the pointer around page changes. */
void copyPage(struct page *from, struct page *to, byte effect)
{
  register word colorIndex, srcSegment;
  byte restore;
  byte *src, *dst;
  word srcOffset, dstSegment, dstOffset;
  if (planar) copyPlanarPage(from, to, effect);
  if (packed) copyPackedPage(from, to, effect);
  if (cga || hercules || tandy) {
    src = from->pixels;
    dst = to->pixels;
    srcSegment = SEG(src);
    srcOffset = OFF(src);
    dstSegment = SEG(dst);
    dstOffset = OFF(dst);
    restore = 0;
    if (visible && (from->number == displayPage || to->number == displayPage)) {
      removeCursor();
      restore = 1;
    }
    if (effect > 1) {
      displayPage = to->number;
      setPageColors(to, pageColors);
      if (cga) activateColors(to);
      if (tandy)
        for (colorIndex = 0; colorIndex < PALETTE_SIZE; ++colorIndex) setEgaColor(colorIndex, 0);
    }
    if (effect == COPY_WIPE && cga) wipeCga(src);
    else {
      if (hercules || cga) copyCga(srcSegment, srcOffset, dstSegment, dstOffset);
      if (tandy) copyTandy(srcSegment, srcOffset, dstSegment, dstOffset);
      if (packed) copyVga(srcSegment, srcOffset, dstSegment, dstOffset);
    }
    if (hercules && to->number == displayPage) duplicateMonoBank(to->pixels);
    if (effect > 1 && tandy)
      for (colorIndex = 0; colorIndex < PALETTE_SIZE; ++colorIndex) setEgaColor(colorIndex,
          pageColors[colorIndex]);
    if (restore == 1) showCursor();
  }
}

void clearPage(byte color, struct page *screen)
{
  register word fill, dstSegment;
  word dstOffset;
  if (planar) clearPlanes(color % PALETTE_SIZE, SEG(screen->pixels));
  else {
    dstSegment = SEG(screen->pixels);
    dstOffset = OFF(screen->pixels);
    fill = 0;
    if (cga || hercules) {
      if (color == 1) fill = CGA_INK_ONE;
      if (color == 2) fill = CGA_INK_TWO;
      if (color == 3) fill = CGA_INK_THREE;
      clearCga(fill, dstSegment, dstOffset);
    }
    if (tandy) {
      fill = color;
      fill &= COLOR_MASK;
      fill = (fill << 12) | (fill << 8) | (fill << 4) | fill;
      clearTandy(fill, dstSegment, dstOffset);
    }
    if (packed) {
      fill = color;
      fill <<= 8;
      fill += color;
      clearVga(fill, dstSegment, dstOffset);
    }
    if (hercules && screen->number == displayPage) duplicateMonoBank(screen->pixels);
  }
}

#define EDGES(leftRemainder, rightRemainder, scale, divisor) \
  base = screen->pixels; \
  shift = leftRemainder; \
  if (shift) { shift = shift << scale; left = ALL_BITS << (BITS_PER_BYTE - shift); } \
  else left = 0; \
  shift = rightRemainder; \
  if (shift) { shift = shift << scale; right = ALL_BITS >> shift; } \
  else right = 0; \
  mask = (left << 8) + right; rows = extentY + 1; \
  start = x / divisor; end = (x + extentX) / divisor; width = end - start + 1; \
  if (left) --width; \
  if (right) --width; \
  if (width < 0) width = SINGLE_BYTE_RECT

void paintRect(x, y, extentX, extentY, color, screen)
register int x;
int y, extentX, extentY;
byte color;
struct page *screen;
{
  word offset;
  byte *dst, *base;
  byte shift, left, right;
  int start, end, mode, rows, ink, mask, dstSegment, dstOffset, width;
  if (x < 0) x = 0;
  if (x > LAST_X) x = LAST_X;
  if (y < 0) y = 0;
  if (y > (int)clipBottom) return;
  if (extentX < 0) extentX = 0;
  if (extentY < 0) extentY = 0;
  if (x + extentX > LAST_X) extentX = LAST_X - x;
  if (y + extentY > (int)clipBottom) extentY = clipBottom - y;
  if (planar) planarRect(x, y, extentX, extentY, color, screen);
  if (tandy) {
    color &= COLOR_MASK;
    EDGES(x & 1, (x + extentX + 1) & 1, TANDY_SCALE, TANDY_PIXELS);
    ink = (color << 4) | color;
    offset = y & TANDY_BANK_MASK;
    offset <<= BANK_SHIFT;
    offset += y / TANDY_BANKS * TANDY_PITCH;
    offset += start;
    mode = y & TANDY_BANK_MASK;
    dst = base + offset;
    dstSegment = SEG(dst);
    dstOffset = OFF(dst);
    rectTandy(mode, width, rows, mask, ink, dstSegment, dstOffset);
  }
  if (packed) {
    base = screen->pixels;
    ++extentY;
    ++extentX;
    offset = y;
    offset *= SCREEN_WIDTH;
    offset += x;
    ink = color;
    dst = base + offset;
    dstSegment = SEG(dst);
    dstOffset = OFF(dst);
    rectVga(dstSegment, dstOffset, ink, extentX, extentY);
  }
  if (cga || hercules) {
    color %= CGA_COLORS;
    EDGES(x % CGA_PIXELS, (x + extentX + 1) % CGA_PIXELS, CGA_SCALE, CGA_PIXELS);
    switch (color) {
      case 1: ink = CGA_INK_ONE; break;
      case 2: ink = CGA_INK_TWO; break;
      case 3: ink = CGA_INK_THREE; break;
      default: ink = 0;
    }
    offset = y / CGA_BANKS;
    offset *= CGA_PITCH;
    offset += start;
    if (y % CGA_BANKS) {
      dst = base + (offset + BANK_BYTES);
      mode = 0;
    } else {
      dst = base + offset;
      mode = CGA_PITCH;
    }
    dstSegment = SEG(dst);
    dstOffset = OFF(dst);
    rectCga(mode, width, rows, mask, ink, dstSegment, dstOffset);
  }
}

void wipeCga(byte *source)
{
  register word evenOffset;
  word oddOffset;
  byte step, top, bottom, blank[BLANK_ROW_BYTES];
  byte *clearByte, *oddSource, *src, *oddDest, *dst, *base;
  struct page *screen;
  screen = &page0;
  base = screen->pixels;
  clearByte = blank;
  for (step = 0; step < BLANK_ROW_FILL; ++step) *clearByte++ = 0;
  top = 0;
  bottom = LAST_BANK_ROW;
  for (step = 0; step < HALF_ROWS; ++step) {
    evenOffset = top * CGA_PITCH;
    oddOffset = bottom * CGA_PITCH;
    oddOffset += BANK_BYTES;
    src = blank;
    oddSource = blank;
    dst = base + evenOffset;
    oddDest = base + oddOffset;
    movmem(src, dst, CGA_PITCH);
    movmem(oddSource, oddDest, CGA_PITCH);
    ++top;
    --bottom;
  }
  setPageColors(&page0, pageColors);
  activateColors(&page0);
  top = 0;
  bottom = LAST_BANK_ROW;
  for (step = 0; step < HALF_ROWS; ++step) {
    evenOffset = top * CGA_PITCH;
    oddOffset = bottom * CGA_PITCH;
    oddOffset += BANK_BYTES;
    src = source + evenOffset;
    oddSource = source + oddOffset;
    dst = base + evenOffset;
    oddDest = base + oddOffset;
    movmem(src, dst, CGA_PITCH);
    movmem(oddSource, oddDest, CGA_PITCH);
    ++top;
    --bottom;
  }
}

#define GC(index, value) __outportb__(GC_INDEX, index); __outportb__(GC_DATA, value)
#define SEQ(index, value) __outportb__(SEQ_INDEX, index); __outportb__(SEQ_DATA, value)

/* EGA write mode 1 copies the latches loaded by a video read. Keep the
   apparently redundant reads in these loops. Rows advance in pairs from
   opposite ends. */
void dissolvePlanar(struct page *from, struct page *to)
{
  register word column, pass;
  byte *src, *dst, value;
  byte *topSource, *bottomSource, *topDest, *bottomDest;
  word topOffset, bottomOffset, top, bottom;
  src = from->pixels;
  dst = to->pixels;
  GC(GC_MODE, WRITE_CPU);
  GC(GC_ENABLE_SET_RESET, ALL_PLANES);
  GC(GC_SET_RESET, NO_PLANES);
  GC(GC_ROTATE, ROP_COPY);
  GC(GC_BIT_MASK, ALL_BITS);
  SEQ(SEQ_MAP_MASK, ALL_PLANES);
  *dst = 0;
  value = *dst;
  GC(GC_MODE, WRITE_LATCH);
  top = 0;
  bottom = LAST_Y;
  for (pass = 0; pass < HALF_ROWS; ++pass) {
    topOffset = top * PLANE_PITCH;
    bottomOffset = bottom * PLANE_PITCH;
    topDest = dst + topOffset;
    bottomDest = dst + bottomOffset;
    for (column = 0; column < PLANE_PITCH; ++column) {
      value = *dst;
      value = *dst;
      *topDest++ = value;
      *bottomDest++ = value;
    }
    waitRetrace();
    top += 2;
    bottom -= 2;
  }
  if (vga) applyPalette();
  if (!vga)
    for (pass = 0; pass < PALETTE_SIZE; ++pass) setEgaColor(pass, pageColors[pass]);
  top = 0;
  bottom = LAST_Y;
  for (pass = 0; pass < DISSOLVE_DELAY; ++pass) {}
  for (pass = 0; pass < HALF_ROWS; ++pass) {
    topOffset = top * PLANE_PITCH;
    bottomOffset = bottom * PLANE_PITCH;
    topSource = src + topOffset;
    bottomSource = src + bottomOffset;
    topDest = dst + topOffset;
    bottomDest = dst + bottomOffset;
    for (column = 0; column < PLANE_PITCH; ++column) {
      value = *topSource++;
      *topDest++ = value;
      value = *bottomSource++;
      *bottomDest++ = value;
    }
    waitRetrace();
    top += 2;
    bottom -= 2;
  }
}

extern void shiftCgaSprite(), blitCgaSprite(), shiftTandySprite(),
    blitTandySprite(), blitVgaSprite(), clipVga();
extern void stampPlanar(), stampCga(), stampTandy();

/* The shared routine clips interleaved pixels and masks. */
#define CLIP_SPRITE(bits, span, adjust) \
  byte *src, *dst; \
  word shift, mode, width, height, ignoredBlitWord, skip, left, right; \
  (void)flags; \
  if (y > (int)clipBottom || x > LAST_X) return; \
  src = shapes[id].pixels; width = shapes[id].stride; \
  height = shapes[id].height; dst = screen->pixels; \
  if (y < 0) { \
    y = __abs__(y); \
    if (y >= height) return; \
    src += y * width * 2; height -= y; y = 0; \
  } \
  if (y + height > clipBottom + 1) height = clipBottom + 1 - y; \
  left = right = ALL_BITS; skip = 0; \
  if (x >= 0) shift = x & (span - 1); \
  else { \
    x = __abs__(x); \
    if (width * span <= x) return; \
    skip = (x >> bits) << 1; src += skip; width -= skip >> 1; \
    if (width == 1) return; \
    shift = x & (span - 1); \
    if (shift) { --dst; shift = adjust - shift; left = 0; } \
    x = 0; \
  } \
  if (width * span + x > SCREEN_WIDTH) { \
    skip = width * span + x - SCREEN_WIDTH; skip >>= bits; width -= skip; \
    if (width == 1) return; \
    skip <<= 1; right = 0; \
  }
/* The third argument keeps the cursor and sprite calling sequences aligned.
   The sprite loops replace or ignore that word. Edge flags protect the first
   and last partial byte. */
#define DRAW_CLIPPED(shifted, aligned) \
  if (shift) shifted(mode, width, ignoredBlitWord, height, shift, SEG(dst), OFF(dst), \
                     SEG(src), OFF(src), left, right, skip); \
  else aligned(mode, width, ignoredBlitWord, height, SEG(dst), OFF(dst), SEG(src), OFF(src), skip)

void cgaSprite(register int x, register int y, word id, word flags, struct page *screen)
{
  CLIP_SPRITE(CGA_X_SHIFT, CGA_PIXELS, CLIP_CGA_ADJUST)
  mode = y & 1;
  if (mode) dst += BANK_BYTES;
  y >>= 1;
  dst += y * CGA_PITCH;
  dst += x >> CGA_X_SHIFT;
  mode ^= 1;
  DRAW_CLIPPED(shiftCgaSprite, blitCgaSprite);
}

void tandySprite(register int x, register int y, word id, word flags, struct page *screen)
{
  CLIP_SPRITE(TANDY_X_SHIFT, TANDY_PIXELS, CLIP_TANDY_ADJUST)
  mode = y & TANDY_BANK_MASK;
  dst += (mode << BANK_SHIFT) + (y >> TANDY_ROW_SHIFT) * TANDY_PITCH + (x >> TANDY_X_SHIFT);
  DRAW_CLIPPED(shiftTandySprite, blitTandySprite);
}

void drawSprite(register int x, register int y, word id, word flags, struct page *screen)
{
  byte *src, *dst, *base;
  word height, srcSegment, srcOffset, dstSegment, dstOffset, offset, width, left, right;
  if (planar) planarSprite(x, y, id, flags, screen);
  if (cga || hercules) cgaSprite(x, y, id, flags, screen);
  if (tandy) tandySprite(x, y, id, flags, screen);
  if (packed) {
    if (y > LAST_Y || x > LAST_X) return;
    width = shapes[id].stride;
    width <<= 3;
    if (x + (int)width <= 0) return;
    height = shapes[id].height;
    if (x < 0) {
      left = -x;
      x = 0;
    } else left = 0;
    if (x + width > SCREEN_WIDTH) right = x + width - SCREEN_WIDTH;
    else right = 0;
    if (y < 0) y = 0;
    if (y + height > SCREEN_ROWS) height = SCREEN_ROWS - y;
    base = screen->pixels;
    src = shapes[id].pixels;
    srcSegment = SEG(src);
    srcOffset = OFF(src);
    offset = y * SCREEN_WIDTH + x;
    dst = base + offset;
    dstSegment = SEG(dst);
    dstOffset = OFF(dst);
    if (!left && !right)
        blitVgaSprite(dstSegment, dstOffset, srcSegment, srcOffset, width, height);
    else clipVga(dstSegment, dstOffset, srcSegment, srcOffset,
        width - left - right, height, left, right);
  }
}

#define STAMP(bits) \
  (void)flags; \
  shape = &shapes[id]; height = shape->height; width = shape->stride; \
  src = shape->pixels; x >>= bits; dst = screen->pixels

void planarStamp(int x, int y, word id, word flags, struct page *screen)
{
  register word height, width;
  byte *src, *dst;
  struct shape *shape;
  STAMP(PLANE_X_SHIFT);
  dst += y * PLANE_PITCH + x;
  stampPlanar(SEG(src), OFF(src), SEG(dst), OFF(dst), height, width);
}

void cgaStamp(int x, register int y, word id, word flags, struct page *screen)
{
  register word mode;
  byte *src, *dst;
  word height, width;
  struct shape *shape;
  STAMP(CGA_X_SHIFT);
  dst += x;
  mode = y & 1;
  y >>= 1;
  if (mode) dst += y * CGA_PITCH + BANK_BYTES;
  else dst += y * CGA_PITCH;
  stampCga(SEG(src), OFF(src), SEG(dst), OFF(dst), height, width, mode);
}

void tandyStamp(int x, register int y, word id, word flags, struct page *screen)
{
  register word mode;
  byte *src, *dst;
  word height, width;
  struct shape *shape;
  STAMP(TANDY_X_SHIFT);
  dst += x;
  mode = y & TANDY_BANK_MASK;
  y >>= TANDY_ROW_SHIFT;
  dst += y * TANDY_PITCH + (mode << BANK_SHIFT);
  stampTandy(SEG(src), OFF(src), SEG(dst), OFF(dst), height, width, mode);
}

void stampSprite(register int x, register int y, word id, word flags, struct page *screen)
{
  if (planar) planarStamp(x, y, id, flags, screen);
  if (cga || hercules) cgaStamp(x, y, id, flags, screen);
  if (tandy) tandyStamp(x, y, id, flags, screen);
}

extern void glyphCga(), glyphTandy(), glyphVga();
#define PAPER() paintRect(x, y - shapes[id].height, shapes[id].width, \
                          shapes[id].height, color, screen)
#define GLYPH_SIZE(pixelsPerByte) \
  if (!screen->transparent) { color = screen->paper; PAPER(); } \
  width = shapes[id].stride; height = shapes[id].height; y -= height; \
  if (x < 0) x = 0; \
  if (width * pixelsPerByte + x > LAST_X) x = LAST_X - width * pixelsPerByte; \
  if (y < 0) y = 0; \
  if (y + height > LAST_Y) y = LAST_Y - height
#define GLYPH_SRC() src = shapes[id].pixels; srcSegment = SEG(src); srcOffset = OFF(src)
#define GLYPH_DST() dstSegment = SEG(dst); dstOffset = OFF(dst)

int drawGlyph(int x, register int y, register word id, struct page *screen)
{
  byte *src, *dst, *base;
  byte color;
  word height, srcSegment, srcOffset, dstSegment, dstOffset,
      ink, shift, mode, offset, col, width, zero;
  if (planar) return planarGlyph(x, y, id, screen);
  if (cga || hercules) {
    if (x < 0) x = 0;
    if (shapes[id].stride * CGA_PIXELS + x > LAST_X) x = LAST_X - shapes[id].stride * CGA_PIXELS;
    if ((int)shapes[id].height > y) return;
    if (y > LAST_Y) y = LAST_Y;
    base = screen->pixels;
    color = screen->ink;
    ink = (color << 8) + color;
    switch (color) {
      case 0: ink = 0; break;
      case 1: ink = CGA_INK_ONE; break;
      case 2: ink = CGA_INK_TWO; break;
      case 3: ink = CGA_INK_THREE; break;
    }
    color = screen->paper;
    if (!screen->transparent) PAPER();
    col = x / CGA_PIXELS;
    shift = x % CGA_PIXELS;
    height = shapes[id].height;
    width = shapes[id].stride;
    GLYPH_SRC();
    offset = (y - shapes[id].height) >> 1;
    offset *= CGA_PITCH;
    offset += col;
    if ((y - shapes[id].height) & 1) {
      dst = base + (offset + BANK_BYTES);
      mode = 0;
    } else {
      dst = base + offset;
      mode = CGA_PITCH;
    }
    GLYPH_DST();
    glyphCga(mode, width, ink, height, shift, dstSegment, dstOffset, srcSegment, srcOffset);
  } else if (tandy) {
    base = screen->pixels;
    color = screen->ink;
    ink = (color << 4) | color;
    GLYPH_SIZE(TANDY_PIXELS);
    col = x / TANDY_PIXELS;
    shift = x & 1;
    GLYPH_SRC();
    offset = ((y & TANDY_BANK_MASK) << BANK_SHIFT) + y / TANDY_BANKS * TANDY_PITCH + col;
    dst = base + offset;
    GLYPH_DST();
    mode = y & TANDY_BANK_MASK;
    zero = 0;
    glyphTandy(mode, width, ink, height, shift, dstSegment,
        dstOffset, srcSegment, srcOffset, zero, zero, zero, zero);
  } else if (packed) {
    base = screen->pixels;
    color = screen->ink;
    ink = color;
    GLYPH_SIZE(PLANE_PIXELS);
    GLYPH_SRC();
    offset = y * SCREEN_WIDTH + x;
    dst = base + offset;
    GLYPH_DST();
    glyphVga(dstSegment, dstOffset, srcSegment, srcOffset, width, height, ink);
  } else return;
  return shapes[id].width;
}

#define BOUNDS() \
  percent = HITBOX_INSET_PERCENT; \
  firstWidth = shapes[firstShape].width; firstHeight = shapes[firstShape].height; \
  secondWidth = shapes[secondShape].width; secondHeight = shapes[secondShape].height
#define INTERSECT() \
  result = 0; \
  if (x2 + secondWidth > x1 && x1 + firstWidth > x2 && \
      y2 + secondHeight > y1 && y1 + firstHeight > y2) result = 1; \
  return result

byte insetOverlap(int x1, int y1, word firstShape, int x2, int y2, word secondShape)
{
  register int secondWidth, firstWidth;
  byte result, percent, dx1, dx2, dy1, dy2;
  int secondHeight, firstHeight;
  BOUNDS();
  dx1 = percent * firstWidth / 100;
  dx2 = percent * secondWidth / 100;
  dy1 = percent * firstHeight / 100;
  dy2 = percent * secondHeight / 100;
  x1 += dx1;
  y1 += dy1;
  firstWidth -= dx1;
  firstHeight -= dy1;
  x2 += dx2;
  y2 += dy2;
  secondWidth -= dx2;
  secondHeight -= dy2;
  INTERSECT();
}

byte overlap(int x1, int y1, word firstShape, int x2, int y2, word secondShape)
{
  register int secondWidth, firstWidth;
  byte result, percent;
  int secondHeight, firstHeight;
  BOUNDS();
  (void)percent;
  INTERSECT();
}

#define XOR_BYTE(mask) GC(GC_BIT_MASK, mask); shift = *screenByte; *screenByte++ = shift
void invertPlanar(int x, int y, int extentX, int extentY, struct page *screen)
{
  register int column, width;
  byte *screenByte;
  byte shift, left, right;
  byte *base;
  word start, end, row, offset, top, bottom;
  base = screen->pixels;
  shift = x % PLANE_PIXELS;
  if (shift) left = ALL_BITS >> shift;
  else left = 0;
  shift = (x + extentX) % PLANE_PIXELS;
  if (shift) right = ALL_BITS << (BITS_PER_BYTE - shift);
  else right = 0;
  top = y;
  bottom = y + extentY;
  start = x / PLANE_PIXELS;
  end = (x + extentX) / PLANE_PIXELS;
  width = end - start + 1;
  if (left) --width;
  if (right) --width;
  if (width < 0) {
    width = 0;
    left &= right;
    right = 0;
  }
  SEQ(SEQ_MAP_MASK, ALL_PLANES);
  GC(GC_MODE, WRITE_CPU);
  GC(GC_ROTATE, ROP_XOR);
  GC(GC_ENABLE_SET_RESET, ALL_PLANES);
  GC(GC_SET_RESET, ALL_PLANES);
  for (row = top; row < bottom; ++row) {
    offset = row * PLANE_PITCH + start;
    screenByte = base + offset;
    if (left) { XOR_BYTE(left); }
    if (width) {
      for (column = 0; column < width; ++column) { XOR_BYTE(ALL_BITS); }
    }
    if (right) { XOR_BYTE(right); }
  }
}

void invertArea(int x, int y, int extentX, int extentY, struct page *screen)
{
  register int column;
  int offset;
  byte *screenByte, *odd, *even, *base;
  int row, top, bottom, start, end;
  if (planar) invertPlanar(x, y, extentX, extentY, screen);
  if (cga || hercules) {
    base = screen->pixels;
    start = x / CGA_PIXELS;
    end = extentX / CGA_PIXELS + start;
    top = y;
    bottom = y + extentY;
    even = base;
    odd = base + BANK_BYTES;
    for (row = top; row < bottom; ++row) {
      offset = row / CGA_BANKS;
      offset *= CGA_PITCH;
      offset += start;
      if (row % CGA_BANKS) screenByte = odd + offset;
      else screenByte = even + offset;
      for (column = start; column < end; ++column, ++screenByte) *screenByte ^= ALL_BITS;
    }
  }
  if (tandy) {
    base = screen->pixels;
    start = x / TANDY_PIXELS;
    end = extentX / TANDY_PIXELS + start;
    top = y;
    bottom = y + extentY;
    for (row = top; row < bottom; ++row) {
      offset = row & TANDY_BANK_MASK;
      offset <<= BANK_SHIFT;
      offset += row / TANDY_BANKS * TANDY_PITCH;
      offset += start;
      screenByte = base + offset;
      for (column = start; column < end; ++column, ++screenByte) *screenByte ^= ALL_BITS;
    }
  }
}

extern void linesPlanar(), linesVga(), linesCga(), linesTandy();
/* Convert pixel Y to an adapter-specific offset. CGA has two 8 KiB banks and
   Tandy has four. Each assembly routine wraps the displaced pixels. */
void rotateScanlines(word y, word count, struct page *screen)
{
  register word offset, mode;
  byte *screenByte, *odd, *even, *base;
  if (planar) {
    base = screen->pixels;
    offset = y * PLANE_PITCH;
    screenByte = base + offset;
    linesPlanar(SEG(screenByte), OFF(screenByte), count);
    return;
  }
  if (packed) {
    base = screen->pixels;
    offset = y * SCREEN_WIDTH;
    screenByte = base + offset;
    linesVga(SEG(screenByte), OFF(screenByte), count);
  }
  if (cga || hercules) {
    base = screen->pixels;
    even = base;
    odd = base + BANK_BYTES;
    offset = y >> 1;
    offset *= CGA_PITCH;
    mode = y & 1;
    if (!mode) screenByte = even + offset;
    else screenByte = odd + offset;
    linesCga(SEG(screenByte), OFF(screenByte), count, mode);
    return;
  }
  if (tandy) {
    base = screen->pixels;
    mode = y & TANDY_BANK_MASK;
    offset = mode;
    offset <<= BANK_SHIFT;
    offset += (y >> TANDY_ROW_SHIFT) * TANDY_PITCH;
    screenByte = base + offset;
    linesTandy(SEG(screenByte), OFF(screenByte), count, mode);
  }
}

extern void interleaveTandy();

#define MASK_PAIR(hi, lo) \
  if (mask & hi) *dst = HIGH_NIBBLE; else *dst = 0; \
  if (mask & lo) *dst++ |= LOW_NIBBLE

void convertTandy(byte *src, byte *dst, dword length)
{
  byte mask, *saved;
  dword groupOffset;
  while (length % MASKED_PLANES) length++;
  saved = src;
  for (groupOffset = 0; groupOffset < length; groupOffset += MASKED_PLANES) {
    interleaveTandy(dst, src+groupOffset+1, src+groupOffset+2,
        src+groupOffset+3, src+groupOffset+4, 1);
    dst += TANDY_GROUP_BYTES;
  }
  src = saved;
  for (groupOffset = 0; groupOffset < length; groupOffset += MASKED_PLANES) {
    mask = src[groupOffset] ^ ALL_BITS;
    MASK_PAIR(128, 64);
    MASK_PAIR(32, 16);
    MASK_PAIR(8, 4);
    MASK_PAIR(2, 1);
  }
}

/* Gather two pixels at a time from the four planes. The left pixel occupies
   the high nibble and the right pixel the low nibble. */
void interleaveTandy(byte *dst, byte *plane0, byte *plane1,
    byte *plane2, byte *plane3, register word count)
{
  register word pixelBit;
  byte pixel, bits0, bits1, bits2, bits3, bit;
  while (count--) {
    bits0 = *plane0++;
    bits1 = *plane1++;
    bits2 = *plane2++;
    bits3 = *plane3++;
    for (pixelBit = 0; pixelBit < PLANE_PIXELS; pixelBit += TANDY_PIXELS) {
      bit = 1 << (7 - pixelBit);
      if (bits0 & bit) pixel = 16;
      else pixel = 0;
      if (bits1 & bit) pixel |= 32;
      if (bits2 & bit) pixel |= 64;
      if (bits3 & bit) pixel |= 128;
      bit = 1 << (6 - pixelBit);
      if (bits0 & bit) pixel |= 1;
      if (bits1 & bit) pixel |= 2;
      if (bits2 & bit) pixel |= 4;
      if (bits3 & bit) pixel |= 8;
      *dst++ = pixel;
    }
  }
}

void convertPacked(byte *src, byte *dst, dword length)
{
  register word bit, bitIndex;
  byte mask, bits0, bits1, bits2, bits3, pixel, *saved;
  dword groupOffset;
  while (length % MASKED_PLANES) length++;
  saved = src;
  for (groupOffset = 0; groupOffset < length; groupOffset += MASKED_PLANES) {
    mask = src[groupOffset];
    bits0 = src[groupOffset+1];
    bits1 = src[groupOffset+2];
    bits2 = src[groupOffset+3];
    bits3 = src[groupOffset+4];
    for (bitIndex = 0; bitIndex < PLANE_PIXELS; ++bitIndex) {
      bit = FIRST_BIT >> bitIndex;
      if (bit & mask) pixel = SPRITE_OPAQUE;
      else pixel = 0;
      if (bit & bits0) pixel |= 1;
      if (bit & bits1) pixel |= 2;
      if (bit & bits2) pixel |= 4;
      if (bit & bits3) pixel |= 8;
      *dst++ = pixel;
    }
  }
  (void)saved;
}

void copyBytes(byte *src, byte *dst, register word count)
{
  while (count--) *dst++ = *src++;
}

#define NEXT_CGA_ROW() \
  if (odd) { odd = 0; src -= CGA_WRAP; dst -= CGA_WRAP; } \
  else { odd = 1; src += BANK_BYTES; dst += BANK_BYTES; }

void scrollPage(word direction)
{
  register word rowIndex, odd;
  byte *src, *dst;
  copyPage(&page3, &page2, 0);
  src = page2.pixels;
  dst = page3.pixels;
  if (planar) {
    GC(GC_MODE, WRITE_CPU);
    GC(GC_ENABLE_SET_RESET, ALL_PLANES);
    GC(GC_SET_RESET, NO_PLANES);
    GC(GC_ROTATE, ROP_COPY);
    GC(GC_BIT_MASK, ALL_BITS);
    SEQ(SEQ_MAP_MASK, ALL_PLANES);
    GC(GC_MODE, WRITE_LATCH);
    src += PLANE_SCROLL_START;
    dst += PLANE_SCROLL_START;
    if (!direction) {
      for (rowIndex = 0; rowIndex < SCROLL_ROWS; ++rowIndex) {
        copyBytes(src + PLANE_SCROLL_BYTES, dst, PLANE_KEEP);
        copyBytes(src, dst + PLANE_KEEP, PLANE_SCROLL_BYTES);
        src += PLANE_PITCH;
        dst += PLANE_PITCH;
      }
    } else {
      for (rowIndex = 0; rowIndex < SCROLL_ROWS; ++rowIndex) {
        copyBytes(src + PLANE_KEEP, dst, PLANE_SCROLL_BYTES);
        copyBytes(src, dst + PLANE_SCROLL_BYTES, PLANE_KEEP);
        src += PLANE_PITCH;
        dst += PLANE_PITCH;
      }
    }
  }
  if (cga || hercules) {
    src += CGA_SCROLL_START;
    dst += CGA_SCROLL_START;
    odd = 1;
    if (!direction) {
      for (rowIndex = 0; rowIndex < SCROLL_ROWS; ++rowIndex) {
        movmem(src + CGA_SCROLL_BYTES, dst, CGA_KEEP);
        movmem(src, dst + CGA_KEEP, CGA_SCROLL_BYTES);
        NEXT_CGA_ROW();
      }
    } else {
      for (rowIndex = 0; rowIndex < SCROLL_ROWS; ++rowIndex) {
        movmem(src + CGA_KEEP, dst, CGA_SCROLL_BYTES);
        movmem(src, dst + CGA_SCROLL_BYTES, CGA_KEEP);
        NEXT_CGA_ROW();
      }
    }
  }
}
