/* Room transitions and the packed destination used during door entry. */
enum {
  LAST_ROOM = 18, STAGE_COMPLETE = 19, FIRST_CAVE = 100, SECOND_CAVE = 101,
  ENTRY_MASK = 3, ENTRY_BITS = 2, ENTRY_DONE = 3, SPECIAL_DESTINATION = 1000,
  SPECIAL_ENTRY = (SPECIAL_DESTINATION << ENTRY_BITS) | 1, EXIT_FOOD = 45,
  LAST_SHORT_FOOD = EXIT_FOOD - 1, ROOM_LEFT = 6, ROOM_RIGHT = 295,
  ENTER_FROM_RIGHT = 285, PLAYER_RIGHT = 300, FALL_LIMIT = 180, CAVE_BOTTOM = 168
};

/* Clock and player state. The high bit requests restoration after a temporary jump. */
enum {
  INITIAL_TIME = 99, CLOCK_LIMIT = 60, MAX_HEALTH = 10, NORMAL_JUMP = 20,
  HIGH_JUMP = 34, JUMP_MASK = 127, RESTORE_JUMP = 128, START_SHIELD = 40,
  RETURN_SHIELD = 39, READY_TICKS = 17, EFFECT_SLOTS = 10, FRAME_DELAY = 4,
  STAGE_BONUS = 500, ATTACK_TICKS = 2, HIT_FRAME = 1, PLAYER_FEET = 29
};
enum {
  MOUNT_FRONT = 117, MOUNT_DEPART = 118, MOUNT_BACK = 125, MOUNT_SPACING = 21,
  GATE_LEFT = 83, GATE_RIGHT = 92, SPRING_FRAME = 147
};
enum stageResources {
  RESOURCE_ONE = 1, RESOURCE_THREE = 3, RESOURCE_FIVE = 5, RESOURCE_SEVEN = 7
};
enum wipeMode {
  WIPE_NONE = 0, WIPE_FORWARD = 1, WIPE_BACK = 2, WIPE_UP = 3, WIPE_DOWN = 4
};

/* Arena movement and normal play share the walk, fall and attack tables. */
enum {
  DEATH_X_OFFSET = 5, SHIELD_OFFSET_X = 5, SHIELD_OFFSET_Y = 11, JUMP_RISE = 2
};

enum {
  FALL_LIMIT_PER_FRAME = 10, AIR_STEP = 5, LAST_WALK_PHASE = 5, JUMP_DRIFT = 2,
  JUMP_SOUND_TICK = 2, JUMP_SLOW_ZONE = 8, JUMP_FAST_ZONE = 6, JUMP_SUBSTEPS = 4,
  DEATH_FRAMES = 9, GHOST_STEP = 4, SHIELD_LIMIT = 100, SHIELD_BLINK_TICKS = 15,
  SHIELD_PRIORITY = 13, AIR_SWING_OFFSET = 2, SWING_HEIGHT = 30,
  SWING_TABLE_WORDS = 12, SWING_STRIDE = 3, SWING_FRAME = 2, DIGIT_CAPACITY = 20
};

enum {
  LIGHT_DAMAGE = 1, CONTACT_DAMAGE = 2, LETHAL_DAMAGE = 10, CLIMB_STEP = 4
};

/* Four club poses, each with a signed X offset, Y offset and sprite ID.
   The player and arena routines read identical normal poses. */
#define CLUB_POSES {14, -15, 14, 20, 3, 7, 14, -15, 14, 20, 9, 7}
#define STRONG_CLUB_POSES {14, -15, 139, 20, 3, 137, 14, -15, 139, 20, 9, 137}

/* Each invalidation stores five bytes. Sprite IDs become zero-based in the queue. */
enum dirtyField { PAGE_MASK, LEFT_BYTE, TOP_ROW, ROW_BYTES, ROW_COUNT, RECT_SIZE };
enum { DIRTY_TABLE_BYTES = 400, LIFT_SPRITE = 1000 };
