//! Text-mode stage bonus counters and graphical level announcements.
use super::*;
const MODE_TEXT: i32 = 3;
const MODE_PLANAR: i32 = 13;
const TEXT_CELLS: i32 = 2000;
const TEXT_MID_X: i32 = 40;
const BRIGHT_TEXT: i32 = 8;
const TEXT_COLUMNS: i32 = 80;
const FONT_SHIFT: i32 = 3;
const FONT_HEIGHT: i32 = 8;
const CELL_BYTES: i32 = 2;
const WHITE: i32 = 15;
const SCORE_WIDTH: i32 = 6;
const SCORE_COLUMN: i32 = 8;
const LEVEL_DIGIT: i32 = 6;
const STAGE_ROW: i32 = 4;
const COMPLETE_ROW: i32 = 6;
const HEADING_ROW: i32 = 9;
const BONUS_ROW: i32 = 12;
const LIVES_ROW: i32 = 15;
const SCORE_ROW: i32 = 18;
const TALLY_PAUSE: i32 = 4;
const BONUS_STEP: i32 = 2;
const POINTS_PER_STEP: i32 = 20;
const POINTS_PER_LIFE: i32 = 1000;
const LOADING_DIGIT: i32 = 20;
const WAIT_ROW: i32 = 11;
const LOADING_ROW: i32 = 13;
const TALLY_LEVEL: i32 = 0;
const TALLY_COMPLETE: i32 = 1;
const TALLY_HEADING: i32 = 2;
const TALLY_BONUS: i32 = 3;
const TALLY_LIFE: i32 = 4;
const TALLY_SCORE: i32 = 5;
const TALLY_WAIT: i32 = 6;
const TALLY_LOADING: i32 = 7;

impl Game {
    fn clear_text(&self) {
        let start = TEXT_CELLS_ADDR as usize;
        self.ram.borrow_mut()[start..start + (CELL_BYTES * TEXT_CELLS) as usize].fill(0);
    }

    fn length(&self, text: i32) -> i32 {
        self.string(text).len() as i32
    }

    fn centered(&self, text: i32, row: i32) {
        let bytes = self.string(text);
        let left = TEXT_MID_X - (bytes.len() as i32 >> 1);
        let mut cell = TEXT_CELLS_ADDR + (row * TEXT_COLUMNS + left) * CELL_BYTES;
        for ch in bytes {
            self.put_byte(cell, i32::from(ch));
            self.put_byte(cell + 1, WHITE | BRIGHT_TEXT);
            cell += CELL_BYTES;
        }
    }

    fn number_line(&self, text: i32, value: i32, pad: i32, row: i32) {
        let mut digit: i32;
        let text_length: i32;
        let digits = SCRATCH_DIGITS;
        self.format_number(digits, value);
        text_length = self.length(digits) as u16 as i32;
        digit = 0;
        while digit < (SCORE_WIDTH - text_length) {
            self.put_byte(text + (digit + SCORE_COLUMN), pad);
            digit = (digit + 1) as u16 as i32;
        }
        digit = 0;
        while digit < text_length {
            self.put_byte(
                text + (((SCORE_WIDTH - text_length) + digit) + SCORE_COLUMN),
                self.signed_byte(digits + digit),
            );
            digit = (digit + 1) as u16 as i32;
        }
        self.centered(text, row);
    }

    // The counter is a copy of the remaining lives. Convert two bonus units to
    // twenty points per step, then add a thousand per life.
    pub(super) async fn tally_stage_bonus(&self, mut units: i32, stage: i32) {
        let mut count: i32;
        let line: i32;
        let pad: i32;
        if (stage & 1) != 0 {
            self.put_word(ds::LIVES, self.int(ds::LIVES) + 1);
        }
        self.fade_music().await;
        self.free_song(0);
        if self.byte(ds::SOUND_MODE) != i32::from(b'I') {
            self.load_song(0, ds::TALLY_SONG);
        } else {
            self.load_song(0, ds::TALLY_BUZ);
        }
        self.play_song(0, SONG_TALLY).await;
        count = self.int(ds::LIVES) as u16 as i32;
        line = self.long(ds::BONUS_LINES + 4 * TALLY_LEVEL);
        self.put_byte(line + LEVEL_DIGIT, stage + i32::from(b'0'));
        self.set_video_mode(MODE_TEXT);
        self.clear_text();
        pad = i32::from(b' ');
        self.centered(self.long(ds::BONUS_LINES + 4 * TALLY_LEVEL), STAGE_ROW);
        self.centered(
            self.long(ds::BONUS_LINES + 4 * TALLY_COMPLETE),
            COMPLETE_ROW,
        );
        self.centered(self.long(ds::BONUS_LINES + 4 * TALLY_HEADING), HEADING_ROW);
        self.number_line(
            self.long(ds::BONUS_LINES + 4 * TALLY_BONUS),
            units,
            pad as i16 as i32,
            BONUS_ROW,
        );
        self.number_line(
            self.long(ds::BONUS_LINES + 4 * TALLY_LIFE),
            count,
            pad as i16 as i32,
            LIVES_ROW,
        );
        self.number_line(
            self.long(ds::BONUS_LINES + 4 * TALLY_SCORE),
            self.long(ds::SCORE),
            i32::from(b'0'),
            SCORE_ROW,
        );
        self.wait_screen(TALLY_PAUSE).await;
        while units != 0 {
            units = (units - BONUS_STEP) as u16 as i32;
            self.put_long(ds::SCORE, self.long(ds::SCORE) + POINTS_PER_STEP);
            self.number_line(
                self.long(ds::BONUS_LINES + 4 * TALLY_BONUS),
                units,
                pad as i16 as i32,
                BONUS_ROW,
            );
            self.number_line(
                self.long(ds::BONUS_LINES + 4 * TALLY_SCORE),
                self.long(ds::SCORE),
                i32::from(b'0'),
                SCORE_ROW,
            );
            self.wait_retrace().await;
        }
        while count != 0 {
            count = (count - 1) as u16 as i32;
            self.put_long(ds::SCORE, self.long(ds::SCORE) + POINTS_PER_LIFE);
            self.number_line(
                self.long(ds::BONUS_LINES + 4 * TALLY_LIFE),
                count,
                pad as i16 as i32,
                LIVES_ROW,
            );
            self.number_line(
                self.long(ds::BONUS_LINES + 4 * TALLY_SCORE),
                self.long(ds::SCORE),
                i32::from(b'0'),
                SCORE_ROW,
            );
            self.wait_retrace().await;
        }
        self.wait_screen(TALLY_PAUSE).await;
        self.set_video_mode(MODE_PLANAR);
    }

    pub(super) async fn show_level_number(&self, stage: i32) {
        self.put_byte(
            self.long(ds::BONUS_LINES + 4 * TALLY_LOADING) + LOADING_DIGIT,
            i32::from(b'0') + stage,
        );
        self.clear_page(0, ds::PAGE1);
        for (line, row) in [(TALLY_WAIT, WAIT_ROW), (TALLY_LOADING, LOADING_ROW)] {
            let text = self.long(ds::BONUS_LINES + 4 * line);
            let width = self.length(text) << FONT_SHIFT;
            self.draw_caption(
                MID_X - (width >> 1),
                (row << FONT_SHIFT) + FONT_HEIGHT,
                text,
                WHITE,
                0,
                ds::PAGE1,
            );
        }
        self.copy_page(ds::PAGE1, ds::PAGE0, COPY_FADE).await;
    }
}
