#include "stage.h"
#include "arena.h"

enum arenaSlot {
  SLOT_STATE = 0, SLOT_DIRECTION = 1, SLOT_X = 2, SLOT_PHASE = 3, SLOT_WORDS = 4
};
enum arenaEnemyState {
  SLOT_FREE = 0, SLOT_WALKING = 1, SLOT_HIT = 2
};

/* Arena HUD and player animation */
enum {
  COUNT_DIGITS = 2, HUD_INK = 15, HUD_PAPER = 9, COUNT_X = 48, COUNT_Y = 8,
  GHOST_BASE = 17, ARENA_LOW_TIME = 30, ARENA_TIME_BONUS = 10, ENTRY_SPRITE = 49,
  ENTRY_STEP = 4, ARENA_JUMP = 17, SHIELD_BASE = 27
};

/* Boss poses and damage */
enum {
  DAMAGE_X = 136, DAMAGE_LOW_Y = 170, DAMAGE_LOW = 39, DAMAGE_HIGH_Y = 168,
  DAMAGE_HIGH = 40, DAMAGE_END = 3, WOUNDED_BAR = 290, REST_X = 137, REST_Y = 177,
  REST_FRAME = 38, POSE_WORDS = 6, FIRST_Y = 1, FIRST_ID = 2, SECOND_X = 3,
  SECOND_Y = 4, SECOND_ID = 5, ATTACK_END = 6, POSE_X = 134, POSE_Y = 50,
  IDLE_FRAME = 35
};

/* Enemy spawning, movement and contact */
enum {
  ACTIVE_SLOT_WORDS = 16, SPAWN_ROLL = 100, SPAWN_SPLIT = 50, RIGHT_SPAWN = 360,
  LEFT_SPAWN_MARGIN = 40, ENEMY_FRAMES = 4, SPAWN_JITTER = 10, SPAWN_BASE = 30,
  ENEMY_FRAME_MASK = 3, WALK_LEFT = 45, ENEMY_STEP = 4, LEFT_MARGIN = 100,
  WALK_RIGHT = 41, RIGHT_BOUND = 400, ENEMY_Y = 164, REACH_RIGHT = 40, REACH_MIN = 3,
  ENEMY_CONTACT_Y = 10, REACH_LEFT = 36, ENEMY_CONTACT_X = 30, HIT_LEFT = 42,
  RECOIL_STEP = 16, HIT_RIGHT = 46
};

/* Arena setup, blinking and attack window */
enum {
  SPAWN_X = 60, FIRST_BLINK = 40, RESERVED_SLOTS = 7, BACKDROP_X = 144,
  BACKDROP_Y = 15, HEAD_X = 151, HEAD_Y = 21, HEAD_SHAPE = 29, IDLE_SHAPE = 34,
  REST_SHAPE = 37, BLINK_DELAY = 49, BLINK_CLOSED = 52, BLINK_REOPEN = 53,
  EYE_PRIORITY = 4, EYE_X = 155, EYE_Y = 39, EYE_HALF = 33, BLINK_CLOSING = 51,
  BLINK_END = 54, EYE_SHUT = 34, BLINK_RANGE = 30, BLINK_MIN = 20, STRIKE_MIN_X = 96,
  STRIKE_MAX_X = 129, CONTACT_X = 120, PUSH_BACK = 20
};

/* Victory animation */
enum {
  VICTORY_TICKS = 18, UPPER_LEFT_X = 160, UPPER_Y = 17, VICTORY_A_TL = 51,
  UPPER_RIGHT_X = 224, VICTORY_A_TR = 52, LOWER_A_LEFT = 164, LOWER_Y = 79,
  VICTORY_A_BL = 53, LOWER_A_RIGHT = 228, VICTORY_A_BR = 54, VICTORY_PRIORITY = 15,
  VICTORY_B_TL = 55, VICTORY_B_TR = 56, LOWER_B_LEFT = 165, VICTORY_B_BL = 57,
  LOWER_B_RIGHT = 229, VICTORY_B_BR = 58, VICTORY_DELAY = 15
};

