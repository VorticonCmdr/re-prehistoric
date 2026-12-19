//! Stage five uses set three. The shaft animation rebuilds the background as the platform descends.
use super::*;
const STAGE_FIVE: i32 = 5;
const SHAFT_FOOT_Y: i32 = 167;
const SHAFT_LOWER_Y: i32 = 128;
const SHAFT_MIDDLE_Y: i32 = 89;
const SHAFT_UPPER_Y: i32 = 50;
const SHAFT_CAP_Y: i32 = 23;
const SHAFT_CUT_X: i32 = 90;
const SHAFT_CUT_WIDTH: i32 = 10;
const SHAFT_CUT_HEIGHT: i32 = 52;
const DROP_CLEAR_WIDTH: i32 = 140;
const SHAFT_MARK_X: i32 = 165;
const SHAFT_MARK_Y: i32 = 30;
const SHAFT_DOOR: i32 = 9;
pub(super) const LOWER_SHAFT: i32 = 10;
pub(super) const UPPER_SHAFT: i32 = 11;
const SHAFT_EXIT: i32 = 12;
pub(super) const PLATFORM_ROOM: i32 = 17;
const SHAFT_X: i32 = 98;
const SHAFT_BACKGROUND: i32 = 31;
const DROP_FRAMES: i32 = 44;
const LAST_MOVING_TILE: i32 = 15;
const PLATFORM_STEP: i32 = 4;
const LANDING_DISTANCE: i32 = 80;
const LANDING_FRAMES: i32 = 21;
const LANDING_LAST_FRAME: i32 = 20;
const LANDING_FX: i32 = 85;
const LANDING_ALT_FX: i32 = 86;
const LANDING_JITTER: i32 = 10;
const LANDING_Y: i32 = 185;
const SPAWN_X: i32 = 115;
const SPAWN_Y: i32 = 110;
const SHAFT_SPRITE: i32 = 127;
const EXIT_LEFT: i32 = 10;
const LAST_ROOM_LEFT: i32 = 20;
const FINISH_X: i32 = 299;
const SHAFT_LEFT: i32 = 100;
const SHAFT_TOP_Y: i32 = 34;
const SHAFT_RIGHT: i32 = 204;
const SHAFT_BOTTOM: i32 = 164;
const CLIMB_Y: i32 = 135;
const CLIMB_X: i32 = 90;
const EXIT_X: i32 = 150;
const EXIT_Y: i32 = 50;
const DOOR_ROOM_RIGHT: i32 = 270;
const DOOR_LEFT: i32 = 112;
const DOOR_RIGHT: i32 = 124;
const DOOR_Y: i32 = 76;
const DOOR_X: i32 = 119;
const PLATFORM_Y: i32 = 68;
const SHAFT_ENTRY_Y: i32 = 159;

