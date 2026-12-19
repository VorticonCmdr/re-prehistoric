//! AdLib operator patches, melodic voices, percussion and pitch updates.
use super::*;
const WHEEL_CENTER: i32 = 8192;
const WHEEL_MAX: i32 = 16383;
const PATCH_KEY_SCALE: i32 = 0;
const PATCH_MULTIPLIER: i32 = 1;
const PATCH_FEEDBACK: i32 = 2;
const PATCH_ATTACK: i32 = 3;
const PATCH_SUSTAIN: i32 = 4;
const PATCH_ENVELOPE: i32 = 5;
const PATCH_DECAY: i32 = 6;
const PATCH_RELEASE: i32 = 7;
const PATCH_ATTENUATION: i32 = 8;
const PATCH_TREMOLO: i32 = 9;
const PATCH_VIBRATO: i32 = 10;
const PATCH_KEY_RATE: i32 = 11;
const PATCH_FM: i32 = 12;
const PATCH_WAVE: i32 = 13;
const OPERATOR_COUNT: i32 = 18;
const NO_OPERATOR: i32 = 255;
const MELODIC_VOICES: i32 = 9;
const LAST_REGISTER: i32 = 245;
const OPL_TIMER_CONTROL: i32 = 4;
const TIMER_INIT: i32 = 6;
const TOM_CHANNEL: i32 = 8;
const SNARE_CHANNEL: i32 = 7;
const TOM_NOTE: i32 = 24;
const SNARE_NOTE: i32 = 31;
const WAVE_ENABLE: i32 = 32;
const OPL_WAVE: i32 = 224;
const OPL_TEST: i32 = 1;
const MAX_BEND_RANGE: i32 = 12;
const WAVE_OFFSET: i32 = 52;
const OPERATOR_BYTES: i32 = 26;
const LAST_DRUM: i32 = 10;
const KEY_ON: i32 = 32;
const KEY_OFF_MASK: i32 = 223;
const OPL_FREQ_HIGH: i32 = 176;
const OP_BASS_MOD: i32 = 12;
const OP_BASS_CARRIER: i32 = 15;
const OP_SNARE: i32 = 16;
const OP_TOM: i32 = 14;
const OP_CYMBAL: i32 = 17;
const OP_HIHAT: i32 = 13;
const PARAM_WORDS: i32 = 13;
const PARAM_STRIDE: i32 = 2;
const WAVE_MASK: i32 = 3;
const ATTENUATION_MASK: i32 = 63;
const VOLUME_ROUND: i32 = 64;
const VOLUME_SHIFT: i32 = 7;
const KEY_SCALE_SHIFT: i32 = 6;
const OPL_LEVEL: i32 = 64;
const OPL_SPLIT: i32 = 8;
const SPLIT_BIT: i32 = 64;
const OPL_FEEDBACK: i32 = 192;
const NIBBLE_MASK: i32 = 15;
const OPL_ATTACK_DECAY: i32 = 96;
const OPL_SUSTAIN_RELEASE: i32 = 128;
const TREMOLO_BIT: i32 = 128;
const VIBRATO_BIT: i32 = 64;
const ENVELOPE_BIT: i32 = 32;
const KEY_RATE_BIT: i32 = 16;
const OPL_MODULATION: i32 = 32;
const DEEP_TREMOLO: i32 = 128;
const DEEP_VIBRATO: i32 = 64;
const RHYTHM_BIT: i32 = 32;
const OPL_RHYTHM: i32 = 189;
const SNARE_INTERVAL: i32 = 7;

impl Game {
    pub(super) fn reset_opl(&self) {
        let mut index: i32;
        index = 1;
        while index <= LAST_REGISTER {
            self.write_opl(index, 0);
            index = (index + 1) as i16 as i32;
        }
        self.write_opl(OPL_TIMER_CONTROL, TIMER_INIT);
        index = 0;
        while index < MELODIC_VOICES {
            self.put_word(ds::BEND + 2 * index, WHEEL_CENTER);
            self.put_byte(ds::KEY_ON + index, 0);
            self.put_byte(ds::NOTE + index, 0);
            index = (index + 1) as i16 as i32;
        }
        index = 0;
        while index < RHYTHM_VOICES {
            self.put_byte(ds::LEVEL + index, MIDI_MAX);
            index = (index + 1) as i16 as i32;
        }
        self.set_rhythm(0);
        self.set_depth(0, 0, 0);
        self.set_bend_range(1);
        self.enable_waveforms(1);
    }

