#include "display.h"
#include "play.h"

enum flyerState {
  FLYER_IDLE = 0, FLYING = 1, FLYER_HIT = 2
};
enum trapDirection {
  SHOT_IDLE = 0, SHOT_LEFT = 1, SHOT_DOWN = 2, SHOT_RIGHT = 3
};

/* Contact bounds and ladder alignment */
enum {
  HAZARD_LEFT = 21, HAZARD_RIGHT = 5, HAZARD_TOP = 27, HAZARD_BOTTOM = 16,
  LADDER_REACH = 8, LADDER_END_GAP = 3, LADDER_ALIGNMENT = 4
};

/* Prize box timing, wobble and drop */
enum {
  PRIZE_DROPPING = 128, DROP_ACCELERATION = 4, DROP_SPEED_LIMIT = 20, BOX_END = 70,
  BOX_DELAY = 15, BOX_OPEN = 21, BOX_OFFSET_X = 4, BOX_OFFSET_Y = 11,
  BOX_OPEN_START = 16, BOX_FIRST_FRAME = 86, BOX_OPEN_DELAY = 20, BOX_CLOSE = 65,
  WOBBLE_MASK = 3, WOBBLE_DOWN = 1, WOBBLE_LEFT = 2, WOBBLE_UP = 3,
  BOX_PRIZE_FRAME = 89, BOX_REACH_LEFT = 35, BOX_REACH_RIGHT = 40, BOX_REACH_Y = 20,
  DROP_Y_OFFSET = 10, BOX_LAST_FRAME = 88
};

/* Breakable objects and pickups */
enum {
  BREAKABLE_FOOD_BASE = 128, FOOD_HIGH_OFFSET = 13, FOOD_LOW_OFFSET = 9,
  FOOD_LEFT_REACH = 30, FOOD_RIGHT_REACH = 35, SCORE_RISE = 4, BREAKABLE_POINTS = 50,
  BREAKABLE_HAZARD_BASE = 147, BREAKABLE_Y = 2, BREAKABLE_RIGHT = 40,
  BREAKABLE_LEFT = 35, BREAKABLE_RADIUS = 25, BREAKABLE_HEIGHT = 35,
  HIDDEN_FOOD_OFFSET = 40, HIDDEN_FOOD_BASE = 61, PICKUP_REACH = 20, PICKUP_ABOVE = 25,
  PICKUP_BELOW = 10, HIDDEN_FOOD_POINTS = 100, REVEAL_REACH = 10, REVEAL_ABOVE = 15,
  REVEAL_Y = 6, FOOD_SHAPE_BASE = 61, FOOD_SPRITE_BASE = 62
};

/* Rising hazards and shooters */
enum {
  HAZARD_RISING = 84, HAZARD_FALLING = 85, ARC_LEFT = 23, ARC_RIGHT = 15,
  ARC_HEIGHT = 25, SHOOTER_GONE = 4, SHOOTER_FIRE = 94, SHOOTER_HIT = 3,
  SHOOTER_BASE = 92, SHOT_OFFSET_X = 12, SHOT_OFFSET_Y = 18, SHOOTER_HURT = 95,
  SHOOTER_RETREAT = 10, SHOOTER_REACH = 30, SHOOTER_LEFT_REACH = 36,
  SHOOTER_POINTS = 100, SHOOTER_SHOT = 96, SHOT_RIGHT_EDGE = 20, SHOT_LEFT_EDGE = 10,
  SHOT_TOP_EDGE = 12, SHOT_BOTTOM_EDGE = 23, SHOT_SPEED = 12, SHOT_MARGIN = 70
};

/* Flight and knockback */
enum {
  FLYER_TRIGGER_X = 220, FLYER_START_X = 355, LANE_MASK = 3, FLYER_STEP = 8,
  FLYER_BASE = 41, FLIGHT_MASK = 7, FLYER_MARGIN = 50, FLYER_LEFT = 30,
  FLYER_RIGHT = 10, FLYER_ABOVE = 20, FLYER_BELOW = 18, FLYER_REACH_RIGHT = 52,
  FLYER_REACH_LEFT = 47, FLYER_RECOIL = 30, FLYER_RECOVERY = 6, FLYER_HURT_FRAME = 44
};

/* Lift, doors and ceiling trap */
enum {
  LIFT_REACH = 20, LIFT_BOTTOM = 31, LIFT_TOP = 5, DOOR_REACH = 8,
  ANIMATED_HAZARD_BASE = 26, ANIM_LEFT = 22, ANIM_RIGHT = 7, ANIM_ABOVE = 20,
  EXIT_DISTANCE = 8, CEILING_PERIOD = 17, CEILING_START = 2, CEILING_END = 7,
  CEILING_CLOSED = 119, CEILING_SHORT_REACH = 30, CEILING_RETRACT = 6,
  CEILING_HALF_Y = 10, CEILING_HALF = 120, CEILING_MID_REACH = 45, CEILING_FULL_Y = 16,
  CEILING_OPEN = 121, CEILING_FULL_REACH = 64, CEILING_LEFT = 23, CEILING_RIGHT = 16,
  CEILING_TOP = 25
};

/* Wandering enemy */
enum {
  WANDER_REMOVED = 2, JITTER_Y_RANGE = 7, JITTER_Y_CENTER = 3, JITTER_X_RANGE = 11,
  JITTER_X_CENTER = 5, WANDER_MARGIN = 30, WANDER_LIMIT = 140, WANDER_RESET_Y = 130,
  WANDER_FRAME = 1, WANDER_BASE = 122, WANDER_CONTACT_X = 30, WANDER_CONTACT_Y = 4,
  WANDER_SWING_Y = 10, WANDER_RIGHT_REACH = 35, WANDER_POINTS = 10,
  WANDER_LEFT_REACH = 50
};

/* Spikes, offset ladder and patrols */
enum {
  SPIKE_LEFT = 20, SPIKE_RIGHT = 18, SPIKES_FALLING = 3, SPIKES_HIDDEN = 0,
  SPIKES_RISING = 1, SPIKES_UP = 2, SPIKES_START = 15, SPIKES_END = 30,
  SPIKES_REPEAT = 45, SPIKES_RESTART = 14, LADDER_LIP = 12, LADDER_START = 4,
  LADDER_CLEARANCE = 2, LADDER_EXIT = 8, PATROL_PERIOD_MASK = 31, PATROL_SWITCH = 16,
  PATROL_RIGHT_EDGE = 20, PATROL_LEFT_EDGE = 25, PATROL_HEIGHT = 30,
  PATROL_PICKUP_LEFT = 10, PATROL_POINTS = 100
};

