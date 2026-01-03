//! Byte-level parser for WinCC CSV files.
//!
//! This module contains the core logic for parsing CSV data byte by byte.
//! It handles different character encodings, quoted fields, and the specific
//! header/data structure of WinCC exports.

use crate::collector::Collector;
use crate::encoding::Encoding;
use crate::error::ParserError;
use chrono::NaiveDateTime;
use common::types::DataPoint;
use std::{mem, str};
use tracing::info;

/// Internal state machine for the byte parser.
enum ParserState {
    /// Currently reading a field in the header row.
    InHeaderField,
    /// Currently inside a quoted field in the header row.
    InHeaderQuote,
    /// Currently reading a field in a data row.
    InValueField,
    /// Currently inside a quoted field in a data row.
    InValueQuote,
    /// Currently at the end of a row (handling \r\n).
    InRowEnd,
}

/// Custom option type for parser-specific results.
enum ParserOption<T> {
    /// Field contains a value.
    Some(T),
    /// Field is missing or invalid.
    None,
    /// Field is empty.
    Empty,
}

/// Tracks parsing progress based on bytes processed.
struct ProgressTracker {
    /// Total size of the file in bytes
    file_size: u64,
    /// Number of bytes processed so far
    bytes_processed: u64,
    /// Bytes processed since the last progress update was sent
    bytes_since_update: u64,
    /// Interval (in bytes) at which to send progress updates
    update_interval: u64,
}

impl ProgressTracker {
    /// Creates a new `ProgressTracker`.
    fn new(file_size: u64, update_interval: u64) -> Self {
        Self {
            file_size,
            bytes_processed: 0,
            bytes_since_update: 0,
            update_interval,
        }
    }

    /// Updates the tracker with one processed byte.
    ///
    /// Returns `Some(progress)` (0.0 to 1.0) if the update interval has been reached.
    fn update(&mut self) -> Option<f64> {
        self.bytes_processed += 1;
        self.bytes_since_update += 1;
        if self.bytes_since_update >= self.update_interval {
            self.bytes_since_update = 0;
            Some(self.bytes_processed as f64 / self.file_size as f64)
        } else {
            None
        }
    }
}

/// Core parser that processes raw bytes and emits events to a collector.
///
/// `ByteParser` is designed to be memory-efficient by processing the file
/// byte by byte, which avoids loading the entire file into memory.
/// It supports UTF-8 and UTF-16 encodings and handles WinCC-specific
/// CSV quirks.
pub struct ByteParser<C: Collector> {
    /// Character used as field delimiter (usually ';')
    delimiter: u8,
    /// Character used for quoting fields (usually '"')
    quote: u8,
    /// Encoding of the input bytes
    encoding: Encoding,
    /// Current state of the parser state machine
    state: ParserState,
    /// Destination for parsed data and progress updates
    collector: C,
    /// Buffer for the current field being parsed
    field_buffer: Vec<u8>,
    /// Temporary storage for the first byte of a UTF-16 code unit
    utf16_buffer: Option<u8>,
    /// Temporarily stores the timestamp of the current row
    timestamp_buffer: ParserOption<i64>,
    /// Temporarily stores header names
    header_buffer: Option<Vec<u8>>,
    /// Tracks which trend column we are currently parsing
    trend_tracker: usize,
    /// Progress tracking utility
    progress_tracker: ProgressTracker,
}

impl<C: Collector> ByteParser<C> {
    /// Creates a new `ByteParser`.
    ///
    /// # Arguments
    /// * `collector` - Where to send the parsed results
    /// * `file_size` - Total size of the input for progress calculation
    /// * `update_interval` - How many bytes to process between progress updates
    pub fn new(collector: C, file_size: u64, update_interval: u64) -> Self {
        Self {
            delimiter: b';',
            quote: b'"',
            encoding: Encoding::Utf8,
            state: ParserState::InHeaderField,
            collector,
            field_buffer: Vec::new(),
            utf16_buffer: None,
            timestamp_buffer: ParserOption::None,
            header_buffer: None,
            trend_tracker: 0,
            progress_tracker: ProgressTracker::new(file_size, update_interval),
        }
    }

    /// Builder Function: Sets the delimiter character.
    pub fn with_delimiter(mut self, delimiter: u8) -> Self {
        self.delimiter = delimiter;
        self
    }

    /// Builder Function: Sets the quote character.
    pub fn with_quote(mut self, quote: u8) -> Self {
        self.quote = quote;
        self
    }

    /// Builder Function: Sets the encoding of the input file.
    pub fn with_encoding(mut self, encoding: Encoding) -> Self {
        self.encoding = encoding;
        self
    }

