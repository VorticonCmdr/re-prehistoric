#include "display.h"
#include "play.h"
#define MAX_SCORE 999999UL
#define SCORE_WRAP 1000000UL
#define EXTRA_LIFE_INTERVAL 10000UL

/* Room initialization and background shapes */
enum {
  HAZARD_HITS = 3, CEILING_START_RANGE = 15, TRAP_START_RANGE = 10,
  PAIR_SEED_RANGE = 2, CONTACT_SHAPE = 129, EXIT_INSET = 15, EXIT_Y = 115,
  EXIT_SHAPE = 142
};

/* Floating points and enemy shots */
enum {
  POINTS_RISE = 4, POINT_VALUES = 5, POINT_FRAME_BASE = 33, POINT_TICKS = 10,
  END_EFFECT_SEARCH = 20, SHOT_STEP = 8, SHOT_FRAME = 109, SHOT_RIGHT = 25,
  SHOT_LEFT = 10, SHOT_TOP = 13, SHOT_BOTTOM = 16
};

/* Patrol movement, contact and reward */
enum {
  PATROL_LEFT = 20, PATROL_RIGHT = 275, MIN_ENEMY_TIME = 100,
  DEFAULT_ENEMY_TIME = 8000, PATROL_WIDTH = 20, BODY_ABOVE = 10, BODY_BELOW = 15,
  WAKE_X = 2, APPEAR_OFFSET = 2, APPEAR_FRAMES = 2, PATROL_STEP = 4, TURN_CHANCES = 20,
  TURN_ROLL_A = 2, TURN_ROLL_B = 12, TURN_ROLL_C = 16, WALK_FRAME_MASK = 7,
  SHOT_TOLERANCE = 5, SHOT_Y_OFFSET = 4, FIRING_POSE = 2, CLOSE_REACH = 3,
  KNOCKBACK_STEP = 8, KNOCKBACK_FRAMES = 2, FOOD_TICKS = 40, FOOD_BLINK_TICKS = 20,
  FOOD_FLASH_X = 3, FOOD_FLASH_Y = 8, FOOD_FLASH = 105, PICKUP_LEFT = 10,
  PICKUP_TOP = 30, PICKUP_HEIGHT = 23
};

/* Power-ups and player indicators */
enum {
  TIME_BONUS = 30, MAX_LIVES = 99, SHIELD_DURATION = 99, READY_LIMIT = 18,
  READY_PRIORITY = 15, READY_X = 128, READY_Y = 100, READY_FRAME = 133,
  GO_PRIORITY = 14, GO_X = 162, GO_Y = 97, GO_FRAME = 134, SHIELD_CLIMB = 4,
  SHIELD_BASE = 128, SHIELD_FLASH_X = 6, SHIELD_FLASH_Y = 10, SHIELD_FLASH = 141
};

/* Collision map and status bar */
enum {
  HUD_BACKGROUND = 4, SCORE_DIGITS = 6, HUD_WHITE = 15, SCORE_X = 48,
  HUD_BASELINE = 8, HEALTH_LABEL_X = 4, HEALTH_LABEL_Y = 18, HEALTH_BAR_WIDTH = 42,
  HEALTH_BAR_X = 64, HEALTH_BAR_Y = 10, HEALTH_BAR_HEIGHT = 7, HEALTH_FIRST_TICK = 2,
  HUD_CGA_INK = 2, HUD_COLOR_INK = 5, HEALTH_TICK_X = 63, HEALTH_TICK_Y = 11,
  HEALTH_TICK_WIDTH = 2, HEALTH_TICK_HEIGHT = 5, HEALTH_STEP = 4, COUNTER_DIGITS = 2,
  LIVES_X = 232, LOW_TIME = 11, CLOCK_X = 296, FOOD_BAR_X = 128, FOOD_CAPACITY = 46,
  FOOD_BAR_HEIGHT = 6, FOOD_BAR_FILL = 5, FOOD_BAR_INNER_X = 129,
  FOOD_BAR_INNER_WIDTH = 45, FOOD_BAR_RIGHT = 174, FOOD_FIRST_TICK = 136,
  FOOD_TICKS_COUNT = 5, FOOD_TICK_Y = 3, FOOD_TICK_HEIGHT = 2, FOOD_TICK_STEP = 7
};

/* Damage, respawn and movement */
enum {
  HIT_SHIELD = 19, MOUNT_HEIGHT = 30, MOUNT_RISE = 8, GHOST_FRAME_BASE = 39,
  RESTART_TIME = 50, RESTART_BONUS = 10, MOUNT_DRIFT = 2, MOUNT_MIN_X = 4,
  MOUNT_STEP = 5, MOUNT_SAVE_Y = 100, ENTRY_OFFSET = 4, ENTRY_FRAME_BASE = 44,
  CLIMB_BASE = 16, FOOT_LEFT = 8, FOOT_RIGHT = 23, AIR_FRAME = 4, TURN_FRAME = 135
};

/* Each room has a zero terminator. A value of 255 ends the level. */
#include "levels.h"
#include "room.h"

extern int *roomObjects, limitX, limitY;
extern int projectileX, projectileY;
extern unsigned long score;
extern word pointValues[];
extern void bonusEffect(void);
void hurtPlayer(word amount);

