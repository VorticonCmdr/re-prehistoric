#include "display.h"
#include "dialog.h"

enum {
  OUTER_INSET = 2, INNER_INSET = 4, OUTER_MARGINS = 4, INNER_MARGINS = 8
};
enum {
  BORDER_INK = 12, CGA_BORDER_INK = 2, RESOURCE_LIMIT = 1000, BOX_INSET = 8,
  BOX_MARGINS = 16, FIRST_GLYPH = 32, ALT_FONT_BIAS = 64, WORD_CAPACITY = 100,
  CARRIAGE_RETURN = 13, FONT_HEIGHT = 8
};
#define FIRST_DECIMAL_PLACE 1000000000UL

/* Indexed strings, dialog boxes and bitmap text. */
#include "levels.h"

extern word *stringOffsets;
extern char *stringPool, lineBreak[], lastChar[];
extern word resourceIndex, pageIndex;
extern byte boxCount, packed;
extern int textLeft, textRight;
extern struct page *activePage;
struct box {
  int x, y, width, height, column, row;
};
extern struct box *dialogBoxes;
extern void setInk(word, struct page *), setPaper(word, struct page *);
extern void setTransparent(word, struct page *);
extern int drawGlyph(int, int, int, struct page *);
extern void waitInput(void);
#include "shape.h"

static char *lookup(word id)
{
  register word offset;
  char *text;
  offset = stringOffsets[id];
  text = stringPool + offset;
  return text;
}

byte openBox(x, y, size, color, center)
int x, y;
byte size, color, center;
{
  register int width, height;
  byte border;
  if (!packed) {
    if (planar || tandy) {
      if (color == 1) color = COLOR_MASK;
      else color &= COLOR_MASK;
    } else {
      if (color == 1) color = CGA_COLOR_MASK;
      else color &= CGA_COLOR_MASK;
    }
  }
  /* Dialog dimensions are pixel pairs in the order of the resource IDs. */
  if (size == BOX_BANNER) { width = 256; height = 64; resourceIndex = 0; }
  if (size == BOX_TALL) { width = 216; height = 176; resourceIndex = 0; }
  if (size == BOX_MEDIUM) { width = 164; height = 139; }
  if (size == BOX_SMALL) { width = 95; height = 62; }
  if (size == BOX_NARROW) { width = 126; height = 167; }
  if (size == BOX_SHORT) { width = 105; height = 69; }
  if (size == BOX_WIDE) { width = 210; height = 133; }
  if (center == CENTER_X || center == CENTER_BOTH) x = (SCREEN_WIDTH - width) / 2;
  if (center == CENTER_Y || center == CENTER_BOTH) y = (SCREEN_ROWS - height) / 2;
  if (!resourceIndex) {
    paintRect(x, y, width, height, 0, activePage);
    if (!packed) {
      if (planar || tandy) border = BORDER_INK;
      else border = CGA_BORDER_INK;
    }
    paintRect(x + OUTER_INSET, y + OUTER_INSET, width - OUTER_MARGINS, height - OUTER_MARGINS,
        border, activePage);
    paintRect(x + INNER_INSET, y + INNER_INSET, width - INNER_MARGINS, height - INNER_MARGINS,
        color, activePage);
  } else if (resourceIndex < RESOURCE_LIMIT)
    drawSprite(x, y, resourceIndex, 0, activePage);
  dialogBoxes[boxCount].x = x + BOX_INSET;
  dialogBoxes[boxCount].y = y + BOX_INSET;
  dialogBoxes[boxCount].width = width - BOX_MARGINS;
  dialogBoxes[boxCount].height = height - BOX_MARGINS;
  dialogBoxes[boxCount].column = 0;
  dialogBoxes[boxCount].row = 0;
  resourceIndex = 0;
  lastChar[boxCount] = 0;
  ++boxCount;
  return boxCount - 1;
}

void saveDialog(void)
{
  copyPage(&page0, &page2, 0);
  copyPage(&page0, activePage, 0);
  boxCount = 0;
}

void closeDialog(void)
{
  copyPage(&page2, &page0, 0);
}

void showDialog(void)
{
  copyPage(activePage, &page0, 0);
}

static int textWidth(text, font)
char *text;
byte font;
{
  register int width, base;
  width = 0;
  if (!font) base = FIRST_GLYPH;
  else base = -ALT_FONT_BIAS;
  while (*text) {
    width += shapes[*text - base].width;
    ++text;
  }
  return width;
}

static int stringWidth(id, font)
word id;
byte font;
{
  register int width;
  char *text;
  text = lookup(id);
  width = textWidth(text, font);
  return width;
}

#define LIMIT_COLOR() \
  if (!packed) { \
    if (planar || tandy) color %= PALETTE_SIZE; \
    else color %= CGA_COLORS; \
  }

void drawCaption(x, y, text, color, font, screen)
int x, y;
char *text;
byte color, font;
struct page *screen;
{
  register int left, base;
  int top;
  LIMIT_COLOR();
  setInk(color, screen);
  setTransparent(1, screen);
  left = x;
  top = y;
  if (!font) base = FIRST_GLYPH;
  else base = -ALT_FONT_BIAS;
  while (*text)
    left += drawGlyph(left, top, *text++ - base, screen);
}

