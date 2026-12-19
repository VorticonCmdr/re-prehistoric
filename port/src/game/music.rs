//! Song selection, channel routing, volume ramps and MT-32 program assignments.
use super::*;
const MIDI_CHANNELS: i32 = 16;
const MIDI_DRUMS: i32 = 9;
const MIDI_CONTROL: i32 = 176;
const ALL_NOTES_OFF: i32 = 123;
const FADE_STEP: i32 = 4;
const FADE_TICKS: i32 = 4;
const CHANNEL_VOLUME: i32 = 7;
const START_DELAY: i32 = 10;

impl Game {
    // Mute the hardware channels without losing the saved per-channel volumes.
    // Restore them when playback becomes audible again.
    fn set_audible(&self, enabled: i32) {
        let mut voice_index: i32;
        let state: i32;
        state = enabled as i16 as i32;
        if state != self.int(ds::AUDIBLE) {
            if state == 0 {
                voice_index = 0;
                while voice_index < RHYTHM_VOICES {
                    self.set_volume(voice_index as u16 as i32, 0);
                    self.note_off(voice_index as u16 as i32);
                    voice_index = (voice_index + 1) as i16 as i32;
                }
            } else {
                voice_index = 0;
                while voice_index < RHYTHM_VOICES {
                    self.set_volume(
                        voice_index as u16 as i32,
                        self.word(ds::VOLUMES + 2 * voice_index),
                    );
                    voice_index = (voice_index + 1) as i16 as i32;
                }
            }
        }
        self.put_word(ds::AUDIBLE, state);
    }

    pub(super) fn silence_midi(&self) {
        let mut voice_index: i32;
        voice_index = 0;
        while voice_index < MIDI_CHANNELS {
            self.send_midi(
                (MIDI_CONTROL + voice_index) as u16 as i32,
                self.word(ds::MIDI_PORT),
            );
            self.send_midi(ALL_NOTES_OFF, self.word(ds::MIDI_PORT));
            self.send_midi(0, self.word(ds::MIDI_PORT));
            voice_index = (voice_index + 1) as u16 as i32;
        }
    }

    pub(super) fn stop_music(&self) {
        if self.byte(ds::SOUND_MODE) != i32::from(b'N') {
            if self.byte(ds::SOUND_MODE) == i32::from(b'A')
                || self.byte(ds::SOUND_MODE) == i32::from(b'S')
            {
                self.set_audible(0);
            }
            self.stop_sequence();
            if self.byte(ds::SOUND_MODE) == i32::from(b'A')
                || self.byte(ds::SOUND_MODE) == i32::from(b'S')
            {
                self.set_audible(1);
            }
            if self.byte(ds::SOUND_MODE) == i32::from(b'R') {
                self.silence_midi();
            }
            if self.byte(ds::SOUND_MODE) == i32::from(b'I') {
                self.nosound();
            }
        }
    }

    pub(super) async fn fade_music(&self) {
        let mut fade_level: i32;
        let saved: i32;
        saved = self.int(ds::MASTER_VOLUME);
        if self.byte(ds::SOUND_MODE) != i32::from(b'N') {
            if self.byte(ds::SOUND_MODE) != i32::from(b'N')
                && self.byte(ds::SOUND_MODE) != i32::from(b'I')
            {
                fade_level = saved as i16 as i32;
                while fade_level >= FADE_STEP {
                    self.put_word(ds::MASTER_VOLUME, fade_level);
                    self.wait_ticks(FADE_TICKS).await;
                    fade_level = (fade_level - FADE_STEP) as i16 as i32;
                }
            }
            self.stop_music();
        }
        self.put_word(ds::MASTER_VOLUME, saved);
    }

    pub(super) fn midi_program(&self, channel: i32, program: i32) {
        self.send_midi(
            (MIDI_PROGRAM + channel) as u16 as i32,
            self.word(ds::MIDI_PORT),
        );
        self.send_midi(program, self.word(ds::MIDI_PORT));
        self.send_midi(
            (MIDI_CONTROL + channel) as u16 as i32,
            self.word(ds::MIDI_PORT),
        );
        self.send_midi(CHANNEL_VOLUME, self.word(ds::MIDI_PORT));
        self.send_midi(MIDI_MAX, self.word(ds::MIDI_PORT));
    }

    pub(super) fn free_song(&self, index: i32) {
        self.put_long(ds::SONGS + 4 * index, 0);
    }