    /// Processes a single byte from the input stream.
    ///
    /// This method updates the internal state machine and may trigger
    /// calls to the collector if a field or row is completed.
    pub fn process_byte(&mut self, byte: u8) -> Result<(), ParserError> {
        match self.encoding {
            Encoding::Utf8 => self.process_utf8(byte),
            Encoding::Utf16Le | Encoding::Utf16Be => self.process_utf16(byte),
        }?;

        match self.progress_tracker.update() {
            Some(p) => self.collector.on_progress(p),
            None => Ok(())
        }
    }

    /// Finalizes parsing, ensuring any buffered data is flushed.
    pub fn finalize(&mut self) -> Result<(), ParserError> {
        self.collector.finalize()
    }

    /// Handles UTF-8 byte processing.
    fn process_utf8(&mut self, byte: u8) -> Result<(), ParserError> {
        match self.state {
            ParserState::InHeaderField => self.handle_header_field(byte),
            ParserState::InHeaderQuote => self.handle_header_quote(byte),
            ParserState::InValueField => self.handle_value_field(byte),
            ParserState::InValueQuote => self.handle_value_quote(byte),
            ParserState::InRowEnd => self.handle_row_end(byte),
        }
    }

    /// Handles UTF-16 byte processing by combining bytes into code units.
    fn process_utf16(&mut self, byte: u8) -> Result<(), ParserError> {
        if let Some(first_byte) = self.utf16_buffer.take() {
            let code = match self.encoding {
                Encoding::Utf16Le => u16::from_le_bytes([first_byte, byte]),
                Encoding::Utf16Be => u16::from_be_bytes([first_byte, byte]),
                _ => unreachable!(),
            };
            self.process_utf16_code(code)?;
        } else {
            self.utf16_buffer = Some(byte);
        }
        Ok(())
    }

    /// Processes a single UTF-16 code unit.
    fn process_utf16_code(&mut self, code: u16) -> Result<(), ParserError> {
        // We only support ASCII range characters for delimiters, quotes, etc.
        // in our state machine. High-range characters are buffered as-is.
        if code < 128 {
            let ascii_code = code as u8;
            return self.process_utf8(ascii_code);
        }

        // Convert non-ASCII BMP characters to UTF-8
        if let Some(ch) = char::from_u32(code as u32) {
            let mut buf = [0u8; 4];
            let utf8_str = ch.encode_utf8(&mut buf);

            // Add UTF-8 bytes to current_field
            for &byte in utf8_str.as_bytes() {
                self.field_buffer.push(byte);
            }
            Ok(())
        } else {
            Err(ParserError::Encoding)
        }
    }

    fn handle_header_field(&mut self, byte: u8) -> Result<(), ParserError> {
        match byte {
            b if b == self.delimiter => self.process_header(),
            b if b == self.quote => self.set_state(ParserState::InHeaderQuote),
            b'\n' | b'\r' => self.handle_row_end(byte),
            b if b == b' ' => {Ok(())}, // Ignore whitespace
            b => self.update_current_field(b),
        }
    }

    fn handle_header_quote(&mut self, byte: u8) -> Result<(), ParserError> {
        match byte {
            b if b == self.quote => self.set_state(ParserState::InHeaderField),
            b'\n' | b'\r' => self.handle_row_end(byte),
            b => self.update_current_field(b),
        }
    }
    fn process_header(&mut self) -> Result<(), ParserError> {
        match &self.header_buffer {
            None => {
                let suffix = " Time";

                if self.field_buffer.ends_with(suffix.as_bytes()) {
                    // get suffix length
                    let suffix_len = suffix.len();
                    // remove suffix
                    self.field_buffer
                        .truncate(self.field_buffer.len() - suffix_len);
                    // set timestamp
                    self.header_buffer = Some(mem::take(&mut self.field_buffer));
                    Ok(())
                } else {
                    Err(ParserError::HeaderFormat)
                }
            }
            Some(ts) => {
                let suffix = " ValueY";

                if self.field_buffer.ends_with(suffix.as_bytes()) {
                    // get suffix length
                    let suffix_len = suffix.len();
                    // remove suffix
                    self.field_buffer
                        .truncate(self.field_buffer.len() - suffix_len);

                    // check if field_buffer matches the stored header
                    if ts == &self.field_buffer {
                        // Convert header to string
                        let header = str::from_utf8(ts)?.to_string();
                        // reset buffers
                        self.header_buffer = None;
                        self.field_buffer.clear();
                        // send header to collector
                        self.collector.on_header(header)
                    } else {
                        Err(ParserError::HeaderNotMatching)
                    }
                } else {
                    Err(ParserError::HeaderFormat)
                }
            }
        }
    }

