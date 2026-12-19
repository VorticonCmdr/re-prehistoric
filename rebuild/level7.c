#include "stage.h"
enum {
  PASSAGE_ARRIVAL_X = 10, PASSAGE_ARRIVAL_Y = 131
};
enum stageRoom {
  FIRST_DROP = 5, SECOND_DROP = 6, LANDING = 7, PASSAGE_ENTRANCE = 9,
  PASSAGE_START = 10, PASSAGE_EXIT = 13
};
enum {
  BACKGROUND_WIDTH = 64, LOWER_TILE = 29, UPPER_TILE = 31, LOWER_Y = 79, UPPER_Y = 40,
  BACKGROUND_HEIGHT = 63, BACKGROUND_TILE = 19, SPAWN_X = 95, SPAWN_Y = 10,
  LAST_ROOM_RIGHT = 306, DOOR_LEFT = 235, DOOR_RIGHT = 245, DOOR_Y = 127,
  DOOR_X = 240, LANDING_LEFT = 15, DROP_RIGHT = 265, DROP_Y = 160, DROP_MARGIN = 10,
  DROP_LEFT = 30, PASSAGE_LEFT = 7, PASSAGE_STEP = 16, EXIT_X = 48, EXIT_Y = 130
};

#include "levels.h"
/* Lay down the repeated backdrop before placing room tiles. */
static void drawFinalRoom(word *lastTile, int *placements, word room)
{
  register word index, tileOffset;
  int x;
  copyPage(&page3, &page2, COPY_PLAIN);
  for (index = 0; index < PLANE_BYTES; ++index)
    collision[index] = 0;

  if (room > PASSAGE_ENTRANCE && room < PASSAGE_EXIT) {
    for (index = 0; index <= SCREEN_WIDTH; index += BACKGROUND_WIDTH) {
      drawSprite(index, LOWER_Y, elementBase + LOWER_TILE, 0, &page2);
      drawSprite(index, UPPER_Y, elementBase + UPPER_TILE, 0, &page2);
      markTerrain(LOWER_TILE, index, LOWER_Y);
      markTerrain(UPPER_TILE, index, UPPER_Y);
    }
  } else {
    for (index = PLAYFIELD_TOP; index <= SCREEN_ROWS; index += BACKGROUND_HEIGHT)
      for (tileOffset = 0; tileOffset <= SCREEN_WIDTH; tileOffset += BACKGROUND_WIDTH)
        drawSprite(tileOffset, index, elementBase + BACKGROUND_TILE, 0, &page2);
  }

  tileOffset = 0;
  if (room)
    for (index = 0; index < room; ++index) {
      tileOffset += lastTile[index];
      ++tileOffset;
    }
  tileOffset *= PLACEMENT_WORDS;
  for (index = 0; index <= lastTile[room]; ++index) {
    x = placements[tileOffset];
    x >>= TILE_SHIFT;
    x <<= TILE_SHIFT;
    drawSprite(x, placements[tileOffset + TILE_Y],
        placements[tileOffset + TILE_ID] + elementBase - 1, 0, &page2);
    markTerrain(placements[tileOffset + TILE_ID] - 1, x, placements[tileOffset + TILE_Y]);
    tileOffset += PLACEMENT_WORDS;
  }
}