    pub(super) fn set_rhythm(&self, enabled: i32) {
        if enabled != 0 {
            self.put_byte(ds::NOTE + TOM_CHANNEL, TOM_NOTE);
            self.put_word(ds::BEND + 2 * TOM_CHANNEL, WHEEL_CENTER);
            self.update_pitch(TOM_CHANNEL);
            self.put_byte(ds::NOTE + SNARE_CHANNEL, SNARE_NOTE);
            self.put_word(ds::BEND + 2 * SNARE_CHANNEL, WHEEL_CENTER);
            self.update_pitch(SNARE_CHANNEL);
        }
        self.put_byte(ds::RHYTHM, enabled);
        self.put_word(
            ds::VOICE_COUNT,
            if enabled != 0 {
                RHYTHM_VOICES
            } else {
                MELODIC_VOICES
            },
        );
        self.put_byte(ds::DRUMS, 0);
        self.reset_instruments();
        self.update_rhythm();
    }

    pub(super) fn enable_waveforms(&self, enabled: i32) {
        let mut operator_index: i32;
        self.put_word(ds::WAVE_ENABLE, if enabled != 0 { WAVE_ENABLE } else { 0 });
        operator_index = 0;
        while operator_index < OPERATOR_COUNT {
            self.write_opl(
                (OPL_WAVE + self.signed_byte(ds::OPERATOR_OFFSET + operator_index)) as i16 as i32,
                0,
            );
            operator_index = (operator_index + 1) as i16 as i32;
        }
        self.write_opl(OPL_TEST, self.word(ds::WAVE_ENABLE) as i16 as i32);
    }

    pub(super) fn set_bend_range(&self, mut range: i32) {
        if range > MAX_BEND_RANGE {
            range = MAX_BEND_RANGE;
        }
        if range < 1 {
            range = 1;
        }
        self.put_word(ds::BEND_RANGE, range);
    }

    pub(super) fn set_depth(&self, tremolo: i32, vibrato: i32, split: i32) {
        self.put_byte(ds::DEEP_TREMOLO, tremolo);
        self.put_byte(ds::DEEP_VIBRATO, vibrato);
        self.put_byte(ds::KEY_SPLIT, split);
        self.update_rhythm();
        self.update_split();
    }

    pub(super) fn instrument(&self, channel: i32, data: i32) {
        let wave1: i32;
        let wave2: i32;
        let second: i32;
        let mut waves: i32;
        let ops: i32;
        if channel < self.word(ds::VOICE_COUNT) {
            waves = data + WAVE_OFFSET;
            wave1 = self.word({
                let old = waves;
                waves += 2;
                old
            });
            wave2 = self.word(waves);
            second = data + OPERATOR_BYTES;
            if self.signed_byte(ds::RHYTHM) != 0 {
                ops = ds::RHYTHM_OPS + 2 * channel;
            } else {
                ops = ds::MELODIC_OPS + 2 * channel;
            }
            self.apply_operator(self.byte(ops), data, wave1);
            if self.byte(ops + 1) != NO_OPERATOR {
                self.apply_operator(self.byte(ops + 1), second, wave2);
            }
        }
    }

    pub(super) fn set_volume(&self, channel: i32, mut volume: i32) {
        let ops: i32;
        if channel < self.word(ds::VOICE_COUNT) {
            if volume > MIDI_MAX {
                volume = MIDI_MAX;
            }
            self.put_byte(ds::LEVEL + channel, volume);
            if self.signed_byte(ds::RHYTHM) != 0 {
                ops = ds::RHYTHM_OPS + 2 * channel;
            } else {
                ops = ds::MELODIC_OPS + 2 * channel;
            }
            self.update_level(self.byte(ops));
            if self.byte(ops + 1) != NO_OPERATOR {
                self.update_level(self.byte(ops + 1));
            }
        }
    }

