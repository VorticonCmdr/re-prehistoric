#include "display.h"
#include "input.h"
#include "storage.h"
#include "midi.h"

enum {
  STARTUP_CREDIT_ROW = 10, STARTUP_CONTACT_ROW = 12, MENU_ROW_STEP = 2,
  FRAME_ROWS = 11, LIST_ROWS = 10, FIRST_ROW = 6, BOX_HEIGHT = 4, CONFIRM_WIDTH = 40,
  ERROR_WIDTH = 32
};
enum {
  TEXT_PAGE_BYTES = 4000, TEXT_MID_Y = 12, MENU_INK = 7, MENU_PAPER = 6, BOX_PAPER = 1,
  FIRST_OPTION = 3, OPTION_KEYS = 0, MENU_TITLE = 1, MENU_FOOTER = 2,
  LANGUAGE_SLOTS = 8, ANSWER_YES = 2
};
/* Setup decrements the detected value to turn it into a color flag. */
enum textAdapter { TEXT_MISSING, TEXT_MONO, TEXT_COLOR };
enum menuAction {
  MENU_BACK = 0, MENU_CHANGE = 1, MENU_ACCEPT = 2
};
enum {
  MIDI_TIMEOUT = 250, ADLIB_PORT = 0x388, MPU_ALT_PORT = 0x300, MPU_PORT = 0x330
};
#define MONO_TEXT_DESCRIPTOR 0x5007
#define MONO_TIMEOUT 0x8000
#define BIOS_VIDEO_SWITCHES 0x00400088L
#define MODEL_ID_ADDRESS 0xffff000eUL
#define TANDY_ROM 0xfc000000UL
#define SAMPLE_TIME_SCALE 0x15ad4fcUL
#define BIOS_MODE_ADDRESS 0x00400049L
#define VRAM_CLEAR_COUNT 65535
enum {
  KEY_TABLE_LIMIT = 50, CRTC_CURSOR_LOW = 15, PROBE_BYTE = 0x66, GET_VIDEO_MODE = 15,
  LAST_LEGACY_MODE = 12, SECOND_STICK = 2, XT_MODEL_ID = 255, TANDY_SIGNATURE = 33,
  BIOS_PROBE_FUNCTION = 6, BEEP_HZ = 440, BEEP_MS = 100, BACKGROUND_SHIFT = 4,
  TEXT_CELL_BYTES = 2, STARTUP_INK = 15, STARTUP_MS = 1500, MENU_WIDTH = 42,
  ESCAPE_KEY = 1, ENTER_KEY = 13, LANGUAGE_COUNT = 5, VIDEO_MENU = 16, VIDEO_COUNT = 5,
  SOUND_MENU = 24, SOUND_COUNT = 5, PORT_MENU = 32, PORT_COUNT = 6, IRQ_MENU = 41,
  IRQ_COUNT = 4, CONTROLS_MENU = 48, CONTROLS_COUNT = 2, FR_SOUND_FOOTER = 26,
  FR_VIDEO_FOOTER = 18, SOUND_FOOTER = 18, VIDEO_FOOTER = 10, CONTROLS_FOOTER = 42,
  TIMING_PASSES = 200, TIMING_SPINS = 20, TIME_SCALE = 1000, MIN_SAMPLE_RATE = 100,
  CRTC_REGISTERS = 12, MONO_BOTH_PAGES = 3, PRINTER_SHIFT = 14,
  GAME_PORT_MASK = 0x2000, GAME_PORT_SHIFT = 13, SERIAL_MASK = 0xe00, SERIAL_SHIFT = 9,
  EQUIPMENT_BIT = 256, EQUIPMENT_SHIFT = 8, FLOPPY_PRESENT = 1, DRIVE_MASK = 192,
  DRIVE_SHIFT = 6, MATH_PRESENT = 2
};
enum captionIndex {
  MSG_TITLE = 0, MSG_PROMPT = 1, MSG_COPYRIGHT = 2, MSG_RIGHTS = 3,
  MSG_NO_HARDWARE = 4, MSG_PROCEED = 5, MSG_NO_BLASTER = 6, MSG_NO_DRIVER = 7
};