impl Game {
    // Stage five uses set three. Translate the tile numbers for the shaft before
    // drawing and marking the collision map.
    fn draw_shaft(&self, last_tile: i32, placements: i32, room: i32) {
        let mut tile: i32;
        let mut index: i32;
        let mut tile_offset: i32;
        let mut x: i32;
        index = 0;
        while index < PLANE_BYTES {
            self.put_byte(self.long(ds::COLLISION) + index, 0);
            index = (index + 1) as u16 as i32;
        }
        self.clear_page(0, ds::PAGE2);
        self.draw_sprite(
            SHAFT_X,
            SHAFT_FOOT_Y,
            self.word(ds::CAVE_BASE),
            0,
            ds::PAGE2,
        );
        self.draw_sprite(
            SHAFT_X,
            SHAFT_LOWER_Y,
            self.word(ds::CAVE_BASE),
            0,
            ds::PAGE2,
        );
        self.draw_sprite(
            SHAFT_X,
            SHAFT_MIDDLE_Y,
            self.word(ds::CAVE_BASE),
            0,
            ds::PAGE2,
        );
        self.draw_sprite(
            SHAFT_X,
            SHAFT_UPPER_Y,
            self.word(ds::CAVE_BASE),
            0,
            ds::PAGE2,
        );
        self.draw_sprite(
            SHAFT_X,
            SHAFT_CAP_Y,
            (self.word(ds::CAVE_BASE) + 1) as u16 as i32,
            0,
            ds::PAGE2,
        );
        if room != LOWER_SHAFT && room != UPPER_SHAFT {
            self.paint_rect(0, PLAYFIELD_TOP, LAST_X, PLAYFIELD_EXTENT, 0, ds::PAGE2);
            self.draw_sprite(
                0,
                PLAYFIELD_TOP,
                (self.word(ds::ELEMENT_BASE) + SHAFT_BACKGROUND) as u16 as i32,
                0,
                ds::PAGE2,
            );
            self.draw_sprite(
                MID_X,
                PLAYFIELD_TOP,
                (self.word(ds::ELEMENT_BASE) + SHAFT_BACKGROUND) as u16 as i32,
                0,
                ds::PAGE2,
            );
        }
        if room > UPPER_SHAFT && room != LAST_ROOM {
            self.paint_rect(0, PLAYFIELD_TOP, LAST_X, PLAYFIELD_EXTENT, 0, ds::PAGE2);
        }
        tile_offset = 0;
        if room != 0 {
            index = 0;
            while index < room {
                tile_offset = (tile_offset + self.word(last_tile + 2 * index)) as u16 as i32;
                tile_offset = (tile_offset + 1) as u16 as i32;
                index = (index + 1) as u16 as i32;
            }
        }
        tile_offset = (tile_offset * PLACEMENT_WORDS) as u16 as i32;
        index = 0;
        while index <= self.word(last_tile + 2 * room) {
            x = self.int(placements + 2 * tile_offset);
            x = (x >> TILE_SHIFT) as i16 as i32;
            x = (x << TILE_SHIFT) as i16 as i32;
            tile = (self.int(placements + 2 * (tile_offset + TILE_ID))) as u16 as i32;
            if tile == SHAFT_SOURCE_TOP {
                tile = SHAFT_TOP;
            }
            if tile == SHAFT_SOURCE_MID {
                tile = SHAFT_MID;
            }
            if tile == SHAFT_SOURCE_BASE {
                tile = SHAFT_BASE;
            }
            if tile == SHAFT_SOURCE_SIDE {
                tile = SHAFT_SIDE;
            }
            if tile != SHAFT_MID {
                self.draw_sprite(
                    x,
                    self.int(placements + 2 * (tile_offset + TILE_Y)),
                    ((self.word(ds::ELEMENT_BASE) + tile) - 1) as u16 as i32,
                    0,
                    ds::PAGE2,
                );
                self.mark_terrain(
                    (tile - 1) as u16 as i32,
                    x,
                    self.int(placements + 2 * (tile_offset + TILE_Y)),
                );
            }
            tile_offset = (tile_offset + PLACEMENT_WORDS) as u16 as i32;
            index = (index + 1) as u16 as i32;
        }
        self.draw_sprite(
            0,
            0,
            (self.word(ds::ELEMENT_BASE) + SHAFT_OVERLAY) as u16 as i32,
            0,
            ds::PAGE2,
        );
        if room == UPPER_SHAFT {
            self.paint_rect(
                SHAFT_CUT_X,
                PLAYFIELD_TOP,
                SHAFT_CUT_WIDTH,
                SHAFT_CUT_HEIGHT,
                0,
                ds::PAGE2,
            );
        }
    }