    pub(super) fn set_bend(&self, channel: i32, mut value: i32) {
        if self.signed_byte(ds::RHYTHM) == 0 && channel < MELODIC_VOICES || channel <= FIRST_DRUM {
            if value > WHEEL_MAX {
                value = WHEEL_MAX as u16 as i32;
            }
            self.put_word(ds::BEND + 2 * channel, value);
            self.update_pitch(channel);
        }
    }

    pub(super) fn note_on(&self, channel: i32, mut pitch: i32) {
        pitch = (pitch - SEMITONES) as i16 as i32;
        if pitch < 0 {
            pitch = 0;
        }
        if self.signed_byte(ds::RHYTHM) == 0 && channel < MELODIC_VOICES || channel < FIRST_DRUM {
            self.put_byte(ds::NOTE + channel, pitch);
            self.put_byte(ds::KEY_ON + channel, KEY_ON);
            self.update_pitch(channel);
        } else if self.signed_byte(ds::RHYTHM) != 0 && channel <= LAST_DRUM {
            if channel == FIRST_DRUM {
                self.put_byte(ds::NOTE + FIRST_DRUM, pitch);
                self.update_pitch(channel);
            } else if channel == TOM_CHANNEL && self.signed_byte(ds::NOTE + TOM_CHANNEL) != pitch {
                self.put_byte(ds::NOTE + TOM_CHANNEL, pitch);
                self.put_byte(ds::NOTE + SNARE_CHANNEL, pitch + SNARE_INTERVAL);
                self.update_pitch(TOM_CHANNEL);
                self.update_pitch(SNARE_CHANNEL);
            }
            self.put_byte(
                ds::DRUMS,
                self.signed_byte(ds::DRUMS)
                    | self.signed_byte(ds::DRUM_BITS + (channel - FIRST_DRUM)),
            );
            self.update_rhythm();
        }
    }

    pub(super) fn note_off(&self, channel: i32) {
        if self.signed_byte(ds::RHYTHM) == 0 && channel < MELODIC_VOICES || channel < FIRST_DRUM {
            self.put_byte(ds::KEY_ON + channel, 0);
            self.put_byte(
                ds::HIGH_FREQ + channel,
                self.signed_byte(ds::HIGH_FREQ + channel) & KEY_OFF_MASK,
            );
            self.write_opl(
                (OPL_FREQ_HIGH + channel) as i16 as i32,
                self.signed_byte(ds::HIGH_FREQ + channel) as i16 as i32,
            );
        } else if self.signed_byte(ds::RHYTHM) != 0 && channel <= LAST_DRUM {
            self.put_byte(
                ds::DRUMS,
                self.signed_byte(ds::DRUMS)
                    & (!self.signed_byte(ds::DRUM_BITS + (channel - FIRST_DRUM))),
            );
            self.update_rhythm();
        }
    }

    pub(super) fn reset_instruments(&self) {
        let mut op: i32;
        op = 0;
        while op < OPERATOR_COUNT {
            if self.signed_byte(ds::IS_CARRIER + op) != 0 {
                self.load_patch(op as u16 as i32, ds::DEFAULT_CARRIER, 0);
            } else {
                self.load_patch(op as u16 as i32, ds::DEFAULT_MOD, 0);
            }
            op = (op + 1) as i16 as i32;
        }
        if self.signed_byte(ds::RHYTHM) != 0 {
            self.load_patch(OP_BASS_MOD, ds::BASS_MOD, 0);
            self.load_patch(OP_BASS_CARRIER, ds::BASS_CARRIER, 0);
            self.load_patch(OP_SNARE, ds::SNARE, 0);
            self.load_patch(OP_TOM, ds::TOM, 0);
            self.load_patch(OP_CYMBAL, ds::CYMBAL, 0);
            self.load_patch(OP_HIHAT, ds::HI_HAT, 0);
        }
    }

