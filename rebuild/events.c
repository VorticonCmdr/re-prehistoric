#include "display.h"
#include "input.h"

enum {
  STICK_SCALE_SHIFT = 2, CHORD_CTRL = 1, CHORD_CTRL_ALT = 2, PLANE_CURSOR_BYTES = 2
};
enum {
  STOP_REQUEST = 2, STICK_MAX = 3, STICK_THRESHOLD = 2, STICK_FIRE = 1,
  STICK_SECOND = 2, MOUSE_WEST = 310, MOUSE_EAST = 330, MOUSE_NORTH = 90,
  MOUSE_SOUTH = 110, CURSOR_MAX_X = 307, CURSOR_LIMIT_X = 308, CLICK_INSIDE = 2,
  POLLS_PER_SEC = 50, POLL_MS = 20, FULL_VOLUME = 127
};
enum {
  CGA_CURSOR_BYTES = 3, CGA_CURSOR_SIZE = 36, TANDY_CURSOR_BYTES = 8,
  TANDY_CURSOR_SIZE = 96
};

extern unsigned char exitRequested, voiceRequest;
extern void shutdownGame(void);
extern void stopVoice(void);

/* Handle deferred shutdown and sound requests outside the interrupt
   routines. */
void pollEvents(void)
{
  if (exitRequested)
    shutdownGame();
  if (voiceRequest) {
    if (voiceRequest == STOP_REQUEST)
      stopVoice();
    voiceRequest = 0;
  }
}

typedef unsigned char byte;
typedef unsigned word;
#include "page.h"

#include "bios.h"
typedef void interrupt (*handler)(void);
extern handler getvect(int);
extern void *savedKeyboard, *savedTimer, *savedError;
extern void setvect(int, handler);
extern void interrupt criticalError(void);
extern void reboot(void);
extern byte __inportb__(int);
extern void __outportb__(int, byte);
extern struct regs biosIn, biosOut, mouseIn, mouseOut;
extern word ticks, joystickNumber, buttons;
extern int cursorX, cursorY, oldX, oldY, centerX, centerY, speed[];
extern int lastAxisX, lastAxisY, axisX, axisY;
extern byte joystick, mouse, joystickActive, mouseActive, recenter, ignoreMouse;
extern byte inputLeft, inputRight, inputUp, inputDown, stepSize, visible;
extern byte west, east, north, south, primary, secondary;
extern byte key, rebootChordStep, releasedKeyLatch, scanF2, scanF3, scanF10, f10Down;
extern byte soundEnabled, musicEnabled;
extern int masterVolume;
extern void readAxes(word), delay(word), waitRetrace(void);
extern int joystickX(void), joystickY(void);
extern byte joystickButton(word, word);
extern void saveUnder(int,int), drawCursor(int,int), restoreUnder(int,int);
extern struct page page0, page1, page2, page3, page4;
extern void clearPage(word, struct page *);

/* Sample on alternating ticks. Both axes have four cursor speeds,
   but only the largest deflection sets a game direction flag. */
