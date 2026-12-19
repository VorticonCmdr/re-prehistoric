//! Stage one, including both cave entrances, spring launches and the mount crossing.
use super::*;
const SECOND_CAVE: i32 = 101;
const STAGE_ONE: i32 = 1;
const BOARD_STEP: i32 = 2;
pub(super) const SECOND_DROP: i32 = 14;
const SPAWN_X: i32 = 100;
const SPAWN_Y: i32 = 66;
const CAVE_SPRING_X: i32 = 20;
const CAVE_SPRING_Y: i32 = 139;
const CAVE_BOOST: i32 = 4;
const SPRING_X: i32 = 6;
const SPRING_RAISED: i32 = 148;
const SPRING_REST: i32 = 164;
const MOUNT_STEP: i32 = 3;
const LANDING_X: i32 = 60;
const LANDING_Y: i32 = 80;
const LANDING_STEP: i32 = 5;
const DROP_X: i32 = 105;
const DROP_Y: i32 = 155;
const CAVE_ARRIVAL: i32 = 10;
const EXIT_X: i32 = 260;
const CAVE_EXIT_Y: i32 = 30;
const FIRST_RETURN_Y: i32 = 70;
const FIRST_RETURN_X: i32 = 100;
const SECOND_RETURN_Y: i32 = 100;
const SECOND_RETURN_X: i32 = 80;
const SPRING_LIFT: i32 = 20;

impl Game {
    fn reset_stage_level1(&self) {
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
        self.put_word(ds::NEXT_LIFE + 2, 0);
        self.put_word(ds::NEXT_LIFE, 1);
        self.put_word(ds::REMAINING, INITIAL_TIME);
        self.put_word(ds::CLOCK_FRAMES, 0);
        self.put_word(ds::FOOD_COUNT, 0);
        self.put_word(ds::HEALTH, MAX_HEALTH);
    }

