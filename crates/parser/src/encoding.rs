//! Encoding module - handles character encoding detection for WinCC CSV files.
//!
//! WinCC exports can be in various encodings (UTF-8, UTF-16LE, etc.).
//! This module provides tools to detect the encoding based on Byte Order Marks (BOM)
//! or heuristic analysis of the first few bytes of the file.

use crate::error::ParserError;

/// Supported character encodings for the parser.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Encoding {
    /// Standard UTF-8 encoding
    Utf8,
    /// UTF-16 Little Endian (common in Windows/WinCC)
    Utf16Le,
    /// UTF-16 Big Endian
    Utf16Be,
}

/// Detects the character encoding of the provided data.
///
/// It first checks for a Byte Order Mark (BOM). If no BOM is found,
/// it falls back to heuristic detection based on the pattern of null bytes.
///
/// # Arguments
/// * `data` - A slice of bytes from the beginning of the file.
///
/// # Returns
/// * `Ok((Encoding, usize))` - The detected encoding and the length of the BOM (0 if no BOM).
/// * `Err(ParserError)` - If detection fails or data is too short.
pub fn detect_encoding(data: &[u8]) -> Result<(Encoding, usize), ParserError> {
    // get length of data
    let len = data.len();

    // Early guard - need at least 4 bytes for reliable detection
    if len < 4 {
        return Err(ParserError::EncodingDetection);
    }

    // Check for a BOM else check each byte
    match (data[0], data[1], data[2], data[3]) {
        (0xFF, 0xFE, _, 0x00) => Ok((Encoding::Utf16Le, 2)),
        (0xFE, 0xFF, 0x00, _) => Ok((Encoding::Utf16Be, 2)),
        (0xEF, 0xBB, 0xBF, _) => Ok((Encoding::Utf8, 3)),
        _ => heuristic_detection(data),
    }
}

/// Performs heuristic detection when no BOM is present.
///
/// Looks for patterns of null bytes which are characteristic of UTF-16 in ASCII-range text.
fn heuristic_detection(data: &[u8]) -> Result<(Encoding, usize), ParserError> {
    if data[0] != 0x00 && data[1] != 0x00 && data[2] != 0x00 && data[3] != 0x00 {
        // No nulls in first 4 bytes - likely UTF-8 or ASCII
        Ok((Encoding::Utf8, 0))
    } else if data[0] == 0x00 && data[1] != 0x00 && data[2] != 0x00 && data[3] != 0x00 {
        // Single leading null - might happen in some UTF-8 sequences, default to UTF-8
        Ok((Encoding::Utf8, 0))
    } else if data[0] != 0x00 && data[1] == 0x00 && data[2] != 0x00 && data[3] == 0x00 {
        // Pattern: [char, 0, char, 0] - Strong indicator of UTF-16LE
        Ok((Encoding::Utf16Le, 0))
    } else if data[0] == 0x00 && data[1] != 0x00 && data[2] == 0x00 && data[3] != 0x00 {
        // Pattern: [0, char, 0, char] - Strong indicator of UTF-16BE
        Ok((Encoding::Utf16Be, 0))
    } else {
        // Complex or ambiguous pattern
        Err(ParserError::EncodingDetection)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_utf8_bom() {
        let data = vec![0xEF, 0xBB, 0xBF, b'a', b'b', b'c'];
        let result = detect_encoding(&data).unwrap();
        assert_eq!(result, (Encoding::Utf8, 3));
    }

    #[test]
    fn test_detect_utf16le_bom() {
        let data = vec![0xFF, 0xFE, b'a', 0x00, b'b', 0x00];
        let result = detect_encoding(&data).unwrap();
        assert_eq!(result, (Encoding::Utf16Le, 2));
    }

    #[test]
    fn test_detect_utf16be_bom() {
        let data = vec![0xFE, 0xFF, 0x00, b'a', 0x00, b'b'];
        let result = detect_encoding(&data).unwrap();
        assert_eq!(result, (Encoding::Utf16Be, 2));
    }

    #[test]
    fn test_heuristic_utf8_no_nulls() {
        // Plain ASCII text, no BOM
        let data = vec![b'n', b'a', b'm', b'e', b',', b'a'];
        let result = detect_encoding(&data).unwrap();
        assert_eq!(result, (Encoding::Utf8, 0));
    }

    #[test]
    fn test_heuristic_utf8_first_null() {
        // Plain ASCII text, no BOM
        let data = vec![0x00, b'a', b'm', b'e', b',', b'a'];
        let result = detect_encoding(&data).unwrap();
        assert_eq!(result, (Encoding::Utf8, 0));
    }

    #[test]
    fn test_heuristic_utf16le_pattern() {
        // UTF-16LE pattern: char, null, char, null
        let data = vec![b'n', 0x00, b'a', 0x00, b'm', 0x00];
        let result = detect_encoding(&data).unwrap();
        assert_eq!(result, (Encoding::Utf16Le, 0));
    }

    #[test]
    fn test_heuristic_utf16be_pattern() {
        // UTF-16BE pattern: null, char, null, char
        let data = vec![0x00, b'n', 0x00, b'a', 0x00, b'm'];
        let result = detect_encoding(&data).unwrap();
        assert_eq!(result, (Encoding::Utf16Be, 0));
    }

    #[test]
    fn test_heuristic_invalid_pattern() {
        // Invalid pattern that doesn't match any encoding
        let data = vec![0x00, 0x00, b'a', b'b', b'c', b'd'];
        let result = detect_encoding(&data);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ParserError::EncodingDetection
        ));
    }

    #[test]
    fn test_too_short_data() {
        // Less than 4 bytes should error
        let data = vec![b'a', b'b', b'c'];
        let result = detect_encoding(&data);
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            ParserError::EncodingDetection
        ));
    }

    #[test]
    fn test_empty_data() {
        let data = vec![];
        let result = detect_encoding(&data);
        assert!(result.is_err());
    }

    #[test]
    fn test_exactly_four_bytes() {
        // Edge case: exactly 4 bytes
        let data = vec![b'a', b'b', b'c', b'd'];
        let result = detect_encoding(&data).unwrap();
        assert_eq!(result, (Encoding::Utf8, 0));
    }

    #[test]
    fn test_heuristic_mixed_nulls() {
        // Pattern with nulls but not matching UTF-16LE or BE
        let data = vec![b'a', 0x00, 0x00, b'b', b'c', b'd'];
        let result = detect_encoding(&data);
        assert!(result.is_err());
    }

    #[test]
    fn test_utf8_with_high_bytes() {
        // UTF-8 encoded characters (no nulls)
        let data = vec![0xC3, 0xA9, 0xC3, 0xA0, b'e', b'!'];
        let result = detect_encoding(&data).unwrap();
        assert_eq!(result, (Encoding::Utf8, 0));
    }
}
