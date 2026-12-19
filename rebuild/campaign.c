#include "display.h"
#include "sound.h"
#include "midi.h"

enum {
  VOICE_BONUS = 2, BONUS_MIDI_BYTES = 10, BONUS_NOTE = 36, BONUS_CHANNEL = 7,
  BONUS_PROGRAM = 46, VOICE_SPRING = 1, SPRING_MIDI_BYTES = 6, SPRING_NOTE = 36,
  VOICE_CLUB = 0, CLUB_MIDI_BYTES = 6, CLUB_NOTE = 24, VICTORY_START_Y = 198,
  VICTORY_END_Y = 73, VICTORY_STEP = 2, VICTORY_X = 64, GAME_OVER_WAIT = 8,
  TITLE_WAIT = 20, STARTING_LIVES = 3, STRIP_ROWS = 10, DOWN_LIMIT = 210,
  STRIP_BYTES = 400, STRIP_COLUMNS = 2, RIGHT_LIMIT = 42, LAST_STRIP = 7600,
  LAST_STRIP_DST = 7792, LAST_STRIP_Y = 190, SCROLL_PADDING = 192, LAST_STRIP_X = 38,
  SCROLL_X_BIAS = 32, SCROLL_Y_BIAS = 203
};

/* Level order, title and ending screens, sound effects and page transitions. */
typedef unsigned char byte;
typedef unsigned word;
#include "page.h"
extern struct page page0, page1, page2, page4;
extern byte musicEnabled, soundMode, planar, vga, hercules, seenIntro;
extern word midiPort, charsetIndex;
extern int lives;
extern long score;
extern byte bonusMidi[], springMidi[], clubMidi[], bonusOpl[], springOpl[], clubOpl[];
extern char ending[], endingBuz[], cool2[], cool3[], death[], deathBuz[], theEnd[];
extern char intro[], introBuz[], titus[], title1[], title2[], bubble[];
extern char clubVoc[], springVoc[], bonusVoc[];
extern char rik1[], rik1Buz[], rocky1[], rocky1Buz[], rik6[], rik6Buz[];
extern char rocky2[], rocky2Buz[], boy16[], boy16Buz[], rocky3[], rocky3Buz[];
extern char rik8[], rik8Buz[];
extern void __cli__(void);
extern void __sti__(void);
extern void midiProgram(word channel, word program);
extern void sendMidi(word data, word port);
extern void playVoice(word index);
extern void noteOff(word channel);
extern void instrument(word channel, byte *data);
extern void playNote(word channel, word note, word volume);
extern void loadSong(word index, char *name);
extern void loadVoice(word index, char *name);
extern void playSong(word index, word arrangement);
extern void fadeMusic(void);
extern void freeSong(word index);
extern void loadSprites(word first, char *name, word flags);
extern void loadImage(char *name, struct page *dest, word flags);
extern void copyPage(struct page *source, struct page *dest, word effect);
extern void showPage(struct page *screen);
extern void drawSprite(int x, int y, word sprite, word flags, struct page *dest);
extern void waitInput(void);
extern void waitScreen(word delay);
extern void clearPage(word color, struct page *screen);
extern void level1(void), level2(void), level3(void), level4(void);
extern void level5(void), level6(void), level7(void);
extern void displayStart(word address);
extern void copyStrip(word srcSeg, word srcOff, word dstSeg, word dstOff, word width, word rows);

/* Keep MIDI messages together across timer interrupts. The other backends
   use a sampled voice or reserve OPL channel 3 for effects. */