void interrupt inputIsr(void)
{
  register int speedIndex, scale;
  int x, y;
  ++ticks;
  if (joystickActive) {
    if (ticks & 1) {
      readAxes(joystickNumber);
      x = joystickX();
      y = joystickY();
    } else {
      x = lastAxisX;
      y = lastAxisY;
    }
    lastAxisX = x;
    lastAxisY = y;
    scale = centerX >> STICK_SCALE_SHIFT;
    if (!scale) scale = 1;
    if (x > centerX) {
      speedIndex = (x - centerX) / scale;
      if (speedIndex > STICK_MAX) speedIndex = STICK_MAX;
      cursorX += speed[speedIndex];
      if (speedIndex > STICK_THRESHOLD) inputRight = 1;
      else inputRight = 0;
      inputLeft = 0;
    } else {
      speedIndex = (centerX - x) / scale;
      if (speedIndex > STICK_MAX) speedIndex = STICK_MAX;
      cursorX -= speed[speedIndex];
      if (speedIndex > STICK_THRESHOLD) inputLeft = 1;
      else inputLeft = 0;
      inputRight = 0;
    }
    scale = centerY >> STICK_SCALE_SHIFT;
    if (!scale) scale = 1;
    if (y > centerY) {
      speedIndex = (y - centerY) / scale;
      if (speedIndex > STICK_MAX) speedIndex = STICK_MAX;
      cursorY += speed[speedIndex];
      if (speedIndex > STICK_THRESHOLD) inputDown = 1;
      else inputDown = 0;
      inputUp = 0;
    } else {
      speedIndex = (centerY - y) / scale;
      if (speedIndex > STICK_MAX) speedIndex = STICK_MAX;
      cursorY -= speed[speedIndex];
      if (speedIndex > STICK_THRESHOLD) inputUp = 1;
      else inputUp = 0;
      inputDown = 0;
    }
  }
  if (mouse) {
    mouseIn.ax = MOUSE_POLL;
    int86(INT_MOUSE, &mouseIn, &mouseOut);
    if (mouseActive) {
      cursorX = mouseOut.cx >> 1;
      cursorY = mouseOut.dx;
    }
    buttons = mouseOut.bx;
  }
  if (!mouseActive && !joystickActive) {
    if (west) cursorX -= stepSize;
    else if (east) cursorX += stepSize;
    if (north) cursorY -= stepSize;
    else if (south) cursorY += stepSize;
  }
  if (cursorX < 0) cursorX = 0;
  if (cursorX > CURSOR_MAX_X) cursorX = CURSOR_MAX_X;
  if (cursorY < 0) cursorY = 0;
  if (cursorY > LAST_Y) cursorY = LAST_Y;
}

/* The BIOS timer advances the frame clock. For mouse control, motion outside
   the dead zone becomes directional input until the next recenter. */
void interrupt gameTimer(void)
{
  register word x, y;
  ++ticks;
  if (mouse) {
    mouseIn.ax = MOUSE_POLL;
    int86(INT_MOUSE, &mouseIn, &mouseOut);
    buttons = mouseOut.bx;
    if (mouseActive) {
      x = mouseOut.cx;
      y = mouseOut.dx;
      inputRight = inputLeft = inputDown = inputUp = 0;
      if (x > MOUSE_EAST) inputRight = 1;
      else if (x < MOUSE_WEST) inputLeft = 1;
      if (y > MOUSE_SOUTH) inputDown = 1;
      else if (y < MOUSE_NORTH) inputUp = 1;
      if (recenter) {
        recenter = 0;
        mouseIn.ax = MOUSE_MOVE;
        mouseIn.cx = MOUSE_CENTER_X;
        mouseIn.dx = MID_Y;
        int86(INT_MOUSE, &mouseIn, &mouseOut);
      }
    }
  }
}

void initMouse(void)
{
  biosIn.ax = MOUSE_X_RANGE;
  biosIn.cx = 0;
  biosIn.dx = MOUSE_X_LIMIT;
  int86(INT_MOUSE, &biosIn, &biosOut);
  biosIn.ax = MOUSE_Y_RANGE;
  biosIn.cx = 0;
  biosIn.dx = SCREEN_ROWS;
  int86(INT_MOUSE, &biosIn, &biosOut);
}

void showCursor(void)
{
  if (!visible) {
    setvect(INT_TICK, inputIsr);
    oldX = cursorX;
    oldY = cursorY;
    saveUnder(oldX, oldY);
    drawCursor(oldX, oldY);
    visible = 1;
  }
}

void removeCursor(void)
{
  if (visible) {
    setvect(INT_TICK, gameTimer);
    restoreUnder(oldX, oldY);
    visible = 0;
  }
}

void moveCursor(void)
{
  if (visible && (oldX != cursorX || oldY != cursorY)) {
    restoreUnder(oldX, oldY);
    oldX = cursorX;
    oldY = cursorY;
    saveUnder(oldX, oldY);
    drawCursor(oldX, oldY);
  }
}