#include "levels.h"

extern int ghostX, ghostY, firePressed, dxPlayer, dyPlayer;
extern word deathFrames[], walkFrames[], steps[], swingFrames[], bossParts[], enemyFrames[];
extern int walkOffsets[], enemies[];
extern void formatNumber(char *, long);
extern void appendString(char *, char *);
extern void drawOpaqueText();

void drawArena(void)
{
  register word pad, len;

  char number[DIGIT_CAPACITY], digits[DIGIT_CAPACITY];
  word x, y;
  formatNumber(number, lives);
  len = 0;
  while (number[len]) ++len;
  pad = 0;
  while (pad < COUNT_DIGITS - len) {
    digits[pad++] = '0';
  }
  digits[pad] = 0;
  appendString(digits, number);
  x = HUD_INK;
  y = HUD_PAPER;
  drawOpaqueText(COUNT_X, COUNT_Y, digits, x, y, 0, &page2);
  refreshHud();
}

static void loseLife(void)
{
  register word sprite;
  if (deathPhase == 1) {
    ghostX = playerX;
    ghostY = playerY;
  }
  if (deathPhase < DEATH_FRAMES) {
    sprite = deathFrames[deathPhase - 1];
    queueSprite(1, playerX - DEATH_X_OFFSET, playerY, sprite, 0);
    ++deathPhase;
  } else {
    if (ghostPhase) {
      sprite = ghostPhase;
      sprite &= 1;
      sprite += GHOST_BASE;
      ++ghostPhase;
      ghostY -= GHOST_STEP;
      queueSprite(1, ghostX, ghostY, sprite, 0);
      if (firePressed) ghostY = -1;
      if (ghostY > 0) return;
    }
    ghostPhase = 0;
    playerX = savedX;
    playerY = savedY;
    shieldTicks = RETURN_SHIELD;
    playerFacesLeft = 0;
    walkPhase = 0;
    respawnResetFirst = 0;
    respawnResetSecond = 0;
    launched = 0;
    deathPhase = ghostPhase = attackFrames = strongClub = 0;
    --lives;
    if (lives >= 0) drawArena();
    if (remaining < ARENA_LOW_TIME) remaining += ARENA_TIME_BONUS;
    clockFrames = 0;
  }
}

/* All three boss arenas use this movement path. The entry counter drops the
   player into the ring before normal jumping and attack logic starts. */
