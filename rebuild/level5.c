#include "stage.h"

enum {
  SHAFT_FOOT_Y = 167, SHAFT_LOWER_Y = 128, SHAFT_MIDDLE_Y = 89, SHAFT_UPPER_Y = 50,
  SHAFT_CAP_Y = 23, SHAFT_CUT_X = 90, SHAFT_CUT_WIDTH = 10, SHAFT_CUT_HEIGHT = 52,
  DROP_CLEAR_WIDTH = 140, SHAFT_MARK_X = 165, SHAFT_MARK_Y = 30
};
enum stageRoom {
  SHAFT_DOOR = 9, LOWER_SHAFT = 10, UPPER_SHAFT = 11, SHAFT_EXIT = 12,
  PLATFORM_ROOM = 17
};
enum {
  SHAFT_X = 98, SHAFT_BACKGROUND = 31, SHAFT_OVERLAY = 32, DROP_FRAMES = 44,
  LAST_MOVING_TILE = 15, PLATFORM_STEP = 4, LANDING_DISTANCE = 80, LANDING_FRAMES = 21,
  LANDING_LAST_FRAME = 20, LANDING_FX = 85, LANDING_ALT_FX = 86, LANDING_JITTER = 10,
  LANDING_Y = 185, SPAWN_X = 115, SPAWN_Y = 110, SHAFT_SPRITE = 127, EXIT_LEFT = 10,
  LAST_ROOM_LEFT = 20, FINISH_X = 299, SHAFT_LEFT = 100, SHAFT_TOP_Y = 34,
  SHAFT_RIGHT = 204, SHAFT_BOTTOM = 164, CLIMB_Y = 135, CLIMB_X = 90, EXIT_X = 150,
  EXIT_Y = 50, DOOR_ROOM_RIGHT = 270, DOOR_LEFT = 112, DOOR_RIGHT = 124, DOOR_Y = 76,
  DOOR_X = 119, PLATFORM_Y = 68, SHAFT_ENTRY_Y = 159
};

#include "levels.h"

extern void clearPage(word color, struct page *dest);

/* Stage five uses set three. Translate the tile numbers for the shaft before
   drawing and marking the collision map. */
static void drawShaft(word *lastTile, int *placements, word room)
{
  register word tile, index;
  word tileOffset;
  int x;
  for (index = 0; index < PLANE_BYTES; ++index)
    collision[index] = 0;
  clearPage(0, &page2);
  drawSprite(SHAFT_X, SHAFT_FOOT_Y, caveBase, 0, &page2);
  drawSprite(SHAFT_X, SHAFT_LOWER_Y, caveBase, 0, &page2);
  drawSprite(SHAFT_X, SHAFT_MIDDLE_Y, caveBase, 0, &page2);
  drawSprite(SHAFT_X, SHAFT_UPPER_Y, caveBase, 0, &page2);
  drawSprite(SHAFT_X, SHAFT_CAP_Y, caveBase + 1, 0, &page2);
  if (room != LOWER_SHAFT && room != UPPER_SHAFT) {
    paintRect(0, PLAYFIELD_TOP, LAST_X, PLAYFIELD_EXTENT, 0, &page2);
    drawSprite(0, PLAYFIELD_TOP, elementBase + SHAFT_BACKGROUND, 0, &page2);
    drawSprite(MID_X, PLAYFIELD_TOP, elementBase + SHAFT_BACKGROUND, 0, &page2);
  }
  if (room > UPPER_SHAFT && room != LAST_ROOM)
    paintRect(0, PLAYFIELD_TOP, LAST_X, PLAYFIELD_EXTENT, 0, &page2);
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
    tile = placements[tileOffset + TILE_ID];
    if (tile == SHAFT_SOURCE_TOP) tile = SHAFT_TOP;
    if (tile == SHAFT_SOURCE_MID) tile = SHAFT_MID;
    if (tile == SHAFT_SOURCE_BASE) tile = SHAFT_BASE;
    if (tile == SHAFT_SOURCE_SIDE) tile = SHAFT_SIDE;
    if (tile != SHAFT_MID) {
      drawSprite(x, placements[tileOffset + TILE_Y], elementBase + tile - 1, 0, &page2);
      markTerrain(tile - 1, x, placements[tileOffset + TILE_Y]);
    }
    tileOffset += PLACEMENT_WORDS;
  }
  drawSprite(0, 0, elementBase + SHAFT_OVERLAY, 0, &page2);
  if (room == UPPER_SHAFT)
    paintRect(SHAFT_CUT_X, PLAYFIELD_TOP, SHAFT_CUT_WIDTH, SHAFT_CUT_HEIGHT, 0, &page2);
}

