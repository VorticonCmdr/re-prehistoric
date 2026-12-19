//! Second boss arena. The part table depends on facing and hits must land on the exposed side.
use super::*;
const STAGE_FOUR: i32 = 4;
const FIGHTING: i32 = 0;
const WAIT_FOR_RIDE: i32 = 1;
const BOARDING: i32 = 2;
const RIDING: i32 = 3;
const RIDE_DONE: i32 = 100;
const BOSS_STEP: i32 = 6;
const RIGHT_TURN: i32 = 270;
const RIGHT_RESET: i32 = 240;
const LEFT_TURN_MARGIN: i32 = 10;
const WALK_FRAMES: i32 = 5;
const TURN_FRAME: i32 = 34;
const TURN_MASK: i32 = 3;
const CENTER_LEFT: i32 = 100;
const CENTER_RIGHT: i32 = 170;
const CENTER_FRAME: i32 = 32;
const OUTER_FRAME: i32 = 33;
const OUTER_Y: i32 = 5;
const PART_ONE_X: i32 = 3;
const PART_ONE_Y: i32 = 4;
const PART_ONE_ID: i32 = 5;
const PART_TWO_X: i32 = 6;
const PART_TWO_Y: i32 = 7;
const PART_TWO_ID: i32 = 8;
const PART_THREE_X: i32 = 9;
const PART_THREE_Y: i32 = 10;
const PART_THREE_ID: i32 = 11;
const HURT_LEFT: i32 = 55;
const HURT_RIGHT: i32 = 86;
const HURT_Y: i32 = 9;
const HURT_FRAME: i32 = 31;
const SPRING_LEFT: i32 = 139;
const SPRING_RIGHT: i32 = 165;
const SPRING_POWER: i32 = 40;
const SPRING_X: i32 = 150;
const SPAWN_X: i32 = 210;
const MIRROR_BODY: i32 = 30;
const MIRROR_HEAD: i32 = 31;
const MIRROR_BODY_LOW: i32 = 32;
const MIRROR_BODY_HIGH: i32 = 33;
const MIRROR_WALK_A: i32 = 35;
const MIRROR_WALK_B: i32 = 36;
const MIRROR_WALK_C: i32 = 37;
const MIRROR_WALK_D: i32 = 38;
const MIRROR_WALK_E: i32 = 39;
const MIRROR_WALK_F: i32 = 40;
const MIRROR_WALK_G: i32 = 41;
const MIRROR_WALK_H: i32 = 42;
const MIRROR_WALK_I: i32 = 43;
const MIRROR_WALK_J: i32 = 44;
const CONTACT_Y: i32 = 130;
const CLUB_REACH: i32 = 30;
const LEFT_EDGE: i32 = 80;
const LEFT_TARGET: i32 = 55;
const RIGHT_EDGE: i32 = 105;
const RIGHT_TARGET: i32 = 145;
const DAMAGE_TICKS: i32 = 6;
const CONTACT_LEFT: i32 = 78;
const CONTACT_RIGHT: i32 = 50;
const REVERSE_LEFT: i32 = 25;
const REVERSE_RIGHT: i32 = 90;
const VICTORY_RIGHT: i32 = 220;
const VICTORY_LEFT: i32 = 20;
const BOARD_BACK: i32 = 60;
const BOARD_FRONT: i32 = 20;
const RIDE_Y: i32 = 119;
const BOARD_STEP: i32 = 8;
const RIDING_X_OFFSET: i32 = 12;
const RIDING_FRAME: i32 = 59;
const EXIT_X: i32 = 360;