static void resetStage(void)
{
  blinkTime = READY_TICKS;
  changeRoom = 0;
  shieldPhase = roomNumber = stageResetWord = 0;
  shieldTicks = START_SHIELD;
  playerX = SPAWN_X;
  playerY = SPAWN_Y;
  launched = respawnResetSecond = respawnResetFirst = walkPhase = climbing = playerFacesLeft = 0;
  jumpPower = NORMAL_JUMP;
  deathPhase = ghostPhase = attackFrames = strongClub = rideOrEntryTimer = ridingPair = 0;
  remaining = INITIAL_TIME;
  foodCount = clockFrames = 0;
  health = MAX_HEALTH;
}
/* The last exit checks both food and remaining enemies. */
void level7(void)
{
  register word effectSlot;
  byte backPageIndex, roomVisible, wipeDirection;
  struct page *screen;

  roomVisible = 0;
  wipeDirection = WIPE_NONE;
  showLevelNumber(STAGE_SEVEN);
  collision = malloc(PLANE_BYTES);
  levelDataNumber = RESOURCE_SEVEN;
  loadImage(backgroundName7, &page3, 0);
  spriteBase = charsetIndex;
  elementBase = spriteBase + loadSprites(spriteBase, spriteFile7, 0);
  initSpriteTables();
  nextSprite = caveBase = elementBase + loadSprites(elementBase, tileFile7, 0);
  cacheMirror(MIRROR_FIRST);
  cacheMirror(MIRROR_SECOND);
  cacheMirror(MIRROR_THIRD);
  cacheMirror(MIRROR_FINAL);
  spriteCountHook(nextSprite + LAST_MIRROR);
  loadTerrain(terrainFile7);
  resetStage();
  initRoomObjects(objects7);
  initRoomObjects(caveObjects);
  initRoomObjects(extraObjects);
  playSong(0, SONG_STAGE_SEVEN);
  while (lives >= 0 && roomNumber != STAGE_COMPLETE) {
    setClipBottom(LAST_Y);
    if (roomNumber < FIRST_CAVE) {
      drawFinalRoom(lastTileIndex7, tiles7, roomNumber);
    } else {
      drawCave(roomNumber - FIRST_CAVE);
    }
    if (roomNumber < FIRST_CAVE) {
      selectRoom(objects7, roomNumber);
    } else {
      selectRoom(caveObjects, roomNumber - FIRST_CAVE);
    }
    if (roomNumber < FIRST_CAVE) {
      setClipBottom(roomClipBottom7[roomNumber]);
    } else {
      setClipBottom(CAVE_BOTTOM);
    }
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
    bonusEntry = 0;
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
      if (!wipeDirection) {
        updatePlayer();
      }
      if (!changeRoom) {
        if (!wipeDirection) {
          checkPlayer();
        }
        if (lives >= 0 && !deathPhase && !wipeDirection) {
          drawShield();
        }
        if (roomNumber == LAST_ROOM && foodCount < EXIT_FOOD) {
          queueSprite(0, GATE_X, GATE_Y, GATE_LEFT, 0);
          queueSprite(0, GATE_END_X, GATE_Y, GATE_RIGHT, 0);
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
      if (!roomVisible) {
        copyPage(&page1, &page0, COPY_FADE);
        roomVisible = 1;
      }
      if (wipeDirection && (planar || vga)) {
        if (wipeDirection == WIPE_FORWARD) {
          wipeLeft();
        }
        if (wipeDirection == WIPE_BACK) {
          wipeRight();
        }
        if (wipeDirection == WIPE_UP) {
          wipeUp();
        }
        if (wipeDirection == WIPE_DOWN)
          wipeDown();
      } else {
        presentFrame(screen);
      }

      wipeDirection = WIPE_NONE;
      paceFrame(FRAME_DELAY);
      syncFrame();
      if (deathPhase || climbing) continue;
      if (playerX < 0) {
        playerX = 0;
      }
      if (playerX > PLAYER_RIGHT) {
        playerX = PLAYER_RIGHT;
      }
      if (playerY > FALL_LIMIT && !deathPhase) {
        ghostPhase = deathPhase = 1;
      }
      if (roomNumber < FIRST_CAVE) {
        if (roomNumber == LAST_ROOM && playerX > LAST_ROOM_RIGHT) {
          playerX = LAST_ROOM_RIGHT;
        }
        if (roomNumber == LAST_ROOM && roomCleared && foodCount > LAST_SHORT_FOOD && !bonusEntry &&
            moveDown && playerX > DOOR_LEFT && playerX < DOOR_RIGHT && playerY == DOOR_Y) {
          bonusEntry = SPECIAL_ENTRY;
          playerX = DOOR_X;
        }
        if (roomNumber == PASSAGE_EXIT && playerX < LANDING_LEFT) {
          playerX = LANDING_LEFT;
        }
        if (roomNumber == FIRST_DROP && playerX > DROP_RIGHT) {
          playerX = DROP_RIGHT;
        }
        if (roomNumber == FIRST_DROP && playerY > DROP_Y) {
          ++roomNumber;
          playerY = -DROP_MARGIN;
          changeRoom = 1;
          wipeDirection = WIPE_UP;
        }
        if (roomNumber == SECOND_DROP) {
          if (playerX < DROP_LEFT) {
            playerX = DROP_LEFT;
          }
          if (playerX > DROP_RIGHT) {
            playerX = DROP_RIGHT;
          }
          if (playerY > DROP_Y) {
            playerY = 0;
            ++roomNumber;

            changeRoom = 1;
            wipeDirection = WIPE_UP;
          }
        }
        if (roomNumber == LANDING && playerX < LANDING_LEFT) {
          playerX = LANDING_LEFT;
        }
        if (roomNumber == PASSAGE_ENTRANCE && playerX > DROP_RIGHT) {
          playerX = DROP_RIGHT;
        }
        if (roomNumber == PASSAGE_START && playerX < PASSAGE_LEFT) {
          playerX = PASSAGE_LEFT;
        }
        if (playerX < ROOM_LEFT && !ridingPair && roomNumber && !changeRoom) {
          --roomNumber;
          playerX = ENTER_FROM_RIGHT;
          changeRoom = 1;
          wipeDirection = WIPE_BACK;
        }
        if (playerX > ROOM_RIGHT && roomNumber != LAST_ROOM && !changeRoom) {
          ++roomNumber;
          if (roomNumber == PASSAGE_ENTRANCE) {
            playerY -= PASSAGE_STEP;
          }
          playerX = ROOM_LEFT;
          changeRoom = 1;
          if (roomNumber == PASSAGE_EXIT) {
            playerX = EXIT_X;
            playerY = EXIT_Y;
          } else {
            wipeDirection = WIPE_FORWARD;
          }
        }
      }
      if ((bonusEntry & ENTRY_MASK) == ENTRY_DONE)
        changeRoom = 1;
    }
    finishRoom(backPageIndex);
    if (bonusEntry & ENTRY_MASK) {
      bonusEntry >>= ENTRY_BITS;
      if (bonusEntry != SPECIAL_DESTINATION) {
        /* TC15 lines 40 */
        enterBonusRoom(RESOURCE_SEVEN, bonusEntry);
        roomVisible = 0;
      } else {
        if (roomNumber == PASSAGE_ENTRANCE) {
          ++roomNumber;
          playerX = PASSAGE_ARRIVAL_X;
          playerY = PASSAGE_ARRIVAL_Y;
        }
        if (roomNumber == LAST_ROOM)
          ++roomNumber;
      }
    }
  }
  ridingPair = 0;
  free(collision);
  setClipBottom(LAST_Y);
  if (roomNumber == STAGE_COMPLETE) {
    tallyStageBonus(STAGE_BONUS, STAGE_SEVEN);
  }
}