void arenaMovement(void)
{
  register word step, airborne;
  word sprite;
  airborne = 0;
  if (lives < 0) return;
  if (rideOrEntryTimer) {
    queueSprite(1, playerX + (rideOrEntryTimer & 1), playerY, ENTRY_SPRITE, 0);
    playerY += ENTRY_STEP;
    --rideOrEntryTimer;
    return;
  }
  if (deathPhase) {
    loseLife();
    return;
  }
  sprite = 1;
  dxPlayer = dyPlayer = 0;
  step = 0;
  if (!launched && playerY < ARENA_FLOOR) {
    airborne = 1;
    sprite = ARENA_AIR;
    do {
      ++playerY;
      ++step;
    } while (step < FALL_LIMIT_PER_FRAME && playerY < ARENA_FLOOR);
  }
  if (moveLeft && !attackFrames) {
    step = AIR_STEP;
    if (!airborne && !launched) {
      ++walkPhase;
      if (walkPhase > LAST_WALK_PHASE) walkPhase = 0;
      sprite = walkFrames[walkPhase];
      step = steps[walkPhase];
      if (playerFacesLeft == 1) dxPlayer = -walkOffsets[walkPhase];
    }
    if (playerFacesLeft != 1 && !airborne && !launched) sprite = ARENA_IDLE;
    playerFacesLeft = 1;
    playerX -= step;
    if (launched) playerX -= JUMP_DRIFT;
  }
  if (moveRight && !attackFrames) {
    step = AIR_STEP;
    if (!airborne && !launched) {
      ++walkPhase;
      if (walkPhase > LAST_WALK_PHASE) walkPhase = 0;
      sprite = walkFrames[walkPhase];
      step = steps[walkPhase];
      if (!playerFacesLeft) dxPlayer = walkOffsets[walkPhase];
    }
    if (playerFacesLeft && !airborne && !launched) sprite = ARENA_IDLE;
    playerFacesLeft = 0;
    playerX += step;
    if (launched) playerX += JUMP_DRIFT;
  }
  if (launched) {
    step = 0;
    do {
      ++launched;
      ++step;
      if (launched == JUMP_SOUND_TICK && (jumpPower & JUMP_MASK) > NORMAL_JUMP) springEffect();
      if (jumpPower - JUMP_SLOW_ZONE < launched && launched < jumpPower) --playerY;
      if (jumpPower - JUMP_FAST_ZONE > launched) playerY -= JUMP_RISE;
      if (launched > jumpPower) {
        launched = 0;
        airborne = 1;
      }
    } while (launched && step < JUMP_SUBSTEPS);
    sprite = ARENA_AIR;
  }
  if (!airborne && !launched && moveUp) {
    launched = 1;
    jumpPower = ARENA_JUMP;
  }
  if (attackFrames) {
    step = ATTACK_TICKS;
    step -= attackFrames;
    if (launched || airborne) step += AIR_SWING_OFFSET;
    step <<= 1;
    sprite = swingFrames[step];
    dyPlayer = swingFrames[step + 1];
    if (moveLeft) {
      playerFacesLeft = 1;
      playerX -= AIR_STEP;
    }
    if (moveRight) {
      playerFacesLeft = 0;
      playerX += AIR_STEP;
    }
  }
  if (!launched && !airborne && !deathPhase) {
    savedX = playerX;
    savedY = playerY;
  }
  queueSprite(1, playerX + dxPlayer, playerY + dyPlayer, sprite, playerFacesLeft);
}

void arenaCollision(void)
{
  register word pos;
  register int x;
  word sprite, y, backPageIndex;
  int offsets[SWING_TABLE_WORDS] = CLUB_POSES;

  if (lives < 0) return;
  handleInput();
  if (deathPhase || rideOrEntryTimer) {
    attackFrames = 0;
    return;
  }
  if (attackFrames) {
    backPageIndex = playerFacesLeft;
    pos = ATTACK_TICKS;
    pos -= attackFrames;
    pos *= SWING_STRIDE;
    x = offsets[pos];
    y = offsets[pos + 1];
    sprite = offsets[pos + SWING_FRAME];
    if (playerFacesLeft) x = -x;
    queueSprite(0, playerX + x, playerY + y, sprite, backPageIndex);
    --attackFrames;
  }
}

void arenaPlayer(void)
{
  if (shieldTicks && shieldTicks < SHIELD_LIMIT) {
    --shieldTicks;
    shieldPhase = 1 - shieldPhase;
    if (shieldTicks > SHIELD_BLINK_TICKS || shieldPhase)
      queueSprite(SHIELD_PRIORITY, playerX - SHIELD_OFFSET_X, playerY - SHIELD_OFFSET_Y,
          SHIELD_BASE + shieldPhase, 0);
  }
}

