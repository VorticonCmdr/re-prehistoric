#include "stage.h"
#include "arena.h"
enum exitPhase {
  FIGHTING = 0, WAIT_FOR_RIDE = 1, BOARDING = 2, RIDING = 3, RIDE_DONE = 100
};
enum {
  BOSS_STEP = 6, RIGHT_TURN = 270, RIGHT_RESET = 240, LEFT_TURN_MARGIN = 10,
  WALK_FRAMES = 5, TURN_FRAME = 34, TURN_MASK = 3, CENTER_LEFT = 100,
  CENTER_RIGHT = 170, CENTER_FRAME = 32, OUTER_FRAME = 33, OUTER_Y = 5,
  PART_ONE_X = 3, PART_ONE_Y = 4, PART_ONE_ID = 5, PART_TWO_X = 6, PART_TWO_Y = 7,
  PART_TWO_ID = 8, PART_THREE_X = 9, PART_THREE_Y = 10, PART_THREE_ID = 11,
  HURT_LEFT = 55, HURT_RIGHT = 86, HURT_Y = 9, HURT_FRAME = 31, SPRING_LEFT = 139,
  SPRING_RIGHT = 165, SPRING_POWER = 40, SPRING_X = 150, SPAWN_X = 210,
  MIRROR_BODY = 30, MIRROR_HEAD = 31, MIRROR_BODY_LOW = 32, MIRROR_BODY_HIGH = 33,
  MIRROR_WALK_A = 35, MIRROR_WALK_B = 36, MIRROR_WALK_C = 37, MIRROR_WALK_D = 38,
  MIRROR_WALK_E = 39, MIRROR_WALK_F = 40, MIRROR_WALK_G = 41, MIRROR_WALK_H = 42,
  MIRROR_WALK_I = 43, MIRROR_WALK_J = 44, LAST_BOSS_MIRROR = 13, CONTACT_Y = 130,
  CLUB_REACH = 30, LEFT_EDGE = 80, LEFT_TARGET = 55, RIGHT_EDGE = 105,
  RIGHT_TARGET = 145, DAMAGE_TICKS = 6, CONTACT_LEFT = 78, CONTACT_RIGHT = 50,
  REVERSE_LEFT = 25, REVERSE_RIGHT = 90, VICTORY_RIGHT = 220, VICTORY_LEFT = 20,
  BOARD_BACK = 60, BOARD_FRONT = 20, RIDE_Y = 119, BOARD_STEP = 8,
  RIDING_X_OFFSET = 12, RIDING_FRAME = 59, EXIT_X = 360
};

#include "levels.h"

extern int facingRight[], facingLeft[], jumpFrames[];
/* Choose the part table by facing and animate the turn separately. */
static void moveBoss(void)
{
  register word offset, sprite;
  int *parts;
  int y;
  if (!turnPhase4 && changeRoom != BOARDING) {
    if (!bossFacesLeft4) {
      bossX += BOSS_STEP;
      if (bossX > RIGHT_TURN && changeRoom != RIDING) {
        bossX = RIGHT_RESET;
        turnPhase4 = 1;
        bossFacesLeft4 = 1;
      }
    } else {
      bossX -= BOSS_STEP;
      if (bossX < -LEFT_TURN_MARGIN) {
        bossX = LEFT_TURN_MARGIN;
        turnPhase4 = 1;
        bossFacesLeft4 = 0;
      }
    }
    ++walkPhase4;
    if (walkPhase4 == WALK_FRAMES)
      walkPhase4 = 0;
  }
  if (turnPhase4) {
    queueSprite(0, bossX, bossY4, TURN_FRAME, 0);
    ++turnPhase4;
    turnPhase4 &= TURN_MASK;
  } else {
    y = 0;
    if (bossX > CENTER_LEFT && bossX < CENTER_RIGHT)
      sprite = CENTER_FRAME;
    else {
      y = OUTER_Y;
      sprite = OUTER_FRAME;
    }
    offset = walkPhase4;
    offset <<= 3;
    offset += walkPhase4 << 2;
    if (!bossFacesLeft4)
      parts = &facingRight[offset];
    else
      parts = &facingLeft[offset];
    queueSprite(0, bossX + parts[PART_ONE_X], bossY4 + parts[PART_ONE_Y], parts[PART_ONE_ID], bossFacesLeft4);
    queueSprite(0, bossX + parts[PART_TWO_X], bossY4 + parts[PART_TWO_Y], parts[PART_TWO_ID], bossFacesLeft4);
    if (!damagePhase4 && !changeRoom)
      queueSprite(0, bossX + parts[PART_THREE_X], bossY4 + parts[PART_THREE_Y], parts[PART_THREE_ID], bossFacesLeft4);
    else {
      if (!bossFacesLeft4)
        queueSprite(0, bossX - HURT_LEFT, bossY4 + HURT_Y, HURT_FRAME, 0);
      else
        queueSprite(0, bossX + HURT_RIGHT, bossY4 + HURT_Y, HURT_FRAME, 1);
      --damagePhase4;
    }
    queueSprite(0, bossX + parts[0], bossY4 + y + parts[1], sprite, bossFacesLeft4);
  }
}