#define CASES_13_WORDS \
  case OBJ_STAGE_ONE_PATROL: case OBJ_SHOOTING_PATROL: \
  case OBJ_STAGE_ONE_HEAVY: case OBJ_STAGE_ONE_WIDE: \
  case OBJ_ALTERNATING_PATROL: case OBJ_CONTACT_PATROL: \
  case OBJ_STAGE_THREE_PATROL: case OBJ_STAGE_THREE_HEAVY: \
  case OBJ_SLEEPING_PATROL: case OBJ_FINAL_PATROL:
#define CASES_4_WORDS \
  case OBJ_LADDER: case OBJ_BREAKABLE_FOOD: \
  case OBJ_BREAKABLE_HAZARD: case OBJ_DECORATION: \
  case OBJ_BONUS_DOOR: case OBJ_ANIMATED_HAZARD: \
  case OBJ_CEILING_TRAP: case OBJ_OFFSET_LADDER: \
  case OBJ_LARGE_FOOD: case OBJ_EXTENDING_TRAP:
#define CASES_5_WORDS \
  case OBJ_HIDDEN_FOOD: case OBJ_FOOD: \
  case OBJ_VERTICAL_HAZARD: case OBJ_POWER_ITEM: \
  case OBJ_FLOOR_SPIKES:
#define CASES_7_WORDS \
  case OBJ_TRAVEL_SPRITES: case OBJ_LEFT_SHOOTER: \
  case OBJ_SLOW_SHOOTER: case OBJ_RANDOM_HAZARD:
#define entry (*(union roomRecord *)roomObjects)

/* Reset mutable words in place, keeping the original spawn data. The same
   records persist across room changes until the stage restarts. */
void initRoomObjects(int *list)
{
  struct enemy *enemy;
  roomObjects = list;
  while (*roomObjects != OBJ_END_LEVEL) {
    switch (*roomObjects) {
      case OBJ_END_ROOM:
        ++roomObjects;
        break;
      case OBJ_PRIZE_BOX:
        entry.prizeBox.timer = entry.prizeBox.initialTimer;
        entry.prizeBox.prize = 0;
        roomObjects += RECORD_WORDS(prizeBox);
        break;
      case OBJ_BREAKABLE_HAZARD:
        entry.breakableHazard.hits = HAZARD_HITS;
        roomObjects += RECORD_WORDS(breakableHazard);
        break;
      case OBJ_HIDDEN_FOOD:
        entry.hiddenFood.state = FOOD_HIDDEN;
        roomObjects += RECORD_WORDS(hiddenFood);
        break;
      case OBJ_VERTICAL_HAZARD:
        entry.verticalHazard.y = HAZARD_START_Y;
        entry.verticalHazard.speed = rand() % HAZARD_SPEED_RANGE + HAZARD_BASE_SPEED;
        entry.verticalHazard.falling = 0;
        roomObjects += RECORD_WORDS(verticalHazard);
        break;
      case OBJ_FLYER:
        entry.flyer.state = entry.flyer.frame = entry.flyer.lane = 0;
        roomObjects += RECORD_WORDS(flyer);
        break;
      case OBJ_LIFT:
        entry.lift.y = entry.lift.startY;
        entry.lift.descending = 0;
        roomObjects += RECORD_WORDS(lift);
        break;
      case OBJ_ANIMATED_HAZARD:
        entry.animatedHazard.frame = 0;
        roomObjects += RECORD_WORDS(animatedHazard);
        break;
      case OBJ_CEILING_TRAP:
        entry.ceilingTrap.phase = rand() % CEILING_START_RANGE;
        roomObjects += RECORD_WORDS(ceilingTrap);
        break;
      case OBJ_WANDERER:
        entry.wanderer.flags = 0;
        entry.wanderer.x = entry.wanderer.startX;
        entry.wanderer.y = entry.wanderer.startY;
        roomObjects += RECORD_WORDS(wanderer);
        break;
      case OBJ_FOOD: case OBJ_POWER_ITEM:
        entry.powerItem.active = 1;
        roomObjects += RECORD_WORDS(food);
        break;
      case OBJ_FLOOR_SPIKES:
        entry.floorSpikes.frame = entry.floorSpikes.timer = 0;
        roomObjects += RECORD_WORDS(floorSpikes);
        break;
      case OBJ_BREAKABLE_FOOD: case OBJ_LARGE_FOOD:
        entry.largeFood.hits = FOOD_HITS;
        roomObjects += RECORD_WORDS(breakableFood);
        break;
      case OBJ_EXTENDING_TRAP:
        entry.extendingTrap.phase = rand() % TRAP_START_RANGE;
        roomObjects += RECORD_WORDS(extendingTrap);
        break;
      case OBJ_LADDER: case OBJ_DECORATION: case OBJ_BONUS_DOOR: case OBJ_RIGHT_EXIT:
      case OBJ_OFFSET_LADDER:
        roomObjects += RECORD_WORDS(offsetLadder);
        break;
      case OBJ_AIMED_TRAP:
        entry.aimedTrap.direction = 0;
        roomObjects += RECORD_WORDS(aimedTrap);
        break;
      case OBJ_DIAGONAL_HAZARD:
        entry.diagonalHazard.y = HAZARD_START_Y;
        entry.diagonalHazard.speed = rand() % HAZARD_SPEED_RANGE + HAZARD_BASE_SPEED;
        entry.diagonalHazard.falling = 0;
        entry.diagonalHazard.x = rand() % DIAGONAL_RANGE;
        roomObjects += RECORD_WORDS(diagonalHazard);
        break;
      case OBJ_LEFT_SHOOTER: case OBJ_SLOW_SHOOTER:
        entry.slowShooter.phase = entry.slowShooter.firing = 0;
        roomObjects += RECORD_WORDS(leftShooter);
        break;
      case OBJ_PAIRED_ANIMATION:
        entry.pairedAnimation.firstX =
          rand() % (entry.pairedAnimation.right - entry.pairedAnimation.left) +
              entry.pairedAnimation.left;
        entry.pairedAnimation.secondX =
          rand() % (entry.pairedAnimation.right - entry.pairedAnimation.left) +
              entry.pairedAnimation.left;
        entry.pairedAnimation.firstFrame = PAIR_FIRST_START;
        entry.pairedAnimation.secondFrame = PAIR_SECOND_START;
        entry.pairedAnimation.firstTick = rand() % PAIR_SEED_RANGE;
        entry.pairedAnimation.secondTick = rand() % PAIR_SEED_RANGE;
        roomObjects += RECORD_WORDS(pairedAnimation);
        break;
      case OBJ_RANDOM_HAZARD:
        entry.randomHazard.y = HAZARD_START_Y;
        entry.randomHazard.speed = rand() % HAZARD_SPEED_RANGE + HAZARD_BASE_SPEED;
        entry.randomHazard.falling = 0;
        roomObjects += RECORD_WORDS(randomHazard);
        break;
      case OBJ_TRAVEL_SPRITES:
        roomObjects += RECORD_WORDS(travelSprites);
        break;
      case OBJ_CONTACT_HAZARD: case OBJ_SPRING:
        roomObjects += RECORD_WORDS(contactHazard);
        break;
      CASES_13_WORDS
        enemy = (struct enemy *)(roomObjects + 1);
        enemy->state = enemy->initial;
        enemy->respawns = enemy->initialLives;
        enemy->x = enemy->startX;
        enemy->y = enemy->startY;
        enemy->frame = 0;
        enemy->hitsOrTime = 0;
        roomObjects += PATROL_WORDS;
        break;
    }
  }
}