/* Large food and extending trap */
enum {
  LARGE_FOOD = 117, CRACKED_FOOD = 126, LARGE_FOOD_Y = 7, LARGE_LEFT_REACH = 50,
  LARGE_RIGHT_REACH = 40, TRAP_BASE = 150, TRAP_PERIOD = 40, TRAP_CLOSED = 151,
  TRAP_DELAY = 10, TRAP_OPEN_START = 12, TRAP_HALF = 152, TRAP_RISE = 11,
  TRAP_FALL = 20, TRAP_OPEN = 153, TRAP_OPEN_END = 19, TRAP_RETRACT = 21, TRAP_X = 16,
  TRAP_Y = 20, CLOSED_TOP = 25, CLOSED_RIGHT = 44, CLOSED_LEFT = 15, OPEN_TOP = 53,
  OPEN_BOTTOM = 23, OPEN_RIGHT = 51, OPEN_LEFT = 14
};

/* Aimed projectiles */
enum {
  MUZZLE_CENTER = 5, MUZZLE_Y = 5, AIM_BAND = 30, MUZZLE_LEFT = 4, MUZZLE_RIGHT = 8,
  AIMED_MARGIN = 2, AIMED_HEIGHT = 20, AIMED_WIDTH = 24, SHOT_FRAME_DOWN = 154,
  SHOT_STEP_Y = 7, SHOT_FRAME_LEFT = 148, SHOT_STEP_X = 6, SHOT_LEFT_MARGIN = 10,
  SHOT_FRAME_RIGHT = 149, LAUNCHER_RELOAD_Y = 30, LAUNCHER_IDLE = 146,
  LAUNCHER_FIRED = 147
};

/* Diagonal hazards and slow shooter */
enum {
  DIAGONAL_STEP = 3, UP_LEFT_FRAME = 56, UP_RIGHT_FRAME = 58, DOWN_LEFT_FRAME = 57,
  DOWN_RIGHT_FRAME = 59, DIAGONAL_LEFT = 30, DIAGONAL_RIGHT = 10, DIAGONAL_TOP = 10,
  DIAGONAL_BOTTOM = 20, SLOW_GONE = 8, SHOOTER_IDLE = 93, SLOW_HIT = 7,
  SHOOTER_FIRE_Y = 5, SLOW_FIRE_TICK = 2, SLOW_RESET_TICK = 6, SHOOTER_HURT_Y = 7,
  SLOW_HIT_WINDOW = 3
};

/* Paired animation, spring and sleeping patrol */
enum {
  PAIR_FIRST_Y = 159, PAIR_FRAME_TICKS = 3, PAIR_FIRST_LIMIT = 61, PAIR_SECOND_Y = 165,
  PAIR_SECOND_LIMIT = 81, SPRING_RIGHT = 10, SPRING_LEFT = 20, SPRING_CONTACT = 12,
  SPRING_PUSH = 5, SPRING_KICK = 10, SPRING_POWER = 40,
  TEMP_SPRING_JUMP = RESTORE_JUMP | SPRING_POWER, SPRING_OFFSET = 4,
  WAKE_DISTANCE = 70, SLEEP_FRAME = 51
};

/* Variable-length room records. The leading word selects the object type. */
#include "levels.h"
#include "room.h"
extern int __abs__(int);

extern int *roomObjects;
extern int limitX, limitY, returnX, returnY, dropX, dropY, dropSpeed, patrolCycle;
extern word animationTick, savedPower;
extern int powerFrames[], foodPoints[], flightFrames[], spikeFrames[];
extern int stageOnePatrolSpec[], shooterSpec[], heavyPatrolSpec[],
    widePatrolSpec[], activePatrolSpec[], restingPatrolSpec[];
extern int contactPatrolSpec[], stageThreePatrolSpec[],
    stageThreeHeavySpec[], sleeperSpec[], finalPatrolSpec[];
#include "shape.h"
extern void hurtPlayer(word amount), award(int x, int y, word points);
extern void moveEnemy(int *spec, struct enemy *instance, word shoots), powerUp(word item);

