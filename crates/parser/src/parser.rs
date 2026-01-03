//! Parser module for WinCC log files.
//!
//! Provides parsers for various WinCC file formats.

pub mod error;
mod collector;

mod encoding;
mod byte_parser;

/// Parser Actor - spawns blocking tasks for parsing operations.
///
/// Unlike other actors, the parser doesn't hold a permanent thread.
/// Instead, it spawns blocking tasks on-demand when parsing is requested.
/// This is efficient because parsing is infrequent but CPU-intensive.
///
/// # Design Rationale
/// - Parsing is an infrequent operation (user-initiated)
/// - Each parse is independent and potentially long-running
/// - Using tokio::task::spawn_blocking leverages the tokio blocking thread pool
/// - Progress updates are sent back to keep UI responsive
pub mod actor {
    use std::path::PathBuf;
    use tokio::sync::mpsc::UnboundedSender;
    use common::events::{AppEvent, ParserEvent};
    use common::traits::Actor;
    use tracing::{info, debug, error};
    use uuid::Uuid;
    use common::channel::ChannelHandle;
    use common::message::{UiMessage, ToMessage};
    use crate::parser;

    /// Parser actor that spawns blocking tasks for file parsing.
    ///
    /// # Thread Model
    /// - Lives on the main thread (no dedicated thread)
    /// - Spawns blocking tasks via tokio::task::spawn_blocking
    /// - Each parse operation gets its own blocking task
    /// - Multiple parses can run concurrently
    pub struct ParserActor {
        /// Sender to submit events to the dispatcher
        dispatcher_tx: UnboundedSender<AppEvent>,

        actor_handle: ChannelHandle<AppEvent>,
        // /// Sender for receiving events from dispatcher
        // actor_tx: UnboundedSender<AppEvent>,
        // /// Receiver for events - processed on main thread
        // actor_rx: Option<tokio::sync::mpsc::UnboundedReceiver<AppEvent>>,
    }

    impl ParserActor {
        /// Creates a new parser actor.
        ///
        /// # Arguments
        /// * `dispatcher_tx` - Sender to communicate results back to the dispatcher
        pub fn new(dispatcher_tx: UnboundedSender<AppEvent>) -> Self {
            info!("Parser actor created");

            Self {
                dispatcher_tx,
                actor_handle: ChannelHandle::new(),
            }
        }

        /// Processes incoming events.
        ///
        /// This should be called from the main async context, typically
        /// in a tokio::select! alongside other event sources.
        ///
        /// When a ParseFile event is received, it spawns a blocking task
        /// to perform the actual parsing without blocking the main thread.
        pub async fn process_events(&mut self) {

            while let Some(event) = self.actor_handle.next().await {
                match event {
                    AppEvent::Parser(event) => {
                        match event {
                            ParserEvent::StartRequest { id, path } => {
                                Self::spawn_parse_task(self, id, path);
                            }
                            _ => {}
                        }
                    }
                    AppEvent::Quit => {
                        debug!("Parser actor received Quit signal");
                        break;
                    }
                    _ => {} // Ignore other events
                }
            }
        }

        /// Spawns a blocking task to parse a file.
        ///
        /// The task runs on tokio's blocking thread pool, keeping
        /// the main thread free for UI updates.
        fn spawn_parse_task(&mut self, id: Uuid, path: PathBuf) {
            let tx = self.dispatcher_tx.clone();

            info!("Spawning parse task for {:?} (id: {:?})", path, id);

            // spawn_blocking runs on tokio's blocking thread pool
            // This is perfect for CPU-bound sync work like parsing
            tokio::task::spawn_blocking(move || {
                Self::parse_file_blocking(id, path, tx);
            });
        }

        /// Performs the actual file parsing (blocking/sync operation).
        ///
        /// This runs on a blocking thread, so sync operations are fine.
        /// Sends progress updates and final result back to the dispatcher.
        fn parse_file_blocking( id: Uuid, path: PathBuf, tx: UnboundedSender<AppEvent> ) {
            info!("Starting parse of {:?}", path);

            // Send initial progress
            let _ = tx.send(AppEvent::from(ParserEvent::ProgressUpdate { id, progress: 0.0 }));

            // Create the file parser
            let parser = parser::Parser::new()
                .with_delimiter(b';')
                .with_quote(b'"')
                .with_buffer_size(1024);

            match parser.parse_filer(id, tx.clone(), path) {
                Ok(()) => { info!("Parser completed successfully");},
                Err(e) => {
                    error!("Error parsing file: {}", e);
                    let _ = tx.send(AppEvent::from(ParserEvent::Error { id, error: e.to_msg() }));
                }
            }

        }
    }

    impl Actor for ParserActor {
        fn sender(&self) -> UnboundedSender<AppEvent> { self.actor_handle.sender() }

        fn shutdown(&mut self) {
            // Send quit to stop the event processing loop
            let _ = self.actor_handle.send(AppEvent::Quit);
            // Note: Any in-flight parse tasks will complete on their own
            // as they're spawned on tokio's blocking pool
        }
    }