/* The room number counts zero tags. Walk by the size of each record,
   including its type word. */
void selectRoom(int *list, register word room)
{
  roomObjects = list;
  while (room) {
    switch (*roomObjects) {
      case OBJ_END_ROOM: ++roomObjects; --room; break;
      case OBJ_LIFT: roomObjects += LIFT_WORDS; break;
      CASES_5_WORDS roomObjects += FOOD_WORDS; break;
      CASES_4_WORDS case OBJ_RIGHT_EXIT: roomObjects += LADDER_WORDS; break;
      case OBJ_PRIZE_BOX: case OBJ_WANDERER:
      case OBJ_AIMED_TRAP: case OBJ_DIAGONAL_HAZARD: roomObjects += PRIZE_WORDS; break;
      case OBJ_FLYER: case OBJ_PAIRED_ANIMATION: roomObjects += FLYER_WORDS; break;
      CASES_7_WORDS roomObjects += SHOOTER_WORDS; break;
      case OBJ_CONTACT_HAZARD: case OBJ_SPRING: roomObjects += POSITION_WORDS; break;
      CASES_13_WORDS roomObjects += PATROL_WORDS; break;
    }
  }
}

/* Bake stationary hazards and the exit into the background. The DOS routine
   steps five words for the diagonal hazard here, versus six in the other
   passes. */
#define object (*(union roomRecord *)record)
void startRoom(void)
{
  int *record;
  record = roomObjects;
  while (*record) {
    switch (*record) {
      case OBJ_CONTACT_HAZARD:
        drawSprite(object.contactHazard.x, object.contactHazard.y, spriteBase + CONTACT_SHAPE, 0,
            &page2);
        record += RECORD_WORDS(contactHazard);
        break;
      case OBJ_LIFT: record += RECORD_WORDS(lift); break;
      case OBJ_RIGHT_EXIT:
        drawSprite(limitX - EXIT_INSET, EXIT_Y, spriteBase + EXIT_SHAPE, 0, &page2);
        record += RECORD_WORDS(rightExit);
        break;
      CASES_4_WORDS record += LADDER_WORDS; break;
      case OBJ_PRIZE_BOX: case OBJ_WANDERER: case OBJ_AIMED_TRAP: record += PRIZE_WORDS; break;
      CASES_5_WORDS case OBJ_DIAGONAL_HAZARD: record += DIAGONAL_DRAW_WORDS; break;
      case OBJ_FLYER: case OBJ_PAIRED_ANIMATION: record += FLYER_WORDS; break;
      CASES_7_WORDS record += SHOOTER_WORDS; break;
      case OBJ_SPRING: record += RECORD_WORDS(spring); break;
      CASES_13_WORDS record += PATROL_WORDS; break;
    }
  }
}

void drawEffects(void)
{
  register word slot;
  for (slot = 0; slot < EFFECT_SLOTS; ++slot) {
    if (effects[slot].active) {
      --effects[slot].active;
      queueSprite(0, effects[slot].x, effects[slot].y, effects[slot].frame, 0);
      effects[slot].y -= POINTS_RISE;
    }
  }
}

/* Score immediately. Only point values with a matching sprite get a floating
   label in one of the ten effect slots. */
