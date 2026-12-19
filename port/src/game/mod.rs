//! State shared by the campaign, display and sound systems. All data references
//! are byte offsets, including song cursors and mutable room records. Keeping
//! the original aliases matters, e.g. the high word of the extra-life score.
mod adlib;
mod archive;
mod campaign;
mod constants;
mod data;
mod explorer;
mod hud;
mod layout;
mod level1;
mod level2;
mod level3;
mod level4;
mod level5;
mod level6;
mod level7;
mod music;
mod objects;
mod palette;
mod platform;
mod sequence;
mod speaker;
mod sprites;
mod terrain;
mod update;

use crate::{audio::Command, video::Video};
use constants::*;
use layout::*;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    future::poll_fn,
    task::Poll,
};

// The first 64 KiB is the original DGROUP. Collision offsets wrap at
// 16 bits. Other storage follows it without emulating segment registers.
const TERRAIN_BITS: i32 = 65536;
const TEXT_CELLS_ADDR: i32 = TERRAIN_BITS + 65536;
const DESCRIPTORS: i32 = TEXT_CELLS_ADDR + 4000;
const SHAPE_BYTES: i32 = 20;
const SCRATCH_NUMBER: i32 = DESCRIPTORS + SHAPE_BYTES * 512;
const SCRATCH_DIGITS: i32 = SCRATCH_NUMBER + 20;
const SCRATCH_PARAMS: i32 = SCRATCH_DIGITS + 20;
const SCRATCH_PARAMETERS: i32 = SCRATCH_PARAMS + 28 * 2;
const ARCHIVE_START: i32 = SCRATCH_PARAMETERS + 14 * 2;
// Video addresses are in units of eight pixels within the separate Video pages.
const PLANAR_MEMORY: i32 = 0;

#[derive(Default)]
pub(crate) struct Game {
    pub ram: RefCell<Vec<u8>>,
    pub archive: RefCell<HashMap<String, Box<[u8]>>>,
    songs: RefCell<HashMap<String, i32>>,
    pub video: RefCell<Video>,
    pub commands: RefCell<Vec<Command>>,
    pub input: Cell<i32>,
    pub phase: Cell<i32>,
    pub elapsed: Cell<i32>,
    mouse_x: Cell<i32>,
    mouse_y: Cell<i32>,
    retraces: Cell<i32>,
    video_mode: Cell<i32>,
    start_address: Cell<i32>,
    seed: Cell<u32>,
}

impl Game {
    pub fn new() -> Self {
        Self {
            ram: RefCell::new(vec![0; ARCHIVE_START as usize]),
            seed: Cell::new(1),
            video_mode: Cell::new(0x0d),
            ..Self::default()
        }
    }

    pub async fn boot(&self, mode: i32) {
        self.initialize(mode);
        self.run_game().await;
    }

    fn initialize(&self, mode: i32) {
        for (index, page) in [ds::PAGE0, ds::PAGE1, ds::PAGE2, ds::PAGE3, ds::PAGE4]
            .into_iter()
            .enumerate()
        {
            self.put_long(page + page::PIXELS, PLANAR_MEMORY + index as i32 * 8192);
            self.put_byte(page + page::NUMBER, index as i32);
            self.put_byte(page + page::INK, 1);
            self.put_byte(page + page::TRANSPARENT, 1);
        }
        for flag in [ds::PLANAR, ds::VGA, ds::SOUND_ENABLED, ds::MUSIC_ENABLED] {
            self.put_byte(flag, 1);
        }
        self.put_word(ds::MASTER_VOLUME, 127);
        self.put_byte(ds::SOUND_MODE, mode);
        if matches!(mode as u8, b'S' | b'A') {
            self.reset_opl();
        }
        if mode as u8 != b'N' {
            self.init_sequence();
        }
        self.put_long(ds::SHAPES, DESCRIPTORS);
        self.put_word(ds::CHARSET_INDEX, self.load_sprites(0, ds::CHARSET_NAME, 0));
    }

    // One suspension per retrace. The Bevy schedule mixes the sound and
    // renders before the next poll supplies input and BIOS ticks.