    // The caller passes word-sized parameters. Copy each low byte into the
    // compact patch and mask the waveform to the two OPL selector bits.
    pub(super) fn apply_operator(&self, op: i32, mut instrument: i32, mut wave: i32) {
        let mut param_index: i32;
        let mut patch_byte: i32;
        param_index = 0;
        patch_byte = ds::PATCHES + 14 * op;
        while param_index < PARAM_WORDS {
            self.put_byte(patch_byte, self.byte(instrument));
            instrument = instrument + PARAM_STRIDE;
            patch_byte += 1;
            param_index = (param_index + 1) as i16 as i32;
        }
        self.put_byte(patch_byte, {
            wave = (wave & WAVE_MASK) as u16 as i32;
            wave
        });
        self.refresh_operator(op);
    }

    pub(super) fn load_patch(&self, op: i32, mut data: i32, wave: i32) {
        let mut param_index: i32;
        let parameters = SCRATCH_PARAMETERS;
        param_index = 0;
        while param_index < PARAM_WORDS {
            self.put_word(parameters + 2 * param_index, self.byte(data));
            data += 1;
            param_index = (param_index + 1) as i16 as i32;
        }
        self.apply_operator(op, parameters, wave);
    }

    pub(super) fn refresh_operator(&self, op: i32) {
        self.update_rhythm();
        self.update_split();
        self.update_level(op);
        self.feedback(op);
        self.attack_decay(op);
        self.sustain_release(op);
        self.modulation(op);
        self.waveform(op);
    }

    pub(super) fn update_level(&self, op: i32) {
        let mut volume: i32;
        let channel: i32;
        let percussion: i32;
        if self.signed_byte(ds::RHYTHM) != 0 {
            channel = self.signed_byte(ds::DRUM_CHANNEL + op) as u16 as i32;
        } else {
            channel = self.signed_byte(ds::MELODIC_CHANNEL + op) as u16 as i32;
        }
        volume = ATTENUATION_MASK;
        volume = (volume
            - (self.signed_byte(ds::PATCHES + 14 * op + PATCH_ATTENUATION) & ATTENUATION_MASK))
            as u16 as i32;
        percussion = i32::from(self.signed_byte(ds::RHYTHM) != 0 && channel > FIRST_DRUM);
        if self.signed_byte(ds::IS_CARRIER + op) != 0
            || self.signed_byte(ds::PATCHES + 14 * op + PATCH_FM) == 0
            || percussion != 0
        {
            volume = (((volume * self.signed_byte(ds::LEVEL + channel)) + VOLUME_ROUND)
                >> VOLUME_SHIFT) as u16 as i32;
        }
        volume = (ATTENUATION_MASK - volume) as u16 as i32;
        volume = (volume
            | (self.signed_byte(ds::PATCHES + 14 * op + PATCH_KEY_SCALE) << KEY_SCALE_SHIFT))
            as u16 as i32;
        self.write_opl(
            (self.signed_byte(ds::OPERATOR_OFFSET + op) + OPL_LEVEL) as i16 as i32,
            volume as i16 as i32,
        );
    }

    pub(super) fn update_split(&self) {
        self.write_opl(
            OPL_SPLIT,
            (if self.signed_byte(ds::KEY_SPLIT) != 0 {
                SPLIT_BIT
            } else {
                0
            }) as i16 as i32,
        );
    }

    pub(super) fn feedback(&self, op: i32) {
        let mut value: i32;
        if self.signed_byte(ds::IS_CARRIER + op) == 0 {
            value = (self.signed_byte(ds::PATCHES + 14 * op + PATCH_FEEDBACK) << 1) as i16 as i32;
            value = (value
                | (if self.signed_byte(ds::PATCHES + 14 * op + PATCH_FM) != 0 {
                    0
                } else {
                    1
                })) as i16 as i32;
            self.write_opl(
                (self.signed_byte(ds::MELODIC_CHANNEL + op) + OPL_FEEDBACK) as i16 as i32,
                value,
            );
        }
    }

