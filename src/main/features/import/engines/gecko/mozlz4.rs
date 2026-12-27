// Mozilla's LZ4 files (`.jsonlz4`): the magic `mozLz40\0`, the size of what
// they hold as a little-endian u32, then one LZ4 block. LZ4's block format is
// small enough to read here, rather than take a crate for it.

/// Cap decompressed `.jsonlz4` payloads so a malformed header cannot force an
/// unbounded allocation.
const MAX_DECOMPRESSED_SIZE: usize = 128 * 1024 * 1024;

/// What the file holds; None if it is not one, or its block is broken.
pub fn decompress(file: &[u8]) -> Option<Vec<u8>> {
    let rest = file.strip_prefix(b"mozLz40\0")?;
    let size = usize::try_from(u32::from_le_bytes(rest.get(..4)?.try_into().ok()?)).ok()?;
    block(rest.get(4..)?, size)
}

/// An LZ4 block, which decompresses to `size` bytes: sequences of a token,
/// literals, then a match of what came before, by its offset back.
pub fn block(input: &[u8], size: usize) -> Option<Vec<u8>> {
    if size > MAX_DECOMPRESSED_SIZE {
        return None;
    }
    let mut out = Vec::new();
    // Reserve proportionally to the input rather than trusting `size` upfront,
    // so a tiny corrupt header claiming 128 MiB does not allocate 128 MiB.
    out.try_reserve(size.min(input.len().saturating_mul(4)))
        .ok()?;
    let mut at = 0usize;
    // A length of 15 goes on in the bytes after, each adding up to 255.
    let length = |at: &mut usize, mut length: usize| -> Option<usize> {
        if length == 15 {
            loop {
                let byte = *input.get(*at)?;
                *at = at.checked_add(1)?;
                length = length.checked_add(byte as usize)?;
                if length > size {
                    return None;
                }
                if byte != 255 {
                    break;
                }
            }
        }
        Some(length)
    };
    while at < input.len() {
        let token = input[at];
        at = at.checked_add(1)?;
        let literals = length(&mut at, (token >> 4) as usize)?;
        let literals_end = at.checked_add(literals)?;
        let slice = input.get(at..literals_end)?;
        if out.len().checked_add(literals)? > size {
            return None;
        }
        out.try_reserve(literals).ok()?;
        out.extend_from_slice(slice);
        at = literals_end;
        // The last sequence has literals only.
        if at >= input.len() {
            break;
        }
        let offset_end = at.checked_add(2)?;
        let offset_bytes = input.get(at..offset_end)?;
        let offset = u16::from_le_bytes([offset_bytes[0], offset_bytes[1]]) as usize;
        at = offset_end;
        let matched = length(&mut at, (token & 15) as usize)?.checked_add(4)?;
        if offset == 0 || offset > out.len() || out.len().checked_add(matched)? > size {
            return None;
        }
        out.try_reserve(matched).ok()?;
        // A match may reach into what it is making, so a byte at a time.
        let from = out.len().checked_sub(offset)?;
        for index in 0..matched {
            let byte = out[from + index];
            out.push(byte);
        }
    }
    (out.len() == size).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decompresses_literals_and_a_match_over_itself() {
        // "abc", then a match 3 back for 9 bytes: "abcabcabcabc".
        let input = [0x35, b'a', b'b', b'c', 3, 0];
        assert_eq!(block(&input, 12).as_deref(), Some(&b"abcabcabcabc"[..]));
        let mut file = b"mozLz40\0".to_vec();
        file.extend(12u32.to_le_bytes());
        file.extend(input);
        assert_eq!(decompress(&file).as_deref(), Some(&b"abcabcabcabc"[..]));
    }

    #[test]
    fn refuses_a_match_before_the_start() {
        assert_eq!(block(&[0x10, b'a', 5, 0], 5), None);
        assert_eq!(decompress(b"notmozlz4"), None);
    }

    #[test]
    fn rejects_malformed_headers_oversized_claims_and_truncated_blocks() {
        // Truncated header without a 4-byte length.
        assert_eq!(decompress(b"mozLz40\0\x01\x02"), None);

        // Declared size exceeding the 128 MiB cap.
        let mut huge = b"mozLz40\0".to_vec();
        huge.extend(u32::MAX.to_le_bytes());
        assert_eq!(decompress(&huge), None);
        assert_eq!(block(&[], MAX_DECOMPRESSED_SIZE + 1), None);

        // Tiny input claiming the max size fails without huge allocation.
        let mut misleading = b"mozLz40\0".to_vec();
        misleading.extend((MAX_DECOMPRESSED_SIZE as u32).to_le_bytes());
        misleading.extend([0x10, b'a']);
        assert_eq!(decompress(&misleading), None);

        // Zero match offset.
        assert_eq!(block(&[0x10, b'a', 0, 0], 5), None);

        // Truncated extended literal length (no terminator byte after 0xFF).
        assert_eq!(block(&[0xF0, 0xFF], 300), None);

        // Literals exceeding declared output size.
        assert_eq!(block(&[0x30, b'a', b'b', b'c'], 2), None);

        // Empty block decompresses to empty output.
        assert_eq!(block(&[], 0).as_deref(), Some(&[][..]));
    }
}
