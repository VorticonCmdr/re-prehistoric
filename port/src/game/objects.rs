//! Room record initialization, enemy state machines, player physics, pickups and in-game HUD.
use super::*;
const FIRST_BIT: i32 = 128;
const PLANE_X_SHIFT: i32 = 3;
const RESTORE_JUMP: i32 = 128;
const MOUNT_FRONT: i32 = 117;
const HAZARD_HITS: i32 = 3;
const CEILING_START_RANGE: i32 = 15;
const TRAP_START_RANGE: i32 = 10;
const PAIR_SEED_RANGE: i32 = 2;
const CONTACT_SHAPE: i32 = 129;
const EXIT_INSET: i32 = 15;
const EXIT_Y: i32 = 115;
const EXIT_SHAPE: i32 = 142;
const POINTS_RISE: i32 = 4;
const POINT_VALUES: i32 = 5;
const POINT_FRAME_BASE: i32 = 33;
const POINT_TICKS: i32 = 10;
const END_EFFECT_SEARCH: i32 = 20;
const SHOT_STEP: i32 = 8;
const SHOT_FRAME: i32 = 109;
const SHOT_RIGHT: i32 = 25;
const SHOT_LEFT: i32 = 10;
const SHOT_TOP: i32 = 13;
const SHOT_BOTTOM: i32 = 16;
const PATROL_LEFT: i32 = 20;
const PATROL_RIGHT: i32 = 275;
const MIN_ENEMY_TIME: i32 = 100;
const DEFAULT_ENEMY_TIME: i32 = 8000;
const PATROL_WIDTH: i32 = 20;
const BODY_ABOVE: i32 = 10;
const BODY_BELOW: i32 = 15;
const WAKE_X: i32 = 2;
const APPEAR_OFFSET: i32 = 2;
const APPEAR_FRAMES: i32 = 2;
const PATROL_STEP: i32 = 4;
const TURN_CHANCES: i32 = 20;
const TURN_ROLL_A: i32 = 2;
const TURN_ROLL_B: i32 = 12;
const TURN_ROLL_C: i32 = 16;
const WALK_FRAME_MASK: i32 = 7;
const SHOT_TOLERANCE: i32 = 5;
const SHOT_Y_OFFSET: i32 = 4;
const FIRING_POSE: i32 = 2;
const CLOSE_REACH: i32 = 3;
const KNOCKBACK_STEP: i32 = 8;
const KNOCKBACK_FRAMES: i32 = 2;
const FOOD_TICKS: i32 = 40;
const FOOD_BLINK_TICKS: i32 = 20;
const FOOD_FLASH_X: i32 = 3;
const FOOD_FLASH_Y: i32 = 8;
const FOOD_FLASH: i32 = 105;
const PICKUP_LEFT: i32 = 10;
const PICKUP_TOP: i32 = 30;
const PICKUP_HEIGHT: i32 = 23;
const TIME_BONUS: i32 = 30;
const MAX_LIVES: i32 = 99;
const SHIELD_DURATION: i32 = 99;
const READY_LIMIT: i32 = 18;
const READY_PRIORITY: i32 = 15;
const READY_X: i32 = 128;
const READY_Y: i32 = 100;
const READY_FRAME: i32 = 133;
const GO_PRIORITY: i32 = 14;
const GO_X: i32 = 162;
const GO_Y: i32 = 97;
const GO_FRAME: i32 = 134;
const SHIELD_CLIMB: i32 = 4;
const SHIELD_BASE: i32 = 128;
const SHIELD_FLASH_X: i32 = 6;
const SHIELD_FLASH_Y: i32 = 10;
const SHIELD_FLASH: i32 = 141;
const HUD_BACKGROUND: i32 = 4;
const SCORE_DIGITS: i32 = 6;
const HUD_WHITE: i32 = 15;
const SCORE_X: i32 = 48;
const HUD_BASELINE: i32 = 8;
const HEALTH_LABEL_X: i32 = 4;
const HEALTH_LABEL_Y: i32 = 18;
const HEALTH_BAR_WIDTH: i32 = 42;
const HEALTH_BAR_X: i32 = 64;
const HEALTH_BAR_Y: i32 = 10;
const HEALTH_BAR_HEIGHT: i32 = 7;
const HEALTH_FIRST_TICK: i32 = 2;
const HUD_CGA_INK: i32 = 2;
const HUD_COLOR_INK: i32 = 5;
const HEALTH_TICK_X: i32 = 63;
const HEALTH_TICK_Y: i32 = 11;
const HEALTH_TICK_WIDTH: i32 = 2;
const HEALTH_TICK_HEIGHT: i32 = 5;
const HEALTH_STEP: i32 = 4;
const COUNTER_DIGITS: i32 = 2;
const LIVES_X: i32 = 232;
const LOW_TIME: i32 = 11;
const CLOCK_X: i32 = 296;
const FOOD_BAR_X: i32 = 128;
const FOOD_CAPACITY: i32 = 46;
const FOOD_BAR_HEIGHT: i32 = 6;
const FOOD_BAR_FILL: i32 = 5;
const FOOD_BAR_INNER_X: i32 = 129;
const FOOD_BAR_INNER_WIDTH: i32 = 45;
const FOOD_BAR_RIGHT: i32 = 174;
const FOOD_FIRST_TICK: i32 = 136;
const FOOD_TICKS_COUNT: i32 = 5;
const FOOD_TICK_Y: i32 = 3;
const FOOD_TICK_HEIGHT: i32 = 2;
const FOOD_TICK_STEP: i32 = 7;
const HIT_SHIELD: i32 = 19;
const MOUNT_HEIGHT: i32 = 30;
const MOUNT_RISE: i32 = 8;
const GHOST_FRAME_BASE: i32 = 39;
const RESTART_TIME: i32 = 50;
const RESTART_BONUS: i32 = 10;
const MOUNT_DRIFT: i32 = 2;
const MOUNT_MIN_X: i32 = 4;
const MOUNT_STEP: i32 = 5;
const MOUNT_SAVE_Y: i32 = 100;
const ENTRY_OFFSET: i32 = 4;
const ENTRY_FRAME_BASE: i32 = 44;
const CLIMB_BASE: i32 = 16;
const FOOT_LEFT: i32 = 8;
const FOOT_RIGHT: i32 = 23;
const AIR_FRAME: i32 = 4;
const TURN_FRAME: i32 = 135;
const OBJ_END_ROOM: i32 = 0;
const OBJ_END_LEVEL: i32 = 255;
const APPEARING: i32 = 1;
const KNOCKED_BACK: i32 = 4;
const POSITION_WORDS: i32 = 3;
const LADDER_WORDS: i32 = 4;
const FOOD_WORDS: i32 = 5;
const PRIZE_WORDS: i32 = 6;
const SHOOTER_WORDS: i32 = 7;
const LIFT_WORDS: i32 = 8;
const FLYER_WORDS: i32 = 9;
const DIAGONAL_DRAW_WORDS: i32 = 5;
const POWER_JUMP: i32 = 0;
const POWER_CLEAR: i32 = 1;
const POWER_TIME: i32 = 2;
const POWER_LIFE: i32 = 3;
const POWER_SHIELD: i32 = 4;
const POWER_CLUB: i32 = 5;
const HAZARD_SPEED_RANGE: i32 = 5;
const HAZARD_BASE_SPEED: i32 = 16;
const FOOD_HIDDEN: i32 = 2;

