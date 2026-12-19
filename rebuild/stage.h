#include "display.h"
#include "play.h"
#include "sound.h"

enum stageNumber {
  STAGE_ONE = 1, STAGE_TWO = 2, STAGE_THREE = 3, STAGE_FOUR = 4, STAGE_FIVE = 5,
  STAGE_SIX = 6, STAGE_SEVEN = 7
};

/* Terrain records store X, Y, and a one-based tile number. */
enum {
  PLACEMENT_WORDS = 3, TILE_SHIFT = 4, TILE_Y = 1, TILE_ID = 2, PLAYFIELD_TOP = 9,
  PLAYFIELD_EXTENT = 190, SHAFT_SOURCE_TOP = 30, SHAFT_SOURCE_MID = 29,
  SHAFT_SOURCE_BASE = 20, SHAFT_SOURCE_SIDE = 5, SHAFT_TOP = 31, SHAFT_MID = 30,
  SHAFT_BASE = 32, SHAFT_SIDE = 29
};

/* The mirror cache takes shape indices relative to the stage sprite set. */
enum {
  MIRROR_FIRST = 48, MIRROR_SECOND = 49, MIRROR_THIRD = 50, MIRROR_FOURTH = 51,
  MIRROR_RIDER = 53, MIRROR_MOUNT = 54, MIRROR_FINAL = 55, LAST_MIRROR = 3,
  GATE_X = 110, GATE_Y = 100, GATE_END_X = 173
};