    pub(super) async fn play_song(&self, index: i32, arrangement: i32) {
        let mut voice_index: i32;
        let mut midi_index: i32;
        if self.byte(ds::SOUND_MODE) == i32::from(b'A')
            || self.byte(ds::SOUND_MODE) == i32::from(b'S')
            || self.byte(ds::SOUND_MODE) == i32::from(b'R')
            || self.byte(ds::SOUND_MODE) == i32::from(b'I')
        {
            if self.long(ds::SONGS + 4 * index) == 0 {
                return;
            }
            if self.byte(ds::PLAYING) != 0 {
                self.fade_music().await;
            }
            self.wait_ticks(START_DELAY).await;
            voice_index = 0;
            while voice_index < RHYTHM_VOICES {
                self.put_word(ds::VOLUMES + 2 * voice_index, 0);
                voice_index = (voice_index + 1) as i16 as i32;
            }
            if self.byte(ds::SOUND_MODE) == i32::from(b'S')
                || self.byte(ds::SOUND_MODE) == i32::from(b'A')
            {
                self.set_rhythm(1);
            }
            if self.byte(ds::SOUND_MODE) == i32::from(b'R') {
                midi_index = 0;
                while midi_index < MIDI_CHANNELS {
                    self.put_byte(ds::MIDI_NOTES + midi_index, NOTE_IDLE);
                    midi_index = (midi_index + 1) as u16 as i32;
                }
                self.put_byte(ds::MIDI_CHANNELS + 10, MIDI_DRUMS);
                self.put_byte(ds::MIDI_CHANNELS + 9, self.byte(ds::MIDI_CHANNELS + 10));
                self.put_byte(ds::MIDI_CHANNELS + 8, self.byte(ds::MIDI_CHANNELS + 9));
                self.put_byte(ds::MIDI_CHANNELS + 7, self.byte(ds::MIDI_CHANNELS + 8));
                self.put_byte(ds::MIDI_CHANNELS + 6, self.byte(ds::MIDI_CHANNELS + 7));
                self.put_byte(ds::MIDI_CHANNELS + 15, MIDI_DRUMS);
                self.put_byte(ds::MIDI_CHANNELS + 14, self.byte(ds::MIDI_CHANNELS + 15));
                self.put_byte(ds::MIDI_CHANNELS + 13, self.byte(ds::MIDI_CHANNELS + 14));
                self.put_byte(ds::MIDI_CHANNELS + 12, self.byte(ds::MIDI_CHANNELS + 13));
                self.put_byte(ds::MIDI_CHANNELS + 11, self.byte(ds::MIDI_CHANNELS + 12));
                self.put_byte(ds::MIDI_READY, 1);
                match arrangement {
                    SONG_GAME_OVER => {
                        self.put_byte(ds::MIDI_CHANNELS, 1);
                        self.put_byte(ds::MIDI_CHANNELS + 1, 2);
                        self.put_byte(ds::MIDI_CHANNELS + 2, 3);
                        self.put_byte(ds::MIDI_CHANNELS + 3, 4);
                        self.put_byte(ds::MIDI_CHANNELS + 4, 5);
                        self.put_byte(ds::MIDI_CHANNELS + 5, 5);
                        self.midi_program(1, 14);
                        self.midi_program(2, 34);
                        self.midi_program(3, 32);
                        self.midi_program(4, 56);
                        self.midi_program(5, 77);
                    }
                    SONG_TALLY => {
                        self.put_byte(ds::MIDI_CHANNELS, 1);
                        self.put_byte(ds::MIDI_CHANNELS + 1, 2);
                        self.put_byte(ds::MIDI_CHANNELS + 2, 3);
                        self.put_byte(ds::MIDI_CHANNELS + 3, 4);
                        self.put_byte(ds::MIDI_CHANNELS + 4, 5);
                        self.put_byte(ds::MIDI_CHANNELS + 5, 6);
                        self.midi_program(1, 69);
                        self.midi_program(2, 26);
                        self.midi_program(3, 44);
                        self.midi_program(4, 30);
                        self.midi_program(5, 24);
                        self.midi_program(6, 63);
                    }
                    SONG_STAGE_ONE => {
                        self.put_byte(ds::MIDI_CHANNELS, 1);
                        self.put_byte(ds::MIDI_CHANNELS + 1, 2);
                        self.put_byte(ds::MIDI_CHANNELS + 2, 3);
                        self.put_byte(ds::MIDI_CHANNELS + 3, 4);
                        self.put_byte(ds::MIDI_CHANNELS + 4, 5);
                        self.put_byte(ds::MIDI_CHANNELS + 5, 6);
                        self.midi_program(1, 28);
                        self.midi_program(2, 98);
                        self.midi_program(3, 44);
                        self.midi_program(4, 30);
                        self.midi_program(5, 117);
                        self.midi_program(6, 37);
                    }
                    SONG_STAGE_FIVE => {
                        self.put_byte(ds::MIDI_CHANNELS, 1);
                        self.put_byte(ds::MIDI_CHANNELS + 1, 2);
                        self.put_byte(ds::MIDI_CHANNELS + 2, 3);
                        self.put_byte(ds::MIDI_CHANNELS + 3, 4);
                        self.put_byte(ds::MIDI_CHANNELS + 4, 5);
                        self.put_byte(ds::MIDI_CHANNELS + 5, 6);
                        self.midi_program(1, 66);
                        self.midi_program(2, 92);
                        self.midi_program(3, 39);
                        self.midi_program(4, 30);
                        self.midi_program(5, 104);
                        self.midi_program(6, 43);
                    }
                    SONG_BOSS => {
                        self.put_byte(ds::MIDI_CHANNELS, 1);
                        self.put_byte(ds::MIDI_CHANNELS + 1, 2);
                        self.put_byte(ds::MIDI_CHANNELS + 2, 3);
                        self.put_byte(ds::MIDI_CHANNELS + 3, 4);
                        self.put_byte(ds::MIDI_CHANNELS + 4, 4);
                        self.put_byte(ds::MIDI_CHANNELS + 5, 4);
                        self.midi_program(1, 30);
                        self.midi_program(2, 0);
                        self.midi_program(3, 122);
                        self.midi_program(4, 95);
                    }
                    SONG_STAGE_THREE => {
                        self.put_byte(ds::MIDI_CHANNELS, 1);
                        self.put_byte(ds::MIDI_CHANNELS + 1, 2);
                        self.put_byte(ds::MIDI_CHANNELS + 2, 3);
                        self.put_byte(ds::MIDI_CHANNELS + 3, 4);
                        self.put_byte(ds::MIDI_CHANNELS + 4, 5);
                        self.put_byte(ds::MIDI_CHANNELS + 5, 2);
                        self.midi_program(1, 30);
                        self.midi_program(2, 78);
                        self.midi_program(3, 15);
                        self.midi_program(4, 39);
                        self.midi_program(5, 87);
                    }
                    SONG_INTRO => {
                        self.put_byte(ds::MIDI_CHANNELS, 1);
                        self.put_byte(ds::MIDI_CHANNELS + 1, 2);
                        self.put_byte(ds::MIDI_CHANNELS + 2, 3);
                        self.put_byte(ds::MIDI_CHANNELS + 3, 4);
                        self.put_byte(ds::MIDI_CHANNELS + 4, 5);
                        self.put_byte(ds::MIDI_CHANNELS + 5, 6);
                        self.midi_program(1, 63);
                        self.midi_program(2, 98);
                        self.midi_program(3, 44);
                        self.midi_program(4, 7);
                        self.midi_program(5, 43);
                        self.midi_program(6, 113);
                    }
                    SONG_VICTORY => {
                        self.put_byte(ds::MIDI_CHANNELS, 1);
                        self.put_byte(ds::MIDI_CHANNELS + 1, 2);
                        self.put_byte(ds::MIDI_CHANNELS + 2, 3);
                        self.put_byte(ds::MIDI_CHANNELS + 3, 4);
                        self.put_byte(ds::MIDI_CHANNELS + 4, 5);
                        self.put_byte(ds::MIDI_CHANNELS + 5, 6);
                        self.midi_program(1, 8);
                        self.midi_program(2, 98);
                        self.midi_program(3, 44);
                        self.midi_program(4, 30);
                        self.midi_program(5, 43);
                        self.midi_program(6, 25);
                    }
                    SONG_STAGE_SEVEN => {
                        self.put_byte(ds::MIDI_CHANNELS, 1);
                        self.put_byte(ds::MIDI_CHANNELS + 1, 2);
                        self.put_byte(ds::MIDI_CHANNELS + 2, 3);
                        self.put_byte(ds::MIDI_CHANNELS + 3, 4);
                        self.put_byte(ds::MIDI_CHANNELS + 4, 5);
                        self.put_byte(ds::MIDI_CHANNELS + 5, 6);
                        self.midi_program(1, 30);
                        self.midi_program(2, 97);
                        self.midi_program(3, 43);
                        self.midi_program(4, 68);
                        self.midi_program(5, 98);
                        self.midi_program(6, 51);
                    }
                    _ => {
                        self.start_sequence(self.long(ds::SONGS + 4 * index));
                        self.wait_ticks(FADE_TICKS).await;
                        return;
                    }
                }
                self.midi_program(MIDI_DRUMS, 0);
            }
            self.start_sequence(self.long(ds::SONGS + 4 * index));
        }
        self.wait_ticks(FADE_TICKS).await;
    }
}
