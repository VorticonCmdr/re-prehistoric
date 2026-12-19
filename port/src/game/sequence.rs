//! MDI playback. Track cursors share the game data buffer with the per-track event delays.
use super::*;
const MIDI_ON: i32 = 144;
const MIDI_SYSEX: i32 = 240;
const MIDI_ESCAPE: i32 = 247;
const MIDI_META: i32 = 255;
const META_END: i32 = 47;
const META_TEMPO: i32 = 81;
const META_VENDOR: i32 = 127;
const ADLIB_ID: i32 = 63;
const CHUNK_LENGTH: i32 = 4;
const CHUNK_HEADER: i32 = 8;
const TRACK_COUNT_FIELD: i32 = 10;
const DIVISION_FIELD: i32 = 12;
const DELTA_MORE: i32 = 128;
const DELTA_MASK: i32 = 127;
const DELTA_BITS: i32 = 7;
const DEFAULT_DIVISION: i32 = 480;
const US_PER_MS: i32 = 1000;
const PIT_PER_MS: i32 = 1194;
const CHANNEL_MASK: i32 = 15;
const LAST_MELODY: i32 = 5;
const EVENT_MASK: i32 = 240;
const EVENT_SHIFT: i32 = 4;
const EVENT_INDEX_MASK: i32 = 7;
const MIDI_DATA_BITS: i32 = 7;
const INSTRUMENT_WORDS: i32 = 28;
const ADLIB_PATCH: i32 = 1;
const ADLIB_RHYTHM: i32 = 2;
const ADLIB_BEND_RANGE: i32 = 3;
const TEMPO_BYTES: i32 = 3;
const TEMPO_PREFIX_BYTES: i32 = 2;
const ADLIB_HEADER_BYTES: i32 = 5;
const STATUS_BIT: i32 = 128;
const EVENT_OFF: i32 = 0;
const EVENT_ON: i32 = 1;
const EVENT_POLY_PRESSURE: i32 = 2;
const EVENT_PRESSURE: i32 = 5;
const EVENT_BEND: i32 = 6;

impl Game {
    pub(super) fn init_sequence(&self) {
        if self.byte(ds::TIMER_ACTIVE) == 0 {
            self.put_byte(ds::TIMER_ACTIVE, 1);
            self.put_byte(ds::PLAYING, 0);
        }
    }

    pub(super) fn start_sequence(&self, song: i32) -> i32 {
        if self.byte(ds::TIMER_ACTIVE) == 0 {
            return 0;
        }
        self.put_byte(ds::PLAYING, 0);
        self.put_long(ds::SONG_BASE, song);
        self.put_byte(ds::RESTART_SONG, 0);
        self.parse_song(song);
        self.run_sequence();
        return 1;
    }

    fn big_word(&self, stream: i32) -> i32 {
        (self.byte(stream) << 8) | self.byte(stream + 1)
    }

    fn big_long(&self, stream: i32) -> i32 {
        (self.big_word(stream) << 16) | self.big_word(stream + 2)
    }

    fn find_tracks(&self, count: i32, mut stream: i32) {
        for track in 0..count {
            let length = self.big_long(stream + CHUNK_LENGTH);
            self.put_long(ds::TRACKS + 4 * track, stream + CHUNK_HEADER);
            stream += (length as u16 as i32) + CHUNK_HEADER;
        }
    }

    // MDI delta times are big-endian groups of seven bits. The high bit
    // means another byte follows. Each track keeps an independent cursor.

    // MIDI quantities are big-endian groups of seven bits. The top bit requests
    // another group. Advance only the selected track.
    pub(super) fn read_delta(&self) -> i32 {
        let cursor = self.long(ds::CURRENT_TRACK);
        let mut stream = self.long(cursor);
        let mut value = 0;
        loop {
            let next = self.byte(stream);
            stream += 1;
            value = (value << DELTA_BITS) | (next & DELTA_MASK);
            if next & DELTA_MORE == 0 {
                break;
            }
        }
        self.put_long(cursor, stream);
        value
    }

