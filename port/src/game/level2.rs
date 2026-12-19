//! First boss arena, its enemy slots, and the movement and collision routines shared by the three bosses.
use super::*;
const STAGE_TWO: i32 = 2;
const SLOT_STATE: i32 = 0;
const SLOT_DIRECTION: i32 = 1;
const SLOT_X: i32 = 2;
const SLOT_PHASE: i32 = 3;
const SLOT_WORDS: i32 = 4;
const SLOT_FREE: i32 = 0;
const SLOT_WALKING: i32 = 1;
const SLOT_HIT: i32 = 2;
const COUNT_DIGITS: i32 = 2;
const HUD_INK: i32 = 15;
const HUD_PAPER: i32 = 9;
const COUNT_X: i32 = 48;
const COUNT_Y: i32 = 8;
const GHOST_BASE: i32 = 17;
const ARENA_LOW_TIME: i32 = 30;
const ARENA_TIME_BONUS: i32 = 10;
const ENTRY_SPRITE: i32 = 49;
const ENTRY_STEP: i32 = 4;
const ARENA_JUMP: i32 = 17;
const SHIELD_BASE: i32 = 27;
const DAMAGE_X: i32 = 136;
const DAMAGE_LOW_Y: i32 = 170;
const DAMAGE_LOW: i32 = 39;
const DAMAGE_HIGH_Y: i32 = 168;
const DAMAGE_HIGH: i32 = 40;
const DAMAGE_END: i32 = 3;
const WOUNDED_BAR: i32 = 290;
const REST_X: i32 = 137;
const REST_Y: i32 = 177;
const REST_FRAME: i32 = 38;
const POSE_WORDS: i32 = 6;
const FIRST_Y: i32 = 1;
const FIRST_ID: i32 = 2;
const SECOND_X: i32 = 3;
const SECOND_Y: i32 = 4;
const SECOND_ID: i32 = 5;
const ATTACK_END: i32 = 6;
const POSE_X: i32 = 134;
const POSE_Y: i32 = 50;
const IDLE_FRAME: i32 = 35;
const ACTIVE_SLOT_WORDS: i32 = 16;
const SPAWN_ROLL: i32 = 100;
const SPAWN_SPLIT: i32 = 50;
const RIGHT_SPAWN: i32 = 360;
const LEFT_SPAWN_MARGIN: i32 = 40;
const ENEMY_FRAMES: i32 = 4;
const SPAWN_JITTER: i32 = 10;
const SPAWN_BASE: i32 = 30;
const ENEMY_FRAME_MASK: i32 = 3;
const WALK_LEFT: i32 = 45;
const ENEMY_STEP: i32 = 4;
const LEFT_MARGIN: i32 = 100;
const WALK_RIGHT: i32 = 41;
const RIGHT_BOUND: i32 = 400;
const ENEMY_Y: i32 = 164;
const REACH_RIGHT: i32 = 40;
const REACH_MIN: i32 = 3;
const ENEMY_CONTACT_Y: i32 = 10;
const REACH_LEFT: i32 = 36;
const ENEMY_CONTACT_X: i32 = 30;
const HIT_LEFT: i32 = 42;
const RECOIL_STEP: i32 = 16;
const HIT_RIGHT: i32 = 46;
const SPAWN_X: i32 = 60;
const FIRST_BLINK: i32 = 40;
const RESERVED_SLOTS: i32 = 7;
const BACKDROP_X: i32 = 144;
const BACKDROP_Y: i32 = 15;
const HEAD_X: i32 = 151;
const HEAD_Y: i32 = 21;
const HEAD_SHAPE: i32 = 29;
const IDLE_SHAPE: i32 = 34;
const REST_SHAPE: i32 = 37;
const BLINK_DELAY: i32 = 49;
const BLINK_CLOSED: i32 = 52;
const BLINK_REOPEN: i32 = 53;
const EYE_PRIORITY: i32 = 4;
const EYE_X: i32 = 155;
const EYE_Y: i32 = 39;
const EYE_HALF: i32 = 33;
const BLINK_CLOSING: i32 = 51;
const BLINK_END: i32 = 54;
const EYE_SHUT: i32 = 34;
const BLINK_RANGE: i32 = 30;
const BLINK_MIN: i32 = 20;
const STRIKE_MIN_X: i32 = 96;
const STRIKE_MAX_X: i32 = 129;
const CONTACT_X: i32 = 120;
const PUSH_BACK: i32 = 20;
const VICTORY_TICKS: i32 = 18;
const UPPER_LEFT_X: i32 = 160;
const UPPER_Y: i32 = 17;
const VICTORY_A_TL: i32 = 51;
const UPPER_RIGHT_X: i32 = 224;
const VICTORY_A_TR: i32 = 52;
const LOWER_A_LEFT: i32 = 164;
const LOWER_Y: i32 = 79;
const VICTORY_A_BL: i32 = 53;
const LOWER_A_RIGHT: i32 = 228;
const VICTORY_A_BR: i32 = 54;
const VICTORY_PRIORITY: i32 = 15;
const VICTORY_B_TL: i32 = 55;
const VICTORY_B_TR: i32 = 56;
const LOWER_B_LEFT: i32 = 165;
const VICTORY_B_BL: i32 = 57;
const LOWER_B_RIGHT: i32 = 229;
const VICTORY_B_BR: i32 = 58;
const VICTORY_DELAY: i32 = 15;