/* Startup hardware probes and text-mode configuration. */
typedef unsigned char byte;
typedef unsigned word;
typedef void interrupt (*handler)(void);
#include "bios.h"
extern struct regs biosIn, biosOut;
extern void *savedKeyboard, *savedError;
extern handler getvect(int);
extern void setvect(int, handler);
extern void interrupt criticalError(void);
extern byte __inportb__(int);
extern void __outportb__(int, byte), __cli__(void), __sti__(void);
extern byte key, language, scanCode, sbIrq, driverLoaded;
extern word midiError, sbPort, midiPort, midiPresent, joystickNumber;
extern byte pollJoystick(void), probeSecondJoystick(void);
extern void sound(word), delay(word), nosound(void);
extern void setVoicePort(word), setVoiceIrq(word);
extern int initVoice(void);
extern int initOpl(word);
extern char englishKeys[], otherKeys[];
extern byte hasVga, hasPacked, hasEga, hasCga, hasTandy, hasHercules;
extern byte hasJoystick, hasMouse, hasOpl, hasMidi, colorText;
extern char *startup[], *french[], *german[], *italian[], *spanish[], *english[];
extern char borderTop[], borderSide[], borderBase[], ruleTop[], ruleBase[];
extern word selection;

#define LOCALIZED \
  if (language == 'F') return fr; \
  if (language == 'G') return de; \
  if (language == 'I') return it; \
  if (language == 'S') return es; \
  if (language == 'E' || !language) return en

char *caption(char *fr, char *de, char *it, char *es, char *en)
{
  LOCALIZED;
}

char **choices(char **fr, char **de, char **it, char **es, char **en)
{
  LOCALIZED;
}

char readKey(void)
{
  char ch, scan;
  do {
    do {
      while (!(scan = scanCode)) {}
      while (scanCode) {}
    } while (scan >= KEY_TABLE_LIMIT);
    --scan;
    if (language == 'E' || !language) ch = englishKeys[scan];
    else ch = otherKeys[scan];
  } while (!ch);
  return ch;
}

void interrupt setupKeyboard(void)
{
  byte port;
  key = __inportb__(KEY_DATA);
  port = __inportb__(SYSTEM_PORT);
  if (key & KEY_BREAK) scanCode = 0;
  else scanCode = key;
  __outportb__(SYSTEM_PORT, port | KEY_ACK);
  __outportb__(SYSTEM_PORT, port);
  __outportb__(PIC_COMMAND, PIC_EOI);
}

void beginSetup(void)
{
  savedKeyboard = (void *)getvect(INT_KEYBOARD);
  setvect(INT_KEYBOARD, setupKeyboard);
  savedError = (void *)getvect(INT_CRITICAL);
  setvect(INT_CRITICAL, criticalError);
}

void endSetup(void)
{
  setvect(INT_KEYBOARD, (handler)savedKeyboard);
  setvect(INT_CRITICAL, (handler)savedError);
}

int probeHercules(void)
{
  register word count;
  byte old, value;
  count = MONO_TIMEOUT;
  __outportb__(MONO_INDEX, CRTC_CURSOR_LOW);
  old = __inportb__(MONO_DATA);
  __outportb__(MONO_DATA, PROBE_BYTE);
  value = __inportb__(MONO_DATA);
  __outportb__(MONO_DATA, old);
  if (value != PROBE_BYTE) return 0;
  old = __inportb__(MONO_STATUS) & MONO_RETRACE;
  do {
    value = __inportb__(MONO_STATUS) & MONO_RETRACE;
  } while (count-- && value == old);
  if (value == old) return 0;
  return 1;
}

#define AH ((byte *)&biosIn.ax)[1]
#define AL ((byte *)&biosIn.ax)[0]
int probeMode(register int mode)
{
  register int result;
  byte *info;
  AH = 0;
  AL = mode;
  int86(INT_VIDEO, &biosIn, &biosOut);
  AH = GET_VIDEO_MODE;
  int86(INT_VIDEO, &biosIn, &biosOut);
  result = (byte)biosOut.ax;
  if (result != mode) return 0;
  if (mode > LAST_LEGACY_MODE) {
    info = (byte *)BIOS_VIDEO_SWITCHES;
    if (!*info) return 0;
  }
  return 1;
}

