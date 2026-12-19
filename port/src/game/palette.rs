//! Palette presets, flash effects, and entrances to the four sets of bonus rooms.
use super::*;
const PALETTE_SIZE: i32 = 16;
const DAC_MAX: i32 = 63;
const CAVE_HALF_TILE: i32 = 32;
const CAVE_INSET: i32 = 8;
const CAVE_STAGGER: i32 = 16;
const SHAFT_GAP_X: i32 = 74;
const SHAFT_GAP_Y: i32 = 160;
const SHAFT_GAP_WIDTH: i32 = 10;
const SHAFT_GAP_HEIGHT: i32 = 38;
const DAC_SHIFT: i32 = 3;
const FLASH_FRAMES: i32 = 20;
const CAVE_TILE_WIDTH: i32 = 64;
const CAVE_Y: i32 = 50;
const LEFT_LIMIT: i32 = 40;
const BONUS_SEVEN_BASE: i32 = 39;
const LOWER_Y: i32 = 87;
const END_TILE: i32 = 30;
const BONUS_FIVE_BASE: i32 = 26;
const BONUS_THREE_BASE: i32 = 22;
const BONUS_TILE_COUNT: i32 = 32;
const LAST_BONUS_TILE: i32 = 31;
const SHAFT_RIGHT: i32 = 183;
const SHAFT_LEFT: i32 = 85;
const CAVE_START_X: i32 = 8;
const CAVE_START_Y: i32 = 139;
const SHAFT_START_X: i32 = 86;
const SHAFT_START_Y: i32 = 159;
const SHAFT_EXIT_Y: i32 = 150;

impl Game {
    pub(super) fn save_colors(&self) {
        for i in 0..PALETTE_SIZE {
            for (component, channel) in [ds::SAVED_RED, ds::SAVED_GREEN, ds::SAVED_BLUE]
                .into_iter()
                .enumerate()
            {
                self.put_byte(
                    ds::PALETTE_BACKUP + i * 3 + component as i32,
                    self.byte(channel + i),
                );
            }
        }
    }

    pub(super) fn restore_colors(&self) {
        self.read_palette(ds::PALETTE_BACKUP, 0);
    }

    // Presets store three bits per channel. Backups already hold VGA DAC values.

    pub(super) fn read_palette(&self, source: i32, shift: i32) {
        for i in 0..PALETTE_SIZE {
            for (component, channel) in [ds::SAVED_RED, ds::SAVED_GREEN, ds::SAVED_BLUE]
                .into_iter()
                .enumerate()
            {
                let value = self.byte(source + i * 3 + component as i32);
                self.put_byte(channel + i, value << shift);
            }
        }
    }

    pub(super) fn load_preset(&self, source: i32) {
        self.read_palette(source, DAC_SHIFT);
    }

    pub(super) async fn flash_screen(&self) {
        let mut color_index: i32;
        let mut intensity: i32;
        let mut frame: i32;
        if self.byte(ds::VGA) != 0 {
            self.save_colors();
            frame = 0;
            while frame < FLASH_FRAMES {
                if (frame & 1) != 0 {
                    intensity = DAC_MAX;
                } else {
                    intensity = 0;
                }
                color_index = 0;
                while color_index < PALETTE_SIZE {
                    self.put_byte(ds::SAVED_BLUE + color_index, intensity);
                    self.put_byte(
                        ds::SAVED_GREEN + color_index,
                        self.byte(ds::SAVED_BLUE + color_index),
                    );
                    self.put_byte(
                        ds::SAVED_RED + color_index,
                        self.byte(ds::SAVED_GREEN + color_index),
                    );
                    intensity = (intensity ^ DAC_MAX) as u16 as i32;
                    color_index = (color_index + 1) as u16 as i32;
                }
                self.put_byte(ds::PALETTE_INDEX, 0);
                self.apply_palette();
                self.wait_retrace().await;
                frame = (frame + 1) as u16 as i32;
            }
            self.put_byte(ds::PALETTE_INDEX, 0);
            self.restore_colors();
            self.apply_palette();
        }
    }

