//! Planar mode, expanded to one byte per pixel. All CRTC addresses and
//! dirty-strip offsets stay in units of eight pixels until the last step.
use super::{game::Game, Campaign};
use bevy_ecs::prelude::*;

const W: usize = 320;
const H: usize = 200;
const BANK: usize = 8192 * 8;
const CLEAR: u8 = 255;

#[derive(Clone, Default)]
struct Shape {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

pub struct Video {
    pages: Vec<u8>,
    shapes: Vec<Shape>,
    colors: [u8; 48],
    target: [u8; 48],
    pub start: usize,
    pub text: bool,
    pub cells: Vec<u8>,
    pub rgba: Vec<u8>,
}

impl Default for Video {
    fn default() -> Self {
        Self {
            pages: vec![0; BANK * 5],
            shapes: vec![Shape::default(); 512],
            colors: [0; 48],
            target: [0; 48],
            start: 0,
            text: false,
            cells: vec![0; 4000],
            rgba: vec![255; W * H * 4],
        }
    }
}

impl Video {
    fn dac(&self) -> [[u8; 4]; 16] {
        let mut dac = [[0, 0, 0, 255]; 16];
        for (out, rgb) in dac.iter_mut().zip(self.colors.chunks_exact(3)) {
            for i in 0..3 {
                out[i] = rgb[i] << 2 | rgb[i] >> 4;
            }
        }
        dac
    }

    // RGBA palette followed by indexed pixels of the static and active pages.
    pub(crate) fn scene_layers(&self) -> Vec<u8> {
        let mut bytes = self.dac().as_flattened().to_vec();
        bytes.extend_from_slice(&self.pages[2 * BANK..2 * BANK + W * H]);
        bytes.extend_from_slice(&self.pages[self.start..self.start + W * H]);
        bytes
    }
}

pub(super) fn scanout(session: NonSend<Campaign>) {
    let v = &mut *session.game.video.borrow_mut();
    let dac = v.dac();
    if v.text {
        // The tally uses the BIOS 80-column text screen. Preserve the
        // full cell grid and render with the supplied 8x8 character set.
        v.rgba.resize(640 * H * 4, 255);
        for (i, cell) in v.cells.chunks_exact(2).enumerate() {
            let code = cell[0].saturating_sub(32) as usize;
            let glyph = &v.shapes[code.min(95)];
            for y in 0..8 {
                for x in 0..8 {
                    let pos = ((i / 80 * 8 + y) * 640 + i % 80 * 8 + x) * 4;
                    let lit = glyph.pixels.get(y * 8 + x).copied() == Some(1);
                    v.rgba[pos..pos + 3].fill(if lit { 255 } else { 0 });
                }
            }
        }
    } else {
        v.rgba.truncate(W * H * 4);
        for (dst, &idx) in v
            .rgba
            .chunks_exact_mut(4)
            .zip(&v.pages[v.start..v.start + W * H])
        {
            dst.copy_from_slice(&dac[idx as usize]);
        }
    }
}

impl Game {
    pub(crate) fn set_colors(&self, r: i32, g: i32, b: i32) {
        let v = &mut *self.video.borrow_mut();
        {
            for i in 0..16 {
                for (j, p) in [r, g, b].iter().enumerate() {
                    v.target[3 * i + j] = self.byte(*p + i as i32) as u8 & 63;
                }
            }
            v.colors = v.target;
        }
    }

    pub(crate) fn fade(&self, direction: i32) -> i32 {
        let v = &mut *self.video.borrow_mut();
        {
            if direction == 2 {
                v.colors.fill(0);
                return 0;
            }
            let mut active = false;
            for (value, target) in v.colors.iter_mut().zip(v.target) {
                let to = if direction == 0 { 0 } else { target };
                if *value != to {
                    active = true;
                    if *value > to {
                        *value -= 1;
                    } else {
                        *value += 1;
                    }
                }
            }
            active as i32
        }
    }

