#include "display.h"
#include "sound.h"
#define COLOR_TEXT_RAM 0xb8000000L
#define MONO_TEXT_RAM 0xb0000000L
enum {
  FONT_SHIFT = 3, FONT_HEIGHT = 8, MONO_INK = 7, BG_SHIFT = 4, CELL_BYTES = 2,
  WHITE = 15, DIGIT_BUFFER = 20, SCORE_WIDTH = 6, SCORE_COLUMN = 8, LEVEL_DIGIT = 6,
  STAGE_ROW = 4, COMPLETE_ROW = 6, HEADING_ROW = 9, BONUS_ROW = 12, LIVES_ROW = 15,
  SCORE_ROW = 18, TALLY_PAUSE = 4, BONUS_STEP = 2, POINTS_PER_STEP = 20,
  POINTS_PER_LIFE = 1000, LOADING_DIGIT = 20, WAIT_ROW = 11, LOADING_ROW = 13
};
enum tallyText {
  TALLY_LEVEL = 0, TALLY_COMPLETE = 1, TALLY_HEADING = 2, TALLY_BONUS = 3,
  TALLY_LIFE = 4, TALLY_SCORE = 5, TALLY_WAIT = 6, TALLY_LOADING = 7
};

/* Level introductions and the text-mode bonus tally. */
#include "levels.h"

extern byte cga, hercules, soundMode;
extern long score;
extern char *bonusLines[], tallySong[], tallyBuz[];
extern void fadeMusic(void), freeSong(word), loadSong(word, char *);
extern void setVideoMode(word), hideCursor(void), initHercules(void);
extern void waitRetrace(void), waitScreen(word);
extern void formatNumber(char *, long);
extern void drawCaption(int, int, char *, word, word, struct page *);
extern void clearPage(word, struct page *);

static void clearText(void)
{
  register int cell;
  word *cells;
  if (!hercules)
    cells = (word *)COLOR_TEXT_RAM;
  else
    cells = (word *)MONO_TEXT_RAM;
  for (cell = 0; cell < TEXT_CELLS; ++cell)
    *cells++ = 0;
}

static void writeText(word x, word y, word fg, word bg, word blink, char *text)
{
  byte attribute, ch;
  byte *dest;
  if (hercules) {
    fg = MONO_INK;
    bg = 0;
    dest = (byte *)MONO_TEXT_RAM;
  } else
    dest = (byte *)COLOR_TEXT_RAM;
  attribute = (bg << BG_SHIFT) | fg | (blink << BLINK_SHIFT) | BRIGHT_TEXT;
  dest += (y * TEXT_COLUMNS + x) * CELL_BYTES;
  while ((ch = *text) != 0) {
    *dest++ = ch;
    *dest++ = attribute;
    ++text;
  }
}

static word length(char *text)
{
  register word textLength;
  textLength = 0;
  while (*text++) ++textLength;
  return textLength;
}

static void centered(char *text, word row, struct page *screen)
{
  register word textLength;
  register word x;
  word fg, bg;
  (void)screen;
  textLength = length(text);
  x = TEXT_MID_X - (textLength >> 1);
  fg = WHITE;
  bg = 0;
  writeText(x, row, fg, bg, 0, text);
}

static void numberLine(char *text, long value, int pad, word row)
{
  register word digit, textLength;
  char digits[DIGIT_BUFFER];
  formatNumber(digits, value);
  textLength = length(digits);
  for (digit = 0; digit < SCORE_WIDTH - textLength; ++digit)
    text[digit + SCORE_COLUMN] = pad;
  for (digit = 0; digit < textLength; ++digit)
    text[SCORE_WIDTH - textLength + digit + SCORE_COLUMN] = digits[digit];
  centered(text, row, &page1);
}

/* The counter is a copy of the remaining lives. Convert two bonus units to
   twenty points per step, then add a thousand per life. */
void tallyStageBonus(register word units, word stage)
{
  register word count;
  char *line;
  char pad;
  if (stage & 1) ++lives;
  fadeMusic();
  freeSong(0);
  if (soundMode != 'I') loadSong(0, tallySong);
  else loadSong(0, tallyBuz);
  playSong(0, SONG_TALLY);
  count = lives;
  line = bonusLines[TALLY_LEVEL];
  line[LEVEL_DIGIT] = stage + '0';
  if (hercules) {
    setVideoMode(MODE_MONO_TEXT);
    hideCursor();
  } else setVideoMode(MODE_TEXT);
  clearText();
  pad = ' ';
  centered(bonusLines[TALLY_LEVEL], STAGE_ROW, &page1);
  centered(bonusLines[TALLY_COMPLETE], COMPLETE_ROW, &page1);
  centered(bonusLines[TALLY_HEADING], HEADING_ROW, &page1);
  numberLine(bonusLines[TALLY_BONUS], units, pad, BONUS_ROW);
  numberLine(bonusLines[TALLY_LIFE], count, pad, LIVES_ROW);
  numberLine(bonusLines[TALLY_SCORE], score, '0', SCORE_ROW);
  waitScreen(TALLY_PAUSE);
  while (units) {
    units -= BONUS_STEP;
    score += POINTS_PER_STEP;
    numberLine(bonusLines[TALLY_BONUS], units, pad, BONUS_ROW);
    numberLine(bonusLines[TALLY_SCORE], score, '0', SCORE_ROW);
    waitRetrace();
  }
  while (count) {
    --count;
    score += POINTS_PER_LIFE;
    numberLine(bonusLines[TALLY_LIFE], count, pad, LIVES_ROW);
    numberLine(bonusLines[TALLY_SCORE], score, '0', SCORE_ROW);
    waitRetrace();
  }
  waitScreen(TALLY_PAUSE);
  if (planar) setVideoMode(MODE_PLANAR);
  if (tandy) setVideoMode(MODE_TANDY);
  if (hercules) initHercules();
  if (cga) setVideoMode(MODE_CGA);
}

void showLevelNumber(word stage)
{
  register word y, width;
  word x, color;
  bonusLines[TALLY_LOADING][LOADING_DIGIT] = '0' + stage;
  clearPage(0, &page1);
  y = WAIT_ROW;
  color = WHITE;
  width = length(bonusLines[TALLY_WAIT]);
  width <<= FONT_SHIFT;
  x = MID_X - (width >> 1);
  y <<= FONT_SHIFT;
  y += FONT_HEIGHT;
  drawCaption(x, y, bonusLines[TALLY_WAIT], color, 0, &page1);
  y = LOADING_ROW;
  color = WHITE;
  width = length(bonusLines[TALLY_LOADING]);
  width <<= FONT_SHIFT;
  x = MID_X - (width >> 1);
  y <<= FONT_SHIFT;
  y += FONT_HEIGHT;
  drawCaption(x, y, bonusLines[TALLY_LOADING], color, 0, &page1);
  copyPage(&page1, &page0, COPY_FADE);
}

/* The executable calls this empty routine after stage sprite loading. Retain
   the call and its stack argument. */
void spriteCountHook(word index)
{
  (void)index;
}