int probeJoystick(void)
{
  register int joystickId;
  joystickId = 0;
  if (pollJoystick()) joystickId = 1;
  else if (probeSecondJoystick()) joystickId = SECOND_STICK;
  return joystickId;
}

int probeMouse(void)
{
  register int found;
  void *vector;
  found = 0;
  vector = (void *)getvect(INT_MOUSE);
  if (vector) {
    biosIn.ax = MOUSE_RESET;
    int86(INT_MOUSE, &biosIn, &biosOut);
    found = biosOut.ax;
    if (found == -1) found = 1;
    else found = 0;
    if (found) {
      biosIn.ax = MOUSE_MOVE;
      biosIn.cx = MOUSE_CENTER_X;
      biosIn.dx = MID_Y;
      int86(INT_MOUSE, &biosIn, &biosOut);
    }
  }
  return found;
}

int probeTandy(void)
{
  register int found;
  byte *rom;
  found = 0;
  rom = (byte *)MODEL_ID_ADDRESS;
  if (*rom == XT_MODEL_ID) {
    rom = (byte *)TANDY_ROM;
    if (*rom == TANDY_SIGNATURE) found = 1;
  }
  return found;
}

int probeBios(void)
{
  register int found;
  found = 0;
  __cli__();
  AH = BIOS_PROBE_FUNCTION;
  biosIn.bx = 0;
  biosIn.carry = 0;
  int86(INT_SYSTEM, &biosIn, &biosOut);
  if (biosOut.carry != 1 && biosOut.bx) found = 1;
  __sti__();
  return found;
}

void beep(void)
{
  sound(BEEP_HZ);
  delay(BEEP_MS);
  nosound();
}

int startDriver(void)
{
  setVoicePort(sbPort);
  setVoiceIrq(sbIrq);
  return initVoice();
}

/* Reset the MPU-401 and look for FEh. Some interfaces answer only the UART
   command, so the timeout path still attempts to enter UART mode. */
int probeMidi(register word port)
{
  register word count;
  word reply, result;
  result = 0;
  count = 0;
  while (__inportb__(port + 1) & MPU_BUSY) {
    ++count;
    delay(1);
    if (count > MIDI_TIMEOUT) return 0;
  }
  __outportb__(port + 1, MPU_RESET);
  count = 0;
  while (count < MIDI_TIMEOUT && (__inportb__(port + 1) & MPU_EMPTY)) {
    delay(1);
    ++count;
  }
  if (count < MIDI_TIMEOUT) {
    reply = __inportb__(port);
    if (reply != MPU_ACK) return 0;
    midiError = 0;
    count = 0;
    while (__inportb__(port + 1) & MPU_BUSY) {
      delay(1);
      ++count;
      if (count > MIDI_TIMEOUT) return 0;
    }
    __outportb__(port + 1, MPU_UART);
    count = 0;
    while (__inportb__(port + 1) & MPU_EMPTY) {
      delay(1);
      ++count;
      if (count > MIDI_TIMEOUT) return 0;
    }
    reply = __inportb__(port);
    if (reply != MPU_ACK) goto rejectMidi;
  } else {
    midiError = 1;
    count = 0;
    while (__inportb__(port + 1) & MPU_BUSY) {
      ++count;
      delay(1);
      if (count > MIDI_TIMEOUT) return 0;
    }
    __outportb__(port + 1, MPU_UART);
    count = 0;
    while (__inportb__(port + 1) & MPU_EMPTY) {
      delay(1);
      ++count;
      if (count > MIDI_TIMEOUT) return 0;
    }
    reply = __inportb__(port);
    if (reply != MPU_ACK) {
rejectMidi:
      return 0;
    }
  }
  midiPort = port;
  (void)result;
  return 1;
}