static void trampoline(void)
{
  register int pair;
  if (!springPhase4 && playerX > SPRING_LEFT && playerX < SPRING_RIGHT && playerY == ARENA_FLOOR && !deathPhase) {
    launched = springPhase4 = 1;
    jumpPower = SPRING_POWER;
  }
  pair = springPhase4;
  pair <<= 1;
  queueSprite(0, SPRING_X, jumpFrames[pair], jumpFrames[pair + 1], 0);
  if (springPhase4) {
    playerY -= SPRING_RISE;
    ++springPhase4;
    springPhase4 &= SPRING_MASK;
  }
}

static void resetStage(void)
{
  blinkTime = READY_TICKS;
  changeRoom = FIGHTING;
  shieldPhase = roomNumber = stageResetWord = 0;
  shieldTicks = RETURN_SHIELD;
  playerX = SPAWN_X;
  playerY = -ENTRY_HEIGHT;
  deathPhase = ghostPhase = attackFrames = strongClub = climbing = launched = respawnResetSecond = respawnResetFirst = walkPhase = playerFacesLeft = 0;
  rideOrEntryTimer = ENTRY_TICKS;
  bossBar4 = BAR_FULL;
  springPhase4 = bossFacesLeft4 = walkPhase4 = turnPhase4 = damagePhase4 = 0;
  bossX = BOSS_START_X;
  bossY4 = BOSS_START_Y;
}
/* Only hits on the exposed side shorten the boss bar. */
void level4(void)
{
  byte backPageIndex;
  struct page *screen;
  /* TC15 lines 8 */
  showLevelNumber(STAGE_FOUR);
  loadImage(secondArenaName, &page3, 0);
  if (vga) {
    arenaPaletteRed = ARENA_RED;
    arenaPaletteGreen = 0;
    arenaPaletteBlue = ARENA_BLUE;
  }
  spriteBase = charsetIndex;
  nextSprite = spriteBase + loadSprites(spriteBase, spriteFile4, 0);
  initSpriteTables();
  cacheMirror(MIRROR_BODY);
  cacheMirror(MIRROR_HEAD);
  cacheMirror(MIRROR_BODY_LOW);
  cacheMirror(MIRROR_BODY_HIGH);
  cacheMirror(MIRROR_WALK_A);
  cacheMirror(MIRROR_WALK_B);
  cacheMirror(MIRROR_WALK_C);
  cacheMirror(MIRROR_WALK_D);
  cacheMirror(MIRROR_WALK_E);
  cacheMirror(MIRROR_WALK_F);
  cacheMirror(MIRROR_WALK_G);
  cacheMirror(MIRROR_WALK_H);
  cacheMirror(MIRROR_WALK_I);
  cacheMirror(MIRROR_WALK_J);
  spriteCountHook(nextSprite + LAST_BOSS_MIRROR);
  copyPage(&page3, &page2, COPY_PLAIN);
  copyPage(&page2, &page1, COPY_PLAIN);
  copyPage(&page1, &page0, COPY_FADE);
  playSong(0, SONG_BOSS);
  resetStage();
  backPageIndex = 0;
  changeRoom = FIGHTING;
  invalidateScreen();
  drawArena();
  while (!changeRoom && lives >= 0) {
    if (attackFrames == HIT_FRAME && playerY > CONTACT_Y) {
      if (!playerFacesLeft && !bossFacesLeft4 && playerX + CLUB_REACH > bossX - LEFT_EDGE && bossX - LEFT_TARGET > playerX) {
        damagePhase4 = DAMAGE_TICKS;
        /* TC15 lines 24 */
      }
      /* TC15 lines 15 */
      if (playerFacesLeft && bossFacesLeft4 && playerX + CLUB_REACH > bossX + RIGHT_EDGE && bossX + RIGHT_TARGET > playerX) {

        damagePhase4 = DAMAGE_TICKS;
      }
      if (damagePhase4 == DAMAGE_TICKS) {
        clubEffect();
        if (bossBar4 > BAR_EMPTY) {
          bossBar4 -= BAR_STEP;
          if (bossBar4 < BAR_EMPTY) {
            bossBar4 = BAR_EMPTY;
          }
          paintRect(bossBar4, 0, 1, BAR_HEIGHT, 0, &page2);
          refreshHud();
        }
      }
    }
    { /* Empty block retained for Turbo C jump optimization. */
    }
    /* TC15 lines 39 */
    if (!deathPhase && !shieldTicks && playerY > CONTACT_Y) {
      /* TC15 lines 88 */
      if (!bossFacesLeft4) {
        /* TC15 lines 47 */
        if (bossX - CONTACT_LEFT < playerX && bossX + CONTACT_RIGHT > playerX)
          deathPhase = ghostPhase = 1;
      } else {
        if (bossX - REVERSE_LEFT < playerX && bossX + REVERSE_RIGHT > playerX)
          deathPhase = ghostPhase = 1;
      }
    }
    moveBoss();
    trampoline();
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
    if (bossBar4 != BAR_EMPTY) continue;
    changeRoom = WAIT_FOR_RIDE;
  }
  if (playerX > VICTORY_RIGHT) {
    playerX = VICTORY_RIGHT;
  }
  if (playerX < VICTORY_LEFT) {
    playerX = VICTORY_LEFT;
  }
  if (changeRoom) {
    playerY = ARENA_FLOOR;
    playerFacesLeft = 0;
    while (changeRoom < RIDE_DONE) {
      moveBoss();
      if (changeRoom == WAIT_FOR_RIDE && bossX - BOARD_BACK < playerX && bossX - BOARD_FRONT > playerX && !bossFacesLeft4) {
        changeRoom = BOARDING;
      }
      if (changeRoom == WAIT_FOR_RIDE) {
        queueSprite(0, playerX, playerY, ARENA_IDLE, 0);
      }
      if (changeRoom == BOARDING) {
        if (playerY > RIDE_Y) {
          playerY -= BOARD_STEP;
          queueSprite(0, playerX, playerY, ARENA_AIR, 0);
        } else {
          playerY = RIDE_Y;
          changeRoom = RIDING;
        }
      }
      if (changeRoom == RIDING) {
        queueSprite(0, bossX - RIDING_X_OFFSET, RIDE_Y, RIDING_FRAME, 0);
        if (bossX > EXIT_X) {
          changeRoom = RIDE_DONE;
        }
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
    tallyStageBonus(STAGE_BONUS, STAGE_FOUR);
  } else {
    finishRoom(backPageIndex);
  }
}