impl Game {
    pub(super) fn draw_arena(&self) {
        let mut pad: i32;
        let mut len: i32;
        let number = SCRATCH_NUMBER;
        let digits = SCRATCH_DIGITS;
        let x: i32;
        let y: i32;
        self.format_number(number, self.int(ds::LIVES));
        len = 0;
        while self.signed_byte(number + len) != 0 {
            len = (len + 1) as u16 as i32;
        }
        pad = 0;
        while pad < (COUNT_DIGITS - len) {
            self.put_byte(
                digits + {
                    let old = pad;
                    pad = (pad + 1) as u16 as i32;
                    old
                },
                i32::from(b'0'),
            );
        }
        self.put_byte(digits + pad, 0);
        self.append_string(digits, number);
        x = HUD_INK;
        y = HUD_PAPER;
        self.draw_opaque_text(COUNT_X, COUNT_Y, digits, x, y, 0, ds::PAGE2);
        self.refresh_hud();
    }

    fn lose_life_level2(&self) {
        let mut sprite: i32;
        if self.word(ds::DEATH_PHASE) == 1 {
            self.put_word(ds::GHOST_X, self.int(ds::PLAYER_X));
            self.put_word(ds::GHOST_Y, self.int(ds::PLAYER_Y));
        }
        if self.word(ds::DEATH_PHASE) < DEATH_FRAMES {
            sprite =
                (self.word(ds::DEATH_FRAMES + 2 * (self.word(ds::DEATH_PHASE) - 1))) as u16 as i32;
            self.queue_sprite(
                1,
                (self.int(ds::PLAYER_X) - DEATH_X_OFFSET) as i16 as i32,
                self.int(ds::PLAYER_Y),
                sprite,
                0,
            );
            self.put_word(ds::DEATH_PHASE, self.word(ds::DEATH_PHASE) + 1);
        } else {
            if self.word(ds::GHOST_PHASE) != 0 {
                sprite = self.word(ds::GHOST_PHASE);
                sprite = (sprite & 1) as u16 as i32;
                sprite = (sprite + GHOST_BASE) as u16 as i32;
                self.put_word(ds::GHOST_PHASE, self.word(ds::GHOST_PHASE) + 1);
                self.put_word(ds::GHOST_Y, self.int(ds::GHOST_Y) - GHOST_STEP);
                self.queue_sprite(1, self.int(ds::GHOST_X), self.int(ds::GHOST_Y), sprite, 0);
                if self.int(ds::FIRE_PRESSED) != 0 {
                    self.put_word(ds::GHOST_Y, -1);
                }
                if self.int(ds::GHOST_Y) > 0 {
                    return;
                }
            }
            self.put_word(ds::GHOST_PHASE, 0);
            self.put_word(ds::PLAYER_X, self.int(ds::SAVED_X));
            self.put_word(ds::PLAYER_Y, self.int(ds::SAVED_Y));
            self.put_word(ds::SHIELD_TICKS, RETURN_SHIELD);
            self.put_word(ds::PLAYER_FACES_LEFT, 0);
            self.put_word(ds::WALK_PHASE, 0);
            self.put_word(ds::RESPAWN_RESET_FIRST, 0);
            self.put_word(ds::RESPAWN_RESET_SECOND, 0);
            self.put_word(ds::LAUNCHED, 0);
            self.put_word(ds::STRONG_CLUB, 0);
            self.put_word(ds::ATTACK_FRAMES, 0);
            self.put_word(ds::GHOST_PHASE, 0);
            self.put_word(ds::DEATH_PHASE, 0);
            self.put_word(ds::LIVES, self.int(ds::LIVES) - 1);
            if self.int(ds::LIVES) >= 0 {
                self.draw_arena();
            }
            if self.word(ds::REMAINING) < ARENA_LOW_TIME {
                self.put_word(ds::REMAINING, self.word(ds::REMAINING) + ARENA_TIME_BONUS);
            }
            self.put_word(ds::CLOCK_FRAMES, 0);
        }
    }