void probeHardware(void)
{
  hasVga = hasPacked = hasEga = hasCga = hasTandy = hasHercules = 0;
  hasMouse = hasJoystick = 0;
  hasOpl = 0;
  hasMidi = 0;
  if (probeMode(MODE_VGA_480)) hasVga = 1;
  if (probeMode(MODE_VGA)) hasPacked = 1;
  if (probeMode(MODE_EGA_350)) hasEga = 1;
  if (probeMode(MODE_CGA)) hasCga = 1;
  if (probeHercules()) hasHercules = 1;
  if (probeTandy()) hasTandy = 1;
  if (probeMouse()) hasMouse = 1;
  joystickNumber = hasJoystick = probeJoystick();
  if (initOpl(ADLIB_PORT)) hasOpl = 1;
  if (probeMidi(MPU_ALT_PORT) || probeMidi(MPU_PORT)) hasMidi = 1;
  midiPresent = hasMidi;
}

void clearText(void)
{
  register int screenCell;
  word *cell;
  if (colorText) cell = (word *)COLOR_RAM;
  else cell = (word *)MONO_RAM;
  for (screenCell = 0; screenCell < TEXT_CELLS; ++screenCell) *cell++ = 0;
}

void printAt(word x, word y, word fg, word bg, word blink, char *text)
{
  byte attr, ch;
  byte *videoByte;
  if (!colorText) {
    fg = MENU_INK;
    bg = 0;
    videoByte = (byte *)MONO_RAM;
  } else videoByte = (byte *)COLOR_RAM;
  attr = (bg << BACKGROUND_SHIFT) | fg | (blink << BLINK_SHIFT) | BRIGHT_TEXT;
  videoByte += (y * TEXT_COLUMNS + x) * TEXT_CELL_BYTES;
  while ((ch = *text) != 0) {
    *videoByte++ = ch;
    *videoByte++ = attr;
    ++text;
  }
}

word textWidth(char *text)
{
  register word columns;
  columns = 0;
  while (*text++) ++columns;
  return columns;
}

#define CENTER(y, fg, bg, text) printAt(TEXT_MID_X - (textWidth(text) >> 1), y, fg, bg, 0, text)
void startupScreen(void)
{
  clearText();
  CENTER(STARTUP_CREDIT_ROW, STARTUP_INK, 0, startup[0]);
  CENTER(STARTUP_CONTACT_ROW, STARTUP_INK, 0, startup[1]);
  delay(STARTUP_MS);
  clearText();
}

/* The French pointer table also contains the eight language choices. After
   the captions, the other four tables start their menus eight entries
   earlier. */
#define MSG(slot) caption(french[slot], german[slot], italian[slot], spanish[slot], english[slot])
#define MENU(slot) choices(french+slot, german+slot-LANGUAGE_SLOTS, \
    italian+slot-LANGUAGE_SLOTS, spanish+slot-LANGUAGE_SLOTS, \
    english+slot-LANGUAGE_SLOTS)

void frame(char *heading, word count, char *footer)
{
  register word top, height;
  word width, left, rowIndex;
  width = MENU_WIDTH;
  clearText();
  height = count * MENU_ROW_STEP + FRAME_ROWS;
  left = TEXT_MID_X - (width >> 1);
  top = TEXT_MID_Y - (height >> 1);
  printAt(left, top, MENU_INK, MENU_PAPER, 0, borderTop);
  for (rowIndex = 0; rowIndex < height - 2; ++rowIndex)
    printAt(left, top + rowIndex + 1, MENU_INK, MENU_PAPER, 0, borderSide);
  printAt(left, top + height - 1, MENU_INK, MENU_PAPER, 0, borderBase);
  CENTER(top, MENU_INK, MENU_PAPER, MSG(MSG_TITLE));
  printAt(left + 1, top + 1, MENU_INK, MENU_PAPER, 0, heading);
  printAt(left + 1, top + 2, MENU_INK, MENU_PAPER, 0, ruleTop);
  CENTER(top + 4, MENU_INK, MENU_PAPER, MSG(MSG_PROMPT));
  CENTER(top + height - 2, MENU_INK, MENU_PAPER, MSG(MSG_RIGHTS));
  CENTER(top + height - 3, MENU_INK, MENU_PAPER, MSG(MSG_COPYRIGHT));
  printAt(left + 1, top + height - 4, MENU_INK, MENU_PAPER, 0, ruleBase);
  printAt(left + 1, top + height - 5, MENU_INK, MENU_PAPER, 0, footer);
}

