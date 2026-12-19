//! Decode DUR collision runs alongside the room placement stream.
use super::*;
const FIRST_PIXEL: i32 = 128;
const RUN_WORDS: i32 = 3;
const RUN_Y: i32 = 1;
const RUN_WIDTH: i32 = 2;
const FLOOR_INK: i32 = 4;
const ARENA_SPAN: i32 = 10000;
const FLOOR_STEP: i32 = 48;
const FLOOR_Y: i32 = 168;
const DECORATION_RANGE: i32 = 134;
const DECORATION_TOP: i32 = 10;
const DECORATION_COUNT: i32 = 2;
const FIRST_DECORATION: i32 = 17;

impl Game {
    pub(super) fn mark_pixel(&self, x: i32, y: i32) {
        // Offscreen rows wrap within the original 16-bit collision buffer.
        let offset = ((x >> 3) + y * PLANE_PITCH) as u16;
        let address = self.long(ds::COLLISION) + i32::from(offset);
        let mask = FIRST_PIXEL >> (x & BIT_INDEX_MASK);
        self.put_byte(address, self.byte(address) | mask);
    }

    // Read X, Y and width triples until X is -1. Advance the collision bit once
    // per pixel, clipping horizontally as the original does.
    pub(super) fn mark_terrain(&self, tile: i32, left: i32, top: i32) {
        // Each DUR tile has twelve signed words. An X value of -1 ends the list.
        let mut run = ds::RUNS + 24 * tile;
        while self.int(run) != -1 {
            let x = left + self.int(run);
            let y = top + self.int(run + 2 * RUN_Y);
            let width = self.int(run + 2 * RUN_WIDTH);
            for column in x..x + width {
                if (0..SCREEN_WIDTH).contains(&column) {
                    self.mark_pixel(column, y);
                }
            }
            run += 2 * RUN_WORDS;
        }
    }

    // Each room stores the last tile index, so add one per preceding room. Each
    // tile consumes three words. Drawing and collision use the same X rounded
    // down to a multiple of 16.
    pub(super) async fn draw_terrain(&self, last_tile: i32, placements: i32, room: i32) {
        let mut index: i32;
        let mut tile_offset: i32;
        let mut x: i32;
        self.copy_page(ds::PAGE3, ds::PAGE2, 0).await;
        index = 0;
        while index < PLANE_BYTES {
            self.put_byte(self.long(ds::COLLISION) + index, 0);
            index = (index + 1) as u16 as i32;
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
                self.int(placements + 2 * (tile_offset + 1)),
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

    pub(super) fn draw_cave(&self, _room: i32) {
        let mut x: i32;
        let mut id: i32;
        let mut y: i32;
        if self.byte(ds::VGA) != 0 {
            self.load_preset(ds::COLORS0);
        }
        x = 0;
        while x < PLANE_BYTES {
            self.put_byte(self.long(ds::COLLISION) + x, 0);
            x = (x + 1) as u16 as i32;
        }
        if self.byte(ds::CGA) != 0 || self.byte(ds::HERCULES) != 0 {
            x = 1;
        } else {
            x = FLOOR_INK;
        }
        self.paint_rect(
            0,
            PLAYFIELD_TOP,
            LAST_X,
            PLAYFIELD_EXTENT,
            x as i16 as i32,
            ds::PAGE2,
        );
        x = 0;
        while x < ARENA_SPAN {
            self.draw_sprite(
                x as i16 as i32,
                FLOOR_Y,
                (self.word(ds::ELEMENT_BASE) + 1) as u16 as i32,
                0,
                ds::PAGE2,
            );
            self.mark_terrain(1, x as i16 as i32, FLOOR_Y);
            id = (((self.random() % DECORATION_COUNT) + self.word(ds::ELEMENT_BASE))
                + FIRST_DECORATION) as u16 as i32;
            y = ((self.random() % DECORATION_RANGE) + DECORATION_TOP) as u16 as i32;
            self.draw_sprite(
                (self.random() % SCREEN_WIDTH) as i16 as i32,
                y as i16 as i32,
                id,
                0,
                ds::PAGE2,
            );
            x = (x + FLOOR_STEP) as u16 as i32;
        }
    }
}