impl Game {
    // Reset mutable words in place, keeping the original spawn data. The same
    // records persist across room changes until the stage restarts.
    pub(super) fn init_room_objects(&self, list: i32) {
        let mut enemy: i32;
        self.put_long(ds::ROOM_OBJECTS, list);
        while self.int(self.long(ds::ROOM_OBJECTS)) != OBJ_END_LEVEL {
            match self.int(self.long(ds::ROOM_OBJECTS)) {
                OBJ_END_ROOM => {
                    self.put_long(ds::ROOM_OBJECTS, self.long(ds::ROOM_OBJECTS) + 2);
                }
                OBJ_PRIZE_BOX => {
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + prize_box::TIMER,
                        self.int(self.long(ds::ROOM_OBJECTS) + prize_box::INITIAL_TIMER),
                    );
                    self.put_word(self.long(ds::ROOM_OBJECTS) + prize_box::PRIZE, 0);
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * prize_box::WORDS,
                    );
                }
                OBJ_BREAKABLE_HAZARD => {
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + breakable_hazard::HITS,
                        HAZARD_HITS,
                    );
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * breakable_hazard::WORDS,
                    );
                }
                OBJ_HIDDEN_FOOD => {
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + hidden_food::STATE,
                        FOOD_HIDDEN,
                    );
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * hidden_food::WORDS,
                    );
                }
                OBJ_VERTICAL_HAZARD => {
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + vertical_hazard::Y,
                        HAZARD_START_Y,
                    );
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + vertical_hazard::SPEED,
                        (self.random() % HAZARD_SPEED_RANGE) + HAZARD_BASE_SPEED,
                    );
                    self.put_word(self.long(ds::ROOM_OBJECTS) + vertical_hazard::FALLING, 0);
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * vertical_hazard::WORDS,
                    );
                }
                OBJ_FLYER => {
                    self.put_word(self.long(ds::ROOM_OBJECTS) + flyer::LANE, 0);
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + flyer::FRAME,
                        self.int(self.long(ds::ROOM_OBJECTS) + flyer::LANE),
                    );
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + flyer::STATE,
                        self.int(self.long(ds::ROOM_OBJECTS) + flyer::FRAME),
                    );
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * flyer::WORDS,
                    );
                }
                OBJ_LIFT => {
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + lift::Y,
                        self.int(self.long(ds::ROOM_OBJECTS) + lift::START_Y),
                    );
                    self.put_word(self.long(ds::ROOM_OBJECTS) + lift::DESCENDING, 0);
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * lift::WORDS,
                    );
                }
                OBJ_ANIMATED_HAZARD => {
                    self.put_word(self.long(ds::ROOM_OBJECTS) + animated_hazard::FRAME, 0);
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * animated_hazard::WORDS,
                    );
                }
                OBJ_CEILING_TRAP => {
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + ceiling_trap::PHASE,
                        self.random() % CEILING_START_RANGE,
                    );
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * ceiling_trap::WORDS,
                    );
                }
                OBJ_WANDERER => {
                    self.put_word(self.long(ds::ROOM_OBJECTS) + wanderer::FLAGS, 0);
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + wanderer::X,
                        self.int(self.long(ds::ROOM_OBJECTS) + wanderer::START_X),
                    );
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + wanderer::Y,
                        self.int(self.long(ds::ROOM_OBJECTS) + wanderer::START_Y),
                    );
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * wanderer::WORDS,
                    );
                }
                OBJ_FOOD | OBJ_POWER_ITEM => {
                    self.put_word(self.long(ds::ROOM_OBJECTS) + power_item::ACTIVE, 1);
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * food::WORDS,
                    );
                }
                OBJ_FLOOR_SPIKES => {
                    self.put_word(self.long(ds::ROOM_OBJECTS) + floor_spikes::TIMER, 0);
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + floor_spikes::FRAME,
                        self.int(self.long(ds::ROOM_OBJECTS) + floor_spikes::TIMER),
                    );
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * floor_spikes::WORDS,
                    );
                }
                OBJ_BREAKABLE_FOOD | OBJ_LARGE_FOOD => {
                    self.put_word(self.long(ds::ROOM_OBJECTS) + large_food::HITS, FOOD_HITS);
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * breakable_food::WORDS,
                    );
                }
                OBJ_EXTENDING_TRAP => {
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + extending_trap::PHASE,
                        self.random() % TRAP_START_RANGE,
                    );
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * extending_trap::WORDS,
                    );
                }
                OBJ_LADDER | OBJ_DECORATION | OBJ_BONUS_DOOR | OBJ_RIGHT_EXIT
                | OBJ_OFFSET_LADDER => {
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * offset_ladder::WORDS,
                    );
                }
                OBJ_AIMED_TRAP => {
                    self.put_word(self.long(ds::ROOM_OBJECTS) + aimed_trap::DIRECTION, 0);
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * aimed_trap::WORDS,
                    );
                }
                OBJ_DIAGONAL_HAZARD => {
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + diagonal_hazard::Y,
                        HAZARD_START_Y,
                    );
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + diagonal_hazard::SPEED,
                        (self.random() % HAZARD_SPEED_RANGE) + HAZARD_BASE_SPEED,
                    );
                    self.put_word(self.long(ds::ROOM_OBJECTS) + diagonal_hazard::FALLING, 0);
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + diagonal_hazard::X,
                        self.random() % DIAGONAL_RANGE,
                    );
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * diagonal_hazard::WORDS,
                    );
                }
                OBJ_LEFT_SHOOTER | OBJ_SLOW_SHOOTER => {
                    self.put_word(self.long(ds::ROOM_OBJECTS) + slow_shooter::FIRING, 0);
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + slow_shooter::PHASE,
                        self.int(self.long(ds::ROOM_OBJECTS) + slow_shooter::FIRING),
                    );
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * left_shooter::WORDS,
                    );
                }
                OBJ_PAIRED_ANIMATION => {
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + paired_animation::FIRST_X,
                        (self.random()
                            % (self.int(self.long(ds::ROOM_OBJECTS) + paired_animation::RIGHT)
                                - self.int(self.long(ds::ROOM_OBJECTS) + paired_animation::LEFT)))
                            + self.int(self.long(ds::ROOM_OBJECTS) + paired_animation::LEFT),
                    );
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + paired_animation::SECOND_X,
                        (self.random()
                            % (self.int(self.long(ds::ROOM_OBJECTS) + paired_animation::RIGHT)
                                - self.int(self.long(ds::ROOM_OBJECTS) + paired_animation::LEFT)))
                            + self.int(self.long(ds::ROOM_OBJECTS) + paired_animation::LEFT),
                    );
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + paired_animation::FIRST_FRAME,
                        PAIR_FIRST_START,
                    );
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + paired_animation::SECOND_FRAME,
                        PAIR_SECOND_START,
                    );
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + paired_animation::FIRST_TICK,
                        self.random() % PAIR_SEED_RANGE,
                    );
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + paired_animation::SECOND_TICK,
                        self.random() % PAIR_SEED_RANGE,
                    );
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * paired_animation::WORDS,
                    );
                }
                OBJ_RANDOM_HAZARD => {
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + random_hazard::Y,
                        HAZARD_START_Y,
                    );
                    self.put_word(
                        self.long(ds::ROOM_OBJECTS) + random_hazard::SPEED,
                        (self.random() % HAZARD_SPEED_RANGE) + HAZARD_BASE_SPEED,
                    );
                    self.put_word(self.long(ds::ROOM_OBJECTS) + random_hazard::FALLING, 0);
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * random_hazard::WORDS,
                    );
                }
                OBJ_TRAVEL_SPRITES => {
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * travel_sprites::WORDS,
                    );
                }
                OBJ_CONTACT_HAZARD | OBJ_SPRING => {
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * contact_hazard::WORDS,
                    );
                }
                OBJ_STAGE_ONE_PATROL
                | OBJ_SHOOTING_PATROL
                | OBJ_STAGE_ONE_HEAVY
                | OBJ_STAGE_ONE_WIDE
                | OBJ_ALTERNATING_PATROL
                | OBJ_CONTACT_PATROL
                | OBJ_STAGE_THREE_PATROL
                | OBJ_STAGE_THREE_HEAVY
                | OBJ_SLEEPING_PATROL
                | OBJ_FINAL_PATROL => {
                    enemy = self.long(ds::ROOM_OBJECTS) + 2 * 1;
                    self.put_word(enemy + enemy::STATE, self.int(enemy + enemy::INITIAL));
                    self.put_word(
                        enemy + enemy::RESPAWNS,
                        self.int(enemy + enemy::INITIAL_LIVES),
                    );
                    self.put_word(enemy + enemy::X, self.int(enemy + enemy::START_X));
                    self.put_word(enemy + enemy::Y, self.int(enemy + enemy::START_Y));
                    self.put_word(enemy + enemy::FRAME, 0);
                    self.put_word(enemy + enemy::HITS_OR_TIME, 0);
                    self.put_long(
                        ds::ROOM_OBJECTS,
                        self.long(ds::ROOM_OBJECTS) + 2 * PATROL_WORDS,
                    );
                }
                _ => {}
            }
        }
    }

    pub(super) fn queue_gate(&self, room: i32) {
        if self.word(ds::ROOM_NUMBER) == room && self.word(ds::FOOD_COUNT) < EXIT_FOOD {
            self.queue_sprite(0, GATE_X, GATE_Y, GATE_LEFT, 0);
            self.queue_sprite(0, GATE_END_X, GATE_Y, GATE_RIGHT, 0);
        }
    }

    // The room number counts zero tags. Walk by the size of each record,
    // including its type word.
    // Word counts from the room selector are also used when indexing doors.
    fn record_words(kind: i32) -> i32 {
        match kind {
            OBJ_END_ROOM => 1,
            OBJ_LIFT => LIFT_WORDS,
            OBJ_HIDDEN_FOOD | OBJ_FOOD | OBJ_VERTICAL_HAZARD | OBJ_POWER_ITEM
            | OBJ_FLOOR_SPIKES => FOOD_WORDS,
            OBJ_LADDER | OBJ_BREAKABLE_FOOD | OBJ_BREAKABLE_HAZARD | OBJ_DECORATION
            | OBJ_BONUS_DOOR | OBJ_ANIMATED_HAZARD | OBJ_CEILING_TRAP | OBJ_OFFSET_LADDER
            | OBJ_LARGE_FOOD | OBJ_EXTENDING_TRAP | OBJ_RIGHT_EXIT => LADDER_WORDS,
            OBJ_PRIZE_BOX | OBJ_WANDERER | OBJ_AIMED_TRAP | OBJ_DIAGONAL_HAZARD => PRIZE_WORDS,
            OBJ_FLYER | OBJ_PAIRED_ANIMATION => FLYER_WORDS,
            OBJ_TRAVEL_SPRITES | OBJ_LEFT_SHOOTER | OBJ_SLOW_SHOOTER | OBJ_RANDOM_HAZARD => {
                SHOOTER_WORDS
            }
            OBJ_CONTACT_HAZARD | OBJ_SPRING => POSITION_WORDS,
            OBJ_STAGE_ONE_PATROL
            | OBJ_SHOOTING_PATROL
            | OBJ_STAGE_ONE_HEAVY
            | OBJ_STAGE_ONE_WIDE
            | OBJ_ALTERNATING_PATROL
            | OBJ_CONTACT_PATROL
            | OBJ_STAGE_THREE_PATROL
            | OBJ_STAGE_THREE_HEAVY
            | OBJ_SLEEPING_PATROL
            | OBJ_FINAL_PATROL => PATROL_WORDS,
            _ => panic!("Unknown object record {kind}"),
        }
    }

    pub(super) fn select_room(&self, list: i32, mut room: i32) {
        let mut record = list;
        while room != 0 {
            let kind = self.int(record);
            if kind == OBJ_END_ROOM {
                room -= 1;
            }
            record += 2 * Self::record_words(kind);
        }
        self.put_long(ds::ROOM_OBJECTS, record);
    }

    pub(super) fn index_rooms(&self, list: i32) -> Vec<Vec<i32>> {
        let mut rooms = Vec::new();
        let mut doors = Vec::new();
        let mut record = list;
        while record < ds::BONUS_LINES {
            let kind = self.int(record);
            match kind {
                OBJ_END_LEVEL => break,
                OBJ_END_ROOM => rooms.push(std::mem::take(&mut doors)),
                OBJ_BONUS_DOOR => {
                    let target = self.word(record + bonus_door::DESTINATION);
                    if target != SPECIAL_DESTINATION {
                        doors.push(target);
                    }
                }
                _ => {}
            }
            record += 2 * Self::record_words(kind);
        }
        rooms
    }

    pub(super) fn start_room(&self) {
        let mut record: i32;
        record = self.long(ds::ROOM_OBJECTS);
        while self.int(record) != 0 {
            match self.int(record) {
                OBJ_CONTACT_HAZARD => {
                    self.draw_sprite(
                        self.int(record + contact_hazard::X),
                        self.int(record + contact_hazard::Y),
                        (self.word(ds::SPRITE_BASE) + CONTACT_SHAPE) as u16 as i32,
                        0,
                        ds::PAGE2,
                    );
                    record = record + 2 * contact_hazard::WORDS;
                }
                OBJ_LIFT => {
                    record = record + 2 * lift::WORDS;
                }
                OBJ_RIGHT_EXIT => {
                    self.draw_sprite(
                        (self.int(ds::LIMIT_X) - EXIT_INSET) as i16 as i32,
                        EXIT_Y,
                        (self.word(ds::SPRITE_BASE) + EXIT_SHAPE) as u16 as i32,
                        0,
                        ds::PAGE2,
                    );
                    record = record + 2 * right_exit::WORDS;
                }
                OBJ_LADDER | OBJ_BREAKABLE_FOOD | OBJ_BREAKABLE_HAZARD | OBJ_DECORATION
                | OBJ_BONUS_DOOR | OBJ_ANIMATED_HAZARD | OBJ_CEILING_TRAP | OBJ_OFFSET_LADDER
                | OBJ_LARGE_FOOD | OBJ_EXTENDING_TRAP => {
                    record = record + 2 * LADDER_WORDS;
                }
                OBJ_PRIZE_BOX | OBJ_WANDERER | OBJ_AIMED_TRAP => {
                    record = record + 2 * PRIZE_WORDS;
                }
                OBJ_HIDDEN_FOOD | OBJ_FOOD | OBJ_VERTICAL_HAZARD | OBJ_POWER_ITEM
                | OBJ_FLOOR_SPIKES | OBJ_DIAGONAL_HAZARD => {
                    record = record + 2 * DIAGONAL_DRAW_WORDS;
                }
                OBJ_FLYER | OBJ_PAIRED_ANIMATION => {
                    record = record + 2 * FLYER_WORDS;
                }
                OBJ_TRAVEL_SPRITES | OBJ_LEFT_SHOOTER | OBJ_SLOW_SHOOTER | OBJ_RANDOM_HAZARD => {
                    record = record + 2 * SHOOTER_WORDS;
                }
                OBJ_SPRING => {
                    record = record + 2 * spring::WORDS;
                }
                OBJ_STAGE_ONE_PATROL
                | OBJ_SHOOTING_PATROL
                | OBJ_STAGE_ONE_HEAVY
                | OBJ_STAGE_ONE_WIDE
                | OBJ_ALTERNATING_PATROL
                | OBJ_CONTACT_PATROL
                | OBJ_STAGE_THREE_PATROL
                | OBJ_STAGE_THREE_HEAVY
                | OBJ_SLEEPING_PATROL
                | OBJ_FINAL_PATROL => {
                    record = record + 2 * PATROL_WORDS;
                }
                _ => {}
            }
        }
    }

    pub(super) fn draw_effects(&self) {
        let mut slot: i32;
        slot = 0;
        while slot < EFFECT_SLOTS {
            if self.word(ds::EFFECTS + 8 * slot + effect::ACTIVE) != 0 {
                self.put_word(
                    ds::EFFECTS + 8 * slot + effect::ACTIVE,
                    self.word(ds::EFFECTS + 8 * slot + effect::ACTIVE) - 1,
                );
                self.queue_sprite(
                    0,
                    self.int(ds::EFFECTS + 8 * slot + effect::X),
                    self.int(ds::EFFECTS + 8 * slot + effect::Y),
                    self.word(ds::EFFECTS + 8 * slot + effect::FRAME),
                    0,
                );
                self.put_word(
                    ds::EFFECTS + 8 * slot + effect::Y,
                    self.int(ds::EFFECTS + 8 * slot + effect::Y) - POINTS_RISE,
                );
            }
            slot = (slot + 1) as u16 as i32;
        }
    }

    // Score immediately. Only point values with a matching sprite get a floating
    // label in one of the ten effect slots.
    pub(super) fn award(&self, x: i32, y: i32, points: i32) {
        let mut slot: i32;
        let mut frame: i32;
        self.put_long(ds::SCORE, self.long(ds::SCORE) + points);
        self.draw_score();
        frame = 0;
        slot = 0;
        while slot < POINT_VALUES {
            if self.word(ds::POINT_VALUES + 2 * slot) == points {
                frame = (slot + 1) as u16 as i32;
            }
            slot = (slot + 1) as u16 as i32;
        }
        if frame != 0 {
            self.bonus_effect();
            frame = (frame + POINT_FRAME_BASE) as u16 as i32;
            slot = 0;
            while slot < EFFECT_SLOTS {
                if self.word(ds::EFFECTS + 8 * slot + effect::ACTIVE) == 0 {
                    self.put_word(ds::EFFECTS + 8 * slot + effect::ACTIVE, POINT_TICKS);
                    self.put_word(ds::EFFECTS + 8 * slot + effect::X, x);
                    self.put_word(ds::EFFECTS + 8 * slot + effect::Y, y);
                    self.put_word(ds::EFFECTS + 8 * slot + effect::FRAME, frame);
                    slot = END_EFFECT_SEARCH;
                }
                slot = (slot + 1) as u16 as i32;
            }
        }
    }

    pub(super) fn move_projectile(&self) {
        if self.word(ds::PROJECTILE_DIRECTION) != 0 {
            if self.word(ds::PROJECTILE_DIRECTION) == 1 {
                self.put_word(ds::PROJECTILE_X, self.int(ds::PROJECTILE_X) + SHOT_STEP);
                if self.int(ds::PROJECTILE_X) > SCREEN_WIDTH {
                    self.put_word(ds::PROJECTILE_DIRECTION, 0);
                }
            } else {
                self.put_word(ds::PROJECTILE_X, self.int(ds::PROJECTILE_X) - SHOT_STEP);
                if self.int(ds::PROJECTILE_X) < 0 {
                    self.put_word(ds::PROJECTILE_DIRECTION, 0);
                }
            }
            if self.word(ds::PROJECTILE_DIRECTION) != 0 {
                self.queue_sprite(
                    0,
                    self.int(ds::PROJECTILE_X),
                    self.int(ds::PROJECTILE_Y),
                    SHOT_FRAME,
                    (self.word(ds::PROJECTILE_DIRECTION) - 1) as u16 as i32,
                );
                if (self.int(ds::PLAYER_X) + SHOT_RIGHT) > self.int(ds::PROJECTILE_X)
                    && (self.int(ds::PLAYER_X) - SHOT_LEFT) < self.int(ds::PROJECTILE_X)
                    && (self.int(ds::PLAYER_Y) - SHOT_TOP) < self.int(ds::PROJECTILE_Y)
                    && (self.int(ds::PLAYER_Y) + SHOT_BOTTOM) > self.int(ds::PROJECTILE_Y)
                    && self.word(ds::BONUS_ENTRY) == 0
                {
                    self.put_word(ds::PROJECTILE_DIRECTION, 0);
                    self.hurt_player(LIGHT_DAMAGE);
                }
            }
        }
    }

    // Each enemy specification starts with sixteen words of geometry, reward and
    // frame data. The remaining words index the walk cycle. The release reads
    // three unused slots while advancing the pointer.
    pub(super) fn move_enemy(&self, spec: i32, enemy: i32, shoots: i32) {
        const SPEC_WORDS: i32 = 16;
        let [center, reach, _reserved_step, width, height, radius, left_reach, points, food, appear, _spare_appear, walk, _spare_walk, hurt, strength, reverse] =
            std::array::from_fn(|i| self.int(spec + 2 * i as i32));
        let walk_cycle = spec + 2 * SPEC_WORDS;
        let turn_roll: i32;
        let mut fired: i32;
        if self.word(ds::CLEAR_ENEMIES) != 0 {
            self.put_word(enemy + enemy::RESPAWNS, 0);
            if self.int(enemy + enemy::STATE) != REMOVED {
                self.put_word(enemy + enemy::STATE, COLLECTIBLE);
                if self.int(enemy + enemy::HITS_OR_TIME) < MIN_ENEMY_TIME {
                    self.put_word(enemy + enemy::HITS_OR_TIME, DEFAULT_ENEMY_TIME);
                }
            }
        }
        if (self.int(enemy + enemy::RESPAWNS) != 0 || self.int(enemy + enemy::STATE) < REMOVED)
            && (self.int(ds::PLAYER_X) + PATROL_WIDTH) > self.int(enemy + enemy::START_X)
            && (self.int(ds::PLAYER_X) - radius) < self.int(enemy + enemy::START_X)
            && (self.int(ds::PLAYER_Y) + BODY_ABOVE) > self.int(enemy + enemy::START_Y)
            && (self.int(ds::PLAYER_Y) - BODY_BELOW) < self.int(enemy + enemy::START_Y)
            && self.word(ds::BONUS_ENTRY) != 0
        {
            self.put_word(ds::BONUS_ENTRY, 0);
        }
        if self.int(enemy + enemy::STATE) == REMOVED && self.int(enemy + enemy::RESPAWNS) != 0 {
            self.put_word(enemy + enemy::STATE, self.int(enemy + enemy::INITIAL));
            self.put_word(
                enemy + enemy::RESPAWNS,
                self.int(enemy + enemy::RESPAWNS) - 1,
            );
            self.put_word(enemy + enemy::X, self.int(enemy + enemy::START_X));
            self.put_word(enemy + enemy::Y, self.int(enemy + enemy::START_Y));
            self.put_word(enemy + enemy::FACING, 0);
            self.put_word(enemy + enemy::FRAME, 0);
            self.put_word(enemy + enemy::HITS_OR_TIME, 0);
            self.put_word(enemy + enemy::TIMER, 0);
            self.put_word(ds::ROOM_CLEARED, 0);
            return;
        }
        if self.int(enemy + enemy::STATE) > COLLECTIBLE {
            return;
        }
        self.put_word(ds::ROOM_CLEARED, 0);
        match self.int(enemy + enemy::STATE) {
            WAITING => {
                if self.int(ds::PLAYER_X) > WAKE_X
                    && (self.int(ds::PLAYER_Y) + SWING_HEIGHT) > self.int(enemy + enemy::Y)
                    && (self.int(ds::PLAYER_Y) - BODY_BELOW) < self.int(enemy + enemy::Y)
                {
                    self.put_word(enemy + enemy::STATE, APPEARING);
                    self.put_word(enemy + enemy::FRAME, 0);
                    self.put_word(enemy + enemy::HITS_OR_TIME, 0);
                    self.put_word(enemy + enemy::TIMER, 0);
                    if (self.int(enemy + enemy::X) + PATROL_WIDTH) < self.int(ds::PLAYER_X) {
                        self.put_word(enemy + enemy::FACING, 0);
                    } else {
                        self.put_word(enemy + enemy::FACING, 1);
                    }
                    self.queue_sprite(
                        0,
                        (self.int(enemy + enemy::X) + APPEAR_OFFSET) as i16 as i32,
                        self.int(enemy + enemy::Y),
                        (self.int(enemy + enemy::FRAME) + appear) as u16 as i32,
                        0,
                    );
                }
            }
            APPEARING => {
                self.queue_sprite(
                    0,
                    (self.int(enemy + enemy::X) + APPEAR_OFFSET) as i16 as i32,
                    self.int(enemy + enemy::Y),
                    (self.int(enemy + enemy::FRAME) + appear) as u16 as i32,
                    0,
                );
                if self.word(ds::ANIMATION_TICK) != 0 {
                    self.put_word(enemy + enemy::FRAME, self.int(enemy + enemy::FRAME) + 1);
                }
                if self.int(enemy + enemy::FRAME) == APPEAR_FRAMES {
                    self.put_word(enemy + enemy::STATE, PATROLLING);
                }
            }
            PATROLLING => {
                if self.word(ds::ANIMATION_TICK) != 0 {
                    if self.int(enemy + enemy::FACING) != 0 {
                        self.put_word(enemy + enemy::X, self.int(enemy + enemy::X) - PATROL_STEP);
                    } else {
                        self.put_word(enemy + enemy::X, self.int(enemy + enemy::X) + PATROL_STEP);
                    }
                }
                if self.int(enemy + enemy::X) < PATROL_LEFT
                    || self.int(enemy + enemy::X) > PATROL_RIGHT
                    || self.is_clear(
                        (self.int(enemy + enemy::X) + width) as i16 as i32,
                        (self.int(enemy + enemy::Y) + height) as u16 as i32,
                    ) != 0
                    || self.is_clear(
                        self.int(enemy + enemy::X),
                        (self.int(enemy + enemy::Y) + height) as u16 as i32,
                    ) != 0
                {
                    if self.int(enemy + enemy::X) < PATROL_LEFT {
                        self.put_word(enemy + enemy::X, PATROL_LEFT);
                    }
                    if self.int(enemy + enemy::X) > PATROL_RIGHT {
                        self.put_word(enemy + enemy::X, PATROL_RIGHT);
                    }
                    if self.int(enemy + enemy::FACING) == 0 {
                        self.put_word(enemy + enemy::FACING, 1);
                        while self.is_clear(
                            (self.int(enemy + enemy::X) + width) as i16 as i32,
                            (self.int(enemy + enemy::Y) + height) as u16 as i32,
                        ) != 0
                            || self.is_clear(
                                self.int(enemy + enemy::X),
                                (self.int(enemy + enemy::Y) + height) as u16 as i32,
                            ) != 0
                        {
                            self.put_word(enemy + enemy::X, self.int(enemy + enemy::X) - 1);
                        }
                    } else {
                        self.put_word(enemy + enemy::FACING, 0);
                        while self.is_clear(
                            (self.int(enemy + enemy::X) + width) as i16 as i32,
                            (self.int(enemy + enemy::Y) + height) as u16 as i32,
                        ) != 0
                            || self.is_clear(
                                self.int(enemy + enemy::X),
                                (self.int(enemy + enemy::Y) + height) as u16 as i32,
                            ) != 0
                        {
                            self.put_word(enemy + enemy::X, self.int(enemy + enemy::X) + 1);
                        }
                    }
                } else if self.int(enemy + enemy::FRAME) == 0 {
                    turn_roll = (self.random() % TURN_CHANCES) as i16 as i32;
                    if turn_roll == TURN_ROLL_A
                        || turn_roll == TURN_ROLL_B
                        || turn_roll == TURN_ROLL_C
                    {
                        self.put_word(enemy + enemy::FACING, self.int(enemy + enemy::FACING) ^ 1);
                    }
                    if self.word(ds::SHIELD_TICKS) == 0
                        && (self.int(ds::PLAYER_Y) + BODY_ABOVE) > self.int(enemy + enemy::Y)
                        && (self.int(ds::PLAYER_Y) - BODY_BELOW) < self.int(enemy + enemy::Y)
                    {
                        if (self.int(enemy + enemy::X) + PATROL_WIDTH) < self.int(ds::PLAYER_X) {
                            self.put_word(enemy + enemy::FACING, 0);
                        } else {
                            self.put_word(enemy + enemy::FACING, 1);
                        }
                    }
                }
                if self.word(ds::ANIMATION_TICK) != 0 {
                    self.put_word(enemy + enemy::FRAME, self.int(enemy + enemy::FRAME) + 1);
                }
                self.put_word(
                    enemy + enemy::FRAME,
                    self.int(enemy + enemy::FRAME) & WALK_FRAME_MASK,
                );
                fired = 0;
                if shoots != 0
                    && self.word(ds::PROJECTILE_DIRECTION) == 0
                    && (self.int(ds::PLAYER_Y) + SHOT_TOLERANCE) > self.int(enemy + enemy::Y)
                    && (self.int(ds::PLAYER_Y) - SHOT_TOLERANCE) < self.int(enemy + enemy::Y)
                    && (self.int(enemy + enemy::FACING) != 0
                        && (self.int(enemy + enemy::X) + PATROL_WIDTH) > self.int(ds::PLAYER_X)
                        || self.int(enemy + enemy::FACING) == 0
                            && self.int(enemy + enemy::X) < self.int(ds::PLAYER_X))
                {
                    self.put_word(
                        ds::PROJECTILE_DIRECTION,
                        self.int(enemy + enemy::FACING) + 1,
                    );
                    self.put_word(ds::PROJECTILE_X, self.int(enemy + enemy::X));
                    self.put_word(ds::PROJECTILE_Y, self.int(enemy + enemy::Y) + SHOT_Y_OFFSET);
                    self.queue_sprite(
                        0,
                        self.int(enemy + enemy::X),
                        self.int(enemy + enemy::Y),
                        (walk + FIRING_POSE) as u16 as i32,
                        self.int(enemy + enemy::FACING) as u16 as i32,
                    );
                    fired = 1;
                }
                if fired == 0 {
                    self.queue_sprite(
                        0,
                        self.int(enemy + enemy::X),
                        self.int(enemy + enemy::Y),
                        (self.int(walk_cycle + 2 * self.int(enemy + enemy::FRAME)) + walk) as u16
                            as i32,
                        self.int(enemy + enemy::FACING) as u16 as i32,
                    );
                }
                if self.word(ds::ATTACK_FRAMES) == HIT_FRAME {
                    if self.word(ds::PLAYER_FACES_LEFT) == 0 {
                        if (self.int(ds::PLAYER_X) + reach) > self.int(enemy + enemy::X)
                            && (self.int(ds::PLAYER_X) + CLOSE_REACH) < self.int(enemy + enemy::X)
                            && (self.int(ds::PLAYER_Y) + SWING_HEIGHT) > self.int(enemy + enemy::Y)
                            && (self.int(ds::PLAYER_Y) - BODY_BELOW) < self.int(enemy + enemy::Y)
                        {
                            self.put_word(enemy + enemy::STATE, KNOCKED_BACK);
                            self.put_word(enemy + enemy::FRAME, 0);
                            self.put_word(enemy + enemy::FACING, 1);
                            self.club_effect();
                        }
                    } else if self.int(enemy + enemy::X) < self.int(ds::PLAYER_X)
                        && (self.int(enemy + enemy::X) + left_reach) > self.int(ds::PLAYER_X)
                        && (self.int(ds::PLAYER_Y) + SWING_HEIGHT) > self.int(enemy + enemy::Y)
                        && (self.int(ds::PLAYER_Y) - BODY_BELOW) < self.int(enemy + enemy::Y)
                    {
                        self.put_word(enemy + enemy::STATE, KNOCKED_BACK);
                        self.put_word(enemy + enemy::FRAME, 0);
                        self.put_word(enemy + enemy::FACING, 0);
                        self.club_effect();
                    }
                }
                if self.int(enemy + enemy::STATE) == PATROLLING
                    && (self.int(ds::PLAYER_X) + PATROL_WIDTH) > self.int(enemy + enemy::X)
                    && (self.int(ds::PLAYER_X) - radius) < self.int(enemy + enemy::X)
                    && (self.int(ds::PLAYER_Y) + BODY_ABOVE) > self.int(enemy + enemy::Y)
                    && (self.int(ds::PLAYER_Y) - BODY_BELOW) < self.int(enemy + enemy::Y)
                    && self.word(ds::BONUS_ENTRY) == 0
                {
                    self.hurt_player(CONTACT_DAMAGE);
                }
            }
            KNOCKED_BACK => {
                if self.word(ds::ANIMATION_TICK) != 0 {
                    if self.int(enemy + enemy::FACING) != 0 {
                        self.put_word(
                            enemy + enemy::X,
                            self.int(enemy + enemy::X) + KNOCKBACK_STEP,
                        );
                    } else {
                        self.put_word(
                            enemy + enemy::X,
                            self.int(enemy + enemy::X) - KNOCKBACK_STEP,
                        );
                    }
                }
                if self.int(enemy + enemy::X) < PATROL_LEFT
                    || self.int(enemy + enemy::X) > PATROL_RIGHT
                    || self.is_clear(
                        (self.int(enemy + enemy::X) + width) as i16 as i32,
                        (self.int(enemy + enemy::Y) + height) as u16 as i32,
                    ) != 0
                    || self.is_clear(
                        self.int(enemy + enemy::X),
                        (self.int(enemy + enemy::Y) + height) as u16 as i32,
                    ) != 0
                {
                    if self.int(enemy + enemy::X) < PATROL_LEFT {
                        self.put_word(enemy + enemy::X, PATROL_LEFT);
                    }
                    if self.int(enemy + enemy::X) > PATROL_RIGHT {
                        self.put_word(enemy + enemy::X, PATROL_RIGHT);
                    }
                    if self.int(enemy + enemy::FACING) == 0 {
                        while self.is_clear(
                            (self.int(enemy + enemy::X) + width) as i16 as i32,
                            (self.int(enemy + enemy::Y) + height) as u16 as i32,
                        ) != 0
                            || self.is_clear(
                                self.int(enemy + enemy::X),
                                (self.int(enemy + enemy::Y) + height) as u16 as i32,
                            ) != 0
                        {
                            self.put_word(enemy + enemy::X, self.int(enemy + enemy::X) + 1);
                        }
                    } else {
                        while self.is_clear(
                            (self.int(enemy + enemy::X) + width) as i16 as i32,
                            (self.int(enemy + enemy::Y) + height) as u16 as i32,
                        ) != 0
                            || self.is_clear(
                                self.int(enemy + enemy::X),
                                (self.int(enemy + enemy::Y) + height) as u16 as i32,
                            ) != 0
                        {
                            self.put_word(enemy + enemy::X, self.int(enemy + enemy::X) - 1);
                        }
                    }
                }
                self.queue_sprite(
                    0,
                    self.int(enemy + enemy::X),
                    self.int(enemy + enemy::Y),
                    hurt as u16 as i32,
                    self.int(enemy + enemy::FACING) as u16 as i32,
                );
                if self.word(ds::ANIMATION_TICK) != 0 {
                    self.put_word(enemy + enemy::FRAME, self.int(enemy + enemy::FRAME) + 1);
                }
                if self.int(enemy + enemy::FRAME) == KNOCKBACK_FRAMES {
                    self.put_word(enemy + enemy::STATE, PATROLLING);
                    self.put_word(
                        enemy + enemy::FACING,
                        self.int(enemy + enemy::FACING) ^ reverse,
                    );
                    if self.word(ds::ANIMATION_TICK) != 0 {
                        self.put_word(
                            enemy + enemy::HITS_OR_TIME,
                            self.int(enemy + enemy::HITS_OR_TIME) + 1,
                        );
                    }
                    if self.int(enemy + enemy::HITS_OR_TIME) == strength
                        || self.word(ds::STRONG_CLUB) != 0
                    {
                        self.put_word(enemy + enemy::HITS_OR_TIME, FOOD_TICKS);
                        self.put_word(enemy + enemy::STATE, COLLECTIBLE);
                    }
                }
            }
            COLLECTIBLE => {
                self.queue_sprite(
                    0,
                    self.int(enemy + enemy::X),
                    ((self.int(enemy + enemy::Y) + height)
                        - self.word(
                            self.long(ds::SHAPES)
                                + 20 * (self.word(ds::SPRITE_BASE) + food)
                                + shape::HEIGHT,
                        )) as i16 as i32,
                    ((self.int(enemy + enemy::HITS_OR_TIME) & 1) + food) as u16 as i32,
                    0,
                );
                if self.int(enemy + enemy::HITS_OR_TIME) < FOOD_BLINK_TICKS
                    && (self.int(enemy + enemy::HITS_OR_TIME) & 1) != 0
                {
                    self.queue_sprite(
                        0,
                        ((self.int(enemy + enemy::X) + center) - FOOD_FLASH_X) as i16 as i32,
                        (((self.int(enemy + enemy::Y) + height)
                            - self.word(
                                self.long(ds::SHAPES)
                                    + 20 * (self.word(ds::SPRITE_BASE) + food)
                                    + shape::HEIGHT,
                            ))
                            - FOOD_FLASH_Y) as i16 as i32,
                        FOOD_FLASH,
                        0,
                    );
                }
                if self.word(ds::ANIMATION_TICK) != 0 {
                    self.put_word(
                        enemy + enemy::HITS_OR_TIME,
                        self.int(enemy + enemy::HITS_OR_TIME) - 1,
                    );
                }
                if self.int(enemy + enemy::HITS_OR_TIME) == 0 {
                    self.put_word(enemy + enemy::STATE, PATROLLING);
                } else if (self.int(enemy + enemy::X) + PATROL_WIDTH) > self.int(ds::PLAYER_X)
                    && (self.int(enemy + enemy::X) - PICKUP_LEFT) < self.int(ds::PLAYER_X)
                    && (self.int(enemy + enemy::Y) - PICKUP_TOP) < self.int(ds::PLAYER_Y)
                    && (self.int(enemy + enemy::Y) + PICKUP_HEIGHT) > self.int(ds::PLAYER_Y)
                {
                    self.award(
                        self.int(enemy + enemy::X),
                        self.int(enemy + enemy::Y),
                        points as u16 as i32,
                    );
                    self.put_word(enemy + enemy::STATE, REMOVED);
                    self.put_word(ds::FOOD_COUNT, self.word(ds::FOOD_COUNT) + 1);
                    self.draw_food();
                }
            }
            _ => {}
        }
    }

    pub(super) async fn power_up(&self, item: i32) {
        match item {
            POWER_JUMP => {
                self.put_word(ds::JUMP_POWER, HIGH_JUMP);
            }
            POWER_CLEAR => {
                self.put_word(ds::CLEAR_ENEMIES, 1);
                self.flash_screen().await;
            }
            POWER_TIME => {
                self.put_word(ds::REMAINING, self.word(ds::REMAINING) + TIME_BONUS);
                if self.word(ds::REMAINING) > INITIAL_TIME {
                    self.put_word(ds::REMAINING, INITIAL_TIME);
                }
                self.put_word(ds::CLOCK_FRAMES, CLOCK_LIMIT);
            }
            POWER_LIFE => {
                if self.int(ds::LIVES) < MAX_LIVES {
                    self.put_word(ds::LIVES, self.int(ds::LIVES) + 1);
                }
                self.draw_lives();
            }
            POWER_SHIELD => {
                self.put_word(ds::SHIELD_TICKS, SHIELD_DURATION);
            }
            POWER_CLUB => {
                self.put_word(ds::STRONG_CLUB, 1);
            }
            _ => {}
        }
    }

    pub(super) fn draw_ready(&self) {
        if self.word(ds::BLINK_TIME) > 1 && self.word(ds::BLINK_TIME) < READY_LIMIT {
            self.queue_sprite(READY_PRIORITY, READY_X, READY_Y, READY_FRAME, 0);
            self.queue_sprite(GO_PRIORITY, GO_X, GO_Y, GO_FRAME, 0);
            if self.word(ds::ANIMATION_TICK) != 0 {
                self.put_word(ds::BLINK_TIME, self.word(ds::BLINK_TIME) - 1);
            }
        }
    }

    pub(super) fn draw_shield(&self) {
        let offset: i32;
        if self.word(ds::CLIMBING) != 0 {
            offset = SHIELD_CLIMB;
        } else {
            offset = 0;
        }
        if self.word(ds::SHIELD_TICKS) != 0 && self.word(ds::SHIELD_TICKS) < SHIELD_LIMIT {
            if self.word(ds::ANIMATION_TICK) != 0 {
                self.put_word(ds::SHIELD_TICKS, self.word(ds::SHIELD_TICKS) - 1);
                self.put_word(ds::SHIELD_PHASE, 1 - self.word(ds::SHIELD_PHASE));
            }
            if self.word(ds::SHIELD_TICKS) > SHIELD_BLINK_TICKS || self.word(ds::SHIELD_PHASE) != 0
            {
                if self.word(ds::RIDING_PAIR) == 0 {
                    self.queue_sprite(
                        SHIELD_PRIORITY,
                        ((self.int(ds::PLAYER_X) - SHIELD_OFFSET_X) - offset) as i16 as i32,
                        (self.int(ds::PLAYER_Y) - SHIELD_OFFSET_Y) as i16 as i32,
                        (self.word(ds::SHIELD_PHASE) + SHIELD_BASE) as u16 as i32,
                        0,
                    );
                } else {
                    self.queue_sprite(
                        0,
                        (self.int(ds::PLAYER_X) + SHIELD_FLASH_X) as i16 as i32,
                        (self.int(ds::PLAYER_Y) + SHIELD_FLASH_Y) as i16 as i32,
                        SHIELD_FLASH,
                        0,
                    );
                }
            }
        }
    }

    // DUR runs set solid bits, most significant bit first. Test the inverted bit
    // so a clear pixel allows movement.
    pub(super) fn is_clear(&self, mut x: i32, mut y: i32) -> i32 {
        let mut collision_byte: i32;
        let mask: i32;
        if x < 0 {
            x = 0;
        }
        if x > LAST_X {
            x = LAST_X as i16 as i32;
        }
        if y > LAST_Y {
            y = LAST_Y as u16 as i32;
        }
        collision_byte = self.long(ds::COLLISION);
        collision_byte = collision_byte + (y << 3);
        collision_byte = collision_byte + (y << 5);
        collision_byte = collision_byte + (x >> PLANE_X_SHIFT);
        mask = (FIRST_BIT >> (x & BIT_INDEX_MASK)) as u8 as i32;
        return (if (self.byte(collision_byte) & mask) != 0 {
            0
        } else {
            1
        }) as i16 as i32;
    }

    fn hud_background(&self) -> i32 {
        match self.word(ds::LEVEL_DATA_NUMBER) {
            RESOURCE_ONE => HUD_BACKGROUND,
            RESOURCE_THREE | RESOURCE_FIVE | RESOURCE_SEVEN => 0,
            _ => unreachable!("unknown HUD resource set"),
        }
    }

    fn hud_number(&self, x: i32, value: i32, width: i32, ink: i32) {
        let digits = format!("{:0width$}", value as u32, width = width as usize);
        self.write_string(SCRATCH_DIGITS, &digits);
        self.draw_opaque_text(
            x,
            HUD_BASELINE,
            SCRATCH_DIGITS,
            ink,
            self.hud_background(),
            0,
            ds::PAGE2,
        );
        self.refresh_hud();
    }

    pub(super) fn draw_score(&self) {
        let score = self.long(ds::SCORE) as u32 % 1_000_000;
        self.put_long(ds::SCORE, score as i32);
        self.hud_number(SCORE_X, score as i32, SCORE_DIGITS, HUD_WHITE);
        if ((self.long(ds::NEXT_LIFE) * 10000) as u32) <= ((self.long(ds::SCORE)) as u32) {
            self.put_long(ds::NEXT_LIFE, self.long(ds::NEXT_LIFE) + 1);
            self.put_word(ds::LIVES, self.int(ds::LIVES) + 1);
            if self.int(ds::LIVES) > MAX_LIVES {
                self.put_word(ds::LIVES, MAX_LIVES);
            }
            self.draw_lives();
        }
    }

    pub(super) fn draw_health(&self) {
        let mut x: i32;
        let mut heart: i32;
        let width: i32;
        let color: i32;
        self.draw_caption(
            HEALTH_LABEL_X,
            HEALTH_LABEL_Y,
            ds::HEALTH_LABEL,
            HUD_WHITE,
            0,
            ds::PAGE2,
        );
        width = HEALTH_BAR_WIDTH;
        self.paint_rect(
            HEALTH_BAR_X,
            HEALTH_BAR_Y,
            (width - 1) as i16 as i32,
            HEALTH_BAR_HEIGHT,
            0,
            ds::PAGE2,
        );
        x = HEALTH_FIRST_TICK;
        heart = 0;
        if self.byte(ds::CGA) != 0 || self.byte(ds::HERCULES) != 0 {
            color = HUD_CGA_INK;
        } else {
            color = HUD_COLOR_INK;
        }
        while heart < self.word(ds::HEALTH) {
            self.paint_rect(
                (x + HEALTH_TICK_X) as i16 as i32,
                HEALTH_TICK_Y,
                HEALTH_TICK_WIDTH,
                HEALTH_TICK_HEIGHT,
                color as i16 as i32,
                ds::PAGE2,
            );
            x = (x + HEALTH_STEP) as u16 as i32;
            heart = (heart + 1) as u16 as i32;
        }
        self.refresh_line();
    }

    pub(super) fn draw_lives(&self) {
        self.hud_number(LIVES_X, self.int(ds::LIVES), COUNTER_DIGITS, HUD_WHITE);
    }

    pub(super) fn draw_time(&self) {
        let remaining = self.word(ds::REMAINING);
        let ink = if remaining < LOW_TIME {
            HUD_COLOR_INK
        } else {
            HUD_WHITE
        };
        self.hud_number(CLOCK_X, remaining, COUNTER_DIGITS, ink);
    }

    pub(super) fn draw_food(&self) {
        let mut icon: i32;
        let mut x: i32;
        let fg = HUD_COLOR_INK;
        self.paint_rect(
            FOOD_BAR_X,
            0,
            FOOD_CAPACITY,
            FOOD_BAR_HEIGHT,
            self.hud_background(),
            ds::PAGE2,
        );
        if self.word(ds::FOOD_COUNT) > FOOD_CAPACITY {
            self.put_word(ds::FOOD_COUNT, FOOD_CAPACITY);
        }
        self.paint_rect(
            FOOD_BAR_X,
            0,
            self.word(ds::FOOD_COUNT) as i16 as i32,
            FOOD_BAR_FILL,
            fg as i16 as i32,
            ds::PAGE2,
        );
        self.paint_rect(FOOD_BAR_X, 0, 0, FOOD_BAR_HEIGHT, HUD_WHITE, ds::PAGE2);
        self.paint_rect(
            FOOD_BAR_INNER_X,
            FOOD_BAR_HEIGHT,
            FOOD_BAR_INNER_WIDTH,
            0,
            HUD_WHITE,
            ds::PAGE2,
        );
        self.paint_rect(FOOD_BAR_RIGHT, 0, 0, FOOD_BAR_FILL, HUD_WHITE, ds::PAGE2);
        x = FOOD_FIRST_TICK as u16 as i32;
        icon = 0;
        while icon < FOOD_TICKS_COUNT {
            self.paint_rect(
                x as i16 as i32,
                FOOD_TICK_Y,
                0,
                FOOD_TICK_HEIGHT,
                HUD_WHITE,
                ds::PAGE2,
            );
            x = (x + FOOD_TICK_STEP) as u16 as i32;
            icon = (icon + 1) as u16 as i32;
        }
        self.refresh_hud();
    }

    pub(super) async fn finish_room(&self, flip: i32) {
        let mut rect_offset: i32;
        if flip != 0 {
            self.copy_page(ds::PAGE1, ds::PAGE0, 0).await;
            self.show_page(ds::PAGE0).await;
        }
        rect_offset = 0;
        while rect_offset < DIRTY_TABLE_BYTES {
            self.put_byte(ds::DIRTY_RECTS + rect_offset, 0);
            rect_offset = (rect_offset + RECT_SIZE) as u16 as i32;
        }
    }

    pub(super) fn hurt_player(&self, amount: i32) {
        if self.word(ds::SHIELD_TICKS) == 0 && self.word(ds::DEATH_PHASE) == 0 {
            if amount >= self.word(ds::HEALTH) {
                if self.word(ds::BONUS_ENTRY) == 0 {
                    self.put_word(ds::HEALTH, 0);
                    self.draw_health();
                    self.put_word(ds::GHOST_PHASE, 1);
                    self.put_word(ds::DEATH_PHASE, 1);
                }
            } else {
                self.put_word(ds::HEALTH, self.word(ds::HEALTH) - amount);
                self.draw_health();
                self.put_word(ds::SHIELD_TICKS, HIT_SHIELD);
            }
        }
    }

    fn lose_life_objects(&self) {
        let mut sprite: i32;
        if self.word(ds::DEATH_PHASE) == 1 {
            self.put_word(ds::GHOST_X, self.int(ds::PLAYER_X));
            self.put_word(ds::GHOST_Y, self.int(ds::PLAYER_Y));
            if self.word(ds::RIDE_OR_ENTRY_TIMER) != 0 || self.word(ds::RIDING_PAIR) != 0 {
                self.put_word(ds::MOUNT_EXIT_X, self.int(ds::PLAYER_X));
                self.put_word(ds::MOUNT_EXIT_Y, self.int(ds::PLAYER_Y) - MOUNT_HEIGHT);
            }
        }
        if self.word(ds::RIDE_OR_ENTRY_TIMER) != 0 || self.word(ds::RIDING_PAIR) != 0 {
            self.put_word(ds::MOUNT_EXIT_Y, self.int(ds::MOUNT_EXIT_Y) - MOUNT_RISE);
            if self.word(ds::RIDING_PAIR) == 0 {
                self.queue_sprite(
                    0,
                    self.word(ds::MOUNT_EXIT_X) as i16 as i32,
                    self.int(ds::MOUNT_EXIT_Y),
                    MOUNT_DEPART,
                    0,
                );
            } else {
                self.queue_sprite(
                    0,
                    self.word(ds::MOUNT_EXIT_X) as i16 as i32,
                    self.int(ds::MOUNT_EXIT_Y),
                    MOUNT_DEPART,
                    0,
                );
                self.queue_sprite(
                    0,
                    (self.word(ds::MOUNT_EXIT_X) + MOUNT_SPACING) as i16 as i32,
                    self.int(ds::MOUNT_EXIT_Y),
                    MOUNT_BACK,
                    0,
                );
            }
        }
        if self.word(ds::DEATH_PHASE) < DEATH_FRAMES {
            sprite =
                (self.word(ds::DEATH_CYCLE + 2 * (self.word(ds::DEATH_PHASE) - 1))) as u16 as i32;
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
                sprite = (sprite + GHOST_FRAME_BASE) as u16 as i32;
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
            if self.int(ds::PLAYER_X) < ROOM_LEFT {
                self.put_word(ds::PLAYER_X, ROOM_LEFT);
            }
            if self.int(ds::PLAYER_X) > ENTER_FROM_RIGHT {
                self.put_word(ds::PLAYER_X, ENTER_FROM_RIGHT);
            }
            self.put_word(ds::SHIELD_TICKS, RETURN_SHIELD);
            self.put_word(ds::HEALTH, MAX_HEALTH);
            self.draw_health();
            self.put_word(ds::PLAYER_FACES_LEFT, 0);
            self.put_word(ds::WALK_PHASE, 0);
            self.put_word(ds::RESPAWN_RESET_FIRST, 0);
            self.put_word(ds::RESPAWN_RESET_SECOND, 0);
            self.put_word(ds::LAUNCHED, 0);
            self.put_word(ds::JUMP_POWER, NORMAL_JUMP);
            self.put_word(ds::CLIMBING, 0);
            self.put_word(ds::STRONG_CLUB, 0);
            self.put_word(ds::ATTACK_FRAMES, 0);
            self.put_word(ds::GHOST_PHASE, 0);
            self.put_word(ds::DEATH_PHASE, 0);
            self.put_word(ds::LIVES, self.int(ds::LIVES) - 1);
            if self.int(ds::LIVES) >= 0 {
                self.draw_lives();
            }
            if self.word(ds::REMAINING) == 0 {
                self.put_word(ds::REMAINING, RESTART_TIME);
            }
            if self.word(ds::REMAINING) < LOW_TIME {
                self.put_word(ds::REMAINING, self.word(ds::REMAINING) + RESTART_BONUS);
            }
            self.draw_time();
            self.put_word(ds::CLOCK_FRAMES, 0);
            if self.word(ds::SAVED_ROOM) != self.word(ds::ROOM_NUMBER) {
                self.put_word(ds::ROOM_NUMBER, self.word(ds::SAVED_ROOM));
                self.put_word(ds::CHANGE_ROOM, 1);
            }
        }
    }

    pub(super) fn steer_mount(&self) {
        if self.word(ds::DEATH_PHASE) == 0 {
            self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) + MOUNT_DRIFT);
            if self.word(ds::MOVE_LEFT) != 0 && self.int(ds::PLAYER_X) > MOUNT_MIN_X {
                self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) - MOUNT_STEP);
            }
            if self.word(ds::MOVE_RIGHT) != 0 {
                self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) + MOUNT_STEP);
            }
            if self.word(ds::MOVE_UP) != 0 && self.int(ds::PLAYER_Y) > MOUNT_HEIGHT {
                self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - MOUNT_RISE);
            }
            if self.word(ds::MOVE_DOWN) != 0 {
                self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) + MOUNT_STEP);
            }
            self.put_word(ds::SAVED_X, self.int(ds::PLAYER_X));
            self.put_word(ds::SAVED_Y, MOUNT_SAVE_Y);
            self.put_word(ds::SAVED_ROOM, self.word(ds::ROOM_NUMBER));
        }
    }

    // Resolve door entry, death, climbing and riding before ordinary movement.
    // Ground checks sample both feet and stop at the first occupied pixel.
    pub(super) fn update_player(&self) {
        let mut step: i32;
        let mut airborne: i32;
        let mut sprite: i32;
        airborne = 0;
        if self.int(ds::LIVES) < 0 {
            return;
        }
        if (self.word(ds::BONUS_ENTRY) & ENTRY_MASK) != 0 {
            self.queue_sprite(
                0,
                (self.int(ds::PLAYER_X) + ENTRY_OFFSET) as i16 as i32,
                self.int(ds::PLAYER_Y),
                ((self.word(ds::BONUS_ENTRY) & ENTRY_MASK) + ENTRY_FRAME_BASE) as u16 as i32,
                0,
            );
            if (self.word(ds::BONUS_ENTRY) & ENTRY_MASK) != ENTRY_DONE {
                self.put_word(ds::BONUS_ENTRY, self.word(ds::BONUS_ENTRY) + 1);
            }
            return;
        }
        if self.word(ds::DEATH_PHASE) != 0 {
            self.lose_life_objects();
            return;
        }
        if self.word(ds::CLIMBING) != 0 {
            self.put_word(ds::LAUNCHED, 0);
            if self.word(ds::MOVE_UP) != 0 {
                self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - CLIMB_STEP);
                self.put_word(ds::WALK_PHASE, self.word(ds::WALK_PHASE) ^ 1);
            }
            if self.word(ds::MOVE_DOWN) != 0 {
                self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) + CLIMB_STEP);
                self.put_word(ds::WALK_PHASE, self.word(ds::WALK_PHASE) ^ 1);
            }
            sprite = ((self.word(ds::WALK_PHASE) & 1) + CLIMB_BASE) as u16 as i32;
            self.queue_sprite(0, self.int(ds::PLAYER_X), self.int(ds::PLAYER_Y), sprite, 0);
            return;
        }
        if self.word(ds::RIDE_OR_ENTRY_TIMER) != 0 {
            self.queue_sprite(
                0,
                self.int(ds::PLAYER_X),
                (self.int(ds::PLAYER_Y) - MOUNT_HEIGHT) as i16 as i32,
                MOUNT_FRONT,
                0,
            );
            return;
        }
        if self.word(ds::RIDING_PAIR) != 0 {
            self.queue_sprite(
                0,
                self.int(ds::PLAYER_X),
                self.int(ds::PLAYER_Y),
                MOUNT_FRONT,
                0,
            );
            self.queue_sprite(
                0,
                (self.int(ds::PLAYER_X) + MOUNT_SPACING) as i16 as i32,
                self.int(ds::PLAYER_Y),
                MOUNT_BACK,
                0,
            );
            return;
        }
        sprite = 1;
        self.put_word(ds::DY_PLAYER, 0);
        self.put_word(ds::DX_PLAYER, 0);
        step = 0;
        if self.word(ds::LAUNCHED) == 0
            && self.is_clear(
                (self.int(ds::PLAYER_X) + FOOT_LEFT) as i16 as i32,
                (self.int(ds::PLAYER_Y) + PLAYER_FEET) as u16 as i32,
            ) != 0
            && self.is_clear(
                (self.int(ds::PLAYER_X) + FOOT_RIGHT) as i16 as i32,
                (self.int(ds::PLAYER_Y) + PLAYER_FEET) as u16 as i32,
            ) != 0
            && self.word(ds::ON_PLATFORM) == 0
        {
            airborne = 1;
            sprite = AIR_FRAME;
            loop {
                self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) + 1);
                step = (step + 1) as u16 as i32;
                if !(step < FALL_LIMIT_PER_FRAME
                    && self.is_clear(
                        (self.int(ds::PLAYER_X) + FOOT_LEFT) as i16 as i32,
                        (self.int(ds::PLAYER_Y) + PLAYER_FEET) as u16 as i32,
                    ) != 0
                    && self.is_clear(
                        (self.int(ds::PLAYER_X) + FOOT_RIGHT) as i16 as i32,
                        (self.int(ds::PLAYER_Y) + PLAYER_FEET) as u16 as i32,
                    ) != 0)
                {
                    break;
                }
            }
        }
        if self.word(ds::LAUNCHED) == 0
            && airborne == 0
            && self.word(ds::DEATH_PHASE) == 0
            && self.word(ds::ON_PLATFORM) == 0
        {
            self.put_word(ds::SAVED_X, self.int(ds::PLAYER_X));
            self.put_word(ds::SAVED_Y, self.int(ds::PLAYER_Y));
            self.put_word(ds::SAVED_ROOM, self.word(ds::ROOM_NUMBER));
        }
        if self.word(ds::MOVE_LEFT) != 0 && self.word(ds::ATTACK_FRAMES) == 0 {
            step = AIR_STEP;
            if airborne == 0 && self.word(ds::LAUNCHED) == 0 {
                self.put_word(ds::WALK_PHASE, self.word(ds::WALK_PHASE) + 1);
                if self.word(ds::WALK_PHASE) > LAST_WALK_PHASE {
                    self.put_word(ds::WALK_PHASE, 0);
                }
                sprite = self.word(ds::WALKING + 2 * self.word(ds::WALK_PHASE));
                step = self.word(ds::STRIDE + 2 * self.word(ds::WALK_PHASE));
                if self.word(ds::PLAYER_FACES_LEFT) == 1 {
                    self.put_word(
                        ds::DX_PLAYER,
                        -self.int(ds::SHIFTS + 2 * self.word(ds::WALK_PHASE)),
                    );
                }
            }
            if self.word(ds::PLAYER_FACES_LEFT) != 1
                && airborne == 0
                && self.word(ds::LAUNCHED) == 0
            {
                sprite = TURN_FRAME as u16 as i32;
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
                sprite = self.word(ds::WALKING + 2 * self.word(ds::WALK_PHASE));
                step = self.word(ds::STRIDE + 2 * self.word(ds::WALK_PHASE));
                if self.word(ds::PLAYER_FACES_LEFT) == 0 {
                    self.put_word(
                        ds::DX_PLAYER,
                        self.int(ds::SHIFTS + 2 * self.word(ds::WALK_PHASE)),
                    );
                }
            }
            if self.word(ds::PLAYER_FACES_LEFT) != 0
                && airborne == 0
                && self.word(ds::LAUNCHED) == 0
            {
                sprite = TURN_FRAME as u16 as i32;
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
                if ((self.word(ds::JUMP_POWER) & JUMP_MASK) - JUMP_SLOW_ZONE)
                    < self.word(ds::LAUNCHED)
                    && (self.word(ds::JUMP_POWER) & JUMP_MASK) > self.word(ds::LAUNCHED)
                {
                    self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - 1);
                }
                if ((self.word(ds::JUMP_POWER) & JUMP_MASK) - JUMP_FAST_ZONE)
                    > self.word(ds::LAUNCHED)
                {
                    self.put_word(ds::PLAYER_Y, self.int(ds::PLAYER_Y) - JUMP_RISE);
                }
                if (self.word(ds::JUMP_POWER) & JUMP_MASK) < self.word(ds::LAUNCHED) {
                    self.put_word(ds::LAUNCHED, 0);
                    airborne = 1;
                    if (self.word(ds::JUMP_POWER) & RESTORE_JUMP) != 0 {
                        self.put_word(ds::JUMP_POWER, self.word(ds::SAVED_POWER));
                    }
                }
                if !(self.word(ds::LAUNCHED) != 0 && step < JUMP_SUBSTEPS) {
                    break;
                }
            }
            sprite = AIR_FRAME;
        }
        if airborne == 0 && self.word(ds::LAUNCHED) == 0 && self.word(ds::MOVE_UP) != 0 {
            self.put_word(ds::LAUNCHED, 1);
        }
        if self.word(ds::ATTACK_FRAMES) != 0 {
            step = ATTACK_TICKS;
            step = (step - self.word(ds::ATTACK_FRAMES)) as u16 as i32;
            if self.word(ds::LAUNCHED) != 0 || airborne != 0 {
                step = (step + AIR_SWING_OFFSET) as u16 as i32;
            }
            step = (step << 1) as u16 as i32;
            sprite = self.word(ds::SWING + 2 * step);
            self.put_word(ds::DY_PLAYER, self.word(ds::SWING + 2 * (step + 1)));
            if self.word(ds::MOVE_LEFT) != 0 {
                self.put_word(ds::PLAYER_FACES_LEFT, 1);
                self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) - AIR_STEP);
            }
            if self.word(ds::MOVE_RIGHT) != 0 {
                self.put_word(ds::PLAYER_FACES_LEFT, 0);
                self.put_word(ds::PLAYER_X, self.int(ds::PLAYER_X) + AIR_STEP);
            }
        }
        self.queue_sprite(
            1,
            (self.int(ds::PLAYER_X) + self.int(ds::DX_PLAYER)) as i16 as i32,
            (self.int(ds::PLAYER_Y) + self.int(ds::DY_PLAYER)) as i16 as i32,
            sprite,
            self.word(ds::PLAYER_FACES_LEFT),
        );
    }

    pub(super) fn check_player(&self) {
        let mut pos: i32;
        let mut x: i32;
        let sprite: i32;
        let y: i32;
        let flip: i32;
        let normal = [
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
        let strong = [
            14,
            ((-15) as i16 as i32),
            139,
            20,
            3,
            137,
            14,
            ((-15) as i16 as i32),
            139,
            20,
            9,
            137,
        ];
        self.handle_input();
        if self.int(ds::LIVES) < 0 {
            return;
        }
        if self.word(ds::DEATH_PHASE) != 0 || self.word(ds::BONUS_ENTRY) != 0 {
            self.put_word(ds::ATTACK_FRAMES, 0);
            return;
        }
        if self.word(ds::ATTACK_FRAMES) != 0 {
            flip = self.word(ds::PLAYER_FACES_LEFT);
            pos = ATTACK_TICKS;
            pos = (pos - self.word(ds::ATTACK_FRAMES)) as u16 as i32;
            pos = (pos * SWING_STRIDE) as u16 as i32;
            if self.word(ds::STRONG_CLUB) != 0 {
                x = (strong[pos as usize]) as i16 as i32;
                y = (strong[(pos + 1) as usize]) as u16 as i32;
                sprite = (strong[(pos + SWING_FRAME) as usize]) as u16 as i32;
            } else {
                x = (normal[pos as usize]) as i16 as i32;
                y = (normal[(pos + 1) as usize]) as u16 as i32;
                sprite = (normal[(pos + SWING_FRAME) as usize]) as u16 as i32;
            }
            if self.word(ds::PLAYER_FACES_LEFT) != 0 {
                x = (-x) as i16 as i32;
            }
            self.queue_sprite(
                0,
                (self.int(ds::PLAYER_X) + x) as i16 as i32,
                (self.int(ds::PLAYER_Y) + y) as i16 as i32,
                sprite,
                flip,
            );
            self.put_word(ds::ATTACK_FRAMES, self.word(ds::ATTACK_FRAMES) - 1);
        }
    }

    pub(super) fn handle_input(&self) {
        self.put_word(ds::FIRE_PRESSED, self.fire_button());
        if self.int(ds::FIRE_PRESSED) != 0 {
            if self.word(ds::PRESSED) != 0 {
                self.put_word(ds::FIRE_PRESSED, 0);
            } else if self.word(ds::ATTACK_FRAMES) == 0
                && self.word(ds::DEATH_PHASE) == 0
                && self.word(ds::CLIMBING) == 0
                && self.word(ds::RIDE_OR_ENTRY_TIMER) == 0
                && self.word(ds::RIDING_PAIR) == 0
            {
                self.put_word(ds::PRESSED, 1);
                self.put_word(ds::ATTACK_FRAMES, ATTACK_TICKS);
            }
        } else {
            self.put_word(ds::PRESSED, 0);
        }
    }
}
