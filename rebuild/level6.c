#include "stage.h"
#include "arena.h"

enum {
  SPRING_LEFT = 99, SPRING_RIGHT = 125, SPRING_POWER = 70, SPRING_X = 110,
  ATTACK_MASK = 31, ATTACK_RESTART = 7, ATTACK_DELAY = 15, ATTACK_END = 21,
  LEFT_PART_X = 80, RIGHT_PART_X = 208, PART_Y = 7, FIRST_ATTACK = 16,
  RIGHT_PART_BASE = 3, FIRST_STRIKE = 17, UPPER_RIGHT = 180, UPPER_LEFT = 120,
  UPPER_Y = 40, COLUMN_LEFT = 100, COLUMN_RIGHT = 130, SECOND_STRIKE = 18,
  LOWER_TOP = 120, LOWER_BOTTOM = 130, LOWER_LEFT = 92, LOWER_RIGHT = 150,
  TARGET_Y = 50, TARGET_X = 182, HIT_PHASE = 19, HIT_PART = 6, SPAWN_X = 60,
  THIRD_PART = 2, FOURTH_PART = 3, PART_COUNT = 7, DEFEATED_PART = 2, VICTORY_X = 213,
  VICTORY_SHAPE = 49, VICTORY_TICKS = 30, LANDING_Y = 160, FALL_STEP = 4,
  VICTORY_FLOOR = 167, VICTORY_BASE = 52, VICTORY_FRAMES = 4
};

#include "levels.h"

extern int springFrames[], bossFrames[], attackPhase6;
extern word springPhase6;
extern char bossPartFile1[], bossPartFile2[], bossPartFile3[], bossPartFile4[];

static void trampoline(void)
{
  register int pair;
  if (!springPhase6 && playerX > SPRING_LEFT && playerX < SPRING_RIGHT &&
      playerY == ARENA_FLOOR && !deathPhase) {
    launched = springPhase6 = 1;
    jumpPower = SPRING_POWER;
  }
  pair = springPhase6;
  pair <<= 1;
  queueSprite(0, SPRING_X, springFrames[pair], springFrames[pair + 1], 0);
  if (springPhase6) {
    playerY -= SPRING_RISE;
    ++springPhase6;
    springPhase6 &= SPRING_MASK;
  }
}

/* The two stamped parts change together. Test their damaging frames
   separately from the short interval when a club swing can hit the boss. */
static void updateBossAttack(void)
{
  ++attackPhase6;
  attackPhase6 &= ATTACK_MASK;
  if (!attackPhase6)
    attackPhase6 = ATTACK_RESTART;
  if (attackPhase6 > ATTACK_DELAY && attackPhase6 < ATTACK_END) {
    stampSprite(LEFT_PART_X, PART_Y, elementBase + bossFrames[attackPhase6 - FIRST_ATTACK], 0,
        &page2);
    stampSprite(RIGHT_PART_X, PART_Y,
        elementBase + bossFrames[attackPhase6 - FIRST_ATTACK] + RIGHT_PART_BASE, 0, &page2);
    refreshArena();
    if (attackPhase6 == FIRST_STRIKE && !deathPhase && !shieldTicks) {
      if (playerX < UPPER_RIGHT && playerX > UPPER_LEFT && playerY < UPPER_Y)
        deathPhase = ghostPhase = 1;
      if (playerX > COLUMN_LEFT && playerX < COLUMN_RIGHT)
        deathPhase = ghostPhase = 1;
    }
    if (attackPhase6 == SECOND_STRIKE && !deathPhase && !shieldTicks && playerY > LOWER_TOP &&
        playerY < LOWER_BOTTOM && playerX > LOWER_LEFT && playerX < LOWER_RIGHT)
      deathPhase = ghostPhase = 1;
  } else if (attackFrames == HIT_FRAME && playerY < TARGET_Y && playerX > TARGET_X) {
    clubEffect();
    attackPhase6 = HIT_PHASE;
    stampSprite(LEFT_PART_X, PART_Y, elementBase, 0, &page2);
    stampSprite(RIGHT_PART_X, PART_Y, elementBase + HIT_PART, 0, &page2);
    refreshArena();
    if (bossBar6 > BAR_EMPTY) {
      bossBar6 -= BAR_STEP;
      if (bossBar6 < BAR_EMPTY)
        bossBar6 = BAR_EMPTY;
      paintRect(bossBar6, 0, 1, BAR_HEIGHT, 0, &page2);
      refreshHud();
    }
  }
}

