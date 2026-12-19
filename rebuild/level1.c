#include "stage.h"

enum {
  LONG_WORDS = 2, BOARD_STEP = 2
};
enum stageRoom {
  FIRST_DROP = 5, MOUNT_START = 9, MOUNT_RIDE = 10, MOUNT_CROSSING = 11,
  MOUNT_END = 12, SECOND_DROP = 14
};
enum {
  SPAWN_X = 100, SPAWN_Y = 66, CAVE_SPRING_X = 20, CAVE_SPRING_Y = 139, CAVE_BOOST = 4,
  SPRING_X = 6, SPRING_RAISED = 148, SPRING_REST = 164, MOUNT_STEP = 3, LANDING_X = 60,
  LANDING_Y = 80, LANDING_STEP = 5, DROP_X = 105, DROP_Y = 155, CAVE_ARRIVAL = 10,
  EXIT_X = 260, CAVE_EXIT_Y = 30, FIRST_RETURN_Y = 70, FIRST_RETURN_X = 100,
  SECOND_RETURN_Y = 100, SECOND_RETURN_X = 80
};
enum {
  SPRING_LIFT = 20
};

#include "levels.h"
extern word nextLife[LONG_WORDS];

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
  nextLife[1] = deathPhase = ghostPhase = attackFrames =
      strongClub = rideOrEntryTimer = ridingPair = 0;
  nextLife[0] = 1;
  remaining = INITIAL_TIME;
  foodCount = clockFrames = 0;
  health = MAX_HEALTH;
}

/* Rooms below 100 use the main tile and object lists. Cave IDs start at 100.
   Rebuild the static page once per room, then restore and redraw moving
   objects each frame. */