    // All three boss arenas use this movement path. The entry counter drops the
    // player into the ring before normal jumping and attack logic starts.
    pub(super) fn arena_movement(&self) {
        let mut step: i32;
        let mut airborne: i32;
        let mut sprite: i32;
        airborne = 0;
        if self.int(ds::LIVES) < 0 {
            return;
        }
        if self.word(ds::RIDE_OR_ENTRY_TIMER) != 0 {
            self.queue_sprite(
                1,
                (self.int(ds::PLAYER_X) + (self.word(ds::RIDE_OR_ENTRY_TIMER) & 1)) as i16 as i32,
                self.int(ds::PLAYER_Y),
                ENTRY_SPRITE,
                0,
            );
            self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) + ENTRY_STEP);
            self.put_word(
                ds::RIDE_OR_ENTRY_TIMER,
                self.word(ds::RIDE_OR_ENTRY_TIMER) - 1,
            );
            return;
        }
        if self.word(ds::DEATH_PHASE) != 0 {
            self.lose_life_level2();
            return;
        }
        sprite = 1;
        self.put_word(ds::DY_PLAYER, 0);
        self.put_word(ds::DX_PLAYER, 0);
        step = 0;
        if self.word(ds::LAUNCHED) == 0 && self.int(ds::PLAYER_Y) < ARENA_FLOOR {
            airborne = 1;
            sprite = ARENA_AIR;
            loop {
                self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) + 1);
                step = (step + 1) as u16 as i32;
                if !(step < FALL_LIMIT_PER_FRAME && self.int(ds::PLAYER_Y) < ARENA_FLOOR) {
                    break;
                }
            }
        }
        if self.word(ds::MOVE_LEFT) != 0 && self.word(ds::ATTACK_FRAMES) == 0 {
            step = AIR_STEP;
            if airborne == 0 && self.word(ds::LAUNCHED) == 0 {
                self.put_word(ds::WALK_PHASE, self.word(ds::WALK_PHASE) + 1);
                if self.word(ds::WALK_PHASE) > LAST_WALK_PHASE {
                    self.put_word(ds::WALK_PHASE, 0);
                }
                sprite = self.word(ds::WALK_FRAMES + 2 * self.word(ds::WALK_PHASE));
                step = self.word(ds::STEPS + 2 * self.word(ds::WALK_PHASE));
                if self.word(ds::PLAYER_FACES_LEFT) == 1 {
                    self.put_word(
                        ds::DX_PLAYER,
                        -self.int(ds::WALK_OFFSETS + 2 * self.word(ds::WALK_PHASE)),
                    );
                }
            }
            if self.word(ds::PLAYER_FACES_LEFT) != 1
                && airborne == 0
                && self.word(ds::LAUNCHED) == 0
            {
                sprite = ARENA_IDLE;
            }
            self.put_word(ds::PLAYER_FACES_LEFT, 1);
            self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) - step);
            if self.word(ds::LAUNCHED) != 0 {
                self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) - JUMP_DRIFT);
            }
        }
        if self.word(ds::MOVE_RIGHT) != 0 && self.word(ds::ATTACK_FRAMES) == 0 {
            step = AIR_STEP;
            if airborne == 0 && self.word(ds::LAUNCHED) == 0 {
                self.put_word(ds::WALK_PHASE, self.word(ds::WALK_PHASE) + 1);
                if self.word(ds::WALK_PHASE) > LAST_WALK_PHASE {
                    self.put_word(ds::WALK_PHASE, 0);
                }
                sprite = self.word(ds::WALK_FRAMES + 2 * self.word(ds::WALK_PHASE));
                step = self.word(ds::STEPS + 2 * self.word(ds::WALK_PHASE));
                if self.word(ds::PLAYER_FACES_LEFT) == 0 {
                    self.put_word(
                        ds::DX_PLAYER,
                        self.int(ds::WALK_OFFSETS + 2 * self.word(ds::WALK_PHASE)),
                    );
                }
            }
            if self.word(ds::PLAYER_FACES_LEFT) != 0
                && airborne == 0
                && self.word(ds::LAUNCHED) == 0
            {
                sprite = ARENA_IDLE;
            }
            self.put_word(ds::PLAYER_FACES_LEFT, 0);
            self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) + step);
            if self.word(ds::LAUNCHED) != 0 {
                self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) + JUMP_DRIFT);
            }
        }
        if self.word(ds::LAUNCHED) != 0 {
            step = 0;
            loop {
                self.put_word(ds::LAUNCHED, self.word(ds::LAUNCHED) + 1);
                step = (step + 1) as u16 as i32;
                if self.word(ds::LAUNCHED) == JUMP_SOUND_TICK
                    && (self.word(ds::JUMP_POWER) & JUMP_MASK) > NORMAL_JUMP
                {
                    self.spring_effect();
                }
                if (self.word(ds::JUMP_POWER) - JUMP_SLOW_ZONE) < self.word(ds::LAUNCHED)
                    && self.word(ds::LAUNCHED) < self.word(ds::JUMP_POWER)
                {
                    self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - 1);
                }
                if (self.word(ds::JUMP_POWER) - JUMP_FAST_ZONE) > self.word(ds::LAUNCHED) {
                    self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - JUMP_RISE);
                }
                if self.word(ds::LAUNCHED) > self.word(ds::JUMP_POWER) {
                    self.put_word(ds::LAUNCHED, 0);
                    airborne = 1;
                }
                if !(self.word(ds::LAUNCHED) != 0 && step < JUMP_SUBSTEPS) {
                    break;
                }
            }
            sprite = ARENA_AIR;
        }
        if airborne == 0 && self.word(ds::LAUNCHED) == 0 && self.word(ds::MOVE_UP) != 0 {
            self.put_word(ds::LAUNCHED, 1);
            self.put_word(ds::JUMP_POWER, ARENA_JUMP);
        }
        if self.word(ds::ATTACK_FRAMES) != 0 {
            step = ATTACK_TICKS;
            step = (step - self.word(ds::ATTACK_FRAMES)) as u16 as i32;
            if self.word(ds::LAUNCHED) != 0 || airborne != 0 {
                step = (step + AIR_SWING_OFFSET) as u16 as i32;
            }
            step = (step << 1) as u16 as i32;
            sprite = self.word(ds::SWING_FRAMES + 2 * step);
            self.put_word(ds::DY_PLAYER, self.word(ds::SWING_FRAMES + 2 * (step + 1)));
            if self.word(ds::MOVE_LEFT) != 0 {
                self.put_word(ds::PLAYER_FACES_LEFT, 1);
                self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) - AIR_STEP);
            }
            if self.word(ds::MOVE_RIGHT) != 0 {
                self.put_word(ds::PLAYER_FACES_LEFT, 0);
                self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) + AIR_STEP);
            }
        }
        if self.word(ds::LAUNCHED) == 0 && airborne == 0 && self.word(ds::DEATH_PHASE) == 0 {
            self.put_word(ds::SAVED_X, self.int(ds::PLAYER_X));
            self.put_word(ds::SAVED_Y, self.int(ds::PLAYER_Y));
        }
        self.queue_sprite(
            1,
            (self.int(ds::PLAYER_X) + self.int(ds::DX_PLAYER)) as i16 as i32,
            (self.int(ds::PLAYER_Y) + self.int(ds::DY_PLAYER)) as i16 as i32,
            sprite,
            self.word(ds::PLAYER_FACES_LEFT),
        );
    }

    pub(super) fn arena_collision(&self) {
        let mut pos: i32;
        let mut x: i32;
        let sprite: i32;
        let y: i32;
        let back_page_index: i32;
        let offsets = [
            14,
            ((-15) as i16 as i32),
            14,
            20,
            3,
            7,
            14,
            ((-15) as i16 as i32),
            14,
            20,
            9,
            7,
        ];
        if self.int(ds::LIVES) < 0 {
            return;
        }
        self.handle_input();
        if self.word(ds::DEATH_PHASE) != 0 || self.word(ds::RIDE_OR_ENTRY_TIMER) != 0 {
            self.put_word(ds::ATTACK_FRAMES, 0);
            return;
        }
        if self.word(ds::ATTACK_FRAMES) != 0 {
            back_page_index = self.word(ds::PLAYER_FACES_LEFT);
            pos = ATTACK_TICKS;
            pos = (pos - self.word(ds::ATTACK_FRAMES)) as u16 as i32;
            pos = (pos * SWING_STRIDE) as u16 as i32;
            x = (offsets[pos as usize]) as i16 as i32;
            y = (offsets[(pos + 1) as usize]) as u16 as i32;
            sprite = (offsets[(pos + SWING_FRAME) as usize]) as u16 as i32;
            if self.word(ds::PLAYER_FACES_LEFT) != 0 {
                x = (-x) as i16 as i32;
            }
            self.queue_sprite(
                0,
                (self.int(ds::PLAYER_X) + x) as i16 as i32,
                (self.int(ds::PLAYER_Y) + y) as i16 as i32,
                sprite,
                back_page_index,
            );
            self.put_word(ds::ATTACK_FRAMES, self.word(ds::ATTACK_FRAMES) - 1);
        }
    }

    pub(super) fn arena_player(&self) {
        if self.word(ds::SHIELD_TICKS) != 0 && self.word(ds::SHIELD_TICKS) < SHIELD_LIMIT {
            self.put_word(ds::SHIELD_TICKS, self.word(ds::SHIELD_TICKS) - 1);
            self.put_word(ds::SHIELD_PHASE, 1 - self.word(ds::SHIELD_PHASE));
            if self.word(ds::SHIELD_TICKS) > SHIELD_BLINK_TICKS || self.word(ds::SHIELD_PHASE) != 0
            {
                self.queue_sprite(
                    SHIELD_PRIORITY,
                    (self.int(ds::PLAYER_X) - SHIELD_OFFSET_X) as i16 as i32,
                    (self.int(ds::PLAYER_Y) - SHIELD_OFFSET_Y) as i16 as i32,
                    (SHIELD_BASE + self.word(ds::SHIELD_PHASE)) as u16 as i32,
                    0,
                );
            }
        }
    }

    fn damage_boss(&self) {
        if self.word(ds::DAMAGE_PHASE2) != 0 {
            if self.word(ds::DAMAGE_PHASE2) == 1 {
                self.queue_sprite(0, DAMAGE_X, DAMAGE_LOW_Y, DAMAGE_LOW, 0);
            } else {
                self.queue_sprite(0, DAMAGE_X, DAMAGE_HIGH_Y, DAMAGE_HIGH, 0);
            }
            self.put_word(ds::DAMAGE_PHASE2, self.word(ds::DAMAGE_PHASE2) + 1);
            if self.word(ds::DAMAGE_PHASE2) == DAMAGE_END {
                self.put_word(ds::DAMAGE_PHASE2, 0);
                if self.word(ds::BOSS_BAR2) > BAR_EMPTY {
                    self.put_word(ds::BOSS_BAR2, self.word(ds::BOSS_BAR2) - 1);
                    self.paint_rect(
                        self.word(ds::BOSS_BAR2) as i16 as i32,
                        0,
                        0,
                        BAR_HEIGHT,
                        0,
                        ds::PAGE2,
                    );
                    self.paint_rect(
                        self.word(ds::BOSS_BAR2) as i16 as i32,
                        0,
                        0,
                        BAR_HEIGHT,
                        0,
                        ds::PAGE3,
                    );
                    self.refresh_hud();
                }
            }
        } else if self.word(ds::BOSS_BAR2) < WOUNDED_BAR {
            self.queue_sprite(0, DAMAGE_X, DAMAGE_LOW_Y, DAMAGE_LOW, 0);
        } else {
            self.queue_sprite(0, REST_X, REST_Y, REST_FRAME, 0);
        }
    }

    // Each attack pose stores two X, Y and sprite triples. Phase zero draws the
    // resting pose.
    fn animate_boss(&self) {
        let mut pos: i32;
        if {
            pos = self.word(ds::ATTACK_PHASE2);
            pos
        } != 0
        {
            pos = (pos - 1) as u16 as i32;
            pos = (pos * POSE_WORDS) as u16 as i32;
            self.queue_sprite(
                0,
                self.word(ds::BOSS_PARTS + 2 * pos) as i16 as i32,
                (self.word(ds::BOSS_PARTS + 2 * (pos + FIRST_Y))) as i16 as i32,
                self.word(ds::BOSS_PARTS + 2 * (pos + FIRST_ID)),
                0,
            );
            self.queue_sprite(
                0,
                (self.word(ds::BOSS_PARTS + 2 * (pos + SECOND_X))) as i16 as i32,
                (self.word(ds::BOSS_PARTS + 2 * (pos + SECOND_Y))) as i16 as i32,
                self.word(ds::BOSS_PARTS + 2 * (pos + SECOND_ID)),
                0,
            );
            self.put_word(ds::ATTACK_PHASE2, self.word(ds::ATTACK_PHASE2) + 1);
            if self.word(ds::ATTACK_PHASE2) == ATTACK_END {
                self.put_word(ds::ATTACK_PHASE2, 0);
            }
        } else {
            self.queue_sprite(0, POSE_X, POSE_Y, IDLE_FRAME, 0);
        }
    }

    // The arena reserves seven four-word slots. Only the first four take
    // part in this loop. Each stores state, direction, X and animation phase.
    fn move_enemies(&self) {
        let mut slot_offset: i32;
        let mut x: i32;
        let mut sprite: i32;
        if self.word(ds::SPAWN_DELAY2) != 0 {
            self.put_word(ds::SPAWN_DELAY2, self.word(ds::SPAWN_DELAY2) - 1);
        }
        slot_offset = 0;
        while slot_offset < ACTIVE_SLOT_WORDS {
            match self.int(ds::ENEMIES + 2 * (slot_offset + SLOT_STATE)) {
                SLOT_FREE => {
                    if self.word(ds::SPAWN_DELAY2) == 0 {
                        if (self.random() % SPAWN_ROLL) > SPAWN_SPLIT {
                            self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_DIRECTION), 1);
                            self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_X), RIGHT_SPAWN);
                        } else {
                            self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_DIRECTION), 0);
                            self.put_word(
                                ds::ENEMIES + 2 * (slot_offset + SLOT_X),
                                -LEFT_SPAWN_MARGIN,
                            );
                        }
                        self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_STATE), SLOT_WALKING);
                        self.put_word(
                            ds::ENEMIES + 2 * (slot_offset + SLOT_PHASE),
                            self.random() % ENEMY_FRAMES,
                        );
                        self.put_word(
                            ds::SPAWN_DELAY2,
                            (self.random() % SPAWN_JITTER) + SPAWN_BASE,
                        );
                    }
                }
                SLOT_WALKING => {
                    self.put_word(
                        ds::ENEMIES + 2 * (slot_offset + SLOT_PHASE),
                        self.int(ds::ENEMIES + 2 * (slot_offset + SLOT_PHASE)) + 1,
                    );
                    self.put_word(
                        ds::ENEMIES + 2 * (slot_offset + SLOT_PHASE),
                        self.int(ds::ENEMIES + 2 * (slot_offset + SLOT_PHASE)) & ENEMY_FRAME_MASK,
                    );
                    x = self.int(ds::ENEMIES + 2 * (slot_offset + SLOT_X));
                    if self.int(ds::ENEMIES + 2 * (slot_offset + SLOT_DIRECTION)) != 0 {
                        sprite = WALK_LEFT;
                        x = (x - ENEMY_STEP) as i16 as i32;
                        if x < (-LEFT_MARGIN) {
                            self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_STATE), SLOT_FREE);
                        }
                    } else {
                        sprite = WALK_RIGHT;
                        x = (x + ENEMY_STEP) as i16 as i32;
                        if x > RIGHT_BOUND {
                            self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_STATE), SLOT_FREE);
                        }
                    }
                    self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_X), x);
                    sprite = (sprite
                        + self.word(
                            ds::ENEMY_FRAMES
                                + 2 * (self.int(ds::ENEMIES + 2 * (slot_offset + SLOT_PHASE))),
                        )) as u16 as i32;
                    self.queue_sprite(0, x, ENEMY_Y, sprite, 0);
                    if self.word(ds::PLAYER_FACES_LEFT) == 0
                        && self.word(ds::ATTACK_FRAMES) == HIT_FRAME
                        && (self.int(ds::PLAYER_X) + REACH_RIGHT) > x
                        && (self.int(ds::PLAYER_X) + REACH_MIN) < x
                        && (self.int(ds::PLAYER_Y) + SWING_HEIGHT) > ENEMY_Y
                        && (self.int(ds::PLAYER_Y) - ENEMY_CONTACT_Y) < ENEMY_Y
                    {
                        self.club_effect();
                        self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_STATE), SLOT_HIT);
                        self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_DIRECTION), 0);
                    }
                    if self.word(ds::PLAYER_FACES_LEFT) != 0
                        && self.word(ds::ATTACK_FRAMES) == HIT_FRAME
                        && self.int(ds::PLAYER_X) > x
                        && (x + REACH_LEFT) > self.int(ds::PLAYER_X)
                        && (self.int(ds::PLAYER_Y) + SWING_HEIGHT) > ENEMY_Y
                        && (self.int(ds::PLAYER_Y) - ENEMY_CONTACT_Y) < ENEMY_Y
                    {
                        self.club_effect();
                        self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_STATE), SLOT_HIT);
                        self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_DIRECTION), 1);
                    }
                    if self.int(ds::ENEMIES + 2 * (slot_offset + SLOT_STATE)) == SLOT_WALKING
                        && (self.int(ds::PLAYER_X) + ENEMY_CONTACT_X) > x
                        && (self.int(ds::PLAYER_X) - ENEMY_CONTACT_X) < x
                        && (self.int(ds::PLAYER_Y) + ENEMY_CONTACT_Y) > ENEMY_Y
                        && (self.int(ds::PLAYER_Y) - ENEMY_CONTACT_Y) < ENEMY_Y
                        && self.word(ds::DEATH_PHASE) == 0
                        && self.word(ds::SHIELD_TICKS) == 0
                    {
                        self.put_word(ds::GHOST_PHASE, 1);
                        self.put_word(ds::DEATH_PHASE, 1);
                    }
                }
                SLOT_HIT => {
                    x = self.int(ds::ENEMIES + 2 * (slot_offset + SLOT_X));
                    if self.int(ds::ENEMIES + 2 * (slot_offset + SLOT_DIRECTION)) != 0 {
                        sprite = HIT_LEFT;
                        x = (x - RECOIL_STEP) as i16 as i32;
                        if x < (-LEFT_MARGIN) {
                            self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_STATE), SLOT_FREE);
                        }
                    } else {
                        sprite = HIT_RIGHT;
                        x = (x + RECOIL_STEP) as i16 as i32;
                        if x > RIGHT_BOUND {
                            self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_STATE), SLOT_FREE);
                        }
                    }
                    self.put_word(ds::ENEMIES + 2 * (slot_offset + SLOT_X), x);
                    self.queue_sprite(0, x, ENEMY_Y, sprite, 0);
                }
                _ => {}
            }
            slot_offset = (slot_offset + SLOT_WORDS) as u16 as i32;
        }
    }

    fn reset_stage_level2(&self) {
        let mut slot: i32;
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
        self.put_word(ds::STRONG_CLUB, 0);
        self.put_word(ds::ATTACK_FRAMES, 0);
        self.put_word(ds::GHOST_PHASE, 0);
        self.put_word(ds::DEATH_PHASE, 0);
        self.put_word(ds::RIDE_OR_ENTRY_TIMER, ENTRY_TICKS);
        self.put_word(ds::BOSS_BLINK_TIMER, FIRST_BLINK);
        self.put_word(ds::SPAWN_DELAY2, 0);
        self.put_word(ds::ATTACK_PHASE2, 0);
        self.put_word(ds::DAMAGE_PHASE2, 0);
        self.put_word(ds::BOSS_BAR2, BAR_FULL);
        slot = 0;
        while slot < RESERVED_SLOTS {
            self.put_word(ds::ENEMIES + 2 * (slot * SLOT_WORDS), 0);
            slot = (slot + 1) as u16 as i32;
        }
        self.put_word(ds::CLIMBING, 0);
    }

    pub(super) async fn level2(&self) {
        let mut victory_frame: i32;
        let mut back_page_index: i32;
        let mut screen: i32;
        self.show_level_number(STAGE_TWO).await;
        self.load_image(ds::FIRST_ARENA_NAME, ds::PAGE3, 0);
        if self.byte(ds::VGA) != 0 {
            self.put_byte(ds::ARENA_PALETTE_RED, ARENA_RED);
            self.put_byte(ds::ARENA_PALETTE_GREEN, 0);
            self.put_byte(ds::ARENA_PALETTE_BLUE, ARENA_BLUE);
        }
        self.put_word(ds::SPRITE_BASE, self.word(ds::CHARSET_INDEX));
        self.put_word(
            ds::ELEMENT_BASE,
            self.word(ds::SPRITE_BASE)
                + self.load_sprites(self.word(ds::SPRITE_BASE), ds::SPRITE_FILE2, 0),
        );
        self.init_sprite_tables();
        self.load_sprites(self.word(ds::ELEMENT_BASE), ds::TILE_FILE2, 0);
        self.copy_page(ds::PAGE3, ds::PAGE2, COPY_PLAIN).await;
        self.draw_sprite(
            BACKDROP_X,
            BACKDROP_Y,
            self.word(ds::ELEMENT_BASE),
            0,
            ds::PAGE2,
        );
        self.draw_sprite(
            HEAD_X,
            HEAD_Y,
            (self.word(ds::SPRITE_BASE) + HEAD_SHAPE) as u16 as i32,
            0,
            ds::PAGE2,
        );
        self.draw_sprite(
            POSE_X,
            POSE_Y,
            (self.word(ds::SPRITE_BASE) + IDLE_SHAPE) as u16 as i32,
            0,
            ds::PAGE2,
        );
        self.draw_sprite(
            REST_X,
            REST_Y,
            (self.word(ds::SPRITE_BASE) + REST_SHAPE) as u16 as i32,
            0,
            ds::PAGE2,
        );
        self.copy_page(ds::PAGE2, ds::PAGE0, COPY_FADE).await;
        self.play_song(0, SONG_BOSS).await;
        self.copy_page(ds::PAGE3, ds::PAGE2, COPY_PLAIN).await;
        self.draw_sprite(
            BACKDROP_X,
            BACKDROP_Y,
            self.word(ds::ELEMENT_BASE),
            0,
            ds::PAGE2,
        );
        self.draw_sprite(
            HEAD_X,
            HEAD_Y,
            (self.word(ds::SPRITE_BASE) + HEAD_SHAPE) as u16 as i32,
            0,
            ds::PAGE2,
        );
        self.copy_page(ds::PAGE2, ds::PAGE1, COPY_PLAIN).await;
        self.reset_stage_level2();
        back_page_index = 0;
        self.put_word(ds::CHANGE_ROOM, 0);
        self.invalidate_screen();
        self.draw_arena();
        while self.word(ds::CHANGE_ROOM) == 0 && self.int(ds::LIVES) >= 0 {
            self.put_word(ds::BOSS_BLINK_TIMER, self.word(ds::BOSS_BLINK_TIMER) + 1);
            if self.word(ds::BOSS_BLINK_TIMER) > BLINK_DELAY
                && self.word(ds::BOSS_BLINK_TIMER) < BLINK_CLOSED
                || self.word(ds::BOSS_BLINK_TIMER) > BLINK_REOPEN
            {
                self.queue_sprite(EYE_PRIORITY, EYE_X, EYE_Y, EYE_HALF, 0);
            }
            if self.word(ds::BOSS_BLINK_TIMER) > BLINK_CLOSING
                && self.word(ds::BOSS_BLINK_TIMER) < BLINK_END
            {
                self.queue_sprite(EYE_PRIORITY, EYE_X, EYE_Y, EYE_SHUT, 0);
            }
            if self.word(ds::BOSS_BLINK_TIMER) > BLINK_END {
                self.put_word(
                    ds::BOSS_BLINK_TIMER,
                    (self.random() % BLINK_RANGE) + BLINK_MIN,
                );
            }
            if self.word(ds::PLAYER_FACES_LEFT) == 0
                && self.int(ds::PLAYER_Y) == ARENA_FLOOR
                && self.int(ds::PLAYER_X) > STRIKE_MIN_X
                && self.int(ds::PLAYER_X) < STRIKE_MAX_X
                && self.word(ds::ATTACK_FRAMES) == HIT_FRAME
                && self.word(ds::DAMAGE_PHASE2) == 0
            {
                self.put_word(ds::ATTACK_PHASE2, 1);
                self.put_word(ds::DAMAGE_PHASE2, 1);
                self.club_effect();
            }
            if self.int(ds::PLAYER_X) > CONTACT_X {
                self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) - PUSH_BACK);
                if self.word(ds::SHIELD_TICKS) == 0 && self.word(ds::DEATH_PHASE) == 0 {
                    self.put_word(ds::GHOST_PHASE, 1);
                    self.put_word(ds::DEATH_PHASE, 1);
                }
            }
            self.damage_boss();
            self.animate_boss();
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
            if self.word(ds::RIDE_OR_ENTRY_TIMER) == 0 {
                self.move_enemies();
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
            if self.int(ds::PLAYER_X) < ROOM_LEFT {
                self.put_word(ds::PLAYER_X, ROOM_LEFT);
            }
            self.pace_frame(FRAME_DELAY).await;
            if self.word(ds::BOSS_BAR2) != BAR_EMPTY {
                continue;
            }
            self.put_word(ds::CHANGE_ROOM, 1);
        }
        self.finish_room(back_page_index).await;
        back_page_index = 0;
        if self.word(ds::CHANGE_ROOM) != 0 {
            self.copy_page(ds::PAGE3, ds::PAGE2, COPY_PLAIN).await;
            self.draw_sprite(
                BACKDROP_X,
                BACKDROP_Y,
                self.word(ds::ELEMENT_BASE),
                0,
                ds::PAGE2,
            );
            self.draw_arena();
            self.invalidate_screen();
            victory_frame = 0;
            while victory_frame < VICTORY_TICKS {
                if (victory_frame & 1) != 0 {
                    self.queue_sprite(0, UPPER_LEFT_X, UPPER_Y, VICTORY_A_TL, 0);
                    self.queue_sprite(0, UPPER_RIGHT_X, UPPER_Y, VICTORY_A_TR, 0);
                    self.queue_sprite(0, LOWER_A_LEFT, LOWER_Y, VICTORY_A_BL, 0);
                    self.queue_sprite(0, LOWER_A_RIGHT, LOWER_Y, VICTORY_A_BR, 0);
                    self.queue_sprite(VICTORY_PRIORITY, DAMAGE_X, DAMAGE_HIGH_Y, DAMAGE_HIGH, 0);
                } else {
                    self.queue_sprite(0, UPPER_LEFT_X, UPPER_Y, VICTORY_B_TL, 0);
                    self.queue_sprite(0, UPPER_RIGHT_X, UPPER_Y, VICTORY_B_TR, 0);
                    self.queue_sprite(0, LOWER_B_LEFT, LOWER_Y, VICTORY_B_BL, 0);
                    self.queue_sprite(0, LOWER_B_RIGHT, LOWER_Y, VICTORY_B_BR, 0);
                    self.queue_sprite(VICTORY_PRIORITY, DAMAGE_X, DAMAGE_LOW_Y, DAMAGE_LOW, 0);
                }
                self.queue_sprite(
                    0,
                    self.int(ds::PLAYER_X),
                    self.int(ds::PLAYER_Y),
                    ARENA_IDLE,
                    0,
                );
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
                self.wait_ticks(VICTORY_DELAY).await;
                victory_frame = (victory_frame + 1) as u16 as i32;
            }
            self.finish_room(back_page_index).await;
            self.tally_stage_bonus(STAGE_BONUS, STAGE_TWO).await;
        }
    }
}