byte fireButton(void)
{
  byte pressed;
  pollEvents();
  moveCursor();
  if (joystick) {
    pressed = joystickButton(STICK_FIRE, joystickNumber);
    if (pressed) {
      primary = joystickActive = 1;
      mouseActive = buttons = 0;
      south = north = west = east = 0;
    } else if (joystickActive) primary = 0;
  }
  if (mouse && !ignoreMouse) {
    pressed = (byte)buttons & MOUSE_LEFT;
    if (pressed) {
      if (!mouseActive) {
        biosIn.ax = MOUSE_MOVE;
        biosIn.cx = cursorX << 1;
        biosIn.dx = cursorY;
        int86(INT_MOUSE, &biosIn, &biosOut);
        south = north = west = east = 0;
      }
      mouseActive = primary = 1;
      joystickActive = 0;
    } else if (mouseActive) primary = 0;
  }
  return primary;
}

byte secondButton(void)
{
  byte pressed;
  pollEvents();
  moveCursor();
  if (joystick) {
    pressed = joystickButton(STICK_SECOND, joystickNumber);
    if (pressed) {
      joystickActive = secondary = 1;
      mouseActive = buttons = 0;
      south = north = west = east = 0;
    } else if (joystickActive) secondary = 0;
  }
  if (mouse && !ignoreMouse) {
    pressed = (byte)buttons & MOUSE_RIGHT;
    if (pressed) {
      if (!mouseActive) {
        biosIn.ax = MOUSE_MOVE;
        biosIn.cx = cursorX << 1;
        biosIn.dx = cursorY;
        int86(INT_MOUSE, &biosIn, &biosOut);
        south = north = west = east = 0;
      }
      mouseActive = secondary = 1;
      joystickActive = 0;
    } else if (mouseActive) secondary = 0;
  }
  return secondary;
}

int getCursorX(void)
{
  pollEvents();
  moveCursor();
  return cursorX;
}

int getCursorY(void)
{
  pollEvents();
  moveCursor();
  return cursorY;
}

byte clickIn(int left, int top, int right, int bottom)
{
  register int x, y;
  byte hit;
  hit = 0;
  x = getCursorX();
  y = getCursorY();
  hit = fireButton();
  if (x >= left && x < right && y >= top && y < bottom && hit) hit = CLICK_INSIDE;
  return hit;
}

void waitScreen(byte seconds)
{
  register word count;
  count = seconds * POLLS_PER_SEC;
  while (fireButton()) {}
  while (count-- && !fireButton()) delay(POLL_MS);
}

void waitInput(void)
{
  while (fireButton()) {}
  while (!fireButton()) {}
  while (fireButton()) {}
  waitRetrace();
}

/* Use half and one and a half times the calibrated center as joystick
   thresholds. Visible menus use the device as a pointer instead. */
void readControls(void)
{
  register int x, y;
  byte button;
  button = fireButton();
  if (joystickActive && !visible) {
    readAxes(joystickNumber);
    x = joystickX();
    y = joystickY();
    axisX = x;
    axisY = y;
    inputLeft = inputRight = inputUp = inputDown = 0;
    if ((centerX >> 1) > x) inputLeft = 1;
    else if ((centerX >> 1) + centerX < x) inputRight = 1;
    if ((centerY >> 1) > y) inputUp = 1;
    else if ((centerY >> 1) + centerY < y) inputDown = 1;
  }
  if (mouseActive) recenter = 1;
  (void)button;
}

/* Bit 7 distinguishes break from make codes. Keep opposite directions
   mutually exclusive and acknowledge both the keyboard and the interrupt
   controller. */