static void resetStage(void)
{
  blinkTime = READY_TICKS;
  changeRoom = 0;
  shieldPhase = roomNumber = stageResetWord = 0;
  shieldTicks = RETURN_SHIELD;
  playerX = SPAWN_X;
  playerY = -ENTRY_HEIGHT;
  deathPhase = ghostPhase = attackFrames = strongClub = climbing = launched =
      respawnResetSecond = respawnResetFirst = walkPhase = playerFacesLeft = 0;
  rideOrEntryTimer = ENTRY_TICKS;
  bossBar6 = BAR_FULL;
  springPhase6 = walkPhase6 = attackPhase6 = damagePhase6 = 0;
  bossStartX6 = BOSS_START_X;
  bossStartY6 = BOSS_START_Y;
}

void level6(void)
{
  register word victoryFrame;
  byte backPageIndex;
  struct page *screen;

  showLevelNumber(STAGE_SIX);
  loadImage(thirdArenaName, &page3, 0);
  spriteBase = charsetIndex;
  elementBase = spriteBase + loadSprites(spriteBase, spriteFile6, 0);
  loadSprites(elementBase, bossPartFile1, 1);
  loadSprites(elementBase + 1, bossPartFile2, 1);
  loadSprites(elementBase + THIRD_PART, bossPartFile3, 1);
  loadSprites(elementBase + FOURTH_PART, bossPartFile4, 1);
  nextSprite = elementBase + PART_COUNT;
  spriteCountHook(nextSprite - 1);
  initSpriteTables();
  copyPage(&page3, &page2, COPY_PLAIN);
  attackPhase6 = ATTACK_DELAY;
  updateBossAttack();
  copyPage(&page2, &page1, COPY_PLAIN);
  copyPage(&page1, &page0, COPY_FADE);
  playSong(0, SONG_BOSS);
  resetStage();
  backPageIndex = 0;
  changeRoom = 0;
  invalidateScreen();
  drawArena();
  while (!changeRoom && lives >= 0) {
    trampoline();
    updateBossAttack();
    moveLeft = moveRight = moveDown = moveUp = 0;
    readControls();
    moveUp = inputUp;
    moveDown = inputDown;
    moveLeft = inputLeft;
    moveRight = inputRight;
    handleInput();
    arenaMovement();
    arenaCollision();
    if (lives >= 0 && !rideOrEntryTimer) {
      arenaPlayer();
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
    presentFrame(screen);
    if (playerX < ARENA_LEFT) {
      playerX = ARENA_LEFT;
    }
    if (playerX > ARENA_RIGHT) {
      playerX = ARENA_RIGHT;
    }
    paceFrame(FRAME_DELAY);
    syncFrame();
    if (bossBar6 != BAR_EMPTY) continue;
    changeRoom = 1;
  }
  if (changeRoom) {
    victoryFrame = 0;
    stampSprite(LEFT_PART_X, PART_Y, elementBase + DEFEATED_PART, 0, &page2);
    refreshArena();
    drawSprite(VICTORY_X, PART_Y, spriteBase + VICTORY_SHAPE, 0, &page2);
    while (changeRoom < VICTORY_TICKS) {
      if (playerY < LANDING_Y) {
        playerY += FALL_STEP;
        queueSprite(0, playerX, playerY, ARENA_AIR, playerFacesLeft);
      } else {
        ++changeRoom;
        queueSprite(0, playerX, VICTORY_FLOOR, ARENA_IDLE, 0);
      }
      queueSprite(0, RIGHT_PART_X, PART_Y, victoryFrame + VICTORY_BASE, 0);
      ++victoryFrame;
      if (victoryFrame == VICTORY_FRAMES) {
        victoryFrame = 0;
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
      presentFrame(screen);
      waitTicks(FRAME_DELAY);
    }
    finishRoom(backPageIndex);
    tallyStageBonus(STAGE_BONUS, STAGE_SIX);
  } else {
    finishRoom(backPageIndex);
  }
}