void award(int x, int y, word points)
{
  register word slot, frame;
  score += points;
  drawScore();
  frame = 0;
  for (slot = 0; slot < POINT_VALUES; ++slot)
    if (pointValues[slot] == points) frame = slot + 1;
  if (frame) {
    bonusEffect();
    frame += POINT_FRAME_BASE;
    slot = 0;
    while (slot < EFFECT_SLOTS) {
      if (!effects[slot].active) {
        effects[slot].active = POINT_TICKS;
        effects[slot].x = x;
        effects[slot].y = y;
        effects[slot].frame = frame;
        slot = END_EFFECT_SEARCH;
      }
      ++slot;
    }
  }
}

void moveProjectile(void)
{
  if (projectileDirection) {
    if (projectileDirection == 1) {
      projectileX += SHOT_STEP;
      if (projectileX > SCREEN_WIDTH) projectileDirection = 0;
    } else {
      projectileX -= SHOT_STEP;
      if (projectileX < 0) projectileDirection = 0;
    }
    if (projectileDirection) {
      queueSprite(0, projectileX, projectileY, SHOT_FRAME, projectileDirection - 1);
      if (playerX + SHOT_RIGHT > projectileX && playerX - SHOT_LEFT < projectileX &&
          playerY - SHOT_TOP < projectileY && playerY + SHOT_BOTTOM > projectileY && !bonusEntry) {
        projectileDirection = 0;
        hurtPlayer(LIGHT_DAMAGE);
      }
    }
  }
}

extern word animationTick;
#include "shape.h"
int isClear(int x, word y);

#define MISSING_GROUND() (isClear(enemy->x + width, enemy->y + height) || isClear(enemy->x, enemy->y + height))
#define EDGE() (enemy->x < PATROL_LEFT || enemy->x > PATROL_RIGHT || MISSING_GROUND())
#define CLAMP_X() \
  if (enemy->x < PATROL_LEFT) enemy->x = PATROL_LEFT; \
  if (enemy->x > PATROL_RIGHT) enemy->x = PATROL_RIGHT

/* Each enemy specification starts with sixteen words of geometry, reward and
   frame data. The remaining words index the walk cycle. The release reads
   three unused slots while advancing the pointer. */