void interrupt keyboardIsr(void)
{
  byte port, moved;
  key = __inportb__(KEY_DATA);
  port = __inportb__(SYSTEM_PORT);
  if (key & KEY_BREAK) rebootChordStep = releasedKeyLatch = 0;
  if (key == 1) exitRequested = 1;
  if (!rebootChordStep && key == SCAN_CTRL) ++rebootChordStep;
  if (rebootChordStep == CHORD_CTRL && key == SCAN_ALT) ++rebootChordStep;
  if (rebootChordStep == CHORD_CTRL_ALT && key == SCAN_DELETE) reboot();
  moved = 0;
  if (key == scanF10) f10Down = 1;
  else f10Down = 0;

  if (key == SCAN_LEFT || key == SCAN_ALT_LEFT) {
    inputLeft = west = moved = 1;
    inputRight = east = 0;
  }
  if (key == BREAK_LEFT || key == BREAK_ALT_LEFT) inputLeft = west = 0;
  if (key == SCAN_RIGHT || key == SCAN_ALT_RIGHT) {
    inputRight = east = moved = 1;
    inputLeft = west = 0;
  }
  if (key == BREAK_RIGHT || key == BREAK_ALT_RIGHT) inputRight = east = 0;
  if (key == SCAN_UP || key == SCAN_ALT_UP) {
    inputUp = north = moved = 1;
    inputDown = south = 0;
  }
  if (key == BREAK_UP || key == BREAK_ALT_UP) inputUp = north = 0;
  if (key == SCAN_DOWN || key == SCAN_ALT_DOWN) {
    inputDown = south = moved = 1;
    inputUp = north = 0;
  }
  if (key == BREAK_DOWN || key == BREAK_ALT_DOWN) inputDown = south = 0;

  if (key == SCAN_SPACE || key == SCAN_ALT_FIRE) {
    primary = 1;
    joystickActive = mouseActive = buttons = 0;
  }
  if (key == BREAK_SPACE || key == BREAK_ALT_FIRE) primary = 0;
  if (key == SCAN_MOUSE_FIRE) {
    mouseActive = primary = 1;
    joystickActive = 0;
  }
  if (key == BREAK_MOUSE_FIRE) primary = 0;
  if (key == SCAN_LSHIFT || key == SCAN_ALT_SECOND) {
    secondary = 1;
    joystickActive = mouseActive = buttons = 0;
  }
  if (key == BREAK_LSHIFT || key == BREAK_ALT_SECOND) secondary = 0;
  if (key == SCAN_MOUSE_SECOND) {
    mouseActive = secondary = 1;
    joystickActive = 0;
  }
  if (key == BREAK_MOUSE_SECOND) secondary = 0;
  if (visible) {
    if (key == SCAN_LSHIFT || key == SCAN_RSHIFT) stepSize = 1;
    if (key == BREAK_LSHIFT || key == BREAK_RSHIFT) stepSize = NORMAL_STEP;
  }
  if (key == scanF2) {
    soundEnabled ^= 1;
    if (soundEnabled) masterVolume = FULL_VOLUME;
    else masterVolume = 0;
  }
  if (key == scanF3) musicEnabled ^= 1;
  __outportb__(SYSTEM_PORT, port | KEY_ACK);
  __outportb__(SYSTEM_PORT, port);
  __outportb__(PIC_COMMAND, PIC_EOI);
  if (moved) joystickActive = mouseActive = buttons = 0;
}

void interrupt diskFailure(void)
{
  register word color;
  color = 0;
  for (;;) {
    clearPage(color, &page0);
    ++color;
    color &= COLOR_MASK;
  }
}

/* Save the keyboard, BIOS timer callback and DOS critical-error vectors. The
   music driver hooks IRQ0 separately in timer.asm. */
void installInterrupts(void)
{
  savedKeyboard = (void *)getvect(INT_KEYBOARD);
  savedTimer = (void *)getvect(INT_TICK);
  savedError = (void *)getvect(INT_CRITICAL);
  rebootChordStep = releasedKeyLatch = exitRequested = 0;
  inputRight = inputLeft = inputUp = inputDown = 0;
  south = north = west = east = 0;
  setvect(INT_KEYBOARD, keyboardIsr);
  setvect(INT_TICK, gameTimer);
  setvect(INT_CRITICAL, criticalError);
}

void restoreInterrupts(void)
{
  setvect(INT_KEYBOARD, (handler)savedKeyboard);
  setvect(INT_TICK, (handler)savedTimer);
  setvect(INT_CRITICAL, (handler)savedError);
}

extern byte *cursor, *cursorSave, displayPage, planar, cga, hercules, tandy, packed;
extern void blitPlanarSprite(), savePlanar(), restorePlanar();
extern void saveCga(), saveTandy(), savePacked();
extern void shiftCgaSprite(), shiftTandySprite(),
    blitCgaSprite(), cursorTandyBlit(), blitVgaSprite();
extern void restoreCga(), restoreTandy(), restorePacked(), handleInput(void);

#define OFF(pointer) ((word)(pointer))
#define SEG(pointer) ((word)((unsigned long)(pointer) >> 16))
#define CURSOR_PAGE() \
  switch (displayPage) { \
    case 1: screen = &page1; break; \
    case 2: screen = &page2; break; \
    case 3: screen = &page3; break; \
    case 4: screen = &page4; break; \
    default: screen = &page0; \
  } \
  base = screen->pixels