    pub(super) fn parse_song(&self, mut song: i32) {
        let mut track_index: i32;
        let length: i32;
        length = self.big_long(song + CHUNK_LENGTH);
        self.put_word(ds::TRACK_COUNT, self.big_word(song + TRACK_COUNT_FIELD));
        self.put_word(ds::DIVISION, self.big_word(song + DIVISION_FIELD));
        song = song + ((length as u16 as i32) + CHUNK_HEADER);
        self.find_tracks(self.int(ds::TRACK_COUNT), song);
        track_index = 0;
        while track_index < self.int(ds::TRACK_COUNT) {
            self.put_long(ds::CURRENT_TRACK, ds::TRACKS + 4 * track_index);
            self.put_long(ds::DELAYS + 4 * track_index, self.read_delta());
            self.put_byte(
                ds::STATUS_BYTES + track_index,
                self.byte(self.long(self.long(ds::CURRENT_TRACK))),
            );
            track_index = (track_index + 1) as i16 as i32;
        }
    }

    pub(super) fn run_sequence(&self) {
        self.put_long(ds::SEQUENCE_TIME, 0);
        self.put_word(ds::TRACK, 0);
        self.put_long(ds::CURRENT_TRACK, ds::TRACKS);
        self.put_long(ds::CURRENT_STATUS, ds::STATUS_BYTES);
        self.put_byte(ds::SEQUENCE_FINISHED, 0);
        self.put_byte(ds::PLAYING, 1);
        self.set_tempo(DEFAULT_DIVISION, 500000);
        self.set_countdown(1);
    }

    pub(super) fn stop_sequence(&self) {
        self.put_byte(ds::PLAYING, 0);
        self.reset_tempo();
    }

    pub(super) fn reset_tempo(&self) {
        self.set_pit_divisor(0);
    }

    // Convert microseconds per quarter note to timer clocks per tick. The
    // original drops fractional milliseconds before multiplying by 1194.
    pub(super) fn set_tempo(&self, ticks: i32, mut microseconds: i32) {
        let divisor: i32;
        if ticks == 0 {
            divisor = 0;
        } else {
            microseconds = microseconds / US_PER_MS;
            divisor = (microseconds * PIT_PER_MS) / ticks;
        }
        self.set_pit_divisor(divisor as u16 as i32);
    }

    // Advance the track just played, then select the earliest pending event.
    fn advance_track(&self) -> i32 {
        let mut track_index: i32;
        let mut next: i32;
        let mut delta: i32;
        if self.byte(self.long(ds::CURRENT_STATUS)) != META_END {
            delta = self.read_delta();
            self.put_long(
                ds::DELAYS + 4 * self.int(ds::TRACK),
                self.long(ds::DELAYS + 4 * self.int(ds::TRACK)) + delta,
            );
        } else {
            self.put_long(ds::DELAYS + 4 * self.int(ds::TRACK), 2147483647);
        }
        next = 0;
        track_index = 1;
        while track_index < self.int(ds::TRACK_COUNT) {
            if self.long(ds::DELAYS + 4 * track_index) < self.long(ds::DELAYS + 4 * next)
                && self.byte(ds::STATUS_BYTES + track_index) != META_END
            {
                next = track_index as i16 as i32;
            }
            track_index = (track_index + 1) as i16 as i32;
        }
        if self.byte(ds::STATUS_BYTES + next) == META_END {
            self.put_byte(ds::SEQUENCE_FINISHED, 1);
            self.put_byte(ds::RESTART_SONG, 1);
            return 0;
        }
        delta = self.long(ds::DELAYS + 4 * next) - self.long(ds::SEQUENCE_TIME);
        self.put_long(ds::SEQUENCE_TIME, self.long(ds::DELAYS + 4 * next));
        self.put_long(ds::CURRENT_TRACK, ds::TRACKS + 4 * next);
        self.put_long(ds::CURRENT_STATUS, ds::STATUS_BYTES + next);
        self.put_word(ds::TRACK, next);
        return delta as u16 as i32;
    }

    pub(super) fn play_note(&self, channel: i32, pitch: i32, mut volume: i32) {
        if self.int(ds::AUDIBLE) == 0 {
            self.put_word(ds::VOLUMES + 2 * channel, volume);
        } else {
            if (self.byte(ds::SOUND_MODE) != i32::from(b'A') || channel != EFFECT_CHANNEL)
                && volume > self.int(ds::MASTER_VOLUME)
            {
                volume = self.int(ds::MASTER_VOLUME);
            }
            if volume == 0 {
                self.note_off(channel as u16 as i32);
                self.put_word(ds::VOLUMES + 2 * channel, volume);
            } else {
                if self.word(ds::VOLUMES + 2 * channel) != volume {
                    self.set_volume(channel as u16 as i32, volume as u16 as i32);
                    self.put_word(ds::VOLUMES + 2 * channel, volume);
                }
                self.note_on(channel as u16 as i32, pitch);
            }
        }
    }