void moveEnemy(int *spec, struct enemy *enemy, word shoots)
{
  register int height, width;
  int center, reach, reservedStep, radius, leftReach, points;
  int food, appear, spareAppearFrame, walk, spareWalkFrame, hurt, strength, reverse;
  union { int turnRoll, fired; } action;
  center = *spec; ++spec;
  reach = *spec; ++spec;
  reservedStep = *spec; ++spec;
  width = *spec; ++spec;
  height = *spec; ++spec;
  radius = *spec; ++spec;
  leftReach = *spec; ++spec;
  points = *spec; ++spec;
  food = *spec; ++spec;
  appear = *spec; ++spec;
  spareAppearFrame = *spec; ++spec;
  walk = *spec; ++spec;
  spareWalkFrame = *spec; ++spec;
  hurt = *spec; ++spec;
  strength = *spec; ++spec;
  reverse = *spec; ++spec;
  (void)reservedStep; (void)spareAppearFrame; (void)spareWalkFrame;
  if (clearEnemies) {
    enemy->respawns = 0;
    if (enemy->state != REMOVED) {
      enemy->state = COLLECTIBLE;
      if (enemy->hitsOrTime < MIN_ENEMY_TIME) enemy->hitsOrTime = DEFAULT_ENEMY_TIME;
    }
  }
  if ((enemy->respawns || enemy->state < REMOVED) &&
      playerX + PATROL_WIDTH > enemy->startX && playerX - radius < enemy->startX &&
      playerY + BODY_ABOVE > enemy->startY && playerY - BODY_BELOW < enemy->startY && bonusEntry)
    bonusEntry = 0;
  if (enemy->state == REMOVED && enemy->respawns) {
    enemy->state = enemy->initial;
    --enemy->respawns;
    enemy->x = enemy->startX;
    enemy->y = enemy->startY;
    enemy->facing = 0;
    enemy->frame = 0;
    enemy->hitsOrTime = 0;
    enemy->timer = 0;
    roomCleared = 0;
    return;
  }
  if (enemy->state > COLLECTIBLE) return;
  roomCleared = 0;
  switch (enemy->state) {
    case WAITING:
      if (playerX > WAKE_X && playerY + SWING_HEIGHT > enemy->y && playerY - BODY_BELOW < enemy->y) {
        enemy->state = APPEARING;
        enemy->frame = 0;
        enemy->hitsOrTime = 0;
        enemy->timer = 0;
        if (enemy->x + PATROL_WIDTH < playerX) enemy->facing = 0;
        else enemy->facing = 1;
        queueSprite(0, enemy->x + APPEAR_OFFSET, enemy->y, enemy->frame + appear, 0);
      }
      break;
    case APPEARING:
      queueSprite(0, enemy->x + APPEAR_OFFSET, enemy->y, enemy->frame + appear, 0);
      if (animationTick) ++enemy->frame;
      if (enemy->frame == APPEAR_FRAMES) enemy->state = PATROLLING;
      break;
    case PATROLLING:
      if (animationTick) {
        if (enemy->facing) enemy->x -= PATROL_STEP;
        else enemy->x += PATROL_STEP;
      }
      if (EDGE()) {
        CLAMP_X();
        if (!enemy->facing) {
          enemy->facing = 1;
          while (MISSING_GROUND()) --enemy->x;
        } else {
          enemy->facing = 0;
          while (MISSING_GROUND()) ++enemy->x;
        }
      } else if (!enemy->frame) {
        action.turnRoll = rand() % TURN_CHANCES;
        if (action.turnRoll == TURN_ROLL_A || action.turnRoll == TURN_ROLL_B ||
            action.turnRoll == TURN_ROLL_C)
            enemy->facing ^= 1;
        if (!shieldTicks && playerY + BODY_ABOVE > enemy->y && playerY - BODY_BELOW < enemy->y) {
          if (enemy->x + PATROL_WIDTH < playerX) enemy->facing = 0;
          else enemy->facing = 1;
        }
      }
      if (animationTick) ++enemy->frame;
      enemy->frame &= WALK_FRAME_MASK;
      action.fired = 0;
      if (shoots && !projectileDirection && playerY + SHOT_TOLERANCE > enemy->y &&
          playerY - SHOT_TOLERANCE < enemy->y &&
          ((enemy->facing && enemy->x + PATROL_WIDTH > playerX) || (!enemy->facing &&
              enemy->x < playerX))) {
        projectileDirection = enemy->facing + 1;
        projectileX = enemy->x;
        projectileY = enemy->y + SHOT_Y_OFFSET;
        queueSprite(0, enemy->x, enemy->y, walk + FIRING_POSE, enemy->facing);
        action.fired = 1;
      }
      if (!action.fired)
        queueSprite(0, enemy->x, enemy->y, spec[enemy->frame] + walk, enemy->facing);
      if (attackFrames == HIT_FRAME) {
        if (!playerFacesLeft) {
          if (playerX + reach > enemy->x && playerX + CLOSE_REACH < enemy->x &&
              playerY + SWING_HEIGHT > enemy->y && playerY - BODY_BELOW < enemy->y) {
            enemy->state = KNOCKED_BACK;
            enemy->frame = 0;
            enemy->facing = 1;
            clubEffect();
          }
        } else if (enemy->x < playerX && enemy->x + leftReach > playerX &&
                   playerY + SWING_HEIGHT > enemy->y && playerY - BODY_BELOW < enemy->y) {
          enemy->state = KNOCKED_BACK;
          enemy->frame = 0;
          enemy->facing = 0;
          clubEffect();
        }
      }
      if (enemy->state == PATROLLING && playerX + PATROL_WIDTH > enemy->x &&
          playerX - radius < enemy->x &&
          playerY + BODY_ABOVE > enemy->y && playerY - BODY_BELOW < enemy->y && !bonusEntry)
        hurtPlayer(CONTACT_DAMAGE);
      break;
    case KNOCKED_BACK:
      if (animationTick) {
        if (enemy->facing) enemy->x += KNOCKBACK_STEP;
        else enemy->x -= KNOCKBACK_STEP;
      }
      if (EDGE()) {
        CLAMP_X();
        if (!enemy->facing) {
          while (MISSING_GROUND()) ++enemy->x;
        } else {
          while (MISSING_GROUND()) --enemy->x;
        }
      }
      queueSprite(0, enemy->x, enemy->y, hurt, enemy->facing);
      if (animationTick) ++enemy->frame;
      if (enemy->frame == KNOCKBACK_FRAMES) {
        enemy->state = PATROLLING;
        enemy->facing ^= reverse;
        if (animationTick) ++enemy->hitsOrTime;
        if (enemy->hitsOrTime == strength || strongClub) {
          enemy->hitsOrTime = FOOD_TICKS;
          enemy->state = COLLECTIBLE;
        }
      }
      break;
    case COLLECTIBLE:
      /* The hit counter now measures how long the food can be picked up.
         Expiry puts the enemy back on patrol. Collection allows a respawn. */
      queueSprite(0, enemy->x, enemy->y + height - shapes[spriteBase + food].height,
                  (enemy->hitsOrTime & 1) + food, 0);
      if (enemy->hitsOrTime < FOOD_BLINK_TICKS && (enemy->hitsOrTime & 1))
        queueSprite(0, enemy->x + center - FOOD_FLASH_X,
                    enemy->y + height - shapes[spriteBase + food].height - FOOD_FLASH_Y,
                        FOOD_FLASH, 0);
      if (animationTick) --enemy->hitsOrTime;
      if (!enemy->hitsOrTime) enemy->state = PATROLLING;
      else if (enemy->x + PATROL_WIDTH > playerX && enemy->x - PICKUP_LEFT < playerX &&
               enemy->y - PICKUP_TOP < playerY && enemy->y + PICKUP_HEIGHT > playerY) {
        award(enemy->x, enemy->y, points);
        enemy->state = REMOVED;
        ++foodCount;
        drawFood();
      }
      break;
  }
}

extern void flashScreen(void);
extern byte cga, hercules, dirtyRects[];
extern void formatNumber(char *, unsigned long), appendString(char *, char *);
extern void drawOpaqueText(), drawCaption(), refreshLine(void), showPage(struct page *);
extern char healthLabel[];
extern unsigned long nextLife;

void powerUp(word item)
{
  switch (item) {
    case POWER_JUMP: jumpPower = HIGH_JUMP; break;
    case POWER_CLEAR: clearEnemies = 1; flashScreen(); break;
    case POWER_TIME:
      remaining += TIME_BONUS;
      if (remaining > INITIAL_TIME) remaining = INITIAL_TIME;
      clockFrames = CLOCK_LIMIT;
      break;
    case POWER_LIFE:
      if (lives < MAX_LIVES) ++lives;
      drawLives();
      break;
    case POWER_SHIELD: shieldTicks = SHIELD_DURATION; break;
    case POWER_CLUB: strongClub = 1; break;
  }
}