#define object (*(union roomRecord *)record)
#define PATROL_BODY ((struct enemy *)(record + 1))
void updateObjects(void)
{
  register int x, y;
  int *record;
  int sprite;
  /* These paths reuse one stack word, with a different role in each case. */
  union { int wobble, carrying, jitter, launcherFrame; } step;
  struct enemy *enemy;
  roomCleared = 1;
  record = roomObjects;
  if (!record) return;
  while (*record) {
    switch (*record) {
      case OBJ_CONTACT_HAZARD:
        if (object.contactHazard.x - HAZARD_LEFT < playerX &&
            object.contactHazard.x + HAZARD_RIGHT > playerX &&
            playerY + HAZARD_TOP > object.contactHazard.y &&
                object.contactHazard.y - HAZARD_BOTTOM > playerY)
          hurtPlayer(LIGHT_DAMAGE);
        record += RECORD_WORDS(contactHazard);
        break;

      case OBJ_LADDER:
        if (playerX - LADDER_REACH < object.ladder.x && playerX + LADDER_REACH > object.ladder.x) {
          if (moveUp) {
            if (playerY - object.ladder.top < LADDER_END_GAP && climbing) {
              climbing = 0;
              playerY = object.ladder.top - 1;
            }
            if (object.ladder.bottom == playerY) {
              walkPhase = 0;
              climbing = 1;
              playerX = object.ladder.x + LADDER_ALIGNMENT;
              playerY -= CLIMB_STEP;
            }
          }
          if (moveDown) {
            if (object.ladder.top == playerY) {
              walkPhase = 0;
              climbing = 1;
              playerX = object.ladder.x + LADDER_ALIGNMENT;
              playerY += CLIMB_STEP;
            }
            if (object.ladder.bottom - playerY < LADDER_END_GAP && climbing) climbing = 0;
          }
        }
        record += RECORD_WORDS(ladder);
        break;

      /* The high bit marks a prize in flight. Its low bits keep the selected
         power-up until the drop animation finishes. */
      case OBJ_PRIZE_BOX:
        if (object.prizeBox.prize & PRIZE_DROPPING) {
          queueSprite(0, playerX, dropY, powerFrames[object.prizeBox.prize - PRIZE_DROPPING], 0);
          dropSpeed += DROP_ACCELERATION;
          dropY += dropSpeed;
          if (dropSpeed == DROP_SPEED_LIMIT) {
            powerUp(object.prizeBox.prize - PRIZE_DROPPING);
            object.prizeBox.prize = 0;
          }
        }
        if (object.prizeBox.timer < BOX_END) {
          ++object.prizeBox.timer;
          if (object.prizeBox.timer > BOX_DELAY && object.prizeBox.timer < BOX_OPEN)
            queueSprite(0, object.prizeBox.x + BOX_OFFSET_X, object.prizeBox.y + BOX_OFFSET_Y,
                ((object.prizeBox.timer - BOX_OPEN_START) >> 1) + BOX_FIRST_FRAME, 0);
          if (object.prizeBox.timer > BOX_OPEN_DELAY) {
            if (object.prizeBox.timer == BOX_OPEN) object.prizeBox.prize = rand() % POWER_COUNT;
            if (object.prizeBox.timer < BOX_CLOSE) {
              step.wobble = object.prizeBox.timer & WOBBLE_MASK;
              x = object.prizeBox.x;
              y = object.prizeBox.y;
              if (!step.wobble) ++x;
              if (step.wobble == WOBBLE_DOWN) ++y;
              if (step.wobble == WOBBLE_LEFT) --x;
              if (step.wobble == WOBBLE_UP) --y;
              queueSprite(0, x, y, BOX_PRIZE_FRAME, 0);
              if (x + BOX_REACH_LEFT > playerX && x - BOX_REACH_RIGHT < playerX &&
                  y - PLAYER_FEET < playerY && y + BOX_REACH_Y > playerY &&
                      attackFrames == HIT_FRAME) {
                object.prizeBox.prize |= PRIZE_DROPPING;
                dropSpeed = -DROP_SPEED_LIMIT;
                dropX = x;
                dropY = y + DROP_Y_OFFSET;
                object.prizeBox.timer = BOX_CLOSE;
                clubEffect();
              }
            } else
              queueSprite(0, object.prizeBox.x + BOX_OFFSET_X, object.prizeBox.y + BOX_OFFSET_Y,
                  BOX_LAST_FRAME - ((object.prizeBox.timer - BOX_CLOSE) >> 1), 0);
          }
        }
        record += RECORD_WORDS(prizeBox);
        break;

      case OBJ_BREAKABLE_FOOD:
        if (object.breakableFood.hits) {
          queueSprite(0, object.breakableFood.x,
              object.breakableFood.y, BREAKABLE_FOOD_BASE - object.breakableFood.hits, 0);
          if (levelDataNumber == RESOURCE_FIVE ||
              levelDataNumber == RESOURCE_SEVEN) y = FOOD_HIGH_OFFSET;
          else y = FOOD_LOW_OFFSET;
          if (object.breakableFood.y - y == playerY && attackFrames == HIT_FRAME &&
              ((playerFacesLeft && object.breakableFood.x + FOOD_LEFT_REACH > playerX &&
                  object.breakableFood.x < playerX) ||
               (!playerFacesLeft && object.breakableFood.x > playerX &&
                   object.breakableFood.x - FOOD_RIGHT_REACH < playerX))) {
            --object.breakableFood.hits;
            if (object.breakableFood.hits && strongClub) --object.breakableFood.hits;
            if (!object.breakableFood.hits) {
              ++foodCount;
              drawFood();
              award(object.breakableFood.x, object.breakableFood.y - SCORE_RISE, BREAKABLE_POINTS);
            }
          }
        }
        record += RECORD_WORDS(breakableFood);
        break;

      case OBJ_BREAKABLE_HAZARD:
        if (object.breakableHazard.hits) {
          queueSprite(0, object.breakableHazard.x,
              object.breakableHazard.y, BREAKABLE_HAZARD_BASE - object.breakableHazard.hits, 0);
          if (object.breakableHazard.y - BREAKABLE_Y == playerY && attackFrames == HIT_FRAME &&
              ((!playerFacesLeft && playerX + BREAKABLE_RIGHT > object.breakableHazard.x &&
                  object.breakableHazard.x > playerX) ||
               (playerFacesLeft && object.breakableHazard.x + BREAKABLE_LEFT > playerX &&
                   object.breakableHazard.x < playerX))) {
            --object.breakableHazard.hits;
            if (strongClub && object.breakableHazard.hits) --object.breakableHazard.hits;
            clubEffect();
          }
          if (object.breakableHazard.hits && object.breakableHazard.y > playerY &&
              playerX + BREAKABLE_RADIUS > object.breakableHazard.x &&
              object.breakableHazard.x + BREAKABLE_RADIUS > playerX &&
                  object.breakableHazard.y - BREAKABLE_HEIGHT < playerY)
            hurtPlayer(LETHAL_DAMAGE);
        }
        record += RECORD_WORDS(breakableHazard);
        break;

      case OBJ_HIDDEN_FOOD:
        if (object.hiddenFood.state) {
          if (object.hiddenFood.state == FOOD_REVEALED) {
            queueSprite(0, object.hiddenFood.x + HIDDEN_FOOD_OFFSET,
                object.hiddenFood.y, object.hiddenFood.kind + HIDDEN_FOOD_BASE, 0);
            if (playerX + PICKUP_REACH > object.hiddenFood.x + HIDDEN_FOOD_OFFSET &&
                playerX - PICKUP_REACH < object.hiddenFood.x + HIDDEN_FOOD_OFFSET &&
                playerY + PICKUP_ABOVE > object.hiddenFood.y &&
                    playerY - PICKUP_BELOW < object.hiddenFood.y) {
              object.hiddenFood.state = 0;
              award(object.hiddenFood.x + HIDDEN_FOOD_OFFSET, object.hiddenFood.y - SCORE_RISE,
                  HIDDEN_FOOD_POINTS);
              ++foodCount;
              drawFood();
            }
          } else if (playerX + REVEAL_REACH > object.hiddenFood.x &&
              playerX - REVEAL_REACH < object.hiddenFood.x && attackFrames == HIT_FRAME &&
                     playerY + REVEAL_ABOVE > object.hiddenFood.y &&
                         playerY - REVEAL_REACH < object.hiddenFood.y) {
            --object.hiddenFood.state;
            queueSprite(0, object.hiddenFood.x + HIDDEN_FOOD_OFFSET,
                object.hiddenFood.y - REVEAL_Y, object.hiddenFood.kind + HIDDEN_FOOD_BASE, 0);
            clubEffect();
          }
        }
        record += RECORD_WORDS(hiddenFood);
        break;

      case OBJ_FOOD:
        if (object.food.active == 1) {
          x = object.food.x;
          y = object.food.y;
          y -= shapes[object.food.kind + spriteBase + FOOD_SHAPE_BASE].height;
          queueSprite(0, x, y, object.food.kind + FOOD_SPRITE_BASE, 0);
          if (playerX + PICKUP_REACH > x && playerX - PICKUP_REACH < x &&
              playerY + PICKUP_ABOVE > y && playerY - PICKUP_BELOW < y) {
            object.food.active = 0;
            award(x, y, foodPoints[object.food.kind]);
            ++foodCount;
            drawFood();
          }
        }
        record += RECORD_WORDS(food);
        break;

      case OBJ_TRAVEL_SPRITES:
        if (!rideOrEntryTimer && !ridingPair) {
          queueSprite(0, object.travelSprites.x,
              object.travelSprites.y, object.travelSprites.sprite, 0);
          queueSprite(0, object.travelSprites.otherX,
              object.travelSprites.otherY, object.travelSprites.otherSprite, 0);
        }
        record += RECORD_WORDS(travelSprites);
        break;

      case OBJ_VERTICAL_HAZARD:
        if (!object.verticalHazard.falling) {
          queueSprite(0, object.verticalHazard.x, object.verticalHazard.y, HAZARD_RISING, 0);
          object.verticalHazard.y -= object.verticalHazard.speed;
          --object.verticalHazard.speed;
          if (!object.verticalHazard.speed) object.verticalHazard.falling = 1;
        } else {
          queueSprite(0, object.verticalHazard.x, object.verticalHazard.y, HAZARD_FALLING, 0);
          object.verticalHazard.y += object.verticalHazard.speed;
          ++object.verticalHazard.speed;
          if (object.verticalHazard.speed == HAZARD_END_SPEED) {
            object.verticalHazard.falling = 0;
            object.verticalHazard.y = HAZARD_START_Y;
          }
        }
        if (object.verticalHazard.x - ARC_LEFT < playerX &&
            object.verticalHazard.x + ARC_RIGHT > playerX &&
            object.verticalHazard.y - ARC_HEIGHT < playerY &&
                object.verticalHazard.y + ARC_HEIGHT > playerY)
          hurtPlayer(CONTACT_DAMAGE);
        record += RECORD_WORDS(verticalHazard);
        break;

      case OBJ_STAGE_ONE_PATROL:
        moveEnemy(stageOnePatrolSpec, PATROL_BODY, 0);
        record += PATROL_WORDS;
        break;
      case OBJ_SHOOTING_PATROL:
        moveEnemy(shooterSpec, PATROL_BODY, 1);
        record += PATROL_WORDS;
        break;
      case OBJ_STAGE_ONE_HEAVY:
        moveEnemy(heavyPatrolSpec, PATROL_BODY, 0);
        record += PATROL_WORDS;
        break;
      case OBJ_STAGE_ONE_WIDE:
        moveEnemy(widePatrolSpec, PATROL_BODY, 0);
        record += PATROL_WORDS;
        break;

      case OBJ_LEFT_SHOOTER:
        if (object.leftShooter.phase < SHOOTER_GONE) {
          if (!object.leftShooter.phase) {
            queueSprite(0, object.leftShooter.x, object.leftShooter.y, SHOOTER_FIRE, 0);
            if (!object.leftShooter.firing && !deathPhase) object.leftShooter.phase = 1;
          } else if (object.leftShooter.phase < SHOOTER_HIT) {
            queueSprite(0, object.leftShooter.x,
                object.leftShooter.y, object.leftShooter.phase + SHOOTER_BASE, 0);
            ++object.leftShooter.phase;
            if (object.leftShooter.phase == SHOOTER_HIT) {
              object.leftShooter.firing = 1;
              object.leftShooter.shotX = object.leftShooter.x - SHOT_OFFSET_X;
              object.leftShooter.shotY = object.leftShooter.y + SHOT_OFFSET_Y;
              object.leftShooter.phase = 0;
            }
          } else {
            queueSprite(0, object.leftShooter.x, object.leftShooter.y, SHOOTER_HURT, 0);
            object.leftShooter.x += SHOOTER_RETREAT;
            if (object.leftShooter.x > SCREEN_WIDTH) object.leftShooter.phase = SHOOTER_GONE;
          }
          if (object.leftShooter.phase < SHOOTER_HIT && attackFrames == HIT_FRAME &&
              object.leftShooter.x + SHOOTER_REACH > playerX &&
              object.leftShooter.x - SHOOTER_LEFT_REACH < playerX &&
                  object.leftShooter.y - SHOOTER_REACH < playerY &&
                      object.leftShooter.y + SHOOTER_REACH > playerY) {
            object.leftShooter.phase = SHOOTER_HIT;
            award(object.leftShooter.x, object.leftShooter.y, SHOOTER_POINTS);
          }
        }
        if (object.leftShooter.firing) {
          queueSprite(0, object.leftShooter.shotX, object.leftShooter.shotY, SHOOTER_SHOT, 0);
          if (object.leftShooter.shotX < playerX + SHOT_RIGHT_EDGE &&
              object.leftShooter.shotX > playerX - SHOT_LEFT_EDGE &&
              object.leftShooter.shotY + SHOT_TOP_EDGE > playerY &&
                  object.leftShooter.shotY < playerY + SHOT_BOTTOM_EDGE) {
            object.leftShooter.firing = 0;
            hurtPlayer(LIGHT_DAMAGE);
          }
          object.leftShooter.shotX -= SHOT_SPEED;
          if (object.leftShooter.shotX < -SHOT_MARGIN) object.leftShooter.firing = 0;
        }
        record += RECORD_WORDS(leftShooter);
        break;

      case OBJ_FLYER:
        if (!object.flyer.state && playerX < FLYER_TRIGGER_X) {
          object.flyer.state = FLYING;
          object.flyer.x = FLYER_START_X;
          ++object.flyer.lane;
          object.flyer.lane &= LANE_MASK;
        }
        y = record[object.flyer.lane + FIRST_FLIGHT_HEIGHT];
        if (object.flyer.state == FLYING) {
          if (animationTick) object.flyer.x -= FLYER_STEP;
          x = object.flyer.x;
          queueSprite(0, object.flyer.x, y, flightFrames[object.flyer.frame] + FLYER_BASE, 0);
          if (animationTick) ++object.flyer.frame;
          object.flyer.frame &= FLIGHT_MASK;
          if (object.flyer.x < -FLYER_MARGIN) object.flyer.state = FLYER_IDLE;
          else {
            if (x - FLYER_LEFT < playerX && x + FLYER_RIGHT > playerX &&
                y - FLYER_ABOVE < playerY && y + FLYER_BELOW > playerY)
              hurtPlayer(CONTACT_DAMAGE);
            if (attackFrames == HIT_FRAME && playerX + FLYER_REACH_RIGHT > x &&
                playerX - FLYER_REACH_LEFT < x &&
                playerY + PLAYER_FEET > y && playerY - PLAYER_FEET < y && !playerFacesLeft) {
              object.flyer.state = FLYER_HIT;
              object.flyer.frame = 0;
              clubEffect();
            }
          }
        }
        if (object.flyer.state == FLYER_HIT) {
          if (animationTick) {
            object.flyer.x += FLYER_RECOIL;
            ++object.flyer.frame;
          }
          if (object.flyer.frame == FLYER_RECOVERY) object.flyer.state = FLYING;
          queueSprite(0, object.flyer.x, y, FLYER_HURT_FRAME, 0);
        }
        record += RECORD_WORDS(flyer);
        break;

      /* Test support against the old platform height before moving it. Then
         carry a standing player to the new height. */
      case OBJ_LIFT:
        x = object.lift.x;
        step.carrying = 0;
        if (!launched && x - LIFT_REACH < playerX && x + LIFT_REACH > playerX &&
            playerY + LIFT_BOTTOM > object.lift.y && playerY + LIFT_TOP < object.lift.y)
          onPlatform = step.carrying = 1;
        if (!object.lift.descending) {
          object.lift.y -= object.lift.speed;
          if (object.lift.y < object.lift.top) object.lift.descending = 1;
        } else {
          object.lift.y += object.lift.speed;
          if (object.lift.y > object.lift.bottom) object.lift.descending = 0;
        }
        queueSprite(0, x, object.lift.y, LIFT_SPRITE, 0);
        if (step.carrying) playerY = object.lift.y - PLAYER_FEET;
        record += RECORD_WORDS(lift);
        break;

      case OBJ_DECORATION:
        queueSprite(0, object.decoration.x, object.decoration.y, object.decoration.sprite, 0);
        record += RECORD_WORDS(decoration);
        break;

      /* The low two bits count entry frames. The destination survives in the
         upper bits until the room loop consumes it. */
      case OBJ_BONUS_DOOR:
        if (object.bonusDoor.x - DOOR_REACH < playerX &&
            object.bonusDoor.x + DOOR_REACH > playerX && object.bonusDoor.y == playerY &&
            moveDown && !bonusEntry) {
          playerX = object.bonusDoor.x;
          bonusEntry = object.bonusDoor.destination;
          bonusEntry <<= ENTRY_BITS;
          bonusEntry |= 1;
        }
        record += RECORD_WORDS(bonusDoor);
        break;

      case OBJ_ANIMATED_HAZARD:
        if (animationTick) object.animatedHazard.frame ^= 1;
        x = object.animatedHazard.x;
        queueSprite(0, x, object.animatedHazard.y,
            object.animatedHazard.frame + ANIMATED_HAZARD_BASE, 0);
        if (x - ANIM_LEFT < playerX && x + ANIM_RIGHT > playerX &&
            object.animatedHazard.y - ANIM_ABOVE < playerY)
          hurtPlayer(LIGHT_DAMAGE);
        record += RECORD_WORDS(animatedHazard);
        break;

      case OBJ_RIGHT_EXIT:
        if (limitX - EXIT_DISTANCE < playerX) {
          changeRoom = 1;
          roomNumber = object.rightExit.destination;
          returnX = object.rightExit.arrivalX;
          returnY = object.rightExit.arrivalY;
          shieldTicks = RETURN_SHIELD;
        }
        record += RECORD_WORDS(rightExit);
        break;

      case OBJ_CEILING_TRAP:
        if (object.ceilingTrap.phase == CEILING_PERIOD) object.ceilingTrap.phase = 0;
        else if (animationTick) ++object.ceilingTrap.phase;
        x = object.ceilingTrap.x;
        if (object.ceilingTrap.phase < CEILING_START || object.ceilingTrap.phase > CEILING_END) {
          queueSprite(0, x, object.ceilingTrap.y, CEILING_CLOSED, 0);
          if ((jumpPower & JUMP_MASK) > NORMAL_JUMP) y = CEILING_SHORT_REACH;
          else y = 0;
        }
        if (object.ceilingTrap.phase == CEILING_START ||
            object.ceilingTrap.phase == CEILING_RETRACT || object.ceilingTrap.phase == CEILING_END) {
          queueSprite(0, x, object.ceilingTrap.y + CEILING_HALF_Y, CEILING_HALF, 0);
          y = CEILING_MID_REACH;
        }
        if (object.ceilingTrap.phase > CEILING_START && object.ceilingTrap.phase < CEILING_RETRACT) {
          queueSprite(0, x, object.ceilingTrap.y + CEILING_FULL_Y, CEILING_OPEN, 0);
          y = CEILING_FULL_REACH;
        }
        if (x - CEILING_LEFT < playerX && x + CEILING_RIGHT > playerX &&
            object.ceilingTrap.y + CEILING_TOP < playerY &&
                object.ceilingTrap.y + y + CEILING_FULL_Y > playerY)
          hurtPlayer(LIGHT_DAMAGE);
        record += RECORD_WORDS(ceilingTrap);
        break;

      case OBJ_WANDERER:
        if (!(object.wanderer.flags & WANDER_REMOVED)) {
          if (animationTick) {
            step.jitter = rand() % JITTER_Y_RANGE;
            object.wanderer.y += step.jitter;
            object.wanderer.y -= JITTER_Y_CENTER;
            step.jitter = rand() % JITTER_X_RANGE;
            object.wanderer.x += step.jitter;
            object.wanderer.x -= JITTER_X_CENTER;
          }
          if (object.wanderer.x < limitY) object.wanderer.x = limitY;
          if (object.wanderer.x > limitX - WANDER_MARGIN) object.wanderer.x = limitX - WANDER_MARGIN;
          if (object.wanderer.y > WANDER_LIMIT) object.wanderer.y = WANDER_RESET_Y;
          x = object.wanderer.x;
          y = object.wanderer.y;
          if (animationTick) object.wanderer.flags ^= WANDER_FRAME;
          queueSprite(0, x, y, (object.wanderer.flags & WANDER_FRAME) + WANDER_BASE, 0);
          if (playerX < x && x - WANDER_CONTACT_X < playerX && playerY - WANDER_CONTACT_Y < y)
            hurtPlayer(LIGHT_DAMAGE);
          if (playerY - WANDER_SWING_Y < y && attackFrames == HIT_FRAME) {
            if (!playerFacesLeft && playerX < x && x - WANDER_RIGHT_REACH < playerX) {
              object.wanderer.flags |= WANDER_REMOVED;
              award(x, y, WANDER_POINTS);
            }
            if (playerFacesLeft && x + WANDER_LEFT_REACH > playerX && playerX > x) {
              object.wanderer.flags |= WANDER_REMOVED;
              award(x, y, WANDER_POINTS);
            }
          }
        }
        record += RECORD_WORDS(wanderer);
        break;

      case OBJ_POWER_ITEM:
        if (object.powerItem.active == 1) {
          x = object.powerItem.x;
          y = object.powerItem.y;
          y -= shapes[powerFrames[object.powerItem.kind] + spriteBase - 1].height;
          queueSprite(0, x, y, powerFrames[object.powerItem.kind], 0);
          if (playerX + PICKUP_REACH > x && playerX - PICKUP_REACH < x &&
              playerY + PICKUP_REACH > y && playerY - PICKUP_BELOW < y) {
            object.powerItem.active = 0;
            powerUp(object.powerItem.kind);
          }
        }
        record += RECORD_WORDS(powerItem);
        break;

      case OBJ_FLOOR_SPIKES:
        x = object.floorSpikes.x;
        y = object.floorSpikes.y;
        queueSprite(0, x, y, spikeFrames[object.floorSpikes.frame], 0);
        if (object.floorSpikes.frame && x - SPIKE_LEFT < playerX &&
            x + SPIKE_RIGHT > playerX && playerY + PLAYER_FEET > y - 1)
          hurtPlayer(LIGHT_DAMAGE);
        if (object.floorSpikes.frame == SPIKES_FALLING) object.floorSpikes.frame = SPIKES_HIDDEN;
        if (object.floorSpikes.frame == SPIKES_RISING) object.floorSpikes.frame = SPIKES_UP;
        if (animationTick) ++object.floorSpikes.timer;
        if (object.floorSpikes.timer == SPIKES_START) object.floorSpikes.frame = SPIKES_RISING;
        else if (object.floorSpikes.timer == SPIKES_END) object.floorSpikes.frame = SPIKES_FALLING;
        else if (object.floorSpikes.timer == SPIKES_REPEAT) object.floorSpikes.timer = SPIKES_RESTART;
        record += RECORD_WORDS(floorSpikes);
        break;

      case OBJ_OFFSET_LADDER:
        if (playerX - LADDER_REACH < object.offsetLadder.x &&
            playerX + LADDER_REACH > object.offsetLadder.x) {
          if (moveUp) {
            if (object.offsetLadder.top + LADDER_LIP > playerY &&
                object.offsetLadder.top + LADDER_START < playerY && climbing) {
              climbing = 0;
              playerY = object.offsetLadder.top - LADDER_CLEARANCE;
            }
            if (object.offsetLadder.bottom == playerY) {
              walkPhase = 0;
              climbing = 1;
              playerX = object.offsetLadder.x + LADDER_ALIGNMENT;
              playerY -= CLIMB_STEP;
            }
          }
          if (moveDown) {
            if (object.offsetLadder.top == playerY) {
              playerY = object.offsetLadder.top + LADDER_LIP;
              walkPhase = 0;
              climbing = 1;
              playerX = object.offsetLadder.x + LADDER_ALIGNMENT;
              playerY += CLIMB_STEP;
            }
            if (object.offsetLadder.bottom - LADDER_EXIT < playerY && climbing) {
              climbing = 0;
              playerY = object.offsetLadder.bottom;
            }
          }
        }
        record += RECORD_WORDS(offsetLadder);
        break;

      /* Alternate two specifications on a 32-tick cycle while preserving the
         collectible state. */
      case OBJ_ALTERNATING_PATROL:
        if (animationTick) ++patrolCycle;
        patrolCycle &= PATROL_PERIOD_MASK;
        if (patrolCycle > PATROL_SWITCH && object.patrol.body.state != COLLECTIBLE) {
          object.patrol.body.hitsOrTime = 0;
          moveEnemy(activePatrolSpec, PATROL_BODY, 0);
        } else moveEnemy(restingPatrolSpec, PATROL_BODY, 0);
        record += PATROL_WORDS;
        break;

      case OBJ_CONTACT_PATROL:
        moveEnemy(contactPatrolSpec, PATROL_BODY, 0);
        enemy = PATROL_BODY;
        if (enemy->state == PATROLLING && playerX + PATROL_RIGHT_EDGE > enemy->x &&
            playerX - PATROL_LEFT_EDGE < enemy->x &&
            playerY + PATROL_HEIGHT > enemy->y && playerY - PATROL_HEIGHT < enemy->y)
          hurtPlayer(CONTACT_DAMAGE);
        if (enemy->state == COLLECTIBLE && enemy->x + PATROL_RIGHT_EDGE > playerX &&
            enemy->x - PATROL_PICKUP_LEFT < playerX &&
            enemy->y - PATROL_HEIGHT < playerY && enemy->y + PATROL_HEIGHT > playerY) {
          award(enemy->x, enemy->y, PATROL_POINTS);
          enemy->state = REMOVED;
          ++foodCount;
          drawFood();
        }
        record += PATROL_WORDS;
        break;

      case OBJ_LARGE_FOOD:
        if (object.largeFood.hits) {
          x = object.largeFood.x;
          y = object.largeFood.y;
          if (object.largeFood.hits == FOOD_HITS) sprite = LARGE_FOOD;
          else sprite = CRACKED_FOOD;
          queueSprite(0, x, y, sprite, 0);
          if (y - LARGE_FOOD_Y == playerY && attackFrames == HIT_FRAME &&
              ((playerFacesLeft && x + LARGE_LEFT_REACH > playerX && playerX > x) ||
               (!playerFacesLeft && playerX < x && x - LARGE_RIGHT_REACH < playerX))) {
            clubEffect();
            --object.largeFood.hits;
            if (object.largeFood.hits && strongClub) --object.largeFood.hits;
            if (!object.largeFood.hits) {
              ++foodCount;
              drawFood();
              award(x, y - SCORE_RISE, BREAKABLE_POINTS);
            }
          }
        }
        record += RECORD_WORDS(largeFood);
        break;

      case OBJ_EXTENDING_TRAP:
        x = object.extendingTrap.x;
        y = object.extendingTrap.y;
        queueSprite(0, x, y, TRAP_BASE, 0);
        if (animationTick) ++object.extendingTrap.phase;
        if (object.extendingTrap.phase == TRAP_PERIOD) object.extendingTrap.phase = 0;
        sprite = TRAP_CLOSED;
        if (object.extendingTrap.phase > TRAP_DELAY &&
            object.extendingTrap.phase < TRAP_OPEN_START) sprite = TRAP_HALF;
        if (object.extendingTrap.phase > TRAP_RISE &&
            object.extendingTrap.phase < TRAP_FALL) sprite = TRAP_OPEN;
        if (object.extendingTrap.phase > TRAP_OPEN_END &&
            object.extendingTrap.phase < TRAP_RETRACT) sprite = TRAP_HALF;
        queueSprite(0, x + TRAP_X, y + TRAP_Y, sprite, 0);
        if (sprite == TRAP_CLOSED && y + CLOSED_TOP > playerY && playerY + PLAYER_FEET > y + TRAP_Y &&
            x + CLOSED_RIGHT > playerX && x + CLOSED_LEFT < playerX) hurtPlayer(CONTACT_DAMAGE);
        if (sprite > TRAP_CLOSED && y + OPEN_TOP > playerY && y + OPEN_BOTTOM < playerY &&
            x + OPEN_RIGHT > playerX && x + OPEN_LEFT < playerX) hurtPlayer(CONTACT_DAMAGE);
        record += RECORD_WORDS(extendingTrap);
        break;

      case OBJ_AIMED_TRAP:
        x = object.aimedTrap.x;
        y = object.aimedTrap.y;
        if (!object.aimedTrap.direction) {
          object.aimedTrap.shotX = x + MUZZLE_CENTER;
          object.aimedTrap.shotY = y + MUZZLE_Y;
          object.aimedTrap.direction = SHOT_DOWN;
          if (x - AIM_BAND > playerX) {
            object.aimedTrap.shotX = x + MUZZLE_LEFT;
            object.aimedTrap.shotY = y + MUZZLE_Y;
            object.aimedTrap.direction = SHOT_LEFT;
          }
          if (x + AIM_BAND < playerX) {
            object.aimedTrap.shotX = x + MUZZLE_RIGHT;
            object.aimedTrap.shotY = y + MUZZLE_Y;
            object.aimedTrap.direction = SHOT_RIGHT;
          }
        }
        if (object.aimedTrap.shotY > playerY - AIMED_MARGIN &&
            object.aimedTrap.shotY < playerY + AIMED_HEIGHT &&
            object.aimedTrap.shotX > playerX - AIMED_MARGIN &&
                object.aimedTrap.shotX < playerX + AIMED_WIDTH)
                hurtPlayer(LIGHT_DAMAGE);
        sprite = SHOT_FRAME_DOWN;
        object.aimedTrap.shotY += SHOT_STEP_Y;
        if (object.aimedTrap.direction == SHOT_LEFT) {
          sprite = SHOT_FRAME_LEFT;
          object.aimedTrap.shotX -= SHOT_STEP_X;
          if (object.aimedTrap.shotX < -SHOT_LEFT_MARGIN) object.aimedTrap.direction = SHOT_IDLE;
        }
        if (object.aimedTrap.direction == SHOT_RIGHT) {
          sprite = SHOT_FRAME_RIGHT;
          object.aimedTrap.shotX += SHOT_STEP_X;
          if (object.aimedTrap.shotX > SCREEN_WIDTH) object.aimedTrap.direction = SHOT_IDLE;
        }
        if (object.aimedTrap.shotY > y + LAUNCHER_RELOAD_Y) step.launcherFrame = LAUNCHER_IDLE;
        else step.launcherFrame = LAUNCHER_FIRED;
        if (object.aimedTrap.shotY > SCREEN_ROWS) object.aimedTrap.direction = SHOT_IDLE;
        queueSprite(0, x, y, step.launcherFrame, 0);
        queueSprite(0, object.aimedTrap.shotX, object.aimedTrap.shotY, sprite, 0);
        record += RECORD_WORDS(aimedTrap);
        break;

      case OBJ_DIAGONAL_HAZARD:
        x = object.diagonalHazard.x;
        y = object.diagonalHazard.y;
        if (!object.diagonalHazard.falling) {
          if (!object.diagonalHazard.right) { x -= DIAGONAL_STEP; sprite = UP_LEFT_FRAME; }
          else { x += DIAGONAL_STEP; sprite = UP_RIGHT_FRAME; }
          queueSprite(0, x, y, sprite, 0);
          object.diagonalHazard.y -= object.diagonalHazard.speed;
          --object.diagonalHazard.speed;
          object.diagonalHazard.x = x;
          if (!object.diagonalHazard.speed) object.diagonalHazard.falling = 1;
        } else {
          if (!object.diagonalHazard.right) { x -= DIAGONAL_STEP; sprite = DOWN_LEFT_FRAME; }
          else { x += DIAGONAL_STEP; sprite = DOWN_RIGHT_FRAME; }
          queueSprite(0, x, y, sprite, 0);
          object.diagonalHazard.y += object.diagonalHazard.speed;
          ++object.diagonalHazard.speed;
          object.diagonalHazard.x = x;
          if (object.diagonalHazard.speed == HAZARD_END_SPEED) {
            object.diagonalHazard.falling = 0;
            object.diagonalHazard.y = HAZARD_START_Y;
            object.diagonalHazard.x = rand() % DIAGONAL_RANGE;
          }
        }
        if (x - DIAGONAL_LEFT < playerX && x + DIAGONAL_RIGHT > playerX &&
            object.diagonalHazard.y - DIAGONAL_TOP < playerY &&
                object.diagonalHazard.y + DIAGONAL_BOTTOM > playerY) hurtPlayer(CONTACT_DAMAGE);
        record += RECORD_WORDS(diagonalHazard);
        break;

      case OBJ_SLOW_SHOOTER:
        if (object.slowShooter.phase < SLOW_GONE) {
          if (!object.slowShooter.phase) {
            queueSprite(0, object.slowShooter.x, object.slowShooter.y, SHOOTER_IDLE, 0);
            if (!object.slowShooter.firing && !deathPhase) object.slowShooter.phase = 1;
          } else if (object.slowShooter.phase < SLOW_HIT) {
            queueSprite(0, object.slowShooter.x, object.slowShooter.y + SHOOTER_FIRE_Y,
                SHOOTER_FIRE, 0);
            ++object.slowShooter.phase;
            if (object.slowShooter.phase == SLOW_FIRE_TICK) {
              object.slowShooter.firing = 1;
              object.slowShooter.shotX = object.slowShooter.x - SHOT_OFFSET_X;
              object.slowShooter.shotY = object.slowShooter.y + SHOT_OFFSET_Y;
            }
            if (object.slowShooter.phase == SLOW_RESET_TICK) object.slowShooter.phase = 0;
          } else {
            queueSprite(0, object.slowShooter.x, object.slowShooter.y - SHOOTER_HURT_Y,
                SHOOTER_HURT, 0);
            object.slowShooter.x += SHOOTER_RETREAT;
            if (object.slowShooter.x > SCREEN_WIDTH) object.slowShooter.phase = SLOW_GONE;
          }
          if (object.slowShooter.phase < SLOW_HIT_WINDOW && attackFrames == HIT_FRAME &&
              object.slowShooter.x + SHOOTER_REACH > playerX &&
              object.slowShooter.x - SHOOTER_LEFT_REACH < playerX &&
                  object.slowShooter.y - SHOOTER_REACH < playerY &&
                      object.slowShooter.y + SHOOTER_REACH > playerY) {
            object.slowShooter.phase = SLOW_HIT;
            award(object.slowShooter.x, object.slowShooter.y, SHOOTER_POINTS);
          }
        }
        if (object.slowShooter.firing) {
          queueSprite(0, object.slowShooter.shotX, object.slowShooter.shotY, SHOOTER_SHOT, 0);
          if (object.slowShooter.shotX < playerX + SHOT_RIGHT_EDGE &&
              object.slowShooter.shotX > playerX - SHOT_LEFT_EDGE &&
              object.slowShooter.shotY + SHOT_TOP_EDGE > playerY &&
                  object.slowShooter.shotY < playerY + SHOT_BOTTOM_EDGE) {
            object.slowShooter.firing = 0;
            hurtPlayer(LIGHT_DAMAGE);
          }
          object.slowShooter.shotX -= SHOT_SPEED;
          if (object.slowShooter.shotX < -SHOT_MARGIN) object.slowShooter.firing = 0;
        }
        record += RECORD_WORDS(slowShooter);
        break;

      case OBJ_STAGE_THREE_PATROL:
        moveEnemy(stageThreePatrolSpec, PATROL_BODY, 0);
        record += PATROL_WORDS;
        break;
      case OBJ_STAGE_THREE_HEAVY:
        moveEnemy(stageThreeHeavySpec, PATROL_BODY, 0);
        record += PATROL_WORDS;
        break;

      case OBJ_PAIRED_ANIMATION:
        queueSprite(0, object.pairedAnimation.firstX, PAIR_FIRST_Y,
            object.pairedAnimation.firstFrame, 0);
        if (animationTick) ++object.pairedAnimation.firstTick;
        if (object.pairedAnimation.firstTick == PAIR_FRAME_TICKS) {
          object.pairedAnimation.firstTick = 0;
          ++object.pairedAnimation.firstFrame;
          if (object.pairedAnimation.firstFrame == PAIR_FIRST_LIMIT) {
            object.pairedAnimation.firstFrame = PAIR_FIRST_START;
            object.pairedAnimation.firstX =
                rand() % (object.pairedAnimation.right - object.pairedAnimation.left) + object.pairedAnimation.left;
          }
        }
        queueSprite(0, object.pairedAnimation.secondX,
            PAIR_SECOND_Y, object.pairedAnimation.secondFrame, 0);
        if (animationTick) ++object.pairedAnimation.secondTick;
        if (object.pairedAnimation.secondTick == PAIR_FRAME_TICKS) {
          object.pairedAnimation.secondTick = 0;
          ++object.pairedAnimation.secondFrame;
          if (object.pairedAnimation.secondFrame == PAIR_SECOND_LIMIT) {
            object.pairedAnimation.secondFrame = PAIR_SECOND_START;
            object.pairedAnimation.secondX =
                rand() % (object.pairedAnimation.right - object.pairedAnimation.left) + object.pairedAnimation.left;
          }
        }
        record += RECORD_WORDS(pairedAnimation);
        break;

      case OBJ_RANDOM_HAZARD:
        if (!object.randomHazard.falling) {
          queueSprite(0, object.randomHazard.x, object.randomHazard.y, HAZARD_RISING, 0);
          object.randomHazard.y -= object.randomHazard.speed;
          --object.randomHazard.speed;
          if (!object.randomHazard.speed) object.randomHazard.falling = 1;
        } else {
          queueSprite(0, object.randomHazard.x, object.randomHazard.y, HAZARD_FALLING, 0);
          object.randomHazard.y += object.randomHazard.speed;
          ++object.randomHazard.speed;
          if (object.randomHazard.speed == HAZARD_END_SPEED) {
            object.randomHazard.falling = 0;
            object.randomHazard.y = HAZARD_START_Y;
            object.randomHazard.x =
                rand() % (object.randomHazard.right - object.randomHazard.left) + object.randomHazard.left;
          }
        }
        if (object.randomHazard.x - ARC_LEFT < playerX &&
            object.randomHazard.x + ARC_RIGHT > playerX &&
            object.randomHazard.y - ARC_HEIGHT < playerY &&
                object.randomHazard.y + ARC_HEIGHT > playerY)
                hurtPlayer(CONTACT_DAMAGE);
        record += RECORD_WORDS(randomHazard);
        break;

      case OBJ_SPRING:
        x = object.spring.x;
        y = object.spring.y;
        sprite = SPRING_FRAME;
        if (playerX + SPRING_RIGHT > x && x + SPRING_LEFT > playerX &&
            y - SPRING_CONTACT == playerY && !launched) {
          ++sprite;
          playerX += SPRING_PUSH;
          playerY -= SPRING_KICK;
          savedPower = jumpPower;
          jumpPower = TEMP_SPRING_JUMP;
          launched = 1;
          y -= SPRING_OFFSET;
        }
        queueSprite(0, x, y + SPRING_OFFSET, sprite, 0);
        record += RECORD_WORDS(spring);
        break;

      /* An idle enemy outside the activation radius draws a single sleeping
         pose without advancing its patrol. */
      case OBJ_SLEEPING_PATROL:
        enemy = PATROL_BODY;
        if (enemy->state == WAITING &&
            __abs__(playerX - enemy->x) > WAKE_DISTANCE) goto drawSleepingEnemy;
        moveEnemy(sleeperSpec, PATROL_BODY, 0);
        if (enemy->state == WAITING) {
drawSleepingEnemy:
          queueSprite(0, enemy->x, enemy->y, SLEEP_FRAME, 0);
        }
        record += PATROL_WORDS;
        break;

      case OBJ_FINAL_PATROL:
        moveEnemy(finalPatrolSpec, PATROL_BODY, 0);
        record += PATROL_WORDS;
        break;
    }
  }
}
