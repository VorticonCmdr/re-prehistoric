//! Final stage with a repeating backdrop. The exit requires food and a cleared room.
use super::*;
const STAGE_SEVEN: i32 = 7;
const MIRROR_FINAL: i32 = 55;
const PASSAGE_ARRIVAL_X: i32 = 10;
const PASSAGE_ARRIVAL_Y: i32 = 131;
const SECOND_DROP: i32 = 6;
const LANDING: i32 = 7;
const PASSAGE_ENTRANCE: i32 = 9;
const PASSAGE_START: i32 = 10;
const PASSAGE_EXIT: i32 = 13;
const BACKGROUND_WIDTH: i32 = 64;
const LOWER_Y: i32 = 79;
const UPPER_Y: i32 = 40;
const BACKGROUND_HEIGHT: i32 = 63;
const BACKGROUND_TILE: i32 = 19;
const SPAWN_X: i32 = 95;
const SPAWN_Y: i32 = 10;
const LAST_ROOM_RIGHT: i32 = 306;
const DOOR_LEFT: i32 = 235;
const DOOR_RIGHT: i32 = 245;
const DOOR_Y: i32 = 127;
const DOOR_X: i32 = 240;
const LANDING_LEFT: i32 = 15;
const DROP_RIGHT: i32 = 265;
const DROP_Y: i32 = 160;
const DROP_MARGIN: i32 = 10;
const DROP_LEFT: i32 = 30;
const PASSAGE_LEFT: i32 = 7;
const PASSAGE_STEP: i32 = 16;
const EXIT_X: i32 = 48;
const EXIT_Y: i32 = 130;

impl Game {
    // Lay down the repeated backdrop before placing room tiles.
    async fn draw_final_room(&self, last_tile: i32, placements: i32, room: i32) {
        let mut index: i32;
        let mut tile_offset: i32;
        let mut x: i32;
        self.copy_page(ds::PAGE3, ds::PAGE2, COPY_PLAIN).await;
        index = 0;
        while index < PLANE_BYTES {
            self.put_byte(self.long(ds::COLLISION) + index, 0);
            index = (index + 1) as u16 as i32;
        }
        if room > PASSAGE_ENTRANCE && room < PASSAGE_EXIT {
            index = 0;
            while index <= SCREEN_WIDTH {
                self.draw_sprite(
                    index as i16 as i32,
                    LOWER_Y,
                    (self.word(ds::ELEMENT_BASE) + LOWER_TILE) as u16 as i32,
                    0,
                    ds::PAGE2,
                );
                self.draw_sprite(
                    index as i16 as i32,
                    UPPER_Y,
                    (self.word(ds::ELEMENT_BASE) + UPPER_TILE) as u16 as i32,
                    0,
                    ds::PAGE2,
                );
                self.mark_terrain(LOWER_TILE, index as i16 as i32, LOWER_Y);
                self.mark_terrain(UPPER_TILE, index as i16 as i32, UPPER_Y);
                index = (index + BACKGROUND_WIDTH) as u16 as i32;
            }
        } else {
            index = PLAYFIELD_TOP;
            while index <= SCREEN_ROWS {
                tile_offset = 0;
                while tile_offset <= SCREEN_WIDTH {
                    self.draw_sprite(
                        tile_offset as i16 as i32,
                        index as i16 as i32,
                        (self.word(ds::ELEMENT_BASE) + BACKGROUND_TILE) as u16 as i32,
                        0,
                        ds::PAGE2,
                    );
                    tile_offset = (tile_offset + BACKGROUND_WIDTH) as u16 as i32;
                }
                index = (index + BACKGROUND_HEIGHT) as u16 as i32;
            }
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
            self.draw_sprite(
                x,
                self.int(placements + 2 * (tile_offset + TILE_Y)),
                ((self.int(placements + 2 * (tile_offset + TILE_ID)) + self.word(ds::ELEMENT_BASE))
                    - 1) as u16 as i32,
                0,
                ds::PAGE2,
            );
            self.mark_terrain(
                (self.int(placements + 2 * (tile_offset + TILE_ID)) - 1) as u16 as i32,
                x,
                self.int(placements + 2 * (tile_offset + TILE_Y)),
            );
            tile_offset = (tile_offset + PLACEMENT_WORDS) as u16 as i32;
            index = (index + 1) as u16 as i32;
        }
    }