    fn midi_off(&self, mut channel: i32) {
        channel = (channel & CHANNEL_MASK) as u16 as i32;
        self.send_midi(
            (MIDI_ON + self.byte(ds::MIDI_CHANNELS + channel)) as u16 as i32,
            self.word(ds::MIDI_PORT),
        );
        self.send_midi(
            self.byte(ds::MIDI_NOTES + channel),
            self.word(ds::MIDI_PORT),
        );
        self.send_midi(0, self.word(ds::MIDI_PORT));
        self.put_byte(ds::MIDI_NOTES + channel, NOTE_IDLE);
    }

    fn midi_on(&self, mut channel: i32, mut pitch: i32, mut volume: i32) {
        channel = (channel & CHANNEL_MASK) as u16 as i32;
        if self.byte(ds::MIDI_NOTES + channel) < NOTE_IDLE {
            self.midi_off(channel);
        }
        if self.byte(ds::MIDI_READY) != 0 && channel > LAST_MELODY {
            pitch = (self.byte(ds::DRUM_NOTES + (channel - FIRST_DRUM))) as u16 as i32;
        }
        self.put_byte(ds::MIDI_NOTES + channel, pitch);
        if volume > self.int(ds::MASTER_VOLUME) {
            volume = self.int(ds::MASTER_VOLUME) as u16 as i32;
        }
        if volume == 0 {
            self.midi_off(channel);
        } else {
            self.send_midi(
                (MIDI_ON + self.byte(ds::MIDI_CHANNELS + channel)) as u16 as i32,
                self.word(ds::MIDI_PORT),
            );
            self.send_midi(pitch, self.word(ds::MIDI_PORT));
            self.send_midi((volume & MIDI_MAX) as u16 as i32, self.word(ds::MIDI_PORT));
        }
    }

