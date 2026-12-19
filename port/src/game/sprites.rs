//! Dirty rectangles, queued sprites, and mirrored frame caching for planar VGA pages.
use super::*;
const PAGE_MASK: i32 = 0;
const LEFT_BYTE: i32 = 1;
const TOP_ROW: i32 = 2;
const ROW_BYTES: i32 = 3;
const ROW_COUNT: i32 = 4;
const HEALTH_ROWS: i32 = 9;
const ARENA_X_BYTE: i32 = 10;
const ARENA_TOP: i32 = 7;
const ARENA_WIDTH_BYTES: i32 = 30;
const ARENA_ROWS: i32 = 192;
const MIRROR_SLOTS: i32 = 256;
const PLANAR_PAGE_MASK: i32 = 2;
const BAND_HEIGHT: i32 = 10;
const ALT_LIFT_LEFT: i32 = 13;
const ALT_LIFT_RIGHT: i32 = 15;
const LIFT_LEFT: i32 = 1;
const LIFT_RIGHT: i32 = 3;
const TILE_WIDTH: i32 = 16;
const LIFT_INDEX: i32 = 999;

impl Game {
    pub(super) fn init_sprite_tables(&self) {
        let mut slot: i32;
        let _saved_register: i32;
        slot = 0;
        while slot < MIRROR_SLOTS {
            self.put_byte(ds::MIRROR_INDEX + slot, 0);
            self.put_byte(ds::MIRRORED + slot, 0);
            slot = (slot + 1) as u16 as i32;
        }
        slot = 0;
        while slot < DIRTY_TABLE_BYTES {
            self.put_byte(ds::DIRTY_RECTS + slot, 0);
            slot = (slot + RECT_SIZE) as u16 as i32;
        }
        self.put_word(ds::MIRROR_COUNT, 0);
        self.put_word(ds::QUEUED, 0);
    }

    // A zero mask marks a free slot. Horizontal units are screen bytes. Each
    // five-byte entry stores the page mask, X, Y, width and height.
    fn invalidate(&self, mask: i32, x: i32, y: i32, width: i32, height: i32) {
        let mut rect_offset: i32;
        rect_offset = 0;
        while self.byte(ds::DIRTY_RECTS + (rect_offset + PAGE_MASK)) != 0 {
            rect_offset = (rect_offset + RECT_SIZE) as u16 as i32;
        }
        self.put_byte(ds::DIRTY_RECTS + (rect_offset + PAGE_MASK), mask);
        self.put_byte(ds::DIRTY_RECTS + (rect_offset + LEFT_BYTE), x);
        self.put_byte(ds::DIRTY_RECTS + (rect_offset + TOP_ROW), y);
        self.put_byte(ds::DIRTY_RECTS + (rect_offset + ROW_BYTES), width);
        self.put_byte(ds::DIRTY_RECTS + (rect_offset + ROW_COUNT), height);
    }

    pub(super) fn invalidate_screen(&self) {
        self.invalidate(PLANAR_PAGE_MASK, 0, 0, PLANE_PITCH, SCREEN_ROWS);
        self.invalidate(1, 0, 0, PLANE_PITCH, SCREEN_ROWS);
    }

    pub(super) fn refresh_hud(&self) {
        self.invalidate(PLANAR_PAGE_MASK, 0, 0, PLANE_PITCH, BAND_HEIGHT);
        self.invalidate(1, 0, 0, PLANE_PITCH, BAND_HEIGHT);
    }

    pub(super) fn refresh_line(&self) {
        self.invalidate(PLANAR_PAGE_MASK, 0, BAND_HEIGHT, PLANE_PITCH, HEALTH_ROWS);
        self.invalidate(1, 0, BAND_HEIGHT, PLANE_PITCH, HEALTH_ROWS);
    }

    pub(super) fn refresh_arena(&self) {
        self.invalidate(
            PLANAR_PAGE_MASK,
            ARENA_X_BYTE,
            ARENA_TOP,
            ARENA_WIDTH_BYTES,
            ARENA_ROWS,
        );
        self.invalidate(1, ARENA_X_BYTE, ARENA_TOP, ARENA_WIDTH_BYTES, ARENA_ROWS);
    }

