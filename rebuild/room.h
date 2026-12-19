/* Room streams consist of 16-bit words. Each record starts with a tag.
   A zero ends one room and 255 ends the stream. The record lengths differ,
   so walk in words and interpret only the current record through this union. */
enum objectType {
  OBJ_END_ROOM = 0,
  OBJ_LADDER = 1,
  OBJ_CONTACT_HAZARD = 2,
  OBJ_BREAKABLE_FOOD = 3,
  OBJ_BREAKABLE_HAZARD = 4,
  OBJ_PRIZE_BOX = 5,
  OBJ_HIDDEN_FOOD = 6,
  OBJ_FOOD = 7,
  OBJ_TRAVEL_SPRITES = 8,
  OBJ_VERTICAL_HAZARD = 9,
  OBJ_STAGE_ONE_PATROL = 10,
  OBJ_SHOOTING_PATROL = 11,
  OBJ_STAGE_ONE_HEAVY = 12,
  OBJ_STAGE_ONE_WIDE = 13,
  OBJ_LEFT_SHOOTER = 14,
  OBJ_FLYER = 15,
  OBJ_LIFT = 16,
  OBJ_DECORATION = 17,
  OBJ_BONUS_DOOR = 18,
  OBJ_ANIMATED_HAZARD = 19,
  OBJ_POWER_ITEM = 20,
  OBJ_RIGHT_EXIT = 21,
  OBJ_CEILING_TRAP = 22,
  OBJ_WANDERER = 23,
  OBJ_FLOOR_SPIKES = 24,
  OBJ_OFFSET_LADDER = 25,
  OBJ_ALTERNATING_PATROL = 26,
  OBJ_CONTACT_PATROL = 27,
  OBJ_LARGE_FOOD = 28,
  OBJ_EXTENDING_TRAP = 29,
  OBJ_AIMED_TRAP = 30,
  OBJ_DIAGONAL_HAZARD = 31,
  OBJ_SLOW_SHOOTER = 32,
  OBJ_STAGE_THREE_PATROL = 33,
  OBJ_STAGE_THREE_HEAVY = 34,
  OBJ_PAIRED_ANIMATION = 35,
  OBJ_RANDOM_HAZARD = 36,
  OBJ_SPRING = 37,
  OBJ_SLEEPING_PATROL = 38,
  OBJ_FINAL_PATROL = 39,
  OBJ_END_LEVEL = 255
};

enum enemyState {
  WAITING = 0, APPEARING = 1, PATROLLING = 3,
  KNOCKED_BACK = 4, COLLECTIBLE = 5, REMOVED = 6
};

/* The first four words are spawn defaults. The game copies them into the
   next four on reset and updates the rest in place as the player returns. */
struct enemy {
  int initial, initialLives, startX, startY;
  int state, respawns, x, y, facing, frame, hitsOrTime, timer;
};

union roomRecord {
  int tag;
  struct { int tag; struct enemy body; } patrol;
  struct { int tag, x, bottom, top; } ladder;
  struct { int tag, x, y; } contactHazard;
  struct { int tag, x, y, hits; } breakableFood;
  struct { int tag, x, y, hits; } breakableHazard;
  struct { int tag, x, y, initialTimer, timer, prize; } prizeBox;
  struct { int tag, x, y, kind, state; } hiddenFood;
  struct { int tag, x, y, kind, active; } food;
  struct { int tag, x, y, sprite, otherX, otherY, otherSprite; } travelSprites;
  struct { int tag, x, y, speed, falling; } verticalHazard;
  struct { int tag, phase, x, y, firing, shotX, shotY; } leftShooter;
  struct { int tag, state, x, frame, lane, heights[4]; } flyer;
  struct { int tag, x, startY, y, top, bottom, descending, speed; } lift;
  struct { int tag, x, y, sprite; } decoration;
  struct { int tag, x, y, destination; } bonusDoor;
  struct { int tag, x, frame, y; } animatedHazard;
  struct { int tag, x, y, kind, active; } powerItem;
  struct { int tag, destination, arrivalX, arrivalY; } rightExit;
  struct { int tag, x, phase, y; } ceilingTrap;
  struct { int tag, startX, startY, flags, x, y; } wanderer;
  struct { int tag, x, y, frame, timer; } floorSpikes;
  struct { int tag, x, bottom, top; } offsetLadder;
  struct { int tag, x, y, hits; } largeFood;
  struct { int tag, x, y, phase; } extendingTrap;
  struct { int tag, direction, x, y, shotX, shotY; } aimedTrap;
  struct { int tag, x, y, speed, falling, right; } diagonalHazard;
  struct { int tag, phase, x, y, firing, shotX, shotY; } slowShooter;
  struct {
    int tag, right, left, firstX, secondX;
    int firstFrame, secondFrame, firstTick, secondTick;
  } pairedAnimation;
  struct { int tag, x, y, speed, falling, right, left; } randomHazard;
  struct { int tag, x, y; } spring;
};

/* Index from the record base so the addition precedes word scaling. */
#define FIRST_FLIGHT_HEIGHT 5

/* Record strides include the tag. Several tags share each layout length.
   Compute them in words, since room pointers advance by int elements. */
#define RECORD_WORDS(member) (sizeof(((union roomRecord *)0)->member) / sizeof(int))
enum recordStride {
  POSITION_WORDS = RECORD_WORDS(contactHazard),
  LADDER_WORDS = RECORD_WORDS(ladder),
  FOOD_WORDS = RECORD_WORDS(food),
  PRIZE_WORDS = RECORD_WORDS(prizeBox),
  SHOOTER_WORDS = RECORD_WORDS(leftShooter),
  LIFT_WORDS = RECORD_WORDS(lift),
  FLYER_WORDS = RECORD_WORDS(flyer),
  PATROL_WORDS = RECORD_WORDS(patrol),
  DIAGONAL_DRAW_WORDS = 5
};

enum powerKind {
  POWER_JUMP, POWER_CLEAR, POWER_TIME, POWER_LIFE, POWER_SHIELD, POWER_CLUB,
  POWER_COUNT
};

enum {
  HAZARD_START_Y = 220, HAZARD_SPEED_RANGE = 5, HAZARD_BASE_SPEED = 16,
  HAZARD_END_SPEED = 20, DIAGONAL_RANGE = 210, FOOD_HITS = 2,
  FOOD_HIDDEN = 2, FOOD_REVEALED = 1, PAIR_FIRST_START = 56, PAIR_SECOND_START = 77
};