    fn channel_event(&self, status: i32) {
        let mut channel: i32;
        let pitch: i32;
        let mut event: i32;
        if {
            event = (status & EVENT_MASK) as u16 as i32;
            event
        } == MIDI_PROGRAM
        {
            pitch = (self.byte(self.long(self.long(ds::CURRENT_TRACK)))) as i16 as i32;
            self.put_long(
                self.long(ds::CURRENT_TRACK),
                self.long(self.long(ds::CURRENT_TRACK)) + 1,
            );
            if self.byte(ds::SOUND_MODE) == i32::from(b'R') {
                self.send_midi(status, self.word(ds::MIDI_PORT));
                self.send_midi(pitch as u16 as i32, self.word(ds::MIDI_PORT));
            }
        } else {
            event = ((status >> EVENT_SHIFT) & EVENT_INDEX_MASK) as u16 as i32;
            channel = status as i16 as i32;
            channel = (channel & CHANNEL_MASK) as i16 as i32;
            if self.byte(ds::SOUND_MODE) == i32::from(b'A') && channel == EFFECT_CHANNEL {
                channel = RHYTHM_VOICES;
            }
            if channel < RHYTHM_VOICES {
                match event {
                    EVENT_OFF => {
                        if self.byte(ds::SOUND_MODE) == i32::from(b'A')
                            || self.byte(ds::SOUND_MODE) == i32::from(b'S')
                        {
                            self.note_off(channel as u16 as i32);
                        }
                        if channel == 0 && self.byte(ds::SOUND_MODE) == i32::from(b'I') {
                            self.stop_speaker(channel as u16 as i32);
                        }
                        if self.byte(ds::SOUND_MODE) == i32::from(b'R') {
                            self.midi_off(channel as u16 as i32);
                        }
                    }
                    EVENT_ON => {
                        pitch = (self.byte(self.long(self.long(ds::CURRENT_TRACK)))) as i16 as i32;
                        if self.byte(ds::SOUND_MODE) == i32::from(b'A')
                            || self.byte(ds::SOUND_MODE) == i32::from(b'S')
                        {
                            self.play_note(
                                channel,
                                pitch,
                                self.byte(self.long(self.long(ds::CURRENT_TRACK)) + 1),
                            );
                        }
                        if channel == 0 && self.byte(ds::SOUND_MODE) == i32::from(b'I') {
                            self.play_speaker_note(channel as u16 as i32, pitch as u16 as i32);
                        }
                        if self.byte(ds::SOUND_MODE) == i32::from(b'R') {
                            self.midi_on(
                                channel as u16 as i32,
                                pitch as u16 as i32,
                                self.byte(self.long(self.long(ds::CURRENT_TRACK)) + 1),
                            );
                        }
                    }
                    EVENT_POLY_PRESSURE => {
                        if self.byte(ds::SOUND_MODE) != i32::from(b'R')
                            && self.byte(ds::SOUND_MODE) != i32::from(b'I')
                            && self.int(ds::AUDIBLE) != 0
                        {
                            self.set_volume(
                                channel as u16 as i32,
                                self.byte(self.long(self.long(ds::CURRENT_TRACK)) + 1),
                            );
                        }
                        self.put_word(
                            ds::VOLUMES + 2 * channel,
                            self.byte(self.long(self.long(ds::CURRENT_TRACK)) + 1),
                        );
                    }
                    EVENT_PRESSURE => {
                        if self.int(ds::AUDIBLE) != 0
                            && self.byte(ds::SOUND_MODE) != i32::from(b'R')
                            && self.byte(ds::SOUND_MODE) != i32::from(b'I')
                        {
                            self.set_volume(
                                channel as u16 as i32,
                                self.byte(self.long(self.long(ds::CURRENT_TRACK))),
                            );
                        }
                        self.put_word(
                            ds::VOLUMES + 2 * channel,
                            self.byte(self.long(self.long(ds::CURRENT_TRACK))),
                        );
                    }
                    EVENT_BEND => {
                        if self.byte(ds::SOUND_MODE) != i32::from(b'R')
                            && self.byte(ds::SOUND_MODE) != i32::from(b'I')
                        {
                            self.set_bend(
                                channel as u16 as i32,
                                ((self.byte(self.long(self.long(ds::CURRENT_TRACK)) + 1)
                                    << MIDI_DATA_BITS)
                                    | self.byte(self.long(self.long(ds::CURRENT_TRACK))))
                                    as u16 as i32,
                            );
                        }
                    }
                    _ => {}
                }
            }
            self.put_long(
                self.long(ds::CURRENT_TRACK),
                self.long(self.long(ds::CURRENT_TRACK)) + self.word(ds::EVENT_BYTES + 2 * event),
            );
        }
    }

    fn adlib_event(&self, kind: i32, data: i32) {
        let mut param_index: i32;
        let params = SCRATCH_PARAMS;
        if self.byte(ds::SOUND_MODE) != i32::from(b'R')
            && self.byte(ds::SOUND_MODE) != i32::from(b'I')
        {
            if kind == ADLIB_PATCH {
                if self.byte(ds::SOUND_MODE) != i32::from(b'A') || self.byte(data) != EFFECT_CHANNEL
                {
                    param_index = 0;
                    while param_index < INSTRUMENT_WORDS {
                        self.put_word(
                            params + 2 * param_index,
                            self.byte(data + (param_index + 1)),
                        );
                        param_index = (param_index + 1) as i16 as i32;
                    }
                    self.instrument(self.byte(data), params);
                }
            } else if !(kind == ADLIB_RHYTHM) {
                if kind == ADLIB_BEND_RANGE {
                    self.set_bend_range(self.byte(data));
                }
            }
        }
    }

