//! Update the variable-length object stream. Each arm advances by the record size for its tag.
use super::*;
const LETHAL_DAMAGE: i32 = 10;
const LIFT_SPRITE: i32 = 1000;
const FLYER_IDLE: i32 = 0;
const FLYING: i32 = 1;
const FLYER_HIT: i32 = 2;
const SHOT_IDLE: i32 = 0;
const SHOT_LEFT: i32 = 1;
const SHOT_DOWN: i32 = 2;
const SHOT_RIGHT: i32 = 3;
const HAZARD_LEFT: i32 = 21;
const HAZARD_RIGHT: i32 = 5;
const HAZARD_TOP: i32 = 27;
const HAZARD_BOTTOM: i32 = 16;
const LADDER_REACH: i32 = 8;
const LADDER_END_GAP: i32 = 3;
const LADDER_ALIGNMENT: i32 = 4;
const PRIZE_DROPPING: i32 = 128;
const DROP_ACCELERATION: i32 = 4;
const DROP_SPEED_LIMIT: i32 = 20;
const BOX_END: i32 = 70;
const BOX_DELAY: i32 = 15;
const BOX_OPEN: i32 = 21;
const BOX_OFFSET_X: i32 = 4;
const BOX_OFFSET_Y: i32 = 11;
const BOX_OPEN_START: i32 = 16;
const BOX_FIRST_FRAME: i32 = 86;
const BOX_OPEN_DELAY: i32 = 20;
const BOX_CLOSE: i32 = 65;
const WOBBLE_MASK: i32 = 3;
const WOBBLE_DOWN: i32 = 1;
const WOBBLE_LEFT: i32 = 2;
const WOBBLE_UP: i32 = 3;
const BOX_PRIZE_FRAME: i32 = 89;
const BOX_REACH_LEFT: i32 = 35;
const BOX_REACH_RIGHT: i32 = 40;
const BOX_REACH_Y: i32 = 20;
const DROP_Y_OFFSET: i32 = 10;
const BOX_LAST_FRAME: i32 = 88;
const BREAKABLE_FOOD_BASE: i32 = 128;
const FOOD_HIGH_OFFSET: i32 = 13;
const FOOD_LOW_OFFSET: i32 = 9;
const FOOD_LEFT_REACH: i32 = 30;
const FOOD_RIGHT_REACH: i32 = 35;
const SCORE_RISE: i32 = 4;
const BREAKABLE_POINTS: i32 = 50;
const BREAKABLE_HAZARD_BASE: i32 = 147;
const BREAKABLE_Y: i32 = 2;
const BREAKABLE_RIGHT: i32 = 40;
const BREAKABLE_LEFT: i32 = 35;
const BREAKABLE_RADIUS: i32 = 25;
const BREAKABLE_HEIGHT: i32 = 35;
const HIDDEN_FOOD_OFFSET: i32 = 40;
const HIDDEN_FOOD_BASE: i32 = 61;
const PICKUP_REACH: i32 = 20;
const PICKUP_ABOVE: i32 = 25;
const PICKUP_BELOW: i32 = 10;
const HIDDEN_FOOD_POINTS: i32 = 100;
const REVEAL_REACH: i32 = 10;
const REVEAL_ABOVE: i32 = 15;
const REVEAL_Y: i32 = 6;
const FOOD_SHAPE_BASE: i32 = 61;
const FOOD_SPRITE_BASE: i32 = 62;
const HAZARD_RISING: i32 = 84;
const HAZARD_FALLING: i32 = 85;
const ARC_LEFT: i32 = 23;
const ARC_RIGHT: i32 = 15;
const ARC_HEIGHT: i32 = 25;
const SHOOTER_GONE: i32 = 4;
const SHOOTER_FIRE: i32 = 94;
const SHOOTER_HIT: i32 = 3;
const SHOOTER_BASE: i32 = 92;
const SHOT_OFFSET_X: i32 = 12;
const SHOT_OFFSET_Y: i32 = 18;
const SHOOTER_HURT: i32 = 95;
const SHOOTER_RETREAT: i32 = 10;
const SHOOTER_REACH: i32 = 30;
const SHOOTER_LEFT_REACH: i32 = 36;
const SHOOTER_POINTS: i32 = 100;
const SHOOTER_SHOT: i32 = 96;
const SHOT_RIGHT_EDGE: i32 = 20;
const SHOT_LEFT_EDGE: i32 = 10;
const SHOT_TOP_EDGE: i32 = 12;
const SHOT_BOTTOM_EDGE: i32 = 23;
const SHOT_SPEED: i32 = 12;
const SHOT_MARGIN: i32 = 70;
const FLYER_TRIGGER_X: i32 = 220;
const FLYER_START_X: i32 = 355;
const LANE_MASK: i32 = 3;
const FLYER_STEP: i32 = 8;
const FLYER_BASE: i32 = 41;
const FLIGHT_MASK: i32 = 7;
const FLYER_MARGIN: i32 = 50;
const FLYER_LEFT: i32 = 30;
const FLYER_RIGHT: i32 = 10;
const FLYER_ABOVE: i32 = 20;
const FLYER_BELOW: i32 = 18;
const FLYER_REACH_RIGHT: i32 = 52;
const FLYER_REACH_LEFT: i32 = 47;
const FLYER_RECOIL: i32 = 30;
const FLYER_RECOVERY: i32 = 6;
const FLYER_HURT_FRAME: i32 = 44;
const LIFT_REACH: i32 = 20;
const LIFT_BOTTOM: i32 = 31;
const LIFT_TOP: i32 = 5;
const DOOR_REACH: i32 = 8;
const ANIMATED_HAZARD_BASE: i32 = 26;
const ANIM_LEFT: i32 = 22;
const ANIM_RIGHT: i32 = 7;
const ANIM_ABOVE: i32 = 20;
const EXIT_DISTANCE: i32 = 8;
const CEILING_PERIOD: i32 = 17;
const CEILING_START: i32 = 2;
const CEILING_END: i32 = 7;
const CEILING_CLOSED: i32 = 119;
const CEILING_SHORT_REACH: i32 = 30;
const CEILING_RETRACT: i32 = 6;
const CEILING_HALF_Y: i32 = 10;
const CEILING_HALF: i32 = 120;
const CEILING_MID_REACH: i32 = 45;
const CEILING_FULL_Y: i32 = 16;
const CEILING_OPEN: i32 = 121;
const CEILING_FULL_REACH: i32 = 64;
const CEILING_LEFT: i32 = 23;
const CEILING_RIGHT: i32 = 16;
const CEILING_TOP: i32 = 25;
const WANDER_REMOVED: i32 = 2;
const JITTER_Y_RANGE: i32 = 7;
const JITTER_Y_CENTER: i32 = 3;
const JITTER_X_RANGE: i32 = 11;
const JITTER_X_CENTER: i32 = 5;
const WANDER_MARGIN: i32 = 30;
const WANDER_LIMIT: i32 = 140;
const WANDER_RESET_Y: i32 = 130;
const WANDER_FRAME: i32 = 1;
const WANDER_BASE: i32 = 122;
const WANDER_CONTACT_X: i32 = 30;
const WANDER_CONTACT_Y: i32 = 4;
const WANDER_SWING_Y: i32 = 10;
const WANDER_RIGHT_REACH: i32 = 35;
const WANDER_POINTS: i32 = 10;
const WANDER_LEFT_REACH: i32 = 50;
const SPIKE_LEFT: i32 = 20;
const SPIKE_RIGHT: i32 = 18;
const SPIKES_FALLING: i32 = 3;
const SPIKES_HIDDEN: i32 = 0;
const SPIKES_RISING: i32 = 1;
const SPIKES_UP: i32 = 2;
const SPIKES_START: i32 = 15;
const SPIKES_END: i32 = 30;
const SPIKES_REPEAT: i32 = 45;
const SPIKES_RESTART: i32 = 14;
const LADDER_LIP: i32 = 12;
const LADDER_START: i32 = 4;
const LADDER_CLEARANCE: i32 = 2;
const LADDER_EXIT: i32 = 8;
const PATROL_PERIOD_MASK: i32 = 31;
const PATROL_SWITCH: i32 = 16;
const PATROL_RIGHT_EDGE: i32 = 20;
const PATROL_LEFT_EDGE: i32 = 25;
const PATROL_HEIGHT: i32 = 30;
const PATROL_PICKUP_LEFT: i32 = 10;
const PATROL_POINTS: i32 = 100;
const LARGE_FOOD: i32 = 117;
const CRACKED_FOOD: i32 = 126;
const LARGE_FOOD_Y: i32 = 7;
const LARGE_LEFT_REACH: i32 = 50;
const LARGE_RIGHT_REACH: i32 = 40;
const TRAP_BASE: i32 = 150;
const TRAP_PERIOD: i32 = 40;
const TRAP_CLOSED: i32 = 151;
const TRAP_DELAY: i32 = 10;
const TRAP_OPEN_START: i32 = 12;
const TRAP_HALF: i32 = 152;
const TRAP_RISE: i32 = 11;
const TRAP_FALL: i32 = 20;
const TRAP_OPEN: i32 = 153;
const TRAP_OPEN_END: i32 = 19;
const TRAP_RETRACT: i32 = 21;
const TRAP_X: i32 = 16;
const TRAP_Y: i32 = 20;
const CLOSED_TOP: i32 = 25;
const CLOSED_RIGHT: i32 = 44;
const CLOSED_LEFT: i32 = 15;
const OPEN_TOP: i32 = 53;
const OPEN_BOTTOM: i32 = 23;
const OPEN_RIGHT: i32 = 51;
const OPEN_LEFT: i32 = 14;
const MUZZLE_CENTER: i32 = 5;
const MUZZLE_Y: i32 = 5;
const AIM_BAND: i32 = 30;
const MUZZLE_LEFT: i32 = 4;
const MUZZLE_RIGHT: i32 = 8;
const AIMED_MARGIN: i32 = 2;
const AIMED_HEIGHT: i32 = 20;
const AIMED_WIDTH: i32 = 24;
const SHOT_FRAME_DOWN: i32 = 154;
const SHOT_STEP_Y: i32 = 7;
const SHOT_FRAME_LEFT: i32 = 148;
const SHOT_STEP_X: i32 = 6;
const SHOT_LEFT_MARGIN: i32 = 10;
const SHOT_FRAME_RIGHT: i32 = 149;
const LAUNCHER_RELOAD_Y: i32 = 30;
const LAUNCHER_IDLE: i32 = 146;
const LAUNCHER_FIRED: i32 = 147;
const DIAGONAL_STEP: i32 = 3;
const UP_LEFT_FRAME: i32 = 56;
const UP_RIGHT_FRAME: i32 = 58;
const DOWN_LEFT_FRAME: i32 = 57;
const DOWN_RIGHT_FRAME: i32 = 59;
const DIAGONAL_LEFT: i32 = 30;
const DIAGONAL_RIGHT: i32 = 10;
const DIAGONAL_TOP: i32 = 10;
const DIAGONAL_BOTTOM: i32 = 20;
const SLOW_GONE: i32 = 8;
const SHOOTER_IDLE: i32 = 93;
const SLOW_HIT: i32 = 7;
const SHOOTER_FIRE_Y: i32 = 5;
const SLOW_FIRE_TICK: i32 = 2;
const SLOW_RESET_TICK: i32 = 6;
const SHOOTER_HURT_Y: i32 = 7;
const SLOW_HIT_WINDOW: i32 = 3;
const PAIR_FIRST_Y: i32 = 159;
const PAIR_FRAME_TICKS: i32 = 3;
const PAIR_FIRST_LIMIT: i32 = 61;
const PAIR_SECOND_Y: i32 = 165;
const PAIR_SECOND_LIMIT: i32 = 81;
const SPRING_RIGHT: i32 = 10;
const SPRING_LEFT: i32 = 20;
const SPRING_CONTACT: i32 = 12;
const SPRING_PUSH: i32 = 5;
const SPRING_KICK: i32 = 10;
const TEMP_SPRING_JUMP: i32 = 168;
const SPRING_OFFSET: i32 = 4;
const WAKE_DISTANCE: i32 = 70;
const SLEEP_FRAME: i32 = 51;
const POWER_COUNT: i32 = 6;
const HAZARD_END_SPEED: i32 = 20;
const FOOD_REVEALED: i32 = 1;