void level1(void)
{
  register word effectSlot, count;
  byte backPageIndex, roomVisible, wipeDirection;
  struct page *screen;

  roomVisible = 0;
  wipeDirection = WIPE_NONE;
  levelDataNumber = RESOURCE_ONE;
  showLevelNumber(STAGE_ONE);
  collision = malloc(PLANE_BYTES);
  loadImage(backgroundName1, &page3, 0);
  spriteBase = charsetIndex;
  elementBase = spriteBase + loadSprites(spriteBase, spriteFile1, 0);
  initSpriteTables();
  count = loadSprites(elementBase, tileFile1, 0);
  caveBase = elementBase + count;
  nextSprite = caveBase + loadSprites(caveBase, caveFile1, 0);
  cacheMirror(MIRROR_FIRST);
  cacheMirror(MIRROR_SECOND);
  cacheMirror(MIRROR_THIRD);
  cacheMirror(MIRROR_FOURTH);
  spriteCountHook(nextSprite + LAST_MIRROR);
  loadTerrain(terrainFile1);
  resetStage();
  initRoomObjects(objects1);
  initRoomObjects(caveObjects);
  initRoomObjects(extraObjects);
  playSong(0, SONG_STAGE_ONE);
  while (lives >= 0 && roomNumber != STAGE_COMPLETE) {
    setClipBottom(LAST_Y);
    if (roomNumber < FIRST_CAVE) {
      if (roomNumber != MOUNT_CROSSING) {
        drawTerrain(lastTileIndex1, tiles1, roomNumber);
      } else {
        drawTerrain(lastTileIndex1, tiles1, MOUNT_RIDE);
      }
    } else {
      drawCave(roomNumber - FIRST_CAVE);
    }
    if (roomNumber < FIRST_CAVE) {
      selectRoom(objects1, roomNumber);
    } else {
      selectRoom(caveObjects, roomNumber - FIRST_CAVE);
    }
    if (roomNumber < FIRST_CAVE) {
      setClipBottom(roomClipBottom1[roomNumber]);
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
      if (roomNumber == FIRST_CAVE || roomNumber == SECOND_CAVE) {
        if (playerX < CAVE_SPRING_X && playerY == CAVE_SPRING_Y) {
          playerY -= SPRING_LIFT;
          if ((jumpPower = jumpPower * CAVE_BOOST) > JUMP_MASK) {
            jumpPower = JUMP_MASK;
          }
          launched = 1;
          queueSprite(0, SPRING_X, SPRING_RAISED, SPRING_FRAME, 0);
        } else {
          queueSprite(0, SPRING_X, SPRING_REST, SPRING_FRAME, 0);
        }
      }
      if (roomNumber == MOUNT_START && rideOrEntryTimer) {
        playerX += MOUNT_STEP;
        playerY -= MOUNT_STEP;
      }
      if (roomNumber == MOUNT_END && rideOrEntryTimer) {
        if (playerX < LANDING_X) {
          playerY = LANDING_Y;
          playerX += LANDING_STEP;
        } else {
          savedX = playerX;
          savedY = playerY;
          rideOrEntryTimer = 0;
          shieldTicks = RETURN_SHIELD;
        }
      }
      moveLeft = moveRight = moveDown = moveUp = 0;
      readControls();
      moveUp = inputUp;
      moveDown = inputDown;
      moveLeft = inputLeft;
      moveRight = inputRight;
      handleInput();
      if (roomNumber == MOUNT_RIDE || (roomNumber == MOUNT_CROSSING && rideOrEntryTimer)) {
        steerMount();
      }
      if (!wipeDirection) {
        updatePlayer();
      }
      if (!changeRoom) {
        checkPlayer();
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
        } else {
          wipeRight();
        }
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
      if (roomNumber == FIRST_DROP && playerX < DROP_X && playerY > DROP_Y) {
        playerY = CAVE_ARRIVAL;
        changeRoom = 1;
        roomNumber = FIRST_CAVE;
        deathPhase = 0;
        if (vga) {
          saveColors();
        }
        roomVisible = 0;
      }
      if (roomNumber == SECOND_DROP && playerX < DROP_X && playerY > DROP_Y) {
        playerY = CAVE_ARRIVAL;
        changeRoom = 1;
        roomNumber = SECOND_CAVE;
        deathPhase = 0;
        if (vga) {
          saveColors();
        }
        roomVisible = 0;
      }
      if (roomNumber < FIRST_CAVE) {
        if (playerX < ROOM_LEFT && !rideOrEntryTimer && roomNumber) {
          --roomNumber;
          playerX = ENTER_FROM_RIGHT;
          changeRoom = 1;
          scrollPage(1);
          wipeDirection = WIPE_BACK;
        }
        if (roomNumber == MOUNT_START && playerX > EXIT_X && !rideOrEntryTimer) {
          playerX += BOARD_STEP;
          rideOrEntryTimer = 1;
        }
        if (roomNumber == MOUNT_START && playerX >= PLAYER_RIGHT && rideOrEntryTimer) {
          ++roomNumber;
          playerX = ROOM_LEFT;
          changeRoom = 1;
          wipeDirection = WIPE_FORWARD;
        }
        if (playerX > ROOM_RIGHT && roomNumber != MOUNT_START && roomNumber != LAST_ROOM) {
          ++roomNumber;
          playerX = ROOM_LEFT;
          changeRoom = 1;
          scrollPage(0);
          wipeDirection = WIPE_FORWARD;
        }
        if (playerX > EXIT_X && roomNumber == LAST_ROOM && foodCount > LAST_SHORT_FOOD) {
          ++roomNumber;
          playerX = ROOM_LEFT;
          changeRoom = 1;
        }
      }
      if (roomNumber == FIRST_CAVE && !changeRoom && playerY < CAVE_EXIT_Y && launched) {
        roomNumber = FIRST_DROP;
        changeRoom = 1;
        playerY = FIRST_RETURN_Y;
        playerX = FIRST_RETURN_X;
        launched = playerFacesLeft = 0;
        if (jumpPower < JUMP_MASK) {
          jumpPower /= CAVE_BOOST;
        } else {
          jumpPower = HIGH_JUMP;
        }
        if (vga) {
          restoreColors();
        }
        roomVisible = 0;
      }
      if (roomNumber == SECOND_CAVE && !changeRoom && playerY < CAVE_EXIT_Y && launched) {
        roomNumber = SECOND_DROP;
        changeRoom = 1;
        playerY = SECOND_RETURN_Y;
        playerX = SECOND_RETURN_X;
        launched = playerFacesLeft = 0;
        jumpPower /= CAVE_BOOST;
        if (vga) {
          restoreColors();
        }
        roomVisible = 0;
      }
      if ((bonusEntry & ENTRY_MASK) == ENTRY_DONE)
        changeRoom = 1;
    }
    finishRoom(backPageIndex);
    if (bonusEntry & ENTRY_MASK) {
      bonusEntry >>= ENTRY_BITS;
      enterBonusRoom(RESOURCE_ONE, bonusEntry);
      roomVisible = 0;
    }
  }
  free(collision);
  setClipBottom(LAST_Y);
  if (roomNumber == STAGE_COMPLETE) {
    tallyStageBonus(STAGE_BONUS, STAGE_ONE);
  }
}