impl Game {
    // Choose the part table by facing and animate the turn separately.
    fn move_boss(&self) {
        let mut offset: i32;
        let sprite: i32;
        let parts: i32;
        let mut y: i32;
        if self.word(ds::TURN_PHASE4) == 0 && self.word(ds::CHANGE_ROOM) != BOARDING {
            if self.word(ds::BOSS_FACES_LEFT4) == 0 {
                self.put_word(ds::BOSS_X, self.int(ds::BOSS_X) + BOSS_STEP);
                if self.int(ds::BOSS_X) > RIGHT_TURN && self.word(ds::CHANGE_ROOM) != RIDING {
                    self.put_word(ds::BOSS_X, RIGHT_RESET);
                    self.put_word(ds::TURN_PHASE4, 1);
                    self.put_word(ds::BOSS_FACES_LEFT4, 1);
                }
            } else {
                self.put_word(ds::BOSS_X, self.int(ds::BOSS_X) - BOSS_STEP);
                if self.int(ds::BOSS_X) < (-LEFT_TURN_MARGIN) {
                    self.put_word(ds::BOSS_X, LEFT_TURN_MARGIN);
                    self.put_word(ds::TURN_PHASE4, 1);
                    self.put_word(ds::BOSS_FACES_LEFT4, 0);
                }
            }
            self.put_word(ds::WALK_PHASE4, self.word(ds::WALK_PHASE4) + 1);
            if self.word(ds::WALK_PHASE4) == WALK_FRAMES {
                self.put_word(ds::WALK_PHASE4, 0);
            }
        }
        if self.word(ds::TURN_PHASE4) != 0 {
            self.queue_sprite(
                0,
                self.int(ds::BOSS_X),
                self.word(ds::BOSS_Y4) as i16 as i32,
                TURN_FRAME,
                0,
            );
            self.put_word(ds::TURN_PHASE4, self.word(ds::TURN_PHASE4) + 1);
            self.put_word(ds::TURN_PHASE4, self.word(ds::TURN_PHASE4) & TURN_MASK);
        } else {
            y = 0;
            if self.int(ds::BOSS_X) > CENTER_LEFT && self.int(ds::BOSS_X) < CENTER_RIGHT {
                sprite = CENTER_FRAME;
            } else {
                y = OUTER_Y;
                sprite = OUTER_FRAME;
            }
            offset = self.word(ds::WALK_PHASE4);
            offset = (offset << 3) as u16 as i32;
            offset = (offset + (self.word(ds::WALK_PHASE4) << 2)) as u16 as i32;
            if self.word(ds::BOSS_FACES_LEFT4) == 0 {
                parts = ds::FACING_RIGHT + 2 * offset;
            } else {
                parts = ds::FACING_LEFT + 2 * offset;
            }
            self.queue_sprite(
                0,
                (self.int(ds::BOSS_X) + self.int(parts + 2 * PART_ONE_X)) as i16 as i32,
                (self.word(ds::BOSS_Y4) + self.int(parts + 2 * PART_ONE_Y)) as i16 as i32,
                self.int(parts + 2 * PART_ONE_ID) as u16 as i32,
                self.word(ds::BOSS_FACES_LEFT4),
            );
            self.queue_sprite(
                0,
                (self.int(ds::BOSS_X) + self.int(parts + 2 * PART_TWO_X)) as i16 as i32,
                (self.word(ds::BOSS_Y4) + self.int(parts + 2 * PART_TWO_Y)) as i16 as i32,
                self.int(parts + 2 * PART_TWO_ID) as u16 as i32,
                self.word(ds::BOSS_FACES_LEFT4),
            );
            if self.word(ds::DAMAGE_PHASE4) == 0 && self.word(ds::CHANGE_ROOM) == 0 {
                self.queue_sprite(
                    0,
                    (self.int(ds::BOSS_X) + self.int(parts + 2 * PART_THREE_X)) as i16 as i32,
                    (self.word(ds::BOSS_Y4) + self.int(parts + 2 * PART_THREE_Y)) as i16 as i32,
                    self.int(parts + 2 * PART_THREE_ID) as u16 as i32,
                    self.word(ds::BOSS_FACES_LEFT4),
                );
            } else {
                if self.word(ds::BOSS_FACES_LEFT4) == 0 {
                    self.queue_sprite(
                        0,
                        (self.int(ds::BOSS_X) - HURT_LEFT) as i16 as i32,
                        (self.word(ds::BOSS_Y4) + HURT_Y) as i16 as i32,
                        HURT_FRAME,
                        0,
                    );
                } else {
                    self.queue_sprite(
                        0,
                        (self.int(ds::BOSS_X) + HURT_RIGHT) as i16 as i32,
                        (self.word(ds::BOSS_Y4) + HURT_Y) as i16 as i32,
                        HURT_FRAME,
                        1,
                    );
                }
                self.put_word(ds::DAMAGE_PHASE4, self.word(ds::DAMAGE_PHASE4) - 1);
            }
            self.queue_sprite(
                0,
                (self.int(ds::BOSS_X) + self.int(parts)) as i16 as i32,
                ((self.word(ds::BOSS_Y4) + y) + self.int(parts + 2)) as i16 as i32,
                sprite,
                self.word(ds::BOSS_FACES_LEFT4),
            );
        }
    }

