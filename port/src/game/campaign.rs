//! Title sequence, sound effects, seven-stage campaign, game over, ending and directional wipes.
use super::*;
const VOICE_BONUS: i32 = 2;
const BONUS_MIDI_BYTES: i32 = 10;
const BONUS_NOTE: i32 = 36;
const BONUS_CHANNEL: i32 = 7;
const BONUS_PROGRAM: i32 = 46;
const VOICE_SPRING: i32 = 1;
const SPRING_MIDI_BYTES: i32 = 6;
const SPRING_NOTE: i32 = 36;
const VOICE_CLUB: i32 = 0;
const CLUB_MIDI_BYTES: i32 = 6;
const CLUB_NOTE: i32 = 24;
const VICTORY_START_Y: i32 = 198;
const VICTORY_END_Y: i32 = 73;
const VICTORY_STEP: i32 = 2;
const VICTORY_X: i32 = 64;
const GAME_OVER_WAIT: i32 = 8;
const TITLE_WAIT: i32 = 20;
pub(super) const STARTING_LIVES: i32 = 3;
const STRIP_ROWS: i32 = 10;
const DOWN_LIMIT: i32 = 210;
const STRIP_BYTES: i32 = 400;
const STRIP_COLUMNS: i32 = 2;
const RIGHT_LIMIT: i32 = 42;
const LAST_STRIP: i32 = 7600;
const LAST_STRIP_DST: i32 = 7792;
const LAST_STRIP_Y: i32 = 190;
const SCROLL_PADDING: i32 = 192;
const LAST_STRIP_X: i32 = 38;
const SCROLL_X_BIAS: i32 = 32;
const SCROLL_Y_BIAS: i32 = 203;

impl Game {
    pub(super) fn bonus_effect(&self) {
        let mut message_byte: i32;
        if self.byte(ds::MUSIC_ENABLED) != 0 {
            if self.byte(ds::SOUND_MODE) == i32::from(b'R') {
                self.midi_program(BONUS_CHANNEL, BONUS_PROGRAM);
                message_byte = 0;
                while message_byte < BONUS_MIDI_BYTES {
                    self.send_midi(
                        self.byte(ds::BONUS_MIDI + message_byte),
                        self.word(ds::MIDI_PORT),
                    );
                    message_byte = (message_byte + 1) as u16 as i32;
                }
            }
            if self.byte(ds::SOUND_MODE) == i32::from(b'S') {
                self.play_voice(VOICE_BONUS);
            }
            if self.byte(ds::SOUND_MODE) == i32::from(b'A') {
                self.note_off(EFFECT_CHANNEL);
                self.instrument(EFFECT_CHANNEL, ds::BONUS_OPL);
                self.play_note(EFFECT_CHANNEL, BONUS_NOTE, MIDI_MAX);
            }
        }
    }

    pub(super) fn spring_effect(&self) {
        let mut message_byte: i32;
        if self.byte(ds::MUSIC_ENABLED) != 0 {
            if self.byte(ds::SOUND_MODE) == i32::from(b'R') {
                message_byte = 0;
                while message_byte < SPRING_MIDI_BYTES {
                    self.send_midi(
                        self.byte(ds::SPRING_MIDI + message_byte),
                        self.word(ds::MIDI_PORT),
                    );
                    message_byte = (message_byte + 1) as u16 as i32;
                }
            }
            if self.byte(ds::SOUND_MODE) == i32::from(b'S') {
                self.play_voice(VOICE_SPRING);
            }
            if self.byte(ds::SOUND_MODE) == i32::from(b'A') {
                self.note_off(EFFECT_CHANNEL);
                self.instrument(EFFECT_CHANNEL, ds::SPRING_OPL);
                self.play_note(EFFECT_CHANNEL, SPRING_NOTE, MIDI_MAX);
            }
        }
    }

