//! Both discs have a little-endian directory. Only compressed members
//! start with a big-endian output length. See files.c and asm/unpack.asm.
use super::Game;
use std::collections::HashMap;

const MAX_DECODED: usize = 16 * 1024 * 1024;

fn decompress(data: &[u8], budget: usize) -> Result<Box<[u8]>, &'static str> {
    let count = u32::from_be_bytes(
        data.get(..4)
            .ok_or("Missing LZSS length")?
            .try_into()
            .unwrap(),
    ) as usize;
    if count > budget {
        return Err("LZSS output exceeds archive limit");
    }
    let mut bit = 32;
    let mut take = |width: usize| -> Result<usize, &'static str> {
        let mut value = 0;
        for _ in 0..width {
            let byte = *data.get(bit / 8).ok_or("Truncated LZSS token")?;
            value = (value << 1) | usize::from((byte >> (7 - bit % 8)) & 1);
            bit += 1;
        }
        Ok(value)
    };
    let mut output = Vec::with_capacity(count);
    while output.len() < count {
        if take(1)? == 0 {
            output.push(take(8)? as u8);
        } else {
            let length = take(2)? + 2;
            let distance = take(8)? + 1;
            if length > count - output.len() {
                return Err("LZSS copy exceeds member");
            }
            // References before the first byte read as zero. A match can
            // also overlap its own output, so copy one byte at a time.
            for _ in 0..length {
                let value = output.len().checked_sub(distance).map_or(0, |i| output[i]);
                output.push(value);
            }
        }
    }
    Ok(output.into_boxed_slice())
}

impl Game {
    pub fn load_archive(&self, data: &[u8]) -> Result<(), &'static str> {
        let &first = data.first_chunk::<2>().ok_or("Missing directory")?;
        let mut offset = u16::from_le_bytes(first) as usize;
        let mut directory = data.get(2..offset).ok_or("Invalid directory size")?;
        let mut budget = MAX_DECODED;
        let mut entries = HashMap::new();
        loop {
            let (&len, rest) = directory
                .split_first_chunk::<4>()
                .ok_or("Missing directory terminator")?;
            let size = u32::from_le_bytes(len) as usize;
            if size == 0 {
                break;
            }
            let end = rest
                .iter()
                .position(|&b| b == 0)
                .ok_or("Unterminated member name")?;
            if end == 0 || !rest[..end].iter().all(|b| (32..=126).contains(b)) {
                return Err("Invalid member name");
            }
            let name = std::str::from_utf8(&rest[..end])
                .unwrap()
                .to_ascii_lowercase();
            directory = &rest[end + 1..];
            let next = offset.checked_add(size).ok_or("Invalid member length")?;
            let stored = data.get(offset..next).ok_or("Truncated member")?;
            offset = next;
            let compressed = matches!(name.rsplit('.').next(), Some("mat" | "mdi" | "pc1"))
                && name != "charset1.mat";
            let bytes = if compressed {
                decompress(stored, budget)?
            } else {
                if size > budget {
                    return Err("Archive exceeds limit");
                }
                Box::from(stored)
            };
            budget -= bytes.len();
            if entries.insert(name, bytes).is_some() {
                return Err("Duplicate directory entry");
            }
        }
        if offset != data.len() {
            return Err("Trailing archive bytes");
        }
        let mut archive = self.archive.borrow_mut();
        for (name, data) in &entries {
            if archive.get(name).is_some_and(|existing| existing != data) {
                return Err("Inconsistent disc contents");
            }
        }
        archive.extend(entries);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_history_and_overlapping_copy() {
        // Match of length 2 at distance 1, then a literal A and a 3-byte match.
        assert_eq!(&*decompress(&[0, 0, 0, 2, 0x80, 0], 2).unwrap(), &[0, 0]);
        assert_eq!(
            &*decompress(&[0, 0, 0, 4, 0x20, 0xd0, 0], 4).unwrap(),
            b"AAAA"
        );
        assert!(decompress(&[0, 0, 0, 1, 0x80, 0], 1).is_err());
        assert!(decompress(&[0, 0, 0, 5], 4).is_err());
    }
    #[test]
    fn rejects_bad_directories() {
        let g = Game::new();
        for bad in [
            &[][..],
            &[10, 0],
            &[2, 0],
            &[6, 0, 1, 0, 0, 0],
            &[6, 0, 0, 0, 0, 0, 9],
        ] {
            assert!(g.load_archive(bad).is_err());
        }
    }
}