void drawReady(void)
{
  if (blinkTime > 1 && blinkTime < READY_LIMIT) {
    queueSprite(READY_PRIORITY, READY_X, READY_Y, READY_FRAME, 0);
    queueSprite(GO_PRIORITY, GO_X, GO_Y, GO_FRAME, 0);
    if (animationTick) --blinkTime;
  }
}

void drawShield(void)
{
  register int offset;
  if (climbing) offset = SHIELD_CLIMB;
  else offset = 0;
  if (shieldTicks && shieldTicks < SHIELD_LIMIT) {
    if (animationTick) {
      --shieldTicks;
      shieldPhase = 1 - shieldPhase;
    }
    if (shieldTicks > SHIELD_BLINK_TICKS || shieldPhase) {
      if (!ridingPair)
        queueSprite(SHIELD_PRIORITY, playerX - SHIELD_OFFSET_X - offset,
            playerY - SHIELD_OFFSET_Y, shieldPhase + SHIELD_BASE, 0);
      else
        queueSprite(0, playerX + SHIELD_FLASH_X, playerY + SHIELD_FLASH_Y, SHIELD_FLASH, 0);
    }
  }
}

/* DUR runs set solid bits, most significant bit first. Test the inverted bit
   so a clear pixel allows movement. */
int isClear(register int x, register word y)
{
  byte *collisionByte;
  byte mask;
  if (x < 0) x = 0;
  if (x > LAST_X) x = LAST_X;
  if (y > LAST_Y) y = LAST_Y;
  collisionByte = collision;
  /* The two shifts add a 40-byte row pitch as 8 + 32. */
  collisionByte += y << 3;
  collisionByte += y << 5;
  collisionByte += x >> PLANE_X_SHIFT;
  mask = FIRST_BIT >> (x & BIT_INDEX_MASK);
  return (*collisionByte & mask) ? 0 : 1;
}

#define DIGITS(value, count) \
  formatNumber(number, value); \
  len = 0; \
  while (number[len]) ++len; \
  pad = 0; \
  while (pad < count - len) digits[pad++] = '0'; \
  digits[pad] = 0; \
  appendString(digits, number)

#define SET_HUD_BACKGROUND() \
  if (levelDataNumber == RESOURCE_ONE) { \
    if (cga || hercules) bg = 1; \
    else bg = HUD_BACKGROUND; \
  } \
  if (levelDataNumber == RESOURCE_THREE || levelDataNumber == RESOURCE_FIVE || \
      levelDataNumber == RESOURCE_SEVEN) bg = 0

void drawScore(void)
{
  register word pad, len;
  char number[DIGIT_CAPACITY], digits[DIGIT_CAPACITY];
  word fg, bg;
  while (score > MAX_SCORE) score -= SCORE_WRAP;
  DIGITS(score, SCORE_DIGITS);
  fg = HUD_WHITE;
  SET_HUD_BACKGROUND();
  drawOpaqueText(SCORE_X, HUD_BASELINE, digits, fg, bg, 0, &page2);
  refreshHud();
  if (nextLife * EXTRA_LIFE_INTERVAL <= score) {
    nextLife++;
    ++lives;
    if (lives > MAX_LIVES) lives = MAX_LIVES;
    drawLives();
  }
}

void drawHealth(void)
{
  register word x, heart;
  word width, color;
  drawCaption(HEALTH_LABEL_X, HEALTH_LABEL_Y, healthLabel, HUD_WHITE, 0, &page2);
  width = HEALTH_BAR_WIDTH;
  paintRect(HEALTH_BAR_X, HEALTH_BAR_Y, width - 1, HEALTH_BAR_HEIGHT, 0, &page2);
  x = HEALTH_FIRST_TICK;
  heart = 0;
  if (cga || hercules) color = HUD_CGA_INK;
  else color = HUD_COLOR_INK;
  while (heart < health) {
    paintRect(x + HEALTH_TICK_X, HEALTH_TICK_Y, HEALTH_TICK_WIDTH, HEALTH_TICK_HEIGHT, color, &page2);
    x += HEALTH_STEP;
    ++heart;
  }
  refreshLine();
}

void drawLives(void)
{
  register word pad, len;
  char number[DIGIT_CAPACITY], digits[DIGIT_CAPACITY];
  word fg, bg;
  DIGITS(lives, COUNTER_DIGITS);
  fg = HUD_WHITE;
  SET_HUD_BACKGROUND();
  drawOpaqueText(LIVES_X, HUD_BASELINE, digits, fg, bg, 0, &page2);
  refreshHud();
}

void drawTime(void)
{
  register word pad, len;
  char number[DIGIT_CAPACITY], digits[DIGIT_CAPACITY];
  word fg, bg;
  DIGITS(remaining, COUNTER_DIGITS);
  if (remaining < LOW_TIME) {
    if (cga || hercules) fg = HUD_CGA_INK;
    else fg = HUD_COLOR_INK;
  } else fg = HUD_WHITE;
  SET_HUD_BACKGROUND();
  drawOpaqueText(CLOCK_X, HUD_BASELINE, digits, fg, bg, 0, &page2);
  refreshHud();
}