static void drawString(x, y, id, color, font, screen)
int x, y;
word id;
byte color, font;
struct page *screen;
{
  char *text;
  LIMIT_COLOR();
  text = lookup(id);
  drawCaption(x, y, text, color, font, screen);
}

#define OPAQUE(source) \
  register int left, base; \
  char *text; \
  int top; \
  if (!packed) { \
    if (planar || tandy) { color %= PALETTE_SIZE; background %= PALETTE_SIZE; } \
    else { color %= CGA_COLORS; background %= CGA_COLORS; } \
  } \
  text = source; \
  setInk(color, screen); \
  setPaper(background, screen); \
  setTransparent(0, screen); \
  left = x; \
  top = y; \
  if (!font) base = FIRST_GLYPH; \
  else base = -ALT_FONT_BIAS; \
  while (*text) left += drawGlyph(left, top, *text++ - base, screen)

void opaqueString(int x, int y, word id, byte color, byte background,
                  byte font, struct page *screen)
{
  OPAQUE(lookup(id));
}

void drawOpaqueText(int x, int y, char *source, byte color, byte background,
              byte font, struct page *screen)
{
  OPAQUE(source);
}

/* Build a word plus its trailing space, then advance by glyph widths rather
   than character count. Remember the final character across calls. */
static void wrapText(box, text)
byte box;
char *text;
{
  register int width, x;
  char part[WORD_CAPACITY];
  int y;
  byte partLength;
  if (lastChar[box] == ' ')
    while (*text == ' ') ++text;
  while (*text) {
    partLength = 0;
    while (*text != ' ' && *text && *text != CARRIAGE_RETURN) {
      part[partLength] = *text;
      ++text;
      ++partLength;
    }
    if (*text == ' ') {
      part[partLength] = *text;
      ++text;
      ++partLength;
    }
    if (partLength) lastChar[box] = part[partLength - 1];
    part[partLength] = 0;
    if (part[0]) {
      width = textWidth(part, 0);
      if (dialogBoxes[box].column + width > dialogBoxes[box].width) {
        dialogBoxes[box].column = 0;
        dialogBoxes[box].row += FONT_HEIGHT;
      }
      x = dialogBoxes[box].x + dialogBoxes[box].column;
      y = dialogBoxes[box].y + dialogBoxes[box].row;
      drawCaption(x, y + FONT_HEIGHT, part, pageIndex, 0, activePage);
      dialogBoxes[box].column += width;
    }
    if (*text == CARRIAGE_RETURN) {
      lastChar[box] = 0;
      ++text;
      dialogBoxes[box].column = 0;
      dialogBoxes[box].row += FONT_HEIGHT;
    }
  }
}

void wrapString(byte box, word id)
{
  char *text;
  text = lookup(id);
  wrapText(box, text);
}

static void boxText(box, text)
byte box;
char *text;
{
  register int boxWidth, boxHeight;
  int x, y, width;
  x = dialogBoxes[box].x;
  y = dialogBoxes[box].y;
  boxWidth = dialogBoxes[box].width;
  boxHeight = dialogBoxes[box].height;
  width = textWidth(text, 0);
  if (width < boxWidth) {
    boxWidth = (boxWidth - width) / 2;
    boxHeight = (boxHeight - FONT_HEIGHT) / 2;
    drawCaption(x + boxWidth, y + boxHeight + FONT_HEIGHT, text, pageIndex, 0, activePage);
  } else {
    wrapText(box, lineBreak);
    wrapText(box, text);
  }
}

void boxString(box, id)
byte box;
word id;
{
  char *text;
  text = lookup(id);
  boxText(box, text);
}

void formatNumber(char *text, unsigned long value)
{
  unsigned long divisor, digit;
  byte started;
  divisor = FIRST_DECIMAL_PLACE;
  started = 0;
  if (!value) {
    *text = '0';
    ++text;
  }
  while (divisor) {
    digit = value / divisor;
    if (digit) {
      *text = '0' + digit;
      ++text;
      started = 1;
    } else if (started) {
      *text = '0';
      ++text;
    }
    value -= digit * divisor;
    divisor /= 10;
  }
  *text = 0;
}

void formatInt(char *text, int number)
{
  formatNumber(text, number);
}

void appendString(char *dest, char *src)
{
  while (*dest) ++dest;
  while (*src) {
    *dest = *src;
    ++src;
    ++dest;
  }
  *dest = 0;
}

void alertBox(word id)
{
  byte box, old;
  old = pageIndex;
  pageIndex = 0;
  saveDialog();
  box = openBox(0, 0, BOX_BANNER, COLOR_MASK, CENTER_BOTH);
  boxString(box, id);
  showDialog();
  waitInput();
  closeDialog();
  pageIndex = old;
}

void centerString(word id, int x, int y, struct page *screen)
{
  register int left, width;
  width = stringWidth(id, 0);
  left = x;
  left -= width / 2;
  drawString(left, y + FONT_HEIGHT, id, pageIndex, 0, screen);
  textLeft = left;
  textRight = left + width;
}

void centerText(char *text, int x, int y, struct page *screen)
{
  register int left, width;
  width = textWidth(text, 0);
  left = x;
  left -= width / 2;
  drawCaption(left, y + FONT_HEIGHT, text, pageIndex, 0, screen);
  textLeft = left;
  textRight = left + width;
}