    // Animate the descent against a fresh copy of the background on each frame.
    async fn drop_platform(&self, last_tile: i32, placements: i32, room: i32) {
        let mut tile: i32;
        let mut tile_offset: i32;
        let mut index: i32;
        let mut frame: i32;
        let mut tile_index: i32;
        let mut x: i32;
        let mut offset: i32;
        offset = 0;
        self.paint_rect(
            0,
            PLAYFIELD_TOP,
            DROP_CLEAR_WIDTH,
            PLAYFIELD_EXTENT,
            0,
            ds::PAGE2,
        );
        frame = 0;
        while frame < DROP_FRAMES {
            self.copy_page(ds::PAGE2, ds::PAGE1, COPY_PLAIN).await;
            tile_offset = 0;
            if room != 0 {
                index = 0;
                while index < room {
                    tile_offset = (tile_offset + self.word(last_tile + 2 * index)) as u16 as i32;
                    tile_offset = (tile_offset + 1) as u16 as i32;
                    index = (index + 1) as u16 as i32;
                }
            }
            tile_offset = (tile_offset * PLACEMENT_WORDS) as u16 as i32;
            tile_index = 0;
            while tile_index <= LAST_MOVING_TILE {
                x = self.int(placements + 2 * tile_offset);
                x = (x >> TILE_SHIFT) as i16 as i32;
                x = (x << TILE_SHIFT) as i16 as i32;
                tile = (self.int(placements + 2 * (tile_offset + TILE_ID))) as u16 as i32;
                if tile == SHAFT_SOURCE_TOP {
                    tile = SHAFT_TOP;
                }
                if tile == SHAFT_SOURCE_MID {
                    tile = SHAFT_MID;
                }
                if tile == SHAFT_SOURCE_BASE {
                    tile = SHAFT_BASE;
                }
                if tile == SHAFT_SOURCE_SIDE {
                    tile = SHAFT_SIDE;
                }
                self.draw_sprite(
                    x,
                    (self.int(placements + 2 * (tile_offset + TILE_Y)) + offset) as i16 as i32,
                    ((self.word(ds::ELEMENT_BASE) + tile) - 1) as u16 as i32,
                    0,
                    ds::PAGE1,
                );
                tile_offset = (tile_offset + PLACEMENT_WORDS) as u16 as i32;
                tile_index = (tile_index + 1) as u16 as i32;
            }
            self.draw_sprite(
                self.int(ds::PLAYER_X),
                (self.int(ds::PLAYER_Y) + offset) as i16 as i32,
                self.word(ds::SPRITE_BASE),
                0,
                ds::PAGE1,
            );
            self.copy_page(ds::PAGE1, ds::PAGE0, COPY_PLAIN).await;
            self.pace_frame(FRAME_DELAY).await;
            offset = (offset + PLATFORM_STEP) as i16 as i32;
            frame = (frame + 1) as u16 as i32;
        }
    }

