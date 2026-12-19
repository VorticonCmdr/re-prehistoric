//! Retrace timing, input sampling and the VGA page operations used by the campaign.
use super::*;
const MOUSE_WEST: i32 = 310;
const MOUSE_EAST: i32 = 330;
const MOUSE_NORTH: i32 = 90;
const MOUSE_SOUTH: i32 = 110;
const FULL_VOLUME: i32 = 127;
const MID_Y: i32 = 100;
const BANK_BYTES: i32 = 8192;
const MOUSE_CENTER_X: i32 = 320;
const MOUSE_X_LIMIT: i32 = 640;
const RETRACE: i32 = 0;
const WAIT_BUTTON: i32 = 1;
const TIMED_SCREEN: i32 = 2;
pub(super) const PAGE_FLIP: i32 = 3;
const LEFT: i32 = 1;
const RIGHT: i32 = 2;
const UP: i32 = 4;
const DOWN: i32 = 8;
const FIRE: i32 = 16;
const TOGGLE_SOUND: i32 = 32;
const TOGGLE_EFFECTS: i32 = 64;
const MOUSE_FIRE: i32 = 128;

impl Game {
    pub(super) fn poll_controls(&self, input: i32, elapsed: i32) {
        let keys = input as u8 as i32;
        if (keys & ((((LEFT | RIGHT) | UP) | DOWN) | FIRE)) != 0 {
            self.put_byte(ds::MOUSE_ACTIVE, 0);
        } else if self.byte(ds::MOUSE_ACTIVE) == 0 && (keys & MOUSE_FIRE) != 0 {
            self.put_byte(ds::MOUSE_ACTIVE, 1);
            self.mouse_x.set(MOUSE_CENTER_X as i16 as i32);
            self.mouse_y.set(MID_Y);
            self.put_byte(ds::INPUT_DOWN, 0);
            self.put_byte(ds::INPUT_UP, 0);
            self.put_byte(ds::INPUT_RIGHT, 0);
            self.put_byte(ds::INPUT_LEFT, 0);
        }
        self.put_byte(ds::PRIMARY, i32::from((keys & (FIRE | MOUSE_FIRE)) != 0));
        if self.byte(ds::MOUSE_ACTIVE) != 0 {
            self.mouse_x
                .set((self.mouse_x.get() + ((input << 12) >> 20)) as i16 as i32);
            self.mouse_y
                .set((self.mouse_y.get() + (input >> 20)) as i16 as i32);
            if self.mouse_x.get() < 0 {
                self.mouse_x.set(0);
            }
            if self.mouse_x.get() > MOUSE_X_LIMIT {
                self.mouse_x.set(MOUSE_X_LIMIT as i16 as i32);
            }
            if self.mouse_y.get() < 0 {
                self.mouse_y.set(0);
            }
            if self.mouse_y.get() > SCREEN_ROWS {
                self.mouse_y.set(SCREEN_ROWS as i16 as i32);
            }
            if elapsed != 0 {
                self.put_byte(ds::INPUT_LEFT, i32::from(self.mouse_x.get() < MOUSE_WEST));
                self.put_byte(ds::INPUT_RIGHT, i32::from(self.mouse_x.get() > MOUSE_EAST));
                self.put_byte(ds::INPUT_UP, i32::from(self.mouse_y.get() < MOUSE_NORTH));
                self.put_byte(ds::INPUT_DOWN, i32::from(self.mouse_y.get() > MOUSE_SOUTH));
                if self.byte(ds::RECENTER) != 0 {
                    self.put_byte(ds::RECENTER, 0);
                    self.mouse_x.set(MOUSE_CENTER_X as i16 as i32);
                    self.mouse_y.set(MID_Y);
                }
            }
        } else {
            self.put_byte(ds::INPUT_LEFT, i32::from((keys & LEFT) != 0));
            self.put_byte(ds::INPUT_RIGHT, i32::from((keys & RIGHT) != 0));
            self.put_byte(ds::INPUT_UP, i32::from((keys & UP) != 0));
            self.put_byte(ds::INPUT_DOWN, i32::from((keys & DOWN) != 0));
        }
        if (keys & TOGGLE_SOUND) != 0 {
            self.put_byte(ds::SOUND_ENABLED, self.byte(ds::SOUND_ENABLED) ^ 1);
            self.put_word(
                ds::MASTER_VOLUME,
                if self.byte(ds::SOUND_ENABLED) != 0 {
                    FULL_VOLUME
                } else {
                    0
                },
            );
        }
        if (keys & TOGGLE_EFFECTS) != 0 {
            self.put_byte(ds::MUSIC_ENABLED, self.byte(ds::MUSIC_ENABLED) ^ 1);
        }
    }

    pub(super) async fn wait_retrace(&self) {
        self.yield_frame(RETRACE).await;
    }

    pub(super) fn fire_button(&self) -> i32 {
        return self.byte(ds::PRIMARY);
    }