    pub(super) fn club_effect(&self) {
        let mut message_byte: i32;
        if self.byte(ds::MUSIC_ENABLED) != 0 {
            if self.byte(ds::SOUND_MODE) == i32::from(b'R') {
                message_byte = 0;
                while message_byte < CLUB_MIDI_BYTES {
                    self.send_midi(
                        self.byte(ds::CLUB_MIDI + message_byte),
                        self.word(ds::MIDI_PORT),
                    );
                    message_byte = (message_byte + 1) as u16 as i32;
                }
            }
            if self.byte(ds::SOUND_MODE) == i32::from(b'S') {
                self.play_voice(VOICE_CLUB);
            }
            if self.byte(ds::SOUND_MODE) == i32::from(b'A') {
                self.note_off(EFFECT_CHANNEL);
                self.instrument(EFFECT_CHANNEL, ds::CLUB_OPL);
                self.play_note(EFFECT_CHANNEL, CLUB_NOTE, MIDI_MAX);
            }
        }
    }

    async fn victory(&self) {
        let mut y: i32;
        let mut flip: i32;
        let mut screen: i32;
        flip = 0;
        if self.byte(ds::SOUND_MODE) != i32::from(b'I') {
            self.load_song(0, ds::ENDING);
        } else {
            self.load_song(0, ds::ENDING_BUZ);
        }
        self.load_sprites(self.word(ds::CHARSET_INDEX), ds::COOL2, 0);
        self.load_image(ds::COOL3, ds::PAGE2, 0);
        self.copy_page(ds::PAGE2, ds::PAGE0, COPY_FADE).await;
        self.play_song(0, SONG_VICTORY).await;
        y = VICTORY_START_Y as i16 as i32;
        while y >= VICTORY_END_Y {
            if flip != 0 {
                screen = ds::PAGE0;
            } else {
                screen = ds::PAGE1;
            }
            if self.byte(ds::PLANAR) != 0 || self.byte(ds::VGA) != 0 || self.byte(ds::HERCULES) != 0
            {
                flip = (flip ^ 1) as i16 as i32;
            }
            self.copy_page(ds::PAGE2, screen, 0).await;
            self.draw_sprite(VICTORY_X, y, self.word(ds::CHARSET_INDEX), 0, screen);
            self.show_page(screen).await;
            y = (y - VICTORY_STEP) as i16 as i32;
        }
        if flip != 0 {
            self.copy_page(ds::PAGE1, ds::PAGE0, 0).await;
            self.show_page(ds::PAGE0).await;
        }
        self.wait_input().await;
        self.clear_page(0, ds::PAGE1);
        self.copy_page(ds::PAGE1, ds::PAGE0, COPY_FADE).await;
        self.fade_music().await;
        self.free_song(0);
    }

    async fn game_over(&self) {
        if self.byte(ds::SOUND_MODE) != i32::from(b'I') {
            self.load_song(0, ds::DEATH);
        } else {
            self.load_song(0, ds::DEATH_BUZ);
        }
        self.load_image(ds::THE_END, ds::PAGE1, 0);
        self.play_song(0, SONG_GAME_OVER).await;
        self.copy_page(ds::PAGE1, ds::PAGE0, COPY_WIPE).await;
        self.wait_screen(GAME_OVER_WAIT).await;
        self.fade_music().await;
        self.free_song(0);
    }

    async fn title_screen(&self) {
        if self.byte(ds::SOUND_MODE) != i32::from(b'I') {
            self.load_song(0, ds::INTRO);
        } else {
            self.load_song(0, ds::INTRO_BUZ);
        }
        if self.byte(ds::SEEN_INTRO) == 0 {
            self.load_image(ds::TITUS, ds::PAGE1, 0);
            self.copy_page(ds::PAGE1, ds::PAGE0, COPY_FADE).await;
        }
        self.play_song(0, SONG_INTRO).await;
        if self.byte(ds::SEEN_INTRO) == 0 {
            self.load_image(ds::TITLE1, ds::PAGE1, 0);
            self.copy_page(ds::PAGE1, ds::PAGE0, COPY_FADE).await;
            self.wait_screen(TITLE_WAIT).await;
            self.load_image(ds::TITLE2, ds::PAGE1, 0);
            self.copy_page(ds::PAGE1, ds::PAGE0, COPY_FADE).await;
            self.wait_screen(TITLE_WAIT).await;
        }
        self.load_image(ds::BUBBLE, ds::PAGE1, 0);
        self.copy_page(ds::PAGE1, ds::PAGE0, COPY_FADE).await;
        self.wait_input().await;
        self.fade_music().await;
        self.free_song(0);
        self.put_byte(ds::SEEN_INTRO, 1);
    }