impl Game {
    pub(super) async fn update_objects(&self) {
        let mut x: i32;
        let mut y: i32;
        let mut record: i32;
        let mut sprite: i32;
        let mut wobble: i32;
        let mut carrying: i32;
        let mut jitter: i32;
        let mut launcher_frame: i32;
        let mut enemy: i32;
        self.put_word(ds::ROOM_CLEARED, 1);
        record = self.long(ds::ROOM_OBJECTS);
        if record == 0 {
            return;
        }
        while self.int(record) != 0 {
            match self.int(record) {
                OBJ_CONTACT_HAZARD => {
                    if (self.int(record + contact_hazard::X) - HAZARD_LEFT) < self.int(ds::PLAYER_X)
                        && (self.int(record + contact_hazard::X) + HAZARD_RIGHT)
                            > self.int(ds::PLAYER_X)
                        && (self.int(ds::PLAYER_Y) + HAZARD_TOP)
                            > self.int(record + contact_hazard::Y)
                        && (self.int(record + contact_hazard::Y) - HAZARD_BOTTOM)
                            > self.int(ds::PLAYER_Y)
                    {
                        self.hurt_player(LIGHT_DAMAGE);
                    }
                    record = record + 2 * contact_hazard::WORDS;
                }
                OBJ_LADDER => {
                    if (self.int(ds::PLAYER_X) - LADDER_REACH) < self.int(record + ladder::X)
                        && (self.int(ds::PLAYER_X) + LADDER_REACH) > self.int(record + ladder::X)
                    {
                        if self.word(ds::MOVE_UP) != 0 {
                            if (self.int(ds::PLAYER_Y) - self.int(record + ladder::TOP))
                                < LADDER_END_GAP
                                && self.word(ds::CLIMBING) != 0
                            {
                                self.put_word(ds::CLIMBING, 0);
                                self.put_word(ds::PLAYER_Y, self.int(record + ladder::TOP) - 1);
                            }
                            if self.int(record + ladder::BOTTOM) == self.int(ds::PLAYER_Y) {
                                self.put_word(ds::WALK_PHASE, 0);
                                self.put_word(ds::CLIMBING, 1);
                                self.put_word(
                                    ds::PLAYER_X,
                                    self.int(record + ladder::X) + LADDER_ALIGNMENT,
                                );
                                self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - CLIMB_STEP);
                            }
                        }
                        if self.word(ds::MOVE_DOWN) != 0 {
                            if self.int(record + ladder::TOP) == self.int(ds::PLAYER_Y) {
                                self.put_word(ds::WALK_PHASE, 0);
                                self.put_word(ds::CLIMBING, 1);
                                self.put_word(
                                    ds::PLAYER_X,
                                    self.int(record + ladder::X) + LADDER_ALIGNMENT,
                                );
                                self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) + CLIMB_STEP);
                            }
                            if (self.int(record + ladder::BOTTOM) - self.int(ds::PLAYER_Y))
                                < LADDER_END_GAP
                                && self.word(ds::CLIMBING) != 0
                            {
                                self.put_word(ds::CLIMBING, 0);
                            }
                        }
                    }
                    record = record + 2 * ladder::WORDS;
                }
                // The high bit marks a prize in flight. Its low bits keep the selected
                // power-up until the drop animation finishes.
                OBJ_PRIZE_BOX => {
                    if (self.int(record + prize_box::PRIZE) & PRIZE_DROPPING) != 0 {
                        self.queue_sprite(
                            0,
                            self.int(ds::PLAYER_X),
                            self.int(ds::DROP_Y),
                            (self.int(
                                ds::POWER_FRAMES
                                    + 2 * (self.int(record + prize_box::PRIZE) - PRIZE_DROPPING),
                            )) as u16 as i32,
                            0,
                        );
                        self.put_word(ds::DROP_SPEED, self.int(ds::DROP_SPEED) + DROP_ACCELERATION);
                        self.put_word(ds::DROP_Y, self.int(ds::DROP_Y) + self.int(ds::DROP_SPEED));
                        if self.int(ds::DROP_SPEED) == DROP_SPEED_LIMIT {
                            self.power_up(
                                (self.int(record + prize_box::PRIZE) - PRIZE_DROPPING) as u16
                                    as i32,
                            )
                            .await;
                            self.put_word(record + prize_box::PRIZE, 0);
                        }
                    }
                    if self.int(record + prize_box::TIMER) < BOX_END {
                        self.put_word(
                            record + prize_box::TIMER,
                            self.int(record + prize_box::TIMER) + 1,
                        );
                        if self.int(record + prize_box::TIMER) > BOX_DELAY
                            && self.int(record + prize_box::TIMER) < BOX_OPEN
                        {
                            self.queue_sprite(
                                0,
                                (self.int(record + prize_box::X) + BOX_OFFSET_X) as i16 as i32,
                                (self.int(record + prize_box::Y) + BOX_OFFSET_Y) as i16 as i32,
                                (((self.int(record + prize_box::TIMER) - BOX_OPEN_START) >> 1)
                                    + BOX_FIRST_FRAME) as u16
                                    as i32,
                                0,
                            );
                        }
                        if self.int(record + prize_box::TIMER) > BOX_OPEN_DELAY {
                            if self.int(record + prize_box::TIMER) == BOX_OPEN {
                                self.put_word(
                                    record + prize_box::PRIZE,
                                    self.random() % POWER_COUNT,
                                );
                            }
                            if self.int(record + prize_box::TIMER) < BOX_CLOSE {
                                wobble = (self.int(record + prize_box::TIMER) & WOBBLE_MASK) as i16
                                    as i32;
                                x = self.int(record + prize_box::X);
                                y = self.int(record + prize_box::Y);
                                if wobble == 0 {
                                    x = (x + 1) as i16 as i32;
                                }
                                if wobble == WOBBLE_DOWN {
                                    y = (y + 1) as i16 as i32;
                                }
                                if wobble == WOBBLE_LEFT {
                                    x = (x - 1) as i16 as i32;
                                }
                                if wobble == WOBBLE_UP {
                                    y = (y - 1) as i16 as i32;
                                }
                                self.queue_sprite(0, x, y, BOX_PRIZE_FRAME, 0);
                                if (x + BOX_REACH_LEFT) > self.int(ds::PLAYER_X)
                                    && (x - BOX_REACH_RIGHT) < self.int(ds::PLAYER_X)
                                    && (y - PLAYER_FEET) < self.int(ds::PLAYER_Y)
                                    && (y + BOX_REACH_Y) > self.int(ds::PLAYER_Y)
                                    && self.word(ds::ATTACK_FRAMES) == HIT_FRAME
                                {
                                    self.put_word(
                                        record + prize_box::PRIZE,
                                        self.int(record + prize_box::PRIZE) | PRIZE_DROPPING,
                                    );
                                    self.put_word(ds::DROP_SPEED, -DROP_SPEED_LIMIT);
                                    self.put_word(ds::DROP_X, x);
                                    self.put_word(ds::DROP_Y, y + DROP_Y_OFFSET);
                                    self.put_word(record + prize_box::TIMER, BOX_CLOSE);
                                    self.club_effect();
                                }
                            } else {
                                self.queue_sprite(
                                    0,
                                    (self.int(record + prize_box::X) + BOX_OFFSET_X) as i16 as i32,
                                    (self.int(record + prize_box::Y) + BOX_OFFSET_Y) as i16 as i32,
                                    (BOX_LAST_FRAME
                                        - ((self.int(record + prize_box::TIMER) - BOX_CLOSE) >> 1))
                                        as u16 as i32,
                                    0,
                                );
                            }
                        }
                    }
                    record = record + 2 * prize_box::WORDS;
                }
                OBJ_BREAKABLE_FOOD => {
                    if self.int(record + breakable_food::HITS) != 0 {
                        self.queue_sprite(
                            0,
                            self.int(record + breakable_food::X),
                            self.int(record + breakable_food::Y),
                            (BREAKABLE_FOOD_BASE - self.int(record + breakable_food::HITS)) as u16
                                as i32,
                            0,
                        );
                        if self.word(ds::LEVEL_DATA_NUMBER) == RESOURCE_FIVE
                            || self.word(ds::LEVEL_DATA_NUMBER) == RESOURCE_SEVEN
                        {
                            y = FOOD_HIGH_OFFSET;
                        } else {
                            y = FOOD_LOW_OFFSET;
                        }
                        if (self.int(record + breakable_food::Y) - y) == self.int(ds::PLAYER_Y)
                            && self.word(ds::ATTACK_FRAMES) == HIT_FRAME
                            && (self.word(ds::PLAYER_FACES_LEFT) != 0
                                && (self.int(record + breakable_food::X) + FOOD_LEFT_REACH)
                                    > self.int(ds::PLAYER_X)
                                && self.int(record + breakable_food::X) < self.int(ds::PLAYER_X)
                                || self.word(ds::PLAYER_FACES_LEFT) == 0
                                    && self.int(record + breakable_food::X)
                                        > self.int(ds::PLAYER_X)
                                    && (self.int(record + breakable_food::X) - FOOD_RIGHT_REACH)
                                        < self.int(ds::PLAYER_X))
                        {
                            self.put_word(
                                record + breakable_food::HITS,
                                self.int(record + breakable_food::HITS) - 1,
                            );
                            if self.int(record + breakable_food::HITS) != 0
                                && self.word(ds::STRONG_CLUB) != 0
                            {
                                self.put_word(
                                    record + breakable_food::HITS,
                                    self.int(record + breakable_food::HITS) - 1,
                                );
                            }
                            if self.int(record + breakable_food::HITS) == 0 {
                                self.put_word(ds::FOOD_COUNT, self.word(ds::FOOD_COUNT) + 1);
                                self.draw_food();
                                self.award(
                                    self.int(record + breakable_food::X),
                                    (self.int(record + breakable_food::Y) - SCORE_RISE) as i16
                                        as i32,
                                    BREAKABLE_POINTS,
                                );
                            }
                        }
                    }
                    record = record + 2 * breakable_food::WORDS;
                }
                OBJ_BREAKABLE_HAZARD => {
                    if self.int(record + breakable_hazard::HITS) != 0 {
                        self.queue_sprite(
                            0,
                            self.int(record + breakable_hazard::X),
                            self.int(record + breakable_hazard::Y),
                            (BREAKABLE_HAZARD_BASE - self.int(record + breakable_hazard::HITS))
                                as u16 as i32,
                            0,
                        );
                        if (self.int(record + breakable_hazard::Y) - BREAKABLE_Y)
                            == self.int(ds::PLAYER_Y)
                            && self.word(ds::ATTACK_FRAMES) == HIT_FRAME
                            && (self.word(ds::PLAYER_FACES_LEFT) == 0
                                && (self.int(ds::PLAYER_X) + BREAKABLE_RIGHT)
                                    > self.int(record + breakable_hazard::X)
                                && self.int(record + breakable_hazard::X) > self.int(ds::PLAYER_X)
                                || self.word(ds::PLAYER_FACES_LEFT) != 0
                                    && (self.int(record + breakable_hazard::X) + BREAKABLE_LEFT)
                                        > self.int(ds::PLAYER_X)
                                    && self.int(record + breakable_hazard::X)
                                        < self.int(ds::PLAYER_X))
                        {
                            self.put_word(
                                record + breakable_hazard::HITS,
                                self.int(record + breakable_hazard::HITS) - 1,
                            );
                            if self.word(ds::STRONG_CLUB) != 0
                                && self.int(record + breakable_hazard::HITS) != 0
                            {
                                self.put_word(
                                    record + breakable_hazard::HITS,
                                    self.int(record + breakable_hazard::HITS) - 1,
                                );
                            }
                            self.club_effect();
                        }
                        if self.int(record + breakable_hazard::HITS) != 0
                            && self.int(record + breakable_hazard::Y) > self.int(ds::PLAYER_Y)
                            && (self.int(ds::PLAYER_X) + BREAKABLE_RADIUS)
                                > self.int(record + breakable_hazard::X)
                            && (self.int(record + breakable_hazard::X) + BREAKABLE_RADIUS)
                                > self.int(ds::PLAYER_X)
                            && (self.int(record + breakable_hazard::Y) - BREAKABLE_HEIGHT)
                                < self.int(ds::PLAYER_Y)
                        {
                            self.hurt_player(LETHAL_DAMAGE);
                        }
                    }
                    record = record + 2 * breakable_hazard::WORDS;
                }
                OBJ_HIDDEN_FOOD => {
                    if self.int(record + hidden_food::STATE) != 0 {
                        if self.int(record + hidden_food::STATE) == FOOD_REVEALED {
                            self.queue_sprite(
                                0,
                                (self.int(record + hidden_food::X) + HIDDEN_FOOD_OFFSET) as i16
                                    as i32,
                                self.int(record + hidden_food::Y),
                                (self.int(record + hidden_food::KIND) + HIDDEN_FOOD_BASE) as u16
                                    as i32,
                                0,
                            );
                            if (self.int(ds::PLAYER_X) + PICKUP_REACH)
                                > (self.int(record + hidden_food::X) + HIDDEN_FOOD_OFFSET)
                                && (self.int(ds::PLAYER_X) - PICKUP_REACH)
                                    < (self.int(record + hidden_food::X) + HIDDEN_FOOD_OFFSET)
                                && (self.int(ds::PLAYER_Y) + PICKUP_ABOVE)
                                    > self.int(record + hidden_food::Y)
                                && (self.int(ds::PLAYER_Y) - PICKUP_BELOW)
                                    < self.int(record + hidden_food::Y)
                            {
                                self.put_word(record + hidden_food::STATE, 0);
                                self.award(
                                    (self.int(record + hidden_food::X) + HIDDEN_FOOD_OFFSET) as i16
                                        as i32,
                                    (self.int(record + hidden_food::Y) - SCORE_RISE) as i16 as i32,
                                    HIDDEN_FOOD_POINTS,
                                );
                                self.put_word(ds::FOOD_COUNT, self.word(ds::FOOD_COUNT) + 1);
                                self.draw_food();
                            }
                        } else if (self.int(ds::PLAYER_X) + REVEAL_REACH)
                            > self.int(record + hidden_food::X)
                            && (self.int(ds::PLAYER_X) - REVEAL_REACH)
                                < self.int(record + hidden_food::X)
                            && self.word(ds::ATTACK_FRAMES) == HIT_FRAME
                            && (self.int(ds::PLAYER_Y) + REVEAL_ABOVE)
                                > self.int(record + hidden_food::Y)
                            && (self.int(ds::PLAYER_Y) - REVEAL_REACH)
                                < self.int(record + hidden_food::Y)
                        {
                            self.put_word(
                                record + hidden_food::STATE,
                                self.int(record + hidden_food::STATE) - 1,
                            );
                            self.queue_sprite(
                                0,
                                (self.int(record + hidden_food::X) + HIDDEN_FOOD_OFFSET) as i16
                                    as i32,
                                (self.int(record + hidden_food::Y) - REVEAL_Y) as i16 as i32,
                                (self.int(record + hidden_food::KIND) + HIDDEN_FOOD_BASE) as u16
                                    as i32,
                                0,
                            );
                            self.club_effect();
                        }
                    }
                    record = record + 2 * hidden_food::WORDS;
                }
                OBJ_FOOD => {
                    if self.int(record + food::ACTIVE) == 1 {
                        x = self.int(record + food::X);
                        y = self.int(record + food::Y);
                        y = (y - self.word(
                            self.long(ds::SHAPES)
                                + 20 * ((self.int(record + food::KIND)
                                    + self.word(ds::SPRITE_BASE))
                                    + FOOD_SHAPE_BASE)
                                + shape::HEIGHT,
                        )) as i16 as i32;
                        self.queue_sprite(
                            0,
                            x,
                            y,
                            (self.int(record + food::KIND) + FOOD_SPRITE_BASE) as u16 as i32,
                            0,
                        );
                        if (self.int(ds::PLAYER_X) + PICKUP_REACH) > x
                            && (self.int(ds::PLAYER_X) - PICKUP_REACH) < x
                            && (self.int(ds::PLAYER_Y) + PICKUP_ABOVE) > y
                            && (self.int(ds::PLAYER_Y) - PICKUP_BELOW) < y
                        {
                            self.put_word(record + food::ACTIVE, 0);
                            self.award(
                                x,
                                y,
                                (self.int(ds::FOOD_POINTS + 2 * self.int(record + food::KIND)))
                                    as u16 as i32,
                            );
                            self.put_word(ds::FOOD_COUNT, self.word(ds::FOOD_COUNT) + 1);
                            self.draw_food();
                        }
                    }
                    record = record + 2 * food::WORDS;
                }
                OBJ_TRAVEL_SPRITES => {
                    if self.word(ds::RIDE_OR_ENTRY_TIMER) == 0 && self.word(ds::RIDING_PAIR) == 0 {
                        self.queue_sprite(
                            0,
                            self.int(record + travel_sprites::X),
                            self.int(record + travel_sprites::Y),
                            self.int(record + travel_sprites::SPRITE) as u16 as i32,
                            0,
                        );
                        self.queue_sprite(
                            0,
                            self.int(record + travel_sprites::OTHER_X),
                            self.int(record + travel_sprites::OTHER_Y),
                            self.int(record + travel_sprites::OTHER_SPRITE) as u16 as i32,
                            0,
                        );
                    }
                    record = record + 2 * travel_sprites::WORDS;
                }
                OBJ_VERTICAL_HAZARD => {
                    if self.int(record + vertical_hazard::FALLING) == 0 {
                        self.queue_sprite(
                            0,
                            self.int(record + vertical_hazard::X),
                            self.int(record + vertical_hazard::Y),
                            HAZARD_RISING,
                            0,
                        );
                        self.put_word(
                            record + vertical_hazard::Y,
                            self.int(record + vertical_hazard::Y)
                                - self.int(record + vertical_hazard::SPEED),
                        );
                        self.put_word(
                            record + vertical_hazard::SPEED,
                            self.int(record + vertical_hazard::SPEED) - 1,
                        );
                        if self.int(record + vertical_hazard::SPEED) == 0 {
                            self.put_word(record + vertical_hazard::FALLING, 1);
                        }
                    } else {
                        self.queue_sprite(
                            0,
                            self.int(record + vertical_hazard::X),
                            self.int(record + vertical_hazard::Y),
                            HAZARD_FALLING,
                            0,
                        );
                        self.put_word(
                            record + vertical_hazard::Y,
                            self.int(record + vertical_hazard::Y)
                                + self.int(record + vertical_hazard::SPEED),
                        );
                        self.put_word(
                            record + vertical_hazard::SPEED,
                            self.int(record + vertical_hazard::SPEED) + 1,
                        );
                        if self.int(record + vertical_hazard::SPEED) == HAZARD_END_SPEED {
                            self.put_word(record + vertical_hazard::FALLING, 0);
                            self.put_word(record + vertical_hazard::Y, HAZARD_START_Y);
                        }
                    }
                    if (self.int(record + vertical_hazard::X) - ARC_LEFT) < self.int(ds::PLAYER_X)
                        && (self.int(record + vertical_hazard::X) + ARC_RIGHT)
                            > self.int(ds::PLAYER_X)
                        && (self.int(record + vertical_hazard::Y) - ARC_HEIGHT)
                            < self.int(ds::PLAYER_Y)
                        && (self.int(record + vertical_hazard::Y) + ARC_HEIGHT)
                            > self.int(ds::PLAYER_Y)
                    {
                        self.hurt_player(CONTACT_DAMAGE);
                    }
                    record = record + 2 * vertical_hazard::WORDS;
                }
                OBJ_STAGE_ONE_PATROL => {
                    self.move_enemy(ds::STAGE_ONE_PATROL_SPEC, record + 2 * 1, 0);
                    record = record + 2 * PATROL_WORDS;
                }
                OBJ_SHOOTING_PATROL => {
                    self.move_enemy(ds::SHOOTER_SPEC, record + 2 * 1, 1);
                    record = record + 2 * PATROL_WORDS;
                }
                OBJ_STAGE_ONE_HEAVY => {
                    self.move_enemy(ds::HEAVY_PATROL_SPEC, record + 2 * 1, 0);
                    record = record + 2 * PATROL_WORDS;
                }
                OBJ_STAGE_ONE_WIDE => {
                    self.move_enemy(ds::WIDE_PATROL_SPEC, record + 2 * 1, 0);
                    record = record + 2 * PATROL_WORDS;
                }
                OBJ_LEFT_SHOOTER => {
                    if self.int(record + left_shooter::PHASE) < SHOOTER_GONE {
                        if self.int(record + left_shooter::PHASE) == 0 {
                            self.queue_sprite(
                                0,
                                self.int(record + left_shooter::X),
                                self.int(record + left_shooter::Y),
                                SHOOTER_FIRE,
                                0,
                            );
                            if self.int(record + left_shooter::FIRING) == 0
                                && self.word(ds::DEATH_PHASE) == 0
                            {
                                self.put_word(record + left_shooter::PHASE, 1);
                            }
                        } else if self.int(record + left_shooter::PHASE) < SHOOTER_HIT {
                            self.queue_sprite(
                                0,
                                self.int(record + left_shooter::X),
                                self.int(record + left_shooter::Y),
                                (self.int(record + left_shooter::PHASE) + SHOOTER_BASE) as u16
                                    as i32,
                                0,
                            );
                            self.put_word(
                                record + left_shooter::PHASE,
                                self.int(record + left_shooter::PHASE) + 1,
                            );
                            if self.int(record + left_shooter::PHASE) == SHOOTER_HIT {
                                self.put_word(record + left_shooter::FIRING, 1);
                                self.put_word(
                                    record + left_shooter::SHOT_X,
                                    self.int(record + left_shooter::X) - SHOT_OFFSET_X,
                                );
                                self.put_word(
                                    record + left_shooter::SHOT_Y,
                                    self.int(record + left_shooter::Y) + SHOT_OFFSET_Y,
                                );
                                self.put_word(record + left_shooter::PHASE, 0);
                            }
                        } else {
                            self.queue_sprite(
                                0,
                                self.int(record + left_shooter::X),
                                self.int(record + left_shooter::Y),
                                SHOOTER_HURT,
                                0,
                            );
                            self.put_word(
                                record + left_shooter::X,
                                self.int(record + left_shooter::X) + SHOOTER_RETREAT,
                            );
                            if self.int(record + left_shooter::X) > SCREEN_WIDTH {
                                self.put_word(record + left_shooter::PHASE, SHOOTER_GONE);
                            }
                        }
                        if self.int(record + left_shooter::PHASE) < SHOOTER_HIT
                            && self.word(ds::ATTACK_FRAMES) == HIT_FRAME
                            && (self.int(record + left_shooter::X) + SHOOTER_REACH)
                                > self.int(ds::PLAYER_X)
                            && (self.int(record + left_shooter::X) - SHOOTER_LEFT_REACH)
                                < self.int(ds::PLAYER_X)
                            && (self.int(record + left_shooter::Y) - SHOOTER_REACH)
                                < self.int(ds::PLAYER_Y)
                            && (self.int(record + left_shooter::Y) + SHOOTER_REACH)
                                > self.int(ds::PLAYER_Y)
                        {
                            self.put_word(record + left_shooter::PHASE, SHOOTER_HIT);
                            self.award(
                                self.int(record + left_shooter::X),
                                self.int(record + left_shooter::Y),
                                SHOOTER_POINTS,
                            );
                        }
                    }
                    if self.int(record + left_shooter::FIRING) != 0 {
                        self.queue_sprite(
                            0,
                            self.int(record + left_shooter::SHOT_X),
                            self.int(record + left_shooter::SHOT_Y),
                            SHOOTER_SHOT,
                            0,
                        );
                        if self.int(record + left_shooter::SHOT_X)
                            < (self.int(ds::PLAYER_X) + SHOT_RIGHT_EDGE)
                            && self.int(record + left_shooter::SHOT_X)
                                > (self.int(ds::PLAYER_X) - SHOT_LEFT_EDGE)
                            && (self.int(record + left_shooter::SHOT_Y) + SHOT_TOP_EDGE)
                                > self.int(ds::PLAYER_Y)
                            && self.int(record + left_shooter::SHOT_Y)
                                < (self.int(ds::PLAYER_Y) + SHOT_BOTTOM_EDGE)
                        {
                            self.put_word(record + left_shooter::FIRING, 0);
                            self.hurt_player(LIGHT_DAMAGE);
                        }
                        self.put_word(
                            record + left_shooter::SHOT_X,
                            self.int(record + left_shooter::SHOT_X) - SHOT_SPEED,
                        );
                        if self.int(record + left_shooter::SHOT_X) < (-SHOT_MARGIN) {
                            self.put_word(record + left_shooter::FIRING, 0);
                        }
                    }
                    record = record + 2 * left_shooter::WORDS;
                }
                OBJ_FLYER => {
                    if self.int(record + flyer::STATE) == 0
                        && self.int(ds::PLAYER_X) < FLYER_TRIGGER_X
                    {
                        self.put_word(record + flyer::STATE, FLYING);
                        self.put_word(record + flyer::X, FLYER_START_X);
                        self.put_word(record + flyer::LANE, self.int(record + flyer::LANE) + 1);
                        self.put_word(
                            record + flyer::LANE,
                            self.int(record + flyer::LANE) & LANE_MASK,
                        );
                    }
                    y = (self.int(record + 2 * (self.int(record + flyer::LANE) + 5))) as i16 as i32;
                    if self.int(record + flyer::STATE) == FLYING {
                        if self.word(ds::ANIMATION_TICK) != 0 {
                            self.put_word(
                                record + flyer::X,
                                self.int(record + flyer::X) - FLYER_STEP,
                            );
                        }
                        x = self.int(record + flyer::X);
                        self.queue_sprite(
                            0,
                            self.int(record + flyer::X),
                            y,
                            (self.int(ds::FLIGHT_FRAMES + 2 * self.int(record + flyer::FRAME))
                                + FLYER_BASE) as u16 as i32,
                            0,
                        );
                        if self.word(ds::ANIMATION_TICK) != 0 {
                            self.put_word(
                                record + flyer::FRAME,
                                self.int(record + flyer::FRAME) + 1,
                            );
                        }
                        self.put_word(
                            record + flyer::FRAME,
                            self.int(record + flyer::FRAME) & FLIGHT_MASK,
                        );
                        if self.int(record + flyer::X) < (-FLYER_MARGIN) {
                            self.put_word(record + flyer::STATE, FLYER_IDLE);
                        } else {
                            if (x - FLYER_LEFT) < self.int(ds::PLAYER_X)
                                && (x + FLYER_RIGHT) > self.int(ds::PLAYER_X)
                                && (y - FLYER_ABOVE) < self.int(ds::PLAYER_Y)
                                && (y + FLYER_BELOW) > self.int(ds::PLAYER_Y)
                            {
                                self.hurt_player(CONTACT_DAMAGE);
                            }
                            if self.word(ds::ATTACK_FRAMES) == HIT_FRAME
                                && (self.int(ds::PLAYER_X) + FLYER_REACH_RIGHT) > x
                                && (self.int(ds::PLAYER_X) - FLYER_REACH_LEFT) < x
                                && (self.int(ds::PLAYER_Y) + PLAYER_FEET) > y
                                && (self.int(ds::PLAYER_Y) - PLAYER_FEET) < y
                                && self.word(ds::PLAYER_FACES_LEFT) == 0
                            {
                                self.put_word(record + flyer::STATE, FLYER_HIT);
                                self.put_word(record + flyer::FRAME, 0);
                                self.club_effect();
                            }
                        }
                    }
                    if self.int(record + flyer::STATE) == FLYER_HIT {
                        if self.word(ds::ANIMATION_TICK) != 0 {
                            self.put_word(
                                record + flyer::X,
                                self.int(record + flyer::X) + FLYER_RECOIL,
                            );
                            self.put_word(
                                record + flyer::FRAME,
                                self.int(record + flyer::FRAME) + 1,
                            );
                        }
                        if self.int(record + flyer::FRAME) == FLYER_RECOVERY {
                            self.put_word(record + flyer::STATE, FLYING);
                        }
                        self.queue_sprite(0, self.int(record + flyer::X), y, FLYER_HURT_FRAME, 0);
                    }
                    record = record + 2 * flyer::WORDS;
                }
                // Test support against the old platform height before moving it. Then
                // carry a standing player to the new height.
                OBJ_LIFT => {
                    x = self.int(record + lift::X);
                    carrying = 0;
                    if self.word(ds::LAUNCHED) == 0
                        && (x - LIFT_REACH) < self.int(ds::PLAYER_X)
                        && (x + LIFT_REACH) > self.int(ds::PLAYER_X)
                        && (self.int(ds::PLAYER_Y) + LIFT_BOTTOM) > self.int(record + lift::Y)
                        && (self.int(ds::PLAYER_Y) + LIFT_TOP) < self.int(record + lift::Y)
                    {
                        carrying = 1;
                        self.put_word(ds::ON_PLATFORM, carrying);
                    }
                    if self.int(record + lift::DESCENDING) == 0 {
                        self.put_word(
                            record + lift::Y,
                            self.int(record + lift::Y) - self.int(record + lift::SPEED),
                        );
                        if self.int(record + lift::Y) < self.int(record + lift::TOP) {
                            self.put_word(record + lift::DESCENDING, 1);
                        }
                    } else {
                        self.put_word(
                            record + lift::Y,
                            self.int(record + lift::Y) + self.int(record + lift::SPEED),
                        );
                        if self.int(record + lift::Y) > self.int(record + lift::BOTTOM) {
                            self.put_word(record + lift::DESCENDING, 0);
                        }
                    }
                    self.queue_sprite(0, x, self.int(record + lift::Y), LIFT_SPRITE, 0);
                    if carrying != 0 {
                        self.put_word(ds::PLAYER_Y, self.int(record + lift::Y) - PLAYER_FEET);
                    }
                    record = record + 2 * lift::WORDS;
                }
                OBJ_DECORATION => {
                    self.queue_sprite(
                        0,
                        self.int(record + decoration::X),
                        self.int(record + decoration::Y),
                        self.int(record + decoration::SPRITE) as u16 as i32,
                        0,
                    );
                    record = record + 2 * decoration::WORDS;
                }
                // The low two bits count entry frames. The destination survives in the
                // upper bits until the room loop consumes it.
                OBJ_BONUS_DOOR => {
                    if (self.int(record + bonus_door::X) - DOOR_REACH) < self.int(ds::PLAYER_X)
                        && (self.int(record + bonus_door::X) + DOOR_REACH) > self.int(ds::PLAYER_X)
                        && self.int(record + bonus_door::Y) == self.int(ds::PLAYER_Y)
                        && self.word(ds::MOVE_DOWN) != 0
                        && self.word(ds::BONUS_ENTRY) == 0
                    {
                        self.put_word(ds::PLAYER_X, self.int(record + bonus_door::X));
                        self.put_word(ds::BONUS_ENTRY, self.int(record + bonus_door::DESTINATION));
                        self.put_word(ds::BONUS_ENTRY, self.word(ds::BONUS_ENTRY) << ENTRY_BITS);
                        self.put_word(ds::BONUS_ENTRY, self.word(ds::BONUS_ENTRY) | 1);
                    }
                    record = record + 2 * bonus_door::WORDS;
                }
                OBJ_ANIMATED_HAZARD => {
                    if self.word(ds::ANIMATION_TICK) != 0 {
                        self.put_word(
                            record + animated_hazard::FRAME,
                            self.int(record + animated_hazard::FRAME) ^ 1,
                        );
                    }
                    x = self.int(record + animated_hazard::X);
                    self.queue_sprite(
                        0,
                        x,
                        self.int(record + animated_hazard::Y),
                        (self.int(record + animated_hazard::FRAME) + ANIMATED_HAZARD_BASE) as u16
                            as i32,
                        0,
                    );
                    if (x - ANIM_LEFT) < self.int(ds::PLAYER_X)
                        && (x + ANIM_RIGHT) > self.int(ds::PLAYER_X)
                        && (self.int(record + animated_hazard::Y) - ANIM_ABOVE)
                            < self.int(ds::PLAYER_Y)
                    {
                        self.hurt_player(LIGHT_DAMAGE);
                    }
                    record = record + 2 * animated_hazard::WORDS;
                }
                OBJ_RIGHT_EXIT => {
                    if (self.int(ds::LIMIT_X) - EXIT_DISTANCE) < self.int(ds::PLAYER_X) {
                        self.put_word(ds::CHANGE_ROOM, 1);
                        self.put_word(ds::ROOM_NUMBER, self.int(record + right_exit::DESTINATION));
                        self.put_word(ds::RETURN_X, self.int(record + right_exit::ARRIVAL_X));
                        self.put_word(ds::RETURN_Y, self.int(record + right_exit::ARRIVAL_Y));
                        self.put_word(ds::SHIELD_TICKS, RETURN_SHIELD);
                    }
                    record = record + 2 * right_exit::WORDS;
                }
                OBJ_CEILING_TRAP => {
                    if self.int(record + ceiling_trap::PHASE) == CEILING_PERIOD {
                        self.put_word(record + ceiling_trap::PHASE, 0);
                    } else if self.word(ds::ANIMATION_TICK) != 0 {
                        self.put_word(
                            record + ceiling_trap::PHASE,
                            self.int(record + ceiling_trap::PHASE) + 1,
                        );
                    }
                    x = self.int(record + ceiling_trap::X);
                    if self.int(record + ceiling_trap::PHASE) < CEILING_START
                        || self.int(record + ceiling_trap::PHASE) > CEILING_END
                    {
                        self.queue_sprite(
                            0,
                            x,
                            self.int(record + ceiling_trap::Y),
                            CEILING_CLOSED,
                            0,
                        );
                        if (self.word(ds::JUMP_POWER) & JUMP_MASK) > NORMAL_JUMP {
                            y = CEILING_SHORT_REACH;
                        } else {
                            y = 0;
                        }
                    } else if self.int(record + ceiling_trap::PHASE) == CEILING_START
                        || self.int(record + ceiling_trap::PHASE) == CEILING_RETRACT
                        || self.int(record + ceiling_trap::PHASE) == CEILING_END
                    {
                        self.queue_sprite(
                            0,
                            x,
                            (self.int(record + ceiling_trap::Y) + CEILING_HALF_Y) as i16 as i32,
                            CEILING_HALF,
                            0,
                        );
                        y = CEILING_MID_REACH;
                    } else {
                        self.queue_sprite(
                            0,
                            x,
                            (self.int(record + ceiling_trap::Y) + CEILING_FULL_Y) as i16 as i32,
                            CEILING_OPEN,
                            0,
                        );
                        y = CEILING_FULL_REACH;
                    }
                    if (x - CEILING_LEFT) < self.int(ds::PLAYER_X)
                        && (x + CEILING_RIGHT) > self.int(ds::PLAYER_X)
                        && (self.int(record + ceiling_trap::Y) + CEILING_TOP)
                            < self.int(ds::PLAYER_Y)
                        && ((self.int(record + ceiling_trap::Y) + y) + CEILING_FULL_Y)
                            > self.int(ds::PLAYER_Y)
                    {
                        self.hurt_player(LIGHT_DAMAGE);
                    }
                    record = record + 2 * ceiling_trap::WORDS;
                }
                OBJ_WANDERER => {
                    if (self.int(record + wanderer::FLAGS) & WANDER_REMOVED) == 0 {
                        if self.word(ds::ANIMATION_TICK) != 0 {
                            jitter = (self.random() % JITTER_Y_RANGE) as i16 as i32;
                            self.put_word(
                                record + wanderer::Y,
                                self.int(record + wanderer::Y) + jitter,
                            );
                            self.put_word(
                                record + wanderer::Y,
                                self.int(record + wanderer::Y) - JITTER_Y_CENTER,
                            );
                            jitter = (self.random() % JITTER_X_RANGE) as i16 as i32;
                            self.put_word(
                                record + wanderer::X,
                                self.int(record + wanderer::X) + jitter,
                            );
                            self.put_word(
                                record + wanderer::X,
                                self.int(record + wanderer::X) - JITTER_X_CENTER,
                            );
                        }
                        if self.int(record + wanderer::X) < self.int(ds::LIMIT_Y) {
                            self.put_word(record + wanderer::X, self.int(ds::LIMIT_Y));
                        }
                        if self.int(record + wanderer::X) > (self.int(ds::LIMIT_X) - WANDER_MARGIN)
                        {
                            self.put_word(
                                record + wanderer::X,
                                self.int(ds::LIMIT_X) - WANDER_MARGIN,
                            );
                        }
                        if self.int(record + wanderer::Y) > WANDER_LIMIT {
                            self.put_word(record + wanderer::Y, WANDER_RESET_Y);
                        }
                        x = self.int(record + wanderer::X);
                        y = self.int(record + wanderer::Y);
                        if self.word(ds::ANIMATION_TICK) != 0 {
                            self.put_word(
                                record + wanderer::FLAGS,
                                self.int(record + wanderer::FLAGS) ^ WANDER_FRAME,
                            );
                        }
                        self.queue_sprite(
                            0,
                            x,
                            y,
                            ((self.int(record + wanderer::FLAGS) & WANDER_FRAME) + WANDER_BASE)
                                as u16 as i32,
                            0,
                        );
                        if self.int(ds::PLAYER_X) < x
                            && (x - WANDER_CONTACT_X) < self.int(ds::PLAYER_X)
                            && (self.int(ds::PLAYER_Y) - WANDER_CONTACT_Y) < y
                        {
                            self.hurt_player(LIGHT_DAMAGE);
                        }
                        if (self.int(ds::PLAYER_Y) - WANDER_SWING_Y) < y
                            && self.word(ds::ATTACK_FRAMES) == HIT_FRAME
                        {
                            if self.word(ds::PLAYER_FACES_LEFT) == 0
                                && self.int(ds::PLAYER_X) < x
                                && (x - WANDER_RIGHT_REACH) < self.int(ds::PLAYER_X)
                            {
                                self.put_word(
                                    record + wanderer::FLAGS,
                                    self.int(record + wanderer::FLAGS) | WANDER_REMOVED,
                                );
                                self.award(x, y, WANDER_POINTS);
                            }
                            if self.word(ds::PLAYER_FACES_LEFT) != 0
                                && (x + WANDER_LEFT_REACH) > self.int(ds::PLAYER_X)
                                && self.int(ds::PLAYER_X) > x
                            {
                                self.put_word(
                                    record + wanderer::FLAGS,
                                    self.int(record + wanderer::FLAGS) | WANDER_REMOVED,
                                );
                                self.award(x, y, WANDER_POINTS);
                            }
                        }
                    }
                    record = record + 2 * wanderer::WORDS;
                }
                OBJ_POWER_ITEM => {
                    if self.int(record + power_item::ACTIVE) == 1 {
                        x = self.int(record + power_item::X);
                        y = self.int(record + power_item::Y);
                        y = (y - self.word(
                            self.long(ds::SHAPES)
                                + 20 * ((self.int(
                                    ds::POWER_FRAMES + 2 * self.int(record + power_item::KIND),
                                ) + self.word(ds::SPRITE_BASE))
                                    - 1)
                                + shape::HEIGHT,
                        )) as i16 as i32;
                        self.queue_sprite(
                            0,
                            x,
                            y,
                            (self.int(ds::POWER_FRAMES + 2 * self.int(record + power_item::KIND)))
                                as u16 as i32,
                            0,
                        );
                        if (self.int(ds::PLAYER_X) + PICKUP_REACH) > x
                            && (self.int(ds::PLAYER_X) - PICKUP_REACH) < x
                            && (self.int(ds::PLAYER_Y) + PICKUP_REACH) > y
                            && (self.int(ds::PLAYER_Y) - PICKUP_BELOW) < y
                        {
                            self.put_word(record + power_item::ACTIVE, 0);
                            self.power_up(self.int(record + power_item::KIND) as u16 as i32)
                                .await;
                        }
                    }
                    record = record + 2 * power_item::WORDS;
                }
                OBJ_FLOOR_SPIKES => {
                    x = self.int(record + floor_spikes::X);
                    y = self.int(record + floor_spikes::Y);
                    self.queue_sprite(
                        0,
                        x,
                        y,
                        (self.int(ds::SPIKE_FRAMES + 2 * self.int(record + floor_spikes::FRAME)))
                            as u16 as i32,
                        0,
                    );
                    if self.int(record + floor_spikes::FRAME) != 0
                        && (x - SPIKE_LEFT) < self.int(ds::PLAYER_X)
                        && (x + SPIKE_RIGHT) > self.int(ds::PLAYER_X)
                        && (self.int(ds::PLAYER_Y) + PLAYER_FEET) > (y - 1)
                    {
                        self.hurt_player(LIGHT_DAMAGE);
                    }
                    if self.int(record + floor_spikes::FRAME) == SPIKES_FALLING {
                        self.put_word(record + floor_spikes::FRAME, SPIKES_HIDDEN);
                    }
                    if self.int(record + floor_spikes::FRAME) == SPIKES_RISING {
                        self.put_word(record + floor_spikes::FRAME, SPIKES_UP);
                    }
                    if self.word(ds::ANIMATION_TICK) != 0 {
                        self.put_word(
                            record + floor_spikes::TIMER,
                            self.int(record + floor_spikes::TIMER) + 1,
                        );
                    }
                    if self.int(record + floor_spikes::TIMER) == SPIKES_START {
                        self.put_word(record + floor_spikes::FRAME, SPIKES_RISING);
                    } else if self.int(record + floor_spikes::TIMER) == SPIKES_END {
                        self.put_word(record + floor_spikes::FRAME, SPIKES_FALLING);
                    } else if self.int(record + floor_spikes::TIMER) == SPIKES_REPEAT {
                        self.put_word(record + floor_spikes::TIMER, SPIKES_RESTART);
                    }
                    record = record + 2 * floor_spikes::WORDS;
                }
                OBJ_OFFSET_LADDER => {
                    if (self.int(ds::PLAYER_X) - LADDER_REACH) < self.int(record + offset_ladder::X)
                        && (self.int(ds::PLAYER_X) + LADDER_REACH)
                            > self.int(record + offset_ladder::X)
                    {
                        if self.word(ds::MOVE_UP) != 0 {
                            if (self.int(record + offset_ladder::TOP) + LADDER_LIP)
                                > self.int(ds::PLAYER_Y)
                                && (self.int(record + offset_ladder::TOP) + LADDER_START)
                                    < self.int(ds::PLAYER_Y)
                                && self.word(ds::CLIMBING) != 0
                            {
                                self.put_word(ds::CLIMBING, 0);
                                self.put_word(
                                    ds::PLAYER_Y,
                                    self.int(record + offset_ladder::TOP) - LADDER_CLEARANCE,
                                );
                            }
                            if self.int(record + offset_ladder::BOTTOM) == self.int(ds::PLAYER_Y) {
                                self.put_word(ds::WALK_PHASE, 0);
                                self.put_word(ds::CLIMBING, 1);
                                self.put_word(
                                    ds::PLAYER_X,
                                    self.int(record + offset_ladder::X) + LADDER_ALIGNMENT,
                                );
                                self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - CLIMB_STEP);
                            }
                        }
                        if self.word(ds::MOVE_DOWN) != 0 {
                            if self.int(record + offset_ladder::TOP) == self.int(ds::PLAYER_Y) {
                                self.put_word(
                                    ds::PLAYER_Y,
                                    self.int(record + offset_ladder::TOP) + LADDER_LIP,
                                );
                                self.put_word(ds::WALK_PHASE, 0);
                                self.put_word(ds::CLIMBING, 1);
                                self.put_word(
                                    ds::PLAYER_X,
                                    self.int(record + offset_ladder::X) + LADDER_ALIGNMENT,
                                );
                                self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) + CLIMB_STEP);
                            }
                            if (self.int(record + offset_ladder::BOTTOM) - LADDER_EXIT)
                                < self.int(ds::PLAYER_Y)
                                && self.word(ds::CLIMBING) != 0
                            {
                                self.put_word(ds::CLIMBING, 0);
                                self.put_word(
                                    ds::PLAYER_Y,
                                    self.int(record + offset_ladder::BOTTOM),
                                );
                            }
                        }
                    }
                    record = record + 2 * offset_ladder::WORDS;
                }
                // Alternate two specifications on a 32-tick cycle while preserving the
                // collectible state.
                OBJ_ALTERNATING_PATROL => {
                    if self.word(ds::ANIMATION_TICK) != 0 {
                        self.put_word(ds::PATROL_CYCLE, self.int(ds::PATROL_CYCLE) + 1);
                    }
                    self.put_word(
                        ds::PATROL_CYCLE,
                        self.int(ds::PATROL_CYCLE) & PATROL_PERIOD_MASK,
                    );
                    if self.int(ds::PATROL_CYCLE) > PATROL_SWITCH
                        && self.int(record + patrol::BODY + enemy::STATE) != COLLECTIBLE
                    {
                        self.put_word(record + patrol::BODY + enemy::HITS_OR_TIME, 0);
                        self.move_enemy(ds::ACTIVE_PATROL_SPEC, record + 2 * 1, 0);
                    } else {
                        self.move_enemy(ds::RESTING_PATROL_SPEC, record + 2 * 1, 0);
                    }
                    record = record + 2 * PATROL_WORDS;
                }
                OBJ_CONTACT_PATROL => {
                    self.move_enemy(ds::CONTACT_PATROL_SPEC, record + 2 * 1, 0);
                    enemy = record + 2 * 1;
                    if self.int(enemy + enemy::STATE) == PATROLLING
                        && (self.int(ds::PLAYER_X) + PATROL_RIGHT_EDGE) > self.int(enemy + enemy::X)
                        && (self.int(ds::PLAYER_X) - PATROL_LEFT_EDGE) < self.int(enemy + enemy::X)
                        && (self.int(ds::PLAYER_Y) + PATROL_HEIGHT) > self.int(enemy + enemy::Y)
                        && (self.int(ds::PLAYER_Y) - PATROL_HEIGHT) < self.int(enemy + enemy::Y)
                    {
                        self.hurt_player(CONTACT_DAMAGE);
                    }
                    if self.int(enemy + enemy::STATE) == COLLECTIBLE
                        && (self.int(enemy + enemy::X) + PATROL_RIGHT_EDGE) > self.int(ds::PLAYER_X)
                        && (self.int(enemy + enemy::X) - PATROL_PICKUP_LEFT)
                            < self.int(ds::PLAYER_X)
                        && (self.int(enemy + enemy::Y) - PATROL_HEIGHT) < self.int(ds::PLAYER_Y)
                        && (self.int(enemy + enemy::Y) + PATROL_HEIGHT) > self.int(ds::PLAYER_Y)
                    {
                        self.award(
                            self.int(enemy + enemy::X),
                            self.int(enemy + enemy::Y),
                            PATROL_POINTS,
                        );
                        self.put_word(enemy + enemy::STATE, REMOVED);
                        self.put_word(ds::FOOD_COUNT, self.word(ds::FOOD_COUNT) + 1);
                        self.draw_food();
                    }
                    record = record + 2 * PATROL_WORDS;
                }
                OBJ_LARGE_FOOD => {
                    if self.int(record + large_food::HITS) != 0 {
                        x = self.int(record + large_food::X);
                        y = self.int(record + large_food::Y);
                        if self.int(record + large_food::HITS) == FOOD_HITS {
                            sprite = LARGE_FOOD;
                        } else {
                            sprite = CRACKED_FOOD;
                        }
                        self.queue_sprite(0, x, y, sprite as u16 as i32, 0);
                        if (y - LARGE_FOOD_Y) == self.int(ds::PLAYER_Y)
                            && self.word(ds::ATTACK_FRAMES) == HIT_FRAME
                            && (self.word(ds::PLAYER_FACES_LEFT) != 0
                                && (x + LARGE_LEFT_REACH) > self.int(ds::PLAYER_X)
                                && self.int(ds::PLAYER_X) > x
                                || self.word(ds::PLAYER_FACES_LEFT) == 0
                                    && self.int(ds::PLAYER_X) < x
                                    && (x - LARGE_RIGHT_REACH) < self.int(ds::PLAYER_X))
                        {
                            self.club_effect();
                            self.put_word(
                                record + large_food::HITS,
                                self.int(record + large_food::HITS) - 1,
                            );
                            if self.int(record + large_food::HITS) != 0
                                && self.word(ds::STRONG_CLUB) != 0
                            {
                                self.put_word(
                                    record + large_food::HITS,
                                    self.int(record + large_food::HITS) - 1,
                                );
                            }
                            if self.int(record + large_food::HITS) == 0 {
                                self.put_word(ds::FOOD_COUNT, self.word(ds::FOOD_COUNT) + 1);
                                self.draw_food();
                                self.award(x, (y - SCORE_RISE) as i16 as i32, BREAKABLE_POINTS);
                            }
                        }
                    }
                    record = record + 2 * large_food::WORDS;
                }
                OBJ_EXTENDING_TRAP => {
                    x = self.int(record + extending_trap::X);
                    y = self.int(record + extending_trap::Y);
                    self.queue_sprite(0, x, y, TRAP_BASE, 0);
                    if self.word(ds::ANIMATION_TICK) != 0 {
                        self.put_word(
                            record + extending_trap::PHASE,
                            self.int(record + extending_trap::PHASE) + 1,
                        );
                    }
                    if self.int(record + extending_trap::PHASE) == TRAP_PERIOD {
                        self.put_word(record + extending_trap::PHASE, 0);
                    }
                    sprite = TRAP_CLOSED as i16 as i32;
                    if self.int(record + extending_trap::PHASE) > TRAP_DELAY
                        && self.int(record + extending_trap::PHASE) < TRAP_OPEN_START
                    {
                        sprite = TRAP_HALF as i16 as i32;
                    }
                    if self.int(record + extending_trap::PHASE) > TRAP_RISE
                        && self.int(record + extending_trap::PHASE) < TRAP_FALL
                    {
                        sprite = TRAP_OPEN as i16 as i32;
                    }
                    if self.int(record + extending_trap::PHASE) > TRAP_OPEN_END
                        && self.int(record + extending_trap::PHASE) < TRAP_RETRACT
                    {
                        sprite = TRAP_HALF as i16 as i32;
                    }
                    self.queue_sprite(
                        0,
                        (x + TRAP_X) as i16 as i32,
                        (y + TRAP_Y) as i16 as i32,
                        sprite as u16 as i32,
                        0,
                    );
                    if sprite == TRAP_CLOSED
                        && (y + CLOSED_TOP) > self.int(ds::PLAYER_Y)
                        && (self.int(ds::PLAYER_Y) + PLAYER_FEET) > (y + TRAP_Y)
                        && (x + CLOSED_RIGHT) > self.int(ds::PLAYER_X)
                        && (x + CLOSED_LEFT) < self.int(ds::PLAYER_X)
                    {
                        self.hurt_player(CONTACT_DAMAGE);
                    }
                    if sprite > TRAP_CLOSED
                        && (y + OPEN_TOP) > self.int(ds::PLAYER_Y)
                        && (y + OPEN_BOTTOM) < self.int(ds::PLAYER_Y)
                        && (x + OPEN_RIGHT) > self.int(ds::PLAYER_X)
                        && (x + OPEN_LEFT) < self.int(ds::PLAYER_X)
                    {
                        self.hurt_player(CONTACT_DAMAGE);
                    }
                    record = record + 2 * extending_trap::WORDS;
                }
                OBJ_AIMED_TRAP => {
                    x = self.int(record + aimed_trap::X);
                    y = self.int(record + aimed_trap::Y);
                    if self.int(record + aimed_trap::DIRECTION) == 0 {
                        self.put_word(record + aimed_trap::SHOT_X, x + MUZZLE_CENTER);
                        self.put_word(record + aimed_trap::SHOT_Y, y + MUZZLE_Y);
                        self.put_word(record + aimed_trap::DIRECTION, SHOT_DOWN);
                        if (x - AIM_BAND) > self.int(ds::PLAYER_X) {
                            self.put_word(record + aimed_trap::SHOT_X, x + MUZZLE_LEFT);
                            self.put_word(record + aimed_trap::SHOT_Y, y + MUZZLE_Y);
                            self.put_word(record + aimed_trap::DIRECTION, SHOT_LEFT);
                        }
                        if (x + AIM_BAND) < self.int(ds::PLAYER_X) {
                            self.put_word(record + aimed_trap::SHOT_X, x + MUZZLE_RIGHT);
                            self.put_word(record + aimed_trap::SHOT_Y, y + MUZZLE_Y);
                            self.put_word(record + aimed_trap::DIRECTION, SHOT_RIGHT);
                        }
                    }
                    if self.int(record + aimed_trap::SHOT_Y)
                        > (self.int(ds::PLAYER_Y) - AIMED_MARGIN)
                        && self.int(record + aimed_trap::SHOT_Y)
                            < (self.int(ds::PLAYER_Y) + AIMED_HEIGHT)
                        && self.int(record + aimed_trap::SHOT_X)
                            > (self.int(ds::PLAYER_X) - AIMED_MARGIN)
                        && self.int(record + aimed_trap::SHOT_X)
                            < (self.int(ds::PLAYER_X) + AIMED_WIDTH)
                    {
                        self.hurt_player(LIGHT_DAMAGE);
                    }
                    sprite = SHOT_FRAME_DOWN as i16 as i32;
                    self.put_word(
                        record + aimed_trap::SHOT_Y,
                        self.int(record + aimed_trap::SHOT_Y) + SHOT_STEP_Y,
                    );
                    if self.int(record + aimed_trap::DIRECTION) == SHOT_LEFT {
                        sprite = SHOT_FRAME_LEFT as i16 as i32;
                        self.put_word(
                            record + aimed_trap::SHOT_X,
                            self.int(record + aimed_trap::SHOT_X) - SHOT_STEP_X,
                        );
                        if self.int(record + aimed_trap::SHOT_X) < (-SHOT_LEFT_MARGIN) {
                            self.put_word(record + aimed_trap::DIRECTION, SHOT_IDLE);
                        }
                    }
                    if self.int(record + aimed_trap::DIRECTION) == SHOT_RIGHT {
                        sprite = SHOT_FRAME_RIGHT as i16 as i32;
                        self.put_word(
                            record + aimed_trap::SHOT_X,
                            self.int(record + aimed_trap::SHOT_X) + SHOT_STEP_X,
                        );
                        if self.int(record + aimed_trap::SHOT_X) > SCREEN_WIDTH {
                            self.put_word(record + aimed_trap::DIRECTION, SHOT_IDLE);
                        }
                    }
                    if self.int(record + aimed_trap::SHOT_Y) > (y + LAUNCHER_RELOAD_Y) {
                        launcher_frame = LAUNCHER_IDLE as i16 as i32;
                    } else {
                        launcher_frame = LAUNCHER_FIRED as i16 as i32;
                    }
                    if self.int(record + aimed_trap::SHOT_Y) > SCREEN_ROWS {
                        self.put_word(record + aimed_trap::DIRECTION, SHOT_IDLE);
                    }
                    self.queue_sprite(0, x, y, launcher_frame as u16 as i32, 0);
                    self.queue_sprite(
                        0,
                        self.int(record + aimed_trap::SHOT_X),
                        self.int(record + aimed_trap::SHOT_Y),
                        sprite as u16 as i32,
                        0,
                    );
                    record = record + 2 * aimed_trap::WORDS;
                }
                OBJ_DIAGONAL_HAZARD => {
                    x = self.int(record + diagonal_hazard::X);
                    y = self.int(record + diagonal_hazard::Y);
                    if self.int(record + diagonal_hazard::FALLING) == 0 {
                        if self.int(record + diagonal_hazard::RIGHT) == 0 {
                            x = (x - DIAGONAL_STEP) as i16 as i32;
                            sprite = UP_LEFT_FRAME;
                        } else {
                            x = (x + DIAGONAL_STEP) as i16 as i32;
                            sprite = UP_RIGHT_FRAME;
                        }
                        self.queue_sprite(0, x, y, sprite as u16 as i32, 0);
                        self.put_word(
                            record + diagonal_hazard::Y,
                            self.int(record + diagonal_hazard::Y)
                                - self.int(record + diagonal_hazard::SPEED),
                        );
                        self.put_word(
                            record + diagonal_hazard::SPEED,
                            self.int(record + diagonal_hazard::SPEED) - 1,
                        );
                        self.put_word(record + diagonal_hazard::X, x);
                        if self.int(record + diagonal_hazard::SPEED) == 0 {
                            self.put_word(record + diagonal_hazard::FALLING, 1);
                        }
                    } else {
                        if self.int(record + diagonal_hazard::RIGHT) == 0 {
                            x = (x - DIAGONAL_STEP) as i16 as i32;
                            sprite = DOWN_LEFT_FRAME;
                        } else {
                            x = (x + DIAGONAL_STEP) as i16 as i32;
                            sprite = DOWN_RIGHT_FRAME;
                        }
                        self.queue_sprite(0, x, y, sprite as u16 as i32, 0);
                        self.put_word(
                            record + diagonal_hazard::Y,
                            self.int(record + diagonal_hazard::Y)
                                + self.int(record + diagonal_hazard::SPEED),
                        );
                        self.put_word(
                            record + diagonal_hazard::SPEED,
                            self.int(record + diagonal_hazard::SPEED) + 1,
                        );
                        self.put_word(record + diagonal_hazard::X, x);
                        if self.int(record + diagonal_hazard::SPEED) == HAZARD_END_SPEED {
                            self.put_word(record + diagonal_hazard::FALLING, 0);
                            self.put_word(record + diagonal_hazard::Y, HAZARD_START_Y);
                            self.put_word(
                                record + diagonal_hazard::X,
                                self.random() % DIAGONAL_RANGE,
                            );
                        }
                    }
                    if (x - DIAGONAL_LEFT) < self.int(ds::PLAYER_X)
                        && (x + DIAGONAL_RIGHT) > self.int(ds::PLAYER_X)
                        && (self.int(record + diagonal_hazard::Y) - DIAGONAL_TOP)
                            < self.int(ds::PLAYER_Y)
                        && (self.int(record + diagonal_hazard::Y) + DIAGONAL_BOTTOM)
                            > self.int(ds::PLAYER_Y)
                    {
                        self.hurt_player(CONTACT_DAMAGE);
                    }
                    record = record + 2 * diagonal_hazard::WORDS;
                }
                OBJ_SLOW_SHOOTER => {
                    if self.int(record + slow_shooter::PHASE) < SLOW_GONE {
                        if self.int(record + slow_shooter::PHASE) == 0 {
                            self.queue_sprite(
                                0,
                                self.int(record + slow_shooter::X),
                                self.int(record + slow_shooter::Y),
                                SHOOTER_IDLE,
                                0,
                            );
                            if self.int(record + slow_shooter::FIRING) == 0
                                && self.word(ds::DEATH_PHASE) == 0
                            {
                                self.put_word(record + slow_shooter::PHASE, 1);
                            }
                        } else if self.int(record + slow_shooter::PHASE) < SLOW_HIT {
                            self.queue_sprite(
                                0,
                                self.int(record + slow_shooter::X),
                                (self.int(record + slow_shooter::Y) + SHOOTER_FIRE_Y) as i16 as i32,
                                SHOOTER_FIRE,
                                0,
                            );
                            self.put_word(
                                record + slow_shooter::PHASE,
                                self.int(record + slow_shooter::PHASE) + 1,
                            );
                            if self.int(record + slow_shooter::PHASE) == SLOW_FIRE_TICK {
                                self.put_word(record + slow_shooter::FIRING, 1);
                                self.put_word(
                                    record + slow_shooter::SHOT_X,
                                    self.int(record + slow_shooter::X) - SHOT_OFFSET_X,
                                );
                                self.put_word(
                                    record + slow_shooter::SHOT_Y,
                                    self.int(record + slow_shooter::Y) + SHOT_OFFSET_Y,
                                );
                            }
                            if self.int(record + slow_shooter::PHASE) == SLOW_RESET_TICK {
                                self.put_word(record + slow_shooter::PHASE, 0);
                            }
                        } else {
                            self.queue_sprite(
                                0,
                                self.int(record + slow_shooter::X),
                                (self.int(record + slow_shooter::Y) - SHOOTER_HURT_Y) as i16 as i32,
                                SHOOTER_HURT,
                                0,
                            );
                            self.put_word(
                                record + slow_shooter::X,
                                self.int(record + slow_shooter::X) + SHOOTER_RETREAT,
                            );
                            if self.int(record + slow_shooter::X) > SCREEN_WIDTH {
                                self.put_word(record + slow_shooter::PHASE, SLOW_GONE);
                            }
                        }
                        if self.int(record + slow_shooter::PHASE) < SLOW_HIT_WINDOW
                            && self.word(ds::ATTACK_FRAMES) == HIT_FRAME
                            && (self.int(record + slow_shooter::X) + SHOOTER_REACH)
                                > self.int(ds::PLAYER_X)
                            && (self.int(record + slow_shooter::X) - SHOOTER_LEFT_REACH)
                                < self.int(ds::PLAYER_X)
                            && (self.int(record + slow_shooter::Y) - SHOOTER_REACH)
                                < self.int(ds::PLAYER_Y)
                            && (self.int(record + slow_shooter::Y) + SHOOTER_REACH)
                                > self.int(ds::PLAYER_Y)
                        {
                            self.put_word(record + slow_shooter::PHASE, SLOW_HIT);
                            self.award(
                                self.int(record + slow_shooter::X),
                                self.int(record + slow_shooter::Y),
                                SHOOTER_POINTS,
                            );
                        }
                    }
                    if self.int(record + slow_shooter::FIRING) != 0 {
                        self.queue_sprite(
                            0,
                            self.int(record + slow_shooter::SHOT_X),
                            self.int(record + slow_shooter::SHOT_Y),
                            SHOOTER_SHOT,
                            0,
                        );
                        if self.int(record + slow_shooter::SHOT_X)
                            < (self.int(ds::PLAYER_X) + SHOT_RIGHT_EDGE)
                            && self.int(record + slow_shooter::SHOT_X)
                                > (self.int(ds::PLAYER_X) - SHOT_LEFT_EDGE)
                            && (self.int(record + slow_shooter::SHOT_Y) + SHOT_TOP_EDGE)
                                > self.int(ds::PLAYER_Y)
                            && self.int(record + slow_shooter::SHOT_Y)
                                < (self.int(ds::PLAYER_Y) + SHOT_BOTTOM_EDGE)
                        {
                            self.put_word(record + slow_shooter::FIRING, 0);
                            self.hurt_player(LIGHT_DAMAGE);
                        }
                        self.put_word(
                            record + slow_shooter::SHOT_X,
                            self.int(record + slow_shooter::SHOT_X) - SHOT_SPEED,
                        );
                        if self.int(record + slow_shooter::SHOT_X) < (-SHOT_MARGIN) {
                            self.put_word(record + slow_shooter::FIRING, 0);
                        }
                    }
                    record = record + 2 * slow_shooter::WORDS;
                }
                OBJ_STAGE_THREE_PATROL => {
                    self.move_enemy(ds::STAGE_THREE_PATROL_SPEC, record + 2 * 1, 0);
                    record = record + 2 * PATROL_WORDS;
                }
                OBJ_STAGE_THREE_HEAVY => {
                    self.move_enemy(ds::STAGE_THREE_HEAVY_SPEC, record + 2 * 1, 0);
                    record = record + 2 * PATROL_WORDS;
                }
                OBJ_PAIRED_ANIMATION => {
                    self.queue_sprite(
                        0,
                        self.int(record + paired_animation::FIRST_X),
                        PAIR_FIRST_Y,
                        self.int(record + paired_animation::FIRST_FRAME) as u16 as i32,
                        0,
                    );
                    if self.word(ds::ANIMATION_TICK) != 0 {
                        self.put_word(
                            record + paired_animation::FIRST_TICK,
                            self.int(record + paired_animation::FIRST_TICK) + 1,
                        );
                    }
                    if self.int(record + paired_animation::FIRST_TICK) == PAIR_FRAME_TICKS {
                        self.put_word(record + paired_animation::FIRST_TICK, 0);
                        self.put_word(
                            record + paired_animation::FIRST_FRAME,
                            self.int(record + paired_animation::FIRST_FRAME) + 1,
                        );
                        if self.int(record + paired_animation::FIRST_FRAME) == PAIR_FIRST_LIMIT {
                            self.put_word(record + paired_animation::FIRST_FRAME, PAIR_FIRST_START);
                            self.put_word(
                                record + paired_animation::FIRST_X,
                                (self.random()
                                    % (self.int(record + paired_animation::RIGHT)
                                        - self.int(record + paired_animation::LEFT)))
                                    + self.int(record + paired_animation::LEFT),
                            );
                        }
                    }
                    self.queue_sprite(
                        0,
                        self.int(record + paired_animation::SECOND_X),
                        PAIR_SECOND_Y,
                        self.int(record + paired_animation::SECOND_FRAME) as u16 as i32,
                        0,
                    );
                    if self.word(ds::ANIMATION_TICK) != 0 {
                        self.put_word(
                            record + paired_animation::SECOND_TICK,
                            self.int(record + paired_animation::SECOND_TICK) + 1,
                        );
                    }
                    if self.int(record + paired_animation::SECOND_TICK) == PAIR_FRAME_TICKS {
                        self.put_word(record + paired_animation::SECOND_TICK, 0);
                        self.put_word(
                            record + paired_animation::SECOND_FRAME,
                            self.int(record + paired_animation::SECOND_FRAME) + 1,
                        );
                        if self.int(record + paired_animation::SECOND_FRAME) == PAIR_SECOND_LIMIT {
                            self.put_word(
                                record + paired_animation::SECOND_FRAME,
                                PAIR_SECOND_START,
                            );
                            self.put_word(
                                record + paired_animation::SECOND_X,
                                (self.random()
                                    % (self.int(record + paired_animation::RIGHT)
                                        - self.int(record + paired_animation::LEFT)))
                                    + self.int(record + paired_animation::LEFT),
                            );
                        }
                    }
                    record = record + 2 * paired_animation::WORDS;
                }
                OBJ_RANDOM_HAZARD => {
                    if self.int(record + random_hazard::FALLING) == 0 {
                        self.queue_sprite(
                            0,
                            self.int(record + random_hazard::X),
                            self.int(record + random_hazard::Y),
                            HAZARD_RISING,
                            0,
                        );
                        self.put_word(
                            record + random_hazard::Y,
                            self.int(record + random_hazard::Y)
                                - self.int(record + random_hazard::SPEED),
                        );
                        self.put_word(
                            record + random_hazard::SPEED,
                            self.int(record + random_hazard::SPEED) - 1,
                        );
                        if self.int(record + random_hazard::SPEED) == 0 {
                            self.put_word(record + random_hazard::FALLING, 1);
                        }
                    } else {
                        self.queue_sprite(
                            0,
                            self.int(record + random_hazard::X),
                            self.int(record + random_hazard::Y),
                            HAZARD_FALLING,
                            0,
                        );
                        self.put_word(
                            record + random_hazard::Y,
                            self.int(record + random_hazard::Y)
                                + self.int(record + random_hazard::SPEED),
                        );
                        self.put_word(
                            record + random_hazard::SPEED,
                            self.int(record + random_hazard::SPEED) + 1,
                        );
                        if self.int(record + random_hazard::SPEED) == HAZARD_END_SPEED {
                            self.put_word(record + random_hazard::FALLING, 0);
                            self.put_word(record + random_hazard::Y, HAZARD_START_Y);
                            self.put_word(
                                record + random_hazard::X,
                                (self.random()
                                    % (self.int(record + random_hazard::RIGHT)
                                        - self.int(record + random_hazard::LEFT)))
                                    + self.int(record + random_hazard::LEFT),
                            );
                        }
                    }
                    if (self.int(record + random_hazard::X) - ARC_LEFT) < self.int(ds::PLAYER_X)
                        && (self.int(record + random_hazard::X) + ARC_RIGHT)
                            > self.int(ds::PLAYER_X)
                        && (self.int(record + random_hazard::Y) - ARC_HEIGHT)
                            < self.int(ds::PLAYER_Y)
                        && (self.int(record + random_hazard::Y) + ARC_HEIGHT)
                            > self.int(ds::PLAYER_Y)
                    {
                        self.hurt_player(CONTACT_DAMAGE);
                    }
                    record = record + 2 * random_hazard::WORDS;
                }
                OBJ_SPRING => {
                    x = self.int(record + spring::X);
                    y = self.int(record + spring::Y);
                    sprite = SPRING_FRAME as i16 as i32;
                    if (self.int(ds::PLAYER_X) + SPRING_RIGHT) > x
                        && (x + SPRING_LEFT) > self.int(ds::PLAYER_X)
                        && (y - SPRING_CONTACT) == self.int(ds::PLAYER_Y)
                        && self.word(ds::LAUNCHED) == 0
                    {
                        sprite = (sprite + 1) as i16 as i32;
                        self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) + SPRING_PUSH);
                        self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - SPRING_KICK);
                        self.put_word(ds::SAVED_POWER, self.word(ds::JUMP_POWER));
                        self.put_word(ds::JUMP_POWER, TEMP_SPRING_JUMP);
                        self.put_word(ds::LAUNCHED, 1);
                        y = (y - SPRING_OFFSET) as i16 as i32;
                    }
                    self.queue_sprite(
                        0,
                        x,
                        (y + SPRING_OFFSET) as i16 as i32,
                        sprite as u16 as i32,
                        0,
                    );
                    record = record + 2 * spring::WORDS;
                }
                // An idle enemy outside the activation radius draws a single sleeping
                // pose without advancing its patrol.
                OBJ_SLEEPING_PATROL => {
                    enemy = record + 2 * 1;
                    if self.int(enemy + enemy::STATE) != WAITING
                        || ((self.int(ds::PLAYER_X) - self.int(enemy + enemy::X)) as i16 as i32)
                            .abs()
                            <= WAKE_DISTANCE
                    {
                        self.move_enemy(ds::SLEEPER_SPEC, enemy, 0);
                    }
                    if self.int(enemy + enemy::STATE) == WAITING {
                        self.queue_sprite(
                            0,
                            self.int(enemy + enemy::X),
                            self.int(enemy + enemy::Y),
                            SLEEP_FRAME,
                            0,
                        );
                    }
                    record = record + 2 * PATROL_WORDS;
                }
                OBJ_FINAL_PATROL => {
                    self.move_enemy(ds::FINAL_PATROL_SPEC, record + 2 * 1, 0);
                    record = record + 2 * PATROL_WORDS;
                }
                _ => {}
            }
        }
    }
}