    pub(super) fn read_controls(&self) {
        if self.byte(ds::MOUSE_ACTIVE) != 0 {
            self.put_byte(ds::RECENTER, 1);
        }
    }

    pub(super) async fn wait_input(&self) {
        while self.byte(ds::PRIMARY) != 0 {
            self.wait_retrace().await;
        }
        while self.byte(ds::PRIMARY) == 0 {
            self.yield_frame(WAIT_BUTTON).await;
        }
        while self.byte(ds::PRIMARY) != 0 {
            self.wait_retrace().await;
        }
        self.wait_retrace().await;
    }

    pub(super) async fn wait_screen(&self, seconds: i32) {
        let end: i32;
        while self.byte(ds::PRIMARY) != 0 {
            self.wait_retrace().await;
        }
        end = self.retraces.get() + (70 * seconds);
        while self.byte(ds::PRIMARY) == 0 && self.retraces.get() < end {
            self.yield_frame(TIMED_SCREEN).await;
        }
    }

    pub(super) async fn wait_ticks(&self, mut count: i32) {
        count = (count >> 1) as u16 as i32;
        if count != 0 {
            count = (count - 1) as u16 as i32;
        }
        while self.word(ds::TICKS) < count {
            self.wait_retrace().await;
        }
        self.put_word(ds::TICKS, 0);
    }

    pub(super) async fn pace_frame(&self, mut count: i32) {
        count = (count >> 1) as u16 as i32;
        if count != 0 {
            count = (count - 1) as u16 as i32;
        }
        while self.word(ds::TICKS) < count {
            self.handle_input();
            self.wait_retrace().await;
        }
        self.put_word(ds::TICKS, 0);
    }

    pub(super) fn set_clip_bottom(&self, y: i32) {
        self.put_word(ds::CLIP_BOTTOM, y);
    }

    pub(super) fn set_video_mode(&self, mode: i32) {
        self.video_mode.set(mode as u16 as i32);
        self.start_address.set(0);
    }

    pub(super) async fn display_start(&self, address: i32) {
        self.start_address.set(address as u16 as i32);
        self.wait_retrace().await;
    }

    pub(super) fn apply_palette(&self) {
        if self.byte(ds::PALETTE_INDEX) == 0 {
            self.set_colors(ds::SAVED_RED, ds::SAVED_GREEN, ds::SAVED_BLUE);
        }
        self.put_byte(ds::PALETTE_INDEX, 1);
    }

    pub(super) async fn show_page(&self, p: i32) {
        self.start_address
            .set((self.byte(p + page::NUMBER) * BANK_BYTES) as u16 as i32);
        self.apply_palette();
        self.yield_frame(PAGE_FLIP).await;
    }

    pub(super) async fn flip_page(&self, p: i32) {
        self.show_page(p).await;
    }

    pub(super) async fn copy_page(&self, from: i32, to: i32, effect: i32) {
        let mut row: i32;
        let mut pass: i32;
        let src = self.long(from + page::PIXELS) - PLANAR_MEMORY;
        let dest = self.long(to + page::PIXELS) - PLANAR_MEMORY;
        if effect == COPY_WIPE {
            pass = 0;
            while pass < 2 {
                if pass != 0 {
                    self.apply_palette();
                }
                row = 0;
                while row < SCREEN_ROWS {
                    let top = (row * PLANE_PITCH) as u16 as i32;
                    let bottom = ((LAST_Y - row) * PLANE_PITCH) as u16 as i32;
                    if pass != 0 {
                        self.strip(src + top, dest + top, PLANE_PITCH, 1);
                        self.strip(src + bottom, dest + bottom, PLANE_PITCH, 1);
                    } else {
                        self.fill(self.byte(to + page::NUMBER), 0, row, SCREEN_WIDTH, 1, 0);
                        self.fill(
                            self.byte(to + page::NUMBER),
                            0,
                            (LAST_Y - row) as u16 as i32,
                            SCREEN_WIDTH,
                            1,
                            0,
                        );
                    }
                    self.wait_retrace().await;
                    row = (row + 2) as u16 as i32;
                }
                pass = (pass + 1) as u16 as i32;
            }
            return;
        }
        if effect == COPY_FADE {
            while self.fade(0) != 0 {
                self.wait_retrace().await;
            }
        }
        self.strip(src, dest, PLANE_PITCH, SCREEN_ROWS);
        if effect == COPY_FADE {
            self.set_colors(ds::SAVED_RED, ds::SAVED_GREEN, ds::SAVED_BLUE);
            self.fade(2);
            while self.fade(1) != 0 {
                self.wait_retrace().await;
            }
            self.put_byte(ds::PALETTE_INDEX, 1);
        }
    }

    pub(super) fn clear_page(&self, color: i32, p: i32) {
        self.fill(
            self.byte(p + page::NUMBER),
            0,
            0,
            SCREEN_WIDTH,
            SCREEN_ROWS,
            color,
        );
    }