    fn load_effects(&self) {
        if self.byte(ds::SOUND_MODE) == i32::from(b'S') {
            self.load_voice(VOICE_CLUB, ds::CLUB_VOC);
            self.load_voice(VOICE_SPRING, ds::SPRING_VOC);
            self.load_voice(VOICE_BONUS, ds::BONUS_VOC);
        }
    }

    pub(super) async fn run_game(&self) {
        self.load_effects();
        loop {
            self.title_screen().await;
            self.put_long(ds::SCORE, 0);
            self.put_word(ds::LIVES, STARTING_LIVES);
            {
                if self.byte(ds::SOUND_MODE) != i32::from(b'I') {
                    self.load_song(0, ds::RIK1);
                } else {
                    self.load_song(0, ds::RIK1_BUZ);
                }
                self.level1().await;
                self.fade_music().await;
                self.free_song(0);
            }
            if self.int(ds::LIVES) >= 0 {
                if self.byte(ds::SOUND_MODE) != i32::from(b'I') {
                    self.load_song(0, ds::ROCKY1);
                } else {
                    self.load_song(0, ds::ROCKY1_BUZ);
                }
                self.level2().await;
                self.fade_music().await;
                self.free_song(0);
            }
            if self.int(ds::LIVES) >= 0 {
                if self.byte(ds::SOUND_MODE) != i32::from(b'I') {
                    self.load_song(0, ds::RIK6);
                } else {
                    self.load_song(0, ds::RIK6_BUZ);
                }
                self.level3().await;
                self.fade_music().await;
                self.free_song(0);
            }
            if self.int(ds::LIVES) >= 0 {
                if self.byte(ds::SOUND_MODE) != i32::from(b'I') {
                    self.load_song(0, ds::ROCKY2);
                } else {
                    self.load_song(0, ds::ROCKY2_BUZ);
                }
                self.level4().await;
                self.fade_music().await;
                self.free_song(0);
            }
            if self.int(ds::LIVES) >= 0 {
                if self.byte(ds::SOUND_MODE) != i32::from(b'I') {
                    self.load_song(0, ds::BOY16);
                } else {
                    self.load_song(0, ds::BOY16_BUZ);
                }
                self.level5().await;
                self.fade_music().await;
                self.free_song(0);
            }
            if self.int(ds::LIVES) >= 0 {
                if self.byte(ds::SOUND_MODE) != i32::from(b'I') {
                    self.load_song(0, ds::ROCKY3);
                } else {
                    self.load_song(0, ds::ROCKY3_BUZ);
                }
                self.level6().await;
                self.fade_music().await;
                self.free_song(0);
            }
            if self.int(ds::LIVES) >= 0 {
                if self.byte(ds::SOUND_MODE) != i32::from(b'I') {
                    self.load_song(0, ds::RIK8);
                } else {
                    self.load_song(0, ds::RIK8_BUZ);
                }
                self.level7().await;
                self.fade_music().await;
                self.free_song(0);
            }
            if self.int(ds::LIVES) >= 0 {
                self.victory().await;
            } else {
                self.game_over().await;
            }
        }
    }

    // The planar display starts at a byte address. Each row spans 40 bytes and
    // the horizontal argument is already in bytes.
    async fn scroll(&self, mut x: i32, y: i32) {
        x = (x + (y << 5)) as u16 as i32;
        x = (x + (y << 3)) as u16 as i32;
        self.display_start(x).await;
    }

    pub(super) async fn wipe_up(&self) {
        let mut displacement: i32;
        let mut src: i32;
        let mut dst: i32;
        self.copy_page(ds::PAGE1, ds::PAGE4, 0).await;
        src = self.long(ds::PAGE1 + page::PIXELS);
        dst = self.long(ds::PAGE0 + page::PIXELS);
        dst = dst + PLANE_BYTES;
        displacement = STRIP_ROWS;
        while displacement < DOWN_LIMIT {
            self.scroll(0, displacement).await;
            self.copy_strip(src, dst, PLANE_PITCH, STRIP_ROWS);
            src = src + STRIP_BYTES;
            dst = dst + STRIP_BYTES;
            displacement = (displacement + STRIP_ROWS) as u16 as i32;
        }
        self.show_page(ds::PAGE4).await;
        self.copy_page(ds::PAGE4, ds::PAGE0, 0).await;
        self.copy_page(ds::PAGE4, ds::PAGE1, 0).await;
        self.show_page(ds::PAGE1).await;
    }