    pub(super) fn attack_decay(&self, op: i32) {
        let mut value: i32;
        value = self.signed_byte(ds::PATCHES + 14 * op + PATCH_ATTACK) as i16 as i32;
        value = (value << 4) as i16 as i32;
        value = (value | (self.signed_byte(ds::PATCHES + 14 * op + PATCH_DECAY) & NIBBLE_MASK))
            as i16 as i32;
        self.write_opl(
            (self.signed_byte(ds::OPERATOR_OFFSET + op) + OPL_ATTACK_DECAY) as i16 as i32,
            value,
        );
    }

    pub(super) fn sustain_release(&self, op: i32) {
        let mut value: i32;
        value = self.signed_byte(ds::PATCHES + 14 * op + PATCH_SUSTAIN) as i16 as i32;
        value = (value << 4) as i16 as i32;
        value = (value | (self.signed_byte(ds::PATCHES + 14 * op + PATCH_RELEASE) & NIBBLE_MASK))
            as i16 as i32;
        self.write_opl(
            (self.signed_byte(ds::OPERATOR_OFFSET + op) + OPL_SUSTAIN_RELEASE) as i16 as i32,
            value,
        );
    }

    pub(super) fn modulation(&self, op: i32) {
        let mut value: i32;
        value = (if self.signed_byte(ds::PATCHES + 14 * op + PATCH_TREMOLO) != 0 {
            TREMOLO_BIT
        } else {
            0
        }) as i16 as i32;
        value = (value
            + (if self.signed_byte(ds::PATCHES + 14 * op + PATCH_VIBRATO) != 0 {
                VIBRATO_BIT
            } else {
                0
            })) as i16 as i32;
        value = (value
            + (if self.signed_byte(ds::PATCHES + 14 * op + PATCH_ENVELOPE) != 0 {
                ENVELOPE_BIT
            } else {
                0
            })) as i16 as i32;
        value = (value
            + (if self.signed_byte(ds::PATCHES + 14 * op + PATCH_KEY_RATE) != 0 {
                KEY_RATE_BIT
            } else {
                0
            })) as i16 as i32;
        value = (value + (self.signed_byte(ds::PATCHES + 14 * op + PATCH_MULTIPLIER) & NIBBLE_MASK))
            as i16 as i32;
        self.write_opl(
            (self.signed_byte(ds::OPERATOR_OFFSET + op) + OPL_MODULATION) as i16 as i32,
            value,
        );
    }

    pub(super) fn update_rhythm(&self) {
        let mut value: i32;
        value = (if self.signed_byte(ds::DEEP_TREMOLO) != 0 {
            DEEP_TREMOLO
        } else {
            0
        }) as i16 as i32;
        value = (value
            | (if self.signed_byte(ds::DEEP_VIBRATO) != 0 {
                DEEP_VIBRATO
            } else {
                0
            })) as i16 as i32;
        value = (value
            | (if self.signed_byte(ds::RHYTHM) != 0 {
                RHYTHM_BIT
            } else {
                0
            })) as i16 as i32;
        value = (value | self.signed_byte(ds::DRUMS)) as i16 as i32;
        self.write_opl(OPL_RHYTHM, value);
    }

    pub(super) fn waveform(&self, op: i32) {
        let mut value: i32;
        if self.word(ds::WAVE_ENABLE) != 0 {
            value = self.signed_byte(ds::PATCHES + 14 * op + PATCH_WAVE) as i16 as i32;
            value = (value & WAVE_MASK) as i16 as i32;
        } else {
            value = 0;
        }
        self.write_opl(
            (self.signed_byte(ds::OPERATOR_OFFSET + op) + OPL_WAVE) as i16 as i32,
            value,
        );
    }

    pub(super) fn update_pitch(&self, channel: i32) {
        self.put_byte(
            ds::HIGH_FREQ + channel,
            self.write_pitch(
                channel,
                self.signed_byte(ds::NOTE + channel) as i16 as i32,
                self.word(ds::BEND + 2 * channel),
                self.signed_byte(ds::KEY_ON + channel) as i16 as i32,
            ),
        );
    }
}