/* Animate the descent against a fresh copy of the background on each frame. */
static void dropPlatform(word *lastTile, int *placements, word room)
{
  register word tile, tileOffset;
  word index, frame, tileIndex;
  int x, offset;
  offset = 0;
  paintRect(0, PLAYFIELD_TOP, DROP_CLEAR_WIDTH, PLAYFIELD_EXTENT, 0, &page2);
  for (frame = 0; frame < DROP_FRAMES; ++frame) {
    copyPage(&page2, &page1, COPY_PLAIN);
    tileOffset = 0;
    if (room)
      for (index = 0; index < room; ++index) {
        tileOffset += lastTile[index];
        ++tileOffset;
      }
    tileOffset *= PLACEMENT_WORDS;
    for (tileIndex = 0; tileIndex <= LAST_MOVING_TILE; ++tileIndex) {
      x = placements[tileOffset];
      x >>= TILE_SHIFT;
      x <<= TILE_SHIFT;
      tile = placements[tileOffset + TILE_ID];
      if (tile == SHAFT_SOURCE_TOP) tile = SHAFT_TOP;
      if (tile == SHAFT_SOURCE_MID) tile = SHAFT_MID;
      if (tile == SHAFT_SOURCE_BASE) tile = SHAFT_BASE;
      if (tile == SHAFT_SOURCE_SIDE) tile = SHAFT_SIDE;
      drawSprite(x, placements[tileOffset + TILE_Y] + offset, elementBase + tile - 1, 0, &page1);
      tileOffset += PLACEMENT_WORDS;
    }
    drawSprite(playerX, playerY + offset, spriteBase, 0, &page1);
    copyPage(&page1, &page0, COPY_PLAIN);
    paceFrame(FRAME_DELAY);
    offset += PLATFORM_STEP;
  }
}