    pub(crate) fn strip(&self, src: i32, dst: i32, width: i32, rows: i32) {
        let v = &mut *self.video.borrow_mut();
        {
            for row in 0..rows as usize {
                let first = src as usize * 8 + W * row;
                v.pages.copy_within(
                    first..first + width as usize * 8,
                    dst as usize * 8 + W * row,
                );
            }
        }
    }

    pub(crate) fn scroll_background(&self, direction: i32) {
        let v = &mut *self.video.borrow_mut();
        {
            v.pages.copy_within(3 * BANK..3 * BANK + W * H, 2 * BANK);
            for line in v.pages[3 * BANK + W * 9..3 * BANK + W * H].chunks_exact_mut(W) {
                if direction == 0 {
                    line.rotate_left(16);
                } else {
                    line.rotate_right(16);
                }
            }
        }
    }

    pub(crate) fn fill(&self, page: i32, x: i32, y: i32, width: i32, rows: i32, ink: i32) {
        let v = &mut *self.video.borrow_mut();
        {
            for dy in 0..rows as usize {
                let start = page as usize * BANK + (y as usize + dy) * W + x as usize;
                v.pages[start..start + width as usize].fill((ink & 15) as u8);
            }
        }
    }

    pub(crate) fn blit(&self, x: i32, y: i32, id: i32, page: i32, bottom: i32, stamp: i32) {
        let v = &mut *self.video.borrow_mut();
        {
            let shape = &v.shapes[id as usize];
            let stride = shape.width.next_multiple_of(8);
            assert!(stride != 0, "missing sprite {id}");
            let (x, y) = (x as i32, y as i32);
            if x >= W as i32 || x + shape.width as i32 <= 0 {
                return;
            }
            let left = (-x).max(0) as usize;
            let right = stride.min((W as i32 - x) as usize);
            let last = (bottom as i32 + 1 - y).clamp(0, shape.height as i32) as usize;
            for row in (-y).max(0) as usize..last {
                let start =
                    page as usize * BANK + (row as i32 + y) as usize * W + x.max(0) as usize;
                let src = &shape.pixels[row * stride + left..row * stride + right];
                for (dst, &color) in v.pages[start..].iter_mut().zip(src) {
                    if color != CLEAR || stamp != 0 {
                        *dst = color & 15;
                    }
                }
            }
        }
    }

    pub(crate) fn atlas_flip(&self, index: i32, original: i32) {
        let v = &mut *self.video.borrow_mut();
        {
            if index != original {
                v.shapes[index as usize] = v.shapes[original as usize].clone();
            }
            let s = &mut v.shapes[index as usize];
            for line in s.pixels.chunks_exact_mut(s.width.next_multiple_of(8)) {
                line.reverse();
            }
        }
    }