static void damageBoss(void)
{
  if (damagePhase2) {
    if (damagePhase2 == 1)
      queueSprite(0, DAMAGE_X, DAMAGE_LOW_Y, DAMAGE_LOW, 0);
    else
      queueSprite(0, DAMAGE_X, DAMAGE_HIGH_Y, DAMAGE_HIGH, 0);
    ++damagePhase2;
    if (damagePhase2 == DAMAGE_END) {
      damagePhase2 = 0;
      if (bossBar2 > BAR_EMPTY) {
        --bossBar2;
        paintRect(bossBar2, 0, 0, BAR_HEIGHT, 0, &page2);
        paintRect(bossBar2, 0, 0, BAR_HEIGHT, 0, &page3);
        refreshHud();
      }
    }
  } else if (bossBar2 < WOUNDED_BAR)
    queueSprite(0, DAMAGE_X, DAMAGE_LOW_Y, DAMAGE_LOW, 0);
  else
    queueSprite(0, REST_X, REST_Y, REST_FRAME, 0);
}

/* Each attack pose stores two X, Y and sprite triples. Phase zero draws the
   resting pose. */
static void animateBoss(void)
{
  register word pos;
  if ((pos = attackPhase2) != 0) {
    --pos;
    pos *= POSE_WORDS;
    queueSprite(0, bossParts[pos], bossParts[pos + FIRST_Y], bossParts[pos + FIRST_ID], 0);
    queueSprite(0, bossParts[pos + SECOND_X], bossParts[pos + SECOND_Y],
        bossParts[pos + SECOND_ID], 0);
    ++attackPhase2;
    if (attackPhase2 == ATTACK_END) attackPhase2 = 0;
  } else
    queueSprite(0, POSE_X, POSE_Y, IDLE_FRAME, 0);
}

/* The arena reserves seven four-word slots. Only the first four take
   part in this loop. Each stores state, direction, X and animation phase. */
static void moveEnemies(void)
{
  register word slotOffset;
  register int x;
  word sprite;
  if (spawnDelay2) --spawnDelay2;
  for (slotOffset = 0; slotOffset < ACTIVE_SLOT_WORDS; slotOffset += SLOT_WORDS) {
    switch (enemies[slotOffset + SLOT_STATE]) {
      case SLOT_FREE:
        if (spawnDelay2) break;
        if (rand() % SPAWN_ROLL > SPAWN_SPLIT) {
          enemies[slotOffset + SLOT_DIRECTION] = 1;
          enemies[slotOffset + SLOT_X] = RIGHT_SPAWN;
        } else {
          enemies[slotOffset + SLOT_DIRECTION] = 0;
          enemies[slotOffset + SLOT_X] = -LEFT_SPAWN_MARGIN;
        }
        enemies[slotOffset + SLOT_STATE] = SLOT_WALKING;
        enemies[slotOffset + SLOT_PHASE] = rand() % ENEMY_FRAMES;
        spawnDelay2 = rand() % SPAWN_JITTER + SPAWN_BASE;
        break;
      case SLOT_WALKING:
        ++enemies[slotOffset + SLOT_PHASE];
        enemies[slotOffset + SLOT_PHASE] &= ENEMY_FRAME_MASK;
        x = enemies[slotOffset + SLOT_X];
        if (enemies[slotOffset + SLOT_DIRECTION]) {
          sprite = WALK_LEFT;
          x -= ENEMY_STEP;
          if (x < -LEFT_MARGIN) enemies[slotOffset + SLOT_STATE] = SLOT_FREE;
        } else {
          sprite = WALK_RIGHT;
          x += ENEMY_STEP;
          if (x > RIGHT_BOUND) enemies[slotOffset + SLOT_STATE] = SLOT_FREE;
        }
        enemies[slotOffset + SLOT_X] = x;
        sprite += enemyFrames[enemies[slotOffset + SLOT_PHASE]];
        queueSprite(0, x, ENEMY_Y, sprite, 0);
        if (!playerFacesLeft && attackFrames == HIT_FRAME && playerX + REACH_RIGHT > x &&
            playerX + REACH_MIN < x && playerY + SWING_HEIGHT > ENEMY_Y &&
                playerY - ENEMY_CONTACT_Y < ENEMY_Y) {
          clubEffect();
          enemies[slotOffset + SLOT_STATE] = SLOT_HIT;
          enemies[slotOffset + SLOT_DIRECTION] = 0;
        }
        if (playerFacesLeft && attackFrames == HIT_FRAME && playerX > x && x + REACH_LEFT > playerX &&
            playerY + SWING_HEIGHT > ENEMY_Y && playerY - ENEMY_CONTACT_Y < ENEMY_Y) {
          clubEffect();
          enemies[slotOffset + SLOT_STATE] = SLOT_HIT;
          enemies[slotOffset + SLOT_DIRECTION] = 1;
        }
        if (enemies[slotOffset + SLOT_STATE] == SLOT_WALKING && playerX + ENEMY_CONTACT_X > x &&
            playerX - ENEMY_CONTACT_X < x &&
            playerY + ENEMY_CONTACT_Y > ENEMY_Y && playerY - ENEMY_CONTACT_Y < ENEMY_Y &&
                !deathPhase && !shieldTicks)
          deathPhase = ghostPhase = 1;
        break;
      case SLOT_HIT:
        x = enemies[slotOffset + SLOT_X];
        if (enemies[slotOffset + SLOT_DIRECTION]) {
          sprite = HIT_LEFT;
          x -= RECOIL_STEP;
          if (x < -LEFT_MARGIN) enemies[slotOffset + SLOT_STATE] = SLOT_FREE;
        } else {
          sprite = HIT_RIGHT;
          x += RECOIL_STEP;
          if (x > RIGHT_BOUND) enemies[slotOffset + SLOT_STATE] = SLOT_FREE;
        }
        enemies[slotOffset + SLOT_X] = x;
        queueSprite(0, x, ENEMY_Y, sprite, 0);
        break;
    }
  }
}