void drawFood(void)
{
  register word icon, x;
  word fg, bg;
  SET_HUD_BACKGROUND();
  paintRect(FOOD_BAR_X, 0, FOOD_CAPACITY, FOOD_BAR_HEIGHT, bg, &page2);
  if (cga || hercules) fg = HUD_CGA_INK;
  else fg = HUD_COLOR_INK;
  if (foodCount > FOOD_CAPACITY) foodCount = FOOD_CAPACITY;
  paintRect(FOOD_BAR_X, 0, foodCount, FOOD_BAR_FILL, fg, &page2);
  fg = HUD_WHITE;
  paintRect(FOOD_BAR_X, 0, 0, FOOD_BAR_HEIGHT, HUD_WHITE, &page2);
  paintRect(FOOD_BAR_INNER_X, FOOD_BAR_HEIGHT, FOOD_BAR_INNER_WIDTH, 0, HUD_WHITE, &page2);
  paintRect(FOOD_BAR_RIGHT, 0, 0, FOOD_BAR_FILL, HUD_WHITE, &page2);
  x = FOOD_FIRST_TICK;
  for (icon = 0; icon < FOOD_TICKS_COUNT; ++icon) {
    paintRect(x, FOOD_TICK_Y, 0, FOOD_TICK_HEIGHT, HUD_WHITE, &page2);
    x += FOOD_TICK_STEP;
  }
  refreshHud();
}

void finishRoom(word flip)
{
  register word rectOffset;
  if (flip) {
    copyPage(&page1, &page0, 0);
    showPage(&page0);
  }
  for (rectOffset = 0; rectOffset < DIRTY_TABLE_BYTES; rectOffset += RECT_SIZE)
    dirtyRects[rectOffset] = 0;
}

void hurtPlayer(word amount)
{
  if (!shieldTicks && !deathPhase) {
    if (amount >= health) {
      if (!bonusEntry) {
        health = 0;
        drawHealth();
        deathPhase = ghostPhase = 1;
      }
    } else {
      health -= amount;
      drawHealth();
      shieldTicks = HIT_SHIELD;
    }
  }
}

extern int ghostX, ghostY, firePressed, dxPlayer, dyPlayer;
extern word deathCycle[], walking[], stride[], swing[], savedRoom, savedPower, pressed;
extern int shifts[];
extern byte fireButton(void);

static void loseLife(void)
{
  register word sprite;
  if (deathPhase == 1) {
    ghostX = playerX;
    ghostY = playerY;
    if (rideOrEntryTimer || ridingPair) {
      mountExitX = playerX;
      mountExitY = playerY - MOUNT_HEIGHT;
    }
  }
  if (rideOrEntryTimer || ridingPair) {
    mountExitY -= MOUNT_RISE;
    if (!ridingPair)
      queueSprite(0, mountExitX, mountExitY, MOUNT_DEPART, 0);
    else {
      queueSprite(0, mountExitX, mountExitY, MOUNT_DEPART, 0);
      queueSprite(0, mountExitX + MOUNT_SPACING, mountExitY, MOUNT_BACK, 0);
    }
  }
  if (deathPhase < DEATH_FRAMES) {
    sprite = deathCycle[deathPhase - 1];
    queueSprite(1, playerX - DEATH_X_OFFSET, playerY, sprite, 0);
    ++deathPhase;
  } else {
    if (ghostPhase) {
      sprite = ghostPhase;
      sprite &= 1;
      sprite += GHOST_FRAME_BASE;
      ++ghostPhase;
      ghostY -= GHOST_STEP;
      queueSprite(1, ghostX, ghostY, sprite, 0);
      if (firePressed) ghostY = -1;
      if (ghostY > 0) return;
    }
    ghostPhase = 0;
    playerX = savedX;
    playerY = savedY;
    if (playerX < ROOM_LEFT) playerX = ROOM_LEFT;
    if (playerX > ENTER_FROM_RIGHT) playerX = ENTER_FROM_RIGHT;
    shieldTicks = RETURN_SHIELD;
    health = MAX_HEALTH;
    drawHealth();
    playerFacesLeft = 0;
    walkPhase = 0;
    respawnResetFirst = 0;
    respawnResetSecond = 0;
    launched = 0;
    jumpPower = NORMAL_JUMP;
    deathPhase = ghostPhase = attackFrames = strongClub = climbing = 0;
    --lives;
    if (lives >= 0) drawLives();
    if (!remaining) remaining = RESTART_TIME;
    if (remaining < LOW_TIME) remaining += RESTART_BONUS;
    drawTime();
    clockFrames = 0;
    if (savedRoom != roomNumber) {
      roomNumber = savedRoom;
      changeRoom = 1;
    }
  }
}

void steerMount(void)
{
  if (!deathPhase) {
    playerY += MOUNT_DRIFT;
    if (moveLeft && playerX > MOUNT_MIN_X) playerX -= MOUNT_STEP;
    if (moveRight) playerX += MOUNT_STEP;
    if (moveUp && playerY > MOUNT_HEIGHT) playerY -= MOUNT_RISE;
    if (moveDown) playerY += MOUNT_STEP;
    savedX = playerX;
    savedY = MOUNT_SAVE_Y;
    savedRoom = roomNumber;
  }
}

/* Resolve door entry, death, climbing and riding before ordinary movement.
   Ground checks sample both feet and stop at the first occupied pixel. */