int videoOk(code)
char code;
{
  register int ok;
  ok = 0;
  switch (code) {
    case 'C': if (hasCga) ok = 1; break;
    case 'E': if (hasEga) ok = 1; break;
    case 'V': if (hasVga) ok = 1; break;
    case 'H': if (hasHercules) ok = 1; break;
    case 'T': if (hasTandy) ok = 1; break;
  }
  return ok;
}

int soundOk(code)
char code;
{
  register int ok;
  ok = 0;
  switch (code) {
    case 'I':
    case 'N': ok = 1; break;
    case 'A': if (hasOpl) ok = 1; break;
    case 'S': if (driverLoaded) ok = 1; break;
    case 'R': if (hasMidi) ok = 1; break;
  }
  return ok;
}

int inputOk(code)
char code;
{
  register int ok;
  ok = 0;
  switch (code) {
    case 'C': ok = 1; break;
    case 'M': if (hasMouse) ok = 1; break;
    case 'J': if (hasJoystick) ok = 1; break;
  }
  return ok;
}

void listOptions(char **menu, word count)
{
  register word optionIndex, blink;
  char *item;
  word left, top, width, height;
  width = 0;
  for (optionIndex = 0; optionIndex < count; ++optionIndex) {
    item = menu[optionIndex + FIRST_OPTION];
    if (textWidth(item) > width) width = textWidth(item);
  }
  left = TEXT_MID_X - (width >> 1);
  height = count * MENU_ROW_STEP + LIST_ROWS;
  top = TEXT_MID_Y - (height >> 1);
  top += FIRST_ROW;
  for (optionIndex = 0; optionIndex < count; ++optionIndex) {
    item = menu[optionIndex + FIRST_OPTION];
    if (*item == selection) blink = 1;
    else blink = 0;
    printAt(left, top, MENU_INK, MENU_PAPER, blink, item);
    top += MENU_ROW_STEP;
  }
}

int getOption(char **menu, register word count)
{
  register word optionIndex;
  char *item;
  byte ch;
  for (;;) {
    ch = readKey();
    if (ch == ESCAPE_KEY) return MENU_BACK;
    if (ch == ENTER_KEY) {
      beep();
      return MENU_ACCEPT;
    }
    for (optionIndex = 0; optionIndex < count; ++optionIndex) {
      item = menu[optionIndex + FIRST_OPTION];
      if (*item == ch) {
        selection = ch;
        return MENU_CHANGE;
      }
    }
  }
}

extern void *malloc(word);
extern void free(void *);
extern char confirmTop[], confirmSide[], confirmBase[];
extern char errorTop[], errorSide[], errorBase[];
extern byte graphicsMode, soundMode, controlMode;

#define OPEN_BOX(boxWidth, borderUpper, borderMiddle, borderLower) \
  if (!colorText) screen = (word *)MONO_RAM; \
  else screen = (word *)COLOR_RAM; \
  saved = malloc(TEXT_PAGE_BYTES); \
  for (menuStep = 0; menuStep < TEXT_CELLS; ++menuStep) saved[menuStep] = screen[menuStep]; \
  width = boxWidth; height = BOX_HEIGHT; \
  left = TEXT_MID_X - (width >> 1); top = TEXT_MID_Y - (height >> 1); \
  printAt(left, top, MENU_INK, BOX_PAPER, 0, borderUpper); \
  for (menuStep = 0; menuStep < height - 2; ++menuStep) \
      printAt(left, top+menuStep+1, MENU_INK, BOX_PAPER, 0, borderMiddle); \
  printAt(left, top+height-1, MENU_INK, BOX_PAPER, 0, borderLower)
#define CLOSE_BOX() \
  for (menuStep = 0; menuStep < TEXT_CELLS; ++menuStep) screen[menuStep] = saved[menuStep]; \
  free(saved)