    pub(super) fn scroll_page(&self, direction: i32) {
        self.scroll_background(direction);
    }

    pub(super) fn load_image(&self, name: i32, p: i32, _flags: i32) {
        self.put_byte(ds::PALETTE_INDEX, 0);
        self.image(
            name,
            self.byte(p + page::NUMBER),
            ds::SAVED_RED,
            ds::SAVED_GREEN,
            ds::SAVED_BLUE,
        );
    }

    pub(super) fn load_sprites(&self, first: i32, name: i32, opaque: i32) -> i32 {
        return self.atlas(first, name, opaque, DESCRIPTORS);
    }

    pub(super) fn draw_sprite(&self, x: i32, y: i32, id: i32, _flags: i32, p: i32) {
        self.blit(
            x,
            y,
            id,
            self.byte(p + page::NUMBER),
            self.word(ds::CLIP_BOTTOM),
            0,
        );
    }

    pub(super) fn stamp_sprite(&self, x: i32, y: i32, id: i32, _flags: i32, p: i32) {
        self.blit(
            (x & (!7)) as i16 as i32,
            y,
            id,
            self.byte(p + page::NUMBER),
            LAST_Y,
            1,
        );
    }

    pub(super) fn paint_rect(
        &self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        color: i32,
        p: i32,
    ) {
        if x < 0 {
            x = 0;
        }
        if x > LAST_X {
            x = LAST_X as i16 as i32;
        }
        if y < 0 {
            y = 0;
        }
        if y > self.word(ds::CLIP_BOTTOM) {
            return;
        }
        if w < 0 {
            w = 0;
        }
        if h < 0 {
            h = 0;
        }
        if (x + w) > LAST_X {
            w = (LAST_X - x) as i16 as i32;
        }
        if (y + h) > self.word(ds::CLIP_BOTTOM) {
            h = (self.word(ds::CLIP_BOTTOM) - y) as i16 as i32;
        }
        self.fill(
            self.byte(p + page::NUMBER),
            x as u16 as i32,
            y as u16 as i32,
            (w + 1) as u16 as i32,
            (h + 1) as u16 as i32,
            color as u16 as i32,
        );
    }

    pub(super) fn draw_opaque_text(
        &self,
        x: i32,
        y: i32,
        s: i32,
        fg: i32,
        bg: i32,
        _font: i32,
        p: i32,
    ) {
        self.caption(x, y, s, fg, bg as i16 as i32, self.byte(p + page::NUMBER));
    }

    pub(super) fn draw_caption(&self, x: i32, y: i32, s: i32, fg: i32, _font: i32, p: i32) {
        self.caption(x, y, s, fg, (-1) as i16 as i32, self.byte(p + page::NUMBER));
    }

    pub(super) fn load_song(&self, index: i32, name: i32) {
        if self.byte(ds::SOUND_MODE) != i32::from(b'N') {
            self.put_long(ds::SONGS + 4 * index, self.asset(name));
        }
    }

    pub(super) fn load_voice(&self, index: i32, name: i32) {
        self.put_long(ds::VOICES + 4 * index, name);
    }

    pub(super) fn play_voice(&self, index: i32) {
        self.sample(self.long(ds::VOICES + 4 * index));
    }

    pub(super) fn nosound(&self) {
        self.sound(0);
    }

    pub(super) fn send_midi(&self, data: i32, _port: i32) {
        self.midi(data as u8 as i32);
    }
}

#[test]
fn native_bevy_reaches_first_room_with_local_assets() {
    use crate::{load_archive, prepare, run, Campaign, APP, UPLOAD};
    use std::{fs, path::Path};

    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../game");
    let files = [
        "HISTORIK.EXE",
        "FILESA.CUR",
        "FILESA.VGA",
        "FILESB.CUR",
        "FILESB.VGA",
    ];
    if files.iter().any(|name| !dir.join(name).is_file()) {
        return;
    }
    for name in files {
        UPLOAD.with_borrow_mut(|data| *data = fs::read(dir.join(name)).unwrap());
        assert!(if name == "HISTORIK.EXE" {
            prepare()
        } else {
            load_archive()
        });
    }

    let mut phase = RETRACE;
    for _ in 0..1600 {
        let input = if matches!(phase, WAIT_BUTTON | TIMED_SCREEN) {
            FIRE
        } else {
            0
        };
        phase = run(i32::from(b'S'), input);
        if phase == PAGE_FLIP {
            break;
        }
    }
    assert_eq!(phase, PAGE_FLIP);
    APP.with_borrow(|app| {
        let game = &app.world().non_send_resource::<Campaign>().game;
        assert_eq!(game.word(ds::LEVEL_DATA_NUMBER), 1);
        assert_eq!(game.word(ds::LIVES), 3);
        assert_eq!(
            (game.word(ds::PLAYER_X), game.word(ds::PLAYER_Y)),
            (100, 76)
        );
        assert_eq!(game.video.borrow().rgba.len(), 320 * 200 * 4);
    });
}
