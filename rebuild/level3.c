#include "stage.h"

enum stageRoom {
  MOUNT_START = 9, MOUNT_RIDE = 10, MOUNT_CROSSING = 11, MOUNT_END = 12
};
enum {
  SPAWN_X = 140, SPAWN_Y = 65, MOUNT_STEP = 3, DEPART_MARGIN = 30, DEPART_DX = 5,
  DEPART_DY = 4, BOARD_X = 215, BOARD_Y = 20, MOUNT_SHIELD = 15, EXIT_X = 140,
  EXIT_Y = 3, RETURN_Y = 70
};

#include "levels.h"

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
  deathPhase = ghostPhase = attackFrames = strongClub =
      rideOrEntryTimer = ridingPair = foodCount = 0;
  remaining = INITIAL_TIME;
  clockFrames = 0;
  health = MAX_HEALTH;
}

/* Stage three uses resource set five. A two-piece mount carries the player
   through the middle rooms, then its exit animation continues independently. */
void level3(void)
{
  register word effectSlot;
  byte backPageIndex, roomVisible, wipeDirection;
  struct page *screen;

  roomVisible = 0;
  wipeDirection = WIPE_NONE;
  showLevelNumber(STAGE_THREE);
  collision = malloc(PLANE_BYTES);
  levelDataNumber = RESOURCE_FIVE;
  loadImage(backgroundName5, &page3, 0);
  spriteBase = charsetIndex;
  elementBase = spriteBase + loadSprites(spriteBase, spriteFile5, 0);
  initSpriteTables();
  caveBase = elementBase + loadSprites(elementBase, tileFile5, 0);
  nextSprite = caveBase + loadSprites(caveBase, caveFile5, 0);
  cacheMirror(MIRROR_FIRST);
  cacheMirror(MIRROR_RIDER);
  cacheMirror(MIRROR_SECOND);
  cacheMirror(MIRROR_MOUNT);
  spriteCountHook(nextSprite + LAST_MIRROR);
  loadTerrain(terrainFile5);
  resetStage();
  initRoomObjects(objects3);
  initRoomObjects(caveObjects);
  initRoomObjects(extraObjects);
  playSong(0, SONG_STAGE_THREE);
  while (lives >= 0 && roomNumber != STAGE_COMPLETE) {
    setClipBottom(LAST_Y);
    if (roomNumber < FIRST_CAVE) {
      drawTerrain(lastTileIndex3, tiles3, roomNumber);
    } else {
      drawCave(roomNumber - FIRST_CAVE);
    }
    if (roomNumber < FIRST_CAVE) {
      selectRoom(objects3, roomNumber);
    } else {
      selectRoom(caveObjects, roomNumber - FIRST_CAVE);
    }
    if (roomNumber < FIRST_CAVE) {
      setClipBottom(roomClipBottom3[roomNumber]);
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
      if (roomNumber == MOUNT_START && ridingPair) {
        playerX += MOUNT_STEP;
        ++playerY;
      }
      if (roomNumber == LAST_ROOM && ridingPair) {
        playerX += MOUNT_STEP;
        ++playerY;
        if (playerX > PLAYER_RIGHT) {
          roomNumber = STAGE_COMPLETE;
          changeRoom = 1;
        }
      }
      if (roomNumber == MOUNT_END) {
        if (ridingPair) {
          mountExitX = playerX;
          mountExitY = playerY;
          ridingPair = 0;
        }
        if (mountExitY > -DEPART_MARGIN) {
          mountExitX += DEPART_DX;
          mountExitY -= DEPART_DY;
          queueSprite(0, mountExitX, mountExitY, MOUNT_DEPART, 0);
          queueSprite(0, mountExitX + MOUNT_SPACING, mountExitY, MOUNT_BACK, 0);
        }
      }
      if (roomNumber == MOUNT_RIDE || roomNumber == MOUNT_CROSSING) {
        if (ridingPair && !wipeDirection) {
          steerMount();
        }
      }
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
        if (roomNumber == MOUNT_START && playerX > BOARD_X && playerY < BOARD_Y && !ridingPair) {
          ridingPair = 1;
          shieldTicks = MOUNT_SHIELD;
        }
        if (roomNumber == LAST_ROOM && playerX > EXIT_X && playerY < EXIT_Y && !ridingPair &&
            foodCount > LAST_SHORT_FOOD) {
          ridingPair = 1;
          shieldTicks = RETURN_SHIELD;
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
      if (roomNumber < FIRST_CAVE) {
        if (playerX < ROOM_LEFT && !ridingPair && roomNumber && !changeRoom) {
          --roomNumber;
          playerX = ENTER_FROM_RIGHT;
          changeRoom = 1;
          scrollPage(1);
          wipeDirection = WIPE_BACK;
        }
        if (playerX > ROOM_RIGHT && roomNumber != LAST_ROOM && !changeRoom) {
          ++roomNumber;
          if (roomNumber == MOUNT_END && ridingPair) {
            playerY = RETURN_Y;
          }
          playerX = ROOM_LEFT;
          changeRoom = 1;
          scrollPage(0);
          wipeDirection = WIPE_FORWARD;
        }
      }
      if ((bonusEntry & ENTRY_MASK) == ENTRY_DONE)
        changeRoom = 1;
    }
    finishRoom(backPageIndex);
    if ((bonusEntry & ENTRY_MASK) == 0) continue;
    bonusEntry >>= ENTRY_BITS;
    if (bonusEntry == SPECIAL_DESTINATION) continue;
    enterBonusRoom(RESOURCE_FIVE, bonusEntry);
    roomVisible = 0;
  }
  ridingPair = 0;
  free(collision);
  setClipBottom(LAST_Y);
  if (roomNumber == STAGE_COMPLETE) {
    tallyStageBonus(STAGE_BONUS, STAGE_THREE);
  }
}