    pub(super) async fn wipe_left(&self) {
        let mut displacement: i32;
        let mut src: i32;
        let mut dst: i32;
        self.copy_page(ds::PAGE1, ds::PAGE4, 0).await;
        src = self.long(ds::PAGE1 + page::PIXELS);
        dst = self.long(ds::PAGE0 + page::PIXELS);
        dst = dst + PLANE_PITCH;
        displacement = STRIP_COLUMNS;
        while displacement < RIGHT_LIMIT {
            self.scroll(displacement, 0).await;
            self.copy_strip(src, dst, STRIP_COLUMNS, SCREEN_ROWS);
            src = src + STRIP_COLUMNS;
            dst = dst + STRIP_COLUMNS;
            displacement = (displacement + STRIP_COLUMNS) as u16 as i32;
        }
        self.show_page(ds::PAGE4).await;
        self.copy_page(ds::PAGE4, ds::PAGE0, 0).await;
        self.copy_page(ds::PAGE4, ds::PAGE1, 0).await;
        self.show_page(ds::PAGE1).await;
    }

    pub(super) async fn wipe_down(&self) {
        let mut displacement: i32;
        let mut src: i32;
        let mut dst: i32;
        self.copy_page(ds::PAGE1, ds::PAGE4, 0).await;
        self.copy_page(ds::PAGE0, ds::PAGE1, 0).await;
        self.show_page(ds::PAGE1).await;
        self.copy_page(ds::PAGE4, ds::PAGE0, 0).await;
        src = self.long(ds::PAGE4 + page::PIXELS);
        dst = self.long(ds::PAGE0 + page::PIXELS);
        src = src + LAST_STRIP;
        dst = dst + LAST_STRIP_DST;
        displacement = LAST_STRIP_Y as u16 as i32;
        while displacement != 0 {
            self.scroll(SCROLL_PADDING, displacement).await;
            self.copy_strip(src, dst, PLANE_PITCH, STRIP_ROWS);
            src = src - STRIP_BYTES;
            dst = dst - STRIP_BYTES;
            displacement = (displacement - STRIP_ROWS) as u16 as i32;
        }
        self.show_page(ds::PAGE4).await;
        self.copy_page(ds::PAGE4, ds::PAGE0, 0).await;
        self.copy_page(ds::PAGE4, ds::PAGE1, 0).await;
        self.show_page(ds::PAGE1).await;
    }

    pub(super) async fn wipe_right(&self) {
        let mut displacement: i32;
        let mut src: i32;
        let mut dst: i32;
        self.copy_page(ds::PAGE1, ds::PAGE4, 0).await;
        self.copy_page(ds::PAGE0, ds::PAGE1, 0).await;
        self.show_page(ds::PAGE1).await;
        self.copy_page(ds::PAGE4, ds::PAGE0, 0).await;
        src = self.long(ds::PAGE4 + page::PIXELS);
        dst = self.long(ds::PAGE1 + page::PIXELS);
        src = src + LAST_STRIP_X;
        dst = dst - STRIP_COLUMNS;
        displacement = LAST_STRIP_X;
        while displacement != 0 {
            self.scroll((displacement + SCROLL_X_BIAS) as u16 as i32, SCROLL_Y_BIAS)
                .await;
            self.copy_strip(src, dst, STRIP_COLUMNS, SCREEN_ROWS);
            src = src - STRIP_COLUMNS;
            dst = dst - STRIP_COLUMNS;
            displacement = (displacement - STRIP_COLUMNS) as u16 as i32;
        }
        self.show_page(ds::PAGE4).await;
        self.copy_page(ds::PAGE4, ds::PAGE0, 0).await;
        self.copy_page(ds::PAGE4, ds::PAGE1, 0).await;
        self.show_page(ds::PAGE1).await;
    }
}
