//! The sequencer advances on PIT interrupts, independently of display refreshes.
use super::{game::Game, Campaign};
use bevy_ecs::prelude::*;
use nuked_opl3::Opl3Chip;

const RATE: u32 = 44100;
const PIT: u64 = 1193182;
const FINE_FREQUENCIES: i32 = 0x82c6;
const NOTE_OCTAVES: i32 = 0x8446;
const NOTE_SEMITONES: i32 = 0x84a6;
const BEND_RANGE: i32 = 0x89e6;

pub(crate) enum Command {
    Register(u16, u8),
    Divisor(u16),
    Countdown(u16),
    Tone(u16),
    Voice(Vec<f32>),
}
impl Game {
    pub(crate) fn write_opl(&self, reg: i32, data: i32) {
        self.commands
            .borrow_mut()
            .push(Command::Register(reg as u16, data as u8));
    }
    pub(crate) fn set_pit_divisor(&self, div: i32) {
        self.commands
            .borrow_mut()
            .push(Command::Divisor(div as u16));
    }
    pub(crate) fn set_countdown(&self, ticks: i32) {
        self.commands
            .borrow_mut()
            .push(Command::Countdown(ticks as u16));
    }
    pub(crate) fn sound(&self, hz: i32) {
        self.commands.borrow_mut().push(Command::Tone(hz as u16));
    }

    // pitch.asm uses the sign bit of the frequency table as an octave carry.
    pub(crate) fn write_pitch(&self, channel: i32, note: i32, wheel: i32, key: i32) -> i32 {
        let bend = ((wheel - 8192) >> 5) * self.byte(BEND_RANGE);
        let pitch = ((note * 256 + bend + 8) >> 4).clamp(0, 1535);
        let index = self.byte(NOTE_SEMITONES + pitch / 16) * 16 + pitch % 16;
        let offset = FINE_FREQUENCIES + index * 2;
        let mut freq =
            i16::from_le_bytes([self.byte(offset) as u8, self.byte(offset + 1) as u8]) as i32;
        let mut block = self.byte(NOTE_OCTAVES + pitch / 16) - 1 + i32::from(freq < 0);
        if block < 0 {
            block += 1;
            freq >>= 1;
        }
        let high = (freq >> 8 & 3) + (block << 2) + key;
        self.write_opl(0xa0 + channel, freq & 255);
        self.write_opl(0xb0 + channel, high);
        high
    }
    pub(crate) fn sample(&self, name: i32) {
        let archive = self.archive.borrow();
        let data = &archive[&self.filename(name)];
        let offset = u16::from_le_bytes([data[20], data[21]]) as usize;
        let header = &data[offset..];
        assert_eq!((header[0], header[5]), (1, 0));
        let size = u32::from_le_bytes([header[1], header[2], header[3], 0]) as usize;
        let pcm = &header[6..4 + size];
        let clocks = (256 - header[4] as usize) * RATE as usize;
        let voice = (0..pcm.len() * clocks / 1000000)
            .map(|i| (pcm[i * 1000000 / clocks] as f32 - 128.) / 128.)
            .collect();
        self.commands.borrow_mut().push(Command::Voice(voice));
    }
}
#[derive(Resource)]
pub struct Mixer {
    chip: Opl3Chip,
    period: u64,
    elapsed: u64,
    bios_fraction: u16,
    pub bios_ticks: u16,
    ticks: u16,
    frequency: u16,
    phase: u32,
    voice: Vec<f32>,
    cursor: usize,
    pub samples: Vec<f32>,
}
impl Default for Mixer {
    fn default() -> Self {
        Self {
            chip: Opl3Chip::new(RATE),
            period: 65536 * RATE as u64,
            elapsed: 0,
            bios_fraction: 0,
            bios_ticks: 0,
            ticks: 0,
            frequency: 0,
            phase: 0,
            voice: vec![],
            cursor: 0,
            samples: vec![0.; (RATE / 70) as usize],
        }
    }
}

impl Mixer {
    fn flush(&mut self, game: &Game) {
        for event in game.commands.borrow_mut().drain(..) {
            match event {
                Command::Voice(samples) => {
                    self.cursor = 0;
                    self.voice = samples;
                }
                Command::Register(reg, data) => self.chip.write_register_buffered(reg, data),
                Command::Tone(hz) => self.frequency = hz,
                Command::Countdown(ticks) => self.ticks = ticks,
                Command::Divisor(div) => {
                    self.period = if div == 0 { 65536 } else { div as u64 } * RATE as u64;
                    self.elapsed = 0;
                }
            }
        }
    }
}

pub(super) fn mix(session: NonSend<Campaign>, mut m: ResMut<Mixer>) {
    let game = &session.game;
    m.flush(game);
    m.bios_ticks = 0;
    for i in 0..m.samples.len() {
        m.elapsed += PIT;
        while m.elapsed >= m.period {
            m.elapsed -= m.period;
            // asm/timer.asm chains to the BIOS on carry. A zero PIT
            // divisor denotes 65536 clocks and always chains.
            let divisor = (m.period / RATE as u64) as u16;
            let (fraction, carry) = m.bios_fraction.overflowing_add(divisor);
            m.bios_fraction = fraction;
            if carry || divisor == 0 {
                m.bios_ticks += 1;
            }
            m.ticks = m.ticks.wrapping_sub(1);
            if m.ticks == 0 {
                m.ticks = game.music_tick() as u16;
                m.flush(game);
            }
        }
        let mut pair = [0; 2];
        m.chip.generate_resampled(&mut pair).unwrap();
        let mut value = pair[0] as f32 / 32768.;
        if m.frequency != 0 {
            m.phase = (m.phase + m.frequency as u32) % RATE;
            value += if m.phase < RATE / 2 { 0.12 } else { -0.12 };
        }
        if m.cursor < m.voice.len() {
            value += m.voice[m.cursor];
            m.cursor += 1;
        }
        m.samples[i] = value.clamp(-1., 1.);
    }
}