    // Rooms below 100 use the main tile and object lists. Cave IDs start at 100.
    // Rebuild the static page once per room, then restore and redraw moving
    // objects each frame.
    pub(super) async fn level1(&self) {
        let mut effect_slot: i32;
        let mut back_page_index: i32;
        let mut room_visible: i32;
        let mut wipe_direction: i32;
        let mut screen: i32;
        room_visible = 0;
        wipe_direction = WIPE_NONE;
        self.load_stage1().await;
        self.play_song(0, SONG_STAGE_ONE).await;
        while self.int(ds::LIVES) >= 0 && self.word(ds::ROOM_NUMBER) != STAGE_COMPLETE {
            self.build_room1().await;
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
                self.cave_spring();
                if self.word(ds::ROOM_NUMBER) == MOUNT_START
                    && self.word(ds::RIDE_OR_ENTRY_TIMER) != 0
                {
                    self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) + MOUNT_STEP);
                    self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - MOUNT_STEP);
                }
                if self.word(ds::ROOM_NUMBER) == MOUNT_END
                    && self.word(ds::RIDE_OR_ENTRY_TIMER) != 0
                {
                    if self.int(ds::PLAYER_X) < LANDING_X {
                        self.put_word(ds::PLAYER_Y, LANDING_Y);
                        self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) + LANDING_STEP);
                    } else {
                        self.put_word(ds::SAVED_X, self.int(ds::PLAYER_X));
                        self.put_word(ds::SAVED_Y, self.int(ds::PLAYER_Y));
                        self.put_word(ds::RIDE_OR_ENTRY_TIMER, 0);
                        self.put_word(ds::SHIELD_TICKS, RETURN_SHIELD);
                    }
                }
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
                if self.word(ds::ROOM_NUMBER) == MOUNT_RIDE
                    || self.word(ds::ROOM_NUMBER) == MOUNT_CROSSING
                        && self.word(ds::RIDE_OR_ENTRY_TIMER) != 0
                {
                    self.steer_mount();
                }
                if wipe_direction == 0 {
                    self.update_player();
                }
                if self.word(ds::CHANGE_ROOM) == 0 {
                    self.check_player();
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
                    } else {
                        self.wipe_right().await;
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
                if self.word(ds::ROOM_NUMBER) == FIRST_DROP
                    && self.int(ds::PLAYER_X) < DROP_X
                    && self.int(ds::PLAYER_Y) > DROP_Y
                {
                    self.put_word(ds::PLAYER_Y, CAVE_ARRIVAL);
                    self.put_word(ds::CHANGE_ROOM, 1);
                    self.put_word(ds::ROOM_NUMBER, FIRST_CAVE);
                    self.put_word(ds::DEATH_PHASE, 0);
                    if self.byte(ds::VGA) != 0 {
                        self.save_colors();
                    }
                    room_visible = 0;
                }
                if self.word(ds::ROOM_NUMBER) == SECOND_DROP
                    && self.int(ds::PLAYER_X) < DROP_X
                    && self.int(ds::PLAYER_Y) > DROP_Y
                {
                    self.put_word(ds::PLAYER_Y, CAVE_ARRIVAL);
                    self.put_word(ds::CHANGE_ROOM, 1);
                    self.put_word(ds::ROOM_NUMBER, SECOND_CAVE);
                    self.put_word(ds::DEATH_PHASE, 0);
                    if self.byte(ds::VGA) != 0 {
                        self.save_colors();
                    }
                    room_visible = 0;
                }
                if self.word(ds::ROOM_NUMBER) < FIRST_CAVE {
                    if self.int(ds::PLAYER_X) < ROOM_LEFT
                        && self.word(ds::RIDE_OR_ENTRY_TIMER) == 0
                        && self.word(ds::ROOM_NUMBER) != 0
                    {
                        self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) - 1);
                        self.put_word(ds::PLAYER_X, ENTER_FROM_RIGHT);
                        self.put_word(ds::CHANGE_ROOM, 1);
                        self.scroll_page(1);
                        wipe_direction = WIPE_BACK;
                    }
                    if self.word(ds::ROOM_NUMBER) == MOUNT_START
                        && self.int(ds::PLAYER_X) > EXIT_X
                        && self.word(ds::RIDE_OR_ENTRY_TIMER) == 0
                    {
                        self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) + BOARD_STEP);
                        self.put_word(ds::RIDE_OR_ENTRY_TIMER, 1);
                    }
                    if self.word(ds::ROOM_NUMBER) == MOUNT_START
                        && self.int(ds::PLAYER_X) >= PLAYER_RIGHT
                        && self.word(ds::RIDE_OR_ENTRY_TIMER) != 0
                    {
                        self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) + 1);
                        self.put_word(ds::PLAYER_X, ROOM_LEFT);
                        self.put_word(ds::CHANGE_ROOM, 1);
                        wipe_direction = WIPE_FORWARD;
                    }
                    if self.int(ds::PLAYER_X) > ROOM_RIGHT
                        && self.word(ds::ROOM_NUMBER) != MOUNT_START
                        && self.word(ds::ROOM_NUMBER) != LAST_ROOM
                    {
                        self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) + 1);
                        self.put_word(ds::PLAYER_X, ROOM_LEFT);
                        self.put_word(ds::CHANGE_ROOM, 1);
                        self.scroll_page(0);
                        wipe_direction = WIPE_FORWARD;
                    }
                    if self.int(ds::PLAYER_X) > EXIT_X
                        && self.word(ds::ROOM_NUMBER) == LAST_ROOM
                        && self.word(ds::FOOD_COUNT) > LAST_SHORT_FOOD
                    {
                        self.put_word(ds::ROOM_NUMBER, self.word(ds::ROOM_NUMBER) + 1);
                        self.put_word(ds::PLAYER_X, ROOM_LEFT);
                        self.put_word(ds::CHANGE_ROOM, 1);
                    }
                }
                if self.word(ds::ROOM_NUMBER) == FIRST_CAVE
                    && self.word(ds::CHANGE_ROOM) == 0
                    && self.int(ds::PLAYER_Y) < CAVE_EXIT_Y
                    && self.word(ds::LAUNCHED) != 0
                {
                    self.put_word(ds::ROOM_NUMBER, FIRST_DROP);
                    self.put_word(ds::CHANGE_ROOM, 1);
                    self.put_word(ds::PLAYER_Y, FIRST_RETURN_Y);
                    self.put_word(ds::PLAYER_X, FIRST_RETURN_X);
                    self.put_word(ds::PLAYER_FACES_LEFT, 0);
                    self.put_word(ds::LAUNCHED, 0);
                    if self.word(ds::JUMP_POWER) < JUMP_MASK {
                        self.put_word(ds::JUMP_POWER, self.word(ds::JUMP_POWER) / CAVE_BOOST);
                    } else {
                        self.put_word(ds::JUMP_POWER, HIGH_JUMP);
                    }
                    if self.byte(ds::VGA) != 0 {
                        self.restore_colors();
                    }
                    room_visible = 0;
                }
                if self.word(ds::ROOM_NUMBER) == SECOND_CAVE
                    && self.word(ds::CHANGE_ROOM) == 0
                    && self.int(ds::PLAYER_Y) < CAVE_EXIT_Y
                    && self.word(ds::LAUNCHED) != 0
                {
                    self.put_word(ds::ROOM_NUMBER, SECOND_DROP);
                    self.put_word(ds::CHANGE_ROOM, 1);
                    self.put_word(ds::PLAYER_Y, SECOND_RETURN_Y);
                    self.put_word(ds::PLAYER_X, SECOND_RETURN_X);
                    self.put_word(ds::PLAYER_FACES_LEFT, 0);
                    self.put_word(ds::LAUNCHED, 0);
                    self.put_word(ds::JUMP_POWER, self.word(ds::JUMP_POWER) / CAVE_BOOST);
                    if self.byte(ds::VGA) != 0 {
                        self.restore_colors();
                    }
                    room_visible = 0;
                }
                if (self.word(ds::BONUS_ENTRY) & ENTRY_MASK) == ENTRY_DONE {
                    self.put_word(ds::CHANGE_ROOM, 1);
                }
            }
            self.finish_room(back_page_index).await;
            if (self.word(ds::BONUS_ENTRY) & ENTRY_MASK) != 0 {
                self.put_word(ds::BONUS_ENTRY, self.word(ds::BONUS_ENTRY) >> ENTRY_BITS);
                self.enter_bonus_room(RESOURCE_ONE, self.word(ds::BONUS_ENTRY))
                    .await;
                room_visible = 0;
            }
        }
        self.set_clip_bottom(LAST_Y);
        if self.word(ds::ROOM_NUMBER) == STAGE_COMPLETE {
            self.tally_stage_bonus(STAGE_BONUS, STAGE_ONE).await;
        }
    }

    pub(super) async fn load_stage1(&self) {
        self.put_word(ds::LEVEL_DATA_NUMBER, RESOURCE_ONE);
        self.show_level_number(STAGE_ONE).await;
        self.put_long(ds::COLLISION, TERRAIN_BITS);
        self.load_image(ds::BACKGROUND_NAME1, ds::PAGE3, 0);
        self.put_word(ds::SPRITE_BASE, self.word(ds::CHARSET_INDEX));
        self.put_word(
            ds::ELEMENT_BASE,
            self.word(ds::SPRITE_BASE)
                + self.load_sprites(self.word(ds::SPRITE_BASE), ds::SPRITE_FILE1, 0),
        );
        self.init_sprite_tables();
        let count =
            (self.load_sprites(self.word(ds::ELEMENT_BASE), ds::TILE_FILE1, 0)) as u16 as i32;
        self.put_word(ds::CAVE_BASE, self.word(ds::ELEMENT_BASE) + count);
        self.put_word(
            ds::NEXT_SPRITE,
            self.word(ds::CAVE_BASE)
                + self.load_sprites(self.word(ds::CAVE_BASE), ds::CAVE_FILE1, 0),
        );
        self.cache_mirror(MIRROR_FIRST);
        self.cache_mirror(MIRROR_SECOND);
        self.cache_mirror(MIRROR_THIRD);
        self.cache_mirror(MIRROR_FOURTH);
        self.load_terrain(ds::TERRAIN_FILE1);
        self.reset_stage_level1();
        self.init_room_objects(ds::OBJECTS1);
        self.init_room_objects(ds::CAVE_OBJECTS);
        self.init_room_objects(ds::EXTRA_OBJECTS);
    }

    pub(super) async fn build_room1(&self) {
        self.set_clip_bottom(LAST_Y);
        if self.word(ds::ROOM_NUMBER) < FIRST_CAVE {
            if self.word(ds::ROOM_NUMBER) != MOUNT_CROSSING {
                self.draw_terrain(ds::LAST_TILE_INDEX1, ds::TILES1, self.word(ds::ROOM_NUMBER))
                    .await;
            } else {
                self.draw_terrain(ds::LAST_TILE_INDEX1, ds::TILES1, MOUNT_RIDE)
                    .await;
            }
        } else {
            self.draw_cave((self.word(ds::ROOM_NUMBER) - FIRST_CAVE) as u16 as i32);
        }
        if self.word(ds::ROOM_NUMBER) < FIRST_CAVE {
            self.select_room(ds::OBJECTS1, self.word(ds::ROOM_NUMBER));
        } else {
            self.select_room(
                ds::CAVE_OBJECTS,
                (self.word(ds::ROOM_NUMBER) - FIRST_CAVE) as u16 as i32,
            );
        }
        if self.word(ds::ROOM_NUMBER) < FIRST_CAVE {
            self.set_clip_bottom(self.word(ds::ROOM_CLIP_BOTTOM1 + 2 * self.word(ds::ROOM_NUMBER)));
        } else {
            self.set_clip_bottom(CAVE_BOTTOM);
        }
        self.start_room();
    }

    pub(super) fn cave_spring(&self) {
        if self.word(ds::ROOM_NUMBER) == FIRST_CAVE || self.word(ds::ROOM_NUMBER) == SECOND_CAVE {
            if self.int(ds::PLAYER_X) < CAVE_SPRING_X && self.int(ds::PLAYER_Y) == CAVE_SPRING_Y {
                self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - SPRING_LIFT);
                if {
                    self.put_word(ds::JUMP_POWER, self.word(ds::JUMP_POWER) * CAVE_BOOST);
                    self.word(ds::JUMP_POWER)
                } > JUMP_MASK
                {
                    self.put_word(ds::JUMP_POWER, JUMP_MASK);
                }
                self.put_word(ds::LAUNCHED, 1);
                self.queue_sprite(0, SPRING_X, SPRING_RAISED, SPRING_FRAME, 0);
            } else {
                self.queue_sprite(0, SPRING_X, SPRING_REST, SPRING_FRAME, 0);
            }
        }
    }
}
