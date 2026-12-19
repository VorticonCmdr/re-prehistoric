//! PC speaker note conversion for the alternate arrangements.
use super::*;
const OCTAVE_MASK: i32 = 7;
const FREQUENCY_SHIFT: i32 = 5;

impl Game {
    // Reuse one octave of frequencies. Each octave doubles the base frequency
    // before the final divide by 32.
    pub(super) fn play_speaker_note(&self, _channel: i32, note: i32) {
        let mut octave: i32;
        let mut hz: i32;
        let semitone: i32;
        octave = (note / SEMITONES) as u16 as i32;
        octave = (octave & OCTAVE_MASK) as u16 as i32;
        semitone = (note % SEMITONES) as u16 as i32;
        hz = self.word(ds::NOTE_FREQUENCIES + 2 * semitone);
        while octave != 0 {
            hz = (hz << 1) as u16 as i32;
            octave = (octave - 1) as u16 as i32;
        }
        hz = (hz >> FREQUENCY_SHIFT) as u16 as i32;
        if self.byte(ds::SOUND_ENABLED) != 0 {
            self.sound(hz);
        } else {
            self.nosound();
        }
    }

    pub(super) fn stop_speaker(&self, _channel: i32) {
        self.nosound();
    }
}