    async fn land_platform(&self, last_tile: i32, placements: i32, mut room: i32) {
        let mut tile: i32;
        let mut tile_offset: i32;
        let mut index: i32;
        let mut frame: i32;
        let mut tile_index: i32;
        let mut x: i32;
        let mut offset: i32;
        offset = (-LANDING_DISTANCE) as i16 as i32;
        self.draw_shaft(last_tile, placements, room);
        self.draw_score();
        self.draw_lives();
        self.draw_time();
        self.draw_food();
        self.draw_health();
        room = PLATFORM_ROOM;
        frame = 0;
        while frame < LANDING_FRAMES {
            self.copy_page(ds::PAGE2, ds::PAGE1, COPY_PLAIN).await;
            tile_offset = 0;
            if room != 0 {
                index = 0;
                while index < room {
                    tile_offset = (tile_offset + self.word(last_tile + 2 * index)) as u16 as i32;
                    tile_offset = (tile_offset + 1) as u16 as i32;
                    index = (index + 1) as u16 as i32;
                }
            }
            tile_offset = (tile_offset * PLACEMENT_WORDS) as u16 as i32;
            tile_index = 0;
            while tile_index <= LAST_MOVING_TILE {
                x = self.int(placements + 2 * tile_offset);
                x = (x >> TILE_SHIFT) as i16 as i32;
                x = (x << TILE_SHIFT) as i16 as i32;
                tile = (self.int(placements + 2 * (tile_offset + TILE_ID))) as u16 as i32;
                if tile == SHAFT_SOURCE_TOP {
                    tile = SHAFT_TOP;
                }
                if tile == SHAFT_SOURCE_MID {
                    tile = SHAFT_MID;
                }
                if tile == SHAFT_SOURCE_BASE {
                    tile = SHAFT_BASE;
                }
                if tile == SHAFT_SOURCE_SIDE {
                    tile = SHAFT_SIDE;
                }
                self.draw_sprite(
                    x,
                    (self.int(placements + 2 * (tile_offset + TILE_Y)) + offset) as i16 as i32,
                    ((self.word(ds::ELEMENT_BASE) + tile) - 1) as u16 as i32,
                    0,
                    ds::PAGE1,
                );
                if frame == LANDING_LAST_FRAME {
                    self.mark_terrain(
                        (tile - 1) as u16 as i32,
                        x,
                        (self.int(placements + 2 * (tile_offset + TILE_Y)) + offset) as i16 as i32,
                    );
                }
                tile_offset = (tile_offset + PLACEMENT_WORDS) as u16 as i32;
                tile_index = (tile_index + 1) as u16 as i32;
            }
            if frame != LANDING_LAST_FRAME {
                self.draw_sprite(
                    self.int(ds::PLAYER_X),
                    (self.int(ds::PLAYER_Y) + offset) as i16 as i32,
                    self.word(ds::SPRITE_BASE),
                    0,
                    ds::PAGE1,
                );
                self.draw_sprite(
                    49,
                    ((self.random() % LANDING_JITTER) + 175) as i16 as i32,
                    (((frame & 1) + self.word(ds::SPRITE_BASE)) + LANDING_FX) as u16 as i32,
                    0,
                    ds::PAGE1,
                );
                self.draw_sprite(
                    65,
                    ((self.random() % LANDING_JITTER) + 170) as i16 as i32,
                    (((frame & 1) + self.word(ds::SPRITE_BASE)) + LANDING_ALT_FX) as u16 as i32,
                    0,
                    ds::PAGE1,
                );
                self.draw_sprite(
                    79,
                    178,
                    (((frame & 1) + self.word(ds::SPRITE_BASE)) + LANDING_FX) as u16 as i32,
                    0,
                    ds::PAGE1,
                );
            }
            self.draw_sprite(16, LANDING_Y, self.word(ds::ELEMENT_BASE), 0, ds::PAGE1);
            self.draw_sprite(
                32,
                LANDING_Y,
                (self.word(ds::ELEMENT_BASE) + 1) as u16 as i32,
                0,
                ds::PAGE1,
            );
            self.draw_sprite(
                80,
                LANDING_Y,
                (self.word(ds::ELEMENT_BASE) + 1) as u16 as i32,
                0,
                ds::PAGE1,
            );
            self.draw_sprite(
                128,
                LANDING_Y,
                (self.word(ds::ELEMENT_BASE) + 1) as u16 as i32,
                0,
                ds::PAGE1,
            );
            if frame != LANDING_LAST_FRAME {
                self.copy_page(ds::PAGE1, ds::PAGE0, COPY_PLAIN).await;
            }
            self.pace_frame(FRAME_DELAY).await;
            offset = (offset + PLATFORM_STEP) as i16 as i32;
            frame = (frame + 1) as u16 as i32;
        }
        self.copy_page(ds::PAGE1, ds::PAGE2, COPY_PLAIN).await;
    }

    fn reset_stage_level5(&self) {
        self.put_word(ds::BLINK_TIME, READY_TICKS);
        self.put_word(ds::CHANGE_ROOM, 0);
        self.put_word(ds::STAGE_RESET_WORD, 0);
        self.put_word(ds::ROOM_NUMBER, 0);
        self.put_word(ds::SHIELD_PHASE, 0);
        self.put_word(ds::SHIELD_TICKS, START_SHIELD);
        self.put_word(ds::PLAYER_X, SPAWN_X);
        self.put_word(ds::PLAYER_Y, SPAWN_Y);
        self.put_word(ds::PLAYER_FACES_LEFT, 0);
        self.put_word(ds::CLIMBING, 0);
        self.put_word(ds::WALK_PHASE, 0);
        self.put_word(ds::RESPAWN_RESET_FIRST, 0);
        self.put_word(ds::RESPAWN_RESET_SECOND, 0);
        self.put_word(ds::LAUNCHED, 0);
        self.put_word(ds::JUMP_POWER, NORMAL_JUMP);
        self.put_word(ds::RIDING_PAIR, 0);
        self.put_word(ds::RIDE_OR_ENTRY_TIMER, 0);
        self.put_word(ds::STRONG_CLUB, 0);
        self.put_word(ds::ATTACK_FRAMES, 0);
        self.put_word(ds::GHOST_PHASE, 0);
        self.put_word(ds::DEATH_PHASE, 0);
        self.put_word(ds::REMAINING, INITIAL_TIME);
        self.put_word(ds::CLOCK_FRAMES, 0);
        self.put_word(ds::FOOD_COUNT, 0);
        self.put_word(ds::HEALTH, MAX_HEALTH);
    }