    fn trampoline_level4(&self) {
        let mut pair: i32;
        if self.word(ds::SPRING_PHASE4) == 0
            && self.int(ds::PLAYER_X) > SPRING_LEFT
            && self.int(ds::PLAYER_X) < SPRING_RIGHT
            && self.int(ds::PLAYER_Y) == ARENA_FLOOR
            && self.word(ds::DEATH_PHASE) == 0
        {
            self.put_word(ds::SPRING_PHASE4, 1);
            self.put_word(ds::LAUNCHED, 1);
            self.put_word(ds::JUMP_POWER, SPRING_POWER);
        }
        pair = self.word(ds::SPRING_PHASE4) as i16 as i32;
        pair = (pair << 1) as i16 as i32;
        self.queue_sprite(
            0,
            SPRING_X,
            self.int(ds::JUMP_FRAMES + 2 * pair),
            (self.int(ds::JUMP_FRAMES + 2 * (pair + 1))) as u16 as i32,
            0,
        );
        if self.word(ds::SPRING_PHASE4) != 0 {
            self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - SPRING_RISE);
            self.put_word(ds::SPRING_PHASE4, self.word(ds::SPRING_PHASE4) + 1);
            self.put_word(
                ds::SPRING_PHASE4,
                self.word(ds::SPRING_PHASE4) & SPRING_MASK,
            );
        }
    }

    fn reset_stage_level4(&self) {
        self.put_word(ds::BLINK_TIME, READY_TICKS);
        self.put_word(ds::CHANGE_ROOM, FIGHTING);
        self.put_word(ds::STAGE_RESET_WORD, 0);
        self.put_word(ds::ROOM_NUMBER, 0);
        self.put_word(ds::SHIELD_PHASE, 0);
        self.put_word(ds::SHIELD_TICKS, RETURN_SHIELD);
        self.put_word(ds::PLAYER_X, SPAWN_X);
        self.put_word(ds::PLAYER_Y, -ENTRY_HEIGHT);
        self.put_word(ds::PLAYER_FACES_LEFT, 0);
        self.put_word(ds::WALK_PHASE, 0);
        self.put_word(ds::RESPAWN_RESET_FIRST, 0);
        self.put_word(ds::RESPAWN_RESET_SECOND, 0);
        self.put_word(ds::LAUNCHED, 0);
        self.put_word(ds::CLIMBING, 0);
        self.put_word(ds::STRONG_CLUB, 0);
        self.put_word(ds::ATTACK_FRAMES, 0);
        self.put_word(ds::GHOST_PHASE, 0);
        self.put_word(ds::DEATH_PHASE, 0);
        self.put_word(ds::RIDE_OR_ENTRY_TIMER, ENTRY_TICKS);
        self.put_word(ds::BOSS_BAR4, BAR_FULL);
        self.put_word(ds::DAMAGE_PHASE4, 0);
        self.put_word(ds::TURN_PHASE4, 0);
        self.put_word(ds::WALK_PHASE4, 0);
        self.put_word(ds::BOSS_FACES_LEFT4, 0);
        self.put_word(ds::SPRING_PHASE4, 0);
        self.put_word(ds::BOSS_X, BOSS_START_X);
        self.put_word(ds::BOSS_Y4, BOSS_START_Y);
    }

    // Only hits on the exposed side shorten the boss bar.
    pub(super) async fn level4(&self) {
        let mut back_page_index: i32;
        let mut screen: i32;
        self.show_level_number(STAGE_FOUR).await;
        self.load_image(ds::SECOND_ARENA_NAME, ds::PAGE3, 0);
        if self.byte(ds::VGA) != 0 {
            self.put_byte(ds::ARENA_PALETTE_RED, ARENA_RED);
            self.put_byte(ds::ARENA_PALETTE_GREEN, 0);
            self.put_byte(ds::ARENA_PALETTE_BLUE, ARENA_BLUE);
        }
        self.put_word(ds::SPRITE_BASE, self.word(ds::CHARSET_INDEX));
        self.put_word(
            ds::NEXT_SPRITE,
            self.word(ds::SPRITE_BASE)
                + self.load_sprites(self.word(ds::SPRITE_BASE), ds::SPRITE_FILE4, 0),
        );
        self.init_sprite_tables();
        self.cache_mirror(MIRROR_BODY);
        self.cache_mirror(MIRROR_HEAD);
        self.cache_mirror(MIRROR_BODY_LOW);
        self.cache_mirror(MIRROR_BODY_HIGH);
        self.cache_mirror(MIRROR_WALK_A);
        self.cache_mirror(MIRROR_WALK_B);
        self.cache_mirror(MIRROR_WALK_C);
        self.cache_mirror(MIRROR_WALK_D);
        self.cache_mirror(MIRROR_WALK_E);
        self.cache_mirror(MIRROR_WALK_F);
        self.cache_mirror(MIRROR_WALK_G);
        self.cache_mirror(MIRROR_WALK_H);
        self.cache_mirror(MIRROR_WALK_I);
        self.cache_mirror(MIRROR_WALK_J);
        self.copy_page(ds::PAGE3, ds::PAGE2, COPY_PLAIN).await;
        self.copy_page(ds::PAGE2, ds::PAGE1, COPY_PLAIN).await;
        self.copy_page(ds::PAGE1, ds::PAGE0, COPY_FADE).await;
        self.play_song(0, SONG_BOSS).await;
        self.reset_stage_level4();
        back_page_index = 0;
        self.put_word(ds::CHANGE_ROOM, FIGHTING);
        self.invalidate_screen();
        self.draw_arena();
        while self.word(ds::CHANGE_ROOM) == 0 && self.int(ds::LIVES) >= 0 {
            if self.word(ds::ATTACK_FRAMES) == HIT_FRAME && self.int(ds::PLAYER_Y) > CONTACT_Y {
                if self.word(ds::PLAYER_FACES_LEFT) == 0
                    && self.word(ds::BOSS_FACES_LEFT4) == 0
                    && (self.int(ds::PLAYER_X) + CLUB_REACH) > (self.int(ds::BOSS_X) - LEFT_EDGE)
                    && (self.int(ds::BOSS_X) - LEFT_TARGET) > self.int(ds::PLAYER_X)
                {
                    self.put_word(ds::DAMAGE_PHASE4, DAMAGE_TICKS);
                }
                if self.word(ds::PLAYER_FACES_LEFT) != 0
                    && self.word(ds::BOSS_FACES_LEFT4) != 0
                    && (self.int(ds::PLAYER_X) + CLUB_REACH) > (self.int(ds::BOSS_X) + RIGHT_EDGE)
                    && (self.int(ds::BOSS_X) + RIGHT_TARGET) > self.int(ds::PLAYER_X)
                {
                    self.put_word(ds::DAMAGE_PHASE4, DAMAGE_TICKS);
                }
                if self.word(ds::DAMAGE_PHASE4) == DAMAGE_TICKS {
                    self.club_effect();
                    if self.word(ds::BOSS_BAR4) > BAR_EMPTY {
                        self.put_word(ds::BOSS_BAR4, self.word(ds::BOSS_BAR4) - BAR_STEP);
                        if self.word(ds::BOSS_BAR4) < BAR_EMPTY {
                            self.put_word(ds::BOSS_BAR4, BAR_EMPTY);
                        }
                        self.paint_rect(
                            self.word(ds::BOSS_BAR4) as i16 as i32,
                            0,
                            1,
                            BAR_HEIGHT,
                            0,
                            ds::PAGE2,
                        );
                        self.refresh_hud();
                    }
                }
            }
            {}
            if self.word(ds::DEATH_PHASE) == 0
                && self.word(ds::SHIELD_TICKS) == 0
                && self.int(ds::PLAYER_Y) > CONTACT_Y
            {
                if self.word(ds::BOSS_FACES_LEFT4) == 0 {
                    if (self.int(ds::BOSS_X) - CONTACT_LEFT) < self.int(ds::PLAYER_X)
                        && (self.int(ds::BOSS_X) + CONTACT_RIGHT) > self.int(ds::PLAYER_X)
                    {
                        self.put_word(ds::GHOST_PHASE, 1);
                        self.put_word(ds::DEATH_PHASE, 1);
                    }
                } else {
                    if (self.int(ds::BOSS_X) - REVERSE_LEFT) < self.int(ds::PLAYER_X)
                        && (self.int(ds::BOSS_X) + REVERSE_RIGHT) > self.int(ds::PLAYER_X)
                    {
                        self.put_word(ds::GHOST_PHASE, 1);
                        self.put_word(ds::DEATH_PHASE, 1);
                    }
                }
            }
            self.move_boss();
            self.trampoline_level4();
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
            self.arena_movement();
            self.arena_collision();
            if self.int(ds::LIVES) >= 0 && self.word(ds::RIDE_OR_ENTRY_TIMER) == 0 {
                self.arena_player();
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
            self.present_frame(screen).await;
            if self.int(ds::PLAYER_X) < ARENA_LEFT {
                self.put_word(ds::PLAYER_X, ARENA_LEFT);
            }
            if self.int(ds::PLAYER_X) > ARENA_RIGHT {
                self.put_word(ds::PLAYER_X, ARENA_RIGHT);
            }
            self.pace_frame(FRAME_DELAY).await;
            if self.word(ds::BOSS_BAR4) != BAR_EMPTY {
                continue;
            }
            self.put_word(ds::CHANGE_ROOM, WAIT_FOR_RIDE);
        }
        if self.int(ds::PLAYER_X) > VICTORY_RIGHT {
            self.put_word(ds::PLAYER_X, VICTORY_RIGHT);
        }
        if self.int(ds::PLAYER_X) < VICTORY_LEFT {
            self.put_word(ds::PLAYER_X, VICTORY_LEFT);
        }
        if self.word(ds::CHANGE_ROOM) != 0 {
            self.put_word(ds::PLAYER_Y, ARENA_FLOOR);
            self.put_word(ds::PLAYER_FACES_LEFT, 0);
            while self.word(ds::CHANGE_ROOM) < RIDE_DONE {
                self.move_boss();
                if self.word(ds::CHANGE_ROOM) == WAIT_FOR_RIDE
                    && (self.int(ds::BOSS_X) - BOARD_BACK) < self.int(ds::PLAYER_X)
                    && (self.int(ds::BOSS_X) - BOARD_FRONT) > self.int(ds::PLAYER_X)
                    && self.word(ds::BOSS_FACES_LEFT4) == 0
                {
                    self.put_word(ds::CHANGE_ROOM, BOARDING);
                }
                if self.word(ds::CHANGE_ROOM) == WAIT_FOR_RIDE {
                    self.queue_sprite(
                        0,
                        self.int(ds::PLAYER_X),
                        self.int(ds::PLAYER_Y),
                        ARENA_IDLE,
                        0,
                    );
                }
                if self.word(ds::CHANGE_ROOM) == BOARDING {
                    if self.int(ds::PLAYER_Y) > RIDE_Y {
                        self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - BOARD_STEP);
                        self.queue_sprite(
                            0,
                            self.int(ds::PLAYER_X),
                            self.int(ds::PLAYER_Y),
                            ARENA_AIR,
                            0,
                        );
                    } else {
                        self.put_word(ds::PLAYER_Y, RIDE_Y);
                        self.put_word(ds::CHANGE_ROOM, RIDING);
                    }
                }
                if self.word(ds::CHANGE_ROOM) == RIDING {
                    self.queue_sprite(
                        0,
                        (self.int(ds::BOSS_X) - RIDING_X_OFFSET) as i16 as i32,
                        RIDE_Y,
                        RIDING_FRAME,
                        0,
                    );
                    if self.int(ds::BOSS_X) > EXIT_X {
                        self.put_word(ds::CHANGE_ROOM, RIDE_DONE);
                    }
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
                self.present_frame(screen).await;
                self.wait_ticks(FRAME_DELAY).await;
            }
            self.finish_room(back_page_index).await;
            self.tally_stage_bonus(STAGE_BONUS, STAGE_FOUR).await;
        } else {
            self.finish_room(back_page_index).await;
        }
    }
}