    fn handle_value_field(&mut self, byte: u8) -> Result<(), ParserError> {
        match byte {
            b if b == self.delimiter => self.process_value(),
            b if b == self.quote => self.set_state(ParserState::InValueQuote),
            b'\n' | b'\r' => self.handle_row_end(byte),
            b if b == b',' => self.update_current_field(b'.'),
            b => self.update_current_field(b),
        }
    }

    fn handle_value_quote(&mut self, byte: u8) -> Result<(), ParserError> {
        match byte {
            b if b == self.quote => self.set_state(ParserState::InValueField),
            b'\n' | b'\r' => self.handle_row_end(byte),
            b => self.update_current_field(b),
        }
    }

    fn process_value(&mut self) -> Result<(), ParserError> {
        match self.timestamp_buffer {
            ParserOption::None => {
                if self.field_buffer.is_empty() {
                    self.timestamp_buffer = ParserOption::Empty;
                    return Ok(());
                }
                // Take buffer
                let buffer = mem::take(&mut self.field_buffer);
                // Convert to string
                let timestamp = str::from_utf8(&buffer)?;
                // Convert to timestamp
                let dt = NaiveDateTime::parse_from_str(timestamp, "%Y-%m-%d %H:%M:%S")?;
                // Store timestamp
                self.timestamp_buffer = ParserOption::Some(dt.and_utc().timestamp_micros());
                Ok(())
            }
            ParserOption::Empty => {
                self.trend_tracker += 1;
                self.timestamp_buffer = ParserOption::None;
                return Ok(());
            }
            ParserOption::Some(ts) => {
                if self.field_buffer.is_empty() {
                    self.timestamp_buffer = ParserOption::None;
                    self.trend_tracker += 1;
                    return Ok(());
                }
                // Take buffer
                let buffer = mem::take(&mut self.field_buffer);

                // convert to f64
                let value = str::from_utf8(&buffer)?.parse::<f64>()?;

                // create datapoint
                let datapoint = DataPoint::new()
                    .with_trend_idx(self.trend_tracker)
                    .with_value(value)
                    .with_timestamp(ts);

                // increment trend tracker
                self.trend_tracker += 1;
                // reset timestamp buffer
                self.timestamp_buffer = ParserOption::None;

                // send datapoint to collector
                self.collector.on_data_point(datapoint)
            }
        }
    }

    fn handle_row_end(&mut self, byte: u8) -> Result<(), ParserError> {
        match self.state {
            ParserState::InHeaderField | ParserState::InHeaderQuote => {
                self.process_header()?;
                self.collector.flush_headers()?;
                self.set_state(ParserState::InRowEnd)
            }
            ParserState::InValueField | ParserState::InValueQuote => {
                self.process_value()?;
                self.trend_tracker = 0;
                self.set_state(ParserState::InRowEnd)
            }
            ParserState::InRowEnd => match byte {
                b'\n' | b'\r' => Ok(()),
                b if b == self.delimiter => {
                    self.set_state(ParserState::InValueField)?;
                    self.process_value()
                }
                b => {
                    self.set_state(ParserState::InValueField)?;

                    self.update_current_field(b)
                }
            },
        }
    }

    fn set_state(&mut self, state: ParserState) -> Result<(), ParserError> {
        self.state = state;
        Ok(())
    }

