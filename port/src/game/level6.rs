//! Final boss. Stamped attack parts and collision windows advance together.
use super::*;
const STAGE_SIX: i32 = 6;
const SPRING_LEFT: i32 = 99;
const SPRING_RIGHT: i32 = 125;
const SPRING_POWER: i32 = 70;
const SPRING_X: i32 = 110;
const ATTACK_MASK: i32 = 31;
const ATTACK_RESTART: i32 = 7;
const ATTACK_DELAY: i32 = 15;
const ATTACK_END: i32 = 21;
const LEFT_PART_X: i32 = 80;
const RIGHT_PART_X: i32 = 208;
const PART_Y: i32 = 7;
const FIRST_ATTACK: i32 = 16;
const RIGHT_PART_BASE: i32 = 3;
const FIRST_STRIKE: i32 = 17;
const UPPER_RIGHT: i32 = 180;
const UPPER_LEFT: i32 = 120;
const UPPER_Y: i32 = 40;
const COLUMN_LEFT: i32 = 100;
const COLUMN_RIGHT: i32 = 130;
const SECOND_STRIKE: i32 = 18;
const LOWER_TOP: i32 = 120;
const LOWER_BOTTOM: i32 = 130;
const LOWER_LEFT: i32 = 92;
const LOWER_RIGHT: i32 = 150;
const TARGET_Y: i32 = 50;
const TARGET_X: i32 = 182;
const HIT_PHASE: i32 = 19;
const HIT_PART: i32 = 6;
const SPAWN_X: i32 = 60;
const THIRD_PART: i32 = 2;
const FOURTH_PART: i32 = 3;
const PART_COUNT: i32 = 7;
const DEFEATED_PART: i32 = 2;
const VICTORY_X: i32 = 213;
const VICTORY_SHAPE: i32 = 49;
const VICTORY_TICKS: i32 = 30;
const LANDING_Y: i32 = 160;
const FALL_STEP: i32 = 4;
const VICTORY_FLOOR: i32 = 167;
const VICTORY_BASE: i32 = 52;
const VICTORY_FRAMES: i32 = 4;