#define CLIP() height = SCREEN_ROWS - y; if (height > CURSOR_ROWS) height = CURSOR_ROWS

void planarPointer(register int x, int y)
{
  register word height;
  byte *src, *base;
  byte shift, reverse;
  word srcSegment, srcOffset, dstSegment, dstOffset, offset, mask, mode, width;
  struct page *screen;
  if (x >= CURSOR_LIMIT_X || y >= SCREEN_ROWS || x < 0 || y < 0) return;
  src = cursor;
  width = PLANE_CURSOR_BYTES;
  CLIP();
  mode = 0;
  CURSOR_PAGE();
  shift = x % PLANE_PIXELS;
  if (!shift) reverse = 0;
  else reverse = 8 - shift;
  mask = (reverse << 8) + shift;
  offset = y * PLANE_PITCH + x / PLANE_PIXELS;
  base = base + offset;
  srcOffset = OFF(src);
  srcSegment = SEG(src);
  dstOffset = OFF(base);
  dstSegment = SEG(base);
  blitPlanarSprite(mode, mask, width, height, srcSegment, srcOffset, dstSegment, dstOffset);
}

void savePlaneArea(int x, int y)
{
  register word height, srcOffset;
  byte *base, *dst;
  word srcSegment, dstOffset, dstSegment, offset;
  struct page *screen;
  CLIP();
  CURSOR_PAGE();
  offset = y * PLANE_PITCH + x / PLANE_PIXELS;
  base = base + offset;
  dst = cursorSave;
  srcOffset = OFF(base);
  srcSegment = SEG(base);
  dstOffset = OFF(dst);
  dstSegment = SEG(dst);
  savePlanar(srcSegment, srcOffset, dstSegment, dstOffset, height);
}

void restorePlaneArea(int x, int y)
{
  register word height, srcOffset;
  byte *src, *base;
  word srcSegment, dstOffset, dstSegment, offset;
  struct page *screen;
  CLIP();
  CURSOR_PAGE();
  offset = y * PLANE_PITCH + x / PLANE_PIXELS;
  base = base + offset;
  src = cursorSave;
  srcOffset = OFF(src);
  srcSegment = SEG(src);
  dstOffset = OFF(base);
  dstSegment = SEG(base);
  restorePlanar(srcSegment, srcOffset, dstSegment, dstOffset, height);
}

#define SAVE_AREA(fn, bank) \
  dstSegment = SEG(cursorSave); dstOffset = OFF(cursorSave); \
  srcSegment = SEG(base); srcOffset = OFF(base); \
  fn(bank, srcSegment, srcOffset, dstSegment, dstOffset, height)

/* Capture the background before drawing a software pointer. The matching
   restore path uses the same bank and row calculations. */
void saveUnder(int x, int y)
{
  register word height;
  word offset;
  byte *base;
  word srcSegment, srcOffset, dstSegment, dstOffset, mode, col;
  struct page *screen;
  if (planar) savePlaneArea(x, y);
  if (cga || hercules) {
    CLIP();
    col = x / CGA_PIXELS;
    offset = y / CGA_BANKS;
    offset *= CGA_PITCH;
    offset += col;
    CURSOR_PAGE();
    if (y % CGA_BANKS) {
      base = base + (offset + BANK_BYTES);
      mode = 0;
    } else {
      base = base + offset;
      mode = CGA_PITCH;
    }
    SAVE_AREA(saveCga, mode);
  }
  if (tandy) {
    CLIP();
    col = x / TANDY_PIXELS;
    offset = y & TANDY_BANK_MASK;
    offset <<= BANK_SHIFT;
    offset += y / TANDY_BANKS * TANDY_PITCH;
    offset += col;
    CURSOR_PAGE();
    base = base + offset;
    mode = y & TANDY_BANK_MASK;
    SAVE_AREA(saveTandy, mode);
  }
  if (packed) {
    CLIP();
    offset = y * SCREEN_WIDTH;
    offset += x;
    CURSOR_PAGE();
    base = base + offset;
    SAVE_AREA(savePacked, 0);
  }
}