    async fn bonus1(&self, room: i32) {
        let mut x: i32;
        let mut index: i32;
        self.copy_page(ds::PAGE3, ds::PAGE2, COPY_PLAIN).await;
        self.paint_rect(0, PLAYFIELD_TOP, LAST_X, PLAYFIELD_EXTENT, 0, ds::PAGE2);
        index = 0;
        while index < PLANE_BYTES {
            self.put_byte(self.long(ds::COLLISION) + index, 0);
            index = (index + 1) as u16 as i32;
        }
        x = (-CAVE_HALF_TILE) as i16 as i32;
        while x < self.int(ds::ENDS1 + 2 * room) {
            self.draw_sprite(
                x,
                CAVE_Y,
                (self.word(ds::CAVE_BASE) + 1) as u16 as i32,
                0,
                ds::PAGE2,
            );
            x = (x + CAVE_TILE_WIDTH) as i16 as i32;
        }
        self.draw_sprite(x, CAVE_Y, self.word(ds::CAVE_BASE), 0, ds::PAGE2);
        x = 0;
        while x < SCREEN_WIDTH {
            self.mark_pixel(x as u16 as i32, CAVE_BOTTOM);
            x = (x + 1) as i16 as i32;
        }
        self.put_word(ds::LIMIT_X, self.int(ds::ENDS1 + 2 * room) - CAVE_INSET);
        self.put_word(ds::LIMIT_Y, LEFT_LIMIT);
    }

    async fn bonus7(&self, room: i32) {
        let mut x: i32;
        let mut index: i32;
        self.copy_page(ds::PAGE3, ds::PAGE2, COPY_PLAIN).await;
        self.paint_rect(0, PLAYFIELD_TOP, LAST_X, PLAYFIELD_EXTENT, 0, ds::PAGE2);
        index = 0;
        while index < PLANE_BYTES {
            self.put_byte(self.long(ds::COLLISION) + index, 0);
            index = (index + 1) as u16 as i32;
        }
        x = (-CAVE_STAGGER) as i16 as i32;
        while x <= (self.int(ds::ENDS7 + 2 * (room - BONUS_SEVEN_BASE)) - CAVE_HALF_TILE) {
            self.draw_sprite(
                x,
                LOWER_Y,
                (self.word(ds::ELEMENT_BASE) + LOWER_TILE) as u16 as i32,
                0,
                ds::PAGE2,
            );
            self.draw_sprite(
                (x + CAVE_STAGGER) as i16 as i32,
                CAVE_Y,
                (self.word(ds::ELEMENT_BASE) + UPPER_TILE) as u16 as i32,
                0,
                ds::PAGE2,
            );
            x = (x + CAVE_TILE_WIDTH) as i16 as i32;
        }
        self.draw_sprite(
            x,
            LOWER_Y,
            (self.word(ds::ELEMENT_BASE) + END_TILE) as u16 as i32,
            0,
            ds::PAGE2,
        );
        x = 0;
        while x < SCREEN_WIDTH {
            self.mark_pixel(x as u16 as i32, CAVE_BOTTOM);
            x = (x + 1) as i16 as i32;
        }
        self.put_word(
            ds::LIMIT_X,
            self.int(ds::ENDS7 + 2 * (room - BONUS_SEVEN_BASE)) - CAVE_INSET,
        );
        self.put_word(ds::LIMIT_Y, LEFT_LIMIT);
    }

    async fn bonus5(&self, room: i32) {
        let mut x: i32;
        let mut index: i32;
        self.copy_page(ds::PAGE3, ds::PAGE2, COPY_PLAIN).await;
        self.paint_rect(0, PLAYFIELD_TOP, LAST_X, PLAYFIELD_EXTENT, 0, ds::PAGE2);
        index = 0;
        while index < PLANE_BYTES {
            self.put_byte(self.long(ds::COLLISION) + index, 0);
            index = (index + 1) as u16 as i32;
        }
        x = (-CAVE_HALF_TILE) as i16 as i32;
        while x < self.int(ds::ENDS5 + 2 * (room - BONUS_FIVE_BASE)) {
            self.draw_sprite(
                x,
                CAVE_Y,
                (self.word(ds::CAVE_BASE) + 1) as u16 as i32,
                0,
                ds::PAGE2,
            );
            x = (x + CAVE_TILE_WIDTH) as i16 as i32;
        }
        self.draw_sprite(x, CAVE_Y, self.word(ds::CAVE_BASE), 0, ds::PAGE2);
        x = 0;
        while x < SCREEN_WIDTH {
            self.mark_pixel(x as u16 as i32, CAVE_BOTTOM);
            x = (x + 1) as i16 as i32;
        }
        self.put_word(
            ds::LIMIT_X,
            self.int(ds::ENDS5 + 2 * (room - BONUS_FIVE_BASE)) - CAVE_INSET,
        );
        self.put_word(ds::LIMIT_Y, LEFT_LIMIT);
    }