    fn meta_event(&self) {
        let data: i32;
        let mut value: i32;
        if self.byte(self.long(self.long(ds::CURRENT_TRACK))) == META_END {
            self.put_byte(self.long(ds::CURRENT_STATUS), META_END);
            self.put_long(
                self.long(ds::CURRENT_TRACK),
                self.long(self.long(ds::CURRENT_TRACK)) - 1,
            );
        } else if self.byte(self.long(self.long(ds::CURRENT_TRACK))) == META_TEMPO {
            self.put_long(
                self.long(ds::CURRENT_TRACK),
                self.long(self.long(ds::CURRENT_TRACK)) + TEMPO_PREFIX_BYTES,
            );
            value = self.byte(self.long(self.long(ds::CURRENT_TRACK)));
            value = (value << 8) + self.byte(self.long(self.long(ds::CURRENT_TRACK)) + 1);
            value = (value << 8) + self.byte(self.long(self.long(ds::CURRENT_TRACK)) + 2);
            self.put_long(
                self.long(ds::CURRENT_TRACK),
                self.long(self.long(ds::CURRENT_TRACK)) + TEMPO_BYTES,
            );
            self.set_tempo(self.int(ds::DIVISION) as u16 as i32, value);
        } else if self.byte(self.long(self.long(ds::CURRENT_TRACK))) == META_VENDOR {
            self.put_long(
                self.long(ds::CURRENT_TRACK),
                self.long(self.long(ds::CURRENT_TRACK)) + 1,
            );
            value = self.read_delta();
            data = self.long(self.long(ds::CURRENT_TRACK));
            if self.byte(data) == 0 && self.byte(data + 1) == 0 && self.byte(data + 2) == ADLIB_ID {
                self.adlib_event(
                    ((self.byte(data + 3) << 8) | self.byte(data + 4)) as u16 as i32,
                    data + ADLIB_HEADER_BYTES,
                );
            }
            self.put_long(
                self.long(ds::CURRENT_TRACK),
                self.long(self.long(ds::CURRENT_TRACK)) + (value as u16 as i32),
            );
        } else {
            self.put_long(
                self.long(ds::CURRENT_TRACK),
                self.long(self.long(ds::CURRENT_TRACK)) + 1,
            );
            self.put_long(
                self.long(ds::CURRENT_TRACK),
                self.long(self.long(ds::CURRENT_TRACK)) + (self.read_delta() as u16 as i32),
            );
        }
    }

    fn skip_system(&self, _status: i32) {
        let count: i32;
        count = self.read_delta();
        self.put_long(
            self.long(ds::CURRENT_TRACK),
            self.long(self.long(ds::CURRENT_TRACK)) + (count as u16 as i32),
        );
    }

    // A data byte reuses the running status for this track. Dispatch
    // simultaneous events in one interrupt and return the delay until the next
    // event. At the end, reparse the song to loop.
    pub(crate) fn music_tick(&self) -> i32 {
        let mut next: i32;
        if self.byte(ds::PLAYING) == 0 {
            return 1;
        }
        loop {
            self.put_byte(ds::RESTART_SONG, 0);
            loop {
                if (self.byte(self.long(self.long(ds::CURRENT_TRACK))) & STATUS_BIT) != 0 {
                    self.put_byte(
                        self.long(ds::CURRENT_STATUS),
                        self.byte(self.long(self.long(ds::CURRENT_TRACK))),
                    );
                    self.put_long(
                        self.long(ds::CURRENT_TRACK),
                        self.long(self.long(ds::CURRENT_TRACK)) + 1,
                    );
                }
                if self.byte(self.long(ds::CURRENT_STATUS)) == MIDI_ESCAPE
                    || self.byte(self.long(ds::CURRENT_STATUS)) == MIDI_SYSEX
                {
                    self.skip_system(self.byte(self.long(ds::CURRENT_STATUS)));
                } else if self.byte(self.long(ds::CURRENT_STATUS)) == MIDI_META {
                    self.meta_event();
                } else {
                    self.channel_event(self.byte(self.long(ds::CURRENT_STATUS)));
                }
                next = self.advance_track() as u16 as i32;
                if !(next == 0 && self.byte(ds::SEQUENCE_FINISHED) == 0) {
                    break;
                }
            }
            if self.byte(ds::RESTART_SONG) != 0 {
                self.put_long(ds::CURRENT_TRACK, ds::TRACKS);
                self.put_long(ds::CURRENT_STATUS, ds::STATUS_BYTES);
                self.put_byte(ds::SEQUENCE_FINISHED, 0);
                self.put_byte(ds::PLAYING, 1);
                self.put_long(ds::SEQUENCE_TIME, 0);
                self.put_word(ds::TRACK, 0);
                self.parse_song(self.long(ds::SONG_BASE));
            }
            if !(self.byte(ds::RESTART_SONG) != 0) {
                break;
            }
        }
        if next == 0 {
            return 1;
        }
        return next;
    }
}