    pub(super) async fn level5(&self) {
        let mut effect_slot: i32;
        let mut back_page_index: i32;
        let mut room_visible: i32;
        let mut wipe_direction: i32;
        let mut screen: i32;
        room_visible = 0;
        wipe_direction = WIPE_NONE;
        self.load_stage5().await;
        self.play_song(0, SONG_STAGE_FIVE).await;
        while self.int(ds::LIVES) >= 0 && self.word(ds::ROOM_NUMBER) != STAGE_COMPLETE {
            self.build_room5().await;
            back_page_index = 0;
            self.put_word(ds::CHANGE_ROOM, 0);
            self.draw_score();
            self.draw_lives();
            self.draw_time();
            self.draw_food();
            self.draw_health();
            effect_slot = 0;
            while effect_slot < EFFECT_SLOTS {
                self.put_word(ds::EFFECTS + 8 * effect_slot + effect::ACTIVE, 0);
                effect_slot = (effect_slot + 1) as u16 as i32;
            }
            self.put_word(ds::PROJECTILE_DIRECTION, 0);
            self.put_word(ds::CLEAR_ENEMIES, 0);
            self.put_word(ds::ON_PLATFORM, 0);
            self.put_word(ds::BONUS_ENTRY, 0);
            self.invalidate_screen();
            while self.word(ds::CHANGE_ROOM) == 0 && self.int(ds::LIVES) >= 0 {
                if {
                    let old = self.word(ds::CLOCK_FRAMES);
                    self.put_word(ds::CLOCK_FRAMES, self.word(ds::CLOCK_FRAMES) + 1);
                    old
                } > CLOCK_LIMIT
                {
                    if self.word(ds::REMAINING) != 0 {
                        self.put_word(ds::REMAINING, self.word(ds::REMAINING) - 1);
                    } else {
                        if self.word(ds::DEATH_PHASE) == 0 {
                            self.put_word(ds::SHIELD_TICKS, 0);
                            self.put_word(ds::DEATH_PHASE, 1);
                            self.put_word(ds::GHOST_PHASE, 1);
                        }
                    }
                    self.draw_time();
                    self.put_word(ds::CLOCK_FRAMES, 0);
                }
                self.draw_ready();
                self.draw_effects();
                self.put_word(ds::ON_PLATFORM, 0);
                self.update_objects().await;
                self.move_projectile();
                self.put_word(ds::MOVE_UP, 0);
                self.put_word(ds::MOVE_DOWN, 0);
                self.put_word(ds::MOVE_RIGHT, 0);
                self.put_word(ds::MOVE_LEFT, 0);
                self.read_controls();
                self.put_word(ds::MOVE_UP, self.byte(ds::INPUT_UP));
                self.put_word(ds::MOVE_DOWN, self.byte(ds::INPUT_DOWN));
                self.put_word(ds::MOVE_LEFT, self.byte(ds::INPUT_LEFT));
                self.put_word(ds::MOVE_RIGHT, self.byte(ds::INPUT_RIGHT));
                self.handle_input();
                if wipe_direction == 0 {
                    self.update_player();
                }
                if self.word(ds::CHANGE_ROOM) == 0 {
                    if wipe_direction == 0 {
                        self.check_player();
                    }
                    if self.int(ds::LIVES) >= 0
                        && self.word(ds::DEATH_PHASE) == 0
                        && wipe_direction == 0
                    {
                        self.draw_shield();
                    }
                    self.queue_gate(PLATFORM_ROOM);
                    self.shaft_marker();
                }
                if back_page_index == 0 {
                    screen = ds::PAGE1;
                } else {
                    screen = ds::PAGE0;
                }
                if self.byte(ds::PLANAR) != 0 || self.byte(ds::VGA) != 0 {
                    back_page_index = (back_page_index ^ 1) as u8 as i32;
                }
                self.erase_sprites(screen);
                self.paint_sprites(screen);
                if room_visible == 0 {
                    self.copy_page(ds::PAGE1, ds::PAGE0, COPY_FADE).await;
                    room_visible = 1;
                }
                if wipe_direction != 0 && (self.byte(ds::PLANAR) != 0 || self.byte(ds::VGA) != 0) {
                    if wipe_direction == WIPE_FORWARD {
                        self.wipe_left().await;
                    }
                    if wipe_direction == WIPE_BACK {
                        self.wipe_right().await;
                    }
                    if wipe_direction == WIPE_UP {
                        self.wipe_up().await;
                    }
                    if wipe_direction == WIPE_DOWN {
                        self.wipe_down().await;
                    }
                } else {
                    self.present_frame(screen).await;
                }
                wipe_direction = WIPE_NONE;
                self.pace_frame(FRAME_DELAY).await;
                if self.word(ds::DEATH_PHASE) != 0 || self.word(ds::CLIMBING) != 0 {
                    continue;
                }
                if self.int(ds::PLAYER_X) < 0 {
                    self.put_word(ds::PLAYER_X, 0);
                }
                if self.int(ds::PLAYER_X) > PLAYER_RIGHT {
                    self.put_word(ds::PLAYER_X, PLAYER_RIGHT);
                }
                if self.int(ds::PLAYER_Y) > FALL_LIMIT && self.word(ds::DEATH_PHASE) == 0 {
                    self.put_word(ds::DEATH_PHASE, 1);
                    self.put_word(ds::GHOST_PHASE, 1);
                }
                if self.word(ds::ROOM_NUMBER) < FIRST_CAVE {
                    if self.word(ds::ROOM_NUMBER) == SHAFT_EXIT
                        && self.word(ds::CHANGE_ROOM) == 0
                        && self.int(ds::PLAYER_X) < EXIT_LEFT
                    {
                        self.put_word(ds::PLAYER_X, EXIT_LEFT);
                    }
                    if self.word(ds::ROOM_NUMBER) == LAST_ROOM
                        && self.int(ds::PLAYER_X) < LAST_ROOM_LEFT
                    {
                        self.put_word(ds::PLAYER_X, LAST_ROOM_LEFT);
                    }
                    if self.word(ds::ROOM_NUMBER) == LAST_ROOM
                        && self.word(ds::CHANGE_ROOM) == 0
                        && self.int(ds::PLAYER_X) > FINISH_X
                    {
                        self.put_word(ds::CHANGE_ROOM, 1);
                        self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) + 1);
                    }
                    if self.word(ds::ROOM_NUMBER) == UPPER_SHAFT && self.word(ds::CHANGE_ROOM) == 0
                    {
                        if self.int(ds::PLAYER_X) < SHAFT_LEFT
                            && self.int(ds::PLAYER_Y) > SHAFT_TOP_Y
                        {
                            self.put_word(ds::PLAYER_X, SHAFT_LEFT);
                        } else {
                            if self.int(ds::PLAYER_X) > SHAFT_RIGHT {
                                self.put_word(ds::PLAYER_X, SHAFT_RIGHT);
                            }
                        }
                        if self.int(ds::PLAYER_Y) > SHAFT_BOTTOM {
                            self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) - 1);
                            self.put_word(ds::PLAYER_Y, -1);
                            self.put_word(ds::CHANGE_ROOM, 1);
                            wipe_direction = WIPE_UP;
                        }
                        if self.word(ds::CHANGE_ROOM) == 0
                            && self.int(ds::PLAYER_Y) < CLIMB_Y
                            && self.int(ds::PLAYER_X) < CLIMB_X
                        {
                            self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) + 1);
                            self.put_word(ds::PLAYER_X, EXIT_X);
                            self.put_word(ds::PLAYER_Y, EXIT_Y);
                            self.put_word(ds::CHANGE_ROOM, 1);
                            if self.byte(ds::VGA) != 0 {
                                self.load_preset(ds::COLORS3);
                            }
                            room_visible = 0;
                        }
                    }
                    if self.word(ds::ROOM_NUMBER) == LOWER_SHAFT && self.word(ds::CHANGE_ROOM) == 0
                    {
                        if self.int(ds::PLAYER_X) < SHAFT_LEFT {
                            self.put_word(ds::PLAYER_X, SHAFT_LEFT);
                        }
                        if self.int(ds::PLAYER_X) > SHAFT_RIGHT {
                            self.put_word(ds::PLAYER_X, SHAFT_RIGHT);
                        }
                        if self.int(ds::PLAYER_Y) < (-1) && self.word(ds::MOVE_UP) != 0 {
                            self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) + 1);
                            self.put_word(ds::CHANGE_ROOM, 1);
                            self.put_word(ds::PLAYER_Y, SHAFT_BOTTOM);
                            wipe_direction = WIPE_DOWN;
                        }
                    }
                    if self.word(ds::ROOM_NUMBER) == SHAFT_DOOR
                        && self.word(ds::CHANGE_ROOM) == 0
                        && self.word(ds::BONUS_ENTRY) == 0
                    {
                        if self.int(ds::PLAYER_X) > DOOR_ROOM_RIGHT {
                            self.put_word(ds::PLAYER_X, DOOR_ROOM_RIGHT);
                        }
                        if self.int(ds::PLAYER_X) > DOOR_LEFT
                            && self.int(ds::PLAYER_X) < DOOR_RIGHT
                            && self.int(ds::PLAYER_Y) == DOOR_Y
                            && self.word(ds::MOVE_DOWN) != 0
                        {
                            self.put_word(ds::PLAYER_X, DOOR_X);
                            self.put_word(ds::BONUS_ENTRY, SPECIAL_ENTRY);
                        }
                    }
                    if self.int(ds::PLAYER_X) < ROOM_LEFT
                        && self.word(ds::RIDE_OR_ENTRY_TIMER) == 0
                        && self.word(ds::ROOM_NUMBER) != 0
                        && self.word(ds::CHANGE_ROOM) == 0
                    {
                        self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) - 1);
                        self.put_word(ds::PLAYER_X, ENTER_FROM_RIGHT);
                        self.put_word(ds::CHANGE_ROOM, 1);
                        wipe_direction = WIPE_BACK;
                    }
                    if self.int(ds::PLAYER_X) > ROOM_RIGHT
                        && self.word(ds::ROOM_NUMBER) != LAST_ROOM
                        && self.word(ds::CHANGE_ROOM) == 0
                    {
                        self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) + 1);
                        self.put_word(ds::PLAYER_X, ROOM_LEFT);
                        self.put_word(ds::CHANGE_ROOM, 1);
                        wipe_direction = WIPE_FORWARD;
                    }
                    if self.word(ds::ROOM_NUMBER) == PLATFORM_ROOM
                        && self.word(ds::FOOD_COUNT) > LAST_SHORT_FOOD
                        && self.word(ds::CHANGE_ROOM) == 0
                        && self.int(ds::PLAYER_Y) == PLATFORM_Y
                        && self.word(ds::ROOM_CLEARED) != 0
                    {
                        self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) + 1);
                        self.put_word(ds::CHANGE_ROOM, 1);
                        self.finish_room(back_page_index).await;
                        self.drop_platform(ds::LAST_TILE_INDEX5, ds::TILES5, PLATFORM_ROOM)
                            .await;
                    }
                }
                if (self.word(ds::BONUS_ENTRY) & ENTRY_MASK) == ENTRY_DONE {
                    self.put_word(ds::CHANGE_ROOM, 1);
                }
            }
            self.finish_room(back_page_index).await;
            if (self.word(ds::BONUS_ENTRY) & ENTRY_MASK) == 0 {
                continue;
            }
            self.put_word(ds::BONUS_ENTRY, self.word(ds::BONUS_ENTRY) >> ENTRY_BITS);
            if self.word(ds::BONUS_ENTRY) != SPECIAL_DESTINATION {
                self.enter_bonus_room(RESOURCE_THREE, self.word(ds::BONUS_ENTRY))
                    .await;
            } else {
                self.put_word(ds::CHANGE_ROOM, 1);
                self.put_word(ds::ROOM_NUMBER, LOWER_SHAFT);
                self.put_word(ds::PLAYER_X, SHAFT_LEFT);
                self.put_word(ds::PLAYER_Y, SHAFT_ENTRY_Y);
                if self.byte(ds::VGA) != 0 {
                    self.load_preset(ds::COLORS2);
                }
            }
            room_visible = 0;
        }
        self.set_clip_bottom(LAST_Y);
        if self.word(ds::ROOM_NUMBER) == STAGE_COMPLETE {
            self.tally_stage_bonus(STAGE_BONUS, STAGE_FIVE).await;
        }
    }

    pub(super) async fn load_stage5(&self) {
        self.show_level_number(STAGE_FIVE).await;
        self.put_long(ds::COLLISION, TERRAIN_BITS);
        self.put_word(ds::LEVEL_DATA_NUMBER, RESOURCE_THREE);
        self.put_word(ds::SPRITE_BASE, self.word(ds::CHARSET_INDEX));
        self.put_word(
            ds::ELEMENT_BASE,
            self.word(ds::SPRITE_BASE)
                + self.load_sprites(self.word(ds::SPRITE_BASE), ds::SPRITE_FILE3, 0),
        );
        self.init_sprite_tables();
        let count =
            (self.load_sprites(self.word(ds::ELEMENT_BASE), ds::TILE_FILE3, 0)) as u16 as i32;
        self.put_word(
            ds::CAVE_BASE,
            (self.word(ds::ELEMENT_BASE) + count)
                + self.load_sprites(
                    (self.word(ds::ELEMENT_BASE) + count) as u16 as i32,
                    ds::ALTERNATE_TILE_FILE3,
                    0,
                ),
        );
        self.put_word(
            ds::NEXT_SPRITE,
            self.word(ds::CAVE_BASE)
                + self.load_sprites(self.word(ds::CAVE_BASE), ds::CAVE_FILE3, 0),
        );
        self.cache_mirror(MIRROR_FIRST);
        self.cache_mirror(MIRROR_SECOND);
        self.cache_mirror(MIRROR_THIRD);
        self.cache_mirror(MIRROR_FOURTH);
        self.load_terrain(ds::TERRAIN_FILE3);
        self.reset_stage_level5();
        self.init_room_objects(ds::OBJECTS5);
        self.init_room_objects(ds::CAVE_OBJECTS);
        self.init_room_objects(ds::EXTRA_OBJECTS);
        if self.byte(ds::VGA) != 0 {
            self.load_preset(ds::COLORS3);
        }
    }

    pub(super) async fn build_room5(&self) {
        self.set_clip_bottom(LAST_Y);
        if self.word(ds::ROOM_NUMBER) == LAST_ROOM {
            self.land_platform(ds::LAST_TILE_INDEX5, ds::TILES5, LAST_ROOM)
                .await;
        }
        if self.word(ds::ROOM_NUMBER) < FIRST_CAVE {
            if self.word(ds::ROOM_NUMBER) != LAST_ROOM {
                self.draw_shaft(ds::LAST_TILE_INDEX5, ds::TILES5, self.word(ds::ROOM_NUMBER));
            }
        } else {
            self.draw_cave((self.word(ds::ROOM_NUMBER) - FIRST_CAVE) as u16 as i32);
        }
        if self.word(ds::ROOM_NUMBER) < FIRST_CAVE {
            self.select_room(ds::OBJECTS5, self.word(ds::ROOM_NUMBER));
        } else {
            self.select_room(
                ds::CAVE_OBJECTS,
                (self.word(ds::ROOM_NUMBER) - FIRST_CAVE) as u16 as i32,
            );
        }
        if self.word(ds::ROOM_NUMBER) < FIRST_CAVE {
            self.set_clip_bottom(self.word(ds::ROOM_CLIP_BOTTOM5 + 2 * self.word(ds::ROOM_NUMBER)));
        } else {
            self.set_clip_bottom(CAVE_BOTTOM);
        }
        self.start_room();
    }

    pub(super) fn shaft_marker(&self) {
        if self.word(ds::ROOM_NUMBER) == LOWER_SHAFT {
            if (self.byte(ds::SHAFT_BLINK) & 1) != 0 {
                self.queue_sprite(0, SHAFT_MARK_X, SHAFT_MARK_Y, SHAFT_SPRITE, 0);
            }
            self.put_byte(ds::SHAFT_BLINK, self.byte(ds::SHAFT_BLINK) ^ 1);
        }
    }
}