    fn bonus3(&self, mut room: i32) {
        let mut tile: i32;
        let mut pos: i32;
        let mut index: i32;
        let mut x: i32;
        self.clear_page(0, ds::PAGE2);
        index = 0;
        while index < PLANE_BYTES {
            self.put_byte(self.long(ds::COLLISION) + index, 0);
            index = (index + 1) as u16 as i32;
        }
        room = (room - BONUS_THREE_BASE) as u16 as i32;
        pos = 0;
        if (room & 1) == 0 {
            pos = BONUS_TILE_COUNT;
        }
        pos = (pos * PLACEMENT_WORDS) as u16 as i32;
        index = 0;
        while index <= LAST_BONUS_TILE {
            x = self.int(ds::BONUS_TILES + 2 * pos);
            x = (x >> TILE_SHIFT) as i16 as i32;
            x = (x << TILE_SHIFT) as i16 as i32;
            tile = (self.int(ds::BONUS_TILES + 2 * (pos + TILE_ID))) as u16 as i32;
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
            if tile < SHAFT_MID {
                self.draw_sprite(
                    x,
                    self.int(ds::BONUS_TILES + 2 * (pos + 1)),
                    ((self.word(ds::ELEMENT_BASE) + tile) - 1) as u16 as i32,
                    0,
                    ds::PAGE2,
                );
                self.mark_terrain(
                    (tile - 1) as u16 as i32,
                    x,
                    self.int(ds::BONUS_TILES + 2 * (pos + 1)),
                );
            } else {
                self.draw_sprite(
                    x,
                    self.int(ds::BONUS_TILES + 2 * (pos + 1)),
                    ((self.word(ds::CAVE_BASE) + tile) - SHAFT_MID) as u16 as i32,
                    0,
                    ds::PAGE2,
                );
            }
            pos = (pos + PLACEMENT_WORDS) as u16 as i32;
            index = (index + 1) as u16 as i32;
        }
        self.paint_rect(
            SHAFT_GAP_X,
            SHAFT_GAP_Y,
            SHAFT_GAP_WIDTH,
            SHAFT_GAP_HEIGHT,
            0,
            ds::PAGE2,
        );
        self.draw_sprite(
            0,
            0,
            (self.word(ds::ELEMENT_BASE) + SHAFT_OVERLAY) as u16 as i32,
            0,
            ds::PAGE2,
        );
        self.put_word(ds::LIMIT_X, SHAFT_RIGHT);
        self.put_word(ds::LIMIT_Y, SHAFT_LEFT);
    }

