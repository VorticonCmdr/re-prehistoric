/* Shared state in DGROUP. All pointers use the large memory model. */
typedef unsigned char byte;
typedef unsigned word;
#include "page.h"

struct effect {
  word active;
  int x, y;
  word frame;
};

/* Page 2 is the clean room background. Pages 0 and 1 alternate during
   play. Terrain is a separate 320 by 200 one-bit collision map. */
extern struct page page0, page1, page2, page3, page4;
extern byte *collision;
extern byte planar, vga, tandy;
extern word spriteBase, elementBase, caveBase, nextSprite, charsetIndex;
extern struct effect effects[];
extern word roomClipBottom1[], roomClipBottom3[], roomClipBottom5[], roomClipBottom7[];
extern word lastTileIndex1[], lastTileIndex3[], lastTileIndex5[], lastTileIndex7[];
extern int tiles1[], tiles3[], tiles5[], tiles7[];
extern word objects1[], objects3[], objects5[], objects7[], caveObjects[], extraObjects[];

/* Resource suffixes follow the files. Stages three and five swap sets. */
extern char backgroundName1[], spriteFile1[], tileFile1[], caveFile1[];
extern char terrainFile1[], spriteFile3[], tileFile3[];
extern char alternateTileFile3[], caveFile3[], terrainFile3[];
extern char backgroundName3[], shaftReloadName[], backgroundName5[];
extern char spriteFile5[], tileFile5[], caveFile5[], terrainFile5[];
extern char firstArenaName[], spriteFile2[], tileFile2[];
extern char secondArenaName[], spriteFile4[], thirdArenaName[];
extern char spriteFile6[], backgroundName7[], spriteFile7[], tileFile7[];
extern char terrainFile7[];

/* Each frame copies the interrupt-driven inputs into movement flags.
   The player update may then suppress movement during an attack. */
extern byte inputUp, inputDown, inputLeft, inputRight;
extern word moveUp, moveDown, moveLeft, moveRight;
extern int playerX, playerY, savedX, savedY, lives;
extern word jumpPower, launched, climbing, onPlatform, walkPhase, playerFacesLeft;
extern word strongClub, attackFrames, projectileDirection, clearEnemies;
extern word health, deathPhase, ghostPhase, blinkTime, shieldTicks, shieldPhase;
extern word rideOrEntryTimer, ridingPair, mountExitX;
extern int mountExitY;
extern word clockFrames, remaining, foodCount, bonusEntry;
extern word roomNumber, changeRoom, roomCleared, levelDataNumber;
extern byte shaftBlink;

/* These three words are cleared at stage start or respawn. No reads
   in this release establish what else they once represented. */
extern word respawnResetFirst, respawnResetSecond, stageResetWord;

/* The arena RGB bytes alias entry 5 of the three saved palette arrays.
   Boss health bars store the screen X of the current edge. */
extern byte arenaPaletteRed, arenaPaletteGreen, arenaPaletteBlue;
extern word spawnDelay2, bossBar2, damagePhase2, bossBlinkTimer, attackPhase2;
extern int bossX;
extern word bossY4, walkPhase4, turnPhase4, bossBar4, damagePhase4;
extern word springPhase4, bossFacesLeft4, bossBar6;
/* These initial values mirror the stage-four layout. Stage six writes
   them at reset but uses pre-drawn parts for the actual attack. */
extern word bossStartX6, bossStartY6, walkPhase6, damagePhase6;

extern void *malloc(word);
extern word loadSprites(word first, char *name, word flags);
extern int rand(void);
extern void tallyStageBonus();
extern void arenaCollision(void);
extern void arenaMovement(void);
extern void arenaPlayer(void);
extern void checkPlayer(void);
extern void clubEffect(void);
extern void copyPage();
extern void enterBonusRoom();
extern void drawArena(void);
extern void drawCave();
extern void drawEffects(void);
extern void drawShield(void);
extern void drawSprite();
extern void drawTerrain();
extern void drawTime(void);
extern void eraseSprites();
extern void selectImageColors();
extern void finishRoom();
extern void free();
extern void springEffect(void);
extern void handleInput(void);
extern void steerMount(void);
extern void drawScore(void);
extern void drawHealth(void);
extern void drawLives(void);
extern void drawFood(void);
extern void initRoomObjects();
extern void initSpriteTables(void);
extern void loadColors2(void);
extern void loadColors3(void);
extern void loadImage();
extern void loadTerrain();
extern void moveProjectile(void);
extern void paceFrame();
extern void paintRect();
extern void paintSprites();
extern void playSong();
extern void cacheMirror();
extern void presentFrame();
extern void queueSprite();
extern void readControls(void);
extern void invalidateScreen(void);
extern void restoreColors(void);
extern void saveColors(void);
extern void scrollPage();
extern void selectRoom();
extern void setClipBottom();
extern void showLevelNumber();
extern void refreshHud(void);
extern void refreshArena(void);
extern void startRoom(void);
extern void syncFrame(void);
extern void spriteCountHook();
extern void drawReady(void);
extern void updateObjects(void);
extern void updatePlayer(void);
extern void stampSprite();
extern void waitTicks();
extern void wipeDown(void);
extern void wipeLeft(void);
extern void wipeRight(void);
extern void wipeUp(void);
extern void markTerrain(word tile, int x, int y);
