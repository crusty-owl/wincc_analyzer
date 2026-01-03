//! Error types for the parser crate.
//!
//! This module defines the `ParserError` enum, which covers all possible
//! error conditions that can occur during the parsing process.

use std::io::Error as IoError;
use std::num::ParseFloatError;
use std::str::Utf8Error;
use std::string::FromUtf8Error;

use thiserror::Error;
use chrono::ParseError;
use tokio::sync::mpsc::error::SendError;

use common::events::AppEvent;
use common::message::{ToMessage, UiMessage};

/// Errors that can occur during file parsing.
#[derive(Error, Debug)]
pub enum ParserError {
    /// Standard IO errors (file not found, permissions, etc.)
    #[error("IO error: {0}")]
    Io(#[from] IoError),

    /// Error during UTF-8 byte sequence decoding
    #[error("UTF-8 decoding error: {0}")]
    Utf8(#[from] Utf8Error),

    /// Error when converting a vector of bytes to a String
    #[error("String conversion error: {0}")]
    StringConversion(#[from] FromUtf8Error),

    /// Error when a numeric field cannot be parsed as a float
    #[error("Failed to parse float: {0}")]
    ParseFloat(#[from] ParseFloatError),

    /// Error when a date/time string cannot be parsed
    #[error("Failed to parse timestamp: {0}")]
    ParseTimestamp(#[from] ParseError),

    /// Character encoding is unsupported or malformed
    #[error("Unsupported or invalid character encoding")]
    Encoding,

    /// Automatic encoding detection failed to find a valid match
    #[error("Failed to detect file encoding")]
    EncodingDetection,

    /// CSV headers do not follow the expected WinCC format
    #[error("Invalid header format: expected 'Name Time' and 'Name ValueY' pairs")]
    HeaderFormat,

    /// Time and Value columns for the same trend do not have matching names
    #[error("Header names do not match between Time and ValueY columns")]
    HeaderNotMatching,

    /// General failure in file structure
    #[error("Invalid file format")]
    FileFormat,

    /// File extension or content is not a supported type
    #[error("Unsupported file type")]
    FileType,

    /// File exists but contains no data
    #[error("File is empty")]
    FileEmpty,

    /// Error returned by a progress tracking callback
    #[error("Progress callback error")]
    ProgressCallback,

    /// Error when sending data through a Tokio channel to the collector
    #[error("Failed to send data through collector channel: {0}")]
    CollectorChannel(#[from] SendError<AppEvent>),
}

impl ToMessage for ParserError {
    fn to_msg(&self) -> UiMessage {
        match self {
            ParserError::Encoding => UiMessage::EncodingError,
            _ => UiMessage::FileNotFound,
        }
    }
}