#define EFFECT(name, slot, count, pitch, setup) \
  void name##Effect(void) \
  { \
    register word messageByte; \
    if (musicEnabled) { \
      if (soundMode == 'R') { \
        __cli__(); \
        setup \
        for (messageByte = 0; messageByte < count; ++messageByte) \
          sendMidi(name##Midi[messageByte], midiPort); \
        __sti__(); \
      } \
      if (soundMode == 'S') playVoice(slot); \
      if (soundMode == 'A') { \
        noteOff(EFFECT_CHANNEL); \
        instrument(EFFECT_CHANNEL, name##Opl); \
        playNote(EFFECT_CHANNEL, pitch, MIDI_MAX); \
      } \
    } \
  }

EFFECT(bonus, VOICE_BONUS, BONUS_MIDI_BYTES, BONUS_NOTE, midiProgram(BONUS_CHANNEL, BONUS_PROGRAM);)
EFFECT(spring, VOICE_SPRING, SPRING_MIDI_BYTES, SPRING_NOTE, )
EFFECT(club, VOICE_CLUB, CLUB_MIDI_BYTES, CLUB_NOTE, )

#define LOAD(name) \
  if (soundMode != 'I') loadSong(0, name); else loadSong(0, name##Buz)
#define FINISH() fadeMusic(); freeSong(0)

static void victory(void)
{
  register int y, flip;
  struct page *screen;
  flip = 0;
  if (soundMode != 'I') loadSong(0, ending);
  else loadSong(0, endingBuz);
  loadSprites(charsetIndex, cool2, 0);
  loadImage(cool3, &page2, 0);
  copyPage(&page2, &page0, COPY_FADE);
  playSong(0, SONG_VICTORY);
  for (y = VICTORY_START_Y; y >= VICTORY_END_Y; y -= VICTORY_STEP) {
    if (flip) screen = &page0;
    else screen = &page1;
    if (planar || vga || hercules) flip ^= 1;
    copyPage(&page2, screen, 0);
    drawSprite(VICTORY_X, y, charsetIndex, 0, screen);
    showPage(screen);
  }
  if (flip) {
    copyPage(&page1, &page0, 0);
    showPage(&page0);
  }
  waitInput();
  clearPage(0, &page1);
  copyPage(&page1, &page0, COPY_FADE);
  FINISH();
}

static void gameOver(void)
{
  LOAD(death);
  loadImage(theEnd, &page1, 0);
  playSong(0, SONG_GAME_OVER);
  copyPage(&page1, &page0, COPY_WIPE);
  waitScreen(GAME_OVER_WAIT);
  FINISH();
}

#define TITLE(name) loadImage(name, &page1, 0); copyPage(&page1, &page0, COPY_FADE)

static void titleScreen(void)
{
  LOAD(intro);
  if (!seenIntro) {
    TITLE(titus);
  }
  playSong(0, SONG_INTRO);
  if (!seenIntro) {
    TITLE(title1);
    waitScreen(TITLE_WAIT);
    TITLE(title2);
    waitScreen(TITLE_WAIT);
  }
  TITLE(bubble);
  waitInput();
  FINISH();
  seenIntro = 1;
}

static void loadEffects(void)
{
  if (soundMode == 'S') {
    loadVoice(VOICE_CLUB, clubVoc);
    loadVoice(VOICE_SPRING, springVoc);
    loadVoice(VOICE_BONUS, bonusVoc);
  }
}

#define STAGE(track, level) { LOAD(track); level(); FINISH(); }

void runGame(void)
{
  loadEffects();
  for (;;) {
    titleScreen();
    score = 0;
    lives = STARTING_LIVES;
    /* Stage order differs from the numbering of the level files. */
    STAGE(rik1, level1)
    if (lives >= 0) STAGE(rocky1, level2)
    if (lives >= 0) STAGE(rik6, level3)
    if (lives >= 0) STAGE(rocky2, level4)
    if (lives >= 0) STAGE(boy16, level5)
    if (lives >= 0) STAGE(rocky3, level6)
    if (lives >= 0) STAGE(rik8, level7)
    if (lives >= 0) victory();
    else gameOver();
  }
}

/* The planar display starts at a byte address. Each row spans 40 bytes and
   the horizontal argument is already in bytes. */
static void scroll(register word x, word y)
{
  x += y << 5;
  x += y << 3;
  displayStart(x);
}

#define ADDRESS(pointer) (word)((unsigned long)(pointer) >> 16), (word)(pointer)
#define BEGIN_WIPE() \
  register word displacement; \
  byte *src, *dst; \
  copyPage(&page1, &page4, 0)
#define REVERSE_WIPE() \
  copyPage(&page0, &page1, 0); \
  showPage(&page1); \
  copyPage(&page4, &page0, 0)
#define END_WIPE() \
  showPage(&page4); \
  copyPage(&page4, &page0, 0); \
  copyPage(&page4, &page1, 0); \
  showPage(&page1)

void wipeUp(void)
{
  BEGIN_WIPE();
  src = page1.pixels;
  dst = page0.pixels;
  dst += PLANE_BYTES;
  for (displacement = STRIP_ROWS; displacement < DOWN_LIMIT; displacement += STRIP_ROWS) {
    scroll(0, displacement);
    copyStrip(ADDRESS(src), ADDRESS(dst), PLANE_PITCH, STRIP_ROWS);
    src += STRIP_BYTES;
    dst += STRIP_BYTES;
  }
  END_WIPE();
}

void wipeLeft(void)
{
  BEGIN_WIPE();
  src = page1.pixels;
  dst = page0.pixels;
  dst += PLANE_PITCH;
  for (displacement = STRIP_COLUMNS; displacement < RIGHT_LIMIT; displacement += STRIP_COLUMNS) {
    scroll(displacement, 0);
    copyStrip(ADDRESS(src), ADDRESS(dst), STRIP_COLUMNS, SCREEN_ROWS);
    src += STRIP_COLUMNS;
    dst += STRIP_COLUMNS;
  }
  END_WIPE();
}

void wipeDown(void)
{
  BEGIN_WIPE();
  REVERSE_WIPE();
  src = page4.pixels;
  dst = page0.pixels;
  src += LAST_STRIP;
  dst += LAST_STRIP_DST;
  for (displacement = LAST_STRIP_Y; displacement; displacement -= STRIP_ROWS) {
    scroll(SCROLL_PADDING, displacement);
    copyStrip(ADDRESS(src), ADDRESS(dst), PLANE_PITCH, STRIP_ROWS);
    src -= STRIP_BYTES;
    dst -= STRIP_BYTES;
  }
  END_WIPE();
}

void wipeRight(void)
{
  BEGIN_WIPE();
  REVERSE_WIPE();
  src = page4.pixels;
  dst = page1.pixels;
  src += LAST_STRIP_X;
  dst -= STRIP_COLUMNS;
  for (displacement = LAST_STRIP_X; displacement; displacement -= STRIP_COLUMNS) {
    scroll(displacement + SCROLL_X_BIAS, SCROLL_Y_BIAS);
    copyStrip(ADDRESS(src), ADDRESS(dst), STRIP_COLUMNS, SCREEN_ROWS);
    src -= STRIP_COLUMNS;
    dst -= STRIP_COLUMNS;
  }
  END_WIPE();
}