    fn update_current_field(&mut self, byte: u8) -> Result<(), ParserError> {
        self.field_buffer.push(byte);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collector::Collector;
    use common::types::DataPoint;

    /// A no-op collector for testing that stores collected data
    struct TestCollector {
        headers: Vec<String>,
        data_points: Vec<DataPoint>,
        progress_updates: Vec<f64>,
        finalized: bool,
    }

    impl TestCollector {
        fn new() -> Self {
            Self {
                headers: Vec::new(),
                data_points: Vec::new(),
                progress_updates: Vec::new(),
                finalized: false,
            }
        }
    }

    impl Collector for TestCollector {
        fn on_header(&mut self, name: String) -> Result<(), ParserError> {
            self.headers.push(name);
            Ok(())
        }

        fn flush_headers(&mut self) -> Result<(), ParserError> {
            Ok(())
        }

        fn on_data_point(&mut self, point: DataPoint) -> Result<(), ParserError> {
            self.data_points.push(point);
            Ok(())
        }

        fn on_progress(&mut self, progress: f64) -> Result<(), ParserError> {
            self.progress_updates.push(progress);
            Ok(())
        }

        fn flush(&mut self) -> Result<(), ParserError> {
            Ok(())
        }

        fn finalize(&mut self) -> Result<(), ParserError> {
            self.finalized = true;
            Ok(())
        }
    }

    #[test]
    fn test_parse_simple_header() {
        let collector = TestCollector::new();
        let mut parser = ByteParser::new(collector, 1000, 1000);

        let input = b"Header1 Time;Header1 ValueY\n";
        for &byte in input.iter() {
            parser.process_byte(byte).unwrap();
        }

        assert_eq!(parser.collector.headers.len(), 1);
        assert_eq!(parser.collector.headers[0], "Header1");
    }

    #[test]
    fn test_parse_header_with_delimiter() {
        let collector = TestCollector::new();
        let mut parser = ByteParser::new(collector, 1000, 1000);

        let input = b"Sensor Time;Sensor ValueY;Temp Time;Temp ValueY\n";
        for &byte in input.iter() {
            parser.process_byte(byte).unwrap();
        }

        assert_eq!(parser.collector.headers.len(), 2);
        assert_eq!(parser.collector.headers[0], "Sensor");
        assert_eq!(parser.collector.headers[1], "Temp");
    }

    #[test]
    fn test_parse_header_with_quotes() {
        let collector = TestCollector::new();
        let mut parser = ByteParser::new(collector, 1000, 1000);

        let input = b"\"Quoted Header\" Time;\"Quoted Header\" ValueY\n";
        for &byte in input.iter() {
            parser.process_byte(byte).unwrap();
        }

        assert_eq!(parser.collector.headers.len(), 1);
        assert_eq!(parser.collector.headers[0], "Quoted Header");
    }

    #[test]
    fn test_invalid_header_missing_time_suffix() {
        let collector = TestCollector::new();
        let mut parser = ByteParser::new(collector, 1000, 1000);

        let input = b"Invalid;";
        for &byte in input.iter() {
            let result = parser.process_byte(byte);
            if result.is_err() {
                assert!(matches!(result.unwrap_err(), ParserError::HeaderFormat));
                return;
            }
        }
        panic!("Expected HeaderFormat error");
    }

    #[test]
    fn test_invalid_header_missing_value_suffix() {
        let collector = TestCollector::new();
        let mut parser = ByteParser::new(collector, 1000, 1000);

        let input = b"Header Time;Header Invalid;";
        for &byte in input.iter() {
            let result = parser.process_byte(byte);
            if result.is_err() {
                assert!(matches!(result.unwrap_err(), ParserError::HeaderFormat));
                return;
            }
        }
        panic!("Expected HeaderFormat error");
    }

    #[test]
    fn test_parse_timestamp_value_row() {
        let collector = TestCollector::new();
        let mut parser = ByteParser::new(collector, 1000, 1000);

        // First parse headers
        let header_input = b"Data Time;Data ValueY\n";
        for &byte in header_input.iter() {
            parser.process_byte(byte).unwrap();
        }

        // Then parse a data row
        let data_input = b"2025-09-24 00:33:58;123.45\n";
        for &byte in data_input.iter() {
            parser.process_byte(byte).unwrap();
        }

        assert_eq!(parser.collector.data_points.len(), 1);
        let point = &parser.collector.data_points[0];
        assert_eq!(point.trend_idx, 0);
        assert!((point.value - 123.45).abs() < 0.001);
    }

    #[test]
    fn test_multiple_trends() {
        let collector = TestCollector::new();
        let mut parser = ByteParser::new(collector, 1000, 1000);

        let header_input = b"T1 Time;T1 ValueY;T2 Time;T2 ValueY\n";
        for &byte in header_input.iter() {
            parser.process_byte(byte).unwrap();
        }

        assert_eq!(parser.collector.headers.len(), 2);
        assert_eq!(parser.collector.headers[0], "T1");
        assert_eq!(parser.collector.headers[1], "T2");
    }

    #[test]
    fn test_custom_delimiter() {
        let collector = TestCollector::new();
        let mut parser = ByteParser::new(collector, 1000, 1000).with_delimiter(b',');

        let input = b"H1 Time,H1 ValueY\n";
        for &byte in input.iter() {
            parser.process_byte(byte).unwrap();
        }

        assert_eq!(parser.collector.headers.len(), 1);
        assert_eq!(parser.collector.headers[0], "H1");
    }

    #[test]
    fn test_empty_input() {
        let collector = TestCollector::new();
        let parser = ByteParser::new(collector, 1000, 1000);

        assert_eq!(parser.collector.headers.len(), 0);
        assert_eq!(parser.collector.data_points.len(), 0);
    }

    #[test]
    fn test_builder_pattern() {
        let collector = TestCollector::new();
        let parser = ByteParser::new(collector, 1000, 1000)
            .with_delimiter(b',')
            .with_quote(b'\'')
            .with_encoding(Encoding::Utf8);

        assert_eq!(parser.delimiter, b',');
        assert_eq!(parser.quote, b'\'');
    }
}