int confirm(void)
{
  register int menuStep, answer;
  word *screen, *saved, left, top, width, height;
  OPEN_BOX(CONFIRM_WIDTH, confirmTop, confirmSide, confirmBase);
  CENTER(top + height - 3, MENU_INK, BOX_PAPER, MSG(MSG_NO_HARDWARE));
  CENTER(top + height - 2, MENU_INK, BOX_PAPER, MSG(MSG_PROCEED));
  beep();
  answer = 0;
  while (!answer) {
    menuStep = (byte)readKey();
    if (language == 'F') {
      if (menuStep == 'O') answer = ANSWER_YES;
      if (menuStep == 'N') answer = 1;
    }
    if (language == 'E') {
      if (menuStep == 'Y') answer = ANSWER_YES;
      if (menuStep == 'N') answer = 1;
    }
    if (language == 'G') {
      if (menuStep == 'J') answer = ANSWER_YES;
      if (menuStep == 'N') answer = 1;
    }
    if (language == 'S' || language == 'I') {
      if (menuStep == 'S') answer = ANSWER_YES;
      if (menuStep == 'N') answer = 1;
    }
  }
  --answer;
  CLOSE_BOX();
  return answer;
}

void driverError(int missing)
{
  register int menuStep;
  register word top;
  word *screen, *saved, left, width, height;
  OPEN_BOX(ERROR_WIDTH, errorTop, errorSide, errorBase);
  if (!missing) CENTER(top + height - 3, MENU_INK, BOX_PAPER, MSG(MSG_NO_BLASTER));
  else CENTER(top + height - 3, MENU_INK, BOX_PAPER, MSG(MSG_NO_DRIVER));
  beep();
  readKey();
  CLOSE_BOX();
  soundMode = 0;
}

extern char *languages[];
int selectLanguage(void)
{
  register word count;
  char ch, *optionKeys;
  byte action;
  count = LANGUAGE_COUNT;
  action = 0;
  if (!language) {
    frame(languages[MENU_TITLE], count, languages[MENU_FOOTER]);
    optionKeys = languages[OPTION_KEYS];
    /* Retain the two empty tests to reproduce the original comparisons. */
    if ((ch = *optionKeys++) != 0) {}
    selection = ch;
    while (!action) {
      listOptions(languages, count);
      ch = selection;
      action = getOption(languages, count);
      if (!action) return 1;
      if (action == MENU_CHANGE) action = 0;
      if (action == MENU_ACCEPT) {}
    }
    language = selection;
  }
  return 0;
}

/* Each menu starts with the preferred option keys, heading and footer. Scan
   the preference string for the first supported default. */
#define SELECT_MODE(name, mode, check, previous, index, optionCount) \
int name(void) \
{ \
  register word count; \
  char ch, *optionKeys; \
  byte action; \
  char **menu; \
  count = optionCount; \
  action = 0; \
  menu = MENU(index); \
  if (!mode || !check(mode)) { \
    frame(menu[MENU_TITLE], count, menu[MENU_FOOTER]); \
    optionKeys = menu[OPTION_KEYS]; \
    while ((ch = *optionKeys++) != 0 && !check(ch)) {} \
    selection = ch; \
    while (!action) { \
      listOptions(menu, count); \
      ch = selection; \
      action = getOption(menu, count); \
      if (!action) { previous = 0; return 1; } \
      if (action == MENU_CHANGE) action = 0; \
      if (action == MENU_ACCEPT && !check(selection) && !confirm()) { \
        selection = ch; action = 0; \
      } \
    } \
    mode = selection; \
  } \
  return 0; \
}

SELECT_MODE(selectVideo, graphicsMode, videoOk, language, VIDEO_MENU, VIDEO_COUNT)
SELECT_MODE(selectSound, soundMode, soundOk, graphicsMode, SOUND_MENU, SOUND_COUNT)

#define SELECT_SB(index, optionCount) \
  register word count; \
  char ch, *optionKeys; \
  byte action; \
  char **menu; \
  count = optionCount; action = 0; \
  menu = MENU(index); \
  frame(menu[MENU_TITLE], count, menu[MENU_FOOTER]); \
  optionKeys = menu[OPTION_KEYS]; ch = *optionKeys; ++optionKeys; selection = ch; \
  while (!action) { \
    listOptions(menu, count); \
    ch = selection; \
    action = getOption(menu, count); \
    if (!action) { soundMode = 0; return 1; } \
    if (action == MENU_CHANGE) action = 0; \
  }