#define CGA_OFFSET (((y & 1) << BANK_SHIFT) + y / CGA_BANKS * CGA_PITCH + x / CGA_PIXELS)
#define TANDY_OFFSET (((y & TANDY_BANK_MASK) << BANK_SHIFT) + y / TANDY_BANKS * TANDY_PITCH + x / TANDY_PIXELS)
#define CGA_BANK() if (hercules) mode = y % CGA_BANKS + MONO_BANK_FLAG; else mode = (y & 1) ^ 1
#define GET_CURSOR() \
  CURSOR_PAGE(); src = cursor; srcSegment = SEG(src); srcOffset = OFF(src)
#define DRAW_POINTER(shifted, aligned) \
  dstSegment = SEG(dst); dstOffset = OFF(dst); \
  if (shift) shifted(mode, width, size, height, shift, dstSegment, \
      dstOffset, srcSegment, srcOffset, 1, 1, 0); \
  else aligned(mode, width, size, height, dstSegment, dstOffset, srcSegment, srcOffset, 0)

void drawCursor(int x, register int y)
{
  register word height;
  byte *src, *dst, *base;
  word srcSegment, srcOffset, dstSegment, dstOffset, shift, mode, size, offset, width;
  struct page *screen;
  if (planar) planarPointer(x, y);
  if (cga || hercules) {
    shift = x % CGA_PIXELS;
    CLIP();
    width = CGA_CURSOR_BYTES;
    size = CGA_CURSOR_SIZE;
    GET_CURSOR();
    offset = CGA_OFFSET;
    dst = base + offset;
    CGA_BANK();
    DRAW_POINTER(shiftCgaSprite, blitCgaSprite);
  }
  if (tandy) {
    shift = x & 1;
    CLIP();
    width = TANDY_CURSOR_BYTES;
    size = TANDY_CURSOR_SIZE;
    GET_CURSOR();
    offset = TANDY_OFFSET;
    mode = y & TANDY_BANK_MASK;
    dst = base + offset;
    DRAW_POINTER(shiftTandySprite, cursorTandyBlit);
  }
  if (packed) {
    CLIP();
    GET_CURSOR();
    offset = y * SCREEN_WIDTH + x;
    dst = base + offset;
    dstSegment = SEG(dst);
    dstOffset = OFF(dst);
    blitVgaSprite(dstSegment, dstOffset, srcSegment, srcOffset, CURSOR_WIDTH, CURSOR_ROWS);
  }
}

#define RESTORE_AREA(fn, bank) \
  srcSegment = SEG(cursorSave); srcOffset = OFF(cursorSave); \
  dstSegment = SEG(dst); dstOffset = OFF(dst); \
  fn(bank, srcSegment, srcOffset, dstSegment, dstOffset, height)

void restoreUnder(int x, register int y)
{
  register word height;
  byte *dst, *base;
  word srcSegment, srcOffset, dstSegment, dstOffset, mode, offset;
  struct page *screen;
  if (planar) restorePlaneArea(x, y);
  if (cga || hercules) {
    CLIP();
    CURSOR_PAGE();
    offset = CGA_OFFSET;
    dst = base + offset;
    CGA_BANK();
    RESTORE_AREA(restoreCga, mode);
  }
  if (tandy) {
    CLIP();
    CURSOR_PAGE();
    offset = TANDY_OFFSET;
    dst = base + offset;
    mode = y & TANDY_BANK_MASK;
    RESTORE_AREA(restoreTandy, mode);
  }
  if (packed) {
    CLIP();
    CURSOR_PAGE();
    offset = y * SCREEN_WIDTH + x;
    dst = base + offset;
    RESTORE_AREA(restorePacked, 0);
  }
}

int paused(void)
{
  if (f10Down) return 1;
  else return 0;
}

void syncFrame(void)
{
  if (paused()) {
    while (paused()) {}
    while (!paused()) {}
    while (paused()) {}
  }
}

void waitTicks(register word count)
{
  count >>= 1;
  if (count) --count;
  while (ticks < count) {}
  ticks = 0;
}

void paceFrame(register word count)
{
  count >>= 1;
  if (count) --count;
  while (ticks < count) handleInput();
  ticks = 0;
}