    fn reset_stage_level7(&self) {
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

    // The last exit checks both food and remaining enemies.
    pub(super) async fn level7(&self) {
        let mut effect_slot: i32;
        let mut back_page_index: i32;
        let mut room_visible: i32;
        let mut wipe_direction: i32;
        let mut screen: i32;
        room_visible = 0;
        wipe_direction = WIPE_NONE;
        self.load_stage7().await;
        self.play_song(0, SONG_STAGE_SEVEN).await;
        while self.int(ds::LIVES) >= 0 && self.word(ds::ROOM_NUMBER) != STAGE_COMPLETE {
            self.build_room7().await;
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
                    self.queue_gate(LAST_ROOM);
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
                    if self.word(ds::ROOM_NUMBER) == LAST_ROOM
                        && self.int(ds::PLAYER_X) > LAST_ROOM_RIGHT
                    {
                        self.put_word(ds::PLAYER_X, LAST_ROOM_RIGHT);
                    }
                    if self.word(ds::ROOM_NUMBER) == LAST_ROOM
                        && self.word(ds::ROOM_CLEARED) != 0
                        && self.word(ds::FOOD_COUNT) > LAST_SHORT_FOOD
                        && self.word(ds::BONUS_ENTRY) == 0
                        && self.word(ds::MOVE_DOWN) != 0
                        && self.int(ds::PLAYER_X) > DOOR_LEFT
                        && self.int(ds::PLAYER_X) < DOOR_RIGHT
                        && self.int(ds::PLAYER_Y) == DOOR_Y
                    {
                        self.put_word(ds::BONUS_ENTRY, SPECIAL_ENTRY);
                        self.put_word(ds::PLAYER_X, DOOR_X);
                    }
                    if self.word(ds::ROOM_NUMBER) == PASSAGE_EXIT
                        && self.int(ds::PLAYER_X) < LANDING_LEFT
                    {
                        self.put_word(ds::PLAYER_X, LANDING_LEFT);
                    }
                    if self.word(ds::ROOM_NUMBER) == FIRST_DROP
                        && self.int(ds::PLAYER_X) > DROP_RIGHT
                    {
                        self.put_word(ds::PLAYER_X, DROP_RIGHT);
                    }
                    if self.word(ds::ROOM_NUMBER) == FIRST_DROP && self.int(ds::PLAYER_Y) > DROP_Y {
                        self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) + 1);
                        self.put_word(ds::PLAYER_Y, -DROP_MARGIN);
                        self.put_word(ds::CHANGE_ROOM, 1);
                        wipe_direction = WIPE_UP;
                    }
                    if self.word(ds::ROOM_NUMBER) == SECOND_DROP {
                        if self.int(ds::PLAYER_X) < DROP_LEFT {
                            self.put_word(ds::PLAYER_X, DROP_LEFT);
                        }
                        if self.int(ds::PLAYER_X) > DROP_RIGHT {
                            self.put_word(ds::PLAYER_X, DROP_RIGHT);
                        }
                        if self.int(ds::PLAYER_Y) > DROP_Y {
                            self.put_word(ds::PLAYER_Y, 0);
                            self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) + 1);
                            self.put_word(ds::CHANGE_ROOM, 1);
                            wipe_direction = WIPE_UP;
                        }
                    }
                    if self.word(ds::ROOM_NUMBER) == LANDING
                        && self.int(ds::PLAYER_X) < LANDING_LEFT
                    {
                        self.put_word(ds::PLAYER_X, LANDING_LEFT);
                    }
                    if self.word(ds::ROOM_NUMBER) == PASSAGE_ENTRANCE
                        && self.int(ds::PLAYER_X) > DROP_RIGHT
                    {
                        self.put_word(ds::PLAYER_X, DROP_RIGHT);
                    }
                    if self.word(ds::ROOM_NUMBER) == PASSAGE_START
                        && self.int(ds::PLAYER_X) < PASSAGE_LEFT
                    {
                        self.put_word(ds::PLAYER_X, PASSAGE_LEFT);
                    }
                    if self.int(ds::PLAYER_X) < ROOM_LEFT
                        && self.word(ds::RIDING_PAIR) == 0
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
                        if self.word(ds::ROOM_NUMBER) == PASSAGE_ENTRANCE {
                            self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - PASSAGE_STEP);
                        }
                        self.put_word(ds::PLAYER_X, ROOM_LEFT);
                        self.put_word(ds::CHANGE_ROOM, 1);
                        if self.word(ds::ROOM_NUMBER) == PASSAGE_EXIT {
                            self.put_word(ds::PLAYER_X, EXIT_X);
                            self.put_word(ds::PLAYER_Y, EXIT_Y);
                        } else {
                            wipe_direction = WIPE_FORWARD;
                        }
                    }
                }
                if (self.word(ds::BONUS_ENTRY) & ENTRY_MASK) == ENTRY_DONE {
                    self.put_word(ds::CHANGE_ROOM, 1);
                }
            }
            self.finish_room(back_page_index).await;
            if (self.word(ds::BONUS_ENTRY) & ENTRY_MASK) != 0 {
                self.put_word(ds::BONUS_ENTRY, self.word(ds::BONUS_ENTRY) >> ENTRY_BITS);
                if self.word(ds::BONUS_ENTRY) != SPECIAL_DESTINATION {
                    self.enter_bonus_room(RESOURCE_SEVEN, self.word(ds::BONUS_ENTRY))
                        .await;
                    room_visible = 0;
                } else {
                    if self.word(ds::ROOM_NUMBER) == PASSAGE_ENTRANCE {
                        self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) + 1);
                        self.put_word(ds::PLAYER_X, PASSAGE_ARRIVAL_X);
                        self.put_word(ds::PLAYER_Y, PASSAGE_ARRIVAL_Y);
                    }
                    if self.word(ds::ROOM_NUMBER) == LAST_ROOM {
                        self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) + 1);
                    }
                }
            }
        }
        self.put_word(ds::RIDING_PAIR, 0);
        self.set_clip_bottom(LAST_Y);
        if self.word(ds::ROOM_NUMBER) == STAGE_COMPLETE {
            self.tally_stage_bonus(STAGE_BONUS, STAGE_SEVEN).await;
        }
    }

    pub(super) async fn load_stage7(&self) {
        self.show_level_number(STAGE_SEVEN).await;
        self.put_long(ds::COLLISION, TERRAIN_BITS);
        self.put_word(ds::LEVEL_DATA_NUMBER, RESOURCE_SEVEN);
        self.load_image(ds::BACKGROUND_NAME7, ds::PAGE3, 0);
        self.put_word(ds::SPRITE_BASE, self.word(ds::CHARSET_INDEX));
        self.put_word(
            ds::ELEMENT_BASE,
            self.word(ds::SPRITE_BASE)
                + self.load_sprites(self.word(ds::SPRITE_BASE), ds::SPRITE_FILE7, 0),
        );
        self.init_sprite_tables();
        self.put_word(
            ds::CAVE_BASE,
            self.word(ds::ELEMENT_BASE)
                + self.load_sprites(self.word(ds::ELEMENT_BASE), ds::TILE_FILE7, 0),
        );
        self.put_word(ds::NEXT_SPRITE, self.word(ds::CAVE_BASE));
        self.cache_mirror(MIRROR_FIRST);
        self.cache_mirror(MIRROR_SECOND);
        self.cache_mirror(MIRROR_THIRD);
        self.cache_mirror(MIRROR_FINAL);
        self.load_terrain(ds::TERRAIN_FILE7);
        self.reset_stage_level7();
        self.init_room_objects(ds::OBJECTS7);
        self.init_room_objects(ds::CAVE_OBJECTS);
        self.init_room_objects(ds::EXTRA_OBJECTS);
    }

    pub(super) async fn build_room7(&self) {
        self.set_clip_bottom(LAST_Y);
        if self.word(ds::ROOM_NUMBER) < FIRST_CAVE {
            self.draw_final_room(ds::LAST_TILE_INDEX7, ds::TILES7, self.word(ds::ROOM_NUMBER))
                .await;
        } else {
            self.draw_cave((self.word(ds::ROOM_NUMBER) - FIRST_CAVE) as u16 as i32);
        }
        if self.word(ds::ROOM_NUMBER) < FIRST_CAVE {
            self.select_room(ds::OBJECTS7, self.word(ds::ROOM_NUMBER));
        } else {
            self.select_room(
                ds::CAVE_OBJECTS,
                (self.word(ds::ROOM_NUMBER) - FIRST_CAVE) as u16 as i32,
            );
        }
        if self.word(ds::ROOM_NUMBER) < FIRST_CAVE {
            self.set_clip_bottom(self.word(ds::ROOM_CLIP_BOTTOM7 + 2 * self.word(ds::ROOM_NUMBER)));
        } else {
            self.set_clip_bottom(CAVE_BOTTOM);
        }
        self.start_room();
    }
}
