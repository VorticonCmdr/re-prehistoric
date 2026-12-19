#include "stage.h"

enum {
  CAVE_HALF_TILE = 32, CAVE_INSET = 8, CAVE_STAGGER = 16, SHAFT_GAP_X = 74,
  SHAFT_GAP_Y = 160, SHAFT_GAP_WIDTH = 10, SHAFT_GAP_HEIGHT = 38
};
enum {
  PALETTE_BYTES = 48, DAC_SHIFT = 3, FLASH_FRAMES = 20, CAVE_TILE_WIDTH = 64,
  CAVE_Y = 50, LEFT_LIMIT = 40, BONUS_SEVEN_BASE = 39, LOWER_Y = 87, LOWER_TILE = 29,
  UPPER_TILE = 31, END_TILE = 30, BONUS_FIVE_BASE = 26, BONUS_THREE_BASE = 22,
  BONUS_TILE_COUNT = 32, LAST_BONUS_TILE = 31, SHAFT_OVERLAY = 32, SHAFT_RIGHT = 183,
  SHAFT_LEFT = 85, CAVE_START_X = 8, CAVE_START_Y = 139, SHAFT_START_X = 86,
  SHAFT_START_Y = 159, SHAFT_EXIT_Y = 150
};

#include "levels.h"
extern byte savedRed[DAC_ENTRIES], savedGreen[DAC_ENTRIES], savedBlue[DAC_ENTRIES];
extern byte paletteBackup[PALETTE_BYTES];

void saveColors(void)
{
  register unsigned rgbOffset, colorIndex;
  colorIndex = rgbOffset = 0;
  for (; colorIndex < PALETTE_SIZE; ++colorIndex) {
    paletteBackup[rgbOffset++] = savedRed[colorIndex];
    paletteBackup[rgbOffset++] = savedGreen[colorIndex];
    paletteBackup[rgbOffset++] = savedBlue[colorIndex];
  }
}

void restoreColors(void)
{
  register unsigned rgbOffset, colorIndex;
  colorIndex = rgbOffset = 0;
  for (; colorIndex < PALETTE_SIZE; ++colorIndex) {
    savedRed[colorIndex] = paletteBackup[rgbOffset++];
    savedGreen[colorIndex] = paletteBackup[rgbOffset++];
    savedBlue[colorIndex] = paletteBackup[rgbOffset++];
  }
}

/* Each preset stores three bits per component. Expand to VGA DAC values. */
#define PRESET(presetId) \
  extern byte colors##presetId[PALETTE_BYTES]; \
  void loadColors##presetId(void) \
  { \
    register unsigned rgbOffset, colorIndex; \
    colorIndex = rgbOffset = 0; \
    for (; colorIndex < PALETTE_SIZE; ++colorIndex) { \
      savedRed[colorIndex] = colors##presetId[rgbOffset++] << DAC_SHIFT; \
      savedGreen[colorIndex] = colors##presetId[rgbOffset++] << DAC_SHIFT; \
      savedBlue[colorIndex] = colors##presetId[rgbOffset++] << DAC_SHIFT; \
    } \
  }

PRESET(0)
PRESET(1)
PRESET(2)
PRESET(3)
PRESET(4)
PRESET(5)

extern byte paletteIndex;
extern int limitX, limitY, returnX, returnY;
extern int ends1[], ends5[], ends7[], bonusTiles[];
extern char bonusBackground[], mainBackground[];
extern void clearPage(word, struct page *);
extern void applyPalette(void), waitRetrace(void);
extern void markPixel(word x, word y);

void flashScreen(void)
{
  register word colorIndex, intensity;
  word frame;
  if (vga) {
    saveColors();
    for (frame = 0; frame < FLASH_FRAMES; ++frame) {
      if (frame & 1) intensity = DAC_MAX;
      else intensity = 0;
      for (colorIndex = 0; colorIndex < PALETTE_SIZE; ++colorIndex) {
        savedRed[colorIndex] = savedGreen[colorIndex] = savedBlue[colorIndex] = intensity;
        intensity ^= DAC_MAX;
      }
      paletteIndex = 0;
      applyPalette();
      waitRetrace();
    }
    paletteIndex = 0;
    restoreColors();
    applyPalette();
  }
}