/* A through F follow the base addresses printed by the localized menu. */
int selectPort(void)
{
  SELECT_SB(PORT_MENU, PORT_COUNT)
  if (selection == 'A') sbPort = 0x210;
  if (selection == 'B') sbPort = 0x220;
  if (selection == 'C') sbPort = 0x230;
  if (selection == 'D') sbPort = 0x240;
  if (selection == 'E') sbPort = 0x250;
  if (selection == 'F') sbPort = 0x260;
  return 0;
}

/* IRQ choices follow the four entries printed in the menu. */
int selectIrq(void)
{
  SELECT_SB(IRQ_MENU, IRQ_COUNT)
  if (selection == 'A') sbIrq = 2;
  if (selection == 'B') sbIrq = 3;
  if (selection == 'C') sbIrq = 5;
  if (selection == 'D') sbIrq = 7;
  return 0;
}

SELECT_MODE(selectControls, controlMode, inputOk, soundMode, CONTROLS_MENU, CONTROLS_COUNT)

extern word previousMode, sampleRate;
extern byte packed, fixedDisk;
extern char setupName[];
extern int getdisk(void), open(char *, int, ...), close(int), write(int, void *, word);
extern byte diskProtected(int);
extern word getVideoMode(void);
extern void setVideoMode(word), hideCursor(void), exit(int);

#define SOUND_SETUP(retry) \
  if (soundMode == 'S') { \
    if (!driverLoaded) { driverError(1); goto retry; } \
    if (!sbPort || !sbIrq) { \
      if (selectPort()) goto retry; \
      if (selectIrq()) goto retry; \
    } \
    if (startDriver()) { \
      driverError(0); \
      sbPort = sbIrq = 0; \
      goto retry; \
    } \
  } \
  if (selectControls()) goto retry

void setup(void)
{
  register int fd;
  previousMode = getVideoMode();
  probeHardware();
  colorText = TEXT_MISSING;
  if (hasVga || hasPacked || hasEga || hasCga || hasTandy) colorText = TEXT_COLOR;
  else if (hasHercules) colorText = TEXT_MONO;
  if (!colorText) {
    setVideoMode(previousMode);
    beep();
    exit(0);
  }
  --colorText;
  if (!colorText) {
    setVideoMode(MODE_MONO_TEXT);
    hideCursor();
  } else setVideoMode(MODE_TEXT);
  beginSetup();
  scanCode = 0;
  startupScreen();
chooseLanguage:
  if (selectLanguage()) {
    endSetup();
    setVideoMode(previousMode);
    if (midiPresent && !midiError) {
      while (__inportb__(midiPort + 1) & MPU_BUSY) {}
      __outportb__(midiPort + 1, MPU_RESET);
    }
    exit(0);
  }
  if (!packed) {
chooseVideo:
    if (selectVideo()) goto chooseLanguage;
chooseSound:
    if (selectSound()) goto chooseVideo;
    SOUND_SETUP(chooseSound);
  } else {
    french[FR_SOUND_FOOTER] = french[FR_VIDEO_FOOTER];
    german[SOUND_FOOTER] = german[VIDEO_FOOTER];
    italian[CONTROLS_FOOTER] = italian[VIDEO_FOOTER];
    spanish[CONTROLS_FOOTER] = spanish[VIDEO_FOOTER];
    english[CONTROLS_FOOTER] = english[VIDEO_FOOTER];
packedSound:
    if (selectSound()) goto chooseLanguage;
    SOUND_SETUP(packedSound);
    graphicsMode = 'V';
  }
  clearText();
  fd = 0;
  if (!fixedDisk && diskProtected(getdisk())) fd = -1;
  if (!fd) fd = open(setupName, CREATE_BINARY_RW, OWNER_RW);
  /* Persist the four single-byte choices, little-endian port and IRQ in the
     same seven-byte order main reads at startup. */
  if (fd != -1) {
    write(fd, &language, 1);
    write(fd, &graphicsMode, 1);
    write(fd, &soundMode, 1);
    write(fd, &controlMode, 1);
    write(fd, &sbPort, sizeof(sbPort));
    write(fd, &sbIrq, 1);
    close(fd);
  }
  endSetup();
}

extern byte timerCount;
void interrupt speedTimer(void)
{
  ++timerCount;
}

long timingLoop(void)
{
  long delayCounter;
  delayCounter = 0;
  delayCounter++;
  delayCounter--;
  delayCounter++;
  delayCounter--;
  return 0L;
}