    impl Drop for ParserActor {
        fn drop(&mut self) {
            self.shutdown();
        }
    }
}

/// High-level parser interface for WinCC CSV files.
///
/// This module provides the `Parser` struct which coordinates the file reading,
/// encoding detection, and byte-level parsing process.
mod parser {
    use super::collector::{ChannelCollector};
    use super::error::ParserError;
    use super::byte_parser::ByteParser;
    use super::encoding::{detect_encoding};

    use std::path::{Path};
    use std::fs::File;
    use std::io::{Read, BufReader};

    use tokio::sync::mpsc::UnboundedSender;
    use tracing::info;
    use uuid::Uuid;
    use common::events::AppEvent;

    /// Parser - custom parser for parsing CSV files exported from WinCC.
    ///
    /// It is specifically designed for the WinCC CSV format and will fail
    /// if the file structure (e.g., column pairs of Name/Time and Name/Value)
    /// does not match expectations.
    ///
    /// # Builder Pattern
    /// The parser uses a builder pattern for configuration:
    /// ```rust
    /// let parser = Parser::new()
    ///     .with_delimiter(b';')
    ///     .with_buffer_size(16384);
    /// ```
    pub struct Parser {
        /// Character used to separate fields
        delimiter: u8,
        /// Character used for quoted fields
        quote: u8,
        /// Size of the internal buffer used for reading from disk
        buffer_size: usize,
        /// Number of data points to collect before sending a batch
        batch_size: usize,
    }

    impl Parser {
        /// Creates a new `Parser` with default settings.
        ///
        /// Default settings:
        /// - Delimiter: `;`
        /// - Quote: `"`
        /// - Buffer size: 8192 bytes
        /// - Batch size: 1000 items
        pub fn new() -> Self {
            Self {
                delimiter: b';',
                quote: b'"',
                buffer_size: 8192,
                batch_size: 1000,
            }
        }

        /// Sets the delimiter character used to separate fields.
        pub fn with_delimiter(mut self, delimiter: u8) -> Self {
            self.delimiter = delimiter;
            self
        }

        /// Sets the quote character used to escape delimiters within fields.
        pub fn with_quote(mut self, quote: u8) -> Self {
            self.quote = quote;
            self
        }

        /// Sets the size of the buffer used for reading the file.
        pub fn with_buffer_size(mut self, size: usize) -> Self {
            self.buffer_size = size;
            self
        }

        /// Sets the number of data points to batch before sending them over the channel.
        pub fn with_batch_size(mut self, size: usize) -> Self {
            self.batch_size = size;
            self
        }

        /// Parses a file at the given path and sends results via the provided channel.
        ///
        /// This method is synchronous and blocking. It handles:
        /// 1. Opening the file
        /// 2. Detecting the character encoding (UTF-8, UTF-16)
        /// 3. Streaming bytes through the `ByteParser`
        /// 4. Sending batched results to the `UnboundedSender`
        ///
        /// # Arguments
        /// * `id` - Unique identifier for this parsing session
        /// * `tx` - Channel to send events back to the application
        /// * `path` - Path to the WinCC CSV file
        pub fn parse_filer<P: AsRef<Path>>( &self, id: Uuid, tx: UnboundedSender<AppEvent>, path: P) -> Result<(), ParserError> {
            // Open the file
            let file = File::open(path)?;

            // Get the file size for progress reporting
            let file_size = file.metadata()?.len();
            info!("Opened file: {:?}, size: {} bytes", file, file_size);

            // Create a buffered reader to improve disk IO performance
            let mut reader = BufReader::with_capacity(self.buffer_size, file);

            // Read the first bytes from the file to detect encoding/BOM
            let mut bom_buffer = vec![0u8; 4];
            let bytes_read = reader.read(&mut bom_buffer)?;

            if bytes_read == 0 {
                return Err(ParserError::FileEmpty);
            }

            // Detect encoding and skip BOM if present
            let (encoding, bom_offset) = detect_encoding(&bom_buffer)?;

            // Create a collector that sends results back via the channel
            let collector = ChannelCollector::new(id, tx, self.batch_size);

            // Create the byte-level parser state machine
            let mut parser = ByteParser::new(collector, file_size, 1024)
                .with_delimiter(self.delimiter)
                .with_quote(self.quote)
                .with_encoding(encoding);

            // Process any bytes already read into the BOM buffer
            for idx in bom_offset..bytes_read {
                parser.process_byte(bom_buffer[idx])?;
            }

            // Reuse a buffer for the main read loop
            let mut buffer = vec![0u8; self.buffer_size];

            // Main processing loop: read chunks and feed them to the byte parser
            loop {
                let n = reader.read(&mut buffer)?;
                if n == 0 {
                    break;
                }
                for &byte in &buffer[..n] {
                    parser.process_byte(byte)?;
                }

            }

            // Flush remaining data and signal completion
            parser.finalize()?;

            Ok(())
        }
    }
}