static void bonus1(word room)
{
  register int x;
  register word index;
  copyPage(&page3, &page2, COPY_PLAIN);
  paintRect(0, PLAYFIELD_TOP, LAST_X, PLAYFIELD_EXTENT, 0, &page2);
  for (index = 0; index < PLANE_BYTES; ++index)
    collision[index] = 0;
  for (x = -CAVE_HALF_TILE; x < ends1[room]; x += CAVE_TILE_WIDTH)
    drawSprite(x, CAVE_Y, caveBase + 1, 0, &page2);
  drawSprite(x, CAVE_Y, caveBase, 0, &page2);
  for (x = 0; x < SCREEN_WIDTH; ++x)
    markPixel(x, CAVE_BOTTOM);
  limitX = ends1[room] - CAVE_INSET;
  limitY = LEFT_LIMIT;
}

static void bonus7(word room)
{
  register int x;
  register word index;
  copyPage(&page3, &page2, COPY_PLAIN);
  paintRect(0, PLAYFIELD_TOP, LAST_X, PLAYFIELD_EXTENT, 0, &page2);
  for (index = 0; index < PLANE_BYTES; ++index)
    collision[index] = 0;
  for (x = -CAVE_STAGGER; x <= ends7[room - BONUS_SEVEN_BASE] - CAVE_HALF_TILE; x += CAVE_TILE_WIDTH) {
    drawSprite(x, LOWER_Y, elementBase + LOWER_TILE, 0, &page2);
    drawSprite(x + CAVE_STAGGER, CAVE_Y, elementBase + UPPER_TILE, 0, &page2);
  }
  drawSprite(x, LOWER_Y, elementBase + END_TILE, 0, &page2);
  for (x = 0; x < SCREEN_WIDTH; ++x)
    markPixel(x, CAVE_BOTTOM);
  limitX = ends7[room - BONUS_SEVEN_BASE] - CAVE_INSET;
  limitY = LEFT_LIMIT;
}

static void bonus5(word room)
{
  register int x;
  register word index;
  copyPage(&page3, &page2, COPY_PLAIN);
  paintRect(0, PLAYFIELD_TOP, LAST_X, PLAYFIELD_EXTENT, 0, &page2);
  for (index = 0; index < PLANE_BYTES; ++index)
    collision[index] = 0;
  for (x = -CAVE_HALF_TILE; x < ends5[room - BONUS_FIVE_BASE]; x += CAVE_TILE_WIDTH)
    drawSprite(x, CAVE_Y, caveBase + 1, 0, &page2);
  drawSprite(x, CAVE_Y, caveBase, 0, &page2);
  for (x = 0; x < SCREEN_WIDTH; ++x)
    markPixel(x, CAVE_BOTTOM);
  limitX = ends5[room - BONUS_FIVE_BASE] - CAVE_INSET;
  limitY = LEFT_LIMIT;
}

static void bonus3(word room)
{
  register word tile, pos;
  word index;
  int x;
  clearPage(0, &page2);
  for (index = 0; index < PLANE_BYTES; ++index) collision[index] = 0;
  room -= BONUS_THREE_BASE;
  pos = 0;
  if (!(room & 1)) pos = BONUS_TILE_COUNT;
  pos *= PLACEMENT_WORDS;
  for (index = 0; index <= LAST_BONUS_TILE; ++index) {
    x = bonusTiles[pos];
    x >>= TILE_SHIFT;
    x <<= TILE_SHIFT;
    tile = bonusTiles[pos + TILE_ID];
    if (tile == SHAFT_SOURCE_TOP) tile = SHAFT_TOP;
    if (tile == SHAFT_SOURCE_MID) tile = SHAFT_MID;
    if (tile == SHAFT_SOURCE_BASE) tile = SHAFT_BASE;
    if (tile == SHAFT_SOURCE_SIDE) tile = SHAFT_SIDE;
    if (tile < SHAFT_MID) {
      drawSprite(x, bonusTiles[pos + 1], elementBase + tile - 1, 0, &page2);
      markTerrain(tile - 1, x, bonusTiles[pos + 1]);
    } else {
      drawSprite(x, bonusTiles[pos + 1], caveBase + tile - SHAFT_MID, 0, &page2);
    }
    pos += PLACEMENT_WORDS;
  }
  paintRect(SHAFT_GAP_X, SHAFT_GAP_Y, SHAFT_GAP_WIDTH, SHAFT_GAP_HEIGHT, 0, &page2);
  drawSprite(0, 0, elementBase + SHAFT_OVERLAY, 0, &page2);
  limitX = SHAFT_RIGHT;
  limitY = SHAFT_LEFT;
}