void updatePlayer(void)
{
  register word step, airborne;
  word sprite;
  airborne = 0;
  if (lives < 0) return;
  if (bonusEntry & ENTRY_MASK) {
    queueSprite(0, playerX + ENTRY_OFFSET, playerY, (bonusEntry & ENTRY_MASK) + ENTRY_FRAME_BASE, 0);
    if ((bonusEntry & ENTRY_MASK) != ENTRY_DONE) ++bonusEntry;
    return;
  }
  if (deathPhase) {
    loseLife();
    return;
  }
  if (climbing) {
    launched = 0;
    if (moveUp) {
      playerY -= CLIMB_STEP;
      walkPhase ^= 1;
    }
    if (moveDown) {
      playerY += CLIMB_STEP;
      walkPhase ^= 1;
    }
    sprite = (walkPhase & 1) + CLIMB_BASE;
    queueSprite(0, playerX, playerY, sprite, 0);
    return;
  }
  if (rideOrEntryTimer) {
    queueSprite(0, playerX, playerY - MOUNT_HEIGHT, MOUNT_FRONT, 0);
    return;
  }
  if (ridingPair) {
    queueSprite(0, playerX, playerY, MOUNT_FRONT, 0);
    queueSprite(0, playerX + MOUNT_SPACING, playerY, MOUNT_BACK, 0);
    return;
  }
  sprite = 1;
  dxPlayer = dyPlayer = 0;
  step = 0;
  if (!launched && isClear(playerX + FOOT_LEFT, playerY + PLAYER_FEET) &&
      isClear(playerX + FOOT_RIGHT, playerY + PLAYER_FEET) && !onPlatform) {
    airborne = 1;
    sprite = AIR_FRAME;
    do {
      ++playerY;
      ++step;
    } while (step < FALL_LIMIT_PER_FRAME && isClear(playerX + FOOT_LEFT, playerY + PLAYER_FEET) &&
             isClear(playerX + FOOT_RIGHT, playerY + PLAYER_FEET));
  }
  if (!launched && !airborne && !deathPhase && !onPlatform) {
    savedX = playerX;
    savedY = playerY;
    savedRoom = roomNumber;
  }
  if (moveLeft && !attackFrames) {
    step = AIR_STEP;
    if (!airborne && !launched) {
      ++walkPhase;
      if (walkPhase > LAST_WALK_PHASE) walkPhase = 0;
      sprite = walking[walkPhase];
      step = stride[walkPhase];
      if (playerFacesLeft == 1) dxPlayer = -shifts[walkPhase];
    }
    if (playerFacesLeft != 1 && !airborne && !launched) sprite = TURN_FRAME;
    playerFacesLeft = 1;
    playerX -= step;
    if (launched) playerX -= JUMP_DRIFT;
  }
  if (moveRight && !attackFrames) {
    step = AIR_STEP;
    if (!airborne && !launched) {
      ++walkPhase;
      if (walkPhase > LAST_WALK_PHASE) walkPhase = 0;
      sprite = walking[walkPhase];
      step = stride[walkPhase];
      if (!playerFacesLeft) dxPlayer = shifts[walkPhase];
    }
    if (playerFacesLeft && !airborne && !launched) sprite = TURN_FRAME;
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
      if ((jumpPower & JUMP_MASK) - JUMP_SLOW_ZONE < launched &&
          (jumpPower & JUMP_MASK) > launched) --playerY;
      if ((jumpPower & JUMP_MASK) - JUMP_FAST_ZONE > launched) playerY -= JUMP_RISE;
      if ((jumpPower & JUMP_MASK) < launched) {
        launched = 0;
        airborne = 1;
        if (jumpPower & RESTORE_JUMP) jumpPower = savedPower;
      }
    } while (launched && step < JUMP_SUBSTEPS);
    sprite = AIR_FRAME;
  }
  if (!airborne && !launched && moveUp) {
    launched = 1;
  }
  if (attackFrames) {
    step = ATTACK_TICKS;
    step -= attackFrames;
    if (launched || airborne) step += AIR_SWING_OFFSET;
    step <<= 1;
    sprite = swing[step];
    dyPlayer = swing[step + 1];
    if (moveLeft) {
      playerFacesLeft = 1;
      playerX -= AIR_STEP;
    }
    if (moveRight) {
      playerFacesLeft = 0;
      playerX += AIR_STEP;
    }
  }
  queueSprite(1, playerX + dxPlayer, playerY + dyPlayer, sprite, playerFacesLeft);
}

void checkPlayer(void)
{
  register word pos;
  register int x;
  word sprite, y, flip;
  int normal[SWING_TABLE_WORDS] = CLUB_POSES;
  int strong[SWING_TABLE_WORDS] = STRONG_CLUB_POSES;
  handleInput();
  if (lives < 0) return;
  if (deathPhase || bonusEntry) {
    attackFrames = 0;
    return;
  }
  if (attackFrames) {
    flip = playerFacesLeft;
    pos = ATTACK_TICKS;
    pos -= attackFrames;
    pos *= SWING_STRIDE;
    if (strongClub) {
      x = strong[pos];
      y = strong[pos + 1];
      sprite = strong[pos + SWING_FRAME];
    } else {
      x = normal[pos];
      y = normal[pos + 1];
      sprite = normal[pos + SWING_FRAME];
    }
    if (playerFacesLeft) x = -x;
    queueSprite(0, playerX + x, playerY + y, sprite, flip);
    --attackFrames;
  }
}

void handleInput(void)
{
  firePressed = fireButton();
  if (firePressed) {
    if (pressed) firePressed = 0;
    else if (!attackFrames && !deathPhase && !climbing && !rideOrEntryTimer && !ridingPair) {
      pressed = 1;
      attackFrames = ATTACK_TICKS;
    }
  } else pressed = 0;
}
