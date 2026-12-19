//! Import the initialized data group from this release. The browser checks
//! the release hash first. All addresses stored in Game are relative offsets.
use super::Game;
use std::ops::Range;

const GROUP_PARAGRAPH: usize = 0x1d99;
const INITIALIZED: Range<usize> = 0x84..0x8708;

impl Game {
    pub fn load_tables(&self, exe: &[u8]) -> Result<(), &'static str> {
        if !exe.starts_with(b"MZ") {
            return Err("Missing DOS header");
        }
        let word = |pos: usize| {
            let bytes = exe.get(pos..pos + 2).ok_or("Truncated DOS header")?;
            Ok::<_, &str>(u16::from_le_bytes([bytes[0], bytes[1]]) as usize)
        };
        let header = word(8)? * 16;
        let group = GROUP_PARAGRAPH * 16;
        let base = header + group;
        let source = exe
            .get(base + INITIALIZED.start..base + INITIALIZED.end)
            .ok_or("Truncated game tables")?;
        let first = word(24)?;
        let end = first + 4 * word(6)?;
        if end > header {
            return Err("Relocations extend beyond header");
        }

        let mut ram = self.ram.borrow_mut();
        ram[INITIALIZED].copy_from_slice(source);
        for slot in (first..end).step_by(4) {
            // MZ relocations point at the segment word of a far pointer.
            // Keep the offset and clear the segment only inside DGROUP.
            let segment_word = word(slot + 2)? * 16 + word(slot)?;
            if let Some(pos) = segment_word.checked_sub(group + 2) {
                if INITIALIZED.contains(&pos) {
                    if pos + 4 > INITIALIZED.end {
                        return Err("Truncated far pointer");
                    }
                    ram[pos + 2..pos + 4].fill(0);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{ds, TERRAIN_BITS};

    #[test]
    fn rejects_bad_headers_and_truncated_tables() {
        let game = Game::new();
        assert!(game.load_tables(b"").is_err());
        assert!(game.load_tables(b"MZ").is_err());
        let mut header = [0; 32];
        header[..2].copy_from_slice(b"MZ");
        assert!(game.load_tables(&header).is_err());
    }

    #[test]
    fn far_pointer_keeps_its_offset() {
        let base = 32 + 16 * GROUP_PARAGRAPH;
        let mut exe = vec![0; base + INITIALIZED.end];
        exe[..2].copy_from_slice(b"MZ");
        exe[6] = 1;
        exe[8] = 2;
        exe[24] = 28;
        exe[28] = 0x86;
        exe[30..32].copy_from_slice(&(GROUP_PARAGRAPH as u16).to_le_bytes());
        exe[base + 0x84..base + 0x88].copy_from_slice(&[0x34, 0x12, 0x99, 0x1d]);
        let game = Game::new();
        game.load_tables(&exe).unwrap();
        assert_eq!(game.long(0x84), 0x1234);
        exe[6] = 2;
        assert!(game.load_tables(&exe).is_err());
    }

    #[test]
    fn terrain_run_crosses_a_byte_boundary() {
        let game = Game::new();
        game.put_long(ds::COLLISION, TERRAIN_BITS);
        // Relative X, relative Y, length and the next run's terminator.
        for (i, v) in [2, 3, 4, -1].into_iter().enumerate() {
            game.put_word(ds::RUNS + 2 * i as i32, v);
        }
        game.mark_terrain(0, 4, 5);
        for x in 0..16 {
            assert_eq!(game.is_clear(x, 8), i32::from(!(6..10).contains(&x)));
        }
        assert_eq!(game.byte(TERRAIN_BITS + 8 * 40), 3);
        assert_eq!(game.byte(TERRAIN_BITS + 8 * 40 + 1), 0xc0);
    }

    #[test]
    fn delta_time_advances_only_the_selected_track() {
        let game = Game::new();
        game.put_long(ds::CURRENT_TRACK, ds::TRACKS);
        game.put_long(ds::TRACKS, TERRAIN_BITS);
        game.put_long(ds::TRACKS + 4, TERRAIN_BITS + 42);
        for (i, v) in [0x81, 0x80, 0x01, 0].into_iter().enumerate() {
            game.put_byte(TERRAIN_BITS + i as i32, v);
        }
        assert_eq!(game.read_delta(), 16385);
        assert_eq!(game.read_delta(), 0);
        assert_eq!(game.long(ds::TRACKS), TERRAIN_BITS + 4);
        assert_eq!(game.long(ds::TRACKS + 4), TERRAIN_BITS + 42);
    }
}