/* Save the return position and VGA colors before loading the bonus scene.
   The stage selects the tile mapping while the room selects the object list. */
void enterBonusRoom(register word stage, word room)
{
  register word effectSlot;
  byte backPageIndex, roomVisible;
  struct page *screen;
  roomVisible = 0;
  returnX = playerX;
  returnY = playerY;
  if (stage == RESOURCE_ONE || stage == RESOURCE_FIVE || stage == RESOURCE_SEVEN) {
    playerX = savedX = CAVE_START_X;
    playerY = savedY = CAVE_START_Y;
  }
  if (stage == RESOURCE_THREE) {
    playerX = savedX = SHAFT_START_X;
    playerY = savedY = SHAFT_START_Y;
  }
  playerFacesLeft = 0;
  changeRoom = launched = deathPhase = ghostPhase = bonusEntry = 0;
  if (vga) saveColors();
  if (stage == RESOURCE_ONE && vga) loadColors1();
  if (stage == RESOURCE_THREE && vga) loadColors2();
  if (stage == RESOURCE_THREE && (planar || tandy)) selectImageColors(bonusBackground);
  if (stage == RESOURCE_FIVE && vga) loadColors4();
  if (stage == RESOURCE_SEVEN && vga) loadColors5();
  while (lives >= 0 && !changeRoom) {
    setClipBottom(LAST_Y);
    if (stage == RESOURCE_ONE) bonus1(room);
    if (stage == RESOURCE_THREE) bonus3(room);
    if (stage == RESOURCE_FIVE) bonus5(room);
    if (stage == RESOURCE_SEVEN) bonus7(room);
    selectRoom(extraObjects, room);
    startRoom();
    backPageIndex = 0;
    changeRoom = 0;
    drawScore();
    drawLives();
    drawTime();
    drawFood();
    drawHealth();
    for (effectSlot = 0; effectSlot < EFFECT_SLOTS; ++effectSlot)
      effects[effectSlot].active = 0;
    projectileDirection = 0;
    clearEnemies = 0;
    onPlatform = 0;
    invalidateScreen();
    while (!changeRoom && lives >= 0) {
      if (clockFrames++ > CLOCK_LIMIT) {
        if (remaining) {
          --remaining;
        } else {
          if (!deathPhase) {
            shieldTicks = 0;
            deathPhase = 1;
            ghostPhase = 1;
          }
        }
        drawTime();
        clockFrames = 0;
      }
      drawReady();
      drawEffects();
      onPlatform = 0;
      updateObjects();
      moveProjectile();
      moveLeft = moveRight = moveDown = moveUp = 0;
      readControls();
      moveUp = inputUp;
      moveDown = inputDown;
      moveLeft = inputLeft;
      moveRight = inputRight;
      handleInput();
      updatePlayer();
      if (!changeRoom) {
        checkPlayer();
        if (lives >= 0 && !deathPhase) drawShield();
      }
      if (!backPageIndex) {
        screen = &page1;
      } else {
        screen = &page0;
      }
      if (planar || vga)
        backPageIndex ^= 1;
      eraseSprites(screen);
      paintSprites(screen);
      if (!roomVisible) {
        copyPage(&page1, &page0, COPY_FADE);
        roomVisible = 1;
      }
      presentFrame(screen);
      paceFrame(FRAME_DELAY);
      syncFrame();
      if (deathPhase || climbing) continue;
      if (playerX < ROOM_LEFT && (stage == RESOURCE_ONE || stage == RESOURCE_FIVE ||
          stage == RESOURCE_SEVEN))
        changeRoom = 1;
      if (stage == RESOURCE_THREE) {
        if (playerX < SHAFT_START_X && playerY > SHAFT_EXIT_Y) changeRoom = 1;
        else if (playerX < SHAFT_LEFT) playerX = SHAFT_LEFT;
      }
      if (playerX > limitX) playerX = limitX;
    }
  }
  finishRoom(backPageIndex);
  playerX = savedX = returnX;
  playerY = savedY = returnY;
  changeRoom = launched = 0;
  if (vga) restoreColors();
  if ((planar || tandy) && stage == RESOURCE_THREE)
    selectImageColors(mainBackground);
}