    fn mirror_planar(&self, index: i32) {
        self.atlas_flip(index, index);
    }

    // Page 2 holds the clean background. On planar displays, shift mask 1 to 2
    // on the first frame and restore the rectangle when its page returns.
    pub(super) fn erase_sprites(&self, screen: i32) {
        let mut offset: i32;
        let mut rect_offset: i32;
        let src: i32;
        let dest: i32;
        let _bank: i32;
        let mut width: i32;
        let mut x: i32;
        src = self.long(ds::PAGE2 + page::PIXELS);
        dest = self.long(screen + page::PIXELS);
        rect_offset = 0;
        while rect_offset < DIRTY_TABLE_BYTES {
            if self.byte(ds::DIRTY_RECTS + (rect_offset + PAGE_MASK)) != 0 {
                width = (self.byte(ds::DIRTY_RECTS + (rect_offset + ROW_BYTES))) as u16 as i32;
                x = (self.byte(ds::DIRTY_RECTS + (rect_offset + LEFT_BYTE))) as u16 as i32;
                if self.byte(ds::DIRTY_RECTS + (rect_offset + PAGE_MASK)) == PLANAR_PAGE_MASK {
                    offset = (self.byte(ds::DIRTY_RECTS + (rect_offset + TOP_ROW)) * PLANE_PITCH)
                        as u16 as i32;
                    offset = (offset + x) as u16 as i32;
                    self.copy_strip(
                        src + offset,
                        dest + offset,
                        width,
                        self.byte(ds::DIRTY_RECTS + (rect_offset + ROW_COUNT)),
                    );
                    self.put_byte(ds::DIRTY_RECTS + (rect_offset + PAGE_MASK), 0);
                }
                self.put_byte(
                    ds::DIRTY_RECTS + (rect_offset + PAGE_MASK),
                    self.byte(ds::DIRTY_RECTS + (rect_offset + PAGE_MASK)) << 1,
                );
            }
            rect_offset = (rect_offset + RECT_SIZE) as u16 as i32;
        }
    }

    // Flip hardware pages where possible. On packed banked displays, copy only
    // dirty strips from the back buffer and retire the previous frame.
    pub(super) async fn present_frame(&self, screen: i32) {
        let _offset: i32;
        let _rect_offset: i32;
        let _src: i32;
        let _dest: i32;
        let _bank: i32;
        let _width: i32;
        let _x: i32;
        self.flip_page(screen).await;
    }

    fn mark_sprite(&self, mut x: i32, mut y: i32, index: i32) {
        let mut width: i32;
        let mut height: i32;
        height = (self.word(self.long(ds::SHAPES) + 20 * index + shape::HEIGHT)) as u16 as i32;
        width = (self.word(self.long(ds::SHAPES) + 20 * index + shape::STRIDE)) as i16 as i32;
        width = (width + 1) as i16 as i32;
        if y > LAST_Y || x > LAST_X {
            return;
        }
        if x < 0 {
            x = 0;
        }
        if y < 0 {
            y = 0;
        }
        if (y + height) > SCREEN_ROWS {
            height = (SCREEN_ROWS - y) as u16 as i32;
        }
        x = (x >> 3) as i16 as i32;
        if (x + width) > PLANE_PITCH {
            width = (PLANE_PITCH - x) as i16 as i32;
        }
        self.invalidate(
            1,
            x as u16 as i32,
            y as u16 as i32,
            width as u16 as i32,
            height,
        );
    }

    fn draw_lift(&self, x: i32, y: i32, screen: i32) {
        let mut left: i32;
        let mut right: i32;
        if self.word(ds::LEVEL_DATA_NUMBER) == RESOURCE_THREE {
            left = ALT_LIFT_LEFT;
            right = ALT_LIFT_RIGHT;
        } else {
            left = LIFT_LEFT;
            right = LIFT_RIGHT;
        }
        left = (left + (self.word(ds::ELEMENT_BASE) - 1)) as u16 as i32;
        right = (right + (self.word(ds::ELEMENT_BASE) - 1)) as u16 as i32;
        self.draw_sprite(x, y, left, 0, screen);
        self.draw_sprite((x + TILE_WIDTH) as i16 as i32, y, right, 0, screen);
        self.mark_sprite(x, y, left);
        self.mark_sprite((x + TILE_WIDTH) as i16 as i32, y, right);
    }