    pub(crate) fn caption(&self, x: i32, y: i32, text: i32, ink: i32, paper: i32, page: i32) {
        let bytes = self.string(text);
        let v = &mut *self.video.borrow_mut();
        {
            let mut left = x as usize;
            for ch in bytes {
                let s = &v.shapes[ch.saturating_sub(32) as usize];
                if left + s.width >= W || y < s.height as i32 || y >= H as i32 {
                    break;
                }
                for row in 0..s.height {
                    let start = page as usize * BANK + (y as usize - s.height + row) * W + left;
                    for col in 0..s.width {
                        if s.pixels[row * s.width.next_multiple_of(8) + col] == 1 {
                            v.pages[start + col] = ink as u8 & 15;
                        } else if paper >= 0 {
                            v.pages[start + col] = paper as u8 & 15;
                        }
                    }
                }
                left += s.width;
            }
        }
    }
}
// PC1 planes are interleaved by scanline. MAT stores complete planes in
// succession. Retain the palette indices throughout fades and room changes.
fn unpack(data: &[u8], len: usize, packed: bool) -> Vec<u8> {
    if !packed {
        assert_eq!(len, data.len());
        return data.to_vec();
    }
    let mut out = Vec::with_capacity(len);
    let mut src = data.iter().copied();
    while let Some(op) = src.next() {
        match op {
            0..=127 => out.extend(src.by_ref().take(op as usize + 1)),
            128 => (),
            _ => out.resize(out.len() + 257 - op as usize, src.next().unwrap()),
        }
        assert!(out.len() <= len);
    }
    assert_eq!(out.len(), len);
    out
}

fn plane(raw: &[u8], index: usize, bit: usize) -> u8 {
    raw[index] >> (7 - (bit & 7)) & 1
}

impl Game {
    pub(crate) fn image(&self, name: i32, page: i32, r: i32, g: i32, b: i32) {
        let key = self.filename(name);
        let archive = self.archive.borrow();
        let data = &archive[&key];
        let v = &mut *self.video.borrow_mut();
        let mut pos = 12;
        let mut compressed = false;
        while pos + 8 <= data.len() {
            let tag = &data[pos..pos + 4];
            let size = u32::from_be_bytes(data[pos + 4..pos + 8].try_into().unwrap()) as usize;
            let block = &data[pos + 8..pos + 8 + size];
            if tag == b"BMHD" {
                assert_eq!(&block[..4], &[1, 64, 0, 200]);
                assert_eq!(&block[8..10], &[4, 0]);
                compressed = block[10] == 1;
            } else if tag == b"CMAP" {
                assert_eq!(size, 48);
                for i in 0..16 {
                    for (n, ptr) in [r, g, b].iter().enumerate() {
                        self.put_byte(*ptr + i as i32, (block[i * 3 + n] >> 2) as i32);
                    }
                }
            } else if tag == b"BODY" {
                let raw = unpack(block, W * H / 2, compressed);
                let start = page as usize * BANK;
                for (i, out) in v.pages[start..start + W * H].iter_mut().enumerate() {
                    let base = i / W * 160 + i % W / 8;
                    *out = (0..4).fold(0, |color, p| color | plane(&raw, base + p * 40, i) << p);
                }
                return;
            }
            pos += 8 + size + size % 2;
        }
        panic!("no BODY in {key}");
    }

    pub(crate) fn atlas(&self, first: i32, name: i32, opaque: i32, descriptors: i32) -> i32 {
        let key = self.filename(name);
        let mono = key == "charset1.mat";
        let archive = self.archive.borrow();
        let data = &archive[&key];
        let word = |p| u16::from_be_bytes([data[p], data[p + 1]]) as usize;
        let count = word(0);
        let mut pos = 2;
        let v = &mut *self.video.borrow_mut();
        for id in first as usize..first as usize + count {
            let (width, height, packed) = (word(pos), word(pos + 2), word(pos + 4));
            pos += 6;
            let stride = width.div_ceil(8);
            let area = stride * height;
            let len = if mono { area } else { area * 5 };
            let size = if packed == 0 { len } else { packed };
            let raw = unpack(&data[pos..pos + size], len, packed != 0);
            pos += size;
            let mut pixels = vec![CLEAR; area * 8];
            for (i, dst) in pixels.iter_mut().enumerate() {
                if i % (stride * 8) >= width {
                    continue;
                }
                let bit = |p: usize| plane(&raw, p * area + i / 8, i);
                if mono {
                    *dst = bit(0);
                } else if opaque != 0 || bit(4) != 0 {
                    *dst = (0..4).fold(0, |color, p| color | bit(p) << p);
                }
            }
            v.shapes[id] = Shape {
                width,
                height,
                pixels,
            };
            // shape.h uses a two-byte-packed 20-byte descriptor.
            let address = descriptors + 20 * id as i32;
            self.put_word(address, width as i32);
            self.put_word(address + 2, height as i32);
            self.put_word(address + 14, stride as i32);
        }
        assert_eq!(pos, data.len());
        count as i32
    }
}