/* INT 1Ch counts BIOS ticks. Align the test to a tick edge, then use the
   duration of a fixed loop to scale the speaker bit delay. */
void calibrate(void)
{
  unsigned long count, elapsed;
  void *old;
  byte outer, middle, inner;
  old = (void *)getvect(INT_TICK);
  timerCount = 0;
  count = 0;
  setvect(INT_TICK, speedTimer);
  while (!timerCount) {}
  for (outer = 0; outer < TIMING_PASSES; ++outer)
    for (middle = 0; middle < TIMING_PASSES; ++middle)
      for (inner = 0; inner < TIMING_SPINS; ++inner) {}
  elapsed = timerCount - 1;
  setvect(INT_TICK, (handler)old);
  elapsed *= TIME_SCALE;
  if (!elapsed) elapsed = 1;
  sampleRate = SAMPLE_TIME_SCALE / elapsed;
  if (sampleRate < MIN_SAMPLE_RATE) sampleRate = MIN_SAMPLE_RATE;
  (void)count;
}

void initHercules(void)
{
  byte regIndex;
  /* The unused BIOS mode descriptor encodes 80 columns and mode 7.
     The CRTC table below is in hardware register order. */
  word info[10] = {MONO_TEXT_DESCRIPTOR, 0, 128, 0, 0, 0, 0, 0, MONO_INDEX, MONO_GRAPHICS};
  byte *bios = (byte *)BIOS_MODE_ADDRESS;
  register word count = VRAM_CLEAR_COUNT;
  word *vram = (word *)MONO_RAM;
  word crtc[CRTC_REGISTERS] = {53, 40, 44, 7, 123, 2, 100, 108, 2, 2, 0, 0};
  __outportb__(MONO_CONFIG, MONO_BOTH_PAGES);
  __outportb__(MONO_CONTROL, 0);
  for (regIndex = 0; regIndex < CRTC_REGISTERS; ++regIndex) {
    __outportb__(MONO_INDEX, regIndex);
    __outportb__(MONO_DATA, crtc[regIndex]);
  }
  while (count--) *vram++ = 0;
  __outportb__(MONO_CONTROL, MONO_GRAPHICS);
  (void)info;
  (void)bios;
}

extern void readAxes(word);
extern int joystickX(void), joystickY(void), biosequip(void);
extern int centerX, centerY, cursorX, cursorY;
extern byte inputLeft, inputRight, inputUp, inputDown, mouseActive, joystickActive;
extern byte primary, secondary, visible, initialKeyLatch, displayPage, isTandy, ignoreMouse;
extern byte printers, gamePort, serialPorts, equipmentBit, diskDrives, coprocessor;
extern byte stepSize;

void initJoystick(void)
{
  readAxes(joystickNumber);
  centerX = joystickX();
  centerY = joystickY();
}

long detectSystem(void)
{
  register int flags;
  long ignoredResult;
  inputLeft = inputRight = inputUp = inputDown = primary = secondary =
    visible = initialKeyLatch = key = 0;
  joystickActive = mouseActive = 0;
  fixedDisk = displayPage = 0;
  if (getdisk() > 1) fixedDisk = 1;
  isTandy = 0;
  if (probeTandy()) isTandy = 1;
  ignoreMouse = 0;
  if (!isTandy && probeBios()) ignoreMouse = 1;
  flags = biosequip();
  printers = flags >> PRINTER_SHIFT;
  gamePort = (flags & GAME_PORT_MASK) >> GAME_PORT_SHIFT;
  serialPorts = (flags & SERIAL_MASK) >> SERIAL_SHIFT;
  equipmentBit = (flags & EQUIPMENT_BIT) >> EQUIPMENT_SHIFT;
  if (flags & FLOPPY_PRESENT) diskDrives = ((flags & DRIVE_MASK) >> DRIVE_SHIFT) + 1;
  else diskDrives = 0;
  if (flags & MATH_PRESENT) coprocessor = 1;
  else coprocessor = 0;
  stepSize = NORMAL_STEP;
  cursorX = MID_X;
  cursorY = MID_Y;
  /* The caller discards the undefined return value in this release. */
  return ignoredResult;
}