impl Game {
    fn trampoline_level6(&self) {
        let mut pair: i32;
        if self.word(ds::SPRING_PHASE6) == 0
            && self.int(ds::PLAYER_X) > SPRING_LEFT
            && self.int(ds::PLAYER_X) < SPRING_RIGHT
            && self.int(ds::PLAYER_Y) == ARENA_FLOOR
            && self.word(ds::DEATH_PHASE) == 0
        {
            self.put_word(ds::SPRING_PHASE6, 1);
            self.put_word(ds::LAUNCHED, 1);
            self.put_word(ds::JUMP_POWER, SPRING_POWER);
        }
        pair = self.word(ds::SPRING_PHASE6) as i16 as i32;
        pair = (pair << 1) as i16 as i32;
        self.queue_sprite(
            0,
            SPRING_X,
            self.int(ds::SPRING_FRAMES + 2 * pair),
            (self.int(ds::SPRING_FRAMES + 2 * (pair + 1))) as u16 as i32,
            0,
        );
        if self.word(ds::SPRING_PHASE6) != 0 {
            self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - SPRING_RISE);
            self.put_word(ds::SPRING_PHASE6, self.word(ds::SPRING_PHASE6) + 1);
            self.put_word(
                ds::SPRING_PHASE6,
                self.word(ds::SPRING_PHASE6) & SPRING_MASK,
            );
        }
    }

    // The two stamped parts change together. Test their damaging frames
    // separately from the short interval when a club swing can hit the boss.
    fn update_boss_attack(&self) {
        self.put_word(ds::ATTACK_PHASE6, self.int(ds::ATTACK_PHASE6) + 1);
        self.put_word(ds::ATTACK_PHASE6, self.int(ds::ATTACK_PHASE6) & ATTACK_MASK);
        if self.int(ds::ATTACK_PHASE6) == 0 {
            self.put_word(ds::ATTACK_PHASE6, ATTACK_RESTART);
        }
        if self.int(ds::ATTACK_PHASE6) > ATTACK_DELAY && self.int(ds::ATTACK_PHASE6) < ATTACK_END {
            self.stamp_sprite(
                LEFT_PART_X,
                PART_Y,
                (self.word(ds::ELEMENT_BASE)
                    + self.int(ds::BOSS_FRAMES + 2 * (self.int(ds::ATTACK_PHASE6) - FIRST_ATTACK)))
                    as u16 as i32,
                0,
                ds::PAGE2,
            );
            self.stamp_sprite(
                RIGHT_PART_X,
                PART_Y,
                ((self.word(ds::ELEMENT_BASE)
                    + self.int(ds::BOSS_FRAMES + 2 * (self.int(ds::ATTACK_PHASE6) - FIRST_ATTACK)))
                    + RIGHT_PART_BASE) as u16 as i32,
                0,
                ds::PAGE2,
            );
            self.refresh_arena();
            if self.int(ds::ATTACK_PHASE6) == FIRST_STRIKE
                && self.word(ds::DEATH_PHASE) == 0
                && self.word(ds::SHIELD_TICKS) == 0
            {
                if self.int(ds::PLAYER_X) < UPPER_RIGHT
                    && self.int(ds::PLAYER_X) > UPPER_LEFT
                    && self.int(ds::PLAYER_Y) < UPPER_Y
                {
                    self.put_word(ds::GHOST_PHASE, 1);
                    self.put_word(ds::DEATH_PHASE, 1);
                }
                if self.int(ds::PLAYER_X) > COLUMN_LEFT && self.int(ds::PLAYER_X) < COLUMN_RIGHT {
                    self.put_word(ds::GHOST_PHASE, 1);
                    self.put_word(ds::DEATH_PHASE, 1);
                }
            }
            if self.int(ds::ATTACK_PHASE6) == SECOND_STRIKE
                && self.word(ds::DEATH_PHASE) == 0
                && self.word(ds::SHIELD_TICKS) == 0
                && self.int(ds::PLAYER_Y) > LOWER_TOP
                && self.int(ds::PLAYER_Y) < LOWER_BOTTOM
                && self.int(ds::PLAYER_X) > LOWER_LEFT
                && self.int(ds::PLAYER_X) < LOWER_RIGHT
            {
                self.put_word(ds::GHOST_PHASE, 1);
                self.put_word(ds::DEATH_PHASE, 1);
            }
        } else if self.word(ds::ATTACK_FRAMES) == HIT_FRAME
            && self.int(ds::PLAYER_Y) < TARGET_Y
            && self.int(ds::PLAYER_X) > TARGET_X
        {
            self.club_effect();
            self.put_word(ds::ATTACK_PHASE6, HIT_PHASE);
            self.stamp_sprite(
                LEFT_PART_X,
                PART_Y,
                self.word(ds::ELEMENT_BASE),
                0,
                ds::PAGE2,
            );
            self.stamp_sprite(
                RIGHT_PART_X,
                PART_Y,
                (self.word(ds::ELEMENT_BASE) + HIT_PART) as u16 as i32,
                0,
                ds::PAGE2,
            );
            self.refresh_arena();
            if self.word(ds::BOSS_BAR6) > BAR_EMPTY {
                self.put_word(ds::BOSS_BAR6, self.word(ds::BOSS_BAR6) - BAR_STEP);
                if self.word(ds::BOSS_BAR6) < BAR_EMPTY {
                    self.put_word(ds::BOSS_BAR6, BAR_EMPTY);
                }
                self.paint_rect(
                    self.word(ds::BOSS_BAR6) as i16 as i32,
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

    fn reset_stage_level6(&self) {
        self.put_word(ds::BLINK_TIME, READY_TICKS);
        self.put_word(ds::CHANGE_ROOM, 0);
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
        self.put_word(ds::BOSS_BAR6, BAR_FULL);
        self.put_word(ds::DAMAGE_PHASE6, 0);
        self.put_word(ds::ATTACK_PHASE6, 0);
        self.put_word(ds::WALK_PHASE6, 0);
        self.put_word(ds::SPRING_PHASE6, 0);
        self.put_word(ds::BOSS_START_X6, BOSS_START_X);
        self.put_word(ds::BOSS_START_Y6, BOSS_START_Y);
    }

    pub(super) async fn level6(&self) {
        let mut victory_frame: i32;
        let mut back_page_index: i32;
        let mut screen: i32;
        self.show_level_number(STAGE_SIX).await;
        self.load_image(ds::THIRD_ARENA_NAME, ds::PAGE3, 0);
        self.put_word(ds::SPRITE_BASE, self.word(ds::CHARSET_INDEX));
        self.put_word(
            ds::ELEMENT_BASE,
            self.word(ds::SPRITE_BASE)
                + self.load_sprites(self.word(ds::SPRITE_BASE), ds::SPRITE_FILE6, 0),
        );
        self.load_sprites(self.word(ds::ELEMENT_BASE), ds::BOSS_PART_FILE1, 1);
        self.load_sprites(
            (self.word(ds::ELEMENT_BASE) + 1) as u16 as i32,
            ds::BOSS_PART_FILE2,
            1,
        );
        self.load_sprites(
            (self.word(ds::ELEMENT_BASE) + THIRD_PART) as u16 as i32,
            ds::BOSS_PART_FILE3,
            1,
        );
        self.load_sprites(
            (self.word(ds::ELEMENT_BASE) + FOURTH_PART) as u16 as i32,
            ds::BOSS_PART_FILE4,
            1,
        );
        self.put_word(ds::NEXT_SPRITE, self.word(ds::ELEMENT_BASE) + PART_COUNT);
        self.init_sprite_tables();
        self.copy_page(ds::PAGE3, ds::PAGE2, COPY_PLAIN).await;
        self.put_word(ds::ATTACK_PHASE6, ATTACK_DELAY);
        self.update_boss_attack();
        self.copy_page(ds::PAGE2, ds::PAGE1, COPY_PLAIN).await;
        self.copy_page(ds::PAGE1, ds::PAGE0, COPY_FADE).await;
        self.play_song(0, SONG_BOSS).await;
        self.reset_stage_level6();
        back_page_index = 0;
        self.put_word(ds::CHANGE_ROOM, 0);
        self.invalidate_screen();
        self.draw_arena();
        while self.word(ds::CHANGE_ROOM) == 0 && self.int(ds::LIVES) >= 0 {
            self.trampoline_level6();
            self.update_boss_attack();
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
            if self.word(ds::BOSS_BAR6) != BAR_EMPTY {
                continue;
            }
            self.put_word(ds::CHANGE_ROOM, 1);
        }
        if self.word(ds::CHANGE_ROOM) != 0 {
            victory_frame = 0;
            self.stamp_sprite(
                LEFT_PART_X,
                PART_Y,
                (self.word(ds::ELEMENT_BASE) + DEFEATED_PART) as u16 as i32,
                0,
                ds::PAGE2,
            );
            self.refresh_arena();
            self.draw_sprite(
                VICTORY_X,
                PART_Y,
                (self.word(ds::SPRITE_BASE) + VICTORY_SHAPE) as u16 as i32,
                0,
                ds::PAGE2,
            );
            while self.word(ds::CHANGE_ROOM) < VICTORY_TICKS {
                if self.int(ds::PLAYER_Y) < LANDING_Y {
                    self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) + FALL_STEP);
                    self.queue_sprite(
                        0,
                        self.int(ds::PLAYER_X),
                        self.int(ds::PLAYER_Y),
                        ARENA_AIR,
                        self.word(ds::PLAYER_FACES_LEFT),
                    );
                } else {
                    self.put_word(ds::CHANGE_ROOM, self.word(ds::CHANGE_ROOM) + 1);
                    self.queue_sprite(0, self.int(ds::PLAYER_X), VICTORY_FLOOR, ARENA_IDLE, 0);
                }
                self.queue_sprite(
                    0,
                    RIGHT_PART_X,
                    PART_Y,
                    (victory_frame + VICTORY_BASE) as u16 as i32,
                    0,
                );
                victory_frame = (victory_frame + 1) as u16 as i32;
                if victory_frame == VICTORY_FRAMES {
                    victory_frame = 0;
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
            self.tally_stage_bonus(STAGE_BONUS, STAGE_SIX).await;
        } else {
            self.finish_room(back_page_index).await;
        }
    }
}