    // Save the return position and VGA colors before loading the bonus scene.
    // The stage selects the tile mapping while the room selects the object list.
    pub(super) async fn enter_bonus_room(&self, stage: i32, room: i32) {
        let mut effect_slot: i32;
        let mut back_page_index: i32 = 0;
        let mut room_visible: i32;
        let mut screen: i32;
        room_visible = 0;
        self.put_word(ds::RETURN_X, self.int(ds::PLAYER_X));
        self.put_word(ds::RETURN_Y, self.int(ds::PLAYER_Y));
        if stage == RESOURCE_ONE || stage == RESOURCE_FIVE || stage == RESOURCE_SEVEN {
            self.put_word(ds::SAVED_X, CAVE_START_X);
            self.put_word(ds::PLAYER_X, self.int(ds::SAVED_X));
            self.put_word(ds::SAVED_Y, CAVE_START_Y);
            self.put_word(ds::PLAYER_Y, self.int(ds::SAVED_Y));
        }
        if stage == RESOURCE_THREE {
            self.put_word(ds::SAVED_X, SHAFT_START_X);
            self.put_word(ds::PLAYER_X, self.int(ds::SAVED_X));
            self.put_word(ds::SAVED_Y, SHAFT_START_Y);
            self.put_word(ds::PLAYER_Y, self.int(ds::SAVED_Y));
        }
        self.put_word(ds::PLAYER_FACES_LEFT, 0);
        self.put_word(ds::BONUS_ENTRY, 0);
        self.put_word(ds::GHOST_PHASE, 0);
        self.put_word(ds::DEATH_PHASE, 0);
        self.put_word(ds::LAUNCHED, 0);
        self.put_word(ds::CHANGE_ROOM, 0);
        if self.byte(ds::VGA) != 0 {
            self.save_colors();
        }
        self.bonus_palette(stage);
        while self.int(ds::LIVES) >= 0 && self.word(ds::CHANGE_ROOM) == 0 {
            self.build_bonus(stage, room).await;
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
                self.update_player();
                if self.word(ds::CHANGE_ROOM) == 0 {
                    self.check_player();
                    if self.int(ds::LIVES) >= 0 && self.word(ds::DEATH_PHASE) == 0 {
                        self.draw_shield();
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
                if room_visible == 0 {
                    self.copy_page(ds::PAGE1, ds::PAGE0, COPY_FADE).await;
                    room_visible = 1;
                }
                self.present_frame(screen).await;
                self.pace_frame(FRAME_DELAY).await;
                if self.word(ds::DEATH_PHASE) != 0 || self.word(ds::CLIMBING) != 0 {
                    continue;
                }
                if self.int(ds::PLAYER_X) < ROOM_LEFT
                    && (stage == RESOURCE_ONE || stage == RESOURCE_FIVE || stage == RESOURCE_SEVEN)
                {
                    self.put_word(ds::CHANGE_ROOM, 1);
                }
                if stage == RESOURCE_THREE {
                    if self.int(ds::PLAYER_X) < SHAFT_START_X
                        && self.int(ds::PLAYER_Y) > SHAFT_EXIT_Y
                    {
                        self.put_word(ds::CHANGE_ROOM, 1);
                    } else if self.int(ds::PLAYER_X) < SHAFT_LEFT {
                        self.put_word(ds::PLAYER_X, SHAFT_LEFT);
                    }
                }
                if self.int(ds::PLAYER_X) > self.int(ds::LIMIT_X) {
                    self.put_word(ds::PLAYER_X, self.int(ds::LIMIT_X));
                }
            }
        }
        self.finish_room(back_page_index).await;
        self.put_word(ds::SAVED_X, self.int(ds::RETURN_X));
        self.put_word(ds::PLAYER_X, self.int(ds::SAVED_X));
        self.put_word(ds::SAVED_Y, self.int(ds::RETURN_Y));
        self.put_word(ds::PLAYER_Y, self.int(ds::SAVED_Y));
        self.put_word(ds::LAUNCHED, 0);
        self.put_word(ds::CHANGE_ROOM, 0);
        if self.byte(ds::VGA) != 0 {
            self.restore_colors();
        }
    }

    pub(super) fn bonus_palette(&self, stage: i32) {
        if stage == RESOURCE_ONE && self.byte(ds::VGA) != 0 {
            self.load_preset(ds::COLORS1);
        }
        if stage == RESOURCE_THREE && self.byte(ds::VGA) != 0 {
            self.load_preset(ds::COLORS2);
        }
        if stage == RESOURCE_FIVE && self.byte(ds::VGA) != 0 {
            self.load_preset(ds::COLORS4);
        }
        if stage == RESOURCE_SEVEN && self.byte(ds::VGA) != 0 {
            self.load_preset(ds::COLORS5);
        }
    }

    pub(super) async fn build_bonus(&self, stage: i32, room: i32) {
        self.set_clip_bottom(LAST_Y);
        if stage == RESOURCE_ONE {
            self.bonus1(room).await;
        }
        if stage == RESOURCE_THREE {
            self.bonus3(room);
        }
        if stage == RESOURCE_FIVE {
            self.bonus5(room).await;
        }
        if stage == RESOURCE_SEVEN {
            self.bonus7(room).await;
        }
        self.select_room(ds::EXTRA_OBJECTS, room);
        self.start_room();
    }
}
