//! Hex encoding/decoding and a simple XOR checksum.
//!
//! Encoding is lowercase without a prefix. Decoding accepts an optional
//! `0x` prefix, upper- or lowercase digits, and ignores ASCII whitespace
//! (so hex copied from a wrapped terminal line still decodes).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// Odd number of hex digits after removing prefix and whitespace.
    OddLength,
    /// A character that is not a hex digit.
    InvalidDigit(char),
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DecodeError::OddLength => write!(f, "hex input has an odd number of digits"),
            DecodeError::InvalidDigit(c) => write!(f, "invalid hex digit: {c:?}"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// Encode bytes as lowercase hex, no prefix.
pub fn encode(input: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(input.len() * 2);
    for &byte in input {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}

/// Decode hex text. An optional `0x`/`0X` prefix and ASCII whitespace
/// anywhere in the input are ignored.
pub fn decode(input: &str) -> Result<Vec<u8>, DecodeError> {
    let cleaned: String = input.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    let digits = cleaned
        .strip_prefix("0x")
        .or_else(|| cleaned.strip_prefix("0X"))
        .unwrap_or(&cleaned);
    if digits.len() % 2 != 0 {
        return Err(DecodeError::OddLength);
    }
    let mut out = Vec::with_capacity(digits.len() / 2);
    let mut chars = digits.chars();
    while let (Some(hi), Some(lo)) = (chars.next(), chars.next()) {
        let hi = hi.to_digit(16).ok_or(DecodeError::InvalidDigit(hi))?;
        let lo = lo.to_digit(16).ok_or(DecodeError::InvalidDigit(lo))?;
        out.push(((hi << 4) | lo) as u8);
    }
    Ok(out)
}

/// XOR of all bytes. Empty input checksums to `0x00`.
///
/// This is a weak sanity check (it cannot detect reordering or paired
/// bit flips) — useful for spotting a truncated copy, not for integrity
/// against tampering. Use a real hash for that.
pub fn xor_checksum(input: &[u8]) -> u8 {
    input.iter().fold(0u8, |acc, &b| acc ^ b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_known_values() {
        assert_eq!(encode(b""), "");
        assert_eq!(encode(b"Hello"), "48656c6c6f");
        assert_eq!(encode(&[0x00, 0xff, 0xab, 0x10]), "00ffab10");
    }

    #[test]
    fn decode_known_values_and_variants() {
        assert_eq!(decode("").unwrap(), b"");
        assert_eq!(decode("48656c6c6f").unwrap(), b"Hello");
        assert_eq!(decode("0x48656C6C6F").unwrap(), b"Hello");
        assert_eq!(decode(" 48 65\n6c 6c 6f ").unwrap(), b"Hello");
    }

    #[test]
    fn decode_rejects_bad_input() {
        assert_eq!(decode("abc"), Err(DecodeError::OddLength));
        assert_eq!(decode("zz"), Err(DecodeError::InvalidDigit('z')));
        assert_eq!(decode("0x4g"), Err(DecodeError::InvalidDigit('g')));
    }

    #[test]
    fn xor_checksum_known_values() {
        assert_eq!(xor_checksum(b""), 0x00);
        // 0x48 ^ 0x65 ^ 0x6c ^ 0x6c ^ 0x6f = 0x42
        assert_eq!(xor_checksum(b"Hello"), 0x42);
        assert_eq!(xor_checksum(&[0xff, 0xff]), 0x00);
        assert_eq!(xor_checksum(&[0x01, 0x02, 0x03]), 0x00);
    }

    #[test]
    fn roundtrip_all_bytes() {
        let data: Vec<u8> = (0u8..=255).collect();
        assert_eq!(decode(&encode(&data)).unwrap(), data);
    }
}