static void landPlatform(word *lastTile, int *placements, word room)
{
  register word tile, tileOffset;
  word index, frame, tileIndex;
  int x, offset;
  offset = -LANDING_DISTANCE;
  drawShaft(lastTile, placements, room);
  drawScore();
  drawLives();
  drawTime();
  drawFood();
  drawHealth();
  room = PLATFORM_ROOM;
  for (frame = 0; frame < LANDING_FRAMES; ++frame) {
    copyPage(&page2, &page1, COPY_PLAIN);
    tileOffset = 0;
    if (room)
      for (index = 0; index < room; ++index) {
        tileOffset += lastTile[index];
        ++tileOffset;
      }
    tileOffset *= PLACEMENT_WORDS;
    for (tileIndex = 0; tileIndex <= LAST_MOVING_TILE; ++tileIndex) {
      x = placements[tileOffset];
      x >>= TILE_SHIFT;
      x <<= TILE_SHIFT;
      tile = placements[tileOffset + TILE_ID];
      if (tile == SHAFT_SOURCE_TOP) tile = SHAFT_TOP;
      if (tile == SHAFT_SOURCE_MID) tile = SHAFT_MID;
      if (tile == SHAFT_SOURCE_BASE) tile = SHAFT_BASE;
      if (tile == SHAFT_SOURCE_SIDE) tile = SHAFT_SIDE;
      drawSprite(x, placements[tileOffset + TILE_Y] + offset, elementBase + tile - 1, 0, &page1);
      if (frame == LANDING_LAST_FRAME)
        markTerrain(tile - 1, x, placements[tileOffset + TILE_Y] + offset);
      tileOffset += PLACEMENT_WORDS;
    }
    if (frame != LANDING_LAST_FRAME) {
      drawSprite(playerX, playerY + offset, spriteBase, 0, &page1);
      drawSprite(49, rand() % LANDING_JITTER + 175, (frame & 1) + spriteBase + LANDING_FX, 0, &page1);
      drawSprite(65, rand() % LANDING_JITTER + 170, (frame & 1) + spriteBase + LANDING_ALT_FX, 0,
          &page1);
      drawSprite(79, 178, (frame & 1) + spriteBase + LANDING_FX, 0, &page1);
    }
    drawSprite(16, LANDING_Y, elementBase, 0, &page1);
    drawSprite(32, LANDING_Y, elementBase + 1, 0, &page1);
    drawSprite(80, LANDING_Y, elementBase + 1, 0, &page1);
    drawSprite(128, LANDING_Y, elementBase + 1, 0, &page1);
    if (frame != LANDING_LAST_FRAME)
      copyPage(&page1, &page0, COPY_PLAIN);
    paceFrame(FRAME_DELAY);
    offset += PLATFORM_STEP;
  }
  copyPage(&page1, &page2, COPY_PLAIN);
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

void level5(void)
{
  register word effectSlot, count;
  byte backPageIndex, roomVisible, wipeDirection;
  struct page *screen;

  roomVisible = 0;
  wipeDirection = WIPE_NONE;
  showLevelNumber(STAGE_FIVE);
  collision = malloc(PLANE_BYTES);
  levelDataNumber = RESOURCE_THREE;
  spriteBase = charsetIndex;
  elementBase = spriteBase + loadSprites(spriteBase, spriteFile3, 0);
  initSpriteTables();
  count = loadSprites(elementBase, tileFile3, 0);
  caveBase = elementBase + count + loadSprites(elementBase + count, alternateTileFile3, 0);
  nextSprite = caveBase + loadSprites(caveBase, caveFile3, 0);
  cacheMirror(MIRROR_FIRST);
  cacheMirror(MIRROR_SECOND);
  cacheMirror(MIRROR_THIRD);
  cacheMirror(MIRROR_FOURTH);
  spriteCountHook(nextSprite + LAST_MIRROR);
  loadTerrain(terrainFile3);
  resetStage();
  initRoomObjects(objects5);
  initRoomObjects(caveObjects);
  initRoomObjects(extraObjects);
  if (vga) {
    loadColors3();
  }
  if (planar || tandy) selectImageColors(backgroundName3);
  playSong(0, SONG_STAGE_FIVE);
  while (lives >= 0 && roomNumber != STAGE_COMPLETE) {
    setClipBottom(LAST_Y);
    if (roomNumber == LAST_ROOM) {
      landPlatform(lastTileIndex5, tiles5, LAST_ROOM);
    }
    if (roomNumber < FIRST_CAVE) {
      if (roomNumber != LAST_ROOM)
        drawShaft(lastTileIndex5, tiles5, roomNumber);
    } else {
      drawCave(roomNumber - FIRST_CAVE);
    }
    if (roomNumber < FIRST_CAVE) {
      selectRoom(objects5, roomNumber);
    } else {
      selectRoom(caveObjects, roomNumber - FIRST_CAVE);
    }
    if (roomNumber < FIRST_CAVE) {
      setClipBottom(roomClipBottom5[roomNumber]);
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
        if (roomNumber == PLATFORM_ROOM && foodCount < EXIT_FOOD) {
          queueSprite(0, GATE_X, GATE_Y, GATE_LEFT, 0);
          queueSprite(0, GATE_END_X, GATE_Y, GATE_RIGHT, 0);
        }
        if (roomNumber == LOWER_SHAFT) {
          if ((shaftBlink & 1) != 0) {
            queueSprite(0, SHAFT_MARK_X, SHAFT_MARK_Y, SHAFT_SPRITE, 0);
          }
          shaftBlink ^= 1;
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
        if (roomNumber == SHAFT_EXIT && !changeRoom && playerX < EXIT_LEFT) {
          playerX = EXIT_LEFT;
        }
        if (roomNumber == LAST_ROOM && playerX < LAST_ROOM_LEFT) {
          playerX = LAST_ROOM_LEFT;
        }
        if (roomNumber == LAST_ROOM && !changeRoom && playerX > FINISH_X) {
          changeRoom = 1;
          ++roomNumber;
        }
        if (roomNumber == UPPER_SHAFT && !changeRoom) {
          if (playerX < SHAFT_LEFT && playerY > SHAFT_TOP_Y) {
            playerX = SHAFT_LEFT;
          } else {
            if (playerX > SHAFT_RIGHT) {
              playerX = SHAFT_RIGHT;
            }
          }
          if (playerY > SHAFT_BOTTOM) {
            --roomNumber;
            playerY = -1;
            changeRoom = 1;
            wipeDirection = WIPE_UP;
          }
          if (!changeRoom && playerY < CLIMB_Y && playerX < CLIMB_X) {
            ++roomNumber;
            playerX = EXIT_X;
            playerY = EXIT_Y;
            changeRoom = 1;
            if (vga) {
              loadColors3();
            }
            if (planar || tandy) selectImageColors(shaftReloadName);
            roomVisible = 0;
          }
        }
        if (roomNumber == LOWER_SHAFT && !changeRoom) {
          if (playerX < SHAFT_LEFT) {
            playerX = SHAFT_LEFT;
          }
          if (playerX > SHAFT_RIGHT) {
            playerX = SHAFT_RIGHT;
          }
          if (playerY < -1 && moveUp) {
            ++roomNumber;
            changeRoom = 1;
            playerY = SHAFT_BOTTOM;
            wipeDirection = WIPE_DOWN;
          }
        }
        if (roomNumber == SHAFT_DOOR && !changeRoom && !bonusEntry) {
          if (playerX > DOOR_ROOM_RIGHT) {
            playerX = DOOR_ROOM_RIGHT;
          }
          if (playerX > DOOR_LEFT && playerX < DOOR_RIGHT && playerY == DOOR_Y && moveDown) {
            playerX = DOOR_X;
            bonusEntry = SPECIAL_ENTRY;
          }
        }
        if (playerX < ROOM_LEFT && !rideOrEntryTimer && roomNumber && !changeRoom) {
          --roomNumber;
          playerX = ENTER_FROM_RIGHT;
          changeRoom = 1;
          wipeDirection = WIPE_BACK;
        }
        if (playerX > ROOM_RIGHT && roomNumber != LAST_ROOM && !changeRoom) {
          ++roomNumber;
          playerX = ROOM_LEFT;
          changeRoom = 1;
          wipeDirection = WIPE_FORWARD;
        }
        if (roomNumber == PLATFORM_ROOM && foodCount > LAST_SHORT_FOOD && !changeRoom &&
            playerY == PLATFORM_Y && roomCleared) {
          ++roomNumber;
          changeRoom = 1;
          finishRoom(backPageIndex);
          dropPlatform(lastTileIndex5, tiles5, PLATFORM_ROOM);
        }
      }
      if ((bonusEntry & ENTRY_MASK) == ENTRY_DONE)
        changeRoom = 1;
    }
    finishRoom(backPageIndex);
    if ((bonusEntry & ENTRY_MASK) == 0) continue;
    bonusEntry >>= ENTRY_BITS;
    if (bonusEntry != SPECIAL_DESTINATION) {
      enterBonusRoom(RESOURCE_THREE, bonusEntry);
    } else {
      changeRoom = 1;
      roomNumber = LOWER_SHAFT;
      playerX = SHAFT_LEFT;
      playerY = SHAFT_ENTRY_Y;
      if (vga) {
        loadColors2();
      }
    }
    roomVisible = 0;
  }
  free(collision);
  setClipBottom(LAST_Y);
  if (roomNumber == STAGE_COMPLETE) {
    tallyStageBonus(STAGE_BONUS, STAGE_FIVE);
  }
}