    // Store one-based sprite IDs as zero-based indices. The caller supplies
    // priority but the queue draws in insertion order.
    pub(super) fn queue_sprite(&self, _priority: i32, x: i32, y: i32, sprite: i32, flip: i32) {
        self.put_word(ds::SPRITE_ACTIVE + 2 * self.word(ds::QUEUED), 1);
        self.put_word(ds::SPRITE_X + 2 * self.word(ds::QUEUED), x);
        self.put_word(ds::SPRITE_Y + 2 * self.word(ds::QUEUED), y);
        self.put_word(ds::SPRITE_ID + 2 * self.word(ds::QUEUED), sprite - 1);
        self.put_word(ds::SPRITE_FLIP + 2 * self.word(ds::QUEUED), flip);
        self.put_word(ds::QUEUED, self.word(ds::QUEUED) + 1);
    }

    // ID 999 draws a two-tile platform. For ordinary sprites prefer a cached
    // mirror, otherwise flip the original only when its orientation changes.
    pub(super) fn paint_sprites(&self, screen: i32) {
        let mut slot: i32;
        let mut id: i32;
        let mut index: i32;
        slot = 0;
        while slot < self.word(ds::QUEUED) {
            id = self.word(ds::SPRITE_ID + 2 * slot);
            if id == LIFT_INDEX {
                self.draw_lift(
                    self.int(ds::SPRITE_X + 2 * slot),
                    self.int(ds::SPRITE_Y + 2 * slot),
                    screen,
                );
            } else {
                if self.byte(ds::MIRROR_INDEX + id) != 0 {
                    if self.word(ds::SPRITE_FLIP + 2 * slot) != 0 {
                        index = ((self.word(ds::NEXT_SPRITE) + self.byte(ds::MIRROR_INDEX + id))
                            - 1) as u16 as i32;
                    } else {
                        index = (self.word(ds::SPRITE_BASE) + id) as u16 as i32;
                    }
                } else {
                    if self.word(ds::SPRITE_FLIP + 2 * slot) != self.byte(ds::MIRRORED + id) {
                        self.mirror_planar((self.word(ds::SPRITE_BASE) + id) as u16 as i32);
                        self.put_byte(ds::MIRRORED + id, self.word(ds::SPRITE_FLIP + 2 * slot));
                    }
                    index = (self.word(ds::SPRITE_BASE) + id) as u16 as i32;
                }
                self.draw_sprite(
                    self.int(ds::SPRITE_X + 2 * slot),
                    self.int(ds::SPRITE_Y + 2 * slot),
                    index,
                    0,
                    screen,
                );
                self.mark_sprite(
                    self.int(ds::SPRITE_X + 2 * slot),
                    self.int(ds::SPRITE_Y + 2 * slot),
                    index,
                );
            }
            slot = (slot + 1) as u16 as i32;
        }
        self.put_word(ds::QUEUED, 0);
    }

    // Precompute a mirror just past the live shape range. The lookup is one-
    // based so zero still means there is no cached copy.
    pub(super) fn cache_mirror(&self, sprite: i32) {
        let index = (self.word(ds::NEXT_SPRITE) + self.word(ds::MIRROR_COUNT)) as u16 as i32;
        let original = ((self.word(ds::SPRITE_BASE) + sprite) - 1) as u16 as i32;
        self.copy_descriptor(
            self.long(ds::SHAPES) + 20 * index,
            self.long(ds::SHAPES) + 20 * original,
        );
        self.atlas_flip(index, original);
        self.put_byte(ds::MIRROR_INDEX + (sprite - 1), {
            self.put_word(ds::MIRROR_COUNT, self.word(ds::MIRROR_COUNT) + 1);
            self.word(ds::MIRROR_COUNT)
        });
    }
}