    async fn yield_frame(&self, reason: i32) {
        self.phase.set(reason);
        {
            let mut video = self.video.borrow_mut();
            video.start = self.start_address.get() as usize * 8;
            video.text = self.video_mode.get() == 3;
            if video.text {
                let first = TEXT_CELLS_ADDR as usize;
                video
                    .cells
                    .copy_from_slice(&self.ram.borrow()[first..first + 4000]);
            }
        }
        let mut yielded = false;
        poll_fn(|_| {
            if std::mem::replace(&mut yielded, true) {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        })
        .await;
        self.retraces.set(self.retraces.get() + 1);
        let elapsed = self.elapsed.get();
        self.put_word(ds::TICKS, self.word(ds::TICKS) + elapsed);
        self.poll_controls(self.input.get(), elapsed);
    }

    // Turbo C 1.5 rand() at 1D5A:0019. Cave decoration consumes the
    // sprite, Y and X rolls in that order.

    fn random(&self) -> i32 {
        let next = self.seed.get().wrapping_mul(0x015a4e35).wrapping_add(1);
        self.seed.set(next);
        ((next >> 16) & 0x7fff) as i32
    }
    pub fn byte(&self, a: i32) -> i32 {
        self.ram.borrow()[a as usize] as i32
    }

    fn signed_byte(&self, a: i32) -> i32 {
        self.byte(a) as i8 as i32
    }

    fn word(&self, a: i32) -> i32 {
        let i = a as usize;
        u16::from_le_bytes(self.ram.borrow()[i..i + 2].try_into().unwrap()) as i32
    }

    fn int(&self, a: i32) -> i32 {
        self.word(a) as i16 as i32
    }

    fn long(&self, a: i32) -> i32 {
        let i = a as usize;
        i32::from_le_bytes(self.ram.borrow()[i..i + 4].try_into().unwrap())
    }
    pub fn put_byte(&self, a: i32, v: i32) {
        self.ram.borrow_mut()[a as usize] = v as u8;
    }
    pub fn put_word(&self, a: i32, v: i32) {
        let i = a as usize;
        self.ram.borrow_mut()[i..i + 2].copy_from_slice(&(v as u16).to_le_bytes());
    }

    fn put_long(&self, a: i32, v: i32) {
        let i = a as usize;
        self.ram.borrow_mut()[i..i + 4].copy_from_slice(&v.to_le_bytes());
    }

    fn copy_descriptor(&self, dst: i32, src: i32) {
        self.ram
            .borrow_mut()
            .copy_within(src as usize..(src + SHAPE_BYTES) as usize, dst as usize);
    }

    fn copy_strip(&self, src: i32, dst: i32, width: i32, rows: i32) {
        self.strip(src - PLANAR_MEMORY, dst - PLANAR_MEMORY, width, rows);
    }
    pub fn string(&self, offset: i32) -> Vec<u8> {
        let ram = self.ram.borrow();
        let data = &ram[offset as usize..];
        data[..data
            .iter()
            .position(|&b| b == 0)
            .expect("unterminated string")]
            .to_vec()
    }
    pub fn filename(&self, offset: i32) -> String {
        String::from_utf8(self.string(offset))
            .unwrap()
            .to_ascii_lowercase()
    }

    fn append_string(&self, dest: i32, src: i32) {
        let end = dest as usize + self.string(dest).len();
        let bytes = self.string(src);
        let mut ram = self.ram.borrow_mut();
        ram[end..end + bytes.len()].copy_from_slice(&bytes);
        ram[end + bytes.len()] = 0;
    }

    fn format_number(&self, dest: i32, value: i32) {
        let text = (value as u32).to_string();
        self.write_string(dest, &text);
    }

    fn write_string(&self, dest: i32, text: &str) {
        let start = dest as usize;
        let mut ram = self.ram.borrow_mut();
        ram[start..start + text.len()].copy_from_slice(text.as_bytes());
        ram[start + text.len()] = 0;
    }

    fn load_terrain(&self, name: i32) {
        let files = self.archive.borrow();
        let data = &files[&self.filename(name)];
        assert_eq!(data.len(), 960);
        self.ram.borrow_mut()[ds::RUNS as usize..ds::RUNS as usize + 960].copy_from_slice(data);
    }

    fn asset(&self, name: i32) -> i32 {
        let key = self.filename(name);
        let mut songs = self.songs.borrow_mut();
        *songs.entry(key.clone()).or_insert_with(|| {
            let mut ram = self.ram.borrow_mut();
            let offset = ram.len();
            ram.extend_from_slice(&self.archive.borrow()[&key]);
            offset as i32
        })
    }

    fn midi(&self, data: i32) {
        crate::send_midi(data as u8);
    }
}