static void resetStage(void)
{
  register word slot;
  blinkTime = READY_TICKS;
  changeRoom = 0;
  shieldPhase = roomNumber = stageResetWord = 0;
  shieldTicks = RETURN_SHIELD;
  playerX = SPAWN_X;
  playerY = -ENTRY_HEIGHT;
  deathPhase = ghostPhase = attackFrames = strongClub = launched =
      respawnResetSecond = respawnResetFirst = walkPhase = playerFacesLeft = 0;
  rideOrEntryTimer = ENTRY_TICKS;
  bossBlinkTimer = FIRST_BLINK;
  damagePhase2 = attackPhase2 = spawnDelay2 = 0;
  bossBar2 = BAR_FULL;
  for (slot = 0; slot < RESERVED_SLOTS; ++slot)
    enemies[slot * SLOT_WORDS] = 0;
  climbing = 0;
}

void level2(void)
{
  register word victoryFrame, count;
  byte backPageIndex;
  struct page *screen;

  showLevelNumber(STAGE_TWO);
  loadImage(firstArenaName, &page3, 0);
  if (vga) {
    arenaPaletteRed = ARENA_RED;
    arenaPaletteGreen = 0;
    arenaPaletteBlue = ARENA_BLUE;
  }
  spriteBase = charsetIndex;
  elementBase = spriteBase + loadSprites(spriteBase, spriteFile2, 0);
  initSpriteTables();
  count = loadSprites(elementBase, tileFile2, 0);
  spriteCountHook(elementBase + count - 1);
  copyPage(&page3, &page2, COPY_PLAIN);
  drawSprite(BACKDROP_X, BACKDROP_Y, elementBase, 0, &page2);
  drawSprite(HEAD_X, HEAD_Y, spriteBase + HEAD_SHAPE, 0, &page2);
  drawSprite(POSE_X, POSE_Y, spriteBase + IDLE_SHAPE, 0, &page2);
  drawSprite(REST_X, REST_Y, spriteBase + REST_SHAPE, 0, &page2);
  copyPage(&page2, &page0, COPY_FADE);
  playSong(0, SONG_BOSS);
  copyPage(&page3, &page2, COPY_PLAIN);
  drawSprite(BACKDROP_X, BACKDROP_Y, elementBase, 0, &page2);
  drawSprite(HEAD_X, HEAD_Y, spriteBase + HEAD_SHAPE, 0, &page2);
  copyPage(&page2, &page1, COPY_PLAIN);
  resetStage();
  backPageIndex = 0;
  changeRoom = 0;
  invalidateScreen();
  drawArena();
  while (!changeRoom && lives >= 0) {
    ++bossBlinkTimer;
    if ((bossBlinkTimer > BLINK_DELAY && bossBlinkTimer < BLINK_CLOSED) ||
        bossBlinkTimer > BLINK_REOPEN) {
      queueSprite(EYE_PRIORITY, EYE_X, EYE_Y, EYE_HALF, 0);
    }
    if (bossBlinkTimer > BLINK_CLOSING && bossBlinkTimer < BLINK_END) {
      queueSprite(EYE_PRIORITY, EYE_X, EYE_Y, EYE_SHUT, 0);
    }
    if (bossBlinkTimer > BLINK_END) {
      bossBlinkTimer = rand() % BLINK_RANGE + BLINK_MIN;
    }
    if (!playerFacesLeft && playerY == ARENA_FLOOR && playerX > STRIKE_MIN_X &&
        playerX < STRIKE_MAX_X && attackFrames == HIT_FRAME && !damagePhase2) {
      damagePhase2 = attackPhase2 = 1;
      clubEffect();
    }
    if (playerX > CONTACT_X) {
      playerX -= PUSH_BACK;
      if (!shieldTicks && !deathPhase) {
        deathPhase = ghostPhase = 1;
      }
    }
    damageBoss();
    animateBoss();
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
    if (!rideOrEntryTimer) {
      moveEnemies();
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
    if (playerX < ROOM_LEFT) {
      playerX = ROOM_LEFT;
    }
    paceFrame(FRAME_DELAY);
    syncFrame();
    if (bossBar2 != BAR_EMPTY) continue;
    changeRoom = 1;
  }
  finishRoom(backPageIndex);
  backPageIndex = 0;
  if (changeRoom) {
    copyPage(&page3, &page2, COPY_PLAIN);
    drawSprite(BACKDROP_X, BACKDROP_Y, elementBase, 0, &page2);
    drawArena();
    invalidateScreen();
    for (victoryFrame = 0; victoryFrame < VICTORY_TICKS; ++victoryFrame) {
      if ((victoryFrame & 1) != 0) {
        queueSprite(0, UPPER_LEFT_X, UPPER_Y, VICTORY_A_TL, 0);
        queueSprite(0, UPPER_RIGHT_X, UPPER_Y, VICTORY_A_TR, 0);
        queueSprite(0, LOWER_A_LEFT, LOWER_Y, VICTORY_A_BL, 0);
        queueSprite(0, LOWER_A_RIGHT, LOWER_Y, VICTORY_A_BR, 0);
        queueSprite(VICTORY_PRIORITY, DAMAGE_X, DAMAGE_HIGH_Y, DAMAGE_HIGH, 0);
      } else {
        queueSprite(0, UPPER_LEFT_X, UPPER_Y, VICTORY_B_TL, 0);
        queueSprite(0, UPPER_RIGHT_X, UPPER_Y, VICTORY_B_TR, 0);
        queueSprite(0, LOWER_B_LEFT, LOWER_Y, VICTORY_B_BL, 0);
        queueSprite(0, LOWER_B_RIGHT, LOWER_Y, VICTORY_B_BR, 0);
        queueSprite(VICTORY_PRIORITY, DAMAGE_X, DAMAGE_LOW_Y, DAMAGE_LOW, 0);
      }
      queueSprite(0, playerX, playerY, ARENA_IDLE, 0);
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
      waitTicks(VICTORY_DELAY);
    }
    finishRoom(backPageIndex);
    tallyStageBonus(STAGE_BONUS, STAGE_TWO);
  }
}
